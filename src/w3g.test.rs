use super::*;

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("a tool of this module")
}

const TEXT: &str = "[w3g]\nproduct=W3XP\nversion=26\nbuild=6059\nflags=0x0000\nlength=100\nunknown=0x00000110\ngame=\"Local Game\"\nprivate=\"\"\nplayers=12\ntype=0x00000009\nlanguage=0x00000000\nseed=0x00000001\nselect_mode=0x00\nstart_spots=2\n\n[settings]\nspeed=2\nvisibility=0x38\nteams=0x00\noptions=0x00\nunknown=0x00\nwidth=62\nheight=62\nchecksum=0x00000000\nmap=\"Maps\\Melee\\(2)Harrow.w3m\"\ncreator=\"Host\"\nhash=\n\n[player]\nid=1\nname=\"Host\"\nextra=00\n\n[game]\nturn=100\nchecksum=0x12345678\n";

#[test]
fn text_write() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-w3g-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("LastReplay.w3g");
    let w = run("w3g_write", json!({"path": path, "text": TEXT})).unwrap();
    assert_eq!((w["players"].clone(), w["turns"].clone()), (json!(1), json!(1)));
    let text = run("w3g_text", json!({"path": path})).unwrap().as_str().unwrap().to_string();
    assert_eq!(text, TEXT);
    let edited = text.replace("game=\"Local Game\"", "game=\"Edited\"");
    run("w3g_write", json!({"path": path, "text": edited})).unwrap();
    assert_eq!(w3g_rs::parse(&std::fs::read(&path).unwrap()).unwrap().game, "Edited");
    let err = run("w3g_write", json!({"path": path, "text": TEXT.replace("turn=100", "turn=x")})).unwrap_err();
    assert!(err.contains("a whole number"), "{err}");
}
