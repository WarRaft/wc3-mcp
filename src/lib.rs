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
mod imp;
mod maps;
mod mdx;
mod mmp;
mod w3g;
mod wct;
mod shd;
mod warraft;
mod doo;
mod wtg;
mod trg;
mod w3o;
mod mpq;
mod nav;
mod txt2;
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

/// Answers JSON-RPC requests on stdin, a line each, until it closes.
pub fn run() {
    // The game's declarations: the editor's kept copy of warraft.org's,
    // when it started us (`WC3_DECLARATIONS`).
    if let Some(path) = std::env::var_os("WC3_DECLARATIONS") {
        wc3_server::declarations::load(std::path::Path::new(&path));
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
