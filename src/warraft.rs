//! Publishing to WarRaft (warraft.org, website-rs): a model or a texture
//! on disk uploaded to the site's asset store as the user, as the VS Code
//! extension's "Publish asset" does (`wc3_server::asset_upload::plan`:
//! the file and every file a model names, what's named first; the site
//! says which are the game's and which it has already). The post is made after by the site's
//! own MCP (`create_post`, its `<files>` these ids): this one only reads
//! the disk, which the site's can't.
//!
//! Signing in is the site's OAuth, the MCP spec's way (website-rs
//! README "Assistants (OAuth)"): registered once as a client with a
//! loopback address, the user's browser sent to `/oauth/authorize`, the
//! code taken on 127.0.0.1 and changed for a token (PKCE S256). The
//! token, kept per site in the user's config folder (`wc3/warraft.json`,
//! readable by the user only), till the site says it's no longer good.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SITE: &str = "https://warraft.org";
/// How long the user has to allow it in the browser.
const WAIT: Duration = Duration::from_secs(300);

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([
        {
            "name": "warraft_upload",
            "description": "Uploads a model or a texture on disk to WarRaft's asset store (warraft.org) as the user, as VS Code's \"Publish asset\": a texture alone, a model with every file it names (found through its project's layers, in no project `game`'s, else beside it); the site knows each by its pixels, keeps the same once, and knows the game's own (`game`: kept, never given out, not for a post). Gives the files' ids: the post is then made with the site's own MCP (warraft-me create_post: <title>, <model></model> or <texture></texture>, <files>ids</files> the main file first, <author>, a retexture's <replaces>post</replaces>). The first time, the user is asked in their browser to allow it (the site's OAuth); the token is kept.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The model (.mdx .mdl) or texture (.blp .tga .dds) on disk"},
                "game": {"type": "string", "description": "The game's folder, for a model in no project (no wc3.bni above it)"},
                "site": {"type": "string", "description": "The site (default https://warraft.org; another for trying one locally)"},
            }, "required": ["path"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "warraft_upload" => upload(args),
        _ => return None,
    })
}

fn upload(args: &Value) -> Result<Value, String> {
    let path = args.get("path").and_then(Value::as_str).ok_or("path: the model or texture")?;
    let site = args.get("site").and_then(Value::as_str).unwrap_or(SITE).trim_end_matches('/').to_string();
    let file = std::path::absolute(path).map_err(|e| format!("{path}: {e}"))?;
    if !file.is_file() {
        return Err(format!("{path}: no such file"));
    }
    let game = args.get("game").and_then(Value::as_str).map(PathBuf::from);
    if let Some(g) = game.as_deref().filter(|g| !wc3_server::game_folder::is_game(g)) {
        return Err(wc3_server::game_folder::not_a_game(g));
    }
    let tmp = std::env::temp_dir().join(format!("wc3-warraft-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let out = (|| {
        let plan = wc3_server::asset_upload::plan(&file, &tmp, game.as_deref())?;
        let items = plan["items"].as_array().cloned().unwrap_or_default();
        if items.is_empty() {
            return Err("nothing to upload".to_string());
        }
        let mut token = token(&site)?;
        let mut done: Vec<Value> = Vec::new();
        for item in &items {
            let named: serde_json::Map<String, Value> = item["named"].as_object().into_iter().flatten().filter_map(|(at, k)| Some((at.clone(), done.get(k.as_u64()? as usize)?["id"].clone()))).collect();
            let f = match send(&site, &token, item, &named) {
                Err(Refused) => {
                    // The token no longer good: signed in again, once.
                    forget(&site);
                    token = token_new(&site)?;
                    send(&site, &token, item, &named).map_err(|_| "the site refused the new token".to_string())??
                }
                Ok(r) => r?,
            };
            done.push(f);
        }
        // What names the rest is uploaded last: the main file first in <files>.
        done.reverse();
        Ok(json!({
            "files": done,
            // The site's limit is 10; a model's others are known by the model.
            "files_element": format!("<files>{}</files>", done.iter().filter(|f| f["mine"] != false).take(10).filter_map(|f| f["id"].as_str()).collect::<Vec<_>>().join(" ")),
            "left": plan["left"],
            "missing": plan["missing"],
            "next": "warraft-me create_post with this <files> (and <model></model> or <texture></texture>, <title>, <author>; a retexture: <replaces>the texture's post</replaces>)",
        }))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    out
}

/// The site said 401: the token's no longer good.
struct Refused;

/// One file uploaded (`POST /api/files`, `X-As: asset`): the file's
/// `{id, name, asset, url}`.
fn send(site: &str, token: &str, item: &Value, named: &serde_json::Map<String, Value>) -> Result<Result<Value, String>, Refused> {
    let file = PathBuf::from(item["file"].as_str().unwrap_or_default());
    let name = item["name"].as_str().unwrap_or_default();
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(e) => return Ok(Err(format!("{}: {e}", file.display()))),
    };
    let mut r = ureq::post(&format!("{site}/api/files")).set("Authorization", &format!("Bearer {token}")).set("X-As", "asset").set("X-Name", &percent(name));
    if !named.is_empty() {
        r = r.set("X-Asset-Files", &percent(&Value::Object(named.clone()).to_string()));
    }
    match r.send_bytes(&bytes) {
        Ok(resp) => Ok(resp
            .into_json::<Value>()
            .map(|v| json!({ "name": name, "id": v["id"], "game": v["game"], "mine": v["mine"], "bundle": v["bundle"], "asset": v["asset"], "size": v["size"], "url": format!("{site}{}", v["url"].as_str().unwrap_or_default()) }))
            .map_err(|e| format!("{name}: the site's answer: {e}"))),
        Err(ureq::Error::Status(401, _)) => Err(Refused),
        Err(ureq::Error::Status(code, resp)) => {
            let v: Value = resp.into_json().unwrap_or_default();
            Ok(Err(format!("{name}: {code} {}", v["error"].as_str().unwrap_or("refused"))))
        }
        Err(e) => Ok(Err(format!("{name}: {e}"))),
    }
}

/// `s` percent-encoded (a header's value: the site decodes it).
fn percent(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The user's config folder's `wc3/warraft.json`.
fn store() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).map(PathBuf::from)?;
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or(home)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config"))
    };
    Some(base.join("wc3").join("warraft.json"))
}

fn load() -> Value {
    store().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_else(|| json!({}))
}

fn save(v: &Value) -> Result<(), String> {
    let p = store().ok_or("no home folder")?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    write_private(&p, v.to_string().as_bytes()).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(unix)]
fn write_private(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(p)?;
    f.write_all(bytes)
}

#[cfg(not(unix))]
fn write_private(p: &Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(p, bytes)
}

/// The site's token kept, else a new one.
fn token(site: &str) -> Result<String, String> {
    match load()[site]["token"].as_str() {
        Some(t) => Ok(t.to_string()),
        None => token_new(site),
    }
}

fn forget(site: &str) {
    let mut v = load();
    if let Some(s) = v.get_mut(site).and_then(Value::as_object_mut) {
        s.remove("token");
        let _ = save(&v);
    }
}

/// Signed in through the site's OAuth: the browser opened at its
/// `/oauth/authorize`, the code taken on a loopback port, the token kept.
fn token_new(site: &str) -> Result<String, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("a local port for the sign-in: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}/callback");
    // Registered once per address (the port differs each time: registered
    // again; a client is only a name and its addresses).
    let reg: Value = ureq::post(&format!("{site}/api/oauth/register"))
        .send_json(json!({ "client_name": "WC3 (wc3 mcp)", "redirect_uris": [redirect] }))
        .map_err(|e| format!("the site's OAuth: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let client = reg["client_id"].as_str().ok_or("the site's OAuth: no client_id")?.to_string();
    let verifier = b64url(&random(32));
    let challenge = b64url(&Sha256::digest(verifier.as_bytes()));
    let state = b64url(&random(16));
    let url = format!(
        "{site}/oauth/authorize?response_type=code&client_id={}&redirect_uri={}&code_challenge={challenge}&code_challenge_method=S256&state={state}&resource={}",
        percent(&client),
        percent(&redirect),
        percent(&format!("{site}/mcp/me"))
    );
    open_browser(&url);
    let code = wait_code(&listener, &state).map_err(|e| format!("{e} (the address to allow it: {url})"))?;
    let tok: Value = ureq::post(&format!("{site}/api/oauth/token"))
        .send_form(&[("grant_type", "authorization_code"), ("code", &code), ("redirect_uri", &redirect), ("client_id", &client), ("code_verifier", &verifier)])
        .map_err(|e| format!("the site's OAuth token: {e}"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    let token = tok["access_token"].as_str().ok_or("the site's OAuth: no access_token")?.to_string();
    let mut v = load();
    v[site] = json!({ "token": token });
    save(&v)?;
    Ok(token)
}

/// The code the browser brings back to the loopback port (its `state`
/// this sign-in's), within [`WAIT`].
fn wait_code(listener: &TcpListener, state: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let until = Instant::now() + WAIT;
    while Instant::now() < until {
        let (mut s, _) = match listener.accept() {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(200));
                continue;
            }
            Err(e) => return Err(e.to_string()),
        };
        let _ = s.set_nonblocking(false);
        let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
        let mut buf = [0u8; 4096];
        let n = s.read(&mut buf).unwrap_or(0);
        let head = String::from_utf8_lossy(&buf[..n]);
        let target = head.split_whitespace().nth(1).unwrap_or("");
        let query = target.split_once('?').map(|(_, q)| q).unwrap_or("");
        let get = |k: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|(a, _)| *a == k).map(|(_, b)| unpercent(b));
        let (said, ok) = match (get("state"), get("code"), get("error")) {
            (Some(s), Some(c), _) if s == state => (Ok(c), true),
            (_, _, Some(e)) => (Err(format!("not allowed: {e}")), false),
            _ => continue,
        };
        let page = if ok { "Signed in: WC3 can upload to WarRaft now. This tab can be closed." } else { "Not allowed. This tab can be closed." };
        let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len());
        return said;
    }
    Err("the sign-in wasn't allowed within 5 minutes".into())
}

fn unpercent(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let h = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                match h {
                    Some(v) => {
                        out.push(v);
                        i += 3;
                    }
                    None => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn open_browser(url: &str) {
    let r = if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else if cfg!(windows) {
        std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    let _ = r;
}

fn random(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    getrandom::fill(&mut b).expect("the system's random bytes");
    b
}

/// Base64url without padding (PKCE's).
fn b64url(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..=c.len() {
            out.push(A[(n >> (18 - 6 * k) & 63) as usize] as char);
        }
    }
    out
}
