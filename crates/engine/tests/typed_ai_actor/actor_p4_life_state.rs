//! The differential tests of `engine_typed::ai::actor_life_state` (`Actor`, part 4: `008ac810` to
//! `008adcf0`) against their translations: the slot-0x428 object's word +0x80, the cached height
//! and weapon value with their setters and the cached flag's clear, `CalculateCombatStrength`, the
//! life states 3 and 5, the ghost flag's test and `SetGhost` with the flag word setters, the refresh
//! after a life-state change, the collision sound, the move of an actor and its followers to a
//! place and to a reference, the search package, the process's slots 0x160 and 0x168, the face
//! animation data and the pick-up sound's name.
//!
//! One world of a seed: an actor (its own vtable of stand-in slots that log and answer a word or
//! float each; its process, actor value owner, second base (the cached values' owner, its radius
//! and weapon damage), an empty mover, ragdoll, critical stage, extra data's followers and form
//! flags), its process (a vtable of stand-ins; its level and cached values with their flag
//! word), two followers (the second one listed twice) with processes of their own, the player (the
//! actor itself for some seeds), a reference, a hit object, items, a cast's sounds and the globals
//! the bodies read (the AI task manager's gate, flags and object, the settings, the exe's
//! constants). The AI members the bodies reach run as themselves (`SetLifeState` only for the life
//! states 0, 3 and 5, the essential protection setting off). Every callee that is not a member of a
//! named family is a stand-in that logs its words and answers the seed's word (a float in `ST0`
//! too); the list's stand-ins really insert and search, the script's variable is found, the
//! allocator's hands out blocks, and the point maths, `_ftol2`, `0040ebd0`, the byte setting and
//! the `NiPointer` assignment run as their translations on both sides. The floats are ones whose x87 steps the translations' plain
//! doubles round alike at both precisions; NaNs (a signalling one too) go through the moved floats.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_life_state, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;

/// The globals the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const ENABLED_FLAG: u32 = 0x011d_fa19;
const CURRENT_OBJECT: u32 = 0x011d_f1a8;
const SPACING_SETTING: u32 = 0x011c_d65c;
const SEARCH_SETTING: u32 = 0x011c_da7c;

/// The exe's constants the bodies read (doubles, then floats), as the exe holds them.
const DOUBLES: [(u32, u64); 6] = [
    (0x0101_2060, 0),
    (0x0101_2070, 0x3ff0_0000_0000_0000),
    (0x0101_de30, 0x3fe8_0000_0000_0000),
    (0x0101_7a40, 0x4059_0000_0000_0000),
    (0x0101_db88, 0x403e_0000_0000_0000),
    (0x0101_ff40, 0x4009_21fb_6000_0000),
];
const FLOAT_CONSTANTS: [(u32, u32); 4] = [
    (0x0106_682c, 0x3f7d_70a4),
    (0x0101_6410, 0x42c8_0000),
    (0x0101_6248, 0x3f00_0000),
    (0x0101_6970, 0x7f7f_ffff),
];

/// The answers' tags that are not a callee's: the gate's value, the next block the allocator and
/// the list's insert hand out.
const GATE: u32 = 0xf0;
const NEW_NEXT: u32 = 0xf1;
const NODE_NEXT: u32 = 0xf2;
/// The actor's word (beside its extra data at +0x44) that the followers' stand-in answers.
const FOLLOWERS_AT: u32 = 0x600;
/// The reference's angles (`00430830`'s stand-in answers the reference plus this).
const ANGLES_AT: u32 = 0x6a0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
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

/// Logs its words under `TAG`, answers the tag's word (in `EAX`, and as a float in `ST0`).
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it (in `EAX`, and
/// as a float in `ST0`).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A block of `size` bytes from the pool whose next block the answer `tag` holds (0: none left).
fn take_block(e: &mut Engine, tag: u32, size: u32) -> u32 {
    let block = answer_of(e, tag);
    if block != 0 {
        set_answer(e, tag, block + ((size + 0xf) & !0xf));
    }
    block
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

/// The callees' stand-ins, by tag.
const STAND_INS: &[(u32, u32)] = &[
    (0x004f_b070, 0x01),
    (0x0070_c3b0, 0x02),
    (0x0056_7400, 0x03),
    (0x0048_26d0, 0x04),
    (0x004b_cdb0, 0x05),
    (0x004b_f220, 0x06),
    (0x004c_8c10, 0x07),
    (0x0044_59e0, 0x08),
    (0x0064_5380, 0x09),
    (0x00c9_bdf0, 0x0b),
    (0x0049_9240, 0x0c),
    (0x00c7_0c90, 0x0d),
    (0x00c7_a8d0, 0x0e),
    (0x00c8_0700, 0x0f),
    (0x008f_e8f0, 0x10),
    (0x004b_5260, 0x12),
    (0x004a_e6a0, 0x13),
    (0x0062_05a0, 0x14),
    (0x0044_6390, 0x15),
    (0x0083_7520, 0x16),
    (0x0083_7550, 0x17),
    (0x004e_4470, 0x18),
    (0x004e_44b0, 0x19),
    (0x0046_ffb0, 0x1a),
    (0x0056_8020, 0x1e),
    (0x0049_74a0, 0x1f),
    (0x0050_94b0, 0x20),
    (0x0050_99c0, 0x21),
    (0x0056_73e0, 0x22),
    (0x00c5_4550, 0x23),
    (0x0056_8ab0, 0x24),
    (0x0098_ddd0, 0x25),
    (0x0062_9670, 0x26),
    (0x006d_ce10, 0x28),
    (0x004f_f7e0, 0x29),
    (0x0087_b650, 0x2a),
    (0x0087_b190, 0x2b),
    (0x0057_5830, 0x2c),
    (0x0057_57d0, 0x2d),
    (0x0057_5770, 0x2e),
    (0x0057_3800, 0x2f),
    (0x0057_5d70, 0x32),
    (0x0082_6b40, 0x33),
    (0x0082_6b90, 0x34),
    (0x0067_f3c0, 0x35),
    (0x0067_0b30, 0x36),
    (0x0098_4f60, 0x37),
    (0x0040_3550, 0x38),
    (0x0043_9090, 0x39),
    (0x0040_1170, 0x3a),
    (0x0047_9430, 0x3b),
    (0x009a_cce0, 0x3c),
    (0x0087_a730, 0x3d),
    // The other families' typed callees.
    (0x0043_fcd0, 0x40),
    (0x008d_6f30, 0x41),
    (0x0045_43c0, 0x42),
    (0x0049_3bd0, 0x43),
    (0x004e_af60, 0x44),
    (0x0095_0a60, 0x45),
    (0x0045_0f90, 0x46),
    (0x004f_8960, 0x47),
    (0x0041_8a80, 0x48),
    (0x0041_a960, 0x49),
    (0x006f_a820, 0x4a),
    (0x0045_11e0, 0x4b),
    (0x006e_7650, 0x4c),
    (0x006e_2420, 0x4d),
    (0x006e_29f0, 0x4e),
    (0x006e_2b50, 0x4f),
    (0x006d_1bc0, 0x50),
    (0x006d_0900, 0x51),
    (0x006e_2620, 0x53),
    (0x006e_7720, 0x54),
    (0x0067_0fc0, 0x55),
    (0x0067_1d30, 0x56),
    (0x0067_a4a0, 0x57),
    (0x0067_2fc0, 0x58),
    (0x0068_00b0, 0x59),
    (0x0068_0110, 0x5a),
    (0x00ec_43fb, 0x5b),
    (0x0040_fc90, 0x5d),
    (0x0044_edb0, 0x5e),
];

/// The stand-ins (tags answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0101_f000,
        0x0106_6000,
        0x0107_1000,
        0x011c_3000,
        0x011c_d000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_4000,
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
    slots!(0x0 0x8 0x10 0x28 0x48 0xd8 0xdc 0xec 0x100 0x130 0x144 0x148 0x160 0x168 0x1b8 0x1c4
        0x1d0 0x1d8 0x1dc 0x1e4 0x1f4 0x20c 0x22c 0x280 0x288 0x28c 0x2a8 0x2bc 0x2c4 0x2f4 0x390
        0x428 0x434 0x440 0x4bc 0x4c0 0x4c4 0x4c8 0x4d4 0x540 0x610);
    for &(at, tag) in STAND_INS {
        register_logged(e, at, tag);
    }
    // The reference's extra data (+0x44), the constructors that answer their object, the setting's
    // value (+4) and the gate's value word, as the exe's bodies answer them.
    e.register(0x005d_43c0, |e, a| {
        log_words(e, 0x61, a);
        ret(a[0] + 0x44)
    });
    for at in [0x0062_40d0, 0x009f_66b0, 0x0067_f030, 0x0067_ff70] {
        e.register(at, |e, a| {
            log_words(e, 0x62, a);
            ret(a[0])
        });
    }
    e.register(0x0040_3e20, |e, a| {
        log_words(e, 0x63, a);
        ret(a[0] + 4)
    });
    e.register(0x0043_d4d0, |e, a| {
        log_words(e, 0x64, a);
        ret(ANSWERS + 4 * GATE)
    });
    // The allocator: the pool's next block.
    e.register(0x0040_1000, |e, a| {
        log_words(e, 0x65, a);
        let block = take_block(e, NEW_NEXT, a[0]);
        ret(block)
    });
    // The angles of a reference (its +0x6a0) and the followers of an extra data list (the word of
    // its actor at `FOLLOWERS_AT`).
    e.register(0x0043_0830, |e, a| {
        log_words(e, 0x66, a);
        ret(a[0] + ANGLES_AT)
    });
    e.register(0x0042_2700, |e, a| {
        log_words(e, 0x67, a);
        ret(e.mem.u32(a[0] - 0x44 + FOLLOWERS_AT))
    });
    // The list of the moved actors: its constructor empties it, the first insert sets the head's
    // item, the search walks it and the insert after a node links a new one.
    e.register(0x0096_a2d0, |e, a| {
        log_words(e, 0x68, a);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x005a_e3d0, |e, a| {
        log_words(e, 0x69, a);
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], item);
        ret(a[0])
    });
    e.register(0x005f_65d0, |e, a| {
        log_words(e, 0x6a, a);
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        let mut found = 0;
        while node != 0 {
            if e.mem.u32(node) == item {
                found = 1;
            }
            node = e.mem.u32(node + 4);
        }
        ret(found)
    });
    e.register(0x0090_5820, |e, a| {
        log_words(e, 0x6b, a);
        let new = take_block(e, NODE_NEXT, 8);
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(new, item);
        let next = e.mem.u32(a[0] + 4);
        e.mem.set_u32(new + 4, next);
        e.mem.set_u32(a[0] + 4, new);
        ret(new)
    });
    // The script's variable found (`005ac6a0` writes it out) and its value (`005a9140`, `ST0`).
    e.register(0x005a_c6a0, |e, a| {
        log_words(e, 0x6c, a);
        e.mem.set_u32(a[2], 0x0600_1600);
        ret(0)
    });
    e.register(0x005a_9140, |e, a| {
        log_words(e, 0x1d, a);
        Ret {
            st0: f64::from(f32::from_bits(answer_of(e, 0x1d))),
            ..Ret::default()
        }
    });
    // The path's walk: with a way found, the point it reaches.
    e.register(0x006e_7e70, |e, a| {
        log_words(e, 0x52, a);
        let found = answer_of(e, 0x52);
        if found != 0 {
            e.mem.set_u32(a[5], 0x4120_0000);
            e.mem.set_u32(a[5] + 4, 0x4220_0000);
            e.mem.set_u32(a[5] + 8, 0x4300_0000);
        }
        ret(found)
    });
}

/// [`logged`] at `at` for `tag`.
fn register_logged(e: &mut Engine, at: u32, tag: u32) {
    macro_rules! by_tag {
        ($($t:literal)*) => {
            match tag {
                $( $t => e.register(at, logged::<$t>), )*
                _ => unreachable!("no stand-in for tag {tag:#x}"),
            }
        };
    }
    by_tag!(0x01 0x02 0x03 0x04 0x05 0x06 0x07 0x08 0x09 0x0b 0x0c 0x0d 0x0e 0x0f 0x10 0x12 0x13
        0x14 0x15 0x16 0x17 0x18 0x19 0x1a 0x1e 0x1f 0x20 0x21 0x22 0x23 0x24 0x25 0x26 0x28 0x29
        0x2a 0x2b 0x2c 0x2d 0x2e 0x2f 0x32 0x33 0x34 0x35 0x36 0x37 0x38 0x39 0x3a 0x3b 0x3c 0x3d 0x40 0x41 0x42 0x43 0x44 0x45 0x46 0x47 0x48 0x49
        0x4a 0x4b 0x4c 0x4d 0x4e 0x4f 0x50 0x51 0x53 0x54 0x55 0x56 0x57 0x58 0x59 0x5a 0x5b 0x5d
        0x5e);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    cached: u32,
    point: u32,
    reference: u32,
    hit: u32,
    item: u32,
    cell: u32,
    block: u32,
}

/// An actor and its process (the actor's for most seeds), its second base (+0xa8, a vtable of
/// stand-in slots), an empty mover (+0x190), the actor's form flags, the answers of its slots the
/// move asks and its process's furniture.
fn mover_actor(e: &mut Engine, r: &mut Rng) -> (u32, u32) {
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    let second_base = object(e, 0x10);
    let vt = e.mem.u32(second_base);
    e.mem.set_u32(actor + 0xa8, vt);
    let mover = e.mem.alloc(0x90);
    e.mem.set_u32(actor + 0x190, mover);
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    e.mem.set_u32(actor + 8, r.pick(&[0, 0, 0, 0x800]));
    e.mem.set_u8(actor + 0x18d, r.pick(&[0, 0, 1]) as u8);
    answer(e, actor, 0x22c, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x1d0, r.pick(&[0, 0x0600_0000]));
    answer(e, actor, 0x2bc, r.pick(&[0, 0x3f80_0000, 0xc000_0000]));
    let furniture = e.mem.alloc(0x40);
    e.mem.set_u32(furniture + 0x20, 0x0600_0100);
    answer(e, process, 0x4bc, r.pick(&[0, 0, 1]));
    answer(e, process, 0x4c4, 3);
    answer(e, process, 0x4c8, furniture);
    answer(e, process, 0x4d4, 0x0600_0200);
    answer(e, process, 0x280, 4);
    answer(e, process, 0x1b8, r.pick(&[0, 0x0600_0300]));
    (actor, process)
}

/// The followers object (its list at +0xc) of `items`, kept as the actor's followers.
fn followers(e: &mut Engine, actor: u32, items: &[u32]) {
    let holder = e.mem.alloc(0x10);
    let mut next = 0;
    for &item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    e.mem.set_u32(holder + 0xc, next);
    e.mem.set_u32(actor + FOLLOWERS_AT, holder);
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let r = &mut r;
    let (actor, process) = mover_actor(e, r);
    let owner = object(e, 0x10);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    let ragdoll = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0xac, r.pick(&[0, ragdoll]));
    e.mem.set_u32(actor + 0x10c, r.pick(&[0, 1, 2, 4, 3]));
    let player = if seed % 4 == 0 {
        actor
    } else {
        object(e, 0x700)
    };
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u8(player + 0x204, r.pick(&[0, 0, 0, 1]) as u8);
    e.mem.set_u32(player + 0x654, r.pick(&[0, 0, 5]));
    // The process: its level, cached values (their flag word) and slots.
    let cached = e.mem.alloc(0x50);
    e.mem
        .set_u32(cached + 0x44, r.pick(&[0, 0x1000_0000, 0xffff_ffff, 8]));
    e.mem.set_u32(process + 0x2c, r.pick(&[cached, cached, 0]));
    e.mem.set_u32(process + 0x28, r.pick(&[0, 1, 3]));
    let item = e.mem.alloc(0x10);
    e.mem.set_u32(item + 8, 0x0600_0400);
    answer(e, process, 0x148, r.pick(&[item, item, 0]));
    let current = object(e, 0x10);
    answer(e, process, 0x144, r.pick(&[current, 0]));
    answer(e, process, 0x28c, r.pick(&[0x0600_0500, 0]));
    // The actor's slots: the slot-0x428 object, the height's points and controller, the combat
    // strength's value, the 3D's node and the animation.
    let slot_object = e.mem.alloc(0x90);
    answer(e, actor, 0x428, r.pick(&[slot_object, 0]));
    let corners = e.mem.alloc(0x20);
    for at in (0..0x20).step_by(4) {
        let corner = r.pick(&[0, 0x4120_0000, 0x4300_0000, 0xc120_0000, 0x4281_0000]);
        e.mem.set_u32(corners + at, corner);
    }
    answer(e, actor, 0x1dc, corners);
    answer(e, actor, 0x1d8, corners + 0x10);
    answer(e, actor, 0x390, r.pick(&[0, 0, 1]));
    answer(
        e,
        owner,
        8,
        r.pick(&[0, 50, 0xffff_fffd, 1000, 0x7fff_ffff]),
    );
    answer(
        e,
        actor,
        0x440,
        r.pick(&[
            0x4170_0000,
            0x4234_0000,
            0,
            0xc1f0_0000,
            0x41f0_0000,
            0x4270_0000,
            0xc170_0000,
        ]),
    );
    answer(e, actor, 0x1e4, r.pick(&[0x0600_0600, 0]));
    // The followers: two actors of their own, the second one also the first one's; the leader
    // without followers for some seeds.
    let (first, _) = mover_actor(e, r);
    let (second, _) = mover_actor(e, r);
    if r.pick(&[1, 1, 0]) != 0 {
        followers(e, actor, &[first, second]);
    }
    followers(e, first, &[second, 0]);
    // A package for `008a6210` (its index word +0x18, its flag +0x1c): only an actor with a
    // process asks for one.
    let package = e.mem.alloc(0x40);
    e.mem.set_u32(package + 0x1c, 0x1_0000);
    set_answer(e, 0x1b, r.pick(&[0, 0, package]));
    e.register(0x0093_44a0, |e, a| {
        log_words(e, 0x1b, a);
        if e.mem.u32(a[0] + 0x68) == 0 {
            ret(0)
        } else {
            ret(answer_of(e, 0x1b))
        }
    });
    // A point, a cell, a reference (its position and angles), a hit (its 3D and answer) and the
    // collision object's index and kind.
    let point = e.mem.alloc(0x10);
    e.mem.set_u32(point, 0x4120_0000);
    e.mem.set_u32(point + 4, 0xc2c8_0000);
    e.mem.set_u32(point + 8, 0x4248_0000);
    let cell = e.mem.alloc(0x10);
    let block = e.mem.alloc(0xa0);
    let reference = object(e, 0x700);
    answer(e, reference, 0x1f4, point);
    e.mem.set_u32(
        reference + ANGLES_AT + 8,
        r.pick(&[0, 0x3fc0_0000, 0x7f80_0001]),
    );
    let hit = object(e, 0x10);
    answer(e, hit, 0x1d0, r.pick(&[0, 0x0600_0700]));
    answer(e, hit, 0x100, r.pick(&[0, 0, 1]));
    // The pick-up sound: the cast's sounds and their names.
    let sound = object(e, 0x10);
    answer(e, sound, 0x130, 0x0600_0800);
    let cast = e.mem.alloc(0x10);
    e.mem.set_u32(cast + 4, r.pick(&[0, sound]));
    e.mem.set_u32(cast + 8, r.pick(&[0, sound]));
    // The AI task manager's gate (2 makes the thread special), flag and object.
    set_answer(e, GATE, r.pick(&[0, 2]));
    e.mem.set_u8(ENABLED_FLAG, 1);
    let task_object = e.mem.alloc(0x10);
    e.mem.set_u32(CURRENT_OBJECT, task_object);
    let tes = e.mem.alloc(0x10);
    e.mem.set_u32(TES, tes);
    // The settings' values (+4).
    e.mem.set_u32(SPACING_SETTING + 4, 0x4180_0000);
    e.mem.set_u32(SEARCH_SETTING + 4, 0x447a_2000);
    // The pools: the allocator's (none left for some seeds) and the list's.
    let blocks = e.mem.alloc(0x400);
    set_answer(e, NEW_NEXT, r.pick(&[blocks, blocks, 0]));
    let nodes = e.mem.alloc(0x100);
    set_answer(e, NODE_NEXT, nodes);
    // The stand-ins' answers.
    let three_d = e.mem.alloc(0x10);
    set_answer(e, 0x01, 0x0600_0900);
    set_answer(e, 0x02, r.pick(&[0x4290_0000, 0x4300_0000, 0x3fc0_0000]));
    set_answer(e, 0x03, r.pick(&[0x3f80_0000, 0x3f00_0000, 0x3fa0_0000, 0]));
    set_answer(
        e,
        0x05,
        r.pick(&[0x4248_0000, 0x42c8_0000, 0, 0x41c8_0000, 0x4296_0000]),
    );
    set_answer(e, 0x06, 0x0600_0a00);
    set_answer(e, 0x07, r.pick(&[item, 0]));
    set_answer(e, 0x09, r.pick(&[0x4148_0000, 0, 0x7fc0_0000, 0x7f80_0001]));
    answer(
        e,
        actor + 0xa8,
        0x10,
        r.pick(&[0x4140_0000, 0x3f00_0000, 0xc080_0000]),
    );
    set_answer(e, 0x12, r.pick(&[0, 0x0600_0b00]));
    set_answer(e, 0x13, 0x0600_0c00);
    set_answer(e, 0x14, r.pick(&[6, 2]));
    set_answer(e, 0x15, 0x0600_0d00);
    set_answer(e, 0x18, r.pick(&[0, 0x3f80_0000, 0xbf00_0000]));
    set_answer(e, 0x19, r.pick(&[0x3e80_0000, 0x3f80_0000, 0]));
    e.mem.set_u32(first + 0x11c, r.pick(&[0, 7]));
    set_answer(e, 0x1d, r.pick(&[0x3f80_0000, 0]));
    set_answer(e, 0x20, 2);
    set_answer(e, 0x21, 0x3fc0_0000);
    answer(e, actor + 0xa8, 0, r.pick(&[0x4200_0000, 0x41c4_0000]));
    set_answer(e, 0x28, 0x0600_0e00);
    set_answer(e, 0x32, 0x0600_0f00);
    set_answer(e, 0x39, r.pick(&[0, 1]));
    set_answer(e, 0x3a, r.pick(&[0x28, 0x2f, 0x10]));
    set_answer(e, 0x3b, r.pick(&[0, 2, 3, 1]));
    set_answer(e, 0x3c, r.pick(&[0, sound]));
    set_answer(e, 0x3d, r.pick(&[0, 1]));
    set_answer(e, 0x40, r.pick(&[three_d, three_d, 0]));
    set_answer(e, 0x41, r.pick(&[cell, 0]));
    set_answer(e, 0x42, 0x0600_1000);
    set_answer(e, 0x44, r.pick(&[0, 1]));
    set_answer(e, 0x45, 0x0600_1100);
    set_answer(e, 0x47, r.pick(&[0, 3, 5]));
    set_answer(e, 0x48, r.pick(&[0, 1]));
    set_answer(e, 0x4a, r.pick(&[3, 7]));
    set_answer(e, 0x4b, r.pick(&[0, 1, 1]));
    set_answer(e, 0x51, r.pick(&[0, 1, 1]));
    set_answer(e, 0x52, r.pick(&[0, 1]));
    set_answer(e, 0x5b, r.pick(&[cast, cast, 0]));
    set_answer(e, 0x04, 0x0600_1400);
    set_answer(e, 0x22, 0x0600_1500);
    answer(e, process, 0x610, r.pick(&[0, 3, 4]));
    World {
        actor,
        process,
        cached,
        point,
        reference,
        hit,
        item,
        cell,
        block,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins, or their translations:
/// the point maths, `_ftol2`, `0040ebd0`, the byte setting and the `NiPointer` assignment).
const BY_ADDRESS: &[u32] = &[
    0x0040_8d60,
    0x0048_26d0,
    0x005a_9140,
    0x0066_b0d0,
    0x0043_fcd0,
    0x008d_6f30,
    0x0045_43c0,
    0x0049_3bd0,
    0x004e_af60,
    0x0095_0a60,
    0x0045_0f90,
    0x004f_8960,
    0x0041_8a80,
    0x0041_a960,
    0x006f_a820,
    0x0042_2700,
    0x0040_3e20,
    0x0045_11e0,
    0x0045_bb20,
    0x0043_9e90,
    0x006e_7650,
    0x006e_2420,
    0x006e_29f0,
    0x006e_2b50,
    0x006d_1bc0,
    0x006d_0900,
    0x006e_7e70,
    0x006e_2620,
    0x006e_7720,
    0x0043_0830,
    0x0040_1000,
    0x0067_0fc0,
    0x0067_1d30,
    0x0067_a4a0,
    0x0067_ff70,
    0x0067_2fc0,
    0x0068_00b0,
    0x0068_0110,
    0x00ec_62c0,
    0x00ec_43fb,
    0x0040_ebd0,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x0093_44a0,
];

/// What the mover's typed bodies do in place (`engine_typed::ai::actor_mover`): the failed
/// destination's reset and the empty `00483710`.
const IN_PLACE: &[u32] = &[0x006d_2c00, 0x0048_3710];

type Words = fn(&World, &Case) -> Vec<u32>;

/// The common part of every Diff here (its `seeds` those whose worlds take the function's
/// different paths): the world of each of `seeds`, the further inputs `extra`,
/// and the call's words from `words`.
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff;
    /// [`OnWorld::on_world`] with the actor's process always there (for the bodies that, as the
    /// exe's, call its slots without a test).
    fn on_world_with_process(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
            .stack_bytes(0x40)
            .inputs(&inputs)
            .max_cases(64)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            })
    }

    fn on_world_with_process(self, seeds: &'static [u32], extra: &[Input], words: Words) -> Diff {
        self.on_world(seeds, extra, words).setup(move |e, case| {
            let w = world(e, case.word(0));
            e.mem.set_u32(w.actor + 0x68, w.process);
            words(&w, case)
        })
    }
}

const BOOLS: [u32; 3] = [0, 1, 0x100];
const MASKS: [u32; 3] = [0x1000_0000, 8, 0xffff_ffff];
/// Moved floats: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 6] = [
    0x4120_0000,
    0,
    0x8000_0000,
    0xc2c8_0000,
    0x7fc0_0000,
    0x7f80_0001,
];

#[test]
fn actor_p4_life_state_words() {
    Diff::new(entry!(
        0x008a_c810,
        actor_life_state::slot_428_word(Ptr<_>) -> u32
    ))
    .on_world(&[1, 4], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_c850,
        actor_life_state::set_slot_428_word(Ptr<_>, u32)
    ))
    .on_world(&[1, 4], &[Input::Of(&[0, 0x0600_1200])], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_c890,
        actor_life_state::set_word_80(Ptr<_>, u32)
    ))
    .on_world(&[1], &[Input::Of(&[0, 0x0600_1200])], |w, case| {
        vec![w.block, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_d8f0,
        actor_life_state::set_byte_9b(Ptr<_>, u8)
    ))
    .on_world(&[1], &[Input::Of(&[0, 1, 0x1ff])], |w, case| {
        vec![w.block, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_dc20,
        actor_life_state::set_point_94(Ptr<_>, u32, u32, u32)
    ))
    .on_world(&[1], &[], |w, _| {
        vec![w.block, 0x4120_0000, 0x7f80_0001, 0xffff_ffff]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_cf70,
        actor_life_state::set_process_flag(Ptr<_>, u32, u8)
    ))
    .on_world(
        &[1, 4],
        &[Input::Of(&MASKS), Input::Of(&BOOLS)],
        |w, case| vec![w.process, case.word(1), case.word(2)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_cfa0,
        actor_life_state::set_flag_bits_44(Ptr<_>, u32, u8)
    ))
    .on_world(&[1], &[Input::Of(&MASKS), Input::Of(&BOOLS)], |w, case| {
        vec![w.cached, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_process_slots() {
    Diff::new(entry!(
        0x008a_dc50,
        actor_life_state::process_slots_160_168(Ptr<_>)
    ))
    .on_world(&[1, 3], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_dcb0,
        actor_life_state::face_animation_data(Ptr<_>) -> u32
    ))
    .on_world(&[1, 3], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_cba0,
        actor_life_state::clear_cached_flag_8(Ptr<_>)
    ))
    .on_world(&[1, 3, 4], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_cached_floats() {
    Diff::new(entry!(
        0x008a_c990,
        actor_life_state::set_cached_float_2c(Ptr<_>, f32)
    ))
    .on_world(&[1, 4], &[Input::Of(&FLOATS)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_cb70,
        actor_life_state::set_cached_float_10(Ptr<_>, f32)
    ))
    .on_world(&[1, 4], &[Input::Of(&FLOATS)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_c8b0,
        actor_life_state::second_base_height(Ptr<_>) -> f32
    ))
    .on_world(&[1, 2, 3, 4], &[], |w, _| vec![w.actor + 0xa8])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_c9d0,
        actor_life_state::worn_weapon_value(Ptr<_>) -> f32
    ))
    .on_world(&[1, 3, 4, 5, 8], &[], |w, _| vec![w.actor + 0xa8])
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_combat_strength() {
    Diff::new(entry!(
        0x008a_cbe0,
        actor_life_state::combat_strength(Ptr<_>, f32) -> f32
    ))
    .on_world(
        &[1, 3, 4, 7],
        &[Input::Of(&[
            0xbf80_0000,
            0,
            0x4248_0000,
            0x4020_0000,
            0x3f00_0000,
            0x7fc0_0000,
            0xc080_0000,
        ])],
        |w, case| vec![w.actor, case.word(1)],
    )
    .max_cases(96)
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_life_states_and_ghost() {
    Diff::new(entry!(
        0x008a_ce10,
        actor_life_state::set_life_state_3(Ptr<_>, bool)
    ))
    .on_world(&[2, 3, 6], &[Input::Of(&BOOLS)], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_ce50,
        actor_life_state::set_life_state_5(Ptr<_>, bool)
    ))
    .on_world(&[1, 6, 7], &[Input::Of(&BOOLS)], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_ce90,
        actor_life_state::is_ghost(Ptr<_>) -> u8
    ))
    .on_world(&[1, 2, 3, 4], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_cf10, actor_life_state::set_ghost(Ptr<_>, u8)))
        .on_world(&[1, 2, 3, 4], &[Input::Of(&BOOLS)], |w, case| {
            vec![w.actor, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_cc80,
        actor_life_state::refresh_after_life_state(Ptr<_>)
    ))
    .on_world(&[1, 2, 3, 4], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_collision_sound() {
    Diff::new(entry!(
        0x008a_cff0,
        actor_life_state::play_collision_sound(Ptr<_>, u32, u32, u32, Ptr<_>, u32, u32)
    ))
    .on_world(
        &[1, 3, 5, 13],
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 3]),
            Input::Of(&[0, 6, 0x102]),
        ],
        |w, case| {
            let hit = [0, w.hit][case.word(1) as usize];
            vec![
                w.actor,
                0x4120_0000,
                0xc2c8_0000,
                0x7f80_0001,
                hit,
                case.word(2),
                case.word(3),
            ]
        },
    )
    .max_cases(96)
    .run()
    .assert_same();
}

/// The angle, loaded cell, spacing and forcing of the group moves: every pair of their values in
/// six rows, each row run on every seed.
const MOVES: [(u32, bool, bool, bool); 6] = [
    (0, false, false, false),
    (0, true, true, true),
    (0x3fc0_0000, false, true, false),
    (0x3fc0_0000, true, false, true),
    (0x7f80_0001, false, false, true),
    (0x7f80_0001, true, true, false),
];

#[test]
fn actor_p4_life_state_moves() {
    Diff::new(entry!(
        0x008a_d1c0,
        actor_life_state::move_group(Ptr<_>, Ptr<_>, f32, u32, u32, bool, bool)
    ))
    .on_world(
        &[5, 6, 8, 9, 11, 15],
        &[Input::Of(&[0, 1, 2, 3, 4, 5])],
        |w, case| {
            let (angle, loaded, spaced, forced) = MOVES[case.word(1) as usize];
            let cell = if loaded { w.cell } else { 0 };
            vec![
                w.actor,
                w.point,
                angle,
                cell,
                0x0600_1300,
                u32::from(spaced),
                u32::from(forced),
            ]
        },
    )
    .allow_nan_payloads()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_d910,
        actor_life_state::move_group_to(Ptr<_>, Ptr<_>, bool, bool)
    ))
    .on_world(
        &[1, 2, 4, 5, 6, 8],
        &[Input::Of(&[0, 1]), Input::Of(&[0, 1])],
        |w, case| vec![w.actor, w.reference, case.word(1), case.word(2)],
    )
    .allow_nan_payloads()
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_search_package() {
    Diff::new(entry!(
        0x008a_d970,
        actor_life_state::start_search_package(Ptr<_>, u32, u32, u32, u32, bool)
    ))
    .on_world_with_process(
        &[2, 8],
        &[Input::Of(&[0, 1]), Input::Of(&BOOLS)],
        |w, case| {
            let place = [0, 0x4120_0000][case.word(1) as usize];
            vec![w.actor, w.reference, place, 0, place, case.word(2)]
        },
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p4_life_state_pick_up_sound_name() {
    Diff::new(entry!(
        0x008a_dcf0,
        actor_life_state::pick_up_sound_name(Ptr<_>, Ptr<_>, u8, u8) -> u32
    ))
    .on_world(
        &[1, 2, 3, 5, 6, 10],
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
        ],
        |w, case| {
            let item = [0, w.item][case.word(1) as usize];
            vec![w.actor, item, case.word(2), case.word(3)]
        },
    )
    .max_cases(96)
    .run()
    .assert_same();
}
