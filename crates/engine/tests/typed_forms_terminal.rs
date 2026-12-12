//! The differential test of `BGSTerminal`'s unit (`engine_typed::forms::terminal`) against its
//! translation (`bgsterminal.rs`).
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the file, the form map lookup, the
//! compile index, flag 8, `SetTemporary`, the record writer), the condition list's constructor and
//! destructor, the allocator and `__RTDynamicCast` (over RTTI records the world builds), `memcpy`,
//! `memcmp`, `memset`, the leaves, the extra data list's terminal state, lock override, ownership
//! and script locals over a real list, the reference's owner and level, the settings, the karma
//! alignment and the interface's queue. The forms are blocks of `0x6b` with the fields each test
//! sets and a vtable per class.
//!
//! What stands in: the memory manager (failing on the call a case names), the interlocked imports,
//! the strings, the lists' append, removal and count, the file's chunk calls (a script of chunks
//! per case), the components' loads, saves, copies and compares, the script's and the conditions'
//! own functions, the warnings and their count, the furniture tests, the player's calls, the
//! message, the sound, the entry point and `Script::Run`, and the vtable slots (each answering a
//! word the case sets).

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf::LEAVES;
use engine_typed::ai::AI;
use engine_typed::ai_queries::AI_QUERIES;
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::facegen::FACEGEN;
use engine_typed::forms::{terminal, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::interface::INTERFACE;
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use rtti_records::Rtti;

/// Where the stand-ins find their answers and keep what they were handed.
const CONTROL: u32 = 0x0350_0000;
/// Answer words, by index.
const A_CHUNK_INDEX: u32 = 0;
const A_ENDS_BY_NEXT: u32 = 1;
const A_NEW_COUNT: u32 = 2;
const A_NEW_FAILS_AT: u32 = 3;
const A_WARNING_TURN: u32 = 4;
const A_DIFFERS: u32 = 5;
const A_OPEN_STATE: u32 = 6;
const A_ACCESS: u32 = 7;
const A_FURNITURE_OBJECT: u32 = 8;
const A_IS_FURNITURE: u32 = 9;
const A_FREE_MARKER: u32 = 10;
const A_IS_AN_OWNER: u32 = 11;
const A_KARMA: u32 = 12;
const A_PLAYER_LEVEL: u32 = 13;
const A_ENTRY_POINT: u32 = 14;
const A_IS_ACTOR: u32 = 15;
/// The warning counts the stand-in answers in turn.
const WARNINGS: u32 = CONTROL + 0x80;
/// The chunk script (type and size by turn, ending with a 0 type).
const SCRIPT: u32 = CONTROL + 0x100;
/// The vtables, one per class (`VTABLES + 0x200 * class`, the locator in the word before).
const VTABLES: u32 = CONTROL + 0x1004;
/// The form map, its vtable (hash, key test) and its 8 buckets.
const MAP: u32 = CONTROL + 0x2000;
const MAP_VTABLE: u32 = CONTROL + 0x2100;
const MAP_TABLE: u32 = CONTROL + 0x2200;
const RTTI_AREA: u32 = 0x0351_0000;

/// Stand-in function addresses: the vtable slot at `s` holds `VT_FN + s`.
const VT_FN: u32 = 0x00ff_4000;
const MAP_FN: u32 = 0x00ff_5000;
const EXTRA_VT_FN: u32 = 0x00ff_6000;

/// The classes the RTTI records give.
const PLAIN: u32 = 0;
const TERMINAL: u32 = 1;
const NOTE: u32 = 2;

// The exe's globals.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const UNHACKABLE_MIN_SKILL: u32 = 0x0101_6970;
const MESSAGE_FLOAT: u32 = 0x0101_62c0;
const EMPTY_TEXT: u32 = 0x0101_1584;
const VTABLE_EXTRA_TERMINAL_STATE: u32 = 0x0101_5190;
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_MAP: u32 = 0x011c_54c0;
const TERM_ENTRY: u32 = 0x0118_7000 + 0x17 * 12;
const PLAYER: u32 = 0x011d_ea3c;
const INTERFACE_MANAGER: u32 = 0x011d_8a80;
const MANAGER_MODE: u32 = 0x4bc;
const IN_USE_TEXT: u32 = 0x011d_4810;
/// The settings: `fHackLevelMult`, the five minimum skills, the karma reward and the four karma
/// thresholds (their values at +4).
const HACK_LEVEL_MULT: u32 = 0x011c_83c4;
const HACKING_MIN_SKILL: [u32; 5] = [
    0x011d_961c,
    0x011d_9660,
    0x011d_9684,
    0x011d_95d4,
    0x011d_9640,
];
const KARMA_SETTING: u32 = 0x011c_de20;
const KARMA_THRESHOLDS: [(u32, f32); 4] = [
    (0x011c_5144, -250.0),
    (0x011c_4f64, -750.0),
    (0x011c_4e54, 250.0),
    (0x011c_5090, 750.0),
];

// The type descriptors the casts name.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_NOTE: u32 = 0x0118_640c;
const TYPE_TERMINAL: u32 = 0x0118_9ebc;

const SIG_ANAM: u32 = 0x4d41_4e41;
const SIG_CTDA: u32 = 0x4144_5443;
const SIG_DESC: u32 = 0x4353_4544;
const SIG_DEST: u32 = 0x5453_4544;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_INAM: u32 = 0x4d41_4e49;
const SIG_ITXT: u32 = 0x5458_5449;
const SIG_MODL: u32 = 0x4c44_4f4d;
const SIG_MODS: u32 = 0x5344_4f4d;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_PNAM: u32 = 0x4d41_4e50;
const SIG_RNAM: u32 = 0x4d41_4e52;
const SIG_SCDA: u32 = 0x4144_4353;
const SIG_SCHR: u32 = 0x5248_4353;
const SIG_SCRI: u32 = 0x4952_4353;
const SIG_SCRO: u32 = 0x4f52_4353;
const SIG_SCRV: u32 = 0x5652_4353;
const SIG_SCVR: u32 = 0x5256_4353;
const SIG_SLSD: u32 = 0x4453_4c53;
const SIG_SNAM: u32 = 0x4d41_4e53;
const SIG_TNAM: u32 = 0x4d41_4e54;
const SIG_OTHER: u32 = 0x5858_5858;

// A file's current chunk size and its big-endian byte.
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;

// The terminal's fields.
const FLAGS_WORD: u32 = 0x8;
const FORM_ID: u32 = 0xc;
const FILE_LIST: u32 = 0x10;
const OPEN_CLOSE: u32 = 0x70;
const SOUND: u32 = 0x74;
const MENU_ITEMS: u32 = 0x98;
const PASSWORD: u32 = 0xa0;
const DIFFICULTY: u32 = 0xa4;
const FLAGS: u32 = 0xa5;
const SIZE: u32 = 0xa8;
// A menu item's: the result text, script and conditions, the display note, submenu and flags.
const ITEM_SIZE: u32 = 0x78;
const DISPLAY_NOTE: u32 = 0x6c;
const SUBMENU: u32 = 0x70;
const ITEM_FLAGS: u32 = 0x74;
// A reference's extra data list (+0x44), and the extra data types the unit reads.
const REFERENCE_SIZE: u32 = 0x70;
const EXTRA_LIST: u32 = 0x44;
const KIND_TERMINAL_STATE: u32 = 0x50;
const KIND_OWNERSHIP: u32 = 0x21;

// The ids the map holds: two notes and a terminal; one id it does not hold.
const ID_NOTE: u32 = 0x0000_1a01;
const ID_NOTE_2: u32 = 0x0000_1a02;
const ID_TERMINAL: u32 = 0x0000_1a03;
const ID_MISSING: u32 = 0x0000_1a04;

struct Draw(u32);

impl Draw {
    fn next(&mut self, n: u32) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (self.0 >> 16) % n
    }
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn ret_st0(st0: f64) -> Ret {
    Ret {
        st0,
        ..Ret::default()
    }
}

fn none(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn answer(e: &Engine, k: u32) -> u32 {
    e.mem.u32(CONTROL + 4 * k)
}

fn set_answer(e: &mut Engine, k: u32, value: u32) {
    e.mem.set_u32(CONTROL + 4 * k, value);
}

/// `n` bytes of `0x6b`.
fn block(e: &mut Engine, n: u32) -> u32 {
    let b = e.mem.alloc(n);
    for i in 0..n {
        e.mem.set_u8(b + i, 0x6b);
    }
    b
}

/// A heap block with its size in the word before it, for the resize.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(b, size);
    b + 4
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x200 * class
}

/// A list's first node made the next one's (or emptied without one).
fn pop_node(e: &mut Engine, node: u32) {
    let next = e.mem.u32(node + 4);
    if next != 0 {
        let item = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(node, item);
        e.mem.set_u32(node + 4, after);
    } else {
        e.mem.set_u32(node, 0);
    }
}

/// A list's append of the word at `item`: into an empty first node, else a new node at the end.
fn append(e: &mut Engine, list: u32, item: u32) {
    let value = e.mem.u32(item);
    if e.mem.u32(list) == 0 && e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, value);
        return;
    }
    let mut node = list;
    while e.mem.u32(node + 4) != 0 {
        node = e.mem.u32(node + 4);
    }
    let added = e.mem.alloc(8);
    e.mem.set_u32(added, value);
    e.mem.set_u32(node + 4, added);
}

/// A setting whose value (at +4) is the float `bits`.
fn set_setting(e: &mut Engine, setting: u32, bits: u32) {
    e.mem.set_u32(setting + 4, bits);
}

/// The globals, the vtables and their RTTI records, the form map, the player and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x3000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0102_5000,
        0x0118_7000,
        0x011c_3000,
        0x011c_4000,
        0x011c_5000,
        0x011c_8000,
        0x011c_a000,
        0x011c_d000,
        0x011d_4000,
        0x011d_8000,
        0x011d_9000,
        0x011d_d000,
        0x011d_e000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(DOUBLE_ZERO, 0.0);
    e.mem.set_f32(UNHACKABLE_MIN_SKILL, 100.0);
    e.mem.set_f32(MESSAGE_FLOAT, 2.0);
    e.mem.set_cstr(EMPTY_TEXT, b"");
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(TERM_ENTRY + 8, 0x4d52_4554);
    e.mem.set_u32(IN_USE_TEXT + 4, EMPTY_TEXT);
    set_setting(e, HACK_LEVEL_MULT, 0.1f32.to_bits());
    for (i, setting) in (0u32..).zip(HACKING_MIN_SKILL) {
        set_setting(e, setting, (25.0 * i as f32).to_bits());
    }
    set_setting(e, KARMA_SETTING, 12.75f32.to_bits());
    for (setting, value) in KARMA_THRESHOLDS {
        set_setting(e, setting, value.to_bits());
    }
    let player = block(e, 0x10);
    e.mem.set_u32(player, vtable(PLAIN));
    e.mem.set_u32(PLAYER, player);
    let manager = e.mem.alloc(0x500);
    e.mem.set_u32(INTERFACE_MANAGER, manager);
    e.mem.set_u32(VTABLE_EXTRA_TERMINAL_STATE, EXTRA_VT_FN);
    e.register(EXTRA_VT_FN, none);

    // The vtables and their RTTI records: the terminal and note classes find their own types.
    Rtti::name_types(e, &[TYPE_TES_FORM, TYPE_NOTE, TYPE_TERMINAL]);
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for (class, found) in [
        (PLAIN, &[][..]),
        (TERMINAL, &[(TYPE_TERMINAL, 0)][..]),
        (NOTE, &[(TYPE_NOTE, 0)][..]),
    ] {
        let locator = rtti.class(e, found, &[TYPE_TES_FORM]);
        Rtti::give(e, vtable(class), locator);
        for slot in (0..0x1f0).step_by(4) {
            e.mem.set_u32(vtable(class) + slot, VT_FN + slot);
        }
    }
    for slot in (0..0x1f0).step_by(4) {
        e.register(VT_FN + slot, none);
    }
    // The name slot answers a text; the actor value slot the case's karma; the reference's actor
    // test the case's answer.
    e.register(VT_FN + 0x130, |_, _| ret(EMPTY_TEXT));
    e.register(VT_FN + 0xc, |e, _| {
        ret_st0(f64::from(f32::from_bits(answer(e, A_KARMA))))
    });
    e.register(VT_FN + 0x100, |e, _| ret(answer(e, A_IS_ACTOR)));

    // The form map: `this`, then the key; 8 buckets by the key's low bits.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));

    // The memory manager's allocate (failing on the call the case names), free and reallocate.
    e.register(0x00aa_3e40, |e, a| {
        let count = answer(e, A_NEW_COUNT) + 1;
        set_answer(e, A_NEW_COUNT, count);
        if count == answer(e, A_NEW_FAILS_AT) {
            return ret(0);
        }
        ret(heap_block(e, a[1]))
    });
    e.register(0x00aa_4060, |_, _| ret(0));
    e.register(0x00aa_4150, |e, a| {
        let grown = heap_block(e, a[2]);
        if a[1] != 0 {
            let old = e.mem.u32(a[1] - 4).min(a[2]);
            for i in 0..old {
                let b = e.mem.u8(a[1] + i);
                e.mem.set_u8(grown + i, b);
            }
        }
        ret(grown)
    });
    // The interlocked imports and the thread id the extra data lock takes.
    e.register(0x00fd_f1c0, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        ret(n)
    });
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x1234));

    // The strings: the constructor empties, the set keeps the text, the copy both words, the
    // compare answers whether the texts differ; the destructor does nothing.
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0040_37d0, none);
    e.register(0x0040_37f0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0050_1c10, |e, a| {
        let (text, length) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        e.mem.set_u32(a[0], text);
        e.mem.set_u32(a[0] + 4, length);
        ret(a[0])
    });
    e.register(0x0050_1c30, |e, a| {
        ret(u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])))
    });
    // The lists: the first node's removal, the append, the count.
    e.register(0x0063_f7b0, |e, a| {
        pop_node(e, a[0]);
        ret(0)
    });
    e.register(0x0090_5820, |e, a| {
        append(e, a[0], a[1]);
        ret(0)
    });
    e.register(0x005a_e380, |e, a| {
        let mut count = 0;
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) != 0 {
                count += 1;
            }
            node = e.mem.u32(node + 4);
        }
        ret(count)
    });
    // The script, the conditions and the activator part: constructors, destructors, `InitItem`,
    // loads, saves, copies; the compares answer their bit of the case's word.
    e.register(0x005a_a0f0, |e, a| {
        e.mem.zero(a[0], 0x54);
        e.mem.set_u32(a[0], vtable(PLAIN));
        ret(a[0])
    });
    for addr in [
        0x005a_a1a0,
        0x005a_a420,
        0x005a_ae70,
        0x005a_b400,
        0x005a_be00,
        0x0068_0910,
        0x0068_0960,
        0x0068_0a20,
        0x0068_0a70,
        0x0051_0770,
        0x0051_1120,
    ] {
        e.register(addr, none);
    }
    e.register(0x005a_b240, |e, _| ret(answer(e, A_DIFFERS) & 1));
    e.register(0x0068_0b70, |e, _| ret(answer(e, A_DIFFERS) >> 1 & 1));
    e.register(0x0051_11e0, |e, _| ret(answer(e, A_DIFFERS) >> 2 & 1));
    // The components' loads and saves, the sound's set, the warnings, their count (in turn) and
    // their switch.
    for addr in [
        0x0047_2f60,
        0x0048_7050,
        0x0048_92d0,
        0x0048_a7b0,
        0x006e_cd40,
        0x0048_cd90,
        0x0047_81e0,
        0x0048_2d50,
        0x004f_ebb0,
        0x0048_7010,
        0x0048_a520,
        0x0048_cca0,
        0x0047_7f20,
        0x0048_2cb0,
        0x005b_5e40,
        0x0043_b2b0,
        0x005e_2a20,
    ] {
        e.register(addr, none);
    }
    e.register(0x0046_e8a0, |e, _| {
        let turn = answer(e, A_WARNING_TURN);
        set_answer(e, A_WARNING_TURN, turn + 1);
        ret(e.mem.u32(WARNINGS + 4 * (turn % 8)))
    });
    e.register(0x005e_28b0, |e, a| {
        e.mem.zero(a[0], 0x20);
        ret(a[0])
    });
    // The reference's furniture tests, the link, the player's level, access and karma reward.
    e.register(0x0056_9b80, |e, _| ret(answer(e, A_FURNITURE_OBJECT)));
    e.register(0x0056_8680, |e, _| ret(answer(e, A_IS_FURNITURE)));
    e.register(0x0056_8260, |e, _| ret(answer(e, A_FREE_MARKER)));
    e.register(0x0056_8e50, |_, _| ret(0));
    e.register(0x0087_f9f0, |e, _| ret(answer(e, A_PLAYER_LEVEL)));
    e.register(0x0096_6c60, |e, _| ret(answer(e, A_ACCESS)));
    e.register(0x0094_fd30, none);
    e.register(0x0057_85e0, |e, _| ret(answer(e, A_IS_AN_OWNER)));
    // The open/close form's state and activation; the skill's rounding (its first float, doubled),
    // the actor value's name, the setting's text, the format, the message, the sound.
    e.register(0x0047_b250, |e, _| ret(answer(e, A_OPEN_STATE)));
    e.register(0x0047_a560, none);
    e.register(0x004b_d510, |_, a| {
        ret_st0(f64::from(f32::from_bits(a[0])) * 2.0)
    });
    e.register(0x0066_e950, |_, _| ret(EMPTY_TEXT));
    e.register(0x004c_69f0, |_, _| ret(EMPTY_TEXT));
    e.register(0x0040_6f60, none);
    e.register(0x0070_52f0, none);
    e.register(0x00ad_7550, |_, a| ret(a[1]));
    e.register(0x00ad_8830, none);
    // The hacking entry point: the case's float into the value.
    e.register(0x005e_58f0, |e, a| {
        let value = answer(e, A_ENTRY_POINT);
        e.mem.set_u32(a[2], value);
        ret(0)
    });
}

/// A form of `class` with an id, in the map when `mapped`.
fn form(e: &mut Engine, class: u32, id: u32, mapped: bool) -> u32 {
    let f = block(e, 0x40);
    e.mem.set_u32(f, vtable(class));
    e.mem.set_u32(f + FORM_ID, id);
    if mapped {
        let node = e.mem.alloc(0xc);
        let bucket = MAP_TABLE + 4 * (id & 7);
        let first = e.mem.u32(bucket);
        e.mem.set_u32(node, first);
        e.mem.set_u32(node + 4, id);
        e.mem.set_u32(node + 8, f);
        e.mem.set_u32(bucket, node);
    }
    f
}

/// A text of up to seven drawn letters.
fn drawn_text(e: &mut Engine, d: &mut Draw) -> u32 {
    let n = d.next(8);
    let t = e.mem.alloc(n + 1);
    for i in 0..n {
        let letter = b'a' + d.next(26) as u8;
        e.mem.set_u8(t + i, letter);
    }
    e.mem.set_u8(t + n, 0);
    t
}

/// A menu item: `0x6b` bytes, its two strings drawn (none for a 0 draw), a display note and a
/// submenu that are forms or nothing, drawn flags.
fn item(e: &mut Engine, d: &mut Draw) -> u32 {
    let i = block(e, ITEM_SIZE);
    for at in [0, 8] {
        let text = if d.next(3) == 0 { 0 } else { drawn_text(e, d) };
        e.mem.set_u32(i + at, text);
        e.mem.set_u32(i + at + 4, 0);
    }
    for at in [DISPLAY_NOTE, SUBMENU] {
        let target = if d.next(2) == 0 {
            0
        } else {
            form(e, PLAIN, 0x0300_0000 + d.next(0x100), false)
        };
        e.mem.set_u32(i + at, target);
    }
    e.mem.set_u8(i + ITEM_FLAGS, d.next(0x100) as u8);
    e.mem.set_u32(i + 0x64, 0);
    e.mem.set_u32(i + 0x68, 0);
    i
}

/// A terminal: `0x6b` bytes, the terminal vtable at +0 and at the open/close form, type 0x17, no
/// flags, an id, no files, `items` drawn menu items, drawn difficulty and flags.
fn terminal_form(e: &mut Engine, d: &mut Draw, items: u32) -> u32 {
    let this = block(e, SIZE);
    e.mem.set_u32(this, vtable(TERMINAL));
    e.mem.set_u8(this + 4, 0x17);
    e.mem.set_u32(this + FLAGS_WORD, 0);
    e.mem.set_u32(this + FORM_ID, 0x0000_0b01);
    e.mem.set_u32(this + FILE_LIST, 0);
    e.mem.set_u32(this + FILE_LIST + 4, 0);
    e.mem.set_u32(this + OPEN_CLOSE, vtable(PLAIN));
    e.mem.set_u32(this + SOUND, 0);
    e.mem.set_u32(this + PASSWORD, 0);
    e.mem.set_u32(this + MENU_ITEMS, 0);
    e.mem.set_u32(this + MENU_ITEMS + 4, 0);
    for _ in 0..items {
        let i = item(e, d);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, i);
        append(e, this + MENU_ITEMS, holder);
    }
    e.mem.set_u8(this + DIFFICULTY, d.next(6) as u8);
    e.mem.set_u8(this + FLAGS, d.next(4) as u8);
    this
}

/// A reference: its vtable, the plain vtable at +0x18 (its world space getter's slot 0 answers 0),
/// a null base form and parent cell, and an empty extra data list at +0x44.
fn reference(e: &mut Engine) -> u32 {
    let r = block(e, REFERENCE_SIZE);
    e.mem.set_u32(r, vtable(PLAIN));
    e.mem.set_u32(r + 0x18, vtable(PLAIN));
    e.mem.set_u32(r + 0x20, 0);
    e.mem.set_u32(r + 0x40, 0);
    e.mem.zero(r + EXTRA_LIST, 0x20);
    e.mem.set_u32(r + EXTRA_LIST, vtable(PLAIN));
    r
}

/// An extra data of `kind` put first on the reference's list, its type's bit set.
fn add_extra(e: &mut Engine, reference: u32, kind: u32, vt: u32) -> u32 {
    let list = reference + EXTRA_LIST;
    let x = e.mem.alloc(0x10);
    e.mem.set_u32(x, vt);
    e.mem.set_u32(x + 4, kind);
    e.mem.set_u32(x + 8, e.mem.u32(list + 4));
    e.mem.set_u32(x + 0xc, 0);
    e.mem.set_u32(list + 4, x);
    let at = list + 8 + kind / 8;
    e.mem.set_u8(at, e.mem.u8(at) | 1 << (kind % 8));
    x
}

/// A reference with a terminal state (`state`, `lock`) unless `state` is `NO_STATE`.
const NO_STATE: u32 = 0x100;

fn terminal_reference(e: &mut Engine, state: u32, lock: u32) -> u32 {
    let r = reference(e);
    if state != NO_STATE {
        let x = add_extra(e, r, KIND_TERMINAL_STATE, VTABLE_EXTRA_TERMINAL_STATE);
        e.mem.set_u8(x + 0xc, state as u8);
        e.mem.set_u8(x + 0xd, lock as u8);
    }
    r
}

/// The one-line bodies the natives do in place, which the translations call.
const IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type
    0x0040_77c0, // temporary
    0x0046_0140, // the list's first node
    0x0047_c850, // the save/load stub
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's big-endian byte
    0x0040_ec80, // the extra data's base constructor
    0x005d_43c0, // the extra data list (+0x44)
    0x0096_a2d0, // the empty list's
    0x0068_15c0, // the word at 0
    0x0082_56d0, // the list's empty test
    0x004b_7210, // the interface manager
    0x0046_0340, // flag 2
    0x0040_1500, // the big-endian byte
    0x0040_7a90, // the half swap
    0x0041_41e0, // the chunk header's swap
    0x0047_0650, // FORM::Endian
    0x0047_0bb0, // the record version
    0x0047_3070, // the record writer's buffer
    0x0047_3080, // and its size
    0x0047_3250, // the file's compile index
    0x0040_2d30, // the base component's constructor
    0x0040_1020, // the memory manager (the reallocation's)
    0x0047_c050, // the component collection's
    0x0044_0e30, // the form type's name
    0x0040_3e20, // a float setting's value
    0x0040_fbf0, // the queue lock's enter
    0x0040_fba0, // and leave
    0x0093_73f0, // the interface's first-init byte
    0x0040_1080, // the word swap
];

/// The families the unit's calls reach, `Script::Run`'s too unless `with_scripts` is off (then
/// `00500940` goes by address), with the in-place bodies but `own` left out of the calls.
fn families(d: Diff, with_scripts: bool, own: &[u32]) -> Diff {
    let ignored: Vec<u32> = IN_PLACE
        .iter()
        .copied()
        .filter(|a| !own.contains(a))
        .collect();
    let d = d
        .family(&FORMS)
        .family(&LEAVES)
        .family(&CRT)
        .family(&DRAW_F)
        .family(&SCENE)
        .family(&DISPATCH)
        .family(&EXTRA_DATA)
        .family(&CELL_REFS)
        .family(&AI)
        .family(&AI_QUERIES)
        .family(&MULTIBOUND)
        .family(&FACEGEN)
        .family(&GAME_UPDATE)
        .family(&INTERFACE)
        .family(&MAGIC)
        .ignore_calls(&ignored);
    if with_scripts {
        d.family(&SCRIPTS)
    } else {
        d.goes_by_address(&[0x0050_0940])
    }
}

/// What every Diff here shares ([`families`]).
trait Unit {
    /// For a function that calls none of the in-place bodies itself.
    fn unit(self) -> Diff;
    /// For a function that calls the in-place bodies `own` itself.
    fn calling(self, own: &[u32]) -> Diff;
    /// Without `Script::Run`'s family, for a stand-in of it.
    fn scriptless(self) -> Diff;
}

impl Unit for Diff {
    fn unit(self) -> Diff {
        families(self, true, &[])
    }
    fn calling(self, own: &[u32]) -> Diff {
        families(self, true, own)
    }
    fn scriptless(self) -> Diff {
        families(self, false, &[])
    }
}

/// The terminal states the reference tests use: none, then (state, lock override) pairs: empty,
/// hacked, one and two lockouts, hacked with a lockout, unlocked, locked at 3, the high bit only.
const STATES: &[(u32, u32)] = &[
    (NO_STATE, 0),
    (0, 0xff),
    (0x80, 0xff),
    (1, 0xff),
    (2, 0xfe),
    (0x81, 3),
    (0, 0xfe),
    (0x7f, 3),
];

/// A reference for a case's state index (`STATES`), or none for index 8.
fn state_reference(e: &mut Engine, index: u32) -> u32 {
    match STATES.get(index as usize) {
        Some(&(state, lock)) => terminal_reference(e, state, lock),
        None => 0,
    }
}

#[test]
fn set_thread_word() {
    Diff::new(entry!(0x004f_ffe0, terminal::set_thread_word(u32)))
        .unit()
        .inputs(&[Input::Word])
        .run()
        .assert_same();
}

#[test]
fn referenced_object_construct() {
    Diff::new(entry!(
        0x0050_0910,
        terminal::referenced_object_construct(u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        world(e);
        vec![block(e, 0x10)]
    })
    .run()
    .assert_same();
}

#[test]
fn item_construct() {
    Diff::new(entry!(0x0050_0960, terminal::item_construct(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![block(e, ITEM_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_word_a0() {
    Diff::new(entry!(0x0050_0a20, terminal::set_word_a0(u32, u32)))
        .unit()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(1);
            vec![terminal_form(e, &mut d, 0), case.word(0)]
        })
        .run()
        .assert_same();
}

/// The file's chunk calls, from the script: the chunk's type, the next chunk (its size into the
/// file's +0x25C), a chunk word, the chunk's bytes.
fn load_stand_ins(e: &mut Engine) {
    e.register(0x0047_26b0, |e, _| {
        let i = answer(e, A_CHUNK_INDEX);
        ret(e.mem.u32(SCRIPT + 8 * i))
    });
    e.register(0x0047_26f0, |e, a| {
        let i = answer(e, A_CHUNK_INDEX) + 1;
        set_answer(e, A_CHUNK_INDEX, i);
        let size = e.mem.u32(SCRIPT + 8 * i + 4);
        e.mem.set_u32(a[0] + FILE_CHUNK_SIZE_AT, size);
        let more = e.mem.u32(SCRIPT + 8 * i) != 0 || answer(e, A_ENDS_BY_NEXT) == 0;
        ret(u32::from(more))
    });
    e.register(0x0047_27f0, |e, a| {
        let i = answer(e, A_CHUNK_INDEX);
        e.mem.set_u32(a[1], 0x0000_1a00 + i);
        ret(1)
    });
    // The chunk's bytes: as many as asked, or the whole chunk for 0, each from its turn.
    e.register(0x0047_2890, |e, a| {
        let i = answer(e, A_CHUNK_INDEX);
        let size = e.mem.u32(SCRIPT + 8 * i + 4);
        let n = if a[2] == 0 { size } else { a[2].min(size) };
        for k in 0..n {
            e.mem.set_u8(a[1] + k, (0x31 + 7 * i + 13 * k) as u8);
        }
        if n > 0 {
            e.mem.set_u8(a[1] + n - 1, 0);
        }
        ret(1)
    });
}

/// The terminal's chunks, a menu item's after them, then the script's variables.
const TERMINAL_CHUNKS: &[(u32, u32)] = &[
    (SIG_EDID, 0x11),
    (SIG_OBND, 0xc),
    (SIG_FULL, 8),
    (SIG_MODL, 9),
    (SIG_MODS, 0x14),
    (SIG_SCRI, 4),
    (SIG_DEST, 8),
    (SIG_DESC, 4),
    (SIG_SNAM, 4),
    (SIG_PNAM, 4),
    (SIG_DNAM, 4),
    (SIG_OTHER, 4),
];
const ITEM_CHUNKS: &[(u32, u32)] = &[
    (SIG_RNAM, 6),
    (SIG_ANAM, 1),
    (SIG_INAM, 4),
    (SIG_TNAM, 4),
    (SIG_CTDA, 0x1c),
    (SIG_SCHR, 0x14),
    (SIG_SCDA, 0xa),
    (SIG_SCRO, 4),
    (SIG_SCRV, 4),
];
/// `SLSD` then `SCVR` (a new variable, then its name), then an `SCVR` with no `SLSD` before it.
const VARIABLE_CHUNKS: &[(u32, u32)] = &[(SIG_SLSD, 0x18), (SIG_SCVR, 5), (SIG_SCVR, 5)];

/// The `Load` scenarios: 0 the item chunks before any `ITXT`; 1 the terminal's chunks, an item and
/// its chunks, the variables; 2 two items; 3 an item and the variables, the variable's allocation
/// failing.
const LOAD_SCENARIOS: &[u32] = &[0, 1, 2, 3];

#[test]
fn load() {
    Diff::new(entry!(0x0050_0000, terminal::load(u32, u32) -> bool))
        .calling(&[0x0040_1660, 0x0040_1680])
        .inputs(&[
            Input::Of(LOAD_SCENARIOS),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            load_stand_ins(e);
            let scenario = case.word(0);
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            if scenario == 3 {
                set_answer(e, A_NEW_FAILS_AT, 2);
            }
            let item_text = &[(SIG_ITXT, 7)][..];
            let chunks: Vec<(u32, u32)> = match scenario {
                0 => ITEM_CHUNKS[..5].to_vec(),
                3 => [item_text, VARIABLE_CHUNKS].concat(),
                2 => [
                    TERMINAL_CHUNKS,
                    item_text,
                    ITEM_CHUNKS,
                    item_text,
                    &ITEM_CHUNKS[..3],
                ]
                .concat(),
                _ => [TERMINAL_CHUNKS, item_text, ITEM_CHUNKS, VARIABLE_CHUNKS].concat(),
            };
            for (i, (chunk, size)) in (0u32..).zip(chunks.iter().chain(&[(0, 0)])) {
                e.mem.set_u32(SCRIPT + 8 * i, *chunk);
                e.mem.set_u32(SCRIPT + 8 * i + 4, *size);
            }
            // `SLSD`/`SCVR` read the current chunk's tag again (`004726b0`), which doesn't move on.
            e.mem.set_u32(0x011c_83d4, 0);
            let mut d = Draw(scenario + 3);
            let this = terminal_form(e, &mut d, 0);
            let file = block(e, 0x300);
            e.mem
                .set_u32(file + FILE_CHUNK_SIZE_AT, e.mem.u32(SCRIPT + 4));
            e.mem.set_u8(file + FILE_SWAPPED_AT, case.word(1) as u8);
            vec![this, file]
        })
        .run()
        .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x0050_0a40, terminal::save(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 11);
            e.mem.set_u8(BIG_ENDIAN, (case.word(0) & 1) as u8);
            let this = terminal_form(e, &mut d, case.word(0) % 3);
            if case.word(0) & 2 != 0 {
                let sound = form(e, PLAIN, 0x0500_0001, false);
                e.mem.set_u32(this + SOUND, sound);
            }
            if case.word(0) & 4 != 0 {
                let note = form(e, NOTE, 0x0500_0002, false);
                e.mem.set_u32(this + PASSWORD, note);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn copy() {
    // 0: the other no terminal; 1 to 3: 0 to 2 items.
    Diff::new(entry!(0x0050_0cb0, terminal::copy(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 5);
            let this = terminal_form(e, &mut d, 1);
            let other = terminal_form(e, &mut d, case.word(0).saturating_sub(1).min(2));
            let note = form(e, NOTE, 0x0500_0003, false);
            e.mem.set_u32(other + PASSWORD, note);
            if case.word(0) == 0 {
                e.mem.set_u32(other, vtable(PLAIN));
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// What `compare` cases change: 0 nothing; then one difference each, in the order the compare
/// tests them: no terminal, the password, the difficulty bytes, the item count, the response text,
/// the result text, the result script, the conditions, the display note, the submenu, the flags,
/// the activator part.
const COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

#[test]
fn compare() {
    Diff::new(entry!(0x0050_0e60, terminal::compare(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(COMPARE_CASES), Input::Of(&[1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(1));
            let this = terminal_form(e, &mut d, 2);
            let other = terminal_form(e, &mut d, 0);
            for at in [PASSWORD, DIFFICULTY] {
                e.mem.set_u32(other + at, e.mem.u32(this + at));
            }
            // The other's items: copies of this one's.
            let mut node = this + MENU_ITEMS;
            while node != 0 {
                let mine = e.mem.u32(node);
                let theirs = block(e, ITEM_SIZE);
                for k in (0..ITEM_SIZE).step_by(4) {
                    e.mem.set_u32(theirs + k, e.mem.u32(mine + k));
                }
                let holder = e.mem.alloc(4);
                e.mem.set_u32(holder, theirs);
                append(e, other + MENU_ITEMS, holder);
                node = e.mem.u32(node + 4);
            }
            let last = e.mem.u32(e.mem.u32(other + MENU_ITEMS + 4));
            match case.word(0) {
                1 => e.mem.set_u32(other, vtable(PLAIN)),
                2 => e.mem.set_u32(other + PASSWORD, 1),
                3 => e
                    .mem
                    .set_u8(other + FLAGS - 1, e.mem.u8(this + DIFFICULTY) ^ 1),
                4 => {
                    let extra = block(e, ITEM_SIZE);
                    let holder = e.mem.alloc(4);
                    e.mem.set_u32(holder, extra);
                    append(e, other + MENU_ITEMS, holder);
                }
                5 => e.mem.set_u32(last, 7),
                6 => e.mem.set_u32(last + 8, 7),
                7 => set_answer(e, A_DIFFERS, 1),
                8 => set_answer(e, A_DIFFERS, 2),
                9 => e.mem.set_u32(last + DISPLAY_NOTE, 9),
                10 => e.mem.set_u32(last + SUBMENU, 9),
                11 => e
                    .mem
                    .set_u8(last + ITEM_FLAGS, e.mem.u8(last + ITEM_FLAGS) ^ 0x80),
                12 => set_answer(e, A_DIFFERS, 4),
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_items() {
    Diff::new(entry!(0x0050_1050, terminal::clear_items(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 1);
            let this = terminal_form(e, &mut d, case.word(0));
            if case.word(0) == 3 {
                // A null item between two.
                let second = e.mem.u32(this + MENU_ITEMS + 4);
                e.mem.set_u32(second, 0);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn item_delete() {
    Diff::new(entry!(0x0050_10c0, terminal::item_delete(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(2);
            let i = item(e, &mut d);
            vec![i, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn item_destruct() {
    Diff::new(entry!(0x0050_10f0, terminal::item_destruct(u32)))
        .unit()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let mut d = Draw(4);
            vec![item(e, &mut d)]
        })
        .run()
        .assert_same();
}

#[test]
fn add_item() {
    Diff::new(entry!(0x0050_1170, terminal::add_item(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(6);
            let this = terminal_form(e, &mut d, case.word(0).min(1));
            let added = if case.word(0) == 0 {
                0
            } else {
                item(e, &mut d)
            };
            vec![this, added]
        })
        .run()
        .assert_same();
}

/// The hacking cases: the flags byte, the difficulty byte, the multiplier's bits.
const MULTIPLIERS: &[u32] = &[
    0x3dcc_cccd,
    0x4120_0000,
    0xbf80_0000,
    0x7fc0_0000,
    0x4f80_0000,
    0x3eaa_aaab,
    // 1.6666666: times level 3 it truncates to 5 at 24 bits and to 4 at 53.
    0x3fd5_5555,
];

/// A terminal for the hacking tests: flags and difficulty from the case.
fn hacking_terminal(e: &mut Engine, flags: u32, difficulty: u32) -> u32 {
    let mut d = Draw(9);
    let this = terminal_form(e, &mut d, 0);
    e.mem.set_u8(this + FLAGS, flags as u8);
    e.mem.set_u8(this + DIFFICULTY, difficulty as u8);
    this
}

#[test]
fn hack_lock_level() {
    Diff::new(entry!(0x0050_11a0, terminal::hack_lock_level(u32, u32) -> u32))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 2, 4, 0xfe]),
            Input::Of(&[0, 5, 8]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[3, 40]),
        ])
        .setup(|e, case| {
            world(e);
            set_setting(e, HACK_LEVEL_MULT, MULTIPLIERS[case.word(3) as usize]);
            set_answer(e, A_PLAYER_LEVEL, case.word(4));
            let this = hacking_terminal(e, case.word(0), case.word(1));
            vec![this, state_reference(e, case.word(2))]
        })
        .run()
        .assert_same();
}

#[test]
fn scales_with_level() {
    Diff::new(entry!(0x0050_1250, terminal::scales_with_level(u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 0xfe, 0xff])])
        .setup(|e, case| {
            world(e);
            vec![hacking_terminal(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn starts_unlocked() {
    Diff::new(entry!(0x0050_15d0, terminal::starts_unlocked(u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 0xfd, 0xff])])
        .setup(|e, case| {
            world(e);
            vec![hacking_terminal(e, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn hack_mini_game_value() {
    Diff::new(entry!(
        0x0050_1270,
        terminal::hack_mini_game_value(u32, u32) -> i32
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3, 4, 0xfe]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_PLAYER_LEVEL, 30);
        let this = hacking_terminal(e, case.word(0), case.word(1));
        e.mem.set_u32(this + FORM_ID, 0x0000_0b00 | case.word(2));
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn is_ref_in_use() {
    // 0 no reference; then the furniture object, the furniture test and the free marker.
    Diff::new(entry!(0x0050_12c0, terminal::is_ref_in_use(u32) -> bool))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x100, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let object = if case.word(1) == 0 { 0 } else { block(e, 8) };
            set_answer(e, A_FURNITURE_OBJECT, object);
            set_answer(e, A_IS_FURNITURE, case.word(2));
            set_answer(e, A_FREE_MARKER, case.word(3));
            let r = if case.word(0) == 0 { 0 } else { reference(e) };
            vec![r]
        })
        .run()
        .assert_same();
}

/// The `Activate` scenarios: 0 the Pip-Boy opening; 1 open; 2 the player with too low a skill; 3
/// the player at a terminal in use; 4 another activator, no owner; 5 an owner faction with flag 2
/// clear; 6 with it set; 7 an owner whose karma is good; 8 evil; 9 very evil; 10 a NaN karma; 11 an
/// owner the activator is; 12 an owned terminal that starts unlocked.
const ACTIVATE_SCENARIOS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12];

#[test]
fn activate() {
    Diff::new(entry!(
        0x0050_1310,
        terminal::activate(u32, u32, u32, u32, u32, u32) -> bool
    ))
    .unit()
    .inputs(&[Input::Of(ACTIVATE_SCENARIOS), Input::Of(&[0, 3])])
    .setup(|e, case| {
        world(e);
        let scenario = case.word(0);
        let manager = e.mem.u32(INTERFACE_MANAGER);
        e.mem
            .set_u32(manager + MANAGER_MODE, if scenario == 0 { 2 } else { 1 });
        set_answer(e, A_OPEN_STATE, u32::from(scenario == 1));
        set_answer(e, A_ACCESS, if scenario == 2 { 4 } else { case.word(1) });
        set_answer(e, A_FURNITURE_OBJECT, 1);
        set_answer(e, A_IS_FURNITURE, u32::from(scenario == 3));
        set_answer(e, A_IS_AN_OWNER, u32::from(scenario == 11));
        set_answer(e, A_IS_ACTOR, 1);
        set_answer(e, A_PLAYER_LEVEL, 12);
        let karma: f32 = match scenario {
            8 => -300.0,
            9 => -800.0,
            10 => f32::NAN,
            _ => 400.0,
        };
        set_answer(e, A_KARMA, karma.to_bits());
        let this = hacking_terminal(e, if scenario == 12 { 2 } else { 1 }, 1);
        let r = terminal_reference(e, 0, 0xff);
        if scenario >= 5 {
            let ownership = add_extra(e, r, KIND_OWNERSHIP, vtable(PLAIN));
            let owner = block(e, 0x110);
            let faction = matches!(scenario, 5 | 6);
            e.mem.set_u8(owner + 4, if faction { 8 } else { 0x2a });
            e.mem
                .set_u32(owner + 0x34, if scenario == 6 { 2 } else { 0 });
            e.mem.set_u32(owner + 0x100, vtable(PLAIN));
            e.mem.set_u32(ownership + 0xc, owner);
        }
        let player = e.mem.u32(PLAYER);
        let activator = if matches!(scenario, 2 | 3) {
            player
        } else {
            block(e, 8)
        };
        vec![this, r, activator, 0x11, 0x22, 0x33]
    })
    .run()
    .assert_same();
}

#[test]
fn handle_open_finish() {
    // The access the player has, 0 to 5; no reference; another activator. The queue's translation
    // reaches its handler and its clear (`007094f0`, `00709a90`) as Rust calls, which log nothing.
    Diff::new(entry!(
        0x0050_15f0,
        terminal::handle_open_finish(u32, u32, u32)
    ))
    .unit()
    .ignore_calls(&[0x0070_94f0, 0x0070_9a90])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_ACCESS, case.word(0));
        set_answer(e, A_PLAYER_LEVEL, 20);
        let this = hacking_terminal(e, 1, 2);
        let r = if case.word(1) == 1 {
            0
        } else {
            terminal_reference(e, 0, 0xff)
        };
        let player = e.mem.u32(PLAYER);
        let activator = if case.word(1) == 2 {
            block(e, 8)
        } else {
            player
        };
        vec![this + OPEN_CLOSE, r, activator]
    })
    .run()
    .assert_same();
}

#[test]
fn is_hack_eligible() {
    Diff::new(entry!(
        0x0050_1760,
        terminal::is_hack_eligible(u32, u32, f32) -> bool
    ))
    .unit()
    .inputs(&[
        Input::Of(&[0, 1, 2, 4, 5]),
        Input::Of(&[
            0,
            0x41c8_0000,
            0x4248_0000,
            0x4247_ffff,
            0x7fc0_0000,
            0x7f80_0001,
            0xc000_0000,
        ]),
    ])
    .setup(|e, case| {
        world(e);
        let this = hacking_terminal(e, 0, case.word(0));
        vec![this, 0, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn min_skill_to_hack() {
    Diff::new(entry!(
        0x0050_17a0,
        terminal::min_skill_to_hack(u32, u32) -> f64
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 0xfe]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        world(e);
        if case.word(1) == 1 {
            e.mem.set_u32(UNHACKABLE_MIN_SKILL, 0x7f80_0001);
            set_setting(e, HACKING_MIN_SKILL[2], 0xff80_0002);
        }
        let this = hacking_terminal(e, 0, case.word(0));
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn run_result_script() {
    Diff::new(entry!(0x0050_1830, terminal::run_result_script(u32, u32)))
        .scriptless()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            e.register(0x005a_c1e0, |_, _| ret(1));
            let mut d = Draw(8);
            let i = item(e, &mut d);
            let r = terminal_reference(e, case.word(0), 0xff);
            vec![i, r]
        })
        .run()
        .assert_same();
}

#[test]
fn is_hacked() {
    Diff::new(entry!(0x0050_1870, terminal::is_hacked(u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, case| {
            world(e);
            vec![state_reference(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn set_hacked() {
    Diff::new(entry!(0x0050_18b0, terminal::set_hacked(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 5, 8]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            world(e);
            vec![state_reference(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn lock_out() {
    Diff::new(entry!(0x0050_1930, terminal::lock_out(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3, 5, 7, 8]), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            world(e);
            vec![state_reference(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn is_locked_out() {
    // The entry point's answer: 0.0, 1.0, a NaN.
    Diff::new(entry!(0x0050_1990, terminal::is_locked_out(u32) -> bool))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 8]),
            Input::Of(&[0, 0x3f80_0000, 0x7fc0_0000]),
        ])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_ENTRY_POINT, case.word(1));
            vec![state_reference(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_terminal_state() {
    Diff::new(entry!(0x0050_1a10, terminal::remove_terminal_state(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 8])])
        .setup(|e, case| {
            world(e);
            vec![state_reference(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn raw_difficulty() {
    Diff::new(entry!(0x0050_1a30, terminal::raw_difficulty(u32, u32) -> i32))
        .unit()
        .inputs(&[Input::Of(&[0, 3, 0x80, 0xff]), Input::Of(&[0, 1, 5, 6, 8])])
        .setup(|e, case| {
            world(e);
            let this = hacking_terminal(e, 0, case.word(0));
            vec![this, state_reference(e, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn set_lock_level() {
    Diff::new(entry!(0x0050_1a80, terminal::set_lock_level(u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 2]),
            Input::Of(&[0, 2, 5, 8]),
            Input::Of(&[2, 3, 0x102, 0xfe]),
        ])
        .setup(|e, case| {
            world(e);
            let this = hacking_terminal(e, case.word(0), 2);
            vec![this, state_reference(e, case.word(1)), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn is_unlocked() {
    Diff::new(entry!(0x0050_1ae0, terminal::is_unlocked(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 5, 6, 8])])
        .setup(|e, case| {
            world(e);
            let this = hacking_terminal(e, case.word(0), 0);
            vec![this, state_reference(e, case.word(1))]
        })
        .run()
        .assert_same();
}

/// The `InitItem` scenarios: 0 flag 8 already set; 1 no password, no items; 2 a password that
/// resolves and an item whose note and submenu resolve; 3 a password, note and submenu that do not
/// (missing, or the wrong class); 4 two items, with warnings after the script and the conditions.
const INIT_SCENARIOS: &[u32] = &[0, 1, 2, 3, 4];

#[test]
fn init_item() {
    Diff::new(entry!(0x004f_fcb0, terminal::init_item(u32)))
        .unit()
        .inputs(&[Input::Of(INIT_SCENARIOS)])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(FORM_MAP, MAP);
            form(e, NOTE, ID_NOTE, true);
            form(e, NOTE, ID_NOTE_2, true);
            form(e, TERMINAL, ID_TERMINAL, true);
            let scenario = case.word(0);
            let warnings: [u32; 8] = match scenario {
                4 => [3, 4, 4, 4, 0, 2, 2, 2],
                _ => [0; 8],
            };
            for (k, w) in (0u32..).zip(warnings) {
                e.mem.set_u32(WARNINGS + 4 * k, w);
            }
            let mut d = Draw(scenario);
            let items = match scenario {
                0 | 1 => 0,
                4 => 2,
                _ => 1,
            };
            let this = terminal_form(e, &mut d, items);
            if scenario == 0 {
                e.mem.set_u32(this + FLAGS_WORD, 8);
            }
            let (password, note, submenu) = match scenario {
                2 | 4 => (ID_NOTE, ID_NOTE_2, ID_TERMINAL),
                3 => (ID_MISSING, ID_TERMINAL, ID_NOTE),
                _ => (0, 0, 0),
            };
            e.mem.set_u32(this + PASSWORD, password);
            let mut node = this + MENU_ITEMS;
            while node != 0 && scenario >= 2 {
                let i = e.mem.u32(node);
                e.mem.set_u32(i + DISPLAY_NOTE, note);
                e.mem.set_u32(i + SUBMENU, submenu);
                node = e.mem.u32(node + 4);
            }
            vec![this]
        })
        .run()
        .assert_same();
}
