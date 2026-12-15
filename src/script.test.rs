use super::*;

const WE: &str = "
globals
    integer udg_n = 0
    trigger gg_trg_T = null
endglobals
function Trig_T_Func001C takes nothing returns boolean
    if ( not ( udg_n == 1 ) ) then
        return false
    endif
    return true
endfunction
function Trig_T_Actions takes nothing returns nothing
    local unit u = null
    if ( Trig_T_Func001C() ) then
        set udg_n = ( udg_n + 1 )
    else
    endif
    set u = null
endfunction
function InitTrig_T takes nothing returns nothing
    set gg_trg_T = CreateTrigger(  )
    call TriggerAddAction( gg_trg_T, function Trig_T_Actions )
endfunction
";

const BUILT: &str = "
globals
    integer udg_n = 0
    trigger gg_trg_T = null
endglobals
function Trig_T_Actions takes nothing returns nothing
    local unit x
    if udg_n == 1 then
        set udg_n = udg_n + 1
    endif
endfunction
function main takes nothing returns nothing
    set gg_trg_T = CreateTrigger()
    call TriggerAddAction(gg_trg_T, function Trig_T_Actions)
endfunction
";

const ON: Options = Options { all: false, inline: true, nulls: false };

#[test]
fn a_functions_calls_refs_and_callers() {
    let f = functions(WE, ON).unwrap();
    let init = f.iter().find(|f| f.name == "InitTrig_T").unwrap();
    assert_eq!(init.api, ["CreateTrigger", "TriggerAddAction"]);
    assert_eq!(init.refs, ["Trig_T_Actions"]);
    assert_eq!(init.sets, ["gg_trg_T"]);
    let actions = f.iter().find(|f| f.name == "Trig_T_Actions").unwrap();
    assert_eq!(actions.calls, ["Trig_T_Func001C"]);
    assert_eq!(actions.callers, ["InitTrig_T"]);
    assert_eq!(actions.reads, ["udg_n"]);
}

#[test]
fn world_editors_and_a_builds_actions_are_one_tree() {
    let (a, b) = (functions(WE, ON).unwrap(), functions(BUILT, ON).unwrap());
    let get = |l: &[Function]| l.iter().find(|f| f.name == "Trig_T_Actions").unwrap().tree.clone();
    assert_eq!(get(&a), get(&b), "{}\n---\n{}", get(&a), get(&b));
    assert_eq!(get(&a), "function takes nothing returns nothing\n    local unit L0\n    if (udg_n == 1) then\n        set udg_n = (udg_n + 1)\n    endif");
    // Without inlining, the call is there.
    let plain = functions(WE, Options { inline: false, ..ON }).unwrap();
    assert!(get(&plain).contains("Trig_T_Func001C()"));
}

#[test]
fn guards_fold_into_one_value() {
    let src = "function C takes nothing returns boolean
    if not (udg_a) then
        return false
    endif
    if (udg_b) then
        return true
    endif
    return false
endfunction
function U takes nothing returns boolean
    return C()
endfunction";
    let f = functions(src, ON).unwrap();
    assert_eq!(f[1].tree.lines().nth(1).unwrap().trim(), "return (udg_a and udg_b)");
}

#[test]
fn anonymized_all_takes_globals_and_functions_out() {
    let f = functions(WE, Options { all: true, ..ON }).unwrap();
    let init = f.iter().find(|f| f.name == "InitTrig_T").unwrap();
    assert_eq!(init.tree, "function takes nothing returns nothing\n    set G0 = CreateTrigger()\n    call TriggerAddAction(G0, function F0)");
}

#[test]
fn lines_differ_as_a_unified_diff_would() {
    assert_eq!(line_diff("a\nb\nc", "a\nx\nc"), [" a", "-b", "+x", " c"]);
}

const COMMON: &str = "
type agent extends handle
type player extends agent
type unit extends agent
type trigger extends agent
type triggeraction extends handle
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native SetUnitColor takes unit u, integer c returns nothing
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerExecute takes trigger whichTrigger returns nothing
native SetCameraBounds takes real x returns nothing
native I2S takes integer i returns string
";

fn script(order: &[&str]) -> String {
    format!(
        "globals
    integer udg_n = 0
    string udg_s = null
    unit array udg_u
    trigger gg_trg_T = null
endglobals
function Act takes nothing returns nothing
    set udg_n = udg_n + GetPlayerId(Player(3))
    set udg_s = I2S(udg_n)
endfunction
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
{}
    set gg_trg_T = CreateTrigger()
    call TriggerAddAction(gg_trg_T, function Act)
    call TriggerExecute(gg_trg_T)
endfunction
",
        order.join("\n")
    )
}

#[test]
fn a_scripts_virtual_map() {
    let s = state(COMMON.as_bytes(), b"", script(&["    set udg_u[2] = CreateUnit(Player(0), 1, 1.0, 2.0, 0.0)", "    call SetUnitColor(udg_u[2], 3)", "    call SetCameraBounds(1.0)"]).as_bytes(), 0).unwrap();
    assert!(s.problems.is_empty(), "{:?}", s.problems);
    // Named by the global holding it.
    assert_eq!(s.objects["udg_u[2]"], ["SetUnitColor(udg_u[2], 3)"]);
    assert_eq!(s.objects["gg_trg_T"], ["TriggerAddAction(gg_trg_T, function Act)"]);
    assert_eq!(s.world, ["SetCameraBounds(1.0)"]);
    // The trigger's action ran.
    assert_eq!(s.globals["udg_n"], "3");
    assert_eq!(s.globals["udg_s"], "\"3\"");
    assert_eq!(s.globals["udg_u[2]"], "udg_u[2]");
    assert!(!s.globals.contains_key("udg_u[0]"));
}

#[test]
fn order_doesnt_change_the_state_but_a_value_does() {
    let a = ["    call SetCameraBounds(1.0)", "    set udg_u[0] = CreateUnit(Player(0), 1, 1.0, 2.0, 0.0)", "    set udg_u[1] = CreateUnit(Player(1), 1, 1.0, 2.0, 0.0)"];
    let b = [a[2], a[0], a[1]];
    let run = |l: &[&str]| state(COMMON.as_bytes(), b"", script(l).as_bytes(), 0).unwrap();
    let (x, y) = (run(&a), run(&b));
    assert_eq!(x.objects, y.objects);
    assert_eq!(x.globals, y.globals);
    let z = run(&[a[0], a[1], "    call SetUnitColor(CreateUnit(Player(1), 1, 1.0, 2.5, 0.0), 1)"]);
    assert_ne!(x.objects, z.objects);
}

const GROUPS: &str = "
type agent extends handle
type player extends agent
type unit extends agent
type group extends agent
native Player takes integer number returns player
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native CreateGroup takes nothing returns group
native GroupAddUnit takes group g, unit u returns nothing
native GroupRemoveUnit takes group g, unit u returns nothing
native FirstOfGroup takes group g returns unit
native ForGroup takes group g, code c returns nothing
native GetEnumUnit takes nothing returns unit
native KillUnit takes unit u returns nothing
";

#[test]
fn groups_hold_their_units() {
    let s = state(GROUPS.as_bytes(), b"", b"globals
    integer udg_n = 0
endglobals
function Kill takes nothing returns nothing
    call KillUnit(GetEnumUnit())
    set udg_n = udg_n + 1
endfunction
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    local group g = CreateGroup()
    local unit u
    call GroupAddUnit(g, CreateUnit(Player(0), 1, 0.0, 0.0, 0.0))
    call GroupAddUnit(g, CreateUnit(Player(0), 2, 0.0, 0.0, 0.0))
    call ForGroup(g, function Kill)
    loop
        set u = FirstOfGroup(g)
        exitwhen u == null
        call GroupRemoveUnit(g, u)
    endloop
endfunction
", 0).unwrap();
    assert!(s.problems.is_empty(), "{:?}", s.problems);
    assert_eq!(s.globals["udg_n"], "2");
    assert!(s.objects["CreateUnit(Player(0), 2, 0.0, 0.0, 0.0)"].contains(&"KillUnit(CreateUnit(Player(0), 2, 0.0, 0.0, 0.0))".to_string()));
}

#[test]
fn objects_made_alike_are_told_apart_by_what_was_done() {
    let run = |order: [&str; 2]| state(GROUPS.as_bytes(), b"", format!("function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    call {}
    call {}
endfunction
", order[0], order[1]).as_bytes(), 0).unwrap();
    let (a, b) = ("KillUnit(CreateUnit(Player(0), 1, 0.0, 0.0, 0.0))", "GroupAddUnit(CreateGroup(), CreateUnit(Player(0), 1, 0.0, 0.0, 0.0))");
    assert_eq!(run([a, b]).objects, run([b, a]).objects);
}
