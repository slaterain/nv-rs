//! The differential test of the forms family's small components and leveled lists
//! (`engine_typed::forms::{form_components, leveled_list}`) against their translations
//! (`run_00487050`, `run_00487400`, `run_00487620`).
//!
//! One world serves the file: knobs the doubles answer from (varied by the cases), leveled lists
//! whose node chains start inside the list, entries and forms filled with a `0x6b` pattern and
//! distinct values, vtables whose slots answer the knobs, and doubles for the callees by address
//! that act on the test's own objects (the list's head removal pops the head, the allocator hands
//! out patterned blocks). The bodies the typed code does in place have no double ([`IN_PLACE`]):
//! their translations run. The RTTI cast, `BSStringT::StrCmp` and `_ftol2` are answered by doubles
//! and go by address here.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::forms::{form_components, leveled_list, FORMS};

/// The knobs: the random numbers' cursor and values, the list slots' answers, and the rest.
const KNOBS: u32 = 0x0400_0000;
const RANDOM_AT: u32 = KNOBS;
const RANDOMS: u32 = KNOBS + 4;
const RANDOM_COUNT: u32 = 6;
const CHANCE_ANSWER: u32 = KNOBS + 0x40;
const MULT_ANSWER: u32 = KNOBS + 0x44;
const DIFFERENCE_ANSWER: u32 = KNOBS + 0x48;
const CAN_ADD_ANSWER: u32 = KNOBS + 0x4c;
const NEW_FAILS: u32 = KNOBS + 0x50;
const GLOBAL_BITS: u32 = KNOBS + 0x58;
const CALC_LEVEL: u32 = KNOBS + 0x60;
const SCALE_BITS: u32 = KNOBS + 0x64;
const MODE_ANSWER: u32 = KNOBS + 0x68;
const CHUNK_TYPE: u32 = KNOBS + 0x6c;
const CAST_ANSWER: u32 = KNOBS + 0x70;
const COMPARE_ANSWER: u32 = KNOBS + 0x74;
const WORLD_SIZE: u32 = 0x1_0000;
/// The record writer's buffer the double of its resize hands out.
const SAVE_AREA: u32 = KNOBS + 0x8000;
/// The record writer's globals and the big-endian byte.
const GLOBALS: u32 = 0x011c_5000;
const SAVE_BUFFER: u32 = 0x011c_54cc;
const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const PAGE: u32 = 0x1000;
/// The random generator's static object.
const RANDOM_OBJECT: u32 = 0x011c_4180;

/// The test vtables' slot functions.
const VT_LIST: u32 = 0x0400_2000;
const VT_FORM: u32 = 0x0400_2100;
const SLOT_CHANCE_FN: u32 = 0x00ff_5010;
const SLOT_MULT_FN: u32 = 0x00ff_5014;
const SLOT_DIFFERENCE_FN: u32 = 0x00ff_5018;
const SLOT_ADD_CHANGE_FN: u32 = 0x00ff_5048;
const SLOT_CAN_ADD_FN: u32 = 0x00ff_50e4;

const FILL: u8 = 0x6b;
const LEVELED_TYPE: u8 = 0x2d;
const ITEM_TYPE: u8 = 0x1f;

/// The one-line bodies the typed code does in place.
const IN_PLACE: &[u32] = &[
    0x0040_1660, // the file's chunk size
    0x0040_2d30, // the base component's constructor
    0x0048_7220, // TESHealthForm::InitializeDataComponent
    0x008c_6060, // the image space form's clear
    0x0048_3710, // the empty base destructor
    0x0071_7e50, // the leveled list's head
    0x0096_a2d0, // the list head's constructor
    0x0040_1170, // a form's type
    0x0040_1500, // the big-endian byte
    0x0040_7a90, // the half swap
    0x0040_1080, // the word swap
    0x0041_41e0, // the chunk header's swap
];

/// The typed calls answered by doubles here.
const BY_ADDRESS: &[u32] = &[
    0x00ec_43fb,
    0x0040_8a80,
    0x00ec_62c0,
    0x0040_1460,
    0x0040_1000,
    0x0040_1030,
    0x0042_14f0,
    0x0046_ffb0,
    0x0047_0470,
    0x0056_7e10,
];

fn word(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn knob(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

fn random(e: &mut Engine, _: &[u32]) -> Ret {
    let n = e.mem.u32(RANDOM_AT);
    e.mem.set_u32(RANDOM_AT, n.wrapping_add(1));
    word(e.mem.u32(RANDOMS + 4 * (n % RANDOM_COUNT)))
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// The list's head removal as the exe's body does it: the next node's item and next moved into
/// this one (`0063f7d4`, `0063f7df`) and the moved node's next cleared (`0063f7e4`), or the item
/// cleared on the last node.
fn remove_head(e: &mut Engine, a: &[u32]) -> Ret {
    let next = e.mem.u32(a[0] + 4);
    if next == 0 {
        e.mem.set_u32(a[0], 0);
    } else {
        e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        e.mem.set_u32(a[0], e.mem.u32(next));
        e.mem.set_u32(next + 4, 0);
    }
    Ret::default()
}

/// The list's add as the exe's body (`005ae3d0`) does it: a null item adds nothing, an empty head
/// takes the item, otherwise a new node (`operator new`, null when it fails, written through all
/// the same) takes the head's item and next and the head the new item (`005ae44f`-`005ae46c`).
fn add_front(e: &mut Engine, a: &[u32]) -> Ret {
    let item = e.mem.u32(a[1]);
    if item == 0 {
        return Ret::default();
    }
    let head = a[0];
    if e.mem.u32(head) == 0 {
        e.mem.set_u32(head, item);
        return Ret::default();
    }
    let fresh = if knob(e, NEW_FAILS) != 0 {
        0
    } else {
        block(e, 8)
    };
    if fresh != 0 {
        e.mem.set_u32(fresh, e.mem.u32(head));
    }
    e.mem.set_u32(fresh + 4, e.mem.u32(head + 4));
    e.mem.set_u32(head + 4, fresh);
    e.mem.set_u32(head, item);
    Ret::default()
}

/// The list's removal as the exe's body (`00905330`) does it: a null item or an empty list does
/// nothing (`0090533c`); otherwise the first node from the head whose item equals the item
/// (`00905371`) is taken out, the head by its second node's words (cleared when alone), a later node
/// unlinked, and the node let go has its next cleared. The item word is only read.
fn remove_item(e: &mut Engine, a: &[u32]) -> Ret {
    let item = e.mem.u32(a[1]);
    let head = a[0];
    if item == 0 || (e.mem.u32(head + 4) == 0 && e.mem.u32(head) == 0) {
        return Ret::default();
    }
    let (mut node, mut previous) = (head, head);
    while node != 0 && e.mem.u32(node) != item {
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        return Ret::default();
    }
    if node == head {
        let second = e.mem.u32(head + 4);
        if second == 0 {
            e.mem.set_u32(head, 0);
        } else {
            e.mem.set_u32(head + 4, e.mem.u32(second + 4));
            e.mem.set_u32(head, e.mem.u32(second));
            e.mem.set_u32(second + 4, 0);
        }
    } else {
        e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
        e.mem.set_u32(node + 4, 0);
    }
    Ret::default()
}

fn block(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![FILL; size as usize]);
    at
}

/// The world: knobs, globals, vtables and the doubles. `seed` picks the random numbers.
fn world(e: &mut Engine, seed: u32) {
    e.map(KNOBS, WORLD_SIZE);
    e.map(GLOBALS, PAGE);
    e.mem.set_u32(SAVE_BUFFER, SAVE_AREA);
    e.mem.set_u32(SAVE_BUFFER_SIZE, 0x10);
    let randoms: [[u32; RANDOM_COUNT as usize]; 4] = [
        [0, 1, 2, 3, 4, 5],
        [129, 7, 30, 99, 5, 2],
        [0xffff_ffff, 3, 100, 250, 1, 0x8000_0001],
        [64, 0, 13, 6, 0xfff, 31],
    ];
    for (i, r) in randoms[(seed % 4) as usize].iter().enumerate() {
        e.mem.set_u32(RANDOMS + 4 * i as u32, *r);
    }
    let mut slots = vec![0u32; 8];
    slots[4] = SLOT_CHANCE_FN;
    slots[5] = SLOT_MULT_FN;
    slots[6] = SLOT_DIFFERENCE_FN;
    e.put_vtable(VT_LIST, &slots);
    let mut slots = vec![0u32; 0x3a];
    slots[0x48 / 4] = SLOT_ADD_CHANGE_FN;
    slots[0xe4 / 4] = SLOT_CAN_ADD_FN;
    e.put_vtable(VT_FORM, &slots);
    e.register(SLOT_CHANCE_FN, |e, _| word(knob(e, CHANCE_ANSWER)));
    e.register(SLOT_MULT_FN, |e, _| word(knob(e, MULT_ANSWER)));
    e.register(SLOT_DIFFERENCE_FN, |e, _| word(knob(e, DIFFERENCE_ANSWER)));
    e.register(SLOT_CAN_ADD_FN, |e, _| word(knob(e, CAN_ADD_ANSWER)));
    e.register(SLOT_ADD_CHANGE_FN, nothing);
    e.register(0x0047_6c00, |_, _| word(RANDOM_OBJECT));
    e.register(0x0047_6be0, random);
    e.register(0x0040_1000, |e, a| {
        if knob(e, NEW_FAILS) != 0 {
            word(0)
        } else {
            word(block(e, a[0]))
        }
    });
    e.register(0x0063_f7b0, remove_head);
    e.register(0x0090_5330, remove_item);
    e.register(0x005a_e3d0, add_front);
    e.register(0x0052_6ac0, |e, _| Ret {
        st0: f64::from_bits(
            u64::from(knob(e, GLOBAL_BITS)) | u64::from(knob(e, GLOBAL_BITS + 4)) << 32,
        ),
        ..Ret::default()
    });
    e.register(0x0056_7e10, |e, _| word(knob(e, CALC_LEVEL)));
    e.register(0x005d_43c0, |_, a| word(a[0].wrapping_add(0x44)));
    e.register(0x0042_14f0, |e, a| {
        let scale = knob(e, SCALE_BITS);
        let mode = knob(e, MODE_ANSWER);
        e.mem.set_u32(a[1], scale);
        e.mem.set_u32(a[2], mode);
        Ret::default()
    });
    e.register(0x0040_6cc0, |_, a| Ret {
        st0: (f64::from(f32::from_bits(a[0])) + 0.5).floor(),
        ..Ret::default()
    });
    e.register(0x00ec_62c0, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        word(engine_core::x87::fistp_chop(value) as u32)
    });
    e.register(0x0042_f5d0, |_, _| word(SAVE_AREA));
    e.register(0x0047_26b0, |e, _| word(knob(e, CHUNK_TYPE)));
    e.register(0x0047_2890, |e, a| {
        e.mem.write(a[1], b"Name\0");
        Ret::default()
    });
    e.register(0x00ec_43fb, |e, _| word(knob(e, CAST_ANSWER)));
    e.register(0x0040_8da0, |_, a| word(a[0].wrapping_add(0x100)));
    e.register(0x0040_48e0, |e, a| word(e.mem.u32(a[0].wrapping_add(4))));
    e.register(0x0040_8a80, |e, _| word(knob(e, COMPARE_ANSWER)));
    for addr in [
        0x0040_1030,
        0x0046_ffb0,
        0x0047_0470,
        0x0090_5820,
        0x0048_1760,
        0x0048_1610,
        0x0048_1680,
        0x0048_18e0,
        0x0048_2040,
        0x0048_1fd0,
        0x0040_e6c0,
        0x0048_9100,
        0x0040_37f0,
    ] {
        e.register(addr, nothing);
    }
}

fn form(e: &mut Engine, form_type: u8, id: u32) -> u32 {
    let f = block(e, 0x50);
    e.mem.set_u32(f, VT_FORM);
    e.mem.set_u8(f + 4, form_type);
    e.mem.set_u32(f + 0xc, id);
    f
}

fn object(e: &mut Engine, form: u32, count: u16, level: u16, extra: u32) -> u32 {
    let o = block(e, 0xc);
    e.mem.set_u32(o, form);
    e.mem.set_u16(o + 4, count);
    e.mem.set_u16(o + 6, level);
    e.mem.set_u32(o + 8, extra);
    o
}

/// A node chain starting at `head` holding `items`.
fn chain(e: &mut Engine, head: u32, items: &[u32]) {
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        let next = if i + 1 < items.len() { block(e, 8) } else { 0 };
        e.mem.set_u32(node + 4, next);
        node = next;
    }
}

/// A leveled list at `at` (0x1c bytes there): its vtable, entries, script-added ones, chance of
/// none and flags; no chance global.
fn fill(e: &mut Engine, at: u32, items: &[u32], added: &[u32], flags: u8) -> u32 {
    e.mem.set_u32(at, VT_LIST);
    chain(e, at + 4, items);
    e.mem.set_u8(at + 0xc, 0x21);
    e.mem.set_u8(at + 0xd, flags);
    e.mem.set_u32(at + 0x10, 0);
    chain(e, at + 0x14, added);
    at
}

fn list(e: &mut Engine, items: &[u32], added: &[u32], flags: u8) -> u32 {
    let at = block(e, 0x1c);
    fill(e, at, items, added, flags)
}

/// The entries of scenario `which`: levels in order with an empty node, an empty list, levels
/// out of order, one entry whose form holds a leveled list (with or without an extra of its own)
/// and one with a null form, equal levels, and nodes without an item (which the exe's pick and fill
/// read through, so only the list's upkeep takes them).
fn entries(e: &mut Engine, which: u32) -> Vec<u32> {
    let mut forms = (0..4u32).map(|i| form(e, ITEM_TYPE, 0x0a00_0001 + i));
    let [f1, f2, f3, f4] = [0; 4].map(|_| forms.next().unwrap());
    match which {
        0 => vec![
            object(e, f1, 2, 1, 0),
            object(e, f2, 3, 3, 0x0b00_0003),
            object(e, f3, 4, 3, 0),
            object(e, f4, 5, 8, 0x0b00_0008),
        ],
        1 => vec![],
        2 => vec![
            object(e, f1, 6, 5, 0),
            object(e, f2, 7, 2, 0x0b00_0002),
            object(e, f3, 0, 4, 0),
            object(e, f4, 9, 6, 0),
        ],
        3 | 4 => {
            let inner = form(e, LEVELED_TYPE, 0x0a00_0010);
            let leaf_item = object(e, f1, 5, 1, if which == 3 { 0x0b00_0091 } else { 0 });
            let other = object(e, f2, 3, 2, 0);
            fill(e, inner + 0x30, &[leaf_item, other], &[], 0);
            vec![object(e, inner, 3, 1, 0x0b00_0050), object(e, 0, 2, 2, 0)]
        }
        6 => vec![
            object(e, f1, 2, 1, 0),
            0,
            object(e, f2, 3, 4, 0x0b00_0003),
            0,
        ],
        _ => vec![
            object(e, f1, 1, 2, 0),
            object(e, f2, 1, 2, 0x0b00_0022),
            object(e, f3, 0x8001, 2, 0),
        ],
    }
}

const SCENARIOS: &[u32] = &[0, 1, 2, 3, 4, 5];
const WITH_EMPTY_NODES: &[u32] = &[0, 1, 2, 3, 4, 5, 6];

fn forms_cases(d: Diff) -> Diff {
    d.family(&FORMS)
        .family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .ignore_calls(IN_PLACE)
}

trait Cases {
    fn forms(self) -> Diff;
}

impl Cases for Diff {
    fn forms(self) -> Diff {
        forms_cases(self)
    }
}

// ---- form_components ----

#[test]
fn load_full_name() {
    Diff::new(entry!(
        0x0048_7050,
        form_components::load_full_name(u32, u32)
    ))
    .forms()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 5, 16, 17, 0xffff_fff0, 0xffff_fff8]),
    ])
    // A size near 4 GB overflows the stack; `_alloca_probe_16` saturates the one that carries.
    .expect_stops(|case| case.word(0) == 3 && case.word(1) >= 0xffff_fff0)
    .setup(|e, case| {
        world(e, 0);
        // 0: no file; 1: no component; 2: another chunk; 3: `FULL`.
        e.mem.set_u32(
            CHUNK_TYPE,
            if case.word(0) == 2 {
                0x4c4c_5547
            } else {
                0x4c4c_5546
            },
        );
        let file = block(e, 0x300);
        e.mem.set_u32(file + 0x25c, case.word(1));
        let component = block(e, 0x10);
        vec![
            if case.word(0) == 1 { 0 } else { component },
            if case.word(0) == 0 { 0 } else { file },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_full_name() {
    Diff::new(entry!(
        0x0048_70f0,
        form_components::copy_full_name(u32, u32)
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e, 0);
        let this = block(e, 0x10);
        let other = block(e, 0x10);
        e.mem.set_u32(CAST_ANSWER, case.word(0) * (other + 0x20));
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn full_name_differs() {
    Diff::new(entry!(0x0048_7140, form_components::full_name_differs(u32, u32) -> bool))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 3, 4]),
            Input::Of(&[0, 3, 4]),
            Input::Of(&[0, 1, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e, 0);
            let this = block(e, 0x10);
            let other = block(e, 0x10);
            e.mem.set_u32(this + 8, case.word(1));
            e.mem.set_u32(other + 8, case.word(2));
            e.mem.set_u32(CAST_ANSWER, case.word(0) * other);
            e.mem.set_u32(COMPARE_ANSWER, case.word(3));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn construct_health_form() {
    Diff::new(entry!(0x0048_71d0, form_components::construct_health_form(u32) -> u32))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            vec![block(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct_health_form() {
    Diff::new(entry!(
        0x0048_7200,
        form_components::destruct_health_form(u32)
    ))
    .forms()
    .setup(|e, _| {
        world(e, 0);
        vec![block(e, 0xc)]
    })
    .run()
    .assert_same();
}

#[test]
fn textures_folder() {
    Diff::new(entry!(0x0048_7400, form_components::textures_folder(u32) -> u32))
        .forms()
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn leaves_folder() {
    Diff::new(entry!(0x0048_7410, form_components::leaves_folder(u32) -> u32))
        .forms()
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn construct_image_space_form() {
    Diff::new(entry!(0x0048_7420, form_components::construct_image_space_form(u32) -> u32))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            vec![block(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_image_space_form() {
    Diff::new(entry!(
        0x0048_7450,
        form_components::save_image_space_form(u32)
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, case| {
        world(e, 0);
        e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
        let this = block(e, 8);
        let modifier = form(e, 0x5c, 0x0012_3456);
        e.mem.set_u32(this + 4, case.word(0) * modifier);
        vec![this]
    })
    .run()
    .assert_same();
}

// ---- leveled_list ----

/// A list of scenario `case.word(0)` with flags `case.word(1)`.
fn scenario_list(e: &mut Engine, which: u32, flags: u32) -> u32 {
    let items = entries(e, which);
    let added: Vec<u32> = items.iter().copied().take(2).collect();
    list(e, &items, &added, flags as u8)
}

#[test]
fn destruct_object() {
    Diff::new(entry!(0x0048_7620, leveled_list::destruct_object(u32)))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            vec![object(e, 0x0a00_0001, 2, 3, 0x0b00_0004)]
        })
        .run()
        .assert_same();
}

#[test]
fn construct() {
    Diff::new(entry!(0x0048_7650, leveled_list::construct(u32) -> u32))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            vec![block(e, 0x1c)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct() {
    Diff::new(entry!(0x0048_76d0, leveled_list::destruct(u32)))
        .forms()
        .inputs(&[Input::Of(WITH_EMPTY_NODES)])
        .setup(|e, case| {
            world(e, 0);
            vec![scenario_list(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_fields() {
    Diff::new(entry!(0x0048_7740, leveled_list::clear_fields(u32)))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            let l = list(e, &[], &[], 0xa5);
            e.mem.set_u32(l + 0x10, 0x0c0c_0c0c);
            vec![l]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_data_component() {
    Diff::new(entry!(0x0048_7770, leveled_list::clear_data_component(u32)))
        .forms()
        .inputs(&[Input::Of(WITH_EMPTY_NODES)])
        .setup(|e, case| {
            world(e, 0);
            vec![scenario_list(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn empty_lists() {
    Diff::new(entry!(0x0048_7900, leveled_list::empty_lists(u32)))
        .forms()
        .inputs(&[Input::Of(WITH_EMPTY_NODES)])
        .setup(|e, case| {
            world(e, 0);
            vec![scenario_list(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn chance_none() {
    // The global's value: none, then 57.9, -1.5, 300.7 (low byte 44), NaN, 3e9 (out of range),
    // -2^31 - 0.5 (in range at the bound) and 255.99.
    const VALUES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
    Diff::new(entry!(0x0048_7790, leveled_list::chance_none(u32) -> u8))
        .forms()
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, case| {
            world(e, 0);
            let value: f64 = [
                0.0,
                57.9,
                -1.5,
                300.7,
                f64::NAN,
                3e9,
                -2_147_483_648.5,
                255.99,
            ][case.word(0) as usize];
            let bits = value.to_bits();
            e.mem.set_u32(GLOBAL_BITS, bits as u32);
            e.mem.set_u32(GLOBAL_BITS + 4, (bits >> 32) as u32);
            let l = list(e, &[], &[], 0);
            e.mem.set_u8(l + 0xc, 0x4d);
            if case.word(0) != 0 {
                let global = block(e, 0x30);
                e.mem.set_u32(l + 0x10, global);
            }
            vec![l]
        })
        .run()
        .assert_same();
}

#[test]
fn all_levels() {
    Diff::new(entry!(0x0048_77e0, leveled_list::all_levels(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 7, 0xf8])])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8)]
        })
        .run()
        .assert_same();
}

#[test]
fn each_item() {
    Diff::new(entry!(0x0048_7840, leveled_list::each_item(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 7, 0xf8])])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8)]
        })
        .run()
        .assert_same();
}

#[test]
fn use_all() {
    Diff::new(entry!(0x0048_78a0, leveled_list::use_all(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 7, 0xf8])])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_all_levels() {
    Diff::new(entry!(0x0048_7800, leveled_list::set_all_levels(u32, u8)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 0xff, 0x5a]),
            Input::Of(&[0, 1, 0x100, 0x101, 0x80]),
        ])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_each_item() {
    Diff::new(entry!(0x0048_7860, leveled_list::set_each_item(u32, u8)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 0xff, 0x5a]),
            Input::Of(&[0, 1, 0x100, 0x101, 0x80]),
        ])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_use_all() {
    Diff::new(entry!(0x0048_78c0, leveled_list::set_use_all(u32, u8)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 0xff, 0x5a]),
            Input::Of(&[0, 1, 0x100, 0x101, 0x80]),
        ])
        .setup(|e, case| {
            world(e, 0);
            vec![list(e, &[], &[], case.word(0) as u8), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_script_added() {
    Diff::new(entry!(0x0048_7980, leveled_list::remove_script_added(u32)))
        .forms()
        .local_at(0x0090_5330, 1, 4)
        .inputs(&[Input::Of(WITH_EMPTY_NODES), Input::Flag])
        .setup(|e, case| {
            world(e, 0);
            let items = entries(e, case.word(0));
            // Every entry, an empty node, and with the flag an entry the leveled list lacks.
            let mut added = items.clone();
            added.insert(added.len().min(1), 0);
            if case.word(1) != 0 {
                let foreign = form(e, ITEM_TYPE, 0x0a00_00f0);
                added.push(object(e, foreign, 1, 1, 0));
            }
            vec![list(e, &items, &added, 0)]
        })
        .run()
        .assert_same();
}

/// Taking out the second and fourth entries leaves the first and third, linked in order, and an
/// empty script-added list.
#[test]
fn remove_script_added_keeps_the_other_entries() {
    let mut e = Engine::new();
    e.set_call_budget(Some(100_000));
    world(&mut e, 0);
    let items = entries(&mut e, 0);
    let l = list(&mut e, &items, &[items[1], items[3]], 0);
    leveled_list::remove_script_added(&mut e, l);
    assert_eq!(e.mem.u32(l + 4), items[0]);
    let second = e.mem.u32(l + 8);
    assert_eq!(e.mem.u32(second), items[2]);
    assert_eq!(e.mem.u32(second + 4), 0);
    assert_eq!((e.mem.u32(l + 0x14), e.mem.u32(l + 0x18)), (0, 0));
}

/// A script's addition puts the new entry first in the script-added list, the old first entry in
/// the new second node.
#[test]
fn add_script_object_puts_the_entry_first() {
    let mut e = Engine::new();
    world(&mut e, 0);
    let items = entries(&mut e, 0);
    let l = list(&mut e, &items, &[items[1]], 0);
    let owner = form(&mut e, 0x2c, 0x0a00_00ff);
    leveled_list::add_script_object(&mut e, l, owner, 3, 7, 0x0a00_0077, 0x0b00_0088);
    let added = e.mem.u32(l + 0x14);
    assert!(added != 0 && added != items[1]);
    let second = e.mem.u32(l + 0x18);
    assert_eq!(e.mem.u32(second), items[1]);
    assert_eq!(e.mem.u32(second + 4), 0);
}

#[test]
fn add_script_object() {
    Diff::new(entry!(
        0x0048_7a00,
        leveled_list::add_script_object(u32, u32, u16, u16, u32, u32)
    ))
    .forms()
    .local_at(0x0090_5820, 1, 4)
    .local_at(0x005a_e3d0, 1, 4)
    .inputs(&[Input::Of(WITH_EMPTY_NODES), Input::Of(&[0, 3, 0xffff])])
    .setup(|e, case| {
        world(e, 0);
        let l = scenario_list(e, case.word(0), 0);
        let owner = form(e, 0x2c, 0x0a00_00ff);
        vec![l, owner, case.word(1), 7, 0x0a00_0077, 0x0b00_0088]
    })
    .run()
    .assert_same();
}

#[test]
fn add_object() {
    Diff::new(entry!(
        0x0048_7a60,
        leveled_list::add_object(u32, u16, u16, u32, u32) -> u32
    ))
    .forms()
    .local_at(0x0090_5820, 1, 4)
    .local_at(0x005a_e3d0, 1, 4)
    .inputs(&[
        Input::Of(WITH_EMPTY_NODES),
        Input::Of(&[0, 1, 2, 3, 5, 8, 9, 0xffff]),
        Input::Flag,
    ])
    .expect_stops(|case| case.word(2) == 1)
    .setup(|e, case| {
        world(e, 0);
        e.mem.set_u32(NEW_FAILS, case.word(2));
        let l = scenario_list(e, case.word(0), 0);
        vec![l, case.word(1), 0x1234, 0x0a00_0077, 0x0b00_0088]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_object() {
    Diff::new(entry!(0x0048_7ba0, leveled_list::construct_object(u32) -> u32))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            vec![block(e, 0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn leveled_list_of() {
    Diff::new(entry!(0x0048_7be0, leveled_list::leveled_list_of(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[
            0x100, 0, 0x2b, 0x2c, 0x2d, 0x2e, 0x33, 0x34, 0x35, 0x4b, 0x4c, 0x4d, 0xff,
        ])])
        .setup(|e, case| {
            world(e, 0);
            if case.word(0) == 0x100 {
                return vec![0];
            }
            vec![form(e, case.word(0) as u8, 1)]
        })
        .run()
        .assert_same();
}

/// The pick's knobs: chance of none, max level difference and the random seed.
fn pick_knobs(e: &mut Engine, chance: u32, difference: u32) {
    e.mem.set_u32(CHANCE_ANSWER, chance);
    e.mem.set_u32(DIFFERENCE_ANSWER, difference);
}

#[test]
fn pick() {
    Diff::new(entry!(
        0x0048_7d00,
        leveled_list::pick(u32, u16, u32, u32, u32, u8, i32)
    ))
    .forms()
    .max_cases(1500)
    .inputs(&[
        Input::Of(SCENARIOS),
        Input::Of(&[0, 1, 2, 3, 5, 8, 0xffff]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 30, 100, 0xff]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 2, 0xffff_fffe]),
    ])
    .setup(|e, case| {
        world(e, case.word(6));
        pick_knobs(e, case.word(5), case.word(7));
        let l = scenario_list(e, case.word(0), case.word(4));
        let out = block(e, 0xc);
        vec![
            l,
            case.word(1),
            out,
            out + 4,
            out + 8,
            case.word(3),
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn random_number() {
    Diff::new(entry!(0x0048_7f50, leveled_list::random_number() -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e, case.word(0));
            e.mem.set_u32(RANDOM_AT, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn add_to_container() {
    Diff::new(entry!(
        0x0048_7f70,
        leveled_list::add_to_container(u32, u16, u16, u32, i32)
    ))
    .forms()
    .max_cases(1500)
    .inputs(&[
        Input::Of(SCENARIOS),
        Input::Of(&[0, 1, 4, 9]),
        Input::Of(&[1, 0, 3]),
        Input::Flag,
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 1, 4, 5]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 50, 99, 100]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case| {
        world(e, case.word(8));
        pick_knobs(e, case.word(7), 2);
        e.mem.set_u32(MULT_ANSWER, case.word(6));
        e.mem.set_u32(CAN_ADD_ANSWER, case.word(9));
        let l = scenario_list(e, case.word(0), case.word(5));
        let container = block(e, 0xc);
        vec![
            l,
            case.word(1),
            case.word(2),
            case.word(3) * container,
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn add_for_reference() {
    Diff::new(entry!(
        0x0048_8350,
        leveled_list::add_for_reference(u32, u32, u32)
    ))
    .forms()
    .max_cases(800)
    .inputs(&[
        Input::Of(&[1, 0, 2]),
        // 0xc07fffff times 1 + 2^-23 (scale 4, 0x3f800001): the product rounded to 24 bits at the
        // FMUL (`004883b1`) stores 0x4f408001 at `004883b4`, to 53 bits 0x4f408002; the float pushed
        // to `00406cc0` (`004883be`) is a call word, so the comparison sees it.
        Input::Of(&[7, 0, 1, 3, 0x7fff_ffff, 0x8000_0000, 0xc07f_ffff]),
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 0xffff_ffff]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        world(e, case.word(4));
        e.mem.set_u32(CALC_LEVEL, case.word(1));
        let scale = [1.0f32, 0.5, 1.3, -2.0].map(f32::to_bits);
        let bits = scale
            .get(case.word(2) as usize)
            .copied()
            .unwrap_or(0x3f80_0001);
        e.mem.set_u32(SCALE_BITS, bits);
        e.mem.set_u32(MODE_ANSWER, case.word(3));
        e.mem.set_u32(CAN_ADD_ANSWER, 1);
        let l = scenario_list(e, 0, 1);
        let reference = block(e, 0x60);
        let container = block(e, 0xc);
        // 0: both; 1: no reference; 2: no container.
        vec![
            l,
            if case.word(0) == 1 { 0 } else { reference },
            if case.word(0) == 2 { 0 } else { container },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x0048_8400, leveled_list::save(u32)))
        .forms()
        .inputs(&[Input::Of(WITH_EMPTY_NODES), Input::Flag, Input::Flag])
        // An entry with a null form: the exe reads its id through it.
        .expect_stops(|case| matches!(case.word(0), 3 | 4))
        .setup(|e, case| {
            world(e, 0);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            let l = scenario_list(e, case.word(0), 0x5);
            if case.word(2) == 1 {
                let global = form(e, 0x06, 0x0003_0201);
                e.mem.set_u32(l + 0x10, global);
            }
            vec![l]
        })
        .run()
        .assert_same();
}

#[test]
fn swap_record() {
    Diff::new(entry!(0x0048_8510, leveled_list::swap_record(u32)))
        .forms()
        .setup(|e, _| {
            world(e, 0);
            let r = block(e, 0xc);
            e.mem.write(r, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
            vec![r]
        })
        .run()
        .assert_same();
}
