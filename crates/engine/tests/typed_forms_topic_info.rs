//! The differential test of `TESTopicInfo`'s unit (`engine_typed::forms::topic_info`) against its
//! translations.
//!
//! The natives the unit calls run as themselves: `TESForm`'s (the file, the form map lookup, the
//! compile index, the constructor and destructor, the flag setters), the condition list's, the
//! allocator and `__RTDynamicCast` (over RTTI records the world builds), the free, the list and
//! array natives and the one-line getters of the other families. The form map is a real map whose
//! hash and key test are stand-ins. What stands in: the allocator's memory manager (failing on the
//! call a case names), the responses' own functions, the strings, `sprintf` and the logs, the file
//! reads (a list of chunks per file), the topic's arrays and lists, the list node functions, the
//! scripts, the conditions' load, test and copy, and the vtable slots (each answering a word the
//! case sets).

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::typed::leaf;
use engine_typed::ai::AI;
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::draw_f::DRAW_F;
use engine_typed::extra_data::EXTRA_DATA;
use engine_typed::forms::{topic_info, FORMS};
use engine_typed::game_update::GAME_UPDATE;
use engine_typed::interface::INTERFACE;
use engine_typed::magic::MAGIC;
use engine_typed::multibound::MULTIBOUND;
use engine_typed::scene::SCENE;
use engine_typed::scripts::SCRIPTS;
use rtti_records::Rtti;

/// The test's own words: the allocator's count and the call that fails, the stand-ins' answers.
const CONTROL: u32 = 0x0300_0000;
const NEW_COUNT: u32 = CONTROL;
const NEW_FAILS_AT: u32 = CONTROL + 4;
const ANSWER_B20: u32 = CONTROL + 8;
const ANSWER_B40: u32 = CONTROL + 0xc;
const ANSWER_INSERT: u32 = CONTROL + 0x10;
const ANSWER_HAS_SCRIPTS: u32 = CONTROL + 0x14;
const ANSWER_PROCESS: u32 = CONTROL + 0x18;
const ANSWER_AEF0: u32 = CONTROL + 0x1c;
const ANSWER_LOADED: u32 = CONTROL + 0x20;
const IS_TRUE_CALLS: u32 = CONTROL + 0x24;
/// The condition test's answers, one per call.
const IS_TRUE_ANSWERS: u32 = CONTROL + 0x28;
/// Each vtable slot's answer (`SLOT_ANSWERS + slot`).
const SLOT_ANSWERS: u32 = CONTROL + 0x1000;
/// The vtables, one per class (`VTABLES + 0x400 * class`, the locator in the word before).
const VTABLES: u32 = CONTROL + 0x2004;
const SLOT_FN: u32 = 0x00ff_4000;
const SLOTS: [u32; 12] = [
    8, 0x3c, 0x48, 0xc4, 0xc8, 0xf0, 0xfc, 0x100, 0x110, 0x130, 0x138, 0x2c,
];
/// The form map, its vtable (hash, key test) and its 8 buckets.
const MAP: u32 = CONTROL + 0x8000;
const MAP_VTABLE: u32 = CONTROL + 0x8100;
const MAP_TABLE: u32 = CONTROL + 0x8200;
const MAP_FN: u32 = 0x00ff_5000;
const RTTI_AREA: u32 = 0x0301_0000;

/// The classes the RTTI records give.
const PLAIN: u32 = 0;
const TOPIC: u32 = 1;
const INFO: u32 = 2;
const SPEAKER: u32 = 3;
const KIND_A: u32 = 4;
const KIND_B: u32 = 5;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_TOPIC: u32 = 0x0118_4720;
const TYPE_TES_TOPIC_INFO: u32 = 0x0118_4738;
const TYPE_SPEAKER: u32 = 0x0118_46e8;
const TYPE_KIND_A: u32 = 0x0118_61dc;
const TYPE_KIND_B: u32 = 0x0119_a554;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;

/// A form's size here and the test's own fields past an info's: the owner topic `GetOwnerTopic`
/// answers, a topic's quest and holder, the answer of `004013e0`.
const FORM_SIZE: u32 = 0x100;
const OWNER_TOPIC: u32 = 0x50;
const QUEST: u32 = 0x54;
const HOLDER: u32 = 0x58;
const FLAG_TEST: u32 = 0x5c;

/// The unit's globals.
const SHARED_RESPONSES: u32 = 0x011c_c07c;
const SHARED_RESPONSES_INFO: u32 = 0x011c_bf3c;
const RESULT_SCRIPTS: u32 = 0x011c_bf60;
const RESULT_SCRIPTS_INFO: u32 = 0x011c_bf40;
const CURRENT_TOPIC: u32 = 0x011c_beb0;
const VALUE_HOLDER: u32 = 0x011d_0dc8;
const PLAYER: u32 = 0x011d_ea3c;
const CONDITION_VTABLE_WORD: u32 = 0x0118_7020;
const CONDITION_FUNCTION_WORD: u32 = 0x0118_7344;
/// `TESForm`'s globals: the form count, the checked table, the form map.
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_TABLE_CHECKED: u32 = 0x011c_54b8;
const FORM_MAP: u32 = 0x011c_54c0;

/// The chunk tags.
const TRDT: u32 = 0x5444_5254;
const NAM1: u32 = 0x314d_414e;
const SNAM: u32 = 0x4d41_4e53;
const LNAM: u32 = 0x4d41_4e4c;
const CTDA: u32 = 0x4144_5443;
const PNAM: u32 = 0x4d41_4e50;
const DATA: u32 = 0x4154_4144;
const NAME: u32 = 0x454d_414e;
const QSTI: u32 = 0x4954_5351;
const TCLT: u32 = 0x544c_4354;
const TCLF: u32 = 0x464c_4354;
const TCFU: u32 = 0x5546_4354;
const RNAM: u32 = 0x4d41_4e52;
const KNAM: u32 = 0x4d41_4e4b;
const ANAM: u32 = 0x4d41_4e41;
const DNAM: u32 = 0x4d41_4e44;
const SCHR: u32 = 0x5248_4353;
const SCDA: u32 = 0x4144_4353;
const SLSD: u32 = 0x4453_4c53;
const SCRO: u32 = 0x4f52_4353;
const SCRV: u32 = 0x5652_4353;
const SCVR: u32 = 0x5256_4353;
const NEXT: u32 = 0x5458_454e;

/// The ids in the form map (a chunk's raw id `0x0100_0xxx` becomes `0x0500_0xxx` with the file's
/// compile index 5): an idle, a topic, an info, a speaker, the two classes of +0x40, a plain form.
const ID_IDLE: u32 = 0x0500_0901;
const ID_TOPIC: u32 = 0x0500_0902;
const ID_INFO: u32 = 0x0500_0903;
const ID_SPEAKER: u32 = 0x0500_0904;
const ID_KIND_A: u32 = 0x0500_0905;
const ID_KIND_B: u32 = 0x0500_0906;
const ID_PLAIN: u32 = 0x0500_0907;
/// A raw id nothing answers.
const RAW_MISSING: u32 = 0x0100_0999;
/// A missing id in the low range, which the compile index leaves alone: the removal after a
/// found node looks the indexed id up by value, so only such an id is taken out (with an id the
/// index changes the exe's walk never ends).
const LOW_MISSING: u32 = 0x0000_0777;
/// The raw form of each id above.
const fn raw(id: u32) -> u32 {
    id & 0x00ff_ffff | 0x0100_0000
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

/// `len` bytes from `at` set to `byte`.
fn fill(e: &mut Engine, at: u32, len: u32, byte: u8) {
    for i in 0..len {
        e.mem.set_u8(at + i, byte);
    }
}

fn vtable(class: u32) -> u32 {
    VTABLES + 0x400 * class
}

fn slot_answer<const S: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(SLOT_ANSWERS + S))
}

fn set_slot(e: &mut Engine, slot: u32, value: u32) {
    e.mem.set_u32(SLOT_ANSWERS + slot, value);
}

/// `BSSimpleList`'s removal of the first node: the next node's item and next move up.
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

/// The file's current chunk (tag and value), or none past its end.
fn chunk(e: &Engine, file: u32) -> Option<(u32, u32)> {
    let at = e.mem.u32(file + 4);
    if at >= e.mem.u32(file + 8) {
        return None;
    }
    let entry = e.mem.u32(file) + 8 * at;
    Some((e.mem.u32(entry), e.mem.u32(entry + 4)))
}

/// The world every case starts from: the pages, the stand-ins, the RTTI records, the form map.
fn world(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0104_c000,
        0x0104_d000,
        0x0118_7000,
        0x011c_3000,
        0x011c_5000,
        0x011c_b000,
        0x011c_c000,
        0x011d_0000,
        0x011d_d000,
        0x011d_e000,
        0x011f_6000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(CONTROL, 0x1_0000);
    e.mem.set_u32(FORM_COUNT, 5);
    e.mem.set_u8(FORM_TABLE_CHECKED, 1);
    e.mem.set_u32(CONDITION_VTABLE_WORD, 0x0101_1500);
    e.mem.set_u32(CONDITION_FUNCTION_WORD, 0x4a);

    // The vtables and their RTTI records.
    Rtti::name_types(
        e,
        &[
            TYPE_TES_FORM,
            TYPE_TES_TOPIC,
            TYPE_TES_TOPIC_INFO,
            TYPE_SPEAKER,
            TYPE_KIND_A,
            TYPE_KIND_B,
            TYPE_TES_OBJECT_REFR,
        ],
    );
    let mut rtti = Rtti::new(e, RTTI_AREA, 0x1000);
    for (class, finds) in [
        (PLAIN, 0),
        (TOPIC, TYPE_TES_TOPIC),
        (INFO, TYPE_TES_TOPIC_INFO),
        (SPEAKER, TYPE_SPEAKER),
        (KIND_A, TYPE_KIND_A),
        (KIND_B, TYPE_KIND_B),
    ] {
        let found: &[(u32, u32)] = if finds == 0 { &[] } else { &[(finds, 0)] };
        let locator = rtti.class(e, found, &[TYPE_TES_FORM]);
        Rtti::give(e, vtable(class), locator);
        for slot in SLOTS {
            e.mem.set_u32(vtable(class) + slot, SLOT_FN + slot);
        }
    }
    e.register(SLOT_FN + 8, slot_answer::<8>);
    e.register(SLOT_FN + 0x2c, slot_answer::<0x2c>);
    e.register(SLOT_FN + 0x3c, slot_answer::<0x3c>);
    e.register(SLOT_FN + 0x48, slot_answer::<0x48>);
    e.register(SLOT_FN + 0xc4, slot_answer::<0xc4>);
    e.register(SLOT_FN + 0xc8, slot_answer::<0xc8>);
    e.register(SLOT_FN + 0xf0, slot_answer::<0xf0>);
    e.register(SLOT_FN + 0xfc, slot_answer::<0xfc>);
    e.register(SLOT_FN + 0x100, slot_answer::<0x100>);
    e.register(SLOT_FN + 0x110, slot_answer::<0x110>);
    e.register(SLOT_FN + 0x130, slot_answer::<0x130>);
    e.register(SLOT_FN + 0x138, slot_answer::<0x138>);

    // The form map: `this`, then the key; 8 buckets by the key's low bits.
    e.mem.set_u32(MAP, MAP_VTABLE);
    e.mem.set_u32(MAP + 4, 8);
    e.mem.set_u32(MAP + 8, MAP_TABLE);
    e.mem.set_u32(MAP_VTABLE + 4, MAP_FN + 4);
    e.mem.set_u32(MAP_VTABLE + 8, MAP_FN + 8);
    e.register(MAP_FN + 4, |_, a| ret(a[1] & 7));
    e.register(MAP_FN + 8, |_, a| ret(u32::from(a[1] == a[2])));
    e.mem.set_u32(FORM_MAP, MAP);

    stand_ins(e);
    crt_printf(e);
}

/// The C runtime's area: its thread block and locale info; the FLS getter the TLS slot holds.
const CRT_AREA: u32 = 0x0304_0000;
const CRT_THREAD_BLOCK: u32 = CRT_AREA;
const CRT_LOCALE_INFO: u32 = CRT_AREA + 0x400;
const CRT_FLS_GETTER: u32 = 0x00ff_e000;

/// What `sprintf` reads: the thread block (`TlsGetValue` answers the FLS getter, which hands out
/// the block; its locale info the global one), LIBCMT's `__lookuptable` (each character's class in
/// the low nibble at `010f3080`, each class and state's next state in the high nibble at
/// `010f30a0`), the null text, and the unit's formats: texts of the test's own with the exe's
/// conversions. The topic's and quest's names (slots 0x130 and 0x138) are texts at `0104d000`
/// and `0104d100`.
fn crt_printf(e: &mut Engine) {
    for page in [0x011c_1000, 0x011c_2000, CRT_AREA, 0x010f_3000] {
        e.map(page, 0x1000);
    }
    e.register(0x00fd_f044, |_, _| ret(CRT_FLS_GETTER));
    e.register(CRT_FLS_GETTER, |_, _| ret(CRT_THREAD_BLOCK));
    e.register(0x00fd_f094, |_, _| ret(0));
    e.register(0x00fd_f1dc, |_, _| ret(0));
    e.mem.set_u32(CRT_THREAD_BLOCK + 0x6c, CRT_LOCALE_INFO);
    e.mem.set_u32(CRT_THREAD_BLOCK + 0x70, 2);
    e.mem.set_u32(0x011c_23f8, CRT_LOCALE_INFO);
    e.mem
        .set_u32(CRT_LOCALE_INFO + 0xc8, CRT_LOCALE_INFO + 0x100);
    let classes: [(&[u8], u8); 8] = [
        (b" #+-", 6),
        (b"%", 1),
        (b"*", 3),
        (b".", 2),
        (b"0", 4),
        (b"123456789", 5),
        (b"FILNhlw", 7),
        (b"ACEGSXZacdefginopsux", 8),
    ];
    let next: [[u8; 8]; 9] = [
        [0, 0, 0, 0, 0, 0, 0, 0],
        [1, 0, 0, 0, 0, 0, 0, 1],
        [0, 4, 4, 4, 0, 0, 0, 0],
        [0, 3, 3, 0, 5, 0, 0, 0],
        [0, 2, 2, 3, 5, 5, 0, 0],
        [0, 3, 3, 3, 5, 5, 0, 0],
        [0, 2, 2, 0, 0, 0, 0, 0],
        [0, 6, 6, 6, 6, 6, 6, 0],
        [0, 7, 7, 7, 7, 7, 7, 0],
    ];
    for (characters, class) in classes {
        for c in characters {
            let at = 0x010f_3080 + u32::from(*c);
            e.mem.set_u8(at, e.mem.u8(at) | class);
        }
    }
    for (class, row) in (0u32..).zip(next) {
        for (state, value) in (0u32..).zip(row) {
            let at = 0x010f_30a0 + class * 8 + state;
            e.mem.set_u8(at, e.mem.u8(at) | value << 4);
        }
    }
    e.mem.set_u32(0x011c_1de8, CRT_LOCALE_INFO + 0x320);
    e.mem.set_cstr(CRT_LOCALE_INFO + 0x320, b"(null)");
    e.mem.set_cstr(0x0104_cae0, b"I%08X %s Q%s %08x T%s %08x");
    e.mem.set_cstr(0x0104_d598, b"I%08X %s");
    e.mem.set_cstr(0x0104_d75c, b"T%s %08X");
    e.mem.set_cstr(0x0104_d748, b"Q%s %08X");
    e.mem.set_cstr(0x0104_d738, b"R%s");
    e.mem.set_cstr(0x0104_d000, b"topic");
    e.mem.set_cstr(0x0104_d100, b"quest");
    e.mem.set_cstr(0x0101_1584, b"");
}

/// The stand-ins for the callees by address.
fn stand_ins(e: &mut Engine) {
    // The memory manager's allocate and free.
    e.register(0x00aa_3e40, |e, a| {
        let count = e.mem.u32(NEW_COUNT) + 1;
        e.mem.set_u32(NEW_COUNT, count);
        if count == e.mem.u32(NEW_FAILS_AT) {
            return ret(0);
        }
        ret(e.mem.alloc(a[1].max(4)))
    });
    e.register(0x00aa_4060, |_, _| ret(0));
    // The responses: constructor, destructor, copy, load, `InitItem`, text.
    e.register(0x0061_6ce0, |e, a| {
        e.mem.zero(a[0], 0x2c);
        ret(a[0])
    });
    e.register(0x0061_6dc0, |e, a| {
        e.mem.set_u32(a[0] + 0x18, 0xdead);
        ret(0)
    });
    e.register(0x0061_74d0, |e, a| {
        if a[0] != 0 {
            let text = e.mem.u32(a[1] + 0x18);
            e.mem.set_u32(a[0] + 0x18, text);
        }
        ret(a[0])
    });
    e.register(0x0061_7530, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x18, a[1]);
        }
        ret(0)
    });
    e.register(0x0061_7580, |e, a| {
        if a[0] != 0 {
            e.mem.set_u32(a[0] + 0x1c, a[1]);
        }
        ret(0)
    });
    e.register(0x0061_6de0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    // The strings: set, append, constructor, destructor; `sprintf` and the string's printf.
    e.register(0x0040_37f0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0040_4820, |e, a| {
        let hash = e.mem.u32(a[0] + 4).rotate_left(5) ^ a[1];
        e.mem.set_u32(a[0] + 4, hash);
        ret(a[0])
    });
    e.register(0x0040_37b0, |e, a| {
        e.mem.zero(a[0], 8);
        ret(a[0])
    });
    e.register(0x0040_37d0, |_, _| ret(0));
    // The string's printf (`sprintf` is the C runtime's and runs as itself, [`crt_printf`]).
    e.register(0x0040_6f60, |_, _| ret(0));
    e.register(0x005b_5e40, |_, _| ret(0));
    // The file: its chunks at +0 (tag, value), the position, the count; the offset's answer, the
    // record's form type, optimized, the record's offset, the index file.
    e.register(0x0047_39b0, |_, a| ret(a[0]));
    e.register(0x0047_23a0, |e, a| ret(e.mem.u32(a[0] + 0xc)));
    e.register(0x0047_2660, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(0x0047_1ca0, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register(0x0046_7bb0, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(0x0047_1a10, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register(0x0047_26b0, |e, a| {
        ret(chunk(e, a[0]).map_or(0, |(tag, _)| tag))
    });
    e.register(0x0047_26f0, |e, a| {
        let at = e.mem.u32(a[0] + 4) + 1;
        e.mem.set_u32(a[0] + 4, at);
        ret(u32::from(at < e.mem.u32(a[0] + 8)))
    });
    e.register(0x0047_27f0, |e, a| {
        let value = chunk(e, a[0]).map_or(0, |(_, value)| value);
        e.mem.set_u32(a[1], value);
        ret(1)
    });
    e.register(0x0047_2890, |e, a| {
        let value = chunk(e, a[0]).map_or(0, |(_, value)| value);
        e.mem.set_u32(a[1], value);
        ret(1)
    });
    e.register(0x0047_2f60, |_, _| ret(0));
    // The info's getters and setters.
    e.register(0x0061_9a70, |e, a| ret(u32::from(e.mem.u16(a[0] + 0x20))));
    e.register(0x0061_9b20, |e, _| ret(e.mem.u32(ANSWER_B20)));
    e.register(0x0061_9b40, |e, _| ret(e.mem.u32(ANSWER_B40)));
    e.register(0x0061_a310, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + OWNER_TOPIC)
        })
    });
    e.register(0x0061_9d00, |e, a| ret(e.mem.u32(a[0] + QUEST)));
    e.register(0x0061_9c50, |e, a| ret(e.mem.u32(a[0] + HOLDER)));
    e.register(0x0071_7e50, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x0061_bdc0, |_, _| ret(0));
    e.register(0x0061_9fe0, |_, _| ret(0));
    e.register(0x0040_13e0, |e, a| ret(e.mem.u32(a[0] + FLAG_TEST)));
    e.register(0x0061_9820, |e, _| ret(e.mem.u32(ANSWER_INSERT)));
    e.register(0x004f_15a0, |e, a| {
        e.mem.set_u8(a[0] + 4, a[1] as u8);
        ret(0)
    });
    e.register(0x0087_ce80, |_, _| ret(0));
    e.register(0x008d_8040, |e, a| {
        e.mem.set_u32(a[0] + 0x44, a[1]);
        ret(0)
    });
    e.register(0x0067_3400, |e, a| {
        e.mem.set_u32(a[0] + 0x48, a[1]);
        ret(0)
    });
    e.register(0x0061_f340, |e, a| {
        e.mem.set_u16(a[0] + 0x20, a[1] as u16);
        ret(0)
    });
    e.register(0x0063_9b40, |e, a| ret(e.mem.u32(a[0] + 0x3c)));
    e.register(0x009e_32d0, |e, a| ret(e.mem.u32(a[0] + 0x38)));
    // The conversation data's clear: its three lists emptied (`00470470` on +8, +0 and +0x10).
    e.register(0x0061_c330, |e, a| {
        for offset in [8, 0, 0x10] {
            e.call(0x0047_0470, &[a[0] + offset]);
        }
        ret(0)
    });
    // The lists: a node's removal, the removal after a node, the append.
    e.register(0x0063_f7b0, |e, a| {
        pop_node(e, a[0]);
        ret(0)
    });
    e.register(0x0090_5330, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next != 0 && e.mem.u32(next) == e.mem.u32(a[1]) {
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(a[0] + 4, after);
        }
        ret(0)
    });
    e.register(0x0090_5820, |e, a| {
        append(e, a[0], a[1]);
        ret(0)
    });
    e.register(0x0040_5430, |_, _| ret(0));
    // The conditions: load, `InitItem`, the test (answers in turn), a second object's, the copy;
    // the condition item's deleting destructor.
    e.register(0x0068_0960, |_, _| ret(0));
    e.register(0x0068_0a20, |_, _| ret(0));
    e.register(0x0068_0c60, |e, _| {
        let n = e.mem.u32(IS_TRUE_CALLS);
        e.mem.set_u32(IS_TRUE_CALLS, n + 1);
        ret(e.mem.u32(IS_TRUE_ANSWERS + 4 * n.min(3)))
    });
    e.register(0x005f_5760, |_, a| ret(a[0] + 0x18));
    e.register(0x0068_0a70, |_, _| ret(0));
    e.register(0x007b_3fa0, |_, _| ret(0));
    // The scripts.
    e.register(0x005a_a0f0, |e, a| {
        e.mem.zero(a[0], 0x5c);
        ret(a[0])
    });
    e.register(0x005a_a420, |_, a| ret(a[0]));
    e.register(0x005a_a1a0, |_, _| ret(0));
    e.register(0x005a_ae70, |_, _| ret(0));
    e.register(0x005a_b400, |_, _| ret(0));
    e.register(0x0050_0910, |e, a| {
        e.mem.zero(a[0], 0x10);
        ret(a[0])
    });
    e.register(0x005e_28b0, |e, a| {
        e.mem.zero(a[0], 0x20);
        ret(a[0])
    });
    e.register(0x005e_2a20, |_, _| ret(0));
    e.register(0x005d_43e0, |_, a| ret(a[0] + 0x4c));
    e.register(0x005d_43c0, |_, a| ret(a[0] + 0x44));
    e.register(0x005a_c740, |e, _| ret(e.mem.u32(ANSWER_PROCESS)));
    e.register(0x0050_8d70, |e, _| ret(e.mem.u32(ANSWER_HAS_SCRIPTS)));
    e.register(0x0061_f220, |_, _| ret(0));
    e.register(0x0061_aef0, |e, _| ret(e.mem.u32(ANSWER_AEF0)));
    e.register(0x0093_5920, |_, _| ret(0));
    e.register(0x0095_27b0, |_, _| ret(0));
    // `TESForm`'s callees: the components' fill and copy, the save game's and buffer's reads.
    e.register(0x0047_c070, |_, _| ret(0));
    e.register(0x0047_c600, |_, _| ret(0));
    e.register(0x0085_79e0, |e, a| {
        let word = e.mem.u32(ANSWER_LOADED);
        e.mem.set_u32(a[1], word);
        ret(0)
    });
    e.register(0x0086_4980, |e, a| {
        let word = e.mem.u32(ANSWER_LOADED);
        e.mem.set_u32(a[1], word);
        ret(0)
    });
}

/// A form of `class` with its type and id, in the form map when the id is not 0; its +0xa4 an
/// object of the plain class (an actor's values).
fn form(e: &mut Engine, class: u32, form_type: u8, id: u32) -> u32 {
    let f = e.mem.alloc(FORM_SIZE);
    e.mem.set_u32(f, vtable(class));
    e.mem.set_u8(f + 4, form_type);
    e.mem.set_u32(f + 0xc, id);
    e.mem.set_u32(f + 0xa4, vtable(PLAIN));
    if id != 0 {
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

/// The forms the ids name.
fn map_forms(e: &mut Engine) {
    form(e, PLAIN, 0x48, ID_IDLE);
    form(e, TOPIC, 0x45, ID_TOPIC);
    form(e, INFO, 0x46, ID_INFO);
    form(e, SPEAKER, 0x2a, ID_SPEAKER);
    form(e, KIND_A, 0x56, ID_KIND_A);
    form(e, KIND_B, 0x59, ID_KIND_B);
    form(e, PLAIN, 0x45, ID_PLAIN);
}

/// A file with its chunks: the offset's answer, the record's form type, optimized, the record's
/// offset; compile index 5, chunk size 8 (+0x25c, which the in-place getter reads).
fn file(e: &mut Engine, chunks: &[(u32, u32)], set_ok: u32, form_type: u32) -> u32 {
    let f = e.mem.alloc(0x410);
    let list = e.mem.alloc(8 * chunks.len() as u32 + 8);
    for (i, (tag, value)) in chunks.iter().enumerate() {
        e.mem.set_u32(list + 8 * i as u32, *tag);
        e.mem.set_u32(list + 8 * i as u32 + 4, *value);
    }
    e.mem.set_u32(f, list);
    e.mem.set_u32(f + 8, chunks.len() as u32);
    e.mem.set_u32(f + 0xc, set_ok);
    e.mem.set_u32(f + 0x10, form_type);
    e.mem.set_u32(f + 0x18, 0x1234);
    e.mem.set_u32(f + 0x25c, 8);
    e.mem.set_u8(f + 0x40c, 5);
    f
}

/// An info (class `INFO`, type 0x46, id `0x0600_0001`) with `file` as its file and its record at
/// +0x4c.
fn info(e: &mut Engine, file: u32) -> u32 {
    let i = form(e, INFO, 0x46, 0);
    e.mem.set_u32(i + 0xc, 0x0600_0001);
    e.mem.set_u32(i + 0x10, file);
    e.mem.set_u32(i + 0x4c, 0x40);
    e.mem.set_u16(i + 0x20, 0xffff);
    i
}

/// A topic (class `TOPIC`) with its quest when `quest` is set.
fn topic(e: &mut Engine, quest: bool) -> u32 {
    let t = form(e, TOPIC, 0x45, 0);
    e.mem.set_u32(t + 0xc, 0x0600_0002);
    if quest {
        let q = form(e, PLAIN, 0x47, 0);
        e.mem.set_u32(q + 0xc, 0x0600_0003);
        e.mem.set_u32(t + QUEST, q);
    }
    t
}

/// A chain of `n` responses (texts "r0" up, each its own block), its first or 0.
fn responses(e: &mut Engine, n: u32) -> u32 {
    let mut first = 0;
    for i in (0..n).rev() {
        let r = e.mem.alloc(0x2c);
        let text = e.mem.alloc(4);
        e.mem.set_cstr(text, &[b'r', b'0' + i as u8]);
        e.mem.set_u32(r + 0x18, text);
        e.mem.set_u32(r + 0x28, first);
        first = r;
    }
    first
}

/// A list at `at` holding `items` (its first node there, the rest new nodes).
fn fill_list(e: &mut Engine, at: u32, items: &[u32]) {
    let mut node = at;
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, *item);
    }
}

/// A conversation data: 'Link From' at +0, 'Link To' at +8, 'Follow Up' at +0x10.
fn conversation(e: &mut Engine, from: &[u32], to: &[u32], follow: &[u32]) -> u32 {
    let d = e.mem.alloc(0x18);
    fill_list(e, d, from);
    fill_list(e, d + 8, to);
    fill_list(e, d + 0x10, follow);
    d
}

/// The one-line bodies the typed code does in place (the forms family's, `typed_forms.rs`) and the
/// leaves the conditions' clear reads in place. No double stands at any of them: the
/// translations run. Each test leaves out of the comparison those its function does not call
/// itself ([`Unit::calling`]): the typed version's own calls to one still show.
const IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type (and the one-byte component getters)
    0x0040_77c0, // temporary
    0x0046_0340, // flag 2
    0x0046_0140, // the list's first node
    0x0042_8110, // a save buffer's save kind
    0x0042_80f0, // a word's bits
    0x0047_c850, // the save/load stub
    0x0047_3250, // the file's compile index
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's big-endian byte
    0x0040_1280, // the form's name
    0x0040_2d30, // the base component's constructor
    0x0096_a2d0, // the empty list's
    0x0047_c050, // the component collection's
    0x0044_0e30, // the form type's name
    0x0068_15c0, // the word at 0
    0x0082_56d0, // the list's empty test
];

/// The families the unit's calls reach, `Script::Run`'s too unless `with_scripts` is off, with the
/// in-place bodies but `own` left out of the calls.
fn families(d: Diff, with_scripts: bool, own: &[u32]) -> Diff {
    let ignored: Vec<u32> = IN_PLACE
        .iter()
        .copied()
        .filter(|a| !own.contains(a))
        .collect();
    let d = d
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .family(&CRT)
        .family(&DRAW_F)
        .family(&SCENE)
        .family(&DISPATCH)
        .family(&EXTRA_DATA)
        .family(&MULTIBOUND)
        .family(&AI)
        .family(&INTERFACE)
        .family(&GAME_UPDATE)
        .family(&MAGIC)
        .ignore_calls(&ignored);
    if with_scripts {
        d.family(&SCRIPTS)
    } else {
        d.goes_by_address(&[0x0050_0940])
    }
}

trait Unit {
    /// The unit's families, for a function that calls none of the in-place bodies itself.
    fn unit(self) -> Diff;
    /// The unit's families, for a function that calls the in-place bodies `own` itself.
    fn calling(self, own: &[u32]) -> Diff;
    /// The unit's families without `Script::Run`'s, which goes by address.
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

#[test]
fn response_links() {
    Diff::new(entry!(0x0061_cc40, topic_info::set_next(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            vec![responses(e, 2), case.word(0)]
        })
        .run()
        .assert_same();
    // The list's responses before the append, and the response appended.
    Diff::new(entry!(0x0061_cc60, topic_info::append_response(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let first = responses(e, case.word(0));
            let added = responses(e, case.word(1));
            let list = e.mem.alloc(4);
            e.mem.set_u32(list, first);
            vec![list, added]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cc90, topic_info::link_last(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let first = responses(e, case.word(0));
            let added = responses(e, case.word(1));
            vec![first, added]
        })
        .run()
        .assert_same();
}

#[test]
fn response_deletes() {
    Diff::new(entry!(0x0061_cb30, topic_info::delete_response(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            vec![responses(e, 1), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cad0, topic_info::clear_responses(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let list = e.mem.alloc(4);
            let first = responses(e, case.word(0));
            e.mem.set_u32(list, first);
            vec![list]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_d230, topic_info::clear_shared_responses(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            world(e);
            let first = responses(e, case.word(0));
            e.mem.set_u32(SHARED_RESPONSES, first);
            vec![0x1234]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_responses() {
    // The list's responses, the chain copied, the allocation that fails.
    Diff::new(entry!(0x0061_cb60, topic_info::copy_responses(u32, u32)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 2]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let list = e.mem.alloc(4);
            let first = responses(e, case.word(0));
            e.mem.set_u32(list, first);
            let source = responses(e, case.word(1));
            e.mem.set_u32(NEW_FAILS_AT, case.word(2));
            vec![list, source]
        })
        .run()
        .assert_same();
}

#[test]
fn small_members() {
    Diff::new(entry!(0x0061_eb40, topic_info::set_response_text(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 0x0101_1584])])
        .setup(|e, case| {
            world(e);
            vec![responses(e, 1), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cfd0, topic_info::set_prompt(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 0x0101_1584])])
        .setup(|e, case| {
            world(e);
            vec![info(e, 0), case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_e5e0, topic_info::data(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 0x1000, 0xffff_fff0])])
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_e720, topic_info::kind(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 0x10, 0x20, 0x30, 0xef, 0xff])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u8(i + 0x26, case.word(0) as u8);
            vec![i]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cdc0, topic_info::set_flag_2(u32, u8)))
        .unit()
        .inputs(&[Input::Of(&[0, 2, 0xfd, 0xff]), Input::Of(&[0, 1, 2, 0x80])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u8(i + 0x25, case.word(0) as u8);
            vec![i, case.word(1)]
        })
        .run()
        .assert_same();
}

/// An info whose record (`TRDT`, `NAM1`, `SNAM`, `LNAM` chunks) gives three responses, an idle,
/// a form not an idle, a missing id and an id of 0.
fn response_chunks() -> Vec<(u32, u32)> {
    vec![
        (NAM1, 0x11),
        (SNAM, raw(ID_IDLE)),
        (TRDT, 0x21),
        (NAM1, 0x22),
        (SNAM, raw(ID_IDLE)),
        (LNAM, raw(ID_PLAIN)),
        (TRDT, 0x31),
        (LNAM, RAW_MISSING),
        (SNAM, 0),
        (CTDA, 0),
        (TRDT, 0x41),
    ]
}

#[test]
fn response_list() {
    // Which info and list: the shared info with none or a list, another with none or a list. The
    // file: none, no record offset, the offset refused, another record type, the record. The
    // allocation that fails.
    Diff::new(entry!(0x0061_e780, topic_info::response_list(u32, u32) -> u32))
        .calling(&[0x0040_1660])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[4, 0, 1, 2, 3]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            map_forms(e);
            let f = match case.word(1) {
                0 => 0,
                2 => file(e, &response_chunks(), 0, 0x46),
                3 => file(e, &response_chunks(), 1, 0x45),
                _ => file(e, &response_chunks(), 1, 0x46),
            };
            let i = info(e, f);
            if case.word(1) == 1 {
                e.mem.set_u32(i + 0x4c, 0);
            }
            let shared = responses(e, 2);
            e.mem.set_u32(SHARED_RESPONSES, shared);
            let list = e.mem.alloc(4);
            let old = responses(e, 1);
            e.mem.set_u32(list, old);
            let (holder, given) = match case.word(0) {
                0 => (i, 0),
                1 => (i, list),
                2 => (0x0600_0000, 0),
                _ => (0x0600_0000, list),
            };
            e.mem.set_u32(SHARED_RESPONSES_INFO, holder);
            e.mem.set_u32(NEW_FAILS_AT, case.word(2));
            vec![i, given]
        })
        .run()
        .assert_same();
}

#[test]
fn display_text() {
    // The shared responses (the info holds them), or the info's record read; the first-only byte.
    Diff::new(entry!(0x0061_e2b0, topic_info::display_text(u32, u32, u8)))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 3, 4]), Input::Of(&[0, 1, 0x80])])
        .setup(|e, case| {
            world(e);
            map_forms(e);
            let read = case.word(0) == 4;
            let f = if read {
                file(e, &response_chunks(), 1, 0x46)
            } else {
                0
            };
            let i = info(e, f);
            let shared = responses(e, if read { 1 } else { case.word(0) });
            e.mem.set_u32(SHARED_RESPONSES, shared);
            e.mem
                .set_u32(SHARED_RESPONSES_INFO, if read { 0 } else { i });
            let string = e.mem.alloc(8);
            vec![i, string, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn detailed_string() {
    // The owner topic (none, without, with a quest); the flag test; the shared responses.
    Diff::new(entry!(0x0061_d950, topic_info::detailed_string(u32, u32)))
        .calling(&[0x0040_1280, 0x0044_0e30])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            if case.word(0) != 0 {
                let t = topic(e, case.word(0) == 2);
                e.mem.set_u32(i + OWNER_TOPIC, t);
            }
            e.mem.set_u32(i + FLAG_TEST, case.word(1));
            set_slot(e, 0x130, 0x0104_d000);
            set_slot(e, 0x138, 0x0104_d100);
            let shared = responses(e, case.word(2));
            e.mem.set_u32(SHARED_RESPONSES, shared);
            e.mem.set_u32(SHARED_RESPONSES_INFO, i);
            let string = e.mem.alloc(8);
            vec![i, string]
        })
        .run()
        .assert_same();
}

#[test]
fn conversation_data() {
    Diff::new(entry!(0x0061_ce40, topic_info::conversation_construct(u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let d = e.mem.alloc(0x18);
            fill(e, d, 0x18, 0xcc);
            vec![d]
        })
        .run()
        .assert_same();
    // The lists' lengths.
    Diff::new(entry!(
        0x0061_c190,
        topic_info::conversation_destructor(u32)
    ))
    .unit()
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        world(e);
        let items: Vec<u32> = (1..=case.word(0)).collect();
        vec![conversation(e, &items, &items, &items)]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0061_d110, topic_info::conversation_delete(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            world(e);
            let items: Vec<u32> = (1..=case.word(0)).collect();
            vec![conversation(e, &items, &[], &items), case.word(1)]
        })
        .run()
        .assert_same();
    // The other data: none, empty lists, full lists, lists with an empty item before the end.
    Diff::new(entry!(
        0x0061_c210,
        topic_info::conversation_copy(u32, u32, u32)
    ))
    .calling(&[0x0068_15c0])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        let this = conversation(e, &[7], &[], &[8, 9]);
        let other = match case.word(0) {
            0 => 0,
            1 => conversation(e, &[], &[], &[]),
            2 => conversation(e, &[1, 2], &[3], &[4, 5, 6]),
            _ => conversation(e, &[1, 0, 2], &[0, 3], &[4, 0, 5]),
        };
        vec![this, 0x1234, other]
    })
    .run()
    .assert_same();
}

#[test]
fn conversation_init_item() {
    // The lists' ids: all found; a missing one first, in the middle and last after a found one;
    // a form of the wrong type. The info: a valid info, or none or a form of another type (with
    // all ids found, since the warning reads the info).
    Diff::new(entry!(
        0x0061_c360,
        topic_info::conversation_init_item(u32, u32)
    ))
    .calling(&[0x0068_15c0])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        world(e);
        map_forms(e);
        let t = raw(ID_TOPIC);
        let i = raw(ID_INFO);
        let m = RAW_MISSING;
        // Without an info there is no file and no description to warn with (the exe reads
        // the null info's id), so its data has empty lists.
        let d = match (case.word(1), case.word(0)) {
            (1, _) => conversation(e, &[], &[], &[]),
            (0, 1) => conversation(e, &[m, t], &[t, m, t], &[m]),
            (0, 2) => conversation(
                e,
                &[t, LOW_MISSING],
                &[t, t, LOW_MISSING],
                &[i, LOW_MISSING],
            ),
            (0, 3) => conversation(e, &[raw(ID_INFO)], &[raw(ID_PLAIN), t], &[t]),
            _ => conversation(e, &[t, t], &[t], &[i]),
        };
        let f = file(e, &[], 1, 0x46);
        let owner = match case.word(1) {
            0 => {
                let i = info(e, f);
                let t = topic(e, true);
                e.mem.set_u32(i + OWNER_TOPIC, t);
                e.mem.set_u32(SHARED_RESPONSES_INFO, i);
                i
            }
            1 => 0,
            2 => {
                let i = info(e, f);
                e.mem.set_u8(i + 4, 0x45);
                i
            }
            _ => info(e, f),
        };
        vec![d, owner]
    })
    .run()
    .assert_same();
}

#[test]
fn construct() {
    // The word (1 makes conversation data); the allocation that fails.
    Diff::new(entry!(0x0061_ccd0, topic_info::construct(u32, u32) -> u32))
        .unit()
        .inputs(&[Input::Of(&[0, 1, 2, 0x101]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let i = e.mem.alloc(FORM_SIZE);
            fill(e, i, 0x50, 0xcc);
            e.mem.set_u32(NEW_FAILS_AT, case.word(1));
            vec![i, case.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_cf40, topic_info::reset(u32)))
        .unit()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let i = info(e, 0);
            fill(e, i + 0x20, 0x30, 0xcc);
            vec![i]
        })
        .run()
        .assert_same();
}

/// An info for `ClearData` and the destructors: temporary or not, its index, an owner topic whose
/// holder's array holds it (at its index, elsewhere, or not), its topic list, conversation data.
fn clearing_info(e: &mut Engine, case: &Case) -> u32 {
    world(e);
    let i = info(e, 0);
    e.mem.set_u32(i + 8, [0, 0x4000][case.word(0) as usize]);
    e.mem
        .set_u16(i + 0x20, [0xffff, 0, 2][case.word(1) as usize] as u16);
    let t = topic(e, false);
    let holder = e.mem.alloc(4);
    let array = e.mem.alloc(0x14);
    let block = e.mem.alloc(0x10);
    e.mem.set_u32(holder, array);
    e.mem.set_u32(array + 4, block);
    e.mem.set_u32(array + 0xc, 4);
    e.mem.set_u32(array + 0x10, 3);
    for at in 0..4 {
        e.mem.set_u32(block + 4 * at, 0x0700_0000 + at);
    }
    match case.word(2) {
        0 => {}
        1 => e.mem.set_u32(block + 8, i),
        2 => e.mem.set_u32(block + 4, i),
        _ => e.mem.set_u32(t + HOLDER, 0),
    }
    if case.word(2) != 3 {
        e.mem.set_u32(t + HOLDER, holder);
    }
    e.mem
        .set_u32(i + OWNER_TOPIC, [t, 0][case.word(3) as usize]);
    let topics: Vec<u32> = (1..=case.word(4)).collect();
    fill_list(e, i + 0x30, &topics);
    let data = if case.word(5) != 0 {
        conversation(e, &[1], &[2, 3], &[])
    } else {
        0
    };
    e.mem.set_u32(i + 0x38, data);
    let shared = responses(e, 2);
    e.mem.set_u32(SHARED_RESPONSES, shared);
    e.mem.set_u32(SHARED_RESPONSES_INFO, 0x77);
    e.mem.set_u32(RESULT_SCRIPTS_INFO, 0x88);
    i
}

const CLEARING: [Input; 6] = [
    Input::Of(&[0, 1]),
    Input::Of(&[2, 0, 1]),
    Input::Of(&[1, 0, 2, 3]),
    Input::Of(&[0, 1]),
    Input::Of(&[2, 0]),
    Input::Of(&[1, 0]),
];

#[test]
fn clear_data() {
    Diff::new(entry!(0x0061_cff0, topic_info::clear_data(u32)))
        .unit()
        .inputs(&CLEARING)
        .setup(|e, case| vec![clearing_info(e, case)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_ceb0, topic_info::destructor(u32)))
        .unit()
        .inputs(&CLEARING)
        .setup(|e, case| vec![clearing_info(e, case)])
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_ce10, topic_info::scalar_deleting_destructor(u32, u32) -> u32))
        .unit()
        .inputs(&[
            CLEARING[0],
            CLEARING[1],
            CLEARING[2],
            CLEARING[3],
            CLEARING[4],
            CLEARING[5],
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let i = clearing_info(e, case);
            vec![i, case.word(6)]
        })
        .run()
        .assert_same();
}

#[test]
fn leave_topic() {
    // The info's index, where the holder's array holds it, the topic (or none).
    Diff::new(entry!(0x0061_d140, topic_info::leave_topic(u32, u32)))
        .calling(&[0x0082_56d0])
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[2, 0, 1]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[1]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| {
            let i = clearing_info(e, case);
            let t = e.mem.u32(i + OWNER_TOPIC);
            vec![i, t]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_d250, topic_info::clear_topics(u32)))
        .calling(&[0x0082_56d0])
        .inputs(&[
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0]),
        ])
        .setup(|e, case| vec![clearing_info(e, case)])
        .run()
        .assert_same();
}

#[test]
fn init_item() {
    // The flag test; the topic list's ids; the speaker; the conversation data; the shared
    // responses; the word at +0x40.
    Diff::new(entry!(0x0061_d290, topic_info::init_item(u32)))
        .calling(&[0x0068_15c0])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[1, 0, 2, 3]),
            Input::Of(&[1, 0]),
            Input::Of(&[2, 0]),
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            world(e);
            map_forms(e);
            let f = file(e, &[], 1, 0x46);
            let i = info(e, f);
            e.mem.set_u32(i + FLAG_TEST, case.word(0));
            let t = raw(ID_TOPIC);
            let topics = match case.word(1) {
                0 => vec![],
                1 => vec![t, raw(ID_PLAIN), t],
                _ => vec![t, LOW_MISSING],
            };
            fill_list(e, i + 0x30, &topics);
            let speaker = [0, raw(ID_SPEAKER), raw(ID_PLAIN), RAW_MISSING][case.word(2) as usize];
            e.mem.set_u32(i + 0x3c, speaker);
            if case.word(3) != 0 {
                let d = conversation(e, &[t], &[t], &[raw(ID_INFO)]);
                e.mem.set_u32(i + 0x38, d);
            }
            let shared = responses(e, case.word(4));
            e.mem.set_u32(SHARED_RESPONSES, shared);
            e.mem.set_u32(SHARED_RESPONSES_INFO, i);
            let word = [
                0,
                raw(ID_KIND_A),
                raw(ID_KIND_B),
                raw(ID_PLAIN),
                RAW_MISSING,
            ][case.word(5) as usize];
            e.mem.set_u32(i + 0x40, word);
            let owner = topic(e, true);
            e.mem.set_u32(i + OWNER_TOPIC, owner);
            vec![i]
        })
        .run()
        .assert_same();
}

#[test]
fn load() {
    // The record's type; optimized; the chunks (the data byte and the difficulty vary); the
    // form's flag 0x20; the insert's answer; conversation data before.
    Diff::new(entry!(0x0061_dbd0, topic_info::load(u32, u32) -> bool))
        .calling(&[0x0068_15c0])
        .inputs(&[
            Input::Of(&[0x46, 0x45]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 3, 8, 0x80]),
            Input::Of(&[2, 0, 6, 0xffff_ffff]),
            Input::Of(&[0, 0x20]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            world(e);
            let chunks = [
                (CTDA, 0),
                (PNAM, raw(ID_INFO)),
                (DATA, case.word(2)),
                (NAME, raw(ID_TOPIC)),
                (NAME, 0x77),
                (QSTI, raw(ID_PLAIN)),
                (TCLT, 0x11),
                (TCLF, 0x12),
                (TCFU, 0x13),
                (TCLT, 0x14),
                (RNAM, 0x0101_1584),
                (KNAM, raw(ID_KIND_A)),
                (ANAM, raw(ID_SPEAKER)),
                (DNAM, case.word(3)),
                (SCHR, 5),
            ];
            let f = file(e, &chunks, 1, case.word(0));
            e.mem.set_u32(f + 0x14, case.word(1));
            let i = info(e, 0);
            e.mem.set_u32(i + 8, case.word(4));
            e.mem.set_u32(ANSWER_INSERT, case.word(5));
            if case.word(6) != 0 {
                let d = conversation(e, &[], &[], &[]);
                e.mem.set_u32(i + 0x38, d);
            }
            let current = topic(e, false);
            e.mem.set_u32(CURRENT_TOPIC, current);
            set_slot(e, 0x130, 0x0104_d000);
            vec![i, f]
        })
        .run()
        .assert_same();
}

#[test]
fn set_conversation() {
    // The word (other data or 0); the info's data before; the allocation that fails.
    Diff::new(entry!(0x0061_e180, topic_info::set_conversation(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[1, 0]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            if case.word(1) != 0 {
                let d = conversation(e, &[5], &[], &[6]);
                e.mem.set_u32(i + 0x38, d);
            }
            let other = if case.word(0) != 0 {
                conversation(e, &[1, 2], &[3], &[4])
            } else {
                0
            };
            // A failed allocation with a word leaves no data to copy into (the exe writes through
            // null), so it fails only where nothing is copied.
            let copies = case.word(0) != 0 && case.word(1) == 0;
            e.mem
                .set_u32(NEW_FAILS_AT, if copies { 0 } else { case.word(2) });
            vec![i, other]
        })
        .run()
        .assert_same();
}

#[test]
fn may_say() {
    // The form's flags; `00619b20` and `00619b40`; the kind byte; the speaker (none, an actor,
    // not an actor); its value against the limit; a second object; the conditions' answers.
    Diff::new(entry!(0x0061_e600, topic_info::may_say(u32, u32, u32, u32, u32) -> u8))
        .unit()
        .inputs(&[
            Input::Of(&[0, 0x20]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 0x10, 0x20]),
            Input::Of(&[1, 0, 2]),
            Input::Of(&[5, 4, 6, 0xffff_ffff]),
            Input::Of(&[1, 0]),
            Input::Of(&[3, 0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u32(i + 8, case.word(0));
            e.mem.set_u32(ANSWER_B20, case.word(1) & 1);
            e.mem.set_u32(ANSWER_B40, case.word(1) >> 1);
            e.mem.set_u8(i + 0x26, case.word(2) as u8);
            let speaker = if case.word(3) != 0 {
                form(e, PLAIN, 0x2a, 0)
            } else {
                0
            };
            set_slot(e, 0x100, u32::from(case.word(3) == 1));
            set_slot(e, 8, case.word(4));
            e.mem.set_u32(VALUE_HOLDER + 4, 5);
            let second = if case.word(5) != 0 {
                form(e, PLAIN, 0x2b, 0)
            } else {
                0
            };
            e.mem.set_u32(IS_TRUE_ANSWERS, case.word(6) & 1);
            e.mem.set_u32(IS_TRUE_ANSWERS + 4, case.word(6) >> 1);
            vec![i, 0x11, second, 0x33, speaker]
        })
        .run()
        .assert_same();
}

/// Result script chunks: a header, data, referenced objects, variables and their names, the
/// second script.
fn script_chunks() -> Vec<(u32, u32)> {
    vec![
        (SCHR, 0x0102_0304),
        (SCDA, 0x55),
        (SCRO, raw(ID_PLAIN)),
        (SCRV, 3),
        (SCVR, 0x0101_1584),
        (SLSD, 7),
        (SCVR, 0x0101_1584),
        (NEXT, 0),
        (SCHR, 0x0506_0708),
        (SLSD, 8),
        (SCRO, 4),
    ]
}

#[test]
fn result_script() {
    // The info the scripts hold (this one or another); whether it has scripts; the file (none,
    // no offset, refused, another type, the record); the index; the swap; the allocation that
    // fails (the first variable's: a failed referenced object is written through null in the exe).
    Diff::new(entry!(0x0061_eb60, topic_info::result_script(u32, u32) -> u32))
        .calling(&[0x0040_1660, 0x0040_1680])
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[4, 0, 1, 2, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 3]),
        ])
        .setup(|e, case| {
            world(e);
            let f = match case.word(2) {
                0 => 0,
                2 => file(e, &script_chunks(), 0, 0x46),
                3 => file(e, &script_chunks(), 1, 0x45),
                _ => file(e, &script_chunks(), 1, 0x46),
            };
            if f != 0 {
                e.mem.set_u8(f + 0x299, case.word(4) as u8);
            }
            let i = info(e, f);
            if case.word(2) == 1 {
                e.mem.set_u32(i + 0x4c, 0);
            }
            e.mem
                .set_u32(RESULT_SCRIPTS_INFO, if case.word(0) == 0 { i } else { 0 });
            e.mem.set_u32(ANSWER_HAS_SCRIPTS, case.word(1));
            e.mem.set_u32(NEW_FAILS_AT, case.word(5));
            vec![i, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn run_result() {
    // The reference (none or one); the index; the scripts processed; the header's word; the two
    // tests before `00935920`.
    Diff::new(entry!(0x0061_f170, topic_info::run_result(u32, u32, u32)))
        .scriptless()
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[0, 1]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world(e);
            e.register(0x005a_c1e0, |_, _| ret(0));
            let i = info(e, 0);
            e.mem.set_u32(RESULT_SCRIPTS_INFO, i);
            let reference = if case.word(0) != 0 {
                form(e, PLAIN, 0x3b, 0)
            } else {
                0
            };
            e.mem.set_u32(ANSWER_PROCESS, case.word(2));
            e.mem
                .set_u32(RESULT_SCRIPTS + 0x54 * case.word(1) + 0x20, case.word(3));
            e.mem.set_u32(ANSWER_AEF0, case.word(4));
            set_slot(e, 0xfc, case.word(5));
            vec![i, case.word(1), reference]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_f150, topic_info::add_topic_list(u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(PLAYER, case.word(0));
            vec![info(e, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_listed() {
    // Temporary; the byte; the flag test; the owner topic.
    Diff::new(entry!(0x0061_d6a0, topic_info::set_listed(u32, u8)))
        .unit()
        .inputs(&[
            Input::Of(&[0, 0x4000]),
            Input::Of(&[1, 0, 0x80]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u32(i + 8, case.word(0) | case.word(4));
            e.mem.set_u32(i + FLAG_TEST, case.word(2));
            if case.word(3) != 0 {
                let t = topic(e, false);
                e.mem.set_u32(i + OWNER_TOPIC, t);
            }
            vec![i, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ranks_before() {
    // The other form: a topic, a form of type 0x45 that is no topic, an info with an owner topic
    // (another, the same, none), a form of type 0x46 that is no info, another type. The info's own
    // owner topic (one, none). The slot's answer.
    Diff::new(entry!(0x0061_d710, topic_info::ranks_before(u32, u32) -> bool))
        .unit()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
        ])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            let mine = topic(e, false);
            if case.word(1) != 0 {
                e.mem.set_u32(i + OWNER_TOPIC, mine);
            }
            let other = match case.word(0) {
                0 => topic(e, false),
                1 => mine,
                2 => form(e, PLAIN, 0x45, 0),
                3 => {
                    let o = info(e, 0);
                    let t = topic(e, false);
                    e.mem.set_u32(o + OWNER_TOPIC, t);
                    o
                }
                4 => {
                    let o = info(e, 0);
                    e.mem.set_u32(o + OWNER_TOPIC, mine);
                    o
                }
                5 => info(e, 0),
                6 => form(e, PLAIN, 0x46, 0),
                _ => form(e, PLAIN, 0x20, 0),
            };
            set_slot(e, 0x3c, case.word(2));
            vec![i, other]
        })
        .run()
        .assert_same();
}

#[test]
fn owner_conditions() {
    // The condition (none, its first word right or not); the owner topic; the two bytes; the
    // slot's answer; the condition's kind and id (the topic's low id or not).
    Diff::new(entry!(0x0061_d820, topic_info::owner_condition_answer(u32, u32, u8, u8) -> u8))
        .unit()
        .inputs(&[
            Input::Of(&[1, 0, 2]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0, 0x80]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[7, 0]),
            Input::Of(&[0x0600_0002, 0x0700_0002, 0x0600_0003]),
        ])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            if case.word(1) != 0 {
                let t = topic(e, false);
                e.mem.set_u32(i + OWNER_TOPIC, t);
            }
            let condition = match case.word(0) {
                0 => 0,
                1 => e.mem.alloc(0x20),
                _ => e.mem.alloc(0x20),
            };
            if condition != 0 {
                let first = if case.word(0) == 1 {
                    0x0101_1500
                } else {
                    0x0101_1501
                };
                e.mem.set_u32(condition, first);
                e.mem.set_u32(condition + 8, case.word(6));
                e.mem.set_u32(condition + 0xc, case.word(5));
            }
            set_slot(e, 0x110, case.word(4));
            vec![i, condition, case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
    // The output (none or one); the condition (none, kind 0 or 1, the function word or not); the
    // owner topic.
    Diff::new(entry!(
        0x0061_d8c0,
        topic_info::owner_condition(u32, u32, u32)
    ))
    .unit()
    .inputs(&[
        Input::Of(&[1, 0]),
        Input::Of(&[1, 0, 2, 3]),
        Input::Of(&[1, 0]),
    ])
    .setup(|e, case| {
        world(e);
        let i = info(e, 0);
        if case.word(2) != 0 {
            let t = topic(e, false);
            e.mem.set_u32(i + OWNER_TOPIC, t);
        }
        let out = if case.word(0) != 0 {
            let o = e.mem.alloc(0x20);
            fill(e, o, 0x20, 0xcc);
            o
        } else {
            0
        };
        let condition = if case.word(1) != 0 {
            let c = e.mem.alloc(0x20);
            e.mem
                .set_u32(c + 8, if case.word(1) == 3 { 0x4b } else { 0x4a });
            e.mem.set_u32(c + 0xc, u32::from(case.word(1) == 2));
            c
        } else {
            0
        };
        vec![i, out, condition]
    })
    .run()
    .assert_same();
}

#[test]
fn save_game_hooks() {
    const FLAGS: &[u32] = &[0, 1, 0x8000_0000, 0x8000_0001, 0x7fff_ffff];
    Diff::new(entry!(0x0061_dad0, topic_info::load_game(u32, u32, u32)))
        .unit()
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u32(ANSWER_LOADED, case.word(1));
            vec![i, case.word(0), 0x55]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_db00, topic_info::revert(u32, u32)))
        .unit()
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u8(i + 0x22, 1);
            vec![i, case.word(0)]
        })
        .run()
        .assert_same();
    // The buffer's save kind (+0x17) and flags (+0x2c); the slot 0xf0 answer.
    Diff::new(entry!(0x0061_db30, topic_info::load_flags(u32, u32)))
        .unit()
        .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(buffer + 0x17, case.word(0));
            e.mem.set_u32(ANSWER_LOADED, 0xffff_ffff);
            set_slot(e, 0xf0, case.word(1));
            vec![i, buffer]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0061_db80, topic_info::save_flags(u32, u32)))
        .unit()
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            e.mem.set_u8(i + 0x22, 1);
            let buffer = e.mem.alloc(0x40);
            e.mem.set_u32(buffer + 0x2c, case.word(0));
            vec![i, buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_conditions() {
    Diff::new(entry!(0x0061_e0f0, topic_info::copy_conditions(u32, u32)))
        .unit()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let i = info(e, 0);
            let source = if case.word(0) != 0 { e.mem.alloc(8) } else { 0 };
            vec![i, source]
        })
        .run()
        .assert_same();
}

#[test]
fn copy() {
    // The form (an info or not); its topics; its responses; its +0x40 form (none, the two types
    // passed on, another); its conversation data; its flag test; the allocation that fails.
    Diff::new(entry!(0x0061_e330, topic_info::copy(u32, u32)))
        .calling(&[0x0068_15c0])
        .inputs(&[
            Input::Of(&[1, 0]),
            Input::Of(&[2, 0]),
            Input::Of(&[2, 0]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[1, 0]),
            Input::Of(&[1, 0]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let this = info(e, 0);
            let shared = responses(e, 1);
            e.mem.set_u32(SHARED_RESPONSES, shared);
            fill_list(e, this + 0x30, &[9]);
            let source = if case.word(0) != 0 {
                let s = info(e, 0);
                let topics: Vec<u32> = (1..=case.word(1)).collect();
                fill_list(e, s + 0x30, &topics);
                e.mem.set_u32(s + 0x23, 0x0403_0201);
                e.mem.set_u32(s + 0x28, 0x0101_1584);
                let other = match case.word(3) {
                    0 => 0,
                    1 => form(e, KIND_A, 0x56, 0),
                    2 => form(e, KIND_B, 0x59, 0),
                    _ => form(e, PLAIN, 0x20, 0),
                };
                e.mem.set_u32(s + 0x40, other);
                e.mem.set_u32(s + 0x44, 3);
                e.mem.set_u32(s + 0x48, 0x77);
                e.mem.set_u32(s + 0x3c, 0x66);
                e.mem.set_u16(s + 0x20, 4);
                if case.word(4) != 0 {
                    let d = conversation(e, &[1], &[2], &[3]);
                    e.mem.set_u32(s + 0x38, d);
                }
                e.mem.set_u32(s + FLAG_TEST, case.word(5));
                // The source's responses are the shared ones; the copy reads them as such.
                let mine = responses(e, case.word(2));
                e.mem.set_u32(SHARED_RESPONSES, mine);
                e.mem.set_u32(SHARED_RESPONSES_INFO, s);
                s
            } else {
                form(e, PLAIN, 0x46, 0)
            };
            e.mem.set_u32(RESULT_SCRIPTS_INFO, this);
            e.mem.set_u32(NEW_FAILS_AT, case.word(6));
            vec![this, source]
        })
        .run()
        .assert_same();
}
