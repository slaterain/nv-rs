//! The differential tests of the AI family's `PlayerCharacter` part 4 (`engine_typed::ai::
//! playercharacter_p4`) against their translations in `engine-fallout-ai`'s `playercharacter_p4`:
//! the player's pipboy test, usability test, combat clean-up, RockIt ammunition list, package
//! starters, audio markers, timer, caravan cards, hardcore mode, sleep request and the map, array
//! and list constructors, each run against the translation it replaces.
//!
//! The world: a `PlayerCharacter` block (0xe5c bytes) with its fields from the seed, a process, a
//! combat group, lists and packages, a vtable of stand-in slots (each logs its words and answers
//! the object's word for it), and every callee the native code reaches registered as a stand-in
//! that logs its words and answers 0 unless a test says otherwise. The globals the code reads are
//! mapped pages, zeroed except what a test writes.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::ai::{playercharacter_p4, AI};
use engine_typed::ai_queries;

/// The player singleton.
const PLAYER: u32 = 0x011d_ea3c;

/// A vtable of stand-in slots: slot `s` holds `VT_FN + s`, whose stand-in answers the object's
/// word at `VT_SLOTS + s`.
const VT_FN: u32 = 0x00ff_4000;
const VT_SLOTS: u32 = 0x800;

/// The log (a count, then tag and word pairs).
const LOG: u32 = 0x0300_0000;

/// A scratch page the tests write values the stand-ins read.
const SCRATCH: u32 = 0x0500_0000;
const TIME_VALUE: u32 = SCRATCH;
const RANDOM_VALUE: u32 = SCRATCH + 4;
const WEIGHT_VALUE: u32 = SCRATCH + 8;
const WEIGHT_FLAG: u32 = SCRATCH + 0xc;
const LENGTH_VALUE: u32 = SCRATCH + 0x10;
const RADIUS_VALUE: u32 = SCRATCH + 0x14;
const TARGET_ANSWER: u32 = SCRATCH + 0x18;
const ATTACK_ANSWER: u32 = SCRATCH + 0x1c;
const CREATED_GROUP: u32 = SCRATCH + 0x20;
const ACTOR_NODE: u32 = SCRATCH + 0x24;
const ENTRIES_WORD: u32 = SCRATCH + 0x28;
const TIME_SCALE: u32 = SCRATCH + 0x2c;
const CALENDAR_VALUE: u32 = SCRATCH + 0x30;
const STATE_ANSWER: u32 = SCRATCH + 0x34;
const NEEDS_ANSWER: u32 = SCRATCH + 0x38;
const EXTRA_LIST_WORD: u32 = SCRATCH + 0x3c;
const EXTRA_0X15_WORD: u32 = SCRATCH + 0x40;
const GLOBAL_FLAG: u32 = SCRATCH + 0x44;
const CONTROLLER: u32 = SCRATCH + 0x48;
const CONTROLLER_STATE_WORD: u32 = SCRATCH + 0x4c;
const CELL_TEST: u32 = SCRATCH + 0x50;
const SLEEP_TEST: u32 = SCRATCH + 0x54;
const SLEEP_PLACE: u32 = SCRATCH + 0x58;
const INTERIOR: u32 = SCRATCH + 0x5c;
const PROCESS_TEST: u32 = SCRATCH + 0x60;
const FURNITURE_TEST: u32 = SCRATCH + 0x64;
const MAGIC_TEST: u32 = SCRATCH + 0x68;
const HEALTH_WORD: u32 = SCRATCH + 0x6c;
const AUDIO_INFO: u32 = SCRATCH + 0x70;
const POSITION_WORD: u32 = SCRATCH + 0x74;
const LIST_CONTAINS_ANSWER: u32 = SCRATCH + 0x78;

/// The pages the native code reads globals from: every data constant of the module.
const PAGES: &[u32] = &[
    0x0101_2000,
    0x0101_6000,
    0x0102_0000,
    0x0108_4000,
    0x0108_a000,
    0x0108_b000,
    0x011c_d000,
    0x011c_e000,
    0x011d_0000,
    0x011d_1000,
    0x011d_3000,
    0x011d_4000,
    0x011d_e000,
    0x011e_0000,
    0x011f_1000,
    SCRATCH,
];

/// The seeds every test sweeps.
const SEEDS: [u32; 64] = seeds();

const fn seeds() -> [u32; 64] {
    let mut s = [0u32; 64];
    let mut i = 0;
    while i < 64 {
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

fn st0(value: f64) -> Ret {
    Ret {
        st0: value,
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

/// A stand-in that logs its words and answers 0.
fn generic(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x400, a);
    Ret::default()
}

/// A stand-in for a vtable slot: logs the slot and its words, answers the object's word for it.
fn slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    ret(e.mem.u32(vt + VT_SLOTS + SLOT))
}

/// A stand-in for a float vtable slot: answers the object's word for it as ST0.
fn float_slot<const SLOT: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    log_words(e, 0x8000 | SLOT, a);
    let vt = e.mem.u32(a[0]);
    st0(f64::from(f32::from_bits(e.mem.u32(vt + VT_SLOTS + SLOT))))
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

fn answer(e: &mut Engine, object: u32, slot: u32, word: u32) {
    let vt = e.mem.u32(object);
    e.mem.set_u32(vt + VT_SLOTS + slot, word);
}

/// A `BSSimpleList` node holding `item` and `next`.
fn node(e: &mut Engine, item: u32, next: u32) -> u32 {
    let n = e.mem.alloc(8);
    e.mem.set_u32(n, item);
    e.mem.set_u32(n + 4, next);
    n
}

/// A `BSSimpleList` of the items.
fn list(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        next = node(e, *item, next);
    }
    if next == 0 {
        e.mem.alloc(8)
    } else {
        next
    }
}

/// The addresses of this batch's functions: registered by the AI family, never doubled.
const FAMILY: &[u32] = &[
    0x0096_7aa0,
    0x0096_7ac0,
    0x0096_7ae0,
    0x0096_7b70,
    0x0096_7da0,
    0x0096_8630,
    0x0096_8650,
    0x0096_8690,
    0x0096_87b0,
    0x0096_8be0,
    0x0096_8f90,
    0x0096_9040,
    0x0096_90a0,
    0x0096_9110,
    0x0096_91d0,
    0x0096_9260,
    0x0096_94d0,
    0x0096_9700,
    0x0096_9760,
    0x0096_97c0,
    0x0096_9820,
    0x0096_9860,
    0x0096_98a0,
    0x0096_9910,
    0x0096_9930,
    0x0096_9ac0,
    0x0096_9ae0,
    0x0096_9b00,
    0x0096_9b20,
    0x0096_9b40,
    0x0096_9b80,
    0x0096_9bc0,
    0x0096_9c30,
    0x0096_9e70,
    0x0096_9e90,
    0x0096_9fa0,
    0x0096_a280,
    0x0096_a2b0,
    0x0096_a2d0,
    0x0096_a300,
    0x0096_a330,
    0x0096_a350,
    0x0096_a370,
    0x0096_a390,
    0x0096_a400,
    0x0096_a4b0,
    0x0096_a510,
    0x0096_a540,
    0x0096_a570,
    0x0096_a5a0,
    0x0096_a5c0,
    0x0096_a5f0,
    0x0096_a610,
    0x0096_a640,
    0x0096_a670,
    0x0096_a6a0,
    0x0096_a6d0,
    0x0096_a7b0,
];

/// The members of the leaf family this module reaches: registered by it, never doubled.
const LEAF: &[u32] = &[
    0x0055_9450,
    0x0072_6070,
    0x0044_ddc0,
    0x0068_15c0,
    0x0087_7a30,
    0x008d_8520,
    0x0082_56d0,
    0x0067_1d10,
];

/// Every address the module calls by address, minus the family and leaf members and the members
/// of other families that run their translation.
const CALLEES: &[u32] = &[
    0x0040_1000,
    0x0040_1030,
    0x0040_1170,
    0x0040_3550,
    0x0040_3d30,
    0x0040_3df0,
    0x0040_3e20,
    0x0041_0220,
    0x0041_0360,
    0x0041_2380,
    0x0041_26c0,
    0x0041_8770,
    0x0041_8b10,
    0x0041_9ad0,
    0x0041_d120,
    0x0043_8af0,
    0x0043_9ef0,
    0x0043_d4d0,
    0x0046_4f30,
    0x0047_0000,
    0x0047_4a00,
    0x0047_4a40,
    0x0047_bcf0,
    0x0048_39c0,
    0x0048_73d0,
    0x0048_7f50,
    0x0048_ebc0,
    0x0049_1040,
    0x0048_f7f0,
    0x004a_7290,
    0x004b_c550,
    0x004b_c780,
    0x004b_f220,
    0x004c_3380,
    0x004d_1360,
    0x0050_98e0,
    0x0054_44c0,
    0x0056_8cb0,
    0x0057_5d10,
    0x0058_ff60,
    0x0059_5c80,
    0x005a_1e50,
    0x005a_03f0,
    0x005a_4320,
    0x005a_e3d0,
    0x005c_0880,
    0x005c_1ae0,
    0x005c_c7a0,
    0x005d_43c0,
    0x005d_e9b0,
    0x005f_2420,
    0x005f_65d0,
    0x0063_f7b0,
    0x0065_8930,
    0x0066_ca00,
    0x0067_0b30,
    0x0067_0b90,
    0x0067_f030,
    0x0067_f140,
    0x0067_f3c0,
    0x0067_ff70,
    0x0068_00b0,
    0x0068_0110,
    0x006b_3eb0,
    0x006b_8310,
    0x006b_f8f0,
    0x006e_2b50,
    0x006e_cd40,
    0x0070_52f0,
    0x0070_54f0,
    0x0070_5a00,
    0x0076_b610,
    0x0077_38c0,
    0x007b_3fa0,
    0x007c_b2e0,
    0x007d_6e60,
    0x0080_f7d0,
    0x0082_2e00,
    0x0082_6b40,
    0x0082_6b90,
    0x0084_54f0,
    0x0086_7950,
    0x0086_7ea0,
    0x008a_6ce0,
    0x008a_8060,
    0x008a_8170,
    0x008b_06d0,
    0x008b_73f0,
    0x008b_78c0,
    0x008b_cbd0,
    0x008b_ffc0,
    0x008d_3fa0,
    0x008f_25e0,
    0x0090_3600,
    0x0090_5330,
    0x0093_a740,
    0x0094_4360,
    0x0095_0340,
    0x0095_0a60,
    0x0095_3c80,
    0x0095_90d0,
    0x0096_afc0,
    0x0098_39b0,
    0x0098_6500,
    0x0098_65b0,
    0x0098_6740,
    0x0098_67d0,
    0x0098_69a0,
    0x0099_0890,
    0x0099_1e80,
    0x009f_1350,
    0x009f_84d0,
    0x00aa_1070,
    0x00aa_10f0,
    0x00ec_62c0,
    0x00fd_f060,
];

/// Maps the pages and registers the stand-ins, once per engine.
fn stand_ins(e: &mut Engine) {
    e.map(LOG, 0x4000);
    // The zero page: a null pointer reads (and writes) zeros.
    e.map(0, 0x1000);
    for page in PAGES {
        e.map(*page, 0x1000);
    }
    for addr in CALLEES {
        e.register(*addr, generic);
    }
    // Every slot of a stand-in vtable is a stand-in too; the zero page's first word is a vtable,
    // so a slot call on a null object lands on one as well.
    for at in (0..VT_SLOTS).step_by(4) {
        e.register(VT_FN + at, generic);
    }
    e.mem.set_u32(0, VT_FN);
    macro_rules! slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, slot::<$s>); )* };
    }
    macro_rules! float_slots {
        ($($s:literal)*) => { $( e.register(VT_FN + $s, float_slot::<$s>); )* };
    }
    slots!(0x0 0x4 0x1f4 0x22c 0x27c 0x28 0x94 0x210 0x2f4 0x370 0x3a4 0x3b0 0x3fc 0x428 0x434 0x448 0x540 0x644);
    float_slots!(0xc 0x75c 0x764 0x76c);

    // The small accessors whose result the code uses, as the game's do.
    e.register(0x0065_8930, |e: &mut Engine, a| {
        ret(u32::from(e.mem.u16(a[0] + 0xa)))
    });
    // The values from the scratch page.
    e.register(0x00fd_f060, |e: &mut Engine, _| ret(e.mem.u32(TIME_VALUE)));
    e.register(0x0048_7f50, |e: &mut Engine, _| {
        ret(e.mem.u32(RANDOM_VALUE))
    });
    e.register(0x0048_ebc0, |e: &mut Engine, _| {
        st0(f64::from(e.mem.f32(WEIGHT_VALUE)))
    });
    e.register(0x004d_1360, |e: &mut Engine, _| {
        ret(u32::from(e.mem.u8(WEIGHT_FLAG)))
    });
    e.register(0x004a_7290, |e: &mut Engine, _| {
        st0(f64::from(e.mem.f32(LENGTH_VALUE)))
    });
    e.register(0x0056_8cb0, |e: &mut Engine, _| {
        ret(e.mem.f32(RADIUS_VALUE).to_bits())
    });
    e.register(0x0098_65b0, |e: &mut Engine, _| {
        ret(e.mem.u32(TARGET_ANSWER))
    });
    e.register(0x008b_06d0, |e: &mut Engine, a| {
        e.mem.set_u32(a[3], 0x1234_5678);
        ret(e.mem.u32(ATTACK_ANSWER))
    });
    e.register(0x0099_1e80, |e: &mut Engine, _| {
        ret(e.mem.u32(CREATED_GROUP))
    });
    e.register(0x0086_7950, |e: &mut Engine, _| {
        st0(f64::from(e.mem.f32(TIME_SCALE)))
    });
    e.register(0x0086_7ea0, |e: &mut Engine, _| {
        st0(f64::from(e.mem.f32(CALENDAR_VALUE)))
    });
    e.register(0x005a_03f0, |e: &mut Engine, _| {
        ret(e.mem.u32(STATE_ANSWER))
    });
    e.register(0x005a_1e50, |e: &mut Engine, _| {
        ret(e.mem.u32(NEEDS_ANSWER))
    });
    e.register(0x005d_43c0, |e: &mut Engine, _| {
        ret(e.mem.u32(EXTRA_LIST_WORD))
    });
    e.register(0x0041_8520, |e: &mut Engine, _| {
        ret(e.mem.u32(EXTRA_0X15_WORD))
    });
    e.register(0x007d_6e60, |e: &mut Engine, _| ret(e.mem.u32(GLOBAL_FLAG)));
    e.register(0x005c_0880, |e: &mut Engine, _| {
        ret(e.mem.u32(CONTROLLER_STATE_WORD))
    });
    e.register(0x0054_44c0, |e: &mut Engine, _| ret(e.mem.u32(CELL_TEST)));
    e.register(0x0094_4360, |e: &mut Engine, _| ret(e.mem.u32(SLEEP_TEST)));
    e.register(0x0095_3c80, |e: &mut Engine, _| ret(e.mem.u32(SLEEP_TEST)));
    e.register(0x0057_5d10, |e: &mut Engine, _| {
        ret(u32::from(e.mem.u8(INTERIOR)))
    });
    e.register(0x0050_98e0, |e: &mut Engine, _| {
        ret(e.mem.u32(FURNITURE_TEST))
    });
    e.register(0x0082_2e00, |e: &mut Engine, _| ret(e.mem.u32(MAGIC_TEST)));
    e.register(0x0048_73d0, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(0x0040_1170, |e: &mut Engine, a| {
        ret(u32::from(e.mem.u8(a[0] + 4)))
    });
    e.register(0x0048_39c0, |e: &mut Engine, a| {
        ret(a[0].wrapping_add(e.mem.u32(AUDIO_INFO)))
    });
    e.register(0x005f_65d0, |e: &mut Engine, _| {
        ret(e.mem.u32(LIST_CONTAINS_ANSWER))
    });
    e.register(0x0099_0890, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 0x20)));
    e.register(0x0090_3600, |e: &mut Engine, a| {
        ret(e.mem.u32(e.mem.u32(a[0] + 0x1c) + a[1] * 0x14))
    });
    e.register(0x005a_4320, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(0x0043_9ef0, |e: &mut Engine, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) - e.mem.f32(a[2] + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        ret(a[1])
    });
    e.register(0x0043_6aa0, |e: &mut Engine, a| ret(a[0] + 0x8c));
    e.register(0x0066_ca00, |e: &mut Engine, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 0x10 + 4 * i);
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        ret(a[1])
    });
    e.register(0x0045_bb20, |e: &mut Engine, a| {
        let scale = f32::from_bits(a[2]);
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) * scale;
            e.mem.set_f32(a[1] + 4 * i, value);
        }
        ret(a[1])
    });
    e.register(0x0063_c8a0, |e: &mut Engine, a| {
        for i in 0..3 {
            let value = e.mem.f32(a[0] + 4 * i) + e.mem.f32(a[1] + 4 * i);
            e.mem.set_f32(a[0] + 4 * i, value);
        }
        ret(a[0])
    });
    e.register(0x006e_cd40, |e: &mut Engine, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        ret(0)
    });
    e.register(0x004b_c550, |e: &mut Engine, a| {
        let list = e.mem.alloc(8);
        e.mem.set_u32(a[0], list);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[1]);
        ret(a[0])
    });
    e.register(0x007c_b2e0, |e: &mut Engine, a| {
        let count = e.mem.u32(a[0] + 8);
        let buffer = e.mem.u32(a[0] + 4);
        let item = e.mem.u32(a[1]);
        e.mem.set_u32(buffer + 4 * count, item);
        e.mem.set_u32(a[0] + 8, count + 1);
        ret(0)
    });
    e.register(0x006b_f8f0, |e: &mut Engine, a| {
        let count = e.mem.u32(a[0] + 8);
        let buffer = e.mem.u32(a[0] + 4);
        for i in a[1]..count - 1 {
            let next = e.mem.u32(buffer + 4 * (i + 1));
            e.mem.set_u32(buffer + 4 * i, next);
        }
        e.mem.set_u32(a[0] + 8, count - 1);
        ret(0)
    });
    e.register(0x0084_54f0, |e: &mut Engine, a| {
        e.mem.set_u32(a[0] + 8, 0);
        ret(0)
    });
    e.register(0x005a_e3d0, |e: &mut Engine, a| {
        let item = e.mem.u32(a[1]);
        let mut at = a[0];
        if e.mem.u32(at) != 0 {
            while e.mem.u32(at + 4) != 0 {
                at = e.mem.u32(at + 4);
            }
            let created = e.mem.alloc(8);
            e.mem.set_u32(at + 4, created);
            at = created;
        }
        e.mem.set_u32(at, item);
        ret(0)
    });
    e.register(0x0076_b610, |e: &mut Engine, a| {
        ret((e.mem.u32(a[0] + 8) == 0) as u32)
    });
    e.register(0x0063_f7b0, |e: &mut Engine, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(0)
    });
    e.register(0x0041_0360, |e: &mut Engine, a| ret(a[0]));
    e.register(0x0067_f030, |e: &mut Engine, a| ret(a[0]));
    e.register(0x0067_ff70, |e: &mut Engine, a| ret(a[0]));
    e.register(0x0041_8770, |e: &mut Engine, a| {
        ret(u32::from(e.mem.u16(a[0] + 0x10)))
    });
    e.register(0x0041_9ad0, |e: &mut Engine, a| {
        e.mem.set_u16(a[0] + 0x10, a[1] as u16);
        ret(0)
    });
    e.register(0x0041_d120, |e: &mut Engine, a| {
        ret((e.mem.u32(a[0] + 0x18) & 1) as u32)
    });
    e.register(0x0041_26c0, |e: &mut Engine, a| {
        ret((e.mem.u32(a[0] + 0x20) == e.mem.u32(a[1] + 0x20)) as u32)
    });
    e.register(0x00ec_62c0, |e: &mut Engine, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        ret(value as i32 as u32)
    });
    e.register(0x005d_e9b0, |e: &mut Engine, a| {
        e.mem.set_u8(a[0] + 0xe38, 0);
        ret(0)
    });
    e.register(0x0040_1000, |e: &mut Engine, a| {
        ret(e.mem.alloc(a[0].max(4)))
    });
}

/// The common part of every test here: this family and the leaf family on.
trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&AI)
            .family(&leaf::LEAVES)
            // The process array's accessors, which the now-native ProcessLists calls reach.
            .goes_by_address(&[0x005d_e0f0, 0x005b_e5c0, 0x0096_8670])
    }
}

#[test]
fn pc_p4_stand_ins_do_not_double_family_members() {
    for addr in CALLEES {
        assert!(!FAMILY.contains(addr), "{addr:08x} is this family's");
        assert!(!LEAF.contains(addr), "{addr:08x} is the leaf family's");
    }
}

/// The player object with a vtable of stand-ins and the global set.
fn new_player(e: &mut Engine) -> u32 {
    let player = object(e, 0xe5c);
    e.mem.set_u32(PLAYER, player);
    player
}

/// A process object with a vtable of stand-ins.
fn new_process(e: &mut Engine) -> u32 {
    object(e, 0x100)
}

#[test]
fn pc_p4_player_byte() {
    Diff::new(entry!(0x0096_7aa0, playercharacter_p4::fn_00967aa0()))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let player = new_player(e);
            e.mem.set_u8(player + 0x608, (case.word(0) & 0x7f) as u8);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_7ac0,
        playercharacter_p4::fn_00967ac0(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 0x7f, 0xff])])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        vec![player, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_pipboy_active() {
    Diff::new(entry!(
        0x0096_7ae0,
        playercharacter_p4::player_character_is_pipboy_active(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let animation = object(e, 0x100);
        if case.word(1) != 0 {
            e.mem.set_u32(player + 0x690, animation);
        }
        // The animation's sequence at index 2: 0 or a sequence object.
        let sequence = object(e, 0x80);
        e.mem.set_u32(
            e.mem.u32(animation) + VT_SLOTS + 0x14,
            if case.word(1) == 2 { sequence } else { 0 },
        );
        e.register_double(0x0049_1040, move |e: &mut Engine, a| {
            let vt = e.mem.u32(a[0]);
            ret(e.mem.u32(vt + VT_SLOTS + 0x14))
        });
        e.register(0x0048_f7f0, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 0x74)));
        e.register(0x005f_2420, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 8)));
        e.register(0x0070_5a00, |e: &mut Engine, _| {
            ret(u32::from(e.mem.u8(INTERIOR)))
        });
        // The sequence's group id: from the seed (0xe2, 0xf0 or another).
        e.mem
            .set_u32(sequence + 8, [0xe2, 0xf0, 7][(case.word(0) % 3) as usize]);
        vec![player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_group_accessors() {
    Diff::new(entry!(
        0x0096_8630,
        playercharacter_p4::fn_00968630(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        stand_ins(e);
        let group = object(e, 0x40);
        let buffer = e.mem.alloc(0x68 * 3);
        e.mem.set_u32(group + 8, buffer);
        for i in 0..3 {
            e.mem
                .set_u32(buffer + 0x68 * i, case.word(0).wrapping_add(i));
        }
        vec![group, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_8650, playercharacter_p4::fn_00968650(Ptr) -> u32))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let manager = object(e, 0x40);
            e.mem.set_u16(manager + 0xa, case.word(0) as u16);
            vec![manager]
        })
        .run()
        .assert_same();
}

#[test]
fn pc_p4_predicted_position() {
    Diff::new(entry!(
        0x0096_8690,
        playercharacter_p4::fn_00968690(Ptr, Ptr, f32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::F32])
    .setup(|e, case| {
        stand_ins(e);
        let reference = object(e, 0x100);
        let result = e.mem.alloc(0x10);
        // The position the callee answers, and the controller's velocity.
        let position = e.mem.alloc(0x10);
        for i in 0..3 {
            e.mem
                .set_f32(position + 4 * i, (case.word(0) % 7) as f32 + i as f32);
        }
        e.mem.set_u32(POSITION_WORD, position);
        e.register(0x0043_6aa0, |e: &mut Engine, _| {
            ret(e.mem.u32(POSITION_WORD))
        });
        let controller = object(e, 0x40);
        e.mem.set_u32(
            CONTROLLER,
            if case.word(0) & 1 != 0 { controller } else { 0 },
        );
        for i in 0..3 {
            e.mem.set_f32(controller + 0x10 + 4 * i, i as f32 + 1.0);
        }
        // A zero position object for the point the controller writes.
        vec![reference, result, case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_object_word() {
    Diff::new(entry!(
        0x0096_9860,
        playercharacter_p4::fn_00969860(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        if case.word(1) != 0 {
            let object = object(e, 0x100);
            e.mem.set_u32(object + 0x94, case.word(0));
            e.mem.set_u32(player + 0x224, object);
        }
        vec![player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_age_setters() {
    Diff::new(entry!(
        0x0096_97c0,
        playercharacter_p4::fn_009697c0(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        e.mem.set_u8(player + 0x7c6, (case.word(0) & 1) as u8);
        vec![player, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9820,
        playercharacter_p4::fn_00969820(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        e.mem.set_u8(player + 0x7c5, (case.word(0) & 1) as u8);
        vec![player, case.word(1)]
    })
    .run()
    .assert_same();
}

fn timer_state(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    e.mem.set_u32(TIME_VALUE, case.word(0).wrapping_mul(1000));
    e.mem.set_u32(0x011e_07ab, case.word(0) & 1);
    e.mem.set_u32(0x011e_07b4, case.word(0));
    vec![0]
}

#[test]
fn pc_p4_timer() {
    Diff::new(entry!(0x0096_9ac0, playercharacter_p4::fn_00969ac0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(timer_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_9ae0, playercharacter_p4::fn_00969ae0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(timer_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_9b00, playercharacter_p4::fn_00969b00(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(timer_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_9b20, playercharacter_p4::fn_00969b20(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(timer_state)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_9b40,
        playercharacter_p4::fn_00969b40(Ptr) -> i32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        e.mem.set_u32(TIME_VALUE, case.word(0).wrapping_mul(1000));
        e.mem.set_u32(0x011e_07b4, case.word(0) % 7);
        e.mem.set_u32(0x011d_3570 + 4, case.word(0) % 11);
        vec![0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9b80,
        playercharacter_p4::fn_00969b80(Ptr) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        e.mem.set_u32(TIME_VALUE, case.word(0).wrapping_mul(1000));
        e.mem.set_u32(0x011e_07b4, case.word(0) % 7);
        e.mem.set_u32(0x011d_3570 + 4, case.word(0) % 11);
        e.mem.set_u32(0x011e_07ab, case.word(0) & 1);
        vec![0]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_hardcore_reset_flag() {
    Diff::new(entry!(
        0x0096_9e70,
        playercharacter_p4::fn_00969e70(Ptr<_>) -> u8
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        e.mem.set_u8(player + 0xe39, case.word(0) as u8);
        vec![player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_caravan_card() {
    Diff::new(entry!(
        0x0096_9bc0,
        playercharacter_p4::fn_00969bc0(Ptr<_>, u32) -> bool
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let inactive = list(e, &[case.word(0) | 1]);
        let active = list(e, &[case.word(0) | 2]);
        e.mem.set_u32(player + 0x614, inactive);
        e.mem.set_u32(player + 0x618, active);
        e.mem.set_u32(LIST_CONTAINS_ANSWER, case.word(1));
        vec![player, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_ammo_total_and_weight() {
    Diff::new(entry!(
        0x0096_9040,
        playercharacter_p4::player_character_get_num_rock_it_ammo(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let count = case.word(0) % 4;
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(player + 0xdf4 + 4, buffer);
        e.mem.set_u32(player + 0xdf4 + 8, count);
        for i in 0..count {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, case.word(0).wrapping_add(i) % 5);
            e.mem.set_u32(buffer + 4 * i, item);
        }
        vec![player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9110,
        playercharacter_p4::player_character_reset_rock_it_ammo_weight(Ptr<_>, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        e.mem.set_f32(WEIGHT_VALUE, (case.word(0) % 5) as f32 * 0.5);
        e.mem.set_u8(WEIGHT_FLAG, (case.word(0) & 1) as u8);
        let count = case.word(0) % 4;
        let buffer = e.mem.alloc(0x40);
        e.mem.set_u32(player + 0xdf4 + 4, buffer);
        e.mem.set_u32(player + 0xdf4 + 8, count);
        for i in 0..count {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, i + 1);
            e.mem.set_u32(item + 8, case.word(0).wrapping_add(i));
            e.mem.set_u32(buffer + 4 * i, item);
        }
        e.mem.set_f32(player + 0xe04, 3.0);
        vec![player, case.word(1) & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_small_array_constructors() {
    Diff::new(entry!(0x0096_a2d0, playercharacter_p4::fn_0096a2d0(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(8);
            e.mem.set_u32(block, case.word(0));
            e.mem.set_u32(block + 4, case.word(0).wrapping_mul(3));
            vec![block]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_a330,
        playercharacter_p4::fn_0096a330(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, case.word(0).wrapping_mul(7));
        vec![array, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_a350,
        playercharacter_p4::fn_0096a350(Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let array = e.mem.alloc(0x10);
        e.mem.set_u16(array + 4, case.word(0) as u16);
        vec![array]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_a370,
        playercharacter_p4::fn_0096a370(Ptr, u32) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, case.word(0).wrapping_mul(7));
        vec![array, case.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_a2b0,
        playercharacter_p4::fn_0096a2b0(Ptr, u32) -> Ptr
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, case.word(0).wrapping_mul(7));
        vec![array, case.word(1)]
    })
    .run()
    .assert_same();
}

/// A setting's value slot in the settings part of the scratch page.
fn setting_slot(setting: u32) -> u32 {
    SCRATCH + 0x200 + (setting & 0xff) * 4
}

#[test]
fn pc_p4_usability_test() {
    const INDEX_ANSWER: u32 = SCRATCH + 0x80;
    const FORM_TEST_A: u32 = SCRATCH + 0x84;
    const FORM_TEST_B: u32 = SCRATCH + 0x88;
    Diff::new(entry!(
        0x0096_7b70,
        playercharacter_p4::fn_00967b70(Ptr<_>, Ptr) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x18, 0x19, 0x1a, 0x1d, 0x1e, 0x28, 0x29, 0x2f, 0x30]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let seed = case.word(0);
        let kind = case.word(1) as u8;
        // A process whose 0x148 slot answers an ItemChange of the entry's form.
        let process = new_process(e);
        e.mem.set_u32(player + 0x68, process);
        let form = object(e, 0x20);
        e.mem.set_u8(form + 4, kind);
        e.mem.set_u32(form + 0x10, seed % 4);
        answer(e, form, 0x94, seed & 1);
        let weapon_entry = e.mem.alloc(0xc);
        e.mem.set_u32(weapon_entry + 8, form);
        answer(
            e,
            process,
            0x148,
            if seed & 8 != 0 { weapon_entry } else { 0 },
        );
        // The entry: its form and an extra data list.
        let extra = object(e, 0x30);
        e.mem.set_u32(extra + 0x1c, seed & 1);
        let entry = e.mem.alloc(0xc);
        e.mem.set_u32(entry + 8, form);
        if seed & 2 != 0 {
            let head = node(e, extra, 0);
            e.mem.set_u32(entry, head);
        }
        // The health extra data and the extra lookups.
        let health = object(e, 0x20);
        e.mem
            .set_f32(health + 0xc, if seed & 4 != 0 { 2.0 } else { 0.0 });
        e.mem
            .set_u32(HEALTH_WORD, if seed & 4 != 0 { health } else { 0 });
        e.register(0x0041_0220, |e: &mut Engine, a| {
            log_words(e, 0x501, a);
            ret(e.mem.u32(HEALTH_WORD))
        });
        e.register(0x0041_8b10, |e: &mut Engine, a| {
            log_words(e, 0x502, a);
            ret(e.mem.u32(a[0] + 0x1c) & 1)
        });
        e.register(0x0047_bcf0, |e: &mut Engine, a| {
            log_words(e, 0x503, a);
            ret(e.mem.u32(FORM_TEST_A))
        });
        e.register(0x0080_f7d0, |e: &mut Engine, a| {
            log_words(e, 0x504, a);
            ret(e.mem.u32(FORM_TEST_B))
        });
        e.mem.set_u32(FORM_TEST_A, seed & 1);
        e.mem.set_u32(FORM_TEST_B, (seed >> 1) & 1);
        // The weapon's two forms at +0xa4.
        e.mem.set_u32(form + 0xa4, form);
        let second = if seed & 0x10 != 0 { object(e, 0x20) } else { 0 };
        e.mem.set_u32(form + 0xa8, second);
        e.register(0x0047_4a00, |e: &mut Engine, a| ret(e.mem.u32(a[0])));
        e.register(0x0047_4a40, |e: &mut Engine, a| ret(e.mem.u32(a[0] + 4)));
        e.mem
            .set_u32(INDEX_ANSWER, if seed & 0x20 != 0 { 3 } else { u32::MAX });
        e.register(0x0058_ff60, |e: &mut Engine, a| {
            log_words(e, 0x505, a);
            ret(e.mem.u32(INDEX_ANSWER))
        });
        vec![player, entry]
    })
    .run()
    .assert_same();
}

/// The player with a RockIt ammunition array of `count` entries; entry `i` holds form
/// `forms[i % forms.len()]`, number `i + 1` and, when `extras`, an extra data list.
fn ammo_world(e: &mut Engine, seed: u32, forms: &[u32]) -> u32 {
    let player = new_player(e);
    let count = seed % 4;
    let buffer = e.mem.alloc(0x40);
    e.mem.set_u32(player + 0xdf4 + 4, buffer);
    e.mem.set_u32(player + 0xdf4 + 8, count);
    e.mem.set_f32(WEIGHT_VALUE, (seed % 5) as f32 * 0.5);
    e.mem.set_u8(WEIGHT_FLAG, (seed & 1) as u8);
    e.mem.set_f32(player + 0xe04, 1.5);
    for i in 0..count {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, forms[i as usize % forms.len()]);
        e.mem.set_u32(item + 4, i + 1);
        let extra = object(e, 0x30);
        e.mem.set_u32(extra, seed.wrapping_add(i));
        e.mem.set_u32(extra + 0x18, (seed >> i) & 1);
        e.mem.set_u16(extra + 0x10, (i + 2) as u16);
        let head = node(e, extra, 0);
        e.mem.set_u32(item, head);
        e.mem.set_u32(buffer + 4 * i, item);
    }
    player
}

#[test]
fn pc_p4_rockit_add() {
    Diff::new(entry!(
        0x0096_87b0,
        playercharacter_p4::player_character_add_rock_it_ammo(Ptr<_>, u32, u32, i32)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x1000, 0x2000]),
        Input::Flag,
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        stand_ins(e);
        let player = ammo_world(e, case.word(0), &[case.word(1), 0x3000]);
        let extra = if case.word(2) == 1 {
            let extra = object(e, 0x30);
            e.mem.set_u32(extra + 0x20, case.word(0));
            e.mem.set_u32(extra + 0x18, (case.word(0) >> 2) & 1);
            extra
        } else {
            0
        };
        vec![player, case.word(1), extra, case.word(3)]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_rockit_remove() {
    Diff::new(entry!(
        0x0096_8be0,
        playercharacter_p4::player_character_remove_rock_it_ammo(Ptr<_>, u32, u32, i32, u8) -> u32
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x1000, 0x2000]),
        Input::Flag,
        Input::Of(&[1, 2, 3, 5]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        let player = ammo_world(e, case.word(0), &[case.word(1), 0x3000]);
        let extra = if case.word(2) == 1 {
            let extra = object(e, 0x30);
            e.mem.set_u32(extra + 0x20, case.word(0));
            e.mem.set_u32(extra + 0x18, (case.word(0) >> 2) & 1);
            e.mem.set_u16(extra + 0x10, (case.word(3) % 5) as u16);
            // It is the extra data list of the first entry.
            if case.word(0) % 4 != 0 {
                let first = e.mem.u32(e.mem.u32(player + 0xdf4 + 4));
                let head = e.mem.u32(first);
                e.mem.set_u32(head, extra);
            }
            extra
        } else {
            0
        };
        vec![player, case.word(1), extra, case.word(3), case.word(4) & 1]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_rockit_random() {
    Diff::new(entry!(
        0x0096_8f90,
        playercharacter_p4::fn_00968f90(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let player = ammo_world(e, case.word(0), &[0x1000, 0x2000]);
        e.mem.set_u32(RANDOM_VALUE, case.word(0));
        vec![player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_rockit_clear_and_return() {
    Diff::new(entry!(
        0x0096_90a0,
        playercharacter_p4::player_character_clear_rock_it_ammo(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let player = ammo_world(e, case.word(0), &[0x1000, 0x2000]);
        vec![player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_91d0,
        playercharacter_p4::player_character_return_rock_it_ammo(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = ammo_world(e, case.word(0), &[0x1000, 0x2000]);
        let inventory = if case.word(1) == 1 { 0xabc } else { 0 };
        e.register_double(0x004b_f220, move |e: &mut Engine, a| {
            log_words(e, 0x506, a);
            ret(inventory)
        });
        vec![player]
    })
    .run()
    .assert_same();
}

/// A vtable of stand-in slots, not attached to an object.
fn vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(2 * VT_SLOTS);
    for at in (0..VT_SLOTS).step_by(4) {
        e.mem.set_u32(vt + at, VT_FN + at);
    }
    vt
}

/// A combat group: members (0x14-byte entries at +0x1c, count at +0x20) and targets (0x68-byte
/// entries at +0xc, count at +0x10).
fn combat_group(e: &mut Engine, members: &[u32], targets: &[u32]) -> u32 {
    let group = object(e, 0x40);
    let member_buffer = e.mem.alloc(0x14 * members.len().max(1) as u32);
    for (i, actor) in members.iter().enumerate() {
        e.mem.set_u32(member_buffer + 0x14 * i as u32, *actor);
    }
    e.mem.set_u32(group + 0x1c, member_buffer);
    e.mem.set_u32(group + 0x20, members.len() as u32);
    let target_buffer = e.mem.alloc(0x68 * targets.len().max(1) as u32);
    for (i, actor) in targets.iter().enumerate() {
        e.mem.set_u32(target_buffer + 0x68 * i as u32, *actor);
    }
    e.mem.set_u32(group + 0xc, target_buffer);
    e.mem.set_u32(group + 0x10, targets.len() as u32);
    group
}

#[test]
fn pc_p4_combat_clean_up() {
    Diff::new(entry!(
        0x0096_7da0,
        playercharacter_p4::fn_00967da0(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2, 3, 4, 5])])
    .translation_calls_plainly(&[0x0096_8670])
    .setup(|e, case| {
        stand_ins(e);
        let seed = case.word(0);
        let scenario = case.word(1);
        let player = new_player(e);
        let position = e.mem.alloc(0x10);
        for i in 0..3 {
            e.mem
                .set_f32(position + 4 * i, (seed % 5) as f32 + i as f32);
        }
        answer(e, player, 0x1f4, position);
        // The player's own group, sometimes.
        let own_member = object(e, 0x40);
        answer(e, own_member, 0x1f4, position);
        let group = combat_group(e, &[own_member], &[]);
        if scenario >= 3 {
            e.mem.set_u32(player + 0xd64, group);
        }
        // Another group that targets the player.
        let actor = object(e, 0x40);
        answer(e, actor, 0x1f4, position);
        let target_actor = object(e, 0x40);
        answer(e, target_actor, 0x1f4, position);
        let targets = if scenario == 3 {
            vec![target_actor]
        } else {
            vec![]
        };
        let other = combat_group(e, &[actor], &targets);
        // The manager and its groups.
        let manager = object(e, 0x40);
        let buffer = e.mem.alloc(8);
        e.mem.set_u32(buffer, other);
        e.mem.set_u32(manager + 4, buffer);
        e.mem.set_u16(manager + 0xa, 1);
        e.mem.set_u32(0x011f_1958, manager);
        // The list of entries, one entry naming the actor.
        let entry = e.mem.alloc(0x20);
        e.mem.set_u32(entry + 8, actor);
        let entries = if scenario == 0 { 0 } else { list(e, &[entry]) };
        e.mem.set_u32(ENTRIES_WORD, entries);
        // `00971fd0` runs for real now: one old crime in the level-3 crime list, moved to its
        // result list. The remove really removes, so its walk ends.
        let crime = e.mem.alloc(0x40);
        e.mem.set_u32(crime + 8, 0);
        e.mem.set_u32(crime + 0x38, 0);
        let crime_node = e.mem.alloc(8);
        e.mem.set_u32(crime_node, crime);
        e.mem.set_u32(0x011e_0ed0, crime_node);
        e.register(0x009e_32d0, |e: &mut Engine, a| {
            ret(if a[0] == 0 { 0 } else { e.mem.u32(a[0] + 0x38) })
        });
        e.register(0x008b_cc60, |e: &mut Engine, a| {
            e.mem.set_u32(a[1], 0);
            ret(0)
        });
        e.register(0x0043_5e00, |e: &mut Engine, a| Ret {
            st0: f64::from(e.mem.f32(a[0])),
            ..Ret::default()
        });
        e.register(0x0090_5330, |e: &mut Engine, a| {
            let value = e.mem.u32(a[1]);
            let mut node = a[0];
            while node != 0 && e.mem.u32(node) != 0 {
                if e.mem.u32(node) == value {
                    let next = e.mem.u32(node + 4);
                    if next != 0 {
                        e.mem.set_u32(node, e.mem.u32(next));
                        e.mem.set_u32(node + 4, e.mem.u32(next + 4));
                    } else {
                        e.mem.set_u32(node, 0);
                        e.mem.set_u32(node + 4, 0);
                    }
                    break;
                }
                node = e.mem.u32(node + 4);
            }
            ret(0)
        });
        let dialogue = e.mem.alloc(0x10);
        e.mem.set_u32(0x011f_1708, dialogue);
        e.mem.set_f32(0x0108_a8a0, 1.0e30);
        e.mem.set_u32(TARGET_ANSWER, u32::from(scenario != 0));
        e.mem
            .set_u32(ATTACK_ANSWER, u32::from(scenario == 1 || scenario == 4));
        let created_member = object(e, 0x40);
        let created = combat_group(e, &[created_member], &[]);
        e.mem.set_u32(CREATED_GROUP, created);
        // The actors whose packages are evaluated.
        let actor2 = e.mem.alloc(0x40);
        let package = e.mem.alloc(0x40);
        e.mem
            .set_u8(package + 0x20, [0x18u8, 0x16, 0x0a, 5][(seed % 4) as usize]);
        let actor2_process = new_process(e);
        answer(e, actor2_process, 0x27c, package);
        e.mem.set_u32(actor2 + 0x68, actor2_process);
        let actors = list(e, &[actor2]);
        e.mem.set_u32(ACTOR_NODE, actors);
        // `0096e290` runs for real now: the alive actor list is embedded at ProcessLists+0x80.
        e.mem.set_u32(0x011e_0f00, e.mem.u32(ACTOR_NODE));
        e.mem.set_u32(0x011e_0f04, e.mem.u32(ACTOR_NODE + 4));
        // The group target removal really removes, so the loop ends.
        e.register(0x0098_6500, |e: &mut Engine, a: &[u32]| {
            log_words(e, 0x510, a);
            let count = e.mem.u32(a[0] + 0x10);
            let buffer = e.mem.u32(a[0] + 0xc);
            for i in 0..count.saturating_sub(1) {
                let next = e.mem.u32(buffer + 0x68 * (i + 1));
                e.mem.set_u32(buffer + 0x68 * i, next);
            }
            e.mem.set_u32(a[0] + 0x10, count.saturating_sub(1));
            Ret::default()
        });
        e.register(0x008b_ffc0, |e: &mut Engine, a: &[u32]| {
            log_words(e, 0x511, a);
            ret(u32::from(e.mem.u8(a[0] + 0x40) & 1))
        });
        vec![player]
    })
    .run()
    .assert_same();
}

/// The player and its process with the slots the package starters use, and a package whose
/// target object sits at +0x30.
fn package_world(e: &mut Engine, seed: u32) -> (u32, u32) {
    let player = new_player(e);
    let process = new_process(e);
    e.mem.set_u32(player + 0x68, process);
    let package = e.mem.alloc(0x40);
    let target = e.mem.alloc(0x40);
    e.mem.set_u32(package + 0x30, target);
    e.register_double(0x0067_0b90, move |e: &mut Engine, a: &[u32]| {
        log_words(e, 0x520, a);
        ret(package)
    });
    (player, process)
}

#[test]
fn pc_p4_package_starters() {
    Diff::new(entry!(
        0x0096_9260,
        playercharacter_p4::fn_00969260(Ptr<_>, u32, u32, u32, u8)
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x5555, 0x6666]),
        Input::Of(&[0x11, 0x22]),
        Input::Of(&[0x33, 0x44]),
        Input::Flag,
    ])
    .setup(|e, case| {
        stand_ins(e);
        let (player, _) = package_world(e, case.word(0));
        vec![
            player,
            case.word(1),
            case.word(2),
            case.word(3),
            case.word(4) & 1,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_94d0,
        playercharacter_p4::fn_009694d0(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0x5555, 0x6666])])
    .setup(|e, case| {
        stand_ins(e);
        let (player, _) = package_world(e, case.word(0));
        let early = case.word(0) & 1;
        e.register_double(0x008a_8170, move |e: &mut Engine, a: &[u32]| {
            log_words(e, 0x522, a);
            ret(early)
        });
        vec![player, case.word(1)]
    })
    .run()
    .assert_same();
}

fn package_type_state(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let player = new_player(e);
    let process = new_process(e);
    e.mem.set_u32(player + 0x68, process);
    let package = e.mem.alloc(0x40);
    e.mem.set_u8(package + 0x20, case.word(1) as u8);
    answer(
        e,
        process,
        0x22c,
        if case.word(2) == 1 { package } else { 0 },
    );
    e.register(0x0093_a740, |e: &mut Engine, a: &[u32]| {
        log_words(e, 0x523, a);
        ret((a[0] >> 2) & 1)
    });
    vec![player]
}

#[test]
fn pc_p4_package_type_tests() {
    Diff::new(entry!(
        0x0096_9700,
        playercharacter_p4::fn_00969700(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x25, 0x26, 0x27]),
        Input::Flag,
    ])
    .setup(package_type_state)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9760,
        playercharacter_p4::fn_00969760(Ptr<_>) -> bool
    ))
    .common()
    .inputs(&[
        Input::Of(&SEEDS),
        Input::Of(&[0x25, 0x26, 0x27]),
        Input::Flag,
    ])
    .setup(package_type_state)
    .run()
    .assert_same();
}

#[test]
fn pc_p4_marker_lookup() {
    Diff::new(entry!(
        0x0096_98a0,
        playercharacter_p4::fn_009698a0(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let info = e.mem.alloc(0x40);
        e.mem.set_u32(info + 0x24, case.word(0));
        let marker = e.mem.alloc(0x10);
        e.mem.set_u32(marker + 4, info);
        if case.word(1) == 1 {
            e.mem.set_u32(player + 0x7dc, marker);
        }
        e.mem.set_u32(AUDIO_INFO, case.word(0).wrapping_mul(5));
        vec![player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9910,
        playercharacter_p4::fn_00969910(Ptr) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let object = object(e, 0x40);
        e.mem.set_u32(object + 0x24, case.word(0));
        e.mem.set_u32(AUDIO_INFO, case.word(0).wrapping_mul(5));
        vec![object]
    })
    .run()
    .assert_same();
}

/// Answers `Some(word)` of the scratch answer, 0 passing the marker over.
fn marker_site(e: &mut Engine, _a: &[u32]) -> Option<u32> {
    let answer = e.mem.u32(SCRATCH + 0x90);
    if answer == 0 {
        Some(0)
    } else {
        Some(answer)
    }
}

#[test]
fn pc_p4_marker_search() {
    Diff::new(entry!(
        0x0096_9930,
        playercharacter_p4::fn_00969930(Ptr<_>) -> u32
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1])])
    .setup(|e, case| {
        stand_ins(e);
        let seed = case.word(0);
        let player = new_player(e);
        let position = e.mem.alloc(0x10);
        answer(e, player, 0x1f4, position);
        e.mem.set_f32(0x0101_6970, 50.0);
        let count = 3;
        let mut markers = Vec::new();
        for i in 0..count {
            let reference = object(e, 0x40);
            answer(e, reference, 0x1f4, position + 4 * (i % 3));
            let marker = e.mem.alloc(0x10);
            e.mem.set_u32(
                marker,
                if i == 2 && seed & 4 != 0 {
                    0
                } else {
                    reference
                },
            );
            markers.push(marker);
        }
        let head = player + 0x7d4;
        e.mem.set_u32(head, markers[0]);
        let mut previous = head;
        for marker in &markers[1..] {
            let n = node(e, *marker, 0);
            e.mem.set_u32(previous + 4, n);
            previous = n;
        }
        // Distances and radii in turn, from the seed.
        let lengths: Vec<f64> = (0..count)
            .map(|i| f64::from((seed % 7 + i) as f32 * 10.0))
            .collect();
        let radii: Vec<f64> = (0..count)
            .map(|i| f64::from(((seed >> i) % 5) as f32 * 2.0))
            .collect();
        let mut next = 0usize;
        let lengths_copy = lengths.clone();
        e.register_double(0x0059_5c80, move |_: &mut Engine, _: &[u32]| {
            st0(lengths_copy[next % lengths_copy.len()])
        });
        let mut next = 0usize;
        let radii_copy = radii.clone();
        e.register_double(0x0056_8cb0, move |_: &mut Engine, _: &[u32]| {
            let value = radii_copy[next % radii_copy.len()];
            next += 1;
            ret((value as f32).to_bits())
        });
        if case.word(1) == 1 {
            use engine_core::extend::{jip_patches, Owner, SiteSlot};
            e.on_site(SiteSlot::new(Owner::Jip, 0x0096_99c5), marker_site);
            e.set_jip_patches(jip_patches::FIXES);
            e.mem
                .set_u32(SCRATCH + 0x90, if seed & 1 != 0 { position } else { 0 });
        }
        vec![player]
    })
    .run()
    .assert_same();
}

/// The state the hardcore update reads, as the translation's tests build it.
fn hardcore_world(e: &mut Engine, seed: u32) -> u32 {
    let player = new_player(e);
    e.set_global(0x0101_2638, 1.0f64);
    e.mem.set_f32(TIME_SCALE, 1.0);
    e.mem.set_f32(CALENDAR_VALUE, 100.0);
    e.register(0x0040_3e20, |_: &mut Engine, a: &[u32]| {
        ret(setting_slot(a[0]))
    });
    e.mem.set_f32(setting_slot(0x011d_0c48), 3.0);
    e.mem.set_f32(setting_slot(0x011d_1440), 6.0);
    e.mem.set_f32(setting_slot(0x011d_1014), 12.0);
    e.set_global(0x011e_0d7c, 90.0f32);
    e.set_global(0x011e_0d74, 95.0f32);
    e.set_global(0x011e_0d78, 70.0f32);
    if seed & 0x10 != 0 {
        e.set_global(0x011e_0d7c, 0.0f32);
    }
    if seed & 0x20 != 0 {
        e.set_global(0x011e_0d74, 80.0f32);
    }
    e.mem.set_u8(player + 0xe39, ((seed >> 1) & 1) as u8);
    e.mem.set_u32(STATE_ANSWER, (seed & 1) as u32);
    e.mem.set_u32(NEEDS_ANSWER, ((seed >> 2) & 1) as u32);
    answer(e, player, 0x3b0, 0);
    player
}

/// Answers the scratch word: the JIP hardcore seam's answer.
fn hardcore_site(e: &mut Engine, _a: &[u32]) -> Option<u32> {
    Some(e.mem.u32(SCRATCH + 0x94))
}

#[test]
fn pc_p4_hardcore_update() {
    Diff::new(entry!(
        0x0096_9c30,
        playercharacter_p4::player_character_update_hardcore_mode(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let player = hardcore_world(e, case.word(0));
        vec![player]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_9c30,
        playercharacter_p4::player_character_update_hardcore_mode(Ptr<_>)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Flag])
    .setup(|e, case| {
        use engine_core::extend::{jip_patches, Owner, SiteSlot};
        stand_ins(e);
        let player = hardcore_world(e, case.word(0));
        e.on_site(SiteSlot::new(Owner::Jip, 0x0096_9c41), hardcore_site);
        e.set_jip_patches(jip_patches::INSTALLED);
        e.mem.set_u32(SCRATCH + 0x94, case.word(1));
        vec![player]
    })
    .run()
    .assert_same();
}

#[test]
fn pc_p4_set_hardcore() {
    Diff::new(entry!(
        0x0096_9e90,
        playercharacter_p4::player_character_set_hardcore(Ptr<_>, u32, u8)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        stand_ins(e);
        let player = new_player(e);
        let vt = vtable(e);
        e.mem.set_u32(player + 0xa4, vt);
        let current = ((case.word(0) % 9) as f32) + 0.5;
        e.mem.set_u32(vt + VT_SLOTS + 0xc, current.to_bits());
        answer(e, player, 0x3a4, 0);
        let extra_list = e.mem.alloc(0x20);
        let extra_0x15 = e.mem.alloc(0x20);
        e.mem.set_u32(EXTRA_LIST_WORD, extra_list);
        e.mem.set_u32(EXTRA_0X15_WORD, extra_0x15);
        e.mem.set_u32(GLOBAL_FLAG, (case.word(0) & 1) as u32);
        vec![player, case.word(1), case.word(2) & 1]
    })
    .run()
    .assert_same();
}

/// A position kept in the scratch page for the sleep test.
const SLEEP_953: u32 = SCRATCH + 0x98;

#[test]
fn pc_p4_sleep_request() {
    const REASONS: [u32; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    Diff::new(entry!(0x0096_9fa0, playercharacter_p4::fn_00969fa0(Ptr<_>)))
        .common()
        .family(&ai_queries::AI_QUERIES)
        .inputs(&[Input::Of(&SEEDS), Input::Of(&REASONS)])
        .setup(|e, case| {
            stand_ins(e);
            let reason = case.word(1);
            let player = new_player(e);
            let process = new_process(e);
            e.mem.set_u32(player + 0x68, process);
            let position = e.mem.alloc(0x10);
            e.mem.set_f32(position + 8, 100.0);
            answer(e, player, 0x1f4, position);
            e.mem.set_f32(0x0108_4d20, 1.0);
            e.mem.set_f32(0x0101_62c0, 2.5);
            e.register(0x0095_3c80, |e: &mut Engine, _: &[u32]| {
                ret(e.mem.u32(SLEEP_953))
            });
            e.register(0x0057_b0a0, |_: &mut Engine, _: &[u32]| st0(0.0));
            e.mem.set_u32(SLEEP_TEST, 1);
            match reason {
                0 => answer(e, player, 0x448, 1),
                1 => e.mem.set_u32(SLEEP_953, 1),
                2 => {
                    e.mem.set_u32(player + 0x68, 0);
                    e.mem.set_f32(0x0108_4d20, 0.0);
                }
                3 => e.mem.set_u32(PROCESS_TEST, 1),
                4 => {
                    answer(e, process, 0x28c, 0x77);
                    e.mem.set_u32(CONTROLLER_STATE_WORD, 1);
                }
                5 => {
                    answer(e, process, 0x28c, 0x77);
                    e.mem.set_u32(CONTROLLER_STATE_WORD, 2);
                }
                6 => e.mem.set_u32(CELL_TEST, 1),
                7 => e.mem.set_u32(SLEEP_TEST, 0),
                8 => e.mem.set_u32(FURNITURE_TEST, 1),
                9 => answer(e, process, 0x764, 1.0f32.to_bits()),
                10 => e.mem.set_u32(MAGIC_TEST, 1),
                _ => {}
            }
            vec![player]
        })
        .run()
        .assert_same();
}

fn map_base_state(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let block = e.mem.alloc(0x20);
    e.mem.set_u32(block + 8, case.word(0));
    vec![block]
}

fn array_vtable_state(e: &mut Engine, _case: &Case) -> Vec<u32> {
    stand_ins(e);
    vec![e.mem.alloc(0x20)]
}

fn deleting_destructor_state(e: &mut Engine, case: &Case) -> Vec<u32> {
    stand_ins(e);
    let block = e.mem.alloc(0x20);
    e.mem.set_u32(block + 8, case.word(0));
    vec![block, case.word(1) & 1]
}

#[test]
fn pc_p4_map_constructors() {
    Diff::new(entry!(0x0096_a280, playercharacter_p4::fn_0096a280(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 8])])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x20);
            e.register_double(0x00aa_1070, move |_: &mut Engine, a: &[u32]| {
                ret(0x0700_0000 + a[0])
            });
            vec![block, case.word(1)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a390, playercharacter_p4::fn_0096a390(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 8])])
        .setup(|e, _case| {
            stand_ins(e);
            e.register(0x00aa_1070, |_: &mut Engine, a: &[u32]| {
                ret(0x0700_0000 + a[0])
            });
            vec![e.mem.alloc(0x20), 8]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_a400,
        playercharacter_p4::fn_0096a400(Ptr, Ptr, Ptr, Ptr)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS), Input::Of(&[1, 3])])
    .setup(|e, case| {
        stand_ins(e);
        let table = object(e, 0x20);
        let buckets = e.mem.alloc(16);
        let second = e.mem.alloc(12);
        let first = e.mem.alloc(12);
        let third = e.mem.alloc(12);
        e.mem.set_u32(table + 4, 4);
        e.mem.set_u32(table + 8, buckets);
        e.mem.set_u32(buckets + 4, first);
        e.mem.set_u32(buckets + 12, third);
        e.mem.set_u32(first, second);
        e.mem.set_u32(first + 4, 11);
        e.mem.set_u8(first + 8, 1);
        e.mem.set_u32(second + 4, 22);
        e.mem.set_u8(second + 8, 2);
        e.mem.set_u32(third + 4, 33);
        e.mem.set_u8(third + 8, 3);
        let out = e.mem.alloc(12);
        e.mem
            .set_u32(out, if case.word(1) == 1 { first } else { third });
        vec![table, out, out + 4, out + 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_a4b0, playercharacter_p4::fn_0096a4b0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(map_base_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a510, playercharacter_p4::fn_0096a510(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(map_base_state)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x0096_a540,
        playercharacter_p4::fn_0096a540(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let block = object(e, 0x20);
        let item = e.mem.alloc(0xc);
        e.mem.set_u8(item + 8, (case.word(0) & 0x7f) as u8);
        vec![block, item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x0096_a610,
        playercharacter_p4::fn_0096a610(Ptr, u32)
    ))
    .common()
    .inputs(&[Input::Of(&SEEDS)])
    .setup(|e, case| {
        stand_ins(e);
        let block = e.mem.alloc(0x20);
        e.mem.set_u16(block + 0xa, case.word(0) as u16);
        vec![block, case.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x0096_a570, playercharacter_p4::fn_0096a570(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(array_vtable_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a5a0, playercharacter_p4::fn_0096a5a0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(array_vtable_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a5c0, playercharacter_p4::fn_0096a5c0(Ptr) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(array_vtable_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a5f0, playercharacter_p4::fn_0096a5f0(Ptr)))
        .common()
        .inputs(&[Input::Of(&SEEDS)])
        .setup(array_vtable_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a300, playercharacter_p4::fn_0096a300(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(deleting_destructor_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a670, playercharacter_p4::fn_0096a670(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(deleting_destructor_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a6a0, playercharacter_p4::fn_0096a6a0(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(deleting_destructor_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a6d0, playercharacter_p4::fn_0096a6d0(Ptr, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Flag])
        .setup(deleting_destructor_state)
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a640, playercharacter_p4::fn_0096a640(Ptr, u32, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 4]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            stand_ins(e);
            vec![e.mem.alloc(0x20), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x0096_a7b0, playercharacter_p4::fn_0096a7b0(Ptr, u32, u32) -> Ptr))
        .common()
        .inputs(&[Input::Of(&SEEDS), Input::Of(&[0, 1, 6]), Input::Of(&[0, 2])])
        .setup(|e, case| {
            stand_ins(e);
            let block = e.mem.alloc(0x20);
            e.mem.set_u16(block + 0xa, case.word(0) as u16);
            e.mem.set_u16(block + 0xc, case.word(0) as u16);
            vec![block, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}
