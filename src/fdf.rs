//! Frame files (FDF): `fdf_frames`, a file's frames as a tree (what each
//! is, its name, what it inherits), or a frame looked up by name in every
//! frame file the layers have (the game's and the map's: where it's
//! declared, what it is, its text). Their problems are `code_check`'s.

use fdf_rs::{Statement, ValueKind};
use serde_json::{Value, json};

pub fn tools() -> Value {
    json!([
        {
            "name": "fdf_frames",
            "description": "Frame files (FDF, the game's UI\\FrameDef\\*.fdf and a map's own): with `path`, one file's frames as a tree: each one's kind (Frame, Texture, String, Layer ...), type (BACKDROP, TEXT, GLUETEXTBUTTON ...), name, what it inherits (and WITHCHILDREN), its line; with `name`, that frame looked up in every .fdf the layers have (the game's, then the map's): each declaration's file, line, type, what it inherits and its text. Their problems (syntax, an INHERITS of a frame declared nowhere, an IncludeFile missing) are code_check's.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string", "description": "A .fdf on disk; with `archive`, its name inside"},
                    "archive": crate::source::archive_schema(),
                    "name": {"type": "string", "description": "Instead of `path`: a frame's name (EscMenuButtonTemplate), looked up through the layers"},
                    "game": crate::source::game_schema(),
                    "roots": crate::source::roots_schema(),
                    "project": crate::source::project_schema(),
                },
            },
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "fdf_frames" => frames(args),
        _ => return None,
    })
}

/// A block's header: its kind, its type, its name and what it inherits.
struct Header {
    ty: Option<String>,
    name: Option<String>,
    inherits: Option<String>,
    with_children: bool,
}

/// What a block's values say: strings before the first bare word are the
/// type and the name (the last string the name), after `INHERITS` the
/// template.
fn header(s: &Statement) -> Header {
    let words = s.values.iter().position(|v| matches!(v.kind, ValueKind::Name(_))).unwrap_or(s.values.len());
    let strings: Vec<&str> = s.values[..words].iter().filter_map(|v| if let ValueKind::Str(t) = &v.kind { Some(t.as_str()) } else { None }).collect();
    let (ty, name) = match strings.as_slice() {
        [] => (None, None),
        [n] => (None, Some(n.to_string())),
        [t, .., n] => (Some(t.to_string()), Some(n.to_string())),
    };
    let rest = &s.values[words..];
    let inherits = rest.iter().any(|v| matches!(&v.kind, ValueKind::Name(n) if n.eq_ignore_ascii_case("INHERITS")));
    let with_children = rest.iter().any(|v| matches!(&v.kind, ValueKind::Name(n) if n.eq_ignore_ascii_case("WITHCHILDREN")));
    let template = rest.iter().rev().find_map(|v| if let ValueKind::Str(t) = &v.kind { Some(t.clone()) } else { None });
    Header { ty, name, inherits: if inherits { template } else { None }, with_children }
}

/// The frames among `items`: blocks with a name.
fn tree(items: &[Statement]) -> Vec<Value> {
    items
        .iter()
        .filter(|s| s.block.is_some())
        .filter_map(|s| {
            let h = header(s);
            let name = h.name?;
            let mut o = json!({"kind": s.name, "name": name, "line": s.span.start_line});
            if let Some(t) = h.ty {
                o["type"] = json!(t);
            }
            if let Some(i) = h.inherits {
                o["inherits"] = json!(i);
                if h.with_children {
                    o["with_children"] = json!(true);
                }
            }
            let children = tree(s.children());
            if !children.is_empty() {
                o["children"] = json!(children);
            }
            Some(o)
        })
        .collect()
}

/// Every named block in `items`, nested ones too.
fn declared<'a>(items: &'a [Statement], out: &mut Vec<&'a Statement>) {
    for s in items.iter().filter(|s| s.block.is_some()) {
        if header(s).name.is_some() {
            out.push(s);
        }
        declared(s.children(), out);
    }
}

fn frames(args: &Value) -> Result<Value, String> {
    if let Some(path) = args.get("path").and_then(Value::as_str) {
        let text = crate::source::read(path, args.get("archive").and_then(Value::as_str))?;
        let doc = fdf_rs::parse(&text);
        return Ok(json!({"file": path, "problems": doc.errors.len(), "frames": tree(&doc.items)}));
    }
    let name = args.get("name").and_then(Value::as_str).ok_or("`path` or `name` is needed")?;
    let lookup = crate::source::lookup(args);
    if lookup.is_empty() {
        return Err(format!("no files to look in: {}", crate::source::layers_named(args)));
    }
    let (game, _) = lookup.open();
    let mut found = Vec::new();
    let files: Vec<String> = game.names().into_iter().filter(|n| n.to_ascii_lowercase().ends_with(".fdf")).collect();
    for file in &files {
        let Some((bytes, _)) = game.read(file) else { continue };
        let text = wc3_server::document::decode(bytes);
        let doc = fdf_rs::parse(&text);
        let mut all = Vec::new();
        declared(&doc.items, &mut all);
        for s in all {
            let h = header(s);
            if h.name.as_deref() != Some(name) {
                continue;
            }
            let lines: Vec<&str> = parser_rs::lines::lines(&text).collect();
            let body = lines.get(s.span.start_line - 1..s.span.end_line.min(lines.len())).map_or(String::new(), |l| l.join("\n"));
            let mut o = json!({"file": file, "line": s.span.start_line, "kind": s.name, "text": body});
            if let Some(t) = h.ty {
                o["type"] = json!(t);
            }
            if let Some(i) = h.inherits {
                o["inherits"] = json!(i);
            }
            found.push(o);
        }
    }
    if found.is_empty() {
        return Err(format!("no frame {name:?} in the {} frame files of {}", files.len(), crate::source::layers_named(args)));
    }
    Ok(json!({"name": name, "declarations": found}))
}

#[cfg(test)]
#[path = "fdf.test.rs"]
mod tests;
