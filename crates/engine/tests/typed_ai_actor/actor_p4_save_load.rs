//! The differential tests of `Actor`'s older save and load of the save/load game and the steps
//! beside them (`engine_typed::ai::actor_save_load`) against their translations: the followers'
//! procedure reset, the save size, the save, the load, the revert, the init load and finish init
//! load, the state test of a load and the change flag step after a load buffer.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots answering a word each, as an
//! int and as a float; its process, base form, parent cell, forms, effect holder, held object,
//! magic target, life state, form flags and its two saved lists of 0 to 3 entries), its process
//! (slots answering its package, animation, face data, knock state and a float), the player (the
//! actor for some seeds), two forms (the second one no cast finds), a record and the save/load
//! game (its position in a small buffer, revert state, version and records). `MobileObject`'s
//! parts, the alpha update and the cast powers' deletion run as themselves; the life state's set
//! is not reached (the load's actor base starts dead). Every callee that is not run as itself is
//! a stand-in answering the seed's word for it, the process classes' constructors giving the new
//! process a vtable of stand-in slots. The save/load game's writers
//! and readers move its position on by their size (or not at all, by the seed), the first form id
//! written moves it 0x10000 further for some seeds (a block too long), and the readers write the
//! seed's word, half word or byte. The list removals really remove, `__RTDynamicCast` answers a
//! world object unless it is marked as no match, and the form lookup answers the world's forms only.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{actor_save_load, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (a word per tag), the position controls, the readers' words and the
/// world's forms (a count, then the forms).
const CONTROL: u32 = 0x0300_0000;
const ADVANCE: u32 = CONTROL + 0x400;
const JUMP: u32 = CONTROL + 0x404;
const READ_4: u32 = CONTROL + 0x408;
const READ_2: u32 = CONTROL + 0x40c;
const READ_1: u32 = CONTROL + 0x410;
const FORMS: u32 = CONTROL + 0x420;
/// The save buffer's two pages: where the position starts, and 0x10000 past it.
const BUFFER: u32 = 0x0400_0000;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_LOG_VALUE: u32 = 0x011d_e4ec;
const PLAYER: u32 = 0x011d_ea3c;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const FACE_FADE: u32 = 0x0101_6264;
const BLOCK_TAG: u32 = 0x424c_4f4b;

/// Versions on each side of every threshold the code tests (0x14, 0x25, 0x32, 0x3c, 0x44, 0x45,
/// 0x61, 0x65, 0x71, 0x73, 0x7b) and of the blocks' range (0x1f to 0x59), the blocks' ones twice.
const VERSIONS: [u32; 16] = [
    0x13, 0x20, 0x31, 0x3b, 0x44, 0x59, 0x60, 0x64, 0x70, 0x72, 0x7a, 0x7b, 0x20, 0x3b, 0x44, 0x59,
];
/// Floats a slot answers: ordinary ones, zeros of both signs and a quiet NaN.
const FLOATS: [u32; 5] = [0x3f80_0000, 0, 0x8000_0000, 0xbf80_0000, 0x7fc0_0000];

/// The stand-ins' tags (each answers its word at `CONTROL + 4 * tag`; 0 answers 0).
const NONE: u32 = 0;
const MOBILE_SIZE: u32 = 1;
const PROCESS_LEVEL: u32 = 2;
const MODIFIER_SIZE: u32 = 3;
const LIST_COUNT: u32 = 4;
const CONTROLLER: u32 = 5;
const SINK: u32 = 6;
const KEY: u32 = 7;
const IN_WORLD: u32 = 8;
const WORLD: u32 = 9;
const CELL_AT: u32 = 10;
const EFFECT: u32 = 11;
const MODEL: u32 = 12;
const CLONE: u32 = 13;
const PARENT_WORLD: u32 = 14;
const NO_LIGHT: u32 = 15;
const LIGHT: u32 = 16;
const STATE_3: u32 = 17;
const GROUP: u32 = 18;
const FOLLOWERS: u32 = 19;
const THIRD_PERSON: u32 = 20;
const REFERENCE_3D: u32 = 21;
const LOADED: u32 = 22;
const PACKAGE: u32 = 23;
const BASE: u32 = 24;
const STARTS_DEAD: u32 = 25;
const FIRST_PERSON_ANIMATION: u32 = 26;
const THIRD_PERSON_ANIMATION: u32 = 27;
const PROCESS_VT: u32 = 28;

/// The other families' typed callees, by address in these tests (stand-ins, or their
/// translations).
const BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_fba0,
    0x0040_fbf0,
    0x0041_81e0,
    0x0041_ca90,
    0x0042_2700,
    0x0043_fcd0,
    0x0045_0ff0,
    0x0045_34f0,
    0x0047_c850,
    0x0048_3710,
    0x0048_39c0,
    0x0048_4ce0,
    0x0048_4d00,
    0x0048_4d20,
    0x0048_4d40,
    0x004e_af60,
    0x004f_8960,
    0x004f_d3e0,
    0x005f_0f50,
    0x0069_3d50,
    0x008d_6f30,
    0x0093_44a0,
    0x0095_0a60,
    0x00ec_43fb,
];

/// What the module reads in place: the save/load game's version (and its blocks test), position
/// and record being loaded, the save log setting's value, the extra data list and the load
/// buffer's change flags.
const IN_PLACE: &[u32] = &[
    0x0086_2110,
    0x008d_f040,
    0x0082_5c00,
    0x004f_d3c0,
    0x0040_8d60,
    0x005d_43c0,
    0x0042_8110,
    0x0042_80f0,
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(CONTROL + 4 * tag, word);
}

fn answer<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: the object's word for it, as a word and as a float in `ST0`.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    let word = e.mem.u32(vt + VT_SLOTS + SLOT);
    Ret {
        eax: word,
        st0: f64::from(f32::from_bits(word)),
        ..Ret::default()
    }
}

/// The save/load game's position moved on by `size` (when the seed moves it).
fn advance(e: &mut Engine, save_load: u32, size: u32) {
    if e.mem.u32(ADVANCE) != 0 {
        let position = e.mem.u32(save_load + 0x14);
        e.mem.set_u32(save_load + 0x14, position.wrapping_add(size));
    }
}

/// The writer (`this`, from, size).
fn write_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    advance(e, a[0], a[2]);
    ret(0)
}

/// The form id writer: the first one moves the position 0x10000 on when the seed says so.
fn write_form_id(e: &mut Engine, a: &[u32]) -> Ret {
    if e.mem.u32(JUMP) != 0 {
        e.mem.set_u32(JUMP, 0);
        let position = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, position.wrapping_add(0x1_0000));
    }
    advance(e, a[0], a[2]);
    ret(0)
}

/// The readers (`this`, to, size): the seed's word, half word or byte.
fn read_bytes(e: &mut Engine, a: &[u32]) -> Ret {
    match a[2] {
        4 => {
            let word = e.mem.u32(READ_4);
            e.mem.set_u32(a[1], word);
        }
        2 => {
            let half = e.mem.u32(READ_2) as u16;
            e.mem.set_u16(a[1], half);
        }
        1 => {
            let byte = e.mem.u32(READ_1) as u8;
            e.mem.set_u8(a[1], byte);
        }
        _ => {}
    }
    advance(e, a[0], a[2]);
    ret(0)
}

/// `LookupFormByID`: the world's forms only.
fn form_by_id(e: &mut Engine, a: &[u32]) -> Ret {
    let id = a[0];
    let count = e.mem.u32(FORMS);
    let known = id != 0 && (0..count).any(|i| e.mem.u32(FORMS + 4 + 4 * i) == id);
    ret(if known { id } else { 0 })
}

/// `__RTDynamicCast`: the object, unless its word +0x48 marks it as no match.
fn cast(e: &mut Engine, a: &[u32]) -> Ret {
    let object = a[0];
    ret(if object != 0 && e.mem.u32(object + 0x48) == 0 {
        object
    } else {
        0
    })
}

/// The list's head removed: the next node's words moved into it, or both words cleared.
fn remove_head(e: &mut Engine, a: &[u32]) -> Ret {
    let head = a[0];
    let next = e.mem.u32(head + 4);
    if next == 0 {
        e.mem.set_u32(head, 0);
    } else {
        let item = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(head, item);
        e.mem.set_u32(head + 4, after);
    }
    ret(0)
}

/// The node after `this` removed.
fn remove_after(e: &mut Engine, a: &[u32]) -> Ret {
    let gone = e.mem.u32(a[0] + 4);
    if gone != 0 {
        let after = e.mem.u32(gone + 4);
        e.mem.set_u32(a[0] + 4, after);
    }
    ret(0)
}

/// A process class's constructor: the world's process vtable in the block, the block answered.
fn construct(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = answer_of(e, PROCESS_VT);
    e.mem.set_u32(a[0], vt);
    ret(a[0])
}

/// The player's animation: the first-person one with a nonzero byte.
fn player_animation(e: &mut Engine, a: &[u32]) -> Ret {
    let tag = if a[1] & 0xff != 0 {
        FIRST_PERSON_ANIMATION
    } else {
        THIRD_PERSON_ANIMATION
    };
    ret(answer_of(e, tag))
}

/// The stand-ins and the pages read: page 0 (an empty list's end), the controls, the buffer and
/// the exe's globals.
fn stand_ins(e: &mut Engine) {
    e.map(0, 0x1000);
    e.map(CONTROL, 0x1000);
    e.map(BUFFER, 0x1000);
    e.map(BUFFER + 0x1_0000, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x011a_3000,
        0x011c_3000,
        0x011d_e000,
        0x011f_1000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u32(FACE_FADE, 0x3f40_0000);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x8 0xc 0x34 0x8c 0xb4 0xd8 0xdc 0x130 0x144 0x1b8 0x1cc 0x1d0 0x1e4 0x1f4 0x214
        0x22c 0x240 0x248 0x24c 0x27c 0x284 0x2a0 0x384 0x3f4 0x40c 0x41c 0x464 0x548 0x550 0x558
        0x560 0x564 0x56c 0x5ac 0x5b4 0x610 0x7a8);
    macro_rules! answering {
        ($($a:literal => $t:ident),* $(,)?) => { $( e.register($a, answer::<$t>); )* };
    }
    answering!(
        0x0055_e730 => MOBILE_SIZE, 0x0055_e940 => NONE, 0x0055_ec40 => NONE,
        0x0055_f240 => NONE, 0x0055_f5f0 => NONE, 0x0055_f780 => NONE, 0x0055_f5b0 => NONE,
        0x0057_1b50 => NONE, 0x0096_d450 => NONE, 0x0096_d470 => NONE, 0x0096_f400 => NONE,
        0x0086_7da0 => NONE, 0x005b_9b00 => NONE, 0x0047_0470 => NONE,
        0x0093_34b0 => PROCESS_LEVEL, 0x0093_7ab0 => MODIFIER_SIZE, 0x0093_78d0 => NONE,
        0x0093_79c0 => NONE, 0x0093_7b30 => NONE, 0x005a_e380 => LIST_COUNT,
        0x005a_e3d0 => NONE, 0x0060_47c0 => NONE, 0x005f_9e00 => NONE,
        0x0057_7330 => NONE, 0x0055_0890 => NONE, 0x0049_6940 => CONTROLLER,
        0x0053_7bd0 => SINK, 0x0049_9b70 => KEY, 0x004d_ef90 => NONE, 0x0080_fcc0 => NONE,
        0x0056_53d0 => IN_WORLD, 0x0057_5d70 => WORLD,
        0x0046_1c20 => CELL_AT, 0x0054_8230 => NONE, 0x0040_a300 => EFFECT,
        0x0048_cee0 => MODEL, 0x0081_e440 => CLONE, 0x004f_d380 => PARENT_WORLD,
        0x0052_5420 => NO_LIGHT, 0x0081_bf80 => LIGHT, 0x006e_cd40 => NONE,
        0x0043_7bd0 => STATE_3, 0x0049_4710 => GROUP,
        0x0056_59f0 => NONE, 0x0056_2140 => NONE, 0x0056_21f0 => NONE, 0x005b_5e40 => NONE,
        0x0040_1030 => NONE, 0x0042_2700 => FOLLOWERS, 0x004e_af60 => THIRD_PERSON,
        0x0043_fcd0 => REFERENCE_3D, 0x0045_0ff0 => LOADED, 0x0093_44a0 => PACKAGE,
        0x0041_81e0 => BASE, 0x005f_0f50 => STARTS_DEAD,
    );
    e.register(0x0085_79b0, write_bytes);
    e.register(0x0085_7a10, write_form_id);
    e.register(0x0085_79e0, read_bytes);
    e.register(0x0085_7aa0, read_bytes);
    e.register(0x0048_39c0, form_by_id);
    e.register(0x00ec_43fb, cast);
    e.register(0x0063_f7b0, remove_head);
    e.register(0x0090_5330, remove_after);
    e.register(0x0095_0a60, player_animation);
    e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0].max(4))));
    for constructor in [0x008d_7510, 0x0091_3fe0, 0x0092_c950, 0x0090_6dc0] {
        e.register(constructor, construct);
    }
    e.register(0x0040_6d90, |_, a| ret(a[0]));
    // `GetCurrentThreadId` and `InterlockedCompareExchange`, for the items' pool lock.
    e.register(0x00fd_f1d0, |_, _| ret(0x11));
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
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

/// A vtable of stand-in slots answering 0 (the heap's blocks come zeroed).
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

/// An object of `size` bytes with its own vtable.
fn object(e: &mut Engine, size: u32) -> u32 {
    let vt = vtable(e);
    let o = e.mem.alloc(size);
    e.mem.set_u32(o, vt);
    o
}

fn answer_vt(e: &mut Engine, vt: u32, slot: u32, word: u32) {
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

fn answer_slot(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    answer_vt(e, vt, slot, word);
}

/// A list whose first node is at `head` (two words: the item, the next node), of `items`.
fn chain(e: &mut Engine, head: u32, items: &[u32]) {
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        e.mem.set_u32(node, *item);
        if i + 1 < items.len() {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
}

/// `n` (0 to 3, by the seed) of `make`'s entries.
fn entries(r: &mut Rng, n: u32, mut make: impl FnMut(&mut Rng) -> u32) -> Vec<u32> {
    (0..n).map(|_| make(r)).collect()
}

/// The objects of a seed's world the tests hand over.
struct World {
    actor: u32,
    buffer: u32,
    flags: u32,
    extra_flags: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    // The forms (ids at +0xc; the second one no cast finds) and the records.
    let form_a = object(e, 0x60);
    let form_b = object(e, 0x60);
    e.mem.set_u32(form_a + 0xc, 0x0001_0a0a);
    e.mem.set_u32(form_b + 0xc, 0x0001_0b0b);
    e.mem.set_u32(form_b + 0x48, 1);
    e.mem.set_u32(FORMS, 2);
    e.mem.set_u32(FORMS + 4, form_a);
    e.mem.set_u32(FORMS + 8, form_b);
    let record = e.mem.alloc(0x10);
    e.mem.set_u32(record, r.pick(&[form_a, form_b]));
    e.mem.set_u32(record + 5, 0x0102_0304);
    e.mem.set_u8(record + 9, 0x55);
    // The save/load game: its position, revert state, version and records; the log setting; the
    // readers' and writers' controls.
    let save_load = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, save_load);
    e.mem.set_u32(save_load + 0x14, BUFFER + 0x10);
    e.mem.set_u32(save_load + 0x48, r.pick(&[0, 0, 1]));
    e.mem.set_u8(save_load + 0x80, r.pick(&VERSIONS) as u8);
    e.mem.set_u32(save_load + 0x84, r.pick(&[record, 0]));
    e.mem.set_u32(save_load + 0x88, r.pick(&[record, 0]));
    e.mem.set_u8(SAVE_LOG_VALUE, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(ADVANCE, r.pick(&[1, 0]));
    e.mem.set_u32(JUMP, r.pick(&[0, 1]));
    e.mem
        .set_u32(READ_4, r.pick(&[BLOCK_TAG, BLOCK_TAG, form_a, form_b, 0]));
    e.mem.set_u32(READ_2, r.pick(&[0, 0, 1, 2]));
    e.mem.set_u32(READ_1, r.pick(&[1, 2, 4, 6, 0]));
    let handler = e.mem.alloc(0x10);
    e.mem.set_u32(DATA_HANDLER, handler);
    // The process: its level, package, knock state, float, face data and animation (its fade at
    // +0x3ec read in place).
    let process = object(e, 0x400);
    e.mem.set_u32(process + 0x28, r.pick(&[1, 1, 0]));
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, r.pick(&[7, 7, 3]) as u8);
    e.mem.set_u32(package + 0x1c, r.pick(&[0, 0x20_0000]));
    answer_slot(e, process, 0x27c, r.pick(&[package, package, 0]));
    answer_slot(e, process, 0x40c, r.pick(&[0, 1, 2, 3, 4, 5]));
    answer_slot(e, process, 0x5b4, r.pick(&FLOATS));
    let face = object(e, 0x20);
    answer_slot(e, process, 0x144, r.pick(&[face, face, 0]));
    let animation = e.mem.alloc(0x20);
    answer_slot(e, process, 0x1b8, r.pick(&[animation, animation, 0]));
    let first_person = e.mem.alloc(0x20);
    let third_person = e.mem.alloc(0x20);
    set_answer(e, FIRST_PERSON_ANIMATION, r.pick(&[first_person, 0]));
    set_answer(
        e,
        THIRD_PERSON_ANIMATION,
        r.pick(&[third_person, third_person, 0]),
    );
    // The animation's node chain: the controller, its sink, the object and the node.
    set_answer(e, CONTROLLER, r.pick(&[0x0700_0000, 0x0700_0000, 0]));
    let sink = object(e, 0x20);
    set_answer(e, SINK, sink);
    set_answer(e, KEY, 0x42);
    let holder_object = object(e, 0x20);
    answer_slot(e, sink, 0x8c, r.pick(&[holder_object, holder_object, 0]));
    let node = object(e, 0x20);
    answer_slot(e, holder_object, 0xc, r.pick(&[node, node, 0]));
    // The actor.
    let actor = object(e, 0x200);
    let player = if r.pick(&[0, 0, 0, 1]) == 1 {
        actor
    } else {
        object(e, 0x40)
    };
    e.mem.set_u32(PLAYER, player);
    e.mem.set_u32(actor + 8, r.pick(&[0, 0, 0x20, 0x800]));
    let base = e.mem.alloc(0x10);
    e.mem.set_u8(base + 4, r.pick(&[0x2a, 0x2b, 0x30]) as u8);
    e.mem.set_u32(actor + 0x20, base);
    let cell = e.mem.alloc(0x10);
    e.mem.set_u32(actor + 0x40, r.pick(&[cell, 0]));
    e.mem.set_u32(actor + 0x68, r.pick(&[process, process, 0]));
    for offset in [0x70, 0xc0, 0x148] {
        e.mem.set_u32(actor + offset, r.pick(&[form_a, form_b, 0]));
    }
    let holder_vt = vtable(e);
    e.mem.set_u32(actor + 0x88, holder_vt);
    let held = object(e, 0x20);
    answer_vt(e, holder_vt, 0x34, r.pick(&[held, held, 0]));
    e.mem.set_u32(actor + 0x8c, r.pick(&[held, 0]));
    // The magic target's active effects: a reanimate effect (its word +0x4c), one no cast finds.
    let target_vt = vtable(e);
    e.mem.set_u32(actor + 0x94, target_vt);
    let reanimate = object(e, 0x60);
    e.mem.set_u32(reanimate + 0x4c, r.pick(&[0x10, 0x40]));
    let other_effect = object(e, 0x60);
    e.mem.set_u32(other_effect + 0x48, 1);
    let effects = e.mem.alloc(8);
    let n = r.pick(&[1, 2, 3]);
    let items = entries(&mut r, n, |r| r.pick(&[reanimate, other_effect, 0]));
    chain(e, effects, &items);
    answer_vt(e, target_vt, 8, r.pick(&[effects, effects, 0]));
    e.mem.set_u32(actor + 0x108, r.pick(&[0, 1, 2, 3, 4, 4, 6]));
    e.mem.set_u8(actor + 0x118, r.pick(&[0, 1]) as u8);
    // The two saved lists: +0xfc (a word and an actor's form), +0xf4 (a spell and a word).
    let n = r.pick(&[0, 1, 2, 3]);
    let words = entries(&mut r, n, |r| r.pick(&[form_a, form_b, 0, form_a]));
    let words: Vec<u32> = words
        .into_iter()
        .map(|form| {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, 0x11);
            e.mem.set_u32(entry + 4, form);
            entry
        })
        .collect();
    chain(e, actor + 0xfc, &words);
    let n = r.pick(&[0, 1, 2, 3]);
    let spells = entries(&mut r, n, |r| r.pick(&[form_a, form_b, 0, form_a]));
    let spells: Vec<u32> = spells
        .into_iter()
        .map(|form| {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, form);
            e.mem.set_u32(entry + 4, 0x22);
            entry
        })
        .collect();
    chain(e, actor + 0xf4, &spells);
    // The actor's slots: its animation, position, mode and test.
    answer_slot(e, actor, 0x1e4, r.pick(&[0, animation]));
    let position = e.mem.alloc(0xc);
    for at in [0, 4] {
        let coordinate = r.pick(&[0x4600_0000, 0xc580_0000, 0x7fc0_0000, 0]);
        e.mem.set_u32(position + at, coordinate);
    }
    answer_slot(e, actor, 0x1f4, position);
    answer_slot(e, actor, 0x214, r.pick(&[9, 0, 0]));
    answer_slot(e, actor, 0x22c, r.pick(&[0, 0, 1]));
    // The followers: one with the process, one without.
    let with_process = object(e, 0x80);
    e.mem.set_u32(with_process + 0x68, process);
    let without = object(e, 0x80);
    let followers = e.mem.alloc(0x10);
    let first = e.mem.alloc(8);
    let n = r.pick(&[1, 2, 3]);
    let items = entries(&mut r, n, |r| {
        r.pick(&[with_process, without, 0, with_process])
    });
    chain(e, first, &items);
    e.mem.set_u32(followers + 0xc, r.pick(&[first, first, 0]));
    set_answer(e, FOLLOWERS, r.pick(&[followers, followers, 0]));
    // The stand-ins' other answers.
    set_answer(e, MOBILE_SIZE, r.pick(&[0x20, 0xfff0]));
    set_answer(e, PROCESS_LEVEL, r.pick(&[0, 1, 2, 3]));
    set_answer(e, MODIFIER_SIZE, r.pick(&[0, 0x30]));
    set_answer(e, LIST_COUNT, r.pick(&[0, 2, 0x2000]));
    set_answer(e, IN_WORLD, r.pick(&[1, 1, 0]));
    set_answer(e, WORLD, r.pick(&[0x0700_0100, 0x0700_0100, 0]));
    set_answer(e, CELL_AT, r.pick(&[cell, cell, 0]));
    set_answer(e, LOADED, r.pick(&[1, 1, 0]));
    let effect = e.mem.alloc(0x40);
    set_answer(e, EFFECT, r.pick(&[effect, effect, 0]));
    set_answer(e, MODEL, r.pick(&[5, 5, 0]));
    set_answer(e, CLONE, r.pick(&[0x0700_0200, 0x0700_0200, 0]));
    set_answer(e, PARENT_WORLD, r.pick(&[form_a, form_a, 0]));
    set_answer(e, NO_LIGHT, r.pick(&[0, 0, 1]));
    set_answer(e, LIGHT, 0x0700_0300);
    set_answer(e, STATE_3, r.pick(&[0, 0, 1]));
    set_answer(e, GROUP, r.pick(&[0, 1]));
    set_answer(e, THIRD_PERSON, r.pick(&[0, 1]));
    set_answer(e, REFERENCE_3D, r.pick(&[0x0700_0400, 0x0700_0400, 0]));
    set_answer(e, PACKAGE, r.pick(&[package, 0]));
    set_answer(e, BASE, base);
    set_answer(e, STARTS_DEAD, r.pick(&[0, 1]));
    let process_vt = vtable(e);
    set_answer(e, PROCESS_VT, process_vt);
    // The load buffer's change flags (unaligned, +0x17), and the flags.
    let buffer = e.mem.alloc(0x20);
    e.mem.set_u32(
        buffer + 0x17,
        r.pick(&[0, 0x1000_0000, 0x1000_0000, 0xffff_ffff]),
    );
    let flags =
        r.pick(&[0, 0x400]) | r.pick(&[0, 0x8_0000]) | r.pick(&[0, 0x80_0000]) | r.pick(&[0, 0x20]);
    let extra_flags = r.pick(&[0, 0x20]) | r.pick(&[0, 0x400]);
    World {
        actor,
        buffer,
        flags,
        extra_flags,
    }
}

type Words = fn(&mut Engine, &World) -> Vec<u32>;

/// The common part of every Diff here (its `seeds` those whose worlds take the function's
/// different paths): the world of each of `seeds` and the call's words from
/// `words`, which may change the world first.
trait OnWorld {
    fn on_world(self, seeds: &'static [u32], words: Words) -> Diff;
}

impl OnWorld for Diff {
    fn on_world(self, seeds: &'static [u32], words: Words) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(4000)
            .inputs(&[Input::Of(seeds)])
            .max_cases(seeds.len())
            .setup(move |e, case| {
                let w = world(e, case.word(0));
                words(e, &w)
            })
    }
}

#[test]
fn actor_p4_save_load_size_and_save() {
    Diff::new(entry!(
        0x008a_9020,
        actor_save_load::save_size_old(Ptr<_>, u32) -> u16
    ))
    .on_world(&[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13], |_, w| {
        vec![w.actor, w.flags]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_9380,
        actor_save_load::save_game_old(Ptr<_>, u32)
    ))
    // 67 and 8: the blocks' tag and length, and the forms at +0xc0, +0x148 and +0x70 saved.
    .on_world(&[6, 8, 11, 30, 63, 67], |_, w| vec![w.actor, w.flags])
    .run()
    .assert_same();
}

#[test]
fn actor_p4_save_load_load() {
    // Without the 3D the life state's reset (`008acc80`) ends at its first call; with an actor base
    // that starts dead, the ragdoll's restore (`00577330`) stands for the life state's set
    // (`008a1800`).
    Diff::new(entry!(
        0x008a_9940,
        actor_save_load::load_game_old(Ptr<_>, u32, u32)
    ))
    .on_world(
        &[5, 9, 10, 11, 12, 14, 16, 19, 21, 23, 25, 49, 58],
        |e, w| {
            set_answer(e, REFERENCE_3D, 0);
            set_answer(e, STARTS_DEAD, 1);
            vec![w.actor, w.flags, w.extra_flags]
        },
    )
    .run()
    .assert_same();
    // A base that does not start dead, the life state saved only in the extra flags: the life
    // state's set (`008a1800`) is a stand-in, so this Diff runs without the AI family (its typed
    // calls by address, to their translations), on a few seeds.
    let mut by_address = BY_ADDRESS.to_vec();
    by_address.extend([0x008a_cc80, 0x0093_20e0]);
    Diff::new(entry!(
        0x008a_9940,
        actor_save_load::load_game_old(Ptr<_>, u32, u32)
    ))
    .family(&leaf::LEAVES)
    .goes_by_address(&by_address)
    .ignore_calls(IN_PLACE)
    .max_calls(4000)
    .inputs(&[Input::Of(&[1, 2, 3, 4])])
    .max_cases(4)
    .setup(|e, case| {
        let w = world(e, case.word(0));
        set_answer(e, REFERENCE_3D, 0);
        set_answer(e, STARTS_DEAD, 0);
        e.register(0x008a_1800, answer::<NONE>);
        vec![w.actor, w.flags & !0x400, w.extra_flags | 0x400]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p4_save_load_revert_and_init_loads() {
    Diff::new(entry!(
        0x008a_a210,
        actor_save_load::revert_game(Ptr<_>, u32)
    ))
    .on_world(&[2, 3, 4, 36], |_, w| vec![w.actor, w.flags])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_a4c0,
        actor_save_load::init_load_game(Ptr<_>, u32, u32)
    ))
    .on_world(&[2, 3, 4, 6, 7, 8, 11, 14, 23, 29, 36, 40], |_, w| {
        vec![w.actor, w.flags, 0x33]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_a9a0,
        actor_save_load::finish_init_load_game(Ptr<_>, u32, u32)
    ))
    .on_world(&[1, 2, 3, 7, 11, 14, 40, 59], |_, w| {
        vec![w.actor, w.flags, w.extra_flags]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_p4_save_load_followers_and_tests() {
    Diff::new(entry!(
        0x008a_8f60,
        actor_save_load::reset_followers_procedure(Ptr<_>)
    ))
    .on_world(&[1, 20, 28, 40], |_, w| vec![w.actor])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_ad40,
        actor_save_load::keeps_state_on_load(Ptr<_>, u32) -> bool
    ))
    .on_world(&[1, 2, 6, 7, 17, 42, 56], |_, w| vec![w.actor, w.flags])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008a_aee0,
        actor_save_load::clear_change_flag_without_animation(Ptr<_>, u32)
    ))
    .on_world(&[1, 2, 4], |_, w| vec![w.actor, w.buffer])
    .run()
    .assert_same();
}
