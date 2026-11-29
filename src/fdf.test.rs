use super::*;

const FILE: &str = "IncludeFile \"UI\\\\FrameDef\\\\Glue\\\\StandardTemplates.fdf\",\n\nFrame \"GLUETEXTBUTTON\" \"MyButton\" INHERITS WITHCHILDREN \"EscMenuButtonTemplate\" {\n    Width 0.2,\n    ButtonText \"MyButtonText\",\n    Frame \"TEXT\" \"MyButtonText\" INHERITS \"EscMenuButtonTextTemplate\" {\n        Text \"Go\",\n    }\n}\n\nTexture \"Shade\" {\n    File \"UI\\\\Shade.blp\",\n}\n";

#[test]
fn a_files_frames_and_a_frame_by_name() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-fdf-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("UI/FrameDef")).unwrap();
    let path = dir.join("UI/FrameDef/My.fdf");
    std::fs::write(&path, FILE).unwrap();
    let r = call("fdf_frames", &json!({"path": path})).unwrap().unwrap();
    let f = &r["frames"][0];
    assert_eq!((f["kind"].as_str(), f["type"].as_str(), f["name"].as_str(), f["inherits"].as_str(), f["with_children"].as_bool()), (Some("Frame"), Some("GLUETEXTBUTTON"), Some("MyButton"), Some("EscMenuButtonTemplate"), Some(true)), "{r}");
    assert_eq!((f["children"][0]["name"].as_str(), f["children"][0]["line"].as_u64()), (Some("MyButtonText"), Some(6)), "{r}");
    assert_eq!((r["frames"][1]["kind"].as_str(), r["frames"][1]["name"].as_str()), (Some("Texture"), Some("Shade")), "{r}");
    // By name through the layers, a nested one too.
    let r = call("fdf_frames", &json!({"name": "MyButtonText", "game": [dir]})).unwrap().unwrap();
    let d = &r["declarations"][0];
    assert_eq!((d["line"].as_u64(), d["type"].as_str(), d["inherits"].as_str()), (Some(6), Some("TEXT"), Some("EscMenuButtonTextTemplate")), "{r}");
    assert!(d["text"].as_str().unwrap().ends_with("    }"), "{r}");
    assert!(call("fdf_frames", &json!({"name": "Nope", "game": [dir]})).unwrap().unwrap_err().contains("1 frame files"));
    let _ = std::fs::remove_dir_all(&dir);
}
