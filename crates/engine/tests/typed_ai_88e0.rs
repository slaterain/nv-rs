//! The differential test of the projectile state machine and impact processing of the AI family
//! (`engine_typed::ai::run_009b88e0`) against their translations: the flag test, the pointer
//! setters, the state advance, the impact add and processing, the bounce, the limb cut with its
//! hinge helpers.
//!
//! The world of each test: the doubles of every callee (plain answers, most reading a value the
//! test put in memory), objects with vtables of their own, and the exe's globals mapped. The
//! `typed_call!`s of the functions under test go by address to those doubles, as the
//! translation's do.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{run_009b88e0, AI};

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
fn flag_800() {
    Diff::new(entry!(0x009b_88e0, run_009b88e0::flag_800(Ptr) -> u32))
        .setup(|e, _| {
            e.register(0x004f_d420, |_, a| ret(a[0] + a[1]));
            vec![0x5000]
        })
        .run()
        .assert_same();
}

#[test]
fn set_first_pointer() {
    Diff::new(entry!(
        0x009b_a350,
        run_009b88e0::set_first_pointer(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        e.register(0x004a_e750, |_, a| ret(a[0] + 1));
        vec![e.mem.alloc(0x14), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_second_pointer() {
    Diff::new(entry!(
        0x009b_a390,
        run_009b88e0::set_second_pointer(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 0x100, 0x200])])
    .setup(|e, case| {
        e.register(0x004a_e750, |_, a| ret(a[0] + 1));
        vec![e.mem.alloc(0x14), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_two_pointers() {
    Diff::new(entry!(
        0x009b_a320,
        run_009b88e0::set_two_pointers(Ptr, u32, u32)
    ))
    .goes_by_address(&[0x009b_a350, 0x009b_a390])
    .inputs(&[Input::Of(&[0, 0x100, 0x200]), Input::Of(&[0, 0x300])])
    .setup(|e, case| {
        e.register(0x004a_e750, |_, a| ret(a[0] + 1));
        vec![e.mem.alloc(0x14), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn advance_state() {
    const LIST_EMPTY: u32 = 0x0082_56d0;
    const OBJECT: u32 = 0x004181e0;
    const OBJECT_TEST: u32 = 0x009b7c90;
    const TEST_BIT: u32 = 0x00444d00;
    const OBJECT_FLAGS: u32 = 0x004fd420;
    const OTHER_TEST: u32 = 0x009d9f00;
    Diff::new(entry!(0x009b_8a20, run_009b88e0::advance_state(Ptr)))
        .goes_by_address(&[LIST_EMPTY])
        .inputs(&[
            Input::Of(&[0, 1, 3, 7]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            let [state, empty, object_test, bit, flags, other] = [
                case.word(0),
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
                case.word(5),
            ];
            e.register_double(LIST_EMPTY, move |_, _| ret(empty));
            e.register(OBJECT, |_, _| ret(0x7000));
            e.register_double(OBJECT_TEST, move |_, _| ret(object_test));
            e.register_double(TEST_BIT, move |_, _| ret(bit));
            e.register_double(OBJECT_FLAGS, move |_, _| ret(flags));
            e.register_double(OTHER_TEST, move |_, _| ret(other));
            let this = e.mem.alloc(0x160);
            e.mem.set_u32(this + 0x150, state);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn add_impact() {
    const LIST_EMPTY: u32 = 0x0082_56d0;
    const LIST_FIRST: u32 = 0x0068_15c0;
    const KIND_SOURCE: u32 = 0x0043b540;
    const KIND_LOCAL: u32 = 0x008c71b0;
    const KIND_OF: u32 = 0x0043b4d0;
    const OBJECT: u32 = 0x004181e0;
    const IMPACT_TEST: u32 = 0x009c2c80;
    const ADD: u32 = 0x009bf5a0;
    const TEST_BIT: u32 = 0x00444d00;
    const OBJECT_TEST: u32 = 0x009b7c90;
    Diff::new(entry!(
        0x009b_8900,
        run_009b88e0::add_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[LIST_EMPTY, LIST_FIRST, 0x009b_8a20])
    .inputs(&[
        Input::Of(&[0, 0x4000]),
        Input::Flag,
        Input::Of(&[0, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let [fourth, record_byte, state, added] =
            [case.word(0), case.word(1), case.word(2), case.word(3)];
        e.register(LIST_EMPTY, |_, _| ret(0));
        let item = e.mem.alloc(4);
        let record = e.mem.alloc(0x2c);
        e.mem.set_u32(item, record);
        e.mem.set_u8(record + 0x28, record_byte as u8);
        e.register_double(LIST_FIRST, move |_, _| ret(item));
        e.register(KIND_SOURCE, |_, _| ret(0x10));
        e.register(KIND_LOCAL, |_, a| ret(a[0]));
        e.register(KIND_OF, |_, _| ret(0x11));
        e.register(OBJECT, |_, _| ret(0x7000));
        e.register(IMPACT_TEST, |_, _| ret(1));
        e.register_double(ADD, move |_, _| ret(added));
        e.register(TEST_BIT, |_, _| ret(1));
        e.register(OBJECT_TEST, |_, _| ret(0));
        e.register(0x009b_8a20, |_, _| Ret::default());
        let this = e.mem.alloc(0x160);
        e.mem.set_u32(this + 0x150, state);
        vec![this, 1, 2, 3, fourth, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn process_impacts() {
    const ONE_THIRTIETH: u32 = 0x0108_fdd0;
    const ZERO: u32 = 0x0101_2060;
    const LIST_EMPTY: u32 = 0x0082_56d0;
    const TEST_BIT: u32 = 0x00444d00;
    const VALUE_TOTAL: u32 = 0x0097_9260;
    const VALUE_RATE: u32 = 0x0096_69c0;
    const FLOAT_OF: u32 = 0x0040_8840;
    const VALUE_LIMIT: u32 = 0x0064_4660;
    const VALUE_BOUND: u32 = 0x0050_8070;
    const PROCESS: u32 = 0x009c_1b70;
    const HOLDER_GET: u32 = 0x0044_1110;
    const HOLDER_GET_OTHER: u32 = 0x007a_f430;
    const HOLDER_SET: u32 = 0x009c_8b90;
    const HOLDER_SET_OTHER: u32 = 0x009c_8c40;
    const STATE_1: u32 = 0x009b_c8f0;
    const STATE_2: u32 = 0x009b_8c90;
    const STATE_3: u32 = 0x009b_90b0;
    const STATE_4: u32 = 0x009b_a660;
    Diff::new(entry!(0x009b_8b10, run_009b88e0::process_impacts(Ptr) -> bool))
        .goes_by_address(&[LIST_EMPTY, 0x007a_f430])
        .inputs(&[
            Input::Flag,
            Input::Of(&[1, 2, 5]),
            Input::Of(&[0x40c0_0000, 0x40d0_0000, 0]),
        ])
        .setup(|e, case| {
            let [bit, state, bound] = [case.word(0), case.word(1), case.word(2)];
            e.map(ONE_THIRTIETH, 8);
            e.map(ZERO, 8);
            e.set_global::<f64>(ONE_THIRTIETH, 0.5);
            e.register(LIST_EMPTY, |_, _| ret(0));
            e.register_double(TEST_BIT, move |_, _| ret(bit));
            e.register(VALUE_TOTAL, |_, _| st0(10.0));
            e.register(VALUE_RATE, |_, _| st0(4.0));
            e.register(FLOAT_OF, |_, a| st0(f64::from(f32::from_bits(a[0])) * 2.0));
            e.register(VALUE_LIMIT, |_, _| st0(1.0));
            e.register_double(VALUE_BOUND, move |_, _| {
                st0(f64::from(f32::from_bits(bound)))
            });
            e.register(PROCESS, |_, _| ret(1));
            let this = e.mem.alloc(0x160);
            e.mem.set_u32(this + 0x150, state);
            let this_word = this;
            e.register_double(HOLDER_GET, move |_, _| ret(this_word));
            e.register(HOLDER_GET_OTHER, |_, _| ret(0));
            stub(
                e,
                &[
                    HOLDER_SET,
                    HOLDER_SET_OTHER,
                    STATE_1,
                    STATE_2,
                    STATE_3,
                    STATE_4,
                ],
            );
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The bounce and the limb cut -------------------------------------------------------------

/// An object (0x200 bytes) whose vtable has `targets` at the given slots.
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x400);
    for (slot, target) in slots {
        e.mem.set_u32(table + slot, *target);
    }
    let p = e.mem.alloc(0x200);
    e.mem.set_u32(p, table);
    p
}

fn globals(e: &mut Engine) {
    for page in [
        0x011d_e45c, // pause owner
        0x011f_426c, // zero point
        0x0101_2054, // minus one
        0x0101_62c0, // two
        0x011c_e1dc, // setting
        0x011f_2018, // static float
        0x011d_df38, // VATS owner
        0x0101_7b78, // ten
        0x0102_31a0, // 512
        0x0102_36e0, // 1024
        0x0119_6d6c, // limb names
        0x011f_2250, // holder
        0x0126_8434, // hinge count
        0x0126_8188, // constraint count
    ] {
        e.map(page & !0xfff, 0x2000);
    }
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.mem.set_f32(0x011c_e1dc + 4, 0.5);
    e.mem.set_f32(0x011c_e1e8 + 4, 3.0);
    e.mem.set_f32(0x0101_7b78, 10.0);
    e.mem.set_f32(0x0102_31a0, 512.0);
    e.mem.set_f32(0x0102_36e0, 1024.0);
    e.register(0x0040_3e20, |_, a| ret(a[0] + 4));
    e.map(0x7e00, 0x200);
}

#[test]
fn bounce() {
    Diff::new(entry!(0x009b_8c90, run_009b88e0::bounce(Ptr) -> bool))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[
            0x0082_56d0,
            0x0068_15c0,
            0x0072_6070,
            0x007a_f430,
            0x004b_6190,
            0x0041_6870,
        ])
        .setup(|e, case| {
            globals(e);
            let small = case.word(0) != 0;
            e.register(0x0082_56d0, |_, _| ret(0));
            e.register(0x0068_15c0, |_, a| ret(a[0]));
            e.register(0x0072_6070, |e, a| ret(e.mem.u32(a[0])));
            e.register(0x007a_f430, |e, _| ret(e.mem.u32(0x7e00)));
            e.register(0x0047_c850, |e, _| ret(e.mem.u32(0x7e04)));
            e.register(0x009d_9f00, |_, _| ret(0));
            e.register(0x004b_5260, |_, _| ret(0x4c00));
            e.register(0x005d_be10, |_, _| ret(0x0b));
            e.register(0x009b_7010, |_, a| ret(a[1]));
            e.register(0x004a_3760, |_, a| ret(a[0]));
            e.register(0x004b_6190, |_, _| st0(0.25));
            e.register(0x0043_9ef0, |_, a| ret(a[1]));
            e.register(0x0043_9e90, |_, a| ret(a[1]));
            e.register(0x0041_81e0, |_, _| ret(0x55));
            e.register(0x0069_ef80, |_, _| st0(4.0));
            e.register(0x0046_1130, |_, a| ret(a[0] + 0x68));
            if small {
                e.register(0x004b_4500, |e, a| {
                    for (i, v) in [1.0f32, 4.0, 2.0].iter().enumerate() {
                        e.mem.set_f32(a[1] + 4 * i as u32, *v);
                    }
                    ret(a[1])
                });
            } else {
                e.register(0x004b_4500, |e, a| {
                    for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
                        e.mem.set_f32(a[1] + 4 * i as u32, *v);
                    }
                    ret(a[1])
                });
            }
            e.register(0x0040_8820, |_, a| st0(f64::from(f32::from_bits(a[0]))));
            e.register(0x0063_1070, |_, _| st0(0.5));
            stub(
                e,
                &[
                    0x009c_8c40,
                    0x005d_e0a0,
                    0x0057_3ed0,
                    0x0044_0460,
                    0x0043_d410,
                    0x00a5_9c60,
                    0x00c6_a350,
                    0x00c6_a3d0,
                    0x00c6_a0b0,
                    0x0052_5340,
                    0x0043_9180,
                    0x0062_b8d0,
                    0x004b_46a0,
                    0x0041_6870,
                    0x0062_ba80,
                    0x72a4,
                ],
            );
            e.register(0x71d0, |e, a| ret(e.mem.u32(a[0] + 0x1f0)));
            let this = object(e, &[(0x1d0, 0x71d0), (0x2a4, 0x72a4)]);
            e.mem.set_u32(this + 0x1f0, 0x0d00);
            e.mem.set_f32(this + 0x24, 0.5);
            let impact = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x88, impact);
            e.mem.set_u32(0x7e00, this);
            vec![this]
        })
        .run()
        .assert_same();
}

struct Scene {
    this: u32,
    impact: u32,
    actor: u32,
    children: u32,
    clone: u32,
    skin: u32,
}

#[allow(dead_code)]
fn fields_of_scene(s: &Scene) -> (u32, u32, u32) {
    (s.children, s.clone, s.skin)
}

fn cut_doubles(e: &mut Engine) {
    globals(e);
    e.register(0x0042_ce10, |_, _| ret(0));
    e.register(0x0082_56d0, |e, a| ret(u32::from(e.mem.u32(a[0]) == 0)));
    e.register(0x0068_15c0, |_, a| ret(a[0]));
    e.register(0x0057_3090, |e, a| ret(e.mem.u32(a[0] + 0x1e0)));
    e.register(0x005d_43c0, |_, a| ret(a[0] + 0x100));
    e.register(0x0042_e8c0, |_, a| ret(a[0]));
    e.register(0x0044_ddc0, |e, a| ret(e.mem.u32(a[0] + 8)));
    e.register(0x0087_7a30, |e, a| ret(e.mem.u32(a[0] + 4) + 4 * a[1]));
    e.register(0x0043_8170, |_, a| ret(a[0]));
    e.register(0x008d_01e0, |_, _| st0(1.5));
    e.register(0x00a5_d2c0, |e, a| ret(e.mem.u32(a[0] + 0x1e4)));
    e.register(0x0043_b480, |_, _| ret(1));
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 0x1e8)));
    e.register(0x0049_10d0, |_, _| ret(1));
    e.register(0x008d_6f30, |_, _| ret(0x4000));
    e.register(0x0045_43c0, |e, _| ret(e.mem.u32(0x7e10)));
    e.map(0x011c_6000, 0x1000);
    e.mem.set_u32(0x011c_6278, 0x77);
    e.register(0x0043_f8d0, |_, a| ret(a[1]));
    e.register(0x0045_bb20, |_, a| ret(a[1]));
    e.register(0x0043_9ef0, |_, a| ret(a[1]));
    e.register(0x009c_5ba0, |e, _| ret(e.mem.u32(0x7e14)));
    e.register(0x004a_3a20, |_, _| ret(0x99));
    e.register(0x008c_71b0, |_, a| ret(a[0]));
    e.register(0x0096_69c0, |_, _| st0(2.0));
    e.register(0x009b_7010, |_, a| ret(a[1]));
    e.register(0x007a_f430, |e, _| ret(e.mem.u32(0x7e00)));
    e.register(0x0070_c440, |_, a| ret(a[1]));
    e.register(0x0087_4480, |_, _| ret(0));
    e.register(0x005d_be10, |_, _| ret(0x0b));
    e.register(0x0097_9260, |_, _| st0(10.0));
    e.register(0x0050_8070, |_, _| st0(4.0));
    e.register(0x008d_8b80, |_, _| ret(0));
    // The hinge path of `hinge_and_test`, once the first ray hits, and the child-place step.
    e.register(0x008c_dd90, |_, _| ret(0x7e40));
    e.register(0x0046_0140, |_, a| ret(a[0] + 0x10));
    e.register(0x0072_6070, |_, _| ret(1));
    e.register(0x004a_46b0, |_, _| ret(0x7e60));
    e.register(0x0069_6c30, |e, a| {
        let bytes = e.mem.bytes(a[1], 0x60);
        e.mem.write(a[0], &bytes);
        Ret::default()
    });
    e.register(0x004b_5820, |_, a| ret(a[0] + 0x10));
    e.register(0x004b_5260, |_, a| ret(a[0] + 0x100));
    e.register(0x006f_a820, |_, a| ret(a[0] + 0x200));
    e.register(0x004a_e750, |_, a| ret(a[0] + 0x10));
    e.register(0x004b_4f00, |_, a| ret(a[0] + 0x40));
    e.register(0x0046_1130, |_, a| ret(a[0]));
    e.register(0x004a_0bd0, |_, a| ret(a[1]));
    e.register(0x00cb_dcb0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0x7f00);
        Ret::default()
    });
    e.register(0x00aa_13e0, |_, _| ret(0x7f40));
    e.register(0x004b_59f0, |_, a| ret(a[0] + 4));
    e.register(0x004b_5a80, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0056_f930, |_, a| ret(a[0]));
    e.register(0x0043_b4f0, |_, a| ret(a[0] + 0x10));
    e.register(0x0043_b4d0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0051_7630, |_, _| ret(5));
    e.register(0x0062_c250, |_, a| ret(a[1]));
    e.register(0x0045_bc00, |e, _| ret(e.mem.u32(0x7e1c)));
    stub(
        e,
        &[
            0x0063_2b40,
            0x00cb_2fc0,
            0x0055_3fc0,
            0x0062_aea0,
            0x0052_4c40,
            0x00cb_e240,
            0x004b_5120,
            0x00c8_9dd0,
            0x00c8_ef80,
            0x00c8_dac0,
            0x0059_ce80,
            0x00c8_9ac0,
        ],
    );
    e.register(0x71d0, |e, a| ret(e.mem.u32(a[0] + 0x1f0)));
    e.register(0x7100, |e, a| ret(e.mem.u32(a[0] + 0x1f4)));
    e.register(0x709c, |e, a| ret(e.mem.u32(a[0] + 0x1f8)));
    e.register(0x700c, |e, a| ret(e.mem.u32(a[0] + 0x1fc)));
    e.register(0x71f4, |_, a| ret(a[0] + 0x40));
    e.register(0x72bc, |_, _| st0(0.25));
    stub(
        e,
        &[
            0x009b_c8f0,
            0x0043_81b0,
            0x004a_d050,
            0x004a_d240,
            0x004a_d270,
            0x008b_6df0,
            0x0045_0f90,
            0x0044_0490,
            0x004a_de40,
            0x0043_d410,
            0x00a5_9c60,
            0x0044_0460,
            0x0043_fa80,
            0x00a5_b950,
            0x00c6_9f50,
            0x00c6_a350,
            0x004a_3c20,
            0x004a_0c90,
            0x0052_4ac0,
            0x0043_9f50,
            0x004a_0c10,
            0x004a_3da0,
            0x007f_68a0,
            0x004a_3f70,
            0x004a_3fb0,
            0x004a_3a70,
            0x004a_3bc0,
            0x0057_5830,
            0x009b_f470,
            0x005d_e0a0,
            0x00c6_a3d0,
            0x00c6_a0b0,
            0x0053_d280,
            0x0062_b8d0,
            0x009c_8c40,
            0x004a_39f0,
            0x004a_3a20,
            0x00c6_e390,
            0x004a_3e00,
            0x72a4,
            0x70d0,
            0x70c8,
            0x70dc,
            0x70b8,
        ],
    );
}

fn scene(e: &mut Engine) -> Scene {
    let world = object(e, &[(0xd0, 0x70d0), (0xc8, 0x70c8)]);
    e.mem.set_u32(0x7e10, world);
    let this = object(
        e,
        &[
            (0x1d0, 0x71d0),
            (0x2a4, 0x72a4),
            (0x1f4, 0x71f4),
            (0x2bc, 0x72bc),
        ],
    );
    let node = object(e, &[(0xc, 0x700c)]);
    let children = object(e, &[(0xdc, 0x70dc), (0xb8, 0x70b8)]);
    e.mem.set_u32(this + 0x1f0, node);
    e.mem.set_u32(node + 0x1fc, children);
    let actor = object(e, &[(0x100, 0x7100), (0x1d0, 0x71d0)]);
    e.mem.set_u32(actor + 0x1f4, 1);
    e.mem.set_u32(actor + 0x1e0, 1);
    let actor_node = object(e, &[(0x9c, 0x709c)]);
    e.mem.set_u32(actor + 0x1f0, actor_node);
    let limb = e.mem.alloc(0x200);
    e.mem.set_u32(actor_node + 0x1f8, limb);
    let clone = object(e, &[(0xc, 0x700c)]);
    e.mem.set_u32(limb + 0x1e4, clone);
    let skin = e.mem.alloc(0x200);
    e.mem.set_u32(clone + 0x1fc, skin);
    let skin_child = e.mem.alloc(0x100);
    e.mem.set_u32(skin + 0x1e8, skin_child);
    // The dismemberment extra: an array at `+0x20` (count at `+0x28`) of one entry for
    // part 3.
    let extra = actor + 0x100;
    let entry = e.mem.alloc(4);
    e.mem.set_u8(entry, 3);
    e.mem.set_u8(entry + 1, 1);
    let entries = e.mem.alloc(4);
    e.mem.set_u32(entries, entry);
    e.mem.set_u32(extra + 0x24, entries);
    e.mem.set_u32(extra + 0x28, 1);
    let impact = e.mem.alloc(0x30);
    e.mem.set_u32(impact, actor);
    e.mem.set_u32(impact + 0x24, 2);
    e.mem.set_u32(this + 0x88, impact);
    e.mem.set_u32(0x0119_6d6c + 8, 0x5150);
    Scene {
        this,
        impact,
        actor,
        children,
        clone,
        skin,
    }
}

const CUT_TYPED: &[u32] = &[
    0x0082_56d0,
    0x0068_15c0,
    0x0072_6070,
    0x007a_f430,
    0x0044_ddc0,
    0x0087_7a30,
    0x009b_a320,
    0x009b_a3d0,
    0x009b_a410,
    0x0041_6870,
    0x00ed_5abb,
    0x008c_71b0,
];

#[test]
fn cut_limb_paths() {
    Diff::new(entry!(0x009b_90b0, run_009b88e0::cut_limb(Ptr)))
        .family_with_doubles(&AI)
        .goes_by_address(CUT_TYPED)
        .ignore_calls(&[0x0043_0830])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            cut_doubles(e);
            let s = scene(e);
            match case.word(0) {
                1 => {
                    e.mem.set_u8(s.impact + 0x28, 1);
                }
                2 => {
                    e.mem.set_u32(s.actor + 0x1e0, 0);
                }
                3 => {
                    e.mem.set_u32(s.this + 0x88, 0);
                    e.mem.set_u32(s.this + 0x150, 0);
                }
                _ => {}
            }
            vec![s.this]
        })
        .run()
        .assert_same();
}

#[test]
fn cut_limb_cuts() {
    Diff::new(entry!(0x009b_90b0, run_009b88e0::cut_limb(Ptr)))
        .family_with_doubles(&AI)
        .goes_by_address(CUT_TYPED)
        .ignore_calls(&[0x0043_0830])
        .setup(|e, _| {
            cut_doubles(e);
            let s = scene(e);
            e.mem.set_u32(0x7e00, s.this);
            // The first hinge ray hits, and the limb has a placed child: the hinge, the
            // second ray and the stuck loop run.
            e.mem.set_u32(0x7e14, 1);
            e.mem.set_u32(0x7e1c, 1);
            e.mem.set_u32(0x7e60 + 0x50, 0x7eb0);
            e.mem.set_u32(0x7eb4, 0x7ec0);
            e.mem.set_u32(0x7ec0 + 0x10, 1);
            vec![s.this]
        })
        .run()
        .assert_same();
}

#[test]
fn hinge_helpers() {
    const HINGE_SET_FRAMES: u32 = 0x00cb_e240;
    const CONSTRAINT_BASE: u32 = 0x004b_5120;
    const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;
    // The frames go to the cinfo's data.
    Diff::new(entry!(
        0x009b_a3d0,
        run_009b88e0::hinge_set_frames(Ptr, u32, u32, u32, u32)
    ))
    .setup(|e, _| {
        e.register(HINGE_SET_FRAMES, |_, _| Ret::default());
        let cinfo = e.mem.alloc(8);
        e.mem.set_u32(cinfo + 4, 0x6000);
        vec![cinfo, 1, 2, 3, 4]
    })
    .run()
    .assert_same();
    // The hinge constraint counts itself.
    Diff::new(entry!(0x009b_a410, run_009b88e0::hinge_constraint_construct(Ptr, u32) -> Ptr))
        .family(&AI)
        .setup(|e, _| {
            e.map(0x0126_8434 & !0xfff, 0x1000);
            e.map(0x0126_8188 & !0xfff, 0x1000);
            e.mem.set_u32(0x0126_8434, 5);
            e.mem.set_u32(0x0126_8188, 7);
            stub(e, &[CONSTRAINT_BASE, CONSTRAINT_INIT]);
            vec![e.mem.alloc(0x10), 0x3000]
        })
        .run()
        .assert_same();
    // The base constraint alone.
    Diff::new(entry!(0x009b_a4a0, run_009b88e0::constraint_construct(Ptr) -> Ptr))
        .setup(|e, _| {
            e.map(0x0126_8188 & !0xfff, 0x1000);
            e.mem.set_u32(0x0126_8188, 7);
            e.register(CONSTRAINT_BASE, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}
