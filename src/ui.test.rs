use super::*;

#[test]
fn asked_of_the_extension_and_said_when_it_is_not_there() {
    // Its socket gone: the answer says the extension isn't there.
    let gone = std::env::temp_dir().join(format!("wc3-mcp-ui-{}.sock", std::process::id()));
    unsafe { std::env::set_var("WC3_BRIDGE", &gone) };
    let e = call("ui_frames", &json!({})).unwrap().unwrap_err();
    assert!(e.contains("the WC3 extension doesn't answer"), "{e}");
    let e = call("ui_start", &json!({})).unwrap().unwrap_err();
    assert!(e.contains("project"), "{e}");
    assert!(call("ui_nothing", &json!({})).is_none());
    let all = tools();
    let names: Vec<&str> = all.as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["ui_start", "ui_frames", "ui_set", "ui_select", "ui_code"]);
}
