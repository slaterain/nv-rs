//! The differential tests of the dispatch family's `BGSDecalNode` functions
//! (`engine_typed::dispatch::decal_node`) against their translations.
//!
//! The world: mapped data pages (the global node list, the released list and counter, the default
//! node value), a node of 0xb4 bytes with its vtable, doubles of the list, pointer and base-class
//! operations that keep the real list shapes, and stand-in vtable slots answering the case's
//! words. The native functions are reached through `typed_call!` by their translations here, so
//! the tests list them as plain callees instead of naming the dispatch family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch;

const DECAL_NODE_LIST: u32 = 0x011c_7d20;
const RELEASED_COUNT: u32 = 0x011d_6a20;
const DEFAULT_NODE_VALUE: u32 = 0x011c_61d4;
const SKINNED_NODE_VALUE_ADDR: u32 = 0x011c_61d0;

const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_NODE_DESTRUCT: u32 = 0x00a5_e930;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_REMOVE_ENTRY: u32 = 0x0090_5330;
const LIST_NODE_IS_EMPTY: u32 = 0x004a_4460;
const LIST_CLEAR: u32 = 0x004e_e920;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const POINTER_ASSIGN_RAW: u32 = 0x0066_b0d0;
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
const LIST_REMOVE: u32 = 0x0063_1620;
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
const NI_OPERATOR_DELETE: u32 = 0x00aa_1460;
const NODE_IS_ACTIVE: u32 = 0x004b_2960;
const SMALL_STRUCT_CONSTRUCT: u32 = 0x0043_d410;
const SET_FROM_STRUCT: u32 = 0x00a5_9c60;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const NODE_ATTACH_CHILD: u32 = 0x00a5_ed10;
const NODE_DETACH_CHILD: u32 = 0x00a5_e780;
const OBJECT_CULL: u32 = 0x00a5_9e00;
const SET_FROM_POINTED_WORD: u32 = 0x00a5_b950;
const SKINNED_NODE_VALUE: u32 = 0x004a_2c60;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;

const SLOT_CHILD: u32 = 0x98;
const SLOT_F0: u32 = 0xf0;
const SLOT_DC: u32 = 0xdc;
const VTABLE: u32 = 0x7000_0000;
const SLOT_CHILD_FN: u32 = 0x7100_0098;
const SLOT_F0_FN: u32 = 0x7100_00f0;
const SLOT_DC_FN: u32 = 0x7100_00dc;
const LOG: u32 = 0x0300_0000;

/// The `typed_call!` addresses that go by address here: no family is named (the natives run
/// through their translations), so every one of them is listed; their direct branches run in
/// other tests.
const BY_ADDRESS: &[u32] = &[
    0x004e_e050, // dispatch: the default constructor
    0x004e_e1e0, // dispatch: the destructor
    0x004e_e2e0, // dispatch: the object release
    0x004e_e360, // dispatch: the list's deleting destructor
    0x004e_e390, // dispatch: the decal list
    0x004e_e4b0, // dispatch: the property's float
    0x004e_e4f0, // dispatch: the object removal
    0x004e_e5d0, // dispatch: the detach
    0x004e_e770, // dispatch: the node's clear
    0x004e_e810, // dispatch: the list node
    0x004e_e840, // dispatch: the list destructor
    0x004e_e8a0, // dispatch: the head removal
    0x0055_9450, // leaf: the word getters
    0x0068_15c0, // leaf
    0x0072_6070, // leaf
];
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// The world: the data pages, the vtable with its slots, and doubles whose list shapes are real.
fn world(e: &mut Engine) {
    for page in [0x011c_6000, 0x011c_7000, 0x011d_6000, 0x7000_0000, LOG] {
        e.map(page, 0x1000);
    }
    // The two node values are words the set-from-pointed-word double reads: give each a block.
    let skinned = e.mem.alloc(4);
    e.mem.set_u32(skinned, 0x1111);
    e.mem.set_u32(SKINNED_NODE_VALUE_ADDR, skinned);
    let default = e.mem.alloc(4);
    e.mem.set_u32(default, 0x2222);
    e.mem.set_u32(DEFAULT_NODE_VALUE, default);
    let mut slots = vec![0u32; 0x100 / 4];
    slots[SLOT_CHILD as usize / 4] = SLOT_CHILD_FN;
    slots[SLOT_F0 as usize / 4] = SLOT_F0_FN;
    slots[SLOT_DC as usize / 4] = SLOT_DC_FN;
    e.put_vtable(VTABLE, &slots);
    e.register(SLOT_CHILD_FN, |e, a| ret(e.mem.u32(a[0] + 0x60)));
    e.register(SLOT_F0_FN, |e, a| {
        let n = e.mem.u32(LOG);
        e.mem.set_u32(LOG + 4 + 4 * n, a[0]);
        e.mem.set_u32(LOG + 8 + 4 * n, a[1]);
        e.mem.set_u32(LOG, n + 2);
        Ret::default()
    });
    e.register(SLOT_DC_FN, |e, a| {
        e.mem.set_u32(LOG, a[1]);
        e.mem.set_u32(LOG + 4, a[2]);
        Ret::default()
    });
    e.register(NI_NODE_CONSTRUCT, |_, a| ret(a[0]));
    e.register(NI_NODE_DESTRUCT, |_, _| Ret::default());
    e.register(LIST_ADD, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(LOG, word);
        Ret::default()
    });
    e.register(LIST_REMOVE_ENTRY, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(LOG, word);
        Ret::default()
    });
    e.register(LIST_NODE_IS_EMPTY, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == 0))
    });
    e.register(POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(POINTER_DESTRUCT, |_, _| Ret::default());
    e.register(LIST_REMOVE, |_, _| Ret::default());
    // Away from LOG: the F0 slot's double keeps its counter there.
    e.register(LIST_CLEAR, |e, a| {
        e.mem.set_u32(LOG + 0x300, a[0]);
        Ret::default()
    });
    e.register(POINTER_ASSIGN_RAW, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(POINTER_ASSIGN, |e, a| {
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        ret(a[0])
    });
    e.register_double(ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register(FREE, |_, _| Ret::default());
    e.register_double(NI_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(NI_OPERATOR_DELETE, |_, _| Ret::default());
    e.register(NODE_IS_ACTIVE, |e, a| ret(e.mem.u32(a[0] + 0xa8)));
    e.register(SMALL_STRUCT_CONSTRUCT, |_, a| ret(a[0]));
    e.register(SET_FROM_STRUCT, |_, _| Ret::default());
    e.register(GET_PROPERTY, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(NODE_ATTACH_CHILD, |_, _| Ret::default());
    e.register(NODE_DETACH_CHILD, |_, _| Ret::default());
    e.register(OBJECT_CULL, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        e.mem.set_u32(LOG + 4, a[1]);
        Ret::default()
    });
    e.register(SET_FROM_POINTED_WORD, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        e.mem.set_u32(LOG + 4, e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(SKINNED_NODE_VALUE, |e, _| {
        ret(e.mem.u32(SKINNED_NODE_VALUE_ADDR))
    });
    e.register(NODE_CHILD_COUNT, |e, a| {
        ret(u32::from(e.mem.u16(a[0] + 0x64)))
    });
}

/// A decal node of 0xb4 bytes with the test vtable, an active flag and a child count.
fn node(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0xb4);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this + 0xa8, 1);
    e.mem.set_u16(this + 0x64, 2);
    this
}

/// The decal list of `this`: a head node whose item is `item` (0 for none) and whose next is a
/// chain of `following` extra nodes.
fn decal_list(e: &mut Engine, this: u32, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    e.mem.set_u32(this + 0xac, head);
    head
}

/// A decal object whose child node is at its +0x60.
fn decal_object(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, VTABLE);
    object
}

#[test]
fn decal_node_get_rtti() {
    Diff::new(entry!(0x004e_e0d0, dispatch::decal_node::get_rtti(u32) -> u32))
        .inputs(&[Input::Word])
        .setup(|_, case| vec![case.word(0)])
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn decal_node_default_node_value() {
    Diff::new(entry!(
        0x004e_e440,
        dispatch::decal_node::default_node_value() -> u32
    ))
    .inputs(&[Input::Of(&[0, 0x3333])])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(DEFAULT_NODE_VALUE, case.word(0));
        vec![]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_list_node_construct() {
    Diff::new(entry!(
        0x004e_e810,
        dispatch::decal_node::list_node_construct(Ptr) -> Ptr
    ))
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        world(e);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, 0xdead);
        e.mem.set_u32(node + 4, 0xbeef);
        vec![node]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_construct() {
    Diff::new(entry!(0x004e_e050, dispatch::decal_node::construct(u32) -> u32))
        .translation_calls_plainly(&[0x004e_e390])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(0x011c_7d20, 0);
            let this = node(e);
            e.mem.set_u32(0x0300_0100, case.word(0));
            vec![this]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn decal_node_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x004e_e0e0,
        dispatch::decal_node::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x004e_e1e0, 0x004e_e2e0, 0x004e_e8a0, 0x004e_e360])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        decal_list(e, this, &[]);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_construct_from() {
    Diff::new(entry!(
        0x004e_e120,
        dispatch::decal_node::construct_from(u32, u32, u8) -> u32
    ))
    .translation_calls_plainly(&[0x004e_e390])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let source = e.mem.alloc(0x100);
        e.mem.set_u32(source, VTABLE);
        e.mem.set_u32(source + 0x10, 0x5000);
        vec![this, source, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_destructor() {
    Diff::new(entry!(0x004e_e1e0, dispatch::decal_node::destructor(u32)))
        .translation_calls_plainly(&[0x004e_e2e0, 0x004e_e8a0, 0x004e_e360])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let this = node(e);
            let count = case.word(0);
            let items: Vec<u32> = (0..count).map(|i| e.mem.alloc(4) + i).collect();
            if count > 0 {
                decal_list(e, this, &items);
            }
            vec![this]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn decal_node_release_object() {
    Diff::new(entry!(
        0x004e_e2e0,
        dispatch::decal_node::release_object(u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(RELEASED_COUNT, 7);
        vec![case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_free_list() {
    Diff::new(entry!(
        0x004e_e360,
        dispatch::decal_node::free_list(Ptr, u32) -> Ptr
    ))
    .translation_calls_plainly(&[0x004e_e840])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let list = e.mem.alloc(8);
        vec![list, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_make_decal_list() {
    Diff::new(entry!(
        0x004e_e390,
        dispatch::decal_node::make_decal_list(u32)
    ))
    .translation_calls_plainly(&[0x004e_e810])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        e.mem.set_u8(this + 0xb0, case.word(0) as u8);
        e.mem.set_u32(0x0300_0100, case.word(1));
        // The allocator fails on the second case.
        let fails = case.word(1) != 0;
        e.register_double(ALLOCATE, move |e, a| {
            ret(if fails { 0 } else { e.mem.alloc(a[0]) })
        });
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_attach_child() {
    Diff::new(entry!(
        0x004e_e450,
        dispatch::decal_node::attach_child(u32, u32, u8)
    ))
    .translation_calls_plainly(&[0x004e_e4b0])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let child = e.mem.alloc(0x80);
        e.mem.set_u32(child, VTABLE);
        e.mem.set_u32(child + 0x60, 0x4000);
        // The child node has a property of type 3 or not; the float is written at its +0x5c.
        let has_property = case.word(0) != 0;
        let property = e.mem.alloc(0x100);
        e.register_double(GET_PROPERTY, move |_, _| {
            ret(if has_property { property } else { 0 })
        });
        vec![this, child, case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_set_property_float() {
    Diff::new(entry!(
        0x004e_e4b0,
        dispatch::decal_node::set_property_float(u32, f32)
    ))
    .inputs(&[Input::Of(&[0x7f80_0001, 0x3f80_0000, 0xffc0_0001])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x60);
        for i in 0..0x18u32 {
            e.mem.set_u32(this + 4 * i, 0xaaaa_aaaa);
        }
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_attach_child_ov2() {
    Diff::new(entry!(
        0x004e_e4d0,
        dispatch::decal_node::attach_child_ov2(u32, u32, u8)
    ))
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let child = e.mem.alloc(0x10);
        vec![this, child, case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_remove_object() {
    Diff::new(entry!(
        0x004e_e4f0,
        dispatch::decal_node::remove_object(u32, u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let list = decal_list(e, this, &[]);
        e.mem.set_u32(list, 0x9000);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_detach_object() {
    Diff::new(entry!(
        0x004e_e5d0,
        dispatch::decal_node::detach_object(u32, u32, u32)
    ))
    .translation_calls_plainly(&[0x004e_e4f0])
    .inputs(&[Input::Word, Input::Word])
    .setup(|e, _case| {
        world(e);
        let this = node(e);
        let list = decal_list(e, this, &[]);
        e.mem.set_u32(list, 0x9000);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, VTABLE);
        e.mem.set_u32(object + 0x60, 0x4000);
        let holder = e.mem.alloc(8);
        vec![this, object, holder]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_detach_with_holder() {
    Diff::new(entry!(
        0x004e_e560,
        dispatch::decal_node::detach_with_holder(u32, u32)
    ))
    .translation_calls_plainly(&[0x004e_e5d0])
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        world(e);
        let this = node(e);
        let list = decal_list(e, this, &[]);
        e.mem.set_u32(list, 0x9000);
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object, VTABLE);
        e.mem.set_u32(object + 0x60, 0x4000);
        vec![this, object]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_on_visible() {
    Diff::new(entry!(
        0x004e_e610,
        dispatch::decal_node::on_visible(u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let count = case.word(0);
        let objects: Vec<u32> = (0..count).map(|_| decal_object(e)).collect();
        if count > 0 {
            decal_list(e, this, &objects);
        }
        e.mem.set_u32(this + 0xa8, u32::from(case.word(1) != 0));
        vec![this, case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_create_clone() {
    Diff::new(entry!(
        0x004e_e6f0,
        dispatch::decal_node::create_clone(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x004e_e050, 0x004e_e390])
    .inputs(&[Input::Word, Input::Flag])
    .setup(|e, case| {
        world(e);
        let fails = case.word(1) != 0;
        e.register_double(NI_OPERATOR_NEW, move |e, a| {
            ret(if fails { 0 } else { e.mem.alloc(a[0]) })
        });
        vec![0x1234, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_clear_and_detach() {
    Diff::new(entry!(
        0x004e_e770,
        dispatch::decal_node::clear_and_detach(u32)
    ))
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        world(e);
        let this = node(e);
        let child_count = case.word(0);
        e.mem.set_u16(this + 0x64, child_count as u16);
        if child_count > 0 {
            decal_list(e, this, &[0x9000]);
        }
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn decal_node_clear_all_nodes() {
    Diff::new(entry!(0x004e_e7d0, dispatch::decal_node::clear_all_nodes()))
        .translation_calls_plainly(&[0x004e_e770])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let shape = case.word(0);
            if shape != 0 {
                let first = e.mem.alloc(8);
                e.mem.set_u32(DECAL_NODE_LIST, first);
                let item = node(e);
                e.mem.set_u32(first, if shape == 2 { item } else { 0 });
                let second = e.mem.alloc(8);
                e.mem.set_u32(first + 4, second);
                let other = node(e);
                let third = e.mem.alloc(8);
                e.mem.set_u32(second, other);
                e.mem.set_u32(second + 4, third);
                e.mem.set_u32(third, 0);
                e.mem.set_u32(third + 4, 0);
            }
            vec![]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn decal_node_remove_head() {
    Diff::new(entry!(0x004e_e8a0, dispatch::decal_node::remove_head(Ptr)))
        .translation_calls_plainly(&[0x004e_e360])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let head = e.mem.alloc(8);
            e.mem.set_u32(head, 0x1000);
            match case.word(0) {
                0 => {}
                1 => {
                    let second = e.mem.alloc(8);
                    e.mem.set_u32(head + 4, second);
                    e.mem.set_u32(second, 0x2000);
                }
                _ => {
                    let second = e.mem.alloc(8);
                    e.mem.set_u32(head + 4, second);
                    e.mem.set_u32(second, 0x2000);
                    let third = e.mem.alloc(8);
                    e.mem.set_u32(second + 4, third);
                    e.mem.set_u32(third, 0x3000);
                }
            }
            vec![head]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn decal_node_destroy_list() {
    Diff::new(entry!(0x004e_e840, dispatch::decal_node::destroy_list(Ptr)))
        .inputs(&[Input::Word])
        .setup(|e, _case| {
            world(e);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 0x1000);
            vec![list]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}
