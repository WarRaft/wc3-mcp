use super::*;

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-wpm-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("a pathing tool")
}

/// 4x2 cells: the top row unwalkable.
fn file() -> Vec<u8> {
    Pathing { version: 0, width: 4, height: 2, cells: vec![0x40, 0x48, 0x40, 0x40, 0xCA, 0xCA, 0xCA, 0x20] }
        .to_bytes()
        .unwrap()
}

#[test]
fn info_image_cells_set() {
    let dir = temp("all");
    let path = dir.join("war3map.wpm");
    std::fs::write(&path, file()).unwrap();

    let info = run("wpm_info", json!({"path": path})).unwrap();
    assert_eq!((info["width"].clone(), info["height"].clone()), (json!(4), json!(2)));
    assert_eq!(info["flags"][1], json!({"bit": 2, "name": "no walking", "cells": 3, "percent": 37.5}));
    assert!(info.get("bounds").is_none());

    // With the terrain beside it: world positions.
    let t = w3e_rs::Terrain {
        version: 11, tileset: b'L', custom_tilesets: 0, ground: vec![], cliffs: vec![],
        width: 2, height: 2, offset_x: -64.0, offset_y: -32.0,
        points: vec![w3e_rs::Point::default(); 4],
    };
    std::fs::write(dir.join("war3map.w3e"), t.to_bytes().unwrap()).unwrap();
    let info = run("wpm_info", json!({"path": path})).unwrap();
    assert_eq!(info["bounds"], json!({"left": -64.0, "bottom": -32.0, "right": 64.0, "top": 32.0}));
    let cells = run("wpm_cells", json!({"path": path, "x": 3, "y": 1})).unwrap();
    assert_eq!(cells["cells"][0], json!({"x": 3, "y": 1, "flags": 32, "names": ["blight"], "world_x": 32.0, "world_y": 0.0}));

    // A picture: text, then the PNG.
    let image = run("wpm_image", json!({"path": path, "scale": 2})).unwrap();
    let content = image["mcp_content"].as_array().unwrap();
    assert!(content[0]["text"].as_str().unwrap().contains("8x4"), "{content:?}");
    assert_eq!(content[1]["type"], "image");
    assert_eq!(content[1]["mimeType"], "image/png");
    assert!(content[1]["data"].as_str().unwrap().starts_with("iVBORw0KGgo"));
    let flag = run("wpm_image", json!({"path": path, "show": "blight", "x": 2, "width": 2})).unwrap();
    assert!(flag["mcp_content"][0]["text"].as_str().unwrap().contains("white where \"blight\" is set"));
    assert!(run("wpm_image", json!({"path": path, "show": "nope"})).unwrap_err().contains("isn't a flag"));

    // Set and clear, on disk.
    let out = run("wpm_set", json!({"path": path, "x": 0, "y": 0, "width": 2, "set": ["no building"], "clear": [64]})).unwrap();
    assert_eq!(out, json!({"cells": 2, "changed": 2}));
    let back = wpm_rs::parse(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(&back.cells[..2], &[0x08, 0x08]);
    assert!(run("wpm_set", json!({"path": path, "x": 0, "y": 0, "set": [2], "clear": ["no walking"]})).unwrap_err().contains("both"));
    assert!(run("wpm_cells", json!({"path": path, "x": 4, "y": 0})).unwrap_err().contains("don't fit"));
}

/// Kept on disk as its text (what's painted): read made with the terrain,
/// written by its lines.
#[test]
fn a_text_form_is_read_and_written() {
    let dir = temp("text");
    let point = w3e_rs::Point { height: w3e_rs::ZERO_HEIGHT, water: 0, flags: 0, variation: 0, layer: 0xF2 };
    let t = w3e_rs::Terrain { version: 11, tileset: b'L', custom_tilesets: 0, ground: vec![w3e_rs::Rawcode(*b"Ldrt")], cliffs: vec![], width: 3, height: 3, offset_x: 0.0, offset_y: 0.0, points: vec![point; 9] };
    std::fs::create_dir_all(dir.join("map/TerrainArt")).unwrap();
    std::fs::write(dir.join("wc3.bni"), "[map]\nroot=map\n").unwrap();
    std::fs::write(dir.join("map/war3map.w3e"), t.to_bytes().unwrap()).unwrap();
    std::fs::write(dir.join("map/TerrainArt/Terrain.slk"), "ID;PWXL;N;E\nB;X1;Y2;D0\nC;X1;Y1;K\"tileID\"\nC;X1;Y2;K\"Ldrt\"\nE\n").unwrap();
    let (file, kept) = (dir.join("map/war3map.wpm"), dir.join("map/war3map.wpm.bni"));
    let text = "// mine\n[wpm]\nwidth=8\nheight=8\n\n[set no walking]\n1=2-3 // a wall\n";
    std::fs::write(&kept, text).unwrap();
    crate::rpc::tool("wpm_set", &json!({"path": file, "x": 5, "y": 1, "width": 1, "height": 1, "set": ["no walking"]})).unwrap();
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), text.replace("1=2-3", "1=2-3,5"));
    let cells = crate::rpc::tool("wpm_cells", &json!({"path": file, "x": 5, "y": 1, "width": 2, "height": 1})).unwrap();
    assert!(cells["cells"][0]["names"].to_string().contains("no walking") && !cells["cells"][1]["names"].to_string().contains("no walking"), "{cells}");
    // Into the game's file and back: only what's painted.
    let done = crate::rpc::tool("map_text", &json!({"path": kept, "to": "binary"})).unwrap();
    assert!(file.exists() && !kept.exists(), "{done}");
    crate::rpc::tool("map_text", &json!({"path": file, "to": "text"})).unwrap();
    assert!(std::fs::read_to_string(&kept).unwrap().ends_with("[set no walking]\n1=2-3,5\n"));
    std::fs::remove_dir_all(&dir).unwrap();
}
