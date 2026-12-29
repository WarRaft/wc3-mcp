//! The project tools: a project's settings, its `wc3.bni` (what the
//! editor reads: `[project] game=`, `[map] root=`, `[code] sources=`,
//! `[build]`, `[lint]`; see wc3-rs's docs/projects.md). The other
//! tools take their `game` and `roots` from the project of the file they
//! work on when not given (`source::lookup`), so these are for seeing
//! and changing those settings.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::source::arg_str;
use wc3_server::project::{LOCAL, LintSetting, MANIFEST};

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([
        {
            "name": "project_info",
            "description": "A project's settings (wc3.bni, the nearest one in the folder of `path` or above): its game folders and map roots (each: does it exist, a folder or a map), code sources and exclusions, builds, tests (how Test Map runs the game), the language sections ([jass] [vjass] [zinc] [cjass] [lua] [as]: which are on, strict JASS and its files, cJass's features, the dialect a .j file is read in), lint settings, the external tools, the problems of the settings, the manifest's text, that of wc3.local.bni beside it when there's one (one person's own settings, out of the repository: a section it has replaces the manifest's whole); and the editor's files the layers give (UI\\TriggerData.txt ...: from where, and the patches beside them, X.patch.txt changing X by meaning). Change the settings with project_write.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "A project's wc3.bni, or any file or folder in it (a map, a trigger folder)"},
            }, "required": ["path"]},
        },
        {
            "name": "project_write",
            "description": "Writes a project's wc3.bni from its whole text (made if missing), after reading it as the editor does: every error, with its line, and nothing written; warnings come back with what was written. Sections: [project] game= (game folders, lowest first), [map] root= (folders or maps whose top is the map's, lowest first; patches to the editor's files go in a folder root: UI\\TriggerData.patch.txt), [code] sources=, exclude= (masks), [build] name= and [test] name= (several of each, one of each without a name: the default; [test] build=, window=1/0, window_size=800,600, window_pos=10,20 ...: how test_map runs the game), the language sections [jass] enable=, strict=, file= (the strict program's files, in order), vm= (1: the map's JASS run by wc3-run's VM, its war3map.jvm built), string_limit=, concat_limit=, [vjass] [zinc] [cjass] [lua] [as] enable= (1/0; vJASS and Zinc on by default, cJass off; cJass's features by name: [cjass] macros=0 ...; a file's header sets the same keys: // @vjass.enable=0), [lint] <rule>=off|warning|error, [external] NAME=\"program\",\"arg\" (the tools JassHelper's //! external NAME runs on the map built: \"wine\",\"tools/ObjectMerger.exe\" for a Windows one). Paths are against the project's folder.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The wc3.bni, or the project's folder; or its wc3.local.bni (one person's own settings, out of the repository, such as [project] game=: each section in it replaces wc3.bni's whole)"},
                "text": {"type": "string", "description": "The whole text"},
            }, "required": ["path", "text"]},
        },
        {
            "name": "project_build",
            "description": "Builds a project's map (a [build] of its wc3.bni: `out=` where, `build/<name>.w3x` by default; `uglify=1` short names; `inline=1` one-line functions inlined; `dead_code=1` what nothing uses left out; `string_hash=1` StringHash of a literal worked out; `array_size=` the game's JASS_MAX_ARRAY_SIZE, 8192 unless a modified game has more): the map's files from its roots (the last that has a file wins; patches, .trg files, the project's code and wc3.bni left out), and war3map.j made anew of the map's files, its triggers (the project's .trg files, else the roots' war3map.wtg), the map's custom script (war3map.wct) and the project's code (vJASS, Zinc). When the first root is a map, the map built is a copy of it with the rest written in (a protected map's unnamed files stay). Gives where it was written, how many files, the script's lines; or every error, with its file and line, and nothing written. A map's own war3map.as (AngelScript, UjAPI's) is kept as its script with every file it includes; triggers or JASS beside it are an error. The minimap (war3mapMap.blp, war3map.mmp) is made anew: `keep=war3mapMap.blp,war3map.mmp` in [build] keeps the roots' own. `notes` says what was left out.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project's wc3.bni, or any file or folder in it"},
                "name": {"type": "string", "description": "The [build]'s name; the first one when left out"},
                "compare": {"type": "string", "description": "An earlier build to compare the new script with (read before building, so the map about to be written over does): a map (its war3map.j or war3map.jvm) or a .j; `compare` in the answer: functions the same, changed, moved (renamed), only in one, and globals new, gone, of another type; of a map in AngelScript its .as files, the same, changed, only in one"},
            }, "required": ["path"]},
        },
        {
            "name": "test_map",
            "description": "World Editor's Test Map for a project: by its [test] `name`, else the default one (a project may have several: another build, window, game, players), its map built (`build`, else the test's build=, else the default build), copied into the game's folder as Maps\\Test\\WorldEditTestMap.w3x and the game started with it (not waited for): Warcraft III 1.26a (its Game.dll's version checked) by wc3-run, the original Game.dll in a native host, on every system; another version only on Windows, by itself; Reforged runs itself; [test] command= any other way. It runs the game on the user's computer: use it only when the user asks to test or run the map. Gives what was done, or what's wrong (a build's errors: nothing is run; a game that ends failing within 3 s: what it said). The game's output goes to wc3-test-map.log in the system's temporary folder.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project's wc3.bni, or any file or folder in it"},
                "name": {"type": "string", "description": "The [test]'s name; the default one (without a name, else the first) when left out"},
                "build": {"type": "string", "description": "The [build] to run instead of the test's"},
            }, "required": ["path"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "project_info" => info(args),
        "project_write" => write(args),
        "project_build" => build(args),
        "test_map" => {
            let path = std::path::PathBuf::from(crate::source::arg_str(args, "path").unwrap_or_default());
            if let Err(e) = crate::warraft::fetch(&path) {
                return Some(Err(format!("the map's assets: {e}")));
            }
            wc3_server::test_map::run(&path, args.get("name").and_then(Value::as_str), args.get("build").and_then(Value::as_str)).map(|done| json!({"done": done})).map_err(|e| e.join("\n"))
        }
        _ => return None,
    })
}

fn issues(issues: &[wc3_server::project::Issue]) -> Value {
    issues.iter().map(|i| json!({"file": if i.local { LOCAL } else { MANIFEST }, "line": i.line, "level": i.level.as_str(), "message": i.message})).collect()
}

fn info(args: &Value) -> Result<Value, String> {
    let at = PathBuf::from(arg_str(args, "path")?);
    let at = std::path::absolute(&at).unwrap_or(at);
    let (project, manifest, problems) =
        crate::source::load_project(&at).ok_or(format!("{}: no {MANIFEST} in it or above it (project_write makes one)", at.display()))?;
    let text = std::fs::read_to_string(&manifest).unwrap_or_default();
    let place = |p: &Path| {
        let kind = if p.is_dir() { "folder" } else if p.is_file() { "map" } else { "missing" };
        json!({"path": p, "kind": kind})
    };
    let lint: serde_json::Map<String, Value> = project
        .lint
        .iter()
        .chain(&project.lint_groups)
        .map(|(k, v)| {
            let v = match v {
                LintSetting::Off => "off",
                LintSetting::On(level) => level.as_str(),
            };
            (k.clone(), json!(v))
        })
        .collect();
    // The editor's files, as the project's map reads them.
    let lookup = wc3_server::game::Lookup::of(&project);
    let (game, open_errors) = lookup.open();
    let source = |s: wc3_server::game::Source| match s {
        wc3_server::game::Source::Archive(p) | wc3_server::game::Source::File(p) => p,
        wc3_server::game::Source::Storage(folder, name) => folder.join(name),
    };
    let editor: Vec<Value> = wc3_server::names::PATCHED
        .iter()
        .map(|name| {
            let patch = wc3_server::game::patch_name(name);
            json!({
                "file": name,
                "from": game.read(name).map(|(_, s)| source(s)),
                "patch": patch,
                "patch_from": game.read(&patch).map(|(_, s)| source(s)),
            })
        })
        .collect();
    let s = &project.settings;
    let languages = json!({
        "jass": s.jass, "vjass": s.vjass_on(), "zinc": s.zinc_on(), "cjass": s.cjass_on(), "lua": s.lua, "as": s.angelscript,
        "strict": s.strict, "strict_files": project.strict_files.iter().map(|p| place(p)).collect::<Vec<_>>(),
        "cjass_features": s.cjass_features.iter().map(|(f, on)| json!({"feature": f, "on": on})).collect::<Vec<_>>(),
        "jass_dialect": jass_rs::Dialect::of(s).map(|d| d.name()),
    });
    Ok(json!({
        // Of the program answering: an older one than its sources is seen by it.
        "wc3": crate::version(),
        "manifest": manifest,
        "root": project.root,
        // Each game folder: which game, its version, whether Test Map runs it.
        // One that's no game by itself, over one that is, is a layer (UjAPI's
        // files, a mod's), not a mistake.
        "games": project.game.iter().map(|g| {
            let mut c = wc3_server::game_folder::check(g);
            if c["game"] == false && g.is_dir() && project.game.iter().any(|o| wc3_server::game_folder::is_game(o)) {
                c["kind"] = json!("layer");
                c["error"] = Value::Null;
                c["note"] = json!("files over the game's, no game by itself");
            }
            c
        }).collect::<Vec<_>>(),
        "game": project.game.iter().map(|p| place(p)).collect::<Vec<_>>(),
        "hd": project.hd,
        "de": project.de,
        "locale": project.locale,
        "roots": project.roots.iter().map(|p| place(p)).collect::<Vec<_>>(),
        "sources": project.sources.iter().map(|g| g.text.clone()).collect::<Vec<_>>(),
        "exclude": project.exclude.iter().map(|g| g.text.clone()).collect::<Vec<_>>(),
        "builds": project.builds.iter().map(|b| serde_json::json!({"name": b.name, "out": b.out(&project), "script": b.script.extension(), "uglify": b.uglify, "inline": b.inline, "dead_code": b.dead_code, "string_hash": b.string_hash, "keep": b.keep})).collect::<Vec<_>>(),
        "tests": project.tests.iter().map(|t| json!({"name": t.name, "build": t.build, "window": t.window, "window_size": t.window_size, "window_pos": t.window_pos, "ujapi": t.ujapi, "map": t.map})).collect::<Vec<_>>(),
        "languages": languages,
        "lint": lint,
        "externals": project.externals.iter().map(|(t, argv)| json!({"name": t, "command": argv})).collect::<Vec<_>>(),
        "problems": issues(&problems),
        "layers_not_opened": open_errors,
        "editor_files": editor,
        "text": text,
        // Its sections replace the manifest's whole.
        "local_text": Some(wc3_server::project::local_text(&project.root)).filter(|t| !t.is_empty()),
    }))
}

fn write(args: &Value) -> Result<Value, String> {
    let path = PathBuf::from(arg_str(args, "path")?);
    let text = arg_str(args, "text")?;
    let manifest = if path.is_dir() { path.join(MANIFEST) } else { path };
    if !wc3_server::project::is_manifest(&manifest) {
        return Err(format!("{}: a project's settings are its {MANIFEST} (and {LOCAL} beside it)", manifest.display()));
    }
    let root = manifest.parent().ok_or(format!("{}: no folder", manifest.display()))?;
    if !root.is_dir() {
        return Err(format!("{}: no such folder", root.display()));
    }
    let doc = bni_rs::parse_text(text);
    // Each of the two files read with the other as it is, its own problems.
    let local = wc3_server::project::is_local(&manifest);
    let problems: Vec<_> = if local {
        let main = std::fs::read_to_string(root.join(MANIFEST)).map_err(|e| format!("{}: {e}: {LOCAL} is beside a project's {MANIFEST}", root.join(MANIFEST).display()))?;
        wc3_server::project::load_with(root, &main, text).1
    } else {
        wc3_server::project::load(root, text).1
    }
    .into_iter()
    .filter(|i| i.local == local)
    .collect();
    let mut errors: Vec<(usize, String)> = doc.errors.iter().map(|e| (e.line, e.message.clone())).collect();
    errors.extend(problems.iter().filter(|i| i.level == parser_rs::Level::Error).map(|i| (i.line, i.message.clone())));
    if !errors.is_empty() {
        errors.sort();
        return Err(crate::source::text_errors(errors.iter().map(|(l, m)| (*l, m.as_str()))));
    }
    std::fs::write(&manifest, text).map_err(|e| format!("{}: {e}", manifest.display()))?;
    Ok(json!({"written": manifest, "problems": issues(&problems)}))
}

#[cfg(test)]
#[path = "project.test.rs"]
mod tests;

/// The AngelScript files of a map (a file or a folder), by their names in
/// lowercase; none when its script isn't AngelScript.
fn angelscript_files(map: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let is = |n: &str| n.to_ascii_lowercase().ends_with(".as");
    if wc3_server::map::angelscript_of(map).is_none() {
        return Default::default();
    }
    if map.is_dir() {
        return storm_rs::archive::folder_files(map).into_iter().flatten().filter(|(_, n)| is(n)).filter_map(|(p, n)| Some((n.to_lowercase(), std::fs::read(p).ok()?))).collect();
    }
    let Ok(a) = storm_rs::MpqArchive::open(map) else { return Default::default() };
    a.list_files().into_iter().filter(|n| is(n)).filter_map(|n| Some((n.to_lowercase(), a.read_file(&n).ok()?))).collect()
}

fn build(args: &Value) -> Result<Value, String> {
    let at = PathBuf::from(arg_str(args, "path")?);
    crate::warraft::fetch(&at).map_err(|e| format!("the map's assets: {e}"))?;
    // The earlier script, read before the build writes over it.
    let old_as = args.get("compare").and_then(Value::as_str).map(|c| angelscript_files(Path::new(c))).unwrap_or_default();
    let earlier = match args.get("compare").and_then(Value::as_str) {
        // A map in AngelScript: file by file, below.
        Some(_) if !old_as.is_empty() => None,
        Some(c) => {
            // Its script: war3map.j, or jvm's.
            let either = |read: &dyn Fn(&str) -> Result<Vec<u8>, String>| read("war3map.j").or_else(|e| read("war3map.jvm").map_err(|_| e));
            let bytes = if Path::new(c).is_dir() {
                either(&|name| crate::source::read_bytes(&Path::new(c).join(name).to_string_lossy(), None))
            } else if wc3_server::map::is_map_name(Path::new(c)) {
                either(&|name| crate::source::read_bytes(name, Some(c)))
            } else {
                crate::source::read_bytes(c, None)
            };
            Some(bytes.map_err(|e| format!("compare: {e}"))?)
        }
        None => None,
    };
    match wc3_server::build::build_at(&at, args.get("name").and_then(Value::as_str)) {
        Ok(b) => {
            let mut out = json!({"build": b.name, "out": b.out, "base": b.base, "files": b.files, "triggers": b.triggers, "script": b.script, "script_lines": b.script_lines, "notes": b.notes, "errors": b.errors});
            if !old_as.is_empty() {
                let new = angelscript_files(&b.out);
                let (mut same, mut changed) = (0, Vec::new());
                for (name, text) in &new {
                    match old_as.get(name) {
                        Some(o) if o == text => same += 1,
                        Some(_) => changed.push(name),
                        None => {}
                    }
                }
                let only = |a: &std::collections::BTreeMap<String, Vec<u8>>, b: &std::collections::BTreeMap<String, Vec<u8>>| a.keys().filter(|k| !b.contains_key(*k)).cloned().collect::<Vec<_>>();
                out["compare"] = json!({"files_same": same, "changed": changed, "only_new": only(&new, &old_as), "only_old": only(&old_as, &new)});
            }
            if let Some(old) = earlier {
                // The map's script, or the script itself (a project of code alone).
                let new = if b.out.is_dir() {
                    crate::source::read_bytes(&b.out.join(&b.script).to_string_lossy(), None)
                } else if wc3_server::map::is_map_name(&b.out) {
                    crate::source::read_bytes(&b.script, Some(&b.out.to_string_lossy()))
                } else {
                    crate::source::read_bytes(&b.out.to_string_lossy(), None)
                }
                .map_err(|e| format!("the new script: {e}"))?;
                out["compare"] = crate::script::compare_builds(&new, &old)?;
            }
            Ok(out)
        }
        Err(errors) => Ok(json!({"errors": errors})),
    }
}
