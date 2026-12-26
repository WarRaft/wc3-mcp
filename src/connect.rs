//! An AI agent finding the server: `wc3` copied to a place of its own that
//! no update moves (`~/.wc3/bin/wc3`, [`install`]: the extension's folder
//! has its version in its name), and a project's `.mcp.json` naming it
//! ([`mcp_json`]: `project_new`, VS Code's New Project, `wc3 install
//! <project>`), so Claude Code and its kin see `wc3 mcp` in the project
//! without being told.
//!
//! `.mcp.json` names the program by `${HOME}` (`${USERPROFILE}` on
//! Windows), which Claude Code expands: the same file serves everyone's
//! machine of a system.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// The program's name in its place.
const NAME: &str = if cfg!(windows) { "wc3.exe" } else { "wc3" };

/// The home folder's variable `.mcp.json` names it by.
const HOME: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };

/// `~/.wc3/bin/wc3` (`wc3.exe`): where `wc3` stays between updates.
pub fn stable() -> Option<PathBuf> {
    std::env::var_os(HOME).map(|h| PathBuf::from(h).join(".wc3").join("bin").join(NAME))
}

/// `.mcp.json`'s command: [`stable`] by the home folder's variable.
pub fn command() -> String {
    format!("${{{HOME}}}/.wc3/bin/{NAME}")
}

/// The names `wc3` goes by: its own, and the extension's for each system
/// (`bin/wc3-macos`, `wc3-linux`, `wc3-windows.exe`).
const NAMES: [&str; 4] = ["wc3", "wc3-macos", "wc3-linux", "wc3-windows"];

/// This program copied to [`stable`] when the copy there differs (or
/// isn't); its path. A running copy (Windows keeps it) is moved aside
/// first (`wc3.old.exe`), the new one put in place whole (written beside,
/// then renamed). Only `wc3` itself ([`NAMES`]): another program
/// (`wc3-mcp`, a test) is no `wc3 mcp`, `None`.
pub fn install() -> Result<Option<PathBuf>, String> {
    let me = std::env::current_exe().map_err(|e| format!("this program's path: {e}"))?;
    if !me.file_stem().and_then(|s| s.to_str()).is_some_and(is_wc3) {
        return Ok(None);
    }
    let to = stable().ok_or_else(|| format!("no home folder (${HOME})"))?;
    install_from(&me, &to)?;
    if let (Some(bin), Some(there)) = (me.parent().and_then(Path::parent), to.parent().and_then(Path::parent)) {
        install_ujapi(&bin.join("ujapi"), &there.join("ujapi"))?;
    }
    Ok(Some(to))
}

/// What of UjAPI `[test] ujapi=1` needs (`wc3_server::test_map`).
const UJAPI: [&str; 3] = ["UjAPI.dll", "UjAPI.mpq", "Modules/AngelScript.dll"];

/// The extension's UjAPI (`ujapi/` beside its `bin/`) copied beside the
/// copy's `bin/` too, what differs of it: its natives and Test Map with it
/// work from there as from the extension. Nothing when it isn't there.
pub(crate) fn install_ujapi(from: &Path, to: &Path) -> Result<(), String> {
    if !from.join(UJAPI[0]).is_file() || same_file(from, to) {
        return Ok(());
    }
    for name in UJAPI {
        let Ok(bytes) = std::fs::read(from.join(name)) else { continue };
        let at = to.join(name);
        if std::fs::read(&at).is_ok_and(|was| was == bytes) {
            continue;
        }
        let dir = at.parent().ok_or("no folder")?;
        std::fs::create_dir_all(dir).map_err(|e| format!("making {}: {e}", dir.display()))?;
        // Written beside, then in its place whole.
        let new = at.with_extension("new");
        std::fs::write(&new, &bytes).and_then(|_| std::fs::rename(&new, &at)).map_err(|e| format!("writing {}: {e}", at.display()))?;
    }
    Ok(())
}

/// What an agent's user does after `.mcp.json` is made: a session reads
/// it only as it starts.
pub const NEXT: &str = "an AI agent sees the server wc3 only in a session started after this: restart it in the project's folder (Claude Code: run `claude` there) and approve the server wc3 when it asks";

/// Whether a program of this name (without its extension) is `wc3`.
pub(crate) fn is_wc3(stem: &str) -> bool {
    NAMES.contains(&stem)
}

/// [`install`] of `from` to `to`: whether it copied.
pub(crate) fn install_from(from: &Path, to: &Path) -> Result<bool, String> {
    if same_file(from, to) {
        return Ok(false);
    }
    let io = |what: &str, p: &Path, e: std::io::Error| format!("{what} {}: {e}", p.display());
    let bytes = std::fs::read(from).map_err(|e| io("reading", from, e))?;
    if std::fs::read(to).is_ok_and(|was| was == bytes) {
        return Ok(false);
    }
    let dir = to.parent().ok_or("no folder")?;
    std::fs::create_dir_all(dir).map_err(|e| io("making", dir, e))?;
    let new = dir.join(format!("{NAME}.new"));
    std::fs::write(&new, &bytes).map_err(|e| io("writing", &new, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&new, std::fs::Permissions::from_mode(0o755)).map_err(|e| io("making runnable", &new, e))?;
    }
    if cfg!(windows) && to.exists() {
        let old = dir.join(format!("{}.old.exe", NAME.trim_end_matches(".exe")));
        let _ = std::fs::remove_file(&old);
        std::fs::rename(to, &old).map_err(|e| io("moving aside", to, e))?;
    }
    std::fs::rename(&new, to).map_err(|e| io("putting in place", to, e))?;
    Ok(true)
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// `project`'s `.mcp.json` names `wc3 mcp` (server `wc3`): made, or the
/// server added to the ones it has (theirs kept; one named `wc3` already
/// left as it is). Whether it changed; a file that isn't JSON is refused,
/// never written over.
pub fn mcp_json(project: &Path) -> Result<bool, String> {
    let file = project.join(".mcp.json");
    let mut doc: Value = match std::fs::read_to_string(&file) {
        Ok(text) if !text.trim().is_empty() => {
            serde_json::from_str(&text).map_err(|e| format!("{} isn't JSON ({e}): left as it is", file.display()))?
        }
        _ => json!({}),
    };
    let Some(root) = doc.as_object_mut() else {
        return Err(format!("{} isn't a JSON object: left as it is", file.display()));
    };
    let servers = root.entry("mcpServers").or_insert_with(|| json!({}));
    let Some(servers) = servers.as_object_mut() else {
        return Err(format!("{}'s mcpServers isn't an object: left as it is", file.display()));
    };
    if servers.contains_key("wc3") {
        return Ok(false);
    }
    servers.insert("wc3".into(), json!({"command": command(), "args": ["mcp"]}));
    let text = serde_json::to_string_pretty(&doc).map_err(|e| e.to_string())? + "\n";
    std::fs::write(&file, text).map_err(|e| format!("writing {}: {e}", file.display()))?;
    Ok(true)
}

/// Claude Code's program: on the `PATH`, else where its installers put it
/// (an editor started from the Dock has a short `PATH`).
pub fn claude() -> Option<PathBuf> {
    let name = if cfg!(windows) { "claude.exe" } else { "claude" };
    let home = std::env::var_os(HOME).map(PathBuf::from);
    let mut places: Vec<PathBuf> = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect()).unwrap_or_default();
    places.extend(home.iter().flat_map(|h| [h.join(".local/bin"), h.join(".claude/local")]));
    places.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    places.into_iter().map(|d| d.join(name)).find(|f| f.is_file())
}

/// The server `wc3` given to Claude Code for every folder (its user scope,
/// by its own `claude mcp add`), so an agent has it before there's a
/// project, to make one: `made`, `kept` (it has one named so already), or
/// `by hand: <the command>` when Claude Code isn't found.
pub fn everywhere() -> Result<String, String> {
    let to = stable().ok_or_else(|| format!("no home folder (${HOME})"))?;
    everywhere_by(claude().as_deref(), &to)
}

pub(crate) fn everywhere_by(claude: Option<&Path>, wc3: &Path) -> Result<String, String> {
    let add = ["mcp", "add", "--scope", "user", "wc3", "--"];
    let Some(claude) = claude else {
        return Ok(format!("by hand: claude {} \"{}\" mcp", add.join(" "), wc3.display()));
    };
    let run = |c: &mut std::process::Command| c.stdin(std::process::Stdio::null()).output().map_err(|e| format!("{}: {e}", claude.display()));
    if run(std::process::Command::new(claude).args(["mcp", "get", "wc3"]))?.status.success() {
        return Ok("kept".into());
    }
    let out = run(std::process::Command::new(claude).args(add).arg(wc3).arg("mcp"))?;
    if out.status.success() {
        return Ok("made".into());
    }
    Err(format!("claude mcp add: {}", String::from_utf8_lossy(if out.stderr.is_empty() { &out.stdout } else { &out.stderr }).trim()))
}

#[cfg(test)]
#[path = "connect.test.rs"]
mod tests;
