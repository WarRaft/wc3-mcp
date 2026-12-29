use super::*;

fn temp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-doo-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("a tool of this module")
}

#[test]
fn list_get_set_new_delete() {
    let dir = temp("all");
    let path = dir.join("war3mapUnits.doo");
    let units = doo_rs::Units {
        version: 8,
        subversion: 11,
        layout: Layout::Classic,
        units: vec![
            doo_rs::Unit::new(doo_rs::Rawcode(*b"hfoo"), 0.0, 0.0, 0),
            doo_rs::Unit::new(doo_rs::Rawcode(*b"ogru"), 500.0, 500.0, 1),
        ],
    };
    std::fs::write(&path, units.to_bytes().unwrap()).unwrap();
    let l = run("doo_list", json!({"path": path, "player": 1})).unwrap();
    assert_eq!((l["total"].clone(), l["matched"].clone(), l["things"][0]["index"].clone()), (json!(2), json!(1), json!(1)));
    assert_eq!(l["things"][0]["id"], "ogru");
    let l = run("doo_list", json!({"path": path, "right": 100, "id": ["hfoo"]})).unwrap();
    assert_eq!(l["matched"], 1);

    let text = run("doo_get", json!({"path": path, "index": [1]})).unwrap();
    let text = text.as_str().unwrap();
    let section = &text[text.find("[unit]").unwrap()..];
    run("doo_set", json!({"path": path, "index": 0, "text": section.replace("player=1", "player=3")})).unwrap();
    run("doo_new", json!({"path": path, "text": "[unit]\nid=hpea\nx=1\ny=2\nnumber=9\n"})).unwrap();
    let back = doo_rs::parse_units(&std::fs::read(&path).unwrap(), Layout::Classic).unwrap();
    assert_eq!(back.units.iter().map(|u| (u.placement.id.to_string(), u.player)).collect::<Vec<_>>(), [("ogru".into(), 3), ("ogru".into(), 1), ("hpea".into(), 0)]);
    run("doo_delete", json!({"path": path, "index": [0, 2]})).unwrap();
    assert_eq!(doo_rs::parse_units(&std::fs::read(&path).unwrap(), Layout::Classic).unwrap().units.len(), 1);

    // Errors keep the lines of the text given.
    let err = run("doo_new", json!({"path": path, "text": "[unit]\nid=hpea\nhp=x\n"})).unwrap_err();
    assert!(err.starts_with("nothing written:\nline 3: `hp`"), "{err}");
    assert!(run("doo_set", json!({"path": path, "index": 5, "text": "[unit]\n"})).unwrap_err().contains("no index 5"));
}

#[test]
fn list_names_and_models_with_the_games_files() {
    let dir = temp("names");
    let path = dir.join("war3mapUnits.doo");
    let units = doo_rs::Units { version: 8, subversion: 11, layout: Layout::Classic, units: vec![doo_rs::Unit::new(doo_rs::Rawcode(*b"hfoo"), 0.0, 0.0, 0)] };
    std::fs::write(&path, units.to_bytes().unwrap()).unwrap();
    // The game's tables in a root: the footman's model, its name.
    let root = dir.join("root");
    std::fs::create_dir_all(root.join("Units")).unwrap();
    let slk = "ID;P\nC;Y1;X1;K\"unitUIID\"\nC;X2;K\"file\"\nC;Y2;X1;K\"hfoo\"\nC;X2;K\"units\\human\\Footman\\Footman\"\nE\n";
    std::fs::write(root.join("Units/UnitUI.slk"), slk).unwrap();
    std::fs::write(root.join("Units/UnitData.slk"), "ID;P\nC;Y1;X1;K\"unitID\"\nC;Y2;X1;K\"hfoo\"\nE\n").unwrap();
    std::fs::write(root.join("Units/HumanUnitStrings.txt"), "[hfoo]\nName=Footman\n").unwrap();
    let l = run("doo_list", json!({"path": path, "game": [], "roots": [root]})).unwrap();
    assert_eq!(l["things"][0]["model"], "units\\human\\Footman\\Footman.mdx");
    assert_eq!(l["things"][0]["name"], "Footman");
    // Without the game's files: neither.
    let bare = run("doo_list", json!({"path": path})).unwrap();
    assert!(bare["things"][0].get("model").is_none());
}

/// Kept on disk as its text: read and written so, its comments stay.
#[test]
fn a_text_form_is_read_and_written() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-doo-text-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (file, kept) = (dir.join("war3mapUnits.doo"), dir.join("war3mapUnits.doo.bni"));
    let text = "[units]\nversion=8\nsubversion=11\n\n// first\n[unit]\nid=hfoo\nx=1\ny=2\nnumber=1\n\n// second\n[unit]\nid=hfoo\nx=3\ny=4\nnumber=2\n";
    std::fs::write(&kept, text).unwrap();
    let list = call("doo_list", &json!({"path": file})).unwrap().unwrap();
    assert!(list.to_string().contains("\"units\""), "{list}");
    call("doo_delete", &json!({"path": file, "index": [0]})).unwrap().unwrap();
    call("doo_new", &json!({"path": kept, "text": "[unit]\nid=hkni\nx=5\ny=6\nnumber=3\n"})).unwrap().unwrap();
    let now = std::fs::read_to_string(&kept).unwrap();
    assert!(!file.exists() && !now.contains("// first") && now.contains("// second\n[unit]\nid=hfoo\nx=3\ny=4\nnumber=2\n") && now.contains("id=hkni"), "{now}");
    std::fs::remove_dir_all(&dir).unwrap();
}
