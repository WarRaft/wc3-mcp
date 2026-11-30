//! Projects and maps as the extension makes them:
//!
//! - `project_new`: a project (`wc3.bni` saying what each section is for,
//!   the extension's template; `map/`, `src/`, `icons/`), empty or of a
//!   map (the map its root);
//! - `map_new`: a new map's World Editor files in a root, of a tileset
//!   (`wc3_editor::newmap::make`, the World Editor's New Map);
//! - `map_info`: a map's `HM3W` header (what the lobby shows) and how many
//!   of its files have a name;
//! - `map_names`: the names of a map's files found again (a protected
//!   map's), its `(listfile)` made them when asked;
//! - `map_to_folder`: a map's named files written into a folder, the
//!   project's root the folder in the map's place.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// `wc3.bni`'s template: the extension's (`project-new.js` fills it too).
const TEMPLATE: &str = include_str!("../../wc3-rs/extension/wc3.bni.template");

pub fn tools() -> Value {
    json!([
        {
            "name": "project_new",
            "description": "Makes a project in a folder, as the extension's New Project does: wc3.bni saying what each section is for ([project] game=, [map] root=, [code] sources=, [build], [icons], [test]), and its folders. Empty: map/ (the map's root: map_new makes its files), src/, icons/, a .gitignore of build/ and .wc3/. With `map` (a .w3x/.w3m in the folder): that map its root (map_to_folder makes it a folder after). A folder that's a project already is an error.",
            "inputSchema": {"type": "object", "properties": {
                "folder": {"type": "string", "description": "The project's folder (made when missing)"},
                "game": {"type": "string", "description": "The game's folder (Warcraft III 1.26, a Reforged install, UjAPI); left out, a comment says where it goes"},
                "map": {"type": "string", "description": "A map in the folder to make the project of"},
            }, "required": ["folder"]},
        },
        {
            "name": "map_new",
            "description": "Makes a new map's files (World Editor's: war3map.w3e, .w3i, .wts, .doo, Units.doo ...) in a project's root, as the World Editor's New Map: `width` by `height` cells of a tileset (its letter: L Lordaeron Summer, N Northrend, A Ashenvale, B Barrens ... as the game's UI\\WorldEditData.txt [TileSets] has them), the ground one of its tiles (the first when left out); classic or Reforged by the project's game. Files there already are kept. Then w3e_brush, w3e_tiles, doo_new ... change it, map_derive makes its pathing and minimap.",
            "inputSchema": {"type": "object", "properties": {
                "project": {"type": "string", "description": "The project's folder (its wc3.bni)"},
                "into": {"type": "string", "description": "The root to make it in (as [map] root= names it, or its path); the first when left out"},
                "width": {"type": "integer", "minimum": 32, "maximum": 480, "description": "Cells across, a multiple of 32 (default 64)"},
                "height": {"type": "integer", "minimum": 32, "maximum": 480, "description": "Cells up, a multiple of 32 (default 64)"},
                "tileset": {"type": "string", "description": "Its letter (default L)"},
                "fill": {"type": "string", "description": "The ground's tile: Lgrs, Nsnw ... (default the tileset's first)"},
            }, "required": ["project"]},
        },
        {
            "name": "map_info",
            "description": "A map's HM3W header (the name, flags and player count the game's lobby shows: the game doesn't read war3map.w3i for them) and how many of its files have a name and how many don't (a protected map's).",
            "inputSchema": {"type": "object", "properties": {"map": {"type": "string", "description": "The .w3x / .w3m"}}, "required": ["map"]},
        },
        {
            "name": "map_names",
            "description": "Finds the names of a map's files again (a protected map's: storm-rs's names, as the extension's Restore (listfile)): what the map's files name (scripts, object data, models' textures ...), the game's and the project's layers' names; `deep` tries every string of the map with every extension too (slower). Lists what it found and how many are still nameless; `write` makes its (listfile) every name.",
            "inputSchema": {"type": "object", "properties": {
                "map": {"type": "string", "description": "The .w3x / .w3m"},
                "deep": {"type": "boolean"},
                "write": {"type": "boolean", "description": "The (listfile) written with them"},
            }, "required": ["map"]},
        },
        {
            "name": "map_to_folder",
            "description": "Writes a map's named files into a folder (default: beside it, its name without the extension), as the extension's Convert Map to Folder: a map as files, for version control. The project's [map] root= the folder in the map's place; with every file named, the map's own root= line gone (the map can be deleted), else the map kept under the folder for its nameless files. A folder with files only with `overwrite`.",
            "inputSchema": {"type": "object", "properties": {
                "map": {"type": "string", "description": "The .w3x / .w3m"},
                "folder": {"type": "string"},
                "overwrite": {"type": "boolean"},
            }, "required": ["map"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "project_new" => project_new(args),
        "map_new" => map_new(args),
        "map_info" => map_info(args),
        "map_names" => map_names(args),
        "map_to_folder" => map_to_folder(args),
        _ => return None,
    })
}

/// A value as `wc3.bni` writes it: as it is, or quoted as a JASS string.
fn value(v: &str) -> String {
    if !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "_./:-".contains(c)) { v.to_string() } else { format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"")) }
}

/// `wc3.bni`'s text, the template filled.
pub fn manifest(game: Option<&str>, root: Option<&str>, code: Option<&str>, icons: bool) -> String {
    TEMPLATE
        .replace("{game}", &game.map_or("// game=\"C:/Games/Warcraft III\"".into(), |g| format!("game={}", value(g))))
        .replace("{root}", &root.map_or("// root=map".into(), |r| format!("root={}", value(r))))
        .replace("{code}", &code.map_or("// sources=src".into(), |c| format!("sources={}", value(c))))
        .replace("{icons}", if icons { "source=icons" } else { "// source=icons" })
}

fn project_new(args: &Value) -> Result<Value, String> {
    let folder = PathBuf::from(crate::source::arg_str(args, "folder")?);
    let manifest_file = folder.join(wc3_server::project::MANIFEST);
    if manifest_file.exists() {
        return Err(format!("{} is a project already", folder.display()));
    }
    let game = args.get("game").and_then(Value::as_str);
    let io = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(&folder).map_err(io)?;
    let made: Vec<&str> = match args.get("map").and_then(Value::as_str) {
        Some(map) => {
            let map = Path::new(map);
            let name = map.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or("`map` has no name")?;
            if map.parent().map(|p| p.canonicalize().ok()) != Some(folder.canonicalize().ok()) {
                return Err(format!("{} isn't in {}: a project's map is in its folder", map.display(), folder.display()));
            }
            std::fs::write(&manifest_file, manifest(game, Some(&name), None, false)).map_err(io)?;
            vec!["wc3.bni"]
        }
        None => {
            for d in ["map", "src", "icons"] {
                std::fs::create_dir_all(folder.join(d)).map_err(io)?;
            }
            std::fs::write(&manifest_file, manifest(game, Some("map"), Some("src"), true)).map_err(io)?;
            vec!["wc3.bni", "map/", "src/", "icons/"]
        }
    };
    let ignore = folder.join(".gitignore");
    if !ignore.exists() {
        std::fs::write(&ignore, "build/\n.wc3/\n").map_err(io)?;
    }
    Ok(json!({"project": folder, "made": made, "next": if args.get("map").is_some() { "map_to_folder to work on its files in a folder" } else { "map_new to make its map" }}))
}

/// One of the project's roots, by `[map] root=`'s spelling or its path.
fn root_of(project: &Path, given: Option<&str>) -> Result<PathBuf, String> {
    let src = std::fs::read_to_string(project.join(wc3_server::project::MANIFEST)).map_err(|e| format!("{}: {e}", project.display()))?;
    let (p, _) = wc3_server::project::load(project, &src);
    match given {
        Some(g) => {
            let r = wc3_server::project::resolve(project, g);
            p.roots.contains(&r).then_some(r).ok_or(format!("`into` {g}: not a root of the map ({})", p.roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ")))
        }
        None => p.roots.first().cloned().ok_or("the project has no [map] root= to make the map in".into()),
    }
}

fn map_new(args: &Value) -> Result<Value, String> {
    let project = PathBuf::from(crate::source::arg_str(args, "project")?);
    let into = root_of(&project, args.get("into").and_then(Value::as_str))?;
    let n = |k: &str, d: u64| args.get(k).and_then(Value::as_u64).unwrap_or(d) as u32;
    let (width, height) = (n("width", 64), n("height", 64));
    if !(32..=480).contains(&width) || !(32..=480).contains(&height) {
        return Err("a map is 32 to 480 cells across and up".into());
    }
    let letter = args.get("tileset").and_then(Value::as_str).and_then(|t| t.chars().next()).unwrap_or('L');
    let fill = args.get("fill").and_then(Value::as_str).unwrap_or("");
    if !into.exists() && !wc3_server::map::is_map_name(&into) {
        std::fs::create_dir_all(&into).map_err(|e| format!("{}: {e}", into.display()))?;
    }
    let made = wc3_editor::newmap::make(&project, &into, width, height, letter, fill)?;
    Ok(json!({"into": into, "width": made.width, "height": made.height, "tileset": (made.tileset as char).to_string(), "fill": made.fill, "ground": made.ground, "cliffs": made.cliffs, "reforged": made.reforged}))
}

fn fs_json(r: Result<Vec<u8>, wc3_server::mapfs::FsError>) -> Result<Value, String> {
    let bytes = r.map_err(|e| format!("{e:?}"))?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

fn map_info(args: &Value) -> Result<Value, String> {
    let map = crate::source::arg_str(args, "map")?;
    fs_json(wc3_server::mapfs::MapFs::default().info(Path::new(map)))
}

fn map_names(args: &Value) -> Result<Value, String> {
    let map = crate::source::arg_str(args, "map")?;
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    fs_json(wc3_server::mapfs::MapFs::default().restore_names(Path::new(map), flag("write"), flag("deep")))
}

fn map_to_folder(args: &Value) -> Result<Value, String> {
    let map = PathBuf::from(crate::source::arg_str(args, "map")?);
    let folder = args.get("folder").and_then(Value::as_str).map(PathBuf::from).unwrap_or_else(|| map.with_extension(""));
    let overwrite = args.get("overwrite").and_then(Value::as_bool).unwrap_or(false);
    let done = match wc3_server::mapfs::MapFs::default().extract(&map, &folder, overwrite) {
        Err(wc3_server::mapfs::FsError::Exists) => return Err(format!("{} has files: `overwrite` to write over them", folder.display())),
        other => fs_json(other)?,
    };
    let unnamed = done["unnamed"].as_u64().unwrap_or(0);
    // The project's root: the folder in the map's place (the map kept
    // under it while files have no name).
    let mut root = Value::Null;
    if let Some(manifest) = wc3_server::project::find_manifest(&map) {
        let project = manifest.parent().unwrap_or(Path::new("")).to_path_buf();
        let src = std::fs::read_to_string(&manifest).map_err(|e| e.to_string())?;
        let rel = |p: &Path| p.strip_prefix(&project).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_else(|_| p.to_string_lossy().into_owned());
        let mut lines: Vec<String> = Vec::new();
        let mut replaced = false;
        for line in src.lines() {
            let t = line.trim();
            let is_map = t.strip_prefix("root").map(str::trim_start).and_then(|r| r.strip_prefix('=')).is_some_and(|v| wc3_server::project::resolve(&project, v.trim().trim_matches('"')) == wc3_server::project::normalize(&map));
            if is_map && !replaced {
                if unnamed > 0 {
                    lines.push(line.to_string());
                }
                lines.push(format!("root={}", value(&rel(&folder))));
                replaced = true;
            } else {
                lines.push(line.to_string());
            }
        }
        if replaced {
            std::fs::write(&manifest, lines.join("\n") + "\n").map_err(|e| e.to_string())?;
            root = json!(rel(&folder));
        }
    }
    Ok(json!({"folder": folder, "written": done["written"], "unnamed": unnamed, "root": root, "map": if unnamed > 0 { "kept: its files without a name stay only in it" } else { "every file named: it can be deleted" }}))
}

#[cfg(test)]
#[path = "maps.test.rs"]
mod tests;
