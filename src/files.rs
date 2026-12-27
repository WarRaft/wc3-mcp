//! The game's files as a project's layers find them (`game=` and the
//! roots: the last found wins, `wc3_server::game::Lookup`): `game_read`
//! one file, `game_find` whether paths are there and where from (a
//! resource as the game looks it up: `wc3_build::resource`, its extension
//! dropped and its kind's tried, the first found), or the names matching
//! a mask; `game_path` the path a file on disk has there; `game_missing` the paths a map names that neither its files
//! (its imports) nor the game's have.

use serde_json::{Value, json};
use wc3_build::resource::{self, Kind as Res};
use wc3_server::document::{Document, Language};
use wc3_server::game::{Game, Source};

pub fn tools() -> Value {
    let layers = json!({
        "game": crate::source::game_schema(),
        "roots": crate::source::roots_schema(),
        "project": crate::source::project_schema(),
    });
    let with = |extra: Value| {
        let mut props = layers.as_object().expect("an object").clone();
        props.extend(extra.as_object().expect("an object").clone());
        Value::Object(props)
    };
    let kind = json!({"type": "string", "enum": ["texture", "model", "sound"], "description": "Look it up as the game does a resource of this kind: its extension dropped, then .dds .tga .blp (a texture), .mdx .mdl (a model), .ogg .flac .wav (a sound), the first found"});
    json!([
        {
            "name": "game_read",
            "description": "One file as a project's layers find it (the game's folders, archives and Reforged storage, then the roots: the map's files and folders over them, the last found wins) and where it came from. Text comes as text from `offset`, at most 200,000 bytes; anything else as its size and hex. With `kind` a resource is looked up as the game does (Units\\Human\\Footman\\Footman finds Footman.mdx).",
            "inputSchema": {
                "type": "object",
                "properties": with(json!({
                    "name": {"type": "string", "description": "The file: Units\\UnitBalance.slk, war3map.j, ReplaceableTextures\\CommandButtons\\BTNFootman.blp"},
                    "kind": kind,
                    "offset": {"type": "integer", "minimum": 0},
                    "length": {"type": "integer", "minimum": 1, "description": "Bytes to give at most"},
                })),
                "required": ["name"],
            },
        },
        {
            "name": "game_find",
            "description": "Whether files are there through a project's layers and where each comes from (an archive, a folder, the Reforged storage), with `kind` as the game looks a resource up (the name it takes); or, with `mask` (* and ?, any case: Units\\*.slk, *Footman*), the names the layers know that match it, paged.",
            "inputSchema": {
                "type": "object",
                "properties": with(json!({
                    "names": {"type": "array", "items": {"type": "string"}, "description": "The paths to look for"},
                    "kind": kind,
                    "mask": {"type": "string", "description": "Names matching this instead (* any characters, ? one)"},
                    "offset": {"type": "integer", "minimum": 0},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Names to give at most (default 500)"},
                })),
            },
        },
        {
            "name": "game_path",
            "description": "The path a map's data names a file on disk by (C:\\Work\\src\\Units\\A.mdx, src a root: Units\\A.mdx), checked: the file in one of the map's roots, of the `kind` the field takes, and the one the game takes by that path; else an error saying why not. What VS Code does with a file dropped on a field from its Explorer.",
            "inputSchema": {
                "type": "object",
                "properties": with(json!({
                    "file": {"type": "string", "description": "The file on disk, or inside a map (map.w3x/war3mapImported/A.blp)"},
                    "kind": {"type": "string", "enum": ["texture", "model", "sound"], "description": "What the field takes (without it: any file)"},
                })),
                "required": ["file"],
            },
        },
        {
            "name": "game_missing",
            "description": "The paths a project's map names that neither the map's files (its imports) nor the game's have, each looked up as the game does (its kind's extensions, the first found): the object data's models, icons and textures (war3map.w3u ... fields of those types the map sets), the sounds' files (war3map.w3s), and the paths in the map's script (war3map.j or war3map.lua: string literals ending .mdx .mdl .blp .tga .dds .wav .mp3 .flac .ogg). Each with where it's named.",
            "inputSchema": {"type": "object", "properties": layers},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "game_read" => read(args),
        "game_find" => find(args),
        "game_path" => path(args),
        "game_missing" => missing(args),
        _ => return None,
    })
}

fn open(args: &Value) -> Result<Game, String> {
    let lookup = crate::source::lookup(args);
    if lookup.is_empty() {
        return Err(format!("no files to look in: {}", crate::source::layers_named(args)));
    }
    Ok(lookup.open().0)
}

fn kind_arg(args: &Value) -> Result<Option<Res>, String> {
    Ok(match args.get("kind").and_then(Value::as_str) {
        None => None,
        Some("texture") => Some(Res::Texture),
        Some("model") => Some(Res::Model),
        Some("sound") => Some(Res::Sound),
        Some(k) => return Err(format!("`kind` {k:?}: texture, model or sound")),
    })
}

/// Where a file came from, as the model reads it.
fn source(s: &Source) -> Value {
    match s {
        Source::Archive(p) => json!({"archive": p}),
        Source::File(p) => json!({"file": p}),
        Source::Storage(folder, name) => json!({"storage": folder, "name": name}),
    }
}

/// `name` through the layers: as a `kind` resource the name it takes,
/// else as written.
fn lookup(game: &Game, name: &str, kind: Option<Res>) -> Option<(String, Vec<u8>, Source)> {
    match kind {
        Some(k) => game.find_resource(name, k),
        None => game.read(name).map(|(b, s)| (name.to_string(), b, s)),
    }
}

fn read(args: &Value) -> Result<Value, String> {
    let game = open(args)?;
    let name = crate::source::arg_str(args, "name")?.replace('/', "\\");
    let kind = kind_arg(args)?;
    let (found, data, from) = lookup(&game, &name, kind).ok_or(format!("no {name} in the layers: {}", crate::source::layers_named(args)))?;
    let mut out = crate::mpq::contents(&found, &data, args);
    out["from"] = source(&from);
    // A table of the map's game data set is there under another name.
    let there = game.name_of(&found);
    if there != found {
        out["from"]["name"] = json!(there);
    }
    Ok(out)
}

fn find(args: &Value) -> Result<Value, String> {
    let game = open(args)?;
    let kind = kind_arg(args)?;
    if let Some(mask) = args.get("mask").and_then(Value::as_str) {
        let mask = mask.replace('/', "\\").to_lowercase();
        let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
        let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(500) as usize;
        let all: Vec<String> = game.names().into_iter().filter(|n| wc3_server::glob::match_name(mask.as_bytes(), n.to_lowercase().as_bytes())).collect();
        return Ok(json!({"total": all.len(), "names": all.iter().skip(offset).take(limit).collect::<Vec<_>>()}));
    }
    let names = args.get("names").and_then(Value::as_array).ok_or("`names` or `mask` is needed")?;
    let found: Vec<Value> = names
        .iter()
        .filter_map(Value::as_str)
        .map(|n| {
            let n = n.replace('/', "\\");
            match lookup(&game, &n, kind) {
                Some((name, data, from)) => {
                    let mut o = json!({"path": n, "found": true, "from": source(&from), "size": data.len()});
                    let there = game.name_of(&name);
                    if there != name {
                        o["from"]["name"] = json!(there);
                    }
                    if name != n {
                        o["name"] = json!(name);
                    }
                    o
                }
                None => json!({"path": n, "found": false}),
            }
        })
        .collect();
    Ok(json!({"files": found}))
}

fn path(args: &Value) -> Result<Value, String> {
    let file = crate::source::arg_str(args, "file")?;
    let file = std::path::absolute(file).map_err(|e| format!("{file}: {e}"))?;
    let lookup = crate::source::lookup(args);
    if lookup.roots.is_empty() {
        return Err(format!("no map's folders to look in: {}", crate::source::layers_named(args)));
    }
    Ok(json!({"path": lookup.path_of(&file, kind_arg(args)?)?}))
}

/// A path a map names, and where.
struct Named {
    path: String,
    kind: Res,
    at: String,
}

/// The resource kind a field of type `ty` names.
fn field_kind(ty: &str) -> Option<Res> {
    match ty {
        "icon" | "texture" | "pathingTexture" => Some(Res::Texture),
        "model" | "modelList" => Some(Res::Model),
        _ => None,
    }
}

/// Not a path: nothing, the editor's "none", or an extension alone
/// (`.mdl`: a model of no name, the map's way to show none).
fn no_path(v: &str) -> bool {
    let v = v.trim();
    let file = v.rsplit(['\\', '/']).next().unwrap_or(v);
    v.is_empty() || v == "_" || v == "-" || v.eq_ignore_ascii_case("none") || v.starts_with("TRIGSTR_") || resource::stem(file).is_empty()
}

/// The object data's models, icons and textures the map sets.
fn object_paths(game: &Game, args: &Value, out: &mut Vec<Named>) {
    let lookup = crate::source::lookup(args);
    let types = wc3_editor::types::Types::load(game);
    for kind in wc3_editor::objdata::KINDS {
        let file = wc3_editor::objdata::file_name(kind);
        let Some(data) = game.read(&file).and_then(|(b, _)| w3abdhqtu_rs::parse(&b, kind).ok()) else { continue };
        let meta = wc3_server::objects::metadata(&lookup, kind);
        for o in data.originals.iter().chain(&data.customs) {
            let id = if o.id.is_none() { o.base } else { o.id };
            for m in o.mods() {
                let Some(f) = meta.get(m.field) else { continue };
                let Some(res) = field_kind(&f.ty) else { continue };
                let w3abdhqtu_rs::Value::Str(v) = &m.value else { continue };
                // A doodad's or destructable's model may be one of
                // variations (Barricade0.mdx): the first, as it's drawn.
                let placed = matches!(kind, w3abdhqtu_rs::Kind::Doodad | w3abdhqtu_rs::Kind::Destructable) && res == Res::Model && f.key.eq_ignore_ascii_case("file");
                let drawn = placed.then(|| wc3_editor::placed::model_of(&types, id, 0, false)).flatten().and_then(|m| m.paths).unwrap_or_default();
                let drawn = drawn.iter().find(|p| game.find_resource(p, Res::Model).is_some()).or(drawn.first());
                for part in v.split(',').filter(|p| !no_path(p)) {
                    let level = if m.level > 0 { format!("[{}]", m.level) } else { String::new() };
                    let part = part.trim();
                    let path = drawn.cloned().unwrap_or_else(|| part.to_string());
                    out.push(Named { path, kind: res, at: format!("{file} {id} {}{level}", m.field) });
                }
            }
        }
    }
}

/// The sounds' files (`war3map.w3s`).
fn sound_paths(game: &Game, out: &mut Vec<Named>) {
    let Some(sounds) = game.read("war3map.w3s").and_then(|(b, _)| w3s_rs::parse(&b).ok()) else { return };
    for s in &sounds.sounds {
        for part in s.file.split(';').filter(|p| !no_path(p)) {
            out.push(Named { path: part.trim().to_string(), kind: Res::Sound, at: format!("war3map.w3s {}", s.name) });
        }
    }
}

/// The paths in the map's script: string literals with a resource's
/// extension (`;` between a music list's files).
fn script_paths(game: &Game, out: &mut Vec<Named>) {
    let Some((name, text)) = ["war3map.j", "Scripts\\war3map.j", "war3map.lua"].iter().find_map(|n| game.read(n).map(|(b, _)| (*n, wc3_server::document::decode(b)))) else { return };
    let language = if name.ends_with(".lua") { Language::Lua } else { Language::Jass };
    for lit in wc3_server::analysis::literals(&Document::new(language, 0, text, None), None) {
        for part in lit.text.split(';') {
            let part = part.trim();
            let kind = resource::Kind::of(part).or_else(|| part.to_ascii_lowercase().ends_with(".mp3").then_some(Res::Sound));
            if let Some(kind) = kind {
                out.push(Named { path: part.to_string(), kind, at: format!("{name}:{}", lit.span.start_line) });
            }
        }
    }
}

fn missing(args: &Value) -> Result<Value, String> {
    let game = open(args)?;
    let mut named = Vec::new();
    object_paths(&game, args, &mut named);
    sound_paths(&game, &mut named);
    script_paths(&game, &mut named);
    let checked = named.len();
    let mut seen = std::collections::HashMap::<(String, u8), bool>::new();
    let missing: Vec<Value> = named
        .into_iter()
        .filter(|n| {
            let key = (n.path.to_ascii_lowercase().replace('/', "\\"), n.kind as u8);
            let path = key.0.clone();
            !*seen.entry(key).or_insert_with(|| game.find_resource(&path, n.kind).is_some())
        })
        .map(|n| json!({"path": n.path, "kind": format!("{:?}", n.kind).to_lowercase(), "at": n.at}))
        .collect();
    Ok(json!({"checked": checked, "missing": missing}))
}

#[cfg(test)]
#[path = "files.test.rs"]
mod tests;
