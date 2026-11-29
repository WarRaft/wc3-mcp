use super::*;
use w3abdhqtu_rs::{Mod, Object, Set, Value as V};

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("an objects tool")
}

fn slk(rows: &[&[&str]]) -> String {
    let mut s = String::from("ID;PWXL;N;E\n");
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if !cell.is_empty() {
                s += &format!("C;X{};Y{};K\"{cell}\"\n", x + 1, y + 1);
            }
        }
    }
    s + "E\n"
}

/// A game with two units (their names in a profile, their hit points in
/// a table) and a map with one of its own over a footman.
fn setup(name: &str) -> (std::path::PathBuf, Value) {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-objects-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (units, ui, map) = (dir.join("game/Units"), dir.join("game/UI"), dir.join("map"));
    for d in [&units, &ui, &map] {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(units.join("UnitMetaData.slk"), slk(&[
        &["ID", "field", "slk", "displayName", "type", "category", "useUnit", "useHero", "useBuilding"],
        &["unam", "Name", "Profile", "WE_NAME", "string", "text", "1", "1", "1"],
        &["uhpm", "HP", "UnitBalance", "WE_HP", "int", "stats", "1", "1", "1"],
    ])).unwrap();
    std::fs::write(units.join("UnitBalance.slk"), slk(&[&["unitBalanceID", "HP"], &["hfoo", "420"], &["hkni", "835"]])).unwrap();
    std::fs::write(units.join("HumanUnitStrings.txt"), "[hfoo]\nName=Footman\n[hkni]\nName=Knight\n").unwrap();
    std::fs::write(ui.join("WorldEditStrings.txt"), "[WorldEditStrings]\nWE_NAME=Name\nWE_HP=Hit Points\n").unwrap();
    let m = |field: &[u8; 4], value| Mod { field: parser_rs::Rawcode(*field), level: 0, column: 0, value, end: parser_rs::Rawcode::NONE };
    let data = ObjectData {
        kind: Kind::Unit,
        version: 2,
        originals: Vec::new(),
        customs: vec![Object { base: parser_rs::Rawcode(*b"hfoo"), id: parser_rs::Rawcode(*b"h000"), sets: vec![Set { flags: 0, mods: vec![m(b"uhpm", V::Int(1200)), m(b"unam", V::Str("TRIGSTR_001".into()))] }] }],
    };
    std::fs::write(map.join("war3map.w3u"), data.to_bytes().unwrap()).unwrap();
    std::fs::write(map.join("war3map.wts"), "STRING 1\n{\nCaptain\n}\n").unwrap();
    let layers = json!({"game": [dir.join("game")], "roots": [map]});
    (dir, layers)
}

fn with(layers: &Value, extra: Value) -> Value {
    let mut o = layers.as_object().unwrap().clone();
    o.extend(extra.as_object().unwrap().clone());
    Value::Object(o)
}

#[test]
fn an_object_s_every_field_as_the_game_sees_it() {
    let (dir, layers) = setup("values");
    let r = run("obj_values", with(&layers, json!({"kind": "unit", "object": "h000"}))).unwrap();
    assert_eq!((r["base"].as_str(), r["name"].as_str()), (Some("hfoo"), Some("Captain")), "{r}");
    let hp = r["fields"].as_array().unwrap().iter().find(|f| f["field"] == "uhpm").unwrap();
    assert_eq!((hp["value"].as_str(), hp["default"].as_str(), hp["changed"].as_bool(), hp["name"].as_str()), (Some("1200"), Some("420"), Some(true), Some("Hit Points")), "{r}");
    // A standard one, the game's alone; the map's changes alone asked.
    let r = run("obj_values", with(&layers, json!({"kind": "unit", "object": "hkni", "contains": "hit"}))).unwrap();
    assert_eq!(r["fields"].as_array().unwrap().iter().map(|f| f["value"].as_str().unwrap()).collect::<Vec<_>>(), ["835"], "{r}");
    let r = run("obj_values", with(&layers, json!({"kind": "unit", "object": "h000", "changed": true}))).unwrap();
    assert_eq!(r["fields"].as_array().unwrap().len(), 2, "{r}");
    assert!(run("obj_values", with(&layers, json!({"kind": "unit", "object": "zzzz"}))).unwrap_err().contains("no unit zzzz"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn objects_found_by_name_and_by_a_field() {
    let (dir, layers) = setup("find");
    let ids = |r: &Value| r["objects"].as_array().unwrap().iter().map(|o| o["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    let r = run("obj_find", with(&layers, json!({"kind": "unit", "name": "kni"}))).unwrap();
    assert_eq!(ids(&r), ["hkni"], "{r}");
    // By its key or its id; the map's own among them.
    let r = run("obj_find", with(&layers, json!({"kind": "unit", "field": "HP", "op": ">", "value": 500}))).unwrap();
    assert_eq!(ids(&r), ["hkni", "h000"], "{r}");
    let r = run("obj_find", with(&layers, json!({"kind": "unit", "field": "uhpm", "op": "<=", "value": "420"}))).unwrap();
    assert_eq!(ids(&r), ["hfoo"], "{r}");
    let r = run("obj_find", with(&layers, json!({"kind": "unit", "name": "captain"}))).unwrap();
    assert_eq!((ids(&r), r["objects"][0]["base"].as_str()), (vec!["h000".to_string()], Some("hfoo")), "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}
