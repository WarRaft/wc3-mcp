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
    let r = run("project_new", json!({"folder": p, "game": "/Games/Warcraft III"})).unwrap();
    assert_eq!(r["made"], json!(["wc3.bni", "map/", "src/", "icons/"]));
    let text = std::fs::read_to_string(p.join("wc3.bni")).unwrap();
    assert!(text.contains("game=\"/Games/Warcraft III\"") && text.contains("root=map") && text.contains("sources=src") && text.contains("// The map: its roots"), "{text}");
    assert_eq!(std::fs::read_to_string(p.join(".gitignore")).unwrap(), "build/\n.wc3/\n");
    assert!(run("project_new", json!({"folder": p})).unwrap_err().contains("a project already"));
    // No game there: World Editor's first map, Lordaeron's grass.
    let r = run("map_new", json!({"project": p, "width": 96, "height": 32})).unwrap();
    assert_eq!((r["width"].as_u64(), r["fill"].as_str()), (Some(96), Some("Lgrs")));
    let w3e = w3e_rs::parse(&std::fs::read(p.join("map/war3map.w3e")).unwrap()).unwrap();
    assert_eq!((w3e.width, w3e.height), (97, 33));
    assert!(p.join("map/war3map.w3i").exists());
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
    assert_eq!(r["made"], json!(["wc3.bni"]));
    assert!(std::fs::read_to_string(d.join("wc3.bni")).unwrap().contains("root=Hero.w3x"));
    let info = run("map_info", json!({"map": map})).unwrap();
    assert_eq!((info["files"].as_u64(), info["unnamed"].as_u64()), (Some(2), Some(0)));
    let names = run("map_names", json!({"map": map})).unwrap();
    assert_eq!(names["unnamed"], 0);
    let r = run("map_to_folder", json!({"map": map})).unwrap();
    assert_eq!((r["written"].as_u64(), r["root"].as_str()), (Some(2), Some("Hero")));
    assert!(d.join("Hero/Units/a.slk").exists());
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    assert!(text.contains("root=Hero\n") && !text.contains("root=Hero.w3x"), "{text}");
    // Again: the folder has files.
    std::fs::write(d.join("wc3.bni"), "[map]\nroot=Hero.w3x\n").unwrap();
    assert!(run("map_to_folder", json!({"map": map})).unwrap_err().contains("overwrite"));
    assert!(run("map_to_folder", json!({"map": map, "overwrite": true})).is_ok());
    assert!(run("project_new", json!({"folder": d.join("x"), "map": map})).unwrap_err().contains("isn't in"));
    let _ = std::fs::remove_dir_all(&d);
}
