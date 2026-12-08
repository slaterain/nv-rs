//! `Actor`'s functions from `008bc590` to `008bec20` (batch ai-012, `engine_typed::ai::actor_p6b`)
//! against their translations.
//!
//! One world serves them all: the actor, the player and another actor (each with its own vtable of
//! stand-in slots that answer the object's word for the slot, as a word and as the float it holds;
//! their actor value and cached-values owners, positions and movers), the actor's process and a
//! cached-values block, the exe's settings and constants. Each test builds what its functions read
//! on top: packages, the crime list, the ragdoll controller, scene nodes, ray hits. Every callee
//! outside the named families is a stand-in: those of the answers table answer their word, the
//! others do what their name says on the world's memory. The callees of other claimed AI batches
//! (the ragdoll controller's flags, the process's mover and face data, the current weapon, the
//! process's flag test, the ray's collector) run as they are.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_p6b, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag), the physics casts made and the hits each cast finds.
const ANSWERS: u32 = 0x0300_0000;
const CASTS: u32 = ANSWERS + 0x400;
const HIT_COUNTS: u32 = ANSWERS + 0x404;

const PLAYER: u32 = 0x011d_ea3c;
const TRACKED: u32 = 0x011d_f680;
const EYE_SOURCE_A: u32 = 0x011e_07d4;
const EYE_SOURCE_B: u32 = 0x011e_07d0;
const DEBUG_SETTING: u32 = 0x011d_f868;
const STEP_COUNT: u32 = 0x011d_0850;
const STEP_LENGTH: u32 = 0x011d_09e8;
const HUD_MODE: u32 = 0x011f_2250;
const EMPTY_BOUND: u32 = 0x011f_4288;
const RAGDOLL_RANGE: u32 = 0x0126_7c6c;
const RADIATION_LIMIT: u32 = 0x011c_dcc8;

const PAGES: [u32; 18] = [
    0x011a_9000,
    0x011c_d000,
    0x011d_0000,
    0x011d_1000,
    0x011d_3000,
    0x011d_9000,
    0x011d_e000,
    0x011d_f000,
    0x011e_0000,
    0x011f_2000,
    0x011f_4000,
    0x0101_6000,
    0x0101_7000,
    0x0101_9000,
    0x0102_1000,
    0x0102_2000,
    0x0102_3000,
    0x0126_7000,
];

/// The tags of the stand-ins that answer the table's word (0: the callees that answer nothing).
const NOTHING: u32 = 0;
const THIRD_PERSON: u32 = 1;
const PLAYER_TEST: u32 = 2;
const RAGDOLL_ACTIVE: u32 = 3;
const RAGDOLL_BUSY: u32 = 4;
const STATE_TEST: u32 = 5;
const GROUP_KIND: u32 = 6;
const SUB_OBJECT: u32 = 7;
const HAS_FOLLOWER: u32 = 8;
const PACKAGE: u32 = 9;
const EXTRA_PACKAGE: u32 = 10;
const BASE: u32 = 11;
const COMMAND_FORM: u32 = 12;
const OTHER_TEST: u32 = 13;
const COMMAND_TEST: u32 = 14;
const CRIME_LIST: u32 = 15;
const PACK_FLAG: u32 = 16;
const BEHAVIOR_FLAG: u32 = 17;
const PROPERTY: u32 = 18;
const LENGTH: u32 = 19;
const LINE: u32 = 20;
const CELL: u32 = 21;
const PHYSICS: u32 = 22;
const EXTRA_TEST: u32 = 23;
const HITS: u32 = 24;

/// The other families' typed callees, by address in these tests (stand-ins).
const BY_ADDRESS: &[u32] = &[
    0x0040_3e20,
    0x0041_8a80,
    0x0040_8d60,
    0x0041_4430,
    0x0041_81e0,
    0x0041_ca90,
    0x0041_cb10,
    0x0041_cf00,
    0x0041_d700,
    0x0042_2480,
    0x0042_2550,
    0x0043_6aa0,
    0x0043_9e90,
    0x0043_9ef0,
    0x0043_b480,
    0x0043_b4a0,
    0x0045_43c0,
    0x0045_7990,
    0x0045_bb80,
    0x0046_0140,
    0x0049_3bb0,
    0x004a_0c10,
    0x004a_3760,
    0x004e_af60,
    0x0050_0940,
    0x0056_f930,
    0x005f_2420,
    0x0067_a380,
    0x0067_ac50,
    0x0069_6c30,
    0x006a_7f50,
    0x0071_9b20,
    0x0084_d030,
    0x008c_71b0,
    0x008d_6f30,
    0x0093_44a0,
    0x00a5_9d30,
    0x00ba_8ab0,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
        ..Ret::default()
    }
}

fn float(value: f32) -> Ret {
    Ret {
        st0: f64::from(value),
        ..Ret::default()
    }
}

fn answer_of<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS + 4 * TAG))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A slot's stand-in: the object's word for the slot.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The physics world's cast (slot 0xc8): the ray's collector (+0xa8) given the hit array and the
/// count of this cast.
fn cast(e: &mut Engine, a: &[u32]) -> Ret {
    let collector = e.mem.u32(a[1] + 0xa8);
    let n = e.mem.u32(CASTS);
    e.mem.set_u32(CASTS, n + 1);
    let count = e.mem.u32(HIT_COUNTS + 4 * n.min(3));
    let hits = e.mem.u32(ANSWERS + 4 * HITS);
    e.mem.set_u32(collector + 0x10, hits);
    e.mem.set_u32(collector + 0x14, count);
    ret(0)
}

fn point(e: &Engine, at: u32) -> [f32; 3] {
    [e.mem.f32(at), e.mem.f32(at + 4), e.mem.f32(at + 8)]
}

fn set_point(e: &mut Engine, at: u32, p: [f32; 3]) {
    for (i, v) in (0u32..).zip(p) {
        e.mem.set_f32(at + 4 * i, v);
    }
}

fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in PAGES {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x4 0x8 0xc 0x10 0x14 0x18 0x1c 0x20 0x24 0x28 0x2c 0x30 0x34 0x44 0x48 0x9c 0x100
        0x128 0x144 0x148 0x188 0x1a0 0x1d0 0x1e4 0x1f4 0x20c 0x214 0x218 0x21c 0x22c 0x28c 0x2bc
        0x364 0x428 0x4bc 0x744 0x748 0x74c);
    e.register(VT_FN + 0xc8, cast);
    macro_rules! answering {
        ($($a:literal => $t:expr),* $(,)?) => { $( e.register($a, answer_of::<{ $t }>); )* };
    }
    answering!(
        0x004e_af60 => THIRD_PERSON, 0x0052_4d10 => PLAYER_TEST, 0x0055_2490 => RAGDOLL_ACTIVE,
        0x00c7_8090 => RAGDOLL_BUSY, 0x005f_4d60 => STATE_TEST, 0x005f_2420 => GROUP_KIND,
        0x0049_1040 => SUB_OBJECT, 0x0042_2550 => HAS_FOLLOWER, 0x0093_44a0 => PACKAGE,
        0x0041_cb10 => EXTRA_PACKAGE, 0x0041_81e0 => BASE, 0x005f_9b50 => COMMAND_FORM,
        0x0047_bcf0 => OTHER_TEST, 0x005f_65d0 => COMMAND_TEST, 0x0041_cf00 => CRIME_LIST,
        0x0067_a380 => PACK_FLAG, 0x0067_ac50 => BEHAVIOR_FLAG, 0x00a5_9d30 => PROPERTY,
        0x0045_7990 => LENGTH, 0x004b_3890 => LINE, 0x008d_6f30 => CELL, 0x0045_43c0 => PHYSICS,
        0x0041_8a80 => EXTRA_TEST,
        0x0041_ce50 => NOTHING, 0x0041_d700 => NOTHING, 0x0042_2480 => NOTHING,
        0x0045_8e20 => NOTHING, 0x0047_eb90 => NOTHING, 0x0049_bdc0 => NOTHING,
        0x0056_1500 => NOTHING, 0x0059_ce80 => NOTHING, 0x005b_a130 => NOTHING,
        0x0081_9a70 => NOTHING, 0x008f_e8f0 => NOTHING, 0x008f_e960 => NOTHING,
        0x0090_5330 => NOTHING, 0x0097_21f0 => NOTHING, 0x0097_f820 => NOTHING,
        0x004a_0c90 => NOTHING, 0x004a_39f0 => NOTHING, 0x004a_3a70 => NOTHING,
        0x004a_3bc0 => NOTHING, 0x004a_3c20 => NOTHING, 0x004a_3da0 => NOTHING,
        0x004a_3eb0 => NOTHING, 0x004a_3f70 => NOTHING, 0x00ba_8ab0 => NOTHING,
        0x00c7_47d0 => NOTHING, 0x00c7_5580 => NOTHING, 0x00c7_5910 => NOTHING,
        0x00c7_59f0 => NOTHING, 0x00c7_a8d0 => NOTHING, 0x00c7_b6a0 => NOTHING,
    );
    // The settings' readers: the value follows the setting's name.
    e.register(0x0040_3e20, |_, a| ret(a[0] + 4));
    e.register(0x0040_8d60, |_, a| ret(a[0] + 4));
    e.register(0x005d_43c0, |_, a| ret(a[0] + 0x44));
    e.register(0x0049_3bb0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x104))));
    e.register(0x0041_ca90, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x20))));
    // The combat target array's find: index 0 when its first element is the word looked for.
    e.register(0x0071_9b20, |e, a| {
        ret(if e.mem.u32(a[0]) == e.mem.u32(a[1]) {
            0
        } else {
            u32::MAX
        })
    });
    e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
    e.register(0x009e_32d0, |_, a| ret(a[0]));
    e.register(0x006a_7f50, |e, a| float(e.mem.f32(a[0])));
    e.register(0x0045_bb80, |_, a| ret(a[0] + 0x8c));
    e.register(0x0043_6aa0, |_, a| ret(a[0] + 0x30));
    e.register(0x0084_d030, |e, a| float(e.mem.f32(a[0] + 0xc)));
    e.register(0x004a_3760, |e, a| {
        let scalar = f32::from_bits(a[1]);
        let p = point(e, a[2]).map(|v| v * scalar);
        set_point(e, a[0], p);
        ret(a[0])
    });
    e.register(0x0043_9e90, |e, a| {
        let (x, y) = (point(e, a[0]), point(e, a[2]));
        set_point(e, a[1], [x[0] + y[0], x[1] + y[1], x[2] + y[2]]);
        ret(a[1])
    });
    e.register(0x0043_9ef0, |e, a| {
        let (x, y) = (point(e, a[0]), point(e, a[2]));
        set_point(e, a[1], [x[0] - y[0], x[1] - y[1], x[2] - y[2]]);
        ret(a[1])
    });
    e.register(0x004a_0c10, |e, a| {
        let p = point(e, a[0]);
        let length = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        if length > 0.0 {
            set_point(e, a[0], p.map(|v| v / length));
        }
        ret(0)
    });
    // The heading matrix's second column.
    e.register(0x0043_9f50, |e, a| {
        set_point(e, a[2], [0.0, 1.0, 0.0]);
        ret(a[2])
    });
    e.register(0x0048_f7f0, |_, a| ret(a[0]));
    e.register(0x0043_8220, |_, _| ret(3));
    // A node's children: a count, then the children.
    e.register(0x0043_b480, |e, a| ret(u32::from(e.mem.u16(a[0]))));
    e.register(0x0043_b4a0, |e, a| ret(e.mem.u32(a[0] + 4 + 4 * a[1])));
    e.register(0x008c_71b0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0041_4430, |e, a| {
        for (i, word) in (0u32..).zip(&a[1..5]) {
            e.mem.set_u32(a[0] + 4 * i, *word);
        }
        ret(a[0])
    });
    // The ray: its collector kept at +0xa8, the hits at the collector's +0x10.
    e.register(0x004a_3a20, |_, a| ret(a[0] >> 16));
    e.register(0x004a_3fb0, |e, a| {
        e.mem.set_u32(a[0] + 0xa8, a[1]);
        ret(0)
    });
    e.register(0x0046_0140, |_, a| ret(a[0] + 0x10));
    e.register(0x004a_46b0, |e, a| ret(e.mem.u32(a[0]) + 0x60 * a[1]));
    e.register(0x0069_6c30, |e, a| {
        for at in (0..0x54).step_by(4) {
            let word = e.mem.u32(a[1] + at);
            e.mem.set_u32(a[0] + at, word);
        }
        ret(a[0])
    });
    // A hit's collidable: its reference, then its second object.
    e.register(0x004b_5820, |_, a| ret(a[0]));
    e.register(0x0056_f930, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x004b_59f0, |e, a| ret(e.mem.u32(a[0] + 4)));
}

fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

/// An object of `size` bytes with its own vtable of stand-in slots answering 0.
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

/// An actor: its owners (+0xa4, +0xa8; the cached values' owner answers 1.5 more than each
/// slot), its position (+0x30) and its mover (+0x190).
fn actor_object(e: &mut Engine) -> u32 {
    let actor = object(e, 0xe00);
    for at in [0xa4, 0xa8] {
        let vt = vtable(e);
        e.mem.set_u32(actor + at, vt);
    }
    for slot in (0..0x38).step_by(4) {
        answer(e, actor + 0xa8, slot, (1.5 + slot as f32).to_bits());
    }
    set_point(e, actor + 0x30, [10.0, 20.0, 30.0]);
    answer(e, actor, 0x1f4, actor + 0x30);
    answer(e, actor, 0x2bc, 0x3f00_0000);
    let mover = object(e, 0x40);
    e.mem.set_u32(actor + 0x190, mover);
    actor
}

/// A package of `kind` (its byte +0x20), none for 0.
fn package(e: &mut Engine, kind: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, kind as u8);
    package
}

/// A crime whose element list holds two forms; its word +0x34 is 0.
fn crime(e: &mut Engine) -> u32 {
    let last = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    e.mem.set_u32(second, 0x0bad_0002);
    e.mem.set_u32(second + 4, last);
    let crime = e.mem.alloc(0x40);
    e.mem.set_u32(crime, 0x0bad_0001);
    e.mem.set_u32(crime + 4, second);
    crime
}

/// The ray hits, each (reference, the collidable's second object, fraction).
fn hits(e: &mut Engine, list: &[(u32, u32, f32)]) {
    let hits = e.mem.alloc(0x60 * 4);
    for (i, &(reference, second, fraction)) in (0u32..).zip(list) {
        let collidable = e.mem.alloc(8);
        e.mem.set_u32(collidable, reference);
        e.mem.set_u32(collidable + 4, second);
        let hit = hits + 0x60 * i;
        e.mem.set_f32(hit + 0x10, fraction);
        e.mem.set_u32(hit + 0x50, collidable);
    }
    set_answer(e, HITS, hits);
}

fn hit_counts(e: &mut Engine, counts: [u32; 4]) {
    for (i, n) in (0u32..).zip(counts) {
        e.mem.set_u32(HIT_COUNTS + 4 * i, n);
    }
}

struct World {
    actor: u32,
    process: u32,
    player: u32,
    other: u32,
    block: u32,
}

fn world(e: &mut Engine) -> World {
    stand_ins(e);
    for (at, value) in [
        (0x0102_1798, 1.25),
        (0x0101_9de8, 0.85),
        (0x0102_31d8, 256.0),
    ] {
        e.mem.set_u64(at, f64::to_bits(value));
    }
    e.mem.set_f32(0x0101_6970, f32::MAX);
    e.mem.set_f32(0x0102_2958, 4096.0);
    e.mem.set_f32(0x0101_7b78, 5.0);
    let tes = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_ea10, tes);
    set_point(e, 0x011a_9484, [0.0, 0.0, 1.0]);
    for i in 0..4 {
        e.mem.set_u32(0x011a_9ea4 + 4 * i, 0x3f80_0000);
    }
    for (setting, value) in [
        (0x011d_1200, 64.0f32),
        (0x011d_32c4, 12.5),
        (RAGDOLL_RANGE, 300.0),
        (RADIATION_LIMIT, 100.0),
        (STEP_COUNT, 2.0),
        (STEP_LENGTH, 100.0),
    ] {
        e.mem.set_f32(setting + 4, value);
    }
    set_point(e, EMPTY_BOUND, [0.0, 0.0, 0.0]);
    let actor = actor_object(e);
    let process = object(e, 0x800);
    e.mem.set_u32(actor + 0x68, process);
    let player = actor_object(e);
    e.mem.set_u32(PLAYER, player);
    let other = actor_object(e);
    let block = e.mem.alloc(0x50);
    for at in (0..0x38).step_by(4) {
        e.mem.set_f32(block + at, 2.0 + at as f32);
    }
    e.mem.set_u32(block + 0x1c, 0x7fc0_0001);
    let physics = object(e, 0x10);
    set_answer(e, PHYSICS, physics);
    let cell = e.mem.alloc(0x40);
    set_answer(e, CELL, cell);
    World {
        actor,
        process,
        player,
        other,
        block,
    }
}

trait OnWorld {
    fn on_world(
        self,
        inputs: &[Input],
        words: impl Fn(&mut Engine, &World, &Case) -> Vec<u32> + 'static,
    ) -> Diff;
    /// The follow tests over `max_cases`: the process, the current package's type, the process's
    /// target, then (for `008bc860`) the packages of the process's slots 0x22c and 0x20c and of
    /// the extra data list.
    fn following(self, max_cases: usize) -> Diff;
    /// The fades: no process, process type 0, process type 1. The process type (`00931850`) reads
    /// the process's level (`0045cd60`) in place.
    fn fade(self) -> Diff;
    /// A cached value's getter on the actor over the [`cached`] shapes.
    fn cached_getter(self) -> Diff;
    /// A cached value's getter on the process over the [`cached`] shapes with a process.
    fn process_cached_getter(self) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(
        self,
        inputs: &[Input],
        words: impl Fn(&mut Engine, &World, &Case) -> Vec<u32> + 'static,
    ) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .inputs(inputs)
            .setup(move |e, case| {
                let w = world(e);
                words(e, &w, case)
            })
    }

    fn following(self, max_cases: usize) -> Diff {
        self.control_words(&[OTHER_THREADS])
            .max_cases(max_cases)
            .on_world(
                &[
                    Input::Flag,
                    Input::Of(&[1, 7, 3, 0]),
                    Input::Flag,
                    Input::Of(&[0, 7, 3]),
                    Input::Of(&[0, 1, 3]),
                    Input::Of(&[0, 1, 3]),
                ],
                |e, w, case| {
                    if case.word(0) == 0 {
                        e.mem.set_u32(w.actor + 0x68, 0);
                    }
                    let current = package(e, case.word(1));
                    set_answer(e, PACKAGE, current);
                    let target = if case.word(2) == 1 { w.other } else { w.player };
                    answer(e, w.process, 0x128, target);
                    let held = package(e, case.word(3));
                    answer(e, w.process, 0x22c, held);
                    let held = package(e, case.word(4));
                    answer(e, w.process, 0x20c, held);
                    let held = package(e, case.word(5));
                    set_answer(e, EXTRA_PACKAGE, held);
                    vec![w.actor, w.other]
                },
            )
    }

    fn fade(self) -> Diff {
        self.control_words(&[OTHER_THREADS])
            .ignore_calls(&[0x0045_cd60])
            .on_world(&[Input::Of(&[0, 1, 2])], |e, w, case| {
                match case.word(0) {
                    0 => e.mem.set_u32(w.actor + 0x68, 0),
                    kind => e.mem.set_u32(w.process + 0x28, kind - 1),
                }
                e.mem.set_u32(w.process + 0x3ec, 0x3f00_0000);
                vec![w.actor]
            })
    }

    fn cached_getter(self) -> Diff {
        self.control_words(&[OTHER_THREADS])
            .on_world(&[Input::Of(&[0, 1, 2, 3])], |e, w, case| {
                cached(e, w, case.word(0));
                vec![w.actor]
            })
    }

    fn process_cached_getter(self) -> Diff {
        self.control_words(&[OTHER_THREADS])
            .on_world(&[Input::Of(&[1, 2, 3])], |e, w, case| {
                cached(e, w, case.word(0));
                vec![w.process, w.actor + 0xa8]
            })
    }
}

#[test]
fn actor_p6_tracked_actor_reset() {
    Diff::new(entry!(0x008b_c590, actor_p6b::reset_tracked_actor(u32, u8)))
        .control_words(&[OTHER_THREADS])
        .on_world(
            &[Input::Flag, Input::Flag, Input::Of(&[1, 2, 3, 4, 5, 0])],
            |e, w, case| {
                let shape = case.word(2);
                if shape != 0 {
                    e.mem.set_u32(TRACKED, w.actor);
                }
                let animation = e.mem.alloc(0x10);
                answer(e, w.process, 0x748, u32::from(matches!(shape, 1 | 2 | 5)));
                answer(e, w.actor, 0x1e4, if shape == 2 { 0 } else { animation });
                if shape == 4 {
                    e.mem.set_u32(w.actor + 0x68, 0);
                }
                if shape == 5 {
                    e.mem.set_u8(w.actor + 0x7e, 1);
                }
                vec![case.word(0), case.word(1)]
            },
        )
        .run()
        .assert_same();
}

#[test]
fn actor_p6_combat_and_commands() {
    Diff::new(entry!(0x008b_ca70, actor_p6b::combat_bit(Ptr) -> bool))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[0, 1, 2, 3])], |e, w, case| {
            e.mem.set_u32(w.actor + 0x12c, case.word(0));
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_c700,
        actor_p6b::in_combat_with_actor(Ptr, u32) -> bool
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&[Input::Flag, Input::Of(&[1, 2, 0])], |e, w, case| {
        e.mem.set_u8(w.actor + 0x104, case.word(0) as u8);
        let list = e.mem.alloc(0x10);
        e.mem
            .set_u32(list, if case.word(1) == 1 { w.other } else { w.player });
        e.mem
            .set_u32(w.actor + 0x12c, if case.word(1) == 0 { 0 } else { list });
        vec![w.actor, w.other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_c9d0,
        actor_p6b::can_be_commanded(Ptr, Ptr, u8) -> bool
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(
        &[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ],
        |e, w, case| {
            e.mem.set_u32(w.other + 0x12c, case.word(0));
            answer(e, w.actor, 0x218, case.word(1));
            set_answer(e, OTHER_TEST, case.word(3));
            let base = e.mem.alloc(0x40);
            set_answer(e, BASE, base);
            let form = e.mem.alloc(0x40);
            set_answer(e, COMMAND_FORM, if case.word(4) == 0 { 0 } else { form });
            set_answer(e, COMMAND_TEST, case.word(5));
            vec![w.actor, w.other, case.word(2)]
        },
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p6_followers_and_packages() {
    Diff::new(entry!(
        0x008b_c750,
        actor_p6b::add_run_once_package(Ptr, u32, u8)
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&[Input::Flag], |_, w, case| {
        vec![w.actor, w.other, case.word(0)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_c790, actor_p6b::add_follower(Ptr, u32)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[0])], |_, w, _| vec![w.actor, w.other])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_c7d0, actor_p6b::has_follower(Ptr, u32) -> u8))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Flag], |e, w, case| {
            set_answer(e, HAS_FOLLOWER, case.word(0));
            vec![w.actor, w.other]
        })
        .run()
        .assert_same();
    // The process, the current package's type, the process's target, then (for 008bc860) the
    // packages of the process's slots 0x22c and 0x20c and of the extra data list.
    Diff::new(entry!(0x008b_c7f0, actor_p6b::is_following(Ptr, u32) -> bool))
        .following(16)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_c860,
        actor_p6b::could_be_following(Ptr, u32) -> bool
    ))
    .following(48)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_c980,
        actor_p6b::start_speech(Ptr, u32, u32, u32, u8)
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&[Input::Flag, Input::Flag], |e, w, case| {
        let speaker = e.mem.alloc(0x10);
        answer(
            e,
            w.actor,
            0x428,
            if case.word(0) == 0 { 0 } else { speaker },
        );
        vec![w.actor, 0x11, 0x22, 0x33, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_cb00, actor_p6b::remove_teammate(Ptr, u32)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[3, 0])], |e, w, case| {
            e.mem.set_u32(w.player + 0xd68, case.word(0));
            vec![w.player, w.actor]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p6_crime_lists() {
    // No list; a node then one with no crime; a node then none.
    Diff::new(entry!(0x008b_cb40, actor_p6b::clear_crime_marks(Ptr)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[2, 1, 0])], |e, w, case| {
            let first = e.mem.alloc(8);
            let second = e.mem.alloc(8);
            let held = crime(e);
            e.mem.set_u32(first, held);
            e.mem
                .set_u32(first + 4, if case.word(0) == 2 { second } else { 0 });
            set_answer(e, CRIME_LIST, if case.word(0) == 0 { 0 } else { first });
            vec![w.actor]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_cbd0, actor_p6b::add_crime(Ptr, Ptr)))
        .on_world(
            &[Input::Of(&[0x4120_0000, 0x7fc0_0000, 0x8000_0000])],
            |e, w, case| {
                let crime = crime(e);
                e.mem.set_u32(crime + 0x34, case.word(0));
                vec![w.actor, crime]
            },
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_cc60, actor_p6b::copy_word_34(Ptr, Ptr) -> Ptr))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[0x1234_5678])], |e, _, case| {
            let crime = crime(e);
            e.mem.set_u32(crime + 0x34, case.word(0));
            let out = e.mem.alloc(4);
            vec![crime, out]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p6_radiation_and_fades() {
    // The state byte, the actor value against the limit 100, a current package and its two flags.
    Diff::new(entry!(
        0x008b_cc80,
        actor_p6b::should_avoid_radiation(Ptr) -> bool
    ))
    .on_world(
        &[
            Input::Flag,
            Input::Of(&[0x4120_0000, 0x4348_0000, 0x7fc0_0000]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ],
        |e, w, case| {
            e.mem.set_u8(w.actor + 0x104, case.word(0) as u8);
            answer(e, w.actor + 0xa4, 0xc, case.word(1));
            let current = package(e, case.word(2));
            set_answer(e, PACKAGE, current);
            set_answer(e, PACK_FLAG, case.word(3));
            set_answer(e, BEHAVIOR_FLAG, case.word(4));
            vec![w.actor]
        },
    )
    .run()
    .assert_same();
    // No process, process type 0, process type 1.
    Diff::new(entry!(0x008b_cd20, actor_p6b::fade_in(Ptr)))
        .fade()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_cd60, actor_p6b::fade_out(Ptr)))
        .fade()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_cda0, actor_p6b::fade_value(Ptr) -> f32))
        .fade()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_cdd0, actor_p6b::process_fade_value(Ptr) -> f32))
        .on_world(&[Input::Of(&[0x3f00_0000, 0x7fc0_0001])], |e, w, case| {
            e.mem.set_u32(w.process + 0x3ec, case.word(0));
            vec![w.process]
        })
        .run()
        .assert_same();
}

/// A ragdoll controller (`bInitRagdollAnim` +0x42 set).
fn ragdoll(e: &mut Engine) -> u32 {
    let ragdoll = e.mem.alloc(0x300);
    e.mem.set_u8(ragdoll + 0x42, 1);
    ragdoll
}

#[test]
fn actor_p6_ragdoll_update_and_controller_flags() {
    Diff::new(entry!(0x008b_d550, actor_p6b::ragdoll_range() -> f32))
        .on_world(&[Input::Of(&[0x4396_0000, 0x7fc0_0001])], |e, _, case| {
            e.mem.set_u32(RAGDOLL_RANGE + 4, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_d570, actor_p6b::set_ease_out(Ptr, u8)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Flag], |e, _, case| vec![ragdoll(e), case.word(0)])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_d5c0, actor_p6b::ease_out(Ptr) -> u8))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Flag], |e, _, case| {
            let ragdoll = ragdoll(e);
            e.mem.set_u8(ragdoll + 0x43, case.word(0) as u8);
            vec![ragdoll]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_d5e0, actor_p6b::set_face_value(Ptr, u32)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Of(&[0x011a_9ea4])], |e, _, case| {
            vec![ragdoll(e), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_d610, actor_p6b::set_byte_243(Ptr, u8)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Flag], |e, _, case| vec![ragdoll(e), case.word(0)])
        .run()
        .assert_same();
    // Each input's first value is the path through to the mover's feedback switches; the others
    // turn off one step each.
    Diff::new(entry!(
        0x008b_cdf0,
        actor_p6b::ragdoll_update(Ptr, u8, u32) -> bool
    ))
    .max_cases(64)
    .on_world(
        &[
            // 0: the controller initialised, not, none. 1: `update`.
            Input::Of(&[2, 1, 0]),
            Input::Flag,
            // 2: the player another actor; the actor in third person; in first person.
            Input::Of(&[0, 1, 2]),
            // 3: the 3D near, far, none. 4: the eye from the player's eye level, 011e07d4, 011e07d0.
            Input::Of(&[0, 1, 2]),
            Input::Of(&[2, 0, 1]),
            // 5: `00524d10`, 6: the ragdoll active, 7: easing out, 8: slot 0x22c, 9: +0xb2.
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            // 10: the mover's flags. 11: no animation, no sub-object, playing, kinds 0xe3, 0xf2,
            // 0x10.
            Input::Of(&[0, 1, 0x8501]),
            Input::Of(&[5, 0, 1, 2, 3, 4]),
            // 12: slot 0x214, 13: `00c78090`, 14: slot 0x364, 15: the HUD mode, 16: face data.
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[4, 0]),
            Input::Flag,
            // 17: the process kind, 18: its word +0x28, 19: its mover's +0x34 (99: no mover),
            // 20: +0x28e, 21: +0xb3.
            Input::Of(&[10, 5, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[2, 0, 99]),
            Input::Flag,
            Input::Flag,
        ],
        |e, w, case| {
            let ragdoll = ragdoll(e);
            e.mem.set_u8(ragdoll + 0x42, u8::from(case.word(0) == 2));
            e.mem
                .set_u32(w.actor + 0xac, if case.word(0) == 0 { 0 } else { ragdoll });
            if case.word(2) != 0 {
                e.mem.set_u32(PLAYER, w.actor);
            }
            set_answer(e, THIRD_PERSON, u32::from(case.word(2) != 2));
            let scene = e.mem.alloc(0x40);
            let bound = e.mem.alloc(0x10);
            set_point(e, bound, [12.0, 24.0, 36.0]);
            e.mem.set_f32(bound + 0xc, 8.0);
            e.mem.set_u32(scene + 0x20, bound);
            answer(e, w.actor, 0x1d0, if case.word(3) == 2 { 0 } else { scene });
            set_answer(
                e,
                LENGTH,
                if case.word(3) == 0 {
                    0x4120_0000
                } else {
                    0x447a_0000
                },
            );
            let source = e.mem.alloc(0x100);
            set_point(e, source + 0x8c, [5.0, 6.0, 7.0]);
            match case.word(4) {
                0 => e.mem.set_u32(EYE_SOURCE_A, source),
                1 => e.mem.set_u32(EYE_SOURCE_B, source),
                _ => {}
            }
            set_answer(e, PLAYER_TEST, case.word(5));
            set_answer(e, RAGDOLL_ACTIVE, case.word(6));
            e.mem.set_u8(ragdoll + 0x43, case.word(7) as u8);
            answer(e, w.actor, 0x22c, case.word(8));
            e.mem.set_u8(ragdoll + 0xb2, case.word(9) as u8);
            let mover = e.mem.u32(w.actor + 0x190);
            answer(e, mover, 0x20, case.word(10));
            let animation = e.mem.alloc(0x10);
            let sub = e.mem.alloc(0x10);
            let shape = case.word(11);
            answer(e, w.actor, 0x1e4, if shape == 0 { 0 } else { animation });
            set_answer(e, SUB_OBJECT, if shape == 1 { 0 } else { sub });
            set_answer(e, STATE_TEST, u32::from(shape == 2));
            set_answer(e, GROUP_KIND, [0, 0, 0, 0xe3, 0xf2, 0x10][shape as usize]);
            answer(e, w.actor, 0x214, case.word(12));
            set_answer(e, RAGDOLL_BUSY, case.word(13));
            answer(e, w.actor, 0x364, case.word(14));
            e.mem.set_u32(HUD_MODE + 8, case.word(15));
            let face = object(e, 0x10);
            answer(
                e,
                w.process,
                0x144,
                if case.word(16) == 0 { 0 } else { face },
            );
            answer(e, w.process, 0x4bc, case.word(17));
            e.mem.set_u32(w.process + 0x28, case.word(18));
            let process_mover = e.mem.alloc(0x40);
            e.mem.set_u32(process_mover + 0x34, case.word(19));
            e.mem.set_u32(
                w.process + 0x2e4,
                if case.word(19) == 99 {
                    0
                } else {
                    process_mover
                },
            );
            e.mem.set_u8(ragdoll + 0x28e, case.word(20) as u8);
            e.mem.set_u8(ragdoll + 0xb3, case.word(21) as u8);
            vec![w.actor, case.word(1), 0x0bad_5eed]
        },
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p6_fade_skins_subobject_and_fire_node() {
    // A skin, its slot 0x34, a shader property, children (one of them null), the alpha.
    Diff::new(entry!(0x008b_d630, actor_p6b::fade_skins(Ptr, Ptr, f32)))
        .control_words(&[OTHER_THREADS])
        .on_world(
            &[
                Input::Flag,
                Input::Of(&[0, 1]),
                Input::Flag,
                Input::Flag,
                Input::Of(&[0x3f00_0000, 0x7fc0_0001]),
            ],
            |e, w, case| {
                let skin = object(e, 0x10);
                answer(e, skin, 0x34, case.word(1));
                let property = e.mem.alloc(0x40);
                set_answer(e, PROPERTY, if case.word(2) == 0 { 0 } else { property });
                let child = object(e, 0x10);
                answer(e, child, 0x18, skin);
                let children = e.mem.alloc(0x10);
                e.mem.set_u16(children, 2);
                e.mem.set_u32(children + 4, child);
                let node = object(e, 0x10);
                answer(e, node, 0x18, if case.word(0) == 0 { 0 } else { skin });
                answer(e, node, 0xc, if case.word(3) == 0 { 0 } else { children });
                vec![w.actor, node, case.word(4)]
            },
        )
        .run()
        .assert_same();
    // The base form's part +0x30 (its slot 0x24), the actor's slot 0x21c, a process, its flag
    // 0x10000000, the extra data list's test, the actor's slot 0x1a0.
    Diff::new(entry!(0x008b_d700, actor_p6b::subobject_test(Ptr) -> u8))
        .control_words(&[OTHER_THREADS])
        .on_world(
            &[
                Input::Flag,
                Input::Flag,
                Input::Flag,
                Input::Flag,
                Input::Flag,
                Input::Flag,
            ],
            |e, w, case| {
                let base = e.mem.alloc(0x40);
                let vt = vtable(e);
                e.mem.set_u32(base + 0x30, vt);
                answer(e, base + 0x30, 0x24, case.word(0));
                set_answer(e, BASE, base);
                answer(e, w.actor, 0x21c, case.word(1));
                if case.word(2) == 0 {
                    e.mem.set_u32(w.actor + 0x68, 0);
                }
                e.mem.set_u32(
                    w.block + 0x44,
                    if case.word(3) == 0 {
                        0x0fff_ffff
                    } else {
                        0x1000_0000
                    },
                );
                e.mem.set_u32(w.process + 0x2c, w.block);
                set_answer(e, EXTRA_TEST, case.word(4));
                answer(e, w.actor, 0x1a0, case.word(5));
                vec![w.actor + 0x94]
            },
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e180, actor_p6b::set_fire_node(Ptr, u32)))
        .control_words(&[OTHER_THREADS])
        .on_world(&[Input::Flag], |e, w, case| {
            if case.word(0) == 0 {
                e.mem.set_u32(w.actor + 0x68, 0);
            }
            vec![w.actor, 0x0bad_f1e0]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_p6_vats_rays() {
    // The hits each cast finds; the first hit the actor's or another's, with a second object or
    // not; the debug line; the heading's offset.
    Diff::new(entry!(
        0x008b_d830,
        actor_p6b::vats_area_free(Ptr, u32, f32) -> f32
    ))
    .max_cases(24)
    .on_world(
        &[
            Input::Of(&[3, 1, 0]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x3fc0_0000]),
        ],
        |e, w, case| {
            let first = if case.word(1) == 1 { w.other } else { w.actor };
            hits(
                e,
                &[
                    (first, case.word(2), 0.25),
                    (w.other, 0, 0.5),
                    (w.other, 1, 0.9),
                ],
            );
            hit_counts(e, [case.word(0); 4]);
            e.mem.set_u8(DEBUG_SETTING + 4, case.word(3) as u8);
            vec![w.actor, 0x0bad_0001, case.word(4)]
        },
    )
    .run()
    .assert_same();
    // 0: a target, 1: its 3D (2: without a bound), 2: the step count, 3: the hits each cast finds
    // (none, three, one then none), 4: the first hit's reference (the target, a blocker, a
    // blocker its slot 0x100 holds for, none), 5: its fraction, 6: the distance to the target,
    // 7: the debug lines.
    Diff::new(entry!(
        0x008b_dbd0,
        actor_p6b::vats_target_visible(Ptr, Ptr, f32) -> f32
    ))
    .max_cases(48)
    .on_world(
        &[
            Input::Flag,
            Input::Of(&[1, 0, 2]),
            Input::Of(&[0x4000_0000, 0, 0x7fc0_0000]),
            Input::Of(&[1, 2, 0]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Flag,
            Input::Of(&[0x4120_0000, 0x459c_4000]),
            Input::Of(&[0, 1]),
        ],
        |e, w, case| {
            let target = object(e, 0x100);
            let scene = e.mem.alloc(0x40);
            let bound = e.mem.alloc(0x10);
            set_point(e, bound, [100.0, 0.0, 50.0]);
            e.mem.set_f32(bound + 0xc, 16.0);
            if case.word(1) == 1 {
                e.mem.set_u32(scene + 0x20, bound);
            }
            answer(e, target, 0x1d0, if case.word(1) == 0 { 0 } else { scene });
            e.mem.set_u32(STEP_COUNT + 4, case.word(2));
            hit_counts(
                e,
                match case.word(3) {
                    0 => [0; 4],
                    1 => [3; 4],
                    _ => [1, 0, 0, 0],
                },
            );
            let blocker = object(e, 0x10);
            answer(e, blocker, 0x100, u32::from(case.word(4) == 2));
            let first = match case.word(4) {
                0 => target,
                3 => 0,
                _ => blocker,
            };
            let fraction = if case.word(5) == 1 { 0.25 } else { 0.9 };
            hits(
                e,
                &[(first, 1, fraction), (blocker, 0, 0.5), (blocker, 1, 0.9)],
            );
            set_answer(e, LENGTH, case.word(6));
            e.mem.set_u8(DEBUG_SETTING + 4, case.word(7) as u8);
            vec![
                w.actor,
                if case.word(0) == 0 { 0 } else { target },
                0x3f00_0000,
            ]
        },
    )
    .run()
    .assert_same();
}

/// The cached values: 0 no process, 1 a process without a block, 2 a block with no flag set, 3 a
/// block with every flag set.
fn cached(e: &mut Engine, w: &World, shape: u32) {
    match shape {
        0 => e.mem.set_u32(w.actor + 0x68, 0),
        1 => {}
        _ => {
            e.mem.set_u32(w.process + 0x2c, w.block);
            e.mem
                .set_u32(w.block + 0x44, if shape == 2 { 0 } else { u32::MAX });
        }
    }
}

#[test]
fn actor_p6_cached_values() {
    Diff::new(entry!(0x008b_e1b0, actor_p6b::radius(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e280, actor_p6b::width(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e350, actor_p6b::length(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e420, actor_p6b::forward_length(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e600, actor_p6b::weapon_dps(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e6d0, actor_p6b::healing_rate(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e7a0, actor_p6b::endurance(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e870, actor_p6b::perception_condition(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e940, actor_p6b::eye_level(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ea10, actor_p6b::aggression(Ptr) -> u32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_eae0, actor_p6b::assistance(Ptr) -> u32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ebb0, actor_p6b::medicine_mult(Ptr) -> f32))
        .cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e220, actor_p6b::process_radius(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e2f0, actor_p6b::process_width(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e3c0, actor_p6b::process_length(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e490, actor_p6b::process_forward_length(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e5a0, actor_p6b::process_paralysis(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e670, actor_p6b::process_weapon_dps(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e740, actor_p6b::process_healing_rate(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e810, actor_p6b::process_endurance(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e8e0, actor_p6b::process_perception_condition(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_e9b0, actor_p6b::process_eye_level(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ea80, actor_p6b::process_aggression(Ptr, Ptr) -> u32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_eb50, actor_p6b::process_assistance(Ptr, Ptr) -> u32))
        .process_cached_getter()
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_ec20, actor_p6b::process_medicine_mult(Ptr, Ptr) -> f32))
        .process_cached_getter()
        .run()
        .assert_same();
}
