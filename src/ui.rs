//! Edit UI's tools: the game started from VS Code with wc3-run's layers
//! view and the WC3 extension's tab of its frames, its frames read and
//! changed in the running game, the code of the changes. Asked of the
//! extension through its bridge (`image::bridge`: `ui.start`,
//! `ui.frames`, `ui.set`, `ui.undo`, `ui.shot`, `ui.click`, `ui.select`,
//! `ui.code`, the extension's
//! bridge.js and ui-editor.js), which asks the game (wc3-run's
//! `WC3RUN_INSPECT`).

use serde_json::{Value, json};

/// A frame, as the tools name one.
const FRAME: &str = "A frame: its name (`ConsoleUI`, `Name:context` for one of another context), an origin frame (`ORIGIN_FRAME_INFO_BAR 0`), a script's way to it (`BlzFrameGetChild(BlzGetOriginFrame(ORIGIN_FRAME_INFO_BAR, 0), 7)`, ui_frames' `handle`), or its id (`0x13d200b8`: another each run)";

pub fn tools() -> Value {
    json!([
        {
            "name": "ui_start",
            "description": "Edit UI: the project's map built and the game started (Test Map: run only when the user asks for it) with wc3-run's layers view and the WC3 extension's tab \"Edit UI\" in VS Code (open, with the extension): the game's frames in a tree, changed in the game as they're edited. Answers once the map's own interface is there (past the loading screen, its frames made). Then ui_frames, ui_shot, ui_click, ui_set, ui_code.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The project's folder (its wc3.bni)"},
            }, "required": ["path"]},
        },
        {
            "name": "ui_frames",
            "description": "The running game's UI frames (Edit UI, ui_start): all of them (or those whose name, class, text, art or origin has `find`; `under` a frame: it and what's in it; `shown`: only those seen) with their id, name, class, parent, origin frame, number under the parent (`child`, BlzFrameGetChild's), whether they're shown, rectangle (left, bottom, right, top in the screen's 0.8 × 0.6) and text; or one `frame` in full: how a script finds it (`handle`), its points (SetPoint, SetAbsPoint), size, textures, model, text, children. A simple frame's regions (CSimpleTexture, CSimpleFontString) are its children. `state` says what the game shows: menu, loading, game.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
                "find": {"type": "string", "description": "Only frames whose name, class, text, origin frame or texture/model file has this (case ignored)"},
                "under": {"type": "string", "description": "Only this frame and those in it, however deep (named as `frame`)"},
                "shown": {"type": "boolean", "description": "Only those seen: shown, and all they're in too"},
                "offset": {"type": "integer", "minimum": 0, "description": "Frames to skip (`next` of the answer before)"},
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
            "name": "ui_undo",
            "description": "The changes made in Edit UI (ui_set's, the tab's, a drag in the layers view) undone in the running game: a `frame`'s, or all of them. Each frame is as it was before its first change, and goes from ui_code's code.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
            }},
        },
        {
            "name": "ui_shot",
            "description": "The running game's picture (Edit UI, ui_start), as it is now: to see what the frames look like, or what a click did. `to`: written there too, whole (else only shown, made smaller).",
            "inputSchema": {"type": "object", "properties": {
                "to": {"type": "string", "description": "A picture file to write (.png, .jpg, .webp ...)"},
                "size": {"type": "integer", "minimum": 64, "maximum": 2048, "description": "The shown picture's longer side at most (default 1024)"},
            }},
        },
        {
            "name": "ui_click",
            "description": "The mouse or a key in the running game (Edit UI, ui_start), as the player's: a click on a `frame` (its middle; one not shown refused) or `at` a place, or a `key`: a dialog's button, a menu's, the map's own. The interface is as the player has it then: see it with ui_shot, ui_frames.",
            "inputSchema": {"type": "object", "properties": {
                "frame": {"type": "string", "description": FRAME},
                "at": {"type": "array", "items": {"type": "number"}, "minItems": 2, "maxItems": 2, "description": "[x, y] in the screen's 0.8 × 0.6, from its bottom left"},
                "do": {"type": "string", "enum": ["click", "rclick", "dclick", "move"], "description": "Default click"},
                "key": {"type": "string", "description": "A key's virtual number (0x1B Esc, 0x0D Enter, 0x79 F10, 0x41 A)"},
            }},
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

/// The game's picture: written by the game as a BMP in a place of ours,
/// shown (and written where asked).
fn shot(args: &Value) -> Result<Value, String> {
    let bmp = std::env::temp_dir().join(format!("wc3-ui-shot-{}.bmp", std::process::id()));
    let said = ask("ui.shot", &json!({"to": bmp}));
    let bytes = std::fs::read(&bmp);
    let _ = std::fs::remove_file(&bmp);
    let said = said?;
    let img = picture(&bytes.map_err(|e| format!("the game's picture: {e}"))?).ok_or("the game's picture isn't one")?;
    let mut text = json!({"width": img.width(), "height": img.height(), "state": said["state"], "status": said["status"]});
    if let Some(to) = args.get("to").and_then(Value::as_str) {
        crate::image::write(&img, to, 90)?;
        text["to"] = json!(to);
    }
    let side = args.get("size").and_then(Value::as_u64).unwrap_or(1024).clamp(64, 2048) as u32;
    Ok(json!({"mcp_content": [{"type": "text", "text": text.to_string()}, crate::image::shown_within(&img, side)]}))
}

/// wc3-run's BMP (`write_bmp`: 32 bits, BGRA, its first row the top one
/// when its height is negative).
pub(crate) fn picture(b: &[u8]) -> Option<blp::image::RgbaImage> {
    let word = |at: usize| Some(i32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?));
    let (from, w, h) = (word(10)? as usize, word(18)?, word(22)?);
    let (width, height) = (u32::try_from(w).ok().filter(|w| *w > 0)?, h.unsigned_abs());
    let row = width as usize * 4;
    let px = b.get(from..from.checked_add(row.checked_mul(height as usize)?)?)?;
    let mut out = Vec::with_capacity(px.len());
    for y in 0..height as usize {
        let y = if h < 0 { y } else { height as usize - 1 - y };
        out.extend(px[y * row..][..row].chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255]));
    }
    blp::image::RgbaImage::from_raw(width, height, out)
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "ui_start" => {
            let path = match crate::source::arg_str(args, "path") {
                Ok(p) => p,
                Err(e) => return Some(Err(e)),
            };
            std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}")).and_then(|abs| ask("ui.start", &json!({"path": abs})))
        }
        "ui_frames" => ask("ui.frames", args),
        "ui_set" => ask("ui.set", args),
        "ui_undo" => ask("ui.undo", args),
        "ui_shot" => shot(args),
        "ui_click" => ask("ui.click", args),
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
