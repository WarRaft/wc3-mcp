use super::*;

#[test]
fn asked_of_the_extension_and_said_when_it_is_not_there() {
    // Its socket gone: the answer says the extension isn't there.
    let gone = std::env::temp_dir().join(format!("wc3-mcp-ui-{}.sock", std::process::id()));
    unsafe { std::env::set_var("WC3_BRIDGE", &gone) };
    let e = call("ui_frames", &json!({})).unwrap().unwrap_err();
    assert!(e.contains("the WC3 extension doesn't answer"), "{e}");
    let e = call("ui_start", &json!({})).unwrap().unwrap_err();
    assert!(e.contains("path"), "{e}");
    assert!(call("ui_nothing", &json!({})).is_none());
    let all = tools();
    let names: Vec<&str> = all.as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["ui_start", "ui_frames", "ui_set", "ui_undo", "ui_shot", "ui_click", "ui_select", "ui_code"]);
}

#[test]
fn the_games_bmp_read_whichever_way_up() {
    let bmp = |h: i32, px: &[u8]| {
        let mut b = vec![0u8; 54];
        b[10..14].copy_from_slice(&54u32.to_le_bytes());
        b[18..22].copy_from_slice(&1i32.to_le_bytes());
        b[22..26].copy_from_slice(&h.to_le_bytes());
        b.extend(px);
        b
    };
    let px = [1, 2, 3, 0, 4, 5, 6, 0];
    assert_eq!(picture(&bmp(-2, &px)).unwrap().into_raw(), [3, 2, 1, 255, 6, 5, 4, 255]);
    assert_eq!(picture(&bmp(2, &px)).unwrap().into_raw(), [6, 5, 4, 255, 3, 2, 1, 255]);
    assert!(picture(&bmp(-3, &px)).is_none());
    assert!(picture(b"BM").is_none());
}
