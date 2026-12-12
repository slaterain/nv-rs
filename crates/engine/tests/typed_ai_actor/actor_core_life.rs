//! Differential coverage for `engine_typed::ai::actor_core` (batch ai-001: construction,
//! destruction, the ragdoll set-up and the one-line accessors) against the translations: the
//! accessors with the 3D load and the item count, the constructor with the fields' initializer, the
//! destructor (JIP LN's deleted-flag seam on and off), the ragdoll set-up, the package start and
//! end, and the default inventory.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots answering a word each; its
//! process, ragdoll controller, penetration utility, combat arrays, form, turret byte, mover and
//! magic target), its process (a vtable of stand-ins; its level, timer, furniture object, character
//! controller), the player (the actor itself for some seeds), the base form and its model node, a
//! new controller, a world space, the IK walk's nodes, a package and a container snapshot's nodes
//! and entries, and the exe's constants and globals. Every callee that is not a member of the AI
//! family or a leaf is a stand-in answering the seed's word for it; the AI family's members run on
//! both sides (the actor never hurt nor in combat, which keeps the locomotion's reload and
//! `Actor::StopCombat` out of reach); the harness compares the calls and their words.

use engine_core::extend::{jip_patches, Owner, SiteSlot};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_core, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag), the gate's word and the settings' values.
const ANSWERS: u32 = 0x0300_0000;
const GATE_VALUE: u32 = ANSWERS + 0x800;
const SETTINGS: u32 = ANSWERS + 0x900;
const SEEDS: [u32; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const NO_ANSWER: u32 = 0xffff_ffff;

const PLAYER: u32 = 0x011d_ea3c;
/// The exe's `Actor` vtable, the first of the six the constructor and the destructor put in.
const ACTOR_VTABLE: u32 = 0x0108_4254;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A word and the same bits as a float in `ST0`: the caller reads the one it takes.
fn word_and_float(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// A callee's stand-in: the seed's word for its tag.
fn answers<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    word_and_float(answer_of(e, TAG))
}

/// A constructor's stand-in: answers the object.
fn returns_this(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

/// A slot's stand-in: the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    word_and_float(e.mem.u32(vt + VT_SLOTS + SLOT))
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 16) as u32
    }
    fn pick(&mut self, from: &[u32]) -> u32 {
        from[(self.next() as usize) % from.len()]
    }
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

// The tags whose answers the world sets (the others answer 0).
const CHANGES: u32 = 0x01;
const LOADED_NODE: u32 = 0x03;
const BASE: u32 = 0x04;
const SETTING_BYTE: u32 = 0x05;
const NEW_BLOCK: u32 = 0x12;
const DELAY: u32 = 0x15;
const MEMORY_BLOCK: u32 = 0x17;
const SOUND_PLAYS: u32 = 0x25;
const TEMPORARY: u32 = 0x28;
const SHUTTING_DOWN: u32 = 0x2e;
const ACCUMULATOR: u32 = 0x35;
const WORLD_SPACE: u32 = 0x46;
const BIPED_FOUND: u32 = 0x47;
const IMMOBILE: u32 = 0x48;
const NAMED: u32 = 0x4e;
const LOOK_STARTED: u32 = 0x5b;
const PRIME: u32 = 0x5c;
const FEET_STARTED: u32 = 0x61;
const FEET_DONE: u32 = 0x62;
const ANGLE: u32 = 0x58;
const CONTROLLER_VALUE: u32 = 0x6f;
const WALK_FIRST: u32 = 0x88;
const SLASH: u32 = 0x89;
const SEAM: u32 = 0x8a;
const IN_STATE: u32 = 0x75;
const SOURCE: u32 = 0x78;
const FLAGS: u32 = 0x7a;
const FIRST_NODE: u32 = 0x7c;
const LIST_CHANGES: u32 = 0x7e;
const SCRIPT: u32 = 0x80;
const ATTACHED: u32 = 0x82;
const PROXY_ENTITY: u32 = 0x0a;
const GROUP: u32 = 0x65;

/// The reference's extra data list (`005d43c0`, `TESObjectREFR` +0x44), as the exe's body answers.
fn extra_list(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0] + 0x44)
}

/// The model walk's start (`005e5320(node, bits)`): the bit set's words are the first walk node
/// and 0.
fn walk_start(e: &mut Engine, a: &[u32]) -> Ret {
    let first = answer_of(e, WALK_FIRST);
    e.mem.set_u32(a[1], first);
    e.mem.set_u32(a[1] + 4, 0);
    ret(0)
}

/// The model walk's step (`0063f7b0(bits)`): the current node's link (+0x70).
fn walk_step(e: &mut Engine, a: &[u32]) -> Ret {
    let current = e.mem.u32(a[0]);
    let next = if current == 0 {
        0
    } else {
        e.mem.u32(current + 0x70)
    };
    e.mem.set_u32(a[0], next);
    ret(0)
}

/// The last backslash (`0040ab30(path, '\\')`): the seed's offset into the path, or none.
fn last_slash(e: &mut Engine, a: &[u32]) -> Ret {
    let at = answer_of(e, SLASH);
    ret(if at == 0 { 0 } else { a[0] + at })
}

/// A setting's value (`00403e20`): the float the world put for it.
fn setting_float(_: &mut Engine, a: &[u32]) -> Ret {
    ret(SETTINGS + (a[0] & 0xfc))
}

/// `008c71b0(temporary, word)`: the word stored; answers the temporary.
fn store_word(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0], a[1]);
    ret(a[0])
}

/// A package's type (`MOVSX` of its byte +0x20), as the exe's body answers it.
fn package_type(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
}

/// JIP LN's deleted-flag seam: the seed's answer, or none.
fn npc_perks_seam(e: &mut Engine, _: &[u32]) -> Option<u32> {
    let answer = answer_of(e, SEAM);
    (answer != NO_ANSWER).then_some(answer)
}

/// The other families' typed callees, by address in these tests (stand-ins), the AI family's
/// members' among them.
const BY_ADDRESS: &[u32] = &[
    0x0047_ded0,
    0x004c_8f30,
    0x0041_81e0,
    0x0040_8d60,
    0x0043_b370,
    0x004a_e750,
    0x0040_1000,
    0x0040_3e20,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x0041_a250,
    0x0041_8890,
    0x0040_77c0,
    0x0042_26e0,
    0x0082_4970,
    0x0097_6680,
    0x0096_f600,
    0x00b4_f5c0,
    0x0048_3710,
    0x005f_0c80,
    0x0050_fd90,
    0x0050_fdf0,
    0x004b_46a0,
    0x0063_3c90,
    0x0045_cec0,
    0x008c_71b0,
    0x0067_77b0,
    0x0041_ca90,
    0x0067_4d70,
    0x0045_34f0,
    0x0049_3bb0,
    0x0044_1110,
    0x0041_8520,
    0x0048_26d0,
    0x0041_0360,
    0x0041_9ad0,
    0x0041_8800,
    0x0041_9ed0,
    0x0041_9f80,
    0x0056_b2d0,
    0x0050_ea90,
    0x00a5_bdd0,
    0x0040_fbf0,
    0x0040_fba0,
    0x005b_e5c0,
    0x005d_e0f0,
    0x0043_fcd0,
    0x0043_b230,
    0x0065_3270,
    0x0042_2700,
];

/// The stand-ins (each tag answers its word) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(0, 0x1000);
    e.map(ANSWERS, 0x2000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_a000,
        0x0102_3000,
        0x011a_3000,
        0x011a_9000,
        0x011c_3000,
        0x011c_6000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0108_4000, 0x2000);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0xc 0x14 0x24 0x48 0x4c 0x12c 0x130 0x180 0x190 0x198 0x19c 0x1b8 0x1d0 0x1e0 0x1e4
        0x20c 0x210 0x214 0x21c 0x22c 0x230 0x234 0x238 0x244 0x284 0x288 0x28c 0x294 0x360 0x37c
        0x3c4 0x3d0 0x3d4 0x418 0x4bc 0x4d0 0x4d4 0x614 0x628 0x664 0x6c8 0x714 0xe4);
    macro_rules! answering {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, answers::<$t>); )* };
    }
    answering!(
        0x004b_f220 => 0x01, 0x004c_8f30 => 0x02, 0x0056_b2d0 => 0x03, 0x0041_81e0 => 0x04,
        0x0040_8d60 => 0x05, 0x0043_b370 => 0x06,
        0x0055_3380 => 0x09, 0x004a_e750 => 0x0a, 0x0081_5300 => 0x0c,
        0x0082_2a40 => 0x0d, 0x005f_78e0 => 0x0e, 0x0093_7000 => 0x0f, 0x0096_a2d0 => 0x10,
        0x0046_a010 => 0x11, 0x0040_1000 => 0x12, 0x0096_d450 => 0x13, 0x0047_6b70 => 0x15,
        0x0055_3300 => 0x17,
        0x0093_7090 => 0x1a, 0x0043_d4d0 => 0x1b, 0x0087_a730 => 0x1c, 0x0040_fc90 => 0x1d,
        0x0044_edb0 => 0x1e, 0x005f_65d0 => 0x1f, 0x005a_e3d0 => 0x20, 0x0093_34b0 => 0x21,
        0x0041_a250 => 0x22, 0x0041_8890 => 0x24, 0x00ad_8ce0 => 0x25,
        0x00ad_8d10 => 0x26, 0x0083_5980 => 0x27, 0x0040_77c0 => 0x28, 0x0093_a660 => 0x29,
        0x0096_7350 => 0x2a, 0x0096_e6f0 => 0x2b, 0x0090_6050 => 0x2c, 0x0097_8660 => 0x2d,
        0x0042_26e0 => 0x2e, 0x0082_4970 => 0x2f, 0x0066_e100 => 0x30,
        0x0097_6680 => 0x32, 0x0096_f600 => 0x33, 0x0097_5320 => 0x34, 0x00b4_f5c0 => 0x35,
        0x00b6_6050 => 0x36, 0x008c_51f0 => 0x38, 0x0096_f400 => 0x39,
        0x0093_70b0 => 0x3c,
        0x0057_02e0 => 0x3e, 0x0048_3710 => 0x3f, 0x0046_ffb0 => 0x40, 0x0093_7030 => 0x41,
        0x0082_2a80 => 0x42, 0x0081_53b0 => 0x43, 0x0047_0470 => 0x45,
        0x004f_d380 => 0x46, 0x004a_de00 => 0x47, 0x005f_0c80 => 0x48, 0x0050_fd90 => 0x49,
        0x0045_c6b0 => 0x4a, 0x0044_7080 => 0x4b, 0x0050_fdf0 => 0x4c, 0x0040_6d00 => 0x4d,
        0x0047_4cb0 => 0x4e, 0x0055_d520 => 0x4f, 0x005b_5e40 => 0x50, 0x0056_fac0 => 0x51,
        0x004e_a950 => 0x52, 0x004b_46a0 => 0x53, 0x0063_d040 => 0x54, 0x007c_b2e0 => 0x55,
        0x004e_4660 => 0x56, 0x00c7_de60 => 0x57, 0x0051_b860 => 0x58, 0x0060_7810 => 0x59,
        0x005b_a4f0 => 0x5a, 0x005b_a540 => 0x5b, 0x00ec_7750 => 0x5c, 0x005c_6b40 => 0x5d,
        0x00c7_c3a0 => 0x5e, 0x005b_a130 => 0x5f, 0x005b_a310 => 0x60, 0x005b_a180 => 0x61,
        0x005b_a360 => 0x62, 0x005e_ee10 => 0x64, 0x004a_3a20 => 0x65,
        0x0040_6d30 => 0x66, 0x0040_6d50 => 0x67, 0x0043_8170 => 0x68, 0x0063_3c90 => 0x69,
        0x0043_b1b0 => 0x6a, 0x00c7_b1f0 => 0x6b, 0x0045_cec0 => 0x6c, 0x0043_81b0 => 0x6d,
        0x00c7_5ad0 => 0x6e, 0x0070_c440 => 0x6f, 0x005e_ede0 => 0x87,
        0x0056_9b80 => 0x70, 0x0067_77b0 => 0x71, 0x0067_4d70 => 0x73,
        0x0045_34f0 => 0x74, 0x0049_3bb0 => 0x75,
        0x0044_1110 => 0x78, 0x0048_1610 => 0x79, 0x0047_ded0 => 0x7a, 0x0048_7f70 => 0x7b,
        0x0071_7e50 => 0x7c, 0x0048_1680 => 0x7d, 0x0041_8520 => 0x7e, 0x004d_1960 => 0x7f,
        0x0048_26d0 => 0x80, 0x0041_9ad0 => 0x81, 0x0041_8800 => 0x82, 0x0041_9ed0 => 0x83,
        0x005a_bf60 => 0x84, 0x0041_9f80 => 0x85, 0x0048_72e0 => 0x86, 0x0040_ea20 => 0x8b,
    );
    // The AI family's members' callees outside it, answering 0: the 3D load's (`009335b0`: the
    // extra data's name and its lookup), the base's construction and destruction (`0092eb50`,
    // `0092ec40`: the process lists' lock, the reference's own parts, the level's leave), the
    // other mobile objects' clean-up (`0092ed60`: the process lists' levels), the permanent
    // magic's unload (`008c30a0`: the worn items, the default object), the mover's end
    // (`008b3180`: the path manager), the karma callback (`008bc300`: its registration and the
    // controller table's lookup) and the followers' reset (`008a8f60`: the followers' data).
    answering!(
        0x0050_ea90 => 0x8d, 0x00a5_bdd0 => 0x8d, 0x0040_fbf0 => 0x8d, 0x0040_fba0 => 0x8d,
        0x0057_6760 => 0x8d, 0x0096_d470 => 0x8d, 0x0055_a430 => 0x8d, 0x005b_e5c0 => 0x8d,
        0x005d_e0f0 => 0x8d, 0x004c_8c10 => 0x8d, 0x0058_db10 => 0x8d, 0x0047_d0b0 => 0x8d,
        0x006e_bd10 => 0x8d, 0x004b_05d0 => 0x8d, 0x0043_fcd0 => 0x8d, 0x0043_b230 => 0x8d,
        0x0065_3270 => 0x8d, 0x0042_2700 => 0x8d,
    );
    for constructor in [
        0x0090_6dc0,
        0x00ca_0dc0,
        0x00c7_f060,
        0x0041_0360,
        0x0055_a2f0,
    ] {
        e.register(constructor, returns_this);
    }
    e.register(0x005d_43c0, extra_list);
    e.register(0x005e_5320, walk_start);
    e.register(0x0063_f7b0, walk_step);
    e.register(0x0040_ab30, last_slash);
    e.register(0x0040_3e20, setting_float);
    e.register(0x008c_71b0, store_word);
    e.register(0x0041_ca90, package_type);
    // The exe's constants: the start floats, 0.0 and the timer's factor (-1.0) as doubles, a
    // degrees-to-radians factor, the identity matrix and the editor location's start.
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u32(0x0101_7718, 0x4120_0000);
    e.mem.set_u64(0x0101_a6b0, (-1.0f64).to_bits());
    e.mem.set_u64(0x0102_3128, 0.25f64.to_bits());
    for (i, word) in [0x3f80_0000u32, 0, 0, 0, 0x3f80_0000, 0, 0, 0, 0x3f80_0000]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(0x011a_9448 + 4 * i as u32, word);
    }
    for (i, word) in [0x4120_0000u32, 0xc2c8_0000, 0x7fc0_0000]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(0x011f_426c + 4 * i as u32, word);
    }
    e.mem.set_u32(0x011c_625c, 0x55);
    // The actor's six vtables' first one: the slots the initializer and its combat clear call
    // (0x4d0, 0x3c4, 0x360, 0x21c).
    for slot in [0x4d0, 0x3c4, 0x360, 0x21c] {
        e.mem.set_u32(ACTOR_VTABLE + slot, VT_FN + slot);
    }
    // The setting values: the target update delay's bounds.
    e.mem.set_u32(SETTINGS + 0x10, 0x3f80_0000);
    e.mem.set_u32(SETTINGS + 0x28, 0x4120_0000);
    // The AI task manager's thread test: the gate's value, the enabled flag, the global object.
    set_answer(e, 0x1b, GATE_VALUE);
    e.mem.set_u8(0x011d_fa19, 1);
    e.mem.set_u32(0x011d_f1a8, 0x011d_f300);
    set_answer(e, 0x1c, 1);
    set_answer(e, 0x1f, 1);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    base: u32,
    node: u32,
    controller: u32,
    character_controller: u32,
    package: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    // The actor and the player reach +0xd2c (the mobile objects' clean-up reads it).
    let actor = object(e, 0xd30);
    let process = object(e, 0x800);
    let player = if seed % 5 == 0 {
        actor
    } else {
        object(e, 0xd30)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor: its process, form, form id, slot 0x360 (the combat clear's first test; the combat
    // byte stays 0, so neither `Actor::StopCombat` nor the essential actor's restore runs), turret
    // byte, ragdoll controller, penetration utility, combat arrays and mover.
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    let form = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x20, form);
    e.mem.set_u32(actor + 0xc, 0x0001_2345);
    e.mem.set_u32(actor + 0xfc, 0);
    answer(e, actor, 0x360, r.pick(&[0, 1]));
    e.mem.set_u8(actor + 0x1b0, r.pick(&[0, 0, 1]) as u8);
    for at in [0xac, 0xb0, 0x12c, 0x130] {
        let held = object(e, 0x10);
        e.mem.set_u32(actor + at, r.pick(&[held, 0]));
    }
    let mover = object(e, 0x80);
    e.mem.set_u32(actor + 0x190, mover);
    answer(e, actor, 0x21c, r.pick(&[0, 1]));
    answer(e, actor, 0x214, r.pick(&[0, 4, 9, 2, 4]));
    // The process: its level, timer, furniture object, character controller and animation.
    e.mem.set_u32(process + 0x28, r.pick(&[0, 1, 2]));
    answer(
        e,
        process,
        0x1e0,
        r.pick(&[0x4000_0000, 0, 0xbf80_0000, 0x7fc0_0000]),
    );
    let furniture = e.mem.alloc(0x10);
    e.mem.set_u8(furniture + 0xe, r.pick(&[0x15, 0x14]) as u8);
    answer(e, process, 0x4d4, r.pick(&[furniture, 0]));
    let character_controller = e.mem.alloc(0x600);
    let proxy = e.mem.alloc(0x10);
    e.mem.set_u32(character_controller + 0x594, proxy);
    answer(e, process, 0x28c, r.pick(&[character_controller, 0]));
    answer(e, process, 0x1b8, r.pick(&[0x0600_0000, 0]));
    // The base form and its model node (its +0x18 vtable's slot 0x14 the path, slot 0x130 the
    // name).
    let node = object(e, 0x80);
    let vt = e.mem.u32(node);
    e.mem.set_u32(node + 0x18, vt);
    answer(e, node, 0x14, 0x0400_0000);
    answer(e, node, 0x130, 0x0400_0100);
    let base = object(e, 0x40);
    answer(e, base, 0x180, node);
    set_answer(e, BASE, base);
    // A new ragdoll controller (its start flag +0x42, its byte +0x254).
    let controller = object(e, 0x300);
    e.mem.set_u8(controller + 0x42, r.pick(&[1, 1, 0]) as u8);
    e.mem.set_u8(controller + 0x254, r.pick(&[0, 1]) as u8);
    set_answer(e, MEMORY_BLOCK, r.pick(&[controller, controller, 0]));
    let world_space = e.mem.alloc(0x80);
    set_answer(e, WORLD_SPACE, r.pick(&[world_space, 0]));
    // The IK walk: three nodes linked at +0x70, their flags at +0x60.
    let walk = [e.mem.alloc(0x80), e.mem.alloc(0x80), e.mem.alloc(0x80)];
    for (i, &at) in walk.iter().enumerate() {
        e.mem.set_u8(at + 0x60, r.pick(&[4, 0x20, 0x24, 0]) as u8);
        e.mem
            .set_u32(at + 0x70, walk.get(i + 1).copied().unwrap_or(0));
    }
    set_answer(e, WALK_FIRST, r.pick(&[walk[0], walk[1], 0]));
    // A package: its type, 3D word and byte +0xbe.
    let package = e.mem.alloc(0x100);
    e.mem.set_u8(
        package + 0x20,
        r.pick(&[0x1c, 0x1b, 0x15, 0x12, 3, 0x1a]) as u8,
    );
    e.mem.set_u32(package + 0x18, r.pick(&[0xffff_ffff, 0]));
    e.mem.set_u8(package + 0xbe, r.pick(&[0, 1]) as u8);
    // The container snapshot: three nodes ([entry, next]), each entry [count, item, health].
    let nodes = [e.mem.alloc(8), e.mem.alloc(8), e.mem.alloc(8)];
    let item = object(e, 0x40);
    answer(e, item, 0xe4, r.pick(&[1, 1, 0]));
    for (i, &at) in nodes.iter().enumerate() {
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry, r.pick(&[1, 2, 0]));
        e.mem.set_u32(entry + 4, r.pick(&[item, item, 0]));
        e.mem.set_u32(entry + 8, r.pick(&[0, 0x0500_0000]));
        e.mem.set_u32(at, r.pick(&[entry, entry, entry, 0]));
        e.mem
            .set_u32(at + 4, nodes.get(i + 1).copied().unwrap_or(0));
    }
    set_answer(e, FIRST_NODE, r.pick(&[nodes[0], nodes[0], 0]));
    // The globals: the model loader and the object the shutdown test asks.
    let loader = e.mem.alloc(0x10);
    e.mem.set_u32(0x011c_3b3c, loader);
    let shutdown = e.mem.alloc(0x10);
    e.mem.set_u32(0x011c_3f2c, shutdown);
    // The thread test's gate (above 1 for a third of the seeds).
    e.mem.set_u32(GATE_VALUE, r.pick(&[0, 2, 1]));
    // The stand-ins' answers.
    let blocks = e.mem.alloc(0x40);
    set_answer(e, CHANGES, r.pick(&[blocks, 0]));
    set_answer(e, 0x02, r.pick(&[3, 0xffff_ffff]));
    set_answer(e, LOADED_NODE, r.pick(&[node, node, 0]));
    let byte = e.mem.alloc(4);
    e.mem.set_u8(byte, r.pick(&[0, 1]) as u8);
    set_answer(e, SETTING_BYTE, byte);
    // The magic target (+0xa4): its actor values (slot 0xc) are never 0, so the actor is not hurt.
    let target = object(e, 4);
    let vt = e.mem.u32(target);
    e.mem.set_u32(actor + 0xa4, vt);
    answer(e, target, 0xc, r.pick(&[0x3f80_0000, 0x7fc0_0000]));
    set_answer(e, NEW_BLOCK, r.pick(&[blocks, blocks, 0]));
    set_answer(e, DELAY, r.pick(&[0x3fc0_0000, 0x7fc0_0000]));
    set_answer(e, SOUND_PLAYS, r.pick(&[0, 1]));
    set_answer(e, TEMPORARY, r.pick(&[0, 0, 1]));
    set_answer(e, SHUTTING_DOWN, r.pick(&[0, 0, 1]));
    set_answer(e, ACCUMULATOR, r.pick(&[blocks, 0]));
    set_answer(e, BIPED_FOUND, r.pick(&[0, 1]));
    set_answer(e, IMMOBILE, r.pick(&[1, 0]));
    set_answer(e, NAMED, r.pick(&[0, 1]));
    set_answer(
        e,
        ANGLE,
        r.pick(&[0x41f0_0000, 0xc234_0000, 0, 0x7fc0_0000]),
    );
    set_answer(e, LOOK_STARTED, r.pick(&[0, 1]));
    set_answer(e, PRIME, r.pick(&[0, 1]));
    set_answer(e, FEET_STARTED, r.pick(&[0, 1]));
    set_answer(e, FEET_DONE, r.pick(&[0, 1]));
    set_answer(e, PROXY_ENTITY, r.pick(&[0x0700_0000, 0]));
    set_answer(e, GROUP, r.pick(&[2, 0]));
    set_answer(e, CONTROLLER_VALUE, blocks);
    set_answer(e, SLASH, r.pick(&[5, 0]));
    set_answer(e, SEAM, r.pick(&[NO_ANSWER, 0, 1]));
    set_answer(e, IN_STATE, r.pick(&[0, 0, 1]));
    set_answer(e, SOURCE, r.pick(&[blocks, blocks, 0]));
    set_answer(e, FLAGS, r.pick(&[0x1_0003, 0]));
    set_answer(e, LIST_CHANGES, r.pick(&[blocks, 0]));
    set_answer(e, SCRIPT, r.pick(&[0x0600_0100, 0]));
    set_answer(e, ATTACHED, r.pick(&[0, 0x0600_0200]));
    World {
        actor,
        base,
        node,
        controller,
        character_controller,
        package,
    }
}

/// The common part of every test here, and the world every Diff runs over: the seeds first, then
/// `extra`; `words` gives the call's words (and may adjust the world for them).
trait OnWorld {
    fn on_world(self, extra: &[Input], words: fn(&mut Engine, &World, &Case) -> Vec<u32>) -> Diff;
    /// The first eight seeds only, for a one-line body whose own words make the cases.
    fn on_few(self, extra: &[Input], words: fn(&mut Engine, &World, &Case) -> Vec<u32>) -> Diff;
    /// A body with no float on its path: one control word is enough.
    fn integer_only(self) -> Diff;
}

fn on_seeds(
    diff: Diff,
    seeds: &'static [u32],
    extra: &[Input],
    words: fn(&mut Engine, &World, &Case) -> Vec<u32>,
) -> Diff {
    let mut inputs = vec![Input::Of(seeds)];
    inputs.extend_from_slice(extra);
    diff.family(&AI)
        .family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .max_calls(4000)
        .inputs(&inputs)
        .max_cases(32)
        .setup(move |e, case| {
            let w = world(e, case.word(0));
            words(e, &w, case)
        })
}

impl OnWorld for Diff {
    fn on_world(self, extra: &[Input], words: fn(&mut Engine, &World, &Case) -> Vec<u32>) -> Diff {
        on_seeds(self, &SEEDS, extra, words)
    }
    fn on_few(self, extra: &[Input], words: fn(&mut Engine, &World, &Case) -> Vec<u32>) -> Diff {
        on_seeds(self, SEEDS.split_at(8).0, extra, words)
    }
    fn integer_only(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }
}

const BYTES: [u32; 5] = [0, 4, 0x20, 0x24, 0xff];
const FLAGS_3: [u32; 3] = [0, 1, 0x100];

#[test]
fn actor_core_accessors_3d_load_and_item_count() {
    Diff::new(entry!(0x0087_d860, actor_core::second_owner_init(Ptr) -> Ptr))
        .on_few(&[], |_, w, _| vec![w.actor + 0xa8])
        .max_cases(4)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_e920, actor_core::node_flag_4(Ptr) -> bool))
        .on_few(&[Input::Of(&BYTES)], |e, w, case| {
            e.mem.set_u8(w.node + 0x60, case.word(1) as u8);
            vec![w.node]
        })
        .max_cases(10)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_e940, actor_core::node_flag_20(Ptr) -> bool))
        .on_few(&[Input::Of(&BYTES)], |e, w, case| {
            e.mem.set_u8(w.node + 0x60, case.word(1) as u8);
            vec![w.node]
        })
        .max_cases(10)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_e960,
        actor_core::set_turret_behavior(Ptr, u8)
    ))
    .on_few(&[Input::Of(&FLAGS_3)], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .max_cases(6)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_e980, actor_core::controller_proxy_word(Ptr) -> u32))
        .on_few(&[], |_, w, _| vec![w.character_controller])
        .max_cases(4)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_e9a0, actor_core::bip01_yaw_name() -> u32))
        .on_few(&[], |_, _, _| vec![])
        .max_cases(2)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_e9b0, actor_core::free_block(Ptr)))
        .on_few(&[], |_, w, _| vec![w.controller])
        .max_cases(2)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_e9d0,
        actor_core::set_controller_byte_255(Ptr, u8)
    ))
    .on_few(
        &[Input::Of(&[0, 1, 2]), Input::Of(&FLAGS_3)],
        |e, w, case| {
            e.mem.set_u8(w.controller + 0x254, case.word(1) as u8);
            vec![w.controller, case.word(2)]
        },
    )
    .max_cases(12)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_ea20, actor_core::controller_init_flag(Ptr) -> u8))
        .on_few(&[], |_, w, _| vec![w.controller])
        .max_cases(6)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_ea40,
        actor_core::set_controller_group(Ptr, u32)
    ))
    .on_few(&[Input::Of(&[7, 0xffff_ffff])], |_, w, case| {
        vec![w.controller, case.word(1)]
    })
    .max_cases(4)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_ea60,
        actor_core::set_controller_byte_224(Ptr, u8)
    ))
    .on_few(&[Input::Of(&FLAGS_3)], |_, w, case| {
        vec![w.controller, case.word(1)]
    })
    .max_cases(6)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_ea80,
        actor_core::set_controller_proxy(Ptr, Ptr)
    ))
    .on_few(&[], |_, w, _| vec![w.controller, w.character_controller])
    .max_cases(4)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_eaa0, actor_core::address_40(Ptr) -> u32))
        .on_few(&[Input::Of(&[0x0400_0000, 0xffff_fff0])], |_, _, case| {
            vec![case.word(1)]
        })
        .max_cases(4)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_eed0, actor_core::package_byte_be(Ptr) -> u8))
        .on_few(&[], |_, w, _| vec![w.package])
        .max_cases(6)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_e100,
        actor_core::set_node_flag_800000(Ptr, u8)
    ))
    .on_few(&[Input::Of(&FLAGS_3)], |_, w, case| {
        vec![w.node, case.word(1)]
    })
    .max_cases(6)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0057_5610, actor_core::item_count_in_container(Ptr, u32) -> u32))
        .on_world(&[], |_, w, _| vec![w.actor, 0x0400_0200])
        .max_cases(8)
        .integer_only()
        .run()
        .assert_same();
    // The 3D load: no node, a node with or without a process, the setting on or off; the actor is
    // never hurt (`008b7b70`), so the locomotion's reload (`008b7360`) is not reached.
    Diff::new(entry!(0x0087_e060, actor_core::load_3d(Ptr, u8) -> u32))
        .on_world(&[Input::Of(&FLAGS_3)], |_, w, case| {
            vec![w.actor, case.word(1)]
        })
        .max_cases(24)
        .integer_only()
        .run()
        .assert_same();
}

#[test]
fn actor_core_construction() {
    // The constructor and the initializer: the lists or the temporary change list (the thread
    // test's gate above 1 for some seeds) or neither, a process or none, a penetration utility or
    // none.
    Diff::new(entry!(0x0087_d4a0, actor_core::construct(Ptr, u8) -> Ptr))
        .on_world(&[Input::Of(&FLAGS_3)], |_, w, case| {
            vec![w.actor, case.word(1)]
        })
        .max_cases(24)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_d890, actor_core::init_fields(Ptr, u8)))
        .on_world(&[Input::Flag], |e, w, case| {
            e.mem.set_u32(w.actor, ACTOR_VTABLE);
            vec![w.actor, case.word(1)]
        })
        .max_cases(24)
        .run()
        .assert_same();
}

#[test]
fn actor_core_destruction() {
    // JIP's NPC perks patch off or on (its seam declining, answering 0 or 1); the form temporary or
    // not, the shutdown test, a process of each level, the accumulator, the sound handle playing,
    // the held objects there or not. The members the destructor reaches run: the lists the
    // clean-up and the magic's unload walk (`00717e50`) are empty. The exe's `Actor` vtable the
    // destructor puts in holds the actor's own stand-ins (answering 0), for the members it runs on
    // the actor after that (the interrupt package's end, the other mobile objects' clean-up).
    Diff::new(entry!(0x0087_dcb0, actor_core::destroy(Ptr)))
        .on_world(&[Input::Of(&[0, jip_patches::NPC_PERKS])], |e, w, case| {
            e.set_jip_patches(case.word(1));
            e.on_site(SiteSlot::new(Owner::Jip, 0x0087_de3f), npc_perks_seam);
            set_answer(e, FIRST_NODE, 0);
            let own = e.mem.u32(w.actor);
            for at in (0..VT_SLOTS).step_by(4) {
                let slot = e.mem.u32(own + at);
                e.mem.set_u32(ACTOR_VTABLE + at, slot);
            }
            vec![w.actor]
        })
        .integer_only()
        .run()
        .assert_same();
}

#[test]
fn actor_core_ragdoll_set_up() {
    // `replace`, `init_iks` and `unique_name`; the seeds: the biped found and the base immobile, no
    // world space, no model node, the controller not started or none, the IK walk's nodes and
    // answers, the backslash, the player, the character controller.
    Diff::new(entry!(
        0x0087_e130,
        actor_core::create_ragdoll_instance(Ptr, u32, u8, u8, u8)
    ))
    .on_world(&[Input::Flag, Input::Flag, Input::Flag], |e, w, case| {
        // No model node for a quarter of the seeds, whose controller then does not start (the exe
        // reads the node past that point).
        if case.word(0) % 4 == 0 {
            answer(e, w.base, 0x180, 0);
            e.mem.set_u8(w.controller + 0x42, 0);
        }
        vec![
            w.actor,
            0x0400_0300,
            case.word(1),
            case.word(2),
            case.word(3),
        ]
    })
    .max_cases(48)
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_package_start_and_end() {
    // Starting or leaving, created or not; the seeds: no process, the package's type, 3D word and
    // byte +0xbe, the sit state, the furniture object, the timer (NaN among them), the animation,
    // `00493bb0`'s state and the turret byte. The look-at target's clear (`009de230`) and the
    // followers' reset (`008a8f60`) do in place what their translations call (`00483710`, the
    // extra data list `005d43c0`, whose double answers +0x44 as the exe does), which the package's
    // own code does not call.
    Diff::new(entry!(
        0x0087_eac0,
        actor_core::put_on_package(Ptr, u32, u8, u8)
    ))
    .on_world(&[Input::Flag, Input::Flag], |_, w, case| {
        let package = if case.word(0) % 7 == 0 { 0 } else { w.package };
        vec![w.actor, package, case.word(1), case.word(2)]
    })
    .ignore_calls(&[0x0048_3710, 0x005d_43c0])
    .max_cases(40)
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_default_inventory() {
    // The seeds: no container, the snapshot's entries (empty ones, counts 0 to 2, an item or none,
    // whose slot 0xe4 answers or not, with health or not), a script or none and one already
    // attached, the allocation failing, the inventory changes there or not.
    Diff::new(entry!(0x0087_eef0, actor_core::add_default_inventory(Ptr)))
        .on_world(&[], |_, w, _| vec![w.actor])
        .max_cases(16)
        .integer_only()
        .run()
        .assert_same();
}
