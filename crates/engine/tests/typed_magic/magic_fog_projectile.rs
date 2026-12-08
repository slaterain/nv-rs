//! The fog projectiles (`magic::magic_fog_projectile`) against their translations.
//!
//! What stands in: the projectile's vtable slots, the node, particle, Havok, light and
//! save-load calls, the settings and the allocator. A function that reaches this family's own
//! functions names the magic family where they run natively, or doubles them and lists them in
//! `goes_by_address`; the leaf family's getters are named where they are reached.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::magic::{self, magic_fog_projectile as fog};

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
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
const MAGIC_PROJECTILE_DESTRUCTOR: u32 = 0x0081_de70;
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
const MAGIC_PROJECTILE_SAVE_GAME: u32 = 0x0081_e8c0;
const MAGIC_PROJECTILE_LOAD_GAME: u32 = 0x0081_e980;
const MAGIC_PROJECTILE_INIT_LOAD_GAME: u32 = 0x0081_ea40;
const MOBILE_OBJECT_FINISH_INIT_LOAD_GAME: u32 = 0x0093_2520;
const PROJECTILE_WITHOUT_LOCATION: u32 = 0x0081_e570;
const PROJECTILE_WITH_LOCATION: u32 = 0x0057_0f70;
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const SOUND_HANDLE_DESTRUCT: u32 = 0x0048_3710;
const SOUND_HANDLE_SET_VOLUME: u32 = 0x00ad_89e0;
const MAKE_SOUND_HANDLE: u32 = 0x0093_3150;
const BASE_FORM: u32 = 0x004f_d400;
const PROJECTILE_FLIGHT_SOUND: u32 = 0x004f_d3c0;
const PROJECTILE_LIGHT: u32 = 0x004f_d380;
const PROJECTILE_SPEED: u32 = 0x009b_0bd0;
const PROJECTILE_EFFECT_ITEM: u32 = 0x0058_6150;
const EFFECT_ITEM_GET_DURATION: u32 = 0x0040_44d0;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
const SCALED_VALUE: u32 = 0x0040_4010;
const SETTING_VALUE: u32 = 0x0040_3e20;
const PLAYER: u32 = 0x011d_ea3c;
const PROJECTILE_CASTER: u32 = 0x0091_85e0;
const RUNNING_TOTAL_ADD: u32 = 0x0080_fae0;
const RUNNING_TOTAL_TAKE: u32 = 0x0080_fc90;
const SET_PROXY_VELOCITY: u32 = 0x0080_fb00;
const MAGIC_LIGHT_DELETE: u32 = 0x0080_fcc0;
const CONTROLLER_SET_FLOAT_548: u32 = 0x0081_06b0;
const PROJECTILE_KIND: u32 = 0x0081_0fd0;
const SET_COLLISION_FILTER: u32 = 0x0081_0ff0;
const INFO_SET_FLOAT_8C: u32 = 0x0081_0550;
const INFO_SET_POSITION: u32 = 0x0081_0510;
const INFO_SET_SHAPE: u32 = 0x0081_05c0;
const INFO_SET_BYTE: u32 = 0x0081_0530;
const INFO_SET_FILTER: u32 = 0x0081_0590;
const INFO_SET_WORD: u32 = 0x0081_0570;
const CONTROLLER_FLAG_100000: u32 = 0x0081_0610;
const CONTROLLER_FLAG_80000: u32 = 0x0081_05e0;
const CONTROLLER_SET_OWNER: u32 = 0x0081_0640;
const CONTROLLER_NODE: u32 = 0x0081_0660;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const PARENT_CELL: u32 = 0x008d_6f30;
const CELL_ADD_REFERENCE: u32 = 0x0054_8230;
const CELL_HAVOK_WORLD: u32 = 0x0045_43c0;
const CELL_WATER_HEIGHT: u32 = 0x0054_71e0;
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
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const CONTROLLER_SET_FLOAT: u32 = 0x0057_b1d0;
const CONTROLLER_WORLD: u32 = 0x0062_1ad0;
const CONTROLLER_SET_WORLD: u32 = 0x00c7_0c90;
const CONTROLLER_SET_NODE: u32 = 0x00c6_d7a0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const CONTROLLER_FLOAT: u32 = 0x0081_0a80;
const FIND_FIRST_COLLISION_OBJECT: u32 = 0x004b_5260;
const DEFAULT_LAYER: u32 = 0x005d_be10;
const SET_WIREFRAME: u32 = 0x00b6_b910;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const WORLD_FLAG: u32 = 0x004b_ae00;
const WORLD_SET_MOTION: u32 = 0x00c6_a350;
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x0045_7990;
const HEIGHT_OFFSET: u32 = 0x0045_87d0;
const FILTER_LAYER: u32 = 0x004a_3a20;
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
const FILTER_SET_GROUP: u32 = 0x0059_ce80;
const ACTOR_COLLISION_INFO: u32 = 0x0093_1ed0;
const NODE_SET_SCALE: u32 = 0x0044_0490;
const NODE_SET_TRANSLATE: u32 = 0x0044_0460;
const NODE_SET_ROTATE: u32 = 0x0043_fa80;
const ANGLES: u32 = 0x0043_0830;
const MATRIX_FROM_ANGLES: u32 = 0x00a5_9660;
const PROCESS_SELECTIVE_UPDATE: u32 = 0x00c4_b500;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const UPDATE_DATA_INIT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const IS_KIND_OF: u32 = 0x0043_b300;
const CONTROLLER_COUNT: u32 = 0x004d_7d50;
const CONTROLLER_AT: u32 = 0x004d_7d70;
const CONTROLLER_OF_KIND: u32 = 0x0065_3270;
const EMITTER_KIND: u32 = 0x0120_2550;
const EMITTER_RATE: u32 = 0x0075_9450;
const SPAWNER_RATE: u32 = 0x0063_9aa0;
const SPAWNER_SIZE: u32 = 0x004a_7bd0;
const SPAWNER_SPREAD: u32 = 0x0079_2760;
const SPAWNER_SET_RATE: u32 = 0x0098_adb0;
const SPAWNER_SET_SPREAD: u32 = 0x0044_4020;
const CHILD_COUNT: u32 = 0x0043_b480;
const CHILD_AT: u32 = 0x0043_b4a0;
const VECTOR4_SET: u32 = 0x0055_32a0;
const MAGIC_LIGHT_CONSTRUCTOR: u32 = 0x0081_bf80;
const MAGIC_LIGHT_FADE: u32 = 0x0081_c470;
const MAGIC_LIGHT_TRANSFER: u32 = 0x0081_c4a0;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
const MAGIC_LIGHT_SET_FLOAT: u32 = 0x0062_1b20;
const ALLOCATE: u32 = 0x0040_1000;
const DEALLOCATE: u32 = 0x0040_1030;
const COPY_MEMORY: u32 = 0x0040_1460;
const SAVE_DATA: u32 = 0x0048_4ce0;
const LOAD_DATA: u32 = 0x0048_4d00;
const SAVE_ID: u32 = 0x0048_4d20;
const LOAD_ID: u32 = 0x0048_4d40;
const SAVE_VERSION: u32 = 0x008d_f040;
const SAVE_WORD: u32 = 0x0085_79b0;
const LOAD_WORD: u32 = 0x0085_79e0;
const RESERVE_COUNT: u32 = 0x0082_5c00;
const EFFECT_ITEM_INDEX: u32 = 0x0040_6e70;
const EFFECT_ITEM_AT: u32 = 0x0040_6ee0;
const TARGET_RECORD_CONSTRUCT: u32 = 0x0081_aa80;
const LOOKUP_FORM: u32 = 0x0048_39c0;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const ROUND_DOWN: u32 = 0x0040_6cc0;
const FTOL: u32 = 0x00ec_62c0;
const FIND_TARGETS_OV2: u32 = 0x0081_7160;
const FLOAT_MAX: u32 = 0x0107_ad40;
const FRAME_TIME: u32 = 0x011c_3c08;
const TENTH: u32 = 0x0101_ffa0;
const SIXTY: u32 = 0x0101_2638;
const ZERO: u32 = 0x0101_2060;
const FIVE: u32 = 0x0102_0998;
const TWO: u32 = 0x0101_1590;
const NODE_CONTROLLER_SOURCE: u32 = 0x0043_b230;
const CONTROLLER_MANAGER_OF: u32 = 0x0065_3270;
const FIND_SEQUENCE: u32 = 0x0047_a520;
const DEACTIVATE_ALL: u32 = 0x0048_fef0;
const ACTIVATE_SEQUENCE: u32 = 0x0047_aab0;
const MANAGER_FLAG: u32 = 0x0047_aa40;
const SEQUENCE_SET_FLOAT: u32 = 0x0098_adb0;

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
        0x0101_5000,
        0x0101_f000,
        0x0102_0000,
        0x0102_4000,
        0x0107_a000,
        0x011c_3000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(FLOAT_MAX, f32::MAX);
    e.mem.set_f64(SIXTY, 60.0);
    e.mem.set_f64(ZERO, 0.0);
    e.mem.set_f64(FIVE, 5.0);
    e.mem.set_f64(TWO, 2.0);
    e.mem.set_f64(TENTH, 0.1);
    e.mem.set_u32(PLAYER, 0x0bad_0001);
    e.register_double(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
}

/// Settings answer the low byte of their address as their value.
fn settings(e: &mut Engine) {
    e.register_double(SETTING_VALUE, |e, a| {
        let p = e.mem.alloc(4);
        e.mem.set_f32(p, (a[0] & 0xff) as f32);
        ret(p)
    });
}

/// A fog projectile with a node and a position (1, 2, 3).
fn fog_object(e: &mut Engine) -> (u32, u32) {
    let this = object(e, &[(0x1d0, 0x4100), (0x1f4, 0x4200)]);
    let node = object(e, &[(0x9c, 0)]);
    let position = e.mem.alloc(0xc);
    e.mem.set_f32(position, 1.0);
    e.mem.set_f32(position + 4, 2.0);
    e.mem.set_f32(position + 8, 3.0);
    let vtable = e.mem.u32(this);
    e.mem.set_u32(vtable + 0x1d0, vtable + 0x1d0);
    e.mem.set_u32(vtable + 0x1f4, vtable + 0x1f4);
    e.register_double(vtable + 0x1d0, {
        let node = node;
        move |_, _| ret(node)
    });
    e.register_double(vtable + 0x1f4, move |_, _| ret(position));
    e.register(PROJECTILE_CASTER, |_, _| ret(0));
    (this, node)
}

#[test]
fn float_setter_stores_at_0x18_quieting_nans() {
    Diff::new(entry!(0x0081_9a50, fog::fn_00819a50(Ptr, f32)))
        .inputs(&[Input::F32])
        .setup(|e, case| vec![e.mem.alloc(0x20), case.f32(0).to_bits()])
        .run()
        .assert_same();
}

#[test]
fn constructor_initialises_the_fog() {
    Diff::new(entry!(0x0081_9360, fog::magic_fog_projectile_constructor(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0081_9a90, 0x0081_9ca0])
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let with_location = case.word(0) != 0;
        let with_light = case.word(1) != 0;
        let with_sound = case.word(2) != 0;
        engine(e);
        settings(e);
        let (this, _) = fog_object(e);
        e.register(PROJECTILE_CASTER, |_, _| ret(0));
        e.register(PROJECTILE_EFFECT_ITEM, |_, _| ret(0x2200));
        e.register(EFFECT_ITEM_GET_DURATION, |_, _| 5u32.into_ret());
        e.register(EFFECT_ITEM_GET_AREA, |_, _| 7u32.into_ret());
        e.register(0x0081_9a90, ok);
        e.register(0x0081_9ca0, ok);
        e.register_double(SCALED_VALUE, |_, a| {
            st0(f64::from(f32::from_bits(a[0])) * f64::from(f32::from_bits(a[1])))
        });
        e.register_double(PROJECTILE_SPEED, |_, _| st0(10.0));
        e.register_double(GET_CHAR_CONTROLLER, |_, _| ret(0x6600));
        e.register_double(PARENT_CELL, |_, _| ret(0x5400));
        e.register_double(BASE_FORM, |_, _| ret(0x4000));
        let sound = e.mem.alloc(0x10);
        e.mem.set_u32(sound + 0xc, 0x45);
        e.register_double(PROJECTILE_FLIGHT_SOUND, move |_, _| {
            ret(if with_sound { sound } else { 0 })
        });
        e.register(SOUND_HANDLE_IS_VALID, |_, _| ret(0));
        e.register(SOUND_HANDLE_RELEASE, ok);
        e.register(MAKE_SOUND_HANDLE, |_, a| ret(a[1]));
        e.register(SOUND_HANDLE_ASSIGN, ok);
        e.register(SOUND_HANDLE_DESTRUCT, ok);
        e.register(SOUND_HANDLE_SET_VOLUME, ok);
        for addr in [
            MAGIC_PROJECTILE_CONSTRUCTOR,
            SOUND_HANDLE_CONSTRUCT,
            PROJECTILE_WITHOUT_LOCATION,
            PROJECTILE_WITH_LOCATION,
            VECTOR4_SET,
            SET_PROXY_VELOCITY,
            CELL_ADD_REFERENCE,
            MAGIC_LIGHT_TRANSFER,
            MAGIC_LIGHT_FADE,
            CHECK_SHOT_BEHIND_WALL,
            RUNNING_TOTAL_ADD,
        ] {
            e.register(addr, ok);
        }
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
            if with_location { 0x4500 } else { 0 },
            if with_light { 0x4400 } else { 0 },
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_everything() {
    Diff::new(entry!(0x0081_96e0, fog::fn_008196e0(Ptr)))
        .goes_by_address(&[0x0081_9830])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let sound_valid = case.word(0) != 0;
            let light_present = case.word(1) != 0;
            engine(e);
            settings(e);
            let (this, _) = fog_object(e);
            e.mem
                .set_u32(this + 0xcc, if light_present { 0x4400 } else { 0 });
            e.register_double(SOUND_HANDLE_IS_VALID, move |_, _| {
                u8::from(sound_valid).into_ret()
            });
            e.register(0x0081_9830, ok);
            for addr in [
                RUNNING_TOTAL_TAKE,
                DEALLOCATE,
                SOUND_HANDLE_STOP,
                SOUND_HANDLE_RELEASE,
                MAGIC_LIGHT_DELETE,
                SOUND_HANDLE_DESTRUCT,
                MAGIC_PROJECTILE_DESTRUCTOR,
            ] {
                e.register(addr, ok);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn list_free_releases_each_record() {
    Diff::new(entry!(0x0081_9830, fog::fn_00819830(Ptr)))
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let records = case.word(0);
            let this = e.mem.alloc(0x100);
            let mut next = 0;
            for _ in 0..records {
                let record = e.mem.alloc(0xc);
                e.mem.set_u32(record + 8, next);
                next = record;
            }
            e.mem.set_u32(this + 0xc8, next);
            e.register(DEALLOCATE, ok);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn particles_are_scaled_through_the_tree() {
    Diff::new(entry!(0x0081_9890, fog::fn_00819890(Ptr, u32)))
        .family(&magic::MAGIC)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let is_system = case.word(0) != 0;
            let has_children = case.word(1) != 0;
            engine(e);
            settings(e);
            let this = e.mem.alloc(0x100);
            e.mem.set_f32(this + 0xac, 2.0);
            e.mem.set_f32(this + 0xb0, 3.0);
            let node = object(e, &[(0xc, 0x4300)]);
            let child = object(e, &[(0xc, 0)]);
            e.register_double(IS_KIND_OF, move |_, a| {
                (a[1] == node && is_system).into_ret()
            });
            e.register_double(CONTROLLER_COUNT, |_, _| 1u32.into_ret());
            e.register_double(CONTROLLER_AT, |_, _| ret(0x4400));
            let emitter = e.mem.alloc(0x40);
            let spawner = e.mem.alloc(0x40);
            e.register_double(CONTROLLER_OF_KIND, move |_, a| {
                ret(if a[0] == EMITTER_KIND {
                    emitter
                } else {
                    spawner
                })
            });
            e.register_double(EMITTER_RATE, |_, _| st0(1.0));
            e.register_double(SPAWNER_RATE, |_, _| st0(1.0));
            e.register_double(SPAWNER_SIZE, |_, _| st0(1.0));
            e.register_double(SPAWNER_SPREAD, |_, _| st0(1.0));
            e.register(SPAWNER_SET_RATE, ok);
            e.register(SPAWNER_SET_SPREAD, ok);
            e.register_double(CHILD_COUNT, move |_, _| u32::from(has_children).into_ret());
            e.register_double(CHILD_AT, move |_, _| ret(child));
            vec![this, node]
        })
        .run()
        .assert_same();
}

#[test]
fn float_setter_at_0x2c_quietens_nans() {
    Diff::new(entry!(0x0081_9a70, fog::fn_00819a70(Ptr, f32)))
        .inputs(&[Input::F32])
        .setup(|e, case| vec![e.mem.alloc(0x40), case.f32(0).to_bits()])
        .run()
        .assert_same();
}

#[test]
fn init_3d_scales_the_area_effect_and_starts_the_idle() {
    Diff::new(entry!(0x0081_9a90, fog::magic_fog_projectile_init_3d(Ptr)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0081_9890])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_node = case.word(0) != 0;
            let has_manager = case.word(1) != 0;
            engine(e);
            let (this, node) = fog_object(e);
            if !has_node {
                let vtable = e.mem.u32(this);
                e.register_double(vtable + 0x1d0, |_, _| ret(0));
            }
            e.mem.set_f32(this + 0xb8, 4.0);
            e.register(ANGLES, |e, _| ret(e.mem.alloc(0xc)));
            e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
            e.register(0x0081_9890, ok);
            let vtable = e.mem.u32(this);
            e.mem.set_u32(vtable + 0x9c, vtable + 0x9c);
            e.register_double(vtable + 0x9c, |_, _| ret(0));
            e.register_double(NODE_CONTROLLER_SOURCE, |_, _| ret(0x7700));
            e.register_double(CONTROLLER_MANAGER_OF, move |_, _| {
                ret(if has_manager { 0x8800 } else { 0 })
            });
            e.register_double(FIND_SEQUENCE, |_, _| ret(0x8900));
            e.mem.set_f32(FRAME_TIME, 0.6);
            for addr in [
                NODE_SET_SCALE,
                NODE_SET_TRANSLATE,
                MATRIX_FROM_ANGLES,
                NODE_SET_ROTATE,
                PROCESS_SELECTIVE_UPDATE,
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
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn controller_setup_asks_the_reference_first() {
    Diff::new(entry!(0x0081_9ca0, fog::fn_00819ca0(Ptr)))
        .family(&leaf::LEAVES)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            let has_world = case.word(0) != 0;
            let save_flag = case.word(1) != 0;
            engine(e);
            settings(e);
            let (this, _) = fog_object(e);
            let process = object(e, &[(0x290, 0)]);
            e.mem.set_u32(this + 0x68, process);
            e.register_double(GET_CHAR_CONTROLLER, |_, _| ret(0));
            e.register_double(PARENT_CELL, |_, _| ret(0x5400));
            let world = object(e, &[(0xd0, 0)]);
            e.register_double(CELL_HAVOK_WORLD, move |_, _| {
                ret(if has_world { world } else { 0 })
            });
            e.register(CELL_WATER_HEIGHT, |_, _| st0(2.0));
            e.register_double(SAVE_LOAD_FLAG, move |_, _| u8::from(save_flag).into_ret());
            e.register_double(ALLOCATE_OBJECT, |_, _| ret(0));
            let controller = object(e, &[(0xd0, 0)]);
            e.register_double(ALLOCATE_CONTROLLER, move |_, _| ret(controller));
            e.register(CHARACTER_CONTROLLER_CONSTRUCTOR, |_, a| ret(a[0]));
            e.register_double(CONTROLLER_FLAG_SOURCE, |_, _| 0u8.into_ret());
            e.register_double(FIND_FIRST_COLLISION_OBJECT, |_, _| ret(0));
            e.register(DEFAULT_LAYER, |_, _| ret(0x3c));
            e.register(POINTER_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            e.register_double(CONTROLLER_NODE, |_, _| ret(0));
            e.register_double(CONTROLLER_WORLD, |_, _| ret(0));
            let vtable = e.mem.u32(this);
            e.mem.set_u32(vtable + 0x2e4, vtable + 0x2e4);
            e.register_double(vtable + 0x2e4, |_, _| st0(0.5));
            e.mem.set_u32(vtable + 0x310, vtable + 0x310);
            e.register(vtable + 0x310, ok);
            e.register_double(WORLD_FLAG, |_, _| 1u8.into_ret());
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
                CONTROLLER_FLAG_100000,
                CONTROLLER_FLAG_80000,
                CONTROLLER_SET_OWNER,
                CONTROLLER_INFO_DESTRUCT,
                CONTROLLER_SET_FLOAT,
                CONTROLLER_SET_WORLD,
                CONTROLLER_SET_NODE,
                CONTROLLER_SET_POSITION,
                WORLD_SET_MOTION,
                SET_WIREFRAME,
            ] {
                e.register(addr, ok);
            }
            e.register(CONTROLLER_FILTER, |e, a| {
                e.mem.set_u32(a[1], 0x1200);
                Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn update_ages_and_pulses() {
    Diff::new(entry!(
        0x0081_a320,
        fog::magic_fog_projectile_update(Ptr, f32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::F32, Input::Flag, Input::Flag, Input::Flag])
    .max_cases(64)
    .setup(|e, case| {
        let time = case.f32(0);
        let moving = case.word(1) != 0;
        let light = case.word(2) != 0;
        let sound = case.word(3) != 0;
        engine(e);
        settings(e);
        let (this, _) = fog_object(e);
        e.mem.set_u32(this + 0xb4, if moving { 0 } else { 1 });
        e.mem.set_f32(this + 0xac, 100.0);
        e.mem.set_f32(this + 0xa8, 60.0);
        e.mem.set_u32(this + 0xcc, if light { 0x4400 } else { 0 });
        e.register_double(SOUND_HANDLE_IS_VALID, move |_, _| {
            u8::from(sound).into_ret()
        });
        e.register_double(ROUND_DOWN, |_, a| {
            st0(f64::from(f32::from_bits(a[0])).floor())
        });
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(PROJECTILE_KIND, |_, _| ret(0x1d));
        e.register_double(GET_CHAR_CONTROLLER, |_, _| ret(0));
        e.register_double(CONTROLLER_FLOAT, |_, _| st0(0.0));
        e.register_double(HEIGHT_OFFSET, |_, _| st0(0.0));
        e.register(POINT_DIFFERENCE, |_, a| ret(a[1]));
        e.register_double(POINT_LENGTH, |_, _| st0(2.0));
        for addr in [
            SOUND_HANDLE_SET_VOLUME,
            FIND_TARGETS_OV2,
            MAGIC_LIGHT_UPDATE,
            CONTROLLER_SET_FLOAT_548,
            NODE_SET_TRANSLATE,
        ] {
            e.register(addr, ok);
        }
        let vtable = e.mem.u32(this);
        for (slot, value) in [
            (0xc4, 0),
            (0x250, 0),
            (0x304, 0),
            (0x30c, u32::from(moving)),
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
fn save_and_load_the_records() {
    Diff::new(entry!(
        0x0081_ade0,
        fog::magic_fog_projectile_save_game(Ptr, u32)
    ))
    .family(&leaf::LEAVES)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let version_old = case.word(0) != 0;
        let has_record = case.word(1) != 0;
        engine(e);
        settings(e);
        let (this, _) = fog_object(e);
        e.register_double(SAVE_VERSION, move |_, _| {
            (if version_old { 0x2fu32 } else { 0x71u32 }).into_ret()
        });
        e.register_double(PROJECTILE_KIND, |_, _| ret(0x5500));
        e.register(EFFECT_ITEM_INDEX, |_, _| 3u32.into_ret());
        let slot_word = e.mem.alloc(4);
        e.register_double(RESERVE_COUNT, move |_, _| ret(slot_word));
        for addr in [MAGIC_PROJECTILE_SAVE_GAME, SAVE_DATA, SAVE_WORD, SAVE_ID] {
            e.register(addr, ok);
        }
        if has_record {
            let record = e.mem.alloc(0xc);
            let target = e.mem.alloc(0x10);
            e.mem.set_u32(target + 0xc, 0x7001);
            e.mem.set_u32(record, target);
            e.mem.set_u32(record + 4, 0x2200);
            e.mem.set_u32(this + 0xc8, record);
        }
        e.mem.set_u32(this + 0xb4, 1);
        e.mem.set_u32(this + 0xcc, 0x4400);
        e.register(0x0062_1b00, |_, _| st0(0.5));
        vec![this, 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn load_reads_the_records() {
    Diff::new(entry!(0x0081_afa0, fog::fn_0081afa0(Ptr, u32, u32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0081_9830])
        .inputs(&[Input::Of(&[0x2f, 0x71]), Input::Flag])
        .setup(|e, case| {
            let version = case.word(0) as u8;
            let state = case.word(1) != 0;
            engine(e);
            settings(e);
            let position = e.mem.alloc(0xc);
            let player = object(e, &[]);
            let player_vtable = e.mem.u32(player);
            e.mem.set_u32(player_vtable + 0x1f4, player_vtable + 0x1f4);
            e.register_double(player_vtable + 0x1f4, move |_, _| ret(position));
            e.mem.set_u32(PLAYER, player);
            let (this, _) = fog_object(e);
            e.mem.set_u32(this + 0xb4, u32::from(state));
            let record = e.mem.alloc(0xc);
            e.mem.set_u32(this + 0xc8, record);
            e.register(0x0081_9830, ok);
            e.register(LOAD_DATA, |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 2);
                }
                Ret::default()
            });
            e.register(LOAD_ID, |e, a| {
                e.mem.set_u32(a[1], 0x7000);
                Ret::default()
            });
            e.register(LOAD_WORD, ok);
            e.register(COPY_MEMORY, |e, a| {
                let word = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], word);
                Ret::default()
            });
            e.register_double(SAVE_VERSION, move |_, _| version.into_ret());
            e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[0])));
            e.register(TARGET_RECORD_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0], a[1]);
                e.mem.set_u32(a[0] + 8, a[3]);
                ret(a[0])
            });
            let vtable = e.mem.u32(this);
            e.mem.set_u32(vtable + 0x1c4, vtable + 0x1c4);
            e.register(vtable + 0x1c4, ok);
            e.register(MAGIC_PROJECTILE_LOAD_GAME, ok);
            vec![this, 0x77, 3]
        })
        .run()
        .assert_same();
}

#[test]
fn init_load_game_resolves_the_records() {
    Diff::new(entry!(
        0x0081_b180,
        fog::magic_fog_projectile_init_load_game(Ptr, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&[0x0081_9a90])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let has_node = case.word(0) != 0;
        let has_record = case.word(1) != 0;
        engine(e);
        settings(e);
        let (this, _) = fog_object(e);
        if !has_node {
            let vtable = e.mem.u32(this);
            e.register_double(vtable + 0x1d0, |_, _| ret(0));
        }
        e.mem.set_u32(this + 0xb4, 1);
        e.mem.set_f32(this + 0xcc, 0.25);
        e.mem.set_f32(this + 0xac, 9.0);
        e.register(ANGLES, |e, _| ret(e.mem.alloc(0xc)));
        e.register(FIXED_STRING_CONSTRUCT, |_, a| ret(a[0]));
        e.register_double(FIXED_STRING_DESTRUCT, ok);
        e.register(0x0081_9a90, ok);
        e.register(PARENT_CELL, |_, _| ret(0x5400));
        e.register(COPY_MEMORY, |e, a| {
            let word = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], word);
            Ret::default()
        });
        e.register(BASE_FORM, |_, _| ret(0x4000));
        e.register(PROJECTILE_FLIGHT_SOUND, |_, _| ret(0));
        let light_form = e.mem.alloc(0x10);
        e.mem.set_u32(light_form + 0xc, 0x41);
        e.register_double(PROJECTILE_LIGHT, move |_, _| ret(light_form));
        e.register(ALLOCATE, |_, _| ret(0x4400));
        e.register(MAGIC_LIGHT_CONSTRUCTOR, |_, a| ret(a[0]));
        e.register_double(SAVE_VERSION, |_, _| 0x71u8.into_ret());
        e.register(LOOKUP_FORM, |_, a| ret(a[0] + 1));
        e.register(RT_DYNAMIC_CAST, |_, a| ret(a[0] + 1));
        e.register(PROJECTILE_KIND, |_, _| ret(0x5500));
        e.register(EFFECT_ITEM_AT, |_, a| ret(a[1] + 0x2200));
        e.register(MAGIC_PROJECTILE_INIT_LOAD_GAME, ok);
        e.register(CELL_ADD_REFERENCE, ok);
        e.register(MAGIC_LIGHT_FADE, ok);
        e.register(MAGIC_LIGHT_SET_FLOAT, ok);
        if has_record {
            let record = e.mem.alloc(0xc);
            e.mem.set_u32(record, 0x7000);
            e.mem.set_u8(record + 4, 2);
            e.mem.set_u32(this + 0xc8, record);
        }
        vec![this, 0x77, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn finish_init_load_game_sets_the_filter() {
    Diff::new(entry!(
        0x0081_b430,
        fog::magic_fog_projectile_finish_init_load_game(Ptr, u32, u32)
    ))
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, case| {
        let has_controller = case.word(0) != 0;
        let has_reference = case.word(1) != 0;
        engine(e);
        settings(e);
        let (this, _) = fog_object(e);
        let caster = object(e, &[(0x2c, 0x7000)]);
        e.register_double(PROJECTILE_CASTER, move |_, _| {
            ret(if has_reference { caster } else { 0 })
        });
        e.register_double(GET_CHAR_CONTROLLER, move |_, _| {
            ret(if has_controller { 0x6600 } else { 0 })
        });
        e.register(RT_DYNAMIC_CAST, |_, a| ret(a[0]));
        e.register(ACTOR_COLLISION_INFO, |_, a| ret(a[1]));
        e.register(FILTER_LAYER, |_, _| ret(0x2b));
        e.register_double(FIND_FIRST_COLLISION_OBJECT, |_, _| ret(0));
        e.register(DEFAULT_LAYER, |_, _| ret(0x3c));
        e.register(CONTROLLER_FILTER, |e, a| {
            e.mem.set_u32(a[1], 0x1200);
            Ret::default()
        });
        for addr in [
            MOBILE_OBJECT_FINISH_INIT_LOAD_GAME,
            FILTER_SET_LAYER,
            FILTER_SET_GROUP,
            SET_COLLISION_FILTER,
            RUNNING_TOTAL_ADD,
        ] {
            e.register(addr, ok);
        }
        vec![this, 0x77, 3]
    })
    .run()
    .assert_same();
}
