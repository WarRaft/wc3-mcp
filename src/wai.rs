//! The AI editor's files (`.wai`, a map's `war3map.wai`), on `wai-rs`:
//! their text form, the same the wc3-rs editor shows (BNI: a `[wai]`
//! section, then `[condition]`, `[build]`, `[harvest]`, `[target]`,
//! `[group]`, `[player]` sections; a condition's test as a trigger's line).
//! Reading one needs how many parameters each function of its conditions
//! takes: the game's `UI\TriggerData.txt` and `UI\AIEditorData.txt`,
//! through the project's layers (or `game` and `roots`).

use serde_json::{Value, json};

/// Every tool, for `tools/list`.
pub fn tools() -> Value {
    json!([
        {
            "name": "wai_text",
            "description": "An AI editor's file (.wai, a map's war3map.wai) as text: BNI, a [wai] section (name, race, options, workers, heroes and their skills, waves, the test's game), then [condition] (a test written as a trigger's line: GetBooleanAnd(condition:OperatorCompareInteger(GetGold(), OperatorGreaterEq, \"500\"), ...)), [build], [harvest], [target], [group] and [player] sections. The game's UI\\TriggerData.txt and UI\\AIEditorData.txt (the project's, or `game`) say how its functions read. Edit it and give it to wai_write.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .wai on disk, or with `archive` its name inside (war3map.wai when left out)"},
                "archive": {"type": "string", "description": "A map (.w3x, .w3m) to read the file from"},
                "game": crate::source::game_schema(),
                "roots": crate::source::roots_schema(),
                "project": crate::source::project_schema(),
            }},
        },
        {
            "name": "wai_script",
            "description": "The AI script (.ai, JASS over common.ai) World Editor's AI Editor exports of a .wai, made as it makes it (byte for byte as World Editor 1.26's exports of Blizzard's two, but the date): its conditions, options, heroes and skills, build and harvest priorities, attack groups, waves and targets. Written to `out` when given (a new file too), else given as text.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .wai on disk, or with `archive` its name inside (war3map.wai when left out)"},
                "archive": {"type": "string", "description": "A map (.w3x, .w3m) to read the file from"},
                "out": {"type": "string", "description": "The .ai to write"},
                "game": crate::source::game_schema(),
                "roots": crate::source::roots_schema(),
                "project": crate::source::project_schema(),
            }},
        },
        {
            "name": "wai_write",
            "description": "Writes a .wai on disk from its text form (as wai_text gives it; a new file too). The text is checked first: every error, with its line, and nothing is written.",
            "inputSchema": {"type": "object", "properties": {
                "path": {"type": "string", "description": "The .wai to write"},
                "text": {"type": "string", "description": "The whole text form"},
            }, "required": ["path", "text"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "wai_text" => text(args),
        "wai_write" => write(args),
        "wai_script" => script(args),
        _ => return None,
    })
}

fn text(args: &Value) -> Result<Value, String> {
    let archive = args.get("archive").and_then(Value::as_str);
    let path = match (args.get("path").and_then(Value::as_str), archive) {
        (Some(p), _) => p,
        (None, Some(_)) => "war3map.wai",
        (None, None) => return Err("`path` is missing".into()),
    };
    let bytes = crate::source::read_bytes(path, archive)?;
    let names = crate::source::names(args);
    let ai = wai_rs::parse(&bytes, &names.ai_functions)
        .map_err(|e| format!("{path}: {e} (how many parameters each function takes is the game's UI\\TriggerData.txt and UI\\AIEditorData.txt to say: {})", crate::source::layers_named(args)))?;
    wai_rs::text::to_text(&ai).map(Value::String)
}

/// Now as World Editor writes the date (`Sun Nov 29 10:44:57 2026`), in
/// UTC.
fn now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    format!("{} {} {day:>2} {:02}:{:02}:{:02} {year}", DAYS[days.rem_euclid(7) as usize], MONTHS[(month - 1) as usize], rest / 3600, rest / 60 % 60, rest % 60)
}

fn script(args: &Value) -> Result<Value, String> {
    let archive = args.get("archive").and_then(Value::as_str);
    let path = match (args.get("path").and_then(Value::as_str), archive) {
        (Some(p), _) => p,
        (None, Some(_)) => "war3map.wai",
        (None, None) => return Err("`path` is missing".into()),
    };
    let bytes = crate::source::read_bytes(path, archive)?;
    let names = crate::source::names(args);
    let ai = wai_rs::parse(&bytes, &names.ai_functions).map_err(|e| format!("{path}: {e}"))?;
    let text = wai_rs::script::script(&ai, &names.ai_words, &now());
    match args.get("out").and_then(Value::as_str) {
        Some(out) => {
            std::fs::write(out, &text).map_err(|e| format!("{out}: {e}"))?;
            Ok(json!({"written": out, "lines": text.matches("\r\n").count()}))
        }
        None => Ok(Value::String(text)),
    }
}

fn write(args: &Value) -> Result<Value, String> {
    let path = crate::source::arg_str(args, "path")?;
    let text = crate::source::arg_str(args, "text")?;
    let parsed = wai_rs::text::from_text(text);
    let Some(ai) = parsed.ai else {
        let lines: Vec<String> = parsed.errors.iter().map(|e| format!("line {}: {}", e.line, e.message)).collect();
        return Err(format!("nothing written:\n{}", lines.join("\n")));
    };
    let bytes = ai.to_bytes().map_err(|e| format!("nothing written: {e}"))?;
    std::fs::write(path, &bytes).map_err(|e| format!("{path}: {e}"))?;
    Ok(json!({"written": path, "name": ai.name, "conditions": ai.conditions.len(), "build": ai.build.len(), "groups": ai.groups.len()}))
}

#[cfg(test)]
#[path = "wai.test.rs"]
mod tests;
