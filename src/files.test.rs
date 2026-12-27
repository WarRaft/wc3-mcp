use super::*;

fn run(name: &str, args: Value) -> Result<Value, String> {
    call(name, &args).expect("a files tool")
}

/// A game folder (a model as .mdl, an icon, a sound) and a map folder
/// over it (its own icon, a script and a sound naming files).
fn setup(name: &str) -> (std::path::PathBuf, Value) {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-files-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let (game, map) = (dir.join("game"), dir.join("map"));
    for d in ["Units/Human/Footman", "ReplaceableTextures/CommandButtons", "Sound"] {
        std::fs::create_dir_all(game.join(d)).unwrap();
    }
    std::fs::create_dir_all(map.join("war3mapImported")).unwrap();
    std::fs::write(game.join("Units/Human/Footman/Footman.mdl"), "Version { }\n").unwrap();
    std::fs::write(game.join("ReplaceableTextures/CommandButtons/BTNFootman.blp"), b"BLP1game").unwrap();
    std::fs::write(game.join("Sound/Hit.wav"), b"RIFF").unwrap();
    std::fs::write(map.join("war3mapImported/Mine.tga"), b"tga").unwrap();
    std::fs::create_dir_all(map.join("ReplaceableTextures/CommandButtons")).unwrap();
    std::fs::write(map.join("ReplaceableTextures/CommandButtons/BTNFootman.blp"), b"BLP1map").unwrap();
    std::fs::write(
        map.join("war3map.j"),
        "function main takes nothing returns nothing\n    call AddSpecialEffect(\"Units\\\\Human\\\\Footman\\\\Footman.mdx\", 0, 0)\n    call AddSpecialEffect(\"war3mapImported\\\\Gone.mdx\", 0, 0) // \"Not\\\\This.mdx\"\n    call SetMapMusic(\"war3mapImported\\\\Mine.blp;Music\\\\Lost.mp3\", true, 0)\nendfunction\n",
    )
    .unwrap();
    let layers = json!({"game": [game], "roots": [map]});
    (dir, layers)
}

fn with(layers: &Value, extra: Value) -> Value {
    let mut o = layers.as_object().unwrap().clone();
    o.extend(extra.as_object().unwrap().clone());
    Value::Object(o)
}

#[test]
fn a_file_through_the_layers() {
    let (dir, layers) = setup("read");
    // The map's over the game's.
    let r = run("game_read", with(&layers, json!({"name": "ReplaceableTextures\\CommandButtons\\BTNFootman.blp"}))).unwrap();
    assert_eq!(r["text"], "BLP1map", "{r}");
    assert!(r["from"]["file"].as_str().unwrap().contains("map"), "{r}");
    // A model as the game looks it up: .mdx asked, .mdl there.
    let r = run("game_read", with(&layers, json!({"name": "Units\\Human\\Footman\\Footman.mdx", "kind": "model"}))).unwrap();
    assert_eq!((r["name"].as_str(), r["text"].as_str()), (Some("Units\\Human\\Footman\\Footman.mdl"), Some("Version { }\n")), "{r}");
    assert!(run("game_read", with(&layers, json!({"name": "Units\\Human\\Footman\\Footman.mdx"}))).unwrap_err().contains("no Units"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn files_found_and_names_by_a_mask() {
    let (dir, layers) = setup("find");
    let r = run("game_find", with(&layers, json!({"names": ["Sound\\Hit", "Sound\\Miss.wav"], "kind": "sound"}))).unwrap();
    assert_eq!((r["files"][0]["name"].as_str(), r["files"][1]["found"].as_bool()), (Some("Sound\\Hit.wav"), Some(false)), "{r}");
    let r = run("game_find", with(&layers, json!({"mask": "*footman*"}))).unwrap();
    assert_eq!(r["total"], 2, "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_on_disk_as_a_path() {
    let (dir, layers) = setup("path");
    let at = |f: &str| with(&layers, json!({"file": dir.join(f), "kind": "texture"}));
    assert_eq!(run("game_path", at("map/war3mapImported/Mine.tga")).unwrap()["path"], "war3mapImported\\Mine.tga");
    assert!(run("game_path", at("map/war3map.j")).unwrap_err().contains("isn't a texture"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_paths_a_map_names_that_nothing_has() {
    let (dir, layers) = setup("missing");
    let mut masked = layers.clone();
    masked["mask"] = json!("WAR3MAP*.J");
    assert_eq!(run("game_find", masked).unwrap()["names"], json!(["war3map.j"]), "a mask, any case");
    let r = run("game_missing", layers.clone()).unwrap();
    let paths: Vec<&str> = r["missing"].as_array().unwrap().iter().map(|m| m["path"].as_str().unwrap()).collect();
    // Footman.mdx is the game's .mdl, Mine.blp the map's .tga; a comment's isn't a path.
    assert_eq!(paths, ["war3mapImported\\Gone.mdx", "Music\\Lost.mp3"], "{r}");
    assert_eq!(r["missing"][0]["at"], "war3map.j:3", "{r}");
    let _ = std::fs::remove_dir_all(&dir);
}
