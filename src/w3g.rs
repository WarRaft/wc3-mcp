//! The replay tools, on `w3g-rs`: a `.w3g` (the game's `Replay\` folder)
//! as its text form, and back. Read from and written to files on disk.

use serde_json::{Value, json};

use crate::source::{arg_str, text_errors};

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([
        {
            "name": "w3g_text",
            "description": "A replay (.w3g) as text: [w3g] the header and the game (name, version, length, seed ...), [settings] its settings and map, a [player] per player (the host first), a [slot] per slot, then [game] a line a record: turn=<ms>, in it player=<id> and that player's actions a line each (select=, order_target= ...: the kind's name, then its fields; raw= the bytes of a kind not known), then checksum=, chat=<player>,<flags>,<mode>,\"text\", leave=. Edit it and give it to w3g_write. Changing an action makes the game differ from the recorded checksums from there on.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The replay on disk"},
            }, "required": ["path"]},
        },
        {
            "name": "w3g_write",
            "description": "Writes a replay (.w3g) on disk, a new file or over one, from its text form (as w3g_text gives it), after checking it: every error, with its line, and nothing written. The header's CRC and the blocks' checksums are computed as the game's are.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The replay to write on disk"},
                "text": {"type": "string", "description": "The whole text form"},
            }, "required": ["path", "text"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "w3g_text" => open(args).map(|r| Value::String(w3g_rs::text::to_text(&r))),
        "w3g_write" => write(args),
        _ => return None,
    })
}

fn open(args: &Value) -> Result<w3g_rs::Replay, String> {
    let path = arg_str(args, "path")?;
    w3g_rs::parse(&crate::source::read_bytes(path, None)?).map_err(|e| format!("{path}: {e}"))
}

fn write(args: &Value) -> Result<Value, String> {
    let path = arg_str(args, "path")?;
    let parsed = w3g_rs::text::from_text(arg_str(args, "text")?);
    let Some(replay) = parsed.replay else {
        return Err(text_errors(parsed.errors.iter().map(|e| (e.line, e.message.as_str()))));
    };
    // A new file too: an edited replay beside the one it's from.
    let bytes = replay.to_bytes().map_err(|e| format!("nothing written: {e}"))?;
    std::fs::write(path, bytes).map_err(|e| format!("{path}: {e}"))?;
    let turns = replay.records.iter().filter(|r| matches!(r, w3g_rs::Record::Turn { .. })).count();
    Ok(json!({"written": path, "players": replay.players.len(), "turns": turns}))
}

#[cfg(test)]
#[path = "w3g.test.rs"]
mod tests;
