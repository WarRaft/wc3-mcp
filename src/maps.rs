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
            "description": "Makes a project in a folder, as the extension's New Project does: wc3.bni saying what each section is for ([project] game=, [map] root=, [code] sources=, [build], [icons], [test]) and root/, its root (map_new makes a map's files there). With `map` (a .w3x/.w3m in the folder): the map as it was kept in .backup/, the project's own copy map.w3x (map.w3m) the lowest root, root/ over it (map_to_folder takes its files out into root/). With `keep` too the map isn't renamed and is the one root (no root/): it stays a .w3x edited in World Editor, the code goes in src/ (wct_extract takes what its triggers have there), a build puts them together. .gitignore made or the lines it lacks added: .DS_Store, build/, .wc3/, wc3.local.bni; with a map .backup/, and map.w3x itself over 90 MB. The game's folder is written in wc3.local.bni (one person's own, out of the repository). A map whose script is AngelScript (war3map.as): [build] script=as and [test] ujapi=1. `moved` in the answer: where the map went and its copy. A folder that's a project already, a map in .backup/, a game folder that isn't one: errors.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project's folder (made when missing)"},
                "game": {"type": "string", "description": "The game's folder (Warcraft III 1.26, a Reforged install, UjAPI: War3.mpq, War3x.mpq, War3Patch.mpq or .build.info in it); left out, a comment says where it goes"},
                "map": {"type": "string", "description": "A map in the folder to make the project of: its path, or its name in the folder"},
                "keep": {"type": "boolean", "description": "The map stays the .w3x it is, under its own name: the project's one root, edited in World Editor, its code in src/ (default false)"},
            }, "required": ["path"]},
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
            "inputSchema": {"type": "object", "properties": {"path": {"type": "string", "description": "The .w3x / .w3m"}}, "required": ["path"]},
        },
        {
            "name": "map_names",
            "description": "Finds the names of a map's files again (a protected map's: storm-rs's names, as the extension's Restore (listfile)): what the map's files name (scripts, object data, models' textures ...), the game's and the project's layers' names; `deep` tries every string of the map with every extension too (slower). Lists what it found and how many are still nameless; `write` makes its (listfile) every name.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .w3x / .w3m"},
                "deep": {"type": "boolean"},
                "write": {"type": "boolean", "description": "The (listfile) written with them"},
            }, "required": ["path"]},
        },
        {
            "name": "map_to_folder",
            "description": "Writes a map's named files into a folder (default: beside it, its name without the extension), as the extension's Convert Map to Folder: a map as files, for version control. The project's [map] root= the folder in the map's place; with every file named, the map's own root= line gone (the map can be deleted), else the map kept under the folder for its nameless files. A folder with files only with `overwrite`.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .w3x / .w3m"},
                "dir": {"type": "string"},
                "overwrite": {"type": "boolean"},
            }, "required": ["path"]},
        },
        {
            "name": "map_text",
            "description": "A map's binary files kept on disk as their text, for version control, and back (the extension's Convert to Text, Convert to Binary): war3map.w3u.bni in place of war3map.w3u, the same map to the build, the World Editor and the tools of those files (obj_*, w3r_* ...), which write whichever there is, in a text only the lines that change. Which: object data (.w3u .w3t .w3b .w3d .w3a .w3h .w3q), the map's info (.w3i), regions (.w3r), cameras (.w3c), sounds (.w3s), the import list (.imp), AI files (.wai), what's placed (war3map.doo, war3mapUnits.doo), the terrain (war3map.w3e: its header war3map.w3e.bni, its points war3map.w3e.bin beside it), the pathing (war3map.wpm: only what's painted over what the terrain and the doodads make, which is made whenever it's read). The other form goes only when the new one gives the same file back, byte for byte; comments of a text are lost in the binary. To text, .gitattributes is written too. `files` in the answer: from, to, and `error` where one stays as it was; `both`: the other form is there already, `replace` makes it anew.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "A file; a folder (every one in it); a project's folder or wc3.bni (its folder roots)"},
                "to": {"type": "string", "enum": ["text", "binary"]},
                "replace": {"type": "boolean", "description": "Over the other form when both are there (false)"},
            }, "required": ["path", "to"]},
        },
        {
            "name": "map_check_we",
            "description": "Checks our tools against the original World Editor (1.26a's worldedit.exe, run with no window by wc3-we; 10 to 60 s a map): it opens and saves each map, then of what it saved each file we read is written back and must be the same bytes, the pathing and minimap icons (and, asked, the shadows) are made anew, and the map is built, its war3map.j compared with World Editor's function by function. Gives per map what's the same and what differs. The maps aren't changed.",
            "inputSchema": {"type": "object", "properties": {
                "maps": {"type": "array", "items": {"type": "string"}, "description": "Maps (.w3x, .w3m), folders of them, or an archive of the game's with maps in it (War3.mpq)"},
                "game": {"type": "string", "description": "1.26a's folder, with worldedit.exe; left out, the game= folder of the first map's project that has it"},
                "shadows": {"type": "boolean", "description": "Compare the baked shadows (war3map.shd) too: World Editor bakes them first, 3 to 45 minutes a map (false)"},
                "jobs": {"type": "integer", "description": "Maps at a time (4)"},
                "keep": {"type": "string", "description": "A folder to keep each map as World Editor saved it"},
                "limit": {"type": "integer", "description": "Differing functions shown a map (10)"},
            }, "required": ["maps"]},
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
        "map_text" => map_text(args),
        "map_check_we" => check_we(args),
        _ => return None,
    })
}

fn map_text(args: &Value) -> Result<Value, String> {
    let path = PathBuf::from(crate::source::arg_str(args, "path")?);
    let text = match crate::source::arg_str(args, "to")? {
        "text" => true,
        "binary" => false,
        other => return Err(format!("`to` is text or binary, not {other}")),
    };
    let replace = args.get("replace").and_then(Value::as_bool).unwrap_or(false);
    let is_project = wc3_server::project::is_manifest(&path) || path.join(wc3_server::project::MANIFEST).is_file();
    let manifest = if is_project { wc3_server::project::find_manifest(&path.join("x")).or_else(|| wc3_server::project::find_manifest(&path)) } else { wc3_server::project::find_manifest(&path) };
    let folders = match (&manifest, is_project) {
        (Some(m), true) => {
            let dir = m.parent().unwrap_or(Path::new(""));
            let (p, _) = wc3_server::project::load(dir, &std::fs::read_to_string(m).map_err(|e| format!("{}: {e}", m.display()))?);
            let roots: Vec<PathBuf> = p.roots.iter().filter(|r| r.is_dir()).cloned().collect();
            if roots.is_empty() {
                return Err(format!("{}: no folder among its roots: a map's archive holds the game's files alone (map_to_folder first)", m.display()));
            }
            roots
        }
        _ => vec![path.clone()],
    };
    // The game's tables, which name the fields: opened once.
    let game = crate::source::lookup(args).open().0;
    let mut done = Vec::new();
    for f in &folders {
        done.extend(wc3_server::text_form::convert(f, text, replace, &game)?);
    }
    let mut attributes = Value::Null;
    if text && done.iter().any(|d| d.error.is_none()) {
        let at = match &manifest {
            Some(m) => m.parent().unwrap_or(Path::new("")).to_path_buf(),
            None if path.is_dir() => path.clone(),
            None => path.parent().unwrap_or(Path::new("")).to_path_buf(),
        };
        if wc3_server::text_form::attributes(&at)? {
            attributes = json!(at.join(".gitattributes"));
        }
    }
    let files: Vec<Value> = done
        .iter()
        .map(|d| match &d.error {
            None => json!({"from": d.from, "to": d.to}),
            Some(e) => json!({"from": d.from, "to": d.to, "error": e, "both": d.both}),
        })
        .collect();
    Ok(json!({"converted": done.iter().filter(|d| d.error.is_none()).count(), "files": files, "gitattributes": attributes}))
}

fn check_we(args: &Value) -> Result<Value, String> {
    use wc3_editor::check_we::{check, game_for};
    let path = |k: &str| args.get(k).and_then(Value::as_str).map(std::path::PathBuf::from);
    let maps: Vec<std::path::PathBuf> = args.get("maps").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(Into::into).collect();
    let first = maps.first().ok_or("`maps` names none")?;
    let number = |k: &str, d: u64| args.get(k).and_then(Value::as_u64).unwrap_or(d) as usize;
    let game = game_for(path("game").as_deref(), first.parent().unwrap_or(first))?;
    let all = check(&game, &maps, args.get("shadows").and_then(Value::as_bool).unwrap_or(false), number("jobs", 4), path("keep").as_deref(), &|_| {})?;
    Ok(json!({"maps": all.len(), "same": all.iter().filter(|c| c.same()).count(), "checked": all.iter().map(|c| c.json(number("limit", 10))).collect::<Vec<_>>()}))
}

/// A value as `wc3.bni` writes it: as it is, or quoted as a JASS string.
fn value(v: &str) -> String {
    if !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || "_./:-".contains(c)) { v.to_string() } else { format!("\"{}\"", v.replace('\\', "\\\\").replace('"', "\\\"")) }
}

/// `wc3.bni`'s text, the template filled.
/// `out`: the built map's name in build/.
/// `angelscript`: the map's script is its author's AngelScript, for UjAPI.
pub fn manifest(game: Option<&str>, roots: &[&str], code: Option<&str>, out: &str, icons: bool, angelscript: bool) -> String {
    let roots = if roots.is_empty() { "// root=root".to_string() } else { roots.iter().map(|r| format!("root={}", value(r))).collect::<Vec<_>>().join("\n") };
    TEMPLATE
        .replace("{game}", &game.map_or("// game=\"C:/Games/Warcraft III\"".into(), |g| format!("game={}", value(g))))
        .replace("{root}", &roots)
        .replace("{code}", &code.map_or("// sources=src".into(), |c| format!("sources={}", value(c))))
        .replace("{out}", &value(&format!("build/{out}")))
        .replace("{script}", if angelscript { AS_BUILD } else { "" })
        .replace("{test}", if angelscript { AS_TEST } else { "// [test]" })
        .replace("{icons}", if icons { "source=icons" } else { "// source=icons" })
}

/// `[build]`'s and `[test]`'s lines of a map in AngelScript (the
/// extension's `project-new.js` writes the same).
const AS_BUILD: &str = "// AngelScript: a war3map.as in a root is kept as it is; one in [code]\n// sources= is one script with what the build makes (gg_unit_ ... seen in it).\nscript=as\n";
const AS_TEST: &str = "// The map's script is AngelScript, made for UjAPI: run with it (ujapi=0: by\n// wc3-run itself, with its natives in place of UjAPI's).\n[test]\nujapi=1";

/// The project's folder root (the map's files).
const ROOT: &str = "root";
/// Where a map a project was made of is kept as it was.
const BACKUP: &str = ".backup";
/// Ours, out of version control.
const IGNORED: [&str; 4] = [".DS_Store", "build/", ".wc3/", wc3_server::project::LOCAL];
/// A map this big stays out of version control (GitHub refuses over 100 MB).
const BIG: u64 = 90 << 20;

/// What a new `wc3.local.bni` begins with (the extension's `project.js`).
const LOCAL_HEAD: &str = "// My own settings of this project, kept out of the repository (.gitignore).\n// A section here replaces the same section of wc3.bni whole.\n";

/// `.gitignore` made, or the lines it lacks added (its own kept).
fn ignore(project: &Path, lines: &[String]) -> std::io::Result<()> {
    let file = project.join(".gitignore");
    let was = std::fs::read_to_string(&file).unwrap_or_default();
    let has: std::collections::HashSet<&str> = was.lines().map(str::trim).collect();
    let add: Vec<&String> = lines.iter().filter(|l| !has.contains(l.as_str())).collect();
    if add.is_empty() && file.exists() {
        return Ok(());
    }
    let sep = if !was.is_empty() && !was.ends_with('\n') { "\n" } else { "" };
    std::fs::write(&file, format!("{was}{sep}{}", add.iter().map(|l| format!("{l}\n")).collect::<String>()))
}

fn project_new(args: &Value) -> Result<Value, String> {
    let folder = PathBuf::from(crate::source::arg_str(args, "path")?);
    let manifest_file = folder.join(wc3_server::project::MANIFEST);
    if manifest_file.exists() {
        return Err(format!("{} is a project already", folder.display()));
    }
    let game = args.get("game").and_then(Value::as_str);
    if let Some(g) = game.map(Path::new).filter(|g| !wc3_server::game_folder::is_game(g)) {
        return Err(wc3_server::game_folder::not_a_game(g));
    }
    let io = |e: std::io::Error| e.to_string();
    let mut ignored: Vec<String> = IGNORED.iter().map(|s| s.to_string()).collect();
    let keep = args.get("map").is_some() && args.get("keep").and_then(Value::as_bool).unwrap_or(false);
    let (mut angelscript, mut moved) = (false, Value::Null);
    let (made, roots): (Vec<String>, Vec<String>) = match args.get("map").and_then(Value::as_str) {
        Some(map) => {
            // As given, else by the project's folder.
            let given = Path::new(map);
            let within = folder.join(given);
            // (A server run in the folder itself finds both: in the folder.)
            let map = if within.is_file() { within.as_path() } else { given };
            if !map.is_file() {
                return Err(format!("{}: no such map (a path of its own, or one in {})", given.display(), folder.display()));
            }
            let name = map.file_name().map(|n| n.to_string_lossy().into_owned()).ok_or("`map` has no name")?;
            if map.parent().and_then(|p| p.file_name()).is_some_and(|n| n == BACKUP) {
                return Err(format!("{} is a backup a project keeps as the map was", map.display()));
            }
            if map.parent().map(|p| p.canonicalize().ok()) != Some(folder.canonicalize().ok()) {
                return Err(format!("{} isn't in {}: a project's map is in its folder", map.display(), folder.display()));
            }
            let ext = map.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_else(|| "w3x".into());
            let base = if keep { name.clone() } else { format!("map.{ext}") };
            let same = keep || name.to_lowercase() == base;
            if !same && folder.join(&base).exists() {
                return Err(format!("{} is there already: the project's map would be it", folder.join(&base).display()));
            }
            // The original kept as it was; the project's own copy the lowest root.
            let backup = back_up(&folder, map, false)?;
            angelscript = wc3_server::map::angelscript_of(map).is_some();
            moved = json!({"from": map, "to": if same { map.to_path_buf() } else { folder.join(&base) }, "kept_as_it_was": backup, "note": if same { "the project's map is the map itself; its copy as it was is in .backup/, out of version control" } else { "the map was renamed: its old path is gone (deleted, to git, when it was in it); its copy as it was is in .backup/, out of version control" }});
            if !same {
                std::fs::rename(map, folder.join(&base)).map_err(io)?;
            }
            ignored.push(format!("{BACKUP}/"));
            if std::fs::metadata(&backup).map(|m| m.len()).unwrap_or(0) > BIG {
                ignored.push(format!("/{base}"));
            }
            let kept = format!("{BACKUP}/{}", backup.file_name().unwrap_or_default().to_string_lossy());
            if keep {
                (vec!["wc3.bni".into(), kept, "src/".into()], vec![base])
            } else {
                (vec!["wc3.bni".into(), base.clone(), kept, format!("{ROOT}/")], vec![base, ROOT.into()])
            }
        }
        None => (vec!["wc3.bni".into(), format!("{ROOT}/")], vec![ROOT.into()]),
    };
    std::fs::create_dir_all(folder.join(if keep { "src" } else { ROOT })).map_err(io)?;
    let roots: Vec<&str> = roots.iter().map(String::as_str).collect();
    // A game elsewhere on this computer is this person's: in wc3.local.bni.
    let own = game.filter(|g| Path::new(g).is_absolute());
    std::fs::write(&manifest_file, manifest(game.filter(|_| own.is_none()), &roots, keep.then_some("src"), if keep { roots[0] } else { "map.w3x" }, false, angelscript)).map_err(io)?;
    if let Some(g) = own {
        let local = folder.join(wc3_server::project::LOCAL);
        std::fs::write(&local, format!("{LOCAL_HEAD}\n[project]\ngame={}\n", value(g))).map_err(io)?;
    }
    ignore(&folder, &ignored).map_err(io)?;
    // An AI agent in the project finds the server: `.mcp.json` names `wc3`
    // where no update moves it (`crate::connect`).
    let mut made = made;
    if own.is_some() {
        made.push(wc3_server::project::LOCAL.into());
    }
    let mut connect = Vec::new();
    let mut restart = Value::Null;
    match crate::connect::mcp_json(&folder) {
        Ok(true) => {
            made.push(".mcp.json".into());
            restart = json!(crate::connect::NEXT);
        }
        Ok(false) => {}
        Err(e) => connect.push(e),
    }
    if let Err(e) = crate::connect::install() {
        connect.push(format!(".mcp.json names {}, which isn't there: {e}", crate::connect::command()));
    }
    Ok(json!({"project": folder, "made": made, "moved": moved, "angelscript": angelscript, "warnings": connect, "agents": restart, "next": if keep { "wct_extract to take the code of the map's triggers into src/; code there, then project_build" } else if args.get("map").is_some() { "map_to_folder to take the map's files out into root/" } else { "map_new to make its map in root/" }}))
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
    let map = crate::source::arg_str(args, "path")?;
    fs_json(wc3_server::mapfs::MapFs::default().info(Path::new(map)))
}

fn map_names(args: &Value) -> Result<Value, String> {
    let map = crate::source::arg_str(args, "path")?;
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    fs_json(wc3_server::mapfs::MapFs::default().restore_names(Path::new(map), flag("write"), flag("deep")))
}

/// The folder root over the map: the first root after it that's a folder
/// (file roots, a `(listfile)`, between them passed over); with none, in a
/// project, `root/` made and written right under the map (under the file
/// roots right over it), as the editor's Convert to Folder does.
fn folder_over(map: &Path) -> Option<PathBuf> {
    let manifest = wc3_server::project::find_manifest(map)?;
    let project = manifest.parent()?;
    let (p, _) = wc3_server::project::load(project, &std::fs::read_to_string(&manifest).ok()?);
    let map = wc3_server::project::normalize(map);
    let i = p.roots.iter().position(|r| *r == map)?;
    let is_file = |r: &PathBuf| r.is_file() && !wc3_server::map::is_map_name(r);
    if let Some(over) = p.roots[i + 1..].iter().find(|r| !is_file(r) && !wc3_server::map::is_map_name(r)) {
        return Some(over.clone());
    }
    let mut anchor = i;
    while p.roots.get(anchor + 1).is_some_and(is_file) {
        anchor += 1;
    }
    let folder = project.join("root");
    wc3_server::project::add_root_after(&p, &p.roots[anchor], &folder).ok()?;
    std::fs::create_dir_all(&folder).ok()?;
    Some(folder)
}

fn map_to_folder(args: &Value) -> Result<Value, String> {
    let map = PathBuf::from(crate::source::arg_str(args, "path")?);
    // Into the folder root over it (root/ made when it has none), else,
    // outside a project, a folder beside it of its name.
    let over = folder_over(&map);
    let folder = args.get("dir").and_then(Value::as_str).map(PathBuf::from).or_else(|| over.clone()).unwrap_or_else(|| map.with_extension(""));
    let overwrite = args.get("overwrite").and_then(Value::as_bool).unwrap_or(false);
    let busy = std::fs::read_dir(&folder).map(|mut d| d.next().is_some()).unwrap_or(false);
    if busy && !overwrite {
        return Err(format!("{} has files: `overwrite` to write over them", folder.display()));
    }
    // In a project, the map as it was first: in .backup/.
    let manifest = wc3_server::project::find_manifest(&map);
    let backup = match &manifest {
        Some(m) => Some(back_up(m.parent().unwrap_or(Path::new("")), &map, true)?),
        None => None,
    };
    // Its (listfile) root over it (read before the map's line changes).
    let listfile = manifest.as_ref().and_then(|_| listfile_over(&map));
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
                // A root already (the folder over it): not named again.
                if over.as_ref() != Some(&wc3_server::project::normalize(&folder)) {
                    lines.push(format!("root={}", value(&rel(&folder))));
                }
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
    // The names taken out leave its (listfile); emptied (or the map
    // emptied), it goes with its root=. An emptied map goes too (its copy
    // in .backup/).
    let mut listfile_gone = false;
    if let (Some(file), Some(manifest)) = (&listfile, &manifest) {
        let taken: std::collections::HashSet<String> = done["taken"].as_array().into_iter().flatten().filter_map(Value::as_str).map(|n| n.to_ascii_lowercase().replace('/', "\\")).collect();
        let text = std::fs::read(file).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let left: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !taken.contains(&l.to_ascii_lowercase().replace('/', "\\"))).collect();
        if unnamed > 0 && !left.is_empty() {
            std::fs::write(file, left.join("\r\n") + "\r\n").map_err(|e| e.to_string())?;
        } else {
            drop_root(manifest, file)?;
            std::fs::remove_file(file).map_err(|e| e.to_string())?;
            listfile_gone = true;
        }
    }
    let map_gone = unnamed == 0 && backup.is_some();
    if map_gone {
        std::fs::remove_file(&map).map_err(|e| e.to_string())?;
    }
    Ok(json!({
        "folder": folder, "written": done["written"], "unnamed": unnamed, "root": root, "backup": backup,
        "listfile": listfile.map(|f| if listfile_gone { json!("removed: emptied") } else { json!(f) }),
        "map": if unnamed > 0 { "kept: the files written taken out of it, those without a name stay" } else if map_gone { "emptied: removed (its copy in .backup/)" } else { "every file named: it can be deleted" },
    }))
}

/// A copy of `map` in the project's `.backup/`, named by when it was
/// made: `YYYY-MM-DD_HH:MM:SS_<its name>` (local time; on Windows, which
/// takes no `:` in a name, `HH-MM-SS`), ` (2)` ... when the second is
/// taken; `.backup/` in its `.gitignore` (`ignored`), as the editor does.
pub(crate) fn back_up(project: &Path, map: &Path, ignored: bool) -> Result<PathBuf, String> {
    let dir = project.join(BACKUP);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let stamp = chrono::Local::now().format(if cfg!(windows) { "%Y-%m-%d_%H-%M-%S" } else { "%Y-%m-%d_%H:%M:%S" }).to_string();
    let stem = map.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let ext = map.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    // One the same there already (project_new's, a minute ago): it's enough.
    let size = |p: &Path| std::fs::metadata(p).map(|m| m.len()).ok();
    let there = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && size(p) == size(map));
    if let Some(same) = there.into_iter().find(|p| std::fs::read(p).ok() == std::fs::read(map).ok()) {
        return Ok(same);
    }
    let mut to = dir.join(format!("{stamp}_{stem}{ext}"));
    let mut n = 2;
    while to.exists() {
        to = dir.join(format!("{stamp}_{stem} ({n}){ext}"));
        n += 1;
    }
    std::fs::copy(map, &to).map_err(|e| e.to_string())?;
    if ignored {
        ignore(project, &[format!("{BACKUP}/")]).map_err(|e| e.to_string())?;
    }
    Ok(to)
}

/// The map's `(listfile)` root: a file root of that name right over it,
/// before any folder root.
fn listfile_over(map: &Path) -> Option<PathBuf> {
    let manifest = wc3_server::project::find_manifest(map)?;
    let (p, _) = wc3_server::project::load(manifest.parent()?, &std::fs::read_to_string(&manifest).ok()?);
    let map = wc3_server::project::normalize(map);
    let i = p.roots.iter().position(|r| *r == map)?;
    p.roots[i + 1..]
        .iter()
        .take_while(|r| r.is_file() && !wc3_server::map::is_map_name(r))
        .find(|r| r.file_name().is_some_and(|n| n.eq_ignore_ascii_case("(listfile)")))
        .cloned()
}

/// The root `root`'s `root=` line taken out of `manifest`.
fn drop_root(manifest: &Path, root: &Path) -> Result<(), String> {
    let project = manifest.parent().unwrap_or(Path::new(""));
    let src = std::fs::read_to_string(manifest).map_err(|e| e.to_string())?;
    let root = wc3_server::project::normalize(root);
    let mut gone = false;
    let lines: Vec<&str> = src
        .lines()
        .filter(|line| {
            let hit = !gone && line.trim().strip_prefix("root").map(str::trim_start).and_then(|r| r.strip_prefix('=')).is_some_and(|v| wc3_server::project::resolve(project, v.trim().trim_matches('"')) == root);
            gone |= hit;
            !hit
        })
        .collect();
    std::fs::write(manifest, lines.join("\n") + "\n").map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "maps.test.rs"]
mod tests;
