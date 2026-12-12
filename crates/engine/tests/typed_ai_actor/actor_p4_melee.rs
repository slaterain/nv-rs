//! The differential tests of `Actor`'s melee swing and what sits beside it
//! (`engine_typed::ai::actor_melee`, `008aded0` to `008aff80`) against their translations: the
//! pickup sound, the explosion's push and its radii, the two one-store setters, the melee swing,
//! the hit caster's word, the impact record's value, the body collector's constructor and deleting
//! destructor and `Actor::GetEyeVector`.
//!
//! The world of a seed (0 to 63): an actor (its own vtable of stand-in slots answering a word
//! each, and another at its second base +0xa8 for its eye level), its process, the player (the actor itself for bit 3), a held item and its weapon form,
//! the unarmed weapon, a hit caster, the first hit's entry, the reference that was hit (an actor
//! with its own slots), an impact record with its effect's name, a decal collector's four hits
//! (none, a mismatched material, a material found by slot and one found by the part's
//! material), the explosion's record with its radii, and the exe's constants and settings. Every
//! callee that is not a member of the families named is a stand-in answering the seed's word
//! (floats as their bits in `ST0` too); the ones that fill an output point fill it from a block
//! of floats, and a few read their argument (the hit's part, the landscape test); the worn item
//! answers by its slot (the armor for 0 to 2, the clothing for the chest and hands). The AI
//! members the bodies reach (the eye level, the armor worn and the sound by editor name) run as
//! themselves. The settings' readers, the holder's address, `NiPointer`'s store, the collector's list, `_ftol2` and the two
//! float compares run as their translations on both sides.
//!
//! The seed's bits pick the branches: for the swing bit 0 a physics body was hit, bit 1 a
//! reference was hit, bit 2 the actor holds an item, bit 3 the actor is the player, bit 4 the
//! material has an impact record with an effect (the decals), bit 5 a power attack; seeds whose
//! remainder by 11 is 10 have no physics world and by 13 is 12 a ray that misses. For the
//! explosion bit 0 is a hit, bit 1 the actor's 3D, bit 2 the radii, bits 3 and 4 where the body
//! lies (inside the inner radius, in the falloff, beyond it, a radius that is not above 0) and
//! bit 5 with bits 0 and 1 the ways it ends early (no target, a target left alone, no body).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_melee, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag).
const ANSWERS: u32 = 0x0300_0000;
/// The exe's globals and settings the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const UNARMED_WEAPON: u32 = 0x011c_a278;
const PLAYER_EYE_SOURCE: u32 = 0x011e_07d0;
const ZERO_POINT: u32 = 0x011f_426c;
const SETTING_RANGE_DEFAULT: u32 = 0x011d_10d4;
const FLOAT_SETTINGS: [u32; 8] = [
    0x011d_0ec4,
    0x011d_1128,
    0x011d_0484,
    0x011d_1050,
    0x011c_f77c,
    0x011c_fb90,
    0x011c_f66c,
    0x011c_eb08,
];
const SETTING_NO_HUMANOID_EFFECT: u32 = 0x011d_f7f8;

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// Answers the tag's word (and its bits as a float in `ST0`).
fn answered<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// Fills `WORDS` words of its word `OUT` (an output point or matrix) from the tag's block, and
/// answers it.
fn fill<const TAG: u32, const OUT: usize, const WORDS: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let block = answer_of(e, TAG);
    for i in 0..WORDS {
        let word = e.mem.u32(block + 4 * i);
        e.mem.set_u32(a[OUT] + 4 * i, word);
    }
    ret(a[OUT])
}

/// Answers the word its first word points at.
fn word_of_arg(e: &mut Engine, a: &[u32]) -> Ret {
    ret(e.mem.u32(a[0]))
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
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

/// A vtable of stand-in slots answering 0.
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

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// Floats with full significands (so a step rounded at 24 or 53 bits shows), zeros of both signs,
/// small and large ones and a quiet NaN.
const FLOATS: [u32; 10] = [
    0x3f9d_70a4,
    0xc2f6_e979,
    0x3eaa_aaab,
    0,
    0x8000_0000,
    0x40c9_0fdb,
    0x7fc0_0000,
    0x4479_1eb8,
    0xbf13_74bc,
    0x3a83_126f,
];

/// `count` words of floats.
fn floats(e: &mut Engine, r: &mut Rng, count: u32) -> u32 {
    let block = e.mem.alloc(4 * count);
    for i in 0..count {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(block + 4 * i, value);
    }
    block
}

/// A float near `bits` with its low 16 significand bits drawn.
fn near(r: &mut Rng, bits: u32) -> u32 {
    bits ^ (r.next() & 0xffff)
}

/// The tags of the stand-ins whose answers the world sets.
mod tag {
    pub const CASTER: u32 = 1;
    pub const CELL: u32 = 2;
    pub const WORLD: u32 = 3;
    pub const WEAPON_TYPE: u32 = 4;
    pub const RAY: u32 = 8;
    pub const HIT: u32 = 9;
    pub const HIT_NODE: u32 = 10;
    pub const REFERENCE: u32 = 11;
    pub const BODY: u32 = 12;
    pub const FLOAT_A: u32 = 13;
    pub const FLOAT_B: u32 = 14;
    pub const WALKING: u32 = 15;
    pub const DAMAGE_SLOT: u32 = 19;
    pub const VATS: u32 = 20;
    pub const EXTRA: u32 = 21;
    pub const BODY_REF: u32 = 22;
    pub const TRANSFORM: u32 = 23;
    pub const POINT: u32 = 24;
    pub const DIFFERENCE: u32 = 25;
    pub const NEGATED: u32 = 26;
    pub const TRANSLATE: u32 = 27;
    pub const POSITION: u32 = 28;
    pub const HAS_OFFSET: u32 = 30;
    pub const MATRIX: u32 = 34;
    pub const CONTACT: u32 = 39;
    pub const WEIGHT: u32 = 40;
    pub const WORN: u32 = 41;
    pub const PART_WEIGHT: u32 = 42;
    pub const FILTER: u32 = 44;
    pub const LAYER: u32 = 45;
    pub const MATERIAL: u32 = 46;
    pub const SHAPE: u32 = 47;
    pub const SPEED: u32 = 50;
    pub const BIPED: u32 = 51;
    pub const LIST: u32 = 55;
    pub const IMPACT: u32 = 57;
    pub const EFFECT: u32 = 58;
    pub const DECAL: u32 = 62;
    pub const COUNT: u32 = 66;
    pub const ITEMS: u32 = 68;
    pub const FOUND: u32 = 73;
    pub const SCENE_OBJECT: u32 = 74;
    pub const KEEPS: u32 = 75;
    pub const BYTE: u32 = 79;
    pub const COLOR: u32 = 86;
    pub const BASE_FORM: u32 = 89;
    pub const CAST: u32 = 90;
    pub const IS_CREATURE: u32 = 91;
    pub const SCALED: u32 = 92;
    pub const SOUND: u32 = 97;
    pub const FORM_TYPE: u32 = 106;
    pub const PIECES: u32 = 107;
    pub const SHAKES: u32 = 108;
    pub const OWNER_BODY: u32 = 110;
    pub const ARMOR: u32 = 112;
    pub const TARGET: u32 = 114;
    pub const ACTIVATES: u32 = 115;
    pub const PLAYING: u32 = 117;
    pub const HANDLE: u32 = 118;
    pub const REFERENCE_3D: u32 = 119;
    pub const GUN_TYPE: u32 = 126;
    pub const NAME_SOUND: u32 = 127;
    pub const NODE: u32 = 128;
    pub const COMPOSED: u32 = 129;
    pub const COLLIDER: u32 = 130;
    pub const CONTROLLER: u32 = 131;
    pub const CHANGES: u32 = 140;
    pub const SOUND_RECORD: u32 = 141;
}

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_8000,
        0x0101_e000,
        0x0101_f000,
        0x0102_1000,
        0x0102_3000,
        0x0102_9000,
        0x0106_b000,
        0x011c_3000,
        0x011c_a000,
        0x011c_e000,
        0x011c_f000,
        0x011d_0000,
        0x011d_1000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_2000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x14 0x2c 0xcc 0xe0 0x100 0x130 0x144 0x148 0x164 0x168 0x190 0x1d0 0x1e4 0x1e8 0x1f4
        0x218 0x21c 0x224 0x22c 0x28c 0x2bc 0x360 0x38c 0x444 0x460 0x778);
    macro_rules! answered_at {
        ($($a:literal => $t:expr),* $(,)?) => { $( e.register($a, answered::<{ $t }>); )* };
    }
    answered_at!(
        0x0062_6dd0 => tag::CASTER, 0x008d_6f30 => tag::CELL, 0x0045_43c0 => tag::WORLD,
        0x0044_6390 => tag::WEAPON_TYPE, 0x0062_6d20 => 5, 0x0062_6c50 => 7,
        0x0062_6b30 => tag::RAY, 0x0080_7770 => tag::HIT, 0x004b_5820 => tag::HIT_NODE,
        0x0056_f930 => tag::REFERENCE, 0x004b_59f0 => tag::BODY, 0x0043_01b0 => 16,
        0x005f_2440 => 17, 0x0049_97b0 => tag::WALKING, 0x0066_ef20 => 18,
        0x0064_4520 => tag::FLOAT_A, 0x004b_df00 => tag::FLOAT_B, 0x0052_5430 => tag::VATS,
        0x0064_5c20 => tag::EXTRA, 0x004b_5a80 => tag::BODY_REF, 0x0046_1130 => tag::TRANSFORM,
        0x0045_bb80 => tag::TRANSLATE, 0x0043_6aa0 => tag::POSITION,
        0x0052_4d10 => tag::HAS_OFFSET, 0x004a_0c90 => 32,
        0x0052_4ac0 => 33, 0x0043_9f50 => 35, 0x004a_0c10 => 36, 0x0043_9180 => 37,
        0x0063_c8a0 => 38, 0x004b_e380 => tag::WEIGHT, 0x0041_8520 => tag::CHANGES,
        0x006b_9130 => tag::PART_WEIGHT, 0x0044_59e0 => 43, 0x0043_b4f0 => tag::FILTER,
        0x0043_b4d0 => tag::LAYER, 0x0045_7880 => tag::MATERIAL, 0x004a_e6a0 => tag::SHAPE,
        0x0062_05a0 => tag::MATERIAL, 0x004b_4ea0 => tag::SPEED, 0x0062_4070 => tag::BIPED,
        0x004a_3e00 => 52, 0x0055_33c0 => 53, 0x0081_f1e0 => 54, 0x005d_43c0 => tag::LIST,
        0x005a_c750 => 56, 0x0052_2ba0 => tag::IMPACT, 0x0067_33e0 => tag::EFFECT,
        0x004a_40c0 => tag::FLOAT_A, 0x004a_40a0 => tag::FLOAT_B, 0x0047_6b70 => tag::FLOAT_A,
        0x0062_2a70 => tag::DECAL, 0x0062_33c0 => 63, 0x004a_1a10 => 64, 0x0062_31a0 => 65,
        0x0062_3090 => 67, 0x004a_4240 => tag::FLOAT_B, 0x0040_6cc0 => tag::FLOAT_A,
        0x0045_7620 => tag::FOUND, 0x00c7_fa90 => tag::SCENE_OBJECT, 0x004a_1060 => tag::KEEPS,
        0x0045_19d0 => 76, 0x004a_37b0 => 77, 0x0062_1b00 => tag::FLOAT_B,
        0x004a_4140 => tag::BYTE, 0x004a_4180 => tag::BYTE, 0x004a_4100 => tag::BYTE,
        0x004a_41c0 => tag::FLOAT_A, 0x004a_41e0 => tag::BYTE, 0x004a_40e0 => tag::FLOAT_B,
        0x009a_9350 => tag::FLOAT_A, 0x004a_4220 => tag::COLOR, 0x004a_3fe0 => 87,
        0x00cb_9900 => 88, 0x0041_81e0 => tag::BASE_FORM, 0x00ec_43fb => tag::CAST,
        0x005f_bf20 => tag::IS_CREATURE, 0x0045_78c0 => 93, 0x0050_8100 => tag::FLOAT_B,
        0x0068_90b0 => 95, 0x0041_a250 => 96, 0x0068_a810 => tag::SOUND,
        0x0068_a830 => tag::SOUND, 0x0051_1840 => 99, 0x0045_3a70 => 100,
        0x00ad_7480 => tag::HANDLE, 0x0041_8900 => 102, 0x0048_3710 => 103, 0x00ad_8b60 => 104,
        0x00ad_8830 => 105, 0x0040_1170 => tag::FORM_TYPE, 0x0051_7670 => tag::PIECES,
        0x0047_7ba0 => tag::SHAKES, 0x0096_3eb0 => 109, 0x004b_5950 => tag::OWNER_BODY,
        0x0083_7520 => 111, 0x0046_16c0 => tag::SOUND_RECORD, 0x0051_4410 => tag::BYTE,
        0x0070_3350 => tag::TARGET, 0x0062_dee0 => tag::ACTIVATES, 0x00ad_7550 => tag::HANDLE,
        0x00ad_8930 => tag::PLAYING, 0x00ad_73b0 => tag::HANDLE, 0x00ad_8f20 => 138,
        0x00ad_89e0 => 139,
        0x0043_fcd0 => tag::REFERENCE_3D, 0x0064_66e0 => tag::FLOAT_A, 0x00cb_9650 => 121,
        0x00c6_a350 => 122, 0x0043_d410 => 123, 0x00a5_9c60 => 124, 0x0062_b660 => 125,
        0x0047_9430 => tag::GUN_TYPE, 0x009a_cce0 => tag::NAME_SOUND, 0x004a_ae30 => tag::NODE,
        0x0064_47f0 => tag::FLOAT_B, 0x0064_63e0 => tag::FLOAT_A, 0x0047_6a80 => 132,
        0x004b_4880 => 133, 0x004b_5260 => tag::COLLIDER, 0x006f_a820 => 134,
        0x0062_40d0 => 135, 0x0083_7550 => 136, 0x0070_c440 => tag::CONTROLLER,
        0x0062_d470 => 137,
    );
    e.register(0x0052_4c40, fill::<{ tag::POINT }, 1, 3>);
    e.register(0x0043_9ef0, fill::<{ tag::DIFFERENCE }, 1, 3>);
    e.register(0x004a_0bd0, fill::<{ tag::NEGATED }, 1, 3>);
    e.register(0x0045_bb20, fill::<{ tag::POINT }, 1, 3>);
    e.register(0x004a_3760, fill::<{ tag::SCALED }, 0, 3>);
    e.register(0x0070_c410, fill::<{ tag::POINT }, 1, 3>);
    e.register(0x0043_f8d0, fill::<{ tag::MATRIX }, 1, 9>);
    e.register(0x0062_c250, fill::<{ tag::COMPOSED }, 1, 13>);
    e.register(0x0045_8620, fill::<{ tag::CONTACT }, 0, 3>);
    // The landscape test reads the stored key, the hit's part is the node's first word, and the
    // key is the decal object's word +4.
    e.register(0x004a_3a20, word_of_arg);
    e.register(0x004a_3a40, word_of_arg);
    e.register(0x0043_b540, |e, a| ret(e.mem.u32(a[0] + 4)));
    // The hands' damage into its slot, the collector's count (its list at +8, the count +4) and
    // the collector's hit `index`.
    e.register(0x0064_6310, |e, a| {
        let damage = answer_of(e, tag::DAMAGE_SLOT);
        e.mem.set_u32(a[2], damage);
        ret(0)
    });
    e.register(0x0062_d350, |e, a| {
        let count = answer_of(e, tag::COUNT);
        e.mem.set_u32(a[0] + 0xc, count);
        ret(a[0])
    });
    e.register(0x0062_e150, |e, a| {
        ret(answer_of(e, tag::ITEMS) + 0x10 * a[1])
    });
    // The worn item of a slot: the armor for the slots 0 to 2, the clothing for the others.
    e.register(0x004c_8c10, |e, a| {
        ret(answer_of(e, if a[1] <= 2 { tag::ARMOR } else { tag::WORN }))
    });
}

/// What the tests hand the functions.
struct World {
    actor: u32,
    caster: u32,
    radii: u32,
    impact: u32,
    item: u32,
    record: u32,
    eye: u32,
    block: u32,
}

fn bit(seed: u32, n: u32) -> bool {
    seed >> n & 1 != 0
}

fn set_float_f64(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u64(at, value.to_bits());
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed + 1).wrapping_mul(0x2545_f491));
    // The exe's constants.
    set_float_f64(e, 0x0101_1590, 2.0);
    set_float_f64(e, 0x0101_2060, 0.0);
    e.mem.set_u32(0x0101_6410, 100.0f32.to_bits());
    e.mem.set_u32(0x0101_6248, 0.5f32.to_bits());
    e.mem.set_u32(0x0101_8bfc, 0.75f32.to_bits());
    set_float_f64(e, 0x0101_8c00, 2.5);
    e.mem.set_u32(0x0101_e2bc, 0.1f32.to_bits());
    set_float_f64(e, 0x0101_e568, 255.0);
    e.mem.set_u32(0x0101_e570, 4.0f32.to_bits());
    set_float_f64(e, 0x0101_ffa0, 0.1);
    set_float_f64(e, 0x0102_1928, 3.0);
    e.mem.set_u32(0x0102_36e0, 1.5f32.to_bits());
    e.mem.set_u32(0x0102_918c, 0.25f32.to_bits());
    set_float_f64(e, 0x0106_b9e8, 0.9);
    // The settings (each value at +4).
    e.mem.set_u32(
        SETTING_RANGE_DEFAULT + 4,
        r.pick(&[150, 0xffff_fffd, 0x0100_0001]),
    );
    for setting in FLOAT_SETTINGS {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(setting + 4, value);
    }
    e.mem
        .set_u8(SETTING_NO_HUMANOID_EFFECT + 4, r.pick(&[0, 1]) as u8);
    let zero = floats(e, &mut r, 3);
    for i in 0..3 {
        let word = e.mem.u32(zero + 4 * i);
        e.mem.set_u32(ZERO_POINT + 4 * i, word);
    }

    // The actor, its process and the player.
    let actor = object(e, 0x200);
    let process = object(e, 0x800);
    e.mem.set_u32(actor + 0x68, process);
    let second_base = vtable(e);
    e.mem.set_u32(actor + 0xa8, second_base);
    e.mem.set_u32(actor + 0x24, r.pick(&FLOATS));
    let player = if bit(seed, 3) {
        actor
    } else {
        object(e, 0x200)
    };
    e.mem.set_u32(PLAYER, player);
    let tes = e.mem.alloc(0x10);
    e.mem.set_u32(TES, tes);
    let node = e.mem.alloc(0x10);
    answer(e, actor, 0x1d0, if bit(seed, 1) { node } else { 0 });
    answer(e, actor, 0x1e4, r.pick(&[0x0600_0000, 0]));
    answer(e, actor, 0x1e8, r.pick(&[0, 2]));
    answer(e, actor, 0x218, r.pick(&[0, 1]));
    answer(e, actor, 0x21c, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x2bc, r.pick(&FLOATS));
    answer(e, actor, 0x360, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x444, r.pick(&[12, 0xffff_fff0, 0x0100_0001]));
    answer(e, actor, 0x168, r.pick(&[actor, 0]));
    // The held item and the weapon forms (the word +0x15c is the bound weapon).
    let form = e.mem.alloc(0x200);
    e.mem.set_u32(form + 0x15c, r.pick(&[0, 0x77]));
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + 8, form);
    answer(e, process, 0x148, if bit(seed, 2) { item } else { 0 });
    let unarmed = e.mem.alloc(0x200);
    e.mem.set_u32(unarmed + 0x15c, 0x55);
    e.mem
        .set_u32(UNARMED_WEAPON, if seed % 3 == 2 { 0 } else { unarmed });
    answer(e, process, 0x190, r.pick(&[node, 0]));
    answer(e, process, 0x460, r.pick(&[1, 3]));
    let controller = e.mem.alloc(4);
    e.mem.set_u32(controller, 0x4c);
    answer(e, process, 0x28c, r.pick(&[controller, 0]));
    set_answer(e, tag::CONTROLLER, controller);
    // The eye's source, and the eye's position and direction for `Actor::GetEyeVector`.
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(PLAYER_EYE_SOURCE, r.pick(&[source, 0]));
    let eye = e.mem.alloc(0x20);
    for at in (0..0x20).step_by(4) {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(eye + at, value);
    }

    // The world, the hit caster and the first hit (its collidable +0x48, its shape key +0x4c).
    let cell = e.mem.alloc(0x10);
    let havok_world = e.mem.alloc(0x40);
    e.mem.set_u32(havok_world + 0x20, r.pick(&[0x0400_0008, 0]));
    let in_world = seed % 11 != 10;
    set_answer(e, tag::CELL, if in_world { cell } else { 0 });
    set_answer(e, tag::WORLD, havok_world);
    let caster = e.mem.alloc(0x400);
    e.mem.set_u32(caster + 0x3a8, r.pick(&[0x4c, 0]));
    set_answer(e, tag::CASTER, r.pick(&[caster, caster, caster, 0]));
    set_answer(e, tag::RAY, u32::from(seed % 13 != 12));
    let hit = e.mem.alloc(0x60);
    e.mem.set_u32(hit + 0x48, 0x0500_0000);
    e.mem.set_u32(hit + 0x4c, r.pick(&[0xffff_ffff, 2]));
    set_answer(e, tag::HIT, hit);
    set_answer(e, tag::WEAPON_TYPE, r.pick(&[0, 1, 2, 5]));

    // The reference that was hit (an actor of its own, with the process).
    let hit_ref = object(e, 0x200);
    e.mem.set_u32(hit_ref + 0x68, process);
    e.mem.set_u32(hit_ref + 0x20, r.pick(&[form, 0]));
    answer(e, hit_ref, 0x100, r.pick(&[1, 1, 0]));
    answer(e, hit_ref, 0x1d0, r.pick(&[node, 0]));
    answer(e, hit_ref, 0x21c, u32::from(bit(seed, 4)));
    answer(e, hit_ref, 0x224, r.pick(&[1, 0]));
    answer(e, hit_ref, 0x22c, r.pick(&[0, 0, 1]));
    set_answer(e, tag::HIT_NODE, if bit(seed, 1) { node } else { 0 });
    set_answer(e, tag::REFERENCE, hit_ref);
    let body = e.mem.alloc(0x10);
    set_answer(e, tag::BODY, if bit(seed, 0) { body } else { 0 });
    set_answer(e, tag::BODY_REF, r.pick(&[body, body, 0]));
    set_answer(e, tag::OWNER_BODY, r.pick(&[body, 0]));
    set_answer(
        e,
        tag::LAYER,
        if bit(seed, 0) {
            r.pick(&[0x11, 8])
        } else {
            0x1e
        },
    );
    set_answer(e, tag::ARMOR, if bit(seed, 5) { item } else { 0 });
    set_answer(e, tag::TARGET, r.pick(&[hit_ref, hit_ref, actor]));
    set_answer(e, tag::ACTIVATES, r.pick(&[1, 1, 0]));
    set_answer(e, tag::LIST, r.pick(&[cell, cell, 0]));

    // The damage's answers.
    for t in [
        tag::FLOAT_A,
        tag::FLOAT_B,
        tag::WEIGHT,
        tag::PART_WEIGHT,
        tag::SPEED,
    ] {
        let value = r.pick(&FLOATS);
        set_answer(e, t, value);
    }
    answer(e, actor + 0xa8, 0x2c, r.pick(&FLOATS));
    set_answer(e, tag::DAMAGE_SLOT, r.pick(&FLOATS));
    set_answer(e, tag::WALKING, r.pick(&[0, 0, 1]));
    set_answer(e, tag::VATS, r.pick(&[0, 1]));
    set_answer(e, tag::EXTRA, r.pick(&[0x0003_0005, 0, 0xffff]));
    set_answer(e, tag::WORN, r.pick(&[item, 0]));
    set_answer(e, tag::BIPED, r.pick(&[0, 1]));
    set_answer(e, tag::PIECES, r.pick(&[3, 4, 0xffff_ffff]));
    set_answer(e, tag::SHAKES, r.pick(&[0, 1]));
    set_answer(e, tag::FORM_TYPE, r.pick(&[0x28, 0x2f, 1]));
    set_answer(e, tag::GUN_TYPE, r.pick(&[0, 2, 3, 5]));
    set_answer(e, tag::HAS_OFFSET, r.pick(&[0, 1]));
    set_answer(e, tag::PLAYING, r.pick(&[0, 1]));
    set_answer(e, tag::BYTE, r.pick(&[0, 1, 0x1ff]));
    set_answer(e, tag::COLOR, r.pick(&[0x00ff_8001, 0x1234_5678, 0]));
    // The points, the matrix and the transform the stand-ins fill from.
    for t in [
        tag::POINT,
        tag::NEGATED,
        tag::TRANSLATE,
        tag::POSITION,
        tag::SCALED,
        tag::CONTACT,
        tag::MATRIX,
        tag::COMPOSED,
    ] {
        let block = floats(e, &mut r, 13);
        set_answer(e, t, block);
    }
    let block = e.mem.alloc(0x40);
    set_answer(e, tag::TRANSFORM, block);
    let block = e.mem.alloc(0x10);
    set_answer(e, tag::FILTER, block);
    let block = e.mem.alloc(0x10);
    set_answer(e, tag::HANDLE, block);
    set_answer(e, tag::NODE, node);
    set_answer(e, tag::COLLIDER, r.pick(&[body, 0]));

    // The material: a shape whose sub-shape answers it by key, or the shape's own.
    let material = r.pick(&[3, 0x24]);
    set_answer(e, tag::MATERIAL, material);
    let shape = object(e, 0x10);
    let sub = object(e, 0x10);
    answer(e, shape, 0xcc, r.pick(&[sub, 0]));
    answer(e, sub, 0xe0, material);
    set_answer(e, tag::SHAPE, r.pick(&[shape, shape, 0]));

    // The impact record: its effect's name object (+0x18, slot 0x14), its effect and its sounds.
    let impact = e.mem.alloc(0x80);
    let names = vtable(e);
    e.mem.set_u32(impact + 0x18, names);
    let name = e.mem.alloc(4);
    e.mem.set_u8(name, r.pick(&[b'a'.into(), 0]) as u8);
    e.mem
        .set_u32(names + VT_SLOTS + 0x14, r.pick(&[name, name, 0]));
    let decals = bit(seed, 4);
    set_answer(
        e,
        tag::IMPACT,
        if decals { impact } else { r.pick(&[impact, 0]) },
    );
    set_answer(e, tag::EFFECT, if decals { 0x0700_0000 } else { 0 });
    set_answer(e, tag::SOUND, r.pick(&[0x0500_0010, 0]));
    let block = e.mem.alloc(0x10);
    set_answer(e, tag::DECAL, block);

    // The collector's four hits: no object; a part whose sub-shape has no material (0x24 stays);
    // the material by key from the part's sub-shape; the part's own material (key -1).
    let items = e.mem.alloc(0x40);
    set_answer(e, tag::ITEMS, items);
    set_answer(e, tag::COUNT, 4);
    let part_without = object(e, 0x10);
    let part_with = object(e, 0x10);
    answer(e, part_with, 0xcc, sub);
    let rows = [
        (0, 2u32),
        (part_without, 2),
        (part_with, 2),
        (part_with, 0xffff_ffff),
    ];
    for (i, (part, key)) in (0u32..).zip(rows) {
        let row = items + 0x10 * i;
        if part == 0 {
            continue;
        }
        let node = e.mem.alloc(4);
        e.mem.set_u32(node, part);
        let decal_object = e.mem.alloc(8);
        e.mem.set_u32(decal_object, node);
        e.mem.set_u32(decal_object + 4, r.pick(&[1, 2]));
        e.mem.set_u32(row + 8, decal_object);
        e.mem.set_u32(row + 0xc, key);
    }
    let found = e.mem.alloc(0x20);
    e.mem.set_u32(found + 0x18, r.pick(&[0, node]));
    set_answer(e, tag::FOUND, r.pick(&[found, 0]));
    set_answer(e, tag::SCENE_OBJECT, node);
    set_answer(e, tag::KEEPS, r.pick(&[1, 0]));
    let base_form = e.mem.alloc(0x10);
    set_answer(e, tag::BASE_FORM, base_form);
    let creature = e.mem.alloc(0x10);
    set_answer(e, tag::CAST, r.pick(&[creature, 0]));
    set_answer(e, tag::IS_CREATURE, r.pick(&[0, 1]));
    let sound = object(e, 0x10);
    answer(e, sound, 0x130, 0x0108_4dd4);
    set_answer(e, tag::NAME_SOUND, r.pick(&[sound, 0]));

    // The explosion's record: target +4, source +8, strength +0x14, radii +0x30, points +0x38 and
    // +0x44; the radii's floats +0x1a8 and +0x1b8 and the offset the subtraction fills.
    let record = e.mem.alloc(0x50);
    for at in [0x38, 0x3c, 0x40, 0x44, 0x48, 0x4c] {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(record + at, value);
    }
    e.mem.set_u32(record + 0x14, r.pick(&FLOATS));
    let source = object(e, 0x10);
    answer(e, source, 0x224, u32::from(bit(seed, 0)));
    e.mem.set_u32(
        record + 8,
        if bit(seed, 0) {
            source
        } else {
            r.pick(&[source, 0])
        },
    );
    let target = object(e, 0x10);
    let ends = if bit(seed, 5) { seed & 3 } else { 3 };
    e.mem
        .set_u32(record + 4, if ends == 0 { 0 } else { target });
    answer(
        e,
        target,
        0x21c,
        u32::from(ends != 2 || r.pick(&[0, 1]) != 0),
    );
    answer(e, target, 0x38c, u32::from(ends != 1));
    set_answer(e, tag::REFERENCE_3D, if ends == 2 { 0 } else { body });
    let radii = e.mem.alloc(0x1c0);
    e.mem
        .set_u32(record + 0x30, if bit(seed, 2) { radii } else { 0 });
    e.mem.set_u32(radii + 0x1a8, r.pick(&FLOATS));
    let region = seed >> 3 & 3;
    let inner = match region {
        3 => r.pick(&[0, 0xbf80_0000, 0x7fc0_0000]),
        _ => near(&mut r, 0x3fc0_0000),
    };
    e.mem.set_u32(radii + 0x1b8, inner);
    let (x, y) = match region {
        0 => (0x3f00_0000, 0x3e99_999a),
        1 => (0x3f99_999a, 0x3f8c_cccd),
        _ => (0x4040_0000, 0x3f80_0000),
    };
    let difference = e.mem.alloc(0x10);
    let x = near(&mut r, x);
    let y = near(&mut r, y);
    e.mem.set_u32(difference, x);
    e.mem.set_u32(difference + 4, y);
    e.mem.set_u32(difference + 8, r.pick(&FLOATS));
    set_answer(e, tag::DIFFERENCE, difference);

    // The container changes, the sound record by editor name (its form id +0xc) and the actor's
    // position the sound is placed at.
    set_answer(e, tag::CHANGES, 0x0700_0010);
    let sound_record = e.mem.alloc(0x10);
    e.mem.set_u32(sound_record + 0xc, 0x0005_0010);
    set_answer(e, tag::SOUND_RECORD, r.pick(&[sound_record, 0]));
    let position = floats(e, &mut r, 3);
    answer(e, actor, 0x1f4, position);

    let block = e.mem.alloc(0x20);
    World {
        actor,
        caster,
        radii,
        impact,
        item,
        record,
        eye,
        block,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins, or translations that
/// run on both sides), with those the AI family's own callees (`008a5340`, `008acff0`,
/// `008adcf0`) reach.
const BY_ADDRESS: &[u32] = &[
    0x0040_3e20,
    0x0040_4010,
    0x0040_8d60,
    0x0040_ebd0,
    0x0041_3f40,
    0x0041_81e0,
    0x0041_8520,
    0x0041_8900,
    0x0041_a250,
    0x0043_01b0,
    0x0043_6aa0,
    0x0043_9180,
    0x0043_9ef0,
    0x0043_b4d0,
    0x0043_b4f0,
    0x0043_b540,
    0x0043_d410,
    0x0043_d4d0,
    0x0043_f8d0,
    0x0043_fcd0,
    0x0045_3a70,
    0x0045_43c0,
    0x0045_bb20,
    0x0045_bb80,
    0x0046_0140,
    0x0047_6a80,
    0x0048_3710,
    0x0049_97b0,
    0x004a_0bd0,
    0x004a_0c10,
    0x004a_3760,
    0x004a_3e00,
    0x004b_4880,
    0x0052_5430,
    0x0056_f930,
    0x005f_2440,
    0x0062_4070,
    0x0062_c250,
    0x0063_c8a0,
    0x0067_33e0,
    0x006b_9130,
    0x006f_a820,
    0x008c_71b0,
    0x008d_6f30,
    0x00a5_9c60,
    0x00c7_fa90,
    0x00ec_43fb,
    0x00ec_62c0,
];

/// What the AI family's typed bodies do in place: `MobileObject::GetLooking` reads the angle
/// (`00430830`) itself.
const IN_PLACE: &[u32] = &[0x0043_0830];

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

/// The common part of every Diff here (its `seeds` those whose worlds take the function's
/// different paths): the world of each of `seeds`, the further inputs `extra`,
/// and the call's words from `words`, which may change the world first.
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .inputs(&inputs)
            .max_cases(128)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            })
    }
}

/// The radii's floats: a quiet NaN, a negative zero and two ordinary ones. (No signalling NaN: the
/// translations return it unquieted where the exe's `FLD` quiets it.)
const RADII: [u32; 4] = [0x7fc0_0000, 0x8000_0000, 0x3fc0_0000, 0xc2f6_e979];

#[test]
fn actor_p4_melee_getters_and_setters() {
    Diff::new(entry!(0x008a_e480, actor_melee::radius_1a8(Ptr) -> f32))
        .on_world(&[0], &[Input::Of(&RADII)], |e, w, case| {
            e.mem.set_u32(w.radii + 0x1a8, case.word(1));
            vec![w.radii]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_e4a0, actor_melee::radius_1b8(Ptr) -> f32))
        .on_world(&[0], &[Input::Of(&RADII)], |e, w, case| {
            e.mem.set_u32(w.radii + 0x1b8, case.word(1));
            vec![w.radii]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_e620,
        actor_melee::set_template_base(Ptr, u32)
    ))
    .on_world(&[0], &[Input::Of(&[0, 0x1234_5678])], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_e640,
        actor_melee::set_force_update_quest(Ptr, u8)
    ))
    .on_world(&[0], &[Input::Of(&[0, 1, 0x1ff])], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_fef0, actor_melee::word_3a8(Ptr) -> u32))
        .on_world(&[0, 1], &[], |_, w, _| vec![w.caster])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_ff10, actor_melee::impact_value_54(Ptr) -> f64))
        .on_world(&[0], &[], |_, w, _| vec![w.impact])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_ff30, actor_melee::collector_new(Ptr) -> Ptr))
        .on_world(&[0, 8], &[], |_, w, _| vec![w.block])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_ff50, actor_melee::collector_delete(Ptr, u32) -> Ptr))
        .on_world(&[0, 8], &[Input::Of(&[0, 1, 2, 3])], |_, w, case| {
            vec![w.block, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p4_melee_pickup_sound_and_eye_vector() {
    Diff::new(entry!(
        0x008a_ded0,
        actor_melee::play_pickup_sound(Ptr, Ptr, u8, u8)
    ))
    .on_world(
        &[0, 1, 2, 15, 22, 25, 62],
        &[Input::Of(&[0, 1, 2, 3, 4])],
        |_, w, case| {
            let shape = case.word(1);
            let item = if shape == 4 { 0 } else { w.item };
            vec![w.actor, item, shape & 1, shape >> 1 & 1]
        },
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_ff80,
        actor_melee::eye_vector(Ptr, Ptr, Ptr, u8)
    ))
    .on_world(&[0, 8, 44], &[Input::Of(&[0, 1])], |_, w, case| {
        vec![w.actor, w.eye, w.eye + 0x10, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p4_melee_explosion_push() {
    Diff::new(entry!(0x008a_e000, actor_melee::explosion_push(Ptr, Ptr)))
        .on_world(&[0, 2, 5, 13, 30, 32, 33, 34], &[], |_, w, _| {
            vec![w.actor, w.record]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p4_melee_swing() {
    Diff::new(entry!(0x008a_e660, actor_melee::melee_swing(Ptr, u8) -> bool))
        .on_world(
            &[
                2, 3, 5, 6, 8, 9, 10, 11, 14, 15, 17, 18, 19, 23, 25, 28, 29, 30, 33, 45, 47, 48,
                55,
            ],
            &[],
            |_, w, case| vec![w.actor, case.word(0) >> 5 & 1],
        )
        .run()
        .assert_same();
}
