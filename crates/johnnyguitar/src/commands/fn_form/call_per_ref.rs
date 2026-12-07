//! `JG/functions/fn_form.cpp` (JohnnyGuitar NVSE 5.28), its reference walks (`RefWalker`): a
//! script function (a lambda or a user-defined function) called once per reference of a cell or
//! of the loaded grid (`CallPerRef`, `CallPerRefEx`) or per mobile object of a process level
//! (`CallPerMobileObject`, `CallPerMobileObjectEx`), each call with the walk's caller (the calling
//! reference, else the player) as its reference and the reference visited as its one argument.
//!
//! The calls are xNVSE's `CallFunctionAlt` (an `InternalFunctionCaller`, the reference as its raw
//! word), which answers true whenever the one argument is set, so the result is the number of
//! references called for. The script's lambda variables are kept for the whole walk (JohnnyGuitar's
//! `LambdaVariableContext`, xNVSE's `SaveLambdaVariables` and `UnsaveLambdaVariables`). A
//! reference is visited when it is not the caller, has none of the flags "still loading", "deleted"
//! and "disabled", is initialised and has a base form (and, in a cell, its 3D), and passes the
//! walk's filters: any of the form types given (its own type or its base's), then the distance and
//! the angle from the caller (the angle is the caller's heading to the reference, through the
//! game's `NiFastATan2`, within the cone either side). A cell's references are walked under the
//! cell's reference lock, each next node read before the call.

use super::super::Handlers;
use engine_core::prelude::*;
use nvse::args::f64_to_i32;
use nvse::commands::string::dtoui3;
use nvse::commands::Read;
use nvse::expr::{Eval, Tok};
use nvse::vars::{Container, Data};
use nvse::{handled, CommandArgs};

#[rustfmt::skip]
pub static COMMANDS: Handlers = &[
    (CALL_PER_REF, call_per_ref, None),
    (CALL_PER_REF_EX, call_per_ref_ex, None),
    (CALL_PER_MOBILE_OBJECT, call_per_mobile_object, None),
    (CALL_PER_MOBILE_OBJECT_EX, call_per_mobile_object_ex, None),
];

// The opcodes (each pinned to its slot's name by a test).
pub(crate) const CALL_PER_REF: u32 = 0x3269;
pub(crate) const CALL_PER_REF_EX: u32 = 0x326a;
pub(crate) const CALL_PER_MOBILE_OBJECT: u32 = 0x326b;
pub(crate) const CALL_PER_MOBILE_OBJECT_EX: u32 = 0x326c;

/// `Script`'s vtable (`IS_TYPE(pScript, Script)`).
const SCRIPT_VTABLE: u32 = 0x0103_7094;
/// The player (`PlayerCharacter::GetSingleton`, `*011DEA3C`).
const PLAYER: u32 = 0x011d_ea3c;
/// `TES::GetSingleton` (`*011DEA10`): its `gridCellArray` (+8) and `currentInterior` (+0x34);
/// `GridCellArray::iDimension` (+0xC) and `pGridCells` (+0x10, a cell pointer per slot, `x + y *
/// iDimension`).
const TES: u32 = 0x011d_ea10;
const TES_GRID: u32 = 8;
const TES_CURRENT_INTERIOR: u32 = 0x34;
const GRID_DIMENSION: u32 = 0xc;
const GRID_CELLS: u32 = 0x10;
/// `TESObjectCELL::CellRefLockEnter` and `CellRefLockLeave` (`00541AC0`, `00541AE0`, `thiscall`)
/// and the cell's `objectList` (+0xAC, a `BSSimpleList` whose first node is in place).
const CELL_LOCK_ENTER: u32 = 0x0054_1ac0;
const CELL_LOCK_LEAVE: u32 = 0x0054_1ae0;
const CELL_OBJECTS: u32 = 0xac;
/// `ProcessLists::GetSingleton` (`011E0E80`): its `objects` (`NiTPrimitiveArray<MobileObject*>`
/// at +4, its `m_pBase` at +8), `beginOffsets` (+0x14) and `endOffsets` (+0x24), four each (high,
/// mid-high, mid-low, low).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const OBJECTS_BASE: u32 = 0x8;
const BEGIN_OFFSETS: u32 = 0x14;
const END_OFFSETS: u32 = 0x24;
const PROCESS_LEVELS: u32 = 4;
/// `TESForm`: its type byte (+4) and flags (+8): initialised (bit 3), deleted (5), disabled (11),
/// still loading (21).
const FORM_TYPE: u32 = 4;
const FORM_FLAGS: u32 = 8;
const INITIALIZED: u32 = 1 << 3;
const DISALLOWED: u32 = (1 << 21) | (1 << 5) | (1 << 11);
/// `TESObjectREFR`: `baseForm` (+0x20), `rot.z` (+0x2C), `pos` (+0x30), `renderState` (+0x64,
/// its `rootNode` at +0x14: `Get3DSimple`).
const REFR_BASE: u32 = 0x20;
const REFR_ROT_Z: u32 = 0x2c;
const REFR_POS: u32 = 0x30;
const REFR_RENDER_STATE: u32 = 0x64;
const RENDER_STATE_ROOT: u32 = 0x14;
/// `NiFastATan2` (`00A811F0`, `cdecl`, the result in ST0), which JohnnyGuitar's `GetAngle` calls
/// with the vector's x then y.
const FAST_ATAN2: u32 = 0x00a8_11f0;
/// `FilterData`'s degrees to radians.
const DEG_TO_RAD: f32 = 0.017_453_292;

/// The distance and angle filter a walk adds, after its type filter (`kFilterFunctions`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    Any,
    Distance,
    Angle,
    DistanceAndAngle,
}

/// `RefWalker::FilterData`.
struct Walk {
    caller: u32,
    script: u32,
    types: Vec<u32>,
    cone: f32,
    heading: f32,
    pos: [f32; 3],
    distance_sq: f32,
    reach: Reach,
}

/// A reference's position (`TESObjectREFR::pos`).
fn position(e: &Engine, reference: u32) -> [f32; 3] {
    let at = reference + REFR_POS;
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

impl Walk {
    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
    // RefWalker::FilterData::FilterData and the filters Cmd_CallPerRef_Execute adds.
    /// A walk from `caller` with the cone (degrees), the caller's heading and position, the
    /// distance (its square kept) and the type filters; the reach filter as JohnnyGuitar picks it:
    /// distance and angle for both above 0, else either one above 0.
    fn new(
        e: &Engine,
        caller: u32,
        script: u32,
        types: Vec<u32>,
        angle: f32,
        distance: f32,
    ) -> Walk {
        let distance_sq = distance * distance;
        let reach = if angle > 0.0 && distance_sq > 0.0 {
            Reach::DistanceAndAngle
        } else if angle > 0.0 {
            Reach::Angle
        } else if distance_sq > 0.0 {
            Reach::Distance
        } else {
            Reach::Any
        };
        Walk {
            caller,
            script,
            types,
            cone: angle * DEG_TO_RAD,
            heading: e.mem.f32(caller + REFR_ROT_Z),
            pos: position(e, caller),
            distance_sq,
            reach,
        }
    }

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
    // RefWalker::FilterData::CheckFormType.
    /// Any of the types is the reference's own or its base's.
    fn check_form_type(&self, e: &Engine, reference: u32) -> bool {
        let own = u32::from(e.mem.u8(reference + FORM_TYPE));
        let base = e.mem.u32(reference + REFR_BASE);
        let base_type = u32::from(e.mem.u8(base + FORM_TYPE));
        self.types.iter().any(|&t| own == t || base_type == t)
    }

    /// The vector from the caller to the reference (`apRef->pos - NiPoint3(kPosAndDist)`).
    fn vector(&self, e: &Engine, reference: u32) -> [f32; 3] {
        let p = position(e, reference);
        [p[0] - self.pos[0], p[1] - self.pos[1], p[2] - self.pos[2]]
    }

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
    // RefWalker::FilterData::GetAngle.
    /// The heading to the vector (`NiFastATan2` of its x and y) less the caller's, brought within
    /// a half turn either way.
    fn angle(&self, e: &mut Engine, v: [f32; 3]) -> f32 {
        let mut angle = e.call(FAST_ATAN2, &args![v[0], v[1]]).f32() - self.heading;
        let pi = std::f32::consts::PI;
        let two_pi = std::f32::consts::PI * 2.0;
        if angle < -pi {
            angle += two_pi;
        } else if angle > pi {
            angle -= two_pi;
        }
        angle
    }

    // Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
    // RefWalker::FilterData::operator(), CheckDistance, CheckAngle, CheckDistanceAndAngle.
    /// The type filter (with types), then the reach filter.
    fn passes(&self, e: &mut Engine, reference: u32) -> bool {
        if !self.types.is_empty() && !self.check_form_type(e, reference) {
            return false;
        }
        let sqr = |v: [f32; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        match self.reach {
            Reach::Any => true,
            Reach::Distance => sqr(self.vector(e, reference)) <= self.distance_sq,
            Reach::Angle => {
                let v = self.vector(e, reference);
                self.angle(e, v).abs() <= self.cone
            }
            Reach::DistanceAndAngle => {
                let v = self.vector(e, reference);
                if sqr(v) > self.distance_sq {
                    return false;
                }
                self.angle(e, v).abs() <= self.cone
            }
        }
    }

    /// Whether a walk may visit the object: not the caller, none of the disallowed flags,
    /// initialised, with a base form.
    fn visitable(&self, e: &Engine, object: u32) -> bool {
        if object == 0 || object == self.caller {
            return false;
        }
        let flags = e.mem.u32(object + FORM_FLAGS);
        flags & DISALLOWED == 0 && flags & INITIALIZED != 0 && e.mem.u32(object + REFR_BASE) != 0
    }
}

/// `CallUDF` (xNVSE's `CallFunctionAlt`): the script called with the caller as its reference and
/// the reference as its argument; 1, as `CallFunctionAlt` answers true when its argument is set.
#[cfg(not(test))]
fn call_udf(e: &mut Engine, script: u32, caller: u32, reference: u32) -> u32 {
    nvse::functions::call(
        e,
        nvse::functions::Caller::internal(script, caller, 0, vec![reference]),
    );
    1
}

/// The tests' hook, run on each reference the stand-in is called for.
#[cfg(test)]
type OnCall = fn(&mut Engine, u32);

#[cfg(test)]
thread_local! {
    static CALLS: std::cell::RefCell<Vec<(u32, u32, u32)>> =
        const { std::cell::RefCell::new(Vec::new()) };
    static ON_CALL: std::cell::RefCell<Option<OnCall>> =
        const { std::cell::RefCell::new(None) };
}

/// The tests' stand-in: the call recorded (script, caller, reference), then the test's hook run
/// on the reference.
#[cfg(test)]
fn call_udf(e: &mut Engine, script: u32, caller: u32, reference: u32) -> u32 {
    CALLS.with(|c| c.borrow_mut().push((script, caller, reference)));
    if let Some(hook) = ON_CALL.with(|h| *h.borrow()) {
        hook(e, reference);
    }
    1
}

/// The calls recorded since the last look (script, caller, reference).
#[cfg(test)]
fn calls() -> Vec<(u32, u32, u32)> {
    CALLS.with(|c| std::mem::take(&mut *c.borrow_mut()))
}

/// What the tests' stand-in runs on each reference it is called for (none: nothing).
#[cfg(test)]
fn on_call(hook: Option<OnCall>) {
    ON_CALL.with(|h| *h.borrow_mut() = hook);
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// RefWalker::IterateCellReferencesFiltered.
/// The cell's references under its lock, each with 3D that the walk may visit and that passes
/// its filters called for; how many calls.
fn walk_cell(e: &mut Engine, cell: u32, walk: &Walk) -> u32 {
    let mut count = 0;
    e.call(CELL_LOCK_ENTER, &args![cell]);
    let mut node = cell + CELL_OBJECTS;
    while node != 0 && !(e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0) {
        let reference = e.mem.u32(node);
        node = e.mem.u32(node + 4);
        if !walk.visitable(e, reference) {
            continue;
        }
        let render_state = e.mem.u32(reference + REFR_RENDER_STATE);
        if render_state == 0 || e.mem.u32(render_state + RENDER_STATE_ROOT) == 0 {
            continue;
        }
        if walk.passes(e, reference) {
            count += call_udf(e, walk.script, walk.caller, reference);
        }
    }
    e.call(CELL_LOCK_LEAVE, &args![cell]);
    count
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// RefWalker::IterateCells.
/// The cell's walk, or without one every cell of the loaded grid's, column by column.
fn walk_cells(e: &mut Engine, cell: u32, walk: &Walk) -> u32 {
    if cell != 0 {
        return walk_cell(e, cell, walk);
    }
    let grid = e.mem.u32(e.mem.u32(TES) + TES_GRID);
    let size = e.mem.u32(grid + GRID_DIMENSION) as i32;
    let cells = e.mem.u32(grid + GRID_CELLS);
    let mut count = 0;
    for x in 0..size {
        for y in 0..size {
            let slot = cells.wrapping_add(4 * (x + y * size) as u32);
            let cell = e.mem.u32(slot);
            if cell != 0 {
                count += walk_cell(e, cell, walk);
            }
        }
    }
    count
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// RefWalker::IterateMobileObjects.
/// The mobile objects of the process level that the walk may visit and that pass its filters
/// called for; how many calls.
fn walk_mobile_objects(e: &mut Engine, level: u32, walk: &Walk) -> u32 {
    let begin = e.mem.u32(PROCESS_LISTS + BEGIN_OFFSETS + 4 * level);
    let end = e.mem.u32(PROCESS_LISTS + END_OFFSETS + 4 * level);
    let mut count = 0;
    for i in begin..end {
        let objects = e.mem.u32(PROCESS_LISTS + OBJECTS_BASE);
        let object = e.mem.u32(objects.wrapping_add(4 * i));
        if walk.visitable(e, object) && walk.passes(e, object) {
            count += call_udf(e, walk.script, walk.caller, object);
        }
    }
    count
}

/// The walk's caller: the calling reference, else the player.
fn caller(e: &Engine, a: &CommandArgs) -> u32 {
    if a.this_obj != 0 {
        a.this_obj
    } else {
        e.mem.u32(PLAYER)
    }
}

/// A script function (`IS_TYPE(pScript, Script)`).
fn is_script(e: &Engine, form: u32) -> bool {
    form != 0 && e.mem.u32(form) == SCRIPT_VTABLE
}

/// The cell a cell walk takes: the one given when it is a cell, else the current interior (none
/// outside: the loaded grid).
fn walk_cell_of(e: &Engine, given: u32) -> u32 {
    if given != 0 && e.mem.u32(given) == super::VTBL_CELL {
        return given;
    }
    e.mem.u32(e.mem.u32(TES) + TES_CURRENT_INTERIOR)
}

/// The walk with the script's lambda variables kept (`LambdaVariableContext`).
fn with_variables(e: &mut Engine, script: u32, f: impl FnOnce(&mut Engine) -> u32) -> u32 {
    nvse::lambda::save_variables(e, script);
    let count = f(e);
    nvse::lambda::unsave_variables(e, script);
    count
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_CallPerRef_Execute.
/// The script called for each reference of the cell (the current interior's, or the loaded
/// grid's, without a cell), with the form type (none for 0), distance (a negative one is 0) and
/// angle filters; the result the number of calls, 0 for a read that failed or no script.
fn call_per_ref(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let script = read.form(0);
    if !(read.ok && is_script(e, script)) {
        return handled(true);
    }
    let form_type = read.int(1, 0);
    let mut distance = read.float(2, 0.0);
    let angle = read.float(3, -f32::MAX);
    if distance < 0.0 {
        distance = 0.0;
    }
    let cell = walk_cell_of(e, read.form(4));
    let types = if form_type != 0 {
        vec![form_type]
    } else {
        Vec::new()
    };
    let walk = Walk::new(e, caller(e, &a), script, types, angle, distance);
    let count = with_variables(e, script, |e| walk_cells(e, cell, &walk));
    a.set_result(e, f64::from(count));
    handled(true)
}

/// An array's elements as form types (`GetElements`, each `GetNumber` taken as a `FORM_TYPE`: 0
/// for an element that is not a number); none for no array.
fn form_types(e: &Engine, array: u32) -> Vec<u32> {
    let Some(a) = nvse::vars::array(e, array) else {
        return Vec::new();
    };
    let data: Vec<&Data> = match &a.elements {
        Container::Array(v) => v.iter().map(|el| &el.data).collect(),
        Container::NumMap(v) => v.iter().map(|(_, el)| &el.data).collect(),
        Container::StrMap(v) => v.iter().map(|(_, el)| &el.data).collect(),
    };
    data.into_iter()
        .map(|d| match d {
            Data::Number(n) => dtoui3(*n),
            _ => 0,
        })
        .collect()
}

/// A `PluginExpressionEvaluator` over the command's words, alive for the whole of `f`, which gets
/// the arguments when `ExtractArgs` read them; its errors reported at the end.
fn with_eval(e: &mut Engine, a: &CommandArgs, f: impl FnOnce(&mut Engine, &Eval, &[Tok])) {
    let mut ev = Eval::new(e, a);
    nvse::expr::with_evaluator(e, |e| {
        if let Some(toks) = ev.extract_args(e) {
            f(e, &ev, &toks);
        }
    });
    nvse::expr::report(e, &ev);
}

/// An argument's `GetFloat` as a `float` (none given: the default).
fn float_arg(e: &mut Engine, ev: &Eval, toks: &[Tok], i: usize, default: f32) -> f32 {
    match toks.get(i) {
        Some(t) => ev.get_number(e, t) as f32,
        None => default,
    }
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_CallPerRefEx_Execute.
/// [`call_per_ref`] with an array of form types (an empty or missing array: nothing), the
/// distance, angle and cell optional; the result the number of calls.
fn call_per_ref_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    with_eval(e, &a, |e, ev, toks| {
        let Some(script) = toks.first().map(|t| ev.get_form(e, t)) else {
            return;
        };
        if !is_script(e, script) {
            return;
        }
        let array = toks.get(1).map_or(0, |t| ev.get_array_id(e, t));
        let types = form_types(e, array);
        if types.is_empty() {
            return;
        }
        let mut distance = float_arg(e, ev, toks, 2, 0.0);
        let angle = float_arg(e, ev, toks, 3, -f32::MAX);
        let given = toks.get(4).map_or(0, |t| ev.get_form(e, t));
        if distance < 0.0 {
            distance = 0.0;
        }
        let cell = walk_cell_of(e, given);
        let walk = Walk::new(e, caller(e, &a), script, types, angle, distance);
        let count = with_variables(e, script, |e| walk_cells(e, cell, &walk));
        a.set_result(e, f64::from(count));
    });
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_CallPerMobileObject_Execute.
/// The script called for each mobile object of the process level (0 high to 3 low) with the form
/// type filter (none for 0); the result the number of calls. A level outside 0 to 3 calls
/// nothing: 5.28 reads the process lists' offsets at that index unchecked.
fn call_per_mobile_object(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    let read = Read::of(e, &a);
    let script = read.form(0);
    if !(read.ok && is_script(e, script)) {
        return handled(true);
    }
    let level = read.int(1, u32::MAX);
    let form_type = read.int(2, 0);
    let types = if form_type != 0 {
        vec![form_type]
    } else {
        Vec::new()
    };
    let walk = Walk::new(e, caller(e, &a), script, types, 0.0, 0.0);
    let count = with_variables(e, script, |e| {
        if level < PROCESS_LEVELS {
            walk_mobile_objects(e, level, &walk)
        } else {
            0
        }
    });
    a.set_result(e, f64::from(count));
    handled(true)
}

// Translated from JohnnyGuitar NVSE 5.28 (0eaeb5f), JG/functions/fn_form.cpp:
// Cmd_CallPerMobileObjectEx_Execute.
/// [`call_per_mobile_object`] with an array of form types (an empty or missing array: nothing);
/// the level is the number truncated to an integer. The result the number of calls.
fn call_per_mobile_object_ex(e: &mut Engine, w: &[u32]) -> Ret {
    let a = CommandArgs::new(w);
    a.set_result(e, 0.0);
    with_eval(e, &a, |e, ev, toks| {
        let Some(script) = toks.first().map(|t| ev.get_form(e, t)) else {
            return;
        };
        if !is_script(e, script) {
            return;
        }
        let array = toks.get(2).map_or(0, |t| ev.get_array_id(e, t));
        let types = form_types(e, array);
        if types.is_empty() {
            return;
        }
        let level = toks
            .get(1)
            .map_or(0, |t| f64_to_i32(ev.get_number(e, t)) as u32);
        let walk = Walk::new(e, caller(e, &a), script, types, 0.0, 0.0);
        let count = with_variables(e, script, |e| {
            if level < PROCESS_LEVELS {
                walk_mobile_objects(e, level, &walk)
            } else {
                0
            }
        });
        a.set_result(e, f64::from(count));
    });
    handled(true)
}

#[cfg(test)]
#[path = "call_per_ref_tests.rs"]
mod tests;
