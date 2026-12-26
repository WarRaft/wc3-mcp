use super::*;

#[test]
fn a_map_made_by_commands_on_its_files_with_no_editor_open_and_saved() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-editor-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("map")).unwrap();
    std::fs::write(dir.join("wc3.bni"), "[map]\nroot=map\n").unwrap();
    let point = w3e_rs::Point { height: 0x2000, water: 0x2000 - 89, flags: 0, variation: 0, layer: 0xF2 };
    let t = w3e_rs::Terrain {
        version: 11,
        tileset: b'L',
        custom_tilesets: 0,
        ground: vec![w3e_rs::Rawcode(*b"Ldrt")],
        cliffs: vec![w3e_rs::Rawcode(*b"CLdi")],
        width: 5,
        height: 5,
        offset_x: -256.0,
        offset_y: -256.0,
        points: vec![point; 25],
    };
    std::fs::write(dir.join("map/war3map.w3e"), t.to_bytes().unwrap()).unwrap();
    let out = call("editor_do", &json!({"project": dir.join("wc3.bni"), "commands": [
        {"do": "place", "kind": "unit", "id": "hfoo", "x": 0, "y": 0, "player": 1},
        {"do": "things"},
        {"do": "stamp", "things": ["u0"], "x": 128, "y": 0, "turn": 90},
        {"do": "picture", "scale": 2},
    ]})).unwrap().unwrap();
    let content = out["mcp_content"].as_array().unwrap();
    let text = content[0]["text"].as_str().unwrap();
    assert!(text.starts_with("Done on the map's files (no World Editor open): saved"), "{text}");
    assert!(text.contains(r#"{"ok":"u0"}"#) && text.contains(r#"{"ok":["u1"]}"#), "{text}");
    // The picture shown, its file gone.
    assert_eq!(content.iter().filter(|c| c["type"] == "image").count(), 1);
    assert!(!text.contains(".png"), "{text}");
    // `wc3 tool`, which shows none: the file stays, said where.
    let said = crate::rpc::tool("editor_do", &json!({"project": dir, "commands": {"do": "picture"}})).unwrap();
    let answers: Value = serde_json::from_str(said.as_str().unwrap().split_once('\n').unwrap().1).unwrap();
    let png = std::path::PathBuf::from(answers[0]["ok"]["path"].as_str().unwrap());
    assert!(std::fs::read(&png).is_ok_and(|b| b.starts_with(b"\x89PNG")), "{said}");
    let _ = std::fs::remove_file(png);
    // Saved: the next call reads them back.
    let out = call("editor_do", &json!({"project": dir, "commands": {"do": "info"}})).unwrap().unwrap();
    let text = out["mcp_content"][0]["text"].as_str().unwrap();
    assert!(text.contains(r#""units":2"#) && !text.contains("saved"), "{text}");
    // A command that isn't one: said, the others done.
    let out = call("editor_do", &json!({"project": dir, "commands": [{"do": "fly"}, {"do": "info"}]})).unwrap().unwrap();
    assert!(out["mcp_content"][0]["text"].as_str().unwrap().contains("no command fly"));
    let _ = std::fs::remove_dir_all(&dir);
}
