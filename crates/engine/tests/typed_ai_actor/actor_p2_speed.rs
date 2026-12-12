//! Batch ai-004, the actor's speeds and cached values (`engine_typed::ai::actor_p2_speed`) against
//! their translations: the jump and swim tests, the cached walk and run speeds with the process's
//! stores and fetches, the bounds' radius, width, length and forward length, the sneak height, the
//! follow speed and move mode, the reference's form test, the speed formulas' callers and the
//! package's location.
//!
//! The world of a seed (its bits pick each branch): an actor (a vtable of stand-in slots that
//! answer the actor's word for them, as `EAX` and as a float in `ST0`; the bounds' slots copy the
//! corners), its cached values owner, process (cached values and their flags, the process's slots),
//! combat controller, mover, a follow target and a reference with its form. Every callee outside
//! the families named is a stand-in answering the seed's word; the floats are small dyadic values,
//! so every product and quotient is exact at both precisions. The tests that stand in a callee of
//! the sibling AI claims (`00930640`, `008b3ab0`, `008be940`, `00881650`, `008a0b10`, `00884750`,
//! `008a0c60`) leave the AI family unnamed and list its typed callees by address.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_p2_speed, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;

/// The exe's constants and settings the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const SETTINGS: [(u32, f32); 5] = [
    (0x011c_d744, 2.0),
    (0x011c_d9b4, 1.5),
    (0x011c_d5f0, 0.5),
    (0x011c_df9c, 0.25),
    (0x011c_d354, 0.5),
];

/// The other families' typed callees, stand-ins here.
const OTHERS: &[u32] = &[
    0x005f_2420,
    0x0041_ca90,
    0x0047_c850,
    0x0041_81e0,
    0x005f_0b50,
    0x0067_a560,
    0x0040_4010,
    0x0040_ebd0,
    0x0049_97b0,
    0x0055_b980,
    0x0093_44a0,
    0x008d_6f30,
    0x0042_5fd0,
    0x0040_3e20,
    0x0053_30e0,
    0x0041_8520,
    0x005f_0ba0,
];

/// The AI family's typed callees of the tests that leave it unnamed.
const AI_BY_ADDRESS: &[u32] = &[
    0x0088_53a0,
    0x0088_46e0,
    0x0093_0640,
    0x008b_3ab0,
    0x008b_e940,
    0x0088_1650,
    0x008a_0b10,
    0x0088_4750,
    0x008a_0c60,
];

fn bits(value: f32) -> u32 {
    value.to_bits()
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn ret_word(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// Answers the tag's word, as a word and as a float.
fn answer<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret_word(answer_of(e, TAG))
}

/// A slot's stand-in: the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret_word(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A bounds slot's stand-in: the corner the object's word points at, copied into the buffer.
fn corner<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let from = e.mem.u32(vt + VT_SLOTS + SLOT);
    for at in [0, 4, 8] {
        let word = e.mem.u32(from + at);
        e.mem.set_u32(a[1] + at, word);
    }
    ret_word(a[1])
}

/// A word of the object (`a[0]`) at `AT`.
fn field<const AT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret_word(e.mem.u32(a[0] + AT))
}

fn float_of(word: u32) -> f32 {
    f32::from_bits(word)
}

fn map_page(e: &mut Engine, page: u32) {
    if !e.mem.is_mapped(page) {
        e.map(page, 0x1000);
    }
}

/// The stand-ins every world has, the exe's pages and constants.
fn stand_ins(e: &mut Engine) {
    for page in [
        ANSWERS,
        0x0101_1000,
        0x0101_2000,
        0x0101_e000,
        0x0102_1000,
        0x0108_4000,
        0x011c_d000,
        0x011d_e000,
    ] {
        map_page(e, page);
    }
    e.mem.set_u64(0x0101_1588, 0.5f64.to_bits());
    e.mem.set_u64(0x0108_4830, f64::from(0.57f32).to_bits());
    e.mem.set_u64(0x0102_1798, 1.25f64.to_bits());
    e.mem.set_u32(0x0101_e340, bits(32.0));
    for (setting, value) in SETTINGS {
        e.mem.set_u32(setting + 4, bits(value));
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x20 0x38 0x3c 0x100 0x148 0x1e4 0x218 0x22c 0x27c 0x28c 0x358 0x428 0x454 0x458 0x45c);
    e.register(VT_FN + 0x1dc, corner::<0x1dc>);
    e.register(VT_FN + 0x1d8, corner::<0x1d8>);
    macro_rules! answering {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, answer::<$t>); )* };
    }
    answering!(
        0x0049_1040 => 0x01, 0x0048_f7f0 => 0x02, 0x005f_4d60 => 0x03, 0x005f_2420 => 0x04,
        0x005c_0880 => 0x05, 0x0083_8780 => 0x06, 0x0098_1990 => 0x07, 0x0047_c850 => 0x08,
        0x0041_81e0 => 0x09, 0x005f_0b50 => 0x0a, 0x005f_0ba0 => 0x0b, 0x0067_a560 => 0x0c,
        0x0093_44a0 => 0x0d, 0x0042_5fd0 => 0x0e, 0x0064_3f20 => 0x0f, 0x0064_3f90 => 0x10,
        0x0064_3f70 => 0x11, 0x0064_3fd0 => 0x12, 0x0053_30e0 => 0x13, 0x0057_23b0 => 0x14,
        0x0040_1170 => 0x15, 0x0049_97b0 => 0x16, 0x005d_43c0 => 0x17, 0x0041_8520 => 0x18,
        0x004c_8c10 => 0x19, 0x0044_59e0 => 0x1a, 0x0064_7d10 => 0x1b, 0x0064_7f00 => 0x1c,
        0x0064_7f50 => 0x1d, 0x0064_7f90 => 0x1e, 0x0064_7fd0 => 0x1f, 0x005e_58f0 => 0x20,
    );
    e.register(0x0041_ca90, |e, a| {
        ret_word(e.mem.u8(a[0] + 0x20) as i8 as i32 as u32)
    });
    e.register(0x0040_3e20, |_, a| ret_word(a[0] + 4));
    e.register(0x0040_4010, |_, a| {
        let (first, second) = (float_of(a[0]), float_of(a[1]));
        ret_word(if second < first { a[0] } else { a[1] })
    });
    e.register(0x0040_ebd0, |_, a| {
        let (first, second) = (float_of(a[0]), float_of(a[1]));
        ret_word(if second > first { a[0] } else { a[1] })
    });
    e.register(0x0056_7400, field::<0x64>);
    e.register(0x0057_5d70, field::<0x48>);
    e.register(0x008d_6f30, field::<0x40>);
    e.register(0x0055_b980, field::<0x2c>);
}

/// The stand-ins of the sibling AI claims' callees, only where the AI family is not named.
fn sibling_stand_ins(e: &mut Engine) {
    macro_rules! answering {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, answer::<$t>); )* };
    }
    answering!(
        0x0093_0640 => 0x30, 0x008b_3ab0 => 0x31, 0x008b_e940 => 0x32, 0x0088_1650 => 0x33,
        0x008a_0b10 => 0x34, 0x0088_4750 => 0x35, 0x008a_0c60 => 0x36,
    );
}

/// An object of `size` bytes with its own vtable of stand-in slots.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn set_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// A corner of three floats.
fn corner_at(e: &mut Engine, xyz: [f32; 3]) -> u32 {
    let at = e.mem.alloc(12);
    for (i, value) in (0u32..).zip(xyz) {
        e.mem.set_u32(at + 4 * i, bits(value));
    }
    at
}

/// `from[n]`, `n` the seed's bits from `shift` (as many as `from` needs; past its end, its last).
fn pick(seed: u32, shift: u32, from: &[u32]) -> u32 {
    let mask = from.len().next_power_of_two() as u32 - 1;
    from[(((seed >> shift) & mask) as usize).min(from.len() - 1)]
}

fn bit(seed: u32, n: u32) -> bool {
    seed >> n & 1 != 0
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    owner: u32,
    process: u32,
    controller: u32,
    reference: u32,
    form: u32,
    speed: u32,
}

impl World {
    fn new(e: &mut Engine, seed: u32, siblings: bool) -> World {
        stand_ins(e);
        if siblings {
            sibling_stand_ins(e);
        }
        let actor = object(e, 0x200);
        let owner = object(e, 0x10);
        let process = object(e, 0x100);
        let controller = e.mem.alloc(0x100);
        let mover = object(e, 0x10);
        let target_mover = object(e, 0x10);
        let target = object(e, 0x200);
        // The actor: its process, in-water byte, cached values owner (+0xa8), mover, cell, world
        // space and scale.
        e.mem
            .set_u32(actor + 0x68, if bit(seed, 0) { 0 } else { process });
        e.mem.set_u8(actor + 0x14c, u8::from(bit(seed, 3)));
        let vt = e.mem.u32(owner);
        e.mem.set_u32(actor + 0xa8, vt);
        e.mem.set_u32(actor + 0x190, mover);
        e.mem.set_u32(actor + 0x40, 0x0700_0000);
        e.mem.set_u32(actor + 0x48, 0x0710_0000);
        e.mem.set_u32(actor + 0x64, bits(1.0));
        set_slot(e, owner, 0x38, bits(12.0));
        set_slot(e, owner, 0x3c, bits(48.0));
        set_slot(e, actor, 0x1e4, if bit(seed, 11) { 0x0600_0000 } else { 0 });
        set_slot(e, actor, 0x428, if bit(seed, 4) { controller } else { 0 });
        set_slot(e, actor, 0x218, pick(seed, 5, &[0, 1, 0x100, 0x102]));
        set_slot(e, actor, 0x358, pick(seed, 7, &[0, 1, 0x100, 2]));
        set_slot(e, actor, 0x100, 1);
        set_slot(e, actor, 0x458, bits(10.0));
        set_slot(e, actor, 0x45c, bits(40.0));
        let (upper, lower) = if bit(seed, 30) {
            ([8.0, 4.0, 50.0], [0.0, 0.0, 0.0])
        } else {
            ([40.0, 24.0, 100.0], [-8.0, -8.0, 4.0])
        };
        let upper = corner_at(e, upper);
        let lower = corner_at(e, lower);
        set_slot(e, actor, 0x1dc, upper);
        set_slot(e, actor, 0x1d8, lower);
        e.mem.set_u32(controller + 0xd8, bits(0.5));
        e.mem.set_u32(controller + 0xdc, bits(1.5));
        // The process: its cached values and their flags, its object, package and item.
        let cached = e.mem.alloc(0x50);
        e.mem.set_u32(cached + 0x38, bits(6.0));
        e.mem.set_u32(cached + 0x3c, 0x7fc0_0001);
        e.mem.set_u32(
            cached + 0x44,
            if bit(seed, 2) {
                0xffff_ffff
            } else {
                0x0000_4000
            },
        );
        e.mem
            .set_u32(process + 0x2c, if bit(seed, 1) { 0 } else { cached });
        e.mem.set_u32(process + 0x28, 1);
        let package = e.mem.alloc(0x40);
        e.mem
            .set_u8(package + 0x20, pick(seed, 9, &[0, 0x12, 0x15, 3]) as u8);
        e.mem.set_u32(package + 0x2c, 0x0720_0000);
        set_slot(
            e,
            process,
            0x22c,
            if pick(seed, 9, &[0, 1, 1, 1]) == 0 {
                0
            } else {
                package
            },
        );
        set_slot(e, process, 0x27c, if bit(seed, 9) { package } else { 0 });
        set_slot(
            e,
            process,
            0x28c,
            if bit(seed, 16) { 0x0730_0000 } else { 0 },
        );
        set_slot(e, process, 0x454, pick(seed, 23, &[0, 1, 0x100, 0]));
        let item = e.mem.alloc(0x10);
        e.mem.set_u32(item + 8, 0x0740_0000);
        set_slot(e, process, 0x148, if bit(seed, 24) { item } else { 0 });
        let armor = e.mem.alloc(0x10);
        e.mem.set_u32(armor + 8, 0x0750_0000);
        // The movers' flags and the follow target.
        set_slot(e, mover, 0x20, pick(seed, 18, &[0x20f, 0, 0x400, 0x200]));
        set_slot(
            e,
            target_mover,
            0x20,
            pick(seed, 20, &[0, 0x400, 0x200, 0x0f]),
        );
        e.mem.set_u32(target + 0x190, target_mover);
        e.mem.set_u32(
            target + 0x40,
            if bit(seed, 22) {
                0x0700_0000
            } else {
                0x0700_0100
            },
        );
        e.mem.set_u32(
            target + 0x48,
            if bit(seed, 25) {
                0x0710_0000
            } else {
                0x0710_0100
            },
        );
        e.mem.set_u32(target + 0x64, bits(2.0));
        set_slot(e, target, 0x100, 1);
        let other = object(e, 0x200);
        let follow = pick(seed, 27, &[target, 0, other, actor]);
        e.mem
            .set_u32(PLAYER, if bit(seed, 26) { target } else { 0 });
        let speed = e.mem.alloc(4);
        e.mem
            .set_u32(speed, if bit(seed, 29) { bits(20.0) } else { bits(4.0) });
        // The reference and its form.
        let form = e.mem.alloc(0x10);
        e.mem.set_u32(
            form + 8,
            if bit(seed, 31) {
                0x2000_0000
            } else {
                0x0000_0040
            },
        );
        let reference = e.mem.alloc(0x40);
        e.mem.set_u32(reference + 0x20, form);
        // The stand-ins' answers.
        set_answer(e, 0x01, if bit(seed, 12) { 0x0600_0100 } else { 0 });
        set_answer(e, 0x02, 0x0600_0200);
        set_answer(e, 0x03, u32::from(bit(seed, 13)));
        set_answer(e, 0x04, pick(seed, 14, &[0xe3, 0xe5, 0xf2, 0xe4]));
        set_answer(e, 0x05, if bit(seed, 17) { 2 } else { 0x102 });
        set_answer(e, 0x07, u32::from(bit(seed, 19)));
        set_answer(e, 0x08, u32::from(bit(seed, 20)));
        set_answer(e, 0x09, 0x0760_0000);
        set_answer(e, 0x0a, pick(seed, 21, &[0, 1]));
        set_answer(e, 0x0b, u32::from(bit(seed, 18)));
        set_answer(e, 0x0c, pick(seed, 22, &[0x100, 1]));
        set_answer(e, 0x0d, package);
        set_answer(e, 0x0e, u32::from(bit(seed, 21)));
        set_answer(e, 0x0f, bits(10.0));
        set_answer(e, 0x10, bits(50.0));
        set_answer(e, 0x11, bits(30.0));
        set_answer(e, 0x12, bits(90.0));
        set_answer(
            e,
            0x14,
            pick(seed, 12, &[bits(5.0), bits(70.0), bits(100.0), bits(40.0)]),
        );
        set_answer(e, 0x15, pick(seed, 14, &[0x15, 0x27, 0x30, 0x2a]));
        set_answer(e, 0x16, u32::from(bit(seed, 26)));
        set_answer(e, 0x17, 0x0770_0000);
        set_answer(e, 0x18, if bit(seed, 25) { 0x0780_0000 } else { 0 });
        set_answer(e, 0x19, if bit(seed, 28) { armor } else { 0 });
        for tag in 0x1b..=0x1f {
            set_answer(e, tag, bits(8.0 + tag as f32));
        }
        set_answer(e, 0x30, pick(seed, 12, &[0, 1, 0x100]));
        set_answer(e, 0x32, bits(64.0));
        set_answer(e, 0x33, follow);
        set_answer(
            e,
            0x34,
            if bit(seed, 29) {
                bits(10.0)
            } else {
                bits(40.0)
            },
        );
        set_answer(e, 0x35, u32::from(bit(seed, 31)));
        set_answer(e, 0x36, bits(3.0));
        World {
            actor,
            owner: actor + 0xa8,
            process,
            controller,
            reference,
            form,
            speed,
        }
    }
}

trait Speed {
    /// One Diff over `seeds`' worlds with the AI family named: `words` gives the call's words.
    fn in_ai(
        self,
        seeds: &'static [u32],
        extra: &[Input],
        words: fn(&World, &Case) -> Vec<u32>,
    ) -> Diff;
    /// The same with the sibling claims' callees stood in and the AI family unnamed.
    fn beside_ai(
        self,
        seeds: &'static [u32],
        extra: &[Input],
        words: fn(&World, &Case) -> Vec<u32>,
    ) -> Diff;
}

fn on_world(
    diff: Diff,
    seeds: &'static [u32],
    extra: &[Input],
    siblings: bool,
    words: fn(&World, &Case) -> Vec<u32>,
) -> Diff {
    let mut inputs = vec![Input::Of(seeds)];
    inputs.extend_from_slice(extra);
    diff.family(&leaf::LEAVES)
        .goes_by_address(OTHERS)
        .inputs(&inputs)
        .max_cases(64)
        .setup(move |e, case| {
            let w = World::new(e, case.word(0), siblings);
            words(&w, case)
        })
}

impl Speed for Diff {
    fn in_ai(
        self,
        seeds: &'static [u32],
        extra: &[Input],
        words: fn(&World, &Case) -> Vec<u32>,
    ) -> Diff {
        on_world(self.family(&AI), seeds, extra, false, words)
    }

    fn beside_ai(
        self,
        seeds: &'static [u32],
        extra: &[Input],
        words: fn(&World, &Case) -> Vec<u32>,
    ) -> Diff {
        on_world(
            self.goes_by_address(AI_BY_ADDRESS),
            seeds,
            extra,
            true,
            words,
        )
    }
}

/// Seeds for the jump and swim tests: the animation's entry, test and kind, the controller's
/// state, the in-water byte, the process's object type, the combat controller and its answers,
/// the creature byte.
const JUMP_SEEDS: &[u32] = &[
    0x0001_0000,
    0x0003_0000,
    0x0000_1800,
    0x0000_3800,
    0x0000_5800,
    0x0000_9800,
    0x0000_d800,
    0x0000_0008,
    0x0000_0200,
    0x0020_0400,
    0x0008_0210,
    0x0010_0410,
    0x0018_0210,
    0x0034_0410,
    0x0000_0020,
    0x0000_0620,
    0x0040_0620,
    0x0000_0040,
    0x0000_0021,
];

#[test]
fn actor_p2_speed_jump_and_swim() {
    Diff::new(entry!(
        0x0088_49c0,
        actor_p2_speed::anim_kind_or_controller_state_2(Ptr<_>) -> bool
    ))
    .in_ai(JUMP_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4ae0,
        actor_p2_speed::process_object_type_12_or_15(Ptr<_>) -> bool
    ))
    .in_ai(&[0, 0x200, 0x400, 0x600, 1], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4b50,
        actor_p2_speed::is_allowed_to_swim(Ptr<_>) -> bool
    ))
    .in_ai(JUMP_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}

#[test]
fn actor_p2_speed_jump_test_and_stop() {
    Diff::new(entry!(
        0x0088_4aa0,
        actor_p2_speed::play_jump_on_test(Ptr<_>) -> u32
    ))
    .beside_ai(&[0, 0x1000, 0x2000], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_4c60, actor_p2_speed::stop_moving(Ptr<_>)))
        .beside_ai(&[0], &[], |w, _| vec![w.actor])
        .run()
        .assert_same();
}

/// Seeds for the cached values: no process, no cached values, their flags clear or set.
const CACHED_SEEDS: &[u32] = &[0, 1, 2, 4, 0x4000_0000, 0x4000_0004];
/// Floats stored: ordinary ones and a signalling NaN.
const STORED: &[u32] = &[0x4120_0000, 0x7f80_0001];

#[test]
fn actor_p2_speed_cached_speeds() {
    Diff::new(entry!(
        0x0088_4c80,
        actor_p2_speed::calculate_cached_walk_speed(Ptr<_>) -> f32
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4d20,
        actor_p2_speed::calculate_cached_run_speed(Ptr<_>) -> f32
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4ce0,
        actor_p2_speed::cache_walk_speed(Ptr<_>, f32)
    ))
    .in_ai(CACHED_SEEDS, &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4d80,
        actor_p2_speed::cache_run_speed(Ptr<_>, f32)
    ))
    .in_ai(CACHED_SEEDS, &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4dc0,
        actor_p2_speed::walk_speed(Ptr<_>) -> f64
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4eb0,
        actor_p2_speed::run_speed(Ptr<_>) -> f64
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4e30,
        actor_p2_speed::process_walk_speed(Ptr<_>, Ptr<_>) -> f32
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.process, w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4f20,
        actor_p2_speed::process_run_speed(Ptr<_>, Ptr<_>) -> f32
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.process, w.owner])
    .run()
    .assert_same();
}

#[test]
fn actor_p2_speed_set_and_clear_speeds() {
    Diff::new(entry!(
        0x0088_4f80,
        actor_p2_speed::clear_cached_speeds(Ptr<_>)
    ))
    .in_ai(CACHED_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4fc0,
        actor_p2_speed::set_walk_speed(Ptr<_>, f32)
    ))
    .in_ai(CACHED_SEEDS, &[Input::Of(STORED)], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_4ff0,
        actor_p2_speed::set_run_speed(Ptr<_>, f32)
    ))
    .in_ai(CACHED_SEEDS, &[Input::Of(STORED)], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

/// Seeds for the bounds: the cached values as [`CACHED_SEEDS`], the small bounds (bit 30).
const BOUNDS_SEEDS: &[u32] = &[0, 1, 2, 0x4000_0000, 0x4000_0002];

#[test]
fn actor_p2_speed_cached_extents() {
    Diff::new(entry!(
        0x0088_5020,
        actor_p2_speed::calculate_cached_radius(Ptr<_>) -> f32
    ))
    .in_ai(BOUNDS_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5140,
        actor_p2_speed::calculate_cached_width(Ptr<_>) -> f32
    ))
    .in_ai(BOUNDS_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5210,
        actor_p2_speed::calculate_cached_length(Ptr<_>) -> f32
    ))
    .in_ai(BOUNDS_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_52e0,
        actor_p2_speed::calculate_cached_forward_length(Ptr<_>) -> f32
    ))
    .in_ai(BOUNDS_SEEDS, &[], |w, _| vec![w.owner])
    .run()
    .assert_same();
}

#[test]
fn actor_p2_speed_cache_extents() {
    Diff::new(entry!(
        0x0088_5110,
        actor_p2_speed::cache_radius(Ptr<_>, f32)
    ))
    .in_ai(&[0, 2], &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_51e0,
        actor_p2_speed::cache_width(Ptr<_>, f32)
    ))
    .in_ai(&[0, 2], &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_52b0,
        actor_p2_speed::cache_length(Ptr<_>, f32)
    ))
    .in_ai(&[0, 2], &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5360,
        actor_p2_speed::cache_forward_length(Ptr<_>, f32)
    ))
    .in_ai(&[0, 2], &[Input::Of(STORED)], |w, case| {
        vec![w.process, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p2_speed_sneak_height_and_follow() {
    Diff::new(entry!(
        0x0088_54d0,
        actor_p2_speed::sneak_height(Ptr<_>, bool) -> f32
    ))
    .beside_ai(
        &[0, 1, 0x4000_0000],
        &[Input::Of(&[0, 1, 0x100])],
        |w, case| vec![w.actor, case.word(1)],
    )
    .run()
    .assert_same();
    // The target (bits 27-28: another actor, none, not an actor, the actor itself), its cell and
    // world space (bits 22, 25), the interior answer (bit 21), the actor's mover flags (bits
    // 18-19) and the speed's value (bit 29). The targets in the actor's area meet each of the
    // distances (under the near radius, under the middle, under the match speed's, past it); the
    // others return before the radii, so one distance does, beside a signalling NaN follow
    // distance on a target in the area.
    Diff::new(entry!(
        0x0088_55f0,
        actor_p2_speed::adjust_speed_for_following(Ptr<_>, Ptr<_>, f32, f32)
    ))
    .beside_ai(
        &[
            0x0240_0000,
            0x2240_0000,
            0x0204_0000,
            0x2208_0000,
            0x020c_0000,
            0x0060_0000,
        ],
        &[
            Input::Of(&[0x40a0_0000, 0x41f0_0000, 0x428c_0000, 0x42c8_0000]),
            Input::Of(&[0x4120_0000]),
        ],
        |w, case| vec![w.actor, w.speed, case.word(2), case.word(1)],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_55f0,
        actor_p2_speed::adjust_speed_for_following(Ptr<_>, Ptr<_>, f32, f32)
    ))
    .beside_ai(
        &[
            0x0240_0000,
            0x0020_0000,
            0x0000_0000,
            0x0800_0000,
            0x1000_0000,
            0x1800_0000,
        ],
        &[
            Input::Of(&[0x41f0_0000]),
            Input::Of(&[0x4120_0000, 0x7f80_0001]),
        ],
        |w, case| vec![w.actor, w.speed, case.word(2), case.word(1)],
    )
    .run()
    .assert_same();
    // The distance (bits 12-13), the target's mover flags (bits 20-21), the player (bit 26), the
    // follow mode's test (bit 31) and the target as above, against each mode; the follow distance
    // only goes to the radii, so its signalling NaN needs one case.
    Diff::new(entry!(
        0x0088_58c0,
        actor_p2_speed::modify_move_mode_for_follow(Ptr<_>, u32, f32, u32) -> u32
    ))
    .beside_ai(
        &[
            0x0000_0000,
            0x8000_1000,
            0x8010_1000,
            0x8020_1000,
            0x8000_2000,
            0x8400_1000,
            0x0030_0000,
            0x0800_0000,
        ],
        &[Input::Of(&[0x100, 0xa00, 0x300]), Input::Of(&[0x4120_0000])],
        |w, case| vec![w.actor, case.word(1), case.word(2), 0x1234_5678],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_58c0,
        actor_p2_speed::modify_move_mode_for_follow(Ptr<_>, u32, f32, u32) -> u32
    ))
    .beside_ai(
        &[0x8000_1000],
        &[Input::Of(&[0x100]), Input::Of(&[0x7f80_0001])],
        |w, case| vec![w.actor, case.word(1), case.word(2), 0x1234_5678],
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p2_speed_reference_form() {
    Diff::new(entry!(
        0x0088_59e0,
        actor_p2_speed::may_use_reference(Ptr<_>, Ptr<_>) -> bool
    ))
    .in_ai(
        &[0, 0x4000, 0x8000, 0xc000, 0x8000_0000, 0x8000_4000],
        &[],
        |w, _| vec![0x0011_2233, w.reference],
    )
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5a30,
        actor_p2_speed::form_flag_20000000(Ptr<_>) -> bool
    ))
    .in_ai(&[0, 0x8000_0000], &[], |w, _| vec![w.form])
    .run()
    .assert_same();
}

/// Seeds for the speed formulas: the process, its slot 0x454 and item, the armor (bits 25, 28), the
/// slots 0x218 and 0x358, whether the actor walks, the combat controller.
const FORMULA_SEEDS: &[u32] = &[
    0x0000_0000,
    0x0000_0001,
    0x1280_0000,
    0x1300_0010,
    0x0480_0030,
    0x0000_0150,
    0x1200_01f0,
    0x0100_0010,
];

#[test]
fn actor_p2_speed_speed_formulas() {
    Diff::new(entry!(
        0x0088_5a50,
        actor_p2_speed::calculate_walk_speed(Ptr<_>) -> f32
    ))
    .in_ai(FORMULA_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5bf0,
        actor_p2_speed::calculate_run_speed(Ptr<_>) -> f32
    ))
    .in_ai(FORMULA_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5d90,
        actor_p2_speed::speed_647f50(Ptr<_>) -> f32
    ))
    .in_ai(FORMULA_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_5ed0,
        actor_p2_speed::speed_647f90(Ptr<_>) -> f32
    ))
    .in_ai(FORMULA_SEEDS, &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_5bd0, actor_p2_speed::float_d8(Ptr<_>) -> f32))
        .in_ai(&[0], &[], |w, _| vec![w.controller])
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_5d70, actor_p2_speed::float_dc(Ptr<_>) -> f32))
        .in_ai(&[0], &[], |w, _| vec![w.controller])
        .run()
        .assert_same();
}

#[test]
fn actor_p2_speed_value_speed_and_package_location() {
    Diff::new(entry!(
        0x0088_6010,
        actor_p2_speed::speed_647fd0(Ptr<_>) -> f32
    ))
    .beside_ai(&[0, 0x80, 0x100, 0x180], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_6080,
        actor_p2_speed::current_package_location(Ptr<_>) -> u32
    ))
    .in_ai(&[0, 1, 0x200], &[], |w, _| vec![w.actor])
    .run()
    .assert_same();
}
