//! The `ScriptLocals`, `Script` and save/load functions of `engine-fallout-script`'s
//! `tesscript.rs` (`005a8b80` to `005acc90`), typed as members of the scripts family: the locals'
//! constructor, destructors and reset, their lookup and save/load in both save formats, the
//! script form's constructor and destructors and its copy, the four pending-reference lists,
//! `Script::Init` and `InitItem`, the script record's load and save, the variable copies, and the
//! parameter reader's numeric id helpers.
//!
//! A body is `thiscall` or `cdecl` as the translation says. Callees stay by address except the
//! family's own typed ones, which go through `typed_call!`; the `leaf` family's small accessors
//! are typed calls too, as the translation makes them.
//!
//! **Threads and floats.** The code runs where scripts run, on the main thread or an AI thread
//! (the family says `Threads::Both`). The values stored in doubles are x87 stores: they quiet a
//! signalling NaN ([`x87_local_value`]), as the translation does.

use super::run::{list_is_empty, list_item, list_next};
use super::FAMILY;
use crate::image;
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

image! {
    /// `ScriptLocals` (Xbox PDB), 0x14 bytes: the variables and the action flags of one running
    /// script instance.
    pub struct ScriptLocals / ScriptLocalsImage: 0x14 {
        /// `m_pMasterScript` (Xbox PDB): the `Script` it belongs to.
        0x00 m_pMasterScript: u32,
        /// `m_cFlags` (Xbox PDB).
        0x04 m_cFlags: u8,
        0x05 unknown_05: [u8; 3],
        /// `m_pActionList` (Xbox PDB): `BSSimpleList<ACTION_OBJECT *> *`.
        0x08 m_pActionList: u32,
        /// `m_pLocalList` (Xbox PDB): `BSSimpleList<SCRIPT_LOCAL *> *`.
        0x0c m_pLocalList: u32,
        /// `m_pScriptEffectData` (Xbox PDB): `SCRIPT_EFFECT_DATA *` (8 bytes).
        0x10 m_pScriptEffectData: u32,
    }

    /// `ACTION_OBJECT` (Xbox PDB), 8 bytes: a form and its action flags.
    pub struct ActionObject / ActionObjectImage: 0x08 {
        /// `pForm` (Xbox PDB).
        0x00 pForm: u32,
        /// `iFlags` (Xbox PDB).
        0x04 iFlags: u32,
    }

    /// `SCRIPT_LOCAL` (Xbox PDB), 0x18 bytes: one script variable.
    pub struct ScriptLocal / ScriptLocalImage: 0x18 {
        /// `uiID` (Xbox PDB).
        0x00 uiID: u32,
        0x04 unknown_04: [u8; 4],
        /// `fValue` (Xbox PDB).
        0x08 fValue: f64,
        /// `bIsInteger` (Xbox PDB).
        0x10 bIsInteger: bool,
        0x11 unknown_11: [u8; 7],
    }

    /// `SCRIPT_REFERENCED_OBJECT` (Xbox PDB), 0x10 bytes.
    pub struct ScriptReferencedObject / ScriptReferencedObjectImage: 0x10 {
        0x00 editor_id: [u8; 8],
        /// The form, at +8.
        0x08 form: u32,
        /// `uiVariableID` (Xbox PDB).
        0x0c uiVariableID: u32,
    }

    /// `SCRIPT_HEADER` (Xbox PDB), 0x14 bytes.
    pub struct ScriptHeader / ScriptHeaderImage: 0x14 {
        /// `variableCount` (Xbox PDB).
        0x00 variableCount: u32,
        /// `refObjectCount` (Xbox PDB).
        0x04 refObjectCount: u32,
        /// `dataSize` (Xbox PDB).
        0x08 dataSize: u32,
        /// `m_uiLastID` (Xbox PDB).
        0x0c m_uiLastID: u32,
        /// `bIsQuestScript` (Xbox PDB).
        0x10 bIsQuestScript: bool,
        /// `bIsMagicEffectScript` (Xbox PDB).
        0x11 bIsMagicEffectScript: bool,
        /// `bIsCompiled` (Xbox PDB).
        0x12 bIsCompiled: bool,
        0x13 unknown_13: u8,
    }

    /// `Script` (Xbox PDB), 0x54 bytes on PC.
    pub struct Script / ScriptImage: 0x54 {
        0x00 vtable: u32,
        /// The `TESForm` base, 0x14 bytes.
        0x04 form: [u8; 0x14],
        /// `m_header` (Xbox PDB).
        0x18 m_header: ScriptHeader = [u8; 0x14],
        /// `m_text` (Xbox PDB).
        0x2c m_text: u32,
        /// `m_data` (Xbox PDB).
        0x30 m_data: u32,
        /// `fProfilerTimer` (Xbox PDB).
        0x34 fProfilerTimer: f32,
        /// `fQuestScriptDelay` (Xbox PDB).
        0x38 fQuestScriptDelay: f32,
        /// `fQuestScriptGetSecondsBuffer` (Xbox PDB).
        0x3c fQuestScriptGetSecondsBuffer: f32,
        /// `pOwnerQuest` (Xbox PDB).
        0x40 pOwnerQuest: u32,
        /// `listRefObjects` (Xbox PDB): a `BSSimpleList` embedded here.
        0x44 listRefObjects: [u8; 8],
        /// `listVariables` (Xbox PDB): a `BSSimpleList` embedded here.
        0x4c listVariables: [u8; 8],
    }

    /// `ScriptCompileData` (Xbox PDB), 0x58 bytes: the output of the script compiler that
    /// `Script::Init` takes.
    pub struct ScriptCompileData / ScriptCompileDataImage: 0x58 {
        0x00 unknown_00: [u8; 0xc],
        /// `cScriptName` (Xbox PDB): a `BSStringT<char>`.
        0x0c cScriptName: [u8; 8],
        0x14 unknown_14: [u8; 0xc],
        /// `pOutput` (Xbox PDB): the compiled bytes.
        0x20 pOutput: u32,
        0x24 unknown_24: u32,
        /// `header` (Xbox PDB).
        0x28 header: ScriptHeader = [u8; 0x14],
        /// `listVariables` (Xbox PDB): a `BSSimpleList` embedded here.
        0x3c listVariables: [u8; 8],
        /// `listRefObjects` (Xbox PDB): a `BSSimpleList` embedded here.
        0x44 listRefObjects: [u8; 8],
        0x4c unknown_4c: [u8; 0xc],
    }
}

// ---- Callees, by exe address ---------------------------------------------------------------

/// `operator new(size)` and `operator delete(block)` (`cdecl`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `memset(ptr, value, size)` (`cdecl`) and `memcpy(dest, source, size)`.
const MEMSET: u32 = 0x0040_3d30;
const MEMCPY: u32 = 0x0040_1460;
/// `BSSimpleList` accessors: the item word at the head (`006815c0` through the leaf family),
/// remove the head item, add at the head and the tail, remove an item, contains, clear, count,
/// construct, destruct, deleting destruct.
const LIST_POP_FIRST: u32 = 0x0063_f7b0;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTRUCT: u32 = 0x0046_ffb0;
const LIST_DELETE: u32 = 0x0047_02f0;
/// `005d43c0(script)` and `005d43e0(script)`: the addresses of a script's two embedded lists,
/// `listRefObjects` (+0x44) and `listVariables` (+0x4C).
const SCRIPT_REF_OBJECT_LIST: u32 = 0x005d_43c0;
const SCRIPT_VARIABLE_LIST: u32 = 0x005d_43e0;

// ---- Logging, saving and loading --------------------------------------------------------------

/// `Error(format, ...)` (Xbox PDB, `cdecl`, varargs) and the log `005b5e40(format, ...)`.
const ERROR_LOG: u32 = 0x0040_fbe0;
const SCRIPT_LOG: u32 = 0x005b_5e40;
/// The save/load game object's global and the object `00408d60` turns into the byte that says
/// "log the save sizes".
const SAVE_LOAD_GAME_GLOBAL: u32 = 0x011d_e45c;
const SAVE_SIZE_LOG_OBJECT: u32 = 0x011d_e4e8;
const FLAG_BYTE_ADDRESS: u32 = 0x0040_8d60;
/// `TESSaveLoadGame` methods on the global (`this` first).
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const SAVE_FILE_VERSION: u32 = 0x008d_f040;
const STREAM_POSITION: u32 = 0x0082_5c00;
const LOADING_FORM_HEADER: u32 = 0x004f_d3c0;
const SAVING_FORM_HEADER: u32 = 0x004f_d3e0;
const STREAM_WRITE: u32 = 0x0085_79b0;
const STREAM_SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const STREAM_READ: u32 = 0x0085_79e0;
const STREAM_LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
/// `LookupFormByID(id)` (`cdecl`).
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
/// `BGSSaveGameBuffer` methods (`this` the buffer).
const BUFFER_START_SIZED_VALUE: u32 = 0x0086_5f20;
const BUFFER_SAVE_SIZED_VALUE: u32 = 0x0086_5ff0;
const BUFFER_SAVE_FORM_ID_OV2: u32 = 0x0086_5df0;
const BUFFER_SAVE_FORM_ID: u32 = 0x0086_5db0;
const BUFFER_SAVE_BYTES: u32 = 0x0086_5e50;
/// `BGSLoadGameBuffer` methods.
const BUFFER_LOAD_SIZED_VALUE: u32 = 0x0086_4a60;
const BUFFER_LOAD_FORM_ID_OV2: u32 = 0x0086_48e0;
const BUFFER_LOAD_BYTES: u32 = 0x0086_4980;
/// `Script::PutNumericIDInDouble(&id, &double)` (`005acc70`) and its inverse (`005acc90`).
const PUT_NUMERIC_ID_IN_DOUBLE: u32 = 0x005a_cc70;
const GET_NUMERIC_ID_FROM_DOUBLE: u32 = 0x005a_cc90;
/// `ScriptRunManager::Instance()` and `InitActionList(master, count, locals)`.
const SCRIPT_RUN_MANAGER_INSTANCE: u32 = 0x005e_24d0;
const SCRIPT_RUN_MANAGER_INIT_ACTION_LIST: u32 = 0x005e_2730;
/// `005ac020(script)`: builds the variable list of a script.
const SCRIPT_BUILD_LOCALS: u32 = 0x005a_c020;
/// The critical section that guards the pending reference lists and its enter/leave.
const SCRIPT_REF_LIST_CRITICAL_SECTION: u32 = 0x011c_acf8;
const CRITICAL_SECTION_ENTER: u32 = 0x0045_38a0;
const CRITICAL_SECTION_LEAVE: u32 = 0x0045_38c0;
/// The pending reference lists (module notes of the translation).
const REFERENCES_TO_ENABLE: u32 = 0x011c_aca8;
const REFERENCES_TO_DISABLE: u32 = 0x011c_ac98;
const REFERENCES_TO_DELETE: u32 = 0x011c_acb8;
const REFERENCES_TO_FADE_DISABLE: u32 = 0x011c_ace8;
/// `__RTDynamicCast(object, 0, source type, target type, 0)`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors the cast in `SetVariable` uses.
const RTTI_SOURCE_FORM: u32 = 0x0118_3028;
const RTTI_TARGET_REFERENCE: u32 = 0x0118_41cc;

/// The source file string the unit's messages report (`01036d58`).
const SOURCE_FILE: u32 = 0x0103_6d58;
/// `GetSaveSize()` and `SaveGame()` messages: without and with the form being saved.
const FORMAT_SAVE_SIZE_PLAIN: u32 = 0x0101_2c78;
const FORMAT_SAVE_SIZE_FORM: u32 = 0x0101_2cb0;
const FORMAT_SAVE_PLAIN: u32 = 0x0101_536c;
const FORMAT_SAVE_FORM: u32 = 0x0101_53a0;
const FORMAT_BLOCK_TOO_LARGE: u32 = 0x0101_5318;
/// `LoadGame` block header errors and buffer overrun/underrun messages.
const FORMAT_BLOCK_HEADER_PLAIN: u32 = 0x0101_56a8;
const FORMAT_BLOCK_HEADER_FORM: u32 = 0x0101_5718;
const FORMAT_OVERRUN_PLAIN: u32 = 0x0101_54a0;
const FORMAT_UNDERRUN_PLAIN: u32 = 0x0101_5440;
const FORMAT_OVERRUN_FORM: u32 = 0x0101_5588;
const FORMAT_UNDERRUN_FORM: u32 = 0x0101_5500;
/// `"BLOK"` as a little-endian word: the marker that starts a save block.
const BLOCK_MARKER: u32 = 0x424c_4f4b;

/// Fields of the TLS block this unit uses.
const TLS_LAST_VARIABLE: u32 = 0x270;
const TLS_LAST_VARIABLE_ID: u32 = 0x274;
const TLS_LAST_LOCALS: u32 = 0x278;
const TLS_LAST_REF_SEARCH_SCRIPT: u32 = 0x288;

// ---- Small helpers ----------------------------------------------------------------------------

fn new_block(e: &mut Engine, size: u32) -> u32 {
    e.call(OPERATOR_NEW, &args![size]).u32()
}

/// `new BSSimpleList` (8 bytes): the block is constructed unless the allocation failed.
fn new_list(e: &mut Engine) -> u32 {
    let block = new_block(e, 8);
    if block != 0 {
        e.call(LIST_CONSTRUCT, &args![block]).u32()
    } else {
        0
    }
}

fn save_load_game(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME_GLOBAL)
}

fn use_save_game_blocks(e: &mut Engine) -> bool {
    let save_load = save_load_game(e);
    e.call(USE_SAVE_GAME_BLOCKS, &args![save_load]).bool()
}

fn file_version(e: &mut Engine) -> u8 {
    let save_load = save_load_game(e);
    e.call(SAVE_FILE_VERSION, &args![save_load]).u8()
}

fn stream_position(e: &mut Engine) -> u32 {
    let save_load = save_load_game(e);
    e.call(STREAM_POSITION, &args![save_load]).u32()
}

fn stream_write(e: &mut Engine, data: u32, size: u32) {
    let save_load = save_load_game(e);
    e.call(STREAM_WRITE, &args![save_load, data, size]);
}

fn stream_read(e: &mut Engine, data: u32, size: u32) {
    let save_load = save_load_game(e);
    e.call(STREAM_READ, &args![save_load, data, size]);
}

/// Whether the "log the save sizes" byte is set.
fn save_size_logging(e: &mut Engine) -> bool {
    let flag = e
        .call(FLAG_BYTE_ADDRESS, &args![SAVE_SIZE_LOG_OBJECT])
        .u32();
    e.mem.u8(flag) != 0
}

/// The type name of a form (virtual slot `+0x130`, no arguments).
fn form_type_name(e: &mut Engine, form: u32) -> u32 {
    e.vcall(form, 0x130, &args![]).u32()
}

/// The FLD/FSTP double stores of PC 005ac150 and 005a9290 quiet signaling NaNs while retaining
/// their sign and payload (masked x87 exceptions).
/// The low 16 bits of a word, what a 16-bit store keeps.
#[inline]
fn low_u16(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

fn x87_local_value(value: f64) -> f64 {
    let bits = value.to_bits();
    let nan =
        bits & 0x7ff0_0000_0000_0000 == 0x7ff0_0000_0000_0000 && bits & 0x000f_ffff_ffff_ffff != 0;
    f64::from_bits(if nan {
        bits | 0x0008_0000_0000_0000
    } else {
        bits
    })
}

// ---- ScriptLocals ----------------------------------------------------------------------------

/// Empties and deletes one of the two lists a `ScriptLocals` owns.
fn free_item_list(e: &mut Engine, this: Ptr<ScriptLocals>, field: Field<ScriptLocals, u32>) {
    if e.get(this, field) == 0 {
        return;
    }
    loop {
        let list = e.get(this, field);
        let item = list_item(e, list);
        if item == 0 {
            break;
        }
        e.call(LIST_POP_FIRST, &args![list]);
        e.call(OPERATOR_DELETE, &args![item]);
    }
    let list = e.get(this, field);
    if list != 0 {
        e.call(LIST_DELETE, &args![list, 1u32]);
    }
    e.set(this, field, 0);
}

// Typed from 005a8b80
/// Constructs `ScriptLocals`: clears its twenty bytes through the game's memset, then
/// explicitly clears the master script and effect data.
pub fn script_locals_construct(e: &mut Engine, this: Ptr<ScriptLocals>) -> Ptr<ScriptLocals> {
    e.call(MEMSET, &args![this, 0u32, 0x14u32]);
    e.set(this, ScriptLocals::m_pMasterScript, 0);
    e.set(this, ScriptLocals::m_pScriptEffectData, 0);
    this
}

// Typed from 005a8bc0
/// The destructor body of `ScriptLocals`: empties the action list and the variable list and
/// frees the script effect data.
pub fn fn_005a8bc0(e: &mut Engine, this: Ptr<ScriptLocals>) {
    typed_call!(FAMILY, 0x005a_8c00, fn_005a8c00(e, this));
    typed_call!(FAMILY, 0x005a_8c90, fn_005a8c90(e, this));
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    if effect_data != 0 {
        e.call(OPERATOR_DELETE, &args![effect_data]);
    }
}

// Typed from 005a8c00
/// Frees every `ACTION_OBJECT` and the action list.
pub fn fn_005a8c00(e: &mut Engine, this: Ptr<ScriptLocals>) {
    free_item_list(e, this, ScriptLocals::m_pActionList);
}

// Typed from 005a8c90
/// Frees every `SCRIPT_LOCAL` and the variable list.
pub fn fn_005a8c90(e: &mut Engine, this: Ptr<ScriptLocals>) {
    free_item_list(e, this, ScriptLocals::m_pLocalList);
}

// Typed from 005a8f40
/// Replaces the action list with a copy of the action list of `source` (an object whose +8 word
/// is an action list): each `ACTION_OBJECT` is copied (form and flags) and appended; the new list
/// is created on the first item.
pub fn fn_005a8f40(e: &mut Engine, this: Ptr<ScriptLocals>, source: u32) {
    if e.get(this, ScriptLocals::m_pActionList) != 0 {
        typed_call!(FAMILY, 0x005a_8c00, fn_005a8c00(e, this));
    }
    if source == 0 {
        return;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, source));
    if node == 0 || list_is_empty(e, node) {
        return;
    }
    let mut destination = e.get(this, ScriptLocals::m_pActionList);
    while node != 0 {
        let original = list_item(e, node);
        if original == 0 {
            break;
        }
        let copy = new_block(e, 8);
        let form = e.mem.u32(original);
        let flags = e.mem.u32(original + 4);
        e.mem.set_u32(copy, form);
        e.mem.set_u32(copy + 4, flags);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), copy);
            if destination == 0 {
                let list = new_list(e);
                e.set(this, ScriptLocals::m_pActionList, list);
                e.call(LIST_ADD_HEAD, &args![list, slot]);
                destination = e.get(this, ScriptLocals::m_pActionList);
            } else {
                e.call(LIST_ADD_TAIL, &args![destination, slot]);
                destination = list_next(e, destination);
            }
        });
        node = list_next(e, node);
    }
}

// Typed from 005a9460
/// The word at +0x1C4 of the save/load game object: the name of the file being loaded.
pub fn fn_005a9460(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x1c4)
}

// Typed from 005a9480
/// Whether one of the master script's referenced objects has the variable id `variable_id`.
pub fn fn_005a9480(e: &mut Engine, this: Ptr<ScriptLocals>, variable_id: u32) -> bool {
    let master = e.get(this, ScriptLocals::m_pMasterScript);
    if master == 0 {
        return false;
    }
    let mut node = e.call(SCRIPT_REF_OBJECT_LIST, &args![master]).u32();
    while node != 0 {
        let object = list_item(e, node);
        if object == 0 {
            break;
        }
        if e.mem.u32(object + 0xc) == variable_id {
            return true;
        }
        node = list_next(e, node);
    }
    false
}

/// Logs a save size message with the form being saved.
fn log_saved_size(e: &mut Engine, header: u32, size: u32, line: u32, formats: (u32, u32)) {
    if header != 0 {
        let header_id = e.mem.u32(header);
        let form = e.call(LOOKUP_FORM_BY_ID, &args![header_id]).u32();
        let flags = e.mem.u32(header + 5);
        let name = form_type_name(e, form);
        e.call(
            ERROR_LOG,
            &args![formats.0, size, header_id, name, flags, line, SOURCE_FILE],
        );
    } else {
        e.call(ERROR_LOG, &args![formats.1, size, line, SOURCE_FILE]);
    }
}

// Typed from 005a94f0
/// The size in bytes (a 16-bit count) the old save format needs for these locals.
pub fn fn_005a94f0(e: &mut Engine, this: Ptr<ScriptLocals>) -> u16 {
    let mut size: u16 = 0;
    if use_save_game_blocks(e) {
        size = size.wrapping_add(6);
    }
    size = size.wrapping_add(2);
    let mut node = e.get(this, ScriptLocals::m_pLocalList);
    while node != 0 {
        let variable = list_item(e, node);
        if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
            let id = e.mem.u32(variable);
            if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                size = size.wrapping_add(8);
            } else {
                size = size.wrapping_add(0xc);
            }
        }
        node = list_next(e, node);
    }
    size = size.wrapping_add(1);
    if e.get(this, ScriptLocals::m_pScriptEffectData) != 0 {
        size = size.wrapping_add(8);
    }
    if save_size_logging(e) {
        let save_load = save_load_game(e);
        let header = e.call(SAVING_FORM_HEADER, &args![save_load]).u32();
        log_saved_size(
            e,
            header,
            u32::from(size),
            0x27e,
            (FORMAT_SAVE_SIZE_FORM, FORMAT_SAVE_SIZE_PLAIN),
        );
    }
    size
}

// Typed from 005a9670
/// Writes the locals in the old save format straight to the save/load game stream.
pub fn fn_005a9670(e: &mut Engine, this: Ptr<ScriptLocals>) {
    e.with_stack(0x20, |e, frame| old_save_body(e, this, frame.addr()));
}

fn old_save_body(e: &mut Engine, this: Ptr<ScriptLocals>, frame: u32) {
    let marker = frame;
    let block_size = frame + 4;
    let count = frame + 8;
    let id_word = frame + 0xc;
    let numeric = frame + 0x10;
    let flag = frame + 0x14;
    let mut block_position = 0u32;
    let mut start = stream_position(e);
    if save_size_logging(e) {
        start = stream_position(e);
    }
    if use_save_game_blocks(e) {
        e.mem.set_u32(marker, BLOCK_MARKER);
        stream_write(e, marker, 4);
        block_position = stream_position(e);
        stream_write(e, block_size, 2);
    }
    e.mem.set_u16(count, 0);
    let count_position = stream_position(e);
    stream_write(e, count, 2);
    let mut node = e.get(this, ScriptLocals::m_pLocalList);
    while node != 0 {
        let variable = list_item(e, node);
        if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
            let id = e.mem.u32(variable);
            if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                e.mem.set_u32(numeric, 0);
                e.call(GET_NUMERIC_ID_FROM_DOUBLE, &args![numeric, variable + 8]);
                e.mem.set_u32(id_word, id | 0x8000_0000);
                stream_write(e, id_word, 4);
                let save_load = save_load_game(e);
                e.call(STREAM_SAVE_NUMERIC_ID, &args![save_load, numeric, 4u32]);
            } else {
                stream_write(e, variable, 4);
                stream_write(e, variable + 8, 8);
            }
            let saved = e.mem.u16(count);
            e.mem.set_u16(count, saved.wrapping_add(1));
        }
        node = list_next(e, node);
    }
    let saved = e.mem.u16(count);
    e.mem.set_u16(count_position, saved);
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    e.mem.set_u8(flag, u8::from(effect_data != 0));
    stream_write(e, flag, 1);
    if effect_data != 0 {
        stream_write(e, effect_data, 8);
    }
    if save_size_logging(e) {
        let end = stream_position(e);
        let save_load = save_load_game(e);
        let header = e.call(SAVING_FORM_HEADER, &args![save_load]).u32();
        log_saved_size(
            e,
            header,
            end.wrapping_sub(start),
            0x2b6,
            (FORMAT_SAVE_FORM, FORMAT_SAVE_PLAIN),
        );
    }
    if use_save_game_blocks(e) {
        let end = stream_position(e);
        if end > block_position.wrapping_add(0xffff) {
            e.call(
                SCRIPT_LOG,
                &args![FORMAT_BLOCK_TOO_LARGE, SOURCE_FILE, 0x2b6u32],
            );
        }
        e.mem
            .set_u16(block_position, low_u16(end.wrapping_sub(block_position)));
    }
}

/// Logs a load error with the form being loaded.
fn log_loading_form(
    e: &mut Engine,
    header: u32,
    form: u32,
    leading: &[u32],
    line: u32,
    formats: (u32, u32),
) {
    let mut words: Vec<u32> = Vec::new();
    if header != 0 {
        let flags = e.mem.u32(header + 5);
        let version = u32::from(e.mem.u8(header + 9));
        let header_id = e.mem.u32(header);
        let name = form_type_name(e, form);
        words.push(formats.0);
        words.extend_from_slice(leading);
        words.extend_from_slice(&[SOURCE_FILE, line, header_id, name, version, flags]);
    } else {
        let version = u32::from(file_version(e));
        words.push(formats.1);
        words.extend_from_slice(leading);
        words.extend_from_slice(&[SOURCE_FILE, line, version]);
    }
    e.call(SCRIPT_LOG, &words);
}

/// The header of the form being loaded and the form it names.
fn loading_form(e: &mut Engine) -> (u32, u32) {
    let save_load = save_load_game(e);
    let header = e.call(LOADING_FORM_HEADER, &args![save_load]).u32();
    let form = if header != 0 {
        let header_id = e.mem.u32(header);
        e.call(LOOKUP_FORM_BY_ID, &args![header_id]).u32()
    } else {
        0
    };
    (header, form)
}

// Typed from 005a9950
/// Reads the locals in the old save format, calling `SetVariable` for each saved variable.
pub fn fn_005a9950(e: &mut Engine, this: Ptr<ScriptLocals>) {
    e.with_stack(0x20, |e, frame| old_load_body(e, this, frame.addr()));
}

fn old_load_body(e: &mut Engine, this: Ptr<ScriptLocals>, frame: u32) {
    let marker = frame;
    let block_size = frame + 4;
    let count = frame + 8;
    let id_word = frame + 0xc;
    let value = frame + 0x10;
    let numeric = frame + 0x18;
    let flag = frame + 0x1c;
    let mut block_start = 0u32;
    if use_save_game_blocks(e) {
        stream_read(e, marker, 4);
        if e.mem.u32(marker) != BLOCK_MARKER {
            let (header, form) = loading_form(e);
            log_loading_form(
                e,
                header,
                form,
                &[],
                0x2bc,
                (FORMAT_BLOCK_HEADER_FORM, FORMAT_BLOCK_HEADER_PLAIN),
            );
        }
        block_start = stream_position(e);
        stream_read(e, block_size, 2);
    }
    stream_read(e, count, 2);
    let total = i32::from(e.mem.u16(count));
    let mut index = 0i32;
    while index < total {
        e.mem.set_u32(id_word, 0);
        e.mem.set_f64(value, 0.0);
        if file_version(e) >= 0x75 {
            stream_read(e, id_word, 4);
            if e.mem.u32(id_word) & 0x8000_0000 != 0 {
                let id = e.mem.u32(id_word) & 0x7fff_ffff;
                e.mem.set_u32(id_word, id);
                let save_load = save_load_game(e);
                e.call(STREAM_LOAD_NUMERIC_ID, &args![save_load, numeric, 4u32]);
                e.call(PUT_NUMERIC_ID_IN_DOUBLE, &args![numeric, value]);
            } else {
                stream_read(e, value, 8);
            }
        }
        if file_version(e) < 0x75 {
            stream_read(e, id_word, 4);
            stream_read(e, value, 8);
        }
        let id = e.mem.u32(id_word);
        let variable = e.mem.f64(value);
        e.call(0x005a_9290, &args![this, id, variable]);
        index += 1;
    }
    stream_read(e, flag, 1);
    if e.mem.u8(flag) != 0 {
        let effect_data = new_block(e, 8);
        e.set(this, ScriptLocals::m_pScriptEffectData, effect_data);
        stream_read(e, effect_data, 8);
    }
    if use_save_game_blocks(e) {
        let current = stream_position(e);
        let (header, form) = loading_form(e);
        let expected = u32::from(e.mem.u16(block_size)).wrapping_add(block_start);
        if current > expected {
            log_loading_form(
                e,
                header,
                form,
                &[current - expected],
                0x2eb,
                (FORMAT_OVERRUN_FORM, FORMAT_OVERRUN_PLAIN),
            );
        } else if current < expected {
            log_loading_form(
                e,
                header,
                form,
                &[expected - current],
                0x2eb,
                (FORMAT_UNDERRUN_FORM, FORMAT_UNDERRUN_PLAIN),
            );
        }
    }
}

// Typed from 005a9d00
/// Resets the locals: frees the variable list, clears every action flag, rebuilds the variable
/// list from the master script (when there is one) and frees the effect data.
pub fn fn_005a9d00(e: &mut Engine, this: Ptr<ScriptLocals>) {
    typed_call!(FAMILY, 0x005a_8c90, fn_005a8c90(e, this));
    e.call(0x005a_8ea0, &args![this]);
    let master = e.get(this, ScriptLocals::m_pMasterScript);
    if master != 0 {
        let list = e.call(SCRIPT_BUILD_LOCALS, &args![master]).u32();
        e.set(this, ScriptLocals::m_pLocalList, list);
    }
    let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
    if effect_data != 0 {
        e.call(OPERATOR_DELETE, &args![effect_data]);
    }
    e.set(this, ScriptLocals::m_pScriptEffectData, 0);
}

// Typed from 005a9d60
/// Clears the cache of the last variable lookup (locals 0, id `0xFFFFFFFF`, variable 0).
pub fn fn_005a9d60(e: &mut Engine) {
    let tls = e.tls();
    e.mem.set_u32(tls + TLS_LAST_LOCALS, 0);
    e.mem.set_u32(tls + TLS_LAST_VARIABLE_ID, 0xffff_ffff);
    e.mem.set_u32(tls + TLS_LAST_VARIABLE, 0);
}

// Typed from 005a9db0
/// `ScriptLocals::SaveGame`: writes the locals into a `BGSSaveGameBuffer`.
pub fn script_locals_save_game(e: &mut Engine, this: Ptr<ScriptLocals>, buffer: Ptr) {
    e.with_stack(0x10, |e, frame| {
        let id_word = frame.addr();
        let numeric = frame.addr() + 4;
        let flag = frame.addr() + 8;
        let mut count = 0u32;
        let position = e.call(BUFFER_START_SIZED_VALUE, &args![buffer]).u32();
        let mut node = e.get(this, ScriptLocals::m_pLocalList);
        while node != 0 {
            let variable = list_item(e, node);
            if variable != 0 && e.mem.f64(variable + 8) != 0.0 {
                let id = e.mem.u32(variable);
                if typed_call!(FAMILY, 0x005a_9480, fn_005a9480(e, this, id)) {
                    e.mem.set_u32(numeric, 0);
                    e.call(GET_NUMERIC_ID_FROM_DOUBLE, &args![numeric, variable + 8]);
                    // PC 005a9e37 reloads the ID after the conversion helper.
                    e.mem.set_u32(id_word, e.mem.u32(variable) | 0x8000_0000);
                    e.call(BUFFER_SAVE_BYTES, &args![buffer, id_word, 4u32, 0u32]);
                    let form_id = e.mem.u32(numeric);
                    e.call(BUFFER_SAVE_FORM_ID, &args![buffer, form_id, 0u32]);
                } else {
                    e.call(BUFFER_SAVE_BYTES, &args![buffer, variable, 4u32, 0u32]);
                    e.call(BUFFER_SAVE_BYTES, &args![buffer, variable + 8, 8u32, 0u32]);
                }
                count += 1;
            }
            node = list_next(e, node);
        }
        e.call(BUFFER_SAVE_SIZED_VALUE, &args![buffer, count, position]);
        let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
        e.mem.set_u8(flag, u8::from(effect_data != 0));
        e.call(BUFFER_SAVE_BYTES, &args![buffer, flag, 1u32, 0u32]);
        // PC 005a9ece tests the live stack byte, then reloads the pointer.
        if e.mem.u8(flag) != 0 {
            let effect_data = e.get(this, ScriptLocals::m_pScriptEffectData);
            e.call(BUFFER_SAVE_BYTES, &args![buffer, effect_data, 8u32, 0u32]);
        }
        let any_form_flag = e.call(0x005a_8ef0, &args![this, 0u32, 0x1000u32]).bool();
        e.mem.set_u8(flag, u8::from(any_form_flag));
        e.call(BUFFER_SAVE_BYTES, &args![buffer, flag, 1u32, 0u32]);
    });
}

// Typed from 005a9f20
/// `ScriptLocals::LoadGame`: reads what `script_locals_save_game` wrote from a
/// `BGSLoadGameBuffer`.
pub fn script_locals_load_game(e: &mut Engine, this: Ptr<ScriptLocals>, buffer: Ptr) {
    e.with_stack(0x20, |e, frame| {
        let id_word = frame.addr();
        let numeric = frame.addr() + 4;
        let value = frame.addr() + 8;
        let effect_flag = frame.addr() + 0x10;
        let action_flag = frame.addr() + 0x11;
        let count = e.call(BUFFER_LOAD_SIZED_VALUE, &args![buffer]).u32();
        let mut index = 0u32;
        while index < count {
            e.mem.set_f64(value, 0.0);
            e.mem.set_u32(id_word, 0);
            e.call(BUFFER_LOAD_BYTES, &args![buffer, id_word, 4u32]);
            if e.mem.u32(id_word) & 0x8000_0000 != 0 {
                let id = e.mem.u32(id_word) & 0x7fff_ffff;
                e.mem.set_u32(id_word, id);
                e.mem.set_u32(numeric, 0);
                e.call(BUFFER_LOAD_FORM_ID_OV2, &args![buffer, numeric]);
                e.call(PUT_NUMERIC_ID_IN_DOUBLE, &args![numeric, value]);
            } else {
                e.call(BUFFER_LOAD_BYTES, &args![buffer, value, 8u32]);
            }
            let id = e.mem.u32(id_word);
            let variable = e.mem.f64(value);
            e.call(0x005a_9290, &args![this, id, variable]);
            index += 1;
        }
        e.mem.set_u8(effect_flag, 0);
        e.call(BUFFER_LOAD_BYTES, &args![buffer, effect_flag, 1u32]);
        if e.mem.u8(effect_flag) != 0 {
            let effect_data = new_block(e, 8);
            e.set(this, ScriptLocals::m_pScriptEffectData, effect_data);
            e.call(BUFFER_LOAD_BYTES, &args![buffer, effect_data, 8u32]);
        }
        e.mem.set_u8(action_flag, 0);
        let version = e.vcall(buffer.addr(), 0, &args![]).u8();
        if version >= 0x15 {
            e.call(BUFFER_LOAD_BYTES, &args![buffer, action_flag, 1u32]);
        }
        if e.get(this, ScriptLocals::m_pActionList) == 0 {
            let master = e.get(this, ScriptLocals::m_pMasterScript);
            let second = e.vcall(buffer.addr(), 8, &args![]).u32();
            let manager = e.call(SCRIPT_RUN_MANAGER_INSTANCE, &args![]).u32();
            e.call(
                SCRIPT_RUN_MANAGER_INIT_ACTION_LIST,
                &args![manager, master, second, this],
            );
        } else {
            e.call(0x005a_8ea0, &args![this]);
        }
        if e.mem.u8(action_flag) != 0 {
            e.call(0x005a_8e20, &args![this, 0u32, 0x1000u32]);
        }
    });
}

// Typed from 005aa090
/// The same body as `fn_005a9d00` (reset the locals), for a method that takes one stack word it
/// never reads.
pub fn fn_005aa090(e: &mut Engine, this: Ptr<ScriptLocals>, _unused_0: u32) {
    typed_call!(FAMILY, 0x005a_9d00, fn_005a9d00(e, this));
}

// ---- Second half of the unit: the Script form, its lists, loading and running ------------------
//
// The translation's functions `005aa0f0` to `005acc90`. The callees are the game's, by address,
// except the ones of this family, which go through `typed_call!` as the translation makes them.

/// The `Script`'s vtable and its base-class constructor and destructor.
const SCRIPT_VTABLE: u32 = 0x0103_7094;
const TES_FORM_CONSTRUCT: u32 = 0x0048_3370;
const TES_FORM_DESTRUCT: u32 = 0x0048_3630;
/// The form-type setter (`004f15a0(form, type)`).
const SET_FORM_TYPE: u32 = 0x004f_15a0;
/// The header accessor (`00500940`, +0x18) and the text accessor (`0055b980`, +0x2c) of a
/// `Script`.
const SCRIPT_HEADER_OF: u32 = 0x0050_0940;
const SCRIPT_TEXT_OF: u32 = 0x0055_b980;
/// The form flag test (`004013e0`: bit 3 of the form flags) and the quest-script flag setter
/// (`00484ab0(script, flag)`).
const FORM_FLAG_BIT_3: u32 = 0x0040_13e0;
const SCRIPT_SET_QUEST_SCRIPT_FLAG: u32 = 0x0048_4ab0;
/// The deleting destructor of a variable list item (`0061cb30(item, flags)`) and the body of a
/// referenced object's destructor (`007d9ec0(item)`).
const SCRIPT_VARIABLE_DELETE: u32 = 0x0061_cb30;
const SCRIPT_REFERENCED_OBJECT_DESTRUCT: u32 = 0x007d_9ec0;
/// `Script` methods the copy of a result script reaches: `SetCompileData(size, data)`, the copies
/// of its referenced objects and variables and `SetText(text)`.
/// The TLS byte `Script::m_bSystemOutput`.
const TLS_SYSTEM_OUTPUT: u32 = 0x268;

/// The `SCRIPT_HEADER` embedded in a `Script`.
#[inline]
fn header_of(this: Ptr<Script>) -> Ptr<ScriptHeader> {
    this.byte_add(Script::m_header.off).cast()
}

/// The name of a `Script` as the game shows it (virtual `+0x130`).
fn script_type_name(e: &mut Engine, this: Ptr<Script>) -> u32 {
    form_type_name(e, this.addr())
}

fn delete_block(e: &mut Engine, block: u32) {
    e.call(OPERATOR_DELETE, &args![block]);
}

// Typed from 005aa0f0
/// `Script::Script` (Xbox PDB): the form constructor, the `Script` vtable, the two embedded
/// lists, then the field initialization of `fn_005aa220`.
pub fn script_script(e: &mut Engine, this: Ptr<Script>) -> Ptr<Script> {
    e.call(TES_FORM_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), SCRIPT_VTABLE);
    let ref_objects = this.byte_add(Script::listRefObjects.off);
    e.call(LIST_CONSTRUCT, &args![ref_objects]);
    let variables = this.byte_add(Script::listVariables.off);
    e.call(LIST_CONSTRUCT, &args![variables]);
    typed_call!(FAMILY, 0x005a_a220, fn_005aa220(e, this));
    this
}

// Typed from 005aa170
/// Scalar deleting destructor of `Script`: destroys it and, with bit 0 of `flags`, frees the
/// block.
pub fn fn_005aa170(e: &mut Engine, this: Ptr<Script>, flags: u32) -> Ptr<Script> {
    typed_call!(FAMILY, 0x005a_a1a0, fn_005aa1a0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 005aa1a0
/// The destructor body of `Script`: sets the vtable, releases text, data and lists
/// (`fn_005aa2a0`), destroys the two embedded lists and the form base.
pub fn fn_005aa1a0(e: &mut Engine, this: Ptr<Script>) {
    e.mem.set_u32(this.addr(), SCRIPT_VTABLE);
    typed_call!(FAMILY, 0x005a_a2a0, fn_005aa2a0(e, this));
    let variables = this.byte_add(Script::listVariables.off);
    e.call(LIST_DESTRUCT, &args![variables]);
    let ref_objects = this.byte_add(Script::listRefObjects.off);
    e.call(LIST_DESTRUCT, &args![ref_objects]);
    e.call(TES_FORM_DESTRUCT, &args![this]);
}

// Typed from 005aa220
/// Initializes the plain fields of a `Script`: the 0x14-byte header zeroed, text and data null,
/// the system-output byte cleared, the owner quest null, the three float timers 0.0, and the
/// form type set to 0x11.
pub fn fn_005aa220(e: &mut Engine, this: Ptr<Script>) {
    let header = header_of(this);
    e.call(MEMSET, &args![header, 0u32, 0x14u32]);
    e.set(this, Script::m_data, 0u32);
    e.set(this, Script::m_text, 0u32);
    let tls = e.tls();
    e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 0);
    e.set(this, Script::pOwnerQuest, 0u32);
    e.set(this, Script::fProfilerTimer, 0.0);
    e.set(this, Script::fQuestScriptDelay, 0.0);
    e.set(this, Script::fQuestScriptGetSecondsBuffer, 0.0);
    e.call(SET_FORM_TYPE, &args![this, 0x11u32]);
}

// Typed from 005aa2a0
/// Frees the data and text of a `Script` and empties its variable and referenced-object lists.
pub fn fn_005aa2a0(e: &mut Engine, this: Ptr<Script>) {
    let data = e.get(this, Script::m_data);
    delete_block(e, data);
    let text = e.get(this, Script::m_text);
    delete_block(e, text);
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
}

// Typed from 005aa2e0
/// Deletes every item of the script's variable list (`listVariables`) and removes it from the
/// list, until the list is empty.
pub fn fn_005aa2e0(e: &mut Engine, this: Ptr<Script>) {
    let list = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
    while list != 0 && !list_is_empty(e, list) {
        let item = list_item(e, list);
        if item != 0 {
            e.call(SCRIPT_VARIABLE_DELETE, &args![item, 1u32]);
        }
        e.call(LIST_POP_FIRST, &args![list]);
    }
}

// Typed from 005aa350
/// Forgets this script as the last reference-search script (TLS +0x288), then deletes every item
/// of the referenced-object list (`listRefObjects`) and removes it from the list, until the list
/// is empty.
pub fn fn_005aa350(e: &mut Engine, this: Ptr<Script>) {
    let tls = e.tls();
    if e.mem.u32(tls + TLS_LAST_REF_SEARCH_SCRIPT) == this.addr() {
        e.mem.set_u32(tls + TLS_LAST_REF_SEARCH_SCRIPT, 0);
    }
    let list = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
    while list != 0 && !list_is_empty(e, list) {
        let item = list_item(e, list);
        if item != 0 {
            typed_call!(FAMILY, 0x005a_a3f0, fn_005aa3f0(e, Ptr::new(item), 1));
        }
        e.call(LIST_POP_FIRST, &args![list]);
    }
}

// Typed from 005aa3f0
/// Scalar deleting destructor of `SCRIPT_REFERENCED_OBJECT` (the body `007d9ec0` destroys its
/// editor ID string): frees the block with bit 0 of `flags`.
pub fn fn_005aa3f0(e: &mut Engine, this: Ptr<ScriptReferencedObject>, flags: u32) -> Ptr {
    e.call(SCRIPT_REFERENCED_OBJECT_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this.cast()
}

// Typed from 005aa420
/// `Script::CopyResultScript` (Xbox PDB): makes this script a copy of `other` (nothing for
/// null): copies the 0x14-byte header and clears its first word, copies the compile data
/// (`SetCompileData(data size, data)`), the referenced objects and the variables (each after
/// emptying its list), the text (`SetText`, null when `other` has none), and the quest-script
/// flag (bit 3 of the form flags).
pub fn script_copy_result_script(e: &mut Engine, this: Ptr<Script>, other: Ptr<Script>) {
    if other.is_null() {
        return;
    }
    let other_header = e.call(SCRIPT_HEADER_OF, &args![other]).u32();
    let header = header_of(this);
    e.call(MEMCPY, &args![header, other_header, 0x14u32]);
    e.set(header, ScriptHeader::variableCount, 0u32);
    let compile_data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, other));
    let data_size = e.get(header, ScriptHeader::dataSize);
    typed_call!(
        FAMILY,
        0x005a_ae70,
        script_set_compile_data(e, this, data_size, compile_data)
    );
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
    let own_refs = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
    let other_refs = e.call(SCRIPT_REF_OBJECT_LIST, &args![other]).u32();
    typed_call!(
        FAMILY,
        0x005a_b7f0,
        fn_005ab7f0(e, other_refs, own_refs, this.addr())
    );
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    let own_vars = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
    let other_vars = e.call(SCRIPT_VARIABLE_LIST, &args![other]).u32();
    typed_call!(
        FAMILY,
        0x005a_b930,
        fn_005ab930(e, other_vars, own_vars, this.addr())
    );
    if e.call(SCRIPT_TEXT_OF, &args![other]).u32() != 0 {
        let text = e.call(SCRIPT_TEXT_OF, &args![other]).u32();
        typed_call!(FAMILY, 0x005a_be50, script_set_text(e, this, text));
    } else {
        typed_call!(FAMILY, 0x005a_be50, script_set_text(e, this, 0));
    }
    let flag = u32::from(e.call(FORM_FLAG_BIT_3, &args![other]).u8());
    e.call(SCRIPT_SET_QUEST_SCRIPT_FLAG, &args![this, flag]);
}

// ---- The four pending-reference lists ---------------------------------------------------------

/// `TESObjectREFR` methods the delayed actions run: enable (`00573f40`) and disable
/// (`TESObjectREFR::Disable`, `00574400`).
const REFERENCE_ENABLE: u32 = 0x0057_3f40;
const REFERENCE_DISABLE: u32 = 0x0057_4400;
/// Byte that is non-zero while the fade-out of a disabled reference counts.
const FADE_ENABLED_BYTE: u32 = 0x011a_d7b4;
/// `0.0` as a double.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `TESObjectREFR::TESObjectREFR(block)`.
const REFERENCE_CONSTRUCT: u32 = 0x0055_a2f0;
/// `BGSLoadGameBuffer::LoadFormID` (`008648a0(buffer)`): the next form id.
const BUFFER_LOAD_FORM_ID: u32 = 0x0086_48a0;

/// Runs `body` with the pending-reference critical section held
/// (`004538a0(cs, 0)` ... `004538c0(cs)`).
fn with_reference_lock<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.call(
        CRITICAL_SECTION_ENTER,
        &args![SCRIPT_REF_LIST_CRITICAL_SECTION, 0u32],
    );
    let result = body(e);
    e.call(
        CRITICAL_SECTION_LEAVE,
        &args![SCRIPT_REF_LIST_CRITICAL_SECTION],
    );
    result
}

// Typed from 005aa500
/// `Script::AddPendingDisabledReference` (Xbox PDB): under the lock, takes `reference` off the
/// to-enable list, then (unless null) adds it to the to-disable list, or with `fade` to the
/// fade-disable list, when it is not already pending there. A null reference is only locked
/// around.
pub fn script_add_pending_disabled_reference(e: &mut Engine, reference: u32, fade: u8) {
    with_reference_lock(e, |e| {
        if reference == 0 {
            return;
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            e.call(LIST_REMOVE, &args![REFERENCES_TO_ENABLE, slot]);
            if fade == 0 {
                if !typed_call!(
                    FAMILY,
                    0x005a_a630,
                    script_is_pending_disabled_reference(e, reference)
                ) {
                    e.call(LIST_ADD_HEAD, &args![REFERENCES_TO_DISABLE, slot]);
                }
            } else if !typed_call!(
                FAMILY,
                0x005a_a6d0,
                script_is_pending_fade_disabled_reference(e, reference)
            ) {
                e.call(LIST_ADD_HEAD, &args![REFERENCES_TO_FADE_DISABLE, slot]);
            }
        });
    });
}

// Typed from 005aa580
/// `Script::AddPendingEnabledReference` (Xbox PDB): under the lock, takes `reference` off the
/// to-disable list and adds it to the to-enable list unless it is already pending there. Null
/// does nothing.
pub fn script_add_pending_enabled_reference(e: &mut Engine, reference: u32) {
    with_reference_lock(e, |e| {
        if reference == 0 {
            return;
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            e.call(LIST_REMOVE, &args![REFERENCES_TO_DISABLE, slot]);
            if !typed_call!(
                FAMILY,
                0x005a_a680,
                script_is_pending_enabled_reference(e, reference)
            ) {
                e.call(LIST_ADD_HEAD, &args![REFERENCES_TO_ENABLE, slot]);
            }
        });
    });
}

// Typed from 005aa5d0
/// `Script::RemoveDelayedScriptActionReference` (Xbox PDB): under the lock, takes `reference`
/// off the to-enable, to-disable, fade-disable and to-delete lists. Null does nothing (and does
/// not lock).
pub fn script_remove_delayed_script_action_reference(e: &mut Engine, reference: u32) {
    if reference == 0 {
        return;
    }
    with_reference_lock(e, |e| {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            for list in [
                REFERENCES_TO_ENABLE,
                REFERENCES_TO_DISABLE,
                REFERENCES_TO_FADE_DISABLE,
                REFERENCES_TO_DELETE,
            ] {
                e.call(LIST_REMOVE, &args![list, slot]);
            }
        });
    });
}

/// Whether `reference` (non-null) is in `list`, under the lock.
fn is_pending_in(e: &mut Engine, list: u32, reference: u32) -> bool {
    with_reference_lock(e, |e| {
        let mut found = false;
        if reference != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), reference);
                if e.call(LIST_CONTAINS, &args![list, slot]).bool() {
                    found = true;
                }
            });
        }
        found
    })
}

// Typed from 005aa630
/// `Script::IsPendingDisabledReference` (Xbox PDB): under the lock, whether the to-disable list
/// contains `reference`.
pub fn script_is_pending_disabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_DISABLE, reference)
}

// Typed from 005aa680
/// `Script::IsPendingEnabledReference` (Xbox PDB): under the lock, whether the to-enable list
/// contains `reference`.
pub fn script_is_pending_enabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_ENABLE, reference)
}

// Typed from 005aa6d0
/// `Script::IsPendingFadeDisabledReference` (Xbox PDB): under the lock, whether the fade-disable
/// list contains `reference`.
pub fn script_is_pending_fade_disabled_reference(e: &mut Engine, reference: u32) -> bool {
    is_pending_in(e, REFERENCES_TO_FADE_DISABLE, reference)
}

// Typed from 005aa720
/// `Script::RunDelayedScriptActionsOnReferences` (Xbox PDB): under the lock enables every
/// reference of the to-enable list and disables every one of the to-disable list (each taken off
/// the front first); then walks the fade-disable list: a reference whose virtual `+0x1D0` gives
/// an object whose virtual `+0x10` gives a target that `fn_005aa8c0` accepts stays in the list,
/// any other is disabled and removed; finally deletes (virtual `+0x10` with 1) every reference of
/// the to-delete list.
pub fn script_run_delayed_script_actions_on_references(e: &mut Engine) {
    with_reference_lock(e, |e| {
        while !list_is_empty(e, REFERENCES_TO_ENABLE) {
            let reference = list_item(e, REFERENCES_TO_ENABLE);
            e.call(LIST_POP_FIRST, &args![REFERENCES_TO_ENABLE]);
            e.call(REFERENCE_ENABLE, &args![reference]);
        }
        while !list_is_empty(e, REFERENCES_TO_DISABLE) {
            let reference = list_item(e, REFERENCES_TO_DISABLE);
            e.call(LIST_POP_FIRST, &args![REFERENCES_TO_DISABLE]);
            e.call(REFERENCE_DISABLE, &args![reference]);
        }
        let mut node = REFERENCES_TO_FADE_DISABLE;
        while node != 0 && !list_is_empty(e, node) {
            let mut following = list_next(e, node);
            let reference = list_item(e, node);
            let object = e.vcall(reference, 0x1d0, &args![]).u32();
            let target = if object != 0 {
                e.vcall(object, 0x10, &args![]).u32()
            } else {
                0
            };
            if target == 0 || !typed_call!(FAMILY, 0x005a_a8c0, fn_005aa8c0(e, Ptr::new(target))) {
                e.call(REFERENCE_DISABLE, &args![reference]);
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference);
                    e.call(LIST_REMOVE, &args![REFERENCES_TO_FADE_DISABLE, slot]);
                });
                if node == REFERENCES_TO_FADE_DISABLE {
                    following = REFERENCES_TO_FADE_DISABLE;
                }
            }
            node = following;
        }
        while !list_is_empty(e, REFERENCES_TO_DELETE) {
            let reference = list_item(e, REFERENCES_TO_DELETE);
            e.call(LIST_POP_FIRST, &args![REFERENCES_TO_DELETE]);
            if reference != 0 {
                e.vcall(reference, 0x10, &args![1u32]);
            }
        }
    });
}

// Typed from 005aa8c0
/// False when the object does not have flag `0x8000` (`fn_005aa910`) and the fade byte
/// (`011ad7b4`) is set and the float at +0xB8 is not greater than zero (an unordered value counts
/// as not greater); true otherwise.
pub fn fn_005aa8c0(e: &mut Engine, this: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x005a_a910, fn_005aa910(e, this))
        && e.global::<u8>(FADE_ENABLED_BYTE) != 0
    {
        let value = f64::from(e.mem.f32(this.addr().wrapping_add(0xb8)));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if value.partial_cmp(&zero) != Some(std::cmp::Ordering::Greater) {
            return false;
        }
    }
    true
}

// Typed from 005aa910
/// Whether the object has flag `0x8000` in the word at +0x30 (`00456630`).
pub fn fn_005aa910(e: &mut Engine, this: Ptr) -> bool {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x8000u32)
    )
}

// Typed from 005aa930
/// `Script::SavePendingReferences` (Xbox PDB): under the lock, saves into the buffer, for each of
/// the to-enable, to-disable, to-delete and fade-disable lists in that order, a variable-sized
/// count followed by the form id of every non-null reference.
pub fn script_save_pending_references(e: &mut Engine, buffer: Ptr) {
    with_reference_lock(e, |e| {
        for list in [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ] {
            let mut count = 0u32;
            let position = e.call(BUFFER_START_SIZED_VALUE, &args![buffer]).u32();
            let mut node = list;
            while node != 0 {
                let reference = list_item(e, node);
                if reference != 0 {
                    e.call(BUFFER_SAVE_FORM_ID_OV2, &args![buffer, reference, 0u32]);
                    count += 1;
                }
                node = list_next(e, node);
            }
            e.call(BUFFER_SAVE_SIZED_VALUE, &args![buffer, count, position]);
        }
    });
}

// Typed from 005aaaf0
/// `Script::LoadPendingReferences` (Xbox PDB): under the lock, empties the four pending lists
/// (to-enable, to-disable, to-delete, fade-disable), then for each in that order reads a
/// variable-sized count from `buffer` and, for each entry, reads a form id and adds the reference
/// it looks up at the head of the list. As in the game, a `TESObjectREFR` is constructed for
/// every entry first (0x68 bytes) and left unused.
pub fn script_load_pending_references(e: &mut Engine, buffer: Ptr) {
    with_reference_lock(e, |e| {
        let lists = [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ];
        for list in lists {
            e.call(LIST_CLEAR, &args![list]);
        }
        for list in lists {
            let count = e.call(BUFFER_LOAD_SIZED_VALUE, &args![buffer]).u32();
            for _ in 0..count {
                let block = new_block(e, 0x68);
                if block != 0 {
                    e.call(REFERENCE_CONSTRUCT, &args![block]);
                }
                let id = e.call(BUFFER_LOAD_FORM_ID, &args![buffer]).u32();
                let form = e.call(LOOKUP_FORM_BY_ID, &args![id]).u32();
                let reference = e
                    .call(
                        RT_DYNAMIC_CAST,
                        &args![form, 0u32, RTTI_SOURCE_FORM, RTTI_TARGET_REFERENCE, 0u32],
                    )
                    .u32();
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), reference);
                    e.call(LIST_ADD_HEAD, &args![list, slot]);
                });
            }
        }
    });
}

// Typed from 005aae20
/// Under the lock, empties the four pending reference lists (to-enable, to-disable, to-delete,
/// fade-disable).
pub fn fn_005aae20(e: &mut Engine) {
    with_reference_lock(e, |e| {
        for list in [
            REFERENCES_TO_ENABLE,
            REFERENCES_TO_DISABLE,
            REFERENCES_TO_DELETE,
            REFERENCES_TO_FADE_DISABLE,
        ] {
            e.call(LIST_CLEAR, &args![list]);
        }
    });
}

// ---- Compile data, Init and InitItem ----------------------------------------------------------

/// `_strlen` (`cdecl`) and the string helpers of the unit: the length of a `BSStringT`
/// (`004048e0`, its `this` the string) and `00404dc0(first, second)` (`cdecl`), which answers
/// zero when the strings are equal.
const STRLEN: u32 = 0x00ec_6130;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_COMPARE: u32 = 0x0040_4dc0;
/// `00469880(first, second)` (`cdecl`), non-zero when the two texts differ.
const TEXT_COMPARE: u32 = 0x0046_9880;
/// The memory manager: `00401020()` answers the singleton whose `Allocate(size)` is `00aa3e40`.
const MEMORY_MANAGER_GET: u32 = 0x0040_1020;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// `00474cb0(script)`, a test on a script that `fn_005ab040` combines with the name length.
const SCRIPT_IS_NAMED_CHECK: u32 = 0x0047_4cb0;
/// `005e29a0(variable, other)` (`this` a `ScriptVariable`): non-zero when they differ.
const VARIABLE_DIFFERS: u32 = 0x005e_29a0;
/// `ScriptVariable`'s copy constructor (`005e2910`, `this` the new block), its constructor
/// (`005e28b0(block)`) and its `Load` (`005e2a20(variable, file)`, Xbox PDB).
const SCRIPT_VARIABLE_COPY_CONSTRUCT: u32 = 0x005e_2910;
const SCRIPT_VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const SCRIPT_VARIABLE_LOAD: u32 = 0x005e_2a20;
/// The string constructor (`004037b0(this)`), the copy (`00501c10(this, source)`) that
/// `fn_005ab8b0` runs on a referenced object, and `BSStringT::Set(text, 0)` (`004037f0`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_COPY: u32 = 0x0050_1c10;
const STRING_SET: u32 = 0x0040_37f0;
/// `SCRIPT_REFERENCED_OBJECT` constructor (`00500910(block)`).
const REFERENCED_OBJECT_CONSTRUCT: u32 = 0x0050_0910;
/// `ScriptLocals::ScriptLocals` (`005a8b80(block)`).
const SCRIPT_LOCALS_CONSTRUCT: u32 = 0x005a_8b80;
/// `ScriptCompileData`'s variable list accessor (`005a8080`, +0x3c).
const SCRIPT_BUFFER_VARIABLE_LIST: u32 = 0x005a_8080;
/// Virtual slots of a `Script` (byte offsets): the load of the object bounds (`+0xE0`), the
/// editor id setter (`+0x134`), the "set delete" (`+0xC4`) and "set altered" (`+0xC8`), and the
/// clean-up (`+0x88`).
const SLOT_LOAD_BOUNDS: u32 = 0xe0;
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_SET_DELETED: u32 = 0xc4;
const SLOT_SET_ALTERED: u32 = 0xc8;
const SLOT_INIT_ITEM: u32 = 0x88;
/// The form-type byte of a form (`00401170`, `this` the form), `TESForm::GetFile(-1)`
/// (`00484e60`), `SetFile` (`00484f50`), `AddCompileIndex(&id, file)` (`00485d50`, `cdecl`), the
/// test `004077c0` that `InitItem` applies to the script, and `00483710` (an empty method).
const FORM_TYPE_OF: u32 = 0x0040_1170;
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_SET_FILE: u32 = 0x0048_4f50;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const SCRIPT_INIT_ITEM_CHECK: u32 = 0x0040_77c0;
const EMPTY_METHOD: u32 = 0x0048_3710;
/// The quest delay setting: its object, the accessor `00403e20(object)` of the float, the table
/// of eight halvings (`011cad20`), the counter of quest scripts initialized (`011cad40`), the
/// divisor as a double (`01011590`) and `00792760(quest)`, the float added to a quest script's
/// delay.
const QUEST_DELAY_SETTING: u32 = 0x011c_ac68;
const QUEST_DELAY_ACCESSOR: u32 = 0x0040_3e20;
const QUEST_DELAY_TABLE: u32 = 0x011c_ad20;
const QUEST_DELAY_COUNTER: u32 = 0x011c_ad40;
const QUEST_DELAY_DIVISOR: u32 = 0x0101_1590;
const QUEST_DELAY_OF: u32 = 0x0079_2760;
/// The scope guard the game keeps on its stack: `00404eb0(guard, kind, 1, file, line)` and
/// `00404ee0(guard)`.
const SCOPE_GUARD_OPEN: u32 = 0x0040_4eb0;
const SCOPE_GUARD_CLOSE: u32 = 0x0040_4ee0;
/// The source lines of the scope guards.
const INIT_ITEM_SCOPE_LINE: u32 = 0xab5;
const BUILD_LOCALS_SCOPE_LINE: u32 = 0xcde;
const COPY_VARIABLES_SCOPE_LINE: u32 = 0xceb;
const COMPILE_AND_RUN_SCOPE_LINE: u32 = 0xd53;

/// Runs `body` between the scope guard `00404eb0(guard, 0x15, 1, file, line)` and
/// `00404ee0(guard)` (the guard is a local of the game).
fn with_scope_guard<R>(e: &mut Engine, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, guard| {
        e.call(
            SCOPE_GUARD_OPEN,
            &args![guard, 0x15u32, 1u32, SOURCE_FILE, line],
        );
        let result = body(e);
        e.call(SCOPE_GUARD_CLOSE, &args![guard]);
        result
    })
}

/// A double stored as a float (`FSTP dword`).
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn to_float(value: f64) -> f32 {
    value as f32
}

/// `new` of `size` bytes zeroed (`005aaee0(1, size)`).
fn new_zeroed(e: &mut Engine, size: u32) -> u32 {
    typed_call!(FAMILY, 0x005a_aee0, fn_005aaee0(e, 1, size))
}

/// Adds `item` at the tail of `list` (the game passes the address of a local that holds it).
fn list_add_tail(e: &mut Engine, list: u32, item: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        e.call(LIST_ADD_TAIL, &args![list, slot]);
    });
}

/// The form-type byte of a form (`00401170`).
fn form_type(e: &mut Engine, form: u32) -> u32 {
    u32::from(e.call(FORM_TYPE_OF, &args![form]).u8())
}

/// A form's id (the word at +0xC).
fn form_id_of(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// Whether bit 3 of the form flags of `form` is set (`004013e0`).
fn form_flag_bit_3(e: &mut Engine, form: u32) -> bool {
    e.call(FORM_FLAG_BIT_3, &args![form]).bool()
}

// Typed from 005aae70
/// `Script::SetCompileData` (Xbox PDB): frees the compiled data, sets the header's data size to
/// `size` and, when it is not zero, allocates that many zeroed bytes and copies `data` into them.
pub fn script_set_compile_data(e: &mut Engine, this: Ptr<Script>, size: u32, data: u32) {
    let old = e.get(this, Script::m_data);
    delete_block(e, old);
    e.set(this, Script::m_data, 0u32);
    let header = header_of(this);
    e.set(header, ScriptHeader::dataSize, size);
    if size != 0 {
        let block = new_zeroed(e, size);
        e.set(this, Script::m_data, block);
        e.call(MEMCPY, &args![block, data, size]);
    }
}

// Typed from 005aaee0
/// Allocates `count * size` bytes from the memory manager and zeroes them (a `calloc`).
pub fn fn_005aaee0(e: &mut Engine, count: u32, size: u32) -> u32 {
    let total = size.wrapping_mul(count);
    let manager = e.call(MEMORY_MANAGER_GET, &args![]).u32();
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![manager, total])
        .u32();
    e.call(MEMSET, &args![block, 0u32, total]);
    block
}

// Typed from 005aaf20
/// `Script::Init` (Xbox PDB): sets this script from the compiler's output `buffer`. Runs virtual
/// `+0x88`; a buffer with no script name only sets the deleted flag (virtual `+0xC4`, 1);
/// otherwise, when `fn_005ab040` finds the buffer different from this script, sets the editor id
/// (virtual `+0x134`) from the name, copies the 0x14-byte header, sets the compile data, empties
/// and refills the referenced-object and variable lists, then clears the deleted flag and sets
/// the altered flag (virtual `+0xC8`, 1).
pub fn script_init(e: &mut Engine, this: Ptr<Script>, buffer: Ptr<ScriptCompileData>) {
    e.vcall(this.addr(), SLOT_INIT_ITEM, &args![]);
    let name = buffer.byte_add(ScriptCompileData::cScriptName.off);
    if e.call(STRING_LENGTH, &args![name]).u32() == 0 {
        e.vcall(this.addr(), SLOT_SET_DELETED, &args![1u32]);
        return;
    }
    if !typed_call!(FAMILY, 0x005a_b040, fn_005ab040(e, this, buffer)) {
        return;
    }
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
    e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![text]);
    let source_header = buffer
        .byte_add(ScriptCompileData::header.off)
        .cast::<ScriptHeader>();
    e.call(MEMCPY, &args![header_of(this), source_header, 0x14u32]);
    let size = e.get(header_of(this), ScriptHeader::dataSize);
    let output = e.get(buffer, ScriptCompileData::pOutput);
    typed_call!(
        FAMILY,
        0x005a_ae70,
        script_set_compile_data(e, this, size, output)
    );
    typed_call!(FAMILY, 0x005a_a350, fn_005aa350(e, this));
    typed_call!(FAMILY, 0x005a_a2e0, fn_005aa2e0(e, this));
    if e.get(header_of(this), ScriptHeader::dataSize) != 0 {
        let own_refs = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
        let other_refs = e.call(SCRIPT_REF_OBJECT_LIST, &args![buffer]).u32();
        typed_call!(
            FAMILY,
            0x005a_b7f0,
            fn_005ab7f0(e, other_refs, own_refs, this.addr())
        );
        let own_vars = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
        let other_vars = e.call(SCRIPT_BUFFER_VARIABLE_LIST, &args![buffer]).u32();
        typed_call!(
            FAMILY,
            0x005a_b930,
            fn_005ab930(e, other_vars, own_vars, this.addr())
        );
    }
    e.vcall(this.addr(), SLOT_SET_DELETED, &args![0u32]);
    e.vcall(this.addr(), SLOT_SET_ALTERED, &args![1u32]);
}

// Typed from 005ab040
/// Whether the compiler's output `buffer` differs from this script: true when the unnamed test
/// `00474cb0` passes and the name does not compare equal to the script's type name, when the
/// data size, the referenced-object count, or any compiled byte differs, when the variable lists
/// have different counts or a pair of variables differs (`005e29a0`), or when the
/// referenced-object lists have different counts or a pair differs in the form word at +8.
pub fn fn_005ab040(e: &mut Engine, this: Ptr<Script>, buffer: Ptr<ScriptCompileData>) -> bool {
    let name = buffer.byte_add(ScriptCompileData::cScriptName.off);
    if e.call(SCRIPT_IS_NAMED_CHECK, &args![this]).u32() != 0
        && e.call(STRING_LENGTH, &args![name]).u32() != 0
    {
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        let type_name = script_type_name(e, this);
        if e.call(STRING_COMPARE, &args![type_name, text]).u32() != 0 {
            return true;
        }
    }
    let source_header = buffer
        .byte_add(ScriptCompileData::header.off)
        .cast::<ScriptHeader>();
    let header = header_of(this);
    if e.get(header, ScriptHeader::dataSize) != e.get(source_header, ScriptHeader::dataSize) {
        return true;
    }
    if e.get(header, ScriptHeader::refObjectCount)
        != e.get(source_header, ScriptHeader::refObjectCount)
    {
        return true;
    }
    let output = e.get(buffer, ScriptCompileData::pOutput);
    let data = e.get(this, Script::m_data);
    for i in 0..e.get(header, ScriptHeader::dataSize) {
        if e.mem.i8(data.wrapping_add(i)) != e.mem.i8(output.wrapping_add(i)) {
            return true;
        }
    }
    let mut other = e.call(SCRIPT_BUFFER_VARIABLE_LIST, &args![buffer]).u32();
    let mut own = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
    if e.call(LIST_COUNT, &args![other]).u32() != e.call(LIST_COUNT, &args![own]).u32() {
        return true;
    }
    while other != 0 && own != 0 {
        let own_item = list_item(e, own);
        let other_item = list_item(e, other);
        if other_item != 0
            && own_item != 0
            && e.call(VARIABLE_DIFFERS, &args![other_item, own_item])
                .bool()
        {
            return true;
        }
        other = list_next(e, other);
        own = list_next(e, own);
    }
    let mut other = e.call(SCRIPT_REF_OBJECT_LIST, &args![buffer]).u32();
    let mut own = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
    if e.call(LIST_COUNT, &args![other]).u32() != e.call(LIST_COUNT, &args![own]).u32() {
        return true;
    }
    while other != 0 && own != 0 {
        let own_item = list_item(e, own);
        let other_item = list_item(e, other);
        if other_item != 0
            && own_item != 0
            && e.mem.u32(other_item.wrapping_add(8)) != e.mem.u32(own_item.wrapping_add(8))
        {
            return true;
        }
        other = list_next(e, other);
        own = list_next(e, own);
    }
    false
}

// Typed from 005ab240
/// `Script::CompareResultScripts` (Xbox PDB): whether `other` differs from this script (true for
/// a null `other`): different data size, referenced object count or compiled flag, a different
/// compiled byte, a different text (one missing, a different length, or `00469880` non-zero), or
/// a pair of referenced objects whose words at +8 differ.
pub fn script_compare_result_scripts(
    e: &mut Engine,
    this: Ptr<Script>,
    other: Ptr<Script>,
) -> bool {
    if other.is_null() {
        return true;
    }
    let other_header = e.call(SCRIPT_HEADER_OF, &args![other]).u32();
    let header = header_of(this);
    if e.get(header, ScriptHeader::dataSize) != e.mem.u32(other_header.wrapping_add(8)) {
        return true;
    }
    if e.get(header, ScriptHeader::refObjectCount) != e.mem.u32(other_header.wrapping_add(4)) {
        return true;
    }
    if e.mem
        .u8(header.addr().wrapping_add(ScriptHeader::bIsCompiled.off))
        != e.mem.u8(other_header.wrapping_add(0x12))
    {
        return true;
    }
    let other_data = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, other));
    let data = e.get(this, Script::m_data);
    for i in 0..e.get(header, ScriptHeader::dataSize) {
        if e.mem.i8(data.wrapping_add(i)) != e.mem.i8(other_data.wrapping_add(i)) {
            return true;
        }
    }
    let own_text = e.call(SCRIPT_TEXT_OF, &args![this]).u32();
    let other_text = if own_text != 0 {
        e.call(SCRIPT_TEXT_OF, &args![other]).u32()
    } else {
        0
    };
    if own_text != 0 && other_text != 0 {
        let own_text = e.call(SCRIPT_TEXT_OF, &args![this]).u32();
        let own_length = e.call(STRLEN, &args![own_text]).u32();
        let other_text = e.call(SCRIPT_TEXT_OF, &args![other]).u32();
        let other_length = e.call(STRLEN, &args![other_text]).u32();
        if own_length != other_length {
            return true;
        }
        let other_text = e.call(SCRIPT_TEXT_OF, &args![other]).u32();
        let own_text = e.call(SCRIPT_TEXT_OF, &args![this]).u32();
        if e.call(TEXT_COMPARE, &args![own_text, other_text]).u32() != 0 {
            return true;
        }
    } else {
        if e.call(SCRIPT_TEXT_OF, &args![this]).u32() != 0 {
            return true;
        }
        if e.call(SCRIPT_TEXT_OF, &args![other]).u32() != 0 {
            return true;
        }
    }
    let mut other_node = e.call(SCRIPT_REF_OBJECT_LIST, &args![other]).u32();
    let mut own_node = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
    while other_node != 0 && own_node != 0 {
        let own_item = list_item(e, own_node);
        let other_item = list_item(e, other_node);
        if other_item != 0
            && own_item != 0
            && e.mem.u32(other_item.wrapping_add(8)) != e.mem.u32(own_item.wrapping_add(8))
        {
            return true;
        }
        other_node = list_next(e, other_node);
        own_node = list_next(e, own_node);
    }
    false
}

/// Formats of the messages of the second half.
const FORMAT_REFERENCED_OBJECT_INVALID: u32 = 0x0103_7238;
const FORMAT_REFERENCED_OBJECT_NOT_FOUND: u32 = 0x0103_72a0;
const FORMAT_REFERENCE_LIST_CORRUPT: u32 = 0x0103_71d0;
const FORMAT_NOT_COMPILED: u32 = 0x0103_730c;
const FORMAT_LOCAL_VARIABLE_NOT_FOUND: u32 = 0x0103_7350;

// Typed from 005ab400
/// `Script::InitItem` (Xbox PDB): does nothing when bit 3 of this script's form flags is set or
/// `source` is null. Otherwise (inside a scope guard) takes the file of `source` for this script
/// when they differ and the unnamed test `004077c0` passes, then resolves each referenced object:
/// the id at +8 is rebased on the file (`AddCompileIndex`) and replaced by the form it names; an
/// object with neither a form nor a variable id, or whose form is not found, is logged, removed
/// from the list, and clears the script's data size. Logs a corrupt count when the objects seen
/// differ from the header's. Quest scripts get their delay set from the setting (spread over
/// eight steps by the counter of `011cad40`, or zero when the quest has its own delay), and the
/// script takes `source` as its owner quest when that is a form of type 0x47.
pub fn script_init_item(e: &mut Engine, this: Ptr<Script>, source: Ptr) {
    if form_flag_bit_3(e, this.addr()) || source.is_null() {
        return;
    }
    with_scope_guard(e, INIT_ITEM_SCOPE_LINE, |e| {
        if source.addr() != this.addr() && e.call(SCRIPT_INIT_ITEM_CHECK, &args![this]).bool() {
            let file = e.call(FORM_GET_FILE, &args![source, 0xffff_ffffu32]).u32();
            e.call(FORM_SET_FILE, &args![this, file]);
        }
        let mut index = 0u32;
        let mut node = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
        let mut previous = 0u32;
        let file = e.call(FORM_GET_FILE, &args![source, 0xffff_ffffu32]).u32();
        while node != 0 && !list_is_empty(e, node) {
            let object = list_item(e, node);
            let mut id = e.mem.u32(object.wrapping_add(8));
            let variable_id = e.mem.u32(object.wrapping_add(0xc));
            let resolved = if id != 0 {
                id = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), id);
                    e.call(FORM_ADD_COMPILE_INDEX, &args![slot, file]);
                    e.mem.u32(slot.addr())
                });
                let form = e.call(LOOKUP_FORM_BY_ID, &args![id]).u32();
                e.mem.set_u32(object.wrapping_add(8), form);
                form != 0
            } else {
                variable_id != 0
            };
            if resolved {
                previous = node;
                node = list_next(e, node);
            } else {
                if previous != 0 {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    e.call(LIST_REMOVE, &args![previous, slot]);
                    node = list_next(e, previous);
                } else {
                    e.call(LIST_POP_FIRST, &args![node]);
                }
                let name = script_type_name(e, this);
                let script_id = form_id_of(e, this.addr());
                if id != 0 {
                    e.call(
                        SCRIPT_LOG,
                        &args![FORMAT_REFERENCED_OBJECT_NOT_FOUND, id, script_id, name],
                    );
                } else {
                    e.call(
                        SCRIPT_LOG,
                        &args![FORMAT_REFERENCED_OBJECT_INVALID, index, script_id, name],
                    );
                }
                e.set(header_of(this), ScriptHeader::dataSize, 0u32);
            }
            index += 1;
        }
        let expected = e.get(header_of(this), ScriptHeader::refObjectCount);
        if index != expected && e.get(header_of(this), ScriptHeader::dataSize) != 0 {
            let name = script_type_name(e, this);
            let script_id = form_id_of(e, this.addr());
            e.call(
                SCRIPT_LOG,
                &args![
                    FORMAT_REFERENCE_LIST_CORRUPT,
                    script_id,
                    name,
                    expected,
                    index
                ],
            );
            e.set(header_of(this), ScriptHeader::dataSize, 0u32);
        }
        if e.get(this, Script::m_data) != 0 {
            e.call(EMPTY_METHOD, &args![this]);
        }
        let header = e.call(SCRIPT_HEADER_OF, &args![this]).u32();
        if e.mem.u8(header.wrapping_add(0x10)) != 0 {
            let setting = e
                .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                .u32();
            if e.mem.f32(setting) > 0.0 {
                let setting = e
                    .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                    .u32();
                let mut step = e.mem.f32(setting);
                if e.global::<u32>(QUEST_DELAY_COUNTER) == 0 {
                    let divisor = e.global::<f64>(QUEST_DELAY_DIVISOR);
                    for i in 0..8u32 {
                        step = to_float(f64::from(step) / divisor);
                        e.mem.set_f32(QUEST_DELAY_TABLE + i * 4, step);
                    }
                }
                let mut bits = (e.global::<u32>(QUEST_DELAY_COUNTER) & 0xff) as i32;
                let mut table_index = 0u32;
                let owner = e.get(this, Script::pOwnerQuest);
                if owner != 0 && e.call(QUEST_DELAY_OF, &args![owner]).f64() > 0.0 {
                    e.set(this, Script::fQuestScriptDelay, 0.0);
                } else if bits == 0 {
                    let setting = e
                        .call(QUEST_DELAY_ACCESSOR, &args![QUEST_DELAY_SETTING])
                        .u32();
                    let value = e.mem.f32(setting);
                    e.set(this, Script::fQuestScriptDelay, value);
                } else {
                    while bits != 0 {
                        if bits & 1 != 0 {
                            let delay = f64::from(e.get(this, Script::fQuestScriptDelay));
                            let part = f64::from(e.mem.f32(QUEST_DELAY_TABLE + table_index * 4));
                            e.set(this, Script::fQuestScriptDelay, to_float(delay + part));
                        }
                        table_index += 1;
                        bits >>= 1;
                    }
                }
                let counter = e.global::<u32>(QUEST_DELAY_COUNTER);
                e.set_global::<u32>(QUEST_DELAY_COUNTER, counter.wrapping_add(1));
            }
        }
        if form_type(e, source.addr()) == 0x47 {
            e.set(this, Script::pOwnerQuest, source.addr());
        }
        e.call(SCRIPT_SET_QUEST_SCRIPT_FLAG, &args![this, 1u32]);
    });
}

// Typed from 005ab7d0
/// Runs `Script::InitItem` with this script as its own source.
pub fn fn_005ab7d0(e: &mut Engine, this: Ptr<Script>) {
    typed_call!(FAMILY, 0x005a_b400, script_init_item(e, this, this.cast()));
}

// Typed from 005ab7f0
/// Copies a list of `SCRIPT_REFERENCED_OBJECT` pointers: for each item of `source` (while the
/// node is not an empty one), makes a copy (`fn_005ab8b0` into a new 0x10-byte block) and adds it
/// at the tail of `destination`. Nothing when either list is null.
pub fn fn_005ab7f0(e: &mut Engine, source: u32, destination: u32, _unused_0: u32) {
    if destination == 0 || source == 0 {
        return;
    }
    let mut node = source;
    while node != 0 && !list_is_empty(e, node) {
        let block = new_block(e, 0x10);
        let item = list_item(e, node);
        let copy = if block != 0 {
            typed_call!(
                FAMILY,
                0x005a_b8b0,
                fn_005ab8b0(e, Ptr::new(block), Ptr::new(item))
            )
            .addr()
        } else {
            0
        };
        list_add_tail(e, destination, copy);
        node = list_next(e, node);
    }
}

// Typed from 005ab8b0
/// Copy constructor of `SCRIPT_REFERENCED_OBJECT` (0x10 bytes): constructs the string at +0,
/// copies the string of `source` into it and copies the words at +8 and +0xC.
pub fn fn_005ab8b0(
    e: &mut Engine,
    this: Ptr<ScriptReferencedObject>,
    source: Ptr<ScriptReferencedObject>,
) -> Ptr<ScriptReferencedObject> {
    e.call(STRING_CONSTRUCT, &args![this]);
    e.call(STRING_COPY, &args![this, source]);
    let form = e.mem.u32(source.addr().wrapping_add(8));
    e.mem.set_u32(this.addr().wrapping_add(8), form);
    let variable_id = e.get(source, ScriptReferencedObject::uiVariableID);
    e.set(this, ScriptReferencedObject::uiVariableID, variable_id);
    this
}

// Typed from 005ab930
/// Copies a list of `ScriptVariable` pointers: for each item of `source` (while the node is not
/// an empty one), makes a copy (`005e2910` into a new 0x20-byte block) and adds it at the tail of
/// `destination`. Nothing when either list is null.
pub fn fn_005ab930(e: &mut Engine, source: u32, destination: u32, _unused_0: u32) {
    if destination == 0 || source == 0 {
        return;
    }
    let mut node = source;
    while node != 0 && !list_is_empty(e, node) {
        let block = new_block(e, 0x20);
        let item = list_item(e, node);
        let copy = if block != 0 {
            e.call(SCRIPT_VARIABLE_COPY_CONSTRUCT, &args![block, item])
                .u32()
        } else {
            0
        };
        list_add_tail(e, destination, copy);
        node = list_next(e, node);
    }
}

// ---- Loading and saving the script record ------------------------------------------------------

/// `TESForm` methods: `StartForm` (`004855a0`), `AddChunkData(type, data, size)`
/// (`00485990`, `cdecl`), `CloseForm` (`00485680`), `Save` (`00483d20`) and
/// `LoadForm(this, file)` (`00485110`).
const FORM_START: u32 = 0x0048_55a0;
const FORM_ADD_CHUNK: u32 = 0x0048_5990;
const FORM_CLOSE: u32 = 0x0048_5680;
const FORM_SAVE: u32 = 0x0048_3d20;
const FORM_LOAD: u32 = 0x0048_5110;
/// The "swap bytes on save" global test (`00401500()`, a byte at `011c54ba`) and the swap of a
/// script header (`00414220(header)`).
const ENDIAN_SWAP_ENABLED: u32 = 0x0040_1500;
const HEADER_SWAP_BYTES: u32 = 0x0041_4220;
/// `TESFile` methods (`this` the file): the type of the current record (`00472660`), the next
/// chunk's type (`004726b0`, zero at the end), the advance to the next chunk (`004726f0`), the
/// chunk size (`00401660`), `GetChunkData(&value)` (`004727f0`), `GetChunkData(buffer, size)`
/// (`00472890`), the big-endian flag (`00401680`) and the file name (`00891170`).
const FILE_RECORD_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_VALUE: u32 = 0x0047_27f0;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_IS_BIG_ENDIAN: u32 = 0x0040_1680;
const FILE_NAME_OF: u32 = 0x0089_1170;
/// Chunk types of a script record, as little-endian words of their four letters.
const CHUNK_RNAM: u32 = 0x4d41_4e52;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
/// The form type of a script record.
const FORM_TYPE_SCRIPT: u32 = 0x11;

// Typed from 005ab9f0
/// `Script::Load` (Xbox PDB): reads a script record from `file`. False when the record is not a
/// script (form type 0x11). Otherwise loads the form (`TESForm::LoadForm`) and then each chunk:
/// `EDID` sets the editor id (virtual `+0x134`), `OBND` runs virtual `+0xE0`, `SCHR` reads the
/// header (swapped on a big-endian file), `SCDA` reads the compiled bytes into a new zeroed
/// block, `SLSD` adds a new `ScriptVariable` loaded from the file, `SCVR` sets the name of that
/// variable, `SCRO` and `SCRV` add a referenced object holding the chunk's value at +8 or +0xC,
/// and `RNAM` is read and dropped. Logs when no compiled data was read and answers true.
pub fn script_load(e: &mut Engine, this: Ptr<Script>, file: Ptr) -> bool {
    let mut current_variable = 0u32;
    if e.call(FILE_RECORD_TYPE, &args![file]).u32() != FORM_TYPE_SCRIPT {
        return false;
    }
    e.call(FORM_LOAD, &args![this, file]);
    loop {
        let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_EDID => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size.max(4), |e, text| {
                    e.call(FILE_GET_CHUNK_DATA, &args![file, text, 0x200u32]);
                    e.vcall(this.addr(), SLOT_SET_EDITOR_ID, &args![text]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this.addr(), SLOT_LOAD_BOUNDS, &args![file]);
            }
            CHUNK_SCHR => {
                let header = header_of(this);
                e.call(FILE_GET_CHUNK_DATA, &args![file, header, 0u32]);
                if e.call(FILE_IS_BIG_ENDIAN, &args![file]).bool() {
                    e.call(HEADER_SWAP_BYTES, &args![header]);
                }
            }
            CHUNK_SLSD => {
                let block = new_block(e, 0x20);
                let variable = if block != 0 {
                    e.call(SCRIPT_VARIABLE_CONSTRUCT, &args![block]).u32()
                } else {
                    0
                };
                current_variable = variable;
                e.call(SCRIPT_VARIABLE_LOAD, &args![variable, file]);
                let list = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
                list_add_tail(e, list, variable);
            }
            CHUNK_SCVR => {
                if current_variable != 0 {
                    let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                    e.with_stack(size.max(4), |e, text| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, text, 0x200u32]);
                        e.call(STRING_SET, &args![current_variable + 0x18, text, 0u32]);
                    });
                }
            }
            CHUNK_SCDA => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                let data = new_zeroed(e, size);
                e.set(this, Script::m_data, data);
                e.call(MEMSET, &args![data, 0u32, size]);
                e.call(FILE_GET_CHUNK_DATA, &args![file, data, 0u32]);
            }
            CHUNK_SCRO | CHUNK_SCRV => {
                let block = new_block(e, 0x10);
                let object = if block != 0 {
                    e.call(REFERENCED_OBJECT_CONSTRUCT, &args![block]).u32()
                } else {
                    0
                };
                let value = e.with_stack(4, |e, slot| {
                    e.call(FILE_GET_CHUNK_VALUE, &args![file, slot]);
                    e.mem.u32(slot.addr())
                });
                if chunk == CHUNK_SCRO {
                    e.mem.set_u32(object.wrapping_add(8), value);
                } else {
                    e.mem.set_u32(object.wrapping_add(0xc), value);
                }
                let list = e.call(SCRIPT_REF_OBJECT_LIST, &args![this]).u32();
                list_add_tail(e, list, object);
            }
            CHUNK_RNAM => {
                e.with_stack(4, |e, slot| {
                    e.call(FILE_GET_CHUNK_VALUE, &args![file, slot]);
                });
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    if e.get(this, Script::m_data) == 0 {
        let file_name = e.call(FILE_NAME_OF, &args![file]).u32();
        let name = script_type_name(e, this);
        e.call(SCRIPT_LOG, &args![FORMAT_NOT_COMPILED, name, file_name]);
    }
    true
}

// Typed from 005abd70
/// Passes its argument to `TESForm::Save` (`00483d20`) and answers its byte: the exe ends on that
/// call and keeps its `AL` (the virtual slot's `bool`).
pub fn fn_005abd70(e: &mut Engine, this: Ptr<Script>, buffer: u32) -> bool {
    e.call(FORM_SAVE, &args![this, buffer]).bool()
}

/// Swaps the bytes of the script header when the save is big-endian (`00401500`, then
/// `00414220(header)`).
fn swap_header_if_needed(e: &mut Engine, this: Ptr<Script>) {
    if e.call(ENDIAN_SWAP_ENABLED, &args![]).bool() {
        e.call(HEADER_SWAP_BYTES, &args![header_of(this)]);
    }
}

// Typed from 005abd90
/// Writes the script record: `TESForm::StartForm`, the empty method `00483710`, then the header
/// chunk (`SCHR`, 0x14 bytes, swapped to big-endian before and back after when the swap is
/// enabled) and `TESForm::CloseForm`.
pub fn fn_005abd90(e: &mut Engine, this: Ptr<Script>) {
    e.call(FORM_START, &args![this]);
    e.call(EMPTY_METHOD, &args![this]);
    swap_header_if_needed(e, this);
    e.call(FORM_ADD_CHUNK, &args![CHUNK_SCHR, header_of(this), 0x14u32]);
    swap_header_if_needed(e, this);
    e.call(FORM_CLOSE, &args![this]);
}

// Typed from 005abe00
/// `Script::SaveResultScript` (Xbox PDB): writes the header chunk (`SCHR`, 0x14 bytes) of the
/// script, swapped to big-endian before and back after when the swap is enabled.
pub fn script_save_result_script(e: &mut Engine, this: Ptr<Script>) {
    swap_header_if_needed(e, this);
    e.call(FORM_ADD_CHUNK, &args![CHUNK_SCHR, header_of(this), 0x14u32]);
    swap_header_if_needed(e, this);
}

// Typed from 005abe50
/// `Script::SetText` (Xbox PDB): frees the text (when set) and, for a non-null `text`, keeps a
/// zero-terminated copy of it; null clears it.
pub fn script_set_text(e: &mut Engine, this: Ptr<Script>, text: u32) {
    let old = e.get(this, Script::m_text);
    if old != 0 {
        delete_block(e, old);
    }
    if text == 0 {
        e.set(this, Script::m_text, 0u32);
    } else {
        let length = e.call(STRLEN, &args![text]).u32();
        let block = new_zeroed(e, length + 1);
        e.set(this, Script::m_text, block);
        e.call(MEMCPY, &args![block, text, length]);
    }
}

// Typed from 005abed0
/// `Script::GetVariableName` (Xbox PDB): the name string of the variable `id` of the script's
/// variable list; for an unknown id logs "variable not found" with the script's name and answers
/// null.
pub fn script_get_variable_name(e: &mut Engine, this: Ptr<Script>, id: u32) -> u32 {
    let mut node = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
    while node != 0 && list_item(e, node) != 0 {
        let variable = list_item(e, node);
        node = list_next(e, node);
        if e.mem.u32(variable) == id {
            return typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, variable.wrapping_add(0x18))
            );
        }
    }
    let name = script_type_name(e, this);
    e.call(
        SCRIPT_LOG,
        &args![FORMAT_LOCAL_VARIABLE_NOT_FOUND, id, name],
    );
    0
}

// ---- The locals of a script instance -----------------------------------------------------------

// Typed from 005abf60
/// Makes the `ScriptLocals` of a script instance: inside a scope guard, constructs a 0x14-byte
/// `ScriptLocals`, gives it the copy of the script's variables that `fn_005ac020` builds, and its
/// master script.
pub fn fn_005abf60(e: &mut Engine, this: Ptr<Script>) -> Ptr<ScriptLocals> {
    with_scope_guard(e, BUILD_LOCALS_SCOPE_LINE, |e| {
        let block = new_block(e, 0x14);
        let locals = if block != 0 {
            Ptr::<ScriptLocals>::new(e.call(SCRIPT_LOCALS_CONSTRUCT, &args![block]).u32())
        } else {
            Ptr::NULL
        };
        let variables = typed_call!(FAMILY, 0x005a_c020, fn_005ac020(e, this));
        e.set(locals, ScriptLocals::m_pLocalList, variables);
        e.set(locals, ScriptLocals::m_pMasterScript, this.addr());
        locals
    })
}

// Typed from 005ac020
/// Builds a new variable list that holds a copy (`fn_005ac150`, 0x18-byte `SCRIPT_LOCAL`) of the
/// data of each variable of the script's variable list, until a node with no variable. Runs
/// inside a scope guard.
pub fn fn_005ac020(e: &mut Engine, this: Ptr<Script>) -> u32 {
    with_scope_guard(e, COPY_VARIABLES_SCOPE_LINE, |e| {
        let list = new_list(e);
        let mut node = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
        while node != 0 && list_item(e, node) != 0 {
            let variable = list_item(e, node);
            node = list_next(e, node);
            let block = new_block(e, 0x18);
            let copy = if block != 0 {
                typed_call!(
                    FAMILY,
                    0x005a_c150,
                    fn_005ac150(e, Ptr::new(block), Ptr::new(variable))
                )
                .addr()
            } else {
                0
            };
            list_add_tail(e, list, copy);
        }
        list
    })
}

// Typed from 005ac150
/// Copy constructor of `SCRIPT_LOCAL` (0x18 bytes): copies the integer flag, the id and the
/// value (an x87 store, which quiets a signalling NaN).
pub fn fn_005ac150(
    e: &mut Engine,
    this: Ptr<ScriptLocal>,
    source: Ptr<ScriptLocal>,
) -> Ptr<ScriptLocal> {
    let is_integer = e.mem.u8(source.addr().wrapping_add(0x10));
    e.mem.set_u8(this.addr().wrapping_add(0x10), is_integer);
    let id = e.get(source, ScriptLocal::uiID);
    e.set(this, ScriptLocal::uiID, id);
    let value = x87_local_value(e.get(source, ScriptLocal::fValue));
    e.set(this, ScriptLocal::fValue, value);
    this
}

// ---- Compiling, running and looking up -----------------------------------------------------------------

/// `ScriptCompiler::CompilePartialScript` (`005aedb0`, `this` the compiler: `(script, reference,
/// mode, 0)`) and `TESObjectREFR::GetScriptVariables` (`005673e0(reference)`).
const COMPILE_PARTIAL_SCRIPT: u32 = 0x005a_edb0;
const REFERENCE_SCRIPT_VARIABLES: u32 = 0x0056_73e0;
/// Whether the scripts are processed (a byte).
const PROCESS_SCRIPTS_BYTE: u32 = 0x0118_c685;

// Typed from 005ac400
/// `Script::CompileAndRun` (Xbox PDB): inside a scope guard, compiles the script with
/// `ScriptCompiler::CompilePartialScript` (`compiler` the object, `mode` and `reference` its
/// arguments) and, when that succeeds and there is compiled data, runs it with `reference` and
/// the script variables of `reference` (none for a null one), forced. With `mode` 1 the thread's
/// system-output byte is set during the run.
pub fn script_compile_and_run(
    e: &mut Engine,
    this: Ptr<Script>,
    compiler: u32,
    mode: u32,
    reference: u32,
) {
    with_scope_guard(e, COMPILE_AND_RUN_SCOPE_LINE, |e| {
        let compiled = e
            .call(
                COMPILE_PARTIAL_SCRIPT,
                &args![compiler, this, reference, mode, 0u32],
            )
            .bool();
        if compiled && e.get(header_of(this), ScriptHeader::dataSize) != 0 {
            let tls = e.tls();
            if mode == 1 {
                e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 1);
            }
            let mut variables = 0u32;
            if reference != 0 {
                variables = e.call(REFERENCE_SCRIPT_VARIABLES, &args![reference]).u32();
            }
            e.call(0x005a_c1e0, &args![this, reference, variables, 0u32, 1u32]);
            e.mem.set_u8(tls + TLS_SYSTEM_OUTPUT, 0);
        }
    });
}

// Typed from 005ac6a0
/// `Script::FindVariable` (Xbox PDB): looks the variable called `name` up in the script's
/// variable list (`00404dc0` answering zero is a match). Found: stores its id through `out` and
/// answers `s` (0x73) for an integer variable or `f` (0x66) otherwise. Not found: stores 0 and
/// answers 0.
pub fn script_find_variable(e: &mut Engine, this: Ptr<Script>, name: u32, out: Ptr) -> u8 {
    let mut node = e.call(SCRIPT_VARIABLE_LIST, &args![this]).u32();
    while node != 0 && list_item(e, node) != 0 {
        let variable = list_item(e, node);
        node = list_next(e, node);
        let variable_name = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, variable.wrapping_add(0x18))
        );
        if e.call(STRING_COMPARE, &args![variable_name, name]).u32() == 0 {
            let id = e.mem.u32(variable);
            e.mem.set_u32(out.addr(), id);
            return if e.get(Ptr::<ScriptLocal>::new(variable), ScriptLocal::bIsInteger) {
                b's'
            } else {
                b'f'
            };
        }
    }
    e.mem.set_u32(out.addr(), 0);
    0
}

// Typed from 005ac730
/// `Script::SetProcessScripts` (Xbox PDB): sets the byte that says whether scripts are
/// processed.
pub fn script_set_process_scripts(e: &mut Engine, value: u8) {
    e.set_global::<u8>(PROCESS_SCRIPTS_BYTE, value);
}

// Typed from 005ac740
/// `Script::GetProcessScripts` (Xbox PDB): the byte that says whether scripts are processed.
pub fn script_get_process_scripts(e: &mut Engine) -> u8 {
    e.global::<u8>(PROCESS_SCRIPTS_BYTE)
}

// Typed from 005acc70
/// `Script::PutNumericIDInDouble` (Xbox PDB): copies the 4 bytes at `id` to the start of the
/// double at `value` (`cdecl`).
pub fn script_put_numeric_id_in_double(e: &mut Engine, id: u32, value: u32) {
    e.call(MEMCPY, &args![value, id, 4u32]);
}

// Typed from 005acc90
/// The inverse of `Script::PutNumericIDInDouble`: copies the first 4 bytes of the double at
/// `value` to `id` (`cdecl`).
pub fn fn_005acc90(e: &mut Engine, id: u32, value: u32) {
    e.call(MEMCPY, &args![id, value, 4u32]);
}
