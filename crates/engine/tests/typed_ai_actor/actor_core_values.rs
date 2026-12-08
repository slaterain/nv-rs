//! Differential coverage for `engine_typed::ai::actor_core_values` (batches ai-001 and ai-002: base
//! form tests, breath timer, editor location, disposition modifiers and actor value changes).
//!
//! The world of a seed: an actor (its own vtable of stand-in slots answering a word each; its
//! process, actor value owner, cached values owner, base form record, editor location, disposition
//! modifier list, major crimes word and update byte), its base form (a vtable, and a component at
//! +0x30 with its own), its process, a second actor with its own owner and form, the player, forms
//! of the four types the code tests (an NPC, another form, a cell and a world space), the out blocks
//! and the exe's constants. Every callee the code calls by address, and every other family's typed
//! callee, is a stand-in that answers the seed's word for its tag (floats among them a NaN and both
//! zeros); the list's removal, append and clear and the frees do nothing. `_ftol2` runs as itself,
//! the C runtime's (the family named where nothing else of it stands in). The family's own
//! functions run for real on both sides: the translations call them by address. The disposition
//! score is the exception: its faction relation and weapon test stand in, with the AI family not
//! named.

use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input, MAIN_THREAD};
use engine_core::typed::leaf;
use engine_typed::ai::{actor_core_values as values, AI};
use engine_typed::crt::CRT;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The stand-ins' answers (one word a tag).
const ANSWERS: u32 = 0x0300_0000;
const SEEDS: [u32; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16];
const PLAYER: u32 = 0x011d_ea3c;
/// The C runtime's `__sse2_available` (`_ftol2`'s SSE2 path).
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;

/// Floats from the seed's picks: ordinary ones, a third (rounds), zeros of both signs, a quiet NaN
/// and one past the integer range.
const FLOATS: [u32; 11] = [
    0xbf80_0000,
    0,
    0x8000_0000,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x42c8_0000,
    0xc0c0_0000,
    0x3eaa_aaab,
    0x4f32_d05e,
    0x3fc0_0000,
];
/// Amounts for the changes: 1.5, -2.0, 0.0, -0.0, a quiet NaN, a third, -6.0, 250.0.
const AMOUNTS: [u32; 8] = [
    0x3fc0_0000,
    0xc000_0000,
    0,
    0x8000_0000,
    0x7fc0_0000,
    0x3eaa_aaab,
    0xc0c0_0000,
    0x437a_0000,
];
/// Amounts whose sums with an integer disposition are exact at either precision (`0087fb40`).
const DISPOSITION_AMOUNTS: [u32; 7] = [
    0x3fc0_0000,
    0xc000_0000,
    0,
    0x8000_0000,
    0x7fc0_0000,
    0x437a_0000,
    0xc2c8_0000,
];
const INTS: [u32; 4] = [5, 0xffff_fffd, 0, 0x7fff_ffff];
/// The actor values the changes test apart: health (0x10), 0x16 and another.
const INDICES: [u32; 3] = [0x10, 0x16, 3];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        st0: f64::from(f32::from_bits(eax)),
        ..Ret::default()
    }
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * tag)
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// A stand-in answering its tag's word (as a word and as a float in `ST0`).
fn answering<const TAG: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(answer_of(e, TAG))
}

/// A slot's stand-in: answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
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

/// A form of `kind` (its type byte at +4).
fn form(e: &mut Engine, kind: u8) -> u32 {
    let f = e.mem.alloc(0x30);
    e.mem.set_u8(f + 4, kind);
    f
}

/// The tags of the stand-ins (their addresses in [`stand_ins`]).
const BASE: u32 = 0x01;
const EXTRA_LIST: u32 = 0x02;
const ORIGINAL_BASE: u32 = 0x03;
const CAST: u32 = 0x05;
const SETTING_BYTE: u32 = 0x07;
const EXTRA_DATA: u32 = 0x11;
const RECORD: u32 = 0x15;
const POSITION: u32 = 0x1a;
const PARENT_CELL: u32 = 0x1b;
const COMPONENT: u32 = 0x25;
const OWNER_REFERENCE: u32 = 0x26;
const HIGH_ACTOR: u32 = 0x2e;
const ENTRY_POINT: u32 = 0x31;
const VALUE_FLAGS: u32 = 0x35;
const VALUE_RECORD: u32 = 0x36;
const CONTAINER_CHANGES: u32 = 0x3b;
const SETTING_FLOAT: u32 = 0x3e;

/// The tags whose answer is a float (`ST0`).
const FLOAT_TAGS: [u32; 2] = [0x14, 0x39];

/// The stand-ins and the exe's pages. With `crt` the C runtime family is named: its members run as
/// themselves (no `operator new` or `__RTDynamicCast` stand-in).
fn stand_ins(e: &mut Engine, crt: bool) {
    e.map(ANSWERS, 0x1000);
    e.map(0, 0x1000);
    for page in [0x0101_2000, 0x0101_7000, 0x011d_e000, 0x0127_0000] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x4 0x8 0xc 0x24 0x44 0x48 0x50 0x118 0x120 0x144 0x1a0 0x218 0x21c 0x294 0x2bc
        0x300 0x344 0x360 0x37c 0x38c 0x394 0x3a0 0x3a4 0x3a8 0x3ac 0x3b0 0x3b4 0x428 0x464 0x490
        0x4a0 0x4b8 0x52c);
    macro_rules! answering_at {
        ($($a:literal => $t:literal),* $(,)?) => { $( e.register($a, answering::<$t>); )* };
    }
    answering_at!(
        0x0041_81e0 => 0x01, 0x005d_43c0 => 0x02, 0x0042_16f0 => 0x03, 0x0041_8a80 => 0x04,
        0x005f_bf20 => 0x06, 0x0040_8d60 => 0x07, 0x005a_29b0 => 0x08, 0x005f_0c40 => 0x09,
        0x005f_0ba0 => 0x0a, 0x004d_1360 => 0x0c, 0x0046_1580 => 0x0e,
        0x0056_af00 => 0x0f, 0x005f_0cc0 => 0x10, 0x0041_0220 => 0x11, 0x005d_2780 => 0x12,
        0x0064_8a10 => 0x14, 0x004a_c110 => 0x15, 0x0048_cee0 => 0x16,
        0x0040_8da0 => 0x17, 0x0042_5fd0 => 0x19, 0x0043_6aa0 => 0x1a, 0x008d_6f30 => 0x1b,
        0x0057_5d70 => 0x1c, 0x005b_b4d0 => 0x1d, 0x0047_ded0 => 0x1e, 0x0090_5330 => 0x1f,
        0x0056_4db0 => 0x21, 0x005a_e3d0 => 0x22, 0x0040_1030 => 0x23, 0x0047_0470 => 0x24,
        0x005d_8a70 => 0x25, 0x0056_7790 => 0x26, 0x0047_d3d0 => 0x27, 0x0060_8d80 => 0x28,
        0x0048_bf50 => 0x29, 0x0049_3bb0 => 0x2c, 0x0097_fa10 => 0x2d,
        0x0097_0a20 => 0x2e, 0x0066_ef20 => 0x2f, 0x0064_2a60 => 0x30, 0x0093_75e0 => 0x33,
        0x0066_ee10 => 0x34, 0x0066_e920 => 0x36, 0x0066_ee50 => 0x37, 0x005b_e4d0 => 0x38,
        0x0064_8cb0 => 0x39, 0x0047_f060 => 0x3a, 0x0041_8520 => 0x3b, 0x004b_fc80 => 0x3c,
        0x0093_7480 => 0x3d, 0x0040_3e20 => 0x3e,
    );
    if !crt {
        e.register(0x00ec_43fb, answering::<CAST>);
        // `operator new`: a fresh block each call.
        e.register(0x0040_1000, |e, a| ret(e.mem.alloc(a[0])));
    }
    // The form's type byte (`00401170`).
    e.register(0x0040_1170, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    // The entry point (`005e58f0`): a word in its answer replaces the float score.
    e.register(0x005e_58f0, |e, a| {
        let word = answer_of(e, ENTRY_POINT);
        if word != 0 {
            e.mem.set_u32(a[3], word);
        }
        ret(0)
    });
    // The floor (`00404040`, `cdecl(float)`).
    e.register(0x0040_4040, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).floor()),
        ..Ret::default()
    });
    // An actor value's flags (`00406d70(index, mask)`): the seed's flag word against the mask.
    e.register(0x0040_6d70, |e, a| {
        ret(u32::from(answer_of(e, VALUE_FLAGS) & a[1] != 0))
    });
}

/// The AI members [`relation_stand_ins`] stands in, by address where the family is not named.
const RELATION_STAND_INS: &[u32] = &[0x008b_7fe0, 0x008a_16d0];

/// The disposition score's faction relation (`008b7fe0`, writing its first local) and weapon test
/// (`008a16d0`), AI members stood in where the family is not named: the relation's translation
/// calls the base form, its component's list and the extra data list by address where the native
/// reads them in place, and the score calls those itself, so no listing of them leaves both sides'
/// calls alike. Their direct branches run in their own modules' tests.
fn relation_stand_ins(e: &mut Engine) {
    e.register(0x008b_7fe0, |e, a| {
        e.mem.set_u32(a[2], 0x33);
        ret(answer_of(e, 0x2a))
    });
    e.register(0x008a_16d0, answering::<0x2b>);
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    other: u32,
    player: u32,
    component: u32,
    point: u32,
    rotation: u32,
    found: u32,
    cached: u32,
    npc: u32,
    cell: u32,
}

/// A world of `seed`.
fn world(e: &mut Engine, seed: u32, crt: bool) -> World {
    stand_ins(e, crt);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    let actor = object(e, 0x400);
    let process = object(e, 0x800);
    let owner = object(e, 0x10);
    let base = object(e, 0x120);
    let component = object(e, 0x10);
    let other = object(e, 0x400);
    let other_owner = object(e, 0x10);
    let player = object(e, 0x800);
    let high = object(e, 0x400);
    let npc = form(e, 0x2a);
    let plain = form(e, 0x2b);
    let cell = form(e, 0x39);
    let world_space = form(e, 0x41);
    e.mem.set_u32(PLAYER, r.pick(&[player, player, player, 0]));
    // The actor: its process, owner, form, update byte, editor location and modifier list.
    e.mem.set_u32(actor + 0x68, r.pick(&[process, process, 0]));
    let vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, vt);
    e.mem.set_u32(actor + 0x20, r.pick(&[npc, plain, 0]));
    e.mem.set_u8(actor + 0x18d, r.pick(&[0, 1]) as u8);
    for at in [0x160, 0x164, 0x168, 0x16c] {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(actor + at, value);
    }
    e.mem
        .set_u32(actor + 0x170, r.pick(&[0, world_space, cell, npc]));
    let mut node = actor + 0xfc;
    let count = r.pick(&[0, 1, 2, 3]);
    for k in 0..count {
        let item = e.mem.alloc(8);
        let amount = r.pick(&[3, 0xffff_fff9, 120, 0]);
        e.mem.set_u32(item, amount);
        let target = r.pick(&[player, other, 0x0500_0000]);
        e.mem.set_u32(item + 4, target);
        e.mem.set_u32(node, item);
        if k + 1 < count {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
    }
    for slot in [0x1a0, 0x218, 0x21c, 0x360, 0x38c] {
        let word = r.pick(&[0, 0, 1]);
        answer(e, actor, slot, word);
    }
    // The major crimes word (+0x140, its bit 31) and the cached values owner (+0xa8, slot 0x24
    // the endurance).
    e.mem
        .set_u32(actor + 0x140, r.pick(&[0, 0x8000_0000, 0x7fff_ffff]));
    let cached_owner = object(e, 4);
    let vt = e.mem.u32(cached_owner);
    e.mem.set_u32(actor + 0xa8, vt);
    answer(e, cached_owner, 0x24, r.pick(&FLOATS));
    answer(e, actor, 0x37c, r.pick(&[0, 0x0600_0000]));
    answer(
        e,
        actor,
        0x344,
        r.pick(&[0, 50, 99, 0xffff_fffb, 0x7fff_ffff]),
    );
    answer(e, actor, 0x428, r.pick(&[0, 0x0700_0000]));
    answer(e, actor, 0x2bc, r.pick(&FLOATS));
    answer(e, actor, 0x464, r.pick(&FLOATS));
    answer(e, owner, 0, r.pick(&[0, 7, 0xffff_ff00]));
    answer(e, owner, 4, r.pick(&FLOATS));
    answer(e, owner, 8, r.pick(&[0, 3]));
    answer(e, owner, 0xc, r.pick(&FLOATS));
    // The base form and its component.
    let vt = e.mem.u32(component);
    e.mem.set_u32(base + 0x30, vt);
    answer(e, base, 0x144, r.pick(&[0, 0x1234]));
    for slot in [0x44, 0x48, 0x50] {
        let word = r.pick(&[0, 1]);
        answer(e, base + 0x30, slot, word);
    }
    // The process.
    answer(e, process, 0x300, r.pick(&FLOATS));
    let acquired = object(e, 0x40);
    e.mem.set_u32(acquired + 0x20, r.pick(&[npc, plain, 0]));
    answer(e, process, 0x52c, r.pick(&[0, acquired]));
    // The other actor, the player and the high process actor.
    let vt = e.mem.u32(other_owner);
    e.mem.set_u32(other + 0xa4, vt);
    e.mem.set_u32(other + 0x20, r.pick(&[npc, plain, npc]));
    answer(e, other, 0x218, r.pick(&[0, 1]));
    answer(e, other_owner, 8, r.pick(&[0, 9]));
    e.mem.set_u32(player + 0x20, r.pick(&[npc, plain]));
    answer(e, high, 0x464, r.pick(&FLOATS));
    // The out blocks, the point and the cached words.
    let point = e.mem.alloc(0x10);
    for at in [0, 4, 8] {
        let value = r.pick(&FLOATS);
        e.mem.set_u32(point + at, value);
    }
    let rotation = e.mem.alloc(0x10);
    let found = e.mem.alloc(4);
    let cached = e.mem.alloc(0x18);
    let words = [
        r.pick(&[0, 0x0600_0000]),
        base,
        r.pick(&[0, npc, plain]),
        r.pick(&[0, npc, plain]),
        0x55,
        0x66,
    ];
    for (at, word) in (0..).step_by(4).zip(words) {
        e.mem.set_u32(cached + at, word);
    }
    // The stand-ins' answers.
    set_answer(e, BASE, base);
    let list = e.mem.alloc(0x20);
    set_answer(e, EXTRA_LIST, list);
    let original = object(e, 0x40);
    set_answer(e, ORIGINAL_BASE, r.pick(&[0, 0, original]));
    set_answer(e, CAST, r.pick(&[0, base]));
    let setting = e.mem.alloc(8);
    e.mem.set_u8(setting, r.pick(&[0, 0, 1]) as u8);
    set_answer(e, SETTING_BYTE, setting);
    set_answer(e, 0x08, r.pick(&[0, 0, 5]));
    let extra = e.mem.alloc(0x10);
    e.mem.set_u8(extra + 0xc, 0x2c);
    set_answer(e, EXTRA_DATA, r.pick(&[0, extra]));
    let record = e.mem.alloc(0x20);
    set_answer(e, RECORD, r.pick(&[0, record]));
    set_answer(e, POSITION, point);
    set_answer(e, PARENT_CELL, r.pick(&[0, cell]));
    let both = e.mem.alloc(8);
    e.mem.set_u32(both, r.pick(&[0, 0, 1]));
    set_answer(e, COMPONENT, both);
    set_answer(e, OWNER_REFERENCE, r.pick(&[0, npc, plain]));
    set_answer(e, HIGH_ACTOR, r.pick(&[0, high]));
    set_answer(e, ENTRY_POINT, r.pick(&[0, 0, 0x4248_0000, 0x7fc0_0000]));
    set_answer(e, VALUE_FLAGS, r.pick(&[0, 0, 0x100, 0x1040]));
    let value_record = e.mem.alloc(0xa0);
    e.mem
        .set_u32(value_record + 0x98, r.pick(&[5, 100, 0xffff_ffff]));
    set_answer(e, VALUE_RECORD, r.pick(&[0, value_record]));
    let changes = e.mem.alloc(0x10);
    set_answer(e, CONTAINER_CHANGES, r.pick(&[0, changes]));
    let floor = e.mem.alloc(8);
    e.mem
        .set_u32(floor, r.pick(&[0xc120_0000, 0, 0x4248_0000, 0x7fc0_0000]));
    set_answer(e, SETTING_FLOAT, floor);
    for tag in [
        0x04, 0x06, 0x09, 0x0a, 0x0c, 0x0e, 0x0f, 0x16, 0x19, 0x28, 0x2b, 0x2c, 0x2d, 0x34, 0x3a,
    ] {
        let word = r.pick(&[0, 1]);
        set_answer(e, tag, word);
    }
    for tag in FLOAT_TAGS {
        let value = r.pick(&FLOATS);
        set_answer(e, tag, value);
    }
    set_answer(e, 0x10, r.pick(&[0, 1, 0xffff_ffff]));
    set_answer(e, 0x12, r.pick(&[0, 0x77]));
    set_answer(e, 0x17, 0x5150);
    set_answer(e, 0x1c, world_space);
    set_answer(e, 0x1d, r.pick(&[0x3000_002a, 0]));
    set_answer(e, 0x1e, r.pick(&[0, 12]));
    set_answer(e, 0x27, r.pick(&[0, 35]));
    set_answer(e, 0x29, r.pick(&[0, 4]));
    set_answer(e, 0x2a, r.pick(&[0, 2]));
    set_answer(e, 0x2f, 0x0a);
    set_answer(e, 0x30, r.pick(&[0xffff_fffb, 50, 150, 0x7fff_ffff]));
    set_answer(e, 0x38, r.pick(&[0, 2, 4]));
    set_answer(e, 0x3c, r.pick(&[0, 1]));
    World {
        actor,
        other,
        player,
        component: base + 0x30,
        point,
        rotation,
        found,
        cached,
        npc,
        cell,
    }
}

/// The other families' typed callees, stand-ins here: their direct branches run in their own
/// families' tests.
const BY_ADDRESS: &[u32] = &[
    0x0041_81e0,
    0x0042_16f0,
    0x0041_8520,
    0x005f_0c40,
    0x005f_0ba0,
    0x005f_0cc0,
    0x0047_ded0,
    0x0047_d3d0,
    0x0047_f060,
    0x0040_8d60,
    0x004d_1360,
    0x0042_5fd0,
    0x0040_3e20,
    0x0041_0220,
    0x0043_6aa0,
    0x0056_af00,
    0x008d_6f30,
    0x0049_3bb0,
    0x0040_1030,
    0x0041_8a80,
];
/// The C runtime's typed callees, where the family is not named.
const CRT_BY_ADDRESS: &[u32] = &[0x00ec_62c0, 0x00ec_43fb, 0x0040_1000];

type Words = fn(&World, &Case) -> Vec<u32>;

/// The common part of every Diff here: the world of the first input's seed, the other inputs
/// after it.
trait Common {
    /// The C runtime's members are stand-ins or run by address.
    fn on_world(self, extra: &[Input], words: Words) -> Diff;
    /// The C runtime family named: `_ftol2` goes direct.
    fn on_world_crt(self, extra: &[Input], words: Words) -> Diff;
    /// The C runtime family named and the AI family not: [`relation_stand_ins`] in.
    fn on_world_crt_beside_ai(self, extra: &[Input], words: Words) -> Diff;
    /// A body with no float on its path: one control word is enough.
    fn integer_only(self) -> Diff;
}

fn common(diff: Diff, extra: &[Input], words: Words, crt: bool, ai: bool) -> Diff {
    let mut inputs = vec![Input::Of(&SEEDS)];
    inputs.extend_from_slice(extra);
    let diff = if ai {
        diff.family(&AI)
    } else {
        diff.goes_by_address(RELATION_STAND_INS)
    };
    let diff = diff
        .family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .max_calls(2000)
        .inputs(&inputs)
        .max_cases(32)
        .setup(move |e, case| {
            let w = world(e, case.word(0), crt);
            if !ai {
                relation_stand_ins(e);
            }
            words(&w, case)
        });
    if crt {
        diff.family(&CRT)
    } else {
        diff.goes_by_address(CRT_BY_ADDRESS)
    }
}

impl Common for Diff {
    fn on_world(self, extra: &[Input], words: Words) -> Diff {
        common(self, extra, words, false, true)
    }
    fn on_world_crt(self, extra: &[Input], words: Words) -> Diff {
        common(self, extra, words, true, true)
    }
    fn on_world_crt_beside_ai(self, extra: &[Input], words: Words) -> Diff {
        common(self, extra, words, true, false)
    }
    fn integer_only(self) -> Diff {
        self.control_words(&[MAIN_THREAD])
    }
}

fn actor_only(w: &World, _: &Case) -> Vec<u32> {
    vec![w.actor]
}

#[test]
fn actor_core_base_form_tests() {
    Diff::new(entry!(
        0x0087_f200,
        values::component_44_clear(Ptr<_>) -> bool
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f260,
        values::may_play_random_idle(Ptr<_>) -> bool
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_f390, values::base_flag_20(Ptr<_>) -> bool))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_f3b0,
        values::base_flags_allow(Ptr<_>) -> bool
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_f480, values::flag_2_set(Ptr<_>) -> bool))
        .on_world(&[], |w, _| vec![w.component])
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f4a0, values::base_respawns(Ptr<_>) -> bool))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f4c0, values::base_sex(Ptr<_>) -> i32))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f4e0, values::base_slot_144(Ptr<_>) -> u32))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f510, values::byte_4e_or_base(Ptr<_>) -> u8))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f6c0, values::location_name(Ptr<_>) -> u32))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f990, values::base_byte_90(Ptr<_>) -> u32))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_f9c0, values::value_15(Ptr<_>) -> f64))
        .on_world(&[], actor_only)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_f9f0,
        values::base_calculated_level(Ptr<_>) -> u32
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_get_essential() {
    // The base: the seed's (an original base or not), none at all, or an original base.
    Diff::new(entry!(0x0087_f3d0, values::get_essential(Ptr<_>) -> bool))
        .on_world(&[Input::Of(&[0, 1, 2])], actor_only)
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            match case.word(1) {
                1 => {
                    set_answer(e, BASE, 0);
                    set_answer(e, ORIGINAL_BASE, 0);
                }
                2 => {
                    let original = e.mem.alloc(0x40);
                    set_answer(e, ORIGINAL_BASE, original);
                }
                _ => {}
            }
            vec![w.actor]
        })
        .integer_only()
        .run()
        .assert_same();
}

#[test]
fn actor_core_breath_timer_and_editor_location() {
    Diff::new(entry!(
        0x0087_f660,
        values::check_breath_timer(Ptr<_>) -> bool
    ))
    .on_world_crt(&[], actor_only)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f750,
        values::editor_world_space(Ptr<_>) -> u32
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_f7a0, values::editor_interior(Ptr<_>) -> u32))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_f800,
        values::set_editor_location_here(Ptr<_>)
    ))
    .on_world(&[], actor_only)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f890,
        values::set_editor_location(Ptr<_>, u32, u32, Ptr<_>, f32)
    ))
    .on_world(&[Input::Of(&[0, 1]), Input::Of(&FLOATS)], |w, case| {
        let cell = [0, w.cell][case.word(1) as usize];
        vec![w.actor, w.npc, cell, w.point, case.word(2)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f900,
        values::has_editor_location(Ptr<_>) -> bool
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_f920,
        values::get_editor_location(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .on_world(&[], |w, _| {
        vec![w.actor, w.point, w.rotation, w.found, 0x0bad_ba5e]
    })
    .run()
    .assert_same();
}

#[test]
fn actor_core_process_slots() {
    Diff::new(entry!(
        0x0087_fa10,
        values::process_slots_118_4a0(Ptr<_>, u8)
    ))
    .on_world(&[Input::Of(&[0, 1, 0x101])], |w, case| {
        vec![w.actor, case.word(1)]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(0x0087_fa60, values::process_slot_120(Ptr<_>, u8)))
        .on_world(&[Input::Of(&[0, 1, 0x101])], |w, case| {
            vec![w.actor, case.word(1)]
        })
        .integer_only()
        .run()
        .assert_same();
    Diff::new(entry!(0x0087_faa0, values::end_movement(Ptr<_>)))
        .on_world(&[], actor_only)
        .integer_only()
        .run()
        .assert_same();
}

/// The target of a modifier: the player, the other actor, or no one's.
fn target(w: &World, choice: u32) -> u32 {
    [w.player, w.other, 0x0500_0000][choice as usize]
}

#[test]
fn actor_core_disposition_modifiers() {
    Diff::new(entry!(
        0x0087_fad0,
        values::remove_disposition_modifier(Ptr<_>, u32)
    ))
    .on_world(&[Input::Of(&[0, 1, 2])], |w, case| {
        vec![w.actor, target(w, case.word(1))]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_fb40,
        values::add_disposition_modifier(Ptr<_>, u32, f32)
    ))
    .on_world(
        &[Input::Of(&[0, 1]), Input::Of(&DISPOSITION_AMOUNTS)],
        |w, case| vec![w.actor, target(w, case.word(1)), case.word(2)],
    )
    .max_cases(96)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_fcb0,
        values::disposition_modifier(Ptr<_>, u32) -> f64
    ))
    .on_world(&[Input::Of(&[0, 1, 2])], |w, case| {
        vec![w.actor, target(w, case.word(1))]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_fd20,
        values::clear_disposition_modifiers(Ptr<_>)
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
}

#[test]
fn actor_core_disposition_score() {
    // `other`: none or the other actor; `cached`: none or the block. The relation and the weapon
    // test stand in (`relation_stand_ins`).
    Diff::new(entry!(
        0x0087_fd90,
        values::disposition_score(Ptr<_>, Ptr<_>, Ptr<_>) -> i32
    ))
    .on_world_crt_beside_ai(&[Input::Of(&[1, 0]), Input::Of(&[0, 1])], |w, case| {
        vec![
            w.actor,
            [0, w.other][case.word(1) as usize],
            [0, w.cached][case.word(2) as usize],
        ]
    })
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn actor_core_value_getters_and_setters() {
    Diff::new(entry!(0x0088_0370, values::value_floor(Ptr<_>, u32) -> i32))
        .on_world_crt(&[Input::Of(&INDICES)], |w, case| {
            vec![w.actor + 0xa4, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_0690, values::add_modifier(Ptr<_>, u8, f32)))
        .on_world(&[Input::Of(&INDICES), Input::Of(&AMOUNTS)], |w, case| {
            vec![w.actor, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_06d0, values::slot_394_int(Ptr<_>, u32, i32)))
        .on_world(&[Input::Of(&INDICES), Input::Of(&INTS)], |w, case| {
            vec![w.actor, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_1330, values::slot_3b4_int(Ptr<_>, u32, i32)))
        .on_world(&[Input::Of(&INDICES), Input::Of(&INTS)], |w, case| {
            vec![w.actor, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_0890,
        values::pass_value(Ptr<_>, u32, f32, u32) -> f32
    ))
    .on_world(&[Input::Of(&AMOUNTS)], |w, case| {
        vec![w.actor, 3, case.word(1), w.other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0850,
        values::adjusted_change(Ptr<_>, u32, i32, u32) -> i32
    ))
    .on_world_crt(&[Input::Of(&INTS)], |w, case| {
        vec![w.actor, 3, case.word(1), w.other]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_08a0,
        values::difficulty_adjust_health_modifier(Ptr<_>, f32, u32) -> f32
    ))
    .on_world(&[Input::Of(&AMOUNTS)], |w, case| {
        vec![w.actor, case.word(1), 0x0bad_ba5e]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_08f0,
        values::is_skill(Ptr<_>, u32, u32) -> u32
    ))
    .on_world(&[Input::Of(&INDICES)], |w, case| {
        vec![w.actor, case.word(1), 0x0bad_ba5e]
    })
    .integer_only()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0910,
        values::container_changes_test(Ptr<_>) -> u8
    ))
    .on_world(&[], actor_only)
    .integer_only()
    .run()
    .assert_same();
}

/// The changes by a float: (actor, index, amount, source).
fn float_change(w: &World, case: &Case) -> Vec<u32> {
    vec![w.actor, case.word(1), case.word(2), w.other]
}

#[test]
fn actor_core_value_changes_by_float() {
    let inputs = [Input::Of(&INDICES), Input::Of(&AMOUNTS)];
    Diff::new(entry!(
        0x0088_0700,
        values::change_value_490(Ptr<_>, u32, f32)
    ))
    .on_world(&inputs, |w, case| vec![w.actor, case.word(1), case.word(2)])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0ad0,
        values::change_value(Ptr<_>, u32, f32, u32)
    ))
    .on_world(&inputs, float_change)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0e00,
        values::change_modifier(Ptr<_>, u32, f32, u32)
    ))
    .on_world(&inputs, float_change)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_1130,
        values::damage_value(Ptr<_>, u32, f32, u32)
    ))
    .on_world(&inputs, float_change)
    .max_cases(64)
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_1360, values::add_value(Ptr<_>, u32, f32)))
        .on_world(&inputs, |w, case| vec![w.actor, case.word(1), case.word(2)])
        .run()
        .assert_same();
}

#[test]
fn actor_core_value_changes_by_integer() {
    let inputs = [Input::Of(&INDICES), Input::Of(&INTS)];
    Diff::new(entry!(
        0x0088_0950,
        values::change_value_int(Ptr<_>, u32, i32, u32)
    ))
    .on_world_crt(&inputs, float_change)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0c70,
        values::change_modifier_int(Ptr<_>, u32, i32, u32)
    ))
    .on_world_crt(&inputs, float_change)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_0fb0,
        values::damage_value_int(Ptr<_>, u32, i32, u32)
    ))
    .on_world_crt(&inputs, float_change)
    .run()
    .assert_same();
}
