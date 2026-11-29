use super::*;

#[test]
fn text_written_and_read() {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-wai-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("game/UI")).unwrap();
    std::fs::write(dir.join("game/UI/TriggerData.txt"), "[TriggerConditions]\nOperatorCompareInteger=0,integer,ComparisonOperator,integer\n").unwrap();
    std::fs::write(dir.join("game/UI/AIEditorData.txt"), "[AIFunctions]\nGetGold=1,0,integer\n").unwrap();
    let skills = "skills=AOmi, AOmi, AOmi, AOmi, AOmi, AOmi, AOmi, AOmi, AOmi, AOmi\n".repeat(9);
    let text = format!("[wai]\nversion=2\nname=\"Tiny\"\nrace=2\noptions=0x00000000\nworkers=opeo, opeo, ogre, ogre\nheroes=Obla, none, none\nhero_orders=100, 0, 0, 0, 0, 0\n{skills}repeat_waves=1\nminimum_forces=1\ninitial_delay=0\ngame_options=0x00000002\ngame_speed=3\nmap=\"\"\n\n[condition]\nindex=0\nname=\"Rich\"\ntest=OperatorCompareInteger(GetGold(), OperatorGreaterEq, \"500\")\n");
    let path = dir.join("a.wai");
    let r = call("wai_write", &json!({"path": path, "text": text})).unwrap().unwrap();
    assert_eq!((r["name"].as_str(), r["conditions"].as_u64()), (Some("Tiny"), Some(1)), "{r}");
    let back = call("wai_text", &json!({"path": path, "game": [dir.join("game")]})).unwrap().unwrap();
    assert_eq!(back.as_str().unwrap(), text);
    assert!(call("wai_text", &json!({"path": path, "game": []})).unwrap().unwrap_err().contains("AIEditorData.txt"));
    assert!(call("wai_write", &json!({"path": path, "text": "[wai]\nrace=x\n"})).unwrap().unwrap_err().contains("nothing written"));
    let _ = std::fs::remove_dir_all(&dir);
}
