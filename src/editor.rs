//! The World Editor by commands (`editor_do`): what its mouse and keys do,
//! said in JSON with the game's coordinates, done by the editor's own code
//! (`wc3_editor::commands`). In the editor open on the project in VS Code
//! when there is one (through the extension's bridge: the user sees each
//! change, Undo takes it back, Save writes it); else on a session of this
//! server's own, the project held as the editor holds it, saved after.

use serde_json::{Value, json};

pub fn tools() -> Value {
    json!([{
        "name": "editor_do",
        "description": "The World Editor by commands, to make maps: what its mouse and keys do, in the game's coordinates, by the editor's own rules (the grid, room for what's placed, doodads on what's walked on, one undo each). Run in the editor open on the project in VS Code (the user sees each change; undo, save as theirs), else on the map's files (saved after). `commands`: one or a list, run in order, each answered {ok} or {error} (one failing doesn't stop the rest). A thing is named by a ref: d12 (war3map.doo's doodad or destructable numbered 12), u5 (a unit or item): refs stay as others are deleted. Commands ({\"do\": ...}): info (size, bounds x0 y0 x1 y1, tileset, counts, groups); things (x0 y0 x1 y1 a box, kind, id, group, limit: ref, kind, id, name, x, y, z, facing degrees, scale, player); place (kind doodad|destructable|unit|item, id, x, y, facing, scale, player, random_rotation, random_scale symmetric|z|xy, meet: its ref; size 2 to 8 and shape, as brush's: World Editor's brush of doodads and destructables, rows of them each its own size apart, what has no room left out: a list of refs); set (things, field x|y|z|facing|scale|scale_x|scale_y|scale_z|variation|player|life|hp|mana|level ..., value; scale_x and scale_y are the map's axes whatever it faces, as the game has it: uneven, it's skewed unless it's turned by quarters); move (things, dx, dy, dz, turn degrees, scale, around: true their common centre, false each in place); delete (things); stamp (things, else what's copied; x, y their middle there; turn degrees; meet: copies, their refs: a building of many pieces put again, turned; area [x0,y0,x1,y1]: a block of the ground too, whole cells of 128, turned by quarters, its middle at x y, with parts of it, a list of height, cliffs, texture, water, pathing, all without it; the things standing in it only those named in things); brush (tool raise|lower|plateau|smooth|noise|ripple|texture|cliff_up|cliff_down|ramp|shallow_water|deep_water|water|dry|blight|boundary_on|boundary_off, x y or points [[x,y],...] a stroke led through them, size cells, strength, texture a tile id, cliff, variation, shape circle|square|diamond|mask, mask a drawn shape's rows, the north first, split by /, # a cell on; saved: a brush saved, its settings with those given over them); brushes (op list|save|delete; name, settings {tool, size ...} as brush's or place's (tool place, kind, id, player); brush its name or place: brushes.bni, the editor's strip buttons and number keys); group (op new|add|remove|rename|delete, group its name, name, things: groups.bni, the editor's Groups); symmetry (op new|set|delete|up|down|list; area its name or place; name, kind vertical|horizontal|quad, on, x0 y0 x1 y1 on the grid: symmetry.bni, what's done in an area on is done again in its mirrors: brushes, placing, stamps, deleting with twins, facings; a copy never mirrored again, a point in several by the last on); tile_pathing (tile a ground tile's id of the terrain, forbids a list of walking, flying, building, [] none: what it forbids wherever it lies, now and painted later, in place of the game's table; tiles.bni); picture (scale pixels a cell, things false: the ground alone: the map from above, north up, cliffs dark, trees dark green, other things dots: shown); history (the steps undo and redo go through, the next first, by name; a command is one step); undo, redo (steps, 1: what each took back); save. meet: blocked (default, only where there's room), close (doodads on doodads), ignored (anything anywhere).",
        "inputSchema": {"type": "object", "properties": {
            "project": {"type": "string", "description": "The project's folder (its wc3.bni), or its wc3.bni"},
            "commands": {"description": "A command ({\"do\": \"place\", ...}) or a list of them"},
        }, "required": ["project", "commands"]},
    }])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    (name == "editor_do").then(|| run(args, false))
}

/// `files`: a picture's file stays, its path said (`wc3 tool`: nothing is
/// shown there); else it's shown and its file goes, the path with it.
pub fn run(args: &Value, files: bool) -> Result<Value, String> {
    let given = crate::source::arg_str(args, "project")?;
    let path = std::path::Path::new(given);
    let root = if path.file_name().is_some_and(|n| n.eq_ignore_ascii_case("wc3.bni")) { path.parent().unwrap_or(path) } else { path };
    let root = std::fs::canonicalize(root).map_err(|e| format!("{given}: {e}"))?;
    if !root.join("wc3.bni").exists() {
        return Err(format!("{}: no wc3.bni there", root.display()));
    }
    let commands = args.get("commands").cloned().ok_or("`commands` is missing")?;
    // The editor open in VS Code, if it is.
    let asked = crate::image::bridge(&json!({"op": "editor.do", "project": root, "commands": commands}));
    let (mut answers, where_) = match asked {
        Ok(r) if r["open"] == true => {
            let text = r["answers"].as_str().unwrap_or("[]");
            (serde_json::from_str::<Value>(text).map_err(|e| format!("the editor's answer: {e}"))?, "in the World Editor open in VS Code (the user sees it; not saved till Save)".to_string())
        }
        other => {
            let bridge_said = other.err();
            let _lock = wc3_editor::lock::Lock::take(&root).map_err(|e| match &bridge_said {
                Some(b) => format!("{e} ({b})"),
                None => e,
            })?;
            let mut s = wc3_editor::session::Session::open(&root)?;
            let (answers, _) = wc3_editor::commands::run(&mut s, &commands);
            let mut said = "on the map's files (no World Editor open)".to_string();
            if s.state(String::new()).dirty {
                let (saved, _) = wc3_editor::commands::run(&mut s, &json!({"do": "save"}));
                said += &format!(": saved ({})", saved[0]["ok"].as_str().or(saved[0]["error"].as_str()).unwrap_or(""));
            }
            (answers, said)
        }
    };
    let mut content = Vec::new();
    for a in answers.as_array_mut().into_iter().flatten().filter(|_| !files) {
        if let Some(path) = a["ok"]["path"].as_str().filter(|p| p.ends_with(".png")).map(str::to_string) {
            if let Ok(png) = std::fs::read(&path) {
                content.push(json!({"type": "text", "text": a["ok"]["about"].as_str().unwrap_or("")}));
                content.push(json!({"type": "image", "data": wc3_editor::png::base64(&png), "mimeType": "image/png"}));
                let _ = std::fs::remove_file(&path);
                if let Some(ok) = a["ok"].as_object_mut() {
                    ok.remove("path");
                }
            }
        }
    }
    content.insert(0, json!({"type": "text", "text": format!("Done {where_}.\n{answers}")}));
    Ok(json!({"mcp_content": content}))
}

#[cfg(test)]
#[path = "editor.test.rs"]
mod tests;
