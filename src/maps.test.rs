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
    assert!(run("project_new", json!({"path": p, "game": game})).unwrap_err().contains("isn't a game's folder"));
    std::fs::write(game.join("War3Patch.mpq"), "").unwrap();
    std::fs::create_dir_all(&p).unwrap();
    std::fs::write(p.join(".gitignore"), "notes.txt\nbuild/").unwrap();
    let r = run("project_new", json!({"path": p, "game": game})).unwrap();
    assert_eq!(r["made"], json!(["wc3.bni", "root/", "wc3.local.bni", ".mcp.json"]));
    assert!(r["agents"].as_str().unwrap().contains("restart"));
    assert!(std::fs::read_to_string(p.join(".mcp.json")).unwrap().contains("\"mcp\""));
    let text = std::fs::read_to_string(p.join("wc3.bni")).unwrap();
    // The game's folder is this person's: not in the repository's file.
    let local = std::fs::read_to_string(p.join("wc3.local.bni")).unwrap();
    assert!(local.contains(&format!("[project]\ngame=\"{}\"", game.display())) && !text.contains("\ngame="), "{local}");
    assert_eq!(wc3_server::project::load_with(&p, &text, &local).0.game, [game.clone()]);
    assert!(!text.contains('{') && text.contains("[map]\nroot=root\n") && text.contains("// The map: its roots"), "{text}");
    assert_eq!(std::fs::read_to_string(p.join(".gitignore")).unwrap(), "notes.txt\nbuild/\n.DS_Store\n.wc3/\nwc3.local.bni\n");
    assert!(run("project_new", json!({"path": p})).unwrap_err().contains("a project already"));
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
    crate::mpq::call("mpq_create", &json!({"path": map, "dir": src})).unwrap().unwrap();
    assert!(run("project_new", json!({"path": d, "map": "None.w3x"})).unwrap_err().contains("no such map"));
    // By its name in the folder.
    let r = run("project_new", json!({"path": d, "map": "Hero.w3x"})).unwrap();
    assert_eq!(r["moved"]["to"], json!(d.join("map.w3x")));
    // The original in .backup/ as YYYY-MM-DD_HH:MM:SS_Hero.w3x.
    let kept = r["made"][2].as_str().unwrap().to_string();
    let stamped = |s: &str, name: &str| s.len() == 20 + name.len() && s.as_bytes()[4] == b'-' && s.as_bytes()[10] == b'_' && s.as_bytes()[13] == b':' && s.ends_with(&format!("_{name}"));
    assert!(kept.strip_prefix(".backup/").is_some_and(|k| stamped(k, "Hero.w3x")), "{kept}");
    assert_eq!(r["made"], json!(["wc3.bni", "map.w3x", kept, "root/", ".mcp.json"]));
    assert!(!map.exists() && d.join(&kept).exists());
    assert!(std::fs::read_to_string(d.join("wc3.bni")).unwrap().contains("[map]\nroot=map.w3x\nroot=root\n"));
    assert_eq!(std::fs::read_to_string(d.join(".gitignore")).unwrap(), ".DS_Store\nbuild/\n.wc3/\nwc3.local.bni\n.backup/\n");
    assert!(run("project_new", json!({"path": d.join(".backup"), "map": d.join(&kept)})).unwrap_err().contains("backup"));
    let map = d.join("map.w3x");
    let info = run("map_info", json!({"path": map})).unwrap();
    assert_eq!((info["files"].as_u64(), info["unnamed"].as_u64()), (Some(2), Some(0)));
    let names = run("map_names", json!({"path": map})).unwrap();
    assert_eq!(names["unnamed"], 0);
    // Into root/, the folder over it: the map's root taken away, root= once.
    let r = run("map_to_folder", json!({"path": map})).unwrap();
    assert_eq!((r["written"].as_u64(), r["root"].as_str()), (Some(2), Some("root")));
    assert!(d.join("root/Units/a.slk").exists());
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    assert!(text.contains("[map]\nroot=root\n") && !text.contains("root=map.w3x") && text.matches("root=root").count() == 1, "{text}");
    // Emptied: removed, its copy in .backup/ first.
    let backup = PathBuf::from(r["backup"].as_str().unwrap());
    assert!(!map.exists() && backup.exists() && backup == d.join(&kept), "{r}");
    std::fs::copy(&backup, &map).unwrap();
    // No folder root: root/ made, root=root right under the map, or under
    // its (listfile) over it; root/ has files: `overwrite`.
    std::fs::write(d.join("(listfile)"), "war3map.j\r\n").unwrap();
    std::fs::write(d.join("wc3.bni"), "[map]\nroot=map.w3x\nroot=\"(listfile)\"\n").unwrap();
    assert!(run("map_to_folder", json!({"path": map})).unwrap_err().contains("overwrite"));
    assert_eq!(std::fs::read_to_string(d.join("wc3.bni")).unwrap(), "[map]\nroot=map.w3x\nroot=\"(listfile)\"\nroot=root\n");
    let r = run("map_to_folder", json!({"path": map, "overwrite": true})).unwrap();
    assert_eq!(r["root"].as_str(), Some("root"));
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    assert_eq!(text, "[map]\nroot=root\n");
    // The emptied map's (listfile) gone with it.
    assert!(!d.join("(listfile)").exists() && !map.exists() && PathBuf::from(r["backup"].as_str().unwrap()).exists(), "{r}");
    std::fs::copy(&backup, &map).unwrap();
    assert!(run("project_new", json!({"path": d.join("x"), "map": map})).unwrap_err().contains("isn't in"));
    let _ = std::fs::remove_dir_all(&d);
}

/// A map of its author's AngelScript: its project is for UjAPI, and its
/// build has the script.
#[test]
fn a_project_of_an_angelscript_map() {
    let d = temp("angelscript");
    let src = d.join("src");
    std::fs::create_dir_all(src.join("Scripts")).unwrap();
    std::fs::write(src.join("war3map.as"), "#include \"Scripts\\\\a.as\"\nvoid main() { }\n").unwrap();
    std::fs::write(src.join("Scripts/a.as"), "void A() { }\n").unwrap();
    std::fs::write(src.join("war3map.w3i"), w3i_rs::Info { version: 25, ..Default::default() }.to_bytes().unwrap()).unwrap();
    let map = d.join("Fight.w3x");
    crate::mpq::call("mpq_create", &json!({"path": map, "dir": src})).unwrap().unwrap();
    let r = run("project_new", json!({"path": d, "map": map})).unwrap();
    assert_eq!(r["angelscript"], true);
    let text = std::fs::read_to_string(d.join("wc3.bni")).unwrap();
    let (project, issues) = wc3_server::project::load(&d, &text);
    assert!(issues.is_empty(), "{issues:?}");
    assert!(project.test.ujapi && project.builds[0].script.extension() == "as", "{text}");
    let b = crate::project::call("project_build", &json!({"path": d})).unwrap().unwrap();
    assert_eq!((b["script"].as_str(), &b["errors"]), (Some("war3map.as"), &json!([])), "{b}");
    // Compared with the map as it was, file by file.
    run("map_to_folder", json!({"path": d.join("map.w3x")})).unwrap();
    std::fs::write(d.join("root/Scripts/a.as"), "void A() { int x; }\n").unwrap();
    let b = crate::project::call("project_build", &json!({"path": d, "compare": r["moved"]["kept_as_it_was"]})).unwrap().unwrap();
    assert_eq!(b["compare"], json!({"files_same": 1, "changed": ["scripts\\a.as"], "only_new": [], "only_old": []}), "{b}");
    let _ = std::fs::remove_dir_all(&d);
}

/// `keep`: the map its own name, the one root, a build of it with src/;
/// its triggers' code taken out into src/.
#[test]
fn a_map_kept_as_it_is_and_its_code_taken_out() {
    let d = temp("keep");
    let files = d.join("files");
    std::fs::create_dir_all(&files).unwrap();
    let text = "[wtg]\nversion=7\ngame=2\n\n[category]\nindex=0\nname=\"Spells\"\n\n[trigger]\nname=\"Fire Ball\"\ncategory=0\ncustom_text=1\n\n[trigger]\nname=\"Old\"\ncategory=0\ncustom_text=1\nenabled=0\n\n[trigger]\nname=\"Plain\"\ncategory=0\naction=DoNothing()\n";
    let p = wtg_rs::text::from_text(text, None);
    std::fs::write(files.join("war3map.wtg"), p.file.unwrap_or_else(|| panic!("{:?}", p.errors)).to_bytes().unwrap()).unwrap();
    let code = "struct Ball\r\n    real timer\r\nendstruct\r\nfunction InitTrig_Fire_Ball takes nothing returns nothing\r\n    set gg_trg_Fire_Ball = CreateTrigger()\r\nendfunction\r\n";
    let custom = wct_rs::CustomText { magic: false, version: 1, comment: vec![], header: wct_rs::Code::new(b"globals\r\n    integer udg_n = 1\r\nendglobals"), triggers: vec![wct_rs::Code::new(code.as_bytes()), wct_rs::Code::new(b"// old"), wct_rs::Code(None)] };
    std::fs::write(files.join("war3map.wct"), custom.to_bytes().unwrap()).unwrap();
    let p = d.join("proj");
    std::fs::create_dir_all(&p).unwrap();
    let map = p.join("Hero Map.w3x");
    crate::mpq::call("mpq_create", &json!({"path": map, "dir": files})).unwrap().unwrap();

    let r = run("project_new", json!({"path": p, "map": "Hero Map.w3x", "keep": true})).unwrap();
    assert!(map.exists() && !p.join("root").exists() && p.join("src").is_dir(), "{r}");
    let bni = std::fs::read_to_string(p.join("wc3.bni")).unwrap();
    assert!(bni.contains("[map]\nroot=\"Hero Map.w3x\"\n") && bni.contains("sources=src\n") && bni.contains("out=\"build/Hero Map.w3x\"\n") && !bni.contains("root=root"), "{bni}");

    let wct = |args: Value| crate::wct::call("wct_extract", &args).unwrap();
    let r = wct(json!({"archive": map, "into": p.join("src"), "dry_run": true})).unwrap();
    assert_eq!((&r["triggers"], &r["off"]), (&json!(["Fire Ball"]), &json!(["Old"])), "{r}");
    assert!(!p.join("src/_custom.j").exists());
    let r = wct(json!({"archive": map, "into": p.join("src")})).unwrap();
    assert_eq!(r["files"], json!(["_custom.j", "Fire_Ball.j"]), "{r}");
    assert_eq!((r["left"][0][0].as_str(), r["left"][1][0].as_str(), r["notes"].as_array().unwrap().len()), (Some("Old"), Some("Plain"), 0), "{r}");
    let file = std::fs::read_to_string(p.join("src/Fire_Ball.j")).unwrap();
    assert!(file.starts_with("// @vjass.enable=1\nstruct Ball\n") && file.contains("    trigger gg_trg_Fire_Ball = null\n") && file.ends_with("    call InitTrig_Fire_Ball()\nendfunction\n"), "{file}");
    // Off the map, the others' pieces with them; the map as it was kept.
    let l = crate::wtg::call("wtg_list", &json!({"archive": map})).unwrap().unwrap();
    assert_eq!((l["triggers"][0]["name"].as_str(), l["triggers_total"].as_u64()), (Some("Old"), Some(2)));
    let left = wct_rs::parse(&crate::source::read_bytes("war3map.wct", map.to_str()).unwrap()).unwrap();
    assert_eq!((left.header.text(), left.triggers.len(), left.triggers[0].text()), (&b""[..], 2, &b"// old"[..]));
    assert!(crate::source::read_bytes("war3map.wct", r["backup"].as_str()).is_ok_and(|b| wct_rs::parse(&b).unwrap().triggers.len() == 3));
    // Files there already: nothing written.
    assert!(wct(json!({"archive": r["backup"], "into": p.join("src")})).unwrap_err().contains("is there already"));
    let _ = std::fs::remove_dir_all(&d);
}
