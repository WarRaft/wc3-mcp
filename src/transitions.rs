//! The screen's transitions wc3-run's natives have (`wc3_server::transitions`,
//! as VS Code's Screen Transitions page): found by words, one's parameters,
//! the script of one set.

use serde_json::{Value, json};
use wc3_server::transitions;

pub fn tools() -> Value {
    json!([
        {
            "name": "screen_transitions",
            "description": "The transitions of wc3-run's ScreenTransitionName native (gl-transitions.com's 500 or so): the screen frozen by ScreenFreeze goes to the live game by one. With `name`: that one's parameters (the native that sets each by its kind, the default, the range, what it does; a colour's default 0 to 1), textures, author. Else those with every word of `query` in the name, description or tags (zoom blur, dissolve, circle): name, description, tags.",
            "inputSchema": {"type": "object", "properties": {
                "query": {"type": "string", "description": "Words to find; none: all of them"},
                "name": {"type": "string", "description": "One transition, letter for letter (CrossZoom)"},
            }},
        },
        {
            "name": "screen_transition_code",
            "description": "The script (JASS or Zinc) that freezes the screen and goes from it by a transition, for a map run by wc3-run: ScreenFreeze, the name, the time, the parameters not at their defaults, ScreenTransitionStart. A wrong name, kind or a value out of its range is said.",
            "inputSchema": {"type": "object", "properties": {
                "name": {"type": "string"},
                "seconds": {"type": "number", "description": "How long, 0 to 60 (default 1)"},
                "params": {"type": "object", "description": "Values by the parameters' names: a number, a boolean, [x, y], a colour [red, green, blue, alpha] 0 to 255, a texture's path"},
                "language": {"type": "string", "enum": ["jass", "zinc"], "description": "Default jass"},
            }, "required": ["name"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "screen_transitions" => match args["name"].as_str() {
            Some(n) => transitions::named(n).map(transitions::about),
            None => {
                let found = transitions::found(args["query"].as_str().unwrap_or(""));
                Ok(found.iter().map(|t| json!({"name": t.name(), "description": t.description(), "tags": t.tags()})).collect())
            }
        },
        "screen_transition_code" => transitions::code(args).map(Value::String),
        _ => return None,
    })
}
