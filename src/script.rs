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
            "description": "A JASS file (a map's war3map.j, a build's, any vJASS) taken apart by functions: each one's line, signature, the functions it calls (`calls`: the file's own; `api`: natives and Blizzard.j's, the rest), the functions it names as code (`refs`: `function F`), the globals it reads and sets, who calls or names it (`callers`), and its anonymized tree: its code written again with its own names taken out (parameters P0.., locals L0.. by order; with anonymize=all the file's functions F and globals G0.. too), literals as values ('A000' as its integer), every operation parenthesized, `not not x` as `x`, an empty `else` dropped, and its hash. With `inline` a call of the file's function that takes nothing and only gives a value (`return e`, or World Editor's condition: guards `if c then return true|false endif` and a last `return`) is that value, so World Editor's Trig_X_Func001C and a build's inlined condition are the same tree; `nulls` false (default) leaves out `set <local> = null`. With `with` (another file) the two are compared: functions the same (name and tree), changed (the name, not the tree), moved (the tree under another name), only in one; give `function` too for both trees and their difference line by line.",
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
            "description": "A map's script run as the game starts it, on jass-vm (wc3-run's VM) with a host that has no game: the globals set, `config`, `main` (with the initialization triggers it runs: TriggerExecute and TriggerEvaluate run the trigger's actions and conditions, ExecuteFunc its function), then `waits` rounds of the threads that waited woken. What it leaves is a virtual map: each object a native made (a unit, a trigger, a region ...) named by the call that made it (`CreateUnit(Player(10), 1848586288, 3416.8, 1501.9, 269.643)`; its handles in it by their names too), with every call made on it in order; the calls on nothing (SetCameraBounds ...); every global's value (an array's elements set) and what went wrong (a fault, the operations' limit). Natives that only read give the same object for the same call (Player(0), Convert*, Get*); values are a host's without a game: numbers and strings worked out (I2S, SubString, Sin ...), GetRandomInt its lowest, the rest zero, false or null; no unit is in a group, no timer runs. With `with` (another script, the same map) the two are compared: objects in one only, objects with other calls, calls on nothing in one only, globals of other values. The game's common.j and Blizzard.j from the project's game= and roots (or `game`, `roots`).",
            "inputSchema": {"type": "object", "properties": {
                "path": file("The script"),
                "archive": {"type": "string", "description": "A map (.w3x, .w3m) to read `path` from"},
                "with": file("Another script to compare with"),
                "with_archive": {"type": "string", "description": "A map to read `with` from"},
                "project": {"type": "string", "description": "A file or folder of the project whose game's scripts are used (default: the one `path` is in)"},
                "game": source::game_schema(),
                "roots": source::roots_schema(),
                "waits": {"type": "integer", "minimum": 0, "maximum": 100, "description": "Rounds of waking the threads that wait (TriggerSleepAction ...) after main (default 0)"},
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
}

/// A script's functions, in the file's order.
pub fn functions(text: &str, o: Options) -> Result<Vec<Function>, String> {
    let program = jass_rs::parse_file(text).map_err(|e| format!("{e:?}"))?;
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
    let here = functions(&text_of(&read_arg(args, "path", "archive")?), o)?;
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

    let there = functions(&text_of(&read_arg(args, "with", "with_archive")?), o)?;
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

/// A native's argument as kept: a value written out, an object, a
/// function.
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
    /// A player's number (`Player(n)`).
    player: Option<i32>,
    /// A group's units, a force's players.
    members: Vec<u32>,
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
    /// ForGroup's unit, ForForce's player: the innermost last.
    enumerated: Vec<u32>,
    waiting: Vec<Thread>,
    pub problems: Vec<String>,
    /// Threads run inside natives deep.
    depth: usize,
}

const LIMIT: u32 = 50_000_000;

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

/// Natives that give what's asked of the game, not a new object.
fn reads(name: &str) -> bool {
    ["Get", "Convert", "Is", "Load", "Player", "Have", "Count"].iter().any(|p| name.starts_with(p)) || name == "OrderId"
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

impl Virtual {
    fn object(&mut self, made: Call) -> u32 {
        self.objects.push(Object { made, calls: Vec::new(), player: None, members: Vec::new() });
        self.objects.len() as u32
    }

    fn members(&self, h: Option<&u32>) -> Vec<u32> {
        h.map(|h| self.objects[*h as usize - 1].members.clone()).unwrap_or_default()
    }

    /// Runs `f` with `args` till it ends, waits (kept) or fails (said).
    fn run(&mut self, vm: &Vm, f: u32, args: Vec<Value>, what: &str) -> Option<Value> {
        if self.depth > 64 {
            self.problems.push(format!("{what}: threads run inside natives 64 deep: not run"));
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
                self.waiting.push(t);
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

    /// The pure natives, worked out.
    fn worked_out(name: &str, a: &[Value]) -> Option<Value> {
        let r = |i: usize| a.get(i).map(real).unwrap_or(0.0);
        let i = |k: usize| a.get(k).map(int).unwrap_or(0);
        let f = |x: f32| Value::Real(x.to_bits());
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
        // The local player: player 0.
        if name == "GetLocalPlayer" {
            (name, args) = ("Player".into(), vec![Value::Int(0)]);
        }
        let call = Call { native: name.clone(), args: args.iter().map(|a| arg(vm, a)).collect() };
        let what = || render(&call, &[]);
        let handles: Vec<u32> = args.iter().filter_map(|a| if let Value::Handle(h) = a { (*h != 0).then_some(*h) } else { None }).collect();
        let code = |k: usize| match args.get(k) {
            Some(Value::Code(Some(f))) => Some(*f),
            _ => None,
        };
        let value = match name.as_str() {
            "TriggerSleepAction" => return Err(Stop::Sleep(Value::Unset)),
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
                let h = self.object(call);
                if let Some(f) = code(0) {
                    self.codes.insert(h, f);
                }
                return Ok(Value::Handle(h));
            }
            "TriggerAddAction" => {
                if let (Some(&t), Some(f)) = (handles.first(), code(1)) {
                    self.actions.entry(t).or_default().push(f);
                }
                if let Some(&t) = handles.first() {
                    self.objects[t as usize - 1].calls.push(call.clone());
                }
                return Ok(Value::Handle(self.object(call)));
            }
            "TriggerAddCondition" => {
                if let (Some(&t), Some(&b)) = (handles.first(), handles.get(1)) {
                    if let Some(&f) = self.codes.get(&b) {
                        self.conditions.entry(t).or_default().push(f);
                    }
                }
                Value::Unset
            }
            "TriggerEvaluate" => {
                let mut all = true;
                for f in handles.first().and_then(|t| self.conditions.get(t)).cloned().unwrap_or_default() {
                    if self.run(vm, f, Vec::new(), &what()) != Some(Value::Bool(true)) {
                        all = false;
                    }
                }
                return Ok(Value::Bool(all));
            }
            "TriggerExecute" | "TriggerExecuteWait" => {
                for f in handles.first().and_then(|t| self.actions.get(t)).cloned().unwrap_or_default() {
                    self.run(vm, f, Vec::new(), &what());
                }
                return Ok(Value::Unset);
            }
            // Groups and forces: their members.
            "GroupAddUnit" | "ForceAddPlayer" => {
                if let (Some(&g), Some(&u)) = (handles.first(), handles.get(1)) {
                    let m = &mut self.objects[g as usize - 1].members;
                    if !m.contains(&u) {
                        m.push(u);
                    }
                }
                Value::Unset
            }
            "GroupRemoveUnit" | "ForceRemovePlayer" => {
                if let (Some(&g), Some(&u)) = (handles.first(), handles.get(1)) {
                    self.objects[g as usize - 1].members.retain(|&x| x != u);
                }
                Value::Unset
            }
            "GroupClear" | "ForceClear" => {
                if let Some(&g) = handles.first() {
                    self.objects[g as usize - 1].members.clear();
                }
                Value::Unset
            }
            "FirstOfGroup" => return Ok(Value::Handle(self.members(handles.first()).first().copied().unwrap_or(0))),
            "CountUnitsInGroup" => return Ok(Value::Int(self.members(handles.first()).len() as i32)),
            "IsUnitInGroup" | "IsPlayerInForce" => return Ok(Value::Bool(handles.len() == 2 && self.members(handles.get(1)).contains(&handles[0]))),
            "ForGroup" | "ForForce" => {
                let m = self.members(handles.first());
                self.each(vm, code(1), m, &what());
                Value::Unset
            }
            "GetEnumUnit" | "GetEnumPlayer" | "GetFilterUnit" | "GetFilterPlayer" => return Ok(Value::Handle(self.enumerated.last().copied().unwrap_or(0))),
            "GetPlayerId" => return Ok(Value::Int(handles.first().and_then(|h| self.objects[*h as usize - 1].player).unwrap_or(0))),
            _ => match returns {
                Ty::Handle if reads(&name) => {
                    let key = format!("{}({})", name, call.args.iter().map(|a| match a { Arg::Text(t) => t.clone(), Arg::Object(h) => format!("#{h}") }).collect::<Vec<_>>().join(", "));
                    if let Some(&h) = self.same.get(&key) {
                        return Ok(Value::Handle(h));
                    }
                    let h = self.object(call);
                    if name == "Player" {
                        self.objects[h as usize - 1].player = Some(int(&args[0]));
                    }
                    self.same.insert(key, h);
                    return Ok(Value::Handle(h));
                }
                Ty::Handle => return Ok(Value::Handle(self.object(call))),
                t => t.zero(),
            },
        };
        // A call that only reads changes nothing.
        if !reads(&name) {
            // On its first object (the unit SetUnitColor colours, not
            // the colour), else on nothing.
            match handles.first() {
                None => self.world.push(call),
                Some(&h) => self.objects[h as usize - 1].calls.push(call),
            }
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
pub struct State {
    pub objects: BTreeMap<String, Vec<String>>,
    pub world: Vec<String>,
    pub globals: BTreeMap<String, String>,
    pub problems: Vec<String>,
    pub waiting: usize,
}

/// The program of `script` with the game's `common` and `blizzard`, run.
pub fn state(common: &[u8], blizzard: &[u8], script: &[u8], waits: usize) -> Result<State, String> {
    let sources: Vec<(&str, &[u8])> = if blizzard.is_empty() { vec![("common.j", common), ("war3map.j", script)] } else { vec![("common.j", common), ("Blizzard.j", blizzard), ("war3map.j", script)] };
    let program = wc3_build::bytecode::strict(&sources)?;
    Ok(run_program(program, waits))
}

fn run_program(program: Program, waits: usize) -> State {
    let vm = Vm::new(Rc::new(program), IEEE);
    let mut host = Virtual::default();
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
    for _ in 0..waits {
        for mut t in std::mem::take(&mut host.waiting) {
            let o = vm.run(&mut t, &mut host, LIMIT);
            host.outcome(o, t, "a thread that waited");
        }
    }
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
        let mut by: Vec<(String, usize)> = ids.iter().map(|&i| (host.objects[i].calls.iter().map(|c| render(c, &base)).collect::<Vec<_>>().join("\n"), i)).collect();
        by.sort();
        for (k, (_, i)) in by.into_iter().enumerate() {
            names[i] = format!("{n} #{}", k + 1);
        }
    }
    let mut objects = BTreeMap::new();
    for (i, o) in host.objects.iter().enumerate() {
        objects.insert(names[i].clone(), o.calls.iter().map(|c| render(c, &names)).collect());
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
    State { objects, world, globals, problems: host.problems, waiting: host.waiting.len() }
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

fn count(l: &[String]) -> HashMap<&str, i64> {
    let mut m: HashMap<&str, i64> = HashMap::new();
    for c in l {
        *m.entry(c.as_str()).or_default() += 1;
    }
    m
}

fn state_tool(args: &Json) -> Result<Json, String> {
    let (common, blizzard) = game_scripts(args)?;
    let waits = args.get("waits").and_then(Json::as_u64).unwrap_or(0) as usize;
    let here = state(&common, &blizzard, &read_arg(args, "path", "archive")?, waits)?;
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
            "waiting": here.waiting,
        }));
    }
    let there = state(&common, &blizzard, &read_arg(args, "with", "with_archive")?, waits)?;
    let only = |a: &State, b: &State| -> Vec<Json> { a.objects.keys().filter(|n| !b.objects.contains_key(*n) && wanted(n)).map(|n| json!(n)).collect() };
    let other: Vec<Json> = here
        .objects
        .iter()
        .filter(|(n, c)| wanted(n) && there.objects.get(*n).is_some_and(|d| d != *c))
        .map(|(n, c)| json!({"name": n, "diff": line_diff(&c.join("\n"), &there.objects[n].join("\n")).into_iter().filter(|l| !l.starts_with(' ')).collect::<Vec<_>>()}))
        .collect();
    let (wa, wb) = (count(&here.world), count(&there.world));
    let mut world: Vec<Json> = Vec::new();
    for (c, n) in &wa {
        let d = n - wb.get(c).copied().unwrap_or(0);
        if d != 0 && wanted(c) {
            world.push(json!([c, d]));
        }
    }
    for (c, n) in &wb {
        if !wa.contains_key(c) && wanted(c) {
            world.push(json!([c, -n]));
        }
    }
    let keys: std::collections::BTreeSet<&String> = here.globals.keys().chain(there.globals.keys()).collect();
    let globals: Vec<Json> = keys.into_iter().filter(|k| wanted(k) && here.globals.get(*k) != there.globals.get(*k)).map(|k| json!([k, here.globals.get(k), there.globals.get(k)])).collect();
    let (oh, ot) = (only(&here, &there), only(&there, &here));
    let same = other.is_empty() && world.is_empty() && globals.is_empty() && oh.is_empty() && ot.is_empty();
    Ok(json!({
        "same": same,
        "objects": [here.objects.len(), there.objects.len()],
        "only_here": cut(oh),
        "only_there": cut(ot),
        "other_calls": cut(other),
        "world": {"note": "a call on nothing: how many more times here than there", "total": world.len(), "items": world.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "globals": {"note": "[name, here, there]", "total": globals.len(), "items": globals.into_iter().skip(offset).take(limit).collect::<Vec<_>>()},
        "problems": {"here": here.problems, "there": there.problems},
        "waiting": [here.waiting, there.waiting],
    }))
}

#[cfg(test)]
#[path = "script.test.rs"]
mod tests;
