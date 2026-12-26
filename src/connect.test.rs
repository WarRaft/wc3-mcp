use super::*;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("wc3-mcp-connect-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn mcp_json_made_added_to_and_kept() {
    let dir = scratch("json");
    assert!(mcp_json(&dir).unwrap());
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(doc["mcpServers"]["wc3"]["args"], json!(["mcp"]));
    assert!(doc["mcpServers"]["wc3"]["command"].as_str().unwrap().starts_with("${"));
    // Theirs kept, ours added once.
    std::fs::write(dir.join(".mcp.json"), r#"{"mcpServers": {"other": {"command": "x"}}}"#).unwrap();
    assert!(mcp_json(&dir).unwrap());
    assert!(!mcp_json(&dir).unwrap());
    let doc: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(".mcp.json")).unwrap()).unwrap();
    assert_eq!(doc["mcpServers"]["other"]["command"], "x");
    // Not JSON: refused, untouched.
    std::fs::write(dir.join(".mcp.json"), "{oops").unwrap();
    assert!(mcp_json(&dir).is_err());
    assert_eq!(std::fs::read_to_string(dir.join(".mcp.json")).unwrap(), "{oops");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn install_copies_only_what_differs() {
    let dir = scratch("install");
    let from = dir.join("from");
    std::fs::write(&from, b"one").unwrap();
    let to = dir.join("bin").join(NAME);
    assert!(install_from(&from, &to).unwrap());
    assert!(!install_from(&from, &to).unwrap());
    std::fs::write(&from, b"two").unwrap();
    assert!(install_from(&from, &to).unwrap());
    assert_eq!(std::fs::read(&to).unwrap(), b"two");
    assert!(!install_from(&to, &to).unwrap());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_extensions_binaries_are_wc3() {
    // The extension ships `bin/wc3-<system>`: copied as `wc3` all the same.
    for stem in ["wc3", "wc3-macos", "wc3-linux", "wc3-windows"] {
        assert!(is_wc3(stem), "{stem}");
    }
    for stem in ["wc3-mcp", "connect-abc123", "wc3x"] {
        assert!(!is_wc3(stem), "{stem}");
    }
}

#[test]
fn ujapi_goes_with_the_copy() {
    let dir = scratch("ujapi");
    let (from, to) = (dir.join("ext/ujapi"), dir.join("home/ujapi"));
    // None with it: nothing made.
    install_ujapi(&from, &to).unwrap();
    assert!(!to.exists());
    std::fs::create_dir_all(from.join("Modules")).unwrap();
    for name in UJAPI {
        std::fs::write(from.join(name), name).unwrap();
    }
    std::fs::write(from.join("Modules/FastMenu.dll"), "x").unwrap();
    install_ujapi(&from, &to).unwrap();
    std::fs::write(from.join("UjAPI.mpq"), "newer").unwrap();
    install_ujapi(&from, &to).unwrap();
    assert_eq!(std::fs::read(to.join("UjAPI.mpq")).unwrap(), b"newer");
    assert!(to.join("Modules/AngelScript.dll").is_file() && !to.join("Modules/FastMenu.dll").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

/// For every folder: by Claude Code's own command, once; without it, the
/// command to run by hand.
#[cfg(unix)]
#[test]
fn the_server_for_every_folder() {
    use std::os::unix::fs::PermissionsExt;
    let dir = std::env::temp_dir().join(format!("wc3-mcp-everywhere-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let claude = dir.join("claude");
    std::fs::write(&claude, "#!/bin/sh\ncd \"$(dirname \"$0\")\"\nif [ \"$2\" = get ]; then test -f added; else echo \"$@\" > added; fi\n").unwrap();
    std::fs::set_permissions(&claude, std::fs::Permissions::from_mode(0o755)).unwrap();
    let wc3 = Path::new("/h/.wc3/bin/wc3");
    assert_eq!(everywhere_by(Some(&claude), wc3).unwrap(), "made");
    assert_eq!(std::fs::read_to_string(dir.join("added")).unwrap(), "mcp add --scope user wc3 -- /h/.wc3/bin/wc3 mcp\n");
    assert_eq!(everywhere_by(Some(&claude), wc3).unwrap(), "kept");
    assert_eq!(everywhere_by(None, wc3).unwrap(), "by hand: claude mcp add --scope user wc3 -- \"/h/.wc3/bin/wc3\" mcp");
    std::fs::remove_dir_all(&dir).unwrap();
}
