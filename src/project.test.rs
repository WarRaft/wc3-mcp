use super::*;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-project-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("a tool of this module")
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const DATA: &str = "[TriggerEvents]\nMapInitializationEvent=0,nothing\n[TriggerActions]\nDoNothing=0,nothing\n";

/// A project: a game folder with the editor's data, a folder root with a
/// patch adding a native, a trigger file calling it.
fn project(dir: &Path) -> PathBuf {
    write(&dir.join("game/UI/TriggerData.txt"), DATA);
    write(&dir.join("proj/jngp/UI/TriggerData.patch.txt"), "[TriggerActions]\nPauseGame=0,boolean\n");
    write(&dir.join("proj/wc3.bni"), &format!("[project]\ngame={}\n\n[map]\nroot=jngp\nroot=missing\n", dir.join("game").display()));
    let text = "[wtg]\nversion=7\ngame=2\n\n[category]\nindex=0\nname=\"Init\"\n\n[trigger]\nname=\"A\"\ndescription=\"\"\ncategory=0\nevent=MapInitializationEvent()\naction=PauseGame(true)\n";
    let data = wtg_rs::TriggerData::parse(&format!("{DATA}[TriggerActions]\nPauseGame=0,boolean\n"));
    let path = dir.join("proj/map/war3map.wtg");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, wtg_rs::text::from_text(text, Some(&data)).file.unwrap().to_bytes().unwrap()).unwrap();
    path
}

#[test]
fn info_shows_the_settings_and_the_editors_files() {
    let dir = temp("info");
    project(&dir);
    let i = run("project_info", json!({"path": dir.join("proj/map/war3map.wtg")})).unwrap();
    assert_eq!(i["manifest"], json!(dir.join("proj/wc3.bni")));
    assert_eq!(i["game"][0]["kind"], "folder");
    assert_eq!(i["roots"][0], json!({"path": dir.join("proj/jngp"), "kind": "folder"}));
    assert_eq!(i["roots"][1]["kind"], "missing");
    let data = &i["editor_files"].as_array().unwrap().iter().find(|f| f["file"] == "UI\\TriggerData.txt").unwrap();
    assert_eq!(data["from"], json!(dir.join("game/UI/TriggerData.txt")));
    assert_eq!(data["patch_from"], json!(dir.join("proj/jngp/UI/TriggerData.patch.txt")));
    assert!(i["text"].as_str().unwrap().starts_with("[project]"));

    let none = run("project_info", json!({"path": dir.join("game")})).unwrap_err();
    assert!(none.contains("no wc3.bni"), "{none}");
}

#[test]
fn write_checks_before_writing() {
    let dir = temp("write");
    let bad = run("project_write", json!({"path": dir, "text": "[project]\nsources=src\n"})).unwrap_err();
    assert!(bad.starts_with("nothing written:\nline 2:"), "{bad}");
    assert!(!dir.join("wc3.bni").exists());
    assert!(run("project_write", json!({"path": dir.join("x.txt"), "text": ""})).unwrap_err().contains("wc3.bni"));
    assert!(run("project_write", json!({"path": dir.join("none/wc3.bni"), "text": ""})).unwrap_err().contains("no such folder"));

    let ok = run("project_write", json!({"path": dir, "text": "[map]\nroot=folder\n"})).unwrap();
    assert_eq!(ok["written"], json!(dir.join("wc3.bni")));
    assert_eq!(std::fs::read_to_string(dir.join("wc3.bni")).unwrap(), "[map]\nroot=folder\n");
}

#[test]
fn other_tools_take_the_projects_layers() {
    let dir = temp("layers");
    let wtg = project(&dir);
    // No `game`, no `roots`: the project's, the patch with them.
    let l = crate::wtg::call("wtg_list", &json!({"path": wtg})).unwrap().unwrap();
    assert_eq!(l["triggers"][0]["actions"], 1);
    // `project` names it for a file outside it.
    let outside = dir.join("war3map.wtg");
    std::fs::copy(&wtg, &outside).unwrap();
    let e = crate::wtg::call("wtg_get", &json!({"path": outside, "trigger": [0]})).unwrap().unwrap_err();
    assert!(e.contains("no wc3.bni of a project above"), "{e}");
    assert!(crate::wtg::call("wtg_get", &json!({"path": outside, "trigger": [0], "project": dir.join("proj")})).unwrap().is_ok());
    // Given `roots` win: without the patch, the native is unknown.
    let e = crate::wtg::call("wtg_list", &json!({"path": wtg, "roots": []})).unwrap().unwrap_err();
    assert!(e.contains("PauseGame"), "{e}");
    // A missing file is said first.
    let e = crate::wtg::call("wtg_list", &json!({"path": dir.join("none.wtg")})).unwrap().unwrap_err();
    assert!(e.contains("none.wtg"), "{e}");
}

#[test]
fn test_map_says_what_is_wrong_and_runs_nothing() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-testmap-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    assert!(call("test_map", &json!({"path": dir})).unwrap().unwrap_err().contains("no wc3.bni"));
    // A project without the game: no War3.exe to run.
    std::fs::write(dir.join("wc3.bni"), "[map]\nroot=map\n").unwrap();
    let e = call("test_map", &json!({"path": dir})).unwrap().unwrap_err();
    assert!(!e.is_empty(), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A build compared with the one before it (the file about to be written
/// over read first): functions and globals.
#[test]
fn a_build_compared_with_the_last() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-build-compare-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("wc3.bni"), "[code]\nsources=src\n").unwrap();
    let main = "function main takes nothing returns nothing\nendfunction\nfunction config takes nothing returns nothing\nendfunction\n";
    std::fs::write(dir.join("src/a.j"), format!("globals\n    integer A = 0\n    integer B = 0\nendglobals\nfunction F takes nothing returns integer\n    return A\nendfunction\nfunction G takes nothing returns integer\n    return 1\nendfunction\n{main}")).unwrap();
    let first = crate::project::call("project_build", &serde_json::json!({"path": dir})).unwrap().unwrap();
    assert!(first["errors"].as_array().is_none_or(Vec::is_empty), "{first}");
    std::fs::write(dir.join("src/a.j"), format!("globals\n    integer A = 0\n    real C = 0\nendglobals\nfunction F takes nothing returns integer\n    return A + 1\nendfunction\nfunction H takes nothing returns integer\n    return 1\nendfunction\n{main}")).unwrap();
    let out = first["out"].as_str().unwrap().to_string();
    let r = crate::project::call("project_build", &serde_json::json!({"path": dir, "compare": out})).unwrap().unwrap();
    let c = &r["compare"];
    assert_eq!(c["changed"]["items"], serde_json::json!(["F"]), "{c}");
    assert_eq!(c["moved"]["items"], serde_json::json!([["H", "G"]]), "{c}");
    assert_eq!(c["globals"]["only_here"]["items"], serde_json::json!(["C"]), "{c}");
    assert_eq!(c["globals"]["only_there"]["items"], serde_json::json!(["B"]), "{c}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same of builds for jvm (`war3map.jvm`: a program, no JASS).
#[test]
fn a_jvm_build_compared_with_the_last() {
    let program = |globals: &str, value: &str| {
        let common = b"type agent extends handle\nnative I2S takes integer i returns string\n".to_vec();
        let blizzard = b"globals\n    integer bj_forLoopAIndex = 0\nendglobals\n".to_vec();
        let script = format!("globals\n{globals}    integer A = 0\nendglobals\nfunction F takes nothing returns integer\n    return A{value}\nendfunction\nfunction main takes nothing returns nothing\n    call F()\n    call I2S(A)\nendfunction\nfunction config takes nothing returns nothing\nendfunction\n");
        wc3_build::bytecode::strict(&[("common.j", &common), ("Blizzard.j", &blizzard), ("war3map.j", script.as_bytes())]).unwrap().write()
    };
    // A global before the others: every number moves, the functions don't.
    let c = crate::script::compare_builds(&program("    integer B = 0\n", " + 1"), &program("", "")).unwrap();
    assert_eq!(c["globals"]["only_here"]["items"], serde_json::json!(["B"]), "{c}");
    let changed = c["changed"]["items"].as_array().unwrap();
    assert!(changed.iter().any(|f| f == "F") && !changed.iter().any(|f| f == "main"), "{c}");
    let e = crate::script::compare_builds(&program("", ""), b"function main takes nothing returns nothing\nendfunction\n").unwrap_err();
    assert!(e.contains("of one kind"), "{e}");
}
