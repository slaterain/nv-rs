//! The differential tests of `Actor`'s alert, havok weapon, weapon position and speech update
//! (`engine_typed::ai::actor_alert`, `008a50d0` to `008a6290`) against their translations.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots, each answering a word of the
//! seed's; its process or none, actor value owner, ragdoll controller, mover, emotion, speech
//! bytes, heading and parent cell), its process (a vtable of stand-ins: its package, face
//! animation data, weapon entry, weapon node, level word and bone controller), the player (the
//! actor itself for some seeds), a speaker with or without a save form, a package (its type,
//! procedure type, flags and idle actor), the package types' procedure tables, two vectors and the
//! exe's globals and constants. The AI members the functions reach run as themselves: the sound
//! by id `00933150`, the ragdoll and face step `00888970` and the mover's rotation request
//! `009dce20` (its actor's slot 0x234 says it can't move, so the request finishes at once).
//! Every other callee that is neither an AI member nor a leaf, nor a one-load translation left to
//! run (the package type, the dead byte, the parent cell, the sound handle's constructor and copy,
//! the empty `00483710`, the vector lane, the transforms' bodies, the point subtraction, the
//! angles, the bone controller `0089d620`, the node name `00891350`, the `NiPointer` assignment
//! and the mover's rotating test `009ddb50`), is a stand-in that answers the seed's word (as a
//! word and as a float in `ST0`).
//! Which branch a seed takes: its low bits choose the speech's speaker, `bSpeakingDone`, the save
//! form, `bSoundFileDone` and `notify`; a hash of the seed picks the rest.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::OTHER_THREADS;
use engine_typed::ai::{actor_alert, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag).
const ANSWERS: u32 = 0x0300_0000;
/// The process's word the weapon entry's slot (0x148) clears through, when it is set: how
/// `008a5340` reaches its branch without a process.
const CLEARS: u32 = 0x2f0;

const PLAYER: u32 = 0x011d_ea3c;
const PACKAGE_TYPE_TABLE: u32 = 0x011a_3ff0;

const fn seeds<const N: usize>() -> [u32; N] {
    let mut s = [0u32; N];
    let mut i = 0;
    while i < N {
        s[i] = i as u32;
        i += 1;
    }
    s
}

const SEEDS: [u32; 32] = seeds();

/// Floats: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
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
/// The floats an argument takes where the translation passes the float on without the exe's
/// `FLD`/`FSTP` (no signalling NaN: there the two differ, and the native code is the exe's).
const QUIET_FLOATS: [u32; 6] = [
    0xbf80_0000,
    0,
    0x3f00_0000,
    0x7fc0_0000,
    0x42c8_0000,
    0x3a83_126f,
];
/// The direction `004b13c0` answers (no NaN: the heading may be one, and the subtraction of two
/// NaNs picks its NaN differently in the translation's `f64`).
const DIRECTIONS: [u32; 4] = [0x3f00_0000, 0xc040_0000, 0x4000_0000, 0];
/// The angle's size (`00408840`): above one degree, below it, a NaN, one degree itself, 1.0.
const SIZES: [u32; 5] = [
    0x3f00_0000,
    0x3c23_d70a,
    0x7fc0_0000,
    0x3c8e_fa35,
    0x3f80_0000,
];
const POSITIONS: [u32; 4] = [0, 0x4120_0000, 0xc2c8_0000, 0x3f80_0000];

fn ret(word: u32) -> Ret {
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// The seed's pick from `from` for the decision `salt` (independent of the order of the picks).
fn pick(seed: u32, salt: u32, from: &[u32]) -> u32 {
    let mut x = u64::from(seed).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ u64::from(salt).wrapping_mul(0xd1b5_4a32_d192_ed03);
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    from[(x % from.len() as u64) as usize]
}

fn answered<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ANSWERS + 4 * TAG))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The slot 0x148 (the weapon entry): as [`slot`], after clearing the word the object's +0x2f0
/// names, when it names one.
fn weapon_slot(e: &mut Engine, a: &[u32]) -> Ret {
    let clears = e.mem.u32(a[0] + CLEARS);
    if clears != 0 {
        e.mem.set_u32(clears, 0);
    }
    slot::<0x148>(e, a)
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

fn block(e: &mut Engine, words: &[u32]) -> u32 {
    let at = e.mem.alloc(4 * words.len() as u32 + 4);
    for (i, w) in (0u32..).zip(words) {
        e.mem.set_u32(at + 4 * i, *w);
    }
    at
}

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    for page in [
        ANSWERS,
        0x0101_6000,
        0x0102_3000,
        0x0102_b000,
        0x0106_b000,
        0x0118_8000,
        0x011a_3000,
        0x011c_6000,
        0x011d_e000,
        0x011d_f000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x8 0x10 0x44 0xb4 0x11c 0x140 0x144 0x178 0x190 0x1d0 0x1e4 0x1e8 0x1f4 0x214 0x22c 0x230
        0x234 0x268 0x280 0x284 0x28c 0x2e8 0x2f8 0x318 0x31c 0x320 0x348 0x350 0x48c 0x718 0x770 0x774 0x778
        0x77c 0x780 0x784);
    e.register(VT_FN + 0x148, weapon_slot);
    macro_rules! answered_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, answered::<$t>); )* };
    }
    answered_at!(
        0x0064_47f0 => 1, 0x0064_63e0 => 2, 0x004a_ae30 => 3, 0x0046_1130 => 4,
        0x0070_50d0 => 6, 0x0045_3a70 => 7, 0x00ad_9060 => 8, 0x00ad_bfd0 => 9,
        0x0054_3c30 => 10, 0x0040_48e0 => 11, 0x00ad_c050 => 12, 0x00c7_48b0 => 13,
        0x004b_13c0 => 14, 0x004e_44f0 => 15, 0x0040_8840 => 16, 0x00ad_73b0 => 17,
        0x009c_9900 => 18, 0x00c5_2960 => 19, 0x00ad_8930 => 20, 0x005b_7470 => 21,
        0x0049_85f0 => 22, 0x00ad_8b60 => 23, 0x0054_baf0 => 24, 0x0055_2490 => 25,
        0x0087_b6b0 => 26, 0x004a_de00 => 27, 0x004b_5260 => 28, 0x0065_3270 => 29,
        0x00c8_9050 => 30, 0x00c8_9540 => 31, 0x0043_7bd0 => 32, 0x00c8_91c0 => 33,
        0x00ad_8f20 => 34, 0x0070_c440 => 35, 0x0087_a730 => 36, 0x0043_d4d0 => 37,
        0x0040_fc90 => 38, 0x0044_edb0 => 39, 0x0093_44a0 => 40, 0x0044_1110 => 41,
        0x0043_fcd0 => 42, 0x0049_3930 => 43, 0x00ad_8830 => 44, 0x00c7_d630 => 45,
        0x0049_55a0 => 46, 0x0049_5be0 => 47,
    );
    // The point transformed (`00524c40`, `thiscall(this, out, point)`): the point copied to `out`.
    e.register(0x0052_4c40, |e, a| {
        for at in [0u32, 4, 8] {
            let word = e.mem.u32(a[2] + at);
            e.mem.set_u32(a[1] + at, word);
        }
        ret(a[1])
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    speaker: u32,
    package: u32,
    vectors: u32,
    result: u32,
}

/// A world of `seed`; the actor has its process when `with_process` says so, or for three seeds of
/// four.
fn world(e: &mut Engine, seed: u32, with_process: bool) -> World {
    stand_ins(e);
    let p = |salt: u32, from: &[u32]| pick(seed, salt, from);
    let bit = |n: u32| (seed >> n) & 1;
    let actor = object(e, 0x200);
    let process = object(e, 0x300);
    let player = if p(1, &[0, 0, 1]) == 1 {
        actor
    } else {
        object(e, 0x20)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor's fields.
    let has_process = with_process || seed % 4 != 3;
    e.mem
        .set_u32(actor + 0x68, if has_process { process } else { 0 });
    e.mem.set_u32(actor + 0xc, 0x0001_2345);
    e.mem.set_u32(actor + 0x2c, p(2, &FLOATS));
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x40, p(3, &[cell, 0]));
    e.mem.set_u8(actor + 0x7c, bit(1) as u8);
    e.mem.set_u8(actor + 0x7f, bit(3) as u8);
    let owner = object(e, 0x10);
    let owner_vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, owner_vt);
    answer(e, owner, 8, p(4, &[0, 3, 0x2a]));
    let ragdoll = e.mem.alloc(0x300);
    e.mem.set_u8(ragdoll + 0x28e, p(5, &[0, 1]) as u8);
    e.mem.set_u32(actor + 0xac, p(6, &[ragdoll, 0]));
    e.mem.set_u32(actor + 0xb4, p(7, &[8, 8, 8, 1, 5, 0]));
    e.mem.set_u8(actor + 0x104, p(8, &[0, 0, 0, 1]) as u8);
    let mover = object(e, 0x80);
    e.mem.set_u32(mover + 0x28, actor);
    e.mem.set_u32(mover + 0x6c, p(9, &[0, 0, 4]));
    e.mem
        .set_u32(actor + 0x190, p(10, &[mover, mover, mover, 0]));
    // The actor's slots: its 3D, animation, biped, position, states and speech length.
    let root = e.mem.alloc(0x10);
    answer(e, actor, 0x1d0, p(11, &[root, root, root, 0]));
    let animation = e.mem.alloc(0x10);
    answer(e, actor, 0x1e4, if seed % 8 == 5 { 0 } else { animation });
    answer(e, actor, 0x1e8, 0x0b1d);
    let own = block(
        e,
        &[p(12, &POSITIONS), p(13, &POSITIONS), p(14, &POSITIONS)],
    );
    answer(e, actor, 0x1f4, own);
    answer(e, actor, 0x214, p(15, &[0, 0, 0, 1]));
    answer(e, actor, 0x22c, p(16, &[0, 0, 0x100, 1]));
    answer(e, actor, 0x230, p(17, &[0, 0, 1]));
    answer(e, actor, 0x234, 1);
    answer(e, actor, 0x284, p(18, &[0x4040_0000, 0x7fc0_0000, 0]));
    answer(e, actor, 0x2e8, p(19, &[0, 0, 0x100, 1]));
    if player != actor {
        let position = block(
            e,
            &[p(35, &POSITIONS), p(36, &POSITIONS), p(37, &POSITIONS)],
        );
        answer(e, player, 0x1f4, position);
    }
    // The package and the process.
    let package = e.mem.alloc(0x100);
    e.mem.set_u32(package + 0x18, p(20, &[0xffff_ffff, 0, 1]));
    e.mem
        .set_u32(package + 0x1c, p(21, &[0, 0x1_0000, 0x1_0001, 0xfffe_ffff]));
    e.mem
        .set_u8(package + 0x20, p(22, &[0x1c, 0x1c, 0x18, 0x15, 3]) as u8);
    e.mem.set_u32(package + 0x94, p(23, &[0, 5]));
    answer(e, process, 0x22c, p(24, &[package, package, 0]));
    answer(e, process, 0x280, p(25, &[0, 1, 2]));
    answer(e, process, 0x2e8, p(26, &[0, 0, 0, 1]));
    answer(e, process, 0x31c, p(27, &[0, 1, 0x100]));
    let face = object(e, 0x160);
    answer(e, process, 0x144, p(28, &[face, face, 0]));
    let weapon = e.mem.alloc(0x10);
    let entry = block(e, &[0, 0, weapon]);
    answer(e, process, 0x148, p(29, &[entry, entry, 0]));
    let node = e.mem.alloc(0x10);
    answer(e, process, 0x190, p(30, &[node, node, 0]));
    answer(e, process, 0x718, p(31, &[0, 1]));
    answer(e, process, 0x770, 0x770);
    answer(e, process, 0x77c, 0x77c);
    e.mem.set_u32(process + 0x28, p(32, &[0, 0, 1]));
    let bone = e.mem.alloc(0x40);
    e.mem.set_u32(bone + 0x34, p(33, &[0, 1, 1]));
    e.mem.set_u32(process + 0x2e4, p(34, &[bone, bone, 0]));
    // The speaker (its base +8, id +0xc, name +0x10, word +0x18 and save form +0x20).
    let form = block(e, &[0, 0, 0, 0x0007_0001]);
    let speaker = block(
        e,
        &[
            0,
            0,
            0x0ba5,
            0x0005_0001,
            0x0a3e,
            0,
            0x18,
            0,
            [0, form][bit(2) as usize],
        ],
    );
    // The procedure tables of the package types 0 and 1.
    let first = block(e, &[0xd, 3, 0xd]);
    let second = block(e, &[3, 0xd, 3]);
    e.mem.set_u32(PACKAGE_TYPE_TABLE, first);
    e.mem.set_u32(PACKAGE_TYPE_TABLE + 4, second);
    // Two vectors, the result and a transform (rotation, translation, scale).
    let vectors = e.mem.alloc(0x20);
    for at in (0..0x20).step_by(4) {
        let word = p(100 + at, &FLOATS);
        e.mem.set_u32(vectors + at, word);
    }
    let result = e.mem.alloc(0x10);
    let transform = block(
        e,
        &[
            0x3f80_0000,
            0,
            0,
            0,
            0,
            0xbf80_0000,
            0,
            0x3f80_0000,
            0,
            0x4120_0000,
            0x4000_0000,
            0xc040_0000,
            0x4000_0000,
        ],
    );
    // The globals and the exe's constants.
    e.mem.set_u32(0x011c_6254, 0x6254);
    e.mem.set_u32(0x011c_61ec, 0x61ec);
    e.mem.set_u32(0x011d_f1a8, 0x0e1e);
    e.mem.set_u8(0x011d_fa19, 1);
    e.mem.set_u32(0x011d_ea0c, 0x0e0c);
    e.mem.set_u32(0x0101_6264, 0x3f40_0000);
    e.mem.set_u64(0x0102_3128, 0x3f91_df46_a000_0000);
    e.mem.set_u32(0x0102_b3c8, 0x4049_0fdb);
    e.mem.set_u32(0x0106_b648, 0xc049_0fdb);
    e.mem.set_u32(0x0118_8b78, 0x0e0e);
    // The stand-ins' answers.
    set_answer(e, 1, p(50, &FLOATS));
    set_answer(e, 2, p(51, &FLOATS));
    set_answer(e, 3, p(52, &[node, 0]));
    set_answer(e, 4, transform);
    set_answer(e, 6, p(53, &[0, 1, 1]));
    set_answer(e, 8, 0x0ad9);
    set_answer(e, 10, p(54, &[0, 1, 2]));
    set_answer(e, 11, 0x48e0);
    set_answer(e, 14, p(55, &DIRECTIONS));
    set_answer(e, 16, p(56, &SIZES));
    set_answer(e, 20, p(57, &[0, 1]));
    set_answer(e, 21, p(58, &[0, 1, 1]));
    set_answer(e, 22, p(59, &[0, 1, 1]));
    set_answer(e, 25, p(60, &[0, 1]));
    set_answer(e, 27, p(61, &[node, node, 0]));
    set_answer(e, 28, p(62, &[0x0c01, 0x0c01, 0]));
    set_answer(e, 29, p(63, &[0x0b0b, 0]));
    set_answer(e, 31, p(64, &[0x0ade, 0]));
    set_answer(e, 32, p(65, &[0, 0, 1]));
    let sound = block(e, &[0x0050_d000, 1, 2]);
    set_answer(e, 17, sound);
    let link = block(e, &[0x1111]);
    set_answer(e, 35, link);
    set_answer(e, 36, p(66, &[0, 1]));
    let gate = block(e, &[p(67, &[0, 0, 2])]);
    set_answer(e, 37, gate);
    set_answer(e, 38, 3);
    set_answer(e, 39, p(68, &[3, 4]));
    set_answer(e, 40, p(69, &[package, package, 0]));
    set_answer(e, 41, 0x0441);
    set_answer(e, 42, p(70, &[root, root, 0]));
    set_answer(e, 46, p(71, &[0, 1]));
    set_answer(e, 47, p(72, &[0, 1]));
    World {
        actor,
        process,
        speaker,
        package,
        vectors,
        result,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins or their translations).
const BY_ADDRESS: &[u32] = &[
    0x0041_8900,
    0x0045_3a70,
    0x0066_b0d0,
    0x0056_0d30,
    0x0047_6a80,
    0x004b_4880,
    0x0062_c250,
    0x0041_ca90,
    0x0093_44a0,
    0x0049_3bb0,
    0x008d_6f30,
    0x0041_a250,
    0x0048_3710,
    0x0046_0140,
    0x0044_1110,
    0x0043_9ef0,
    0x0040_8840,
    0x0043_0830,
    0x0049_3930,
    0x0043_fcd0,
    0x0065_3270,
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x008c_71b0,
];

/// What the mover's typed bodies do in place (`engine_typed::ai::actor_mover`): the failed
/// destination's reset and the empty `00483710`.
const IN_PLACE: &[u32] = &[0x006d_2c00, 0x0048_3710];

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

/// The common part of every Diff here (its `seeds` those whose worlds take the function's
/// different paths): the world of each of `seeds`, the further inputs `extra`
/// (every combination), and the call's words from `words`, which may change the world first.
trait OnWorld {
    fn on_world(
        self,
        seeds: &'static [u32],
        extra: &[&'static [u32]],
        with_process: bool,
        words: Words,
    ) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(
        self,
        seeds: &'static [u32],
        extra: &[&'static [u32]],
        with_process: bool,
        words: Words,
    ) -> Diff {
        let mut inputs = vec![Input::Of(seeds)];
        inputs.extend(extra.iter().map(|&w| Input::Of(w)));
        let cases = extra.iter().fold(seeds.len(), |n, w| n * w.len());
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
            .stack_bytes(0x40)
            .inputs(&inputs)
            .max_cases(cases)
            .setup(move |e, case| {
                let w = world(e, case.word(0), with_process);
                words(e, &w, case)
            })
    }
}

const BYTES: [u32; 3] = [0, 1, 0x100];

#[test]
fn actor_p4_alert_vectors_and_setters() {
    Diff::new(entry!(0x008a_50d0, actor_alert::set_lane_3(Ptr<_>, f32)))
        .on_world(&[1], &[&QUIET_FLOATS], false, |_, w, case| {
            vec![w.vectors, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_50f0,
        actor_alert::copy_xyz_from(Ptr<_>, Ptr<_>)
    ))
    .on_world(&[0], &[], false, |_, w, _| {
        vec![w.vectors, w.vectors + 0x10]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5110, actor_alert::copy_xyz(Ptr<_>, Ptr<_>)))
        .on_world(&[0], &[], false, |_, w, _| {
            vec![w.vectors + 0x10, w.vectors]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_5190, actor_alert::global_11c6254() -> u32))
        .on_world(&[1], &[], false, |_, _, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_5cf0,
        actor_alert::set_use_emotion(Ptr<_>, u8)
    ))
    .on_world(&[1], &[&BYTES], false, |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_6290,
        actor_alert::package_flag_10000(Ptr<_>) -> bool
    ))
    .on_world(&[0, 1], &[], false, |_, w, _| vec![w.package])
    .run()
    .assert_same();
}

/// A seed with a process and one without (`seed % 4 == 3`): the slots' two branches.
const PROCESS_OR_NONE: [u32; 2] = [2, 3];

fn this_only(_: &mut Engine, w: &World, _: &Case) -> Vec<u32> {
    vec![w.actor]
}

fn with_byte(_: &mut Engine, w: &World, case: &Case) -> Vec<u32> {
    vec![w.actor, case.word(1)]
}

#[test]
fn actor_p4_alert_process_slots() {
    Diff::new(entry!(
        0x008a_51a0,
        actor_alert::process_slot_77c(Ptr<_>) -> u32
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&PROCESS_OR_NONE, &[], false, this_only)
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5230, actor_alert::process_slot_784(Ptr<_>)))
        .control_words(&[OTHER_THREADS])
        .on_world(&PROCESS_OR_NONE, &[], false, this_only)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_5270,
        actor_alert::process_slot_770(Ptr<_>) -> u32
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&PROCESS_OR_NONE, &[], false, this_only)
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5300, actor_alert::process_slot_778(Ptr<_>)))
        .control_words(&[OTHER_THREADS])
        .on_world(&PROCESS_OR_NONE, &[], false, this_only)
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_5e80, actor_alert::get_alert(Ptr<_>) -> u8))
        .control_words(&[OTHER_THREADS])
        .on_world(&PROCESS_OR_NONE, &[], false, this_only)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008a_51f0,
        actor_alert::process_slot_780(Ptr<_>, u32)
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&PROCESS_OR_NONE, &[&BYTES], false, with_byte)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_52c0,
        actor_alert::process_slot_774(Ptr<_>, u32)
    ))
    .control_words(&[OTHER_THREADS])
    .on_world(&PROCESS_OR_NONE, &[&BYTES], false, with_byte)
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5e40, actor_alert::set_alert(Ptr<_>, u8)))
        .control_words(&[OTHER_THREADS])
        .on_world(&PROCESS_OR_NONE, &[&BYTES], false, with_byte)
        .run()
        .assert_same();
}

#[test]
fn actor_p4_alert_package_tests() {
    Diff::new(entry!(
        0x008a_6170,
        actor_alert::package_is_18(Ptr<_>) -> bool
    ))
    .on_world(&[0, 1, 2], &[], false, |_, w, _| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_61b0, actor_alert::is_alarmed(Ptr<_>) -> bool))
        .on_world(&[0, 1, 3, 6], &[], false, |_, w, _| vec![w.actor])
        .run()
        .assert_same();
    Diff::new(entry!(0x008a_6210, actor_alert::is_waiting(Ptr<_>) -> bool))
        .on_world(&[0, 1, 2], &[], true, |_, w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn actor_p4_alert_weapon_position_and_face() {
    Diff::new(entry!(
        0x008a_5340,
        actor_alert::weapon_position(Ptr<_>, Ptr<_>, u8) -> Ptr
    ))
    .on_world(&[2, 3, 7], &[&[0, 0x101], &[0, 1]], true, |e, w, case| {
        // The process gone once the weapon entry is asked: the `"Weapon"` node's branch.
        if case.word(2) != 0 {
            e.mem.set_u32(w.process + CLEARS, w.actor + 0x68);
        }
        vec![w.actor, w.result, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5530, actor_alert::face_fade(Ptr<_>)))
        .on_world(&[0, 3, 9], &[], false, |_, w, _| vec![w.actor])
        .run()
        .assert_same();
}

#[test]
fn actor_p4_alert_havok_weapon() {
    Diff::new(entry!(
        0x008a_5eb0,
        actor_alert::set_havok_weapon(Ptr<_>) -> u32
    ))
    .on_world(&[0, 2, 3, 8, 10, 16, 24, 26, 30], &[], false, |_, w, _| {
        vec![w.actor]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_5f20,
        actor_alert::set_havok_weapon_mode(Ptr<_>, u8) -> u32
    ))
    .on_world(
        &[0, 2, 3, 8, 10, 16, 24, 26, 30],
        &[&[0, 1]],
        false,
        |_, w, case| vec![w.actor, case.word(1)],
    )
    .run()
    .assert_same();
}

#[test]
fn actor_p4_alert_frame_updates() {
    Diff::new(entry!(
        0x008a_5580,
        actor_alert::speech_update(Ptr<_>, f32, Ptr<_>, u8)
    ))
    .on_world(
        &[1, 3, 5, 8, 17, 20, 23, 24, 27, 37, 43, 48, 52, 63],
        &[],
        true,
        |_, w, case| {
            let seed = case.word(0);
            vec![
                w.actor,
                pick(seed, 90, &QUIET_FLOATS),
                [0, w.speaker][(seed & 1) as usize],
                [0, 1, 0x100, 0x101][((seed >> 4) & 3) as usize],
            ]
        },
    )
    .run()
    .assert_same();
    Diff::new(entry!(0x008a_5d10, actor_alert::frame_update(Ptr<_>, f32)))
        .on_world(&SEEDS, &[], true, |_, w, case| {
            vec![w.actor, pick(case.word(0), 91, &QUIET_FLOATS)]
        })
        .run()
        .assert_same();
}
