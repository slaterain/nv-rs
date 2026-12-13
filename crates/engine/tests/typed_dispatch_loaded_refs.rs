//! The differential tests of the dispatch family's `BGSLoadedReferenceCollection` functions
//! (`engine_typed::dispatch::loaded_refs`) against their translations.
//!
//! The world: the data pages (the one collection at 011c95c8, the radiation map's form, the time
//! stamp's source), references and forms with a vtable whose slots answer the case's words, maps
//! whose operations are doubles over real bucket words, and stand-ins for the allocators, the
//! map clear, the scope guards and the inventory walk. The native functions are reached through
//! `typed_call!` by their translations here, so the tests list them as plain callees instead of
//! naming the dispatch family.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch;

const COLLECTION_INSTANCE: u32 = 0x011c_95c8;
const FORM_FOR_RADIATION_MAP: u32 = 0x011c_a264;
const TIME_STAMP_SOURCE: u32 = 0x011f_6394;

const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const TABLE_ALLOCATE: u32 = 0x00aa_1070;
const TABLE_FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x0040_3d30;
const GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const GUARD_DESTRUCT: u32 = 0x0040_4ee0;
const MAP_CLEAR: u32 = 0x0043_8af0;
const MAP_LOOKUP: u32 = 0x0085_3130;
const MAP_SET_AT: u32 = 0x0084_4700;
const MAP_REMOVE_AT: u32 = 0x0040_5430;
const GET_TIME_STAMP: u32 = 0x0082_5c00;
const GET_FORM_TYPE: u32 = 0x0040_1170;
const CONTAINER_CAN_HOLD_TYPE: u32 = 0x0048_1f30;
const GET_EXTRA_DATA_LIST: u32 = 0x005d_43c0;
const GET_EXTRA_DATA: u32 = 0x0041_0220;
const GET_CONTAINER_CHANGES: u32 = 0x0041_8520;
const REFERENCE_PREDICATE: u32 = 0x0056_8e50;
const ITEM_CHANGE_CONSTRUCT: u32 = 0x0076_b630;
const ITEM_CHANGE_RELEASE: u32 = 0x004b_c5f0;
const NEXT_INVENTORY_ITEM: u32 = 0x004d_4830;
const OFFSET_0X18: u32 = 0x0050_0940;
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_NEXT_ITEM: u32 = 0x006b_7f20;
const REFERENCE_FLAG_2000000: u32 = 0x0040_1210;
const CONTAINER_CAN_ACTIVATE: u32 = 0x0051_6cd0;

const VTABLE: u32 = 0x7000_0000;
const SLOT_160_FN: u32 = 0x7100_0160;
const SLOT_94_FN: u32 = 0x7100_0094;
const SLOT_22C_FN: u32 = 0x7100_022c;
const LOG: u32 = 0x0300_0000;

/// The `typed_call!` addresses that go by address here: no family is named (the natives run
/// through their translations), so every one of them is listed; their direct branches run in
/// other tests.
const BY_ADDRESS: &[u32] = &[
    0x0052_6b00, // dispatch: a map's constructor
    0x0052_6b70, // dispatch: a map's destructor
    0x0052_6bd0, // dispatch: a map's add
    0x0052_6c40, // dispatch: a map's remove
    0x0052_6c90, // dispatch: the collection's constructor
    0x0052_6d50, // dispatch: the collection's destructor
    0x0052_6ef0, // dispatch: the collection's deleting destructor
    0x0052_7080, // dispatch: the extra data lookup
    0x0052_7270, // dispatch: the item change's init
    0x0052_7350, // dispatch: the iterator's reset
    0x0052_7740, // dispatch: the inventory clear
    0x0052_7770, // dispatch: a NiTMap's constructor
    0x0052_7840, // dispatch: a NiTMap's destructor body
    0x0052_77d0, // dispatch: a NiTMapBase's constructor
    0x0052_78a0, // dispatch: a NiTMapBase's destructor body
    0x0084_e3a0, // leaf: the form id
    0x0044_ddc0, // leaf: the form's type
    0x0072_6070, // leaf: the next link
    0x007a_f430, // leaf: the base form
    0x0044_0da0, // leaf: the form's flag
    0x0044_0d80, // leaf: another flag
];
fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn world(e: &mut Engine) {
    for page in [
        0x011c_9000,
        0x011c_a000,
        0x011f_6000,
        0x0102_c000,
        LOG,
        VTABLE,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(FORM_FOR_RADIATION_MAP, 0x5000);
    e.mem.set_u32(TIME_STAMP_SOURCE, 0);
    let mut slots = vec![0u32; 0x230 / 4];
    slots[0x160 / 4] = SLOT_160_FN;
    slots[0x94 / 4] = SLOT_94_FN;
    slots[0x22c / 4] = SLOT_22C_FN;
    e.put_vtable(VTABLE, &slots);
    e.register(SLOT_160_FN, |_, _| ret(0));
    e.register(SLOT_94_FN, |_, _| ret(0));
    e.register(SLOT_22C_FN, |_, _| ret(0));
    e.register_double(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register(OPERATOR_DELETE, |_, _| Ret::default());
    e.register_double(TABLE_ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
    e.register(TABLE_FREE, |_, _| Ret::default());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1] as u8);
        }
        Ret::default()
    });
    e.register(GUARD_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0x6000);
        Ret::default()
    });
    e.register(GUARD_DESTRUCT, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        Ret::default()
    });
    e.register(MAP_CLEAR, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        Ret::default()
    });
    e.register(MAP_LOOKUP, |e, a| {
        let found = e.mem.u32(0x0300_0010);
        if found != 0 {
            e.mem.set_u32(a[2], e.mem.u32(0x0300_0014));
        }
        ret(found)
    });
    e.register(MAP_SET_AT, |e, a| {
        let n = e.mem.u32(0x0300_0020);
        e.mem.set_u32(0x0300_0100 + 8 * n, a[1]);
        e.mem.set_u32(0x0300_0104 + 8 * n, a[2]);
        e.mem.set_u32(0x0300_0020, n + 1);
        Ret::default()
    });
    e.register(MAP_REMOVE_AT, |e, a| {
        let n = e.mem.u32(0x0300_0020);
        e.mem.set_u32(0x0300_0100 + 8 * n, a[1]);
        e.mem.set_u32(0x0300_0020, n + 1);
        ret(e.mem.u32(0x0300_0010))
    });
    e.register(GET_TIME_STAMP, |e, a| {
        let t = e.mem.u32(0x0300_0030);
        e.mem.set_u32(0x0300_0030, t + 1);
        ret(0x100 + t + a[0])
    });
    e.register(GET_FORM_TYPE, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register(CONTAINER_CAN_HOLD_TYPE, |e, a| {
        ret(e.mem.u32(0x0300_0040) & a[0])
    });
    e.register(GET_EXTRA_DATA_LIST, |_, a| ret(a[0] + 0x200));
    e.register(GET_EXTRA_DATA, |e, a| ret(e.mem.u32(a[0]) ^ a[1]));
    e.register(GET_CONTAINER_CHANGES, |e, a| ret(e.mem.u32(a[0])));
    e.register(REFERENCE_PREDICATE, |e, a| ret(e.mem.u32(a[0] + 0x40)));
    e.register(ITEM_CHANGE_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xabc);
        Ret::default()
    });
    e.register(ITEM_CHANGE_RELEASE, |e, a| {
        e.mem.set_u32(LOG, a[0]);
        Ret::default()
    });
    // Two inventory entries the walk hands out: their next word set and a form at +8.
    let inventory = e.mem.alloc(0x20);
    for i in 0..2u32 {
        let form = object(e, 0x20, 0);
        e.mem.set_u32(inventory + 0x10 * i + 4, 0x1234);
        e.mem.set_u32(inventory + 0x10 * i + 8, form);
    }
    e.mem.set_u32(0x0300_0058, inventory);
    e.register(NEXT_INVENTORY_ITEM, |e, a| {
        // The entry slot takes the next inventory entry, the walk ends after the list.
        let at = e.mem.u32(0x0300_0050);
        let list = e.mem.u32(0x0300_0054);
        if at >= list {
            return ret(0);
        }
        let inventory = e.mem.u32(0x0300_0058);
        e.mem.set_u32(0x0300_0050, at + 1);
        e.mem.set_u32(a[2], inventory + 0x10 * at);
        ret(1)
    });
    e.register(OFFSET_0X18, |_, a| ret(a[0] + 0x18));
    e.register(MAP_FIRST_POSITION, |e, a| ret(e.mem.u32(a[0])));
    // A bucket entry always holds a reference: a node without one is skipped, as a real map's
    // bucket chain has none.
    e.register(MAP_NEXT_ITEM, |e, a| {
        let mut position = e.mem.u32(a[1]);
        while position != 0 && e.mem.u32(position + 4) == 0 {
            position = e.mem.u32(position + 8);
        }
        if position != 0 {
            e.mem.set_u32(a[2], e.mem.u32(position));
            e.mem.set_u32(a[3], e.mem.u32(position + 4));
            e.mem.set_u32(a[1], e.mem.u32(position + 8));
        } else {
            e.mem.set_u32(a[1], 0);
        }
        Ret::default()
    });
    e.register(REFERENCE_FLAG_2000000, |e, a| {
        ret(e.mem.u32(a[0] + 8) & 0x0200_0000)
    });
    e.register(CONTAINER_CAN_ACTIVATE, |e, a| {
        e.mem.set_u32(LOG + 0x10, a[2]);
        ret(u32::from(e.mem.u32(0x0300_0060) != 0))
    });
}

/// A reference or form of 0x240 bytes with the test vtable, a type byte and flags.
fn object(e: &mut Engine, kind: u32, flags: u32) -> u32 {
    let o = e.mem.alloc(0x240);
    e.mem.set_u32(o, VTABLE);
    e.mem.set_u8(o + 4, kind as u8);
    e.mem.set_u32(o + 8, flags);
    o
}

/// A map of 0x18 bytes whose first position is a chain of `items` (key, value) nodes.
fn map(e: &mut Engine, items: &[(u32, u32)]) -> u32 {
    // The first word is the walk's position: a node chain, or 0 for an empty map.
    let m = e.mem.alloc(0x18);
    if !items.is_empty() {
        let mut nodes = Vec::new();
        for (key, value) in items {
            let n = e.mem.alloc(12);
            e.mem.set_u32(n, *key);
            e.mem.set_u32(n + 4, *value);
            nodes.push(n);
        }
        for i in 0..nodes.len() - 1 {
            e.mem.set_u32(nodes[i] + 8, nodes[i + 1]);
        }
        e.mem.set_u32(m, nodes[0]);
    }
    m
}

/// A collection of eight maps, each with the case's items in it.
fn collection(e: &mut Engine, items: &[(u32, u32)]) -> u32 {
    let c = e.mem.alloc(0xc0);
    for i in 0..8u32 {
        let m = map(e, if i == 0 { items } else { &[] });
        e.mem.set_u32(c + 0x18 * i, m);
    }
    c
}

#[test]
fn loaded_refs_map_construct() {
    Diff::new(entry!(0x0052_6b00, dispatch::loaded_refs::map_construct(u32) -> u32))
        .translation_calls_plainly(&[0x0052_7770])
        .inputs(&[Input::Flag])
        .setup(|e, _| {
            world(e);
            let this = e.mem.alloc(0x18);
            vec![this]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn loaded_refs_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0052_6b40,
        dispatch::loaded_refs::map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_6b70])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this, 0x1111);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_map_destruct() {
    Diff::new(entry!(
        0x0052_6b70,
        dispatch::loaded_refs::map_destruct(u32)
    ))
    .translation_calls_plainly(&[0x0052_7840])
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x4000);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_map_add() {
    Diff::new(entry!(
        0x0052_6bd0,
        dispatch::loaded_refs::map_add(u32, u32) -> bool
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(0x0300_0010, case.word(0));
        e.mem.set_u32(0x0300_0014, 0x7777);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x10, 3);
        let reference = object(e, 0x20, 0);
        e.mem.set_u32(reference + 0xc, 0x1234);
        vec![this, reference]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_map_remove() {
    Diff::new(entry!(
        0x0052_6c40,
        dispatch::loaded_refs::map_remove(u32, u32) -> bool
    ))
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        e.mem.set_u32(0x0300_0010, case.word(0));
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0x10, 3);
        let reference = object(e, 0x20, 0);
        e.mem.set_u32(reference + 0xc, 0x1234);
        vec![this, reference]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_construct() {
    Diff::new(entry!(
        0x0052_6c90,
        dispatch::loaded_refs::collection_construct(u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_6b00, 0x0052_7770])
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0xc0);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_destruct() {
    Diff::new(entry!(
        0x0052_6d50,
        dispatch::loaded_refs::collection_destruct(u32)
    ))
    .translation_calls_plainly(&[0x0052_6b70])
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0xc0);
        for i in 0..8u32 {
            e.mem.set_u32(this + 0x18 * i + 8, 0x4000 + i);
        }
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_new() {
    Diff::new(entry!(0x0052_6e10, dispatch::loaded_refs::collection_new()))
        .translation_calls_plainly(&[0x0052_6c90])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let fails = case.word(0) != 0;
            e.register_double(OPERATOR_NEW, move |e, a| {
                ret(if fails { 0 } else { e.mem.alloc(a[0]) })
            });
            vec![]
        })
        .goes_by_address(BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn loaded_refs_collection_delete() {
    Diff::new(entry!(
        0x0052_6eb0,
        dispatch::loaded_refs::collection_delete()
    ))
    .translation_calls_plainly(&[0x0052_6ef0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let c = collection(e, &[]);
        e.mem
            .set_u32(COLLECTION_INSTANCE, if case.word(0) != 0 { c } else { 0 });
        vec![]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0052_6ef0,
        dispatch::loaded_refs::collection_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_6d50])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0xc0);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_map_of_type() {
    Diff::new(entry!(
        0x0052_71b0,
        dispatch::loaded_refs::map_of_type(u32, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0x27, 0x28, 0x29, 0x2a])])
    .setup(|e, case| {
        world(e);
        let this = collection(e, &[]);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_extra_data_lookup() {
    Diff::new(entry!(
        0x0052_7080,
        dispatch::loaded_refs::extra_data_lookup(u32, u8) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 0x5d]), Input::Of(&[0x10, 0x20])])
    .setup(|e, case| {
        world(e);
        let reference = e.mem.alloc(0x240);
        e.mem.set_u32(reference + 0x200, case.word(0));
        vec![reference, case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_add() {
    Diff::new(entry!(
        0x0052_6f20,
        dispatch::loaded_refs::collection_add(u32, u32)
    ))
    .translation_calls_plainly(&[0x0052_6bd0, 0x0052_7080, 0x0052_71b0])
    .inputs(&[Input::Of(&[0x1b, 0x28, 0x29, 0x2a, 0x2b, 0x51, 0x1c, 0x20])])
    .setup(|e, case| {
        world(e);
        let this = collection(e, &[]);
        e.mem.set_u32(0x0300_0040, 1);
        let reference = object(e, case.word(0), 0);
        let form = object(e, case.word(0), 0);
        e.mem.set_u32(reference + 0x20, form);
        // The radiation map's form on the odd cases.
        if case.word(0) & 1 != 0 {
            e.mem.set_u32(FORM_FOR_RADIATION_MAP, form);
        }
        vec![this, reference]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_collection_remove() {
    Diff::new(entry!(
        0x0052_70b0,
        dispatch::loaded_refs::collection_remove(u32, u32)
    ))
    .translation_calls_plainly(&[0x0052_6c40, 0x0052_71b0])
    .inputs(&[Input::Of(&[0x1b, 0x28, 0x29, 0x2a, 0x2b, 0x51, 0x1c, 0x20])])
    .setup(|e, case| {
        world(e);
        let this = collection(e, &[]);
        e.mem.set_u32(0x0300_0040, 1);
        let reference = object(e, case.word(0), 0);
        let form = object(e, case.word(0), 0);
        e.mem.set_u32(reference + 0x20, form);
        vec![this, reference]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_iterator_new() {
    Diff::new(entry!(
        0x0052_71f0,
        dispatch::loaded_refs::iterator_new(u32, u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_7270, 0x0052_7350])
    .inputs(&[Input::Of(&[0x28, 0x29, 0x20]), Input::Word])
    .setup(|e, case| {
        world(e);
        let c = collection(e, &[]);
        e.mem.set_u32(COLLECTION_INSTANCE, c);
        let this = e.mem.alloc(0x38);
        vec![this, case.word(0), case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_item_change_init() {
    Diff::new(entry!(
        0x0052_7270,
        dispatch::loaded_refs::item_change_init(u32) -> u32
    ))
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x18);
        for i in 0..6u32 {
            e.mem.set_u32(this + 4 * i, 0xdead);
        }
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_item_change_cleanup() {
    Diff::new(entry!(
        0x0052_72b0,
        dispatch::loaded_refs::item_change_cleanup(u32)
    ))
    .inputs(&[Input::Word])
    .setup(|e, _case| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this, 0x1234);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_iterator_new_for_form() {
    Diff::new(entry!(
        0x0052_72d0,
        dispatch::loaded_refs::iterator_new_for_form(u32, u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_7270, 0x0052_7350])
    .inputs(&[Input::Of(&[0x28, 0x20]), Input::Word])
    .setup(|e, case| {
        world(e);
        let c = collection(e, &[]);
        e.mem.set_u32(COLLECTION_INSTANCE, c);
        let this = e.mem.alloc(0x38);
        let form = object(e, case.word(0), 0);
        vec![this, form, case.word(1)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_iterator_reset() {
    Diff::new(entry!(
        0x0052_7350,
        dispatch::loaded_refs::iterator_reset(u32)
    ))
    .translation_calls_plainly(&[0x0052_71b0])
    .inputs(&[Input::Of(&[0x28, 0x29, 0x20]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let c = collection(e, &[]);
        e.mem.set_u32(COLLECTION_INSTANCE, c);
        let this = e.mem.alloc(0x38);
        e.mem.set_u32(this, case.word(0));
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_inventory_clear() {
    Diff::new(entry!(
        0x0052_7740,
        dispatch::loaded_refs::inventory_clear(u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x18);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_construct() {
    Diff::new(entry!(
        0x0052_7770,
        dispatch::loaded_refs::ni_t_map_construct(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_77d0])
    .inputs(&[Input::Of(&[0, 1, 0x25])])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0052_77a0,
        dispatch::loaded_refs::ni_t_map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_7840])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x4000);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_base_construct() {
    Diff::new(entry!(
        0x0052_77d0,
        dispatch::loaded_refs::ni_t_map_base_construct(u32, u32) -> u32
    ))
    .inputs(&[Input::Of(&[0, 1, 0x25])])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_destruct() {
    Diff::new(entry!(
        0x0052_7840,
        dispatch::loaded_refs::ni_t_map_destruct(u32)
    ))
    .translation_calls_plainly(&[0x0052_78a0])
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x4000);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_base_destruct() {
    Diff::new(entry!(
        0x0052_78a0,
        dispatch::loaded_refs::ni_t_map_base_destruct(u32)
    ))
    .inputs(&[Input::Flag])
    .setup(|e, _| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x4000);
        vec![this]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_ni_t_map_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0052_78d0,
        dispatch::loaded_refs::ni_t_map_base_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .translation_calls_plainly(&[0x0052_78a0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 8, 0x4000);
        vec![this, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn loaded_refs_iterator_next() {
    Diff::new(entry!(
        0x0052_73c0,
        dispatch::loaded_refs::iterator_next(u32, u32, u32, u32, u32) -> bool
    ))
    .translation_calls_plainly(&[0x0052_7740])
    .inputs(&[
        // The flags are 0: with others the world's map chain runs out into a null reference.
        Input::Of(&[0]),
        Input::Of(&[0, 1, 2]), // the map to walk
        Input::Flag,           // whether the container holds a list
        Input::Of(&[0]),       // the out reference
        Input::Of(&[0]),       // the out item
    ])
    .setup(|e, case| {
        world(e);
        // The two out parameters the walk writes.
        e.map(0xa000, 0x2000);
        // Two references of type 0x20 in the items map, and one container of type 0x1b in the
        // actors map that holds an inventory.
        let first = object(e, 0x20, 0);
        let second = object(e, 0x20, 0);
        let container = object(e, 0x1b, 0);
        for reference in [first, second, container] {
            let form = object(e, 0x20, 0);
            e.mem.set_u32(reference + 0x20, form);
        }
        let this = collection(e, &[(0x11, first), (0x22, second)]);
        // The actors map holds the container, whose extra data has changes.
        let actors_map = e.mem.u32(this + 0x78);
        let node = e.mem.alloc(12);
        e.mem.set_u32(node, 0x33);
        e.mem.set_u32(node + 4, container);
        e.mem.set_u32(actors_map, node);
        let list = e.mem.alloc(4);
        e.mem
            .set_u32(list, if case.word(2) != 0 { 0x4000 } else { 0 });
        e.mem.set_u32(container + 0x200, list);
        // Two inventory entries.
        e.mem.set_u32(0x0300_0054, 2);
        let iter = e.mem.alloc(0x38);
        e.mem.set_u32(iter, 0x20);
        let (map, stage) = match case.word(1) {
            0 => (e.mem.u32(this + 0x18), 0),
            1 => (actors_map, 1),
            _ => (e.mem.u32(this + 0x60), 1),
        };
        e.mem.set_u32(iter + 0xc, map);
        e.mem.set_u8(iter + 0x34, stage);
        e.mem.set_u32(iter + 0x18, e.mem.u32(map));
        vec![this, iter, 0xa000, 0xa100, case.word(0)]
    })
    .goes_by_address(BY_ADDRESS)
    .run()
    .assert_same();
}
