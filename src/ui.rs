//! Edit UI's tools: the game started from VS Code with wc3-run's layers
//! view and the WC3 extension's tab of its frames, its frames read and
//! changed in the running game, the code of the changes. Asked of the
//! extension through its bridge (`image::bridge`: `ui.start`,
//! `ui.frames`, `ui.set`, `ui.select`, `ui.code`, the extension's
//! bridge.js and ui-editor.js), which asks the game (wc3-run's
//! `WC3RUN_INSPECT`).

use serde_json::{Value, json};

/// A frame, as the tools name one.
const FRAME: &str = "A frame: its name (`ConsoleUI`, `Name:context` for one of another context) or its id (`0x13d200b8`, as ui_frames gives it)";

pub fn tools() -> Value {
    json!([
        {
            "name": "ui_start",
            "description": "Edit UI: the project's map built and the game started (Test Map: run only when the user asks for it) with wc3-run's layers view and the WC3 extension's tab \"Edit UI\" in VS Code (open, with the extension): the game's frames in a tree, changed in the game as they're edited. Waits for the game's frames. Then ui_frames, ui_set, ui_code.",
            "inputSchema": {"type": "object", "properties": {
                "project": {"type": "string", "description": "The project's folder (its wc3.bni)"},
            }, "required": ["project"]},
        },
        {
            "name": "ui_frames",
            "description": "The running game's UI frames (Edit UI, ui_start): all of them (or those whose name, class, text or art has `find`; `shown` only the shown ones) with their id, name, class, parent, visibility, rectangle (left, bottom, right, top in the screen's 0.8 × 0.6) and text; or one `frame` in full: its points (SetPoint, SetAbsPoint), size, textures, model, text, children. A simple frame's regions (CSimpleTexture, CSimpleFontString) are its children.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
                "find": {"type": "string", "description": "Only frames whose name, class, text or texture/model file has this (case ignored)"},
                "shown": {"type": "boolean", "description": "Only the shown ones"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 2000, "description": "At most this many (default 300)"},
            }},
        },
        {
            "name": "ui_set",
            "description": "A frame changed in the running game (Edit UI), by the game's own functions, as the tab does it: its points (all of them, cleared and set again: each {point, to (a frame, none: on the screen, absolute), toPoint, x, y}; points TOPLEFT TOP TOPRIGHT LEFT CENTER RIGHT BOTTOMLEFT BOTTOM BOTTOMRIGHT), its size [width, height] (0: by its points), shown or hidden, its text (a TEXT frame's or a simple frame's String; the game's |cAARRGGBB colours), its textures (a BACKDROP's BackdropBackground and BackdropEdgeFile, a simple frame's Texture's File: a file of the game's or the map's, `.blp` added to a name without an extension; empty: none; a missing file refused), a SPRITE's model (BackgroundArt: its .mdl or .mdx, the game reads the .mdx; a missing one refused). Gives back the frame as the game has it then (laid out again). The change goes into ui_code's code.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
                "points": {"type": "array", "items": {"type": "object", "properties": {
                    "point": {"type": "string"}, "to": {"type": "string", "description": "The other frame (a name or an id); none: absolute"},
                    "toPoint": {"type": "string", "description": "Its point (default: the same as `point`)"},
                    "x": {"type": "number"}, "y": {"type": "number"},
                }, "required": ["point"]}},
                "size": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2},
                "visible": {"type": "boolean"},
                "text": {"type": "string"},
                "model": {"type": "string", "description": "A SPRITE's model (BackgroundArt), a file of the game's or the map's"},
                "textures": {"type": "array", "items": {"type": "object", "properties": {
                    "field": {"type": "string", "enum": ["BackdropBackground", "BackdropEdgeFile", "File"]},
                    "file": {"type": "string"},
                }, "required": ["field", "file"]}},
            }, "required": ["frame"]},
        },
        {
            "name": "ui_select",
            "description": "A frame selected in the Edit UI tab and lit in the layers view (with its children's draws), for the user to see; `frame` none: nothing.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
            }},
        },
        {
            "name": "ui_code",
            "description": "The code of the changes made in Edit UI (the tab's or ui_set's), as the tab shows it: JASS (a function of BlzGetFrameByName, BlzFrameClearAllPoints, BlzFrameSetPoint, BlzFrameSetAbsPoint, BlzFrameSetSize, BlzFrameSetVisible, BlzFrameSetText, BlzFrameSetTexture, BlzFrameSetModel; a frame with no name said in a comment) and FDF (each changed frame as it is now: Width, Height, SetPoint, its art and text).",
            "inputSchema": {"type": "object", "properties": {}},
        },
    ])
}

fn ask(op: &str, args: &Value) -> Result<Value, String> {
    let mut request = args.clone();
    if !request.is_object() {
        request = json!({});
    }
    request["op"] = json!(op);
    crate::image::bridge(&request)
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "ui_start" => {
            let project = match crate::source::arg_str(args, "project") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            std::fs::canonicalize(project).map_err(|e| format!("{project}: {e}")).and_then(|abs| ask("ui.start", &json!({"project": abs})))
        }
        "ui_frames" => ask("ui.frames", args),
        "ui_set" => ask("ui.set", args),
        "ui_select" => ask("ui.select", args),
        "ui_code" => ask("ui.code", args).map(|r| {
            let changed: Vec<&str> = r["changed"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            if changed.is_empty() {
                return json!("No changes made in Edit UI yet.");
            }
            json!(format!("Changed: {}\n\nJASS:\n{}\nFDF:\n{}", changed.join(", "), r["jass"].as_str().unwrap_or(""), r["fdf"].as_str().unwrap_or("")))
        }),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "ui.test.rs"]
mod tests;
