//! The differential test of the small procedure and object helpers of the AI family
//! (`engine_typed::ai::run_009bb940`, `run_009c6380`, `run_009ca4a0`, `run_009cbad0`,
//! `run_009cc0c0`, `run_009d0890`, `run_009d2520`) against their translations: the Havok
//! object's release, the blast-node search, the VATS command's constructor, field initializer
//! and destructor, and the combat procedures' constructors and deleting destructors.
//!
//! The world of each test: an object of the class, its vtable, the doubles of the callees
//! (each a plain answer), and the exe's float constants where the code reads them.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{
    run_009bb940, run_009c6380, run_009ca4a0, run_009cbad0, run_009cc0c0, run_009d0890,
    run_009d2520, AI,
};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

#[test]
fn release_object() {
    const HAVOK_RELEASE: u32 = 0x00c9_05b0;
    Diff::new(entry!(0x009b_b940, run_009bb940::release_object(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x7000])])
        .setup(|e, case| {
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x1c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn be_in_cover_destruct() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    Diff::new(entry!(0x009d_2550, run_009d2520::destruct(Ptr)))
        .family(&AI)
        .setup(|e, _| {
            e.register(BASE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, 0xdead_beef);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn be_in_cover_scalar_deleting_destructor() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009d_2520,
        run_009d2520::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(e, &[BASE_DESTRUCT, OPERATOR_DELETE]);
        let this = e.mem.alloc(8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn find_first_blast_node() {
    const IS_KIND_OF: u32 = 0x0043_b300;
    const RTTI_BS_BLAST_NODE: u32 = 0x0120_2e7c;
    const NODE_POINT: u32 = 0x0045_bb80;
    const CHILD_COUNT: u32 = 0x0043_b480;
    const CHILD_AT: u32 = 0x0043_b4a0;
    Diff::new(entry!(
        0x009c_6380,
        run_009c6380::find_first_blast_node(Ptr, u32, u32) -> bool
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        e.register(IS_KIND_OF, |e, a| {
            ret((e.mem.u32(a[1] + 0x84) == a[0]) as u32)
        });
        e.register(NODE_POINT, |_, a| ret(a[0] + 0x88));
        e.register(CHILD_COUNT, |e, a| ret(e.mem.u32(a[0])));
        e.register(CHILD_AT, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
        // A node: vtable slot +0xc gives the children list at +0x80 (count then items);
        // +0x84 its class; +0x88 its point.
        let node = |e: &mut Engine, class: u32, children: &[u32]| {
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(table + 0xc, 0x700c);
            let p = e.mem.alloc(0x100);
            e.mem.set_u32(p, table);
            e.mem.set_u32(p + 0x84, class);
            for (i, v) in [1.5f32, 2.5, 3.5].iter().enumerate() {
                e.mem.set_f32(p + 0x88 + 4 * i as u32, *v);
            }
            if !children.is_empty() {
                let list = e.mem.alloc(4 + 4 * children.len() as u32);
                e.mem.set_u32(list, children.len() as u32);
                for (i, c) in children.iter().enumerate() {
                    e.mem.set_u32(list + 4 + 4 * i as u32, *c);
                }
                e.mem.set_u32(p + 0x80, list);
            }
            p
        };
        e.register(0x700c, |e, a| ret(e.mem.u32(a[0] + 0x80)));
        let plain = node(e, 0, &[]);
        let blast = node(e, RTTI_BS_BLAST_NODE, &[]);
        let second = node(e, RTTI_BS_BLAST_NODE, &[]);
        let middle = node(e, 0, &[plain, blast]);
        let root = node(e, 0, &[middle, second]);
        let out = e.mem.alloc(0xc);
        let node = [root, plain, 0][case.word(0) as usize];
        vec![0, node, out]
    })
    .run()
    .assert_same();
}

#[test]
fn vats_command_construct() {
    const OPERATOR_NEW: u32 = 0x0040_1000;
    const HIT_DATA_CONSTRUCT: u32 = 0x009b_4d90;
    Diff::new(entry!(0x009c_a4a0, run_009ca4a0::construct(Ptr) -> Ptr))
        .family(&AI)
        .setup(|e, _| {
            e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
            e.register(HIT_DATA_CONSTRUCT, |_, a| ret(a[0]));
            let this = e.mem.alloc(0x28);
            e.mem.write(this, &[0xcd; 0x28]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_command_initialize() {
    const OPERATOR_NEW: u32 = 0x0040_1000;
    const HIT_DATA_CONSTRUCT: u32 = 0x009b_4d90;
    Diff::new(entry!(0x009c_a500, run_009ca4a0::initialize(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[1, 0])])
        .setup(|e, case| {
            if case.word(0) != 0 {
                e.register(OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
                e.register(HIT_DATA_CONSTRUCT, |_, a| ret(a[0]));
            } else {
                e.register(OPERATOR_NEW, |_, _| Ret::default());
            }
            let this = e.mem.alloc(0x28);
            e.mem.write(this, &[0xcd; 0x28]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn vats_command_destruct() {
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    Diff::new(entry!(0x009c_a4c0, run_009ca4a0::destruct(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x5000])])
        .setup(|e, case| {
            e.register(OPERATOR_DELETE, |_, _| Ret::default());
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 0x14, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_low_construct() {
    const BASE_CONSTRUCT: u32 = 0x009c_a680;
    Diff::new(entry!(0x009c_bad0, run_009cbad0::construct(Ptr) -> Ptr))
        .family(&AI)
        .setup(|e, _| {
            e.register(BASE_CONSTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x20);
            e.mem.write(this, &[0xcd; 0x20]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_low_get_type() {
    Diff::new(entry!(0x009c_bb10, run_009cbad0::get_type(Ptr) -> u32))
        .family(&AI)
        .setup(|e, _| vec![e.mem.alloc(0x10)])
        .run()
        .assert_same();
}

#[test]
fn attack_low_destruct() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    Diff::new(entry!(0x009c_bb50, run_009cbad0::destruct(Ptr)))
        .family(&AI)
        .setup(|e, _| {
            e.register(BASE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_low_scalar_deleting_destructor() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009c_bb20,
        run_009cbad0::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(e, &[BASE_DESTRUCT, OPERATOR_DELETE]);
        let this = e.mem.alloc(8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn attack_melee_construct() {
    const BASE_CONSTRUCT: u32 = 0x009c_a680;
    const CLEAR_TWO_FLOATS: u32 = 0x0090_6f60;
    const CLEAR_FLOAT: u32 = 0x0043_00a0;
    const MEMBER_CONSTRUCT: u32 = 0x009c_ff10;
    const MINUS_ONE: u32 = 0x0101_2054;
    const FLOAT_MAX: u32 = 0x0109_0bc0;
    const SET_TIME_STAMP: u32 = 0x0043_5de0;
    Diff::new(entry!(0x009c_c0c0, run_009cc0c0::construct(Ptr) -> Ptr))
        .family(&AI)
        .setup(|e, _| {
            e.map(MINUS_ONE & !0xfff, 0x1000);
            e.mem.set_f32(MINUS_ONE, -1.0);
            e.map(FLOAT_MAX & !0xfff, 0x1000);
            e.mem.set_f32(FLOAT_MAX, f32::MAX);
            stub(
                e,
                &[
                    BASE_CONSTRUCT,
                    CLEAR_TWO_FLOATS,
                    CLEAR_FLOAT,
                    MEMBER_CONSTRUCT,
                ],
            );
            e.register(SET_TIME_STAMP, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x70);
            e.mem.write(this, &[0xcd; 0x70]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_melee_destruct() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    Diff::new(entry!(0x009c_c220, run_009cc0c0::destruct(Ptr)))
        .family(&AI)
        .setup(|e, _| {
            e.register(BASE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_melee_scalar_deleting_destructor() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009c_c1f0,
        run_009cc0c0::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(e, &[BASE_DESTRUCT, OPERATOR_DELETE]);
        let this = e.mem.alloc(8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn attack_ranged_construct() {
    const BASE_CONSTRUCT: u32 = 0x009c_a680;
    const ZERO_POINT: u32 = 0x011f_426c;
    const CLEAR_TWO_FLOATS: u32 = 0x0090_6f60;
    Diff::new(entry!(0x009d_0890, run_009d0890::construct(Ptr) -> Ptr))
        .family(&AI)
        .setup(|e, _| {
            e.map(ZERO_POINT & !0xfff, 0x1000);
            for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
                e.mem.set_f32(ZERO_POINT + 4 * i as u32, *v);
            }
            stub(e, &[BASE_CONSTRUCT, CLEAR_TWO_FLOATS]);
            let this = e.mem.alloc(0x48);
            e.mem.write(this, &[0xcd; 0x48]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_ranged_destruct() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    Diff::new(entry!(0x009d_0980, run_009d0890::destruct(Ptr)))
        .family(&AI)
        .setup(|e, _| {
            e.register(BASE_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn attack_ranged_scalar_deleting_destructor() {
    const BASE_DESTRUCT: u32 = 0x009c_a6c0;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009d_0950,
        run_009d0890::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(e, &[BASE_DESTRUCT, OPERATOR_DELETE]);
        let this = e.mem.alloc(8);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
