//! The bolt projectiles (`magic::magic_bolt_projectile`) against their translations.
//!
//! What stands in: the projectile's vtable slots, the node, Havok, shader, audio and save-load
//! calls, the settings and the allocator. A function that reaches this family's own functions
//! names the magic family where they are meant to run natively, or doubles them and lists them
//! in `goes_by_address`; the leaf family's getters are named where they are reached.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_bolt_projectile as bolt};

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

// The exe's constants and globals (the addresses the translation reads).
const GET_POSITION_OV2: u32 = 0x00c6_e300;
const COPY_POINT: u32 = 0x0045_8620;
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
const MAGIC_PROJECTILE_DESTRUCTOR: u32 = 0x0081_de70;
const MAGIC_PROJECTILE_CLONE_3D: u32 = 0x0081_e440;
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
const MAGIC_PROJECTILE_SAVE_GAME: u32 = 0x0081_e8c0;
const MAGIC_PROJECTILE_LOAD_GAME: u32 = 0x0081_e980;
const MAGIC_PROJECTILE_SAVE_SIZE: u32 = 0x0081_e830;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_HANDLE_FOLLOW: u32 = 0x00ad_8f20;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_ID: u32 = 0x00ad_73b0;
const BASE_FORM: u32 = 0x004f_d400;
const PROJECTILE_FLIGHT_SOUND: u32 = 0x004f_d3c0;
const PROJECTILE_IMPACT_SOUND: u32 = 0x008c_e390;
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_INT_VALUE: u32 = 0x0043_d4d0;
const PLAYER: u32 = 0x011d_ea3c;
const PROJECTILE_CASTER: u32 = 0x0091_85e0;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const PARENT_CELL: u32 = 0x008d_6f30;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
const CELL_ROOT_NODE: u32 = 0x0054_97a0;
const SET_3D: u32 = 0x0057_0f70;
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const REFERENCE_POSITION: u32 = 0x0043_6aa0;
const PLAYER_NODE: u32 = 0x0095_0bb0;
const NODE_FLAG: u32 = 0x0045_6610;
const PLAYER_FLAG: u32 = 0x004e_af60;
const PROCESS_LIST: u32 = 0x0046_10f0;
const LIST_REMOVE: u32 = 0x0090_5330;
const SET_PROXY_VELOCITY: u32 = 0x0080_fb00;
const RUNNING_TOTAL_ADD: u32 = 0x0080_fae0;
const CONTROLLER_FLOAT: u32 = 0x0081_0a80;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const FILTER_LAYER: u32 = 0x004a_3a20;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const WORLD_FLAG: u32 = 0x004b_ae00;
const SET_WIREFRAME: u32 = 0x00b6_b910;
const WORLD_REMOVE_OBJECTS: u32 = 0x00c6_9ee0;
const WORLD_UPDATE_POSITION: u32 = 0x00c6_9f50;
const SPHERE_SHAPE_CONSTRUCTOR: u32 = 0x0056_e950;
const FILTER_FLAG: u32 = 0x0081_0f90;
const SET_COLLISION_FILTER: u32 = 0x0081_0ff0;
const PROJECTILE_KIND: u32 = 0x0081_0fd0;
const INFO_SET_FLOAT_8C: u32 = 0x0081_0550;
const INFO_SET_POSITION: u32 = 0x0081_0510;
const INFO_SET_SHAPE: u32 = 0x0081_05c0;
const INFO_SET_BYTE: u32 = 0x0081_0530;
const INFO_SET_FILTER: u32 = 0x0081_0590;
const INFO_SET_WORD: u32 = 0x0081_0570;
const CONTROLLER_SET_FLOAT_548: u32 = 0x0081_06b0;
const CONTROLLER_FLAG_80000: u32 = 0x0081_05e0;
const CONTROLLER_FLAG_100000: u32 = 0x0081_0610;
const CONTROLLER_SET_OWNER: u32 = 0x0081_0640;
const CONTROLLER_NODE: u32 = 0x0081_0660;
const CONTROLLER_INFO_CONSTRUCT: u32 = 0x00c6_da50;
const CONTROLLER_INFO_DESTRUCT: u32 = 0x00c6_de10;
const CONTROLLER_INFO_SET_NODE: u32 = 0x008a_c890;
const CONTROLLER_INFO_SET_WORLD: u32 = 0x0085_7230;
const CONTROLLER_INFO_SET_FLOAT: u32 = 0x0040_7860;
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
const SAVE_LOAD_FLAG: u32 = 0x0047_c850;
const ALLOCATE_CONTROLLER: u32 = 0x0055_3300;
const CHARACTER_CONTROLLER_CONSTRUCTOR: u32 = 0x0080_6eb0;
const CONTROLLER_FLAG_SOURCE: u32 = 0x0052_5420;
const CONTROLLER_SET_FLOAT: u32 = 0x0057_b1d0;
const CONTROLLER_WORLD: u32 = 0x0062_1ad0;
const CONTROLLER_SET_WORLD: u32 = 0x00c7_0c90;
const CONTROLLER_SET_NODE: u32 = 0x00c6_d7a0;
const WORLD_SET_MOTION: u32 = 0x00c6_a350;
const PARENT_NODE: u32 = 0x0096_11e0;
const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
const NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
const NODE_PLACE: u32 = 0x004f_00e0;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const NODE_WORLD_TRANSLATE: u32 = 0x0043_c490;
const NODE_POSITION: u32 = 0x0045_bb80;
const UPDATE_DATA_INIT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const EXTRA_DATA_KEY: u32 = 0x0044_8a80;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const ADD_EXTRA_DATA: u32 = 0x00a5_bc40;
const BSX_FLAGS_CONSTRUCTOR: u32 = 0x00c4_2f70;
const BSX_FLAGS_SET: u32 = 0x0051_9230;
const ANGLES: u32 = 0x0043_0830;
const MATRIX_FROM_ANGLES: u32 = 0x00a5_9660;
const MATRIX_FROM_EULER_ZYX: u32 = 0x00a5_9780;
const ATAN2: u32 = 0x004b_5550;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const COLOR_SET: u32 = 0x0041_4430;
const VECTOR4_SET: u32 = 0x0055_32a0;
const BOLT_SHADER_START: u32 = 0x00bc_18d0;
const BOLT_SHADER_STOP: u32 = 0x00bc_1470;
const SHADER_UPDATE_SEGMENT: u32 = 0x00bc_2740;
const SHADER_UPDATE: u32 = 0x00bc_28b0;
const SHADER_FLOAT: u32 = 0x0051_b860;
const FLOAT_A4: u32 = 0x0081_2870;
const FLOAT_90: u32 = 0x006c_a4e0;
const HEIGHT_OFFSET: u32 = 0x0045_87d0;
const ACTOR_STOPS_EXPLOSION: u32 = 0x008a_ce90;
const PROJECTILE_EFFECT_ITEM: u32 = 0x0058_6150;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const NODE_TRANSFORM: u32 = 0x0046_1130;
const TRANSFORM_APPLY: u32 = 0x004b_4500;
const NODE_TRANSFORM_34: u32 = 0x006a_9540;
const PROJECTILE_EXPLODE_AT: u32 = 0x0081_f000;
const FIND_TARGETS_OV2: u32 = 0x0081_7160;
const MAKE_TEMP_EFFECT: u32 = 0x0068_90b0;
const TEMP_EFFECT_SET_IDLE: u32 = 0x0068_9920;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const SAVE_DATA: u32 = 0x0048_4ce0;
const LOAD_DATA: u32 = 0x0048_4d00;
const SAVE_ID: u32 = 0x0048_4d20;
const LOAD_ID: u32 = 0x0048_4d40;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_WORD: u32 = 0x0085_79b0;
const LOAD_WORD: u32 = 0x0085_79e0;
const RESERVE_COUNT: u32 = 0x0082_5c00;
const NODE_ROTATION: u32 = 0x0056_d230;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const FLOAT_MAX: u32 = 0x0107_a8b0;
const HALF: u32 = 0x0101_1588;
const ZERO: u32 = 0x0101_2060;
const THREE: u32 = 0x0102_1928;
const EIGHT: u32 = 0x0102_40b0;
const HUNDREDTH: u32 = 0x0101_3ea4;
const FIVE: u32 = 0x0101_712c;
const LEGACY_ROTATION: u32 = 0x011a_9ea4;

/// An object whose vtable maps the given slots (byte offset, target's answer).
fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x600);
    for (offset, value) in slots {
        let value = *value;
        e.mem.set_u32(vtable + offset, vtable + offset);
        e.register_double(vtable + offset, move |_, _| ret(value));
    }
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    this
}

/// The engine's constants and pages, as the translation's tests set them.
fn engine(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_5000,
        0x0101_7000,
        0x0101_f000,
        0x0102_1000,
        0x0102_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0107_a000, 0x1000);
    e.map(0x011a_9000, 0x1000);
    e.map(0x011a_e000, 0x1000);
    e.map(0x011d_c000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.mem.set_f32(FLOAT_MAX, f32::MAX);
    e.mem.set_f64(HALF, 0.5);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(THREE, 3.0);
    e.mem.set_f64(EIGHT, 8.0);
    e.mem.set_f32(HUNDREDTH, 0.01);
    e.mem.set_f32(FIVE, 5.0);
    e.mem.set_u32(PLAYER, 0x0bad_0001);
}

/// Settings answer their own address's low byte as their value (`float` and integer).
fn settings(e: &mut Engine) {
    e.register(SETTING_VALUE, |e, a| {
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, (a[0] & 0xff) as f32);
        ret(p)
    });
    e.register(SETTING_INT_VALUE, |e, a| {
        let p = e.mem.alloc(4);
        e.mem.set_u32(p, a[0] & 0xff);
        ret(p)
    });
}

/// A bolt projectile whose node and position slots are doubled.
fn bolt_object(e: &mut Engine) -> u32 {
    let this = object(e, &[(0x1d0, 0x4100)]);
    let position = e.mem.alloc(0x10);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    let vtable = e.mem.u32(this);
    e.mem.set_u32(vtable + 0x1f4, vtable + 0x1f4);
    e.register_double(vtable + 0x1f4, move |_, _| ret(position));
    e.register(PROJECTILE_CASTER, |_, _| ret(0));
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    e.register(POINTER_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        Ret::default()
    });
    this
}

#[test]
fn position_is_copied_through_a_local() {
    Diff::new(entry!(
        0x0081_2b00,
        bolt::bhk_character_controller_get_position(Ptr, Ptr)
    ))
    .family(&leaf::LEAVES)
    .setup(|e, _| {
        e.register(GET_POSITION_OV2, |e, a| {
            for (i, v) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_f32(a[1] + 4 * i as u32, v);
            }
            Ret::default()
        });
        e.register(COPY_POINT, |e, a| {
            for i in 0..3 {
                let v = e.mem.u32(a[1] + 4 * i);
                e.mem.set_u32(a[0] + 4 * i, v);
            }
            Ret::default()
        });
        let controller = e.mem.alloc(0x10);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(out + 12, 0x1234);
        vec![controller, out]
    })
    .run()
    .assert_same();
}

#[test]
fn global_word_stores_the_value() {
    Diff::new(entry!(0x0081_1e00, bolt::fn_00811e00(u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| {
            engine(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// A bolt with a segment chain, for the destructor.
fn destructor_rig(e: &mut Engine, caster_is_player: bool, sound_valid: bool) {
    engine(e);
    settings(e);
    let this = bolt_object(e);
    let _ = this;
    e.register_double(PROJECTILE_CASTER, move |_, _| {
        ret(if caster_is_player {
            0x0bad_0001 + 0x88
        } else {
            0x3300
        })
    });
    e.register(PROCESS_LIST, |_, _| ret(0x7100));
    e.register(PARENT_NODE, |_, _| ret(0));
    e.register_double(SOUND_HANDLE_IS_VALID, move |_, _| {
        u8::from(sound_valid).into_ret()
    });
    e.mem.set_f32(0x011d_c778, 3.0);
    e.register(0x0040_4010, |_, _| st0(0.75));
    for addr in [
        LIST_REMOVE,
        BOLT_SHADER_STOP,
        SOUND_HANDLE_STOP,
        SOUND_HANDLE_RELEASE,
        SOUND_HANDLE_DESTRUCT,
        POINTER_DESTRUCT,
        MAGIC_PROJECTILE_DESTRUCTOR,
        DEALLOCATE,
    ] {
        e.register(addr, ok);
    }
}

#[test]
fn destructor_releases_everything() {
    Diff::new(entry!(
        0x0081_1e10,
        bolt::magic_bolt_projectile_destructor(Ptr)
    ))
    .family(&magic::MAGIC)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let caster_is_player = case.word(0) != 0;
        let sound_valid = case.word(1) != 0;
        destructor_rig(e, caster_is_player, sound_valid);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0xa8, 0xa800);
        e.mem.set_u32(this + 0xb4, 0xb400);
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x20);
        e.mem.set_u32(first, 0x1100);
        e.mem.set_u32(first + 4, 0x1104);
        e.mem.set_u32(first + 0x1c, second);
        e.mem.set_u32(this + 0xb0, first);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn segment_deleting_destructor_frees_when_asked() {
    Diff::new(entry!(0x0081_2170, bolt::fn_00812170(Ptr, u32) -> Ptr))
        .family(&magic::MAGIC)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.register(POINTER_DESTRUCT, ok);
            e.register(DEALLOCATE, ok);
            vec![e.mem.alloc(0x20), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn segment_destructor_destroys_its_pointers() {
    Diff::new(entry!(0x0081_21a0, bolt::fn_008121a0(Ptr)))
        .setup(|e, _| {
            e.register(POINTER_DESTRUCT, ok);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn constructor_builds_the_bolt() {
    Diff::new(entry!(0x0081_1980, bolt::magic_bolt_projectile_constructor(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let caster_is_player = case.word(0) != 0;
        let player_slot = case.word(1) != 0;
        engine(e);
        settings(e);
        e.map(0x0107_a000, 0x1000);
        let this = object(e, &[(0x1d0, 0x4100), (0x1f4, 0x4200)]);
        let caster = object(e, &[(0x2c, 0x4001)]);
        if caster_is_player {
            e.mem.set_u32(PLAYER, 0x4001);
        }
        e.register(PROJECTILE_SPEED, |_, _| st0(10.0));
        e.register(PROJECTILE_CASTER, |_, _| ret(0));
        e.register(POINTER_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(POINTER_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(BASE_FORM, |_, _| ret(0x4000));
        e.register(MAGIC_PROJECTILE_CLONE_3D, |_, _| ret(0x4100));
        e.register(GET_CHAR_CONTROLLER, |_, _| ret(0x6600));
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(PROJECTILE_FLIGHT_SOUND, |_, _| ret(0));
        e.register(ALLOCATE_OBJECT, |_, _| ret(0));
        e.register(ANGLES, |e, _| ret(e.mem.alloc(0xc)));
        e.register(EXTRA_DATA_KEY, |_, _| ret(0x99));
        e.register(GET_EXTRA_DATA, |_, _| ret(0x9900));
        e.register(BOLT_SHADER_START, |_, _| ret(0));
        e.register_double(PLAYER_NODE, move |_, _| {
            ret(if player_slot { 0x4300 } else { 0 })
        });
        e.register(NODE_FLAG, |_, _| ret(0));
        e.register(REFERENCE_POSITION, |e, _| ret(e.mem.alloc(0xc)));
        e.register(SET_LOCATION_ON_REFERENCE, ok);
        e.register(0x0081_1e00, ok);
        e.register(0x0081_33d0, ok);
        e.register(0x0081_2220, ok);
        e.register(0x0081_3f30, ok);
        for addr in [
            MAGIC_PROJECTILE_CONSTRUCTOR,
            SOUND_HANDLE_CONSTRUCT,
            NODE_PLACE,
            NODE_SET_TRANSLATE,
            BSX_FLAGS_SET,
            MATRIX_FROM_ANGLES,
            NODE_SET_ROTATE,
            SET_3D,
            VECTOR4_SET,
            SET_PROXY_VELOCITY,
            CELL_ADD_REFERENCE,
            CHECK_SHOT_BEHIND_WALL,
            POINTER_DESTRUCT,
            RUNNING_TOTAL_ADD,
        ] {
            e.register(addr, ok);
        }
        e.register_double(0x0055_9450, |e, a| ret(e.mem.u32(a[0])));
        vec![this, caster, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    })
    .goes_by_address(&[
        0x0081_1e00,
        0x0081_33d0,
        0x0081_2220,
        0x0081_3f30,
        0x0055_9450,
    ])
    .run()
    .assert_same();
}

/// Doubles for the shader configuration and node making.
fn shader_rig(e: &mut Engine) {
    settings(e);
    e.register(ALLOCATE_OBJECT, |e, a| ret(e.mem.alloc(a[0])));
    e.register(NODE_CONSTRUCTOR, |_, a| ret(a[0]));
    e.register(COLOR_SET, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret(a[0])
    });
    for addr in [
        0x0080_3a70,
        0x0082_1620,
        0x0050_7780,
        0x005f_9b10,
        0x0080_3a90,
        0x0080_3ab0,
        0x0080_3ae0,
        0x0080_3b30,
        0x0081_26e0,
        0x0050_77a0,
        0x0080_3b50,
        0x0080_3a50,
        0x00bc_2360,
    ] {
        e.register(addr, ok);
    }
}

#[test]
fn init_3d_makes_the_nodes_and_configures_the_shader() {
    Diff::new(entry!(
        0x0081_2220,
        bolt::magic_bolt_projectile_init_3d(Ptr)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let shader = case.word(0) != 0;
        engine(e);
        let this = bolt_object(e);
        shader_rig(e);
        e.register(EXTRA_DATA_KEY, |_, _| ret(0x99));
        e.register(GET_EXTRA_DATA, |_, _| ret(0));
        e.register(BSX_FLAGS_CONSTRUCTOR, |_, a| ret(a[0]));
        e.register(ANGLES, |e, _| ret(e.mem.alloc(0xc)));
        e.register_double(BOLT_SHADER_START, move |_, _| {
            ret(if shader { 0x5a00 } else { 0 })
        });
        for addr in [
            NODE_PLACE,
            NODE_SET_TRANSLATE,
            ADD_EXTRA_DATA,
            BSX_FLAGS_SET,
            MATRIX_FROM_ANGLES,
            NODE_SET_ROTATE,
        ] {
            e.register(addr, ok);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn segment_update_follows_its_nodes() {
    Diff::new(entry!(0x0081_2700, bolt::fn_00812700(Ptr, f32, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::F32, Input::Flag, Input::Flag])
        .max_cases(64)
        .setup(|e, case| {
            let time = case.f32(0);
            let has_source = case.word(1) != 0;
            let aged = case.word(2) != 0;
            engine(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_f32(this + 0x88, 7.0);
            e.mem.set_u32(this + 0xd4, 1.0f32.to_bits());
            let source = e.mem.alloc(0x10);
            e.mem.set_f32(source, 4.0);
            let target = e.mem.alloc(0x10);
            e.mem.set_f32(target, 10.0);
            e.register(NODE_POSITION, |_, a| ret(a[0]));
            e.register(POINT_DIFFERENCE, |e, a| {
                let value = e.mem.f32(a[0]) - e.mem.f32(a[2]);
                e.mem.set_f32(a[1], value);
                ret(a[1])
            });
            e.register_double(POINT_LENGTH, |_, _| st0(6.0));
            e.register_double(FLOAT_A4, move |_, _| st0(if aged { 30.0 } else { 4.0 }));
            settings(e);
            e.register_double(ATAN2, |_, _| st0(0.25));
            for addr in [
                NODE_SET_TRANSLATE,
                SHADER_UPDATE_SEGMENT,
                MATRIX_FROM_EULER_ZYX,
                NODE_SET_ROTATE,
            ] {
                e.register(addr, ok);
            }
            let segment = e.mem.alloc(0x20);
            e.mem.set_u32(segment, 0x5a00);
            e.mem.set_u32(segment + 4, 0x4400);
            e.mem
                .set_u32(segment + 0x14, if has_source { source } else { 0 });
            e.mem.set_u32(segment + 0x18, target);
            vec![this, time.to_bits(), segment]
        })
        .run()
        .assert_same();
}

#[test]
fn post_process_needs_magic_node_controller_and_node() {
    Diff::new(entry!(0x0081_2890, bolt::magic_bolt_projectile_post_process(Ptr) -> bool))
        .family(&magic::MAGIC)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1])])
        .max_cases(48)
        .setup(|e, case| {
            let has_magic_node = case.word(0) != 0;
            let has_controller = case.word(1) != 0;
            let low = case.word(2) != 0;
            let is_player = case.word(3) != 0;
            engine(e);
            let this = e.mem.alloc(0x100);
            let actor = object(e, &[(0x100, 1)]);
            let caster = object(e, &[(0x2c, actor)]);
            let magic_caster_vtable = e.mem.alloc(0x40);
            e.mem
                .set_u32(magic_caster_vtable + 0x30, magic_caster_vtable + 0x30);
            e.register_double(magic_caster_vtable + 0x30, move |_, _| {
                ret(if has_magic_node { 0x3030 } else { 0 })
            });
            e.mem.set_u32(actor + 0x88, magic_caster_vtable);
            e.mem
                .set_u32(PLAYER, if is_player { actor } else { 0x0bad_0001 });
            e.register_double(PROJECTILE_CASTER, move |_, _| ret(caster));
            e.register_double(GET_CHAR_CONTROLLER, move |_, _| {
                ret(if has_controller { 0x6600 } else { 0 })
            });
            e.register_double(FLOAT_90, move |_, _| st0(if low { 0.25 } else { 1.0 }));
            e.register(PLAYER_FLAG, |_, _| ret(0));
            e.register(NODE_POSITION, |e, _| ret(e.mem.alloc(0xc)));
            e.register_double(POINT_LENGTH, |_, _| st0(1.0));
            e.register_double(ATAN2, |_, _| st0(0.0));
            for addr in [
                GET_POSITION_OV2,
                COPY_POINT,
                POINT_DIFFERENCE,
                MATRIX_FROM_EULER_ZYX,
                NODE_SET_ROTATE,
                NODE_SET_TRANSLATE,
                UPDATE_DATA_INIT,
                NODE_UPDATE,
            ] {
                e.register(addr, ok);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn shader_done_test_reads_the_byte_and_the_words() {
    Diff::new(entry!(0x0081_3370, bolt::fn_00813370(Ptr) -> bool))
        .inputs(&[Input::Of(&[0, 1]), Input::Word, Input::Word])
        .max_cases(32)
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            e.mem.set_u8(this + 0x174, case.word(0) as u8);
            e.mem.set_u32(this + 0x78, case.word(1));
            e.mem.set_u32(this + 0x7c, case.word(2));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn float_getter_quietens_a_signalling_nan() {
    Diff::new(entry!(0x0081_33b0, bolt::fn_008133b0(Ptr) -> f64))
        .inputs(&[Input::F32])
        .setup(|e, case| {
            let this = e.mem.alloc(0x148);
            e.mem.set_u32(this + 0x144, case.f32(0).to_bits());
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn state_setter_stores_the_word() {
    Diff::new(entry!(0x0081_33d0, bolt::fn_008133d0(Ptr, u32)))
        .inputs(&[Input::Word])
        .setup(|e, case| vec![e.mem.alloc(0x100), case.word(0)])
        .run()
        .assert_same();
}

#[test]
fn update_flies_and_finishes() {
    Diff::new(entry!(0x0081_2b60, bolt::fn_00812b60(Ptr, f32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x0081_3370,
            0x0081_2700,
            0x0081_2170,
            0x0081_33d0,
            0x0081_33b0,
            0x0081_2b00,
        ])
        .inputs(&[
            Input::F32,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .max_cases(64)
        .setup(|e, case| {
            let time = case.f32(0);
            let has_shader = case.word(1) != 0;
            let state = case.word(2);
            let done = case.word(3) != 0;
            let low = case.word(4) != 0;
            engine(e);
            settings(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_f32(this + 0x88, 10.0);
            e.mem.set_f32(this + 0x8c, 0.0);
            let shader = e.mem.alloc(0x180);
            e.mem.set_u8(shader + 0x174, u8::from(!done));
            e.mem
                .set_u32(this + 0xa8, if has_shader { shader } else { 0 });
            e.mem.set_u32(this + 0xac, state);
            e.register(NODE_WORLD_TRANSLATE, |e, _| ret(e.mem.alloc(0xc)));
            e.register_double(GET_CHAR_CONTROLLER, |_, _| ret(0));
            e.register_double(CONTROLLER_FLOAT, |_, _| st0(0.0));
            e.register_double(HEIGHT_OFFSET, |_, _| st0(0.0));
            e.register(POINT_DIFFERENCE, |_, a| ret(a[1]));
            e.register_double(POINT_LENGTH, |_, _| st0(300.0));
            e.register_double(FLOAT_A4, |_, _| st0(0.0));
            e.register_double(0x0081_3370, move |_, _| u8::from(done).into_ret());
            e.register(0x0081_2700, ok);
            e.register(0x0081_2170, ok);
            e.register(0x0081_33d0, ok);
            e.register_double(0x0081_33b0, |_, _| st0(1.0));
            e.register(0x0081_2b00, ok);
            e.register(SOUND_HANDLE_IS_VALID, |_, _| ret(0));
            let vtable = e.mem.alloc(0x600);
            e.mem.set_u32(this, vtable);
            let position = e.mem.alloc(0xc);
            for (slot, value) in [
                (0x1d0, 0x4300),
                (0x1f4, position),
                (0x250, 0),
                (0x304, 0),
                (0x30c, u32::from(low)),
                (0xc4, 0),
            ] {
                e.mem.set_u32(vtable + slot, vtable + slot);
                e.register_double(vtable + slot, move |_, _| ret(value));
            }
            vec![this, time.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn hit_targets_and_makes_the_effect() {
    Diff::new(entry!(
        0x0081_33f0,
        bolt::fn_008133f0(Ptr, u32, u32, u32, u32, u32, u8)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0081_33d0])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        let is_actor = case.word(0) != 0;
        let stops = case.word(1) != 0;
        let flag = case.word(2) != 0;
        engine(e);
        settings(e);
        let position = e.mem.alloc(0xc);
        let this = object(e, &[(0x1d0, 0x4100), (0x1f4, position)]);
        let target_node = object(e, &[(0x9c, 0)]);
        let reference = object(e, &[(0x100, u32::from(is_actor)), (0x1d0, target_node)]);
        e.register_double(ACTOR_STOPS_EXPLOSION, move |_, _| {
            u8::from(stops).into_ret()
        });
        e.register_double(FLOAT_A4, |_, _| st0(12.5));
        e.register_double(GET_CHAR_CONTROLLER, |_, _| ret(0));
        e.register(NODE_TRANSFORM, |_, a| ret(a[0]));
        e.register(NODE_TRANSFORM_34, |_, a| ret(a[0]));
        e.register(TRANSFORM_APPLY, |_, a| ret(a[1]));
        e.register(NODE_WORLD_TRANSLATE, |e, _| ret(e.mem.alloc(0xc)));
        e.register(POINT_DIFFERENCE, |_, a| ret(a[1]));
        e.register_double(POINT_LENGTH, |_, _| st0(42.0));
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(PROJECTILE_KIND, |_, _| ret(0x1d));
        let form = e.mem.alloc(0x40);
        let model_vtable = e.mem.alloc(0x40);
        e.mem.set_u32(model_vtable + 0x14, model_vtable + 0x14);
        e.register_double(model_vtable + 0x14, |_, _| ret(0x7a00));
        e.mem.set_u32(form + 0x18, model_vtable);
        e.register_double(BASE_FORM, move |_, _| ret(form));
        e.register(PROJECTILE_EFFECT_ITEM, |_, _| ret(0));
        e.register(EFFECT_ITEM_GET_AREA, |_, _| 3u32.into_ret());
        e.register(MAKE_TEMP_EFFECT, |_, _| ret(0x7e00));
        e.register(PROJECTILE_IMPACT_SOUND, |_, _| ret(0));
        e.register(POINTER_ASSIGN, ok);
        e.register(CONTROLLER_FILTER, ok);
        e.register(FILTER_FLAG, ok);
        e.register(SET_COLLISION_FILTER, ok);
        e.register(0x0081_33d0, ok);
        for addr in [
            PROJECTILE_EXPLODE_AT,
            SHADER_UPDATE,
            FIND_TARGETS_OV2,
            TEMP_EFFECT_SET_IDLE,
            FIXED_STRING_CONSTRUCT,
            FIXED_STRING_DESTRUCT,
        ] {
            e.register(addr, ok);
        }
        let vtable = e.mem.u32(reference);
        e.mem.set_u32(vtable + 0x9c, vtable + 0x9c);
        e.register(vtable + 0x9c, |_, _| ret(0));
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

#[test]
fn chaining_makes_a_segment_in_front() {
    Diff::new(entry!(0x0081_39f0, bolt::fn_008139f0(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0081_2700, 0x0081_2b00, 0x0081_3ea0])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_item = case.word(0) != 0;
            let target_node_present = case.word(1) != 0;
            engine(e);
            settings(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 0xc4, 0);
            let target = object(e, &[(4, 0x5100)]);
            let target_node = object(e, &[(0x9c, 0)]);
            let reference = object(
                e,
                &[(0x1d0, if target_node_present { target_node } else { 0 })],
            );
            let item = e.mem.alloc(0x10);
            e.mem.set_u32(item + 0xc, 0x1d);
            e.register_double(0x0081_3ea0, |e, a| ret(a[0]));
            e.register(0x0081_2700, ok);
            e.register(0x0081_2b00, ok);
            e.register(PROJECTILE_EFFECT_ITEM, |_, _| ret(0x1d));
            let root = object(e, &[(0xdc, 0)]);
            e.register_double(CELL_ROOT_NODE, move |_, _| ret(root));
            e.register(PARENT_CELL, |_, _| ret(0x5400));
            let shader = e.mem.alloc(0x200);
            e.register_double(BOLT_SHADER_START, move |_, _| ret(shader));
            e.register(GET_CHAR_CONTROLLER, |_, _| ret(0x6600));
            e.register(GET_POSITION_OV2, ok);
            e.register(COPY_POINT, |e, a| {
                e.mem.set_f32(a[0], 9.0);
                Ret::default()
            });
            e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
            e.register(FIXED_STRING_DESTRUCT, ok);
            e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
            e.register(NODE_POSITION, |e, _| ret(e.mem.alloc(0xc)));
            e.register_double(POINT_LENGTH, |_, _| st0(1.0));
            e.register_double(FLOAT_A4, |_, _| st0(0.0));
            e.register_double(ATAN2, |_, _| st0(0.0));
            for addr in [
                0x00a5_ecb0,
                0x00aa_13e0,
                0x004f_00e0,
                0x0044_0460,
                0x0043_fa80,
                MATRIX_FROM_EULER_ZYX,
                NODE_SET_ROTATE,
                NODE_SET_TRANSLATE,
                POINT_DIFFERENCE,
                SHADER_UPDATE_SEGMENT,
                0x0080_3a70,
                0x0082_1620,
                0x0050_7780,
                0x005f_9b10,
                0x0080_3a90,
                0x0080_3ab0,
                0x0080_3ae0,
                0x0080_3b30,
                0x0081_26e0,
                0x0050_77a0,
                0x0080_3b50,
                0x0080_3a50,
                0x00bc_2360,
            ] {
                e.register(addr, ok);
            }
            e.register(COLOR_SET, |e, a| {
                for i in 0..4 {
                    e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
                }
                ret(a[0])
            });
            e.register(0x00fd_f1c0, |e, a| {
                // InterlockedIncrement
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                ret(value)
            });
            let target_vtable = e.mem.u32(target);
            e.mem.set_u32(target_vtable + 4, target_vtable + 4);
            e.register_double(target_vtable + 4, move |_, _| ret(reference));
            vec![this, target, if has_item { item } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn segment_constructor_makes_the_pointers() {
    Diff::new(entry!(0x0081_3ea0, bolt::fn_00813ea0(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            e.register(POINTER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
}

#[test]
fn controller_setup_runs_the_steps_in_the_bolt_order() {
    Diff::new(entry!(0x0081_3f30, bolt::fn_00813f30(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_world = case.word(0) != 0;
            let has_controller = case.word(1) != 0;
            let changed_node = case.word(2) != 0;
            engine(e);
            settings(e);
            let node = e.mem.alloc(0x100);
            let position = e.mem.alloc(0xc);
            let this = object(e, &[(0x1d0, node), (0x1f4, position)]);
            let process = object(e, &[(0x290, 0)]);
            e.mem.set_u32(this + 0x68, process);
            let controller = object(e, &[(0xd0, 0)]);
            e.register_double(GET_CHAR_CONTROLLER, move |_, _| {
                ret(if has_controller { controller } else { 0 })
            });
            e.register_double(PARENT_CELL, |_, _| ret(0x5400));
            let world = object(e, &[(0xd0, 0)]);
            e.register_double(CELL_HAVOK_WORLD, move |_, _| {
                ret(if has_world { world } else { 0 })
            });
            e.register(CELL_WATER_HEIGHT, |_, _| st0(2.0));
            e.register(SAVE_LOAD_FLAG, |_, _| ret(1));
            e.register_double(ALLOCATE_OBJECT, |_, _| ret(0));
            let made = object(e, &[(0xd0, 0)]);
            e.register_double(ALLOCATE_CONTROLLER, move |_, _| ret(made));
            e.register(CHARACTER_CONTROLLER_CONSTRUCTOR, |_, a| ret(a[0]));
            e.register(CONTROLLER_FLAG_SOURCE, |_, _| 1u8.into_ret());
            e.register_double(WORLD_FLAG, |_, _| 1u8.into_ret());
            e.register_double(CONTROLLER_NODE, move |_, _| {
                ret(if changed_node { 0x9999 } else { 0x4100 })
            });
            e.register_double(CONTROLLER_WORLD, |_, _| ret(0));
            for addr in [
                CONTROLLER_INFO_CONSTRUCT,
                INFO_SET_FLOAT_8C,
                CONTROLLER_INFO_SET_NODE,
                INFO_SET_POSITION,
                CONTROLLER_INFO_SET_WORLD,
                CONTROLLER_INFO_SET_FLOAT,
                INFO_SET_SHAPE,
                INFO_SET_BYTE,
                INFO_SET_FILTER,
                INFO_SET_WORD,
                CONTROLLER_SET_FLOAT_548,
                CONTROLLER_FLAG_80000,
                CONTROLLER_FLAG_100000,
                CONTROLLER_SET_OWNER,
                CONTROLLER_INFO_DESTRUCT,
                CONTROLLER_SET_FLOAT,
                CONTROLLER_SET_WORLD,
                CONTROLLER_SET_NODE,
                CONTROLLER_SET_POSITION,
                WORLD_SET_MOTION,
                WORLD_REMOVE_OBJECTS,
                WORLD_UPDATE_POSITION,
                SET_WIREFRAME,
                SPHERE_SHAPE_CONSTRUCTOR,
            ] {
                e.register(addr, ok);
            }
            e.register(CONTROLLER_FILTER, |e, a| {
                e.mem.set_u32(a[1], 0x31);
                Ret::default()
            });
            e.register(FILTER_LAYER, |_, _| ret(0x31));
            e.register(POINTER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn save_size_counts_segments() {
    Diff::new(entry!(0x0081_4590, bolt::fn_00814590(Ptr, u32) -> u16))
        .inputs(&[Input::Of(&[0x2f, 0x30, 0x71]), Input::Flag])
        .setup(|e, case| {
            let version = case.word(0) as u8;
            let has_segment = case.word(1) != 0;
            engine(e);
            e.register_double(SAVE_VERSION, move |_, _| version.into_ret());
            e.register_double(MAGIC_PROJECTILE_SAVE_SIZE, |_, _| 0x10u16.into_ret());
            let this = e.mem.alloc(0x100);
            if has_segment {
                let segment = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xb0, segment);
            }
            vec![this, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn save_writes_the_segment_ids() {
    Diff::new(entry!(0x0081_4670, bolt::fn_00814670(Ptr, u32)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0x2f, 0x30, 0x71]), Input::Flag])
        .setup(|e, case| {
            let version = case.word(0) as u8;
            let has_segment = case.word(1) != 0;
            engine(e);
            e.register_double(SAVE_VERSION, move |_, _| version.into_ret());
            e.register(NODE_WORLD_TRANSLATE, |e, _| ret(e.mem.alloc(0xc)));
            e.register_double(SHADER_FLOAT, |_, _| st0(0.5));
            e.register(FIND_REFERENCE_FOR_3D, |_, a| ret(a[0]));
            let slot_word = e.mem.alloc(4);
            e.register_double(RESERVE_COUNT, move |_, _| ret(slot_word));
            e.register(SAVE_ID, |e, a| ret(e.mem.u32(a[1])));
            for addr in [
                MAGIC_PROJECTILE_SAVE_GAME,
                SAVE_WORD,
                SAVE_DATA,
                NODE_ROTATION,
            ] {
                e.register(addr, ok);
            }
            let this = object(e, &[(0x1d0, 0x4100)]);
            e.mem.set_u32(this + 0xa8, 0x5a00);
            let target = e.mem.alloc(0x10);
            e.mem.set_u32(target + 0xc, 0x7001);
            e.mem.set_u32(this + 0xc4, target);
            if has_segment {
                let first = e.mem.alloc(0x20);
                let second = e.mem.alloc(0x20);
                let segment_node = e.mem.alloc(0x10);
                e.mem.set_u32(segment_node + 0xc, 0x8001);
                e.mem.set_u32(first + 0x18, segment_node);
                e.mem.set_u32(first + 0x1c, second);
                e.mem.set_u32(this + 0xb0, first);
            }
            vec![this, 0x77]
        })
        .run()
        .assert_same();
}

#[test]
fn load_reads_the_record_and_the_ids() {
    Diff::new(entry!(0x0081_4870, bolt::fn_00814870(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0081_4aa0])
        .inputs(&[Input::Of(&[0x2f, 0x30]), Input::Flag])
        .setup(|e, case| {
            let version = case.word(0) as u8;
            let has_segments = case.word(1) != 0;
            engine(e);
            e.register_double(SAVE_VERSION, move |_, _| version.into_ret());
            e.register_double(ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
            e.register(0x0081_4aa0, |_, a| ret(a[0]));
            e.register(LOAD_ID, |e, a| {
                if a[2] == 4 {
                    e.mem.set_u32(a[1], 0x7001);
                }
                Ret::default()
            });
            e.register_double(LOAD_DATA, move |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], if has_segments { 3 } else { 0 });
                }
                Ret::default()
            });
            let position = e.mem.alloc(0xc);
            e.mem.set_f32(position + 8, 6.0);
            let player = object(e, &[]);
            let player_vtable = e.mem.u32(player);
            e.mem.set_u32(player_vtable + 0x1f4, player_vtable + 0x1f4);
            e.register_double(player_vtable + 0x1f4, move |_, _| ret(position));
            e.mem.set_u32(PLAYER, player);
            e.mem.set_f32(LEGACY_ROTATION, 1.0);
            for addr in [MAGIC_PROJECTILE_LOAD_GAME, LOAD_WORD] {
                e.register(addr, ok);
            }
            let this = e.mem.alloc(0x100);
            let vtable = e.mem.alloc(0x200);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(vtable + 0x1c4, vtable + 0x1c4);
            e.register(vtable + 0x1c4, ok);
            vec![this, 0x77, 3]
        })
        .run()
        .assert_same();
}

#[test]
fn record_constructor_clears_the_array() {
    Diff::new(entry!(0x0081_4aa0, bolt::fn_00814aa0(Ptr) -> Ptr))
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            let record = e.mem.alloc(0x24);
            e.mem.set_u32(record + 0x20, 9);
            vec![record]
        })
        .run()
        .assert_same();
}

#[test]
fn init_load_game_finds_the_target_and_restarts_the_sound() {
    Diff::new(entry!(
        0x0081_4ad0,
        bolt::magic_bolt_projectile_init_load_game(Ptr, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0081_2220])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let has_id = case.word(0) != 0;
        let has_sound = case.word(1) != 0;
        engine(e);
        let this = object(e, &[(0x1d0, 0)]);
        if has_id {
            e.mem.set_u32(this + 0xc4, 0x1234);
        }
        let target_node = object(e, &[(0x9c, 0)]);
        let reference = object(e, &[(0x1d0, target_node)]);
        e.register(LOOKUP_FORM, |_, a| ret(a[0] + 1));
        e.register_double(RT_DYNAMIC_CAST, move |_, _| ret(reference));
        e.register(0x0081_ea40, ok);
        e.register(POINTER_ASSIGN, ok);
        e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
        e.register(FIXED_STRING_DESTRUCT, ok);
        e.register(0x0081_2220, ok);
        e.register(SET_3D, ok);
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(0x0054_8230, ok);
        e.register_double(BASE_FORM, |_, _| ret(0x4000));
        let sound = e.mem.alloc(0x10);
        e.mem.set_u32(sound + 0xc, 0x45);
        e.register_double(PROJECTILE_FLIGHT_SOUND, move |_, _| {
            ret(if has_sound { sound } else { 0 })
        });
        e.register(SOUND_HANDLE_IS_VALID, |_, _| ret(0));
        e.register(SOUND_HANDLE_RELEASE, ok);
        e.register(AUDIO_INSTANCE, |_, _| ret(0x2000));
        e.register(GET_SOUND_HANDLE_BY_ID, |_, a| ret(a[1]));
        for addr in [
            NODE_PLACE,
            NODE_SET_TRANSLATE,
            SOUND_HANDLE_ASSIGN,
            SOUND_HANDLE_DESTRUCT,
            SOUND_HANDLE_SET_POSITION,
            SOUND_HANDLE_FOLLOW,
            SOUND_HANDLE_PLAY,
        ] {
            e.register(addr, ok);
        }
        vec![this, 0x77, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn collide_finds_targets_with_the_remaining_strength() {
    Diff::new(entry!(
        0x0081_a760,
        bolt::magic_bolt_projectile_collide(Ptr, u32, u32, u32, u32, u32, u8)
    ))
    .inputs(&[Input::F32, Input::F32, Input::Flag])
    .max_cases(32)
    .setup(|e, case| {
        let total = case.f32(0);
        let left = case.f32(1);
        let flag = case.word(2) != 0;
        engine(e);
        let this = e.mem.alloc(0x100);
        let vtable = e.mem.alloc(0x600);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x1f4, vtable + 0x1f4);
        let position = e.mem.alloc(0xc);
        e.register_double(vtable + 0x1f4, move |_, _| ret(position));
        e.mem.set_f32(this + 0xac, total);
        e.mem.set_f32(this + 0xa8, left);
        e.register(GET_CHAR_CONTROLLER, |_, _| ret(0x6600));
        e.register(CONTROLLER_FILTER, ok);
        e.register(FILTER_FLAG, ok);
        e.register(SET_COLLISION_FILTER, ok);
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(PROJECTILE_KIND, |_, _| ret(0x1d));
        e.register(PROJECTILE_CASTER, |_, _| ret(0x3000));
        e.register(PROJECTILE_IMPACT_SOUND, |_, _| ret(0));
        e.register(BASE_FORM, |_, _| ret(0x4000));
        e.register(FIND_TARGETS_OV2, ok);
        e.register(AUDIO_INSTANCE, |_, _| ret(0));
        e.register(GET_SOUND_HANDLE_BY_ID, ok);
        e.register(SOUND_HANDLE_SET_POSITION, ok);
        e.register(SOUND_HANDLE_PLAY, ok);
        e.register(SOUND_HANDLE_DESTRUCT, ok);
        vec![this, 0, 0, 0, 0, 0x8800, u32::from(flag)]
    })
    .run()
    .assert_same();
}
