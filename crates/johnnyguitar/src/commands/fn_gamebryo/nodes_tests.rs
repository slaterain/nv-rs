//! Tests of `nodes`'s commands, called through their records, with the scene, its objects, their
//! classes, bounds and controllers built here ([`super::super::test_scene`]).

use super::*;
use crate::commands::fn_gamebryo::test_scene::*;
use crate::test_support::{int, num, s};

/// `NiLODNode::ms_RTTI` (`011F5F1C`, derived from `NiSwitchNode`).
const NI_LOD_NODE_RTTI: u32 = 0x011f_5f1c;
/// `bhkNiCollisionObject::Synchronize`.
const SYNCHRONIZE: u32 = 0x00c6_c3d0;

/// The opcodes are their 5.28 slots'.
#[test]
fn the_opcodes_are_their_slots() {
    for (opcode, name) in [
        (IS_NI_SEQUENCE_ACTIVE, "IsNiSequenceActive"),
        (SET_SWITCH_NODE_INDEX, "SetSwitchNodeIndex"),
        (GET_SWITCH_NODE_INDEX, "GetSwitchNodeIndex"),
        (SET_NI_LOD_LEVEL, "SetNiLODLevel"),
        (GET_NI_LOD_LEVEL, "GetNiLODLevel"),
        (UPDATE_SCENEGRAPH, "UpdateScenegraph"),
        (GET_NI_BOUND, "GetNiBound"),
    ] {
        assert_eq!(crate::table::slot(opcode).unwrap().name, name);
    }
}

/// A caller whose root (a node) holds `Switch` (an `NiSwitchNode` of three children showing
/// child 0) and `Lod` (an `NiLODNode`, derived from it, showing child 1).
struct Switches {
    w: World,
    caller: u32,
    root: u32,
    switch: u32,
    lod: u32,
}

fn switches() -> Switches {
    let mut w = World::new();
    w.rtti(NI_SWITCH_NODE_RTTI, 0);
    w.rtti(NI_LOD_NODE_RTTI, NI_SWITCH_NODE_RTTI);
    let node_class = w.class(0x0f00_0100, true);
    let switch_class = w.class(NI_SWITCH_NODE_RTTI, true);
    let lod_class = w.class(NI_LOD_NODE_RTTI, true);
    let root = w.object(node_class);
    let caller = w.reference(root);
    let switch = w.object(switch_class);
    w.e.mem.set_u16(switch + CHILDREN_SIZE, 3);
    let lod = w.object(lod_class);
    w.e.mem.set_u16(lod + CHILDREN_SIZE, 3);
    w.e.mem.set_i32(lod + SWITCH_INDEX, 1);
    w.named(root, b"Switch", switch);
    w.named(root, b"Lod", lod);
    Switches {
        w,
        caller,
        root,
        switch,
        lod,
    }
}

fn set_index(t: &mut Switches, name: &[u8], index: i32) -> f64 {
    let (ok, r) =
        t.w.call_on(SET_SWITCH_NODE_INDEX, t.caller, &[s(name), int(index)]);
    assert_eq!(ok, 1);
    r
}

fn get_index(t: &mut Switches, name: &[u8]) -> f64 {
    let (ok, r) = t.w.call_on(GET_SWITCH_NODE_INDEX, t.caller, &[s(name)]);
    assert_eq!(ok, 1);
    r
}

/// A switch node's index is kept from -1 to below its child count, the result 1 either way; the
/// getter answers it.
#[test]
fn a_switch_node_shows_a_child_in_range() {
    let mut t = switches();
    assert_eq!(set_index(&mut t, b"Switch", 2), 1.0);
    assert_eq!(get_index(&mut t, b"Switch"), 2.0);
    assert_eq!(set_index(&mut t, b"Switch", 3), 1.0);
    assert_eq!(get_index(&mut t, b"Switch"), 2.0);
    assert_eq!(set_index(&mut t, b"Switch", -1), 1.0);
    assert_eq!(get_index(&mut t, b"Switch"), -1.0);
    assert_eq!(set_index(&mut t, b"Switch", -2), 1.0);
    assert_eq!(t.w.e.mem.i32(t.switch + SWITCH_INDEX), -1);
    assert!(t.w.names_released());
}

/// Only an object whose class is `NiSwitchNode` itself counts (5.28's `IsExactKindOf`): an
/// `NiLODNode`, derived from it, the root (another class), an empty name or a name not found
/// answer 0 and are left alone; an empty name is not looked up.
#[test]
fn only_a_switch_node_itself_is_switched() {
    let mut t = switches();
    assert_eq!(set_index(&mut t, b"Lod", 0), 0.0);
    assert_eq!(get_index(&mut t, b"Lod"), 0.0);
    assert_eq!(t.w.e.mem.i32(t.lod + SWITCH_INDEX), 1);
    t.w.named(t.root, b"Root", t.root);
    assert_eq!(set_index(&mut t, b"Root", 0), 0.0);
    assert_eq!(set_index(&mut t, b"Nothing", 0), 0.0);
    assert_eq!(get_index(&mut t, b"Nothing"), 0.0);
    assert_eq!(set_index(&mut t, b"", 0), 0.0);
    assert_eq!(get_index(&mut t, b""), 0.0);
    assert_eq!(t.w.searched().len(), 5);
}

/// The player's root is its first-person node when asked, else its render state's root; any other
/// reference's is its `Get3D`, the flag aside.
#[test]
fn the_player_is_searched_in_the_view_asked_for() {
    let mut t = switches();
    let node_class = t.w.class(0x0f00_0100, true);
    let first = t.w.object(node_class);
    let third = t.w.object(node_class);
    let player = t.w.e.mem.alloc(0x700);
    let state = t.w.e.mem.alloc(0x20);
    t.w.e.mem.set_u32(player + 0x694, first);
    t.w.e.mem.set_u32(player + 0x64, state);
    t.w.e.mem.set_u32(state + 0x14, third);
    t.w.e.mem.set_u32(PLAYER, player);
    t.w.named(first, b"Switch", t.switch);
    t.w.e.mem.set_i32(t.switch + SWITCH_INDEX, 2);
    let (_, r) =
        t.w.call_on(GET_SWITCH_NODE_INDEX, player, &[s(b"Switch"), int(1)]);
    assert_eq!(r, 2.0);
    let (_, r) =
        t.w.call_on(GET_SWITCH_NODE_INDEX, player, &[s(b"Switch"), int(0)]);
    assert_eq!(r, 0.0);
    let (_, r) =
        t.w.call_on(GET_SWITCH_NODE_INDEX, t.caller, &[s(b"Switch"), int(1)]);
    assert_eq!(r, 2.0);
    let scenes: Vec<u32> = t.w.calls(super::scene::GET_OBJECT_BY_NAME)[..3]
        .iter()
        .map(|a| a[0])
        .collect();
    assert_eq!(scenes, [first, third, t.root]);
}

/// SetNiLODLevel sets the forced level and answers 1; GetNiLODLevel answers it; a failed read
/// leaves it and answers 0.
#[test]
fn the_forced_level_of_detail_is_set_and_read() {
    let mut w = World::new();
    w.e.mem.set_i32(GLOBAL_LOD, -1);
    assert_eq!(w.call_on(GET_NI_LOD_LEVEL, 0, &[]), (1, -1.0));
    assert_eq!(w.call_on(SET_NI_LOD_LEVEL, 0, &[int(3)]), (1, 1.0));
    assert_eq!(w.e.mem.i32(GLOBAL_LOD), 3);
    assert_eq!(w.call_on(GET_NI_LOD_LEVEL, 0, &[]), (1, 3.0));
    assert_eq!(w.call_on(SET_NI_LOD_LEVEL, 0, &[unreadable()]), (1, 0.0));
    assert_eq!(w.e.mem.i32(GLOBAL_LOD), 3);
    assert_eq!(w.call_on(SET_NI_LOD_LEVEL, 0, &[int(-1)]), (1, 1.0));
    assert_eq!(w.call_on(GET_NI_LOD_LEVEL, 0, &[]), (1, -1.0));
}

/// A caller whose root holds `Gun`, with the updates stood in (each logging its words and the
/// update data it was handed) on the root's and the gun's class.
struct Updates {
    w: World,
    caller: u32,
    root: u32,
    gun: u32,
    slots: [u32; 3],
}

fn updates() -> Updates {
    let mut w = World::new();
    let class = w.class(0x0f00_0100, true);
    for addr in [UPDATE, UPDATE_SELECTED] {
        w.update_function(Some(addr), Some(1));
    }
    w.update_function(Some(UPDATE_PROPERTIES), None);
    w.update_function(Some(SYNCHRONIZE), None);
    let slots = [
        w.update_function(None, Some(1)),
        w.update_function(None, None),
        w.update_function(None, Some(1)),
    ];
    for (slot, at) in [
        UPDATE_CONTROLLERS,
        UPDATE_WORLD_BOUND,
        UPDATE_TRANSFORM_AND_BOUNDS,
    ]
    .into_iter()
    .zip(slots)
    {
        w.e.mem.set_u32(class + slot, at);
    }
    let root = w.object(class);
    let gun = w.object(class);
    let caller = w.reference(root);
    w.named(root, b"Gun", gun);
    Updates {
        w,
        caller,
        root,
        gun,
        slots,
    }
}

fn update(u: &mut Updates, args: &[Vec<u8>]) -> f64 {
    let (ok, r) = u.w.call_on(UPDATE_SCENEGRAPH, u.caller, args);
    assert_eq!(ok, 1);
    r
}

/// The update data's three words: the time's bits, then whether to update controllers and
/// whether in parallel (bytes 4 and 5) with the three flags after them 0.
fn data(time: f32, controllers: bool, parallel: bool) -> [u32; 3] {
    [
        time.to_bits(),
        u32::from(controllers) | u32::from(parallel) << 8,
        0,
    ]
}

/// Each type reaches its update on the named object (the root for no name): `Update`,
/// `UpdateSelected`, `UpdateTransformAndBounds` and `UpdateControllers` with the update data
/// (the time, 0 when not given; the controllers flag; whether the game queues 3D work),
/// `UpdateWorldBound` and `UpdateProperties` with none, the render passes, and the collision
/// synchronised both ways, to Havok and from it; the result 1.
#[test]
fn each_update_type_reaches_its_update() {
    let mut u = updates();
    let (gun, root) = (u.gun, u.root);
    assert_eq!(update(&mut u, &[int(0), num(2.5), int(1), s(b"Gun")]), 1.0);
    assert_eq!(u.w.calls(UPDATE)[0][0], gun);
    assert_eq!(u.w.calls(UPDATE)[0][2..], data(2.5, true, false));
    assert_eq!(update(&mut u, &[int(1)]), 1.0);
    assert_eq!(u.w.calls(UPDATE_SELECTED)[0][0], root);
    assert_eq!(u.w.calls(UPDATE_SELECTED)[0][2..], data(0.0, false, false));
    assert_eq!(update(&mut u, &[int(2), num(1.0), int(0), s(b"Gun")]), 1.0);
    assert_eq!(u.w.calls(u.slots[1]), [vec![gun]]);
    u.w.queue.set(true);
    assert_eq!(update(&mut u, &[int(3), num(1.0), int(0), s(b"Gun")]), 1.0);
    assert_eq!(u.w.calls(u.slots[2])[0][2..], data(1.0, false, true));
    u.w.queue.set(false);
    assert_eq!(update(&mut u, &[int(4), num(1.0), int(0), s(b"Gun")]), 1.0);
    assert_eq!(u.w.calls(UPDATE_PROPERTIES), [vec![gun]]);
    assert_eq!(update(&mut u, &[int(5), num(1.0), int(1)]), 1.0);
    assert_eq!(u.w.calls(u.slots[0])[0][0], root);
    assert_eq!(u.w.calls(u.slots[0])[0][2..], data(1.0, true, false));
    let shade = u.w.e.mem.alloc(0x60);
    u.w.properties.borrow_mut().insert((gun, 3), shade);
    assert_eq!(update(&mut u, &[int(6), num(0.0), int(0), s(b"Gun")]), 1.0);
    assert_eq!(u.w.e.mem.i32(shade + 0x38), -1);
    for (kind, mode) in [(7, 0), (8, 1), (9, 2)] {
        assert_eq!(
            update(&mut u, &[int(kind), num(0.0), int(0), s(b"Gun")]),
            1.0
        );
        assert_eq!(u.w.calls(SYNCHRONIZE).last().unwrap(), &vec![gun, mode]);
    }
}

/// With 3D work queued, the collision is synchronised at the main loop, the object held until
/// then.
#[test]
fn a_queued_synchronisation_waits_for_the_main_loop() {
    let mut u = updates();
    u.w.queue.set(true);
    assert_eq!(update(&mut u, &[int(8), num(0.0), int(0), s(b"Gun")]), 1.0);
    assert!(u.w.calls(SYNCHRONIZE).is_empty());
    assert_eq!(u.w.e.mem.u32(u.gun + 4), 2);
    crate::systems::task_queue::execute_tasks(&mut u.w.e);
    assert_eq!(u.w.calls(SYNCHRONIZE), [vec![u.gun, 1]]);
    assert_eq!(u.w.e.mem.u32(u.gun + 4), 1);
}

/// A type out of range, a failed read, a name not found or no root answers 0 with no update.
#[test]
fn no_update_without_a_target() {
    let mut u = updates();
    assert_eq!(update(&mut u, &[int(10)]), 0.0);
    assert_eq!(update(&mut u, &[int(-1)]), 0.0);
    assert_eq!(update(&mut u, &[int(0), unreadable()]), 0.0);
    assert_eq!(update(&mut u, &[int(0), num(0.0), int(0), s(b"Nope")]), 0.0);
    let rootless = u.w.reference(0);
    let (ok, r) = u.w.call_on(UPDATE_SCENEGRAPH, rootless, &[int(0)]);
    assert_eq!((ok, r), (1, 0.0));
    assert!(u.w.calls(UPDATE).is_empty());
}

/// GetNiBound: a new array of the named object's (the root's for no name) world bound, centre and
/// radius; four zeros for an object without a bound, a name not found or a failed read.
#[test]
fn the_world_bound_comes_as_an_array() {
    let mut u = updates();
    let bound = u.w.e.mem.alloc(0x10);
    for (i, v) in [1.5f32, -2.0, 3.25, 40.0].into_iter().enumerate() {
        u.w.e.mem.set_f32(bound + 4 * i as u32, v);
    }
    u.w.e.mem.set_u32(u.gun + WORLD_BOUND, bound);
    let bound_of = |u: &mut Updates, args: &[Vec<u8>]| {
        let (ok, r) = u.w.call_on(GET_NI_BOUND, u.caller, args);
        assert_eq!(ok, 1);
        numbers(&u.w.e, r)
    };
    assert_eq!(bound_of(&mut u, &[s(b"Gun")]), [1.5, -2.0, 3.25, 40.0]);
    assert_eq!(bound_of(&mut u, &[]), [0.0; 4]);
    u.w.e.mem.set_u32(u.root + WORLD_BOUND, bound);
    assert_eq!(bound_of(&mut u, &[]), [1.5, -2.0, 3.25, 40.0]);
    assert_eq!(bound_of(&mut u, &[s(b"Nope")]), [0.0; 4]);
    assert_eq!(bound_of(&mut u, &[s(b"Gun"), unreadable()]), [0.0; 4]);
}

/// A caller whose root holds `Gun`; the root's controller manager has the active sequences
/// `Idle` (inactive), `Walk` (playing) and `Idle` again (playing).
struct Sequences {
    w: World,
    caller: u32,
    printed: Printed,
}

fn sequences() -> Sequences {
    let mut w = World::new();
    let printed = console(&mut w.e);
    let class = w.class(0x0f00_0100, true);
    let root = w.object(class);
    let gun = w.object(class);
    let caller = w.reference(root);
    w.named(root, b"Gun", gun);
    let manager = w.e.mem.alloc(0x80);
    let list = w.e.mem.alloc(0x10);
    for (i, (name, state)) in [(b"Idle".as_slice(), 0), (b"Walk", 2), (b"Idle", 1)]
        .into_iter()
        .enumerate()
    {
        let sequence = w.e.mem.alloc(0x80);
        let handle = w.handle(name);
        w.e.mem.set_u32(sequence + SEQUENCE_NAME, handle);
        w.e.mem.set_u32(sequence + SEQUENCE_STATE, state);
        w.e.mem.set_u32(list + 4 * i as u32, sequence);
    }
    w.e.mem.set_u32(manager + ACTIVE_SEQUENCES, list);
    w.e.mem.set_u32(manager + ACTIVE_SEQUENCE_COUNT, 3);
    w.controllers
        .borrow_mut()
        .insert((root, NI_CONTROLLER_MANAGER_RTTI), manager);
    Sequences { w, caller, printed }
}

fn is_active(t: &mut Sequences, args: &[Vec<u8>]) -> f64 {
    let (ok, r) = t.w.call_on(IS_NI_SEQUENCE_ACTIVE, t.caller, args);
    assert_eq!(ok, 1);
    r
}

/// The first active sequence of the name answers whether it is playing, echoed with `true` or
/// `false`; a name no active sequence has answers 0.
#[test]
fn a_sequence_is_active_when_its_first_entry_plays() {
    let mut t = sequences();
    assert_eq!(is_active(&mut t, &[s(b"Walk")]), 1.0);
    assert_eq!(is_active(&mut t, &[s(b"Idle")]), 0.0);
    assert_eq!(is_active(&mut t, &[s(b"Run")]), 0.0);
    assert_eq!(
        *t.printed.borrow(),
        [
            "IsNiSequenceActive >> Walk: true",
            "IsNiSequenceActive >> Idle: false",
            "IsNiSequenceActive >> Run: false",
        ]
    );
    assert!(t.w.names_released());
}

/// What is missing is said in the console: no controller manager on the named block, no such
/// block, no root; an empty sequence name answers 0 with nothing said.
#[test]
fn what_is_missing_is_said() {
    let mut t = sequences();
    assert_eq!(is_active(&mut t, &[s(b"Walk"), s(b"Gun")]), 0.0);
    assert_eq!(is_active(&mut t, &[s(b"Walk"), s(b"Nope")]), 0.0);
    t.caller = t.w.reference(0);
    assert_eq!(is_active(&mut t, &[s(b"Walk")]), 0.0);
    assert_eq!(is_active(&mut t, &[s(b"")]), 0.0);
    assert_eq!(
        *t.printed.borrow(),
        [
            "Controller not found",
            "Block not found: Nope",
            "Root node not found",
        ]
    );
}
