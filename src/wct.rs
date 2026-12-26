//! The custom script tools, on `wct-rs`: `war3map.wct`, the code World
//! Editor's trigger editor keeps as text (the map's custom script and
//! each trigger converted to custom text). A file is read from disk
//! (`path`) or from inside a map (`archive`, `war3map.wct` by default);
//! it's written where it was read. `wct_extract` takes the code out of the
//! triggers into the project's code files.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::source::{arg_str, archive_schema, file, path_schema};
use wct_rs::text::Script;

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    let path = path_schema("war3map.wct", "The custom script");
    let script = json!({"type": "string", "enum": ["jass", "lua"], "description": "The map's script language, for the marker comments (// or --); jass when left out"});
    json!([
        {
            "name": "wct_text",
            "description": "A map's custom script (war3map.wct) as code: the map's header code and each trigger's custom text, one after another, each after a `// @wct` marker line (`// @wct header`, `// @wct trigger`; `// @wct trigger none` for a trigger without code: most aren't custom text). Triggers are in the trigger editor's order (war3map.wtg's). Edit the code and give it to wct_write.",
            "inputSchema": {"type": "object", "properties": {"path": path.clone(), "archive": archive_schema(), "script": script}},
        },
        {
            "name": "wct_write",
            "description": "Writes a war3map.wct (on disk, or in a map: `archive`) from its text (as wct_text gives it), after checking the markers: every error, with its line, and nothing written. Keep the markers: there's one per trigger of war3map.wtg, in its order.",
            "inputSchema": {"type": "object", "properties": {
                "path": path, "archive": archive_schema(),
                "text": {"type": "string", "description": "The whole text"},
            }, "required": ["text"]},
        },
        {
            "name": "wct_extract",
            "description": "Takes the code out of a map's custom text triggers (and its custom script) into code files, and the triggers off the map: the map (`archive`) stays a .w3x, its code in the project's files. In `into`: _custom.j the map's custom script, <trigger>.j each custom text trigger that's on and has code, its global gg_trg_<trigger> with it when the code names it, and a `main` that calls its InitTrig_<trigger> as World Editor's script does (a project's code may have many mains: a build adds them to the map's). The map is copied to .backup/ of its project first; then the triggers and their pieces go from war3map.wtg and war3map.wct. GUI triggers, comments and triggers that are off stay (`left`; one off is taken when `triggers` names it). A file there already: an error, nothing written. Needs no game. A JASS map's; [code] sources= of the project is to have `into` (`notes` says when it hasn't).",
            "inputSchema": {"type": "object", "properties": {
                "archive": {"type": "string", "description": "The map (.w3x, .w3m)"},
                "path": {"type": "string", "description": "Instead of `archive`: a map's folder (its war3map.wtg and war3map.wct)"},
                "into": {"type": "string", "description": "The folder for the files, made if missing (a project's src)"},
                "triggers": {"type": "array", "items": {"type": "string"}, "description": "Only these triggers, by name (default: every one with custom text that's on)"},
                "custom": {"type": "boolean", "description": "The map's custom script too (default true)"},
                "keep": {"type": "boolean", "description": "The map left as it is (default false)"},
                "dry_run": {"type": "boolean", "description": "Only what it would do: `files`, `left`, `off` (those off with code, which `triggers` takes), `notes`"},
            }, "required": ["into"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "wct_text" => text(args),
        "wct_write" => write(args),
        "wct_extract" => extract(args),
        _ => return None,
    })
}

fn text(args: &Value) -> Result<Value, String> {
    let (path, archive) = file(args, "war3map.wct")?;
    let script = match args.get("script").and_then(Value::as_str) {
        None | Some("jass") => Script::Jass,
        Some("lua") => Script::Lua,
        Some(s) => return Err(format!("`script` is jass or lua, not {s:?}")),
    };
    let f = wct_rs::parse(&crate::source::read_bytes(path, archive)?).map_err(|e| format!("{path}: {e}"))?;
    wct_rs::text::to_text(&f, script).map(Value::String).map_err(|e| format!("{path}: {e}"))
}

fn write(args: &Value) -> Result<Value, String> {
    let (path, archive) = file(args, "war3map.wct")?;
    crate::source::read_bytes(path, archive)?;
    let f = wct_rs::text::from_text(arg_str(args, "text")?)
        .map_err(|errors| crate::source::text_errors(errors.iter().map(|e| (e.line, e.message.as_str()))))?;
    crate::source::write_in(archive, &[(path.to_string(), f.to_bytes().map_err(|e| format!("nothing written: {e}"))?)])?;
    Ok(json!({"written": path, "archive": archive, "triggers": f.triggers.len()}))
}

/// Whether `text` has the word `word`.
fn has_word(text: &str, word: &str) -> bool {
    let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(word).any(|(i, _)| !text[..i].ends_with(part) && !text[i + word.len()..].starts_with(part))
}

/// A trigger's code as a file of the project's: as World Editor's script
/// has it, its global declared and its `InitTrig_` called.
fn trigger_file(t: &wtg_rs::Trigger, code: &str) -> String {
    let id = wtg_rs::jass::ident(&t.name);
    let mut out = format!("// @vjass.enable=1\n{}\n", code.trim_end());
    if has_word(code, &format!("gg_trg_{id}")) {
        out += &format!("\nglobals\n    trigger gg_trg_{id} = null\nendglobals\n");
    }
    let init = format!("InitTrig_{id}");
    let inits = code.lines().any(|l| l.split_whitespace().collect::<Vec<_>>().windows(2).any(|w| w[0] == "function" && w[1] == init));
    if inits {
        out += &format!("\n// As World Editor's script starts it.\nfunction main takes nothing returns nothing\n    call {init}()\n");
        if t.run_on_init != 0 && has_word(code, &format!("gg_trg_{id}")) {
            out += &format!("    call ConditionalTriggerExecute(gg_trg_{id})\n");
        }
        out += "endfunction\n";
    }
    out
}

fn extract(args: &Value) -> Result<Value, String> {
    let archive = args.get("archive").and_then(Value::as_str);
    let folder = args.get("path").and_then(Value::as_str);
    let (wtg_path, wct_path) = match (archive, folder) {
        (Some(_), None) => ("war3map.wtg".to_string(), "war3map.wct".to_string()),
        (None, Some(p)) => {
            let at = |n: &str| Path::new(p).join(n).to_string_lossy().into_owned();
            (at("war3map.wtg"), at("war3map.wct"))
        }
        _ => return Err("give the map: `archive`, or `path` of its folder".into()),
    };
    let source = Path::new(archive.or(folder).unwrap_or_default()).to_path_buf();
    let into = PathBuf::from(arg_str(args, "into")?);
    let wtg_bytes = crate::source::read_bytes(&wtg_path, archive)?;
    let wct_bytes = crate::source::read_bytes(&wct_path, archive)?;
    if wc3_server::customtext::script(&source.join("war3map.wct")) == Script::Lua {
        return Err("the map's script is Lua: wct_text shows its code".into());
    }
    let data = crate::wtg::data_or_own(args, &wtg_bytes)?;
    let (mut f, mut tree) = crate::wtg::read(&wtg_path, &wtg_bytes, &data)?;
    let mut custom = wct_rs::parse(&wct_bytes).map_err(|e| format!("{wct_path}: {e}"))?;
    let decode = |c: &wct_rs::Code| parser_rs::lines::normalize(&wc3_server::document::decode(c.text().to_vec())).into_owned();
    // A trigger's piece: from 1.31 comments have none.
    let mut next = 0;
    let pieces: Vec<Option<usize>> = f
        .triggers
        .iter()
        .map(|t| {
            let has = !custom.magic || t.is_comment == 0;
            next += usize::from(has);
            has.then(|| next - 1).filter(|&p| p < custom.triggers.len())
        })
        .collect();
    let code = |i: usize| pieces[i].map(|p| decode(&custom.triggers[p])).unwrap_or_default();
    let named: Option<Vec<usize>> = match args.get("triggers").and_then(Value::as_array) {
        Some(l) => Some(l.iter().map(|v| crate::wtg::find(&f, v)).collect::<Result<_, _>>()?),
        None => None,
    };
    let (mut taken, mut left, mut files) = (Vec::new(), Vec::new(), Vec::new());
    for (i, t) in f.triggers.iter().enumerate() {
        let text = code(i);
        let why = if t.is_comment != 0 {
            Some("a comment")
        } else if t.is_custom == 0 {
            Some("a GUI trigger (trg_extract)")
        } else if text.trim().is_empty() {
            Some("no code")
        } else {
            match &named {
                Some(l) => (!l.contains(&i)).then_some("not asked for"),
                None => (t.enabled == 0).then_some("off: World Editor leaves its code out (`triggers` takes it)"),
            }
        };
        match why {
            Some(why) => {
                if named.as_ref().is_some_and(|l| l.contains(&i)) {
                    return Err(format!("nothing written: trigger {:?}: {why}", t.name));
                }
                left.push(json!([t.name, why]));
            }
            None => {
                files.push((format!("{}.j", wtg_rs::jass::ident(&t.name)), trigger_file(t, &text)));
                taken.push(i);
            }
        }
    }
    let header = if args.get("custom").and_then(Value::as_bool).unwrap_or(true) { decode(&custom.header) } else { String::new() };
    if !header.trim().is_empty() {
        files.insert(0, ("_custom.j".into(), format!("// @vjass.enable=1\n{}\n", header.trim_end())));
    }
    if files.is_empty() {
        return Err(format!("no code to take out: {}", Value::Array(left)));
    }
    let mut seen = std::collections::HashSet::new();
    for (name, _) in &files {
        if !seen.insert(name.to_lowercase()) {
            return Err(format!("nothing written: two triggers would be {name}: name one of them (`triggers`) at a time"));
        }
        if into.join(name).exists() {
            return Err(format!("nothing written: {} is there already", into.join(name).display()));
        }
    }
    // What stays on the map and names a trigger taken off it.
    let mut notes = Vec::new();
    let staying: Vec<String> = (0..f.triggers.len()).filter(|i| !taken.contains(i)).map(&code).collect();
    let gui = wtg_rs::Triggers { triggers: f.triggers.iter().enumerate().filter(|(i, _)| !taken.contains(i)).map(|(_, t)| t.clone()).collect(), ..f.clone() };
    let gui = wtg_rs::text::to_text(&gui).unwrap_or_default();
    for &i in &taken {
        let global = format!("gg_trg_{}", wtg_rs::jass::ident(&f.triggers[i].name));
        if has_word(&gui, &global) || staying.iter().any(|c| has_word(c, &global)) {
            notes.push(format!("a trigger that stays names {global}"));
        }
    }
    let project = crate::source::load_project(&std::path::absolute(&into).unwrap_or(into.clone()));
    if let Some((p, manifest, _)) = &project
        && !wc3_server::build::is_code(p, &std::path::absolute(into.join("a.j")).unwrap_or_default())
    {
        notes.push(format!("{} isn't in [code] sources= of {}: the build doesn't take the files yet", into.display(), manifest.display()));
    }
    if args.get("dry_run").and_then(Value::as_bool).unwrap_or(false) {
        let names: Vec<&String> = taken.iter().map(|&i| &f.triggers[i].name).collect();
        let off: Vec<&String> = f.triggers.iter().enumerate().filter(|(i, t)| t.is_custom != 0 && t.is_comment == 0 && t.enabled == 0 && !taken.contains(i) && !code(*i).trim().is_empty()).map(|(_, t)| &t.name).collect();
        return Ok(json!({"dry_run": true, "into": into, "triggers": names, "files": files.iter().map(|(n, _)| n).collect::<Vec<_>>(), "left": left, "off": off, "notes": notes}));
    }
    // The new files first, then the map (its copy made before).
    std::fs::create_dir_all(&into).map_err(|e| format!("{}: {e}", into.display()))?;
    for (name, text) in &files {
        std::fs::write(into.join(name), text).map_err(|e| format!("{name}: {e}"))?;
    }
    let keep = args.get("keep").and_then(Value::as_bool).unwrap_or(false);
    let mut backup = Value::Null;
    if !keep {
        if let (Some(map), Some(manifest)) = (archive, wc3_server::project::find_manifest(&std::path::absolute(&source).unwrap_or(source.clone()))) {
            backup = json!(crate::maps::back_up(manifest.parent().unwrap_or(Path::new("")), Path::new(map), true)?);
        }
        for &i in taken.iter().rev() {
            f.triggers.remove(i);
            if let Some(x) = &mut tree {
                x.remove_trigger(i);
            }
            if let Some(p) = pieces[i] {
                custom.triggers.remove(p);
            }
        }
        if !header.trim().is_empty() {
            custom.header = wct_rs::Code::new(b"");
        }
        let wtg = match &tree {
            Some(x) => wtg_rs::tree::join(&f, x).to_bytes(),
            None => f.to_bytes(),
        };
        let bytes = |b: parser_rs::BinResult<Vec<u8>>| b.map_err(|e| format!("the map isn't changed: {e}"));
        crate::source::write_in(archive, &[(wct_path, bytes(custom.to_bytes())?), (wtg_path, bytes(wtg)?)])?;
    }
    Ok(json!({"into": into, "files": files.iter().map(|(n, _)| n).collect::<Vec<_>>(), "map_changed": !keep, "backup": backup, "left": left, "notes": notes, "next": "code_check, then project_build: the map in build/"}))
}

#[cfg(test)]
#[path = "wct.test.rs"]
mod tests;
