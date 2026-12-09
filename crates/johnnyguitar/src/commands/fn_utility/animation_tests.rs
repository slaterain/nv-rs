//! Tests of `animation`'s commands, called through their records, with the game functions and
//! virtual functions they call stood in and the references, processes, animations, nodes, rigid
//! bodies and script variables built here.

use super::*;
use crate::commands::fn_gamebryo::scene::{ADD_STRING, STRING_COUNT};
use crate::commands::{
    LOCAL_DATA, SCRIPT_VAR_LIST, VAR_INFO_INDEX, VAR_INFO_NAME, VAR_INFO_NAME_LENGTH,
};
use crate::systems::test_forms::*;
use crate::test_support::{int, line, s as string_arg, LIST, RESULT, SCRIPT};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// The calls a stand-in saw: its address and words.
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

/// The stand-ins of the virtual functions: `GetAnimation`, `Get3D`, the process's
/// `GetIdleForm350`, `ResetQueuedIdleFlags` and `SetIdleForm350`, the root's `GetObjectByName`,
/// and a node's `IsNode` (the node itself).
const ANIMATION_FN: u32 = 0x0f50_0000;
const ROOT_FN: u32 = 0x0f50_0010;
const IDLE_FN: u32 = 0x0f50_0020;
const RESET_FN: u32 = 0x0f50_0030;
const SET_IDLE_FN: u32 = 0x0f50_0040;
const BY_NAME_FN: u32 = 0x0f50_0050;
const SELF_FN: u32 = 0x0f50_0060;

/// Calls `opcode` on `this` with `args`, the result 9 before: the handler's `al` and the result.
fn call_on(e: &mut Engine, opcode: u32, this: u32, args: &[Vec<u8>]) -> (u32, f64) {
    let mut words = line(e, opcode, args);
    words[2] = this;
    e.mem.set_f64(RESULT, 9.0);
    let execute = e.mem.u32(nvse::table::record_of(e, opcode) + 0x18);
    let ok = e.call(execute, &words).eax & 0xff;
    (ok, e.mem.f64(RESULT))
}

/// An argument the reader refuses: a global by script reference 0 (none), so the read fails.
fn unreadable() -> Vec<u8> {
    vec![b'G', 0, 0]
}

/// `addr` stood in: each call logged, `ret` answered.
fn stand_in(e: &mut Engine, log: &Log, addr: u32, ret: Ret) {
    let log = log.clone();
    e.register_double(addr, move |_, a| {
        log.borrow_mut().push((addr, a.to_vec()));
        ret
    });
}

/// The addresses of the calls made, in order.
fn order(log: &Log) -> Vec<u32> {
    log.borrow().iter().map(|(at, _)| *at).collect()
}

/// The words of the calls to `addr`.
fn calls(log: &Log, addr: u32) -> Vec<Vec<u32>> {
    log.borrow()
        .iter()
        .filter(|(at, _)| *at == addr)
        .map(|(_, words)| words.clone())
        .collect()
}

/// Each opcode is its slot's command.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (GET_LINEAR_VELOCITY, "GetLinearVelocity"),
        (GET_SEQUENCE_ANIM_GROUP, "GetSequenceAnimGroup"),
        (REFRESH_IDLE, "RefreshIdle"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

// ---- GetSequenceAnimGroup ----

/// A reference (not an actor) whose `GetAnimation` answers `animation`.
fn animated(e: &mut Engine, animation: u32) -> u32 {
    let vtable = class(e, true, false);
    e.mem.set_u32(vtable + GET_ANIMATION, ANIMATION_FN);
    e.register_double(ANIMATION_FN, move |_, _| animation.into_ret());
    form(e, vtable, 0x3b, 0x0100_0800)
}

/// An animation whose sequence 3 plays group 0x1234 (sequence 5 has a group and no sequence).
fn animation(e: &mut Engine) -> u32 {
    let animation = e.mem.alloc(0x140);
    let sequence = e.mem.alloc(0x10);
    e.mem.set_u32(animation + ANIM_SEQUENCES + 3 * 4, sequence);
    e.mem.set_u16(animation + ANIM_GROUP_IDS + 3 * 2, 0x1234);
    e.mem.set_u16(animation + ANIM_GROUP_IDS + 5 * 2, 0x0056);
    animation
}

/// GetSequenceAnimGroup: the low byte of the group of a playing sequence.
#[test]
fn a_playing_sequence_answers_its_group_low_byte() {
    let (mut e, _) = engine(true);
    let anim = animation(&mut e);
    let refr = animated(&mut e, anim);
    assert_eq!(
        call_on(&mut e, GET_SEQUENCE_ANIM_GROUP, refr, &[int(3)]),
        (1, 52.0)
    );
}

/// GetSequenceAnimGroup: -1 for an empty sequence place, an index of 8 or more (a negative one is
/// a large unsigned one), no animation, no calling reference, or a failed read.
#[test]
fn no_playing_sequence_answers_minus_one() {
    let (mut e, _) = engine(true);
    let anim = animation(&mut e);
    let refr = animated(&mut e, anim);
    for index in [5, 8, -1] {
        assert_eq!(
            call_on(&mut e, GET_SEQUENCE_ANIM_GROUP, refr, &[int(index)]),
            (1, -1.0),
            "index {index}"
        );
    }
    assert_eq!(
        call_on(&mut e, GET_SEQUENCE_ANIM_GROUP, 0, &[int(3)]),
        (1, -1.0)
    );
    assert_eq!(
        call_on(&mut e, GET_SEQUENCE_ANIM_GROUP, refr, &[unreadable()]),
        (1, -1.0)
    );
    let bare = animated(&mut e, 0);
    assert_eq!(
        call_on(&mut e, GET_SEQUENCE_ANIM_GROUP, bare, &[int(3)]),
        (1, -1.0)
    );
}

// ---- RefreshIdle ----

/// A reference whose process holds an idle (or none) and whose animation is `animation` (or none);
/// every call logged.
struct Idler {
    refr: u32,
    process: u32,
    animation: u32,
    log: Log,
}

/// An [`Idler`]: an actor when `actor` (its class answers `IsActor`), its process holding `idle`,
/// no process when `with_process` is false.
fn idler(e: &mut Engine, actor: bool, idle: u32, animation: u32, with_process: bool) -> Idler {
    let log: Log = Rc::default();
    let vtable = class(e, true, actor);
    e.mem.set_u32(vtable + GET_ANIMATION, ANIMATION_FN);
    stand_in(e, &log, ANIMATION_FN, animation.into_ret());
    let refr = form(e, vtable, 0x2b, 0x0100_0900);
    let process_class = e.mem.alloc(0x800);
    e.mem.set_u32(process_class + GET_IDLE_FORM_350, IDLE_FN);
    e.mem
        .set_u32(process_class + RESET_QUEUED_IDLE_FLAGS, RESET_FN);
    e.mem
        .set_u32(process_class + SET_IDLE_FORM_350, SET_IDLE_FN);
    stand_in(e, &log, IDLE_FN, idle.into_ret());
    stand_in(e, &log, RESET_FN, Ret::default());
    stand_in(e, &log, SET_IDLE_FN, Ret::default());
    stand_in(e, &log, SPECIAL_IDLE_FREE, Ret::default());
    let process = e.mem.alloc(0x10);
    e.mem.set_u32(process, process_class);
    if with_process {
        e.mem.set_u32(refr + BASE_PROCESS, process);
    }
    Idler {
        refr,
        process,
        animation,
        log,
    }
}

/// RefreshIdle with a nonzero argument on an actor with an idle: the idle read, the queued flags
/// reset and the idle set to none on the process, then the animation's special idles freed
/// (`SpecialIdleFree(1, 1)`); the result 1.
#[test]
fn an_idle_is_cleared_and_freed_on_request() {
    let (mut e, _) = engine(true);
    let anim = e.mem.alloc(0x140);
    let s = idler(&mut e, true, 0x4400, anim, true);
    assert_eq!(call_on(&mut e, REFRESH_IDLE, s.refr, &[int(1)]), (1, 1.0));
    assert_eq!(
        order(&s.log),
        [
            IDLE_FN,
            RESET_FN,
            SET_IDLE_FN,
            ANIMATION_FN,
            SPECIAL_IDLE_FREE
        ]
    );
    assert_eq!(calls(&s.log, RESET_FN), [vec![s.process]]);
    assert_eq!(calls(&s.log, SET_IDLE_FN), [vec![s.process, 0]]);
    assert_eq!(calls(&s.log, ANIMATION_FN)[0][0], s.refr);
    assert_eq!(calls(&s.log, SPECIAL_IDLE_FREE), [vec![s.animation, 1, 1]]);
}

/// RefreshIdle with no argument, 0, or an argument it fails to read (the read not checked, the
/// flag left 0): the idle cleared and nothing freed; with an argument and no animation, nothing
/// freed either; the result 1.
#[test]
fn an_idle_is_cleared_without_freeing() {
    for args in [vec![], vec![int(0)], vec![unreadable()]] {
        let (mut e, _) = engine(true);
        let s = idler(&mut e, true, 0x4400, 0x5500, true);
        assert_eq!(call_on(&mut e, REFRESH_IDLE, s.refr, &args), (1, 1.0));
        assert_eq!(order(&s.log), [IDLE_FN, RESET_FN, SET_IDLE_FN]);
    }
    let (mut e, _) = engine(true);
    let s = idler(&mut e, true, 0x4400, 0, true);
    assert_eq!(call_on(&mut e, REFRESH_IDLE, s.refr, &[int(2)]), (1, 1.0));
    assert_eq!(
        order(&s.log),
        [IDLE_FN, RESET_FN, SET_IDLE_FN, ANIMATION_FN]
    );
}

/// RefreshIdle: the result 0 and the process left alone for an actor without an idle, one
/// without a process, a reference that is not an actor, and no calling reference.
#[test]
fn no_idle_leaves_the_actor_alone() {
    let (mut e, _) = engine(true);
    let s = idler(&mut e, true, 0, 0x5500, true);
    assert_eq!(call_on(&mut e, REFRESH_IDLE, s.refr, &[int(1)]), (1, 0.0));
    assert_eq!(order(&s.log), [IDLE_FN]);
    for (actor, with_process) in [(true, false), (false, true)] {
        let (mut e, _) = engine(true);
        let s = idler(&mut e, actor, 0x4400, 0x5500, with_process);
        assert_eq!(call_on(&mut e, REFRESH_IDLE, s.refr, &[int(1)]), (1, 0.0));
        assert!(order(&s.log).is_empty());
    }
    let (mut e, _) = engine(true);
    let s = idler(&mut e, true, 0x4400, 0x5500, true);
    assert_eq!(call_on(&mut e, REFRESH_IDLE, 0, &[int(1)]), (1, 0.0));
    assert!(order(&s.log).is_empty());
}

// ---- GetLinearVelocity ----

/// A reference whose 3D holds the node `Bip01 Head` (a node, with a rigid body of motion type
/// `motion` moving at (1.5, -2.25, 3)) and the block `Leaf` (not a node, with a body too); the
/// names' handles and their texts.
struct Physics {
    refr: u32,
    root: u32,
    names: Names,
    asked: Asked,
}

/// The names' handles and their texts.
type Names = Rc<RefCell<HashMap<u32, Vec<u8>>>>;
/// Each `GetObjectByName` call: the object asked and the name.
type Asked = Rc<RefCell<Vec<(u32, Vec<u8>)>>>;

/// A block of the vtable `vtable` with a rigid body of motion type `motion`; with `collision`
/// false, no collision object.
fn block(e: &mut Engine, vtable: u32, motion: u8, collision: bool) -> u32 {
    let body = e.mem.alloc(0x200);
    e.mem.set_u8(body + MOTION_TYPE, motion);
    for (i, v) in [1.5f32, -2.25, 3.0].into_iter().enumerate() {
        e.mem.set_f32(body + LIN_VELOCITY + 4 * i as u32, v);
    }
    let world = e.mem.alloc(0x20);
    e.mem.set_u32(world + REF_OBJECT, body);
    let object = e.mem.alloc(0x20);
    e.mem.set_u32(object + WORLD_OBJECT, world);
    let block = e.mem.alloc(0x40);
    e.mem.set_u32(block, vtable);
    if collision {
        e.mem.set_u32(block + COLLISION_OBJECT, object);
    }
    block
}

/// A [`Physics`] scene; no 3D when `with_3d` is false.
fn physics(e: &mut Engine, motion: u8, collision: bool, with_3d: bool) -> Physics {
    let node_class = e.mem.alloc(0x10);
    e.mem.set_u32(node_class + IS_NODE, SELF_FN);
    e.register(SELF_FN, |_, a| a[0].into_ret());
    let leaf_class = e.mem.alloc(0x10);
    e.mem.set_u32(leaf_class + IS_NODE, FALSE_FN);
    let mut blocks: HashMap<Vec<u8>, u32> = HashMap::new();
    blocks.insert(
        b"Bip01 Head".to_vec(),
        block(e, node_class, motion, collision),
    );
    blocks.insert(b"Leaf".to_vec(), block(e, leaf_class, motion, collision));
    let root_class = e.mem.alloc(0x100);
    e.mem.set_u32(root_class + GET_OBJECT_BY_NAME, BY_NAME_FN);
    let root = e.mem.alloc(0x40);
    e.mem.set_u32(root, root_class);
    let names: Names = Rc::default();
    let table = names.clone();
    e.register_double(ADD_STRING, move |e, a| {
        let handle = e.mem.alloc(0x40) + STRING_COUNT;
        e.mem.set_u32(handle - STRING_COUNT, 2);
        table.borrow_mut().insert(handle, e.mem.cstr(a[0]));
        handle.into_ret()
    });
    let asked: Asked = Rc::default();
    let (table, seen) = (names.clone(), asked.clone());
    e.register_double(BY_NAME_FN, move |e, a| {
        let name = table.borrow()[&e.mem.u32(a[1])].clone();
        seen.borrow_mut().push((a[0], name.clone()));
        blocks.get(&name).copied().unwrap_or(0).into_ret()
    });
    let vtable = class(e, true, false);
    e.mem.set_u32(vtable + GET_3D, ROOT_FN);
    let answer = if with_3d { root } else { 0 };
    e.register_double(ROOT_FN, move |_, _| answer.into_ret());
    let refr = form(e, vtable, 0x3b, 0x0100_0a00);
    Physics {
        refr,
        root,
        names,
        asked,
    }
}

/// The script's variables (`VariableInfo`: index, name text and `usLength`) in its list, and the
/// event list's locals for `locals` (ids), each 0; the locals' addresses by id.
fn variables(e: &mut Engine, vars: &[(u32, &str, u16)], locals: &[u32]) -> HashMap<u32, u32> {
    let mut node = SCRIPT + SCRIPT_VAR_LIST;
    for (i, &(index, name, length)) in vars.iter().enumerate() {
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.write(text, name.as_bytes());
        e.mem.set_u8(text + name.len() as u32, 0);
        let info = e.mem.alloc(0x20);
        e.mem.set_u32(info + VAR_INFO_INDEX, index);
        e.mem.set_u32(info + VAR_INFO_NAME, text);
        e.mem.set_u16(info + VAR_INFO_NAME_LENGTH, length);
        e.mem.set_u32(node, info);
        let next = if i + 1 < vars.len() {
            e.mem.alloc(8)
        } else {
            0
        };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
    let mut out = HashMap::new();
    let mut link = LIST + 0xc;
    for &id in locals {
        let local = e.mem.alloc(0x10);
        e.mem.set_u32(local, id);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, local);
        e.mem.set_u32(link, node);
        link = node + 4;
        out.insert(id, local);
    }
    out
}

/// The arguments: the node name and the three variable names.
fn velocity_args(node: &[u8]) -> Vec<Vec<u8>> {
    vec![
        string_arg(node),
        string_arg(b"vx"),
        string_arg(b"vy"),
        string_arg(b"vz"),
    ]
}

/// The value of each local by id, in `ids`' order.
fn values(e: &Engine, locals: &HashMap<u32, u32>, ids: &[u32]) -> Vec<f64> {
    ids.iter()
        .map(|id| e.mem.f64(locals[id] + LOCAL_DATA))
        .collect()
}

/// The script's `vx`, `vy` and `vz` (ids 1, 2, 3), each with a local.
fn velocity_variables(e: &mut Engine) -> HashMap<u32, u32> {
    variables(e, &[(1, "vx", 2), (2, "vy", 2), (3, "vz", 2)], &[1, 2, 3])
}

/// GetLinearVelocity: the named node's rigid body (motion types 2, 3 and 6) gives its linear
/// velocity to the three variables; the node looked up on the reference's 3D with a temporary
/// name whose count is taken down after; the result untouched.
#[test]
fn the_velocity_goes_into_the_named_variables() {
    for motion in [2, 3, 6] {
        let (mut e, _) = engine(true);
        let p = physics(&mut e, motion, true, true);
        let locals = velocity_variables(&mut e);
        let (ok, result) = call_on(
            &mut e,
            GET_LINEAR_VELOCITY,
            p.refr,
            &velocity_args(b"Bip01 Head"),
        );
        assert_eq!((ok, result), (1, 9.0));
        assert_eq!(values(&e, &locals, &[1, 2, 3]), [1.5, -2.25, 3.0]);
        assert_eq!(
            p.asked.borrow().as_slice(),
            &[(p.root, b"Bip01 Head".to_vec())]
        );
        for handle in p.names.borrow().keys() {
            assert_eq!(e.mem.u32(handle - STRING_COUNT), 1);
        }
    }
}

/// GetLinearVelocity writes nothing for a body of another motion type, a block that is not a
/// node, no such block, no collision object, no 3D, or no calling reference.
#[test]
fn no_mobile_body_writes_nothing() {
    let cases: [(u8, bool, bool, &str, bool); 7] = [
        (1, true, true, "Bip01 Head", true),
        (7, true, true, "Bip01 Head", true),
        (2, true, true, "Leaf", true),
        (2, true, true, "Nowhere", true),
        (2, false, true, "Bip01 Head", true),
        (2, true, false, "Bip01 Head", true),
        (2, true, true, "Bip01 Head", false),
    ];
    for (motion, collision, with_3d, node, with_ref) in cases {
        let (mut e, _) = engine(true);
        let p = physics(&mut e, motion, collision, with_3d);
        let locals = velocity_variables(&mut e);
        let this = if with_ref { p.refr } else { 0 };
        let (ok, result) = call_on(
            &mut e,
            GET_LINEAR_VELOCITY,
            this,
            &velocity_args(node.as_bytes()),
        );
        assert_eq!((ok, result), (1, 9.0));
        assert_eq!(values(&e, &locals, &[1, 2, 3]), [0.0; 3]);
    }
}

/// setVarByName: a name is its `usLength` bytes (a longer text or name does not match; 0xFFFF
/// reads the text to its 0); the first variable of the name with a local takes the value, one
/// without a local passed over, the later ones left alone.
#[test]
fn variables_are_found_by_their_whole_name() {
    let (mut e, _) = engine(true);
    let p = physics(&mut e, 2, true, true);
    let locals = variables(
        &mut e,
        &[
            (1, "vxx", 3),
            (2, "vx", 2),
            (3, "vyyy", 2),
            (4, "vz", 2),
            (5, "vz", u16::MAX),
            (6, "vz", 2),
        ],
        &[1, 2, 3, 5, 6],
    );
    call_on(
        &mut e,
        GET_LINEAR_VELOCITY,
        p.refr,
        &velocity_args(b"Bip01 Head"),
    );
    assert_eq!(
        values(&e, &locals, &[1, 2, 3, 5, 6]),
        [0.0, 1.5, -2.25, 3.0, 0.0]
    );
}
