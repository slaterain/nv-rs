//! Tests of the reference walks, called through their records, over cells, a loaded grid and
//! process lists built in the test's memory; the script calls recorded by the module's stand-in,
//! the cell locks and `NiFastATan2` by stand-ins at their addresses. Expectations from 5.28's
//! `RefWalker` (`JG/functions/fn_form.cpp`).

use super::*;
use crate::test_support::*;
use nvse::vars::{self, Key, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// Form types: an NPC reference (`ACHR`), an object reference (`REFR`), an NPC base, a weapon.
const ACHR: u8 = 0x3b;
const REFR: u8 = 0x3a;
const NPC: u8 = 0x2a;
const WEAP: u8 = 0x28;

/// A cell at a fixed place, for the hook that edits its list during a walk.
const FIXED_CELL: u32 = 0x0300_e000;

/// [`engine`] with the globals' pages mapped (TES, the player, the process lists), the lock
/// stand-ins recording into `locks`, `NiFastATan2` standing in as `atan2(first, second)`, a
/// current interior of none and an empty grid, and the recorded calls cleared.
fn game(locks: &Rc<RefCell<Vec<(u32, u32)>>>) -> Engine {
    let mut e = engine(true);
    e.map(0x011d_e000, 0x3000);
    for addr in [CELL_LOCK_ENTER, CELL_LOCK_LEAVE] {
        let l = locks.clone();
        e.register_double(addr, move |_, a| {
            l.borrow_mut().push((addr, a[0]));
            Ret::default()
        });
    }
    e.register(FAST_ATAN2, |_, a| {
        f32::from_bits(a[0]).atan2(f32::from_bits(a[1])).into_ret()
    });
    let tes = e.mem.alloc(0x80);
    let grid = e.mem.alloc(0x28);
    e.mem.set_u32(tes + TES_GRID, grid);
    e.mem.set_u32(TES, tes);
    let player = reference(&mut e, ACHR, NPC, [0.0; 3]);
    e.mem.set_u32(PLAYER, player);
    calls();
    on_call(None);
    e
}

/// A reference of `kind` with a base of `base_kind`, initialised, with 3D, at `pos`.
fn reference(e: &mut Engine, kind: u8, base_kind: u8, pos: [f32; 3]) -> u32 {
    let base = e.mem.alloc(0x40);
    e.mem.set_u8(base + FORM_TYPE, base_kind);
    let r = e.mem.alloc(0x80);
    e.mem.set_u8(r + FORM_TYPE, kind);
    e.mem.set_u32(r + FORM_FLAGS, INITIALIZED);
    e.mem.set_u32(r + REFR_BASE, base);
    for (i, v) in pos.iter().enumerate() {
        e.mem.set_f32(r + REFR_POS + 4 * i as u32, *v);
    }
    let render_state = e.mem.alloc(0x20);
    let root = e.mem.alloc(0x10);
    e.mem.set_u32(render_state + RENDER_STATE_ROOT, root);
    e.mem.set_u32(r + REFR_RENDER_STATE, render_state);
    r
}

/// A cell at `at` (or a new one) whose object list holds `items` in order.
fn cell_at(e: &mut Engine, at: Option<u32>, items: &[u32]) -> u32 {
    let cell = at.unwrap_or_else(|| e.mem.alloc(0x100));
    e.mem.set_u32(cell, crate::commands::fn_form::VTBL_CELL);
    let mut node = cell + CELL_OBJECTS;
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(node, item);
        let next = if i + 1 < items.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    cell
}

fn cell(e: &mut Engine, items: &[u32]) -> u32 {
    cell_at(e, None, items)
}

/// A function script, its id `id` (as `LookupFormByID` finds it here).
fn script(e: &mut Engine, id: u32) -> u32 {
    let s = e.mem.alloc(0x60);
    e.mem.set_u32(s, SCRIPT_VTABLE);
    e.mem.set_u32(s + 0xc, id);
    s
}

/// Calls `opcode` with `args` on `this` (0 for none): the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> f64 {
    let mut words = line(e, opcode, args);
    words[2] = this;
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    e.call(execute, &words);
    e.mem.f64(RESULT)
}

/// The references called for, in order.
fn visited() -> Vec<u32> {
    calls().into_iter().map(|(_, _, r)| r).collect()
}

/// Each opcode is its `fn_form` slot's.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (CALL_PER_REF, "CallPerRef"),
        (CALL_PER_REF_EX, "CallPerRefEx"),
        (CALL_PER_MOBILE_OBJECT, "CallPerMobileObject"),
        (CALL_PER_MOBILE_OBJECT_EX, "CallPerMobileObjectEx"),
    ] {
        let slot = crate::table::slot(opcode).unwrap();
        assert_eq!((slot.name, slot.file), (name, "fn_form"));
    }
}

/// CallPerRef on a cell: under its lock, every reference called for with the caller as the
/// call's reference, except the caller itself, a null item, and one still loading, deleted,
/// disabled, not initialised, without a base or without 3D; the result the number of calls.
#[test]
fn per_ref_skips_what_jg_skips() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let caller = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let first = reference(&mut e, REFR, WEAP, [1.0, 0.0, 0.0]);
    let second = reference(&mut e, ACHR, NPC, [2.0, 0.0, 0.0]);
    let mut skipped = Vec::new();
    for flags in [
        INITIALIZED | 1 << 21,
        INITIALIZED | 1 << 5,
        INITIALIZED | 1 << 11,
        0,
    ] {
        let r = reference(&mut e, REFR, WEAP, [0.0; 3]);
        e.mem.set_u32(r + FORM_FLAGS, flags);
        skipped.push(r);
    }
    let no_base = reference(&mut e, REFR, WEAP, [0.0; 3]);
    e.mem.set_u32(no_base + REFR_BASE, 0);
    let no_3d = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let rs = e.mem.u32(no_3d + REFR_RENDER_STATE);
    e.mem.set_u32(rs + RENDER_STATE_ROOT, 0);
    let no_state = reference(&mut e, REFR, WEAP, [0.0; 3]);
    e.mem.set_u32(no_state + REFR_RENDER_STATE, 0);
    let mut items = vec![caller, first, 0];
    items.extend(&skipped);
    items.extend([no_base, no_3d, no_state, second]);
    let c = cell(&mut e, &items);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);

    let r = call_on(
        &mut e,
        CALL_PER_REF,
        caller,
        &[form_arg(1), int(0), num(0.0), num(0.0), form_arg(2)],
    );
    assert_eq!(r, 2.0);
    assert_eq!(calls(), [(s, caller, first), (s, caller, second)]);
    assert_eq!(
        locks.borrow().as_slice(),
        &[(CELL_LOCK_ENTER, c), (CELL_LOCK_LEAVE, c)]
    );
}

/// CallPerRef without a calling reference: the player is the caller (passed over in the walk
/// and given to each call).
#[test]
fn per_ref_caller_is_the_player_without_a_reference() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let player = e.mem.u32(PLAYER);
    let other = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let c = cell(&mut e, &[player, other]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);
    let r = call_on(
        &mut e,
        CALL_PER_REF,
        0,
        &[form_arg(1), int(0), num(0.0), num(0.0), form_arg(2)],
    );
    assert_eq!(r, 1.0);
    assert_eq!(calls(), [(s, player, other)]);
}

/// The form type filter takes the reference's own type or its base's; 0 is no filter.
#[test]
fn per_ref_filters_by_own_or_base_type() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let actor = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let weapon = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let c = cell(&mut e, &[actor, weapon]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);
    for (kind, expected) in [
        (i32::from(ACHR), vec![actor]),
        (i32::from(NPC), vec![actor]),
        (i32::from(WEAP), vec![weapon]),
        (i32::from(REFR), vec![weapon]),
        (0, vec![actor, weapon]),
        (0x45, vec![]),
    ] {
        let r = call_on(
            &mut e,
            CALL_PER_REF,
            0,
            &[form_arg(1), int(kind), num(0.0), num(0.0), form_arg(2)],
        );
        assert_eq!(r, expected.len() as f64, "type {kind:#x}");
        assert_eq!(visited(), expected, "type {kind:#x}");
    }
}

/// The distance filter: within the distance (squared, from the caller's position) passes, beyond
/// it not; a negative distance is no filter.
#[test]
fn per_ref_filters_by_distance() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let caller = reference(&mut e, ACHR, NPC, [10.0, 10.0, 0.0]);
    let near = reference(&mut e, REFR, WEAP, [13.0, 14.0, 0.0]);
    let far = reference(&mut e, REFR, WEAP, [13.0, 14.0, 1.0]);
    let c = cell(&mut e, &[near, far]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);
    let run = |e: &mut Engine, d: f64| {
        call_on(
            e,
            CALL_PER_REF,
            caller,
            &[form_arg(1), int(0), num(d), num(0.0), form_arg(2)],
        )
    };
    assert_eq!(run(&mut e, 5.0), 1.0);
    assert_eq!(visited(), [near]);
    assert_eq!(run(&mut e, 6.0), 2.0);
    assert_eq!(visited(), [near, far]);
    assert_eq!(run(&mut e, -1.0), 2.0);
    assert_eq!(visited(), [near, far]);
}

/// The angle filter: the heading to the reference (`NiFastATan2` of the vector's x and y) less
/// the caller's heading, brought within a half turn, within the cone (degrees) either side.
#[test]
fn per_ref_filters_by_angle_from_the_heading() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let caller = reference(&mut e, ACHR, NPC, [0.0; 3]);
    // Facing +y (heading 0).
    let ahead = reference(&mut e, REFR, WEAP, [1.0, 10.0, 0.0]);
    let side = reference(&mut e, REFR, WEAP, [9.0, 1.0, 0.0]);
    let behind = reference(&mut e, REFR, WEAP, [-1.0, -10.0, 0.0]);
    let c = cell(&mut e, &[ahead, side, behind]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);
    let run = |e: &mut Engine, angle: f64, distance: f64| {
        call_on(
            e,
            CALL_PER_REF,
            caller,
            &[form_arg(1), int(0), num(distance), num(angle), form_arg(2)],
        )
    };
    assert_eq!(run(&mut e, 10.0, 0.0), 1.0);
    assert_eq!(visited(), [ahead]);
    assert_eq!(run(&mut e, 90.0, 0.0), 2.0);
    assert_eq!(visited(), [ahead, side]);
    // Facing -y (heading pi): the one behind is ahead, after the wrap to within a half turn.
    e.mem.set_f32(caller + REFR_ROT_Z, std::f32::consts::PI);
    assert_eq!(run(&mut e, 10.0, 0.0), 1.0);
    assert_eq!(visited(), [behind]);
    // Distance and angle together: both must pass.
    e.mem.set_f32(caller + REFR_ROT_Z, 0.0);
    assert_eq!(run(&mut e, 90.0, 10.0), 1.0);
    assert_eq!(visited(), [side]);
    // A cone of 0 or less is no angle filter.
    assert_eq!(run(&mut e, 0.0, 0.0), 3.0);
    assert_eq!(visited(), [ahead, side, behind]);
}

/// Without a cell (or with a form that is not one): the current interior's references; without
/// an interior, every loaded grid cell's, column by column (x outer, then y), each under its own
/// lock.
#[test]
fn per_ref_walks_the_interior_or_the_grid() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let refs: Vec<u32> = (0..4)
        .map(|_| reference(&mut e, REFR, WEAP, [0.0; 3]))
        .collect();
    let cells: Vec<u32> = refs.iter().map(|&r| cell(&mut e, &[r])).collect();
    let tes = e.mem.u32(TES);
    let grid = e.mem.u32(tes + TES_GRID);
    let slots = e.mem.alloc(16);
    e.mem.set_u32(grid + GRID_DIMENSION, 2);
    e.mem.set_u32(grid + GRID_CELLS, slots);
    // Slots by x + 2y: (0,0), (1,0), (0,1), (1,1); (1,0) empty.
    e.mem.set_u32(slots, cells[0]);
    e.mem.set_u32(slots + 4, 0);
    e.mem.set_u32(slots + 8, cells[1]);
    e.mem.set_u32(slots + 12, cells[2]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    let not_a_cell = reference(&mut e, REFR, WEAP, [0.0; 3]);
    script_ref(&mut e, 2, not_a_cell);

    assert_eq!(call_on(&mut e, CALL_PER_REF, 0, &[form_arg(1)]), 3.0);
    assert_eq!(visited(), [refs[0], refs[1], refs[2]]);
    assert_eq!(
        locks
            .borrow()
            .iter()
            .filter(|l| l.0 == CELL_LOCK_ENTER)
            .map(|l| l.1)
            .collect::<Vec<_>>(),
        [cells[0], cells[1], cells[2]]
    );

    e.mem.set_u32(tes + TES_CURRENT_INTERIOR, cells[3]);
    let r = call_on(
        &mut e,
        CALL_PER_REF,
        0,
        &[form_arg(1), int(0), num(0.0), num(0.0), form_arg(2)],
    );
    assert_eq!(r, 1.0);
    assert_eq!(visited(), [refs[3]]);
}

/// The hook: the fixed cell's first node loses its next.
fn unlink_rest(e: &mut Engine, _: u32) {
    e.mem.set_u32(FIXED_CELL + CELL_OBJECTS + 4, 0);
}

/// The walk reads each next node before the call, so a call that unlinks the rest of the list
/// does not stop it.
#[test]
fn per_ref_reads_the_next_node_before_the_call() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let first = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let second = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let c = cell_at(&mut e, Some(FIXED_CELL), &[first, second]);
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);
    on_call(Some(unlink_rest));
    let r = call_on(
        &mut e,
        CALL_PER_REF,
        0,
        &[form_arg(1), int(0), num(0.0), num(0.0), form_arg(2)],
    );
    on_call(None);
    assert_eq!(r, 2.0);
    assert_eq!(visited(), [first, second]);
}

/// Not a script (or no form): nothing called, the result 0, no lock taken.
#[test]
fn per_ref_needs_a_script() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let r = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let c = cell(&mut e, &[r]);
    script_ref(&mut e, 1, r);
    script_ref(&mut e, 2, c);
    let result = call_on(
        &mut e,
        CALL_PER_REF,
        0,
        &[form_arg(1), int(0), num(0.0), num(0.0), form_arg(2)],
    );
    assert_eq!(result, 0.0);
    assert!(calls().is_empty());
    assert!(locks.borrow().is_empty());
}

/// The process lists with `objects` (each level's begin and end offsets into them).
fn process_lists(e: &mut Engine, objects: &[u32], ranges: [(u32, u32); 4]) {
    let base = e.mem.alloc(4 * objects.len() as u32 + 4);
    for (i, &o) in objects.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, o);
    }
    e.mem.set_u32(PROCESS_LISTS + OBJECTS_BASE, base);
    for (level, (begin, end)) in ranges.iter().enumerate() {
        e.mem
            .set_u32(PROCESS_LISTS + BEGIN_OFFSETS + 4 * level as u32, *begin);
        e.mem
            .set_u32(PROCESS_LISTS + END_OFFSETS + 4 * level as u32, *end);
    }
}

/// The hook: the process lists' object buffer replaced by one whose second slot holds the old
/// buffer's third object, as a grown array does.
fn replace_buffer(e: &mut Engine, _: u32) {
    let old = e.mem.u32(PROCESS_LISTS + OBJECTS_BASE);
    let new = e.mem.alloc(8);
    let first = e.mem.u32(old);
    let moved = e.mem.u32(old + 8);
    e.mem.set_u32(new, first);
    e.mem.set_u32(new + 4, moved);
    e.mem.set_u32(PROCESS_LISTS + OBJECTS_BASE, new);
}

/// The walk reads the object buffer afresh for each object, so a call that replaces it has the
/// next object read from the new one.
#[test]
fn per_mobile_object_reads_the_buffer_afresh() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let caller = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let first = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let stale = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let moved = reference(&mut e, ACHR, NPC, [0.0; 3]);
    process_lists(
        &mut e,
        &[first, stale, moved],
        [(0, 2), (2, 2), (2, 2), (2, 2)],
    );
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);
    on_call(Some(replace_buffer));
    let r = call_on(
        &mut e,
        CALL_PER_MOBILE_OBJECT,
        caller,
        &[form_arg(1), int(0)],
    );
    on_call(None);
    assert_eq!(r, 2.0);
    assert_eq!(visited(), [first, moved]);
}

/// CallPerMobileObject: the objects of the level's range only, without the caller, the null and
/// the disallowed ones (no 3D needed), with the type filter; a level outside 0 to 3 calls
/// nothing.
#[test]
fn per_mobile_object_walks_the_level() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let caller = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let high = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let creature = reference(&mut e, 0x3c, 0x2b, [0.0; 3]);
    let no_3d = reference(&mut e, ACHR, NPC, [0.0; 3]);
    e.mem.set_u32(no_3d + REFR_RENDER_STATE, 0);
    let disabled = reference(&mut e, ACHR, NPC, [0.0; 3]);
    e.mem.set_u32(disabled + FORM_FLAGS, INITIALIZED | 1 << 11);
    let low = reference(&mut e, ACHR, NPC, [0.0; 3]);
    process_lists(
        &mut e,
        &[high, caller, 0, creature, no_3d, disabled, low],
        [(0, 6), (6, 6), (6, 6), (6, 7)],
    );
    let s = script(&mut e, 0x0100_0800);
    script_ref(&mut e, 1, s);

    let r = call_on(
        &mut e,
        CALL_PER_MOBILE_OBJECT,
        caller,
        &[form_arg(1), int(0)],
    );
    assert_eq!(r, 3.0);
    assert_eq!(
        calls(),
        [(s, caller, high), (s, caller, creature), (s, caller, no_3d)]
    );
    let r = call_on(
        &mut e,
        CALL_PER_MOBILE_OBJECT,
        caller,
        &[form_arg(1), int(0), int(0x2b)],
    );
    assert_eq!(r, 1.0);
    assert_eq!(visited(), [creature]);
    assert_eq!(
        call_on(
            &mut e,
            CALL_PER_MOBILE_OBJECT,
            caller,
            &[form_arg(1), int(3)]
        ),
        1.0
    );
    assert_eq!(visited(), [low]);
    for level in [4, -1] {
        let r = call_on(
            &mut e,
            CALL_PER_MOBILE_OBJECT,
            caller,
            &[form_arg(1), int(level)],
        );
        assert_eq!(r, 0.0, "level {level}");
        assert!(calls().is_empty(), "level {level}");
    }
}

// ---- the expression forms ----

/// An expression-format line on `this`: the count byte, then each argument's length and token.
fn run_expr(e: &mut Engine, opcode: u32, this: u32, tokens: &[Vec<u8>]) -> f64 {
    let mut bytes = vec![tokens.len() as u8];
    for t in tokens {
        bytes.extend_from_slice(&(t.len() as u16 + 2).to_le_bytes());
        bytes.extend_from_slice(t);
    }
    e.mem.set_u16(DATA, opcode as u16);
    e.mem.set_u16(DATA + 2, bytes.len() as u16);
    e.mem.write(DATA + 4, &bytes);
    e.mem.set_u32(OFFSET, 4);
    e.mem.set_f64(RESULT, 0.0);
    let record = nvse::table::record_of(e, opcode);
    let (params, execute) = (e.mem.u32(record + 0x14), e.mem.u32(record + 0x18));
    e.call(
        execute,
        &[params, DATA, this, 0, SCRIPT, LIST, RESULT, OFFSET],
    );
    e.mem.f64(RESULT)
}

/// A number token.
fn z(v: f64) -> Vec<u8> {
    let mut b = vec![b'Z'];
    b.extend_from_slice(&v.to_le_bytes());
    b
}

/// Script reference `index`'s form token.
fn rf(index: u16) -> Vec<u8> {
    let mut b = vec![b'R'];
    b.extend_from_slice(&index.to_le_bytes());
    b
}

/// The array local 1's token.
fn array_local() -> Vec<u8> {
    vec![b'V', 3, 0, 0, 1, 0]
}

/// Local 1 of the event list holding a packed array of `values` (numbers, or a form for `None`).
fn array_of(e: &mut Engine, values: &[Option<f64>]) -> u32 {
    let id = vars::create_array(e, vars::KEY_NUMBER, true, 0);
    for (i, v) in values.iter().enumerate() {
        let value = match v {
            Some(n) => Value::Number(*n),
            None => Value::Form(0x14),
        };
        assert!(vars::set_element(e, id, &Key::Number(i as f64), value));
    }
    let local = 0x0300_6000;
    e.mem.set_u32(local, 1);
    e.mem.set_f64(local + 8, f64::from(id));
    let node = 0x0300_4000;
    e.mem.set_u32(node, local);
    e.mem.set_u32(node + 4, 0);
    e.mem.set_u32(LIST + 0xc, node);
    id
}

/// `LookupFormByID` over the forms given (id at +0xC).
fn lookups(e: &mut Engine, forms: Vec<u32>) {
    e.register_double(0x0048_39c0, move |e, a| {
        forms
            .iter()
            .copied()
            .find(|&f| e.mem.u32(f + 0xc) == a[0])
            .unwrap_or(0)
            .into_ret()
    });
}

/// CallPerRefEx: the array's numbers as type filters (a non-number as type 0), with the cell and
/// the distance; an empty array calls nothing.
#[test]
fn per_ref_ex_takes_an_array_of_types() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let actor = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let weapon = reference(&mut e, REFR, WEAP, [0.0; 3]);
    let far = reference(&mut e, REFR, WEAP, [100.0, 0.0, 0.0]);
    let c = cell(&mut e, &[actor, weapon, far]);
    e.mem.set_u32(c + 0xc, 0x0000_1234);
    let s = script(&mut e, 0x0100_0800);
    lookups(&mut e, vec![s, c]);
    script_ref(&mut e, 1, s);
    script_ref(&mut e, 2, c);

    array_of(&mut e, &[Some(f64::from(WEAP)), None]);
    let r = run_expr(
        &mut e,
        CALL_PER_REF_EX,
        0,
        &[rf(1), array_local(), z(0.0), z(0.0), rf(2)],
    );
    assert_eq!(r, 2.0);
    assert_eq!(visited(), [weapon, far]);
    let r = run_expr(
        &mut e,
        CALL_PER_REF_EX,
        0,
        &[rf(1), array_local(), z(50.0), z(0.0), rf(2)],
    );
    assert_eq!(r, 1.0);
    assert_eq!(visited(), [weapon]);
    array_of(&mut e, &[Some(f64::from(NPC)), Some(f64::from(WEAP))]);
    let r = run_expr(
        &mut e,
        CALL_PER_REF_EX,
        0,
        &[rf(1), array_local(), z(0.0), z(0.0), rf(2)],
    );
    assert_eq!(r, 3.0);
    assert_eq!(visited(), [actor, weapon, far]);

    array_of(&mut e, &[]);
    let r = run_expr(
        &mut e,
        CALL_PER_REF_EX,
        0,
        &[rf(1), array_local(), z(0.0), z(0.0), rf(2)],
    );
    assert_eq!(r, 0.0);
    assert!(calls().is_empty());
    assert_eq!(locks.borrow().len(), 6, "no lock without types");
}

/// CallPerMobileObjectEx: the level (a number taken as an integer) and the array of types; an
/// empty array calls nothing.
#[test]
fn per_mobile_object_ex_takes_an_array_of_types() {
    let locks = Rc::new(RefCell::new(Vec::new()));
    let mut e = game(&locks);
    let actor = reference(&mut e, ACHR, NPC, [0.0; 3]);
    let weapon = reference(&mut e, REFR, WEAP, [0.0; 3]);
    process_lists(&mut e, &[actor, weapon], [(0, 0), (0, 2), (2, 2), (2, 2)]);
    let s = script(&mut e, 0x0100_0800);
    lookups(&mut e, vec![s]);
    script_ref(&mut e, 1, s);

    array_of(&mut e, &[Some(f64::from(NPC))]);
    assert_eq!(
        run_expr(
            &mut e,
            CALL_PER_MOBILE_OBJECT_EX,
            0,
            &[rf(1), z(1.9), array_local()]
        ),
        1.0
    );
    assert_eq!(visited(), [actor]);
    assert_eq!(
        run_expr(
            &mut e,
            CALL_PER_MOBILE_OBJECT_EX,
            0,
            &[rf(1), z(0.0), array_local()]
        ),
        0.0
    );
    assert!(calls().is_empty());
    array_of(&mut e, &[]);
    assert_eq!(
        run_expr(
            &mut e,
            CALL_PER_MOBILE_OBJECT_EX,
            0,
            &[rf(1), z(1.0), array_local()]
        ),
        0.0
    );
    assert!(calls().is_empty());
}
