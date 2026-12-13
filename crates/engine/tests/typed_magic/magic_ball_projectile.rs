//! The ball projectile (`magic::magic_ball_projectile`) against its translation.
//!
//! What stands in: the exe's constants and globals, the projectile's vtable slots (the node,
//! the position, the light and sound hooks), the Havok, audio and node functions it calls, the
//! settings and the allocator. Where a test names the magic family, the batch's own functions
//! run natively in the typed run; where it doesn't, a typed call goes by address and runs the
//! translation it names.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, F32_VALUES};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_ball_projectile as projectile};

// The exe's globals and constants (the addresses the translation reads).
const PROXY_OF_OBJECT: u32 = 0x0062_0b80;
const PROXY_SET_LINEAR_VELOCITY: u32 = 0x00ca_c960;
const VECTOR_SCALE_COPY: u32 = 0x004a_3e00;
const CHARACTER_CONTROLLER_CALL: u32 = 0x00c6_e050;
const FLAG_SET_OR_CLEAR: u32 = 0x0062_9670;
const WORLD_OBJECT_GET_AV_OBJECT: u32 = 0x00c8_5c80;
const MAGIC_BALL_PROJECTILE_VTABLE: u32 = 0x0107_a554;
const MAGIC_BALL_PROJECTILE_SECOND_VTABLE: u32 = 0x0107_a548;
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
const MAGIC_PROJECTILE_DESTRUCTOR: u32 = 0x0081_de70;
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
const MAGIC_PROJECTILE_SAVE_GAME: u32 = 0x0081_e8c0;
const MAGIC_PROJECTILE_LOAD_GAME: u32 = 0x0081_e980;
const MAGIC_PROJECTILE_INIT_LOAD_GAME: u32 = 0x0081_ea40;
const MAGIC_PROJECTILE_SAVE_SIZE: u32 = 0x0081_e830;
const MOBILE_OBJECT_FINISH_INIT_LOAD_GAME: u32 = 0x0093_2520;
const PROJECTILE_WITHOUT_LOCATION: u32 = 0x0081_e570;
const PROJECTILE_WITH_LOCATION: u32 = 0x0057_0f70;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_ID: u32 = 0x00ad_73b0;
const MAKE_SOUND_HANDLE: u32 = 0x0093_3150;
const BASE_FORM: u32 = 0x004f_d400;
const PROJECTILE_FLIGHT_SOUND: u32 = 0x004f_d3c0;
const PROJECTILE_LIGHT: u32 = 0x004f_d380;
const PROJECTILE_IMPACT_SOUND: u32 = 0x008c_e390;
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SPEED_SETTING: u32 = 0x011d_16f8;
const COUNT_SETTING: u32 = 0x011d_1c28;
const DISTANCE_SETTING: u32 = 0x011d_1d00;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;
const RUNNING_TOTAL: u32 = 0x011d_c778;
const TOTAL_PART: u32 = 0x0040_4010;
const PLAYER: u32 = 0x011d_ea3c;
const PROJECTILE_CASTER: u32 = 0x0091_85e0;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const PARENT_CELL: u32 = 0x008d_6f30;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
const FORM_SET_FLAG: u32 = 0x0048_4b60;
const FORM_SET_DISABLED: u32 = 0x0048_4af0;
const SAVE_DATA: u32 = 0x0048_4ce0;
const LOAD_DATA: u32 = 0x0048_4d00;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_WORD: u32 = 0x0085_79b0;
const LOAD_WORD: u32 = 0x0085_79e0;
const SAVE_LOAD_FLAG: u32 = 0x0047_c850;
const COPY_MEMORY: u32 = 0x0040_1460;
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const ANGLES: u32 = 0x0043_0830;
const MATRIX_FROM_ANGLES: u32 = 0x00a5_9660;
const PROCESS_SELECTIVE_UPDATE: u32 = 0x00c4_b500;
const NODE_CONTROLLER_SOURCE: u32 = 0x0043_b230;
const CONTROLLER_MANAGER_OF: u32 = 0x0065_3270;
const CONTROLLER_MANAGERS: u32 = 0x011f_36ac;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const FIND_SEQUENCE: u32 = 0x0047_a520;
const DEACTIVATE_ALL: u32 = 0x0048_fef0;
const ACTIVATE_SEQUENCE: u32 = 0x0047_aab0;
const MANAGER_FLAG: u32 = 0x0047_aa40;
const SEQUENCE_SET_FLOAT: u32 = 0x0098_adb0;
const SEQUENCE_FIRST_FLOAT: u32 = 0x0050_8120;
const SEQUENCE_SECOND_FLOAT: u32 = 0x0050_8100;
const SEQUENCE_WORD: u32 = 0x0080_41a0;
const TEXT_SPECIAL_IDLE_PROJECTILE: u32 = 0x0107_a874;
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;
const TEXT_AREA_EFFECT: u32 = 0x0107_a88c;
const FLOAT_MAX: u32 = 0x0107_a510;
const FRAME_TIME: u32 = 0x011c_3c08;
const TENTH: u32 = 0x0101_ffa0;
const THREE_QUARTERS: u32 = 0x0101_de30;
const SIXTY: u32 = 0x0101_2638;
const ZERO: u32 = 0x0101_2060;
const EIGHT: u32 = 0x0102_40b0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const UPDATE_DATA_INIT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const MAGIC_LIGHT_DESTRUCTOR: u32 = 0x0081_c240;
const MAGIC_LIGHT_CONSTRUCTOR: u32 = 0x0081_bf80;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
const MAGIC_LIGHT_FADE: u32 = 0x0081_c470;
const MAGIC_LIGHT_TRANSFER: u32 = 0x0081_c4a0;
const MAGIC_LIGHT_GET_FLOAT: u32 = 0x0062_1b00;
const MAGIC_LIGHT_SET_FLOAT: u32 = 0x0062_1b20;
const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
const CONTROLLER_INFO_CONSTRUCT: u32 = 0x00c6_da50;
const CONTROLLER_INFO_DESTRUCT: u32 = 0x00c6_de10;
const CONTROLLER_INFO_SET_NODE: u32 = 0x008a_c890;
const CONTROLLER_INFO_SET_WORLD: u32 = 0x0085_7230;
const CONTROLLER_INFO_SET_FLOAT: u32 = 0x0040_7860;
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const SPHERE_SHAPE_CONSTRUCTOR: u32 = 0x0056_e950;
const ALLOCATE_CONTROLLER: u32 = 0x0055_3300;
const CHARACTER_CONTROLLER_CONSTRUCTOR: u32 = 0x0080_6eb0;
const ACTOR_COLLISION_INFO: u32 = 0x0093_1ed0;
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const COLLISION_OBJECT_WORLD_OBJECT: u32 = 0x006f_a820;
const WORLD_OBJECT_FILTER: u32 = 0x0043_b4f0;
const FILTER_LAYER: u32 = 0x004a_3a20;
const DEFAULT_LAYER: u32 = 0x005d_be10;
const CONTROLLER_FLAG_SOURCE: u32 = 0x0052_5420;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const CONTROLLER_SET_FLOAT: u32 = 0x0057_b1d0;
const CONTROLLER_WORLD: u32 = 0x0062_1ad0;
const CONTROLLER_SET_WORLD: u32 = 0x00c7_0c90;
const CONTROLLER_SET_NODE: u32 = 0x00c6_d7a0;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const WORLD_FLAG: u32 = 0x004b_ae00;
const SET_WIREFRAME: u32 = 0x00b6_b910;
const WORLD_SET_MOTION: u32 = 0x00c6_a350;
const WORLD_REMOVE_OBJECTS: u32 = 0x00c6_9ee0;
const WORLD_UPDATE_POSITION: u32 = 0x00c6_9f50;
const INFO_FILTER_SET: u32 = 0x0062_22c0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const OBJECT_SET_FILTER: u32 = 0x0062_6cb0;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
const CONTROLLER_HAS_FLAG: u32 = 0x0062_1270;
const HEIGHT_OFFSET: u32 = 0x0045_87d0;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const VECTOR4_SET: u32 = 0x0055_32a0;
const ACTOR_STOPS_EXPLOSION: u32 = 0x008a_ce90;
const PROJECTILE_EFFECT_ITEM: u32 = 0x0058_6150;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const NODE_TRANSFORM: u32 = 0x0046_1130;
const TRANSFORM_APPLY: u32 = 0x004b_4500;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;
const PROJECTILE_EXPLODE_AT: u32 = 0x0081_f000;
const FIND_TARGETS_OV2: u32 = 0x0081_7160;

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

fn ok(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// An object whose vtable maps the given slots (byte offset, target).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let o = e.mem.alloc(0x400);
    let vt = e.mem.alloc(0x800);
    e.mem.set_u32(o, vt);
    for (slot, target) in slots {
        e.mem.set_u32(vt + slot, *target);
    }
    o
}

/// The exe's constants and globals the batch reads, with the pages that hold them.
fn world(e: &mut Engine) {
    for page in [
        0x0101_2000,
        0x0101_5000,
        0x0101_d000,
        0x0101_f000,
        0x0102_0000,
        0x0102_4000,
        0x0107_a000,
        0x011a_9000,
        0x011c_3000,
        0x011d_1000,
        0x011d_c000,
        0x011d_e000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLOAT_MAX, f32::MAX);
    e.mem.set_f32(LOWEST_FLOAT, -f32::MAX);
    e.mem.set_f64(TENTH, 0.1);
    e.mem.set_f64(THREE_QUARTERS, 0.75);
    e.mem.set_f64(SIXTY, 60.0);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(EIGHT, 8.0);
    e.mem.set_u32(PLAYER, 0x0bad_0001);
}

/// A float setting whose value address `00403e20` answers.
fn settings(e: &mut Engine, values: &'static [(u32, f32)]) {
    e.register_double(SETTING_VALUE, move |e, a| {
        let value = values
            .iter()
            .find(|(s, _)| *s == a[0])
            .map(|(_, v)| *v)
            .unwrap_or(0.0);
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, value);
        p.into_ret()
    });
}

// ---- The small field functions ----

#[test]
fn vector_scale_copy_forwards_both_words() {
    Diff::new(entry!(0x0081_0510, projectile::fn_00810510(Ptr, Ptr)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(VECTOR_SCALE_COPY, ok);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn byte_store_at_0x94() {
    Diff::new(entry!(0x0081_0530, projectile::fn_00810530(Ptr, u8)))
        .inputs(&[Input::Word, Input::Of(&[0, 1, 0x1ff, 0xffff_ffff])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x94, 0x1111_1111);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn float_store_at_0x8c_is_quieted() {
    Diff::new(entry!(0x0081_0550, projectile::fn_00810550(Ptr, f32)))
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            vec![this, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn word_store_at_0x9c() {
    Diff::new(entry!(0x0081_0570, projectile::fn_00810570(Ptr, u32)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn info_filter_set_gets_this_plus_0x84_and_both_words() {
    Diff::new(entry!(0x0081_0590, projectile::fn_00810590(Ptr, u32, u32)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(INFO_FILTER_SET, ok);
            let this = e.mem.alloc(0x100);
            vec![this, case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn pointer_assign_at_0xa0() {
    Diff::new(entry!(0x0081_05c0, projectile::fn_008105c0(Ptr, u32)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(POINTER_ASSIGN, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let this = e.mem.alloc(0x100);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_clear_at_0x410_with_mask_0x80000() {
    Diff::new(entry!(0x0081_05e0, projectile::fn_008105e0(Ptr, u8)))
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            e.register(FLAG_SET_OR_CLEAR, ok);
            let this = e.mem.alloc(0x500);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn flag_clear_at_0x410_with_mask_0x100000() {
    Diff::new(entry!(0x0081_0610, projectile::fn_00810610(Ptr, u8)))
        .inputs(&[Input::Word, Input::Flag])
        .setup(|e, case| {
            e.register(FLAG_SET_OR_CLEAR, ok);
            let this = e.mem.alloc(0x500);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn controller_call_with_1000_and_the_word() {
    Diff::new(entry!(0x0081_0640, projectile::fn_00810640(Ptr, u32)))
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, case| {
            e.register(CHARACTER_CONTROLLER_CALL, ok);
            let this = e.mem.alloc(0x100);
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn float_store_at_0x548_is_quieted() {
    Diff::new(entry!(0x0081_06b0, projectile::fn_008106b0(Ptr, f32)))
        .inputs(&[Input::Word, Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x600);
            vec![this, case.f32(1).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn float_at_0x53c_in_st0() {
    Diff::new(entry!(0x0081_0a80, projectile::fn_00810a80(Ptr) -> f64))
        .inputs(&[Input::Of(F32_VALUES)])
        .setup(|e, case| {
            let this = e.mem.alloc(0x600);
            e.mem.set_u32(this + 0x53c, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn bit_0x4000_set_or_cleared() {
    Diff::new(entry!(0x0081_0f90, projectile::fn_00810f90(Ptr, u8)))
        .inputs(&[Input::Of(&[0, 0x1_4001, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this, case.word(0));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn word_at_0x98() {
    Diff::new(entry!(0x0081_0fd0, projectile::fn_00810fd0(Ptr) -> u32))
        .inputs(&[Input::Of(&[0, 0x1234, 0xdead_beef])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0x98, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The leaf-calling functions ----

#[test]
fn world_object_of_the_slot_at_0x594() {
    Diff::new(entry!(0x0081_0660, projectile::fn_00810660(Ptr) -> u32))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x600);
            e.mem.set_u32(this + 0x594, case.word(0));
            e.register(WORLD_OBJECT_GET_AV_OBJECT, |_, a| ret(a[0] + 0x10));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn collision_filter_set_on_the_slot_object() {
    Diff::new(entry!(
        0x0081_0ff0,
        projectile::bhk_character_controller_set_collision_filter(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 0x9000]), Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x600);
        e.mem.set_u32(this + 0x594, case.word(0));
        e.register(OBJECT_SET_FILTER, ok);
        vec![this, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn state_and_flag_gate() {
    Diff::new(entry!(0x0081_1030, projectile::fn_00811030(Ptr) -> bool))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0xac, case.word(0) & 3);
            e.mem.set_u32(this + 8, (case.word(0) & 4) << 3);
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The running total and the light ----

#[test]
fn running_total_adds_the_setting_part() {
    Diff::new(entry!(0x0080_fae0, projectile::fn_0080fae0(f32)))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.map(0x011d_c000, 0x1000);
            e.mem.set_f32(RUNNING_TOTAL, 1.5);
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn running_total_takes_the_part_away() {
    Diff::new(entry!(0x0080_fc90, projectile::fn_0080fc90(f32)))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            e.map(0x011d_c000, 0x1000);
            e.mem.set_f32(RUNNING_TOTAL, 3.0);
            e.register(TOTAL_PART, |_, _| st0(0.75));
            vec![case.f32(0).to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn deleting_destructor_deletes_when_flagged() {
    Diff::new(entry!(0x0080_fcc0, projectile::fn_0080fcc0(Ptr, u32) -> Ptr))
        .inputs(&[Input::Word, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(MAGIC_LIGHT_DESTRUCTOR, ok);
            e.register(DEALLOCATE, ok);
            vec![0x4000, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn velocity_set_only_with_a_proxy() {
    Diff::new(entry!(0x0080_fb00, projectile::fn_0080fb00(Ptr, Ptr)))
        .inputs(&[Input::Of(&[0, 0x4000]), Input::Word])
        .setup(|e, case| {
            e.register(PROXY_OF_OBJECT, |_, a| ret(a[0] + 0x100));
            e.register(PROXY_SET_LINEAR_VELOCITY, ok);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn destructor_releases_the_sound_and_the_light() {
    Diff::new(entry!(0x0080_fb30, projectile::fn_0080fb30(Ptr)))
        .family(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 0x4400])])
        .setup(|e, case| {
            world(e);
            for addr in [
                SOUND_HANDLE_STOP,
                SOUND_HANDLE_RELEASE,
                SOUND_HANDLE_DESTRUCT,
                MAGIC_PROJECTILE_DESTRUCTOR,
                MAGIC_LIGHT_DESTRUCTOR,
                DEALLOCATE,
            ] {
                e.register(addr, ok);
            }
            e.register(SOUND_HANDLE_IS_VALID, |_, _| ret(1));
            e.register(TOTAL_PART, |_, _| st0(1.0));
            e.register(PROJECTILE_CASTER, |_, _| ret(0));
            settings(e, &[(COUNT_SETTING, 1.0)]);
            e.mem.set_f32(RUNNING_TOTAL, 3.0);
            let this = e.mem.alloc(0x600);
            e.mem.set_u32(this + 0xc0, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The save and load bodies ----

#[test]
fn save_size_counts_the_fields() {
    Diff::new(entry!(0x0081_1070, projectile::fn_00811070(Ptr, u32) -> u16))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Word])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(SAVE_LOAD_MANAGER, 0x5100);
            let this = e.mem.alloc(0x600);
            e.mem.set_u32(this + 0xac, case.word(0) % 3);
            let version = if case.word(0) >= 3 { 100 } else { 50 };
            e.register_double(SAVE_VERSION, move |_, _| ret(version));
            let size = if case.word(0) == 5 { 0xfff0 } else { 0x20 };
            e.register_double(MAGIC_PROJECTILE_SAVE_SIZE, move |_, _| ret(size));
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_writes_the_fields_in_order() {
    Diff::new(entry!(0x0081_1110, projectile::fn_00811110(Ptr, u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(SAVE_LOAD_MANAGER, 0x5100);
            for addr in [MAGIC_PROJECTILE_SAVE_GAME, SAVE_DATA, SAVE_WORD] {
                e.register(addr, ok);
            }
            e.register(MAGIC_LIGHT_GET_FLOAT, |_, _| st0(0.5));
            let word = case.word(0);
            let version = if word & 2 != 0 { 100 } else { 50 };
            e.register_double(SAVE_VERSION, move |_, _| ret(version));
            let this = e.mem.alloc(0x600);
            e.mem
                .set_u32(this + 0xac, if word & 1 != 0 { 2 } else { 1 });
            e.mem
                .set_u32(this + 0xc0, if word & 4 != 0 { 0x4400 } else { 0 });
            vec![this, 0x77]
        })
        .run()
        .assert_same();
}

#[test]
fn load_reads_the_fields_in_order() {
    Diff::new(entry!(0x0081_11e0, projectile::fn_008111e0(Ptr, u32, u32)))
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            e.map(0x011d_e000, 0x1000);
            e.mem.set_u32(SAVE_LOAD_MANAGER, 0x5100);
            e.register(MAGIC_PROJECTILE_LOAD_GAME, ok);
            e.register(LOAD_WORD, ok);
            e.register(LOAD_DATA, |e, a| {
                e.mem.set_f32(a[1], 6.5);
                Ret::default()
            });
            e.register(COPY_MEMORY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                Ret::default()
            });
            let word = case.word(0);
            let version = if word & 2 != 0 { 100 } else { 50 };
            e.register_double(SAVE_VERSION, move |_, _| ret(version));
            let this = object(e, &[(0x1c4, 0x0300_01c4)]);
            e.register(0x0300_01c4, ok);
            e.mem
                .set_u32(this + 0xac, if word & 1 != 0 { 2 } else { 1 });
            vec![this, 0x77, 3]
        })
        .run()
        .assert_same();
}

// ---- The 3D setup and the controller ----

#[test]
fn init_3d_places_the_node_and_starts_the_sequence() {
    Diff::new(entry!(
        0x0080_fcf0,
        projectile::magic_ball_projectile_init_3d(Ptr)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let word = case.word(0);
        let node = if word & 1 != 0 { e.mem.alloc(0x100) } else { 0 };
        let this = object(e, &[(0x1d0, 0x0300_01d0), (0x1f4, 0x0300_01f4)]);
        e.register_double(0x0300_01d0, move |_, _| ret(node));
        let position = e.mem.alloc(0x10);
        e.mem.set_f32(position, 1.5);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        e.mem.set_f32(this + 0xb0, 2.5);
        let angles = e.mem.alloc(0xc);
        e.mem.set_f32(angles, 0.1);
        e.mem.set_f32(angles + 4, 0.2);
        e.mem.set_f32(angles + 8, 0.3);
        e.register_double(ANGLES, move |_, _| ret(angles));
        for addr in [
            NODE_SET_SCALE,
            NODE_SET_TRANSLATE,
            MATRIX_FROM_ANGLES,
            NODE_SET_ROTATE,
            PROCESS_SELECTIVE_UPDATE,
            NODE_CONTROLLER_SOURCE,
            FIXED_STRING_DESTRUCT,
            DEACTIVATE_ALL,
            ACTIVATE_SEQUENCE,
            MANAGER_FLAG,
            SEQUENCE_SET_FLOAT,
            UPDATE_DATA_INIT,
            NODE_UPDATE,
        ] {
            e.register(addr, ok);
        }
        let manager = if word & 2 != 0 { 0x8800 } else { 0 };
        e.register_double(CONTROLLER_MANAGER_OF, move |_, _| ret(manager));
        e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
        let sequence = if word & 4 != 0 { 0x8900 } else { 0 };
        e.register_double(FIND_SEQUENCE, move |_, _| ret(sequence));
        e.mem.set_f32(FRAME_TIME, 0.6);
        vec![this]
    })
    .run()
    .assert_same();
}

/// The controller setup's world: the projectile, its node and position, a busy-test object
/// and the controller, with the cell and Havok world present or not.
fn controller_rig(e: &mut Engine, word: u32) -> u32 {
    let existing = word & 1 != 0;
    let has_world = word & 2 != 0;
    let moved = word & 4 != 0;
    let same_node = word & 8 != 0;
    let busy = word & 16 != 0;
    let this = object(e, &[(0x1d0, 0x0300_01d0), (0x1f4, 0x0300_01f4)]);
    let node = e.mem.alloc(0x100);
    e.register_double(0x0300_01d0, move |_, _| ret(node));
    let position = e.mem.alloc(0x10);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    e.register_double(0x0300_01f4, move |_, _| ret(position));
    let busy_object = object(e, &[]);
    e.mem.set_u32(this + 0x68, busy_object);
    e.mem.set_u32(busy_object + 0x28, u32::from(busy));
    let controller = e.mem.alloc(0x660);
    let made = e.mem.alloc(0x660);
    e.register_double(GET_CHAR_CONTROLLER, move |_, _| {
        ret(if existing { controller } else { 0 })
    });
    let cell = if has_world { 0x5400 } else { 0 };
    e.register_double(PARENT_CELL, move |_, _| ret(cell));
    let world = object(e, &[(0xd0, 0x0300_00d0)]);
    e.register_double(CELL_HAVOK_WORLD, move |_, _| ret(world));
    e.register(CELL_WATER_HEIGHT, |_, _| st0(-12.0));
    let old_world = if moved { 0x1111 } else { world };
    e.register_double(CONTROLLER_WORLD, move |_, _| ret(old_world));
    e.register(WORLD_FLAG, |_, _| ret(0));
    e.register(FILTER_LAYER, |_, _| ret(0x31));
    e.register(0x0300_00d0, ok);
    for addr in [
        CONTROLLER_SET_FLOAT,
        CONTROLLER_SET_WORLD,
        CONTROLLER_SET_NODE,
        WORLD_SET_MOTION,
        WORLD_REMOVE_OBJECTS,
        CONTROLLER_SET_POSITION,
    ] {
        e.register(addr, ok);
    }
    e.register(CONTROLLER_FILTER, |e, a| {
        e.mem.set_u32(a[1], 0x31);
        Ret::default()
    });
    // The slot at +0x594 answers the AV object: the node when `same_node`, else 0.
    let holder = if existing { controller } else { made };
    let slot = holder + 0x594;
    e.mem.set_u32(slot, if same_node { node } else { 0 });
    e.register(WORLD_OBJECT_GET_AV_OBJECT, |_, a| ret(a[0]));
    // The controller construction, when there is none yet.
    e.register(SAVE_LOAD_FLAG, |_, _| ret(1));
    e.register(CONTROLLER_INFO_CONSTRUCT, ok);
    e.register(CONTROLLER_INFO_DESTRUCT, ok);
    e.register(CONTROLLER_INFO_SET_NODE, ok);
    e.register(CONTROLLER_INFO_SET_WORLD, ok);
    e.register(CONTROLLER_INFO_SET_FLOAT, ok);
    e.register(VECTOR_SCALE_COPY, ok);
    e.register(INFO_FILTER_SET, ok);
    e.register(POINTER_ASSIGN, ok);
    e.register(FLAG_SET_OR_CLEAR, ok);
    e.register(CHARACTER_CONTROLLER_CALL, ok);
    e.register(ALLOCATE_OBJECT, |_, _| ret(0x0aa0));
    e.register(SPHERE_SHAPE_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register_double(ALLOCATE_CONTROLLER, move |_, _| ret(made));
    e.register(CHARACTER_CONTROLLER_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(CONTROLLER_FLAG_SOURCE, |_, _| ret(1));
    e.register(POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(0x0300_0290, ok);
    // The +0x68 object's slot +0x290.
    let vtable = e.mem.alloc(0x400);
    e.mem.set_u32(vtable + 0x290, 0x0300_0290);
    e.mem.set_u32(busy_object, vtable);
    this
}

#[test]
fn controller_setup_reuses_or_builds_one() {
    Diff::new(entry!(0x0080_feb0, projectile::fn_0080feb0(Ptr)))
        .family_with_doubles(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17,
        ])])
        .setup(|e, case| {
            world(e);
            let this = controller_rig(e, case.word(0));
            vec![this]
        })
        .run()
        .assert_same();
}

// ---- The update and the explosion ----

#[test]
fn update_flies_and_stops_beyond_the_distance() {
    Diff::new(entry!(0x0081_06d0, projectile::fn_008106d0(Ptr, f32)))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::F32])
        .setup(|e, case| {
            world(e);
            let word = case.word(0);
            let this = object(
                e,
                &[
                    (0x1d0, 0x0300_01d0),
                    (0x1f4, 0x0300_01f4),
                    (0x304, 0x0300_0304),
                    (0x250, 0x0300_0250),
                    (0x30c, 0x0300_030c),
                    (0xc4, 0x0300_00c4),
                ],
            );
            let node = e.mem.alloc(0x100);
            e.register_double(0x0300_01d0, move |_, _| ret(node));
            let position = e.mem.alloc(0x10);
            e.mem.set_f32(position, 1.0);
            e.mem.set_f32(position + 4, 2.0);
            e.mem.set_f32(position + 8, 3.0);
            e.register_double(0x0300_01f4, move |_, _| ret(position));
            for addr in [
                0x0300_0304,
                0x0300_0250,
                0x0300_00c4,
                NODE_SET_TRANSLATE,
                MAGIC_LIGHT_UPDATE,
                FIXED_STRING_DESTRUCT,
                DEACTIVATE_ALL,
                FORM_SET_DISABLED,
            ] {
                e.register(addr, ok);
            }
            e.register(0x0300_030c, |_, _| ret(1));
            let controller = e.mem.alloc(0x600);
            e.register_double(GET_CHAR_CONTROLLER, move |_, _| ret(controller));
            e.register(HEIGHT_OFFSET, |_, _| st0(5.0));
            e.register(POINT_DIFFERENCE, |_, a| ret(a[1]));
            e.register(POINT_LENGTH, |_, _| st0(30.0));
            settings(e, &[(DISTANCE_SETTING, 50.0)]);
            e.mem.set_u32(this + 0xac, word % 3);
            e.mem.set_f32(this + 0x88, 10.0);
            e.mem.set_f32(this + 0x8c, 25.0);
            e.mem.set_u32(this + 0xc0, 0x4400);
            // The exploding state's manager and sequence.
            e.register(NODE_CONTROLLER_SOURCE, |_, _| ret(0x8600));
            e.register(CONTROLLER_MANAGER_OF, |_, _| ret(0x8800));
            e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
            e.register(FIND_SEQUENCE, |_, _| ret(0x8900));
            e.register(SEQUENCE_FIRST_FLOAT, |_, _| st0(2.0));
            e.register(SEQUENCE_SECOND_FLOAT, |_, _| st0(3.0));
            let unfinished = word >= 3;
            e.register_double(SEQUENCE_WORD, move |_, _| ret(u32::from(unfinished)));
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn explode_scales_moves_and_finds_targets() {
    Diff::new(entry!(
        0x0081_0aa0,
        projectile::fn_00810aa0(Ptr, u32, u32, u32, u32, u32, u8)
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .goes_by_address(&[
        0x0081_0f90,
        0x0081_0ff0,
        0x0081_0fd0,
        0x0084_e3a0,
        0x0055_9450,
    ])
    .setup(|e, case| {
        world(e);
        let word = case.word(0);
        let flag = word & 1 != 0;
        let with_actor = word & 2 != 0;
        let stops = word & 4 != 0;
        let with_sound = word & 8 != 0;
        let this = object(
            e,
            &[
                (0x1d0, 0x0300_01d0),
                (0x1f4, 0x0300_01f4),
                (0x310, 0x0300_0310),
            ],
        );
        let node = object(e, &[(0x9c, 0x0300_009c)]);
        e.register_double(0x0300_01d0, move |_, _| ret(node));
        let position = e.mem.alloc(0x10);
        e.mem.set_f32(position, 1.0);
        e.mem.set_f32(position + 4, 2.0);
        e.mem.set_f32(position + 8, 3.0);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        e.register(0x0300_009c, |_, _| ret(0x9c00));
        e.register(0x0300_0310, ok);
        settings(
            e,
            &[
                (AREA_SCALE, 0.5),
                (AREA_SCALE_MAX, 4.0),
                (AREA_SCALE_MIN, 1.0),
            ],
        );
        e.register(PROJECTILE_EFFECT_ITEM, |_, _| ret(0x2200));
        let area = if word & 16 != 0 { 1 } else { 20 };
        e.register_double(EFFECT_ITEM_GET_AREA, move |_, _| ret(area));
        e.register(NODE_TRANSFORM, |_, a| ret(a[0] + 0x68));
        e.register(TRANSFORM_APPLY, |e, a| {
            e.mem.set_f32(a[1] + 8, 9.0);
            ret(a[1])
        });
        e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
        e.register(FIXED_STRING_DESTRUCT, ok);
        e.register(SET_LOCATION_ON_REFERENCE, ok);
        e.register(PROJECTILE_EXPLODE_AT, ok);
        e.register(NODE_SET_TRANSLATE, ok);
        e.register(NODE_SET_SCALE, ok);
        e.register(SOUND_HANDLE_IS_VALID, |_, _| ret(0));
        let controller = e.mem.alloc(0x660);
        e.register_double(GET_CHAR_CONTROLLER, move |_, _| ret(controller));
        e.register(CONTROLLER_HAS_FLAG, |_, _| ret(1));
        e.register(CONTROLLER_FILTER, |e, a| {
            e.mem.set_u32(a[1], 0x31);
            Ret::default()
        });
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(PROJECTILE_CASTER, |_, _| ret(0x3300));
        e.register(NODE_CONTROLLER_SOURCE, |_, _| ret(0x8600));
        let manager = if word & 32 != 0 { 0x8800 } else { 0 };
        e.register_double(CONTROLLER_MANAGER_OF, move |_, _| ret(manager));
        e.register(FIND_SEQUENCE, |_, _| ret(0x8900));
        e.register(SEQUENCE_SECOND_FLOAT, |_, _| st0(4.0));
        e.register(MAGIC_LIGHT_FADE, ok);
        e.register(FIND_TARGETS_OV2, ok);
        e.register(BASE_FORM, |_, _| ret(0x4100));
        let impact = if with_sound {
            let sound = e.mem.alloc(0x20);
            e.mem.set_u32(sound + 0xc, 0x1234);
            sound
        } else {
            0
        };
        e.register_double(PROJECTILE_IMPACT_SOUND, move |_, _| ret(impact));
        e.register(AUDIO_INSTANCE, |_, _| ret(0x4500));
        e.register(GET_SOUND_HANDLE_BY_ID, ok);
        e.register(SOUND_HANDLE_SET_POSITION, ok);
        e.register(SOUND_HANDLE_PLAY, ok);
        e.register(SOUND_HANDLE_DESTRUCT, ok);
        let reference = if with_actor {
            let actor = object(e, &[(0x100, 0x0300_0100)]);
            e.register(0x0300_0100, |_, _| ret(1));
            actor
        } else {
            0
        };
        e.register_double(ACTOR_STOPS_EXPLOSION, move |_, _| ret(u32::from(stops)));
        e.mem.set_u32(this + 0x98, 0x1d);
        e.mem
            .set_u32(this + 0xc0, if word & 64 != 0 { 0x4400 } else { 0 });
        vec![
            this,
            1.0f32.to_bits(),
            2.0f32.to_bits(),
            3.0f32.to_bits(),
            0x66,
            reference,
            u32::from(flag),
        ]
    })
    .run()
    .assert_same();
}

// ---- The load-game setup ----

#[test]
fn init_load_game_remakes_the_light() {
    Diff::new(entry!(
        0x0081_12c0,
        projectile::magic_ball_projectile_init_load_game(Ptr, u32, u32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        world(e);
        let word = case.word(0);
        let this = object(e, &[(0x1d0, 0x0300_01d0), (0x1f4, 0x0300_01f4)]);
        let node = if word & 8 != 0 { e.mem.alloc(0x100) } else { 0 };
        e.register_double(0x0300_01d0, move |_, _| ret(node));
        let position = e.mem.alloc(0x10);
        e.register_double(0x0300_01f4, move |_, _| ret(position));
        e.mem
            .set_u32(this + 0xac, if word & 1 != 0 { 2 } else { 1 });
        e.mem.set_f32(this + 0xc0, 0.25);
        e.mem.set_f32(this + 0xb0, 3.0);
        e.register(MAGIC_PROJECTILE_INIT_LOAD_GAME, ok);
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(CELL_ADD_REFERENCE, ok);
        let angles = e.mem.alloc(0xc);
        e.register_double(ANGLES, move |_, _| ret(angles));
        for addr in [
            NODE_SET_SCALE,
            NODE_SET_TRANSLATE,
            MATRIX_FROM_ANGLES,
            NODE_SET_ROTATE,
            PROCESS_SELECTIVE_UPDATE,
            NODE_CONTROLLER_SOURCE,
            FIXED_STRING_DESTRUCT,
            DEACTIVATE_ALL,
            ACTIVATE_SEQUENCE,
            MANAGER_FLAG,
            SEQUENCE_SET_FLOAT,
            UPDATE_DATA_INIT,
            NODE_UPDATE,
            MAGIC_LIGHT_FADE,
            MAGIC_LIGHT_SET_FLOAT,
        ] {
            e.register(addr, ok);
        }
        e.register(BASE_FORM, |_, _| ret(0x4100));
        let light_form = if word & 2 != 0 {
            let form = e.mem.alloc(0x20);
            e.mem.set_u32(form + 0xc, 0x1234);
            form
        } else {
            0
        };
        e.register_double(PROJECTILE_LIGHT, move |_, _| ret(light_form));
        e.register_double(PROJECTILE_FLIGHT_SOUND, |_, _| ret(0));
        e.register(COPY_MEMORY, |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        e.register(ALLOCATE, |_, _| ret(0x4400));
        e.register(MAGIC_LIGHT_CONSTRUCTOR, |_, a| ret(a[0]));
        e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
        e.register(FIND_SEQUENCE, |_, _| ret(0x8900));
        e.register(SEQUENCE_SECOND_FLOAT, |_, _| st0(4.0));
        // Init3D asks for the manager first; the light's fade asks again.
        let manager = if word & 4 != 0 { 0x8800 } else { 0 };
        let mut asked = 0u32;
        e.register_double(CONTROLLER_MANAGER_OF, move |_, _| {
            asked += 1;
            ret(if asked == 1 { 0 } else { manager })
        });
        vec![this, 0x77, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_sets_the_collision_filter() {
    Diff::new(entry!(
        0x0081_15c0,
        projectile::magic_ball_projectile_finish_init_load_game(Ptr, u32, u32)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        world(e);
        let word = case.word(0);
        let this = object(e, &[(0x1d0, 0x0300_01d0)]);
        let own_node = e.mem.alloc(0x100);
        e.register_double(0x0300_01d0, move |_, _| ret(own_node));
        e.register(MOBILE_OBJECT_FINISH_INIT_LOAD_GAME, ok);
        let controller = if word & 1 != 0 { e.mem.alloc(0x660) } else { 0 };
        e.register_double(GET_CHAR_CONTROLLER, move |_, _| ret(controller));
        let caster = if word & 2 != 0 {
            object(e, &[(0x2c, 0x0300_002c)])
        } else {
            0
        };
        e.register_double(PROJECTILE_CASTER, move |_, _| ret(caster));
        let reference = if caster != 0 {
            object(e, &[(0x100, 0x0300_0100), (0x1d0, 0x0300_11d0)])
        } else {
            0
        };
        e.register_double(0x0300_002c, move |_, _| ret(reference));
        let is_actor = word & 4 != 0;
        e.register_double(0x0300_0100, move |_, _| ret(u32::from(is_actor)));
        e.register(ACTOR_COLLISION_INFO, |_, a| ret(a[1]));
        e.register(FILTER_LAYER, |_, _| ret(0x2b));
        e.register(0x0300_11d0, ok);
        let collision = if word & 8 != 0 { 0x8100 } else { 0 };
        e.register_double(FIND_FIRST_COLLISION_OBJECT, move |_, _| ret(collision));
        e.register(COLLISION_OBJECT_WORLD_OBJECT, |_, _| ret(0x8200));
        e.register(WORLD_OBJECT_FILTER, |_, a| ret(a[1]));
        e.register(DEFAULT_LAYER, |_, _| ret(0x3c));
        e.register(CONTROLLER_FILTER, |e, a| {
            e.mem.set_u32(a[1], 0x1200);
            Ret::default()
        });
        e.register(FILTER_SET_LAYER, ok);
        e.register(FILTER_SET_GROUP, ok);
        e.register(OBJECT_SET_FILTER, ok);
        if controller != 0 {
            e.mem.set_u32(controller + 0x594, 0x9100);
        }
        settings(e, &[(COUNT_SETTING, 2.0)]);
        let player = if word & 16 != 0 {
            reference
        } else {
            0x0bad_0001
        };
        e.mem.set_u32(PLAYER, player);
        vec![this, 0x77, 3]
    })
    .run()
    .assert_same();
}

// ---- The constructor ----

#[test]
fn constructor_initialises_fields_and_counts_other_casters() {
    Diff::new(entry!(
        0x0080_f810,
        projectile::magic_ball_projectile_constructor(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 0x99]), Input::Of(&[0, 0x4400])])
    .goes_by_address(&[0x0080_fcf0, 0x0080_feb0, 0x0080_fb00, 0x0080_fae0])
    .setup(|e, case| {
        world(e);
        let this = object(e, &[]);
        // The constructor puts the game's vtable in place; patch its slots.
        e.mem
            .set_u32(MAGIC_BALL_PROJECTILE_VTABLE + 0x1d0, 0x0300_01d0);
        e.mem
            .set_u32(MAGIC_BALL_PROJECTILE_VTABLE + 0x1f4, 0x0300_01f4);
        e.register(0x0300_01d0, |_, _| ret(0));
        e.register(0x0300_01f4, |_, _| ret(0));
        e.register(MAGIC_PROJECTILE_CONSTRUCTOR, ok);
        e.register(SOUND_HANDLE_CONSTRUCT, ok);
        e.register(BASE_FORM, |_, _| ret(0x4100));
        e.register(PROJECTILE_SPEED, |_, _| st0(100.0));
        e.register(PROJECTILE_FLIGHT_SOUND, |_, _| ret(0));
        e.register(PROJECTILE_WITHOUT_LOCATION, ok);
        e.register(PROJECTILE_WITH_LOCATION, ok);
        e.register(VECTOR4_SET, ok);
        e.register(GET_CHAR_CONTROLLER, |_, _| ret(0));
        e.register(PARENT_CELL, |_, _| ret(0x7700));
        e.register(CELL_ADD_REFERENCE, ok);
        e.register(MAGIC_LIGHT_TRANSFER, ok);
        e.register(CHECK_SHOT_BEHIND_WALL, ok);
        e.register(PROJECTILE_CASTER, |_, _| ret(0));
        e.register(FORM_SET_FLAG, ok);
        settings(e, &[(SPEED_SETTING, 2.0), (COUNT_SETTING, 1.25)]);
        vec![
            this,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            10,
            case.word(0),
            case.word(1),
        ]
    })
    .run()
    .assert_same();
}
