//! The project's code checked as the editor checks it: the server's
//! project model (`wc3_server::workspace`) loaded for the project, in
//! process, so what comes back is what VS Code shows. Each file's parse
//! errors and lint, and its names checked against every file of its
//! project and the game's scripts it runs with (`unknown-name`,
//! `argument-count`): an error between files shows up here. And what
//! the game's scripts declare (`jass_natives`), with the comments written
//! above it.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::source::arg_str;
use wc3_server::protocol::ServerMsg;
use wc3_server::workspace::Workspace;

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([
        {
            "name": "code_check",
            "description": "Every problem of a project's code, as the editor shows it: parse errors, lint (with the project's [lint] settings), and each JASS name and type checked against the whole project and the game's scripts it runs with (common.j, Blizzard.j, through game= and the map's roots): a function, variable or type declared nowhere, a call with the wrong number of arguments, a value of the wrong type (argument, set, return, condition, operator), an array without its index, a constant set; also between files. JASS, Zinc, Lua, AngelScript; frame files (FDF, .toc): their syntax, an INHERITS of a frame neither the project nor the game's frame files declare, a file a .toc or IncludeFile names that isn't there. Names are checked only when the game's common.j is found (give the project game=). Lines and columns from 1.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it (the nearest wc3.bni above it)"},
                "file": {"type": "string", "description": "Only this file's problems (the whole project is read all the same)"},
                "errors": {"type": "boolean", "description": "Errors only, no warnings (default false)"},
                "limit": {"type": "integer", "minimum": 0, "maximum": 5000, "description": "Problems to give at most (default 300; 0: only the counts); `total` counts them all, `by_rule` and `by_file` (the 50 with the most) too"},
                "strict": {"type": "array", "items": {"type": "string"}, "description": "Instead of the project's code: these JASS files checked as the game reads a map's script, one file glued in the order given (a builder of one's own; the game has no imports): strict JASS, a function called above its declaration and the rest of the group `strict` errors, names over the game's common.j and Blizzard.j (common.ai when every file is .ai) from the project's game= and roots. Paths relative to the project's folder. Each problem at its own file and line"},
            }, "required": ["path"]},
        },
        {
            "name": "code_format",
            "description": "Formats a code file as the editor does (JASS and vJASS in the project's dialect, Zinc, AngelScript): every line moved left or right to its level, never a line added, removed or joined, so every line number still means the same line. Written back unless `dry_run`; the lines changed, with their new text when `dry_run`.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The file: .j .ai .zn .as (its project, the nearest wc3.bni above it, gives the dialect)"},
                "indent": {"type": "string", "description": "One level: spaces or tabs (default four spaces)"},
                "from_line": {"type": "integer", "minimum": 1, "description": "The first line to format (default 1)"},
                "to_line": {"type": "integer", "minimum": 1, "description": "The last (default the end)"},
                "dry_run": {"type": "boolean", "description": "Show the lines, write nothing"},
            }, "required": ["path"]},
        },
        {
            "name": "code_fix",
            "description": "Fixes a JASS file as the editor's Fix button does: everything that has one meaning only, each fix proved by reading the code again to the same program (an empty else, parentheses that group nothing, a value set to a local that nothing reads and an unused local, when what they set does at most @effect read (the natives' @pure/@effect tags, the map's functions worked out from their code); in any file but strict JASS also call, set, local, takes nothing, returns nothing). A source is fixed with the code it goes with (every JASS file of the project it sees); a map's war3map.j alone, kept strict JASS. The project's [fix] turns fixes off (all on), and a fix whose lint rule is on (implicit-keyword ...) isn't made; `only` and `exclude` choose for one call. The project's folder: every source of it. Written back unless `dry_run`; how many places each fix changed, per file, and with `dry_run` the changes as a unified diff.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The JASS file (.j .ai; its project, the nearest wc3.bni above it), or the project's folder or wc3.bni: all its sources"},
                "only": {"type": "array", "items": {"type": "string"}, "description": "These fixes only, though [fix] turns them off: life-405, wrapper-call, unused-function ... (a wrong name is answered with the list); `style` is redundant-call, -set, -local, -nothing, -globals: the ones that only write the code shorter, in jass-vm's way"},
                "exclude": {"type": "array", "items": {"type": "string"}, "description": "All that [fix] leaves on but these; `exclude: [\"style\"]` keeps classic JASS's keywords"},
                "dry_run": {"type": "boolean", "description": "Say what would change, with a diff, write nothing"},
                "diff_lines": {"type": "integer", "minimum": 0, "description": "dry_run: the diff's lines at most (default 400)"},
            }, "required": ["path"]},
        },
        {
            "name": "code_merge",
            "description": "A deprotected map's script (war3map.j moved into the project's code, a non-strict file) has what a build makes again of the map's files written into its main and config (a protected map's World Editor functions inlined): this merges them back. `show`: two texts, as the editor's Merge button shows them: `left` the file's main and config with what they call of World Editor's (InitCustomTeams, CreateAllUnits, InitGlobals, InitTrig_* ...) put in, `right` main and config as World Editor's script would have them (the build's, made of the map's roots, and the file's own World Editor functions the build doesn't make, called in World Editor's order), put in the same way, so they compare line by line whatever the calls' order; `same` the left's lines (from 1) the right has too: duplicates to take out; `kept` the rest of the left's lines with their text. `apply`: the file with `left` put back (default: the left without every `same` line): its main, config and the functions the build makes taken out, the file's own World Editor functions whose lines were all taken out of main called again at its top, functions and globals added in `left` kept. Written back unless `dry_run`.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The JASS file with main and config (its project, the nearest wc3.bni above it, needs a map root=)"},
                "action": {"type": "string", "enum": ["show", "apply"], "description": "show (default) or apply"},
                "left": {"type": "string", "description": "apply: the merged left text (show's `left`, edited); default show's left without its `same` lines"},
                "dry_run": {"type": "boolean", "description": "apply: give the new main and config, write nothing"},
                "full": {"type": "boolean", "description": "show: give `right` and `left` whole (default: only `same` and `kept`, and each's line count)"},
            }, "required": ["path"]},
        },
        {
            "name": "jass_split",
            "description": "Splits a script (a map's war3map.j, deprotected) into files by what its parts are, as the editor's Split into Files: triggers/, structs/ (JassHelper's, children too), libraries/ (by JassHelper's marks //library X: ... and names X__...), functions/ with what only they call, map.j (what a build makes again), globals.j. Every line is kept, comments too, but globals/endglobals and JassHelper's marks: the parts are counted against the script, and nothing is written if they don't add up. Only the plan (each file with its functions, globals, lines) unless `write`; the script stays unless `remove` (in one project both would declare every name twice).",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The script (.j)"},
                "to": {"type": "string", "description": "The folder (default: the script's name without .j, beside it); files of the same names there are replaced"},
                "write": {"type": "boolean", "description": "Write the files (default false: the plan only)"},
                "remove": {"type": "boolean", "description": "With `write`: the script removed once they're written (default false)"},
            }, "required": ["path"]},
        },
        {
            "name": "jass_rename",
            "description": "Renames a name of a project's code everywhere it means that symbol, as the editor's rename does: a function, global, local, parameter, type, struct, method, field, library, scope ... in every file of the project (JASS, vJASS, Zinc, Lua, AngelScript; the custom script inside a map too), shadowing and scopes respected. Natives' declarations and the game's scripts are never touched: a native's or a game function's uses in the project are redirected (a hook: CreateUnit → CreateUnitHook, the native as it was; the hook's own call stays), and the project's own function of a native's name is renamed alone. Refused, with why and nothing written, when it can't be done safely: a name declared nowhere, a game's FDF frame, a member declared in several structs, a new name that isn't a name or is already declared there, a map that can't be written. Give the current name; when several declarations have it (two functions' locals), `file` and `line` pick one. Many names at once by `renames`: the project is read once, and all are renamed or none (a name can't take one that another of the list gives up: two calls). `warnings`: what may still use an old name, an ExecuteFunc of a name made as the game runs (talentId + \"_start\") and strings left as they are (\"s__S_m\"). `dry_run` shows the edits without writing. Lines and columns from 1.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it (the nearest wc3.bni above it)"},
                "renames": {"type": "array", "items": {"type": "object", "properties": {"name": {"type": "string"}, "new_name": {"type": "string"}, "file": {"type": "string"}, "line": {"type": "integer"}}, "required": ["name", "new_name"]}, "description": "Many, in place of name and new_name: each with its own file and line when needed"},
                "name": {"type": "string", "description": "The current name"},
                "new_name": {"type": "string", "description": "The name it gets"},
                "file": {"type": "string", "description": "The file of the declaration meant, when several have the name"},
                "line": {"type": "integer", "minimum": 1, "description": "Its line there, when the file has several"},
                "dry_run": {"type": "boolean", "description": "Only show what would change (default false)"},
            }, "required": ["path"]},
        },
        {
            "name": "jass_build",
            "description": "Builds JASS files into one script the game reads (wc3-build), JassHelper's preprocessor run over them all first (textmacro/runtextmacro, novjass, import beside the file): this toolchain's JASS (set, call, local, takes nothing returns nothing left out; locals anywhere; globals at the top level; any number of main and config) made the game's: main and config merged, globals into globals and sorted, functions sorted so none calls one below it (a cycle goes through TriggerEvaluate, as JassHelper's .evaluate), locals to the top. Give the files (in their order) or a folder (its .j files, sorted by name); the script is written to `out`, or given back. Errors with their file and line.",
            "inputSchema": {"type": "object", "properties": {
                "files": {"type": "array", "items": {"type": "string"}, "description": "JASS files, in the order their main and config parts run"},
                "dir": {"type": "string", "description": "A folder: its .j files, sorted by name, in place of `files`"},
                "out": {"type": "string", "description": "Where to write the script; given back when left out"},
                "uglify": {"type": "boolean", "description": "Shorter names: everything the game doesn't need as it is (the map's functions but main and config, globals, types, locals, parameters) renamed a, b ... a1, the most used the shortest; names in ExecuteFunc(\"F\") and TriggerRegisterVariableEvent literals with them (default false)"},
                "inline": {"type": "boolean", "description": "As JassHelper inlines: a one-line function's calls are what its line does, where nothing can change (each parameter read once, in order, calls after them) (default false)"},
                "dead_code": {"type": "boolean", "description": "The functions and globals nothing reachable from main and config uses left out (default false)"},
                "string_hash": {"type": "boolean", "description": "StringHash(\"text\") of an ASCII literal made the number the game gives (its SStrHash2), so the game hashes nothing as it runs (default false)"},
                "array_size": {"type": "integer", "description": "The elements of one of the game's arrays, its JASS_MAX_ARRAY_SIZE (default 8192; some modified games have more): an array sized past the rest is split, and a struct without a size that has array members has as many instances as their elements fit in one (JassHelper's 8191 / size - 1)"},
            }},
        },
        {
            "name": "jass_natives",
            "description": "What the game's scripts declare, as a project sees them (common.j, Blizzard.j, common.ai through its game= folders and map roots, the last found winning: UjAPI's common.j over the game's): natives, functions and globals, each with its declaration, the script and line it's in, and the comment written above it. Search by name (any part, any case); an exact name first. Use it to find the native for a job, or what one takes.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "Any file or folder of the project (the nearest wc3.bni above it)"},
                "game": {"type": "array", "items": {"type": "string"}, "description": "The game's folders, lowest first, in place of the project's"},
                "roots": {"type": "array", "items": {"type": "string"}, "description": "The map's roots, lowest first, in place of the project's"},
                "name": {"type": "string", "description": "A part of the name to look for, any case; all when left out"},
                "comment": {"type": "string", "description": "A part of the comment to look for, any case"},
                "kind": {"type": "string", "enum": ["native", "function", "global", "all"], "description": "What to list (default all)"},
                "script": {"type": "string", "enum": ["common.j", "Blizzard.j", "common.ai"], "description": "Only this script's"},
                "offset": {"type": "integer", "minimum": 0, "description": "Items to skip (default 0)"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 2000, "description": "Items to give at most (default 100); `total` counts them all"},
            }},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "code_check" => check(args),
        "code_format" => format(args),
        "code_fix" => fix(args),
        "code_merge" => merge(args),
        "jass_split" => split(args),
        "jass_natives" => natives(args),
        "jass_build" => build(args),
        "jass_rename" => rename(args),
        _ => return None,
    })
}

fn check(args: &Value) -> Result<Value, String> {
    let at = PathBuf::from(arg_str(args, "path")?);
    let at = std::path::absolute(&at).unwrap_or(at);
    let (_, manifest, _) = crate::source::load_project(&at)
        .ok_or(format!("{}: no {} in it or above it (project_write makes one)", at.display(), wc3_server::project::MANIFEST))?;
    let root = manifest.parent().ok_or("a manifest without a folder")?.to_path_buf();
    let only = args.get("file").and_then(Value::as_str).map(|f| {
        let p = PathBuf::from(f);
        std::path::absolute(&p).unwrap_or(p)
    });
    let errors_only = args.get("errors").and_then(Value::as_bool).unwrap_or(false);
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(300) as usize;
    if let Some(list) = args.get("strict") {
        return check_strict(list, &at, &root, errors_only, limit);
    }

    let mut ws = Workspace::default();
    ws.set_roots(vec![root.clone()]);
    let mut files = 0;
    let mut problems = Vec::new();
    // (AngelScript's compiler's problems too: waited for.)
    for msg in ws.take_reports_waiting() {
        let ServerMsg::File { id, diagnostics, .. } = msg else { continue };
        files += 1;
        if only.as_deref().is_some_and(|f| Path::new(&id) != f) {
            continue;
        }
        let shown = relative(&root, &id);
        for d in diagnostics.iter().filter(|d| !errors_only || d.level == parser_rs::Level::Error) {
            problems.push(json!({
                "file": shown,
                "line": d.range.start.line + 1,
                "col": d.range.start.character + 1,
                "end_line": d.range.end.line + 1,
                "end_col": d.range.end.character + 1,
                "level": d.level.as_str(),
                "rule": d.rule,
                "message": d.message,
            }));
        }
    }
    let (by_rule, by_file) = (tally(&problems, "rule"), tally(&problems, "file"));
    let total = problems.len();
    problems.truncate(limit);
    Ok(json!({"project": root, "files": files, "total": total, "shown": problems.len(), "by_rule": by_rule, "by_file": by_file, "problems": problems}))
}

/// How many of the problems each `key` has (a parse error's rule is
/// `parse-error` here), the most first; at most 50.
fn tally(problems: &[Value], key: &str) -> Value {
    let mut count: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for p in problems {
        *count.entry(p[key].as_str().filter(|r| !r.is_empty()).unwrap_or("parse-error")).or_default() += 1;
    }
    let mut list: Vec<(&str, usize)> = count.into_iter().collect();
    list.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    list.into_iter().take(50).map(|(k, n)| json!([k, n])).collect()
}

/// `code_check`'s `strict`: the files glued in their order, one script as
/// the game reads it (`jass_rs::strict::check`), over the game's scripts
/// of the project's lookup.
fn check_strict(list: &Value, at: &Path, root: &Path, errors_only: bool, limit: usize) -> Result<Value, String> {
    let paths: Vec<PathBuf> = list
        .as_array()
        .ok_or("'strict' is a list of files")?
        .iter()
        .map(|v| v.as_str().map(|f| root.join(f)).ok_or_else(|| "'strict' is a list of files".to_string()))
        .collect::<Result<_, _>>()?;
    if paths.is_empty() {
        return Err("'strict' names no file".into());
    }
    let texts: Vec<String> = paths
        .iter()
        .map(|p| std::fs::read(p).map(wc3_server::document::decode).map_err(|e| format!("{}: {e}", p.display())))
        .collect::<Result<_, _>>()?;
    let (project, _, _) = crate::source::load_project(at).ok_or("no project")?;
    let (game, _) = wc3_server::game::Lookup::of(&project).open();
    let read = |n: &str| game.read(n).map(|(b, _)| b);
    let ai = paths.iter().all(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ai")));
    let env = wc3_server::build::game_declarations(&read, ai);
    let names_checked = !env.is_empty();
    let env: Vec<&jass_rs::names::Declarations> = env.iter().collect();
    let shown: Vec<String> = paths.iter().map(|p| relative(root, &p.to_string_lossy())).collect();
    let sources: Vec<(&str, &str)> = shown.iter().map(String::as_str).zip(texts.iter().map(String::as_str)).collect();
    let options = wc3_server::project::Project::jass_lint_options(&project.settings, None);
    let mut problems: Vec<Value> = jass_rs::strict::check_with(&sources, &env, &options)
        .into_iter()
        .filter(|f| !errors_only || f.diagnostic.level == parser_rs::Level::Error)
        .map(|f| {
            let d = f.diagnostic;
            let (col, end_line, end_col) = d.span.map_or((1, d.line, 1), |s| (s.start_col, s.end_line, s.end_col));
            json!({"file": shown[f.file], "line": d.line, "col": col, "end_line": end_line, "end_col": end_col, "level": d.level.as_str(), "rule": d.rule, "message": d.message})
        })
        .collect();
    let by_rule = tally(&problems, "rule");
    let total = problems.len();
    problems.truncate(limit);
    Ok(json!({"by_rule": by_rule, "shown": problems.len(), "project": root, "files": paths.len(), "strict": true, "names_checked": names_checked, "total": total, "problems": problems}))
}

fn format(args: &Value) -> Result<Value, String> {
    use wc3_server::document::{Document, Language};
    let path = PathBuf::from(arg_str(args, "path")?);
    let path = std::path::absolute(&path).unwrap_or(path);
    let language = Language::from_path(&path).filter(|l| matches!(l, Language::Jass | Language::Zinc | Language::AngelScript));
    let language = language.ok_or(format!("{}: not JASS, Zinc or AngelScript (.j .ai .zn .as)", path.display()))?;
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{}: not UTF-8; it would be written back in another encoding", path.display()))?;
    let project = crate::source::load_project(&path).map(|(p, _, _)| p);
    let doc = Document::new(language, 1, text, Some(path.clone()));
    let line = |k: &str, or: usize| args.get(k).and_then(Value::as_u64).map_or(or, |l| l as usize);
    let lines = line("from_line", 1)..=line("to_line", usize::MAX);
    let indent = args.get("indent").and_then(Value::as_str).unwrap_or("    ");
    // The lines looked at: "nothing to change" of so many.
    let checked = parser_rs::lines::lines(&doc.text).count().min(*lines.end()).saturating_sub(lines.start() - 1);
    let edits = wc3_server::format::edits(&doc, project.as_ref(), indent, lines);
    let out = parser_rs::apply_edits(&doc.text, &edits);
    let mut changed: Vec<usize> = edits.iter().map(|e| e.span.start_line).collect();
    changed.dedup();
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    if dry_run {
        let new: Vec<&str> = parser_rs::lines::lines(&out).collect();
        let shown: Vec<Value> = changed.iter().take(500).map(|&l| json!({"line": l, "text": new.get(l - 1).copied().unwrap_or("")})).collect();
        return Ok(json!({"file": path, "language": language.id(), "checked": checked, "changed": changed.len(), "lines": shown}));
    }
    if !changed.is_empty() {
        crate::source::write(&path.to_string_lossy(), out)?;
    }
    Ok(json!({"file": path, "language": language.id(), "checked": checked, "changed": changed.len(), "written": !changed.is_empty()}))
}

fn fix(args: &Value) -> Result<Value, String> {
    let path = PathBuf::from(arg_str(args, "path")?);
    let path = std::path::absolute(&path).unwrap_or(path);
    let names = |k: &str| -> Result<Option<Vec<String>>, String> {
        let Some(v) = args.get(k).filter(|v| !v.is_null()) else { return Ok(None) };
        let list = v.as_array().and_then(|l| l.iter().map(|n| n.as_str().map(String::from)).collect::<Option<Vec<_>>>());
        list.map(Some).ok_or(format!("'{k}' is a list of fixes' names"))
    };
    let pick = wc3_server::fix::Pick::new(names("only")?.as_deref(), &names("exclude")?.unwrap_or_default())?;
    let (ws, root) = workspace(args)?;
    let id = path.to_string_lossy().into_owned();
    // The whole project (its folder, its wc3.bni): every source with the
    // code it goes with, each once.
    let whole = path.is_dir() || path.file_name().is_some_and(|n| n == wc3_server::project::MANIFEST);
    let ids: Vec<String> = if whole {
        let own = |id: &str, doc: &wc3_server::document::Document| {
            doc.language == wc3_server::document::Language::Jass && !ws.is_game(id) && !ws.is_strict(id) && doc.path.as_deref().is_some_and(|p| wc3_server::map::split(p).is_none())
        };
        let mut all: Vec<String> = ws.all_files().filter(|(id, doc, _)| own(id, doc)).map(|(id, _, _)| id.to_string()).collect();
        all.sort();
        if all.is_empty() {
            return Err(format!("{}: no JASS sources (.j .ai) in the project", root.display()));
        }
        all
    } else {
        let (doc, _) = ws.file(&id).ok_or(format!("{}: not in the code of its project ({}: [code] sources=); a file of it, or the project's folder for all of it", path.display(), root.display()))?;
        if doc.language != wc3_server::document::Language::Jass {
            return Err(format!("{}: not JASS (.j .ai)", path.display()));
        }
        vec![id]
    };
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let limit = args.get("diff_lines").and_then(Value::as_u64).unwrap_or(400) as usize;
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut files = Vec::new();
    let mut counts: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    let mut diff: Vec<String> = Vec::new();
    // Written when every file's new text is made.
    let mut writes: Vec<(String, String, bool)> = Vec::new();
    for id in &ids {
        if seen.contains(id) {
            continue;
        }
        seen.insert(id.clone());
        seen.extend(ws.scope(id).map(|(f, _, _)| f.to_string()));
        let answer = wc3_server::fix::fix_picked(&ws, id, &pick);
        let said: Value = serde_json::from_str(&answer.text).unwrap_or(json!({}));
        for (n, c) in said["counts"].as_object().into_iter().flatten() {
            *counts.entry(n.clone()).or_default() += c.as_u64().unwrap_or(0);
        }
        for l in answer.locations {
            if writes.iter().any(|w| w.0 == l.id) {
                continue;
            }
            // A new file (a function moved to functions/): its text.
            let Some((doc, _)) = ws.file(&l.id) else {
                if Path::new(&l.id).exists() {
                    return Err(format!("{}: not read", l.id));
                }
                files.push(json!({"file": relative(&root, &l.id), "new": true}));
                diff.extend(unified(&relative(&root, &l.id), "", &l.name));
                writes.push((l.id, l.name, true));
                continue;
            };
            // Written back as read: UTF-8 only (another encoding would change).
            let bytes = std::fs::read(&l.id).map_err(|e| format!("{}: {e}", l.id))?;
            if String::from_utf8(bytes).is_err() {
                return Err(format!("{}: not UTF-8; it would be written back in another encoding", l.id));
            }
            let lines: Vec<&str> = parser_rs::lines::split_inclusive(&doc.text).collect();
            let (from, to) = (l.range.start.line as usize, (l.range.end.line as usize).min(lines.len()));
            let text = format!("{}{}{}", lines[..from].concat(), l.name, lines[to..].concat());
            files.push(json!({"file": relative(&root, &l.id), "lines": [from + 1, to], "counts": said["by_file"][&l.id]}));
            if dry_run {
                diff.extend(unified(&relative(&root, &l.id), &doc.text, &text));
            }
            writes.push((l.id, text, false));
        }
    }
    let mut out = json!({"project": root, "files": files, "counts": counts, "written": !dry_run && !files.is_empty()});
    if dry_run {
        let total = diff.len();
        diff.truncate(limit);
        out["diff"] = json!(diff.join("\n"));
        if total > limit {
            out["diff_cut"] = json!(format!("{limit} of {total} lines: more by `diff_lines`"));
        }
        return Ok(out);
    }
    for (id, text, new) in writes {
        if new {
            if let Some(dir) = Path::new(&id).parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&id, &text).map_err(|e| format!("{id}: {e}"))?;
        } else {
            crate::source::write(&id, text)?;
        }
    }
    Ok(out)
}

/// `old` to `new` as a unified diff's lines, two lines around each change.
/// Lines are matched by looking ahead for where the two meet again: right,
/// if not always the shortest.
fn unified(file: &str, old: &str, new: &str) -> Vec<String> {
    const AROUND: usize = 2;
    let (a, b): (Vec<&str>, Vec<&str>) = (parser_rs::lines::lines(old).collect(), parser_rs::lines::lines(new).collect());
    // What's changed: lines `a.0..a.1` made `b.0..b.1`.
    let mut changes: Vec<((usize, usize), (usize, usize))> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        // The nearest place they meet: two lines the same (or the ends).
        let meets = |x: usize, y: usize| match (a.get(x), b.get(y)) {
            (None, None) => true,
            (Some(p), Some(q)) => p == q && a.get(x + 1) == b.get(y + 1),
            _ => false,
        };
        let far = (a.len() - i) + (b.len() - j);
        let (x, y) = (1..=far.min(2000)).find_map(|d| (0..=d).map(|k| (i + k, j + d - k)).find(|&(x, y)| x <= a.len() && y <= b.len() && meets(x, y))).unwrap_or((a.len(), b.len()));
        changes.push(((i, x), (j, y)));
        (i, j) = (x, y);
    }
    if changes.is_empty() {
        return Vec::new();
    }
    let mut out = vec![format!("--- {file}"), format!("+++ {file}")];
    let mut k = 0;
    while k < changes.len() {
        // Those near one another are one hunk.
        let mut last = k;
        while last + 1 < changes.len() && changes[last + 1].0.0 - changes[last].0.1 <= AROUND * 2 {
            last += 1;
        }
        let before = changes[k].0.0.min(AROUND);
        let after = (a.len() - changes[last].0.1).min(AROUND);
        let (a0, b0) = (changes[k].0.0 - before, changes[k].1.0 - before);
        out.push(format!("@@ -{},{} +{},{} @@", a0 + 1, changes[last].0.1 + after - a0, b0 + 1, changes[last].1.1 + after - b0));
        let mut at = a0;
        for c in &changes[k..=last] {
            out.extend(a[at..c.0.0].iter().map(|l| format!(" {l}")));
            out.extend(a[c.0.0..c.0.1].iter().map(|l| format!("-{l}")));
            out.extend(b[c.1.0..c.1.1].iter().map(|l| format!("+{l}")));
            at = c.0.1;
        }
        out.extend(a[at..at + after].iter().map(|l| format!(" {l}")));
        k = last + 1;
    }
    out
}

/// A script split into files by what its parts are (`wc3 split`): a plan,
/// written when `write`.
fn split(args: &Value) -> Result<Value, String> {
    let path = PathBuf::from(arg_str(args, "path")?);
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    let to = args.get("to").and_then(Value::as_str).map_or_else(|| path.with_extension(""), PathBuf::from);
    let (write, remove) = (flag("write"), flag("remove"));
    if remove && !write {
        return Err("'remove' goes with 'write'".into());
    }
    let parts = wc3_server::split::split_file(&path, &to, !write, remove)?;
    let files: Vec<Value> = parts.iter().map(|p| p.json()).collect();
    Ok(json!({"to": to, "written": write, "removed": remove, "total": files.len(), "files": files}))
}

fn merge(args: &Value) -> Result<Value, String> {
    let path = PathBuf::from(arg_str(args, "path")?);
    let path = std::path::absolute(&path).unwrap_or(path);
    let (ws, _) = workspace(args)?;
    let id = path.to_string_lossy().into_owned();
    ws.file(&id).ok_or(format!("{}: not a file of its project's", path.display()))?;
    let (left, right) = ws.merge_views(&id)?;
    let same = wc3_server::merge::same_lines(&left, &right);
    match args.get("action").and_then(Value::as_str).unwrap_or("show") {
        "show" => {
            let set: std::collections::HashSet<usize> = same.iter().copied().collect();
            let kept: Vec<Value> = left.lines().enumerate().skip(1).filter(|(k, l)| !set.contains(k) && !l.trim().is_empty()).map(|(k, l)| json!({"line": k + 1, "text": l})).collect();
            let mut out = json!({"left_lines": left.lines().count(), "right_lines": right.lines().count(), "same": ranges(&same), "kept": kept});
            if args.get("full").and_then(Value::as_bool).unwrap_or(false) {
                out["left"] = json!(left);
                out["right"] = json!(right);
            }
            Ok(out)
        }
        "apply" => {
            let merged = match args.get("left").and_then(Value::as_str) {
                Some(l) => l.to_string(),
                None => wc3_server::merge::without_same(&left, &right),
            };
            let text = ws.merge_apply(&id, &merged)?;
            let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
            let before = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if !dry_run {
                crate::source::write(&id, text.clone())?;
            }
            // What main and config are now.
            let funcs: Vec<&str> = {
                let mut out = Vec::new();
                let mut inside = false;
                for l in text.lines() {
                    if l.starts_with("function main") || l.starts_with("function config") {
                        inside = true;
                    }
                    if inside {
                        out.push(l);
                    }
                    if inside && l.trim_start().starts_with("endfunction") {
                        inside = false;
                    }
                }
                out
            };
            Ok(json!({"lines_before": before.lines().count(), "lines_after": text.lines().count(), "main_and_config": funcs.join("\n"), "written": !dry_run}))
        }
        other => Err(format!("action {other}: show or apply")),
    }
}

/// Lines (0-based) as runs from 1: `[[from, to] ...]`.
fn ranges(lines: &[usize]) -> Vec<[usize; 2]> {
    let mut out: Vec<[usize; 2]> = Vec::new();
    for &l in lines {
        match out.last_mut() {
            Some(r) if r[1] == l => r[1] = l + 1,
            _ => out.push([l + 1, l + 1]),
        }
    }
    out
}

/// The project's workspace, loaded as the editor loads it, and its root.
pub(crate) fn workspace(args: &Value) -> Result<(Workspace, PathBuf), String> {
    let at = PathBuf::from(arg_str(args, "path")?);
    let at = std::path::absolute(&at).unwrap_or(at);
    let (_, manifest, _) = crate::source::load_project(&at)
        .ok_or(format!("{}: no {} in it or above it (project_write makes one)", at.display(), wc3_server::project::MANIFEST))?;
    let root = manifest.parent().ok_or("a manifest without a folder")?.to_path_buf();
    let mut ws = Workspace::default();
    ws.set_roots(vec![root.clone()]);
    ws.take_reports();
    Ok((ws, root))
}

/// The editor's position (UTF-16 columns from 0) of a name's start.
fn position_of(text: &str, o: &parser_rs::Occurrence) -> wc3_server::document::Position {
    let line = parser_rs::lines::lines(&text).nth(o.line - 1).unwrap_or("");
    let before: String = line.chars().take(o.col - 1).collect();
    wc3_server::document::Position::new(o.line as u32 - 1, before.encode_utf16().count() as u32)
}

/// One name to rename: a rename's own arguments, or one of its `renames`.
struct Spec {
    name: String,
    new_name: String,
    file: Option<PathBuf>,
    line: Option<usize>,
}

impl Spec {
    fn of(v: &Value, root: &Path) -> Result<Spec, String> {
        let file = v.get("file").and_then(Value::as_str).map(|f| {
            // Absolute, of the project's folder, or of where the server runs.
            let (p, here) = (root.join(f), std::path::absolute(f).unwrap_or(f.into()));
            if p.exists() { p } else { here }
        });
        Ok(Spec { name: arg_str(v, "name")?.to_string(), new_name: arg_str(v, "new_name")?.to_string(), file, line: v.get("line").and_then(Value::as_u64).map(|l| l as usize) })
    }
}

/// The declaration `spec` means, and every place it's written; or why it
/// can't be renamed.
fn renamed<'a>(ws: &'a Workspace, root: &Path, spec: &Spec) -> Result<(&'a str, &'a parser_rs::Occurrence, Vec<wc3_server::index::Location>), String> {
    let (name, file, line) = (&spec.name, &spec.file, spec.line);
    // The declaration meant: the only one of the name, or the one `file`
    // and `line` pick.
    let mut decls: Vec<(&str, &wc3_server::document::Document, &parser_rs::Occurrence)> = ws
        .all_files()
        .filter(|(id, _, _)| !ws.is_game(id))
        .filter(|(id, _, _)| file.as_deref().is_none_or(|f| Path::new(id) == f))
        .flat_map(|(id, doc, occ)| occ.iter().filter(|o| o.declaration && o.name == *name && line.is_none_or(|l| o.line == l)).map(move |o| (id, doc, o)))
        .collect();
    // A name declared again in the same file and place (a method's
    // overloads) is one.
    decls.dedup_by(|a, b| a.0 == b.0 && a.2.line == b.2.line && a.2.col == b.2.col);
    // A copy in a map's script (`war3map.j`, an earlier build's) isn't
    // the one meant when the name's source is found too: the source is
    // (the copy, apart, stays till the next build). `file` picks the copy.
    if file.is_none() && decls.iter().any(|d| !ws.is_generated(d.0)) {
        decls.retain(|d| !ws.is_generated(d.0));
    }
    let (id, doc, target) = match decls.as_slice() {
        [] => {
            // The game's own: said so.
            let game = ws.all_files().find(|(id, _, occ)| ws.is_game(id) && occ.iter().any(|o| o.declaration && o.name == *name));
            if let Some((id, _, _)) = game {
                let script = Path::new(id).file_name().map_or(id.into(), |n| n.to_string_lossy());
                return Err(format!("`{name}` is the game's ({script}): it can't be renamed"));
            }
            let where_ = file.as_ref().map_or(String::new(), |f| format!(" in {}", relative(root, &f.to_string_lossy())));
            return Err(format!("nothing named `{name}` is declared{where_} in the project: only the project's own names can be renamed"));
        }
        [one] => *one,
        many => {
            let places: Vec<String> = many.iter().map(|(id, _, o)| format!("{}:{} ({:?})", relative(root, id), o.line, o.kind)).collect();
            return Err(format!("`{name}` is declared {} times: give `file` (and `line`) of the one meant: {}", many.len(), places.join(", ")));
        }
    };
    let answer = wc3_server::rename::rename(ws, id, position_of(&doc.text, target), &spec.new_name);
    if !answer.text.is_empty() {
        return Err(answer.text);
    }
    Ok((id, target, answer.locations))
}

/// What the renames may break that no rename sees: an `ExecuteFunc` whose
/// name is made as the game runs and may come to an old one
/// (`talentId + "_start"`), and strings that are one, or JassHelper's name
/// of a member or a struct (`"s__S_m"`), left as they are.
fn unseen(ws: &Workspace, root: &Path, specs: &[(Spec, &parser_rs::Occurrence)], edited: &std::collections::HashSet<(String, u32, u32)>) -> Vec<String> {
    use parser_rs::SymbolKind;
    let mut out = Vec::new();
    let functions: Vec<&str> = specs.iter().filter(|(_, o)| o.kind == SymbolKind::Function).map(|(s, _)| s.name.as_str()).collect();
    let by_name: std::collections::HashMap<&str, &parser_rs::Occurrence> = specs.iter().map(|(s, o)| (s.name.as_str(), *o)).collect();
    for (id, doc, _) in ws.all_files() {
        if ws.is_game(id) || ws.is_generated(id) {
            continue;
        }
        let shown = relative(root, id);
        for c in ws.facts(id).map_or(&[][..], |f| &f.executes) {
            let (head, tail) = &c.ends;
            if c.name.is_some() || (head.is_empty() && tail.is_empty()) {
                continue;
            }
            for f in functions.iter().filter(|f| f.len() >= head.len() + tail.len() && f.starts_with(head.as_str()) && f.ends_with(tail.as_str())) {
                out.push(format!("{shown}:{}: ExecuteFunc of a name made as the game runs ({}) may call `{f}` by its old name", c.line, if head.is_empty() { format!("… + {tail:?}") } else if tail.is_empty() { format!("{head:?} + …") } else { format!("{head:?} + … + {tail:?}") }));
            }
        }
        for l in ws.literals(id) {
            let at = position_of(&doc.text, &parser_rs::Occurrence { line: l.span.start_line, col: l.span.start_col, ..specs[0].1.clone() });
            // Renamed itself (`ExecuteFunc("F")`): its quote aside or not.
            if (0..=1).any(|d| edited.contains(&(id.to_string(), at.line, at.character + d))) {
                continue;
            }
            let lowered = l.text.strip_prefix("s__");
            let is = by_name.get(l.text.as_str()).is_some_and(|o| o.scope == parser_rs::Scope::Project)
                || lowered.is_some_and(|r| r.match_indices('_').any(|(i, _)| by_name.contains_key(&r[..i]) || by_name.contains_key(&r[i + 1..])));
            if is {
                out.push(format!("{shown}:{}: the string {:?} is left as it is", l.span.start_line, l.text));
            }
        }
    }
    out
}

fn rename(args: &Value) -> Result<Value, String> {
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let (ws, root) = workspace(args)?;
    let list = args.get("renames").map(|l| l.as_array().ok_or("'renames' is a list of {name, new_name}")).transpose()?;
    let specs: Vec<Spec> = match list {
        Some(l) => l.iter().map(|v| Spec::of(v, &root)).collect::<Result<_, _>>()?,
        None => vec![Spec::of(args, &root)?],
    };
    if specs.is_empty() {
        return Err("'renames' has none".into());
    }

    // Every one found before any is made: all, or none.
    let mut refused: Vec<String> = Vec::new();
    let mut found = Vec::new();
    for spec in specs {
        match renamed(&ws, &root, &spec) {
            Ok((id, target, places)) => found.push((spec, id, target, places)),
            Err(why) => refused.push(if list.is_some() { format!("`{}` → `{}`: {why}", spec.name, spec.new_name) } else { why }),
        }
    }
    // Two made one, or one made two: seen by no rename alone.
    let mut names: std::collections::HashMap<(&str, String), &str> = std::collections::HashMap::new();
    let mut taken: std::collections::HashMap<(&str, u32, u32), &str> = std::collections::HashMap::new();
    for (spec, id, o, places) in &found {
        let project = o.scope == parser_rs::Scope::Project;
        let scope = if project { format!("{:?} {}", o.scope, o.namespace) } else { format!("{:?} {} {id}", o.scope, o.namespace) };
        if let Some(other) = names.insert((spec.new_name.as_str(), scope), &spec.name) {
            refused.push(format!("`{other}` and `{}` would both be `{}`", spec.name, spec.new_name));
        }
        for l in places {
            if let Some(other) = taken.insert((l.id.as_str(), l.range.start.line, l.range.start.character), &spec.name) {
                refused.push(format!("`{}` and `{other}` are one symbol ({}:{})", spec.name, relative(&root, &l.id), l.range.start.line + 1));
                break;
            }
        }
    }
    if !refused.is_empty() {
        let more = refused.len().saturating_sub(50);
        refused.truncate(50);
        return Err(format!("nothing renamed: {}{}", refused.join("\n"), if more > 0 { format!("\n... and {more} more") } else { String::new() }));
    }
    let edited: std::collections::HashSet<(String, u32, u32)> = taken.keys().map(|(f, l, c)| (f.to_string(), *l, *c)).collect();
    drop((names, taken));
    if found.iter().all(|f| f.3.is_empty()) {
        return Ok(json!({"renamed": 0, "files": [], "note": "the name is already that"}));
    }

    // Each file's new text, then its bytes: all made before any is written.
    let mut by_file: Vec<(String, Vec<(wc3_server::document::Range, String)>)> = Vec::new();
    let mut at_file: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut symbols = Vec::new();
    let mut done = Vec::new();
    for (spec, _, target, places) in found {
        if !places.is_empty() {
            symbols.push(json!({"from": spec.name, "to": spec.new_name, "count": places.len()}));
        }
        for l in places {
            let i = *at_file.entry(l.id.clone()).or_insert_with(|| {
                by_file.push((l.id.clone(), Vec::new()));
                by_file.len() - 1
            });
            by_file[i].1.push((l.range, spec.new_name.clone()));
        }
        done.push((spec, target));
    }
    let mut warnings = unseen(&ws, &root, &done, &edited);
    let warned = warnings.len();
    warnings.truncate(100);
    let mut writes: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut report = Vec::new();
    for (id, mut ranges) in by_file {
        let (doc, _) = ws.file(&id).ok_or(format!("{id}: not in the project any more"))?;
        let path = doc.path.clone().ok_or(format!("{id}: a file without a path"))?;
        ranges.sort_by_key(|(r, _)| (r.start.line, r.start.character));
        let text = replaced(&doc.text, &ranges);
        let shown = relative(&root, &path.to_string_lossy());
        let mut said = json!({"file": shown, "count": ranges.len()});
        // The places of many names are what the list is long of.
        if done.len() == 1 {
            said["at"] = ranges.iter().map(|(r, _)| json!([r.start.line + 1, r.start.character + 1])).collect();
        }
        report.push(said);
        let in_map = wc3_server::map::split(&path).is_some();
        let original = if in_map { wc3_server::map::bytes(&path) } else { std::fs::read(&path).ok() };
        let bytes = if wc3_server::customtext::is_custom_text_file(&path) {
            // The custom script is its text form here: back to its bytes.
            wc3_server::customtext::convert(wc3_server::objects::TO_BYTES, &path.to_string_lossy(), text.as_bytes()).map_err(|e| format!("nothing renamed: {shown}: {e}"))?
        } else {
            // Text that isn't UTF-8 would come back otherwise.
            if original.as_deref().is_some_and(|b| std::str::from_utf8(b).is_err()) {
                return Err(format!("nothing renamed: {shown} isn't UTF-8 text: writing it would change more than the name"));
            }
            text.into_bytes()
        };
        writes.push((path, bytes));
    }
    let total: usize = report.iter().filter_map(|r| r["count"].as_u64()).sum::<u64>() as usize;
    if !dry_run {
        let mut maps = wc3_server::mapfs::MapFs::default();
        for (path, bytes) in writes {
            if wc3_server::map::split(&path).is_some() {
                maps.write(&path, bytes, false, true).map_err(|e| format!("{}: {e:?} (the files before it are renamed)", path.display()))?;
            } else {
                std::fs::write(&path, bytes).map_err(|e| format!("{}: {e} (the files before it are renamed)", path.display()))?;
            }
        }
    }
    let mut out = json!({"renamed": total, "written": !dry_run, "files": report});
    if done.len() == 1 {
        out["from"] = json!(done[0].0.name);
        out["to"] = json!(done[0].0.new_name);
    } else {
        out["names"] = json!(symbols);
    }
    if warned > 0 {
        out["warnings"] = json!(warnings);
        out["warnings_total"] = json!(warned);
    }
    Ok(out)
}

/// `text` with each range (UTF-16 columns, in order, none over another)
/// its new text, in one pass.
fn replaced(text: &str, ranges: &[(wc3_server::document::Range, String)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut next = ranges.iter().peekable();
    for (n, line) in parser_rs::lines::split_inclusive(text).enumerate() {
        let (mut col, mut skip) = (0u32, 0u32);
        for c in line.chars() {
            if let Some((r, new)) = next.peek().filter(|(r, _)| r.start.line as usize == n && r.start.character == col) {
                out.push_str(new);
                skip = r.end.character;
                next.next();
            }
            if col >= skip {
                out.push(c);
            }
            col += c.len_utf16() as u32;
        }
    }
    out
}

fn build(args: &Value) -> Result<Value, String> {
    let mut paths: Vec<PathBuf> = match (args.get("files").and_then(Value::as_array), args.get("dir").and_then(Value::as_str)) {
        (Some(files), None) => files.iter().filter_map(Value::as_str).map(PathBuf::from).collect(),
        (None, Some(dir)) => {
            let mut p: Vec<PathBuf> = std::fs::read_dir(dir)
                .map_err(|e| format!("{dir}: {e}"))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("j")))
                .collect();
            p.sort();
            p
        }
        _ => return Err("give `files` or `dir`".into()),
    };
    paths.retain(|p| p.is_file());
    if paths.is_empty() {
        return Err("no JASS files".into());
    }
    let texts: Vec<(String, String)> = paths
        .iter()
        .map(|p| Ok((p.to_string_lossy().into_owned(), String::from_utf8_lossy(&std::fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?).into_owned())))
        .collect::<Result<_, String>>()?;
    let sources: Vec<(wc3_build::from_jass::Source, jass_rs::Dialect)> = texts.iter().map(|(name, text)| (wc3_build::from_jass::Source { name, text }, jass_rs::Dialect::JassVm)).collect();
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    let options = wc3_build::jass::Options { uglify: flag("uglify"), inline: flag("inline"), dead_code: flag("dead_code"), string_hash: flag("string_hash"), array_size: args.get("array_size").and_then(Value::as_i64).filter(|n| *n >= 2).unwrap_or(wc3_build::jass::ARRAY_SIZE), ..Default::default() };
    // JassHelper's `//! import "path"`: beside the file importing it.
    let import = |from: &str, path: &str| -> Option<(String, String)> {
        let p = std::path::Path::new(from).parent()?.join(path.replace('\\', "/"));
        Some((p.to_string_lossy().into_owned(), String::from_utf8_lossy(&std::fs::read(&p).ok()?).into_owned()))
    };
    let built = wc3_build::from_jass::module_with(&sources, &import).and_then(|m| wc3_build::jass::build_with(&m, &options));
    match built {
        Err(errors) => {
            let errors: Vec<Value> = errors.iter().map(|e| json!({"file": e.origin.file, "line": e.origin.line, "message": e.message})).collect();
            Ok(json!({"built": false, "errors": errors}))
        }
        Ok(wc3_build::jass::Built { script, notes, .. }) => match args.get("out").and_then(Value::as_str) {
            Some(out) => {
                std::fs::write(out, &script).map_err(|e| format!("{out}: {e}"))?;
                Ok(json!({"built": true, "files": paths.len(), "lines": parser_rs::lines::lines(&script).count(), "bytes": script.len(), "notes": notes, "out": out}))
            }
            None => Ok(json!({"built": true, "files": paths.len(), "lines": parser_rs::lines::lines(&script).count(), "bytes": script.len(), "notes": notes, "script": script})),
        },
    }
}

/// A declaration of the game's scripts.
struct Item {
    name: String,
    kind: &'static str,
    script: &'static str,
    line: usize,
    declaration: String,
    comment: String,
}

/// A signature as JASS writes it: `takes unit u, real x returns nothing`.
fn signature(sig: &jass_rs::ast::FunctionSig) -> String {
    let takes = if sig.params.is_empty() {
        "nothing".to_string()
    } else {
        sig.params.iter().map(|p| format!("{} {}", p.type_name, p.name)).collect::<Vec<_>>().join(", ")
    };
    format!("{} takes {takes} returns {}", sig.name, sig.returns.as_deref().unwrap_or("nothing"))
}

fn natives(args: &Value) -> Result<Value, String> {
    use jass_rs::ast::TopLevel;
    let lookup = crate::source::lookup(args);
    if lookup.is_empty() {
        return Err("no game folders: give `path` in a project with game=, or `game`".into());
    }
    let kind = args.get("kind").and_then(Value::as_str).unwrap_or("all");
    let only_script = args.get("script").and_then(Value::as_str);
    let name = args.get("name").and_then(Value::as_str).map(str::to_lowercase);
    let about = args.get("comment").and_then(Value::as_str).map(str::to_lowercase);
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(100) as usize;

    let mut items = Vec::new();
    let mut found = Vec::new();
    for (path, doc) in wc3_server::game::scripts(&lookup) {
        let script = match wc3_server::game::Script::of(&path) {
            Some(wc3_server::game::Script::Common) => "common.j",
            Some(wc3_server::game::Script::Blizzard) => "Blizzard.j",
            Some(wc3_server::game::Script::Ai) => "common.ai",
            None => continue,
        };
        found.push(json!({"script": script, "path": path}));
        if only_script.is_some_and(|s| !s.eq_ignore_ascii_case(script)) {
            continue;
        }
        let program = jass_rs::parse(&doc.text).map_err(|e| format!("{}: line {}: {}", path.display(), e.line, e.message))?;
        let lines: Vec<&str> = parser_rs::lines::lines(&doc.text).collect();
        let mut add = |name: &str, kind: &'static str, line: usize, declaration: String| {
            items.push(Item {
                name: name.to_string(),
                kind,
                script,
                line,
                declaration,
                comment: jass_rs::names::comment_in(&lines, line),
            });
        };
        for item in &program.items {
            match item {
                TopLevel::Native(sig) => {
                    let constant = if sig.is_constant { "constant " } else { "" };
                    add(&sig.name, "native", sig.line, format!("{constant}native {}", signature(sig)));
                }
                TopLevel::Function(f) => {
                    let constant = if f.sig.is_constant { "constant " } else { "" };
                    add(&f.sig.name, "function", f.sig.line, format!("{constant}function {}", signature(&f.sig)));
                }
                TopLevel::Globals(decls) => {
                    for g in decls {
                        let constant = if g.is_constant { "constant " } else { "" };
                        let array = if g.is_array { " array" } else { "" };
                        add(&g.name, "global", g.line, format!("{constant}{}{array} {}", g.type_name, g.name));
                    }
                }
                _ => {}
            }
        }
    }
    let mut items: Vec<Item> = items
        .into_iter()
        .filter(|i| kind == "all" || i.kind == kind)
        .filter(|i| name.as_deref().is_none_or(|n| i.name.to_lowercase().contains(n)))
        .filter(|i| about.as_deref().is_none_or(|c| i.comment.to_lowercase().contains(c)))
        .collect();
    // The exact name first.
    if let Some(n) = &name {
        items.sort_by_key(|i| i.name.to_lowercase() != *n);
    }
    let total = items.len();
    let shown: Vec<Value> = items
        .iter()
        .skip(offset)
        .take(limit)
        .map(|i| {
            let mut v = json!({"name": i.name, "kind": i.kind, "declaration": i.declaration, "script": i.script, "line": i.line});
            if !i.comment.is_empty() {
                v["comment"] = json!(i.comment);
            }
            v
        })
        .collect();
    Ok(json!({"scripts": found, "total": total, "items": shown}))
}

/// `id` against the project's folder, when it's inside it.
pub(crate) fn relative(root: &Path, id: &str) -> String {
    Path::new(id).strip_prefix(root).map_or(id.to_string(), |p| p.to_string_lossy().into_owned())
}

#[cfg(test)]
#[path = "code.test.rs"]
mod tests;
