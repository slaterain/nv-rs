//! The differential test of `Actor`'s package, flee and weapon-out bodies
//! (`engine_typed::ai::actor_packages`, `008a6630` to `008a7760`) against their translations: the
//! flee targets' removal and test, the controller's flag, the talking and package getters, the
//! weapon-out state and its setter, the heading set, the door searches, `EvaluatePackage`,
//! `SetAnimAction` and the two packages made on the spot.
//!
//! One world, set by a case's seed and gates: an actor (its own vtable of stand-in slots that log
//! and answer a word each; its process, mover, talking byte and form word), its process (a vtable
//! of stand-ins; its hour word), a package (its slot 0x13c, type byte, flee targets and target
//! word), a follower, the player, a weapon, the animations and the exe's globals. Each gate turns
//! one answer on, so a test's list of gates walks its function's branches one by one; the seed
//! varies the words that only pass through, and sets the high bytes of a false answer where the
//! exe reads `AL`. Every callee outside the AI and leaf families is a stand-in that logs its words
//! and answers what the gates say.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_packages, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
const SEEDS: [u32; 2] = [1, 2];
/// A case's index into its test's list of gates.
static INDEX: [u32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

const PLAYER: u32 = 0x011d_ea3c;
const VATS_STATE: u32 = 0x011f_2250;
const ANIM_GROUP_TABLE: u32 = 0x0119_77e0;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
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

fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret {
        st0: f64::from(f32::from_bits(answer_of(e, TAG))),
        ..Ret::default()
    }
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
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

// The gates: each one turns an answer of the world on.
/// The actor has its process (+0x68).
const PROCESS: u64 = 1 << 0;
/// The actor is the player.
const PLAYER_IS: u64 = 1 << 1;
/// The actor's slot 0x22c answers 1.
const BUSY: u64 = 1 << 2;
/// The current package (`009344a0`, the process's slots 0x22c and 0x27c) is the package.
const PACKAGE: u64 = 1 << 3;
/// The package's type: 0x16 (flee), 4 or 0x1a; 3 without these.
const FLEE: u64 = 1 << 4;
const TYPE_4: u64 = 1 << 5;
const TYPE_1A: u64 = 1 << 6;
/// The flee targets are not empty, and `009f1350` empties them.
const TARGETS: u64 = 1 << 7;
const EMPTIES: u64 = 1 << 8;
/// `00493bb0` holds.
const ALIVE: u64 = 1 << 9;
/// The actor's talking-to-player byte.
const TALKING: u64 = 1 << 10;
/// The mover's flags have 0x800.
const MODE_800: u64 = 1 << 11;
/// The iron sights are up (the process's slot 0x404), the VATS mode is 4.
const SIGHTS: u64 = 1 << 12;
const VATS_4: u64 = 1 << 13;
/// The process's weapon (slot 0x148), its form (+8), its animation (slot 0x1b8), its weapon-out
/// state (slot 0x44c).
const WEAPON: u64 = 1 << 14;
const WEAPON_FORM: u64 = 1 << 15;
const ANIMATION: u64 = 1 << 16;
const OUT: u64 = 1 << 17;
/// The animation has the weapon-out group (`00494710`).
const LOADED: u64 = 1 << 18;
/// The first and second byte arguments: `out`, `now`; `reset_ai`.
const ARG: u64 = 1 << 19;
const ARG2: u64 = 1 << 20;
/// The reference's word +0x108 (`004f8960`): 0, 4; 2 without these.
const STATE_0: u64 = 1 << 21;
const STATE_4: u64 = 1 << 22;
/// The doors: the global object's flag (`0042ce10`), a parent cell, an interrupt package
/// (`00678610`), the package's flags for the first searches (`005394a0` and `00670ef0`;
/// `00670ed0` and `00670f10`) and the second (`00670f40`, `00670f60`), its slot 0x13c and the
/// process's slot 0x1bc.
const LOCKED: u64 = 1 << 23;
const CELL: u64 = 1 << 24;
const INTERRUPT: u64 = 1 << 25;
const FLAG_B: u64 = 1 << 26;
const FLAG_A: u64 = 1 << 27;
const FLAG_B2: u64 = 1 << 28;
const FLAG_A2: u64 = 1 << 29;
const ACCEPT: u64 = 1 << 30;
const DONE: u64 = 1 << 31;
/// The actor's slot 0x214: 4, 9, 2; 0 without these.
const KIND_4: u64 = 1 << 32;
const KIND_9: u64 = 1 << 33;
const KIND_OTHER: u64 = 1 << 34;
/// The process's word +0x28 (the hour is told).
const HOUR_WORD: u64 = 1 << 35;
/// The follower: the process's slot 0x360, its slot 0x128 and the follower's slot 0x100.
const FOLLOWING: u64 = 1 << 36;
const FOLLOWER: u64 = 1 << 37;
const FOLLOWER_ACTOR: u64 = 1 << 38;
/// The extra data's package (`0041cb10`, the editor package without a current one that is not an
/// interrupt package): another package, or the package.
const EDITOR: u64 = 1 << 39;
const EDITOR_SAME: u64 = 1 << 40;
/// `00441b00` holds; the package's word +0x30.
const MODEL: u64 = 1 << 41;
const TARGET_WORD: u64 = 1 << 42;
/// The anim action is 4; the animation's slot-2 value (`00491040`); a sequence whose group's
/// table entry is 2 (`005f2420`); a melee weapon (`006450c0`); a group of type 0xaa (`005f2440`).
const CURRENT_4: u64 = 1 << 43;
const SLOT_2: u64 = 1 << 44;
const SEQUENCE: u64 = 1 << 45;
const TABLE_2: u64 = 1 << 46;
const MELEE: u64 = 1 << 47;
const TYPE_AA: u64 = 1 << 48;
/// The new packages: `00437bf0`, `00437bd0`, the process's slot 0x4d0 at 0x7f, no memory for the
/// location, no back-up package from the cast.
const EXTRA_A: u64 = 1 << 49;
const EXTRA_B: u64 = 1 << 50;
const BUSY_4D0: u64 = 1 << 51;
const NO_MEMORY: u64 = 1 << 52;
const NO_CAST: u64 = 1 << 53;

/// The stand-ins (tags answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    for page in [
        0x0101_2000,
        0x0103_0000,
        0x0119_7000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x011f_2000,
    ] {
        e.map(page, 0x1000);
    }
    // -1.0, 1.0 (a double), the search radius 5000.0, the model loader, the data handler, the
    // doors' global object and the anim group table's entries 1 (2) and 3 (1).
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u64(0x0101_2070, 0x3ff0_0000_0000_0000);
    e.mem.set_u32(0x0103_0020, 0x459c_4000);
    e.mem.set_u32(0x011c_3b3c, 0x0b10_0000);
    e.mem.set_u32(0x011c_3f2c, 0x0b20_0000);
    e.mem.set_u32(0x011d_df38, 0x0b30_0000);
    e.mem.set_u32(ANIM_GROUP_TABLE + 0x24, 2);
    e.mem.set_u32(ANIM_GROUP_TABLE + 3 * 0x24, 1);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x20 0x24 0x28 0x100 0x118 0x128 0x13c 0x148 0x15c 0x1b8 0x1bc 0x1c0 0x1f4 0x20c
        0x214 0x22c 0x230 0x234 0x27c 0x288 0x28c 0x294 0x2f4 0x340 0x360 0x3e4 0x3ec 0x404 0x418
        0x434 0x44c 0x450 0x4b8 0x4bc 0x4c0 0x4c8 0x4d0 0x4e0 0x4ec 0x524 0x59c 0x5a8);
    macro_rules! logged_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged::<$t>); )* };
    }
    logged_at!(
        0x0062_96b0 => 0x01, 0x0093_44a0 => 0x02, 0x0049_3bb0 => 0x04, 0x005f_2370 => 0x07,
        0x0049_4710 => 0x08, 0x0057_15d0 => 0x09,
        0x0044_7330 => 0x0a, 0x0049_0400 => 0x0b, 0x009c_8950 => 0x0c, 0x004f_8960 => 0x0d,
        0x0057_57d0 => 0x0f, 0x0057_57a0 => 0x10, 0x0042_ce10 => 0x11, 0x008d_6f30 => 0x12,
        0x0067_8610 => 0x13, 0x0053_94a0 => 0x14, 0x0067_0ed0 => 0x15, 0x0046_f280 => 0x16,
        0x0067_0f40 => 0x17, 0x0067_0f60 => 0x18, 0x0069_3d50 => 0x1a, 0x0067_0f10 => 0x1c, 0x0067_0ef0 => 0x1d, 0x005d_43c0 => 0x1e, 0x0042_2690 => 0x1f,
        0x0041_cb10 => 0x20, 0x005a_c750 => 0x22, 0x0044_1b00 => 0x23, 0x0040_1170 => 0x24,
        0x0049_6080 => 0x27,
        0x0049_8910 => 0x28, 0x0067_2930 => 0x29, 0x0049_1040 => 0x2a, 0x0048_f7f0 => 0x2b,
        0x005f_2420 => 0x2c, 0x0064_50c0 => 0x2d, 0x0043_01b0 => 0x2e, 0x005f_2440 => 0x2f,
        0x0095_0a60 => 0x30, 0x0043_7bf0 => 0x31, 0x0043_7bd0 => 0x32, 0x0067_0b90 => 0x33,
        0x0067_0fc0 => 0x34, 0x0082_6b40 => 0x35, 0x0082_6b90 => 0x36, 0x0040_1000 => 0x37,
        0x0067_f3c0 => 0x39, 0x0067_1d30 => 0x3a, 0x0067_0b30 => 0x3b, 0x0098_4f60 => 0x3c,
        0x00ec_43fb => 0x3d, 0x009e_d0d0 => 0x3e,
    );
    // The heading's normalization (`004b1480`) and the calendar's hour, in ST0.
    e.register(0x004b_1480, logged_float::<0x0e>);
    e.register(0x0086_7da0, logged_float::<0x19>);
    // The package's type (`MOVSX` of its byte +0x20), as the exe's body answers it.
    e.register(0x0041_ca90, |e, a| {
        log_words(e, 0x3f, a);
        ret(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
    });
    // The flee target's removal: with its answer set, the package's target list empties.
    e.register(0x009f_1350, |e, a| {
        log_words(e, 0x03, a);
        if answer_of(e, 0x03) != 0 {
            e.mem.set_u32(a[0] + 0x98, 0);
            e.mem.set_u32(a[0] + 0x9c, 0);
        }
        ret(0)
    });
    // The location's constructor answers its object.
    e.register(0x0067_f030, |e, a| {
        log_words(e, 0x38, a);
        ret(a[0])
    });
}

/// The objects a test calls with.
struct World {
    actor: u32,
    package: u32,
}

/// The world of `seed` with `gates` on.
fn world(e: &mut Engine, seed: u32, gates: u64) -> World {
    stand_ins(e);
    let on = |bit: u64| gates & bit != 0;
    let odd = seed & 1 != 0;
    let flag = |bit: u64| {
        if on(bit) {
            1
        } else if odd {
            0x100
        } else {
            0
        }
    };
    let actor = object(e, 0x200);
    let process = object(e, 0x200);
    let package = object(e, 0x100);
    let mover = object(e, 0x90);
    let follower = object(e, 0x200);
    let other = object(e, 0x200);
    let editor = e.mem.alloc(0x40);
    let anim = e.mem.alloc(0x40);
    let first_person = e.mem.alloc(0x40);
    let weapon = e.mem.alloc(0x10);
    let weapon_form = e.mem.alloc(0x10);
    let cell = e.mem.alloc(0x10);
    let made = e.mem.alloc(0x100);
    let block = e.mem.alloc(0x10);
    let back_up = e.mem.alloc(0x40);
    e.mem
        .set_u32(PLAYER, if on(PLAYER_IS) { actor } else { other });
    // The actor: its process, mover, talking byte, form word and evaluation bytes.
    if on(PROCESS) {
        e.mem.set_u32(actor + 0x68, process);
    }
    e.mem.set_u32(actor + 0x190, mover);
    e.mem.set_u8(actor + 0x7d, u8::from(on(TALKING)));
    e.mem.set_u32(actor + 0x20, 0x0510_0000 + seed);
    e.mem.set_u8(actor + 0x145, 0xcc);
    e.mem.set_u8(actor + 0x146, 0xcc);
    let kind = if on(KIND_4) {
        4
    } else if on(KIND_9) {
        9
    } else if on(KIND_OTHER) {
        2
    } else {
        0
    };
    answer(e, actor, 0x22c, flag(BUSY));
    answer(e, actor, 0x214, kind);
    answer(e, actor, 0x1f4, 0x0520_0000 + seed);
    answer(e, mover, 0x20, if on(MODE_800) { 0x801 } else { 0x401 });
    // The process.
    let current = if on(PACKAGE) { package } else { 0 };
    answer(e, process, 0x22c, current);
    answer(e, process, 0x27c, current);
    answer(e, process, 0x4b8, if odd { 1 } else { 0x100 });
    answer(e, process, 0x44c, flag(OUT));
    answer(e, process, 0x404, flag(SIGHTS));
    answer(e, process, 0x4e0, if odd { 0x100 } else { 1 });
    answer(e, process, 0x148, if on(WEAPON) { weapon } else { 0 });
    answer(e, process, 0x1b8, if on(ANIMATION) { anim } else { 0 });
    answer(e, process, 0x1bc, flag(DONE));
    answer(e, process, 0x360, flag(FOLLOWING));
    answer(e, process, 0x128, if on(FOLLOWER) { follower } else { 0 });
    answer(e, follower, 0x100, flag(FOLLOWER_ACTOR));
    let action = if on(CURRENT_4) {
        4
    } else if odd {
        7
    } else {
        0xffff_ffff
    };
    answer(e, process, 0x3e4, action);
    answer(e, process, 0x4d0, if on(BUSY_4D0) { 0x7f } else { 0x17f });
    e.mem.set_u32(process + 0x28, u32::from(on(HOUR_WORD)));
    // The package: its type, flee targets, target word and slot 0x13c.
    let package_type = if on(FLEE) {
        0x16
    } else if on(TYPE_4) {
        4
    } else if on(TYPE_1A) {
        0x1a
    } else {
        3
    };
    e.mem.set_u8(package + 0x20, package_type);
    if on(TARGETS) {
        e.mem
            .set_u32(package + if odd { 0x98 } else { 0x9c }, 0x0530_0000);
    }
    if on(TARGET_WORD) {
        e.mem.set_u32(package + 0x30, 0x0540_0000);
    }
    answer(e, package, 0x13c, flag(ACCEPT));
    if on(WEAPON_FORM) {
        e.mem.set_u32(weapon + 8, weapon_form);
    }
    e.mem
        .set_u32(VATS_STATE + 8, if on(VATS_4) { 4 } else { 2 });
    // The stand-ins' answers.
    let state = if on(STATE_0) {
        0
    } else if on(STATE_4) {
        4
    } else {
        2
    };
    let editor = if on(EDITOR) {
        editor
    } else if on(EDITOR_SAME) {
        package
    } else {
        0
    };
    let answers = [
        (0x02, current),
        (0x03, u32::from(on(EMPTIES))),
        (0x04, flag(ALIVE)),
        (0x07, 0xabcd_0018),
        (0x08, flag(LOADED)),
        (0x09, 0x0550_0000),
        (0x0a, 0x0560_0000),
        (0x0d, state),
        (0x0e, if odd { 0x3fc0_0000 } else { 0xbe80_0000 }),
        (0x11, flag(LOCKED)),
        (0x12, if on(CELL) { cell } else { 0 }),
        (0x13, flag(INTERRUPT)),
        (0x14, flag(FLAG_B)),
        (0x15, flag(FLAG_A)),
        (0x17, flag(FLAG_B2)),
        (0x18, flag(FLAG_A2)),
        (0x19, if odd { 0x40b0_0000 } else { 0x3e80_0000 }),
        (0x1c, flag(FLAG_A)),
        (0x1d, flag(FLAG_B)),
        (0x1e, 0x0570_0000 + seed),
        (0x20, editor),
        (0x23, flag(MODEL)),
        (0x24, 0x2a),
        (0x29, 3),
        (0x2a, if on(SLOT_2) { 0x0580_0000 } else { 0 }),
        (0x2b, 0x0590_0000),
        (0x2c, if on(TABLE_2) { 1 } else { 3 }),
        (0x2d, flag(MELEE)),
        (0x2e, 0x5a5a_0123),
        (0x2f, if on(TYPE_AA) { 0xaa } else { 0x1aa }),
        (0x30, first_person),
        (0x31, flag(EXTRA_A)),
        (0x32, flag(EXTRA_B)),
        (0x33, made),
        (0x37, if on(NO_MEMORY) { 0 } else { block }),
        (0x3d, if on(NO_CAST) { 0 } else { back_up }),
    ];
    for (tag, word) in answers {
        set_answer(e, tag, word);
    }
    World { actor, package }
}

/// The other families' typed callees, by address in these tests (stand-ins).
const BY_ADDRESS: &[u32] = &[
    0x0093_44a0,
    0x0041_cb10,
    0x0041_ca90,
    0x0049_3bb0,
    0x008d_6f30,
    0x005f_2370,
    0x004f_8960,
    0x0042_ce10,
    0x0067_8610,
    0x0067_0ed0,
    0x0067_0f40,
    0x0067_0f60,
    0x0069_3d50,
    0x0067_0f10,
    0x0067_0ef0,
    0x0042_2690,
    0x0067_2930,
    0x005f_2420,
    0x0064_50c0,
    0x0043_01b0,
    0x005f_2440,
    0x0095_0a60,
    0x0067_0b90,
    0x0067_0fc0,
    0x0040_1000,
    0x0067_1d30,
    0x00ec_43fb,
];

/// What the mover's typed bodies do in place (`engine_typed::ai::actor_mover`): the failed
/// destination's reset and the empty `00483710`.
const IN_PLACE: &[u32] = &[0x006d_2c00, 0x0048_3710];

/// The words a test calls with, from its world, the case's gates and the case.
type Words = fn(&World, u64, &Case) -> Vec<u32>;

/// The common part of every test here: each case is a seed and one of `gates`, then `extra`.
trait OnWorld {
    fn on_world(self, gates: &'static [u64], extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, gates: &'static [u64], extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS), Input::Of(&INDEX[..gates.len()])];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .inputs(&inputs)
            .max_cases(512)
            .setup(move |e, case| {
                let on = gates[case.word(1) as usize];
                let w = world(e, case.word(0), on);
                words(&w, on, case)
            })
    }
}

/// A byte argument from a gate.
fn byte(gates: u64, bit: u64) -> u32 {
    u32::from(gates & bit != 0)
}

const REMOVE_FLEE: [u64; 6] = [
    0,
    PACKAGE,
    PACKAGE | FLEE,
    PACKAGE | FLEE | TARGETS,
    PACKAGE | FLEE | TARGETS | EMPTIES,
    PACKAGE | FLEE | TARGETS | EMPTIES | ALIVE,
];

#[test]
fn actor_p4_packages_flee_targets() {
    Diff::new(entry!(
        0x008a_6730,
        actor_packages::remove_flee_target(Ptr<_>, u32)
    ))
    .on_world(&REMOVE_FLEE, &[], |w, _, case| {
        vec![w.actor, 0x0600_0000 + case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_67d0,
        actor_packages::flee_targets_empty(Ptr<_>) -> bool
    ))
    .on_world(&[0, TARGETS], &[], |w, _, _| vec![w.package])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_packages_getters() {
    Diff::new(entry!(
        0x008a_6630,
        actor_packages::controller_flag_80(Ptr<_>)
    ))
    .on_world(&[0], &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_67f0,
        actor_packages::is_talking(Ptr<_>) -> bool
    ))
    .on_world(&[0, TALKING, PROCESS, PROCESS | TALKING], &[], |w, _, _| {
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_69d0,
        actor_packages::is_continuing_package_for_pc(Ptr<_>) -> u8
    ))
    .on_world(&[0, PROCESS], &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
}

const SET_WEAPON_OUT: [u64; 12] = [
    ARG | MODE_800,
    PROCESS | ARG | PLAYER_IS | SIGHTS,
    ARG,
    PROCESS | MODE_800,
    PROCESS | PLAYER_IS | MODE_800 | VATS_4,
    PROCESS | ARG | OUT,
    PROCESS | ARG,
    PROCESS | ARG | ANIMATION | LOADED,
    PROCESS | ARG | ANIMATION,
    PROCESS | ARG | ANIMATION | WEAPON,
    PROCESS | ARG | PLAYER_IS,
    PROCESS | OUT,
];

const WEAPON_OUT: [u64; 5] = [
    MODE_800,
    MODE_800 | PLAYER_IS,
    MODE_800 | PLAYER_IS | VATS_4,
    PROCESS,
    PROCESS | OUT,
];

#[test]
fn actor_p4_packages_weapon_out() {
    Diff::new(entry!(
        0x008a_6840,
        actor_packages::set_weapon_out(Ptr<_>, u8)
    ))
    .on_world(&SET_WEAPON_OUT, &[], |w, gates, _| {
        vec![w.actor, byte(gates, ARG)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_6970,
        actor_packages::is_weapon_out(Ptr<_>) -> u8
    ))
    .on_world(&WEAPON_OUT, &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
}

/// Headings: ordinary, zero of either sign, a quiet NaN.
const HEADINGS: [u32; 4] = [0x3f80_0000, 0xc2c8_0000, 0x8000_0000, 0x7fc0_0000];

const DOORS: [u64; 11] = [
    0,
    PROCESS | BUSY,
    PROCESS | LOCKED,
    PROCESS,
    PROCESS | PACKAGE,
    PROCESS | PACKAGE | CELL | INTERRUPT,
    PROCESS | PACKAGE | CELL,
    PROCESS | PACKAGE | CELL | FLAG_B | ACCEPT | DONE,
    PROCESS | PACKAGE | CELL | FLAG_A | ACCEPT | FLAG_B2,
    PROCESS | PACKAGE | CELL | FLAG_A | FLAG_B | ACCEPT | FLAG_A2,
    PROCESS | PACKAGE | CELL | ACCEPT,
];

#[test]
fn actor_p4_packages_heading_and_doors() {
    Diff::new(entry!(
        0x008a_6a00,
        actor_packages::set_heading_in_state_0_or_4(Ptr<_>, f32)
    ))
    .on_world(
        &[STATE_0, STATE_4 | PROCESS, 0, STATE_0 | PROCESS | KIND_4],
        &[Input::Of(&HEADINGS)],
        |w, _, case| vec![w.actor, case.word(2)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_6a40,
        actor_packages::unlock_lock_doors_procedure(Ptr<_>)
    ))
    .on_world(&DOORS, &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
}

const EVALUATE: [u64; 14] = [
    BUSY | ARG | ARG2,
    0,
    PROCESS | ARG2,
    ARG | ALIVE | KIND_OTHER,
    ARG | KIND_4,
    ARG | PROCESS | HOUR_WORD,
    ARG | PROCESS | KIND_9,
    ARG | ARG2,
    ARG | ARG2 | PROCESS,
    ARG | ARG2
        | PROCESS
        | PACKAGE
        | FLAG_A
        | FLAG_B
        | FOLLOWING
        | FOLLOWER
        | FOLLOWER_ACTOR
        | EDITOR
        | TYPE_4
        | KIND_4
        | HOUR_WORD
        | TARGET_WORD
        | ALIVE,
    ARG | ARG2
        | PROCESS
        | PACKAGE
        | FOLLOWING
        | FOLLOWER
        | EDITOR_SAME
        | MODEL
        | KIND_OTHER
        | ANIMATION
        | SLOT_2
        | TYPE_AA,
    ARG | ARG2 | PROCESS | KIND_4,
    ARG | ARG2 | PROCESS | KIND_9 | FOLLOWING | EDITOR,
    ARG | ARG2 | PROCESS | KIND_OTHER | PLAYER_IS,
];

#[test]
fn actor_p4_packages_evaluate_package() {
    Diff::new(entry!(
        0x008a_6ce0,
        actor_packages::evaluate_package(Ptr<_>, u8, u8)
    ))
    .on_world(&EVALUATE, &[], |w, gates, _| {
        vec![w.actor, byte(gates, ARG), byte(gates, ARG2)]
    })
    .run()
    .assert_same();
}

/// Actions: the weapon ones' bounds (2, 4, 6) and the others around them, the block (7) and -1.
const ACTIONS: [u32; 6] = [2, 3, 4, 6, 7, 0xffff_ffff];

const ANIM_ACTION: [u64; 9] = [
    0,
    PROCESS,
    PROCESS | ANIMATION | CURRENT_4,
    PROCESS | ANIMATION,
    PROCESS | ANIMATION | SLOT_2 | SEQUENCE | TABLE_2,
    PROCESS | ANIMATION | SLOT_2 | SEQUENCE | WEAPON | WEAPON_FORM | TYPE_AA,
    PROCESS | ANIMATION | SLOT_2 | WEAPON | WEAPON_FORM | MELEE | TYPE_AA | PLAYER_IS,
    PROCESS | ANIMATION | SLOT_2 | TYPE_AA,
    PROCESS | ANIMATION | SLOT_2 | WEAPON,
];

#[test]
fn actor_p4_packages_set_anim_action() {
    Diff::new(entry!(
        0x008a_73e0,
        actor_packages::set_anim_action(Ptr<_>, i32, u32)
    ))
    .on_world(&ANIM_ACTION, &[Input::Of(&ACTIONS)], |w, gates, case| {
        let sequence = if gates & SEQUENCE != 0 {
            0x05a0_0000
        } else {
            0
        };
        vec![w.actor, case.word(2), sequence]
    })
    .run()
    .assert_same();
}

const PACKAGE_AT_SELF: [u64; 7] = [
    PROCESS | EXTRA_A,
    PROCESS | EXTRA_B,
    PROCESS | PACKAGE | TYPE_1A,
    PROCESS | BUSY_4D0,
    PROCESS | PACKAGE,
    PROCESS | NO_MEMORY,
    PROCESS,
];

const BACK_UP_PACKAGE: [u64; 5] = [
    PROCESS | EXTRA_A,
    PROCESS | PACKAGE | TYPE_1A,
    PROCESS,
    PROCESS | NO_CAST,
    PROCESS | PACKAGE | PLAYER_IS | CELL,
];

#[test]
fn actor_p4_packages_new_packages() {
    Diff::new(entry!(
        0x008a_75a0,
        actor_packages::start_package_at_self(Ptr<_>)
    ))
    .on_world(&PACKAGE_AT_SELF, &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_7760,
        actor_packages::start_back_up_package(Ptr<_>)
    ))
    .on_world(&BACK_UP_PACKAGE, &[], |w, _, _| vec![w.actor])
    .run()
    .assert_same();
}
