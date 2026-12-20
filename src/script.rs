//! A JASS script taken apart and run: `jass_tree` gives its functions
//! (what each calls, references, reads and sets, who calls it) and each
//! one's tree with the names that are its own taken out (parameters and
//! locals by their order, optionally the file's functions and globals
//! too), hashed, so two scripts' functions are matched by what they do
//! (a build's `war3map.j` against World Editor's). `jass_state` runs a
//! script's `config` and `main` on jass-vm with a host that has no game:
//! a virtual map, each object the game would make named by the call that
//! made it, with every call made on it, the calls on nothing, and the
//! globals' values: two scripts compared by what they leave, whatever
//! their order and names.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use jass_rs::ast::{BinOp, Expr, ExprKind, Stmt, TopLevel, UnaryOp};
use jass_vm::vm::{Host, IEEE, Outcome, Program, Stop, Thread, Ty, Value, Vm};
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
                "project": {"type": "string", "description": "A file or folder of the project whose game's scripts are used (default: the one `path` is in)"},
                "game": source::game_schema(),
                "roots": source::roots_schema(),
                "seconds": {"type": "number", "minimum": 0, "maximum": 36000, "description": "The game's time played after main (default 0: what's due at once): timers expire (their functions run, TimerStart's and TriggerRegisterTimerExpireEvent's), triggers' timer events fire (TriggerRegisterTimerEvent: elapsed time, periodic), threads that waited (TriggerSleepAction) go on, players' messages (`chat`) fire chat events, in the order of their times"},
                "renames": {"type": "boolean", "description": "With `with`: the names `with` has for what `path` names otherwise paired (by functions whose trees are the same with the file's names taken out, jass_tree's anonymize=all) and its state said with `path`'s names (default true)"},
                "machinery": {"type": "boolean", "description": "With `with`: a build's machinery compared too, its globals and the objects they hold (JassHelper's si__, st__, sa__, f__, jasshelper__, wc3-build's wcb__) (default false: left out)"},
                "players": {"type": "array", "items": {"oneOf": [{"type": "integer", "minimum": 0, "maximum": 27}, {"type": "object", "properties": {"id": {"type": "integer", "minimum": 0, "maximum": 27}, "name": {"type": "string"}, "computer": {"type": "boolean"}}, "required": ["id"]}]}, "description": "The players in the game (0 is Player 1): a number is a user named \"Player N\", or {id, name, computer}. They are PLAYING (GetPlayerSlotState), a user's or a computer's (GetPlayerController), named so (GetPlayerName); GetLocalPlayer is the first user. Every other slot is EMPTY. Default: none"},
                "chat": {"type": "array", "items": {"type": "object", "properties": {"at": {"type": "number", "minimum": 0, "description": "Seconds after main, at most `seconds` (default 0)"}, "player": {"type": "integer", "minimum": 0, "maximum": 27, "description": "A user in `players`"}, "text": {"type": "string"}}, "required": ["player", "text"]}, "description": "What players type: each message fires the chat events it matches (TriggerRegisterPlayerChatEvent of its player: the whole message if exact, else a part of it, the case ignored; \"\" any), in the order registered, with GetTriggerPlayer, GetEventPlayerChatString (what was typed), GetEventPlayerChatStringMatched (what it matched) and GetTriggerEventId ConvertPlayerEvent(96). Messages at one time go in the order given, after what main set up for that time"},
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

// ---------------------------------------------------------------- jass_tree

/// How a tree is written.
#[derive(Clone, Copy)]
pub struct Options {
    /// The file's functions and globals taken out too.
    pub all: bool,
    pub inline: bool,
    pub nulls: bool,
}

/// A function of the file and what's known of it.
pub struct Function {
    pub name: String,
    pub line: usize,
    pub signature: String,
    pub calls: Vec<String>,
    pub api: Vec<String>,
    pub refs: Vec<String>,
    pub reads: Vec<String>,
    pub sets: Vec<String>,
    pub callers: Vec<String>,
    pub tree: String,
    pub hash: String,
    /// With `anonymize: all`, the file's names the tree took out, each
    /// with what it wrote (`G0`, `F1`), by that: two equal trees pair
    /// theirs ([`renames`]).
    pub names: Vec<(String, String)>,
}

/// A script's functions, in the file's order.
pub fn functions(text: &str, o: Options) -> Result<Vec<Function>, String> {
    functions_as(text, o, jass_rs::lexer::Dialect::detect(text))
}

/// [`functions`] of a script read as `dialect` (a map's `war3map.j`:
/// strict, the game's JASS, where `this` is a name).
pub fn functions_as(text: &str, o: Options, dialect: jass_rs::lexer::Dialect) -> Result<Vec<Function>, String> {
    let program = jass_rs::parse_with(text, dialect).map_err(|e| format!("{e:?}"))?;
    let mut decls = Vec::new();
    let mut globals = HashSet::new();
    collect(&program.items, &mut decls, &mut globals);
    let names: HashSet<String> = decls.iter().map(|f| f.sig.name.clone()).collect();
    let by_name: HashMap<&str, &jass_rs::ast::FunctionDecl> = decls.iter().map(|f| (f.sig.name.as_str(), *f)).collect();
    let mut out: Vec<Function> = Vec::new();
    for f in &decls {
        let own: HashSet<String> = f.sig.params.iter().map(|p| p.name.clone()).chain(locals(&f.body)).collect();
        let mut u = Uses::default();
        for s in &f.body {
            u.stmt(s, &own);
        }
        let (mut calls, mut api) = (Vec::new(), Vec::new());
        for c in u.calls {
            if names.contains(&c) { calls.push(c) } else { api.push(c) }
        }
        let mut w = Writer { o, file: &names, by_name: &by_name, own: HashMap::new(), globals: HashMap::new(), functions: HashMap::new(), depth: 0 };
        for p in &f.sig.params {
            let k = w.own.len();
            w.own.insert(p.name.clone(), format!("P{k}"));
        }
        let head = format!(
            "function takes {} returns {}",
            if f.sig.params.is_empty() { "nothing".to_string() } else { f.sig.params.iter().enumerate().map(|(i, p)| format!("{} P{i}", p.type_name)).collect::<Vec<_>>().join(", ") },
            f.sig.returns.as_deref().unwrap_or("nothing")
        );
        let mut lines = vec![head];
        w.block(&f.body, 1, &mut lines);
        let tree = lines.join("\n");
        let mut taken: Vec<(String, String)> = w.globals.into_iter().chain(w.functions).collect();
        taken.sort_by(|a, b| a.1.cmp(&b.1));
        let mut h = std::collections::hash_map::DefaultHasher::new();
        tree.hash(&mut h);
        out.push(Function {
            name: f.sig.name.clone(),
            line: f.sig.line + 1,
            signature: format!(
                "function {} takes {} returns {}",
                f.sig.name,
                if f.sig.params.is_empty() { "nothing".to_string() } else { f.sig.params.iter().map(|p| format!("{} {}", p.type_name, p.name)).collect::<Vec<_>>().join(", ") },
                f.sig.returns.as_deref().unwrap_or("nothing")
            ),
            calls,
            api,
            refs: u.refs,
            reads: u.reads.into_iter().filter(|g| !names.contains(g)).collect(),
            sets: u.sets,
            callers: Vec::new(),
            tree,
            hash: format!("{:016x}", h.finish()),
            names: taken,
        });
    }
    // Who calls or names each.
    let mut callers: HashMap<String, Vec<String>> = HashMap::new();
    for f in &out {
        for c in f.calls.iter().chain(&f.refs) {
            let l = callers.entry(c.clone()).or_default();
            if !l.contains(&f.name) {
                l.push(f.name.clone());
            }
        }
    }
    for f in &mut out {
        f.callers = callers.remove(&f.name).unwrap_or_default();
    }
    Ok(out)
}

fn collect<'a>(items: &'a [TopLevel], decls: &mut Vec<&'a jass_rs::ast::FunctionDecl>, globals: &mut HashSet<String>) {
    for it in items {
        match it {
            TopLevel::Function(f) => decls.push(f),
            TopLevel::Globals(g) => globals.extend(g.iter().map(|g| g.name.clone())),
            TopLevel::Global(g) => {
                globals.insert(g.name.clone());
            }
            TopLevel::Library(l) => collect(&l.items, decls, globals),
            _ => {}
        }
    }
}

fn locals(body: &[Stmt]) -> Vec<String> {
    body.iter().filter_map(|s| if let Stmt::Local { name, .. } = s { Some(name.clone()) } else { None }).collect()
}

fn push(l: &mut Vec<String>, s: &str) {
    if !l.iter().any(|x| x == s) {
        l.push(s.to_string());
    }
}

#[derive(Default)]
struct Uses {
    calls: Vec<String>,
    refs: Vec<String>,
    reads: Vec<String>,
    sets: Vec<String>,
}

impl Uses {
    fn stmt(&mut self, s: &Stmt, own: &HashSet<String>) {
        match s {
            Stmt::Local { initializer, .. } => {
                if let Some(e) = initializer {
                    self.expr(e, own)
                }
            }
            Stmt::Set { name, index, value, .. } => {
                if !own.contains(name) {
                    push(&mut self.sets, name);
                }
                if let Some(i) = index {
                    self.expr(i, own)
                }
                self.expr(value, own);
            }
            Stmt::Call { name, args, .. } => {
                push(&mut self.calls, name);
                args.iter().for_each(|a| self.expr(a, own));
            }
            Stmt::If { branches, else_branch, .. } | Stmt::StaticIf { branches, else_branch, .. } => {
                for (c, b) in branches {
                    self.expr(c, own);
                    b.iter().for_each(|s| self.stmt(s, own));
                }
                else_branch.iter().flatten().for_each(|s| self.stmt(s, own));
            }
            Stmt::Loop { body, .. } => body.iter().for_each(|s| self.stmt(s, own)),
            Stmt::ExitWhen { cond, .. } => self.expr(cond, own),
            Stmt::Return { value, .. } => {
                if let Some(e) = value {
                    self.expr(e, own)
                }
            }
            Stmt::Debug { stmt, .. } => self.stmt(stmt, own),
            Stmt::SetMember { target, index, value, .. } => {
                self.expr(target, own);
                if let Some(i) = index {
                    self.expr(i, own)
                }
                self.expr(value, own);
            }
            Stmt::CallMethod { call, .. } => self.expr(call, own),
        }
    }

    fn expr(&mut self, e: &Expr, own: &HashSet<String>) {
        match &e.kind {
            ExprKind::Var(n) | ExprKind::ArrayAccess(n, _) if !own.contains(n) => push(&mut self.reads, n),
            ExprKind::Call(n, _) => push(&mut self.calls, n),
            ExprKind::FuncRef(n) => push(&mut self.refs, n),
            _ => {}
        }
        for c in e.children() {
            self.expr(c, own);
        }
    }
}

/// Writes a function's tree.
struct Writer<'a> {
    o: Options,
    file: &'a HashSet<String>,
    by_name: &'a HashMap<&'a str, &'a jass_rs::ast::FunctionDecl>,
    own: HashMap<String, String>,
    globals: HashMap<String, String>,
    functions: HashMap<String, String>,
    /// Inlining's depth (a chain of them; a cycle stops).
    depth: usize,
}

fn mk(kind: ExprKind) -> Expr {
    Expr::new(kind, parser_rs::Span::whole_line(0))
}

/// What a function taking nothing gives, when that's all it does: `return
/// e`, or guards and a last `return` (World Editor's conditions).
fn value_of(f: &jass_rs::ast::FunctionDecl) -> Option<Expr> {
    if !f.sig.params.is_empty() || f.sig.returns.is_none() {
        return None;
    }
    let body: Vec<&Stmt> = f.body.iter().collect();
    let (last, guards) = body.split_last()?;
    let Stmt::Return { value: Some(end), .. } = last else { return None };
    let mut chain = Vec::new();
    for g in guards {
        let Stmt::If { branches, else_branch: None, .. } = g else { return None };
        let [(c, then)] = branches.as_slice() else { return None };
        let [Stmt::Return { value: Some(Expr { kind: ExprKind::BoolLiteral(b), .. }), .. }] = then.as_slice() else { return None };
        chain.push((c.clone(), *b));
    }
    if chain.is_empty() {
        return Some(end.clone());
    }
    let ExprKind::BoolLiteral(_) = end.kind else { return None };
    let mut r = end.clone();
    for (c, b) in chain.into_iter().rev() {
        r = match (b, &r.kind) {
            (true, ExprKind::BoolLiteral(false)) => c,
            (true, _) => mk(ExprKind::Binary(Box::new(c), BinOp::Or, Box::new(r))),
            (false, ExprKind::BoolLiteral(true)) => mk(ExprKind::Unary(UnaryOp::Not, Box::new(c))),
            (false, _) => mk(ExprKind::Binary(Box::new(mk(ExprKind::Unary(UnaryOp::Not, Box::new(c)))), BinOp::And, Box::new(r))),
        };
    }
    Some(r)
}

fn op(o: BinOp) -> &'static str {
    match o {
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Mod => "%",
        BinOp::Eq => "==",
        BinOp::NotEq => "!=",
        BinOp::Gt => ">",
        BinOp::Lt => "<",
        BinOp::GtEq => ">=",
        BinOp::LtEq => "<=",
        BinOp::And => "and",
        BinOp::Or => "or",
    }
}

impl Writer<'_> {
    fn var(&mut self, n: &str) -> String {
        if let Some(x) = self.own.get(n) {
            return x.clone();
        }
        if self.o.all && !self.file.contains(n) {
            let k = self.globals.len();
            return self.globals.entry(n.to_string()).or_insert_with(|| format!("G{k}")).clone();
        }
        n.to_string()
    }

    fn function(&mut self, n: &str) -> String {
        if self.o.all && self.file.contains(n) {
            let k = self.functions.len();
            return self.functions.entry(n.to_string()).or_insert_with(|| format!("F{k}")).clone();
        }
        n.to_string()
    }

    fn expr(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::IntLiteral(i) => i.to_string(),
            ExprKind::RealLiteral(r) => format!("{:?}", *r as f32),
            // A function's name as a string (`ExecuteFunc("F")`): its, taken out.
            ExprKind::StringLiteral(s) if self.o.all && self.file.contains(s.as_str()) => format!("{:?}", self.function(s)),
            ExprKind::StringLiteral(s) => format!("{s:?}"),
            ExprKind::BoolLiteral(b) => b.to_string(),
            ExprKind::Null => "null".into(),
            ExprKind::Var(n) => self.var(n),
            ExprKind::ArrayAccess(n, i) => format!("{}[{}]", self.var(n), self.expr(i)),
            ExprKind::Call(n, args) => {
                if self.o.inline && args.is_empty() && self.depth < 8 {
                    if let Some(v) = self.by_name.get(n.as_str()).and_then(|f| value_of(f)) {
                        self.depth += 1;
                        let s = self.expr(&v);
                        self.depth -= 1;
                        return s;
                    }
                }
                let a: Vec<String> = args.iter().map(|a| self.expr(a)).collect();
                format!("{}({})", self.function(n), a.join(", "))
            }
            ExprKind::FuncRef(n) => format!("function {}", self.function(n)),
            ExprKind::Unary(UnaryOp::Not, x) => match &x.kind {
                ExprKind::Unary(UnaryOp::Not, y) => self.expr(y),
                // A call inlined to a `not` comes back as text: `not (not x)`.
                _ => {
                    let inner = self.expr(x);
                    match inner.strip_prefix("(not ").and_then(|s| s.strip_suffix(')')) {
                        Some(y) => y.to_string(),
                        None => format!("(not {inner})"),
                    }
                }
            },
            ExprKind::Unary(UnaryOp::Neg, x) => format!("(-{})", self.expr(x)),
            ExprKind::Unary(UnaryOp::Plus, x) => self.expr(x),
            ExprKind::Binary(a, o, b) => format!("({} {} {})", self.expr(a), op(*o), self.expr(b)),
            ExprKind::This => "this".into(),
            ExprKind::ThisType => "thistype".into(),
            ExprKind::Super => "super".into(),
            ExprKind::Member(x, n) => format!("{}.{n}", self.expr(x)),
            ExprKind::MethodCall(x, n, args) => {
                let a: Vec<String> = args.iter().map(|a| self.expr(a)).collect();
                format!("{}.{n}({})", self.expr(x), a.join(", "))
            }
            ExprKind::Index(a, i) => format!("{}[{}]", self.expr(a), self.expr(i)),
        }
    }

    fn block(&mut self, body: &[Stmt], depth: usize, out: &mut Vec<String>) {
        let pad = "    ".repeat(depth);
        for s in body {
            match s {
                Stmt::Local { type_name, is_array, name, initializer, .. } => {
                    let k = self.own.len();
                    self.own.insert(name.clone(), format!("L{k}"));
                    // `= null` is the same as none unless nulls are kept.
                    let init = initializer.as_ref().filter(|e| self.o.nulls || e.kind != ExprKind::Null).map(|e| format!(" = {}", self.expr(e))).unwrap_or_default();
                    out.push(format!("{pad}local {type_name}{} L{k}{init}", if *is_array { " array" } else { "" }));
                }
                Stmt::Set { name, index, op: o, value, .. } => {
                    if !self.o.nulls && index.is_none() && o.is_none() && self.own.contains_key(name) && value.kind == ExprKind::Null {
                        continue;
                    }
                    let target = match index {
                        Some(i) => format!("{}[{}]", self.var(name), self.expr(i)),
                        None => self.var(name),
                    };
                    let v = self.expr(value);
                    let set = match o {
                        Some(o) => format!("{}=", op(*o)),
                        None => "=".into(),
                    };
                    out.push(format!("{pad}set {target} {set} {v}"));
                }
                Stmt::Call { name, args, .. } => {
                    let a: Vec<String> = args.iter().map(|a| self.expr(a)).collect();
                    out.push(format!("{pad}call {}({})", self.function(name), a.join(", ")));
                }
                Stmt::If { branches, else_branch, .. } | Stmt::StaticIf { branches, else_branch, .. } => {
                    for (i, (c, b)) in branches.iter().enumerate() {
                        let c = self.expr(c);
                        out.push(format!("{pad}{} {c} then", if i == 0 { "if" } else { "elseif" }));
                        self.block(b, depth + 1, out);
                    }
                    if let Some(e) = else_branch.as_ref().filter(|e| !e.is_empty()) {
                        out.push(format!("{pad}else"));
                        self.block(e, depth + 1, out);
                    }
                    out.push(format!("{pad}endif"));
                }
                Stmt::Loop { body, .. } => {
                    out.push(format!("{pad}loop"));
                    self.block(body, depth + 1, out);
                    out.push(format!("{pad}endloop"));
                }
                Stmt::ExitWhen { cond, .. } => {
                    let c = self.expr(cond);
                    out.push(format!("{pad}exitwhen {c}"));
                }
                Stmt::Return { value, .. } => {
                    let v = value.as_ref().map(|e| format!(" {}", self.expr(e))).unwrap_or_default();
                    out.push(format!("{pad}return{v}"));
                }
                Stmt::Debug { stmt, .. } => {
                    let mut inner = Vec::new();
                    self.block(std::slice::from_ref(&**stmt), depth, &mut inner);
                    out.extend(inner.into_iter().map(|l| format!("{pad}debug {}", l.trim_start())));
                }
                Stmt::SetMember { target, index, value, .. } => {
                    let t = self.expr(target);
                    let i = index.as_ref().map(|i| format!("[{}]", self.expr(i))).unwrap_or_default();
                    let v = self.expr(value);
                    out.push(format!("{pad}set {t}{i} = {v}"));
                }
                Stmt::CallMethod { call, .. } => {
                    let c = self.expr(call);
                    out.push(format!("{pad}call {c}"));
                }
            }
        }
    }
}

/// Lines of `a` and `b` as a unified difference's (`-`, `+`, ` `).
pub fn line_diff(a: &str, b: &str) -> Vec<String> {
    let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
    if a.len() * b.len() > 4_000_000 {
        return vec!["(too long to compare line by line)".into()];
    }
    // The longest common subsequence, from the end.
    let mut l = vec![vec![0u32; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            l[i][j] = if a[i] == b[j] { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push(format!(" {}", a[i]));
            i += 1;
            j += 1;
        } else if i < a.len() && (j == b.len() || l[i + 1][j] >= l[i][j + 1]) {
            out.push(format!("-{}", a[i]));
            i += 1;
        } else {
            out.push(format!("+{}", b[j]));
            j += 1;
        }
    }
    out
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
    let theirs: HashMap<&str, &Function> = there.iter().map(|f| (f.name.as_str(), f)).collect();
    let mine: HashMap<&str, &Function> = here.iter().map(|f| (f.name.as_str(), f)).collect();
    let (mut same, mut changed, mut only_here) = (Vec::new(), Vec::new(), Vec::new());
    for f in &here {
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
    Ok(json!({
        "here": here.len(),
        "there": there.len(),
        "same": same.len(),
        "changed": cut(changed),
        "moved": {"total": moved.len(), "items": moved.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "only_here": cut(gone),
        "only_there": cut(came),
    }))
}

// --------------------------------------------------------------- jass_state

/// A native's argument as kept: a value written out, an object.
#[derive(Clone)]
enum Arg {
    Text(String),
    Object(u32),
}

/// A native's call.
#[derive(Clone)]
struct Call {
    native: String,
    args: Vec<Arg>,
}

/// An object a native made.
struct Object {
    /// The call that made it.
    made: Call,
    calls: Vec<Call>,
    /// The number it was made of: `Player(n)`'s, `ConvertUnitType(n)`'s.
    number: Option<i32>,
    /// A group's units, a force's players.
    members: Vec<u32>,
}

/// What's on the map: a unit, a destructable, an item.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Unit,
    Destructable,
    Item,
}

#[derive(Clone, Copy)]
struct Widget {
    kind: Kind,
    /// Its type's rawcode.
    ty: i32,
    x: f32,
    y: f32,
    facing: f32,
    /// A unit's owner (the player's object).
    owner: u32,
    alive: bool,
}

/// A timer: running from `start` for `timeout` (a paused one keeps
/// `left`); `turn` counts its starts, so an expiry queued for an older
/// start is let go.
#[derive(Clone, Copy, Default)]
struct Timer {
    timeout: f64,
    periodic: bool,
    code: Option<u32>,
    start: f64,
    running: bool,
    left: f64,
    turn: u64,
}

/// An event a trigger was registered for, of those the host makes.
#[derive(Clone)]
enum Registered {
    /// `TriggerRegisterUnitEvent(t, u, EVENT_UNIT_DEATH)`.
    UnitDeath(u32),
    /// `TriggerRegisterPlayerUnitEvent(t, p, EVENT_PLAYER_UNIT_DEATH, f)`.
    PlayerUnitDeath { player: u32, filter: Option<u32> },
    /// `TriggerRegisterDeathEvent(t, w)`: a unit's or destructable's.
    WidgetDeath(u32),
    /// `TriggerRegisterEnterRegion`, `TriggerRegisterLeaveRegion`.
    Region { region: u32, filter: Option<u32>, enter: bool },
    /// `TriggerRegisterPlayerChatEvent(t, p, text, exact)`.
    Chat { player: u32, text: String, exact: bool },
}

/// An event's responses (GetTriggerUnit ...): none outside one.
#[derive(Clone, Copy, Default)]
struct Responses {
    unit: u32,
    widget: u32,
    player: u32,
    region: u32,
    event: u32,
    /// A chat event's: what was typed and what it matched (by
    /// [`Virtual::said`], 1 the first).
    said: u32,
}

/// What happens at a time.
enum Event {
    /// A timer's expiry (its turn).
    Timer(u32, u64),
    /// A thread waking.
    Wake(Thread),
    /// A trigger's timer event (`TriggerRegisterTimerEvent`).
    Periodic { trigger: u32, timeout: f64, periodic: bool },
    /// A player typed a chat message.
    Chat(Said),
}

/// A map without the game: what natives were asked.
#[derive(Default)]
pub struct Virtual {
    objects: Vec<Object>,
    /// Natives that only read: their call's object (by the objects' ids).
    same: HashMap<String, u32>,
    /// The calls on no object.
    world: Vec<Call>,
    /// A boolexpr's function.
    codes: HashMap<u32, u32>,
    actions: HashMap<u32, Vec<u32>>,
    conditions: HashMap<u32, Vec<u32>>,
    /// Triggers disabled or destroyed.
    off: HashSet<u32>,
    /// Timers' triggers (`TriggerRegisterTimerExpireEvent`).
    on_expire: HashMap<u32, Vec<u32>>,
    widgets: HashMap<u32, Widget>,
    locations: HashMap<u32, (f32, f32)>,
    rects: HashMap<u32, [f32; 4]>,
    timers: HashMap<u32, Timer>,
    /// ForGroup's unit, a filter's, ForForce's player: the innermost last.
    enumerated: Vec<u32>,
    /// The trigger running, the timer expired: the innermost last.
    triggering: Vec<u32>,
    /// Triggers' events the host makes, in the order registered.
    registered: Vec<(u32, Registered)>,
    /// Regions: their rects (a cell one of 32).
    regions: HashMap<u32, Vec<[f32; 4]>>,
    /// The event's responses: the innermost last (TriggerExecute keeps
    /// its caller's, as the game).
    responses: Vec<Responses>,
    expired: Vec<u32>,
    /// The game's time (seconds) and what's to come, by time then order.
    now: f64,
    queue: BTreeMap<(u64, u64), Event>,
    order: u64,
    /// TriggerSleepAction's waking time for the thread that just waited.
    sleep: Option<f64>,
    pub problems: Vec<String>,
    /// Threads run inside natives deep.
    depth: usize,
    /// Hashtables' values: by table, parent key, child key and kind (the
    /// game keeps an integer, a real, a boolean, a string and a handle
    /// under one key apart: `LoadInteger` after `SaveReal` gives 0).
    tables: HashMap<(u32, i32, i32, Slot), Value>,
    /// The players in the game ([`Seat`]); every other slot is empty.
    seats: Vec<Seat>,
    /// Chat events' strings: what was typed, what it matched.
    said: Vec<(String, String)>,
}

/// The game a map script is run in: `seconds` of its time after main,
/// its players ([`Seat`]), what they type ([`Said`]).
#[derive(Clone, Debug, Default)]
pub struct Game {
    pub seconds: f64,
    pub seats: Vec<Seat>,
    pub chat: Vec<Said>,
}

/// A chat message: `text` typed by player `player` at `at` seconds after
/// main.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub at: f64,
    pub player: i32,
    pub text: String,
}

/// Whether a chat event registered for `wanted` fires on `typed`: the
/// whole message (exact) or a part of it, the case ignored, as the game;
/// "" any message.
fn chat_matches(typed: &str, wanted: &str, exact: bool) -> bool {
    let (t, w) = (typed.to_lowercase(), wanted.to_lowercase());
    if exact { t == w } else { t.contains(&w) }
}

/// A player in the game the map is run in: its number (0 is Player 1),
/// its name, whether a computer plays it (else a user).
#[derive(Clone, Debug, PartialEq)]
pub struct Seat {
    pub id: i32,
    pub name: String,
    pub computer: bool,
}

impl Seat {
    /// A user playing `id`, named as the game names a player without one.
    pub fn user(id: i32) -> Seat {
        Seat { id, name: format!("Player {}", id + 1), computer: false }
    }
}

/// A hashtable's kinds of value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Slot {
    Integer,
    Real,
    Boolean,
    Str,
    Handle,
}

/// The slot a hashtable native's name says (`SaveInteger`, `LoadUnitHandle`,
/// `HaveSavedString`, `RemoveSavedHandle` ...), after its verb.
fn slot(rest: &str) -> Option<Slot> {
    Some(match rest {
        "Integer" => Slot::Integer,
        "Real" => Slot::Real,
        "Boolean" => Slot::Boolean,
        "Str" | "String" => Slot::Str,
        _ if rest.ends_with("Handle") => Slot::Handle,
        _ => return None,
    })
}

const LIMIT: u32 = 50_000_000;
/// Events at most (a periodic timer of 0 seconds would never end).
const EVENTS: usize = 2_000_000;

fn real(v: &Value) -> f32 {
    if let Value::Real(r) = v { f32::from_bits(*r) } else { 0.0 }
}

fn int(v: &Value) -> i32 {
    if let Value::Int(i) = v { *i } else { 0 }
}

fn string(v: &Value) -> Option<String> {
    if let Value::Str(Some(s)) = v { Some(String::from_utf8_lossy(s).into_owned()) } else { None }
}

fn str_value(s: &str) -> Value {
    Value::Str(Some(s.as_bytes().into()))
}

fn real_value(x: f32) -> Value {
    Value::Real(x.to_bits())
}

/// Natives whose calls aren't the state: a group's or force's members
/// (its members at the end are), an enumeration (what its function does
/// is), and letting a temporary object go (a build may let go what World
/// Editor's script leaks).
fn bookkeeping(name: &str) -> bool {
    matches!(
        name,
        "GroupAddUnit" | "GroupRemoveUnit" | "GroupClear" | "ForGroup" | "ForceAddPlayer" | "ForceRemovePlayer" | "ForceClear" | "ForForce" | "DestroyGroup" | "DestroyForce" | "RemoveLocation" | "RemoveRect" | "DestroyBoolExpr" | "DestroyCondition" | "DestroyFilter" | "EnumDestructablesInRect" | "EnumItemsInRect"
    ) || name.starts_with("GroupEnum")
}

/// Natives that give what's asked of the game, not a new object.
fn reads(name: &str) -> bool {
    ["Get", "Convert", "Is", "Load", "Player", "Have", "Count", "Timer"].iter().any(|p| name.starts_with(p)) || name == "OrderId"
}

fn arg(vm: &Vm, v: &Value) -> Arg {
    Arg::Text(match v {
        Value::Int(i) => i.to_string(),
        Value::Real(r) => format!("{:?}", f32::from_bits(*r)),
        Value::Bool(b) => b.to_string(),
        Value::Str(None) | Value::Handle(0) | Value::Code(None) => "null".into(),
        Value::Str(Some(s)) => format!("{:?}", String::from_utf8_lossy(s)),
        Value::Handle(h) => return Arg::Object(*h),
        Value::Code(Some(f)) => format!("function {}", vm.program.functions[*f as usize].name),
        Value::Object(_) => "object".into(),
        Value::Unset => "unset".into(),
    })
}

fn render(c: &Call, names: &[String]) -> String {
    let a: Vec<&str> = c
        .args
        .iter()
        .map(|a| match a {
            Arg::Text(t) => t.as_str(),
            Arg::Object(h) => names.get(*h as usize - 1).map_or("?", String::as_str),
        })
        .collect();
    format!("{}({})", c.native, a.join(", "))
}

/// A time as the queue's key (microseconds).
fn at(t: f64) -> u64 {
    (t.max(0.0) * 1e6).round() as u64
}

impl Virtual {
    fn object(&mut self, made: Call) -> u32 {
        self.objects.push(Object { made, calls: Vec::new(), number: None, members: Vec::new() });
        self.objects.len() as u32
    }

    fn members(&self, h: Option<&u32>) -> Vec<u32> {
        h.map(|h| self.objects[*h as usize - 1].members.clone()).unwrap_or_default()
    }

    fn seat(&self, h: Option<&u32>) -> Option<&Seat> {
        let id = self.number(h)?;
        self.seats.iter().find(|s| s.id == id)
    }

    fn number(&self, h: Option<&u32>) -> Option<i32> {
        h.and_then(|h| self.objects[*h as usize - 1].number)
    }

    fn at_time(&mut self, t: f64, e: Event) {
        self.order += 1;
        self.queue.insert((at(t), self.order), e);
    }

    /// Runs `f` with `args` till it ends, waits (kept) or fails (said).
    fn run(&mut self, vm: &Vm, f: u32, args: Vec<Value>, what: &str) -> Option<Value> {
        if self.depth > 64 {
            self.problems.push(format!("{what}: threads run inside natives 64 deep: {} not run", vm.program.functions[f as usize].name));
            return None;
        }
        self.depth += 1;
        let mut t = vm.thread(f, args, self);
        let o = vm.run(&mut t, self, LIMIT);
        self.depth -= 1;
        self.outcome(o, t, what)
    }

    fn outcome(&mut self, o: Outcome, t: Thread, what: &str) -> Option<Value> {
        match o {
            Outcome::Done(v) => Some(v),
            Outcome::Slept => {
                let when = self.sleep.take().unwrap_or(self.now);
                self.at_time(when, Event::Wake(t));
                None
            }
            Outcome::Limit => {
                self.problems.push(format!("{what}: {LIMIT} operations: stopped"));
                None
            }
            Outcome::Aborted => None,
            Outcome::Fault(f) => {
                self.problems.push(format!("{what}: {f:?}"));
                None
            }
        }
    }

    /// Runs `f` once for each of `members`, each its enumerated one.
    fn each(&mut self, vm: &Vm, f: Option<u32>, members: Vec<u32>, what: &str) {
        let Some(f) = f else { return };
        for m in members {
            self.enumerated.push(m);
            self.run(vm, f, Vec::new(), what);
            self.enumerated.pop();
        }
    }

    /// The widgets of `kind` that `place` takes, those `filter` (a
    /// boolexpr) passes: in the map's order, by place (x, then y, then
    /// type): never by when they were made, which a build may change.
    fn found(&mut self, vm: &Vm, kind: Kind, place: impl Fn(&Widget) -> bool, filter: Option<u32>, what: &str) -> Vec<u32> {
        let mut all: Vec<(u32, Widget)> = self.widgets.iter().filter(|(_, w)| w.kind == kind && place(w)).map(|(h, w)| (*h, *w)).collect();
        all.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(a.1.y.total_cmp(&b.1.y)).then(a.1.ty.cmp(&b.1.ty)).then(a.0.cmp(&b.0)));
        let test = filter.and_then(|b| self.codes.get(&b).copied());
        let mut out = Vec::new();
        for (h, _) in all {
            let pass = match test {
                None => true,
                Some(f) => {
                    self.enumerated.push(h);
                    let v = self.run(vm, f, Vec::new(), what);
                    self.enumerated.pop();
                    v == Some(Value::Bool(true))
                }
            };
            if pass {
                out.push(h);
            }
        }
        out
    }

    fn widget(&mut self, h: u32, kind: Kind, ty: i32, x: f32, y: f32, facing: f32, owner: u32, alive: bool) {
        self.widgets.insert(h, Widget { kind, ty, x, y, facing, owner, alive });
    }

    fn location(&self, h: Option<&u32>) -> (f32, f32) {
        h.and_then(|h| self.locations.get(h)).copied().unwrap_or((0.0, 0.0))
    }

    fn rect(&self, h: Option<&u32>) -> [f32; 4] {
        h.and_then(|h| self.rects.get(h)).copied().unwrap_or([0.0; 4])
    }

    /// The object of `Convert*(n)` (common.j's constants are made of it).
    fn converted(&mut self, native: &str, n: i32) -> u32 {
        let key = format!("{native}({n})");
        if let Some(&o) = self.same.get(&key) {
            return o;
        }
        let o = self.object(Call { native: native.into(), args: vec![Arg::Text(n.to_string())] });
        self.objects[o as usize - 1].number = Some(n);
        self.same.insert(key, o);
        o
    }

    /// Whether object `h` is `native(n)`.
    fn is(&self, h: Option<u32>, native: &str, n: i32) -> bool {
        h.is_some_and(|h| {
            let o = &self.objects[h as usize - 1];
            o.made.native == native && o.number == Some(n)
        })
    }

    /// Whether a filter (a boolexpr, none: all) passes `h`.
    fn passes(&mut self, vm: &Vm, filter: Option<u32>, h: u32, what: &str) -> bool {
        let Some(f) = filter.and_then(|b| self.codes.get(&b).copied()) else { return true };
        self.enumerated.push(h);
        let v = self.run(vm, f, Vec::new(), what);
        self.enumerated.pop();
        v == Some(Value::Bool(true))
    }

    fn in_region(&self, region: u32, x: f32, y: f32) -> bool {
        self.regions.get(&region).is_some_and(|l| l.iter().any(|b| x >= b[0] && y >= b[1] && x <= b[2] && y <= b[3]))
    }

    /// Fires `t` with these responses.
    fn fire_with(&mut self, vm: &Vm, t: u32, r: Responses, what: &str) {
        self.responses.push(r);
        self.fire(vm, t, what);
        self.responses.pop();
    }

    /// A widget died: the triggers of its death fire (the unit's, its
    /// owner's units', the widget's), in the order registered.
    fn died(&mut self, vm: &Vm, h: u32) {
        let Some(w) = self.widgets.get_mut(&h) else { return };
        if !w.alive {
            return;
        }
        w.alive = false;
        let w = *w;
        for (t, reg) in self.registered.clone() {
            let (fires, event) = match reg {
                Registered::UnitDeath(u) => (u == h, self.converted("ConvertUnitEvent", 53)),
                Registered::PlayerUnitDeath { player, filter } => {
                    (w.kind == Kind::Unit && w.owner == player && self.passes(vm, filter, h, "a death event's filter"), self.converted("ConvertPlayerUnitEvent", 20))
                }
                Registered::WidgetDeath(x) => (x == h, self.converted("ConvertWidgetEvent", 89)),
                Registered::Region { .. } | Registered::Chat { .. } => (false, 0),
            };
            if fires {
                let unit = if w.kind == Kind::Unit { h } else { 0 };
                self.fire_with(vm, t, Responses { unit, widget: h, player: if unit != 0 { w.owner } else { 0 }, event, ..Default::default() }, "a death event");
            }
        }
    }

    /// A unit came to its place from `from` (none: made there): the
    /// regions it entered and left fire their triggers.
    fn moved(&mut self, vm: &Vm, h: u32, from: Option<(f32, f32)>) {
        let Some(w) = self.widgets.get(&h).copied() else { return };
        if w.kind != Kind::Unit {
            return;
        }
        for (t, reg) in self.registered.clone() {
            let Registered::Region { region, filter, enter } = reg else { continue };
            let was = from.is_some_and(|(x, y)| self.in_region(region, x, y));
            let is = self.in_region(region, w.x, w.y);
            if was != is && is == enter && self.passes(vm, filter, h, "a region event's filter") {
                let event = self.converted("ConvertGameEvent", if enter { 5 } else { 6 });
                self.fire_with(vm, t, Responses { unit: h, widget: h, player: w.owner, region, event, ..Default::default() }, "a region event");
            }
        }
    }

    /// A player typed a message: the chat events it matches fire, in the
    /// order registered (a player who left or isn't in the game: none).
    fn chatted(&mut self, vm: &Vm, s: &Said) {
        let p = self.converted("Player", s.player);
        let event = self.converted("ConvertPlayerEvent", 96);
        for (t, reg) in self.registered.clone() {
            let Registered::Chat { player, text, exact } = reg else { continue };
            if player == p && chat_matches(&s.text, &text, exact) {
                self.said.push((s.text.clone(), text));
                let said = self.said.len() as u32;
                self.fire_with(vm, t, Responses { player: p, event, said, ..Default::default() }, "a chat event");
            }
        }
    }

    /// A trigger fired by an event: its conditions, then (all true) its
    /// actions; nothing while it's off.
    fn fire(&mut self, vm: &Vm, t: u32, what: &str) {
        if self.off.contains(&t) {
            return;
        }
        self.triggering.push(t);
        let mut pass = true;
        for f in self.conditions.get(&t).cloned().unwrap_or_default() {
            if self.run(vm, f, Vec::new(), what) != Some(Value::Bool(true)) {
                pass = false;
            }
        }
        if pass {
            for f in self.actions.get(&t).cloned().unwrap_or_default() {
                self.run(vm, f, Vec::new(), what);
            }
        }
        self.triggering.pop();
    }

    /// The time till the queue's next event, played up to `end`.
    fn play(&mut self, vm: &Vm, end: f64) {
        let mut count = 0;
        while let Some((&(t, k), _)) = self.queue.iter().next() {
            if t > at(end) {
                break;
            }
            count += 1;
            if count > EVENTS {
                self.problems.push(format!("{EVENTS} events by {:.3} s: stopped", self.now));
                break;
            }
            let e = self.queue.remove(&(t, k)).unwrap();
            self.now = t as f64 / 1e6;
            match e {
                Event::Wake(mut th) => {
                    let o = vm.run(&mut th, self, LIMIT);
                    self.outcome(o, th, "a thread that waited");
                }
                Event::Timer(h, turn) => {
                    let Some(mut tm) = self.timers.get(&h).copied() else { continue };
                    if tm.turn != turn || !tm.running {
                        continue;
                    }
                    if tm.periodic {
                        tm.start = self.now;
                        self.timers.insert(h, tm);
                        self.at_time(self.now + tm.timeout.max(0.0001), Event::Timer(h, turn));
                    } else {
                        tm.running = false;
                        tm.left = 0.0;
                        self.timers.insert(h, tm);
                    }
                    self.expired.push(h);
                    self.responses.push(Responses::default());
                    if let Some(f) = tm.code {
                        self.run(vm, f, Vec::new(), "a timer's function");
                    }
                    for trig in self.on_expire.get(&h).cloned().unwrap_or_default() {
                        self.fire(vm, trig, "a timer's trigger");
                    }
                    self.responses.pop();
                    self.expired.pop();
                }
                Event::Chat(s) => self.chatted(vm, &s),
                Event::Periodic { trigger, timeout, periodic } => {
                    self.fire_with(vm, trigger, Responses::default(), "a trigger's timer event");
                    if periodic {
                        self.at_time(self.now + timeout.max(0.0001), Event::Periodic { trigger, timeout, periodic });
                    }
                }
            }
        }
        self.now = self.now.max(end);
    }

    /// The pure natives, worked out.
    fn worked_out(name: &str, a: &[Value]) -> Option<Value> {
        let r = |i: usize| a.get(i).map(real).unwrap_or(0.0);
        let i = |k: usize| a.get(k).map(int).unwrap_or(0);
        let f = real_value;
        Some(match name {
            "I2S" => str_value(&i(0).to_string()),
            "R2S" => str_value(&format!("{:.3}", r(0))),
            "R2SW" => str_value(&format!("{:.*}", i(2).max(0) as usize, r(0))),
            "I2R" => f(i(0) as f32),
            "R2I" => Value::Int(r(0) as i32),
            "S2I" => Value::Int(a.first().and_then(string).and_then(|s| s.trim().parse().ok()).unwrap_or(0)),
            "S2R" => f(a.first().and_then(string).and_then(|s| s.trim().parse().ok()).unwrap_or(0.0)),
            "StringLength" => Value::Int(a.first().and_then(string).map_or(0, |s| s.len() as i32)),
            "StringCase" => {
                let s = a.first().and_then(string).unwrap_or_default();
                str_value(&if matches!(a.get(1), Some(Value::Bool(true))) { s.to_uppercase() } else { s.to_lowercase() })
            }
            "SubString" => {
                let s = a.first().and_then(string).unwrap_or_default();
                let (from, to) = (i(1).max(0) as usize, (i(2).max(0) as usize).min(s.len()));
                str_value(s.get(from.min(to)..to).unwrap_or(""))
            }
            "Sin" => f(r(0).sin()),
            "Cos" => f(r(0).cos()),
            "Tan" => f(r(0).tan()),
            "Asin" => f(r(0).asin()),
            "Acos" => f(r(0).acos()),
            "Atan" => f(r(0).atan()),
            "Atan2" => f(r(0).atan2(r(1))),
            "SquareRoot" => f(r(0).max(0.0).sqrt()),
            "Pow" => f(r(0).powf(r(1))),
            "Deg2Rad" => f(r(0).to_radians()),
            "Rad2Deg" => f(r(0).to_degrees()),
            // The game's: Storm's SStrHash2 of the text made upper case.
            "StringHash" => Value::Int(match a.first() {
                Some(Value::Str(Some(s))) => jass_rs::string_hash::string_hash(s),
                _ => 0,
            }),
            "GetRandomInt" => Value::Int(i(0).min(i(1))),
            "GetRandomReal" => f(r(0).min(r(1))),
            _ => return None,
        })
    }
}

impl Host for Virtual {
    fn native(&mut self, vm: &Vm, n: u32, args: Vec<Value>) -> Result<Value, Stop> {
        let native = &vm.program.natives[n as usize];
        let (mut name, returns) = (native.name.clone(), native.returns);
        let mut args = args;
        if let Some(v) = Self::worked_out(&name, &args) {
            return Ok(v);
        }
        // The local player: the first user in the game, else player 0.
        if name == "GetLocalPlayer" {
            let id = self.seats.iter().find(|s| !s.computer).map_or(0, |s| s.id);
            (name, args) = ("Player".into(), vec![Value::Int(id)]);
        }
        let call = Call { native: name.clone(), args: args.iter().map(|a| arg(vm, a)).collect() };
        let what = || render(&call, &[]);
        let handles: Vec<u32> = args.iter().filter_map(|a| if let Value::Handle(h) = a { (*h != 0).then_some(*h) } else { None }).collect();
        let h = |k: usize| match args.get(k) {
            Some(Value::Handle(h)) if *h != 0 => Some(*h),
            _ => None,
        };
        let code = |k: usize| match args.get(k) {
            Some(Value::Code(Some(f))) => Some(*f),
            _ => None,
        };
        let r = |k: usize| args.get(k).map(real).unwrap_or(0.0);
        let i = |k: usize| args.get(k).map(int).unwrap_or(0);
        let w = |s: &Self, k: usize| h(k).and_then(|h| s.widgets.get(&h).copied());
        // What's done after the call is kept: a death, a move.
        let mut dies: Option<u32> = None;
        let mut came: Option<(f32, f32)> = None;
        let value = match name.as_str() {
            "TriggerSleepAction" => {
                self.sleep = Some(self.now + r(0).max(0.0) as f64);
                return Err(Stop::Sleep(Value::Unset));
            }
            "ExecuteFunc" => {
                match args.first().and_then(string).and_then(|s| vm.program.function(&s)) {
                    Some(f) => {
                        self.run(vm, f, Vec::new(), &what());
                    }
                    None => self.problems.push(format!("{}: no such function", what())),
                }
                Value::Unset
            }
            "Condition" | "Filter" => {
                let o = self.object(call);
                if let Some(f) = code(0) {
                    self.codes.insert(o, f);
                }
                return Ok(Value::Handle(o));
            }
            // Triggers.
            "TriggerAddAction" => {
                if let (Some(t), Some(f)) = (h(0), code(1)) {
                    self.actions.entry(t).or_default().push(f);
                    self.objects[t as usize - 1].calls.push(call.clone());
                }
                return Ok(Value::Handle(self.object(call)));
            }
            "TriggerAddCondition" => {
                if let (Some(t), Some(b)) = (h(0), h(1)) {
                    if let Some(&f) = self.codes.get(&b) {
                        self.conditions.entry(t).or_default().push(f);
                    }
                }
                Value::Unset
            }
            "TriggerEvaluate" => {
                let mut all = true;
                for f in h(0).and_then(|t| self.conditions.get(&t)).cloned().unwrap_or_default() {
                    if self.run(vm, f, Vec::new(), &what()) != Some(Value::Bool(true)) {
                        all = false;
                    }
                }
                return Ok(Value::Bool(all));
            }
            "TriggerExecute" | "TriggerExecuteWait" => {
                if let Some(t) = h(0) {
                    self.triggering.push(t);
                    for f in self.actions.get(&t).cloned().unwrap_or_default() {
                        self.run(vm, f, Vec::new(), &what());
                    }
                    self.triggering.pop();
                }
                return Ok(Value::Unset);
            }
            "EnableTrigger" => {
                if let Some(t) = h(0) {
                    self.off.remove(&t);
                }
                Value::Unset
            }
            "DisableTrigger" | "DestroyTrigger" => {
                if let Some(t) = h(0) {
                    self.off.insert(t);
                }
                Value::Unset
            }
            "IsTriggerEnabled" => return Ok(Value::Bool(h(0).is_some_and(|t| !self.off.contains(&t)))),
            "GetTriggeringTrigger" => return Ok(Value::Handle(self.triggering.last().copied().unwrap_or(0))),
            "TriggerRegisterTimerEvent" => {
                if let Some(t) = h(0) {
                    let (timeout, periodic) = (r(1) as f64, matches!(args.get(2), Some(Value::Bool(true))));
                    self.at_time(self.now + timeout, Event::Periodic { trigger: t, timeout, periodic });
                }
                Value::Unset
            }
            "TriggerRegisterTimerExpireEvent" => {
                if let (Some(t), Some(tm)) = (h(0), h(1)) {
                    self.on_expire.entry(tm).or_default().push(t);
                }
                Value::Unset
            }
            // Timers.
            "CreateTimer" => {
                let o = self.object(call);
                self.timers.insert(o, Timer::default());
                return Ok(Value::Handle(o));
            }
            "TimerStart" => {
                if let Some(t) = h(0) {
                    let mut tm = self.timers.get(&t).copied().unwrap_or_default();
                    tm.turn += 1;
                    (tm.timeout, tm.periodic, tm.code, tm.start, tm.running, tm.left) = (r(1).max(0.0) as f64, matches!(args.get(2), Some(Value::Bool(true))), code(3), self.now, true, 0.0);
                    self.timers.insert(t, tm);
                    self.at_time(self.now + tm.timeout, Event::Timer(t, tm.turn));
                }
                Value::Unset
            }
            "PauseTimer" | "DestroyTimer" => {
                if let Some(t) = h(0) {
                    if let Some(tm) = self.timers.get_mut(&t) {
                        if tm.running {
                            tm.left = (tm.start + tm.timeout - self.now).max(0.0);
                        }
                        tm.running = false;
                        tm.turn += 1;
                    }
                }
                Value::Unset
            }
            "ResumeTimer" => {
                if let Some(t) = h(0) {
                    if let Some(mut tm) = self.timers.get(&t).copied().filter(|tm| !tm.running) {
                        tm.turn += 1;
                        tm.running = true;
                        tm.start = self.now - (tm.timeout - tm.left);
                        self.timers.insert(t, tm);
                        self.at_time(self.now + tm.left, Event::Timer(t, tm.turn));
                    }
                }
                Value::Unset
            }
            "TimerGetElapsed" | "TimerGetRemaining" | "TimerGetTimeout" => {
                let tm = h(0).and_then(|t| self.timers.get(&t).copied()).unwrap_or_default();
                let left = if tm.running { (tm.start + tm.timeout - self.now).max(0.0) } else { tm.left };
                return Ok(real_value(match name.as_str() {
                    "TimerGetElapsed" => (tm.timeout - left) as f32,
                    "TimerGetRemaining" => left as f32,
                    _ => tm.timeout as f32,
                }));
            }
            "GetExpiredTimer" => return Ok(Value::Handle(self.expired.last().copied().unwrap_or(0))),
            // Groups and forces: their members.
            "GroupAddUnit" | "ForceAddPlayer" => {
                if let (Some(g), Some(u)) = (h(0), h(1)) {
                    let m = &mut self.objects[g as usize - 1].members;
                    if !m.contains(&u) {
                        m.push(u);
                    }
                }
                Value::Unset
            }
            "GroupRemoveUnit" | "ForceRemovePlayer" => {
                if let (Some(g), Some(u)) = (h(0), h(1)) {
                    self.objects[g as usize - 1].members.retain(|&x| x != u);
                }
                Value::Unset
            }
            "GroupClear" | "ForceClear" => {
                if let Some(g) = h(0) {
                    self.objects[g as usize - 1].members.clear();
                }
                Value::Unset
            }
            "FirstOfGroup" => return Ok(Value::Handle(self.members(h(0).as_ref()).first().copied().unwrap_or(0))),
            "CountUnitsInGroup" => return Ok(Value::Int(self.members(h(0).as_ref()).len() as i32)),
            "IsUnitInGroup" | "IsPlayerInForce" => return Ok(Value::Bool(matches!((h(0), h(1)), (Some(u), Some(g)) if self.members(Some(&g)).contains(&u)))),
            "ForGroup" | "ForForce" => {
                let m = self.members(h(0).as_ref());
                self.each(vm, code(1), m, &what());
                Value::Unset
            }
            "GetTriggerUnit" | "GetDyingUnit" | "GetEnteringUnit" | "GetLeavingUnit" | "GetTriggerWidget" | "GetTriggerDestructable" | "GetTriggeringRegion" | "GetTriggerPlayer" | "GetTriggerEventId" | "GetKillingUnit" => {
                let e = self.responses.last().copied().unwrap_or_default();
                return Ok(Value::Handle(match name.as_str() {
                    "GetTriggerUnit" | "GetDyingUnit" | "GetEnteringUnit" | "GetLeavingUnit" => e.unit,
                    "GetTriggerWidget" => e.widget,
                    "GetTriggerDestructable" => if e.unit == 0 { e.widget } else { 0 },
                    "GetTriggeringRegion" => e.region,
                    "GetTriggerPlayer" => e.player,
                    "GetTriggerEventId" => e.event,
                    // No unit kills here.
                    _ => 0,
                }));
            }
            "TriggerRegisterUnitEvent" => {
                if let (Some(t), Some(u)) = (h(0), h(1)) {
                    if self.is(h(2), "ConvertUnitEvent", 53) {
                        self.registered.push((t, Registered::UnitDeath(u)));
                    }
                }
                Value::Unset
            }
            "TriggerRegisterPlayerUnitEvent" => {
                if let (Some(t), Some(p)) = (h(0), h(1)) {
                    if self.is(h(2), "ConvertPlayerUnitEvent", 20) {
                        self.registered.push((t, Registered::PlayerUnitDeath { player: p, filter: h(3) }));
                    }
                }
                Value::Unset
            }
            "TriggerRegisterDeathEvent" => {
                if let (Some(t), Some(w)) = (h(0), h(1)) {
                    self.registered.push((t, Registered::WidgetDeath(w)));
                }
                Value::Unset
            }
            "TriggerRegisterPlayerChatEvent" => {
                if let (Some(t), Some(p)) = (h(0), h(1)) {
                    let text = args.get(2).and_then(string).unwrap_or_default();
                    self.registered.push((t, Registered::Chat { player: p, text, exact: matches!(args.get(3), Some(Value::Bool(true))) }));
                }
                Value::Unset
            }
            "GetEventPlayerChatString" | "GetEventPlayerChatStringMatched" => {
                let k = self.responses.last().map_or(0, |e| e.said) as usize;
                let (typed, matched) = k.checked_sub(1).and_then(|k| self.said.get(k)).cloned().unwrap_or_default();
                return Ok(str_value(if name == "GetEventPlayerChatString" { &typed } else { &matched }));
            }
            "TriggerRegisterEnterRegion" | "TriggerRegisterLeaveRegion" => {
                if let (Some(t), Some(region)) = (h(0), h(1)) {
                    self.registered.push((t, Registered::Region { region, filter: h(2), enter: name == "TriggerRegisterEnterRegion" }));
                }
                Value::Unset
            }
            "CreateRegion" => {
                let o = self.object(call);
                self.regions.insert(o, Vec::new());
                return Ok(Value::Handle(o));
            }
            "RegionAddRect" | "RegionClearRect" | "RegionAddCell" | "RegionClearCell" | "RegionAddCellAtLoc" | "RegionClearCellAtLoc" => {
                if let Some(g) = h(0) {
                    let b = match name.as_str() {
                        "RegionAddRect" | "RegionClearRect" => self.rect(h(1).as_ref()),
                        _ => {
                            let (x, y) = if name.ends_with("AtLoc") { self.location(h(1).as_ref()) } else { (r(1), r(2)) };
                            let (cx, cy) = ((x / 32.0).floor() * 32.0, (y / 32.0).floor() * 32.0);
                            [cx, cy, cx + 32.0, cy + 32.0]
                        }
                    };
                    let l = self.regions.entry(g).or_default();
                    if name.starts_with("RegionAdd") {
                        l.push(b);
                    } else {
                        l.retain(|x| *x != b);
                    }
                }
                Value::Unset
            }
            "IsUnitInRegion" => return Ok(Value::Bool(matches!((h(0), w(self, 1)), (Some(g), Some(u)) if self.in_region(g, u.x, u.y)))),
            "IsPointInRegion" => return Ok(Value::Bool(h(0).is_some_and(|g| self.in_region(g, r(1), r(2))))),
            "GetEnumUnit" | "GetEnumPlayer" | "GetFilterUnit" | "GetFilterPlayer" | "GetEnumDestructable" | "GetFilterDestructable" | "GetEnumItem" | "GetFilterItem" => {
                return Ok(Value::Handle(self.enumerated.last().copied().unwrap_or(0)));
            }
            "GetPlayerId" => return Ok(Value::Int(self.number(h(0).as_ref()).unwrap_or(0))),
            // Enumerations: the group emptied first, as the game's.
            "GroupEnumUnitsOfPlayer" | "GroupEnumUnitsInRect" | "GroupEnumUnitsInRectCounted" | "GroupEnumUnitsInRange" | "GroupEnumUnitsInRangeCounted" | "GroupEnumUnitsInRangeOfLoc" | "GroupEnumUnitsInRangeOfLocCounted" => {
                let Some(g) = h(0) else { return Ok(Value::Unset) };
                let (x, y) = match name.as_str() {
                    "GroupEnumUnitsInRange" | "GroupEnumUnitsInRangeCounted" => (r(1), r(2)),
                    _ => self.location(h(1).as_ref()),
                };
                let (owner, rect) = (h(1).unwrap_or(0), self.rect(h(1).as_ref()));
                let (filter, place): (Option<u32>, Box<dyn Fn(&Widget) -> bool>) = match name.as_str() {
                    "GroupEnumUnitsOfPlayer" => (h(2), Box::new(move |w: &Widget| w.owner == owner)),
                    "GroupEnumUnitsInRect" | "GroupEnumUnitsInRectCounted" => (h(2), Box::new(move |w: &Widget| w.x >= rect[0] && w.y >= rect[1] && w.x <= rect[2] && w.y <= rect[3])),
                    "GroupEnumUnitsInRange" | "GroupEnumUnitsInRangeCounted" => {
                        let d = r(3);
                        (h(4), Box::new(move |w: &Widget| (w.x - x).powi(2) + (w.y - y).powi(2) <= d * d))
                    }
                    _ => {
                        let d = r(2);
                        (h(3), Box::new(move |w: &Widget| (w.x - x).powi(2) + (w.y - y).powi(2) <= d * d))
                    }
                };
                let mut found = self.found(vm, Kind::Unit, place, filter, &what());
                if name.ends_with("Counted") {
                    let most = i(args.len() - 1).max(0) as usize;
                    found.truncate(most);
                }
                self.objects[g as usize - 1].members = found;
                Value::Unset
            }
            "EnumDestructablesInRect" | "EnumItemsInRect" => {
                let rect = self.rect(h(0).as_ref());
                let kind = if name == "EnumItemsInRect" { Kind::Item } else { Kind::Destructable };
                let found = self.found(vm, kind, move |w| w.x >= rect[0] && w.y >= rect[1] && w.x <= rect[2] && w.y <= rect[3], h(1), &what());
                self.each(vm, code(2), found, &what());
                Value::Unset
            }
            // Places.
            "Location" => {
                let o = self.object(call);
                self.locations.insert(o, (r(0), r(1)));
                return Ok(Value::Handle(o));
            }
            "MoveLocation" => {
                if let Some(l) = h(0) {
                    self.locations.insert(l, (r(1), r(2)));
                }
                Value::Unset
            }
            "GetLocationX" => return Ok(real_value(self.location(h(0).as_ref()).0)),
            "GetLocationY" => return Ok(real_value(self.location(h(0).as_ref()).1)),
            "Rect" | "RectFromLoc" | "GetWorldBounds" => {
                let b = match name.as_str() {
                    "Rect" => [r(0), r(1), r(2), r(3)],
                    "RectFromLoc" => {
                        let (a, b) = (self.location(h(0).as_ref()), self.location(h(1).as_ref()));
                        [a.0, a.1, b.0, b.1]
                    }
                    // The map's bounds aren't known: everything.
                    _ => [f32::MIN, f32::MIN, f32::MAX, f32::MAX],
                };
                let o = self.object(call);
                self.rects.insert(o, b);
                return Ok(Value::Handle(o));
            }
            "SetRect" | "SetRectFromLoc" => {
                if let Some(o) = h(0) {
                    let b = if name == "SetRect" {
                        [r(1), r(2), r(3), r(4)]
                    } else {
                        let (a, b) = (self.location(h(1).as_ref()), self.location(h(2).as_ref()));
                        [a.0, a.1, b.0, b.1]
                    };
                    self.rects.insert(o, b);
                }
                Value::Unset
            }
            "MoveRectTo" | "MoveRectToLoc" => {
                if let Some(o) = h(0) {
                    let (x, y) = if name == "MoveRectTo" { (r(1), r(2)) } else { self.location(h(1).as_ref()) };
                    let b = self.rect(Some(&o));
                    let (hw, hh) = ((b[2] - b[0]) / 2.0, (b[3] - b[1]) / 2.0);
                    self.rects.insert(o, [x - hw, y - hh, x + hw, y + hh]);
                }
                Value::Unset
            }
            "GetRectMinX" | "GetRectMinY" | "GetRectMaxX" | "GetRectMaxY" | "GetRectCenterX" | "GetRectCenterY" => {
                let b = self.rect(h(0).as_ref());
                return Ok(real_value(match name.as_str() {
                    "GetRectMinX" => b[0],
                    "GetRectMinY" => b[1],
                    "GetRectMaxX" => b[2],
                    "GetRectMaxY" => b[3],
                    "GetRectCenterX" => (b[0] + b[2]) / 2.0,
                    _ => (b[1] + b[3]) / 2.0,
                }));
            }
            // Units, destructables, items.
            "CreateUnit" | "CreateUnitAtLoc" | "CreateCorpse" => {
                let (x, y, facing) = if name == "CreateUnitAtLoc" {
                    let (x, y) = self.location(h(2).as_ref());
                    (x, y, r(3))
                } else {
                    (r(2), r(3), r(4))
                };
                let o = self.object(call);
                self.widget(o, Kind::Unit, i(1), x, y, facing, h(0).unwrap_or(0), name != "CreateCorpse");
                self.moved(vm, o, None);
                return Ok(Value::Handle(o));
            }
            "CreateDestructable" | "CreateDestructableZ" | "CreateDeadDestructable" | "CreateDeadDestructableZ" => {
                let facing = if name.ends_with('Z') { r(4) } else { r(3) };
                let o = self.object(call);
                self.widget(o, Kind::Destructable, i(0), r(1), r(2), facing, 0, !name.starts_with("CreateDead"));
                return Ok(Value::Handle(o));
            }
            "CreateItem" => {
                let o = self.object(call);
                self.widget(o, Kind::Item, i(0), r(1), r(2), 0.0, 0, true);
                return Ok(Value::Handle(o));
            }
            "RemoveUnit" | "RemoveDestructable" | "RemoveItem" => {
                if let Some(u) = h(0) {
                    self.widgets.remove(&u);
                }
                Value::Unset
            }
            "KillUnit" | "KillDestructable" => {
                dies = h(0);
                Value::Unset
            }
            // Life set to nothing: a death.
            "SetWidgetLife" | "SetDestructableLife" if r(1) <= 0.0 => {
                dies = h(0);
                Value::Unset
            }
            "SetUnitState" if r(2) <= 0.0 && self.is(h(1), "ConvertUnitState", 0) => {
                dies = h(0);
                Value::Unset
            }
            "ReviveHero" | "ReviveHeroLoc" | "DestructableRestoreLife" => {
                if let Some(x) = h(0).and_then(|u| self.widgets.get_mut(&u)) {
                    x.alive = true;
                }
                Value::Unset
            }
            "SetUnitPosition" | "SetUnitPositionLoc" | "SetUnitX" | "SetUnitY" | "SetItemPosition" => {
                let at = match name.as_str() {
                    "SetUnitPositionLoc" => Some(self.location(h(1).as_ref())),
                    "SetUnitPosition" | "SetItemPosition" => Some((r(1), r(2))),
                    _ => None,
                };
                if let Some(x) = h(0).and_then(|u| self.widgets.get_mut(&u)) {
                    came = Some((x.x, x.y));
                    match (name.as_str(), at) {
                        (_, Some((a, b))) => (x.x, x.y) = (a, b),
                        ("SetUnitX", _) => x.x = r(1),
                        _ => x.y = r(1),
                    }
                }
                Value::Unset
            }
            "SetUnitFacing" | "SetUnitFacingTimed" => {
                if let Some(x) = h(0).and_then(|u| self.widgets.get_mut(&u)) {
                    x.facing = r(1);
                }
                Value::Unset
            }
            "SetUnitOwner" => {
                if let (Some(x), Some(p)) = (h(0).and_then(|u| self.widgets.get_mut(&u)), h(1)) {
                    x.owner = p;
                }
                Value::Unset
            }
            // Hashtables: kept, so what's loaded is what was saved. A save
            // is the table's state too (its call kept on it).
            n if n.starts_with("Save") && slot(&n[4..]).is_some() => {
                if let (Some(t), Some(v)) = (h(0), args.get(3)) {
                    self.tables.insert((t, i(1), i(2), slot(&n[4..]).expect("a slot")), v.clone());
                }
                Value::Bool(true)
            }
            n if n.starts_with("Load") && slot(&n[4..]).is_some() => {
                let key = h(0).map(|t| (t, i(1), i(2), slot(&n[4..]).expect("a slot")));
                return Ok(key.and_then(|k| self.tables.get(&k).cloned()).unwrap_or_else(|| returns.zero()));
            }
            n if n.starts_with("HaveSaved") && slot(&n[9..]).is_some() => {
                let key = h(0).map(|t| (t, i(1), i(2), slot(&n[9..]).expect("a slot")));
                return Ok(Value::Bool(key.is_some_and(|k| self.tables.contains_key(&k))));
            }
            n if n.starts_with("RemoveSaved") && slot(&n[11..]).is_some() => {
                if let Some(t) = h(0) {
                    self.tables.remove(&(t, i(1), i(2), slot(&n[11..]).expect("a slot")));
                }
                Value::Unset
            }
            "FlushChildHashtable" => {
                if let Some(t) = h(0) {
                    let parent = i(1);
                    self.tables.retain(|k, _| !(k.0 == t && k.1 == parent));
                }
                Value::Unset
            }
            "FlushParentHashtable" => {
                if let Some(t) = h(0) {
                    self.tables.retain(|k, _| k.0 != t);
                }
                Value::Unset
            }
            "GetUnitX" | "GetDestructableX" | "GetItemX" | "GetWidgetX" => return Ok(real_value(w(self, 0).map_or(0.0, |w| w.x))),
            "GetUnitY" | "GetDestructableY" | "GetItemY" | "GetWidgetY" => return Ok(real_value(w(self, 0).map_or(0.0, |w| w.y))),
            // The players in the game: playing, a user or a computer, their
            // names; every other slot empty, a user's.
            "GetPlayerSlotState" => {
                let playing = self.seat(h(0).as_ref()).is_some();
                return Ok(Value::Handle(self.converted("ConvertPlayerSlotState", playing as i32)));
            }
            "GetPlayerController" => {
                let computer = self.seat(h(0).as_ref()).is_some_and(|s| s.computer);
                return Ok(Value::Handle(self.converted("ConvertMapControl", computer as i32)));
            }
            "GetPlayerName" if self.seat(h(0).as_ref()).is_some() => return Ok(str_value(&self.seat(h(0).as_ref()).unwrap().name)),
            "GetUnitFacing" => return Ok(real_value(w(self, 0).map_or(0.0, |w| w.facing))),
            "GetUnitTypeId" | "GetDestructableTypeId" | "GetItemTypeId" => return Ok(Value::Int(w(self, 0).map_or(0, |w| w.ty))),
            "GetOwningPlayer" => return Ok(Value::Handle(w(self, 0).map_or(0, |w| w.owner))),
            "GetUnitLoc" => {
                let at = w(self, 0).map_or((0.0, 0.0), |w| (w.x, w.y));
                let o = self.object(call);
                self.locations.insert(o, at);
                return Ok(Value::Handle(o));
            }
            // A unit's life: 100 alive, 0 dead; a type: only dead is known.
            "GetUnitState" => return Ok(real_value(if self.number(h(1).as_ref()).is_some_and(|s| s <= 1) && w(self, 0).is_some_and(|w| w.alive) { 100.0 } else { 0.0 })),
            "GetWidgetLife" | "GetDestructableLife" | "GetDestructableMaxLife" => return Ok(real_value(if w(self, 0).is_some_and(|w| w.alive) { 100.0 } else { 0.0 })),
            "IsUnitType" => return Ok(Value::Bool(self.number(h(1).as_ref()) == Some(1) && w(self, 0).is_some_and(|w| !w.alive))),
            _ => match returns {
                Ty::Handle if reads(&name) => {
                    let key = format!("{}({})", name, call.args.iter().map(|a| match a { Arg::Text(t) => t.clone(), Arg::Object(h) => format!("#{h}") }).collect::<Vec<_>>().join(", "));
                    if let Some(&o) = self.same.get(&key) {
                        return Ok(Value::Handle(o));
                    }
                    let o = self.object(call);
                    if name == "Player" || name.starts_with("Convert") {
                        self.objects[o as usize - 1].number = Some(i(0));
                    }
                    self.same.insert(key, o);
                    return Ok(Value::Handle(o));
                }
                Ty::Handle => return Ok(Value::Handle(self.object(call))),
                t => t.zero(),
            },
        };
        // A call that only reads changes nothing. One that does goes on
        // its first object (the unit SetUnitColor colours, not the
        // colour), else on nothing.
        // What a native kept here gives when it gives something (an
        // event registered): a new object, else its type's zero.
        let value = match (value, returns) {
            (Value::Unset, Ty::Handle) => Value::Handle(self.object(call.clone())),
            (Value::Unset, t) => t.zero(),
            (v, _) => v,
        };
        if !reads(&name) && !bookkeeping(&name) {
            match handles.first() {
                None => self.world.push(call),
                Some(&o) => self.objects[o as usize - 1].calls.push(call),
            }
        }
        if let Some(d) = dies {
            self.died(vm, d);
        }
        if let (Some(u), Some(from)) = (h(0), came) {
            self.moved(vm, u, Some(from));
        }
        Ok(value)
    }

    fn execute(&mut self, vm: &Vm, f: u32) -> Result<(), Stop> {
        let what = format!("ExecuteFunc {}", vm.program.functions[f as usize].name);
        self.run(vm, f, Vec::new(), &what);
        Ok(())
    }

    fn handle(&mut self, _id: u32, _hold: bool) {}
}

/// What a run left, every object by its name: the global holding it
/// (`gg_trg_Init`, `udg_u[2]`), else the call that made it, objects made
/// by the same call told apart by what was done to them (`#1`, `#2` in
/// that order).
#[derive(Clone)]
pub struct State {
    pub objects: BTreeMap<String, Vec<String>>,
    pub world: Vec<String>,
    pub globals: BTreeMap<String, String>,
    pub problems: Vec<String>,
    /// What's still to come: timers, waiting threads.
    pub pending: usize,
}

/// The program of `script` with the game's `common` and `blizzard`, run
/// in `game` (no seats: every slot empty): the globals, config, main,
/// then the game's `seconds` with its chat.
pub fn state_with(common: &[u8], blizzard: &[u8], script: &[u8], game: &Game) -> Result<State, String> {
    let sources: Vec<(&str, &[u8])> = if blizzard.is_empty() { vec![("common.j", common), ("war3map.j", script)] } else { vec![("common.j", common), ("Blizzard.j", blizzard), ("war3map.j", script)] };
    let program = wc3_build::bytecode::strict(&sources)?;
    Ok(run_program(program, game))
}

fn run_program(program: Program, game: &Game) -> State {
    let vm = Vm::new(Rc::new(program), IEEE);
    let mut host = Virtual { seats: game.seats.clone(), ..Default::default() };
    let init = vm.program.init;
    host.run(&vm, init, Vec::new(), "the globals");
    for f in ["config", "main"] {
        match vm.program.function(f) {
            Some(i) => {
                host.run(&vm, i, Vec::new(), f);
            }
            None => host.problems.push(format!("no function {f}")),
        }
    }
    // Messages after what main set up, in their order at a time.
    for s in &game.chat {
        host.at_time(s.at, Event::Chat(s.clone()));
    }
    host.play(&vm, game.seconds);
    // The globals' values.
    let mut values: Vec<(String, Value)> = Vec::new();
    for (g, d) in vm.program.globals.iter().enumerate() {
        let g32 = g as u32;
        if d.array {
            for i in 0..vm.global_len(g32) {
                let v = vm.global_element(g32, i as i32);
                if v != d.ty.zero() {
                    values.push((format!("{}[{i}]", d.name), v));
                }
            }
        } else {
            values.push((d.name.clone(), vm.global(g32)));
        }
    }
    // Names: a holder's, else the made call's (its objects named first).
    let mut holder: HashMap<u32, String> = HashMap::new();
    let mut held: Vec<&(String, Value)> = values.iter().filter(|(_, v)| matches!(v, Value::Handle(h) if *h != 0)).collect();
    held.sort_by(|a, b| a.0.cmp(&b.0));
    for (n, v) in held {
        if let Value::Handle(h) = v {
            holder.entry(*h).or_insert_with(|| n.clone());
        }
    }
    // A group a global of the map holds (Blizzard.j's bj_ ones are its
    // temporaries): its members are the state.
    let kept: HashSet<u32> = values.iter().filter(|(n, _)| !n.starts_with("bj_")).filter_map(|(_, v)| if let Value::Handle(h) = v { Some(*h) } else { None }).collect();
    let mut names: Vec<String> = Vec::with_capacity(host.objects.len());
    for (i, o) in host.objects.iter().enumerate() {
        let n = holder.get(&(i as u32 + 1)).cloned().unwrap_or_else(|| render(&o.made, &names));
        names.push(n);
    }
    let mut same: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, n) in names.iter().enumerate() {
        same.entry(n.clone()).or_default().push(i);
    }
    let base = names.clone();
    for (n, ids) in same {
        if ids.len() < 2 {
            continue;
        }
        let mut by: Vec<(String, usize)> = ids
            .iter()
            .map(|&i| {
                let o = &host.objects[i];
                let held = kept.contains(&(i as u32 + 1));
                let mut m: Vec<&str> = o.members.iter().filter(|_| held).map(|&h| base[h as usize - 1].as_str()).collect();
                m.sort();
                (format!("{}\n{}", o.calls.iter().map(|c| render(c, &base)).collect::<Vec<_>>().join("\n"), m.join(",")), i)
            })
            .collect();
        by.sort();
        for (k, (_, i)) in by.into_iter().enumerate() {
            names[i] = format!("{n} #{}", k + 1);
        }
    }
    let mut objects = BTreeMap::new();
    for (i, o) in host.objects.iter().enumerate() {
        let mut calls: Vec<String> = o.calls.iter().map(|c| render(c, &names)).collect();
        // A group's or force's members at the end, in their names' order:
        // one a global holds (a temporary one World Editor's script leaks
        // full, a build empties and lets go).
        if !o.members.is_empty() && kept.contains(&(i as u32 + 1)) {
            let mut m: Vec<&str> = o.members.iter().map(|&h| names[h as usize - 1].as_str()).collect();
            m.sort();
            calls.push(format!("members: {}", m.join(", ")));
        }
        objects.insert(names[i].clone(), calls);
    }
    let mut globals = BTreeMap::new();
    for (n, v) in values {
        let s = match arg(&vm, &v) {
            Arg::Text(t) => t,
            Arg::Object(h) => names.get(h as usize - 1).cloned().unwrap_or_else(|| format!("handle {h}")),
        };
        globals.insert(n, s);
    }
    let world = host.world.iter().map(|c| render(c, &names)).collect();
    State { objects, world, globals, problems: host.problems, pending: host.queue.len() }
}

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

/// The names the map script `there` (strict JASS, as jass_state runs it)
/// has for what `here` names otherwise
/// (there → here): a name declared in one only, paired with one declared
/// in the other only by the functions whose trees are the same with the
/// file's names taken out (`anonymize: all`): a function of either name
/// in both, or the one function of its tree among those in one only; their
/// trees' names paired by place, each name with the one it's paired with
/// most, both ways; among functions of one tree that aren't told apart
/// so, a name alike but for its underscores (JassHelper's private
/// `Lib__x` and `Lib_x`); in rounds, a pair found telling the functions
/// it names apart, till nothing new is found; last, of the names left, one
/// alike but for its underscores, the only one so on each side.
pub fn renames(here: &str, there: &str) -> Result<HashMap<String, String>, String> {
    let o = Options { all: true, inline: false, nulls: false };
    let strict = jass_rs::lexer::Dialect::Strict;
    let (a, b) = (functions_as(here, o, strict)?, functions_as(there, o, strict)?);
    let (da, db) = (declared(here)?, declared(there)?);
    // A name with its runs of `_` as one: JassHelper's private names
    // (`Lib__x`, `Lib___x`) and others' (`Lib_x`) alike.
    let loose = |n: &str| -> String {
        let mut o = String::with_capacity(n.len());
        for c in n.chars() {
            if !(c == '_' && o.ends_with('_')) {
                o.push(c);
            }
        }
        o
    };
    let mut map: HashMap<String, String> = HashMap::new();
    // Rounds: what's paired tells more functions apart, till nothing new.
    for _ in 0..8 {
        let same = |fb: &Function| map.get(&fb.name).cloned().unwrap_or_else(|| fb.name.clone());
        let mut votes: HashMap<(&str, &str), usize> = HashMap::new();
        let mut by_hash: HashMap<&str, (Vec<usize>, Vec<usize>)> = HashMap::new();
        for (i, f) in a.iter().enumerate() {
            by_hash.entry(f.hash.as_str()).or_default().0.push(i);
        }
        for (j, f) in b.iter().enumerate() {
            by_hash.entry(f.hash.as_str()).or_default().1.push(j);
        }
        for (la, lb) in by_hash.values() {
            let mut pairs: Vec<(usize, usize)> = Vec::new();
            // The same function: its name, or the one it's paired with.
            for &i in la {
                if let Some(&j) = lb.iter().find(|&&j| same(&b[j]) == a[i].name) {
                    pairs.push((i, j));
                }
            }
            let (ra, rb): (Vec<usize>, Vec<usize>) = (la.iter().copied().filter(|i| !pairs.iter().any(|p| p.0 == *i) && !db.contains(&a[*i].name)).collect(), lb.iter().copied().filter(|j| !pairs.iter().any(|p| p.1 == *j) && !da.contains(&b[*j].name) && !map.contains_key(&b[*j].name)).collect());
            if ra.len() == 1 && rb.len() == 1 {
                // The one of its tree in each script only.
                pairs.push((ra[0], rb[0]));
            } else {
                // Else by their names but for underscores, each alone so.
                let key = |n: &str| loose(n);
                for &i in &ra {
                    let k = key(&a[i].name);
                    let ka: Vec<&usize> = ra.iter().filter(|&&x| key(&a[x].name) == k).collect();
                    let kb: Vec<&usize> = rb.iter().filter(|&&y| key(&b[y].name) == k).collect();
                    if ka.len() == 1 && kb.len() == 1 {
                        pairs.push((i, *kb[0]));
                    }
                }
            }
            for (i, j) in pairs {
                *votes.entry((b[j].name.as_str(), a[i].name.as_str())).or_default() += 1;
                let theirs: HashMap<&str, &str> = b[j].names.iter().map(|(n, x)| (x.as_str(), n.as_str())).collect();
                for (n, x) in &a[i].names {
                    if let Some(t) = theirs.get(x.as_str()) {
                        *votes.entry((*t, n.as_str())).or_default() += 1;
                    }
                }
            }
        }
        // Each one's best, both ways; a name either script declares stays.
        let mut best_b: HashMap<&str, (&str, usize)> = HashMap::new();
        let mut best_a: HashMap<&str, (&str, usize)> = HashMap::new();
        let mut ordered: Vec<(&(&str, &str), &usize)> = votes.iter().filter(|((t, n), _)| t != n && !da.contains(*t) && !db.contains(*n)).collect();
        ordered.sort();
        for (&(t, n), &k) in ordered {
            if best_b.get(t).is_none_or(|b| k > b.1) {
                best_b.insert(t, (n, k));
            }
            if best_a.get(n).is_none_or(|b| k > b.1) {
                best_a.insert(n, (t, k));
            }
        }
        let next: HashMap<String, String> = best_b.into_iter().filter(|(t, (n, _))| best_a.get(n).is_some_and(|b| b.0 == *t)).map(|(t, (n, _))| (t.to_string(), n.to_string())).collect();
        if next == map {
            break;
        }
        map = next;
    }
    // What no function told: a name alike but for its underscores, the
    // only one so on each side of those declared in one script only, a
    // function's with a function's, a global's with a global's.
    let (fa, fb): (HashSet<&str>, HashSet<&str>) = (a.iter().map(|f| f.name.as_str()).collect(), b.iter().map(|f| f.name.as_str()).collect());
    let paired: HashSet<&String> = map.values().collect();
    let mut left_a: HashMap<(String, bool), Vec<&String>> = HashMap::new();
    for n in da.iter().filter(|n| !db.contains(*n) && !paired.contains(n)) {
        left_a.entry((loose(n), fa.contains(n.as_str()))).or_default().push(n);
    }
    let mut left_b: HashMap<(String, bool), Vec<&String>> = HashMap::new();
    for n in db.iter().filter(|n| !da.contains(*n) && !map.contains_key(*n)) {
        left_b.entry((loose(n), fb.contains(n.as_str()))).or_default().push(n);
    }
    for (k, l) in &left_a {
        if let (1, Some(m)) = (l.len(), left_b.get(k).filter(|m| m.len() == 1)) {
            map.insert(m[0].clone(), l[0].clone());
        }
    }
    Ok(map)
}

/// The names a script declares: its functions and globals.
fn declared(text: &str) -> Result<HashSet<String>, String> {
    let program = jass_rs::parse(text).map_err(|e| format!("{e:?}"))?;
    let mut decls = Vec::new();
    let mut globals = HashSet::new();
    collect(&program.items, &mut decls, &mut globals);
    globals.extend(decls.iter().map(|f| f.sig.name.clone()));
    Ok(globals)
}

/// `s` with its names as `map` has them: outside strings, and a string
/// that's one whole.
fn renamed(s: &str, map: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    let mut quoted = false;
    while i < b.len() {
        let c = b[i];
        if quoted {
            // A character of more bytes whole.
            let n = s[i..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&s[i..i + n]);
            if c == b'\\' && i + 1 < b.len() {
                let m = s[i + 1..].chars().next().map_or(1, char::len_utf8);
                out.push_str(&s[i + 1..i + 1 + m]);
                i += m;
            } else if c == b'"' {
                quoted = false;
            }
            i += n;
        } else if c == b'"' {
            // A string that's a name whole (`ExecuteFunc("F")`): its as well.
            let end = s[i + 1..].find(['"', '\\']).map(|e| i + 1 + e);
            if let Some(e) = end.filter(|&e| b[e] == b'"')
                && let Some(n) = map.get(&s[i + 1..e])
            {
                out.push('"');
                out.push_str(n);
                out.push('"');
                i = e + 1;
                continue;
            }
            quoted = true;
            out.push('"');
            i += 1;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let w = &s[start..i];
            out.push_str(map.get(w).map(String::as_str).unwrap_or(w));
        } else {
            // A character of more bytes whole.
            let n = s[i..].chars().next().map_or(1, char::len_utf8);
            out.push_str(&s[i..i + n]);
            i += n;
        }
    }
    out
}

impl State {
    /// The state with its script's names as `map` has them.
    pub fn renamed(&self, map: &HashMap<String, String>) -> State {
        if map.is_empty() {
            return self.clone();
        }
        State {
            objects: self.objects.iter().map(|(n, c)| (renamed(n, map), c.iter().map(|c| renamed(c, map)).collect())).collect(),
            world: self.world.iter().map(|c| renamed(c, map)).collect(),
            globals: self.globals.iter().map(|(n, v)| (renamed(n, map), renamed(v, map))).collect(),
            problems: self.problems.clone(),
            pending: self.pending,
        }
    }
}

/// A global of a build's machinery, not the map's: JassHelper's free
/// lists and types (`si__`), methods' triggers and actions (`st__`,
/// `sa__`), arguments and results (`f__`), its own (`jasshelper__`), and
/// wc3-build's (`wcb__`); an object named by one, or made of a function
/// of it, too ([`machinery_object`]).
pub fn machinery(name: &str) -> bool {
    ["si__", "st__", "sa__", "f__", "jasshelper__", "wcb__"].iter().any(|p| name.starts_with(p))
}

/// An object of a build's machinery: named by a global of it, or made of
/// a function of it (`Condition(function sa__S_m)`).
fn machinery_object(name: &str) -> bool {
    machinery(name) || name.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(machinery)
}

/// An object's name without the number telling it from those made alike
/// (`CreateTrigger() #10`).
fn base_name(n: &str) -> &str {
    match n.rsplit_once(" #") {
        Some((b, k)) if !k.is_empty() && k.bytes().all(|c| c.is_ascii_digit()) => b,
        _ => n,
    }
}

/// Two states compared: objects in one only, objects with other calls
/// (each `[here's name, there's]`, a diff), calls on nothing in one more
/// times (`[call, how many more here]`), globals of other values (`[name,
/// here, there]`). Objects made alike (`X #1`, `X #2`) are paired by what
/// was done with them, whatever their numbers, and globals holding them
/// by that.
/// Struct instances (with `families`, [`families`]) are paired by the
/// order they were made in and what their fields hold, so one made in one
/// only is that, not every later one renumbered: their fields compared
/// through that pairing, a field or global holding an instance by it too.
pub struct Comparison {
    pub only_here: Vec<String>,
    pub only_there: Vec<String>,
    pub other_calls: Vec<(String, String, Vec<String>)>,
    pub world: Vec<(String, i64)>,
    pub globals: Vec<(String, Option<String>, Option<String>)>,
    pub instances: Vec<Instances>,
}

/// A family's instances compared: how many live in each, how many of
/// those paired have another number there, the ones in one only (`R[i]`
/// with its fields).
#[derive(Debug)]
pub struct Instances {
    pub root: String,
    pub here: usize,
    pub there: usize,
    pub renumbered: usize,
    pub only_here: Vec<String>,
    pub only_there: Vec<String>,
}

/// Each struct of scripts built as JassHelper builds (JassHelper's,
/// wc3-build's) with the root of its family: the free list (`si__R_V`)
/// its `s__S_deallocate` reads or sets.
pub fn families(texts: &[&str]) -> Families {
    let o = Options { all: false, inline: false, nulls: false };
    let mut out = HashMap::new();
    let mut members = HashSet::new();
    for t in texts {
        members.extend(array_members(t));
        let Ok(fs) = functions_as(t, o, jass_rs::lexer::Dialect::Strict) else { continue };
        for f in fs {
            let Some(st) = f.name.strip_prefix("s__").and_then(|n| n.strip_suffix("_deallocate")) else { continue };
            if let Some(root) = f.reads.iter().chain(&f.sets).find_map(|g| g.strip_prefix("si__").and_then(|g| g.strip_suffix("_V"))) {
                out.insert(st.to_string(), root.to_string());
            }
        }
    }
    Families { roots: out, array_members: members }
}

/// The structs of scripts built as JassHelper builds: each one's family's
/// root, and the arrays of their array members (`s__S_f[this * k + i]`),
/// which aren't an instance's own field by its number.
#[derive(Default)]
pub struct Families {
    pub roots: HashMap<String, String>,
    pub array_members: HashSet<String>,
}

/// The globals `s__...` a script indexes as an array member's
/// (`s__S_f[x * k + ...]`, `k` a number).
fn array_members(text: &str) -> HashSet<String> {
    let b = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut out = HashSet::new();
    let mut at = 0;
    while let Some(p) = text[at..].find('[') {
        let open = at + p;
        at = open + 1;
        let mut s = open;
        while s > 0 && word(b[s - 1]) {
            s -= 1;
        }
        let name = &text[s..open];
        if !name.starts_with("s__") {
            continue;
        }
        // `x * k +`
        let rest = text[open + 1..].trim_start();
        let n = rest.bytes().take_while(|c| word(*c)).count();
        let Some(rest) = rest[n..].trim_start().strip_prefix('*').map(str::trim_start) else { continue };
        let d = rest.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 && d > 0 && rest[d..].trim_start().starts_with('+') {
            out.insert(name.to_string());
        }
    }
    out
}

/// The pairs of `a` and `b` alike in their order (Myers' diff); past its
/// room, each value's `k`-th in `a` with its `k`-th in `b`.
fn align<T: PartialEq + std::hash::Hash + Eq>(a: &[T], b: &[T]) -> Vec<(usize, usize)> {
    let (n, m) = (a.len() as i64, b.len() as i64);
    let max = n + m;
    let w = (2 * max + 3) as usize;
    let mut v = vec![0i64; w];
    let mut trace: Vec<Vec<i64>> = Vec::new();
    let at = |k: i64| (k + max + 1) as usize;
    let mut end = None;
    'search: for d in 0..=max {
        if (d as usize + 1) * w > 40_000_000 {
            break;
        }
        trace.push(v.clone());
        let mut k = -d;
        while k <= d {
            let mut x = if k == -d || (k != d && v[at(k - 1)] < v[at(k + 1)]) { v[at(k + 1)] } else { v[at(k - 1)] + 1 };
            let mut y = x - k;
            while x < n && y < m && a[x as usize] == b[y as usize] {
                x += 1;
                y += 1;
            }
            v[at(k)] = x;
            if x >= n && y >= m {
                end = Some(d);
                break 'search;
            }
            k += 2;
        }
    }
    let Some(dd) = end else {
        let mut seen: HashMap<&T, Vec<usize>> = HashMap::new();
        for (j, x) in b.iter().enumerate().rev() {
            seen.entry(x).or_default().push(j);
        }
        return a.iter().enumerate().filter_map(|(i, x)| seen.get_mut(x).and_then(Vec::pop).map(|j| (i, j))).collect();
    };
    let (mut x, mut y) = (n, m);
    let mut pairs = Vec::new();
    for d in (0..=dd).rev() {
        let v = &trace[d as usize];
        let k = x - y;
        let pk = if k == -d || (k != d && v[at(k - 1)] < v[at(k + 1)]) { k + 1 } else { k - 1 };
        let px = v[at(pk)];
        let py = px - pk;
        while x > px && y > py {
            pairs.push(((x - 1) as usize, (y - 1) as usize));
            x -= 1;
            y -= 1;
        }
        if d > 0 {
            x = px;
            y = py;
        }
    }
    pairs.reverse();
    pairs
}

/// A global's name and index: `a[3]` → (`a`, 3).
fn element(k: &str) -> Option<(&str, i64)> {
    let (b, rest) = k.split_once('[')?;
    Some((b, rest.strip_suffix(']')?.parse().ok()?))
}

/// The instance pairing of [`compare`]: `there`'s globals given back as
/// here's (an instance's fields under its paired number, an instance held
/// as its paired one; those of instances in one only left out), and each
/// family compared.
fn pair_instances(here: &BTreeMap<String, String>, there: &BTreeMap<String, String>, fam: &Families) -> (BTreeMap<String, String>, HashSet<String>, Vec<Instances>) {
    let families = &fam.roots;
    let mut roots: Vec<&String> = families.values().collect::<HashSet<_>>().into_iter().collect();
    roots.sort();
    let count = |g: &BTreeMap<String, String>, r: &str| g.get(&format!("si__{r}_I")).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    let live = |g: &BTreeMap<String, String>, r: &str| -> Vec<i64> { (1..=count(g, r)).filter(|i| g.get(&format!("si__{r}_V[{i}]")).is_some_and(|v| v == "-1")).collect() };
    // Each family's fields: `s__S_f`, the longest struct `S` its name
    // starts with; an instance's own (no index past the instances made:
    // not an array member's).
    let mut fields: HashMap<String, String> = HashMap::new();
    let mut top: HashMap<String, i64> = HashMap::new();
    for k in here.keys().chain(there.keys()) {
        let Some((b, i)) = element(k) else { continue };
        let Some(rest) = b.strip_prefix("s__").filter(|_| !fam.array_members.contains(b)) else { continue };
        let st = families.keys().filter(|st| rest.len() > st.len() + 1 && rest.starts_with(st.as_str()) && rest.as_bytes()[st.len()] == b'_').max_by_key(|st| st.len());
        if let Some(st) = st {
            fields.insert(b.to_string(), families[st].clone());
            let t = top.entry(b.to_string()).or_default();
            *t = (*t).max(i);
        }
    }
    fields.retain(|f, r| top[f] <= count(here, r).max(count(there, r)));
    let mut of: HashMap<&str, Vec<&str>> = HashMap::new();
    for (f, r) in &fields {
        of.entry(r.as_str()).or_default().push(f.as_str());
    }
    for l in of.values_mut() {
        l.sort();
    }
    let (lh, lt): (HashMap<&str, Vec<i64>>, HashMap<&str, Vec<i64>>) = (roots.iter().map(|r| (r.as_str(), live(here, r))).collect(), roots.iter().map(|r| (r.as_str(), live(there, r))).collect());
    // A base (a global, an array) holding instances of a family: there's
    // values said as here's by the family's pairing.
    let mut refs: HashMap<String, String> = HashMap::new();
    let mut maps: HashMap<String, HashMap<i64, i64>> = HashMap::new();
    let said = |refs: &HashMap<String, String>, maps: &HashMap<String, HashMap<i64, i64>>, base: &str, v: &str| -> String {
        match (refs.get(base).and_then(|r| maps.get(r)), v.parse::<i64>()) {
            (Some(m), Ok(n)) => m.get(&n).map_or_else(|| v.to_string(), |x| x.to_string()),
            _ => v.to_string(),
        }
    };
    // The first round by what isn't a number (an integer may be an
    // instance), the next by all, there's instances said as here's.
    for round in 0..6 {
        let loose = round == 0;
        let mut next: HashMap<String, HashMap<i64, i64>> = HashMap::new();
        for r in &roots {
            let fl = of.get(r.as_str()).cloned().unwrap_or_default();
            // Its fields (not its type: builds number types otherwise).
            let record = |g: &BTreeMap<String, String>, i: i64, theirs: bool, loose: bool| -> String {
                let mut s = String::new();
                for f in &fl {
                    s.push('|');
                    if let Some(v) = g.get(&format!("{f}[{i}]")) {
                        if loose && v.parse::<i64>().is_ok() {
                            s.push('#');
                        } else {
                            s.push_str(&if theirs { said(&refs, &maps, f, v) } else { v.clone() });
                        }
                    }
                }
                s
            };
            let (ih, it) = (&lh[r.as_str()], &lt[r.as_str()]);
            let a: Vec<String> = ih.iter().map(|&i| record(here, i, false, loose)).collect();
            let b: Vec<String> = it.iter().map(|&i| record(there, i, true, loose)).collect();
            let mut pairs = align(&a, &b);
            // Those left between, by what isn't a number: paired with
            // other values (a counter's after one made in one only).
            if !loose {
                let (ph, pt): (HashSet<usize>, HashSet<usize>) = (pairs.iter().map(|p| p.0).collect(), pairs.iter().map(|p| p.1).collect());
                let (ra, rb): (Vec<usize>, Vec<usize>) = ((0..ih.len()).filter(|i| !ph.contains(i)).collect(), (0..it.len()).filter(|j| !pt.contains(j)).collect());
                let la: Vec<String> = ra.iter().map(|&i| record(here, ih[i], false, true)).collect();
                let lb: Vec<String> = rb.iter().map(|&j| record(there, it[j], true, true)).collect();
                pairs.extend(align(&la, &lb).into_iter().map(|(x, y)| (ra[x], rb[y])));
            }
            next.insert((*r).clone(), pairs.into_iter().map(|(i, j)| (it[j], ih[i])).collect());
        }
        // Which family each base's numbers are: the one whose pairing
        // says most of those that differ, more than half of them.
        let mut votes: HashMap<(&str, &str), usize> = HashMap::new();
        let mut differ: HashMap<&str, usize> = HashMap::new();
        for (k, v) in there {
            let base = element(k).map_or(k.as_str(), |e| e.0);
            if machinery(base) || v.parse::<i64>().is_err() {
                continue;
            }
            // Here's element: a field's under the instance's paired number.
            let hk = match (element(k), fields.get(base)) {
                (Some((b, j)), Some(r)) => match next.get(r).and_then(|m| m.get(&j)) {
                    Some(i) => format!("{b}[{i}]"),
                    None => continue,
                },
                _ => k.clone(),
            };
            let Some(u) = here.get(&hk) else { continue };
            if u == v {
                continue;
            }
            *differ.entry(base).or_default() += 1;
            let n: i64 = v.parse().unwrap();
            for r in &roots {
                if next[*r].get(&n).is_some_and(|x| x.to_string() == *u) {
                    *votes.entry((base, r.as_str())).or_default() += 1;
                }
            }
        }
        let mut nrefs: HashMap<String, String> = HashMap::new();
        for ((b, r), k) in &votes {
            if *k * 2 > differ[b] && nrefs.get(*b).is_none_or(|x| votes[&(*b, x.as_str())] < *k) {
                nrefs.insert(b.to_string(), r.to_string());
            }
        }
        let done = !loose && next == maps && nrefs == refs;
        maps = next;
        refs = nrefs;
        if done {
            break;
        }
    }
    // There's globals as here's.
    let mut out = BTreeMap::new();
    let mut gone: HashSet<String> = HashSet::new();
    for (k, v) in there {
        let base = element(k).map_or(k.as_str(), |e| e.0);
        let key = match (element(k), fields.get(base)) {
            (Some((b, j)), Some(r)) if lt[r.as_str()].contains(&j) => match maps[r].get(&j) {
                Some(i) => format!("{b}[{i}]"),
                None => continue,
            },
            _ => k.clone(),
        };
        out.insert(key, said(&refs, &maps, base, v));
    }
    let mut report = Vec::new();
    for r in &roots {
        let m = &maps[*r];
        let paired_here: HashSet<i64> = m.values().copied().collect();
        let fl = of.get(r.as_str()).cloned().unwrap_or_default();
        let show = |g: &BTreeMap<String, String>, i: i64| -> String {
            let f: Vec<String> = fl.iter().filter_map(|f| g.get(&format!("{f}[{i}]")).map(|v| format!("{}={v}", f.strip_prefix("s__").unwrap_or(f)))).collect();
            format!("{r}[{i}] {}", f.join(" "))
        };
        let only_here: Vec<String> = lh[r.as_str()].iter().filter(|i| !paired_here.contains(i)).map(|&i| show(here, i)).collect();
        let only_there: Vec<String> = lt[r.as_str()].iter().filter(|j| !m.contains_key(j)).map(|&j| show(there, j)).collect();
        for i in lh[r.as_str()].iter().filter(|i| !paired_here.contains(i)) {
            for f in &fl {
                gone.insert(format!("{f}[{i}]"));
            }
        }
        let renumbered = m.iter().filter(|(j, i)| j != i).count();
        if renumbered > 0 || !only_here.is_empty() || !only_there.is_empty() {
            report.push(Instances { root: (*r).clone(), here: lh[r.as_str()].len(), there: lt[r.as_str()].len(), renumbered, only_here, only_there });
        }
    }
    (out, gone, report)
}

pub fn compare(here: &State, there: &State, keep_machinery: bool, families: &Families) -> Comparison {
    let kept = |n: &str| keep_machinery || !machinery(n);
    let kept_object = |n: &str| keep_machinery || !machinery_object(n);
    // The numbers taken out: what's compared of an object's calls.
    let plain = |c: &[String]| -> String {
        c.iter()
            .map(|l| {
                let mut o = String::new();
                let mut rest = l.as_str();
                while let Some(p) = rest.find(" #") {
                    o.push_str(&rest[..p + 2]);
                    rest = rest[p + 2..].trim_start_matches(|c: char| c.is_ascii_digit());
                }
                o.push_str(rest);
                o
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let group = |s: &State| -> BTreeMap<String, Vec<String>> {
        let mut g: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in s.objects.keys().filter(|n| kept_object(n)) {
            g.entry(base_name(n).to_string()).or_default().push(n.clone());
        }
        g
    };
    let (ga, gb) = (group(here), group(there));
    // There's object → here's.
    let mut pair: HashMap<String, String> = HashMap::new();
    let mut only_here = Vec::new();
    let mut only_there = Vec::new();
    let mut other_calls = Vec::new();
    let empty = Vec::new();
    for base in ga.keys().chain(gb.keys().filter(|k| !ga.contains_key(*k))) {
        let (la, lb) = (ga.get(base).unwrap_or(&empty), gb.get(base).unwrap_or(&empty));
        let mut left: Vec<&String> = lb.iter().collect();
        let mut unpaired = Vec::new();
        for n in la {
            let p = plain(&here.objects[n]);
            match left.iter().position(|m| plain(&there.objects[*m]) == p) {
                Some(k) => {
                    pair.insert(left.remove(k).clone(), n.clone());
                }
                None => unpaired.push(n),
            }
        }
        // The rest by their order: other calls, else in one only.
        for (k, n) in unpaired.iter().enumerate() {
            match left.get(k) {
                Some(m) => {
                    pair.insert((*m).clone(), (*n).clone());
                    let diff = line_diff(&here.objects[*n].join("\n"), &there.objects[*m].join("\n")).into_iter().filter(|l| !l.starts_with(' ')).collect();
                    other_calls.push(((*n).clone(), (*m).clone(), diff));
                }
                None => only_here.push((*n).clone()),
            }
        }
        only_there.extend(left.iter().skip(unpaired.len()).map(|m| (*m).clone()));
    }
    let (wa, wb) = (count(&here.world), count(&there.world));
    let mut world: Vec<(String, i64)> = Vec::new();
    for (c, n) in &wa {
        let d = n - wb.get(c).copied().unwrap_or(0);
        if d != 0 {
            world.push((c.to_string(), d));
        }
    }
    for (c, n) in &wb {
        if !wa.contains_key(c) {
            world.push((c.to_string(), -n));
        }
    }
    world.sort();
    // There's values naming its objects as here's paired with them.
    let theirs: BTreeMap<String, String> = there.globals.iter().map(|(k, v)| (k.clone(), pair.get(v).cloned().unwrap_or_else(|| v.clone()))).collect();
    // Struct instances paired: there's said as here's.
    let (theirs, gone, instances) = pair_instances(&here.globals, &theirs, families);
    let keys: std::collections::BTreeSet<&String> = here.globals.keys().chain(theirs.keys()).filter(|k| kept(k) && !gone.contains(*k)).collect();
    let globals = keys.into_iter().filter(|k| here.globals.get(*k) != theirs.get(*k)).map(|k| (k.clone(), here.globals.get(k).cloned(), theirs.get(k).cloned())).collect();
    Comparison { only_here, only_there, other_calls, world, globals, instances }
}

fn count(l: &[String]) -> HashMap<&str, i64> {
    let mut m: HashMap<&str, i64> = HashMap::new();
    for c in l {
        *m.entry(c.as_str()).or_default() += 1;
    }
    m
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

fn state_tool(args: &Json) -> Result<Json, String> {
    let (common, blizzard) = game_scripts(args)?;
    let seconds = args.get("seconds").and_then(Json::as_f64).unwrap_or(0.0);
    let seats = seats(args)?;
    let game = Game { seconds, chat: chat(args, &seats, seconds)?, seats };
    let here = state_with(&common, &blizzard, &read_arg(args, "path", "archive")?, &game)?;
    let query = args.get("query").and_then(Json::as_str).map(str::to_lowercase);
    let wanted = |n: &str| query.as_ref().is_none_or(|q| n.to_lowercase().contains(q));
    let (offset, limit) = page(args, 50);
    let cut = |l: Vec<Json>| json!({"total": l.len(), "items": l.into_iter().skip(offset).take(limit).collect::<Vec<_>>()});

    if args.get("with").is_none() {
        return Ok(json!({
            "objects": cut(here.objects.iter().filter(|(n, _)| wanted(n)).map(|(n, c)| json!({"name": n, "calls": c})).collect()),
            "world": cut(here.world.iter().filter(|c| wanted(c)).map(|c| json!(c)).collect()),
            "globals": cut(here.globals.iter().filter(|(n, _)| wanted(n)).map(|(n, v)| json!([n, v])).collect()),
            "problems": here.problems,
            "pending": here.pending,
        }));
    }
    let with = read_arg(args, "with", "with_archive")?;
    // There's names as here's, where it calls the same otherwise.
    let map = if args.get("renames").and_then(Json::as_bool).unwrap_or(true) { renames(&text_of(&read_arg(args, "path", "archive")?), &text_of(&with))? } else { HashMap::new() };
    let there = state_with(&common, &blizzard, &with, &game)?.renamed(&map);
    let keep = args.get("machinery").and_then(Json::as_bool).unwrap_or(false);
    let fams = families(&[&text_of(&read_arg(args, "path", "archive")?), &text_of(&with)]);
    let c = compare(&here, &there, keep, &fams);
    let only_here: Vec<Json> = c.only_here.iter().filter(|n| wanted(n)).map(|n| json!(n)).collect();
    let only_there: Vec<Json> = c.only_there.iter().filter(|n| wanted(n)).map(|n| json!(n)).collect();
    let other: Vec<Json> = c.other_calls.iter().filter(|(a, b, _)| wanted(a) || wanted(b)).map(|(a, b, d)| if a == b { json!({"name": a, "diff": d}) } else { json!({"name": a, "there": b, "diff": d}) }).collect();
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

#[cfg(test)]
#[path = "script.test.rs"]
mod tests;
