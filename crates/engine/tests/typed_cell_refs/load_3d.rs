//! `TESObjectREFR::Load3D` (`0056b2d0`) against its translation, on a reference built from a seed:
//! its form flags (`0x20`, `0x800`, `0x8000000`), its base form (none, or one of the types the load
//! asks about: water 0x23, light 0x1e, NPC 0x2a, creature 0x2b, 0x28 and another), its class (every
//! slot a stand-in, or `TESObjectREFR`'s own bodies at 0x100 and 0x1d0, or the actor classes' true
//! body at 0x100), its 3D, primitive, parent cell, loaded data, acquired object, ragdoll and heading
//! (a signalling NaN among them), its lit-water and water-light lists (none to three nodes, now and
//! then a null item, each reference with or without a 3D and a light whose record's owner is of kind
//! 0xd or not), and the game loader's word. The exe's constants the load reads (`01012060`,
//! `01017a40`) are in the world.
//!
//! What stands in: every callee that is not a function of `tesobjectrefr.cpp`, each answering what
//! the seed picked from its list (a word, a fresh object or a node; the floats as `ST0`), or doing
//! what the load relies on (the `NiPointer` constructor and assignment store their object, the
//! vector and colour constructors fill their block, the rotation writes its result). The virtual
//! slots of every object answer a word kept in the object. The form type, the extra data list, the
//! reference's angles and cell, the game loader's flag, `TESObjectREFR`'s false body and the
//! functions of `tesobjectrefr.cpp` the load calls run as themselves.

use super::{float_ret, ret, Draw};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::{self, CELL_REFS};
use std::collections::BTreeMap;

/// Where the virtual slots' stand-ins are registered: `SLOT_FN + slot`.
const SLOT_FN: u32 = 0x00ff_d000;
/// The answers of the callees that stand in, one word each in [`CALLEES`]' order.
const ANSWERS: u32 = 0x0350_0000;

/// Every object of the world: its words filled with a pattern, and the answers of its slots at
/// `+ SLOT_ANSWERS + slot`.
const OBJECT_SIZE: u32 = 0x600;
const SLOT_ANSWERS: u32 = 0x200;
/// An object's answers to the callees that answer for the object they are handed: its light's
/// `NiPointer` (`005725f0`), its light record (`004e8030`) and the record's owner (`004030b0`).
const LIGHT_ANSWER: u32 = 0x5f0;
const RECORD_ANSWER: u32 = 0x5f4;
const OWNER_ANSWER: u32 = 0x5f8;
const PATTERN: u32 = 0x6b6b_6b6b;

/// The slots the load and `InitAnimation` call on their objects.
const SLOTS: [u32; 35] = [
    4, 8, 0xc, 0x10, 0x14, 0x48, 0x58, 0x8c, 0xa4, 0xac, 0xb8, 0xbc, 0xd8, 0x100, 0x130, 0x148,
    0x150, 0x15c, 0x160, 0x178, 0x18c, 0x1a0, 0x1b8, 0x1cc, 0x1d0, 0x1d4, 0x1e4, 0x1e8, 0x218,
    0x21c, 0x22c, 0x388, 0x38c, 0x458, 0x474,
];

/// The globals: the game loader and `TES`, the base forms compared with the reference's, and the
/// exe's two doubles.
const GAME_LOADER_POINTER: u32 = 0x011d_df38;
const TES_POINTER: u32 = 0x011d_ea10;
const BASE_FORM_NOT_CULLED: u32 = 0x011c_a240;
const BASE_FORM_CULLED: [u32; 2] = [0x011c_a220, 0x011c_a250];
const HEALTH_LEFT_ALONE: u32 = 0x0101_2060;
const RANDOM_DIVISOR: u32 = 0x0101_7a40;
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_REGIONS: u32 = 0x764;
const REGION_DATA: u32 = 0x18;
const IMPOSTER_LIST: u32 = 8;
const DATA_TYPE_FN: u32 = SLOT_FN + 0x1000;

/// What a seed picks for a callee's answer.
#[derive(Clone, Copy)]
enum Pick {
    Word(u32),
    /// A fresh object.
    Object,
}

use Pick::{Object, Word};

/// The game update family's functions these tests reach through `typed_call!`: their own tests run
/// them, so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[0x0045_ce40];

/// The answers of a test: false, true, and two words whose low byte decides (`AL`).
const BOOL: &[Pick] = &[Word(0), Word(1), Word(0x100), Word(0xab01)];
/// Mostly true, for the tests the deep branches need.
const MOSTLY: &[Pick] = &[Word(0), Word(1), Word(0x201), Word(0xab01)];
/// Mostly false.
const SELDOM: &[Pick] = &[Word(0), Word(0x100), Word(0), Word(1)];
const NONE: &[Pick] = &[Word(0)];
const AN_OBJECT: &[Pick] = &[Object];
const MAYBE_OBJECT: &[Pick] = &[Word(0), Object, Object];
/// Floats' bits: an ordinary value, one past 1, a negative, a NaN, a denormal, a zero.
const FLOATS: &[Pick] = &[
    Word(0x3f80_0000),
    Word(0x3f80_0001),
    Word(0xbf40_0000),
    Word(0x7fc0_0001),
    Word(0x0000_0001),
    Word(0),
];
/// The object health: the double at `01012060` (0.0) as +0 and -0, against a denormal, a NaN and
/// an ordinary value.
const HEALTHS: &[Pick] = &[
    Word(0),
    Word(0x8000_0000),
    Word(0x0000_0001),
    Word(0x7fc0_0000),
    Word(0x3fc0_0000),
];
/// The random value: both sides of 1000 and its multiples, and the words a signed division would
/// take as negative.
const RANDOMS: &[Pick] = &[
    Word(0),
    Word(999),
    Word(1000),
    Word(1999),
    Word(0xffff_ffff),
    Word(0x8000_0000),
    Word(12_345),
];

/// The callees that answer from [`ANSWERS`]: their address, whether the answer is a float in ST0,
/// and what a seed picks from.
const CALLEES: &[(u32, bool, &[Pick])] = &[
    (0x0045_ce40, false, NONE),         // TES's water step
    (0x0045_43c0, false, AN_OBJECT),    // the cell's Havok world
    (0x0059_bb30, false, MAYBE_OBJECT), // the world's object
    (0x0093_7090, false, NONE),
    (0x0057_c180, false, NONE),                        // CreateLoadedData
    (0x0041_fbe0, false, &[Word(0), Word(0), Object]), // the primitive
    (0x0056_c7f0, false, MAYBE_OBJECT),                // the primitive's node
    (0x004b_9930, false, BOOL),
    (0x0057_0f70, false, NONE),
    (0x0044_1780, false, NONE),
    (0x0044_17c0, false, NONE),
    (0x0040_f6e0, false, NONE),
    (
        0x0057_84b0,
        false,
        &[Word(0), Word(1), Word(0x100), Word(0x2ff)],
    ),
    (0x0047_6ab0, false, NONE),
    (0x0045_2370, false, MOSTLY), // destructible
    (0x0041_b6b0, true, HEALTHS),
    (0x0047_5400, false, AN_OBJECT),
    (0x0047_7780, false, NONE),
    (0x0050_8d70, false, BOOL),
    (0x0047_7560, false, BOOL),
    (0x0042_2c20, false, NONE),
    (0x0047_6f50, false, BOOL),
    (0x0057_a3c0, false, NONE),
    (0x0057_1630, false, AN_OBJECT),    // the model
    (0x00ec_43fb, false, MAYBE_OBJECT), // its cast to the texture swap
    (0x0048_afe0, false, NONE),
    (0x004b_7660, false, NONE),
    (0x008d_4ab0, false, &[Word(0), Word(1), Word(0x1ff)]),
    (0x0044_8a20, false, BOOL),
    (0x0057_7e20, false, NONE),
    (0x0057_8300, false, NONE),
    (0x0048_7f50, false, RANDOMS),
    (0x0057_84f0, false, NONE),
    (0x004b_5b20, false, NONE),
    (0x00ba_9120, false, NONE),
    (0x0044_0460, false, NONE),
    (0x0043_fa80, false, NONE),
    (0x00c6_a040, false, NONE),
    (0x00a5_9c60, false, NONE),
    (0x00c6_bd00, false, NONE),
    (0x00b5_5b80, false, NONE),
    (0x0045_0f90, false, NONE),
    (0x0056_8e50, false, MAYBE_OBJECT), // the door's teleport
    (0x0043_a2b0, false, MAYBE_OBJECT),
    (0x0044_0490, false, NONE),
    (0x0060_56f0, false, NONE),
    (0x00a5_a040, false, NONE),
    (0x008b_0bd0, false, NONE),
    (0x008d_a1a0, false, NONE),
    (0x008d_4b60, false, NONE),
    (0x0045_1530, false, SELDOM), // TES's cell tests
    (0x0049_4710, false, MOSTLY),
    (0x0049_55c0, false, NONE),
    (0x0049_1040, false, &[Word(0), Object, Object]), // the section
    (0x0050_8100, true, FLOATS),
    (0x0098_adb0, false, NONE),
    (0x0049_1180, false, NONE),
    (0x0049_3900, false, NONE),
    (0x0057_22c0, false, SELDOM), // dead
    (0x0048_f7f0, false, AN_OBJECT),
    (0x005f_3780, true, FLOATS),
    (0x004a_0c90, false, NONE),
    (0x00c7_c150, false, NONE),
    (0x00c9_b670, false, NONE),
    (0x0062_c3c0, false, BOOL),
    (0x0057_7330, false, NONE),
    (0x0042_2a40, false, BOOL),
    (0x0056_a4a0, false, NONE),
    (0x0057_6d50, false, NONE),
    (0x006c_0720, false, AN_OBJECT), // the obstacle manager
    (0x006c_0c30, false, NONE),
    (0x00ba_91a0, false, NONE),
    (0x0056_4f00, false, BOOL),
    (0x00ad_8ce0, false, BOOL),
    (0x00ad_8f20, false, NONE),
    (0x0040_77c0, false, SELDOM), // temporary
    (0x0070_ec90, false, AN_OBJECT),
    (0x0049_c680, false, &[Word(0), Word(0x0777)]),
    (0x004e_d8c0, false, NONE),
    (0x0045_0b80, false, AN_OBJECT), // the shadow scene node
    (0x00b5_eed0, false, NONE),
    (0x0048_3710, false, NONE),
    (0x0042_0810, false, SELDOM), // the room's master
    (0x0042_08b0, false, MAYBE_OBJECT),
    (0x0056_9920, false, AN_OBJECT), // the multibound
    (0x0056_99b0, false, AN_OBJECT), // the room
    (0x0045_c650, false, AN_OBJECT),
    (0x0057_c6a0, false, &[Word(0), Word(1), Word(0x100)]),
    (0x0057_c590, false, NONE),
    (0x0045_2440, false, SELDOM),
    (0x0057_bd80, false, &[Word(0), Word(1), Word(0x100)]),
    (0x005b_5e40, false, NONE),
    (0x0052_7080, false, MAYBE_OBJECT), // the face
    (0x0041_f810, false, NONE),         // the lit-water and water-light lists, set by the world
    (0x0041_f7e0, false, NONE),
    (0x0043_7f90, false, NONE),
    (0x0055_d6d0, false, NONE),
];

/// The reference's scale and a creature base form's (`GetScale` reads both), and `TESNPC`'s scale.
const REF_SCALE: u32 = 0x3c;
const BASE_SCALE: u32 = 0x13c;
const NPC_SCALE: u32 = 0x0094_4300;
const BASE_MODEL: u32 = 0xdc;

/// The callees that are the family's members and run as themselves: no double, their drawn answer
/// (kept after [`CALLEES`]' in [`ANSWERS`], drawn right after the callee named second, where the
/// load calls it) decides the reference's scale, its form flag 0x100000 and the extra data 0x92
/// that [`EXTRA_BY_TYPE`] answers.
const MEMBERS: &[(u32, u32, &[Pick])] = &[
    (0x0056_4cd0, 0x0043_fa80, BOOL), // the bound's step: its form flag 0x100000
    (0x0056_7400, 0x0043_a2b0, FLOATS), // the scale: the reference's and its base form's
    (0x0056_59f0, 0x0044_0490, NONE), // InitAnimation
    (0x0056_5050, 0x00ba_91a0, BOOL), // the extra data 0x92's flag 4
    (0x004f_2640, 0x0056_4f00, BOOL),
];
/// The extra data list's lookup by type: the face (type 0x8f) its drawn answer, the extra data 0x92
/// the object kept at the answer word of `00565050`.
const EXTRA_BY_TYPE: u32 = 0x0052_7080;
const EXTRA_92: u32 = 0x92;

/// `InitAnimation`'s callees, which the load reaches through it (it runs as itself): none answers,
/// so an animation is never made here and its own test covers what follows. The first are the
/// `typed_call!`s into other families; they go by address.
const INIT_ANIMATION_TYPED: &[u32] = &[
    0x0043_b230,
    0x0065_3270,
    0x0048_4b90,
    0x0057_2d30,
    0x008c_71b0,
    0x0047_aa40,
    0x0049_5d20,
    0x008c_7aa0,
    0x0045_37b0,
    0x0055_85e0,
    0x0095_0a60,
    0x008b_70d0,
    0x0056_6950,
    0x00a5_c570,
    0x0047_aa60,
    0x0041_8200,
    0x0041_ae10,
    0x008a_1710,
    0x005f_0cc0,
    0x00ec_7ec0,
    0x0040_1000,
];
const INIT_ANIMATION_CALLEES: &[u32] = &[
    0x0057_2e50,
    0x0057_15d0,
    0x00ec_6e30,
    0x008a_1760,
    0x004c_0bf0,
    0x0057_26e0,
    0x0047_a490,
    0x0056_1d90,
    0x0084_a6d0,
    0x0047_aec0,
    0x0043_8170,
    0x0043_81b0,
    0x0047_a520,
    0x0048_fef0,
    0x0047_aab0,
    0x004a_ae70,
    0x0048_f810,
    0x0057_10c0,
    0x0048_ffd0,
    0x0047_fd90,
    0x0071_7e50,
    0x0049_0330,
    0x005f_bdd0,
    0x0040_6d30,
    0x0040_6d50,
    0x0040_ab30,
    0x00ec_623a,
    0x00ec_7750,
    0x0055_d520,
    0x0047_b200,
    0x0087_b360,
    0x0057_1760,
    0x0049_6940,
    0x008a_6970,
    0x0095_0b00,
    0x008a_16d0,
    0x004b_f220,
    0x004c_8c10,
    0x0044_6390,
    0x0044_7330,
    0x0044_7300,
    0x0044_7850,
    0x0060_0700,
];
/// Those that answer a float in `ST0` (0.0).
const INIT_ANIMATION_FLOATS: &[u32] = &[0x0075_9450, 0x0056_8ad0];
/// The `.rdata` and `.data` words `InitAnimation` reads: `-1.0`, `FLT_MAX`, and the pages of the type
/// names, the weapon tables, the idle names, the model loader and the idle manager.
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const FLOAT_MAX: u32 = 0x0102_f510;
const INIT_ANIMATION_PAGES: [u32; 6] = [
    0x0102_f000,
    0x0118_7000,
    0x0118_a000,
    0x0119_7000,
    0x011c_3000,
    0x011c_b000,
];

/// The answer word of a callee in [`CALLEES`] or [`MEMBERS`].
fn answer_at(addr: u32) -> u32 {
    let i = CALLEES
        .iter()
        .map(|&(a, _, _)| a)
        .chain(MEMBERS.iter().map(|&(a, _, _)| a))
        .position(|a| a == addr);
    ANSWERS + 4 * i.expect("a callee of CALLEES or MEMBERS") as u32
}

/// A fresh object: its words the pattern, its vtable the stand-in slots'.
fn object(e: &mut Engine, vtable: u32) -> u32 {
    let o = e.mem.alloc(OBJECT_SIZE);
    for at in (0..OBJECT_SIZE).step_by(4) {
        e.mem.set_u32(o + at, PATTERN);
    }
    e.mem.set_u32(o, vtable);
    o
}

fn answer(e: &mut Engine, object: u32, slot: u32, value: u32) {
    e.mem.set_u32(object + SLOT_ANSWERS + slot, value);
}

/// The stand-ins: the answering callees, the virtual slots, and those that do what the load relies
/// on.
fn load_stand_ins(e: &mut Engine) {
    for &(addr, float, _) in CALLEES {
        let at = answer_at(addr);
        if float {
            e.register_double(addr, move |e, _| float_ret(e.mem.u32(at)));
        } else {
            e.register_double(addr, move |e, _| ret(e.mem.u32(at)));
        }
    }
    for slot in SLOTS {
        e.register_double(SLOT_FN + slot, move |e, a| {
            ret(e.mem.u32(a[0] + SLOT_ANSWERS + slot))
        });
    }
    // `TESObjectREFR::Get3D`: the object's slot 0x1d0 answer, so either class answers alike.
    e.register(0x0043_fcd0, |e, a| {
        ret(e.mem.u32(a[0] + SLOT_ANSWERS + 0x1d0))
    });
    for &addr in INIT_ANIMATION_TYPED.iter().chain(INIT_ANIMATION_CALLEES) {
        e.register_double(addr, |_, _| ret(0));
    }
    for &addr in INIT_ANIMATION_FLOATS {
        e.register_double(addr, |_, _| float_ret(0));
    }
    e.register_double(NPC_SCALE, |e, a| float_ret(e.mem.u32(a[0] + BASE_SCALE)));
    e.register_double(EXTRA_BY_TYPE, |e, a| {
        let member = if a[1] == EXTRA_92 {
            0x0056_5050
        } else {
            EXTRA_BY_TYPE
        };
        ret(e.mem.u32(answer_at(member)))
    });
    e.register(0x0057_25f0, |e, a| ret(e.mem.u32(a[0] + LIGHT_ANSWER)));
    e.register(0x004e_8030, |e, a| ret(e.mem.u32(a[1] + RECORD_ANSWER)));
    e.register(0x0040_30b0, |e, a| ret(e.mem.u32(a[0] + OWNER_ANSWER)));
    // The `NiPointer` constructor and assignment store their object; the release marks the slot.
    for addr in [0x0063_3c90, 0x0066_b0d0] {
        e.register(addr, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
    }
    e.register(0x0045_cec0, |e, a| {
        let held = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], held ^ 0x00f0_0000);
        Ret::default()
    });
    // `NiUpdateData`'s constructor: its three words.
    e.register(0x0043_d410, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, a[1 + i as usize]);
        }
        ret(a[0])
    });
    // The primitive's colour and the sound handle and its sound: words into their block.
    e.register(0x0041_3f90, |e, a| {
        for i in 0..4 {
            e.mem.set_u32(a[1] + 4 * i, 0x3f00_0000 + a[0] % 0x100 + i);
        }
        ret(a[1])
    });
    e.register(0x0041_a250, |e, a| {
        for i in 0..3 {
            e.mem.set_u32(a[0] + 4 * i, 0x5a00 + i);
        }
        ret(a[0])
    });
    e.register(0x0041_8890, |e, a| {
        e.mem.set_u32(a[1] + 4, a[0]);
        ret(a[1])
    });
    // The door cell's extra data lookup (`00410220`, under `SetLowestProcessToMiddleLow`, which
    // runs as itself): an entry of the pattern, whose count it raises.
    e.register(0x0041_0220, |e, _| ret(object(e, 0)));
    // The rotation built for the reference (`0056fa00`): its block, a word in it.
    e.register(0x0056_fa00, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        ret(a[1])
    });
    // The point operations: `out = this - other`'s words as `this ^ other`, `this += other` as
    // `this ^= other`.
    e.register(0x0043_9ef0, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[0] + 4 * i) ^ a[2].rotate_left(i);
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        ret(a[1])
    });
    e.register(0x0063_c8a0, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[0] + 4 * i) ^ e.mem.u32(a[1] + 4 * i);
            e.mem.set_u32(a[0] + 4 * i, word);
        }
        ret(a[0])
    });
    // The matrix times the vector: three words from the vector's, into `out`.
    e.register(0x004b_4500, |e, a| {
        for i in 0..3 {
            let word = e.mem.u32(a[2] + 4 * (2 - i)) ^ 0x0010_0000;
            e.mem.set_u32(a[1] + 4 * i, word);
        }
        ret(a[1])
    });
    // The log line's format: the name and the ID into the buffer.
    e.register(0x0040_6d00, |e, a| {
        e.mem.set_u32(a[0], a[3]);
        e.mem.set_u32(a[0] + 4, a[4]);
        ret(8)
    });
}

/// A vtable of the stand-in slots, with these slots holding the exe's bodies.
fn vtable(e: &mut Engine, own: &[(u32, u32)]) -> u32 {
    let vt = e.mem.alloc(0x400);
    for slot in SLOTS {
        e.mem.set_u32(vt + slot, SLOT_FN + slot);
    }
    for &(slot, body) in own {
        e.mem.set_u32(vt + slot, body);
    }
    vt
}

/// A node: its `IsNode` answers itself or 0, its `IsFadeNode` the seed's.
fn node(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let n = object(e, vt);
    answer(e, n, 0xc, if d.next(5) == 0 { 0 } else { n });
    answer(e, n, 0x10, if d.next(3) == 0 { 0 } else { n });
    n
}

/// A light: a `NiPointer` holding a node, a null one, or none.
fn light(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    match d.next(4) {
        0 => 0,
        1 => {
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, 0);
            slot
        }
        _ => {
            let slot = e.mem.alloc(4);
            let n = node(e, d, vt);
            e.mem.set_u32(slot, n);
            slot
        }
    }
}

/// A light record: its owner (none, kind 0xd or 0xc at +0x68) and its list of two properties, of
/// kinds 2 and 3, the second the one `GetProperty(3)` finds.
fn light_record(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let record = object(e, vt);
    let owner = match d.next(4) {
        0 => 0,
        1 => {
            let o = object(e, vt);
            e.mem.set_u32(o + 0x68, 0xc);
            o
        }
        _ => {
            let o = object(e, vt);
            e.mem.set_u32(o + 0x68, 0xd);
            o
        }
    };
    e.mem.set_u32(record + OWNER_ANSWER, owner);
    let mut next = 0;
    for kind in [3, 2] {
        let property = object(e, vt);
        answer(e, property, 0x8c, kind);
        let list_node = e.mem.alloc(0xc);
        e.mem.set_u32(list_node, next);
        e.mem.set_u32(list_node + 8, property);
        next = list_node;
    }
    e.mem.set_u32(record + 0x24, next);
    record
}

/// A list of none to three nodes of light or water references (a null item now and then), each
/// with a 3D or none, a light and a light record.
fn reference_list(e: &mut Engine, d: &mut Draw, vt: u32) -> u32 {
    let mut head = 0;
    for _ in 0..d.next(4) {
        let item = if d.next(8) == 0 {
            0
        } else {
            let r = object(e, vt);
            let n = node(e, d, vt);
            answer(e, r, 0x1d0, if d.next(4) == 0 { 0 } else { n });
            let l = light(e, d, vt);
            e.mem.set_u32(r + LIGHT_ANSWER, l);
            let record = light_record(e, d, vt);
            e.mem.set_u32(r + RECORD_ANSWER, record);
            r
        };
        let list_node = e.mem.alloc(8);
        e.mem.set_u32(list_node, item);
        e.mem.set_u32(list_node + 4, head);
        head = list_node;
    }
    head
}

/// The world of a seed: its reference.
fn load_world(e: &mut Engine, seed: u32) -> u32 {
    let mut d = Draw(seed.wrapping_mul(0x9e37_79b9) ^ 0x3d1a);
    e.map(ANSWERS, 0x1000);
    for page in [
        0x011c_a000,
        0x011d_d000,
        0x011d_e000,
        0x0101_2000,
        0x0101_7000,
    ] {
        e.map(page, 0x1000);
    }
    for page in INIT_ANIMATION_PAGES {
        e.map(page, 0x1000);
    }
    e.set_global(MINUS_ONE_FLOAT, -1.0f32);
    e.set_global(FLOAT_MAX, f32::MAX);
    load_stand_ins(e);
    let vt = vtable(e, &[]);
    let members = |after| MEMBERS.iter().filter(move |m| m.1 == after);
    let picks = CALLEES.iter().flat_map(|&(addr, _, picks)| {
        std::iter::once((addr, picks))
            .chain(members(addr).map(|&(member, _, picks)| (member, picks)))
    });
    for (addr, picks) in picks {
        let value = match picks[d.next(picks.len() as u32) as usize] {
            Word(w) => w,
            Object => object(e, vt),
        };
        e.mem.set_u32(answer_at(addr), value);
    }
    e.set_global(HEALTH_LEFT_ALONE, 0.0f64);
    e.set_global(RANDOM_DIVISOR, 100.0f64);
    let loader = e.mem.alloc(0x250);
    e.mem
        .set_u32(loader + 0x244, [0, 2, 1, 6, 0][d.next(5) as usize]);
    e.set_global(GAME_LOADER_POINTER, loader);
    let tes = object(e, vt);
    e.set_global(TES_POINTER, tes);

    // The reference's class: stand-in slots, `TESObjectREFR`'s own, or an actor's.
    let class = match d.next(3) {
        0 => vt,
        1 => vtable(e, &[(0x100, 0x0047_c850), (0x1d0, 0x0043_fcd0)]),
        _ => vtable(e, &[(0x100, 0x008d_0360), (0x1d0, 0x0043_fcd0)]),
    };
    let r = object(e, class);
    // `GetScale` reads the reference's scale (+0x3c) and its base form's.
    let scale = e.mem.u32(answer_at(0x0056_7400));
    e.mem.set_u32(r + REF_SCALE, scale);
    let flags = match d.next(12) {
        0 => 0x800,
        1 => 0x20,
        n => 0x0400 | if n % 2 == 0 { 0x0800_0000 } else { 0 },
    };
    let bound = e.mem.u32(answer_at(0x0056_4cd0)) & 0xff != 0;
    e.mem
        .set_u32(r + 8, flags | if bound { 0x0010_0000 } else { 0 });
    e.mem.set_u32(r + 0xc, 0x0012_3400 + seed);
    // The extra data 0x92: none, or one whose flag 4 (its word at +0xc) the drawn answer sets.
    let shader_37 = e.mem.u32(answer_at(0x0056_5050));
    let extra_92 = if shader_37 == 0 {
        0
    } else {
        let x = object(e, vt);
        e.mem
            .set_u32(x + 0xc, PATTERN | if shader_37 & 0xff != 0 { 4 } else { 0 });
        x
    };
    e.mem.set_u32(answer_at(0x0056_5050), extra_92);
    let base = if d.next(10) == 0 {
        0
    } else {
        let b = object(e, vt);
        let kind = [0x23, 0x1e, 0x2a, 0x2b, 0x28, 0x15, 0x23, 0x1e, 0x2a][d.next(9) as usize];
        e.mem.set_u8(b + 4, kind);
        let loaded = if d.next(4) == 0 {
            0
        } else {
            node(e, &mut d, vt)
        };
        answer(e, b, 0x178, loaded);
        answer(e, b, 0xac, [0, 1, 0x100][d.next(3) as usize]);
        // The creature's scale (+0x13c), which the NPC scale's stand-in answers too.
        e.mem.set_u32(b + BASE_SCALE, scale);
        // An NPC's model (`TESModel`, +0xdc), whose path `BuildKFFileList` asks its slot 0x14 for.
        e.mem.set_u32(b + BASE_MODEL, vt);
        b
    };
    e.mem.set_u32(r + 0x20, base);
    for (global, on) in [
        (BASE_FORM_NOT_CULLED, d.next(3) == 0),
        (BASE_FORM_CULLED[0], d.next(5) == 0),
        (BASE_FORM_CULLED[1], d.next(5) == 0),
    ] {
        e.set_global(global, if on { base } else { tes });
    }
    // Its 3D, the primitive's node and the loaded data.
    let model = if d.next(2) == 0 {
        0
    } else {
        node(e, &mut d, vt)
    };
    answer(e, r, 0x1d0, model);
    let primitive_node = node(e, &mut d, vt);
    e.mem.set_u32(
        answer_at(0x0056_c7f0),
        [0, primitive_node, primitive_node][d.next(3) as usize],
    );
    // A water reference whose 3D the load starts without (`00822510`) has its root's slot 0xbc
    // called with no test (`0056c66c`) unless `00452440` holds: the load gives it one.
    let water_without_3d = base != 0 && e.mem.u8(base + 4) == 0x23 && model == 0;
    if water_without_3d && e.mem.u32(answer_at(0x0045_2440)) & 0xff == 0 {
        let loaded = node(e, &mut d, vt);
        answer(e, base, 0x178, loaded);
        e.mem.set_u32(answer_at(0x0056_c7f0), primitive_node);
    }
    let loaded_data = if d.next(4) == 0 { 0 } else { e.mem.alloc(0x20) };
    e.mem.set_u32(r + 0x64, loaded_data);
    // The heading among its angles: an ordinary one or a signalling NaN.
    e.mem.set_u32(
        r + 0x2c,
        [0x3fa0_0000, 0x7f80_0001, 0xc0a0_0000][d.next(3) as usize],
    );
    // The cell, the actor's acquired object and the ragdoll.
    let cell = if d.next(4) == 0 { 0 } else { object(e, vt) };
    e.mem.set_u32(r + 0x40, cell);
    let acquired = match d.next(3) {
        0 => 0,
        n => {
            let o = object(e, vt);
            e.mem.set_u32(o + 0x28, if n == 1 { 0 } else { o });
            o
        }
    };
    e.mem.set_u32(r + 0x68, acquired);
    // By bit 1 of the seed, apart from the other draws: the seeds that reach the knock-down (3 and
    // 181) have it and lack it.
    let ragdoll = if seed & 2 == 0 { 0 } else { object(e, vt) };
    e.mem.set_u32(r + 0xac, ragdoll);
    // Its slots' answers.
    answer(e, r, 0x100, [0, 1, 0x100, 1][d.next(4) as usize]);
    for slot in [0x1d4, 0x15c, 0xb8] {
        answer(e, r, slot, [0, 1, 0x100, 0xab01][d.next(4) as usize]);
    }
    // Mostly true, so the knock-down has seeds with and without a ragdoll.
    answer(e, r, 0x38c, [0, 1, 0x201, 0xab01][d.next(4) as usize]);
    answer(e, r, 0x22c, [0, 1, 0x201, 1][d.next(4) as usize]);
    answer(e, r, 0x150, [0x5a, 0x1ff][d.next(2) as usize]);
    let package = if d.next(3) == 0 { 0 } else { object(e, vt) };
    answer(e, r, 0x1b8, package);
    let animation = if d.next(4) == 0 { 0 } else { object(e, vt) };
    answer(e, r, 0x1e4, animation);
    answer(e, r, 0x130, 0x0600_0000 + seed);
    // Its light, its light record and the two lists.
    let l = light(e, &mut d, vt);
    e.mem.set_u32(r + LIGHT_ANSWER, l);
    let record = light_record(e, &mut d, vt);
    e.mem.set_u32(r + RECORD_ANSWER, record);
    let lit = reference_list(e, &mut d, vt);
    e.mem.set_u32(answer_at(0x0041_f810), lit);
    let water = reference_list(e, &mut d, vt);
    e.mem.set_u32(answer_at(0x0041_f7e0), water);
    const REGION_LIST_SIZE: u32 = 12;
    let player = e.mem.alloc(PLAYER_REGIONS + REGION_LIST_SIZE);
    let regions = player + PLAYER_REGIONS;
    let region = e.mem.alloc(REGION_DATA + 4);
    let data_node = e.mem.alloc(8);
    const NODE_SIZE: u32 = 8;
    let data = e.mem.alloc(IMPOSTER_LIST + NODE_SIZE);
    let form_node = data + IMPOSTER_LIST;
    let data_vtable = e.mem.alloc(0x14);
    e.mem.set_u32(data_vtable + 0x10, DATA_TYPE_FN);
    e.register(DATA_TYPE_FN, |_, _| ret(8));
    e.mem.set_u32(data, data_vtable);
    e.mem.set_u32(
        form_node,
        if e.mem.u32(answer_at(0x004f_2640)) & 0xff != 0 {
            r
        } else {
            tes
        },
    );
    e.mem.set_u32(data_node, data);
    e.mem.set_u32(region + REGION_DATA, data_node);
    e.mem.set_u32(regions + 4, region);
    e.set_global(PLAYER, player);
    r
}

const LOAD_SEEDS: std::ops::Range<u32> = 0..512;

/// The functions the load reaches by `typed_call!` that run in other tests: they stand in here.
const BY_ADDRESS: &[u32] = &[
    0x0041_0220,
    0x0042_ce10,
    0x0041_fbe0,
    0x0041_3f90,
    0x0041_b6b0,
    0x0042_2c20,
    0x0041_8890,
    0x0041_a250,
    0x0041_f810,
    0x0041_f7e0,
    0x0042_0810,
    0x0042_08b0,
    0x0042_2a40,
    0x0043_0830,
    0x0043_fcd0,
    0x0040_f6e0,
    0x0045_cec0,
    0x0048_3710,
    0x0049_c680,
    0x004b_4500,
    0x0040_77c0,
    0x0043_d410,
    0x0045_1530,
    0x0045_43c0,
    0x004b_9930,
    0x0057_25f0,
    0x0045_0f90,
    0x0056_c7f0,
    0x0066_b0d0,
    0x0082_2510,
    0x00a5_9c60,
    0x00a5_a040,
    0x0044_0460,
    0x0044_0490,
    0x005f_3780,
    0x0063_3c90,
    0x0043_9ef0,
    0x0063_c8a0,
    0x006c_0720,
    0x006c_0c30,
    0x0045_0b80,
    0x0070_ec90,
    0x0040_30b0,
    0x008d_6f30,
    0x00b5_eed0,
    0x0047_c850,
];

/// `TESObjectREFR::Load3D` against its translation, over the seeds' worlds and `flag` 0, 1 and a
/// word whose low byte is 0.
#[test]
fn tes_object_refr_load_3d() {
    let seeds: Vec<u32> = LOAD_SEEDS.collect();
    Diff::new(entry!(0x0056_b2d0, cell_refs::load_3d::load_3d(u32, u8) -> u32))
        .family(&CELL_REFS)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x004f_2640, 0x004f_24e0])
        .goes_by_address(BY_ADDRESS)
        .goes_by_address(INIT_ANIMATION_TYPED)
        .inputs(&[
            Input::Of(Box::leak(seeds.into_boxed_slice())),
            Input::Of(&[0, 1, 0x100]),
        ])
        .max_cases(LOAD_SEEDS.len() * 3)
        .setup(|e, case| vec![load_world(e, case.word(0)), case.word(1)])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The calls of one load on the translation, with its words.
fn load_log(seed: u32, flag: u32) -> (Engine, u32, Vec<(u32, Vec<u32>)>) {
    let mut e = Engine::new_untyped_for_test();
    let r = load_world(&mut e, seed);
    e.call_log = Some(Vec::new());
    e.call(0x0056_b2d0, &args![r, flag]);
    let log = e.call_log.take().unwrap_or_default();
    (e, r, log)
}

/// The branches and loops [`the_load_seeds_reach_every_branch`] asks the seeds to reach, each with
/// the call that shows it (or a count, for a loop).
const LOAD_BRANCHES: &[&str] = &[
    "form flag 0x800",
    "form flag 0x20",
    "water's world object flagged",
    "water without a cell",
    "the 3D kept: no primitive",
    "no base form",
    "the primitive's node",
    "the primitive's colour",
    "the primitive culled",
    "the base form's 3D",
    "flag 0: the 3D set",
    "flag: the queued set with a node",
    "flag: the queued set without a node",
    "addon nodes, not the player's",
    "addon nodes, the player's",
    "form flag 0x8000000's node step",
    "a health that is not the double",
    "a health equal to the double",
    "saved Havok dropped",
    "the destruction step",
    "the texture swap",
    "the base form's node step",
    "a loaded 3D that is null",
    "a creature",
    "the addon value",
    "the addon value of a word past 2^31",
    "type 0x28",
    "the bound",
    "a fade node",
    "no node for the fade test",
    "culled by its base form",
    "the door's cell",
    "an NPC's package",
    "an NPC without a package",
    "an acquired object",
    "an acquired object that is in use",
    "the animation played under a game load",
    "the animation's section time",
    "knocked down with a ragdoll",
    "knocked down without a ragdoll",
    "a dead actor left alone",
    "the nav mesh obstacle",
    "shader flag 0x32",
    "shader flag 0x37",
    "shader flag 0x22, test true",
    "shader flag 0x22, test false",
    "the light's sound",
    "lit-water loop of two or more",
    "lit-water loop ended by a null item",
    "a lit-water light added to the set",
    "a lit-water light already in the set",
    "a lit-water light with an owner not of kind 0xd",
    "a lit-water reference without a 3D",
    "water-light loop of two or more",
    "a water light taken off",
    "a water light without a NiPointer",
    "the room joined",
    "the room has the multibound",
    "the room's master itself",
    "the missing multibound logged",
    "the multibound data found",
    "the face",
];

/// The seeds' worlds reach every branch and loop the load has, checked on the translation (the Diff
/// runs the same seeds and flags).
#[test]
fn the_load_seeds_reach_every_branch() {
    let mut reached = BTreeMap::<&str, u32>::new();
    for seed in LOAD_SEEDS {
        for flag in [0u32, 1, 0x100] {
            let (e, r, log) = load_log(seed, flag);
            let calls = |addr: u32| log.iter().filter(|(a, _)| *a == addr).count();
            let words = |addr: u32| -> Vec<Vec<u32>> {
                log.iter()
                    .filter(|(a, _)| *a == addr)
                    .map(|(_, w)| w.clone())
                    .collect()
            };
            let mut hit = |name: &'static str, on: bool| {
                if on {
                    *reached.entry(name).or_default() += 1;
                }
            };
            let flags = e.mem.u32(r + 8);
            hit(
                "form flag 0x800",
                flags & 0x800 != 0 && calls(0x0057_c180) == 0,
            );
            hit(
                "form flag 0x20",
                flags & 0x20 != 0 && calls(0x0057_c180) == 0,
            );
            if calls(0x0057_c180) == 0 {
                continue;
            }
            let base = e.mem.u32(r + 0x20);
            hit("water's world object flagged", calls(0x0093_7090) == 1);
            hit(
                "water without a cell",
                calls(0x0045_ce40) == 1 && calls(0x0045_43c0) == 0,
            );
            let body = calls(0x0057_1630) == 1;
            hit("the 3D kept: no primitive", !body && base != 0);
            hit("no base form", base == 0);
            hit("the primitive's node", calls(0x0056_c7f0) == 1);
            hit("the primitive's colour", calls(0x0041_3f90) == 1);
            hit(
                "the primitive culled",
                calls(0x0056_c7f0) == 1 && calls(0x0045_0f90) >= 1,
            );
            hit("the base form's 3D", calls(SLOT_FN + 0x178) == 1);
            hit("flag 0: the 3D set", calls(0x0057_0f70) == 1);
            hit(
                "flag: the queued set with a node",
                calls(0x0044_1780) == 1 && calls(0x0040_f6e0) == 1,
            );
            hit(
                "flag: the queued set without a node",
                calls(0x0044_1780) == 1 && calls(0x0040_f6e0) == 0,
            );
            hit("addon nodes, not the player's", calls(0x0057_7e20) == 1);
            hit("addon nodes, the player's", calls(0x0057_8300) == 1);
            hit("form flag 0x8000000's node step", calls(0x0047_6ab0) == 1);
            hit(
                "a health that is not the double",
                calls(0x0041_b6b0) == 1 && calls(0x0047_7780) == 1,
            );
            hit(
                "a health equal to the double",
                calls(0x0041_b6b0) == 1 && calls(0x0047_7780) == 0,
            );
            hit("saved Havok dropped", calls(0x0042_2c20) == 1);
            hit("the destruction step", calls(0x0057_a3c0) == 1);
            hit("the texture swap", calls(0x0048_afe0) == 1);
            hit("the base form's node step", calls(0x004b_7660) == 1);
            hit("a loaded 3D that is null", body && calls(0x0056_fa00) == 0);
            hit("a creature", calls(0x008d_4b60) == 1);
            let values = words(0x0057_84f0);
            hit("the addon value", !values.is_empty());
            let random = e.mem.u32(answer_at(0x0048_7f50));
            hit(
                "the addon value of a word past 2^31",
                !values.is_empty() && random >= 0x8000_0000,
            );
            hit("type 0x28", calls(0x004b_5b20) == 1);
            hit("the bound", calls(0x0043_9ef0) == 1);
            hit("a fade node", calls(0x0056_c7d0) == 1);
            hit(
                "no node for the fade test",
                calls(0x0056_fa00) == 1 && calls(SLOT_FN + 0x10) == 0,
            );
            hit(
                "culled by its base form",
                calls(0x0056_fa00) == 1 && calls(0x0045_0f90) >= 1 && calls(0x0056_c7f0) == 0,
            );
            hit("the door's cell", calls(0x0055_1480) == 1);
            hit("an NPC's package", calls(SLOT_FN + 0xd8) == 1);
            hit(
                "an NPC without a package",
                calls(0x0060_56f0) == 1 && calls(SLOT_FN + 0xd8) == 0,
            );
            hit("an acquired object", calls(0x008d_a1a0) == 1);
            hit(
                "an acquired object that is in use",
                calls(0x008b_0bd0) == 1 && e.mem.u32(r + 0x68) != 0 && calls(0x008d_a1a0) == 0,
            );
            let loading = e.mem.u32(e.global::<u32>(GAME_LOADER_POINTER) + 0x244) & 2 != 0;
            hit(
                "the animation played under a game load",
                loading && calls(0x0049_4710) == 1 && calls(0x0049_55c0) == 0,
            );
            hit("the animation's section time", calls(0x0098_adb0) == 1);
            hit(
                "knocked down with a ragdoll",
                calls(0x00c9_b670) == 1 && calls(0x00c7_c150) == 1,
            );
            hit(
                "knocked down without a ragdoll",
                calls(0x00c9_b670) == 1 && calls(0x00c7_c150) == 0,
            );
            hit(
                "a dead actor left alone",
                calls(0x0057_22c0) == 1 && calls(0x0048_f7f0) == 0,
            );
            hit("the nav mesh obstacle", calls(0x006c_0c30) == 1);
            let flag_words: Vec<u32> = words(0x00ba_91a0).iter().map(|w| w[1]).collect();
            hit("shader flag 0x32", flag_words.contains(&0x32));
            hit("shader flag 0x37", flag_words.contains(&0x37));
            let shader_22 = words(0x004f_24e0);
            hit(
                "shader flag 0x22, test true",
                shader_22.first().is_some_and(|w| w[1] == 1),
            );
            hit(
                "shader flag 0x22, test false",
                shader_22.first().is_some_and(|w| w[1] == 0),
            );
            hit("the light's sound", calls(0x00ad_8f20) == 1);
            let kind = if base == 0 { 0 } else { e.mem.u8(base + 4) };
            // The loops: their steps (`00726070`) and lights taken off (`00b5eed0`) per list.
            let steps = calls(0x0072_6070);
            let taken = calls(0x00b5_eed0);
            let lit_loop = kind == 0x1e && calls(0x0041_f810) == 1;
            let water_loop = kind == 0x23 && calls(0x0041_f7e0) == 1;
            hit("lit-water loop of two or more", lit_loop && steps >= 2);
            hit(
                "lit-water loop ended by a null item",
                lit_loop && list_ends_with_null(&e, e.mem.u32(answer_at(0x0041_f810)), steps),
            );
            hit(
                "a lit-water light added to the set",
                lit_loop && calls(0x004e_d8c0) >= 1,
            );
            hit(
                "a lit-water light already in the set",
                lit_loop && calls(0x0049_c680) > calls(0x004e_d8c0),
            );
            hit(
                "a lit-water light with an owner not of kind 0xd",
                lit_loop && calls(0x0040_30b0) > calls(0x00a5_9d30),
            );
            hit(
                "a lit-water reference without a 3D",
                lit_loop && steps > calls(0x004e_8030),
            );
            hit("water-light loop of two or more", water_loop && steps >= 2);
            hit("a water light taken off", water_loop && taken >= 1);
            hit(
                "a water light without a NiPointer",
                water_loop && calls(0x0057_25f0) > calls(0x004e_8030),
            );
            hit("the room joined", calls(0x0057_c590) == 1);
            hit(
                "the room has the multibound",
                calls(0x0057_c6a0) == 1 && calls(0x0057_c590) == 0,
            );
            hit(
                "the room's master itself",
                calls(0x0042_0810) == 1 && calls(0x0042_08b0) == 0,
            );
            hit("the missing multibound logged", calls(0x005b_5e40) == 1);
            hit(
                "the multibound data found",
                calls(0x0057_bd80) == 1 && calls(0x005b_5e40) == 0,
            );
            hit("the face", calls(0x0043_7f90) == 1);
        }
    }
    let missing: Vec<&&str> = LOAD_BRANCHES
        .iter()
        .filter(|name| !reached.contains_key(**name))
        .collect();
    assert!(missing.is_empty(), "no seed reaches {missing:?}");
}

/// Whether the list ends with a null item among the first `steps + 1` nodes.
fn list_ends_with_null(e: &Engine, head: u32, steps: usize) -> bool {
    let mut node = head;
    for _ in 0..=steps {
        if node == 0 {
            return false;
        }
        if e.mem.u32(node) == 0 {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}

/// The time the load hands the addon nodes (`005784f0`) is the random value's last three digits
/// over 100 stored to a float: each of the 1000 such quotients is the same float at 24 and 53 bits,
/// so the two precisions can't be told apart here; this pins the values both give.
#[test]
fn the_addon_value_is_the_last_three_digits_over_100() {
    for (random, bits) in [
        (0u32, 0u32),
        (999, 9.99f32.to_bits()),
        (1000, 0),
        (1999, 9.99f32.to_bits()),
        (0xffff_ffff, 2.95f32.to_bits()),
        (0x8000_0000, 6.48f32.to_bits()),
    ] {
        let (_, _, log) = (0..0x1000)
            .map(|seed| load_log(seed, 0))
            .find(|(e, _, log)| {
                e.mem.u32(answer_at(0x0048_7f50)) == random
                    && log.iter().any(|(a, _)| *a == 0x0057_84f0)
            })
            .expect("a seed with this random value");
        let values: Vec<u32> = log
            .iter()
            .filter(|(a, _)| *a == 0x0057_84f0)
            .map(|(_, w)| w[1])
            .collect();
        assert_eq!(values, vec![bits], "random {random:#x}");
    }
}
