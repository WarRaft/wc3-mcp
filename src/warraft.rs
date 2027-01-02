//! Publishing to WarRaft (warraft.org, website-rs): models and textures
//! on disk uploaded to the site's asset store as the user, as the VS Code
//! extension's "Publish asset" does (`wc3_server::asset_upload::plan`:
//! the files, models' portraits and every file a model names, what's
//! named first; the site says which are the game's and which it has
//! already), then taken apart by the site (`POST /api/elements`). The post is made after by the site's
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
//! Previews ([`previews`]): the site's models without one (`GET
//! /api/previews/claim`, the right `previews`) drawn by the VS Code
//! extension (its bridge's `preview`, previews.js: as its command "Make
//! model previews" draws them; what its older ones drew marked first), a user's downloaded first with its
//! textures, the game's read through a project's game; the still and the
//! animation uploaded and kept on the model (`PUT /api/previews/<key>`).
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
            "description": "Uploads models and textures on disk (or folders of them) to WarRaft's asset store (warraft.org) as the user, as VS Code's \"Publish asset\": a texture alone, a model with its portrait beside it (X_Portrait) and every file they name (found through their project's layers, in no project `game`'s, else beside them); the site knows each by its pixels, keeps the same once, and knows the game's own (`game`: kept, never given out, not for a post). The site then takes the models apart: `elements` (each model with its portrait, icon BTN…, textures), `missing` (textures found nowhere, `maybe` the user's own uploaded before under that name: ask the user, then call again with `fill`), `unused`, `settings` (the post's settings.bni, uploaded with it: made when `icons` are picked). Nothing is posted: the post is then made with the site's own MCP (warraft-me create_post: title, and `post` as its text, with words about it after, <author>, a retexture's <replaces>post</replaces>). Several models in one post are variants of one thing: for models with nothing in common call this once a model and post each. Once posted, warraft_previews with the post draws its models' previews. The first time, the user is asked in their browser to allow it (the site's OAuth); the token is kept.",
            "inputSchema": {"type": "object", "properties": {
                "paths": {"type": "array", "items": {"type": "string"}, "description": "Models (.mdx .mdl), textures (.blp .tga .dds) and folders of them on disk; a settings.bni among them says what file names don't (a section a thing: `[Name]`, model=, portrait=, icon=, <texture>=<the one instead>; files by their names)"},
                "fill": {"type": "object", "additionalProperties": {"type": "string"}, "description": "What's missing chosen: a missing's name → a texture's key (its `maybe`)"},
                "icons": {"type": "object", "additionalProperties": {"type": "string"}, "description": "Icons chosen, when BTN… names don't say: an element's model key → an uploaded texture's `asset`"},
                "game": {"type": "string", "description": "The game's folder, for models in no project (no wc3.bni above it)"},
                "site": {"type": "string", "description": "The site (default https://warraft.org; another for trying one locally)"},
            }, "required": ["paths"]},
        },
        {
            "name": "warraft_post",
            "description": "Posts Markdown files on disk to WarRaft (warraft.org) as the user, each a post, its text sent as it is in the file (not through the assistant: for long texts and many of them): the site's own Markdown with its elements (<title>, <tags>, <lang>, <author>, <reply>: warraft-me create_post tells them); a folder of others' Markdown or Writerside's is warraft-me import_docs'. An item with `id` changes that post (its text left as it is: nothing written; what it answers stays, said in the file or not). `thread`: the others answer the first (a documentation: its contents first, its links by title [[Title]]). Gives each post's id and address, and its ```jass blocks' problems; stopped by an error, what was posted till then (call again with those ids, else they're posted twice). It's public at once: only when the user asked for it.",
            "inputSchema": {"type": "object", "properties": {
                "posts": {"type": "array", "description": "In the order they're posted", "items": {"type": "object", "properties": {
                    "path": {"type": "string", "description": "The .md file on disk"},
                    "id": {"type": "string", "description": "The post it changes (its id or address); none: a new post"},
                }, "required": ["path"]}},
                "thread": {"type": "boolean", "description": "The others answer the first (written as their <reply>, unless a file has its own)"},
                "site": {"type": "string", "description": "The site (default https://warraft.org; another for trying one locally)"},
            }, "required": ["posts"]},
        },
        {
            "name": "warraft_previews",
            "description": "Makes previews of WarRaft's models (warraft.org) that have none, as VS Code's \"Make model previews\": a post's (`post`: right after publishing models, warraft_upload then create_post, call this with the new post; its writer needs no right) or the site's queue's (the right previews, given to this connection when the user allows it), up to `n`, each drawn by the WC3 extension in VS Code (out of sight: a panel \"WC3: previews\" beside), a user's model downloaded with its textures, the game's read through `project`'s game; its still (256 px) and its Stand round (an animated WebP) uploaded and shown with every post of the model. One that can't be drawn is said so to the site (not handed out again). Gives each one made (its post, its still shown) or why not. Needs VS Code open with the WC3 extension. Only when the user asked for it.",
            "inputSchema": {"type": "object", "properties": {
                "post": {"type": "string", "description": "A post's id or address: its models only (one just made)"},
                "n": {"type": "integer", "description": "How many at most (1 to 8, default 4; a post's: 8)"},
                "project": {"type": "string", "description": "A project (its folder or wc3.bni) whose game draws the game's models; without one they're left for another time"},
                "site": {"type": "string", "description": "The site (default https://warraft.org; another for trying one locally)"},
            }},
        },
        {
            "name": "asset_add",
            "description": "Puts a model or a texture of WarRaft's asset store (warraft.org) in a project's map: the post's address as its page has it (`?look=`, `?skin=`: the look picked there) written as sections of the map's assets.bni (a folder root's): the model with its portrait, its icon; a model of the game's in other textures is the player's own, only those downloaded. The files are downloaded, checked, kept once for every project. Gives each asset's `reference` (`bundle:<hash>`, a model's with .mdx: of what it is, not of its name): name it so in the object data (obj_set: a model's or an icon's field) and the code, as it is. Every tool and view reads it so, as does wc3-run, which makes them as it opens the map; for the plain 1.26a the project's [build] says compatible=1. The same thing added twice is there once; `name` in assets.bni is a label, free to change; anything else changed there changes the reference.",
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
        "warraft_post" => {
            let site = args.get("site").and_then(Value::as_str).unwrap_or(SITE).trim_end_matches('/').to_string();
            let mut signed = None;
            post_files(args, &site, &mut |method, path, body| asked(&site, &mut signed, method, path, body))
        }
        "warraft_previews" => previews(args),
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

/// The store's files `names` downloaded: a map's the game is opening
/// (wc3-run's `game::assets::fetch_by`); what fails is said.
pub fn fetch_names(names: Vec<String>) {
    if let Err(e) = download(&site(), &names) {
        eprintln!("the map's assets not downloaded: {e}");
    }
}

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
        let pack = if items.iter().any(is_model) { apart(&site, &token, &done, plan["settings"].as_str(), args)? } else { json!({}) };
        // The post's: what's asked for, models first, then what it needs.
        let mut order: Vec<usize> = (0..items.len()).collect();
        order.sort_by_key(|n| (items[*n]["asked"] != true, !is_model(&items[*n])));
        let mut ids: Vec<&str> = Vec::new();
        for id in order.iter().map(|n| &done[*n]).filter(|f| f["mine"] != false).filter_map(|f| f["id"].as_str()) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        // The site's limit; a model's others are known by what it wears.
        ids.truncate(299);
        // What names don't say: a file of the post.
        let said = match pack["settings"].as_str() {
            Some(text) => {
                let file = tmp.join("settings.bni");
                std::fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
                Some(send(&site, &token, &json!({ "file": file, "name": "settings.bni" }), &Default::default()).map_err(|_| "the site refused the token".to_string())??)
            }
            None => None,
        };
        ids.extend(said.as_ref().and_then(|f| f["id"].as_str()));
        let kind = if pack["elements"].as_array().into_iter().flatten().any(|e| e["model"].is_string()) { "model" } else { "texture" };
        let post = format!("<{kind}></{kind}>\n<files>{}</files>", ids.join(" "));
        Ok(json!({
            "files": done,
            "elements": pack["elements"].as_array().into_iter().flatten().map(|e| json!({ "name": e["name"], "model": e["model"], "portrait": e["portrait"], "icon": e["icon"], "textures": e["textures"].as_array().into_iter().flatten().map(|t| json!({ "name": t["name"], "key": t["key"], "game": t["game"] })).collect::<Vec<_>>() })).collect::<Vec<_>>(),
            "missing": pack["missing"],
            "unused": pack["unused"],
            "settings": pack["settings"],
            "left": plan["left"],
            "post": post,
        }))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    out
}

/// The site's API asked as the user (`signed`: the token, once known);
/// signed in again, once, if it's no longer good.
fn asked(site: &str, signed: &mut Option<String>, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
    let mut again = true;
    loop {
        let token = match signed {
            Some(t) => t.clone(),
            None => signed.insert(token(site)?).clone(),
        };
        let r = ureq::request(method, &format!("{site}{path}")).set("Authorization", &format!("Bearer {token}"));
        match body.map_or_else(|| r.clone().call(), |b| r.clone().send_json(b)) {
            Ok(r) => return r.into_json().map_err(|e| format!("the site's answer: {e}")),
            Err(ureq::Error::Status(401, _)) if again => {
                again = false;
                forget(site);
                *signed = None;
            }
            Err(e) => return Err(refused(e)),
        }
    }
}

/// A post's id, of itself or of its address.
fn post_id(said: &str) -> Option<&str> {
    let id = said.trim().rsplit("/post/").next()?.split(['?', '#', '/']).next()?;
    (id.len() == 24 && id.bytes().all(|b| b.is_ascii_hexdigit())).then_some(id)
}

/// The line saying what a post's text answers.
fn reply(text: &str) -> Option<&str> {
    text.lines().find(|l| l.starts_with("<reply>"))
}

/// `warraft_post`: files on disk made posts, `ask` the site (method, path, body).
fn post_files(args: &Value, site: &str, ask: &mut dyn FnMut(&str, &str, Option<&Value>) -> Result<Value, String>) -> Result<Value, String> {
    // All read and checked before the first is posted.
    let mut files = Vec::new();
    for p in args["posts"].as_array().filter(|p| !p.is_empty()).ok_or("posts: [{path, id?}]")? {
        let path = p["path"].as_str().ok_or("posts: each its path")?;
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        if text.trim().is_empty() {
            return Err(format!("{path}: empty"));
        }
        let id = match p["id"].as_str().filter(|i| !i.trim().is_empty()) {
            Some(i) => Some(post_id(i).ok_or(format!("{i}: not a post's id or address"))?.to_string()),
            None => None,
        };
        files.push((path.to_string(), text.trim().to_string(), id));
    }
    let thread = args["thread"].as_bool().unwrap_or(false);
    let mut first: Option<String> = None;
    let mut done = Vec::new();
    for (path, mut text, id) in files {
        if let Some(first) = first.as_ref().filter(|_| thread && id.is_none() && reply(&text).is_none()) {
            text = format!("<reply>{first}</reply>\n{text}");
        }
        let one = (|| {
            let (id, how, r) = match id {
                Some(id) => {
                    let was = ask("GET", &format!("/api/posts/{id}"), None)?;
                    // The post itself, or under `post`.
                    let was = was.get("post").unwrap_or(&was);
                    let old = was["text"].as_str().unwrap_or_default().trim();
                    // What a post answers stays: a file that doesn't say it has the post's.
                    if let Some(l) = reply(old).filter(|_| reply(&text).is_none()) {
                        text = format!("{l}\n{text}");
                    }
                    if old == text {
                        (id, "unchanged", Value::Null)
                    } else {
                        let r = ask("PUT", &format!("/api/posts/{id}"), Some(&json!({ "text": text, "rev": was["rev"] })))?;
                        (id, "changed", r)
                    }
                }
                None => {
                    let r = ask("POST", "/api/posts", Some(&json!({ "text": text })))?;
                    let id = r["id"].as_str().ok_or("the site's answer: no id")?.to_string();
                    (id, "posted", r)
                }
            };
            Ok::<_, String>((id, how, r))
        })();
        match one {
            Ok((id, how, r)) => {
                let mut v = json!({ "path": path, "id": id, "url": format!("{site}/post/{id}"), "done": how });
                if r["code"].as_array().is_some_and(|c| !c.is_empty()) {
                    v["code_problems"] = r["code"].clone();
                }
                first.get_or_insert(id);
                done.push(v);
            }
            Err(e) if done.is_empty() => return Err(format!("{path}: {e}")),
            Err(e) => return Ok(json!({ "posts": done, "stopped": { "path": path, "error": e } })),
        }
    }
    Ok(json!({ "posts": done }))
}

/// `warraft_previews` (see the module's header).
fn previews(args: &Value) -> Result<Value, String> {
    let site = args.get("site").and_then(Value::as_str).unwrap_or(SITE).trim_end_matches('/').to_string();
    let post = args.get("post").and_then(Value::as_str).map(|p| p.trim().trim_end_matches('/').rsplit('/').next().unwrap_or(p).split('?').next().unwrap_or(p).to_string());
    if post.as_deref().is_some_and(|p| p.len() != 24 || !p.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Err("post: its id (24 hex digits) or address".into());
    }
    let n = args.get("n").and_then(Value::as_u64).unwrap_or(if post.is_some() { 8 } else { 4 }).clamp(1, 8);
    let only = post.as_deref().map_or(String::new(), |p| format!("&post={p}"));
    let project = match args.get("project").and_then(Value::as_str) {
        Some(p) => {
            let p = std::path::absolute(p).map_err(|e| format!("{p}: {e}"))?;
            let root = if p.is_dir() { p } else { p.parent().map(Path::to_path_buf).unwrap_or(p) };
            if !root.join(wc3_server::project::MANIFEST).is_file() {
                return Err(format!("{}: no wc3.bni there", root.display()));
            }
            Some(root)
        }
        None => None,
    };
    let mut token = token(&site)?;
    let claim = |token: &str| ureq::get(&format!("{site}/api/previews/claim?dress=1&n={n}{only}")).set("Authorization", &format!("Bearer {token}")).call();
    // The site's queue: what older drawers made is marked first, as the
    // extension's command does (once a run; an older extension says none).
    static BEGUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if post.is_none() && !BEGUN.load(std::sync::atomic::Ordering::Relaxed) {
        if let Ok(drawer) = crate::image::bridge(&json!({ "op": "preview.drawer" })) {
            match ureq::post(&format!("{site}/api/previews/start")).set("Authorization", &format!("Bearer {token}")).send_json(drawer) {
                Ok(r) => {
                    BEGUN.store(true, std::sync::atomic::Ordering::Relaxed);
                    eprintln!("previews begun: {}", r.into_string().unwrap_or_default());
                }
                // (What's wrong with the token the claim says.)
                Err(e) => eprintln!("previews not begun: {}", refused(e)),
            }
        }
    }
    let got: Value = match claim(&token) {
        Ok(r) => r.into_json().map_err(|e| e.to_string())?,
        Err(ureq::Error::Status(401, _)) => {
            forget(&site);
            token = token_new(&site)?;
            claim(&token).map_err(refused)?.into_json().map_err(|e| e.to_string())?
        }
        Err(ureq::Error::Status(403, _)) => return Err(if post.is_some() { "the site: not a writer of that post, and no right \"previews\"".into() } else { "the site: no right \"previews\" for this connection (the user gives it on their page there, then allows it here again: warraft.json's token forgotten)".into() }),
        Err(ureq::Error::Status(404, _)) => return Err("the site: no such post".into()),
        Err(e) => return Err(refused(e)),
    };
    let tmp = std::env::temp_dir().join(format!("wc3-previews-{}", std::process::id()));
    let mut made = Vec::new();
    let mut content = Vec::new();
    for m in got["models"].as_array().into_iter().flatten() {
        let key = m["key"].as_str().unwrap_or_default();
        let mut name = m["gamepath"].as_str().or(m["name"].as_str()).unwrap_or(key).to_string();
        // (A recolour of it a post has: a preview of its own.)
        if let Some(look) = m["look"].as_str() {
            name = format!("{name} ({look})");
        }
        let post = format!("{site}/post/{}", m["post"].as_str().unwrap_or_default());
        let dir = tmp.join(key);
        let one = preview_one(&site, &token, m, &dir, project.as_deref());
        let _ = std::fs::remove_dir_all(&dir);
        match one {
            Ok((still, picture)) => {
                if let Some(p) = picture.filter(|_| content.len() < 8) {
                    content.push(p);
                }
                made.push(json!({ "model": name, "post": post, "still": still }));
            }
            Err(Skip::Later(why)) => made.push(json!({ "model": name, "post": post, "left": why })),
            Err(Skip::Failed(why)) => {
                let _ = ureq::put(&format!("{site}/api/previews/{key}")).set("Authorization", &format!("Bearer {token}")).send_json(json!({ "failed": why }));
                made.push(json!({ "model": name, "post": post, "failed": why }));
            }
            Err(Skip::Stop(why)) => {
                let _ = std::fs::remove_dir_all(&tmp);
                return Err(why);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let text = json!({ "models": made, "left_on_the_site": got["left"] }).to_string();
    Ok(json!({ "mcp_content": std::iter::once(json!({ "type": "text", "text": text })).chain(content).collect::<Vec<_>>() }))
}

/// Why a model's preview isn't made: drawn and not (the site told), not
/// now (left to another, its claim runs out), or nothing more can be.
enum Skip {
    Failed(String),
    Later(String),
    Stop(String),
}

/// One model's preview made and kept: its still's address and picture.
fn preview_one(site: &str, token: &str, m: &Value, dir: &Path, project: Option<&Path>) -> Result<(String, Option<Value>), Skip> {
    let key = m["key"].as_str().unwrap_or_default();
    std::fs::create_dir_all(dir).map_err(|e| Skip::Stop(format!("{}: {e}", dir.display())))?;
    let mut request = json!({ "op": "preview", "out": dir, "name": key });
    // (From where the site wants it seen.)
    request["turn"] = m["turn"].clone();
    if let Some(gamepath) = m["gamepath"].as_str() {
        let Some(root) = project else { return Err(Skip::Later("the game's: no project given to draw it with".into())) };
        request["project"] = json!(root);
        request["gamepath"] = json!(gamepath);
        // (In the game's textures the site says: a tree in its tileset's.)
        request["dress"] = m["dress"].clone();
    } else {
        let get = |url: &str| -> Result<Vec<u8>, Skip> {
            let r = ureq::get(&format!("{site}{url}")).call().map_err(|e| Skip::Later(format!("{url}: {}", refused(e))))?;
            let mut b = Vec::new();
            r.into_reader().read_to_end(&mut b).map_err(|e| Skip::Later(format!("{url}: {e}")))?;
            Ok(b)
        };
        let file = dir.join(format!("{key}.mdx"));
        std::fs::write(&file, get(m["model"].as_str().unwrap_or_default())?).map_err(|e| Skip::Stop(e.to_string()))?;
        for t in m["textures"].as_array().into_iter().flatten().filter(|t| t["game"] != true) {
            // A name is the site's word: never a path out of the folder.
            let parts: Vec<&str> = t["path"].as_str().unwrap_or_default().split(['\\', '/']).filter(|p| !p.is_empty() && *p != ".." && *p != "." && !p.contains(':')).collect();
            if parts.is_empty() {
                continue;
            }
            let to = parts.iter().fold(dir.to_path_buf(), |at, p| at.join(p));
            if let Some(up) = to.parent() {
                let _ = std::fs::create_dir_all(up);
            }
            std::fs::write(&to, get(&format!("/api/assets/{}", t["key"].as_str().unwrap_or_default()))?).map_err(|e| Skip::Stop(e.to_string()))?;
        }
        request["path"] = json!(file);
        // (The file is named by its key: a portrait is known by its name.)
        request["called"] = m["name"].clone();
        // (The game's textures it names: that project's game's.)
        if let Some(root) = project {
            request["project"] = json!(root);
        }
    }
    let drawn = crate::image::bridge(&request).map_err(|e| if e.starts_with("the WC3 extension") { Skip::Stop(e) } else { Skip::Failed(e) })?;
    let still = PathBuf::from(drawn["still"].as_str().ok_or_else(|| Skip::Failed("no still drawn".into()))?);
    let base = m["gamepath"].as_str().or(m["name"].as_str()).unwrap_or(key).rsplit(['\\', '/']).next().unwrap_or(key).rsplit_once('.').map_or(key, |(b, _)| b).to_string();
    let send = |file: &Path, name: &str, pixels: bool| -> Result<Value, Skip> {
        let bytes = std::fs::read(file).map_err(|e| Skip::Stop(format!("{}: {e}", file.display())))?;
        let mut r = ureq::post(&format!("{site}/api/files")).set("Authorization", &format!("Bearer {token}")).set("X-Name", &percent(name));
        if pixels {
            r = r.set("X-As", "pixels");
        }
        r.send_bytes(&bytes).map_err(|e| Skip::Later(format!("{name}: {}", refused(e))))?.into_json().map_err(|e| Skip::Later(e.to_string()))
    };
    let s = send(&still, &format!("{base} preview.webp"), true)?;
    let a = match drawn["animation"].as_str() {
        Some(f) => Some(send(Path::new(f), &format!("{base}.webp"), false)?),
        None => None,
    };
    ureq::put(&format!("{site}/api/previews/{key}"))
        .set("Authorization", &format!("Bearer {token}"))
        .send_json(json!({ "still": s["id"], "animation": a.as_ref().map(|a| a["id"].clone()), "turn": drawn["turn"].as_i64().unwrap_or(0), "drawer": drawn["drawer"] }))
        .map_err(|e| Skip::Later(format!("kept: {}", refused(e))))?;
    let picture = std::fs::read(&still).ok().and_then(|b| {
        let t = wc3_server::texture::decode(&b);
        let m = t.mips.first().filter(|m| t.error.is_empty() && !m.rgba.is_empty())?;
        blp::image::RgbaImage::from_raw(m.width, m.height, m.rgba.clone()).map(|img| crate::image::shown(&img))
    });
    Ok((format!("{site}{}", s["url"].as_str().unwrap_or_default()), picture))
}

fn is_model(item: &Value) -> bool {
    item["name"].as_str().is_some_and(|n| [".mdx", ".mdl"].iter().any(|e| n.to_ascii_lowercase().ends_with(e)))
}

/// The files uploaded taken apart by the site (`POST /api/elements`).
fn apart(site: &str, token: &str, files: &[Value], settings: Option<&str>, args: &Value) -> Result<Value, String> {
    let mut ids: Vec<&str> = files.iter().filter_map(|f| f["id"].as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    let said = |k: &str| args.get(k).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
    let settings = settings.map(|f| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))).transpose()?;
    match ureq::post(&format!("{site}/api/elements")).set("Authorization", &format!("Bearer {token}")).send_json(json!({ "files": ids, "fill": said("fill"), "icons": said("icons"), "settings": settings.unwrap_or_default() })) {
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
    let mut r = ureq::post(&format!("{site}/api/files")).set("Authorization", &format!("Bearer {token}")).set("X-Name", &percent(name));
    if name != "settings.bni" {
        r = r.set("X-As", "asset");
    }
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

#[cfg(test)]
#[path = "warraft.test.rs"]
mod tests;
