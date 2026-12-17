//! Publishing to WarRaft (warraft.org, website-rs): models and textures
//! on disk uploaded to the site's asset store as the user, as the VS Code
//! extension's "Publish asset" does (`wc3_server::asset_upload::plan`:
//! the files, models' portraits and every file a model names, what's
//! named first; the site says which are the game's and which it has
//! already), then taken apart by the site (`POST /api/bundles/pack`: a
//! `<bundle>` a model). The post is made after by the site's
//! own MCP (`create_post`, its `<files>` these ids): this one only reads
//! the disk, which the site's can't.
//!
//! The other way, with no signing in: an element of the store put in a
//! project's map ([`add`]: the post's look as sections of `assets.bni`,
//! `GET /api/posts/<id>/assets`), and the store's files its
//! `assets.bni` names downloaded ([`fetch`]: `GET
//! /api/assets/<key>`, each checked against its key, kept once for
//! every project). `wc3 asset-add`, `wc3 assets` and what builds a map
//! (`wc3 build`, `wc3 test`, `project_build`, `test_map`) come here too.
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
            "description": "Uploads models and textures on disk (or folders of them) to WarRaft's asset store (warraft.org) as the user, as VS Code's \"Publish asset\": a texture alone, a model with its portrait beside it (X_Portrait) and every file they name (found through their project's layers, in no project `game`'s, else beside them); the site knows each by its pixels, keeps the same once, and knows the game's own (`game`: kept, never given out, not for a post). The site then takes the models apart: `elements` (each model with its portrait, icon BTN…, textures), `missing` (textures found nowhere, `maybe` the user's own uploaded before under that name: ask the user, then call again with `fill`), `unused`. Nothing is posted: the post is then made with the site's own MCP (warraft-me create_post: title, and `post` as its text, with words about it after, <author>, a retexture's <replaces>post</replaces>). Several models in one post are variants of one thing: for models with nothing in common call this once a model and post each. The first time, the user is asked in their browser to allow it (the site's OAuth); the token is kept.",
            "inputSchema": {"type": "object", "properties": {
                "paths": {"type": "array", "items": {"type": "string"}, "description": "Models (.mdx .mdl), textures (.blp .tga .dds) and folders of them on disk"},
                "fill": {"type": "object", "additionalProperties": {"type": "string"}, "description": "What's missing chosen: a missing's name → a texture's key (its `maybe`)"},
                "icons": {"type": "object", "additionalProperties": {"type": "string"}, "description": "Icons chosen, when BTN… names don't say: an element's model key → an uploaded texture's `asset`"},
                "game": {"type": "string", "description": "The game's folder, for models in no project (no wc3.bni above it)"},
                "site": {"type": "string", "description": "The site (default https://warraft.org; another for trying one locally)"},
            }, "required": ["paths"]},
        },
        {
            "name": "asset_add",
            "description": "Puts a model or a texture of WarRaft's asset store (warraft.org) in a project's map: the post's address as its page has it (`?look=`, `?skin=`: the look picked there) written as sections of the map's assets.bni (a folder root's): the model with its portrait, its icon; a model of the game's in other textures is the player's own, only those downloaded. The files are downloaded, checked, kept once for every project. Gives each asset's `reference` (`bundle:<hash>`, a model's with .mdl: of what it is, not of its name): name it so in the object data (obj_set: a model's or an icon's field) and the code, as it is. Every tool and view reads it so, as does wc3-run, which makes them as it opens the map; for the plain 1.26a the project's [build] says compatible=1. The same thing added twice is there once; `name` in assets.bni is a label, free to change; anything else changed there changes the reference.",
            "inputSchema": {"type": "object", "properties": {
                "project": {"type": "string", "description": "The project's wc3.bni, or any file or folder in it"},
                "post": {"type": "string", "description": "The post's address (https://warraft.org/post/<id>?look=…&skin=…) or its id (search_posts of the warraft MCP finds them)"},
            }, "required": ["project", "post"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "warraft_upload" => upload(args),
        "asset_add" => {
            let said = |k: &str| args.get(k).and_then(Value::as_str).filter(|v| !v.trim().is_empty());
            match (said("project"), said("post")) {
                (Some(project), Some(post)) => add(Path::new(project), post),
                _ => Err("project, post: where, and what".into()),
            }
        }
        _ => return None,
    })
}

/// The site when an address doesn't say it: `WARRAFT_URL` (as the
/// launcher's), else [`SITE`].
fn site() -> String {
    std::env::var("WARRAFT_URL").ok().filter(|s| !s.is_empty()).unwrap_or_else(|| SITE.into()).trim_end_matches('/').to_string()
}

/// What an answer refused says.
fn refused(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => format!("{code} {}", r.into_json::<Value>().unwrap_or_default()["error"].as_str().unwrap_or("refused")),
        e => e.to_string(),
    }
}

/// The element of the post `post` (its address with the look picked, or
/// its id) in the map of the project at `at`: downloaded, then written in
/// its `assets.bni`, so what reads it has its files.
pub fn add(at: &Path, post: &str) -> Result<Value, String> {
    let project = project(at)?;
    // Where it will be written: known before anything is downloaded.
    wc3_server::assets::file(&project)?;
    let (site, rest) = match post.split_once("/post/") {
        Some((s, rest)) if s.starts_with("https://") || s.starts_with("http://") => (s.to_string(), rest),
        Some(_) => return Err(format!("{post}: not a post's address")),
        None => (site(), post),
    };
    let rest = rest.split('#').next().unwrap_or("");
    let (id, query) = rest.split_once('?').unwrap_or((rest, ""));
    if id.len() != 24 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("{post}: not a post's address or id"));
    }
    let asked: Vec<&str> = query.split('&').filter(|p| p.starts_with("look=") || p.starts_with("skin=")).collect();
    let got: Value = ureq::get(&format!("{site}/api/posts/{id}/assets?{}", asked.join("&"))).call().map_err(|e| format!("{site}: {}", refused(e)))?.into_json().map_err(|e| format!("{site}: {e}"))?;
    let text = got["text"].as_str().ok_or_else(|| format!("{site}: no assets in its answer"))?;
    let (list, issues) = wc3_build::assets::parse(text);
    if let Some((_, why)) = issues.first() {
        return Err(format!("{site}: {why}"));
    }
    let downloaded = download(&site, &wc3_server::assets::catalog(&list).lacks())?;
    let (file, added) = wc3_server::assets::add(&project, text)?;
    let assets: Vec<Value> = added.iter().map(|a| json!({ "kind": if a.model { "model" } else { "texture" }, "name": wc3_build::assets::label(a), "reference": a.path() })).collect();
    Ok(json!({ "written": file, "assets": assets, "downloaded": downloaded }))
}

/// The store's files the project's `assets.bni` names that aren't on this
/// computer, downloaded: how many. No project, no such file, nothing
/// lacking: the network isn't asked.
pub fn fetch(at: &Path) -> Result<usize, String> {
    let Ok(project) = project(at) else { return Ok(0) };
    let (list, _) = wc3_server::assets::read(&project)?;
    download(&site(), &wc3_server::assets::catalog(&list).lacks())
}

fn project(at: &Path) -> Result<wc3_server::project::Project, String> {
    let at = std::path::absolute(at).map_err(|e| format!("{}: {e}", at.display()))?;
    let file = if at.is_dir() { at.join(wc3_server::project::MANIFEST) } else { at.clone() };
    let manifest = wc3_server::project::find_manifest(&file).ok_or_else(|| format!("{}: no {} in it or above", at.display(), wc3_server::project::MANIFEST))?;
    let text = std::fs::read_to_string(&manifest).map_err(|e| format!("{}: {e}", manifest.display()))?;
    Ok(wc3_server::project::load(manifest.parent().unwrap_or(&at), &text).0)
}

/// The most a file of the store's may be.
const FILE_MAX: u64 = 256 << 20;

fn download(site: &str, names: &[String]) -> Result<usize, String> {
    let kept = wc3_build::assets::Kept::user();
    for n in names {
        let r = ureq::get(&format!("{site}/api/assets/{n}")).call().map_err(|e| format!("{n}: {}", refused(e)))?;
        let mut bytes = Vec::new();
        r.into_reader().take(FILE_MAX).read_to_end(&mut bytes).map_err(|e| format!("{n}: {e}"))?;
        kept.put(n, &bytes)?;
    }
    Ok(names.len())
}

fn upload(args: &Value) -> Result<Value, String> {
    let paths: Vec<&str> = args.get("paths").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    if paths.is_empty() {
        return Err("paths: the models and textures".into());
    }
    let site = args.get("site").and_then(Value::as_str).unwrap_or(SITE).trim_end_matches('/').to_string();
    let files = paths.iter().map(|p| std::path::absolute(p).map_err(|e| format!("{p}: {e}"))).collect::<Result<Vec<_>, _>>()?;
    let game = args.get("game").and_then(Value::as_str).map(PathBuf::from);
    if let Some(g) = game.as_deref().filter(|g| !wc3_server::game_folder::is_game(g)) {
        return Err(wc3_server::game_folder::not_a_game(g));
    }
    let tmp = std::env::temp_dir().join(format!("wc3-warraft-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let out = (|| {
        let plan = wc3_server::asset_upload::plan(&files, &tmp, game.as_deref())?;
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
        let pack = if items.iter().any(is_model) { apart(&site, &token, &done, args)? } else { json!({}) };
        // The post's: what's asked for, models first, then what it needs.
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|n| (items[*n]["asked"] != true, !is_model(&items[*n])));
        let mut ids: Vec<&str> = Vec::new();
        for id in order.iter().map(|n| &done[*n]).filter(|f| f["mine"] != false).filter_map(|f| f["id"].as_str()) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        // The site's limit; a model's others are known by its bundle.
        ids.truncate(300);
        let bundles: Vec<&str> = pack["elements"].as_array().into_iter().flatten().filter_map(|e| e["text"].as_str()).collect();
        let kind = if bundles.is_empty() { "texture" } else { "model" };
        let post = [format!("<{kind}></{kind}>"), format!("<files>{}</files>", ids.join(" "))].into_iter().chain(bundles.iter().map(|b| b.to_string())).collect::<Vec<_>>().join("\n");
        Ok(json!({
            "files": done,
            "elements": pack["elements"].as_array().into_iter().flatten().map(|e| json!({ "name": e["name"], "model": e["model"], "portrait": e["portrait"], "icon": e["icon"], "textures": e["textures"].as_array().into_iter().flatten().map(|t| json!({ "name": t["name"], "key": t["key"], "game": t["game"] })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "missing": pack["missing"],
            "unused": pack["unused"],
            "left": plan["left"],
            "post": post,
        }))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    out
}

fn is_model(item: &Value) -> bool {
    item["name"].as_str().is_some_and(|n| [".mdx", ".mdl"].iter().any(|e| n.to_ascii_lowercase().ends_with(e)))
}

/// The files uploaded taken apart by the site (`POST /api/bundles/pack`).
fn apart(site: &str, token: &str, files: &[Value], args: &Value) -> Result<Value, String> {
    let mut ids: Vec<&str> = files.iter().filter_map(|f| f["id"].as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    let said = |k: &str| args.get(k).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
    match ureq::post(&format!("{site}/api/bundles/pack")).set("Authorization", &format!("Bearer {token}")).send_json(json!({ "files": ids, "fill": said("fill"), "icons": said("icons") })) {
        Ok(r) => r.into_json().map_err(|e| format!("the site's answer: {e}")),
        Err(ureq::Error::Status(code, r)) => Err(format!("taking the files apart: {code} {}", r.into_json::<Value>().unwrap_or_default()["error"].as_str().unwrap_or("refused"))),
        Err(e) => Err(format!("taking the files apart: {e}")),
    }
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
            .map(|v| json!({ "name": name, "id": v["id"], "game": v["game"], "mine": v["mine"], "asset": v["asset"], "size": v["size"], "url": format!("{site}{}", v["url"].as_str().unwrap_or_default()) }))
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

/// `warraft.json` in our programs' folder of the user's.
fn store() -> Option<PathBuf> {
    Some(wc3_build::assets::settings_folder()?.join("warraft.json"))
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
