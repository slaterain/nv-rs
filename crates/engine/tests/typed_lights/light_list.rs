//! Batch 5 of the scene node family: the lighting property's light list, the pointer list helpers
//! the light passes use and the portal graph's switch, each against its translation. A light list
//! world of its own: the walk tests' data and slots, the imports' counts, the item pool (its lock
//! standing in), its allocation (items cleared, as the exe's leaves them), the light list's
//! `RemoveAll` (the draw family's, emptying the list), the shader property's constructor,
//! destructor and copy, the allocation, the sized free, `DebugBreak` and the copy slot.

use super::*;
use engine_typed::scene_node::{lists, pointer_list, property};

/// The list item pool's allocation as the exe's leaves an item: its three words cleared.
fn zero_item(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xa011, a[0]);
    ret(block(e, 0xc, &[]))
}

fn light_list_world(e: &mut Engine) {
    data_and_slots(e);
    e.register(0x00fd_f1c0, count_up);
    e.register(0x00fd_f1c4, count_down);
    e.register(VT_FN + 4, logged::<0x3b>);
    e.register(VT_FN + 0xc8, logged::<0x3a>);
    e.register(0x0040_fbf0, logged::<0x28>);
    e.map(0x011c_5000, 0x1000);
    words(e, 0x011c_5f80, &[0x0077_0000, 2]);
    e.mem.set_u32(0x011c_5f58, 0x0bad_0000);
    e.register(0x0043_a010, zero_item);
    e.register(0x00b7_1300, |e, a| {
        log(e, 0x71, a[0]);
        words(e, a[0], &[0, 0, 0]);
        ret(0)
    });
    for (address, f) in [
        (0x00ba_8e50u32, this_logged::<0x72> as AbiFn),
        (0x00ba_a0e0, logged::<0x73>),
        (0x00ba_8b10, logged::<0x74>),
        (0x00aa_13e0, logged::<0x75>),
        (0x00aa_1460, logged::<0x76>),
        (0x00fd_f0c8, logged::<0x77>),
    ] {
        e.register(address, f);
    }
}

trait LightList {
    fn light_list(self) -> Diff;
}

impl LightList for Diff {
    fn light_list(self) -> Diff {
        // The item pool's allocation (`draw_f`) and the light list's `RemoveAll` (draw) by address.
        self.node().goes_by_address(&[0x0043_a010, 0x00b7_1300])
    }
}

/// A light (0x100 bytes) casting shadows when `shadow`.
fn plain_light(e: &mut Engine, shadow: bool) -> u32 {
    let l = block(e, 0x100, &[]);
    e.mem.set_u8(l + 0xec, u8::from(shadow));
    l
}

/// A lighting property (0x80 bytes, its passes' key set) whose light list holds `lights`.
fn lit_property(e: &mut Engine, lights: &[u32]) -> (u32, Vec<u32>) {
    let p = block(e, 0x80, &[]);
    e.mem.set_u32(p + 0x38, 0x0505_0505);
    let items = list(e, p + 0x60, lights);
    (p, items)
}

#[test]
fn property_find_light() {
    // The list's length (1 to 3); the light wanted (each place, one not listed); a null element
    // at the second place; the count word cleared while the list holds items.
    Diff::new(entry!(
        0x00b7_0340,
        property::find_light(Ptr<_>, u32, u32, Ptr<_>) -> bool
    ))
    .light_list()
    .inputs(&[
        Input::Of(&[1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        light_list_world(e);
        let n = case.word(0) as usize;
        let mut lights: Vec<u32> = (0..n).map(|i| plain_light(e, i == 1)).collect();
        if case.word(2) != 0 && n > 1 {
            lights[1] = 0;
        }
        let (p, _) = lit_property(e, &lights);
        if case.word(3) != 0 {
            e.mem.set_u32(p + 0x68, 0);
        }
        let k = case.word(1) as usize;
        let wanted = if k < n && lights[k] != 0 {
            lights[k]
        } else {
            plain_light(e, false)
        };
        let out = block(e, 4, &[0x0bad_0000]);
        vec![p, wanted, 0x55, out]
    })
    .run()
    .assert_same();
}

#[test]
fn property_insert_before() {
    // The list's length (1 to 3); the item to go before (the head, the second, the last).
    Diff::new(entry!(
        0x00b7_13c0,
        property::insert_before(Ptr<_>, u32, Ptr<_>)
    ))
    .light_list()
    .inputs(&[Input::Of(&[1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        light_list_world(e);
        let n = case.word(0) as usize;
        let lights: Vec<u32> = (0..n).map(|_| plain_light(e, false)).collect();
        let (p, items) = lit_property(e, &lights);
        let before = items[(case.word(1) as usize).min(n - 1)];
        let shadow = plain_light(e, true);
        let light = block(e, 4, &[shadow]);
        vec![p + 0x60, before, light]
    })
    .run()
    .assert_same();
}

#[test]
fn property_add_light() {
    // Lights before the fence, a fence or none, lights after it; the light added (listed before
    // the fence, after it, not listed); it casts shadows or not; the word starting the out slot.
    Diff::new(entry!(0x00b7_1560, property::add_light(Ptr<_>, u32, u32)))
        .light_list()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 0x0bad_0009]),
        ])
        .setup(|e, case| {
            light_list_world(e);
            let before: Vec<u32> = (0..case.word(0)).map(|i| plain_light(e, i == 0)).collect();
            let after: Vec<u32> = (0..case.word(2)).map(|i| plain_light(e, i == 1)).collect();
            let mut lights = before.clone();
            let fenced = case.word(1) != 0;
            if fenced {
                lights.push(FENCE_MARKER);
            }
            lights.extend(&after);
            let (p, items) = lit_property(e, &lights);
            if fenced {
                e.mem.set_u32(p + 0x78, items[before.len()]);
            }
            let light = match case.word(3) {
                0 if !before.is_empty() => before[0],
                1 if !after.is_empty() => after[after.len() - 1],
                _ => plain_light(e, false),
            };
            e.mem.set_u8(light + 0xec, case.word(4) as u8);
            vec![p, light, case.word(5)]
        })
        .run()
        .assert_same();
}

#[test]
fn property_remove_light() {
    // A fence or none; the light (listed once, twice, not); it casts shadows or not; the list's
    // other lights.
    Diff::new(entry!(0x00b7_17a0, property::remove_light(Ptr<_>, u32)))
        .light_list()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            light_list_world(e);
            let light = plain_light(e, case.word(2) != 0);
            let mut lights: Vec<u32> = (0..case.word(3)).map(|_| plain_light(e, false)).collect();
            for k in 0..case.word(1) as usize {
                let at = (2 * k).min(lights.len());
                lights.insert(at, light);
            }
            let (p, items) = lit_property(e, &lights);
            if case.word(0) != 0 {
                let fence = items.first().copied().unwrap_or(0x0bad_0010);
                e.mem.set_u32(p + 0x78, fence);
            }
            vec![p, light]
        })
        .run()
        .assert_same();
}

#[test]
fn property_light_count() {
    Diff::new(entry!(0x00b7_04b0, property::light_count(Ptr<_>) -> u16))
        .light_list()
        .inputs(&[Input::Of(&[0, 3, 0x0001_0002, 0xffff_ffff])])
        .setup(|e, case| {
            light_list_world(e);
            let p = block(e, 0x80, &[]);
            e.mem.set_u32(p + 0x68, case.word(0));
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_list_move_before() {
    // Four items; the item and the one it goes before (each pair, the same one included).
    Diff::new(entry!(
        0x00b7_02e0,
        pointer_list::move_before(Ptr<_>, u32, u32)
    ))
    .light_list()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        light_list_world(e);
        let lights: Vec<u32> = (0..4).map(|_| plain_light(e, false)).collect();
        let at = block(e, 0xc, &[]);
        let items = list(e, at, &lights);
        vec![
            at,
            items[case.word(0) as usize],
            items[case.word(1) as usize],
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_list_add_tail() {
    // The list's length (0 to 2); the word added.
    Diff::new(entry!(0x00b5_8570, pointer_list::add_tail(Ptr<_>, Ptr<_>)))
        .light_list()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, case| {
            light_list_world(e);
            let lights: Vec<u32> = (0..case.word(0)).map(|_| plain_light(e, false)).collect();
            let at = block(e, 0xc, &[]);
            list(e, at, &lights);
            let element = block(e, 4, &[case.word(1)]);
            vec![at, element]
        })
        .run()
        .assert_same();
}

/// The item pool's allocation handing out an item that still holds the object at `LOG + 0x3c00`.
fn holding_item(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0xa012, a[0]);
    let held = e.mem.u32(LOG + 0x3c00);
    ret(block(e, 0xc, &[0, 0, held]))
}

#[test]
fn pointer_list_add_head() {
    // The list's length (0 to 2); the pointer's object (none, a counted one); the item the pool
    // hands out (cleared, or still holding an object it lets go: count 1 deletes it, 3 keeps it).
    Diff::new(entry!(0x00c1_b4a0, pointer_list::add_head(Ptr<_>, Ptr<_>)))
        .light_list()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            light_list_world(e);
            let lights: Vec<u32> = (0..case.word(0)).map(|_| plain_light(e, false)).collect();
            let at = block(e, 0xc, &[]);
            list(e, at, &lights);
            let object = if case.word(1) != 0 {
                counted(e, 0x40, 2)
            } else {
                0
            };
            if case.word(2) != 0 {
                let held = counted(e, 0x40, case.word(2));
                e.mem.set_u32(LOG + 0x3c00, held);
                e.register(0x0043_a010, holding_item);
            }
            let pointer = block(e, 4, &[object]);
            vec![at, pointer]
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_list_append_item() {
    // The list's length (0 to 2).
    Diff::new(entry!(
        0x00b5_a9a0,
        pointer_list::append_item(Ptr<_>, Ptr<_>)
    ))
    .light_list()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        light_list_world(e);
        let lights: Vec<u32> = (0..case.word(0)).map(|_| plain_light(e, false)).collect();
        let at = block(e, 0xc, &[]);
        list(e, at, &lights);
        let item = block(e, 0xc, &[0x0bad_0001, 0x0bad_0002, 0x0bad_0003]);
        vec![at, item]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_list_delete_item() {
    // The item's element (none, counted 1: deleted, counted 3: kept); the pool's count reaching 0
    // or not.
    Diff::new(entry!(
        0x00e6_e830,
        pointer_list::delete_item(Ptr<_>, Ptr<_>)
    ))
    .light_list()
    .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[1, 2])])
    .setup(|e, case| {
        light_list_world(e);
        e.mem.set_u32(0x011c_5f84, case.word(1));
        let element = if case.word(0) != 0 {
            counted(e, 0x40, case.word(0))
        } else {
            0
        };
        let item = block(e, 0xc, &[0x0bad_0001, 0x0bad_0002, element]);
        vec![0x0bad_0100, item]
    })
    .run()
    .assert_same();
}

#[test]
fn property_construct() {
    Diff::new(entry!(0x00b7_1720, property::construct(Ptr<_>) -> Ptr<_>))
        .light_list()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            light_list_world(e);
            let p = block(e, 0x80, &[]);
            for word in 0..0x20u32 {
                e.mem.set_u32(p + 4 * word, case.word(0).rotate_left(word));
            }
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn property_delete() {
    // The flags (bit 0 frees); lights in the list or none.
    Diff::new(entry!(0x00b7_1760, property::delete(Ptr<_>, u32) -> Ptr<_>))
        .light_list()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Flag])
        .setup(|e, case| {
            light_list_world(e);
            let lights: Vec<u32> = if case.word(1) != 0 {
                vec![plain_light(e, false)]
            } else {
                vec![]
            };
            let (p, _) = lit_property(e, &lights);
            vec![p, case.word(0)]
        })
        .goes_by_address(&[0x00aa_1460])
        .run()
        .assert_same();
}

#[test]
fn property_clone() {
    // The allocation fails or not; the clone process word.
    Diff::new(entry!(0x00b7_1800, property::clone(Ptr<_>, u32) -> u32))
        .light_list()
        .inputs(&[Input::Flag, Input::Word])
        .setup(|e, case| {
            light_list_world(e);
            let (p, _) = lit_property(e, &[]);
            let vt = block(e, 0x100, &[]);
            words(e, vt + 0xc8, &[VT_FN + 0xc8]);
            e.mem.set_u32(p, vt);
            let copy = if case.word(0) != 0 {
                0
            } else {
                block(e, 0x80, &[0x0bad_0042; 0x20])
            };
            set_logged_answer(e, 0x75, copy);
            vec![p, case.word(1)]
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
}

/// A `BSSimpleArray`-shaped array (vtable, buffer, count, capacity) at `at` holding `elements`,
/// its capacity `capacity` (at least the count), its vtable's allocate and free slots standing in.
fn simple_array(e: &mut Engine, at: u32, elements: &[u32], capacity: u32) {
    let capacity = capacity.max(elements.len() as u32);
    let buffer = if capacity == 0 {
        0
    } else {
        let b = block(e, 4 * capacity, &[]);
        words(e, b, elements);
        b
    };
    let vt = block(e, 0x10, &[0, VT_FN + 0x104, VT_FN + 0x108, VT_FN + 0x10c]);
    words(e, at, &[vt, buffer, elements.len() as u32, capacity]);
}

/// An array's allocate slot: a fresh buffer of the element count asked.
fn array_allocate(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x78, a[0]);
    let n = a.get(1).copied().unwrap_or(1).max(1);
    ret(block(e, 4 * n, &[]))
}

/// A light of the portal graph's rooms: its rooms (`other` and, when `holds_room`, `room`) and its
/// portals (`portal`, when `holds_portal`, and `other`), arrays of capacity `capacity`.
fn graph_light(
    e: &mut Engine,
    other: u32,
    room: u32,
    portal: u32,
    holds: (bool, bool),
    capacity: u32,
) -> u32 {
    let l = block(e, 0x250, &[]);
    let rooms_of: Vec<u32> = if holds.0 {
        vec![other, room]
    } else {
        vec![other]
    };
    simple_array(e, l + 0x210, &rooms_of, capacity);
    let portals_of: Vec<u32> = if holds.1 {
        vec![portal, other]
    } else {
        vec![other]
    };
    simple_array(e, l + 0x220, &portals_of, capacity);
    l
}

#[test]
fn scene_node_set_portal_graph() {
    // The graph given (the current one, another); the old graph (none, two rooms and a null);
    // which of each room's two lights hold the room; which hold the portal; the arrays'
    // capacities (so the removal shrinks or moves); the queues' lengths.
    Diff::new(entry!(0x00b5_ddf0, lists::set_portal_graph(Ptr<_>, u32)))
        .light_list()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[2, 8, 0x40]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            light_list_world(e);
            e.register(VT_FN + 0x104, array_allocate);
            e.register(VT_FN + 0x108, logged::<0x79>);
            e.register(VT_FN + 0x10c, logged::<0x7a>);
            let node = block(e, 0x200, &[]);
            e.mem.set_u8(node + 0x1fc, 1);
            for (k, queue) in [0xe4u32, 0xf0, 0xfc, 0x108, 0x114].into_iter().enumerate() {
                let n = (case.word(5) as usize + k) % 3;
                let elements: Vec<u32> = (0..n).map(|_| plain_light(e, false)).collect();
                list(e, node + queue, &elements);
            }
            let capacity = case.word(4);
            let old = if case.word(1) != 0 {
                let graph = block(e, 0x80, &[]);
                let other = block(e, 0x100, &[]);
                let mut rooms = Vec::new();
                for r in 0..2u32 {
                    let room = block(e, 0x100, &[]);
                    let far = block(e, 0x100, &[]);
                    let portal = block(e, 0x110, &[]);
                    e.mem.set_u32(portal + 0x104, far);
                    let lights: Vec<u32> = (0..2u32)
                        .map(|i| {
                            let holds = (
                                (case.word(2) >> i) & 1 != 0,
                                (case.word(3) >> ((i + r) % 2)) & 1 != 0,
                            );
                            graph_light(e, other, room, portal, holds, capacity)
                        })
                        .collect();
                    simple_array(e, room + 0xdc, &lights, 0);
                    simple_array(e, far + 0xb0, &lights, 0);
                    let portals = block(e, 0xc, &[]);
                    list(e, portals, &[portal, 0]);
                    let head = e.mem.u32(portals);
                    e.mem.set_u32(room + 0xb4, head);
                    rooms.push(room);
                }
                rooms.insert(1, 0);
                let room_list = block(e, 0xc, &[]);
                list(e, room_list, &rooms);
                let head = e.mem.u32(room_list);
                e.mem.set_u32(graph + 0x20, head);
                graph
            } else {
                0
            };
            e.mem.set_u32(node + 0x1e0, old);
            let graph = if case.word(0) != 0 {
                old
            } else {
                block(e, 0x80, &[])
            };
            vec![node, graph]
        })
        .run()
        .assert_same();
}
