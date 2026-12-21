use super::*;

fn temp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wc3-mcp-maps-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).unwrap()
}

#[test]
fn an_empty_project_its_map_made() {
    let d = temp("empty");
    let p = d.join("Hero");
    let game = d.join("Warcraft III");
    std::fs::create_dir_all(&game).unwrap();
    assert!(run("project_new", json!({"folder": p, "game": game})).unwrap_err().contains("isn't a game's folder"));
    std::fs::write(game.join("War3Patch.mpq"), "").unwrap();
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join(".gitignore"), "notes.txt\nbuild/").unwrap();
    let r = run("project_new", json!({"folder": p, "game": game})).unwrap();
    assert_eq!(r["made"], json!(["wc3.bni", "root/", ".mcp.json"]));
    assert!(std::fs::read_to_string(p.join(".mcp.json")).unwrap().contains("\"mcp\""));
    let text = std::fs::read_to_string(p.join("wc3.bni")).unwrap();
    assert!(text.contains(&format!("game=\"{}\"", game.display())) && text.contains("[map]\nroot=root\n") && text.contains("// The map: its roots"), "{text}");
    assert_eq!(std::fs::read_to_string(p.join(".gitignore")).unwrap(), "notes.txt\nbuild/\n.DS_Store\n.wc3/\nwc3.local.bni\n");
    assert!(run("project_new", json!({"folder": p})).unwrap_err().contains("a project already"));
    // No game there: World Editor's first map, Lordaeron's grass.
    let r = run("map_new", json!({"project": p, "width": 96, "height": 32})).unwrap();
    assert_eq!((r["width"].as_u64(), r["fill"].as_str()), (Some(96), Some("Lgrs")));
    let w3e = w3e_rs::parse(&std::fs::read(p.join("root/war3map.w3e")).unwrap()).unwrap();
    assert_eq!((w3e.width, w3e.height), (97, 33));
    assert!(p.join("root/war3map.w3i").exists());
    assert!(run("map_new", json!({"project": p, "into": "elsewhere"})).unwrap_err().contains("not a root"));
    assert!(run("map_new", json!({"project": p, "width": 8})).unwrap_err().contains("32 to 480"));
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn a_project_of_a_map_and_its_map_a_folder() {
    let d = temp("of-map");
    let src = d.join("src");
    std::fs::create_dir_all(src.join("Units")).unwrap();
    std::fs::write(src.join("war3map.j"), "function main takes nothing returns nothing\nendfunction\n").unwrap();
    std::fs::write(src.join("Units").join("a.slk"), "ID;P\nE\n").unwrap();
    let map = d.join("Hero.w3x");
    crate::mpq::call("mpq_create", &json!({"archive": map, "dir": src})).unwrap().unwrap();
    let r = run("project_new", json!({"folder": d, "map": map})).unwrap();
    // The original in .backup/ as YYYY-MM-DD_HH:MM:SS_Hero.w3x.
    let kept = r["made"][2].as_str().unwrap().to_string();
    let stamped = |s: &str, name: &str| s.len() == 20 + name.len() && s.as_bytes()[4] == b'-' && s.as_bytes()[10] == b'_' && s.as_bytes()[13] == b':' && s.ends_with(&format!("_{name}"));
    assert!(kept.strip_prefix(".backup/").is_some_and(|k| stamped(k, "Hero.w3x")), "{kept}");
    assert_eq!(r["made"], json!(["wc3.bni", "map.w3x", kept, "root/", ".mcp.json"]));
    assert!(!map.exists() && d.join(&kept).exists());
    assert!(std::fs::read_to_string(d.join("wc3.bni")).unwrap().contains("[map]\nroot=map.w3x\nroot=root\n"));
    assert_eq!(std::fs::read_to_string(d.join(".gitignore")).unwrap(), ".DS_Store\nbuild/\n.wc3/\nwc3.local.bni\n.backup/\n");
    assert!(run("project_new", json!({"folder": d.join(".backup"), "map": d.join(&kept)})).unwrap_err().contains("backup"));
    let map = d.join("map.w3x");
    let info = run("map_info", json!({"map": map})).unwrap();
    assert_eq!((info["files"].as_u64(), info["unnamed"].as_u64()), (Some(2), Some(0)));
    let names = run("map_names", json!({"map": map})).unwrap();
    assert_eq!(names["unnamed"], 0);
    // Into root/, the folder over it: the map's root taken away, root= once.
    let r = run("map_to_folder", json!({"map": map})).unwrap();
    assert_eq!((r["written"].as_u64(), r["root"].as_str()), (Some(2), Some("root")));
    assert!(d.join("root/Units/a.slk").exists());
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    assert!(text.contains("[map]\nroot=root\n") && !text.contains("root=map.w3x") && text.matches("root=root").count() == 1, "{text}");
    // Emptied: removed, its copy in .backup/ first.
    let backup = PathBuf::from(r["backup"].as_str().unwrap());
    assert!(!map.exists() && backup.exists() && stamped(&backup.file_name().unwrap().to_string_lossy(), "map.w3x"), "{r}");
    std::fs::copy(&backup, &map).unwrap();
    // No folder root: root/ made, root=root right under the map, or under
    // its (listfile) over it; root/ has files: `overwrite`.
    std::fs::write(d.join("(listfile)"), "war3map.j\r\n").unwrap();
    std::fs::write(d.join("wc3.bni"), "[map]\nroot=map.w3x\nroot=\"(listfile)\"\n").unwrap();
    assert!(run("map_to_folder", json!({"map": map})).unwrap_err().contains("overwrite"));
    assert_eq!(std::fs::read_to_string(d.join("wc3.bni")).unwrap(), "[map]\nroot=map.w3x\nroot=\"(listfile)\"\nroot=root\n");
    let r = run("map_to_folder", json!({"map": map, "overwrite": true})).unwrap();
    assert_eq!(r["root"].as_str(), Some("root"));
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    assert_eq!(text, "[map]\nroot=root\n");
    // The emptied map's (listfile) gone with it.
    assert!(!d.join("(listfile)").exists() && !map.exists() && PathBuf::from(r["backup"].as_str().unwrap()).exists(), "{r}");
    std::fs::copy(&backup, &map).unwrap();
    assert!(run("project_new", json!({"folder": d.join("x"), "map": map})).unwrap_err().contains("isn't in"));
    let _ = std::fs::remove_dir_all(&d);
}
