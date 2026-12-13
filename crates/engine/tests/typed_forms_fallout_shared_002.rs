//! The differential tests of the `fallout shared` functions of forms-002
//! (`engine_typed::forms::{actionpoints, actorcause, aiformulas, bgsacousticspace, bgsaddonnode,
//! bgsammoform, bgsbipedmodellist, bgsbodypart, bgsbodypartdata, bgscamerapath,
//! bgscamerapathmanager}`) against their translations: one `Diff` per registered function, each
//! in a `#[test]`, with the fixtures built from scratch.
//!
//! A world maps the unit's globals and the pages its tables live on; callees outside the batch
//! are doubles, and the functions the native code reaches through `typed_call!` are named
//! families (`forms` and the leaves), so their real code runs on the direct run.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::forms::{
    actionpoints, actorcause, aiformulas, bgsacousticspace, bgsaddonnode, bgsammoform,
    bgsbipedmodellist, bgsbodypart, bgsbodypartdata, bgscamerapath, bgscamerapathmanager, FORMS,
};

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

/// Every test names the two families its native code calls through `typed_call!`: the forms
/// family itself and the leaves.
trait Cases {
    fn cases(self) -> Diff;
}

impl Cases for Diff {
    fn cases(self) -> Diff {
        self.family_with_doubles(&FORMS).family(&leaf::LEAVES)
    }
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register_double(address, |_, _| Ret::default());
    }
}

// ---------------------------------------------------------------------------
// actionpoints
// ---------------------------------------------------------------------------

const SETTING_FLOAT: u32 = 0x0040_3e20;
const SETTING_WORD: u32 = 0x0040_3df0;
const COST_TABLE: u32 = 0x0119_baf8;
const WORD_TABLE: u32 = 0x0119_bb50;
const RUN_AND_GUN: u32 = 0x011d_5f88;
const RESTORE_RATE: u32 = 0x011d_5ff4;
const WEAPON_BYTE_F4: u32 = 0x0044_6390;
const WEAPON_FLOAT_138: u32 = 0x0082_1660;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const ENTRY_ACTOR: u32 = 0x011d_ea3c;
const DEFAULT_WEAPON: u32 = 0x011c_a278;

/// Maps action points' globals and tables, the setting accessors and the weapon getters; the
/// entry point doubles the cost it is given.
fn ap_world(e: &mut Engine) {
    for page in [0x0119_b000, 0x011d_5000, 0x011d_e000, 0x011c_a000] {
        e.map(page, 0x1000);
    }
    e.register_double(SETTING_FLOAT, |_, a| ret(a[0] + 4));
    e.register_double(SETTING_WORD, |e, a| {
        ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 4) })
    });
    e.register_double(WEAPON_BYTE_F4, |e, a| ret(u32::from(e.mem.u8(a[0] + 0xf4))));
    e.register_double(WEAPON_FLOAT_138, |e, a| {
        st0(f64::from(e.mem.f32(a[0] + 0x138)))
    });
    e.register_double(HANDLE_ENTRY_POINT, |e, a| {
        let cost = e.mem.f32(a[3]);
        e.mem.set_f32(a[3], cost * 2.0);
        Ret::default()
    });
    e.mem.set_u32(ENTRY_ACTOR, 0x0bad_0001);
    e.mem.set_u32(DEFAULT_WEAPON, 0x0bad_0002);
}

/// A cost setting holding `cost` in every entry of the cost table.
fn ap_costs(e: &mut Engine, cost: f32) {
    let setting = e.mem.alloc(0xc);
    e.mem.set_f32(setting + 4, cost);
    for action in 0..0x16u32 {
        e.mem.set_u32(COST_TABLE + action * 4, setting);
    }
}

#[test]
fn ap_0066dba0_attack_action() {
    Diff::new(entry!(
        0x0066_dba0,
        actionpoints::action_points_get_attack_action(i32) -> i32
    ))
    .cases()
    .inputs(&[Input::Of(&[
        0,
        1,
        2,
        3,
        4,
        5,
        7,
        8,
        9,
        10,
        11,
        12,
        13,
        14,
        0x16,
        0xffff_ffff,
    ])])
    .run()
    .assert_same();
}

#[test]
fn ap_0066dc70_cost() {
    Diff::new(entry!(0x0066_dc70, actionpoints::fn_0066dc70(i32) -> f32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 3, 0x15, 0x16, 0xffff_ffff])])
        .setup(|e, case| {
            let w0 = case.word(0);
            ap_world(e);
            ap_costs(e, 25.0);
            let nan = e.mem.alloc(0xc);
            e.mem.set_f32(nan + 4, f32::from_bits(0x7f80_0001));
            e.mem.set_u32(COST_TABLE + 4, nan);
            vec![w0]
        })
        .run()
        .assert_same();
}

#[test]
fn ap_0066dca0_scaled_cost() {
    Diff::new(entry!(0x0066_dca0, actionpoints::fn_0066dca0(i32, bool) -> f32))
        .cases()
        .inputs(&[Input::Of(&[0, 2, 0x16]), Input::Flag])
        .setup(|e, case| {
            let w0 = case.word(0);
            let w1 = case.word(1);
            ap_world(e);
            ap_costs(e, 20.0);
            e.mem.set_f32(RUN_AND_GUN + 4, 1.5);
            vec![w0, w1]
        })
        .float_sweep(16)
        .run()
        .assert_same();
}

#[test]
fn ap_0066dce0_weapon_cost() {
    Diff::new(entry!(
        0x0066_dce0,
        actionpoints::action_points_get_weapon_attack_action_points(Ptr) -> f32
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        ap_world(e);
        ap_costs(e, 30.0);
        if w0 == 0 {
            return vec![0];
        }
        let weapon = e.mem.alloc(0x140);
        e.mem.set_u8(weapon + 0xf4, 4);
        if w0 == 2 {
            // Bit 3 at +0x12C: the weapon's own float, a signalling NaN.
            e.mem.set_u32(weapon + 0x12c, 8);
            e.mem.set_f32(weapon + 0x138, f32::from_bits(0x7f80_0005));
        }
        vec![weapon]
    })
    .float_sweep(16)
    .run()
    .assert_same();
}

#[test]
fn ap_0066dd80_flag_bit_three() {
    Diff::new(entry!(0x0066_dd80, actionpoints::fn_0066dd80(Ptr) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let weapon = e.mem.alloc(0x140);
            e.mem.set_u32(weapon + 0x12c, 0xf7);
            vec![weapon]
        })
        .run()
        .assert_same();
}

#[test]
fn ap_0066dda0_restore_rate() {
    Diff::new(entry!(0x0066_dda0, actionpoints::fn_0066dda0() -> f32))
        .cases()
        .inputs(&[])
        .setup(|e, _| {
            ap_world(e);
            e.mem.set_f32(RESTORE_RATE + 4, f32::from_bits(0x7f80_0001));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ap_0066ddc0_word_setting() {
    Diff::new(entry!(0x0066_ddc0, actionpoints::fn_0066ddc0(i32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 9, 0x15, 0x16])])
        .setup(|e, case| {
            let w0 = case.word(0);
            ap_world(e);
            let setting = e.mem.alloc(0xc);
            e.mem.set_u32(setting + 4, 77 + w0);
            for action in 0..0x16u32 {
                e.mem.set_u32(WORD_TABLE + action * 4, setting);
            }
            vec![w0]
        })
        .run()
        .assert_same();
}

#[test]
fn ap_0066dde0_is_attack_action() {
    Diff::new(entry!(
        0x0066_dde0,
        actionpoints::action_points_is_attack_action(u32) -> bool
    ))
    .cases()
    .inputs(&[Input::Word])
    .run()
    .assert_same();
}

#[test]
fn ap_0066de30_is_melee_attack_action() {
    Diff::new(entry!(
        0x0066_de30,
        actionpoints::action_points_is_melee_attack_action(u32) -> bool
    ))
    .cases()
    .inputs(&[Input::Word])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// aiformulas
// ---------------------------------------------------------------------------

const SETTING_VALUE: u32 = 0x0040_3e20;
const FLOAT_STEP_00406CE0: u32 = 0x0040_6ce0;
const FLOAT_STEP_004E4450: u32 = 0x004e_4450;
const ACCEPTS_ACTOR_VALUE: u32 = 0x0047_f060;
const ENTRY_00643BF0: u32 = 0x0064_3bf0;
const GET_CLAMPED_ACTOR_FLOAT_VALUE: u32 = 0x0066_ef50;
const CLAMP_ACTOR_VALUE: u32 = 0x0066_f190;
const ACTOR_GET_CLASS: u32 = 0x0088_4350;
const CLASS_TEST_005A5F40: u32 = 0x005a_5f40;
const FLOAT_PAIR_00404010: u32 = 0x0040_4010;

/// Maps the AI formulas' settings (0x011c_c000 to 0x011c_f000) and registers the setting
/// accessor; the float steps answer their argument plus one and times two.
fn af_world(e: &mut Engine) {
    e.map(0x011c_c000, 0x3000);
    e.map(0x5000, 0x3000);
    e.map(0x0101_1000, 0x1000);
    e.register_double(SETTING_VALUE, |_, a| ret(a[0] + 4));
    e.register_double(FLOAT_STEP_00406CE0, |_, a| {
        st0(f64::from(f32::from_bits(a[0])) + 1.0)
    });
    e.register_double(FLOAT_STEP_004E4450, |_, a| {
        st0(f64::from(f32::from_bits(a[0])) * 2.0)
    });
}

fn af_set(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

#[test]
fn af_00643c20_derived_skill_value() {
    Diff::new(entry!(
        0x0064_3c20,
        aiformulas::ai_formulas_calculate_derived_skill_value(f32, f32, f32) -> f32
    ))
    .cases()
    .inputs(&[Input::F32, Input::F32, Input::F32])
    .setup(|e, case| {
        af_world(e);
        af_set(e, 0x011c_db30, 2.0);
        af_set(e, 0x011c_dd84, 0.5);
        case.words()
    })
    .float_sweep(24)
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn af_00643c90_av_derive_skill() {
    Diff::new(entry!(
        0x0064_3c90,
        aiformulas::ai_formulas_av_derive_skill(u32, u32, u8) -> f32
    ))
    .inputs(&[
        Input::Of(&[0x5000]),
        Input::Of(&[0xb, 0x13, 0x38]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let w0 = case.word(0);
        let w1 = case.word(1);
        let w2 = case.word(2);
        af_world(e);
        af_set(e, 0x011c_db30, 2.0);
        af_set(e, 0x011c_dd84, 0.5);
        af_set(e, 0x011c_cf5c, 3.0);
        let owner = w0;
        // The owner's vtable: slot 0x24 answers the object, which answers 0xf0, 0x100 and is
        // classed.
        let object = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(owner, vtable);
        e.mem.set_u32(vtable + 0x24, 0x0a00_0024);
        e.mem.set_u32(vtable + 0x04, 0x0a00_0004);
        e.mem.set_u32(vtable + 0x18, 0x0a00_0018);
        e.register_double(0x0a00_0024, move |_, _| ret(object));
        e.register_double(0x0a00_0004, |_, _| st0(1.5));
        e.register_double(0x0a00_0018, |_, _| st0(2.5));
        let object_vtable = e.mem.alloc(0x140);
        e.mem.set_u32(object, object_vtable);
        e.mem.set_u32(object_vtable + 0xf0, 0x0a01_00f0);
        e.mem.set_u32(object_vtable + 0x100, 0x0a01_0100);
        e.register_double(0x0a01_00f0, |_, _| true.into_ret());
        e.register_double(0x0a01_0100, |_, _| true.into_ret());
        e.register_double(ACTOR_GET_CLASS, |_, _| ret(0x7000));
        e.register_double(CLASS_TEST_005A5F40, |_, _| true.into_ret());
        e.register_double(CLAMP_ACTOR_VALUE, |_, a| {
            st0(f64::from(f32::from_bits(a[1])))
        });
        e.register_double(GET_CLAMPED_ACTOR_FLOAT_VALUE, |_, a| {
            st0(f64::from(a[1]) * 0.5)
        });
        e.register_double(ACCEPTS_ACTOR_VALUE, |_, a| (a[0] != 0x38).into_ret());
        e.register_double(ENTRY_00643BF0, |e, a| {
            e.mem
                .set_u32(a[1], if a[0] == 0x13 { 0x14 } else { 0xffff_ffff });
            e.mem.set_f32(a[2], 4.0);
            Ret::default()
        });
        vec![owner, w1, w2]
    })
    .max_cases(24)
    .goes_by_address(&[0x0064_3c20])
    .run()
    .assert_same();
}

#[test]
fn af_00643e40_derive_callback_13_14() {
    Diff::new(entry!(0x0064_3e40, aiformulas::fn_00643e40(u32, u32) -> f32))
        // No family is named: the world doubles `0066ef50`
        // (`GetClampedActorFloatValue`), a forms member, and a Diff may not double a member
        // of a family it names.
        .inputs(&[Input::Of(&[0x5000]), Input::Of(&[0x12, 0x13, 0x14])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let w1 = case.word(1);
            af_world(e);
            af_set(e, 0x011c_df78, 3.0);
            af_set(e, 0x011c_df44, 2.0);
            af_set(e, 0x011c_de50, 4.0);
            af_set(e, 0x011c_dce8, 0.5);
            e.register_double(GET_CLAMPED_ACTOR_FLOAT_VALUE, |_, _| st0(1.25));
            vec![w0, w1]
        })
        .run()
        .assert_same();
}

#[test]
fn af_00643ed0_derive_callback_38() {
    Diff::new(entry!(0x0064_3ed0, aiformulas::fn_00643ed0(u32, u32) -> f32))
        .cases()
        .inputs(&[Input::Of(&[0x5000]), Input::Of(&[0x37, 0x38])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let w1 = case.word(1);
            af_world(e);
            af_set(e, 0x011c_daac, 2.0);
            af_set(e, 0x011c_d3a8, 1.0);
            let owner = w0;
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(owner, vtable);
            e.mem.set_u32(vtable + 0xc, 0x0a00_000c);
            e.register_double(0x0a00_000c, |_, _| st0(3.5));
            vec![owner, w1]
        })
        .run()
        .assert_same();
}

#[test]
fn af_00643f20_pair() {
    Diff::new(entry!(0x0064_3f20, aiformulas::fn_00643f20(f32) -> f64))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            af_world(e);
            af_set(e, 0x011c_de74, 5.0);
            af_set(e, 0x011c_d420, 0.25);
            e.register_double(FLOAT_PAIR_00404010, |_, a| {
                let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
                st0(f64::from(x.min(y)))
            });
            case.words()
        })
        .float_sweep(16)
        .max_cases(32)
        .run()
        .assert_same();
}

#[test]
fn af_00643f70_follow_radius_walk() {
    Diff::new(entry!(
        0x0064_3f70,
        aiformulas::ai_formulas_get_follow_radius_walk(f32) -> f32
    ))
    .cases()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        af_world(e);
        af_set(e, 0x011c_e00c, 1.5);
        case.words()
    })
    .float_sweep(16)
    .max_cases(32)
    .run()
    .assert_same();
}

#[test]
fn af_00643f90_load() {
    Diff::new(entry!(0x0064_3f90, aiformulas::fn_00643f90(f32) -> f64))
        .cases()
        .inputs(&[Input::F32])
        .run()
        .assert_same();
}

#[test]
fn af_00643fa0_half_width_plus_radius() {
    Diff::new(entry!(0x0064_3fa0, aiformulas::fn_00643fa0(f32) -> f32))
        .cases()
        .inputs(&[Input::F32])
        .setup(|e, case| {
            af_world(e);
            af_set(e, 0x011c_d85c, 4.0);
            e.mem.set_f64(0x0101_1588, 0.5);
            case.words()
        })
        .float_sweep(16)
        .max_cases(32)
        .run()
        .assert_same();
}

#[test]
fn af_00643fd0_follow_radius_match_speed() {
    Diff::new(entry!(
        0x0064_3fd0,
        aiformulas::ai_formulas_get_follow_radius_match_speed(f32) -> f32
    ))
    .cases()
    .inputs(&[Input::F32])
    .setup(|e, case| {
        af_world(e);
        af_set(e, 0x011c_d85c, 2.0);
        case.words()
    })
    .float_sweep(16)
    .max_cases(32)
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsacousticspace
// ---------------------------------------------------------------------------

const FORM_FLAG_8_SET: u32 = 0x0040_13e0;
const FORM_SET_FLAG_8: u32 = 0x0048_4ab0;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const PRINT_WARNING: u32 = 0x005b_5e40;
const TYPE_TES_FORM: u32 = 0x0118_3028;

/// A form with the flag test and setter, file, cast and warning doubled; the sounds' fields are
/// form ids that the cast resolves to `resolved + offset`.
fn acoustic_world(e: &mut Engine, resolved: u32) {
    e.register_double(FORM_FLAG_8_SET, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 0x20) != 0))
    });
    e.register_double(FORM_SET_FLAG_8, |e, a| {
        e.mem.set_u8(a[0] + 0x20, a[1] as u8);
        Ret::default()
    });
    e.register_double(FORM_GET_FILE, |_, _| ret(0x77));
    e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register_double(LOOKUP_FORM, |_, a| ret(a[0]));
    e.register_double(RT_DYNAMIC_CAST, move |_e, a| {
        // The target form is the field's id: a form the cast keeps unless it is 0xbad.
        let form = a[0];
        ret(if form == 0xbad {
            0
        } else {
            resolved.wrapping_add(form & 0xf)
        })
    });
    e.register_double(PRINT_WARNING, |_, _| Ret::default());
}

#[test]
fn bgs_005899f0_acoustic_space_init_item() {
    Diff::new(entry!(
        0x0058_99f0,
        bgsacousticspace::bgs_acoustic_space_init_item(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        acoustic_world(e, 0x4000);
        let this = e.mem.alloc(0x54);
        if w0 == 1 {
            e.mem.set_u8(this + 0x20, 1);
        }
        if w0 == 2 {
            // A sound id that the cast drops: the warning path.
            e.mem.set_u32(this + 0x34, 0xbad);
            e.mem.set_u32(this + 0x38, 3);
            e.mem.set_u32(this + 0x3c, 0);
            e.mem.set_u32(this + 0x40, 0);
            e.mem.set_u32(this + 0x44, 0);
            e.mem.set_u32(this + 0x48, 0);
        } else {
            for (i, offset) in [0x34u32, 0x38, 0x3c, 0x40, 0x44, 0x48].iter().enumerate() {
                e.mem.set_u32(this + offset, 1 + i as u32);
            }
        }
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x130, 0x0a00_0130);
        e.register_double(0x0a00_0130, |_, _| ret(0x6000));
        vec![this]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsaddonnode
// ---------------------------------------------------------------------------

const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_CHUNK_DATA: u32 = 0x0047_27f0;
const FILE_CHUNK_DATA_SIZED: u32 = 0x0047_2890;
const FILE_SWAPS_ENDIAN: u32 = 0x0040_1680;
const FILE_TEXTURE_SWAP_WORD: u32 = 0x0040_3570;
const SWAP_ADDON_DATA: u32 = 0x0051_2810;
const MODEL_TEXTURE_SWAP_SAVE: u32 = 0x0048_a520;
const ADD_CHUNK_WORD: u32 = 0x0048_5910;
const ADD_CHUNK_DATA: u32 = 0x0048_5990;
const SWAP_ON_SAVE: u32 = 0x0040_1500;
const FORM_START_FORM: u32 = 0x0048_55a0;
const FORM_CLOSE_FORM: u32 = 0x0048_5680;

/// A record of `chunks` read through doubles of the file functions; the chunk data goes to the
/// address the reader gives (a sized read fills `swap` words when asked for 8 bytes).
fn file_world(e: &mut Engine, form_type: u32, chunks: Vec<u32>) {
    use std::cell::RefCell;
    use std::rc::Rc;
    let queue = Rc::new(RefCell::new(chunks));
    e.register_double(FILE_FORM_TYPE, move |_, _| ret(form_type));
    let q = queue.clone();
    e.register_double(FILE_CHUNK_TYPE, move |_, _| {
        ret(q.borrow().first().copied().unwrap_or(0))
    });
    let q = queue.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let mut q = q.borrow_mut();
        if q.is_empty() {
            return false.into_ret();
        }
        q.remove(0);
        ret(u32::from(!q.is_empty()))
    });
    e.register_double(FILE_CHUNK_SIZE, |_, _| ret(6));
    e.register_double(FILE_CHUNK_DATA, |e, a| {
        e.mem.set_u32(a[1], 0x0101_0101);
        Ret::default()
    });
    e.register_double(FILE_CHUNK_DATA_SIZED, |e, a| {
        if a[2] == 8 {
            e.mem.set_u32(a[1], 0x0101);
            e.mem.set_u32(a[1] + 4, 0x0202);
        }
        Ret::default()
    });
    e.register_double(FILE_SWAPS_ENDIAN, |_, _| false.into_ret());
    e.register_double(FILE_TEXTURE_SWAP_WORD, |_, _| ret(0));
    e.register_double(SWAP_ADDON_DATA, |e, a| {
        let word = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], word.swap_bytes());
        Ret::default()
    });
}

/// A node with vtable slots the reader calls: +0x134 (editor id), +0xE0 (bounds).
fn addon_node(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x60);
    let vtable = e.mem.alloc(0x140);
    for slot in [0x134u32, 0xe0] {
        e.mem.set_u32(vtable + slot, 0x0a00_0000 + slot);
        e.register_double(0x0a00_0000 + slot, |_, _| Ret::default());
    }
    e.mem.set_u32(this, vtable);
    this
}

#[test]
fn bgs_004f8c90_addon_node_init_item() {
    Diff::new(entry!(
        0x004f_8c90,
        bgsaddonnode::bgs_addon_node_init_item(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        acoustic_world(e, 0x4000);
        e.register_double(0x0048_aa80, |_, _| Ret::default());
        e.register_double(0x0048_4ab0, |_, _| Ret::default());
        let this = addon_node(e);
        if w0 == 1 {
            e.mem.set_u8(this + 0x20, 1);
        }
        if w0 == 2 {
            e.mem.set_u32(this + 0x54, 0xbad);
        }
        vec![this]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

#[test]
fn bgs_004f8d50_addon_node_reader() {
    Diff::new(entry!(
        0x004f_8d50,
        bgsaddonnode::fn_004f8d50(Ptr, Ptr) -> bool
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = addon_node(e);
        e.register_double(0x0048_5110, |_, _| Ret::default());
        e.register_double(0x0048_92d0, |_, _| Ret::default());
        e.register_double(0x0048_a7b0, |_, _| Ret::default());
        e.register_double(0x0044_8bf0, move |_, _| (w0 & 2 != 0).into_ret());
        e.map(0x011c_8000, 0x1000);
        e.mem.set_u32(0x011c_8054, 7);
        let chunks: Vec<u32> = match w0 {
            0 => vec![0x1111_1111],
            1 => vec![
                u32::from_le_bytes(*b"EDID"),
                u32::from_le_bytes(*b"OBND"),
                u32::from_le_bytes(*b"MODL"),
                u32::from_le_bytes(*b"MODT"),
                u32::from_le_bytes(*b"MODD"),
                u32::from_le_bytes(*b"MOSD"),
                u32::from_le_bytes(*b"MODS"),
                u32::from_le_bytes(*b"DATA"),
                u32::from_le_bytes(*b"SNAM"),
                u32::from_le_bytes(*b"DNAM"),
            ],
            _ => vec![u32::from_le_bytes(*b"DNAM")],
        };
        file_world(e, if w0 == 3 { 0x59 } else { 0x58 }, chunks);
        let file = e.mem.alloc(0x40);
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn bgs_004f8fe0_addon_node_save() {
    Diff::new(entry!(0x004f_8fe0, bgsaddonnode::bgs_addon_node_save(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            quiet(
                e,
                &[
                    FORM_START_FORM,
                    FORM_CLOSE_FORM,
                    MODEL_TEXTURE_SWAP_SAVE,
                    ADD_CHUNK_WORD,
                    ADD_CHUNK_DATA,
                ],
            );
            let sound = e.mem.alloc(0x40);
            e.mem.set_u32(sound + 0xc, 0x1234);
            e.register_double(SWAP_ON_SAVE, move |_, _| (w0 == 2).into_ret());
            e.register_double(SWAP_ADDON_DATA, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0x50, 5);
            e.mem.set_u32(this + 0x54, if w0 == 1 { sound } else { 0 });
            e.mem.set_u32(this + 0x58, 0x1122_3344);
            vec![this]
        })
        .goes_by_address(&[0x0084_e3a0])
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// bgsammoform
// ---------------------------------------------------------------------------

const FORM_TYPE: u32 = 0x0040_1170;
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
const GET_AMMO_FORM: u32 = 0x0047_4a40;
const AMMO_ENTRY_LIST: u32 = 0x0050_0940;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;

/// The ammo world: the form lookup answers the id, the type byte comes from the form, and the
/// name length is `name_length`.
fn ammo_world(e: &mut Engine, form_type: u8, name_length: u32) {
    e.register_double(FORM_GET_FILE, |_, _| ret(0x77));
    e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
        let id = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], id | 0x0100_0000);
        Ret::default()
    });
    e.register_double(LOOKUP_FORM, |_, a| ret(a[0]));
    e.register_double(FORM_TYPE, move |_, _| ret(u32::from(form_type)));
    e.register_double(FORM_NAME_LENGTH, move |_, _| ret(name_length));
    e.register_double(PRINT_WARNING, |_, _| Ret::default());
}

#[test]
fn bgs_00474bc0_ammo_init_item() {
    Diff::new(entry!(
        0x0047_4bc0,
        bgsammoform::bgs_ammo_form_init_item(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let form_type = match w0 {
            0 => 0x29,
            1 => 0x55,
            _ => 0x10,
        };
        ammo_world(e, form_type, if w0 == 2 { 0 } else { 3 });
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, if w0 == 3 { 0 } else { 0x42 });
        let owner = if w0 == 4 { 0 } else { e.mem.alloc(0x20) };
        vec![this, owner]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

#[test]
fn bgs_00474a80_is_rock_it_launcher() {
    Diff::new(entry!(
        0x0047_4a80,
        bgsammoform::bgs_ammo_form_is_rock_it_launcher(Ptr) -> bool
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        let ammo = e.mem.alloc(0x20);
        let list = e.mem.alloc(8);
        let entry = e.mem.alloc(8);
        e.register_double(GET_AMMO_FORM, move |_, _| {
            ret(if w0 == 0 { 0 } else { ammo })
        });
        e.register_double(AMMO_ENTRY_LIST, move |_, _| ret(list));
        e.register_double(DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 2 { entry } else { 0 })
        });
        e.mem.set_u32(list, entry);
        e.mem.set_u32(entry, if w0 == 3 { 0 } else { 0x5000 });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn bgs_00474af0_ammo_save() {
    Diff::new(entry!(0x0047_4af0, bgsammoform::bgs_ammo_form_save(Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.register_double(ADD_CHUNK_WORD, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            let ammo = e.mem.alloc(0x40);
            e.mem.set_u32(ammo + 0xc, 0x1234);
            e.mem.set_u32(this + 4, if w0 == 1 { ammo } else { 0 });
            vec![this]
        })
        .goes_by_address(&[0x0084_e3a0])
        .run()
        .assert_same();
}

#[test]
fn bgs_00474b30_ammo_copy() {
    Diff::new(entry!(
        0x0047_4b30,
        bgsammoform::bgs_ammo_form_copy_component(Ptr, Ptr)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        let other = e.mem.alloc(8);
        e.mem.set_u32(other + 4, 0x1234);
        e.register_double(DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 1 { other } else { 0 })
        });
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn bgs_00474b70_ammo_compare() {
    Diff::new(entry!(
        0x0047_4b70,
        bgsammoform::bgs_ammo_form_compare_component(Ptr, Ptr) -> bool
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        let other = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 0x1234);
        e.mem
            .set_u32(other + 4, if w0 == 2 { 0x1234 } else { 0x4321 });
        e.register_double(DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 0 { 0 } else { other })
        });
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsbipedmodellist
// ---------------------------------------------------------------------------

const LIST_HEAD: u32 = 0x0050_0940;
const GET_FORM_AS_BIPED_MODEL: u32 = 0x0048_0db0;
const SET_FLAG_10: u32 = 0x0048_0d50;
const FORM_TYPE_GETTER: u32 = 0x0040_1170;
const SET_WORD_4: u32 = 0x006e_cd40;

#[test]
fn bgs_00474da0_biped_list_init_item() {
    Diff::new(entry!(
        0x0047_4da0,
        bgsbipedmodellist::bgs_biped_model_list_init_item(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, if w0 == 0 { 0 } else { 0x42 });
        let owner = if w0 == 3 { 0 } else { e.mem.alloc(0x20) };
        e.register_double(FORM_GET_FILE, |_, _| ret(0x77));
        e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register_double(LOOKUP_FORM, |_, a| ret(a[0]));
        let list = e.mem.alloc(0x20);
        e.register_double(RT_DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 2 || w0 == 3 { 0 } else { list })
        });
        e.register_double(FORM_NAME_LENGTH, move |_, _| {
            ret(if w0 == 1 { 0 } else { 4 })
        });
        e.register_double(PRINT_WARNING, |_, _| Ret::default());
        e.register_double(LIST_HEAD, move |_, _| ret(list + 0x18));
        // The head node is the list plus 0x18: its item, then a next node of none.
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(list + 0x18, if w0 == 2 { 0 } else { item });
        e.mem.set_u32(list + 0x1c, 0);
        e.register_double(GET_FORM_AS_BIPED_MODEL, move |_, _| {
            ret(if w0 == 1 { 0 } else { 0x7100 })
        });
        e.register_double(SET_FLAG_10, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(vtable + 0x130, 0x0a00_0130);
        e.register_double(0x0a00_0130, |_, _| ret(0x6000));
        if owner != 0 {
            e.mem.set_u32(owner, vtable);
        }
        e.mem.set_u32(list, vtable);
        e.mem.set_u32(item, vtable);
        vec![this, owner]
    })
    .goes_by_address(&[0x0084_e3a0, 0x0082_56d0, 0x0068_15c0])
    .run()
    .assert_same();
}

#[test]
fn bgs_00475020_form_as_biped_model_list() {
    Diff::new(entry!(
        0x0047_5020,
        bgsbipedmodellist::bgs_biped_model_list_get_form_as_biped_model_list(Ptr) -> Ptr
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let form = e.mem.alloc(0x200);
        e.register_double(FORM_TYPE_GETTER, move |_, _| {
            ret(match w0 {
                1 => 0x18,
                2 => 0x28,
                3 => 0x10,
                _ => 0x18,
            })
        });
        vec![if w0 == 0 { 0 } else { form }]
    })
    .run()
    .assert_same();
}

#[test]
fn bgs_00474d60_biped_list_save() {
    Diff::new(entry!(
        0x0047_4d60,
        bgsbipedmodellist::bgs_biped_model_list_save(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.register_double(ADD_CHUNK_WORD, |_, _| Ret::default());
        let this = e.mem.alloc(8);
        let list = e.mem.alloc(0x40);
        e.mem.set_u32(list + 0xc, 0x1234);
        e.mem.set_u32(this + 4, if w0 == 1 { list } else { 0 });
        vec![this]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

#[test]
fn bgs_00474f70_biped_list_copy() {
    Diff::new(entry!(
        0x0047_4f70,
        bgsbipedmodellist::bgs_biped_model_list_copy_component(Ptr, Ptr)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        let other = e.mem.alloc(8);
        e.register_double(RT_DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 1 { other } else { 0 })
        });
        e.register_double(SET_WORD_4, |_, _| Ret::default());
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn bgs_00474fc0_biped_list_compare() {
    Diff::new(entry!(
        0x0047_4fc0,
        bgsbipedmodellist::bgs_biped_model_list_compare_component(Ptr, Ptr) -> bool
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(8);
        let other = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 0x1234);
        e.mem
            .set_u32(other + 4, if w0 == 2 { 0x1234 } else { 0x4321 });
        e.register_double(RT_DYNAMIC_CAST, move |_, _| {
            ret(if w0 == 0 { 0 } else { other })
        });
        vec![this, other]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsbodypart
// ---------------------------------------------------------------------------

const BYTE_SWAP: u32 = 0x0040_1080;
const STRING_SET: u32 = 0x0040_37f0;
const CHUNK_TAG: u32 = 0x0047_26b0;
const CHUNK_SIZE: u32 = 0x0040_1660;
const CHUNK_DATA: u32 = 0x0047_2890;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const IS_BYTE_SWAPPED: u32 = 0x0040_1680;
const FORM_VERSION: u32 = 0x0040_3570;
const LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const LOAD_MODEL_TEXTURE_CHUNK: u32 = 0x0048_93e0;
const CLEAR_MODELS: u32 = 0x005e_3d50;
const MODEL_PSA_DESTRUCT: u32 = 0x0051_b950;
const MODEL_DESTRUCT: u32 = 0x0048_9070;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const MODEL_PATH: u32 = 0x0048_cee0;
const QUEUE_MODEL: u32 = 0x0044_3d30;
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
const SKIN_INSTANCE: u32 = 0x0043_fad0;
const DISMEMBER_CAST: u32 = 0x0065_3270;
const SET_BODY_PART_ENABLED: u32 = 0x005e_4810;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const DEFAULT_DEBRIS_SCALE: u32 = 0x0101_e2bc;
const PRINT_MESSAGE: u32 = 0x005b_5e40;

#[test]
fn bp_005e3c60_destructor() {
    Diff::new(entry!(0x005e_3c60, bgsbodypart::fn_005e3c60(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            quiet(
                e,
                &[
                    CLEAR_MODELS,
                    MODEL_PSA_DESTRUCT,
                    MODEL_DESTRUCT,
                    STRING_DESTRUCT,
                ],
            );
            let this = e.mem.alloc(0xb0);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bp_005e3fe0_byte_swaps_the_data() {
    Diff::new(entry!(0x005e_3fe0, bgsbodypart::fn_005e3fe0(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register_double(BYTE_SWAP, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            let this = e.mem.alloc(0x54);
            for i in 0..0x54 / 4 {
                e.mem.set_u32(this + 4 * i, 0x1122_3300 + i);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

/// The body part reader's file: a queue of chunk tags, the chunk size 8, the data written to the
/// buffer, and the form version and byte order from the case.
fn body_part_file(e: &mut Engine, version: u32, swapped: bool, tags: Vec<u32>) {
    use std::cell::RefCell;
    use std::rc::Rc;
    let queue = Rc::new(RefCell::new(tags));
    let q = queue.clone();
    e.register_double(CHUNK_TAG, move |_, _| {
        ret(q.borrow().first().copied().unwrap_or(0))
    });
    e.register_double(CHUNK_SIZE, |_, _| ret(8));
    e.register_double(CHUNK_DATA, |e, a| {
        if a[2] == 0 {
            e.mem.set_u32(a[1], 0x1111_1111);
            e.mem.set_u32(a[1] + 4, 0x2222_2222);
        }
        Ret::default()
    });
    let q = queue.clone();
    e.register_double(NEXT_CHUNK, move |_, _| {
        let mut q = q.borrow_mut();
        if q.is_empty() {
            return false.into_ret();
        }
        q.remove(0);
        ret(u32::from(!q.is_empty()))
    });
    e.register_double(IS_BYTE_SWAPPED, move |_, _| swapped.into_ret());
    e.register_double(FORM_VERSION, move |_, _| ret(version));
    e.register_double(LOAD_MODEL_CHUNK, |_, _| Ret::default());
    e.register_double(LOAD_MODEL_TEXTURE_CHUNK, |_, _| Ret::default());
    e.register_double(STRING_SET, |_, _| Ret::default());
    e.register_double(BYTE_SWAP, |_, _| Ret::default());
    e.register_double(PRINT_MESSAGE, |_, _| Ret::default());
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_e000, 0x1000);
    e.mem.set_f64(ZERO_DOUBLE, 0.0);
    e.mem.set_f32(DEFAULT_DEBRIS_SCALE, 2.5);
}

#[test]
fn bp_005e4100_load_reads_the_chunks() {
    const BPTN: u32 = u32::from_le_bytes(*b"BPTN");
    const PNAM: u32 = u32::from_le_bytes(*b"PNAM");
    const BPNN: u32 = u32::from_le_bytes(*b"BPNN");
    const BPNT: u32 = u32::from_le_bytes(*b"BPNT");
    const BPNI: u32 = u32::from_le_bytes(*b"BPNI");
    const BPND: u32 = u32::from_le_bytes(*b"BPND");
    const NAM1: u32 = u32::from_le_bytes(*b"NAM1");
    const NAM2: u32 = u32::from_le_bytes(*b"NAM2");
    const NAM3: u32 = u32::from_le_bytes(*b"NAM3");
    const NAM4: u32 = u32::from_le_bytes(*b"NAM4");
    const NAM5: u32 = u32::from_le_bytes(*b"NAM5");
    Diff::new(entry!(0x005e_4100, bgsbodypart::bgs_body_part_load(Ptr, Ptr) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0xb0);
            let file = e.mem.alloc(0x40);
            // A non-zero scale stays on odd scripts, so the replacement is skipped there.
            if w0 % 2 == 1 {
                e.mem.set_f32(this + 0x5c + 0x50, 1.0);
                e.mem.set_f32(this + 0x5c + 0x28, 1.0);
                e.mem.set_f32(this + 0x5c + 0x18, 1.0);
            }
            let (version, swapped, tags): (u32, bool, Vec<u32>) = match w0 {
                0 => (3, false, vec![]),
                1 => (3, false, vec![BPNN, BPNT]),
                2 => (3, true, vec![BPNN, BPNT, BPNI, BPND]),
                3 => (
                    3,
                    false,
                    vec![BPTN, PNAM, BPNN, BPNT, BPND, NAM1, NAM4, NAM5],
                ),
                4 => (
                    2,
                    true,
                    vec![BPNN, BPNT, BPND, NAM1, NAM2, NAM3, NAM4, NAM5],
                ),
                5 => (1, false, vec![BPNN, BPNT, BPND, NAM1]),
                6 => (0, false, vec![BPNN, BPNT, BPND, NAM1, NAM2]),
                7 => (2, false, vec![BPNN, BPNT, BPND, NAM1, NAM3]),
                _ => (3, false, vec![BPTN]),
            };
            body_part_file(e, version, swapped, tags);
            let debris_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x2c, debris_vtable);
            e.mem.set_u32(debris_vtable + 0x18, 0x0a00_0018);
            e.register_double(0x0a00_0018, |_, _| Ret::default());
            vec![this, file]
        })
        .max_cases(9)
        .run()
        .assert_same();
}

#[test]
fn bp_005e4100_load_of_a_null_file() {
    Diff::new(entry!(0x005e_4100, bgsbodypart::bgs_body_part_load(Ptr, Ptr) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|_, _| vec![0x1000, 0])
        .run()
        .assert_same();
}

#[test]
fn bp_005e45e0_queue_files() {
    Diff::new(entry!(
        0x005e_45e0,
        bgsbodypart::bgs_body_part_queue_files(Ptr, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.map(0x011c_3000, 0x1000);
        e.mem.set_u32(0x011c_3b3c, 0x8000);
        e.register_double(MODEL_PATH, move |_, _| {
            ret(if w0 == 0 { 0 } else { 0x5000 })
        });
        e.register_double(QUEUE_MODEL, |_, _| Ret::default());
        let this = e.mem.alloc(0xb0);
        // The six embedded objects: each has a vtable whose +0x10 and +0x64 slots answer.
        for (field, offset) in [
            (0x0cu32, 0x18u32),
            (0x10, 0x64),
            (0x20, 0x18),
            (0x24, 0x64),
            (0x44, 0x18),
            (0x48, 0x18),
        ] {
            let form = e.mem.alloc(0x80);
            let vtable = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x5c + field, form);
            e.mem.set_u32(form + offset, vtable);
            e.mem.set_u32(vtable + 0x10, 0x0a00_0010);
            e.register_double(0x0a00_0010, |_, _| Ret::default());
        }
        vec![this, w0, 7]
    })
    .run()
    .assert_same();
}

/// A limb world: the object's vtable slot 0xC answers `node` (or 0) and slot 0x18 answers
/// `geometry` (or 0); the children and skin doubles finish the walk. Returns the object.
fn limb_world(e: &mut Engine, case: u32) -> u32 {
    let node = if case & 1 != 0 { e.mem.alloc(8) } else { 0 };
    let geometry = if case & 2 != 0 { e.mem.alloc(8) } else { 0 };
    let object = e.mem.alloc(0x40);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(vtable + 0xc, 0x0a00_000c);
    e.mem.set_u32(vtable + 0x18, 0x0a00_0018);
    e.register_double(0x0a00_000c, move |_, _| ret(node));
    e.register_double(0x0a00_0018, move |_, _| ret(geometry));
    if node != 0 {
        e.register_double(CHILD_COUNT, |_, _| ret(1));
        e.register_double(CHILD_AT, |e, _| ret(vtable_object(e, 0x10, &[0xc, 0x18])));
    }
    if geometry != 0 {
        let skin = e.mem.alloc(0x40);
        e.register_double(SKIN_INSTANCE, move |_, _| ret(skin));
        e.register_double(DISMEMBER_CAST, move |_, _| {
            ret(if case & 4 != 0 { skin } else { 0 })
        });
        e.register_double(SET_BODY_PART_ENABLED, |_, _| Ret::default());
    }
    object
}

#[test]
fn bp_005e4730_hide_limb() {
    Diff::new(entry!(
        0x005e_4730,
        bgsbodypart::bgs_body_part_hide_limb(u32, Ptr)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let object = limb_world(e, w0);
        vec![3, object]
    })
    .run()
    .assert_same();
}

#[test]
fn bp_005e4890_unhide_limb() {
    Diff::new(entry!(
        0x005e_4890,
        bgsbodypart::bgs_body_part_unhide_limb(u32, Ptr)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 2, 4, 6])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let object = limb_world(e, w0);
        vec![3, object]
    })
    .run()
    .assert_same();
}

#[test]
fn bp_005e50c0_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005e_50c0,
        bgsbodypart::bgs_body_part_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        quiet(
            e,
            &[
                CLEAR_MODELS,
                MODEL_PSA_DESTRUCT,
                MODEL_DESTRUCT,
                STRING_DESTRUCT,
                0x0040_1030,
            ],
        );
        let this = e.mem.alloc(0xb0);
        vec![this, w0]
    })
    .goes_by_address(&[0x005e_3c60])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgsbodypartdata
// ---------------------------------------------------------------------------

const MEMSET: u32 = 0x0040_3d30;
const MODEL_DESTRUCTOR: u32 = 0x0048_9070;
const FORM_DESTRUCTOR: u32 = 0x0048_3630;
const BODY_PART_DELETE: u32 = 0x005e_50c0;
const BODY_PART_CONSTRUCTOR: u32 = 0x005e_3af0;
const BODY_PART_LOAD: u32 = 0x005e_4100;
const BODY_PART_INIT_ITEM: u32 = 0x005e_3d80;
const BODY_PART_NAME: u32 = 0x0068_38b0;
const BODY_PART_NODE_NAME: u32 = 0x007f_a950;
const FORM_FLAG_8_TEST: u32 = 0x0040_13e0;
const FORM_LOAD_FORM: u32 = 0x0048_5110;
const FILE_GET_FORM_TYPE: u32 = 0x0047_2660;
const FILE_GET_CHUNK: u32 = 0x0047_26b0;
const FILE_GET_CHUNK_BYTES: u32 = 0x0047_2890;
const FILE_GET_CHUNK_WORD: u32 = 0x0047_27f0;
const MODEL_LOAD_MODEL_CHUNK: u32 = 0x0048_92d0;
const THREAD_WARNING_COUNT: u32 = 0x0046_e8a0;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
const LIST_APPEND: u32 = 0x005a_e3d0;
const FIND_NODE: u32 = 0x004a_ae30;
const NODE_PARENT: u32 = 0x0096_11e0;
const RTTI_CAST: u32 = 0x0065_3270;
const OBJECT_0043FAD0: u32 = 0x0043_fad0;
const CHILD_AT_HIDE: u32 = 0x0043_b4a0;
const CHILD_AT_SHOW: u32 = 0x0045_bc00;

/// A body part data object with a vtable whose slots (0x130, 0x134, 0xE0, 0x128, 0xC8) are
/// doubles, and the doubles of the allocator's release.
fn bd_form(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x74);
    let vtable = e.mem.alloc(0x140);
    e.mem.set_u32(this, vtable);
    for slot in [0x130u32, 0x134, 0xe0, 0x128, 0xc8] {
        e.mem.set_u32(vtable + slot, 0x0a00_0000 + slot);
        e.register_double(0x0a00_0000 + slot, |_, _| Ret::default());
    }
    this
}

#[test]
fn bd_005e4af0_constructor() {
    Diff::new(entry!(0x005e_4af0, bgsbodypartdata::fn_005e4af0(Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0])])
        .goes_by_address(&[0x005e_4c40])
        .setup(|e, _| {
            quiet(e, &[0x0048_3370, 0x0048_8f50, 0x004f_9d90, 0x004f_15a0]);
            vec![e.mem.alloc(0x74)]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e4b90_deleting_destructor() {
    Diff::new(entry!(
        0x005e_4b90,
        bgsbodypartdata::fn_005e4b90(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        quiet(
            e,
            &[
                MODEL_DESTRUCTOR,
                FORM_DESTRUCTOR,
                BODY_PART_DELETE,
                MEMSET,
                0x0040_1030,
            ],
        );
        let this = bd_form(e);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x34, block);
        vec![this, w0]
    })
    .goes_by_address(&[0x005e_4bc0])
    .run()
    .assert_same();
}

#[test]
fn bd_005e4bc0_destructor_body() {
    Diff::new(entry!(0x005e_4bc0, bgsbodypartdata::fn_005e4bc0(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            quiet(
                e,
                &[MODEL_DESTRUCTOR, FORM_DESTRUCTOR, BODY_PART_DELETE, MEMSET],
            );
            let this = bd_form(e);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34, block);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x38, block);
            vec![this]
        })
        .goes_by_address(&[0x005e_4c70])
        .run()
        .assert_same();
}

#[test]
fn bd_005e4c40_initialize_data() {
    Diff::new(entry!(0x005e_4c40, bgsbodypartdata::fn_005e4c40(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register_double(MEMSET, |e, a| {
                let (at, value, count) = (a[0], a[1] as u8, a[2]);
                for i in 0..count {
                    e.mem.set_u8(at + i, value);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0x74);
            e.mem.write(this, &[0xcc; 0x74]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e4c70_clear_data() {
    Diff::new(entry!(0x005e_4c70, bgsbodypartdata::fn_005e4c70(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            quiet(e, &[BODY_PART_DELETE]);
            let this = e.mem.alloc(0x74);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34, block);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x40, block);
            vec![this]
        })
        .goes_by_address(&[0x005e_51b0])
        .run()
        .assert_same();
}

#[test]
fn bd_005e4c90_init_item() {
    Diff::new(entry!(
        0x005e_4c90,
        bgsbodypartdata::bgs_body_part_data_init_item(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.register_double(FORM_FLAG_8_TEST, move |_, _| (w0 == 1).into_ret());
        e.register_double(FORM_SET_FLAG_8, |_, _| Ret::default());
        e.register_double(BODY_PART_INIT_ITEM, |_, _| Ret::default());
        e.register_double(FORM_GET_FILE, |_, _| ret(0x77));
        e.register_double(FORM_ADD_COMPILE_INDEX, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register_double(LOOKUP_FORM, |_, a| ret(a[0]));
        e.register_double(RT_DYNAMIC_CAST, move |_, a| {
            ret(if w0 == 2 { a[0] } else { 0 })
        });
        e.register_double(PRINT_WARNING, |_, _| Ret::default());
        let this = bd_form(e);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x34, block);
        e.mem.set_u32(this + 0x38, 0);
        e.mem.set_u32(this + 0x70, if w0 == 3 { 0 } else { 0x42 });
        vec![this]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

/// The body part data reader's file: a queue of chunk tags and a part load answer.
fn bd_file(e: &mut Engine, form_type: u32, tags: Vec<u32>, part_loads: bool, warnings: Vec<u32>) {
    use std::cell::RefCell;
    use std::rc::Rc;
    let queue = Rc::new(RefCell::new(tags));
    let warnings = Rc::new(RefCell::new(warnings));
    e.register_double(FILE_GET_FORM_TYPE, move |_, _| ret(form_type));
    let q = queue.clone();
    e.register_double(FILE_GET_CHUNK, move |_, _| {
        ret(q.borrow().first().copied().unwrap_or(0))
    });
    let q = queue.clone();
    e.register_double(FILE_NEXT_CHUNK, move |_, _| {
        let mut q = q.borrow_mut();
        if q.is_empty() {
            return false.into_ret();
        }
        q.remove(0);
        ret(u32::from(!q.is_empty()))
    });
    e.register_double(FILE_GET_CHUNK_BYTES, |e, a| {
        e.mem.write(a[1], b"text\0");
        Ret::default()
    });
    e.register_double(FILE_GET_CHUNK_WORD, |e, a| {
        e.mem.set_u32(a[1], 0x1234);
        Ret::default()
    });
    e.register_double(FILE_CHUNK_SIZE, |_, _| ret(8));
    e.register_double(FORM_LOAD_FORM, |_, _| Ret::default());
    e.register_double(MODEL_LOAD_MODEL_CHUNK, |_, _| Ret::default());
    let w = warnings;
    e.register_double(THREAD_WARNING_COUNT, move |_, _| {
        ret(w.borrow_mut().pop().unwrap_or(0))
    });
    e.register_double(AC_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(BODY_PART_CONSTRUCTOR, |_, a| ret(a[0]));
    let q = queue.clone();
    e.register_double(BODY_PART_LOAD, move |_, _| {
        // The part reader consumes its chunks: one tag goes per load here.
        let mut q = q.borrow_mut();
        if !q.is_empty() {
            q.remove(0);
        }
        part_loads.into_ret()
    });
    e.register_double(BODY_PART_DELETE, |_, _| Ret::default());
    e.register_double(BODY_PART_NAME, |_, _| ret(0x6000));
    e.register_double(PRINT_WARNING, |_, _| Ret::default());
}

#[test]
fn bd_005e4d80_load() {
    const EDID: u32 = u32::from_le_bytes(*b"EDID");
    const OBND: u32 = u32::from_le_bytes(*b"OBND");
    const MODL: u32 = u32::from_le_bytes(*b"MODL");
    const RAGA: u32 = u32::from_le_bytes(*b"RAGA");
    const BPTN: u32 = u32::from_le_bytes(*b"BPTN");
    Diff::new(entry!(0x005e_4d80, bgsbodypartdata::bgs_body_part_data_load(Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = bd_form(e);
            let file = e.mem.alloc(0x40);
            match w0 {
                0 => bd_file(e, 0x56, vec![], true, vec![]),
                1 => bd_file(e, 0x57, vec![], true, vec![]),
                2 => bd_file(e, 0x57, vec![EDID, OBND, MODL, RAGA], true, vec![]),
                3 => bd_file(e, 0x57, vec![BPTN], false, vec![]),
                4 => bd_file(e, 0x57, vec![BPTN, BPTN], true, vec![]),
                _ => bd_file(e, 0x57, vec![BPTN], true, vec![5, 1]),
            }
            vec![this, file]
        })
        .goes_by_address(&[0x005e_5220, 0x0084_e3a0])
        .run()
        .assert_same();
}

#[test]
fn bd_005e50f0_get_body_part() {
    Diff::new(entry!(
        0x005e_50f0,
        bgsbodypartdata::bgs_body_part_data_get_body_part(Ptr, i32) -> u32
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 14, 15, 0xffff_ffff])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(0x74);
        for i in 0..15u32 {
            e.mem.set_u32(this + 0x34 + 4 * i, 0x9000 + i);
        }
        vec![this, w0]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_005e5130_get_body_part_ov2() {
    Diff::new(entry!(
        0x005e_5130,
        bgsbodypartdata::bgs_body_part_data_get_body_part_ov2(Ptr, i32) -> u32
    ))
    .cases()
    .inputs(&[Input::Of(&[0x10, 0x13, 0])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(0x74);
        for i in 0..15u32 {
            let part = e.mem.alloc(0xb0);
            e.mem.set_u8(part + 0x63, (0x10 + i) as u8);
            e.mem.set_u32(this + 0x34 + 4 * i, part);
            let _ = case;
        }
        e.mem.set_u32(this + 0x34 + 4, 0);
        vec![this, w0]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_005e5190_actor_value_byte() {
    Diff::new(entry!(0x005e_5190, bgsbodypartdata::fn_005e5190(Ptr) -> u8))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x63, 0xab);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e51b0_clear_parts() {
    Diff::new(entry!(0x005e_51b0, bgsbodypartdata::fn_005e51b0(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            quiet(e, &[BODY_PART_DELETE]);
            let this = e.mem.alloc(0x74);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34, block);
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34 + 8, block);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e5220_add_body_part() {
    Diff::new(entry!(
        0x005e_5220,
        bgsbodypartdata::bgs_body_part_data_add_body_part(Ptr, Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        quiet(e, &[BODY_PART_DELETE, PRINT_WARNING]);
        let this = bd_form(e);
        let index = match w0 {
            1 => 3u8,
            2 => 3,
            3 => 20,
            _ => 5,
        };
        let part = e.mem.alloc(0xb0);
        e.mem.set_u8(part + 0x61, index);
        if w0 == 2 {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x34 + 4 * 3, block);
        }
        vec![this, if w0 == 0 { 0 } else { part }]
    })
    .goes_by_address(&[0x005e_5300, 0x0084_e3a0])
    .run()
    .assert_same();
}

#[test]
fn bd_005e5300_type_byte() {
    Diff::new(entry!(0x005e_5300, bgsbodypartdata::fn_005e5300(Ptr) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x61, 0xfe);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e5320_append_flagged_parts() {
    Diff::new(entry!(0x005e_5320, bgsbodypartdata::fn_005e5320(Ptr, u32)))
        .cases()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.register_double(LIST_APPEND, |_, _| Ret::default());
            let this = e.mem.alloc(0x74);
            for (i, flags) in [2u8, 0, 3, 0].iter().enumerate() {
                let part = e.mem.alloc(0xb0);
                e.mem.set_u8(part + 0x60, *flags);
                e.mem.set_u32(this + 0x34 + 4 * i as u32, part);
            }
            let list = if w0 == 1 { e.mem.alloc(0x10) } else { 0 };
            vec![this, list]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e5380_flag_bit_2() {
    Diff::new(entry!(0x005e_5380, bgsbodypartdata::fn_005e5380(Ptr) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0xb0);
            e.mem.set_u8(this + 0x60, w0 as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bd_005e53a0_generate_default_body_part_data() {
    Diff::new(entry!(
        0x005e_53a0,
        bgsbodypartdata::bgs_body_part_data_generate_default_body_part_data()
    ))
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x005e_4af0])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.map(0x011c_3000, 0x1000);
        e.map(0x011c_a000, 0x1000);
        e.mem.set_u32(0x011c_3f2c, 0x8000);
        e.mem.set_u32(0x011c_afec, if w0 == 1 { 0x9000 } else { 0 });
        e.mem.set_u32(0x011c_aff0, 0);
        e.register_double(LOOKUP_FORM, |_, a| ret(a[0] + 0x100));
        e.register_double(RT_DYNAMIC_CAST, move |_, a| {
            ret(if w0 == 2 { 0 } else { a[0] })
        });
        e.register_double(AC_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
        e.register_double(0x005e_4af0, |e, a| {
            let vtable = e.mem.alloc(0x140);
            e.mem.set_u32(a[0], vtable);
            for slot in [0x128u32, 0x134, 0xc8] {
                e.mem.set_u32(vtable + slot, 0x0a00_0000 + slot);
                e.register_double(0x0a00_0000 + slot, |_, _| Ret::default());
            }
            ret(a[0])
        });
        e.register_double(ADD_FORM_TO_DATA_HANDLER, |_, _| Ret::default());
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_005e5590_queue_files() {
    Diff::new(entry!(
        0x005e_5590,
        bgsbodypartdata::fn_005e5590(Ptr, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let this = e.mem.alloc(0x74);
        for i in 0..3u32 {
            let part = e.mem.alloc(0x10);
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(part, vtable);
            e.mem.set_u32(vtable, 0x0a00_0000 + i);
            e.register_double(0x0a00_0000 + i, |_, _| Ret::default());
            e.mem.set_u32(this + 0x34 + 4 * i, part);
        }
        vec![this, 7, 8]
    })
    .run()
    .assert_same();
}

/// The limb world of the body part data walks: parts with node names, a root and an ancestor.
/// Returns the body part data and the object.
fn bd_limb_world(e: &mut Engine, children: u32) -> (u32, u32) {
    let object = e.mem.alloc(0x40);
    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(vtable + 0xc, 0x0a00_000c);
    e.register_double(0x0a00_000c, move |_, _| ret(children));
    let this = e.mem.alloc(0x74);
    let root = 0x7000;
    let ancestor = 0x7100;
    for i in 0..3u32 {
        let part = e.mem.alloc(0xb0);
        e.mem.set_u32(this + 0x34 + 4 * i, part);
        e.register_double(BODY_PART_NODE_NAME, move |_, _| ret(0x7200 + i));
    }
    e.register_double(FIND_NODE, |_, a| ret(a[1] - 0x7200 + 0x7100));
    e.register_double(NODE_PARENT, move |_, a| {
        ret(if a[0] > ancestor { root } else { a[0] + 1 })
    });
    e.register_double(RTTI_CAST, |_, a| ret(a[1]));
    e.register_double(OBJECT_0043FAD0, |_, a| ret(a[0]));
    (this, object)
}

#[test]
fn bd_005e55e0_hide_below() {
    Diff::new(entry!(
        0x005e_55e0,
        bgsbodypartdata::fn_005e55e0(Ptr, u32, u32, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.register_double(SET_BODY_PART_ENABLED, |_, _| Ret::default());
        e.register_double(CHILD_COUNT, |_, _| ret(1));
        e.register_double(CHILD_AT_HIDE, |e, _| ret(e.mem.alloc(0x10)));
        let (this, object) = bd_limb_world(e, if w0 == 1 { 0x7300 } else { 0 });
        vec![this, 0x7100, 0x7000, 1, object]
    })
    .run()
    .assert_same();
}

#[test]
fn bd_005e5750_show_child_limbs() {
    Diff::new(entry!(
        0x005e_5750,
        bgsbodypartdata::bgs_body_part_data_show_child_limbs(Ptr, u32, u32, u32, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.register_double(SET_BODY_PART_ENABLED, |_, _| Ret::default());
        e.register_double(CHILD_COUNT, |_, _| ret(1));
        e.register_double(CHILD_AT_SHOW, |e, _| ret(e.mem.alloc(0x10)));
        let (this, object) = bd_limb_world(e, if w0 == 1 { 0x7300 } else { 0 });
        vec![this, 0x7100, 0x7000, 1, object]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// actorcause
// ---------------------------------------------------------------------------

const AC_CAUSE_ID_COUNTER: u32 = 0x011d_60cc;
const AC_CAUSE_LIST: u32 = 0x011d_6124;
const AC_GAME_STATE: u32 = 0x011d_df38;
const AC_ZERO_POINT: u32 = 0x011f_426c;
const AC_FLOAT_MAX: u32 = 0x0106_73a0;
const AC_LIST_IS_EMPTY: u32 = 0x0082_56d0;
const AC_LIST_ITEM: u32 = 0x0068_15c0;
const AC_NODE_NEXT: u32 = 0x0072_6070;
const AC_LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const AC_LIST_DELETE: u32 = 0x0047_02f0;
const AC_GAME_STATE_TEST: u32 = 0x0042_ce10;
const AC_OPERATOR_DELETE: u32 = 0x0040_1030;
const AC_OPERATOR_NEW: u32 = 0x0040_1000;
const AC_RELEASE_REFERENCE: u32 = 0x0040_19a0;
const AC_SAVE_DATA: u32 = 0x0086_5e50;
const AC_SAVE_FORM_ID: u32 = 0x0086_5df0;
const AC_START_VARIABLE: u32 = 0x0086_5f20;
const AC_SAVE_VARIABLE: u32 = 0x0086_5ff0;
const AC_DETECTION_SAVE: u32 = 0x008d_7070;
const AC_DETECTION_LOAD: u32 = 0x008d_7140;
const AC_DETECTION_INIT: u32 = 0x008d_7220;
const AC_FLOAT_ZERO: u32 = 0x0043_00a0;
const AC_FLOAT_SET: u32 = 0x0043_5de0;
const AC_LIST_APPEND: u32 = 0x005a_e3d0;
const AC_LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const AC_LOAD_DATA: u32 = 0x0086_4980;
const AC_LOAD_FORM_ID: u32 = 0x0086_48e0;
const AC_LOAD_VARIABLE: u32 = 0x0086_4a60;
const AC_LIST_CLEAR: u32 = 0x0047_0470;
const AC_LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const AC_CAUSE_LOAD_GAME: u32 = 0x0066_e440;
const AC_TEST_0047D3D0: u32 = 0x0047_d3d0;
const AC_TEST_0042CE10: u32 = 0x0042_ce10;

/// The cause world: the globals mapped, the list modelled as nodes of (item, next), and the
/// allocator and logger doubles.
fn cause_world(e: &mut Engine) {
    for page in [0x011d_6000, 0x011d_d000, 0x011f_4000, 0x0106_7000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(AC_FLOAT_MAX, f32::MAX.to_bits());
    for (i, word) in [1u32, 2, 3].iter().enumerate() {
        e.mem.set_u32(AC_ZERO_POINT + 4 * i as u32, *word);
    }
    e.register_double(AC_LIST_REMOVE_HEAD, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next == 0 {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
        } else {
            e.mem.set_u32(a[0], e.mem.u32(next));
            e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        }
        Ret::default()
    });
    quiet(
        e,
        &[
            AC_LIST_DELETE,
            AC_OPERATOR_DELETE,
            AC_SAVE_DATA,
            AC_SAVE_FORM_ID,
            AC_SAVE_VARIABLE,
            AC_DETECTION_SAVE,
            AC_DETECTION_LOAD,
            AC_DETECTION_INIT,
            AC_FLOAT_ZERO,
            AC_LIST_APPEND,
            AC_LOAD_DATA,
            AC_LIST_CLEAR,
        ],
    );
    // Removing an item unlinks it from the node before it.
    e.register_double(AC_LIST_REMOVE_ITEM, |e, a| {
        let previous = a[0];
        let item = e.mem.u32(a[1]);
        let next = e.mem.u32(item + 4);
        e.mem.set_u32(previous + 4, next);
        Ret::default()
    });
    e.register_double(AC_OPERATOR_NEW, |e, a| ret(e.mem.alloc(a[0])));
    e.register_double(AC_START_VARIABLE, |_, _| ret(0x55));
    e.register_double(AC_LOAD_VARIABLE, |_, _| ret(2));
    e.register_double(AC_LOAD_FORM_ID, |e, a| {
        e.mem.set_u32(a[1], 0x99);
        Ret::default()
    });
    e.register_double(AC_FLOAT_SET, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register_double(AC_LIST_CONSTRUCT, |_, a| ret(a[0]));
}

/// A chain of list nodes, each (item, next): returns the first.
fn chain(e: &mut Engine, items: &[u32]) -> u32 {
    let nodes: Vec<u32> = items.iter().map(|_| e.mem.alloc(8)).collect();
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(nodes[i], *item);
        e.mem
            .set_u32(nodes[i] + 4, nodes.get(i + 1).copied().unwrap_or(0));
    }
    nodes[0]
}

#[test]
fn ac_0066deb0_constructor() {
    Diff::new(entry!(0x0066_deb0, actorcause::fn_0066deb0(Ptr) -> Ptr))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            cause_world(e);
            e.mem.set_u32(AC_CAUSE_ID_COUNTER, 41);
            vec![e.mem.alloc(0x1c)]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066df40_destructor() {
    Diff::new(entry!(0x0066_df40, actorcause::fn_0066df40(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            cause_world(e);
            e.mem.set_u32(AC_GAME_STATE, 0x4444);
            e.register_double(AC_GAME_STATE_TEST, move |_, _| (w0 == 1).into_ret());
            let this = e.mem.alloc(0x1c);
            if w0 != 2 {
                let nodes = chain(e, &[0x71, 0x72]);
                e.mem.set_u32(this + 4, nodes);
            }
            e.mem.set_i32(this + 0x14, if w0 == 1 { -1 } else { 5 });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066e2b0_release() {
    Diff::new(entry!(0x0066_e2b0, actorcause::fn_0066e2b0(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w0 = case.word(0);
            cause_world(e);
            e.register_double(AC_RELEASE_REFERENCE, move |_, _| {
                ret(u32::from(w0 & 1 == 0))
            });
            e.register_double(0x0066_e300, |_, _| Ret::default());
            vec![if w0 < 2 { 0x1000 } else { 0 }]
        })
        .goes_by_address(&[0x0066_e300])
        .run()
        .assert_same();
}

#[test]
fn ac_0066e300_scalar_deleting_destructor() {
    Diff::new(entry!(0x0066_e300, actorcause::fn_0066e300(Ptr, u32) -> Ptr))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            cause_world(e);
            e.mem.set_u32(AC_GAME_STATE, 0);
            e.register_double(AC_GAME_STATE_TEST, |_, _| false.into_ret());
            vec![e.mem.alloc(0x1c), w0]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066e330_get_by_id() {
    Diff::new(entry!(0x0066_e330, actorcause::actor_cause_get_actor_cause_by_id(i32) -> u32))
        .cases()
        .inputs(&[Input::Of(&[5, 6, 0xffff_ffff])])
        .setup(|e, case| {
            let w0 = case.word(0);
            cause_world(e);
            let cause = e.mem.alloc(0x1c);
            e.mem.set_i32(cause + 0x14, 5);
            let node = chain(e, &[0, cause]);
            e.mem.set_u32(AC_CAUSE_LIST, node);
            vec![w0]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066e390_save_game() {
    Diff::new(entry!(
        0x0066_e390,
        actorcause::actor_cause_save_game(Ptr, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        cause_world(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this, 0x99);
        if w0 == 1 {
            let nodes = chain(e, &[0x71, 0, 0x72]);
            e.mem.set_u32(this + 4, nodes);
        }
        vec![this, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn ac_0066e590_detection_record() {
    Diff::new(entry!(0x0066_e590, actorcause::fn_0066e590(Ptr) -> Ptr))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            cause_world(e);
            vec![e.mem.alloc(0x24)]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066e6d0_save_list() {
    Diff::new(entry!(
        0x0066_e6d0,
        actorcause::actor_cause_save_actor_causes_list(u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        cause_world(e);
        if w0 == 1 {
            let cause = e.mem.alloc(0x1c);
            let nodes = chain(e, &[cause, 0]);
            e.mem.set_u32(AC_CAUSE_LIST, nodes);
        }
        vec![0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn ac_0066e100_clear_actor() {
    Diff::new(entry!(
        0x0066_e100,
        actorcause::actor_cause_clear_actor(u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        cause_world(e);
        e.register_double(0x005c_a4f0, |_, _| true.into_ret());
        e.register_double(0x0055_9450, |e, a| ret(e.mem.u32(a[0])));
        let cause = e.mem.alloc(0x1c);
        e.mem.set_u32(cause, 0x5000);
        let witnesses = chain(e, &[0x6000, 0x5000]);
        e.mem.set_u32(cause + 4, witnesses);
        let nodes = chain(e, &[cause, 0]);
        e.mem.set_u32(AC_CAUSE_LIST, nodes);
        vec![0x5000]
    })
    .goes_by_address(&[
        0x0066_e200,
        0x0082_56d0,
        0x0068_15c0,
        0x0072_6070,
        0x0055_9450,
    ])
    .run()
    .assert_same();
}

#[test]
fn ac_0066e200_reset() {
    Diff::new(entry!(0x0066_e200, actorcause::fn_0066e200(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w0 = case.word(0);
            cause_world(e);
            let this = e.mem.alloc(0x1c);
            if w0 == 1 {
                let nodes = chain(e, &[0x71, 0x72]);
                e.mem.set_u32(this + 4, nodes);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ac_0066e440_load_game() {
    Diff::new(entry!(
        0x0066_e440,
        actorcause::actor_cause_load_game(Ptr, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let w0 = case.word(0);
        cause_world(e);
        e.register_double(AC_LOAD_VARIABLE, move |_, _| {
            ret(if w0 == 0 { 0 } else { 2 })
        });
        let this = e.mem.alloc(0x1c);
        if w0 == 2 {
            let nodes = chain(e, &[0, 0]);
            e.mem.set_u32(this + 4, nodes);
        }
        vec![this, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn ac_0066e640_init_load_game() {
    Diff::new(entry!(
        0x0066_e640,
        actorcause::actor_cause_init_load_game(Ptr, u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        cause_world(e);
        e.register_double(0x0048_39c0, |_, a| ret(a[0] + 0x100));
        e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
        let this = e.mem.alloc(0x1c);
        if w0 == 1 {
            e.mem.set_u32(this, 0x14);
            let nodes = chain(e, &[0x7000]);
            e.mem.set_u32(this + 4, nodes);
        }
        vec![this, 0]
    })
    .goes_by_address(&[0x0068_15c0, 0x0072_6070])
    .run()
    .assert_same();
}

#[test]
fn ac_0066e750_load_list() {
    Diff::new(entry!(
        0x0066_e750,
        actorcause::actor_cause_load_actor_causes_list(u32)
    ))
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        cause_world(e);
        e.register_double(AC_LOAD_VARIABLE, move |_, _| {
            ret(if w0 == 1 { 2 } else { 0 })
        });
        e.register_double(AC_CAUSE_LOAD_GAME, |_, _| Ret::default());
        vec![0x9000]
    })
    .goes_by_address(&[0x0066_deb0, 0x0068_15c0])
    .run()
    .assert_same();
}

#[test]
fn ac_0066e810_init_load_list() {
    Diff::new(entry!(
        0x0066_e810,
        actorcause::actor_cause_init_load_actor_causes_list(u32)
    ))
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        cause_world(e);
        e.register_double(AC_TEST_0047D3D0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
        e.register_double(0x0048_39c0, |_, a| ret(a[0]));
        e.register_double(0x00ec_43fb, |_, a| ret(a[0]));
        e.register_double(AC_TEST_0042CE10, |_, _| true.into_ret());
        e.mem.set_u32(AC_GAME_STATE, 0);
        let dropped = e.mem.alloc(0x1c);
        let nodes = chain(e, &[dropped, 0]);
        e.mem.set_u32(AC_CAUSE_LIST, nodes);
        vec![0x33]
    })
    .goes_by_address(&[0x0066_e640, 0x0066_e300, 0x0082_56d0, 0x0068_15c0])
    .run()
    .assert_same();
}

#[test]
fn af_00643ff0_follow_radius_fudge() {
    Diff::new(entry!(
        0x0064_3ff0,
        aiformulas::ai_formulas_get_follow_radius_fudge_for_multiple_followers(u32, u32) -> f32
    ))
    .inputs(&[
        Input::Of(&[0x6000, 0x6001]),
        Input::Of(&[0, 0x5000, 0x5001, 0x5002]),
    ])
    .setup(|e, case| {
        let w0 = case.word(0);
        let w1 = case.word(1);
        af_world(e);
        af_set(e, 0x011c_d65c, 0.5);
        e.mem.set_u32(0x011c_de98 + 4, 4);
        e.register_double(0x005d_43c0, |_, _| ret(0x5100));
        e.register_double(0x0042_2700, move |_, _| {
            ret(if w1 == 0x5002 { 0 } else { 0x5200 })
        });
        let list = 0x5200;
        // The list's first node at +0xc: a follower, then an empty node.
        let follower = e.mem.alloc(8);
        e.mem.set_u32(list + 0xc, follower);
        e.mem.set_u32(follower, 0x6000);
        e.mem.set_u32(follower + 4, 0);
        e.register_double(0x0093_44a0, |_, _| ret(0x6300));
        e.register_double(0x0041_ca90, |_, _| ret(1));
        let leader = w1;
        for (form, position) in [(0x6000u32, 0x7000u32), (leader, 0x7004)] {
            if form == 0 {
                continue;
            }
            let vtable = e.mem.alloc(0x200);
            e.mem.set_u32(form, vtable);
            e.mem.set_u32(vtable + 0x1f4, 0x0a00_01f4);
            e.register_double(0x0a00_01f4, move |_, _| ret(position));
        }
        e.register_double(0x0043_9ef0, |_e, a| ret(a[1]));
        e.register_double(0x004a_7290, |_, _| st0(1.5));
        e.register_double(0x0043_d4d0, |_, a| ret(a[0] + 4));
        e.register_double(0x008b_e1b0, |_, _| st0(2.0));
        e.register_double(0x0067_87e0, |_, _| st0(3.0));
        e.register_double(0x0064_4400, |e, a| {
            e.mem.set_u32(a[0] + 8, a[1]);
            Ret::default()
        });
        let buffer = e.mem.alloc(0x80);
        e.register_double(0x0055_8dd0, move |_, a| ret(buffer + a[1] * 0x10));
        e.register_double(0x006c_8980, |_, _| Ret::default());
        e.register_double(FLOAT_PAIR_00404010, |_, a| {
            let (x, y) = (f32::from_bits(a[0]), f32::from_bits(a[1]));
            st0(f64::from(x.max(y)))
        });
        e.register_double(0x0084_54f0, |_, _| Ret::default());
        vec![w0, w1]
    })
    .max_cases(8)
    .float_sweep(8)
    .goes_by_address(&[
        0x0064_42b0,
        0x0064_42e0,
        0x0068_15c0,
        0x0072_6070,
        0x0082_56d0,
        0x0044_ddc0,
    ])
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// bgscamerapath
// ---------------------------------------------------------------------------

const CP_CONDITIONS_OF: u32 = 0x0050_0940;
const CP_ROOT_PATHS: u32 = 0x011c_a700;
const CP_ARRAY_INDEX_OF: u32 = 0x004d_6100;
const CP_ARRAY_FORM_AT: u32 = 0x004d_6170;
const CP_ARRAY_REMOVE_AT: u32 = 0x0048_6b80;
const CP_ARRAY_COMPACT: u32 = 0x0061_bdc0;
const CP_ARRAY_INSERT: u32 = 0x0061_bc10;
const CP_ARRAY_TAKE: u32 = 0x0061_bd20;
const CP_PREVIOUS_PATH_OF: u32 = 0x005f_36f0;
const CP_SET_PREVIOUS_PATH: u32 = 0x008d_7dc0;
const CP_SET_PARENT_PATH: u32 = 0x005f_4bb0;
const CP_ALLOCATE: u32 = 0x0040_1000;
const CP_MEMCPY: u32 = 0x0040_1460;
const CP_MEMCMP: u32 = 0x00ec_4835;
const CP_SHOT_LIST_OF: u32 = 0x0089_1170;
const CP_LIST_REMOVE_ALL: u32 = 0x0047_0470;
const CP_LIST_ADD_TAIL: u32 = 0x0090_5820;
const CP_FORM_DUPLICATE: u32 = 0x0048_67a0;
const CP_MAP_GET_AT: u32 = 0x0085_3130;
const CP_ARRAY_SET_SIZE: u32 = 0x0086_4280;
const CP_FORM_COPY_ALL: u32 = 0x0048_51b0;
const CP_FORM_COMPARE_ALL: u32 = 0x0048_5270;
const CP_CONDITIONS_COPY: u32 = 0x0068_0a70;
const CP_CONDITIONS_COMPARE: u32 = 0x0068_0b70;
const CP_CONDITIONS_SAVE: u32 = 0x0068_0910;

/// An object of `size` bytes whose vtable sends `slots` to doubles at `0x0a00_0000 + slot`.
fn vtable_object(e: &mut Engine, size: u32, slots: &[u32]) -> u32 {
    let object = e.mem.alloc(size);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(object, vtable);
    for slot in slots {
        e.mem.set_u32(vtable + slot, 0x0a00_0000 + slot);
        e.register_double(0x0a00_0000 + slot, |_, _| Ret::default());
    }
    object
}

#[test]
fn cp_0058a380_constructor() {
    Diff::new(entry!(0x0058_a380, bgscamerapath::fn_0058a380(Ptr) -> Ptr))
        .inputs(&[Input::Of(&[0])])
        .goes_by_address(&[0x0058_a620])
        .setup(|e, _| {
            quiet(e, &[0x0048_3370, 0x0068_0890, 0x0096_a2d0, 0x004f_15a0]);
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

#[test]
fn cp_0058a420_deleting_destructor() {
    Diff::new(entry!(0x0058_a420, bgscamerapath::fn_0058a420(Ptr, u32) -> Ptr))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            quiet(e, &[0x0058_a450, 0x0040_1030]);
            vec![e.mem.alloc(0x38), w0]
        })
        .run()
        .assert_same();
}

#[test]
fn cp_0058a450_destructor() {
    Diff::new(entry!(0x0058_a450, bgscamerapath::fn_0058a450(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.map(0x011c_3000, 0x1000);
            e.map(0x011c_a000, 0x1000);
            e.mem.set_u32(0x011c_3f2c, 0x8000);
            e.mem.set_u32(CP_ROOT_PATHS, 0x9000);
            quiet(
                e,
                &[
                    CP_CONDITIONS_OF,
                    0x0068_0fe0,
                    0x0047_0470,
                    0x0042_26e0,
                    0x0058_b730,
                    CP_ARRAY_REMOVE_AT,
                    CP_ARRAY_COMPACT,
                    CP_SET_PREVIOUS_PATH,
                    CP_SET_PARENT_PATH,
                    0x0046_ffb0,
                    0x0068_08b0,
                    0x0048_3630,
                ],
            );
            e.register_double(CP_PREVIOUS_PATH_OF, |e, a| ret(e.mem.u32(a[0] + 0x34)));
            e.register_double(CP_ARRAY_INDEX_OF, |_, _| ret(4));
            e.register_double(CP_ARRAY_FORM_AT, |_, _| ret(0x7777));
            e.register_double(0x0067_1d10, move |_, _| {
                ret(if w0 & 1 != 0 { 0x5100 } else { 0 })
            });
            e.register_double(0x0058_b600, |_, _| ret(1));
            let child = vtable_object(e, 0x38, &[0x10]);
            let children = vtable_object(e, 0x18, &[0]);
            e.register_double(0x0058_b630, move |_, _| ret(child));
            let this = e.mem.alloc(0x38);
            if w0 & 2 != 0 {
                e.mem.set_u32(this + 0x2c, children);
            }
            e.mem.set_u32(this + 0x34, 0x6666);
            vec![this]
        })
        .goes_by_address(&[0x0058_a650, 0x0067_1d10, 0x0068_15c0])
        .run()
        .assert_same();
}

#[test]
fn cp_0058a620_start_values() {
    Diff::new(entry!(0x0058_a620, bgscamerapath::fn_0058a620(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x38);
            e.mem.write(this, &[0xcc; 0x38]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn cp_0058a650_clear() {
    Diff::new(entry!(0x0058_a650, bgscamerapath::fn_0058a650(Ptr)))
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
            quiet(e, &[0x0068_0fe0, 0x0047_0470]);
            vec![e.mem.alloc(0x38)]
        })
        .run()
        .assert_same();
}

#[test]
fn cp_0058a9e0_load() {
    const OBND: u32 = u32::from_le_bytes(*b"OBND");
    const CTDA: u32 = u32::from_le_bytes(*b"CTDA");
    const DATA: u32 = u32::from_le_bytes(*b"DATA");
    const EDID: u32 = u32::from_le_bytes(*b"EDID");
    const ANAM: u32 = u32::from_le_bytes(*b"ANAM");
    const SNAM: u32 = u32::from_le_bytes(*b"SNAM");
    Diff::new(entry!(0x0058_a9e0, bgscamerapath::bgs_camera_path_load(Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            use std::cell::RefCell;
            use std::rc::Rc;
            e.map(0x011c_a000, 0x1000);
            e.mem.set_u32(CP_ROOT_PATHS, 0x9000);
            let this = vtable_object(e, 0x38, &[0xe0, 0x134]);
            let file = e.mem.alloc(0x40);
            let tags: Vec<u32> = match w0 {
                0 => vec![],
                1 => vec![],
                _ => vec![OBND, CTDA, DATA, EDID, ANAM, SNAM],
            };
            let queue = Rc::new(RefCell::new(tags));
            e.register_double(0x0047_2660, move |_, _| {
                ret(if w0 == 0 { 0x5b } else { 0x5c })
            });
            e.register_double(0x0058_b960, move |_, _| {
                ret(if w0 == 1 { this } else { 0x5100 })
            });
            e.register_double(0x004d_6100, |_, _| ret(2));
            quiet(
                e,
                &[
                    0x0048_6b80,
                    0x0061_bdc0,
                    0x0048_5110,
                    0x0068_0960,
                    0x0048_61f0,
                    0x0046_2230,
                    0x005f_fbf0,
                    0x0090_5820,
                ],
            );
            e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
            let q = queue.clone();
            e.register_double(0x0047_26b0, move |_, _| {
                ret(q.borrow().first().copied().unwrap_or(0))
            });
            let q = queue;
            e.register_double(0x0047_26f0, move |_, _| {
                q.borrow_mut().remove(0);
                ret(u32::from(!q.borrow().is_empty()))
            });
            e.register_double(0x0040_1660, |_, _| ret(8));
            e.register_double(0x0047_2890, |_, _| Ret::default());
            e.register_double(0x0047_27f0, |e, a| {
                e.mem.set_u32(a[1], 0x0303);
                Ret::default()
            });
            e.register_double(0x0040_1680, |_, _| false.into_ret());
            e.register_double(0x0040_3d30, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret::default()
            });
            vec![this, file]
        })
        .goes_by_address(&[0x0068_15c0])
        .run()
        .assert_same();
}

#[test]
fn cp_0058ad90_init_item() {
    Diff::new(entry!(
        0x0058_ad90,
        bgscamerapath::bgs_camera_path_init_item(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.register_double(0x0040_13e0, move |_, _| (w0 == 0).into_ret());
        e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
        e.register_double(0x0068_0a20, |_, _| Ret::default());
        e.register_double(0x0058_b960, |_, _| ret(0x5100));
        e.register_double(0x0048_4ab0, |_, _| Ret::default());
        e.register_double(0x0047_4cb0, move |_, _| ret(u32::from(w0 != 4)));
        e.register_double(0x005b_5e40, |_, _| Ret::default());
        e.register_double(0x0090_5330, |_, _| Ret::default());
        e.register_double(0x0063_f7b0, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            Ret::default()
        });
        e.register_double(0x0072_6c60, |_, _| Ret::default());
        e.register_double(0x0048_4e60, |_, _| ret(0x77));
        e.register_double(0x0048_5d50, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[0], id | 0x0100_0000);
            Ret::default()
        });
        e.register_double(0x0048_39c0, |_, a| ret(a[0]));
        e.register_double(0x00ec_43fb, move |_, a| ret(if w0 == 2 { 0 } else { a[0] }));
        let this = vtable_object(e, 0x38, &[0x130]);
        // The shot list: two nodes, the first holding 0x42, the second empty.
        let first = e.mem.alloc(8);
        let second = e.mem.alloc(8);
        e.mem.set_u32(first, 0x42);
        e.mem.set_u32(first + 4, second);
        e.register_double(0x0089_1170, move |_, _| ret(first));
        vec![this]
    })
    .goes_by_address(&[0x0082_56d0, 0x0068_15c0, 0x0072_6070])
    .run()
    .assert_same();
}

#[test]
fn cp_0058aef0_init_parents() {
    Diff::new(entry!(0x0058_aef0, bgscamerapath::bgs_camera_path_init_parents(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.map(0x011c_a000, 0x1000);
            e.mem.set_u32(CP_ROOT_PATHS, 0x9000);
            let this = e.mem.alloc(0x38);
            e.mem.set_u32(this + 8, if w0 & 1 != 0 { 0x20 } else { 0 });
            e.mem.set_u32(
                this + 0x30,
                if w0 == 1 || w0 == 3 {
                    0x42
                } else if w0 == 2 {
                    0x43
                } else {
                    0
                },
            );
            e.mem.set_u32(
                this + 0x34,
                if w0 == 3 {
                    0x44
                } else if w0 == 4 {
                    0x45
                } else {
                    0
                },
            );
            e.register_double(0x0048_4e60, |_, _| ret(0x77));
            e.register_double(0x0048_5d50, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], id | 0x0100_0000);
                Ret::default()
            });
            e.register_double(0x0048_39c0, move |_, a| ret(if w0 == 2 { 0 } else { a[0] }));
            e.register_double(0x00ec_43fb, move |_, a| ret(if w0 == 4 { 0 } else { a[0] }));
            e.register_double(CP_SET_PARENT_PATH, |_, _| Ret::default());
            e.register_double(CP_SET_PREVIOUS_PATH, |_, _| Ret::default());
            let child_array = e.mem.alloc(0x20);
            e.mem.set_u32(child_array + 0xc, 1);
            e.register_double(0x0058_b350, move |_, _| {
                ret(if w0 == 0 { 0 } else { child_array })
            });
            e.register_double(CP_ARRAY_INDEX_OF, |_, _| ret(3));
            e.register_double(CP_ARRAY_INSERT, |_, _| Ret::default());
            e.register_double(0x0058_b190, |_, _| Ret::default());
            e.register_double(0x0040_37b0, |_, _| Ret::default());
            e.register_double(0x0040_37d0, |_, _| Ret::default());
            e.register_double(0x005b_5e40, |_, _| Ret::default());
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x90, 0x0a00_0090);
            e.register_double(0x0a00_0090, |_, _| Ret::default());
            vec![this]
        })
        .goes_by_address(&[
            0x0058_b350,
            0x0058_b190,
            0x0068_15c0,
            0x0044_0d80,
            0x0084_e3a0,
            0x0055_9450,
        ])
        .run()
        .assert_same();
}

#[test]
fn cp_0058b190_fix_next_paths() {
    Diff::new(entry!(
        0x0058_b190,
        bgscamerapath::bgs_camera_path_fix_next_paths(Ptr, u32)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        let w0 = case.word(0);
        let this = e.mem.alloc(0x38);
        let array = e.mem.alloc(0x20);
        let data = e.mem.alloc(0x40);
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 0xc, 4);
        // Entries: a non-path, this path, and one or two paths whose previous is this one; case
        // 6 puts the next path before this one, so the skipped count moves the insert index.
        let entries: [u32; 4] = match w0 {
            6 => [0x2000, 0x1000, this, 0x3000],
            _ => [0x1000, this, 0x2000, 0x3000],
        };
        for (i, entry) in entries.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *entry);
        }
        e.register_double(0x00ec_43fb, move |_, a| {
            ret(match a[0] {
                0x1000 => 0,
                entry if entry == this => this,
                0x2000 if w0 != 3 => 0x2000,
                0x3000 if w0 == 5 => 0x3000,
                _ => 0,
            })
        });
        e.register_double(CP_PREVIOUS_PATH_OF, move |_, a| {
            ret(if a[0] == 0x2000 || a[0] == 0x3000 {
                this
            } else {
                0
            })
        });
        // The array's take and insert move its entries, so the recursive call ends.
        e.register_double(CP_ARRAY_TAKE, |e, a| {
            let data = e.mem.u32(a[0] + 4);
            let count = e.mem.u32(a[0] + 0xc);
            let index = a[1];
            e.mem.set_u32(a[2], e.mem.u32(data + index * 4));
            for i in index..count - 1 {
                e.mem.set_u32(data + i * 4, e.mem.u32(data + (i + 1) * 4));
            }
            e.mem.set_u32(a[0] + 0xc, count - 1);
            Ret::default()
        });
        e.register_double(CP_ARRAY_INSERT, |e, a| {
            let data = e.mem.u32(a[0] + 4);
            let count = e.mem.u32(a[0] + 0xc);
            let index = a[1];
            for i in (index..count).rev() {
                e.mem.set_u32(data + (i + 1) * 4, e.mem.u32(data + i * 4));
            }
            e.mem.set_u32(data + index * 4, a[2]);
            e.mem.set_u32(a[0] + 0xc, count + 1);
            Ret::default()
        });
        e.register_double(CP_ARRAY_COMPACT, |_, _| Ret::default());
        e.register_double(0x0040_37b0, |_, _| Ret::default());
        e.register_double(0x0040_37d0, |_, _| Ret::default());
        e.register_double(0x005b_5e40, |_, _| Ret::default());
        let vtable = e.mem.alloc(0x100);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x90, 0x0a00_0090);
        e.register_double(0x0a00_0090, |_, _| Ret::default());
        vec![this, if w0 == 0 { 0 } else { array }]
    })
    .max_cases(7)
    .run()
    .assert_same();
}

#[test]
fn cp_0058b350_child_array() {
    Diff::new(entry!(0x0058_b350, bgscamerapath::fn_0058b350(Ptr) -> u32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.register_double(CP_ALLOCATE, move |e, a| {
                ret(if w0 == 2 { 0 } else { e.mem.alloc(a[0]) })
            });
            e.register_double(0x0058_b3f0, |_, a| ret(a[0] + 0x10));
            let this = e.mem.alloc(0x38);
            if w0 == 1 {
                e.mem.set_u32(this + 0x2c, 0x7777);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn cp_0058a680_copy() {
    Diff::new(entry!(0x0058_a680, bgscamerapath::fn_0058a680(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x38);
            let other = e.mem.alloc(0x38);
            e.mem.set_u32(other, 0x6000);
            e.register_double(0x00ec_43fb, move |_, a| ret(if w0 == 1 { a[0] } else { 0 }));
            quiet(
                e,
                &[
                    CP_FORM_COPY_ALL,
                    CP_CONDITIONS_COPY,
                    CP_MEMCPY,
                    CP_LIST_REMOVE_ALL,
                    CP_LIST_ADD_TAIL,
                ],
            );
            e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
            e.register_double(CP_SHOT_LIST_OF, |_, a| ret(a[0] + 0x20));
            let shot_node = e.mem.alloc(8);
            e.mem.set_u32(shot_node, 0x1234);
            e.mem.set_u32(shot_node + 4, 0);
            e.mem.set_u32(other + 0x20, shot_node);
            vec![this, other]
        })
        .max_cases(2)
        .goes_by_address(&[0x0082_56d0, 0x0068_15c0, 0x0072_6070])
        .run()
        .assert_same();
}

#[test]
fn cp_0058a750_compare() {
    Diff::new(entry!(0x0058_a750, bgscamerapath::fn_0058a750(Ptr, Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x38);
            let other = e.mem.alloc(0x38);
            e.mem.set_u32(other, 0x6000);
            e.register_double(0x00ec_43fb, move |_, a| ret(if w0 == 0 { 0 } else { a[0] }));
            e.register_double(CP_FORM_COMPARE_ALL, move |_, _| {
                u32::from(w0 == 1).into_ret()
            });
            e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
            e.register_double(CP_CONDITIONS_COMPARE, move |_, _| {
                u32::from(w0 == 2).into_ret()
            });
            e.register_double(CP_MEMCMP, move |_, _| ret(u32::from(w0 == 3)));
            e.register_double(CP_SHOT_LIST_OF, |_, a| ret(a[0] + 0x20));
            // this: one node; other: two nodes whose first item differs on case 4.
            let our_node = e.mem.alloc(8);
            e.mem.set_u32(our_node, 0x11);
            e.mem.set_u32(our_node + 4, 0);
            let their_first = e.mem.alloc(8);
            let their_second = e.mem.alloc(8);
            e.mem
                .set_u32(their_first, if w0 == 4 { 0x22 } else { 0x11 });
            e.mem.set_u32(their_first + 4, their_second);
            e.mem.set_u32(their_second, 0x33);
            e.mem.set_u32(their_second + 4, 0);
            e.mem
                .set_u32(this + 0x20, if w0 == 5 { 0 } else { our_node });
            e.mem.set_u32(other + 0x20, their_first);
            vec![this, other]
        })
        .max_cases(7)
        .goes_by_address(&[0x0082_56d0, 0x0068_15c0])
        .run()
        .assert_same();
}

#[test]
fn cp_0058a870_duplicate() {
    Diff::new(entry!(0x0058_a870, bgscamerapath::fn_0058a870(Ptr, u8, u32) -> u32))
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x38);
            let parent = e.mem.alloc(0x10);
            let previous = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x30, parent);
            e.mem.set_u32(this + 0x34, previous);
            let data = e.mem.alloc(0x20);
            if w0 == 1 {
                let children = e.mem.alloc(0x20);
                e.mem.set_u32(children + 4, data);
                e.mem.set_u32(children + 0xc, 2);
                for i in 0..2u32 {
                    let child = vtable_object(e, 0x38, &[0x40]);
                    e.mem.set_u32(data + 4 * i, child);
                }
                e.mem.set_u32(this + 0x2c, children);
            }
            e.register_double(CP_FORM_DUPLICATE, |_, _| ret(0x6100));
            e.register_double(0x00ec_43fb, |_, _| ret(0x6200));
            e.register_double(CP_SET_PARENT_PATH, |_, _| Ret::default());
            e.register_double(CP_SET_PREVIOUS_PATH, |_, _| Ret::default());
            e.register_double(CP_MAP_GET_AT, |e, a| {
                let mapped = e.mem.u32(a[1]) + 0x10;
                e.mem.set_u32(a[2], mapped);
                true.into_ret()
            });
            e.register_double(CP_ARRAY_COMPACT, |_, _| Ret::default());
            e.register_double(0x0058_b350, |_, _| ret(0x8500));
            e.register_double(CP_ARRAY_SET_SIZE, |_, _| Ret::default());
            e.register_double(CP_ARRAY_TAKE, |_, _| Ret::default());
            let child = vtable_object(e, 0x38, &[0x40]);
            e.mem.set_u32(data, child);
            vec![this, w0, 0x7000]
        })
        .goes_by_address(&[0x0058_b350, 0x0084_e3a0, 0x0087_7a30])
        .run()
        .assert_same();
}

#[test]
fn cp_0058ac10_save() {
    Diff::new(entry!(0x0058_ac10, bgscamerapath::fn_0058ac10(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x38);
            let parent = e.mem.alloc(0x20);
            let previous = e.mem.alloc(0x20);
            e.mem.set_u32(this + 8, if w0 & 1 != 0 { 0x20 } else { 0 });
            e.mem.set_u32(this + 0x30, if w0 == 2 { parent } else { 0 });
            e.mem
                .set_u32(this + 0x34, if w0 == 1 { previous } else { 0 });
            e.mem.set_u32(this + 0x28, 0x77);
            e.register_double(CP_CONDITIONS_OF, |_, a| ret(a[0] + 0x18));
            quiet(
                e,
                &[
                    0x0048_55a0,
                    CP_CONDITIONS_SAVE,
                    0x0040_3d30,
                    0x0040_1500,
                    0x0046_2230,
                    0x0048_5990,
                    0x0048_3710,
                    0x0048_5e20,
                    0x0048_5910,
                    0x0048_5680,
                ],
            );
            e.register_double(CP_PREVIOUS_PATH_OF, move |_, a| {
                if w0 == 1 && a[0] == previous {
                    ret(previous)
                } else {
                    ret(0)
                }
            });
            e.register_double(CP_SHOT_LIST_OF, |_, a| ret(a[0] + 0x20));
            let shot = e.mem.alloc(0x10);
            let node = e.mem.alloc(8);
            e.mem.set_u32(node, shot);
            e.mem.set_u32(this + 0x20, node);
            vec![this]
        })
        .goes_by_address(&[
            0x0067_1d10,
            0x0044_0d80,
            0x0082_56d0,
            0x0068_15c0,
            0x0072_6070,
            0x0084_e3a0,
        ])
        .run()
        .assert_same();
}

#[test]
fn cp_0058b730_remove_child() {
    Diff::new(entry!(0x0058_b730, bgscamerapath::fn_0058b730(Ptr, u32)))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x38);
            if w0 == 2 {
                let block = e.mem.alloc(0x18);
                e.mem.set_u32(this + 0x2c, block);
            }
            e.register_double(0x0058_b680, |_, _| ret(3));
            e.register_double(0x0058_b6c0, |_, _| Ret::default());
            vec![this, if w0 == 0 { 0 } else { 0x9000 }]
        })
        .run()
        .assert_same();
}

// ---------------------------------------------------------------------------
// bgscamerapathmanager
// ---------------------------------------------------------------------------

const CM_DEFAULT_PATH: u32 = 0x011c_a704;
const CM_LOOKUP_FORM: u32 = 0x0048_39c0;
const CM_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CM_ALLOCATE: u32 = 0x0040_1000;
const CM_PATH_CONSTRUCT: u32 = 0x0058_a380;
const CM_ARRAY_INSERT: u32 = 0x0061_bc10;
const CM_ARRAY_FORM_AT: u32 = 0x004d_6170;
const CM_PATHS_COUNT: u32 = 0x0065_8930;
const CM_PATHS_SET: u32 = 0x0096_ae90;
const CM_INIT_PARENTS: u32 = 0x0058_aef0;

#[test]
fn cm_0058b850_create_default_path() {
    Diff::new(entry!(
        0x0058_b850,
        bgscamerapathmanager::bgs_camera_path_manager_create_default_path(Ptr)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.map(0x011c_a000, 0x1000);
        e.mem
            .set_u32(CM_DEFAULT_PATH, if w0 == 0 { 0 } else { 0x4000 });
        e.register_double(CM_LOOKUP_FORM, |_, a| ret(a[0] + 0x100));
        e.register_double(CM_DYNAMIC_CAST, move |_, a| {
            ret(if w0 == 1 {
                0
            } else if w0 == 2 {
                a[0]
            } else {
                0
            })
        });
        e.register_double(CM_ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
        e.register_double(CM_PATH_CONSTRUCT, |e, a| {
            let vtable = e.mem.alloc(0x140);
            e.mem.set_u32(a[0], vtable);
            for slot in [0x128u32, 0x134] {
                e.mem.set_u32(vtable + slot, 0x0a00_0000 + slot);
                e.register_double(0x0a00_0000 + slot, |_, _| Ret::default());
            }
            ret(a[0])
        });
        e.register_double(CM_ARRAY_INSERT, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0xc, 5);
        vec![this]
    })
    .goes_by_address(&[0x0084_e3a0])
    .run()
    .assert_same();
}

#[test]
fn cm_0058b960_default_path() {
    Diff::new(entry!(0x0058_b960, bgscamerapathmanager::fn_0058b960() -> u32))
        .cases()
        .inputs(&[])
        .setup(|e, _| {
            e.map(0x011c_a000, 0x1000);
            e.mem.set_u32(CM_DEFAULT_PATH, 0x1234);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn cm_0058b970_init_paths() {
    Diff::new(entry!(0x0058_b970, bgscamerapathmanager::fn_0058b970(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let this = e.mem.alloc(0x40);
            let paths = this + 0x18;
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(paths + 4, data);
            e.register_double(CM_PATHS_COUNT, |_, _| ret(3));
            e.register_double(0x0040_13e0, move |_, a| {
                (w0 == 0 && a[0] == 0x2000).into_ret()
            });
            e.register_double(CM_INIT_PARENTS, move |_, _| (w0 == 2).into_ret());
            e.register_double(CM_PATHS_SET, |_, _| Ret::default());
            e.register_double(0x0060_0bc0, |_, _| Ret::default());
            let first = vtable_object(e, 0x40, &[0x88]);
            let second = vtable_object(e, 0x40, &[0x88]);
            e.mem.set_u32(data, first);
            e.mem.set_u32(data + 4, second);
            e.mem.set_u32(data + 8, 0);
            let _ = first;
            let _ = second;
            vec![this]
        })
        .goes_by_address(&[0x0087_7a30])
        .run()
        .assert_same();
}

#[test]
fn cm_0058ba40_destroy_root_path_array_forms() {
    Diff::new(entry!(
        0x0058_ba40,
        bgscamerapathmanager::bgs_camera_path_manager_destroy_root_path_array_forms(Ptr)
    ))
    .cases()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let w0 = case.word(0);
        e.map(0x011c_a000, 0x1000);
        let forms = [
            vtable_object(e, 0x40, &[0x10]),
            vtable_object(e, 0x40, &[0x10]),
        ];
        e.register_double(
            CM_ARRAY_FORM_AT,
            move |_, a| ret(forms[(a[1] & 1) as usize]),
        );
        e.register_double(CM_DYNAMIC_CAST, move |_, a| {
            ret(if w0 == 1 { a[0] } else { 0 })
        });
        e.register_double(CM_PATHS_COUNT, |_, _| ret(2));
        e.register_double(0x005e_03d0, |_, _| Ret::default());
        e.register_double(0x0086_3db0, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0xc, 2);
        let paths = this + 0x18;
        let data = e.mem.alloc(0x20);
        e.mem.set_u32(paths + 4, data);
        let first = vtable_object(e, 0x40, &[0x10]);
        let second = vtable_object(e, 0x40, &[0x10]);
        e.mem.set_u32(data, first);
        e.mem.set_u32(data + 4, second);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn af_006442b0_array_constructor() {
    Diff::new(entry!(0x0064_42b0, aiformulas::fn_006442b0(Ptr, u32) -> Ptr))
        .cases()
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.register_double(0x0064_4400, |_, _| Ret::default());
            vec![e.mem.alloc(0x10), w0]
        })
        .run()
        .assert_same();
}

#[test]
fn af_006442e0_array_destructor() {
    Diff::new(entry!(0x0064_42e0, aiformulas::fn_006442e0(Ptr)))
        .cases()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register_double(0x0084_54f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn af_00644300_comparator() {
    Diff::new(entry!(0x0064_4300, aiformulas::fn_00644300(Ptr, Ptr) -> i32))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            e.mem.set_f32(first + 4, if w0 == 0 { 1.0 } else { 3.0 });
            e.mem.set_f32(first + 8, 2.0);
            e.mem.set_f32(second + 4, 1.5);
            e.mem.set_f32(second + 8, if w0 == 2 { 2.0 } else { 1.0 });
            vec![first, second]
        })
        .run()
        .assert_same();
}

#[test]
fn af_00644350_element_order() {
    Diff::new(entry!(0x0064_4350, aiformulas::fn_00644350(Ptr, Ptr) -> bool))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let w0 = case.word(0);
            let first = e.mem.alloc(0x10);
            let second = e.mem.alloc(0x10);
            let (a8, b8) = match w0 {
                0 => (2.0f32, 2.0),
                1 => (2.0, 1.0),
                2 => (1.0, 2.0),
                _ => (f32::NAN, 2.0),
            };
            e.mem.set_f32(first + 4, 1.0);
            e.mem.set_f32(first + 8, a8);
            e.mem.set_f32(second + 4, 1.5);
            e.mem.set_f32(second + 8, b8);
            vec![first, second]
        })
        .run()
        .assert_same();
}

#[test]
fn af_006443d0_array_deleting_destructor() {
    Diff::new(entry!(0x0064_43d0, aiformulas::fn_006443d0(Ptr, u32) -> Ptr))
        .cases()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let w0 = case.word(0);
            e.register_double(0x0084_54f0, |_, _| Ret::default());
            e.register_double(0x0040_1030, |_, _| Ret::default());
            vec![e.mem.alloc(0x10), w0]
        })
        .run()
        .assert_same();
}
