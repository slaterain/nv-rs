//! The differential test of what `Actor::Update` asks each frame and the small getters beside it
//! (`engine_typed::ai::actor_steps`) against their translations: the process's cached flags'
//! clear, the one-store setters and getters, the anim action and its tests, `Actor::SetBlock`,
//! `HighProcess::SetActorsAnimation`, the swimming tests, the water's depth and the test against a
//! share of the height, the player's radiation step, combat bytes, dialogue test and actor value
//! with its bonuses, the surfacing package test, a record's count, the actor value test above 0,
//! the modifier list's value and the magic target's and caster's process slots.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word
//! each; its process, actor value owners, mover, modifier list, blocking byte and form flags), its
//! process (a vtable of stand-ins; its cached values, level word and cached height), the player
//! (the actor itself for some seeds), a point, a cell, a record and the globals. Every callee that
//! is not a member is a stand-in that logs its words and answers the seed's word (floats among
//! them NaNs, a signalling NaN included).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::x87::x87_store32;
use engine_typed::ai::{actor_steps, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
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

const PLAYER: u32 = 0x011d_ea3c;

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

fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret_f(f32::from_bits(answer_of(e, TAG)))
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it (as a word and
/// as a float in `ST0`, the caller takes the one it reads).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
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

/// The tags of the stand-ins that answer pointers of the world (set per seed).
const BASE: u32 = 0x01;
const PARENT_CELL: u32 = 0x0b;
/// The block sequence `00491040` answers: `Actor`'s block update (`00894940`, this family's) asks
/// its generic location (+0x44, 0) and so only tells the combat controller.
const SEQUENCE: u32 = 0x07;

/// The stand-ins (tags answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_e000,
        0x011a_3000,
        0x011d_e000,
        0x011f_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_2070, 0x3ff0_0000_0000_0000);
    // The exe's -1.0 (read-only data), which `008bbdb0` stores four times.
    e.mem.set_u32(0x0101_2054, 0xbf80_0000);
    e.mem.set_u32(0x0101_e704, 0x4300_0000);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x4 0x8 0x1c 0x20 0x128 0x1d8 0x1dc 0x1e4 0x218 0x22c 0x234 0x27c 0x280 0x3b8 0x3c8
        0x3e4 0x428 0x49c 0x614 0x75c 0x764 0x76c);
    macro_rules! logged_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged::<$t>); )* };
    }
    logged_at!(
        0x0041_81e0 => 0x01, 0x005f_0bf0 => 0x02, 0x005f_0b50 => 0x03, 0x005f_0c40 => 0x04,
        0x0098_18e0 => 0x06, 0x0049_1040 => 0x07, 0x0067_a480 => 0x09, 0x008d_6f30 => 0x0b,
        0x0077_38c0 => 0x0e, 0x0043_7bf0 => 0x0f, 0x0067_8610 => 0x16,
    );
    macro_rules! logged_float_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, logged_float::<$t>); )* };
    }
    logged_float_at!(
        0x0054_71e0 => 0x0c, 0x0057_b0a0 => 0x0d, 0x0056_7400 => 0x12, 0x0094_c3d0 => 0x14,
    );
    // The package's type (`MOVSX` of its byte +0x20), as the exe's body answers it.
    e.register(0x0041_ca90, |e, a| {
        log_words(e, 0x15, a);
        ret(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    player: u32,
    point: u32,
    cell: u32,
    record: u32,
    controller: u32,
    found: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    let mover = object(e, 0x40);
    let owner = object(e, 0x10);
    let second = object(e, 0x10);
    let player = if seed % 6 == 0 {
        actor
    } else {
        object(e, 0xe00)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor: its process, owners, mover, modifier list, blocking byte and form flags.
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    e.mem.set_u32(actor + 8, r.pick(&[0, 0x800, 0x801]));
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    let vt = e.mem.u32(second);
    e.mem.set_u32(actor + 0xa8, vt);
    e.mem.set_u32(actor + 0x190, mover);
    e.mem.set_u8(actor + 0xf0, r.pick(&[0, 1]) as u8);
    let modifier = e.mem.alloc(8);
    e.mem.set_u8(modifier, r.pick(&[3, 0x10, 0]) as u8);
    e.mem.set_u32(modifier + 4, r.pick(&FLOATS));
    e.mem.set_u32(actor + 0xe0, r.pick(&[modifier, 0]));
    answer(e, actor, 0x1e4, r.pick(&[0x0600_0000, 0x0600_0000, 0]));
    answer(e, actor, 0x218, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x234, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x428, r.pick(&[0, 0x0700_0000]));
    answer(e, owner, 4, r.pick(&FLOATS));
    answer(e, owner, 8, r.pick(&[0, 1, 0x100]));
    answer(e, second, 0x1c, r.pick(&FLOATS));
    answer(e, mover, 8, r.pick(&[0, 7]));
    answer(e, mover, 0x20, r.pick(&[0, 0xc00, 0x8c01, 0xffff_ffff]));
    // The height (`008853a0`): the bounds' corners, the scale, the process's level word and its
    // cached height.
    let corners = e.mem.alloc(0x20);
    for at in (0..0x20).step_by(4) {
        e.mem.set_u32(
            corners + at,
            r.pick(&[0, 0x4120_0000, 0x4300_0000, 0xc120_0000]),
        );
    }
    answer(e, actor, 0x1dc, corners);
    answer(e, actor, 0x1d8, corners + 0x10);
    // The process: its slots, cached values, level word and cached height.
    let package = e.mem.alloc(0x40);
    e.mem
        .set_u8(package + 0x20, r.pick(&[0x1d, 1, 7, 3, 0x1d]) as u8);
    answer(e, process, 0x27c, r.pick(&[package, package, 0]));
    answer(e, process, 0x3e4, r.pick(&[0xffff_ffff, 2, 4, 6, 7, 1, 8]));
    answer(e, process, 0x49c, r.pick(&[0, 0, 1]));
    answer(e, process, 0x128, r.pick(&[player, player, 0x0500_0000]));
    answer(e, process, 0x3b8, r.pick(&[0, 9]));
    answer(e, process, 0x3c8, r.pick(&[0, 11]));
    for slot in [0x75c, 0x764, 0x76c] {
        let value = r.pick(&FLOATS);
        answer(e, process, slot, value);
    }
    let cached = e.mem.alloc(0x50);
    e.mem
        .set_u32(cached + 0x44, r.pick(&[0, 0x3000, 0xffff_ffff, 0x4001]));
    e.mem.set_u32(process + 0x2c, r.pick(&[cached, cached, 0]));
    e.mem.set_u32(process + 0x28, r.pick(&[0, 0, 1]));
    e.mem
        .set_u32(process + 0x42c, r.pick(&[0, 0x4120_0000, 0x7f80_0001]));
    // The player's combat bytes and theft counter.
    e.mem.set_u8(player + 0xdf0, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(player + 0xdf1, r.pick(&[0, 1, 2]) as u8);
    e.mem.set_u32(player + 0x228, r.pick(&[0, 3, 0xffff_ffff]));
    // A point (its z), a cell, a record (its count +0x28), a controller-like block, a found byte.
    let point = e.mem.alloc(0x10);
    e.mem.set_u32(point + 8, r.pick(&FLOATS));
    let cell = e.mem.alloc(0x10);
    let record = e.mem.alloc(0x40);
    e.mem.set_u32(record + 0x28, r.pick(&[0, 5]));
    let controller = e.mem.alloc(0x600);
    e.mem.set_u8(controller + 0x69, 1);
    e.mem.set_u32(controller + 0x6c, 0x1234);
    e.mem.set_u32(controller + 0x548, r.pick(&FLOATS));
    let found = e.mem.alloc(4);
    e.mem.set_u8(found, 0xcc);
    // The stand-ins' answers.
    let base = e.mem.alloc(0x40);
    set_answer(e, BASE, base);
    set_answer(e, 0x02, r.pick(&[0, 1]));
    set_answer(e, 0x03, r.pick(&[0, 1, 1]));
    set_answer(e, 0x04, r.pick(&[0, 0, 1]));
    set_answer(e, 0x09, r.pick(&[0, 1]));
    set_answer(e, PARENT_CELL, r.pick(&[cell, 0]));
    for tag in [0x0c, 0x0d, 0x12, 0x13, 0x14] {
        let value = r.pick(&FLOATS);
        set_answer(e, tag, value);
    }
    set_answer(e, 0x0f, r.pick(&[0, 0, 1]));
    // The process's package (slot 0x22c), which `Actor::GetPackageSetAsPcurrent` (`00881510`, this
    // family's) answers when it is no interrupt package (`00678610` answers 0), and the package's
    // flag 0x10000, which makes `008a6210` (this family's) answer that the actor waits.
    answer(e, process, 0x22c, r.pick(&[package, package, 0]));
    e.mem.set_u32(package + 0x1c, r.pick(&[0, 0, 0x10000]));
    let sequence = e.mem.alloc(0x50);
    set_answer(e, SEQUENCE, sequence);
    World {
        actor,
        process,
        player,
        point,
        cell,
        record,
        controller,
        found,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins, but the AI queries'
/// current package, `009344a0`, which runs as its translation).
const BY_ADDRESS: &[u32] = &[
    0x0056_7400,
    0x0041_81e0,
    0x005f_0c40,
    0x0067_8610,
    0x0093_44a0,
    0x005f_0bf0,
    0x005f_0b50,
    0x0041_ca90,
    0x008d_6f30,
    0x0067_a480,
];

/// The common part of every test here, and the world every Diff runs over.
trait Common {
    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff;
    /// [`Common::on_world`] with the actor's process always there (for the bodies that, as the
    /// exe's, call its slots without a test).
    fn on_world_with_process(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff;
}

impl Common for Diff {
    fn on_world(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .max_calls(4000)
            .stack_bytes(0x40)
            .inputs(&inputs)
            .max_cases(192)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            })
    }

    fn on_world_with_process(
        self,
        extra: &[Input],
        words: fn(&World, &engine_core::typed::diff::Case) -> Vec<u32>,
    ) -> Diff {
        self.on_world(extra, words).setup(move |e, case| {
            let w = world(e, case.word(0));
            e.mem.set_u32(w.actor + 0x68, w.process);
            words(&w, case)
        })
    }
}

const BOOLS: [u32; 3] = [0, 1, 0x100];
const MASKS: [u32; 4] = [0x2000, 0x1000, 0x4000, 0xffff_ffff];
const ZS: [u32; 5] = [0, 0x4120_0000, 0xc2c8_0000, 0x7fc0_0000, 0x7f80_0001];
const SHARES: [u32; 5] = [0x3f00_0000, 0, 0x3f80_0000, 0x7fc0_0000, 0xbf80_0000];

#[test]
fn steps_cached_flags() {
    Diff::new(entry!(
        0x0088_4940,
        actor_steps::clear_process_cached_flags(Ptr<_>, u32)
    ))
    .on_world(&[Input::Of(&MASKS)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4970,
        actor_steps::clear_cached_flags(Ptr<_>, u32)
    ))
    .on_world(&[Input::Of(&MASKS)], |w, case| {
        vec![w.process + 0x10, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn steps_setters() {
    Diff::new(entry!(0x0088_b020, actor_steps::set_global_flag(u8)))
        .on_world(&[Input::Of(&BOOLS)], |_, case| vec![case.word(1)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_b050, actor_steps::set_byte_15d(Ptr<_>, u8)))
        .on_world(&[Input::Of(&BOOLS)], |w, case| {
            vec![w.controller, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_b070,
        actor_steps::set_byte_69(Ptr<_>, Ptr<_>)
    ))
    .on_world(&[Input::Of(&[0, 1])], |w, case| {
        vec![
            w.controller,
            [w.found, w.controller + 0x69][case.word(1) as usize],
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_b110, actor_steps::set_float_560(Ptr<_>, f32)))
        .on_world(&[Input::Of(&FLOATS)], |w, case| {
            vec![w.controller, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_bdb0, actor_steps::reset_floats_178(Ptr<_>)))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn steps_getters() {
    Diff::new(entry!(0x0088_b130, actor_steps::block_570(Ptr<_>) -> u32))
        .on_world(&[], |w, _| vec![w.controller])
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_b0f0, actor_steps::float_548(Ptr<_>) -> f32))
        .on_world(&[], |w, _| vec![w.controller])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ffa0, actor_steps::word_228(Ptr<_>) -> u32))
        .on_world(&[], |w, _| vec![w.player])
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_85e0, actor_steps::word_15c(Ptr<_>) -> u32))
        .on_world(&[], |w, _| vec![w.process])
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_e8f0, actor_steps::byte_125(Ptr<_>) -> u8))
        .on_world(&[], |w, _| vec![w.process])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_6800, actor_steps::count_at_20(Ptr<_>) -> u32))
        .on_world(&[], |w, _| vec![w.record])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_3c50,
        actor_steps::player_in_combat(Ptr<_>, u32) -> u8
    ))
    .on_world(&[Input::Of(&[0, 1])], |w, case| {
        vec![w.player, [0, w.found][case.word(1) as usize]]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4090,
        actor_steps::target_process_slot_3b8(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor + 0x94])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008c_4420,
        actor_steps::caster_process_slot_3c8(Ptr<_>) -> u32
    ))
    .on_world(&[], |w, _| vec![w.actor + 0x88])
    .run()
    .assert_same();
}

#[test]
fn steps_anim_action() {
    Diff::new(entry!(0x008a_7570, actor_steps::anim_action(Ptr<_>) -> i32))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0089_4900,
        actor_steps::is_attacking(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_4d60,
        actor_steps::is_blocking(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0089_4cc0,
        actor_steps::set_block(Ptr<_>, u8) -> bool
    ))
    .on_world_with_process(&[Input::Of(&BOOLS)], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn steps_mover() {
    Diff::new(entry!(
        0x008b_3a80,
        actor_steps::mover_slot_8(Ptr<_>, u32) -> u32
    ))
    .on_world(&[Input::Of(&[0, 3])], |w, case| vec![w.actor, case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_a950,
        actor_steps::set_actors_animation(Ptr<_>, Ptr<_>, i32, u8)
    ))
    .on_world(
        &[Input::Of(&[0xffff_ffff, 0, 0x8000_0101]), Input::Of(&BOOLS)],
        |w, case| vec![w.process, w.actor, case.word(1), case.word(2)],
    )
    .max_cases(384)
    .run()
    .assert_same();
}

#[test]
fn steps_swimming() {
    Diff::new(entry!(
        0x0087_f370,
        actor_steps::base_flag_40(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f350,
        actor_steps::base_flag_10(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_f570, actor_steps::swims_only(Ptr<_>) -> bool))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_f5c0,
        actor_steps::swims_or_value_35(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_f620, actor_steps::walks(Ptr<_>) -> bool))
        .on_world(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn steps_water() {
    Diff::new(entry!(
        0x0088_5560,
        actor_steps::water_depth(Ptr<_>, f32, Ptr<_>) -> f32
    ))
    .on_world(&[Input::Of(&ZS), Input::Of(&[0, 1])], |w, case| {
        vec![w.actor, case.word(1), [0, w.cell][case.word(2) as usize]]
    })
    .max_cases(960)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5520,
        actor_steps::is_under_water(Ptr<_>, Ptr<_>, Ptr<_>, f32) -> bool
    ))
    .on_world(&[Input::Of(&SHARES), Input::Of(&[0, 1])], |w, case| {
        vec![
            w.actor,
            w.point,
            [0, w.cell][case.word(2) as usize],
            case.word(1),
        ]
    })
    .max_cases(960)
    .run()
    .assert_same();
}

#[test]
fn steps_player() {
    Diff::new(entry!(0x0096_8730, actor_steps::radiation_step(Ptr<_>)))
        .on_world_with_process(&[], |w, _| vec![w.actor])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0095_49a0,
        actor_steps::would_talk_to_player(Ptr<_>, Ptr<_>) -> bool
    ))
    .on_world_with_process(&[], |w, _| vec![w.player, w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0093_acb0,
        actor_steps::value_with_bonuses(Ptr<_>, u32) -> f32
    ))
    .on_world(&[Input::Of(&[0x27, 0x0c])], |w, case| {
        vec![w.actor + 0xa4, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn steps_values() {
    Diff::new(entry!(
        0x008a_7a40,
        actor_steps::package_is_1d(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_e4f0,
        actor_steps::value_above_zero(Ptr<_>) -> bool
    ))
    .on_world(&[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0660,
        actor_steps::modifier_value(Ptr<_>, u8, u32) -> f32
    ))
    // The list walk's node steps and the item's value, done in place by the typed version.
    .ignore_calls(&[0x0068_15c0, 0x0072_6070, 0x0093_73f0, 0x006b_9130])
    .on_world(&[Input::Of(&[3, 0x10, 0x103])], |w, case| {
        vec![w.actor, case.word(1), w.found]
    })
    .run()
    .assert_same();
}

/// Every branch the bodies take is reached by some seed: one engine a call of a seed, running the
/// translations, and the log of that call (or the world's words after it).
#[test]
fn steps_branches_are_reached() {
    // (name, function, kind, the tag the branch alone logs)
    let rows: &[(&str, u32, u32, u32)] = &[
        ("00894cc0: the combat controller told", 0x0089_4cc0, 0, 0x06),
        ("00894cc0: the player's block", 0x0089_4cc0, 0, 0x07),
        (
            "00894cc0: the process's slot 0x614",
            0x0089_4cc0,
            0,
            0x8000 | 0x614,
        ),
        ("008da950: the package's flag", 0x008d_a950, 1, 0x09),
        ("008da950: the mover's slot 4", 0x008d_a950, 1, 0x8000 | 0x4),
        ("0087f570: the flag 0x20 asked", 0x0087_f570, 2, 0x04),
        ("0087f5c0: the owner's slot 8", 0x0087_f5c0, 2, 0x8000 | 0x8),
        ("0087f620: the flag 0x20 asked", 0x0087_f620, 2, 0x04),
        ("00885560: the cell's water", 0x0088_5560, 3, 0x0c),
        ("00885560: the actor's water", 0x0088_5560, 3, 0x0d),
        ("00885560: the height worked out", 0x0088_5560, 3, 0x12),
        ("009549a0: the package set as current", 0x0095_49a0, 4, 0x16),
        (
            "009549a0: the process's target",
            0x0095_49a0,
            4,
            0x8000 | 0x128,
        ),
        ("009549a0: the last test", 0x0095_49a0, 4, 0x8000 | 0x280),
        ("008be4f0: the process's value", 0x008b_e4f0, 2, 0x13),
        (
            "008be4f0: the owner's slot 0x1c",
            0x008b_e4f0,
            2,
            0x8000 | 0x1c,
        ),
        ("008a7a40: the package's type", 0x008a_7a40, 2, 0x15),
        (
            "008a7570: the process's slot 0x3e4",
            0x008a_7570,
            2,
            0x8000 | 0x3e4,
        ),
    ];
    let mut calls: Vec<(u32, u32)> = rows.iter().map(|row| (row.1, row.2)).collect();
    calls.sort_unstable();
    calls.dedup();
    let mut taken = vec![0u32; rows.len()];
    // Results each function gives for some seed: (function, kind, answer).
    let mut answers: Vec<(u32, u32, u32)> = Vec::new();
    for seed in SEEDS {
        for &(function, kind) in &calls {
            for variant in 0..2u32 {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed);
                // The process's paralysis (this family's, so no Diff may double it) logs here.
                e.register(0x008b_e5a0, logged_float::<0x13>);
                // The bodies that call the process's slots untested need it (as the exe's do).
                e.mem.set_u32(w.actor + 0x68, w.process);
                let words = match kind {
                    0 => vec![w.actor, variant],
                    1 => vec![w.process, w.actor, [0xffff_ffff, 0][variant as usize], 1],
                    3 => vec![w.actor, [0xc2c8_0000, 0][variant as usize], w.cell],
                    4 => vec![w.player, w.actor],
                    _ => vec![w.actor],
                };
                let result = e.call(function, &words);
                let word = if kind == 3 {
                    x87_store32(result.st0)
                } else {
                    result.eax & 0xff
                };
                answers.push((function, kind, word));
                for (row, t) in rows.iter().zip(taken.iter_mut()) {
                    if (row.1, row.2) == (function, kind) {
                        *t += u32::from(count(&e, row.3) > 0);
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
    let gives = |function: u32, kind: u32, word: u32| {
        answers
            .iter()
            .any(|a| (a.0, a.1, a.2) == (function, kind, word))
    };
    for (name, function, kind, word) in [
        ("0087f570: swims only", 0x0087_f570, 2, 1),
        ("0087f620: does not walk", 0x0087_f620, 2, 0),
        ("009549a0: would talk", 0x0095_49a0, 4, 1),
        ("008be4f0: above 0", 0x008b_e4f0, 2, 1),
        ("008a7a40: the surfacing package", 0x008a_7a40, 2, 1),
        ("00885560: the depth cut to 1", 0x0088_5560, 3, 0x3f80_0000),
        ("00894cc0: no animation", 0x0089_4cc0, 0, 0),
    ] {
        if !gives(function, kind, word) {
            missed.push(name);
        }
    }
    assert!(missed.is_empty(), "branches no seed reaches: {missed:?}");
}
