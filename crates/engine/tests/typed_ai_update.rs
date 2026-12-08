//! The differential test of the AI family's per-frame update callees
//! (`engine_typed::ai::actor_update`) against their translations: the AI task manager's thread
//! test (`008c7aa0`) with its table and flags, `Actor::UpdateMagic` (`008c3c40`) with the
//! regeneration steps (`0088b510`, `0088b5a0`, `0088b660`), the process's byte and flag tests and
//! `Actor::GetFatigue`, the timed update (`008b3230`), `HighProcess::RandomlyPlaySpecialIdles`
//! (`008dafd0`) and `CheckforNewPackage` (`008da670`), `Actor::IsEating`, `CanUseIdle` with the
//! form array's getter, `IsAtPoint` and `GetHeight` with the cached height,
//! `HighProcess::RemoveDetectionActor` and the one-load getters and setters.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word
//! each; its base form, process, magic caster and target and actor value owner (embedded objects
//! with vtables of stand-ins), mover, position and last magic clock), its process (a vtable of
//! stand-ins; its flag object, flag byte, fade state, cached height, level, idle to play, package
//! timer and hour, and the two detection lists of a few nodes whose states name the actor or
//! another), packages of a few types with their procedure tables, an idle chain and a form array,
//! a 3D node with its bound, and the globals the bodies read (the player, the VATS mode and target,
//! the frame time, the settings, the AI task manager's flags, object and table). Every callee that
//! is not a member is a stand-in that logs its words and answers the seed's word (floats among
//! them NaNs, a signalling NaN included); the list removals and `_ftol2` run as the translations
//! on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{cases, Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_update, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
/// The world's seeds.
const SEEDS: [u32; 96] = seeds();

const fn seeds() -> [u32; 96] {
    let mut s = [0u32; 96];
    let mut i = 0;
    while i < 96 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The globals the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const FRAME_TIMER: u32 = 0x011f_6394;
const VATS_STATE: u32 = 0x011f_2250;
const VATS_TARGET: u32 = 0x011f_21cc;
const SYSTEM_CLOCK: u32 = 0x011e_0e2c;
const PROCEDURE_TABLES: u32 = 0x011a_3ff0;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const SPECIAL_IDLE_DISTANCE: u32 = 0x011c_d674;
const SPECIAL_IDLE_TIMER: u32 = 0x011c_dd30;
const SECOND_FLAG: u32 = 0x011d_fa18;
const ENABLED_FLAG: u32 = 0x011d_fa19;
const CURRENT_OBJECT: u32 = 0x011d_f1a8;
const PROCEDURE_OWNER: u32 = 0x011d_ea0c;
const THREAD_TABLE: u32 = 0x011d_fa50;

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
    if a.is_empty() {
        log(e, tag, 0);
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * (tag & 0xff))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// How many times the log holds `tag` (its first word).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG).min(LOG_MAX);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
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

/// Floats from the seed's picks: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 10] = [
    0xbf80_0000,
    0,
    0x8000_0000,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x42c8_0000,
    0xc0c0_0000,
    0x3a83_126f,
];

/// The exe's constants the bodies read (doubles, then floats), as the exe holds them.
const DOUBLES: [(u32, u64); 7] = [
    (0x0101_2060, 0),
    (0x0101_2070, 0x3ff0_0000_0000_0000),
    (0x0101_2640, 0x40ac_2000_0000_0000),
    (0x0102_90d0, 0x3fd3_3333_4000_0000),
    (0x0102_40c0, 0x4050_0000_0000_0000),
    (0x0101_db88, 0x403e_0000_0000_0000),
    (0x0102_f070, 0x4040_0000_0000_0000),
];
const FLOAT_CONSTANTS: [(u32, u32); 4] = [
    (0x0101_7d00, 0x3a83_126f),
    (0x0101_7868, 0x41a0_0000),
    (0x0101_e704, 0x4300_0000),
    (0x0101_e340, 0x4200_0000),
];

/// The tags of the stand-ins that answer pointers of the world (set per seed).
const GATE: u32 = 0x02;
const ROOT_ARRAY: u32 = 0x11;
const LOOSE_ARRAY: u32 = 0x12;
const EXTRA_PACKAGE: u32 = 0x15;
const SOUND_DATA: u32 = 0x38;
const BOUNDS: u32 = 0x60;

/// The stand-ins (tags answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    // The other reference (a detection state's actor, an idle that is not the actor's): an empty page.
    e.map(0x0500_0000, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_d000,
        0x0101_e000,
        0x0102_4000,
        0x0102_9000,
        0x0102_f000,
        0x011a_3000,
        0x011c_b000,
        0x011c_d000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_2000,
        0x011f_4000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    for (at, bits) in DOUBLES {
        e.mem.set_u64(at, bits);
    }
    for (at, bits) in FLOAT_CONSTANTS {
        e.mem.set_u32(at, bits);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x10 0x14 0x34 0x40 0x44 0x148 0x1d0 0x1d8 0x1dc 0x1e4 0x1f4 0x20c 0x214 0x21c 0x22c
        0x234 0x23c 0x27c 0x280 0x28c 0x338 0x360 0x3ac 0x3d8 0x3dc 0x3e4 0x3e8 0x434 0x590 0x594 0x700
        0x0 0x8 0x30);
    macro_rules! float_slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot_float::<$s>); )* };
    }
    float_slots!(0x4 0xc 0x24 0x334);
    // The slot 0x14 of the owner answers a float; the mover's slot 0x14 only logs; the slot 0x20 of
    // the cached values' owner answers a float, the mover's (its flags, `008846e0`) a word: one
    // stand-in each, its answer read as a float or a word as the caller takes it.
    macro_rules! word_or_float_slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, |e, a| {
            log_words(e, 0x8000 | $s, a);
            let vt = e.mem.u32(a[0]);
            let word = e.mem.u32(vt + VT_SLOTS + $s);
            Ret {
                eax: word,
                st0: f64::from(f32::from_bits(word)),
                ..Ret::default()
            }
        }); )* };
    }
    word_or_float_slots!(0x14 0x20);
    macro_rules! logged_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged::<$t>); )* };
    }
    logged_at!(
        0x0087_a730 => 0x01, 0x0043_d4d0 => 0x02, 0x0040_fc90 => 0x03, 0x0044_edb0 => 0x04,
        0x0062_1270 => 0x05, 0x0043_fcd0 => 0x06, 0x0047_02f0 => 0x08,
        0x0040_1030 => 0x09, 0x005c_0880 => 0x0b, 0x004b_5470 => 0x0e, 0x0057_15d0 => 0x0f,
        0x0060_07f0 => 0x10, 0x0060_0560 => 0x11, 0x0060_0630 => 0x12, 0x0041_cb10 => 0x15,
        0x0049_8f80 => 0x16, 0x0049_85f0 => 0x17, 0x0093_44a0 => 0x19, 0x0067_8610 => 0x1b,
        0x0067_4dd0 => 0x1c, 0x0090_a1a0 => 0x1d, 0x0040_4eb0 => 0x1e, 0x0040_4ee0 => 0x1f,
        0x0048_f7f0 => 0x21, 0x005f_2420 => 0x22, 0x0081_8b10 => 0x24,
        0x0082_3c40 => 0x25, 0x005e_58f0 => 0x27, 0x0040_6d70 => 0x28, 0x0057_9670 => 0x29,
        0x0059_f3a0 => 0x30, 0x005f_92d0 => 0x31, 0x0049_38e0 => 0x32,
        0x0041_a250 => 0x34, 0x0041_8980 => 0x35, 0x00ad_8930 => 0x36, 0x00ad_8ce0 => 0x37,
        0x004e_75d0 => 0x38, 0x005e_39b0 => 0x39, 0x0051_1840 => 0x3a, 0x0045_3a70 => 0x3b,
        0x00ad_7480 => 0x3c, 0x0041_8900 => 0x3d, 0x004f_15a0 => 0x3e, 0x0041_a280 => 0x3f,
        0x00ad_8f20 => 0x40, 0x0068_a7d0 => 0x41, 0x00ad_8830 => 0x42, 0x00ad_88f0 => 0x43,
        0x00ad_8d10 => 0x44,
    );
    macro_rules! logged_float_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged_float::<$t>); )* };
    }
    logged_float_at!(
        0x0056_7400 => 0x0a, 0x00c6_e280 => 0x0c, 0x0045_87d0 => 0x0d, 0x0057_23b0 => 0x18,
        0x0086_7da0 => 0x1a, 0x0086_7950 => 0x20, 0x0066_dda0 => 0x26, 0x0064_8b00 => 0x2b,
        0x0064_8050 => 0x2d, 0x009c_8d60 => 0x2e, 0x004e_3d00 => 0x2f,
    );
    // The package's type (`MOVSX` of its byte +0x20) and the reference's extra list (+0x44), as the
    // exe's bodies answer them.
    e.register(0x0041_ca90, |e, a| {
        log_words(e, 0x13, a);
        ret(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
    });
    e.register(0x005d_43c0, |e, a| {
        log_words(e, 0x14, a);
        ret(a[0] + 0x44)
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    player: u32,
    point: u32,
    array: u32,
    idle: u32,
}

/// A detection list of `n` nodes at `head` (the head node embedded), each state's word 0 the actor
/// or another reference.
fn detection_list(e: &mut Engine, r: &mut Rng, head: u32, actor: u32, n: u32) {
    let mut node = head;
    for i in 0..n {
        let state = e.mem.alloc(0x24);
        e.mem.set_u32(state, r.pick(&[actor, actor, 0x0500_0000]));
        e.mem.set_u32(node, state);
        if i + 1 < n {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x200);
    let process = object(e, 0x800);
    let mover = object(e, 0x100);
    let owner = object(e, 0x10);
    let caster = object(e, 0x10);
    let target = object(e, 0x10);
    let node = e.mem.alloc(0x100);
    let bound = e.mem.alloc(0x20);
    let base = e.mem.alloc(0x200);
    let player = if seed % 6 == 0 {
        actor
    } else {
        object(e, 0x700)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor and its embedded objects.
    e.mem.set_u32(actor + 0x20, base);
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    let vt = e.mem.u32(caster);
    e.mem.set_u32(actor + 0x88, vt);
    e.mem.set_u32(actor + 0x8c, r.pick(&[0, 1]));
    let vt = e.mem.u32(target);
    e.mem.set_u32(actor + 0x94, vt);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    e.mem.set_u32(actor + 0x114, r.pick(&FLOATS));
    // No mover only without a process (the timed update asks the mover's slot 0x14 whenever there
    // is one, as every actor with a process has a mover).
    let picked = r.pick(&[mover, mover, 0]);
    let has_process = e.mem.u32(actor + 0x68) != 0;
    e.mem
        .set_u32(actor + 0x190, if has_process { mover } else { picked });
    // The 3D, its bound, the position and the bounds' corners.
    e.mem.set_u32(node + 0x20, r.pick(&[bound, 0]));
    e.mem.set_u32(bound + 0xc, r.pick(&FLOATS));
    e.mem.set_u32(0x011f_4288 + 0xc, 0x4280_0000);
    let position = e.mem.alloc(0x30);
    for at in (0..0x30).step_by(4) {
        e.mem.set_u32(
            position + at,
            r.pick(&[0, 0x4120_0000, 0x4300_0000, 0xc120_0000]),
        );
    }
    let point = e.mem.alloc(0x10);
    e.mem.set_u32(point, r.pick(&[0, 0x4120_0000]));
    e.mem.set_u32(point + 4, r.pick(&[0, 0x4120_0000]));
    e.mem.set_u32(
        point + 8,
        r.pick(&[0, 0x4120_0000, 0x4300_0000, 0xc320_0000, 0x7fc0_0000]),
    );
    answer(e, actor, 0x1d0, r.pick(&[node, node, 0]));
    answer(e, actor, 0x1dc, position + 0x10);
    answer(e, actor, 0x1d8, position + 0x20);
    answer(e, actor, 0x1f4, position);
    let animation = r.pick(&[0x0600_0000, 0x0600_0000, 0]);
    answer(e, actor, 0x1e4, animation);
    answer(e, actor, 0x214, r.pick(&[0, 4, 9, 1]));
    answer(e, actor, 0x21c, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x234, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x360, r.pick(&[0, 1]));
    answer(e, actor, 0x28c, r.pick(&[0, 0x0700_0000]));
    // The actor value owner (base values, current values, the 0x33 test), the caster and the
    // mover.
    answer(e, owner, 0, r.pick(&[0, 5]));
    answer(e, owner, 4, r.pick(&FLOATS));
    answer(e, owner, 8, r.pick(&[0, 1, 0xffff_ffff]));
    answer(e, owner, 0xc, r.pick(&FLOATS));
    answer(e, owner, 0x14, r.pick(&FLOATS));
    answer(e, caster, 0x34, r.pick(&[0, 0x0700_0010]));
    // The caster's slot 0x34 answers only with a process: `008c3c40` then asks the process's slot
    // 0x3e8 (the exe does not test the process first).
    if !has_process {
        answer(e, caster, 0x34, 0);
    }
    // Packages (type byte +0x20, procedure type +0x18, word +0x34) and their procedure tables.
    let package = e.mem.alloc(0x40);
    e.mem
        .set_u8(package + 0x20, r.pick(&[3, 3, 0x1a, 0x1c, 8, 0]) as u8);
    e.mem.set_u32(package + 0x18, r.pick(&[0, 1]));
    e.mem.set_u32(package + 0x34, r.pick(&[0, 0, 1]));
    let other = e.mem.alloc(0x40);
    e.mem.set_u8(other + 0x20, r.pick(&[3, 0x1a, 0]) as u8);
    e.mem.set_u32(other + 0x18, 1);
    for kind in 0..2u32 {
        let table = e.mem.alloc(0x10);
        for index in 0..3u32 {
            e.mem.set_u32(table + 4 * index, r.pick(&[5, 0x36, 0, 5]));
        }
        e.mem.set_u32(PROCEDURE_TABLES + 4 * kind, table);
    }
    // The process: its slots, its flag object and byte, the fields the bodies read.
    let weapon = e.mem.alloc(0x10);
    e.mem.set_u32(weapon + 8, 0x0800_0000);
    answer(e, process, 0x148, r.pick(&[weapon, weapon, 0]));
    answer(e, process, 0x20c, r.pick(&[0, 0, package, other]));
    answer(e, process, 0x22c, r.pick(&[package, package, other, 0]));
    answer(e, process, 0x23c, r.pick(&[0, 1, 2]));
    answer(e, process, 0x27c, r.pick(&[package, other, 0]));
    answer(e, process, 0x280, r.pick(&[0, 1, 2]));
    answer(
        e,
        process,
        0x334,
        r.pick(&[0xbf80_0000, 0xbf80_0000, 0x3f80_0000, 0x7fc0_0000]),
    );
    answer(e, process, 0x3d8, r.pick(&[0, 1]));
    answer(e, process, 0x3e4, r.pick(&[0xffff_ffff, 0xffff_ffff, 0]));
    answer(e, process, 0x3e8, r.pick(&[0x0600_0100, 0]));
    answer(e, process, 0x594, r.pick(&[0, 1]));
    let flags = e.mem.alloc(0x50);
    e.mem.set_u32(
        flags + 0x44,
        r.pick(&[0, 0x2000_0000, 0x4000_0000, 0x6000_0000, 0x1000_0001]),
    );
    e.mem.set_u32(process + 0x2c, r.pick(&[flags, flags, 0]));
    e.mem.set_u8(process + 0x30, r.next() as u8);
    e.mem.set_u32(process + 0x28, r.pick(&[0, 0, 1]));
    e.mem.set_u32(process + 0xb4, r.pick(&[0, 13]));
    e.mem.set_u32(process + 0x2b4, r.pick(&FLOATS));
    e.mem.set_u32(process + 0x350, r.pick(&[0, 0, 0x0900_0000]));
    e.mem.set_u32(process + 0x3e8, r.pick(&[0, 3, 4]));
    e.mem
        .set_u32(process + 0x42c, r.pick(&[0, 0, 0x4120_0000, 0x7f80_0001]));
    e.mem.set_u8(process + 0xe1, 1);
    for list in [0x25c, 0x260] {
        let head = e.mem.alloc(8);
        let n = r.pick(&[0, 1, 2, 3]);
        detection_list(e, &mut r, head, actor, n);
        e.mem.set_u32(process + list, r.pick(&[head, head, 0]));
    }
    // The idle chain (+0x44) and the form arrays the idle manager's finders answer.
    let idle = e.mem.alloc(0x50);
    let end = e.mem.alloc(0x50);
    e.mem.set_u32(idle + 0x44, r.pick(&[0, end]));
    let array = object(e, 0x10);
    let data = e.mem.alloc(0x20);
    let count = r.pick(&[0, 2, 4]);
    for i in 0..4 {
        e.mem
            .set_u32(data + 4 * i, r.pick(&[idle, end, 0x0500_0000]));
    }
    e.mem.set_u32(array + 4, data);
    e.mem.set_u32(array + 0xc, count);
    e.mem.set_u32(IDLE_MANAGER, 0x0a00_0000);
    // The globals.
    e.mem.set_u32(
        FRAME_TIMER + 0xc,
        r.pick(&[0x3c88_8889, 0x3c88_8889, 0, 0x7f80_0001]),
    );
    e.mem.set_u32(VATS_STATE + 8, r.pick(&[0, 4]));
    e.mem.set_u32(VATS_TARGET, r.pick(&[actor, 0]));
    e.mem.set_u32(
        SYSTEM_CLOCK,
        r.pick(&[0x3e80_0000, 0x4120_0000, 0xbf80_0000, 0x7fc0_0000]),
    );
    e.mem.set_u32(
        SPECIAL_IDLE_DISTANCE + 4,
        r.pick(&[0x4120_0000, 0x4700_0000]),
    );
    e.mem.set_u32(
        SPECIAL_IDLE_TIMER + 4,
        r.pick(&[0, 0x4120_0000, 0x7fc0_0000]),
    );
    e.mem.set_u8(SECOND_FLAG, r.pick(&[0, 0, 1]) as u8);
    e.mem.set_u8(ENABLED_FLAG, r.pick(&[1, 1, 0]) as u8);
    let current = e.mem.alloc(0x10);
    e.mem.set_u32(current + 0xc, r.pick(&[0, 7, 9]));
    e.mem.set_u32(CURRENT_OBJECT, current);
    let procedure_owner = e.mem.alloc(0x20);
    e.mem.set_u32(procedure_owner + 0x10, r.pick(&[7, 9]));
    e.mem.set_u32(PROCEDURE_OWNER, procedure_owner);
    for at in [0xc, 0x10, 0x18, 0x24] {
        e.mem.set_u32(THREAD_TABLE + at, r.pick(&[0, 2, 5, 9]));
    }
    // The stand-ins' answers.
    let gate = e.mem.alloc(4);
    e.mem.set_u32(gate, r.pick(&[2, 2, 1, 0xffff_ffff]));
    set_answer(e, GATE, gate);
    set_answer(e, 0x01, r.pick(&[0, 1]));
    set_answer(e, 0x03, r.pick(&[7, 9]));
    set_answer(e, 0x04, r.pick(&[7, 9]));
    set_answer(e, 0x05, r.pick(&[0, 1]));
    set_answer(e, 0x06, 0x0600_0200);
    set_answer(e, 0x0a, r.pick(&FLOATS));
    set_answer(e, 0x0b, r.pick(&[0, 1]));
    set_answer(e, 0x0c, r.pick(&FLOATS));
    set_answer(e, 0x0d, r.pick(&[0x4120_0000, 0x4220_0000, 0x7fc0_0000]));
    set_answer(e, 0x0e, r.pick(&[0, 1, 0xffff_ffff]));
    set_answer(e, ROOT_ARRAY, r.pick(&[array, 0]));
    set_answer(e, LOOSE_ARRAY, r.pick(&[array, 0]));
    set_answer(e, EXTRA_PACKAGE, r.pick(&[other, 0]));
    set_answer(e, 0x16, r.pick(&[0, 0, 1]));
    set_answer(e, 0x17, r.pick(&[1, 1, 0]));
    set_answer(e, 0x18, r.pick(&[0x4120_0000, 0x4700_0000, 0x7fc0_0000]));
    set_answer(e, 0x1a, r.pick(&[0x4158_0000, 0, 0x7fc0_0000]));
    // Whether the process's package is an interrupt package (`00678610`), which
    // `Actor::GetPackageSetAsPcurrent` (`00881510`, this family's) asks of it.
    set_answer(e, 0x1b, r.pick(&[0, 0, 1]));
    set_answer(e, 0x1c, r.pick(&[0, 1]));
    set_answer(e, 0x1d, r.pick(&[0, 1]));
    set_answer(e, 0x20, r.pick(&[0x41f0_0000, 0, 0x7fc0_0000]));
    set_answer(e, 0x21, 0x0600_0300);
    set_answer(e, 0x22, r.pick(&[0x1a, 0x1b, 0x4d, 0x50, 0x5c, 0x200]));
    for tag in [0x26, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f] {
        let value = r.pick(&FLOATS);
        set_answer(e, tag, value);
    }
    // The cached values' owner (+0xa8): the healing rate and the endurance (`008be6d0`,
    // `008be7a0`, this family's) answer its slots 0x20 and 0x24 (tags 0x2a and 0x2c's words),
    // the process's cached flags never holding theirs.
    let cached_owner = object(e, 0x10);
    let vt = e.mem.u32(cached_owner);
    e.mem.set_u32(actor + 0xa8, vt);
    for (slot, tag) in [(0x20, 0x2a), (0x24, 0x2c)] {
        let value = e.mem.u32(ANSWERS + 4 * tag);
        answer(e, cached_owner, slot, value);
    }
    set_answer(e, 0x29, r.pick(&[0, 1]));
    set_answer(e, 0x30, r.pick(&[6, 7, 3]));
    set_answer(e, 0x31, r.pick(&[0x0b00_0000, 0x0b00_0000, 0]));
    set_answer(e, 0x32, r.pick(&[0, 1]));
    // The mover's flags (its slot 0x20), of which `008a3b30` (this family's) tests 0x30.
    answer(e, mover, 0x20, r.pick(&[0, 0x10]));
    set_answer(e, 0x36, r.pick(&[0, 1]));
    set_answer(e, 0x37, r.pick(&[0, 1]));
    let sound_data = e.mem.alloc(0x10);
    e.mem.set_u32(sound_data + 4, 0x0c00_0000);
    set_answer(e, SOUND_DATA, sound_data);
    set_answer(e, 0x39, 0x10);
    set_answer(e, 0x3c, 0x0d00_0000);
    set_answer(e, BOUNDS, 0);
    // The character controller (the process's slot 0x28c, `009306d0`) for the even seeds, picked
    // from the seed so the picks above keep their streams: its flag word +0x414 (`008a5170` on its
    // +0x410) is the havok mask's stand-in's to answer.
    let controller = e.mem.alloc(0x420);
    answer(
        e,
        process,
        0x28c,
        if seed % 2 == 0 { controller } else { 0 },
    );
    // The magic clock (+0x114) equal to the system clock for a fifth of the seeds, from the seed
    // too: `UpdateMagic`'s restart test (`FCOMPP`, 008c3cf9) at its bound, where an equal clock
    // does not restart.
    if seed % 5 == 2 {
        let clock = e.mem.u32(SYSTEM_CLOCK);
        e.mem.set_u32(actor + 0x114, clock);
    }
    World {
        actor,
        process,
        player,
        point,
        array,
        idle,
    }
}

/// The callees the typed code does in place (the frame time, a setting's value, the empty
/// destructor): left out of the translations' calls.
const IN_PLACE: &[u32] = &[0x0084_d030, 0x0040_3e20, 0x0048_3710];

/// The other families' typed callees, by address in these tests (stand-ins or their translations).
const BY_ADDRESS: &[u32] = &[
    0x0056_7400,
    // The magic target's update.
    0x0082_3c40,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x0062_1270,
    0x0043_fcd0,
    0x0043_9ef0,
    0x0041_ca90,
    0x0041_cb10,
    0x0093_44a0,
    0x0067_8610,
    0x0067_4dd0,
    0x00ec_62c0,
    0x0096_d490,
    0x0041_a250,
    0x0041_8980,
    0x0041_8900,
    0x0041_a280,
    0x0049_38e0,
    0x0045_3a70,
];

/// The common part of every test here, and the world every Diff runs over.
trait Common {
    fn common(self) -> Diff;
    /// One Diff over the world's seeds: `words` gives the call's words from the world and the
    /// case's further inputs.
    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
            .stack_bytes(0x40)
    }

    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.common()
            .inputs(&inputs)
            .max_cases(192)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            })
    }
}

const BOOLS: [u32; 3] = [0, 1, 0x100];
const RADII: [u32; 5] = [0x4120_0000, 0, 0x7f80_0001, 0xc120_0000, 0x4700_0000];
const TIMES: [u32; 5] = [0x3c88_8889, 0, 0x8000_0000, 0x7fc0_0000, 0x7f80_0001];

#[test]
fn update_thread_getters() {
    Diff::new(entry!(0x008c_7bc0, actor_update::second_flag() -> u8))
        .on_world(&[], |_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_3d90, actor_update::enabled_flag() -> u8))
        .on_world(&[], |_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x0045_37b0, actor_update::current_object() -> u32))
        .on_world(&[], |_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x0071_3d80, actor_update::thread_table() -> u32))
        .on_world(&[], |_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn update_thread_stage() {
    Diff::new(entry!(
        0x008c_7a30,
        actor_update::thread_stage(Ptr<_>, i32) -> u32
    ))
    .on_world(&[Input::Of(&[0, 1, 2, 0xffff_ffff, 5])], |_, case| {
        vec![THREAD_TABLE, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_thread_is_special() {
    Diff::new(entry!(0x008c_7aa0, actor_update::thread_is_special() -> bool))
        .on_world(&[], |_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn update_process_flag() {
    Diff::new(entry!(
        0x008a_ced0,
        actor_update::process_flag(Ptr<_>, u32) -> bool
    ))
    .on_world(
        &[Input::Of(&[0x2000_0000, 0x4000_0000, 1, 0])],
        |w, case| vec![w.process, case.word(1)],
    )
    .run()
    .assert_same();
}

#[test]
fn update_fatigue() {
    Diff::new(entry!(0x0089_3500, actor_update::fatigue(Ptr<_>) -> f64))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn update_flag_bit_0() {
    Diff::new(entry!(
        0x008a_5170,
        actor_update::flag_bit_0(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.process])
    .run()
    .assert_same();
}

#[test]
fn update_is_pathing() {
    // The mover's pathing test (`009dcdb0`, typed) reads its word in place (`00559450`).
    Diff::new(entry!(
        0x008b_3bd0,
        actor_update::is_pathing(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .ignore_calls(&[0x0055_9450])
    .run()
    .assert_same();
}

#[test]
fn update_current_weapon() {
    Diff::new(entry!(
        0x008a_1710,
        actor_update::current_weapon(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn update_fade_state() {
    Diff::new(entry!(0x008d_9610, actor_update::fade_state(Ptr<_>) -> u32))
        .on_world(&[], |w, _| vec![w.process])
        .run()
        .assert_same();
}

#[test]
fn update_process_flag_setters() {
    Diff::new(entry!(
        0x008d_7e00,
        actor_update::set_low_process_flag(Ptr<_>, u8, u8)
    ))
    .on_world(
        &[Input::Of(&BOOLS), Input::Of(&[4, 0x80, 0x104])],
        |w, case| vec![w.process, case.word(1), case.word(2)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_7ee0,
        actor_update::set_is_aggressor(Ptr<_>, u8)
    ))
    .on_world(&[Input::Of(&BOOLS)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_player_3d() {
    Diff::new(entry!(
        0x0095_0bb0,
        actor_update::player_3d(Ptr<_>, u8) -> u32
    ))
    .on_world(&[Input::Of(&BOOLS)], |w, case| vec![w.player, case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn update_process_byte_3d8() {
    Diff::new(entry!(
        0x008c_4560,
        actor_update::process_byte_3d8(Ptr<_>) -> u8
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn update_clear_shooting_action() {
    Diff::new(entry!(
        0x0092_bf20,
        actor_update::clear_shooting_action(Ptr<_>, u32)
    ))
    .on_world(&[], |w, _| vec![w.process, w.actor])
    .run()
    .assert_same();
}

#[test]
fn update_cached_height() {
    Diff::new(entry!(
        0x0088_5490,
        actor_update::cached_height(Ptr<_>) -> f32
    ))
    .on_world(&[], |w, _| vec![w.process])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_54b0,
        actor_update::set_cached_height(Ptr<_>, f32)
    ))
    .on_world(&[Input::Of(&RADII)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_form_array_at() {
    Diff::new(entry!(
        0x004d_6170,
        actor_update::form_array_at(Ptr<_>, u32) -> u32
    ))
    .on_world(&[Input::Of(&[0, 1, 3, 4, 0xffff_ffff])], |w, case| {
        vec![w.array, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_remove_detection_actor() {
    Diff::new(entry!(
        0x008f_66e0,
        actor_update::remove_detection_actor(Ptr<_>, u32, i32)
    ))
    .on_world(&[Input::Of(&[0, 1, 2, 3])], |w, case| {
        vec![w.process, w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_height() {
    Diff::new(entry!(0x0088_53a0, actor_update::height(Ptr<_>) -> f32))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn update_is_at_point() {
    Diff::new(entry!(
        0x008b_2f90,
        actor_update::is_at_point(Ptr<_>, Ptr<_>, f32, bool, bool) -> bool
    ))
    .on_world(
        &[Input::Of(&RADII), Input::Of(&BOOLS), Input::Of(&BOOLS)],
        |w, case| vec![w.actor, w.point, case.word(1), case.word(2), case.word(3)],
    )
    .max_cases(384)
    .run()
    .assert_same();
}

#[test]
fn update_can_use_idle() {
    Diff::new(entry!(
        0x008b_2010,
        actor_update::can_use_idle(Ptr<_>, u32) -> bool
    ))
    .on_world(&[Input::Of(&[0, 1, 2])], |w, case| {
        let idle = [0, w.idle, 0x0500_0000][case.word(1) as usize];
        vec![w.actor, idle]
    })
    .run()
    .assert_same();
}

#[test]
fn update_is_eating() {
    Diff::new(entry!(0x008a_7870, actor_update::is_eating(Ptr<_>) -> bool))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn update_special_idles() {
    Diff::new(entry!(
        0x008d_afd0,
        actor_update::randomly_play_special_idles(Ptr<_>, Ptr<_>)
    ))
    .on_world(&[], |w, _| vec![w.process, w.actor])
    .run()
    .assert_same();
    // The timer test (the function's last block) on a world past the early outs: every timer,
    // setting and frame time.
    Diff::new(entry!(
        0x008d_afd0,
        actor_update::randomly_play_special_idles(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(IDLE_INPUTS)
    .max_cases(IDLE_CASES)
    .setup(idle_world)
    .run()
    .assert_same();
}

/// The idle timer's inputs: a few seeds, the timer (slot 0x334: below 0, both zeros' first, above
/// 0, a quiet NaN), the timer setting (`011cdd30`: 0, 10, a quiet NaN, -1) and the frame time (1/60
/// and a signalling NaN).
const IDLE_SEEDS: [u32; 6] = [1, 2, 3, 4, 5, 6];
const IDLE_TIMERS: [u32; 4] = [0xbf80_0000, 0, 0x3f80_0000, 0x7fc0_0000];
const IDLE_SETTINGS: [u32; 4] = [0, 0x4120_0000, 0x7fc0_0000, 0xbf80_0000];
const IDLE_FRAMES: [u32; 2] = [0x3c88_8889, 0x7f80_0001];
const IDLE_INPUTS: &[Input] = &[
    Input::Of(&IDLE_SEEDS),
    Input::Of(&IDLE_TIMERS),
    Input::Of(&IDLE_SETTINGS),
    Input::Of(&IDLE_FRAMES),
];
const IDLE_CASES: usize = 192;

/// `RandomlyPlaySpecialIdles`' world past its early outs: the 3D (a node with no bound of its own,
/// so the default one's 64.0), no idle to play (+0x350), the player 10 away within 32768 times 1,
/// no running package, the animation there, idle and free, no anim action (slot 0x3e4 -1), not
/// eating (no current package) and the actor's slot 0x234 clear. The idle timer (slot 0x334), the
/// timer setting and the frame time are the case's.
fn idle_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let w = world(e, case.word(0));
    let node = e.mem.alloc(0x100);
    answer(e, w.actor, 0x1d0, node);
    answer(e, w.actor, 0x1e4, 0x0600_0000);
    answer(e, w.actor, 0x234, 0);
    answer(e, w.process, 0x27c, 0);
    answer(e, w.process, 0x22c, 0);
    answer(e, w.process, 0x3e4, 0xffff_ffff);
    answer(e, w.process, 0x334, case.word(1));
    e.mem.set_u32(w.process + 0x350, 0);
    set_answer(e, 0x16, 0);
    set_answer(e, 0x17, 1);
    set_answer(e, 0x18, 0x4120_0000);
    e.mem.set_u32(SPECIAL_IDLE_DISTANCE + 4, 0x4700_0000);
    e.mem.set_u32(SPECIAL_IDLE_TIMER + 4, case.word(2));
    e.mem.set_u32(FRAME_TIMER + 0xc, case.word(3));
    vec![w.process, w.actor]
}

#[test]
fn update_check_for_new_package() {
    Diff::new(entry!(
        0x008d_a670,
        actor_update::check_for_new_package(Ptr<_>, Ptr<_>, u8) -> bool
    ))
    .on_world(&[Input::Of(&BOOLS)], |w, case| {
        vec![w.process, w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn update_restore_values() {
    Diff::new(entry!(
        0x0088_b510,
        actor_update::restore_health(Ptr<_>, f32)
    ))
    .on_world(&[Input::Of(&TIMES)], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_b5a0,
        actor_update::restore_fatigue(Ptr<_>, f32)
    ))
    .on_world(&[Input::Of(&TIMES)], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
    // Amounts that lift a fatigue below 0, with the owner's current values: the rest up to 1.
    Diff::new(entry!(
        0x0088_b5a0,
        actor_update::restore_fatigue(Ptr<_>, f32)
    ))
    .common()
    .inputs(FATIGUE_INPUTS)
    .max_cases(FATIGUE_CASES)
    .setup(fatigue_world)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_b660,
        actor_update::restore_action_points(Ptr<_>, f32)
    ))
    .on_world(&[Input::Of(&TIMES)], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
}

/// `RestoreFatigue`'s amounts that lift a fatigue (1, 100, 1/60 and the two NaNs) and the owner's
/// current values (slot 0x14: -0.5, -1, 0.5, a quiet NaN).
const LIFTS: [u32; 5] = [
    0x3f80_0000,
    0x42c8_0000,
    0x3c88_8889,
    0x7fc0_0000,
    0x7f80_0001,
];
const CURRENTS: [u32; 4] = [0xbf00_0000, 0xbf80_0000, 0x3f00_0000, 0x7fc0_0000];
const FATIGUE_INPUTS: &[Input] = &[Input::Of(&SEEDS), Input::Of(&LIFTS), Input::Of(&CURRENTS)];
const FATIGUE_CASES: usize = 480;

/// `RestoreFatigue`'s world: for three seeds in four a fatigue (the owner's slot 0xc) below 0
/// (-0.5, -1 or -6) and an endurance rate (`00648050`) of 1 or 10, so some amounts lift it to 0 or
/// above; the owner's current value (slot 0x14) is the case's.
fn fatigue_world(e: &mut Engine, case: &Case) -> Vec<u32> {
    let seed = case.word(0);
    let w = world(e, seed);
    let owner = w.actor + 0xa4;
    if seed % 4 != 0 {
        answer(
            e,
            owner,
            0xc,
            [0xbf00_0000, 0xbf80_0000, 0xc0c0_0000][(seed % 3) as usize],
        );
        set_answer(
            e,
            0x2d,
            [0x3f80_0000, 0x4120_0000][((seed / 4) % 2) as usize],
        );
    }
    answer(e, owner, 0x14, case.word(2));
    vec![w.actor, case.word(1)]
}

#[test]
fn update_magic() {
    Diff::new(entry!(
        0x008c_3c40,
        actor_update::update_magic(Ptr<_>, bool, bool)
    ))
    .on_world(&[Input::Of(&BOOLS), Input::Of(&BOOLS)], |w, case| {
        vec![w.actor, case.word(1), case.word(2)]
    })
    .max_cases(384)
    .run()
    .assert_same();
}

#[test]
fn update_timed_update() {
    Diff::new(entry!(0x008b_3230, actor_update::timed_update(Ptr<_>, f32)))
        .on_world(&[Input::Of(&TIMES)], |w, case| vec![w.actor, case.word(1)])
        // The process type (`00931850`, typed) reads the level (`0045cd60`) in place; its
        // translation calls it.
        .ignore_calls(&[0x0045_cd60])
        .max_cases(384)
        .run()
        .assert_same();
}

/// What a reach row looks for after its call.
#[derive(Clone, Copy)]
enum Seen {
    /// A call of the tag (its first word logged).
    Call(u32),
    /// A call of the slot tag made on the process (the process its first word).
    OnProcess(u32),
    /// The tag's entry (a word's index in its high half) logged with this word.
    Word(u32, u32),
    /// The procedure owner's index (`0044edb0`) asked, and it is not the running thread's id
    /// (`0040fc90`).
    OtherThread,
    /// The process's cached height (+0x42c) changed.
    HeightStored,
}

/// Whether the log holds `tag` with `word`.
fn logged_as(e: &Engine, tag: u32, word: u32) -> bool {
    let n = e.mem.u32(LOG).min(LOG_MAX);
    (0..n).any(|i| e.mem.u32(LOG + 4 + 8 * i) == tag && e.mem.u32(LOG + 8 + 8 * i) == word)
}

fn seen(e: &Engine, w: &World, height_before: u32, what: Seen) -> bool {
    match what {
        Seen::Call(tag) => count(e, tag) > 0,
        Seen::OnProcess(tag) => logged_as(e, tag, w.process),
        Seen::Word(tag, word) => logged_as(e, tag, word),
        Seen::OtherThread => count(e, 0x04) > 0 && answer_of(e, 0x03) != answer_of(e, 0x04),
        Seen::HeightStored => e.mem.u32(w.process + 0x42c) != height_before,
    }
}

/// Every branch the bodies take is reached by some seed: one engine a call (function and words) of
/// a seed, running the translations, and the log of that call. Each row looks for a word only its
/// branch produces.
#[test]
fn update_branches_are_reached() {
    use Seen::{Call, OnProcess, OtherThread, Word};
    let rows: &[(&str, u32, u32, Seen)] = &[
        ("008c7aa0: the object's test", 0x008c_7aa0, 0, Call(0x01)),
        ("008c7aa0: the other thread", 0x008c_7aa0, 0, OtherThread),
        (
            "008dafd0: the special idle",
            0x008d_afd0,
            1,
            Call(0x8000 | 0x44),
        ),
        (
            "008dafd0: the end idles cleared",
            0x008d_afd0,
            1,
            Call(0x8000 | 0x590),
        ),
        (
            "008dafd0: the extra data's package",
            0x008d_afd0,
            1,
            Call(0x15),
        ),
        ("008dafd0: the distance", 0x008d_afd0, 1, Call(0x18)),
        ("008da670: re-evaluated", 0x008d_a670, 1, Call(0x1d)),
        (
            "008da670: the run-once package cleared",
            0x008d_a670,
            1,
            OnProcess(0x8000 | 0x214),
        ),
        (
            "008da670: the shooting action cleared",
            0x008d_a670,
            1,
            Call(0x8000 | 0x434),
        ),
        (
            "008da670: the script package's procedure",
            0x008d_a670,
            1,
            Call(0x8000 | 0x23c),
        ),
        (
            "008c3c40: the process's step",
            0x008c_3c40,
            2,
            Call(0x8000 | 0x700),
        ),
        (
            "008c3c40: the caster's slot 0x40",
            0x008c_3c40,
            2,
            Call(0x8000 | 0x40),
        ),
        (
            "008c3c40: the caster's step",
            0x008c_3c40,
            2,
            Call(0x8000 | 0x30),
        ),
        ("008c3c40: the caster's word", 0x008c_3c40, 2, Call(0x24)),
        ("008c3c40: the action points", 0x008c_3c40, 2, Call(0x26)),
        ("008c3c40: the health", 0x008c_3c40, 2, Call(0x29)),
        ("008c3c40: the fatigue", 0x008c_3c40, 2, Call(0x2c)),
        ("008c3c40: the game time", 0x008c_3c40, 3, Call(0x20)),
        (
            "008c3c40: the slot 0x3dc",
            0x008c_3c40,
            2,
            Call(0x8000 | 0x3dc),
        ),
        ("008b3230: the VATS time", 0x008b_3230, 5, Call(0x2e)),
        (
            "008b3230: the animation's speed",
            0x008b_3230,
            5,
            Call(0x2f),
        ),
        ("008b3230: the mover", 0x008b_3230, 5, Call(0x8000 | 0x14)),
        ("008b3230: the sound made", 0x008b_3230, 5, Call(0x3c)),
        ("008b3230: the sound placed", 0x008b_3230, 5, Call(0x41)),
        ("008b3230: the sound stopped", 0x008b_3230, 5, Call(0x43)),
        ("008b3230: the sound released", 0x008b_3230, 5, Call(0x44)),
        (
            "008b2f90: the controller's radius",
            0x008b_2f90,
            6,
            Call(0x0d),
        ),
        // Radius 10 plus the controller's 40 doubled: 90.0 reaches `004b5470` only when doubled
        // (undoubled 50; 10 doubled is 20, raised to 32 either way).
        (
            "008b2f90: the doubled radius",
            0x008b_2f90,
            6,
            Word(0x0e | (1 << 16), 0x42b4_0000),
        ),
        ("008b2f90: the height", 0x008b_2f90, 6, Call(0x0a)),
        ("008b2010: the root idles", 0x008b_2010, 7, Call(0x11)),
        ("008b2010: the loose idles", 0x008b_2010, 7, Call(0x12)),
        ("008f66e0: a state freed", 0x008f_66e0, 8, Call(0x09)),
        ("008f66e0: a node freed", 0x008f_66e0, 8, Call(0x08)),
        (
            "008853a0: the height stored",
            0x0088_53a0,
            0,
            Seen::HeightStored,
        ),
    ];
    let mut calls: Vec<(u32, u32)> = rows.iter().map(|row| (row.1, row.2)).collect();
    calls.sort_unstable();
    calls.dedup();
    let mut taken = vec![0u32; rows.len()];
    for seed in SEEDS {
        for &(function, kind) in &calls {
            for variant in 0..2u32 {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed);
                // The healing rate and the endurance log here (no Diff may double them).
                e.register(0x008b_e6d0, logged_float::<0x2a>);
                e.register(0x008b_e7a0, logged_float::<0x2c>);
                let words = match kind {
                    0 => vec![w.actor],
                    1 => vec![w.process, w.actor, variant],
                    2 => vec![w.actor, 0, variant],
                    3 => vec![w.actor, 1, 0],
                    5 => vec![w.actor, [0, 0x3c88_8889][variant as usize]],
                    6 => vec![w.actor, w.point, 0x4120_0000, 1, variant],
                    7 => vec![w.actor, w.idle],
                    _ => vec![w.process, w.actor, 3],
                };
                let words = if function == 0x008c_7aa0 {
                    vec![]
                } else {
                    words
                };
                let height_before = e.mem.u32(w.process + 0x42c);
                e.call(function, &words);
                for (row, t) in rows.iter().zip(taken.iter_mut()) {
                    if (row.1, row.2) == (function, kind) {
                        *t += u32::from(seen(&e, &w, height_before, row.3));
                    }
                }
            }
        }
    }
    let mut missed: Vec<&str> = rows
        .iter()
        .zip(&taken)
        .filter(|(_, n)| **n == 0)
        .map(|(row, _)| row.0)
        .collect();
    // `RestoreFatigue`'s last block on its Diff's own cases: two restores in one call.
    let lifted = cases(FATIGUE_INPUTS, FATIGUE_CASES)
        .iter()
        .filter(|case| {
            let mut e = Engine::new_untyped_for_test();
            let words = fatigue_world(&mut e, case);
            e.call(0x0088_b5a0, &words);
            count(&e, 0x8000 | 0x3ac) == 2
        })
        .count();
    if lifted == 0 {
        missed.push("0088b5a0: the rest up to 1");
    }
    // `RandomlyPlaySpecialIdles`' timer on its Diff's own cases: every case reaches the timer
    // (slot 0x334); some start the idle (slot 0x44), some run the timer down (slot 0x338 without
    // slot 0x44), a quiet NaN timer and a signalling NaN frame time among them.
    let (mut timer, mut started, mut run_down, mut nan_run_down) = (0, 0, 0, 0);
    let idle_cases = cases(IDLE_INPUTS, IDLE_CASES);
    for case in &idle_cases {
        let mut e = Engine::new_untyped_for_test();
        let words = idle_world(&mut e, case);
        e.call(0x008d_afd0, &words);
        timer += u32::from(count(&e, 0x8000 | 0x334) > 0);
        let start = count(&e, 0x8000 | 0x44) > 0;
        started += u32::from(start);
        let down = !start && count(&e, 0x8000 | 0x338) > 0;
        run_down += u32::from(down);
        nan_run_down +=
            u32::from(down && case.word(1) == 0x7fc0_0000 && case.word(3) == 0x7f80_0001);
    }
    if timer as usize != idle_cases.len() {
        missed.push("008dafd0: the timer test in every idle case");
    }
    if started == 0 {
        missed.push("008dafd0: the special idle started");
    }
    if run_down == 0 {
        missed.push("008dafd0: the timer run down");
    }
    if nan_run_down == 0 {
        missed.push("008dafd0: a NaN timer run down by a signalling NaN");
    }
    assert!(missed.is_empty(), "branches no seed reaches: {missed:?}");
}
