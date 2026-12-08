//! The differential test of the AI family's actors' per-frame bodies (`engine_typed::ai::actor_frame`)
//! against their translations: the actor's update with the frame time (`00886360`), the step of an
//! actor that is not the player (`00887b90`), the animation step (`00888070`) and its movement
//! without a world update (`008885a0`), the swimming flag (`00884990`), the mover's flags and move
//! mode (`008846e0`, `009ddb70`), the actor values (`00880580`, `008805f0`, `008803a0`,
//! `009002b0`), the knock-down test and its two helpers (`008845a0`, `00884690`, `008846c0`), the
//! creature lip-sync setter and run-once test (`0087d7d0`, `008d8310`) and the one-load getters.
//!
//! The world of a seed: an actor (its own vtable of stand-in slots that log and answer a word each,
//! form flags, a base form with a component and data, a parent cell, a mover, the timers, the life
//! state and the bytes the bodies test), its process (a vtable of stand-ins, a level, the words the
//! getters read), the player and its process, the actor value owner, a 3D, an animation, a
//! package, and the globals (the frame time, VATS, the calendar's default day, the settings). Now
//! and then the actor's and the process's slots hold the exe's real bodies, so the typed side's
//! answers in place and typed calls are compared too. The AI family's callees run as themselves;
//! every other callee is a stand-in that logs its words and answers the seed's word.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::ai::{actor_frame, AI};
use engine_typed::cell_refs::CELL_REFS;

const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;
/// The log (a count, then tag and word pairs) and the stand-ins' answers (one word a tag).
const LOG: u32 = 0x0300_0000;
const ANSWERS: u32 = LOG + 0x3f00;
/// The player, the frame timer's time, VATS' mode and target, the calendar's default day.
const PLAYER: u32 = 0x011d_ea3c;
const FRAME_TIME: u32 = 0x011f_6394 + 0xc;
const VATS_MODE: u32 = 0x011f_2250 + 8;
const VATS_TARGET: u32 = 0x011f_21cc;
const DEFAULT_DAY: u32 = 0x0101_8f8c;
/// The C runtime's `__sse2_available`.
const SSE2_AVAILABLE: u32 = 0x0127_0a6c;
/// The getters' objects: the actor (0) or its process (1).
static OBJECTS: [u32; 2] = [0, 1];
/// The world's seeds.
const SEEDS: [u32; 128] = seeds();

const fn seeds() -> [u32; 128] {
    let mut s = [0u32; 128];
    let mut i = 0;
    while i < 128 {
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

/// A stand-in that logs its words under `TAG` and answers the tag's word as a float in `ST0`.
fn logged_float<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret {
        st0: f64::from(f32::from_bits(e.mem.u32(ANSWERS + 4 * (TAG & 0x3f)))),
        ..Ret::default()
    }
}

/// A callee of the timed update or the magic update: logs its words under `TAG`, answers 0.
fn generic<const TAG: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, TAG, a);
    Ret::default()
}

/// The stand-in for a slot: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// The stand-in for a slot answering a float in `ST0` (the object's word for it).
fn slot_float<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    Ret {
        st0: f64::from(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT))),
        ..Ret::default()
    }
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

/// The stand-ins (tags 0x01-0x3f answer their word; slots log 0x8000 | slot) and the exe's data.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    for page in [
        0x0101_2000,
        0x0101_7000,
        0x0101_8000,
        0x0102_9000,
        0x0108_4000,
        0x011c_3000,
        0x011c_6000,
        0x011c_a000,
        0x011c_d000,
        0x011d_0000,
        0x011d_e000,
        0x011d_f000,
        0x011e_0000,
        0x011f_1000,
        0x011f_2000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u64(0x0101_2060, 0);
    e.mem.set_u64(0x0101_2070, 1.0f64.to_bits());
    e.mem.set_u64(0x0101_7b70, 1000.0f64.to_bits());
    // The C runtime has SSE2, as on every machine the game runs on (`_ftol2`'s SSE2 path).
    e.mem.set_u32(SSE2_AVAILABLE, 1);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    slots!(0x0 0x8 0xc 0x10 0x20 0x24 0x28 0x30 0xd8 0xf8 0xfc 0x100 0x140 0x1b8 0x1d0 0x1e4 0x1f4 0x208 0x20c 0x21c 0x22c 0x230 0x26c 0x28c 0x2a0 0x324 0x35c 0x360 0x38c 0x398 0x3ac 0x3e4 0x40c 0x41c 0x454 0x464 0x4b4 0x6b8 0x740 0x744 0x748 0x74c 0x750
        0x4 0x14 0x34 0x40 0x148 0x3d8 0x3dc 0x3e8 0x470 0x478 0x700 0x424 0x428
        0x48 0x214 0x294 0x2f4 0x390 0x404 0x434 0x44c 0x534 0x610 0x678 0x6ec 0x6f4);
    e.register(VT_FN + 0x39c, slot_float::<0x39c>);
    // Slot 0x48c also sets the flag its second word points at (tag 0x3e's answer, a byte).
    e.register(VT_FN + 0x48c, |e, a| {
        let flag = e.mem.u8(ANSWERS + 4 * 0x3e);
        if let Some(&at) = a.get(2) {
            e.mem.set_u8(at, flag);
        }
        slot_float::<0x48c>(e, a)
    });
    e.register(VT_FN + 0x69c, slot_float::<0x69c>);
    // The other families' typed callees (by address here) and the exe's callees.
    e.register(0x0088_44f0, logged::<0x01>);
    e.register(0x0043_fcd0, |e, a| {
        log_words(e, 0x02, a);
        ret(e.mem.u32(a[0] + 0x64))
    });
    e.register(0x008a_e4c0, |e, a| {
        log_words(e, 0x03, a);
        ret(e.mem.u32(a[0] + 0x30))
    });
    e.register(0x005f_0c80, logged::<0x04>);
    e.register(0x0042_1400, logged::<0x05>);
    e.register(0x0042_e040, logged::<0x06>);
    e.register(0x0041_d7b0, logged::<0x07>);
    e.register(0x0067_8610, logged::<0x08>);
    e.register(0x009c_8d60, logged_float::<0x0a>);
    e.register(0x0049_39d0, logged::<0x0d>);
    e.register(0x0047_f060, logged::<0x0e>);
    e.register(0x0040_6d70, |e, a| {
        log_words(e, 0x0f, a);
        ret(u32::from(e.mem.u32(ANSWERS + 4 * 0x0f) & a[1] != 0))
    });
    e.register(0x0066_ed60, |e, a| {
        log_words(e, 0x11, a);
        let result = e.mem.u32(ANSWERS + 4 * 0x31);
        e.mem.set_u32(a[2], result);
        ret(e.mem.u32(ANSWERS + 4 * 0x11))
    });
    e.register(0x0046_1580, logged::<0x16>);
    e.register(0x0070_2680, logged::<0x17>);
    e.register(0x0042_5fd0, logged::<0x1a>);
    e.register(0x0055_0200, |e, a| {
        log_words(e, 0x1b, a);
        let x = e.mem.u32(a[1]);
        log(e, 0x1b | 0x0010_0000, x);
        ret(e.mem.u32(ANSWERS + 4 * 0x1b))
    });
    e.register(0x0057_3800, logged::<0x1d>);
    // The timed update and the magic update (`008b3230`, `008c3c40`, this family's) run on both
    // sides: their callees by address, and the other families' they call (by address here), log their
    // words and answer 0; the profiling scope's enter logs under its scope id (0x300 | id: 0x32d the
    // timed update's, 0x332 the magic's); the sound data (`004e75d0`) is the block it is given.
    e.register(0x0040_4eb0, |e, a| {
        log_words(e, 0x300 | (a[1] & 0xff), a);
        ret(0)
    });
    e.register(0x004e_75d0, |e, a| {
        log_words(e, 0x3ff, a);
        e.mem.set_u32(a[1] + 4, 0);
        ret(a[1])
    });
    macro_rules! generic_at {
        ($($i:literal => $a:literal),* $(,)?) => { $( e.register($a, generic::<$i>); )* };
    }
    generic_at!(
        0x400 => 0x0040_4ee0, 0x401 => 0x0086_7950, 0x402 => 0x0048_f7f0, 0x403 => 0x005f_2420,
        0x405 => 0x0081_8b10, 0x406 => 0x0082_3c40,
        0x408 => 0x0057_9670, 0x40a => 0x0064_8b00,
        0x40c => 0x0064_8050, 0x40d => 0x0066_dda0, 0x40e => 0x005e_58f0, 0x40f => 0x004e_3d00,
        0x410 => 0x0059_f3a0, 0x411 => 0x005f_92d0, 0x412 => 0x0049_38e0,
        0x414 => 0x0041_a250, 0x415 => 0x0041_8980, 0x416 => 0x00ad_8930, 0x417 => 0x00ad_8ce0,
        0x418 => 0x005e_39b0, 0x419 => 0x0051_1840, 0x41a => 0x0045_3a70, 0x41b => 0x00ad_7480,
        0x41c => 0x0041_8900, 0x41d => 0x004f_15a0, 0x41e => 0x0041_a280, 0x41f => 0x00ad_8f20,
        0x420 => 0x0068_a7d0, 0x421 => 0x00ad_8830, 0x422 => 0x00ad_88f0, 0x423 => 0x00ad_8d10,
    );
    e.register(0x0086_7e30, logged::<0x22>);
    e.register(0x0086_7ef0, logged::<0x26>);
    // The animation step's callees.
    e.register(0x0056_7050, logged::<0x28>);
    e.register(0x0049_4710, logged::<0x29>);
    e.register(0x004d_50e0, logged_float::<0x2a>);
    e.register(0x0049_bdc0, logged::<0x2b>);
    // The form's type: the byte at +4 of a form, as both the translations' calls and the typed
    // code's reads in place see it; a null form (the death step's actor without a base form, which
    // the exe would read through) answers tag 0x2c's word.
    e.register(0x0040_1170, |e, a| {
        ret(if a[0] == 0 {
            e.mem.u32(ANSWERS + 4 * 0x2c)
        } else {
            u32::from(e.mem.u8(a[0] + 4))
        })
    });
    // The merchant container's respawn test's callees (`0056ae60` is the cell references
    // family's): the extra data list's leveled creature and the template test answer a word the
    // world keeps beside what they are handed.
    e.register(0x0042_16d0, |e, a| {
        log_words(e, MERCHANT_LEVELED, a);
        ret(e.mem.u32(a[0] + 4))
    });
    e.register(0x0047_cdb0, |e, a| {
        log_words(e, MERCHANT_TEMPLATE, a);
        ret(e.mem.u32(a[0] + 4))
    });
    e.register(0x0049_55c0, logged::<0x2e>);
    e.register(0x0049_1040, logged::<0x2f>);
    e.register(0x0050_8100, logged_float::<0x30>);
    e.register(0x0098_adb0, logged::<0x32>);
    e.register(0x0049_1180, logged::<0x33>);
    e.register(0x0049_3900, logged::<0x34>);
    // The queued animation's play (`008b28c0`), the iron sights (`008bbc10`, the process's slot
    // 0x404) and the group lookup (`00897910`), the AI family's, run as themselves: the attack, aim
    // and iron sights type tests and the play answer their words, a group's type is its low byte,
    // the best pick finds what it is asked for when its word is set (else none), the clear answers
    // 0; the VATS playback's end (`009c8950`, for the player in VATS with the mover's flag 0x800)
    // answers 0.
    e.register(0x005f_2540, logged::<0x13>);
    e.register(0x005f_2630, logged::<0x14>);
    e.register(0x005f_2750, logged::<0x1e>);
    e.register(0x005f_2440, |_, a| ret(a[0] & 0xff));
    e.register(0x0049_5740, |e, a| {
        log_words(e, 0x27, a);
        ret(if e.mem.u32(ANSWERS + 4 * 0x27) != 0 {
            a[1]
        } else {
            0xff
        })
    });
    e.register(0x0049_4740, logged::<0x15>);
    e.register(0x0049_6080, generic::<0x424>);
    e.register(0x009c_8950, generic::<0x425>);
    // The death section's life state (`008a1800`) and weapon drop (`0089f580`), the AI family's, run
    // as themselves: the fade in (`008fe8f0`) answers 0. The animations' pick (`00895110`) runs as
    // itself; the player not in the third person prints its message (`005b5e40`, answers 0).
    e.register(0x008f_e8f0, generic::<0x426>);
    e.register(0x005b_5e40, generic::<0x427>);
    // The mover's response (`008985d0`, the AI family's) runs as itself: the new package
    // (`00670b90`) is tag 0x24's word, its procedure (`006777b0`) and its flag (`00826b90`) answer 0.
    e.register(0x0067_0b90, logged::<0x24>);
    e.register(0x0067_77b0, generic::<0x428>);
    e.register(0x0082_6b90, generic::<0x429>);
    e.register(0x0088_85e0, logged::<0x37>);
    // The temporary change list's (`0096e870`, this family's) callees: the contains test, the
    // push and the desired level.
    e.register(0x005f_65d0, logged::<0x39>);
    e.register(0x005a_e3d0, logged::<0x3a>);
    e.register(0x0093_34b0, logged::<0x3b>);
    // The target notice's distance (`00572380`, `HighProcess::Update3dModel`'s last step).
    e.register(0x0057_2380, logged_float::<0x3c>);
    // `PlayerCharacter::IsSleepingorResting`.
}

/// The objects of a seed's world.
struct World {
    actor: u32,
    process: u32,
    animation: u32,
    base: u32,
}

/// A float's bits from the seed's picks.
const FLOATS: [u32; 6] = [
    0xbf80_0000,
    0,
    0x3f00_0000,
    0x4120_0000,
    0x7fc0_0000,
    0x3d88_8889,
];

/// The world of seed `seed` (see the file's comment). With `real_slots`, the seed picks for each
/// of the actor's and the process's slots that have a known body whether it holds that body.
fn world(e: &mut Engine, seed: u32, real_slots: bool) -> World {
    stand_ins(e);
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ ((u64::from(seed) << 20) | u64::from(seed)));
    let actor = object(e, 0x700);
    let process = object(e, 0x800);
    let player = object(e, 0x700);
    let player_process = object(e, 0x800);
    e.mem.set_u32(player + 0x68, player_process);
    e.mem.set_u32(
        PLAYER,
        if r.pick(&[0, 0, 0, 1]) == 1 {
            actor
        } else {
            player
        },
    );
    e.mem
        .set_u32(player + 0x654, r.pick(&[0, 0, 0, 3, 0xffff_fff0]));
    e.mem.set_u32(actor + 0x654, r.pick(&[0, 0, 3]));
    // The actor: form flags, the base form (its component at +0x100 with a vtable, its data at
    // +0x30), the parent cell, the mover, the actor value owner, the fields the bodies test.
    e.mem
        .set_u32(actor + 8, r.pick(&[0, 0, 0, 0x800, 0x0020_0000]));
    // The base form: made for every actor (the actor values read its component), given to the
    // actor for three seeds in four.
    let base = e.mem.alloc(0x200);
    let component = object(e, 0x10);
    let component_vt = e.mem.u32(component);
    e.mem.set_u32(base + 0x100, component_vt);
    answer(e, base + 0x100, 8, r.pick(&[0, 5, 0xffff_fffe, 100]));
    let given = r.pick(&[0, 1, 1, 1]);
    e.mem
        .set_u32(actor + 0x20, if given == 0 { 0 } else { base });
    let cell = match r.pick(&[0, 1, 1]) {
        0 => 0,
        _ => e.mem.alloc(CELL_SIZE),
    };
    e.mem.set_u32(actor + 0x40, cell);
    let owner = object(e, 4);
    let owner_vt = e.mem.u32(owner);
    e.mem.set_u32(actor + 0xa4, owner_vt);
    // The magic caster (+0x88) and target (+0x94) and the cached values' owner (+0xa8, which the
    // healing rate and the endurance (`008be6d0`, `008be7a0`) ask without cached values), embedded
    // objects: the owner's vtable will do.
    e.mem.set_u32(actor + 0x88, owner_vt);
    e.mem.set_u32(actor + 0x94, owner_vt);
    e.mem.set_u32(actor + 0xa8, owner_vt);
    e.mem.set_u32(player + 0xa8, owner_vt);
    answer(e, actor + 0xa4, 0, r.pick(&[0, 7, 0xffff_fff9]));
    let mover = match r.pick(&[0, 1, 1]) {
        0 => 0,
        _ => {
            let m = object(e, 0x80);
            answer(e, m, 0x20, r.pick(&[0, 0x800, 0x200, 0x0a00]));
            e.mem.set_u8(m + 0x70, r.pick(&[0, 1]) as u8);
            e.mem.set_u32(m + 0x3c, r.pick(&[0x800, 0x200, 3]));
            m
        }
    };
    e.mem.set_u32(actor + 0x190, mover);
    e.mem.set_u32(actor + 0x68, process);
    e.mem.set_u8(actor + 0xbc, r.pick(&[0, 1, 1, 1]) as u8);
    e.mem.set_u32(actor + 0xc0, r.pick(&[0, player, actor]));
    for at in [0xc8, 0xcc, 0x154] {
        e.mem.set_u32(actor + at, r.pick(&FLOATS));
    }
    e.mem.set_u32(actor + 0x150, 0x55);
    e.mem.set_u8(actor + 0x104, r.pick(&[0, 0, 1]) as u8);
    e.mem.set_u32(actor + 0x108, r.pick(&[0, 0, 1, 2, 6]));
    e.mem.set_u8(actor + 0x118, r.pick(&[0, 1]) as u8);
    for at in [0x145, 0x146, 0x14d, 0x175] {
        e.mem.set_u8(actor + at, r.pick(&[0, 1]) as u8);
    }
    // No AI reset (+0x146) and the actor's slot 0x214 1: `Actor::EvaluatePackage` (`008a6ce0`, the
    // AI family's, run by the Diffs) then stops before the package change, which this world does
    // not hold.
    e.mem.set_u8(actor + 0x146, 0);
    answer(e, actor, 0x214, 1);
    // The actor's slots: the 3D (+0x18 set or not; its +0x64 for `0043fcd0`), the animation (its
    // time at +0xd0 and the word +0x122), the position (three floats), and the tests.
    let skeleton = e.mem.alloc(0x40);
    e.mem.set_u32(skeleton + 0x18, r.pick(&[0, 1, 1]));
    answer(e, actor, 0x1d0, r.pick(&[0, skeleton, skeleton]));
    e.mem.set_u32(actor + 0x64, r.pick(&[0, skeleton]));
    let animation = e.mem.alloc(0x200);
    e.mem.set_u32(
        animation + 0xd0,
        r.pick(&[
            0x3dcc_cccd,
            0x4000_0000,
            0,
            0x7fc0_0000,
            0x7f80_0000,
            0x4f80_0000,
        ]),
    );
    e.mem.set_u16(animation + 0x122, r.pick(&[0xff, 3]) as u16);
    answer(e, actor, 0x1e4, r.pick(&[0, animation, animation]));
    let position = e.mem.alloc(0x10);
    for i in 0..3 {
        e.mem.set_u32(position + 4 * i, r.pick(&FLOATS));
    }
    answer(e, actor, 0x1f4, position);
    e.mem.set_u32(actor + 0x30, position);
    for s in [0x21c, 0x22c, 0x230, 0x26c, 0x360, 0x38c, 0x4b4] {
        answer(e, actor, s, r.pick(&[0, 1]));
    }
    answer(e, actor, 0x48c, r.pick(&FLOATS));
    // The process: its level, date, the getters' words, its slots.
    e.mem.set_u32(process + 0x28, r.pick(&[0, 0, 1, 2]));
    e.mem
        .set_u32(process + 0x24, r.pick(&[3, 0x203, 0x1234_5603]));
    e.mem.set_u32(process + 0xe4, r.pick(&[0, 0x0bad_00e4]));
    e.mem.set_u32(process + 0x138, 0x0bad_0138);
    e.mem.set_u8(process + 0x13c, r.pick(&[0, 1, 0xff]) as u8);
    e.mem.set_u32(process + 0x1ac, 0x0bad_01ac);
    e.mem.set_u32(process + 0x44, 0x0bad_0044);
    e.mem.set_u32(process + 0x1a4, r.pick(&[0, 50, 5000]));
    e.mem.set_u32(actor + 0x18, r.pick(&[0, 0x0bad_0018]));
    e.mem.set_u32(process + 0x1c0, r.pick(&[0, animation]));
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, r.pick(&[0x1b, 3, 0]) as u8);
    answer(e, process, 0x22c, r.pick(&[0, package, package]));
    answer(e, process, 0x30, r.pick(&[3, 4, 0x103]));
    answer(e, process, 0x1b8, r.pick(&[0, animation]));
    for s in [0x20c, 0x28c, 0x398, 0x3e4, 0x40c] {
        answer(e, process, s, r.pick(&[0, 1, 9, 0x11]));
    }
    for s in [0x35c, 0x454, 0x6b8, 0x748, 0x750] {
        answer(e, process, s, r.pick(&[0, 0, 1, 0x40]));
    }
    // The muzzle flash the slot 0x6b8 answers (when not 0): a flash without a node, which its
    // update (the AI family's `009bb080`, run by the Diffs) leaves at once.
    let flash = e.mem.alloc(0x20);
    if e.mem.u32(e.mem.u32(process) + VT_SLOTS + 0x6b8) != 0 {
        answer(e, process, 0x6b8, flash);
    }
    // The fade (`008fec10`) at rest: state 0 with the alpha at 1.0.
    e.mem.set_u32(process + 0x3e8, 0);
    e.mem.set_u32(process + 0x3ec, 0x3f80_0000);
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, r.pick(&[0, 1, 100]));
    // The lip-sync animation: the stand-in slot's answer, and the word the real body reads.
    if e.mem.u32(e.mem.u32(process) + VT_SLOTS + 0x748) != 0 {
        answer(e, process, 0x748, list);
        e.mem.set_u32(process + 0x1a0, list);
    }
    for s in [0x39c, 0x69c] {
        answer(e, process, s, r.pick(&FLOATS));
    }
    answer(e, player_process, 0xf8, r.pick(&[0, 1]));
    // The globals: the frame time, VATS, the calendar's default day, the settings.
    e.mem.set_u32(
        FRAME_TIME,
        r.pick(&[0x3c88_8889, 0x3dcc_cccd, 0, 0x7fc0_0000]),
    );
    e.mem.set_u32(VATS_MODE, r.pick(&[0, 0, 4]));
    e.mem.set_u32(VATS_TARGET, r.pick(&[0, actor, actor]));
    e.mem.set_u32(0x011d_e7b8 + 8, 0);
    e.mem
        .set_u32(DEFAULT_DAY, r.pick(&[0x4040_0000, 0x4080_0000]));
    e.mem.set_u32(0x011c_3ea4 + 4, r.pick(&[0, 1]));
    e.mem.set_u32(0x011d_058c + 4, r.pick(&[2, 5]));
    e.mem.set_u32(0x011d_0c3c + 4, r.pick(&[5, 7]));
    e.mem.set_u8(0x011e_0888 + 4, r.pick(&[0, 1]) as u8);
    e.mem.set_u8(0x011d_f6b0 + 4, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(0x011c_a160 + 4, r.pick(&[10, 100, 5000]));
    e.mem.set_u8(0x011f_1220, r.pick(&[0, 1, 1]) as u8);
    e.mem.set_u8(0x011f_122c, r.pick(&[0, 1]) as u8);
    e.mem.set_u32(0x0108_4838, 0x4561_0000);
    e.mem.set_u32(0x0101_7718, 0x4120_0000);
    for (i, at) in [0x011f_2ac4u32, 0x011f_2ad8, 0x011f_2b10, 0x011f_2c10]
        .into_iter()
        .enumerate()
    {
        e.mem
            .set_u32(at + 4, 0x3f80_0000 + (i as u32) * 0x0010_0000);
    }
    e.mem.set_u32(0x011d_ea10, 0x0bad_7e50);
    e.mem.set_u32(0x011c_6260, 0x1357);
    // The stand-ins' answers.
    for tag in 1u32..0x3d {
        e.mem.set_u32(ANSWERS + 4 * tag, r.pick(&[0, 1]));
    }
    // The actor's byte at +0x18d (`00566950`) from tag 0x10's answer.
    let byte = e.mem.u32(ANSWERS + 4 * 0x10) as u8;
    e.mem.set_u8(actor + 0x18d, byte);
    e.mem
        .set_u32(ANSWERS + 4 * 0x0a, r.pick(&[0x3f80_0000, 0x3f00_0000]));
    e.mem.set_u32(
        ANSWERS + 4 * 0x0f,
        r.pick(&[0, 0x40, 0x800, 0x1080, 0xffff]),
    );
    e.mem.set_u32(ANSWERS + 4 * 0x22, r.pick(&[11, 101, 5001]));
    e.mem.set_u32(ANSWERS + 4 * 0x26, r.pick(&[2, 5, 7]));
    e.mem.set_u32(ANSWERS + 4 * 0x2a, r.pick(&FLOATS));
    e.mem.set_u32(ANSWERS + 4 * 0x30, r.pick(&FLOATS));
    e.mem.set_u32(ANSWERS + 4 * 0x2c, r.pick(&[0x2b, 0x2b, 3]));
    e.mem.set_u32(ANSWERS + 4 * 0x31, r.pick(&FLOATS));
    // The merchant container: none or a reference with its slots (its base form and extra data
    // list are picked last).
    let merchant = object(e, 0x60);
    e.mem.set_u32(ANSWERS + 4 * 0x05, r.pick(&[0, merchant]));
    // The actor is a character (slot 0x100), as the processed actors are.
    answer(e, actor, 0x100, 1);
    if real_slots {
        let picks: [(u32, u32, u32); 18] = [
            (actor, 0x1e4, 0x008b_70d0),
            (actor, 0x22c, 0x0088_44f0),
            (actor, 0x1d0, 0x0043_fcd0),
            (actor, 0x26c, 0x0087_d770),
            (actor, 0x230, 0x0088_4560),
            (actor, 0x4b4, 0x0087_d750),
            (actor, 0x21c, 0x0047_c850),
            (actor, 0x360, 0x0047_c850),
            (actor, 0x1f4, 0x008a_e4c0),
            (process, 0x1b8, 0x0060_2150),
            (process, 0x40c, 0x008d_8540),
            (process, 0x20c, 0x008d_83e0),
            (process, 0x398, 0x0090_02b0),
            (process, 0x30, 0x0090_76a0),
            (process, 0x748, 0x008d_8920),
            (process, 0x750, 0x008d_8940),
            (process, 0x74c, 0x0087_d7d0),
            (process, 0x35c, 0x008d_8310),
        ];
        for (o, s, target) in picks {
            if r.pick(&[0, 1]) == 1 {
                real(e, o, s, target);
            }
        }
        // The mover's slot 0x20: `ActorMover::GetMoveMode`.
        if mover != 0 && r.pick(&[0, 1]) == 1 {
            real(e, mover, 0x20, 0x009d_db70);
        }
    }
    // The dead body's alarm (+0xcc), picked last so the other picks keep their streams: now and
    // then the frame time's own bits, so the alarm less the step is exactly 0.0 (the edge of
    // `00886360`'s "no longer positive") for many seeds, not only when both are 0.
    let frame_time = e.mem.u32(FRAME_TIME);
    e.mem.set_u32(
        actor + 0xcc,
        r.pick(&[frame_time, 0, 0xbf80_0000, 0x4120_0000, 0x7fc0_0000]),
    );
    // Picked after the alarm, so the picks above keep their streams: the flag slot 0x48c sets
    // (tag 0x3e), the words the process's known slot bodies read (its current package at +4, the
    // flash at +0x3d4, the animation action at +0x2ec, the weapon drawn byte at +0x135) and, with
    // `real_slots`, those bodies in its slots 0x22c, 0x6b8, 0x3e4 and 0x454 now and then.
    e.mem.set_u32(ANSWERS + 4 * 0x3e, r.pick(&[0, 0, 1]));
    e.mem.set_u32(process + 4, package);
    e.mem.set_u32(process + 0x3d4, r.pick(&[0, flash]));
    e.mem
        .set_u16(process + 0x2ec, r.pick(&[0, 9, 0x11, 0xffff]) as u16);
    e.mem.set_u8(process + 0x135, r.pick(&[0, 1]) as u8);
    if real_slots {
        let flash = r.pick(&[0x008d_9300, 0x00ac_bb70]);
        let action = r.pick(&[0x008d_a230, 0x00ac_b7e0]);
        for (s, target) in [
            (0x22c, 0x007f_a950),
            (0x6b8, flash),
            (0x3e4, action),
            (0x454, 0x0091_5d40),
        ] {
            if r.pick(&[0, 1]) == 1 {
                real(e, process, s, target);
            }
        }
        // Slot 0x464: `HighProcess::Update3dModel` (its flags, slot 0x478, are the stand-in's 0: the
        // flags cleared and the target notice) or the other classes' `004534f0`, picked last.
        let update = r.pick(&[0, 0x008f_69e0, 0x0045_34f0]);
        if update != 0 {
            real(e, process, 0x464, update);
        }
    }
    // Picked from the seed, so the picks above keep their streams: an actor always has a mover (the
    // timed update asks its slot 0x14 whenever there is a process; [`no_process_now_and_then`] takes
    // both away for some seeds), the magic's last clock (+0x114), the caster's word +0x8c and its
    // slot 0x34.
    if mover == 0 {
        let m = object(e, 0x80);
        e.mem.set_u32(actor + 0x190, m);
    }
    // For half the seeds the mover has a path handler (+0x24, its slot 0x40 the seed's) and a usable
    // path (+0x20: a node, no loaded indexes), which `009dcb90` asks; the process's iron sights
    // (slot 0x404) from the seed.
    if seed % 4 >= 2 {
        let m = e.mem.u32(actor + 0x190);
        let handler = object(e, 0x10);
        answer(e, handler, 0x40, seed % 2);
        let path = e.mem.alloc(0x30);
        e.mem.set_u32(path + 0x10, 1);
        e.mem.set_u32(path + 0x18, 0xffff_ffff);
        e.mem.set_u32(m + 0x20, path);
        e.mem.set_u32(m + 0x24, handler);
    }
    answer(e, process, 0x404, (seed / 4) % 2);
    let clock = [0, 0x3f80_0000, 0xbf80_0000, 0x7fc0_0000][(seed % 4) as usize];
    e.mem.set_u32(actor + 0x114, clock);
    e.mem.set_u32(actor + 0x8c, seed % 2);
    answer(e, actor + 0x88, 0x34, seed % 3);
    merchant_base(e, &mut r, merchant);
    // Picked last: the actor's base form's type (tag 0x2c's word, which a null form answers) and
    // the parent cell's load state, the stand-ins' word for `TES::IsCellLoaded` (tag 0x09).
    e.mem.set_u8(base + 4, e.mem.u32(ANSWERS + 4 * 0x2c) as u8);
    set_cell_loaded(e, actor, e.mem.u32(ANSWERS + 4 * 0x09) != 0, &mut r);
    // Picked last: the parent cell's world space, none or one (`0054ddd0` reads it for an exterior
    // cell and the actor's move to the world space is handed it).
    let cell = e.mem.u32(actor + 0x40);
    if cell != 0 {
        e.mem.set_u32(
            cell + CELL_WORLD_SPACE,
            r.pick(&[0, WORLD_SPACE, WORLD_SPACE]),
        );
    }
    World {
        actor,
        process,
        animation,
        base,
    }
}

/// The log tags of the merchant's respawn test's callees.
const MERCHANT_LEVELED: u32 = 0x501;
const MERCHANT_TEMPLATE: u32 = 0x502;
/// A form's type, the flags byte of a container (respawn mask 0x2) and an actor base's data (+0x30),
/// whose template test answers the word after it.
const FORM_TYPE: u32 = 4;
const CONTAINER_FLAGS: u32 = 0x98;
const ACTOR_BASE_DATA: u32 = 0x30;
/// A reference's base form (+0x20) and its extra data list (+0x44), whose leveled creature test
/// answers the word after it.
const REFERENCE_BASE: u32 = 0x20;
const REFERENCE_EXTRA: u32 = 0x44;
/// A cell's load state (+0x26), which `TES::IsCellLoaded` reads: 5 and 6 are loaded, so are 2 to 4
/// with the flag 0 the actor's update gives; 0, 1 and 7 are not.
const CELL_STATE: u32 = 0x26;
/// A cell's size through its world space (+0xc0), and the world space the seeds give some cells.
const CELL_SIZE: u32 = 0xc4;
const CELL_WORLD_SPACE: u32 = 0xc0;
const WORLD_SPACE: u32 = 0x0712_5ac0;

/// The merchant container's base form (none for some seeds): a container, NPC, creature or another
/// type, its base test (slot 0xf8), respawn flag and template, and the extra data list's leveled
/// creature.
fn merchant_base(e: &mut Engine, r: &mut Rng, merchant: u32) {
    let base = object(e, 0xa0);
    e.mem.set_u8(
        base + FORM_TYPE,
        r.pick(&[0x1b, 0x1b, 0x2a, 0x2b, 0x15]) as u8,
    );
    e.mem
        .set_u8(base + CONTAINER_FLAGS, r.pick(&[0, 2, 0xfd, 0x6b]) as u8);
    answer(e, base, 0xf8, r.pick(&[0, 1, 1, 0x101, 0x100]));
    e.mem
        .set_u32(base + ACTOR_BASE_DATA + 4, r.pick(&[0, 0, 0, 1, 0x100]));
    e.mem.set_u32(
        merchant + REFERENCE_BASE,
        r.pick(&[0, base, base, base, base]),
    );
    e.mem
        .set_u32(merchant + REFERENCE_EXTRA + 4, r.pick(&[0, 0, 0, 1, 0x200]));
}

/// The actor's parent cell (if any) loaded (state 5, 6 or 2) or not (0, 1 or 7).
fn set_cell_loaded(e: &mut Engine, actor: u32, loaded: bool, r: &mut Rng) {
    let cell = e.mem.u32(actor + 0x40);
    if cell != 0 {
        let state = if loaded {
            r.pick(&[5, 6, 2])
        } else {
            r.pick(&[0, 1, 7])
        };
        e.mem.set_u8(cell + CELL_STATE, state as u8);
    }
}

/// The callees the typed bodies do in place or never call (their Diffs ignore them): the process,
/// its level, a setting's value, the frame time, VATS' mode, the empty profiling call, the reset
/// byte, the hour counter, the life state, the combat byte, the combat test, the word getter, the
/// base form, the extra data list, the parent cell, the package's procedure, the animation's time,
/// the floor and `_ftol2`, the slots' known bodies done in place, and under the family's
/// `ActorMover` functions the failed destination's reset and the path's tests.
const IN_PLACE: &[u32] = &[
    0x0045_34f0,
    0x0045_6630,
    0x008d_8520,
    0x0045_cd60,
    0x0043_d4d0,
    0x0040_3e20,
    0x0040_8d60,
    0x0084_d030,
    0x0044_ddc0,
    0x0048_3710,
    0x0088_6b10,
    0x0052_6100,
    0x004f_8960,
    0x0049_3bb0,
    0x0047_c850,
    0x0055_9450,
    0x007a_f430,
    0x0041_81e0,
    0x005d_43c0,
    0x008d_6f30,
    0x0041_ca90,
    0x0045_3700,
    0x0040_4040,
    0x00ec_62c0,
    0x0060_2150,
    0x008d_8540,
    0x008d_83e0,
    0x0087_d770,
    0x0090_76a0,
    0x0096_11e0,
    0x0052_6ac0,
    0x008d_8920,
    0x008d_8940,
    0x0087_d7d0,
    0x00ac_bb70,
    0x008d_a230,
    0x00ac_b7e0,
    0x0091_5d40,
    0x006d_2c00,
    0x0076_b610,
    0x006b_05d0,
];

/// The other families' typed callees, by address in these tests.
const BY_ADDRESS: &[u32] = &[
    // The queued animation's play: the group tests and the player's first-person animation.
    0x005f_2540,
    0x005f_2630,
    0x005f_2750,
    0x005f_2440,
    0x0095_0a60,
    // The magic target's update.
    0x0082_3c40,
    0x0041_a250,
    0x0041_8980,
    0x0041_8900,
    0x0041_a280,
    0x0096_d490,
    0x0049_38e0,
    0x0045_3a70,
    0x0088_44f0,
    0x0043_fcd0,
    0x008a_e4c0,
    0x005f_0c80,
    0x0042_1400,
    0x0042_e040,
    0x0041_d7b0,
    0x0067_8610,
    0x00ec_62c0,
    0x0047_f060,
    0x007f_a950,
    0x0042_16d0,
    0x0047_cdb0,
    // The AI family's callees that run here: the base form, the original base, the weight mode,
    // the essential protection setting, the new package and its procedure, the third person, the
    // byte +0x104 and the animation group's pack.
    0x0041_81e0,
    0x0042_16f0,
    0x004d_1360,
    0x0040_8d60,
    0x0067_0b90,
    0x0067_77b0,
    0x004e_af60,
    0x0049_3bb0,
    0x005f_2370,
    // The cell's interior bit (the game update family's), under `GetWorldSpace`.
    0x0042_5fd0,
];

/// The common part of every test here, and of those whose bodies make calls the typed side does in
/// place ([`IN_PLACE`]; a getter that is one of them is compared without it).
trait Common {
    fn common(self) -> Diff;
    fn in_place(self) -> Diff;
    /// Every seed's actor, with the real slots or not (no process for a third of the seeds).
    fn on_actor(self) -> Diff;
    /// Every seed's actor value owner (the actor's +0xa4, its base form given) with the index
    /// 0x10 or 3, with the real slots or not (no process for a third of the seeds).
    fn on_owner(self) -> Diff;
    /// The first 32 seeds' actor (`which` 0) or process (1).
    fn on_getter(self, which: u32) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&CELL_REFS)
            .family(&leaf::LEAVES)
            .goes_by_address(BY_ADDRESS)
            .max_calls(4000)
    }
    fn in_place(self) -> Diff {
        self.common().ignore_calls(IN_PLACE)
    }
    fn on_actor(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS), Input::Flag])
            .setup(|e, case| {
                let w = world(e, case.word(0), case.word(1) != 0);
                no_process_now_and_then(e, &w, case.word(0));
                vec![w.actor]
            })
    }
    fn on_owner(self) -> Diff {
        self.inputs(&[Input::Of(&SEEDS), Input::Of(&[0x10, 3]), Input::Flag])
            .setup(|e, case| {
                let w = world(e, case.word(0), case.word(2) != 0);
                no_process_now_and_then(e, &w, case.word(0));
                // The actor values read the base form's component: every actor has one here.
                e.mem.set_u32(w.actor + 0x20, w.base);
                vec![w.actor + 0xa4, case.word(1)]
            })
    }
    fn on_getter(self, which: u32) -> Diff {
        let which = &OBJECTS[which as usize..=which as usize];
        self.inputs(&[Input::Of(&SEEDS[..32]), Input::Of(which)])
            .setup(|e, case| {
                let w = world(e, case.word(0), false);
                vec![if case.word(1) == 0 {
                    w.actor
                } else {
                    w.process
                }]
            })
    }
}

/// The form's type (`00401170`), which the merchant's respawn test (`0056ae60`) reads in place.
const FORM_TYPE_CALL: &[u32] = &[0x0040_1170];

/// The times the bodies get: a 60th of a second, 0.1, 0.0 and a quiet NaN.
const TIMES: [u32; 4] = [0x3c88_8889, 0x3dcc_cccd, 0, 0x7fc0_0000];

#[test]
fn actor_frame_update() {
    Diff::new(entry!(0x0088_6360, actor_frame::update(Ptr<_>, f32)))
        .in_place()
        .ignore_calls(FORM_TYPE_CALL)
        .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Flag])
        .max_cases(1024)
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(2) != 0);
            vec![w.actor, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn actor_frame_non_player_step_and_animation_step() {
    Diff::new(entry!(
        0x0088_7b90,
        actor_frame::non_player_step(Ptr<_>, f32, u32)
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Flag])
    .max_cases(1024)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        vec![w.actor, case.word(1), 0x77]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_8070,
        actor_frame::animation_step(Ptr<_>, f32)
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&TIMES), Input::Flag])
    .max_cases(1024)
    .setup(|e, case| {
        let w = world(e, case.word(0), case.word(2) != 0);
        for_animation_step(e, &w);
        vec![w.actor, case.word(1)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_85a0,
        actor_frame::update_movement_no_world_update(Ptr<_>)
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0), case.word(1) != 0).actor])
    .run()
    .assert_same();
}

#[test]
fn actor_frame_actor_values() {
    // The owner is the actor's +0xa4; the index 0x10 (with `00566950`) and another.
    Diff::new(entry!(
        0x0088_0580,
        actor_frame::actor_value(Ptr<_>, u32) -> u32
    ))
    .in_place()
    .on_owner()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_05f0,
        actor_frame::actor_value_float(Ptr<_>, u32) -> f64
    ))
    .in_place()
    .on_owner()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_03a0,
        actor_frame::actor_value_modified(Ptr<_>, u32) -> f32
    ))
    .in_place()
    .on_owner()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0090_02b0,
        actor_frame::high_process_actor_value(Ptr<_>, u32, u32, u32) -> i32
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&ACTOR_VALUES)])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        answer(e, w.process, 0x39c, case.word(1));
        vec![w.process, 0x0bad_ba5e, 3, w.actor]
    })
    .run()
    .assert_same();
    // Without SSE2: the floor and the truncation by address on both sides (`_ftol2`'s x87 body).
    Diff::new(entry!(
        0x0090_02b0,
        actor_frame::high_process_actor_value(Ptr<_>, u32, u32, u32) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&ACTOR_VALUES)])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        e.mem.set_u32(SSE2_AVAILABLE, 0);
        answer(e, w.process, 0x39c, case.word(1));
        vec![w.process, 0x0bad_ba5e, 3, w.actor]
    })
    .run()
    .assert_same();
}

/// The floats `009002b0` rounds down: whole, between, negative, huge, NaN, signalling, infinite.
const ACTOR_VALUES: [u32; 10] = [
    0x4120_0000,
    0x4122_6666,
    0xc122_6666,
    0xc120_0000,
    0x3f00_0000,
    0xbf00_0000,
    0x5f00_0000,
    0x7fc0_0000,
    0x7f80_0001,
    0xff80_0000,
];

/// Seeds divisible by 3 have no process (the actor value bodies then ask the owner).
fn no_process_now_and_then(e: &mut Engine, w: &World, seed: u32) {
    if seed % 3 == 0 {
        e.mem.set_u32(w.actor + 0x68, 0);
        if seed % 2 == 0 {
            e.mem.set_u32(w.actor + 0x190, 0);
        }
    }
}

/// The animation step's Diffs: the essential protection off, so the death section's life state
/// (`008a1800`) never turns a dead actor to state 6 or 0 and reloads its animations (`00887d00`),
/// and the process without a character controller (slot 0x28c), so the animations' pick
/// (`00895110`) stops before its state machine; this world holds neither.
fn for_animation_step(e: &mut Engine, w: &World) {
    e.mem.set_u8(0x011e_0888 + 4, 0);
    answer(e, w.process, 0x28c, 0);
}

#[test]
fn actor_frame_tests_and_getters() {
    // The actor's bodies (the real slots now and then; no process for a third of the seeds).
    Diff::new(entry!(
        0x0088_45a0,
        actor_frame::can_knock_down(Ptr<_>) -> bool
    ))
    .in_place()
    .on_actor()
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_4990, actor_frame::refresh_swimming(Ptr<_>)))
        .in_place()
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(0x0088_46e0, actor_frame::mover_flags(Ptr<_>) -> u32))
        .in_place()
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008b_70d0,
        actor_frame::actor_animation(Ptr<_>) -> u32
    ))
    .in_place()
    .on_actor()
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_4560, actor_frame::knocked(Ptr<_>) -> bool))
        .in_place()
        .on_actor()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0087_d750,
        actor_frame::base_is_immobile(Ptr<_>) -> bool
    ))
    .in_place()
    .on_actor()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_d6a0,
        actor_frame::life_state_is_1(Ptr<_>) -> bool
    ))
    .in_place()
    .on_actor()
    .run()
    .assert_same();
    // The one-load getters and setter (no calls): the actor's, the process's.
    Diff::new(entry!(0x0087_d770, actor_frame::byte_at_145(Ptr<_>) -> u8))
        .common()
        .on_getter(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x0096_11e0, actor_frame::word_at_18(Ptr<_>) -> u32))
        .common()
        .on_getter(0)
        .run()
        .assert_same();
    Diff::new(entry!(0x008d_8540, actor_frame::knock_state(Ptr<_>) -> i32))
        .common()
        .on_getter(1)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x008d_8800,
        actor_frame::attached_arrow_list(Ptr<_>) -> u32
    ))
    .common()
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0060_2150,
        actor_frame::process_animation(Ptr<_>) -> u32
    ))
    .common()
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0080_41a0,
        actor_frame::generic_location(Ptr<_>) -> u32
    ))
    .common()
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8920,
        actor_frame::lip_synch_anim(Ptr<_>) -> u32
    ))
    .common()
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8940,
        actor_frame::lip_synch_start_time(Ptr<_>) -> u32
    ))
    .common()
    .on_getter(1)
    .run()
    .assert_same();
    // The two the translations read through `00559450` (in place on the typed side).
    Diff::new(entry!(
        0x008d_83e0,
        actor_frame::run_once_package(Ptr<_>) -> u32
    ))
    .common()
    .ignore_calls(&[0x0055_9450])
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8480,
        actor_frame::process_char_controller(Ptr<_>) -> u32
    ))
    .common()
    .ignore_calls(&[0x0055_9450])
    .on_getter(1)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0091_eec0,
        actor_frame::package_that_is_running(Ptr<_>) -> u32
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0), case.word(1) != 0).process])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x008d_8310,
        actor_frame::is_running_run_once(Ptr<_>) -> bool
    ))
    .in_place()
    .inputs(&[Input::Of(&SEEDS[..64]), Input::Flag])
    .setup(|e, case| vec![world(e, case.word(0), case.word(1) != 0).process])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0087_d7d0,
        actor_frame::set_lip_synch_start_time(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..8]), Input::Of(&[0, 7, 0xffff_ffff])])
    .setup(|e, case| vec![world(e, case.word(0), false).process, case.word(1)])
    .run()
    .assert_same();
    Diff::new(entry!(0x009d_db70, actor_frame::move_mode(Ptr<_>) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..32])])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            let mover = e.mem.u32(w.actor + 0x190);
            vec![if mover == 0 { w.actor } else { mover }]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0088_4690,
        actor_frame::base_allows_knock_down(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| vec![world(e, case.word(0), false).actor + 0x30])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0088_46c0,
        actor_frame::word_122_set(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS[..16])])
    .setup(|e, case| vec![world(e, case.word(0), false).animation])
    .run()
    .assert_same();
    Diff::new(entry!(0x0088_7a00, actor_frame::second_collision_key() -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS[..4])])
        .setup(|e, case| {
            world(e, case.word(0), false);
            vec![]
        })
        .run()
        .assert_same();
}

/// How many calls the log holds under `tag` (its first word).
fn count(e: &Engine, tag: u32) -> u32 {
    let n = e.mem.u32(LOG);
    (0..n).filter(|i| e.mem.u32(LOG + 4 + 8 * i) == tag).count() as u32
}

/// The bodies' branches, on the translations: some seed of 512 reaches each. Their scope: seeds
/// 1-512 with the real slots off, wider than the Diffs' seeds 1-128 (each with the real slots off
/// and on), so a rare row here may be reached by only a few of the Diffs' worlds; the rows on the
/// edges the review named have their own Diffs and checks ([`actor_frame_update_due_hour`],
/// [`actor_frame_lip_synch`], [`actor_frame_review_inputs_are_reached`]).
#[test]
fn actor_frame_bodies_reach_their_branches() {
    // (row, function, its words after `this`, the tag that shows the branch)
    let rows: [(&str, u32, &[u32], u32); 22] = [
        (
            "00886360: the merchant's container reset",
            0x0088_6360,
            &[0x3c88_8889],
            0x8000 | 0x208,
        ),
        (
            "00886360: the timed update",
            0x0088_6360,
            &[0x3c88_8889],
            0x32d,
        ),
        (
            "00886360: the magic update",
            0x0088_6360,
            &[0x3c88_8889],
            0x332,
        ),
        (
            "00886360: the dead body tells the player",
            0x0088_6360,
            &[0x3c88_8889],
            0x8000 | 0xfc,
        ),
        (
            "00886360: the essential slot 0x324",
            0x0088_6360,
            &[0x3c88_8889],
            0x8000 | 0x324,
        ),
        (
            "00886360: the process's slot 0x10",
            0x0088_6360,
            &[0x3c88_8889],
            0x8000 | 0x10,
        ),
        (
            "00886360: the temporary change list",
            0x0088_6360,
            &[0x3c88_8889],
            0x39,
        ),
        (
            "00886360: the mover's response",
            0x0088_6360,
            &[0x3c88_8889],
            0x24,
        ),
        (
            "00886360: the day changed",
            0x0088_6360,
            &[0x3c88_8889],
            0x06,
        ),
        (
            "00886360: the package evaluated",
            0x0088_6360,
            &[0x3c88_8889],
            0x25,
        ),
        (
            "00886360: the process's slot 0xc",
            0x0088_6360,
            &[0x3c88_8889],
            0x8000 | 0xc,
        ),
        (
            "00886360: moved to the world space",
            0x0088_6360,
            &[0x3c88_8889],
            0x1d,
        ),
        (
            "00887b90: the muzzle flash",
            0x0088_7b90,
            &[0x3c88_8889, 0],
            0x18,
        ),
        (
            "00887b90: the fade at level 0",
            0x0088_7b90,
            &[0x3c88_8889, 0],
            0x19,
        ),
        (
            "00887b90: moved to the world space",
            0x0088_7b90,
            &[0x3c88_8889, 0],
            0x1d,
        ),
        (
            "00888070: the lip-sync fraction",
            0x0088_8070,
            &[0x3c88_8889],
            0x2b,
        ),
        (
            "00888070: the lip-sync cleared",
            0x0088_8070,
            &[0x3c88_8889],
            0x8000 | 0x744,
        ),
        (
            "00888070: the death section",
            0x0088_8070,
            &[0x3c88_8889],
            0x35,
        ),
        (
            "00888070: the queued animation",
            0x0088_8070,
            &[0x3c88_8889],
            0x36,
        ),
        (
            "00888070: the animations picked",
            0x0088_8070,
            &[0x3c88_8889],
            0x38,
        ),
        (
            "008803a0: the modifiers' result",
            0x0088_03a0,
            &[0x10],
            0x11,
        ),
        (
            "008845a0: the process's slot 0x3e4",
            0x0088_45a0,
            &[],
            0x8000 | 0x3e4,
        ),
    ];
    let mut taken = [0u32; 21];
    let mut timer_ran = 0;
    let mut alarm_at_zero = 0;
    for seed in 1..=512 {
        for (row, t) in rows.iter().zip(taken.iter_mut()) {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed, false);
            // The muzzle flash's update, the fade, the package's evaluation, the death section's
            // life state and weapon drop, the queued animation's play and the animations' pick (the
            // AI family's, run by the Diffs) as logged stand-ins here, where no family is on: they
            // show the branches.
            e.register(0x009b_b080, logged::<0x18>);
            e.register(0x008f_ec10, logged::<0x19>);
            e.register(0x008a_6ce0, logged::<0x25>);
            e.register(0x008a_1800, logged::<0x2d>);
            e.register(0x0089_f580, logged::<0x35>);
            e.register(0x008b_28c0, logged::<0x36>);
            e.register(0x0089_5110, logged::<0x38>);
            let this = if row.1 == 0x0088_03a0 {
                e.mem.set_u32(w.actor + 0x20, w.base);
                w.actor + 0xa4
            } else {
                w.actor
            };
            let before = e.mem.u32(w.actor + 0x154);
            // The dead path's step is the frame time unless VATS plays the actor's part.
            let vats = e.mem.u32(VATS_MODE) == 4 && e.mem.u32(VATS_TARGET) == w.actor;
            let alarm = f32::from_bits(e.mem.u32(w.actor + 0xcc));
            let at_zero = !vats && alarm - f32::from_bits(e.mem.u32(FRAME_TIME)) == 0.0;
            let mut words = vec![this];
            words.extend_from_slice(row.2);
            e.call(row.1, &words);
            *t += u32::from(count(&e, row.3) > 0);
            if row.1 == 0x0088_6360 && e.mem.u32(w.actor + 0x154) != before {
                timer_ran += 1;
            }
            // The alarm less the step exactly 0.0 counts as run out: it starts again from the
            // float at `01017718` (10.0; the step is never 10.0, so the alarm was not 10.0).
            if row.1 == 0x0088_6360 && at_zero && e.mem.u32(w.actor + 0xcc) == 0x4120_0000 {
                alarm_at_zero += 1;
            }
        }
    }
    for (row, n) in rows.iter().zip(taken) {
        assert!(n > 0, "{}: no seed of 512", row.0);
    }
    assert!(
        timer_ran > 0,
        "00886360: no seed runs the action timer down"
    );
    assert!(
        alarm_at_zero > 0,
        "00886360: no seed's dead body alarm runs out at exactly 0.0"
    );
}

/// The move to the world space (`00573800`, tag 0x1d) of the two bodies that make it is handed the
/// parent cell's world space as `0054ddd0` answers it: 0 for an interior cell (the stand-in's tag
/// 0x1a word) or one without, else the word at +0xc0. Some seeds hand on each.
#[test]
fn actor_frame_move_out_of_cell_hands_on_the_world_space() {
    let (mut none, mut some) = (0, 0);
    for seed in 1..=512 {
        for (function, words) in [
            (0x0088_6360u32, &[0x3c88_8889u32][..]),
            (0x0088_7b90, &[0x3c88_8889, 0]),
        ] {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed, false);
            let cell = e.mem.u32(w.actor + 0x40);
            let interior = e.mem.u32(ANSWERS + 4 * 0x1a) != 0;
            let mut all = vec![w.actor];
            all.extend_from_slice(words);
            e.call(function, &all);
            if count(&e, 0x1d) == 0 {
                continue;
            }
            let expected = if cell == 0 || interior {
                0
            } else {
                e.mem.u32(cell + CELL_WORLD_SPACE)
            };
            assert!(
                logged_word(&e, 0x1d, 2, expected),
                "seed {seed}, {function:08x}: the world space {expected:08x} not handed on"
            );
            if expected == 0 {
                none += 1;
            } else {
                some += 1;
            }
        }
    }
    assert!(none > 0 && some > 0, "handed on: none {none}, some {some}");
}

/// The real slot bodies, on the translations: some seed reaches each (the typed side's answers in
/// place and typed calls are then compared by the Diffs with `real_slots`).
#[test]
fn actor_frame_real_slots_are_reached() {
    let mut animation = 0;
    let mut knock = 0;
    let (mut update_3d, mut nothing) = (0, 0);
    for &seed in &SEEDS {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed, true);
        let vt = e.mem.u32(w.actor);
        let pvt = e.mem.u32(w.process);
        if e.mem.u32(vt + 0x1e4) == 0x008b_70d0 && e.mem.u32(pvt + 0x1b8) == 0x0060_2150 {
            animation += 1;
        }
        if e.mem.u32(vt + 0x230) == 0x0088_4560 && e.mem.u32(pvt + 0x40c) == 0x008d_8540 {
            knock += 1;
        }
        // Slot 0x464 (`00887b90`'s): `HighProcess::Update3dModel` runs (it clears the flags, slot
        // 0x470), or the other classes' `004534f0` does nothing.
        match e.mem.u32(pvt + 0x464) {
            0x008f_69e0 => {
                e.call(0x0088_7b90, &[w.actor, 0x3c88_8889, 0]);
                update_3d += u32::from(count(&e, 0x8000 | 0x470) > 0);
            }
            0x0045_34f0 => nothing += 1,
            _ => {}
        }
    }
    assert!(
        animation > 0 && knock > 0 && update_3d > 0 && nothing > 0,
        "{animation} {knock} {update_3d} {nothing}"
    );
}

/// Puts the actor on `00886360`'s dead path up to the due hour's compare (no form flag 0x800, to be
/// processed, in its dead state, a process, the cell not loaded; no base form, so not essential
/// (`0087f3d0`), and the flags' test (`00461580`) true, so `0087f4a0` true): the hour counter 5000,
/// the calendar's hour 5001 and the process's wait `wait`.
fn dead_body_due(e: &mut Engine, w: &World, wait: u32) {
    e.mem.set_u32(w.actor + 8, 0);
    e.mem.set_u8(w.actor + 0xbc, 1);
    answer(e, w.actor, 0x22c, 1);
    e.mem.set_u32(w.actor + 0x68, w.process);
    e.mem.set_u32(w.actor + 0x20, 0);
    e.mem.set_u32(ANSWERS + 4 * 0x16, 1);
    e.mem.set_u32(ANSWERS + 4 * 0x09, 0);
    if e.mem.u32(w.actor + 0x40) != 0 {
        e.mem.set_u8(e.mem.u32(w.actor + 0x40) + CELL_STATE, 1);
    }
    e.mem.set_u32(0x011c_a160 + 4, 5000);
    e.mem.set_u32(ANSWERS + 4 * 0x22, 5001);
    answer(e, w.process, 0x69c, wait);
}

/// The waits of the due hour's Diff: 0.99993896 (5000.99994 rounds to 5001 on main, so the body
/// is not past due; it stays below on the AI threads, so it is), 1.0 and 0.5.
const DUE_WAITS: [u32; 3] = [0x3f7f_fc00, 0x3f80_0000, 0x3f00_0000];

/// Whether the log holds a call under `tag` whose `index`th word is `word`.
fn logged_word(e: &Engine, tag: u32, index: u32, word: u32) -> bool {
    let n = e.mem.u32(LOG);
    (0..n).any(|i| {
        e.mem.u32(LOG + 4 + 8 * i) == tag | (index << 16) && e.mem.u32(LOG + 8 + 8 * i) == word
    })
}

/// The cases of the merchant container's respawn test (`0056ae60`): no base form, a base test
/// (slot 0xf8) that fails (no leveled or template test; a container that respawns), a leveled
/// creature, a template, a container that respawns and one that
/// doesn't, an NPC, a creature and another type.
const RESPAWN_CASES: [u32; 9] = [0, 1, 2, 3, 4, 5, 6, 7, 8];

/// Puts the actor on `00886360`'s merchant container reset (processed, a process, not in a state, a
/// day other than the processed one, the reset month, a merchant container) with the merchant's
/// base form of respawn case `case` ([`RESPAWN_CASES`]).
fn merchant_reset_due(e: &mut Engine, w: &World, case: u32) {
    e.mem.set_u32(w.actor + 8, 0);
    e.mem.set_u8(w.actor + 0xbc, 1);
    e.mem.set_u32(w.actor + 0x68, w.process);
    // Not in a life state: the slot's stand-in, whatever body the seed gave it.
    real(e, w.actor, 0x22c, VT_FN + 0x22c);
    answer(e, w.actor, 0x22c, 0);
    // The processed day: slot 0x30's answer, or the day at +0x24 its body reads.
    answer(e, w.process, 0x30, 0x1000);
    e.mem.set_u32(w.process + 0x24, 0x1ff);
    e.mem.set_u8(w.actor + 0x175, 0);
    let month = e.mem.u32(0x011d_058c + 4);
    e.mem.set_u32(ANSWERS + 4 * 0x26, month);
    let merchant = object(e, 0x60);
    e.mem.set_u32(ANSWERS + 4 * 0x05, merchant);
    let base = object(e, 0xa0);
    let kind = match case {
        1 | 4 | 5 => 0x1b,
        2 | 3 | 6 => 0x2a,
        7 => 0x2b,
        _ => 0x15,
    };
    e.mem.set_u8(base + FORM_TYPE, kind);
    let flags = match case {
        4 => 0x6a,
        5 => 0xfd,
        _ => 0x02,
    };
    e.mem.set_u8(base + CONTAINER_FLAGS, flags);
    answer(e, base, 0xf8, if case == 1 { 0x100 } else { 1 });
    e.mem.set_u32(
        base + ACTOR_BASE_DATA + 4,
        if case == 3 { 0x101 } else { 0x200 },
    );
    e.mem
        .set_u32(merchant + REFERENCE_BASE, if case == 0 { 0 } else { base });
    e.mem
        .set_u32(merchant + REFERENCE_EXTRA + 4, u32::from(case == 2));
}

/// `00886360` over the merchant container's respawn cases ([`merchant_reset_due`]), with the real
/// slots or not.
#[test]
fn actor_frame_update_merchant_respawn() {
    Diff::new(entry!(0x0088_6360, actor_frame::update(Ptr<_>, f32)))
        .in_place()
        .ignore_calls(FORM_TYPE_CALL)
        .inputs(&[
            Input::Of(&SEEDS[..32]),
            Input::Of(&RESPAWN_CASES),
            Input::Flag,
        ])
        .setup(|e, case| {
            let w = world(e, case.word(0), case.word(2) != 0);
            merchant_reset_due(e, &w, case.word(1));
            vec![w.actor, 0x3c88_8889]
        })
        .run()
        .assert_same();
}

/// [`actor_frame_update_merchant_respawn`]'s cases reach the reset (`008864de`) and each case's
/// branch of the respawn test, on the translation: the leveled creature and template tests asked
/// only past the base test, the actor base's flag (`00461580` with its data and 8) only for an NPC
/// or a creature, and the merchant's slot 0x208 given the negated answer.
#[test]
fn actor_frame_update_merchant_respawn_reaches_every_branch() {
    for &seed in &SEEDS[..32] {
        for case in RESPAWN_CASES {
            for real_slots in [false, true] {
                let mut e = Engine::new_untyped_for_test();
                let w = world(&mut e, seed, real_slots);
                merchant_reset_due(&mut e, &w, case);
                e.call(0x0088_6360, &args![w.actor, 0x3c88_8889]);
                let at = format!("seed {seed}, case {case}");
                assert_eq!(count(&e, 0x8000 | 0x208), 1, "{at}: no reset");
                let merchant = e.mem.u32(ANSWERS + 4 * 0x05);
                let base = e.mem.u32(merchant + REFERENCE_BASE);
                let tested = case >= 2;
                assert_eq!(count(&e, MERCHANT_LEVELED), u32::from(tested), "{at}");
                assert_eq!(
                    count(&e, MERCHANT_TEMPLATE),
                    u32::from(tested && case != 2),
                    "{at}"
                );
                let actor_base = case == 6 || case == 7;
                let flag_asked = base != 0
                    && logged_word(&e, 0x16, 0, base + ACTOR_BASE_DATA)
                    && logged_word(&e, 0x16, 1, 8);
                assert_eq!(flag_asked, actor_base, "{at}");
                let respawns = match case {
                    1 | 4 => true,
                    6 | 7 => e.mem.u8(ANSWERS + 4 * 0x16) != 0,
                    _ => false,
                };
                assert!(
                    logged_word(&e, 0x8000 | 0x208, 1, u32::from(!respawns)),
                    "{at}: slot 0x208 not given {}",
                    u32::from(!respawns)
                );
            }
        }
    }
}

/// The dead body's due hour on the edge of the thread's precision, every case on the dead path.
#[test]
fn actor_frame_update_due_hour() {
    Diff::new(entry!(0x0088_6360, actor_frame::update(Ptr<_>, f32)))
        .in_place()
        .ignore_calls(FORM_TYPE_CALL)
        .inputs(&[Input::Of(&SEEDS[..32]), Input::Of(&DUE_WAITS)])
        .setup(|e, case| {
            let w = world(e, case.word(0), false);
            dead_body_due(e, &w, case.word(1));
            vec![w.actor, 0x3c88_8889]
        })
        .run()
        .assert_same();
}

/// Puts the actor on `00888070`'s lip-sync step (its 3D with +0x18 set, a process, slot 0x21c
/// true, an animation with group 0xe1, tag 0x29) with the animation's time `time`, the start time
/// `start` and a lip-sync animation whose end is 0; with `real_slots` the process's slots 0x748,
/// 0x750 and 0x74c hold the exe's bodies.
fn lip_synch_world(e: &mut Engine, w: &World, real_slots: bool, time: u32, start: u32) {
    let skeleton = e.mem.alloc(0x40);
    e.mem.set_u32(skeleton + 0x18, 1);
    answer(e, w.actor, 0x1d0, skeleton);
    e.mem.set_u32(w.actor + 0x68, w.process);
    answer(e, w.actor, 0x21c, 1);
    answer(e, w.actor, 0x1e4, w.animation);
    e.mem.set_u32(ANSWERS + 4 * 0x29, 1);
    e.mem.set_u32(w.animation + 0xd0, time);
    let list = e.mem.alloc(8);
    answer(e, w.process, 0x748, list);
    e.mem.set_u32(w.process + 0x1a0, list);
    answer(e, w.process, 0x750, start);
    e.mem.set_u32(w.process + 0x1a4, start);
    if real_slots {
        real(e, w.process, 0x748, 0x008d_8920);
        real(e, w.process, 0x750, 0x008d_8940);
        real(e, w.process, 0x74c, 0x0087_d7d0);
    }
}

/// The animation times of the lip-sync Diff: 2.0 (2000 ms) and 0.033 (33 ms on main, 32 on the AI
/// threads: with start 0 a count of 1 against 0).
const LIP_SYNCH_TIMES: [u32; 2] = [0x4000_0000, 0x3d07_2b02];

/// The lip-sync step with the real slots or not, its milliseconds on the edge of the thread's
/// precision, and its clear of the start time (in place through `0087d7d0`).
#[test]
fn actor_frame_lip_synch() {
    Diff::new(entry!(
        0x0088_8070,
        actor_frame::animation_step(Ptr<_>, f32)
    ))
    .in_place()
    .inputs(&[
        Input::Of(&SEEDS[..16]),
        Input::Flag,
        Input::Of(&LIP_SYNCH_TIMES),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        let w = world(e, case.word(0), false);
        lip_synch_world(e, &w, case.word(1) != 0, case.word(2), case.word(3));
        for_animation_step(e, &w);
        vec![w.actor, 0x3c88_8889]
    })
    .run()
    .assert_same();
}

/// The review's inputs, on the translations: the due hour's compare is reached by every case of
/// its Diff; the lip-sync start is cleared through the real `0087d7d0`; and `008803a0`'s three
/// flagged branches (a flagged value that is not a skill gives the modifier; a flagged skill takes
/// the modifier as its base; the flag alone picks the sum) are taken by the actor values' worlds.
#[test]
fn actor_frame_review_inputs_are_reached() {
    let mut due = 0;
    for &seed in &SEEDS[..32] {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed, false);
        dead_body_due(&mut e, &w, DUE_WAITS[0]);
        e.call(0x0088_6360, &[w.actor, 0x3c88_8889]);
        due += u32::from(count(&e, 0x22) > 0);
    }
    assert_eq!(due, 32, "00886360: the due hour asked in {due} of 32");
    let mut cleared = 0;
    for &seed in &SEEDS[..16] {
        let mut e = Engine::new_untyped_for_test();
        let w = world(&mut e, seed, false);
        lip_synch_world(&mut e, &w, true, LIP_SYNCH_TIMES[0], 1);
        for_animation_step(&mut e, &w);
        e.call(0x0088_8070, &[w.actor, 0x3c88_8889]);
        cleared += u32::from(e.mem.u32(w.process + 0x1a4) == 0);
    }
    assert!(
        cleared > 0,
        "00888070: no lip-sync start cleared through 0087d7d0"
    );
    // (not a skill, the modifier given back), (a skill, the modifier as the base), (the flag alone
    // picking the sum), over the actor values' worlds (seeds 1-128, both indexes, real slots off).
    let mut flagged = [0u32; 3];
    for &seed in &SEEDS {
        for index in [0x10, 3] {
            let mut e = Engine::new_untyped_for_test();
            let w = world(&mut e, seed, false);
            no_process_now_and_then(&mut e, &w, seed);
            e.mem.set_u32(w.actor + 0x20, w.base);
            if e.mem.u8(ANSWERS + 4 * 0x3e) == 0 {
                continue;
            }
            let skill = e.mem.u8(ANSWERS + 4 * 0x0e) != 0;
            let modifier = e.mem.u32(e.mem.u32(w.actor) + VT_SLOTS + 0x48c);
            let value = e
                .call(0x0088_03a0, &[w.actor + 0xa4, index])
                .f32()
                .to_bits();
            let asked = count(&e, 0x11) > 0;
            if !skill && value == modifier {
                flagged[0] += 1;
            }
            if skill && asked {
                flagged[1] += 1;
                let accepted = e.mem.u32(ANSWERS + 4 * 0x11) & 0xff != 0;
                if accepted && e.mem.u32(ANSWERS + 4 * 0x0f) & 0x40 == 0 {
                    flagged[2] += 1;
                }
            }
        }
    }
    assert!(flagged.iter().all(|n| *n > 0), "008803a0: {flagged:?}");
}
