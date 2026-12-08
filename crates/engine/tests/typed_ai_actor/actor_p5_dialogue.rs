//! `engine_typed::ai::actor_dialogue` against its translations: the talker handed to the process
//! (`008b1910`), the conversation from a package (`008b19c0`) and the scripted one (`008b2170`)
//! with the package's flag test and byte setters, the animation group's play (`008b28c0`) with the
//! iron sights group and its two item tests, and the player's weapon node scale (`008b2c30`).
//!
//! The world of a seed: this actor, a partner, a talker and the player (each with its own vtable of
//! stand-in slots answering the seed's word, and a process of the same kind), a source package, an
//! item, an animation, a node, two package locations and the exe's pages. Every callee that is not
//! one of the AI family's or a leaf is a stand-in answering the seed's word (the allocations and
//! constructors answer their memory, the casts and the collision word their object), floats among
//! them NaNs. The AI's members run as themselves: the furniture test (the partner's slot 0x214 and
//! its process's furniture, by the seed), the dialogue's stop (with no sound playing), the iron
//! sights (the process's slot 0x404) and the animation group (the group the selectors make,
//! `005f2370`, by the seed's mode).

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_dialogue, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
const ANSWERS: u32 = 0x0300_0000;
const PLAYER: u32 = 0x011d_ea3c;
const SETTING_AT: u32 = ANSWERS + 0x800;
/// An actor's package the slot 0x2f4 takes (when its byte `TAKES` is set) and `009344a0` answers.
const CURRENT: u32 = 0x1f0;
const TAKES: u32 = 0x1f4;
/// The talker a process's slot 0x8c makes its slot 0x128's answer.
const LATER: u32 = 0x7f0;
/// The word `0068_38b0` reads and `0062_bc90` sets, and a collision object's kind (1 a blend
/// object, 2 an add-rotation one).
const COLLISION: u32 = 0x10;
const KIND: u32 = 8;
const BLEND: u32 = 0x0126_7e64;
const ADD_ROTATION: u32 = 0x0126_81cc;

const SEEDS: [u32; 48] = seeds();
/// The seeds enough for a byte's or a flag's getter or setter.
const FEW: &[u32] = SEEDS.split_at(12).0;

const fn seeds<const N: usize>() -> [u32; N] {
    let mut s = [0u32; N];
    let mut i = 0;
    while i < N {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

/// The tags of the stand-ins' answers.
const TALKING: u32 = 1;
const TOPIC_OWNER: u32 = 2;
const FORM_KIND: u32 = 3;
const TOPIC: u32 = 4;
const FLAG_100000: u32 = 5;
const NO_HEADTRACK: u32 = 6;
const NEW_FAILS: u32 = 7;
const MISSABLE: u32 = 8;
const LOCATION: u32 = 9;
const SECOND: u32 = 10;
const DO_NOT_CONTROL: u32 = 11;
const FOV: u32 = 12;
/// Whether the partner enters furniture.
const FURNITURE: u32 = 13;
const LIMBS: u32 = 14;
const FIRST_ITEM: u32 = 15;
const COUNT: u32 = 16;
const ITEM_VALUE: u32 = 17;
const FIRST_PERSON: u32 = 18;
/// The actor's process's iron sights (its slot 0x404).
const IRON_SIGHTS: u32 = 19;
const GROUP_MODE: u32 = 20;
const PLAYED: u32 = 21;
const TIME: u32 = 22;
const ITEM_KIND: u32 = 23;
const NODE_NAME: u32 = 24;
const NODE: u32 = 25;
const ROOT: u32 = 26;
const ANGLES: u32 = 27;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

fn tagged<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

fn tagged_float<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(answer_of(e, TAG))),
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn this_back(_: &mut Engine, a: &[u32]) -> Ret {
    ret(a[0])
}

/// `operator new` and `NiNew`: fresh memory, or null in the seeds where allocations fail.
fn allocate(e: &mut Engine, a: &[u32]) -> Ret {
    if answer_of(e, NEW_FAILS) != 0 {
        ret(0)
    } else {
        ret(e.mem.alloc(a[0]))
    }
}

/// A slot's stand-in: answers the object's word for it (as a word and as a float in `ST0`).
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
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

/// Floats: ordinary ones, zeros of both signs, a quiet and a signalling NaN.
const FLOATS: [u32; 8] = [
    0x3f80_0000,
    0,
    0x8000_0000,
    0xbfc0_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x3eaa_aaab,
];
/// Floats without NaNs (the settings a NaN angle meets).
const PLAIN_FLOATS: [u32; 5] = [0x3f80_0000, 0x4040_0000, 0, 0xbf00_0000, 0x3dcc_cccd];

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    e.map(0, 0x1000);
    for page in [0x0101_2000, 0x0118_a000, 0x011a_9000, 0x011d_e000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    for word in 0..9 {
        e.mem.set_u32(0x011a_9448 + 4 * word, 0x3f80_0000 + word);
    }
    for index in 0..4 {
        e.mem.set_u32(0x0118_a838 + 4 * index, 0x0500_0000 + index);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x28 0x48 0x90 0xfc 0x100 0x128 0x12c 0x148 0x1b8 0x1d0 0x1e4 0x214 0x22c 0x238 0x280
        0x288 0x390 0x3e4 0x404 0x424 0x428 0x44c 0x454 0x48c 0x4bc 0x4d4 0x634 0x644 0x6ec 0x6f4
        0x710);
    e.register(VT_FN + 0x8c, |e, a| {
        let later = e.mem.u32(a[0] + LATER);
        answer(e, a[0], 0x128, later);
        Ret::default()
    });
    e.register(VT_FN + 0x2f4, |e, a| {
        if e.mem.u8(a[0] + TAKES) != 0 {
            e.mem.set_u32(a[0] + CURRENT, a[1]);
        }
        Ret::default()
    });
    macro_rules! at {
        ($f:expr => $($a:literal)*) => { $( e.register($a, $f); )* };
    }
    at!(nothing => 0x0042_e060 0x0067_a1b0 0x0067_0fc0 0x0082_6b40 0x0082_6b90 0x0098_4f60
        0x0067_1d30 0x0067_1e10 0x0068_0110 0x0068_00b0 0x0040_3550 0x0067_2fc0 0x007b_3fa0
        0x0067_2aa0 0x0067_2c40 0x0067_29d0 0x0067_2b70 0x005c_8a30 0x0048_3710 0x0057_bd60
        0x00ad_8ce0 0x0079_8450 0x0067_a6b0 0x0067_f030 0x0067_f4d0 0x0067_f3c0 0x0067_f1f0
        0x0067_f110 0x0049_6080 0x00c9_0090 0x00a5_9540 0x004f_0110);
    at!(this_back => 0x009e_dd80 0x0067_ff70 0x0083_b850);
    e.register(0x005d_43c0, |_, a| ret(a[0] + 0x44));
    e.register(0x0057_4900, |_, _| ret(1));
    e.register(0x0042_e110, tagged::<TALKING>);
    e.register(0x0051_6bf0, tagged::<TOPIC_OWNER>);
    e.register(0x0040_1170, tagged::<FORM_KIND>);
    e.register(0x0067_2760, tagged::<TOPIC>);
    e.register(0x0067_a690, tagged::<FLAG_100000>);
    e.register(0x0067_2800, tagged::<NO_HEADTRACK>);
    e.register(0x0067_efd0, tagged::<MISSABLE>);
    e.register(0x0055_b980, tagged::<LOCATION>);
    e.register(0x0067_2dd0, tagged::<SECOND>);
    e.register(0x0067_27b0, tagged::<DO_NOT_CONTROL>);
    e.register(0x0067_2850, tagged_float::<FOV>);
    e.register(0x0083_b9a0, tagged::<FIRST_ITEM>);
    e.register(0x0067_6280, tagged::<COUNT>);
    e.register(0x0050_8070, tagged_float::<ITEM_VALUE>);
    e.register(0x0095_0a60, tagged::<FIRST_PERSON>);
    e.register(0x0049_4740, tagged::<PLAYED>);
    e.register(0x0045_3700, tagged_float::<TIME>);
    e.register(0x0044_6390, tagged::<ITEM_KIND>);
    e.register(0x008d_6970, tagged::<NODE_NAME>);
    e.register(0x004a_ae30, tagged::<NODE>);
    e.register(0x0043_fcd0, tagged::<ROOT>);
    e.register(0x0040_3e20, |_, _| ret(SETTING_AT));
    e.register(0x0093_44a0, |e, a| ret(e.mem.u32(a[0] + CURRENT)));
    e.register(0x0057_3090, |e, a| ret((answer_of(e, LIMBS) >> a[1]) & 1));
    e.register(0x0040_1000, allocate);
    e.register(0x00aa_13e0, allocate);
    // The animation groups: a group's type is the group plus 0x3b; the attack groups are those
    // divisible by 4, the aim ones 1 above, the iron sights types those divisible by 3.
    e.register(0x005f_2540, |_, a| ret(u32::from(a[0] % 4 == 0)));
    e.register(0x005f_2630, |_, a| ret(u32::from(a[0] % 4 == 1)));
    e.register(0x005f_2750, |_, a| ret(u32::from(a[0] % 3 == 0)));
    e.register(0x005f_2440, |_, a| ret((a[0] & 0xffff) + 0x3b));
    e.register(0x005f_2370, |e, a| {
        let group = a[2];
        ret(match answer_of(e, GROUP_MODE) {
            0 => group.wrapping_sub(0x3b) & 0xffff,
            1 => group.wrapping_sub(0x3e) & 0xffff,
            2 => 0xff,
            _ => 0x1234,
        })
    });
    e.register(0x0049_5740, |e, a| {
        ret(match answer_of(e, GROUP_MODE) {
            0 | 1 => a[1],
            2 => 0xff,
            _ => a[1] + 1,
        })
    });
    // The weapon node: its collision word, the casts by the object's kind, the add-rotation
    // object's constructor, the Euler angles and the matrix product.
    e.register(0x0068_38b0, |e, a| ret(e.mem.u32(a[0] + COLLISION)));
    e.register(0x0062_bc90, |e, a| {
        e.mem.set_u32(a[0] + COLLISION, a[1]);
        Ret::default()
    });
    e.register(0x0065_3270, |e, a| {
        let (rtti, object) = (a[0], a[1]);
        let kind = if object == 0 {
            0
        } else {
            e.mem.u32(object + KIND)
        };
        let is = (rtti == BLEND && kind != 0) || (rtti == ADD_ROTATION && kind == 2);
        ret(if is { object } else { 0 })
    });
    e.register(0x00c8_ffd0, |e, a| {
        e.mem.set_u32(a[0] + KIND, 2);
        ret(a[0])
    });
    e.register(0x00a5_92c0, |e, a| {
        let angles = answer_of(e, ANGLES);
        for (i, at) in a[1..4].iter().enumerate() {
            let value = e.mem.u32(angles + 4 * i as u32);
            e.mem.set_u32(*at, value);
        }
        Ret::default()
    });
    e.register(0x0043_f8d0, |e, a| {
        for word in 0..9 {
            let value = e.mem.u32(a[0] + 4 * word) ^ e.mem.u32(a[2] + 4 * word);
            e.mem.set_u32(a[1] + 4 * word, value);
        }
        ret(a[1])
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    partner: u32,
    talker: u32,
    source: u32,
    item: u32,
    animation: u32,
    out: u32,
    location: u32,
    second: u32,
    seed: u32,
}

/// An actor of the world: its process, the package its slot 0x2f4 takes (or not).
fn new_actor(e: &mut Engine, r: &mut Rng) -> (u32, u32) {
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u8(actor + TAKES, r.pick(&[1, 1, 0]) as u8);
    for (slot, words) in [
        (0xfc, &[1u32, 0][..]),
        (0x100, &[0, 1][..]),
        (0x22c, &[0, 0, 1][..]),
    ] {
        let word = r.pick(words);
        answer(e, actor, slot, word);
    }
    for (slot, words) in [
        (0x280, &[1u32, 0][..]),
        (0x90, &[0x77, 0][..]),
        (0x4bc, &[4, 0, 4][..]),
        (0x3e4, &[0xffff_ffff, 2, 6, 7][..]),
        (0x454, &[1, 1, 1, 0][..]),
        (0x1b8, &[0x0600_0000, 0][..]),
    ] {
        let word = r.pick(words);
        answer(e, process, slot, word);
    }
    (actor, process)
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let (actor, process) = new_actor(e, &mut r);
    let (partner, partner_process) = new_actor(e, &mut r);
    let (talker, _) = new_actor(e, &mut r);
    let other = object(e, 0x200);
    let player = [actor, actor, other, partner][seed as usize % 4];
    e.mem.set_u32(PLAYER, player);
    if r.pick(&[1, 1, 1, 0]) == 0 {
        e.mem.set_u32(partner + 0x68, 0);
    }
    // The talker: its form (+0x20), the process's talk partner now and after slot 0x8c.
    let form = e.mem.alloc(0x100);
    e.mem.set_u32(talker + 0x20, form);
    let now = r.pick(&[talker, partner, 0, 0]);
    answer(e, process, 0x128, now);
    let later = r.pick(&[talker, partner, 0]);
    e.mem.set_u32(process + LATER, later);
    let talking = e.mem.alloc(0x10);
    e.mem.set_u32(talking + 0xc, r.pick(&[partner, actor, 0]));
    set_answer(e, TALKING, r.pick(&[talking, talking, 0]));
    set_answer(e, TOPIC_OWNER, r.pick(&[0, 0x0a00_0000]));
    set_answer(e, FORM_KIND, r.pick(&[0x16, 0x16, 0x2a]));
    // The source package: its flags (+0x1c), target holder (+0x30) and word +0x34.
    let source = e.mem.alloc(0x100);
    e.mem
        .set_u32(source + 0x1c, r.pick(&[0, 2, 0xfd, 0xffff_ffff]));
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(holder + 8, 0x0b00_0000);
    e.mem.set_u32(source + 0x30, holder);
    e.mem.set_u32(source + 0x34, r.pick(&[0, 5]));
    set_answer(e, TOPIC, r.pick(&[0x0c00_0000, 0]));
    for tag in [
        FLAG_100000,
        NO_HEADTRACK,
        MISSABLE,
        DO_NOT_CONTROL,
        FURNITURE,
        FIRST_ITEM,
        IRON_SIGHTS,
    ] {
        let word = r.pick(&[0, 1, 0]);
        set_answer(e, tag, word);
    }
    set_answer(e, FIRST_ITEM, r.pick(&[1, 1, 0]));
    if answer_of(e, FURNITURE) != 0 && e.mem.u32(partner + 0x68) != 0 {
        answer(e, partner, 0x214, 1);
        let furniture = e.mem.alloc(0x10);
        answer(e, partner_process, 0x4d4, furniture);
    }
    let iron_sights = answer_of(e, IRON_SIGHTS);
    answer(e, process, 0x404, iron_sights);
    set_answer(e, NEW_FAILS, u32::from(seed % 16 == 5));
    set_answer(e, LOCATION, r.pick(&[0x0d00_0000, 0]));
    set_answer(e, SECOND, r.pick(&[0x0e00_0000, 0, 0]));
    set_answer(e, FOV, r.pick(&FLOATS));
    set_answer(e, LIMBS, r.pick(&[0, 0, 2, 4, 6]));
    set_answer(e, COUNT, r.pick(&[0, 7, 1000]));
    e.mem.set_u32(SETTING_AT, r.pick(&PLAIN_FLOATS));
    // The item (its value, its flags +0x100 and +0x12c) and the animation.
    let item = object(e, 0x200);
    e.mem.set_u32(item + 8, r.pick(&[0x0f00_0000, 0]));
    e.mem.set_u8(item + 0x100, r.pick(&[0, 0x40, 0xbf]) as u8);
    e.mem.set_u32(item + 0x12c, r.pick(&[0, 0x100, 0xfeff]));
    answer(e, process, 0x148, r.pick(&[item, item, item, 0]));
    set_answer(e, ITEM_VALUE, r.pick(&FLOATS));
    let animation = e.mem.alloc(0x100);
    set_answer(e, FIRST_PERSON, r.pick(&[animation, 0x0900_0000]));
    set_answer(e, GROUP_MODE, r.pick(&[0, 0, 1, 2, 3]));
    set_answer(e, PLAYED, r.pick(&[0x99, 0]));
    // The weapon node: the gun skill cache (selector 2, never negative here), the name, the node
    // and its collision object, the angles.
    e.mem
        .set_u32(actor + 0x180, r.pick(&[0x4000_0000, 0, 0x3f00_0000]));
    set_answer(e, TIME, r.pick(&FLOATS));
    set_answer(e, ITEM_KIND, r.pick(&[0, 1, 3]));
    set_answer(
        e,
        NODE_NAME,
        r.pick(&[0x0510_0000, 0x0510_0000, 0x0510_0000, 0]),
    );
    let node = e.mem.alloc(0x20);
    let collision = e.mem.alloc(0x20);
    e.mem.set_u32(collision + KIND, r.pick(&[1, 2, 0]));
    e.mem.set_u32(node + COLLISION, r.pick(&[0, collision]));
    set_answer(e, NODE, r.pick(&[node, node, node, 0]));
    set_answer(e, ROOT, 0x0520_0000);
    let angles = e.mem.alloc(0x10);
    for i in 0..3 {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(angles + 4 * i, value);
    }
    set_answer(e, ANGLES, angles);
    World {
        actor,
        partner,
        talker,
        source,
        item,
        animation,
        out: e.mem.alloc(4),
        location: e.mem.alloc(0x10),
        second: e.mem.alloc(0x10),
        seed,
    }
}

/// The other families' typed callees, by address in these tests (stand-ins).
const BY_ADDRESS: &[u32] = &[
    0x0042_e060,
    0x0042_e110,
    0x0067_2760,
    0x0067_a690,
    0x0067_2800,
    0x0040_1000,
    0x0067_a1b0,
    0x0067_0fc0,
    0x0067_efd0,
    0x0055_b980,
    0x0067_1d30,
    0x0067_2dd0,
    0x0067_1e10,
    0x0067_ff70,
    0x0068_0110,
    0x0068_00b0,
    0x0040_3550,
    0x0067_2fc0,
    0x0067_27b0,
    0x0067_2aa0,
    0x0067_2850,
    0x0067_2c40,
    0x0067_29d0,
    0x0067_2b70,
    0x0048_3710,
    0x0093_44a0,
    0x0079_8450,
    0x0067_a6b0,
    0x0067_6280,
    0x0040_3e20,
    0x0095_0a60,
    0x005f_2540,
    0x005f_2630,
    0x005f_2750,
    0x005f_2440,
    0x005f_2370,
    0x0049_3bb0,
    0x0043_fcd0,
    0x0068_38b0,
    0x0065_3270,
    0x0043_f8d0,
];

type Words = fn(&World, &Case) -> Vec<u32>;

/// A Diff over the world of each of `seeds`, with the words `words` picks from it, under one
/// control word: [`Floats::Computed`] adds the other for the two functions that compute floats.
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], floats: Floats, words: Words) -> Diff;
}

/// Whether the function computes floats (the scripted conversation's radius, the weapon node's
/// scale) or only moves and compares them.
#[derive(PartialEq)]
enum Floats {
    Moved,
    Computed,
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], floats: Floats, words: Words) -> Diff {
        let diff = self
            .family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .inputs(&[Input::Of(seeds)])
            .max_cases(seeds.len())
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(&w, case)
            });
        if floats == Floats::Moved {
            diff.control_words(&[OTHER_THREADS])
        } else {
            diff
        }
    }
}

#[test]
fn actor_p5_dialogue_talker_and_conversation() {
    Diff::new(entry!(
        0x008b_1910,
        actor_dialogue::set_talker(Ptr, Ptr, Ptr) -> u32
    ))
    .on_world(&SEEDS, Floats::Moved, |w, _| vec![w.actor, w.talker, w.out])
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_1ff0, actor_dialogue::package_flag_2(Ptr) -> bool))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.source])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_19c0,
        actor_dialogue::start_conversation(Ptr, u32) -> bool
    ))
    .on_world(&SEEDS, Floats::Moved, |w, _| {
        vec![w.actor, if w.seed % 8 == 3 { 0 } else { w.source }]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p5_dialogue_scripted_conversation() {
    Diff::new(entry!(
        0x008b_2170,
        actor_dialogue::start_scripted_conversation(
            Ptr, Ptr, Ptr, Ptr, bool, bool, bool, u32, bool, bool
        ) -> bool
    ))
    .on_world(&SEEDS, Floats::Computed, |w, _| {
        let mut r = Rng(u64::from(w.seed).wrapping_mul(0x9e37_79b9));
        let partner = r.pick(&[w.partner, w.partner, w.partner, w.actor, 0]);
        let location = r.pick(&[w.location, 0]);
        let second = r.pick(&[w.second, 0]);
        let mut words = vec![w.actor, partner, location, second];
        for _ in 0..3 {
            words.push(r.pick(&[0, 1, 0x100]));
        }
        words.push(r.pick(&[0x0c00_0000, 0]));
        for _ in 0..2 {
            words.push(r.pick(&[0, 1]));
        }
        words
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_2860, actor_dialogue::set_byte_be(Ptr, u8)))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.source, w.seed % 3])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_2880, actor_dialogue::set_byte_bf(Ptr, u8)))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.source, w.seed % 3])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_28a0, actor_dialogue::set_byte_c0(Ptr, u8)))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.source, w.seed % 3])
        .run()
        .assert_same();
}

#[test]
fn actor_p5_dialogue_anim_group() {
    Diff::new(entry!(
        0x008b_28c0,
        actor_dialogue::play_anim_group(Ptr, u32, Ptr)
    ))
    .on_world(&SEEDS, Floats::Moved, |w, _| {
        let group = [0x40, 0x41, 0x42, 0x3c, 0xff, 0x43][w.seed as usize % 6];
        vec![w.actor, group, w.animation]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_2b60,
        actor_dialogue::iron_sights_group(Ptr, u32, i32, Ptr) -> i32
    ))
    .on_world(&SEEDS, Floats::Moved, |w, _| {
        let animation = [w.animation, 0x0900_0000][w.seed as usize % 2];
        let item = [w.item, w.item, 0][w.seed as usize % 3];
        vec![0x0700_0000, animation, 0x40 + w.seed, item]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_2bf0, actor_dialogue::sights_flag_clear(Ptr) -> bool))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.item])
        .run()
        .assert_same();
    Diff::new(entry!(0x008b_2c10, actor_dialogue::sights_word_clear(Ptr) -> bool))
        .on_world(FEW, Floats::Moved, |w, _| vec![w.item])
        .run()
        .assert_same();
}

#[test]
fn actor_p5_dialogue_weapon_node_scale() {
    Diff::new(entry!(0x008b_2c30, actor_dialogue::scale_weapon_node(Ptr)))
        .on_world(&SEEDS, Floats::Computed, |w, _| vec![w.actor])
        .run()
        .assert_same();
}
