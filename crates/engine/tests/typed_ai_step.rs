//! The differential test of the AI family's per-actor step after the draw
//! (`engine_typed::ai::actor_step`) against its translations: the actor's pending actions
//! (`008ba600`) and its two process flag tests, `HighProcess`' 3D model update (`008f69e0`), the
//! target notice (`00936f50`) with its distance and flag tests, the expired detection event
//! (`00903f90`), the light value (`00922b80`), the weapon's reparent (`00923020`), the muzzle
//! flashes (`009bb080`, `009bb240`, `009bb690`, the process lists' `00978890`), `Actor::GetFireNode`
//! (`008be0a0`), the fade (`008fec10`), the explosion's 3D step (`009b17a0`) and the one-load
//! getters and setters.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word
//! each; its base form, cell, extra data, loaded data with a 3D, process, actor value owner,
//! mover, form id, combat byte and queued attack), its process (a vtable of stand-ins; its weapon
//! in hand, fire node, 3D update flags, animation, shot delay, shader property, the worn flags,
//! the light level and timer, the detection event, the fade and the post-animation actions), the
//! 3D (its parent, flag word and world transform), a muzzle flash, a cell and the player (the
//! actor itself for some seeds). For two thirds of the seeds with real slots, the actor's and the
//! process's slots hold the exe's own bodies (`HighProcess`' getters and setters, the stubs other
//! process classes hold, `Actor::GetAnimation`, the state test, the 3D, the location, the fire
//! node), so the typed side's answers in place and typed calls are compared too. The AI family's
//! callees run as themselves, each to an early end the world gives it (a slot's answer, a form
//! the queued attack's weapon lacks); the pending flags 0x4000 and 0x10000 stay off and the weapon
//! form's test passes, so `SetHavokWeapon`, `SetIronSights` and `00899200`, whose trees no world
//! here sets up, are not reached. Every other callee is a stand-in that logs its words and answers
//! the seed's word; the points' and transforms' maths run as the translations on both sides.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{actor_step, AI};

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const LOG_MAX: u32 = 0xdc0;
const ANSWERS: u32 = LOG + 0x7000;
/// The world's seeds.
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

/// The globals the bodies read.
const PLAYER: u32 = 0x011d_ea3c;
const FRAME_TIMER: u32 = 0x011f_6394;
const VATS_STATE: u32 = 0x011f_2250;
const TIMER_RATE: u32 = 0x011a_c3a0;
const NOTICE_LIMIT: u32 = 0x011c_d2f4;
const EVENT_LIFE: u32 = 0x011c_e558;
const FADE_PLAYER: u32 = 0x011c_d7c8;
const FADE_ACTOR: u32 = 0x011c_dab8;
const RELOAD_GUARD: u32 = 0x011c_5cb4;
const SINGLETON: u32 = 0x011c_3b3c;
const EXPLOSION_TIME: u32 = 0x011c_3c08;
const KIND_TABLE: u32 = 0x0119_77e4;
const GROUP_TABLE: u32 = 0x0118_a838;
const WARNING_ONCE: u32 = 0x011a_59bc;
const ENABLE_RESET: u32 = 0x0101_e2bc;
const HUNDRED_FLOAT: u32 = 0x0101_6410;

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
}

fn answer_of(e: &Engine, tag: u32) -> u32 {
    e.mem.u32(ANSWERS + 4 * (tag & 0xff))
}

fn set_answer(e: &mut Engine, tag: u32, word: u32) {
    e.mem.set_u32(ANSWERS + 4 * tag, word);
}

/// Logs its words under `TAG`, answers the tag's word.
fn logged<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret(answer_of(e, TAG))
}

/// Logs its words under `TAG`, answers the tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    ret_f(f32::from_bits(answer_of(e, TAG)))
}

/// A slot's stand-in: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A slot's stand-in answering a float in `ST0` (the object's word for it).
fn slot_float<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret_f(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT)))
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

/// Puts the exe's own body `target` in an object's slot.
fn real(e: &mut Engine, object: u32, slot: u32, target: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + slot, target);
}

/// The answer tags of the stand-ins with a behaviour of their own.
const LIGHT: u32 = 0xc0;
const LIGHT_COUNT: u32 = 0xc1;

/// The stand-ins (tags 0x01-0xbf answer their word; slots log 0x8000 | slot) and the exe's pages.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x8000);
    e.map(0, 0x1000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_6000,
        0x0101_7000,
        0x0101_e000,
        0x0102_1000,
        0x0102_c000,
        0x0103_1000,
        0x0109_0000,
        0x0118_a000,
        0x0119_7000,
        0x011a_3000,
        0x011a_5000,
        0x011a_c000,
        0x011c_3000,
        0x011c_5000,
        0x011c_d000,
        0x011c_e000,
        0x011d_e000,
        0x011d_f000,
        0x011f_2000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x8 0xc 0x20 0x58 0x100 0x144 0x148 0x14c 0x184 0x188 0x1ac 0x1b0 0x1b8 0x1d0 0x1d8
        0x1dc 0x1e4 0x1e8 0x1f4 0x20c 0x210 0x214 0x218 0x21c 0x22c 0x27c 0x294 0x2b0 0x2b8 0x384
        0x390 0x3e4 0x3e8 0x3ec 0x3f0 0x3f4 0x3f8 0x404 0x41c 0x428 0x44c 0x454 0x470 0x478 0x4b0
        0x4bc 0x4d0 0x4fc 0x510 0x580 0x610 0x614 0x618 0x61c 0x6ec 0x6f4 0x708 0x70c 0x718 0x724
        0x728 0x738 0x794 0x79c 0x7a4 0xc4 0xd8 0xdc 0xe8);
    e.register(VT_FN + 0x444, slot_float::<0x444>);
    e.register(VT_FN + 0x5ac, slot_float::<0x5ac>);
    e.register(VT_FN + 0x50c, slot_float::<0x50c>);
    // The queue's removal (slot 0x720) empties it: the loaded idles' loop runs once.
    e.register(VT_FN + 0x720, |e, a| {
        log_words(e, 0x8720, a);
        answer(e, a[0], 0x724, 0);
        ret(0)
    });
    // The pending actions' callees.
    for (addr, f) in [
        (
            0x0049_4740u32,
            logged::<0x02> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x0049_8f80, logged::<0x04>),
        (0x0049_9240, logged::<0x05>),
        (0x0095_0a60, logged::<0x08>),
        (0x0048_f7f0, logged::<0x09>),
        (0x005f_2420, logged::<0x0a>),
        (0x004b_da70, logged::<0x0b>),
        (0x004f_e160, logged::<0x0c>),
        (0x004b_f220, logged::<0x0d>),
        (0x004c_8f30, logged::<0x0e>),
        (0x005f_2370, logged::<0x10>),
        (0x0049_5740, logged::<0x11>),
        (0x0051_e2a0, logged::<0x12>),
        (0x005f_2440, logged::<0x13>),
        (0x0049_1040, logged::<0x15>),
        (0x005f_f160, logged::<0x17>),
        (0x0049_7f20, logged::<0x18>),
        (0x0049_6cd0, logged::<0x19>),
        (0x0051_f610, logged::<0x1b>),
        (0x0052_4db0, logged::<0x1d>),
        (0x004c_0c30, logged::<0x1f>),
        (0x0052_3150, logged::<0x20>),
        (0x0052_5620, logged::<0x21>),
        (0x0045_cec0, logged::<0x24>),
        (0x005a_c750, logged::<0x25>),
        // `GetAnimGroup`'s weapon test's (`008a6970`): the VATS playback's end.
        (0x009c_8950, logged::<0x26>),
        // The 3D model update's.
        (0x0049_6940, logged::<0x30>),
        (0x0053_7bd0, logged::<0x31>),
        (0x00a6_e8e0, logged::<0x32>),
        (0x0041_81e0, logged::<0x33>),
        (0x005d_d560, logged::<0x34>),
        (0x005d_9f90, logged::<0x35>),
        (0x0060_7420, logged::<0x37>),
        (0x0061_3fd0, logged::<0x38>),
        (0x0045_0b80, logged::<0x39>),
        (0x00b5_b1c0, logged::<0x3a>),
        (0x0057_10c0, logged::<0x3b>),
        (0x00b5_eeb0, logged::<0x3c>),
        (0x0060_56f0, logged::<0x3e>),
        (0x005b_9b00, logged::<0x3f>),
        // `Actor::IsRefractive` and `UpdateAlpha` (`008c51c0`, `008c4640`, this family's) run, with
        // the process's slots 0x5ac, 0x610 and 0x41c.
        (0x0042_2820, logged::<0x41>),
        (0x0070_4ad0, logged::<0x43>),
        (0x004e_af60, logged::<0x44>),
        (0x0045_bc00, logged::<0x45>),
        (0x004b_5710, logged::<0x46>),
        (0x004b_6dc0, logged::<0x47>),
        (0x0056_7490, logged::<0x49>),
        // The notice's, the detection event's and the light value's.
        (0x0040_1030, logged::<0x51>),
        (0x0057_25f0, logged::<0x54>),
        (0x009b_0900, logged::<0x56>),
        (0x004e_6540, logged::<0x58>),
        (0x006377e0, logged::<0x59>),
        // The reparent's.
        (0x0044_6390, logged::<0x60>),
        (0x0049_3830, logged::<0x61>),
        (0x0049_4710, logged::<0x62>),
        (0x0057_15d0, logged::<0x63>),
        (0x0044_7330, logged::<0x64>),
        (0x0049_0400, logged::<0x65>),
        (0x0057_22c0, logged::<0x66>),
        (0x0057_1b50, logged::<0x67>),
        (0x0092_3960, logged::<0x68>),
        // The muzzle flashes'.
        (0x0045_0f90, logged::<0x70>),
        (0x0057_8060, logged::<0x71>),
        (0x0057_8170, logged::<0x72>),
        (0x009b_b8a0, logged::<0x73>),
        (0x008d_9f70, logged::<0x75>),
        (0x0052_4d10, logged::<0x77>),
        (0x0054_97a0, logged::<0x79>),
        // The thread test's (`008c7aa0`, typed): the queue's test, the gate, the thread and the
        // procedure index.
        (0x0087_a730, logged::<0x7a>),
        (0x0043_d4d0, logged::<0x7b>),
        (0x0040_fc90, logged::<0x84>),
        (0x0044_edb0, logged::<0x85>),
        (0x0087_ac00, logged::<0x7c>),
        (0x00b6_bb30, logged::<0x7d>),
        (0x0044_0490, logged::<0x7e>),
        (0x0052_5700, logged::<0x7f>),
        (0x005b_5e40, logged::<0x80>),
        (0x00a5_9c60, logged::<0x81>),
        (0x0095_0be0, logged::<0x82>),
        (0x004a_ae30, logged::<0x83>),
        // The fade's.
        (0x005c_cb20, logged::<0x90>),
        (0x0057_3170, logged::<0x91>),
        (0x0093_34b0, logged::<0x92>),
        (0x008f_e8f0, logged::<0x93>),
        (0x0057_4400, logged::<0x94>),
    ] {
        e.register(addr, f);
    }
    for (addr, f) in [
        (
            0x0059_8040u32,
            logged_float::<0x48> as fn(&mut Engine, &[u32]) -> Ret,
        ),
        (0x0043_5e00, logged_float::<0x50>),
        (0x0057_2380, logged_float::<0x53>),
        (0x00b5_b4d0, logged_float::<0x57>),
        (0x00b9_bc50, logged_float::<0x5a>),
        (0x0045_3700, logged_float::<0x78>),
        (0x0050_7e10, logged_float::<0x74>),
    ] {
        e.register(addr, f);
    }
    // The pointer local's constructor (`00633c90(local, pointer)`) holds the pointer.
    e.register(0x0063_3c90, |e, a| {
        log_words(e, 0x52, a);
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    // The list's removal of a value (`00905330(list, &value)`, as the exe's: the node holding it
    // unlinked; the first node takes the next one's item and link, or is emptied when alone). The
    // muzzle flashes' walk stays on the first node while it removes there, so a stand-in that
    // removed nothing would loop for ever.
    e.register(0x0090_5330, |e, a| {
        log_words(e, 0x76, a);
        let (list, value) = (a[0], e.mem.u32(a[1]));
        if value == 0 || (e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0) {
            return ret(0);
        }
        let (mut previous, mut node) = (list, list);
        while node != 0 && e.mem.u32(node) != value {
            previous = node;
            node = e.mem.u32(node + 4);
        }
        if node == list {
            let next = e.mem.u32(list + 4);
            if next == 0 {
                e.mem.set_u32(list, 0);
            } else {
                e.mem.set_u32(list + 4, e.mem.u32(next + 4));
                e.mem.set_u32(list, e.mem.u32(next));
            }
        } else if node != 0 {
            e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
        }
        ret(0)
    });
    // The head's two words (`00607370(base, &first, &second)`).
    e.register(0x0060_7370, |e, a| {
        log_words(e, 0x36, a);
        let w = answer_of(e, 0x36);
        e.mem.set_u32(a[1], w);
        e.mem.set_u32(a[2], w ^ 0x10);
        ret(0)
    });
    // The property's first light (with the iterator at a[1] set to 0) and the next ones while the
    // iterator counts below the world's count.
    e.register(0x00b7_0490, |e, a| {
        log_words(e, 0x5b, a);
        e.mem.set_u32(a[1], 0);
        ret(answer_of(e, 0x5b))
    });
    e.register(0x00e9_3000, |e, a| {
        log_words(e, 0x5c, a);
        let n = e.mem.u32(a[0]) + 1;
        e.mem.set_u32(a[0], n);
        ret(if n < answer_of(e, LIGHT_COUNT) {
            answer_of(e, LIGHT)
        } else {
            0
        })
    });
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    flash: u32,
    lists: u32,
    node: u32,
}

/// Floats from the seed's picks.
const FLOATS: [u32; 8] = [
    0xbf80_0000,
    0,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0x42c8_0000,
    0xc0c0_0000,
];

/// The pending flags `008ba600` tests, each bit on in half the seeds (but 0x4000 and 0x10000, drawn
/// and then kept off).
const PENDING: [u32; 19] = [
    0x20, 0x1000, 0x800, 0x400, 0x8000, 0x40000, 0x1, 0x2, 0x4, 0x8, 0x200, 0x80, 0x10, 0x2000,
    0x40, 0x100, 0x4000, 0x20000, 0x10000,
];

/// A world of `seed`; with `real_slots`, two thirds of the slots hold the exe's own bodies.
fn world(e: &mut Engine, seed: u32, real_slots: bool) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ u64::from(seed).wrapping_mul(0x2545_f491));
    // The actor is the player for some seeds: `00950bb0` reads the first-person model at +0x694.
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    let node = object(e, 0x100);
    let parent = object(e, 0x100);
    let base = e.mem.alloc(0x200);
    let cell = e.mem.alloc(0x100);
    let loaded = e.mem.alloc(0x40);
    let mover = object(e, 0x100);
    let owner = object(e, 0x10);
    let player = if seed % 5 == 0 {
        actor
    } else {
        object(e, 0x700)
    };
    e.mem.set_u32(PLAYER, player);
    // The actor.
    e.mem.set_u32(actor + 0x20, base);
    e.mem.set_u32(actor + 0x40, r.pick(&[cell, cell, 0]));
    e.mem.set_u32(actor + 0x64, loaded);
    e.mem.set_u32(loaded + 0x14, r.pick(&[node, node, 0]));
    e.mem
        .set_u32(actor + 0x68, r.pick(&[process, process, process, 0]));
    let value = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, value);
    e.mem.set_u32(actor + 0xc, r.next());
    e.mem.set_u8(actor + 0x104, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(actor + 0x110, r.pick(&[0xff, 0xff, 3]));
    e.mem.set_u32(actor + 0x190, r.pick(&[mover, 0]));
    e.mem.set_u32(actor + 0x108, r.pick(&[0, 0, 1, 2]));
    e.mem.set_u32(actor + 0x30, 0x3f80_0000);
    e.mem.set_u32(actor + 0x34, 0x4000_0000);
    e.mem.set_u32(actor + 0x38, r.pick(&SMALL));
    answer(e, owner, 8, r.pick(&[0, 1, 0xffff_ffff]));
    answer(e, mover, 0x20, r.pick(&[0, 0x3f, 0x400, 0x2a03]));
    e.mem.set_u32(base + 0xc, r.pick(&[7, 0x2a]));
    let value = e.mem.alloc(0x10);
    e.mem.set_u32(base + 0x110, value);
    e.mem.set_u32(base + 0x6c, r.pick(&[0, 1]));
    e.mem.set_u32(cell + 0x24, r.pick(&[0, 1]));
    // The 3D.
    e.mem.set_u32(node + 0x18, r.pick(&[parent, parent, 0]));
    e.mem.set_u32(node + 0x30, r.pick(&[0, 0x0100_0000]));
    for i in 0..13 {
        e.mem.set_u32(node + 0x68 + 4 * i, r.pick(&SMALL));
    }
    e.mem
        .set_u32(node + 0x98, r.pick(&[0x3f80_0000, 0x4000_0000]));
    for i in 0..13 {
        e.mem.set_u32(parent + 0x68 + 4 * i, r.pick(&SMALL));
    }
    e.mem
        .set_u32(parent + 0x98, r.pick(&[0x3f80_0000, 0x3f00_0000, 0]));
    // The process.
    let entry = e.mem.alloc(0x20);
    let held = e.mem.alloc(8);
    let weapon = e.mem.alloc(0x100);
    e.mem.set_u32(entry, r.pick(&[held, 0]));
    e.mem.set_u32(held, r.next());
    e.mem.set_u32(entry + 4, r.pick(&[0, 2, 5]));
    e.mem.set_u32(entry + 8, r.pick(&[weapon, weapon, 0]));
    // `Actor::StartAttack` (`00893a40`, this family's) runs for a queued attack: with no weapon
    // form it ends at the weapon drawn (slot 0x454) or the attack test (slot 0x3f8).
    if e.mem.u32(actor + 0x110) != 0xff {
        e.mem.set_u32(entry + 8, 0);
    }
    e.mem.set_u32(weapon + 0x6c, r.pick(&[0, 1]));
    e.mem.set_u32(process + 0x114, r.pick(&[entry, entry, 0]));
    e.mem.set_u32(process + 0x130, r.pick(&[0, node]));
    e.mem.set_u8(
        process + 0x18c,
        r.pick(&[0, 1, 2, 4, 8, 0x10, 0x1f, 0xd]) as u8,
    );
    let value = r.pick(&[0, e.mem.alloc(0x40)]);
    e.mem.set_u32(process + 0x1c0, value);
    e.mem
        .set_u32(process + 0x1d4, r.pick(&[0, 0x3f00_0000, 0x7fc0_0000]));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    e.mem.set_u32(process + 0x220, value);
    e.mem.set_u8(process + 0x128, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(process + 0x12a, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(process + 0x2f4, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(process + 0x3c4, r.pick(&FLOATS));
    e.mem.set_u32(process + 0x3c8, r.pick(&FLOATS));
    let value = r.pick(&[0, e.mem.alloc(0x20)]);
    e.mem.set_u32(process + 0x3dc, value);
    e.mem
        .set_u32(process + 0x3e8, r.pick(&[0, 1, 2, 3, 4, 5, 6, 7, 8]));
    e.mem.set_u32(process + 0x3ec, r.pick(&FLOATS));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    e.mem.set_u32(process + 0x3f0, value);
    let block = e.mem.alloc(0x10);
    let mut value = r.pick(&[0, block]);
    // A fade out with a move (state 7; no seed's picks reach the move): an alpha that a frame's
    // step of 1/60 s takes below 0.0, and a block.
    if e.mem.u32(process + 0x3e8) == 7 {
        e.mem.set_u32(process + 0x3ec, 0x3c00_0000);
        value = block;
    }
    e.mem.set_u32(process + 0x3f4, value);
    // The fade's move block: a signalling NaN x (quieted by the exe's FLD/FSTP), y 1.0.
    if value != 0 {
        e.mem.set_u32(value + 4, 0x7f80_0001);
        e.mem.set_u32(value + 8, 0x3f80_0000);
    }
    let mut pending = 0;
    for bit in PENDING {
        if r.next() & 1 != 0 {
            pending |= bit;
        }
    }
    // `SetHavokWeapon` and `SetIronSights` (`008a5eb0`, `008bb650`, this family's) are not reached.
    pending &= !(0x4000 | 0x10000);
    e.mem.set_u32(process + 0x424, pending);
    e.mem.set_u8(process + 0xe2, r.pick(&[0, 1, 1]) as u8);
    e.mem.set_u8(process + 0xe3, 1);
    e.mem.set_u8(process + 0x135, r.pick(&[0, 1]) as u8);
    // The process's slots' stand-in answers.
    answer(e, process, 0x618, pending);
    answer(e, process, 0x148, r.pick(&[entry, 0]));
    answer(e, process, 0x14c, r.pick(&[entry, 0]));
    answer(e, process, 0x3f0, r.pick(&[0, 1]));
    answer(e, process, 0x444, r.pick(&[0, 0x3f00_0000]));
    answer(e, process, 0x478, r.pick(&[0, 1, 5, 0x1f]));
    answer(e, process, 0x50c, r.pick(&FLOATS));
    answer(e, process, 0x184, r.pick(&[0, node]));
    answer(e, process, 0x6f4, r.pick(&[0, 1]));
    answer(e, process, 0x6ec, r.pick(&[0, 1]));
    answer(e, process, 0x4d0, r.pick(&[0, 0xc8, 0xc9]));
    answer(e, process, 0x2b0, r.pick(&[0, 1]));
    answer(e, process, 0x2b8, r.pick(&[0, 1]));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    answer(e, process, 0x718, value);
    answer(e, process, 0x724, r.pick(&[0, held]));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    answer(e, process, 0x728, value);
    answer(e, process, 0x454, r.pick(&[0, 1]));
    answer(e, process, 0x404, r.pick(&[0, 1]));
    answer(e, process, 0x27c, r.pick(&[0, base]));
    let value = r.pick(&[0, e.mem.alloc(0x40)]);
    answer(e, process, 0x1b8, value);
    e.mem.set_u8(base + 0x20, r.pick(&[8, 0x10, 3]) as u8);
    // The actor's slots' stand-in answers.
    let animation = e.mem.alloc(0x40);
    answer(e, actor, 0x1e4, r.pick(&[animation, animation, 0]));
    answer(e, actor, 0x22c, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x1d0, r.pick(&[node, node, 0]));
    answer(e, actor, 0x1f4, actor + 0x30);
    answer(e, actor, 0x21c, r.pick(&[0, 0, 1]));
    answer(e, actor, 0x100, r.pick(&[1, 1, 0]));
    answer(e, actor, 0x20c, r.pick(&[node, 0]));
    answer(e, actor, 0x218, r.pick(&[0, 1]));
    answer(e, actor, 0x1b0, r.pick(&[0, node]));
    answer(e, actor, 0x1ac, r.pick(&[0, node]));
    answer(e, actor, 0x1dc, actor + 0x30);
    answer(e, actor, 0x1d8, actor + 0x38);
    answer(e, actor, 0x1e8, r.next());
    // `008a7a90` (the pending flag 0x400's, this family's) ends at the actor's slot 0x214.
    answer(e, actor, 0x214, 1);
    answer(e, node, 0xc, r.pick(&[0, 1, 1]));
    answer(e, player, 0x1f4, player + 0x30);
    answer(e, player, 0x1d0, r.pick(&[node, 0]));
    answer(e, player, 0x1e4, r.pick(&[animation, 0]));
    answer(e, player, 0x100, 1);
    // The stand-ins' answers.
    for tag in [
        0x01, 0x10, 0x11, 0x12, 0x13, 0x15, 0x17, 0x1a, 0x1b, 0x21, 0x30, 0x31, 0x35, 0x36, 0x63,
        0x64, 0x76,
    ] {
        let value = r.pick(&[0, 1, 2, 0xff, e.mem.alloc(0x10)]);
        set_answer(e, tag, value);
    }
    for tag in [
        0x04, 0x0b, 0x1f, 0x3f, 0x40, 0x43, 0x44, 0x61, 0x62, 0x66, 0x7a, 0x92,
    ] {
        set_answer(e, tag, r.pick(&[0, 1]));
    }
    // The weapon form's test (`004c0c30`) passes: its other branch is `00899200` (this family's).
    // Tags 0x01 and 0x40 answer no stand-in now; their picks keep the later picks.
    set_answer(e, 0x1f, 1);
    set_answer(e, 0x08, r.pick(&[animation, 0]));
    set_answer(e, 0x60, r.pick(&[0, 1, 2, 3]));
    // The face data (`008adcb0`, this family's: the process's slot 0x144): none or an object with
    // slots (its slot 0xd8 is called).
    let face_data = object(e, 0x40);
    let value = r.pick(&[0, face_data]);
    answer(e, process, 0x144, value);
    set_answer(e, 0x0a, r.pick(&[0, 1, 2]));
    set_answer(e, 0x0c, r.pick(&[0, 3, 6]));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    set_answer(e, 0x0d, value);
    set_answer(e, 0x0e, r.pick(&[0, 3, 6]));
    set_answer(e, 0x33, base);
    let scene = e.mem.alloc(0x40);
    set_answer(e, 0x39, r.pick(&[scene, scene, 0]));
    let extra = e.mem.alloc(0x20);
    e.mem.set_u32(extra + 0xc, r.pick(&FLOATS));
    set_answer(e, 0x41, extra);
    set_answer(e, 0x45, node);
    set_answer(e, 0x48, r.pick(&FLOATS));
    set_answer(e, 0x50, r.pick(&FLOATS));
    set_answer(e, 0x53, r.pick(&FLOATS));
    let holder = e.mem.alloc(8);
    e.mem.set_u32(holder, r.next());
    set_answer(e, 0x54, r.pick(&[0, holder]));
    let value = r.pick(&[0, e.mem.alloc(0x20)]);
    set_answer(e, 0x56, value);
    set_answer(e, 0x57, r.pick(&FLOATS));
    let point = e.mem.alloc(0x10);
    for i in 0..3 {
        e.mem.set_u32(point + 4 * i, r.pick(&SMALL));
    }
    set_answer(e, 0x58, point);
    set_answer(e, 0x59, point);
    set_answer(e, 0x5a, r.pick(&FLOATS[..4]));
    let light = e.mem.alloc(0x10);
    set_answer(e, 0x5b, r.pick(&[0, light, light]));
    set_answer(e, LIGHT, light);
    set_answer(e, LIGHT_COUNT, r.pick(&[1, 2, 3]));
    set_answer(e, 0x74, r.pick(&FLOATS));
    set_answer(e, 0x78, r.pick(&FLOATS));
    // The cell's node (`005497a0`): the 3D's parent (an object with slots) or none.
    let value = r.pick(&[parent, 0, parent]);
    set_answer(e, 0x79, value);
    set_answer(e, 0x7f, r.pick(&[node, 0]));
    set_answer(e, 0x82, r.pick(&[node, 0]));
    set_answer(e, 0x83, r.pick(&[node, 0]));
    // The globals.
    e.mem
        .set_u32(FRAME_TIMER + 0xc, r.pick(&[0x3c88_8889, 0, 0x7f80_0001]));
    e.mem.set_u32(VATS_STATE + 8, r.pick(&[0, 4]));
    e.mem
        .set_u32(TIMER_RATE, r.pick(&[0x3f80_0000, 0x3f00_0000, 0]));
    e.mem.set_u32(NOTICE_LIMIT + 4, r.pick(&FLOATS));
    e.mem.set_u32(EVENT_LIFE + 4, r.pick(&FLOATS));
    e.mem
        .set_u32(FADE_PLAYER + 4, r.pick(&[0x3f80_0000, 0x4000_0000]));
    e.mem.set_u32(FADE_ACTOR + 4, r.pick(&[0x3f00_0000, 0]));
    // A fade out of another actor to the threshold (state 4, even seeds; no seed's picks reach it):
    // an alpha that the frame's step takes to exactly 0.0, which the fade's `< 0.0` keeps.
    if e.mem.u32(process + 0x3e8) == 4 && seed % 2 == 0 {
        let time = f32::from_bits(e.mem.u32(FRAME_TIMER + 0xc));
        let setting = f32::from_bits(e.mem.u32(FADE_ACTOR + 4));
        e.mem.set_u32(process + 0x3ec, (time / setting).to_bits());
    }
    e.mem.set_u8(RELOAD_GUARD, r.pick(&[0, 1]) as u8);
    let value = e.mem.alloc(0x10);
    e.mem.set_u32(SINGLETON, value);
    e.mem.set_u32(EXPLOSION_TIME, r.pick(&FLOATS));
    e.mem.set_u8(WARNING_ONCE, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(ENABLE_RESET, 0x3e80_0000);
    e.mem.set_u32(HUNDRED_FLOAT, 0x42c8_0000);
    for (at, value) in [
        (0x0101_2060u32, 0.0f64),
        (0x0101_2070, 1.0),
        (0x0101_1590, 2.0),
        (0x0101_7a40, 100.0),
        (0x0103_1148, 0.01),
        (0x0102_1928, 3.0),
    ] {
        e.mem.set_u64(at, value.to_bits());
    }
    for i in 0..4u32 {
        e.mem.set_u32(KIND_TABLE + 0x24 * i, r.next());
        e.mem.set_u32(GROUP_TABLE + 4 * i, r.pick(&[0, 1, 0x18]));
    }
    // The muzzle flash and the process lists' list of two.
    let flash = e.mem.alloc(0x20);
    e.mem.set_u32(flash + 0xc, r.pick(&[node, node, node, 0]));
    let value = r.pick(&[0, e.mem.alloc(0x10)]);
    e.mem.set_u32(flash + 0x10, value);
    let value = e.mem.alloc(0x10);
    e.mem.set_u32(flash + 0x14, value);
    e.mem.set_u32(flash + 0x18, r.pick(&[0, weapon]));
    e.mem.set_u32(flash + 0x1c, actor);
    e.mem.set_u8(flash, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(flash + 1, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(flash + 2, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(flash + 4, r.pick(&FLOATS));
    e.mem.set_u32(flash + 8, r.pick(&FLOATS));
    let other = e.mem.alloc(0x20);
    let copy = e.mem.bytes(flash, 0x20);
    e.mem.write(other, &copy);
    e.mem.set_u8(other, r.pick(&[0, 1]) as u8);
    let lists = e.mem.alloc(0x100);
    let second = e.mem.alloc(8);
    e.mem.set_u32(lists + 0x68, r.pick(&[flash, flash, 0]));
    e.mem.set_u32(lists + 0x6c, r.pick(&[second, 0]));
    e.mem.set_u32(second, other);
    // Four seeds where the actor is the player take the muzzle flash's player update off the main
    // thread with the warning not printed yet (no seed's picks reach it): the actor in a cell, with
    // a 3D and a fire node, and the flash with a node.
    if seed % 20 == 0 {
        e.mem.set_u32(actor + 0x40, cell);
        answer(e, actor, 0x1d0, node);
        answer(e, actor, 0x20c, node);
        set_answer(e, 0x7a, 1);
        e.mem.set_u8(WARNING_ONCE, 1);
        e.mem.set_u32(flash + 0xc, node);
    }
    if real_slots {
        let actor_picks: [(u32, u32, &[u32]); 7] = [
            (actor, 0x1e4, &[0x008b_70d0]),
            (actor, 0x22c, &[0x0088_44f0]),
            (actor, 0x1d0, &[0x0043_fcd0]),
            (actor, 0x1f4, &[0x008a_e4c0]),
            (actor, 0x21c, &[0x0047_c850]),
            (actor, 0x100, &[0x008d_0360, 0x0047_c850]),
            (actor, 0x20c, &[0x008b_e0a0]),
        ];
        let process_picks: [(u32, u32, &[u32]); 16] = [
            (process, 0x618, &[0x0047_27d0, 0x00ac_bb70]),
            (process, 0x61c, &[0x008d_96b0, 0x0048_3710]),
            (process, 0x148, &[0x008d_81e0, 0x00ac_bb70]),
            (process, 0x3f0, &[0x008d_8cf0, 0x0047_c850]),
            (process, 0x444, &[0x008d_83c0]),
            (process, 0x3f4, &[0x008d_8d10, 0x0045_34f0]),
            (process, 0x6f4, &[0x008d_82d0, 0x0047_c850]),
            (process, 0x6ec, &[0x008d_8290, 0x0047_c850]),
            (process, 0x478, &[0x008d_87e0, 0x0047_c850]),
            (process, 0x470, &[0x008d_87a0, 0x0048_3710]),
            (process, 0x1b8, &[0x0060_2150]),
            (process, 0x50c, &[0x008d_94f0]),
            (process, 0x510, &[0x008d_9510, 0x0045_34f0]),
            (process, 0x738, &[0x008d_94d0, 0x0045_34f0]),
            (process, 0x184, &[0x0050_2430, 0x00ac_bb70]),
            (process, 0x188, &[0x008d_82f0, 0x0045_34f0]),
        ];
        for (o, s, targets) in actor_picks.iter().chain(&process_picks) {
            if r.pick(&[0, 1, 1]) != 0 {
                let target = targets[(r.next() as usize) % targets.len()];
                real(e, *o, *s, target);
            }
        }
        if player != actor {
            for (s, target) in [
                (0x1d0, 0x0043_fcd0),
                (0x1f4, 0x008a_e4c0),
                (0x1e4, 0x008b_70d0),
            ] {
                if r.pick(&[0, 1]) != 0 {
                    real(e, player, s, target);
                }
            }
        }
    }
    // The thread test (`008c7aa0`, typed): the gate's value word (`0043d4d0`'s answer) above 1 for
    // two thirds of the seeds and those of the warning, with the enabled flag set, takes its tests
    // (the stages, all 0, answer yes); the queue's object (`011df1a8`) for the attach.
    let gate = e.mem.alloc(4);
    let on = seed % 20 == 0 || seed % 3 != 0;
    e.mem.set_u32(gate, if on { 2 } else { 0 });
    set_answer(e, 0x7b, gate);
    e.mem.set_u8(0x011d_fa19, 1);
    let queue = e.mem.alloc(0x10);
    e.mem.set_u32(0x011d_f1a8, queue);
    World {
        actor,
        process,
        flash,
        lists,
        node,
    }
}

/// Small ordinary floats (positions, transforms).
const SMALL: [u32; 6] = [
    0,
    0x3f00_0000,
    0x3f80_0000,
    0xbf80_0000,
    0x4000_0000,
    0x3e80_0000,
];

/// The callees the typed code does in place (one-load getters and setters, and the slot bodies
/// it answers in place): left out of the translation's calls.
const IN_PLACE: &[u32] = &[
    0x0068_15c0,
    0x0060_2150,
    0x008d_8520,
    0x0044_ddc0,
    0x0072_6070,
    0x0055_9450,
    0x0049_3bb0,
    0x0041_ca90,
    0x0080_41a0,
    0x0040_3e20,
    0x0084_d030,
    0x0071_6440,
    0x0044_1110,
    0x0046_1130,
    0x0044_0460,
    0x0043_fa80,
    0x0096_11e0,
    0x0093_73f0,
    0x008d_6f30,
    0x0084_e3a0,
    0x007a_f430,
    0x005d_43c0,
    0x0045_6630,
    0x0082_56d0,
    0x008d_0360,
    0x0047_c850,
    0x00ac_bb70,
    0x0048_3710,
    0x0045_34f0,
    0x0047_27d0,
    0x008d_81e0,
    0x008d_96b0,
    0x008d_8cf0,
    0x008d_83c0,
    0x008d_8d10,
    0x008d_82d0,
    0x008d_8290,
    0x008d_87e0,
    0x008d_87a0,
    0x008d_94f0,
    0x008d_9510,
    0x008d_94d0,
    0x0050_2430,
    0x008d_82f0,
];

/// The other families' typed callees, by address in these tests (stand-ins or their translations).
const BY_ADDRESS: &[u32] = &[
    0x0043_d4d0,
    0x0040_fc90,
    0x0044_edb0,
    0x0043_fcd0,
    0x008a_e4c0,
    0x0088_44f0,
    0x004c_8f30,
    0x0045_cec0,
    0x0041_81e0,
    0x0045_0b80,
    0x00b5_b1c0,
    0x00b5_eeb0,
    0x0042_2820,
    0x0070_4ad0,
    0x0045_bc00,
    0x004b_6dc0,
    0x00b5_b4d0,
    0x00b9_bc50,
    0x0040_4010,
    0x0042_5fd0,
    0x0047_6a80,
    0x0047_68c0,
    0x004a_0bd0,
    0x004b_4500,
    0x0043_9180,
    0x0062_c250,
    0x0043_d410,
    0x00a5_9c60,
    0x0043_b480,
    0x0043_b4a0,
    0x0041_3f40,
    0x00ec_7ec0,
    0x0049_3bb0,
    0x005f_2370,
    0x005f_2420,
    0x005f_2440,
    0x0043_01b0,
    0x0064_50c0,
    0x0095_0a60,
    0x0040_3e20,
];

/// The common part of every test here.
trait Common {
    fn common(self) -> Diff;
    /// For the members that are themselves in [`IN_PLACE`]: nothing left out.
    fn plain(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .ignore_calls(IN_PLACE)
            .max_calls(8000)
            .stack_bytes(0x40)
    }
    fn plain(self) -> Diff {
        self.family(&AI).family(&leaf::LEAVES).max_calls(100)
    }
}

/// A process block of a seed (0x800 bytes of the seed's words).
fn block(e: &mut Engine, seed: u32) -> u32 {
    let mut r = Rng(u64::from(seed) | 0x1_0000_0000);
    let b = e.mem.alloc(0x800);
    for at in (0..0x800).step_by(4) {
        e.mem.set_u32(b + at, r.pick(&FLOATS));
    }
    b
}

#[test]
fn step_pending_actions() {
    Diff::new(entry!(0x008b_a600, actor_step::pending_actions(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .max_cases(192)
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(1) != 0);
            vec![w.actor]
        })
        .run()
        .assert_same();
}

#[test]
fn step_back_pack_test() {
    Diff::new(entry!(
        0x008b_a3e0,
        actor_step::back_pack_test(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..24]), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_power_armor_test() {
    Diff::new(entry!(
        0x008b_a410,
        actor_step::power_armor_test(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..24]), Input::Flag])
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_update_3d_model() {
    Diff::new(entry!(
        0x008f_69e0,
        actor_step::update_3d_model(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .max_cases(128)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.process, w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_notice_target() {
    Diff::new(entry!(0x0093_6f50, actor_step::notice_target(u32, u8)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..48]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(2) != 0);
            vec![w.actor, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn step_within_notice_limit() {
    Diff::new(entry!(0x0093_6ef0, actor_step::within_notice_limit(u32) -> bool))
        .common()
        .inputs(&[Input::Of(&SEEDS[..48]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(1) != 0);
            vec![w.actor]
        })
        .run()
        .assert_same();
}

#[test]
fn step_notice_flag() {
    Diff::new(entry!(0x0093_6fb0, actor_step::notice_flag(u32) -> bool))
        .plain()
        .ignore_calls(&[0x0045_6630])
        .inputs(&[Input::Of(&SEEDS[..16])])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            vec![w.node]
        })
        .run()
        .assert_same();
}

#[test]
fn step_expired_detection_event() {
    Diff::new(entry!(
        0x0090_3f90,
        actor_step::check_expired_detection_event(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.process]
    })
    .run()
    .assert_same();
}

#[test]
fn step_light_value() {
    Diff::new(entry!(
        0x0092_2b80,
        actor_step::calculate_light_value(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag, Input::Flag])
    .max_cases(192)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        vec![w.process, w.actor, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn step_reparent_weapon() {
    Diff::new(entry!(
        0x0092_3020,
        actor_step::update_reparent_weapon(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .max_cases(128)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.process, w.actor]
    })
    .run()
    .assert_same();
}

/// The elapsed times the muzzle flashes get: a 60th of a second, 0.0 and a signalling NaN.
const TIMES: [u32; 3] = [0x3c88_8889, 0, 0x7f80_0001];

#[test]
fn step_flash_update() {
    Diff::new(entry!(
        0x009b_b080,
        actor_step::flash_update(Ptr<_>, f32, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Flag])
    .max_cases(192)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        vec![w.flash, case.word(1), w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_flash_position() {
    Diff::new(entry!(
        0x009b_b240,
        actor_step::flash_position_3d(Ptr<_>, Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .max_cases(128)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.flash, w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_flash_fire() {
    Diff::new(entry!(0x009b_b690, actor_step::flash_fire(Ptr<_>)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..32])])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            vec![w.flash]
        })
        .run()
        .assert_same();
}

#[test]
fn step_update_flashes() {
    Diff::new(entry!(0x0097_8890, actor_step::update_flashes(Ptr<_>, f32)))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES[..2])])
        .max_cases(96)
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            vec![w.lists, case.word(1)]
        })
        .run()
        .assert_same();
    // A signalling NaN frame time reaches `MuzzleFlash::Update` (`009bb080`, a stand-in here: this
    // Diff names no AI family, so the typed call goes by address) quieted, as the exe's `FLD`/`FSTP`
    // (00978917) passes it.
    Diff::new(entry!(0x0097_8890, actor_step::update_flashes(Ptr<_>, f32)))
        .family(&leaf::LEAVES)
        .goes_by_address(BY_ADDRESS)
        .goes_by_address(&[0x009b_b080])
        .ignore_calls(IN_PLACE)
        .max_calls(8000)
        .stack_bytes(0x40)
        .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(&TIMES)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            e.register(0x009b_b080, logged::<0x86>);
            vec![w.lists, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn step_actor_fire_node() {
    Diff::new(entry!(
        0x008b_e0a0,
        actor_step::actor_fire_node(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .max_cases(96)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(1) != 0);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_fade_update() {
    Diff::new(entry!(
        0x008f_ec10,
        actor_step::fade_update(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.process, w.actor]
    })
    .run()
    .assert_same();
}

#[test]
fn step_explosion() {
    Diff::new(entry!(0x009b_17a0, actor_step::explosion_step(Ptr<_>, u32)))
        .common()
        .inputs(&[Input::Of(&SEEDS[..48]), Input::Flag])
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(1) != 0);
            vec![w.actor, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn step_without_cell() {
    Diff::new(entry!(
        0x009a_d5f0,
        actor_step::without_cell(Ptr<_>) -> bool
    ))
    .plain()
    .ignore_calls(&[0x008d_6f30])
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        vec![w.actor]
    })
    .run()
    .assert_same();
}

// ---- The one-load getters and setters -------------------------------------------------------

#[test]
fn step_clear_post_animation_actions() {
    Diff::new(entry!(
        0x008d_96b0,
        actor_step::clear_post_animation_actions(Ptr<_>)
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_automatic_fire() {
    Diff::new(entry!(
        0x008d_8cf0,
        actor_step::automatic_fire(Ptr<_>) -> u8
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_set_automatic_fire() {
    Diff::new(entry!(
        0x008d_8d10,
        actor_step::set_automatic_fire(Ptr<_>, u8)
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Word])
    .setup(|e, case| vec![block(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn step_automatic_shot_delay() {
    Diff::new(entry!(
        0x008d_83c0,
        actor_step::automatic_shot_delay(Ptr<_>) -> f32
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_back_pack_worn() {
    Diff::new(entry!(
        0x008d_82d0,
        actor_step::back_pack_worn(Ptr<_>) -> u8
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_power_armor_worn() {
    Diff::new(entry!(
        0x008d_8290,
        actor_step::power_armor_worn(Ptr<_>) -> u8
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_update_flags() {
    Diff::new(entry!(0x008d_87e0, actor_step::update_flags(Ptr<_>) -> u8))
        .plain()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| vec![block(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn step_clear_update_flags() {
    Diff::new(entry!(0x008d_87a0, actor_step::clear_update_flags(Ptr<_>)))
        .plain()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| vec![block(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn step_light_level_timer() {
    Diff::new(entry!(
        0x008d_94f0,
        actor_step::light_level_timer(Ptr<_>) -> f32
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..8])])
    .setup(|e, case| vec![block(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn step_set_light_level_timer() {
    Diff::new(entry!(
        0x008d_9510,
        actor_step::set_light_level_timer(Ptr<_>, f32)
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..4]), Input::Of(&FLOATS)])
    .setup(|e, case| vec![block(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn step_set_light_level() {
    Diff::new(entry!(
        0x008d_94d0,
        actor_step::set_light_level(Ptr<_>, f32)
    ))
    .plain()
    .inputs(&[Input::Of(&SEEDS[..4]), Input::Of(&FLOATS)])
    .setup(|e, case| vec![block(e, case.word(0)), case.word(1)])
    .run()
    .assert_same();
}

#[test]
fn step_fire_node() {
    Diff::new(entry!(0x0050_2430, actor_step::fire_node(Ptr<_>) -> u32))
        .plain()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| vec![block(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn step_set_fire_node() {
    Diff::new(entry!(0x008d_82f0, actor_step::set_fire_node(Ptr<_>, u32)))
        .plain()
        .inputs(&[Input::Of(&SEEDS[..8]), Input::Word])
        .setup(|e, case| vec![block(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn step_member_at_d4() {
    Diff::new(entry!(0x0092_3000, actor_step::member_at_d4(u32) -> u32))
        .plain()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn step_byte_at_18() {
    Diff::new(entry!(0x0097_8400, actor_step::byte_at_18(Ptr<_>) -> u8))
        .plain()
        .inputs(&[Input::Of(&SEEDS[..8])])
        .setup(|e, case| vec![block(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn step_fading_out() {
    Diff::new(entry!(0x008f_f080, actor_step::fading_out(Ptr<_>) -> bool))
        .plain()
        .inputs(&[Input::Of(&[0, 2, 3, 4, 6, 7, 0xffff_fffd])])
        .setup(|e, case| {
            let b = e.mem.alloc(0x400);
            e.mem.set_u32(b + 0x3e8, case.word(0));
            vec![b]
        })
        .run()
        .assert_same();
}

// ---- The branches the worlds reach -----------------------------------------------------------

/// How many logged words carry `tag` (a stand-in's tag or 0x8000 | a slot) in the low half.
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG).min(LOG_MAX);
    (0..n)
        .filter(|i| e.mem.u32(LOG + 4 + 8 * i) & 0xffff == tag)
        .count() as u32
}

/// Each row's branch (shown by a stand-in's tag or a slot's) is taken by some seed of 96 on the
/// translations, with real slots or not: the Diffs above compare those branches.
#[test]
fn step_bodies_reach_their_branches() {
    // (row, function, which words: 0 actor, 1 process and actor, 2 flash and the time and actor,
    // 3 flash and actor, 4 the process lists and the time, 5 process, 6 actor and 0, 7 process and
    // actor and 0; the tag that shows it)
    let rows: &[(&str, u32, u32, u32)] = &[
        ("008ba600: group 0xe0 played", 0x008b_a600, 0, 0x02),
        ("008ba600: the queued attack", 0x008b_a600, 0, 0x03),
        (
            "008ba600: the automatic fire cleared",
            0x008b_a600,
            0,
            0x8000 | 0x3f4,
        ),
        ("008ba600: 0x1000", 0x008b_a600, 0, 0x05),
        (
            "008ba600: 0x800 through slot 0xd8",
            0x008b_a600,
            0,
            0x8000 | 0xd8,
        ),
        ("008ba600: 0x800 cleared", 0x008b_a600, 0, 0x8000 | 0x614),
        ("008ba600: 0x400", 0x008b_a600, 0, 0x06),
        ("008ba600: 0x8000", 0x008b_a600, 0, 0x07),
        ("008ba600: the ammunition queued", 0x008b_a600, 0, 0x0f),
        ("008ba600: the reload", 0x008b_a600, 0, 0x14),
        ("008ba600: the best group", 0x008b_a600, 0, 0x11),
        ("008ba600: the weapon form prepared", 0x008b_a600, 0, 0x20),
        ("008ba600: the action flag", 0x008b_a600, 0, 0x25),
        (
            "008ba600: the weapon equipped",
            0x008b_a600,
            0,
            0x8000 | 0x3ec,
        ),
        ("008ba600: out of the furniture", 0x008b_a600, 0, 0x16),
        (
            "008ba600: the furniture's slot 0x708",
            0x008b_a600,
            0,
            0x8000 | 0x708,
        ),
        ("008ba600: the queued idle played", 0x008b_a600, 0, 0x18),
        ("008ba600: slot 0x70c", 0x008b_a600, 0, 0x8000 | 0x70c),
        ("008ba600: the loaded idle", 0x008b_a600, 0, 0x19),
        ("008ba600: the shell casing", 0x008b_a600, 0, 0x1d),
        ("008f69e0: the head's palette", 0x008f_69e0, 1, 0x32),
        ("008f69e0: ClearHead", 0x008f_69e0, 1, 0x34),
        ("008f69e0: the race's EGT data", 0x008f_69e0, 1, 0x38),
        ("008f69e0: the 3D reloaded", 0x008f_69e0, 1, 0x3b),
        ("008f69e0: the save form", 0x008f_69e0, 1, 0x3e),
        ("008f69e0: the refraction", 0x008f_69e0, 1, 0x8000 | 0x384),
        ("008f69e0: the alpha", 0x008f_69e0, 1, 0x8000 | 0x41c),
        ("008f69e0: the reference id", 0x008f_69e0, 1, 0x47),
        ("008f69e0: flag 0x10", 0x008f_69e0, 1, 0x49),
        (
            "00922b80: the timer runs down",
            0x0092_2b80,
            7,
            0x8000 | 0x510,
        ),
        ("00922b80: the lights summed", 0x0092_2b80, 7, 0x5a),
        ("00922b80: the next light", 0x0092_2b80, 7, 0x5c),
        ("00922b80: the player's light", 0x0092_2b80, 7, 0x57),
        ("00922b80: no scene", 0x0092_2b80, 7, 0x46),
        ("00922b80: the node pair", 0x0092_2b80, 7, 0x58),
        ("00922b80: the light level", 0x0092_2b80, 7, 0x8000 | 0x738),
        ("00923020: the KF files", 0x0092_3020, 1, 0x65),
        ("00923020: the weapon reparented", 0x0092_3020, 1, 0x68),
        ("00923020: the weapon removed", 0x0092_3020, 1, 0x67),
        ("009bb080: hidden", 0x009b_b080, 2, 0x70),
        ("009bb080: the addon nodes added", 0x009b_b080, 2, 0x71),
        ("009bb080: the addon nodes removed", 0x009b_b080, 2, 0x72),
        ("009bb080: the light", 0x009b_b080, 2, 0x73),
        ("009bb080: the duration reloaded", 0x009b_b080, 2, 0x74),
        ("009bb240: attached", 0x009b_b240, 3, 0x8000 | 0xdc),
        ("009bb240: attached by the queue", 0x009b_b240, 3, 0x7c),
        ("009bb240: the player's update", 0x009b_b240, 3, 0x81),
        ("009bb240: the warning", 0x009b_b240, 3, 0x80),
        ("009bb240: the weapon's fire node", 0x009b_b240, 3, 0x7f),
        ("00978890: a flash deleted", 0x0097_8890, 4, 0x75),
        ("008be0a0: the weapon's fire node", 0x008b_e0a0, 0, 0x7f),
        ("008be0a0: the node by name", 0x008b_e0a0, 0, 0x83),
        ("008be0a0: the player's 3D", 0x008b_e0a0, 0, 0x82),
        ("008fec10: the alpha", 0x008f_ec10, 1, 0x8000 | 0x41c),
        ("008fec10: moved", 0x008f_ec10, 1, 0x90),
        ("008fec10: activated", 0x008f_ec10, 1, 0x91),
        ("008fec10: faded in", 0x008f_ec10, 1, 0x93),
        ("008fec10: disabled", 0x008f_ec10, 1, 0x94),
        ("008fec10: slot 0xc4", 0x008f_ec10, 1, 0x8000 | 0xc4),
        ("00903f90: the event freed", 0x0090_3f90, 5, 0x51),
        ("009b17a0: the 3D updated", 0x009b_17a0, 6, 0x81),
    ];
    // One engine a call (function and words) of a seed: its log shows each of that call's rows.
    let mut calls: Vec<(u32, u32)> = rows.iter().map(|row| (row.1, row.2)).collect();
    calls.sort_unstable();
    calls.dedup();
    let mut taken = vec![0u32; rows.len()];
    for seed in SEEDS {
        for real_slots in [false, true] {
            for &(function, kind) in &calls {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed, real_slots);
                // The AI family's callees that the Diffs run as themselves, as logged stand-ins
                // here, where no family is on: each shows its branch.
                for (addr, f) in [
                    (
                        0x008b_0bd0u32,
                        logged::<0x46> as fn(&mut Engine, &[u32]) -> Ret,
                    ),
                    (0x0089_3a40, logged::<0x03>),
                    (0x008a_7a90, logged::<0x06>),
                    (0x0089_4940, logged::<0x07>),
                    (0x0088_c650, logged::<0x0f>),
                    (0x008a_73e0, logged::<0x14>),
                    (0x0088_d640, logged::<0x16>),
                ] {
                    e.register(addr, f);
                }
                let words = match kind {
                    0 => vec![w.actor],
                    1 => vec![w.process, w.actor],
                    6 => vec![w.actor, 0],
                    7 => vec![w.process, w.actor, 0],
                    2 => vec![w.flash, 0x3c88_8889, w.actor],
                    3 => vec![w.flash, w.actor],
                    4 => vec![w.lists, 0x3c88_8889],
                    _ => vec![w.process],
                };
                e.call(function, &words);
                for (row, t) in rows.iter().zip(taken.iter_mut()) {
                    if (row.1, row.2) == (function, kind) {
                        *t += u32::from(count(&e, row.3) > 0);
                    }
                }
            }
        }
    }
    let missed: Vec<&str> = rows
        .iter()
        .zip(&taken)
        .filter(|(_, n)| **n == 0)
        .map(|(row, _)| row.0)
        .collect();
    assert!(missed.is_empty(), "branches no seed reaches: {missed:?}");
}
