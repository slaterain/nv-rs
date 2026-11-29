//! The differential test of the AI family's `ProcessLists` passes (`engine_typed::ai::process_lists`)
//! against their translations: the level-0 update with the followers (`0096bcd0`), the animation
//! step (`0096cca0`), `Actor::Update` for the actors to process (`0096c7c0`) and the visitor pass
//! (`0096bbc0`).
//!
//! The world of a seed: the process lists with their process array (levels 0 and 1), its actors
//! (objects with their own vtables whose slots log and answer a word each, form flags, a parent
//! cell, `bProcessMe`, a process object with its level and its own slot 0x24), some actors'
//! followers (a followers extra and its list, the followers' packages of procedure 1, 7 or other,
//! their own extra packages) and the player. The process array's start, end and element store,
//! the followers extra, the extra package, the follower removal, the hour setter and every other
//! callee are stand-ins that log their words; the leaf tests run on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{process_lists, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x400;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;
const MAX_CALLS: usize = 20_000;
/// The player, the updates-disabled byte, the frame timer's time and the float the resting
/// characters regain.
const PLAYER: u32 = 0x011d_ea3c;
const UPDATES_DISABLED: u32 = 0x011e_0e34;
const FRAME_TIME: u32 = 0x011f_6394 + 0xc;
const REST_AMOUNT: u32 = 0x0101_62c0;
/// Where the stand-ins find an actor's followers extra (its extra list +0x20), its extra package
/// (the list +0x28) and its current package (+0x70).
const FOLLOWERS_AT: u32 = 0x20;
const EXTRA_PACKAGE_AT: u32 = 0x28;
const CURRENT_PACKAGE: u32 = 0x70;
/// The world's seeds.
const SEEDS: [u32; 256] = seeds();

const fn seeds() -> [u32; 256] {
    let mut s = [0u32; 256];
    let mut i = 0;
    while i < 256 {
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

/// A stand-in that logs its words under `TAG` and answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(e.mem.u32(ANSWERS + 4 * (TAG & 0x3f)))
}

/// The stand-in for a slot: logs the slot and its words, answers the object's answer for it (the
/// word at its vtable + `VT_SLOTS` + the slot).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0xff00 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// Appends `item` to the list at `list` (its first node in place: item, next).
fn append(e: &mut Engine, list: u32, item: u32) {
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, item);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let added = e.mem.alloc(8);
    e.mem.set_u32(added, item);
    e.mem.set_u32(node + 4, added);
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

/// The stand-ins and the exe's data.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [0x0101_6000, 0x011d_e000, 0x011e_0000, 0x011f_6000] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(REST_AMOUNT, 2.0);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x24 0x100 0x1d0 0x25c 0x268 0x2f8);
    // The process array: a level's start (+0x10) and end (+0x20) and the element store (+4).
    e.register(0x005d_e0f0, |e, a| {
        log_words(e, 0x50, a);
        ret(e.mem.u32(a[0] + 0x10 + 4 * a[1]))
    });
    e.register(0x005b_e5c0, |e, a| {
        log_words(e, 0x51, a);
        ret(e.mem.u32(a[0] + 0x20 + 4 * a[1]))
    });
    e.register(0x0096_8670, |e, a| {
        log_words(e, 0x52, a);
        let elements = e.mem.u32(a[0] + 4);
        ret(e.mem.u32(elements + 4 * a[1]))
    });
    // The followers extra and the extra package of an extra list.
    e.register(0x0042_2700, |e, a| {
        log_words(e, 0x53, a);
        ret(e.mem.u32(a[0] + FOLLOWERS_AT))
    });
    e.register(0x0041_cb10, |e, a| {
        log_words(e, 0x54, a);
        ret(e.mem.u32(a[0] + EXTRA_PACKAGE_AT))
    });
    e.register(0x0088_1510, |e, a| {
        log_words(e, 0x55, a);
        ret(e.mem.u32(a[0] + CURRENT_PACKAGE))
    });
    // The follower removed from the extra: a list with only that follower left is emptied.
    e.register(0x0042_2690, |e, a| {
        log_words(e, 0x56, a);
        let followers = e.mem.u32(a[0] + FOLLOWERS_AT);
        if followers != 0 {
            let first = e.mem.u32(followers + 0xc);
            if first != 0 && e.mem.u32(first) == a[1] && e.mem.u32(first + 4) == 0 {
                e.mem.set_u32(first, 0);
            }
        }
        ret(0)
    });
    // The process's hour (`ProcessSetHour`).
    e.register(0x0069_3d50, |e, a| {
        log_words(e, 0x57, a);
        e.mem.set_u32(a[0] + 0x20, a[1]);
        ret(0)
    });
    // `Calendar::GetHour`: 12.5.
    e.register(0x0086_7da0, |e, a| {
        log_words(e, 0x58, a);
        Ret {
            st0: 12.5,
            ..Ret::default()
        }
    });
    // The lists: a new one (allocated, then constructed empty), an item added (by its address), a
    // value pushed (by its address), emptied and deleted.
    e.register(0x0040_1000, |e, a| {
        log_words(e, 0x59, a);
        ret(e.mem.alloc(a[0].max(4)))
    });
    e.register(0x0096_a2d0, |e, a| {
        log_words(e, 0x5a, a);
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0090_5820, |e, a| {
        log_words(e, 0x5b, a);
        let item = e.mem.u32(a[1]);
        append(e, a[0], item);
        ret(0)
    });
    e.register(0x005a_e3d0, |e, a| {
        log_words(e, 0x5c, a);
        let item = e.mem.u32(a[1]);
        append(e, a[0], item);
        ret(0)
    });
    e.register(0x0047_0470, |e, a| {
        log_words(e, 0x5d, a);
        if a[0] != 0 {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
        }
        ret(0)
    });
    // The cell's test: the cell's first word.
    e.register(0x0045_0ff0, |e, a| {
        log_words(e, 0x5e, a);
        ret(e.mem.u32(a[0]))
    });
    e.register(0x0047_02f0, logged::<0x01>);
    e.register(0x0042_2720, logged::<0x02>);
    e.register(0x0040_4eb0, logged::<0x03>);
    e.register(0x0040_4ee0, logged::<0x04>);
    e.register(0x008c_8bd0, logged::<0x05>);
    e.register(0x0097_7130, logged::<0x06>);
    e.register(0x008b_0520, logged::<0x07>);
    e.register(0x008c_8fd0, logged::<0x08>);
    e.register(0x0096_e870, logged::<0x09>);
    e.register(0x0094_df60, logged::<0x0a>);
    e.register(0x0088_b510, logged::<0x0b>);
    e.register(0x0088_b5a0, logged::<0x0c>);
}

/// A package of procedure `procedure`.
fn package(e: &mut Engine, procedure: u32) -> u32 {
    let p = e.mem.alloc(0x40);
    e.mem.set_u8(p + 0x20, procedure as u8);
    p
}

/// An actor of the seed: form flags, its slots' answers (a character or not, a 3D node, its
/// process's slot 0x24), a parent cell (passing its test or not), `bProcessMe`, a process object of
/// a level (or none); with `followers`, a followers extra whose list holds them.
fn actor(e: &mut Engine, r: &mut Rng, followers: &[u32]) -> u32 {
    let a = object(e, 0x100);
    let flags = r.pick(&[0, 0, 0, 0x20, 0x800, 0x0020_0000]);
    e.mem.set_u32(a + 8, flags);
    let character = r.pick(&[1, 1, 1, 0]);
    answer(e, a, 0x100, character);
    let node = r.pick(&[0, 0x0bad_0000, 0x0bad_0000]);
    answer(e, a, 0x1d0, node);
    let cell = match r.pick(&[0, 1, 2, 2]) {
        0 => 0,
        test => {
            let c = e.mem.alloc(8);
            e.mem.set_u32(c, test - 1);
            c
        }
    };
    e.mem.set_u32(a + 0x40, cell);
    e.mem.set_u8(a + 0xbc, r.pick(&[0, 1, 1]) as u8);
    let level = r.pick(&[0, 0, 0, 1, 0xffff_ffff]);
    if level != 0xffff_ffff {
        let process = object(e, 0x40);
        e.mem.set_u32(process + 0x28, level);
        e.mem.set_u32(a + 0x68, process);
    }
    if !followers.is_empty() {
        let extra = e.mem.alloc(0x20);
        let list = e.mem.alloc(8);
        for &f in followers {
            append(e, list, f);
        }
        e.mem.set_u32(extra + 0xc, list);
        e.mem.set_u32(a + 0x44 + FOLLOWERS_AT, extra);
    }
    a
}

/// A follower of the seed: a process of a level (or none), its current package and extra package
/// (procedure 1, 7 or another, or none).
fn follower(e: &mut Engine, r: &mut Rng) -> u32 {
    let f = object(e, 0x100);
    let level = r.pick(&[0, 1, 2, 0xffff_ffff]);
    if level != 0xffff_ffff {
        let process = object(e, 0x40);
        e.mem.set_u32(process + 0x28, level);
        e.mem.set_u32(f + 0x68, process);
    }
    for at in [CURRENT_PACKAGE, 0x44 + EXTRA_PACKAGE_AT] {
        let p = match r.pick(&[0, 1, 7, 3, 0]) {
            0 => 0,
            procedure => package(e, procedure),
        };
        e.mem.set_u32(f + at, p);
    }
    f
}

/// The process lists of seed `seed`: level 0 of six actors (one null; some with followers, the
/// player among them now and then), level 1 of two; the stand-ins' answers and the globals.
fn world(e: &mut Engine, seed: u32) -> u32 {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let player = object(e, 0x100);
    e.mem.set_u32(PLAYER, player);
    let mut level_0 = Vec::new();
    for i in 0..6 {
        if i == 4 && r.pick(&[0, 1]) == 1 {
            level_0.push(0);
            continue;
        }
        let followers: Vec<u32> = match r.pick(&[0, 1, 1, 2, 3]) {
            0 => Vec::new(),
            n => (0..n)
                .map(|_| match r.pick(&[0, 1, 1, 1, 2]) {
                    0 => 0,
                    2 => player,
                    _ => follower(e, &mut r),
                })
                .collect(),
        };
        level_0.push(actor(e, &mut r, &followers));
    }
    let level_1: Vec<u32> = (0..2).map(|_| actor(e, &mut r, &[])).collect();
    let lists = e.mem.alloc(0x10400);
    let array = lists + 4;
    let elements = e.mem.alloc(0x40);
    for (i, &a) in (0u32..).zip(level_0.iter().chain(&level_1)) {
        e.mem.set_u32(elements + 4 * i, a);
    }
    e.mem.set_u32(array + 4, elements);
    e.mem.set_u32(array + 0x10, 0);
    e.mem.set_u32(array + 0x20, 6);
    e.mem.set_u32(array + 0x14, 6);
    e.mem.set_u32(array + 0x24, 8);
    e.mem.set_u32(lists + 0x103b0, 0x55);
    e.mem
        .set_u8(UPDATES_DISABLED, r.pick(&[0, 0, 0, 0, 1]) as u8);
    e.mem
        .set_u32(FRAME_TIME, r.pick(&[0x3c88_8889, 0x7f80_0001]));
    e.mem.set_u32(ANSWERS + 4 * 7, r.pick(&[0, 1, 0x100]));
    e.mem.set_u32(ANSWERS + 4 * 0xa, r.pick(&[0, 1]));
    lists
}

/// The common part of every test here.
fn common(diff: Diff) -> Diff {
    diff.family(&AI)
        .family(&leaf::LEAVES)
        .goes_by_address(&[
            0x005d_e0f0,
            0x005b_e5c0,
            0x0096_8670,
            0x0042_2700,
            0x0041_cb10,
            0x0042_2690,
            0x0042_2720,
            0x0069_3d50,
        ])
        .max_calls(MAX_CALLS)
}

#[test]
fn process_lists_update_high() {
    common(Diff::new(entry!(
        0x0096_bcd0,
        process_lists::update_high(Ptr<_>, f32, u32)
    )))
    // The process level, the extra list, the package's procedure, the list's empty test, the
    // list node's item and next and the frame time: one-load bodies done in place.
    .ignore_calls(&[
        0x0093_1850,
        0x005d_43c0,
        0x0041_ca90,
        0x0082_56d0,
        0x0068_15c0,
        0x0072_6070,
        0x0084_d030,
    ])
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0x3f80_0000, 0, 0x7f80_0001])])
    .max_cases(768)
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        vec![lists, case.word(1), 0x77]
    })
    .run()
    .assert_same();
}

#[test]
fn process_lists_animation_step_and_update_actors() {
    common(Diff::new(entry!(
        0x0096_cca0,
        process_lists::animation_step(Ptr<_>)
    )))
    .ignore_calls(&[0x008d_6f30])
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
    common(Diff::new(entry!(
        0x0096_c7c0,
        process_lists::update_actors(Ptr<_>)
    )))
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| vec![world(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn process_lists_visit_level() {
    // The visitor names level 0, 1 or one past the array's (whose start and end read 0).
    common(Diff::new(entry!(
        0x0096_bbc0,
        process_lists::visit_level(Ptr<_>, u32)
    )))
    .inputs(&[Input::Of(&SEEDS[..64]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let lists = world(e, case.word(0));
        let visitor = object(e, 0x10);
        e.mem.set_u32(visitor + 4, case.word(1));
        vec![lists, visitor]
    })
    .run()
    .assert_same();
}

/// How many calls the log holds under `tag` (its first word).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// The level-0 update's branches, on the translation: every one reached by some seed.
#[test]
fn process_lists_update_high_reaches_every_branch() {
    let branches = [
        "an actor's own update",
        "the package check",
        "rested",
        "the temporary change list",
        "a follower copied",
        "a follower let go",
        "a follower's hour",
        "the extra removed",
    ];
    let mut taken = [0u32; 8];
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_bcd0, &[lists, 0x3f80_0000, 0]);
        let hits = [
            count(&e, 0xff00 | 0x25c),
            count(&e, 0xff00 | 0x24),
            count(&e, 0x0b),
            count(&e, 0x09),
            count(&e, 0x5b),
            count(&e, 0x56),
            count(&e, 0x57),
            count(&e, 0x02),
        ];
        for (t, h) in taken.iter_mut().zip(hits) {
            *t += u32::from(h > 0);
        }
    }
    for (name, n) in branches.iter().zip(taken) {
        assert!(n > 0, "0096bcd0: no seed reaches \"{name}\": {taken:?}");
    }
}

/// The animation step's and `Actor::Update`'s calls, on the translations: some seed reaches each.
#[test]
fn process_lists_steps_reach_their_calls() {
    let (mut stepped, mut updated) = (0, 0);
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_cca0, &[lists]);
        stepped += u32::from(count(&e, 0xff00 | 0x268) > 0);
        let mut e = Engine::new_untyped_for_test();
        let lists = world(&mut e, seed);
        e.call(0x0096_c7c0, &[lists]);
        updated += u32::from(count(&e, 0xff00 | 0x2f8) > 0);
    }
    assert!(stepped > 0 && stepped < 256, "0096cca0: {stepped}");
    assert!(updated > 0 && updated < 256, "0096c7c0: {updated}");
}
