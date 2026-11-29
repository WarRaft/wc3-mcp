//! Objects as the game sees them: the game's tables and profiles with the
//! map's object data over them, the object editor's view
//! (`wc3_editor::objdata`): `obj_values`, every field of one object;
//! `obj_find`, the objects (the game's standard ones and the map's own) by
//! name or a field's value. The game's files and the map are the
//! project's layers (`game=`, `[map] root=`), or `game` and `roots`.

use serde_json::{Value, json};
use w3abdhqtu_rs::{Kind, ObjectData};
use wc3_editor::objdata;
use wc3_server::game::Game;

pub fn tools() -> Value {
    let kind = json!({"type": "string", "enum": ["unit", "item", "destructable", "doodad", "ability", "buff", "upgrade"], "description": "The kind of object"});
    let layers = json!({
        "game": crate::source::game_schema(),
        "roots": crate::source::roots_schema(),
        "project": crate::source::project_schema(),
    });
    let with = |extra: Value| {
        let mut props = layers.as_object().expect("an object").clone();
        props.extend(extra.as_object().expect("an object").clone());
        Value::Object(props)
    };
    json!([
        {
            "name": "obj_values",
            "description": "Every field of one object as the game sees it: the game's tables (Units\\UnitData.slk ...) and profiles (Units\\HumanUnitFunc.txt ...) with the map's object data (war3map.w3u ...) over them, as World Editor's Object Editor shows it: each field's id, name, category, type, level, data column, value, the game's own value and whether the map changes it; TRIGSTR_<n> as its text. A standard object (hfoo, AHbz) or the map's own (h000). The game and the map are the project's layers (or `game` and `roots`).",
            "inputSchema": {
                "type": "object",
                "properties": with(json!({
                    "kind": kind,
                    "object": {"type": "string", "description": "The object's id: hfoo, AHbz, h000"},
                    "contains": {"type": "string", "description": "Keep fields whose id, name or category contains this, in any case"},
                    "changed": {"type": "boolean", "description": "Only the fields the map changes"},
                })),
                "required": ["kind", "object"],
            },
        },
        {
            "name": "obj_find",
            "description": "Finds objects among the game's standard ones and the map's own, as the game sees them (the map's object data over the game's): by name (`name`: a part of it, any case), and/or by a field's value (`field`: its id as obj_values gives it, `uhpm`, or its key in the game's tables, `HP`; `op` and `value`: `> 1000`, `= 1`, `contains Footman`; a field with levels at `level`, 1 by default). Each found object's id, base, name and that field's value; paged.",
            "inputSchema": {
                "type": "object",
                "properties": with(json!({
                    "kind": kind,
                    "name": {"type": "string", "description": "A part of the object's name, any case"},
                    "field": {"type": "string", "description": "A field: its id (uhpm) or its key (HP)"},
                    "op": {"type": "string", "enum": ["=", "!=", ">", ">=", "<", "<=", "contains"], "description": "How the field's value is compared (default =)"},
                    "value": {"type": ["string", "number"], "description": "What it's compared with"},
                    "level": {"type": "integer", "minimum": 1},
                    "offset": {"type": "integer", "minimum": 0},
                    "limit": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Objects to give at most (default 200)"},
                })),
                "required": ["kind"],
            },
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "obj_values" => values(args),
        "obj_find" => find(args),
        _ => return None,
    })
}

fn kind_of(args: &Value) -> Result<Kind, String> {
    let k = crate::source::arg_str(args, "kind")?;
    objdata::KINDS
        .iter()
        .copied()
        .find(|kind| kind_name(*kind) == k)
        .ok_or(format!("`kind` {k:?}: unit, item, destructable, doodad, ability, buff or upgrade"))
}

fn kind_name(k: Kind) -> &'static str {
    match k {
        Kind::Unit => "unit",
        Kind::Item => "item",
        Kind::Destructable => "destructable",
        Kind::Doodad => "doodad",
        Kind::Ability => "ability",
        Kind::Buff => "buff",
        Kind::Upgrade => "upgrade",
    }
}

/// The game and the map through the layers, `kind`'s tables read, the
/// map's object data of it and its string table.
struct World {
    tables: objdata::Tables,
    data: Option<ObjectData>,
    strings: Option<wts_rs::Document>,
    /// The game's strings (`WESTRING_`s).
    names: wc3_server::names::Names,
    kind: Kind,
}

fn world(args: &Value, kind: Kind) -> Result<World, String> {
    let (game, _) = crate::source::lookup(args).open();
    if game.read("Units\\UnitMetaData.slk").is_none() && game.read("Units\\AbilityMetaData.slk").is_none() {
        return Err("no game's files: give `game` (the game's folders) or a project whose `game=` has them".into());
    }
    let mut tables = objdata::Tables::default();
    tables.load(&game, kind);
    let data = map_data(&game, kind)?;
    let strings = game.read("war3map.wts").map(|(b, _)| wts_rs::parse(&wc3_server::document::decode(b)));
    let names = wc3_server::names::Names::load(&game);
    Ok(World { tables, data, strings, names, kind })
}

fn map_data(game: &Game, kind: Kind) -> Result<Option<ObjectData>, String> {
    let name = objdata::file_name(kind);
    match game.read(&name) {
        Some((b, _)) => w3abdhqtu_rs::parse(&b, kind).map(Some).map_err(|e| format!("{name}: {e}")),
        None => Ok(None),
    }
}

impl World {
    fn version(&self) -> u32 {
        self.data.as_ref().map_or(2, |d| d.version)
    }

    fn rows(&self, id: parser_rs::Rawcode) -> Option<objdata::Rows> {
        objdata::rows(self.kind, id, &self.tables.standard[&self.kind], &self.tables.meta[&self.kind], self.data.as_ref(), self.version())
    }

    /// A map's `TRIGSTR_<n>` as its text.
    fn text(&self, v: &str) -> String {
        match &self.strings {
            Some(t) if v.starts_with("TRIGSTR_") => t.resolve(v),
            _ => v.to_string(),
        }
    }

    /// The object's name: its name field's value.
    fn name(&self, rows: &objdata::Rows) -> String {
        let meta = &self.tables.meta[&self.kind];
        let field = meta.keys(self.kind, rows.base).field(objdata::name_key(self.kind)).map(|f| f.to_string());
        let row = rows.rows.iter().find(|r| Some(&r.field) == field.as_ref() && r.level <= 1);
        row.map_or(String::new(), |r| wc3_server::names::plain(&self.names.resolve(&self.text(&r.value))))
    }

    /// Every object: the game's standard ones, then the map's own.
    fn ids(&self) -> Vec<parser_rs::Rawcode> {
        let mut out: Vec<parser_rs::Rawcode> = self.tables.standard[&self.kind].ids.iter().filter_map(|i| parser_rs::Rawcode::parse(i)).collect();
        if let Some(d) = &self.data {
            out.extend(d.customs.iter().map(|o| o.id));
        }
        out
    }
}

fn id_arg(args: &Value) -> Result<parser_rs::Rawcode, String> {
    let t = crate::source::arg_str(args, "object")?;
    parser_rs::Rawcode::parse(t.trim()).ok_or(format!("'{t}' isn't an id: four characters"))
}

fn values(args: &Value) -> Result<Value, String> {
    let kind = kind_of(args)?;
    let w = world(args, kind)?;
    let id = id_arg(args)?;
    let rows = w.rows(id).ok_or(format!("no {} {id}: neither the game's nor the map's", kind_name(kind)))?;
    let contains = args.get("contains").and_then(Value::as_str).map(str::to_lowercase);
    let changed_only = args.get("changed").and_then(Value::as_bool).unwrap_or(false);
    let fields: Vec<Value> = rows
        .rows
        .iter()
        .filter(|r| !changed_only || r.changed)
        .filter(|r| contains.as_ref().is_none_or(|c| [&r.field, &r.name, &r.category].iter().any(|t| t.to_lowercase().contains(c))))
        .map(|r| {
            let mut o = json!({"field": r.field, "name": r.name, "category": r.category, "type": r.ty, "value": w.text(&r.value)});
            if r.level > 0 {
                o["level"] = json!(r.level);
            }
            if r.column > 0 {
                o["column"] = json!(r.column);
            }
            if r.changed {
                o["changed"] = json!(true);
                o["default"] = json!(r.default);
            }
            o
        })
        .collect();
    Ok(json!({"id": id.to_string(), "base": rows.base.to_string(), "name": w.name(&rows), "levels": rows.levels, "fields": fields}))
}

/// Is `have` `op` `want`: as numbers when both are, else as text (any
/// case).
fn compare(have: &str, op: &str, want: &str) -> bool {
    let (h, t) = (have.trim(), want.trim());
    if op == "contains" {
        return h.to_lowercase().contains(&t.to_lowercase());
    }
    match (h.parse::<f64>(), t.parse::<f64>()) {
        (Ok(a), Ok(b)) => match op {
            "!=" => a != b,
            ">" => a > b,
            ">=" => a >= b,
            "<" => a < b,
            "<=" => a <= b,
            _ => a == b,
        },
        _ => {
            let (a, b) = (h.to_lowercase(), t.to_lowercase());
            match op {
                "!=" => a != b,
                ">" => a > b,
                ">=" => a >= b,
                "<" => a < b,
                "<=" => a <= b,
                _ => a == b,
            }
        }
    }
}

fn find(args: &Value) -> Result<Value, String> {
    let kind = kind_of(args)?;
    let w = world(args, kind)?;
    let name = args.get("name").and_then(Value::as_str).map(str::to_lowercase);
    let field = args.get("field").and_then(Value::as_str);
    let op = args.get("op").and_then(Value::as_str).unwrap_or("=");
    let want = match args.get("value") {
        Some(Value::String(s)) => Some(s.clone()),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    };
    if field.is_some() != want.is_some() {
        return Err("`field` and `value` go together".into());
    }
    let level = args.get("level").and_then(Value::as_u64).unwrap_or(1) as u32;
    let meta = &w.tables.meta[&kind];
    let offset = args.get("offset").and_then(Value::as_u64).unwrap_or(0) as usize;
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(200) as usize;
    let mut found = Vec::new();
    for id in w.ids() {
        let Some(rows) = w.rows(id) else { continue };
        let object_name = w.name(&rows);
        if name.as_ref().is_some_and(|n| !object_name.to_lowercase().contains(n)) {
            continue;
        }
        let mut shown = None;
        if let (Some(f), Some(want)) = (field, &want) {
            // The field: its id, else its key as this object's metadata has it.
            let fid = parser_rs::Rawcode::parse(f).filter(|c| rows.rows.iter().any(|r| r.field == c.to_string())).map(|c| c.to_string()).or_else(|| meta.keys(kind, rows.base).field(f).map(|c| c.to_string()));
            let Some(fid) = fid else { continue };
            let row = rows.rows.iter().filter(|r| r.field == fid).find(|r| r.level == 0 || r.level == level);
            let Some(row) = row else { continue };
            let have = w.text(&row.value);
            if !compare(&have, op, want) {
                continue;
            }
            shown = Some(have);
        }
        found.push((id, rows.base, object_name, shown));
    }
    let total = found.len();
    let objects: Vec<Value> = found
        .into_iter()
        .skip(offset)
        .take(limit)
        .map(|(id, base, n, v)| {
            let mut o = json!({"id": id.to_string(), "name": n});
            if base != id {
                o["base"] = json!(base.to_string());
            }
            if let Some(v) = v {
                o["value"] = json!(v);
            }
            o
        })
        .collect();
    Ok(json!({"total": total, "objects": objects}))
}

#[cfg(test)]
#[path = "objects.test.rs"]
mod tests;
