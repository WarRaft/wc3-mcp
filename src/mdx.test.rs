use super::*;
use mdx_rs::{Chunk, Extent, Fixed, Geoset, Model, Sequence, Texture};

fn model() -> Vec<u8> {
    let g = Geoset {
        vertices: vec![[0.0; 3]; 3],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        face_types: vec![4],
        face_groups: vec![3],
        faces: vec![0, 1, 2],
        vertex_groups: vec![0; 3],
        matrix_groups: vec![1],
        matrix_indices: vec![0],
        uv_sets: vec![vec![[0.0; 2]; 3]],
        ..Default::default()
    };
    let stand = Sequence { name: Fixed::new("Stand", 80), start: 0, end: 1000, move_speed: 0.0, flags: 0, rarity: 0.0, sync_point: 0, extent: Extent::default() };
    Model {
        chunks: vec![
            Chunk::Version(800),
            Chunk::Sequences(vec![stand]),
            Chunk::Textures(vec![Texture { replaceable_id: 11, path: Fixed::new("", 260), flags: 0 }]),
            Chunk::Geosets(vec![g]),
            Chunk::Other { tag: *b"ATCH", data: vec![0; 8] },
        ],
    }
    .to_bytes()
    .unwrap()
}

#[test]
fn what_a_model_has_from_disk_or_through_the_roots() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Doodads")).unwrap();
    std::fs::write(dir.join("Doodads/Cliff.mdx"), model()).unwrap();
    let on_disk = call("mdx_info", &json!({"path": dir.join("Doodads/Cliff.mdx")})).unwrap().unwrap();
    assert_eq!(on_disk["geosets"][0]["triangles"], 1);
    assert_eq!(on_disk["textures"][0]["replaceable_id"], 11);
    assert_eq!(on_disk["sequences"][0]["name"], "Stand");
    assert_eq!(on_disk["other_chunks"][0]["chunk"], "ATCH");
    assert_eq!(on_disk["nodes"], json!([]));
    // By the game's name, through a root.
    let looked_up = call("mdx_info", &json!({"path": "Doodads\\Cliff.mdx", "game": [], "roots": [dir]})).unwrap().unwrap();
    assert_eq!(looked_up, on_disk);
    let missing = call("mdx_info", &json!({"path": "Doodads\\None.mdx", "game": [], "roots": [dir]})).unwrap();
    assert!(missing.unwrap_err().contains("not on disk"));
    let _ = std::fs::remove_dir_all(dir);
}

/// A model's text form: a `.mdx` not found read as the `.mdl` of its
/// name, its lines taken by offset and limit.
#[test]
fn a_models_text_form() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdl-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("Doodads")).unwrap();
    let mdl = "Version { FormatVersion 800, }\nModel \"Rock\" { BlendTime 150, }\nSequences 1 { Anim \"Stand\" { Interval { 0, 1000 }, } }\nPivotPoints 1 { { 0, 0, 0 }, }\n";
    std::fs::write(dir.join("Doodads/Rock.mdl"), mdl).unwrap();
    let all = call("mdx_text", &json!({"path": "Doodads\\Rock.mdx", "game": [], "roots": [dir]})).unwrap().unwrap();
    let text = all["text"].as_str().unwrap();
    assert!(text.starts_with("Version {\n\tFormatVersion 800,\n}\nModel \"Rock\" {"), "{text}");
    assert!(text.contains("Anim \"Stand\" {"), "{text}");
    let part = call("mdx_text", &json!({"path": "Doodads\\Rock.mdx", "game": [], "roots": [dir], "offset": 1, "limit": 1})).unwrap().unwrap();
    assert_eq!((part["text"].as_str(), part["lines"].clone()), (Some("\tFormatVersion 800,"), all["lines"].clone()));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn edited_and_written_back() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-edit-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("Cliff.mdx");
    // (Without the made-up ATCH: MDL writes a real one's fields.)
    let mut m = mdx_rs::parse(&model()).unwrap();
    m.chunks.retain(|c| !matches!(c, Chunk::Other { .. }));
    std::fs::write(&file, m.to_bytes().unwrap()).unwrap();
    let r = call("mdx_edit", &json!({"path": file, "ops": [
        {"op": "set_texture", "index": 0, "path": "Textures\\Cliff.blp", "replaceable_id": 0},
        {"op": "set_sequence", "index": 0, "name": "Stand Alternate", "looping": false},
    ]}))
    .unwrap()
    .unwrap();
    assert_eq!(r["done"].as_array().unwrap().len(), 2);
    let info = call("mdx_info", &json!({"path": file})).unwrap().unwrap();
    assert_eq!(info["sequences"][0]["name"], "Stand Alternate");
    // One that can't be done: an error, the file as it was.
    let was = std::fs::read(&file).unwrap();
    let e = call("mdx_edit", &json!({"path": file, "ops": [{"op": "scale", "factor": 2}, {"op": "delete_geoset", "index": 4}]})).unwrap().unwrap_err();
    assert!(e.contains("operation 1"), "{e}");
    assert_eq!(std::fs::read(&file).unwrap(), was);
    // The MDL's lines: one replaced, written as MDL.
    let text = call("mdx_text", &json!({"path": file})).unwrap().unwrap();
    let line = text["text"].as_str().unwrap().lines().position(|l| l.contains("Anim \"Stand Alternate\"")).unwrap();
    let mdl = dir.join("Cliff.mdl");
    call("mdx_write", &json!({"path": file, "from_line": line, "to_line": line + 1, "text": "\tAnim \"Walk\" {", "to": mdl})).unwrap().unwrap();
    assert!(std::fs::read_to_string(&mdl).unwrap().contains("Anim \"Walk\""));
    let e = call("mdx_write", &json!({"path": file, "text": "Version {\n\tFormatVersion 800,\n}\nModel \"X\" {\n\tNoSuchField 1,\n}\n", "to": dir.join("Bad.mdx")})).unwrap().unwrap_err();
    assert!(e.contains("line 5"), "{e}");
    assert!(!dir.join("Bad.mdx").exists());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn keys_through_the_tool() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-keys-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("M.mdl");
    std::fs::write(&file, "Version {\n\tFormatVersion 800,\n}\nModel \"M\" {\n\tBlendTime 150,\n}\nBone \"Root\" {\n\tObjectId 0,\n}\nPivotPoints 1 {\n\t{ 0, 0, 0 },\n}\n").unwrap();
    let r = call("mdx_edit", &json!({"path": file, "ops": [
        {"op": "set_key", "node": "Root", "track": "rotation", "frame": 0, "value": [0, 0, 0]},
        {"op": "set_key", "node": "Root", "track": "rotation", "frame": 1000, "value": [0, 0, 180]},
        {"op": "set_track", "node": "Root", "track": "rotation", "interpolation": "Hermite"},
    ]})).unwrap().unwrap();
    assert_eq!(r["done"].as_array().unwrap().len(), 3, "{r}");
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.contains("Rotation 2 {") && text.contains("Hermite,") && text.contains("1000: { -0, 0, 1, ") && text.contains("InTan { 0, 0, 0, 1 }"), "{text}");
    let e = call("mdx_edit", &json!({"path": file, "ops": [{"op": "set_key", "node": "Root", "track": "spin", "frame": 0, "value": [0, 0, 0]}]})).unwrap().unwrap_err();
    assert!(e.contains("translation, rotation or scaling"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn bones_and_rigging_through_the_tool() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-rig-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("M.mdx");
    let mut m = mdx_rs::parse(&model()).unwrap();
    m.chunks.retain(|c| !matches!(c, Chunk::Other { .. }));
    std::fs::write(&file, m.to_bytes().unwrap()).unwrap();
    let r = call("mdx_edit", &json!({"path": file, "ops": [
        {"op": "add_bone", "name": "Root", "pivot": [0, 0, 0]},
        {"op": "add_bone", "name": "Arm", "parent": "Root", "pivot": [0, 0, 50]},
        {"op": "rig", "geoset": 0, "vertices": "all", "bones": ["Root"]},
        {"op": "rig", "geoset": 0, "vertices": [1, 2], "bones": [{"name": "Arm"}, "Root"]},
        {"op": "set_parent", "node": "Arm", "parent": null},
        {"op": "set_pivot", "node": "Arm", "pivot": [1, 2, 3]},
    ]})).unwrap().unwrap();
    assert_eq!(r["done"].as_array().unwrap().len(), 6, "{r}");
    let m = mdx_rs::parse(&std::fs::read(&file).unwrap()).unwrap();
    let g = &m.geosets()[0];
    assert_eq!((g.vertex_groups.clone(), g.matrix_groups.clone(), g.matrix_indices.clone()), (vec![0, 1, 1], vec![1, 2], vec![0, 1, 0]));
    assert_eq!((m.bones()[1].node.parent_id, m.pivots()[1]), (u32::MAX, [1.0, 2.0, 3.0]));
    let e = call("mdx_edit", &json!({"path": file, "ops": [{"op": "rig", "geoset": 0, "vertices": {"of": "Nobody"}, "bones": ["Arm"]}]})).unwrap().unwrap_err();
    assert!(e.contains("Nobody"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn imported_through_the_tool() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-import-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut m = mdx_rs::parse(&model()).unwrap();
    m.chunks.retain(|c| !matches!(c, Chunk::Other { .. }));
    // A material for the geoset (the test model has none).
    let layer = mdx_rs::Layer { filter_mode: 0, shading: 0, texture_id: 0, texture_animation_id: u32::MAX, coord_id: 0, alpha: 1.0, rest: vec![] };
    m.chunks.insert(3, Chunk::Materials(vec![mdx_rs::Material { priority_plane: 0, flags: 0, shader: None, layers: vec![layer] }]));
    std::fs::write(dir.join("A.mdx"), m.to_bytes().unwrap()).unwrap();
    std::fs::write(dir.join("B.mdx"), m.to_bytes().unwrap()).unwrap();
    call("mdx_edit", &json!({"path": dir.join("A.mdx"), "ops": [{"op": "add_bone", "name": "Root"}, {"op": "rig", "geoset": 0, "vertices": "all", "bones": ["Root"]}]})).unwrap().unwrap();
    let r = call("mdx_edit", &json!({"path": dir.join("B.mdx"), "ops": [
        {"op": "import_geoset", "from": dir.join("A.mdx"), "geoset": 0, "bones": "add_missing"},
        {"op": "import_sequence", "from": dir.join("A.mdx"), "sequence": "stand", "name": "Stand 2"},
    ]})).unwrap().unwrap();
    assert_eq!(r["done"].as_array().unwrap().len(), 2, "{r}");
    let info = call("mdx_info", &json!({"path": dir.join("B.mdx")})).unwrap().unwrap();
    assert_eq!(info["geosets"].as_array().unwrap().len(), 2);
    assert_eq!(info["sequences"][1]["name"], "Stand 2");
    let e = call("mdx_edit", &json!({"path": dir.join("B.mdx"), "ops": [{"op": "import_sequence", "from": dir.join("A.mdx"), "sequence": "Walk"}]})).unwrap().unwrap_err();
    assert!(e.contains("Walk"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn team_colour_and_normals_through_the_tool() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-tc-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut m = mdx_rs::parse(&model()).unwrap();
    m.chunks.retain(|c| !matches!(c, Chunk::Other { .. }));
    let layer = mdx_rs::Layer { filter_mode: 0, shading: 0, texture_id: 0, texture_animation_id: u32::MAX, coord_id: 0, alpha: 1.0, rest: vec![] };
    m.chunks.insert(3, Chunk::Materials(vec![mdx_rs::Material { priority_plane: 0, flags: 0, shader: None, layers: vec![layer] }]));
    let file = dir.join("M.mdx");
    std::fs::write(&file, m.to_bytes().unwrap()).unwrap();
    let r = call("mdx_edit", &json!({"path": file, "ops": [
        {"op": "add_team_color", "geoset": 0},
        {"op": "flip_normals", "faces": true},
        {"op": "recalculate_normals", "angle": 30},
    ]})).unwrap().unwrap();
    assert_eq!(r["done"].as_array().unwrap().len(), 3, "{r}");
    let info = call("mdx_info", &json!({"path": file})).unwrap().unwrap();
    assert_eq!(info["materials"].as_array().unwrap().len(), 2);
    let e = call("mdx_edit", &json!({"path": file, "ops": [{"op": "split_geoset", "geoset": 0, "vertices": "all"}]})).unwrap().unwrap_err();
    assert!(e.contains("nothing would be left"), "{e}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn exported() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-mdx-export-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut m = mdx_rs::parse(&model()).unwrap();
    m.chunks.retain(|c| !matches!(c, Chunk::Other { .. }));
    std::fs::write(dir.join("M.mdx"), m.to_bytes().unwrap()).unwrap();
    let r = call("mdx_export", &json!({"path": dir.join("M.mdx"), "format": "gltf", "to": dir.join("M.glb"), "game": []})).unwrap().unwrap();
    assert!(r["bytes"].as_u64().unwrap() > 100, "{r}");
    assert_eq!(&std::fs::read(dir.join("M.glb")).unwrap()[..4], b"glTF");
    let r = call("mdx_export", &json!({"path": dir.join("M.mdx"), "format": "classic", "to": dir.join("C.mdl")})).unwrap().unwrap();
    assert!(std::fs::read_to_string(dir.join("C.mdl")).unwrap().contains("FormatVersion 800"), "{r}");
    std::fs::remove_dir_all(&dir).unwrap();
}
