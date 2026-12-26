use super::*;

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-code-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn run(args: Value) -> Result<Value, String> {
    call("code_check", &args).expect("a tool of this module")
}

/// A project over a game folder whose `Scripts/common.j` lies loose in it.
fn project(dir: &Path) -> PathBuf {
    write(&dir.join("game/Scripts/common.j"), "type unit extends handle\nnative KillUnit takes unit u returns nothing\n");
    write(&dir.join("proj/wc3.bni"), &format!("[project]\ngame={}\n[code]\nsources=.\n", dir.join("game").display()));
    write(&dir.join("proj/a.j"), "function Helper takes integer n returns nothing\nendfunction\n");
    write(&dir.join("proj/b.j"), "function F takes integer x\n    Helper(1, 2)\n    Missing()\n    KillUnit(null)\n    local integer unused\nendfunction\n");
    dir.join("proj")
}

#[test]
fn problems_between_files() {
    let dir = temp("between");
    let proj = project(&dir);
    let r = run(json!({"path": proj})).unwrap();
    // Read: wc3.bni, a.j, b.j and the game's common.j.
    assert_eq!(r["files"], 4, "{r}");
    let got: Vec<(String, u64, String, String)> = r["problems"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| (p["file"].as_str().unwrap().into(), p["line"].as_u64().unwrap(), p["rule"].as_str().unwrap().into(), p["level"].as_str().unwrap().into()))
        .collect();
    assert_eq!(
        got,
        [
            // F (of a parameter: one of none may be ExecuteFunc's): nothing calls it.
            ("b.j".into(), 1, "unused-function".into(), "warning".into()),
            ("b.j".into(), 2, "argument-count".into(), "error".into()),
            ("b.j".into(), 3, "unknown-name".into(), "error".into()),
            ("b.j".into(), 5, "unused-local".into(), "warning".into()),
        ]
    );
    assert_eq!(r["problems"][2]["message"], "the function 'Missing' is declared nowhere");
    // A call as a statement: its line.
    assert_eq!((r["problems"][2]["col"].as_u64(), r["problems"][2]["end_col"].as_u64()), (Some(1), Some(14)));

    // Errors only, one file, a limit; a file of the project finds it too.
    let r = run(json!({"path": proj.join("a.j"), "file": proj.join("b.j"), "errors": true, "limit": 1})).unwrap();
    assert_eq!((r["total"].as_u64(), r["problems"].as_array().unwrap().len()), (Some(2), 1));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_project() {
    let dir = temp("none");
    let e = run(json!({"path": dir})).unwrap_err();
    assert!(e.contains("no wc3.bni"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn natives_with_their_comments() {
    let dir = temp("natives");
    write(&dir.join("game/Scripts/common.j"), "type unit extends handle\n// Kills it at once\nnative KillUnit takes unit u returns nothing\nconstant native GetTriggerUnit takes nothing returns unit\n");
    write(&dir.join("game/Scripts/Blizzard.j"), "globals\n    constant integer bj_MAX_PLAYERS = 12 // players\nendglobals\nfunction KillUnitLater takes unit u, real wait returns nothing\nendfunction\n");
    write(&dir.join("ujapi/Scripts/common.j"), "type unit extends handle\n// UjAPI's\nnative KillUnit takes unit whichUnit returns nothing\n");
    write(&dir.join("proj/wc3.bni"), &format!("[project]\ngame={}\n", dir.join("game").display()));
    let n = |args: Value| call("jass_natives", &args).unwrap().unwrap();

    let r = n(json!({"path": dir.join("proj"), "name": "killunit"}));
    assert_eq!(r["total"], 2, "{r}");
    assert_eq!(r["items"][0], json!({"name": "KillUnit", "kind": "native", "declaration": "native KillUnit takes unit u returns nothing", "script": "common.j", "line": 3, "comment": "Kills it at once"}));
    assert_eq!(r["items"][1]["declaration"], "function KillUnitLater takes unit u, real wait returns nothing");
    let r = n(json!({"path": dir.join("proj"), "kind": "global"}));
    assert_eq!(r["items"], json!([{"name": "bj_MAX_PLAYERS", "kind": "global", "declaration": "constant integer bj_MAX_PLAYERS", "script": "Blizzard.j", "line": 2, "comment": "players"}]));
    let r = n(json!({"path": dir.join("proj"), "comment": "at once"}));
    assert_eq!(r["total"], 1);
    let r = n(json!({"path": dir.join("proj"), "script": "common.j", "kind": "native", "limit": 1, "offset": 1}));
    assert_eq!((r["total"].as_u64(), r["items"][0]["declaration"].as_str()), (Some(2), Some("constant native GetTriggerUnit takes nothing returns unit")));
    // wc3-run's own, in a project that builds for it.
    assert_eq!(n(json!({"path": dir.join("proj"), "name": "ORIGIN_FRAME"}))["total"], 0);
    write(&dir.join("jvm/wc3.bni"), &format!("[project]\ngame={}\n[build]\nscript=jvm\n", dir.join("game").display()));
    let r = n(json!({"path": dir.join("jvm"), "name": "BlzGetOriginFrame"}));
    assert_eq!((r["items"][0]["script"].as_str(), r["items"][0]["kind"].as_str()), (Some("jvm.j"), Some("native")), "{r}");
    assert!(n(json!({"path": dir.join("jvm"), "name": "ORIGIN_FRAME", "script": "jvm.j"}))["total"].as_u64().unwrap() > 5);
    // UjAPI's common.j over the game's.
    let r = n(json!({"game": [dir.join("game"), dir.join("ujapi")], "name": "KillUnit", "kind": "native"}));
    assert_eq!((r["items"][0]["declaration"].as_str(), r["items"][0]["comment"].as_str()), (Some("native KillUnit takes unit whichUnit returns nothing"), Some("UjAPI's")));
    assert!(call("jass_natives", &json!({"path": dir})).unwrap().is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn builds_jass() {
    let dir = temp("build");
    write(&dir.join("src/b.j"), "function main\n    Helper()\nendfunction\n");
    write(&dir.join("src/a.j"), "function Helper\n    integer i = 1\nendfunction\nfunction main\n    Helper()\nendfunction\n");
    let r = call("jass_build", &json!({"dir": dir.join("src")})).unwrap().unwrap();
    assert_eq!(r["built"], true, "{r}");
    assert_eq!(
        r["script"],
        "globals\nendglobals\n\nfunction Helper takes nothing returns nothing\n    local integer i = 1\nendfunction\n\nfunction main takes nothing returns nothing\n    call Helper()\n    call Helper()\nendfunction\n"
    );
    let out = dir.join("war3map.j");
    let r = call("jass_build", &json!({"files": [dir.join("src/a.j")], "to": out})).unwrap().unwrap();
    assert_eq!((r["built"].as_bool(), r["lines"].as_u64()), (Some(true), Some(10)));
    assert!(std::fs::read_to_string(&out).unwrap().contains("call Helper()"));
    // Shorter names: Helper is `a`; main stays.
    let r = call("jass_build", &json!({"files": [dir.join("src/a.j")], "uglify": true})).unwrap().unwrap();
    assert!(r["script"].as_str().unwrap().contains("function a takes nothing returns nothing\n    local integer b = 1\n"), "{r}");
    assert!(r["script"].as_str().unwrap().contains("function main takes nothing returns nothing\n    call a()\n"), "{r}");
    write(&dir.join("bad/c.j"), "constant string S = N()\nfunction N returns string\n    return \"\"\nendfunction\n");
    let r = call("jass_build", &json!({"dir": dir.join("bad")})).unwrap().unwrap();
    assert_eq!(r["built"], false);
    assert_eq!(r["errors"][0]["line"], 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rename_across_the_project() {
    let dir = temp("rename");
    let proj = project(&dir);
    write(&proj.join("c.j"), "function G\n    local integer n = 1\n    Helper(n)\nendfunction\nfunction H\n    local integer n = 2\nendfunction\n");
    let run = |a: Value| call("jass_rename", &a).expect("a tool of this module");
    // A dry run: what would change, nothing written.
    let r = run(json!({"path": proj, "name": "Helper", "new_name": "Assist", "dry_run": true})).unwrap();
    assert_eq!((r["renamed"].as_u64(), r["written"].as_bool()), (Some(3), Some(false)), "{r}");
    assert!(std::fs::read_to_string(proj.join("a.j")).unwrap().contains("function Helper"));
    // Renamed: in every file.
    let r = run(json!({"path": proj, "name": "Helper", "new_name": "Assist"})).unwrap();
    assert_eq!(r["files"].as_array().unwrap().len(), 3, "{r}");
    assert!(std::fs::read_to_string(proj.join("a.j")).unwrap().starts_with("function Assist takes integer n"));
    assert!(std::fs::read_to_string(proj.join("b.j")).unwrap().contains("    Assist(1, 2)\n"));
    assert!(std::fs::read_to_string(proj.join("c.j")).unwrap().contains("    Assist(n)\n"));
    // Two locals named alike: which one, by file and line; the other stays.
    let err = run(json!({"path": proj, "name": "n", "new_name": "count", "file": proj.join("c.j")})).unwrap_err();
    assert!(err.contains("declared 2 times") && err.contains("c.j:2") && err.contains("c.j:6"), "{err}");
    run(json!({"path": proj, "name": "n", "new_name": "count", "file": proj.join("c.j"), "line": 2})).unwrap();
    assert_eq!(
        std::fs::read_to_string(proj.join("c.j")).unwrap(),
        "function G\n    local integer count = 1\n    Assist(count)\nendfunction\nfunction H\n    local integer n = 2\nendfunction\n"
    );
    // Refused, nothing written: a native, a name taken, a name not declared.
    assert_eq!(run(json!({"path": proj, "name": "KillUnit", "new_name": "Kill"})).unwrap_err(), "nothing renamed: `KillUnit` is the game's (common.j): it can't be renamed");
    assert!(run(json!({"path": proj, "name": "Nowhere", "new_name": "Somewhere"})).unwrap_err().starts_with("nothing renamed: nothing named `Nowhere` is declared"));
    let err = run(json!({"path": proj, "name": "G", "new_name": "H"})).unwrap_err();
    assert!(err.starts_with("nothing renamed: `H` is already declared"), "{err}");
    assert!(run(json!({"path": proj, "name": "F", "new_name": "1x"})).unwrap_err().starts_with("nothing renamed:"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rename_inside_a_maps_custom_script() {
    let dir = temp("rename-map");
    write(&dir.join("game/Scripts/common.j"), "type unit extends handle\n");
    // The map: its custom script declares Shared and calls it.
    let src = dir.join("src");
    let custom = wct_rs::CustomText {
        magic: false,
        version: 1,
        comment: vec![],
        header: wct_rs::Code::new(b"function Shared takes nothing returns nothing\nendfunction\n"),
        triggers: vec![wct_rs::Code::new(b"function Trig_A takes nothing returns nothing\n    call Shared()\nendfunction\nfunction InitTrig_A takes nothing returns nothing\nendfunction\n")],
    };
    std::fs::create_dir_all(&src).unwrap();
    std::fs::write(src.join("war3map.wct"), custom.to_bytes().unwrap()).unwrap();
    // World Editor's script made of the triggers beside it: a variable's
    // global, and a copy of the custom script.
    std::fs::write(src.join("war3map.j"), "globals\n    integer udg_Count = 0\nendglobals\nfunction Shared takes nothing returns nothing\nendfunction\nfunction main takes nothing returns nothing\n    set udg_Count = 1\nendfunction\n").unwrap();
    std::fs::write(src.join("war3map.wtg"), b"WTG!").unwrap();
    let map = dir.join("proj/map.w3x");
    std::fs::create_dir_all(map.parent().unwrap()).unwrap();
    crate::mpq::call("mpq_create", &json!({"path": map, "dir": src})).unwrap().unwrap();
    write(&dir.join("proj/wc3.bni"), &format!("[project]\ngame={}\n[map]\nroot=map.w3x\n[code]\nsources=code\n", dir.join("game").display()));
    write(&dir.join("proj/code/b.j"), "function B takes nothing returns nothing\n    call Shared()\nendfunction\n");

    // Only in the map's script: renamed in it alone (a hotfix).
    let r = call("jass_rename", &json!({"path": dir.join("proj"), "name": "udg_Count", "new_name": "udg_Total", "dry_run": true})).unwrap().unwrap();
    assert_eq!(r["renamed"], 2, "{r}");
    assert!(r["files"].as_array().unwrap().iter().all(|f| f["file"] == "map.w3x/war3map.j"), "{r}");
    let err = call("jass_rename", &json!({"path": dir.join("proj"), "name": "InitTrig_A", "new_name": "InitTrig_B"})).unwrap().unwrap_err();
    assert!(err.starts_with("nothing renamed: `InitTrig_A` is what World Editor's script calls for the trigger `A`"), "{err}");
    // Also there: the custom script's is the one meant; its copy in
    // war3map.j, an earlier build's (strict, seeing nothing beside it),
    // stays till the next build makes it anew.
    let r = call("jass_rename", &json!({"path": dir.join("proj"), "name": "Shared", "new_name": "Common"})).unwrap().unwrap();
    assert_eq!(r["renamed"], 3, "{r}");
    assert!(!r["files"].as_array().unwrap().iter().any(|f| f["file"].as_str().is_some_and(|f| f.ends_with("war3map.j"))), "{r}");
    assert!(std::fs::read_to_string(dir.join("proj/code/b.j")).unwrap().contains("call Common()"));
    // The map's custom script, its bytes again, the names changed.
    let bytes = wc3_server::map::bytes(&map.join("war3map.wct")).unwrap();
    let back = wct_rs::parse(&bytes).unwrap();
    assert_eq!(back.header.text(), b"function Common takes nothing returns nothing\nendfunction\n");
    assert_eq!(back.triggers[0].text(), b"function Trig_A takes nothing returns nothing\n    call Common()\nendfunction\nfunction InitTrig_A takes nothing returns nothing\nendfunction\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// A builder of one's own: the files checked as one script glued in the
/// order given, strict JASS over the game's common.j; each problem at its
/// own file and line.
#[test]
fn check_files_as_one_strict_script() {
    let dir = temp("check-strict");
    write(&dir.join("game/Scripts/common.j"), "type unit extends handle\nnative KillUnit takes unit u returns nothing\n");
    write(&dir.join("proj/wc3.bni"), &format!("[project]\ngame={}\n", dir.join("game").display()));
    write(&dir.join("proj/a.j"), "function A takes nothing returns nothing\n    call KillUnit(null)\nendfunction\n");
    write(&dir.join("proj/b.j"), "function B takes nothing returns nothing\n    call A()\n    call Missing()\nendfunction\n");
    let run = |files: &[&str]| call("code_check", &json!({"path": dir.join("proj"), "strict": files})).unwrap().unwrap();
    let r = run(&["a.j", "b.j"]);
    assert_eq!((r["names_checked"].as_bool(), r["total"].as_u64()), (Some(true), Some(1)), "{r}");
    assert_eq!((r["problems"][0]["file"].as_str(), r["problems"][0]["line"].as_u64()), (Some("b.j"), Some(3)), "{r}");
    // The other way round: B calls A above it.
    let r = run(&["b.j", "a.j"]);
    let p = r["problems"].as_array().unwrap();
    assert!(p.iter().any(|p| p["rule"] == "call-before-declaration" && p["file"] == "b.j" && p["line"] == 2 && p["level"] == "error" && p["message"].as_str().unwrap().contains("(a.j:1)")), "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_formatted() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-format-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.j");
    std::fs::write(&file, "function F takes nothing returns nothing\ncall X()\n        call Y()\nendfunction\n").unwrap();
    let r = call("code_format", &json!({"path": file, "dry_run": true})).unwrap().unwrap();
    assert_eq!((r["changed"].clone(), r["lines"][0].clone()), (json!(2), json!({"line": 2, "text": "    call X()"})), "{r}");
    assert!(std::fs::read_to_string(&file).unwrap().contains("\ncall X()"));
    let r = call("code_format", &json!({"path": file, "indent": "\t"})).unwrap().unwrap();
    assert_eq!(r["written"], true, "{r}");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "function F takes nothing returns nothing\n\tcall X()\n\tcall Y()\nendfunction\n");
    assert!(call("code_format", &json!({"path": dir.join("a.txt")})).unwrap().unwrap_err().contains("not JASS"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_fixed_with_the_code_it_goes_with() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-fix-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("wc3.bni"), "[code]\nsources=src\n").unwrap();
    let a = dir.join("src").join("a.j");
    let b = dir.join("src").join("b.j");
    std::fs::write(&a, "function A takes nothing returns nothing\n    if (true) then\n    endif\nendfunction\n").unwrap();
    // main: never unused (another function the fix would remove).
    std::fs::write(&b, "function main takes nothing returns nothing\n    call A()\nendfunction\n").unwrap();
    let r = call("code_fix", &json!({"path": a, "dry_run": true, "exclude": []})).unwrap().unwrap();
    assert_eq!(r["files"].as_array().unwrap().len(), 2, "{r}");
    assert_eq!(r["written"], false);
    assert!(std::fs::read_to_string(&a).unwrap().contains("(true)"));
    let r = call("code_fix", &json!({"path": a, "exclude": []})).unwrap().unwrap();
    assert_eq!(r["written"], true, "{r}");
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "function A\nendfunction\n");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "function main\n    A()\nendfunction\n");
    let _ = std::fs::remove_dir_all(&dir);
}

/// `renames`: all in one reading, or none; what may still say an old name.
#[test]
fn many_names_renamed_at_once() {
    let dir = temp("renames");
    write(&dir.join("wc3.bni"), "[code]\nsources=src\n");
    let (a, b) = (dir.join("src/a.j"), dir.join("src/b.j"));
    write(&a, "integer Count = 0\nfunction x_start takes nothing returns nothing\n    set Count = Count + 1\nendfunction\nfunction Other takes nothing returns nothing\nendfunction\n");
    write(&b, "function main takes nothing returns nothing\n    local string id = \"x\" + I2S(Count)\n    call x_start() call Other()\nendfunction\nfunction Run takes string id returns nothing\n    call ExecuteFunc(id + \"_start\")\n    call ExecuteFunc(\"Other\")\nendfunction\nstring S = \"Other\"\n".replace(") call", ")\n    call").as_str());
    let run = |a: Value| call("jass_rename", &a).unwrap();
    // One can't be: none is.
    let e = run(json!({"path": dir, "renames": [{"name": "Count", "new_name": "Total"}, {"name": "Nope", "new_name": "N"}, {"name": "x_start", "new_name": "Same"}, {"name": "Other", "new_name": "Same"}]})).unwrap_err();
    assert!(e.contains("Nope") && e.contains("both be `Same`") && !e.contains("Total"), "{e}");
    assert!(std::fs::read_to_string(&a).unwrap().contains("Count"));
    let r = run(json!({"path": dir, "renames": [{"name": "Count", "new_name": "udg_TotalCount"}, {"name": "x_start", "new_name": "XStart"}, {"name": "Other", "new_name": "O"}]})).unwrap();
    assert_eq!((r["written"].as_bool(), r["names"].as_array().unwrap().len()), (Some(true), 3), "{r}");
    assert!(std::fs::read_to_string(&a).unwrap().starts_with("integer udg_TotalCount = 0\nfunction XStart takes nothing returns nothing\n    set udg_TotalCount = udg_TotalCount + 1\n"));
    let text = std::fs::read_to_string(&b).unwrap();
    assert!(text.contains("I2S(udg_TotalCount)") && text.contains("call O()") && text.contains("ExecuteFunc(\"O\")") && text.contains("S = \"Other\""), "{text}");
    let w: Vec<&str> = r["warnings"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w.iter().any(|w| w.starts_with("src/b.j:7:") && w.contains("`x_start`")) && w.iter().any(|w| w.contains("\"Other\"")), "{w:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The project's folder, the fixes of one call, the diff; the counts.
#[test]
fn a_project_fixed_by_the_fixes_chosen() {
    let dir = temp("fix-pick");
    write(&dir.join("wc3.bni"), "[code]\nsources=src\n[fix]\nempty-else=0\n");
    let a = dir.join("src/a.j");
    let text = "function main takes nothing returns nothing\n    if (GetRandomInt(0, 1) == 1) then\n        call DoNothing()\n    else\n    endif\nendfunction\n";
    write(&a, text);
    let run = |a: Value| call("code_fix", &a).unwrap();
    let r = run(json!({"path": dir, "only": ["empty-else"], "dry_run": true})).unwrap();
    assert_eq!(r["counts"], json!({"empty-else": 1}), "{r}");
    assert_eq!(r["diff"], "--- src/a.j\n+++ src/a.j\n@@ -2,5 +2,4 @@\n     if (GetRandomInt(0, 1) == 1) then\n         call DoNothing()\n-    else\n     endif\n endfunction", "{r}");
    assert_eq!(std::fs::read_to_string(&a).unwrap(), text);
    let r = run(json!({"path": dir, "exclude": ["style"]})).unwrap();
    assert_eq!(r["counts"], json!({"redundant-parentheses": 1}), "{r}");
    assert!(std::fs::read_to_string(&a).unwrap().contains("    if GetRandomInt(0, 1) == 1 then\n        call DoNothing()\n    else\n"));
    assert!(run(json!({"path": dir, "only": ["nope"]})).unwrap_err().contains("life-405"));
    // Style only when asked: classic JASS's keywords kept by default.
    let r = run(json!({"path": dir, "dry_run": true})).unwrap();
    assert!(r["counts"].get("redundant-call").is_none(), "{r}");
    let r = run(json!({"path": dir, "dry_run": true, "exclude": []})).unwrap();
    assert!(r["counts"].get("redundant-call").is_some(), "{r}");
    let r = call("code_check", &json!({"path": dir, "limit": 0})).unwrap().unwrap();
    assert_eq!((r["shown"].as_u64(), r["problems"].as_array().map(Vec::len)), (Some(0), Some(0)), "{r}");
    assert_eq!(r["by_file"].as_array().unwrap().iter().map(|f| f[1].as_u64().unwrap()).sum::<u64>(), r["total"].as_u64().unwrap(), "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_script_split_when_said_so() {
    let dir = temp("split");
    let file = dir.join("war3map.j");
    write(&file, "function s__K__allocate takes nothing returns nothing\nendfunction\n");
    let r = call("jass_split", &json!({"path": file})).unwrap().unwrap();
    assert_eq!((r["written"].as_bool(), r["files"][0]["path"].as_str()), (Some(false), Some("structs/K.j")), "{r}");
    assert!(!dir.join("war3map").exists());
    call("jass_split", &json!({"path": file, "write": true})).unwrap().unwrap();
    assert!(file.exists() && dir.join("war3map/structs/K.j").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// Renamed at once: a name another renames away is free (a chain, a swap).
#[test]
fn chains_and_swaps_in_one_call() {
    let dir = temp("rename-chain");
    write(&dir.join("wc3.bni"), "[code]\nsources=src\n");
    let a = dir.join("src/a.j");
    write(&a, "function A takes nothing returns nothing\nendfunction\nfunction B takes nothing returns nothing\nendfunction\nfunction X takes nothing returns nothing\nendfunction\nfunction Y takes nothing returns nothing\nendfunction\nfunction main takes nothing returns nothing\n    call A()\n    call B()\n    call X()\n    call Y()\nendfunction\n");
    let run = |a: Value| call("jass_rename", &a).unwrap();
    // Alone, A → B clashes.
    assert!(run(json!({"path": dir, "name": "A", "new_name": "B"})).unwrap_err().contains("already declared"));
    run(json!({"path": dir, "renames": [{"name": "A", "new_name": "B"}, {"name": "B", "new_name": "C"}, {"name": "X", "new_name": "Y"}, {"name": "Y", "new_name": "X"}]})).unwrap();
    let text = std::fs::read_to_string(&a).unwrap();
    assert!(text.contains("function B takes") && text.contains("function C takes") && text.contains("    call B()\n    call C()\n    call Y()\n    call X()\n"), "{text}");
    assert!(text.find("function B").unwrap() < text.find("function C").unwrap() && text.find("function Y").unwrap() < text.find("function X").unwrap());
    // Two made one still refused.
    assert!(run(json!({"path": dir, "renames": [{"name": "B", "new_name": "Q"}, {"name": "C", "new_name": "Q"}]})).unwrap_err().contains("both be `Q`"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// A function with its comment and a global moved between files; one in
/// a library stays; the file's line endings kept.
#[test]
fn symbols_moved_between_files() {
    let dir = temp("move");
    write(&dir.join("wc3.bni"), "[code]\nsources=src\n");
    let (a, b, c) = (dir.join("src/a.j"), dir.join("src/b.j"), dir.join("src/new/c.j"));
    write(&a, "globals\n    integer X = 1\n    integer Y = 2\nendglobals\n// Doubles.\nfunction F takes integer i returns integer\n    return i * 2\nendfunction\nlibrary L\n    function Inner takes nothing returns nothing\n    endfunction\nendlibrary\nfunction main takes nothing returns nothing\n    call F(X + Y)\nendfunction\n");
    write(&b, "globals\r\n    integer Z = 0\r\nendglobals\r\nfunction G takes nothing returns nothing\r\nendfunction\r\n");
    let run = |a: Value| call("code_move", &a).unwrap();
    let r = run(json!({"path": dir, "name": "F", "to": "src/b.j", "dry_run": true})).unwrap();
    assert!(r["diff"].as_str().unwrap().contains("-// Doubles."), "{r}");
    assert!(std::fs::read_to_string(&a).unwrap().contains("function F"));
    run(json!({"path": dir, "name": "F", "to": "src/b.j"})).unwrap();
    run(json!({"path": dir, "name": "X", "to": "src/b.j"})).unwrap();
    let r = run(json!({"path": dir, "name": "Y", "to": "src/new/c.j"})).unwrap();
    assert_eq!(r["made"], true);
    assert_eq!(std::fs::read_to_string(&a).unwrap(), "globals\nendglobals\nlibrary L\n    function Inner takes nothing returns nothing\n    endfunction\nendlibrary\nfunction main takes nothing returns nothing\n    call F(X + Y)\nendfunction\n");
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "globals\r\n    integer Z = 0\r\n    integer X = 1\r\nendglobals\r\nfunction G takes nothing returns nothing\r\nendfunction\r\n\r\n// Doubles.\r\nfunction F takes integer i returns integer\r\n    return i * 2\r\nendfunction\r\n");
    assert_eq!(std::fs::read_to_string(&c).unwrap(), "globals\n    integer Y = 2\nendglobals\n");
    assert!(run(json!({"path": dir, "name": "Inner", "to": "src/b.j"})).unwrap_err().contains("in L"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// The functions the code calls and nothing declares, as natives.
#[test]
fn natives_of_what_nothing_declares() {
    let dir = temp("natives-of-calls");
    // (Names are checked where the game's common.j is seen.)
    write(&dir.join("game/Scripts/common.j"), "native I2S takes integer i returns string\n");
    write(&dir.join("wc3.bni"), &format!("[project]\ngame={}\n[code]\nsources=src\n", dir.join("game").display()));
    write(&dir.join("src/a.j"), "function F takes nothing returns boolean\n    local integer i = ReadMemory(8)\n    call WriteMemory(i, 1.5)\n    return IsOn(i)\nendfunction\n");
    write(&dir.join("src/b.j"), "function G takes nothing returns nothing\n    call Poke(ReadMemory(4))\nendfunction\n");
    let r = call("code_natives", &json!({"path": dir})).unwrap().unwrap();
    let text = r["text"].as_str().unwrap();
    assert!(text.contains("native IsOn takes integer a1 returns boolean\n"), "{text}");
    assert!(text.contains("native Poke takes integer a1 returns nothing // argument 1 not told: integer\n"), "{text}");
    assert!(text.contains("native ReadMemory takes integer a1 returns integer\n"), "{text}");
    assert!(text.contains("native WriteMemory takes integer a1, real a2 returns nothing\n"), "{text}");
    let r = call("code_natives", &json!({"path": dir, "to": "src/natives.j"})).unwrap().unwrap();
    assert_eq!(r["written"], "src/natives.j");
    // Read with the rest: nothing unknown left.
    assert_eq!(call("code_natives", &json!({"path": dir})).unwrap().unwrap()["total"], 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A library cut out: who uses it first; then out, its name out of the
/// others' requires, what's still used declared again.
#[test]
fn a_library_cut_out() {
    let dir = temp("cut");
    write(&dir.join("wc3.bni"), "[code]\nsources=src\n");
    write(&dir.join("src/mem.j"), "library Mem\n    globals\n        integer Base = 0\n        private integer secret = 1\n    endglobals\n    function Read takes integer a returns integer\n        return a + secret\n    endfunction\n    public function Write takes integer a, integer v returns nothing\n    endfunction\n    function Unused takes nothing returns nothing\n    endfunction\nendlibrary\n");
    write(&dir.join("src/use.j"), "library Use requires Mem, optional Other initializer I\n    private function I takes nothing returns nothing\n        call Mem_Write(Read(Base), 1)\n        call ExecuteFunc(\"Unused\")\n    endfunction\nendlibrary\n");
    let run = |a: Value| call("code_cut", &a).unwrap().unwrap();
    let r = run(json!({"path": dir, "library": "Mem"}));
    let names: Vec<&str> = r["used_outside"].as_array().unwrap().iter().map(|u| u["name"].as_str().unwrap()).collect();
    // ExecuteFunc("Unused") calls it: used.
    assert_eq!(names, ["Base", "Read", "Mem_Write", "Unused"], "{r}");
    assert_eq!(r["required_by"], json!(["src/use.j:1"]));
    assert!(r["strings"][0].as_str().unwrap().contains("\"Unused\""), "{r}");
    let r = run(json!({"path": dir, "library": "Mem", "write": true, "stubs": "natives"}));
    assert_eq!(r["stubs"], "src/Mem_stubs.j");
    assert_eq!(std::fs::read_to_string(dir.join("src/mem.j")).unwrap(), "");
    assert!(std::fs::read_to_string(dir.join("src/use.j")).unwrap().starts_with("library Use requires optional Other initializer I\n"));
    assert_eq!(std::fs::read_to_string(dir.join("src/Mem_stubs.j")).unwrap(), "// What's left of the library Mem (code_cut): still used, declared again.\nglobals\n    integer Base = 0\nendglobals\nnative Read takes integer a returns integer\nnative Mem_Write takes integer a, integer v returns nothing\nnative Unused takes nothing returns nothing\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn comments_lost_counted_by_their_words() {
    let before = "// a\nfunction F takes nothing returns nothing\n    // b\n    // b\nendfunction\n";
    let after = "function F takes nothing returns nothing\n        //  a\n    // b\nendfunction\n";
    assert_eq!(super::lost_comments(before, after), vec!["// b"]);
    assert!(super::lost_comments(after, before).is_empty());
}

#[test]
fn lines_extracted_by_the_tool() {
    let dir = temp("extract");
    std::fs::write(dir.join("wc3.bni"), "[code]\nsources=.\n").unwrap();
    std::fs::write(dir.join("a.j"), "function Up takes integer n returns integer\n    local integer r = n\n    set r = r * 2\n    set r = r + 1\n    return r\nendfunction\n").unwrap();
    let r = call("code_extract", &json!({"path": dir, "file": "a.j", "first": 3, "last": 4, "dry_run": true})).unwrap().unwrap();
    assert_eq!((r["name"].as_str(), r["returns"].as_str(), r["params"].clone()), (Some("UpPart"), Some("integer"), json!(["r"])), "{r}");
    assert!(r["diff"].as_str().unwrap().contains("+    set r = UpPart(r)"), "{r}");
    let r = call("code_extract", &json!({"path": dir, "file": "a.j", "first": 3, "last": 4, "name": "Grow"})).unwrap().unwrap();
    assert_eq!(r["written"], true);
    assert!(std::fs::read_to_string(dir.join("a.j")).unwrap().starts_with("function Grow takes integer r returns integer\n"));
    let e = call("code_extract", &json!({"path": dir, "file": "a.j", "first": 10, "last": 10, "name": "X"})).unwrap().unwrap_err();
    assert!(e.contains("return"), "{e}");
}

#[test]
fn an_expression_made_a_local_and_inlined_back_by_the_tools() {
    let dir = temp("extract-local");
    std::fs::write(dir.join("wc3.bni"), "[code]\nsources=.\n").unwrap();
    let src = "function Area takes integer w, integer h returns integer\n    return w * h + 1\nendfunction\n";
    std::fs::write(dir.join("a.j"), src).unwrap();
    let r = call("code_extract_local", &json!({"path": dir, "file": "a.j", "line": 2, "column": 12, "end_column": 17, "dry_run": true})).unwrap().unwrap();
    assert_eq!((r["name"].as_str(), r["type"].as_str()), (Some("value"), Some("integer")), "{r}");
    assert!(r["diff"].as_str().unwrap().contains("+    set value = w * h"), "{r}");
    call("code_extract_local", &json!({"path": dir, "file": "a.j", "line": 2, "column": 12, "end_column": 17, "name": "area"})).unwrap().unwrap();
    let after = std::fs::read_to_string(dir.join("a.j")).unwrap();
    assert_eq!(after, "function Area takes integer w, integer h returns integer\n    local integer area\n    set area = w * h\n    return area + 1\nendfunction\n");
    let r = call("code_inline", &json!({"path": dir, "file": "a.j", "line": 4, "column": 12})).unwrap().unwrap();
    assert_eq!((r["kind"].as_str(), r["count"].as_u64()), (Some("local"), Some(1)), "{r}");
    assert_eq!(std::fs::read_to_string(dir.join("a.j")).unwrap(), src);
}

/// The script a root has, made anew by a build: its problems not said, as
/// in the editor. Nothing to make one of: the map's code.
#[test]
fn an_old_script_of_a_root() {
    let dir = temp("old-script");
    let proj = project(&dir);
    std::fs::remove_file(proj.join("a.j")).unwrap();
    std::fs::remove_file(proj.join("b.j")).unwrap();
    let game = dir.join("game");
    write(&proj.join("wc3.bni"), &format!("[project]\ngame={}\n[map]\nroot=root\n[code]\nsources=src\n", game.display()));
    write(&proj.join("root/war3map.j"), "function main takes nothing returns nothing\n    call Missing()\nendfunction\n");
    let alone = run(json!({"path": proj})).unwrap();
    assert_eq!((alone["by_file"][0][0].as_str(), alone["left_out"].as_array().unwrap().len()), (Some("root/war3map.j"), 0), "{alone}");
    write(&proj.join("src/a.j"), "function F takes nothing returns nothing\nendfunction\n");
    let r = run(json!({"path": proj})).unwrap();
    assert!(r["by_file"].as_array().unwrap().iter().all(|f| f[0] != "root/war3map.j"), "{r}");
    assert_eq!(r["left_out"][0][0], "root/war3map.j", "{r}");
    // The code gone: the map's again.
    std::fs::remove_file(proj.join("src/a.j")).unwrap();
    let r = run(json!({"path": proj})).unwrap();
    assert!(r["by_file"].as_array().unwrap().iter().any(|f| f[0] == "root/war3map.j"), "{r}");
}
