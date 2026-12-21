use super::*;

#[test]
fn a_picture_written_as_blp_and_shown() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-blp-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // 8 by 4, its left half see-through.
    let rgba: Vec<u8> = (0..32).flat_map(|i| if i % 8 < 4 { [255, 0, 0, 0] } else { [0, 0, 255, 255] }).collect();
    std::fs::write(dir.join("a.png"), wc3_editor::png::encode(8, 4, &rgba)).unwrap();
    let path = dir.join("a.blp");
    let r = call("blp_write", &json!({"from": dir.join("a.png"), "path": path})).unwrap().unwrap();
    assert_eq!((r["width"].clone(), r["height"].clone(), r["alpha_bits"].clone(), r["mips"].clone()), (json!(8), json!(4), json!(8), json!(4)), "{r}");
    let r = call("blp_image", &json!({"path": path})).unwrap().unwrap();
    let text = r["mcp_content"][0]["text"].as_str().unwrap();
    assert!(text.contains("BLP1") && text.contains("8x4") && text.contains("Shown: mip 0, 8x4"), "{text}");
    let r = call("blp_image", &json!({"path": path, "mip": 2})).unwrap().unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("Shown: mip 2, 2x1"), "{r}");
    // A longest side asked; a BLP from a BLP.
    let r = call("blp_write", &json!({"from": path, "path": dir.join("b.blp"), "side": 4})).unwrap().unwrap();
    assert_eq!((&r["from"], &r["width"], &r["height"], &r["mips"]), (&json!([8, 4]), &json!(4), &json!(2), &json!(3)), "{r}");
    assert!(call("blp_write", &json!({"from": dir.join("none.png"), "path": dir.join("c.blp")})).unwrap().unwrap_err().contains("none.png"));
    let _ = std::fs::remove_dir_all(&dir);
}
