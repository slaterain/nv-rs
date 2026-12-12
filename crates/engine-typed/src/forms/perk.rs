//! `BGSPerk`'s unit (`005e9530` to `005ebac0`) but `005e9560`/`005e9590`, `BGSPerkEntry`'s scalar
//! deleting destructor and destructor (translated in `run_005e9560.rs`), and `005e9830`, the quest
//! entry's scalar deleting destructor (translated in `spellitem.rs`): the perk entries' classes
//! (`BGSPerkEntry` and the quest, ability and entry point entries: their maker, constructors,
//! destructors, `Copy`, `Compare`, `Duplicate`, save, `Load`, `InitItem`, `ApplyPerkEntry` and
//! `RemovePerkEntry`, the entry point entry's `CheckConditionFilters`, `ClearData` and its
//! conditions' deleting destructor), and the perk itself: its constructor, destructors and
//! defaults, `InitItem`, `Load`, save, copy and compare, the entry list (add, the two orders, the
//! entry of a rank), the entries applied and removed by rank, `IsPerkAttainable` and
//! `BuildDescriptionString`, with the condition item's function index and the player's teammate
//! list it reads.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`, the folded bodies the unit borrows from other classes
//! too: `00413f40` (+8: a condition item's data), `004f1540` (the byte at +4: an entry's rank),
//! `00483710` (the empty body the saves call as their block swap) and the leaves. The one-line
//! bodies `TESForm`'s functions do in place are done in place here too: the file's chunk size and
//! byte-swap byte (`00401660`, `00401680`), the record writer's big-endian byte (`00401500`), and
//! the list's node word and empty test (`006815c0`, `008256d0`).
//! Called by address: what has no native body and the overridable addresses (`005b5e40`,
//! `00474cb0`, `004f15a0`). Virtual calls stay virtual. The seam JIP LN NVSE's G12 fix holds in
//! [`apply_ranks`] (`0x5EB79B`) keeps its `e.site`.
//!
//! **Which thread.** The loaders' threads (`Load`, `InitItem`) and main (the rest). Floats: a
//! condition's comparison value becomes an integer through the C runtime's `_ftol2`
//! (`00ec62c0`), as the exe calls it; `IsPerkAttainable` compares the `double` its condition
//! function writes with 1.0 as the exe's `FLD1`/`FCOMP` does (exactly, false on a NaN).

use super::{conditions, entry_point_function, tesform, FAMILY};
use crate::{ai, crt, dispatch, draw_f, extra_data, game_update, scene};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

// ---- the entries ----
/// The vtables (by RTTI): `BGSPerkEntry`, `BGSQuestPerkEntry`, `BGSAbilityPerkEntry`,
/// `BGSEntryPointPerkEntry`.
const PERK_ENTRY_VTABLE: u32 = 0x0104_6b48;
const QUEST_ENTRY_VTABLE: u32 = 0x0104_6b84;
const ABILITY_ENTRY_VTABLE: u32 = 0x0104_6c44;
const ENTRY_POINT_ENTRY_VTABLE: u32 = 0x0104_6d0c;
/// The sizes the maker and the duplicates allocate.
const QUEST_ENTRY_SIZE: u32 = 0x10;
const ABILITY_ENTRY_SIZE: u32 = 0xc;
const ENTRY_POINT_ENTRY_SIZE: u32 = 0x14;
/// An entry's rank (+4) and priority (+5); the quest or ability (+8) and the quest's stage (+0xc);
/// the entry point entry's three `DATA` bytes (+8: the entry point, +9: the function, +0xa: the
/// condition count), its function data (+0xc) and its conditions (+0x10, 8 bytes each).
const RANK: u32 = 4;
const PRIORITY: u32 = 5;
const FORM: u32 = 8;
const STAGE: u32 = 0xc;
const ENTRY_POINT: u32 = 8;
const FUNCTION: u32 = 9;
const CONDITION_COUNT: u32 = 0xa;
const FUNCTION_DATA: u32 = 0xc;
const CONDITIONS: u32 = 0x10;
const CONDITION_SIZE: u32 = 8;
/// The entries' slots: the copy (+0x20) a duplicate is handed; a function data's scalar deleting
/// destructor (+0), clone (+8), compare (+0xc), save (+0x10), `Load` (+0x14) and `InitItem`
/// (+0x18).
const SLOT_ENTRY_COPY: u32 = 0x20;
const SLOT_DATA_DELETE: u32 = 0;
const SLOT_DATA_CLONE: u32 = 8;
const SLOT_DATA_COMPARE: u32 = 0xc;
const SLOT_DATA_SAVE: u32 = 0x10;
const SLOT_DATA_LOAD: u32 = 0x14;
const SLOT_DATA_INIT_ITEM: u32 = 0x18;
/// `BGSPerkEntry`'s destructor body (no native body).
const PERK_ENTRY_DESTRUCT: u32 = 0x005e_9590;
/// `TESQuest::SetStageDone` (`thiscall`, `RET 4`: the stage) and the quest entry's 8-byte `DATA`
/// swap (`ECX`).
const SET_STAGE_DONE: u32 = 0x0060_d510;
const SWAP_QUEST_DATA: u32 = 0x0050_3210;
/// An actor's slots: add (+0x3e0) and remove (+0x3e4) an ability, and apply (+0x4a4) and remove
/// (+0x4a8) an entry point entry.
const SLOT_ADD_ABILITY: u32 = 0x3e0;
const SLOT_REMOVE_ABILITY: u32 = 0x3e4;
const SLOT_APPLY_ENTRY_POINT: u32 = 0x4a4;
const SLOT_REMOVE_ENTRY_POINT: u32 = 0x4a8;
/// A form's slots: its editor id (+0x130); whether it is a base form (+0xe4) or a reference
/// (+0xf0).
const SLOT_EDITOR_ID: u32 = 0x130;
const SLOT_IS_BASE_FORM: u32 = 0xe4;
const SLOT_IS_REFERENCE: u32 = 0xf0;
/// The stack reference `CheckConditionFilters` builds: its constructor, `SetObjectReference` and
/// destructor.
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const REFERENCE_DESTRUCT: u32 = 0x0055_a430;
/// The condition's calls: `IsTrue` (`ECX` = the condition: the subject, 0, the out byte, 0),
/// `InitItem`, `Load`, `Save`, the copy (`RET 8`: the source, 0), the compare, the condition item
/// getter (`RET 4`: the index).
const CONDITION_IS_TRUE: u32 = 0x0068_0c60;
const CONDITION_INIT_ITEM: u32 = 0x0068_0a20;
const CONDITION_LOAD: u32 = 0x0068_0960;
const CONDITION_SAVE: u32 = 0x0068_0910;
const CONDITIONS_COPY: u32 = 0x0068_0a70;
const CONDITIONS_DIFFER: u32 = 0x0068_0b70;
const GET_CONDITION_ITEM: u32 = 0x0068_0f70;
/// The condition's constructor and destructor, as the vector iterators are handed them.
const CONDITION_CONSTRUCT: u32 = 0x0068_0890;
const CONDITION_DESTRUCT: u32 = 0x0068_08b0;
/// `` `eh vector constructor iterator' `` (`stdcall`: the array, the element size, the count, the
/// constructor, the destructor).
const VECTOR_CONSTRUCTOR: u32 = 0x00ec_782f;

// ---- the perk ----
/// The perk's vtables: its own (+0), the full name's (+0x18), the description's (+0x24) and the
/// icon's (+0x2c).
const PERK_VTABLE: u32 = 0x0104_6ec4;
const FULL_NAME_VTABLE: u32 = 0x0104_6eac;
const DESCRIPTION_VTABLE: u32 = 0x0104_6e94;
const ICON_VTABLE: u32 = 0x0104_6e74;
/// The perk's components: the full name (+0x18), the description (+0x24), the icon (+0x2c); its
/// five `DATA` bytes (+0x38: trait, +0x39: the rank count, +0x3a: the level, +0x3b: playable,
/// +0x3c: hidden); its conditions (+0x40) and its entry list (+0x48).
const FULL_NAME: u32 = 0x18;
const DESCRIPTION: u32 = 0x24;
const ICON: u32 = 0x2c;
const DATA: u32 = 0x38;
const DATA_SIZE: u32 = 5;
const RANKS: u32 = 0x39;
const LEVEL: u32 = 0x3a;
const PLAYABLE: u32 = 0x3b;
const HIDDEN: u32 = 0x3c;
const PERK_CONDITIONS: u32 = 0x40;
const ENTRIES: u32 = 0x48;
/// The perk's form type.
const PERK_FORM_TYPE: u32 = 0x56;
/// The components' constructors and destructors (`ECX`): the full name, the description, the
/// icon; the empty list's constructor; the form type's setter (JIP LN may replace it).
const FULL_NAME_CONSTRUCT: u32 = 0x0040_2d00;
const DESCRIPTION_CONSTRUCT: u32 = 0x0048_2c50;
const ICON_CONSTRUCT: u32 = 0x0040_2c20;
const SET_FORM_TYPE: u32 = 0x004f_15a0;
const ICON_DESTRUCT: u32 = 0x0040_2c40;
const FULL_NAME_DESTRUCT: u32 = 0x0059_1300;
/// Form flag 8's test (`ECX`).
const FLAG_8_TEST: u32 = 0x0040_13e0;
/// The components' `Load`s (cdecl: the component, null for a null perk, then the file) and
/// `Save`s (`ECX`; the icon's `RET 4`: the tag).
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const DESCRIPTION_LOAD: u32 = 0x0048_2d50;
const ICON_LOAD: u32 = 0x0048_e3d0;
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const DESCRIPTION_SAVE: u32 = 0x0048_2cb0;
const ICON_SAVE: u32 = 0x0048_e370;
/// The perk's slots: the editor id's setter (+0x134), `OBND`'s load (+0xe0), the clear before a
/// copy (+0x18); an entry's delete (+0xc), `InitItem` (+0x18), duplicate (+0x1c), compare (+0x24),
/// save (+0x28), `Load` (+0x2c), remove (+0x30), apply (+0x34) and kind (+0x10); the description's
/// text (+0x10: 0 and the tag).
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_CLEAR: u32 = 0x18;
const SLOT_ENTRY_DELETE: u32 = 0xc;
const SLOT_ENTRY_INIT_ITEM: u32 = 0x18;
const SLOT_ENTRY_DUPLICATE: u32 = 0x1c;
const SLOT_ENTRY_COMPARE: u32 = 0x24;
const SLOT_ENTRY_SAVE: u32 = 0x28;
const SLOT_ENTRY_LOAD: u32 = 0x2c;
const SLOT_ENTRY_REMOVE: u32 = 0x30;
const SLOT_ENTRY_APPLY: u32 = 0x34;
const SLOT_ENTRY_KIND: u32 = 0x10;
const SLOT_DESCRIPTION_TEXT: u32 = 0x10;
/// The entry list's calls (`ECX` = the list): whether it holds the item a pointer points at, the
/// sorted insert (the item, the order function), the append of the item a pointer points at and
/// the item count.
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_INSERT_SORTED: u32 = 0x007a_7eb0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_COUNT: u32 = 0x005a_e380;
/// An entry's priority byte (+5; no native body).
const ENTRY_PRIORITY: u32 = 0x004f_6de0;
/// The player, the count `apply_ranks` and `apply_entries` need positive (`ECX` = the player) and
/// the condition item's test against the player (`ECX` = the item: the player, 0, the out byte).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_COUNT: u32 = 0x005a_4910;
const CONDITION_ITEM_TEST: u32 = 0x0068_1600;
/// The player's teammates (+0x5fc).
const TEAMMATES: u32 = 0x5fc;
/// An entry's kind that goes to the player, not the teammate.
const PLAYER_KIND: u32 = 2;
/// The seam at JIP LN NVSE's G12 fix in `apply_ranks`.
const PLAYER_ENTRY_SEAM: u32 = 0x005e_b79b;
/// The condition functions the unit looks for: `GetIsSex`, `GetPermanentActorValue` and the
/// location test.
const FUNCTION_IS_SEX: u32 = 0x46;
const FUNCTION_ACTOR_VALUE: u32 = 0x1ef;
const FUNCTION_LOCATION: u32 = 0x1c1;
/// `Script::GetIsSexConditionFunction` (cdecl: the actor, the parameter, 0, the `double` result).
const IS_SEX_FUNCTION: u32 = 0x0059_f3c0;

// ---- the description ----
/// The format and append calls (cdecl: the buffer, its size, the format or text, ...) and the
/// text of a string (`ECX`).
const FORMAT: u32 = 0x0040_6d00;
const APPEND: u32 = 0x0040_6d50;
const STRING_TEXT: u32 = 0x0040_8da0;
/// The work buffer's size.
const WORK_SIZE: u32 = 0x80;
/// The stack block the work buffer starts: the exe's 0x84-byte frame and the 0x60 bytes the
/// translation keeps past it, so the buffer sits where the translation's does.
const WORK_FRAME: u32 = 0x84 + 0x60;
/// The settings: the perk's label, the ranks' label, the "or" joiner, the level's label.
const PERK_LABEL: u32 = 0x011d_4678;
const RANKS_LABEL: u32 = 0x011d_3b2c;
const OR_LABEL: u32 = 0x011d_324c;
const LEVEL_LABEL: u32 = 0x011d_40e4;
/// The texts: `"%s: %s %d"`, `"%s: "`, `", "`, `"%s %s%d %s "`, `"%s %s%d, "`, `"%s %s%d"`,
/// `"%s %d"`, `"%s"`, `"--"`, `"\n\n"`, `"%s: %d\n\n"`, and the two comparisons (`" "` and `" < "`).
const HEADING_RANKS: u32 = 0x0104_7040;
const HEADING: u32 = 0x0104_7038;
const SEPARATOR: u32 = 0x0101_2630;
const VALUE_JOINED: u32 = 0x0104_7028;
const VALUE_FOLLOWED: u32 = 0x0104_701c;
const VALUE_LAST: u32 = 0x0104_7014;
const LOCATION_NUMBERED: u32 = 0x0104_700c;
const LOCATION: u32 = 0x0101_9f08;
const NOTHING_LISTED: u32 = 0x0104_7008;
const PARAGRAPH: u32 = 0x0101_2648;
const LEVEL_LINE: u32 = 0x0104_6ffc;
const COMPARISON: u32 = 0x0102_0770;
const COMPARISON_LESS: u32 = 0x0104_7034;
/// The condition item's comparison operator (`005ec060`), its "or" flag (`005ec040`), its
/// comparison value (`00681490`, in `ST0`) and the actor value's abbreviation (`0066eb00`, cdecl).
const CONDITION_OPERATOR: u32 = 0x005e_c060;
const CONDITION_OR: u32 = 0x005e_c040;
const CONDITION_VALUE: u32 = 0x0068_1490;
const ACTOR_VALUE_ABBREVIATION: u32 = 0x0066_eb00;
/// The actor value the description leaves out.
const SKIPPED_ACTOR_VALUE: u32 = 0x17;
/// A location's name (+0x18).
const LOCATION_NAME: u32 = 0x18;

// ---- the saves and loads ----
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_PRKF: u32 = 0x464b_5250;
const CHUNK_PRKE: u32 = 0x454b_5250;
const CHUNK_PRKC: u32 = 0x434b_5250;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_EPFT: u32 = 0x5446_5045;
const CHUNK_EPFD: u32 = 0x4446_5045;
const CHUNK_EPF2: u32 = 0x3246_5045;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_SCTX: u32 = 0x5854_4353;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_DESC: u32 = 0x4353_4544;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_ICON: u32 = 0x4e4f_4349;
/// Whether the record writer swaps what it saves (`00401500`'s byte, done in place).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The file: the record's type, the chunk's tag, the next chunk, chunk data of at most a size (0:
/// the whole chunk). Done in place: the chunk's size (`00401660`, +0x25c) and whether its data
/// needs swapping (`00401680`, the byte at +0x299).
const GET_RECORD_TYPE: u32 = 0x0047_2660;
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
/// The word swap (cdecl: the word's address, a byte the body never reads).
const SWAP_WORD: u32 = 0x0040_1080;
/// The editor id reads at most this many bytes.
const EDITOR_ID_MAX: u32 = 0x200;

// ---- `InitItem` ----
/// The logger (cdecl: the format and its words; YUP and xNVSE may replace it).
const LOG_WARNING: u32 = 0x005b_5e40;
/// Whether the owner has an editor id (JohnnyGuitar NVSE may replace it).
const HAS_EDITOR_ID: u32 = 0x0047_4cb0;
/// The RTTI type descriptors: `TESForm`, `TESQuest`, `SpellItem`, `BGSPerkEntry` and the three
/// entries, `BGSPerk`.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_QUEST: u32 = 0x0118_6500;
const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
const TYPE_PERK_ENTRY: u32 = 0x0119_7530;
const TYPE_QUEST_ENTRY: u32 = 0x0119_754c;
const TYPE_ABILITY_ENTRY: u32 = 0x0119_756c;
const TYPE_ENTRY_POINT_ENTRY: u32 = 0x0119_7590;
const TYPE_PERK: u32 = 0x0118_61dc;
/// `"MASTERFILE: Unable to find quest (%08X) on owner object \"%s\"."`, the same with the owner's
/// id, and the ability's two.
const NO_QUEST_NAMED: u32 = 0x0104_6c00;
const NO_QUEST_ID: u32 = 0x0104_6bc0;
const NO_ABILITY_NAMED: u32 = 0x0104_6cc8;
const NO_ABILITY_ID: u32 = 0x0104_6c80;
/// `CheckConditionFilters`' two warnings (the filter count, a bad filter) and `Load`'s (function
/// data chunk without function data).
const FILTER_COUNT_WARNING: u32 = 0x0104_6da0;
const BAD_FILTER_WARNING: u32 = 0x0104_6d48;
const NO_FUNCTION_DATA_WARNING: u32 = 0x0104_6e18;

/// `operator new`.
fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// `operator delete`.
fn operator_delete(e: &mut Engine, block: u32) {
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(block))
    );
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0u32, source, target, 0u32)
    )
}

/// The chunk's size (`00401660`).
fn chunk_size(e: &Engine, file: u32) -> u32 {
    e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE_AT))
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &Engine, file: u32) -> bool {
    e.mem.u8(file.wrapping_add(FILE_SWAPPED_AT)) != 0
}

/// Whether the record writer swaps what it saves (`00401500`).
fn save_swaps(e: &Engine) -> bool {
    e.mem.u8(BIG_ENDIAN) != 0
}

/// The `__alloca_probe_16` buffer for `size` bytes: the size rounded up to 16.
fn alloca_size(size: u32) -> u32 {
    size.wrapping_add(15) & !15
}

/// A form's id (`0084e3a0`: +0xc).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A list node's item: the word at the node (`006815c0` answers the node itself, done in place).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// A list node's next node (`00726070`: +4).
fn next_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// An entry's rank (`004f1540`: the byte at +4).
fn entry_rank(e: &mut Engine, entry: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x004f_1540,
        dispatch::refs::extra_kind(e, Ptr::new(entry))
    ))
}

/// An entry's priority (`004f6de0`).
fn entry_priority(e: &mut Engine, entry: u32) -> u32 {
    u32::from(e.call(ENTRY_PRIORITY, &args![entry]).u8())
}

/// A condition item's data (`00413f40`: +8).
fn condition_data(e: &mut Engine, item: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, item)
    )
}

/// The `index`th condition item of the conditions at `conditions` (0 past the last).
fn condition_item(e: &mut Engine, conditions: u32, index: u32) -> u32 {
    e.call(GET_CONDITION_ITEM, &args![conditions, index]).u32()
}

/// The block swap the saves call (`00483710`, which does nothing on this platform).
fn swap_block(e: &mut Engine, data: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, data)
    );
}

/// `size` bytes at `data` saved as chunk `tag`, swapped before and after when the writer swaps.
fn save_swapped(e: &mut Engine, tag: u32, data: u32, size: u32) {
    if save_swaps(e) {
        swap_block(e, data);
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, tag, data, size)
    );
    if save_swaps(e) {
        swap_block(e, data);
    }
}

/// The address `owner`'s form id at `this + 8` names, as a `target` (the quest and ability
/// entries' `InitItem`): the id given the owner's file's compile index in a stack word, looked
/// up, cast from `TESForm` and stored; when that gives null, the warning with the id and the
/// owner's editor id when it has one, else its form id.
fn resolve_form(
    e: &mut Engine,
    this: u32,
    owner: u32,
    target: u32,
    named_warning: u32,
    id_warning: u32,
) {
    let at = this.wrapping_add(FORM);
    if e.mem.u32(at) == 0 {
        return;
    }
    let id = e.with_stack(4, |e, local| {
        let local = local.addr();
        let id = e.mem.u32(at);
        e.mem.set_u32(local, id);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner, -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, local, file)
        );
        e.mem.u32(local)
    });
    let found = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    let form = cast(e, found, TYPE_TES_FORM, target);
    e.mem.set_u32(at, form);
    if form != 0 {
        return;
    }
    if e.call(HAS_EDITOR_ID, &args![owner]).u32() != 0 {
        let editor_id = e.vcall(owner, SLOT_EDITOR_ID, &args![]).u32();
        e.call(LOG_WARNING, &args![named_warning, id, editor_id]);
    } else {
        let owner_id = form_id(e, owner);
        e.call(LOG_WARNING, &args![id_warning, id, owner_id]);
    }
}

// Typed from 005e9530
/// `BGSPerkEntry`'s constructor (`thiscall`): its vtable, the rank and priority 0. Answers `this`.
pub fn entry_construct(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, PERK_ENTRY_VTABLE);
    e.mem.set_u8(this.wrapping_add(RANK), 0);
    e.mem.set_u8(this.wrapping_add(PRIORITY), 0);
    this
}

// Typed from 005e95b0
/// `BGSPerkEntry::Copy` (Xbox PDB, `thiscall`, `RET 4`): `other`'s rank, then its priority.
pub fn entry_copy(e: &mut Engine, this: u32, other: u32) {
    let rank = e.mem.u8(other.wrapping_add(RANK));
    e.mem.set_u8(this.wrapping_add(RANK), rank);
    let priority = e.mem.u8(other.wrapping_add(PRIORITY));
    e.mem.set_u8(this.wrapping_add(PRIORITY), priority);
}

// Typed from 005e95e0
/// `BGSPerkEntry::Compare` (Xbox PDB, `thiscall`, `RET 4`): true (they differ) when the ranks or
/// the priorities differ.
pub fn entry_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    e.mem.u8(this.wrapping_add(RANK)) != e.mem.u8(other.wrapping_add(RANK))
        || e.mem.u8(this.wrapping_add(PRIORITY)) != e.mem.u8(other.wrapping_add(PRIORITY))
}

// Typed from 005e9620
/// An entry's `PRKE` header (`thiscall`, `RET 4`: the entry type's low byte): a 4-byte stack
/// buffer given the priority (+2), the rank (+1) and the type (+0), its first 3 bytes saved
/// swapped before and after when the writer swaps.
pub fn save_header(e: &mut Engine, this: u32, entry_type: u32) {
    e.with_stack(4, |e, header| {
        let header = header.addr();
        let priority = e.mem.u8(this.wrapping_add(PRIORITY));
        e.mem.set_u8(header.wrapping_add(2), priority);
        let rank = e.mem.u8(this.wrapping_add(RANK));
        e.mem.set_u8(header.wrapping_add(1), rank);
        e.mem.set_u8(header, crt::low_byte(entry_type));
        save_swapped(e, CHUNK_PRKE, header, 3);
    });
}

// Typed from 005e9690
/// An entry's end (`thiscall`, `this` unread): an empty `PRKF` chunk.
pub fn save_end(e: &mut Engine, _this: u32) {
    typed_call!(FAMILY, 0x0048_56d0, tesform::add_chunk(e, CHUNK_PRKF));
}

// Typed from 005e96b0
/// An entry's rank and priority from the `PRKE` header at `header` (`thiscall`, `RET 4`): its
/// bytes +1 and +2.
pub fn set_rank_and_priority(e: &mut Engine, this: u32, header: u32) {
    let rank = e.mem.u8(header.wrapping_add(1));
    e.mem.set_u8(this.wrapping_add(RANK), rank);
    let priority = e.mem.u8(header.wrapping_add(2));
    e.mem.set_u8(this.wrapping_add(PRIORITY), priority);
}

// Typed from 005e96e0
/// Makes the perk entry of an entry type (cdecl): 0 a quest entry, 1 an ability entry, 2 an entry
/// point entry; 0 for any other type or when the allocation fails.
pub fn create_entry(e: &mut Engine, entry_type: u32) -> u32 {
    let size = match entry_type {
        0 => QUEST_ENTRY_SIZE,
        1 => ABILITY_ENTRY_SIZE,
        2 => ENTRY_POINT_ENTRY_SIZE,
        _ => return 0,
    };
    let block = operator_new(e, size);
    if block == 0 {
        return 0;
    }
    match entry_type {
        0 => typed_call!(FAMILY, 0x005e_9800, quest_entry_construct(e, block)),
        1 => typed_call!(FAMILY, 0x005e_9bd0, ability_entry_construct(e, block)),
        _ => typed_call!(FAMILY, 0x005e_9f60, entry_point_entry_construct(e, block)),
    }
}

// Typed from 005e9800
/// `BGSQuestPerkEntry`'s constructor (`thiscall`): the base's, its vtable, no quest, stage 0.
/// Answers `this`.
pub fn quest_entry_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_9530, entry_construct(e, this));
    e.mem.set_u32(this, QUEST_ENTRY_VTABLE);
    e.mem.set_u32(this.wrapping_add(FORM), 0);
    e.mem.set_u8(this.wrapping_add(STAGE), 0);
    this
}

// Typed from 005e9860
/// The quest entry's destructor body (`thiscall`): only `BGSPerkEntry`'s (`005e9590`).
pub fn quest_entry_destruct(e: &mut Engine, this: u32) {
    e.call(PERK_ENTRY_DESTRUCT, &args![this]);
}

// Typed from 005e9880
/// `BGSQuestPerkEntry::InitItem` (Xbox PDB, `thiscall`, `RET 4`: the owner): the quest id at +8
/// resolved against the owner as a `TESQuest`, with a warning when it is not found.
pub fn quest_entry_init_item(e: &mut Engine, this: u32, owner: u32) {
    resolve_form(e, this, owner, TYPE_QUEST, NO_QUEST_NAMED, NO_QUEST_ID);
}

// Typed from 005e9940
/// `BGSQuestPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new quest entry (null when the
/// allocation fails) given this one's quest and stage without a null test, then handed `this`
/// through its slot +0x20. Answers the copy.
pub fn quest_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, QUEST_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x005e_9800, quest_entry_construct(e, block))
    };
    let quest = e.mem.u32(this.wrapping_add(FORM));
    e.mem.set_u32(copy.wrapping_add(FORM), quest);
    let stage = e.mem.u8(this.wrapping_add(STAGE));
    e.mem.set_u8(copy.wrapping_add(STAGE), stage);
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005e99f0
/// `BGSQuestPerkEntry::Compare` (Xbox PDB, `thiscall`, `RET 4`): true (they differ) when `other`
/// is not a quest entry, `BGSPerkEntry::Compare` says so, or the quests or the stages differ.
pub fn quest_entry_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_PERK_ENTRY, TYPE_QUEST_ENTRY);
    if theirs == 0 {
        return true;
    }
    if typed_call!(FAMILY, 0x005e_95e0, entry_compare(e, this, other)) {
        return true;
    }
    if e.mem.u32(this.wrapping_add(FORM)) != e.mem.u32(theirs.wrapping_add(FORM)) {
        return true;
    }
    e.mem.u8(this.wrapping_add(STAGE)) != e.mem.u8(theirs.wrapping_add(STAGE))
}

// Typed from 005e9a70
/// `BGSQuestPerkEntry::Save` (Xbox PDB, `thiscall`): the header (type 0); the 8 bytes at +8 as
/// `DATA` with the quest replaced by its form id when set, swapped (`00503210`) before and after
/// when the writer swaps, then the quest put back; the end.
pub fn quest_entry_save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x005e_9620, save_header(e, this, 0));
    let at = this.wrapping_add(FORM);
    let quest = e.mem.u32(at);
    if e.mem.u32(at) != 0 {
        let quest = e.mem.u32(at);
        let id = form_id(e, quest);
        e.mem.set_u32(at, id);
    }
    if save_swaps(e) {
        e.call(SWAP_QUEST_DATA, &args![at]);
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, CHUNK_DATA, at, 8)
    );
    if save_swaps(e) {
        e.call(SWAP_QUEST_DATA, &args![at]);
    }
    e.mem.set_u32(at, quest);
    typed_call!(FAMILY, 0x005e_9690, save_end(e, this));
}

// Typed from 005e9b00
/// `BGSQuestPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): each chunk until the tag
/// is 0, `PRKF` comes or there is no next chunk (true). `DATA` must be 8 bytes (else false): read
/// whole into +8, swapped (`00503210`) when the file needs it.
pub fn quest_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            return true;
        }
        if chunk == CHUNK_DATA {
            let size = chunk_size(e, file);
            if size != 8 {
                return false;
            }
            let at = this.wrapping_add(FORM);
            e.call(GET_CHUNK_DATA, &args![file, at, size]);
            if file_swaps(e, file) {
                e.call(SWAP_QUEST_DATA, &args![at]);
            }
        } else if chunk == CHUNK_PRKF {
            return true;
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            return true;
        }
    }
}

// Typed from 005e9ba0
/// `BGSQuestPerkEntry::ApplyPerkEntry` (Xbox PDB, `thiscall`, `RET 8`, both words unread): with a
/// quest, `TESQuest::SetStageDone` with the stage.
pub fn quest_entry_apply(e: &mut Engine, this: u32, _actor: u32, _flag: u32) {
    let quest = e.mem.u32(this.wrapping_add(FORM));
    if quest != 0 {
        let stage = e.mem.u8(this.wrapping_add(STAGE));
        e.call(SET_STAGE_DONE, &args![quest, u32::from(stage)]);
    }
}

// Typed from 005e9bd0
/// `BGSAbilityPerkEntry`'s constructor (`thiscall`): the base's, its vtable, no ability. Answers
/// `this`.
pub fn ability_entry_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_9530, entry_construct(e, this));
    e.mem.set_u32(this, ABILITY_ENTRY_VTABLE);
    e.mem.set_u32(this.wrapping_add(FORM), 0);
    this
}

// Typed from 005e9c00
/// `BGSAbilityPerkEntry::InitItem` (Xbox PDB, `thiscall`, `RET 4`: the owner): the ability id at
/// +8 resolved against the owner as a `SpellItem`, with a warning when it is not found.
pub fn ability_entry_init_item(e: &mut Engine, this: u32, owner: u32) {
    resolve_form(
        e,
        this,
        owner,
        TYPE_SPELL_ITEM,
        NO_ABILITY_NAMED,
        NO_ABILITY_ID,
    );
}

// Typed from 005e9cc0
/// `BGSAbilityPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new ability entry (null when the
/// allocation fails) given this one's ability without a null test, then handed `this` through its
/// slot +0x20. Answers the copy.
pub fn ability_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ABILITY_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x005e_9bd0, ability_entry_construct(e, block))
    };
    let ability = e.mem.u32(this.wrapping_add(FORM));
    e.mem.set_u32(copy.wrapping_add(FORM), ability);
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005e9d60
/// `BGSAbilityPerkEntry::Compare` (Xbox PDB, `thiscall`, `RET 4`): true (they differ) when
/// `other` is not an ability entry, `BGSPerkEntry::Compare` says so, or the abilities differ.
pub fn ability_entry_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_PERK_ENTRY, TYPE_ABILITY_ENTRY);
    if theirs == 0 {
        return true;
    }
    if typed_call!(FAMILY, 0x005e_95e0, entry_compare(e, this, other)) {
        return true;
    }
    e.mem.u32(this.wrapping_add(FORM)) != e.mem.u32(theirs.wrapping_add(FORM))
}

// Typed from 005e9dd0
/// `BGSAbilityPerkEntry::Save` (Xbox PDB, `thiscall`): the header (type 1), the ability's form id
/// as the word `DATA` when it is set, the end.
pub fn ability_entry_save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x005e_9620, save_header(e, this, 1));
    if e.mem.u32(this.wrapping_add(FORM)) != 0 {
        let ability = e.mem.u32(this.wrapping_add(FORM));
        let id = form_id(e, ability);
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, CHUNK_DATA, id)
        );
    }
    typed_call!(FAMILY, 0x005e_9690, save_end(e, this));
}

// Typed from 005e9e20
/// `BGSAbilityPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): like the quest entry's,
/// with a `DATA` of 4 bytes (else false) read whole into a zeroed stack word, swapped (`00401080`)
/// when the file needs it, and stored at +8.
pub fn ability_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            return true;
        }
        if chunk == CHUNK_DATA {
            if chunk_size(e, file) != 4 {
                return false;
            }
            let id = e.with_stack(4, |e, local| {
                let local = local.addr();
                e.mem.set_u32(local, 0);
                e.call(GET_CHUNK_DATA, &args![file, local, 0u32]);
                if file_swaps(e, file) {
                    e.call(SWAP_WORD, &args![local, 0u32]);
                }
                e.mem.u32(local)
            });
            e.mem.set_u32(this.wrapping_add(FORM), id);
        } else if chunk == CHUNK_PRKF {
            return true;
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            return true;
        }
    }
}

// Typed from 005e9ee0
/// `BGSAbilityPerkEntry::ApplyPerkEntry` (Xbox PDB, `thiscall`, `RET 8`, the flag unread): with an
/// ability, the actor's slot +0x3e0 with it, then `Actor::UpdateMagic(0, 0)`.
pub fn ability_entry_apply(e: &mut Engine, this: u32, actor: u32, _flag: u32) {
    let ability = e.mem.u32(this.wrapping_add(FORM));
    if ability == 0 {
        return;
    }
    e.vcall(actor, SLOT_ADD_ABILITY, &args![ability]);
    typed_call!(
        ai::FAMILY,
        0x008c_3c40,
        ai::actor_update::update_magic(e, Ptr::new(actor), false, false)
    );
}

// Typed from 005e9f20
/// `BGSAbilityPerkEntry::RemovePerkEntry` (Xbox PDB, `thiscall`, `RET 8`, the flag unread): with
/// an ability, the actor's slot +0x3e4 with it, then `Actor::UpdateMagic(0, 0)`.
pub fn ability_entry_remove(e: &mut Engine, this: u32, actor: u32, _flag: u32) {
    let ability = e.mem.u32(this.wrapping_add(FORM));
    if ability == 0 {
        return;
    }
    e.vcall(actor, SLOT_REMOVE_ABILITY, &args![ability]);
    typed_call!(
        ai::FAMILY,
        0x008c_3c40,
        ai::actor_update::update_magic(e, Ptr::new(actor), false, false)
    );
}

// Typed from 005e9f60
/// `BGSEntryPointPerkEntry`'s constructor (`thiscall`): the base's, its vtable, no function data
/// and no conditions, then the condition count and the function 0. Answers `this`.
pub fn entry_point_entry_construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_9530, entry_construct(e, this));
    e.mem.set_u32(this, ENTRY_POINT_ENTRY_VTABLE);
    e.mem.set_u32(this.wrapping_add(FUNCTION_DATA), 0);
    e.mem.set_u32(this.wrapping_add(CONDITIONS), 0);
    e.mem.set_u8(this.wrapping_add(CONDITION_COUNT), 0);
    e.mem.set_u8(this.wrapping_add(FUNCTION), 0);
    this
}

// Typed from 005e9fb0
/// `BGSEntryPointPerkEntry::GetFunction` (Xbox PDB, `thiscall`): the byte at +9.
pub fn entry_point_entry_function(e: &mut Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(FUNCTION))
}

// Typed from 005e9fd0
/// `BGSEntryPointPerkEntry`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor
/// body, then `this` freed when bit 0 of `flags` is set. Answers `this`.
pub fn entry_point_entry_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_a000, entry_point_entry_destruct(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

// Typed from 005ea000
/// `BGSEntryPointPerkEntry`'s destructor body (`thiscall`): its vtable, `ClearData`, then
/// `BGSPerkEntry`'s (`005e9590`).
pub fn entry_point_entry_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ENTRY_POINT_ENTRY_VTABLE);
    typed_call!(FAMILY, 0x005e_a230, clear_data(e, this));
    e.call(PERK_ENTRY_DESTRUCT, &args![this]);
}

// Typed from 005ea060
/// `BGSEntryPointPerkEntry::CheckConditionFilters` (Xbox PDB, `thiscall`, `RET 8`: the count and
/// the filter forms): unless the count is the condition count (else a warning and false), each
/// filter in turn, with a reference built on the stack (0x6c bytes, then the condition's out
/// byte), made temporary: a base form (its slot +0xe4) is set as the reference's object and the
/// reference is the subject, a reference (slot +0xf0) is the subject itself; with a subject,
/// condition `i`'s `IsTrue` on it, false (after the reference's destructor) when it fails;
/// without one, the bad filter warning with the null subject's editor id and form id, which
/// faults in the exe as here. The reference is destroyed after each filter. True when all pass.
pub fn check_condition_filters(e: &mut Engine, this: u32, count: u32, filters: u32) -> bool {
    let conditions = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
    if count != conditions {
        e.call(LOG_WARNING, &args![FILTER_COUNT_WARNING, count, conditions]);
        return false;
    }
    let mut index = 0u32;
    while index < count {
        let filter = e.mem.u32(filters.wrapping_add(index.wrapping_mul(4)));
        let failed = e.with_stack(0x70, |e, locals| {
            let reference = locals.addr();
            let out_byte = reference.wrapping_add(0x6c);
            let mut subject = 0u32;
            e.call(REFERENCE_CONSTRUCT, &args![reference]);
            typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, reference));
            if e.vcall(filter, SLOT_IS_BASE_FORM, &args![]).bool() {
                e.call(SET_OBJECT_REFERENCE, &args![reference, filter]);
                subject = reference;
            } else if e.vcall(filter, SLOT_IS_REFERENCE, &args![]).bool() {
                subject = filter;
            }
            if subject != 0 {
                let condition = e
                    .mem
                    .u32(this.wrapping_add(CONDITIONS))
                    .wrapping_add(index.wrapping_mul(CONDITION_SIZE));
                let passed = e
                    .call(
                        CONDITION_IS_TRUE,
                        &args![condition, subject, 0u32, out_byte, 0u32],
                    )
                    .bool();
                if !passed {
                    e.call(REFERENCE_DESTRUCT, &args![reference]);
                    return true;
                }
            } else {
                let editor_id = e.vcall(subject, SLOT_EDITOR_ID, &args![]).u32();
                let id = form_id(e, subject);
                e.call(LOG_WARNING, &args![BAD_FILTER_WARNING, id, editor_id]);
            }
            e.call(REFERENCE_DESTRUCT, &args![reference]);
            false
        });
        if failed {
            return false;
        }
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 005ea230
/// `BGSEntryPointPerkEntry::ClearData` (Xbox PDB, `thiscall`): the conditions deleted as an array
/// (their deleting destructor with 3), the function data deleted (its slot +0 with 1), then the
/// three `DATA` bytes cleared, the conditions and the function data null.
pub fn clear_data(e: &mut Engine, this: u32) {
    let conditions = e.mem.u32(this.wrapping_add(CONDITIONS));
    if conditions != 0 {
        typed_call!(
            FAMILY,
            0x005e_a2c0,
            conditions_deleting_destructor(e, conditions, 3)
        );
    }
    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_DELETE, &args![1u32]);
    }
    e.mem.set_u8(this.wrapping_add(ENTRY_POINT), 0);
    e.mem.set_u8(this.wrapping_add(FUNCTION), 0);
    e.mem.set_u8(this.wrapping_add(CONDITION_COUNT), 0);
    e.mem.set_u32(this.wrapping_add(CONDITIONS), 0);
    e.mem.set_u32(this.wrapping_add(FUNCTION_DATA), 0);
}

// Typed from 005ea2c0
/// The 8-byte condition's vector deleting destructor (`thiscall`, `RET 4`): with bit 1 of
/// `flags`, the array whose count is the word before it destroyed (`eh vector destructor
/// iterator` with the condition's destructor) and, with bit 0, freed from that count word, which
/// it answers; else the one condition destroyed and, with bit 0, freed, answering `this`.
pub fn conditions_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    if flags & 2 != 0 {
        let block = this.wrapping_sub(4);
        let count = e.mem.u32(block);
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                Ptr::new(this),
                CONDITION_SIZE,
                crt::signed(count),
                CONDITION_DESTRUCT
            )
        );
        if flags & 1 != 0 {
            operator_delete(e, block);
        }
        return block;
    }
    typed_call!(FAMILY, 0x0068_08b0, conditions::destruct(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

// Typed from 005ea330
/// `BGSEntryPointPerkEntry::InitItem` (Xbox PDB, `thiscall`, `RET 4`: the owner): each condition's
/// `InitItem` (the count re-read each turn), then the function data's (its slot +0x18) when set,
/// with the owner.
pub fn entry_point_entry_init_item(e: &mut Engine, this: u32, owner: u32) {
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT))) {
        let condition = e
            .mem
            .u32(this.wrapping_add(CONDITIONS))
            .wrapping_add(index.wrapping_mul(CONDITION_SIZE));
        e.call(CONDITION_INIT_ITEM, &args![condition, owner]);
        index = index.wrapping_add(1);
    }
    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_INIT_ITEM, &args![owner]);
    }
}

/// A new condition array of `count` conditions (the count in the word before them, each built by
/// the vector constructor iterator), or 0 when the allocation fails. A byte count never reaches
/// the exe's overflow test, so its size is `count * 8 + 4`.
fn new_conditions(e: &mut Engine, count: u32) -> u32 {
    let block = operator_new(e, count * CONDITION_SIZE + 4);
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let array = block.wrapping_add(4);
    e.call(
        VECTOR_CONSTRUCTOR,
        &args![
            array,
            CONDITION_SIZE,
            count,
            CONDITION_CONSTRUCT,
            CONDITION_DESTRUCT
        ],
    );
    array
}

// Typed from 005ea3a0
/// `BGSEntryPointPerkEntry::Duplicate` (Xbox PDB, `thiscall`): a new entry point entry (null when
/// the allocation fails) given this one's three `DATA` bytes without a null test; a clone of the
/// function data (its slot +8) when set; for a condition count, a new condition array into which
/// each condition is copied (the count re-read each turn); then handed `this` through its slot
/// +0x20. Answers the copy.
pub fn entry_point_entry_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ENTRY_POINT_ENTRY_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x005e_9f60, entry_point_entry_construct(e, block))
    };
    for at in [ENTRY_POINT, FUNCTION, CONDITION_COUNT] {
        let byte = e.mem.u8(this.wrapping_add(at));
        e.mem.set_u8(copy.wrapping_add(at), byte);
    }
    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    if data != 0 {
        let clone = e.vcall(data, SLOT_DATA_CLONE, &args![]).u32();
        e.mem.set_u32(copy.wrapping_add(FUNCTION_DATA), clone);
    }
    if e.mem.u8(this.wrapping_add(CONDITION_COUNT)) != 0 {
        let count = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
        let conditions = new_conditions(e, count);
        e.mem.set_u32(copy.wrapping_add(CONDITIONS), conditions);
        let mut index = 0u32;
        while index < u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT))) {
            let offset = index.wrapping_mul(CONDITION_SIZE);
            let theirs = e
                .mem
                .u32(this.wrapping_add(CONDITIONS))
                .wrapping_add(offset);
            let mine = e
                .mem
                .u32(copy.wrapping_add(CONDITIONS))
                .wrapping_add(offset);
            e.call(CONDITIONS_COPY, &args![mine, theirs, 0u32]);
            index = index.wrapping_add(1);
        }
    }
    e.vcall(copy, SLOT_ENTRY_COPY, &args![this]);
    copy
}

// Typed from 005ea560
/// `BGSEntryPointPerkEntry::Compare` (Xbox PDB, `thiscall`, `RET 4`): true (they differ) when
/// `other` is not an entry point entry, `BGSPerkEntry::Compare` says so, a `DATA` byte differs,
/// only one has function data or the data's compare (slot +0xc) says they differ, or one of this
/// entry's conditions differs (the count re-read each turn); false otherwise.
pub fn entry_point_entry_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_PERK_ENTRY, TYPE_ENTRY_POINT_ENTRY);
    if theirs == 0 {
        return true;
    }
    if typed_call!(FAMILY, 0x005e_95e0, entry_compare(e, this, other)) {
        return true;
    }
    for at in [ENTRY_POINT, FUNCTION, CONDITION_COUNT] {
        if e.mem.u8(this.wrapping_add(at)) != e.mem.u8(theirs.wrapping_add(at)) {
            return true;
        }
    }
    let mine = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    let their_data = e.mem.u32(theirs.wrapping_add(FUNCTION_DATA));
    if (mine != 0) != (their_data != 0) {
        return true;
    }
    if mine != 0 && their_data != 0 && e.vcall(mine, SLOT_DATA_COMPARE, &args![their_data]).bool() {
        return true;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT))) {
        let offset = index.wrapping_mul(CONDITION_SIZE);
        let their_condition = e
            .mem
            .u32(theirs.wrapping_add(CONDITIONS))
            .wrapping_add(offset);
        let my_condition = e
            .mem
            .u32(this.wrapping_add(CONDITIONS))
            .wrapping_add(offset);
        if e.call(CONDITIONS_DIFFER, &args![my_condition, their_condition])
            .bool()
        {
            return true;
        }
        index = index.wrapping_add(1);
    }
    false
}

// Typed from 005ea6b0
/// `BGSEntryPointPerkEntry::Save` (Xbox PDB, `thiscall`): the header (type 2); the three `DATA`
/// bytes, swapped before and after when the writer swaps; for each condition (a byte counter up
/// to the count) with a first condition item, `PRKC` with its index and the condition's save; the
/// function data's save (slot +0x10) when set; the end.
pub fn entry_point_entry_save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x005e_9620, save_header(e, this, 2));
    save_swapped(e, CHUNK_DATA, this.wrapping_add(ENTRY_POINT), 3);
    let mut index = 0u8;
    while index < e.mem.u8(this.wrapping_add(CONDITION_COUNT)) {
        let offset = u32::from(index) * CONDITION_SIZE;
        let condition = e
            .mem
            .u32(this.wrapping_add(CONDITIONS))
            .wrapping_add(offset);
        if condition_item(e, condition, 0) != 0 {
            typed_call!(
                FAMILY,
                0x0048_58f0,
                tesform::add_chunk_byte(e, CHUNK_PRKC, u32::from(index))
            );
            let condition = e
                .mem
                .u32(this.wrapping_add(CONDITIONS))
                .wrapping_add(offset);
            e.call(CONDITION_SAVE, &args![condition]);
        }
        index = index.wrapping_add(1);
    }
    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
    if data != 0 {
        e.vcall(data, SLOT_DATA_SAVE, &args![]);
    }
    typed_call!(FAMILY, 0x005e_9690, save_end(e, this));
}

// Typed from 005ea790
/// `BGSEntryPointPerkEntry::Load` (Xbox PDB, `thiscall`, `RET 4`: the file), with two stack bytes
/// (the condition index, 0 to start, and the function type): each chunk until the tag is 0,
/// `PRKF` comes or there is no next chunk (true). `DATA` must be 3 bytes (else false): read whole
/// into +8, then a new condition array of the count at +0x10. `PRKC`: 1 byte into the condition
/// index. `CTDA`: that condition's `Load`, false without an array. `EPFT`: the function type 0,
/// then 1 byte (else false) read whole into it, its function data made (`005e6280`) into +0xc,
/// false when none is made. `EPFD`, `EPF2`, `SCDA`, `SCRO`, `SCHR`, `SCRV`, `SCTX`: the function
/// data's `Load` (slot +0x14), or the warning and false without function data.
pub fn entry_point_entry_load(e: &mut Engine, this: u32, file: u32) -> bool {
    e.with_stack(4, |e, locals| {
        let condition_index = locals.addr();
        let function_type = condition_index.wrapping_add(1);
        e.mem.set_u8(condition_index, 0);
        loop {
            let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
            if chunk == 0 {
                return true;
            }
            match chunk {
                CHUNK_PRKF => return true,
                CHUNK_DATA => {
                    let size = chunk_size(e, file);
                    if size != 3 {
                        return false;
                    }
                    e.call(
                        GET_CHUNK_DATA,
                        &args![file, this.wrapping_add(ENTRY_POINT), size],
                    );
                    let count = u32::from(e.mem.u8(this.wrapping_add(CONDITION_COUNT)));
                    let conditions = new_conditions(e, count);
                    e.mem.set_u32(this.wrapping_add(CONDITIONS), conditions);
                }
                CHUNK_PRKC => {
                    e.call(GET_CHUNK_DATA, &args![file, condition_index, 1u32]);
                }
                CHUNK_CTDA => {
                    if e.mem.u32(this.wrapping_add(CONDITIONS)) == 0 {
                        return false;
                    }
                    let index = u32::from(e.mem.u8(condition_index));
                    let condition = e
                        .mem
                        .u32(this.wrapping_add(CONDITIONS))
                        .wrapping_add(index.wrapping_mul(CONDITION_SIZE));
                    e.call(CONDITION_LOAD, &args![condition, file]);
                }
                CHUNK_EPFT => {
                    e.mem.set_u8(function_type, 0);
                    if chunk_size(e, file) != 1 {
                        return false;
                    }
                    e.call(GET_CHUNK_DATA, &args![file, function_type, 0u32]);
                    let kind = u32::from(e.mem.u8(function_type));
                    let data = typed_call!(
                        FAMILY,
                        0x005e_6280,
                        entry_point_function::create_data(e, kind)
                    );
                    e.mem.set_u32(this.wrapping_add(FUNCTION_DATA), data);
                    if e.mem.u32(this.wrapping_add(FUNCTION_DATA)) == 0 {
                        return false;
                    }
                }
                CHUNK_EPFD | CHUNK_EPF2 | CHUNK_SCDA | CHUNK_SCRO | CHUNK_SCHR | CHUNK_SCRV
                | CHUNK_SCTX => {
                    if e.mem.u32(this.wrapping_add(FUNCTION_DATA)) == 0 {
                        e.call(LOG_WARNING, &args![NO_FUNCTION_DATA_WARNING]);
                        return false;
                    }
                    let data = e.mem.u32(this.wrapping_add(FUNCTION_DATA));
                    e.vcall(data, SLOT_DATA_LOAD, &args![file]);
                }
                _ => {}
            }
            if !e.call(NEXT_CHUNK, &args![file]).bool() {
                return true;
            }
        }
    })
}

// Typed from 005eaa50
/// `BGSEntryPointPerkEntry::ApplyPerkEntry` (Xbox PDB, `thiscall`, `RET 8`): the actor's slot
/// +0x4a4 with the entry and the flag's low byte.
pub fn entry_point_entry_apply(e: &mut Engine, this: u32, actor: u32, flag: u32) {
    let flag = u32::from(crt::low_byte(flag));
    e.vcall(actor, SLOT_APPLY_ENTRY_POINT, &args![this, flag]);
}

// Typed from 005eaa80
/// `BGSEntryPointPerkEntry::RemovePerkEntry` (Xbox PDB, `thiscall`, `RET 8`): the actor's slot
/// +0x4a8 with the entry and the flag's low byte.
pub fn entry_point_entry_remove(e: &mut Engine, this: u32, actor: u32, flag: u32) {
    let flag = u32::from(crt::low_byte(flag));
    e.vcall(actor, SLOT_REMOVE_ENTRY_POINT, &args![this, flag]);
}

// Typed from 005eaab0
/// `BGSPerk`'s constructor (`thiscall`): `TESForm`'s, the full name's, the description's and the
/// icon's; the four vtables; the conditions' and the entry list's constructors; the form type
/// 0x56; the defaults. Answers `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    typed_call!(FAMILY, 0x0048_3370, tesform::construct(e, this));
    e.call(FULL_NAME_CONSTRUCT, &args![this.wrapping_add(FULL_NAME)]);
    e.call(
        DESCRIPTION_CONSTRUCT,
        &args![this.wrapping_add(DESCRIPTION)],
    );
    e.call(ICON_CONSTRUCT, &args![this.wrapping_add(ICON)]);
    e.mem.set_u32(this, PERK_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(FULL_NAME), FULL_NAME_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(DESCRIPTION), DESCRIPTION_VTABLE);
    e.mem.set_u32(this.wrapping_add(ICON), ICON_VTABLE);
    typed_call!(
        FAMILY,
        0x0068_0890,
        conditions::construct(e, this.wrapping_add(PERK_CONDITIONS))
    );
    // The entry list's constructor (`0096a2d0`), done in place: an empty head.
    e.mem.set_u32(this.wrapping_add(ENTRIES), 0);
    e.mem.set_u32(this.wrapping_add(ENTRIES + 4), 0);
    e.call(SET_FORM_TYPE, &args![this, PERK_FORM_TYPE]);
    typed_call!(FAMILY, 0x005e_ac70, set_defaults(e, this));
    this
}

// Typed from 005eab80
/// `BGSPerk`'s scalar deleting destructor (`thiscall`, `RET 4`): the destructor body, then `this`
/// freed when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x005e_abb0, destruct(e, this));
    if flags & 1 != 0 {
        operator_delete(e, this);
    }
    this
}

// Typed from 005eabb0
/// `BGSPerk`'s destructor body (`thiscall`): the four vtables back, the entries cleared, then the
/// entry list's, the conditions', the icon's, the full name's and `TESForm`'s destructors.
pub fn destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, PERK_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(FULL_NAME), FULL_NAME_VTABLE);
    e.mem
        .set_u32(this.wrapping_add(DESCRIPTION), DESCRIPTION_VTABLE);
    e.mem.set_u32(this.wrapping_add(ICON), ICON_VTABLE);
    typed_call!(FAMILY, 0x005e_aca0, clear_entries(e, this));
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, Ptr::new(this.wrapping_add(ENTRIES)))
    );
    typed_call!(
        FAMILY,
        0x0068_08b0,
        conditions::destruct(e, this.wrapping_add(PERK_CONDITIONS))
    );
    e.call(ICON_DESTRUCT, &args![this.wrapping_add(ICON)]);
    e.call(FULL_NAME_DESTRUCT, &args![this.wrapping_add(FULL_NAME)]);
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, this));
}

// Typed from 005eac70
/// The perk's `DATA` defaults (`thiscall`): not a trait, no ranks, level 1, playable, not hidden.
pub fn set_defaults(e: &mut Engine, this: u32) {
    e.mem.set_u8(this.wrapping_add(DATA), 0);
    e.mem.set_u8(this.wrapping_add(RANKS), 0);
    e.mem.set_u8(this.wrapping_add(LEVEL), 1);
    e.mem.set_u8(this.wrapping_add(PLAYABLE), 1);
    e.mem.set_u8(this.wrapping_add(HIDDEN), 0);
}

// Typed from 005eaca0
/// The perk's entries cleared (`thiscall`): each entry of the list deleted (its slot +0xc with
/// 1), the list emptied, then the conditions cleared.
pub fn clear_entries(e: &mut Engine, this: u32) {
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            e.vcall(entry, SLOT_ENTRY_DELETE, &args![1u32]);
        }
        node = next_node(e, node);
    }
    typed_call!(
        scene::FAMILY,
        0x0047_0470,
        scene::containers::list_clear(e, Ptr::new(this.wrapping_add(ENTRIES)))
    );
    typed_call!(
        FAMILY,
        0x0068_0fe0,
        conditions::clear(e, this.wrapping_add(PERK_CONDITIONS))
    );
}

// Typed from 005ead20
/// The perk's `InitItem` (`thiscall`): nothing once form flag 8 is set (`004013e0`); else the
/// conditions' `InitItem` and each entry's (slot +0x18), with the perk, then flag 8 set.
pub fn init_item(e: &mut Engine, this: u32) {
    if e.call(FLAG_8_TEST, &args![this]).bool() {
        return;
    }
    e.call(
        CONDITION_INIT_ITEM,
        &args![this.wrapping_add(PERK_CONDITIONS), this],
    );
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            e.vcall(entry, SLOT_ENTRY_INIT_ITEM, &args![this]);
        }
        node = next_node(e, node);
    }
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, true));
}

/// The component at `offset` of the perk, null for a null perk.
fn component(this: u32, offset: u32) -> u32 {
    if this == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

// Typed from 005eada0
/// `BGSPerk::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): false unless the record type is
/// 0x56; else `TESForm::LoadForm`, flag 8 cleared, then each chunk until the tag is 0 or there is
/// no next chunk (true). `EDID`: at most 0x200 bytes into a stack buffer of the chunk's size
/// rounded up to 16, handed to slot +0x134. `OBND`: slot +0xe0. `FULL`, `DESC`, `ICON`: the
/// component's `Load` (null for a null perk). `CTDA`: the conditions' `Load`. `PRKE`: 3 bytes
/// (else false) read whole into a stack word, the entry of its first byte's type made (false when
/// none), given the rank and priority, its `Load` (slot +0x2c, false when it fails), then added.
/// `DATA`: 5 bytes read whole into +0x38; 3 or 4 bytes read over a stack word holding 0, 0, 1, 1
/// and that many of its bytes copied to +0x38; any other size false.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    if u32::from(e.call(GET_RECORD_TYPE, &args![file]).u8()) != PERK_FORM_TYPE {
        return false;
    }
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, this, false));
    loop {
        let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
        if chunk == 0 {
            return true;
        }
        match chunk {
            CHUNK_EDID => {
                let size = chunk_size(e, file);
                e.with_stack(alloca_size(size), |e, buffer| {
                    let buffer = buffer.addr();
                    e.call(GET_CHUNK_DATA, &args![file, buffer, EDITOR_ID_MAX]);
                    e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this, SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_FULL => {
                e.call(FULL_NAME_LOAD, &args![component(this, FULL_NAME), file]);
            }
            CHUNK_DESC => {
                e.call(DESCRIPTION_LOAD, &args![component(this, DESCRIPTION), file]);
            }
            CHUNK_ICON => {
                e.call(ICON_LOAD, &args![component(this, ICON), file]);
            }
            CHUNK_CTDA => {
                e.call(
                    CONDITION_LOAD,
                    &args![this.wrapping_add(PERK_CONDITIONS), file],
                );
            }
            CHUNK_PRKE => {
                let size = chunk_size(e, file);
                if size != 3 {
                    return false;
                }
                let added = e.with_stack(4, |e, header| {
                    let header = header.addr();
                    e.call(GET_CHUNK_DATA, &args![file, header, size]);
                    let kind = u32::from(e.mem.u8(header));
                    let entry = typed_call!(FAMILY, 0x005e_96e0, create_entry(e, kind));
                    if entry == 0 {
                        return false;
                    }
                    typed_call!(FAMILY, 0x005e_96b0, set_rank_and_priority(e, entry, header));
                    if !e.vcall(entry, SLOT_ENTRY_LOAD, &args![file]).bool() {
                        return false;
                    }
                    typed_call!(FAMILY, 0x005e_b410, add_entry(e, this, entry));
                    true
                });
                if !added {
                    return false;
                }
            }
            CHUNK_DATA => match chunk_size(e, file) {
                5 => {
                    e.call(
                        GET_CHUNK_DATA,
                        &args![file, this.wrapping_add(DATA), DATA_SIZE],
                    );
                }
                size @ (3 | 4) => {
                    let bytes = e.with_stack(4, |e, local| {
                        let local = local.addr();
                        e.mem.write(local, &[0, 0, 1, 1]);
                        e.call(GET_CHUNK_DATA, &args![file, local, size]);
                        e.mem.bytes(local, size)
                    });
                    e.mem.write(this.wrapping_add(DATA), &bytes);
                }
                _ => return false,
            },
            _ => {}
        }
        if !e.call(NEXT_CHUNK, &args![file]).bool() {
            return true;
        }
    }
}

// Typed from 005eb0e0
/// `BGSPerk::Save` (Xbox PDB, `thiscall`): `StartForm`; the full name, the description, the icon
/// (`ICON`) and the conditions; the 5 `DATA` bytes, swapped before and after when the writer
/// swaps; each entry's save (slot +0x28); `CloseForm`.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    e.call(FULL_NAME_SAVE, &args![this.wrapping_add(FULL_NAME)]);
    e.call(DESCRIPTION_SAVE, &args![this.wrapping_add(DESCRIPTION)]);
    e.call(ICON_SAVE, &args![this.wrapping_add(ICON), CHUNK_ICON]);
    e.call(CONDITION_SAVE, &args![this.wrapping_add(PERK_CONDITIONS)]);
    save_swapped(e, CHUNK_DATA, this.wrapping_add(DATA), DATA_SIZE);
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            e.vcall(entry, SLOT_ENTRY_SAVE, &args![]);
        }
        node = next_node(e, node);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

// Typed from 005eb1b0
/// The perk's copy (`thiscall`, `RET 4`): this perk cleared (slot +0x18); when `other` is a
/// `BGSPerk`, its 5 `DATA` bytes copied, all components (`TESForm::CopyAllComponents` with
/// `other`), the conditions, and a duplicate of each of its entries (slot +0x1c) appended to this
/// perk's list through a stack word.
pub fn copy(e: &mut Engine, this: u32, other: u32) {
    e.vcall(this, SLOT_CLEAR, &args![]);
    let theirs = cast(e, other, TYPE_TES_FORM, TYPE_PERK);
    if theirs == 0 {
        return;
    }
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.wrapping_add(DATA)),
            Ptr::new(theirs.wrapping_add(DATA)),
            DATA_SIZE
        )
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this, other)
    );
    e.call(
        CONDITIONS_COPY,
        &args![
            this.wrapping_add(PERK_CONDITIONS),
            theirs.wrapping_add(PERK_CONDITIONS),
            0u32
        ],
    );
    let mut node = theirs.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            let duplicate = e.vcall(entry, SLOT_ENTRY_DUPLICATE, &args![]).u32();
            e.with_stack(4, |e, duplicate_at| {
                e.mem.set_u32(duplicate_at.addr(), duplicate);
                e.call(
                    LIST_ADD_TAIL,
                    &args![this.wrapping_add(ENTRIES), duplicate_at],
                );
            });
        }
        node = next_node(e, node);
    }
}

// Typed from 005eb280
/// The perk's compare (`thiscall`, `RET 4`): true (they differ) when `other` is not a `BGSPerk`,
/// one of the `DATA` bytes (+0x3b, +0x38, +0x39, +0x3a, +0x3c) differs,
/// `TESForm::CompareAllComponents` or the conditions say so, the entry counts differ, or, walking
/// both lists together while this one's node is set, only one side has an entry or the entry's
/// compare (slot +0x24) says so; false otherwise.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_TES_FORM, TYPE_PERK);
    if theirs == 0 {
        return true;
    }
    for at in [PLAYABLE, DATA, RANKS, LEVEL, HIDDEN] {
        if e.mem.u8(this.wrapping_add(at)) != e.mem.u8(theirs.wrapping_add(at)) {
            return true;
        }
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this, theirs)
    ) != 0
    {
        return true;
    }
    if e.call(
        CONDITIONS_DIFFER,
        &args![
            this.wrapping_add(PERK_CONDITIONS),
            theirs.wrapping_add(PERK_CONDITIONS)
        ],
    )
    .bool()
    {
        return true;
    }
    let mine = e.call(LIST_COUNT, &args![this.wrapping_add(ENTRIES)]).u32();
    if mine
        != e.call(LIST_COUNT, &args![theirs.wrapping_add(ENTRIES)])
            .u32()
    {
        return true;
    }
    let mut my_node = this.wrapping_add(ENTRIES);
    let mut their_node = theirs.wrapping_add(ENTRIES);
    while my_node != 0 {
        let my_entry = node_item(e, my_node);
        let their_entry = node_item(e, their_node);
        if (my_entry != 0) != (their_entry != 0) {
            return true;
        }
        if my_entry != 0
            && their_entry != 0
            && e.vcall(my_entry, SLOT_ENTRY_COMPARE, &args![their_entry])
                .bool()
        {
            return true;
        }
        my_node = next_node(e, my_node);
        their_node = next_node(e, their_node);
    }
    false
}

// Typed from 005eb410
/// Adds an entry to the perk's list (`thiscall`, `RET 4`): false for a null entry or one the list
/// holds already (asked with the address of a stack word holding it); else inserted in its sorted
/// place by the entry order (`005eb460`), and true.
pub fn add_entry(e: &mut Engine, this: u32, entry: u32) -> bool {
    if entry == 0 {
        return false;
    }
    let list = this.wrapping_add(ENTRIES);
    let present = e.with_stack(4, |e, entry_at| {
        e.mem.set_u32(entry_at.addr(), entry);
        e.call(LIST_CONTAINS, &args![list, entry_at]).bool()
    });
    if present {
        return false;
    }
    e.call(LIST_INSERT_SORTED, &args![list, entry, 0x005e_b460u32]);
    true
}

// Typed from 005eb460
/// The entry order (cdecl): by rank, the lower first, then by priority, the higher first, then by
/// the kind (slot +0x10, signed), the lower first: -1, 1 or 0. Each test asks both getters again.
pub fn entry_order(e: &mut Engine, first: u32, second: u32) -> i32 {
    if entry_rank(e, first) < entry_rank(e, second) {
        return -1;
    }
    if entry_rank(e, first) > entry_rank(e, second) {
        return 1;
    }
    if entry_priority(e, first) > entry_priority(e, second) {
        return -1;
    }
    if entry_priority(e, first) < entry_priority(e, second) {
        return 1;
    }
    let kind = |e: &mut Engine, entry: u32| e.vcall(entry, SLOT_ENTRY_KIND, &args![]).i32();
    if kind(e, first) < kind(e, second) {
        return -1;
    }
    if kind(e, first) > kind(e, second) {
        return 1;
    }
    0
}

// Typed from 005eb550
/// The entry order by priority (cdecl): the higher priority first, then the lower rank: -1, 1 or
/// 0. Each test asks both getters again.
pub fn entry_priority_order(e: &mut Engine, first: u32, second: u32) -> i32 {
    if entry_priority(e, first) > entry_priority(e, second) {
        return -1;
    }
    if entry_priority(e, first) < entry_priority(e, second) {
        return 1;
    }
    if entry_rank(e, first) < entry_rank(e, second) {
        return -1;
    }
    if entry_rank(e, first) > entry_rank(e, second) {
        return 1;
    }
    0
}

// Typed from 005eb5e0
/// Whether the player passes the perk's sex conditions (`thiscall`): the playable byte (+0x3b);
/// while it is set, the condition list's nodes up to the first empty one, each item whose
/// function is `GetIsSex` replacing it with its test against the player (`00681600`: the player,
/// 0, a stack out byte). Answers the last value.
pub fn player_sex_matches(e: &mut Engine, this: u32) -> u8 {
    let mut result = e.mem.u8(this.wrapping_add(PLAYABLE));
    if result == 0 {
        return result;
    }
    let mut node = this.wrapping_add(PERK_CONDITIONS);
    e.with_stack(4, |e, out_byte| {
        while result != 0 && node != 0 {
            if e.mem.u32(node) == 0 && e.mem.u32(node.wrapping_add(4)) == 0 {
                break;
            }
            let item = node_item(e, node);
            if item != 0
                && typed_call!(FAMILY, 0x005e_b680, condition_function(e, item)) == FUNCTION_IS_SEX
            {
                let player = e.mem.u32(PLAYER);
                result = e
                    .call(CONDITION_ITEM_TEST, &args![item, player, 0u32, out_byte])
                    .u8();
            }
            node = next_node(e, node);
        }
    });
    result
}

// Typed from 005eb680
/// A condition item's function index (`thiscall`): the 16-bit word at +8, zero-extended.
pub fn condition_function(e: &mut Engine, this: u32) -> u32 {
    u32::from(e.mem.u16(this.wrapping_add(8)))
}

/// The jump at `0x5EB79A` in [`apply_ranks`] after an entry of the player's kind went to slot
/// +0x30 with the player: the exe goes on with the player's next teammate (`jmp 0x5EB7B2`), so
/// the entry is removed from the player once per teammate. JIP LN NVSE's G12 (a fix, the row
/// `NV_JIP_GAME_PATCHES`) writes the jump's byte `0x23` at `0x5EB79B` (`jmp 0x5EB7BF`: the perk's
/// next entry): the seam at `0x5EB79B` answers whether to (any answer). With the word's `FIXES`
/// bit clear: one load, then no.
#[inline]
fn player_entry_once(e: &mut Engine) -> bool {
    e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0
        && e.site(PLAYER_ENTRY_SEAM, &[]).is_some()
}

// Typed from 005eb6a0
/// The perk's entries applied or removed between two ranks (`thiscall`, `RET 0x10`: the actor,
/// two ranks and a flag, their low bytes). Without the flag, an entry whose rank + 1 is the first
/// rank goes to its apply slot (+0x34), else one whose rank + 1 is the second to its remove slot
/// (+0x30), with the actor and the flag. With the flag, while the player's count (`005a4910`) is
/// positive, each entry goes to its remove slot once per teammate of the player: with the player
/// when its kind (slot +0x10) is 2, else with the teammate.
pub fn apply_ranks(
    e: &mut Engine,
    this: u32,
    actor: u32,
    rank_apply: u32,
    rank_remove: u32,
    flag: u32,
) {
    let rank_apply = u32::from(crt::low_byte(rank_apply));
    let rank_remove = u32::from(crt::low_byte(rank_remove));
    let flag = u32::from(crt::low_byte(flag));
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            if flag == 0 {
                if entry_rank(e, entry) + 1 == rank_apply {
                    e.vcall(entry, SLOT_ENTRY_APPLY, &args![actor, flag]);
                } else if entry_rank(e, entry) + 1 == rank_remove {
                    e.vcall(entry, SLOT_ENTRY_REMOVE, &args![actor, flag]);
                }
            } else {
                let player = e.mem.u32(PLAYER);
                if e.call(PLAYER_COUNT, &args![player]).i32() > 0 {
                    let player = e.mem.u32(PLAYER);
                    let mut teammate_node =
                        typed_call!(FAMILY, 0x005e_b7e0, teammate_list(e, player));
                    while teammate_node != 0 {
                        let teammate = node_item(e, teammate_node);
                        if e.vcall(entry, SLOT_ENTRY_KIND, &args![]).u32() == PLAYER_KIND {
                            let player = e.mem.u32(PLAYER);
                            e.vcall(entry, SLOT_ENTRY_REMOVE, &args![player, flag]);
                            if player_entry_once(e) {
                                break;
                            }
                        } else {
                            e.vcall(entry, SLOT_ENTRY_REMOVE, &args![teammate, flag]);
                        }
                        teammate_node = next_node(e, teammate_node);
                    }
                }
            }
        }
        node = next_node(e, node);
    }
}

// Typed from 005eb7e0
/// The player's teammate list (`thiscall`): the address `this + 0x5fc`.
pub fn teammate_list(_e: &mut Engine, this: u32) -> u32 {
    this.wrapping_add(TEAMMATES)
}

// Typed from 005eb800
/// The perk's entries applied (`thiscall`, `RET 8`: the actor and the flag's low byte): without
/// the flag each entry goes to its apply slot (+0x34) with the actor and the flag; with it, while
/// the player's count (`005a4910`) is positive, each entry goes to its apply slot once per
/// teammate of the player: with the player when its kind (slot +0x10) is 2, else with the
/// teammate.
pub fn apply_entries(e: &mut Engine, this: u32, actor: u32, flag: u32) {
    let flag = u32::from(crt::low_byte(flag));
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            if flag == 0 {
                e.vcall(entry, SLOT_ENTRY_APPLY, &args![actor, flag]);
            } else {
                let player = e.mem.u32(PLAYER);
                if e.call(PLAYER_COUNT, &args![player]).i32() > 0 {
                    let player = e.mem.u32(PLAYER);
                    let mut teammate_node =
                        typed_call!(FAMILY, 0x005e_b7e0, teammate_list(e, player));
                    while teammate_node != 0 {
                        let teammate = node_item(e, teammate_node);
                        if e.vcall(entry, SLOT_ENTRY_KIND, &args![]).u32() == PLAYER_KIND {
                            let player = e.mem.u32(PLAYER);
                            e.vcall(entry, SLOT_ENTRY_APPLY, &args![player, flag]);
                        } else {
                            e.vcall(entry, SLOT_ENTRY_APPLY, &args![teammate, flag]);
                        }
                        teammate_node = next_node(e, teammate_node);
                    }
                }
            }
        }
        node = next_node(e, node);
    }
}

// Typed from 005eb900
/// The perk's first entry whose rank + 1 is `rank`'s low byte (`thiscall`, `RET 4`), reading the
/// list's nodes up to the first empty one; 0 when none.
pub fn entry_of_rank(e: &mut Engine, this: u32, rank: u32) -> u32 {
    let rank = u32::from(crt::low_byte(rank));
    let mut found = 0u32;
    let mut node = this.wrapping_add(ENTRIES);
    while found == 0 && node != 0 {
        if node_item(e, node) == 0 {
            break;
        }
        let entry = node_item(e, node);
        if entry_rank(e, entry) + 1 == rank {
            found = node_item(e, node);
        }
        node = next_node(e, node);
    }
    found
}

// Typed from 005eb980
/// The perk's entries of one rank removed (`thiscall`, `RET 0xC`: the actor, the rank and the
/// flag, their low bytes): each entry whose rank + 1 is the rank and whose kind (slot +0x10) is
/// 2 goes to its remove slot (+0x30) with the actor and the flag.
pub fn remove_rank_entries(e: &mut Engine, this: u32, actor: u32, rank: u32, flag: u32) {
    let rank = u32::from(crt::low_byte(rank));
    let flag = u32::from(crt::low_byte(flag));
    let mut node = this.wrapping_add(ENTRIES);
    while node != 0 {
        let entry = node_item(e, node);
        if entry != 0
            && entry_rank(e, entry) + 1 == rank
            && e.vcall(entry, SLOT_ENTRY_KIND, &args![]).u32() == PLAYER_KIND
        {
            e.vcall(entry, SLOT_ENTRY_REMOVE, &args![actor, flag]);
        }
        node = next_node(e, node);
    }
}

// Typed from 005eba00
/// `BGSPerk::IsPerkAttainable` (Xbox PDB, `thiscall`, `RET 4`: the actor): true unless a condition
/// item (index 0, 1, ... until none) whose function is `GetIsSex` gives a value other than 1.0:
/// `Script::GetIsSexConditionFunction` (the actor, the item's first parameter, 0, a stack
/// `double` 0.0 to start); the last such item decides (`FLD1`/`FCOMP`: equal only, a NaN is not).
pub fn is_attainable(e: &mut Engine, this: u32, actor: u32) -> bool {
    let conditions = this.wrapping_add(PERK_CONDITIONS);
    let mut result = true;
    let mut index = 0u32;
    let mut item = condition_item(e, conditions, index);
    index = index.wrapping_add(1);
    while item != 0 {
        let data = condition_data(e, item);
        if u32::from(e.mem.u16(data)) == FUNCTION_IS_SEX {
            let value = e.with_stack(8, |e, out| {
                let out = out.addr();
                e.mem.set_f64(out, 0.0);
                let data = condition_data(e, item);
                let parameter = e.mem.u32(data.wrapping_add(4));
                e.call(IS_SEX_FUNCTION, &args![actor, parameter, 0u32, out]);
                e.mem.f64(out)
            });
            result = value == 1.0;
        }
        item = condition_item(e, conditions, index);
        index = index.wrapping_add(1);
    }
    result
}

/// A condition item's comparison value as an integer: `00681490`'s `ST0` through `_ftol2`.
fn condition_value(e: &mut Engine, item: u32) -> u32 {
    let value = e.call(CONDITION_VALUE, &args![item]).f64();
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    crt::low_word(whole)
}

/// A string setting's text (`00403df0`).
fn setting(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    )
}

// Typed from 005ebac0
/// `BGSPerk::BuildDescriptionString` (Xbox PDB, `thiscall`, `RET 8`: the buffer and its size),
/// with a 0x80-byte stack work buffer:
/// - the heading: `"%s: %s %d"` with the perk's and the ranks' labels and the rank count when it is
///   above 1, else `"%s: "` with the perk's label (a short heading);
/// - the requirements, over the condition items at index 0, then index `i + 1` while `i` steps by
///   2 (the exe's loop adds 1 to its index twice per item): an actor value test (function 0x1ef)
///   whose value (the item's first parameter) is not 0x17 and has an abbreviation gives the
///   abbreviation, the comparison (`" "`, `" < "` for operators 4 and 5) and the comparison value
///   plus an adjustment (-1 for operator 2, +1 for 5), skipped when that sum is 0, followed by
///   `" %s "` with the "or" label when the item's or flag is set and an item follows, `", "` when an
///   item follows; a location test (0x1c1) gives the location's name with `" %d"` of its second
///   parameter when that is above 0, and nothing new in the work buffer without a location (its
///   last contents are appended again); any other item lists nothing but counts as listed (no
///   `"--"`), with the `", "` after a long heading at index 0; the first item listed after a long
///   heading is preceded by `", "`;
/// - `"--"` when nothing was listed, `"\n\n"`, `"%s: %d\n\n"` with the level's label and the level,
///   then the description's text (its slot +0x10 with 0 and `DESC`).
pub fn build_description(e: &mut Engine, this: u32, buffer: u32, size: u32) {
    let conditions = this.wrapping_add(PERK_CONDITIONS);
    e.with_stack(WORK_FRAME, |e, work| {
        let work = work.addr();
        let mut short_heading = false;
        let mut item = condition_item(e, conditions, 0);
        let ranks = u32::from(e.mem.u8(this.wrapping_add(RANKS)));
        if ranks > 1 {
            let ranks_label = setting(e, RANKS_LABEL);
            let perk_label = setting(e, PERK_LABEL);
            e.call(
                FORMAT,
                &args![buffer, size, HEADING_RANKS, perk_label, ranks_label, ranks],
            );
        } else {
            let perk_label = setting(e, PERK_LABEL);
            e.call(FORMAT, &args![buffer, size, HEADING, perk_label]);
            short_heading = true;
        }
        let separate = |e: &mut Engine, index: u32| {
            if index == 0 && !short_heading {
                e.call(APPEND, &args![buffer, size, SEPARATOR]);
            }
        };
        let mut listed = false;
        let mut index = 0u32;
        while item != 0 {
            if typed_call!(FAMILY, 0x005e_b680, condition_function(e, item)) == FUNCTION_ACTOR_VALUE
            {
                let data = condition_data(e, item);
                let actor_value = e.mem.u32(data.wrapping_add(4));
                let mut comparison = COMPARISON;
                let mut adjustment = 0u32;
                match e.call(CONDITION_OPERATOR, &args![item]).u32() {
                    2 => adjustment = u32::MAX,
                    4 => comparison = COMPARISON_LESS,
                    5 => {
                        comparison = COMPARISON_LESS;
                        adjustment = 1;
                    }
                    _ => {}
                }
                if actor_value != SKIPPED_ACTOR_VALUE
                    && e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32() != 0
                {
                    if condition_value(e, item).wrapping_add(adjustment) == 0 {
                        index = index.wrapping_add(1);
                        item = condition_item(e, conditions, index);
                        index = index.wrapping_add(1);
                        continue;
                    }
                    listed = true;
                    separate(e, index);
                    let next = index.wrapping_add(1);
                    if e.call(CONDITION_OR, &args![item]).bool()
                        && condition_item(e, conditions, next) != 0
                    {
                        let joiner = setting(e, OR_LABEL);
                        let value = condition_value(e, item).wrapping_add(adjustment);
                        let abbreviation =
                            e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32();
                        e.call(
                            FORMAT,
                            &args![
                                work,
                                WORK_SIZE,
                                VALUE_JOINED,
                                abbreviation,
                                comparison,
                                value,
                                joiner
                            ],
                        );
                    } else {
                        let format = if condition_item(e, conditions, next) != 0 {
                            VALUE_FOLLOWED
                        } else {
                            VALUE_LAST
                        };
                        let value = condition_value(e, item).wrapping_add(adjustment);
                        let abbreviation =
                            e.call(ACTOR_VALUE_ABBREVIATION, &args![actor_value]).u32();
                        e.call(
                            FORMAT,
                            &args![work, WORK_SIZE, format, abbreviation, comparison, value],
                        );
                    }
                    e.call(APPEND, &args![buffer, size, work]);
                }
            } else if typed_call!(FAMILY, 0x005e_b680, condition_function(e, item))
                == FUNCTION_LOCATION
            {
                listed = true;
                separate(e, index);
                let data = condition_data(e, item);
                let location = e.mem.u32(data.wrapping_add(4));
                let number = e.mem.u32(data.wrapping_add(8));
                if location != 0 && number > 0 {
                    let name = e
                        .call(STRING_TEXT, &args![location.wrapping_add(LOCATION_NAME)])
                        .u32();
                    e.call(
                        FORMAT,
                        &args![work, WORK_SIZE, LOCATION_NUMBERED, name, number],
                    );
                } else if location != 0 {
                    let name = e
                        .call(STRING_TEXT, &args![location.wrapping_add(LOCATION_NAME)])
                        .u32();
                    e.call(FORMAT, &args![work, WORK_SIZE, LOCATION, name]);
                }
                e.call(APPEND, &args![buffer, size, work]);
            } else {
                listed = true;
                separate(e, index);
            }
            index = index.wrapping_add(1);
            item = condition_item(e, conditions, index);
            index = index.wrapping_add(1);
        }
        if !listed {
            e.call(APPEND, &args![buffer, size, NOTHING_LISTED]);
        }
        e.call(APPEND, &args![buffer, size, PARAGRAPH]);
        let level = u32::from(e.mem.u8(this.wrapping_add(LEVEL)));
        let level_label = setting(e, LEVEL_LABEL);
        e.call(
            FORMAT,
            &args![work, WORK_SIZE, LEVEL_LINE, level_label, level],
        );
        e.call(APPEND, &args![buffer, size, work]);
        let text = e
            .vcall(
                this.wrapping_add(DESCRIPTION),
                SLOT_DESCRIPTION_TEXT,
                &args![0u32, CHUNK_DESC],
            )
            .u32();
        e.call(APPEND, &args![buffer, size, text]);
    });
}
