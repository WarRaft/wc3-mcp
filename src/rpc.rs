//! The MCP protocol: JSON-RPC 2.0 messages, one per line.
//!
//! - `initialize` answers with the protocol version the client asked for,
//!   the server's name and that it has tools;
//! - `tools/list` lists them ([`crate::slk::tools`], [`crate::mpq::tools`],
//!   [`crate::obj::tools`], [`crate::wts::tools`], [`crate::w3c::tools`],
//!   [`crate::w3e::tools`], [`crate::w3i::tools`],
//!   [`crate::w3r::tools`], [`crate::w3s::tools`], [`crate::wpm::tools`], [`crate::imp::tools`],
//!   [`crate::mmp::tools`], [`crate::w3g::tools`], [`crate::wct::tools`], [`crate::shd::tools`],
//!   [`crate::doo::tools`], [`crate::wtg::tools`], [`crate::trg::tools`], [`crate::w3o::tools`],
//!   [`crate::txt2::tools`]);
//!   — each by its first sentence (`short`): 150 tools' whole texts are
//!   too much to choose from; `tool_help` gives a tool's whole text, or
//!   finds the tools for a task, or lists a group;
//! - `tools/call` runs one: its answer is text (JSON for data), and a
//!   failure is a result with `isError`, so the model reads why; a
//!   parameter the tool hasn't is refused with the ones it has (`unknown`);
//! - `ping` answers `{}`; notifications (no `id`) get no answer.

use serde_json::{Value, json};

/// The version answered when a client doesn't say which it speaks.
const PROTOCOL_VERSION: &str = "2025-06-18";

/// The answer to one line, if it needs one.
pub fn handle(line: &str) -> Option<String> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(error(Value::Null, -32700, &format!("not JSON: {e}")).to_string()),
    };
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let answer = match method {
        "initialize" => result(id, initialize(&params)),
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({"tools": listed()})),
        "tools/call" => result(id, call(&params)),
        _ => error(id, -32601, &format!("unknown method {method}")),
    };
    Some(answer.to_string())
}

fn initialize(params: &Value) -> Value {
    let version = params
        .get("protocolVersion")
        .and_then(Value::as_str)
        .unwrap_or(PROTOCOL_VERSION);
    json!({
        "protocolVersion": version,
        "capabilities": {"tools": {}},
        "serverInfo": {"name": "wc3-mcp", "version": crate::version()},
        "instructions": "A map to work on, first to last: project_new (path, map, game), map_to_folder (its files into root/), project_info, code_check, project_build. tools/list gives each tool's first sentence; tool_help gives the whole texts (names), the tools for a task (task) or a group (group: code, mpq, obj ...). Warcraft III files. Projects (wc3.bni: a map's game folders, roots, code): \
            the tools that need the game's files (names, UI\\TriggerData.txt, metadata) take `game` and `roots`, \
            and without them the settings of the project of the file they work on (the nearest wc3.bni above it, \
            or `project`); project_info shows a project's settings and where the editor's files come from, \
            project_write changes them, project_build builds its map, test_map runs it in the game (only when the user asks) (a [build]: the roots' files and war3map.j made anew). Edit UI (the user asks to edit the game's UI, its frames): ui_start starts the game with wc3-run's layers view and VS Code's tab Edit UI (only when the user asks), ui_frames reads the running game's frames (points, size, text, art), ui_shot shows the game's picture, ui_click presses a frame or a key in it, ui_set changes one in the game, ui_undo undoes it, ui_select shows one to the user, ui_code gives the JASS and FDF of the changes. A modified editor's additions (natives in the GUI) go in a folder root as \
            UI\\TriggerData.patch.txt (and TriggerStrings.patch.txt ...), which change the game's file by meaning. \
            A project's code (JASS, vJASS, Zinc, Lua, AngelScript): code_check gives its problems as the editor \
            shows them, code_format formats a file as the editor does, code_fix fixes one as its Fix button does, code_check's by_rule and by_file sum it up, code_fix's only and exclude choose the fixes and its dry_run shows a diff, jass_split splits a script into files, code_merge takes what a build makes again out of a deprotected map's main and config (World Editor's functions put back), jass_rename renames a symbol (or many at once: renames) everywhere it means it (ask it rather than editing names by \
            hand), jass_natives looks up the game's natives and functions, jass_build builds JASS files into one script, jass_tree takes a script apart by functions (calls, globals, an anonymized tree; two scripts compared), jass_state runs a map script's config and main on our VM with no game and gives (or compares) the virtual map it leaves. \
            SLK tables (.slk: Units\\UnitBalance.slk, \
            the *MetaData.slk ...): slk_info for the columns, slk_read to query rows, \
            slk_get / slk_set for one cell, slk_lint for problems; a table can be read \
            from inside an MPQ archive or a map (archive=...). MPQ archives and maps \
            (.mpq, .w3x, .w3m): mpq_info, mpq_list (masks like Units\\*.slk), mpq_read \
            (text, or hex for binary), mpq_extract to a folder, mpq_verify; and to change \
            them mpq_create, mpq_add, mpq_remove, mpq_rename. A Reforged install's CASC storage (the folder with .build.info): casc_list names its files (War3.w3mod:..., the HD ones War3.w3mod:_HD.w3mod:...), casc_read gives one. An archive without a \
            (listfile) needs names from listfiles=[...] to find its files. Object data \
            (war3map.w3a abilities, .w3b, .w3d, .w3h, .w3q, .w3t items, .w3u units): \
            obj_list, obj_get, obj_text, obj_check, and to change them obj_set, obj_new, \
            obj_delete; the game's files (`game`, or the project's) give field names, types and checks; \
            obj_values gives one object's every field as the game sees it (the game's tables and profiles \
            with the map's object data over them), obj_find finds objects (the game's and the map's) by name \
            or a field's value (HP > 1000); \
            the game's files through a project's layers: game_read one, game_find whether paths are there and \
            where from (or names by a mask), game_path the path a file on disk has in the map's data, game_missing the paths a map names that nothing has; \
            textures: blp_image shows a BLP, DDS, TGA as a picture, blp_write makes a BLP of a PNG ...; \
            TRIGSTR_<n> values show as their text from the map's war3map.wts. String tables \
            (war3map.wts): wts_list, wts_get, wts_resolve, wts_lint, and wts_set to change one. \
            Cameras (war3map.w3c): w3c_list, and w3c_set, w3c_new, w3c_delete; the layout \
            (1.31 added a local rotation) comes from the map's war3map.w3i, else 1.27a's. \
            Terrain (war3map.w3e): w3e_info for tilesets and size, w3e_image for a picture from above (PNG), w3e_brush to lay the editor's terrain brushes, w3e_tiles to set its ground tiles (the tile setter), map_resize to make a project's map bigger or smaller, map_derive to make war3map.wpm, war3mapMap.blp, war3map.mmp and war3map.shd again after the terrain or what's placed changed, w3e_points for a region \
            of the grid (column, row from the bottom left), w3e_set to change one. \
            Map info (war3map.w3i: name, description, players, forces, tech tree, random tables): \
            w3i_text gives it as text, w3i_write writes that text back after checking it. \
            Regions (war3map.w3r): w3r_list, and w3r_set, w3r_new, w3r_delete; a region by name or index. \
            AI editor's files (.wai, war3map.wai): wai_text as text, wai_write back. Sounds (war3map.w3s): w3s_list, and w3s_set, w3s_new, w3s_delete; a sound by its variable or index. \
            Pathing (war3map.wpm): wpm_info, wpm_image for a picture (PNG), wpm_cells for a region, wpm_set to change one. \
            Imported files (war3map.imp): imp_list, imp_text, imp_write. Minimap icons (war3map.mmp): \
            mmp_list, mmp_text, mmp_write. Replays (.w3g): w3g_text as text (the game, players, \
            each turn's actions, chat), w3g_write back. Custom script (war3map.wct): wct_text, wct_write. \
            Shadow map (war3map.shd): shd_image. Doodads and units placed (war3map.doo, \
            war3mapUnits.doo): doo_list with filters, doo_get for the text of some, doo_set, doo_new, \
            doo_delete. GUI triggers (war3map.wtg; UI\\TriggerData.txt from the game's files): wtg_list, \
            wtg_get for a trigger's text, wtg_set, wtg_new, wtg_delete, wtg_text and wtg_write for the \
            whole file. Trigger files of their own (.trg: one trigger each, a folder per category, \
            the globals in _variables.trg; the source a build makes the map's script of): trg_extract takes \
            a map's triggers out into a folder, trg_list shows a project's triggers and variables, trg_read \
            a trigger as World Editor's phrases with each line's place and call (read before changing one), \
            trg_check the problems, trg_jass what it's built into; trg_functions and trg_types look up \
            World Editor's functions (phrase, parameters' types, defaults, a ready line), types and presets \
            to write lines; trg_write writes a file after checking it, trg_rename renames a trigger and its \
            references, trg_variable changes or deletes a variable safely (its uses renamed, what breaks \
            listed first). Object collections (.w3o): w3o_info, w3o_split into each kind's file, w3o_join. \
            Projects and maps: project_new (a wc3.bni saying what each section is for; empty, or of a map), map_new (a new map's files of a tileset), \
            map_info (the HM3W header the lobby shows; named and nameless files), map_names (a protected map's names found again, its listfile written), \
            map_to_folder (a map's files into a folder, the project's root), map_text (object data, info, regions, cameras, sounds, imports, AI, doodads, units, terrain and pathing kept as text, war3map.w3u.bni, for version control, and back), map_check_we (our tools against the original World Editor's save of a map). \
            Pictures: mdx_frames (a model's animation recorded as an animated WebP with transparency, drawn by the WC3 extension's viewer in VS Code), image_edit (crop, trim, square, rotate, flip, resize, powers of two; written as BLP, PNG, TGA or JPEG), \
            image_rmbg removes a background with a network on this machine (rmbg_models lists them, rmbg_download gets one and ONNX Runtime), \
            a sticker's outline too; icon_sets and icon_preview for a project's icons (a picture in its icons folder and a .bni beside it make BTN, DISBTN ...). \
            The screen's transitions of wc3-run's natives (ScreenFreeze, ScreenTransitionStart): screen_transitions finds one and gives its parameters, screen_transition_code the script of it. \
            Models (.mdx, .mdl): mdx_info for what's in one (geosets, materials, textures, sequences), mdx_text for it as MDL text, from disk, a map or the game's files. \
            txt2, XGM's markup (.txt2 articles): txt2_syntax before writing it, txt2_check, txt2_outline for \
            the parts of a big article with their lines, txt2_get for one part's text, txt2_html for the page. \
            WarRaft (warraft.org): asset_add puts a model or a texture of its asset store in a project's map (assets.bni); warraft_upload uploads a model or a texture on disk to its asset store as the user \
            (signed in once in their browser); the post is then made with the site's own MCP (create_post, <files> the ids), then warraft_previews with the post draws its models' previews (VS Code with the WC3 extension draws them); warraft_post posts Markdown files on disk, each a post.",
    })
}

fn call(params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params.get("arguments").cloned().unwrap_or(json!({}));
    let answer = if name == "tool_help" {
        Some(tool_help(&args))
    } else {
        unknown(name, &args).map(Err)
    };
    let answer = answer.unwrap_or_else(|| answer_of(name, &args));
    match answer {
        // A tool that answers with more than text (a picture): its content
        // as it is.
        Ok(v) if v.get("mcp_content").is_some_and(Value::is_array) => {
            json!({"content": v["mcp_content"], "isError": false})
        }
        Ok(v) => {
            let text = match v {
                Value::String(s) => s,
                // Compact: big reads cost the model fewer tokens.
                other => other.to_string(),
            };
            json!({"content": [{"type": "text", "text": text}], "isError": false})
        }
        Err(e) => json!({"content": [{"type": "text", "text": e}], "isError": true}),
    }
}

/// The tool `name` run on `args`, by its own code: what `wc3 tool <name>`
/// gives VS Code's commands, so they do as an agent does. A picture's data
/// is left out (the answer names its file).
pub fn tool(name: &str, args: &Value) -> Result<Value, String> {
    if !all_tools().iter().any(|t| t["name"] == name) {
        return Err(format!("no tool {name}"));
    }
    if let Some(e) = unknown(name, args) {
        return Err(e);
    }
    let v = if name == "editor_do" { crate::editor::run(args, true)? } else { answer_of(name, args)? };
    let Some(content) = v.get("mcp_content").and_then(Value::as_array) else { return Ok(v) };
    let text = content.iter().find_map(|c| c["text"].as_str()).unwrap_or("");
    Ok(serde_json::from_str(text).unwrap_or_else(|_| json!(text)))
}

fn answer_of(name: &str, args: &Value) -> Result<Value, String> {
    // What a pathing kept as its text is read with.
    let _ = wc3_server::text_form::PATHING.set(wc3_editor::pathing::of_game);
    let args = args.clone();
    crate::mpq::call(name, &args)
        .or_else(|| crate::casc::call(name, &args))
        .or_else(|| crate::obj::call(name, &args))
        .or_else(|| crate::objects::call(name, &args))
        .or_else(|| crate::files::call(name, &args))
        .or_else(|| crate::blp::call(name, &args))
        .or_else(|| crate::image::call(name, &args))
        .or_else(|| crate::transitions::call(name, &args))
        .or_else(|| crate::maps::call(name, &args))
        .or_else(|| crate::fdf::call(name, &args))
        .or_else(|| crate::wai::call(name, &args))
        .or_else(|| crate::wts::call(name, &args))
        .or_else(|| crate::w3c::call(name, &args))
        .or_else(|| crate::w3e::call(name, &args))
        .or_else(|| crate::w3i::call(name, &args))
        .or_else(|| crate::w3r::call(name, &args))
        .or_else(|| crate::w3s::call(name, &args))
        .or_else(|| crate::wpm::call(name, &args))
        .or_else(|| crate::imp::call(name, &args))
        .or_else(|| crate::mmp::call(name, &args))
        .or_else(|| crate::w3g::call(name, &args))
        .or_else(|| crate::wct::call(name, &args))
        .or_else(|| crate::shd::call(name, &args))
        .or_else(|| crate::play::call(name, &args))
        .or_else(|| crate::warraft::call(name, &args))
        .or_else(|| crate::doo::call(name, &args))
        .or_else(|| crate::wtg::call(name, &args))
        .or_else(|| crate::trg::call(name, &args))
        .or_else(|| crate::w3o::call(name, &args))
        .or_else(|| crate::txt2::call(name, &args))
        .or_else(|| crate::mdx::call(name, &args))
        .or_else(|| crate::project::call(name, &args))
        .or_else(|| crate::ui::call(name, &args))
        .or_else(|| crate::editor::call(name, &args))
        .or_else(|| crate::code::call(name, &args))
        .or_else(|| crate::nav::call(name, &args))
        .or_else(|| crate::script::call(name, &args))
        .unwrap_or_else(|| crate::slk::call(name, &args))
}

/// Tasks that take several tools: the words they're asked by, and the
/// steps (`tool_help`'s `task` gives the one meant).
const FLOWS: [(&str, &[&str]); 5] = [
    (
        "make project from existing map take apart script files folder check build convert",
        &[
            "project_new {path: the folder the map is in, map: its name there, game: the game's folder}: wc3.bni; the map renamed map.w3x, its copy in .backup/",
            "map_names {path: map.w3x, write: true}: only when map_info says files have no name (a protected map)",
            "map_to_folder {path: map.w3x}: its files into root/, for version control",
            "map_text {path: root, to: text}: its object data, info, regions ... as text there, for diffs and merges",
            "project_info {path}: the game's folders, roots, builds and `problems`",
            "code_check {path}: the code's problems; trg_extract and jass_split take triggers and a big war3map.j apart into files",
            "project_build {path, compare: the copy in .backup/}: the map in build/, what differs from the old script; read its `errors` and `notes`",
            "mpq_verify {path: build/map.w3x}; test_map only when the user asks",
        ],
    ),
    (
        "take code out of triggers custom text script wct keep map w3x archive as it is world editor files",
        &[
            "project_new {path: the folder the map is in, map: its name there, keep: true, game}: wc3.bni; the map stays the .w3x it is, the code in src/ (a project already: nothing to do)",
            "wtg_list {archive: the map}: its triggers, which have custom text",
            "wct_extract {archive: the map, into: src}: the code of its custom text triggers and its custom script in files, the triggers off the map, its copy in .backup/",
            "trg_extract {archive: the map, dir}: GUI triggers, when they're to be files too; then wtg_delete {archive, trigger}",
            "code_check {path}: the code's problems",
            "project_build {path, compare: the copy in .backup/}: the map in build/ with the code in it",
        ],
    ),
    (
        "play run game scenario click key screenshot picture see check spell effect works background",
        &[
            "jass_state {path, seconds, chat, spells}: what the script does, with no game: seconds",
            "game_play {path, steps: \"3s shot\\n4s click 0.5 0.4 ...\"}: the map built and played out of sight, its pictures and state",
            "test_map: the user plays it (only when they ask); ui_start to edit its frames",
        ],
    ),
    (
        "new empty map create terrain place units start",
        &[
            "project_new {path, game}: an empty project",
            "map_new {project, width, height, tileset}: the map's files in root/",
            "w3e_brush and w3e_tiles for the ground, doo_new for units and doodads, w3i_text and w3i_write for its name and players",
            "map_derive: its pathing, minimap and shadows again",
            "code_check, then project_build",
        ],
    ),
    (
        "pack archive folder files map back unchanged",
        &["mpq_create {path: new.w3x, dir}: the folder as it is, with a map's header, nothing built", "mpq_add {path, dir, masks}: many files over a map's own", "mpq_verify {path}"],
    ),
];

/// Every tool, as each module gives it (whole descriptions), made once.
fn all_tools() -> &'static [Value] {
    static ALL: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| tools().as_array().cloned().unwrap_or_default())
}

/// Names that mean the same kind of thing and that tools spell
/// differently: a miss among them suggests the tool's own.
const KIN: [&[&str]; 3] = [
    &["path", "file", "archive", "map", "folder", "dir", "project", "into", "to", "out"],
    &["names", "name", "ids", "id", "numbers", "number", "index", "keys", "key"],
    &["masks", "mask", "query", "filter", "pattern", "glob"],
];

/// A parameter `name` hasn't (the schema's, unless it takes any:
/// `additionalProperties`): refused, with its parameters and the one meant.
fn unknown(name: &str, args: &Value) -> Option<String> {
    let tool = all_tools().iter().find(|t| t["name"] == name)?;
    let schema = &tool["inputSchema"];
    if schema.get("additionalProperties").is_some_and(|a| a != &Value::Bool(false)) {
        return None;
    }
    let props = schema["properties"].as_object()?;
    let wrong: Vec<&String> = args.as_object()?.keys().filter(|k| !props.contains_key(k.as_str())).collect();
    if wrong.is_empty() {
        return None;
    }
    let has: Vec<&str> = props.keys().map(String::as_str).collect();
    let said: Vec<String> = wrong
        .iter()
        .map(|w| {
            let kin = KIN.iter().find(|k| k.contains(&w.as_str()));
            let meant = kin.and_then(|k| has.iter().find(|h| k.contains(h))).or_else(|| has.iter().find(|h| h.contains(w.as_str()) || w.contains(*h)));
            match meant {
                Some(m) => format!("`{w}` (`{m}`?)"),
                None => format!("`{w}`"),
            }
        })
        .collect();
    Some(format!("{name} has no parameter {}; its parameters: {}", said.join(", "), has.join(", ")))
}

/// The tools as `tools/list` gives them: each by its first sentence
/// (`short`), and `tool_help` for the rest.
fn listed() -> Value {
    let mut out: Vec<Value> = all_tools()
        .iter()
        .map(|t| {
            let mut t = t.clone();
            let full = t["description"].as_str().unwrap_or("").to_string();
            t["description"] = short(&full).into();
            t
        })
        .collect();
    out.push(json!({
        "name": "tool_help",
        "description": "Tools' whole descriptions (tools/list gives each its first sentence): `names` some tools' whole texts; `task` the tools fit for a task, by its words, and for a usual one (a project of a map, a new map, a folder packed) its steps in order; `group` a group's tools (code, jass, map, mpq, obj, trg, w3e ...: a name's first part).",
        "inputSchema": {"type": "object", "properties": {
            "names": {"type": "array", "items": {"type": "string"}, "description": "Tools whose whole description to give."},
            "task": {"type": "string", "description": "What is to be done, in words: the tools whose texts have most of them, best first (10)."},
            "group": {"type": "string", "description": "A name's first part (code, mpq ...): its tools, each by its first sentence."}
        }}
    }));
    Value::Array(out)
}

/// A description's first sentence: up to the first `. ` outside brackets
/// and backticks, cut at a word past 240 characters (`…`). What a tool
/// may do only when the user asks stays said.
fn short(full: &str) -> String {
    let (mut depth, mut tick) = (0i32, false);
    let mut end = full.len();
    let b = full.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        match c {
            b'`' => tick = !tick,
            b'(' | b'[' if !tick => depth += 1,
            b')' | b']' if !tick => depth -= 1,
            b'.' if !tick && depth <= 0 && b.get(i + 1).is_none_or(|n| n.is_ascii_whitespace()) => {
                end = i + 1;
                break;
            }
            _ => {}
        }
    }
    let mut s = full[..end].trim().to_string();
    const MAX: usize = 240;
    if s.chars().count() > MAX {
        let cut: String = s.chars().take(MAX).collect();
        s = format!("{}…", cut.rsplit_once(' ').map_or(cut.as_str(), |(a, _)| a));
    }
    let asks = "only when the user asks";
    if full.contains(asks) && !s.contains(asks) {
        s.push_str(" Run it only when the user asks.");
    }
    s
}

fn tool_help(args: &Value) -> Result<Value, String> {
    let all = all_tools();
    if let Some(names) = args.get("names").and_then(Value::as_array) {
        let mut out = serde_json::Map::new();
        for n in names.iter().filter_map(Value::as_str) {
            let t = all.iter().find(|t| t["name"] == n).ok_or_else(|| format!("no tool {n}"))?;
            out.insert(n.into(), t["description"].clone());
        }
        return Ok(Value::Object(out));
    }
    if let Some(group) = args.get("group").and_then(Value::as_str) {
        let pre = format!("{}_", group.trim_end_matches('_'));
        let tools: Vec<Value> = all
            .iter()
            .filter(|t| t["name"].as_str().is_some_and(|n| n.starts_with(&pre)))
            .map(|t| json!({"name": t["name"], "description": short(t["description"].as_str().unwrap_or(""))}))
            .collect();
        if tools.is_empty() {
            let mut groups: Vec<&str> = all.iter().filter_map(|t| t["name"].as_str()?.split('_').next()).collect();
            groups.dedup();
            return Err(format!("no group {group}; the groups: {}", groups.join(", ")));
        }
        return Ok(Value::Array(tools));
    }
    if let Some(task) = args.get("task").and_then(Value::as_str) {
        // Words, cut to their first five letters: "renaming" finds "rename".
        let stem = |w: &str| w.chars().take(5).collect::<String>();
        let words: Vec<String> = task
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2)
            .map(|w| stem(&w.to_lowercase()))
            .collect();
        type Words = std::collections::HashSet<String>;
        let stems = |text: &str| -> Words { text.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(stem).collect() };
        // Each tool's words: its name's, its first sentence's, the rest's.
        let texts: Vec<(Words, Words, Words)> = all
            .iter()
            .map(|t| {
                let full = t["description"].as_str().unwrap_or("");
                (stems(&t["name"].as_str().unwrap_or("").replace('_', " ")), stems(&short(full)), stems(full))
            })
            .collect();
        // A word few tools have tells more ("the", "map" nearly nothing);
        // in the name most, then what the tool is first of all.
        let weight = |w: &String| (all.len() as f64 / (1 + texts.iter().filter(|(n, _, d)| n.contains(w) || d.contains(w)).count()) as f64).ln().max(0.0);
        let mut scored: Vec<(f64, &Value)> = all
            .iter()
            .zip(&texts)
            .map(|(t, (name, first, rest))| {
                let place = |w: &String| if name.contains(w) { 3.0 } else if first.contains(w) { 2.0 } else if rest.contains(w) { 1.0 } else { 0.0 };
                (words.iter().map(|w| place(w) * weight(w)).sum(), t)
            })
            .filter(|(n, _)| *n > 0.0)
            .collect();
        scored.sort_by(|a, b| b.0.total_cmp(&a.0));
        // The way through several tools, when the task is one of ours.
        let steps = FLOWS
            .iter()
            .map(|(about, steps)| (stems(about).iter().filter(|w| w.len() > 2 && words.contains(w)).count(), steps))
            .filter(|(n, _)| *n >= 2)
            .max_by_key(|(n, _)| *n)
            .map(|(_, s)| *s);
        // The steps' tools first, then the words' best.
        let named = |t: &Value, step: &str| t["name"].as_str().is_some_and(|n| step.starts_with(n) && !step[n.len()..].starts_with(|c: char| c == '_' || c.is_alphanumeric()));
        let mut tools: Vec<&Value> = steps.into_iter().flatten().filter_map(|s| all.iter().find(|t| named(t, s))).collect();
        tools.extend(scored.iter().map(|(_, t)| *t));
        let mut seen = std::collections::HashSet::new();
        tools.retain(|t| seen.insert(t["name"].as_str()));
        let tools: Vec<Value> = tools.iter().take(10).map(|t| json!({"name": t["name"], "description": short(t["description"].as_str().unwrap_or(""))})).collect();
        return Ok(json!({"steps": steps, "tools": tools}));
    }
    Err("tool_help takes `names`, `task` or `group`".into())
}

/// Every tool: the SLK ones, the MPQ ones, the object data ones, the
/// string table ones, the camera ones, the terrain ones.
fn tools() -> Value {
    let mut all = crate::slk::tools().as_array().cloned().unwrap_or_default();
    all.extend(crate::mpq::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::casc::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::obj::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::objects::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::files::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::blp::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::image::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::transitions::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::maps::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::fdf::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::wai::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::wts::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3c::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3e::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3i::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3r::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3s::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::wpm::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::imp::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::mmp::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3g::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::wct::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::shd::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::play::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::warraft::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::doo::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::wtg::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::trg::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::w3o::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::txt2::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::mdx::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::project::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::ui::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::editor::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::code::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::nav::tools().as_array().cloned().unwrap_or_default());
    all.extend(crate::script::tools().as_array().cloned().unwrap_or_default());
    Value::Array(all)
}

fn result(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

#[cfg(test)]
#[path = "rpc.test.rs"]
mod tests;
