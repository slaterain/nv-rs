//! The differential test of `BGSPerk`'s unit (`engine_typed::forms::perk`) against its translation
//! (`bgsperk.rs`).
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the constructor and destructor, the
//! file, the form map lookup, the compile index, flag 8, `SetTemporary`, `LoadForm`, the record
//! writer, the components' copy and compare), the condition list's constructor, destructor and
//! clear, the entry point function data's maker and constructors, the allocator and
//! `__RTDynamicCast` (over RTTI records the world builds), the lists' destructor and clear, the
//! vector destructor iterator, `_ftol2`, the settings, `Actor::UpdateMagic`, the borrowed getters
//! and the leaves. The objects are blocks of `0x6b` with the fields each test sets; the entries
//! carry the exe's vtables (their slots stand in), the other objects a vtable per class.
//!
//! What stands in: the memory manager (failing on the call a case names), the interlocked imports,
//! the file's chunk calls (a script of chunks per case), the components' constructors, destructors,
//! loads and saves, the component collection, the conditions' own functions and their items'
//! getters, the lists' contains test, insert, append and count, the stack reference's constructor,
//! destructor and object setter, the quest's stage, the quest entry's data swap, the vector
//! constructor iterator, the player's count, the sex condition function, the actor value's
//! abbreviation, the string's text, the format and append, the warnings, the editor id test and the
//! vtable slots (each answering what the object or the case holds).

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
use engine_typed::forms::{perk, FORMS};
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
const A_DIFFERS: u32 = 4;
const A_HAS_EDITOR_ID: u32 = 5;
const A_PLAYER_COUNT: u32 = 6;
const A_RECORD_TYPE: u32 = 7;
const A_LOAD_FAILS: u32 = 8;
const A_TRUE_TURN: u32 = 9;
const A_PASSES: u32 = 10;
/// The chunk script: per chunk its tag, its size and the word its bytes come from.
const SCRIPT: u32 = CONTROL + 0x100;
/// The form map, its vtable (hash, key test) and its 8 buckets.
const MAP: u32 = CONTROL + 0x1000;
const MAP_VTABLE: u32 = CONTROL + 0x1100;
const MAP_TABLE: u32 = CONTROL + 0x1200;
/// Texts the stand-ins answer.
const ABBREVIATION: u32 = CONTROL + 0x1300;
const DESCRIPTION_TEXT: u32 = CONTROL + 0x1340;
const LABEL_TEXT: u32 = CONTROL + 0x1380;
const RTTI_AREA: u32 = 0x0351_0000;
/// The classes' vtables (`VTABLES + 0x600 * class`, the locator in the word before).
const VTABLES: u32 = 0x0353_0004;

/// Stand-in function addresses: class `c`'s slot `s` holds `VT_FN + 0x600 * c + s`; the exe's
/// vtable `k` (of [`REAL_VTABLES`]) slot `s` holds `REAL_FN + 0x40 * k + s`.
const VT_FN: u32 = 0x00fe_0000;
const REAL_FN: u32 = 0x00fe_4000;
const MAP_FN: u32 = 0x00fe_5000;

/// The classes: a plain object, an actor (flag 0x200000: `UpdateMagic` does nothing), a base form
/// and a reference (their slots +0xe4 and +0xf0), a quest, a spell, a perk, the description and a
/// function data.
const PLAIN: u32 = 0;
const ACTOR: u32 = 1;
const BASE_FORM: u32 = 2;
const REFERENCE: u32 = 3;
const QUEST: u32 = 4;
const SPELL: u32 = 5;
const PERK: u32 = 6;
const DESCRIPTION: u32 = 7;
const DATA: u32 = 8;
const CLASSES: u32 = 9;

// The type descriptors the casts name.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_QUEST: u32 = 0x0118_6500;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_PERK_ENTRY: u32 = 0x0119_7530;
const TYPE_QUEST_ENTRY: u32 = 0x0119_754c;
const TYPE_ABILITY_ENTRY: u32 = 0x0119_756c;
const TYPE_ENTRY_POINT_ENTRY: u32 = 0x0119_7590;
const TYPE_PERK: u32 = 0x0118_61dc;

/// What a cast of a class finds.
const FINDS: [&[(u32, u32)]; CLASSES as usize] = [
    &[],
    &[],
    &[],
    &[],
    &[(TYPE_QUEST, 0)],
    &[(TYPE_SPELL_ITEM, 0)],
    &[(TYPE_PERK, 0)],
    &[],
    &[],
];

/// The exe's vtables the natives store: the quest, ability and entry point entries, the base
/// entry, and the five function datas.
const QUEST_ENTRY: u32 = 0;
const ABILITY_ENTRY: u32 = 1;
const ENTRY_POINT_ENTRY: u32 = 2;
const REAL_VTABLES: [(u32, &[(u32, u32)]); 9] = [
    (0x0104_6b84, &[(TYPE_QUEST_ENTRY, 0)]),
    (0x0104_6c44, &[(TYPE_ABILITY_ENTRY, 0)]),
    (0x0104_6d0c, &[(TYPE_ENTRY_POINT_ENTRY, 0)]),
    (0x0104_6b48, &[]),
    (0x0104_62c0, &[]),
    (0x0104_62e0, &[]),
    (0x0104_6300, &[]),
    (0x0104_6320, &[]),
    (0x0104_6340, &[]),
];

// The exe's globals.
const EMPTY_TEXT: u32 = 0x0101_1584;
const FORM_ENUM_TABLE: u32 = 0x0118_7000;
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_MAP: u32 = 0x011c_54c0;
const PLAYER: u32 = 0x011d_ea3c;
/// The settings the description reads (a text at +4).
const SETTINGS: [u32; 4] = [0x011d_4678, 0x011d_3b2c, 0x011d_324c, 0x011d_40e4];

const SIG_DATA: u32 = 0x4154_4144;
const SIG_PRKF: u32 = 0x464b_5250;
const SIG_PRKE: u32 = 0x454b_5250;
const SIG_PRKC: u32 = 0x434b_5250;
const SIG_CTDA: u32 = 0x4144_5443;
const SIG_EPFT: u32 = 0x5446_5045;
const SIG_EPFD: u32 = 0x4446_5045;
const SIG_SCTX: u32 = 0x5854_4353;
const SIG_OBND: u32 = 0x444e_424f;
const SIG_DESC: u32 = 0x4353_4544;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_ICON: u32 = 0x4e4f_4349;
const SIG_OTHER: u32 = 0x5858_5858;

// A file's current chunk size and its byte-swap byte.
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;

// A form's fields; the forms' ids in the map: a quest, a spell, a plain form; one id it lacks.
const FLAGS: u32 = 8;
const FORM_ID: u32 = 0xc;
const ID_QUEST: u32 = 0x0000_1c01;
const ID_SPELL: u32 = 0x0000_1c02;
const ID_PLAIN: u32 = 0x0000_1c03;
const ID_MISSING: u32 = 0x0000_1c04;
const FLAG_TEMPORARY: u32 = 0x4000;

// The perk's fields.
const PERK_SIZE: u32 = 0x50;
const PERK_DESCRIPTION: u32 = 0x24;
const PERK_DATA: u32 = 0x38;
const PERK_CONDITIONS: u32 = 0x40;
const PERK_ENTRIES: u32 = 0x48;

// An entry's fields.
const ENTRY_SIZE: u32 = 0x14;
const RANK: u32 = 4;
const PRIORITY: u32 = 5;
const ENTRY_FORM: u32 = 8;
const STAGE: u32 = 0xc;
const CONDITION_COUNT: u32 = 0xa;
const FUNCTION_DATA: u32 = 0xc;
const CONDITIONS: u32 = 0x10;

/// A condition item: its operator (+0), its or flag (+4), its function (+8, 16 bits) and
/// parameters (+0xc, +0x10), its comparison value (+0x14) and its test's answer (+0x18).
const ITEM_SIZE: u32 = 0x20;

/// The actor value the abbreviation stand-in has none for.
const NO_ABBREVIATION: u32 = 5;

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

/// A heap block with its size in the word before it.
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let b = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(b, size);
    b + 4
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x600 * class
}

/// A list's append of `value`: into an empty first node, else a new node at the end.
fn append(e: &mut Engine, list: u32, value: u32) {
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
    e.mem.set_u32(added + 4, 0);
    e.mem.set_u32(node + 4, added);
}

/// The `index`th node's item of a list, 0 past its end.
fn list_item(e: &Engine, list: u32, index: u32) -> u32 {
    let mut node = list;
    for _ in 0..index {
        if node == 0 {
            return 0;
        }
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        0
    } else {
        e.mem.u32(node)
    }
}

/// The exe vtable `k`'s kind: what its entries' slot +0x10 answers.
fn kind_of(e: &Engine, object: u32) -> u32 {
    let vt = e.mem.u32(object);
    REAL_VTABLES
        .iter()
        .position(|(at, _)| *at == vt)
        .map_or(9, |k| k as u32)
}

/// The globals, the vtables and their RTTI records, the form map and the stand-ins.
fn world(e: &mut Engine) {
    e.map(CONTROL, 0x2000);
    e.map(VTABLES - 4, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_5000,
        0x0101_6000,
        0x0101_9000,
        0x0102_0000,
        0x0102_5000,
        0x0104_6000,
        0x0104_7000,
        0x0118_7000,
        0x011c_3000,
        0x011c_4000,
        0x011c_5000,
        0x011c_8000,
        0x011c_a000,
        0x011c_d000,
        0x011d_3000,
        0x011d_4000,
        0x011d_8000,
        0x011d_9000,
        0x011d_d000,
        0x011d_e000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_cstr(EMPTY_TEXT, b"");
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(FORM_COUNT, 5);
    e.mem.set_u32(FORM_MAP, MAP);
    e.mem.set_u32(FORM_ENUM_TABLE + 0x56 * 12 + 8, 0x4b52_4550);
    e.mem.set_cstr(ABBREVIATION, b"STR");
    e.mem.set_cstr(DESCRIPTION_TEXT, b"desc");
    e.mem.set_cstr(LABEL_TEXT, b"lbl");
    for setting in SETTINGS {
        e.mem.set_u32(setting + 4, LABEL_TEXT);
    }
    let player = block(e, 0x600);
    e.mem.set_u32(player, vtable(ACTOR));
    e.mem.set_u32(player + FLAGS, 0x20_0000);
    e.mem.set_u32(player + 0x5fc, 0);
    e.mem.set_u32(player + 0x600 - 4, 0);
    e.mem.set_u32(PLAYER, player);

    // The vtables and their RTTI records; every slot does nothing unless set below.
    let mut types = vec![TYPE_TES_FORM, TYPE_PERK_ENTRY];
    for (_, finds) in REAL_VTABLES {
        types.extend(finds.iter().map(|(t, _)| *t));
    }
    types.extend([TYPE_QUEST, TYPE_SPELL_ITEM, TYPE_PERK]);
    Rtti::name_types(e, &types);
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for class in 0..CLASSES {
        let locator = rtti.class(e, FINDS[class as usize], &[TYPE_TES_FORM, TYPE_PERK_ENTRY]);
        Rtti::give(e, vtable(class), locator);
        let functions = VT_FN + 0x600 * class;
        for slot in (0..0x5f0).step_by(4) {
            e.mem.set_u32(vtable(class) + slot, functions + slot);
            e.register(functions + slot, none);
        }
        e.register(functions + 0x130, |_, _| ret(EMPTY_TEXT));
    }
    e.register(VT_FN + 0x600 * BASE_FORM + 0xe4, |_, _| ret(1));
    e.register(VT_FN + 0x600 * REFERENCE + 0xf0, |_, _| ret(1));
    e.register(VT_FN + 0x600 * DESCRIPTION + 0x10, |_, _| {
        ret(DESCRIPTION_TEXT)
    });
    // The function data's clone (a new data) and compare (bit 2 of the case's word).
    e.register(VT_FN + 0x600 * DATA + 8, |e, _| {
        let d = block(e, 0x10);
        e.mem.set_u32(d, vtable(DATA));
        ret(d)
    });
    e.register(VT_FN + 0x600 * DATA + 0xc, |e, _| {
        ret(answer(e, A_DIFFERS) >> 2 & 1)
    });
    for (k, (at, finds)) in (0u32..).zip(REAL_VTABLES) {
        let locator = rtti.class(e, finds, &[TYPE_TES_FORM, TYPE_PERK_ENTRY]);
        Rtti::give(e, at, locator);
        let slots = if k < 4 { 0x38 } else { 0x20 };
        for slot in (0..slots).step_by(4) {
            e.mem.set_u32(at + slot, REAL_FN + 0x40 * k + slot);
            e.register(REAL_FN + 0x40 * k + slot, none);
        }
        if k < 4 {
            let functions = REAL_FN + 0x40 * k;
            // The kind; a duplicate (a copy of the entry); the compare (bit 3); `Load`.
            e.register(functions + 0x10, |e, a| ret(kind_of(e, a[0])));
            e.register(functions + 0x1c, |e, a| {
                let copy = block(e, ENTRY_SIZE);
                for at in (0..ENTRY_SIZE).step_by(4) {
                    let word = e.mem.u32(a[0] + at);
                    e.mem.set_u32(copy + at, word);
                }
                ret(copy)
            });
            e.register(functions + 0x24, |e, _| ret(answer(e, A_DIFFERS) >> 3 & 1));
            e.register(functions + 0x2c, |e, _| {
                ret(u32::from(answer(e, A_LOAD_FAILS) == 0))
            });
        }
    }

    // The form map: `this`, then the key; 8 buckets by the key's low bits.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.register(0x0040_5430, none);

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
    // The interlocked imports and the thread id.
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

    // The file's chunk calls: the current chunk's tag; the next chunk (its size into the file;
    // more while a tag follows, or always unless the case ends by the next call); the chunk's
    // bytes (as many as asked, or the whole chunk for 0, from its word); the record's type; the
    // form's load.
    e.register(0x0047_26b0, |e, _| {
        let i = answer(e, A_CHUNK_INDEX);
        ret(e.mem.u32(SCRIPT + 12 * i))
    });
    e.register(0x0047_26f0, |e, a| {
        let i = answer(e, A_CHUNK_INDEX) + 1;
        set_answer(e, A_CHUNK_INDEX, i);
        let size = e.mem.u32(SCRIPT + 12 * i + 4);
        e.mem.set_u32(a[0] + FILE_CHUNK_SIZE_AT, size);
        let more = e.mem.u32(SCRIPT + 12 * i) != 0 || answer(e, A_ENDS_BY_NEXT) == 0;
        ret(u32::from(more))
    });
    e.register(0x0047_2890, |e, a| {
        let i = answer(e, A_CHUNK_INDEX);
        let size = e.mem.u32(SCRIPT + 12 * i + 4);
        let bytes = e.mem.u32(SCRIPT + 12 * i + 8).to_le_bytes();
        let n = if a[2] == 0 { size } else { a[2].min(size) };
        for k in 0..n {
            let b = bytes[(k % 4) as usize].wrapping_add((k / 4) as u8);
            e.mem.set_u8(a[1] + k, b);
        }
        ret(1)
    });
    e.register(0x0047_2660, |e, _| ret(answer(e, A_RECORD_TYPE)));
    e.register(0x0047_2f60, none);

    // The components: constructors, destructors, loads, saves; the collection's build, copy and
    // compare (bit 0); the form type's setter.
    for addr in [
        0x0040_2d00,
        0x0048_2c50,
        0x0040_2c20,
        0x0040_2c40,
        0x0059_1300,
        0x0048_7050,
        0x0048_2d50,
        0x0048_e3d0,
        0x0048_7010,
        0x0048_2cb0,
        0x0048_e370,
        0x0047_c070,
        0x0047_c600,
    ] {
        e.register(addr, none);
    }
    e.register(0x0047_c670, |e, _| ret(answer(e, A_DIFFERS) & 1));
    e.register(0x004f_15a0, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        ret(0)
    });

    // The conditions: `InitItem`, `Load`, `Save` and copy do nothing; the compare answers bit 1;
    // `IsTrue` the case's bits in turn; the item getter walks the list; an item's test, value,
    // operator and or flag are its fields.
    for addr in [0x0068_0a20, 0x0068_0960, 0x0068_0910, 0x0068_0a70] {
        e.register(addr, none);
    }
    e.register(0x0068_0b70, |e, _| ret(answer(e, A_DIFFERS) >> 1 & 1));
    e.register(0x0068_0c60, |e, _| {
        let turn = answer(e, A_TRUE_TURN);
        set_answer(e, A_TRUE_TURN, turn + 1);
        ret(answer(e, A_PASSES) >> turn & 1)
    });
    e.register(0x0068_0f70, |e, a| ret(list_item(e, a[0], a[1])));
    e.register(0x0068_1600, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0068_1490, |e, a| {
        ret_st0(f64::from(e.mem.f32(a[0] + 0x14)))
    });
    e.register(0x005e_c060, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x005e_c040, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    // The vector constructor iterator: each element an empty list.
    e.register(0x00ec_782f, |e, a| {
        for k in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * k, 0);
            e.mem.set_u32(a[0] + a[1] * k + 4, 0);
        }
        ret(0)
    });

    // The lists: the contains test of the word a pointer points at, the insert (at the end), the
    // append of the word a pointer points at, the count.
    e.register(0x005f_65d0, |e, a| {
        let wanted = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == wanted {
                return ret(1);
            }
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    e.register(0x007a_7eb0, |e, a| {
        append(e, a[0], a[1]);
        ret(0)
    });
    e.register(0x0090_5820, |e, a| {
        let value = e.mem.u32(a[1]);
        append(e, a[0], value);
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

    // The stack reference: its constructor (a plain object), destructor and object setter.
    e.register(0x0055_a2f0, |e, a| {
        e.mem.zero(a[0], 0x6c);
        e.mem.set_u32(a[0], vtable(PLAIN));
        ret(a[0])
    });
    e.register(0x0055_a430, none);
    e.register(0x0057_5690, none);
    // The quest's stage; the quest entry's data swap (both words).
    e.register(0x0060_d510, none);
    e.register(0x0050_3210, |e, a| {
        for at in [a[0], a[0] + 4] {
            let word = e.mem.u32(at).swap_bytes();
            e.mem.set_u32(at, word);
        }
        ret(0)
    });
    // The warnings and the editor id test; the player's count.
    e.register(0x005b_5e40, none);
    e.register(0x0047_4cb0, |e, _| ret(answer(e, A_HAS_EDITOR_ID)));
    e.register(0x005a_4910, |e, _| ret(answer(e, A_PLAYER_COUNT)));
    // `GetIsSexConditionFunction`: parameter 0 gives 1.0, 1 gives 0.0, 2 a NaN.
    e.register(0x0059_f3c0, |e, a| {
        let value = match a[1] {
            0 => 1.0,
            1 => 0.0,
            _ => f64::NAN,
        };
        e.mem.set_f64(a[3], value);
        ret(0)
    });
    // The description: the abbreviation, the string's text, the format (the first letters of the
    // words after the format) and the append (bounded).
    e.register(0x0066_eb00, |_, a| {
        ret(if a[0] == NO_ABBREVIATION {
            0
        } else {
            ABBREVIATION
        })
    });
    e.register(0x0040_8da0, |_, a| ret(a[0]));
    e.register(0x0040_6d00, |e, a| {
        let n = a[1].min(5);
        for k in 0..n.saturating_sub(1) {
            let word = a.get(3 + k as usize).copied().unwrap_or(0);
            e.mem.set_u8(a[0] + k, 0x40 | (word & 0x1f) as u8);
        }
        if n > 0 {
            e.mem.set_u8(a[0] + n - 1, 0);
        }
        ret(n)
    });
    e.register(0x0040_6d50, |e, a| {
        let mut end = 0;
        while end < a[1] && e.mem.u8(a[0] + end) != 0 {
            end += 1;
        }
        let mut k = 0;
        while end + 1 < a[1] {
            let b = e.mem.u8(a[2] + k);
            if b == 0 {
                break;
            }
            e.mem.set_u8(a[0] + end, b);
            end += 1;
            k += 1;
        }
        if end < a[1] {
            e.mem.set_u8(a[0] + end, 0);
        }
        ret(0)
    });
}

/// A form of `class` with an id, in the map when `mapped`.
fn form(e: &mut Engine, class: u32, id: u32, mapped: bool) -> u32 {
    let f = block(e, 0x40);
    e.mem.set_u32(f, vtable(class));
    e.mem.set_u32(f + FLAGS, 0);
    e.mem.set_u32(f + FORM_ID, id);
    e.mem.set_u32(f + 0x10, 0);
    e.mem.set_u32(f + 0x14, 0);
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

/// A perk entry of a kind (0 quest, 1 ability, 2 entry point, 3 the base) with its rank and
/// priority, no form, data or conditions.
fn entry(e: &mut Engine, kind: u32, rank: u32, priority: u32) -> u32 {
    let n = block(e, ENTRY_SIZE);
    e.mem.set_u32(n, REAL_VTABLES[kind as usize].0);
    e.mem.set_u8(n + RANK, rank as u8);
    e.mem.set_u8(n + PRIORITY, priority as u8);
    e.mem.set_u32(n + ENTRY_FORM, 0);
    e.mem.set_u32(n + STAGE, 0);
    e.mem.set_u32(n + CONDITIONS, 0);
    n
}

/// A condition item ([`ITEM_SIZE`]).
#[allow(clippy::too_many_arguments)] // The item's fields.
fn item(
    e: &mut Engine,
    operator: u32,
    or: u32,
    function: u32,
    first: u32,
    second: u32,
    value: f32,
    test: u32,
) -> u32 {
    let i = block(e, ITEM_SIZE);
    e.mem.set_u32(i, operator);
    e.mem.set_u32(i + 4, or);
    e.mem.set_u32(i + 8, function);
    e.mem.set_u32(i + 0xc, first);
    e.mem.set_u32(i + 0x10, second);
    e.mem.set_f32(i + 0x14, value);
    e.mem.set_u32(i + 0x18, test);
    i
}

/// A perk with its `DATA` bytes drawn, an empty condition list and entry list.
fn perk_form(e: &mut Engine, d: &mut Draw) -> u32 {
    let p = block(e, PERK_SIZE);
    e.mem.set_u32(p, vtable(PERK));
    e.mem.set_u8(p + 4, 0x56);
    e.mem.set_u32(p + FLAGS, 0);
    e.mem.set_u32(p + FORM_ID, 0x0000_0b01);
    e.mem.set_u32(p + 0x10, 0);
    e.mem.set_u32(p + 0x14, 0);
    e.mem.set_u32(p + PERK_DESCRIPTION, vtable(DESCRIPTION));
    for k in 0..5 {
        e.mem.set_u8(p + PERK_DATA + k, d.next(4) as u8);
    }
    for at in [PERK_CONDITIONS, PERK_ENTRIES] {
        e.mem.set_u32(p + at, 0);
        e.mem.set_u32(p + at + 4, 0);
    }
    p
}

/// An array of `count` empty conditions after its count word (a heap block).
fn conditions(e: &mut Engine, count: u32) -> u32 {
    let b = heap_block(e, 4 + 8 * count);
    e.mem.set_u32(b, count);
    for k in 0..2 * count {
        e.mem.set_u32(b + 4 + 4 * k, 0);
    }
    b + 4
}

/// An entry point entry with `count` conditions (each holding one item when `items`) and a
/// function data when `data`.
fn entry_point_entry(e: &mut Engine, count: u32, items: bool, data: bool) -> u32 {
    let n = entry(e, ENTRY_POINT_ENTRY, 1, 2);
    e.mem.set_u8(n + 8, 3);
    e.mem.set_u8(n + 9, 4);
    e.mem.set_u8(n + CONDITION_COUNT, count as u8);
    if count != 0 {
        let array = conditions(e, count);
        if items {
            for k in 0..count {
                let i = item(e, 0, 0, 0x10, k, 0, 0.0, 0);
                e.mem.set_u32(array + 8 * k, i);
            }
        }
        e.mem.set_u32(n + CONDITIONS, array);
    }
    if data {
        let d = block(e, 0x10);
        e.mem.set_u32(d, vtable(DATA));
        e.mem.set_u32(n + FUNCTION_DATA, d);
    }
    n
}

/// A file whose first chunk is the script's first, swapped when `swapped`, with the script set.
fn file(e: &mut Engine, chunks: &[(u32, u32, u32)], swapped: u32) -> u32 {
    for (i, (tag, size, bytes)) in (0u32..).zip(chunks.iter().chain(&[(0, 0, 0)])) {
        e.mem.set_u32(SCRIPT + 12 * i, *tag);
        e.mem.set_u32(SCRIPT + 12 * i + 4, *size);
        e.mem.set_u32(SCRIPT + 12 * i + 8, *bytes);
    }
    let f = block(e, 0x300);
    e.mem.set_u32(f + FILE_CHUNK_SIZE_AT, e.mem.u32(SCRIPT + 4));
    e.mem.set_u8(f + FILE_SWAPPED_AT, swapped as u8);
    f
}

/// The one-line bodies the natives do in place, which the translations call.
const IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type
    0x0040_77c0, // temporary
    0x0046_0140, // the list's first node
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's byte-swap byte
    0x0040_1500, // the big-endian byte
    0x0096_a2d0, // the empty list's
    0x0068_15c0, // the word at 0
    0x0082_56d0, // the list's empty test
    0x0046_0340, // flag 2
    0x0040_7a90, // the half swap
    0x0041_41e0, // the chunk header's swap
    0x0047_0650, // FORM::Endian
    0x0047_0bb0, // the record version
    0x0047_3070, // the record writer's buffer
    0x0047_3080, // and its size
    0x0047_3250, // the file's compile index
    0x0040_1020, // the memory manager (the reallocation's)
    0x0040_1080, // the word swap
    0x0047_c850, // the save/load stub
    0x0040_2d30, // the base component's constructor
    0x0047_c050, // the component collection's
];

/// The families the unit's calls reach, with the in-place bodies but `own` left out of the calls.
fn families(d: Diff, own: &[u32]) -> Diff {
    let ignored: Vec<u32> = IN_PLACE
        .iter()
        .copied()
        .filter(|a| !own.contains(a))
        .collect();
    d.family(&FORMS)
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
        .family(&SCRIPTS)
        .ignore_calls(&ignored)
}

/// What every Diff here shares ([`families`]).
trait Unit {
    /// For a function that calls none of the in-place bodies itself.
    fn unit(self) -> Diff;
    /// For a function that calls the in-place bodies `own` itself.
    fn calling(self, own: &[u32]) -> Diff;
}

impl Unit for Diff {
    fn unit(self) -> Diff {
        families(self, &[])
    }
    fn calling(self, own: &[u32]) -> Diff {
        families(self, own)
    }
}

// ---- `BGSPerkEntry` ----

#[test]
fn entry_construct() {
    Diff::new(entry!(0x005e_9530, perk::entry_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, ENTRY_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_copy() {
    Diff::new(entry!(0x005e_95b0, perk::entry_copy(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 7, 0xff]), Input::Of(&[0, 0x80])])
        .setup(|e, case| {
            world(e);
            let this = entry(e, QUEST_ENTRY, 1, 1);
            let other = entry(e, ABILITY_ENTRY, case.word(0), case.word(1));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_compare() {
    Diff::new(entry!(0x005e_95e0, perk::entry_compare(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[3, 4]), Input::Of(&[5, 6])])
        .setup(|e, case| {
            world(e);
            let this = entry(e, QUEST_ENTRY, 3, 5);
            let other = entry(e, QUEST_ENTRY, case.word(0), case.word(1));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn save_header() {
    Diff::new(entry!(0x005e_9620, perk::save_header(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 0x1ff]), Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            vec![entry(e, QUEST_ENTRY, 2, 9), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_end() {
    Diff::new(entry!(0x005e_9690, perk::save_end(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![entry(e, QUEST_ENTRY, 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_rank_and_priority() {
    Diff::new(entry!(0x005e_96b0, perk::set_rank_and_priority(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0x0003_0201, 0xfffe_fdfc])])
        .setup(|e, case| {
            world(e);
            let header = e.mem.alloc(4);
            e.mem.set_u32(header, case.word(0));
            vec![entry(e, QUEST_ENTRY, 9, 9), header]
        })
        .run()
        .assert_same();
}

#[test]
fn create_entry() {
    Diff::new(entry!(0x005e_96e0, perk::create_entry(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff]), Input::Flag])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_NEW_FAILS_AT, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

// ---- `BGSQuestPerkEntry` ----

#[test]
fn quest_entry_construct() {
    Diff::new(entry!(0x005e_9800, perk::quest_entry_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, ENTRY_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn quest_entry_destruct() {
    Diff::new(entry!(0x005e_9860, perk::quest_entry_destruct(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![entry(e, QUEST_ENTRY, 0, 0)]
        })
        .run()
        .assert_same();
}

/// `InitItem`'s cases: no id; an id the map holds as the class wanted; one it holds as a plain
/// form, the owner with an editor id or not; one it lacks.
const INIT_CASES: &[u32] = &[0, 1, 2, 3, 4];

/// An entry of `kind` whose form word is the id of a case of [`INIT_CASES`], and its owner.
fn init_item_args(e: &mut Engine, kind: u32, case: u32, wanted: u32) -> Vec<u32> {
    world(e);
    form(e, QUEST, ID_QUEST, true);
    form(e, SPELL, ID_SPELL, true);
    form(e, PLAIN, ID_PLAIN, true);
    let (id, named) = match case {
        0 => (0, 0),
        1 => (wanted, 0),
        2 => (ID_PLAIN, 1),
        3 => (ID_PLAIN, 0),
        _ => (ID_MISSING, 1),
    };
    set_answer(e, A_HAS_EDITOR_ID, named);
    let n = entry(e, kind, 0, 0);
    e.mem.set_u32(n + ENTRY_FORM, id);
    let owner = form(e, PLAIN, 0x0000_0c01, false);
    vec![n, owner]
}

#[test]
fn quest_entry_init_item() {
    Diff::new(entry!(0x005e_9880, perk::quest_entry_init_item(u32, u32)))
        .unit()
        .inputs(&[Input::Of(INIT_CASES)])
        .setup(|e, case| init_item_args(e, QUEST_ENTRY, case.word(0), ID_QUEST))
        .run()
        .assert_same();
}

#[test]
fn quest_entry_duplicate() {
    Diff::new(entry!(0x005e_9940, perk::quest_entry_duplicate(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 0x0400_0001]), Input::Of(&[0, 0xc8])])
        .setup(|e, case| {
            world(e);
            let n = entry(e, QUEST_ENTRY, 4, 6);
            e.mem.set_u32(n + ENTRY_FORM, case.word(0));
            e.mem.set_u8(n + STAGE, case.word(1) as u8);
            vec![n]
        })
        .run()
        .assert_same();
}

/// The compares' cases: 0 the same; 1 the other of another kind; 2 the ranks differ; 3 the forms
/// differ; 4 the stages differ.
const ENTRY_COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4];

fn entry_compare_args(e: &mut Engine, kind: u32, case: u32) -> Vec<u32> {
    world(e);
    let this = entry(e, kind, 2, 3);
    let other = entry(e, if case == 1 { (kind + 1) % 3 } else { kind }, 2, 3);
    for n in [this, other] {
        e.mem.set_u32(n + ENTRY_FORM, 0x0400_0002);
        e.mem.set_u32(n + STAGE, 0);
        e.mem.set_u8(n + STAGE, 10);
    }
    match case {
        2 => e.mem.set_u8(other + RANK, 7),
        3 => e.mem.set_u32(other + ENTRY_FORM, 0x0400_0003),
        4 => e.mem.set_u8(other + STAGE, 11),
        _ => {}
    }
    vec![this, other]
}

#[test]
fn quest_entry_compare() {
    Diff::new(entry!(0x005e_99f0, perk::quest_entry_compare(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(ENTRY_COMPARE_CASES)])
        .setup(|e, case| entry_compare_args(e, QUEST_ENTRY, case.word(0)))
        .run()
        .assert_same();
}

#[test]
fn quest_entry_save() {
    Diff::new(entry!(0x005e_9a70, perk::quest_entry_save(u32)))
        .unit()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            let n = entry(e, QUEST_ENTRY, 1, 2);
            if case.word(0) != 0 {
                let quest = form(e, QUEST, 0x0400_0004, false);
                e.mem.set_u32(n + ENTRY_FORM, quest);
            }
            e.mem.set_u32(n + STAGE, 0x0000_0033);
            vec![n]
        })
        .run()
        .assert_same();
}

/// The entry loads' scripts: `DATA` of the right size; of another; another chunk then `PRKF`;
/// another chunk ending the file.
fn entry_load_script(scenario: u32, size: u32) -> Vec<(u32, u32, u32)> {
    match scenario {
        0 => vec![(SIG_DATA, size, 0x0403_0201), (SIG_OTHER, 4, 0)],
        1 => vec![(SIG_DATA, size + 1, 0x0403_0201)],
        2 => vec![(SIG_OTHER, 4, 0), (SIG_PRKF, 0, 0), (SIG_DATA, size, 0)],
        _ => vec![(SIG_OTHER, 4, 0)],
    }
}

#[test]
fn quest_entry_load() {
    Diff::new(entry!(0x005e_9b00, perk::quest_entry_load(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            let f = file(e, &entry_load_script(case.word(0), 8), case.word(1));
            vec![entry(e, QUEST_ENTRY, 0, 0), f]
        })
        .run()
        .assert_same();
}

#[test]
fn quest_entry_apply() {
    Diff::new(entry!(0x005e_9ba0, perk::quest_entry_apply(u32, u32, u32)))
        .unit()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let n = entry(e, QUEST_ENTRY, 0, 0);
            if case.word(0) != 0 {
                let quest = form(e, QUEST, 0x0400_0005, false);
                e.mem.set_u32(n + ENTRY_FORM, quest);
            }
            e.mem.set_u8(n + STAGE, 0xf0);
            let actor = e.mem.u32(PLAYER);
            vec![n, actor, 1]
        })
        .run()
        .assert_same();
}

// ---- `BGSAbilityPerkEntry` ----

#[test]
fn ability_entry_construct() {
    Diff::new(entry!(0x005e_9bd0, perk::ability_entry_construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, ENTRY_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn ability_entry_init_item() {
    Diff::new(entry!(0x005e_9c00, perk::ability_entry_init_item(u32, u32)))
        .unit()
        .inputs(&[Input::Of(INIT_CASES)])
        .setup(|e, case| init_item_args(e, ABILITY_ENTRY, case.word(0), ID_SPELL))
        .run()
        .assert_same();
}

#[test]
fn ability_entry_duplicate() {
    Diff::new(entry!(0x005e_9cc0, perk::ability_entry_duplicate(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 0x0400_0006])])
        .setup(|e, case| {
            world(e);
            let n = entry(e, ABILITY_ENTRY, 4, 6);
            e.mem.set_u32(n + ENTRY_FORM, case.word(0));
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn ability_entry_compare() {
    Diff::new(entry!(0x005e_9d60, perk::ability_entry_compare(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| entry_compare_args(e, ABILITY_ENTRY, case.word(0)))
        .run()
        .assert_same();
}

#[test]
fn ability_entry_save() {
    Diff::new(entry!(0x005e_9dd0, perk::ability_entry_save(u32)))
        .unit()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            let n = entry(e, ABILITY_ENTRY, 1, 2);
            if case.word(0) != 0 {
                let spell = form(e, SPELL, 0x0400_0007, false);
                e.mem.set_u32(n + ENTRY_FORM, spell);
            }
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn ability_entry_load() {
    Diff::new(entry!(0x005e_9e20, perk::ability_entry_load(u32, u32) -> bool))
        .calling(&[0x0040_1080])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_ENDS_BY_NEXT, case.word(2));
            let f = file(e, &entry_load_script(case.word(0), 4), case.word(1));
            vec![entry(e, ABILITY_ENTRY, 0, 0), f]
        })
        .run()
        .assert_same();
}

/// An ability entry, with an ability when `with`, and the actor.
fn ability_args(e: &mut Engine, with: bool) -> Vec<u32> {
    world(e);
    let n = entry(e, ABILITY_ENTRY, 0, 0);
    if with {
        let spell = form(e, SPELL, 0x0400_0008, false);
        e.mem.set_u32(n + ENTRY_FORM, spell);
    }
    let actor = e.mem.u32(PLAYER);
    vec![n, actor, 1]
}

#[test]
fn ability_entry_apply() {
    Diff::new(entry!(
        0x005e_9ee0,
        perk::ability_entry_apply(u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Flag])
    .setup(|e, case| ability_args(e, case.word(0) != 0))
    .run()
    .assert_same();
}

#[test]
fn ability_entry_remove() {
    Diff::new(entry!(
        0x005e_9f20,
        perk::ability_entry_remove(u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Flag])
    .setup(|e, case| ability_args(e, case.word(0) != 0))
    .run()
    .assert_same();
}

// ---- `BGSEntryPointPerkEntry` ----

#[test]
fn entry_point_entry_construct() {
    Diff::new(entry!(
        0x005e_9f60,
        perk::entry_point_entry_construct(u32) -> u32
    ))
    .unit()
    .setup(|e, _| {
        world(e);
        vec![block(e, ENTRY_SIZE)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_function() {
    Diff::new(entry!(0x005e_9fb0, perk::entry_point_entry_function(u32) -> u8))
        .unit()
        .inputs(&[Input::Of(&[0, 0x7f, 0xff])])
        .setup(|e, case| {
            world(e);
            let n = entry(e, ENTRY_POINT_ENTRY, 0, 0);
            e.mem.set_u8(n + 9, case.word(0) as u8);
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_point_entry_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005e_9fd0,
        perk::entry_point_entry_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let with = case.word(1) != 0;
        vec![entry_point_entry(e, 2, false, with), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_destruct() {
    Diff::new(entry!(0x005e_a000, perk::entry_point_entry_destruct(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            vec![entry_point_entry(e, case.word(0), false, true)]
        })
        .run()
        .assert_same();
}

#[test]
fn check_condition_filters() {
    // The count asked for; the first filter a base form, a reference; the conditions' answers.
    Diff::new(entry!(
        0x005e_a060,
        perk::check_condition_filters(u32, u32, u32) -> bool
    ))
    .unit()
    .inputs(&[
        Input::Of(&[2, 1, 3]),
        Input::Of(&[BASE_FORM, REFERENCE]),
        Input::Of(&[3, 1, 2, 0]),
    ])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_PASSES, case.word(2));
        let n = entry_point_entry(e, 2, false, false);
        let first = form(e, case.word(1), 0x0400_0009, false);
        let second = form(e, BASE_FORM + REFERENCE - case.word(1), 0x0400_000a, false);
        let third = form(e, REFERENCE, 0x0400_000b, false);
        let filters = e.mem.alloc(12);
        for (k, f) in (0u32..).zip([first, second, third]) {
            e.mem.set_u32(filters + 4 * k, f);
        }
        vec![n, case.word(0), filters]
    })
    .run()
    .assert_same();
}

#[test]
fn clear_data() {
    Diff::new(entry!(0x005e_a230, perk::clear_data(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 2]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let n = entry_point_entry(e, case.word(0), case.word(2) != 0, case.word(1) != 0);
            vec![n]
        })
        .run()
        .assert_same();
}

#[test]
fn conditions_deleting_destructor() {
    Diff::new(entry!(
        0x005e_a2c0,
        perk::conditions_deleting_destructor(u32, u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[1, 3])])
    .setup(|e, case| {
        world(e);
        vec![conditions(e, case.word(1)), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_init_item() {
    Diff::new(entry!(
        0x005e_a330,
        perk::entry_point_entry_init_item(u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        let n = entry_point_entry(e, case.word(0), false, case.word(1) != 0);
        let owner = form(e, PLAIN, 0x0000_0c02, false);
        vec![n, owner]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_duplicate() {
    Diff::new(entry!(
        0x005e_a3a0,
        perk::entry_point_entry_duplicate(u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        world(e);
        vec![entry_point_entry(e, case.word(0), true, case.word(1) != 0)]
    })
    .run()
    .assert_same();
}

/// The entry point compare's cases: 0 the same; 1 another kind; 2 the ranks differ; 3 the entry
/// point, 4 the function, 5 the count differs; 6 only this one, 7 only the other has data; 8 the
/// datas differ; 9 a condition differs.
const ENTRY_POINT_COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];

#[test]
fn entry_point_entry_compare() {
    Diff::new(entry!(
        0x005e_a560,
        perk::entry_point_entry_compare(u32, u32) -> bool
    ))
    .unit()
    .inputs(&[Input::Of(ENTRY_POINT_COMPARE_CASES), Input::Of(&[0, 2])])
    .setup(|e, case| {
        world(e);
        let count = case.word(1);
        let (mine, theirs) = match case.word(0) {
            6 => (true, false),
            7 => (false, true),
            _ => (true, true),
        };
        let this = entry_point_entry(e, count, true, mine);
        let other = if case.word(0) == 1 {
            entry(e, QUEST_ENTRY, 1, 2)
        } else {
            entry_point_entry(e, count, true, theirs)
        };
        match case.word(0) {
            2 => e.mem.set_u8(other + RANK, 9),
            3 => e.mem.set_u8(other + 8, 9),
            4 => e.mem.set_u8(other + 9, 9),
            5 => e.mem.set_u8(other + CONDITION_COUNT, 9),
            8 => set_answer(e, A_DIFFERS, 4),
            9 => set_answer(e, A_DIFFERS, 2),
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_save() {
    Diff::new(entry!(0x005e_a6b0, perk::entry_point_entry_save(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(3) as u8);
            let n = entry_point_entry(e, case.word(0), case.word(1) != 0, case.word(2) != 0);
            vec![n]
        })
        .run()
        .assert_same();
}

/// The entry point load's scripts: 0 `DATA`, `PRKC`, `CTDA`, `EPFT`, `EPFD`, `SCTX`, another; 1
/// `DATA` of 4 bytes; 2 `CTDA` before any `DATA`; 3 `EPFD` before any `EPFT`; 4 `EPFT` of 2 bytes;
/// 5 `EPFT` of a type with no data; 6 `PRKF` first.
const ENTRY_POINT_LOADS: &[u32] = &[0, 1, 2, 3, 4, 5, 6];

fn entry_point_load_script(scenario: u32) -> Vec<(u32, u32, u32)> {
    match scenario {
        0 => vec![
            (SIG_DATA, 3, 0x0002_0503),
            (SIG_PRKC, 1, 1),
            (SIG_CTDA, 0x1c, 0),
            (SIG_EPFT, 1, 2),
            (SIG_EPFD, 8, 0),
            (SIG_SCTX, 4, 0),
            (SIG_OTHER, 4, 0),
        ],
        1 => vec![(SIG_DATA, 4, 0)],
        2 => vec![(SIG_CTDA, 0x1c, 0)],
        3 => vec![(SIG_EPFD, 4, 0)],
        4 => vec![(SIG_EPFT, 2, 1)],
        5 => vec![(SIG_EPFT, 1, 7)],
        _ => vec![(SIG_PRKF, 0, 0), (SIG_DATA, 3, 0)],
    }
}

#[test]
fn entry_point_entry_load() {
    Diff::new(entry!(
        0x005e_a790,
        perk::entry_point_entry_load(u32, u32) -> bool
    ))
    .unit()
    .inputs(&[Input::Of(ENTRY_POINT_LOADS), Input::Flag])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_ENDS_BY_NEXT, case.word(1));
        let f = file(e, &entry_point_load_script(case.word(0)), 0);
        vec![entry_point_entry(e, 0, false, false), f]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_apply() {
    Diff::new(entry!(
        0x005e_aa50,
        perk::entry_point_entry_apply(u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        world(e);
        let actor = e.mem.u32(PLAYER);
        vec![entry_point_entry(e, 0, false, false), actor, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn entry_point_entry_remove() {
    Diff::new(entry!(
        0x005e_aa80,
        perk::entry_point_entry_remove(u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        world(e);
        let actor = e.mem.u32(PLAYER);
        vec![entry_point_entry(e, 0, false, false), actor, case.word(0)]
    })
    .run()
    .assert_same();
}

// ---- `BGSPerk` ----

/// A perk with `count` entries of the kinds and ranks drawn, the conditions holding `conditions`
/// items.
fn perk_with(e: &mut Engine, d: &mut Draw, count: u32, conditions: u32) -> u32 {
    let p = perk_form(e, d);
    for _ in 0..count {
        let n = entry(e, d.next(3), d.next(3), d.next(3));
        append(e, p + PERK_ENTRIES, n);
    }
    for k in 0..conditions {
        let i = item(e, 0, 0, 0x46, k, 0, 0.0, 1);
        append(e, p + PERK_CONDITIONS, i);
    }
    p
}

#[test]
fn construct() {
    Diff::new(entry!(0x005e_aab0, perk::construct(u32) -> u32))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, PERK_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005e_ab80,
        perk::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .unit()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(1);
        let p = perk_with(e, &mut d, 2, 0);
        e.mem.set_u32(p + FLAGS, FLAG_TEMPORARY);
        vec![p, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn destruct() {
    Diff::new(entry!(0x005e_abb0, perk::destruct(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 2);
            let p = perk_with(e, &mut d, case.word(0), 0);
            e.mem.set_u32(p + FLAGS, FLAG_TEMPORARY);
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn set_defaults() {
    Diff::new(entry!(0x005e_ac70, perk::set_defaults(u32)))
        .unit()
        .setup(|e, _| {
            world(e);
            vec![block(e, PERK_SIZE)]
        })
        .run()
        .assert_same();
}

#[test]
fn clear_entries() {
    Diff::new(entry!(0x005e_aca0, perk::clear_entries(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 3);
            vec![perk_with(e, &mut d, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn init_item() {
    Diff::new(entry!(0x005e_ad20, perk::init_item(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 4);
            let p = perk_with(e, &mut d, case.word(0), 1);
            e.mem.set_u32(p + FLAGS, 8 * case.word(1));
            vec![p]
        })
        .run()
        .assert_same();
}

/// The perk load's scripts: 0 every chunk; 1 `DATA` of 3 bytes; 2 of 4; 3 of 6; 4 `PRKE` of 2
/// bytes; 5 `PRKE` of an unknown type; 6 `PRKE` whose entry's load fails; 7 the record not a perk.
const PERK_LOADS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];

fn perk_load_script(scenario: u32) -> Vec<(u32, u32, u32)> {
    match scenario {
        0 | 6 | 7 => vec![
            (SIG_EDID, 0x11, 0x4443_4241),
            (SIG_OBND, 0xc, 0),
            (SIG_FULL, 8, 0),
            (SIG_DESC, 4, 0),
            (SIG_ICON, 6, 0),
            (SIG_CTDA, 0x1c, 0),
            (SIG_DATA, 5, 0x0403_0201),
            (SIG_PRKE, 3, 0x0003_0102),
            (SIG_PRKE, 3, 0x0001_0200),
            (SIG_OTHER, 4, 0),
        ],
        1 => vec![(SIG_DATA, 3, 0x0009_0807)],
        2 => vec![(SIG_DATA, 4, 0x0a09_0807)],
        3 => vec![(SIG_DATA, 6, 0)],
        4 => vec![(SIG_PRKE, 2, 0)],
        _ => vec![(SIG_PRKE, 3, 0x0001_0105)],
    }
}

#[test]
fn load() {
    Diff::new(entry!(0x005e_ada0, perk::load(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(PERK_LOADS), Input::Flag])
        .setup(|e, case| {
            world(e);
            let scenario = case.word(0);
            set_answer(e, A_ENDS_BY_NEXT, case.word(1));
            set_answer(e, A_RECORD_TYPE, if scenario == 7 { 0x55 } else { 0x56 });
            set_answer(e, A_LOAD_FAILS, u32::from(scenario == 6));
            let f = file(e, &perk_load_script(scenario), 0);
            let mut d = Draw(scenario);
            vec![perk_form(e, &mut d), f]
        })
        .run()
        .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x005e_b0e0, perk::save(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            world(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            let mut d = Draw(case.word(0) + 5);
            vec![perk_with(e, &mut d, case.word(0), 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy() {
    // 0: the other no perk; 1 to 3: 0 to 2 entries.
    Diff::new(entry!(0x005e_b1b0, perk::copy(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(case.word(0) + 6);
            let this = perk_with(e, &mut d, 1, 0);
            let other = perk_with(e, &mut d, case.word(0).saturating_sub(1), 0);
            if case.word(0) == 0 {
                e.mem.set_u32(other, vtable(PLAIN));
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// What `compare` cases change: 0 nothing; 1 no perk; 2 to 6 a `DATA` byte; 7 the components; 8
/// the conditions; 9 one more entry; 10 an entry differs; 11 an empty entry slot on one side.
const COMPARE_CASES: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

#[test]
fn compare() {
    Diff::new(entry!(0x005e_b280, perk::compare(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(COMPARE_CASES)])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(7);
            let this = perk_with(e, &mut d, 2, 0);
            let other = perk_form(e, &mut d);
            for k in 0..5 {
                let b = e.mem.u8(this + PERK_DATA + k);
                e.mem.set_u8(other + PERK_DATA + k, b);
            }
            let mut node = this + PERK_ENTRIES;
            while node != 0 {
                let n = e.mem.u32(node);
                append(e, other + PERK_ENTRIES, n);
                node = e.mem.u32(node + 4);
            }
            match case.word(0) {
                1 => e.mem.set_u32(other, vtable(PLAIN)),
                k @ 2..=6 => {
                    let at = other + PERK_DATA + k - 2;
                    let b = e.mem.u8(at);
                    e.mem.set_u8(at, b ^ 1);
                }
                7 => set_answer(e, A_DIFFERS, 1),
                8 => set_answer(e, A_DIFFERS, 2),
                9 => {
                    let n = entry(e, 0, 0, 0);
                    append(e, other + PERK_ENTRIES, n);
                }
                10 => set_answer(e, A_DIFFERS, 8),
                11 => {
                    // This list's first entry gone, the other's second.
                    let first = e.mem.u32(this + PERK_ENTRIES);
                    e.mem.set_u32(this + PERK_ENTRIES, 0);
                    let n = entry(e, 1, 1, 1);
                    append(e, this + PERK_ENTRIES, n);
                    let second = e.mem.u32(other + PERK_ENTRIES + 4);
                    e.mem.set_u32(second, 0);
                    e.mem.set_u32(other + PERK_ENTRIES, first);
                }
                _ => {}
            }
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn add_entry() {
    // 0: a null entry; 1: one the list holds; 2: a new one.
    Diff::new(entry!(0x005e_b410, perk::add_entry(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(8);
            let p = perk_with(e, &mut d, 2, 0);
            let n = match case.word(0) {
                0 => 0,
                1 => e.mem.u32(e.mem.u32(p + PERK_ENTRIES + 4)),
                _ => entry(e, 1, 1, 1),
            };
            vec![p, n]
        })
        .run()
        .assert_same();
}

/// Two entries for the orders: ranks, priorities, kinds.
fn order_args(e: &mut Engine, rank: u32, priority: u32, kind: u32) -> Vec<u32> {
    world(e);
    let first = entry(e, 1, 1, 1);
    let second = entry(e, kind, rank, priority);
    vec![first, second]
}

#[test]
fn entry_order() {
    Diff::new(entry!(0x005e_b460, perk::entry_order(u32, u32) -> i32))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| order_args(e, case.word(0), case.word(1), case.word(2)))
        .run()
        .assert_same();
}

#[test]
fn entry_priority_order() {
    Diff::new(entry!(0x005e_b550, perk::entry_priority_order(u32, u32) -> i32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| order_args(e, case.word(0), case.word(1), 1))
        .run()
        .assert_same();
}

#[test]
fn player_sex_matches() {
    // Playable or not; the items: a sex test passing, one failing, another function, an empty
    // node before them.
    Diff::new(entry!(0x005e_b5e0, perk::player_sex_matches(u32) -> u8))
        .unit()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(9);
            let p = perk_form(e, &mut d);
            e.mem.set_u8(p + 0x3b, case.word(0) as u8);
            let list = p + PERK_CONDITIONS;
            let other = item(e, 0, 0, 0x47, 0, 0, 0.0, 0);
            let pass = item(e, 0, 0, 0x46, 0, 0, 0.0, 1);
            let fail = item(e, 0, 0, 0x46, 0, 0, 0.0, 0);
            match case.word(1) {
                0 => [other, pass].iter().for_each(|i| append(e, list, *i)),
                1 => [pass, fail, pass].iter().for_each(|i| append(e, list, *i)),
                2 => [fail, other].iter().for_each(|i| append(e, list, *i)),
                _ => {
                    let empty = e.mem.alloc(8);
                    e.mem.set_u32(empty, 0);
                    e.mem.set_u32(empty + 4, 0);
                    e.mem.set_u32(list, pass);
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node, 0);
                    e.mem.set_u32(node + 4, empty);
                    e.mem.set_u32(list + 4, node);
                }
            }
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn condition_function() {
    Diff::new(entry!(0x005e_b680, perk::condition_function(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0x46, 0xffff_8001])])
        .setup(|e, case| {
            world(e);
            vec![item(e, 0, 0, case.word(0), 0, 0, 0.0, 0)]
        })
        .run()
        .assert_same();
}

/// The player's teammates: `count` plain forms.
fn teammates(e: &mut Engine, count: u32) {
    let player = e.mem.u32(PLAYER);
    e.mem.set_u32(player + 0x5fc, 0);
    e.mem.set_u32(player + 0x600, 0);
    for k in 0..count {
        let t = form(e, PLAIN, 0x0600_0000 + k, false);
        append(e, player + 0x5fc, t);
    }
}

#[test]
fn apply_ranks() {
    // The first rank (1 matches the rank-0 entry, 0x103's low byte the rank-2 entries), the second
    // (with first rank 1, 2 matches the rank-1 entry; 0x103's low byte the rank-2 entries), the
    // flag, the player's count, the teammates, and JIP's G12 seam at `0x5EB79B`: 0 not installed,
    // 1 installed and answering, 2 installed and not answering.
    Diff::new(entry!(
        0x005e_b6a0,
        perk::apply_ranks(u32, u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[1, 0x103, 5]),
        Input::Of(&[2, 3, 0x103]),
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[1, 0, 0xffff_ffff]),
        Input::Of(&[2, 0]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        world(e);
        set_answer(e, A_PLAYER_COUNT, case.word(3));
        if case.word(5) != 0 {
            e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
        }
        match case.word(5) {
            1 => e.on_site_for_test(0x005e_b79b, |_, _| Some(0)),
            2 => e.on_site_for_test(0x005e_b79b, |_, _| None),
            _ => {}
        }
        let mut d = Draw(10);
        let p = perk_form(e, &mut d);
        // (kind, rank): ranks + 1 of 1, 2, 3 and 3; the player's kind (2) first and third.
        for (kind, rank) in [(2, 0), (1, 1), (2, 2), (0, 2)] {
            let n = entry(e, kind, rank, 0);
            append(e, p + PERK_ENTRIES, n);
        }
        teammates(e, case.word(4));
        let actor = form(e, ACTOR, 0x0600_0100, false);
        vec![p, actor, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn teammate_list() {
    Diff::new(entry!(0x005e_b7e0, perk::teammate_list(u32) -> u32))
        .unit()
        .inputs(&[Input::Word])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn apply_entries() {
    Diff::new(entry!(0x005e_b800, perk::apply_entries(u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[1, 0, 0xffff_ffff]),
            Input::Of(&[2, 0]),
        ])
        .setup(|e, case| {
            world(e);
            set_answer(e, A_PLAYER_COUNT, case.word(1));
            let mut d = Draw(11);
            let p = perk_with(e, &mut d, 4, 0);
            teammates(e, case.word(2));
            let actor = form(e, ACTOR, 0x0600_0101, false);
            vec![p, actor, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn entry_of_rank() {
    // The rank asked for; 3 entries, or an empty first node.
    Diff::new(entry!(0x005e_b900, perk::entry_of_rank(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[1, 2, 3, 0x101, 9]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(12);
            let p = perk_with(e, &mut d, 3, 0);
            if case.word(1) == 0 {
                e.mem.set_u32(p + PERK_ENTRIES, 0);
            }
            vec![p, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_rank_entries() {
    Diff::new(entry!(
        0x005e_b980,
        perk::remove_rank_entries(u32, u32, u32, u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[1, 2, 3, 0x102]), Input::Of(&[0, 1, 0x101])])
    .setup(|e, case| {
        world(e);
        let mut d = Draw(13);
        let p = perk_with(e, &mut d, 5, 0);
        let actor = form(e, ACTOR, 0x0600_0102, false);
        vec![p, actor, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn is_attainable() {
    // The sex items' parameters (1.0, 0.0, a NaN; none), with another function between.
    Diff::new(entry!(0x005e_ba00, perk::is_attainable(u32, u32) -> bool))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(14);
            let p = perk_form(e, &mut d);
            let list = p + PERK_CONDITIONS;
            for parameter in [case.word(0), case.word(1)] {
                let function = if parameter == 3 { 0x47 } else { 0x46 };
                let i = item(e, 0, 0, function, parameter, 0, 0.0, 0);
                append(e, list, i);
                let other = item(e, 0, 0, 0x10, 2, 0, 0.0, 0);
                append(e, list, other);
            }
            let actor = form(e, ACTOR, 0x0600_0103, false);
            vec![p, actor]
        })
        .run()
        .assert_same();
}

/// The description's condition items, by scenario: actor value tests with each operator, the
/// "or" flag, a value adjusted to 0, the skipped and the unabbreviated values, a location with a
/// number, without, and none, another function.
fn description_items(e: &mut Engine, list: u32, scenario: u32) {
    let location = block(e, 0x20);
    e.mem.set_cstr(location + 0x18, b"loc");
    let items: Vec<u32> = match scenario {
        0 => vec![],
        1 => vec![
            item(e, 0, 1, 0x1ef, 1, 0, 50.0, 0),
            item(e, 2, 0, 0x1ef, 2, 0, 6.0, 0),
            item(e, 4, 1, 0x1ef, 3, 0, 7.75, 0),
            item(e, 5, 0, 0x1ef, 4, 0, -2.5, 0),
            item(e, 3, 0, 0x1ef, 6, 0, 9.0, 0),
        ],
        2 => vec![
            item(e, 2, 0, 0x1ef, 1, 0, 1.0, 0),
            item(e, 0, 0, 0x1ef, 0x17, 0, 3.0, 0),
            item(e, 0, 0, 0x1ef, NO_ABBREVIATION, 0, 3.0, 0),
            item(e, 5, 0, 0x1ef, 1, 0, -1.0, 0),
            item(e, 0, 0, 0x1ef, 1, 0, 4.0, 0),
        ],
        _ => vec![
            item(e, 0, 0, 0x1c1, location, 3, 0.0, 0),
            item(e, 0, 0, 0x1c1, location, 0, 0.0, 0),
            item(e, 0, 0, 0x1c1, 0, 0, 0.0, 0),
            item(e, 0, 0, 0x10, 0, 0, 0.0, 0),
            item(e, 0, 0, 0x1c1, location, 0xffff_ffff, 0.0, 0),
        ],
    };
    for i in items {
        append(e, list, i);
    }
}

#[test]
fn build_description() {
    // The scenario ([`description_items`]); the ranks (a long heading above 1); the buffer's size.
    Diff::new(entry!(0x005e_bac0, perk::build_description(u32, u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 2]),
            Input::Of(&[0x100, 12]),
        ])
        .setup(|e, case| {
            world(e);
            let mut d = Draw(15);
            let p = perk_form(e, &mut d);
            e.mem.set_u8(p + 0x39, case.word(1) as u8);
            description_items(e, p + PERK_CONDITIONS, case.word(0));
            let buffer = e.mem.alloc(0x100);
            e.mem.set_u8(buffer, 0);
            vec![p, buffer, case.word(2)]
        })
        .run()
        .assert_same();
}
