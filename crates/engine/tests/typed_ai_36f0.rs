//! The differential test of the projectile's per-frame work of the AI family
//! (`engine_typed::ai::run_009b36f0`) against its translations: the ray test, the ignored
//! object, the impact, the particle size, the save/load words, the grenade's constructors,
//! flags, update and impact, the vector multiply, the light and collision steps, the bounce,
//! the contact callback and report, the motion setter, the load forwarder, the load byte and
//! the predicate.
//!
//! The world of each test: the objects with their vtables, the doubles of the callees (plain
//! answers that write what the code reads back), and the exe's constants mapped.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::run_009b36f0;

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

#[test]
fn load_game_forward() {
    const TARGET: u32 = 0x009c_52f0;
    Diff::new(entry!(
        0x009b_4cf0,
        run_009b36f0::load_game_forward(Ptr, Ptr)
    ))
    .setup(|e, _| {
        e.register(TARGET, |_, _| Ret::default());
        vec![0x1000, 0x2000]
    })
    .run()
    .assert_same();
}

#[test]
fn base_destruct() {
    const TARGET: u32 = 0x009b_c470;
    Diff::new(entry!(0x009b_3f80, run_009b36f0::base_destruct(Ptr)))
        .setup(|e, _| {
            e.register(TARGET, |_, _| Ret::default());
            vec![0x4000]
        })
        .run()
        .assert_same();
}

#[test]
fn grenade_construct() {
    const PROJECTILE_CONSTRUCT: u32 = 0x009b_bc70;
    const SET_FORM_TYPE: u32 = 0x004f_15a0;
    Diff::new(entry!(0x009b_3fa0, run_009b36f0::grenade_construct(Ptr, u8) -> Ptr))
        .setup(|e, _| {
            stub(e, &[PROJECTILE_CONSTRUCT, SET_FORM_TYPE]);
            let this = e.mem.alloc(0x154);
            e.mem.set_u8(this + 0x150, 0xff);
            vec![this, 0x301]
        })
        .run()
        .assert_same();
}

#[test]
fn predicate() {
    const OBJECT_00978F10: u32 = 0x0097_8f10;
    Diff::new(entry!(0x009b_4d40, run_009b36f0::predicate(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let answer = case.word(0);
            let mut slots = vec![0u32; 0x31c / 4];
            slots[0x318 / 4] = 0x0f00_1318;
            e.put_vtable(0x0f00_0000, &slots);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, 0x0f00_0000);
            e.register_double(0x0f00_1318, move |_, _| ret(answer));
            e.register_double(OBJECT_00978F10, move |_, _| ret(answer));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ignored_object() {
    Diff::new(entry!(0x009b_3cb0, run_009b36f0::ignored_object(Ptr) -> u32))
        .family(&engine_typed::ai::AI)
        .family(&engine_core::typed::leaf::LEAVES)
        .setup(|e, _| {
            let this = e.mem.alloc(0x120);
            e.mem.set_u32(this + 0x11c, 0x77);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn impact() {
    const SHOOTER: u32 = 0x004181e0;
    const IMPACT_ALLOWED: u32 = 0x009c2c80;
    const LIST_IS_EMPTY: u32 = 0x0082_56d0;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const NODE_NEXT: u32 = 0x0072_6070;
    const ADD_IMPACT: u32 = 0x009bf5a0;
    Diff::new(entry!(
        0x009b_3cd0,
        run_009b36f0::impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[LIST_IS_EMPTY, NODE_ITEM, NODE_NEXT])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let which = case.word(0);
        let target_object = object(e, &[(0x100, 0x7100)]);
        e.register(0x7100, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        e.register(SHOOTER, |_, _| ret(0x55));
        e.register(IMPACT_ALLOWED, |_, _| ret(1));
        e.register(LIST_IS_EMPTY, |_, _| ret(0));
        // The list node at +0x88 points at an impact record; the record's first word is
        // the target, its second the next node (none).
        let record = e.mem.alloc(8);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x88, record);
        let target = match which {
            0 | 1 => {
                e.mem.set_u32(record, target_object);
                e.mem.set_u32(target_object + 0x10, u32::from(which == 0));
                target_object
            }
            2 => {
                e.mem.set_u32(record, 0);
                0
            }
            _ => {
                e.mem.set_u32(record, 0x9999);
                target_object
            }
        };
        e.register(NODE_ITEM, |_, a| ret(a[0]));
        e.register(NODE_NEXT, |_, _| ret(0));
        e.register(ADD_IMPACT, |_, _| ret(1));
        vec![this, target, 2, 3, 4, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn particle_size() {
    const IS_KIND_OF: u32 = 0x0043_b300;
    const RTTI_BS_STRIP_PARTICLE_SYSTEM: u32 = 0x0120_2560;
    const RTTI_NI_PSYS_EMITTER: u32 = 0x0120_2540;
    const MODIFIER_COUNT: u32 = 0x004d_7d50;
    const MODIFIER_AT: u32 = 0x004d_7d70;
    const EMITTER_SIZE: u32 = 0x0052_6ac0;
    const CHILD_COUNT: u32 = 0x0043_b480;
    const CHILD_AT: u32 = 0x0043_b4a0;
    const ZERO: u32 = 0x0101_2060;
    Diff::new(entry!(0x009b_3da0, run_009b36f0::particle_size(u32) -> f32))
        .goes_by_address(&[0x009b_3da0])
        .setup(|e, _| {
            e.map(ZERO & !0xfff, 0x1000);
            e.mem.set_u64(ZERO, 0);
            e.register(IS_KIND_OF, |e, a| {
                ret(u32::from(e.mem.u32(a[1] + 0x40) == a[0]))
            });
            e.register(MODIFIER_COUNT, |e, a| ret(e.mem.u32(a[0] + 0x44)));
            e.register(MODIFIER_AT, |e, a| ret(e.mem.u32(a[0] + 0x48 + 4 * a[1])));
            e.register(EMITTER_SIZE, |e, a| st0(f64::from(e.mem.f32(a[0] + 0x60))));
            e.register(0x700c, |e, a| ret(e.mem.u32(a[0] + 0x50)));
            e.register(CHILD_COUNT, |e, a| ret(e.mem.u32(a[0])));
            e.register(CHILD_AT, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
            let emitter = |e: &mut Engine, size: f32| {
                let p = object(e, &[]);
                e.mem.set_u32(p + 0x40, RTTI_NI_PSYS_EMITTER);
                e.mem.set_f32(p + 0x60, size);
                p
            };
            let other = object(e, &[]);
            let small = emitter(e, 2.0);
            let large = emitter(e, 9.0);
            let root = object(e, &[(0xc, 0x700c)]);
            e.mem.set_u32(root + 0x40, RTTI_BS_STRIP_PARTICLE_SYSTEM);
            e.mem.set_u32(root + 0x44, 3);
            for (i, m) in [other, small, large].iter().enumerate() {
                e.mem.set_u32(root + 0x48 + 4 * i as u32, *m);
            }
            let child = object(e, &[(0xc, 0x700c)]);
            e.mem.set_u32(child + 0x40, RTTI_BS_STRIP_PARTICLE_SYSTEM);
            e.mem.set_u32(child + 0x44, 1);
            let middle = emitter(e, 3.0);
            e.mem.set_u32(child + 0x48, middle);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, 1);
            e.mem.set_u32(list + 4, child);
            e.mem.set_u32(root + 0x50, list);
            vec![root]
        })
        .run()
        .assert_same();
}

#[test]
fn save_load_and_init_load() {
    const PROJECTILE_SAVE_GAME: u32 = 0x009c_4ff0;
    const LOAD_GAME_TARGET: u32 = 0x009c_52f0;
    const SAVE_DATA: u32 = 0x0086_5e50;
    const LOAD_DATA: u32 = 0x0086_4980;
    const PROJECTILE_INIT_LOAD: u32 = 0x009c_58e0;
    for which in 0..3u32 {
        let entry = match which {
            0 => entry!(0x009b_3eb0, run_009b36f0::save_game(Ptr, u32)),
            1 => entry!(0x009b_3f00, run_009b36f0::load_game(Ptr, u32)),
            _ => entry!(0x009b_3f50, run_009b36f0::init_load(Ptr, u32)),
        };
        Diff::new(entry)
            .setup(move |e, _| {
                stub(
                    e,
                    &[
                        PROJECTILE_SAVE_GAME,
                        LOAD_GAME_TARGET,
                        SAVE_DATA,
                        LOAD_DATA,
                        PROJECTILE_INIT_LOAD,
                    ],
                );
                let this = e.mem.alloc(0x160);
                e.mem.write(this + 0x150, &[0xcd; 8]);
                vec![this, 0x6000]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn grenade_construct_with() {
    const PROJECTILE_CONSTRUCT_WITH: u32 = 0x009b_bef0;
    const SET_FORM_TYPE: u32 = 0x004f_15a0;
    Diff::new(entry!(
        0x009b_4020,
        run_009b36f0::grenade_construct_with(Ptr, u32, u32, u32, u32, u32, u32, f32, f32) -> Ptr
    ))
    .inputs(&[Input::F32, Input::F32])
    .setup(|e, case| {
        stub(e, &[PROJECTILE_CONSTRUCT_WITH, SET_FORM_TYPE]);
        let this = e.mem.alloc(0x154);
        e.mem.set_u8(this + 0x150, 0xff);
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
fn grenade_set_flags() {
    const SET_FLAG: u32 = 0x005d_e0a0;
    const PROJECTILE_INITIALIZE: u32 = 0x009b_da10;
    const SHOOTER: u32 = 0x004181e0;
    const HAS_FLAG: u32 = 0x00444d00;
    const FIRST: u32 = 0x004f_d360;
    const SECOND: u32 = 0x0097_5300;
    const THIRD: u32 = 0x005d_e080;
    Diff::new(entry!(0x009b_40d0, run_009b36f0::grenade_set_flags(Ptr)))
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let [has, first, second, third] =
                [case.word(0), case.word(1), case.word(2), case.word(3)];
            stub(e, &[SET_FLAG, PROJECTILE_INITIALIZE]);
            e.register(SHOOTER, |_, _| ret(0x55));
            e.register_double(HAS_FLAG, move |_, _| ret(has));
            e.register_double(FIRST, move |_, _| ret(first));
            e.register_double(SECOND, move |_, _| ret(second));
            e.register_double(THIRD, move |_, _| ret(third));
            vec![0x4000]
        })
        .run()
        .assert_same();
}

#[test]
fn attached_reference() {
    Diff::new(entry!(0x009b_4440, run_009b36f0::attached_reference(Ptr) -> u32))
        .family(&engine_typed::ai::AI)
        .inputs(&[Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x104);
            e.mem.set_u32(this + 0x100, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn multiply_vector() {
    Diff::new(entry!(0x009b_4670, run_009b36f0::multiply_vector(Ptr, u32)))
        .family(&engine_typed::ai::AI)
        .setup(|e, _| {
            let a = e.mem.alloc(0x10);
            let b = e.mem.alloc(0x10);
            for i in 0..4u32 {
                e.mem.set_f32(a + 4 * i, 1.0 + i as f32);
                e.mem.set_f32(b + 4 * i, 0.5);
            }
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn set_light_and_collision_step() {
    const SET_LIGHT: u32 = 0x005726e0;
    const PROJECTILE_009C43E0: u32 = 0x009c43e0;
    const HAS_FLAG: u32 = 0x00444d00;
    for which in 0..2u32 {
        let entry = if which == 0 {
            entry!(0x009b_46c0, run_009b36f0::set_light(Ptr))
        } else {
            entry!(0x009b_4700, run_009b36f0::collision_step(Ptr, u32, u8) -> u8)
        };
        Diff::new(entry)
            .setup(move |e, _| {
                stub(e, &[SET_LIGHT, 0x730c]);
                e.register(HAS_FLAG, |_, _| ret(0));
                e.register(0x71d0, |_, _| ret(0x0d00));
                e.register(PROJECTILE_009C43E0, |_, _| ret(0x101));
                let this = object(e, &[(0x1d0, 0x71d0), (0x30c, 0x730c)]);
                if which == 0 {
                    vec![this]
                } else {
                    vec![this, 7, 0x201]
                }
            })
            .run()
            .assert_same();
    }
}

#[test]
fn set_motion_when_asked() {
    const SET_MOTION: u32 = 0x00c6a350;
    const SHOOTER: u32 = 0x004181e0;
    const SECOND: u32 = 0x0097_5300;
    const THIRD: u32 = 0x005d_e080;
    const SHOOTER_FLOAT: u32 = 0x0045_cd80;
    const ZERO: u32 = 0x0101_2060;
    Diff::new(entry!(
        0x009b_4c70,
        run_009b36f0::set_motion_when_asked(Ptr)
    ))
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let [third, second, positive] = [case.word(0), case.word(1), case.word(2)];
        e.map(ZERO & !0xfff, 0x1000);
        e.mem.set_u64(ZERO, 0);
        e.register(SET_MOTION, |_, _| Ret::default());
        e.register(SHOOTER, |_, _| ret(0x55));
        e.register_double(THIRD, move |_, _| ret(third));
        e.register_double(SECOND, move |_, _| ret(second));
        e.register_double(SHOOTER_FLOAT, move |_, _| {
            st0(if positive != 0 { 0.5 } else { 0.0 })
        });
        let this = object(e, &[(0x1d0, 0x71d0)]);
        e.register(0x71d0, |_, _| ret(0x0d00));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn init_load_byte() {
    const PROJECTILE_INIT_LOAD: u32 = 0x009c_58e0;
    Diff::new(entry!(0x009b_4d10, run_009b36f0::init_load_byte(Ptr, u32)))
        .setup(|e, _| {
            e.register(PROJECTILE_INIT_LOAD, |_, _| Ret::default());
            let this = e.mem.alloc(0x160);
            e.mem.set_u8(this + 0x150, 0xcd);
            vec![this, 0x6000]
        })
        .run()
        .assert_same();
}

// ---- The complex per-frame functions ---------------------------------------------------------

fn constants(e: &mut Engine) {
    for page in [
        0x0101_2060, // zero double
        0x0101_2070, // one double
        0x011f_426c, // zero point
        0x011d_ea3c, // player
        0x0101_6970, // float max
        0x0101_2054, // minus one
        0x0101_62c0, // two
        0x011f_2250, // counted array
        0x0101_ff48, // two pi
    ] {
        e.map(page & !0xfff, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f32(0x0101_2054, -1.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.map(0x7e30, 0x100);
    e.mem.set_u64(0x7e30, 0.5f64.to_bits());
    e.mem
        .set_u64(0x0101_ff48, (2.0 * std::f64::consts::PI).to_bits());
}

#[test]
fn grenade_update() {
    const IS_DISABLED: u32 = 0x0044_0d80;
    const AGE: u32 = 0x0088_5bd0;
    const NEXT_KEY: u32 = 0x005d_be10;
    const SHOOTER: u32 = 0x0041_81e0;
    const SHOOTER_WORLD: u32 = 0x004f_d3e0;
    const WATER_AT: u32 = 0x004e_75d0;
    const WATER_TEST: u32 = 0x005e_39b0;
    const SOUND_NAME: u32 = 0x0051_1840;
    const AUDIO_INSTANCE: u32 = 0x0045_3a70;
    const GET_SOUND_HANDLE: u32 = 0x00ad_7480;
    const SOUND_SET_POSITION: u32 = 0x0068_a7d0;
    const SOUND_PLAY: u32 = 0x00ad_8830;
    const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
    const SHOOTER_TEST_A: u32 = 0x0097_5300;
    const SHOOTER_FLOAT: u32 = 0x0045_cd80;
    const SHOOTER_TEST_B: u32 = 0x005d_e080;
    const SETTING_A: u32 = 0x011c_ee0c;
    const SETTING_B: u32 = 0x011c_f534;
    const SETTING_FLOAT: u32 = 0x0040_3e20;
    const PROJECTILE_FORM: u32 = 0x0084_e3a0;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const DATA_HANDLER_TEST: u32 = 0x0046_9860;
    const HAS_FLAG: u32 = 0x0044_4d00;
    const SET_COLLISION_KEY: u32 = 0x00c6_a3d0;
    const PROJECTILE_EXPIRE: u32 = 0x009b_c8f0;
    const PROJECTILE_DETACH: u32 = 0x009b_f190;
    const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
    const CHECK_EXPLOSION: u32 = 0x009c_3190;
    Diff::new(entry!(0x009b_41b0, run_009b36f0::grenade_update(Ptr, f32)))
        .goes_by_address(&[IS_DISABLED, PROJECTILE_FORM])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            constants(e);
            let [disabled, hit_test, has_flag] = [case.word(0), case.word(1), case.word(2)];
            e.register_double(IS_DISABLED, move |_, _| ret(disabled));
            e.register(AGE, |_, _| st0(2.0));
            e.register(NEXT_KEY, |_, _| ret(0x0b));
            e.register(SHOOTER, |_, _| ret(0x55));
            e.register(SHOOTER_WORLD, |_, _| ret(0x66));
            e.register(WATER_AT, |_, a| ret(a[1]));
            e.register(WATER_TEST, |_, _| ret(0));
            e.register(SOUND_NAME, |_, _| ret(0x0a00));
            e.register(AUDIO_INSTANCE, |_, _| ret(0x0b00));
            e.register(GET_SOUND_HANDLE, |_, _| Ret::default());
            e.register(SOUND_SET_POSITION, |_, _| Ret::default());
            e.register(SOUND_PLAY, |_, _| Ret::default());
            e.register(SOUND_HANDLE_DESTRUCT, |_, _| Ret::default());
            e.register(SHOOTER_TEST_A, |_, _| ret(1));
            e.register(SHOOTER_FLOAT, |_, _| st0(1.0));
            e.register(SHOOTER_TEST_B, |_, _| ret(0));
            e.map(SETTING_A & !0xfff, 0x1000);
            e.map(SETTING_B & !0xfff, 0x1000);
            e.mem.set_f32(SETTING_A + 4, 1.5);
            e.mem.set_f32(SETTING_B + 4, 0.0);
            e.register(SETTING_FLOAT, |_, a| ret(a[0] + 4));
            e.register(PROJECTILE_FORM, |_, _| ret(0x0c00));
            e.map(DATA_HANDLER & !0xfff, 0x1000);
            e.register(DATA_HANDLER_TEST, |_, _| ret(1));
            e.register_double(HAS_FLAG, move |_, _| ret(has_flag));
            stub(
                e,
                &[
                    SET_COLLISION_KEY,
                    PROJECTILE_EXPIRE,
                    PROJECTILE_DETACH,
                    SET_LOCATION_ON_REFERENCE,
                    CHECK_EXPLOSION,
                ],
            );
            let this = object(e, &[(0x1d0, 0x71d0), (0x1f4, 0x71f4), (0x2bc, 0x7100)]);
            let attached = object(e, &[(0x1f4, 0x71f4)]);
            e.mem.set_u32(this + 0x100, attached);
            e.register(0x71d0, |_, _| ret(0x0d00));
            e.register(0x71f4, |_, a| ret(a[0] + 0x40));
            e.register(0x7100, |_, _| st0(1.5));
            let _ = hit_test;
            vec![this, 0.25f32.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn grenade_impact() {
    const ARRAY_COUNT: u32 = 0x0044_ddc0;
    const GET_COLLISION_OBJECT: u32 = 0x0043_b610;
    const RIGID_BODY: u32 = 0x006f_a820;
    const BODY_WORD: u32 = 0x0051_7630;
    const BODY_TEST: u32 = 0x00c8_cce0;
    const VECTOR_SET: u32 = 0x004b_4d50;
    const BODY_VECTOR: u32 = 0x0056_0d80;
    const BODY_SET_VECTOR: u32 = 0x0056_1690;
    const SHOOTER: u32 = 0x0041_81e0;
    const IMPACT_ALLOWED: u32 = 0x009c2c80;
    const ADD_IMPACT: u32 = 0x009bf5a0;
    const LIST_IS_EMPTY: u32 = 0x0082_56d0;
    const AGE: u32 = 0x0088_5bd0;
    const ADD_VELOCITY: u32 = 0x0062_b8d0;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const COUNTED_ARRAY: u32 = 0x011f_2250;
    const PLAYER: u32 = 0x011d_ea3c;
    const SCALE_FLOAT: u32 = 0x0101_77e8;
    const HUNDRED: u32 = 0x0101_7a40;
    const TENTH: u32 = 0x0101_ffa0;
    Diff::new(entry!(
        0x009b_4460,
        run_009b36f0::grenade_impact(Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[ARRAY_COUNT, NODE_ITEM, LIST_IS_EMPTY])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        constants(e);
        let target_present = case.word(0) != 0;
        e.mem.set_u32(COUNTED_ARRAY + 8, 4);
        e.register(ARRAY_COUNT, |e, a| ret(e.mem.u32(a[0] + 8)));
        e.register(GET_COLLISION_OBJECT, |_, _| ret(0x0e00));
        e.register(RIGID_BODY, |_, _| ret(0x0f00));
        e.register(BODY_WORD, |_, _| ret(0x31));
        e.register(BODY_TEST, |e, a| ret(u32::from(e.mem.u32(a[0]) == 0x31)));
        e.map(SCALE_FLOAT & !0xfff, 0x2000);
        e.mem.set_f32(SCALE_FLOAT, 0.9);
        e.mem.set_u64(HUNDRED, 100.0f64.to_bits());
        e.map(TENTH & !0xfff, 0x1000);
        e.mem.set_u64(TENTH, f64::from(0.1f32).to_bits());
        e.register(0x7008, |_, a| ret(if a[1] == 0x23 { 30 } else { 0 }));
        e.register(VECTOR_SET, |e, a| {
            for i in 0..4 {
                e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
            }
            Ret::default()
        });
        let vector = e.mem.alloc(0x10);
        for (i, v) in [1.0f32, 2.0, 4.0, 8.0].iter().enumerate() {
            e.mem.set_f32(vector + 4 * i as u32, *v);
        }
        e.register_double(BODY_VECTOR, move |_, _| ret(vector));
        e.register(SHOOTER, |_, _| ret(0x55));
        e.register(IMPACT_ALLOWED, |_, _| ret(1));
        e.register(ADD_IMPACT, |_, _| ret(1));
        e.register(LIST_IS_EMPTY, |_, _| ret(1));
        e.register(AGE, |_, _| st0(0.0));
        e.register(NODE_ITEM, |_, a| ret(a[0]));
        stub(e, &[BODY_SET_VECTOR, ADD_VELOCITY]);
        let player = e.mem.alloc(0xa8);
        let owner_table = e.mem.alloc(0x10);
        e.mem.set_u32(owner_table + 8, 0x7008);
        e.mem.set_u32(player + 0xa4, owner_table);
        e.mem.set_u32(PLAYER, player);
        let this = object(e, &[(0x1d0, 0x71d0)]);
        e.mem.set_u32(0x71d0 + 0, 0);
        let target = object(e, &[(0x100, 0x7100)]);
        e.mem.set_u32(target + 0x10, 1);
        e.register(0x71d0, |_, _| ret(0x0d00));
        e.register(0x7100, |e, a| ret(e.mem.u32(a[0] + 0x10)));
        let target_word = if target_present { target } else { 0 };
        vec![this, target_word, 2, 3, 4, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn bounce_grenade() {
    const LIST_IS_EMPTY: u32 = 0x0082_56d0;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const PAUSE_OWNER: u32 = 0x011d_e45c;
    const IS_PAUSED: u32 = 0x0047_c850;
    const NODE_FLOAT: u32 = 0x0087_ce50;
    const POINT_SCALED: u32 = 0x0045_bb20;
    const POINT_ADD: u32 = 0x0043_9e90;
    const POINT_SUBTRACT: u32 = 0x0043_9ef0;
    const FLOAT_TIMES_POINT: u32 = 0x004a_3760;
    const WORLD_ROTATE: u32 = 0x0046_1130;
    const DOT: u32 = 0x004b_6190;
    const SHOOTER: u32 = 0x0041_81e0;
    const SHOOTER_VALUE_A: u32 = 0x0069_ef80;
    const SHOOTER_VALUE_B: u32 = 0x006d_2c20;
    Diff::new(entry!(0x009b_4740, run_009b36f0::bounce(Ptr) -> bool))
        .goes_by_address(&[LIST_IS_EMPTY, NODE_ITEM, DOT])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            constants(e);
            let paused = case.word(0) != 0;
            e.register(LIST_IS_EMPTY, |_, _| ret(0));
            e.register(NODE_ITEM, |_, a| ret(a[0]));
            e.register_double(IS_PAUSED, move |_, _| ret(u32::from(paused)));
            e.register(NODE_FLOAT, |_, _| st0(0.5));
            e.register(POINT_SCALED, |_, a| ret(a[1]));
            e.register(POINT_ADD, |_, a| ret(a[1]));
            e.register(POINT_SUBTRACT, |_, a| ret(a[1]));
            e.register(FLOAT_TIMES_POINT, |_, a| ret(a[0]));
            e.register(WORLD_ROTATE, |_, a| ret(a[0] + 0x68));
            e.register(DOT, |_, _| st0(0.25));
            e.register(SHOOTER, |_, _| ret(0x55));
            e.register(SHOOTER_VALUE_A, |_, _| st0(3.0));
            e.register(SHOOTER_VALUE_B, |_, _| st0(2.0));
            stub(
                e,
                &[
                    0x00c6_9f50,
                    0x0044_0460,
                    0x0043_d410,
                    0x00a5_9c60,
                    0x0043_9f50,
                    0x0043_9180,
                    0x0052_5340,
                    0x0062_b8d0,
                ],
            );
            let this = object(e, &[(0x1d0, 0x71d0)]);
            e.register(0x71d0, |_, _| ret(0x0d00));
            let impact = e.mem.alloc(0x30);
            e.mem.set_u32(this + 0x88, impact);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn contact_callback() {
    const COLLIDABLE_WORD: u32 = 0x0062_4020;
    const COLLIDABLE_OBJECT: u32 = 0x004b_59f0;
    const OBJECT_OWNER: u32 = 0x004b_5a20;
    const ARRAY_COUNT: u32 = 0x0044_ddc0;
    const FIND_REFERENCE: u32 = 0x0056_f930;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const MEMBER_AT_10: u32 = 0x0046_0140;
    const NODE_NEXT: u32 = 0x0072_6070;
    const COPY_POINT: u32 = 0x0045_8620;
    Diff::new(entry!(
        0x009b_4950,
        run_009b36f0::contact_callback(Ptr, u32)
    ))
    .goes_by_address(&[ARRAY_COUNT, NODE_ITEM, NODE_NEXT])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        constants(e);
        let first_asks = case.word(0) != 0;
        let second_asks = case.word(1) != 0;
        e.register(COLLIDABLE_WORD, |e, a| ret(e.mem.u32(a[0])));
        e.register(COLLIDABLE_OBJECT, |_, a| ret(a[0] + 0x10));
        e.register(OBJECT_OWNER, |_, a| ret(a[0] + 0x20));
        e.register(ARRAY_COUNT, |e, a| ret(e.mem.u32(a[0] + 8)));
        e.register(FIND_REFERENCE, |e, a| ret(e.mem.u32(a[0])));
        e.register(NODE_ITEM, |_, a| ret(a[0] + 0x4));
        e.register(MEMBER_AT_10, |_, a| ret(a[0] + 0x10));
        e.register(NODE_NEXT, |_, a| ret(a[0] + 1));
        stub(e, &[COPY_POINT, 0x0043_9180, 0x732c]);
        e.register(0x7224, |e, a| ret(e.mem.u32(a[0] + 0x20)));
        e.register(0x7100, |e, a| ret(e.mem.u32(a[0] + 0x24)));
        let reference = |e: &mut Engine, asks: bool| {
            let r = object(e, &[(0x224, 0x7224), (0x100, 0x7100)]);
            e.mem.set_u32(r + 0x20, u32::from(asks));
            e.mem.set_u32(r + 0x24, 1);
            let node = e.mem.alloc(4);
            e.mem.set_u32(node, r);
            let word = e.mem.alloc(0x40);
            e.mem.set_u32(word + 0x30 + 8, node);
            let collidable = e.mem.alloc(4);
            e.mem.set_u32(collidable, word);
            collidable
        };
        let first_collidable = reference(e, first_asks);
        let second_collidable = reference(e, second_asks);
        let contact = e.mem.alloc(0x24);
        e.mem.set_u32(contact, first_collidable);
        e.mem.set_u32(contact + 4, second_collidable);
        e.mem.set_u32(contact + 0x10, 0x3000);
        let this = object(e, &[(0x32c, 0x732c)]);
        vec![this, contact]
    })
    .run()
    .assert_same();
}

#[test]
fn contact_report() {
    const CONTACT_NODE: u32 = 0x0081_0660;
    const FIND_REFERENCE: u32 = 0x0056_f930;
    const CONTACT_SHAPE: u32 = 0x0062_1a90;
    const MEMBER_AT_10: u32 = 0x0046_0140;
    Diff::new(entry!(
        0x009b_4bf0,
        run_009b36f0::contact_report(Ptr, u32, u32, u32, u32, u32, u32, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let argument = case.word(0);
        e.register(CONTACT_NODE, |_, a| ret(a[0] + 1));
        e.register(FIND_REFERENCE, |_, a| ret(a[0] + 0x100));
        e.register(CONTACT_SHAPE, |_, _| ret(0x2000));
        e.register(MEMBER_AT_10, |_, a| ret(a[0] + 0x10));
        e.map(0x7e00, 0x100);
        e.register(0x732c, |e, a| {
            let first = e.mem.bytes(a[2], 0xc);
            let second = e.mem.bytes(a[3], 0xc);
            e.mem.write(0x7e00, &first);
            e.mem.write(0x7e0c, &second);
            Ret::default()
        });
        let this = object(e, &[(0x32c, 0x732c)]);
        vec![this, argument, 1, 2, 3, 4, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn ray_test() {
    const PARENT_CELL: u32 = 0x008d_6f30;
    const CELL_WORLD: u32 = 0x0045_43c0;
    const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
    const GET_LOOKING: u32 = 0x0093_1d70;
    const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
    const SOURCE_OBJECT: u32 = 0x0087_4480;
    const NEXT_KEY: u32 = 0x005d_be10;
    const RAY_VALUE_004A4240: u32 = 0x004a_4240;
    const SHOOTER: u32 = 0x0041_81e0;
    const SHOOTER_VALUE_009A7C40: u32 = 0x009a_7c40;
    const OWN_VALUE_00645CE0: u32 = 0x0064_5ce0;
    const LENGTH_00979260: u32 = 0x0097_9260;
    const LENGTH_00508070: u32 = 0x0050_8070;
    const POINT_SCALED: u32 = 0x0045_bb20;
    const POINT_ADD: u32 = 0x0043_9e90;
    const POINT_SUBTRACT: u32 = 0x0043_9ef0;
    const RAY_HIT_TEST: u32 = 0x009c_0d80;
    const DEBUG_SETTING: u32 = 0x011f_20ec;
    const SETTING_BYTE: u32 = 0x0040_8d60;
    const RAY_HIT: u32 = 0x0063_2ce0;
    const COLOR_CONSTRUCT: u32 = 0x0041_4430;
    const DEBUG_LINE: u32 = 0x004b_3890;
    const DEBUG_TIME_SETTING: u32 = 0x011f_210c;
    const SETTING_FLOAT: u32 = 0x0040_3e20;
    const TES: u32 = 0x011d_ea10;
    const PLAYER: u32 = 0x011d_ea3c;
    const NODE_ITEM: u32 = 0x0068_15c0;
    const ARRAY_COUNT: u32 = 0x0044_ddc0;
    Diff::new(entry!(0x009b_36f0, run_009b36f0::ray_test(Ptr) -> bool))
        .goes_by_address(&[NODE_ITEM, ARRAY_COUNT, 0x0055_9450])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            constants(e);
            let hit = case.word(0) != 0;
            e.register(PARENT_CELL, |e, a| ret(e.mem.u32(a[0] + 0x1f0)));
            e.register(CELL_WORLD, |e, a| ret(e.mem.u32(a[0])));
            e.register(MATRIX_MULTIPLY, |_, a| ret(a[1]));
            e.register(GET_LOOKING, |_, _| st0(0.5));
            e.register(GET_CHAR_CONTROLLER, |_, _| ret(0));
            e.register(SOURCE_OBJECT, |_, _| ret(0));
            e.register(NEXT_KEY, |_, _| ret(0x0b));
            e.register(NODE_ITEM, |_, a| ret(a[0]));
            e.register(ARRAY_COUNT, |_, _| ret(0));
            e.register(0x0055_9450, |_, _| ret(0));
            e.register(RAY_VALUE_004A4240, |_, _| st0(4.0));
            e.register(SHOOTER, |_, _| ret(0x55));
            e.register(SHOOTER_VALUE_009A7C40, |_, _| st0(3.0));
            e.register(OWN_VALUE_00645CE0, |_, _| st0(2.0));
            e.register(LENGTH_00979260, |_, _| st0(10.0));
            e.register(LENGTH_00508070, |_, _| st0(4.0));
            e.register(POINT_SCALED, |_, a| ret(a[1]));
            e.register(POINT_ADD, |_, a| ret(a[1]));
            e.register(POINT_SUBTRACT, |_, a| ret(a[1]));
            e.register_double(RAY_HIT_TEST, move |_, _| ret(u32::from(hit)));
            e.map(DEBUG_SETTING & !0xfff, 0x1000);
            e.register(SETTING_BYTE, |_, a| ret(a[0] + 0x10));
            e.register(RAY_HIT, |_, _| ret(1));
            e.register(COLOR_CONSTRUCT, |_, a| ret(a[0]));
            e.register(DEBUG_LINE, |_, _| ret(0x0c00));
            e.map(DEBUG_TIME_SETTING & !0xfff, 0x1000);
            e.register(SETTING_FLOAT, |_, a| ret(a[0] + 4));
            e.map(TES & !0xfff, 0x1000);
            e.register(0x7100, |_, _| st0(1.5));
            e.register(0x71f4, |_, a| ret(a[0] + 0x40));
            e.register(0x70c8, |_, _| ret(1));
            stub(
                e,
                &[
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
                    0x009c_3f90,
                    0x0045_8e20,
                    0x0040_1050,
                    0x008c_71b0,
                    0x004a_39f0,
                    0x0059_ce80,
                    0x0050_0a20,
                ],
            );
            let this = object(e, &[(0x2bc, 0x7100), (0x1f4, 0x71f4)]);
            for (i, v) in [1.0f32, 2.0, 3.0].iter().enumerate() {
                e.mem.set_f32(this + 0x40 + 4 * i as u32, *v);
            }
            let world = object(e, &[(0xc8, 0x70c8)]);
            let cell = e.mem.alloc(4);
            e.mem.set_u32(cell, world);
            e.mem.set_u32(this + 0x1f0, cell);
            let player = e.mem.alloc(0x200);
            e.mem.set_u32(player + 0x1f0, cell);
            e.mem.set_u32(PLAYER, player);
            vec![this]
        })
        .run()
        .assert_same();
}
