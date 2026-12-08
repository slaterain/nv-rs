//! The differential test of the AI family's `MobileObject::Move` (`0092f260`), `Actor::Move`
//! (`008a62b0`, which runs it) and the actor's movement step (`00886cb0`, which runs that through
//! slot 0x250) with its helpers (`engine_typed::ai::{mobile_object, movement_step}`) against their
//! translations; with the controller's small flag tests and setters, the controller and process
//! level getters and the dialogue test.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word each;
//! its angles, position, form type, life state, flags and bytes; its base form, loaded data with a
//! water height and a 3D, its process, its actor value owner, its mover, ragdoll and penetration
//! detection), its process (a vtable of stand-ins, its level, its controller word and knock state),
//! the character controller (its flag word at +0x414, a vtable), the 3D (its local translate and its
//! fade object slot), the player (the actor itself for some seeds), the camera, and the globals
//! (the physics steps and periods, the warp distance, the no-water double, the timers, VATS, the
//! head targets). Now and then the actor's, its owner's, its process's and its mover's slots hold
//! the exe's real bodies, so the typed side's answers in place and typed calls are compared too.
//! The AI family's callees run as themselves (the world stops the deep ones early: the pain at its
//! first test, the speed at the actor's speed slots, the dropped weapon at the process's empty
//! hand, the contacts at the controller's empty list); every other callee is a stand-in that logs
//! its words and answers the seed's word (vectors and matrices are written where the callee writes
//! them); the points' and matrices' maths run as the translations on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{mobile_object, movement, movement_step, AI};
use engine_typed::distant_terrain::DISTANT_TERRAIN;

/// The game update family's functions these tests reach through `typed_call!`: their own tests run
/// them, so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0045_cbc0];

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
/// The world's seeds.
const SEEDS: [u32; 128] = seeds();

const fn seeds() -> [u32; 128] {
    let mut s = [0u32; 128];
    let mut i = 0;
    while i < 128 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The globals the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const BAD_ANGLE: u32 = 0x0102_31b0;
const PHYSICS_STEPS: u32 = 0x011e_05b4;
const PERIOD_INDEX: u32 = 0x011a_2fe0;
const LAST_PERIOD: u32 = 0x011e_054c;
const PERIOD_SKIPS: u32 = 0x011e_0550;
const MOVE_FRACTION: u32 = 0x0101_7d00;
const WARP_DISTANCE: u32 = 0x0126_7bd4;
const NO_WATER: u32 = 0x0102_41b0;
const FADE_REACH: u32 = 0x0103_0ff0;
const CONTROLLER_STEP: u32 = 0x011e_0574;
const FRAME_TIMER: u32 = 0x011f_6394;
const RESYNC_DISTANCE: u32 = 0x0108_a7a0;
const GROUND_MARGIN: u32 = 0x0101_db88;
const TIMER_RATE: u32 = 0x011a_c3a0;
const CONTROLLER_FLOAT: u32 = 0x011b_014c;
const INPUT_DEFAULTS: u32 = 0x011f_426c;
const VATS_STATE: u32 = 0x011f_2250;
const VATS_TARGET: u32 = 0x011f_21cc;
const HEAD_TARGET_A: u32 = 0x011e_07d4;
const HEAD_TARGET_B: u32 = 0x011e_07d0;
const EYE_DIRECTION: u32 = 0x011a_9484;
const RADIUS_FACTOR: u32 = 0x0102_1798;
const SECOND_KEY: u32 = 0x011c_6260;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_f(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    if n >= LOG_MAX {
        return;
    }
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

fn log_words(e: &mut Engine, tag: u32, a: &[u32]) {
    for (i, w) in (0u32..).zip(a) {
        log(e, tag | (i << 16), *w);
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * (tag & 0xff))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// The answer tag holding the flag mask the controller's step flips in its flag word (+0x414).
const STEP_FLIP: u32 = 0xf0;

/// The controller's step stand-ins' change: the world's mask flipped in the flag word (+0x414).
fn flip_step(e: &mut Engine, controller: u32) {
    let mask = answer_of(e, STEP_FLIP);
    if mask != 0 {
        let flags = e.mem.u32(controller + 0x414);
        e.mem.set_u32(controller + 0x414, flags ^ mask);
    }
}

/// Logs its words under `TAG`, answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// Logs its words under `TAG`, answers the tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret_f(f32::from_bits(answer_of(e, TAG)))
}

/// Logs its words under `TAG`, answers its first word.
fn logged_this<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(a[0])
}

/// Logs its words under `TAG`, writes `N` floats from the tag's word (each the next float up)
/// through its word `AT` and answers that word.
fn writes<const TAG: u32, const AT: usize, const N: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    let first = f32::from_bits(answer_of(e, TAG));
    for i in 0..N {
        e.mem.set_f32(a[AT] + 4 * i, first + 0.25 * i as f32);
    }
    ret(a[AT])
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A slot's stand-in answering a float in `ST0` (the object's word for it).
fn slot_float<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret_f(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT)))
}

/// The seed's word stream.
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

/// Puts the exe's own body `target` in an object's slot.
fn real(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + slot, target);
}

/// The stand-ins (tags 0x01-0xbf answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_d000,
        0x0102_1000,
        0x0102_3000,
        0x0102_4000,
        0x0103_0000,
        0x0108_a000,
        0x011a_2000,
        0x011a_9000,
        0x011a_c000,
        0x011b_0000,
        0x011c_3000,
        0x011c_5000,
        0x011c_6000,
        0x011c_f000,
        0x011d_0000,
        0x011d_1000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_2000,
        0x011f_4000,
        0x011f_6000,
        0x0126_7000,
        0x0126_8000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x8 0x10 0x1b8 0x20 0x24 0x28 0x44 0x48 0x94 0x100 0x130 0x1d0 0x1e4 0x1f4 0x214
        0x218 0x220 0x224 0x22c 0x230 0x250 0x28c 0x2a0 0x2a8 0x2c4 0x2d8 0x2e8 0x338 0x360 0x38c
        0x398 0x3ac 0x40c 0x4b4 0x6fc 0x148 0x428 0x534 0x610);
    e.register(VT_FN + 0x2c, slot_float::<0x2c>);
    e.register(VT_FN + 0x2bc, slot_float::<0x2bc>);
    e.register(VT_FN + 0x458, slot_float::<0x458>);
    e.register(VT_FN + 0x45c, slot_float::<0x45c>);
    // `MobileObject::Move`'s callees.
    e.register(0x005b_5e40, logged::<0x01>);
    e.register(0x0057_5700, logged::<0x02>);
    e.register(0x0044_0460, logged::<0x03>);
    e.register(0x004b_45b0, writes::<0x04, 1, 9>);
    e.register(0x0056_1730, logged::<0x05>);
    e.register(0x0052_4c90, logged::<0x06>);
    e.register(0x0043_7bd0, logged::<0x07>);
    e.register(0x0057_5d70, logged::<0x08>);
    e.register(0x006d_97b0, |e, a| {
        log_words(e, 0x09, a);
        let height = answer_of(e, 0x0a);
        e.mem.set_u32(a[3], height);
        ret(answer_of(e, 0x09))
    });
    e.register(0x005c_0880, logged::<0x0b>);
    e.register(0x0045_cbc0, logged_float::<0x0c>);
    e.register(0x0057_b0a0, logged_float::<0x0d>);
    e.register(0x0062_1ad0, logged::<0x0f>);
    e.register(0x006d_cd70, logged::<0x10>);
    e.register(0x006d_9100, writes::<0x11, 1, 3>);
    e.register(0x0092_8d00, logged::<0x12>);
    e.register(0x00c6_e820, logged::<0x13>);
    e.register(0x00c7_0060, logged::<0x14>);
    e.register(0x0062_40d0, logged::<0x15>);
    e.register(0x00cb_2450, logged::<0x16>);
    e.register(0x00c6_e420, logged::<0x17>);
    e.register(0x004f_f7e0, logged::<0x18>);
    e.register(0x0057_5830, logged::<0x1a>);
    e.register(0x0052_4ac0, writes::<0x1b, 0, 9>);
    e.register(0x004a_0c90, writes::<0x1c, 0, 9>);
    e.register(0x0080_f790, logged_float::<0x1d>);
    e.register(0x00b4_e030, logged::<0x1e>);
    e.register(0x0081_2b00, writes::<0x1f, 1, 3>);
    e.register(0x00c7_0b60, |e, a| {
        flip_step(e, a[0]);
        logged::<0x21>(e, a)
    });
    e.register(VT_FN + 0xc8, |e, a| {
        flip_step(e, a[0]);
        slot::<0xc8>(e, a)
    });
    e.register(0x00c6_e280, logged_float::<0x22>);
    e.register(0x0045_87d0, logged_float::<0x23>);
    e.register(0x0045_72e0, |e, a| {
        log_words(e, 0x24, a);
        let height = answer_of(e, 0x24);
        e.mem.set_u32(a[2], height);
        ret(0)
    });
    // `Actor::Move`'s callees.
    e.register(0x0070_50d0, logged::<0x26>);
    e.register(0x0087_cee0, logged::<0x27>);
    e.register(0x00c7_0550, logged_float::<0x28>);
    e.register(0x004d_d130, logged_float::<0x29>);
    e.register(0x005f_0c40, logged::<0x2a>);
    e.register(0x0058_6320, logged::<0x2b>);
    e.register(0x0041_a250, logged_this::<0x2c>);
    e.register(0x0045_3a70, logged::<0x2d>);
    e.register(0x00ad_7550, logged::<0x2e>);
    e.register(0x0041_8900, logged_this::<0x2f>);
    e.register(0x00ad_8830, logged::<0x30>);
    e.register(0x0062_96b0, logged::<0x31>);
    e.register(0x0048_7f50, logged::<0x32>);
    // `Actor::TriggerPain`'s (`008a7d50`, this family's) first test outside the family: it holds,
    // so the pain stops there.
    e.register(0x0060_8d80, logged::<0x3f>);
    // `Actor::GetCurrentSpeed`'s (`008a0b10`, this family's) heavy armor test.
    e.register(0x008d_8270, logged::<0x5f>);
    // The slots' real bodies' callees: the location set's, the heading's, the actor value's, the
    // immobile base's and the move mode's.
    e.register(0x0056_20e0, logged::<0x34>);
    e.register(0x0080_fb00, logged::<0x35>);
    e.register(0x005d_10f0, logged::<0x36>);
    e.register(0x00c6_e030, logged::<0x37>);
    e.register(0x004b_1480, |e, a| {
        log_words(e, 0x38, a);
        ret_f(f32::from_bits(a[0]))
    });
    e.register(0x005f_0c80, logged::<0x39>);
    e.register(0x0040_6d70, logged::<0x3a>);
    // The other families' typed bodies the slots hold, as stand-ins: the 3D, the location, the
    // state test.
    e.register(0x0043_fcd0, |e, a| {
        log_words(e, 0x3c, a);
        let loaded = e.mem.u32(a[0] + 0x64);
        ret(if loaded == 0 {
            0
        } else {
            e.mem.u32(loaded + 0x14)
        })
    });
    e.register(0x008a_e4c0, |e, a| {
        log_words(e, 0x3d, a);
        ret(a[0] + 0x30)
    });
    e.register(0x0088_44f0, |e, a| {
        log_words(e, 0x3e, a);
        let state = e.mem.u32(a[0] + 0x108);
        ret(u32::from(
            state == 1 || state == 2 || (a[1] & 0xff == 0 && state == 6),
        ))
    });
    // The movement step's callees.
    e.register(0x009c_8d60, logged_float::<0x40>);
    e.register(0x0052_5420, logged::<0x42>);
    e.register(0x0081_0610, logged::<0x43>);
    e.register(0x0049_4390, writes::<0x45, 1, 3>);
    e.register(0x004e_af60, logged::<0x46>);
    e.register(0x007d_1d00, logged_float::<0x48>);
    e.register(0x006d_2c20, logged_float::<0x49>);
    e.register(0x00b4_f5c0, logged::<0x4a>);
    e.register(0x004b_6e70, logged::<0x4b>);
    e.register(0x00b6_5f60, logged::<0x4c>);
    e.register(0x0055_2490, logged::<0x4d>);
    e.register(0x00c7_c150, logged::<0x4e>);
    e.register(0x004a_3a20, logged::<0x4f>);
    e.register(0x00ca_2ad0, logged::<0x50>);
    e.register(0x00c9_b670, logged::<0x52>);
    e.register(0x0049_4710, logged::<0x53>);
    e.register(0x0049_55c0, logged::<0x54>);
    e.register(0x0049_1040, logged::<0x55>);
    e.register(0x0050_8100, logged_float::<0x56>);
    e.register(0x0098_adb0, logged::<0x57>);
    e.register(0x0049_1180, logged::<0x58>);
    e.register(0x0049_3900, logged::<0x59>);
    e.register(0x004a_de00, logged::<0x5b>);
    e.register(0x0068_38b0, logged::<0x5c>);
    e.register(0x0065_3270, |e, a| {
        log_words(e, 0x5d, a);
        // The first table finds the entry, the second the node's (tag 0x5e).
        ret(answer_of(e, if a[0] == 0x0126_7e64 { 0x5d } else { 0x5e }))
    });
    e.register(0x007d_6bb0, logged::<0x60>);
    e.register(0x0051_7630, logged::<0x61>);
    e.register(0x00c8_cce0, logged::<0x62>);
    e.register(0x00c6_a350, logged::<0x63>);
    e.register(0x0062_1480, logged::<0x64>);
    e.register(0x00c8_dac0, logged::<0x65>);
    e.register(0x0043_b4f0, |e, a| {
        log_words(e, 0x66, a);
        let kind = answer_of(e, 0x66);
        e.mem.set_u32(a[1], kind);
        ret(a[1])
    });
    e.register(0x0043_b4d0, |e, a| {
        log_words(e, 0x67, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(0x00c8_04d0, logged::<0x68>);
    e.register(0x0056_1580, logged::<0x69>);
    e.register(0x005b_9e80, logged_float::<0x6a>);
    e.register(0x005c_53d0, logged_float::<0x6b>);
    e.register(0x0055_32a0, logged::<0x6c>);
    e.register(0x009a_1260, logged_float::<0x6d>);
    e.register(0x0064_4a50, logged_float::<0x6e>);
    e.register(0x0053_30e0, |e, a| {
        log_words(e, 0x6f, a);
        let (low, high) = (f32::from_bits(a[1]), f32::from_bits(a[2]));
        let v = e.mem.f32(a[0]);
        e.mem.set_f32(a[0], v.max(low).min(high));
        ret(0)
    });
    // The thread test's (`008c7aa0`, typed): the queue's test, the thread and the procedure index
    // (the gate's value is its translation's, the word at `011c3ea8`).
    e.register(0x0087_a730, logged::<0x70>);
    e.register(0x0040_fc90, logged::<0x71>);
    e.register(0x0044_edb0, logged::<0x80>);
    e.register(0x0087_ab50, logged::<0x72>);
    e.register(0x00c6_c3d0, logged::<0x73>);
    e.register(0x00c8_21b0, logged::<0x74>);
    e.register(0x004b_3ae0, writes::<0x75, 0, 3>);
    e.register(0x0062_2570, |e, a| {
        log_words(e, 0x76, a);
        e.mem.set_u8(a[0], a[1] as u8);
        ret(a[0])
    });
    e.register(0x00cb_8fe0, logged::<0x77>);
    e.register(0x004a_3f10, logged::<0x78>);
    e.register(0x0070_c440, |e, a| {
        log_words(e, 0x79, a);
        let w = answer_of(e, 0x79);
        e.mem.set_u32(a[1], w);
        ret(a[1])
    });
    e.register(0x0062_0b80, logged::<0x7a>);
    // `Actor::IsInFaction`'s callees: the base form's list test, the changes' two tests and the
    // extra data lookup `0042e800` makes.
    e.register(0x0047_ebf0, logged::<0x7c>);
    e.register(0x0043_7080, logged::<0x7d>);
    e.register(0x0043_7010, logged::<0x7e>);
    e.register(0x0041_0220, logged::<0x7f>);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    controller: u32,
    input: u32,
}

/// Floats from the seed's picks.
const FLOATS: [u32; 8] = [
    0xbf80_0000,
    0,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x4049_0fdb,
    0xc0c0_0000,
];

/// Small ordinary floats (angles, positions, vectors).
const SMALL: [u32; 6] = [
    0,
    0x3f00_0000,
    0x3f80_0000,
    0xbf80_0000,
    0x4000_0000,
    0x3e80_0000,
];

/// The controller's flags the bodies test.
const CONTROLLER_FLAGS: [u32; 7] = [0x100, 0x800, 0x20, 1, 0x40000, 0x0200_0000, 0x0400_0000];

/// The world of seed `seed` (see the file's comment), with the slots' real bodies or not.
fn world(e: &mut Engine, seed: u32, real_slots: bool) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let actor = object(e, 0x400);
    let process = object(e, 0x300);
    let controller = object(e, 0x700);
    let node = object(e, 0x100);
    let fade = object(e, 0x40);
    let mover = object(e, 0x100);
    let owner_vt = object(e, 4);
    // The actor: its process (none for a sixth), its owner (+0xa4), its angles and position, its
    // form id, form type, base form, life state, loaded data and 3D, its mover and its bytes.
    e.mem.set_u32(
        actor + 0x68,
        if r.pick(&[0, 1, 1, 1, 1, 1]) == 0 {
            0
        } else {
            process
        },
    );
    let owner_table = e.mem.u32(owner_vt);
    e.mem.set_u32(actor + 0xa4, owner_table);
    for at in [0x24, 0x28, 0x2c] {
        let angle = r.pick(&[
            SMALL[0],
            SMALL[1],
            SMALL[2],
            SMALL[3],
            SMALL[4],
            SMALL[5],
            0x4049_0fdb,
            0x7fc0_0000,
        ]);
        e.mem.set_u32(actor + at, angle);
    }
    for at in [0x30, 0x34, 0x38] {
        let p = r.pick(&SMALL);
        e.mem.set_u32(actor + at, p);
    }
    e.mem.set_u32(actor + 0xc, 0x0001_0000 + seed);
    e.mem
        .set_u8(actor + 4, r.pick(&[0x3b, 0x3c, 0x3e, 0x69]) as u8);
    let base = e.mem.alloc(0x40);
    e.mem.set_u8(base + 4, r.pick(&[0x2b, 0x2b, 0x2a]) as u8);
    e.mem.set_u32(actor + 0x20, base);
    e.mem.set_u32(actor + 0x108, r.pick(&[0, 0, 0, 1, 2, 6]));
    let loaded = e.mem.alloc(0x20);
    e.mem
        .set_u32(loaded + 8, r.pick(&[0x3f80_0000, 0xff7f_ffff, 0xff7f_ffff]));
    e.mem.set_u32(loaded + 0x14, r.pick(&[node, node, node, 0]));
    e.mem
        .set_u32(actor + 0x64, r.pick(&[loaded, loaded, loaded, 0]));
    e.mem.set_u32(actor + 0x190, mover);
    e.mem.set_u32(actor + 0x1ac, r.pick(&[0, 0, 1, 3]));
    e.mem.set_u8(actor + 0x18d, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(actor + 0x104, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(actor + 0x118, r.pick(&[0, 1, 1]) as u8);
    e.mem.set_u8(actor + 0x1b0, r.pick(&[0, 1]) as u8);
    let ragdoll = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0xac, r.pick(&[0, ragdoll]));
    let penetration = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0xb0, r.pick(&[0, penetration]));
    // The parent cell (+0x40, `008d6f30`) and its load state (+0x26).
    let cell = e.mem.alloc(0x40);
    e.mem.set_u8(cell + 0x26, r.pick(&[6, 6, 5]) as u8);
    e.mem.set_u32(actor + 0x40, r.pick(&[cell, cell, 0]));
    // The process: its level, its controller word and knock state.
    e.mem.set_u32(process + 0x28, r.pick(&[0, 0, 1]));
    e.mem
        .set_u32(process + 0x138, r.pick(&[controller, controller, 0]));
    e.mem.set_u8(process + 0x13c, r.pick(&[0, 0, 1, 6]) as u8);
    answer(e, process, 0x28c, r.pick(&[controller, controller, 0]));
    answer(e, process, 0x40c, r.pick(&[0, 6, 1]));
    answer(e, process, 0x6fc, r.pick(&[0, 1]));
    answer(e, process, 0x2d8, r.pick(&[0, 1]));
    answer(e, process, 0x398, r.pick(&[0, 1, 5]));
    // The controller: its flag word, its +0x410 neighbours and its contact list (+0x648, empty).
    let mut flags = 0;
    for bit in CONTROLLER_FLAGS {
        if r.pick(&[0, 1]) == 1 {
            flags |= bit;
        }
    }
    e.mem.set_u32(controller + 0x414, flags);
    // The 3D: its local translate (+0x58) and its fade object (slot 0x10).
    for i in 0..3 {
        let p = r.pick(&SMALL);
        e.mem.set_u32(node + 0x58 + 4 * i, p);
    }
    answer(e, node, 0x10, r.pick(&[0, fade]));
    // The mover's slots.
    answer(e, mover, 0x20, r.pick(&[0, 1, 2]));
    answer(e, mover, 0x24, r.pick(&[0, 1]));
    e.mem.set_u8(mover + 0x70, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(mover + 0x3c, r.pick(&[0, 3]));
    // The player: the actor itself for a quarter of the seeds; its sleep time (+0x654).
    let player = object(e, 0x700);
    e.mem.set_u32(
        PLAYER,
        if r.pick(&[0, 1, 1, 1]) == 0 {
            actor
        } else {
            player
        },
    );
    e.mem.set_u32(player + 0x654, r.pick(&[0, 0, 5]));
    for at in [0x30, 0x34, 0x38] {
        let p = r.pick(&SMALL);
        e.mem.set_u32(player + at, p);
    }
    // The camera (`00524c90`) with its world translate (+0x8c).
    let camera = e.mem.alloc(0x100);
    for i in 0..3 {
        let p = r.pick(&[0, 0x4120_0000, 0x447a_0000]);
        e.mem.set_u32(camera + 0x8c + 4 * i, p);
    }
    // The input vector.
    let input = e.mem.alloc(0x10);
    for i in 0..3 {
        let v = r.pick(&SMALL);
        e.mem.set_u32(input + 4 * i, v);
    }
    // The globals.
    e.mem
        .set_u64(BAD_ANGLE, f64::from(f32::from_bits(0x4049_0fdb)).to_bits());
    e.mem.set_u32(PHYSICS_STEPS + 4, r.pick(&[0, 0, 1, 3]));
    e.mem.set_u32(PERIOD_INDEX, r.pick(&[0, 1, 2, 7]));
    e.mem.set_u32(LAST_PERIOD, r.pick(&[0, 1, 2]));
    e.mem.set_u8(PERIOD_SKIPS, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(MOVE_FRACTION, 0x3f00_0000);
    e.mem
        .set_u32(WARP_DISTANCE + 4, r.pick(&[0x4120_0000, 0x4996_0000]));
    e.mem.set_u64(NO_WATER, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(FADE_REACH, 0x447a_0000);
    e.mem
        .set_u32(CONTROLLER_STEP + 4, r.pick(&[0x3f00_0000, 0x4000_0000]));
    e.mem
        .set_u32(FRAME_TIMER + 0xc, r.pick(&[0x3c88_8889, 0x3dcc_cccd]));
    e.mem.set_u64(RESYNC_DISTANCE, 1.0f64.to_bits());
    e.mem.set_u64(GROUND_MARGIN, 0.5f64.to_bits());
    e.mem
        .set_u32(TIMER_RATE, r.pick(&[0x3f80_0000, 0x4000_0000, 0]));
    e.mem.set_u32(CONTROLLER_FLOAT, 0x3f40_0000);
    for i in 0..3 {
        e.mem.set_u32(INPUT_DEFAULTS + 4 * i, 0x3e00_0000 + i);
    }
    let tes = e.mem.alloc(0x40);
    e.mem.set_u32(tes + 0x34, r.pick(&[0, 0, 1]));
    e.mem.set_u32(TES, tes);
    e.mem.set_u32(VATS_STATE + 8, r.pick(&[0, 4, 4]));
    e.mem.set_u32(VATS_TARGET, r.pick(&[actor, actor, 0]));
    let head = e.mem.alloc(0x100);
    e.mem.set_u32(HEAD_TARGET_A, r.pick(&[0, head]));
    e.mem.set_u32(HEAD_TARGET_B, r.pick(&[0, head]));
    for i in 0..3 {
        e.mem.set_u32(EYE_DIRECTION + 4 * i, 0x3f80_0000);
    }
    e.mem.set_u64(RADIUS_FACTOR, 1.25f64.to_bits());
    e.mem.set_u32(SECOND_KEY, 0x0bad_0626);
    // The Havok scale (`004a3e90`).
    e.mem.set_f32(0x011c_582c, 0.142_857_15);
    // The stand-ins' answers.
    for tag in 1u32..0x80 {
        set_answer(e, tag, r.pick(&[0, 1]));
    }
    // The camera (`00524c90`), after the loop above.
    set_answer(e, 0x06, camera);
    // The warp: the blocked test (tag 7) mostly false and the navmesh (tag 9) mostly found.
    set_answer(e, 0x07, r.pick(&[0, 0, 0, 1]));
    set_answer(e, 0x09, r.pick(&[1, 1, 0]));
    set_answer(e, 0x0a, r.pick(&[0x3f00_0000, 0x4000_0000, 0x7fc0_0000]));
    set_answer(e, 0x0b, r.pick(&[0, 2, 5, 5]));
    set_answer(e, 0x0c, r.pick(&[0x3f80_0000, 0x4040_0000]));
    set_answer(
        e,
        0x0d,
        r.pick(&[0xff7f_ffff, 0x3f00_0000, 0x4040_0000, 0x7fc0_0000]),
    );
    for tag in [0x04, 0x11, 0x1b, 0x1c, 0x1f, 0x45, 0x75] {
        set_answer(e, tag, r.pick(&[0x3f80_0000, 0x3f00_0000, 0]));
    }
    set_answer(e, 0x1d, r.pick(&FLOATS));
    // The walk and run speeds (the actor's slots 0x458 and 0x45c, which `Actor::GetCurrentSpeed`
    // reaches with no process holding cached values).
    let speed = r.pick(&[0, 0x4000_0000]);
    answer(e, actor, 0x458, speed);
    answer(e, actor, 0x45c, speed);
    set_answer(e, 0x22, r.pick(&[0x3f00_0000, 0x4000_0000]));
    set_answer(e, 0x23, r.pick(&[0x3f00_0000, 0x3e80_0000]));
    set_answer(e, 0x24, r.pick(&[0x4120_0000, 0, 0x7fc0_0000]));
    // `Actor::Move`'s answers (as `typed_ai_movement`'s world).
    set_answer(e, 0x26, r.pick(&[0, 0, 0, 1]));
    set_answer(e, 0x27, r.pick(&[1, 1, 1, 0]));
    set_answer(
        e,
        0x28,
        r.pick(&[0x41a0_0000, 0x41a0_0000, 0x40a0_0000, 0x7fc0_0000]),
    );
    set_answer(
        e,
        0x29,
        r.pick(&[0x4000_0000, 0x4000_0000, 0xbf80_0000, 0x7fc0_0000]),
    );
    set_answer(e, 0x2a, r.pick(&[0, 0, 1]));
    set_answer(e, 0x2e, 0x0bad_002e);
    set_answer(e, 0x32, r.pick(&[0, 37, 99, 150]));
    set_answer(e, 0x3f, 1);
    e.mem
        .set_u32(0x011c_ff94 + 4, r.pick(&[0x4120_0000, 0x4040_0000]));
    e.mem.set_u32(0x011d_1410 + 4, r.pick(&[0x3f80_0000, 0]));
    e.mem.set_u32(0x011d_0d20 + 4, 0x3f80_0000);
    e.mem
        .set_u32(0x011d_f6ec + 4, r.pick(&[0x4000_0000, 0x4120_0000]));
    e.mem.set_u32(0x011d_108c + 4, 0x3f00_0000);
    e.mem.set_u32(0x011d_10c8 + 4, r.pick(&[0, 50, 100]));
    e.mem.set_u64(0x0101_2060, 0);
    // The movement step's answers.
    set_answer(e, 0x40, r.pick(&[0x3f80_0000, 0x3e80_0000]));
    for tag in [0x47, 0x48, 0x49, 0x56, 0x6a, 0x6b, 0x6d, 0x6e] {
        set_answer(
            e,
            tag,
            r.pick(&[0x3f80_0000, 0x4000_0000, 0x3f00_0000, 0xbf80_0000]),
        );
    }
    // The cached values' owner (+0xa8) of the actor and the player: the eye level (`008be940`,
    // this family's) answers its slot 0x2c (tag 0x47's word), neither process holding cached
    // values.
    let cached_owner = object(e, 4);
    let table = e.mem.u32(cached_owner);
    e.mem.set_u32(actor + 0xa8, table);
    e.mem.set_u32(player + 0xa8, table);
    let eye = e.mem.u32(ANSWERS + 4 * 0x47);
    answer(e, cached_owner, 0x2c, eye);
    let accumulator = e.mem.alloc(0x10);
    set_answer(e, 0x4a, r.pick(&[0, accumulator]));
    let animation = e.mem.alloc(0x10);
    set_answer(e, 0x55, r.pick(&[0, animation]));
    let collision = e.mem.alloc(0x10);
    set_answer(e, 0x5b, r.pick(&[0, collision, collision]));
    let entry = e.mem.alloc(0x14);
    set_answer(e, 0x5d, r.pick(&[0, entry, entry]));
    // The rigid body (a vtable), its list (nodes of two words: a node object, the next), the
    // nodes' constraint handles (slot 0x44), the handles' proxies and links.
    let body = object(e, 0x20);
    e.mem.set_u32(entry + 0x10, body);
    let list = e.mem.alloc(0x20);
    let node_a = object(e, 0x40);
    let node_b = object(e, 0x40);
    e.mem.set_u32(list, r.pick(&[node_a, 0]));
    e.mem.set_u32(list + 4, list + 0x10);
    e.mem.set_u32(list + 0x10, node_b);
    e.mem.set_u32(list + 0x14, 0);
    set_answer(e, 0x60, r.pick(&[0, list, list]));
    let found = e.mem.alloc(0x80);
    set_answer(e, 0x5e, r.pick(&[0, found]));
    let handle = e.mem.alloc(0x40);
    let link = e.mem.alloc(8);
    // The link's word: the handle's target (its float at +0xac set by the second pass).
    let linked = e.mem.alloc(0x100);
    e.mem.set_u32(link, linked);
    e.mem.set_u32(handle + 0xc, r.pick(&[0, link]));
    answer(e, node_a, 0x44, r.pick(&[0, handle]));
    answer(e, node_b, 0x44, r.pick(&[handle, 0]));
    set_answer(e, 0x66, r.pick(&[0x1d, 3]));
    let proxy = e.mem.alloc(0x80);
    // The proxy's form (+0xc): the target the handles' helpers write to.
    let proxy_form = e.mem.alloc(0x100);
    e.mem.set_u32(proxy + 0xc, proxy_form);
    set_answer(e, 0x7a, r.pick(&[0, proxy]));
    // The step's proxy lookup (`004ae750`) runs its translation: `00620b80` (tag 0x7a) answers it.
    // The muzzle and the controller word.
    set_answer(e, 0x79, 0x0bad_0079);
    // The owner's slot 8 (an actor value) and its slot 0 (without a process).
    answer(e, actor + 0xa4, 8, r.pick(&[0, 1, 0xffff_ffff]));
    // The actor's slots' answers.
    answer(e, actor, 0x100, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x224, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x214, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x4b4, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x2e8, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x230, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x38c, r.pick(&[0, 1]));
    answer(e, actor, 0x2bc, r.pick(&FLOATS));
    answer(e, actor, 0x1d0, r.pick(&[node, node, 0]));
    let location = e.mem.alloc(0x10);
    for i in 0..3 {
        let p = r.pick(&SMALL);
        e.mem.set_u32(location + 4 * i, p);
    }
    answer(e, actor, 0x1f4, location);
    answer(e, actor, 0x360, r.pick(&[0, 1]));
    answer(e, actor, 0x218, r.pick(&[0, 1]));
    answer(e, actor, 0x130, 0x0bad_0130);
    if real_slots {
        let picks: [(u32, u32, u32); 16] = [
            (actor, 0x100, 0x008d_0360),
            (
                actor,
                0x224,
                r.pick(&[0x008d_0360, 0x0057_25b0, 0x0057_25b0]),
            ),
            (actor, 0x214, r.pick(&[0x008d_8800, 0x00ac_bb70])),
            (actor, 0x4b4, 0x0087_d750),
            (actor, 0x2e8, 0x0087_d6a0),
            (actor, 0x230, 0x0088_4560),
            (actor, 0x38c, 0x008d_0360),
            (actor, 0x2a8, 0x0093_1620),
            (actor, 0x2bc, 0x008b_d7b0),
            (actor, 0x1d0, 0x0043_fcd0),
            (actor, 0x1f4, 0x008a_e4c0),
            (actor, 0x22c, 0x0088_44f0),
            (actor, 0x250, 0x008a_62b0),
            (actor + 0xa4, 8, r.pick(&[0x0088_0580, 0x008d_4840])),
            (process, 0x28c, 0x008d_8480),
            (process, 0x40c, 0x008d_8540),
        ];
        for (o, s, target) in picks {
            if r.pick(&[0, 1, 1]) != 0 {
                real(e, o, s, target);
            }
        }
        if r.pick(&[0, 1]) == 1 {
            real(e, mover, 0x20, 0x009d_db70);
        }
        // A third of the seeds (from the seed, so the picks keep their streams): the tests of a
        // reference that is not an actor (a projectile moves too) hold `0047c850` (false).
        if seed % 3 == 2 {
            for s in [0x100, 0x4b4, 0x2e8, 0x230] {
                real(e, actor, s, 0x0047_c850);
            }
        }
    }
    // A signalling NaN in the angles for a seventh of the seeds (from the seed): the exe quiets it
    // where it loads them with `FLD`.
    if seed % 7 == 3 {
        e.mem.set_u32(actor + 0x2c, 0x7f80_0001);
        e.mem.set_u32(actor + 0x24, 0x7f80_0001);
    }
    // The animations: the process's (slot 0x1b8, `Actor::GetAnimation`'s) for even seeds, the
    // actor's (slot 0x1e4) for two thirds (from the seed, so the picks above keep their streams).
    let animation = e.mem.alloc(0x40);
    answer(e, process, 0x1b8, if seed % 2 == 0 { animation } else { 0 });
    answer(e, actor, 0x1e4, if seed % 3 != 0 { animation } else { 0 });
    // The controller's step (slot 0xc8, `00c70b60`) flips its flag 0x800 for a quarter of the seeds (from
    // the seed): the second test of the flag (`00930069`) reads it after the step.
    set_answer(e, STEP_FLIP, if seed % 4 == 1 { 0x800 } else { 0 });
    // The thread test (`008c7aa0`, typed): the gate's value (`011c3ea8`) above 1 for two thirds of the
    // seeds, with the enabled flag set, takes its tests (the stages, all 0, answer yes); the queue's
    // object (`011df1a8`) for the sync.
    e.mem
        .set_u32(0x011c_3ea8, if seed % 3 != 0 { 2 } else { 0 });
    e.mem.set_u8(0x011d_fa19, 1);
    let queue = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_f1a8, queue);
    World {
        actor,
        controller,
        input,
    }
}

/// The callees the translations call and the typed bodies do in place: the controller's flag
/// tests and setters, the setting values, the angles and the position, the world translates, the
/// timer rate and the frame timer's step, the period index, the zero vector and the controller's
/// part, the C runtime's tests, the empty scope marks, the new points, the getters of the process,
/// the base form, the form type, the form id, the cell's load state, the combat byte, the turret
/// byte, the player's sleep time, the list's node and next; the slots' constant bodies; and the
/// failed destination's reset (`ActorMover`'s, in place).
const IN_PLACE: &[u32] = &[
    0x004f_8960,
    0x0045_cd60,
    0x008d_8540,
    0x005d_43c0,
    0x0041_81e0,
    0x005f_36f0,
    0x0062_1270,
    0x0062_1240,
    0x0062_9670,
    0x0062_9650,
    0x0088_b0c0,
    0x0088_b0a0,
    0x008a_5170,
    0x0089_d600,
    0x0045_8b20,
    0x0040_3e20,
    0x0043_d4d0,
    0x0043_0830,
    0x0043_6aa0,
    0x0045_bb80,
    0x0043_c490,
    0x0071_6440,
    0x0084_d030,
    0x00ec_75b1,
    0x00ec_7595,
    0x0068_15c0,
    0x0041_6870,
    0x0084_e3a0,
    0x0048_3710,
    0x0093_1d70,
    0x0093_04a0,
    0x0093_04b0,
    0x0093_04d0,
    0x0093_0540,
    0x0093_0570,
    0x0093_05a0,
    0x0093_05d0,
    0x0093_0600,
    0x0093_0620,
    0x0094_df60,
    0x0044_ddc0,
    0x0057_25b0,
    0x008d_8520,
    0x007a_f430,
    0x0040_1170,
    0x0049_3bb0,
    0x0087_eeb0,
    0x0045_0ff0,
    0x0055_9450,
    0x0072_6070,
    0x008d_0360,
    0x0047_c850,
    0x00ac_bb70,
    0x006d_2c00,
];

/// The other families' typed callees, by address in these tests.
const BY_ADDRESS: &[u32] = &[
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x004b_4500,
    0x0063_c8a0,
    0x0043_9ef0,
    0x0043_9e90,
    0x004a_7290,
    0x004a_3e00,
    0x008d_6f30,
    0x0043_fcd0,
    0x008a_e4c0,
    0x0088_44f0,
    0x0070_50d0,
    0x005f_0c40,
    0x005f_0c80,
    0x0041_a250,
    0x0041_8900,
    0x004a_e750,
    0x0045_7990,
    0x004a_3760,
    0x008c_71b0,
    0x00b4_f5c0,
    0x006d_2c20,
    0x0068_38b0,
    0x0065_3270,
    0x0043_b4f0,
    0x0053_30e0,
    0x0062_1270,
    0x0040_8d60,
    0x0041_81e0,
    0x0049_3bb0,
];

/// The common part of every test here.
trait Common {
    fn common(self) -> Diff;
    /// For the small members that are themselves in [`IN_PLACE`] (the bodies done in place by the
    /// others): only their own callees done in place (the controller's flag test and setter, the
    /// word at 0) left out.
    fn plain(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&DISTANT_TERRAIN)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(8000)
            .stack_bytes(0x40)
    }
    fn plain(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(&[0x0062_1270, 0x0062_9670, 0x0055_9450])
            .max_calls(8000)
    }
}

/// The steps the bodies get: a 60th of a second, 0.0 and a signalling NaN.
const TIMES: [u32; 3] = [0x3c88_8889, 0, 0x7f80_0001];
/// The flags `Move` and `Actor::Move` get: none of the low six bits, some, and a high one alone.
const MOVE_FLAGS: [u32; 3] = [0, 0x21, 0x40];

#[test]
fn move_mobile_object() {
    Diff::new(entry!(
        0x0092_f260,
        mobile_object::move_by(Ptr<_>, f32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&TIMES),
        Input::Of(&MOVE_FLAGS[1..]),
        Input::Flag,
    ])
    .max_cases(1536)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(3) != 0);
        vec![w.actor, case.word(1), w.input, case.word(2)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn move_actor() {
    Diff::new(entry!(
        0x008a_62b0,
        movement::actor_move(Ptr<_>, f32, u32, u32) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&TIMES[..2]),
        Input::Of(&MOVE_FLAGS),
        Input::Flag,
    ])
    .max_cases(1536)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(3) != 0);
        vec![w.actor, case.word(1), w.input, case.word(2)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn move_step() {
    Diff::new(entry!(0x0088_6cb0, movement_step::step(Ptr<_>, f32, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Flag])
        .max_cases(768)
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(2) != 0);
            vec![w.actor, case.word(1), 0]
        })
        .run()
        .assert_same();
}

/// A constraint handle of a seed (`world`'s stand-ins): its link (+0xc) to a word for two thirds of
/// the seeds, none for the rest; with `target`, the link's word is a new object of 0x100 bytes.
fn handle(e: &mut Engine, seed: u32, target: bool) -> u32 {
    world(e, seed, false);
    let handle = e.mem.alloc(0x40);
    let link = e.mem.alloc(8);
    let word = if target {
        e.mem.alloc(0x100)
    } else {
        0x0bad_0a10
    };
    e.mem.set_u32(link, word);
    e.mem
        .set_u32(handle + 0xc, if seed % 3 == 0 { 0 } else { link });
    handle
}

/// The common part of the helpers' Diffs: a seed's handle or controller (`handle`, its flag word
/// at +0x414 from the seed) and a byte or word from `words`.
trait OnHandle {
    fn on_handle(self, words: &'static [u32]) -> Diff;
}

impl OnHandle for Diff {
    fn on_handle(self, words: &'static [u32]) -> Diff {
        self.common()
            .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(words)])
            .setup(|e, case| {
                world(e, case.word(0), false);
                let this = e.mem.alloc(0x600);
                e.mem.set_u32(this + 0xc, 0);
                e.mem
                    .set_u32(this + 0x414, case.word(0).wrapping_mul(0x1111));
                vec![this, case.word(1)]
            })
    }
}

/// Bytes and words the helpers get.
const BYTES: [u32; 3] = [0, 1, 0x100];
const WORDS: [u32; 3] = [0, 1, 0x1234_5678];

#[test]
fn move_step_helpers() {
    Diff::new(entry!(
        0x0088_6b30,
        movement_step::bip_step(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.actor, w.input]
    })
    .run()
    .assert_same();
    // The constraint handle's target: a proxy (tag 0x7a), a link, or neither.
    Diff::new(entry!(
        0x0088_7a10,
        movement_step::handle_target(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..64])])
    .setup(|e, case| vec![handle(e, case.word(0), false)])
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_7a80, movement_step::set_motor(Ptr<_>, u8)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..64]), Input::Of(&BYTES)])
        .setup(|e, case| vec![handle(e, case.word(0), false), case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_7ac0,
        movement_step::set_target_float(Ptr<_>, f32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(&FLOATS)])
    .setup(|e, case| vec![handle(e, case.word(0), true), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_7b40,
        movement_step::set_proxy_byte(Ptr<_>, u8)
    ))
    .on_handle(&BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_6c80,
        movement_step::set_flag_1000(Ptr<_>, u8)
    ))
    .on_handle(&BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_79d0,
        movement_step::set_flag_40000(Ptr<_>, u8)
    ))
    .on_handle(&BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_7af0,
        movement_step::set_proxy_value(Ptr<_>, u32)
    ))
    .on_handle(&WORDS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_7b20,
        movement_step::set_value_40(Ptr<_>, u32)
    ))
    .on_handle(&WORDS)
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_7b70, movement_step::set_byte_5c(Ptr<_>, u8)))
        .on_handle(&BYTES)
        .run()
        .assert_same();
}

/// The controller's flag words the tests and setters get.
static FLAGS: [u32; 7] = [0, 0x20, 0x100, 0x40000, 0x0200_0000, 0x0400_0000, u32::MAX];

/// The common part of the controller's Diffs: a controller (0x600 bytes) whose flag set (+0x410,
/// its word at +4, and `this`'s own +4 for `009304b0`) holds the case's flags, +0x18 its flag 0x20,
/// +0x434 a word from them; and the global float `00930620` copies (a signalling NaN for odd seeds).
trait OnController {
    fn on_controller(self) -> Diff;
    fn on_controller_with(self, words: &'static [u32]) -> Diff;
}

impl OnController for Diff {
    fn on_controller(self) -> Diff {
        self.plain()
            .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&FLAGS)])
            .setup(|e, case| {
                world(e, case.word(0), false);
                let c = e.mem.alloc(0x600);
                e.mem.set_u32(c + 4, case.word(1));
                e.mem.set_u32(c + 0x18, case.word(1) & 0x20);
                e.mem.set_u32(c + 0x414, case.word(1));
                e.mem.set_u32(c + 0x434, case.word(1) ^ 0x55);
                let float = [0x3f80_0000, 0x7f80_0001][case.word(0) as usize & 1];
                e.mem.set_u32(CONTROLLER_FLOAT, float);
                vec![c]
            })
    }
    fn on_controller_with(self, words: &'static [u32]) -> Diff {
        self.plain()
            .inputs(&[Input::Of(&FLAGS), Input::Of(words)])
            .setup(|e, case| {
                stand_ins(e);
                let c = e.mem.alloc(0x600);
                e.mem.set_u32(c + 0x414, case.word(0));
                vec![c, case.word(1)]
            })
    }
}

#[test]
fn move_controller_flags_and_setters() {
    Diff::new(entry!(0x0093_04b0, mobile_object::flag_20(Ptr<_>) -> bool))
        .on_controller()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_0570,
        mobile_object::flag_40000(Ptr<_>) -> bool
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_05a0,
        mobile_object::flag_2000000(Ptr<_>) -> bool
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_05d0,
        mobile_object::flag_4000000(Ptr<_>) -> bool
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_0620, mobile_object::copy_float_530(Ptr<_>)))
        .on_controller()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_0c50,
        mobile_object::word_18_set(Ptr<_>) -> bool
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1580,
        mobile_object::word_at_434(Ptr<_>) -> u32
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_04d0,
        mobile_object::init_step_record(Ptr<_>) -> u32
    ))
    .on_controller()
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_0540, mobile_object::set_flag_100(Ptr<_>, u8)))
        .on_controller_with(&BYTES)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_1530,
        mobile_object::set_flag_400000(Ptr<_>, u8)
    ))
    .on_controller_with(&BYTES)
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_14f0, mobile_object::set_byte_97(Ptr<_>, u8)))
        .on_controller_with(&BYTES)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1510, mobile_object::set_byte_96(Ptr<_>, u8)))
        .on_controller_with(&BYTES)
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_15a0, mobile_object::set_byte_241(Ptr<_>, u8)))
        .on_controller_with(&BYTES)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_0600,
        mobile_object::set_float_558(Ptr<_>, f32)
    ))
    .on_controller_with(&FLOATS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_14d0,
        mobile_object::set_float_ac(Ptr<_>, f32)
    ))
    .on_controller_with(&FLOATS)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1560,
        mobile_object::set_float_55c(Ptr<_>, f32)
    ))
    .on_controller_with(&FLOATS)
    .run()
    .assert_same();
    Diff::new(entry!(0x0093_04a0, mobile_object::period_index() -> u32))
        .plain()
        .inputs(&[Input::Of(&[0, 1, 0x8000_0000])])
        .setup(|e, case| {
            stand_ins(e);
            e.mem.set_u32(PERIOD_INDEX, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0093_06b0,
        mobile_object::state_is_5(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..32])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.controller]
    })
    .run()
    .assert_same();
}

#[test]
fn move_controller_process_level_and_dialogue() {
    Diff::new(entry!(
        0x0093_06d0,
        mobile_object::char_controller(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_1850,
        mobile_object::current_process_type(Ptr<_>) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..32])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3840,
        mobile_object::in_dialogue_with_player(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..64])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

/// The sleep times `0094df60` reads: none, one, a negative one (`JLE`: not sleeping).
const SLEEP_TIMES: [u32; 4] = [0, 1, 0x7fff_ffff, 0xffff_fff0];

#[test]
fn move_sleeping_force_next_update_and_faction() {
    Diff::new(entry!(
        0x0094_df60,
        movement::is_sleeping_or_resting(Ptr<_>) -> bool
    ))
    .plain()
    .inputs(&[Input::Of(&SLEEP_TIMES)])
    .setup(|e, case| {
        stand_ins(e);
        let player = e.mem.alloc(0x700);
        e.mem.set_u32(player + 0x654, case.word(0));
        vec![player]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0056_6950,
        movement::force_next_update(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let actor = e.mem.alloc(0x200);
        e.mem.set_u8(actor + 0x18d, case.word(0) as u8);
        vec![actor]
    })
    .run()
    .assert_same();
    // The faction changes (`0042e800` on the actor's extra data list, run as its translation; its
    // lookup `00410220` answers tag 0x7f: none or an object), the base form's list test and the
    // changes' tests (tags 0x7c-0x7e) answer the seed's words.
    Diff::new(entry!(
        0x008b_8e90,
        movement::is_in_faction(Ptr<_>, u32) -> bool
    ))
    .common()
    .goes_by_address(&[0x0042_e800])
    .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(&[0x0bad_fac1])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        let mut r = Rng(u64::from(case.word(0)) * 0x9e37_79b9);
        for tag in [0x7c, 0x7d, 0x7e] {
            set_answer(e, tag, r.pick(&[0, 1, 0x100]));
        }
        let changes = e.mem.alloc(0x20);
        set_answer(e, 0x7f, r.pick(&[0, changes]));
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

/// How many log entries carry `tag` (word 0 of a call).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// Every branch of `Move` and the movement step is taken by some seed of the Diffs' worlds (on
/// the translations, the real slots on and off).
#[test]
fn move_bodies_reach_their_branches() {
    // (row, function, the tag that shows the branch)
    let rows: [(&str, u32, u32); 30] = [
        ("0092f260: a bad angle logged", 0x0092_f260, 0x01),
        ("0092f260: a skipped period's 3D move", 0x0092_f260, 0x03),
        ("0092f260: the inverse turn", 0x0092_f260, 0x04),
        ("0092f260: the controller can move", 0x0092_f260, 0x05),
        ("0092f260: the warp's navmesh", 0x0092_f260, 0x09),
        ("0092f260: the warp's water height", 0x0092_f260, 0x0c),
        ("0092f260: the warp's no-water kind", 0x0092_f260, 0x2a),
        ("0092f260: the warp's ground sync", 0x0092_f260, 0x10),
        ("0092f260: the warp's location", 0x0092_f260, 0x8000 | 0x2a8),
        ("0092f260: the looking matrix", 0x0092_f260, 0x1b),
        ("0092f260: the fade test", 0x0092_f260, 0x1e),
        ("0092f260: the controller's position", 0x0092_f260, 0x1f),
        ("0092f260: the speed", 0x0092_f260, 0x8000 | 0x458),
        ("0092f260: an immobile step", 0x0092_f260, 0x21),
        (
            "0092f260: the step through the slot",
            0x0092_f260,
            0x8000 | 0xc8,
        ),
        ("0092f260: the radius", 0x0092_f260, 0x22),
        ("0092f260: the ground", 0x0092_f260, 0x24),
        ("0092f260: the heading set", 0x0092_f260, 0x8000 | 0x2c4),
        ("0092f260: the actor's after step", 0x0092_f260, 0x25),
        ("0092f260: the can-move flag set", 0x0092_f260, 0x19),
        ("00886cb0: VATS' multiplier", 0x0088_6cb0, 0x40),
        ("00886cb0: in combat", 0x0088_6cb0, 0x41),
        ("00886cb0: the bip transform", 0x0088_6cb0, 0x74),
        ("00886cb0: the mover's step", 0x0088_6cb0, 0x8000 | 0x24),
        ("00886cb0: the animation's step", 0x0088_6cb0, 0x45),
        (
            "00886cb0: Actor::Move through the slot",
            0x0088_6cb0,
            0x8000 | 0x250,
        ),
        ("00886cb0: the accumulator told", 0x0088_6cb0, 0x4c),
        ("00886cb0: the knock-down", 0x0088_6cb0, 0x52),
        ("00886cb0: the death animation", 0x0088_6cb0, 0x54),
        ("00886cb0: the collision re-sync", 0x0088_6cb0, 0x5c),
    ];
    let more: [(&str, u32, u32); 8] = [
        ("00886cb0: a body added", 0x0088_6cb0, 0x65),
        ("00886cb0: kind 0x1d", 0x0088_6cb0, 0x68),
        ("00886cb0: the first pass's rotation", 0x0088_6cb0, 0x6c),
        ("00886cb0: the second pass's clamp", 0x0088_6cb0, 0x6f),
        ("00886cb0: the motor", 0x0088_6cb0, 0x77),
        ("00886cb0: the sync queued", 0x0088_6cb0, 0x72),
        ("00886cb0: the sync", 0x0088_6cb0, 0x73),
        ("00886cb0: the eye", 0x0088_6cb0, 0x47),
    ];
    let mut taken = vec![0u32; rows.len() + more.len()];
    for &seed in &SEEDS {
        for real_slots in [false, true] {
            for (row, t) in rows.iter().chain(more.iter()).zip(taken.iter_mut()) {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed, real_slots);
                // The eye level logs here (this family's, so no Diff may double it).
                e.register(0x008b_e940, logged_float::<0x47>);
                // The controller flag's sync (the AI family's, run by the Diffs) as a logged
                // stand-in here, where no family is on: it shows the branch.
                e.register(0x008b_00c0, logged::<0x41>);
                // The can-move flag's setter and the contacts (the AI family's) likewise.
                e.register(0x008e_2680, logged::<0x19>);
                e.register(0x008b_8f90, logged::<0x25>);
                let words = if row.1 == 0x0092_f260 {
                    vec![w.actor, 0x3c88_8889, w.input, 0x21]
                } else {
                    vec![w.actor, if seed % 2 == 0 { 0 } else { 0x3c88_8889 }, 0]
                };
                e.call(row.1, &words);
                if count(&e, row.2) > 0 {
                    *t += 1;
                }
            }
        }
    }
    for (row, t) in rows.iter().chain(more.iter()).zip(taken) {
        assert!(t > 0, "{}: no seed of {}", row.0, SEEDS.len());
    }
    // `Actor::Move` (`008a62b0`), called itself: (row, its flags, the tag that shows the branch,
    // whether the branch shows the tag or its absence).
    let moves: [(&str, u32, u32, bool); 10] = [
        ("008a62b0: in dialogue, stays", 0, 0x1a, false),
        ("008a62b0: moved", 0x21, 0x1a, true),
        ("008a62b0: on the ground", 0x21, 0x28, true),
        ("008a62b0: the fall's power", 0x21, 0x29, true),
        ("008a62b0: a creature asked", 0x21, 0x2a, true),
        ("008a62b0: the world space asked", 0x21, 0x2b, true),
        ("008a62b0: the damage slot", 0x21, 0x8000 | 0x338, true),
        ("008a62b0: the landing", 0x21, 0x30, true),
        ("008a62b0: a leg hurt", 0x21, 0x8000 | 0x3ac, true),
        ("008a62b0: the pain", 0x21, 0x3f, true),
    ];
    let mut moved = [0u32; 10];
    for &seed in &SEEDS {
        for real_slots in [false, true] {
            for (row, t) in moves.iter().zip(moved.iter_mut()) {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed, real_slots);
                e.call(0x008a_62b0, &[w.actor, 0x3c88_8889, w.input, row.1]);
                if (count(&e, row.2) > 0) == row.3 {
                    *t += 1;
                }
            }
        }
    }
    for (row, t) in moves.iter().zip(moved) {
        assert!(t > 0, "{}: no seed of {}", row.0, SEEDS.len());
    }
}

/// The process lists (`011e0e80`) with level 0 holding the world's actor alone: its array at +4
/// (the elements, their count and each level's head and tail).
fn lists_of(e: &mut Engine, actor: u32) -> u32 {
    const LISTS: u32 = 0x011e_0e80;
    e.map(LISTS & !0xfff, 0x1000);
    let elements = e.mem.alloc(4);
    e.mem.set_u32(elements, actor);
    let array = LISTS + 4;
    e.mem.set_u32(array + 4, elements);
    for at in [8, 0xa, 0xc] {
        e.mem.set_u16(array + at, 1);
    }
    for level in 0..4u32 {
        e.mem
            .set_u32(array + 0x10 + 4 * level, u32::from(level != 0));
        e.mem.set_u32(array + 0x20 + 4 * level, 1);
    }
    LISTS
}

/// The movement pass (`0096db30`, `process_lists`) over an actor whose slot 0x348 holds the step
/// (`00886cb0`): the pass's typed call of the step, compared (the other process lists' Diffs keep a
/// stand-in there).
#[test]
fn move_pass_with_the_step_in_its_slot() {
    Diff::new(entry!(
        0x0096_db30,
        engine_typed::ai::process_lists::movement_pass(Ptr<_>, f32, u8, u32)
    ))
    .common()
    .goes_by_address(&[0x007d_f1f0, 0x005d_e0f0, 0x005b_e5c0, 0x0096_8670])
    .ignore_calls(&[0x0071_7e50])
    .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES[..2]), Input::Flag])
    .max_cases(512)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        real(e, w.actor, 0x348, 0x0088_6cb0);
        // The pass's callees: the process's move and the steps of an object that is not an actor.
        e.register(0x008e_51b0, logged::<0x7b>);
        e.register(0x009b_ec10, logged::<0x7b>);
        e.register(0x009a_e580, logged::<0x7b>);
        lists_of(e, w.actor);
        vec![0x55, case.word(1), case.word(2), 0]
    })
    .run()
    .assert_same();
}
