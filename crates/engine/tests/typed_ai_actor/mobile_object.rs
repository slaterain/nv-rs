//! The differential tests of `MobileObject`'s functions from its constructor to the dialogue
//! change (`0092eb50` to `00933890`, batch ai-047's first half, `engine_typed::ai::mobile_object`)
//! against their translations, in one world built from a word of variant bits.
//!
//! The world: the mobile object (its own vtable of stand-in slots answering a word each; its form
//! flags and id, base form, angles, position, parent cell, loaded data with a 3D, process, talking
//! activator, speech bytes, word +0x108 and ragdoll), its process (a vtable of stand-ins: the
//! controller, the current package, the target, the dialogue objects; its level), the character
//! controller (its proxy, state manager and state, flag words), the controller's state object, the
//! Havok world, two cells, the player (the object itself, another one with a process, or none),
//! the process lists' array (both levels: the object itself, an actor, a projectile, an explosion
//! and magic projectiles), and the globals the code reads (the data handler, the save and load
//! games, `TES`, the audio manager, the exterior world, the float settings, the looking bounds, the
//! chase amount, the no-water height, the half hour, the input defaults, the bound extra data name).
//!
//! What stands in: every callee outside the AI family the code calls by address, answering a word
//! of the world (a float in ST0 where it answers one); the AI family's run as themselves (an
//! actor's magic target with an empty list, the ragdoll's init flag, the base form's creature flag,
//! the form map empty); the sound makers fill the handle they are given, the level read
//! writes the saved byte, `__RTDynamicCast` answers the object when its vtable's kind word names
//! the class. The families whose typed calls here have no calls of their own (the leaves, the
//! process array, the empty test, the AI queries, the forms' save words, the animation pointer)
//! run as themselves; the others go by address to their translations (the dispatch family's lock,
//! array, 3D and small words; the extra data family's sound handles and small words; the game
//! update family's readers and Havok world; the point difference) or to stand-ins (`operator new`
//! and `delete`, the cast, the cell load test, the package start location, the 3D load, the form id
//! save, the controller's velocity, the extra data lookup).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_typed::ai::{mobile_object, AI};
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::animation::ANIMATION;
use engine_typed::draw::DRAW;
use engine_typed::forms::FORMS;
use engine_typed::process::PROCESS;

/// Where the stand-in slots are registered (`VT_FN + slot`), and how far past its vtable an
/// object's answers sit.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The vtable word naming the classes `__RTDynamicCast` finds (bits of [`KIND_ACTOR`] and so on).
const KIND: u32 = 0x7fc;
const KIND_ACTOR: u32 = 1;
const KIND_MAGIC_PROJECTILE: u32 = 2;
const KIND_MAGIC_CASTER: u32 = 4;
const KIND_MAGIC_CASTER_FORM: u32 = 8;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;

/// The variant bits: a process (and its level), a controller, loaded data with a 3D, an actor, the
/// stand-ins' tests answering yes, the player being the object or missing, form flags 0x20, 0x800
/// and 0x4000, the word +0x108 at 2, a Havok world the controller doesn't hold, a failed `operator
/// new`, a dialogue package, the reference's flag test (`00574900`) answering yes.
const HAS_PROCESS: u32 = 1;
const LEVEL_1: u32 = 2;
const LEVEL_2: u32 = 4;
const LEVEL_3: u32 = 6;
const CONTROLLER: u32 = 8;
const LOADED: u32 = 0x10;
const ACTOR: u32 = 0x20;
const YES: u32 = 0x40;
const PLAYER_ITSELF: u32 = 0x80;
const DISABLED: u32 = 0x100;
const KNOCKED_DOWN: u32 = 0x200;
const NEW_WORLD: u32 = 0x400;
const NO_MEMORY: u32 = 0x800;
const TALKING: u32 = 0x1000;
const NO_PLAYER: u32 = 0x2000;
const FLAG_TEST: u32 = 0x4000;

/// The answer tags.
const T_YES: u32 = 0;
const T_ARRAY: u32 = 1;
const T_EXTRA_LIST: u32 = 2;
const T_VALUE: u32 = 3;
const T_SCALE: u32 = 4;
const T_HEIGHT: u32 = 5;
const T_STATE: u32 = 6;
const T_TES_HEIGHT: u32 = 7;
const T_OLD_WORLD: u32 = 8;
const T_CELL_HEIGHT: u32 = 9;
const T_HELD: u32 = 10;
const T_FILTER: u32 = 11;
const T_LOOKUP: u32 = 12;
const T_WORLD_SPACE: u32 = 14;
const T_NEW: u32 = 15;
const T_PROCESS_VT: u32 = 16;
const T_DESIRED: u32 = 17;
const T_SAVED_LEVEL: u32 = 18;
const T_SIZE: u32 = 19;
const T_HOURS: u32 = 20;
const T_SOUND: u32 = 21;
const T_MODEL: u32 = 22;
const T_DELETED: u32 = 23;
const T_EXTRA: u32 = 24;
const T_SOUND_ID: u32 = 25;
/// An `f64`: two words.
const T_ANGLE: u32 = 26;
const T_FLAG_TEST: u32 = 28;

/// The globals.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const AUDIO: u32 = 0x011f_6d98;
const EXTERIOR_WORLD: u32 = 0x011c_a0d8;
const SCALE_SETTING: u32 = 0x011d_0274;
const STATE_5_SETTING: u32 = 0x011d_13a4;
const CHASE_AMOUNT: u32 = 0x0101_e2bc;
const NO_WATER: u32 = 0x0102_41b0;
const HALF: u32 = 0x0101_1588;
const INPUT_DEFAULTS: u32 = 0x011f_426c;
const BOUND_NAME: u32 = 0x0120_31e4;
const LOOK_UPPER: u32 = 0x0108_a7f8;
const LOOK_LOWER: u32 = 0x0108_a7f0;
const LOOK_LOWEST: u32 = 0x0108_a7ec;
const LOOK_SETTING: u32 = 0x011c_d8cc;
const LOOK_FACTOR: u32 = 0x0102_3128;

const PAGES: [u32; 18] = [
    0x0101_1000,
    0x0101_e000,
    0x0102_3000,
    0x0102_4000,
    0x0108_a000,
    0x011c_3000,
    0x011c_5000,
    0x011c_a000,
    0x011c_d000,
    0x011d_0000,
    0x011d_1000,
    0x011d_d000,
    0x011d_e000,
    0x011e_0000,
    0x011f_1000,
    0x011f_4000,
    0x011f_6000,
    0x0120_3000,
];

/// The typed calls into families not named here: by address, to their translations or doubles.
const BY_ADDRESS: [u32; 30] = [
    0x0040_fbf0,
    0x0040_fba0,
    0x0096_8670,
    0x0043_fcd0,
    0x004f_8960,
    0x0043_6aa0,
    0x0048_3710,
    0x0045_34f0,
    0x0069_3d50,
    0x0041_81e0,
    0x0041_8900,
    0x0041_a250,
    0x0042_26e0,
    0x0042_ce10,
    0x0042_e130,
    0x0042_ede0,
    0x0043_0830,
    0x0040_3e20,
    0x0040_77c0,
    0x0045_3a70,
    0x0045_43c0,
    0x0045_11e0,
    0x0056_ae10,
    0x0056_b2d0,
    0x0040_1000,
    0x00ec_43fb,
    0x0086_5df0,
    0x0040_1030,
    0x0066_ca00,
    0x00a5_bdd0,
];
/// Typed calls the extra data family makes (its talking actor's removal) and the point
/// difference.
const BY_ADDRESS_BELOW: [u32; 2] = [0x0041_0140, 0x0043_9ef0];

/// Callees that answer nothing.
const NOTHING: [u32; 50] = [
    0x0066_ca00,
    0x0086_5df0,
    0x0055_a2f0,
    0x0055_a430,
    0x0096_f400,
    0x0057_6760,
    0x0096_d470,
    0x0096_d450,
    0x009c_4c80,
    0x009b_28a0,
    0x0052_4d70,
    0x00c6_d4b0,
    0x0057_5bb0,
    0x0057_b1d0,
    0x00c6_ffc0,
    0x00c7_0c90,
    0x008e_56b0,
    0x00c6_9ee0,
    0x0088_b0a0,
    0x0056_20e0,
    0x008e_4e50,
    0x00c6_d7a0,
    0x0070_c440,
    0x00c6_6300,
    0x00c6_b540,
    0x00c6_9f50,
    0x00c7_d810,
    0x00c7_c150,
    0x0062_9670,
    0x00b6_b910,
    0x00c7_08a0,
    0x0086_5e50,
    0x0056_2230,
    0x0056_27c0,
    0x0056_29a0,
    0x0055_e940,
    0x0055_ec40,
    0x0055_f5f0,
    0x0055_f780,
    0x0055_f240,
    0x0057_1b50,
    0x0085_79b0,
    0x00ad_8b60,
    0x00ad_8f20,
    0x00ad_8830,
    0x00ad_89e0,
    0x0049_02f0,
    0x0056_4930,
    0x0057_5770,
    0x0041_0140,
];
/// Callees whose answer is the world's yes or no.
const YES_OR_NO: [u32; 3] = [0x0055_f5b0, 0x005c_0860, 0x0045_11e0];
/// The process classes' constructors (high, middle high, middle low, low).
const PROCESS_CONSTRUCTORS: [u32; 4] = [0x008d_7510, 0x0091_3fe0, 0x0092_c950, 0x0090_6dc0];
/// The RTTI descriptors the casts name.
const TYPE_ACTOR: u32 = 0x0118_46d4;
const TYPE_MAGIC_PROJECTILE: u32 = 0x011a_0e88;
const TYPE_MAGIC_CASTER: u32 = 0x011a_1224;
const TYPE_MAGIC_CASTER_FORM: u32 = 0x0118_a690;

/// The process's answer to slot 0x3d0 and the object's to 0x19c when they match.
const TARGET: u32 = 0x0000_3d00;
/// The mobile object's and the player's size: the player's dialogue target is at +0xd2c.
const OBJECT_SIZE: u32 = 0xd40;
/// The reference's slots that move it to a level (0 to 3).
const LEVEL_SLOTS: [u32; 4] = [0x240, 0x24c, 0x248, 0x244];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(value: f64) -> Ret {
    Ret {
        st0: value,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn set_answer_f64(e: &mut Engine, tag: u32, value: f64) {
    let bits = value.to_bits();
    set_answer(e, tag, (bits & 0xffff_ffff) as u32);
    set_answer(e, tag + 1, (bits >> 32) as u32);
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// Answers the tag's word.
fn answers<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// Answers the tag's word as a float in ST0.
fn answers_float<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret_f(f64::from(f32::from_bits(answer_of(e, TAG))))
}

/// Answers the tag's two words as a double in ST0.
fn answers_double<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    let bits = u64::from(answer_of(e, TAG + 1)) << 32 | u64::from(answer_of(e, TAG));
    ret_f(f64::from_bits(bits))
}

/// A slot's stand-in: the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A slot's stand-in answering the object's word for it as a float in ST0.
fn slot_float<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret_f(f64::from(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT))))
}

/// `__RTDynamicCast(object, 0, source, target, 0)`: the object when its kind word names `target`.
fn cast(e: &mut Engine, a: &[u32]) -> Ret {
    let wanted = match a[3] {
        TYPE_ACTOR => KIND_ACTOR,
        TYPE_MAGIC_PROJECTILE => KIND_MAGIC_PROJECTILE,
        TYPE_MAGIC_CASTER => KIND_MAGIC_CASTER,
        TYPE_MAGIC_CASTER_FORM => KIND_MAGIC_CASTER_FORM,
        _ => 0,
    };
    let vt = e.mem.u32(a[0]);
    ret(if e.mem.u32(vt + VT_SLOTS + KIND) & wanted == 0 {
        0
    } else {
        a[0]
    })
}

/// A process class's constructor: the world's process vtable in the block, the block answered.
fn construct(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = answer_of(e, T_PROCESS_VT);
    e.mem.set_u32(a[0], vt);
    ret(a[0])
}

/// A sound maker (`thiscall(audio, instance, ...)`): the instance filled, answered.
fn make_sound(e: &mut Engine, a: &[u32]) -> Ret {
    let id = answer_of(e, T_SOUND_ID);
    e.mem.set_u32(a[1], id);
    e.mem.set_u32(a[1] + 4, 1);
    e.mem.set_u32(a[1] + 8, 2);
    ret(a[1])
}

/// `TESSaveLoadGame`'s data read: the saved level byte written into the buffer.
fn read_level(e: &mut Engine, a: &[u32]) -> Ret {
    let byte = e.mem.u8(ANSWERS + 4 * T_SAVED_LEVEL);
    e.mem.set_u8(a[1], byte);
    Ret::default()
}

/// The stand-ins and the globals' pages.
fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x4 0x8 0xc 0x10 0x28 0x48 0xd0 0x100 0x140 0x198 0x19c 0x1cc 0x1d0 0x1f4 0x1fc 0x214
        0x220 0x224 0x22c 0x240 0x244 0x248 0x24c 0x27c 0x28c 0x290 0x2a0 0x2b4 0x2c4 0x2dc 0x2e0
        0x2fc 0x314 0x3d0 0x3d4 0x4b8 0x4c8 0x4d4 0x548 0x54c 0x550 0x558 0x560 0x564 0x568 0x56c
        0x570 0x5f4 0x634 0x660 0x664 0x790 0x798 0x7a0);
    e.register(VT_FN + 0x2bc, slot_float::<0x2bc>);
    for addr in NOTHING {
        e.register(addr, nothing);
    }
    for addr in YES_OR_NO {
        e.register(addr, answers::<T_YES>);
    }
    for addr in PROCESS_CONSTRUCTORS {
        e.register(addr, construct);
    }
    e.register(0x0057_4900, answers::<T_FLAG_TEST>);
    e.register(0x0071_7e50, answers::<T_ARRAY>);
    e.register(0x005d_43c0, answers::<T_EXTRA_LIST>);
    e.register(0x005e_3fa0, answers::<T_VALUE>);
    e.register(0x0056_7400, answers_float::<T_SCALE>);
    e.register(0x0057_b0a0, answers_float::<T_HEIGHT>);
    e.register(0x005c_0880, answers::<T_STATE>);
    e.register(0x0045_cbc0, answers_float::<T_TES_HEIGHT>);
    e.register(0x0062_1ad0, answers::<T_OLD_WORLD>);
    e.register(0x0054_71e0, answers_float::<T_CELL_HEIGHT>);
    e.register(0x0081_0660, answers::<T_HELD>);
    e.register(0x004a_3a20, answers::<T_FILTER>);
    e.register(0x0050_94b0, answers::<T_LOOKUP>);
    e.register(0x0057_5d70, answers::<T_WORLD_SPACE>);
    e.register(0x0040_1000, answers::<T_NEW>);
    e.register(0x0093_34b0, answers::<T_DESIRED>);
    e.register(0x0055_e730, answers::<T_SIZE>);
    e.register(0x0086_7da0, answers_float::<T_HOURS>);
    e.register(0x004b_13c0, answers_double::<T_ANGLE>);
    e.register(0x0046_16c0, answers::<T_SOUND>);
    e.register(0x0056_b2d0, answers::<T_MODEL>);
    e.register(0x0043_7b90, answers::<T_DELETED>);
    e.register(0x00a5_bdd0, answers::<T_EXTRA>);
    e.register(0x00ec_43fb, cast);
    // The imports the process lists' lock asks: `GetCurrentThreadId`,
    // `InterlockedCompareExchange`, `InterlockedIncrement` and `InterlockedDecrement`.
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x0085_79e0, read_level);
    e.register(0x00ad_7480, make_sound);
    e.register(0x00ad_73b0, make_sound);
    // The temporary change list's search: always there, so nothing is pushed.
    e.register(0x005f_65d0, |_, _| ret(1));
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

/// An actor's magic target (+0x94) on the actor's own vtable: its target list (slot 8) is empty.
fn magic_target(e: &mut Engine, actor: u32) {
    let vt = e.mem.u32(actor);
    e.mem.set_u32(actor + 0x94, vt);
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

fn point(e: &mut Engine, values: [f32; 3]) -> u32 {
    let p = e.mem.alloc(12);
    for (at, value) in (0..).step_by(4).zip(values) {
        e.mem.set_f32(p + at, value);
    }
    p
}

/// What a test passes from the world.
struct World {
    this: u32,
    player: u32,
    other: u32,
    controller: u32,
    cell: u32,
    other_cell: u32,
    output: u32,
    buffer: u32,
    name: u32,
}

/// The world of variant `v`.
#[allow(clippy::too_many_lines)]
fn world(e: &mut Engine, v: u32) -> World {
    stand_ins(e);
    let on = |bit: u32| v & bit != 0;
    let yes = u32::from(on(YES));
    set_answer(e, T_YES, yes);
    set_answer(e, T_FLAG_TEST, u32::from(on(FLAG_TEST)));

    let this = object(e, OBJECT_SIZE);
    magic_target(e, this);
    answer(e, this, 0x100, u32::from(on(ACTOR)));
    answer(e, this, 0x198, 0x5198);
    answer(e, this, 0x19c, if on(YES) { TARGET } else { TARGET + 4 });
    answer(e, this, 0x214, 3);
    answer(e, this, 0x2a0, 0x10);
    answer(e, this, 0x2bc, 1.25f32.to_bits());
    for slot in LEVEL_SLOTS {
        answer(e, this, slot, yes);
    }
    let kinds = if on(ACTOR) { KIND_ACTOR } else { 0 }
        | if on(YES) {
            KIND_MAGIC_CASTER | KIND_MAGIC_CASTER_FORM
        } else {
            0
        };
    answer(e, this, KIND, kinds);
    let location = point(e, [1.5, -2.25, 3.0]);
    answer(e, this, 0x1f4, location);
    e.mem
        .set_u32(this + 8, if on(DISABLED) { 0x4820 } else { 0x0040_0000 });
    e.mem.set_u32(this + 0xc, 0x0001_0c0c);
    let base = e.mem.alloc(0x40);
    if on(YES) {
        // A creature with base flag 0x20.
        e.mem.set_u8(base + 4, 0x2b);
        e.mem.set_u32(base + 0x34, 0x20);
    }
    e.mem.set_u32(this + 0x20, base);
    e.mem.set_f32(this + 0x24, 0.3);
    e.mem.set_f32(this + 0x28, -0.7);
    e.mem.set_u32(
        this + 0x2c,
        if on(YES) {
            0x7f80_0001
        } else {
            0.5f32.to_bits()
        },
    );
    for (at, value) in [(0x30, 10.5f32), (0x34, -4.25), (0x38, 0.125)] {
        e.mem.set_f32(this + at, value);
    }
    let cell = e.mem.alloc(0x40);
    let other_cell = e.mem.alloc(0x40);
    e.mem.set_u32(this + 0x40, cell);
    let node = e.mem.alloc(0x40);
    if on(LOADED) {
        let loaded = e.mem.alloc(0x20);
        e.mem.set_u32(loaded + 0x14, node);
        e.mem.set_u32(this + 0x64, loaded);
        answer(e, this, 0x1d0, node);
    }
    e.mem.set_u32(this + 0x6c, base);
    for (at, byte) in [
        (0x7c, 1u8),
        (0x7f, 1),
        (0x80, u8::from(on(YES))),
        (0x81, u8::from(on(YES))),
        (0x84, 3),
    ] {
        e.mem.set_u8(this + at, byte);
    }
    e.mem.set_u32(this + 0x74, 0x0074_0074);
    e.mem.set_f32(this + 0x78, 2.5);
    e.mem
        .set_u32(this + 0x108, if on(KNOCKED_DOWN) { 2 } else { 0 });
    if on(ACTOR) {
        let ragdoll = e.mem.alloc(0x48);
        e.mem.set_u8(ragdoll + 0x42, u8::from(on(YES)));
        e.mem.set_u32(this + 0xac, ragdoll);
    }

    // The controller's state manager holds its state object as state 1.
    let controller = object(e, 0x420);
    let state = object(e, 0x20);
    answer(e, state, 0xc, if on(YES) { 2 } else { 3 });
    let manager = e.mem.alloc(0x10);
    e.mem.set_u32(manager + 0xc, state);
    e.mem.set_u32(controller + 8, 0x0000_0c08);
    e.mem.set_u32(controller + 0x3ec, manager);
    e.mem.set_u32(controller + 0x3f0, 1);
    e.mem.set_u32(controller + 0x414, 0x0800_0800);

    let process = object(e, 0x100);
    let package = e.mem.alloc(0x30);
    e.mem
        .set_u8(package + 0x20, if on(TALKING) { 0x1c } else { 3 });
    let third = e.mem.alloc(0x20);
    e.mem
        .set_u32(third + 0x18, if on(YES) { 0x0000_6018 } else { 0 });
    for (slot, word) in [
        (0x27c, package),
        (0x3d0, TARGET),
        (0x4b8, 1),
        (0x548, 5),
        (0x4d4, 0x44d4),
        (0x4c8, 0x44c8),
        (0x2b4, yes),
        (0x790, 0x0000_7900),
        (0x798, 0x0000_7980),
        (0x7a0, third),
    ] {
        answer(e, process, slot, word);
    }
    if on(CONTROLLER) {
        answer(e, process, 0x28c, controller);
    }
    if on(HAS_PROCESS) {
        e.mem.set_u32(this + 0x68, process);
        e.mem.set_u32(process + 0x28, (v >> 1) & 3);
    }
    let process_vt = e.mem.u32(process);
    set_answer(e, T_PROCESS_VT, process_vt);
    let block = if on(NO_MEMORY) { 0 } else { e.mem.alloc(0x470) };
    set_answer(e, T_NEW, block);

    let havok_world = object(e, 0x40);
    e.mem.set_u32(havok_world + 0x18, yes);
    e.set_global(EXTERIOR_WORLD, havok_world);
    set_answer(
        e,
        T_OLD_WORLD,
        if on(NEW_WORLD) {
            0x0001_0d00
        } else {
            havok_world
        },
    );

    // The player: the object itself, another with a process, or none.
    let player = if on(NO_PLAYER) {
        0
    } else if on(PLAYER_ITSELF) {
        this
    } else {
        let player = object(e, OBJECT_SIZE);
        magic_target(e, player);
        let player_process = object(e, 0x40);
        answer(e, player_process, 0x3d0, TARGET);
        e.mem.set_u32(player + 0x68, player_process);
        player
    };
    if player != 0 && on(YES) {
        e.mem.set_u32(player + 0xd2c, this);
    }
    e.set_global(PLAYER, player);

    // The process lists' array: level 0 holds the object, an actor, a projectile, an explosion and
    // a magic projectile; level 1 the object, an actor and a magic projectile.
    let actor = |e: &mut Engine| {
        let other = object(e, 0x100);
        magic_target(e, other);
        let other_process = object(e, 0x40);
        answer(e, other_process, 0x3d0, TARGET);
        e.mem.set_u32(other + 0x68, other_process);
        answer(e, other, 0x100, 1);
        answer(e, other, KIND, KIND_ACTOR);
        let location = point(e, [0.1, 0.2, 0.3]);
        answer(e, other, 0x1f4, location);
        other
    };
    let other = actor(e);
    let projectile = object(e, 0x40);
    answer(e, projectile, 0x224, 1);
    let explosion = object(e, 0x40);
    answer(e, explosion, 0x220, 1);
    let magic = object(e, 0x40);
    answer(e, magic, KIND, KIND_MAGIC_PROJECTILE);
    let second_actor = actor(e);
    let elements = e.mem.alloc(0x20);
    for (at, element) in (0..).step_by(4).zip([
        this,
        other,
        projectile,
        explosion,
        magic,
        this,
        second_actor,
        magic,
    ]) {
        e.mem.set_u32(elements + at, element);
    }
    let array = e.mem.alloc(0x40);
    e.mem.set_u32(array + 4, elements);
    e.mem.set_u32(array + 0x14, 5);
    e.mem.set_u32(array + 0x20, 5);
    e.mem.set_u32(array + 0x24, 8);
    set_answer(e, T_ARRAY, array);

    // The globals.
    let tes = e.mem.alloc(0x10);
    e.set_global(TES, tes);
    let handler = e.mem.alloc(0x700);
    e.mem.set_u8(handler + 0x61d, u8::from(on(YES)));
    e.set_global(DATA_HANDLER, handler);
    let save_load = e.mem.alloc(0x10);
    e.set_global(SAVE_LOAD_GAME, save_load);
    let bgs = e.mem.alloc(0x300);
    e.mem.set_u32(bgs + 0x244, yes << 1);
    e.set_global(BGS_SAVE_LOAD_GAME, bgs);
    e.set_global(AUDIO, 0x0000_0a0du32);
    e.mem.set_f32(SCALE_SETTING + 4, 1.1);
    e.mem.set_f32(STATE_5_SETTING + 4, 0.9);
    e.mem.set_f32(CHASE_AMOUNT, 0.6);
    e.mem.set_f64(NO_WATER, -2.0);
    e.mem.set_f64(HALF, 0.5);
    for (at, value) in [(0, 0.25f32), (4, -0.5), (8, 0.75)] {
        e.mem.set_f32(INPUT_DEFAULTS + at, value);
    }
    e.set_global(BOUND_NAME, 0x0120_31e8u32);
    e.mem.set_f32(LOOK_UPPER, 1.0);
    e.mem.set_f64(LOOK_LOWER, -1.0);
    e.mem.set_f32(LOOK_LOWEST, -1.0);
    e.mem.set_f32(LOOK_SETTING + 4, 2.0);
    e.mem.set_f64(LOOK_FACTOR, 0.3);

    // The callees' answers.
    let extra_list = e.mem.alloc(0x20);
    set_answer(e, T_EXTRA_LIST, extra_list);
    set_answer(e, T_VALUE, yes * 0x5100);
    set_answer(e, T_SCALE, 1.5f32.to_bits());
    set_answer(e, T_HEIGHT, (-2.0f32).to_bits());
    set_answer(e, T_STATE, if on(YES) { 5 } else { 2 });
    set_answer(e, T_TES_HEIGHT, 0x7f80_0001);
    set_answer(e, T_CELL_HEIGHT, 3.5f32.to_bits());
    set_answer(e, T_HELD, 0x0000_8810);
    set_answer(e, T_FILTER, 0x0000_4a3a);
    set_answer(e, T_LOOKUP, 0x0000_5094);
    set_answer(e, T_WORLD_SPACE, 0x0000_5d70);
    set_answer(e, T_DESIRED, 2);
    set_answer(e, T_SIZE, 7);
    set_answer(e, T_HOURS, 10.1f32.to_bits());
    set_answer_f64(e, T_ANGLE, 0.75);
    let sound = e.mem.alloc(0x10);
    e.mem.set_u32(sound + 0xc, 0x0000_050c);
    set_answer(e, T_SOUND, yes * sound);
    let model = e.mem.alloc(0x20);
    set_answer(e, T_MODEL, yes * model);
    set_answer(e, T_DELETED, u32::from(on(DISABLED)));
    let extra = e.mem.alloc(0x10);
    set_answer(e, T_EXTRA, yes * extra);
    set_answer(e, T_SOUND_ID, 0x0000_1234);

    let output = e.mem.alloc(12);
    let buffer = e.mem.alloc(0x40);
    let name = e.mem.alloc(0x10);
    World {
        this,
        player,
        other,
        controller,
        cell,
        other_cell,
        output,
        buffer,
        name,
    }
}

/// What a test passes: the call's words, from the world and the case (the variant is word 0).
type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

trait InWorld {
    /// The world of each of `variants`, with `extra` inputs after the variant, the families and
    /// the calls by address.
    fn in_world(self, variants: &'static [u32], extra: &[Input], words: Words) -> Diff;
    /// Under the main thread's control word only: no floats computed.
    fn plain(self) -> Diff;
}

impl InWorld for Diff {
    fn in_world(self, variants: &'static [u32], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(variants)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&PROCESS)
            .family(&DRAW)
            .family(&AI_QUERIES)
            .family(&FORMS)
            .family(&ANIMATION)
            .goes_by_address(&BY_ADDRESS)
            .goes_by_address(&BY_ADDRESS_BELOW)
            .inputs(&inputs)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            })
    }

    fn plain(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }
}

#[test]
fn mobile_object_construction_and_destruction_leave_the_process_lists() {
    const VARIANTS: &[u32] = &[0, HAS_PROCESS, HAS_PROCESS | YES, HAS_PROCESS | DISABLED];
    Diff::new(entry!(0x0092_eb50, mobile_object::constructor(Ptr) -> Ptr))
        .in_world(&[0], &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0092_ec10,
        mobile_object::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .in_world(VARIANTS, &[Input::Flag], |_, w, case| {
        vec![w.this, case.word(1)]
    })
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_ec40, mobile_object::destructor(Ptr)))
        .in_world(VARIANTS, &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1e80, mobile_object::delete_process(Ptr)))
        .in_world(&[0, HAS_PROCESS], &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
}

#[test]
fn mobile_object_deletion_cleans_up_the_other_mobile_objects() {
    Diff::new(entry!(
        0x0092_ed60,
        mobile_object::clean_up_other_mobile_objects(Ptr, u8)
    ))
    .in_world(
        &[
            0,
            HAS_PROCESS | YES,
            HAS_PROCESS | PLAYER_ITSELF | YES,
            NO_PLAYER,
        ],
        &[Input::Flag],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0092_f140, mobile_object::word_at_d2c(Ptr) -> u32))
        .in_world(&[YES], &[], |_, w, _| vec![w.player])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_33e0, mobile_object::set_delete(Ptr, u8)))
        .in_world(&[0, HAS_PROCESS | YES], &[Input::Flag], |_, w, case| {
            vec![w.this, case.word(1)]
        })
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_3480,
        mobile_object::is_magic_caster_form(Ptr) -> bool
    ))
    .in_world(&[0, YES], &[], |_, w, _| vec![w.this])
    .plain()
    .run()
    .assert_same();
}

#[test]
fn mobile_object_process_slots_and_dialogue() {
    Diff::new(entry!(0x0092_f160, mobile_object::is_talking(Ptr) -> u8))
        .in_world(&[HAS_PROCESS], &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(0x0092_f190, mobile_object::process_slot_28(Ptr)))
        .in_world(&[0, HAS_PROCESS], &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0092_f1c0,
        mobile_object::drop_to_temp_change_list(Ptr, u32)
    ))
    .in_world(
        &[
            0,
            FLAG_TEST | YES,
            HAS_PROCESS | FLAG_TEST | YES,
            HAS_PROCESS | FLAG_TEST | TALKING,
        ],
        &[],
        |_, w, _| vec![w.this, 0x1234],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_36c0, mobile_object::is_in_dialogue(Ptr) -> bool))
        .in_world(&[0, HAS_PROCESS, HAS_PROCESS | TALKING], &[], |_, w, _| {
            vec![w.this]
        })
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_3790,
        mobile_object::answers_zero(Ptr, u32) -> u32
    ))
    .in_world(&[0], &[], |_, w, _| vec![w.this, 7])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3890,
        mobile_object::dialogue_changed(Ptr, u8)
    ))
    .in_world(
        &[0, HAS_PROCESS, HAS_PROCESS | YES],
        &[Input::Flag],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .run()
    .assert_same();
}

#[test]
fn mobile_object_controller_world_display_and_flags() {
    const WITH: &[u32] = &[0, HAS_PROCESS, HAS_PROCESS | CONTROLLER];
    Diff::new(entry!(
        0x0093_0700,
        mobile_object::set_parent_cell(Ptr, Ptr)
    ))
    .in_world(
        &[
            0,
            HAS_PROCESS | CONTROLLER,
            HAS_PROCESS | CONTROLLER | YES,
            HAS_PROCESS | CONTROLLER | LOADED | YES,
        ],
        &[Input::Of(&[0, 1, 2])],
        |_, w, case| {
            let cell = [0, w.cell, w.other_cell][case.word(1) as usize];
            vec![w.this, cell]
        },
    )
    .plain()
    // The swimmer test's creature flag reads the form type (`00401170`) and the base flags
    // (`00461580`) in place.
    .ignore_calls(&[0x0040_1170, 0x0046_1580])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_07d0,
        mobile_object::remove_controller_display(Ptr) -> bool
    ))
    .in_world(WITH, &[], |_, w, _| vec![w.this])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_0810, mobile_object::remove_controller(Ptr) -> u8))
        .in_world(&[0, HAS_PROCESS], &[], |_, w, _| vec![w.this])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_0870, mobile_object::release_havok(Ptr) -> u8))
        .in_world(
            &[HAS_PROCESS, HAS_PROCESS | LEVEL_1 | LOADED, LOADED],
            &[],
            |_, w, _| vec![w.this],
        )
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_08f0,
        mobile_object::sync_controller_world(Ptr, u32)
    ))
    .in_world(
        &[
            HAS_PROCESS,
            HAS_PROCESS | CONTROLLER | LOADED,
            HAS_PROCESS | CONTROLLER | LOADED | ACTOR | YES | NEW_WORLD,
            HAS_PROCESS | CONTROLLER | ACTOR | KNOCKED_DOWN | NEW_WORLD | PLAYER_ITSELF,
            HAS_PROCESS | LEVEL_2 | CONTROLLER | ACTOR | NEW_WORLD,
        ],
        &[],
        |_, w, _| vec![w.this, 0],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_15c0, mobile_object::show_controller(Ptr, u8)))
        .in_world(WITH, &[Input::Flag], |_, w, case| {
            vec![w.this, case.word(1)]
        })
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_1f30,
        mobile_object::controller_velocity(Ptr, Ptr)
    ))
    .in_world(WITH, &[], |_, w, _| vec![w.this, w.output])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1f80,
        mobile_object::set_controller_size(Ptr, f32)
    ))
    .in_world(
        WITH,
        &[Input::Of(&[0x3fc0_0000, 0x7f80_0001])],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_1fb0, mobile_object::set_chase_bip(Ptr, u8)))
        .in_world(WITH, &[Input::Flag], |_, w, case| {
            vec![w.this, case.word(1)]
        })
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_37b0,
        mobile_object::controller_state_is_2(Ptr) -> bool
    ))
    .in_world(
        &[0, HAS_PROCESS | CONTROLLER, HAS_PROCESS | CONTROLLER | YES],
        &[],
        |_, w, _| vec![w.this],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3810,
        mobile_object::controller_state(Ptr) -> u32
    ))
    .in_world(&[0], &[], |_, w, _| vec![w.controller])
    .plain()
    .run()
    .assert_same();
}

#[test]
fn mobile_object_controller_scale_rounds_each_product_once() {
    Diff::new(entry!(
        0x0093_0640,
        mobile_object::scale_controller(Ptr) -> u32
    ))
    .in_world(
        &[0, HAS_PROCESS | CONTROLLER, HAS_PROCESS | CONTROLLER | YES],
        &[Input::Of(&[
            0x3fc0_0000,
            0x3eaa_aaab,
            0x3f80_0001,
            0x7f7f_ffff,
        ])],
        |e, w, case| {
            set_answer(e, T_SCALE, case.word(1));
            vec![w.this]
        },
    )
    .run()
    .assert_same();
}

#[test]
fn mobile_object_process_level_changes() {
    const LOADED_LEVELS: &[u32] = &[
        0,
        HAS_PROCESS | LOADED,
        HAS_PROCESS | LOADED | YES,
        HAS_PROCESS | LEVEL_2 | LOADED | YES,
    ];
    Diff::new(entry!(
        0x0093_16c0,
        mobile_object::set_package_start_location(Ptr)
    ))
    .in_world(&[0, YES], &[], |_, w, _| vec![w.this])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1710,
        mobile_object::replace_with_high_process(Ptr) -> bool
    ))
    .in_world(
        &[HAS_PROCESS | LEVEL_2, HAS_PROCESS | LEVEL_3],
        &[],
        |_, w, _| vec![w.this],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1880,
        mobile_object::change_to_level_1(Ptr) -> bool
    ))
    .in_world(LOADED_LEVELS, &[], |_, w, _| vec![w.this])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1920,
        mobile_object::change_process_level(Ptr, u8) -> bool
    ))
    .in_world(LOADED_LEVELS, &[Input::Of(&[0, 2])], |_, w, case| {
        vec![w.this, case.word(1)]
    })
    .plain()
    .run()
    .assert_same();
    // Leaving the lists: the process's level read (`0045cd60`) is the body's own.
    Diff::new(entry!(
        0x0093_19c0,
        mobile_object::set_process_level(Ptr, i32) -> bool
    ))
    .in_world(
        &[0, NO_MEMORY, HAS_PROCESS | LEVEL_1 | YES],
        &[Input::Of(&[u32::MAX])],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .run()
    .assert_same();
    // A level: `MobileObject::GetCurrentProcessType` (`00931850`) reads it in place.
    Diff::new(entry!(
        0x0093_19c0,
        mobile_object::set_process_level(Ptr, i32) -> bool
    ))
    .in_world(
        &[0, NO_MEMORY, HAS_PROCESS | LEVEL_1 | YES],
        &[Input::Of(&[0, 1, 2, 3, 4])],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .ignore_calls(&[0x0045_cd60])
    .run()
    .assert_same();
}

#[test]
fn mobile_object_heading_and_looking_steps_round_once() {
    const INCREMENTS: &[u32] = &[
        0x3f80_0000,
        0x3dcc_cccd,
        0x3eaa_aaab,
        0xff80_0000,
        0x7fc0_0000,
    ];
    Diff::new(entry!(0x0093_1cc0, mobile_object::face_reference(Ptr, Ptr)))
        .in_world(&[0], &[Input::Of(&[0, 1, 2])], |e, w, case| {
            let angle = [0.75, 1.0 / 3.0, 1e40][case.word(1) as usize];
            set_answer_f64(e, T_ANGLE, angle);
            vec![w.this, w.other]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1d30, mobile_object::turn_by(Ptr, f32)))
        .in_world(&[0], &[Input::Of(INCREMENTS)], |_, w, case| {
            vec![w.this, case.word(1)]
        })
        .run()
        .assert_same();
    // The looking angle and its set read the angles (`00430830`) and the setting (`00403e20`) in
    // place.
    Diff::new(entry!(0x0093_1e50, mobile_object::look_by(Ptr, f32)))
        .in_world(&[0, ACTOR], &[Input::Of(INCREMENTS)], |_, w, case| {
            vec![w.this, case.word(1)]
        })
        .ignore_calls(&[0x0043_0830, 0x0040_3e20])
        .run()
        .assert_same();
}

#[test]
fn mobile_object_save_and_load() {
    const PROCESS_OR_NOT: &[u32] = &[0, HAS_PROCESS | LEVEL_2];
    Diff::new(entry!(
        0x0093_1ff0,
        mobile_object::save_size(Ptr, Ptr) -> u16
    ))
    .in_world(PROCESS_OR_NOT, &[], |_, w, _| vec![w.this, w.buffer])
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_2070, mobile_object::save_game(Ptr, Ptr)))
        .in_world(PROCESS_OR_NOT, &[], |_, w, _| vec![w.this, w.buffer])
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_20e0, mobile_object::load_game(Ptr, Ptr, Ptr)))
        .in_world(
            &[
                0,
                NO_MEMORY | LOADED,
                HAS_PROCESS | LEVEL_1,
                HAS_PROCESS | LOADED | YES,
            ],
            &[Input::Of(&[0xff, 0, 2, 5])],
            |e, w, case| {
                set_answer(e, T_SAVED_LEVEL, case.word(1));
                vec![w.this, w.buffer, w.output]
            },
        )
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_2490,
        mobile_object::init_load_game(Ptr, Ptr, Ptr)
    ))
    .in_world(PROCESS_OR_NOT, &[], |_, w, _| {
        vec![w.this, w.buffer, w.output]
    })
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_2750,
        mobile_object::reset_from_flags(Ptr, u32)
    ))
    .in_world(
        &[0, HAS_PROCESS | YES],
        &[Input::Of(&[0, 0x20])],
        |_, w, case| vec![w.this, case.word(1)],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_2880, mobile_object::save_game_ov2(Ptr, Ptr)))
        .in_world(&[0, HAS_PROCESS | LEVEL_3], &[], |_, w, _| {
            vec![w.this, w.buffer]
        })
        .plain()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_2f60,
        mobile_object::reset_voice_ov2(Ptr, Ptr)
    ))
    .in_world(&[0, HAS_PROCESS | CONTROLLER], &[], |_, w, _| {
        vec![w.this, w.buffer]
    })
    .plain()
    .run()
    .assert_same();
}

#[test]
fn mobile_object_load_steps_demote_by_the_hours_passed() {
    Diff::new(entry!(
        0x0093_2520,
        mobile_object::finish_init_load_game(Ptr, u32, Ptr)
    ))
    .in_world(
        &[
            0,
            HAS_PROCESS | ACTOR | KNOCKED_DOWN,
            HAS_PROCESS | CONTROLLER | YES,
            HAS_PROCESS | CONTROLLER | DISABLED,
            HAS_PROCESS | LEVEL_2 | LOADED,
        ],
        &[Input::Of(&[0, 6])],
        |_, w, case| vec![w.this, case.word(1), w.buffer],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_2d60,
        mobile_object::finish_load_ov2(Ptr, Ptr)
    ))
    .in_world(
        &[
            0,
            HAS_PROCESS,
            HAS_PROCESS | YES,
            HAS_PROCESS | LOADED | YES,
            HAS_PROCESS | PLAYER_ITSELF,
            HAS_PROCESS | DISABLED | YES,
        ],
        &[Input::Of(&[1, 2, 3])],
        |e, w, case| {
            set_answer(e, T_DESIRED, case.word(1));
            vec![w.this, w.buffer]
        },
    )
    // The level set's `MobileObject::GetCurrentProcessType` (`00931850`) reads the level
    // (`0045cd60`) in place; the body's own level reads stay.
    .ignore_calls(&[0x0093_1850])
    .run()
    .assert_same();
}

#[test]
fn mobile_object_sounds_and_3d_load() {
    const FLAGS: Input = Input::Of(&[0, 2]);
    Diff::new(entry!(
        0x0093_3010,
        mobile_object::play_sound_file(Ptr, Ptr, Ptr, u8, u32) -> Ptr
    ))
    .in_world(&[0, LOADED], &[Input::Flag, FLAGS], |_, w, case| {
        vec![w.this, w.output, w.name, case.word(1), case.word(2)]
    })
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3150,
        mobile_object::play_sound_id(Ptr, Ptr, u32, u8, u32, u32) -> Ptr
    ))
    .in_world(&[0, LOADED], &[Input::Flag, FLAGS], |_, w, case| {
        vec![w.this, w.output, 0x5150, case.word(1), case.word(2), 0]
    })
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3270,
        mobile_object::play_sound_by_editor_name(Ptr, Ptr, Ptr, u8, u32, u32) -> Ptr
    ))
    .in_world(
        &[0, LOADED, LOADED | YES],
        &[Input::Flag, FLAGS],
        |_, w, case| vec![w.this, w.output, w.name, case.word(1), case.word(2), 0],
    )
    .plain()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_35b0, mobile_object::load_3d(Ptr, u8) -> u32))
        .in_world(
            &[YES, HAS_PROCESS, HAS_PROCESS | YES],
            &[Input::Flag],
            |_, w, case| vec![w.this, case.word(1)],
        )
        .plain()
        .run()
        .assert_same();
}
