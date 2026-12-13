//! The differential test of the projectile set-up helpers of the AI family
//! (`engine_typed::ai::run_009b30b0`, `run_009baee0`) against their translations: the value
//! comparison through slot 3 and its getter, the constant 2, the two deleting destructors, the
//! flame projectile's constructors, flag set-up, rotation and impact clear, and the muzzle
//! flash's entry test and model refresh.
//!
//! The world of each test: the objects with their vtables, the doubles of the callees (plain
//! answers that write what the code reads back), and the exe's float constants where the code
//! reads them.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{run_009b30b0, run_009baee0, AI};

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
fn compare_slot_3() {
    const FLOAT_SLOT_GETTER: u32 = 0x0056_0d30;
    const RESULT_FROM_BOOL: u32 = 0x0062_2570;
    Diff::new(entry!(
        0x009b_30b0,
        run_009b30b0::compare_slot_3(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        e.register(FLOAT_SLOT_GETTER, |_, a| ret(a[0] + 0x40 + 4 * a[1]));
        e.register(RESULT_FROM_BOOL, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let one = e.mem.alloc(0x80);
        let two = e.mem.alloc(0x80);
        e.mem.set_u32(one + 0x10 + 0x40 + 12, case.f32(0).to_bits());
        e.mem.set_u32(two + 0x10 + 0x40 + 12, case.f32(1).to_bits());
        let result = e.mem.alloc(4);
        vec![one, result, two]
    })
    .run()
    .assert_same();
}

#[test]
fn slot_3() {
    const FLOAT_SLOT_GETTER: u32 = 0x0056_0d30;
    Diff::new(entry!(0x009b_3100, run_009b30b0::slot_3(Ptr) -> f32))
        .family(&AI)
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.register(FLOAT_SLOT_GETTER, |_, a| ret(a[0] + 0x40 + 4 * a[1]));
            let object = e.mem.alloc(0x80);
            e.mem
                .set_u32(object + 0x10 + 0x40 + 12, case.f32(0).to_bits());
            vec![object]
        })
        .run()
        .assert_same();
}

#[test]
fn constant_two() {
    Diff::new(entry!(0x009b_3120, run_009b30b0::constant_two(Ptr) -> u32))
        .family(&AI)
        .setup(|e, _| vec![e.mem.alloc(4)])
        .run()
        .assert_same();
}

#[test]
fn flame_scalar_deleting_destructor() {
    const RELEASE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009b_3130,
        run_009b30b0::flame_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family_with_doubles(&AI)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        stub(e, &[0x009b_c470, RELEASE]);
        let this = e.mem.alloc(0x20);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn havok_object_scalar_deleting_destructor() {
    const RELEASE: u32 = 0x0040_1030;
    Diff::new(entry!(
        0x009b_3490,
        run_009b30b0::havok_object_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.register(RELEASE, |_, _| Ret::default());
        e.map(0x7000, 0x1000);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x1c, 0x7000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn flame_construct() {
    const PROJECTILE_CONSTRUCT: u32 = 0x009b_bc70;
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(0x009b_3160, run_009b30b0::flame_construct(Ptr, u8) -> Ptr))
        .family_with_doubles(&AI)
        .inputs(&[Input::Of(&[0, 1, 0x101])])
        .setup(|e, case| {
            stub(e, &[PROJECTILE_CONSTRUCT, SET_KIND]);
            let this = e.mem.alloc(0x160);
            e.mem.write(this + 0x150, &[0xcd; 8]);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn flame_construct_with() {
    const PROJECTILE_CONSTRUCT_WITH: u32 = 0x009b_bef0;
    const SET_KIND: u32 = 0x004f_15a0;
    Diff::new(entry!(
        0x009b_31f0,
        run_009b30b0::flame_construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
    ))
    .family_with_doubles(&AI)
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        stub(e, &[PROJECTILE_CONSTRUCT_WITH, SET_KIND]);
        let this = e.mem.alloc(0x160);
        e.mem.write(this + 0x150, &[0xcd; 8]);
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
fn flame_set_flags() {
    const SET_FLAG: u32 = 0x005d_e0a0;
    const PROJECTILE_INITIALIZE: u32 = 0x009b_da10;
    Diff::new(entry!(0x009b_32b0, run_009b30b0::flame_set_flags(Ptr)))
        .family_with_doubles(&AI)
        .setup(|e, _| {
            stub(e, &[SET_FLAG, PROJECTILE_INITIALIZE]);
            vec![e.mem.alloc(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn flame_update_rotation() {
    const SOURCE_OBJECT: u32 = 0x0087_4480;
    const POINT_CONSTRUCT: u32 = 0x0043_d410;
    const WORLD_ROTATE: u32 = 0x0046_1130;
    const MATRIX_INVERSE: u32 = 0x004b_45b0;
    const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
    const EXTENT_SCALE: u32 = 0x0106_b9e8;
    Diff::new(entry!(
        0x009b_3320,
        run_009b30b0::flame_update_rotation(Ptr)
    ))
    .family(&AI)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        e.map(EXTENT_SCALE & !0xfff, 0x1000);
        e.mem.set_u64(EXTENT_SCALE, 0.5f64.to_bits());
        e.put_vtable(0x7000, &vec![0x7100; 0x210 / 4]);
        e.mem.set_u32(0x7000 + 0x1d0, 0x71d0);
        e.mem.set_u32(0x7000 + 0x20c, 0x720c);
        e.mem.set_u32(0x7000 + 0xb8, 0x70b8);
        let this = e.mem.alloc(0x160);
        let node = e.mem.alloc(0x100);
        let object = e.mem.alloc(0x100);
        let emitter = e.mem.alloc(0x40);
        for p in [this, node, object] {
            e.mem.set_u32(p, 0x7000);
        }
        e.mem.set_u32(this + 0x158, node);
        e.mem.set_u32(this + 0x15c, object);
        e.register(0x71d0, |e, a| ret(e.mem.u32(a[0] + 0x158)));
        e.register(0x720c, |e, a| ret(e.mem.u32(a[0] + 0x80)));
        e.register(0x70b8, |_, _| Ret::default());
        e.register(0x7100, |_, _| Ret::default());
        e.register(SOURCE_OBJECT, |e, a| ret(e.mem.u32(a[0] + 0x15c)));
        stub(e, &[POINT_CONSTRUCT, WORLD_ROTATE, MATRIX_INVERSE]);
        e.register(MATRIX_MULTIPLY, |e, a| {
            for i in 0..9 {
                e.mem.set_u32(a[1] + 4 * i, 0x200 + i);
            }
            ret(a[1])
        });
        // The extent comes from the real particle size: a strip particle system with one
        // emitter of size 5.0 under the node.
        e.map(0x0101_2060 & !0xfff, 0x1000);
        e.mem.set_u64(0x0101_2060, 0);
        e.mem.set_u32(node + 0x40, 0x0120_2560);
        e.mem.set_u32(node + 0x44, 1);
        e.mem.set_u32(node + 0x48, emitter);
        e.register(0x0043_b300, |e, a| {
            ret(u32::from(e.mem.u32(a[1] + 0x40) == a[0]))
        });
        e.register(0x004d_7d50, |e, a| ret(e.mem.u32(a[0] + 0x44)));
        e.register(0x004d_7d70, |e, a| ret(e.mem.u32(a[0] + 0x48 + 4 * a[1])));
        e.register(0x0052_6ac0, |_, _| st0(5.0));
        if case.word(0) != 0 {
            let source = e.mem.alloc(0x100);
            e.mem.set_u32(object + 0x80, source);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn flame_clear_impacts() {
    const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
    const PROJECTILE_CLEAR_IMPACTS: u32 = 0x009c_2ff0;
    const RELEASE: u32 = 0x0040_1030;
    Diff::new(entry!(0x009b_3400, run_009b30b0::flame_clear_impacts(Ptr)))
        .family_with_doubles(&AI)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(LIST_REMOVE_HEAD, |e, a| {
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                Ret::default()
            });
            e.register(PROJECTILE_CLEAR_IMPACTS, |_, _| Ret::default());
            e.register(RELEASE, |_, _| Ret::default());
            let this = e.mem.alloc(0x160);
            e.map(0x5000, 0x1000);
            e.mem.set_u32(this + 0x88, 0x5000);
            e.mem.set_u8(this + 0x90, 1);
            e.mem.set_f32(this + 0x150, 2.0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn object_entry() {
    const HAS_FLAG: u32 = 0x004f_d420;
    const GET_ENTRY: u32 = 0x006a_b360;
    Diff::new(entry!(0x009b_aee0, run_009baee0::object_entry(Ptr) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0, 0x5000, 0x5100])])
        .setup(|e, case| {
            e.register(HAS_FLAG, |_, a| {
                ret(if a[0] == 0x5000 { 0x101 } else { 0x100 })
            });
            e.register(GET_ENTRY, |_, a| ret(a[0] + 1));
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0x14, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_test() {
    const HAS_FLAG: u32 = 0x004f_d420;
    Diff::new(entry!(0x009b_af30, run_009baee0::flag_test(Ptr) -> u32))
        .family(&AI)
        .inputs(&[Input::Of(&[0x5000, 0x6000])])
        .setup(|e, case| {
            e.register(HAS_FLAG, |_, a| ret(a[0] + a[1]));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn refresh_model() {
    const GET_ENTRY: u32 = 0x006a_b360;
    const ENTRY_HAS_MODEL: u32 = 0x0048_cee0;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const LOAD_FILE: u32 = 0x0044_7080;
    const CLONE: u32 = 0x00a5_d680;
    const SET_NODE: u32 = 0x0066_b0d0;
    const REMOVE_HAVOK: u32 = 0x0062_bc10;
    const POSITION_3D: u32 = 0x009b_b240;
    const AFTER_POSITION: u32 = 0x009b_b7f0;
    const FLAG_TEST: u32 = 0x009b_af30;
    const START_ANIMATIONS: u32 = 0x00a6_d2d0;
    const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
    const MAKE_UPDATE: u32 = 0x0043_d410;
    const NODE_UPDATE: u32 = 0x00a5_9c60;
    const GAME_TIME: u32 = 0x011c_3c08;
    const TIME_STEP: u32 = 0x0109_0008;
    Diff::new(entry!(0x009b_af50, run_009baee0::refresh_model(Ptr, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[FLAG_TEST, 0x009b_aee0])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(GAME_TIME & !0xfff, 0x1000);
            e.map(TIME_STEP & !0xfff, 0x1000);
            e.map(MODEL_LOADER & !0xfff, 0x1000);
            e.mem.set_u32(GAME_TIME, 2.0f32.to_bits());
            e.mem.set_f64(TIME_STEP, 0.5);
            e.mem.set_u32(MODEL_LOADER, 0x6600);
            let entry_object = e.mem.alloc(4);
            e.put_vtable(0x0150_0000, &[0; 8]);
            e.mem.set_u32(0x0150_0014, 0x0150_1000);
            e.register(0x0150_1000, |_, _| ret(0x6700));
            e.mem.set_u32(entry_object, 0x0150_0000);
            e.register(FLAG_TEST, |_, _| ret(1));
            e.register_double(GET_ENTRY, move |_, _| ret(entry_object));
            let has_model = case.word(0);
            e.register_double(ENTRY_HAS_MODEL, move |_, _| ret(has_model));
            e.register(LOAD_FILE, |_, _| ret(0x6800));
            e.register(CLONE, |_, a| ret(a[0] + 1));
            e.register(SET_NODE, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            stub(
                e,
                &[
                    REMOVE_HAVOK,
                    POSITION_3D,
                    AFTER_POSITION,
                    START_ANIMATIONS,
                    UPDATE_PROPERTIES,
                    MAKE_UPDATE,
                ],
            );
            e.register(NODE_UPDATE, |e, a| ret(e.mem.u32(a[1])));
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0x14, 0x5000);
            vec![this, 0x77]
        })
        .run()
        .assert_same();
}
