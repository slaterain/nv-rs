//! The differential tests of the quest and helper functions typed from
//! `engine-fallout-script`'s `run_0060bef0.rs` (`0060bef0` to `0060cad0`): each native function
//! against its translation on the same memory and call words, comparing the result, the calls and
//! the memory after.
//!
//! The doubles: the `NiPointer` helpers, the iterator helpers of the copy and fill templates, the
//! `TESQuest` bases' constructors and destructors, the quest lists' helpers, the misc-stat and HUD
//! calls, and the vtable slots of the quest and of its list items. The quest, its vtable and its
//! lists are built in each setup; nothing comes from the game's files.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::types::NiTArray;
use engine_typed::scripts::{self, quest};

/// The vtable slots' doubles: the quest's `AddChange` (slot 0x48) and a list item's destructor
/// (slot 0).
const ADD_CHANGE: u32 = 0x00ff_0000;
const DELETE_ITEM: u32 = 0x00ff_0010;
const ADD_CHANGE_SLOT: u32 = 0x48;
/// `TESQuest::data`.
const DATA: u32 = 0x3c;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// A double that removes the head of a list whose nodes are `[item, next]`.
fn remove_head(e: &mut Engine, a: &[u32]) -> Ret {
    let list = a[0];
    let next = e.mem.u32(list + 4);
    if next != 0 {
        let item = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(list, item);
        e.mem.set_u32(list + 4, after);
    } else {
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
    }
    ret(0)
}

/// The `NiPointer` helpers' doubles: they act on memory as the exe's bodies do (without reference
/// counts), and the array allocator takes its block from the heap.
fn ni_world(e: &mut Engine) {
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x00ec_658f, |_, _| ret(0));
    e.register(0x0063_1820, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    e.register(0x004b_0460, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) == e.mem.u32(a[1])))
    });
    e.register(0x006e_5cc0, |e, a| {
        let value = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], value);
        ret(a[0])
    });
    e.register(0x0045_cec0, |_, _| ret(0));
    e.register(0x005e_0ba0, |e, a| {
        let block = e.mem.alloc(a[0].wrapping_mul(4));
        for i in 0..a[0] {
            e.mem.set_u32(block + i.wrapping_mul(4), 0xdead);
        }
        ret(block)
    });
    e.register(0x004b_0220, |_, _| ret(0));
}

/// A quest with a vtable (slot 0 the item destructor, slot 0x48 the change flag), its data at
/// `+0x3c`, and doubles for every callee of the quest functions.
fn quest_world(e: &mut Engine) -> u32 {
    let vtable = e.mem.alloc(0x200);
    let quest = e.mem.alloc(0x80);
    e.mem.set_u32(quest, vtable);
    e.mem.set_u32(vtable, DELETE_ITEM);
    e.mem.set_u32(vtable + ADD_CHANGE_SLOT, ADD_CHANGE);
    // The constructor stores the exe's own TESQuest vtable, and the enable setter calls its slot
    // 0x48: map that table with the change double in every slot.
    e.put_vtable(0x0104_ac44, &[ADD_CHANGE; 0x20]);
    for callee in [
        0x0048_3370u32, // TESForm constructor
        0x0048_cc50,    // TESScriptableForm constructor
        0x0040_2c20,    // TESIcon constructor
        0x0040_2d00,    // TESFullName constructor
        0x0096_a2d0,    // list constructor
        0x0068_0890,    // condition list constructor
        0x0040_37b0,    // string constructor
        0x0040_37d0,    // string destructor
        0x0068_08b0,    // condition list destructor
        0x0046_ffb0,    // list destructor
        0x0059_1300,    // TESFullName destructor
        0x0040_2c40,    // TESIcon destructor
        0x0048_3630,    // TESForm destructor
        0x0060_f260,    // stage destructor body
        0x0040_1030,    // free
        0x0068_0fe0,    // condition list clear
        0x0041_af70,    // script locals' deleting destructor
        0x004d_5c60,    // misc stat increment
        0x0077_a480,    // show quest name
        0x004d_5e10,    // misc stat mod
        0x005e_c5d0,    // quest target set state
    ] {
        e.register(callee, |_, _| ret(0));
    }
    e.register(ADD_CHANGE, |_, _| ret(0));
    e.register(DELETE_ITEM, |_, _| ret(0));
    e.register(0x005a_8080, |_, a| ret(a[0].wrapping_add(DATA)));
    e.register(0x004f_15a0, |e, a| {
        e.mem.set_u8(a[0] + 4, u8::try_from(a[1] & 0xff).unwrap());
        ret(a[0])
    });
    e.register(0x005f_5760, |_, a| ret(a[0].wrapping_add(0x54)));
    e.register(0x005d_43c0, |_, a| ret(a[0].wrapping_add(0x44)));
    e.register(0x0063_f7b0, remove_head);
    quest
}

/// A list of `items` at `at`: the list object is its head node `[item, next]`, the others are
/// allocated nodes after it.
fn list_at(e: &mut Engine, at: u32, items: &[u32]) {
    let mut next = 0;
    for item in items.iter().skip(1).rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    match items.first() {
        Some(first) => {
            e.mem.set_u32(at, *first);
            e.mem.set_u32(at + 4, next);
        }
        None => {
            e.mem.set_u32(at, 0);
            e.mem.set_u32(at + 4, 0);
        }
    }
}

/// A list item whose vtable slot 0 is the destructor double.
fn item(e: &mut Engine, vtable: u32) -> u32 {
    let item = e.mem.alloc(8);
    e.mem.set_u32(item, vtable);
    item
}

// ---- Thunks and small templates ---------------------------------------------------------------

#[test]
fn scripts_quest_thunks() {
    Diff::new(entry!(0x0060_c440, quest::fn_0060c440(Ptr<_>, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_1370, |_, a| ret(a[0].wrapping_add(a[1])));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c450, quest::fn_0060c450(Ptr<_>, u32) -> u16))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8da0, |_, a| ret(a[0] ^ a[1]));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c460, quest::fn_0060c460(Ptr<_>, u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8e80, |_, _| ret(0));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c470, quest::fn_0060c470(Ptr<_>, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8e00, |_, _| ret(0));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c480, quest::fn_0060c480(Ptr<_>, u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8e80, |_, _| ret(0));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c490, quest::fn_0060c490(Ptr<_>, u32) -> u16))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8da0, |_, a| ret(a[0] ^ a[1]));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c4a0, quest::fn_0060c4a0(Ptr<_>, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(0x0060_8e00, |_, _| ret(0));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The copy template and its step: `(last - first) >> 2` words moved to `destination`.
#[test]
fn scripts_quest_copy_templates() {
    Diff::new(entry!(0x0060_c3c0, quest::fn_0060c3c0(u32, u32, u32, u32, u32, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0x100, 0x108, 0x110, 0x0, 0x104, 0x200]),
            Input::Of(&[0x100, 0x0, 0x10c, 0x104, 0x200]),
            Input::Of(&[0x200, 0x300]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            e.register(0x00ec_7ce3, |_, _| ret(0));
            vec![
                case.word(0),
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
                case.word(5),
            ]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c290, quest::fn_0060c290(u32, u32, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0x1000, 0x1008, 0x1004, 0x0]),
            Input::Of(&[0x100c, 0x1000, 0x0]),
            Input::Of(&[0x2010, 0x2000]),
        ])
        .setup(|e, case| {
            e.register(0x00ec_7ce3, |_, _| ret(0));
            vec![case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

/// The fill template and its two entries.
#[test]
fn scripts_quest_fill_templates() {
    Diff::new(entry!(0x0060_c410, quest::fn_0060c410(u32, u32, u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0x3f80_0000, 0x7f80_0001, 0xff80_0001, 0x7fc1_2345]),
        ])
        .setup(|e, case| {
            let out = e.mem.alloc(0x20);
            let value = e.mem.alloc(4);
            e.mem.set_u32(value, case.word(1));
            vec![out, case.word(0), value, 0]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_c380,
        quest::fn_0060c380(u32, u32, u32, u32, u32)
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0x3f80_0000, 0x7f80_0001, 0xff80_0001]),
    ])
    .setup(|e, case| {
        e.register(0x0065_fe40, |e, a| ret(e.mem.u32(a[0])));
        let out = e.mem.alloc(0x20);
        let value = e.mem.alloc(4);
        e.mem.set_u32(value, case.word(1));
        vec![out, case.word(0), value, 0, 0]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0060_c2e0, quest::fn_0060c2e0(u32, u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0x3f80_0000, 0x7f80_0001, 0xff80_0001]),
        ])
        .setup(|e, case| {
            e.register(0x0065_fe40, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x0065_fd70, |_, a| ret(a[0]));
            let out = e.mem.alloc(0x20);
            let value = e.mem.alloc(4);
            e.mem.set_u32(value, case.word(1));
            vec![out, case.word(0), value]
        })
        .run()
        .assert_same();
}

/// The copy template entry and its forwarder.
#[test]
fn scripts_quest_copy_entries() {
    Diff::new(entry!(0x0060_c320, quest::fn_0060c320(u32, u32, u32, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0x100, 0x108, 0x110, 0x104]),
            Input::Of(&[0x100, 0x0, 0x10c]),
            Input::Of(&[0x200, 0x300]),
            Input::Of(&[0, 9]),
        ])
        .setup(|e, case| {
            e.register(0x0065_e750, |_, _| ret(7));
            e.register(0x0065_fe40, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x00ec_7ce3, |_, _| ret(0));
            vec![case.word(0), case.word(1), case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c270, quest::fn_0060c270(u32, u32, u32, u32, u32, u32) -> u32))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0x100, 0x108, 0x110, 0x104]),
            Input::Of(&[0x100, 0x0, 0x10c]),
            Input::Of(&[0x200, 0x300]),
            Input::Of(&[0, 9]),
            Input::Of(&[0]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            e.register(0x0065_e750, |_, _| ret(7));
            e.register(0x0065_fe40, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x00ec_7ce3, |_, _| ret(0));
            vec![
                case.word(0),
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
                case.word(5),
            ]
        })
        .run()
        .assert_same();
}

// ---- The quest data and its setters -----------------------------------------------------------

#[test]
fn scripts_quest_data() {
    Diff::new(entry!(
        0x0060_c5c0,
        quest::fn_0060c5c0(Ptr<quest::QuestData>) -> Ptr<quest::QuestData>
    ))
    .family(&scripts::SCRIPTS)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, case.word(0));
        e.mem.set_u32(data + 4, case.word(0));
        vec![data]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_enable_and_stage() {
    Diff::new(entry!(
        0x0060_c9c0,
        quest::fn_0060c9c0(Ptr<quest::TESQuest>, u8)
    ))
    .family_with_doubles(&scripts::SCRIPTS)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 0xfe, 0xff])])
    .setup(|e, case| {
        let quest = quest_world(e);
        e.mem
            .set_u8(quest + DATA, u8::try_from(case.word(1)).unwrap());
        vec![quest, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060_c740,
        quest::fn_0060c740(Ptr<quest::TESQuest>)
    ))
    .family_with_doubles(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 1, 2, 0xfe, 0xff]), Input::Of(&[0, 9])])
    .setup(|e, case| {
        let quest = quest_world(e);
        e.mem
            .set_u8(quest + DATA, u8::try_from(case.word(0)).unwrap());
        e.mem
            .set_u8(quest + 0x60, u8::try_from(case.word(1)).unwrap());
        vec![quest]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_editor_id() {
    Diff::new(entry!(0x0060_c5f0, quest::fn_0060c5f0(Ptr<_>) -> u32))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x1000]), Input::Of(&[0, 0x5555])])
        .setup(|e, case| {
            e.map(0, 0x1000);
            e.mem.set_u32(0, case.word(1));
            let quest = e.mem.alloc(0x6c);
            e.mem.set_u32(quest + 0x64, case.word(0));
            vec![quest]
        })
        .run()
        .assert_same();
}

// ---- The constructor and the destructors -----------------------------------------------------

#[test]
fn scripts_quest_construct() {
    Diff::new(entry!(
        0x0060_c4b0,
        quest::fn_0060c4b0(Ptr<quest::TESQuest>) -> Ptr<quest::TESQuest>
    ))
    .family_with_doubles(&scripts::SCRIPTS)
    .inputs(&[Input::Of(&[0, 0x1234, 0xffff_ffff])])
    .setup(|e, case| {
        let quest = quest_world(e);
        e.mem.set_u32(quest + 0x5c, case.word(0));
        e.mem.set_u8(quest + 0x60, 9);
        vec![quest]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_clear() {
    Diff::new(entry!(0x0060_c760, quest::fn_0060c760(Ptr)))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let quest = quest_world(e);
            if case.word(0) != 0 {
                list_at(e, quest + 0x44, &[0x5000, 0x5001]);
                let vtable = e.mem.u32(quest);
                let first = item(e, vtable);
                let second = item(e, vtable);
                list_at(e, quest + 0x4c, &[first, second]);
            }
            if case.word(1) != 0 {
                e.mem.set_u32(quest + 0x5c, 0x7000);
            }
            vec![quest]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_destructor() {
    Diff::new(entry!(0x0060_c660, quest::fn_0060c660(Ptr)))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let quest = quest_world(e);
            if case.word(0) != 0 {
                list_at(e, quest + 0x44, &[0x5000]);
                let vtable = e.mem.u32(quest);
                let first = item(e, vtable);
                list_at(e, quest + 0x4c, &[first]);
                e.mem.set_u32(quest + 0x5c, 0x7000);
            }
            vec![quest]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c840, quest::fn_0060c840(Ptr, u32) -> Ptr))
        .family_with_doubles(&scripts::SCRIPTS)
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(0x0060_f260, |_, _| ret(0));
            e.register(0x0040_1030, |_, _| ret(0));
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c630, quest::fn_0060c630(Ptr, u32) -> Ptr))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let quest = quest_world(e);
            if case.word(1) != 0 {
                list_at(e, quest + 0x44, &[0x5000]);
                let vtable = e.mem.u32(quest);
                let first = item(e, vtable);
                list_at(e, quest + 0x4c, &[first]);
            }
            vec![quest, case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The list helpers ------------------------------------------------------------------------

#[test]
fn scripts_quest_lists() {
    Diff::new(entry!(0x0060_c7d0, quest::fn_0060c7d0(Ptr)))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Of(&[0x5000, 0x5001])])
        .setup(|e, case| {
            let quest = quest_world(e);
            if case.word(0) != 0 {
                list_at(e, quest + 0x44, &[case.word(1), case.word(1) + 1]);
            }
            vec![quest]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c870, quest::fn_0060c870(Ptr)))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            let quest = quest_world(e);
            if case.word(0) != 0 {
                let vtable = e.mem.u32(quest);
                let items = [item(e, vtable), item(e, vtable)];
                list_at(e, quest + 0x4c, &items);
            }
            vec![quest]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_c8e0, quest::fn_0060c8e0(Ptr, u32) -> u32))
        .family_with_doubles(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x33, 0x34, 0x35])])
        .setup(|e, case| {
            let quest = quest_world(e);
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            e.mem.set_u32(first + 4, 0x34);
            e.mem.set_u32(second + 4, 0x33);
            list_at(e, quest + 0x4c, &[first, second]);
            vec![quest, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0060_c950,
        quest::fn_0060c950(Ptr<quest::TESQuest>, u32)
    ))
    .family_with_doubles(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let quest = quest_world(e);
        if case.word(0) != 0 {
            let hidden = e.mem.alloc(0x40);
            let shown = e.mem.alloc(0x40);
            e.mem.set_u32(hidden + 0x20, 0);
            e.mem.set_u32(shown + 0x20, 1);
            list_at(e, quest + 0x4c, &[hidden, shown]);
        }
        vec![quest, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn scripts_quest_change_flag() {
    Diff::new(entry!(0x0060_ca30, quest::fn_0060ca30(Ptr, u8)))
        .family_with_doubles(&scripts::SCRIPTS)
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 0xfd, 0xff])])
        .setup(|e, case| {
            let quest = quest_world(e);
            e.mem
                .set_u8(quest + DATA, u8::try_from(case.word(1)).unwrap());
            vec![quest, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0060_cad0, quest::fn_0060cad0(u32)))
        .family_with_doubles(&scripts::SCRIPTS)
        .inputs(&[Input::Of(&[0, 0x1b, 0xffff_ffff])])
        .setup(|e, case| {
            e.register(0x004d_5e10, |_, _| ret(0));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- The NiTArray helpers --------------------------------------------------------------------

#[test]
fn scripts_quest_ni_pointer_store() {
    Diff::new(entry!(0x0060_c120, quest::fn_0060c120(Ptr, u32, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0, 1, 2]), // index
            Input::Flag,           // the pointer to store: null or not
            Input::Of(&[0, 1]),    // the static guard already set
            Input::Of(&[0, 2]),    // m_usSize
            Input::Of(&[1, 3]),    // m_usESize
            Input::Of(&[0, 0x55]), // the old slot
        ])
        .setup(|e, case| {
            ni_world(e);
            e.map(0x011c_b000, 0x1000);
            e.mem.set_u32(0x011c_b7e0, case.word(2));
            e.mem.set_u32(0x011c_b7dc, 0);
            let array = e.mem.alloc(0x10);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(array + 4, block);
            e.mem
                .set_u16(array + 0xa, u16::try_from(case.word(3)).unwrap());
            e.mem
                .set_u16(array + 0xc, u16::try_from(case.word(4)).unwrap());
            let empty = e.mem.alloc(4);
            let full = e.mem.alloc(4);
            e.mem.set_u32(full, 0x9999);
            e.mem.set_u32(block, case.word(5));
            let pointer = if case.word(1) != 0 { full } else { empty };
            vec![array, case.word(0), pointer]
        })
        .run()
        .assert_same();
}

#[test]
fn scripts_quest_ni_array_resize() {
    Diff::new(entry!(0x0060_bef0, quest::fn_0060bef0(Ptr<NiTArray>, u32)))
        .family(&scripts::SCRIPTS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 4, 6]), // the new capacity
            Input::Of(&[0, 1, 2, 4]),    // m_usSize
            Input::Of(&[0, 1, 3]),       // m_usESize
            Input::Of(&[2, 4]),          // the old capacity
            Input::Of(&[0, 0x55]),       // the old slots
        ])
        .setup(|e, case| {
            ni_world(e);
            let array = e.mem.alloc(0x10);
            let base = e.mem.alloc(0x20);
            for i in 0..8u32 {
                let value = if i % 2 == 0 { case.word(4) } else { 0 };
                e.mem.set_u32(base + 4 * i, value);
            }
            e.mem.set_u32(array + 4, base);
            e.mem
                .set_u16(array + 8, u16::try_from(case.word(3)).unwrap());
            e.mem
                .set_u16(array + 0xa, u16::try_from(case.word(1)).unwrap());
            e.mem
                .set_u16(array + 0xc, u16::try_from(case.word(2)).unwrap());
            vec![array, case.word(0)]
        })
        .run()
        .assert_same();
}
