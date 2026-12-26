//! The tools `jass_tree` and `jass_state` over the crate jass-state: a
//! script's functions taken apart (two scripts' matched by what they do),
//! a map script run with a host that has no game (two compared by the
//! virtual map they leave).

use std::collections::HashMap;

use jass_state::{Function, Game, Said, Seat, Spell, Options, compare, families, functions, functions_as, line_diff, machinery, machinery_object, renames, state_with};
use serde_json::{Value as Json, json};

use crate::source;

/// Every tool, for `tools/list`.
pub fn tools() -> Json {
    let file = |what: &str| json!({"type": "string", "description": format!("{what}: a JASS file on disk (war3map.j ...), or with its archive key the name inside a map")});
    json!([
        {
            "name": "jass_tree",
            "description": "A JASS file (a map's war3map.j, a build's, read as the game's strict JASS; any vJASS) taken apart by functions: each one's line, signature, the functions it calls (`calls`: the file's own; `api`: natives and Blizzard.j's, the rest), the functions it names as code (`refs`: `function F`), the globals it reads and sets, who calls or names it (`callers`), and its anonymized tree: its code written again with its own names taken out (parameters P0.., locals L0.. by order; with anonymize=all the file's functions F and globals G0.. too, a function's name in a string as ExecuteFunc(\"F\") too), literals as values ('A000' as its integer), every operation parenthesized, `not not x` as `x`, an empty `else` dropped, and its hash. With `inline` a call of the file's function that takes nothing and only gives a value (`return e`, or World Editor's condition: guards `if c then return true|false endif` and a last `return`) is that value, so World Editor's Trig_X_Func001C and a build's inlined condition are the same tree; `nulls` false (default) leaves out `set <local> = null`. With `with` (another file) the two are compared: functions the same (name and tree), changed (the name, not the tree), moved (the tree under another name), only in one; give `function` too for both trees and their difference line by line.",
            "inputSchema": {"type": "object", "properties": {
                "path": file("The script"),
                "archive": {"type": "string", "description": "A map (.w3x, .w3m) to read `path` from"},
                "with": file("Another script to compare with"),
                "with_archive": {"type": "string", "description": "A map to read `with` from"},
                "function": {"type": "string", "description": "Only this function (its tree given)"},
                "query": {"type": "string", "description": "Only functions whose name has this, any case"},
                "trees": {"type": "boolean", "description": "Every function's tree too (default false: only with `function`)"},
                "anonymize": {"type": "string", "enum": ["locals", "all"], "description": "What names the tree takes out: parameters and locals (default), or the file's functions and globals too"},
                "inline": {"type": "boolean", "description": "Calls of the file's value-only functions taking nothing put in as their value (default false)"},
                "nulls": {"type": "boolean", "description": "Keep `set <local> = null` in the tree (default false)"},
                "offset": {"type": "integer", "minimum": 0, "description": "Items to skip (default 0)"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Items to give at most (default 100)"},
            }, "required": ["path"]},
        },
        {
            "name": "jass_state",
            "description": "A map's script run as the game starts it, on jass-vm (wc3-run's VM) with a host that has no game: the globals set, `config`, `main` (with the initialization triggers it runs: TriggerExecute and TriggerEvaluate run the trigger's actions and conditions, ExecuteFunc its function), then `seconds` of the game's time (timers, triggers' timer events, waits). What it leaves is a virtual map: each object a native made (a unit, a trigger, a timer ...) named by the global holding it (gg_trg_Init, udg_Hero[1]), else by the call that made it (`CreateUnit(Player(10), 1848586288, 3416.8, 1501.9, 269.643)`, its objects by their names), with every call made on it in order; the calls on nothing (SetCameraBounds ...); every global's value (an array's elements set) and what went wrong (a fault, the operations' limit). The host keeps units, destructables and items (type, owner, place, alive), locations and rects, so enumerations find them (GroupEnumUnitsOfPlayer, ...InRect, ...InRange, EnumDestructablesInRect, EnumItemsInRect; their filters run), in the order of their places, never of their making; groups and forces keep their members (ForGroup, ForForce, FirstOfGroup); triggers can be disabled. Natives that only read give the same object for the same call (Player(0), Convert*, Get*); values are a host's without a game: numbers and strings worked out (I2S, SubString, Sin ..., StringHash the game's), hashtables kept (Load* gives what Save* put, by key and kind; HaveSaved*, RemoveSaved*, Flush*), GetRandomInt its lowest, a unit's life 100 alive and 0 dead, the rest zero, false or null. With `with` (another script, the same map) the two are compared: objects in one only, objects with other calls, calls on nothing in one only, globals of other values; `with`'s names for what `path` names otherwise paired first (renames), objects made alike (X #1, X #2) paired by what was done with them whatever their numbers, a build's machinery left out; struct instances (JassHelper's and wc3-build's free lists, si__R_V) paired by the order they were made in and what their fields hold, so one made in one only is that, not every later one renumbered (`instances`: each family's live instances here and there, how many paired have another number, those in one only; their fields, and a field or global holding an instance, compared through the pairing). The game's common.j and Blizzard.j from the project's game= and roots (or `game`, `roots`).",
            "inputSchema": {"type": "object", "properties": {
                "path": file("The script"),
                "archive": {"type": "string", "description": "A map (.w3x, .w3m) to read `path` from"},
                "with": file("Another script to compare with"),
                "with_archive": {"type": "string", "description": "A map to read `with` from"},
                "recorded": {"type": "string", "description": "A file of the state `path`'s script left in the game (wc3-run with WC3RUN_STATE=<file> WC3RUN_STATE_SECONDS=<s>: the game's natives, the same objects, calls and globals, its groups' members only those the script put in), used instead of running it here"},
                "with_recorded": {"type": "string", "description": "A file of the state `with`'s script left in the game, used instead of running it here; without `with`, `path`'s own: the game's state against this host's (what it gets otherwise than the game)"},
                "project": {"type": "string", "description": "A file or folder of the project whose game's scripts are used (default: the one `path` is in)"},
                "game": source::game_schema(),
                "roots": source::roots_schema(),
                "seconds": {"type": "number", "minimum": 0, "maximum": 36000, "description": "The game's time played after main (default 0: what's due at once): timers expire (their functions run, TimerStart's and TriggerRegisterTimerExpireEvent's), triggers' timer events fire (TriggerRegisterTimerEvent: elapsed time, periodic), threads that waited (TriggerSleepAction) go on, players' messages (`chat`) fire chat events, units' casts (`spells`) their spell events, in the order of their times"},
                "renames": {"type": "boolean", "description": "With `with`: the names `with` has for what `path` names otherwise paired (by functions whose trees are the same with the file's names taken out, jass_tree's anonymize=all) and its state said with `path`'s names (default true)"},
                "machinery": {"type": "boolean", "description": "With `with`: a build's machinery compared too, its globals and the objects they hold (JassHelper's si__, st__, sa__, f__, jasshelper__, wc3-build's wcb__) (default false: left out)"},
                "players": {"type": "array", "items": {"oneOf": [{"type": "integer", "minimum": 0, "maximum": 27}, {"type": "object", "properties": {"id": {"type": "integer", "minimum": 0, "maximum": 27}, "name": {"type": "string"}, "computer": {"type": "boolean"}}, "required": ["id"]}]}, "description": "The players in the game (0 is Player 1): a number is a user named \"Player N\", or {id, name, computer}. They are PLAYING (GetPlayerSlotState), a user's or a computer's (GetPlayerController), named so (GetPlayerName); GetLocalPlayer is the first user. Every other slot is EMPTY. Default: none"},
                "chat": {"type": "array", "items": {"type": "object", "properties": {"at": {"type": "number", "minimum": 0, "description": "Seconds after main, at most `seconds` (default 0)"}, "player": {"type": "integer", "minimum": 0, "maximum": 27, "description": "A user in `players`"}, "text": {"type": "string"}}, "required": ["player", "text"]}, "description": "What players type: each message fires the chat events it matches (TriggerRegisterPlayerChatEvent of its player: the whole message if exact, else a part of it, the case ignored; \"\" any), in the order registered, with GetTriggerPlayer, GetEventPlayerChatString (what was typed), GetEventPlayerChatStringMatched (what it matched) and GetTriggerEventId ConvertPlayerEvent(96). Messages at one time go in the order given, after what main set up for that time"},
                "spells": {"type": "array", "items": {"type": "object", "properties": {"at": {"type": "number", "minimum": 0, "description": "Seconds after main, at most `seconds` (default 0)"}, "unit": {"type": "string", "description": "The caster: a global holding it (gg_unit_Hpal_0001, udg_Hero[1]), or a type's rawcode (Hpal: the first alive of it, by place)"}, "ability": {"type": "string", "description": "The ability's rawcode (A000)"}, "level": {"type": "integer", "minimum": 1, "description": "What GetUnitAbilityLevel gives for it (default: what the script gave, else 1)"}, "target": {"type": "string", "description": "At a unit, a destructable or an item, named as `unit`"}, "x": {"type": "number"}, "y": {"type": "number", "description": "At a point: GetSpellTargetX, Y, Loc (0 when not given)"}}, "required": ["unit", "ability"]}, "description": "Spells units cast: each its events CHANNEL, CAST, EFFECT, FINISH, ENDCAST one after another at that time (TriggerRegisterUnitEvent's, TriggerRegisterPlayerUnitEvent's), with GetTriggerUnit, GetSpellAbilityId, GetSpellTarget*. What the ability itself does in the game doesn't happen: the script's part alone"},
                "calls": {"type": "integer", "minimum": 0, "maximum": 100000, "description": "Calls to show of one object at most, the first ones (default 20; `calls_total` says how many there are when more); a comparison's differing lines of one object too"},
                "query": {"type": "string", "description": "Only objects and globals whose name has this, any case"},
                "offset": {"type": "integer", "minimum": 0, "description": "Items to skip in each list (default 0)"},
                "limit": {"type": "integer", "minimum": 1, "maximum": 5000, "description": "Items to give at most in each list (default 50)"},
            }, "required": ["path"]},
        },
    ])
}

/// Runs the tool `name`, if it's one of these.
pub fn call(name: &str, args: &Json) -> Option<Result<Json, String>> {
    Some(match name {
        "jass_tree" => tree_tool(args),
        "jass_state" => state_tool(args),
        _ => return None,
    })
}

/// A source's text as the game reads it: UTF-8, else a character a byte.
fn text_of(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(t) => t.to_string(),
        Err(_) => bytes.iter().map(|&c| c as char).collect(),
    }
}

fn read_arg(args: &Json, key: &str, archive_key: &str) -> Result<Vec<u8>, String> {
    let path = source::arg_str(args, key)?;
    source::read_bytes(path, args.get(archive_key).and_then(Json::as_str))
}

fn page(args: &Json, default: usize) -> (usize, usize) {
    let offset = args.get("offset").and_then(Json::as_u64).unwrap_or(0) as usize;
    let limit = args.get("limit").and_then(Json::as_u64).unwrap_or(default as u64) as usize;
    (offset, limit)
}

fn function_json(f: &Function, tree: bool) -> Json {
    let mut v = json!({
        "name": f.name, "line": f.line, "signature": f.signature,
        "calls": f.calls, "api": f.api, "refs": f.refs, "reads": f.reads, "sets": f.sets, "callers": f.callers,
        "hash": f.hash,
    });
    if tree {
        v["tree"] = json!(f.tree);
    }
    v
}

fn tree_tool(args: &Json) -> Result<Json, String> {
    let o = Options {
        all: args.get("anonymize").and_then(Json::as_str) == Some("all"),
        inline: args.get("inline").and_then(Json::as_bool).unwrap_or(false),
        nulls: args.get("nulls").and_then(Json::as_bool).unwrap_or(false),
    };
    // A map's script (war3map.j) is the game's JASS: read strict.
    let read = |key: &str, archive: &str| -> Result<Vec<Function>, String> {
        let text = text_of(&read_arg(args, key, archive)?);
        let map = source::arg_str(args, key)?.replace('\\', "/").to_lowercase().ends_with("war3map.j");
        if map { functions_as(&text, o, jass_rs::lexer::Dialect::Strict) } else { functions(&text, o) }
    };
    let here = read("path", "archive")?;
    let only = args.get("function").and_then(Json::as_str);
    let query = args.get("query").and_then(Json::as_str).map(str::to_lowercase);
    let wanted = |n: &str| only.is_none_or(|f| f == n) && query.as_ref().is_none_or(|q| n.to_lowercase().contains(q));
    let (offset, limit) = page(args, 100);
    let trees = args.get("trees").and_then(Json::as_bool).unwrap_or(false) || only.is_some();

    if args.get("with").is_none() {
        let listed: Vec<&Function> = here.iter().filter(|f| wanted(&f.name)).collect();
        if let Some(f) = only {
            if listed.is_empty() {
                return Err(format!("no function {f}"));
            }
        }
        let roots: Vec<&str> = here.iter().filter(|f| f.callers.is_empty()).map(|f| f.name.as_str()).collect();
        return Ok(json!({
            "functions": here.len(),
            "uncalled": roots.len(),
            "total": listed.len(),
            "items": listed.iter().skip(offset).take(limit).map(|f| function_json(f, trees)).collect::<Vec<_>>(),
        }));
    }

    let there = read("with", "with_archive")?;
    if let Some(f) = only {
        let a = here.iter().find(|x| x.name == f);
        let b = there.iter().find(|x| x.name == f);
        if a.is_none() && b.is_none() {
            return Err(format!("no function {f} in either"));
        }
        let diff = match (a, b) {
            (Some(a), Some(b)) if a.hash != b.hash => line_diff(&a.tree, &b.tree),
            _ => Vec::new(),
        };
        return Ok(json!({
            "same": matches!((a, b), (Some(a), Some(b)) if a.hash == b.hash),
            "here": a.map(|f| function_json(f, true)),
            "there": b.map(|f| function_json(f, true)),
            "diff": diff,
        }));
    }
    Ok(compare_functions(&here, &there, &wanted, offset, limit))
}

/// Two scripts' functions compared: the same (name and tree), changed
/// (the name, another tree), moved (the tree under another name), only in
/// one; each list paged.
pub(crate) fn compare_functions(here: &[Function], there: &[Function], wanted: &dyn Fn(&str) -> bool, offset: usize, limit: usize) -> Json {
    let theirs: HashMap<&str, &Function> = there.iter().map(|f| (f.name.as_str(), f)).collect();
    let mine: HashMap<&str, &Function> = here.iter().map(|f| (f.name.as_str(), f)).collect();
    let (mut same, mut changed, mut only_here) = (Vec::new(), Vec::new(), Vec::new());
    for f in here {
        match theirs.get(f.name.as_str()) {
            Some(t) if t.hash == f.hash => same.push(f.name.as_str()),
            Some(_) => changed.push(f.name.as_str()),
            None => only_here.push(f),
        }
    }
    let only_there: Vec<&Function> = there.iter().filter(|f| !mine.contains_key(f.name.as_str())).collect();
    // A tree under another name: moved (renamed).
    let mut by_hash: HashMap<&str, Vec<&str>> = HashMap::new();
    for f in &only_there {
        by_hash.entry(f.hash.as_str()).or_default().push(f.name.as_str());
    }
    let mut moved = Vec::new();
    let mut gone = Vec::new();
    for f in &only_here {
        match by_hash.get_mut(f.hash.as_str()).and_then(|l| if l.is_empty() { None } else { Some(l.remove(0)) }) {
            Some(t) => moved.push(json!([f.name, t])),
            None => gone.push(f.name.as_str()),
        }
    }
    let came: Vec<&str> = by_hash.values().flatten().copied().collect();
    let cut = |l: Vec<&str>| -> Json {
        let l: Vec<&str> = l.into_iter().filter(|n| wanted(n)).collect();
        json!({"total": l.len(), "items": l.into_iter().skip(offset).take(limit).collect::<Vec<_>>()})
    };
    let mut came = came;
    came.sort_by_key(|n| there.iter().position(|f| f.name == *n));
    json!({
        "here": here.len(),
        "there": there.len(),
        "same": same.len(),
        "changed": cut(changed),
        "moved": {"total": moved.len(), "items": moved.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "only_here": cut(gone),
        "only_there": cut(came),
    })
}

/// A build's script against an earlier one (`project_build`'s
/// `compare`): functions as `jass_tree` compares them (`here` the new),
/// and globals new, gone and of another type. Two programs of jass-vm
/// (`war3map.jvm`, `[build] script=jvm`) by their operations.
pub(crate) fn compare_builds(new: &[u8], old: &[u8]) -> Result<Json, String> {
    let program = |b: &[u8]| b.starts_with(jass_state::PROGRAM);
    if program(new) != program(old) {
        let kind = |b| if program(b) { "jass-vm's program (war3map.jvm)" } else { "JASS (war3map.j)" };
        return Err(format!("the new script is {}, the earlier {}: compare builds of one kind", kind(new), kind(old)));
    }
    let read = |b: &[u8]| -> Result<(Vec<Function>, HashMap<String, String>), String> {
        if program(b) {
            return jass_state::program_functions(b);
        }
        let t = text_of(b);
        let o = Options { all: false, inline: false, nulls: false };
        let functions = functions_as(&t, o, jass_rs::lexer::Dialect::Strict)?;
        let Ok(p) = jass_rs::parse_with(&t, jass_rs::lexer::Dialect::Strict) else { return Ok((functions, HashMap::new())) };
        let globals = p
            .items
            .iter()
            .flat_map(|i| match i {
                jass_rs::ast::TopLevel::Globals(gs) => gs.as_slice(),
                jass_rs::ast::TopLevel::Global(g) => std::slice::from_ref(g),
                _ => &[],
            })
            .map(|g| (g.name.clone(), format!("{}{}{}", if g.is_constant { "constant " } else { "" }, g.type_name, if g.is_array { " array" } else { "" })))
            .collect();
        Ok((functions, globals))
    };
    let ((here, a), (there, b)) = (read(new).map_err(|e| format!("the new script: {e}"))?, read(old).map_err(|e| format!("the earlier script: {e}"))?);
    let mut out = compare_functions(&here, &there, &|_| true, 0, 200);
    let mut added: Vec<&String> = a.keys().filter(|k| !b.contains_key(*k)).collect();
    let mut gone: Vec<&String> = b.keys().filter(|k| !a.contains_key(*k)).collect();
    let mut retyped: Vec<Json> = a.iter().filter_map(|(k, t)| b.get(k).filter(|u| *u != t).map(|u| json!([k, u, t]))).collect();
    added.sort();
    gone.sort();
    retyped.sort_by(|x, y| x[0].as_str().cmp(&y[0].as_str()));
    let page = |l: Vec<&String>| json!({"total": l.len(), "items": l.into_iter().take(200).collect::<Vec<_>>()});
    out["globals"] = json!({"here": a.len(), "there": b.len(), "only_here": page(added), "only_there": page(gone), "retyped": retyped});
    Ok(out)
}


// --------------------------------------------------------------- jass_state

/// The game's `common.j` and `Blizzard.j` for the call.
fn game_scripts(args: &Json) -> Result<(Vec<u8>, Vec<u8>), String> {
    let mut a = args.clone();
    if a.get("project").is_none() {
        if let (Some(p), None) = (args.get("path"), args.get("archive")) {
            a["project"] = p.clone();
        }
    }
    let (game, _) = source::lookup(&a).open();
    let read = |n: &str| game.read(n).map(|(b, _)| b).ok_or(format!("{n}: not in the game's files (give the project or `game`)"));
    Ok((read("Scripts\\common.j")?, read("Scripts\\Blizzard.j")?))
}


/// The tool's `players`: a number (a user), or `{id, name, computer}`.
fn seats(args: &Json) -> Result<Vec<Seat>, String> {
    let Some(l) = args.get("players") else { return Ok(Vec::new()) };
    let l = l.as_array().ok_or("`players` is a list")?;
    let mut out: Vec<Seat> = Vec::new();
    for p in l {
        let seat = match p {
            Json::Number(n) => Seat::user(n.as_i64().ok_or("a player is a number from 0")? as i32),
            Json::Object(o) => {
                let id = o.get("id").and_then(Json::as_i64).ok_or("a player's `id` is a number from 0")? as i32;
                let mut s = Seat::user(id);
                if let Some(n) = o.get("name").and_then(Json::as_str) {
                    s.name = n.to_string();
                }
                s.computer = o.get("computer").and_then(Json::as_bool).unwrap_or(false);
                s
            }
            _ => return Err("a player is a number or {id, name, computer}".into()),
        };
        if !(0..28).contains(&seat.id) {
            return Err(format!("player {}: a number from 0 to 27", seat.id));
        }
        if out.iter().any(|s| s.id == seat.id) {
            return Err(format!("player {} given twice", seat.id));
        }
        out.push(seat);
    }
    Ok(out)
}

/// The tool's `chat`: `{at, player, text}`, by a user in the game, within
/// `seconds`.
fn chat(args: &Json, seats: &[Seat], seconds: f64) -> Result<Vec<Said>, String> {
    let Some(l) = args.get("chat") else { return Ok(Vec::new()) };
    let l = l.as_array().ok_or("`chat` is a list")?;
    let mut out = Vec::new();
    for m in l {
        let o = m.as_object().ok_or("a chat message is {at, player, text}")?;
        let at = o.get("at").and_then(Json::as_f64).unwrap_or(0.0);
        let player = o.get("player").and_then(Json::as_i64).ok_or("a chat message's `player` is a number from 0")? as i32;
        let text = o.get("text").and_then(Json::as_str).ok_or("a chat message's `text` is a string")?.to_string();
        if !(0.0..=seconds).contains(&at) {
            return Err(format!("chat {text:?} at {at} s: from 0 to `seconds` ({seconds})"));
        }
        if !seats.iter().any(|s| s.id == player && !s.computer) {
            return Err(format!("chat {text:?}: player {player} isn't a user in `players`"));
        }
        out.push(Said { at, player, text });
    }
    Ok(out)
}

/// The tool's `spells`: `{at, unit, ability, level, target, x, y}`, within
/// `seconds`.
fn spells(args: &Json, seconds: f64) -> Result<Vec<Spell>, String> {
    let Some(l) = args.get("spells") else { return Ok(Vec::new()) };
    let l = l.as_array().ok_or("`spells` is a list")?;
    let mut out = Vec::new();
    for s in l {
        let text = |k: &str| s.get(k).and_then(Json::as_str);
        let unit = text("unit").ok_or("a spell's `unit` is a global's name or a type's rawcode")?.to_string();
        let name = text("ability").ok_or("a spell's `ability` is a rawcode (A000)")?;
        let code: [u8; 4] = name.as_bytes().try_into().map_err(|_| format!("a spell's ability {name:?}: a rawcode has four characters"))?;
        let at = s.get("at").and_then(Json::as_f64).unwrap_or(0.0);
        if !(0.0..=seconds).contains(&at) {
            return Err(format!("a spell at {at} s: from 0 to `seconds` ({seconds})"));
        }
        let number = |k: &str| s.get(k).and_then(Json::as_f64).map(|v| v as f32);
        let point = match (number("x"), number("y")) {
            (None, None) => None,
            (Some(x), Some(y)) => Some((x, y)),
            _ => return Err("a spell at a point has `x` and `y`".into()),
        };
        out.push(Spell { at, unit, ability: i32::from_be_bytes(code), level: s.get("level").and_then(Json::as_i64).map(|l| l as i32), target: text("target").map(str::to_string), point });
    }
    Ok(out)
}

fn state_tool(args: &Json) -> Result<Json, String> {
    let (common, blizzard) = game_scripts(args)?;
    let seconds = args.get("seconds").and_then(Json::as_f64).unwrap_or(0.0);
    let seats = seats(args)?;
    let game = Game { seconds, chat: chat(args, &seats, seconds)?, spells: spells(args, seconds)?, seats };
    let recorded = |key: &str| -> Result<Option<jass_state::State>, String> {
        let Some(p) = args.get(key).and_then(Json::as_str) else { return Ok(None) };
        let text = std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
        jass_state::State::from_json(&text).map(Some).map_err(|e| format!("{p}: {e}"))
    };
    let here = match recorded("recorded")? {
        Some(s) => s,
        None => state_with(&common, &blizzard, &read_arg(args, "path", "archive")?, &game)?,
    };
    let query = args.get("query").and_then(Json::as_str).map(str::to_lowercase);
    let wanted = |n: &str| query.as_ref().is_none_or(|q| n.to_lowercase().contains(q));
    let (offset, limit) = page(args, 50);
    let most = args.get("calls").and_then(Json::as_u64).unwrap_or(20) as usize;
    let first = |v: &mut Json, key: &str| {
        if let Some(l) = v[key].as_array_mut()
            && l.len() > most
        {
            let total = l.len();
            l.truncate(most);
            v[format!("{key}_total")] = json!(total);
        }
    };
    let cut = |l: Vec<Json>| json!({"total": l.len(), "items": l.into_iter().skip(offset).take(limit).collect::<Vec<_>>()});

    if args.get("with").is_none() && args.get("with_recorded").is_none() {
        return Ok(json!({
            "objects": cut(here.objects.iter().filter(|(n, _)| wanted(n)).map(|(n, c)| {
                let mut v = json!({"name": n, "calls": c});
                first(&mut v, "calls");
                v
            }).collect()),
            "world": cut(here.world.iter().filter(|c| wanted(c)).map(|c| json!(c)).collect()),
            "globals": cut(here.globals.iter().filter(|(n, _)| wanted(n)).map(|(n, v)| json!([n, v])).collect()),
            "problems": here.problems,
            "pending": here.pending,
        }));
    }
    // `with`'s script, else `path`'s own (its state recorded in the game).
    let own = args.get("with").is_none();
    let with = if own { read_arg(args, "path", "archive")? } else { read_arg(args, "with", "with_archive")? };
    // There's names as here's, where it calls the same otherwise.
    let map = if !own && args.get("renames").and_then(Json::as_bool).unwrap_or(true) { renames(&text_of(&read_arg(args, "path", "archive")?), &text_of(&with))? } else { HashMap::new() };
    let there = match recorded("with_recorded")? {
        Some(s) => s,
        None => state_with(&common, &blizzard, &with, &game)?,
    }
    .renamed(&map);
    let keep = args.get("machinery").and_then(Json::as_bool).unwrap_or(false);
    let fams = families(&[&text_of(&read_arg(args, "path", "archive")?), &text_of(&with)]);
    let c = compare(&here, &there, keep, &fams);
    let only_here: Vec<Json> = c.only_here.iter().filter(|n| wanted(n)).map(|n| json!(n)).collect();
    let only_there: Vec<Json> = c.only_there.iter().filter(|n| wanted(n)).map(|n| json!(n)).collect();
    let other: Vec<Json> = c.other_calls.iter().filter(|(a, b, _)| wanted(a) || wanted(b)).map(|(a, b, d)| {
        let mut v = if a == b { json!({"name": a, "diff": d}) } else { json!({"name": a, "there": b, "diff": d}) };
        first(&mut v, "diff");
        v
    }).collect();
    let world: Vec<Json> = c.world.iter().filter(|(w, _)| wanted(w)).map(|(w, n)| json!([w, n])).collect();
    let globals: Vec<Json> = c.globals.iter().filter(|(k, _, _)| wanted(k)).map(|(k, a, b)| json!([k, a, b])).collect();
    let same = other.is_empty() && world.is_empty() && globals.is_empty() && only_here.is_empty() && only_there.is_empty() && c.instances.iter().all(|x| x.only_here.is_empty() && x.only_there.is_empty());
    let mut renames: Vec<(&String, &String)> = map.iter().collect();
    renames.sort();
    let left_out = if keep { 0 } else { here.globals.keys().chain(there.globals.keys()).filter(|n| machinery(n)).count() + here.objects.keys().chain(there.objects.keys()).filter(|n| machinery_object(n)).count() };
    Ok(json!({
        "same": same,
        "objects": [here.objects.len(), there.objects.len()],
        "renames": {"note": "[there's name, here's]: there's state is said with here's names", "total": renames.len(), "items": renames.into_iter().skip(offset).take(limit).map(|(a, b)| json!([a, b])).collect::<Vec<_>>()},
        "machinery_left_out": left_out,
        "only_here": cut(only_here),
        "only_there": cut(only_there),
        "instances": {"note": "a family of structs: its instances live here and there, how many paired have another number there, those in one only (`R[i]` with its fields); their fields compared as paired", "total": c.instances.len(), "items": c.instances.iter().filter(|x| wanted(&x.root)).skip(offset).take(limit).map(|x| json!({"root": x.root, "here": x.here, "there": x.there, "renumbered": x.renumbered, "only_here": x.only_here.iter().take(limit).collect::<Vec<_>>(), "only_there": x.only_there.iter().take(limit).collect::<Vec<_>>()})).collect::<Vec<_>>()},
        "other_calls": cut(other),
        "world": {"note": "a call on nothing: how many more times here than there", "total": world.len(), "items": world.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "globals": {"note": "[name, here, there]", "total": globals.len(), "items": globals.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "problems": {"here": here.problems, "there": there.problems},
        "pending": [here.pending, there.pending],
    }))
}


