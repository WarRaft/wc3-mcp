use super::*;

#[test]
fn a_scenarios_steps_as_the_game_takes_them() {
    let s = steps("// a look\n3s shot\n1500ms click 0.5 1\n\n4s key F10\n4.5s chord Ctrl 1\n5s wheel 0.5 0.5 -2\n6s type -test  me\n7s shot the end\n").unwrap();
    assert_eq!(s[0].said, "1500ms click 0.5 1", "by time");
    assert_eq!(
        script(&s, Path::new("/t")),
        "+1500ms:click 0.50000 1.00000;+3000ms:shot /t/shot-1.bmp;+4000ms:key 79;+4500ms:chord 11 31;+5000ms:wheel 0.50000 0.50000 -240;+6000ms:type -test me;+7000ms:shot /t/the end.bmp".replace("/t/", &format!("{}", Path::new("/t").join("").display()))
    );
    let e = steps("shot\n5 shot\n5s click 400 300\n5s fly\n5s key F13\n1s shot a\n2s shot A\n").unwrap_err();
    for (line, why) in [(1, "a step is"), (2, "when is"), (3, "a part of the picture"), (4, "no \"fly\""), (5, "no key")] {
        assert!(e.lines().any(|l| l.starts_with(&format!("line {line}: ")) && l.contains(why)), "{line}: {e}");
    }
    assert!(e.contains("two shots named A"), "{e}");
    let s = steps("2s state\n1s shot\n").unwrap();
    assert_eq!((script(&s, Path::new("t")).matches("ms:").count(), &s[1].what), (1, &What::State));
    assert!(steps("1s state\n2s shot\n").unwrap_err().contains("the last step"));
    assert!(steps("// nothing\n").unwrap_err().starts_with("no steps"));
}

#[test]
fn nothing_run_without_a_map_or_the_game() {
    let r = |a: Value| call("game_play", &a).unwrap().unwrap_err();
    assert!(r(json!({"steps": "1s shot"})).contains("give what to play"));
    assert!(r(json!({"steps": "1s shot", "map": "/no/such.w3x"})).contains("no such map"));
    let dir = std::env::temp_dir().join(format!("wc3-mcp-play-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let map = dir.join("m.w3x");
    std::fs::write(&map, b"x").unwrap();
    assert!(r(json!({"steps": "1s shot", "map": map, "game": dir})).contains("1.26a"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_logs_problems_once_each() {
    let log = "[x INFO wc3_run] a\n[x WARN  wc3_run] no file b\n[y WARN  wc3_run] no file b\n[z ERROR wc3_run] c\n";
    assert_eq!(problems(log), ["WARN  wc3_run] no file b", "ERROR wc3_run] c"]);
}
