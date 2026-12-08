//! The differential test of the AI family's movement and getters (`engine_typed::ai::movement`)
//! against their translations (`Actor::Move`'s, which runs `MobileObject::Move`, is in
//! `typed_ai_move.rs`): `MobileObject`'s location set
//! (`00931620`), looking angle (`00931d70`, `00931d90`), heading (`00931b60`), controller word
//! (`00931ed0`) and process vectors (`00933630`, `00933700`), the combat target map's attacker
//! array (`009a4250`), `NiPointer`'s assignment (`006e5cc0`), the one-load getters, the process
//! slots answered in place (`0091ec20`, `008d8b20`), the mover's pathing tests (`009dcd40`,
//! `009dcdb0`), `Actor::GetHeading` (`008bd7b0`), the creature's actor values (`008d4a80`,
//! `008d4840`, `008d4870`) and the modifier lookups (`00937760`, `009376e0`).
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word each,
//! its process or none, its loaded data and node, its angles and base form), its process (a vtable
//! of stand-ins), and the globals the bodies read (the fall settings, the looking bounds, the
//! heading's bounds). Every callee is a stand-in that logs its words and answers the seed's word;
//! the translations' one-load callees (the base form, a setting's value, the angles, the node, the
//! empty sound handle destructor) run as translations and the typed side does them in place.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{movement, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;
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
    if n >= 0x7c0 {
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
    e.mem.u32(ANSWERS + 4 * (tag & 0x3f))
}

/// A stand-in that logs its words under `TAG` and answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// A stand-in that logs its words under `TAG` and answers the tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret_f(f32::from_bits(answer_of(e, TAG)))
}

/// A stand-in that logs its words under `TAG` and answers its first word (a `this` it returns).
fn logged_this<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(a[0])
}

/// A stand-in that logs its words under `TAG` and writes three words (the tag's word and the next
/// two) through its second word.
fn writes_vector<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    let w = answer_of(e, TAG);
    for i in 0..3 {
        e.mem.set_u32(a[1] + 4 * i, w.wrapping_add(i));
    }
    ret(a[1])
}

/// The stand-in for a slot: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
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

/// The stand-ins (tags 0x01-0x3f answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_2000,
        0x0101_f000,
        0x0102_3000,
        0x0108_4000,
        0x0108_a000,
        0x011c_f000,
        0x011c_d000,
        0x011d_0000,
        0x011d_1000,
        0x011d_f000,
        0x011e_0000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x100 0x20c 0x214 0x218 0x21c 0x230 0x23c 0x28c 0x2d8 0x338 0x360 0x398 0x39c 0x3ac 0x40c 0x4c8 0x5f0 0x618);
    // The location set's callees.
    e.register(0x0057_5830, logged::<0x01>);
    e.register(0x0056_20e0, logged::<0x02>);
    e.register(0x0045_8b20, logged::<0x03>);
    e.register(0x0080_fb00, logged::<0x04>);
    e.register(0x005d_10f0, logged::<0x05>);
    e.register(0x0087_cee0, logged::<0x06>);
    e.register(0x00c6_e030, logged::<0x07>);
    e.register(0x0044_0460, logged::<0x08>);
    // The looking angle's set, the controller's value, the stored word (the dispatch family's).
    e.register(0x0057_5770, logged::<0x09>);
    e.register(0x0070_c440, |e, a| {
        log_words(e, 0x0a, a);
        let w = answer_of(e, 0x0a);
        e.mem.set_u32(a[1], w);
        ret(a[1])
    });
    e.register(0x008c_71b0, |e, a| {
        log_words(e, 0x0b, a);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The heading: its normalization (the angle back, less 0.5 for a tag answer of 1), the
    // character test, the two setters.
    e.register(0x004b_1480, |e, a| {
        log_words(e, 0x0c, a);
        let angle = f32::from_bits(a[0]);
        ret_f(if answer_of(e, 0x0c) == 1 {
            angle - 0.5
        } else {
            angle
        })
    });
    e.register(0x0057_57a0, logged::<0x0e>);
    e.register(0x0057_57d0, logged::<0x0f>);
    // The process vectors: the forms family's difference and sum, the reference's own.
    e.register(0x0050_ea10, writes_vector::<0x10>);
    e.register(0x0050_ea50, writes_vector::<0x11>);
    e.register(0x0056_fb10, writes_vector::<0x12>);
    e.register(0x0056_fba0, writes_vector::<0x13>);
    // `Actor::Move`'s callees.
    // The interface's dialogue test (`IsInDialoguewithPlayer`'s first question).
    e.register(0x0070_50d0, logged::<0x14>);
    e.register(0x00c7_0550, logged_float::<0x17>);
    e.register(0x004d_d130, logged_float::<0x18>);
    e.register(0x005f_0c40, logged::<0x19>);
    e.register(0x0057_5d70, logged::<0x1a>);
    e.register(0x0058_6320, logged::<0x1b>);
    e.register(0x0041_a250, logged_this::<0x1d>);
    e.register(0x0045_3a70, logged::<0x1e>);
    e.register(0x00ad_7550, logged::<0x1f>);
    e.register(0x0041_8900, logged_this::<0x20>);
    e.register(0x00ad_8830, logged::<0x21>);
    e.register(0x0062_96b0, logged::<0x22>);
    e.register(0x0048_7f50, logged::<0x23>);
    // The map lookup (the dispatch family's): the value 0x26's word through `out` on a hit.
    e.register(0x0085_3130, |e, a| {
        log_words(e, 0x25, a);
        let hit = answer_of(e, 0x25);
        if hit != 0 {
            let value = answer_of(e, 0x26);
            e.mem.set_u32(a[2], value);
        }
        ret(hit)
    });
    // The reference counts (the dispatch family's).
    e.register(0x0040_1970, |e, a| {
        log_words(e, 0x27, a);
        // Now and then the release changes the word the assignment copies (a pointer the released
        // object held): the word at tag 0x3e's address set to tag 0x3d's.
        let watched = answer_of(e, 0x3e);
        if watched != 0 {
            let word = answer_of(e, 0x3d);
            e.mem.set_u32(watched, word);
        }
        ret(answer_of(e, 0x27))
    });
    e.register(0x0040_f6e0, logged::<0x28>);
    // The actor value flags test, the base form's immobile test (the forms family's).
    e.register(0x0040_6d70, logged::<0x2a>);
    e.register(0x005f_0c80, logged::<0x2b>);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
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

/// The world of seed `seed` (see the file's comment).
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let actor = object(e, 0x400);
    let process = object(e, 0x200);
    e.mem.set_u32(
        actor + 0x68,
        if r.pick(&[0, 1, 1]) == 0 { 0 } else { process },
    );
    // The loaded data and its node (+0x14).
    let loaded = match r.pick(&[0, 1, 1, 1]) {
        0 => 0,
        _ => {
            let l = e.mem.alloc(0x20);
            e.mem.set_u32(l + 0x14, r.pick(&[0, 0x0bad_0014]));
            l
        }
    };
    e.mem.set_u32(actor + 0x64, loaded);
    // The angles (+0x24, the looking angle first) and the heading base (+0x2c).
    for at in [0x24, 0x28, 0x2c] {
        e.mem.set_u32(actor + at, r.pick(&FLOATS));
    }
    // The base form: none for a third of the seeds.
    let base = match r.pick(&[0, 1, 1]) {
        0 => 0,
        _ => e.mem.alloc(0x40),
    };
    e.mem.set_u32(actor + 0x20, base);
    // The actor's slots: a character, its state, the world test, knocked, the loaded state.
    answer(e, actor, 0x100, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x214, r.pick(&[0, 1, 3, 4, 5, 6, 9, 10]));
    answer(e, actor, 0x218, r.pick(&[0, 1]));
    answer(e, actor, 0x230, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x360, r.pick(&[0, 1]));
    // The process's slots: the attack test, the vector object.
    answer(e, process, 0x4c8, r.pick(&[0, 1]));
    let vector = e.mem.alloc(0x20);
    answer(e, process, 0x5f0, r.pick(&[0, vector, vector]));
    // The globals: the fall settings (their values at +4), the landing threshold, the legs'
    // share and chance, the double 0.0, the looking bounds and the heading's bounds.
    e.mem
        .set_u32(0x011c_ff94 + 4, r.pick(&[0x4120_0000, 0x4040_0000]));
    e.mem.set_u32(
        0x011d_1410 + 4,
        r.pick(&[0x3f80_0000, 0x3f80_0000, 0x3f00_0000, 0]),
    );
    e.mem
        .set_u32(0x011d_0d20 + 4, r.pick(&[0x3f80_0000, 0x4000_0000]));
    e.mem
        .set_u32(0x011d_f6ec + 4, r.pick(&[0x4000_0000, 0x4120_0000]));
    e.mem
        .set_u32(0x011d_108c + 4, r.pick(&[0x3f00_0000, 0x3e80_0000]));
    e.mem.set_u32(0x011d_10c8 + 4, r.pick(&[0, 50, 100]));
    e.mem.set_u64(0x0101_2060, 0);
    e.mem
        .set_u32(0x0108_a7f8, r.pick(&[0x3fc9_0fdb, 0x3f80_0000]));
    e.mem
        .set_u32(0x011c_d8cc + 4, r.pick(&[0x4000_0000, 0x7fc0_0000]));
    e.mem.set_u64(0x0102_3128, 0.5f64.to_bits());
    e.mem.set_u64(0x0108_a7f0, (-1.5f64).to_bits());
    e.mem.set_u32(0x0108_a7ec, 0xbfc0_0000);
    e.mem
        .set_u64(0x0101_ff58, (-std::f64::consts::PI).to_bits());
    e.mem
        .set_u64(0x0101_ff48, (2.0 * std::f64::consts::PI).to_bits());
    e.mem.set_u64(0x0101_ff40, std::f64::consts::PI.to_bits());
    // The stand-ins' answers.
    for tag in 1u32..0x29 {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 1]));
    }
    let controller = e.mem.alloc(0x500);
    e.mem.set_u32(ANSWERS + 4 * 0x14, r.pick(&[0, 0, 0, 1]));
    // The controller (the process's slot 0x28c) and the process's dialogue with the player.
    answer(e, process, 0x28c, r.pick(&[0, controller]));
    answer(
        e,
        process,
        0x2d8,
        r.pick(&[controller, controller, controller, 0]),
    );
    e.mem.set_u32(ANSWERS + 4 * 0x06, r.pick(&[1, 1, 1, 0]));
    e.mem.set_u32(
        ANSWERS + 4 * 0x17,
        r.pick(&[0x41a0_0000, 0x41a0_0000, 0x40a0_0000, 0x7fc0_0000]),
    );
    e.mem.set_u32(
        ANSWERS + 4 * 0x18,
        r.pick(&[
            0x4000_0000,
            0x4000_0000,
            0xbf80_0000,
            0x7fc0_0000,
            0x3eaa_aaab,
        ]),
    );
    e.mem.set_u32(ANSWERS + 4 * 0x19, r.pick(&[0, 0, 1]));
    e.mem.set_u32(ANSWERS + 4 * 0x1a, r.pick(&[0, 0x0bad_001a]));
    e.mem.set_u32(ANSWERS + 4 * 0x1f, 0x0bad_001f);
    e.mem.set_u32(ANSWERS + 4 * 0x23, r.pick(&[0, 37, 99, 150]));
    e.mem.set_u32(ANSWERS + 4 * 0x0a, 0x0bad_000a);
    e.mem.set_u32(ANSWERS + 4 * 0x26, r.pick(&[0, 0x0bad_0026]));
    for tag in [0x10, 0x11, 0x12, 0x13] {
        e.mem.set_u32(ANSWERS + 4 * tag, 0x4000_0000 + tag);
    }
    // Picked last, so the picks above keep their streams: the turret behaviour byte, the answers
    // of tags 0x29-0x2b (0x29's still drawn, though nothing answers it now), the process's run-once package and procedure indexes, its sit/sleep state
    // and post-animation actions, its slots' answers and (half the seeds) the real bodies in its
    // slots 0x20c, 0x21c, 0x23c and 0x618; the actor's value owner (+0xa4, the actor's vtable).
    e.mem.set_u8(actor + 0x1b0, r.pick(&[0, 1, 2]) as u8);
    for tag in 0x29u32..0x2c {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 1, 0x100]));
    }
    e.mem.set_u32(process + 0xe4, r.pick(&[0, 0x0bad_00e4]));
    e.mem.set_u32(process + 0xf0, r.next());
    e.mem.set_u32(process + 0x10, r.next());
    e.mem
        .set_u8(process + 0x13d, r.pick(&[0, 3, 4, 9, 10]) as u8);
    e.mem.set_u32(process + 0x424, r.pick(&[0, 8, 0xf7, 0xff]));
    answer(e, process, 0x20c, r.pick(&[0, 1, 0x100]));
    let word = r.next();
    answer(e, process, 0x21c, word);
    let word = r.next();
    answer(e, process, 0x23c, word);
    answer(e, process, 0x618, r.pick(&[0, 8, 0xc, 0xf7]));
    if r.pick(&[0, 1]) == 1 {
        let vt = e.mem.u32(process);
        e.mem.set_u32(vt + 0x20c, RUN_ONCE_PACKAGE);
        e.mem.set_u32(vt + 0x21c, RUN_ONCE_PROCEDURE_INDEX);
        e.mem.set_u32(vt + 0x23c, CURRENT_PROCEDURE_INDEX);
        e.mem
            .set_u32(vt + 0x618, r.pick(&[POST_ANIMATION_ACTIONS, ANSWERS_ZERO]));
    }
    let vt = e.mem.u32(actor);
    e.mem.set_u32(actor + 0xa4, vt);
    let word = r.next();
    answer(e, actor, 0, word);
    // The actor's byte at +0x18d (`00566950`) from tag 0x1c's answer. Picked last, so the picks
    // above keep their streams: the actor's state word (+0x1ac), the process's attack word (+0x140)
    // and vector object (+0x224), its knock state slot, and (half the seeds each) the real bodies
    // in the actor's slots 0x100 (`008d0360`), 0x230 (`00884560`) and 0x214 (`008d8800`) and the
    // process's slots 0x4c8 (`008d8b80`) and 0x5f0 (`009ee020`).
    let byte = e.mem.u32(ANSWERS + 4 * 0x1c) as u8;
    e.mem.set_u8(actor + 0x18d, byte);
    e.mem.set_u32(actor + 0x1ac, r.pick(&[0, 1, 4, 5, 9, 10]));
    e.mem.set_u32(process + 0x140, r.pick(&[0, 1]));
    e.mem.set_u32(process + 0x224, r.pick(&[0, vector, vector]));
    answer(e, process, 0x40c, r.pick(&[0, 1]));
    let (avt, pvt) = (e.mem.u32(actor), e.mem.u32(process));
    for (vt, s, body) in REAL_BODIES
        .iter()
        .map(|&(o, s, b)| (if o == 0 { avt } else { pvt }, s, b))
    {
        if r.pick(&[0, 1]) == 1 {
            e.mem.set_u32(vt + s, body);
        }
    }
    World { actor, process }
}

/// The actor's (0) and the process's (1) slots that hold their real bodies for half the seeds.
const REAL_BODIES: [(u32, u32, u32); 5] = [
    (0, 0x100, 0x008d_0360),
    (0, 0x230, 0x0088_4560),
    (0, 0x214, 0x008d_8800),
    (1, 0x4c8, 0x008d_8b80),
    (1, 0x5f0, 0x009e_e020),
];

/// The process slots' bodies the typed code answers in place (`HighProcess` and
/// `MiddleHighProcess` hold them): the run-once package, its procedure index, the current
/// procedure index, the post-animation actions and the zero.
const RUN_ONCE_PACKAGE: u32 = 0x008d_83e0;
const RUN_ONCE_PROCEDURE_INDEX: u32 = 0x008d_8420;
const CURRENT_PROCEDURE_INDEX: u32 = 0x008d_03e0;
const POST_ANIMATION_ACTIONS: u32 = 0x0047_27d0;
const ANSWERS_ZERO: u32 = 0x00ac_bb70;
const SLOT_BODIES: &[u32] = &[
    RUN_ONCE_PACKAGE,
    RUN_ONCE_PROCEDURE_INDEX,
    CURRENT_PROCEDURE_INDEX,
    POST_ANIMATION_ACTIONS,
    ANSWERS_ZERO,
];

/// An `ActorMover` of seed `seed`: its state (+0x6c), its path (+0x20) or none, its bytes (the
/// path failed +0x70, the forced move mode +0x71, waiting for a path +0x74) and what the path test
/// (`009dc530`, this family's) reads of the path: its node count (+0x10), its two loaded indexes
/// (+0x18, +0x1c) and its second count (+0x28).
fn mover(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x6a09_e667_f3bc_c908 ^ ((u64::from(seed) << 24) | u64::from(seed)));
    let m = e.mem.alloc(0x100);
    e.mem.set_u32(m + 0x6c, r.pick(&[0, 2, 4, 4, 6, 7, 8]));
    for at in [0x70, 0x71, 0x74] {
        e.mem.set_u8(m + at, r.pick(&[0, 0, 1]) as u8);
    }
    let path = e.mem.alloc(0x40);
    e.mem.set_u32(m + 0x20, r.pick(&[0, path, path]));
    e.mem.set_u32(path + 0x10, r.pick(&[0, 1, 1, 2]));
    for at in [0x18, 0x1c] {
        e.mem.set_u32(path + at, r.pick(&[0xffff_ffff, 0]));
    }
    e.mem.set_u32(path + 0x28, r.pick(&[0, 1]));
    m
}

/// The fast modifiers' slot of each actor value (`011e0618`, a word a value).
const FAST_SLOT_OF: u32 = 0x011e_0618;

/// A modifier list of seed `seed`: up to five items (an actor value byte, a float value; some 0,
/// which ends the walk) in its embedded node and the nodes after it, and for half the seeds the
/// fast modifiers (+0x0c) with the slot table filled for the kinds the Diffs ask (a negative slot
/// reads the word before the slots).
fn modifiers(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0xbb67_ae85_84ca_a73b ^ ((u64::from(seed) << 24) | u64::from(seed)));
    let list = e.mem.alloc(0x10);
    let mut node = list;
    let n = r.pick(&[0, 1, 2, 3, 5]);
    for i in 0..n {
        let item = e.mem.alloc(8);
        e.mem.set_u8(item, r.pick(&[0, 1, 2, 3, 0xff]) as u8);
        e.mem.set_u32(item + 4, r.pick(&FLOATS));
        e.mem.set_u32(node, r.pick(&[item, item, item, 0]));
        if i + 1 < n {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    if r.pick(&[0, 1]) == 1 {
        let slots = e.mem.alloc(0x68 * 4) + 0x10;
        for k in 0..0x64u32 {
            let item = match r.pick(&[0, 1]) {
                0 => 0,
                _ => {
                    let item = e.mem.alloc(8);
                    e.mem.set_u8(item, k as u8);
                    e.mem.set_u32(item + 4, r.pick(&FLOATS));
                    item
                }
            };
            e.mem.set_u32(slots - 4 + 4 * k, item);
        }
        let fast = e.mem.alloc(4);
        e.mem.set_u32(fast, slots);
        e.mem.set_u32(list + 0xc, fast);
        for kind in [0xffff_ffffu32, 0, 1, 2, 3] {
            e.mem.set_u32(
                FAST_SLOT_OF.wrapping_add(kind.wrapping_mul(4)),
                r.pick(&[0, 2, 0x4c, 0x4d, 0x60, 0xffff_ffff]),
            );
        }
    }
    list
}

/// The callees the translations call and the typed bodies do in place: the base form, a
/// setting's value (two getters), the angles, the loaded 3D's node word, the empty sound
/// handle destructor, the actor's process (+0x68) and the path's tests (`ActorMover`'s path
/// test does them in place).
const IN_PLACE: &[u32] = &[
    0x008d_0360,
    0x008d_8800,
    0x008d_8b80,
    0x009e_e020,
    0x0041_81e0,
    0x0040_3e20,
    0x0043_d4d0,
    0x0043_0830,
    0x0055_9450,
    0x0048_3710,
    0x008d_8520,
    0x0076_b610,
    0x006b_05d0,
];

/// The other families' typed callees, by address in these tests.
const BY_ADDRESS: &[u32] = &[
    0x0050_ea10,
    0x0050_ea50,
    0x005f_0c40,
    0x0041_a250,
    0x0041_8900,
    0x008c_71b0,
    0x0085_3130,
    0x0040_1970,
    0x0040_f6e0,
    0x005f_0c80,
];

/// The common part of every test here.
trait Common {
    fn common(self) -> Diff;
    /// Every seed's actor (`this`) and the words after it.
    fn on_actor(self, rest: &'static [u32]) -> Diff;
    /// Every seed's actor alone.
    fn on_this(self) -> Diff;
    /// The first 32 seeds' object of random bytes.
    fn on_bytes(self) -> Diff;
    /// Every seed's process alone.
    fn on_process(self) -> Diff;
    /// The first 64 seeds' mover alone.
    fn on_mover(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
    }
    fn on_actor(self, rest: &'static [u32]) -> Diff {
        self.inputs(&[Input::Of(&SEEDS), Input::Of(rest)])
            .setup(|e, case| {
                let w = world(e, case.word(0));
                vec![w.actor, case.word(1)]
            })
    }
    fn on_process(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).process])
    }
    fn on_mover(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS[..64])])
            .setup(|e, case| vec![mover(e, case.word(0))])
    }
    fn on_this(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS)])
            .setup(|e, case| vec![world(e, case.word(0)).actor])
    }
    fn on_bytes(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS[..32])])
            .setup(|e, case| vec![bytes(e, case.word(0))])
    }
}

/// An object of 0x500 random bytes from the seed's stream.
fn bytes(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x2545_f491_4f6c_dd1d ^ u64::from(seed));
    let o = e.mem.alloc(0x500);
    for at in (0..0x500).step_by(4) {
        let w = r.next();
        e.mem.set_u32(o + at, w);
    }
    o
}

/// The angles `SetLooking` and `SetHeading` get: inside and beyond the bounds, beyond pi, NaNs.
const ANGLES: [u32; 8] = [
    0,
    0x3f80_0000,
    0xbfe0_0000,
    0x4000_0000,
    0x4096_cbe4,
    0xc096_cbe4,
    0x7fc0_0000,
    0x7f80_0001,
];

#[test]
fn movement_location_looking_and_heading() {
    Diff::new(entry!(0x0093_1620, movement::set_location(Ptr<_>, u32)))
        .common()
        .on_actor(&[0x0bad_0c00])
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1d70, movement::looking(Ptr<_>) -> f64))
        .common()
        .on_this()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_1d90, movement::set_looking(Ptr<_>, f32)))
        .common()
        .on_actor(&ANGLES)
        .run()
        .assert_same();
    // The turret behaviour byte (`0087eeb0`) is read in place.
    Diff::new(entry!(0x0093_1b60, movement::set_heading(Ptr<_>, f32)))
        .common()
        .ignore_calls(&[0x0087_eeb0])
        .on_actor(&ANGLES)
        .run()
        .assert_same();
}

#[test]
fn movement_controller_word_and_process_vectors() {
    Diff::new(entry!(
        0x0093_1ed0,
        movement::controller_word(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0x0bad_0000])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(4);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3630,
        movement::first_process_vector(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(12);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_3700,
        movement::second_process_vector(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let output = e.mem.alloc(12);
        vec![w.actor, output]
    })
    .run()
    .assert_same();
}

#[test]
fn movement_target_map_and_pointer_assign() {
    Diff::new(entry!(
        0x009a_4250,
        movement::target_attacker_array(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&[0x0bad_00a1])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    // `this` and the source hold none, the first or the second object (the seed picks).
    Diff::new(entry!(
        0x006e_5cc0,
        movement::ni_pointer_assign(Ptr<_>, Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..32]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        let objects = [0, w.actor, w.process];
        let this = e.mem.alloc(4);
        let source = e.mem.alloc(4);
        e.mem.set_u32(this, objects[case.word(1) as usize]);
        e.mem.set_u32(source, objects[case.word(2) as usize]);
        // Half the seeds: the release puts the next object in the source.
        if case.word(0) % 2 == 0 {
            e.mem.set_u32(ANSWERS + 4 * 0x3e, source);
            e.mem
                .set_u32(ANSWERS + 4 * 0x3d, objects[(case.word(2) as usize + 1) % 3]);
        }
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn movement_getters() {
    Diff::new(entry!(0x005f_36f0, movement::word_at_34(Ptr<_>) -> u32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0093_73f0, movement::byte_at_0(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0097_4d90, movement::byte_at_28(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_a230, movement::anim_action(Ptr<_>) -> i32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_81e0, movement::current_weapon(Ptr<_>) -> u32))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0047_27d0,
        movement::post_animation_actions(Ptr<_>) -> u32
    ))
    .common()
    .on_bytes()
    .run()
    .assert_same();
    Diff::new(entry!(0x0091_5d40, movement::weapon_drawn(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_4920, movement::word_2c_set(Ptr<_>) -> bool))
        .common()
        .inputs(&[Input::Of(&SEEDS[..32]), Input::Flag])
        .setup(|e, case| {
            let o = bytes(e, case.word(0));
            if case.word(1) == 0 {
                e.mem.set_u32(o + 0x2c, 0);
            }
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_4e90,
        movement::flags_clear(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..32]),
        Input::Of(&[0, 1, 0x1000, 0x8000_0000, 0xffff_ffff]),
    ])
    .setup(|e, case| vec![bytes(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_0140,
        movement::set_vis_flags(Ptr<_>, u8, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Of(&[0, 1, 0x100, 0xff]),
        Input::Of(&[0, 1, 0x1000, 0xffff_ffff]),
    ])
    .setup(|e, case| vec![bytes(e, case.word(0)), case.word(1), case.word(2)])
    .run()
    .assert_same();
}

/// How many log entries carry `tag` (word 0 of a call).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// Every branch of `Actor::Move`, `SetLooking`, `SetHeading` and the vectors is taken by some
/// seed of the Diffs' worlds (on the translations).
#[test]
fn movement_bodies_reach_their_branches() {
    // (row, function, its words after `this`, the tag that shows the branch, taken or not)
    let rows: [(&str, u32, &[u32], u32, bool); 6] = [
        ("00931d90: set", 0x0093_1d90, &[0x4096_cbe4], 0x09, true),
        (
            "00931b60: relative",
            0x0093_1b60,
            &[0x4096_cbe4],
            0x0e,
            true,
        ),
        (
            "00931b60: absolute",
            0x0093_1b60,
            &[0x4096_cbe4],
            0x0f,
            true,
        ),
        ("00931b60: knocked, stays", 0x0093_1b60, &[0], 0x0c, false),
        (
            "00933630: the process's object",
            0x0093_3630,
            &[0x0bad_0000],
            0x10,
            true,
        ),
        (
            "00933630: the reference's own",
            0x0093_3630,
            &[0x0bad_0000],
            0x12,
            true,
        ),
    ];
    let mut taken = [0u32; 6];
    let mut missed = [0u32; 6];
    for &seed in &SEEDS {
        for ((row, t), m) in rows.iter().zip(taken.iter_mut()).zip(missed.iter_mut()) {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed);
            let mut words = vec![w.actor];
            words.extend_from_slice(row.2);
            if row.1 == 0x0093_3630 {
                words[1] = e.mem.alloc(12);
            }
            e.call(row.1, &words);
            if count(&e, row.3) > 0 {
                *t += 1;
            } else {
                *m += 1;
            }
        }
    }
    for ((row, t), m) in rows.iter().zip(taken).zip(missed) {
        if row.4 {
            assert!(t > 0, "{}: no seed of {}", row.0, SEEDS.len());
        } else {
            assert!(m > 0, "{}: every seed of {} goes on", row.0, SEEDS.len());
        }
    }
}

#[test]
fn movement_process_slots_and_mover() {
    Diff::new(entry!(
        0x008d_91e0,
        movement::currently_reanimating(Ptr<_>) -> u8
    ))
    .common()
    .on_bytes()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_eeb0, movement::turret_behavior(Ptr<_>) -> u8))
        .common()
        .on_bytes()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8420,
        movement::run_once_procedure_index(Ptr<_>) -> u32
    ))
    .common()
    .ignore_calls(&[0x0084_e3a0])
    .on_bytes()
    .run()
    .assert_same();
    // The slots' known bodies are answered in place.
    Diff::new(entry!(
        0x0091_ec20,
        movement::procedure_index_running(Ptr<_>) -> u32
    ))
    .common()
    .ignore_calls(SLOT_BODIES)
    .on_process()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8b20,
        movement::sit_sleep_state(Ptr<_>) -> u32
    ))
    .common()
    .ignore_calls(SLOT_BODIES)
    .on_process()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x009d_cd40,
        movement::is_pathing_complete(Ptr<_>) -> bool
    ))
    .common()
    .on_mover()
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_cdb0, movement::is_pathing(Ptr<_>) -> bool))
        .common()
        .on_mover()
        .run()
        .assert_same();
}

/// The actor value indexes the creature's values get: plain ones and the flagged one's 0x2d.
const VALUE_INDEXES: [u32; 4] = [0, 0x14, 0x2d, 0x4c];
/// The actor value kinds the modifier lookups get (0xff and 0x1ff are -1 as a byte).
const KINDS: [u32; 6] = [0, 1, 2, 3, 0xff, 0x1ff];
/// The list walk's node steps and the item's value byte and float, done in place.
const LIST_STEPS: &[u32] = &[0x0068_15c0, 0x0072_6070, 0x0093_73f0, 0x006b_9130];

#[test]
fn movement_heading_values_and_modifiers() {
    Diff::new(entry!(0x008b_d7b0, movement::heading(Ptr<_>, u8) -> f32))
        .common()
        .on_actor(&[0, 1, 0x100])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_4a80,
        movement::creature_value_index(Ptr<_>, u32) -> u32
    ))
    .common()
    .on_actor(&VALUE_INDEXES)
    .run()
    .assert_same();
    // `this` is the actor's value owner (+0xa4).
    Diff::new(entry!(
        0x008d_4840,
        movement::creature_actor_value(Ptr<_>, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&VALUE_INDEXES)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_4870,
        movement::creature_actor_value_float(Ptr<_>, u32) -> f64
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&VALUE_INDEXES)])
    .setup(|e, case| {
        let w = world(e, case.word(0));
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_7760,
        movement::modifier_of(Ptr<_>, u8) -> u32
    ))
    .common()
    .ignore_calls(LIST_STEPS)
    .inputs(&[Input::Of(&SEEDS[..64]), Input::Of(&KINDS)])
    .setup(|e, case| vec![modifiers(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_76e0,
        movement::modifier_value(Ptr<_>, u8, Ptr<_>) -> f64
    ))
    .common()
    .ignore_calls(LIST_STEPS)
    .inputs(&[Input::Of(&SEEDS[..64]), Input::Of(&KINDS)])
    .setup(|e, case| {
        let list = modifiers(e, case.word(0));
        let found = e.mem.alloc(4);
        vec![list, case.word(1), found]
    })
    .run()
    .assert_same();
}

/// The branches of the process slots' bodies, the mover's tests and the modifier lookup are taken
/// by the Diffs' worlds (on the translations): each slot answered by its real body and by a
/// stand-in, each way.
#[test]
fn movement_slots_mover_and_modifiers_reach_their_branches() {
    // 0091ec20: (real bodies, the run-once package there) for each of the four pairs.
    let mut running = [[0u32; 2]; 2];
    // 008d8b20: the state one more through the real 004727d0, and through a stand-in.
    let mut bumped = [0u32; 2];
    let mut zero_body = 0u32;
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed);
        let vt = e.mem.u32(w.process);
        let real = e.mem.u32(vt + 0x20c) == RUN_ONCE_PACKAGE;
        let run_once = if real {
            e.mem.u32(w.process + 0xe4) != 0
        } else {
            e.mem.u32(vt + VT_SLOTS + 0x20c) != 0
        };
        let index = e.call(0x0091_ec20, &[w.process]).u32();
        let expected = match (real, run_once) {
            (true, true) => e.mem.u32(w.process + 0xf0),
            (true, false) => e.mem.u32(w.process + 0x10),
            (false, true) => e.mem.u32(vt + VT_SLOTS + 0x21c),
            (false, false) => e.mem.u32(vt + VT_SLOTS + 0x23c),
        };
        assert_eq!(index, expected, "seed {seed}");
        running[usize::from(real)][usize::from(run_once)] += 1;
        let state = u32::from(e.mem.u8(w.process + 0x13d));
        if e.call(0x008d_8b20, &[w.process]).u32() == state + 1 {
            bumped[usize::from(e.mem.u32(vt + 0x618) == POST_ANIMATION_ACTIONS)] += 1;
        }
        if e.mem.u32(vt + 0x618) == ANSWERS_ZERO {
            zero_body += 1;
        }
    }
    for (real, row) in running.iter().enumerate() {
        for (run_once, n) in row.iter().enumerate() {
            assert!(
                *n > 0,
                "0091ec20: real {real}, run-once {run_once}: no seed"
            );
        }
    }
    assert!(bumped[0] > 0 && bumped[1] > 0, "008d8b20: {bumped:?}");
    assert!(zero_body > 0, "008d8b20: no seed holds 00acbb70");
    // The movers: both answers of each test, and a path the path test (`009dc530`) accepts in
    // some.
    let mut answers = [[0u32; 2]; 2];
    let mut accepted = 0u32;
    for &seed in &SEEDS[..64] {
        let mut e = Engine::new_untyped_for_test();
        let m = mover(&mut e, seed);
        let complete = e.call(0x009d_cd40, &[m]).bool();
        let pathing = e.call(0x009d_cdb0, &[m]).bool();
        answers[0][usize::from(complete)] += 1;
        answers[1][usize::from(pathing)] += 1;
        let path = e.mem.u32(m + 0x20);
        if path != 0 && e.call(0x009d_c530, &[path]).bool() {
            accepted += 1;
        }
    }
    assert!(
        answers.iter().all(|a| a[0] > 0 && a[1] > 0) && accepted > 0,
        "009dcd40/009dcdb0: {answers:?}, path accepted {accepted}"
    );
    // The modifier lookup: a fast slot's word, a fast slot past the table (the list walked), an
    // item found in the list, and none.
    let mut fast_hit = 0u32;
    let mut fast_past = 0u32;
    let mut listed = 0u32;
    let mut none = 0u32;
    for &seed in &SEEDS[..64] {
        for &kind in &KINDS {
            let mut e = Engine::new_untyped_for_test();
            let list = modifiers(&mut e, seed);
            let fast = e.mem.u32(list + 0xc) != 0;
            let byte = i32::from((kind & 0xff) as u8 as i8);
            let slot = e
                .mem
                .i32(FAST_SLOT_OF.wrapping_add((byte as u32).wrapping_mul(4)));
            let found = e.call(0x0093_7760, &[list, kind]).u32();
            if fast && slot < 0x4d {
                fast_hit += 1;
            } else if fast && found != 0 {
                fast_past += 1;
            } else if found != 0 {
                listed += 1;
            } else {
                none += 1;
            }
        }
    }
    assert!(
        fast_hit > 0 && fast_past > 0 && listed > 0 && none > 0,
        "00937760: fast {fast_hit}, past the table {fast_past}, listed {listed}, none {none}"
    );
}

/// The real bodies in the actor's and the process's slots (`REAL_BODIES`) are reached in place:
/// `SetHeading` with `008d0360` in slot 0x100 sets the heading without asking the slot; the
/// vectors with `009ee020` in slot 0x5f0 take the process's object without asking; `SetHeading`
/// in states 4, 5, 9 and 10 with `008d8b80` in slot 0x4c8 reads the attack word.
#[test]
fn movement_real_slots_are_reached() {
    let mut reached = [0u32; 3];
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed);
        let (avt, pvt) = (e.mem.u32(w.actor), e.mem.u32(w.process));
        let has_process = e.mem.u32(w.actor + 0x68) != 0;
        e.call(0x0093_1b60, &[w.actor, 0x4096_cbe4]);
        if e.mem.u32(avt + 0x100) == 0x008d_0360
            && count(&e, 0x8000 | 0x100) == 0
            && count(&e, 0x0e) + count(&e, 0x0f) > 0
        {
            reached[0] += 1;
        }
        let state = e.mem.u32(w.actor + 0x1ac);
        if has_process
            && e.mem.u32(pvt + 0x4c8) == 0x008d_8b80
            && e.mem.u32(avt + 0x214) == 0x008d_8800
            && matches!(state, 4 | 5 | 9 | 10)
            && e.mem.u32(w.process + 0x140) == 0
            && count(&e, 0x0c) > 0
            && count(&e, 0x8000 | 0x4c8) == 0
        {
            reached[1] += 1;
        }
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed);
        let pvt = e.mem.u32(w.process);
        let out = e.mem.alloc(12);
        e.call(0x0093_3630, &[w.actor, out]);
        if e.mem.u32(w.actor + 0x68) != 0
            && e.mem.u32(pvt + 0x5f0) == 0x009e_e020
            && count(&e, 0x10) > 0
            && count(&e, 0x8000 | 0x5f0) == 0
        {
            reached[2] += 1;
        }
    }
    for (row, n) in [
        "slot 0x100 in place",
        "slot 0x4c8 in place",
        "slot 0x5f0 in place",
    ]
    .iter()
    .zip(reached)
    {
        assert!(n > 0, "{row}: no seed of {}", SEEDS.len());
    }
}
