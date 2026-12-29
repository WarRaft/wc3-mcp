//! A map played by a scenario, with no one at it (`game_play`; `wc3 tool
//! game_play`, VS Code's "Run a Scenario in the Game"): the game by
//! wc3-run out of sight (no window, no sound), the mouse and the keys as
//! the steps say, its pictures and the state the map's script leaves.
//! What Test Map starts ([`wc3_server::test_map`]), with wc3-run's
//! `WC3RUN_SCRIPT` (steps), `WC3RUN_BACKGROUND`, `WC3RUN_STATE`.
//!
//! A step is `<when> <what>`, a line each, `//` a comment; `when` counts
//! from the map's first picture (however long it loads), `5s` or
//! `500ms`. Places are parts of the picture from its top left, 0 to 1.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// How long a map may load.
const LOADING: Duration = Duration::from_secs(180);

const STEPS: &str = "Steps, a line each: `<when> <what>`, `when` from the map's first picture, as `5s`, `1.5s` or `500ms`; `//` a comment. What: `shot [name]` (a picture), `click x y`, `rclick x y`, `dclick x y`, `move x y`, `drag x0 y0 x1 y1` (places are parts of the picture from its top left, 0 to 1: `click 0.5 0.4`), `wheel x y notches` (up: more than 0), `key F10` (a letter, a digit, F1 ... F12, Esc, Enter, Space, Tab, Backspace, Left, Up, Right, Down, or a virtual number 0x41), `chord Ctrl 1` (held together), `type text` (into an edit box or the chat, after `key Enter`), `state` (the last step: the state the map's script leaves, in a file jass_state takes as `recorded` or `with_recorded`; the seconds are the game's, and the game ends then)";

pub fn tools() -> Value {
    json!([{
        "name": "game_play",
        "description": "Plays a map by a scenario with no one at it and shows what's seen: the project's map built (as test_map does), or a map as it is (`map`), run by wc3-run (1.26a) out of sight (no window, no sound, the user's mouse and focus left alone), the clicks and keys of `steps` made in it, a picture for each `shot`, the state the map's script leaves (`state`: a file). It ends when the steps are done. Needs no VS Code. Loading takes 5 to 60 s, then as long as the steps say. Problems the game's log has are given (`log`: all of it).",
        "inputSchema": {"type": "object", "properties": {
            "path": {"type": "string", "description": "The project's wc3.bni, or any file or folder in it: its map built and played"},
            "name": {"type": "string", "description": "The [test] (as test_map's): its build, window_size, players"},
            "build": {"type": "string", "description": "The [build] instead of the test's"},
            "map": {"type": "string", "description": "Instead of building: this map (.w3x, .w3m) as it is; the game's folder is its project's, or `game`"},
            "game": {"type": "string", "description": "The game's folder (1.26a), for a `map` of no project"},
            "steps": {"description": STEPS, "anyOf": [{"type": "string"}, {"type": "array", "items": {"type": "string"}}]},
            "into": {"type": "string", "description": "The folder for the pictures (.png), made if missing (default: one in the system's temporary folder)"},
            "size": {"type": "integer", "minimum": 64, "maximum": 2048, "description": "The shown pictures' longer side at most (default 1024; the files are whole)"},
        }, "required": ["steps"]},
    }])
}

/// Runs the tool `name`, if it's this one.
pub fn call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    (name == "game_play").then(|| play(args))
}

/// A step as asked: when (milliseconds after the map is seen), what.
#[derive(Debug, Clone, PartialEq)]
struct Step {
    at: u64,
    what: What,
    /// As written.
    said: String,
}

#[derive(Debug, Clone, PartialEq)]
enum What {
    Shot(String),
    /// The state of the map's script, the game ended.
    State,
    /// wc3-run's own words for it.
    Act(String),
}

/// A key's virtual number, by its name.
fn key(name: &str) -> Option<u32> {
    let lower = name.to_ascii_lowercase();
    if let Some(h) = lower.strip_prefix("0x") {
        return u32::from_str_radix(h, 16).ok().filter(|v| (1..256).contains(v));
    }
    let mut c = name.chars();
    if let (Some(c), None) = (c.next(), c.next())
        && c.is_ascii_alphanumeric()
    {
        return Some(u32::from(c.to_ascii_uppercase() as u8));
    }
    if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=12).contains(n)) {
        return Some(0x6F + n);
    }
    Some(match lower.as_str() {
        "esc" | "escape" => 0x1B,
        "enter" | "return" => 0x0D,
        "space" => 0x20,
        "tab" => 0x09,
        "backspace" => 0x08,
        "delete" => 0x2E,
        "left" => 0x25,
        "up" => 0x26,
        "right" => 0x27,
        "down" => 0x28,
        "shift" => 0x10,
        "ctrl" | "control" => 0x11,
        "alt" => 0x12,
        _ => return None,
    })
}

/// `5s`, `1.5s`, `500ms` in milliseconds.
fn time(text: &str) -> Option<u64> {
    let (n, by) = match text.strip_suffix("ms") {
        Some(n) => (n, 1.0),
        None => (text.strip_suffix('s')?, 1000.0),
    };
    let n: f64 = n.parse().ok()?;
    (n.is_finite() && (0.0..=3_600_000.0).contains(&(n * by))).then_some((n * by).round() as u64)
}

/// The steps of a scenario's text, or each wrong line with its number.
fn steps(text: &str) -> Result<Vec<Step>, String> {
    let mut out: Vec<Step> = Vec::new();
    let mut wrong = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        match step(line, out.iter().filter(|s| matches!(s.what, What::Shot(_))).count()) {
            Ok(s) => out.push(s),
            Err(e) => wrong.push(format!("line {}: {e}", i + 1)),
        }
    }
    let mut names = std::collections::HashSet::new();
    for s in &out {
        if let What::Shot(n) = &s.what
            && !names.insert(n.to_lowercase())
        {
            wrong.push(format!("two shots named {n}"));
        }
    }
    if !wrong.is_empty() {
        return Err(format!("nothing run:\n{}", wrong.join("\n")));
    }
    if out.is_empty() {
        return Err(format!("no steps. {STEPS}"));
    }
    out.sort_by_key(|s| s.at);
    if out.iter().rev().skip(1).any(|s| s.what == What::State) {
        return Err("nothing run: `state` is the last step (the game ends with it)".into());
    }
    Ok(out)
}

fn step(line: &str, shots: usize) -> Result<Step, String> {
    let (when, what) = line.split_once(char::is_whitespace).ok_or(format!("{line:?}: a step is `<when> <what>` (5s shot)"))?;
    let at = time(when).ok_or(format!("{when:?}: when is `5s` or `500ms`, an hour at most"))?;
    let words: Vec<&str> = what.split_whitespace().collect();
    let (verb, rest) = words.split_first().ok_or("a step with nothing to do")?;
    let part = |v: &str| -> Result<String, String> {
        let n: f64 = v.parse().map_err(|_| format!("{v:?} isn't a number"))?;
        match (0.0..=1.0).contains(&n) {
            // (With a point: wc3-run's mark of a part of the picture.)
            true => Ok(format!("{n:.5}")),
            false => Err(format!("{v}: a place is a part of the picture, 0 to 1 (0.5 its middle)")),
        }
    };
    let places = |n: usize| -> Result<String, String> {
        match rest.len() == n {
            true => Ok(rest.iter().map(|v| part(v)).collect::<Result<Vec<_>, _>>()?.join(" ")),
            false => Err(format!("{verb} takes {n} numbers, not {}", rest.len())),
        }
    };
    let code = |v: &str| key(v).map(|k| format!("{k:02X}")).ok_or(format!("no key {v:?} (a letter, a digit, F1 ... F12, Esc, Enter, Space, Tab, arrows, 0x41)"));
    let act = match *verb {
        "shot" => {
            let name = if rest.is_empty() { format!("shot-{}", shots + 1) } else { rest.join(" ") };
            if name.contains(['/', '\\', ':', '"', '*', '?', '<', '>', '|', ';']) || name.starts_with('.') {
                return Err(format!("{name:?} can't be a file's name"));
            }
            return Ok(Step { at, what: What::Shot(name), said: line.into() });
        }
        "state" if rest.is_empty() => return Ok(Step { at, what: What::State, said: line.into() }),
        "state" => return Err("state takes nothing".into()),
        "click" | "rclick" | "dclick" | "move" => format!("{verb} {}", places(2)?),
        "drag" => format!("drag {}", places(4)?),
        "wheel" => match rest {
            [x, y, n] => {
                let n: i32 = n.parse().ok().filter(|n| (-100..=100).contains(n)).ok_or("wheel's third is its notches, a whole number")?;
                format!("wheel {} {} {}", part(x)?, part(y)?, n * 120)
            }
            _ => return Err("wheel takes x, y and notches".into()),
        },
        "key" => match rest {
            [k] => format!("key {}", code(k)?),
            _ => return Err("key takes one key (chord: some held together)".into()),
        },
        "chord" if rest.len() >= 2 => format!("chord {}", rest.iter().map(|k| code(k)).collect::<Result<Vec<_>, _>>()?.join(" ")),
        "chord" => return Err("chord takes two keys or more".into()),
        "type" if rest.is_empty() || what.contains(';') => return Err("type takes a text without `;`".into()),
        "type" => format!("type {}", rest.join(" ")),
        other => return Err(format!("no {other:?}: shot, state, click, rclick, dclick, move, drag, wheel, key, chord, type")),
    };
    Ok(Step { at, what: What::Act(act), said: line.into() })
}

/// `WC3RUN_SCRIPT` of `steps`, their pictures in `dir`.
fn script(steps: &[Step], dir: &Path) -> String {
    let one = |s: &Step| match &s.what {
        What::Shot(n) => Some(format!("+{}ms:shot {}", s.at, dir.join(format!("{n}.bmp")).display())),
        What::Act(a) => Some(format!("+{}ms:{a}", s.at)),
        // (`WC3RUN_STATE`'s.)
        What::State => None,
    };
    steps.iter().filter_map(one).collect::<Vec<_>>().join(";")
}

/// The game, ended when it's no more waited for.
struct Running(std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn play(args: &Value) -> Result<Value, String> {
    let text = match args.get("steps") {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(l)) => l.iter().map(|s| s.as_str().ok_or("`steps`: lines of text")).collect::<Result<Vec<_>, _>>()?.join("\n"),
        _ => return Err(format!("`steps` is missing. {STEPS}")),
    };
    let steps = steps(&text)?;
    let get = |k: &str| args.get(k).and_then(Value::as_str).filter(|s| !s.is_empty());
    let (done, mut launch) = started(get("path"), get("name"), get("build"), get("map"), get("game"))?;
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!("wc3-play-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let into = match get("into") {
        Some(p) => std::path::absolute(p).map_err(|e| format!("{p}: {e}"))?,
        None => dir.clone(),
    };
    for d in [&dir, &into] {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let state = steps.iter().find(|s| s.what == What::State).map(|s| s.at as f64 / 1000.0);
    let state_file = into.join("state.json");
    let log = into.join("game.log");
    let file = std::fs::File::create(&log).map_err(|e| format!("{}: {e}", log.display()))?;
    let err = file.try_clone().map_err(|e| e.to_string())?;
    if !launch.args.iter().any(|a| a == "-window") {
        launch.args.push("-window".into());
    }
    let mut command = std::process::Command::new(&launch.program);
    command
        .args(&launch.args)
        .current_dir(&launch.cwd)
        .env("WC3RUN_BACKGROUND", "1")
        .env("WC3RUN_SCRIPT", script(&steps, &dir))
        .env("RUST_LOG", "wc3_run=info")
        .stdin(std::process::Stdio::null())
        .stdout(file)
        .stderr(err);
    if let Some(s) = state {
        let _ = std::fs::remove_file(&state_file);
        command.env("WC3RUN_JASS", "1").env("WC3RUN_STATE", &state_file).env("WC3RUN_STATE_SECONDS", s.to_string());
    }
    let mut game = Running(command.spawn().map_err(|e| format!("{}: {e}", launch.program))?);
    let last = steps.last().map_or(0, |s| s.at);
    let ended = watch(&mut game, &log, steps.len() - usize::from(state.is_some()), Duration::from_millis(last), state.map(Duration::from_secs_f64));
    drop(game);
    let said = std::fs::read(&log).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
    ended.map_err(|e| format!("{e}\n{}", tail(&said, 15)))?;

    // The pictures, whole in files, smaller to look at.
    let side = args.get("size").and_then(Value::as_u64).unwrap_or(1024).clamp(64, 2048) as u32;
    let (mut content, mut shots, mut missed) = (Vec::new(), Vec::new(), Vec::new());
    for s in &steps {
        let What::Shot(name) = &s.what else { continue };
        let bmp = dir.join(format!("{name}.bmp"));
        let Some(img) = std::fs::read(&bmp).ok().and_then(|b| crate::ui::picture(&b)) else {
            missed.push(s.said.clone());
            continue;
        };
        let _ = std::fs::remove_file(&bmp);
        let png = into.join(format!("{name}.png"));
        std::fs::write(&png, wc3_editor::png::encode(img.width(), img.height(), img.as_raw())).map_err(|e| format!("{}: {e}", png.display()))?;
        shots.push(json!({"step": s.said, "file": png, "width": img.width(), "height": img.height()}));
        content.push(json!({"type": "text", "text": s.said}));
        content.push(crate::image::shown_within(&img, side));
    }
    if into != dir {
        // (Empty by now: the pictures moved.)
        let _ = std::fs::remove_dir(&dir);
    }
    let mut answer = json!({"played": done, "shots": shots, "log": log, "problems": problems(&said)});
    if !missed.is_empty() {
        answer["not_done"] = json!(missed);
    }
    if state.is_some() {
        answer["state"] = if state_file.is_file() { json!(state_file) } else { json!("not written: see the log") };
    }
    content.insert(0, json!({"type": "text", "text": answer.to_string()}));
    Ok(json!({"mcp_content": content}))
}

/// What's played, and what starts it: the project's map built as Test Map
/// does, or the map `map` as it is.
fn started(path: Option<&str>, name: Option<&str>, build: Option<&str>, map: Option<&str>, game: Option<&str>) -> Result<(String, wc3_server::test_map::Launch), String> {
    use wc3_server::test_map;
    let Some(map) = map else {
        let path = PathBuf::from(path.ok_or("give what to play: `path` (a project) or `map`")?);
        let (project, _, _) = crate::source::load_project(&std::path::absolute(&path).unwrap_or(path.clone())).ok_or(format!("{}: no {} in it or above it", path.display(), wc3_server::project::MANIFEST))?;
        let project = project.with_test(name)?;
        ours(&project, &test_map::game_folder(&project))?;
        crate::warraft::fetch(&path).map_err(|e| format!("the map's assets: {e}"))?;
        return test_map::prepare(&path, name, build).map_err(|e| e.join("\n"));
    };
    let map = std::path::absolute(map).map_err(|e| format!("{map}: {e}"))?;
    if !map.is_file() {
        return Err(format!("{}: no such map", map.display()));
    }
    let project = crate::source::load_project(&map).map(|(p, _, _)| p).unwrap_or_default().with_test(name)?;
    let folder = game.map(PathBuf::from).or_else(|| test_map::game_folder(&project));
    ours(&project, &folder)?;
    let folder = folder.ok_or("no game's folder: give `game` (Warcraft III 1.26a)")?;
    let mut launch = test_map::launch(&project, &folder)?;
    let at = launch.args.iter().position(|a| a == "-loadfile").ok_or("the game isn't started with -loadfile")?;
    *launch.args.get_mut(at + 1).ok_or("-loadfile with no map")? = map.to_string_lossy().into_owned();
    Ok((map.display().to_string(), launch))
}

/// Only wc3-run plays a scenario.
fn ours(project: &wc3_server::project::Project, game: &Option<PathBuf>) -> Result<(), String> {
    if !project.test.command.is_empty() {
        return Err("[test] command= runs the game some other way: a scenario needs wc3-run".into());
    }
    match game {
        Some(g) if !wc3_server::test_map::wc3_run_knows(g) => Err(format!("{}: not Warcraft III 1.26a: a scenario is played by wc3-run, which runs that", g.display())),
        _ => Ok(()),
    }
}

/// Waits for the steps to be done (or the state written): the log says
/// each. An error when the map doesn't load, or the game ends before.
fn watch(game: &mut Running, log: &Path, count: usize, last: Duration, state: Option<Duration>) -> Result<(), String> {
    let began = Instant::now();
    let mut seen: Option<Instant> = None;
    let mut all: Option<Instant> = None;
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let ended = game.0.try_wait().map_err(|e| e.to_string())?;
        let said = std::fs::read(log).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        if seen.is_none() && said.contains("map loaded in ") {
            seen = Some(Instant::now());
        }
        if all.is_none() && said.matches("script at frame ").count() >= count {
            all = Some(Instant::now());
        }
        if let Some(status) = ended {
            // (With the state asked for, it ends itself.)
            return if state.is_some() && status.success() { Ok(()) } else { Err(format!("the game ended by itself ({status})")) };
        }
        match (state, all, seen) {
            // A click's release, a picture's writing: a moment more.
            (None, Some(t), _) if t.elapsed() > Duration::from_millis(1200) => return Ok(()),
            (_, None, Some(t)) if t.elapsed() > last + Duration::from_secs(60) && state.is_none() => return Err("the steps weren't done in time".into()),
            (Some(s), _, Some(t)) if t.elapsed() > s.max(last) * 2 + Duration::from_secs(60) => return Err("the state wasn't written in time (a dialog stops the game's time?)".into()),
            (_, _, None) if began.elapsed() > LOADING => return Err(format!("the map isn't seen in {} s", LOADING.as_secs())),
            _ => {}
        }
    }
}

/// The log's last lines.
fn tail(said: &str, n: usize) -> String {
    let lines: Vec<&str> = said.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(n)..].join("\n")
}

/// The warnings and errors of the game's log, each once, twenty at most.
fn problems(said: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    said.lines()
        .filter_map(|l| {
            let at = ["WARN", "ERROR"].iter().find_map(|w| l.find(w))?;
            Some(l[at..].trim().to_string())
        })
        // (The game's own threads idle, as they do.)
        .filter(|l| !l.contains("win::sync]") && seen.insert(l.clone()))
        .take(20)
        .collect()
}

#[cfg(test)]
#[path = "play.test.rs"]
mod tests;
