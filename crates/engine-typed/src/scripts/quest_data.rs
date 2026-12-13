//! `TESQuest`'s own record code and its stage classes' members: failed flag, InitItem, flags,
//! save, load, stage queries, and the stage and stage-item constructors.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `TESQuest`'s quest data (+0x3c), stage list (+0x44), objective list (+0x4c), condition
/// list (+0x54), script locals (+0x5c) and current stage (+0x60).
const DATA: u32 = 0x3c;
const SCRIPT_LOCALS: u32 = 0x5c;
const CURRENT_STAGE: u32 = 0x60;
/// `QuestData`: the flags byte (+0) and the delay time (+4).
const QUEST_FLAGS: u32 = 0;
const QUEST_DELAY: u32 = 4;
/// The quest data flag bits: bit 1 (2), bit 3 (8), bit 4 (0x10) and failed (0x40).
const FLAG_BIT_1: u8 = 0x02;
const FLAG_BIT_3: u8 = 0x08;
const FLAG_BIT_4: u8 = 0x10;
const FLAG_FAILED: u8 = 0x40;
/// `0059e400`: bit 1 of the quest data flags; `00455620`: bit 0 (enabled).
const QUEST_FLAG_2: u32 = 0x0059_e400;
const QUEST_FLAG_ENABLED: u32 = 0x0045_5620;
/// `005a8080`: the address of the quest data (`this + 0x3c`).
const QUEST_DATA_ADDRESS: u32 = 0x005a_8080;
/// `TESQuest`'s vtable slot 0x48 (`AddChange` in the Xbox PDB).
const ADD_CHANGE_SLOT: u32 = 0x48;
/// The change flags: quest flags (2) and stage change (0x80000000); script locals
/// (0x40000000).
const CHANGE_QUEST_FLAGS: u32 = 2;
const CHANGE_QUEST_STAGES: u32 = 0x8000_0000;
const CHANGE_SCRIPT_LOCALS: u32 = 0x4000_0000;
/// `0077a480`: `HUDMainMenu::ShowQuestName` (cdecl, one stack word).
const SHOW_QUEST_NAME: u32 = 0x0077_a480;
/// The form flag bit 3 test (`004013e0`), `TESForm::LoadForm` (`00485110`), the changed flag
/// (`00484ab0`, one stack word), `ForceChange` (`00484b90`, one stack word), `__SaveData`
/// (`00485e20`: the data, its size) and `LoadSimpleStruct` (`004861f0`: file, data, size).
const FORM_FLAG_TEST_BIT_3: u32 = 0x0040_13e0;
const LOAD_FORM: u32 = 0x0048_5110;
const SET_FORM_FLAG_CHANGED: u32 = 0x0048_4ab0;
const FORCE_CHANGE: u32 = 0x0048_4b90;
const SAVE_DATA: u32 = 0x0048_5e20;
const LOAD_DATA: u32 = 0x0048_61f0;
/// The scriptable form (+0x18): save (`0048cca0`), InitItem (`0048cd90`), the script setter
/// (`006ecd40`).
const SCRIPTABLE_SAVE: u32 = 0x0048_cca0;
const SCRIPTABLE_INIT_ITEM: u32 = 0x0048_cd90;
const SCRIPTABLE_SET_SCRIPT: u32 = 0x006e_cd40;
/// The full name (+0x30): save (`00487010`), chunk loader (`00487050`); the icon (+0x24):
/// save (`0048e370`, the chunk tag), chunk loader (`0048e3d0`).
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const FULL_NAME_LOAD_CHUNK: u32 = 0x0048_7050;
const ICON_SAVE: u32 = 0x0048_e370;
const ICON_LOAD_CHUNK: u32 = 0x0048_e3d0;
/// `Script::Run` (`005ac1e0`, four stack words), the locals creation (`005abf60`) and its
/// owner setter (`0087ce80`, one stack word).
const SCRIPT_CREATE_LOCALS: u32 = 0x005a_bf60;
const SCRIPT_SET_OWNER: u32 = 0x0087_ce80;
/// The INI setting object (`011cb81c`) read through `00408d60` (its +4, a bool).
const SETTING_OBJECT: u32 = 0x011c_b81c;
const SETTING_BOOL: u32 = 0x0040_8d60;
/// `0060c9c0`: set/clear the enabled flag.
const SET_ENABLED: u32 = 0x0060_c9c0;
/// `005d43c0`, `005d43e0`, `005f5760`: the stage list, objective list and condition list
/// getters.
const STAGE_LIST: u32 = 0x005d_43c0;
const OBJECTIVE_LIST: u32 = 0x005d_43e0;
const CONDITION_LIST: u32 = 0x005f_5760;
/// `009373f0` reads the byte at `this`; `005dc960` the byte at +1.
const READ_BYTE_0: u32 = 0x0093_73f0;
const READ_BYTE_1: u32 = 0x005d_c960;
/// `00483710`: an empty function, called for each stage while saving.
const STAGE_SAVE: u32 = 0x0048_3710;
/// The file reader: record type (`00472660`), chunk type (`004726b0`), chunk size
/// (`00401660`), chunk data (`00472890`), a dword (`004727f0`), next chunk (`004726f0`) and
/// the byte-swap flag (`00401680`).
const FILE_RECORD_TYPE: u32 = 0x0047_2660;
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_GET_CHUNK_DWORD: u32 = 0x0047_27f0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_SWAP_FLAG: u32 = 0x0040_1680;
/// The save writer's swap flag (`00401500`) and the in-place word swap (`00401080`).
const SAVE_SWAP_FLAG: u32 = 0x0040_1500;
const SWAP_WORD: u32 = 0x0040_1080;
/// `operator new` (`00401000`) and `memset` (`00403d30`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const MEMSET: u32 = 0x0040_3d30;
/// The stage item list of a stage (`00717e50`), the item's script (`0048d150`) and the script's
/// header (`00500940`, `this + 0x18`).
const STAGE_ITEM_LIST: u32 = 0x0071_7e50;
const ITEM_SCRIPT: u32 = 0x0048_d150;
/// The two-byte stage data constructor (`0060f240`) and the list constructor (`0096a2d0`).
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
/// The condition constructor (`00680890`), the script constructor (`005aa0f0`),
/// `TESForm::SetTemporary` (`00484490`) and `memset` (`00403d30`).
const CONDITION_CONSTRUCT: u32 = 0x0068_0890;
const SCRIPT_CONSTRUCT: u32 = 0x005a_a0f0;
const SET_TEMPORARY: u32 = 0x0048_4490;
/// `TESQuestStageItem::InitItem` (`0060fa10`) and `Load` (`0060f6a0`).
const STAGE_ITEM_INIT: u32 = 0x0060_fa10;
const STAGE_ITEM_LOAD: u32 = 0x0060_f6a0;
/// The objective constructor (`005ec090`), its InitItem (`005ec210`), save (`005ec280`),
/// loader (`005ec370`) and owner setter (`00437730`); the target constructor (`0060ff70`), its
/// loader (`00610120`) and an objective's target list (`007d6bb0`).
const OBJECTIVE_CONSTRUCT: u32 = 0x005e_c090;
const OBJECTIVE_INIT_ITEM: u32 = 0x005e_c210;
const OBJECTIVE_SAVE: u32 = 0x005e_c280;
const OBJECTIVE_LOAD: u32 = 0x005e_c370;
const OBJECTIVE_SET_OWNER: u32 = 0x0043_7730;
const TARGET_CONSTRUCT: u32 = 0x0060_ff70;
const TARGET_LOAD: u32 = 0x0061_0120;
const OBJECTIVE_TARGET_LIST: u32 = 0x007d_6bb0;
/// The list insertion (`00905820`, this = the list, one stack word: the address of the item
/// pointer).
const LIST_INSERT: u32 = 0x0090_5820;
/// `TESForm::iFormFlags` bit 3 test (`004013e0`) - the same as `FORM_FLAG_TEST_BIT_3`.
/// The form type of a quest record (`QUST`).
const FORM_TYPE_QUEST: u8 = 0x47;
/// Chunk tags, as the little-endian words the file reader returns.
const CHUNK_FULL: u32 = 0x4c4c_5546;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_QSTA: u32 = 0x4154_5351;
const CHUNK_SCRI: u32 = 0x4952_4353;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_QOBJ: u32 = 0x4a42_4f51;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
const CHUNK_ICON: u32 = 0x4e4f_4349;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_QSDT: u32 = 0x5444_5351;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_INDX: u32 = 0x5844_4e49;
/// The editor ID slot of a quest's vtable and the object-bound slot.
const SLOT_SET_EDITOR_ID: u32 = 0x134;
const SLOT_LOAD_OBJECT_BOUND: u32 = 0xe0;

/// The quest data of `this`.
#[inline]
fn quest_data(this: Ptr) -> u32 {
    this.addr() + DATA
}

/// The item of a list node (`006815c0` returns the node, whose first word is the item).
#[inline]
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(node)
}

#[inline]
fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

#[inline]
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

// Typed from 0060caf0
/// `TESQuest::SetFailed` (Xbox PDB): with `failed` non-zero and the quest not in the state
/// `0059e400` tests (bit 1 of the quest data flags) and not already failed, sets the failed bit
/// (0x40) and bit 1, signals a quest-flags change through vtable slot 0x48 and shows the quest
/// name. With `failed` zero and the failed bit set, clears it and signals the change.
pub fn tes_quest_set_failed(e: &mut Engine, this: Ptr, failed: u8) {
    let data = quest_data(this);
    if failed != 0 && e.call(QUEST_FLAG_2, &args![this]).bool() {
        return;
    }
    let flags = e.mem.u8(data + QUEST_FLAGS);
    if failed != 0 && flags & FLAG_FAILED == 0 {
        e.mem.set_u8(data + QUEST_FLAGS, flags | FLAG_FAILED);
        let flags = e.mem.u8(data + QUEST_FLAGS) | FLAG_BIT_1;
        e.mem.set_u8(data + QUEST_FLAGS, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
        e.call(SHOW_QUEST_NAME, &args![this]);
        return;
    }
    if failed == 0 && e.mem.u8(data + QUEST_FLAGS) & FLAG_FAILED != 0 {
        let flags = e.mem.u8(data + QUEST_FLAGS) & !FLAG_FAILED;
        e.mem.set_u8(data + QUEST_FLAGS, flags);
        e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_FLAGS]);
    }
}

// Typed from 0060cba0
/// The quest's `InitItem` (vtable slot 0x88). Unless the form is flagged (bit 3 of the form
/// flags): runs the script component's `InitItem`; when the form has a script, creates the
/// script locals, hands the script the quest, forces a script-locals change when the locals
/// exist, and enables the quest when the INI setting (`011cb81c`) is on. Then initializes the
/// conditions, every stage (`0060f320`) and every objective, sets the bit `0060cd00` toggles
/// from the quest's enabled state and flags the form (`00484ab0` with 1).
pub fn quest_init_item(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.call(FORM_FLAG_TEST_BIT_3, &args![this]).bool() {
        return;
    }
    e.call(SCRIPTABLE_INIT_ITEM, &args![base + 0x18, this]);
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18)) != 0 {
        let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18));
        let locals = e.call(SCRIPT_CREATE_LOCALS, &args![script]).u32();
        e.mem.set_u32(base + SCRIPT_LOCALS, locals);
        let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, base + 0x18));
        e.call(SCRIPT_SET_OWNER, &args![script, this]);
        if e.mem.u32(base + SCRIPT_LOCALS) != 0 {
            e.call(FORCE_CHANGE, &args![this, CHANGE_SCRIPT_LOCALS]);
        }
        let setting = e.call(SETTING_BOOL, &args![SETTING_OBJECT]).u32();
        if e.mem.u8(setting) != 0 {
            e.call(SET_ENABLED, &args![this, 1u32]);
        }
    }
    let conditions = e.call(CONDITION_LIST, &args![this]).u32();
    if conditions != 0 {
        let conditions = e.call(CONDITION_LIST, &args![this]).u32();
        typed_call!(
            FAMILY,
            0x0068_0a20,
            super::condition::condition_init_item(e, Ptr::new(conditions), this.addr())
        );
    }
    let mut node = e.call(STAGE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        typed_call!(
            FAMILY,
            0x0060_f320,
            stage_init_items(e, Ptr::new(stage), this)
        );
        node = node_next(e, node);
    }
    let mut node = e.call(OBJECTIVE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let objective = node_item(e, node);
        e.call(OBJECTIVE_INIT_ITEM, &args![objective, this]);
        node = node_next(e, node);
    }
    let enabled = e.call(QUEST_FLAG_ENABLED, &args![this]).u8();
    typed_call!(FAMILY, 0x0060_cd00, quest_set_data_bit_4(e, this, enabled));
    e.call(SET_FORM_FLAG_CHANGED, &args![this, 1u32]);
}

// Typed from 0060cd00
/// Sets (`flag` non-zero) or clears bit 4 (0x10) of the quest data flags.
pub fn quest_set_data_bit_4(e: &mut Engine, this: Ptr, flag: u8) {
    let data: u32 = e.call(QUEST_DATA_ADDRESS, &args![this]).u32();
    let flags = e.mem.u8(data + QUEST_FLAGS);
    let flags = if flag != 0 {
        flags | FLAG_BIT_4
    } else {
        flags & !FLAG_BIT_4
    };
    e.mem.set_u8(data + QUEST_FLAGS, flags);
}

// Typed from 0060cd60
/// `TESQuest::Save` (Xbox PDB): starts the form; saves the script component (+0x18), the name
/// (+0x30) and the icon with the `ICON` tag (+0x24); writes the quest data (+0x3c, 8 bytes)
/// with its delay time byte-swapped before and after when the writer swaps; saves the
/// conditions when present, each stage (`00483710`, an empty function) and each objective;
/// closes the form.
pub fn tes_quest_save(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(0x0048_55a0, &args![this]);
    e.call(SCRIPTABLE_SAVE, &args![base + 0x18]);
    e.call(FULL_NAME_SAVE, &args![base + 0x30]);
    e.call(ICON_SAVE, &args![base + 0x24, CHUNK_ICON]);
    if e.call(SAVE_SWAP_FLAG, &args![]).bool() {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    e.call(SAVE_DATA, &args![this, base + DATA, 8u32]);
    if e.call(SAVE_SWAP_FLAG, &args![]).bool() {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    let conditions = e.call(CONDITION_LIST, &args![this]).u32();
    if conditions != 0 {
        let conditions = e.call(CONDITION_LIST, &args![this]).u32();
        typed_call!(
            FAMILY,
            0x0068_0910,
            super::condition::condition_save(e, Ptr::new(conditions))
        );
    }
    let mut node = e.call(STAGE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        e.call(STAGE_SAVE, &args![stage]);
        node = node_next(e, node);
    }
    let mut node = e.call(OBJECTIVE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let objective = node_item(e, node);
        e.call(OBJECTIVE_SAVE, &args![objective]);
        node = node_next(e, node);
    }
    e.call(0x0048_5680, &args![this]);
}

// Typed from 0060ce80
/// Byte-swaps the `float` at `data + 4` (the quest's delay time) in place (`00401080` with a
/// zero flag byte).
pub fn quest_swap_delay(e: &mut Engine, data: Ptr) {
    e.call(SWAP_WORD, &args![data.addr() + QUEST_DELAY, 0u32]);
}

// Typed from 0060ceb0
/// The quest's form loader (vtable slot 0x20). Returns false unless the file's record is a
/// quest (type 0x47). Otherwise `TESForm::LoadForm`, then every chunk: `EDID` to vtable slot
/// 0x134, `OBND` to slot 0xe0, `SCRI` to the script component (+0x18), `FULL` and `ICON` to
/// their components, `DATA` into the quest data (+0x3c, 8 bytes), `QOBJ` (a new
/// `BGSQuestObjective`, 0x24 bytes, added to the objective list), `QSTA` (a new
/// `TESQuestTarget`, 0x48 bytes, added to the current objective's target list, creating an
/// objective when there is none), `INDX` (a new `TESQuestStage`, 0xc bytes, added to the stage
/// list), `QSDT` (a new `TESQuestStageItem`, 0x74 bytes, loaded, given a running index and
/// added to the current stage's item list), the script chunks (`SCDA`, `SLSD`, `SCVR`,
/// `SCRO`, `SCHR`, `SCRV`) to the current stage item's loader, `CNAM` (marks the item as
/// having a log entry) and `CTDA` (a condition for the current item, else the current target,
/// else the quest). After the last chunk the delay time is swapped back when the reader swaps.
///
/// The item loader and the script chunks leave the file on the next unhandled chunk, so those
/// cases do not advance. A `QSDT` chunk with no current stage does not advance either, as in
/// the exe, and so never ends.
pub fn quest_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if e.call(FILE_RECORD_TYPE, &args![file]).u8() != FORM_TYPE_QUEST {
        return false;
    }
    let base = this.addr();
    // The four locals the exe keeps on its stack: current stage, item, target and objective.
    let frame = e.mem.alloc(0x10);
    let (stage_cell, item_cell, target_cell, objective_cell) =
        (frame, frame + 4, frame + 8, frame + 12);
    for cell in [stage_cell, item_cell, target_cell, objective_cell] {
        e.mem.set_u32(cell, 0);
    }
    let mut buffers: Vec<u32> = Vec::new();
    e.call(LOAD_FORM, &args![this, file]);
    e.call(SET_FORM_FLAG_CHANGED, &args![this, 0u32]);
    let mut stage_item_index: u8 = 0;
    loop {
        let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_EDID => {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                let buffer = e.mem.alloc(size);
                buffers.push(buffer);
                e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0x200u32]);
                e.vcall(base, SLOT_SET_EDITOR_ID, &args![buffer]);
            }
            CHUNK_OBND => {
                e.vcall(base, SLOT_LOAD_OBJECT_BOUND, &args![file]);
            }
            CHUNK_SCRI => {
                let value = e.mem.alloc(4);
                buffers.push(value);
                e.mem.set_u32(value, 0);
                e.call(FILE_GET_CHUNK_DWORD, &args![file, value]);
                let script = e.mem.u32(value);
                e.call(SCRIPTABLE_SET_SCRIPT, &args![base + 0x18, script]);
                e.call(SCRIPTABLE_INIT_ITEM, &args![base + 0x18, this]);
            }
            CHUNK_FULL => {
                let component = if base == 0 { 0 } else { base + 0x30 };
                e.call(FULL_NAME_LOAD_CHUNK, &args![component, file]);
            }
            CHUNK_ICON => {
                let component = if base == 0 { 0 } else { base + 0x24 };
                e.call(ICON_LOAD_CHUNK, &args![component, file]);
            }
            CHUNK_DATA => {
                e.call(LOAD_DATA, &args![this, file, base + DATA, 8u32]);
            }
            CHUNK_QOBJ => {
                let objective = new_objective(e);
                e.mem.set_u32(objective_cell, objective);
                e.call(OBJECTIVE_LOAD, &args![objective, file]);
                let list = e.call(OBJECTIVE_LIST, &args![this]).u32();
                e.call(LIST_INSERT, &args![list, objective_cell]);
                e.call(OBJECTIVE_SET_OWNER, &args![objective, this]);
            }
            CHUNK_QSTA => {
                e.mem.set_u32(stage_cell, 0);
                e.mem.set_u32(item_cell, 0);
                let memory = e.call(OPERATOR_NEW, &args![0x48u32]).u32();
                let target = if memory != 0 {
                    e.call(TARGET_CONSTRUCT, &args![memory]).u32()
                } else {
                    0
                };
                e.mem.set_u32(target_cell, target);
                e.call(TARGET_LOAD, &args![target, file]);
                if e.mem.u32(objective_cell) == 0 {
                    let objective = new_objective(e);
                    e.mem.set_u32(objective_cell, objective);
                    let list = e.call(OBJECTIVE_LIST, &args![this]).u32();
                    e.call(LIST_INSERT, &args![list, objective_cell]);
                    e.call(OBJECTIVE_SET_OWNER, &args![objective, this]);
                }
                let objective = e.mem.u32(objective_cell);
                let targets = e.call(OBJECTIVE_TARGET_LIST, &args![objective]).u32();
                e.call(LIST_INSERT, &args![targets, target_cell]);
            }
            CHUNK_INDX => {
                let memory = e.call(OPERATOR_NEW, &args![0x0cu32]).u32();
                let stage = if memory != 0 {
                    typed_call!(
                        FAMILY,
                        0x0060_f210,
                        quest_stage_construct(e, Ptr::new(memory))
                    )
                    .addr()
                } else {
                    0
                };
                e.mem.set_u32(stage_cell, stage);
                typed_call!(
                    FAMILY,
                    0x0060_f440,
                    quest_stage_load_data(e, Ptr::new(stage), file)
                );
                let list = e.call(STAGE_LIST, &args![this]).u32();
                e.call(LIST_INSERT, &args![list, stage_cell]);
            }
            CHUNK_QSDT => {
                if e.mem.u32(stage_cell) != 0 {
                    let memory = e.call(OPERATOR_NEW, &args![0x74u32]).u32();
                    let item = if memory != 0 {
                        typed_call!(
                            FAMILY,
                            0x0060_f520,
                            quest_stage_item_construct(e, Ptr::new(memory))
                        )
                        .addr()
                    } else {
                        0
                    };
                    e.mem.set_u32(item_cell, item);
                    e.call(STAGE_ITEM_LOAD, &args![item, file]);
                    e.call(0x0060_d4b0, &args![item, u32::from(stage_item_index)]);
                    stage_item_index = stage_item_index.wrapping_add(1);
                    let stage = e.mem.u32(stage_cell);
                    let items = e.call(STAGE_ITEM_LIST, &args![stage]).u32();
                    e.call(LIST_INSERT, &args![items, item_cell]);
                }
                // The item loader reads on to the next chunk it does not handle itself.
                continue;
            }
            CHUNK_SCDA | CHUNK_SLSD | CHUNK_SCVR | CHUNK_SCRO | CHUNK_SCHR | CHUNK_SCRV => {
                let item = e.mem.u32(item_cell);
                if item != 0 {
                    e.call(STAGE_ITEM_LOAD, &args![item, file]);
                    continue;
                }
            }
            CHUNK_CNAM => {
                let item = e.mem.u32(item_cell);
                if item != 0 {
                    e.call(0x0060_d490, &args![item, 1u32]);
                }
            }
            CHUNK_CTDA => {
                let item = e.mem.u32(item_cell);
                let target = e.mem.u32(target_cell);
                let conditions = if item != 0 {
                    e.call(STAGE_ITEM_LIST, &args![item]).u32()
                } else if target != 0 {
                    e.call(STAGE_ITEM_LIST, &args![target]).u32()
                } else {
                    e.call(CONDITION_LIST, &args![this]).u32()
                };
                typed_call!(
                    FAMILY,
                    0x0068_0960,
                    super::condition::condition_load(e, Ptr::new(conditions), file)
                );
            }
            _ => {}
        }
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            break;
        }
    }
    if e.call(FILE_SWAP_FLAG, &args![file]).bool() {
        typed_call!(
            FAMILY,
            0x0060_ce80,
            quest_swap_delay(e, Ptr::new(quest_data(this)))
        );
    }
    for buffer in buffers {
        e.mem.free(buffer);
    }
    e.mem.free(frame);
    true
}

/// A new `BGSQuestObjective`: 0x24 bytes from `operator new`, constructed by `005ec090` (0
/// when the allocation fails).
fn new_objective(e: &mut Engine) -> u32 {
    let memory = e.call(OPERATOR_NEW, &args![0x24u32]).u32();
    if memory != 0 {
        e.call(OBJECTIVE_CONSTRUCT, &args![memory]).u32()
    } else {
        0
    }
}

// Typed from 0060d490
/// Stores the byte at +0x65 of a stage item (its has-log-entry byte).
pub fn stage_item_set_log_entry(e: &mut Engine, this: Ptr, has_log_entry: u8) {
    e.mem.set_u8(this.addr() + 0x65, has_log_entry);
}

// Typed from 0060d4b0
/// Stores the byte at +0x64 of a stage item (its index).
pub fn stage_item_set_index(e: &mut Engine, this: Ptr, index: u8) {
    e.mem.set_u8(this.addr() + 0x64, index);
}

// Typed from 0060d510
/// `TESQuest::SetStageDone` (Xbox PDB): finds the stage numbered `stage` and, when found,
/// enables the quest (`0060c9c0` with 1) unless it is in the state `0059e400` tests and
/// `0060d5e0` is false, raises the current stage to `stage` if that is larger, marks the stage
/// done (`0060f4a0` with the quest and 0) and flags a stage change (0x80000000) through
/// vtable slot 0x48. Returns true when the stage was found.
pub fn tes_quest_set_stage_done(e: &mut Engine, this: Ptr, stage: u8) -> bool {
    let mut node = e.call(STAGE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        if e.call(READ_BYTE_0, &args![item]).u8() == stage {
            if !e.call(QUEST_FLAG_2, &args![this]).bool()
                || typed_call!(FAMILY, 0x0060_d5e0, quest_data_bit_3(e, this))
            {
                e.call(SET_ENABLED, &args![this, 1u32]);
            }
            if e.mem.u8(this.addr() + CURRENT_STAGE) < stage {
                e.mem.set_u8(this.addr() + CURRENT_STAGE, stage);
            }
            e.call(0x0060_f4a0, &args![item, this, 0u32]);
            e.vcall(this.addr(), ADD_CHANGE_SLOT, &args![CHANGE_QUEST_STAGES]);
            return true;
        }
        node = node_next(e, node);
    }
    false
}

// Typed from 0060d5e0
/// Bit 3 (8) of the quest data flags.
pub fn quest_data_bit_3(e: &mut Engine, this: Ptr) -> bool {
    let data: u32 = e.call(QUEST_DATA_ADDRESS, &args![this]).u32();
    e.mem.u8(data + QUEST_FLAGS) & FLAG_BIT_3 != 0
}

// Typed from 0060d600
/// The done byte (+1) of the stage numbered `stage`, 0 when there is no such stage.
pub fn tes_quest_stage_done_byte(e: &mut Engine, this: Ptr, stage: u8) -> u8 {
    let mut node = e.call(STAGE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let item = node_item(e, node);
        if e.call(READ_BYTE_0, &args![item]).u8() == stage {
            let item = node_item(e, node);
            return e.call(READ_BYTE_1, &args![item]).u8();
        }
        node = node_next(e, node);
    }
    0
}

// Typed from 0060d670
/// Raises the current stage (+0x60) to the highest stage number among the stages whose done
/// byte (+1) is non-zero, when that is larger.
pub fn tes_quest_raise_current_stage(e: &mut Engine, this: Ptr) {
    let mut highest: u8 = 0;
    let mut node = e.call(STAGE_LIST, &args![this]).u32();
    while node != 0 && !node_is_empty(e, node) {
        let stage = node_item(e, node);
        if e.call(READ_BYTE_1, &args![stage]).bool() {
            let number = e.call(READ_BYTE_0, &args![stage]).u8();
            if number > highest {
                highest = e.call(READ_BYTE_0, &args![stage]).u8();
            }
        }
        node = node_next(e, node);
    }
    if e.mem.u8(this.addr() + CURRENT_STAGE) < highest {
        e.mem.set_u8(this.addr() + CURRENT_STAGE, highest);
    }
}

// Typed from 0060d700
/// `TESQuest::GetCurrentStage` (Xbox PDB): the current stage byte (+0x60).
pub fn tes_quest_current_stage(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + CURRENT_STAGE)
}

// Typed from 0060f210
/// Constructor of a `TESQuestStage` (0xc bytes): the stage data constructor `0060f240`
/// (zeroes the two bytes) and the list constructor `0096a2d0` on `this + 4`. Returns `this`.
pub fn quest_stage_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0060_f240,
        super::quest_records::stage_data_construct(e, this)
    );
    e.call(LIST_CONSTRUCT, &args![this.addr() + 4]);
    this
}

// Typed from 0060f320
/// For a stage of `quest`: initializes every item of its item list (`this + 4`) with
/// `0060fa10` (quest, stage) and clears the byte at +0x10 of the item's script data. Null
/// items are skipped. The exe also counts the items in a local it never reads.
pub fn stage_init_items(e: &mut Engine, this: Ptr, quest: Ptr) {
    let mut node = e.call(STAGE_ITEM_LIST, &args![this]).u32();
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            e.call(STAGE_ITEM_INIT, &args![item, quest, this]);
            let script = e.call(ITEM_SCRIPT, &args![item]).u32();
            let data = typed_call!(
                FAMILY,
                0x0050_0940,
                super::run::plus_18(e, Ptr::new(script))
            );
            e.mem.set_u8(data + 0x10, 0);
        }
        node = node_next(e, node);
    }
}

// Typed from 0060f440
/// Reads the stage data from the file's current chunk when it is `INDX`: an 8-byte chunk is
/// read into a buffer and only its first two bytes are kept; any other size reads two bytes
/// straight into `this` (stage number and done byte).
pub fn quest_stage_load_data(e: &mut Engine, this: Ptr, file: Ptr) {
    if file.is_null() {
        return;
    }
    if e.call(FILE_CHUNK_TYPE, &args![file]).u32() != CHUNK_INDX {
        return;
    }
    if e.call(FILE_CHUNK_SIZE, &args![file]).u32() == 8 {
        let buffer = e.mem.alloc(8);
        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 8u32]);
        let done = e.mem.u8(buffer + 1);
        let index = e.mem.u8(buffer);
        e.mem.free(buffer);
        e.mem.set_u8(this.addr() + 1, done);
        e.mem.set_u8(this.addr(), index);
    } else {
        e.call(FILE_GET_CHUNK_DATA, &args![file, this, 2u32]);
    }
}

// Typed from 0060f520
/// Constructor of a `TESQuestStageItem` (0x74 bytes): constructs the condition list (+4) and
/// the embedded `Script` (+0xc), zeroes the first byte (`memset`), the file offset (+0x60),
/// flags the script (`00484ab0` with 0), marks it temporary and sets the byte at +0x10 of its
/// data to 1, and clears the owner, log date, next-quest pointers, index and has-log-entry
/// byte. Returns `this`.
pub fn quest_stage_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(CONDITION_CONSTRUCT, &args![base + 4]);
    e.call(SCRIPT_CONSTRUCT, &args![base + 0xc]);
    e.call(MEMSET, &args![this, 0u32, 1u32]);
    e.mem.set_u32(base + 0x70, 0);
    e.call(SET_FORM_FLAG_CHANGED, &args![base + 0xc, 0u32]);
    e.call(SET_TEMPORARY, &args![base + 0xc]);
    let data = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(base + 0xc))
    );
    e.mem.set_u8(data + 0x10, 1);
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x68, 0);
    e.mem.set_u32(base + 0x6c, 0);
    e.mem.set_u8(base + 0x64, 0);
    e.mem.set_u8(base + 0x65, 0);
    this
}

// Typed from 0060f4a0
/// Marks a stage done (`TESQuest::SetStageDone` calls it with the quest and 0): when the stage
/// is not done yet, or `quest` is given and its bit 3 is set, sets the done byte (+1) and runs
/// `0060fb60` with `force` on every non-null item of the stage's item list. The walk stops at
/// a null node.
pub fn quest_stage_mark_done(e: &mut Engine, this: Ptr, quest: Ptr, force: u8) {
    // The seam at `0x0060F4A9` (JIP LN NVSE's SetQuestStage), in place of the done tests: an
    // answer of 0 stops, any other answer goes on.
    let answer = if e.hook_users(engine_core::extend::Hook::SetQuestStage) != 0 {
        e.site(0x0060_f4a9, &[this.addr(), quest.addr()])
    } else {
        None
    };
    match answer {
        Some(0) => return,
        Some(_) => {}
        None => {
            if e.call(READ_BYTE_1, &args![this]).bool()
                && (quest.is_null()
                    || !typed_call!(FAMILY, 0x0060_d5e0, quest_data_bit_3(e, quest)))
            {
                return;
            }
        }
    }
    e.mem.set_u8(this.addr() + 1, 1);
    let mut node = e.call(STAGE_ITEM_LIST, &args![this]).u32();
    while node != 0 {
        let first = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(first);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if item != 0 {
            e.call(0x0060_fb60, &args![item, u32::from(force)]);
        }
    }
}
