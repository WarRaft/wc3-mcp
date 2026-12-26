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
            "description": "Fixes a JASS file as the editor's Fix button does: everything that has one meaning only, each fix proved by reading the code again to the same program, every comment kept (an empty else, parentheses that group nothing, a value set to a local that nothing reads and an unused local, when what they set does at most @effect read (the natives' @pure/@effect tags, the map's functions worked out from their code); in any file but strict JASS also style: call, set, local, takes nothing, returns nothing, which this tool leaves unless asked: `exclude: []` or `only: [\"style\"]`). A source is fixed with the code it goes with (every JASS file of the project it sees); a map's war3map.j alone, kept strict JASS. The project's [fix] turns fixes off (all on), and a fix whose lint rule is on (implicit-keyword ...) isn't made; `only` and `exclude` choose for one call. The project's folder: every source of it. Written back unless `dry_run`; how many places each fix changed, per file, and with `dry_run` the changes as a unified diff.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The JASS file (.j .ai; its project, the nearest wc3.bni above it), or the project's folder or wc3.bni: all its sources"},
                "only": {"type": "array", "items": {"type": "string"}, "description": "These fixes only, though [fix] turns them off: life-405, wrapper-call, unused-function ... (a wrong name is answered with the list); `style` is redundant-call, -set, -local, -nothing, -globals: the ones that only write the code shorter, in jass-vm's way"},
                "exclude": {"type": "array", "items": {"type": "string"}, "description": "All that [fix] leaves on but these (default [\"style\"] when `only` isn't given: classic JASS's keywords kept; `[]` makes style's too)"},
                "dry_run": {"type": "boolean", "description": "Say what would change, with a diff, write nothing"},
                "diff_lines": {"type": "integer", "minimum": 0, "description": "dry_run: the diff's lines at most (default 400)"},
            }, "required": ["path"]},
        },
        {
            "name": "code_merge",
            "description": "A deprotected map's script (war3map.j moved into the project's code, a non-strict file) has what a build makes again of the map's files written into its main and config (a protected map's World Editor functions inlined): this merges them back. `show`: two texts, as the editor's Merge button shows them: `left` the file's main and config with what they call of World Editor's (InitCustomTeams, CreateAllUnits, InitGlobals, InitTrig_* ...) put in, `right` main and config as World Editor's script would have them (the build's, made of the map's roots, and the file's own World Editor functions the build doesn't make, called in World Editor's order), put in the same way, so they compare line by line whatever the calls' order; `same` the left's lines (from 1) the right has too: duplicates to take out; `kept` the rest of the left's lines with their text. `apply`: the file with `left` put back (default: the left without every `same` line): its main, config and the functions the build makes taken out, the file's own World Editor functions whose lines were all taken out of main called again at its top, functions and globals added in `left` kept; `lost_comments` the comments of the lines taken out (to look at). Written back unless `dry_run`.",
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
            "description": "Renames a name of a project's code everywhere it means that symbol, as the editor's rename does: a function, global, local, parameter, type, struct, method, field, library, scope ... in every file of the project (JASS, vJASS, Zinc, Lua, AngelScript; the custom script inside a map too), shadowing and scopes respected. Natives' declarations and the game's scripts are never touched: a native's or a game function's uses in the project are redirected (a hook: CreateUnit → CreateUnitHook, the native as it was; the hook's own call stays), and the project's own function of a native's name is renamed alone. Refused, with why and nothing written, when it can't be done safely: a name declared nowhere, a game's FDF frame, a member declared in several structs, a new name that isn't a name or is already declared there, a map that can't be written. Give the current name; when several declarations have it (two functions' locals), `file` and `line` pick one. Many names at once by `renames`: the project is read once, and all are renamed or none (made at once: a name another of the list gives up is free, a → b with b → c, a swap). `warnings`: what may still use an old name, an ExecuteFunc of a name made as the game runs (talentId + \"_start\") and strings left as they are (\"s__S_m\"). `dry_run` shows the edits without writing. Lines and columns from 1.",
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
            "name": "code_move",
            "description": "Moves a declaration of a file's top (a function, a global, a struct, a library or scope, a native, a type ...) of a project's code into another file of it (made when it isn't there), as the editor's Refactor > Move to File (the wc3-rs server's `refactor`), its name and every use as they were: a block with the comment lines right above it, put at the file's end; a global into the file's globals block (one made at its top when it has none). Only from a file's top: one in a library or scope stays (moved out, what sees it would change). The file's line endings kept; both files read again after, and nothing written if either wouldn't parse or a comment would be lost; a file it leaves empty stays (`emptied`). `dry_run`: the two files' changes as a diff.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "name": {"type": "string", "description": "The declaration: a function, global, struct, library, native, type ..."},
                "to": {"type": "string", "description": "The file it goes to (of the project's folder, or absolute)"},
                "file": {"type": "string", "description": "The file it's in, when several declare the name"},
                "dry_run": {"type": "boolean", "description": "The diff only, nothing written"},
            }, "required": ["path", "name", "to"]},
        },
        {
            "name": "code_extract",
            "description": "Makes lines of a function (whole statements of one block) a function of their own, put above it, called where they were, as the editor's Refactor > Extract Function (the wc3-rs server's `refactor`): the locals and parameters they read its parameters (in the order they're first used), a value they set that's read after them (or on a loop's next round) what it returns (`set x = F(...)`), a local only they use moved into it. Refused with why: a return among them, an exitwhen of a loop around them, a local array, two values to give back (JASS returns one), a name taken. Nothing written if the file wouldn't parse after or a comment would be lost. `dry_run`: the diff.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "file": {"type": "string", "description": "The file (of the project's folder, or absolute)"},
                "first": {"type": "integer", "minimum": 1, "description": "The first line (from 1)"},
                "last": {"type": "integer", "minimum": 1, "description": "The last line (from 1, in)"},
                "name": {"type": "string", "description": "The new function's name (default: the function's with Part, one that's free)"},
                "dry_run": {"type": "boolean", "description": "The diff only, nothing written"},
            }, "required": ["path", "file", "first", "last"]},
        },
        {
            "name": "code_extract_local",
            "description": "Makes an expression of a statement a local of its function, its place the local's name, as the editor's Refactor > Extract to Local: the local declared after the function's locals and set right above the statement (`set n = e`), or declared right above a local whose initial value it is, or given the value itself when it reads nothing (literals). Its type the expression's (a literal's, a name's, a call's, an operator's; the project's declarations seen). Refused with why: not a whole expression, its type unknown, made at another time (on an and/or's right when it calls or reads an array, after a call of its statement when it reads a name, an elseif's condition, a debug statement's), a name taken. `dry_run`: the diff.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "file": {"type": "string", "description": "The file (of the project's folder, or absolute)"},
                "line": {"type": "integer", "minimum": 1, "description": "The expression's line (from 1)"},
                "column": {"type": "integer", "minimum": 1, "description": "Its first character's column (from 1, in characters)"},
                "end_line": {"type": "integer", "minimum": 1, "description": "The line it ends on (default: `line`)"},
                "end_column": {"type": "integer", "minimum": 1, "description": "The column just after its last character (from 1)"},
                "name": {"type": "string", "description": "The local's name (default: one of what it is, `unitX` of GetUnitX(u), else `value`, free)"},
                "dry_run": {"type": "boolean", "description": "The diff only, nothing written"},
            }, "required": ["path", "file", "line", "column", "end_column"]},
        },
        {
            "name": "code_inline",
            "description": "Inlines what's at a position, as the editor's Refactor > Inline. A local's name: each read made its value, its `local` line (and its one `set`) gone; refused when the value would differ (a name it reads set between, a call between when it reads a global, a value that calls used more than once or not right after). A call: made the function's value (a function of `return e` alone) or its lines (one returning nothing, with no locals and no return), the parameters the arguments, parentheses where the operators' order needs them; an argument that calls only where it's used once, in order. A function's own name where it's declared: every call of it in the project's code, and the function taken away when nothing names it any more (calls that can't be inlined: kept, each with why). `dry_run`: the diffs.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "file": {"type": "string", "description": "The file (of the project's folder, or absolute)"},
                "line": {"type": "integer", "minimum": 1, "description": "The line (from 1)"},
                "column": {"type": "integer", "minimum": 1, "description": "A column of the name (from 1, in characters)"},
                "dry_run": {"type": "boolean", "description": "The diffs only, nothing written"},
            }, "required": ["path", "file", "line", "column"]},
        },
        {
            "name": "code_natives",
            "description": "Declarations of the functions a project's code calls and nothing declares (the target game's natives: a modified game's, memory hacking's ...): one native each, its parameters' types told by the arguments it's called with, its value's by what's wanted where it's called (a set's variable, a parameter, a condition), nothing when only called as a statement; what nothing tells is integer, marked so. The text, or written to `to` (a file of the project's code: it's read with the rest). Each with where it's called.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "to": {"type": "string", "description": "The file to write (of the project's folder, or absolute; replaced); left out: the text only"},
            }, "required": ["path"]},
        },
        {
            "name": "code_cut",
            "description": "Cuts a library (or scope) out of a project's code: first what outside it uses it, each of its functions, globals and structs others name (with where), the libraries that require it, strings that are one of its names (ExecuteFunc's); with `write` the library taken out, its name out of the others' requires, and with `stubs` what's still used declared in a file of its own (`natives`: native declarations, for a game that has them; `functions`: functions doing nothing, returning 0, null, false or \"\"; globals as they were declared). Nothing written unless `write`.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project: its wc3.bni, its folder, or any file in it"},
                "library": {"type": "string", "description": "The library's or scope's name"},
                "write": {"type": "boolean", "description": "Take it out (default false: what uses it only)"},
                "stubs": {"type": "string", "enum": ["natives", "functions"], "description": "With `write`: what's still used declared again"},
                "to": {"type": "string", "description": "The stubs' file (default: <library>_stubs.j beside the library's file)"},
            }, "required": ["path", "library"]},
        },
        {
            "name": "jass_build",
            "description": "Builds JASS files into one script the game reads (wc3-build), JassHelper's preprocessor run over them all first (textmacro/runtextmacro, novjass, import beside the file): this toolchain's JASS (set, call, local, takes nothing returns nothing left out; locals anywhere; globals at the top level; any number of main and config) made the game's: main and config merged, globals into globals and sorted, functions sorted so none calls one below it (a cycle goes through TriggerEvaluate, as JassHelper's .evaluate), locals to the top. Give the files (in their order) or a folder (its .j files, sorted by name); the script is written to `to`, or given back. Errors with their file and line.",
            "inputSchema": {"type": "object", "properties": {
                "files": {"type": "array", "items": {"type": "string"}, "description": "JASS files, in the order their main and config parts run"},
                "dir": {"type": "string", "description": "A folder: its .j files, sorted by name, in place of `files`"},
                "to": {"type": "string", "description": "Where to write the script; given back when left out"},
                "uglify": {"type": "boolean", "description": "Shorter names: everything the game doesn't need as it is (the map's functions but main and config, globals, types, locals, parameters) renamed a, b ... a1, the most used the shortest; names in ExecuteFunc(\"F\") and TriggerRegisterVariableEvent literals with them (default false)"},
                "inline": {"type": "boolean", "description": "As JassHelper inlines: a one-line function's calls are what its line does, where nothing can change (each parameter read once, in order, calls after them) (default false)"},
                "dead_code": {"type": "boolean", "description": "The functions and globals nothing reachable from main and config uses left out (default false)"},
                "string_hash": {"type": "boolean", "description": "StringHash(\"text\") of an ASCII literal made the number the game gives (its SStrHash2), so the game hashes nothing as it runs (default false)"},
                "array_size": {"type": "integer", "description": "The elements of one of the game's arrays, its JASS_MAX_ARRAY_SIZE (default 8192; some modified games have more): an array sized past the rest is split, and a struct without a size that has array members has as many instances as their elements fit in one (JassHelper's 8191 / size - 1)"},
            }},
        },
        {
            "name": "jass_natives",
            "description": "What the game's scripts declare, as a project sees them (common.j, Blizzard.j, common.ai through its game= folders and map roots, the last found winning: UjAPI's common.j over the game's; jvm.j, wc3-run's own natives, for a project that builds for it, script=jvm): natives, functions and globals, each with its declaration, the script and line it's in, and the comment written above it. Search by name (any part, any case); an exact name first. Use it to find the native for a job, or what one takes.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "Any file or folder of the project (the nearest wc3.bni above it)"},
                "game": {"type": "array", "items": {"type": "string"}, "description": "The game's folders, lowest first, in place of the project's"},
                "roots": {"type": "array", "items": {"type": "string"}, "description": "The map's roots, lowest first, in place of the project's"},
                "name": {"type": "string", "description": "A part of the name to look for, any case; all when left out"},
                "comment": {"type": "string", "description": "A part of the comment to look for, any case"},
                "kind": {"type": "string", "enum": ["native", "function", "global", "all"], "description": "What to list (default all)"},
                "script": {"type": "string", "enum": ["common.j", "jvm.j", "Blizzard.j", "common.ai"], "description": "Only this script's"},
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
        "code_move" => move_symbol(args),
        "code_extract" => extract(args),
        "code_extract_local" => extract_local(args),
        "code_inline" => inline(args),
        "code_natives" => natives_of_calls(args),
        "code_cut" => cut_library(args),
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

    let (mut ws, root) = workspace(args)?;
    ws.republish_all();
    let mut files = 0;
    let mut problems = Vec::new();
    let mut left_out = Vec::new();
    // (AngelScript's compiler's problems too: waited for.)
    for msg in ws.take_reports_waiting() {
        let ServerMsg::File { id, diagnostics, .. } = msg else { continue };
        files += 1;
        if only.as_deref().is_some_and(|f| Path::new(&id) != f) {
            continue;
        }
        let shown = relative(&root, &id);
        if ws.is_remade(&id) {
            left_out.push(json!([shown, "a build makes this script anew of the project's code: the one here is read by nothing (`strict` checks it as the game reads it)"]));
        }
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
    Ok(json!({"project": root, "files": files, "total": total, "shown": problems.len(), "by_rule": by_rule, "by_file": by_file, "left_out": left_out, "problems": problems}))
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
    // An agent's call changes meaning only, unless it asks for style: the
    // editor's button is the one that writes jass-vm's way.
    let only = names("only")?;
    let exclude = names("exclude")?.unwrap_or_else(|| if only.is_none() { vec!["style".into()] } else { vec![] });
    let pick = wc3_server::fix::Pick::new(only.as_deref(), &exclude)?;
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
            // Comments of the lines taken out (World Editor's own, as a rule): said, to be looked at.
            let lost = lost_comments(&before, &text);
            Ok(json!({"lines_before": before.lines().count(), "lines_after": text.lines().count(), "main_and_config": funcs.join("\n"), "lost_comments": lost, "written": !dry_run}))
        }
        other => Err(format!("action {other}: show or apply")),
    }
}

use wc3_server::refactor::lost_comments;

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
/// The project's model, kept between calls (one project's: another's
/// takes its place): each call reads again only the files whose time or
/// size changed since the last (`Workspace::disk_changed`), as the editor
/// does when files change on disk; a project read anew is read whole.
struct Kept {
    root: PathBuf,
    ws: Workspace,
    stamps: std::collections::HashMap<PathBuf, (std::time::SystemTime, u64)>,
}

static KEPT: std::sync::Mutex<Option<Kept>> = std::sync::Mutex::new(None);

/// The kept model, for the call (`workspace`).
pub(crate) struct Ws(std::sync::MutexGuard<'static, Option<Kept>>);

impl std::ops::Deref for Ws {
    type Target = Workspace;
    fn deref(&self) -> &Workspace {
        &self.0.as_ref().expect("kept").ws
    }
}

impl std::ops::DerefMut for Ws {
    fn deref_mut(&mut self) -> &mut Workspace {
        &mut self.0.as_mut().expect("kept").ws
    }
}

/// Each file's time and size under the project's folder and the roots
/// and sources outside it (hidden folders, `build/`, the game's aside).
fn stamps(root: &Path) -> std::collections::HashMap<PathBuf, (std::time::SystemTime, u64)> {
    let mut out = std::collections::HashMap::new();
    let mut places = vec![root.to_path_buf()];
    if let Ok(src) = std::fs::read_to_string(root.join(wc3_server::project::MANIFEST)) {
        let (p, _) = wc3_server::project::load(root, &src);
        places.extend(p.roots.iter().chain(p.sources.iter().map(|m| &m.base)).filter(|r| !r.starts_with(root)).cloned());
    }
    while let Some(at) = places.pop() {
        let Ok(meta) = std::fs::metadata(&at) else { continue };
        if meta.is_file() {
            out.insert(at, (meta.modified().unwrap_or(std::time::UNIX_EPOCH), meta.len()));
            continue;
        }
        for e in std::fs::read_dir(&at).into_iter().flatten().flatten() {
            let name = e.file_name();
            let name = name.to_string_lossy();
            if name.starts_with('.') || (at == root && (name == "build" || name == "node_modules")) {
                continue;
            }
            places.push(e.path());
        }
    }
    out
}

pub(crate) fn workspace(args: &Value) -> Result<(Ws, PathBuf), String> {
    let at = PathBuf::from(arg_str(args, "path")?);
    let at = std::path::absolute(&at).unwrap_or(at);
    let (_, manifest, _) = crate::source::load_project(&at)
        .ok_or(format!("{}: no {} in it or above it (project_write makes one)", at.display(), wc3_server::project::MANIFEST))?;
    let root = manifest.parent().ok_or("a manifest without a folder")?.to_path_buf();
    // A call that failed half way leaves no model to trust: read anew.
    let mut kept = KEPT.lock().unwrap_or_else(|e| {
        let mut g = e.into_inner();
        *g = None;
        g
    });
    let now = stamps(&root);
    match kept.as_mut() {
        Some(k) if k.root == root => {
            let mut changed: Vec<PathBuf> = now.iter().filter(|(p, s)| k.stamps.get(*p) != Some(s)).map(|(p, _)| p.clone()).collect();
            changed.extend(k.stamps.keys().filter(|p| !now.contains_key(*p)).cloned());
            if !changed.is_empty() {
                k.ws.disk_changed(&changed);
            }
            k.stamps = now;
            k.ws.take_reports();
        }
        _ => {
            // The last project's model gone before this one's is made.
            *kept = None;
            let mut ws = Workspace::default();
            ws.set_roots(vec![root.clone()]);
            ws.take_reports();
            *kept = Some(Kept { root: root.clone(), ws, stamps: now });
        }
    }
    Ok((Ws(kept), root))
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

type Declared<'a> = (&'a str, &'a wc3_server::document::Document, &'a parser_rs::Occurrence);

/// Every place the declaration `spec` means (`declared`) is written; or
/// why it can't be renamed. `freed`: the other declarations renamed in
/// the same call, whose names are free then.
fn renamed<'a>(ws: &'a Workspace, (id, doc, target): Declared<'a>, spec: &Spec, freed: &[(&str, usize, usize)]) -> Result<Vec<wc3_server::index::Location>, String> {
    let answer = wc3_server::rename::rename_freeing(ws, id, position_of(&doc.text, target), &spec.new_name, freed);
    if !answer.text.is_empty() {
        return Err(answer.text);
    }
    Ok(answer.locations)
}

/// The declaration `spec` means; or why it can't be renamed.
fn declared<'a>(ws: &'a Workspace, root: &Path, spec: &Spec) -> Result<Declared<'a>, String> {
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
    match decls.as_slice() {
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
        [one] => Ok(*one),
        many => {
            let places: Vec<String> = many.iter().map(|(id, _, o)| format!("{}:{} ({:?})", relative(root, id), o.line, o.kind)).collect();
            Err(format!("`{name}` is declared {} times: give `file` (and `line`) of the one meant: {}", many.len(), places.join(", ")))
        }
    }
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

    // Every one found before any is made: all, or none. Made at once: a
    // name another renames away is free (a → b, b → c; a swap).
    let mut refused: Vec<String> = Vec::new();
    let said = |spec: &Spec, why: String| if list.is_some() { format!("`{}` → `{}`: {why}", spec.name, spec.new_name) } else { why };
    let mut declarations = Vec::new();
    for spec in specs {
        match declared(&ws, &root, &spec) {
            Ok(d) => declarations.push((spec, d)),
            Err(why) => refused.push(said(&spec, why)),
        }
    }
    let keys: Vec<Option<(&str, usize, usize)>> = declarations.iter().map(|(s, (id, _, o))| (s.name != s.new_name).then_some((*id, o.line, o.col))).collect();
    let mut found = Vec::new();
    for (i, (spec, d)) in declarations.into_iter().enumerate() {
        let freed: Vec<(&str, usize, usize)> = keys.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(_, k)| *k).collect();
        match renamed(&ws, d, &spec, &freed) {
            Ok(places) => found.push((spec, d.0, d.2, places)),
            Err(why) => refused.push(said(&spec, why)),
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

/// `code_cut`: see its description.
fn cut_library(args: &Value) -> Result<Value, String> {
    use jass_rs::ast::{Access, TopLevel};
    let (ws, root) = workspace(args)?;
    let name = arg_str(args, "library")?.to_string();
    let write = args.get("write").and_then(Value::as_bool).unwrap_or(false);
    let dialect = jass_rs::lexer::Dialect::VJass;
    // Its file and declaration.
    let mut found = None;
    for (id, doc, _) in ws.all_files().filter(|(id, doc, _)| !ws.is_game(id) && !ws.is_generated(id) && doc.language == wc3_server::document::Language::Jass) {
        let Ok(p) = jass_rs::parse_with(&doc.text, dialect) else { continue };
        if let Some(l) = p.items.iter().find_map(|i| match i {
            TopLevel::Library(l) if l.name == name => Some(l.clone()),
            _ => None,
        }) {
            found = Some((id.to_string(), doc, l));
            break;
        }
    }
    let (id, doc, lib) = found.ok_or_else(|| format!("no library or scope '{name}' at a file's top in the project"))?;
    // What it gives others: each by the name they know it by.
    struct Member {
        known: String,
        kind: &'static str,
        item: TopLevel,
    }
    let mut members: Vec<Member> = Vec::new();
    let known = |n: &str, a: Access| match a {
        Access::Public => Some(format!("{name}_{n}")),
        Access::Private => None,
        _ => Some(n.to_string()),
    };
    fn flat(items: &[TopLevel], out: &mut Vec<TopLevel>) {
        for i in items {
            match i {
                TopLevel::Library(l) => flat(&l.items, out),
                TopLevel::Globals(gs) => out.extend(gs.iter().map(|g| TopLevel::Global(g.clone()))),
                _ => out.push(i.clone()),
            }
        }
    }
    let mut items = Vec::new();
    flat(&lib.items, &mut items);
    for i in items {
        let (n, kind) = match &i {
            TopLevel::Function(f) => (known(&f.sig.name, f.sig.modifiers.access), "function"),
            TopLevel::Global(g) => (known(&g.name, g.modifiers.access), "global"),
            TopLevel::Struct(st) => (known(&st.name, st.modifiers.access), "struct"),
            _ => (None, ""),
        };
        if let Some(known) = n {
            members.push(Member { known, kind, item: i });
        }
    }
    let inside = |fid: &str, line: usize| fid == id && line >= lib.line && line <= lib.end_line;
    let mut used = Vec::new();
    let mut required_by = Vec::new();
    let mut strings = Vec::new();
    for (fid, _, occ) in ws.all_files().filter(|(f, _, _)| !ws.is_game(f)) {
        for o in occ.iter().filter(|o| !o.declaration && !inside(fid, o.line)) {
            if o.kind == parser_rs::SymbolKind::Library && o.name == name {
                required_by.push(format!("{}:{}", relative(&root, fid), o.line));
            }
        }
        for l in ws.literals(fid).iter().filter(|l| !inside(fid, l.span.start_line)) {
            if members.iter().any(|m| m.known == l.text) {
                strings.push(format!("{}:{}: {:?}", relative(&root, fid), l.span.start_line, l.text));
            }
        }
    }
    let mut still: Vec<&Member> = Vec::new();
    let root_ref = &root;
    let inside = &inside;
    for m in &members {
        let at: Vec<String> = ws
            .all_files()
            .filter(|(f, _, _)| !ws.is_game(f))
            .flat_map(|(fid, _, occ)| occ.iter().filter(move |o| !o.declaration && o.scope == parser_rs::Scope::Project && o.symbol_name() == m.known && !inside(fid, o.line)).map(move |o| format!("{}:{}", relative(root_ref, fid), o.line)))
            .collect();
        if !at.is_empty() {
            used.push(json!({"name": m.known, "kind": m.kind, "uses": at.len(), "at": at.iter().take(10).collect::<Vec<_>>()}));
            still.push(m);
        }
    }
    let shown = relative(&root, &id);
    let mut out = json!({"library": name, "file": shown, "lines": [lib.line, lib.end_line], "used_outside": used, "required_by": required_by, "strings": strings, "written": false});
    if !write {
        return Ok(out);
    }
    let stubs = args.get("stubs").and_then(Value::as_str);
    if let Some(m) = still.iter().find(|m| m.kind == "struct").filter(|_| stubs.is_some()) {
        return Err(format!("nothing written: the struct '{}' is still used, and no stub stands for a struct", m.known));
    }
    // Its file without it; the others' requires without it.
    let path = doc.path.clone().ok_or("a file without a path")?;
    let lines: Vec<&str> = parser_rs::lines::split_inclusive(&doc.text).collect();
    let mut edits: std::collections::BTreeMap<PathBuf, String> = std::collections::BTreeMap::new();
    edits.insert(path.clone(), lines[..lib.line - 1].iter().chain(&lines[lib.end_line..]).copied().collect());
    for r in &required_by {
        let (file, line) = r.rsplit_once(':').ok_or("a place")?;
        let line: usize = line.parse().map_err(|_| "a line")?;
        let fp = if Path::new(file).is_absolute() { PathBuf::from(file) } else { root.join(file) };
        let text = match edits.get(&fp) {
            Some(t) => t.clone(),
            None => std::fs::read_to_string(&fp).map_err(|e| format!("{}: {e}", fp.display()))?,
        };
        let mut ls: Vec<String> = parser_rs::lines::split_inclusive(&text).map(String::from).collect();
        let Some(l) = ls.get_mut(line - 1) else { continue };
        *l = without_requirement(l, &name);
        edits.insert(fp, ls.concat());
    }
    if let Some(kind) = stubs {
        let mut text = format!("// What's left of the library {name} (code_cut): still used, declared again.\n");
        for m in &still {
            match &m.item {
                TopLevel::Function(f) => {
                    let takes = if f.sig.params.is_empty() { "nothing".to_string() } else { f.sig.params.iter().map(|p| format!("{} {}", p.type_name, p.name)).collect::<Vec<_>>().join(", ") };
                    let returns = f.sig.returns.clone().unwrap_or_else(|| "nothing".into());
                    if kind == "natives" {
                        text.push_str(&format!("native {} takes {takes} returns {returns}\n", m.known));
                    } else {
                        let value = match returns.as_str() {
                            "nothing" => String::new(),
                            "integer" | "real" => "    return 0\n".into(),
                            "boolean" => "    return false\n".into(),
                            "string" => "    return \"\"\n".into(),
                            _ => "    return null\n".into(),
                        };
                        text.push_str(&format!("function {} takes {takes} returns {returns}\n{value}endfunction\n", m.known));
                    }
                }
                TopLevel::Global(g) => {
                    let line = lines.get(g.line - 1).map_or(String::new(), |l| l.trim().trim_start_matches("public ").to_string());
                    let line = if m.known != g.name { line.replacen(&g.name, &m.known, 1) } else { line };
                    text.push_str(&format!("globals\n    {line}\nendglobals\n"));
                }
                _ => {}
            }
        }
        let to = match args.get("to").and_then(Value::as_str) {
            Some(t) if Path::new(t).is_absolute() => PathBuf::from(t),
            Some(t) => root.join(t),
            None => path.with_file_name(format!("{name}_stubs.j")),
        };
        edits.insert(to.clone(), text);
        out["stubs"] = json!(relative(&root, &to.to_string_lossy()));
    }
    for (p, t) in &edits {
        if let Err(e) = jass_rs::parse_with(t, dialect) {
            return Err(format!("nothing written: {} wouldn't parse ({}:{}: {})", relative(&root, &p.to_string_lossy()), e.line, e.col, e.message));
        }
    }
    for (p, t) in &edits {
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(p, t).map_err(|e| format!("{}: {e}", p.display()))?;
    }
    out["written"] = json!(true);
    Ok(out)
}

/// A library's header line without `name` among its requires (`needs`,
/// `uses`, `optional` ones too); the keyword gone with the last.
fn without_requirement(line: &str, name: &str) -> String {
    let lower = line.to_lowercase();
    let Some((kw_at, kw)) = ["requires", "needs", "uses"].iter().filter_map(|k| lower.find(&format!(" {k} ")).map(|i| (i, *k))).min() else { return line.to_string() };
    let list_at = kw_at + kw.len() + 2;
    let end = line.trim_end_matches(['\r', '\n']).len();
    let rest = &line[list_at..end];
    let (list, tail) = match rest.find("initializer") {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let kept: Vec<&str> = list.split(',').map(str::trim).filter(|x| !x.is_empty() && x.trim_start_matches("optional ").trim() != name).collect();
    let head = &line[..kw_at];
    let newline = &line[end..];
    let tail = if tail.is_empty() { String::new() } else { format!(" {}", tail.trim()) };
    if kept.is_empty() {
        format!("{head}{tail}{newline}")
    } else {
        format!("{head} {kw} {}{tail}{newline}", kept.join(", "))
    }
}

/// `code_natives`: see its description.
fn natives_of_calls(args: &Value) -> Result<Value, String> {
    let (ws, root) = workspace(args)?;
    struct Seen {
        args: Vec<Option<String>>,
        returns: Option<String>,
        valued: bool,
        at: Vec<String>,
        counts: std::collections::BTreeSet<usize>,
    }
    let mut seen: std::collections::BTreeMap<String, Seen> = std::collections::BTreeMap::new();
    let mut ids: Vec<&str> = ws.all_files().filter(|(id, doc, _)| !ws.is_game(id) && doc.language == wc3_server::document::Language::Jass).map(|(id, _, _)| id).collect();
    ids.sort_unstable();
    let mut blind = Vec::new();
    for id in ids {
        let Some(calls) = ws.unknown_calls(id) else {
            blind.push(relative(&root, id));
            continue;
        };
        for u in calls {
            let s = seen.entry(u.name.clone()).or_insert_with(|| Seen { args: Vec::new(), returns: None, valued: false, at: Vec::new(), counts: Default::default() });
            s.counts.insert(u.args.len());
            if s.args.len() < u.args.len() {
                s.args.resize(u.args.len(), None);
            }
            for (i, a) in u.args.iter().enumerate() {
                if s.args[i].is_none() {
                    s.args[i] = a.clone();
                }
            }
            if s.returns.is_none() {
                s.returns = u.returns.clone();
            }
            s.valued |= !u.statement;
            if s.at.len() < 5 {
                s.at.push(format!("{}:{}", relative(&root, id), u.line));
            }
        }
    }
    let mut text = String::from("// Called by the project's code, declared nowhere: the target game's natives (code_natives).\n");
    let mut items = Vec::new();
    for (name, s) in &seen {
        let mut guessed: Vec<String> = Vec::new();
        let params: Vec<String> = s
            .args
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let t = a.clone().unwrap_or_else(|| {
                    guessed.push(format!("argument {}", i + 1));
                    "integer".into()
                });
                format!("{t} a{}", i + 1)
            })
            .collect();
        let returns = match (&s.returns, s.valued) {
            (Some(r), _) => r.clone(),
            (None, false) => "nothing".into(),
            (None, true) => {
                guessed.push("its value".into());
                "integer".into()
            }
        };
        let takes = if params.is_empty() { "nothing".to_string() } else { params.join(", ") };
        let mut note = Vec::new();
        if !guessed.is_empty() {
            note.push(format!("{} not told: integer", guessed.join(", ")));
        }
        if s.counts.len() > 1 {
            note.push(format!("called with {} arguments", s.counts.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" or ")));
        }
        let line = format!("native {name} takes {takes} returns {returns}");
        text.push_str(&line);
        if !note.is_empty() {
            text.push_str(&format!(" // {}", note.join("; ")));
        }
        text.push('\n');
        items.push(json!({"name": name, "declaration": line, "notes": note, "called": s.at}));
    }
    let mut out = json!({"total": items.len(), "natives": items});
    if !blind.is_empty() {
        out["unchecked"] = json!({"note": "files that see no game's common.j (give the project game=): every native would be unknown in them, so they aren't looked at", "total": blind.len(), "items": blind.iter().take(20).collect::<Vec<_>>()});
    }
    match args.get("to").and_then(Value::as_str) {
        Some(to) => {
            let to = if Path::new(to).is_absolute() { PathBuf::from(to) } else { root.join(to) };
            if seen.is_empty() {
                return Ok(out);
            }
            if let Some(dir) = to.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
            }
            std::fs::write(&to, &text).map_err(|e| format!("{}: {e}", to.display()))?;
            out["written"] = json!(relative(&root, &to.to_string_lossy()));
        }
        None => out["text"] = json!(text),
    }
    Ok(out)
}

/// `code_move`: see its description.
fn move_symbol(args: &Value) -> Result<Value, String> {
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let (ws, root) = workspace(args)?;
    let name = arg_str(args, "name")?.to_string();
    let spec = Spec::of(&json!({"name": name, "new_name": name, "file": args.get("file")}), &root)?;
    let (id, _, o) = declared(&ws, &root, &spec)?;
    if o.scope != parser_rs::Scope::Project {
        return Err(format!("'{name}' is a {:?} inside something: only a declaration of a file's top moves", o.kind));
    }
    let m = wc3_server::refactor::move_to_file(&ws, id, &name, Path::new(arg_str(args, "to")?))?;
    let (fs, ts) = (relative(&root, &m.from.to_string_lossy()), relative(&root, &m.to.to_string_lossy()));
    let mut out = json!({"moved": m.name, "from": fs, "to": ts, "lines": m.lines, "written": !dry_run, "made": m.to_was.is_none(), "emptied": m.from_text.trim().is_empty()});
    if dry_run {
        let src = &ws.file(id).ok_or("gone")?.0.text;
        let mut diff = unified(&fs, src, &m.from_text);
        diff.extend(unified(&ts, m.to_was.as_deref().unwrap_or(""), &m.to_text));
        out["diff"] = json!(diff.join("\n"));
        return Ok(out);
    }
    if let Some(dir) = m.to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&m.to, &m.to_text).map_err(|e| format!("{}: {e}", m.to.display()))?;
    std::fs::write(&m.from, &m.from_text).map_err(|e| format!("{}: {e} ({} has it already: take it out by hand)", m.from.display(), ts))?;
    Ok(out)
}

/// `code_extract`: see its description.
fn extract(args: &Value) -> Result<Value, String> {
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let (ws, root) = workspace(args)?;
    let file = PathBuf::from(arg_str(args, "file")?);
    let file = if file.is_absolute() { file } else { root.join(file) };
    let file = std::path::absolute(&file).unwrap_or(file);
    let id = file.to_string_lossy().into_owned();
    let line = |k: &str| args.get(k).and_then(Value::as_u64).map(|n| n as usize).ok_or(format!("`{k}`: a line from 1"));
    let (first, last) = (line("first")?, line("last")?);
    let name = match args.get("name").and_then(Value::as_str) {
        Some(n) => n.to_string(),
        None => {
            let probe = wc3_server::refactor::extract_function(&ws, &id, first, last, "WC3_EXTRACT_PROBE")?;
            wc3_server::refactor::free_name(&ws, &probe.from)
        }
    };
    let e = wc3_server::refactor::extract_function(&ws, &id, first, last, &name)?;
    let rel = relative(&root, &id);
    let mut out = json!({"name": name, "from": e.from, "file": rel, "line": e.line, "params": e.params, "returns": e.returns, "written": !dry_run});
    if dry_run {
        let before = &ws.file(&id).ok_or("gone")?.0.text;
        out["diff"] = json!(unified(&rel, before, &e.text).join("\n"));
        return Ok(out);
    }
    std::fs::write(&file, &e.text).map_err(|err| format!("{}: {err}", file.display()))?;
    Ok(out)
}

/// The project's workspace and the file `file` names: its path and id.
fn project_file(args: &Value) -> Result<(Ws, PathBuf, PathBuf, String), String> {
    let (ws, root) = workspace(args)?;
    let file = PathBuf::from(arg_str(args, "file")?);
    let file = if file.is_absolute() { file } else { root.join(file) };
    let file = std::path::absolute(&file).unwrap_or(file);
    let id = file.to_string_lossy().into_owned();
    Ok((ws, root, file, id))
}

/// `code_extract_local`: see its description.
fn extract_local(args: &Value) -> Result<Value, String> {
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let (ws, root, file, id) = project_file(args)?;
    let num = |k: &str| args.get(k).and_then(Value::as_u64).map(|n| n as usize).ok_or(format!("`{k}`: a number from 1"));
    let line = num("line")?;
    let from = (line, num("column")?);
    let to = (args.get("end_line").and_then(Value::as_u64).map_or(line, |n| n as usize), num("end_column")?);
    let (l, name) = wc3_server::refactor::extract_local(&ws, &id, from, to, args.get("name").and_then(Value::as_str))?;
    let rel = relative(&root, &id);
    let mut out = json!({"name": name, "type": l.type_name, "from": l.from, "file": rel, "line": l.line, "written": !dry_run});
    if dry_run {
        let before = &ws.file(&id).ok_or("gone")?.0.text;
        out["diff"] = json!(unified(&rel, before, &l.text).join("\n"));
        return Ok(out);
    }
    std::fs::write(&file, &l.text).map_err(|err| format!("{}: {err}", file.display()))?;
    Ok(out)
}

/// `code_inline`: see its description.
fn inline(args: &Value) -> Result<Value, String> {
    let dry_run = args.get("dry_run").and_then(Value::as_bool).unwrap_or(false);
    let (ws, root, _, id) = project_file(args)?;
    let num = |k: &str| args.get(k).and_then(Value::as_u64).map(|n| n as usize).ok_or(format!("`{k}`: a number from 1"));
    let i = wc3_server::refactor::inline(&ws, &id, num("line")?, num("column")?)?;
    let files: Vec<String> = i.files.iter().map(|(p, _, _)| relative(&root, &p.to_string_lossy())).collect();
    let mut out = json!({"kind": i.kind, "name": i.name, "count": i.count, "kept": i.kept, "removed": i.removed, "files": files, "written": !dry_run});
    if dry_run {
        let diffs: Vec<String> = i.files.iter().map(|(p, before, after)| unified(&relative(&root, &p.to_string_lossy()), before, after).join("\n")).collect();
        out["diff"] = json!(diffs.join("\n"));
        return Ok(out);
    }
    for (p, _, after) in &i.files {
        std::fs::write(p, after).map_err(|err| format!("{}: {err}", p.display()))?;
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
        Ok(wc3_build::jass::Built { script, notes, .. }) => match args.get("to").and_then(Value::as_str) {
            Some(out) => {
                std::fs::write(out, &script).map_err(|e| format!("{out}: {e}"))?;
                Ok(json!({"built": true, "files": paths.len(), "lines": parser_rs::lines::lines(&script).count(), "bytes": script.len(), "notes": notes, "to": out}))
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
            _ if path.file_name().is_some_and(|n| n == wc3_server::jvm::FILE) => "jvm.j",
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
