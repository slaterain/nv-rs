//! `Actor::Update` (`00888b50`, `engine_typed::ai::actor_p2_update`) against its translation, under
//! both control words.
//!
//! The world of a scenario: an actor (its own vtable of stand-in slots that answer a word each; its
//! process, mover, base form, cell, water height holder, position and embedded magic target and
//! actor value owner), its process (a vtable of stand-ins; its cached flag block and cached height),
//! the face data, the animation with its owner, the character controller and its proxy, a weapon
//! entry, a water type, the player and the exe's globals and constants. Every callee outside the AI
//! family and the leaves is a stand-in answering the scenario's word for it, except the getters
//! that only read a field or add an offset, which run as their translations on both sides, as do the
//! AI family's callees outside [`STAND_INS`] and the other parts of `Actor` (`00884f80`, `00885d90`,
//! `0088b150`). The Diffs leave the AI family unnamed, so its members can be stand-ins. The
//! floats are exact in a float, so both precisions give the same results.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::actor_p2_update;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word for each address of [`STAND_INS`].
const ANSWERS: u32 = 0x0300_0000;

/// The globals the update reads.
const PLAYER: u32 = 0x011d_ea3c;
const HEAD_TARGET_A: u32 = 0x011e_07d4;
const TES: u32 = 0x011d_ea10;
const FRAME_STEP: u32 = 0x011f_63a0;
const ANIMATION_GROUP_KEY: u32 = 0x0119_9760;
/// The settings' values (`00403e20` answers the setting's address plus 4).
const ANIMATION_SPEED_SETTING: u32 = 0x011d_0fac;
const WATER_DAMAGE_WADING: u32 = 0x011d_0464;
const SPLASH_RATE: u32 = 0x011d_145c;

/// The exe's pages the update and its callees read.
const PAGES: [u32; 27] = [
    0x0101_1000,
    0x0101_2000,
    0x0101_3000,
    0x0101_5000,
    0x0101_6000,
    0x0101_7000,
    0x0101_a000,
    0x0101_e000,
    0x0101_f000,
    0x0102_0000,
    0x0102_3000,
    0x0102_4000,
    0x0102_c000,
    0x0103_5000,
    0x0104_e000,
    0x0104_f000,
    0x0107_3000,
    0x0108_4000,
    0x0119_9000,
    0x011a_3000,
    0x011a_9000,
    0x011d_0000,
    0x011d_1000,
    0x011d_e000,
    0x011d_f000,
    0x011e_0000,
    0x011f_3000,
];
/// The pages of the frame timer and the VATS globals.
const TIMER_PAGES: [u32; 2] = [0x011f_2000, 0x011f_6000];

/// The exe's double constants: the frame limit, the water thresholds, the unset water height and
/// process timer, 0, 1 and 0.5, the drowning time factor, the hours of a day, the wake factor, the
/// controller's factor and offset and the splash limits and divisor.
const DOUBLES: [(u32, f64); 17] = [
    (0x0108_48d0, 2.0),
    (0x0101_6408, 0.25),
    (0x0104_ee98, 0.5),
    (0x0107_3828, 0.75),
    (0x0102_41b0, -1.0),
    (0x0102_31b0, -1.0),
    (0x0101_2060, 0.0),
    (0x0101_2070, 1.0),
    (0x0101_1588, 0.5),
    (0x0101_6ff0, 0.5),
    (0x0103_5838, 24.0),
    (0x0108_4898, 2.0),
    (0x0101_ffa0, 0.5),
    (0x0102_0998, 1.0),
    (0x0101_a6b0, 4.0),
    (0x0108_48b0, 1.0),
    (0x0101_e2c0, 8.0),
];
/// The exe's float constants: the floats' reset, the follower bark reset, the controller values,
/// the dry height, the pushes and the volume cap.
const FLOATS: [(u32, f32); 9] = [
    (0x0101_2054, 2.0),
    (0x0101_3dc0, 5.0),
    (0x011a_32d8, 1.5),
    (0x0104_f4b0, 2.5),
    (0x0101_e2bc, 3.5),
    (0x0101_5f5c, -2.0),
    (0x0101_712c, -1.0),
    (0x0102_caf8, 1.0),
    (0x0101_7718, 0.5),
];

/// The callees that are stand-ins: the update's own calls outside the AI family and the leaves, some
/// of the AI family's members it calls, and the calls of the AI translations it reaches.
const STAND_INS: [u32; 116] = [
    0x0040_3df0,
    0x0045_3a70,
    0x0049_97b0,
    0x004e_af60,
    0x0088_b030,
    0x0045_0ff0,
    0x0057_25f0,
    0x0095_0a60,
    0x0041_8890,
    0x0041_8900,
    0x0041_8940,
    0x0041_8a00,
    0x0041_a090,
    0x0041_a250,
    0x0041_a540,
    0x0041_a800,
    0x0043_01b0,
    0x004a_3e90,
    0x004a_3760,
    0x0043_9e90,
    0x0044_0460,
    0x005f_2440,
    0x005f_2540,
    0x005f_2670,
    0x0045_0b80,
    0x00b5_f080,
    0x0067_a4f0,
    0x0070_2360,
    0x007d_f1f0,
    0x00c6_d6b0,
    0x00ec_62c0,
    0x008a_dcb0,
    0x005d_43c0,
    0x008c_1470,
    0x008b_39f0,
    0x0043_7bd0,
    0x008b_e7a0,
    0x008c_4330,
    0x0089_84c0,
    0x008a_0960,
    0x008a_1800,
    0x0087_f390,
    0x008a_6840,
    0x008a_7d50,
    0x008d_5cb0,
    0x008b_e940,
    0x0052_4d10,
    0x0095_2290,
    0x0093_3270,
    0x0088_b0a0,
    0x0088_b0c0,
    0x005c_0880,
    0x0062_1a40,
    0x00c6_d4d0,
    0x0057_b0a0,
    0x0045_cbc0,
    0x0054_7770,
    0x0058_0060,
    0x0077_8950,
    0x0064_8a10,
    0x0064_8a50,
    0x0049_1040,
    0x0048_f7f0,
    0x0049_37e0,
    0x0070_f490,
    0x0049_94f0,
    0x0049_8910,
    0x0049_6080,
    0x0049_64d0,
    0x0049_4710,
    0x0057_1560,
    0x00c8_2580,
    0x0086_7da0,
    0x0086_7950,
    0x0051_1840,
    0x0051_f5f0,
    0x0052_4b40,
    0x004e_75d0,
    0x005e_39b0,
    0x005f_92d0,
    0x00ad_7480,
    0x00ad_7550,
    0x00ad_8930,
    0x00ad_8ce0,
    0x00ad_8830,
    0x00ad_88f0,
    0x00ad_8d10,
    0x004f_15a0,
    0x00ad_8f20,
    0x00ad_8b60,
    0x0068_a7d0,
    0x00ad_89e0,
    0x004d_d150,
    0x004a_4240,
    0x004a_0c90,
    0x0068_9210,
    0x0087_ce50,
    0x0062_eb50,
    0x0040_4eb0,
    0x0040_4ee0,
    0x004e_3d00,
    0x0059_f3a0,
    0x0049_38e0,
    0x008a_3b30,
    0x0041_8980,
    0x0041_a280,
    0x0056_7730,
    0x0056_7750,
    0x0056_fac0,
    0x0043_fa80,
    0x0041_8520,
    0x0064_7f50,
    0x0041_81e0,
    0x005f_0bf0,
    0x005f_0b50,
    0x005f_0c40,
];

/// The `typed_call!`s outside the leaves: the AI family's (run as their translations here, or
/// stand-ins) and the other families' (stand-ins, or getters run as their translations).
const BY_ADDRESS: [u32; 85] = [
    0x008b_bdb0,
    0x008a_1710,
    0x0093_06d0,
    0x0056_6950,
    0x005c_e8f0,
    0x0087_f570,
    0x0087_f5c0,
    0x0087_f620,
    0x0088_46e0,
    0x0088_4920,
    0x0088_4940,
    0x0088_5560,
    0x0088_b020,
    0x0088_b050,
    0x0088_b070,
    0x0088_b0f0,
    0x0088_b110,
    0x0088_b130,
    0x0089_4900,
    0x0089_4cc0,
    0x0089_4d60,
    0x008a_7a40,
    0x008b_3230,
    0x008b_3a80,
    0x008b_ffa0,
    0x008d_85e0,
    0x0095_3c50,
    0x0095_49a0,
    0x0096_8730,
    0x0080_41a0,
    0x0040_3df0,
    0x0040_3e20,
    0x0045_3a70,
    0x0049_97b0,
    0x004e_af60,
    0x0088_b030,
    0x0045_0ff0,
    0x0057_25f0,
    0x0095_0a60,
    0x0041_8890,
    0x0041_8900,
    0x0041_8940,
    0x0041_8a00,
    0x0041_a090,
    0x0041_a250,
    0x0041_a540,
    0x0041_a800,
    0x0043_01b0,
    0x0041_ca90,
    0x0049_3bb0,
    0x008d_6f30,
    0x0043_6aa0,
    0x0048_3710,
    0x004f_8960,
    0x005a_2030,
    0x004a_3e90,
    0x0056_0d30,
    0x0043_9e90,
    0x004a_3760,
    0x0044_0460,
    0x005f_2440,
    0x005f_2540,
    0x005f_2670,
    0x0045_0b80,
    0x0045_bb80,
    0x0067_a4f0,
    0x0070_2360,
    0x007d_f1f0,
    0x0084_d030,
    0x00b5_f080,
    0x00c6_d6b0,
    0x00ec_62c0,
    0x0088_4f80,
    0x0088_5d90,
    0x0088_b150,
    0x0087_f390,
    0x0089_84c0,
    0x008a_6840,
    0x008a_7d50,
    0x008a_dcb0,
    0x008b_e7a0,
    0x008b_e940,
    0x008c_1470,
    0x008c_4330,
    0x0093_3270,
];

/// The scenarios.
const NO_3D: u32 = 0;
const LONG_FRAME: u32 = 1;
const FIRST_PERSON_PLAYER: u32 = 2;
const LAND: u32 = 3;
const RESTING: u32 = 4;
const DEAD_ANIMATED: u32 = 5;
const WEAPON_SOUND: u32 = 6;
const DROWNING: u32 = 7;
const SURFACING: u32 = 8;
const CREATURE: u32 = 9;
const SPLASH: u32 = 10;
const LIMIT_FRAME: u32 = 11;

/// A stand-in's answer: the word in `EAX` and, read as a float, in `ST0`.
fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        edx: 0,
        st0: f64::from(f32::from_bits(word)),
    }
}

fn float(value: f32) -> u32 {
    value.to_bits()
}

/// A vtable of stand-in slots, each answering the word at the vtable plus [`VT_SLOTS`].
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

/// An object of `size` bytes with its own vtable.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

/// What the object's slot answers.
fn slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// What the stand-in at `addr` answers.
fn answer(e: &mut Engine, addr: u32, word: u32) {
    let (_, i) = STAND_INS
        .iter()
        .zip(0u32..)
        .find(|(a, _)| **a == addr)
        .expect("a stand-in");
    e.mem.set_u32(ANSWERS + 4 * i, word);
}

fn set_vector(e: &mut Engine, at: u32, v: [f32; 3]) {
    for (value, i) in v.iter().zip(0u32..) {
        e.mem.set_u32(at + 4 * i, value.to_bits());
    }
}

/// The world of `scenario`; answers the call's words (the actor and the frame time).
fn world(e: &mut Engine, scenario: u32) -> Vec<u32> {
    e.map(0, 0x1000);
    e.map(ANSWERS, 0x1000);
    for page in PAGES.into_iter().chain(TIMER_PAGES) {
        e.map(page, 0x1000);
    }
    for (at, value) in DOUBLES {
        e.mem.set_u64(at, value.to_bits());
    }
    for (at, value) in FLOATS {
        e.mem.set_u32(at, value.to_bits());
    }
    for (addr, i) in STAND_INS.iter().zip(0u32..) {
        let at = ANSWERS + 4 * i;
        e.register_double(*addr, move |e, _| ret(e.mem.u32(at)));
    }
    for at in (0..VT_SLOTS).step_by(4) {
        e.register_double(VT_FN + at, move |e, a| {
            let vt = e.mem.u32(a[0]);
            ret(e.mem.u32(vt + VT_SLOTS + at))
        });
    }

    let actor = object(e, 0x1000);
    let process = object(e, 0x800);
    let mover = object(e, 0x40);
    let face = object(e, 0x40);
    let animation = e.mem.alloc(0x40);
    let animation_owner = object(e, 0x20);
    let bip = e.mem.alloc(0x10);
    let controller = e.mem.alloc(0x600);
    let proxy = e.mem.alloc(0x10);
    let holder = e.mem.alloc(0x10);
    let cell = e.mem.alloc(0x40);
    let player = e.mem.alloc(0x1000);
    let skeleton = e.mem.alloc(0x10);
    let block = e.mem.alloc(0x50);
    let base_form = e.mem.alloc(0x40);
    let water = e.mem.alloc(0x40);
    let item = e.mem.alloc(0x24);
    let made = e.mem.alloc(0x10);
    let name = e.mem.alloc(0x10);
    let tes = e.mem.alloc(0x10);
    let water_vt = vtable(e);
    e.mem.set_u32(water + 0x24, water_vt);
    let magic_vt = vtable(e);
    e.mem.set_u32(actor + 0x94, magic_vt);
    let owner_vt = vtable(e);
    e.mem.set_u32(actor + 0xa4, owner_vt);

    e.mem.set_u32(actor + 0x20, base_form);
    set_vector(e, actor + 0x30, [1.0, 2.0, 8.0]);
    e.mem.set_u32(actor + 0x40, cell);
    e.mem.set_u32(actor + 0x64, holder);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u32(actor + 0x190, mover);
    e.mem.set_u32(process + 0x2c, block);
    e.mem.set_u32(block + 0x44, 0x3000);
    e.mem.set_u32(process + 0x42c, float(8.0));
    e.mem.set_u32(animation + 0xc, animation_owner);
    e.mem.set_u32(player + 0x654, 1);
    e.mem.set_u32(item + 4, 0x55);
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(TES, tes);
    e.mem.set_u32(FRAME_STEP, float(0.25));
    e.mem.set_u32(ANIMATION_SPEED_SETTING, float(4.0));
    e.mem.set_u32(WATER_DAMAGE_WADING, float(2.0));
    e.mem.set_u32(SPLASH_RATE, float(1.5));
    e.mem.set_u32(ANIMATION_GROUP_KEY, 0x77);

    slot(e, actor, 0x1d0, skeleton);
    slot(e, actor, 0x1e4, animation);
    slot(e, actor, 0x1f4, actor + 0x30);
    slot(e, process, 0x28c, controller);
    slot(e, animation_owner, 0xc, bip);
    answer(e, 0x008a_dcb0, face);
    answer(e, 0x0045_0ff0, 1);
    answer(e, 0x0057_b0a0, float(4.0));
    answer(e, 0x008b_e7a0, float(5.0));
    answer(e, 0x00ec_62c0, 5);
    answer(e, 0x0064_8a10, float(3.0));
    answer(e, 0x0051_1840, name);
    answer(e, 0x004e_75d0, item);
    answer(e, 0x005e_39b0, 0x100);
    answer(e, 0x00ad_7480, made);
    answer(e, 0x00ad_7550, made);
    answer(e, 0x0093_3270, made);
    let mut delta = 0.25f32;

    match scenario {
        NO_3D => slot(e, actor, 0x1d0, 0),
        // Past the frame limit, and the limit itself: `FCOMP`'s equal case only wakes the process.
        LONG_FRAME => delta = 4.0,
        LIMIT_FRAME => delta = 2.0,
        FIRST_PERSON_PLAYER => {
            e.mem.set_u32(PLAYER, actor);
            let light = e.mem.alloc(0x10);
            e.mem.set_u32(light, light + 8);
            answer(e, 0x0057_25f0, light);
            let node = e.mem.alloc(0x10);
            answer(e, 0x0045_0b80, node);
            slot(e, process, 0x4bc, 9);
        }
        LAND => {
            let head_target = e.mem.alloc(0x100);
            set_vector(e, head_target + 0x8c, [3.0, 4.0, 5.0]);
            e.mem.set_u32(HEAD_TARGET_A, head_target);
            let entry = e.mem.alloc(0x10);
            let weapon = e.mem.alloc(0x240);
            e.mem.set_u32(entry + 8, weapon);
            let package = e.mem.alloc(0x40);
            e.mem.set_u8(package + 0x20, 8);
            e.mem.set_u32(actor + 0x108, 6);
            e.mem.set_u8(actor + 0x125, 1);
            e.mem.set_u8(actor + 0x18d, 1);
            slot(e, actor + 0xa4, 8, 1);
            slot(e, actor, 0x218, 1);
            slot(e, process, 0x4bc, 9);
            slot(e, process, 0x40c, 3);
            slot(e, process, 0xe4, float(-1.0));
            slot(e, process, 0x148, entry);
            slot(e, process, 0x27c, package);
            answer(e, 0x004e_af60, 1);
            answer(e, 0x0043_01b0, 0x12);
            answer(e, 0x005f_2670, 1);
            answer(e, 0x005f_2440, 0x10);
            answer(e, 0x004e_3d00, float(2.0));
        }
        RESTING => {
            let eye_point = e.mem.alloc(0xc);
            set_vector(e, eye_point, [6.0, 7.0, 8.0]);
            slot(e, actor, 0x22c, 1);
            slot(e, process, 0x3e4, 7);
            slot(e, process, 0x4b0, float(-1.0));
            slot(e, mover, 0x20, 0xc00);
            answer(e, 0x0049_97b0, 1);
            answer(e, 0x008b_e940, float(1.5));
            let scaled = e.mem.alloc(0xc);
            answer(e, 0x004a_3760, scaled);
            answer(e, 0x0043_9e90, eye_point);
        }
        DEAD_ANIMATED => {
            slot(e, actor, 0x2e8, 1);
            answer(e, 0x0070_2360, 1);
            answer(e, 0x0043_01b0, 0x12);
            answer(e, 0x005f_2440, 0x10);
            answer(e, 0x007d_f1f0, float(20.0));
            answer(e, 0x0086_7da0, float(2.0));
            answer(e, 0x0086_7950, float(30.0));
            answer(e, 0x0049_4710, 1);
        }
        WEAPON_SOUND => {
            let entry = e.mem.alloc(0x10);
            let weapon = e.mem.alloc(0x240);
            e.mem.set_u32(entry + 8, weapon);
            let weapon_object = e.mem.alloc(0x10);
            e.mem.set_u32(weapon + 0x228, weapon_object);
            let animation_entry = e.mem.alloc(0x50);
            e.mem.set_u32(animation_entry + 0x44, 1);
            slot(e, process, 0x148, entry);
            slot(e, process, 0x3e4, 3);
            answer(e, 0x0070_2360, 1);
            answer(e, 0x0049_1040, animation_entry);
            answer(e, 0x0043_01b0, 0x12);
            answer(e, 0x005f_2540, 1);
        }
        DROWNING => {
            e.mem.set_u8(actor + 0x14c, 1);
            slot(e, process, 0x300, float(0.125));
            slot(e, actor, 0x360, 1);
            slot(e, actor + 0xa4, 0, 4);
            answer(e, 0x0057_b0a0, float(16.0));
            answer(e, 0x0064_8a50, float(4.0));
        }
        SURFACING => {
            e.mem.set_u8(actor + 0x14c, 1);
            slot(e, process, 0x300, float(1.25));
            slot(e, actor, 0x360, 1);
            slot(e, water + 0x24, 0x10, 8);
            answer(e, 0x0057_b0a0, float(16.0));
            answer(e, 0x0064_7f50, float(2.0));
            answer(e, 0x0054_7770, water);
            answer(e, 0x0058_0060, 1);
            answer(e, 0x0077_8950, 2);
            answer(e, 0x008c_4330, float(0.5));
        }
        CREATURE => {
            e.mem.set_u32(holder + 8, float(-1.0));
            e.mem.set_u32(controller + 0x524, float(0.125));
            e.mem.set_u32(controller + 0x578, float(2.0));
            e.mem.set_u32(controller + 0x55c, float(1.0));
            e.mem.set_u32(controller + 0x53c, float(3.0));
            e.mem.set_u32(proxy + 8, float(4.0));
            slot(e, actor, 0x21c, 1);
            answer(e, 0x0057_b0a0, float(11.0));
            answer(e, 0x0087_f390, 1);
            let sounds = e.mem.alloc(0x40);
            answer(e, 0x005f_92d0, sounds);
            answer(e, 0x005c_0880, 5);
            answer(e, 0x0045_cbc0, float(6.0));
            answer(e, 0x0062_1a40, proxy);
            answer(e, 0x004a_3e90, float(0.25));
        }
        SPLASH => {
            e.mem.set_u32(controller + 0x548, float(1.0));
            e.mem.set_u32(controller + 0x4f8, float(2.0));
            answer(e, 0x0057_b0a0, float(11.0));
            answer(e, 0x004d_d150, float(0.5));
            answer(e, 0x0054_7770, water);
            answer(e, 0x004a_4240, float(0.5));
            answer(e, 0x0040_3df0, 3);
            answer(e, 0x0087_ce50, float(2.0));
        }
        _ => unreachable!("no scenario {scenario}"),
    }
    vec![actor, delta.to_bits()]
}

/// Every scenario: the skips, the wake and the player's update; on land; in water.
const SCENARIOS: [u32; 12] = [
    NO_3D,
    LONG_FRAME,
    LIMIT_FRAME,
    FIRST_PERSON_PLAYER,
    LAND,
    RESTING,
    DEAD_ANIMATED,
    WEAPON_SOUND,
    DROWNING,
    SURFACING,
    CREATURE,
    SPLASH,
];

#[test]
fn actor_p2_update_scenarios() {
    Diff::new(entry!(0x0088_8b50, actor_p2_update::update(Ptr<_>, f32)))
        .family(&leaf::LEAVES)
        .goes_by_address(&BY_ADDRESS)
        .inputs(&[Input::Of(&SCENARIOS)])
        .max_cases(SCENARIOS.len())
        .setup(|e, case| world(e, case.word(0)))
        .run()
        .assert_same();
}
