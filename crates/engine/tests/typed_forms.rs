//! The differential test of every typed function of the forms family (`engine_typed::forms`)
//! against its translation: `TESForm`'s own functions (`tesform`) and `TESActorBaseData`'s
//! (`actor_base_data`, whose world adds the settings, the save/load game and the template walk),
//! `TESActorBase`'s and `TESAttributes`' (`actor_base`, `attributes`, whose world adds actor bases
//! with their components), `TESAIForm`'s and `TESAnimation`'s (`ai_form`, `animation`, whose
//! world adds the package list's answers, the copied settings and a chunk of KF file names), and
//! `TESObject`'s unit (`object`, `debug_string`, whose world adds the unit's globals, strings, bound
//! objects and the model loader's and scene graph's answers).
//!
//! One world serves the whole unit: the unit's globals (the registries, the record writer's buffer,
//! the save games, the data handler, the form-type table and the group tag, the big-endian byte);
//! forms with one vtable whose slots are stand-ins, each answering a word the case sets; files,
//! save buffers and components with the real fields the one-line bodies read; handlers at the
//! unit's seams; and doubles for the callees by address that do real work. Most doubles answer a
//! word the case sets; the allocator, the resize and the source file list's operations do their
//! work on the test's own objects, so the loops over the list run as they do in the game. The
//! bodies the typed code does in place have no double ([`IN_PLACE`]): their translations run, and
//! `memcpy` and `memset` run as they are.
//!
//! `__RTDynamicCast` is the C runtime's and runs as it is, over RTTI records the world builds
//! ([`give_casts`]): the test vtable's class finds nothing, so a form casts to null unless its case
//! gives it a vtable of its own whose class finds each type the case answers.

#[path = "rtti/records.rs"]
mod rtti_records;

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::cell_refs::CELL_REFS;
use engine_typed::crt::CRT;
use engine_typed::forms::{
    actor_base, actor_base_data, actorvalue, ai_form, animation, attributes, caravan, conditions,
    container_item_extra, debug_string, decal_data, globals, load_screen, media, object, package,
    package_data, package_flags, package_list, package_place, package_record, package_save,
    package_target, queued_maps, schedule, std_exceptions, tesform, word_vector, FORMS,
};
use engine_typed::pathing::PATHING;
use rtti_records::Rtti;

/// The scene family's functions these tests reach through `typed_call!`: their own tests run them,
/// so here they go by address.
const NATIVES_BY_ADDRESS: &[u32] = &[
    0x0046_ffb0,
    0x0047_0140,
    0x0047_0470,
    0x0048_6b80,
    0x0048_6c80,
];

/// The stand-in slots: `VT_FN + slot`, each answering the word at `SLOT_ANSWERS + slot`.
const VT_FN: u32 = 0x00ff_4000;
const SLOT_ANSWERS: u32 = 0x0300_0000;
/// The answering doubles' words, one per callee in [`ANSWERED`].
const ANSWERS: u32 = 0x0300_1000;
/// The one vtable every test form has.
const VTABLE: u32 = 0x0300_2000;
/// What the form map's lookup finds; whether `operator new` fails; the word a load reads.
const LOOKUP_VALUE: u32 = 0x0300_3000;
const NEW_FAILS: u32 = 0x0300_3004;
const READ_WORD: u32 = 0x0300_300c;
/// Whether the form map's lookup finds [`LOOKUP_VALUE`].
const FOUND: u32 = 0x0300_3010;
/// What `deflate` uses of its output and what it answers.
const DEFLATED: u32 = 0x0300_3014;
const DEFLATE_STATUS: u32 = 0x0300_3018;
/// Whether the string local's constructor leaves it without text.
const STRING_EMPTY: u32 = 0x0300_3020;
/// What the seams' handlers were given: the destructor's, `SetTemporary`'s.
const SEAMS_SEEN: u32 = 0x0300_3024;
/// A float the chunk read puts in the chunk (its bits, 0 for none) and its offset there.
const CHUNK_FLOAT: u32 = 0x0300_302c;
const CHUNK_FLOAT_AT: u32 = 0x0300_3030;
/// The test vtable's RTTI records (a class that finds nothing).
const RECORDS: u32 = 0x0300_4000;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_TES_ACTOR_BASE_DATA: u32 = 0x0118_6cb4;
const TYPE_TES_ATTRIBUTES: u32 = 0x0118_6c74;
const TYPE_COMBAT_STYLE: u32 = 0x0118_627c;
/// `TESScriptableForm`, which `004826d0` casts a reference's base form to for its script.
const TYPE_SCRIPTABLE_FORM: u32 = 0x0118_3254;
/// The actor base data's casts of the forms it resolves: a faction, a voice type, a leveled item.
const ABD_RESOLVED_TYPES: [u32; 3] = [0x0118_4704, 0x0118_6318, 0x0118_6f7c];
/// The desirability's casts of an item: ammo, a weapon, clothing, armor.
const ITEM_TYPES: [u32; 4] = [0x0118_40c4, 0x0118_3998, 0x0118_6fcc, 0x0118_3a34];
/// The components' type descriptors, in the order the component data casts to them.
const COMPONENT_TYPES: [u32; 8] = [
    0x0118_6b88,
    0x0118_6b6c,
    0x0118_6c3c,
    0x0118_3274,
    0x0118_6bdc,
    0x0118_6c90,
    0x0118_6c74,
    0x0118_68d4,
];
const SLOTS: [u32; 22] = [
    0, 8, 0x10, 0x28, 0x2c, 0x48, 0x4c, 0x60, 0x64, 0x68, 0xc8, 0xdc, 0xf0, 0xf8, 0xfc, 0x100,
    0x108, 0x130, 0x134, 0x1a4, 0x1cc, 0x244,
];

// The unit's globals.
const FORM_COUNT: u32 = 0x011c_54bc;
const FORM_MAP: u32 = 0x011c_54c0;
const FORM_LIST: u32 = 0x011c_54c4;
const EDITOR_ID_MAP: u32 = 0x011c_54c8;
const SAVE_BUFFER: u32 = 0x011c_54cc;
const SAVE_BUFFER_SIZE: u32 = 0x011c_54d0;
const BIG_ENDIAN: u32 = 0x011c_54ba;
const DATA_HANDLER: u32 = 0x011c_3f2c;
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const BGS_SAVE_LOAD_GAME: u32 = 0x011d_df38;
const FORM_ENUM_TABLE: u32 = 0x0118_7000;
const GROUP_TAG: u32 = 0x0118_7020;
const GROUP_TAG_VALUE: u32 = 0x5055_5247;

// Callees with a double of their own. `MemoryManager::allocate` stands in for the allocation
// `operator new` makes (`operator new` itself is native in the CRT family).
const ALLOCATE: u32 = 0x00aa_3e40;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const BUFFER_REALLOC: u32 = 0x0042_f5d0;
const MAP_LOOKUP: u32 = 0x0085_3130;
const LOAD_BUFFER_READ: u32 = 0x0086_4980;
const SAVE_LOAD_LOAD_DATA: u32 = 0x0085_79e0;
const FORM_NAME_KEY: u32 = 0x0047_4cb0;
const LIST_POP_NODE: u32 = 0x0063_f7b0;
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;
const LIST_APPEND: u32 = 0x0090_5820;
const LIST_PUSH_FRONT: u32 = 0x005a_e3d0;

// Callees answered by a word.
const FILE_ADD_FORM: u32 = 0x0047_2fe0;
const COMPONENTS_COMPARE: u32 = 0x0047_c670;
const STRING_COMPARE: u32 = 0x0040_4dc0;
const FILE_GET_INDEX_FILE: u32 = 0x0047_1a10;

/// The one-line bodies the typed code does in place (see `tesform`'s module comment). The
/// translations call them and the typed functions do not, so every test leaves them, with what
/// they call, out of the translation's calls. No double stands at any of them: the translations
/// run, so what they answer is what the exe's bodies answer, from the objects' real fields.
const IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type (and the one-byte component getters)
    0x0040_77c0, // temporary
    0x0046_0340, // flag 2
    0x0046_0140, // the list's first node
    0x0040_1500, // the big-endian byte
    0x0040_1080, // the word swap
    0x0040_7a90, // the half swap
    0x0041_41e0, // the chunk header's swap
    0x0047_0650, // FORM::Endian
    0x0042_8110, // a save buffer's save kind
    0x0042_80f0, // a word's bits
    0x0047_0bb0, // the record version
    0x0047_3070, // the record writer's buffer
    0x0047_3080, // and its size
    0x0047_c850, // the save/load stub
    0x008c_71b0, // the store of a word
    0x0047_1c20, // TESFile::GetMaster
    0x0046_4df0, // the file's master list
    0x0047_3c70, // the end of the file's chain
    0x0047_3250, // the file's compile index
    0x0040_1660, // the file's chunk size
    0x0040_1680, // the file's big-endian byte
    0x0048_2f20, // the data handler's flag byte
    0x0040_1280, // the form's name
    0x0040_2d30, // the base component's constructor
    0x0096_a2d0, // the empty list's
    0x0047_c050, // the component collection's
    0x006e_cd40, // the health's setter
    0x0047_ff50, // the attack damage's setter
    0x004f_1540, // the quality's getter
    0x006b_9130, // the weight's getter
    0x004f_5d90, // and setter
    0x009d_2510, // the attributes' size
    0x0044_0e30, // the form type's name
];

/// A file's fields the in-place bodies read: its flags (bit 0 a master), master list, next file,
/// compile index, current chunk's size and byte-swapped byte.
const FILE_FLAGS: u32 = 0x3e8;
const FILE_MASTERS: u32 = 0x3ec;
const FILE_PARENT: u32 = 4;
const FILE_COMPILE_INDEX_AT: u32 = 0x40c;
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
/// A save buffer's save kind (+0x17) and the data handler's flag byte (+0x620).
const SAVE_KIND_AT: u32 = 0x17;
const HANDLER_NO_IDS: u32 = 0x620;

/// Every callee answered by a word of its own.
const ANSWERED: [u32; 94] = [
    0x0047_0470, // the source file list's destructor
    0x0046_ffb0, // and its wrapper
    0x0048_6b80, // the form array's remove
    0x0047_0140, // its add
    0x0047_01d0, // its constructor
    0x0086_3db0, // its clear
    0x0048_6ab0, // the editor id map's
    0x0043_8af0, // a map's clear
    0x0040_5430, // a map's remove
    0x0084_4700, // a map's set
    0x0046_96f0, // the data handler's id removal
    0x0085_6c70, // TESSaveLoadGame's change removal
    0x0085_a410, // and its form removal
    0x0084_a7c0, // BGSSaveLoadGame's change removal
    0x0084_a690, // its add-change
    0x0084_a780, // and that one's sibling
    0x0047_2e60, // TESFile::StartForm
    FILE_ADD_FORM,
    0x0047_3090, // the file's call after a deleted form's start
    0x0047_c070, // its fill
    0x0047_c560, // its visit of slot 0
    0x0047_c5b0, // and of slot 1
    0x0047_c600, // its copy
    COMPONENTS_COMPARE,
    0x0048_ce80, // type 0x39's clear
    0x005b_5e40, // the log
    0x0085_79b0, // SaveGameDataOLD
    0x0085_7a10, // SaveNumericID
    0x0085_7aa0, // LoadNumericID
    0x0086_5e50, // the save buffer's write
    STRING_COMPARE,
    0x0047_2f60, // TESFile::LoadForm
    FILE_GET_INDEX_FILE,
    0x0046_9800, // its next id
    0x0043_b2b0, // the warning count
    0x00b4_6360, // deflateInit_
    0x00b4_7370, // deflateEnd
    0x004f_15a0, // a component byte's setter
    0x0048_e960, // the value's setter
    0x0046_5110, // CreateFormOfType
    0x0040_37d0, // a string local's destructor
    0x0040_6f60, // sprintf
    0x0048_6a60, // the map base's destruction
    0x0048_6c80, // the string map base's
    0x0048_6dc0, // the char key map base's
    0x0048_6d60, // NiTMap's
    0x0048_6ca0, // the string template map's
    0x0041_8520, // the actor base data's callee
    0x0041_aeb0, // the actor base data's callee
    0x0041_af50, // the actor base data's callee
    0x0041_21b0, // the actor base data's callee
    0x0046_23f0, // the actor base data's callee
    0x0048_1680, // the actor base data's callee
    0x0086_2110, // the actor base data's callee
    0x0042_16d0, // the leveled creature's test (the cell references' `0056afc0`'s)
    0x0048_8350, // the actor base data's callee
    0x0088_4f80, // the actor base data's callee
    0x0042_1750, // the leveled creature's set (the cell references' `0056b020`'s)
    0x0057_5690, // the actor base data's callee
    0x0041_0220, // the script extra's lookup (the cell references' `InitScript`'s)
    0x0040_4eb0, // the memory context's entry and exit (`InitScript`'s)
    0x0040_4ee0,
    0x0041_9ed0, // the script's set, its event list made and set (`InitScript`'s)
    0x005a_bf60,
    0x0041_9f80,
    0x004b_f220, // the actor base data's callee
    0x004d_1440, // the actor base data's callee
    0x004d_1610, // the actor base data's callee
    0x004d_1960, // the actor base data's callee
    0x006e_b820, // the actor base data's callee
    0x006e_bd10, // the actor base data's callee
    0x0087_f9f0, // the actor base data's callee
    0x0084_a6d0, // the actor base data's callee
    0x0084_a620, // the save/load game's change test
    0x0084_a740, // and its form-changed test
    0x0048_73d0, // GetFormHealth
    0x0047_ea30, // the actor base data's buffer save
    0x0047_ea70, // and load
    0x0048_e040, // the spell list's buffer save
    0x0048_e140, // and load
    0x0048_d8f0, // the spell list's save size
    0x0048_da20, // the spell list's save
    0x0048_dca0, // the spell list's load
    0x0086_5e70, // SaveString
    0x0048_9100, // the full name's setter
    0x0096_bbc0, // the iterator's walk
    0x00ec_782f, // the vector constructor iterator
    0x0047_a1a0, // the destructor iterator's elements: a message icon's,
    0x0040_2c40, // an icon's
    0x0048_a490, // and a texture swap model's
    0x0048_8f50, // TESModelRDT's base constructor
    0x0048_04d0, // TESBipedModelForm::InitializeDataComponent
    0x0048_0570, // and ClearDataComponent
    0x0048_9070, // TESModelRDT's destructor's callee
];

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn answer_at(addr: u32) -> u32 {
    let index = ANSWERED
        .iter()
        .position(|a| *a == addr)
        .expect("an answered callee");
    ANSWERS + 4 * index as u32
}

fn answer<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(answer_at(A)))
}

fn set_answer(e: &mut Engine, addr: u32, value: u32) {
    e.mem.set_u32(answer_at(addr), value);
}

fn slot_answer<const S: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(SLOT_ANSWERS + S))
}

/// A heap block of `size` bytes with its size in the word before it (what the resize reads).
fn heap_block(e: &mut Engine, size: u32) -> u32 {
    let block = e.mem.alloc(size.max(1) + 4);
    e.mem.set_u32(block, size);
    block + 4
}

fn copy_bytes(e: &mut Engine, to: u32, from: u32, n: u32) {
    for i in 0..n {
        let b = e.mem.u8(from + i);
        e.mem.set_u8(to + i, b);
    }
}

/// `BSSimpleList`'s removal of a node's item: the next node's moves up, the last node is cleared.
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

macro_rules! answered {
    ($e:expr, $($addr:expr),* $(,)?) => {
        $( $e.register($addr, answer::<{ $addr }>); )*
    };
}

/// The world every case starts from.
fn world(e: &mut Engine) {
    for page in [
        0x011c_5000,
        0x011c_3000,
        0x011d_d000,
        0x011d_e000,
        0x0118_7000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(SLOT_ANSWERS, 0x8000);
    for slot in SLOTS {
        e.mem.set_u32(VTABLE + slot, VT_FN + slot);
    }
    e.register(VT_FN, slot_answer::<0>);
    e.register(VT_FN + 0x10, slot_answer::<0x10>);
    e.register(VT_FN + 0x28, slot_answer::<0x28>);
    e.register(VT_FN + 0x2c, slot_answer::<0x2c>);
    e.register(VT_FN + 0x48, slot_answer::<0x48>);
    e.register(VT_FN + 0x4c, slot_answer::<0x4c>);
    e.register(VT_FN + 0xc8, slot_answer::<0xc8>);
    e.register(VT_FN + 0xdc, slot_answer::<0xdc>);
    e.register(VT_FN + 0xf0, slot_answer::<0xf0>);
    e.register(VT_FN + 0x130, slot_answer::<0x130>);
    e.register(VT_FN + 8, slot_answer::<8>);
    e.register(VT_FN + 0x60, slot_answer::<0x60>);
    e.register(VT_FN + 0x68, slot_answer::<0x68>);
    e.register(VT_FN + 0xf8, slot_answer::<0xf8>);
    e.register(VT_FN + 0xfc, slot_answer::<0xfc>);
    e.register(VT_FN + 0x100, slot_answer::<0x100>);
    e.register(VT_FN + 0x108, slot_answer::<0x108>);
    e.register(VT_FN + 0x134, slot_answer::<0x134>);
    e.register(VT_FN + 0x1a4, slot_answer::<0x1a4>);
    e.register(VT_FN + 0x1cc, slot_answer::<0x1cc>);
    e.register(VT_FN + 0x244, slot_answer::<0x244>);
    // The slot answering a float (`ST0`) as well as its bits.
    e.register(VT_FN + 0x64, |e, _| {
        let bits = e.mem.u32(SLOT_ANSWERS + 0x64);
        Ret {
            eax: bits,
            edx: 0,
            st0: f64::from(f32::from_bits(bits)),
        }
    });
    // The form-type table's packed strings and the group tag.
    for t in 0..0x79u32 {
        e.mem.set_u32(FORM_ENUM_TABLE + 12 * t + 8, 0x4d52_0000 | t);
        // Its name pointer (what `00440e30` reads), a word of its own.
        e.mem.set_u32(FORM_ENUM_TABLE + 12 * t + 4, 0x0101_0000 | t);
    }
    e.mem.set_u32(GROUP_TAG, GROUP_TAG_VALUE);
    // The seams the destructor (the script extender's, `00483669`) and `SetTemporary` (JohnnyGuitar
    // NVSE's, `0048449a`) keep: each handler notes the form it is given, so a seam not reached, or
    // given another word, shows in memory.
    e.on_site_for_test(0x0048_3669, |e, a| {
        e.mem.set_u32(SEAMS_SEEN, a[0]);
        None
    });
    e.on_site_for_test(0x0048_449a, |e, a| {
        e.mem.set_u32(SEAMS_SEEN + 4, a[0]);
        None
    });
    answered!(
        e,
        0x0047_0470,
        0x0046_ffb0,
        0x0048_6b80,
        0x0047_0140,
        0x0047_01d0,
        0x0086_3db0,
        0x0048_6ab0,
        0x0043_8af0,
        0x0040_5430,
        0x0084_4700,
        0x0046_96f0,
        0x0085_6c70,
        0x0085_a410,
        0x0084_a7c0,
        0x0084_a690,
        0x0084_a780,
        0x0047_2e60,
        0x0047_2fe0,
        0x0047_3090,
        0x0047_c070,
        0x0047_c560,
        0x0047_c5b0,
        0x0047_c600,
        0x0047_c670,
        0x0048_ce80,
        0x005b_5e40,
        0x0085_79b0,
        0x0085_7a10,
        0x0085_7aa0,
        0x0086_5e50,
        0x0040_4dc0,
        0x0047_2f60,
        0x0047_1a10,
        0x0046_9800,
        0x0043_b2b0,
        0x00b4_6360,
        0x00b4_7370,
        0x004f_15a0,
        0x0048_e960,
        0x0046_5110,
        0x0040_37d0,
        0x0040_6f60,
        0x0048_6a60,
        0x0048_6c80,
        0x0048_6dc0,
        0x0048_6d60,
        0x0048_6ca0,
    );
    e.register(ALLOCATE, |e, a| {
        if e.mem.u32(NEW_FAILS) != 0 {
            ret(0)
        } else {
            ret(heap_block(e, a[1]))
        }
    });
    e.register(OPERATOR_DELETE, |_, _| ret(0));
    Rtti::name_types(e, CAST_TYPES);
    let mut records = Rtti::new(e, RECORDS, 0x100);
    let nothing = records.class(e, &[], &[]);
    Rtti::give(e, VTABLE, nothing);
    e.register(0x00b4_6b70, |e, a| {
        let left = e.mem.u32(a[0] + 0x10).wrapping_sub(e.mem.u32(DEFLATED));
        e.mem.set_u32(a[0] + 0x10, left);
        ret(e.mem.u32(DEFLATE_STATUS))
    });
    e.register(0x0047_2890, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, (i * 13 + 5) as u8);
        }
        // A float of the case's own at the weight's offset, when it fits.
        let (bits, at) = (e.mem.u32(CHUNK_FLOAT), e.mem.u32(CHUNK_FLOAT_AT));
        if bits != 0 && at + 4 <= a[2] {
            e.mem.set_u32(a[1] + at, bits);
        }
        ret(0)
    });
    e.register(0x0040_c0e0, |e, a| {
        e.mem.set_u32(
            a[0],
            if e.mem.u32(STRING_EMPTY) != 0 {
                0
            } else {
                a[1]
            },
        );
        ret(a[0])
    });
    // The buckets' allocation: a block of its own (the map base's `memset` zeroes it).
    e.register(0x00aa_1070, |e, a| ret(heap_block(e, a[0])));
    e.register(BUFFER_REALLOC, |e, a| {
        let block = heap_block(e, a[1]);
        if a[0] != 0 {
            let old = e.mem.u32(a[0] - 4).min(a[1]);
            copy_bytes(e, block, a[0], old);
        }
        ret(block)
    });
    e.register(MAP_LOOKUP, |e, a| {
        let found = e.mem.u32(FOUND);
        if found != 0 {
            let value = e.mem.u32(LOOKUP_VALUE);
            e.mem.set_u32(a[2], value);
        }
        ret(found)
    });
    e.register(LOAD_BUFFER_READ, |e, a| {
        let word = e.mem.u32(READ_WORD);
        e.mem.set_u32(a[1], word);
        ret(0)
    });
    e.register(SAVE_LOAD_LOAD_DATA, |e, a| {
        let word = e.mem.u32(READ_WORD);
        e.mem.set_u32(a[1], word);
        ret(0)
    });
    e.register(FORM_NAME_KEY, |e, a| ret(e.mem.u32(a[0] + 0x30)));
    e.register(LIST_POP_NODE, |e, a| {
        pop_node(e, a[0]);
        ret(0)
    });
    e.register(LIST_REMOVE_ITEM, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == item {
                pop_node(e, node);
                break;
            }
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    e.register(LIST_APPEND, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        if e.mem.u32(node) == 0 && e.mem.u32(node + 4) == 0 {
            e.mem.set_u32(node, item);
            return ret(0);
        }
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, item);
        e.mem.set_u32(node + 4, new);
        ret(0)
    });
    e.register(LIST_PUSH_FRONT, |e, a| {
        let item = e.mem.u32(a[1]);
        let first = a[0];
        if e.mem.u32(first) == 0 && e.mem.u32(first + 4) == 0 {
            e.mem.set_u32(first, item);
            return ret(0);
        }
        let new = e.mem.alloc(8);
        let (old_item, old_next) = (e.mem.u32(first), e.mem.u32(first + 4));
        e.mem.set_u32(new, old_item);
        e.mem.set_u32(new + 4, old_next);
        e.mem.set_u32(first, item);
        e.mem.set_u32(first + 4, new);
        ret(0)
    });
}

/// Every type the code casts from or to.
const CAST_TYPES: &[u32] = &[
    TYPE_TES_FORM,
    TYPE_BASE_FORM_COMPONENT,
    TYPE_TES_OBJECT_REFR,
    TYPE_TES_ACTOR_BASE_DATA,
    TYPE_TES_ATTRIBUTES,
    TYPE_COMBAT_STYLE,
    TYPE_SCRIPTABLE_FORM,
    TYPE_TES_AI_FORM,
    TYPE_TES_ANIMATION,
    TYPE_TES_PACKAGE,
    TYPE_ACTOR,
    COMPONENT_TYPES[0],
    COMPONENT_TYPES[1],
    COMPONENT_TYPES[2],
    COMPONENT_TYPES[3],
    COMPONENT_TYPES[4],
    COMPONENT_TYPES[5],
    COMPONENT_TYPES[6],
    COMPONENT_TYPES[7],
    ABD_RESOLVED_TYPES[0],
    ABD_RESOLVED_TYPES[1],
    ABD_RESOLVED_TYPES[2],
    ITEM_TYPES[0],
    ITEM_TYPES[1],
    ITEM_TYPES[2],
    ITEM_TYPES[3],
];

/// The bytes of a vtable [`give_casts`] copies: the slots every test vtable has.
const VTABLE_SPAN: u32 = 0x600;

/// Gives `object` a vtable of its own, a copy of the slots of the one it has (as far as that is
/// mapped), whose class, cast from any of `sources`, finds each `(type, answer)` of `finds` at that
/// answer (whatever its distance from `object`); an answer of 0 is a type it does not find.
fn give_casts(e: &mut Engine, object: u32, sources: &[u32], finds: &[(u32, u32)]) {
    let vtable = e.mem.alloc(VTABLE_SPAN + 4) + 4;
    give_casts_at(e, object, vtable, sources, finds);
}

/// As [`give_casts`], with the vtable at `vtable` (mapped from the word before it to
/// [`VTABLE_SPAN`] bytes after).
fn give_casts_at(e: &mut Engine, object: u32, vtable: u32, sources: &[u32], finds: &[(u32, u32)]) {
    let old = e.mem.u32(object);
    for at in (0..VTABLE_SPAN).step_by(4) {
        if !e.mem.is_mapped(old.wrapping_add(at)) {
            break;
        }
        let slot = e.mem.u32(old + at);
        e.mem.set_u32(vtable + at, slot);
    }
    let finds: Vec<(u32, u32)> = finds
        .iter()
        .filter(|(_, answer)| *answer != 0)
        .map(|&(ty, answer)| (ty, answer.wrapping_sub(object)))
        .collect();
    let size = 0x40 + 0x20 * (finds.len() + sources.len()) as u32;
    let at = e.mem.alloc(size);
    let locator = Rtti::new(e, at, size).class(e, &finds, sources);
    Rtti::give(e, vtable, locator);
    e.mem.set_u32(object, vtable);
}

/// What the C runtime's natives beneath `atexit` and `sprintf` read: the thread block, its locale
/// info, the exit table and the texts ([`crt_thread`], [`crt_onexit`], [`crt_printf`]).
const CRT_AREA: u32 = 0x0304_0000;
const CRT_THREAD_BLOCK: u32 = CRT_AREA;
const CRT_LOCALE_INFO: u32 = CRT_AREA + 0x400;
const CRT_EXIT_SECTION: u32 = CRT_AREA + 0xc00;
const CRT_EXIT_TABLE: u32 = CRT_AREA + 0xd00;
/// The FLS getter the TLS slot holds: it hands out the thread block.
const CRT_FLS_GETTER: u32 = 0x00ff_e000;

/// The thread block `__getptd_noexit` and the pointer routines find: `TlsGetValue` answers the FLS
/// getter, which hands out the block; `GetLastError` and `SetLastError` keep nothing. The block
/// has no `EncodePointer` or `DecodePointer`, so pointers encode to themselves, and its locale info
/// is the global one, so `_LocaleUpdate` brings nothing up to date; no byte is a lead byte.
fn crt_thread(e: &mut Engine) {
    for page in [0x011c_1000, 0x011c_2000, CRT_AREA] {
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
}

/// What `__onexit` (under `atexit`) reads, native or translated: the exit lock's section (entered
/// and left through `EnterCriticalSection` and `LeaveCriticalSection`), and an empty exit table,
/// its start and end kept encoded, in a block `_msize` says has room, so it takes the function
/// and answers it.
fn crt_onexit(e: &mut Engine) {
    crt_thread(e);
    e.mem.set_u32(0x011c_28a8 + 8 * 8, CRT_EXIT_SECTION);
    e.register(0x00fd_f05c, |_, _| ret(0));
    e.register(0x00fd_f100, |_, _| ret(0));
    e.map(0x0127_1000, 0x1000);
    e.mem.set_u32(0x0127_1a8c, CRT_EXIT_TABLE);
    e.mem.set_u32(0x0127_1a88, CRT_EXIT_TABLE);
    e.register(0x00ec_d31f, |_, _| ret(0x100));
}

/// What `sprintf` (and `_output_l` under it) reads: LIBCMT's `__lookuptable` (each character's
/// class in the low nibble of its byte at `010f3080`, each class and state's next state in the
/// high nibble at `010f30a0 + class * 8 + state`) and the formats the forms hand it, here texts of
/// the test's own with the exe's conversions.
fn crt_printf(e: &mut Engine) {
    crt_thread(e);
    e.map(0x010f_3000, 0x1000);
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
    e.map(0x0106_8000, 0x1000);
    e.mem.set_cstr(0x0106_8cd8, b"%s Picked Package %s (%s)");
    e.mem.set_cstr(0x0106_8780, b"Package '%s' is invalid");
    e.mem.set_cstr(0x0106_8764, b"radius %d distance %.02f");
    // `%f` goes to `_cfltcvt`, kept encoded: the C runtime's own (`00ed246b`), which reads the
    // locale's decimal point (the first text of its `lconv`, `+0xbc`).
    e.mem.set_u32(0x011c_1cec, 0x00ed_246b);
    // `%s` of a null text prints the C runtime's "(null)" (`011c1de8` points at it).
    e.mem.set_u32(0x011c_1de8, CRT_LOCALE_INFO + 0x320);
    e.mem.set_cstr(CRT_LOCALE_INFO + 0x320, b"(null)");
    e.mem
        .set_u32(CRT_LOCALE_INFO + 0xbc, CRT_LOCALE_INFO + 0x300);
    e.mem
        .set_u32(CRT_LOCALE_INFO + 0x300, CRT_LOCALE_INFO + 0x310);
    e.mem.set_cstr(CRT_LOCALE_INFO + 0x310, b".");
}

/// Whether the form map's lookup finds its value (a word beside the answers).
fn set_found(e: &mut Engine, found: bool) {
    e.mem.set_u32(FOUND, u32::from(found));
}

/// A form: the test vtable, a type, flags and an id; no source files; no name key.
fn form(e: &mut Engine, kind: u32, flags: u32, id: u32) -> u32 {
    let f = e.mem.alloc(0x40);
    e.mem.set_u32(f, VTABLE);
    e.mem.set_u8(f + 4, kind as u8);
    e.mem.set_u32(f + 8, flags);
    e.mem.set_u32(f + 0xc, id);
    f
}

/// A file `TESFile::GetMaster` accepts (`master`: bit 0 of its flags) or not, with no next file, an
/// empty master list, compile index 0 and no chunk.
fn file(e: &mut Engine, master: bool) -> u32 {
    let f = e.mem.alloc(0x410);
    e.mem.set_u32(f + FILE_FLAGS, 0x40 | u32::from(master));
    f
}

/// The form's source file list: the first node (embedded at +0x10) holds `files[0]`, each further
/// file a node of its own (a 0 is a node without a file).
fn set_files(e: &mut Engine, form: u32, files: &[u32]) {
    let mut node = form + 0x10;
    for (i, f) in files.iter().enumerate() {
        if i > 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, *f);
    }
}

/// The form array: `count` slots of other forms, `form` at `at` when given.
fn form_list(e: &mut Engine, count: u32, holds: Option<(u32, u32)>) -> u32 {
    let list = e.mem.alloc(0x18);
    let items = e.mem.alloc(4 * count.max(1));
    for i in 0..count {
        let other = form(e, 0x20, 2, 0x100 + i);
        e.mem.set_u32(items + 4 * i, other);
    }
    if let Some((form, at)) = holds {
        e.mem.set_u32(items + 4 * at, form);
    }
    e.mem.set_u32(list, VTABLE);
    e.mem.set_u32(list + 4, items);
    e.mem.set_u32(list + 0xc, count);
    list
}

/// The registries, the save games and the data handler, each there or not, the form listed in the
/// array when `listed` (2: there and listed, 1: there, 0: no array).
fn registries(e: &mut Engine, map: bool, listed: u32, handler: bool, save_games: bool, form: u32) {
    if map {
        let m = self::form(e, 0x7f, 0, 0);
        e.mem.set_u32(FORM_MAP, m);
        let names = self::form(e, 0x7f, 0, 0);
        e.mem.set_u32(EDITOR_ID_MAP, names);
    }
    match listed {
        2 => {
            let list = form_list(e, 3, Some((form, 1)));
            e.mem.set_u32(FORM_LIST, list);
        }
        1 => {
            let list = form_list(e, 2, None);
            e.mem.set_u32(FORM_LIST, list);
        }
        _ => {}
    }
    if handler {
        let h = e.mem.alloc(0x630);
        e.mem.set_u32(DATA_HANDLER, h);
    }
    if save_games {
        let s = e.mem.alloc(0x20);
        e.mem.set_u32(SAVE_LOAD_GAME, s);
        let b = e.mem.alloc(0x20);
        e.mem.set_u32(BGS_SAVE_LOAD_GAME, b);
    }
}

/// The record writer's buffer, as `StartForm` leaves it: a 0x18 byte header.
fn record_buffer(e: &mut Engine) {
    let buffer = heap_block(e, 0x18);
    for i in 0..0x18 {
        e.mem.set_u8(buffer + i, (i as u8 + 1).wrapping_mul(0x11));
    }
    e.mem.set_u32(SAVE_BUFFER, buffer);
    e.mem.set_u32(SAVE_BUFFER_SIZE, 0x18);
}

/// A block of `size` bytes of data, each byte its own.
fn data(e: &mut Engine, size: u32) -> u32 {
    let d = heap_block(e, size);
    for i in 0..size {
        e.mem.set_u8(d + i, (i * 7 + 3) as u8);
    }
    d
}

/// Every test runs with this family and the families its typed calls reach (the leaves', the C
/// runtime's: `memcpy` and `memset` run as they are), and leaves the bodies done in place out of
/// the translation's calls. The maps' lookup (dispatch's `00853130`) and set (the save family's
/// `00844700`) are doubles over the test's stand-in maps, so those families are not named: their
/// typed calls go by address to the doubles on both sides (both families, like this one, run on
/// every thread).
fn forms_cases(d: Diff) -> Diff {
    d.family_with_doubles(&FORMS)
        .family(&leaf::LEAVES)
        .family_with_doubles(&CRT)
        .goes_by_address(&[0x0085_3130, 0x0084_4700])
        .ignore_calls(IN_PLACE)
}

/// The cases several tests share, as steps of the `Diff` chain, so that each test is one statement
/// from its `Diff::new` to its `.run().assert_same()`.
trait Cases {
    fn forms(self) -> Diff;
    fn flag_setter(self) -> Diff;
    fn change_call(self) -> Diff;
    fn forwarder(self) -> Diff;
    fn value_chunk(self) -> Diff;
    fn map_object(self) -> Diff;
    fn chunk_writer(self, values: &'static [u32]) -> Diff;
}

impl Cases for Diff {
    fn forms(self) -> Diff {
        forms_cases(self)
    }
    fn flag_setter(self) -> Diff {
        flag_setter_cases(self)
    }
    fn change_call(self) -> Diff {
        change_call_cases(self)
    }
    fn forwarder(self) -> Diff {
        forwarder_cases(self)
    }
    fn value_chunk(self) -> Diff {
        value_chunk_cases(self)
    }
    fn map_object(self) -> Diff {
        map_object_cases(self)
    }
    fn chunk_writer(self, values: &'static [u32]) -> Diff {
        chunk_writer_cases(self, values)
    }
}

const WORDS: &[u32] = &[0, 1, 0x7fff_ffff, 0x8000_0000, 0xffff_ffff];
const FLAGS: &[u32] = &[0, 0xffff_ffff, 0x0f0f_0f0f];
const TEMPORARY: &[u32] = &[0, 0x4000];

#[test]
fn handler_loading_file() {
    Diff::new(entry!(0x0048_35e0, tesform::handler_loading_file(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            world(e);
            let h = e.mem.alloc(0x210);
            e.mem.set_u32(h + 0x20c, case.word(0));
            vec![h]
        })
        .run()
        .assert_same();
}

/// A form with the registries, the save games and the handler around it, for the destructor's
/// cases: (temporary or not, the forms left after it, the save games there or not).
fn dying_form(e: &mut Engine, flags: u32, count: u32, save_games: bool) -> u32 {
    world(e);
    let f = form(e, 0x20, flags, 0x0100_0abc);
    registries(e, true, 2, true, save_games, f);
    e.mem.set_u32(FORM_COUNT, count);
    f
}

#[test]
fn scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_3600,
        tesform::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .forms()
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(TEMPORARY),
        Input::Of(&[1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let f = dying_form(e, case.word(1), case.word(2), case.word(3) != 0);
        vec![f, case.word(0)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn destructor() {
    Diff::new(entry!(0x0048_3630, tesform::destructor(u32)))
        .forms()
        .inputs(&[Input::Of(TEMPORARY), Input::Of(&[1, 2]), Input::Flag])
        .setup(|e, case| vec![dying_form(e, case.word(0), case.word(1), case.word(2) != 0)])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The form types the component visits tell apart: none, the 0x39 sub-object, the rest.
const VISIT_TYPES: &[u32] = &[
    0x11, 0x3a, 0x3d, 0x40, 0x41, 0x42, 0x43, 0x49, 0x69, 0x39, 0x05, 0x6a,
];

#[test]
fn each_component_slot_0() {
    Diff::new(entry!(0x0048_3720, tesform::each_component_slot_0(u32)))
        .forms()
        .inputs(&[Input::Of(VISIT_TYPES)])
        .setup(|e, case| {
            world(e);
            vec![form(e, case.word(0), 0, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn each_component_slot_1() {
    Diff::new(entry!(0x0048_3870, tesform::each_component_slot_1(u32)))
        .forms()
        .inputs(&[Input::Of(VISIT_TYPES)])
        .setup(|e, case| {
            world(e);
            vec![form(e, case.word(0), 0, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_by_id() {
    Diff::new(entry!(0x0048_39c0, tesform::form_by_id(u32) -> u32))
        .forms()
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 0x14, 0xff00_0001])])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                let m = form(e, 0x7f, 0, 0);
                e.mem.set_u32(FORM_MAP, m);
            }
            set_found(e, case.word(1) != 0);
            e.mem.set_u32(LOOKUP_VALUE, 0x0bad_f00d);
            vec![case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn create_registries() {
    Diff::new(entry!(0x0048_3a50, tesform::create_registries()))
        .forms()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            for (i, global) in [FORM_MAP, EDITOR_ID_MAP, FORM_LIST].into_iter().enumerate() {
                if case.word(i) != 0 {
                    e.mem.set_u32(global, 0x0123_4560 + i as u32);
                }
            }
            e.mem.set_u32(NEW_FAILS, case.word(3));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy_registries() {
    Diff::new(entry!(0x0048_3b80, tesform::destroy_registries()))
        .forms()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            for (i, global) in [FORM_MAP, EDITOR_ID_MAP, FORM_LIST].into_iter().enumerate() {
                if case.word(i) != 0 {
                    let object = form(e, 0x7f, 0, i as u32);
                    e.mem.set_u32(global, object);
                }
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn remove_from_data_structures() {
    Diff::new(entry!(
        0x0048_3c70,
        tesform::remove_from_data_structures(u32)
    ))
    .forms()
    .inputs(&[
        Input::Of(TEMPORARY),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        let f = form(e, 0x20, case.word(0), 0x0100_0abc);
        registries(
            e,
            case.word(1) != 0,
            case.word(2),
            case.word(3) != 0,
            false,
            f,
        );
        vec![f]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn save() {
    Diff::new(entry!(0x0048_3d20, tesform::save(u32, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(TEMPORARY), Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            world(e);
            set_answer(e, FILE_ADD_FORM, case.word(1));
            let f = form(e, 0x20, case.word(0), 0x14);
            vec![f, file(e, true)]
        })
        .run()
        .assert_same();
}

#[test]
fn write_to_file() {
    Diff::new(entry!(0x0048_3fc0, tesform::write_to_file(u32, u32) -> u8))
        .forms()
        .inputs(&[
            Input::Of(&[0, 0x4000, 0x20, 0x4020]),
            Input::Of(&[0, 1, 0x1ff]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x28, case.word(1));
            let f = form(e, 0x20, case.word(0), 0x14);
            vec![f, file(e, false)]
        })
        .run()
        .assert_same();
}

/// Form types whose ranks the file order tells apart: the four ranked apart and some others.
const RANKED_TYPES: &[u32] = &[0, 1, 0x29, 0x67, 0x6c, 0x73, 0x74];

#[test]
fn type_ranks_before() {
    Diff::new(entry!(0x0048_4020, tesform::type_ranks_before(u32, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(RANKED_TYPES), Input::Of(RANKED_TYPES)])
        .setup(|e, case| {
            world(e);
            let a = form(e, case.word(0), 0, 1);
            let b = form(e, case.word(1), 0, 2);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn goes_before_group() {
    // 100: no record; 101: a record that is not a group; else the group type.
    Diff::new(entry!(0x0048_4150, tesform::goes_before_group(u32, u32) -> bool))
        .forms()
        .inputs(&[
            Input::Of(&[100, 101, 0, 1, 2, 3, 4, 5, 6, 7, 8]),
            Input::Of(&[0x23, 0x28, 0x3a, 0x41, 0x67]),
        ])
        .setup(|e, case| {
            world(e);
            let f = form(e, case.word(1), 0, 1);
            let record = match case.word(0) {
                100 => 0,
                kind => {
                    let r = e.mem.alloc(0x18);
                    let tag = if kind == 101 {
                        0x4f4e_5055
                    } else {
                        GROUP_TAG_VALUE
                    };
                    e.mem.set_u32(r, tag);
                    e.mem.set_u32(r + 8, 0x5452_4f46);
                    e.mem.set_u32(r + 0xc, kind);
                    r
                }
            };
            vec![f, record]
        })
        .run()
        .assert_same();
}

#[test]
fn set_temporary() {
    Diff::new(entry!(0x0048_4490, tesform::set_temporary(u32)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(TEMPORARY), Input::Of(&[0, 2])])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x20, case.word(1), 0x0100_0abc);
            registries(e, true, case.word(2), true, case.word(0) != 0, f);
            vec![f]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// A flag setter's cases: on or off, over forms whose flags are all clear, all set or mixed.
fn flag_setter_cases(d: Diff) -> Diff {
    d.forms()
        .inputs(&[Input::Flag, Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, case.word(1), 0x14), case.word(0)]
        })
}

#[test]
fn set_flag_1() {
    Diff::new(entry!(0x0048_44f0, tesform::set_flag_1(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_delete() {
    Diff::new(entry!(0x0048_4530, tesform::set_delete(u32, u8)))
        .flag_setter()
        .inputs(&[Input::Of(&[0, 1, 0x80, 0x100]), Input::Of(FLAGS)])
        .run()
        .assert_same();
}

#[test]
fn set_empty() {
    Diff::new(entry!(0x0048_4580, tesform::set_empty(u32, bool)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(FLAGS)])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, case.word(1), 0x14), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_flag_2000() {
    Diff::new(entry!(0x0048_4610, tesform::set_flag_2000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_800000() {
    Diff::new(entry!(0x0048_4650, tesform::set_flag_800000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_destructible() {
    Diff::new(entry!(0x0048_46a0, tesform::set_destructible(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_4000000() {
    Diff::new(entry!(0x0048_46e0, tesform::set_flag_4000000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_listed_flag() {
    Diff::new(entry!(0x0048_4730, tesform::set_listed_flag(u32, bool)))
        .forms()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 2, 0x4000, 0x4002]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x20, case.word(1), 0x14);
            registries(e, false, case.word(2), false, false, f);
            vec![f, case.word(0)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn set_flag_400() {
    Diff::new(entry!(0x0048_4860, tesform::set_flag_400(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_40() {
    Diff::new(entry!(0x0048_48b0, tesform::set_flag_40(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_10000() {
    Diff::new(entry!(0x0048_4900, tesform::set_flag_10000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_20000() {
    Diff::new(entry!(0x0048_4950, tesform::set_flag_20000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_100000() {
    Diff::new(entry!(0x0048_4990, tesform::set_flag_100000(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_200() {
    Diff::new(entry!(0x0048_49d0, tesform::set_flag_200(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_40_again() {
    Diff::new(entry!(0x0048_4a10, tesform::set_flag_40_again(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_fire_off() {
    Diff::new(entry!(0x0048_4a70, tesform::set_fire_off(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_flag_8() {
    Diff::new(entry!(0x0048_4ab0, tesform::set_flag_8(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

#[test]
fn set_disabled() {
    Diff::new(entry!(0x0048_4af0, tesform::set_disabled(u32, bool)))
        .flag_setter()
        .run()
        .assert_same();
}

/// Ids on both sides of the low range's bounds.
const IDS: &[u32] = &[0, 1, 0x7ff, 0x800, 0x0100_0001, 0xffff_ffff];

#[test]
fn id_in_low_range() {
    Diff::new(entry!(0x0048_4b40, tesform::id_in_low_range(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(IDS)])
        .setup(|e, case| {
            world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// A change call's cases: the change words, with the save game there.
fn change_call_cases(d: Diff) -> Diff {
    d.forms().inputs(&[Input::Of(WORDS)]).setup(|e, case| {
        world(e);
        let f = form(e, 0x20, 0, 0x14);
        registries(e, false, 0, false, true, f);
        vec![f, case.word(0)]
    })
}

#[test]
fn add_change() {
    Diff::new(entry!(0x0048_4b60, tesform::add_change(u32, u32)))
        .change_call()
        .run()
        .assert_same();
}

#[test]
fn force_change() {
    Diff::new(entry!(0x0048_4b90, tesform::force_change(u32, u32)))
        .change_call()
        .run()
        .assert_same();
}

#[test]
fn change_sibling() {
    Diff::new(entry!(0x0048_4bc0, tesform::change_sibling(u32, u32)))
        .change_call()
        .run()
        .assert_same();
}

#[test]
fn flags_save_size() {
    Diff::new(entry!(0x0048_4bf0, tesform::flags_save_size(u32, u32) -> u16))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, 0x14), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn save_flags() {
    Diff::new(entry!(0x0048_4c20, tesform::save_flags(u32, u32)))
        .change_call()
        .run()
        .assert_same();
}

#[test]
fn load_game() {
    Diff::new(entry!(0x0048_4c50, tesform::load_game(u32, u32, u32)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 3]),
            Input::Flag,
            Input::Of(&[0, 0xffff_ffff, 0x5a5a_5a5a]),
            Input::Of(&[0, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x20, case.word(3), 0x14);
            registries(e, false, 0, false, true, f);
            give_casts(
                e,
                f,
                &[TYPE_TES_FORM],
                &[(TYPE_TES_OBJECT_REFR, if case.word(1) != 0 { f } else { 0 })],
            );
            e.mem.set_u32(READ_WORD, case.word(2));
            vec![f, case.word(0), 0x77]
        })
        .run()
        .assert_same();
}

/// A forwarder's cases: two words, with the save game there.
fn forwarder_cases(d: Diff) -> Diff {
    d.forms()
        .inputs(&[Input::Of(WORDS), Input::Of(&[0, 4, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x20, 0, 0x14);
            registries(e, false, 0, false, true, f);
            vec![f, case.word(0), case.word(1)]
        })
}

#[test]
fn save_game_data_old() {
    Diff::new(entry!(
        0x0048_4ce0,
        tesform::save_game_data_old(u32, u32, u32)
    ))
    .forwarder()
    .run()
    .assert_same();
}

#[test]
fn load_game_data_old() {
    // The double writes the read word at the buffer: give it a real one.
    Diff::new(entry!(
        0x0048_4d00,
        tesform::load_game_data_old(u32, u32, u32)
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 4, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        let f = form(e, 0x20, 0, 0x14);
        registries(e, false, 0, false, true, f);
        e.mem.set_u32(READ_WORD, 0x1357_9bdf);
        let buffer = e.mem.alloc(8);
        vec![f, buffer, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn save_numeric_id() {
    Diff::new(entry!(0x0048_4d20, tesform::save_numeric_id(u32, u32, u32)))
        .forwarder()
        .run()
        .assert_same();
}

#[test]
fn load_numeric_id() {
    Diff::new(entry!(0x0048_4d40, tesform::load_numeric_id(u32, u32, u32)))
        .forwarder()
        .run()
        .assert_same();
}

#[test]
fn write_flags() {
    Diff::new(entry!(0x0048_4d60, tesform::write_flags(u32, u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let buffer = e.mem.alloc(0x20);
            e.mem.set_u32(buffer + SAVE_KIND_AT, case.word(0));
            vec![form(e, 0x20, 0x1234_5678, 0x14), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn read_flags() {
    Diff::new(entry!(0x0048_4da0, tesform::read_flags(u32, u32)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 0xffff_ffff, 0x5a5a_5a5a]),
            Input::Of(&[0, 0xffff_ffff]),
            // JIP LN's G45: off; on with no handler; on, its handler adding 0x400000 to the mask.
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0xf0, case.word(1));
            e.mem.set_u32(READ_WORD, case.word(2));
            if case.word(4) != 0 {
                e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
            }
            if case.word(4) == 2 {
                e.on_site_for_test(0x0048_4e03, |_, a| Some(a[0] | 0x40_0000));
            }
            let buffer = e.mem.alloc(0x20);
            e.mem.set_u32(buffer + SAVE_KIND_AT, case.word(0));
            vec![form(e, 0x20, case.word(3), 0x14), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn has_low_id() {
    Diff::new(entry!(0x0048_4e40, tesform::has_low_id(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(IDS)])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, case.word(0))]
        })
        .run()
        .assert_same();
}

/// A form whose source file list has this shape: 0 empty; 1 one file; 2 a file, a node without
/// one, a file; 3 a node without a file, then three files; 4 two nodes without files.
fn form_with_files(e: &mut Engine, shape: u32) -> u32 {
    world(e);
    let f = form(e, 0x20, 0, 0x0100_0abc);
    let (a, b, c) = (file(e, true), file(e, false), file(e, true));
    match shape {
        1 => set_files(e, f, &[a]),
        2 => set_files(e, f, &[a, 0, b]),
        3 => set_files(e, f, &[0, a, b, c]),
        4 => set_files(e, f, &[0, 0]),
        _ => {}
    }
    f
}

#[test]
fn get_file() {
    Diff::new(entry!(0x0048_4e60, tesform::get_file(u32, i32) -> u32))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 2, 5, 0xffff_ffff, 0xffff_fffe]),
        ])
        .setup(|e, case| vec![form_with_files(e, case.word(0)), case.word(1)])
        .run()
        .assert_same();
}

#[test]
fn get_owner_master() {
    // No list shape with a node of no file before the list's end: the exe asks `GetMaster` of every
    // node's file, and of a null one it would read at 0x3e8.
    Diff::new(entry!(0x0048_4ee0, tesform::get_owner_master(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 5])])
        .setup(|e, case| {
            if case.word(0) == 5 {
                // Masters and other files mixed: master, file, master, file.
                world(e);
                let f = form(e, 0x20, 0, 1);
                let files = [file(e, true), file(e, false), file(e, true), file(e, false)];
                set_files(e, f, &files);
                return vec![f];
            }
            vec![form_with_files(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn set_file() {
    // The file: 0 none; 1 a master; 2 another file; 3 a file the list holds; 4 a file whose
    // chain ends in a master.
    Diff::new(entry!(0x0048_4f50, tesform::set_file(u32, u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x20, 0, 1);
            let (m1, n1, m2, n2) = (file(e, true), file(e, false), file(e, true), file(e, false));
            match case.word(1) {
                1 => set_files(e, f, &[m1]),
                2 => set_files(e, f, &[n1, m1]),
                3 => set_files(e, f, &[m1, n1, m2, n2]),
                4 => set_files(e, f, &[n1, 0]),
                5 => set_files(e, f, &[n1, n2, m1]),
                _ => {}
            }
            let given = match case.word(0) {
                0 => 0,
                1 => file(e, true),
                2 => file(e, false),
                3 => n1,
                _ => {
                    let root = file(e, true);
                    let given = file(e, false);
                    e.mem.set_u32(given + FILE_PARENT, root);
                    given
                }
            };
            vec![f, given]
        })
        .run()
        .assert_same();
}

#[test]
fn load_form() {
    Diff::new(entry!(0x0048_5110, tesform::load_form(u32, u32)))
        .forms()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, 1), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn copy() {
    Diff::new(entry!(0x0048_5130, tesform::copy(u32, u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 0x0101_1584])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x130, case.word(0));
            let other = form(e, 0x30, 0, 2);
            vec![form(e, 0x20, 0, 1), other]
        })
        .run()
        .assert_same();
}

#[test]
fn compare() {
    Diff::new(entry!(0x0048_5170, tesform::compare(u32, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 0x0101_1584])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x130, case.word(0));
            let other = form(e, 0x30, 0, 2);
            vec![form(e, 0x20, 0, 1), other]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_all_components() {
    Diff::new(entry!(0x0048_51b0, tesform::copy_all_components(u32, u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            let other = if case.word(0) != 0 {
                form(e, 0x30, 0, 2)
            } else {
                0
            };
            vec![form(e, 0x20, 0, 1), other]
        })
        .run()
        .assert_same();
}

#[test]
fn compare_all_components() {
    Diff::new(entry!(
        0x0048_5270,
        tesform::compare_all_components(u32, u32) -> u8
    ))
    .forms()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x101])])
    .setup(|e, case| {
        world(e);
        set_answer(e, COMPONENTS_COMPARE, case.word(1));
        let other = if case.word(0) != 0 {
            form(e, 0x30, 0, 2)
        } else {
            0
        };
        vec![form(e, 0x20, 0, 1), other]
    })
    .run()
    .assert_same();
}

#[test]
fn copy_from() {
    Diff::new(entry!(0x0048_5340, tesform::copy_from(u32, u32)))
        .forms()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 2, 0x4000, 0x4002]),
            Input::Of(&[0, 2, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let source = form(e, 0x31, case.word(2), 2);
            let component = source + 0x18;
            let found = if case.word(0) != 0 { source } else { 0 };
            give_casts(
                e,
                component,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_FORM, found)],
            );
            vec![form(e, 0x20, case.word(1), 1), component]
        })
        .run()
        .assert_same();
}

#[test]
fn differs_from() {
    // The keys: 0 neither has one; 1 both the same; 2 they differ; 3 only the other has one.
    // The flags: 0 the same; 1 apart only in 0x4000 and 0xb; 2 apart elsewhere.
    Diff::new(entry!(0x0048_53e0, tesform::differs_from(u32, u32) -> bool))
        .forms()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            world(e);
            let flags = 0x0000_1230;
            let theirs = match case.word(4) {
                0 => flags,
                1 => flags ^ 0x400b,
                _ => flags ^ 0x0010_0000,
            };
            let this = form(e, 0x20, flags, 1);
            let kind = if case.word(1) != 0 { 0x20 } else { 0x21 };
            let source = form(e, kind, theirs, 2);
            let (mine_key, their_key) = match case.word(2) {
                0 => (0, 0),
                1 => (7, 7),
                2 => (7, 8),
                _ => (0, 9),
            };
            e.mem.set_u32(this + 0x30, mine_key);
            e.mem.set_u32(source + 0x30, their_key);
            set_answer(e, STRING_COMPARE, case.word(3));
            let found = if case.word(0) != 0 { source } else { 0 };
            give_casts(
                e,
                source + 0x18,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_FORM, found)],
            );
            vec![this, source + 0x18]
        })
        .run()
        .assert_same();
}

/// A record for the top group tests: 0 none; 1 not a group; 2 a group of type 1; 3 a top group
/// labelled with the form's type; 4 a top group labelled with another.
fn top_record(e: &mut Engine, kind: u32, form_type: u32) -> u32 {
    if kind == 0 {
        return 0;
    }
    let r = e.mem.alloc(0x18);
    e.mem.set_u32(
        r,
        if kind == 1 {
            0x1234_5678
        } else {
            GROUP_TAG_VALUE
        },
    );
    e.mem.set_u32(r + 0xc, u32::from(kind == 2));
    let label = if kind == 4 { form_type + 1 } else { form_type };
    e.mem.set_u32(r + 8, 0x4d52_0000 | label);
    r
}

#[test]
fn is_own_top_group() {
    Diff::new(entry!(
        0x0048_54e0,
        tesform::is_own_top_group(u32, u32, u32, u32) -> bool
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0x20, 0x45])])
    .setup(|e, case| {
        world(e);
        let f = form(e, case.word(1), 0, 1);
        let r = top_record(e, case.word(0), case.word(1));
        vec![f, r, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn fill_top_group() {
    Diff::new(entry!(0x0048_5530, tesform::fill_top_group(u32, u32, u32)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 0x100])])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x2a, 0, 1);
            let r = if case.word(0) != 0 {
                let r = e.mem.alloc(0x18);
                for i in 0..0x18 {
                    e.mem.set_u8(r + i, 0xcc);
                }
                r
            } else {
                0
            };
            vec![f, r, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn start_form() {
    Diff::new(entry!(0x0048_55a0, tesform::start_form(u32)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 0x4000, 0xffff_bfff]),
            Input::Of(&[1, 2, 0x29]),
        ])
        .setup(|e, case| {
            world(e);
            vec![form(e, case.word(1), case.word(0), 0x0100_0abc)]
        })
        .run()
        .assert_same();
}

#[test]
fn close_form() {
    Diff::new(entry!(0x0048_5680, tesform::close_form(u32)))
        .forms()
        .inputs(&[Input::Of(TEMPORARY), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u32(SAVE_BUFFER_SIZE, 0x40);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            vec![form(e, 0x20, case.word(0), 1)]
        })
        .run()
        .assert_same();
}

/// A chunk writer's cases: big-endian or not, with the record buffer started.
fn chunk_writer_cases(d: Diff, values: &'static [u32]) -> Diff {
    d.forms()
        .inputs(&[Input::Flag, Input::Of(values)])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let n = case.word(1);
            vec![0x4c4c_5546, data(e, 4 * n.max(1)), n]
        })
}

const COUNTS: &[u32] = &[0, 1, 3];

#[test]
fn add_chunk() {
    Diff::new(entry!(0x0048_56d0, tesform::add_chunk(u32)))
        .forms()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            vec![0x4c4c_5546]
        })
        .run()
        .assert_same();
}

#[test]
fn add_chunk_array() {
    Diff::new(entry!(0x0048_56f0, tesform::add_chunk_array(u32, u32, u32)))
        .chunk_writer(&[0, 1, 6, 0x100])
        .run()
        .assert_same();
}

#[test]
fn add_chunk_array_words() {
    Diff::new(entry!(
        0x0048_5710,
        tesform::add_chunk_array_words(u32, u32, u32)
    ))
    .chunk_writer(COUNTS)
    .run()
    .assert_same();
}

#[test]
fn add_chunk_array_halves() {
    Diff::new(entry!(
        0x0048_5730,
        tesform::add_chunk_array_halves(u32, u32, u32)
    ))
    .chunk_writer(COUNTS)
    .run()
    .assert_same();
}

#[test]
fn add_chunk_array32() {
    Diff::new(entry!(
        0x0048_5750,
        tesform::add_chunk_array32(u32, u32, u32)
    ))
    .chunk_writer(COUNTS)
    .run()
    .assert_same();
}

#[test]
fn add_chunk_array16() {
    Diff::new(entry!(
        0x0048_5820,
        tesform::add_chunk_array16(u32, u32, u32)
    ))
    .chunk_writer(COUNTS)
    .run()
    .assert_same();
}

/// A one-value chunk's cases: big-endian or not, the value.
fn value_chunk_cases(d: Diff) -> Diff {
    d.forms()
        .inputs(&[Input::Flag, Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            vec![0x4c4c_5546, case.word(1)]
        })
}

#[test]
fn add_chunk_byte() {
    Diff::new(entry!(0x0048_58f0, tesform::add_chunk_byte(u32, u32)))
        .value_chunk()
        .run()
        .assert_same();
}

#[test]
fn add_chunk_word() {
    Diff::new(entry!(0x0048_5910, tesform::add_chunk_word(u32, u32)))
        .value_chunk()
        .run()
        .assert_same();
}

#[test]
fn add_chunk_half() {
    Diff::new(entry!(0x0048_5950, tesform::add_chunk_half(u32, u32)))
        .value_chunk()
        .run()
        .assert_same();
}

#[test]
fn add_chunk_data() {
    Diff::new(entry!(0x0048_5990, tesform::add_chunk_data(u32, u32, u32)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(&[0, 1, 6, 0xffff, 0x1_0000])])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let size = case.word(1);
            vec![0x4c4c_5546, data(e, size), size]
        })
        .run()
        .assert_same();
}

#[test]
fn grow_chunk() {
    Diff::new(entry!(0x0048_5a70, tesform::grow_chunk(u32, u32, u16) -> bool))
        .forms()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 0xfff0, 0xffff]),
            Input::Of(&[0, 1, 0x10, 0xffff]),
        ])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let chunk = e.mem.alloc(8);
            e.mem.set_u32(chunk, 0x4c4c_5546);
            e.mem.set_u16(chunk + 4, case.word(1) as u16);
            vec![form(e, 0x20, 0, 1), chunk, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn free_form_buffer() {
    Diff::new(entry!(0x0048_5b30, tesform::free_form_buffer(u32)))
        .forms()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                record_buffer(e);
            }
            vec![form(e, 0x20, 0, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn packed_id() {
    Diff::new(entry!(0x0048_5b60, tesform::packed_id(u32) -> u32))
        .forms()
        // Shapes with a file (the exe reads the first file's master list, at 0x3ec of a null one).
        .inputs(&[Input::Of(&[1, 2, 3]), Input::Flag])
        .setup(|e, case| {
            let f = form_with_files(e, case.word(0));
            // The first file's masters (its list at +0x3ec): empty, or holding a master.
            let first = match e.mem.u32(f + 0x10) {
                0 => e.mem.u32(e.mem.u32(f + 0x14)),
                file => file,
            };
            if case.word(1) != 0 {
                let m = file(e, true);
                e.mem.set_u32(first + FILE_MASTERS, m);
            }
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn low_id() {
    Diff::new(entry!(0x0048_5bc0, tesform::low_id(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(IDS)])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn same_low_id() {
    Diff::new(entry!(0x0048_5be0, tesform::same_low_id(u32, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(IDS), Input::Of(&[1, 0x0200_0001, 0x800])])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn set_form_id() {
    // The new id: 0 the same as the old; 1 another; 2 none.
    Diff::new(entry!(0x0048_5c10, tesform::set_form_id(u32, u32, bool)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(TEMPORARY),
            Input::Of(&[0, 0x0100_0abc]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            let old = case.word(2);
            let f = form(e, 0x20, case.word(1), old);
            registries(e, true, 0, true, false, f);
            let new = match case.word(0) {
                0 => old,
                1 => 0x0200_0def,
                _ => 0,
            };
            vec![f, new, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn add_compile_index() {
    Diff::new(entry!(0x0048_5d50, tesform::add_compile_index(u32, u32)))
        .forms()
        .inputs(&[
            Input::Of(&[0x5, 0x0100_0abc, 0xff00_0001]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            registries(e, false, 0, false, true, 0);
            let id = e.mem.alloc(4);
            e.mem.set_u32(id, case.word(0));
            // The given file's compile index 4, the indexed one's 0x84.
            let f = if case.word(1) != 0 { file(e, false) } else { 0 };
            if f != 0 {
                e.mem.set_u8(f + FILE_COMPILE_INDEX_AT, 4);
            }
            let indexed = if case.word(2) != 0 { file(e, true) } else { 0 };
            if indexed != 0 {
                e.mem.set_u8(indexed + FILE_COMPILE_INDEX_AT, 0x84);
            }
            set_answer(e, FILE_GET_INDEX_FILE, indexed);
            vec![id, f]
        })
        .run()
        .assert_same();
}

/// The form-type table as the exe holds it before the constructor packs it: each entry's type
/// byte and its four characters (`table`: 0 good; 1 one entry out of order and two with the same
/// string).
fn fresh_form_table(e: &mut Engine, table: u32) {
    for t in 0..0x79u32 {
        let entry = FORM_ENUM_TABLE + 12 * t;
        let text = e.mem.alloc(8);
        let chars = [b'A' + (t % 26) as u8, b'a' + (t / 26) as u8, 0xc3, b'Z'];
        for (i, c) in chars.into_iter().enumerate() {
            e.mem.set_u8(text + i as u32, c);
        }
        e.mem.set_u8(entry, t as u8);
        e.mem.set_u32(entry + 4, text);
        e.mem.set_u32(entry + 8, 0);
    }
    if table == 1 {
        e.mem.set_u8(FORM_ENUM_TABLE + 12 * 3, 4);
        let first = e.mem.u32(FORM_ENUM_TABLE + 12 * 4 + 4);
        e.mem.set_u32(FORM_ENUM_TABLE + 12 * 5 + 4, first);
    }
}

#[test]
fn construct() {
    // The table: 0 packed already; 1 fresh; 2 fresh with faults. The handler: 0 none; 1 its flag
    // set; 2 a low next id and no file; 3 a high next id and its loading file.
    Diff::new(entry!(0x0048_3370, tesform::construct(u32) -> u32))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 5]),
        ])
        .setup(|e, case| {
            world(e);
            match case.word(0) {
                0 => e.mem.set_u8(0x011c_54b8, 1),
                table => fresh_form_table(e, table - 1),
            }
            let f = e.mem.alloc(0x40);
            e.mem.set_u32(FORM_COUNT, case.word(2));
            let handler = case.word(1);
            if handler != 0 {
                registries(e, false, 0, true, false, f);
                let h = e.mem.u32(DATA_HANDLER);
                e.mem.set_u8(h + HANDLER_NO_IDS, u8::from(handler == 1));
                set_answer(
                    e,
                    0x0046_9800,
                    if handler == 2 { 0x10 } else { 0x0100_0abc },
                );
                if handler == 3 {
                    let loading = file(e, false);
                    e.mem.set_u32(h + 0x20c, loading);
                }
                let m = form(e, 0x7f, 0, 0);
                e.mem.set_u32(FORM_MAP, m);
            }
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn compress_save_buffer() {
    // The buffer: 0 none; 1 a header only; 2 already compressed; 3 a body to pack.
    Diff::new(entry!(0x0048_3d70, tesform::compress_save_buffer()))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0xffff_fffe]),
        ])
        .setup(|e, case| {
            world(e);
            match case.word(0) {
                0 => {}
                kind => {
                    let size = if kind == 1 { 0x18 } else { 0x40 };
                    let buffer = data(e, size);
                    let flags = if kind == 2 { 0x0004_0000 } else { 0x0000_0800 };
                    e.mem.set_u32(buffer + 8, flags);
                    e.mem.set_u32(SAVE_BUFFER, buffer);
                    e.mem.set_u32(SAVE_BUFFER_SIZE, size);
                }
            }
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            set_answer(e, 0x00b4_6360, case.word(2));
            e.mem.set_u32(DEFLATED, 0x1c);
            e.mem.set_u32(DEFLATE_STATUS, case.word(3));
            vec![]
        })
        .run()
        .assert_same();
}

/// The components `form` casts to, by bit of `mask` in [`COMPONENT_TYPES`]' order, each a small
/// object with the test vtable, its byte at +4 and its word at +4 the getters read: the weight's
/// float a signalling NaN (its load and store bring it back quiet), the quality's byte 0xc8.
fn components(e: &mut Engine, form: u32, mask: u32) {
    let mut finds = [(0, 0); 8];
    for (i, target) in COMPONENT_TYPES.into_iter().enumerate() {
        let part = if mask & (1 << i) != 0 {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p, VTABLE);
            let word = match i {
                3 => 0x7f80_0001,
                4 => 0xc8,
                _ => 0x0102_0300 + i as u32,
            };
            e.mem.set_u32(p + 4, word);
            p
        } else {
            0
        };
        finds[i] = (target, part);
    }
    give_casts(e, form, &[TYPE_TES_FORM], &finds);
    e.mem.set_u32(SLOT_ANSWERS + 0x10, 0x1234);
}

#[test]
fn save_data() {
    Diff::new(entry!(0x0048_5e00, tesform::save_data(u32)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(&[0, 0xff])])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let f = form(e, 0x28, 0, 1);
            components(e, f, case.word(1));
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn save_data_chunk() {
    Diff::new(entry!(0x0048_5e20, tesform::save_data_chunk(u32, u32, u32)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 3, 0x1_0000]),
            Input::Of(&[0, 0xff, 0x41, 0x18, 0x24]),
            Input::Flag,
        ])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(2) as u8);
            let f = form(e, 0x28, 0, 1);
            components(e, f, case.word(1));
            let size = case.word(0);
            let d = data(e, size.min(8));
            vec![f, d, size]
        })
        .run()
        .assert_same();
}

#[test]
fn load_data() {
    Diff::new(entry!(0x0048_61f0, tesform::load_data(u32, u32, u32, u16)))
        .forms()
        .inputs(&[
            Input::Of(&[0, 4, 0x20]),
            Input::Of(&[0, 2, 0x30]),
            Input::Of(&[0, 0xff, 0x05, 0x58]),
            Input::Flag,
            // The weight's float in the chunk: the pattern's; a signalling NaN in the file's byte
            // order (quiet before a byte-swapped file's swap); one a swap makes a signalling NaN
            // (made quiet by the weight's store).
            Input::Of(&[0, 0x7f80_0001, 0x0100_807f]),
        ])
        .setup(|e, case| {
            world(e);
            let mask = case.word(2);
            let f = form(e, 0x28, 0, 1);
            components(e, f, mask);
            if mask & 8 != 0 {
                let at = case.word(1) + (mask & 1) + 4 * (mask >> 1 & 1) + 4 * (mask >> 2 & 1);
                e.mem.set_u32(CHUNK_FLOAT, case.word(4));
                e.mem.set_u32(CHUNK_FLOAT_AT, at);
            }
            // The file's current chunk: its size and whether it is byte-swapped.
            let file = file(e, false);
            e.mem.set_u32(file + FILE_CHUNK_SIZE_AT, case.word(0));
            e.mem.set_u8(file + FILE_SWAPPED_AT, case.word(3) as u8);
            let destination = e.mem.alloc(0x40);
            vec![f, file, destination, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn smaller_half() {
    Diff::new(entry!(0x0048_65f0, tesform::smaller_half(u16, u16) -> u16))
        .forms()
        .inputs(&[
            Input::Of(&[0, 1, 0xffff, 0x1_0002]),
            Input::Of(&[0, 2, 0xfffe, 0x8000_0001]),
        ])
        .setup(|e, case| {
            world(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn components_data_size() {
    Diff::new(entry!(0x0048_6620, tesform::components_data_size(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 0xff, 0x40, 0x81, 0x3e])])
        .setup(|e, case| {
            world(e);
            let f = form(e, 0x28, 0, 1);
            components(e, f, case.word(0));
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn copy_form() {
    Diff::new(entry!(0x0048_67a0, tesform::copy_form(u32, u32, u32) -> u32))
        .forms()
        // The name local's text after the copy: the string's (the double keeps the pointer) or none.
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let created = if case.word(0) != 0 {
                form(e, 0x28, 0, 2)
            } else {
                0
            };
            set_answer(e, 0x0046_5110, created);
            e.mem.set_u32(STRING_EMPTY, case.word(1));
            let map = if case.word(2) != 0 {
                form(e, 0x7f, 0, 0)
            } else {
                0
            };
            vec![form(e, 0x28, 0, 1), 9, map]
        })
        .run()
        .assert_same();
}

#[test]
fn form_type_from_string() {
    Diff::new(entry!(0x0048_6890, tesform::form_type_from_string(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0x1234, 0x4d52_0005, 0x4d52_0078, 0x9999, 0])])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(0x011c_54f4, 0x1234);
            e.mem.set_u32(0x011c_54f0, 7);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn detailed_string() {
    Diff::new(entry!(0x0048_68f0, tesform::detailed_string(u32, u32)))
        .forms()
        // JohnnyGuitar NVSE's seam at the name's call: no handler (the exe's empty name), or one that
        // answers a name.
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            if case.word(0) != 0 {
                e.on_site_for_test(0x0048_6903, |_, _| Some(0x0101_2345));
            }
            let buffer = e.mem.alloc(0x40);
            vec![form(e, 0x28, 0, 0x0100_0abc), buffer]
        })
        .run()
        .assert_same();
}

/// A map destructor's cases: the release bit and others in `flags`.
fn map_object_cases(d: Diff) -> Diff {
    d.forms()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            let m = form(e, 0x7f, 0, 0);
            vec![m, case.word(0)]
        })
}

#[test]
fn form_map_construct() {
    Diff::new(entry!(0x0048_6930, tesform::form_map_construct(u32, u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 0x2008d])])
        .setup(|e, case| {
            world(e);
            vec![e.mem.alloc(0x10), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6960,
        tesform::form_map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .run()
    .assert_same();
}

#[test]
fn map_base_construct() {
    Diff::new(entry!(0x0048_6990, tesform::map_base_construct(u32, u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 0x2008d, 0x4000_0001])])
        .setup(|e, case| {
            world(e);
            vec![e.mem.alloc(0x10), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn form_map_destructor() {
    Diff::new(entry!(0x0048_6a00, tesform::form_map_destructor(u32)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![form(e, 0x7f, 0, 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn map_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6c00,
        tesform::map_base_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .run()
    .assert_same();
}

#[test]
fn string_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6c30,
        tesform::string_map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn string_map_destructor() {
    Diff::new(entry!(0x0048_6c60, tesform::string_map_destructor(u32)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            vec![form(e, 0x7f, 0, 0)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn char_key_map_base_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6e50,
        tesform::char_key_map_base_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .run()
    .assert_same();
}

#[test]
fn char_key_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6e80,
        tesform::char_key_map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .run()
    .assert_same();
}

#[test]
fn string_template_map_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0048_6eb0,
        tesform::string_template_map_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .map_object()
    .run()
    .assert_same();
}

// ---- TESActorBaseData (`actor_base_data`) ----

/// The buffer the save/load game's position (+0x14) points into: what the save writes and the
/// load reads.
const STREAM: u32 = 0x0300_6000;
/// The save/load game's buffer position (`00825c00`), current save and load entries (`004fd3e0`,
/// `004fd3c0`) and version byte (`008df040`).
const SL_POSITION: u32 = 0x14;
const SL_SAVE_ENTRY: u32 = 0x88;
const SL_LOAD_ENTRY: u32 = 0x84;
const SL_VERSION: u32 = 0x80;

/// The one-line bodies the actor base data's native code does in place (see `actor_base_data`'s
/// module comment): left out of the translation's calls, with no double, as [`IN_PLACE`].
const ABD_IN_PLACE: &[u32] = &[
    0x0046_1580, // the base flags' test
    0x0046_1560, // and its 0x80 one
    0x005d_8a70, // the faction list's head
    0x0059_bb30, // the template form
    0x0044_1110, // the death item
    0x008f_21d0, // the speed multiplier
    0x0050_f9a0, // the death item's setter
    0x0050_f9c0, // the voice type's
    0x0070_37c0, // the template form's
    0x0071_7e50, // the address +4
    0x005d_43c0, // the address +0x44
    0x0040_3e20, // a float setting's value pointer
    0x0043_d4d0, // an integer setting's
    0x0040_8d60, // a byte setting's
    0x0040_3df0, // a string setting's string
    0x0082_5c00, // the save/load game's buffer position
    0x004f_d3e0, // its current save entry
    0x004f_d3c0, // and load entry
    0x008d_f040, // its version byte
    0x0042_cde0, // the inventory changes' empty-list test
];
/// The pages of the settings, the karma tables and the constants the component reads.
const ACTOR_PAGES: [u32; 5] = [
    0x011c_4000,
    0x0118_6000,
    0x0101_7000,
    0x0101_1000,
    0x0101_b000,
];

/// The world plus what the actor base data reaches: the settings' value pointers, the faction
/// list's head and count, the save buffer's stream, the template walk's callees.
fn actor_world(e: &mut Engine) {
    world(e);
    for page in ACTOR_PAGES {
        e.map(page, 0x1000);
    }
    answered!(
        e,
        0x0041_8520,
        0x0041_aeb0,
        0x0041_af50,
        0x0041_21b0,
        0x0046_23f0,
        0x0048_1680,
        0x0086_2110,
        0x0042_16d0,
        0x0048_8350,
        0x0088_4f80,
        0x0042_1750,
        0x0057_5690,
        0x0041_0220,
        0x0040_4eb0,
        0x0040_4ee0,
        0x0041_9ed0,
        0x005a_bf60,
        0x0041_9f80,
        0x004b_f220,
        0x004d_1440,
        0x004d_1610,
        0x004d_1960,
        0x006e_b820,
        0x006e_bd10,
        0x0087_f9f0,
        0x0084_a6d0,
    );
    // `atexit` (the crt family's, which runs) answers 0: `__onexit` takes the function.
    crt_onexit(e);
    e.register(0x0040_eb10, |_, a| {
        let (x, y, tolerance) = (
            f32::from_bits(a[0]),
            f32::from_bits(a[1]),
            f32::from_bits(a[2]),
        );
        ret(u32::from((x - y).abs() <= tolerance))
    });
    e.register(0x005a_e380, |e, a| {
        let (mut node, mut count) = (a[0], 0);
        while node != 0 {
            if e.mem.u32(node) != 0 {
                count += 1;
            }
            node = e.mem.u32(node + 4);
        }
        ret(count)
    });
    e.register(0x0048_1610, |e, a| {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry + 4, 0x77);
        e.mem.set_u32(a[0] + 4, entry);
        ret(a[0])
    });
    // The save/load game's byte doubles move its buffer position (+0x14) over the stream.
    fn advance(e: &mut Engine, from: u32, n: u32, to_stream: bool) {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        let at = e.mem.u32(save_load + SL_POSITION);
        if to_stream {
            copy_bytes(e, at, from, n);
        } else {
            copy_bytes(e, from, at, n);
        }
        e.mem.set_u32(save_load + SL_POSITION, at + n);
    }
    e.register(0x0085_79b0, |e, a| {
        advance(e, a[1], a[2], true);
        ret(0)
    });
    e.register(0x0085_7a10, |e, a| {
        advance(e, a[1], a[2], true);
        ret(0)
    });
    e.register(0x0085_79e0, |e, a| {
        advance(e, a[1], a[2], false);
        ret(0)
    });
    e.register(0x0085_7aa0, |e, a| {
        advance(e, a[1], a[2], false);
        ret(1)
    });
}

/// A `TESActorBaseData` at +0x30 of a form (both with the test vtable), its fields filled from
/// `seed`, with no factions.
fn actor_data(e: &mut Engine, seed: u32) -> u32 {
    let form = e.mem.alloc(0x80);
    e.mem.set_u32(form, VTABLE);
    let c = form + 0x30;
    e.mem.set_u32(c, VTABLE);
    for i in 1..0x0b {
        e.mem
            .set_u32(c + 4 * i, seed.wrapping_mul(0x0101_0101).wrapping_add(i));
    }
    e.mem.set_f32(c + 0x14, 12.5);
    e.mem.set_u32(c + 0x1c, 0);
    e.mem.set_u32(c + 0x20, 0);
    e.mem.set_u32(c + 0x24, 0);
    c
}

/// A faction form with its flags (+0x34) and id.
fn faction(e: &mut Engine, flags: u32, id: u32) -> u32 {
    let f = form(e, 0x08, 0, id);
    e.mem.set_u32(f + 0x34, flags);
    f
}

/// The component's faction list: `(faction, rank)` entries; a 0 faction is a node without one.
fn set_factions(e: &mut Engine, c: u32, entries: &[(u32, i8)]) {
    let mut node = c + 0x2c;
    for (i, (f, rank)) in entries.iter().enumerate() {
        if i > 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        if *f != 0 {
            let entry = e.mem.alloc(8);
            e.mem.set_u32(entry, *f);
            e.mem.set_i8(entry + 4, *rank);
            e.mem.set_u32(node, entry);
        }
    }
}

/// A float setting: its value at +4.
fn set_setting(e: &mut Engine, setting: u32, value: f32) {
    e.mem.set_f32(setting + 4, value);
}

/// The settings and tables the karma functions read: thresholds -750, -250, 250, 750 and the
/// default alignment values 0, -1000, -500, 1000, 500 (or, `consistent` false, a table that
/// breaks the alignment check).
fn karma_settings(e: &mut Engine, consistent: bool) {
    set_setting(e, 0x011c_5144, -250.0);
    set_setting(e, 0x011c_4f64, -750.0);
    set_setting(e, 0x011c_4e54, 250.0);
    set_setting(e, 0x011c_5090, 750.0);
    set_setting(e, 0x011c_5108, 1000.0);
    set_setting(e, 0x011c_5160, -1000.0);
    set_setting(e, 0x011c_4fa4, 52.75);
    set_setting(e, 0x011c_5074, 3.0);
    e.mem.set_u16(0x011c_50d8 + 4, 35);
    let defaults: [f32; 5] = if consistent {
        [0.0, 500.0, -500.0, 1000.0, -1000.0]
    } else {
        [0.0, 600.0, -2.0, 1000.0, -1000.0]
    };
    for (i, v) in defaults.into_iter().enumerate() {
        e.mem.set_f32(0x0118_6d08 + 4 * i as u32, v);
    }
    e.mem.set_i32(0x0118_6f78, -1);
    e.mem.set_f32(0x0101_7d00, 0.001);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0101_7b70, 1000.0);
}

/// Every actor base data test runs in [`actor_world`] with the karma settings.
fn actor_cases(d: Diff) -> Diff {
    // The reference's script set-up and leveled creature test and set run as the cell references
    // family's; their extra data callees (`004216d0`, `00421750`, the extra data family's, and
    // `00410220`, the dispatch family's) and the template walk's extra data getters (`00418520`,
    // `004121b0`) are doubles here, so their typed calls go by address.
    d.forms()
        .family_with_doubles(&CELL_REFS)
        .ignore_calls(ABD_IN_PLACE)
        .goes_by_address(&[
            0x0042_16d0,
            0x0042_1750,
            0x0041_0220,
            0x0041_8520,
            0x0041_21b0,
        ])
}

/// The actor base data tests' shared cases, as steps of the `Diff` chain.
trait ActorCases {
    fn actor(self) -> Diff;
    fn abd_getter(self) -> Diff;
    fn abd_setter(self) -> Diff;
    fn template_flags(self) -> Diff;
    fn faction_flags(self) -> Diff;
    fn mark_call(self) -> Diff;
}

impl ActorCases for Diff {
    fn actor(self) -> Diff {
        actor_cases(self)
    }
    fn abd_getter(self) -> Diff {
        abd_getter_cases(self)
    }
    fn abd_setter(self) -> Diff {
        abd_setter_cases(self)
    }
    fn template_flags(self) -> Diff {
        template_flags_cases(self)
    }
    fn faction_flags(self) -> Diff {
        faction_flags_cases(self)
    }
    fn mark_call(self) -> Diff {
        mark_call_cases(self)
    }
}

/// A getter's cases: components filled from a few seeds.
fn abd_getter_cases(d: Diff) -> Diff {
    d.actor()
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0xfe, 0xff])])
        .setup(|e, case| {
            actor_world(e);
            vec![actor_data(e, case.word(0))]
        })
}

/// A setter's cases: a value, over components filled from two seeds.
fn abd_setter_cases(d: Diff) -> Diff {
    d.actor()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 0x8000, 0xffff, 0x1_2345]),
        ])
        .setup(|e, case| {
            actor_world(e);
            karma_settings(e, true);
            vec![actor_data(e, case.word(0)), case.word(1)]
        })
}

#[test]
fn abd_construct() {
    Diff::new(entry!(0x0047_c700, actor_base_data::construct(u32) -> u32))
        .actor()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            actor_world(e);
            karma_settings(e, case.word(0) != 0);
            vec![actor_data(e, 3)]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_no_vats_melee() {
    Diff::new(entry!(0x0047_c770, actor_base_data::no_vats_melee(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_allow_pc_dialogue() {
    Diff::new(entry!(0x0047_c790, actor_base_data::allow_pc_dialogue(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_allow_pick_pocket() {
    Diff::new(entry!(0x0047_c7b0, actor_base_data::allow_pick_pocket(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_is_ghost() {
    Diff::new(entry!(0x0047_c7d0, actor_base_data::is_ghost(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_invulnerable() {
    Diff::new(entry!(0x0047_c7f0, actor_base_data::invulnerable(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_cant_open_doors() {
    Diff::new(entry!(0x0047_c810, actor_base_data::cant_open_doors(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_auto_calc_service_flags() {
    Diff::new(entry!(
        0x0047_c830,
        actor_base_data::auto_calc_service_flags(u32) -> bool
    ))
    .abd_getter()
    .run()
    .assert_same();
}

#[test]
fn abd_karma() {
    Diff::new(entry!(0x0047_c860, actor_base_data::karma(u32) -> f32))
        .abd_getter()
        .run()
        .assert_same();
}

/// A component with factions (one node without one) for the list functions.
fn with_factions(e: &mut Engine, seed: u32) -> u32 {
    actor_world(e);
    karma_settings(e, true);
    let c = actor_data(e, seed);
    let (a, b) = (faction(e, 2, 0x10), faction(e, 0xa, 0x11));
    match seed {
        0 => {}
        1 => set_factions(e, c, &[(a, 1)]),
        _ => set_factions(e, c, &[(a, -1), (0, 0), (b, 4)]),
    }
    c
}

/// The base component a copy or a comparison is handed: an object of its own whose cast to the
/// actor base data answers `found` (0: not one).
fn abd_source(e: &mut Engine, found: u32) -> u32 {
    let source = e.mem.alloc(0x10);
    give_casts(
        e,
        source,
        &[TYPE_BASE_FORM_COMPONENT],
        &[(TYPE_TES_ACTOR_BASE_DATA, found)],
    );
    source
}

#[test]
fn abd_destructor() {
    Diff::new(entry!(0x0047_c880, actor_base_data::destructor(u32)))
        .actor()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| vec![with_factions(e, case.word(0))])
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn abd_initialize_data_component() {
    Diff::new(entry!(
        0x0047_c8e0,
        actor_base_data::initialize_data_component(u32)
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 0x4780_0000, 0x7fc0_0000, 0xc2f0_0000])])
    .setup(|e, case| {
        actor_world(e);
        karma_settings(e, true);
        e.mem.set_u32(0x011c_4fa4 + 4, case.word(0));
        vec![actor_data(e, 2)]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_clear_data_component() {
    Diff::new(entry!(
        0x0047_c9b0,
        actor_base_data::clear_data_component(u32)
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| vec![with_factions(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn abd_clear_faction_list() {
    Diff::new(entry!(
        0x0047_c9d0,
        actor_base_data::clear_faction_list(u32)
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| vec![with_factions(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn abd_copy_faction_list() {
    Diff::new(entry!(
        0x0047_ca20,
        actor_base_data::copy_faction_list(u32, u32)
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = with_factions(e, case.word(0));
        let source = actor_data(e, 9);
        let (a, b) = (faction(e, 0, 0x20), faction(e, 4, 0x21));
        match case.word(1) {
            0 => {}
            1 => set_factions(e, source, &[(a, 3)]),
            _ => set_factions(e, source, &[(a, 3), (0, 0), (b, -2)]),
        }
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_save() {
    Diff::new(entry!(0x0047_cac0, actor_base_data::save(u32)))
        .actor()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            actor_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let c = actor_data(e, 4);
            if case.word(1) != 0 {
                for offset in [0x1c, 0x20, 0x24] {
                    let f = form(e, 0x2a, 0, 0x300 + offset);
                    e.mem.set_u32(c + offset, f);
                }
            }
            vec![c]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_swap_data() {
    Diff::new(entry!(0x0047_cb90, actor_base_data::swap_data(u32)))
        .actor()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            actor_world(e);
            vec![actor_data(e, 5) + 4]
        })
        .run()
        .assert_same();
}

/// Template-use flags cases: the flags and a bit index.
fn template_flags_cases(d: Diff) -> Diff {
    d.actor()
        .inputs(&[
            Input::Of(&[0, 0x8001, 0xffff]),
            Input::Of(&[0, 1, 15, 16, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            actor_world(e);
            let c = actor_data(e, 1);
            e.mem.set_u16(c + 0x1a, case.word(0) as u16);
            vec![c, case.word(1), case.word(2)]
        })
}

#[test]
fn abd_template_use_flag_15() {
    Diff::new(entry!(0x0047_cca0, actor_base_data::template_use_flag_15(u32) -> bool))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_set_template_use_flag_15() {
    Diff::new(entry!(
        0x0047_ccc0,
        actor_base_data::set_template_use_flag_15(u32, u8)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_set_template_use_flag() {
    Diff::new(entry!(
        0x0047_cce0,
        actor_base_data::set_template_use_flag(u32, i32, u8)
    ))
    .template_flags()
    .run()
    .assert_same();
}

#[test]
fn abd_template_use_flag() {
    Diff::new(entry!(
        0x0047_cd40,
        actor_base_data::template_use_flag(u32, i32) -> bool
    ))
    .template_flags()
    .run()
    .assert_same();
}

#[test]
fn abd_set_template_use_flags() {
    Diff::new(entry!(
        0x0047_cd90,
        actor_base_data::set_template_use_flags(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

/// A component whose template is of `kind` (0: none).
fn templated(e: &mut Engine, kind: u32) -> u32 {
    actor_world(e);
    karma_settings(e, true);
    let c = actor_data(e, 6);
    if kind != 0 {
        let template = form(e, kind, 0, 0x400);
        e.mem.set_u32(c + 0x24, template);
    }
    c
}

#[test]
fn abd_has_actor_template_again() {
    Diff::new(entry!(
        0x0047_cdb0,
        actor_base_data::has_actor_template_again(u32) -> bool
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 0x2b, 0x2c, 0x2d, 0x2e])])
    .setup(|e, case| vec![templated(e, case.word(0))])
    .run()
    .assert_same();
}

#[test]
fn abd_has_actor_template() {
    Diff::new(entry!(0x0047_cdd0, actor_base_data::has_actor_template(u32) -> bool))
        .actor()
        .inputs(&[Input::Of(&[0, 0x2b, 0x2c, 0x2d, 0x2e])])
        .setup(|e, case| vec![templated(e, case.word(0))])
        .run()
        .assert_same();
}

#[test]
fn abd_apply_template() {
    // The actor: none, blocked, or let through; the handler's flag; the actor's slots.
    Diff::new(entry!(
        0x0047_ce10,
        actor_base_data::apply_template(u32, u32)
    ))
    .actor()
    .inputs(&[
        Input::Of(&APPLY_TEMPLATE_KINDS),
        Input::Of(&APPLY_TEMPLATE_ACTORS),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        apply_template_world(e, [case.word(0), case.word(1), case.word(2), case.word(3)])
    })
    .run()
    .assert_same();
}

/// The template kinds, actors and flags [`abd_apply_template`] runs over.
const APPLY_TEMPLATE_KINDS: [u32; 4] = [0, 0x2c, 0x2d, 0x2e];
const APPLY_TEMPLATE_ACTORS: [u32; 3] = [0, 1, 2];

/// The world of one case of `0047ce10`: the template of kind `words[0]`; the actor none, blocked
/// by the cell references' leveled creature test (`0056afc0`) or let through (`words[1]`); the
/// handler's flag and the script extra (`words[2]`); the inventory list and the base form's script
/// (`words[3]`). The call's words.
fn apply_template_world(e: &mut Engine, words: [u32; 4]) -> Vec<u32> {
    let c = templated(e, words[0]);
    let actor = match words[1] {
        0 => 0,
        kind => {
            // Blocked: the base form's test (slot 0xf8) holds and the extra data list has a
            // leveled creature. Let through: no leveled creature, the base test by the flag.
            set_answer(e, 0x0042_16d0, u32::from(kind == 1));
            let base_test = u32::from(kind == 1) | words[2];
            e.mem.set_u32(SLOT_ANSWERS + 0xf8, base_test);
            // The script set-up: a script extra with a script (left as it is) by the flag,
            // else the base form's script when the fourth word says it has one.
            let extra = if words[2] != 0 {
                let extra = e.mem.alloc(0x10);
                e.mem.set_u32(extra + 0xc, 0x0077_5c00);
                extra
            } else {
                0
            };
            set_answer(e, 0x0041_0220, extra);
            let scriptable = if words[3] != 0 {
                let scriptable = e.mem.alloc(8);
                e.mem.set_u32(scriptable + 4, 0x0077_5c04);
                scriptable
            } else {
                0
            };
            set_answer(e, 0x005a_bf60, 0x0077_5c08);
            let a = form(e, 0x2b, 0, 0x500);
            let process = e.mem.alloc(8);
            e.mem.set_u32(a + 0x68, process);
            let base = form(e, 0x2a, 0, 0x501);
            e.mem.set_u32(a + 0x20, base);
            // Its script (`004826d0`'s cast): the scriptable form, or none.
            give_casts(
                e,
                base,
                &[TYPE_TES_FORM],
                &[(TYPE_SCRIPTABLE_FORM, scriptable)],
            );
            a
        }
    };
    let flag = words[2];
    e.mem.set_u32(SLOT_ANSWERS + 0xfc, flag);
    e.mem.set_u32(SLOT_ANSWERS + 0x100, flag);
    // The inventory changes: their list (the first word) empty or not (`0042cde0`).
    let changes = e.mem.alloc(8);
    let list = e.mem.alloc(8);
    e.mem.set_u32(changes, list);
    e.mem.set_u32(list, u32::from(words[3] == 0));
    set_answer(e, 0x004b_f220, changes);
    if words[3] != 0 {
        let handler = e.mem.alloc(8);
        e.mem.set_u32(BGS_SAVE_LOAD_GAME, handler);
        set_answer(e, 0x0041_21b0, flag);
        e.mem.set_u32(0x011c_5290, 0x55);
    }
    let created = actor_data(e, 8) - 0x30;
    set_answer(e, 0x0046_5110, created);
    vec![c, actor]
}

/// [`abd_apply_template`]'s cases reach the template's work through the cell references' natives,
/// on the translation: an actor blocked by its leveled creature (no container built), the leveled
/// creature set (`00421750`), the script set-up (`00410220`), the base form's script set
/// (`00419ed0`) and the container's scripts (`004d1960`).
#[test]
fn abd_apply_template_reaches_the_cell_references() {
    let mut reached = [0u32; 5];
    for kind in APPLY_TEMPLATE_KINDS {
        for actor in APPLY_TEMPLATE_ACTORS {
            for flags in 0..4 {
                let mut e = Engine::new_untyped_for_test();
                let words = apply_template_world(&mut e, [kind, actor, flags & 1, flags >> 1]);
                e.call_log = Some(Vec::new());
                e.call(0x0047_ce10, &words);
                let log = e.call_log.take().unwrap_or_default();
                let calls = |addr: u32| log.iter().filter(|(a, _)| *a == addr).count();
                let blocked = actor == 1 && calls(0x0042_16d0) == 1;
                if blocked {
                    assert_eq!(calls(0x0048_8350), 0, "a blocked actor got a container");
                }
                for (n, hit) in reached.iter_mut().zip([
                    blocked,
                    calls(0x0042_1750) == 1,
                    calls(0x0041_0220) == 1,
                    calls(0x0041_9ed0) == 1,
                    calls(0x004d_1960) == 1,
                ]) {
                    *n += u32::from(hit);
                }
            }
        }
    }
    assert!(reached.iter().all(|n| *n > 0), "{reached:?}");
}

#[test]
fn abd_path_manager_instance() {
    Diff::new(entry!(0x0047_d0b0, actor_base_data::path_manager_instance() -> u32))
        .actor()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            actor_world(e);
            e.mem.set_u32(0x011c_5298, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_create_template_actor_base() {
    Diff::new(entry!(
        0x0047_d130,
        actor_base_data::create_template_actor_base(u32, u32) -> u32
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 0x101])])
    .setup(|e, case| {
        actor_world(e);
        set_answer(e, 0x0046_23f0, case.word(0));
        let created = actor_data(e, 8) - 0x30;
        set_answer(e, 0x0046_5110, created);
        vec![form(e, 0x2a, 0, 0x600), 0x4321]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_template_chain_mask() {
    // A chain of three forms; the slot 0xf8 says true for the first `depth` of them.
    Diff::new(entry!(
        0x0047_d1a0,
        actor_base_data::template_chain_mask(u32, u32) -> u32
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        actor_world(e);
        e.mem.set_u32(SLOT_ANSWERS + 0xf8, case.word(1));
        let third = actor_data(e, 3) - 0x30;
        let second = actor_data(e, 2) - 0x30;
        let first = actor_data(e, 1) - 0x30;
        e.mem.set_u32(first + 0x30 + 0x24, second);
        e.mem.set_u32(
            second + 0x30 + 0x24,
            if case.word(0) > 0 { third } else { 0 },
        );
        e.mem.set_u16(first + 0x4a, 0xf0f0);
        e.mem.set_u16(second + 0x4a, 0x3c3c);
        let mask = e.mem.alloc(4);
        vec![first, mask]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_copy_component() {
    Diff::new(entry!(
        0x0047_d220,
        actor_base_data::copy_component(u32, u32)
    ))
    .actor()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let this = with_factions(e, case.word(1));
        let other = actor_data(e, 0x44);
        let rank = faction(e, 0, 0x30);
        set_factions(e, other, &[(rank, 2)]);
        let source = abd_source(e, if case.word(0) != 0 { other } else { 0 });
        e.mem.set_u32(SLOT_ANSWERS + 0x60, 0x1_0033);
        e.mem.set_u32(SLOT_ANSWERS + 0x64, 1234.5f32.to_bits());
        e.mem.set_u32(SLOT_ANSWERS + 0x68, 0x0202_0202);
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_level() {
    Diff::new(entry!(0x0047_d370, actor_base_data::level(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_calc_level_min() {
    Diff::new(entry!(0x0047_d390, actor_base_data::calc_level_min(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_calc_level_max() {
    Diff::new(entry!(0x0047_d3b0, actor_base_data::calc_level_max(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_base_disposition() {
    Diff::new(entry!(0x0047_d3d0, actor_base_data::base_disposition(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_bartergold() {
    Diff::new(entry!(0x0047_d3f0, actor_base_data::bartergold(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

#[test]
fn abd_compare_component() {
    // What differs: 0 nothing; 1 the flags; 2 a faction's rank; 3 the template use flags; 4 the
    // karma (a NaN); 5 the faction count.
    Diff::new(entry!(
        0x0047_d410,
        actor_base_data::compare_component(u32, u32) -> bool
    ))
    .actor()
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        actor_world(e);
        karma_settings(e, true);
        let this = actor_data(e, 7);
        let other = actor_data(e, 7);
        let (a, b) = (faction(e, 0, 0x40), faction(e, 0, 0x41));
        set_factions(e, this, &[(a, 1), (b, 2)]);
        let differ = case.word(1);
        let rank = if differ == 2 { 3 } else { 2 };
        if differ == 5 {
            set_factions(e, other, &[(a, 1)]);
        } else {
            set_factions(e, other, &[(b, rank), (a, 1)]);
        }
        match differ {
            1 => e.mem.set_u32(other + 4, 0xdead),
            3 => e.mem.set_u16(other + 0x1a, 0x77),
            _ => {}
        }
        let karma = if differ == 4 { f32::NAN } else { 2.0 };
        e.mem.set_u32(SLOT_ANSWERS + 0x64, karma.to_bits());
        let source = abd_source(e, if case.word(0) != 0 { other } else { 0 });
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_faction_rank() {
    Diff::new(entry!(
        0x0047_d680,
        actor_base_data::faction_rank(u32, u32, u8) -> i32
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let c = with_factions(e, case.word(0));
        // The factions `with_factions` makes are the two forms it allocates first after the
        // component: look them up through the list instead.
        let first = e.mem.u32(c + 0x2c);
        let wanted = match case.word(1) {
            0 => 0x1234,
            1 if first != 0 => e.mem.u32(first),
            _ => {
                let last = e.mem.u32(c + 0x30);
                let last = if last != 0 { e.mem.u32(last + 4) } else { 0 };
                if last != 0 {
                    e.mem.u32(e.mem.u32(last))
                } else {
                    0x99
                }
            }
        };
        vec![c, wanted, case.word(2)]
    })
    .run()
    .assert_same();
}

/// A faction flag test's cases.
fn faction_flags_cases(d: Diff) -> Diff {
    d.actor()
        .inputs(&[Input::Of(&[0, 2, 4, 8, 0xe, 0xffff_ffff])])
        .setup(|e, case| {
            actor_world(e);
            vec![faction(e, case.word(0), 1)]
        })
}

#[test]
fn abd_faction_flag_8() {
    Diff::new(entry!(0x0047_d720, actor_base_data::faction_flag_8(u32) -> bool))
        .faction_flags()
        .run()
        .assert_same();
}

#[test]
fn abd_in_evil_factions_only() {
    Diff::new(entry!(
        0x0047_d740,
        actor_base_data::in_evil_factions_only(u32) -> bool
    ))
    .actor()
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, case| {
        let c = with_factions(e, case.word(0));
        if case.word(1) != 0 {
            // Every listed faction evil.
            let mut node = c + 0x2c;
            while node != 0 {
                let entry = e.mem.u32(node);
                if entry != 0 {
                    let f = e.mem.u32(entry);
                    e.mem.set_u32(f + 0x34, 2);
                }
                node = e.mem.u32(node + 4);
            }
        }
        vec![c]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_faction_flag_2() {
    Diff::new(entry!(0x0047_d7c0, actor_base_data::faction_flag_2(u32) -> bool))
        .faction_flags()
        .run()
        .assert_same();
}

#[test]
fn abd_faction_flag_4() {
    Diff::new(entry!(0x0047_d7e0, actor_base_data::faction_flag_4(u32) -> bool))
        .faction_flags()
        .run()
        .assert_same();
}

#[test]
fn abd_set_faction_rank() {
    // The faction: 0 none; 1 the listed first one; 2 an unlisted one. The rank: -1 or 5.
    Diff::new(entry!(
        0x0047_d800,
        actor_base_data::set_faction_rank(u32, u32, i8)
    ))
    .actor()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0xff, 5]),
    ])
    .setup(|e, case| {
        let c = with_factions(e, case.word(0));
        let first = e.mem.u32(c + 0x2c);
        let target = match case.word(1) {
            0 => 0,
            1 if first != 0 => e.mem.u32(first),
            _ => faction(e, 0, 0x77),
        };
        vec![c, target, case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_init_item() {
    // The factions resolve (1) or not (0); the karma: a default value, or not; the table
    // consistent or not; the template and its use flag 0.
    Diff::new(entry!(0x0047_d8b0, actor_base_data::init_item(u32, u32)))
        .actor()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let c = with_factions(e, 2);
            karma_settings(e, case.word(2) != 0);
            let m = form(e, 0x7f, 0, 0);
            e.mem.set_u32(FORM_MAP, m);
            set_found(e, true);
            let found = faction(e, 0, 0x88);
            e.mem.set_u32(LOOKUP_VALUE, found);
            let resolved = if case.word(0) != 0 { found } else { 0 };
            give_casts(
                e,
                found,
                &[TYPE_TES_FORM],
                &ABD_RESOLVED_TYPES.map(|target| (target, resolved)),
            );
            e.mem.set_u32(c + 0x20, 0x0100_0020);
            e.mem.set_u32(c + 0x1c, 0x0100_001c);
            match case.word(3) {
                0 => {}
                use_flag => {
                    e.mem.set_u32(c + 0x24, 0x0100_0024);
                    e.mem.set_u16(c + 0x1a, (use_flag - 1) as u16);
                }
            }
            let karma = [0.0005f32, 500.0, -500.0, 1000.0, -1000.0, 42.0][case.word(1) as usize];
            e.mem.set_f32(c + 0x14, karma);
            let owner = form(e, 0x2a, 0, 0x0100_0abc);
            // Two source files with their compile indexes: the ids are remapped by the last one.
            let (a, b) = (file(e, true), file(e, false));
            e.mem.set_u8(a + FILE_COMPILE_INDEX_AT, 3);
            e.mem.set_u8(b + FILE_COMPILE_INDEX_AT, 7);
            set_files(e, owner, &[a, b]);
            vec![c, owner]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_set_base_flags() {
    Diff::new(entry!(
        0x0047_dd30,
        actor_base_data::set_base_flags(u32, u32)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_set_flag_bit() {
    Diff::new(entry!(
        0x0047_dd50,
        actor_base_data::set_flag_bit(u32, u32, u8, u8)
    ))
    .actor()
    .inputs(&[
        Input::Of(&[1, 2, 0x80]),
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        actor_world(e);
        let c = actor_data(e, 0);
        e.mem.set_u32(c + 4, 0x0000_0082);
        // The cast to a form: none (0), and the save game's change answer (1, 2).
        let form = if case.word(3) != 0 { c - 0x30 } else { 0 };
        give_casts(e, c, &[TYPE_TES_ACTOR_BASE_DATA], &[(TYPE_TES_FORM, form)]);

        set_answer(e, 0x0084_a6d0, u32::from(case.word(3) == 2));
        vec![c, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_set_calc_level_min() {
    Diff::new(entry!(
        0x0047_de40,
        actor_base_data::set_calc_level_min(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_set_calc_level_max() {
    Diff::new(entry!(
        0x0047_de70,
        actor_base_data::set_calc_level_max(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_set_base_disposition() {
    Diff::new(entry!(
        0x0047_dea0,
        actor_base_data::set_base_disposition(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_calculated_level() {
    // The level, flag 0x80, the player's base form there or not, the calculated range, the player's
    // level (10 with 700 or 900: a product just under an integer, which 24 bits round up).
    Diff::new(entry!(0x0047_ded0, actor_base_data::calculated_level(u32) -> u16))
        .actor()
        .inputs(&[
            Input::Of(&[1, 500, 700, 900, 2000]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
            Input::Of(&[37, 10]),
        ])
        .setup(|e, case| {
            actor_world(e);
            karma_settings(e, true);
            let c = actor_data(e, 0);
            e.mem
                .set_u32(c + 4, if case.word(1) != 0 { 0x80 } else { 0 });
            e.mem.set_u16(c + 0xc, case.word(0) as u16);
            let (min, max) = [(0, 0), (30, 0), (0, 12)][case.word(3) as usize];
            e.mem.set_u16(c + 0xe, min);
            e.mem.set_u16(c + 0x10, max);
            let player = e.mem.alloc(0x30);
            e.mem.set_u32(0x011d_ea3c, player);
            if case.word(2) != 0 {
                let base = actor_data(e, 0) - 0x30;
                e.mem.set_u16(base + 0x30 + 0xc, case.word(4) as u16);
                e.mem.set_u32(player + 0x20, base);
            }
            vec![c]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_set_level() {
    Diff::new(entry!(0x0047_dfe0, actor_base_data::set_level(u32, u16)))
        .abd_setter()
        .run()
        .assert_same();
}

#[test]
fn abd_set_fatigue() {
    Diff::new(entry!(0x0047_e010, actor_base_data::set_fatigue(u32, u16)))
        .abd_setter()
        .run()
        .assert_same();
}

#[test]
fn abd_alignment_for_karma() {
    Diff::new(entry!(
        0x0047_e040,
        actor_base_data::alignment_for_karma(f32) -> i32
    ))
    .actor()
    .inputs(&[Input::Of(&[
        0xc47a_0000, // -1000
        0xc43b_8000, // -750
        0xc3fa_0000, // -500
        0xc37a_0000, // -250
        0x0000_0000,
        0x437a_0000, // 250
        0x43fa_0000, // 500
        0x443b_8000, // 750
        0x447a_0000, // 1000
        0x7fc0_0000, // NaN
    ])])
    .setup(|e, case| {
        actor_world(e);
        karma_settings(e, true);
        vec![case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_karmic_title() {
    Diff::new(entry!(0x0047_e0e0, actor_base_data::karmic_title(u32) -> u32))
        .actor()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 1, 30, 50, 70]),
            Input::Of(&[0xffff_fc18, 0xffff_ff9c, 0, 0x190, 0x3e8]),
        ])
        .setup(|e, case| {
            actor_world(e);
            karma_settings(e, true);
            for row in 0..3u32 {
                for level in 0..50u32 {
                    let setting = if (row + level) % 3 == 0 {
                        0
                    } else {
                        let s = e.mem.alloc(8);
                        e.mem.set_u32(s + 4, 0x0200_0000 + row * 0x100 + level);
                        s
                    };
                    e.mem.set_u32(0x0118_6d20 + row * 0xc8 + level * 4, setting);
                }
            }
            set_answer(e, 0x0087_f9f0, case.word(1));
            let actor = if case.word(0) != 0 {
                let a = form(e, 0x2b, 0, 0x700);
                e.mem.set_u32(a + 0xa4, VTABLE);
                a
            } else {
                0
            };
            e.mem.set_u32(SLOT_ANSWERS + 8, case.word(2));
            vec![actor]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_set_karma() {
    Diff::new(entry!(0x0047_e1c0, actor_base_data::set_karma(u32, f32)))
        .actor()
        .inputs(&[Input::Of(&[
            0,
            0x447a_4000,
            0xc47a_4000,
            0x7fc0_0000,
            0x3f80_0000,
            0x7f80_0001,
        ])])
        .setup(|e, case| {
            actor_world(e);
            karma_settings(e, true);
            vec![actor_data(e, 1), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_set_bartergold() {
    Diff::new(entry!(
        0x0047_e240,
        actor_base_data::set_bartergold(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_set_speed_mult() {
    Diff::new(entry!(
        0x0047_e270,
        actor_base_data::set_speed_mult(u32, u16)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

/// A mark call's cases: a component, or none.
fn mark_call_cases(d: Diff) -> Diff {
    d.actor()
        .inputs(&[Input::Flag, Input::Of(&[2, 0x0100_0000])])
        .setup(|e, case| {
            actor_world(e);
            let c = if case.word(0) != 0 {
                actor_data(e, 1)
            } else {
                0
            };
            vec![c, case.word(1)]
        })
}

#[test]
fn abd_mark_changed() {
    Diff::new(entry!(0x0047_e2a0, actor_base_data::mark_changed(u32, u32)))
        .mark_call()
        .run()
        .assert_same();
}

#[test]
fn abd_mark_unchanged() {
    Diff::new(entry!(
        0x0047_e2f0,
        actor_base_data::mark_unchanged(u32, u32)
    ))
    .mark_call()
    .run()
    .assert_same();
}

#[test]
fn abd_set_change_flags() {
    Diff::new(entry!(
        0x0047_e340,
        actor_base_data::set_change_flags(u32, u32)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

#[test]
fn abd_clear_change_flags() {
    Diff::new(entry!(
        0x0047_e360,
        actor_base_data::clear_change_flags(u32, u32)
    ))
    .abd_setter()
    .run()
    .assert_same();
}

/// The save's set-up: blocks in use or not, the debug switch, a current save entry or not.
fn save_setup(e: &mut Engine, case: &engine_core::typed::diff::Case, factions: u32) -> u32 {
    let c = with_factions(e, factions);
    let save_load = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, save_load);
    set_answer(e, 0x0086_2110, case.word(0));
    e.mem.set_u8(0x011d_e4e8 + 4, case.word(1) as u8);
    if case.word(2) != 0 {
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, 0x0100_0abc);
        e.mem.set_u32(entry + 5, 0x1234_5678);
        e.mem.set_u8(entry + 9, 0x52);
        e.mem.set_u32(save_load + SL_SAVE_ENTRY, entry);
        e.mem.set_u32(save_load + SL_LOAD_ENTRY, entry);
        let m = form(e, 0x7f, 0, 0);
        e.mem.set_u32(FORM_MAP, m);
        set_found(e, true);
        let named = form(e, 0x2a, 0, 0x0100_0abc);
        e.mem.set_u32(LOOKUP_VALUE, named);
    }
    e.mem.set_u8(save_load + SL_VERSION, 0x53);
    e.mem.set_u32(save_load + SL_POSITION, STREAM);
    c
}

#[test]
fn abd_save_size() {
    Diff::new(entry!(0x0047_e380, actor_base_data::save_size(u32, u32) -> u16))
        .actor()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 2, 3])])
        .setup(|e, case| {
            let c = save_setup(e, case, 2);
            vec![c, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_save_game() {
    Diff::new(entry!(0x0047_e4a0, actor_base_data::save_game(u32, u32)))
        .actor()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 2]),
            Input::Of(&[0, 2]),
        ])
        .setup(|e, case| {
            let c = save_setup(e, case, case.word(4));
            vec![c, case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn abd_load_game() {
    // The stream: its block header right or wrong, the block's size against what is read, the
    // factions that resolve.
    Diff::new(entry!(
        0x0047_e6f0,
        actor_base_data::load_game(u32, u32, u32)
    ))
    .actor()
    .inputs(&[
        Input::Flag,
        Input::Flag,
        Input::Flag,
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let c = save_setup(e, case, 1);
        let flags = case.word(3);
        let mut bytes: Vec<u8> = Vec::new();
        if case.word(0) != 0 {
            let tag: u32 = if case.word(5) != 0 {
                0x424c_4f4b
            } else {
                0x1111_1111
            };
            bytes.extend(tag.to_le_bytes());
            let body = if flags != 0 { 0x18 } else { 0 } + 2 + 5 * 2;
            let size = [body, body - 3, body + 3][case.word(4) as usize] as u16;
            bytes.extend(size.to_le_bytes());
        }
        if flags != 0 {
            bytes.extend((0..0x18u8).map(|i| i * 3 + 1));
        }
        bytes.extend(2u16.to_le_bytes());
        for (id, rank) in [(0x0100_0041u32, 3u8), (0x0100_0042, 0xfe)] {
            bytes.extend(id.to_le_bytes());
            bytes.push(rank);
        }
        for (i, b) in bytes.into_iter().enumerate() {
            e.mem.set_u8(STREAM + i as u32, b);
        }
        if case.word(5) == 0 && case.word(2) == 0 {
            // Without a current load entry, no form resolves either. (With one, a wrong tag logs
            // the header message naming the entry's form, which resolves.)
            set_found(e, false);
            let save_load = e.mem.u32(SAVE_LOAD_GAME);
            e.mem.set_u32(save_load + SL_LOAD_ENTRY, 0);
        } else if case.word(2) == 0 {
            let m = form(e, 0x7f, 0, 0);
            e.mem.set_u32(FORM_MAP, m);
            set_found(e, true);
            let f = faction(e, 0, 0x41);
            e.mem.set_u32(LOOKUP_VALUE, f);
        }
        vec![c, flags, 0x99]
    })
    .run()
    .assert_same();
}

#[test]
fn abd_fatigue() {
    Diff::new(entry!(0x004a_8ae0, actor_base_data::fatigue(u32) -> u16))
        .abd_getter()
        .run()
        .assert_same();
}

// ---- TESActorBase (`actor_base`) and TESAttributes (`attributes`) ----

/// The one-line bodies the actor base's and the attributes' native code does in place (see their
/// module comments): left out of the translation's calls, with no double, as [`IN_PLACE`].
/// This family's own bodies the callers do in place: the attribute byte, the attribute getters by actor
/// value, the creature flag test 0x10 or 1 and the iterator's constructor. Each is left out only in its
/// callers' tests (in its own, it is the function under test).
const AB_ATTRIBUTE_BYTE: &[u32] = &[0x0048_0160];
const AB_ATTRIBUTE_GETTERS: &[u32] = &[
    0x005f_11f0,
    0x005f_1210,
    0x005f_1230,
    0x005f_1250,
    0x005f_1270,
    0x005f_1290,
    0x005f_12b0,
];
const AB_IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type
    0x0046_1580, // the base flags' test
    0x0044_ddc0, // the form flags
    0x0040_3550, // and their setter
    0x0084_e3a0, // the form id
    0x0046_9860, // the created-id test
    0x0047_e340, // the actor base data's change flags, set
    0x0047_e360, // and cleared
    0x008f_21d0, // its speed multiplier
    0x004f_1540, // the AI form's bytes
    0x004f_6de0,
    0x005b_b4d0,
    0x0047_ef30,
    0x0062_f2f0,
    0x0047_ee30,
    0x006e_cd40, // the health's setter
    0x0040_8da0, // the full name's text
    0x0041_81e0, // a reference's base object
    0x007a_f430,
    0x008d_8520, // a reference's process
    0x0072_6070, // the word at +4
    0x0042_ce10, // the save/load game's flag 2
    0x008c_71b0, // the change flags' word
    0x0042_8110, // a save buffer's change flags
    0x0042_80f0, // their bits
    0x0040_8d60, // a setting's value
    0x0082_5c00, // the save/load game's buffer position
    0x004f_d3e0, // its current save entry
    0x004f_d3c0, // and load entry
    0x008d_f040, // its version byte
    0x005d_8b10, // and its base's
    0x009d_2510, // the attributes' size
    0x0066_ec10, // ToActorValue
    0x0040_2d30, // the base component's constructor
];
/// The floats the combat formulas answer (`ST0`), a double each.
const FLOAT_ANSWERS: u32 = 0x0300_5000;
const FLOAT_CALLEES: [u32; 5] = [
    0x0064_4ce0, // CalcWeaponDamage
    0x0064_7cf0, // the clothing's rating
    0x0064_6360, // CalcArmorRating
    0x004b_e060, // the armour's base rating
    0x004b_e180, // and its extra
];
/// A text the full name holds (`Abc`).
const NAME_TEXT: u32 = 0x0300_5100;
/// The player reference.
const PLAYER_REF: u32 = 0x011d_ea3c;

fn float_answer<const I: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    let st0 = e.mem.f64(FLOAT_ANSWERS + 8 * I);
    Ret {
        st0,
        ..Ret::default()
    }
}

/// The actor base data world plus what the actor base reaches: the AI form's and spell list's
/// functions, the save/load game's change tests, the combat formulas, the iterator's walk, the
/// name's setter and the biped model form's members, all doubles; slots 0x22c and 0x468.
fn ab_world(e: &mut Engine) {
    actor_world(e);
    karma_settings(e, true);
    for page in [0x011c_a000, 0x0101_6000] {
        e.map(page, 0x1000);
    }
    answered!(
        e,
        0x0084_a620,
        0x0084_a740,
        0x0048_73d0,
        0x0047_ea30,
        0x0047_ea70,
        0x0048_e040,
        0x0048_e140,
        0x0048_d8f0,
        0x0048_da20,
        0x0048_dca0,
        0x0086_5e70,
        0x0048_9100,
        0x0096_bbc0,
        0x00ec_782f,
        0x0047_a1a0,
        0x0040_2c40,
        0x0048_a490,
        0x0048_8f50,
        0x0048_04d0,
        0x0048_0570,
        0x0048_9070,
    );
    e.register(FLOAT_CALLEES[0], float_answer::<0>);
    e.register(FLOAT_CALLEES[1], float_answer::<1>);
    e.register(FLOAT_CALLEES[2], float_answer::<2>);
    e.register(FLOAT_CALLEES[3], float_answer::<3>);
    e.register(FLOAT_CALLEES[4], float_answer::<4>);
    // The armour's base rating truncates to 65836, whose low word (300) is what the rating takes; its
    // extra rating is a hair above half a float's step at 11 (2^-21 + 2^-56), so 11 plus it rounds
    // up in a 24-bit add and to even (11) in a 53-bit add and the float store: the threads'
    // precisions give different results.
    let extra = f64::from_bits(0x3ea0_0000_0002_0000);
    for (i, v) in [7.25f64, 3.5, 11.0, 65836.75, extra]
        .into_iter()
        .enumerate()
    {
        e.mem.set_f64(FLOAT_ANSWERS + 8 * i as u32, v);
    }
    // LoadString: two characters and a zero into the buffer it is given.
    e.register(0x0086_49a0, |e, a| {
        for (i, b) in [b'N', b'm', 0].into_iter().enumerate() {
            e.mem.set_u8(a[1] + i as u32, b);
        }
        ret(0)
    });
    for slot in [0x22c, 0x468] {
        e.mem.set_u32(VTABLE + slot, VT_FN + slot);
    }
    e.register(VT_FN + 0x22c, slot_answer::<0x22c>);
    e.register(VT_FN + 0x468, slot_answer::<0x468>);
    for (i, b) in b"Abc\0".iter().enumerate() {
        e.mem.set_u8(NAME_TEXT + i as u32, *b);
    }
    let bgs = e.mem.alloc(0x300);
    e.mem.set_u32(BGS_SAVE_LOAD_GAME, bgs);
}

/// An actor base: form type `kind`, form flags `flags`, id `id`, its actor base data filled from `id`
/// (no factions), the base flags `base_flags`, the AI form's and the attributes' bytes, the health
/// form (the test vtable, health 0x37) and the full name holding [`NAME_TEXT`] (or nothing).
fn actor_base_form(
    e: &mut Engine,
    kind: u32,
    flags: u32,
    id: u32,
    base_flags: u32,
    named: bool,
) -> u32 {
    let a = e.mem.alloc(0x120);
    e.mem.set_u32(a, VTABLE);
    e.mem.set_u8(a + 4, kind as u8);
    e.mem.set_u32(a + 8, flags);
    e.mem.set_u32(a + 0xc, id);
    let c = a + 0x30;
    e.mem.set_u32(c, VTABLE);
    for i in 2..0x0b {
        e.mem
            .set_u32(c + 4 * i, 0x2357_1113u32.wrapping_mul(i).wrapping_add(id));
    }
    e.mem.set_u32(c + 4, base_flags);
    e.mem.set_f32(c + 0x14, 12.5);
    for i in [0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30] {
        e.mem.set_u32(c + i, 0);
    }
    e.mem.set_u32(c + 0x28, 0x0f0f_0003);
    for i in 0..0x20 {
        e.mem.set_u8(a + 0x90 + i, (0x21 + 7 * i) as u8);
    }
    e.mem.set_u32(a + 0x90, VTABLE);
    e.mem.set_u32(a + 0xb0, VTABLE);
    e.mem.set_u32(a + 0xb4, 0x37);
    e.mem.set_u32(a + 0xb8, VTABLE);
    for i in 0..7 {
        e.mem.set_u8(a + 0xbc + i, (0x41 + 5 * i) as u8);
    }
    e.mem.set_u32(a + 0xd0, VTABLE);
    e.mem.set_u32(a + 0xd4, if named { NAME_TEXT } else { 0 });
    a
}

/// Every actor base and attributes test runs in [`ab_world`].
fn ab_cases(d: Diff) -> Diff {
    d.forms()
        .ignore_calls(ABD_IN_PLACE)
        .ignore_calls(AB_IN_PLACE)
        .goes_by_address(&[0x0056_5730, 0x0041_8520, 0x0041_21b0])
}

const AB_TYPES: &[u32] = &[0x2a, 0x2b, 0x18];
const BASE_FLAGS: &[u32] = &[
    0,
    1,
    0x10,
    0x20,
    0x40,
    0x0004_0010,
    0x0080_0000,
    // The bits 2, 0x20000 and 0x400000, none a tested mask's own: a widened mask shows.
    0x0042_0002,
    0xffff_ffff,
];

/// A flag getter's cases: a form type and base flags.
fn ab_flag_cases(d: Diff) -> Diff {
    d.ab()
        .inputs(&[Input::Of(AB_TYPES), Input::Of(BASE_FLAGS)])
        .setup(|e, case| {
            ab_world(e);
            vec![actor_base_form(
                e,
                case.word(0),
                0,
                0x0100_0001,
                case.word(1),
                false,
            )]
        })
}

/// The save/load set-ups: save blocks or not, the reports on or not, a current save and load
/// entry or not, the save version (0x53 or 0x6d), and the buffer position over the stream.
fn ab_save_setup(e: &mut Engine, case: &engine_core::typed::diff::Case, named: bool) -> u32 {
    ab_world(e);
    let a = actor_base_form(e, 0x2a, 0x0040_0000, 0x0100_0abc, 0x11, named);
    let save_load = e.mem.alloc(0x100);
    e.mem.set_u32(SAVE_LOAD_GAME, save_load);
    set_answer(e, 0x0086_2110, case.word(0));
    e.mem.set_u8(0x011d_e4e8 + 4, case.word(1) as u8);
    if case.word(2) != 0 {
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry, 0x0100_0abc);
        e.mem.set_u32(entry + 5, 0x1234_5678);
        e.mem.set_u8(entry + 9, 0x52);
        e.mem.set_u32(save_load + SL_SAVE_ENTRY, entry);
        e.mem.set_u32(save_load + SL_LOAD_ENTRY, entry);
        let m = form(e, 0x7f, 0, 0);
        e.mem.set_u32(FORM_MAP, m);
        set_found(e, true);
        e.mem.set_u32(LOOKUP_VALUE, a);
    }
    let version = if case.word(3) != 0 { 0x6d } else { 0x53 };
    e.mem.set_u8(save_load + SL_VERSION, version);
    e.mem.set_u32(save_load + SL_POSITION, STREAM);
    set_answer(e, 0x0048_d8f0, 0x0011);
    a
}

/// The actor base tests' shared cases, as steps of the `Diff` chain.
trait AbCases {
    fn ab(self) -> Diff;
    fn ab_flags(self) -> Diff;
    fn ab_attribute_getter(self) -> Diff;
    fn ab_attribute_setter(self) -> Diff;
    fn ab_change(self) -> Diff;
    fn ab_buffer(self) -> Diff;
}

impl AbCases for Diff {
    fn ab(self) -> Diff {
        ab_cases(self)
    }
    fn ab_flags(self) -> Diff {
        ab_flag_cases(self)
    }
    fn ab_attribute_getter(self) -> Diff {
        self.ab()
            .ignore_calls(AB_ATTRIBUTE_BYTE)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                ab_world(e);
                let a = actor_base_form(e, 0x2a, 0, 0x0100_0002 + case.word(0), 0, false);
                vec![a + 0xb8]
            })
    }
    fn ab_attribute_setter(self) -> Diff {
        self.ab()
            .inputs(&[Input::Of(&[0, 7, 0xff]), Input::Flag])
            .setup(|e, case| {
                ab_world(e);
                let a = actor_base_form(e, 0x2a, 0, 0x0100_0003, 0, false);
                give_casts(
                    e,
                    a + 0xb8,
                    &[TYPE_TES_ATTRIBUTES],
                    &[(TYPE_TES_FORM, if case.word(1) != 0 { a } else { 0 })],
                );
                vec![a + 0xb8, case.word(0)]
            })
    }
    fn ab_change(self) -> Diff {
        self.ab()
            .inputs(&[
                Input::Of(&[0x0100_0001, 0xff00_0000, 0xfeff_ffff]),
                Input::Flag,
                Input::Of(&[0, 0x10, 0xffff_ffff]),
            ])
            .setup(|e, case| {
                ab_world(e);
                let a = actor_base_form(e, 0x2a, 0, case.word(0), 0, false);
                registries(e, false, 0, false, true, a);
                let bgs = e.mem.alloc(0x300);
                e.mem.set_u32(BGS_SAVE_LOAD_GAME, bgs);
                set_answer(e, 0x0084_a620, case.word(1));
                set_answer(e, 0x0084_a740, case.word(1));
                vec![a, case.word(2)]
            })
    }
    fn ab_buffer(self) -> Diff {
        self.ab()
            .inputs(&[Input::Of(&[0, 0x20, 0xffff_ffff]), Input::Flag])
            .setup(|e, case| {
                ab_world(e);
                let a = actor_base_form(e, 0x2b, 0x1234_5678, 0x14, 0x11, case.word(1) != 0);
                let buffer = e.mem.alloc(0x20);
                e.mem.set_u32(buffer + SAVE_KIND_AT, case.word(0));
                vec![a, buffer]
            })
    }
}

#[test]
fn ab_creature_flag_20() {
    Diff::new(entry!(0x005f_0c40, actor_base::creature_flag_20(u32) -> bool))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_is_immobile() {
    Diff::new(entry!(0x005f_0c80, actor_base::is_immobile(u32) -> bool))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_get_sex() {
    Diff::new(entry!(0x005f_0cc0, actor_base::get_sex(u32) -> i32))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_npc_flag_10() {
    Diff::new(entry!(0x005f_0d00, actor_base::npc_flag_10(u32) -> bool))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_creature_flag_10_or_1() {
    Diff::new(entry!(0x005f_0b50, actor_base::creature_flag_10_or_1(u32) -> bool))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_creature_flag_40_or_1() {
    Diff::new(entry!(0x005f_0bf0, actor_base::creature_flag_40_or_1(u32) -> bool))
        .ab_flags()
        .run()
        .assert_same();
}

#[test]
fn ab_creature_flags_allow() {
    Diff::new(entry!(0x005f_0ba0, actor_base::creature_flags_allow(u32) -> bool))
        .ab_flags()
        .ignore_calls(&[0x005f_0b50])
        .run()
        .assert_same();
}

#[test]
fn ab_starts_dead() {
    Diff::new(entry!(0x005f_0f50, actor_base::starts_dead(u32) -> bool))
        .ab()
        .inputs(&[Input::Of(&[0, 0x0008_0000, 0xfff7_ffff, 0xffff_ffff])])
        .setup(|e, case| {
            ab_world(e);
            vec![actor_base_form(
                e,
                0x2a,
                case.word(0),
                0x0100_0001,
                0,
                false,
            )]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_set_starts_dead() {
    Diff::new(entry!(0x0056_5210, actor_base::set_starts_dead(u32, u8)))
        .ab()
        .inputs(&[
            Input::Of(&[0, 0x0008_0000, 0xffff_ffff]),
            Input::Of(&[0, 1, 0x80]),
        ])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, 0x2a, case.word(0), 0x0100_0001, 0, false);
            vec![a, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_set_npc_flag_10() {
    Diff::new(entry!(0x005f_0d30, actor_base::set_npc_flag_10(u32, u8)))
        .ab()
        .inputs(&[
            Input::Of(AB_TYPES),
            Input::Of(&[0, 0x10, 0xffff_ffff]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, case.word(0), 0, 0x0100_0001, case.word(1), false);
            vec![a, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_5() {
    Diff::new(entry!(0x005f_11f0, actor_base::attribute_5(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_6() {
    Diff::new(entry!(0x005f_1210, actor_base::attribute_6(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_7() {
    Diff::new(entry!(0x005f_1230, actor_base::attribute_7(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_8() {
    Diff::new(entry!(0x005f_1250, actor_base::attribute_8(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_9() {
    Diff::new(entry!(0x005f_1270, actor_base::attribute_9(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_a() {
    Diff::new(entry!(0x005f_1290, actor_base::attribute_a(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_attribute_b() {
    Diff::new(entry!(0x005f_12b0, actor_base::attribute_b(u32) -> u32))
        .ab_attribute_getter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_5() {
    Diff::new(entry!(0x005f_14b0, actor_base::set_attribute_5(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_6() {
    Diff::new(entry!(0x005f_14d0, actor_base::set_attribute_6(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_7() {
    Diff::new(entry!(0x005f_14f0, actor_base::set_attribute_7(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_8() {
    Diff::new(entry!(0x005f_1510, actor_base::set_attribute_8(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_9() {
    Diff::new(entry!(0x005f_1530, actor_base::set_attribute_9(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_a() {
    Diff::new(entry!(0x005f_1550, actor_base::set_attribute_a(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_set_attribute_b() {
    Diff::new(entry!(0x005f_1570, actor_base::set_attribute_b(u32, u8)))
        .ab_attribute_setter()
        .run()
        .assert_same();
}

#[test]
fn ab_get_health() {
    Diff::new(entry!(0x005f_0b00, actor_base::get_health(u32) -> u32))
        .ab()
        .inputs(&[Input::Of(&[0, 0x64, 0xffff_ffff])])
        .setup(|e, case| {
            ab_world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x10, case.word(0));
            vec![actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_set_health() {
    Diff::new(entry!(0x005f_0b30, actor_base::set_health(u32, u32)))
        .ab()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ab_world(e);
            vec![
                actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false),
                case.word(0),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_player_or_default_value() {
    Diff::new(entry!(0x005f_0f80, actor_base::player_or_default_value(u32) -> u32))
        .ab()
        .inputs(&[Input::Of(&[0, 5]), Input::Flag])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
            e.mem.set_u32(0x011c_aff0, case.word(0));
            e.mem.set_u32(0x011c_afec, 9);
            let player = e.mem.alloc(0x80);
            let base = if case.word(1) != 0 { a } else { a + 0x10 };
            e.mem.set_u32(player + 0x20, base);
            e.mem.set_u32(PLAYER_REF, player);
            vec![a]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_add_change() {
    Diff::new(entry!(0x005f_1630, actor_base::add_change(u32, u32)))
        .ab_change()
        .run()
        .assert_same();
}

#[test]
fn ab_remove_change() {
    Diff::new(entry!(0x005f_1690, actor_base::remove_change(u32, u32)))
        .ab_change()
        .run()
        .assert_same();
}

#[test]
fn ab_get_actor_value() {
    Diff::new(entry!(0x005f_0fb0, actor_base::get_actor_value(u32, u32) -> u32))
        .ab()
        .ignore_calls(AB_ATTRIBUTE_GETTERS)
        .ignore_calls(AB_ATTRIBUTE_BYTE)
        .inputs(&[
            Input::Of(&[
                0,
                1,
                2,
                3,
                4,
                5,
                6,
                7,
                8,
                9,
                0xa,
                0xb,
                0xc,
                0x10,
                0x15,
                0x16,
                0x17,
                0x39,
                0xffff_ffff,
            ]),
            // The karma: 12.75 and -7.5 truncate (to 12 and -7) where rounding would not; 12.5.
            Input::Of(&[0x414c_0000, 0xc0f0_0000, 0x4148_0000]),
        ])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
            e.mem.set_u32(SLOT_ANSWERS + 0x10, 0x55);
            e.mem.set_u32(SLOT_ANSWERS + 0x60, 0x0001_0123);
            e.mem.set_u32(SLOT_ANSWERS + 0x64, case.word(1));
            vec![a + 0x100, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_set_actor_value() {
    Diff::new(entry!(
        0x005f_12d0,
        actor_base::set_actor_value(u32, u32, u32)
    ))
    .ab()
    .inputs(&[
        Input::Of(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9,
            0xa,
            0xb,
            0xc,
            0x10,
            0x15,
            0x16,
            0x17,
            0xffff_ffff,
        ]),
        Input::Of(&[0, 0x1234_5678, 0xffff_fffe, 0x0100_0001]),
    ])
    .setup(|e, case| {
        ab_world(e);
        let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
        give_casts(e, a + 0xb8, &[TYPE_TES_ATTRIBUTES], &[(TYPE_TES_FORM, a)]);
        vec![a, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn ab_get_desirability() {
    // Each item type, its cast found or not, its health or none, and a null actor base.
    Diff::new(entry!(0x005f_0d60, actor_base::get_desirability(u32, u32) -> f32))
        .ab()
        .inputs(&[
            Input::Of(&[0x29, 0x28, 0x1a, 0x18, 0x1e, 0x2a, 0xff]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
            let item = e.mem.alloc(0x80);
            e.mem.set_u32(item, VTABLE);
            e.mem.set_u8(item + 4, case.word(0) as u8);
            e.mem.set_u32(item + 0xc, 0x0100_0040);
            e.mem.set_u32(item + 0x5c, 0x0abc_0001);
            let found = if case.word(1) != 0 { item } else { 0 };
            give_casts(
                e,
                item,
                &[TYPE_TES_FORM],
                &ITEM_TYPES.map(|target| (target, found)),
            );
            set_answer(e, 0x0048_73d0, case.word(2));
            e.mem.set_u32(0x0101_6410, 0x7fa0_0001);
            let this = [a, 0, a][case.word(3) as usize];
            let item = if case.word(3) == 2 { 0 } else { item };
            vec![this, item]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_should_run_init_default_worn() {
    Diff::new(entry!(
        0x005f_1590,
        actor_base::should_run_init_default_worn(u32, u32) -> bool
    ))
    .ab()
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 0x0020_0000]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        ab_world(e);
        let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
        let bgs = e.mem.u32(BGS_SAVE_LOAD_GAME);
        e.mem.set_u32(bgs + 0x244, case.word(0) | 0x10);
        let reference = form(e, 0x3b, case.word(1), 0x0100_0050);
        e.mem.set_u32(SLOT_ANSWERS + 0x22c, case.word(2));
        set_answer(e, 0x0084_a6d0, case.word(3));
        vec![a, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn ab_save_to_buffer() {
    Diff::new(entry!(0x005f_1f30, actor_base::save_to_buffer(u32, u32)))
        .ab_buffer()
        .run()
        .assert_same();
}

#[test]
fn ab_load_from_buffer() {
    Diff::new(entry!(0x005f_1fd0, actor_base::load_from_buffer(u32, u32)))
        .ab_buffer()
        .run()
        .assert_same();
}

#[test]
fn ab_save_size() {
    Diff::new(entry!(0x005f_16f0, actor_base::save_size(u32, u32) -> u16))
        .ab()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x20, 0x22, 0xffff_ffff]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let a = ab_save_setup(e, case, case.word(5) != 0);
            vec![a, case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_save_game() {
    Diff::new(entry!(0x005f_18c0, actor_base::save_game(u32, u32)))
        .ab()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x20, 0x22]),
            Input::Flag,
        ])
        .setup(|e, case| {
            let a = ab_save_setup(e, case, case.word(5) != 0);
            vec![a, case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_save_game_block_too_big() {
    // A spell list save that leaves the position 0xffff or 0x10000 bytes past the block's size
    // placeholder (4 bytes into the stream, after the tag): no warning, then the block's warning.
    Diff::new(entry!(0x005f_18c0, actor_base::save_game(u32, u32)))
        .ab()
        .inputs(&[
            Input::Of(&[1]),
            Input::Flag,
            Input::Of(&[0]),
            Input::Flag,
            Input::Of(&[0xffff, 0x1_0000]),
        ])
        .setup(|e, case| {
            let a = ab_save_setup(e, case, false);
            let past = case.word(4);
            e.register_double(0x0048_da20, move |e, _| {
                let save_load = e.mem.u32(SAVE_LOAD_GAME);
                e.mem.set_u32(save_load + SL_POSITION, STREAM + 4 + past);
                ret(0)
            });
            e.map(STREAM + 0x1_0000, 0x1000);
            vec![a, 0]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_load_game() {
    // The stream: the block's tag right or wrong; its size short, exact or long; the name's
    // length byte and characters where the reads reach them (version 0x53).
    Diff::new(entry!(0x005f_1b30, actor_base::load_game(u32, u32, u32)))
        .ab()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 0x20]),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let a = ab_save_setup(e, case, false);
            let blocks = case.word(0) != 0;
            let named = case.word(4) != 0;
            if blocks && case.word(5) != 0 {
                e.mem.set_u32(STREAM, 0x424c_4f4b);
            }
            let header = if blocks { 6 } else { 0 };
            let data = if blocks { 8 } else { 2 };
            let name_at = header + data;
            if named {
                e.mem.set_u8(STREAM + name_at, 3);
                for (i, b) in b"Xyz".iter().enumerate() {
                    e.mem.set_u8(STREAM + name_at + 1 + i as u32, *b);
                }
            }
            if blocks {
                let exact = 2 + data + if named { 4 } else { 0 };
                let size = [exact - 1, exact, exact + 5][case.word(6) as usize];
                e.mem.set_u16(STREAM + 4, size as u16);
            }
            vec![a, case.word(4), 0x77]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_reset_3d() {
    Diff::new(entry!(0x005f_20a0, actor_base::reset_3d(u32, u8)))
        .ab()
        .ignore_calls(&[0x005f_2150])
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            ab_world(e);
            let a = actor_base_form(e, 0x2a, 0, 0x0100_0001, 0, false);
            let player = e.mem.alloc(0x80);
            let base = if case.word(1) != 0 { a } else { a + 0x10 };
            e.mem.set_u32(player + 0x20, base);
            if case.word(2) != 0 {
                let process = form(e, 0, 0, 0);
                e.mem.set_u32(player + 0x68, process);
            }
            e.mem.set_u32(PLAYER_REF, player);
            vec![a, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_construct_reset_3d_iterator() {
    Diff::new(entry!(0x005f_2150, actor_base::construct_reset_3d_iterator(u32) -> u32))
        .ab()
        .setup(|e, _| {
            ab_world(e);
            vec![data(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn ab_reset_3d_operate() {
    Diff::new(entry!(0x005f_2170, actor_base::reset_3d_operate(u32, u32)))
        .ab()
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            ab_world(e);
            let iterator = data(e, 0x10);
            let reference = e.mem.alloc(0x80);
            e.mem.set_u32(iterator + 8, 0x0100_7000);
            let base = if case.word(0) != 0 {
                0x0100_7000
            } else {
                0x0100_7001
            };
            e.mem.set_u32(reference + 0x20, base);
            if case.word(1) != 0 {
                let process = form(e, 0, 0, 0);
                e.mem.set_u32(reference + 0x68, process);
            }
            vec![iterator, reference]
        })
        .run()
        .assert_same();
}

/// An attributes component: the test vtable and seven bytes from `seed`.
fn attributes_component(e: &mut Engine, seed: u32) -> u32 {
    let c = e.mem.alloc(0x10);
    e.mem.set_u32(c, VTABLE);
    for i in 0..7 {
        e.mem.set_u8(c + 4 + i, (seed * 0x1d + 3 * i) as u8);
    }
    c
}

#[test]
fn attributes_load_data() {
    Diff::new(entry!(0x0048_0130, attributes::load_data(u32, u32) -> u32))
        .ab()
        .setup(|e, _| {
            ab_world(e);
            vec![attributes_component(e, 1), data(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_save_data() {
    Diff::new(entry!(0x0048_0100, attributes::save_data(u32, u32) -> u32))
        .ab()
        .setup(|e, _| {
            ab_world(e);
            vec![attributes_component(e, 2), data(e, 0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_initialize_data_component() {
    Diff::new(entry!(
        0x0047_ffc0,
        attributes::initialize_data_component(u32)
    ))
    .ab()
    .setup(|e, _| {
        ab_world(e);
        vec![attributes_component(e, 3)]
    })
    .run()
    .assert_same();
}

#[test]
fn attributes_copy_component() {
    Diff::new(entry!(0x0048_0000, attributes::copy_component(u32, u32)))
        .ab()
        .ignore_calls(AB_ATTRIBUTE_BYTE)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            ab_world(e);
            let (this, source) = (attributes_component(e, 4), attributes_component(e, 5));
            let cast = if case.word(0) != 0 { source } else { 0 };
            give_casts(
                e,
                source,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_ATTRIBUTES, cast)],
            );
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_compare_component() {
    // Not an attributes component; the same bytes; one differing byte (the first or the last).
    Diff::new(entry!(0x0048_0070, attributes::compare_component(u32, u32) -> bool))
        .ab()
        .ignore_calls(AB_ATTRIBUTE_BYTE)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            ab_world(e);
            let (this, other) = (attributes_component(e, 6), attributes_component(e, 6));
            match case.word(0) {
                2 => e.mem.set_u8(other + 4, 0xee),
                3 => e.mem.set_u8(other + 0xa, 0xee),
                _ => {}
            }
            let cast = if case.word(0) != 0 { other } else { 0 };
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_ATTRIBUTES, cast)],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_attribute() {
    Diff::new(entry!(0x0048_0160, attributes::attribute(u32, u32) -> u32))
        .ab()
        .inputs(&[Input::Of(&[1, 5, 8, 0xb, 0xfc, 0x100])])
        .setup(|e, case| {
            ab_world(e);
            vec![attributes_component(e, 7), case.word(0)]
        })
        .run()
        .assert_same();
}

/// Where `SetAttributeValue`'s cases put the component's vtable.
const ATTRIBUTES_VTABLES: u32 = 0x0305_0000;

#[test]
fn attributes_set_attribute_value() {
    Diff::new(entry!(
        0x0048_0180,
        attributes::set_attribute_value(u32, u32, u8, u8)
    ))
    .ab()
    .inputs(&[
        Input::Of(&[1, 5, 0xb]),
        Input::Of(&[0, 0x99]),
        Input::Of(&[0, 1, 0x80]),
        Input::Flag,
        // The form's slot 0x48: a stand-in, `TESActorBase::AddChange` or `TESForm::AddChange`.
        Input::Of(&[0, 1, 2]),
        // A loaded or a created form.
        Input::Of(&[0x0100_0060, 0xff00_0010]),
    ])
    .setup(|e, case| {
        ab_world(e);
        let this = attributes_component(e, 8);
        let form = actor_base_form(e, 0x2a, 0, case.word(5), 0, false);
        if case.word(4) != 0 {
            let vtable = e.mem.alloc(0x50);
            let add_change = if case.word(4) == 1 {
                0x005f_1630
            } else {
                0x0048_4b60
            };
            e.mem.set_u32(vtable + 0x48, add_change);
            e.mem.set_u32(form, vtable);
        }
        // Code 1 stores the value over the low byte of the component's vtable pointer, which the
        // cast then reads (as the exe's would): the vtable sits where that byte is the value's.
        e.map(ATTRIBUTES_VTABLES, 0x1000);
        give_casts_at(
            e,
            this,
            ATTRIBUTES_VTABLES + 0x100 + (case.word(1) & 0xff),
            &[TYPE_TES_ATTRIBUTES],
            &[(TYPE_TES_FORM, if case.word(3) != 0 { form } else { 0 })],
        );
        vec![this, case.word(0), case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn attributes_save_size() {
    Diff::new(entry!(0x0048_01e0, attributes::save_size(u32, u32) -> u16))
        .ab()
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            ab_world(e);
            vec![attributes_component(e, 9), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_save_game() {
    Diff::new(entry!(0x0048_0210, attributes::save_game(u32, u32)))
        .ab()
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            ab_world(e);
            vec![attributes_component(e, 9), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_load_game() {
    Diff::new(entry!(0x0048_0240, attributes::load_game(u32, u32, u32)))
        .ab()
        .inputs(&[Input::Of(FLAGS)])
        .setup(|e, case| {
            ab_world(e);
            vec![attributes_component(e, 9), case.word(0), 0x77]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_save_to_buffer() {
    Diff::new(entry!(0x0048_0270, attributes::save_to_buffer(u32, u32)))
        .ab()
        .inputs(&[Input::Of(&[0, 4, 0xffff_fffb, 0xffff_ffff])])
        .setup(|e, case| {
            ab_world(e);
            let buffer = e.mem.alloc(0x20);
            e.mem.set_u32(buffer + SAVE_KIND_AT, case.word(0));
            vec![attributes_component(e, 10), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_load_from_buffer() {
    Diff::new(entry!(0x0048_02b0, attributes::load_from_buffer(u32, u32)))
        .ab()
        .inputs(&[Input::Of(&[0, 4, 0xffff_fffb, 0xffff_ffff])])
        .setup(|e, case| {
            ab_world(e);
            let buffer = e.mem.alloc(0x20);
            e.mem.set_u32(buffer + SAVE_KIND_AT, case.word(0));
            vec![attributes_component(e, 11), buffer]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_construct_biped_model_form() {
    Diff::new(entry!(0x0048_02f0, attributes::construct_biped_model_form(u32) -> u32))
        .ab()
        .setup(|e, _| {
            ab_world(e);
            vec![data(e, 0xdc)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_construct_model_rdt_at() {
    Diff::new(entry!(0x0048_03e0, attributes::construct_model_rdt_at(u32) -> u32))
        .ab()
        .setup(|e, _| {
            ab_world(e);
            vec![data(e, 0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn attributes_destruct_biped_model_form() {
    Diff::new(entry!(
        0x0048_0400,
        attributes::destruct_biped_model_form(u32)
    ))
    .ab()
    .setup(|e, _| {
        ab_world(e);
        vec![data(e, 0xdc)]
    })
    .run()
    .assert_same();
}

// ---- TESAIForm (`ai_form`) and TESAnimation (`animation`) ----

/// The words the AI form's and the animation's callees by address answer, one each from
/// [`AI_ANSWERS`]: the equip type and a file's chunk type. (The package list's operations are
/// this family's: their own code runs, over the package world.)
const AI_ANSWERS: u32 = 0x0300_7000;
const AI_ANSWERED: [u32; 1] = [
    0x0047_26b0, // a file's chunk type
];
/// The animation's vtable: slot 4 (`ClearDataComponent`) holds the class's own function or a
/// stand-in that answers a word.
const ANIM_VTABLE: u32 = 0x0300_7100;
/// The bytes the file's chunk read gives, as many as [`AI_CHUNK_SIZE`] says.
const AI_CHUNK: u32 = 0x0300_7200;
const AI_CHUNK_SIZE: u32 = 0x0300_72f0;
const TYPE_TES_AI_FORM: u32 = 0x0118_6cd4;
const TYPE_TES_ANIMATION: u32 = 0x0118_584c;
const AI_FORM_VTABLE: u32 = 0x0101_be98;
const KFFZ: u32 = 0x5a46_464b;
/// The five copied settings (setting, copy), their guard byte, the byte setting `InitItem` reads.
const AI_SETTINGS: [(u32, u32); 5] = [
    (0x011c_533c, 0x011c_52a8),
    (0x011c_5320, 0x011c_52ac),
    (0x011c_52fc, 0x011c_52b0),
    (0x011c_530c, 0x011c_52b4),
    (0x011c_52e4, 0x011c_52b8),
];
const AI_SETTINGS_COPIED: u32 = 0x011c_52c0;
const AI_INIT_ITEM_SETTING: u32 = 0x011c_5348;

/// The one-line bodies of other classes the AI form's and the animation's native code does in
/// place (see their module comments): left out of the translations' calls, with no double, as
/// [`IN_PLACE`] (which has the form type, the base component's and the empty list's constructors,
/// the aggression getter, a file's chunk size and a save buffer's change flags).
const AI_IN_PLACE: &[u32] = &[
    0x004f_6de0, // the confidence
    0x005b_b4d0, // the energy
    0x0062_f2f0, // the mood
    0x0070_5cf0, // the aggro radius flag
    0x0082_5c00, // the aggro radius
    0x0084_e3a0, // the service flags
    0x0082_4060, // the training level
    0x0050_0940, // the package list's address
    0x0068_0890, // its constructor
    0x0040_3e20, // a float setting's value pointer
    0x0040_8d60, // a byte setting's
    0x0041_81e0, // a reference's base form
    0x0082_56d0, // a list's empty test
    0x0068_15c0, // a node's item slot
    0x0072_6070, // its next node
];
/// The family's own getters its callers do in place: listed only in their callers' tests.
const AI_OWN_IN_PLACE: &[u32] = &[
    0x0047_ee30, // the assistance
    0x0047_ef30, // the responsibility
    0x0047_f000, // the training skill
    0x0047_efe0, // the service flags' test
    0x0047_f060, // the training skill's range
];

fn ai_answer_at(addr: u32) -> u32 {
    let index = AI_ANSWERED
        .iter()
        .position(|a| *a == addr)
        .expect("an answered callee");
    AI_ANSWERS + 4 * index as u32
}

fn ai_answer<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ai_answer_at(A)))
}

fn set_ai_answer(e: &mut Engine, addr: u32, value: u32) {
    e.mem.set_u32(ai_answer_at(addr), value);
}

macro_rules! ai_answered {
    ($e:expr, $($addr:expr),* $(,)?) => {
        $( $e.register($addr, ai_answer::<{ $addr }>); )*
    };
}

/// The package world plus what the AI form and the animation reach: their callees' answers, the
/// slot stand-in, a chunk read of the case's bytes and the save/load game.
fn ai_world(e: &mut Engine) {
    package_world(e);
    ai_answered!(e, 0x0047_26b0);
    e.register(VT_FN + 4, slot_answer::<4>);
    e.register(0x0047_2890, |e, a| {
        let size = e.mem.u32(AI_CHUNK_SIZE);
        copy_bytes(e, a[1], AI_CHUNK, size);
        ret(1)
    });
    let save_load = e.mem.alloc(0x20);
    e.mem.set_u32(SAVE_LOAD_GAME, save_load);
}

/// An actor base form (the test vtable) and its `TESAIForm` at +0x90, returned: the class's vtable,
/// then the AI data's bytes made from `seed`, and a package list of none, one or two packages.
fn ai_form(e: &mut Engine, seed: u32) -> u32 {
    let owner = e.mem.alloc(0xc0);
    e.mem.set_u32(owner, VTABLE);
    let ai = owner + 0x90;
    e.mem.set_u32(ai, AI_FORM_VTABLE);
    for i in 4..0x20 {
        e.mem
            .set_u8(ai + i, seed.wrapping_mul(0x3b).wrapping_add(i * 0x11) as u8);
    }
    let items = packages(e, seed, seed % 3, false);
    set_list(e, ai + 0x18, &items);
    ai
}

/// The ranged fields a case picks: the mood and confidence below their counts and a training skill
/// that is a skill (`low`), or each past it.
fn set_ai_ranges(e: &mut Engine, ai: u32, low: bool) {
    let (mood, confidence, skill) = if low { (3, 2, 5) } else { (9, 6, 0x30) };
    e.mem.set_u8(ai + 8, mood);
    e.mem.set_u8(ai + 5, confidence);
    e.mem.set_u8(ai + 0x10, skill);
}

/// A C string of the test's own.
fn c_string(e: &mut Engine, text: &[u8]) -> u32 {
    let s = e.mem.alloc(text.len() as u32 + 1);
    for (i, b) in text.iter().enumerate() {
        e.mem.set_u8(s + i as u32, *b);
    }
    s
}

/// An animation component on [`ANIM_VTABLE`], its name list holding `names` (a `None` is a node
/// with no name; further nodes are blocks of their own).
fn animation(e: &mut Engine, names: &[Option<&str>]) -> u32 {
    let a = e.mem.alloc(0xc);
    e.mem.set_u32(a, ANIM_VTABLE);
    let mut node = a + 4;
    for (i, name) in names.iter().enumerate() {
        if i > 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        let text = name.map_or(0, |n| c_string(e, n.as_bytes()));
        e.mem.set_u32(node, text);
    }
    a
}

/// The name lists the animation's cases pick from.
const NAME_LISTS: [&[Option<&str>]; 5] = [
    &[],
    &[Some("walk.kf")],
    &[Some("walk.kf"), Some("Run.KF"), Some("idle.kf")],
    &[Some("walk.kf"), None, Some("idle.kf")],
    &[None, Some("jump.kf")],
];

/// The AI form's and the animation's cases: the forms family's, with their own in-place bodies.
fn ai_cases(d: Diff) -> Diff {
    pk_locals(
        d.forms()
            .ignore_calls(AI_IN_PLACE)
            .ignore_calls(PK_IN_PLACE)
            .ignore_calls(PK_OWN_IN_PLACE)
            .goes_by_address(PK_BY_ADDRESS),
    )
}

/// The AI form's and the animation's shared cases, as steps of the `Diff` chain.
trait AiCases {
    fn ai(self) -> Diff;
    fn ai_caller(self) -> Diff;
    fn ai_byte_setter(self) -> Diff;
    fn ai_setter(self, values: &'static [u32]) -> Diff;
    fn ai_getter(self) -> Diff;
    fn ai_saves(self, words: usize) -> Diff;
    fn ai_buffer(self) -> Diff;
    fn ai_reference(self) -> Diff;
    fn names(self) -> Diff;
}

impl AiCases for Diff {
    fn ai(self) -> Diff {
        ai_cases(self)
    }
    fn ai_caller(self) -> Diff {
        ai_cases(self).ignore_calls(AI_OWN_IN_PLACE)
    }
    fn ai_byte_setter(self) -> Diff {
        ai_byte_setter_cases(self)
    }
    fn ai_setter(self, values: &'static [u32]) -> Diff {
        ai_setter_cases(self, values)
    }
    fn ai_getter(self) -> Diff {
        ai_getter_cases(self)
    }
    fn ai_saves(self, words: usize) -> Diff {
        ai_saves_cases(self, words)
    }
    fn ai_buffer(self) -> Diff {
        ai_buffer_cases(self)
    }
    fn ai_reference(self) -> Diff {
        ai_reference_cases(self)
    }
    fn names(self) -> Diff {
        names_cases(self)
    }
}

/// A byte setter with a notify flag: a value (its low byte stored) and the flag (its low byte
/// tested), on components from two seeds.
fn ai_byte_setter_cases(d: Diff) -> Diff {
    d.ai()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x7f, 0xff, 0x1_23]),
            Input::Of(&[0, 1, 0x100, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            ai_world(e);
            vec![ai_form(e, case.word(0)), case.word(1), case.word(2)]
        })
}

/// A setter of one value, on components from two seeds.
fn ai_setter_cases(d: Diff, values: &'static [u32]) -> Diff {
    d.ai()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(values)])
        .setup(|e, case| {
            ai_world(e);
            vec![ai_form(e, case.word(0)), case.word(1)]
        })
}

/// A getter: components from a few seeds.
fn ai_getter_cases(d: Diff) -> Diff {
    d.ai()
        .inputs(&[Input::Of(&[0, 1, 0x7f, 0xff])])
        .setup(|e, case| {
            ai_world(e);
            vec![ai_form(e, case.word(0))]
        })
}

/// The save game functions: the change flags (with flag 8 or not) and, for the load (`words` 3),
/// the word it does not read.
fn ai_saves_cases(d: Diff, words: usize) -> Diff {
    d.ai()
        .inputs(&[Input::Of(&[0, 8, 7, 0xffff_ffff]), Input::Of(&[0, 0x55])])
        .setup(move |e, case| {
            ai_world(e);
            e.mem.set_u32(READ_WORD, 0x1234_5678);
            let mut call = vec![ai_form(e, 3), case.word(0), case.word(1)];
            call.truncate(words);
            call
        })
}

/// The save buffer functions: the buffer's change flags (its word at +0x17).
fn ai_buffer_cases(d: Diff) -> Diff {
    d.ai()
        .inputs(&[Input::Of(&[0, 8, 7, 0xffff_ffff])])
        .setup(|e, case| {
            ai_world(e);
            e.mem.set_u32(READ_WORD, 0x1234_5678);
            let buffer = e.mem.alloc(0x20);
            e.mem.set_u32(buffer + 0x17, case.word(0));
            vec![ai_form(e, 5), buffer]
        })
}

/// The package queries' references: none, one whose base form is none, one with a base form; the
/// list's answer.
fn ai_reference_cases(d: Diff) -> Diff {
    d.ai()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x77])])
}

/// The reference a package query's case picks (0, a reference with no base form, or one with an
/// actor base form at +0x20).
fn ai_reference(e: &mut Engine, pick: u32) -> u32 {
    if pick == 0 {
        return 0;
    }
    let reference = e.mem.alloc(0x80);
    let process = process(e, 0, 0, reference);
    e.mem.set_u32(reference + REF_PROCESS, process);
    if pick == 2 {
        let base = ai_form(e, 7) - 0x90;
        e.mem.set_u32(reference + 0x20, base);
    }
    reference
}

/// The animation's name cases: one of [`NAME_LISTS`] and the case-blind compare's answer (0: the
/// same name). The list's append is handed a local's address, which the typed side may place
/// elsewhere.
fn names_cases(d: Diff) -> Diff {
    d.ai()
        .local_at(0x0090_5820, 1, 4)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 0xffff_ffff])])
}

#[test]
fn ai_clear_data_component() {
    Diff::new(entry!(0x0047_ede0, ai_form::clear_data_component(u32)))
        .ai_getter()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ai_set_aggression() {
    Diff::new(entry!(0x0047_ee00, ai_form::set_aggression(u32, u8, u8)))
        .ai_byte_setter()
        .run()
        .assert_same();
}

#[test]
fn ai_set_confidence() {
    Diff::new(entry!(0x0047_eed0, ai_form::set_confidence(u32, u8, u8)))
        .ai_byte_setter()
        .run()
        .assert_same();
}

#[test]
fn ai_set_energy() {
    Diff::new(entry!(0x0047_ef00, ai_form::set_energy(u32, u8, u8)))
        .ai_byte_setter()
        .run()
        .assert_same();
}

#[test]
fn ai_set_responsibility() {
    Diff::new(entry!(
        0x0047_ef50,
        ai_form::set_responsibility(u32, u8, u8)
    ))
    .ai_byte_setter()
    .run()
    .assert_same();
}

#[test]
fn ai_is_skill() {
    Diff::new(entry!(0x0047_f060, ai_form::is_skill(i32) -> bool))
        .ai()
        .inputs(&[Input::Of(&[
            0,
            0x1f,
            0x20,
            0x27,
            0x2d,
            0x2e,
            0x7fff_ffff,
            0x8000_0000,
            0x8000_0020,
            0xffff_ffff,
        ])])
        .run()
        .assert_same();
}

#[test]
fn ai_assistance() {
    Diff::new(entry!(0x0047_ee30, ai_form::assistance(u32) -> u8))
        .ai_getter()
        .run()
        .assert_same();
}

#[test]
fn ai_responsibility() {
    Diff::new(entry!(0x0047_ef30, ai_form::responsibility(u32) -> u8))
        .ai_getter()
        .run()
        .assert_same();
}

#[test]
fn ai_mark_changed() {
    Diff::new(entry!(0x0047_f790, ai_form::mark_changed(u32, u32)))
        .ai()
        // `TESActorBase::AddChange` and `TESForm::AddChange` run in some cases: their in-place bodies.
        .ignore_calls(AB_IN_PLACE)
        .ignore_calls(ABD_IN_PLACE)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[8, 0xffff_ffff])])
        .setup(|e, case| {
            ai_world(e);
            answered!(e, 0x0084_a620);
            set_answer(e, 0x0084_a620, 1);
            let bgs = e.mem.alloc(0x40);
            e.mem.set_u32(BGS_SAVE_LOAD_GAME, bgs);
            let this = match case.word(0) {
                0 => 0,
                // The component's own address with its form at 0: no form to mark.
                1 => 0x90,
                // A form whose slot 0x48 is a stand-in.
                2 => ai_form(e, 1),
                // `TESActorBase::AddChange` in the slot, for a loaded and a created form, and
                // `TESForm::AddChange`.
                pick => {
                    let ai = ai_form(e, 1);
                    let owner = ai - 0x90;
                    let vtable = e.mem.alloc(0x50);
                    let (body, id) = match pick {
                        3 => (0x005f_1630, 0x0100_0042),
                        4 => (0x005f_1630, 0xff00_0042),
                        _ => (0x0048_4b60, 0x0100_0042),
                    };
                    e.mem.set_u32(vtable + 0x48, body);
                    e.mem.set_u32(owner, vtable);
                    e.mem.set_u32(owner + 0xc, id);
                    ai
                }
            };
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_set_assistance() {
    Diff::new(entry!(0x0047_ee50, ai_form::set_assistance(u32, u8)))
        .ai_setter(&[0, 0x7f, 0xff, 0x1_23])
        .run()
        .assert_same();
}

#[test]
fn ai_set_aggro_radius_flag() {
    Diff::new(entry!(0x0047_ee70, ai_form::set_aggro_radius_flag(u32, u8)))
        .ai_setter(&[0, 1, 0xff, 0x1_00])
        .run()
        .assert_same();
}

#[test]
fn ai_set_aggro_radius() {
    Diff::new(entry!(0x0047_ee90, ai_form::set_aggro_radius(u32, u32)))
        .ai_setter(WORDS)
        .run()
        .assert_same();
}

#[test]
fn ai_set_mood() {
    Diff::new(entry!(0x0047_ef80, ai_form::set_mood(u32, u8)))
        .ai_setter(&[0, 3, 7, 8, 9, 0xff, 0x1_07, 0x1_08])
        .run()
        .assert_same();
}

#[test]
fn ai_set_service_flags() {
    Diff::new(entry!(
        0x0047_efb0,
        ai_form::set_service_flags(u32, u32, u8)
    ))
    .ai()
    .inputs(&[Input::Of(FLAGS), Input::Of(&[0, 1, 0x100])])
    .setup(|e, case| {
        ai_world(e);
        vec![ai_form(e, 2), case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn ai_training_skill() {
    Diff::new(entry!(0x0047_f000, ai_form::training_skill(u32) -> u32))
        .ai_getter()
        .run()
        .assert_same();
}

#[test]
fn ai_set_training_skill() {
    Diff::new(entry!(0x0047_f020, ai_form::set_training_skill(u32, u32)))
        .ai_caller()
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[0, 0x1f, 0x20, 0x2a, 0x2d, 0x2e, 0x8000_0020, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            ai_world(e);
            vec![ai_form(e, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_set_training_level() {
    Diff::new(entry!(0x0047_f090, ai_form::set_training_level(u32, u8)))
        .ai_setter(&[0, 0x64, 0xff, 0x1_01])
        .run()
        .assert_same();
}

/// The copied settings' cases: copied before or not, and their floats (one set with a signalling
/// NaN, an infinity and a negative zero).
fn set_ai_settings(e: &mut Engine, copied: u32, odd: u32) {
    e.mem.set_u8(AI_SETTINGS_COPIED, copied as u8);
    let floats: [u32; 5] = if odd == 0 {
        [0x3fc0_0000, 0xc000_0000, 0x42c8_0000, 0x3e80_0000, 0]
    } else {
        [
            0x7f80_0001,
            0xff80_0000,
            0x8000_0000,
            0x7fc0_0002,
            0x0000_0001,
        ]
    };
    for ((setting, copy), bits) in AI_SETTINGS.into_iter().zip(floats) {
        e.mem.set_u32(setting + 4, bits);
        e.mem.set_u32(copy, 0x1111_1111);
    }
}

#[test]
fn ai_initialize_data_component() {
    Diff::new(entry!(0x0047_ed10, ai_form::initialize_data_component(u32)))
        .ai()
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            ai_world(e);
            set_ai_settings(e, case.word(0), case.word(1));
            vec![ai_form(e, 4)]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_construct() {
    Diff::new(entry!(0x0047_ec40, ai_form::construct(u32) -> u32))
        .ai()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            ai_world(e);
            set_ai_settings(e, case.word(0), case.word(1));
            vec![ai_form(e, 6)]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_destruct() {
    Diff::new(entry!(0x0047_ecb0, ai_form::destruct(u32)))
        .ai_getter()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ai_load_data() {
    Diff::new(entry!(0x0047_f0b0, ai_form::load_data(u32, u32)))
        .ai()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            ai_world(e);
            let this = ai_form(e, case.word(1));
            let record = if case.word(0) == 0 {
                0
            } else {
                // A record: its bytes made up, the confidence and mood in range or not.
                let record = data(e, 0x14);
                let low = case.word(0) == 1;
                e.mem.set_u8(record + 1, if low { 4 } else { 5 });
                e.mem.set_u8(record + 4, if low { 7 } else { 8 });
                record
            };
            vec![this, record]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_copy_ai_data() {
    Diff::new(entry!(0x0047_f1e0, ai_form::copy_ai_data(u32, u32)))
        .ai_caller()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            ai_world(e);
            let this = ai_form(e, 1);
            // Another component with its ranged fields in range or not, or this one itself.
            let other = match case.word(0) {
                2 => this,
                pick => {
                    let other = ai_form(e, 9);
                    set_ai_ranges(e, other, pick == 0);
                    other
                }
            };
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_copy_packages() {
    Diff::new(entry!(0x0047_f2d0, ai_form::copy_packages(u32, u32)))
        .ai()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            ai_world(e);
            vec![ai_form(e, case.word(0)), ai_form(e, 8)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ai_copy_component() {
    Diff::new(entry!(0x0047_f190, ai_form::copy_component(u32, u32)))
        .ai_caller()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            ai_world(e);
            let this = ai_form(e, 1);
            let other = ai_form(e, 0x22);
            set_ai_ranges(e, other, case.word(0) == 1);
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_AI_FORM, if case.word(0) == 0 { 0 } else { other })],
            );
            vec![this, other]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ai_add_package() {
    Diff::new(entry!(0x0047_f500, ai_form::add_package(u32, u32)))
        .ai_setter(WORDS)
        .run()
        .assert_same();
}

#[test]
fn ai_init_item() {
    Diff::new(entry!(0x0047_f4c0, ai_form::init_item(u32, u32)))
        .ai()
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            ai_world(e);
            e.mem.set_u8(AI_INIT_ITEM_SETTING + 4, case.word(0) as u8);
            let owner = if case.word(1) != 0 {
                form(e, 0x2a, 0, 0x0100_0abc)
            } else {
                0
            };
            vec![ai_form(e, 4), owner]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_current_package() {
    Diff::new(entry!(0x0047_f520, ai_form::current_package(u32) -> u32))
        .ai_reference()
        .setup(|e, case| {
            ai_world(e);
            set_calendar(e, case.word(1));
            vec![ai_reference(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_missed_packages() {
    Diff::new(entry!(
        0x0047_f590,
        ai_form::missed_packages(u32, u32, f32, f32)
    ))
    .ai_reference()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 0x77]),
        Input::Of(&[0x3fc0_0000, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0xc2c8_0000, 0xff80_0001, 0x7f80_0000]),
    ])
    .setup(|e, case| {
        ai_world(e);
        vec![
            ai_reference(e, case.word(0)),
            if case.word(1) != 0 {
                new_list(e, &[])
            } else {
                0
            },
            case.word(2),
            case.word(3),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn ai_copied_setting() {
    Diff::new(entry!(0x0047_eeb0, ai_form::copied_setting(u8) -> f32))
        .ai()
        .inputs(&[Input::Of(&[0, 1, 2, 4, 5, 0xff, 0x102])])
        .setup(|e, case| {
            ai_world(e);
            for (i, bits) in [0x3fc0_0000u32, 0xc120_0000, 0x7f80_0001, 0, 0x8000_0000]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(0x011c_52a8 + 4 * i as u32, bits);
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_has_service() {
    Diff::new(entry!(0x0047_efe0, ai_form::has_service(u32, u32) -> bool))
        .ai_setter(&[0, 1, 0x400, 0x8000_0000, 0xffff_ffff])
        .run()
        .assert_same();
}

/// The fields of the AI data the compare reads, by offset, and padding bytes it does not.
const AI_COMPARED: [u32; 21] = [
    4, 5, 6, 7, 8, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 9, 0xa, 0xb,
    0x18,
];

#[test]
fn ai_compare_component() {
    Diff::new(entry!(0x0047_f300, ai_form::compare_component(u32, u32) -> bool))
        .ai_caller()
        .inputs(&[
            Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
            ]),
            Input::Of(&[0, 1, 0x100]),
        ])
        .setup(|e, case| {
            ai_world(e);
            let this = ai_form(e, 0x31);
            let other = ai_form(e, 0x31);
            // The package lists: the same nodes, or each its own.
            if case.word(1) == 0 {
                for at in [0x18, 0x1c] {
                    let word = e.mem.u32(this + at);
                    e.mem.set_u32(other + at, word);
                }
            }
            // 0: not a TESAIForm; 1: the same data; then one byte of the data different.
            if let Some(offset) = case.word(0).checked_sub(2) {
                let at = other + AI_COMPARED[offset as usize];
                let byte = e.mem.u8(at);
                e.mem.set_u8(at, byte ^ 0x40);
            }
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_AI_FORM, if case.word(0) == 0 { 0 } else { other })],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_sells_buys_item() {
    Diff::new(entry!(0x0047_f600, ai_form::sells_buys_item(u32, u32) -> bool))
        .ai_caller()
        .inputs(&[
            Input::Of(&[
                0, 0x17, 0x18, 0x19, 0x1a, 0x1f, 0x28, 0x29, 0x2a, 0x2f, 0x32, 0x67, 0x68, 0xff,
            ]),
            Input::Of(&[9, 0xa, 0xb, 0xc, 0xd, 0xe]),
            Input::Of(&[0, 0xffff_ffff, 0x0000_0555, 0x0000_00aa]),
        ])
        .max_cases(400)
        .setup(|e, case| {
            ai_world(e);
            let this = ai_form(e, 2);
            e.mem.set_u32(this + 0xc, case.word(2));
            // A form big enough for the weapon component `GetEquipType` reads at +0x9c: its
            // equip type is the case's.
            let item = e.mem.alloc(0x140);
            e.mem.set_u32(item, VTABLE);
            e.mem.set_u8(item + 4, case.word(0) as u8);
            e.mem.set_u32(item + 0xc, 0x55);
            e.mem.set_u32(item + 0xa0, case.word(1));
            vec![this, item]
        })
        .run()
        .assert_same();
}

#[test]
fn ai_save_size() {
    Diff::new(entry!(0x0047_f7e0, ai_form::save_size(u32, u32) -> u16))
        .ai_setter(&[0, 8, 7, 0xffff_ffff, 0x8000_0008])
        .run()
        .assert_same();
}

#[test]
fn ai_save_game() {
    Diff::new(entry!(0x0047_f840, ai_form::save_game(u32, u32)))
        .ai_saves(2)
        .run()
        .assert_same();
}

#[test]
fn ai_load_game() {
    Diff::new(entry!(0x0047_f8c0, ai_form::load_game(u32, u32, u32)))
        .ai_saves(3)
        .run()
        .assert_same();
}

#[test]
fn ai_save_to_buffer() {
    Diff::new(entry!(0x0047_f940, ai_form::save_to_buffer(u32, u32)))
        .ai_buffer()
        .run()
        .assert_same();
}

#[test]
fn ai_load_from_buffer() {
    Diff::new(entry!(0x0047_f980, ai_form::load_from_buffer(u32, u32)))
        .ai_buffer()
        .run()
        .assert_same();
}

#[test]
fn animation_construct() {
    Diff::new(entry!(0x0047_f9c0, animation::construct(u32) -> u32))
        .ai()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            ai_world(e);
            vec![data(e, 0xc + case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_destruct() {
    Diff::new(entry!(0x0047_f9f0, animation::destruct(u32)))
        .names()
        .setup(|e, case| {
            ai_world(e);
            vec![animation(e, NAME_LISTS[case.word(0) as usize])]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn animation_clear_data_component() {
    Diff::new(entry!(0x0047_fa50, animation::clear_data_component(u32)))
        .names()
        .setup(|e, case| {
            ai_world(e);
            vec![animation(e, NAME_LISTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_load_names() {
    Diff::new(entry!(0x0047_faa0, animation::load_names(u32, u32, u32)))
        .names()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            ai_world(e);
            set_answer(e, STRING_COMPARE, case.word(1));
            let this = animation(e, NAME_LISTS[1]);
            // 0: no file; 1: no component; 2: another chunk; then a chunk of names, one with an
            // empty first name, one whose names repeat.
            let chunk: &[u8] = match case.word(0) {
                4 => b"\0walk.kf\0",
                5 => b"a.kf\0A.KF\0b.kf\0\0",
                _ => b"walk.kf\0Run.kf\0idle.kf\0\0",
            };
            for (i, b) in chunk.iter().enumerate() {
                e.mem.set_u8(AI_CHUNK + i as u32, *b);
            }
            e.mem.set_u32(AI_CHUNK_SIZE, chunk.len() as u32);
            let file = file(e, false);
            e.mem.set_u32(file + FILE_CHUNK_SIZE_AT, chunk.len() as u32);
            set_ai_answer(
                e,
                0x0047_26b0,
                if case.word(0) == 2 { 0x4d52_4f46 } else { KFFZ },
            );
            let component = if case.word(0) == 1 { 0 } else { this };
            let file = if case.word(0) == 0 { 0 } else { file };
            vec![this, component, file]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_copy_component() {
    Diff::new(entry!(0x0047_fb50, animation::copy_component(u32, u32)))
        .names()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0xffff_ffff]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            ai_world(e);
            set_answer(e, STRING_COMPARE, case.word(1));
            let this = animation(e, NAME_LISTS[2]);
            let other = animation(e, NAME_LISTS[case.word(0) as usize]);
            // 0: not a TESAnimation; 1: slot 4 holds `ClearDataComponent`; 2: a stand-in.
            let slot = if case.word(2) == 1 {
                0x0047_fa50
            } else {
                VT_FN + 4
            };
            e.mem.set_u32(ANIM_VTABLE + 4, slot);
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(
                    TYPE_TES_ANIMATION,
                    if case.word(2) == 0 { 0 } else { other },
                )],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_compare_component() {
    Diff::new(entry!(0x0047_fbd0, animation::compare_component(u32, u32) -> bool))
        .names()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 1, 0xffff_ffff]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, case| {
            ai_world(e);
            set_answer(e, STRING_COMPARE, case.word(1));
            let this = animation(e, NAME_LISTS[case.word(0) as usize]);
            // 5: not a TESAnimation; else another list.
            let pick = case.word(2).min(4);
            let other = animation(e, NAME_LISTS[pick as usize]);
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(
                    TYPE_TES_ANIMATION,
                    if case.word(2) == 5 { 0 } else { other },
                )],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_has_name() {
    Diff::new(entry!(0x0047_fcb0, animation::has_name(u32, u32) -> bool))
        .names()
        .setup(|e, case| {
            ai_world(e);
            set_answer(e, STRING_COMPARE, case.word(1));
            let this = animation(e, NAME_LISTS[case.word(0) as usize]);
            vec![this, c_string(e, b"WALK.kf")]
        })
        .run()
        .assert_same();
}

#[test]
fn animation_add_name() {
    Diff::new(entry!(0x0047_fd20, animation::add_name(u32, u32)))
        .names()
        .setup(|e, case| {
            ai_world(e);
            set_answer(e, STRING_COMPARE, case.word(1));
            let this = animation(e, NAME_LISTS[case.word(0) as usize]);
            vec![this, c_string(e, b"jump.kf")]
        })
        .run()
        .assert_same();
}

/// `copied_setting` (`0047eeb0`) quiets a signalling NaN, as its `FLD` does. Its Diff can't see
/// that: the harness widens every float result to an `f64`, which quiets it on its own. So the bits
/// the typed function answers are read here.
#[test]
fn ai_copied_setting_quiets_a_signalling_nan() {
    let mut e = Engine::new_untyped_for_test();
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_52a8 + 8, 0x7f80_0001);
    e.mem.set_u32(0x011c_52a8 + 4, 0x7fc1_2345);
    assert_eq!(ai_form::copied_setting(&mut e, 2).to_bits(), 0x7fc0_0001);
    assert_eq!(ai_form::copied_setting(&mut e, 1).to_bits(), 0x7fc1_2345);
}

/// The slot shortcut of `mark_changed` goes direct: with the slot holding `TESActorBase::AddChange`
/// for a created form or `TESForm::AddChange`, whose bodies make no typed call of their own, each
/// run's one direct call is the shortcut's (a vtable call reaches the same typed function by
/// address, not directly).
#[test]
fn ai_mark_changed_goes_direct() {
    let report = Diff::new(entry!(0x0047_f790, ai_form::mark_changed(u32, u32)))
        .ai()
        .ignore_calls(AB_IN_PLACE)
        .ignore_calls(ABD_IN_PLACE)
        .inputs(&[Input::Of(&[4, 5]), Input::Of(&[8, 0xffff_ffff])])
        .setup(|e, case| {
            ai_world(e);
            answered!(e, 0x0084_a620);
            set_answer(e, 0x0084_a620, 1);
            let bgs = e.mem.alloc(0x40);
            e.mem.set_u32(BGS_SAVE_LOAD_GAME, bgs);
            let ai = ai_form(e, 1);
            let owner = ai - 0x90;
            let vtable = e.mem.alloc(0x50);
            let (body, id) = if case.word(0) == 4 {
                (0x005f_1630, 0xff00_0042)
            } else {
                (0x0048_4b60, 0x0100_0042)
            };
            e.mem.set_u32(vtable + 0x48, body);
            e.mem.set_u32(owner, vtable);
            e.mem.set_u32(owner + 0xc, id);
            vec![ai, case.word(1)]
        })
        .run();
    report.assert_same();
    assert_direct_each_run(&report);
}

/// The slot shortcut of the animation's copy goes direct: slot 4 holding `ClearDataComponent` and
/// a source with no names, so the shortcut is each run's one direct call beside the cast's.
#[test]
fn animation_copy_component_goes_direct() {
    let report = Diff::new(entry!(0x0047_fb50, animation::copy_component(u32, u32)))
        .names()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            ai_world(e);
            let this = animation(e, NAME_LISTS[case.word(0) as usize]);
            let other = animation(e, NAME_LISTS[0]);
            e.mem.set_u32(ANIM_VTABLE + 4, 0x0047_fa50);
            give_casts(
                e,
                other,
                &[TYPE_BASE_FORM_COMPONENT],
                &[(TYPE_TES_ANIMATION, other)],
            );
            vec![this, other]
        })
        .run();
    report.assert_same();
    assert_direct_each_run_beside_casts(&report, 1);
}

/// Each direct run made exactly one direct call (the shortcut under test), and there were direct
/// runs (with debug assertions: the harness runs the direct branch only then).
fn assert_direct_each_run(report: &engine_core::typed::diff::Report) {
    assert_direct_each_run_beside_casts(report, 0);
}

/// The direct calls a cast that finds its type in a single-inheritance class makes:
/// `__RTDynamicCast`'s `FindCompleteObject`, `FindSITargetTypeInstance` and `PMDtoOffset` (the
/// C runtime's, so they go direct too).
const CAST_DIRECT_CALLS: usize = 3;

/// As [`assert_direct_each_run`], each direct run also making `casts` such casts.
fn assert_direct_each_run_beside_casts(report: &engine_core::typed::diff::Report, casts: usize) {
    if cfg!(debug_assertions) {
        assert!(report.direct_runs > 0, "no direct runs");
        assert_eq!(
            report.direct_calls,
            report.direct_runs * (1 + casts * CAST_DIRECT_CALLS),
            "the shortcut did not go direct on every run"
        );
    }
}

// ---- TESObject's unit: the debug-heap string (`debug_string`) and the object classes (`object`) ----

/// The unit's answer words (one per callee in [`OB_ANSWERED`]); what the JIP LN seam answers and
/// was given; the word the model loader's find puts in the model holder; the object a throw throws;
/// a vtable whose slot 0x14c holds `Clone3D` itself.
const OB_ANSWERS: u32 = 0x0320_0000;
const OB_SEAM: u32 = 0x0320_1f00;
const OB_SEAM_SEEN: u32 = 0x0320_1f04;
const OB_FIND: u32 = 0x0320_1f10;
const OB_THROWN: u32 = 0x0320_1f20;
const OB_CLONE_VTABLE: u32 = 0x0320_1800;
/// Where a test object keeps the scale (an `f64`) the scale getters answer for it.
const OB_SCALE_AT: u32 = 0x40;

/// The callees answered by a word of their own. `00693ef0`, which sets the reference's flag 0x10,
/// is a pathing native and runs as it is.
const OB_ANSWERED: [u32; 42] = [
    0x0064_df10, // the string's deallocate
    0x0047_26b0, // the file's current chunk type
    0x0051_0130, // the parent list's removal
    0x0048_95b0, // the form's model path
    0x0048_0e60, // the biped model's
    0x0057_15d0, // the reference's
    0x0045_a5e0, // the model loader's register
    0x0040_c110, // the model holder's destructor
    0x0040_6d00, // sprintf_s
    0x00a5_a040, // the node's preparation
    0x00a5_9c60, // and update (the scene family's: by address here)
    0x0060_3bb0, // the type 0x2a form's call
    0x0044_4ed0, // the reference's 3D test
    0x0050_d4a0, // the form's test
    0x004b_5bf0, // the deep copy test
    0x0045_bc00, // the node's child count test (multibound's: by address here)
    0x0043_b4a0, // the node's child (dispatch's: by address here)
    0x0043_b230, // an object's controllers (dispatch's: by address here)
    0x0065_3270, // NiDynamicCast (dispatch's: by address here)
    0x0047_a520, // the controller's test
    0x0062_c3c0, // the shared model's test
    0x0044_8a80, // the property name
    0x00a5_bdd0, // the extra data
    0x0044_8a40, // its test
    0x0048_b310, // the texture swap test
    0x0056_9410, // the emittance test
    0x0055_d520, // the reference's name
    0x004a_d050, // the clone process's constructor
    0x004a_d270, // and destructor
    0x0045_7ba0, // the helper's deep copy
    0x00aa_13e0, // the node's allocation
    0x00a5_ecb0, // its constructor
    0x00a5_d2c0, // the scene graph's clone
    0x0044_0490, // the clone's scale
    0x0043_abf0, // the model's constructor
    0x0092_c870, // its reference count (the cell references': by address here)
    0x0044_7010, // the model loader's add
    0x0044_31f0, // the model's release
    0x0045_0f90, // the clone's fix-ups
    0x0043_fa80,
    0x0044_0460,
    0x0096_11e0,
];

/// The bodies the unit's typed code does in place (see `object`'s and `debug_string`'s module
/// comments): left out of the translation's calls, with no double, as [`IN_PLACE`].
const OB_IN_PLACE: &[u32] = &[
    0x0040_1170, // the form type
    0x0040_1500, // the byte order
    0x0040_7a90, // the half swap
    0x0040_1680, // the file's swapped byte
    0x0068_15c0, // the empty constructor
    0x0065_de30, // the proxy's empty constructor
    0x008d_0600, // the empty forward target
    0x0040_6d90, // the float-to-int helper
    0x0082_5c00, // the string's length
    0x0065_f7f0, // the string allocator's max_size
];
/// The string's members the unit's typed code does in place (`_Eos`, `char_traits::assign`,
/// `_Myptr`, `max_size`, `_Inside`): left out of the translation's calls in every test of the unit
/// but each one's own.
const OB_STRING_OWN: &[u32] = &[
    0x0044_a880,
    0x0044_a8c0,
    0x0044_a970,
    0x0044_a9d0,
    0x0044_ab90,
];
/// The family's own members the unit's callers do in place: only in the callers' tests.
const OB_OWN_IN_PLACE: &[u32] = &[0x0044_a7b0, 0x0044_a7d0, 0x0050_e9c0];
/// The other families' functions the unit calls typed that doubles stand at here: their own tests
/// run them.
const OB_BY_ADDRESS: &[u32] = &[
    0x0056_7400,
    0x0043_b230,
    0x0043_b4a0,
    0x0065_3270,
    0x0045_bc00,
    0x0092_c870,
    0x00a5_9c60,
];

fn ob_answer_at(addr: u32) -> u32 {
    let index = OB_ANSWERED
        .iter()
        .position(|a| *a == addr)
        .expect("an answered callee");
    OB_ANSWERS + 4 * index as u32
}

fn ob_answer<const A: u32>(e: &mut Engine, _: &[u32]) -> Ret {
    ret(e.mem.u32(ob_answer_at(A)))
}

/// `00aa13e0` (native in `crt`) allocates through the allocator its reference `011f6080` names:
/// that allocator's allocate (vtable +4) answers `00aa13e0`'s word, so both sides run it.
const OB_ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
const OB_ALLOCATOR_ALLOCATE: u32 = 0x0ff0_0004;

fn ob_allocator(e: &mut Engine) {
    let holder = e.mem.alloc(4);
    let allocator = e.mem.alloc(4);
    let vtable = e.mem.alloc(0xc);
    e.map(OB_ALLOCATOR_REFERENCE, 4);
    e.mem.set_u32(OB_ALLOCATOR_REFERENCE, holder);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(allocator, vtable);
    e.mem.set_u32(vtable + 4, OB_ALLOCATOR_ALLOCATE);
    e.register(OB_ALLOCATOR_ALLOCATE, ob_answer::<0x00aa_13e0>);
}

fn set_ob_answer(e: &mut Engine, addr: u32, value: u32) {
    e.mem.set_u32(ob_answer_at(addr), value);
}

/// A scale getter's answer: the `f64` its object keeps at [`OB_SCALE_AT`].
fn ob_scale(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        eax: 0,
        edx: 0,
        st0: e.mem.f64(a[0] + OB_SCALE_AT),
    }
}

macro_rules! ob_answered {
    ($e:expr, $($addr:expr),* $(,)?) => {
        $( $e.register($addr, ob_answer::<{ $addr }>); )*
    };
}

/// The JIP LN seam's handler: notes the three words and answers [`OB_SEAM`].
fn ob_seam(e: &mut Engine, a: &[u32]) -> Option<u32> {
    let seen = a[0] ^ a[1].rotate_left(8) ^ a[2].rotate_left(16);
    e.mem.set_u32(OB_SEAM_SEEN, seen);
    Some(e.mem.u32(OB_SEAM))
}

/// The world of the unit's cases: the shared one, the unit's globals and read-only doubles, the
/// slots it calls, and its callees' doubles. The string allocator answers heap blocks, `copy_s` and
/// `move_s` do their work on the test's strings; `_Xran` and `_Xlen` throw; the model holder keeps
/// its word.
fn ob_world(e: &mut Engine) {
    world(e);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_7000,
        0x011c_6000,
        0x011c_9000,
        0x011c_a000,
        0x011f_8000,
        0x0120_3000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(OB_ANSWERS, 0x2000);
    e.mem.set_u32(0x0101_73f0, u32::MAX);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_2060, 0.0);
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    for slot in [0xc, 0x14c, 0x174, 0x17c, 0x180, 0x3d0] {
        e.mem.set_u32(VTABLE + slot, VT_FN + slot);
    }
    e.register(VT_FN + 0xc, slot_answer::<0xc>);
    e.register(VT_FN + 0x14c, slot_answer::<0x14c>);
    e.register(VT_FN + 0x174, slot_answer::<0x174>);
    e.register(VT_FN + 0x17c, slot_answer::<0x17c>);
    e.register(VT_FN + 0x180, slot_answer::<0x180>);
    e.register(VT_FN + 0x3d0, slot_answer::<0x3d0>);
    for slot in (0..0x400).step_by(4) {
        let word = e.mem.u32(VTABLE + slot);
        e.mem.set_u32(OB_CLONE_VTABLE + slot, word);
    }
    e.mem.set_u32(OB_CLONE_VTABLE + 0x14c, 0x0050_ee50);
    ob_answered!(
        e,
        0x0064_df10,
        0x0047_26b0,
        0x0051_0130,
        0x0048_95b0,
        0x0048_0e60,
        0x0057_15d0,
        0x0045_a5e0,
        0x0040_c110,
        0x0040_6d00,
        0x00a5_a040,
        0x00a5_9c60,
        0x0060_3bb0,
        0x0044_4ed0,
        0x0050_d4a0,
        0x004b_5bf0,
        0x0045_bc00,
        0x0043_b4a0,
        0x0043_b230,
        0x0065_3270,
        0x0047_a520,
        0x0062_c3c0,
        0x0044_8a80,
        0x00a5_bdd0,
        0x0044_8a40,
        0x0048_b310,
        0x0056_9410,
        0x0055_d520,
        0x004a_d050,
        0x004a_d270,
        0x0045_7ba0,
        0x00a5_ecb0,
        0x00a5_d2c0,
        0x0044_0490,
        0x0043_abf0,
        0x0092_c870,
        0x0044_7010,
        0x0044_31f0,
        0x0045_0f90,
        0x0043_fa80,
        0x0044_0460,
        0x0096_11e0,
    );
    ob_allocator(e);
    e.register(0x0056_7400, ob_scale);
    e.register(0x009c_dae0, ob_scale);
    // The string allocator's `allocate(count)`: a heap block (at most 0x100 bytes: a count near
    // 4 GB gets a small one, which the cases never fill).
    e.register(0x0065_f7a0, |e, a| ret(e.mem.alloc(a[1].clamp(1, 0x100))));
    // `_Xlen` throws as `_Xran` does.
    e.register(0x00ec_30b0, |e, _| {
        engine_core::cxx_exception::throw(e, OB_THROWN, 0x0117_327c)
    });
    // `copy_s(dest, room, src, count)` and `move_s(string, dest, room, src, count)`.
    e.register(0x0044_ccd0, |e, a| {
        copy_bytes(e, a[0], a[2], a[3].min(a[1]));
        ret(a[0])
    });
    e.register(0x0044_d580, |e, a| {
        let n = a[4].min(a[2]);
        let bytes: Vec<u8> = (0..n).map(|i| e.mem.u8(a[3] + i)).collect();
        for (i, b) in bytes.into_iter().enumerate() {
            e.mem.set_u8(a[1] + i as u32, b);
        }
        ret(a[1])
    });
    e.register(0x00ec_30e8, |e, _| {
        engine_core::cxx_exception::throw(e, OB_THROWN, 0x0117_327c)
    });
    // The model holder: its constructor and set keep the word; the loader's find puts
    // [`OB_FIND`] in it and answers whether that is not 0.
    e.register(0x0063_3c90, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0044_aed0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(a[0])
    });
    e.register(0x0044_72a0, |e, a| {
        let found = e.mem.u32(OB_FIND);
        if found != 0 {
            e.mem.set_u32(a[2], found);
        }
        ret(u32::from(found != 0))
    });
}

/// A test object with a vtable, its scale 1.0.
fn ob_object(e: &mut Engine, vtable: u32) -> u32 {
    let o = e.mem.alloc(0x50);
    e.mem.set_u32(o, vtable);
    e.mem.set_f64(o + OB_SCALE_AT, 1.0);
    o
}

/// `size` bytes as the stack leaves them before a constructor runs.
fn ob_garbage(e: &mut Engine, size: u32) -> u32 {
    let o = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(o + i, 0xcd);
    }
    o
}

/// The strings the cases pick: empty, short, the longest the buffer holds, and one on the heap.
const OB_TEXTS: [&[u8]; 4] = [
    b"",
    b"abc",
    b"fifteen bytes!!",
    b"a text of thirty-one characters",
];

/// A debug-heap string holding `text`: in its buffer up to 15 characters, else on the heap.
fn ob_string(e: &mut Engine, text: &[u8]) -> u32 {
    let s = e.mem.alloc(0x1c);
    e.mem.set_u32(s, 0x5151_5151);
    let n = text.len() as u32;
    let (reserve, chars) = if n < 0x10 {
        (0xf, s + 4)
    } else {
        let reserve = n | 0xf;
        let block = e.mem.alloc(reserve + 1);
        e.mem.set_u32(s + 4, block);
        (reserve, block)
    };
    for (i, b) in text.iter().enumerate() {
        e.mem.set_u8(chars + i as u32, *b);
    }
    e.mem.set_u8(chars + n, 0);
    e.mem.set_u32(s + 0x14, n);
    e.mem.set_u32(s + 0x18, reserve);
    s
}

/// The characters of a test string.
fn ob_chars(e: &Engine, s: u32) -> u32 {
    if e.mem.u32(s + 0x18) >= 0x10 {
        e.mem.u32(s + 4)
    } else {
        s + 4
    }
}

/// A form to destroy: the shared world's dying form, without the shared world again.
fn ob_dying(e: &mut Engine, flags: u32, count: u32, save_games: bool) -> u32 {
    let f = form(e, 0x20, flags, 0x0100_0abc);
    registries(e, true, 2, true, save_games, f);
    e.mem.set_u32(FORM_COUNT, count);
    f
}

/// A form to construct over: `TESForm`'s constructor with its table packed and no handler.
fn ob_fresh(e: &mut Engine) -> u32 {
    e.mem.set_u8(0x011c_54b8, 1);
    ob_garbage(e, 0x40)
}

/// The unit's cases: the forms family's, the pathing family (its point maths), the unit's in-place
/// bodies, and the other families' typed callees that doubles stand at.
fn ob_cases(d: Diff) -> Diff {
    ob_cases_but(d, 0)
}

/// [`ob_cases`] for the test of `own`, one of [`OB_STRING_OWN`]: the others stay left out.
fn ob_cases_but(d: Diff, own: u32) -> Diff {
    let others: Vec<u32> = OB_STRING_OWN
        .iter()
        .copied()
        .filter(|a| *a != own)
        .collect();
    d.forms()
        .family_with_doubles(&PATHING)
        .ignore_calls(OB_IN_PLACE)
        .ignore_calls(&others)
        .goes_by_address(OB_BY_ADDRESS)
}

trait ObCases {
    fn ob(self) -> Diff;
    fn ob_own(self, own: u32) -> Diff;
    fn ob_caller(self) -> Diff;
    fn ob_root(self) -> Diff;
}

impl ObCases for Diff {
    fn ob(self) -> Diff {
        ob_cases(self)
    }
    fn ob_own(self, own: u32) -> Diff {
        ob_cases_but(self, own)
    }
    fn ob_caller(self) -> Diff {
        ob_cases(self).ignore_calls(OB_OWN_IN_PLACE)
    }
    /// The square root's chain: the translation of `004019b0` calls `004019d0` plainly, and the
    /// pathing family's root does the C runtime's `sqrt` (`00ec6054`) in place.
    fn ob_root(self) -> Diff {
        ob_cases(self)
            .translation_calls_plainly(&[0x0040_19d0])
            .ignore_calls(&[0x00ec_6054])
    }
}

const OB_PICK: &[u32] = &[0, 1, 2, 3];

#[test]
fn ob_string_construct_from_text() {
    Diff::new(entry!(0x0044_a4c0, debug_string::construct_from_text(u32, u32) -> u32))
        .ob_caller()
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_garbage(e, 0x1c);
            vec![this, c_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_copy_construct() {
    Diff::new(entry!(0x0044_a500, debug_string::copy_construct(u32, u32) -> u32))
        .ob_caller()
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_garbage(e, 0x1c);
            vec![this, ob_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_destruct() {
    Diff::new(entry!(0x0044_a540, debug_string::destruct(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_c_str() {
    Diff::new(entry!(0x0044_a560, debug_string::c_str(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

/// The length of the right string a case picks: itself (0) or `OB_TEXTS[n - 1]`.
fn ob_right_length(this: u32, right: u32) -> u32 {
    let pick = if right == 0 { this } else { right - 1 };
    OB_TEXTS[pick as usize].len() as u32
}

#[test]
fn ob_string_assign_range() {
    Diff::new(entry!(0x0044_a580, debug_string::assign_range(u32, u32, u32, u32) -> u32))
        .ob()
        .inputs(&[
            Input::Of(OB_PICK),
            // The right string: this one, or another.
            Input::Of(&[0, 1, 2, 3, 4]),
            Input::Of(&[0, 2, 3, 15, 31, 40]),
            Input::Of(&[0, 1, 3, 0xffff_ffff]),
        ])
        .expect_stops(|case| case.word(2) > ob_right_length(case.word(0), case.word(1)))
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            let right = match case.word(1) {
                0 => this,
                n => ob_string(e, OB_TEXTS[n as usize - 1]),
            };
            vec![this, right, case.word(2), case.word(3)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_assign_text() {
    Diff::new(entry!(0x0044_a640, debug_string::assign_text(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_PICK), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            let text = match case.word(1) {
                // Text inside the string itself: its start and one past it.
                4 => ob_chars(e, this),
                5 => ob_chars(e, this) + 1,
                n => c_string(e, OB_TEXTS[n as usize]),
            };
            vec![this, text]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_text_length() {
    Diff::new(entry!(0x0044_a670, debug_string::text_length(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            vec![c_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_erase() {
    Diff::new(entry!(0x0044_a690, debug_string::erase(u32, u32, u32) -> u32))
        .ob()
        .inputs(&[
            Input::Of(OB_PICK),
            Input::Of(&[0, 1, 3, 14, 31, 32]),
            Input::Of(&[0, 1, 2, 20, 0xffff_ffff]),
        ])
        .expect_stops(|case| case.word(1) > OB_TEXTS[case.word(0) as usize].len() as u32)
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_tidy() {
    Diff::new(entry!(0x0044_a730, debug_string::tidy(u32, bool, u32) -> u32))
        .ob()
        .inputs(&[
            Input::Of(OB_PICK),
            Input::Of(&[0, 1, 0x100]),
            Input::Of(&[0, 1, 2, 3, 15, 16]),
        ])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_construct_proxy() {
    Diff::new(entry!(0x0044_a7b0, debug_string::construct_proxy(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_garbage(e, 0x1c), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_construct_proxy_from() {
    Diff::new(entry!(0x0044_a7d0, debug_string::construct_proxy_from(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_garbage(e, 0x1c), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_assign_chars() {
    Diff::new(entry!(0x0044_a7f0, debug_string::assign_chars(u32, u32, u32) -> u32))
        .ob()
        .inputs(&[
            Input::Of(OB_PICK),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0, 1, 2, 5, 20]),
        ])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            let text = match case.word(1) {
                0 => c_string(e, b"outside"),
                1 => 0,
                2 => ob_chars(e, this),
                _ => ob_chars(e, this) + 1,
            };
            // A null text with characters to copy is a crash in the exe too.
            let count = if text == 0 { 0 } else { case.word(2) };
            vec![this, text, count]
        })
        .run()
        .assert_same();
}

/// A bound object of the test vtable: its box's points from `seed`.
fn ob_bound(e: &mut Engine, seed: u32) -> u32 {
    let o = ob_object(e, VTABLE);
    for i in 0..6u32 {
        let value = seed.wrapping_mul(0x9e37_79b9).rotate_left(i * 5) as u16;
        e.mem.set_u16(o + 0x24 + 2 * i, value);
    }
    o
}

const OB_SEEDS: &[u32] = &[0, 1, 2, 0x7fff, 0xdead_beef];

#[test]
fn ob_bound_object_construct() {
    Diff::new(entry!(0x0050_e820, object::bound_object_construct(u32) -> u32))
        .ob_caller()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            ob_world(e);
            // The default point's guard: not yet made, made (with a point of its own), other bits.
            e.mem.set_u32(0x011c_912c, case.word(0));
            e.mem.set_u32(0x011c_9124, 0x1234_5678);
            e.mem.set_u16(0x011c_9128, 0x9abc);
            vec![ob_fresh(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_copy_point() {
    Diff::new(entry!(0x0050_e8b0, object::copy_box_point(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            ob_world(e);
            let o = ob_bound(e, case.word(0));
            // Apart, overlapping one way, and the other.
            match case.word(1) {
                0 => vec![o + 0x24, o + 0x2a],
                1 => vec![o + 0x26, o + 0x24],
                _ => vec![o + 0x24, o + 0x26],
            }
        })
        .run()
        .assert_same();
}

#[test]
fn ob_default_bound() {
    Diff::new(entry!(0x0050_e8f0, object::default_bound() -> u32))
        .ob()
        .inputs(&[Input::Of(&[0, 1, 2, 0xffff_fffe, 0xffff_ffff])])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x011c_912c, case.word(0));
            e.mem.set_u32(0x011c_9124, 0x1111_2222);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_set_point() {
    Diff::new(entry!(0x0050_e960, object::set_point(u32, u32, u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Word, Input::Of(&[0, 0x8000, 0x1_7fff]), Input::Word])
        .setup(|e, case| {
            ob_world(e);
            let o = ob_garbage(e, 8);
            vec![o, case.word(0), case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_object_deleting_destructor() {
    Diff::new(entry!(0x0050_e990, object::bound_object_deleting_destructor(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(TEMPORARY), Input::Flag, Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            let f = ob_dying(e, case.word(0), 1, true);
            if case.word(2) != 0 {
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(f + 0x18, list);
            }
            vec![f, case.word(1)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ob_bound_data_construct() {
    Diff::new(entry!(0x0050_e9c0, object::bound_data_construct(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0)) + 0x24]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_object_destruct() {
    Diff::new(entry!(0x0050_e9f0, object::bound_object_destruct(u32)))
        .ob()
        .inputs(&[Input::Of(TEMPORARY), Input::Of(&[1, 2]), Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            let f = ob_dying(e, case.word(0), case.word(1), true);
            if case.word(2) != 0 {
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(f + 0x18, list);
            }
            vec![f]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// An object with two `NiPoint3`s at +0xc and +0x18 (ordinary floats from `seed`).
fn ob_points(e: &mut Engine, seed: u32) -> u32 {
    let o = e.mem.alloc(0x30);
    let floats = [1.5f32, -2.25, 0.1, 3.0e30, -0.0, 7.0, 1.0e-40, -5.5];
    for i in 0..6u32 {
        let pick = (seed.wrapping_add(i * 3) % floats.len() as u32) as usize;
        e.mem.set_u32(o + 0xc + 4 * i, floats[pick].to_bits());
    }
    o
}

#[test]
fn ob_points_difference() {
    Diff::new(entry!(0x0050_ea10, object::points_difference(u32, u32)))
        .ob()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            ob_world(e);
            let o = ob_points(e, case.word(0));
            vec![o, e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_points_sum() {
    Diff::new(entry!(0x0050_ea50, object::points_sum(u32, u32)))
        .ob()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, case| {
            ob_world(e);
            let o = ob_points(e, case.word(0));
            vec![o, e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_word_012031e4() {
    Diff::new(entry!(0x0050_ea90, object::bound_extra_data_name() -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x0120_31e4, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_copy_bound() {
    Diff::new(entry!(0x0050_eaa0, object::copy_bound(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_bound(e, 3);
            vec![this, ob_bound(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_min_as_floats() {
    Diff::new(entry!(0x0050_ead0, object::bound_min_as_floats(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_bound(e, case.word(0));
            vec![this, e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_point_x() {
    Diff::new(entry!(0x0050_eb30, object::point_x(u32) -> f32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0)) + 0x24]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_point_y() {
    Diff::new(entry!(0x0050_eb50, object::point_y(u32) -> f32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0)) + 0x24]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_point_z() {
    Diff::new(entry!(0x0050_eb70, object::point_z(u32) -> f32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0)) + 0x2a]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_max_as_floats() {
    Diff::new(entry!(0x0050_eb90, object::bound_max_as_floats(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_bound(e, case.word(0));
            vec![this, e.mem.alloc(0xc)]
        })
        .run()
        .assert_same();
}

/// A box from a case's three words: each the minimum's and maximum's component pair, as halves.
fn ob_box(e: &mut Engine, words: [u32; 3]) -> u32 {
    let o = ob_object(e, VTABLE);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u16(o + 0x24 + 2 * i as u32, *w as u16);
        e.mem.set_u16(o + 0x2a + 2 * i as u32, (*w >> 16) as u16);
    }
    o
}

/// Component pairs: equal, small, opposite extremes (a 16-bit overflow), mixed signs, a large one.
const OB_PAIRS: &[u32] = &[
    0,
    0x0003_0007,
    0x8000_7fff,
    0x7fff_8000,
    0xfff0_0010,
    0x1234_edcb,
    0x0000_6000,
];
/// Points whose sum of squares stays in the signed 32-bit range: past it the square root takes the
/// C runtime's domain error, whose `errno` the pathing family's root leaves out (its module says
/// so). The components are the pairs' low halves.
const OB_COMPONENTS: &[u32] = &[0, 0x0003_0007, 0xfff0_0010, 0x1234_edcb, 0x0000_6000];

#[test]
fn ob_bound_size() {
    Diff::new(entry!(0x0050_ebf0, object::bound_size(u32) -> f32))
        .ob_root()
        .inputs(&[
            Input::Of(OB_PAIRS),
            Input::Of(OB_PAIRS),
            Input::Of(OB_PAIRS),
        ])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_box(e, [case.word(0), case.word(1), case.word(2)])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_point_difference() {
    Diff::new(entry!(0x0050_ec30, object::point_difference(u32, u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(OB_PAIRS), Input::Of(OB_PAIRS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            ob_world(e);
            let o = ob_box(e, [case.word(0), case.word(1), 0x8000_7fff]);
            // The result apart from the points, or over the minimum.
            let result = if case.word(2) == 0 {
                ob_garbage(e, 8)
            } else {
                o + 0x24
            };
            vec![o + 0x24, result, o + 0x2a]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_point_length() {
    Diff::new(entry!(0x0050_ec80, object::point_length(u32) -> f64))
        .ob_root()
        .inputs(&[
            Input::Of(OB_COMPONENTS),
            Input::Of(OB_COMPONENTS),
            Input::Of(OB_COMPONENTS),
        ])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_box(e, [case.word(0), case.word(1), case.word(2)]) + 0x24]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_save_bound() {
    Diff::new(entry!(0x0050_ece0, object::save_bound(u32)))
        .ob()
        .inputs(&[Input::Of(&[0, 1, 0x80]), Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            vec![ob_bound(e, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_swap_bound() {
    Diff::new(entry!(0x0050_ed30, object::swap_bound(u32)))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0)) + 0x24]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_load_bound() {
    Diff::new(entry!(0x0050_edd0, object::load_bound(u32, u32)))
        .ob()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x444e_424f, 0x444e_4250, 0]),
            Input::Of(&[0, 1, 0x80]),
        ])
        .setup(|e, case| {
            ob_world(e);
            set_ob_answer(e, 0x0047_26b0, case.word(1));
            let file = if case.word(0) != 0 {
                let f = file(e, true);
                e.mem.set_u8(f + FILE_SWAPPED_AT, case.word(2) as u8);
                f
            } else {
                0
            };
            vec![ob_bound(e, 5), file]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_clone_3d_unflagged() {
    Diff::new(entry!(0x0050_ee20, object::clone_3d_unflagged(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Flag, Input::Flag, Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            ob_world(e);
            // The slot: a stand-in (its answer the case's), or `Clone3D` with no model.
            let vtable = if case.word(0) != 0 {
                OB_CLONE_VTABLE
            } else {
                VTABLE
            };
            e.mem.set_u32(SLOT_ANSWERS + 0x14c, case.word(2));
            e.mem.set_u32(SLOT_ANSWERS + 0x174, 0);
            let reference = if case.word(1) != 0 {
                ob_object(e, VTABLE)
            } else {
                0
            };
            vec![ob_object(e, vtable), reference]
        })
        .run()
        .assert_same();
}

/// The slot shortcut of `0050ee20` goes direct: with `Clone3D` in the slot and no model it makes
/// no typed call of its own, so the shortcut is each run's one direct call.
#[test]
fn ob_clone_3d_unflagged_goes_direct() {
    let report = Diff::new(entry!(0x0050_ee20, object::clone_3d_unflagged(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x174, 0);
            let reference = if case.word(0) != 0 {
                ob_object(e, VTABLE)
            } else {
                0
            };
            vec![ob_object(e, OB_CLONE_VTABLE), reference]
        })
        .run();
    report.assert_same();
    assert_direct_each_run(&report);
}

/// The scales a `Clone3D` case picks: the reference's and the model's.
const OB_SCALES: [(f64, f64); 5] = [(1.0, 1.0), (2.0, 1.0), (0.0, 1.0), (2.0, 2.0), (1.5, 3.0)];

#[test]
fn ob_clone_3d() {
    Diff::new(entry!(0x0050_ee50, object::bound_object_clone_3d(u32, u32, u8) -> u32))
        .ob()
        .inputs(&[
            // The form is one of the two special forms.
            Input::Flag,
            // A reference.
            Input::Flag,
            // The reference's 3D test fails; passes with an owner of type 0x1e; of type 0x20.
            Input::Of(&[0, 1, 2]),
            // No model; a model held once (its word at +4 is 1); one held twice.
            Input::Of(&[0, 1, 2]),
            // The deep copy flag.
            Input::Flag,
            // JIP LN: off; on, its seam answering 0; answering 1.
            Input::Of(&[0, 1, 2]),
            // The form type.
            Input::Of(&[0x15, 0x2b, 0x1c, 0x23, 0x28, 0x29, 0x2a, 0x33, 0x51, 0x20]),
            // The checks' answers, a bit each; the last three words make the emittance alone refuse,
            // the 0x1c path's cast find its controllers with the last test answering 0, and the cast
            // fail after the controllers are found.
            Input::Of(&[
                0,
                0xffff_ffff,
                0x5555_5555,
                0xaaaa_aaaa,
                0x3c3c_3c3c,
                0x0f0f_0f0f,
                0x0000_0080,
                0x0000_0604,
                0x0000_0204,
            ]),
            // The scales.
            Input::Of(&[0, 1, 2, 3, 4]),
            // The helper's copy: one whose node is there, one without, none.
            Input::Of(&[0, 1, 2]),
            // The model loader: no model; one of the reference's scale; of another.
            Input::Of(&[0, 1, 2]),
            // The loader's add.
            Input::Flag,
        ])
        .max_cases(2048)
        .setup(|e, case| {
            ob_world(e);
            let this = ob_object(e, VTABLE);
            e.mem.set_u8(this + 4, case.word(6) as u8);
            if case.word(0) != 0 {
                e.mem.set_u32(0x011c_a250, this);
            }
            let (reference_scale, model_scale) = OB_SCALES[case.word(8) as usize];
            let reference = if case.word(1) != 0 {
                let r = ob_object(e, VTABLE);
                e.mem.set_f64(r + OB_SCALE_AT, reference_scale);
                let owner = ob_object(e, VTABLE);
                e.mem
                    .set_u8(owner + 4, if case.word(2) == 2 { 0x20 } else { 0x1e });
                e.mem.set_u32(r + 0x20, owner);
                r
            } else {
                0
            };
            set_ob_answer(e, 0x0044_4ed0, u32::from(case.word(2) != 0));
            let source = match case.word(3) {
                0 => 0,
                held => {
                    let m = ob_object(e, VTABLE);
                    e.mem.set_u32(m + 4, held);
                    e.mem.set_f64(m + OB_SCALE_AT, model_scale);
                    m
                }
            };
            e.mem.set_u32(SLOT_ANSWERS + 0x174, source);
            if case.word(5) != 0 {
                e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
                e.mem.set_u32(OB_SEAM, case.word(5) - 1);
                e.on_site_for_test(0x0050_ef46, ob_seam);
            }
            let bits = case.word(7);
            let bit = |i: u32| (bits >> i) & 1;
            for (i, callee) in [
                0x0050_d4a0,
                0x004b_5bf0,
                0x0045_bc00,
                0x0047_a520,
                0x0062_c3c0,
                0x0044_8a40,
                0x0048_b310,
                0x0056_9410,
                0x0096_11e0,
            ]
            .into_iter()
            .enumerate()
            {
                set_ob_answer(e, callee, bit(i as u32));
            }
            let child = ob_object(e, VTABLE);
            set_ob_answer(e, 0x0043_b4a0, child);
            // The controllers (and, for the loader's model, the model found): an object of the
            // case's scale, or none.
            let found = ob_object(e, VTABLE);
            e.mem.set_f64(
                found + OB_SCALE_AT,
                if case.word(10) == 1 {
                    reference_scale
                } else {
                    7.0
                },
            );
            set_ob_answer(e, 0x0043_b230, if bit(9) != 0 { found } else { 0 });
            set_ob_answer(e, 0x0065_3270, bit(10) * child);
            set_ob_answer(e, 0x00a5_bdd0, bit(11) * child);
            set_ob_answer(e, 0x0044_8a80, 0x0101_4444);
            // The helper's copy and the nodes.
            let node = ob_object(e, VTABLE);
            e.mem
                .set_u32(SLOT_ANSWERS + 0xc, if case.word(9) == 1 { 0 } else { node });
            let copy = if case.word(9) == 2 {
                0
            } else {
                ob_object(e, VTABLE)
            };
            set_ob_answer(e, 0x0045_7ba0, copy);
            let block = e.mem.alloc(0xac);
            set_ob_answer(e, 0x00aa_13e0, block);
            let built = ob_object(e, VTABLE);
            set_ob_answer(e, 0x00a5_ecb0, built);
            let clone = ob_object(e, VTABLE);
            set_ob_answer(e, 0x00a5_d2c0, clone);
            e.mem.set_u32(SLOT_ANSWERS + 0x14c, 0x0bad_c10e);
            // The model loader's find and add, the model's constructor and the names.
            let held = ob_object(e, VTABLE);
            e.mem
                .set_u32(OB_FIND, if case.word(10) != 0 { held } else { 0 });
            set_ob_answer(e, 0x0044_7010, case.word(11));
            let created = ob_object(e, VTABLE);
            set_ob_answer(e, 0x0043_abf0, created);
            set_ob_answer(e, 0x0055_d520, 0x0101_5555);
            let path = c_string(e, b"meshes\\box.nif");
            set_ob_answer(e, 0x0048_95b0, path);
            vec![this, reference, case.word(4)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_clear_parent_list() {
    Diff::new(entry!(0x0050_f5a0, object::clear_parent_list(u32)))
        .ob()
        .inputs(&[Input::Of(OB_SEEDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_word_011c6218() {
    Diff::new(entry!(0x0050_f5c0, object::clone_controller_word() -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x011c_6218, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_model_path_slot() {
    Diff::new(entry!(0x0050_f5d0, object::model_path_slot(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS), Input::Of(&[0, 0x0101_2345])])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(SLOT_ANSWERS + 0x17c, case.word(0));
            set_ob_answer(e, 0x0048_95b0, case.word(1));
            vec![ob_object(e, VTABLE)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_register_model() {
    Diff::new(entry!(0x0050_f600, object::register_model(u32, u32) -> bool))
        .ob()
        .inputs(&[Input::Of(WORDS), Input::Of(&[0, 0x0101_2345])])
        .setup(|e, case| {
            ob_world(e);
            let node = ob_object(e, VTABLE);
            e.mem.set_u32(SLOT_ANSWERS + 0x174, node);
            set_ob_answer(e, 0x0048_95b0, case.word(1));
            e.mem.set_u32(0x011c_3b3c, 0x0123_4567);
            vec![ob_object(e, VTABLE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_cast_and_call() {
    Diff::new(entry!(0x0050_f670, object::cast_and_call(u32, u32, u32, u8, u32, u32) -> bool))
        .ob()
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 0x1ff]),
            Input::Of(&[0, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            ob_world(e);
            let object = ob_object(e, VTABLE);
            give_casts(
                e,
                object,
                &[TYPE_TES_OBJECT_REFR],
                &[(TYPE_ACTOR, if case.word(0) != 0 { object } else { 0 })],
            );

            let target = if case.word(1) != 0 {
                ob_object(e, VTABLE)
            } else {
                0
            };
            vec![
                0x0bad_0001,
                target,
                object,
                case.word(2),
                0x0bad_0002,
                case.word(3),
            ]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_word_011f81dc() {
    Diff::new(entry!(0x0050_f6e0, object::file_finder() -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x011f_81dc, case.word(0));
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_anim_object_construct() {
    Diff::new(entry!(0x0050_f6f0, object::bound_anim_object_construct(u32) -> u32))
        .ob_caller()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x011c_912c, case.word(0));
            vec![ob_fresh(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_anim_object_deleting_destructor() {
    Diff::new(entry!(
        0x0050_f710,
        object::bound_anim_object_deleting_destructor(u32, u32) -> u32
    ))
    .ob()
    .inputs(&[Input::Of(TEMPORARY), Input::Flag, Input::Flag])
    .setup(|e, case| {
        ob_world(e);
        let f = ob_dying(e, case.word(0), 1, true);
        if case.word(2) != 0 {
            let list = e.mem.alloc(0x10);
            e.mem.set_u32(f + 0x18, list);
        }
        vec![f, case.word(1)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn ob_bound_anim_object_destruct() {
    Diff::new(entry!(0x0050_f740, object::bound_anim_object_destruct(u32)))
        .ob()
        .inputs(&[Input::Of(TEMPORARY), Input::Of(&[1, 2])])
        .setup(|e, case| {
            vec![{
                ob_world(e);
                ob_dying(e, case.word(0), case.word(1), false)
            }]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ob_register_model_again() {
    Diff::new(entry!(0x0050_f760, object::register_model_again(u32, u32) -> bool))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            let node = ob_object(e, VTABLE);
            e.mem.set_u32(SLOT_ANSWERS + 0x174, node);
            set_ob_answer(e, 0x0048_95b0, 0x0101_2345);
            vec![ob_object(e, VTABLE), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_forward_to_empty() {
    Diff::new(entry!(0x0050_f780, object::forward_to_empty(u32, u32, u8)))
        .ob()
        .inputs(&[Input::Of(WORDS), Input::Of(&[0, 1, 0x1ff])])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_object(e, VTABLE), case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_tree_object_construct() {
    Diff::new(entry!(0x0050_f7a0, object::bound_tree_object_construct(u32) -> u32))
        .ob_caller()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(0x011c_912c, case.word(0));
            vec![ob_fresh(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_bound_tree_object_deleting_destructor() {
    Diff::new(entry!(
        0x0050_f7c0,
        object::bound_tree_object_deleting_destructor(u32, u32) -> u32
    ))
    .ob()
    .inputs(&[Input::Of(TEMPORARY), Input::Flag, Input::Flag])
    .setup(|e, case| {
        ob_world(e);
        let f = ob_dying(e, case.word(0), 2, true);
        if case.word(2) != 0 {
            let list = e.mem.alloc(0x10);
            e.mem.set_u32(f + 0x18, list);
        }
        vec![f, case.word(1)]
    })
    .goes_by_address(NATIVES_BY_ADDRESS)
    .run()
    .assert_same();
}

#[test]
fn ob_bound_tree_object_destruct() {
    Diff::new(entry!(0x0050_f7f0, object::bound_tree_object_destruct(u32)))
        .ob()
        .inputs(&[Input::Of(TEMPORARY), Input::Of(&[1, 2])])
        .setup(|e, case| {
            vec![{
                ob_world(e);
                ob_dying(e, case.word(0), case.word(1), true)
            }]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ob_object_construct() {
    Diff::new(entry!(0x0050_f8c0, object::object_construct(u32) -> u32))
        .ob()
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            ob_world(e);
            e.mem.set_u32(FORM_COUNT, case.word(0));
            vec![ob_fresh(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_object_deleting_destructor() {
    Diff::new(entry!(0x0050_f900, object::object_deleting_destructor(u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(TEMPORARY), Input::Flag, Input::Flag])
        .setup(|e, case| {
            ob_world(e);
            let f = ob_dying(e, case.word(0), 1, false);
            if case.word(2) != 0 {
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(f + 0x18, list);
            }
            vec![f, case.word(1)]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ob_object_destruct() {
    Diff::new(entry!(0x0050_f930, object::object_destruct(u32)))
        .ob()
        .inputs(&[
            Input::Of(TEMPORARY),
            Input::Of(&[1, 2]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            ob_world(e);
            let f = ob_dying(e, case.word(0), case.word(1), case.word(3) != 0);
            if case.word(2) != 0 {
                let list = e.mem.alloc(0x10);
                e.mem.set_u32(f + 0x18, list);
            }
            vec![f]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn ob_set_previous() {
    Diff::new(entry!(0x0050_f9a0, object::set_previous(u32, u32)))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, 1), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_set_word_20() {
    Diff::new(entry!(0x0050_f9c0, object::set_word_20(u32, u32)))
        .ob()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_bound(e, 2), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_is_named_type_20() {
    Diff::new(entry!(0x0050_fb90, object::is_named_type_20(u32) -> bool))
        .ob()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0x20, 0x21, 0x120]),
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            ob_world(e);
            if case.word(0) == 0 {
                return vec![0];
            }
            let this = ob_object(e, VTABLE);
            e.mem.set_u8(this + 4, case.word(1) as u8);
            if let Some(global) =
                [0x011c_a238u32, 0x011c_a234, 0x011c_a23c].get(case.word(2) as usize)
            {
                e.mem.set_u32(*global, this);
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_zero() {
    Diff::new(entry!(0x0050_fbe0, object::zero(u32, u32, u32) -> u32))
        .ob()
        .inputs(&[Input::Of(WORDS), Input::Of(WORDS), Input::Of(WORDS)])
        .setup(|e, case| {
            ob_world(e);
            case.words()
        })
        .run()
        .assert_same();
}

#[test]
fn ob_register_form_model() {
    Diff::new(entry!(0x0050_fbf0, object::register_form_model(u32, u32)))
        .ob()
        .inputs(&[
            // The form: one of the special forms; of type 0x2a; another.
            Input::Of(&[0, 1, 2]),
            // A reference (its scale 1.0, 2.0 or a NaN).
            Input::Of(&[0, 1, 2, 3]),
            // The path: none, empty, a name.
            Input::Of(&[0, 1, 2]),
            // The loader's find: nothing; a model held 0, 1 or 2 times, or below 0.
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            ob_world(e);
            let this = ob_object(e, VTABLE);
            e.mem
                .set_u8(this + 4, if case.word(0) == 1 { 0x2a } else { 0x15 });
            if case.word(0) == 0 {
                e.mem.set_u32(0x011c_a220, this);
            }
            let reference = match case.word(1) {
                0 => 0,
                n => {
                    let r = ob_object(e, VTABLE);
                    let scale = [1.0, 2.0, f64::NAN][n as usize - 1];
                    e.mem.set_f64(r + OB_SCALE_AT, scale);
                    r
                }
            };
            let path = match case.word(2) {
                0 => 0,
                1 => c_string(e, b""),
                _ => c_string(e, b"meshes\\box.nif"),
            };
            set_ob_answer(e, 0x0057_15d0, path);
            set_ob_answer(e, 0x0048_0e60, path);
            set_ob_answer(e, 0x0048_95b0, path);
            let found = match case.word(3) {
                0 => 0,
                n => {
                    let m = ob_object(e, VTABLE);
                    e.mem.set_u32(m + 8, [0, 1, 2, 0x8000_0000][n as usize - 1]);
                    m
                }
            };
            e.mem.set_u32(OB_FIND, found);
            e.mem.set_u32(0x011c_3b3c, 0x0123_4567);
            e.mem.set_u32(0x011c_90a8, 7);
            e.mem.set_u32(0x011c_90ac, 9);
            vec![this, reference]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_model_path() {
    Diff::new(entry!(0x0050_fd90, object::model_path(u32, u32) -> u32))
        .ob()
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x0101_0001]),
            Input::Of(&[0, 0x0101_0002]),
            Input::Of(&[0, 0x0101_0003]),
        ])
        .setup(|e, case| {
            ob_world(e);
            set_ob_answer(e, 0x0057_15d0, case.word(1));
            set_ob_answer(e, 0x0048_0e60, case.word(2));
            set_ob_answer(e, 0x0048_95b0, case.word(3));
            let reference = if case.word(0) != 0 {
                ob_object(e, VTABLE)
            } else {
                0
            };
            vec![ob_object(e, VTABLE), reference]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_scaled_model_file_name() {
    Diff::new(entry!(
        0x0050_fdf0,
        object::scaled_model_file_name(u32, u32, u32)
    ))
    .ob()
    .inputs(&[Input::F64])
    .float_sweep(64)
    .setup(|e, case| {
        ob_world(e);
        set_ob_answer(e, 0x0057_15d0, 0x0101_0001);
        let reference = ob_object(e, VTABLE);
        e.mem.set_f64(reference + OB_SCALE_AT, case.f64(0));
        vec![ob_object(e, VTABLE), reference, e.mem.alloc(0x108)]
    })
    .run()
    .assert_same();
}

// ---- The package list (`package_list`), the schedule (`schedule`), the package data
// (`package_data`) and the condition lists (`conditions`) ----

/// The package world's calendar and answers: the calendar's month, day, day of the week and hour
/// (`f32` bits), the days in a month and the interface's target.
const PK_STATE: u32 = 0x0300_7300;
const PK_MONTH: u32 = PK_STATE;
const PK_DAY: u32 = PK_STATE + 4;
const PK_DAY_OF_WEEK: u32 = PK_STATE + 8;
const PK_HOUR: u32 = PK_STATE + 0xc;
const PK_DAYS: u32 = PK_STATE + 0x10;
const PK_TARGET: u32 = PK_STATE + 0x14;
/// The forms the form map's lookup finds, by an id's low three bits (0: none found).
const PK_FORMS: u32 = PK_STATE + 0x40;
/// The packages' and the processes' vtables; each slot's stand-in sits at `PK_FN + slot`.
const PK_VTABLE: u32 = 0x0300_7400;
const PROCESS_VTABLE: u32 = 0x0300_7a00;
const PK_FN: u32 = 0x00ff_8000;
const TYPE_TES_PACKAGE: u32 = 0x0118_46a0;
const TYPE_ACTOR: u32 = 0x0118_46d4;
const PACKAGE_FORM_TYPE: u8 = 0x49;
/// A package's fields (the exe's: procedure type, flags, type, target, schedule), then the answers
/// the test keeps in it for callees it doubles: whether it may run for a reference (its slot
/// 0x138), its conditions' answer and the run-once-a-day list's.
const PK_PROCEDURE: u32 = 0x18;
const PK_FLAGS: u32 = 0x1c;
const PK_PACK_TYPE: u32 = 0x20;
const PK_TARGET_AT: u32 = 0x30;
const PK_SCHEDULE: u32 = 0x38;
const PK_MAY_RUN: u32 = 0x60;
const PK_HOLDS: u32 = 0x61;
const PK_RUN_ONCE: u32 = 0x68;
/// A reference's process (the exe's), then the test's current package and procedure value.
const REF_PROCESS: u32 = 0x68;
const REF_CURRENT: u32 = 0x70;
const REF_VALUE: u32 = 0x74;
/// The byte a process's slot 0x11c answers (the missed packages' per-actor test).
const PROCESS_ALLOWS: u32 = 0x20;

/// The one-line bodies of other classes the package functions do in place (see their module
/// comments): left out of the translations' calls, with no double, as [`IN_PLACE`] (which has the
/// big-endian byte, the word and half swaps, the empty list's constructor and the word store at +4).
const PK_IN_PLACE: &[u32] = &[
    0x0068_15c0, // a node's item slot
    0x0072_6070, // its next node
    0x0082_56d0, // a list's empty test
    0x0072_6c60, // a node's item store
    0x005a_e380, // a list's item count
    0x0041_d8a0, // a package's schedule
    0x0087_eaa0, // its conditions
    0x0067_1d10, // its target
    0x0096_11e0, // its procedure type
    0x0067_4e40, // its never-to-run flag
    0x0067_0f90, // its once-a-day flag
    0x0067_8ca0, // a schedule's month
    0x0086_a460, // and hour
    0x0054_07b0, // the month's setter
    0x005d_43c0, // a reference's extra data
    0x008d_8520, // its process
    0x0060_ce80, // the duration's swap
    0x0067_f030, // the loaded object's constructor
    0x0055_9450, // an event action's idle
    0x0053_7e90, // its setter
    0x0044_ddc0, // its topic
    0x0040_3550, // its setter
    0x0084_e3a0, // its word at +0xc
    0x0041_fd00, // its setter
    0x0041_ca90, // a package's type (the procedure type's calculation)
    0x0051_9b00, // a target's type
    0x0068_0020, // its reference
    0x0068_0050, // object
    0x0068_0080, // object type
    0x007a_f430, // a reference's base form
    0x0045_4b70, // a location's radius test
    0x0067_f390, // its reference
    0x0067_f430, // object
    0x0067_f480, // object type
];
/// The family's own one-line bodies its callers do in place: listed only in the callers' tests.
const PK_OWN_IN_PLACE: &[u32] = &[
    0x0067_8cc0, // the schedule's day of the week
    0x0067_8ce0, // its date
    0x0067_fdb0, // the day of the week's setter
    0x0067_fdd0, // the date's
    0x0067_fdf0, // the hour's
    0x0067_ad20, // TESPackageData's constructor
    0x0067_ad70, // its destructor
    0x0067_c490, // the patrol data's destructor
    0x0067_2dd0, // a package's second location
];
/// The typed calls into families these tests don't name, doubles on both sides: a reference's
/// current package (`ai_queries`), the run-once-a-day test (`extra_data`), the
/// calendar's day (`ai`) and the interface's target (`interface`).
const PK_BY_ADDRESS: &[u32] = &[0x0093_44a0, 0x0041_d8c0, 0x0086_7d60, 0x0070_3180];

/// The name the reference name's double gives a null reference.
const PK_NO_NAME: u32 = 0x0101_0b10;

/// The world plus what the package functions reach: the form map, the packages' and processes'
/// slots, an owner's name slot, and the doubles of their callees by address.
fn package_world(e: &mut Engine) {
    world(e);
    // The pages of the exe's constants the package functions read: the hour step (1.0), the last
    // hour (23.0), the dialogue data's distance (100.0) and the package types' names (texts of the
    // test's own, which `sprintf` reads: type 0's "ABC", type 1's "BC", type 2's "C").
    for page in [
        0x0101_0000,
        0x0101_2000,
        0x0101_6000,
        0x0103_5000,
        0x0119_b000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f64(0x0101_2070, 1.0);
    e.mem.set_f64(0x0103_5838, 23.0);
    e.mem.set_u32(0x0101_6410, 0x42c8_0000);
    for kind in 0..3 {
        e.mem.set_u32(0x0119_bcb0 + 4 * kind, 0x0101_0b00 + kind);
    }
    e.mem.set_cstr(0x0101_0b00, b"ABC");
    e.mem.set_cstr(PK_NO_NAME, b"(none)");
    crt_printf(e);
    let map = form(e, 0x7f, 0, 0);
    e.mem.set_u32(FORM_MAP, map);
    for slot in [0x10, 0x130, 0x138] {
        e.mem.set_u32(PK_VTABLE + slot, PK_FN + slot);
    }
    for slot in [0x30, 0x34, 0x38, 0x11c, 0x128, 0x59c, 0x5a8] {
        e.mem.set_u32(PROCESS_VTABLE + slot, PK_FN + slot);
    }
    e.register(PK_FN + 0x10, |_, _| ret(0));
    e.register(PK_FN + 0x130, |_, a| ret(a[0] + 0x50));
    e.register(PK_FN + 0x138, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + PK_MAY_RUN)))
    });
    e.register(PK_FN + 0x30, |e, a| ret(e.mem.u32(a[0] + 0x10)));
    e.register(PK_FN + 0x34, |e, a| ret(e.mem.u32(a[0] + 0x14)));
    e.register(PK_FN + 0x38, |e, a| ret(e.mem.u32(a[0] + 0x18)));
    e.register(PK_FN + 0x128, |e, a| ret(e.mem.u32(a[0] + 0x1c)));
    e.register(PK_FN + 0x11c, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + PROCESS_ALLOWS)))
    });
    e.register(PK_FN + 0x59c, |_, _| ret(0));
    e.register(PK_FN + 0x5a8, |_, _| ret(0));
    // The owner's name: a text of its own into the string handed.
    e.mem.set_u32(VTABLE + 0x90, VT_FN + 0x90);
    e.register(VT_FN + 0x90, |e, a| {
        e.mem.set_u32(a[1], 0x0101_0090);
        ret(0)
    });
    e.register(0x0086_7d20, |e, _| ret(e.mem.u32(PK_MONTH)));
    e.register(0x0086_7d60, |e, _| ret(e.mem.u32(PK_DAY)));
    e.register(0x0086_7ef0, |e, _| ret(e.mem.u32(PK_DAY_OF_WEEK)));
    e.register(0x0086_7da0, |e, _| {
        let bits = e.mem.u32(PK_HOUR);
        Ret {
            eax: bits,
            edx: 0,
            st0: f64::from(f32::from_bits(bits)),
        }
    });
    e.register(0x0093_44a0, |e, a| ret(e.mem.u32(a[0] + REF_CURRENT)));
    // A package's type: its signed byte, as the procedure type's calculation reads it in place.
    e.register(0x0041_ca90, |e, a| {
        ret(i32::from(e.mem.i8(a[0] + PK_PACK_TYPE)) as u32)
    });
    e.register(0x0041_d8c0, |e, a| {
        ret(u32::from(e.mem.u8(a[1] + PK_RUN_ONCE)))
    });
    e.register(0x0068_0c30, |e, a| {
        ret(u32::from(e.mem.u8(a[0] - 0x40 + PK_HOLDS)))
    });
    e.register(0x0070_3180, |e, _| ret(e.mem.u32(PK_TARGET)));
    e.register(0x0046_4f30, |_, a| ret(a[0]));
    // A reference's name: its text at +0x78 (a null reference's, a text of the test's own).
    e.register(0x0055_d520, |_, a| {
        ret(if a[0] == 0 {
            PK_NO_NAME
        } else {
            a[0].wrapping_add(0x78)
        })
    });
    e.register(0x0056_9b80, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            e.mem.u32(a[0] + REF_VALUE)
        })
    });
    // The output list's test: whether a node holds the package the word points at.
    e.register(0x005f_65d0, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        while node != 0 {
            if e.mem.u32(node) == item {
                return ret(1);
            }
            node = e.mem.u32(node + 4);
        }
        ret(0)
    });
    e.register(0x004b_10d0, |e, _| ret(e.mem.u32(PK_DAYS)));
    for addr in [
        0x005a_c750,
        0x0042_2690,
        0x0070_3c00,
        0x0067_fbe0,
        0x005a_a420,
        0x007b_3fa0,
    ] {
        e.register(addr, |_, _| ret(0));
    }
    e.register(0x0040_37b0, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0040_37f0, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        ret(0)
    });
    e.register(0x005a_a0f0, |_, a| ret(a[0]));
    e.register(MAP_LOOKUP, |e, a| {
        let form = e.mem.u32(PK_FORMS + 4 * (a[1] & 7));
        if form != 0 {
            e.mem.set_u32(a[2], form);
        }
        ret(u32::from(form != 0))
    });
    // A package (its vtable, the package form type) casts to `TESPackage` as itself; the other
    // forms find nothing.
    let mut records = Rtti::new(e, RECORDS + 0x100, 0x100);
    let package = records.class(e, &[(TYPE_TES_PACKAGE, 0)], &[TYPE_TES_FORM]);
    Rtti::give(e, PK_VTABLE, package);
}

/// A list whose head is at `head` holding `items`, a node each (none: both words zero).
fn set_list(e: &mut Engine, head: u32, items: &[u32]) {
    e.mem.set_u32(head, 0);
    e.mem.set_u32(head + 4, 0);
    let mut node = head;
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            let next = e.mem.alloc(8);
            e.mem.set_u32(node + 4, next);
            node = next;
        }
        e.mem.set_u32(node, *item);
    }
}

fn new_list(e: &mut Engine, items: &[u32]) -> u32 {
    let head = e.mem.alloc(8);
    set_list(e, head, items);
    head
}

/// A word mixed from `seed` and `k`: the builders' picks.
fn mix(seed: u32, k: u32) -> u32 {
    let x = seed.wrapping_mul(0x9e37_79b9) ^ k.wrapping_mul(0x85eb_ca6b);
    (x ^ (x >> 15)).wrapping_mul(0x2c1b_3c6d) >> 7
}

fn pick<T: Copy>(seed: u32, k: u32, from: &[T]) -> T {
    from[(mix(seed, k) % from.len() as u32) as usize]
}

/// A schedule's eight bytes from `seed`: the month, the day of the week, the date and the hour, each
/// "any" or a value, and a duration.
fn set_schedule(e: &mut Engine, schedule: u32, seed: u32) {
    e.mem.set_u8(schedule, pick(seed, 1, &[0xff, 0, 4, 11]));
    e.mem.set_u8(
        schedule + 1,
        pick(seed, 2, &[0xff, 0, 3, 4, 6, 7, 8, 9, 10]),
    );
    e.mem
        .set_u8(schedule + 2, pick(seed, 3, &[0, 1, 14, 15, 30, 0xff]));
    e.mem.set_u8(schedule + 3, pick(seed, 4, &[0xff, 0, 7, 22]));
    e.mem.set_u32(schedule + 4, pick(seed, 5, &[0, 2, 6, 30]));
}

fn new_schedule(e: &mut Engine, seed: u32) -> u32 {
    let s = e.mem.alloc(8);
    set_schedule(e, s, seed);
    s
}

/// A package from `seed`: the test's vtable and the package form type, its procedure type (unset
/// or set), flags, schedule and target, and the answers its callees give.
fn package(e: &mut Engine, seed: u32) -> u32 {
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p, PK_VTABLE);
    e.mem.set_u8(p + 4, PACKAGE_FORM_TYPE);
    e.mem
        .set_u32(p + PK_PROCEDURE, pick(seed, 6, &[0xffff_ffff, 3]));
    let flags = pick(seed, 7, &[0, 4, 0x400, 0x8000, 0x404, 0x8004, 0xffff_ffff]);
    e.mem.set_u32(p + PK_FLAGS, flags);
    set_schedule(e, p + PK_SCHEDULE, seed);
    let kind = pick(seed, 14, &[0u8, 1, 2]);
    e.mem.set_u8(p + PK_PACK_TYPE, kind);
    // Types 1 and 2 always have a target (without one their procedure type would be -1).
    let target = if kind == 0 && pick(seed, 8, &[true, false]) {
        0
    } else {
        pk_target(e, seed)
    };
    e.mem.set_u32(p + PK_TARGET_AT, target);
    for (k, at) in [(9, PK_MAY_RUN), (10, PK_HOLDS), (12, PK_RUN_ONCE)] {
        e.mem.set_u8(p + at, pick(seed, k, &[0u8, 1, 1]));
    }
    p
}

/// A package's target from `seed` (`PackageTarget`, 0x10 bytes): type 0 holding a reference of its
/// own whose base form is of type 0x15, 0x2a or 0x30, or type 2 holding an object type (0xe, 6,
/// 0x10 or 0xf), which the procedure type's calculation reads.
fn pk_target(e: &mut Engine, seed: u32) -> u32 {
    let t = e.mem.alloc(0x10);
    if pick(seed, 15, &[true, false, false]) {
        let base = e.mem.alloc(0x40);
        e.mem
            .set_u8(base + 4, pick(seed, 16, &[0x15u8, 0x2a, 0x30]));
        let reference = e.mem.alloc(0x80);
        e.mem.set_u32(reference + 0x20, base);
        e.mem.set_u32(t + 4, reference);
    } else {
        e.mem.set_u8(t, 2);
        e.mem.set_u32(t + 4, pick(seed, 16, &[0xe, 6, 0x10, 0xf]));
    }
    t
}

/// A package that may run at any time: any month, day and hour, its conditions holding.
fn package_any_time(e: &mut Engine, seed: u32) -> u32 {
    let p = package(e, seed);
    e.mem.set_u32(p + PK_FLAGS, 4);
    for (at, byte) in [(0, 0xff), (1, 0xff), (2, 0), (3, 0xff)] {
        e.mem.set_u8(p + PK_SCHEDULE + at, byte);
    }
    e.mem.set_u8(p + PK_MAY_RUN, 1);
    e.mem.set_u8(p + PK_HOLDS, 1);
    p
}

/// `count` packages from `seed` (every third one may run at any time), a null item in the middle
/// when `null` is set.
fn packages(e: &mut Engine, seed: u32, count: u32, null: bool) -> Vec<u32> {
    let mut items: Vec<u32> = (0..count)
        .map(|i| {
            let s = seed.wrapping_mul(7).wrapping_add(i);
            if s % 3 == 2 {
                package_any_time(e, s)
            } else {
                package(e, s)
            }
        })
        .collect();
    if null && count > 1 {
        items.insert(1, 0);
    }
    items
}

/// A process answering `day`, `month` and a year, acting on `object`.
fn process(e: &mut Engine, day: u32, month: u32, object: u32) -> u32 {
    let p = e.mem.alloc(0x40);
    e.mem.set_u32(p, PROCESS_VTABLE);
    e.mem.set_u32(p + 0x10, day);
    e.mem.set_u32(p + 0x14, month);
    e.mem.set_u32(p + 0x18, 2281);
    e.mem.set_u32(p + 0x1c, object);
    e.mem.set_u8(p + PROCESS_ALLOWS, 1);
    p
}

/// A reference for the package queries: its process (acting on the reference itself), its current
/// package and the value its procedure type takes.
fn pk_reference(e: &mut Engine, current: u32, day: u32, month: u32) -> u32 {
    let r = e.mem.alloc(0x80);
    let process = process(e, day, month, r);
    e.mem.set_u32(r + REF_PROCESS, process);
    e.mem.set_u32(r + REF_CURRENT, current);
    e.mem.set_u32(r + REF_VALUE, 0x55);
    r
}

/// The calendars a case picks: the month, day, day of the week and hour (`f32` bits).
const PK_CALENDARS: [(u32, u32, u32, u32); 4] = [
    (4, 15, 3, 0x4100_0000),
    (0, 1, 0, 0x41b8_0000),
    (11, 30, 6, 0),
    (4, 14, 2, 0x40e0_0000),
];

fn set_calendar(e: &mut Engine, pick: u32) {
    let (month, day, day_of_week, hour) = PK_CALENDARS[pick as usize % PK_CALENDARS.len()];
    e.mem.set_u32(PK_MONTH, month);
    e.mem.set_u32(PK_DAY, day);
    e.mem.set_u32(PK_DAY_OF_WEEK, day_of_week);
    e.mem.set_u32(PK_HOUR, hour);
    e.mem.set_u32(PK_DAYS, 30);
}

/// A block of `size` bytes of its own (each byte from `seed`).
fn pk_block(e: &mut Engine, size: u32, seed: u32) -> u32 {
    let b = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(b + i, (mix(seed, i) & 0xff) as u8);
    }
    b
}

/// The stack words the package functions hand their callees: the list's append and removal, the
/// compile index, the string, the owner's name slot, the output list's test, the line and its print,
/// and the load buffer's read.
fn pk_locals(d: Diff) -> Diff {
    d.local_at(0x0090_5820, 1, 4)
        .local_at(0x0090_5330, 1, 4)
        .local_at(0x0048_5d50, 0, 4)
        .local_at(0x0040_37b0, 0, 8)
        .local_at(0x0040_37f0, 0, 8)
        .local_at(0x0040_37d0, 0, 8)
        .local_at(VT_FN + 0x90, 1, 8)
        .local_at(0x005f_65d0, 1, 4)
        .local_at(0x00ec_623a, 0, 0x134)
        .local_at(0x0070_3c00, 0, 0x134)
        .local_at(0x0086_4980, 1, 4)
}

/// The package functions' cases: the forms family's, with their own in-place bodies, the typed
/// calls that go by address and the stack words they hand on.
fn pk_cases(d: Diff) -> Diff {
    pk_locals(
        d.forms()
            .ignore_calls(PK_IN_PLACE)
            .goes_by_address(PK_BY_ADDRESS),
    )
}

/// The package functions' shared cases, as steps of the `Diff` chain.
trait PkCases {
    fn pk(self) -> Diff;
    fn pk_caller(self) -> Diff;
    fn pk_list(self) -> Diff;
    fn pk_object(self, size: u32) -> Diff;
    fn pk_deleting(self) -> Diff;
    fn pk_load(self) -> Diff;
    fn pk_schedule(self) -> Diff;
    fn pk_schedule_pair(self) -> Diff;
    fn pk_schedule_setter(self) -> Diff;
    fn pk_conditions(self) -> Diff;
}

impl PkCases for Diff {
    fn pk(self) -> Diff {
        pk_cases(self)
    }
    fn pk_caller(self) -> Diff {
        pk_cases(self).ignore_calls(PK_OWN_IN_PLACE)
    }
    fn pk_list(self) -> Diff {
        pk_list_cases(self)
    }
    fn pk_object(self, size: u32) -> Diff {
        pk_object_cases(self, size)
    }
    fn pk_deleting(self) -> Diff {
        pk_deleting_cases(self)
    }
    fn pk_load(self) -> Diff {
        pk_load_cases(self)
    }
    fn pk_schedule(self) -> Diff {
        pk_schedule_cases(self)
    }
    fn pk_schedule_pair(self) -> Diff {
        pk_schedule_pair_cases(self)
    }
    fn pk_schedule_setter(self) -> Diff {
        pk_schedule_setter_cases(self)
    }
    fn pk_conditions(self) -> Diff {
        pk_conditions_cases(self)
    }
}

/// The item lists the list tests pick from (words standing for packages, 0 a null item).
const PK_LISTS: [&[u32]; 6] = [
    &[],
    &[0x0101_0a01],
    &[0x0101_0a01, 0x0101_0a02],
    &[0x0101_0a01, 0x0101_0a03, 0x0101_0a02],
    &[0x0101_0a01, 0, 0x0101_0a02],
    &[0, 0x0101_0a02],
];

/// A list from [`PK_LISTS`].
fn pk_list_cases(d: Diff) -> Diff {
    d.pk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            package_world(e);
            vec![new_list(e, PK_LISTS[case.word(0) as usize])]
        })
}

#[test]
fn pk_list_destruct() {
    Diff::new(entry!(0x0067_e3a0, package_list::destruct(u32)))
        .pk_list()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn pk_list_free() {
    Diff::new(entry!(0x0067_e400, package_list::free(u32)))
        .pk_list()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn pk_list_add_tail() {
    Diff::new(entry!(0x0067_e420, package_list::add_tail(u32, u32)))
        .pk()
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Of(WORDS)])
        .setup(|e, case| {
            package_world(e);
            vec![new_list(e, PK_LISTS[case.word(0) as usize]), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_list_copy() {
    Diff::new(entry!(0x0067_e440, package_list::copy(u32, u32)))
        .pk()
        .inputs(&[Input::Of(&[0, 1, 3]), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            package_world(e);
            let this = new_list(e, PK_LISTS[case.word(0) as usize]);
            let other = new_list(e, PK_LISTS[case.word(1) as usize]);
            vec![this, other]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn pk_lists_differ() {
    Diff::new(entry!(0x0067_e4a0, package_list::lists_differ(u32, u32) -> bool))
        .pk()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
        ])
        .setup(|e, case| {
            package_world(e);
            let this = new_list(e, PK_LISTS[case.word(0) as usize]);
            let other = new_list(e, PK_LISTS[case.word(1) as usize]);
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The form ids `InitItem`'s cases pick from: the lookup finds a package for low bits 1, another
/// form for 2 and nothing for 3.
const PK_IDS: [&[u32]; 6] = [
    &[],
    &[0x0100_0001],
    &[0x0100_0002],
    &[0x0100_0001, 0x0100_0003, 0x0100_0009],
    &[0x0100_0003, 0x0100_0001],
    &[0x0100_0002, 0x0100_0003, 0x0100_000a],
];

#[test]
fn pk_list_init_item() {
    Diff::new(entry!(0x0067_e560, package_list::init_item(u32, u32)))
        // Not `.pk()`: its stack words compare by their place in frames shaped alike (the id's, the
        // name's and the removal's), since the typed loop makes no call between one node's name and
        // the next node's id that would tell a new local at the same address from the old one.
        .forms()
        .ignore_calls(PK_IN_PLACE)
        .goes_by_address(PK_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            package_world(e);
            let p = package(e, 1);
            e.mem.set_u32(PK_FORMS + 4, p);
            let other = form(e, 0x2a, 0, 0x0100_0002);
            e.mem.set_u32(PK_FORMS + 8, other);
            // The owner: none, a form without a file, a form from a file.
            let owner = match case.word(1) {
                0 => 0,
                n => {
                    let f = form(e, 0x2a, 0, 0x0100_0abc);
                    if n == 2 {
                        let source = file(e, true);
                        // Index 5, but 1 for the list whose missing package has a node before
                        // it: the removal looks for the id with the index, which the node
                        // doesn't hold, so the exe would walk that node for ever.
                        let index = if case.word(0) == 3 { 1 } else { 5 };
                        e.mem.set_u8(source + FILE_COMPILE_INDEX_AT, index);
                        set_files(e, f, &[source]);
                    }
                    f
                }
            };
            vec![new_list(e, PK_IDS[case.word(0) as usize]), owner]
        })
        .run()
        .assert_same();
}

/// Hours as `f32` bits: 0.0, 2.0, 5.0, 5.9, 21.5, 23.5, -1.0, a quiet NaN.
const PK_HOURS: &[u32] = &[
    0,
    0x4000_0000,
    0x40a0_0000,
    0x40bc_cccd,
    0x41ac_0000,
    0x41bc_0000,
    0xbf80_0000,
    0x7fc0_0000,
];

#[test]
fn pk_in_schedule_window() {
    Diff::new(entry!(
        0x0067_e700,
        package_list::in_schedule_window(i32, i32, f32) -> bool
    ))
    .pk()
    .inputs(&[
        Input::Of(&[0, 5, 20, 23, 0xffff_ffff]),
        Input::Of(&[0, 1, 3, 8, 30]),
        Input::Of(PK_HOURS),
    ])
    .run()
    .assert_same();
}

#[test]
fn pk_find_current_package() {
    Diff::new(entry!(
        0x0067_e780,
        package_list::find_current_package(u32, u32) -> u32
    ))
    .pk_caller()
    .inputs(&[
        // The list: its seed and size (0: empty), a null item in it.
        Input::Of(&[1, 2, 3, 4, 5, 6, 7, 8]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
        // The reference: none; its current package none, the list's first, another of type 1.
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        // The interface's target is the reference; the process's object is an actor.
        Input::Flag,
        Input::Flag,
    ])
    .max_cases(1024)
    .setup(|e, case| {
        package_world(e);
        let items = packages(e, case.word(0), case.word(1), case.word(2) != 0);
        // List 8's first package: a window past midnight (22:00 for 6 hours) on the 30th, which the
        // calendar's 1st does not take as the day before (its day before is day 0).
        if case.word(0) == 8 {
            if let Some(&first) = items.first() {
                for (at, byte) in [(0, 0xff), (1, 0xff), (2, 30), (3, 22)] {
                    e.mem.set_u8(first + PK_SCHEDULE + at, byte);
                }
                e.mem.set_u32(first + PK_SCHEDULE + 4, 6);
                e.mem.set_u32(first + PK_FLAGS, 0);
                e.mem.set_u8(first + PK_MAY_RUN, 1);
                e.mem.set_u8(first + PK_HOLDS, 1);
            }
        }
        let list = new_list(e, &items);
        set_calendar(e, case.word(4));
        let reference = match case.word(3) {
            0 => 0,
            1 => pk_reference(e, 0, 3, 4),
            2 => pk_reference(e, items.first().copied().unwrap_or(0), 3, 4),
            _ => {
                let other = package(e, 99);
                e.mem.set_u8(other + PK_PACK_TYPE, 1);
                pk_reference(e, other, 3, 4)
            }
        };
        e.mem.set_u32(
            PK_TARGET,
            if case.word(5) != 0 {
                reference
            } else {
                0x0101_0bad
            },
        );
        if reference != 0 {
            give_casts(
                e,
                reference,
                &[TYPE_TES_OBJECT_REFR],
                &[(TYPE_ACTOR, if case.word(6) != 0 { reference } else { 0 })],
            );
        }
        vec![list, reference]
    })
    .run()
    .assert_same();
}

/// The missed packages' walks: the actor's process's day and month, and the calendar's month, day
/// and hour: no day; today, ending at 8:00; from the day before; across the year's end to 2:00;
/// from the day before onto the month's last day (30 of 30: no rollover), ending at 8:00.
const PK_WALKS: [(u32, u32, u32, u32, u32); 5] = [
    (0, 4, 4, 15, 0x4100_0000),
    (15, 4, 4, 15, 0x4100_0000),
    (14, 4, 4, 15, 0x4100_0000),
    (30, 11, 0, 1, 0x4000_0000),
    (29, 4, 4, 30, 0x4100_0000),
];

#[test]
fn pk_missed_packages() {
    Diff::new(entry!(
        0x0067_ec40,
        package_list::missed_packages(u32, u32, u32, u32, f32)
    ))
    .pk_caller()
    .inputs(&[
        // The list's seed and size (0: empty).
        Input::Of(&[1, 2, 3, 4, 5]),
        Input::Of(&[0, 1, 2, 3]),
        // The walk (`PK_WALKS`).
        Input::Of(&[0, 1, 2, 3, 4]),
        // The output list: empty, or holding the list's first package.
        Input::Flag,
        // The actor's current package: none or the list's second.
        Input::Flag,
        // The hour: 5.0, 22.0, 7.5, 0.0 (a start past 23:00 today would walk a whole year).
        Input::Of(&[0x40a0_0000, 0x41b0_0000, 0x40f0_0000, 0]),
    ])
    .max_cases(768)
    .setup(|e, case| {
        package_world(e);
        let items = packages(e, case.word(0), case.word(1), false);
        // List 5's first package: missable at 7:00 on any day, so the walks from 5:00 and 0:00 reach
        // its hour exactly (an equal hour has not passed it yet).
        // List 4's: missable at any hour on day of the week 4, the calendar's (an equal day of the
        // week passes).
        let seeded_schedule = match case.word(0) {
            4 => Some([0xff, 4, 0, 0xff]),
            5 => Some([0xff, 0xff, 0, 7]),
            _ => None,
        };
        if let (Some(bytes), Some(&first)) = (seeded_schedule, items.first()) {
            for (at, byte) in bytes.into_iter().enumerate() {
                e.mem.set_u8(first + PK_SCHEDULE + at as u32, byte);
            }
            e.mem.set_u32(first + PK_FLAGS, 4);
        }
        let list = new_list(e, &items);
        let (day, month, calendar_month, calendar_day, hour) = PK_WALKS[case.word(2) as usize];
        e.mem.set_u32(PK_MONTH, calendar_month);
        e.mem.set_u32(PK_DAY, calendar_day);
        e.mem.set_u32(PK_DAY_OF_WEEK, 4);
        e.mem.set_u32(PK_HOUR, hour);
        e.mem.set_u32(PK_DAYS, 30);
        let current = if case.word(4) != 0 {
            items.get(1).copied().unwrap_or(0)
        } else {
            0
        };
        let actor = pk_reference(e, current, day, month);
        // The actor's process passes the per-actor test, but for list 3.
        let process = e.mem.u32(actor + REF_PROCESS);
        e.mem
            .set_u8(process + PROCESS_ALLOWS, u8::from(case.word(0) != 3));
        let first = items.first().copied().unwrap_or(0);
        let seeded = [first];
        let out = new_list(e, if case.word(3) != 0 { &seeded[..] } else { &[] });
        vec![list, actor, out, 0x3f80_0000, case.word(5)]
    })
    .run()
    .assert_same();
}

#[test]
fn pk_is_missable() {
    Diff::new(entry!(0x0067_efd0, package_list::is_missable(u32) -> bool))
        .pk()
        .inputs(&[Input::Of(&[0, 4, 0xffff_fffb, 0xffff_ffff])])
        .setup(|e, case| {
            package_world(e);
            let p = package(e, 3);
            e.mem.set_u32(p + PK_FLAGS, case.word(0));
            vec![p]
        })
        .run()
        .assert_same();
}

/// The package's day test: each schedule day selector (0 to 10, some past them, "any") on each day
/// of the week, for today and the day before.
#[test]
fn pk_day_fits() {
    Diff::new(entry!(0x0067_8d40, schedule::day_fits(u32, u8) -> bool))
        .pk_caller()
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 0x7f, 0x80, 0xff]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1, 0x80]),
        ])
        .setup(|e, case| {
            package_world(e);
            let p = package(e, 1);
            e.mem.set_u8(p + PK_SCHEDULE + 1, case.word(0) as u8);
            e.mem.set_u32(PK_DAY_OF_WEEK, case.word(1));
            vec![p, case.word(2)]
        })
        .run()
        .assert_same();
}

/// The schedule seeds the schedule tests pick from.
const PK_SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

#[test]
fn pk_schedule_compare() {
    Diff::new(entry!(0x0067_8a80, schedule::compare(u32, u32) -> i32))
        .pk_caller()
        .inputs(&[Input::Of(PK_SEEDS), Input::Of(PK_SEEDS)])
        .setup(|e, case| {
            package_world(e);
            let p = package(e, case.word(0));
            vec![p, new_schedule(e, case.word(1))]
        })
        .run()
        .assert_same();
}

/// A schedule's getter: schedules from the seeds.
fn pk_schedule_cases(d: Diff) -> Diff {
    d.pk().inputs(&[Input::Of(PK_SEEDS)]).setup(|e, case| {
        package_world(e);
        vec![new_schedule(e, case.word(0))]
    })
}

#[test]
fn pk_schedule_day_of_week() {
    Diff::new(entry!(
        0x0067_8cc0,
        schedule::day_of_week(u32) -> i8
    ))
    .pk_schedule()
    .run()
    .assert_same();
}

#[test]
fn pk_schedule_date() {
    Diff::new(entry!(0x0067_8ce0, schedule::date(u32) -> u8))
        .pk_schedule()
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_construct() {
    Diff::new(entry!(0x0067_fcb0, schedule::construct(u32) -> u32))
        .pk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            package_world(e);
            vec![pk_block(e, 0xc, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_swap_three_words() {
    Diff::new(entry!(0x0067_ff10, schedule::swap_three_words(u32)))
        .pk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            package_world(e);
            vec![pk_block(e, 0x14, case.word(0))]
        })
        .run()
        .assert_same();
}

/// Two schedules (the second none for the last seed), from the seeds.
fn pk_schedule_pair_cases(d: Diff) -> Diff {
    d.pk_caller()
        .inputs(&[Input::Of(PK_SEEDS), Input::Of(&[0, 1, 5, 6, 0xff])])
        .setup(|e, case| {
            package_world(e);
            let this = new_schedule(e, case.word(0));
            let other = if case.word(1) == 0xff {
                0
            } else {
                new_schedule(e, case.word(1))
            };
            vec![this, other]
        })
}

#[test]
fn pk_schedule_assign() {
    Diff::new(entry!(0x0067_fcf0, schedule::assign(u32, u32) -> u32))
        .pk()
        .inputs(&[Input::Of(&[0, 1, 5]), Input::Of(&[2, 6])])
        .setup(|e, case| {
            package_world(e);
            vec![new_schedule(e, case.word(0)), new_schedule(e, case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_set_from() {
    Diff::new(entry!(0x0067_fd40, schedule::set_from(u32, u32)))
        .pk_schedule_pair()
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_differs() {
    Diff::new(entry!(
        0x0067_fe10,
        schedule::differs(u32, u32) -> bool
    ))
    .pk_schedule_pair()
    .run()
    .assert_same();
}

/// A schedule's byte setter: a schedule and a word whose low byte it stores.
fn pk_schedule_setter_cases(d: Diff) -> Diff {
    d.pk()
        .inputs(&[
            Input::Of(&[0, 3]),
            Input::Of(&[0, 0x7f, 0x80, 0xff, 0x1_23]),
        ])
        .setup(|e, case| {
            package_world(e);
            vec![new_schedule(e, case.word(0)), case.word(1)]
        })
}

#[test]
fn pk_schedule_set_day_of_week() {
    Diff::new(entry!(0x0067_fdb0, schedule::set_day_of_week(u32, u8)))
        .pk_schedule_setter()
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_set_date() {
    Diff::new(entry!(0x0067_fdd0, schedule::set_date(u32, u8)))
        .pk_schedule_setter()
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_set_hour() {
    Diff::new(entry!(0x0067_fdf0, schedule::set_hour(u32, u8)))
        .pk_schedule_setter()
        .run()
        .assert_same();
}

#[test]
fn pk_schedule_save() {
    Diff::new(entry!(0x0067_fec0, schedule::save(u32)))
        .pk()
        .inputs(&[Input::Flag, Input::Of(&[0, 3, 7])])
        .setup(|e, case| {
            package_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            vec![new_schedule(e, case.word(1))]
        })
        .run()
        .assert_same();
}

/// A package data object of `size` bytes of its own: its constructor's or destructor's cases.
fn pk_object_cases(d: Diff, size: u32) -> Diff {
    d.pk().inputs(&[Input::Of(&[0, 1])]).setup(move |e, case| {
        package_world(e);
        vec![pk_block(e, size, case.word(0))]
    })
}

/// A deleting destructor's cases: an object and its flags.
fn pk_deleting_cases(d: Diff) -> Diff {
    d.pk_caller()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            package_world(e);
            vec![pk_block(e, 0x10, 5), case.word(0)]
        })
}

#[test]
fn pk_data_construct() {
    Diff::new(entry!(0x0067_ad20, package_data::construct(u32) -> u32))
        .pk_object(8)
        .run()
        .assert_same();
}

#[test]
fn pk_data_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0067_ad40,
        package_data::scalar_deleting_destructor(u32, u32) -> u32
    ))
    .pk_deleting()
    .run()
    .assert_same();
}

#[test]
fn pk_data_destruct() {
    Diff::new(entry!(0x0067_ad70, package_data::destruct(u32)))
        .pk_object(8)
        .run()
        .assert_same();
}

/// A save game load's cases: the byte read (0: no object; 1 and 0x101: one; 0x100: none, its low
/// byte clear) and whether the allocation fails.
fn pk_load_cases(d: Diff) -> Diff {
    d.pk()
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x101]), Input::Flag])
        .setup(|e, case| {
            package_world(e);
            e.mem.set_u32(READ_WORD, case.word(0));
            e.mem.set_u32(NEW_FAILS, case.word(1));
            vec![pk_block(e, 0x10, 2), 0x0101_0e00]
        })
}

#[test]
fn pk_dialogue_load_game() {
    Diff::new(entry!(
        0x0067_b050,
        package_data::dialogue_load_game(u32, u32)
    ))
    .pk_load()
    .run()
    .assert_same();
}

#[test]
fn pk_dialogue_swap_endian() {
    Diff::new(entry!(0x0067_b100, package_data::dialogue_swap_endian(u32)))
        .pk_object(0x20)
        .run()
        .assert_same();
}

#[test]
fn pk_dialogue_construct() {
    Diff::new(entry!(0x0067_b170, package_data::dialogue_construct(u32) -> u32))
        .pk_object(0x24)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_eat_construct() {
    Diff::new(entry!(0x0067_b950, package_data::eat_construct(u32) -> u32))
        .pk_object(0xc)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_escort_construct() {
    Diff::new(entry!(0x0067_bbf0, package_data::escort_construct(u32) -> u32))
        .pk_object(0x10)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_follow_construct() {
    Diff::new(entry!(0x0067_bfd0, package_data::follow_construct(u32) -> u32))
        .pk_object(0x10)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_patrol_load_game() {
    Diff::new(entry!(
        0x0067_c330,
        package_data::patrol_load_game(u32, u32)
    ))
    .pk_load()
    .run()
    .assert_same();
}

#[test]
fn pk_patrol_construct() {
    Diff::new(entry!(0x0067_c3f0, package_data::patrol_construct(u32) -> u32))
        .pk_object(0xc)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_patrol_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0067_c420,
        package_data::patrol_scalar_deleting_destructor(u32, u32) -> u32
    ))
    .pk_deleting()
    .run()
    .assert_same();
}

#[test]
fn pk_patrol_construct_from() {
    Diff::new(entry!(
        0x0067_c450,
        package_data::patrol_construct_from(u32, u32) -> u32
    ))
    .pk_caller()
    .inputs(&[Input::Of(&[0, 1, 0x0201, 0x7766_0201, 0xffff_ffff])])
    .setup(|e, case| {
        package_world(e);
        vec![pk_block(e, 0xc, 4), case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn pk_patrol_destruct() {
    Diff::new(entry!(0x0067_c490, package_data::patrol_destruct(u32)))
        .pk()
        .ignore_calls(&[0x0067_ad70])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            package_world(e);
            vec![pk_block(e, 0xc, case.word(0))]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_use_item_construct() {
    Diff::new(entry!(0x0067_c770, package_data::use_item_construct(u32) -> u32))
        .pk_object(0xc)
        .ignore_calls(&[0x0067_ad20])
        .run()
        .assert_same();
}

#[test]
fn pk_use_weapon_swap_endian() {
    Diff::new(entry!(
        0x0067_ca10,
        package_data::use_weapon_swap_endian(u32)
    ))
    .pk_object(0x18)
    .run()
    .assert_same();
}

#[test]
fn pk_clear_word_4() {
    Diff::new(entry!(0x0067_da20, package_data::clear_word_4(u32, u32)))
        .pk()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            package_world(e);
            vec![pk_block(e, 0x10, case.word(0)), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_event_action_construct() {
    Diff::new(entry!(
        0x0067_da40,
        package_data::event_action_construct(u32) -> u32
    ))
    .pk_object(0x10)
    .run()
    .assert_same();
}

/// An event action: an idle, a script of the test's (or none), a topic and a word.
fn event_action(e: &mut Engine, seed: u32, script: bool) -> u32 {
    let a = pk_block(e, 0x10, seed);
    let s = if script {
        let s = e.mem.alloc(0x54);
        e.mem.set_u32(s, PK_VTABLE);
        s
    } else {
        0
    };
    e.mem.set_u32(a + 4, s);
    a
}

#[test]
fn pk_event_action_clear() {
    Diff::new(entry!(0x0067_da80, package_data::event_action_clear(u32)))
        .pk()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            package_world(e);
            vec![event_action(e, 1, case.word(0) != 0)]
        })
        .run()
        .assert_same();
}

#[test]
fn pk_event_action_copy() {
    Diff::new(entry!(
        0x0067_dad0,
        package_data::event_action_copy(u32, u32)
    ))
    .pk()
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        package_world(e);
        registries(e, true, 0, true, true, 0);
        e.mem.set_u32(NEW_FAILS, case.word(2));
        let this = event_action(e, 1, case.word(0) != 0);
        let other = event_action(e, 2, case.word(1) != 0);
        vec![this, other]
    })
    // A script to copy into an action without one, when the allocation fails: the exe marks the
    // null script temporary (a read of its flags at 8) and stops there.
    .expect_stops(|case| case.word(0) == 0 && case.word(1) != 0 && case.word(2) != 0)
    .run()
    .assert_same();
}

#[test]
fn pk_location_swap_endian() {
    Diff::new(entry!(0x0067_eff0, package_data::location_swap_endian(u32)))
        .pk_object(0xc)
        .run()
        .assert_same();
}

#[test]
fn pk_conditions_construct() {
    Diff::new(entry!(0x0068_0890, conditions::construct(u32) -> u32))
        .pk_object(8)
        .run()
        .assert_same();
}

/// A condition list from [`PK_LISTS`] (the items standing for condition items), or none (6).
fn pk_conditions_cases(d: Diff) -> Diff {
    d.pk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            package_world(e);
            let pick = case.word(0) as usize;
            vec![if pick == 6 {
                0
            } else {
                new_list(e, PK_LISTS[pick])
            }]
        })
}

#[test]
fn pk_conditions_destruct() {
    Diff::new(entry!(0x0068_08b0, conditions::destruct(u32)))
        .pk()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            package_world(e);
            vec![new_list(e, PK_LISTS[case.word(0) as usize])]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn pk_conditions_clear() {
    Diff::new(entry!(0x0068_0fe0, conditions::clear(u32)))
        .pk_conditions()
        .run()
        .assert_same();
}

/// Values as `f32` bits: 0.0, -0.0, 1.0, -1.0, 2.5, infinity, a quiet NaN, a signalling one.
const PK_VALUES: &[u32] = &[
    0,
    0x8000_0000,
    0x3f80_0000,
    0xbf80_0000,
    0x4020_0000,
    0x7f80_0000,
    0x7fc0_0000,
    0x7f80_0001,
];

#[test]
fn pk_conditions_compare_values() {
    Diff::new(entry!(
        0x0068_1050,
        conditions::compare_values(u32, f32, f32) -> bool
    ))
    .pk()
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xffff_ffff]),
        Input::Of(PK_VALUES),
        Input::Of(PK_VALUES),
    ])
    .run()
    .assert_same();
}

#[test]
fn pk_conditions_swap_function_data() {
    Diff::new(entry!(0x0068_1110, conditions::swap_function_data(u32)))
        .pk_object(0xc)
        .run()
        .assert_same();
}

// The rest of the debug-heap string (`_Eos` to `_Inside`), the library's exceptions, the word
// vector and its allocator, and the lock-free maps' deleting destructors with the task release.

#[test]
fn ob_string_end_string_at() {
    Diff::new(entry!(0x0044_a880, debug_string::end_string_at(u32, u32) -> u32))
        .ob_own(0x0044_a880)
        .inputs(&[Input::Of(OB_PICK), Input::Of(&[0, 1, 3, 15])])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_string(e, OB_TEXTS[case.word(0) as usize]), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_assign_char() {
    Diff::new(entry!(0x0044_a8c0, debug_string::assign_char(u32, u32) -> u32))
        .ob_own(0x0044_a8c0)
        .inputs(&[Input::Of(&[0, 0x41, 0xff]), Input::Of(&[0, 0x7a, 0x80])])
        .setup(|e, case| {
            ob_world(e);
            let bytes = e.mem.alloc(2);
            e.mem.set_u8(bytes, case.word(0) as u8);
            e.mem.set_u8(bytes + 1, case.word(1) as u8);
            vec![bytes, bytes + 1]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_grow_storage() {
    Diff::new(entry!(0x0044_a8d0, debug_string::grow_storage(u32, u32, bool) -> bool))
        .ob()
        .inputs(&[
            Input::Of(OB_PICK),
            Input::Of(&[0, 1, 3, 15, 16, 31, 32, 0x40, 0xffff_ffff]),
            // Trim: no, yes, and a word whose low byte is 0.
            Input::Of(&[0, 1, 0x100]),
        ])
        .expect_stops(|case| case.word(1) == 0xffff_ffff)
        .setup(|e, case| {
            ob_world(e);
            let this = ob_string(e, OB_TEXTS[case.word(0) as usize]);
            vec![this, case.word(1), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_characters() {
    Diff::new(entry!(0x0044_a970, debug_string::string_characters(u32) -> u32))
        .ob_own(0x0044_a970)
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_max_size() {
    Diff::new(entry!(0x0044_a9d0, debug_string::string_max_size(u32) -> u32))
        .ob_own(0x0044_a9d0)
        .inputs(&[Input::Of(OB_PICK)])
        .setup(|e, case| {
            ob_world(e);
            vec![ob_string(e, OB_TEXTS[case.word(0) as usize])]
        })
        .run()
        .assert_same();
}

#[test]
fn ob_string_copy_to_new_storage() {
    Diff::new(entry!(
        0x0044_aa10,
        debug_string::copy_to_new_storage(u32, u32, u32) -> u32
    ))
    .ob()
    .inputs(&[
        // The strings, and (4) the heap one with a reserve too big for half again to fit.
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 0x10, 0x12, 0x20, 0x41, 0xffff_fff0, 0xffff_fff5]),
        // The characters kept: none, up to two, all.
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        ob_world(e);
        let pick = case.word(0).min(3) as usize;
        let this = ob_string(e, OB_TEXTS[pick]);
        if case.word(0) == 4 {
            e.mem.set_u32(this + 0x18, 0xc000_0000);
        }
        let n = OB_TEXTS[pick].len() as u32;
        let keep = [0, n.min(2), n][case.word(2) as usize];
        vec![this, case.word(1), keep]
    })
    .run()
    .assert_same();
}

#[test]
fn ob_string_holds() {
    Diff::new(entry!(0x0044_ab90, debug_string::string_holds(u32, u32) -> bool))
        .ob_own(0x0044_ab90)
        .inputs(&[Input::Of(OB_PICK), Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            ob_world(e);
            let pick = case.word(0) as usize;
            let this = ob_string(e, OB_TEXTS[pick]);
            let start = ob_chars(e, this);
            let n = OB_TEXTS[pick].len() as u32;
            let text = match case.word(1) {
                0 => 0,
                1 => start - 1,
                2 => start,
                3 => start + n.saturating_sub(1),
                4 => start + n,
                _ => c_string(e, b"outside"),
            };
            vec![this, text]
        })
        .run()
        .assert_same();
}

/// The exceptions' base: `std::exception`'s constructor clears its two words. Its copy
/// (`00ec7944`) and destructor (`00ec79a1`), the C runtime family's, run as they are.
fn ex_world(e: &mut Engine) {
    ob_world(e);
    e.register(0x00ec_78e0, |e, a| {
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
}

/// A built `logic_error`: a vtable, the base's two words (a text it borrows, so a copy shares it)
/// and `text` as the message at +0xc.
fn ex_object(e: &mut Engine, text: &[u8]) -> u32 {
    let x = e.mem.alloc(0x28);
    e.mem.set_u32(x, 0x0101_73dc);
    e.mem.set_u32(x + 4, 0x0123_4567);
    e.mem.set_u32(x + 8, 0);
    let s = ob_string(e, text);
    copy_bytes(e, x + 0xc, s, 0x1c);
    x
}

/// The exceptions' cases: a fresh object and a message, or a built one and flags.
trait ExCases {
    fn ex_message(self) -> Diff;
    fn ex_built(self, with_flags: bool) -> Diff;
    fn ex_copy(self) -> Diff;
}

impl ExCases for Diff {
    fn ex_message(self) -> Diff {
        self.ob_caller()
            .inputs(&[Input::Of(OB_PICK)])
            .setup(|e, case| {
                ex_world(e);
                let this = ob_garbage(e, 0x28);
                vec![this, ob_string(e, OB_TEXTS[case.word(0) as usize])]
            })
    }
    /// A built object, and the flags when `with_flags`.
    fn ex_built(self, with_flags: bool) -> Diff {
        let inputs: &[Input] = if with_flags {
            &[Input::Of(OB_PICK), Input::Of(WORDS)]
        } else {
            &[Input::Of(OB_PICK)]
        };
        self.ob_caller().inputs(inputs).setup(move |e, case| {
            ex_world(e);
            let this = ex_object(e, OB_TEXTS[case.word(0) as usize]);
            if with_flags {
                vec![this, case.word(1)]
            } else {
                vec![this]
            }
        })
    }
    fn ex_copy(self) -> Diff {
        self.ob_caller()
            .inputs(&[Input::Of(OB_PICK)])
            .setup(|e, case| {
                ex_world(e);
                let this = ob_garbage(e, 0x28);
                vec![this, ex_object(e, OB_TEXTS[case.word(0) as usize])]
            })
    }
}

#[test]
fn ex_length_error_construct() {
    Diff::new(entry!(0x0044_a2e0, std_exceptions::length_error_construct(u32, u32) -> u32))
        .ex_message()
        .run()
        .assert_same();
}

#[test]
fn ex_logic_error_construct() {
    Diff::new(entry!(0x0044_a310, std_exceptions::logic_error_construct(u32, u32) -> u32))
        .ex_message()
        .run()
        .assert_same();
}

#[test]
fn ex_logic_error_what() {
    Diff::new(entry!(0x0044_a380, std_exceptions::logic_error_what(u32) -> u32))
        .ex_built(false)
        .run()
        .assert_same();
}

#[test]
fn ex_logic_error_deleting_destructor() {
    Diff::new(
        entry!(0x0044_a3a0, std_exceptions::logic_error_deleting_destructor(u32, u32) -> u32),
    )
    .ex_built(true)
    .run()
    .assert_same();
}

#[test]
fn ex_logic_error_destruct() {
    Diff::new(entry!(
        0x0044_a3d0,
        std_exceptions::logic_error_destruct(u32)
    ))
    .ex_built(false)
    .run()
    .assert_same();
}

#[test]
fn ex_length_error_destruct() {
    Diff::new(entry!(
        0x0044_a400,
        std_exceptions::length_error_destruct(u32)
    ))
    .ex_built(false)
    .run()
    .assert_same();
}

#[test]
fn ex_length_error_deleting_destructor() {
    Diff::new(
        entry!(0x0044_a420, std_exceptions::length_error_deleting_destructor(u32, u32) -> u32),
    )
    .ex_built(true)
    .run()
    .assert_same();
}

#[test]
fn ex_logic_error_copy() {
    Diff::new(entry!(0x0044_a450, std_exceptions::logic_error_copy(u32, u32) -> u32))
        .ex_copy()
        .run()
        .assert_same();
}

#[test]
fn ex_length_error_copy() {
    Diff::new(entry!(0x0044_a9a0, std_exceptions::length_error_copy(u32, u32) -> u32))
        .ex_copy()
        .run()
        .assert_same();
}

#[test]
fn ex_bad_alloc_copy() {
    Diff::new(entry!(0x0044_dd10, std_exceptions::bad_alloc_copy(u32, u32) -> u32))
        .ex_copy()
        .run()
        .assert_same();
}

/// The vector's members its typed code does in place (`max_size` and the allocator's): left out of
/// the translation's calls in every test of the vector but each one's own.
const WV_OWN: &[u32] = &[0x0044_a2c0, 0x0044_abf0];

/// The vector's world: the string world, and doubles for the checked iterators (an iterator is its
/// vector and its element), the elements' move (words copied down, the new end answered), their
/// destruction, the base's constructor and destructor, `_Tidy`, the length error and the array
/// allocation (a heap block of up to 64 words).
fn wv_world(e: &mut Engine) {
    ob_world(e);
    fn iterator(e: &mut Engine, at: u32, vector: u32, element: u32) {
        e.mem.set_u32(at, vector);
        e.mem.set_u32(at + 4, element);
    }
    e.register(0x0065_e000, |e, a| {
        iterator(e, a[0], a[2], a[1]);
        ret(a[0])
    });
    e.register(0x0065_ded0, |e, a| {
        iterator(e, a[1], a[0], a[3]);
        ret(a[1])
    });
    e.register(0x0065_f550, |e, a| {
        let last = e.mem.u32(a[0] + 0x10);
        iterator(e, a[1], a[0], last);
        ret(a[1])
    });
    e.register(0x0065_dfd0, |e, a| {
        ret(u32::from(e.mem.u32(a[0] + 4) != e.mem.u32(a[1] + 4)))
    });
    e.register(0x0044_d600, |e, a| {
        let (from, to, destination) = (a[0], a[1], a[2]);
        let n = to.saturating_sub(from) / 4;
        for i in 0..n {
            let word = e.mem.u32(from + 4 * i);
            e.mem.set_u32(destination + 4 * i, word);
        }
        ret(destination + 4 * n)
    });
    e.register(0x0065_f2b0, |_, _| ret(0));
    e.register(0x0065_d3a0, |e, a| {
        e.mem.set_u32(a[0], 0x7a7a_0000 ^ (a[1] & 0xffff));
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(0x0065_cfb0, |e, a| {
        e.mem.set_u32(a[0], 0);
        ret(0)
    });
    e.register(0x0065_f240, |e, a| {
        for at in [0xc, 0x10, 0x14] {
            e.mem.set_u32(a[0] + at, 0);
        }
        ret(0)
    });
    e.register(0x0065_f640, |_, _| ret(0));
    e.register(0x0044_d670, |e, a| {
        ret(e.mem.alloc(4 * a[0].clamp(1, 0x40)))
    });
}

/// A word vector of `count` elements in storage for 8, each element its index plus one times 0x11.
fn wv_vector(e: &mut Engine, count: u32) -> u32 {
    let v = ob_garbage(e, 0x18);
    let storage = e.mem.alloc(8 * 4);
    for i in 0..count {
        e.mem.set_u32(storage + 4 * i, 0x11 * (i + 1));
    }
    e.mem.set_u32(v + 0xc, storage);
    e.mem.set_u32(v + 0x10, storage + 4 * count);
    e.mem.set_u32(v + 0x14, storage + 32);
    v
}

/// [`wv_world`]'s cases, the vector's in-place members but `own` left out.
fn wv_cases(d: Diff, own: u32) -> Diff {
    let others: Vec<u32> = WV_OWN.iter().copied().filter(|a| *a != own).collect();
    d.ob().ignore_calls(&others)
}

trait WvCases {
    fn wv(self) -> Diff;
    fn wv_own(self, own: u32) -> Diff;
    fn wv_vector(self) -> Diff;
}

impl WvCases for Diff {
    fn wv(self) -> Diff {
        wv_cases(self, 0)
    }
    fn wv_own(self, own: u32) -> Diff {
        wv_cases(self, own)
    }
    /// A vector of 0, 1, 3 or 8 elements, the one word.
    fn wv_vector(self) -> Diff {
        wv_cases(self, 0)
            .inputs(&[Input::Of(&[0, 1, 3, 8])])
            .setup(|e, case| {
                wv_world(e);
                vec![wv_vector(e, case.word(0))]
            })
    }
}

#[test]
fn wv_vector_construct() {
    Diff::new(entry!(0x0044_9fd0, word_vector::word_vector_construct(u32) -> u32))
        .wv()
        .setup(|e, _| {
            wv_world(e);
            vec![ob_garbage(e, 0x18)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_vector_destruct() {
    Diff::new(entry!(0x0044_a040, word_vector::word_vector_destruct(u32)))
        .wv_vector()
        .run()
        .assert_same();
}

#[test]
fn wv_vector_clear() {
    Diff::new(entry!(0x0044_a0a0, word_vector::word_vector_clear(u32) -> u32))
        .wv_vector()
        .run()
        .assert_same();
}

#[test]
fn wv_vector_begin() {
    Diff::new(entry!(0x0044_a170, word_vector::word_vector_begin(u32, u32) -> u32))
        .wv()
        .inputs(&[Input::Of(&[0, 1, 3, 8])])
        .setup(|e, case| {
            wv_world(e);
            let v = wv_vector(e, case.word(0));
            vec![v, ob_garbage(e, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_vector_erase() {
    Diff::new(entry!(
        0x0044_a1a0,
        word_vector::word_vector_erase(u32, u32, u32, u32, u32, u32) -> u32
    ))
    .wv()
    .inputs(&[
        Input::Of(&[0, 1, 3, 8]),
        // The range's first and last elements (cut to the end).
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 3, 8]),
    ])
    .setup(|e, case| {
        wv_world(e);
        let count = case.word(0);
        let v = wv_vector(e, count);
        let storage = e.mem.u32(v + 0xc);
        let first = storage + 4 * case.word(1).min(count);
        let last = storage + 4 * case.word(2).min(count).max(case.word(1).min(count));
        vec![v, ob_garbage(e, 8), v, first, v, last]
    })
    .run()
    .assert_same();
}

#[test]
fn wv_vector_buy() {
    Diff::new(entry!(0x0044_a240, word_vector::word_vector_buy(u32, u32) -> bool))
        .wv()
        .inputs(&[Input::Of(&[0, 1, 3, 0x3fff_ffff, 0x4000_0000, 0xffff_ffff])])
        .setup(|e, case| {
            wv_world(e);
            vec![wv_vector(e, 2), case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_vector_max_size() {
    Diff::new(entry!(0x0044_a2c0, word_vector::word_vector_max_size(u32) -> u32))
        .wv_own(0x0044_a2c0)
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            wv_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_word_allocator_allocate() {
    Diff::new(entry!(0x0044_abd0, word_vector::word_allocator_allocate(u32, u32) -> u32))
        .wv()
        .inputs(&[
            Input::Of(WORDS),
            Input::Of(&[0, 1, 3, 0x3fff_ffff, 0x4000_0000, 0xffff_ffff]),
        ])
        .setup(|e, case| {
            wv_world(e);
            vec![case.word(0), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_word_allocator_max_size() {
    Diff::new(entry!(0x0044_abf0, word_vector::word_allocator_max_size(u32) -> u32))
        .wv_own(0x0044_abf0)
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            wv_world(e);
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn wv_copy_word() {
    Diff::new(entry!(0x0044_ac20, word_vector::copy_one_word(u32, u32)))
        .wv()
        .inputs(&[Input::Of(WORDS)])
        .setup(|e, case| {
            wv_world(e);
            let words = e.mem.alloc(8);
            e.mem.set_u32(words, 0x5151_5151);
            e.mem.set_u32(words + 4, case.word(0));
            vec![words, words + 4]
        })
        .run()
        .assert_same();
}

#[test]
fn qm_release_task() {
    Diff::new(entry!(0x0044_dd60, queued_maps::release_task(u32)))
        .forms()
        .goes_by_address(&[0x0040_19a0])
        // The count before: the last reference, none, two, the top bit.
        .inputs(&[Input::Of(&[1, 0, 2, 0x8000_0000])])
        .setup(|e, case| {
            world(e);
            // InterlockedDecrement, as the import does it.
            e.register(0x00fd_f1c4, |e, a| {
                let n = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], n);
                ret(n)
            });
            e.mem.set_u32(VTABLE, VT_FN);
            let task = e.mem.alloc(0x20);
            e.mem.set_u32(task, VTABLE);
            e.mem.set_u32(task + 8, case.word(0));
            vec![task]
        })
        .run()
        .assert_same();
}

#[test]
fn qm_iterator_flag_set() {
    Diff::new(entry!(0x0044_de20, queued_maps::iterator_flag_set(u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2, 0xfe, 0xff])])
        .setup(|e, case| {
            world(e);
            let iterator = e.mem.alloc(0x10);
            e.mem.set_u8(iterator + 0xc, case.word(0) as u8);
            vec![iterator]
        })
        .run()
        .assert_same();
}

// A package's flag accessors (`run_0067a1b0`) and `TESPackage`'s first functions (`package.rs`).

/// The flag words the package tests pick: the flags (+0x1c) and, turned, the behaviour and specific
/// flags (+0x22, +0x24).
/// With the bit-index words (0x5555_5555, 0x3333_3333, 0x0f0f_0f0f, 0x00ff_00ff, 0x0000_ffff) every
/// bit reads differently across them, so a getter or setter of a neighbouring bit shows.
const PF_WORDS: &[u32] = &[
    0,
    0xffff_ffff,
    0x0f0f_0f0f,
    0xf0f0_f0f0,
    0x1cfe_3000,
    0xe301_cfff,
    0x5555_5555,
    0x3333_3333,
    0x00ff_00ff,
    0x0000_ffff,
];
/// A setter's word: the setters read its low byte.
const PF_BYTES: &[u32] = &[0, 1, 0x80, 0xff, 0x100];
/// The package types: none, the plain ones, the data types, the dialogue and use weapon types.
const PF_TYPES: &[u32] = &[
    0xff, 0, 1, 2, 3, 4, 7, 8, 9, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x1c,
];
const PF_SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7];
/// The data objects' vtable (slot 0 their deleting destructor's double) and that double.
const PF_DATA_VTABLE: u32 = 0x0300_7c00;
const PF_FN: u32 = 0x00ff_9000;
/// A package's reference count (its last word), from the seed.
const PF_COUNT_AT: u32 = 0x7c;
/// The subclasses' constructors `CreatePackage` calls by address.
const PF_SUBCLASSES: [u32; 7] = [
    0x009e_dbc0,
    0x0097_d3a0,
    0x009e_c5d0,
    0x009f_0e00,
    0x009f_91b0,
    0x009f_72f0,
    0x009e_d030,
];

/// The one-line bodies of other classes the package functions do in place (see their module
/// comments): left out of the translations' calls, with no double.
const PF_IN_PLACE: &[u32] = &[
    0x0041_ca90, // a package's type
    0x0055_b980, // its location
    0x0067_1d10, // its target
    0x0096_11e0, // its procedure type
    0x0084_e3a0, // the form's id
    0x0046_9860, // the created-id test
    0x0051_9b00, // a target's type
    0x0044_ddc0, // its value
    0x0067_ff70, // its constructor
    0x0067_8ca0, // a location's type
    0x0067_f030, // its constructor
    0x0044_1b00, // the flag 0x0020_0000's getter
    0x0067_33e0, // the word at +0x48's getter
    0x0067_3400, // and setter
    0x0040_13e0, // a form's flag 8 test
    0x0087_eaa0, // a package's conditions
    0x005f_36f0, // its idle collection
    0x0041_fd00, // an event action's kind setter
    0x0068_0020, // a target's reference
    0x0084_d030, // its radius (a float)
    0x0048_3710, // the empty destructor of a stack schedule (left out)
    0x0067_8cc0, // the schedule's day of the week (the family's own, which its setter's
    0x0067_8ce0, // translation calls), its date
    0x0067_fdb0, // and their setters
    0x0067_fdd0,
    0x0067_fdf0,
    0x0054_07b0, // the schedule's month setter
    0x0086_a460, // its hour
    0x0072_6070, // its duration
    0x0067_ad20, // `TESPackageData`'s constructor (the family's, done in place by the data
                 // classes' constructors, whose translations call it)
];
/// The family's own bodies its callers do in place (one-line flag tests and setters, the second
/// location's read): listed only in the callers' tests.
const PF_OWN_IN_PLACE: &[u32] = &[
    0x0067_4d20,
    0x0067_1a20,
    0x0067_1a70,
    0x0067_1ad0,
    0x0067_1b30,
    0x0067_1b90,
    0x0067_1bf0,
    0x0067_1c50,
    0x0067_1cb0,
    0x0067_2dd0,
    0x0067_3890,
];

/// The flag accessors the copy (`0067a1b0`) does in place: listed only in its test.
const PF_ACCESSORS: &[u32] = &[
    0x0067_a380,
    0x0067_a3a0,
    0x0067_a3f0,
    0x0067_a410,
    0x0067_a460,
    0x0067_a480,
    0x0067_a4a0,
    0x0067_a4f0,
    0x0067_a510,
    0x0067_a560,
    0x0067_a580,
    0x0067_a5d0,
    0x0067_a5f0,
    0x0067_a640,
    0x0067_a690,
    0x0067_a6b0,
    0x0067_a700,
    0x0067_a720,
    0x0067_a770,
    0x0067_a790,
    0x0067_a7e0,
    0x0067_a800,
    0x0067_a850,
    0x0067_a870,
    0x0067_a8d0,
    0x0067_a8f0,
    0x0067_a950,
    0x0067_a970,
    0x0067_a9d0,
    0x0067_a9f0,
    0x0067_aa50,
    0x0067_aa70,
    0x0067_aad0,
    0x0067_aaf0,
    0x0067_ab50,
    0x0067_ab70,
    0x0067_abd0,
    0x0067_abf0,
    0x0067_ac50,
    0x0067_ac70,
];

/// The package functions' callees by address, as doubles that leave a mark: the type table, the
/// data objects' deleting destructor, the location's and target's deleting destructors, copies and
/// type setter, the use weapon data's and the subclasses' constructors, the assert, and the place
/// functions' world (`GetAcquireRadius` takes the own location's radius).
fn pf_doubles(e: &mut Engine) {
    e.map(0x0119_b000, 0x1000);
    // The dialogue data's starting `fFov` (100.0), which its constructor reads.
    e.map(0x0101_6000, 0x1000);
    e.mem.set_u32(0x0101_6410, 0x42c8_0000);
    for k in 0..0x400 {
        e.mem.set_u32(0x0119_b000 + 4 * k, 0x0101_0000 + k);
    }
    e.mem.set_u32(PF_DATA_VTABLE, PF_FN);
    e.register(PF_FN, |e, a| {
        e.mem.set_u32(a[0], 0x0dea_d000 | a[1]);
        ret(a[0])
    });
    e.register(0x0067_0b30, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xdead_0000 | a[1]);
        ret(a[0])
    });
    e.register(0x0067_f4d0, |e, a| {
        for k in 0..3 {
            let w = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w ^ a[2] ^ 0x0101);
        }
        ret(a[0])
    });
    e.register(0x007b_3fa0, |e, a| {
        e.mem.set_u32(a[0] + 0xc, 0xdead_0000 | a[1]);
        ret(a[0])
    });
    e.register(0x0067_caa0, |e, a| {
        e.mem.set_u32(a[0], PF_DATA_VTABLE);
        e.mem.set_u32(a[0] + 8, 0);
        ret(a[0])
    });
    for constructor in PF_SUBCLASSES {
        e.register(constructor, |e, a| {
            e.mem.set_u32(a[0], VTABLE);
            e.mem.set_u8(a[0] + 0x20, 0xff);
            for at in [0x24, 0x28, 0x2c, 0x30] {
                e.mem.set_u32(a[0] + at, 0);
            }
            ret(a[0])
        });
    }
    e.register(0x00aa_fb90, |_, _| ret(0));
    // The place functions' world: `GetAcquireRadius` reaches the own location's radius (`00676280`).
    pl_doubles(e);
}

fn pf_world(e: &mut Engine) {
    world(e);
    // The exe's 0.0 the acquire radius is compared with.
    e.map(0x0101_2000, 0x1000);
    e.mem.set_f64(0x0101_2060, 0.0);
    pf_doubles(e);
}

/// A location (`PackageLocation`, 0xc bytes): its type byte from `seed`.
fn pf_location(e: &mut Engine, seed: u32) -> u32 {
    let l = e.mem.alloc(0xc);
    let kind = pick(seed, 20, &[0u32, 3, 7, 0xff]);
    e.mem.set_u32(l, kind);
    e.mem.set_u32(l + 4, mix(seed, 21));
    // The types 0 and 3 resolve to the reference at +8 (`00676280`): none here.
    let held = if kind == 0 || kind == 3 {
        0
    } else {
        mix(seed, 22)
    };
    e.mem.set_u32(l + 8, held);
    l
}

/// A target (`PackageTarget`, 0x10 bytes): its type byte, value and radius from `seed`.
fn pf_target(e: &mut Engine, seed: u32) -> u32 {
    let t = e.mem.alloc(0x10);
    e.mem.set_u32(t, pick(seed, 23, &[0u32, 1, 2, 3]));
    e.mem.set_u32(t + 4, mix(seed, 24));
    e.mem.set_u32(
        t + 8,
        pick(seed, 25, &[0, 5, 0xffff_ffff, 0x8000_0000, 0x7fff_ffff]),
    );
    e.mem.set_u32(
        t + 0xc,
        pick(
            seed,
            26,
            &[
                0,
                0x4020_0000,
                0xbf80_0000,
                0x7f80_0001,
                0x7fc0_0000,
                0x8000_0000,
                1,
            ],
        ),
    );
    t
}

/// A package of type `kind`, the rest from `seed`: its id (created or not), procedure type, flag
/// words, a data object (each of its three location words a location or none, its bytes), a
/// location, a target and the count `00676280`'s double answers.
fn pf_package(e: &mut Engine, kind: u32, seed: u32) -> u32 {
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u8(p + 4, PACKAGE_FORM_TYPE);
    e.mem.set_u32(
        p + 0xc,
        pick(
            seed,
            1,
            &[0x0001_2345, 0xff00_0000, 0xfeff_ffff, 0xff12_3456],
        ),
    );
    e.mem.set_u32(
        p + PK_PROCEDURE,
        pick(seed, 2, &[0xffff_ffff, 0x1c, 2, 3, 0x1a, 5]),
    );
    e.mem.set_u32(p + PK_FLAGS, pick(seed, 3, PF_WORDS));
    e.mem
        .set_u32(p + 0x22, pick(seed, 4, PF_WORDS).rotate_left(5));
    e.mem.set_u8(p + 0x20, kind as u8);
    if pick(seed, 5, &[0, 1, 1]) != 0 {
        let data = e.mem.alloc(0x24);
        e.mem.set_u32(data, PF_DATA_VTABLE);
        for (k, at) in [(6, 4), (7, 8), (8, 0xc)] {
            let location = if pick(seed, k, &[0, 1, 1]) != 0 {
                pf_location(e, seed ^ k)
            } else {
                0
            };
            e.mem.set_u32(data + at, location);
        }
        e.mem.set_u32(data + 0x10, mix(seed, 9));
        e.mem.set_u32(data + 0x18, mix(seed, 10));
        e.mem.set_u32(p + 0x28, data);
    }
    if pick(seed, 11, &[0, 1, 1]) != 0 {
        let location = pf_location(e, seed ^ 0x11);
        e.mem.set_u32(p + 0x2c, location);
    }
    if pick(seed, 12, &[0, 1, 1]) != 0 {
        let target = pf_target(e, seed);
        e.mem.set_u32(p + PK_TARGET_AT, target);
    }
    e.mem.set_u32(
        p + PF_COUNT_AT,
        pick(seed, 13, &[0, 7, 0x0100_0001, 0xffff_ffff, 0x8000_0001]),
    );
    p
}

/// A package holding only flag words: the flags `word`, the behaviour and specific flags turned.
fn pf_flags(e: &mut Engine, word: u32) -> u32 {
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p + PK_FLAGS, word);
    e.mem.set_u32(p + 0x22, word.rotate_left(5));
    p
}

/// The package functions' shared cases, as steps of the `Diff` chain.
trait PfCases {
    fn pf(self) -> Diff;
    fn pf_caller(self) -> Diff;
    fn pf_getter(self) -> Diff;
    fn pf_setter(self) -> Diff;
    fn pf_packages(self) -> Diff;
    fn pf_packages_and(self, words: &'static [u32]) -> Diff;
    fn pf_packages_and_location(self) -> Diff;
}

impl PfCases for Diff {
    fn pf(self) -> Diff {
        self.forms()
            .ignore_calls(PF_IN_PLACE)
            .ignore_calls(TG_IN_PLACE)
            .ignore_calls(TG_OWN_IN_PLACE)
    }
    fn pf_caller(self) -> Diff {
        self.pf().ignore_calls(PF_OWN_IN_PLACE)
    }
    /// A flag getter: each flag word.
    fn pf_getter(self) -> Diff {
        self.pf().inputs(&[Input::Of(PF_WORDS)]).setup(|e, case| {
            world(e);
            vec![pf_flags(e, case.word(0))]
        })
    }
    /// A flag setter: each flag word and byte.
    fn pf_setter(self) -> Diff {
        self.pf()
            .inputs(&[Input::Of(PF_WORDS), Input::Of(PF_BYTES)])
            .setup(|e, case| {
                world(e);
                vec![pf_flags(e, case.word(0)), case.word(1)]
            })
    }
    /// A package of each type.
    fn pf_packages(self) -> Diff {
        self.pf()
            .inputs(&[Input::Of(PF_TYPES), Input::Of(PF_SEEDS)])
            .setup(|e, case| {
                pf_world(e);
                vec![pf_package(e, case.word(0), case.word(1))]
            })
    }
    /// A package of each type and one of `words`.
    fn pf_packages_and(self, words: &'static [u32]) -> Diff {
        self.pf()
            .max_cases(1024)
            .inputs(&[Input::Of(PF_TYPES), Input::Of(PF_SEEDS), Input::Of(words)])
            .setup(|e, case| {
                pf_world(e);
                vec![pf_package(e, case.word(0), case.word(1)), case.word(2)]
            })
    }
    /// A package of each type and a location or target to set (none, or a new one).
    fn pf_packages_and_location(self) -> Diff {
        self.pf()
            .inputs(&[Input::Of(PF_TYPES), Input::Of(PF_SEEDS), Input::Flag])
            .setup(|e, case| {
                pf_world(e);
                let p = pf_package(e, case.word(0), case.word(1));
                let source = if case.word(2) != 0 {
                    pf_target(e, case.word(1) ^ 0x55)
                } else {
                    0
                };
                vec![p, source]
            })
    }
}

#[test]
fn pf_copy_flags_from() {
    Diff::new(entry!(
        0x0067_a1b0,
        package_flags::copy_flags_from(u32, u32)
    ))
    .pf_caller()
    .ignore_calls(PF_ACCESSORS)
    .inputs(&[Input::Of(PF_WORDS), Input::Of(PF_WORDS), Input::Flag])
    .setup(|e, case| {
        world(e);
        let this = pf_flags(e, case.word(0));
        e.mem.set_u32(this + 0x48, 0x1111_2222);
        let source = if case.word(2) != 0 {
            this
        } else {
            let source = pf_flags(e, case.word(1));
            e.mem.set_u32(source + 0x48, 0x3333_4444);
            source
        };
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_1000() {
    Diff::new(entry!(0x0067_a380, package_flags::pack_flag_1000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_1000() {
    Diff::new(entry!(
        0x0067_a3a0,
        package_flags::set_pack_flag_1000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_400000() {
    Diff::new(entry!(0x0067_a3f0, package_flags::pack_flag_400000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_400000() {
    Diff::new(entry!(
        0x0067_a410,
        package_flags::set_pack_flag_400000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_800000() {
    Diff::new(entry!(0x0067_a460, package_flags::pack_flag_800000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_2000() {
    Diff::new(entry!(0x0067_a480, package_flags::pack_flag_2000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_2000() {
    Diff::new(entry!(
        0x0067_a4a0,
        package_flags::set_pack_flag_2000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_20000() {
    Diff::new(entry!(0x0067_a4f0, package_flags::pack_flag_20000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_20000() {
    Diff::new(entry!(
        0x0067_a510,
        package_flags::set_pack_flag_20000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_40000() {
    Diff::new(entry!(0x0067_a560, package_flags::pack_flag_40000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_40000() {
    Diff::new(entry!(
        0x0067_a580,
        package_flags::set_pack_flag_40000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_80000() {
    Diff::new(entry!(0x0067_a5d0, package_flags::pack_flag_80000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_80000() {
    Diff::new(entry!(
        0x0067_a5f0,
        package_flags::set_pack_flag_80000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_pack_flag_200000() {
    Diff::new(entry!(
        0x0067_a640,
        package_flags::set_pack_flag_200000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_100000() {
    Diff::new(entry!(0x0067_a690, package_flags::pack_flag_100000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_100000() {
    Diff::new(entry!(
        0x0067_a6b0,
        package_flags::set_pack_flag_100000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_4000000() {
    Diff::new(entry!(0x0067_a700, package_flags::pack_flag_4000000(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_4000000() {
    Diff::new(entry!(
        0x0067_a720,
        package_flags::set_pack_flag_4000000(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_8000000_clear() {
    Diff::new(entry!(0x0067_a770, package_flags::pack_flag_8000000_clear(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_8000000_clear() {
    Diff::new(entry!(
        0x0067_a790,
        package_flags::set_pack_flag_8000000_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_pack_flag_10000000_clear() {
    Diff::new(entry!(0x0067_a7e0, package_flags::pack_flag_10000000_clear(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_10000000_clear() {
    Diff::new(entry!(
        0x0067_a800,
        package_flags::set_pack_flag_10000000_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_1() {
    Diff::new(entry!(0x0067_a850, package_flags::behavior_flag_1(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_1() {
    Diff::new(entry!(
        0x0067_a870,
        package_flags::set_behavior_flag_1(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_2() {
    Diff::new(entry!(0x0067_a8d0, package_flags::behavior_flag_2(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_2() {
    Diff::new(entry!(
        0x0067_a8f0,
        package_flags::set_behavior_flag_2(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_4() {
    Diff::new(entry!(0x0067_a950, package_flags::behavior_flag_4(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_4() {
    Diff::new(entry!(
        0x0067_a970,
        package_flags::set_behavior_flag_4(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_8() {
    Diff::new(entry!(0x0067_a9d0, package_flags::behavior_flag_8(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_8() {
    Diff::new(entry!(
        0x0067_a9f0,
        package_flags::set_behavior_flag_8(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_10() {
    Diff::new(entry!(0x0067_aa50, package_flags::behavior_flag_10(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_10() {
    Diff::new(entry!(
        0x0067_aa70,
        package_flags::set_behavior_flag_10(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_20() {
    Diff::new(entry!(0x0067_aad0, package_flags::behavior_flag_20(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_20() {
    Diff::new(entry!(
        0x0067_aaf0,
        package_flags::set_behavior_flag_20(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_40() {
    Diff::new(entry!(0x0067_ab50, package_flags::behavior_flag_40(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_40() {
    Diff::new(entry!(
        0x0067_ab70,
        package_flags::set_behavior_flag_40(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_80() {
    Diff::new(entry!(0x0067_abd0, package_flags::behavior_flag_80(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_80() {
    Diff::new(entry!(
        0x0067_abf0,
        package_flags::set_behavior_flag_80(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_behavior_flag_100() {
    Diff::new(entry!(0x0067_ac50, package_flags::behavior_flag_100(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_behavior_flag_100() {
    Diff::new(entry!(
        0x0067_ac70,
        package_flags::set_behavior_flag_100(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_type_table_entry() {
    Diff::new(entry!(0x0067_acd0, package_flags::type_table_entry(u32) -> u32))
        .pf()
        .inputs(&[Input::Of(&[0, 1, 2, 0x7f, 0x80, 0xff])])
        .setup(|e, case| {
            pf_world(e);
            let p = pf_flags(e, 0);
            e.mem.set_u8(p + 0x20, case.word(0) as u8);
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_construct() {
    Diff::new(entry!(0x0067_07c0, package::construct(u32) -> u32))
        .pf()
        .inputs(&[Input::Of(&[0, 5])])
        .setup(|e, case| {
            ob_world(e);
            pf_doubles(e);
            e.mem.set_u32(FORM_COUNT, case.word(0));
            e.mem.set_u8(0x011c_54b8, 1);
            vec![ob_garbage(e, 0x80)]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_reset() {
    Diff::new(entry!(0x0067_09d0, package::reset(u32)))
        .pf_packages()
        .run()
        .assert_same();
}

/// The types `CreatePackage` is given: each arm, the ones that build nothing, and one past them.
const PF_CREATED_TYPES: &[u32] = &[
    0xffff_ffff,
    0,
    1,
    3,
    9,
    0xc,
    0xf,
    0x10,
    0x11,
    0x12,
    0x15,
    0x16,
    0x17,
    0x18,
    0x1c,
    0x27,
    0x28,
    0x7f,
];

#[test]
fn pf_create_package() {
    Diff::new(entry!(0x0067_0b90, package::create_package(i32) -> u32))
        .pf_caller()
        .inputs(&[
            Input::Of(PF_CREATED_TYPES),
            Input::Flag,
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            ob_world(e);
            pf_doubles(e);
            e.mem.set_u32(FORM_COUNT, 5);
            e.mem.set_u8(0x011c_54b8, 1);
            e.mem.set_u32(NEW_FAILS, case.word(1));
            // JIP LN installed (1: its H16 seam answers nothing, 2: the 0x18c size it patches in).
            if case.word(2) != 0 {
                e.set_jip_patches(engine_core::extend::jip_patches::INSTALLED);
            }
            if case.word(2) == 2 {
                e.on_site_for_test(0x0067_0c30, |_, _| Some(0x18c));
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_40() {
    Diff::new(entry!(0x0067_0ed0, package::pack_flag_40(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_10() {
    Diff::new(entry!(0x0067_0ef0, package::pack_flag_10(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_80() {
    Diff::new(entry!(0x0067_0f10, package::pack_flag_80(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_20() {
    Diff::new(entry!(0x0067_0f40, package::pack_flag_20(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_pack_flag_100() {
    Diff::new(entry!(0x0067_0f60, package::pack_flag_100(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_once_per_day() {
    Diff::new(entry!(0x0067_0f90, package::once_per_day(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

/// The new types `SetPackType` is given: every type its tables name, 0x11 (counted as 0) and one past them.
const PF_NEW_TYPES: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 0xa, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x1c, 0x20,
];

#[test]
fn pf_set_pack_type() {
    Diff::new(entry!(0x0067_0fc0, package::set_pack_type(u32, i32)))
        .pf_caller()
        .max_cases(2560)
        .inputs(&[
            Input::Of(PF_TYPES),
            Input::Of(PF_SEEDS),
            Input::Of(PF_NEW_TYPES),
        ])
        .setup(|e, case| {
            pf_world(e);
            vec![pf_package(e, case.word(0), case.word(1)), case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_type_without_memory() {
    Diff::new(entry!(0x0067_0fc0, package::set_pack_type(u32, i32)))
        .pf_caller()
        .inputs(&[Input::Of(&[1, 2, 8, 0xd, 0xf, 0x10])])
        .setup(|e, case| {
            pf_world(e);
            let p = pf_package(e, 0xff, 3);
            e.mem.set_u32(p + 0x28, 0);
            e.mem.set_u32(NEW_FAILS, 1);
            vec![p, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_set_pack_flag_800000() {
    Diff::new(entry!(0x0067_1a20, package::set_pack_flag_800000(u32, u8)))
        .pf_setter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_specific_flag_40() {
    Diff::new(entry!(0x0067_1a70, package::set_specific_flag_40(u32, u8)))
        .pf_setter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_specific_flag_1_clear() {
    Diff::new(entry!(
        0x0067_1ad0,
        package::set_specific_flag_1_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_specific_flag_2_clear() {
    Diff::new(entry!(
        0x0067_1b30,
        package::set_specific_flag_2_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_specific_flag_4_clear() {
    Diff::new(entry!(
        0x0067_1b90,
        package::set_specific_flag_4_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_specific_flag_8_clear() {
    Diff::new(entry!(
        0x0067_1bf0,
        package::set_specific_flag_8_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_specific_flag_10_clear() {
    Diff::new(entry!(
        0x0067_1c50,
        package::set_specific_flag_10_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_specific_flag_20_clear() {
    Diff::new(entry!(
        0x0067_1cb0,
        package::set_specific_flag_20_clear(u32, u8)
    ))
    .pf_setter()
    .run()
    .assert_same();
}

#[test]
fn pf_set_location() {
    Diff::new(entry!(0x0067_1d30, package::set_location(u32, u32)))
        .pf_packages_and_location()
        .run()
        .assert_same();
}

#[test]
fn pf_set_second_location() {
    Diff::new(entry!(0x0067_1e10, package::set_second_location(u32, u32)))
        .pf_packages_and_location()
        .run()
        .assert_same();
}

#[test]
fn pf_dialogue_say_to() {
    Diff::new(entry!(0x0067_2710, package::dialogue_say_to(u32) -> u8))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_dialogue_topic() {
    Diff::new(entry!(0x0067_2760, package::dialogue_topic(u32) -> u32))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_dialogue_do_not_control_target() {
    Diff::new(entry!(0x0067_27b0, package::dialogue_do_not_control_target(u32) -> u8))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_dialogue_no_headtrack() {
    Diff::new(entry!(0x0067_2800, package::dialogue_no_headtrack(u32) -> u8))
        .pf_packages()
        .run()
        .assert_same();
}

/// The `fFov` words the dialogue tests pick: 1.5, -0.0, a signalling and a quiet NaN.
const PF_FOVS: &[u32] = &[0x3fc0_0000, 0x8000_0000, 0x7f80_0001, 0x7fc0_0000];

#[test]
fn pf_dialogue_fov() {
    Diff::new(entry!(0x0067_2850, package::dialogue_fov(u32) -> f32))
        .pf_packages_and(PF_FOVS)
        .setup(|e, case| {
            pf_world(e);
            let p = pf_package(e, case.word(0), case.word(1));
            let data = e.mem.u32(p + 0x28);
            if data != 0 {
                e.mem.set_u32(data + 4, case.word(2));
            }
            vec![p]
        })
        .run()
        .assert_same();
}

/// The arguments `GetAcquireRadius`'s type 0xc count is turned by.
const PF_ARGUMENTS: &[u32] = &[0, 1, 0x8000_0000];

#[test]
fn pf_acquire_radius() {
    Diff::new(entry!(0x0067_28a0, package::acquire_radius(u32, u32, u32) -> bool))
        .pf_packages_and(PF_ARGUMENTS)
        .ignore_calls(PL_IN_PLACE)
        .setup(|e, case| {
            pf_world(e);
            let p = pf_package(e, case.word(0), case.word(1));
            let radius = e.mem.alloc(4);
            e.mem.set_u32(radius, 0xcccc_cccc);
            vec![p, case.word(2), radius]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_initial_target_count() {
    Diff::new(entry!(0x0067_2930, package::initial_target_count(u32) -> i32))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_set_dialogue_topic() {
    Diff::new(entry!(0x0067_29d0, package::set_dialogue_topic(u32, u32)))
        .pf_packages_and(&[0, 0x0101_0d00])
        .run()
        .assert_same();
}

#[test]
fn pf_set_dialogue_do_not_control_target() {
    Diff::new(entry!(
        0x0067_2aa0,
        package::set_dialogue_do_not_control_target(u32, u8)
    ))
    .pf_packages_and(PF_BYTES)
    .run()
    .assert_same();
}

#[test]
fn pf_set_dialogue_no_headtrack() {
    Diff::new(entry!(
        0x0067_2b70,
        package::set_dialogue_no_headtrack(u32, u8)
    ))
    .pf_packages_and(PF_BYTES)
    .run()
    .assert_same();
}

#[test]
fn pf_set_dialogue_fov() {
    Diff::new(entry!(0x0067_2c40, package::set_dialogue_fov(u32, f32)))
        .pf_packages_and(PF_FOVS)
        .run()
        .assert_same();
}

#[test]
fn pf_use_weapon_data() {
    Diff::new(entry!(0x0067_2d10, package::use_weapon_data(u32) -> u32))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_second_location() {
    Diff::new(entry!(0x0067_2dd0, package::second_location(u32) -> u32))
        .pf_packages()
        .run()
        .assert_same();
}

#[test]
fn pf_search_location() {
    Diff::new(entry!(0x0067_2f20, package::search_location(u32) -> u32))
        .pf_caller()
        .inputs(&[Input::Of(PF_TYPES), Input::Of(PF_SEEDS)])
        .setup(|e, case| {
            pf_world(e);
            vec![pf_package(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_set_target() {
    Diff::new(entry!(0x0067_2fc0, package::set_target(u32, u32)))
        .pf_packages_and_location()
        .run()
        .assert_same();
}

#[test]
fn pf_specific_flag_2() {
    Diff::new(entry!(0x0067_4d20, package::specific_flag_2(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_is_created() {
    Diff::new(entry!(0x0067_4d40, package::is_created(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_is_created() {
    Diff::new(entry!(0x0067_4d70, package::set_is_created(u32, u8)))
        .pf_packages_and(PF_BYTES)
        .run()
        .assert_same();
}

#[test]
fn pf_type_9_data_construct() {
    Diff::new(entry!(0x0067_acf0, package::type_9_data_construct(u32) -> u32))
        .pf_caller()
        .setup(|e, _| {
            world(e);
            vec![ob_garbage(e, 8)]
        })
        .run()
        .assert_same();
}

#[test]
fn pf_is_script_package() {
    Diff::new(entry!(0x0067_4dd0, package::is_script_package(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_script_package() {
    Diff::new(entry!(0x0067_4e00, package::set_script_package(u32, u8)))
        .pf_setter()
        .run()
        .assert_same();
}

#[test]
fn pf_is_never_to_run() {
    Diff::new(entry!(0x0067_4e40, package::is_never_to_run(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pf_set_never_run() {
    Diff::new(entry!(0x0067_4e70, package::set_never_run(u32, u32, u8)))
        .pf()
        .ignore_calls(&[0x0068_0020])
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(PF_SEEDS),
            Input::Of(PF_BYTES),
            Input::Flag,
        ])
        .setup(|e, case| {
            pf_world(e);
            let p = pf_package(e, 0, case.word(1));
            let target = e.mem.u32(p + PK_TARGET_AT);
            if target != 0 {
                e.mem.set_u8(target, case.word(0) as u8);
            }
            // The target's reference, or another.
            let reference = if case.word(3) != 0 && target != 0 {
                e.mem.u32(target + 4)
            } else {
                0x0101_0e00
            };
            vec![p, reference, case.word(2)]
        })
        .run()
        .assert_same();
}

/// `InitItem`'s world: the warning count (stepping by the case's word at each read), the
/// `InitItem`s and the location's type setter marking what they reach.
fn pf_init_world(e: &mut Engine, step: u32) {
    pf_world(e);
    e.mem.set_u32(PF_WARNINGS + 4, step);
    e.register(0x0046_e8a0, |e, _| {
        let count = e.mem.u32(PF_WARNINGS);
        let step = e.mem.u32(PF_WARNINGS + 4);
        e.mem.set_u32(PF_WARNINGS, count.wrapping_add(step));
        ret(count)
    });
    e.register(0x0067_f760, pf_mark::<0x0001_0000>);
    e.register(0x0068_0a20, pf_mark::<0x0003_0000>);
    e.register(0x0067_e190, pf_mark::<0x0005_0000>);
    e.register(PF_FN + 0x10, pf_mark::<0x0006_0000>);
    e.mem.set_u32(PF_DATA_VTABLE + 0x10, PF_FN + 0x10);
    e.register(0x0067_f140, |e, a| {
        if a[0] != 0 {
            e.mem.set_u8(a[0], a[1] as u8);
        }
        ret(0)
    });
}

/// An `InitItem` double: the word at +4 of the object it is called on marked with `M` and the
/// package's low bits.
fn pf_mark<const M: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let seen = e.mem.u32(a[0] + 4);
    e.mem.set_u32(a[0] + 4, seen ^ M ^ (a[1] & 0xfff));
    ret(0)
}

/// Where `InitItem`'s warning count double keeps its count and step.
const PF_WARNINGS: u32 = 0x0300_7c40;

/// The types `InitItem` sets up on their own, and two that it doesn't.
const PF_INIT_TYPES: &[u32] = &[0, 3, 9, 0xc, 0xd, 0xe];

#[test]
fn pf_init_item() {
    Diff::new(entry!(0x0067_4930, package::init_item(u32)))
        .pf_caller()
        .local_at(0x0048_5d50, 0, 4)
        .max_cases(1024)
        .inputs(&[
            Input::Of(PF_INIT_TYPES),
            Input::Of(PF_SEEDS),
            Input::Of(&[0, 1]),
            Input::Flag,
        ])
        .setup(|e, case| {
            pf_init_world(e, case.word(2));
            let seed = case.word(1);
            let p = pf_package(e, case.word(0), seed);
            e.mem
                .set_u32(p + 8, pick(seed, 30, &[0, 0x10, 8, 0xffff_fff7]));
            e.mem
                .set_u32(p + 0x48, pick(seed, 31, &[0, 0x0000_0123, 0x0100_0456]));
            if pick(seed, 33, &[0, 1]) != 0 {
                let idles = e.mem.alloc(8);
                e.mem.set_u32(p + 0x34, idles);
            }
            // The type 0xd reads its data object's byte at +5: give it one.
            if case.word(0) == 0xd && e.mem.u32(p + 0x28) == 0 {
                let data = e.mem.alloc(0x24);
                e.mem.set_u32(data, PF_DATA_VTABLE);
                e.mem.set_u32(p + 0x28, data);
            }
            // The cast's answer: none (no form map), or a combat style: the form map finds a form
            // for the style's id alone, whose cast answers one.
            if case.word(3) != 0 {
                let id = e.mem.u32(p + 0x48);
                let found = form(e, 0x20, 0, id);
                give_casts(
                    e,
                    found,
                    &[TYPE_TES_FORM],
                    &[(TYPE_COMBAT_STYLE, 0x0101_0f00)],
                );
                let map = form(e, 0x7f, 0, 0);
                e.mem.set_u32(FORM_MAP, map);
                e.mem.set_u32(LOOKUP_VALUE, found);
                e.register(MAP_LOOKUP, |e, a| {
                    let found = e.mem.u32(LOOKUP_VALUE);
                    let id = e.mem.u32(found + 0xc);
                    if a[1] == id {
                        e.mem.set_u32(a[2], found);
                    }
                    ret(u32::from(a[1] == id))
                });
            }
            vec![p]
        })
        .run()
        .assert_same();
}

// TESPackage's rest (`package.rs`): the place functions, the save functions, the data getters and
// the object types.

/// The references' vtable, the processes', the base forms', a form's `+0x3c` member's, and the
/// word the interface's picked reference double answers (with the on-screen message's record).
const PL_VT: u32 = 0x0302_0000;
const PL_PROC_VT: u32 = 0x0302_1000;
const PL_FORM_VT: u32 = 0x0302_0800;
const PL_MEMBER_VT: u32 = 0x0302_0a00;
const PL_STATE: u32 = 0x0302_0b00;
const PL_FN: u32 = 0x00ff_b000;
const PL_PFN: u32 = 0x00ff_c000;
const PL_FFN: u32 = 0x00ff_d000;
/// The globals the place functions read: the player, the two marker base forms, the default
/// point; the settings (value at +4): the default radius, the height tolerance, the follow
/// radius, the follower limit, the message.
const PL_PLAYER: u32 = 0x011d_ea3c;
const PL_MARKERS: [u32; 2] = [0x011c_a248, 0x011c_a244];
const PL_DEFAULT_POINT: u32 = 0x011f_426c;
const PL_DEFAULT_RADIUS: u32 = 0x011c_de98;
const PL_HEIGHT_TOLERANCE: u32 = 0x011d_09d0;
const PL_FOLLOW_RADIUS: u32 = 0x011d_65ac;
const PL_FOLLOWER_LIMIT: u32 = 0x011c_dad0;
const PL_MESSAGE: u32 = 0x011d_3d54;

/// Others' one-line bodies the place, save and object type functions do in place (see the
/// modules' comments).
const PL_IN_PLACE: &[u32] = &[
    0x0067_f390, // a location's reference
    0x0067_f3e0, // cell
    0x0067_f430, // object
    0x0067_f480, // object type
    0x0067_f1c0, // radius
    0x0068_0050, // a target's object
    0x0068_0080, // object type
    0x007a_f430, // a reference's base form
    0x008d_6f30, // parent cell
    0x008d_8520, // an actor's process
    0x0045_cd60, // the process's word at +0x28
    0x0042_5fd0, // a cell's interior bit
    0x0054_ddd0, // its world space
    0x0056_8680, // the furniture test
    0x0044_0d80, // the form flag 0x20 test
    0x005d_43c0, // the extra data list's address
    0x0040_ebd0, // the smaller float
    0x0043_d4d0, // the settings' values
    0x0040_3e20,
    0x0040_3df0,
    0x00ec_7595, // _finite
    0x0045_78c0, // a point's subtract in place
    0x0086_2110, // the save game blocks' test
    0x0082_5c00, // the stream position
    0x004f_d3c0, // the forms being loaded
    0x004f_d3e0, // and saved
    0x008d_f040, // the version byte
    0x0040_8d60, // the size logging flag
    0x0042_ce30, // the save buffer's flags
    0x0045_34f0, // the form's empty flag clear
    0x0064_50c0, // the type 0x28 form's two tests
    0x004c_0c30,
];
/// The family's own one-line bodies callers do in place: the second location's read and radius,
/// the created flag's test. Listed only in callers' tests.
const PL_OWN_IN_PLACE: &[u32] = &[0x0067_2dd0, 0x0067_5670, 0x0067_4d40];
/// Other families' typed callees the tests answer with doubles: the extra data's start location
/// (the record the reference's start location's world, cell and position come from), package and
/// pointer, the interface's picked reference, the current package.
const PL_BY_ADDRESS: &[u32] = &[
    0x0041_8b70,
    0x0041_cb10,
    0x0041_c8d0,
    0x0070_3180,
    0x0093_44a0,
];

fn pl_word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// A float return in `ST0`.
fn pl_float(bits: u32) -> Ret {
    Ret {
        st0: f64::from(f32::from_bits(bits)),
        ..Ret::default()
    }
}

/// Copies three words.
fn pl_copy3(e: &mut Engine, to: u32, from: u32) {
    for k in 0..3 {
        let w = e.mem.u32(from + 4 * k);
        e.mem.set_u32(to + 4 * k, w);
    }
}

/// The place functions' world: the slots of the references, processes and base forms, the doubles
/// of the callees by address, the exe's constants and the settings.
fn pl_doubles(e: &mut Engine) {
    for page in [
        PL_VT,
        PL_PROC_VT,
        0x0101_1000,
        0x0101_7000,
        0x0101_a000,
        0x011f_4000,
        0x011c_a000,
        0x011d_6000,
        0x011c_d000,
        0x011d_0000,
        0x011d_3000,
    ] {
        e.map(page, 0x1000);
    }
    crt_printf(e);
    // The exe's constants: 0.5, 2.0, 100.0, -1.0 (doubles), 20.0 and 2.0 (floats).
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_1590, 2.0);
    e.mem.set_f64(0x0101_7a40, 100.0);
    e.mem.set_f64(0x0101_a6b0, -1.0);
    e.mem.set_f32(0x0101_7868, 20.0);
    e.mem.set_f32(0x0101_62c0, 2.0);
    e.mem.set_f32(PL_DEFAULT_POINT, 1.5);
    e.mem.set_f32(PL_DEFAULT_POINT + 4, -2.5);
    e.mem.set_f32(PL_DEFAULT_POINT + 8, 3.0);
    // A reference's slots (its fields: see `pl_ref`).
    for slot in [
        0x100u32, 0x214, 0x290, 0x22c, 0x2c8, 0x294, 0x298, 0x1f4, 0x170, 0x1dc, 0x380, 0x2cc,
        0x130,
    ] {
        e.mem.set_u32(PL_VT + slot, PL_FN + slot);
    }
    e.register(PL_FN + 0x100, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x48))));
    e.register(PL_FN + 0x214, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x49))));
    e.register(PL_FN + 0x290, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x4a))));
    e.register(PL_FN + 0x22c, |e, a| {
        ret(u32::from(e.mem.u8(a[0] + 0x4b)) & a[1])
    });
    e.register(PL_FN + 0x2c8, |e, a| ret(pl_word(e, a[0] + 0x58)));
    e.register(PL_FN + 0x294, |e, a| ret(pl_word(e, a[0] + 0x5c)));
    e.register(PL_FN + 0x298, |e, a| ret(pl_word(e, a[0] + 0x6c)));
    e.register(PL_FN + 0x1f4, |_, a| ret(a[0] + 0x30));
    e.register(PL_FN + 0x170, |e, a| {
        pl_copy3(e, a[1], a[0] + 0x9c);
        ret(a[1])
    });
    e.register(PL_FN + 0x1dc, |e, a| {
        pl_copy3(e, a[1], a[0] + 0xa8);
        ret(a[1])
    });
    e.register(PL_FN + 0x380, |e, a| pl_float(pl_word(e, a[0] + 0x7c)));
    // The reach test: its words and the point it is given recorded, the answer from the radius,
    // the "not exact" word and a byte of the reference.
    e.register(PL_FN + 0x2cc, |e, a| {
        e.mem.set_u32(a[0] + 0xb8, a[2]);
        e.mem.set_u32(a[0] + 0xbc, a[3]);
        e.mem.set_u32(a[0] + 0xc0, a[4]);
        pl_copy3(e, a[0] + 0xc4, a[1]);
        ret(((a[2] >> 21) ^ a[3] ^ u32::from(e.mem.u8(a[0] + 0x4e))) & 1)
    });
    e.register(PL_FN + 0x130, |_, _| ret(0x0101_0130));
    // A process's slots.
    for slot in [0x27cu32, 0x514, 0x51c, 0x4d4, 0x4c8, 0x52c, 0x288, 0x11c] {
        e.mem.set_u32(PL_PROC_VT + slot, PL_PFN + slot);
    }
    e.register(PL_PFN + 0x27c, |e, a| ret(pl_word(e, a[0] + 0x20)));
    e.register(PL_PFN + 0x514, |e, a| ret(pl_word(e, a[0] + 0x24)));
    e.register(PL_PFN + 0x51c, |e, a| ret(pl_word(e, a[0] + 0x2c)));
    e.register(PL_PFN + 0x4d4, |e, a| {
        ret(if e.mem.u8(a[0] + 0x1c) != 0 {
            a[0] + 0x10
        } else {
            0
        })
    });
    e.register(PL_PFN + 0x4c8, |e, a| ret(pl_word(e, a[0] + 0x30)));
    // The per-actor test the missed packages ask: a byte of the process.
    e.register(PL_PFN + 0x11c, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x1d))));
    e.register(PL_PFN + 0x52c, |e, a| ret(pl_word(e, a[0] + 0x34)));
    e.register(PL_PFN + 0x288, |e, a| {
        e.mem.set_u32(a[0] + 0x38, a[1]);
        e.mem.set_u32(a[0] + 0x3c, a[2]);
        ret(0)
    });
    // A base form's 0xe4 test and name; a form's member's flag.
    for slot in [0xe4u32, 0x130] {
        e.mem.set_u32(PL_FORM_VT + slot, PL_FFN + slot);
    }
    e.register(PL_FFN + 0xe4, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x30))));
    e.register(PL_FFN + 0x130, |_, _| ret(0x0101_0131));
    e.mem.set_u32(PL_MEMBER_VT + 4, PL_FFN + 0x204);
    e.register(PL_FFN + 0x204, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    // The callees by address.
    e.register(0x0057_5d70, |e, a| ret(pl_word(e, a[0] + 0x50)));
    e.register(0x0056_9b80, |e, a| {
        ret(if a[0] == 0 {
            0
        } else {
            pl_word(e, a[0] + 0x54)
        })
    });
    // The start location's setter: the parent cell as the record's form, the record there.
    e.register(0x0093_16c0, |e, a| {
        let cell = pl_word(e, a[0] + 0x40);
        e.mem.set_u32(a[0] + PL_START_RECORD, cell);
        e.mem.set_u32(a[0] + 0x88, 1);
        ret(0)
    });
    e.register(0x0054_cee0, |e, a| ret(pl_word(e, a[0] + 0x30)));
    e.register(0x0054_4c30, |e, a| ret(pl_word(e, a[0] + 0x34)));
    e.register(0x0054_4c60, |e, a| ret(pl_word(e, a[0] + 0x38)));
    e.register(0x0067_f2a0, |e, a| {
        ret(match e.mem.u8(a[0]) {
            0 | 3 | 6 => pl_word(e, a[0] + 8),
            _ => 0,
        })
    });
    e.register(0x0067_f220, |e, a| {
        let w = pl_word(e, a[0] + 4);
        e.mem.set_u8(a[3], ((w >> 9) & 1) as u8);
        ret((w >> 8) & 1)
    });
    e.register(0x0057_1600, |e, a| pl_float(pl_word(e, a[0] + 0x80)));
    e.register(0x0056_8e50, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x4d))));
    e.register(0x0056_8fa0, |_, a| ret(a[0] + 0x70));
    e.register(0x005b_5e40, |e, a| {
        e.mem.set_u32(PL_STATE + 0x40, a[0]);
        ret(0)
    });
    e.register(0x008b_e940, |e, a| pl_float(pl_word(e, a[0] + 0x84)));
    // The walk of the references near a point: the cell's references in their chain, each given
    // to the callback until it takes one.
    e.register(0x0046_f280, |e, a| {
        // No walk for a context without a form: a type 2 target leaves that word unwritten (as the
        // exe does), a type 1 target without an object writes 0 there (the exe leaves it unwritten),
        // and the callback asks the form's slot.
        let walks = a[1] != 0 && pl_word(e, a[7]) != 0;
        let mut reference = if walks { pl_word(e, a[1] + 0x30) } else { 0 };
        for _ in 0..6 {
            if reference == 0 || e.call(a[6], &[reference, a[7]]).u32() & 0xff != 0 {
                break;
            }
            reference = pl_word(e, reference + 0xd4);
        }
        ret(0)
    });
    e.register(0x008b_c790, |e, a| {
        e.mem.set_u32(a[0] + 0xc8, a[1]);
        ret(0)
    });
    e.register(0x008b_c7d0, |e, a| ret(u32::from(e.mem.u8(a[1] + 0x4c))));
    e.register(0x0055_d3b0, |e, a| {
        ret(u32::from(pl_word(e, a[0] + 0x20) == a[1]))
    });
    e.register(0x0096_2720, |e, a| ret(u32::from(e.mem.u8(a[1] + 0x4f))));
    e.register(0x0096_2620, |e, a| ret(pl_word(e, a[0] + 0x98)));
    e.register(0x0070_52f0, |e, a| {
        e.mem.set_u32(PL_STATE + 0x48, a[0]);
        e.mem.set_u32(PL_STATE + 0x4c, a[4]);
        ret(0)
    });
    // The extra data list's start location: the reference's record (+0xe0) when its +0x88 says it
    // has one.
    e.register(0x0041_8b70, |e, a| {
        ret(if a[0] < 0x1_0000 || pl_word(e, a[0] + 0x44) == 0 {
            0
        } else {
            a[0] - PL_EXTRA_LIST + PL_START_RECORD
        })
    });
    e.register(0x0041_cb10, |e, a| {
        ret(if a[0] < 0x1_0000 {
            0
        } else {
            pl_word(e, a[0] + 0x48)
        })
    });
    e.register(0x0041_c8d0, |e, a| ret(pl_word(e, a[0] + 0x4c)));
    e.register(0x0070_3180, |e, _| ret(pl_word(e, PL_STATE)));
    e.register(0x0093_44a0, |e, a| ret(pl_word(e, a[0] + 0x94)));
    // The effect list's three tests (a form of type 0x14).
    e.register(0x0040_5f30, po_effect::<0>);
    e.register(0x0040_5fe0, po_effect::<1>);
    e.register(0x0040_6090, po_effect::<2>);
}

/// The effect list's `K`th test: a byte of the list.
/// The object type tests' world: the forms' member flag and the effect list's three tests.
fn po_world(e: &mut Engine) {
    world(e);
    e.map(PL_VT, 0x1000);
    e.mem.set_u32(PL_MEMBER_VT + 4, PL_FFN + 0x204);
    e.register(PL_FFN + 0x204, |e, a| ret(u32::from(e.mem.u8(a[0] + 4))));
    e.register(0x0040_5f30, po_effect::<0>);
    e.register(0x0040_5fe0, po_effect::<1>);
    e.register(0x0040_6090, po_effect::<2>);
}

fn po_effect<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    ret(u32::from(e.mem.u8(a[0] + 0x10 + K)))
}

/// A float word from `seed`: a position or size of the place tests.
fn pl_coord(seed: u32, k: u32) -> u32 {
    pick(
        seed,
        k,
        &[0.0f32, 12.5, -40.0, 150.0, 99.5, -300.25, 1.0e6, 7.0],
    )
    .to_bits()
}

/// The case's shared objects: three world spaces (numbers: only compared), three cells (an
/// interior one first), six base forms (types 0x15 with a box, 0x27 furniture, 0x30, 0x2a, and two
/// markers), six references (two of them actors with processes, every link among them).
/// A reference's size, its extra data list (+0x44) and the start location record it holds (+0xe0:
/// the form, then the point).
const PL_REF_SIZE: u32 = 0xf0;
const PL_EXTRA_LIST: u32 = 0x44;
const PL_START_RECORD: u32 = 0xe0;

struct PlPool {
    cells: [u32; 3],
    bases: [u32; 6],
    refs: [u32; 6],
}

fn pl_base(e: &mut Engine, kind: u32, seed: u32) -> u32 {
    let b = e.mem.alloc(0x50);
    e.mem.set_u32(b, PL_FORM_VT);
    e.mem.set_u8(b + 4, kind as u8);
    e.mem.set_u32(b + 0xc, 0x0001_0000 + kind);
    // The box (+0x24 minimum, +0x2a maximum, six halves).
    for k in 0..3 {
        let low = (mix(seed, 60 + k) % 200) as i16 - 100;
        let span = (mix(seed, 63 + k) % 300) as i16;
        e.mem.set_u16(b + 0x24 + 2 * k, low as u16);
        e.mem.set_u16(b + 0x2a + 2 * k, (low + span) as u16);
    }
    e.mem.set_u8(b + 0x30, pick(seed, 66, &[0u8, 1, 1]));
    e.mem.set_u32(b + 0x3c, PL_MEMBER_VT);
    e.mem.set_u8(b + 0x40, pick(seed, 67, &[0u8, 1]));
    b
}

fn pl_pool(e: &mut Engine, seed: u32) -> PlPool {
    let worlds = [0x0101_0e01u32, 0x0101_0e02, 0x0101_0e03];
    let mut cells = [0u32; 3];
    for (k, cell) in (0u32..).zip(cells.iter_mut()) {
        let c = e.mem.alloc(0xd0);
        e.mem.set_u8(c + 0x24, if k == 0 { 1 } else { 0 });
        e.mem.set_u32(c + 0x34, mix(seed, 70 + k) % 64);
        e.mem
            .set_u32(c + 0x38, (mix(seed, 73 + k) % 64).wrapping_sub(32));
        e.mem.set_u32(c + 0xc0, worlds[k as usize]);
        *cell = c;
    }
    let mut bases = [0u32; 6];
    for (k, kind) in (0u32..).zip([0x15u32, 0x27, 0x30, 0x2a, 0x1b, 0x20]) {
        bases[k as usize] = pl_base(e, kind, seed ^ k);
    }
    e.mem.set_u32(PL_MARKERS[0], bases[4]);
    e.mem.set_u32(PL_MARKERS[1], bases[5]);
    // The start locations' world space (`TESWorldSpace`, type 0x41); the cells are `TESObjectCELL`s
    // (type 0x39).
    let start_world = e.mem.alloc(0x10);
    e.mem.set_u8(start_world + 4, 0x41);
    for &c in &cells {
        e.mem.set_u8(c + 4, 0x39);
    }
    let mut refs = [0u32; 6];
    for r in refs.iter_mut() {
        *r = e.mem.alloc(PL_REF_SIZE);
    }
    for (k, &r) in (0u32..).zip(refs.iter()) {
        let s = seed.wrapping_mul(7).wrapping_add(k);
        e.mem.set_u32(r, PL_VT);
        e.mem.set_u8(r + 4, 0x3b);
        e.mem.set_u32(r + 8, pick(s, 1, &[0, 0x20, 0x400, 0]));
        e.mem.set_u32(r + 0xc, 0x0002_0000 + k);
        e.mem.set_u32(r + 0x20, pick(s, 2, &bases));
        for i in 0..3 {
            e.mem.set_u32(r + 0x30 + 4 * i, pl_coord(s, 3 + i));
            e.mem.set_u32(r + 0x70 + 4 * i, pl_coord(s, 6 + i));
            e.mem.set_u32(r + 0x9c + 4 * i, pl_coord(s, 9 + i));
            e.mem.set_u32(r + 0xa8 + 4 * i, pl_coord(s, 12 + i));
        }
        let cell = pick(s, 15, &[0, cells[0], cells[1], cells[2], cells[1]]);
        e.mem.set_u32(r + 0x40, cell);
        // Actors: the first two always, the others now and then.
        e.mem.set_u8(
            r + 0x48,
            u8::from(k < 2 || pick(s, 16, &[false, true, false])),
        );
        e.mem.set_u8(r + 0x49, pick(s, 17, &[4u8, 9, 1, 4, 0]));
        e.mem.set_u8(r + 0x4a, pick(s, 18, &[0u8, 1]));
        e.mem.set_u8(r + 0x4b, pick(s, 19, &[0u8, 1, 0, 0]));
        e.mem.set_u8(r + 0x4c, pick(s, 20, &[0u8, 1, 0]));
        e.mem.set_u8(r + 0x4d, pick(s, 21, &[0u8, 1, 0]));
        e.mem.set_u8(r + 0x4e, pick(s, 22, &[0u8, 1]));
        e.mem.set_u8(r + 0x4f, pick(s, 23, &[0u8, 1, 0]));
        let world = if cell == 0 {
            pick(s, 24, &worlds)
        } else {
            e.mem.u32(cell + 0xc0)
        };
        e.mem.set_u32(r + 0x50, world);
        e.mem
            .set_u32(r + 0x54, pick(s, 25, &[0, refs[2], refs[3], refs[1]]));
        e.mem.set_u32(
            r + 0x58,
            pick(s, 26, &[0, refs[2], refs[3], refs[4], refs[5]]),
        );
        e.mem.set_u32(r + 0x5c, pick(s, 27, &worlds));
        // The start location's record: a world space, a cell, another form or none, and its point.
        let other = refs[1];
        e.mem.set_u32(
            r + PL_START_RECORD,
            pick(s, 130, &[0, start_world, cells[0], other, start_world]),
        );
        for i in 0..3 {
            e.mem
                .set_u32(r + PL_START_RECORD + 4 + 4 * i, pl_coord(s, 131 + i));
        }
        e.mem
            .set_u32(r + 0x6c, pick(s, 30, &[0, cells[0], cells[2]]));
        e.mem.set_u32(r + 0x7c, pl_coord(s, 31));
        e.mem.set_u32(
            r + 0x80,
            pick(s, 32, &[0.0f32, 35.7, 120.0, -5.0]).to_bits(),
        );
        e.mem
            .set_u32(r + 0x84, pick(s, 33, &[0.0f32, 110.0, 64.5]).to_bits());
        e.mem.set_u32(r + 0x88, pick(s, 34, &[0, 1, 1]));
        e.mem.set_u32(r + 0x90, pick(s, 35, &[refs[3], refs[4]]));
        e.mem.set_u32(r + 0x98, pick(s, 36, &[0, 3, 9]));
        e.mem.set_u32(
            r + 0xd4,
            pick(s, 37, &[0, refs[1], refs[2], refs[4], refs[5]]),
        );
        if k < 3 && pick(s, 38, &[true, true, false]) {
            let p = e.mem.alloc(0x40);
            e.mem.set_u32(p, PL_PROC_VT);
            for i in 0..3 {
                e.mem.set_u32(p + 0x10 + 4 * i, pl_coord(s, 39 + i));
            }
            e.mem.set_u8(p + 0x1c, pick(s, 42, &[0u8, 1]));
            e.mem.set_u8(p + 0x1d, pick(s, 50, &[0u8, 1, 2]));
            e.mem.set_u32(p + 0x24, pick(s, 43, &[0, refs[3], refs[4]]));
            e.mem.set_u32(p + 0x28, pick(s, 44, &[0, 1]));
            e.mem.set_u32(p + 0x2c, pick(s, 45, &[0, refs[2], refs[5]]));
            e.mem
                .set_u32(p + 0x30, pick(s, 46, &[0, refs[3], refs[4], refs[5]]));
            e.mem.set_u32(p + 0x34, pick(s, 47, &[0, refs[0]]));
            e.mem.set_u32(r + 0x68, p);
        }
    }
    // The player: one of the actors now and then.
    e.mem.set_u32(
        PL_PLAYER,
        pick(seed, 48, &[refs[5], refs[0], refs[4], refs[1]]),
    );
    e.mem
        .set_u32(PL_STATE, pick(seed, 49, &[0, refs[0], refs[1]]));
    PlPool { cells, bases, refs }
}

/// A location from `seed`: its type, radius (bit 8: the location's own test decides, bit 9 its
/// answer) and the reference, cell, object or object type its type keeps.
fn pl_location(e: &mut Engine, pool: &PlPool, seed: u32) -> u32 {
    let l = e.mem.alloc(0xc);
    let kind = pick(seed, 80, &[0u8, 1, 2, 3, 4, 5, 6, 7, 0xff, 0, 1, 6]);
    e.mem.set_u8(l, kind);
    e.mem.set_u32(
        l + 4,
        pick(seed, 81, &[0, 0, 0x30, 0x100, 0x300, 0x14, 0x7fff_ffff]),
    );
    let held = match kind {
        0 | 3 | 6 => pick(
            seed,
            82,
            &[0, pool.refs[2], pool.refs[3], pool.refs[4], pool.refs[5]],
        ),
        1 => pick(seed, 82, &[0, pool.cells[0], pool.cells[1], pool.cells[2]]),
        4 => pool.bases[3],
        _ => pick(seed, 82, &[0, 0xe, 5]),
    };
    e.mem.set_u32(l + 8, held);
    l
}

/// A target from `seed`: type 0 a reference, 1 a base form (never none: its form type is read), 2
/// an object type, 3 the actor's linked reference; its value and float.
fn pl_target(e: &mut Engine, pool: &PlPool, seed: u32) -> u32 {
    let t = e.mem.alloc(0x10);
    let kind = pick(seed, 84, &[0u8, 1, 2, 3, 0, 4]);
    e.mem.set_u8(t, kind);
    let held = match kind {
        0 => pick(
            seed,
            85,
            &[0, pool.refs[0], pool.refs[3], pool.refs[4], pool.refs[1]],
        ),
        1 => pick(seed, 85, &pool.bases),
        _ => pick(seed, 85, &[0, 0xe, 0xf, 0x10]),
    };
    e.mem.set_u32(t + 4, held);
    e.mem
        .set_u32(t + 8, pick(seed, 86, &[0, 5, 0x40, 0xffff_fff0]));
    e.mem.set_u32(t + 0xc, pl_coord(seed, 87));
    t
}

/// A package of type `kind` from `seed`: its id, procedure type, flags, a data object with the
/// second location at each offset a type reads (always one for the types that read their data),
/// its location and target, and for type 0x1c the stored reference at +0x9c.
fn pl_package(e: &mut Engine, pool: &PlPool, kind: u32, seed: u32) -> u32 {
    let p = e.mem.alloc(if kind == 0x1c { 0xd0 } else { 0x80 });
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u8(p + 4, PACKAGE_FORM_TYPE);
    e.mem
        .set_u32(p + 0xc, pick(seed, 90, &[0x0001_2345, 0xff00_0001]));
    e.mem
        .set_u32(p + 0x18, pick(seed, 91, &[0x1a, 2, 5, 6, 0xffff_ffff, 3]));
    e.mem.set_u32(p + 0x1c, pick(seed, 92, PF_WORDS));
    e.mem.set_u8(p + 0x20, kind as u8);
    if kind == 2 || pick(seed, 93, &[false, true, true]) {
        let data = e.mem.alloc(0x24);
        e.mem.set_u32(data, PF_DATA_VTABLE);
        let second = if pick(seed, 94, &[false, true, true, true]) {
            pl_location(e, pool, seed ^ 0x94)
        } else {
            0
        };
        for at in [4, 8, 0xc] {
            e.mem.set_u32(data + at, second);
        }
        e.mem.set_u32(data + 0x10, mix(seed, 95));
        e.mem.set_u32(data + 0x18, mix(seed, 96));
        e.mem.set_u32(p + 0x28, data);
    }
    if pick(seed, 97, &[false, true, true, true]) {
        let location = pl_location(e, pool, seed ^ 0x97);
        e.mem.set_u32(p + 0x2c, location);
    }
    if pick(seed, 98, &[false, true, true]) {
        let target = pl_target(e, pool, seed ^ 0x98);
        e.mem.set_u32(p + 0x30, target);
    }
    if kind == 0x1c {
        e.mem
            .set_u32(p + 0x9c, pick(seed, 99, &[0, pool.refs[3], pool.refs[4]]));
    }
    p
}

/// The settings and the default radius from `seed`.
fn pl_settings(e: &mut Engine, seed: u32) {
    e.mem
        .set_u32(PL_DEFAULT_RADIUS + 4, pick(seed, 100, &[0, 0x40, 0xc8]));
    e.mem.set_f32(
        PL_HEIGHT_TOLERANCE + 4,
        pick(seed, 101, &[0.0f32, 50.0, 500.0]),
    );
    e.mem.set_f32(PL_FOLLOW_RADIUS + 4, 256.0);
    e.mem
        .set_u32(PL_FOLLOWER_LIMIT + 4, pick(seed, 102, &[0, 2, 10]));
    e.mem.set_u32(PL_MESSAGE + 4, 0x0101_0d54);
}

/// The package types the place tests take.
const PL_TYPES: &[u32] = &[0, 1, 2, 3, 4, 5, 7, 8, 9, 0xc, 0xd, 0xf, 0x10, 0x1c];
const PL_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31,
];

/// One place case: the world, a pool, a package of `kind` and the actor (an actor of the pool,
/// another reference or none).
fn pl_case(e: &mut Engine, kind: u32, seed: u32) -> (PlPool, u32, u32) {
    pl_case_actor(e, kind, seed, false)
}

/// [`pl_case`], with an actor always there (`some`) for the functions that call the actor's slots
/// before any test of it, as the exe does.
fn pl_case_actor(e: &mut Engine, kind: u32, seed: u32, some: bool) -> (PlPool, u32, u32) {
    pf_world(e);
    pl_settings(e, seed);
    let pool = pl_pool(e, seed);
    let package = pl_package(e, &pool, kind, seed);
    let actor = pick(
        seed,
        103,
        &[pool.refs[0], pool.refs[1], pool.refs[0], pool.refs[3], 0],
    );
    let actor = if some && actor == 0 {
        pool.refs[2]
    } else {
        actor
    };
    // The actors' processes run this package now and then.
    for r in [pool.refs[0], pool.refs[1], pool.refs[2]] {
        let process = e.mem.u32(r + 0x68);
        if process != 0 {
            let runs = pick(seed ^ r, 104, &[package, package, 0x0101_0f00]);
            e.mem.set_u32(process + 0x20, runs);
        }
    }
    (pool, package, actor)
}

trait PlCases {
    fn pl(self) -> Diff;
    fn pl_caller(self) -> Diff;
    fn pl_actor(self) -> Diff;
    fn pl_actor_word(self, words: &'static [u32]) -> Diff;
    fn pl_some_actor_word(self, words: &'static [u32]) -> Diff;
    fn pl_coord(self) -> Diff;
    fn pl_packages(self) -> Diff;
}

impl PlCases for Diff {
    fn pl(self) -> Diff {
        self.pf()
            .family_with_doubles(&PATHING)
            .translation_calls_plainly(&[0x0040_19d0])
            .ignore_calls(&[0x00ec_6054])
            .family_with_doubles(&CELL_REFS)
            .ignore_calls(PL_IN_PLACE)
            .goes_by_address(PL_BY_ADDRESS)
    }
    fn pl_caller(self) -> Diff {
        self.pl().ignore_calls(PL_OWN_IN_PLACE)
    }
    /// A package of each type and an actor.
    fn pl_actor(self) -> Diff {
        self.pl_caller()
            .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS)])
            .setup(|e, case| {
                let (_, package, actor) = pl_case(e, case.word(0), case.word(1));
                vec![package, actor]
            })
    }
    /// A package of each type, an actor and one of `words`.
    fn pl_actor_word(self, words: &'static [u32]) -> Diff {
        self.pl_caller()
            .max_cases(4096)
            .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS), Input::Of(words)])
            .setup(|e, case| {
                let (_, package, actor) = pl_case(e, case.word(0), case.word(1));
                vec![package, actor, case.word(2)]
            })
    }
    /// A coordinate getter: [`pl_coord_case`].
    fn pl_coord(self) -> Diff {
        pl_coord_case(self)
    }
    /// [`PlCases::pl_actor_word`] with an actor always there.
    fn pl_some_actor_word(self, words: &'static [u32]) -> Diff {
        self.pl_caller()
            .max_cases(4096)
            .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS), Input::Of(words)])
            .setup(|e, case| {
                let (_, package, actor) = pl_case_actor(e, case.word(0), case.word(1), true);
                vec![package, actor, case.word(2)]
            })
    }
    /// A package of each type.
    fn pl_packages(self) -> Diff {
        self.pl_caller()
            .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS)])
            .setup(|e, case| {
                let (_, package, _) = pl_case(e, case.word(0), case.word(1));
                vec![package]
            })
    }
}

#[test]
fn pl_second_location_world() {
    Diff::new(entry!(0x0067_4fd0, package_place::second_location_world(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_second_location_cell() {
    Diff::new(entry!(0x0067_51a0, package_place::second_location_cell(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

/// A coordinate getter's case: a package, an output point (filled with a mark) and an actor.
fn pl_coord_case(d: Diff) -> Diff {
    d.pl_caller()
        .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS)])
        .setup(|e, case| {
            let (_, package, actor) = pl_case(e, case.word(0), case.word(1));
            let out = e.mem.alloc(12);
            for k in 0..3 {
                e.mem.set_u32(out + 4 * k, 0xcccc_cccc);
            }
            vec![package, out, actor]
        })
}

#[test]
fn pl_second_location_coord() {
    Diff::new(entry!(
        0x0067_5360,
        package_place::second_location_coord(u32, u32, u32) -> u32
    ))
    .pl_coord()
    .run()
    .assert_same();
}

/// The second location's getters' cases ([`PlCases::pl_actor`], [`pl_coord_case`]) reach the
/// actor's start location through the cell references' natives (`0056ad30`, `0056ad80`,
/// `0056add0`), on the translation: its world space, its cell and its point answered from the
/// record.
#[test]
fn pl_second_location_reaches_the_start_location() {
    let mut reached = [0u32; 3];
    for &kind in PL_TYPES {
        for &seed in PL_SEEDS {
            let answers = [0x0067_4fd0, 0x0067_51a0, 0x0067_5360].map(|addr| {
                let mut e = Engine::new_untyped_for_test();
                let (_, package, actor) = pl_case(&mut e, kind, seed);
                let out = e.mem.alloc(12);
                let words = if addr == 0x0067_5360 {
                    vec![package, out, actor]
                } else {
                    vec![package, actor]
                };
                let answer = e.call(addr, &words).eax;
                let has_record = actor != 0 && e.mem.u32(actor + 0x88) != 0;
                let record = actor + PL_START_RECORD;
                match addr {
                    0x0067_5360 => {
                        has_record
                            && (0..3)
                                .all(|k| e.mem.u32(out + 4 * k) == e.mem.u32(record + 4 + 4 * k))
                    }
                    _ => {
                        let form = if has_record { e.mem.u32(record) } else { 0 };
                        let want = if addr == 0x0067_4fd0 { 0x41 } else { 0x39 };
                        answer != 0 && answer == form && e.mem.u8(form + 4) == want
                    }
                }
            });
            for (n, hit) in reached.iter_mut().zip(answers) {
                *n += u32::from(hit);
            }
        }
    }
    assert!(reached.iter().all(|n| *n > 0), "{reached:?}");
}

#[test]
fn pl_second_location_radius() {
    Diff::new(entry!(0x0067_5670, package_place::second_location_radius(u32) -> u32))
        .pl()
        .ignore_calls(&[0x0067_2dd0])
        .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS)])
        .setup(|e, case| {
            let (_, package, _) = pl_case(e, case.word(0), case.word(1));
            vec![package]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_second_location_reference() {
    Diff::new(entry!(0x0067_56a0, package_place::second_location_reference(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_search_location_cell() {
    Diff::new(entry!(0x0067_57e0, package_place::search_location_cell(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_search_location_coord() {
    Diff::new(entry!(
        0x0067_5830,
        package_place::search_location_coord(u32, u32, u32) -> u32
    ))
    .pl_coord()
    .run()
    .assert_same();
}

#[test]
fn pl_search_location_radius() {
    Diff::new(entry!(0x0067_58a0, package_place::search_location_radius(u32, u32) -> i32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_compute_initial_target() {
    Diff::new(entry!(0x0067_59e0, package_place::compute_initial_target(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_location_world() {
    Diff::new(entry!(0x0067_5a50, package_place::location_world(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_location_cell() {
    Diff::new(entry!(0x0067_5c20, package_place::location_cell(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_location_coord() {
    Diff::new(entry!(
        0x0067_5de0,
        package_place::location_coord(u32, u32, u32) -> u32
    ))
    .pl_coord()
    .run()
    .assert_same();
}

#[test]
fn pl_location_reference() {
    Diff::new(entry!(0x0067_6140, package_place::location_reference(u32, u32) -> u32))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_location_radius_for() {
    Diff::new(entry!(0x0067_6280, package_place::location_radius_for(u32, u32) -> i32))
        .pl_caller()
        .max_cases(1024)
        .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS), Input::Flag])
        .setup(|e, case| {
            let (pool, package, actor) = pl_case(e, case.word(0), case.word(1));
            if case.word(2) != 0 {
                // A type 0 location without a radius of its own whose reference's base form is the
                // 0x15 one with a box.
                let location = e.mem.alloc(0xc);
                e.mem.set_u32(location + 8, pool.refs[2]);
                e.mem.set_u32(pool.refs[2] + 0x20, pool.bases[0]);
                e.mem.set_u32(package + 0x2c, location);
            }
            vec![package, actor]
        })
        .run()
        .assert_same();
}

/// A process for `reference` when it has none (the point flag and the 0x4c8 reference from `seed`).
fn pl_give_process(e: &mut Engine, reference: u32, held: u32, seed: u32) {
    let mut process = e.mem.u32(reference + 0x68);
    if process == 0 {
        process = e.mem.alloc(0x40);
        e.mem.set_u32(process, PL_PROC_VT);
        e.mem.set_u32(reference + 0x68, process);
    }
    e.mem.set_u8(process + 0x1c, 1);
    e.mem.set_u32(process + 0x28, pick(seed, 120, &[0, 1]));
    e.mem
        .set_u32(process + 0x30, pick(seed, 121, &[held, 0, held]));
}

/// The furniture scene of the second location test: a type 0 second location without a radius
/// whose reference is furniture, the subject (an actor of kind 4, 9 or 1 whose process holds a point
/// and now and then that reference) in its cell and world space, the actor with a process. Answers
/// the subject.
fn pl_furniture_scene(e: &mut Engine, pool: &PlPool, package: u32, actor: u32, seed: u32) -> u32 {
    let furniture = pool.refs[4];
    e.mem.set_u32(furniture + 0x20, pool.bases[1]);
    let location = e.mem.alloc(0xc);
    e.mem.set_u32(location + 8, furniture);
    let mut data = e.mem.u32(package + 0x28);
    if data == 0 {
        data = e.mem.alloc(0x24);
        e.mem.set_u32(data, PF_DATA_VTABLE);
        e.mem.set_u32(package + 0x28, data);
    }
    for at in [4, 8, 0xc] {
        e.mem.set_u32(data + at, location);
    }
    let subject = pool.refs[1];
    e.mem.set_u8(subject + 0x49, pick(seed, 122, &[4u8, 9, 1]));
    let cell = e.mem.u32(furniture + 0x40);
    let world = e.mem.u32(furniture + 0x50);
    e.mem.set_u32(subject + 0x40, cell);
    e.mem.set_u32(subject + 0x50, world);
    pl_give_process(e, subject, furniture, seed);
    pl_give_process(e, actor, furniture, seed ^ 1);
    subject
}

/// The "is at the location" tests' extra radius: -1.0 (none), whole and fractional values.
const PL_EXTRA_RADII: &[u32] = &[0xbf80_0000, 0, 0x4120_0000, 0x42c9_0000, 0xc000_0000];

#[test]
fn pl_subject_at_second_location() {
    Diff::new(entry!(
        0x0067_6390,
        package_place::subject_at_second_location(u32, u32, u32, u8, f32, u8) -> bool
    ))
    .pl_caller()
    .max_cases(4096)
    .inputs(&[
        Input::Of(PL_TYPES),
        Input::Of(PL_SEEDS),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let seed = case.word(1);
        let (pool, package, actor) = pl_case_actor(e, case.word(0), seed, true);
        let subject = if case.word(3) != 0 {
            pl_furniture_scene(e, &pool, package, actor, seed)
        } else {
            pick(
                seed,
                110,
                &[pool.refs[1], pool.refs[0], pool.refs[4], 0, pool.refs[2]],
            )
        };
        let extra = pick(seed ^ case.word(2), 111, PL_EXTRA_RADII);
        vec![
            package,
            subject,
            actor,
            case.word(2) & 1,
            extra,
            case.word(2) >> 1,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn pl_subject_at_location() {
    Diff::new(entry!(
        0x0067_68d0,
        package_place::subject_at_location(u32, u32, u8, f32, u8) -> bool
    ))
    .pl_caller()
    .max_cases(4096)
    .inputs(&[
        Input::Of(PL_TYPES),
        Input::Of(PL_SEEDS),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        let seed = case.word(1);
        let (pool, package, _) = pl_case(e, case.word(0), seed);
        let subject = pick(
            seed,
            110,
            &[pool.refs[1], pool.refs[0], pool.refs[4], 0, pool.refs[2]],
        );
        let extra = pick(seed ^ case.word(2), 111, PL_EXTRA_RADII);
        vec![package, subject, case.word(2) & 1, extra, case.word(2) >> 1]
    })
    .run()
    .assert_same();
}

#[test]
fn pl_actor_at_ref_target() {
    Diff::new(entry!(0x0067_6e40, package_place::actor_at_ref_target(u32, u32, i32) -> bool))
        .pl_actor_word(&[0, 15, 0xffff_ff00])
        .run()
        .assert_same();
}

#[test]
fn pl_target_at_location() {
    Diff::new(entry!(0x0067_73a0, package_place::target_at_location(u32, u32, i32) -> bool))
        .pl_actor_word(&[0, 15, 0xffff_ff00])
        .run()
        .assert_same();
}

#[test]
fn pl_target_at_second_location() {
    Diff::new(entry!(0x0067_7570, package_place::target_at_second_location(u32, u32, f32) -> bool))
        .pl_some_actor_word(&[0xbf80_0000, 0, 0x4348_0000, 0x7fc0_0000])
        .run()
        .assert_same();
}

#[test]
fn pl_follow_target() {
    Diff::new(entry!(0x0067_80e0, package_place::follow_target(u32, u32, u8) -> u32))
        .pl_caller()
        .max_cases(4096)
        .inputs(&[Input::Of(PL_TYPES), Input::Of(PL_SEEDS), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let (pool, package, actor) = pl_case_actor(e, case.word(0), case.word(1), true);
            // The searching actor has a process (the exe asks it when the player is found).
            if e.mem.u32(actor + 0x68) == 0 {
                let process = e.mem.u32(pool.refs[0] + 0x68);
                let process = if process == 0 {
                    let p = e.mem.alloc(0x40);
                    e.mem.set_u32(p, PL_PROC_VT);
                    p
                } else {
                    process
                };
                e.mem.set_u32(actor + 0x68, process);
            }
            vec![package, actor, case.word(2)]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_follow_candidate() {
    Diff::new(entry!(0x0067_84f0, package_place::follow_candidate(u32, u32) -> bool))
        .pl_caller()
        .max_cases(1024)
        .inputs(&[
            Input::Of(PL_SEEDS),
            Input::Of(&[0, 1, 2, 3, 4, 5]),
            Input::Of(&[0, 1, 2]),
        ])
        .setup(|e, case| {
            let seed = case.word(0);
            let (pool, _, _) = pl_case(e, 1, seed);
            let reference = pool.refs[case.word(1) as usize];
            // The candidate's current package: none, one of type 1 or one of type 2.
            let running = match pick(seed, 112, &[0u32, 1, 2]) {
                0 => 0,
                kind => pl_package(e, &pool, kind, seed),
            };
            e.mem.set_u32(reference + 0x94, running);
            if case.word(2) == 0 {
                return vec![reference, 0];
            }
            let context = e.mem.alloc(12);
            let form = pick(seed, 113, &pool.bases);
            let form = if case.word(2) == 2 {
                e.mem.u32(reference + 0x20)
            } else {
                form
            };
            e.mem.set_u32(context, form);
            e.mem
                .set_u32(context + 4, pick(seed, 114, &[pool.refs[0], reference]));
            e.mem.set_u8(context + 8, pick(seed, 115, &[0u8, 1]));
            vec![reference, context]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_radius_actor_to_location() {
    Diff::new(entry!(
        0x0067_8670,
        package_place::radius_actor_to_location(u32, u32, u8) -> f32
    ))
    .pl_actor_word(&[0, 1])
    .run()
    .assert_same();
}

#[test]
fn pl_radius_actor_to_ref_target() {
    Diff::new(entry!(
        0x0067_87e0,
        package_place::radius_actor_to_ref_target(u32, u32, u8) -> f32
    ))
    .pl_some_actor_word(&[0, 1])
    .run()
    .assert_same();
}

/// The reach adjustment's eye line where the thread's precision decides: the actor's z 1.0, its eye
/// level 2^-24 and reach -2^-25, the target's z 1.0 and the actor's extent 2.0. Rounded to 24 bits
/// at each step (the main thread's word) the eye line is 1.0, not above the target; at 53 bits it
/// is stored as 1 + 2^-23, and half the extent is added. The second case has an eye level of 0
/// (1.0 either way). Run under both words, so plain double maths on either side shows.
#[test]
fn pl_reach_adjustment_precision() {
    Diff::new(entry!(
        0x0067_87e0,
        package_place::radius_actor_to_ref_target(u32, u32, u8) -> f32
    ))
    .pl_caller()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let (pool, package, _) = pl_case_actor(e, 0, 3, true);
        let actor = pool.refs[0];
        let target = pool.refs[3];
        e.mem.set_u32(package + 0x30, 0);
        e.mem.set_u8(actor + 0x48, 1);
        e.mem.set_u32(actor + 0x58, target);
        e.mem.set_u8(target + 0x48, 0);
        e.mem.set_u32(target + 0x20, pool.bases[2]);
        e.mem.set_f32(target + 0x80, 10.0);
        e.mem.set_f32(actor + 0x38, 1.0);
        e.mem.set_f32(target + 0x38, 1.0);
        let eye = if case.word(0) == 0 {
            (2.0f32).powi(-24)
        } else {
            0.0
        };
        e.mem.set_f32(actor + 0x84, eye);
        e.mem.set_f32(actor + 0x7c, -(2.0f32).powi(-25));
        e.mem.set_f32(actor + 0xb0, 2.0);
        vec![package, actor, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn pl_target_is_actor() {
    Diff::new(entry!(0x0067_8ec0, package_place::target_is_actor(u32, u32) -> bool))
        .pl_actor()
        .run()
        .assert_same();
}

#[test]
fn pl_actor_process_allows() {
    Diff::new(entry!(
        0x0067_7760,
        package_place::actor_process_allows(u32, u32) -> u8
    ))
    .pl_actor()
    .run()
    .assert_same();
}

/// `CalculateProcedureType`'s cases: the place world's, with the line it formats and drops for an
/// invalid package (264 bytes), `SetPackType`'s own one-line bodies and the location's radius test
/// (`00454b70`).
trait PtCases {
    fn pt(self) -> Diff;
}

impl PtCases for Diff {
    fn pt(self) -> Diff {
        self.pl_caller()
            .ignore_calls(PF_OWN_IN_PLACE)
            .ignore_calls(&[0x0045_4b70])
            .local_at(0x00ec_623a, 0, 0x108)
    }
}

/// `CalculateProcedureType` for the package types 0, 1 and 2 (their target, own location and
/// second location from the pool) with no reference, an actor or another reference.
#[test]
fn pl_calculate_procedure_type() {
    Diff::new(entry!(
        0x0067_77b0,
        package_place::calculate_procedure_type(u32, u32)
    ))
    .pt()
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(PL_SEEDS),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        let (pool, package, _) = pl_case(e, case.word(0), case.word(1));
        let reference = [0, pool.refs[0], pool.refs[3]][case.word(2) as usize];
        vec![package, reference]
    })
    .run()
    .assert_same();
}

/// The package types past 2: every one of the exe's table, the ones it does not know (0xb, 0x11,
/// 0x13, 0x19) and types past 0x24 and below 0.
const PT_FIXED_TYPES: &[u32] = &[
    3, 4, 5, 6, 7, 8, 9, 10, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16,
    0x17, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x30,
    0x7f, 0x80, 0xff,
];

#[test]
fn pl_calculate_procedure_type_fixed() {
    Diff::new(entry!(
        0x0067_77b0,
        package_place::calculate_procedure_type(u32, u32)
    ))
    .pt()
    .inputs(&[Input::Of(PT_FIXED_TYPES), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let (_, package, _) = pl_case(e, 3, case.word(1));
        e.mem.set_u8(package + 0x20, case.word(0) as u8);
        vec![package, 0]
    })
    .run()
    .assert_same();
}

/// Form types in, beside and out of the procedure type's tables, and the object types 0 to 0x10.
const PT_TABLE_VALUES: &[u32] = &[
    0, 1, 5, 6, 9, 10, 0xb, 0xc, 0xd, 0xe, 0xf, 0x10, 0x14, 0x15, 0x16, 0x1b, 0x1c, 0x1d, 0x20,
    0x21, 0x22, 0x25, 0x26, 0x27, 0x28, 0x2a, 0x2b, 0x2c, 0x49,
];

/// `CalculateProcedureType`'s tables: the package types 0 and 2 with a target of each type standing
/// for each value (a reference's base form of that type, an object of that type, that object
/// type, or for type 3 the reference handed in, whose base form is of that type).
#[test]
fn pl_procedure_type_tables() {
    Diff::new(entry!(
        0x0067_77b0,
        package_place::calculate_procedure_type(u32, u32)
    ))
    .pt()
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(PT_TABLE_VALUES),
    ])
    .setup(|e, case| {
        let (pool, package, _) = pl_case(e, case.word(0), 5);
        let value = case.word(2);
        let reference = pool.refs[0];
        let base = e.mem.u32(reference + 0x20);
        e.mem.set_u8(base + 4, value as u8);
        let target = e.mem.alloc(0x10);
        e.mem.set_u8(target, case.word(1) as u8);
        let held = match case.word(1) {
            0 => reference,
            1 => base,
            2 => value,
            _ => 0,
        };
        e.mem.set_u32(target + 4, held);
        e.mem.set_u32(package + 0x30, target);
        vec![package, reference]
    })
    .run()
    .assert_same();
}

#[test]
fn pl_set_pack_flag_10000() {
    Diff::new(entry!(0x0067_4f30, package::set_pack_flag_10000(u32, u8)))
        .pl()
        .inputs(&[
            Input::Of(PF_WORDS),
            Input::Of(PF_BYTES),
            Input::Of(&[0x0001_2345, 0xff00_0001, 0xfeff_ffff]),
        ])
        .setup(|e, case| {
            world(e);
            let p = pf_flags(e, case.word(0));
            e.mem.set_u32(p, VTABLE);
            e.mem.set_u32(p + 0xc, case.word(2));
            vec![p, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_use_weapon_data_held() {
    Diff::new(entry!(0x0067_58f0, package::use_weapon_data_held(u32) -> u32))
        .pl_packages()
        .run()
        .assert_same();
}

#[test]
fn pl_patrol_data() {
    Diff::new(entry!(0x0067_5920, package::patrol_data(u32) -> u32))
        .pl_packages()
        .run()
        .assert_same();
}

#[test]
fn pl_follow_data() {
    Diff::new(entry!(0x0067_5950, package::follow_data(u32) -> u32))
        .pl_packages()
        .run()
        .assert_same();
}

#[test]
fn pl_type_e_data() {
    Diff::new(entry!(0x0067_5980, package::type_e_data(u32) -> u32))
        .pl_caller()
        .inputs(&[Input::Of(&[0xe, 0xd, 1, 0]), Input::Of(PL_SEEDS)])
        .setup(|e, case| {
            let (_, package, _) = pl_case(e, case.word(0), case.word(1));
            vec![package]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_escort_data() {
    Diff::new(entry!(0x0067_59b0, package::escort_data(u32) -> u32))
        .pl_packages()
        .run()
        .assert_same();
}

#[test]
fn pl_escort_follow_distance() {
    Diff::new(entry!(0x0067_84c0, package::escort_follow_distance(u32) -> u32))
        .pl_packages()
        .run()
        .assert_same();
}

#[test]
fn pl_is_interrupt_package() {
    Diff::new(entry!(0x0067_8610, package::is_interrupt_package(u32) -> bool))
        .pl()
        .inputs(&[Input::Of(&[
            0, 0x11, 0x12, 0x15, 0x19, 0x1a, 0x1b, 0x1d, 0x1e, 0x1f, 0x22, 0x24, 0x25, 0xff, 0x80,
        ])])
        .setup(|e, case| {
            world(e);
            let p = pf_flags(e, 0);
            e.mem.set_u8(p + 0x20, case.word(0) as u8);
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn pl_should_reserve_target() {
    Diff::new(entry!(0x0067_8d00, package::should_reserve_target(u32) -> bool))
        .pl()
        .inputs(&[Input::Of(&[
            0,
            1,
            2,
            3,
            5,
            6,
            0x19,
            0x1a,
            0x1b,
            0xffff_ffff,
            0x8000_0002,
        ])])
        .setup(|e, case| {
            world(e);
            let p = pf_flags(e, 0);
            e.mem.set_u32(p + 0x18, case.word(0));
            vec![p]
        })
        .run()
        .assert_same();
}

/// The form types the object type functions tell apart, and a few they don't.
const PO_FORM_TYPES: &[u32] = &[
    0x13, 0x14, 0x15, 0x16, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 0x1f, 0x26, 0x27, 0x28, 0x29,
    0x2a, 0x2b, 0x2c, 0x2e, 0x2f, 0x32, 0x67, 0x6c, 0x73, 0x74, 0x70,
];

/// A form of `kind`: its member's flag and the type 0x28 kind byte (+0xf4) by `variant`, the
/// effect list's three test bytes.
fn po_form(e: &mut Engine, kind: u32, variant: u32) -> u32 {
    let f = e.mem.alloc(0x100);
    e.mem.set_u32(f, PL_FORM_VT);
    e.mem.set_u8(f + 4, kind as u8);
    e.mem.set_u32(f + 0x3c, PL_MEMBER_VT);
    e.mem.set_u8(f + 0x40, (variant & 1) as u8);
    e.mem.set_u8(
        f + 0xf4,
        [0xffu8, 0, 2, 3, 13, 14, 0x80, 1][(variant & 7) as usize],
    );
    for k in 0..3 {
        e.mem
            .set_u8(f + 0x24 + 0x10 + k, ((variant >> k) & 1) as u8);
    }
    f
}

#[test]
fn po_object_type_from_form() {
    Diff::new(entry!(0x0067_9ba0, package::object_type_from_form(u32) -> i32))
        .pl()
        .inputs(&[
            Input::Of(PO_FORM_TYPES),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        ])
        .setup(|e, case| {
            po_world(e);
            if case.word(1) == 8 {
                return vec![0];
            }
            vec![po_form(e, case.word(0), case.word(1))]
        })
        .run()
        .assert_same();
}

#[test]
fn po_form_matches_object_type() {
    Diff::new(entry!(0x0067_9e00, package::form_matches_object_type(u32, i32) -> bool))
        .pl()
        .max_cases(8192)
        .inputs(&[
            Input::Of(PO_FORM_TYPES),
            Input::Of(&[
                0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 22, 23,
                24, 25, 26, 27, 28, 29,
            ]),
            Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8]),
        ])
        .setup(|e, case| {
            po_world(e);
            if case.word(2) == 8 {
                return vec![0, case.word(1)];
            }
            vec![po_form(e, case.word(0), case.word(2)), case.word(1)]
        })
        .run()
        .assert_same();
}

/// The save functions' world: the save/load object (its version byte, position and current
/// forms' records), the size logging flag, the raw save and load, the save buffer's write and
/// read, the location's and target's save functions and the data object's slots, each leaving a
/// mark.
const PS_SAVE: u32 = 0x0302_0400;
const PS_DATA_VT: u32 = 0x0302_0600;
const PS_FN: u32 = 0x00ff_e000;

fn ps_world(e: &mut Engine, seed: u32) {
    pf_world(e);
    // The form map finds a form with the test vtable (its name slot answers).
    e.mem.set_u32(FORM_MAP, 0x0101_0400);
    set_found(e, true);
    let named = form(e, 0x49, 0, 0x0001_2345);
    e.mem.set_u32(LOOKUP_VALUE, named);
    e.mem.set_u32(SAVE_LOAD_GAME, PS_SAVE);
    e.mem.set_u8(
        PS_SAVE + 0x80,
        pick(seed, 1, &[0x1e, 0x1f, 0x40, 0x59, 0x5a]),
    );
    // The stream position is the address the next bytes go to (the block length is patched there).
    let stream = e.mem.alloc(0x400);
    e.mem.set_u32(PS_SAVE + 0x14, stream);
    e.mem.set_u8(0x011d_e4e8 + 4, pick(seed, 2, &[0u8, 1]));
    // The records of the forms being loaded and saved (the form id, flags at +5, version at +9).
    for (at, k) in [(0x84u32, 3u32), (0x88, 4)] {
        let record = if pick(seed, k, &[false, true]) {
            let r = e.mem.alloc(0x10);
            e.mem.set_u32(r, 0x0001_2345);
            e.mem.set_u32(r + 5, 0x0000_0410);
            e.mem.set_u8(r + 9, 0x52);
            r
        } else {
            0
        };
        e.mem.set_u32(PS_SAVE + at, record);
    }
    // The raw save and load move the stream position by the size (the load from a pattern, with
    // the BLOK tag where the seed says so).
    e.register(0x0085_79b0, |e, a| {
        let p = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, p.wrapping_add(a[2]));
        e.mem
            .set_u32(a[0] + 0x20, e.mem.u32(a[0] + 0x20) ^ e.mem.u32(a[1]));
        ret(0)
    });
    let tag: u32 = pick(seed, 5, &[0x424c_4f4b, 0x424c_4f4b, 0x1234_5678]);
    e.mem.set_u32(PL_STATE + 0x54, tag);
    e.mem
        .set_u32(PL_STATE + 0x58, pick(seed, 6, &[19, 23, 27, 0x20, 2]));
    e.register(0x0085_79e0, |e, a| {
        let tag = e.mem.u32(PL_STATE + 0x54);
        let length = e.mem.u32(PL_STATE + 0x58) as u16;
        let p = e.mem.u32(a[0] + 0x14);
        for k in 0..a[2] {
            let byte = if a[2] == 4 && k < 4 && e.mem.u32(a[0] + 0x24) == 0 {
                tag.to_le_bytes()[k as usize]
            } else {
                (p.wrapping_add(k).wrapping_mul(0x3b) >> 2) as u8
            };
            e.mem.set_u8(a[1] + k, byte);
        }
        if a[2] == 2 {
            // The block length: what is read for some parts, more or less for the others.
            e.mem.set_u16(a[1], length);
        }
        if a[2] == 1 {
            e.mem.set_u8(a[1], (p & 7) as u8);
        }
        e.mem.set_u32(a[0] + 0x24, 1);
        e.mem.set_u32(a[0] + 0x14, p.wrapping_add(a[2]));
        ret(0)
    });
    e.register(0x0086_5e50, |e, a| {
        e.mem
            .set_u32(a[0] + 4, e.mem.u32(a[0] + 4).wrapping_add(a[2]));
        e.mem
            .set_u32(a[0] + 8, e.mem.u32(a[0] + 8) ^ e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0086_4980, |e, a| {
        let p = e.mem.u32(a[0] + 4);
        for k in 0..a[2] {
            e.mem
                .set_u8(a[1] + k, (p.wrapping_add(k).wrapping_mul(0x51) >> 3) as u8);
        }
        if a[2] == 1 {
            // The parts byte: the data object's bit only for a package that has one.
            let mask = e.mem.u8(PL_STATE + 0x50);
            e.mem.set_u8(a[1], (p as u8 | 1) & mask);
        }
        e.mem.set_u32(a[0] + 4, p.wrapping_add(a[2]));
        ret(0)
    });
    e.register(0x0067_fa00, ps_part::<0>);
    e.register(0x0067_faa0, ps_part::<1>);
    e.register(0x0067_fb20, ps_part::<2>);
    e.register(0x0067_fb60, ps_part::<3>);
    e.register(0x0067_fbe0, ps_part::<4>);
    e.register(0x0067_fc50, ps_part::<5>);
    // The target's save functions run for real: the old save's numeric id writer and reader move
    // the stream like the raw ones; the save buffer's form id and the load buffer's form id reader.
    e.register(0x0085_7a10, |e, a| {
        let p = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[0] + 0x14, p.wrapping_add(a[2]));
        e.mem
            .set_u32(a[0] + 0x28, e.mem.u32(a[0] + 0x28) ^ e.mem.u32(a[1]));
        ret(0)
    });
    e.register(0x0085_7aa0, |e, a| {
        let p = e.mem.u32(a[0] + 0x14);
        e.mem.set_u32(a[1], p.wrapping_mul(0x9e37_79b9) >> 4);
        e.mem.set_u32(a[0] + 0x14, p.wrapping_add(a[2]));
        ret(1)
    });
    e.register(0x0086_5df0, |e, a| {
        e.mem.set_u32(a[0] + 4, e.mem.u32(a[0] + 4).wrapping_add(4));
        e.mem.set_u32(a[0] + 0xc, e.mem.u32(a[0] + 0xc) ^ a[1]);
        ret(0)
    });
    e.register(0x0086_48e0, |e, a| {
        let p = e.mem.u32(a[0] + 4);
        e.mem.set_u32(a[1], p.wrapping_mul(0x85eb_ca6b) >> 3);
        e.mem.set_u32(a[0] + 4, p.wrapping_add(4));
        ret(0)
    });
    e.register(0x0067_f990, |e, a| ret(u32::from(e.mem.u8(a[0])) + 9));
    for slot in [0x14u32, 0x18, 0x1c] {
        e.mem.set_u32(PS_DATA_VT + slot, PS_FN + slot);
    }
    e.register(PS_FN + 0x14, ps_slot::<0x14>);
    e.register(PS_FN + 0x18, ps_slot::<0x18>);
    e.register(PS_FN + 0x1c, ps_slot::<0x1c>);
}

/// The location's `K`th save function: a mark in the object, the stream moved on.
fn ps_part<const K: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    let buffer = a.get(1).copied().unwrap_or(0);
    e.mem
        .set_u32(a[0] + 8, 0x5a00_0000 | K << 8 | (buffer & 0xff));
    let p = e.mem.u32(PS_SAVE + 0x14);
    e.mem.set_u32(PS_SAVE + 0x14, p.wrapping_add(4));
    ret(0)
}

/// The data object's slot `S`: a mark in the object.
fn ps_slot<const S: u32>(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[0] + 0x20, S << 16 | (a[1] & 0xffff));
    ret(0)
}

/// A package for the save functions: its id (created or not), flags, procedure word, and a
/// location, target and data object each now and then.
fn ps_package(e: &mut Engine, seed: u32) -> u32 {
    let p = e.mem.alloc(0x80);
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u8(p + 4, PACKAGE_FORM_TYPE);
    e.mem.set_u32(
        p + 0xc,
        pick(
            seed,
            10,
            &[0x0001_2345, 0xff00_0001, 0xfeff_ffff, 0xff12_3456],
        ),
    );
    e.mem.set_u32(p + 0x18, mix(seed, 11));
    e.mem.set_u32(p + 0x1c, pick(seed, 12, PF_WORDS));
    e.mem.set_u32(p + 0x20, mix(seed, 13));
    e.mem.set_u32(p + 0x24, mix(seed, 14));
    for (at, size, k) in [(0x2cu32, 0xcu32, 15u32), (0x30, 0x10, 16), (0x28, 0x24, 17)] {
        if pick(seed, k, &[false, true, true]) {
            let object = e.mem.alloc(size);
            e.mem.set_u8(object, pick(seed, k + 10, &[0u8, 3, 7]));
            if at == 0x28 {
                e.mem.set_u32(object, PS_DATA_VT);
            }
            e.mem.set_u32(p + at, object);
        }
    }
    let mask = if e.mem.u32(p + 0x28) != 0 { 7 } else { 3 };
    e.mem.set_u8(PL_STATE + 0x50, mask);
    p
}

const PS_SEEDS: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47,
];

trait PsCases {
    fn ps(self) -> Diff;
    fn ps_buffer(self) -> Diff;
}

impl PsCases for Diff {
    /// A package and the save/load object from each seed.
    fn ps(self) -> Diff {
        self.pl()
            .goes_by_address(&[0x0086_5df0])
            .inputs(&[Input::Of(PS_SEEDS)])
            .setup(|e, case| {
                ps_world(e, case.word(0));
                vec![ps_package(e, case.word(0))]
            })
    }
    /// A package and a save buffer (its position, save kind at +0x17 and flags at +0x2c).
    fn ps_buffer(self) -> Diff {
        self.pl()
            .goes_by_address(&[0x0086_5df0])
            .inputs(&[Input::Of(PS_SEEDS), Input::Of(PF_WORDS)])
            .setup(|e, case| {
                ps_world(e, case.word(0));
                let p = ps_package(e, case.word(0));
                let buffer = e.mem.alloc(0x40);
                e.mem.set_u32(buffer + 0x17, case.word(1));
                e.mem.set_u32(buffer + 0x2c, case.word(1).rotate_left(7));
                vec![p, buffer]
            })
    }
}

#[test]
fn ps_save_size() {
    Diff::new(entry!(0x0067_8fd0, package_save::save_size(u32) -> u16))
        .ps()
        .run()
        .assert_same();
}

#[test]
fn ps_save_old() {
    Diff::new(entry!(0x0067_9120, package_save::save_old(u32)))
        .ps()
        .run()
        .assert_same();
}

#[test]
fn ps_load_old() {
    Diff::new(entry!(0x0067_9340, package_save::load_old(u32)))
        .ps()
        .run()
        .assert_same();
}

#[test]
fn ps_after_load() {
    Diff::new(entry!(0x0067_96c0, package_save::after_load(u32)))
        .ps()
        .run()
        .assert_same();
}

#[test]
fn ps_load_form_flags() {
    Diff::new(entry!(
        0x0067_9700,
        package_save::load_form_flags(u32, u32, u32)
    ))
    .pl()
    .inputs(&[
        Input::Of(PS_SEEDS),
        Input::Of(&[0, 0x8000_0000, 0x4000_0000, 0xc000_0000, 0x0000_0020]),
    ])
    .setup(|e, case| {
        ps_world(e, case.word(0));
        vec![ps_package(e, case.word(0)), case.word(1), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn ps_clear_form_flags() {
    Diff::new(entry!(
        0x0067_9760,
        package_save::clear_form_flags(u32, u32)
    ))
    .pl()
    .inputs(&[
        Input::Of(PS_SEEDS),
        Input::Of(&[0, 0x8000_0000, 0x4000_0000, 0xc000_0000, 0x0000_0020]),
    ])
    .setup(|e, case| {
        ps_world(e, case.word(0));
        vec![ps_package(e, case.word(0)), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn ps_save_game() {
    Diff::new(entry!(0x0067_97c0, package_save::save_game(u32, u32)))
        .ps_buffer()
        .run()
        .assert_same();
}

#[test]
fn ps_load_game() {
    Diff::new(entry!(0x0067_98c0, package_save::load_game(u32, u32)))
        .ps_buffer()
        .run()
        .assert_same();
}

#[test]
fn ps_init_load_game() {
    Diff::new(entry!(0x0067_9a90, package_save::init_load_game(u32, u32)))
        .ps_buffer()
        .run()
        .assert_same();
}

#[test]
fn ps_clear_loaded_flags() {
    Diff::new(entry!(
        0x0067_9b10,
        package_save::clear_loaded_flags(u32, u32)
    ))
    .ps_buffer()
    .run()
    .assert_same();
}

// ---- `PackageTarget` (`package_target`) ----

/// Others' one-line bodies the target's functions do in place: the value's getter and setter, the
/// radius's, a form's id and the chunk's zeroing (`memset`'s wrapper).
const TG_IN_PLACE: &[u32] = &[
    0x0044_ddc0,
    0x0040_3550,
    0x0084_d030,
    0x0063_f790,
    0x0084_e3a0,
    0x0040_3d30,
];
/// The target's own one-line bodies its callers do in place (its type, getters and setters):
/// listed only in callers' tests.
const TG_OWN_IN_PLACE: &[u32] = &[
    0x0051_9b00,
    0x0068_0020,
    0x0068_0050,
    0x0068_0080,
    0x0068_0110,
    0x0068_0140,
    0x0068_0170,
];
const TG_SEEDS: &[u32] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
/// The words the type setter and the word setters take: the types, ones whose low byte is a type,
/// a form.
const TG_WORDS: &[u32] = &[0, 1, 2, 3, 4, 0xff, 0x100, 0x102, 0xffff_ffff, 0x0101_0e00];

/// A target from `seed`: type 0 to 3 (or 0xff), for types 0 and 1 a form of its own (id from the
/// seed) or none, for type 2 an object type, else a word; a value and a radius (a signalling NaN,
/// a quiet one, -0.0 among them).
fn tg_target(e: &mut Engine, seed: u32) -> u32 {
    let t = e.mem.alloc(0x10);
    let kind = pick(seed, 40, &[0u8, 1, 2, 3, 0, 1, 0xff]);
    e.mem.set_u8(t, kind);
    let held = match kind {
        0 | 1 if pick(seed, 41, &[true, true, false]) => {
            let form = e.mem.alloc(0x20);
            e.mem.set_u32(form, VTABLE);
            e.mem.set_u32(form + 0xc, mix(seed, 42) | 0x0100_0000);
            form
        }
        0 | 1 => 0,
        2 => pick(seed, 43, &[0, 0xe, 0xf, 0x10]),
        _ => mix(seed, 44),
    };
    e.mem.set_u32(t + 4, held);
    e.mem
        .set_u32(t + 8, pick(seed, 45, &[0, 5, 0xffff_ffff, 0x8000_0000]));
    e.mem.set_u32(
        t + 0xc,
        pick(
            seed,
            46,
            &[
                0,
                0x4020_0000,
                0xbf80_0000,
                0x7f80_0001,
                0x7fc0_0000,
                0x8000_0000,
            ],
        ),
    );
    t
}

trait TgCases {
    fn tg(self) -> Diff;
    fn tg_caller(self) -> Diff;
    fn tg_one(self) -> Diff;
    fn tg_word(self) -> Diff;
    fn tg_pair(self) -> Diff;
    fn tg_saved(self) -> Diff;
}

impl TgCases for Diff {
    /// The getters and setters: the type byte's getter (`00519b00`) in place.
    fn tg(self) -> Diff {
        self.forms()
            .ignore_calls(TG_IN_PLACE)
            .ignore_calls(&[0x0051_9b00])
    }
    /// The functions that do the target's own getters and word setters in place.
    fn tg_caller(self) -> Diff {
        self.tg().ignore_calls(TG_OWN_IN_PLACE)
    }
    /// A target from each seed.
    fn tg_one(self) -> Diff {
        self.inputs(&[Input::Of(TG_SEEDS)]).setup(|e, case| {
            world(e);
            vec![tg_target(e, case.word(0))]
        })
    }
    /// A target from each seed and one of [`TG_WORDS`].
    fn tg_word(self) -> Diff {
        self.inputs(&[Input::Of(TG_SEEDS), Input::Of(TG_WORDS)])
            .setup(|e, case| {
                world(e);
                vec![tg_target(e, case.word(0)), case.word(1)]
            })
    }
    /// A target and another: none, a copy of it, the copy with one field changed (the type, the
    /// word, the value, the radius to its other zero or to a NaN), or one from another seed.
    fn tg_pair(self) -> Diff {
        self.inputs(&[Input::Of(TG_SEEDS), Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
            .setup(|e, case| {
                world(e);
                let a = tg_target(e, case.word(0));
                let b = match case.word(1) {
                    0 => 0,
                    7 => tg_target(e, case.word(0) ^ 0x35),
                    change => {
                        let b = e.mem.alloc(0x10);
                        for k in 0..4 {
                            let w = e.mem.u32(a + 4 * k);
                            e.mem.set_u32(b + 4 * k, w);
                        }
                        match change {
                            2 => e.mem.set_u8(b, e.mem.u8(a) ^ 1),
                            3 => e.mem.set_u32(b + 4, e.mem.u32(a + 4) ^ 0x40),
                            4 => e.mem.set_u32(b + 8, e.mem.u32(a + 8) ^ 1),
                            5 => e.mem.set_u32(b + 0xc, e.mem.u32(a + 0xc) ^ 0x8000_0000),
                            6 => e.mem.set_u32(b + 0xc, 0x7fc0_0000),
                            _ => {}
                        }
                        b
                    }
                };
                vec![a, b]
            })
    }
    /// A target from each seed and the save world (the old save object and the buffers).
    fn tg_saved(self) -> Diff {
        self.goes_by_address(&[0x0086_5df0])
            .inputs(&[Input::Of(TG_SEEDS)])
            .setup(|e, case| {
                ps_world(e, case.word(0));
                let buffer = e.mem.alloc(0x40);
                vec![tg_target(e, case.word(0)), buffer]
            })
    }
}

#[test]
fn tg_target_type() {
    Diff::new(entry!(0x0051_9b00, package_target::targ_type(u32) -> u8))
        .forms()
        .ignore_calls(TG_IN_PLACE)
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_construct() {
    Diff::new(entry!(0x0067_ff70, package_target::construct(u32) -> u32))
        .tg()
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_assign() {
    Diff::new(entry!(0x0067_ffa0, package_target::assign(u32, u32) -> u32))
        .tg_caller()
        .inputs(&[Input::Of(TG_SEEDS), Input::Of(TG_SEEDS)])
        .setup(|e, case| {
            world(e);
            let a = tg_target(e, case.word(0));
            let b = tg_target(e, case.word(1) ^ 0x77);
            vec![a, b]
        })
        .run()
        .assert_same();
}

#[test]
fn tg_reference() {
    Diff::new(entry!(0x0068_0020, package_target::targ_reference(u32) -> u32))
        .tg()
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_object() {
    Diff::new(entry!(0x0068_0050, package_target::targ_object(u32) -> u32))
        .tg()
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_object_type() {
    Diff::new(entry!(0x0068_0080, package_target::targ_object_type(u32) -> u32))
        .tg()
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_set_type() {
    Diff::new(entry!(0x0068_00b0, package_target::set_targ_type(u32, u32)))
        .tg()
        .tg_word()
        .run()
        .assert_same();
}

#[test]
fn tg_set_reference() {
    Diff::new(entry!(
        0x0068_0110,
        package_target::set_targ_reference(u32, u32)
    ))
    .tg()
    .tg_word()
    .run()
    .assert_same();
}

#[test]
fn tg_set_object() {
    Diff::new(entry!(
        0x0068_0140,
        package_target::set_targ_object(u32, u32)
    ))
    .tg()
    .tg_word()
    .run()
    .assert_same();
}

#[test]
fn tg_set_object_type() {
    Diff::new(entry!(
        0x0068_0170,
        package_target::set_targ_object_type(u32, u32)
    ))
    .tg()
    .tg_word()
    .run()
    .assert_same();
}

#[test]
fn tg_copy() {
    Diff::new(entry!(0x0068_01a0, package_target::copy(u32, u32)))
        .tg_caller()
        .tg_pair()
        .run()
        .assert_same();
}

#[test]
fn tg_compare() {
    Diff::new(entry!(0x0068_0220, package_target::compare(u32, u32) -> u8))
        .tg_caller()
        .tg_pair()
        .run()
        .assert_same();
}

#[test]
fn tg_save() {
    Diff::new(entry!(0x0068_02f0, package_target::save(u32, u32)))
        .tg_caller()
        .local_at(0x0048_5990, 1, 0x10)
        .local_at(0x0067_ff10, 0, 0x10)
        .inputs(&[Input::Of(TG_SEEDS), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(1) as u8);
            vec![tg_target(e, case.word(0)), 0x5444_5450]
        })
        .run()
        .assert_same();
}

/// `InitItem` for each target, with an owner named or not (the package always hands itself), the lookup finding a form or
/// not and the cast answering a reference or none.
#[test]
fn tg_init_item() {
    Diff::new(entry!(0x0068_03b0, package_target::init_item(u32, u32)))
        .tg_caller()
        .local_at(0x0048_5d50, 0, 4)
        .inputs(&[
            Input::Of(TG_SEEDS),
            Input::Of(&[1, 2]),
            Input::Flag,
            Input::Flag,
        ])
        .setup(|e, case| {
            ps_world(e, case.word(0));
            set_found(e, case.word(2) != 0);
            let named = e.mem.u32(LOOKUP_VALUE);
            give_casts(
                e,
                named,
                &[TYPE_TES_FORM],
                &[(
                    TYPE_TES_OBJECT_REFR,
                    if case.word(3) != 0 { 0x0101_0e40 } else { 0 },
                )],
            );

            let target = tg_target(e, case.word(0));
            // The word at +4 is the form id the record held.
            e.mem.set_u32(target + 4, mix(case.word(0), 47));
            let owner = pf_package(e, 0, case.word(0));
            e.mem.set_u32(owner + 0x30, u32::from(case.word(1) == 2));
            vec![target, owner]
        })
        .run()
        .assert_same();
}

#[test]
fn tg_save_size() {
    Diff::new(entry!(0x0068_0520, package_target::save_size(u32) -> u16))
        .tg()
        .tg_one()
        .run()
        .assert_same();
}

#[test]
fn tg_save_old() {
    Diff::new(entry!(0x0068_0590, package_target::save_old(u32)))
        .tg()
        .local_at(0x0085_7a10, 1, 4)
        .tg_saved()
        .run()
        .assert_same();
}

#[test]
fn tg_load_old() {
    Diff::new(entry!(0x0068_0640, package_target::load_old(u32)))
        .tg()
        .local_at(0x0085_7aa0, 1, 4)
        .tg_saved()
        .run()
        .assert_same();
}

#[test]
fn tg_after_load() {
    Diff::new(entry!(0x0068_06e0, package_target::after_load(u32)))
        .tg()
        .tg_saved()
        .run()
        .assert_same();
}

#[test]
fn tg_save_game() {
    Diff::new(entry!(0x0068_0720, package_target::save_game(u32, u32)))
        .tg()
        .tg_saved()
        .run()
        .assert_same();
}

#[test]
fn tg_load_game() {
    Diff::new(entry!(0x0068_07b0, package_target::load_game(u32, u32)))
        .tg()
        .tg_saved()
        .run()
        .assert_same();
}

#[test]
fn tg_init_load_game() {
    Diff::new(entry!(
        0x0068_0830,
        package_target::init_load_game(u32, u32)
    ))
    .tg()
    .tg_saved()
    .run()
    .assert_same();
}

// ---- `TESPackage`'s parts' setters, `Copy`, `Compare`, the linked reference test and the specific
// flag 0x40 (`package`), and its record's save and reader (`package_record`) ----

/// The doubles' slots (each at `PR_FN + slot`), the idle collections' and combat styles' vtables.
const PR_FN: u32 = 0x00ff_a000;
const PR_IDLE_VT: u32 = 0x0300_7d00;
const PR_STYLE_VT: u32 = 0x0300_7e00;
/// The package data classes' vtables, each given the data doubles' slots: deleting destructor,
/// copy, compare, save.
const PR_DATA_VTABLES: [u32; 9] = [
    PF_DATA_VTABLE,
    0x0106_8860,
    0x0106_8884,
    0x0106_88ac,
    0x0106_8938,
    0x0106_8960,
    0x0106_8988,
    0x0106_89e4,
    0x0106_8a0c,
];
/// The bodies these functions do in place or leave out, besides [`PF_IN_PLACE`]: the schedule's
/// address, the flags' getter and setter and the schedule chunk's swap.
const PR_IN_PLACE: &[u32] = &[0x0041_d8a0, 0x0044_1110, 0x0050_f9a0, 0x0060_ce80];
/// The target's bodies its typed functions do in place, but `memset`, which the reader calls.
const PR_TG_IN_PLACE: &[u32] = &[0x0044_ddc0, 0x0040_3550, 0x0084_d030, 0x0063_f790];
/// A file's own words: its record's form type, its chunk list (tag, size, data) and the chunk it
/// is at, and the chunk count.
const PR_FILE_TYPE: u32 = 0x10;
const PR_FILE_CHUNKS: u32 = 0x14;
const PR_FILE_AT: u32 = 0x18;
const PR_FILE_COUNT: u32 = 0x1c;
/// The package's data object, and the last of its three event actions.
const PR_DATA_AT: u32 = 0x28;
const PR_LAST_EVENT_ACTION: u32 = 0x6c;

/// The data doubles: the copy marks +0x10 with the other's word, the compare tells +0x10 apart,
/// the save flips +0x18.
fn pr_data_doubles(e: &mut Engine) {
    e.map(0x0106_8000, 0x1000);
    for vtable in PR_DATA_VTABLES {
        e.mem.set_u32(vtable, PF_FN);
        for slot in [4, 8, 0xc] {
            e.mem.set_u32(vtable + slot, PR_FN + slot);
        }
    }
    e.register(PR_FN + 4, |e, a| {
        let theirs = if a[1] == 0 { 0 } else { e.mem.u32(a[1] + 0x10) };
        e.mem.set_u32(a[0] + 0x10, theirs ^ 0x4444);
        ret(0)
    });
    e.register(PR_FN + 8, |e, a| pr_words_differ(e, a, &[0x10]));
    e.register(PR_FN + 0xc, |e, a| {
        let w = e.mem.u32(a[0] + 0x18);
        e.mem.set_u32(a[0] + 0x18, w ^ 1);
        ret(0)
    });
}

/// The package world, the data doubles, the idle collections' and combat styles' slots and the
/// doubles of the callees by address.
fn pr_world(e: &mut Engine) {
    pf_world(e);
    pr_data_doubles(e);
    e.mem.set_u32(PR_IDLE_VT + 8, PR_FN + 0x108);
    e.mem.set_u32(PR_IDLE_VT + 0xc, PR_FN + 0x10c);
    e.mem.set_u32(PR_STYLE_VT + 0x10c, PR_FN + 0x20c);
    e.register(PR_FN + 0x108, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1] ^ 0x0108);
        ret(0)
    });
    e.register(PR_FN + 0x10c, |e, a| pr_words_differ(e, a, &[4]));
    e.register(PR_FN + 0x20c, |e, a| pr_words_differ(e, a, &[0xc]));
    e.register(0x0067_0b60, |e, a| {
        e.mem.set_u32(a[0] + 4, 0xdead_0000 | a[1]);
        ret(a[0])
    });
    e.register(0x0047_9790, |e, a| {
        e.mem.set_u32(a[0], PR_IDLE_VT);
        e.mem.set_u32(a[0] + 4, 0x7979);
        ret(a[0])
    });
    e.register(0x0068_0a70, |e, a| {
        for k in 0..2 {
            let w = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w ^ a[2] ^ 0x0a70);
        }
        ret(a[0])
    });
    e.register(0x0068_0b70, |e, a| pr_words_differ(e, a, &[0]));
    e.register(0x0067_f600, |e, a| {
        let differs = pr_words_differ(e, a, &[0, 4, 8]).eax;
        ret(differs | 0x100)
    });
    e.register(0x0067_dbf0, |e, a| pr_words_differ(e, a, &[0, 8]));
    e.register(0x0056_9b80, |e, a| ret(e.mem.u32(a[0])));
}

/// A comparison's double: whether the words at `offsets` of the two objects differ (the other one
/// missing differs).
fn pr_words_differ(e: &mut Engine, a: &[u32], offsets: &[u32]) -> Ret {
    let differs = a[1] == 0
        || offsets
            .iter()
            .any(|at| e.mem.u32(a[0] + at) != e.mem.u32(a[1] + at));
    ret(u32::from(differs))
}

fn pr_idles(e: &mut Engine, seed: u32) -> u32 {
    let idles = e.mem.alloc(0x10);
    e.mem.set_u32(idles, PR_IDLE_VT);
    // A collection of no idles, so its save and load have nothing to walk: the flags from the
    // seed, the count 0, no array and a timer.
    e.mem.set_u8(idles + 4, (mix(seed, 40) & 0xff) as u8);
    e.mem.set_u32(idles + 8, 0);
    e.mem.set_u32(idles + 0xc, mix(seed, 41));
    idles
}

fn pr_style(e: &mut Engine, seed: u32) -> u32 {
    let style = e.mem.alloc(0x10);
    e.mem.set_u32(style, PR_STYLE_VT);
    e.mem.set_u32(style + 0xc, mix(seed, 41));
    style
}

/// A package of type `kind` from `seed` with every part: its schedule, conditions' words, idle
/// collection, combat style and event actions' words.
fn pr_package(e: &mut Engine, kind: u32, seed: u32) -> u32 {
    let p = pf_package(e, kind, seed);
    set_schedule(e, p + 0x38, seed);
    e.mem.set_u32(p + 0x40, mix(seed, 42));
    e.mem.set_u32(p + 0x44, mix(seed, 43));
    let idles = pr_idles(e, seed);
    e.mem.set_u32(p + 0x34, idles);
    let style = pr_style(e, seed);
    e.mem.set_u32(p + 0x48, style);
    for (k, at) in [0x4cu32, 0x5c, 0x6c].into_iter().enumerate() {
        e.mem.set_u32(at + p, mix(seed, 44 + k as u32));
        e.mem.set_u32(at + p + 8, mix(seed, 47 + k as u32));
        e.mem.set_u32(at + p + 0xc, mix(seed, 50 + k as u32));
    }
    p
}

/// A copy of `p` holding copies of its parts (its data object's locations too).
fn pr_clone(e: &mut Engine, p: u32) -> u32 {
    let q = e.mem.alloc(0x80);
    copy_bytes(e, q, p, 0x80);
    for (at, size) in [(0x2c, 0xc), (0x30, 0x10), (0x34, 8), (0x48, 0x10)] {
        let part = e.mem.u32(p + at);
        if part != 0 {
            let c = e.mem.alloc(size);
            copy_bytes(e, c, part, size);
            e.mem.set_u32(q + at, c);
        }
    }
    let data = e.mem.u32(p + 0x28);
    if data != 0 {
        let c = e.mem.alloc(0x24);
        copy_bytes(e, c, data, 0x24);
        for at in [4, 8, 0xc] {
            let location = e.mem.u32(data + at);
            if location != 0 {
                let l = e.mem.alloc(0xc);
                copy_bytes(e, l, location, 0xc);
                e.mem.set_u32(c + at, l);
            }
        }
        e.mem.set_u32(q + 0x28, c);
    }
    q
}

/// Flips the word at `at` of the part `p` holds at `field`, when it holds one.
fn pr_flip_part(e: &mut Engine, p: u32, field: u32, at: u32) {
    let part = e.mem.u32(p + field);
    if part != 0 {
        let w = e.mem.u32(part + at);
        e.mem.set_u32(part + at, w ^ 1);
    }
}

/// Every location the data object of `p` holds: cleared, or (with `flip`) its word +4 flipped.
fn pr_data_locations(e: &mut Engine, p: u32, flip: bool) {
    let data = e.mem.u32(p + 0x28);
    if data == 0 {
        return;
    }
    for at in [4, 8, 0xc] {
        if flip {
            pr_flip_part(e, data, at, 4);
        } else {
            e.mem.set_u32(data + at, 0);
        }
    }
}

/// The package tests' cases: the package functions' and the bodies these do in place.
trait PrCases {
    fn pr(self) -> Diff;
}

impl PrCases for Diff {
    fn pr(self) -> Diff {
        self.forms()
            .ignore_calls(PF_IN_PLACE)
            .ignore_calls(PK_IN_PLACE)
            .ignore_calls(PR_TG_IN_PLACE)
            .ignore_calls(TG_OWN_IN_PLACE)
            .ignore_calls(PR_IN_PLACE)
    }
}

#[test]
fn pr_set_idle_collection() {
    Diff::new(entry!(0x0067_30a0, package::set_idle_collection(u32, u32)))
        .pr()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            pr_world(e);
            let p = e.mem.alloc(0x80);
            if case.word(0) != 0 {
                let idles = pr_idles(e, 1);
                e.mem.set_u32(p + 0x34, idles);
            }
            e.mem.set_u32(NEW_FAILS, case.word(2));
            let source = if case.word(1) != 0 { 0x0101_0e10 } else { 0 };
            vec![p, source]
        })
        // A new collection the allocation didn't give is copied into through its null vtable.
        .expect_stops(|case| case.word(0) == 0 && case.word(1) != 0 && case.word(2) != 0)
        .run()
        .assert_same();
}

#[test]
fn pr_set_schedule() {
    Diff::new(entry!(0x0067_3180, package::set_schedule(u32, u32)))
        .pr()
        .inputs(&[Input::Flag, Input::Of(PK_SEEDS)])
        .setup(|e, case| {
            pr_world(e);
            let p = e.mem.alloc(0x80);
            set_schedule(e, p + 0x38, case.word(1));
            let source = if case.word(0) != 0 {
                new_schedule(e, case.word(1) ^ 7)
            } else {
                0
            };
            vec![p, source]
        })
        .run()
        .assert_same();
}

#[test]
fn pr_set_conditions() {
    Diff::new(entry!(0x0067_3200, package::set_conditions(u32, u32)))
        .pr()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            pr_world(e);
            let p = e.mem.alloc(0x80);
            e.mem.set_u32(p + 0x40, 0x4040_4040);
            e.mem.set_u32(p + 0x44, 0x4444_4444);
            let source = if case.word(0) != 0 {
                let list = e.mem.alloc(8);
                e.mem.set_u32(list, 0x1234_5678);
                e.mem.set_u32(list + 4, 0x9abc_def0);
                list
            } else {
                0
            };
            vec![p, source]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

/// The types `Copy` and `Compare` take, and what the other package's type is in `Copy`: the same,
/// or one whose new data `SetPackType` builds none of.
const PR_TYPES: &[u32] = &[0xff, 0, 1, 2, 3, 8, 9, 0xc, 0xd, 0xf, 0x10, 0x1c];
const PR_OTHER_TYPES: &[u32] = &[0x100, 0, 4, 0xc, 0xff];

#[test]
fn pr_copy() {
    Diff::new(entry!(0x0067_3290, package::copy(u32, u32)))
        .pr()
        .ignore_calls(PF_OWN_IN_PLACE)
        .max_cases(2048)
        .inputs(&[
            Input::Of(PR_TYPES),
            Input::Of(PR_OTHER_TYPES),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            pr_world(e);
            let seed = case.word(2);
            let this = pr_package(e, case.word(0), seed);
            let kind = match case.word(1) {
                0x100 => case.word(0),
                kind => kind,
            };
            let other = pr_package(e, kind, seed ^ 0x55);
            let idles = case.word(4);
            if idles & 1 == 0 {
                e.mem.set_u32(this + 0x34, 0);
            }
            if idles & 2 == 0 {
                e.mem.set_u32(other + 0x34, 0);
            }
            give_casts(
                e,
                other,
                &[TYPE_TES_FORM],
                &[(TYPE_TES_PACKAGE, if case.word(3) != 0 { other } else { 0 })],
            );
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// What `Compare`'s cases change in the pair of packages (0 nothing).
const PR_CHANGES: &[u32] = &[
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32,
];

#[test]
fn pr_compare() {
    Diff::new(entry!(0x0067_3420, package::compare(u32, u32) -> bool))
        .pr()
        .max_cases(4096)
        .inputs(&[
            Input::Of(&[0xff, 0, 1, 0xc, 0xf, 0x10, 0x1c]),
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(PR_CHANGES),
        ])
        .setup(|e, case| {
            pr_world(e);
            let t = pr_package(e, case.word(0), case.word(1));
            let q = pr_clone(e, t);
            let found = if case.word(2) == 1 { 0 } else { q };
            give_casts(e, q, &[TYPE_TES_FORM], &[(TYPE_TES_PACKAGE, found)]);
            match case.word(2) {
                1 => {}
                2 => set_answer(e, COMPONENTS_COMPARE, 1),
                3 => e.mem.set_u8(q + 0x20, e.mem.u8(q + 0x20) ^ 1),
                4 => e.mem.set_u32(q + 0x1c, e.mem.u32(q + 0x1c) ^ 0x10),
                5 => e.mem.set_u16(q + 0x22, e.mem.u16(q + 0x22) ^ 1),
                6 => e.mem.set_u16(q + 0x24, e.mem.u16(q + 0x24) ^ 0x8000),
                7 => e.mem.set_u32(t + 0x34, 0),
                8 => e.mem.set_u32(q + 0x34, 0),
                9 => pr_flip_part(e, q, 0x34, 4),
                10 => e.mem.set_u32(t + 0x2c, 0),
                11 => e.mem.set_u32(q + 0x2c, 0),
                12 => pr_flip_part(e, q, 0x2c, 4),
                13 => pr_data_locations(e, t, false),
                14 => pr_data_locations(e, q, false),
                15 => pr_data_locations(e, q, true),
                16 => e.mem.set_u32(t + 0x30, 0),
                17 => e.mem.set_u32(q + 0x30, 0),
                18 => pr_flip_part(e, q, 0x30, 4),
                19 => e.mem.set_u8(q + 0x3b, e.mem.u8(q + 0x3b) ^ 1),
                20 => e.mem.set_u32(q + 0x40, e.mem.u32(q + 0x40) ^ 1),
                21 => e.mem.set_u32(t + 0x48, 0),
                22 => e.mem.set_u32(q + 0x48, 0),
                23 => pr_flip_part(e, q, 0x48, 0xc),
                24 => e.mem.set_u32(t + 0x28, 0),
                25 => e.mem.set_u32(q + 0x28, 0),
                26 => pr_flip_part(e, q, 0x28, 0x10),
                27 => e.mem.set_u32(q + 0x4c, e.mem.u32(q + 0x4c) ^ 1),
                28 => e.mem.set_u32(q + 0x5c, e.mem.u32(q + 0x5c) ^ 1),
                29 => e.mem.set_u32(q + 0x6c, e.mem.u32(q + 0x6c) ^ 1),
                30 => {
                    for p in [t, q] {
                        for at in [0x2c, 0x30, 0x34, 0x48] {
                            e.mem.set_u32(p + at, 0);
                        }
                        pr_data_locations(e, p, false);
                    }
                }
                31 | 32 => {
                    e.mem.set_u32(t + PR_DATA_AT, 0);
                    e.mem.set_u32(q + PR_DATA_AT, 0);
                    if case.word(2) == 32 {
                        let w = e.mem.u32(q + PR_LAST_EVENT_ACTION);
                        e.mem.set_u32(q + PR_LAST_EVENT_ACTION, w ^ 1);
                    }
                }
                _ => {}
            }
            vec![t, q]
        })
        .run()
        .assert_same();
}

#[test]
fn pr_linked_reference_allows() {
    Diff::new(entry!(
        0x0067_37a0,
        package::linked_reference_allows(u32, u32) -> bool
    ))
    .pr()
    .ignore_calls(&[0x0067_3890])
    .inputs(&[
        Input::Of(&[6, 0xd, 0xc, 0, 7, 0xff]),
        Input::Of(&[6, 5, 0x86, 0x100]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        pr_world(e);
        let p = e.mem.alloc(0x80);
        let kind = case.word(0);
        e.mem.set_u8(p + 0x20, kind as u8);
        let location_type = match case.word(1) {
            0x100 if kind == 6 || kind == 0xd => Some(5),
            0x100 => None,
            t => Some(t),
        };
        if let Some(t) = location_type {
            let l = e.mem.alloc(0xc);
            e.mem.set_u32(l, 0xffff_ff00 | t);
            e.mem.set_u32(p + 0x2c, l);
        }
        let flags = if case.word(2) != 0 { 0x0040 } else { 0xffbf };
        e.mem.set_u16(p + 0x24, flags);
        let actor = e.mem.alloc(4);
        e.mem.set_u32(actor, case.word(3) * 0x1234);
        vec![p, actor]
    })
    .run()
    .assert_same();
}

#[test]
fn pr_specific_flag_40() {
    Diff::new(entry!(0x0067_3890, package::specific_flag_40(u32) -> bool))
        .pf_getter()
        .run()
        .assert_same();
}

#[test]
fn pr_save() {
    Diff::new(entry!(0x0067_38b0, package_record::save(u32)))
        .pr()
        // The target's save zeroes its chunk in place.
        .ignore_calls(&[0x0040_3d30])
        .max_cases(1024)
        .inputs(&[
            Input::Of(PR_TYPES),
            Input::Of(&[0, 1, 2, 3]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4, 8, 0xc]),
        ])
        .setup(|e, case| {
            pr_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(2) as u8);
            e.register(0x0067_0760, |e, a| {
                for k in 0..3 {
                    let w = e.mem.u32(a[0] + 4 * k);
                    e.mem.set_u32(a[0] + 4 * k, w.swap_bytes());
                }
                ret(0)
            });
            for callee in [0x0067_f6c0, 0x0068_0910, 0x0067_dc80] {
                e.register(callee, |_, _| ret(0));
            }
            let p = pr_package(e, case.word(0), case.word(1));
            let target = e.mem.u32(p + 0x30);
            if target != 0 {
                let form = pr_style(e, case.word(1));
                e.mem.set_u32(target + 4, form);
            }
            let parts = case.word(3);
            if parts & 1 != 0 {
                e.mem.set_u32(p + 0x34, 0);
            }
            if parts & 2 != 0 {
                e.mem.set_u32(p + 0x48, 0);
            }
            if parts & 4 != 0 {
                e.mem.set_u32(p + PK_TARGET_AT, 0);
            }
            if parts & 8 != 0 {
                e.mem.set_u32(p + PR_DATA_AT, 0);
            }
            vec![p]
        })
        .run()
        .assert_same();
}

/// A file whose record (of form type `form_type`) holds `chunks`, at its first chunk, its chunks
/// byte-swapped when `swapped`.
fn pr_file(e: &mut Engine, form_type: u32, chunks: &[(u32, Vec<u8>)], swapped: bool) -> u32 {
    let file = e.mem.alloc(0x300);
    let list = e.mem.alloc(12 * chunks.len() as u32 + 12);
    for (k, (tag, bytes)) in chunks.iter().enumerate() {
        let data = e.mem.alloc(bytes.len() as u32 + 4);
        e.mem.write(data, bytes);
        let at = list + 12 * k as u32;
        e.mem.set_u32(at, *tag);
        e.mem.set_u32(at + 4, bytes.len() as u32);
        e.mem.set_u32(at + 8, data);
    }
    e.mem.set_u32(file + PR_FILE_TYPE, form_type);
    e.mem.set_u32(file + PR_FILE_CHUNKS, list);
    e.mem.set_u32(file + PR_FILE_COUNT, chunks.len() as u32);
    e.mem
        .set_u32(file + 0x25c, chunks.first().map_or(0, |c| c.1.len() as u32));
    e.mem.set_u8(file + 0x299, u8::from(swapped));
    file
}

/// The current chunk's list entry of `file`, or `None` past the last.
fn pr_chunk(e: &Engine, file: u32) -> Option<u32> {
    let at = e.mem.u32(file + PR_FILE_AT);
    (at < e.mem.u32(file + PR_FILE_COUNT)).then(|| e.mem.u32(file + PR_FILE_CHUNKS) + 12 * at)
}

/// Copies the current chunk to `to`, which has `room` bytes: a chunk bigger than that gives its
/// first `room - 1` bytes and a closing NUL.
fn pr_read(e: &mut Engine, file: u32, to: u32, room: u32) {
    if let Some(chunk) = pr_chunk(e, file) {
        let size = e.mem.u32(chunk + 4);
        let from = e.mem.u32(chunk + 8);
        if size > room {
            e.mem.set_u8(to + room - 1, 0);
            copy_bytes(e, to, from, room - 1);
        } else {
            copy_bytes(e, to, from, size);
        }
    }
}

/// The reader's world: the file's doubles over its chunk list, the swaps and constructors by
/// address, the loads.
fn pr_load_world(e: &mut Engine) {
    pr_world(e);
    // The idle collection's own 0x10-byte allocation succeeds even in the cases that fail
    // the data allocations: a null collection would be read through.
    e.register(ALLOCATE, |e, a| {
        if e.mem.u32(NEW_FAILS) != 0 && a[1] != 0x10 {
            ret(0)
        } else {
            ret(heap_block(e, a[1]))
        }
    });
    e.mem.set_u32(VTABLE + 0xe0, PR_FN + 0x2e0);
    e.register(PR_FN + 0x2e0, |e, a| {
        e.mem.set_u32(a[0] + 0x7c, a[1]);
        ret(0)
    });
    e.register(0x0047_2660, |e, a| ret(e.mem.u32(a[0] + PR_FILE_TYPE)));
    e.register(0x0047_26b0, |e, a| {
        ret(pr_chunk(e, a[0]).map_or(0, |chunk| e.mem.u32(chunk)))
    });
    e.register(0x0047_26f0, |e, a| {
        let at = e.mem.u32(a[0] + PR_FILE_AT) + 1;
        e.mem.set_u32(a[0] + PR_FILE_AT, at);
        match pr_chunk(e, a[0]) {
            Some(chunk) => {
                let size = e.mem.u32(chunk + 4);
                e.mem.set_u32(a[0] + 0x25c, size);
                ret(0x100 | 1)
            }
            None => ret(0x100),
        }
    });
    e.register(0x0047_2890, |e, a| {
        pr_read(e, a[0], a[1], a[2]);
        ret(0)
    });
    e.register(0x0047_27f0, |e, a| {
        pr_read(e, a[0], a[1], 4);
        ret(1)
    });
    e.register(0x0050_3210, |e, a| {
        let w = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], w.swap_bytes());
        ret(0)
    });
    e.register(0x0067_0760, |e, a| {
        let w = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], w.rotate_left(8));
        ret(0)
    });
    e.register(0x0067_f060, |e, a| {
        for k in 0..3 {
            let w = e.mem.u32(a[1] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w ^ 0x0f06);
        }
        ret(a[0])
    });
    e.register(0x0067_f110, |e, a| {
        e.mem.set_u32(a[0], 0xdead);
        ret(0)
    });
    // The data built by address: the vtable, a zero target word, then the words at +8 on.
    fn data_from<const N: u32>(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], PF_DATA_VTABLE);
        e.mem.set_u32(a[0] + 4, 0);
        for k in 0..N {
            e.mem.set_u32(a[0] + 8 + 4 * k, a[1 + k as usize]);
        }
        ret(a[0])
    }
    e.register(0x0067_b210, data_from::<6>);
    e.register(0x0067_c040, data_from::<1>);
    e.register(0x0067_cc20, data_from::<5>);
    e.register(0x0067_cb70, data_from::<6>);
    e.register(0x0067_bc60, |e, a| {
        let word = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], PF_DATA_VTABLE);
        e.mem.set_u32(a[0] + 4, 0);
        e.mem.set_u32(a[0] + 8, word);
        ret(a[0])
    });
    e.register(0x0068_0960, |_, _| ret(0));
    e.register(0x0067_dd20, |e, a| {
        let at = e.mem.u32(a[1] + PR_FILE_AT);
        e.mem.set_u32(a[0] + 4, 0xdd00 | at);
        ret(0)
    });
}

/// Bytes from `seed`, `n` of them.
fn pr_bytes(seed: u32, n: u32) -> Vec<u8> {
    (0..n).map(|k| (mix(seed, 60 + k) & 0xff) as u8).collect()
}

/// A whole record: every chunk the reader knows (the data chunks before the second location and
/// target, a second `PTD2` replacing the first, the patrol data last) and one it doesn't; for seed 1
/// the location and schedule chunks are bigger than their buffers.
fn pr_record(kind: u32, seed: u32) -> Vec<(u32, Vec<u8>)> {
    let over = 4 * (seed & 1);
    let mut pkdt = pr_bytes(seed, 12);
    pkdt[4] = kind as u8;
    let mut ptdt = pr_bytes(seed ^ 1, 16);
    ptdt[0] = (seed & 3) as u8;
    let tag = |name: &[u8; 4]| u32::from_le_bytes(*name);
    vec![
        (tag(b"EDID"), b"Package\0".to_vec()),
        (tag(b"OBND"), pr_bytes(seed, 12)),
        (tag(b"PKDT"), pkdt),
        (tag(b"PLDT"), pr_bytes(seed ^ 2, 12 + over)),
        (tag(b"PSDT"), pr_bytes(seed ^ 3, 8 + over)),
        (tag(b"PTDT"), ptdt),
        (tag(b"CNAM"), pr_bytes(seed ^ 4, 4)),
        (tag(b"CTDA"), pr_bytes(seed ^ 5, 28)),
        (tag(b"IDLA"), pr_bytes(seed, 4)),
        (tag(b"IDLT"), pr_bytes(seed, 4)),
        (tag(b"PKDD"), pr_bytes(seed ^ 6, 24)),
        (tag(b"PLD2"), pr_bytes(seed ^ 7, 12)),
        (tag(b"PTD2"), pr_bytes(seed ^ 8, 16)),
        (tag(b"PTD2"), pr_bytes(seed ^ 14, 16)),
        (tag(b"PKFD"), pr_bytes(seed ^ 9, 4)),
        (tag(b"PKE2"), pr_bytes(seed ^ 10, 4)),
        (tag(b"PKW2"), pr_bytes(seed ^ 11, 20)),
        (tag(b"PKW3"), pr_bytes(seed ^ 12, 24)),
        (tag(b"IDLB"), pr_bytes(seed, 4)),
        (tag(b"IDLC"), pr_bytes(seed, 4)),
        (tag(b"IDLF"), pr_bytes(seed, 4)),
        (tag(b"IDLN"), pr_bytes(seed, 4)),
        (tag(b"POBA"), vec![]),
        (tag(b"INAM"), pr_bytes(seed, 4)),
        (tag(b"POEA"), vec![]),
        (tag(b"INAM"), pr_bytes(seed, 4)),
        (tag(b"POCA"), vec![]),
        (tag(b"INAM"), pr_bytes(seed, 4)),
        (tag(b"EDID"), pr_bytes(seed, 0x11)),
        (tag(b"PKPT"), pr_bytes(seed ^ 13, 2)),
    ]
}

/// A record whose allocations all fail, with an empty `CNAM`; no `PLD2` for type 1, whose second
/// location's setter would copy into the location it failed to make.
fn pr_record_without_memory(kind: u32) -> Vec<(u32, Vec<u8>)> {
    let tag = |name: &[u8; 4]| u32::from_le_bytes(*name);
    let mut chunks = vec![
        (tag(b"PTD2"), pr_bytes(1, 16)),
        (tag(b"PLD2"), pr_bytes(2, 12)),
        (tag(b"PKFD"), pr_bytes(3, 4)),
        (tag(b"IDLA"), pr_bytes(4, 4)),
        (tag(b"CNAM"), vec![]),
        (tag(b"PKPT"), pr_bytes(5, 2)),
    ];
    if kind == 1 {
        chunks.remove(1);
    }
    chunks
}

#[test]
fn pr_load() {
    Diff::new(entry!(0x0067_3a40, package_record::load(u32, u32) -> bool))
        .pr()
        .max_cases(1024)
        .inputs(&[
            Input::Of(&[0xff, 0, 1, 0xc, 0xf, 0x10, 0x1c]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
            Input::Of(&[0, 1, 2, 3, 4]),
        ])
        .setup(|e, case| {
            pr_load_world(e);
            let (kind, seed) = (case.word(0), case.word(1));
            let p = pr_package(e, kind, seed);
            if e.mem.u32(p + 0x28) == 0 {
                let data = e.mem.alloc(0x24);
                e.mem.set_u32(data, PF_DATA_VTABLE);
                e.mem.set_u32(p + 0x28, data);
            }
            let data = e.mem.u32(p + 0x28);
            e.mem.set_u32(data + 4, 0);
            if seed == 2 {
                e.mem.set_u32(p + 0x34, 0);
            }
            let swapped = case.word(2) != 0;
            let file = match case.word(3) {
                0 => pr_file(e, 0x49, &pr_record(kind, seed), swapped),
                1 => pr_file(e, 0x48, &pr_record(kind, seed), swapped),
                2 => pr_file(e, 0x149, &[], swapped),
                3 => {
                    e.mem.set_u32(NEW_FAILS, 1);
                    e.mem.set_u32(p + 0x34, 0);
                    pr_file(e, 0x49, &pr_record_without_memory(kind), swapped)
                }
                // Only the patrol data's allocation fails, over the data installed above.
                _ => {
                    e.mem.set_u32(NEW_FAILS, 1);
                    let pkpt = u32::from_le_bytes(*b"PKPT");
                    pr_file(e, 0x49, &[(pkpt, pr_bytes(5, 2))], swapped)
                }
            };
            vec![p, file]
        })
        .run()
        .assert_same();
}

/// A command's first word selects its record (0 or 2), whose parameter count is in the command
/// table at `01190922 + 0x28 * opcode` (read by the translated `00682270`), and each record's
/// table holds entries whose types rotate through 4, 5, 6 and 7 from the case's start.
#[test]
fn pk_conditions_parameter_takes_target() {
    Diff::new(entry!(
        0x0068_2320,
        conditions::parameter_takes_target(u32, u32) -> bool
    ))
    .forms()
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 2]),
        Input::Of(&[2, 3]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2, 3]),
    ])
    .setup(|e, case| {
        e.map(0x0119_0000, 0x1000);
        for opcode in [0u32, 2] {
            let table = e.mem.alloc(0x30);
            for k in 0..4 {
                let kind = 4 + (case.word(3) + k + opcode) % 4;
                e.mem.set_u32(table + 0xc * k + 4, kind);
            }
            e.mem.set_u32(0x0119_0924 + 0x28 * opcode, table);
            e.mem
                .set_u16(0x0119_0922 + 0x28 * opcode, case.word(2) as u16);
        }
        let command = e.mem.alloc(8);
        e.mem.set_u16(command, case.word(1) as u16);
        vec![if case.word(0) == 0 { 0 } else { command }, case.word(4)]
    })
    .run()
    .assert_same();
}

// ---------------------------------------------------------------------------
// forms-001: the actor value unit
// (crates/engine-fallout-forms/src/units/fallout_shared/actorvalue.rs)
// ---------------------------------------------------------------------------

const AV_INFOS: u32 = 0x011d_61c8;
const AV_REGISTERED: u32 = 0x011d_6154;
const AV_SIZE: u32 = 0xc4;
const AV_SCRIPT_NAME: u32 = 0x38;
const AV_ABBREVIATION: u32 = 0x3c;
const AV_DERIVATION: u32 = 0x4c;
const AV_CALLBACK: u32 = 0x54;
const AV_DEPENDENTS: u32 = 0x58;
const AV_ENUM_COUNT: u32 = 0x98;
/// Where the modified-callback test's seam handler notes the word it was given.
const SEAM_SEEN: u32 = 0x0300_b000;

/// The actor values' read-only floats: 100.0 and 10.0.
fn av_floats(e: &mut Engine) {
    e.map(0x0101_6000, 0x2000);
    e.mem.set_f32(0x0101_6410, 100.0);
    e.mem.set_f32(0x0101_7b78, 10.0);
}

/// The info table's lookup (`0066e920`): the info of an index, 0 outside the table.
fn av_lookup(e: &mut Engine) {
    e.map(0x011d_6000, 0x1000);
    e.register(0x0066_e920, |e, a| {
        let index = a[0] as i32;
        ret(if (0..0x4d).contains(&index) {
            e.mem.u32(AV_INFOS + 4 * index as u32)
        } else {
            0
        })
    });
}

/// An info block of `index` in the table, `size` bytes (at least the real 0xc4).
fn av_info(e: &mut Engine, index: u32, size: u32) -> u32 {
    let info = e.mem.alloc(size.max(AV_SIZE));
    e.mem.set_u32(AV_INFOS + 4 * index, info);
    info
}

/// The flags the flag test (`00406d70`) answers per actor value, at `AV_FLAGS_TABLE`.
const AV_FLAGS_TABLE: u32 = 0x0300_a000;
fn av_has_flag(e: &mut Engine, flags: &[u32]) {
    e.map(AV_FLAGS_TABLE, 0x1000);
    for (index, flag) in flags.iter().enumerate() {
        e.mem.set_u32(AV_FLAGS_TABLE + 4 * index as u32, *flag);
    }
    e.register(0x0040_6d70, |e, a| {
        ret(u32::from(e.mem.u32(AV_FLAGS_TABLE + 4 * a[0]) & a[1] != 0))
    });
}

/// The float min and max (`0040ebd0`, `00404010`).
fn av_min_max(e: &mut Engine) {
    e.register(0x0040_ebd0, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).min(f32::from_bits(a[1]))),
        ..Ret::default()
    });
    e.register(0x0040_4010, |_, a| Ret {
        st0: f64::from(f32::from_bits(a[0]).max(f32::from_bits(a[1]))),
        ..Ret::default()
    });
}

/// The doubles of the constructor's callees outside this family (the family's own run as they
/// are), and the small ones other tests of the unit share.
fn av_callees(e: &mut Engine) {
    // The form-type table, checked already (the world has its packed words).
    e.mem.set_u8(0x011c_54b8, 1);
    for address in [
        0x0040_2d00,
        0x0048_2c50,
        0x0040_2c20,
        0x0040_6d00,
        0x0040_1290,
        0x0043_8390,
        0x0048_7050,
        0x0048_2d50,
        0x0048_e3d0,
        0x0048_7010,
        0x0048_2cb0,
        0x0048_e370,
    ] {
        e.register(address, |_, _| Ret::default());
    }
    e.register(0x005d_1260, |_, _| ret(0));
    e.register(0x004a_8f20, |_, a| {
        ret((a[0] as i32).min(a[1] as i32) as u32)
    });
}

#[test]
fn av_actor_value_name() {
    // The index: one with an info, one without. The full name's text: none, empty, or "A".
    Diff::new(entry!(
        0x0066_e950,
        actorvalue::actor_value_get_actor_value_name(u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[3, 0x4d]), Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, 0x40);
            e.mem.set_u32(info + AV_SCRIPT_NAME, 0x5555);
        }
        let text = e.mem.alloc(8);
        match case.word(1) {
            0 => {}
            1 => e.mem.set_u8(text, 0),
            _ => {
                e.mem.set_u8(text, b'A');
                e.mem.set_u8(text + 1, 0);
            }
        }
        let answer = if case.word(1) == 0 { 0 } else { text };
        e.register_double(0x0040_8da0, move |_, _| ret(answer));
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_actor_value_desc() {
    Diff::new(entry!(
        0x0066_e9b0,
        actorvalue::actor_value_get_actor_value_desc(u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[2, 0x4d])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, AV_SIZE);
            let vtable = e.mem.alloc(0x14);
            e.mem.set_u32(info + 0x24, vtable);
            e.mem.set_u32(vtable + 0x10, 0x00ab_0010);
            e.register(0x00ab_0010, |_, a| ret(a[2]));
        }
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_actor_value_icon() {
    Diff::new(entry!(
        0x0066_e9f0,
        actorvalue::actor_value_get_actor_value_icon(u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[2, 0x4d])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            av_info(e, index, AV_SIZE);
        }
        e.register(0x0040_8da0, |_, a| ret(a[0]));
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_weapon_type_badge() {
    // Every arm of the table and the default.
    Diff::new(entry!(
        0x0066_ea20,
        actorvalue::actor_value_get_item_weapon_type_badge(u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[
        0x20,
        0x21,
        0x22,
        0x23,
        0x24,
        0x25,
        0x26,
        0x27,
        0x28,
        0x29,
        0x2a,
        0x2c,
        0x2d,
        0x2e,
        0,
        0xffff_ffff,
    ])])
    .run()
    .assert_same();
}

#[test]
fn av_actor_value_script_name() {
    Diff::new(entry!(
        0x0066_eac0,
        actorvalue::actor_value_get_actor_value_script_name(u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[4, 0x4d])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, 0x40);
            e.mem.set_u32(info + AV_SCRIPT_NAME, 0x7700);
        }
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_actor_value_abbreviation() {
    Diff::new(entry!(
        0x0066_eb00,
        actorvalue::actor_value_get_actor_value_abbreviation(u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[4, 0x4d])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, AV_SIZE);
            let text = e.mem.alloc(0x10);
            e.mem.set_u32(text, 0x1234);
            e.mem.set_u32(info + AV_ABBREVIATION, text);
        }
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_actor_value_by_name() {
    // A name of the seventh info, of the fifth, and none.
    Diff::new(entry!(0x0066_eb40, actorvalue::fn_0066eb40(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0x7700, 0x7705, 0x1234])])
        .setup(|e, case| {
            world(e);
            e.map(0x011d_6000, 0x1000);
            for i in 0..0x4du32 {
                let info = e.mem.alloc(0x40);
                e.mem.set_u32(AV_INFOS + 4 * i, info);
                e.mem.set_u32(
                    info + AV_SCRIPT_NAME,
                    if i == 7 { 0x7700 } else { 0x7700 + i },
                );
            }
            e.register(0x0040_4dc0, |_, a| ret(u32::from(a[0] != a[1])));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_actor_value_range_table() {
    // Every arm of the jump table (0x12 to 0x3d) and values outside it.
    Diff::new(entry!(0x0066_eba0, actorvalue::fn_0066eba0(u32) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[
            0,
            0x11,
            0x12,
            0x13,
            0x14,
            0x15,
            0x33,
            0x34,
            0x35,
            0x39,
            0x3a,
            0x3b,
            0x3c,
            0x3d,
            0x3e,
            0xffff_ffff,
        ])])
        .run()
        .assert_same();
}

#[test]
fn av_to_actor_value() {
    Diff::new(entry!(
        0x0066_ec10,
        actorvalue::actor_value_to_actor_value(u32, i8) -> i32
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xffff_ffff]),
        Input::Of(&[0, 1, 2, 0x7f, 0x80, 0xff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn av_from_actor_value() {
    Diff::new(entry!(
        0x0066_ec80,
        actorvalue::fn_0066ec80(u32, u32) -> u8
    ))
    .family(&FORMS)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 9]),
        Input::Of(&[0, 1, 5, 0xc, 0x20, 0x2e, 0x100, 0xffff_ffff]),
    ])
    .run()
    .assert_same();
}

#[test]
fn av_section_count() {
    Diff::new(entry!(
        0x0066_ecf0,
        actorvalue::actor_value_get_section_count(u32) -> u32
    ))
    .family(&FORMS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 0xffff_ffff])])
    .run()
    .assert_same();
}

#[test]
fn av_derive_actor_value() {
    // The derivation function: none, or one answering a float; the result written back.
    Diff::new(entry!(
        0x0066_ed60,
        actorvalue::fn_0066ed60(u32, u32, u32) -> bool
    ))
    .forms()
    .inputs(&[Input::Of(&[1, 0x100]), Input::Of(&[5, 0x4d]), Input::Flag])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(1);
        if index < 0x4d {
            let info = av_info(e, index, AV_SIZE);
            if case.word(2) != 0 {
                e.mem.set_u32(info + AV_DERIVATION, 0x00ab_004c);
                e.register(0x00ab_004c, |_, a| Ret {
                    st0: f64::from(a[0]) + f64::from(a[1]) + 0.1,
                    ..Ret::default()
                });
            }
        }
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, 0xdead_beef);
        vec![case.word(0), index, result]
    })
    .run()
    .assert_same();
}

#[test]
fn av_dependent_actor_values() {
    Diff::new(entry!(
        0x0066_edc0,
        actorvalue::actor_value_get_dependent_actor_values(u32, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[6, 0x4d]), Input::Of(&[0, 3, 0xffff_ffff])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, AV_SIZE);
            e.mem.set_u32(info + AV_DEPENDENTS, case.word(1));
        }
        let count = e.mem.alloc(4);
        e.mem.set_u32(count, 0xdead_beef);
        vec![index, count]
    })
    .run()
    .assert_same();
}

#[test]
fn av_has_modified_callback() {
    Diff::new(entry!(
        0x0066_ee10,
        actorvalue::fn_0066ee10(u32) -> bool
    ))
    .forms()
    .inputs(&[Input::Of(&[6, 0x4d]), Input::Of(&[0, 0x00ab_0054])])
    .setup(|e, case| {
        world(e);
        av_lookup(e);
        let index = case.word(0);
        if index < 0x4d {
            let info = av_info(e, index, AV_SIZE);
            e.mem.set_u32(info + AV_CALLBACK, case.word(1));
        }
        vec![index]
    })
    .run()
    .assert_same();
}

#[test]
fn av_modified_callback() {
    // The index: one with an info, one without; the callback: none or one; the seam: no hook
    // user, a user whose handler passes, a user whose handler answers.
    Diff::new(entry!(
        0x0066_ee50,
        actorvalue::fn_0066ee50(u32, u32, f32, f32, u32)
    ))
    .forms()
    .inputs(&[
        Input::Of(&[1]),
        Input::Of(&[6, 0x4d]),
        Input::F32,
        Input::F32,
        Input::Of(&[9]),
        Input::Flag,
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        use engine_core::extend::{Hook, Owner, SiteSlot};
        world(e);
        av_lookup(e);
        e.map(SEAM_SEEN, 0x1000);
        let index = case.word(1);
        if index < 0x4d {
            let info = av_info(e, index, 0x40);
            if case.word(5) != 0 {
                e.mem.set_u32(info + AV_CALLBACK, 0x00ab_0054);
                e.register(0x00ab_0054, |_, _| Ret::default());
            }
        }
        match case.word(6) {
            0 => {}
            1 => {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0066_ee72), |e, a| {
                    e.mem.set_u32(SEAM_SEEN, a[2]);
                    None
                });
                e.add_hook_user(Hook::DamageActorValue, true);
            }
            _ => {
                e.on_site(SiteSlot::new(Owner::Jip, 0x0066_ee72), |e, a| {
                    e.mem.set_u32(SEAM_SEEN, a[2]);
                    Some(0)
                });
                e.add_hook_user(Hook::DamageActorValue, true);
            }
        }
        vec![
            case.word(0),
            index,
            case.f32(2).to_bits(),
            case.f32(3).to_bits(),
            case.word(4),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn av_clamp_damage_modifier() {
    // The actor value: flag 0x20 (1) or not (2); the delta: any float, NaN and negative included.
    Diff::new(entry!(
        0x0066_eea0,
        actorvalue::actor_value_check_clamp_damage_modifier(u32, u32, f32) -> f32
    ))
    .forms()
    .inputs(&[Input::Of(&[1, 2]), Input::F32])
    .setup(|e, case| {
        world(e);
        e.map(0x0101_2000, 0x1000);
        e.mem.set_f64(0x0101_2060, 0.0);
        av_has_flag(e, &[0, 0x20, 0]);
        let owner = e.mem.alloc(4);
        e.put_vtable(0x0207_0000, &[0, 0x00ab_0004, 0, 0, 0, 0x00ab_0014]);
        e.mem.set_u32(owner, 0x0207_0000);
        e.register(0x00ab_0004, |_, _| Ret {
            st0: 10.0,
            ..Ret::default()
        });
        e.register(0x00ab_0014, |_, _| Ret {
            st0: -4.0,
            ..Ret::default()
        });
        vec![owner, case.word(0), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

/// The owner's vtable for the clamped value tests: slot 0xc answers the float `value`.
fn av_owner_slot_c(e: &mut Engine, value: u32) -> u32 {
    let owner = e.mem.alloc(4);
    e.put_vtable(0x0207_1000, &[0, 0, 0, 0x00ab_000c]);
    e.mem.set_u32(owner, 0x0207_1000);
    e.register_double(0x00ab_000c, move |_, _| Ret {
        eax: value,
        st0: f64::from(f32::from_bits(value)),
        ..Ret::default()
    });
    owner
}

#[test]
fn av_owner_clamped_actor_value() {
    // The actor value: flag 0x10 (3), flags 8 and 0x8000 (4), none (5).
    Diff::new(entry!(
        0x0066_ef20,
        actorvalue::actor_value_owner_get_clamped_actor_value(u32, u32) -> i32
    ))
    .forms()
    .inputs(&[Input::Of(&[3, 4, 5])])
    .setup(|e, case| {
        world(e);
        av_floats(e);
        av_min_max(e);
        av_has_flag(e, &[0, 0, 0, 0x10, 0x8008, 0]);
        let owner = av_owner_slot_c(e, 0x4316_8000); // 150.5
        e.register(0x0040_6ce0, |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).floor(),
            ..Ret::default()
        });
        vec![owner, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_owner_clamped_float_value() {
    // The owner's value: 150.5, a signalling NaN, -1; the actor value's flags as above.
    Diff::new(entry!(
        0x0066_ef50,
        actorvalue::actor_value_owner_get_clamped_actor_float_value(u32, u32) -> f64
    ))
    .forms()
    .inputs(&[
        Input::Of(&[3, 4, 5]),
        Input::Of(&[0x4316_8000, 0x7f80_0001, 0xbf80_0000]),
    ])
    .setup(|e, case| {
        world(e);
        av_floats(e);
        av_min_max(e);
        av_has_flag(e, &[0, 0, 0, 0x10, 0x8008, 0]);
        let owner = av_owner_slot_c(e, case.word(1));
        vec![owner, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_clear_info_words() {
    Diff::new(entry!(0x0066_ef90, actorvalue::fn_0066ef90(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let block = e.mem.alloc(0x140);
            for i in 0..0x50u32 {
                e.mem.set_u32(block + 4 * i, 0xffff_ffff);
            }
            vec![block]
        })
        .run()
        .assert_same();
}

#[test]
fn av_unregister_all() {
    Diff::new(entry!(0x0066_efd0, actorvalue::fn_0066efd0(u32)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.map(0x011d_6000, 0x1000);
            for i in 0..3u32 {
                let info = av_info(e, i, 0x40);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(info, vtable);
                e.mem.set_u32(vtable + 0x10, 0x00ab_0010 + i);
                e.register(0x00ab_0010 + i, |_, _| Ret::default());
            }
            e.mem.set_u8(AV_REGISTERED, 1);
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn av_register_info() {
    // The index; the dependent count: none, two, or negative (as a word); whether the block
    // allocation fails; whether the entry is taken already.
    Diff::new((
        0x0066_efe0,
        actorvalue::register_actor_value_variadic as AbiFn,
    ))
    .forms()
    .inputs(&[
        Input::Of(&[7]),
        Input::Of(&[0, 2, 0xffff_ffff]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        world(e);
        av_floats(e);
        av_callees(e);
        av_lookup(e);
        e.map(0, 0x1000);
        let index = case.word(0);
        if case.word(3) != 0 {
            e.mem.set_u32(AV_INFOS + 4 * index, 0x1234);
        }
        e.mem.set_u32(NEW_FAILS, case.word(2));
        let mut words = vec![index, 0x2000, 0, 0x8009, 1, 2, 3, case.word(1)];
        if case.word(1) == 2 {
            words.extend_from_slice(&[0x10, 0x13]);
        }
        words
    })
    .run()
    .assert_same();
}

#[test]
fn av_clear_infos() {
    Diff::new(entry!(0x0066_f110, actorvalue::fn_0066f110()))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.map(0x011d_6000, 0x1000);
            for i in 0..3u32 {
                let info = av_info(e, i, 0x40);
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(info, vtable);
                e.mem.set_u32(vtable + 0x10, 0x00ab_0010 + i);
                e.register(0x00ab_0010 + i, |_, _| Ret::default());
            }
            e.mem.set_u8(AV_REGISTERED, 1);
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn av_clamp_actor_value() {
    // The actor value: flag 0x10 (3), flags 8 and 0x8000 (4), flags 8 (5), none (6).
    Diff::new(entry!(
        0x0066_f190,
        actorvalue::actor_value_clamp_actor_value(u32, f32) -> f64
    ))
    .forms()
    .inputs(&[Input::Of(&[3, 4, 5, 6]), Input::F32])
    .setup(|e, case| {
        world(e);
        av_floats(e);
        av_min_max(e);
        av_has_flag(e, &[0, 0, 0, 0x10, 0x8008, 8, 0]);
        vec![case.word(0), case.f32(1).to_bits()]
    })
    .run()
    .assert_same();
}

#[test]
fn av_register_all() {
    // The registered flag: clear (register) or set (do nothing).
    Diff::new(entry!(
        0x0066_f260,
        actorvalue::actor_value_register_actor_values()
    ))
    .forms()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        world(e);
        av_floats(e);
        av_callees(e);
        av_lookup(e);
        e.mem.set_u8(AV_REGISTERED, case.word(0) as u8);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn av_section_of() {
    Diff::new(entry!(0x0066_fd20, actorvalue::fn_0066fd20(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0x30, 0xc, 0x1f, 0x22, 4, 0x40, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            e.register(0x005d_1260, |_, a| ret(u32::from(a[0] == 0x30)));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_is_actor_value_range_1() {
    Diff::new(entry!(0x0066_fd90, actorvalue::fn_0066fd90(u32) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[
            0,
            0xb,
            0xc,
            0x1f,
            0x20,
            0x8000_0000,
            0xffff_ffff,
        ])])
        .run()
        .assert_same();
}

#[test]
fn av_is_actor_value_range_2() {
    Diff::new(entry!(0x0066_fdc0, actorvalue::fn_0066fdc0(u32) -> bool))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 4, 5, 0x8000_0000, 0xffff_ffff])])
        .run()
        .assert_same();
}

#[test]
fn av_form_id() {
    Diff::new(entry!(0x0066_fdf0, actorvalue::fn_0066fdf0(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[
            0,
            2,
            4,
            0xc,
            0x22,
            0x30,
            0x40,
            0x4c,
            0xffff_ffff,
        ])])
        .setup(|e, case| {
            world(e);
            e.register(0x005d_1260, |_, a| ret(u32::from(a[0] == 0x30)));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn av_info_construct() {
    // The actor value index: none (-1) or one; the name: none or a string; whether
    // JohnnyGuitar NVSE's seam answers.
    Diff::new(entry!(
        0x0066_fe40,
        actorvalue::fn_0066fe40(u32, u32, u32) -> u32
    ))
    .forms()
    .inputs(&[
        Input::Of(&[0xffff_ffff, 7]),
        Input::Of(&[0, 0x2000_0000]),
        Input::Flag,
    ])
    .setup(|e, case| {
        use engine_core::extend::{Owner, SiteSlot};
        world(e);
        av_callees(e);
        if case.word(2) != 0 {
            e.on_site(SiteSlot::new(Owner::JohnnyGuitar, 0x0066_ff57), |_, _| {
                Some(0)
            });
        }
        let this = e.mem.alloc(AV_SIZE);
        e.mem.write(this, &[0xcd; AV_SIZE as usize]);
        vec![this, case.word(0), case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn av_deleting_destructor() {
    Diff::new(entry!(
        0x0067_0050,
        actorvalue::fn_00670050(u32, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0040_2c40, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .family_with_doubles(&engine_typed::scene::SCENE)
    .run()
    .assert_same();
}

#[test]
fn av_destructor() {
    Diff::new(entry!(0x0067_0080, actorvalue::fn_00670080(u32)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x0040_2c40, |_, _| Ret::default());
            vec![f]
        })
        .family_with_doubles(&engine_typed::scene::SCENE)
        .run()
        .assert_same();
}

#[test]
fn av_enum_names() {
    // The count: none, five, ten, past ten, or all ones; the names' seed.
    Diff::new((0x0067_0120, actorvalue::set_enum_names_variadic as AbiFn))
        .forms()
        .inputs(&[Input::Of(&[0, 5, 10, 12, 0xffff_ffff]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            world(e);
            av_callees(e);
            let info = e.mem.alloc(AV_SIZE);
            e.mem.set_u32(info + AV_ENUM_COUNT, 0xdead);
            let mut words = vec![info, case.word(0)];
            for i in 0..12u32 {
                words.push(0x1000 + i + case.word(1));
            }
            words
        })
        .run()
        .assert_same();
}

/// The chunks the loader reads, as words (their tags and sizes).
const AV_CHUNK_FULL: u32 = 0x4c4c_5546;
const AV_CHUNK_DESC: u32 = 0x4353_4544;
const AV_CHUNK_EDID: u32 = 0x4449_4445;
const AV_CHUNK_OBND: u32 = 0x444e_424f;
const AV_CHUNK_ANAM: u32 = 0x4d41_4e41;
const AV_CHUNK_ICON: u32 = 0x4e4f_4349;

#[test]
fn av_info_load() {
    // The current form type: the actor value's or another; the chunk stream: one of each, an
    // empty abbreviation, or none.
    Diff::new(entry!(
        0x0067_01a0,
        actorvalue::actor_value_info_load(u32, u32) -> bool
    ))
    .family(&FORMS)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        use std::cell::RefCell;
        use std::rc::Rc;
        world(e);
        av_callees(e);
        let this = e.mem.alloc(AV_SIZE);
        let vtable = e.mem.alloc(0x140);
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(vtable + 0x134, 0x00ab_0134);
        e.mem.set_u32(vtable + 0xe0, 0x00ab_00e0);
        e.register(0x00ab_0134, |_, _| Ret::default());
        e.register(0x00ab_00e0, |_, _| Ret::default());
        let file = e.mem.alloc(0x410);
        let kind = case.word(0);
        e.register_double(0x0047_2660, move |_, _| {
            ret(if kind != 0 { 0x59 } else { 0x58 })
        });
        let stream: Vec<(u32, u32)> = match case.word(1) {
            0 => vec![
                (AV_CHUNK_FULL, 8),
                (AV_CHUNK_DESC, 8),
                (AV_CHUNK_EDID, 8),
                (AV_CHUNK_OBND, 8),
                (AV_CHUNK_ANAM, 8),
                (AV_CHUNK_ICON, 8),
                (0x1234_5678, 4),
                (0, 0),
            ],
            1 => vec![(AV_CHUNK_ANAM, 0), (0, 0)],
            _ => vec![(0, 0)],
        };
        let chunks = Rc::new(RefCell::new(stream));
        let c = chunks.clone();
        e.register_double(0x0047_26b0, move |e, _| {
            let (tag, size) = c.borrow().first().copied().unwrap_or((0, 0));
            e.mem.set_u32(file + 0x25c, size);
            ret(tag)
        });
        let c = chunks.clone();
        e.register_double(0x0047_26f0, move |_, _| {
            c.borrow_mut().remove(0);
            ret(u32::from(!c.borrow().is_empty()))
        });
        vec![this, file]
    })
    .run()
    .assert_same();
}

#[test]
fn av_info_save() {
    // The abbreviation string: empty or three characters.
    Diff::new(entry!(0x0067_03b0, actorvalue::actor_value_info_save(u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 3])])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            av_callees(e);
            let this = form(e, 0x59, 0, 0x0100_0abc);
            let text = e.mem.alloc(8);
            let chars = e.mem.alloc(8);
            for (i, byte) in [b'A', b'b', b'c', 0].into_iter().enumerate() {
                e.mem.set_u8(chars + i as u32, byte);
            }
            e.mem.set_u32(this + AV_ABBREVIATION, text);
            e.mem.set_u32(text, chars);
            let length = case.word(0);
            e.register_double(0x0040_48e0, move |_, _| ret(length));
            vec![this]
        })
        .run()
        .assert_same();
}

/// The decal's byte swap (`00593370`): each word of the 0x24 bytes swapped.
const SWAP_DECAL_DATA: u32 = 0x0059_3370;
// TESCaravanCard and TESCaravanDeck (`caravan`, from `run_0059a370` and `run_0059bd50`).

#[test]
fn decal_data_save() {
    Diff::new(entry!(0x0059_3320, decal_data::save(u32, u32)))
        .forms()
        .inputs(&[Input::Flag, Input::Of(&[0x4154_4144, 0, 0xffff_ffff])])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let this = e.mem.alloc(0x24);
            for i in 0..0x24 {
                e.mem
                    .set_u8(this + i, (i as u8).wrapping_mul(3).wrapping_add(1));
            }
            e.register(SWAP_DECAL_DATA, |e, a| {
                for i in (0..0x24).step_by(4) {
                    let word = e.mem.u32(a[0] + i);
                    e.mem.set_u32(a[0] + i, word.swap_bytes());
                }
                Ret::default()
            });
            vec![this, case.word(1)]
        })
        .run()
        .assert_same();
}

// ---- ContainerItemExtra (`container_item_extra`) ----

/// The `COED` and `CNTO` chunk signatures and the global type.
const COED: u32 = 0x4445_4f43;
const CNTO: u32 = 0x4f54_4e43;
const TYPE_TES_GLOBAL: u32 = 0x0118_3ad4;

/// The world of the container extra: the unit's world, a file whose current chunk is the word at
/// +0 and whose byte order is at +0x299, the two record swaps and the extra's default test.
fn cie_world(e: &mut Engine) {
    world(e);
    e.register(0x0047_26b0, |e, a| ret(e.mem.u32(a[0])));
    e.register(0x005a_6b10, |e, a| {
        for k in 0..3 {
            let w = e.mem.u32(a[0] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w.swap_bytes());
        }
        Ret::default()
    });
    e.register(0x0046_2230, |e, a| {
        for k in 0..2 {
            let w = e.mem.u32(a[0] + 4 * k);
            e.mem.set_u32(a[0] + 4 * k, w.swap_bytes());
        }
        Ret::default()
    });
    e.register(0x0040_e9c0, |e, a| {
        let t = a[0];
        ret(u32::from(
            e.mem.u32(t) == 0 && e.mem.u32(t + 4) == 0 && e.mem.u32(t + 8) == 1.0f32.to_bits(),
        ))
    });
}

#[test]
fn container_item_extra_construct() {
    Diff::new(entry!(0x0040_e690, container_item_extra::construct(u32) -> u32))
        .forms()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0xc);
            for k in 0..3 {
                e.mem.set_u32(this + 4 * k, 0xdead_beef ^ case.word(0));
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_load() {
    Diff::new(entry!(0x0040_e780, container_item_extra::load(u32, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[COED, CNTO, 0]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            cie_world(e);
            let file = e.mem.alloc(0x300);
            e.mem.set_u32(file, case.word(0));
            e.mem.set_u8(file + 0x299, case.word(1) as u8);
            let this = e.mem.alloc(0xc);
            for k in 0..3 {
                e.mem.set_u32(this + 4 * k, 0x1111_1111 * (k + 1));
            }
            vec![this, if case.word(2) != 0 { file } else { 0 }]
        })
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_global_of_owner() {
    Diff::new(entry!(0x0040_e9f0, container_item_extra::global_of_owner(u32) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 0x2a, 0x1c]), Input::Of(&[0, 0x77])])
        .setup(|e, case| {
            world(e);
            let this = e.mem.alloc(0xc);
            let owner = e.mem.alloc(8);
            e.mem.set_u8(owner + 4, case.word(0) as u8);
            e.mem
                .set_u32(this, if case.word(0) == 0 { 0 } else { owner });
            e.mem.set_u32(this + 4, case.word(1));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_save() {
    Diff::new(entry!(0x0040_e6c0, container_item_extra::save(u32)))
        .forms()
        .translation_calls_plainly(&[0x0040_e9f0])
        .goes_by_address(&[0x0048_5990])
        .local_at(0x0048_5990, 1, 0xc)
        .local_at(0x005a_6b10, 0, 0xc)
        .inputs(&[
            Input::Flag,
            Input::Of(&[0, 0x2a, 0x1c]),
            Input::Flag,
            Input::Of(&[0, 0x7f80_0001]),
        ])
        .setup(|e, case| {
            cie_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let this = e.mem.alloc(0xc);
            let owner = e.mem.alloc(8);
            e.mem.set_u8(owner + 4, case.word(1) as u8);
            let global = form(e, 0x2a, 0, 0x0100_2222);
            e.mem
                .set_u32(this, if case.word(1) == 0 { 0 } else { owner });
            e.mem
                .set_u32(this + 4, if case.word(2) != 0 { global } else { 0 });
            e.mem.set_u32(this + 8, case.word(3));
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_save_entry() {
    Diff::new(entry!(0x0048_1310, container_item_extra::save_entry(u32)))
        .forms()
        .translation_calls_plainly(&[0x0040_e6c0])
        .goes_by_address(&[0x0048_5990])
        .local_at(0x0048_5990, 1, 8)
        .local_at(0x0046_2230, 0, 8)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            cie_world(e);
            record_buffer(e);
            e.mem.set_u8(BIG_ENDIAN, case.word(0) as u8);
            let entry = e.mem.alloc(0xc);
            e.mem.set_u32(entry, 5);
            let form = form(e, 0x20, 0, 0x0100_0abc);
            e.mem.set_u32(entry + 4, form);
            let extra = e.mem.alloc(0xc);
            e.mem.set_u32(extra + 8, 1.0f32.to_bits());
            if case.word(1) != 0 {
                e.mem.set_u32(entry + 8, extra);
            }
            vec![entry]
        })
        .run()
        .assert_same();
}

#[test]
fn container_item_extra_init_item() {
    Diff::new(entry!(
        0x0040_e7f0,
        container_item_extra::init_item(u32, u32)
    ))
    .forms()
    .goes_by_address(&[0x0085_3130])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 0x1234]), Input::Flag])
    .setup(|e, case| {
        cie_world(e);
        Rtti::name_types(e, &[TYPE_TES_GLOBAL]);
        e.mem.set_u32(SLOT_ANSWERS + 0x130, 0xabcd);
        let holder = form(e, 0x20, 0, 0x0100_0abc);
        let source = file(e, false);
        set_files(e, holder, &[source]);
        let this = e.mem.alloc(0xc);
        let kind = match case.word(0) {
            1 => 0x2a,
            2 => 0x1c,
            _ => 0,
        };
        let owner = form(e, kind, 0, 0x0100_1111);
        e.mem.set_u32(this, if kind == 0 { 0 } else { owner });
        e.mem.set_u32(this + 4, case.word(1));
        let found = if case.word(2) != 0 {
            e.mem.alloc(0x20)
        } else {
            0
        };
        e.mem.set_u32(FOUND, u32::from(found != 0));
        e.mem.set_u32(LOOKUP_VALUE, found);
        if found != 0 {
            give_casts(e, found, &[TYPE_TES_FORM], &[(TYPE_TES_GLOBAL, found)]);
        }
        vec![this, holder]
    })
    .run()
    .assert_same();
}

/// The card's two member vtables and their four functions.
const MEMBER_A_VTABLE: u32 = 0x0305_0000;
const MEMBER_B_VTABLE: u32 = 0x0305_0100;
const MEMBER_A0: u32 = 0x0305_1000;
const MEMBER_A4: u32 = 0x0305_1004;
const MEMBER_B0: u32 = 0x0305_1100;
const MEMBER_B4: u32 = 0x0305_1104;

/// A card of 0xbc bytes whose sub-objects at +0x9c and +0xa8 have a vtable each (slots 0 and 4,
/// doubles), with doubles for the constructors and destructors it runs by address.
fn caravan_card(e: &mut Engine) -> u32 {
    let object = e.mem.alloc(0xbc);
    e.put_vtable(MEMBER_A_VTABLE, &[MEMBER_A0, MEMBER_A4]);
    e.put_vtable(MEMBER_B_VTABLE, &[MEMBER_B0, MEMBER_B4]);
    e.mem.set_u32(object + 0x9c, MEMBER_A_VTABLE);
    e.mem.set_u32(object + 0xa8, MEMBER_B_VTABLE);
    for a in [MEMBER_A0, MEMBER_A4, MEMBER_B0, MEMBER_B4] {
        e.register(a, |_, _| Ret::default());
    }
    for a in [
        0x0040_2d00u32,
        0x0048_a3d0,
        0x0040_2c20,
        0x0047_a130,
        0x0048_e7a0,
        0x0048_cc50,
        0x0047_b4f0,
        0x0048_e270,
        0x0048_e2e0,
        0x0047_b520,
        0x0048_e7d0,
        0x0047_a1a0,
        0x0040_2c40,
        0x0048_a490,
        0x0059_1300,
    ] {
        e.register(a, |_, _| Ret::default());
    }
    object
}

#[test]
fn caravan_card_construct() {
    Diff::new(entry!(0x0059_a370, caravan::card_construct(Ptr) -> Ptr))
        .ob_caller()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ob_world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            vec![caravan_card(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn caravan_card_release_members() {
    Diff::new(entry!(0x0059_a620, caravan::card_release_members(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| vec![caravan_card(e)])
        .run()
        .assert_same();
}

#[test]
fn caravan_card_init_members() {
    Diff::new(entry!(0x0059_a670, caravan::card_init_members(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| vec![caravan_card(e)])
        .run()
        .assert_same();
}

/// A form of `size` bytes: the test vtable, a type, flags and an id.
fn wide_form(e: &mut Engine, size: u32, kind: u32, id: u32) -> u32 {
    let f = e.mem.alloc(size);
    e.mem.set_u32(f, VTABLE);
    e.mem.set_u8(f + 4, kind as u8);
    e.mem.set_u32(f + 0xc, id);
    f
}

fn caravan_deck(e: &mut Engine) -> u32 {
    let d = e.mem.alloc(0x44);
    e.mem.set_u32(d + 0x28, 0xabcd);
    d
}

#[test]
fn caravan_card_destruct() {
    Diff::new(entry!(0x0059_a4f0, caravan::card_destruct(Ptr)))
        .ob_caller()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .translation_calls_plainly(&[0x0059_a620])
        .setup(|e, _| {
            ob_world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            vec![caravan_card(e)]
        })
        .run()
        .assert_same();
}

#[test]
fn caravan_card_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x0059_a4c0,
        caravan::card_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .ob_caller()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .translation_calls_plainly(&[0x0059_a4f0, 0x0059_a620])
    .setup(|e, case| {
        ob_world(e);
        e.mem.set_u8(0x011c_54b8, 1);
        vec![caravan_card(e), case.word(1)]
    })
    .run()
    .assert_same();
}

/// A list block that is not empty until `pops` nodes were popped: its two words are set, and the
/// pop clears them at the last one.
fn caravan_list_block(e: &mut Engine, pops: u32) -> u32 {
    let list = e.mem.alloc(8);
    e.mem.set_u32(list, 1);
    e.mem.set_u32(list + 4, 1);
    let left = std::rc::Rc::new(std::cell::Cell::new(pops));
    e.register_double(0x0063_f7b0, move |e, a| {
        let n = left.get() - 1;
        left.set(n);
        if n == 0 {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
        }
        Ret::default()
    });
    list
}

/// Nodes as chains of 8-byte (item, next) pairs.
fn caravan_chain(e: &mut Engine, items: &[u32]) -> u32 {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    next
}

#[test]
fn caravan_deck_copy() {
    Diff::new(entry!(0x0059_bd50, caravan::deck_copy(Ptr, u32)))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0])])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, _| {
            let this = caravan_deck(e);
            let source = caravan_deck(e);
            let list = caravan_list_block(e, 2);
            e.mem.set_u32(this + 0x24, list);
            let head = caravan_chain(e, &[0x11, 0x22]);
            e.mem.set_u32(source + 0x40, head);
            e.register(0x00ec_43fb, |_, a| ret(a[0]));
            e.register(0x0059_bb30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
            // The insert fills the emptied list, so the next item takes the add branch.
            e.register(0x0072_6c60, |e, a| {
                e.mem.set_u32(a[0], e.mem.u32(a[1]));
                Ret::default()
            });
            e.register(0x005a_e3d0, |_, _| Ret::default());
            e.register(0x0040_1170, |_, _| ret(0x99));
            e.register(0x004f_15a0, |_, _| Ret::default());
            for a in [0x0047_c050u32, 0x0047_c070, 0x0047_c600] {
                e.register_double(a, |_, _| Ret::default());
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn caravan_deck_compare() {
    Diff::new(entry!(0x0059_be50, caravan::deck_differs(Ptr, u32) -> bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[
            Input::Flag,
            Input::Of(&[2, 1]),
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
        ])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            let words = [
                case.word(0),
                case.word(1),
                case.word(2),
                case.word(3),
                case.word(4),
            ];
            let this = caravan_deck(e);
            let other = caravan_deck(e);
            let mine = caravan_chain(e, &[0x11, 0x22]);
            e.mem.set_u32(this + 0x40, mine);
            let theirs = caravan_chain(e, &[0x11, 0x22]);
            e.mem.set_u32(other + 0x40, theirs);
            e.register_double(0x00ec_43fb, move |_, a| {
                ret(if words[0] != 0 { 0 } else { a[0] })
            });
            e.register(0x0059_bb30, |e, a| ret(e.mem.u32(a[0] + 0x40)));
            e.register_double(0x005a_e380, move |_, _| ret(words[1]));
            e.register_double(0x005f_65d0, move |_, _| ret(words[2]));
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c670, move |_, _| ret(words[4]));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn caravan_thunk_to_base_deleting_destructor() {
    Diff::new(entry!(
        0x0059_bf40,
        caravan::card_base_deleting_destructor_thunk(Ptr, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0059_af90, |_, a| ret(a[0] ^ 0xff));
        vec![0x1000, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn caravan_thunk_to_two_word_function() {
    Diff::new(entry!(
        0x0059_bf50,
        caravan::card_base_two_word_thunk(Ptr, u32, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0061_6640, |_, a| ret(a[0] ^ 0xff));
        vec![0x1000, 5, 6]
    })
    .run()
    .assert_same();
}

#[test]
fn caravan_thunk_to_value_function() {
    Diff::new(entry!(
        0x0059_bf60,
        caravan::card_base_value_thunk(Ptr, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0059_adb0, |_, a| ret(a[0] ^ 0xff));
        vec![0x1000, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn caravan_thunk_to_sum() {
    Diff::new(entry!(
        0x0059_bf80,
        caravan::card_base_sum_thunk(Ptr, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, case| {
        let object = e.mem.alloc(0x80);
        e.mem.set_u32(object + 8, case.word(1));
        vec![object + 0x78, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn caravan_thunk_to_flag_test() {
    Diff::new(entry!(
        0x0059_bf90,
        caravan::card_base_flag_thunk(Ptr, u32) -> u32
    ))
    .forms()
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(0x0059_b850, |_, a| ret(a[0] ^ 0xff));
        vec![0x1000, 5]
    })
    .run()
    .assert_same();
}

#[test]
fn caravan_thunk_to_the_deleting_destructor() {
    Diff::new(entry!(
        0x0059_bf70,
        caravan::card_base_scalar_deleting_destructor_thunk(Ptr, u32) -> u32
    ))
    .ob_caller()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .translation_calls_plainly(&[0x0059_a4f0, 0x0059_a620])
    .setup(|e, case| {
        ob_world(e);
        e.mem.set_u8(0x011c_54b8, 1);
        // The thunk is called on a base sub-object 0x3c into the card.
        let card = caravan_card(e);
        vec![card + 0x3c, case.word(1)]
    })
    .run()
    .assert_same();
}

// TESGlobal (`globals`, from `run_005a6150`).

const GLOBAL_PLAYER: u32 = 0x011d_ea3c;
const GLOBAL_STEP: u32 = 0x0102_90b0;

#[test]
fn globals_flag_2_and_player_list() {
    Diff::new(entry!(0x005a_6150, globals::flag_2(Ptr) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let p = e.mem.alloc(0x620);
            e.mem.set_u32(p + 0x70, 0xffff_fff7);
            vec![p]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_6260, globals::player_list(Ptr) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let p = e.mem.alloc(0x620);
            e.mem.set_u32(p + 0x610, 0x1234);
            vec![p]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_count_steps() {
    Diff::new(entry!(
        0x005a_6170,
        globals::count_steps(Ptr, Ptr, u32, Ptr) -> bool
    ))
    .forms()
    .inputs(&[
        Input::Flag,
        Input::Of(&[60, 10, 100, 0x7fff_ffff]),
        Input::Of(&[100, 0]),
    ])
    .setup(|e, case| {
        world(e);
        let player = e.mem.alloc(0x620);
        e.set_global::<u32>(GLOBAL_PLAYER, player);
        e.map(0x0102_9000, 0x1000);
        e.set_global::<f64>(GLOBAL_STEP, 0.25);
        let form = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0xc, 0x77);
        let data = e.mem.alloc(0x40);
        e.mem.set_i32(data + 0x28, case.word(2) as i32);
        e.register_double(0x0050_4e60, move |_, _| ret(data));
        let item = e.mem.alloc(8);
        e.mem.set_u32(item, 0x77);
        e.mem.set_i32(item + 4, case.word(1) as i32);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, item);
        e.mem.set_u32(player + 0x610, node);
        let result = e.mem.alloc(8);
        e.mem.set_f64(result, 9.0);
        vec![0, if case.word(0) != 0 { form } else { 0 }, 0, result]
    })
    .run()
    .assert_same();
}

#[test]
fn globals_find_form() {
    Diff::new(entry!(
        0x005a_6280,
        globals::find_form(Ptr, Ptr, u32, Ptr) -> bool
    ))
    .forms()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        world(e);
        let player = e.mem.alloc(0x620);
        e.set_global::<u32>(GLOBAL_PLAYER, player);
        let form = e.mem.alloc(0x40);
        e.mem.set_u32(form + 0xc, 0x77);
        let other = e.mem.alloc(0x40);
        e.mem.set_u32(other + 0xc, 0x66);
        // Nodes start 4 bytes before the (item, next) pair the callees see.
        let n1 = e.mem.alloc(0xc);
        let n2 = e.mem.alloc(0xc);
        e.mem.set_u32(n1 + 4, other);
        e.mem.set_u32(n1 + 8, n2 + 4);
        e.mem
            .set_u32(n2 + 4, if case.word(0) == 2 { form } else { other });
        e.register_double(0x004f_2770, move |e, a| {
            assert_eq!(a, [player]);
            e.mem.u32(player).into_ret()
        });
        e.mem.set_u32(player, n1);
        let result = e.mem.alloc(8);
        vec![0, form, 0, result]
    })
    .run()
    .assert_same();
}

#[test]
fn globals_construct() {
    Diff::new(entry!(0x005a_6320, globals::construct(Ptr) -> Ptr))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.mem.set_u32(FORM_COUNT, 5);
            e.register(0x0040_37b0, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            vec![e.mem.alloc(0x28)]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_set_editor_id() {
    Diff::new(entry!(0x005a_63a0, globals::set_editor_id(Ptr, Ptr) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.register(0x0040_37f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x28), 0x7000]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_destruct() {
    Diff::new(entry!(0x005a_63f0, globals::destruct(Ptr)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
        .setup(|e, case| {
            let f = dying_form(e, 0, case.word(0), case.word(1) != 0);
            e.register(0x0048_3710, |_, _| Ret::default());
            e.register(0x0040_37d0, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x005a_63c0,
        globals::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Of(&[0]), Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0048_3710, |_, _| Ret::default());
        e.register(0x0040_37d0, |_, _| Ret::default());
        vec![f, case.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn globals_save() {
    Diff::new(entry!(0x005a_6460, globals::save(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            registries(e, true, 1, true, false, 0);
            let f = form(e, 0x20, 0, 1);
            e.mem.set_u8(f + 0x20, case.word(0) as u8);
            e.mem.set_u32(f + 0x24, 0x7f80_0005 | (case.word(1) & 1));
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_load() {
    use std::cell::RefCell;
    use std::rc::Rc;
    Diff::new(entry!(0x005a_64b0, globals::load(Ptr, Ptr) -> bool))
        .ignore_calls(&[0x0040_1660])
        .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
        .local_at(0x0047_2890, 1, 8)
        .inputs(&[Input::Of(&[6, 7]), Input::Flag])
        .setup(|e, case| {
            world(e);
            let chunks = Rc::new(RefCell::new((
                vec![0x444e_424f, 0x4d41_4e46, 0x5654_4c46, 0x0101_0101],
                0usize,
            )));
            let form_type = case.word(0);
            e.register_double(0x0047_2660, move |_, _| ret(form_type));
            let c0 = chunks.clone();
            e.register_double(0x0047_26b0, move |_, _| {
                let c = c0.borrow();
                ret(c.0.get(c.1).copied().unwrap_or(0))
            });
            let c1 = chunks.clone();
            e.register_double(0x0047_26f0, move |_, _| {
                let mut c = c1.borrow_mut();
                c.1 += 1;
                ret(u32::from(c.1 < c.0.len()))
            });
            e.register(0x0040_1660, |_, _| ret(8));
            e.register(0x0047_2890, |_, _| Ret::default());
            e.register(0x0047_27f0, |_, _| Ret::default());
            let f = form(e, 0x20, 0, 1);
            e.mem.set_u32(f, VTABLE);
            e.mem.set_u32(VTABLE + 0xe0, 0x0000_10e0);
            e.register(0x0000_10e0, |_, _| Ret::default());
            let file = file(e, false);
            vec![f, file]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_copy() {
    Diff::new(entry!(0x005a_65e0, globals::copy(Ptr, u32)))
        .forms()
        .inputs(&[Input::Of(&[0, 3])])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let source = form(e, 0x20, 0, 2);
            give_casts(e, source, &[0x0118_3028], &[(0x0118_3ad4, source)]);
            e.register(0x0052_9ea0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x20))));
            e.register(0x0052_6ac0, |e, a| Ret {
                st0: f64::from(e.mem.f32(a[0] + 0x24)),
                ..Ret::default()
            });
            e.map(0x0118_3000, 0x1000);
            if case.word(0) == 0 {
                e.mem.set_u8(source + 0x20, 0x6c);
                e.mem.set_f32(source + 0x24, -3.5);
            }
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_compare() {
    Diff::new(entry!(0x005a_6640, globals::compare(Ptr, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Flag])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let other = form(e, 0x20, 0, 2);
            e.mem.set_u8(this + 0x20, case.word(1) as u8);
            e.mem.set_u8(other + 0x20, case.word(2) as u8);
            e.mem.set_f32(this + 0x24, 1.0);
            e.mem
                .set_f32(other + 0x24, if case.word(0) != 0 { f32::NAN } else { 1.0 });
            give_casts(e, other, &[0x0118_3028], &[(0x0118_3ad4, other)]);
            e.register(0x0052_9ea0, |e, a| ret(u32::from(e.mem.u8(a[0] + 0x20))));
            e.register(0x0052_6ac0, |e, a| Ret {
                st0: f64::from(e.mem.f32(a[0] + 0x24)),
                ..Ret::default()
            });
            e.map(0x0118_3000, 0x1000);
            vec![this, other]
        })
        .run()
        .assert_same();
}

// The media classes (`media`, from `run_00595310`, `run_005963d0` and `run_00599550`).

const MEDIA_RATIO_START: u32 = 0x0101_3974;
const MEDIA_RATIO_LIMIT: u32 = 0x0101_7a40;
const MEDIA_THOUSAND: u32 = 0x0101_7b70;
const MEDIA_ONE: u32 = 0x0101_2070;
const MEDIA_TWO: u32 = 0x0101_1590;
const MEDIA_SCALE: u32 = 0x0103_4200;
const MEDIA_DIVISOR: u32 = 0x0103_4208;
const MEDIA_CACHED: u32 = 0x011c_a9e8;
const MEDIA_PLAYER: u32 = 0x011d_ea3c;
const MEDIA_OWNER: u32 = 0x011d_ea10;
const MEDIA_LAST: u32 = 0x011d_d374;
const MEDIA_SET_TIME: u32 = 0x011c_a9fc;
const MEDIA_NEXT: u32 = 0x011d_d37c;

/// The media globals the runs read, mapped and set to their exe values.
fn media_globals(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_6000,
        0x0101_7000,
        0x0102_3000,
        0x0102_6000,
        0x0103_3000,
        0x0103_4000,
        0x011c_a000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_f32(0x0103_4424, 1.5);
    e.mem.set_f32(0x0101_6410, 2.5);
    e.mem.set_f32(0x0103_395c, 3.5);
    e.mem.set_f32(0x0102_3cd8, 4.5);
    e.mem.set_f32(0x0103_4294, 5.5);
    e.mem.set_f32(MEDIA_RATIO_START, 1000.0);
    e.mem.set_f64(MEDIA_RATIO_LIMIT, 100.0);
    e.mem.set_f64(MEDIA_THOUSAND, 1000.0);
    e.mem.set_f64(MEDIA_ONE, 1.0);
    e.mem.set_f64(MEDIA_TWO, 2.0);
    e.mem.set_f64(MEDIA_SCALE, 0.09375);
    e.mem.set_f64(MEDIA_DIVISOR, 6.0);
}

#[test]
fn media_controller_construct() {
    Diff::new(entry!(0x0059_5310, media::controller_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.register(0x0040_2d00, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            e.register(0x0047_0470, |_, _| Ret::default());
            vec![e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_controller_deleting_destructor() {
    Diff::new(entry!(
        0x0059_5530,
        media::controller_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .translation_calls_plainly(&[0x0059_60a0])
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0046_ffb0, |_, _| Ret::default());
        e.register(0x0059_1300, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn media_controller_update() {
    Diff::new(entry!(0x0059_5600, media::controller_update(Ptr, u8) -> u8))
        .forms()
        .family(&PATHING)
        .goes_by_address(NATIVES_BY_ADDRESS)
        .translation_calls_plainly(&[0x0059_5c80])
        .translation_calls_plainly(&[0x0059_5cb0, 0x0059_5cf0, 0x0059_5d10, 0x0059_5d30])
        .inputs(&[
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1, 2, 3]),
        ])
        .setup(|e, case| {
            media_runtime(e);
            let this = e.mem.alloc(0xb8);
            let b = this;
            let mode = case.word(5);
            let player = if mode == 1 { 0 } else { e.mem.alloc(0xd50) };
            e.mem.set_u32(MEDIA_PLAYER, player);
            let owner = e.mem.alloc(0x80);
            e.mem.set_u32(MEDIA_OWNER, owner);
            let vtable = 0x0f00_0000;
            let position_fn = 0x0f10_0000;
            let mut slots = vec![0u32; 0x1f4 / 4 + 1];
            slots[0x1f4 / 4] = position_fn;
            e.put_vtable(vtable, &slots);
            if player != 0 {
                e.mem.set_u32(player, vtable);
            }
            let near = e.mem.alloc(0x40);
            e.mem.set_u32(near, vtable);
            let near_point = e.mem.alloc(12);
            e.mem.set_f32(near_point, 3.0);
            e.mem.set_f32(near_point + 4, 4.0);
            let player_point = e.mem.alloc(12);
            e.register_double(position_fn, move |_, a| {
                ret(if a[0] == near {
                    near_point
                } else {
                    player_point
                })
            });
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, near);
            e.register_double(0x0096_9930, move |_, _| ret(slot));
            e.register_double(0x0056_8cb0, move |_, _| Ret {
                st0: 10.0,
                ..Ret::default()
            });

            e.register(0x0045_3a70, |_, _| ret(0x1234));
            e.register(0x0063_d040, |_, _| ret(5000));
            // The default object manager's index 6, read by the real native (forms-005 made
            // GetDefaultObject native): the singleton with its loaded test answering 1.
            e.map(0x011c_a80c, 4);
            let manager = e.mem.alloc(0xa0);
            e.mem.set_u32(0x011c_a80c, manager);
            e.mem.set_u32(manager + 0x18 + 6 * 4, 0x99);
            e.register(0x0040_13e0, |_, _| ret(1));
            e.register(0x005f_d3b0, |_, _| ret(3));
            let member = case.word(4) != 0;
            e.register_double(0x008b_8e90, move |_, _| member.into_ret());
            e.register(0x0080_41a0, |_, _| ret(1));
            e.register(0x0096_6a20, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            e.register(0x0094_4460, |_, _| ret(1));
            e.register(0x0090_5330, |_, _| Ret::default());
            e.register(0x0090_5820, |_, _| Ret::default());
            // The location list: one entry.
            // Two members: the first counts into +0x44 but not +0x40 (its byte is clear), the
            // second counts into both, so the two counters part.
            let member_a = e.mem.alloc(4);
            let member_b = e.mem.alloc(4);
            let first = e.mem.alloc(8);
            e.mem.set_u32(first, member_a);
            e.mem.set_u8(first + 4, 0);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, member_b);
            e.mem.set_u8(second + 4, 1);
            let node2 = e.mem.alloc(8);
            e.mem.set_u32(node2, second);
            e.mem.set_u32(node2 + 4, 0);
            let list = e.mem.alloc(8);
            e.mem.set_u32(list, first);
            e.mem.set_u32(list + 4, node2);
            if player != 0 {
                e.mem.set_u32(player + 0xd48, list);
            }
            let faction = e.mem.alloc(4);
            e.mem.set_u32(b + 0x60, faction);
            e.mem.set_u32(b + 0x44, case.word(0));
            e.mem.set_u32(b + 0x48, case.word(1));
            e.mem.set_u32(b + 0x6c, case.word(2));
            e.mem.set_f32(b + 0x7c, 0.5);
            let pick = e.mem.alloc(0x40);
            e.mem.set_u32(b + 0x50, pick);
            e.mem.set_u32(MEDIA_LAST, b);
            // A time after `now`: the ratio check's early return. The JIP fixes bit makes the
            // reaction go through the G110 site at 005956bc.
            e.mem.set_u32(b + 0x24, if mode == 2 { 6000 } else { 0 });
            if mode == 3 {
                e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
                e.on_site(
                    engine_core::extend::SiteSlot::new(
                        engine_core::extend::Owner::Jip,
                        0x0059_56bc,
                    ),
                    |_, _| Some(2),
                );
            }
            vec![this, 1]
        })
        .run()
        .assert_same();
}

#[test]
fn media_clear_entry() {
    Diff::new(entry!(0x0059_5cb0, media::clear_entry(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let o = e.mem.alloc(0x40);
            for off in 0x24..0x38 {
                e.mem.set_u8(o + off, 0xff);
            }
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn media_low_four_bits() {
    Diff::new(entry!(0x0059_5cf0, media::low_four_bits(Ptr) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 0x47, 0x3f, 0xffff_ffff])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x70);
            e.mem.set_u32(o + 0x6c, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_list() {
    Diff::new(entry!(0x0059_5d10, media::media_list(Ptr) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 0xabcd])])
        .setup(|e, case| {
            let o = e.mem.alloc(0xd50);
            e.mem.set_u32(o + 0xd48, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn media_bit_six_and_byte_at_50() {
    Diff::new(entry!(0x0059_5e80, media::bit_six(Ptr) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 0x40, 0x41, 0xffff_ffff])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x70);
            e.mem.set_u32(o + 0x6c, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_5f10, media::byte_at_50(Ptr, i32) -> u8))
        .forms()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 3, 4, 0xffff_ffff])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x60);
            for i in 0..4 {
                e.mem.set_u8(o + 0x50 + i, 10 + i as u8);
            }
            vec![o, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_level_0() {
    Diff::new(entry!(0x0059_5ea0, media::level_0(Ptr) -> f32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            media_globals(e);
            let cache = MEDIA_CACHED + 4 * 8u32;
            e.set_global(cache, 7.0f32);
            let this = e.mem.alloc(0x120);
            let source = e.mem.alloc(0x60);
            e.mem.set_u8(source + 0x50 + 8, 3);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 0xc, source);
                }
                1 => {
                    e.mem.set_u32(this + 0x118, 0x100 | 0x1);
                    e.mem.set_u32(this + 0xc, source);
                }
                _ => {
                    e.mem.set_u32(this + 0x118, 0x100 | 0x1);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_level_1() {
    Diff::new(entry!(0x0059_5f50, media::level_1(Ptr) -> f32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            media_globals(e);
            let cache = MEDIA_CACHED + 4 * 9u32;
            e.set_global(cache, 7.0f32);
            let this = e.mem.alloc(0x120);
            let source = e.mem.alloc(0x60);
            e.mem.set_u8(source + 0x50 + 9, 3);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 0xc, source);
                }
                1 => {
                    e.mem.set_u32(this + 0x118, 0x200 | 0x1);
                    e.mem.set_u32(this + 0xc, source);
                }
                _ => {
                    e.mem.set_u32(this + 0x118, 0x200 | 0x1);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_level_2() {
    Diff::new(entry!(0x0059_5fc0, media::level_2(Ptr) -> f32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            media_globals(e);
            let cache = MEDIA_CACHED + 4 * 10u32;
            e.set_global(cache, 7.0f32);
            let this = e.mem.alloc(0x120);
            let source = e.mem.alloc(0x60);
            e.mem.set_u8(source + 0x50 + 10, 3);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 0xc, source);
                }
                1 => {
                    e.mem.set_u32(this + 0x118, 0x400 | 0x1);
                    e.mem.set_u32(this + 0xc, source);
                }
                _ => {
                    e.mem.set_u32(this + 0x118, 0x400 | 0x1);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_level_3() {
    Diff::new(entry!(0x0059_6030, media::level_3(Ptr) -> f32))
        .forms()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            world(e);
            media_globals(e);
            let cache = MEDIA_CACHED + 4 * 11u32;
            e.set_global(cache, 7.0f32);
            let this = e.mem.alloc(0x120);
            let source = e.mem.alloc(0x60);
            e.mem.set_u8(source + 0x50 + 11, 3);
            match case.word(0) {
                0 => {
                    e.mem.set_u32(this + 0xc, source);
                }
                1 => {
                    e.mem.set_u32(this + 0x118, 0x800 | 0x1);
                    e.mem.set_u32(this + 0xc, source);
                }
                _ => {
                    e.mem.set_u32(this + 0x118, 0x800 | 0x1);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_matches() {
    Diff::new(entry!(0x0059_5d30, media::media_matches(Ptr) -> bool))
        .forms()
        .translation_calls_plainly(&[0x0059_5ea0, 0x0059_5f50, 0x0059_5fc0, 0x0059_6030])
        .inputs(&[Input::Of(&[0, 1, 2, 0x40]), Input::Of(&[0, 16, 0x20])])
        .setup(|e, case| {
            world(e);
            media_globals(e);
            let owner = e.mem.alloc(0x80);
            e.mem.set_u32(MEDIA_OWNER, owner);
            let this = e.mem.alloc(0x120);
            let target = e.mem.alloc(0x120);
            e.mem
                .set_u32(owner + 0x68, if case.word(0) == 3 { 0 } else { target });
            e.mem.set_u32(this + 0x6c, case.word(0));
            e.mem.set_u32(this + 0x80, case.word(1));
            e.mem.set_u32(this + 0x84, case.word(1) + 16);
            // The levels are read on the target, through its +0xC object: a dirty +0x118 bit
            // there refreshes the cache. `this` has its own dirty bit and a different +0xC
            // object, so reading the levels on `this` would clear the wrong bit and cache
            // the wrong floats.
            let wrong = e.mem.alloc(0x60);
            e.mem.set_u8(wrong + 0x50, 1);
            e.mem.set_u32(this + 0xc, wrong);
            e.mem.set_u32(this + 0x118, 0xf00);
            let source = e.mem.alloc(0x60);
            for i in 0..4 {
                e.mem.set_u8(source + 0x50 + i, 6 * (i as u8 + 1));
            }
            e.mem.set_u32(target + 0xc, source);
            e.mem.set_u32(target + 0x118, 0xf00);
            for i in 0..4 {
                e.set_global(MEDIA_CACHED + 4 * i, [1.0f32, 2.0, 3.0, 4.0][i as usize]);
            }
            e.register(0x0096_6a20, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_matches_reads_the_targets_levels() {
    let mut e = Engine::new();
    world(&mut e);
    media_globals(&mut e);
    let owner = e.mem.alloc(0x80);
    e.mem.set_u32(MEDIA_OWNER, owner);
    let this = e.mem.alloc(0x120);
    let target = e.mem.alloc(0x120);
    e.mem.set_u32(owner + 0x68, target);
    e.mem.set_u32(this + 0x6c, 0x40);
    let wrong = e.mem.alloc(0x60);
    e.mem.set_u8(wrong + 0x50, 1);
    e.mem.set_u32(this + 0xc, wrong);
    e.mem.set_u32(this + 0x118, 0xf00);
    let source = e.mem.alloc(0x60);
    for i in 0..4 {
        e.mem.set_u8(source + 0x50 + i, 6 * (i as u8 + 1));
    }
    e.mem.set_u32(target + 0xc, source);
    e.mem.set_u32(target + 0x118, 0xf00);
    for i in 0..4 {
        e.set_global(MEDIA_CACHED + 4 * i, 0.0f32);
    }
    e.register(0x0096_6a20, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    assert!(media::media_matches(&mut e, Ptr::new(this)));
    for i in 0..4 {
        assert_eq!(
            e.global::<f32>(MEDIA_CACHED + 4 * i),
            i as f32 + 1.0,
            "the cache is refreshed from the target's object"
        );
    }
    assert_eq!(
        e.mem.u32(target + 0x118),
        0,
        "the target's dirty bits are cleared"
    );
    assert_eq!(
        e.mem.u32(this + 0x118),
        0xf00,
        "this object's bits are untouched"
    );
}

#[test]
fn media_controller_reset_and_clear_lists() {
    Diff::new(entry!(0x0059_74f0, media::controller_reset(Ptr)))
        .ob_caller()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .translation_calls_plainly(&[0x0059_75b0])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ob_world(e);
            media_globals(e);
            e.register(0x0047_0470, |_, _| Ret::default());
            vec![e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_75b0, media::controller_clear_lists(Ptr)))
        .ob_caller()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            ob_world(e);
            e.register(0x0047_0470, |_, _| Ret::default());
            vec![e.mem.alloc(0xb8)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_controller_destruct() {
    Diff::new(entry!(0x0059_60a0, media::controller_destruct(Ptr)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x0046_ffb0, |_, _| Ret::default());
            e.register(0x0059_1300, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
}

#[test]
fn media_track_construct_and_reset() {
    Diff::new(entry!(0x0059_77d0, media::track_construct(Ptr) -> Ptr))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.register(0x0040_37b0, |_, _| Ret::default());
            e.register(0x0040_37f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_7850, media::track_reset(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.register(0x0040_37f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_set_construct() {
    Diff::new(entry!(0x0059_7610, media::media_set_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.register(0x0040_2d00, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            e.register(0x0040_37b0, |_, _| Ret::default());
            e.register(0x0040_37f0, |_, _| Ret::default());
            vec![e.mem.alloc(0xc4)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_controller_load() {
    use std::cell::RefCell;
    use std::rc::Rc;
    Diff::new(entry!(0x0059_63d0, media::controller_load(Ptr, Ptr) -> bool))
        .ignore_calls(&[0x0040_1660])
        .goes_by_address(&[0x0048_5110, 0x0048_4ab0])
        .local_at(0x0047_2890, 1, 0x10)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            let chunks = Rc::new(RefCell::new((
                vec![
                    0x4449_4445u32,
                    0x444e_424f,
                    0x4c4c_5546,
                    0x314d_414e,
                    0x324d_414e,
                    0x334d_414e,
                    0x344d_414e,
                    0x354d_414e,
                    0x364d_414e,
                    0x374d_414e,
                    0x4d41_4e46,
                    0x4d41_4e52,
                    0x4d41_4e48,
                    0x4d41_4e59,
                    0x4d41_4e57,
                    0x4d41_4e58,
                    0x4d41_4e4c,
                    0x4d41_4e47,
                    0x4d41_4e5a,
                ],
                0usize,
            )));
            let c = chunks.clone();
            e.register_double(0x0047_26b0, move |_, _| {
                let c = c.borrow();
                ret(c.0.get(c.1).copied().unwrap_or(0))
            });
            let c1 = chunks.clone();
            e.register_double(0x0047_26f0, move |_, _| {
                let mut c = c1.borrow_mut();
                c.1 += 1;
                ret(u32::from(c.1 < c.0.len()))
            });
            let c2 = chunks.clone();
            e.register_double(0x0047_27f0, move |e, a| {
                let c = c2.borrow();
                e.mem.set_u32(a[1], c.0[c.1]);
                Ret::default()
            });
            e.register(0x0047_2890, |_, _| Ret::default());
            e.register(0x0040_1660, |_, _| ret(8));
            e.register(0x0048_7050, |_, _| Ret::default());
            e.register(0x005a_e3d0, |_, _| Ret::default());
            let this = e.mem.alloc(0xc0);
            e.mem.set_u32(this, VTABLE);
            e.mem.set_u32(VTABLE + 0xe0, 0x0000_10e0);
            e.register(0x0000_10e0, |_, _| Ret::default());
            vec![this, file(e, false)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_controller_save() {
    Diff::new(entry!(0x0059_6790, media::controller_save(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            let this = wide_form(e, 0xc0, 0x20, 1);
            e.mem.set_u32(this + 0x6c, case.word(0));
            e.mem.set_f32(this + 0x70, 1.0);
            e.mem.set_u32(this + 0x80, 2);
            let faction = if case.word(1) != 0 {
                form(e, 0x20, 0, 5)
            } else {
                0
            };
            e.mem.set_u32(this + 0x60, faction);
            let saved = form(e, 0x20, 0, 7);
            llist(e, this + 0x88, &[saved]);
            vec![this]
        })
        .run()
        .assert_same();
}

/// A form list at `head`: one node per item, the last node's item 0.
fn llist(e: &mut Engine, head: u32, items: &[u32]) {
    let mut next = 0;
    for item in items.iter().rev() {
        let node = e.mem.alloc(8);
        e.mem.set_u32(node, *item);
        e.mem.set_u32(node + 4, next);
        next = node;
    }
    let empty = e.mem.alloc(8);
    e.mem.set_u32(empty, 0);
    if next == 0 {
        e.mem.set_u32(head, 0);
        e.mem.set_u32(head + 4, 0);
    } else {
        // The list's first node is embedded at `head`; the rest follows it.
        let first = e.mem.u32(next);
        let after = e.mem.u32(next + 4);
        e.mem.set_u32(head, first);
        e.mem.set_u32(head + 4, after);
    }
}

#[test]
fn media_controller_copy() {
    Diff::new(entry!(0x0059_6ac0, media::controller_copy(Ptr, u32)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let this = wide_form(e, 0xc0, 0x20, 1);
            let other = wide_form(e, 0xc0, 0x20, 2);
            e.mem.set_f32(other + 0x70, 2.0);
            e.mem.set_u32(other + 0x80, 3);
            let saved = form(e, 0x20, 0, 7);
            llist(e, other + 0x88, &[saved]);
            give_casts(
                e,
                other,
                &[0x0118_3028],
                &[(0x0118_418c, if case.word(0) != 0 { 0 } else { other })],
            );
            e.register(0x0047_0470, |_, _| Ret::default());
            e.register(0x005a_e3d0, |_, _| Ret::default());
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c600, |_, _| Ret::default());
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn media_controller_differs() {
    Diff::new(entry!(0x0059_6d70, media::controller_differs(Ptr, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let this = wide_form(e, 0xc0, 0x20, 1);
            let other = wide_form(e, 0xc0, 0x20, 2);
            e.mem.set_u32(this + 0x6c, case.word(0));
            e.mem.set_u32(
                other + 0x6c,
                if case.word(0) == 1 { 9 } else { case.word(0) },
            );
            e.mem.set_f32(this + 0x70, 1.0);
            e.mem
                .set_f32(other + 0x70, if case.word(1) != 0 { 2.0 } else { 1.0 });
            let vtable = 0x0f20_0000;
            let mut slots = vec![0u32; 0x110 / 4 + 1];
            slots[0x10c / 4] = 0x0f30_0000;
            e.put_vtable(vtable, &slots);
            let item = e.mem.alloc(8);
            e.mem.set_u32(item, vtable);
            llist(e, this + 0x88, &[item]);
            llist(e, other + 0x88, &[item]);
            give_casts(e, other, &[0x0118_3028], &[(0x0118_418c, other)]);
            e.register_double(0x005a_e380, |_, _| ret(1));
            let third = case.word(2);
            e.register_double(0x0f30_0000, move |_, _| ret(third));
            vec![this, other]
        })
        .run()
        .assert_same();
}

/// The media set object: six tracks (each its string word and two floats) and the fields the
/// runs read.
fn media_set_object(e: &mut Engine) -> u32 {
    let m = e.mem.alloc(0xc4);
    for track in [0x48u32, 0x58, 0x68, 0x78, 0x88, 0x98] {
        e.mem.set_u32(m + track, 0x5151_0000 | track);
        e.mem.set_f32(m + track + 8, 0.5 + track as f32 * 0.001);
        e.mem.set_f32(m + track + 0xc, 2.0);
    }
    e.mem.set_f32(m + 0xac, 0.5);
    e.mem.set_f32(m + 0xb0, 0.25);
    e.mem.set_f32(m + 0xb4, 0.125);
    m
}

/// The audio media helpers of the media runs, as doubles.
fn media_runtime(e: &mut Engine) {
    world(e);
    media_globals(e);
    for (addr, value) in [
        (0x0083_0750u32, 1u32),
        (0x0083_0970, 1000),
        (0x0083_0a20, 100),
        (0x0083_08c0, 500),
    ] {
        e.register_double(addr, move |_, _| ret(value));
    }
    for addr in [
        0x0083_0680u32,
        0x0083_00c0,
        0x0083_04c0,
        0x0083_05e0,
        0x0083_0610,
        0x0070_37c0,
        0x0094_4460,
        0x0096_6a20,
        0x0045_3a70,
        0x00ad_73b0,
        0x00ad_8830,
        0x0048_3710,
        0x0071_aa80,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(0x0094_4460, |_, _| ret(2));
    e.register(0x0096_6a20, |_, _| Ret {
        st0: 2.0,
        ..Ret::default()
    });
    e.register(0x0071_aa80, |_, _| ret(1));
}

#[test]
fn media_media_set_destruct_and_holder() {
    Diff::new(entry!(0x0059_78b0, media::media_set_destruct(Ptr)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x007d_9ec0, |_, _| Ret::default());
            e.register(0x0059_1300, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_7880,
        media::media_set_holder_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x007d_9ec0, |_, _| Ret::default());
        e.register(0x0059_1300, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn media_run_media_set() {
    Diff::new(entry!(0x0059_7990, media::run_media_set(Ptr, u32, u8, u32) -> u8))
        .forms()
        .inputs(&[
            Input::Of(&[5, 3, 0]),
            Input::Of(&[1000, 0]),
            Input::Flag,
            Input::Of(&[0, 0x4000]),
        ])
        .setup(|e, case| {
            media_runtime(e);
            let m = media_set_object(e);
            e.mem.set_u32(m + 0x44, case.word(0));
            e.mem.set_u32(MEDIA_SET_TIME, case.word(1));
            e.mem.set_u32(m + 0x2c, case.word(1));
            e.mem.set_u8(m + 0x31, case.word(2) as u8);
            e.mem.set_u8(m + 0x34, case.word(2) as u8);
            let owner = e.mem.alloc(0x80);
            e.mem.set_u32(MEDIA_OWNER, owner);
            let location = e.mem.alloc(0x80);
            e.mem.set_u32(location + 0x6c, case.word(3));
            vec![m, case.word(1), case.word(2), location]
        })
        .goes_by_address(NATIVES_BY_ADDRESS)
        .run()
        .assert_same();
}

#[test]
fn media_music_type_run() {
    Diff::new(entry!(0x0059_7a60, media::music_type_run(Ptr, u32, u8, u32) -> bool))
        .forms()
        .translation_calls_plainly(&[0x0059_8000, 0x0059_8020, 0x0059_8040])
        .inputs(&[
            Input::Of(&[0, 0x3f]),
            Input::Of(&[5000, 100]),
            Input::Flag,
            Input::Of(&[0, 1]),
            Input::Of(&[0, 2000]),
            Input::Flag,
        ])
        .setup(|e, case| {
            media_runtime(e);
            let m = media_set_object(e);
            e.mem.set_u32(m + 0x2c, case.word(1));
            e.mem.set_u8(m + 0xa8, case.word(0) as u8);
            e.mem.set_u8(m + 0x31, case.word(0) as u8);
            e.mem.set_u8(m + 0x33, case.word(3) as u8);
            e.mem.set_u8(m + 0x34, 1);
            for (offset, value) in [
                (0x54u32, 0.1f32),
                (0x64, 0.2),
                (0x74, 0.52),
                (0x84, 0.53),
                (0x94, 0.6),
                (0xa4, 0.7),
            ] {
                e.mem.set_f32(m + offset, value);
            }
            e.mem.set_u32(MEDIA_NEXT, 1);
            let location = e.mem.alloc(0x80);
            // Level 0.525: above 0x74's threshold (0.52), below 0x84's (0.53).
            e.mem.set_u32(location + 0x3c, 0.00525f32.to_bits());
            e.mem.set_u8(location + 0x37, case.word(3) as u8);
            // The restart block's state: 1 makes it answer false after the fade.
            e.mem
                .set_u32(location + 0x6c, if case.word(5) != 0 { 0x10 } else { 0 });
            vec![m, case.word(4), case.word(2), location]
        })
        .run()
        .assert_same();
}

#[test]
fn media_location_getters() {
    Diff::new(entry!(0x0059_8000, media::location_state(Ptr) -> u32))
        .forms()
        .inputs(&[Input::Of(&[0, 0x10, 0x30, 0xffff_ffff])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x80);
            e.mem.set_u32(o + 0x6c, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_8020, media::location_byte_37(Ptr) -> u8))
        .forms()
        .inputs(&[Input::Of(&[0, 0x100])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x80);
            e.mem.set_u8(o + 0x37, case.word(0) as u8);
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_8040, media::level_float(Ptr) -> f32))
        .forms()
        .inputs(&[Input::Of(&[0, 0x7f80_0001])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x80);
            e.mem.set_u32(o + 0x3c, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn media_kind_2_run() {
    Diff::new(entry!(0x0059_8060, media::kind_2_run(Ptr, u32, u8, u32) -> bool))
        .forms()
        .translation_calls_plainly(&[0x0059_8000, 0x0059_8040])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Of(&[100, 5000]),
            Input::Flag,
            Input::Flag,
            Input::Of(&[0, 1000]),
            Input::Flag,
        ])
        .setup(|e, case| {
            media_runtime(e);
            let m = media_set_object(e);
            e.mem.set_u32(m + 0x2c, case.word(1));
            e.mem.set_u8(m + 0x31, case.word(0) as u8);
            e.mem.set_u8(m + 0x32, 1);
            e.mem.set_u8(m + 0x34, case.word(0) as u8);
            e.mem.set_u32(MEDIA_NEXT, 1);
            e.mem.set_u32(MEDIA_SET_TIME, 10);
            let location = e.mem.alloc(0x80);
            // 250.0 is not low (the fade-out else-if), 50.0 is.
            e.mem.set_u32(
                location + 0x3c,
                if case.word(3) != 0 { 250.0f32 } else { 50.0 }.to_bits(),
            );
            // The restart block's state: 1 makes it answer false after the fade.
            e.mem
                .set_u32(location + 0x6c, if case.word(5) != 0 { 0x10 } else { 0 });
            vec![m, case.word(4), case.word(2), location]
        })
        .run()
        .assert_same();
}

#[test]
fn media_run_kind_0() {
    Diff::new(entry!(0x0059_8550, media::run_kind_0(Ptr, u8, u32, u32) -> u8))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[100, 5000]), Input::Flag])
        .setup(|e, case| {
            media_runtime(e);
            let m = media_set_object(e);
            e.mem.set_u8(m + 0x30, case.word(0) as u8);
            e.mem.set_u32(MEDIA_SET_TIME, case.word(1));
            // With the flag set the channel is not playing (the start block), without it it
            // plays (the fade block).
            let playing = u32::from(case.word(2) == 0);
            e.register_double(0x0083_0750, move |_, _| ret(playing));
            vec![m, case.word(2), case.word(1), 4]
        })
        .run()
        .assert_same();
}

#[test]
fn media_kind_3_run() {
    Diff::new(entry!(0x0059_8890, media::kind_3_run(Ptr, u32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[5, 10]), Input::Of(&[0, 20]), Input::Flag])
        .setup(|e, case| {
            media_runtime(e);
            let m = media_set_object(e);
            e.mem.set_u32(MEDIA_SET_TIME, case.word(0));
            let owner = e.mem.alloc(0x80);
            e.mem.set_u32(MEDIA_OWNER, owner);
            // A time above the set time runs the body; the object's level 3 either passes
            // 00966a20's 2.0 (the +0xBC sound) or not (the +0xC0 one).
            if case.word(1) != 0 {
                let object = e.mem.alloc(0x120);
                e.mem.set_u32(owner + 0x68, object);
            }
            e.set_global(MEDIA_CACHED, 1.0f32);
            e.set_global(
                MEDIA_CACHED + 12,
                if case.word(2) != 0 { 3.0f32 } else { 1.0 },
            );
            let sound = form(e, 0x20, 0, 3);
            e.mem.set_u32(m + 0xbc, sound);
            e.mem.set_u32(m + 0xc0, sound);
            vec![m, case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_set_copy() {
    Diff::new(entry!(0x0059_9550, media::media_set_copy(Ptr, u32)))
        .forms()
        .translation_calls_plainly(&[0x0059_9700, 0x0059_9780])
        .inputs(&[Input::Of(&[0])])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, _| {
            world(e);
            let this = media_set_object(e);
            let other = media_set_object(e);
            for track in [0x48u32, 0x58, 0x68, 0x78, 0x88, 0x98] {
                e.mem.set_u32(other + track, 0x9000 + track);
            }
            e.mem.set_u32(other + 0x44, 7);
            e.mem.set_u32(other + 0xac, 2.0f32.to_bits());
            e.mem.set_u32(other, VTABLE);
            give_casts(e, other, &[0x0118_3028], &[(0x0118_6168, other)]);
            e.register(0x0040_47f0, |_, _| Ret::default());
            e.register(0x0040_37f0, |_, _| Ret::default());
            e.register(0x007d_9ec0, |_, _| Ret::default());
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c600, |_, _| Ret::default());
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn media_track_assign_and_copy() {
    Diff::new(entry!(
        0x0059_9700,
        media::track_assign(Ptr, u32, u32, f32, f32)
    ))
    .forms()
    .inputs(&[Input::Of(&[0]), Input::Of(&[0x1234])])
    .setup(|e, case| {
        e.register(0x0040_37f0, |_, _| Ret::default());
        e.register(0x007d_9ec0, |_, _| Ret::default());
        vec![
            e.mem.alloc(0x10),
            case.word(1),
            4,
            1.5f32.to_bits(),
            2.5f32.to_bits(),
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x0059_9780, media::track_copy(Ptr, u32) -> Ptr))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source + 8, 0x7f80_0001);
            e.mem.set_f32(source + 0xc, 2.5);
            e.register(0x0040_47f0, |_, _| Ret::default());
            vec![e.mem.alloc(0x10), source]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_set_differs() {
    Diff::new(entry!(0x0059_97c0, media::media_set_differs(Ptr, u32) -> bool))
        .forms()
        .translation_calls_plainly(&[0x0059_9780, 0x0059_9a50])
        .inputs(&[
            Input::Of(&[0, 1]),
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
            Input::Flag,
        ])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            world(e);
            let this = media_set_object(e);
            let other = media_set_object(e);
            for track in [0x48u32, 0x58, 0x68, 0x78, 0x88, 0x98] {
                e.mem.set_u32(other + track, 0x9000 + track);
                e.mem.set_u32(this + track, 0x9000 + track);
            }
            e.mem.set_u32(other + 0x44, case.word(0));
            e.mem.set_u32(other + 0xb0, case.word(1) << 31);
            e.mem.set_u8(other + 0xa8, case.word(2) as u8);
            e.mem.set_u32(this + 0xa8, 0);
            e.mem.set_u32(other, VTABLE);
            give_casts(e, other, &[0x0118_3028], &[(0x0118_6168, other)]);
            e.register(0x0040_47f0, |_, _| Ret::default());
            let order = case.word(3);
            e.register_double(0x0040_8a80, move |_, _| ret(order));
            e.register(0x007d_9ec0, |_, _| Ret::default());
            e.register_double(0x0047_c070, |_, _| Ret::default());
            let answer = case.word(2);
            e.register_double(0x0047_c670, move |_, _| ret(answer));
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn media_track_differs() {
    Diff::new(entry!(0x0059_9a50, media::track_differs(Ptr, u32, u32, f32, f32) -> bool))
        .forms()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            let track = e.mem.alloc(0x10);
            e.mem.set_u32(track, 0x77);
            e.mem.set_f32(track + 8, 1.0);
            e.mem.set_f32(track + 0xc, 2.0);
            let order = case.word(1);
            e.register_double(0x0040_8a80, move |_, _| ret(order));
            e.register(0x007d_9ec0, |_, _| Ret::default());
            vec![track, 0x1234, 0, 1.0f32.to_bits(), 2.0f32.to_bits()]
        })
        .run()
        .assert_same();
}

#[test]
fn media_media_set_resets() {
    Diff::new(entry!(0x0059_9b30, media::media_set_reset_all(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.register(0x0040_37f0, |_, _| Ret::default());
            let m = media_set_object(e);
            for offset in [0xacu32, 0xb0, 0xb4, 0xb8, 0xbc, 0xc0] {
                e.mem.set_u32(m + offset, 0xffff_ffff);
            }
            vec![m]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x0059_9bd0, media::media_set_reset_tracks(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            media_globals(e);
            e.register(0x0040_37f0, |_, _| Ret::default());
            let m = media_set_object(e);
            vec![m]
        })
        .run()
        .assert_same();
}

#[test]
fn media_ammo_effect_construct() {
    Diff::new(entry!(0x0059_9c40, media::ammo_effect_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.register(0x0040_2d00, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            vec![e.mem.alloc(0x30)]
        })
        .run()
        .assert_same();
}

#[test]
fn media_ammo_effect_destructors() {
    Diff::new(entry!(0x0059_9d00, media::ammo_effect_destruct(Ptr)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x0059_1300, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x0059_9cd0,
        media::ammo_effect_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0059_1300, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn media_ammo_effect_load() {
    use std::cell::RefCell;
    use std::rc::Rc;
    for (form_type, swap, chunks) in [(0x72u32, 1u32, true), (0x72, 0, true), (0x71, 0, false)] {
        Diff::new(entry!(0x0059_9d70, media::ammo_effect_load(Ptr, Ptr) -> bool))
            .ignore_calls(&[0x0040_1660, 0x0040_1680])
            .goes_by_address(&[0x0048_5110, 0x0048_4ab0, 0x0048_61f0])
            .local_at(0x0047_2890, 1, 0x10)
            .inputs(&[Input::Of(&[0])])
            .setup(move |e, _| {
                world(e);
                let queue = Rc::new(RefCell::new((
                    if chunks {
                        vec![0x4449_4445u32, 0x444e_424f, 0x4c4c_5546, 0x4154_4144]
                    } else {
                        vec![]
                    },
                    0usize,
                )));
                e.register_double(0x0047_2660, move |_, _| ret(form_type));
                let q = queue.clone();
                e.register_double(0x0047_26b0, move |_, _| {
                    let q = q.borrow();
                    ret(q.0.get(q.1).copied().unwrap_or(0))
                });
                let q1 = queue.clone();
                e.register_double(0x0047_26f0, move |_, _| {
                    let mut q = q1.borrow_mut();
                    q.1 += 1;
                    ret(u32::from(q.1 < q.0.len()))
                });
                e.register(0x0040_1660, |_, _| ret(8));
                e.register_double(0x0040_1680, move |_, _| ret(swap));
                e.register(0x0047_2890, |_, _| Ret::default());
                e.register(0x0048_7050, |_, _| Ret::default());
                e.register(0x005a_6b10, |_, _| Ret::default());
                let this = e.mem.alloc(0x30);
                e.mem.set_u32(this, VTABLE);
                e.mem.set_u32(VTABLE + 0xe0, 0x0000_10e0);
                e.register(0x0000_10e0, |_, _| Ret::default());
                let file = file(e, false);
                e.mem.set_u32(file + 0x25c, 8);
                e.mem.set_u8(file + 0x299, swap as u8);
                vec![this, file]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn media_ammo_effect_save() {
    Diff::new(entry!(0x0059_9ef0, media::ammo_effect_save(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            let this = form(e, 0x20, 0, 1);
            e.mem.set_u32(this + 0x24, case.word(0));
            e.mem.set_u8(0x011c_54ba, case.word(1) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn media_ammo_effect_copy_and_compare() {
    for (_order, components, _differs) in [(0u32, 0u32, false), (1, 0, true), (0, 1, true)] {
        Diff::new(entry!(0x0059_9f60, media::ammo_effect_copy(Ptr, u32)))
            .forms()
            .inputs(&[Input::Of(&[0, 1])])
            .ignore_calls(&[0x0047_c050])
            .setup(|e, case| {
                world(e);
                let this = form(e, 0x20, 0, 1);
                let source = form(e, 0x20, 0, 2);
                give_casts(
                    e,
                    source,
                    &[0x0118_3028],
                    &[(0x0118_6474, if case.word(0) != 0 { 0 } else { source })],
                );
                e.register_double(0x0047_c070, |_, _| Ret::default());
                e.register_double(0x0047_c600, |_, _| Ret::default());
                vec![this, source]
            })
            .run()
            .assert_same();
        Diff::new(entry!(0x0059_9fc0, media::ammo_effect_compare(Ptr, u32) -> bool))
            .forms()
            .inputs(&[Input::Of(&[0, 1]), Input::Flag])
            .ignore_calls(&[0x0047_c050])
            .setup(move |e, case| {
                world(e);
                let this = form(e, 0x20, 0, 1);
                let source = form(e, 0x20, 0, 2);
                if case.word(1) != 0 {
                    e.mem.set_u32(source + 0x24, 1);
                }
                give_casts(
                    e,
                    source,
                    &[0x0118_3028],
                    &[(0x0118_6474, if case.word(0) != 0 { 0 } else { source })],
                );
                e.register_double(0x0047_c070, |_, _| Ret::default());
                e.register_double(0x0047_c670, move |_, _| ret(components));
                vec![this, source]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn media_ammo_effects_apply() {
    Diff::new(entry!(0x0059_a030, media::ammo_effects_apply(u32, u32, f32) -> f32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .goes_by_address(&[0x0040_1000])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag, Input::F32])
        .setup(|e, case| {
            world(e);
            let kind = case.word(0);
            let failed = case.word(2) != 0;
            e.register_double(0x0040_1000, move |_, _| {
                ret(if failed { 0 } else { 0x5000 })
            });
            // The copy list: node i is at copy_nodes + 4i, its item there and its next word
            // the next item, as 0096a2d0 and the two inserts leave it.
            let copy_nodes = e.mem.alloc(0x40);
            e.register_double(0x0096_a2d0, move |_, _| ret(copy_nodes));
            let add = move |e: &mut Engine, a: &[u32]| {
                if a[0] == 0 {
                    return Ret::default();
                }
                let mut at = a[0];
                while e.mem.u32(at + 4) != 0 {
                    at += 4;
                }
                e.mem.set_u32(at, e.mem.u32(a[1]));
                Ret::default()
            };
            e.register_double(0x005a_e3d0, add);
            e.register_double(0x0090_5820, add);
            // The effects: a TESAmmoEffect's data at +0x24 (type), +0x28 (operation) and
            // +0x2C (amount). Five match `kind` with operations 0..3, one has another type.
            let list = if case.word(1) != 0 {
                0
            } else {
                let mut next = 0;
                for i in 0..6u32 {
                    let effect = e.mem.alloc(0x30);
                    let effect_kind = if i == 5 { (kind + 1) % 3 } else { kind };
                    e.mem.set_u32(effect + 0x24, effect_kind);
                    e.mem.set_u32(effect + 0x28, i % 4);
                    e.mem.set_f32(effect + 0x2c, 1.0 + i as f32);
                    let node = e.mem.alloc(8);
                    e.mem.set_u32(node, effect);
                    e.mem.set_u32(node + 4, next);
                    next = node;
                }
                next
            };
            e.register_double(0x0075_9450, |e, a| Ret {
                st0: f64::from(e.mem.f32(a[0] + 0x2c)),
                ..Ret::default()
            });
            e.register(0x0059_bb30, |e, a| ret(e.mem.u32(a[0] + 0x24)));
            e.register(0x0047_02f0, |_, _| Ret::default());
            vec![kind, list, case.f32(3).to_bits()]
        })
        .run()
        .assert_same();
}

// The load screen type and the recipe classes (`load_screen`, from `run_005a7110` and `run_005a7400`).

#[test]
fn ls_list_empty_and_object_word() {
    Diff::new(entry!(0x005a_7110, load_screen::list_empty(Ptr) -> u32))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x40);
            e.mem.set_u32(o + 0x2c, case.word(0));
            e.mem.set_u32(o + 0x30, case.word(0));
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_7130, load_screen::object_word(Ptr) -> u32))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x40);
            if case.word(0) != 0 {
                let member = e.mem.alloc(0x20);
                e.mem.set_u32(member + 0x18, 0x1234);
                e.mem.set_u32(o + 0x34, member);
            }
            vec![o]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_block_defaults_and_data() {
    Diff::new(entry!(0x005a_7220, load_screen::block_defaults(Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.map(0x0102_3000, 0x1000);
            e.mem.set_u32(0x0102_3cd8, 0x7f80_0001);
            let o = e.mem.alloc(0x28);
            for i in 0..10 {
                e.mem.set_u32(o + 4 * i, 0xffff_ffff);
            }
            vec![o]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_71d0, load_screen::data_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .translation_calls_plainly(&[0x005a_7220])
        .setup(|e, _| {
            e.map(0x0102_3000, 0x1000);
            e.mem.set_u32(0x0102_3cd8, 0x7f80_0001);
            vec![e.mem.alloc(0x58)]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_load_screen_construct_and_destruct() {
    Diff::new(entry!(0x005a_7160, load_screen::load_screen_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .translation_calls_plainly(&[0x005a_7220])
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.mem.set_u32(FORM_COUNT, 5);
            e.map(0x0102_3000, 0x1000);
            e.mem.set_u32(0x0102_3cd8, 0x7f80_0001);
            e.register(0x004f_15a0, |_, _| Ret::default());
            vec![e.mem.alloc(0x70)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_72d0, load_screen::load_screen_destruct(Ptr)))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| vec![dying_form(e, 0, 1, false)])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005a_72a0,
        load_screen::load_screen_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ls_swap_and_save() {
    Diff::new(entry!(0x005a_7400, load_screen::swap_load_screen_data(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0040_1080, |e, a| {
                let word = e.mem.u32(a[0]);
                e.mem.set_u32(a[0], word.swap_bytes());
                Ret::default()
            });
            let data = e.mem.alloc(0x58);
            for i in 0..0x58 / 4 {
                e.mem.set_u32(data + 4 * i, 0x0102_0304 + i);
            }
            vec![data]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_7630, load_screen::load_screen_save(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0, 1])])
        .translation_calls_plainly(&[0x005a_7400])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            registries(e, true, 1, true, false, 0);
            e.mem.set_u8(0x011c_54ba, case.word(0) as u8);
            vec![form(e, 0x20, 0, 1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_copy_and_compare() {
    Diff::new(entry!(0x005a_7690, load_screen::load_screen_copy(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Flag])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let source = form(e, 0x20, 0, 2);
            give_casts(
                e,
                source,
                &[0x0118_3028],
                &[(0x0118_6110, if case.word(0) != 0 { 0 } else { source })],
            );
            e.register(0x0040_1460, |_, _| Ret::default());
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c600, |_, _| Ret::default());
            vec![this, source]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_76f0, load_screen::load_screen_compare(Ptr, u32) -> bool))
        .family(&FORMS)
        .ignore_calls(&[0x0047_c050])
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let source = form(e, 0x20, 0, 2);
            give_casts(
                e,
                source,
                &[0x0118_3028],
                &[(0x0118_6110, if case.word(0) != 0 { 0 } else { source })],
            );
            e.register(0x0050_0940, |_, a| ret(a[0] + 0x18));
            // The data compare either differs (word 1) or agrees; the components compare
            // either differs (word 2) or agrees.
            let data = case.word(1);
            let components = case.word(2);
            e.register_double(0x00ec_4835, move |_, _| ret(data));
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c670, move |_, _| ret(components));
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_one_term_sum() {
    Diff::new(entry!(0x005a_7770, load_screen::one_term_sum(Ptr, u32) -> u16))
        .forms()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            world(e);
            vec![form(e, 0x20, 0, 0x14), case.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_category_construct_destruct() {
    Diff::new(entry!(0x005a_77b0, load_screen::category_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.mem.set_u32(FORM_COUNT, 5);
            e.register(0x0040_2d00, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            vec![e.mem.alloc(0x28)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_7840, load_screen::clear_flag_bits(Ptr, u8)))
        .forms()
        .inputs(&[Input::Of(&[0]), Input::Of(&[0, 1, 0x105, 0xffff_ffff])])
        .setup(|e, case| {
            let o = e.mem.alloc(0x28);
            e.mem.set_u8(o + 0x24, 0xff);
            vec![o, case.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_78a0, load_screen::category_destruct(Ptr)))
        .ignore_calls(&[0x0040_77c0])
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x0059_1300, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005a_7870,
        load_screen::category_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .ignore_calls(&[0x0040_77c0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x0059_1300, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ls_recipe_construct_destruct() {
    Diff::new(entry!(0x005a_7c50, load_screen::recipe_construct(Ptr) -> Ptr))
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            world(e);
            e.mem.set_u8(0x011c_54b8, 1);
            e.mem.set_u32(FORM_COUNT, 5);
            e.register(0x0040_2d00, |_, _| Ret::default());
            e.register(0x004f_15a0, |_, _| Ret::default());
            e.register(0x0096_a2d0, |_, _| Ret::default());
            vec![e.mem.alloc(0x5c)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_7d40, load_screen::recipe_destruct(Ptr)))
        .ignore_calls(&[0x0068_15c0, 0x0082_56d0])
        .forms()
        .goes_by_address(NATIVES_BY_ADDRESS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let f = dying_form(e, 0, 1, false);
            e.register(0x005a_80a0, |_, _| Ret::default());
            e.register(0x0046_ffb0, |_, _| Ret::default());
            // `006808b0` is this family's (`conditions::destruct`): it runs.
            e.register(0x0059_1300, |_, _| Ret::default());
            vec![f]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x005a_7d10,
        load_screen::recipe_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .forms()
    .goes_by_address(NATIVES_BY_ADDRESS)
    .ignore_calls(&[0x0068_15c0, 0x0082_56d0])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let f = dying_form(e, 0, 1, false);
        e.register(0x005a_80a0, |_, _| Ret::default());
        e.register(0x0046_ffb0, |_, _| Ret::default());
        e.register(0x0059_1300, |_, _| Ret::default());
        e.register(0x0040_1030, |_, _| Ret::default());
        vec![f, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn ls_category_save() {
    Diff::new(entry!(0x005a_7a90, load_screen::category_save(Ptr)))
        .forms()
        .inputs(&[Input::Of(&[0, 1]), Input::Flag])
        .setup(|e, case| {
            world(e);
            record_buffer(e);
            let this = form(e, 0x20, 0, 1);
            e.mem.set_u8(this + 0x24, case.word(0) as u8);
            e.mem.set_u8(0x011c_54ba, case.word(1) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_category_load_save_copy_compare() {
    use std::cell::RefCell;
    use std::rc::Rc;
    Diff::new(entry!(0x005a_7910, load_screen::category_load(Ptr, Ptr) -> bool))
        .forms()
        .ignore_calls(&[0x0040_1660, 0x0040_1680])
        .goes_by_address(&[0x0048_5110, 0x0048_4ab0, 0x0048_61f0])
        .local_at(0x0047_2890, 1, 0x10)
        .inputs(&[Input::Of(&[0x6b, 0x6a])])
        .setup(|e, case| {
            world(e);
            let chunks = Rc::new(RefCell::new((
                vec![0x4449_4445u32, 0x444e_424f, 0x4c4c_5546, 0x4154_4144],
                0usize,
            )));
            let form_type = case.word(0);
            e.register_double(0x0047_2660, move |_, _| ret(form_type));
            let c = chunks.clone();
            e.register_double(0x0047_26b0, move |_, _| {
                let c = c.borrow();
                ret(c.0.get(c.1).copied().unwrap_or(0))
            });
            let c1 = chunks.clone();
            e.register_double(0x0047_26f0, move |_, _| {
                let mut c = c1.borrow_mut();
                c.1 += 1;
                ret(u32::from(c.1 < c.0.len()))
            });
            e.register(0x0047_2890, |_, _| Ret::default());
            e.register(0x0048_7050, |_, _| Ret::default());
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this, VTABLE);
            e.mem.set_u32(VTABLE + 0xe0, 0x0000_10e0);
            e.register(0x0000_10e0, |_, _| Ret::default());
            let file = file(e, false);
            e.mem.set_u32(file + 0x25c, 8);
            // The DATA byte is swapped: the file says so, and 00401680 (the translation's
            // one-line check) says the same.
            e.mem.set_u8(file + 0x299, 1);
            e.register(0x0040_1680, |_, _| ret(1));
            e.register(0x0048_3710, |_, _| Ret::default());
            vec![this, file]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005a_7b00, load_screen::category_copy(Ptr, u32)))
        .family(&FORMS)
        .inputs(&[Input::Flag])
        .ignore_calls(&[0x0047_c050])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let source = form(e, 0x20, 0, 2);
            give_casts(
                e,
                source,
                &[0x0118_3028],
                &[(0x0118_6490, if case.word(0) != 0 { 0 } else { source })],
            );
            e.register(0x0040_1460, |_, _| Ret::default());
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c600, |_, _| Ret::default());
            vec![this, source]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x005a_7b60, load_screen::category_compare(Ptr, u32) -> bool))
        .family(&FORMS)
        .ignore_calls(&[0x0047_c050])
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            world(e);
            let this = form(e, 0x20, 0, 1);
            let source = form(e, 0x20, 0, 2);
            give_casts(
                e,
                source,
                &[0x0118_3028],
                &[(0x0118_6490, if case.word(0) != 0 { 0 } else { source })],
            );
            e.register(0x0043_0830, |_, a| ret(a[0] + 0x24));
            e.register_double(0x00ec_4835, |_, _| ret(0));
            e.register_double(0x0047_c070, |_, _| Ret::default());
            e.register_double(0x0047_c670, |_, _| ret(0));
            vec![this, source]
        })
        .run()
        .assert_same();
}

#[test]
fn ls_entry_and_words() {
    Diff::new(entry!(0x005a_7be0, load_screen::recipe_entry_construct(Ptr) -> Ptr))
        .family(&FORMS)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            e.register(0x0053_7e90, |_, _| Ret::default());
            vec![e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x005a_7c00, load_screen::words_differ(Ptr, u32) -> bool))
        .family(&FORMS)
        .family(&leaf::LEAVES)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = e.mem.alloc(8);
            let other = e.mem.alloc(8);
            e.mem.set_u32(this, 5);
            e.mem.set_u32(this + 4, 6);
            e.mem.set_u32(other, if case.word(0) != 0 { 5 } else { 7 });
            e.mem.set_u32(other + 4, 6);
            vec![this, other]
        })
        .run()
        .assert_same();
}

#[test]
fn globals_load_jip_g52_seam() {
    use engine_core::extend::{jip_patches, Owner, SiteSlot};
    Diff::new(entry!(0x005a_64b0, globals::load(Ptr, Ptr) -> bool))
        .goes_by_address(&[0x0048_5110])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, case| {
            world(e);
            e.register_double(0x0047_2660, |_, _| ret(6));
            e.register_double(0x0047_26b0, |_, _| ret(0));
            e.register_double(0x0047_26f0, |_, _| ret(0));
            if case.word(0) != 0 {
                e.set_jip_patches(jip_patches::FIXES);
            }
            e.on_site(SiteSlot::new(Owner::Jip, 0x005a_64d7), |e, a| {
                (e.mem.u8(a[0] + 8) & 0x40 != 0).then_some(1)
            });
            let form_flag = case.word(1) != 0;
            let f = form(e, 0x20, if form_flag { 0x40 } else { 0 }, 1);
            vec![f, file(e, false)]
        })
        .run()
        .assert_same();
}
