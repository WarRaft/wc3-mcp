use super::*;

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wc3-mcp-image-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).unwrap()
}

/// A w×h TGA, top row first, of one colour in the middle `inner`×`inner`, clear around.
fn tga(w: u16, h: u16, inner: u16) -> Vec<u8> {
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    t.extend(w.to_le_bytes());
    t.extend(h.to_le_bytes());
    t.extend([32, 0x28]);
    for y in 0..h {
        for x in 0..w {
            let inside = (w - inner) / 2 <= x && x < (w + inner) / 2 && (h - inner) / 2 <= y && y < (h + inner) / 2;
            t.extend(if inside { [0, 0, 255, 255] } else { [0, 0, 0, 0] });
        }
    }
    t
}

#[test]
fn edits_run_in_order_and_write_the_format_asked() {
    let d = temp("edit");
    let from = d.join("a.tga");
    std::fs::write(&from, tga(40, 20, 10)).unwrap();
    let out = d.join("a.blp");
    let r = run("image_edit", json!({"from": from, "path": out, "ops": [{"op": "trim"}, {"op": "square"}, {"op": "resize", "width": 64}, {"op": "rotate", "turns": 1}, {"op": "flip", "axis": "y"}]})).unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("64x64 (was 40x20)"), "{r}");
    let t = wc3_server::texture::decode(&std::fs::read(&out).unwrap());
    assert_eq!((t.version.as_str(), t.width, t.height), ("BLP1", 64, 64));
    // Crop out of it, pow2.
    assert!(run("image_edit", json!({"from": from, "ops": [{"op": "crop", "x": 30, "y": 0, "width": 20, "height": 5}]})).unwrap_err().contains("isn't inside"));
    let png = d.join("b.png");
    run("image_edit", json!({"from": from, "path": png, "ops": [{"op": "crop", "x": 2, "y": 3, "width": 30, "height": 9}, {"op": "pow2"}]})).unwrap();
    let t = wc3_server::texture::decode(&std::fs::read(&png).unwrap());
    assert_eq!((t.width, t.height), (32, 8));
    assert!(run("image_edit", json!({"from": from, "ops": [{"op": "blur"}]})).unwrap_err().contains("no operation"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_zip_entry_unpacked() {
    // A zip of one deflated file, made by hand: "hello hello hello".
    let body = b"hello hello hello";
    let mut packed = Vec::new();
    {
        use std::io::Write;
        let mut e = flate2::write::DeflateEncoder::new(&mut packed, flate2::Compression::default());
        e.write_all(body).unwrap();
        e.finish().unwrap();
    }
    let name = b"onnxruntime/capi/libonnxruntime.1.0.dylib";
    let mut z = Vec::new();
    // Local header.
    z.extend([0x50, 0x4b, 3, 4, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    z.extend((packed.len() as u32).to_le_bytes());
    z.extend((body.len() as u32).to_le_bytes());
    z.extend((name.len() as u16).to_le_bytes());
    z.extend([0, 0]);
    z.extend(name);
    z.extend(&packed);
    let central = z.len();
    z.extend([0x50, 0x4b, 1, 2, 20, 0, 20, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    z.extend((packed.len() as u32).to_le_bytes());
    z.extend((body.len() as u32).to_le_bytes());
    z.extend((name.len() as u16).to_le_bytes());
    z.extend([0u8; 12]);
    z.extend(0u32.to_le_bytes());
    z.extend(name);
    let size = z.len() - central;
    z.extend([0x50, 0x4b, 5, 6, 0, 0, 0, 0, 1, 0, 1, 0]);
    z.extend((size as u32).to_le_bytes());
    z.extend((central as u32).to_le_bytes());
    z.extend([0, 0]);
    let (n, data) = unzip_one(&z, |n| is_runtime_library(n.rsplit('/').next().unwrap())).unwrap().unwrap();
    assert_eq!((n.as_str(), data.as_slice()), ("onnxruntime/capi/libonnxruntime.1.0.dylib", body.as_slice()));
    assert!(!is_runtime_library("onnxruntime_pybind11_state.so") && is_runtime_library("onnxruntime.dll") && is_runtime_library("libonnxruntime.so.1.32.0"));
}

#[test]
fn the_networks_listed_where_the_extension_keeps_them() {
    let d = temp("models");
    // SAFETY: the tests here that read it set it to theirs alone.
    unsafe { std::env::set_var("WC3_RMBG_HOME", &d) };
    let r = run("rmbg_models", json!({})).unwrap();
    assert_eq!(r["home"], json!(d));
    assert!(r["models"].as_array().unwrap().iter().any(|m| m["id"] == "u2netp" && m["state"] == "missing"));
    assert!(run("image_rmbg", json!({"from": d.join("x.png")})).unwrap_err().contains("no network is downloaded"));
    // Downloaded: a file and its hash noted.
    std::fs::create_dir_all(d.join("models")).unwrap();
    std::fs::write(d.join("models/u2netp.onnx"), b"x").unwrap();
    std::fs::write(d.join("installed.json"), r#"{"models/u2netp.onnx": "md5:8e83ca70e441ab06c318d82300c84806"}"#).unwrap();
    let r = run("rmbg_models", json!({})).unwrap();
    assert!(r["models"].as_array().unwrap().iter().any(|m| m["id"] == "u2netp" && m["state"] == "ready"));
    std::fs::write(d.join("installed.json"), r#"{"models/u2netp.onnx": "md5:old"}"#).unwrap();
    let r = run("rmbg_models", json!({})).unwrap();
    assert!(r["models"].as_array().unwrap().iter().any(|m| m["id"] == "u2netp" && m["state"] == "update"));
    let _ = std::fs::remove_dir_all(&d);
}

/// The real thing (`RMBG_REAL=1`): ONNX Runtime and U2-Netp downloaded into
/// a home of its own, a disc cut out, then again with a sticker without
/// running the network.
#[test]
fn a_real_download_and_cut() {
    if std::env::var_os("RMBG_REAL").is_none() {
        return;
    }
    let d = temp("real");
    unsafe { std::env::set_var("WC3_RMBG_HOME", &d) };
    run("rmbg_download", json!({"model": "u2netp"})).unwrap();
    let from = d.join("disc.tga");
    std::fs::write(&from, tga(128, 128, 60)).unwrap();
    let r = run("image_rmbg", json!({"from": from})).unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("ms)"), "{r}");
    let r = run("image_rmbg", json!({"from": from, "sticker": {"width": 4, "color": "#ffff00"}})).unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("not run"), "{r}");
    let out = wc3_server::texture::decode(&std::fs::read(d.join("disc.nobg.png")).unwrap());
    assert_eq!(out.width, 128 + 2 * 6);
}

#[test]
fn a_projects_icon_sets_and_a_preview() {
    let d = temp("icons");
    std::fs::write(d.join("wc3.bni"), "[icons]\n").unwrap();
    std::fs::create_dir_all(d.join("icons")).unwrap();
    std::fs::write(d.join("icons/Fire.tga"), tga(32, 32, 32)).unwrap();
    let r = run("icon_sets", json!({"project": d})).unwrap();
    assert_eq!(r["default"], "classic");
    assert_eq!(r["sets"].as_array().unwrap().len(), 2);
    let r = run("icon_preview", json!({"path": d.join("icons/Fire.tga"), "set": "reforged"})).unwrap();
    let c = r["mcp_content"].as_array().unwrap();
    assert!(c[0]["text"].as_str().unwrap().starts_with("Fire by Reforged"), "{r}");
    assert_eq!(c.iter().filter(|x| x["type"] == "image").count(), 4);
    assert!(run("icon_preview", json!({"path": d.join("icons/Fire.tga"), "set": "nope"})).unwrap_err().contains("no set"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_sheet_cut_into_its_cells_the_grid_guessed_or_given() {
    let d = temp("grid");
    // 3x2 squares of 40, pitch 50, from 13,9, on black.
    let (w, h) = (170u16, 120u16);
    let mut t = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    t.extend(w.to_le_bytes());
    t.extend(h.to_le_bytes());
    t.extend([32, 0x28]);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let inside = x >= 13 && y >= 9 && (x - 13) / 50 < 3 && (y - 9) / 50 < 2 && (x - 13) % 50 < 40 && (y - 9) % 50 < 40;
            t.extend(if inside { [200, 100, 50, 255] } else { [0, 0, 0, 255] });
        }
    }
    let from = d.join("Sheet.tga");
    std::fs::write(&from, t).unwrap();
    let r = run("image_grid_cut", json!({"from": from})).unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("3x2 cells of 50x50 from 8,4 (guessed); 6 written"), "{r}");
    let mut names: Vec<String> = std::fs::read_dir(d.join("Sheet_cells")).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    assert_eq!(names.first().map(String::as_str), Some("Sheet_1_1.png"));
    assert_eq!(names.len(), 6);
    let cell = wc3_server::texture::decode(&std::fs::read(d.join("Sheet_cells/Sheet_1_1.png")).unwrap());
    assert_eq!((cell.width, cell.height), (50, 50));
    // Given: 2x2 of 85x60, empties kept, as BLP; a dry run writes nothing.
    let r = run("image_grid_cut", json!({"from": from, "dir": d.join("out"), "x_offset": 0, "cell_width": 85, "y_offset": 0, "cell_height": 60, "format": "blp", "keep_empty": true})).unwrap();
    assert!(r["mcp_content"][0]["text"].as_str().unwrap().contains("2x2 cells of 85x60 from 0,0; 4 written"), "{r}");
    run("image_grid_cut", json!({"from": from, "dir": d.join("dry"), "dry_run": true})).unwrap();
    assert!(!d.join("dry").exists());
    let _ = std::fs::remove_dir_all(&d);
}
