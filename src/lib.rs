//! `wc3-mcp`: an MCP server for Warcraft III's files, over stdio. A
//! client (Claude Code, say) starts it and sends JSON-RPC 2.0 messages, one
//! per line; the server answers each request on a line of its own. See
//! [`rpc`] for the protocol, [`slk`], [`mpq`], [`obj`] and [`wts`] for the
//! tools.
//!
//! A library as well as the `wc3-mcp` binary: the extension's `wc3` runs
//! it as `wc3 mcp` ([`run`]).

mod blp;
mod image;
mod casc;
mod code;
mod editor;
pub mod connect;
mod imp;
mod maps;
mod mdx;
mod mmp;
mod w3g;
mod wct;
mod play;
mod shd;
pub mod warraft;
mod doo;
mod wtg;
mod trg;
mod w3o;
mod mpq;
mod nav;
mod script;
mod transitions;
mod txt2;
mod ui;
mod fdf;
mod files;
mod obj;
mod objects;
mod project;
mod rpc;
mod slk;
mod source;
mod w3c;
mod w3e;
mod w3i;
mod w3r;
mod w3s;
mod wai;
mod wpm;
mod wts;

use std::io::{BufRead, Write};
use std::path::PathBuf;

/// The WC3 extension's global storage in each VS Code (and its kin), VS
/// Code's first: where the extension keeps what it downloads.
pub fn storages() -> Vec<PathBuf> {
    let base: Option<PathBuf> = if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
    };
    let base = base.unwrap_or_default();
    ["Code", "Code - Insiders", "Cursor", "VSCodium", "Windsurf"].iter().map(|app| base.join(app).join("User/globalStorage/warraft.wc3")).collect()
}

/// The editor's kept declarations: `WC3_DECLARATIONS` when the editor
/// started us, else the newest `declarations.json` of the extension's
/// storages (an MCP client started us).
fn declarations() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("WC3_DECLARATIONS") {
        return Some(PathBuf::from(path));
    }
    storages()
        .into_iter()
        .map(|s| s.join("declarations.json"))
        .filter_map(|p| Some((std::fs::metadata(&p).ok()?.modified().ok()?, p)))
        .max_by_key(|(t, _)| *t)
        .map(|(_, p)| p)
}

static VERSION: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The version answered (`initialize`, `project_info`): the program's this
/// server is in (`wc3`'s `main` says it), else this crate's.
pub fn own_version(version: &str) {
    let _ = VERSION.set(version.to_string());
}

pub(crate) fn version() -> &'static str {
    VERSION.get().map_or(env!("CARGO_PKG_VERSION"), String::as_str)
}

pub use rpc::tool;

/// Answers JSON-RPC requests on stdin, a line each, until it closes.
pub fn run() {
    // The game's declarations: the editor's kept copy of warraft.org's.
    if let Some(path) = declarations() {
        wc3_server::declarations::load(&path);
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(answer) = rpc::handle(&line) {
            // The client went away: nothing more to do.
            if writeln!(out, "{answer}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
}
