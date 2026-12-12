//! `Actor`'s locomotion (`engine_typed::ai::actor_locomotion`, `actor_p5.rs`) against its
//! translations: the move delta with the controller state's test, the locomotion lists' load and
//! reload, the reload when the wanted kinds differ and the hurt test.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that answer a word each; its
//! process, visibility flags, form flags, z angle, loaded 3D, magic target and base form), its
//! process (stand-in slots, its level word, a character controller with a state at +0x410), the
//! player (the actor itself for some seeds, with its sleep time and first-person animation), the
//! exe's path pieces and globals, and model paths and sequence names built in guest memory. The
//! string routines are stand-ins that work on guest memory; the model loader's, the animations'
//! and the other callees that no family holds are stand-ins that answer the seed's word, and the
//! translations or typed versions of the rest run.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, OTHER_THREADS};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_locomotion, AI};
use engine_typed::dispatch::DISPATCH;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::FORMS;
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::scene::SCENE;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers, one word a tag.
const ANSWERS: u32 = 0x0300_0000;
const SEEDS: [u32; 40] = seeds();

const fn seeds() -> [u32; 40] {
    let mut s = [0u32; 40];
    let mut i = 0;
    while i < 40 {
        s[i] = i as u32 + 1;
        i += 1;
    }
    s
}

const PLAYER: u32 = 0x011d_ea3c;
const DEFAULT_LOCATION: u32 = 0x011f_426c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const FIRST_PERSON_MODEL: u32 = 0x011c_dd78;
const LIST_OPTIONS: u32 = 0x0118_a838;
/// The exe's path pieces and the names searched for.
const PATH_PIECES: [(u32, &str); 9] = [
    (0x0101_7114, "\\Locomotion\\"),
    (0x0101_70f8, "Hurt\\"),
    (0x0108_4f20, "Toddler\\"),
    (0x0101_70ec, "IdleAnims"),
    (0x0108_4f0c, "\\Locomotion\\Child\\"),
    (0x0108_4ef8, "\\Locomotion\\Female\\"),
    (0x0108_4ee4, "\\Locomotion\\Male\\"),
    (0x0108_4f34, "Child\\"),
    (0x0108_4f2c, "Female\\"),
];

/// The stand-ins' tags.
const TODDLER: u32 = 0;
const GROUP_INDEX: u32 = 1;
const LIST: u32 = 2;
const HEAD: u32 = 3;
const MODEL: u32 = 4;
const SEQUENCES: u32 = 5;
const PRESENT: u32 = 6;
const FOUND: u32 = 7;
const NAME: u32 = 8;
/// The actor values 0x1d, 0x1e and 0x48 (as floats) at these tags.
const VALUES: u32 = 9;

/// An animation and a replacement the stand-ins take as words.
const ANIMATION: u32 = 0xa100;
const REPLACEMENT: u32 = 0x7e7e;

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

fn answering<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The magic target's slot 0xc: the actor value of `a[1]` in `ST0`.
fn actor_value(e: &mut Engine, a: &[u32]) -> Ret {
    let index = match a[1] {
        0x1d => 0,
        0x1e => 1,
        _ => 2,
    };
    Ret {
        st0: f64::from(f32::from_bits(answer_of(e, VALUES + index))),
        ..Ret::default()
    }
}

/// The C string at `at`.
fn text(e: &Engine, at: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    while bytes.len() < 0x200 {
        match e.mem.u8(at + bytes.len() as u32) {
            0 => break,
            byte => bytes.push(byte),
        }
    }
    bytes
}

fn put_text(e: &mut Engine, at: u32, bytes: &[u8]) {
    e.mem.write(at, bytes);
    e.mem.set_u8(at + bytes.len() as u32, 0);
}

/// `strcpy_s(to, size, from)`.
fn copy_text(e: &mut Engine, a: &[u32]) -> Ret {
    let from = text(e, a[2]);
    put_text(e, a[0], &from);
    ret(0)
}

/// `strcat_s(to, size, from)`.
fn append_text(e: &mut Engine, a: &[u32]) -> Ret {
    let (head, tail) = (text(e, a[0]), text(e, a[2]));
    put_text(e, a[0] + head.len() as u32, &tail);
    ret(0)
}

/// `strrchr(text, byte)`.
fn last_of(e: &mut Engine, a: &[u32]) -> Ret {
    let found = text(e, a[0]).iter().rposition(|b| u32::from(*b) == a[1]);
    ret(found.map_or(0, |at| a[0] + at as u32))
}

/// `strstr(text, piece)`.
fn find_text(e: &mut Engine, a: &[u32]) -> Ret {
    let (haystack, needle) = (text(e, a[0]), text(e, a[1]));
    let found = (0..=haystack.len().saturating_sub(needle.len()))
        .find(|at| haystack[*at..].starts_with(&needle));
    ret(found.map_or(0, |at| a[0] + at as u32))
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

fn c_string(e: &mut Engine, value: &str) -> u32 {
    let at = e.mem.alloc(value.len() as u32 + 1);
    put_text(e, at, value.as_bytes());
    at
}

/// The stand-ins and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(ANSWERS, 0x1000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0108_4000,
        0x0118_a000,
        0x011c_3000,
        0x011c_d000,
        0x011d_e000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.tls();
    e.mem.set_u64(0x0101_2060, 0);
    for (at, piece) in PATH_PIECES {
        put_text(e, at, piece.as_bytes());
    }
    for (word, value) in [0x3fc0_0000, 0x4020_0000, 0xc060_0000]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(DEFAULT_LOCATION + 4 * word as u32, value);
    }
    e.mem.set_u32(MODEL_LOADER, 0x10ad);
    for index in 0..8 {
        e.mem.set_u32(LIST_OPTIONS + 4 * index, 0x0d00 + index);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x10 0x148 0x1a0 0x1b8 0x1d0 0x1e4 0x22c 0x230 0x28c 0x390 0x44c);
    e.register(VT_FN + 0xc, actor_value);
    macro_rules! answering_at {
        ($($a:literal => $t:expr),* $(,)?) => { $( e.register($a, answering::<{ $t }>); )* };
    }
    answering_at!(
        0x0083_97d0 => TODDLER, 0x0044_6390 => GROUP_INDEX, 0x0044_7330 => LIST,
        0x0043_cc60 => HEAD, 0x0057_15d0 => MODEL, 0x0049_7280 => SEQUENCES,
        0x0043_b1b0 => NAME,
    );
    for at in [0x0044_5430, 0x0044_65f0, 0x0044_6500] {
        e.register(at, |_, _| Ret::default());
    }
    // The built list's release (`004702f0`, the scene family's) runs as itself on an empty list;
    // its `operator delete` frees nothing.
    e.register(0x00aa_4060, |_, _| Ret::default());
    e.register(0x0040_6d30, copy_text);
    e.register(0x0040_6d50, append_text);
    e.register(0x0040_ab30, last_of);
    e.register(0x00ec_7750, find_text);
    // The current sequence's lookup: the found word into the slot, presence as the answer.
    e.register(0x0049_c390, |e, a| {
        let found = answer_of(e, FOUND);
        e.mem.set_u32(a[2], found);
        ret(answer_of(e, PRESENT))
    });
    // The bip transform, the z rotation and the animation's delta: fixed floats.
    e.register(0x00c8_21b0, |e, a| {
        for (at, word) in [0x3f80_0000u32, 0xc000_0000, 0x4040_0000]
            .into_iter()
            .enumerate()
        {
            e.mem.set_u32(a[1] + 4 * at as u32, word);
        }
        Ret::default()
    });
    e.register(0x004a_0c90, |e, a| {
        for at in 0..9 {
            let word = if at % 4 == 0 { a[1] } else { 0x3f00_0000 };
            e.mem.set_u32(a[0] + 4 * at, word);
        }
        Ret::default()
    });
    e.register(0x0049_4390, |e, a| {
        for (at, word) in [0x4120_0000u32, 0, 0xbf80_0000].into_iter().enumerate() {
            e.mem.set_u32(a[1] + 4 * at as u32, word);
        }
        Ret::default()
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    state: u32,
    out: u32,
    path: u32,
    flat: u32,
}

/// Floats for the z angle: ordinary ones, a zero, a quiet and a signalling NaN.
const ANGLES: [u32; 5] = [0x3f80_0000, 0, 0xc0a0_0000, 0x7fc0_0000, 0x7f80_0001];
/// Actor values: mostly not 0, a zero of each sign, a NaN.
const VALUE_FLOATS: [u32; 6] = [
    0x3f80_0000,
    0x3f80_0000,
    0x4120_0000,
    0,
    0x8000_0000,
    0x7fc0_0000,
];

/// A world of `seed`. Every fifth seed is an actor whose state matches its loaded set.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x700);
    let process = object(e, 0x200);
    let player = if seed % 4 == 0 {
        actor
    } else {
        object(e, 0x700)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor: its process, form flags, visibility, z angle, loaded 3D and magic target.
    e.mem
        .set_u32(actor + 0x68, if seed % 7 == 3 { 0 } else { process });
    e.mem.set_u32(actor + 8, r.pick(&[0, 0x10]));
    e.mem.set_u32(actor + 0x11c, r.pick(&[7, 7, 7, 0xf, 5]));
    e.mem.set_u32(actor + 0x2c, r.pick(&ANGLES));
    let loaded = e.mem.alloc(0x20);
    e.mem.set_u32(loaded + 0x14, 0x0700_0000);
    e.mem.set_u32(actor + 0x64, r.pick(&[loaded, 0]));
    let owner = object(e, 0x10);
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    // The base form: an NPC (type 0x2a) male or female, or another form.
    let base = e.mem.alloc(0x40);
    e.mem.set_u8(base + 4, r.pick(&[0x2a, 0x2a, 0x2b]) as u8);
    e.mem.set_u32(base + 0x34, r.pick(&[0, 0, 1]));
    e.mem.set_u32(actor + 0x20, base);
    answer(e, actor, 0x1d0, r.pick(&[1, 1, 1, 1, 0]));
    answer(e, actor, 0x230, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 0, 1]));
    answer(e, actor, 0x1e4, r.pick(&[0x0600_0000, 0x0600_0000, 0]));
    answer(e, actor, 0x390, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x1a0, r.pick(&[0, 0, 1, 2]));
    // The player's sleep time and first-person animation.
    e.mem
        .set_u32(player + 0x654, r.pick(&[0, 0, 0, 1, 0xffff_ffff]));
    e.mem
        .set_u32(player + 0x690, r.pick(&[ANIMATION + 1, ANIMATION + 1, 0]));
    // The process: its controller and its state, level, object group and animation.
    let controller = e.mem.alloc(0x500);
    let state = controller + 0x410;
    e.mem.set_u8(state + 0x69, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(state + 0x6c, r.pick(&[0, 3]));
    answer(e, process, 0x28c, r.pick(&[0, controller]));
    e.mem
        .set_u32(process + 0x28, r.pick(&[0, 1, 2, 0xffff_ffff]));
    let source = e.mem.alloc(0x10);
    e.mem.set_u32(source + 8, 0x0500_0000);
    answer(e, process, 0x148, r.pick(&[0, source]));
    answer(e, process, 0x44c, r.pick(&[0, 1]));
    answer(e, process, 0x1b8, r.pick(&[ANIMATION, ANIMATION, 0]));
    // The model paths: the reference's, a given one, one without a backslash, the first person's.
    let model = c_string(e, "Meshes\\Creatures\\Dog\\skeleton.nif");
    let path = c_string(e, "Meshes\\Characters\\_Male\\skeleton.nif");
    let flat = c_string(e, "skeleton.nif");
    let first_person = c_string(e, "Meshes\\Characters\\_1stPerson\\skeleton.nif");
    set_answer(e, MODEL, r.pick(&[model, model, flat]));
    e.mem
        .set_u32(FIRST_PERSON_MODEL + 4, r.pick(&[first_person, 0]));
    // The loaded sequence: its holder (slot 0x10), the sequence and its name.
    let holder = object(e, 0x10);
    let sequence = e.mem.alloc(0x10);
    answer(e, holder, 0x10, r.pick(&[sequence, sequence, 0]));
    let names = [
        c_string(e, "Meshes\\Locomotion\\Male\\IdleAnims"),
        c_string(e, "Meshes\\Locomotion\\Hurt\\IdleAnims"),
        c_string(e, "Meshes\\Locomotion\\Child\\Female\\IdleAnims"),
        c_string(e, "Meshes\\Locomotion\\Toddler\\IdleAnims"),
    ];
    set_answer(
        e,
        NAME,
        r.pick(&[names[0], names[0], names[1], names[2], names[3], 0]),
    );
    set_answer(e, SEQUENCES, r.pick(&[0x05eb, 0x05eb, 0x05eb, 0]));
    set_answer(e, PRESENT, r.pick(&[1, 1, 1, 0]));
    set_answer(e, FOUND, r.pick(&[holder, holder, holder, 0]));
    set_answer(e, TODDLER, r.pick(&[0, 0, 1, 2]));
    set_answer(e, GROUP_INDEX, r.pick(&[0, 2, 5]));
    let list = e.mem.alloc(8);
    set_answer(e, LIST, r.pick(&[list, list, 0]));
    set_answer(e, HEAD, 0xc1c1);
    for index in 0..3 {
        let value = r.pick(&VALUE_FLOATS);
        set_answer(e, VALUES + index, value);
    }
    if seed % 5 == 1 {
        // A male adult, not hurt nor a toddler, whose loaded set names nothing.
        e.mem.set_u8(base + 4, 0x2a);
        e.mem.set_u32(base + 0x34, 0);
        answer(e, actor, 0x1a0, 0);
        answer(e, holder, 0x10, sequence);
        set_answer(e, NAME, names[0]);
        set_answer(e, SEQUENCES, 0x05eb);
        set_answer(e, PRESENT, 1);
        set_answer(e, FOUND, holder);
        set_answer(e, TODDLER, 0);
        set_answer(e, VALUES + 2, 0x3f80_0000);
        e.mem.set_u32(player + 0x690, ANIMATION + 1);
        answer(e, process, 0x1b8, ANIMATION);
    }
    let out = e.mem.alloc(0x10);
    World {
        actor,
        process,
        state,
        out,
        path,
        flat,
    }
}

type Words = fn(&mut Engine, &World, &Case) -> Vec<u32>;

/// The getters the translations call and the native callees do in place: `BGSSaveFormBuffer::
/// GetForm` (`007af430`, under the base form getter `004181e0`), and the form's type byte
/// (`00401170`) and flag test (`00461580`) under `TESActorBase::GetSex` (`005f0cc0`).
const IN_PLACE: &[u32] = &[0x007a_f430, 0x0040_1170, 0x0046_1580];

/// Every test here: the world of a seed, the families the functions reach. Only the move delta
/// computes floats (the scene family's matrix products); the rest run under one control word.
trait OnWorld {
    fn on_world(self, extra: &[Input], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, extra: &[Input], words: Words) -> Diff {
        let mut inputs = vec![Input::Of(&SEEDS)];
        inputs.extend_from_slice(extra);
        self.family(&AI)
            .family(&leaf::LEAVES)
            .family(&DISPATCH)
            .family(&EXTRA_DATA)
            .family(&FORMS)
            .family(&GAME_UPDATE)
            .family(&SCENE)
            .ignore_calls(IN_PLACE)
            .goes_by_address(&[0x0040_1030])
            .stack_bytes(0x104)
            .inputs(&inputs)
            .max_cases(96)
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w, case)
            })
    }
}

#[test]
fn actor_p5_locomotion_move_delta() {
    Diff::new(entry!(
        0x008b_7100,
        actor_locomotion::move_delta(Ptr, Ptr) -> bool
    ))
    .on_world(&[], |e, w, _| {
        e.mem.set_u32(w.actor + 0x68, w.process);
        vec![w.actor, w.out]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7320,
        actor_locomotion::controller_state_ready(Ptr) -> bool
    ))
    .on_world(&[], |_, w, _| vec![w.state])
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_locomotion_lists() {
    Diff::new(entry!(
        0x008b_73f0,
        actor_locomotion::load_locomotion(Ptr, u8, u32, u32, u32)
    ))
    .on_world(
        &[
            Input::Of(&[0, 1]),
            Input::Of(&[ANIMATION, 0]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, REPLACEMENT]),
        ],
        |_, w, case| {
            let path = [0, w.path, w.flat][case.word(3) as usize];
            vec![w.actor, case.word(1), case.word(2), path, case.word(4)]
        },
    )
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008b_7360,
        actor_locomotion::reload_locomotion(Ptr, u8, u32)
    ))
    .on_world(
        &[Input::Of(&[0, 1]), Input::Of(&[0, REPLACEMENT])],
        |_, w, case| vec![w.actor, case.word(1), case.word(2)],
    )
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
}

#[test]
fn actor_p5_locomotion_refresh() {
    Diff::new(entry!(
        0x008b_78c0,
        actor_locomotion::refresh_locomotion(Ptr, u8)
    ))
    .on_world(&[Input::Of(&[0, 1])], |_, w, case| {
        vec![w.actor, case.word(1)]
    })
    .control_words(&[OTHER_THREADS])
    .run()
    .assert_same();
    Diff::new(entry!(0x008b_7b70, actor_locomotion::is_hurt(Ptr) -> bool))
        .on_world(&[], |_, w, _| vec![w.actor])
        .control_words(&[OTHER_THREADS])
        .run()
        .assert_same();
}
