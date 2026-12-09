//! The differential test of the projectile class's constructor, destructor and node update of
//! the AI family (`engine_typed::ai::run_009b7a20`) against their translations: the deleting
//! destructor, both constructors, the destructor with the flag test and the node entry it
//! hands over, the nine-flag set-up (its JIP seam included), the node update and the global key
//! getter.
//!
//! The world of each test: an object with its vtable, the doubles of the callees (plain
//! answers that write what the code reads back), the exe's globals mapped, and thread-local
//! answers for the node's slots.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{run_009b7a20, AI};

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn stub(e: &mut Engine, addrs: &[u32]) {
    for addr in addrs {
        e.register(*addr, |_, _| Ret::default());
    }
}

#[test]
fn deleting_destructor() {
    const BASE_DESTRUCT: u32 = 0x009bc470;
    const OPERATOR_DELETE: u32 = 0x0040_1030;
    const BASE_OBJECT: u32 = 0x004181e0;
    const GET_NODE: u32 = 0x0043fcd0;
    const HAS_FLAG: u32 = 0x004fd420;
    Diff::new(entry!(
        0x009b_7a20,
        run_009b7a20::deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(
            e,
            &[
                BASE_DESTRUCT,
                OPERATOR_DELETE,
                BASE_OBJECT,
                GET_NODE,
                HAS_FLAG,
            ],
        );
        let this = e.mem.alloc(0x160);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_with() {
    const BASE_CONSTRUCTOR: u32 = 0x009bbef0;
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(
        0x009b_7af0,
        run_009b7a20::construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        stub(e, &[BASE_CONSTRUCTOR, SET_KIND]);
        let this = e.mem.alloc(0x160);
        e.mem.set_u8(this + 0x154, 9);
        e.mem.set_u32(this + 0x158, 0xffff_ffff);
        vec![
            this,
            1,
            2,
            3,
            4,
            5,
            6,
            case.f32(0).to_bits(),
            case.f32(1).to_bits(),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn construct() {
    const PROJECTILE_CONSTRUCT: u32 = 0x009bbc70;
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(0x009b_7a50, run_009b7a20::construct(Ptr, u8) -> Ptr))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1, 0x301])])
        .setup(|e, case| {
            stub(e, &[PROJECTILE_CONSTRUCT, SET_KIND]);
            let this = e.mem.alloc(0x160);
            e.mem.write(this + 0x150, &[0xcd; 0x10]);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn destruct() {
    const BASE_OBJECT: u32 = 0x004181e0;
    const GET_NODE: u32 = 0x0043fcd0;
    const GET_OWNER: u32 = 0x009611e0;
    const BASE_DESTRUCTOR: u32 = 0x009bc470;
    Diff::new(entry!(0x009b_7bc0, run_009b7a20::destruct(Ptr)))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x101])])
        .setup(|e, case| {
            let flag = case.word(0);
            e.register_double(BASE_OBJECT, |_, _| ret(0x5000));
            e.register_double(0x004f_d420, move |_, _| ret(flag));
            e.register(GET_NODE, |_, _| ret(0x7000));
            e.register(BASE_DESTRUCTOR, |_, _| Ret::default());
            e.put_vtable(0x7300, &[0; 0x40]);
            e.mem.set_u32(0x7000, 0x7300);
            e.mem.set_u32(0x7300 + 0x9c, 0x7100);
            // The entry the node gives back; its owner (word +0x18) is read by the AI
            // family's native at 009611e0.
            let entry = e.mem.alloc(0x20);
            e.mem.set_u32(entry + 0x18, 0x0800);
            e.register_double(0x7100, move |_, _| ret(entry));
            e.map(0x0800, 0x10);
            e.mem.set_u32(0x0800, 0x7000);
            e.mem.set_u32(0x7000 + 0xe8, 0x7200);
            e.register(0x7200, |_, _| Ret::default());
            e.map(0x011c_6278 & !0xfff, 0x1000);
            e.mem.set_u32(0x011c_6278, 0x66);
            let this = e.mem.alloc(0x160);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_test() {
    const HAS_FLAG: u32 = 0x004fd420;
    Diff::new(entry!(0x009b_7c90, run_009b7a20::flag_test(Ptr) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, case| {
            e.register(HAS_FLAG, |_, a| ret(a[0] + a[1]));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

fn flag_values(state: u32, first: u32, second: u32, amount: f64) -> Vec<(u32, u32)> {
    let mut e = Engine::new();
    e.map(0x0101_2060 & !0xfff, 0x1000);
    e.register_double(0x0044_ddc0, move |_, _| ret(state));
    e.register(0x0041_81e0, |_, _| ret(0x5000));
    e.register_double(0x004f_df60, move |_, _| ret(first));
    e.register_double(0x009a_7f80, move |_, _| ret(second));
    e.register_double(0x0096_6980, move |_, _| st0(amount));
    e.register(0x005d_e0a0, |_, _| Ret::default());
    e.register(0x009b_da10, |_, _| Ret::default());
    e.call_log = Some(vec![]);
    e.call(0x009b_7cc0, &args![0x7000u32]);
    let log = e.call_log.take().unwrap();
    log.into_iter()
        .filter(|(a, _)| *a == 0x005d_e0a0)
        .map(|(_, w)| (w[1], w[2]))
        .collect()
}

#[test]
fn set_nine_flags() {
    assert_eq!(
        flag_values(0, 2, 1, 1.0),
        vec![
            (0x10, 2),
            (1, 1),
            (8, 1),
            (0x20, 1),
            (2, 0),
            (0x40, 0),
            (0x100, 1),
            (0x8000, 0),
            (0x2000, 1),
        ]
    );
    // State 4: the second test is not asked and counts as 0.
    assert_eq!(
        flag_values(4, 0, 1, 1.0),
        vec![
            (0x10, 0),
            (1, 0),
            (8, 0),
            (0x20, 0),
            (2, 0),
            (0x40, 1),
            (0x100, 1),
            (0x8000, 1),
            (0x2000, 0),
        ]
    );
    // A zero or NaN amount does not count as positive.
    assert_eq!(flag_values(4, 0, 0, 0.0)[5], (0x40, 0));
    assert_eq!(flag_values(4, 0, 0, f64::NAN)[5], (0x40, 0));
    // Only the low byte of the tests counts.
    assert_eq!(flag_values(0, 0x100, 0x200, 1.0)[3], (0x20, 0));
}

#[test]
fn set_nine_flags_diff() {
    const STATE_OWNER: u32 = 0x011f_2250;
    Diff::new(entry!(0x009b_7cc0, run_009b7a20::set_nine_flags(Ptr)))
        .family(&AI)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 4])])
        .setup(|e, case| {
            e.map(0x0101_2060 & !0xfff, 0x1000);
            e.map(STATE_OWNER & !0xfff, 0x1000);
            e.mem.set_u32(STATE_OWNER + 8, case.word(0));
            e.register(0x0041_81e0, |_, _| ret(0x5000));
            e.register(0x004f_df60, |_, _| ret(2));
            e.register(0x009a_7f80, |_, _| ret(1));
            e.register(0x0096_6980, |_, _| st0(1.0));
            e.register(0x005d_e0a0, |_, _| Ret::default());
            e.register(0x009b_da10, |_, _| Ret::default());
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn update_node() {
    const NODE_TEST: u32 = 0x0043b300;
    const NODE_TEST_KEY: u32 = 0x011f_4428;
    const NODE_SET: u32 = 0x00450f90;
    const BASE_OBJECT: u32 = 0x004181e0;
    const BASE_AMOUNT: u32 = 0x006a78f0;
    const NODE_CHILD_PRESENT: u32 = 0x0045bc00;
    const TEST_FLAG: u32 = 0x00444d00;
    const NODE_CHILD: u32 = 0x0043b4a0;
    const NODE_TRANSFORM: u32 = 0x0043c490;
    const TRANSFORM_APPLY: u32 = 0x00439ef0;
    const LOCAL_LENGTH: u32 = 0x00457990;
    const BOUND_RADIUS: u32 = 0x0084d030;
    const DIVISOR: u32 = 0x009669c0;
    const SET_SCALED_POINT: u32 = 0x009bf370;
    const SYNC_WITH_REFERENCE: u32 = 0x009bf470;
    const MAKE_UPDATE: u32 = 0x0043d410;
    const LIMIT: u32 = 0x00508070;
    const ELAPSED: u32 = 0x00979260;
    Diff::new(entry!(0x009b_7e40, run_009b7a20::update_node(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0101_2060 & !0xfff, 0x1000);
            let this = e.mem.alloc(0x200);
            e.put_vtable(0x0150_0000, &[0; 0x80]);
            e.mem.set_u32(this, 0x0150_0000);
            e.mem.set_u32(0x0150_01d0, 0x0150_1000);
            e.register(0x0150_1000, |_, _| ret(0x0150_2000));
            e.map(0x0150_2000, 0x10);
            e.mem.set_u32(0x0150_2000, 0x0150_0000);
            e.mem.set_u32(0x0150_00b8, 0x0150_1100);
            e.register(0x0150_1100, |_, _| Ret::default());
            let choice = case.word(0);
            e.register_double(NODE_TEST, move |_, _| {
                ret(if choice == 0 { 0x100 } else { 1 })
            });
            e.register(NODE_SET, |_, _| Ret::default());
            e.register(BASE_OBJECT, |_, _| ret(0x5000));
            e.register_double(BASE_AMOUNT, move |_, _| {
                st0(if choice == 2 { 0.0 } else { 1.0 })
            });
            e.register(NODE_CHILD_PRESENT, |_, a| ret(a[1] + 1));
            let flag = case.word(0) != 0;
            e.register_double(TEST_FLAG, move |_, _| ret(u32::from(flag)));
            e.register(NODE_CHILD, |_, a| ret(0x6000 + a[1]));
            let bound = e.mem.alloc(0x10);
            for word in 0..4u32 {
                e.mem.set_u32(bound + 4 * word, 0x100 + word);
            }
            e.mem.set_u32(0x0150_2000 + 0x20, bound);
            e.register(NODE_TRANSFORM, |_, _| ret(0x7200));
            e.register(TRANSFORM_APPLY, |_, _| Ret::default());
            e.register(LOCAL_LENGTH, |_, _| Ret {
                st0: 1.5,
                ..Ret::default()
            });
            e.register_double(BOUND_RADIUS, |e, a| {
                assert_eq!(e.mem.u32(a[0] + 0xc), 0x103);
                Ret {
                    st0: 2.0,
                    ..Ret::default()
                }
            });
            e.register(DIVISOR, |_, _| Ret {
                st0: 2.0,
                ..Ret::default()
            });
            e.register(SET_SCALED_POINT, |_, _| Ret::default());
            e.register(SYNC_WITH_REFERENCE, |_, _| Ret::default());
            e.register(MAKE_UPDATE, |_, _| Ret::default());
            e.register(LIMIT, |_, _| Ret {
                st0: 3.0,
                ..Ret::default()
            });
            e.register_double(ELAPSED, move |_, _| Ret {
                st0: if choice == 0 { 2.0 } else { 4.0 },
                ..Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn global_key() {
    const GLOBAL_KEY: u32 = 0x011c_6278;
    Diff::new(entry!(0x009b_7cb0, run_009b7a20::global_key() -> u32))
        .family(&AI)
        .setup(|e, _| {
            e.map(GLOBAL_KEY & !0xfff, 0x1000);
            e.mem.set_u32(GLOBAL_KEY, 0x4321);
            vec![]
        })
        .run()
        .assert_same();
}
