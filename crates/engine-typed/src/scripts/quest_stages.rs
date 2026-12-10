//! A quest stage item's record code: its `Load`, its `InitItem`, the "set done" that `SetStage`
//! reaches, its two flag tests and the log entry it looks up.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The file reader: chunk type (`004726b0`), chunk size (`00401660`), chunk data (`00472890`),
/// a dword (`004727f0`), next chunk (`004726f0`), byte-swap flag (`00401680`) and the record's
/// offset (`00467bb0`).
const FILE_CHUNK_TYPE: u32 = 0x0047_26b0;
const FILE_CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_GET_CHUNK_DWORD: u32 = 0x0047_27f0;
const FILE_NEXT_CHUNK: u32 = 0x0047_26f0;
const FILE_SWAP_FLAG: u32 = 0x0040_1680;
const FILE_RECORD_OFFSET: u32 = 0x0046_7bb0;
/// `operator new` (`00401000`) and the `memset` wrapper (`00403d30`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const MEMSET: u32 = 0x0040_3d30;
/// `00414220` (this = the script header): swaps it in place.
const SCRIPT_HEADER_SWAP: u32 = 0x0041_4220;
/// `Script::SetCompileData` (`005aae70`: size, data).
const SCRIPT_SET_COMPILE_DATA: u32 = 0x005a_ae70;
/// `ScriptVariable` constructor (`005e28b0`) and the global naming the variable the loader
/// filled last (`011cb8ec`).
const SCRIPT_VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const CURRENT_SCRIPT_VARIABLE: u32 = 0x011c_b8ec;
/// The `SCRIPT_REFERENCED_OBJECT` constructor (`00500910`), the word at +0x44 / +0x4c getters
/// (`005d43c0`, `005d43e0`) and the list insertion (`00905820`).
const REFERENCED_OBJECT_CONSTRUCT: u32 = 0x0050_0910;
const WORD_AT_44: u32 = 0x005d_43c0;
const WORD_AT_4C: u32 = 0x005d_43e0;
const LIST_INSERT: u32 = 0x0090_5820;
/// `004037f0` (this = a `BSStringT`): sets it from a string.
const STRING_SET: u32 = 0x0040_37f0;
/// `00717e50`: the item's condition list (`this + 4`).
const CONDITIONS_OF: u32 = 0x0071_7e50;
/// The item's fields: the result script (+0xc), the conditions (+4), the record offset
/// (+0x60), the index (+0x64), the has-log-entry byte (+0x65), the log date (+0x68), the owner
/// (+0x6c) and the next quest (+0x70).
const RESULT_SCRIPT: u32 = 0x0c;
const RECORD_OFFSET: u32 = 0x60;
const ITEM_INDEX: u32 = 0x64;
const HAS_LOG_ENTRY: u32 = 0x65;
const LOG_DATE: u32 = 0x68;
const ITEM_OWNER: u32 = 0x6c;
const NEXT_QUEST: u32 = 0x70;
/// Chunk tags, as the little-endian words the file reader returns.
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCDA: u32 = 0x4144_4353;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_QSDT: u32 = 0x5444_5351;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_NAM0: u32 = 0x304d_414e;
const CHUNK_CNAM: u32 = 0x4d41_4e43;
/// The thread's InitItem error count: get (`0046e8a0`) and set (`004fffe0`), the warnings'
/// disabler (`0043b2b0`) and `Script::InitItem` (`005ab400`).
const GET_ERROR_COUNT: u32 = 0x0046_e8a0;
const SET_ERROR_COUNT: u32 = 0x004f_ffe0;
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
const SCRIPT_INIT_ITEM: u32 = 0x005a_b400;
/// The warning printer (`005b5e40`) and its formats.
const WARNING: u32 = 0x005b_5e40;
const MSG_INIT_ITEM_ERRORS: u32 = 0x0104_ae98;
const MSG_NO_NEXT_QUEST: u32 = 0x0104_ae54;
const MSG_ALREADY_LOGGED: u32 = 0x0104_af30;
/// `009373f0`: the byte at `this`.
const READ_BYTE_0: u32 = 0x0093_73f0;
/// `__RTDynamicCast` (`00ec43fb`) and the RTTI type descriptors of `TESForm` and `TESQuest`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_QUEST: u32 = 0x0118_6500;
/// `TESForm::GetFile` (`00484e60`), `AddCompileIndex` (`00485d50`) and the lookup
/// (`004839c0`).
const FORM_GET_FILE: u32 = 0x0048_4e60;
const FORM_ADD_COMPILE_INDEX: u32 = 0x0048_5d50;
const LOOKUP_FORM_BY_ID: u32 = 0x0048_39c0;
/// `0057bd60` (one stack word): stores it at `this + 0x70`.
const SET_WORD_AT_70: u32 = 0x0057_bd60;
/// The editor ID slot of a form's vtable.
const SLOT_EDITOR_ID: u32 = 0x130;
/// `0060d5e0`: bit 3 of the quest data flags; `0060ca30`: the completed setter.
const QUEST_FLAG_BIT_3: u32 = 0x0060_d5e0;
const QUEST_SET_COMPLETED: u32 = 0x0060_ca30;
/// The player pointer and what its stage log uses: the active quest (`005cbb50`), its setter
/// (`009529d0`) and the stage item add (`009528c0`).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_ACTIVE_QUEST: u32 = 0x005c_bb50;
const PLAYER_SET_ACTIVE_QUEST: u32 = 0x0095_29d0;
const PLAYER_ADD_QUEST_STAGE_ITEM: u32 = 0x0095_28c0;
/// The calendar (`011de7b8`) and its year (`00867c60`), month (`00867d20`) and day
/// (`00867d60`) getters; the date constructor (`004b0fc0`: day, month, year).
const CALENDAR: u32 = 0x011d_e7b8;
const CALENDAR_YEAR: u32 = 0x0086_7c60;
const CALENDAR_MONTH: u32 = 0x0086_7d20;
const CALENDAR_DAY: u32 = 0x0086_7d60;
const DATE_CONSTRUCT: u32 = 0x004b_0fc0;
/// `Script::GetProcessScripts` (`005ac740`), the extra data list's script locals
/// (`00418830`) and `Script::Run` (`005ac1e0`).
const PROCESS_SCRIPTS: u32 = 0x005a_c740;
const GET_SCRIPT_LOCALS: u32 = 0x0041_8830;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
/// `TESForm::GetThreadSafeFile` (`004739b0`), `TESFile::SetOffset` (`004723a0`), the file's
/// record type (`00472660`), the form type (`00401170`) and the form type table
/// (`01187000`).
const FILE_THREAD_SAFE: u32 = 0x0047_39b0;
const FILE_SET_OFFSET: u32 = 0x0047_23a0;
const FILE_FORM_TYPE: u32 = 0x0047_2660;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_TYPE_TABLE: u32 = 0x0118_7000;
/// The log-entry cache: the item and its text (`011cb86c`, `011cb8a0`).
const LOG_ENTRY_ITEM: u32 = 0x011c_b86c;
const LOG_ENTRY_TEXT: u32 = 0x011c_b8a0;

// Typed from 0060f6a0
/// `TESQuestStageItem::Load` (Xbox PDB): reads the file's current chunk into the item, then
/// moves to the next chunk. False for a null file. `SCHR` fills the result script's header
/// (+0xc + 0x18, swapped in place when the reader swaps), `SCDA` hands a zeroed copy of the
/// chunk to `Script::SetCompileData`, `SLSD` creates a `ScriptVariable` (0x20 bytes, remembered
/// in the global `011cb8ec`), loads it and adds it to the script's variable list, `SCVR` names
/// that variable (+0x18, up to 0x200 bytes), `SCRO` / `SCRV` add a referenced object holding
/// the chunk's dword at +8 / +0xc, `QSDT` stores the record's file offset (+0x60) and reads the
/// flags byte (+0). Then, after a successful move to the next chunk, a `NAM0` chunk gives the
/// next quest (+0x70, as a form ID) and the reader moves once more. Returns whether the last
/// move succeeded.
pub fn stage_item_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if file.is_null() {
        return false;
    }
    let script = this.addr() + RESULT_SCRIPT;
    match e.call(FILE_CHUNK_TYPE, &args![file]).u32() {
        CHUNK_SCHR => {
            let header = typed_call!(
                FAMILY,
                0x0050_0940,
                super::run::plus_18(e, Ptr::new(script))
            );
            e.call(FILE_GET_CHUNK_DATA, &args![file, header, 0u32]);
            if e.call(FILE_SWAP_FLAG, &args![file]).bool() {
                let header = typed_call!(
                    FAMILY,
                    0x0050_0940,
                    super::run::plus_18(e, Ptr::new(script))
                );
                e.call(SCRIPT_HEADER_SWAP, &args![header]);
            }
        }
        CHUNK_SCDA => {
            let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
            e.with_stack(size, |e, buffer| {
                e.call(MEMSET, &args![buffer, 0u32, size]);
                e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                e.call(SCRIPT_SET_COMPILE_DATA, &args![script, size, buffer]);
            });
        }
        CHUNK_SLSD | CHUNK_SCVR => {
            if e.call(FILE_CHUNK_TYPE, &args![file]).u32() == CHUNK_SLSD {
                let memory = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
                let variable = if memory != 0 {
                    e.call(SCRIPT_VARIABLE_CONSTRUCT, &args![memory]).u32()
                } else {
                    0
                };
                e.set_global(CURRENT_SCRIPT_VARIABLE, variable);
                let variable: u32 = e.global(CURRENT_SCRIPT_VARIABLE);
                typed_call!(
                    FAMILY,
                    0x005e_2a20,
                    super::run_manager::script_variable_load(e, Ptr::new(variable), file)
                );
                let list = e.call(WORD_AT_4C, &args![script]).u32();
                e.call(LIST_INSERT, &args![list, CURRENT_SCRIPT_VARIABLE]);
            } else if e.global::<u32>(CURRENT_SCRIPT_VARIABLE) != 0 {
                let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                e.with_stack(size, |e, buffer| {
                    e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, 0x200u32]);
                    let variable: u32 = e.global(CURRENT_SCRIPT_VARIABLE);
                    e.call(STRING_SET, &args![variable + 0x18, buffer, 0u32]);
                });
            }
        }
        CHUNK_SCRO => load_referenced_object(e, this, file, 0x08),
        CHUNK_SCRV => load_referenced_object(e, this, file, 0x0c),
        CHUNK_QSDT => {
            let offset = e.call(FILE_RECORD_OFFSET, &args![file]).u32();
            e.mem.set_u32(this.addr() + RECORD_OFFSET, offset);
            e.call(FILE_GET_CHUNK_DATA, &args![file, this, 1u32]);
        }
        _ => {}
    }
    if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
        return false;
    }
    if e.call(FILE_CHUNK_TYPE, &args![file]).u32() == CHUNK_NAM0 {
        let next = e.with_stack(4, |e, value| {
            e.call(FILE_GET_CHUNK_DWORD, &args![file, value]);
            e.mem.u32(value.addr())
        });
        e.mem.set_u32(this.addr() + NEXT_QUEST, next);
        if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
            return false;
        }
    }
    true
}

/// A new `SCRIPT_REFERENCED_OBJECT` (0 when the allocation fails) whose word at `field` is the
/// chunk's dword, added to the result script's referenced-object list.
fn load_referenced_object(e: &mut Engine, this: Ptr, file: Ptr, field: u32) {
    let memory = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    let object = if memory != 0 {
        e.call(REFERENCED_OBJECT_CONSTRUCT, &args![memory]).u32()
    } else {
        0
    };
    e.with_stack(8, |e, frame| {
        let (cell, value) = (frame.addr(), frame.addr() + 4);
        e.mem.set_u32(cell, object);
        e.call(FILE_GET_CHUNK_DWORD, &args![file, value]);
        let word = e.mem.u32(value);
        e.mem.set_u32(object + field, word);
        let list = e
            .call(WORD_AT_44, &args![this.addr() + RESULT_SCRIPT])
            .u32();
        e.call(LIST_INSERT, &args![list, cell]);
    });
}

// Typed from 0060fa10
/// The stage item's `InitItem`: initializes the item's conditions when it has them, then the
/// result script with warnings disabled and the thread's error count cleared; when that count
/// is non-zero afterwards it prints a warning with the stage number, the quest's editor ID and
/// form ID. The count is put back. The owner (+0x6c) becomes the quest cast to `TESQuest`; a
/// next quest form ID (+0x70) is adjusted to the quest's file, looked up, cast to `TESQuest`
/// (with a warning when that fails) and stored back (`0057bd60`).
pub fn stage_item_init_item(e: &mut Engine, this: Ptr, quest: Ptr, stage: Ptr) {
    if e.call(CONDITIONS_OF, &args![this]).u32() != 0 {
        let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
        typed_call!(
            FAMILY,
            0x0068_0a20,
            super::condition::condition_init_item(e, Ptr::new(conditions), quest.addr())
        );
    }
    let saved_errors = e.call(GET_ERROR_COUNT, &args![]).u32();
    e.call(DISABLE_WARNINGS, &args![1u32]);
    e.call(SET_ERROR_COUNT, &args![0u32]);
    let script = e.call(ITEM_SCRIPT, &args![this]).u32();
    e.call(SCRIPT_INIT_ITEM, &args![script, quest]);
    e.call(DISABLE_WARNINGS, &args![0u32]);
    let errors = e.call(GET_ERROR_COUNT, &args![]).u32();
    e.call(SET_ERROR_COUNT, &args![saved_errors]);
    if errors != 0 {
        let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, quest));
        let editor_id = e.vcall(quest.addr(), SLOT_EDITOR_ID, &args![]).u32();
        let number = e.call(READ_BYTE_0, &args![stage]).u8();
        e.call(
            WARNING,
            &args![MSG_INIT_ITEM_ERRORS, u32::from(number), editor_id, form_id],
        );
    }
    let owner = e
        .call(
            DYNAMIC_CAST,
            &args![quest, 0u32, TYPE_TES_FORM, TYPE_TES_QUEST, 0u32],
        )
        .u32();
    e.mem.set_u32(this.addr() + ITEM_OWNER, owner);
    let next = e.mem.u32(this.addr() + NEXT_QUEST);
    if next == 0 {
        return;
    }
    e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), next);
        let file = e.call(FORM_GET_FILE, &args![quest, 0xffff_ffffu32]).u32();
        e.call(FORM_ADD_COMPILE_INDEX, &args![cell, file]);
        let form_id = e.mem.u32(cell.addr());
        let form = e.call(LOOKUP_FORM_BY_ID, &args![form_id]).u32();
        let found = e
            .call(
                DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_QUEST, 0u32],
            )
            .u32();
        if found == 0 {
            let form_id = e.mem.u32(cell.addr());
            e.call(WARNING, &args![MSG_NO_NEXT_QUEST, form_id]);
        }
        e.call(SET_WORD_AT_70, &args![this, found]);
    });
}

/// `0048d150`: the item's result script (+0xc).
const ITEM_SCRIPT: u32 = 0x0048_d150;

// Typed from 0060fb60
/// Marks a stage item done (`0060f4a0` calls it for each item of a stage with its flag). An item
/// that already has a log date and an owner whose quest bit 3 is clear only prints a warning.
/// Unless `force` is set, the item's conditions must hold for the player. Then: a new 4-byte
/// date from the calendar's day, month and year becomes the log date (+0x68; null when the
/// allocation fails); flag bit 0 completes the owner quest and bit 1 fails it, each clearing
/// the player's active quest when it is the owner; an item with a log entry is added to the
/// player's log; with script processing on and a result script whose header's data size is not
/// zero, the header's quest-script byte is cleared and the script runs on the player with the
/// player's script locals.
pub fn stage_item_set_done(e: &mut Engine, this: Ptr, force: u8) {
    let owner = e.mem.u32(this.addr() + ITEM_OWNER);
    if e.mem.u32(this.addr() + LOG_DATE) != 0
        && owner != 0
        && !e.call(QUEST_FLAG_BIT_3, &args![owner]).bool()
    {
        e.call(WARNING, &args![MSG_ALREADY_LOGGED]);
        return;
    }
    if force == 0 {
        let player: u32 = e.global(PLAYER);
        let conditions = e.call(CONDITIONS_OF, &args![this]).u32();
        if !typed_call!(
            FAMILY,
            0x0068_0c30,
            super::condition::condition_is_true(e, Ptr::new(conditions), player, 0)
        ) {
            return;
        }
    }
    let memory = e.call(OPERATOR_NEW, &args![4u32]).u32();
    let date = if memory != 0 {
        let year = e.call(CALENDAR_YEAR, &args![CALENDAR]).u32();
        let month = e.call(CALENDAR_MONTH, &args![CALENDAR]).u32();
        let day = e.call(CALENDAR_DAY, &args![CALENDAR]).u8();
        // MOVSX CX,AL; MOVZX EDX,CX: the day byte sign-extended to 16 bits.
        let day = u32::from(i16::from(day as i8) as u16);
        e.call(DATE_CONSTRUCT, &args![memory, day, month, year])
            .u32()
    } else {
        0
    };
    e.mem.set_u32(this.addr() + LOG_DATE, date);
    if typed_call!(FAMILY, 0x0060_fd70, stage_item_completes(e, this))
        && e.mem.u32(this.addr() + ITEM_OWNER) != 0
    {
        let owner = e.mem.u32(this.addr() + ITEM_OWNER);
        e.call(QUEST_SET_COMPLETED, &args![owner, 1u32]);
        clear_active_quest_if_owner(e, this);
    }
    if typed_call!(FAMILY, 0x0060_fd90, stage_item_fails(e, this))
        && e.mem.u32(this.addr() + ITEM_OWNER) != 0
    {
        let owner = e.mem.u32(this.addr() + ITEM_OWNER);
        e.call(0x0060_caf0, &args![owner, 1u32]);
        clear_active_quest_if_owner(e, this);
    }
    if e.mem.u8(this.addr() + HAS_LOG_ENTRY) != 0 {
        let player: u32 = e.global(PLAYER);
        e.call(PLAYER_ADD_QUEST_STAGE_ITEM, &args![player, this]);
    }
    let script = e.call(ITEM_SCRIPT, &args![this]).u32();
    if !e.call(PROCESS_SCRIPTS, &args![]).bool() || script == 0 {
        return;
    }
    let header = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(script))
    );
    if e.mem.u32(header + 8) == 0 {
        return;
    }
    let header = typed_call!(
        FAMILY,
        0x0050_0940,
        super::run::plus_18(e, Ptr::new(script))
    );
    e.mem.set_u8(header + 0x10, 0);
    let player: u32 = e.global(PLAYER);
    let extra = e.call(WORD_AT_44, &args![player]).u32();
    let locals = e.call(GET_SCRIPT_LOCALS, &args![extra]).u32();
    let player: u32 = e.global(PLAYER);
    e.call(SCRIPT_RUN, &args![script, player, locals, 0u32, 1u32]);
}

/// Clears the player's active quest when it is the item's owner.
fn clear_active_quest_if_owner(e: &mut Engine, this: Ptr) {
    let player: u32 = e.global(PLAYER);
    let active = e.call(PLAYER_ACTIVE_QUEST, &args![player]).u32();
    if e.mem.u32(this.addr() + ITEM_OWNER) == active {
        let player: u32 = e.global(PLAYER);
        e.call(PLAYER_SET_ACTIVE_QUEST, &args![player, 0u32]);
    }
}

// Typed from 0060fd70
/// Bit 0 of the item's flags byte: `SetDone` completes the owner quest when it is set.
pub fn stage_item_completes(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) & 1 != 0
}

// Typed from 0060fd90
/// Bit 1 of the item's flags byte: `SetDone` fails the owner quest when it is set.
pub fn stage_item_fails(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) & 2 != 0
}

// Typed from 0060fdb0
/// `TESQuestStageItem::GetLogEntry` (`RET 4`, the quest): 0 without a quest. Unless this item
/// is the one the cache holds, it becomes it and the cached text is emptied; then 0 when the
/// quest has no file or the item no record offset, when the thread-safe file can't seek to the
/// offset, or when the record's type is not the quest's. The record's chunks are walked: each
/// `QSDT` counts a stage item, the one whose count is the item's index marking the next
/// `CNAM`s, whose text is cached; the walk stops once the cache holds text or at the last
/// chunk. Answers the cached text, 0 when it is empty.
pub fn stage_item_get_log_entry(e: &mut Engine, this: Ptr, quest: u32) -> u32 {
    if quest == 0 {
        return 0;
    }
    if this.addr() != e.global::<u32>(LOG_ENTRY_ITEM) {
        e.set_global::<u32>(LOG_ENTRY_ITEM, this.addr());
        e.call(STRING_SET, &args![LOG_ENTRY_TEXT, 0u32, 0u32]);
        let file = e.call(FORM_GET_FILE, &args![quest, 0xffff_ffffu32]).u32();
        if file == 0 || e.mem.u32(this.addr() + RECORD_OFFSET) == 0 {
            return 0;
        }
        let file = e.call(FILE_THREAD_SAFE, &args![file]).u32();
        let offset = e.mem.u32(this.addr() + RECORD_OFFSET);
        if e.call(FILE_SET_OFFSET, &args![file, offset]).u32() as u8 == 0 {
            return 0;
        }
        let record = u32::from(e.call(FILE_FORM_TYPE, &args![file]).u32() as u8);
        let quest_type = e.call(FORM_TYPE, &args![quest]).u32();
        let expected = e
            .mem
            .u8(FORM_TYPE_TABLE.wrapping_add(quest_type.wrapping_mul(0xc)));
        if record != u32::from(expected) {
            return 0;
        }
        let mut marked = false;
        let mut index = 0u8;
        loop {
            let chunk = e.call(FILE_CHUNK_TYPE, &args![file]).u32();
            if chunk == 0 {
                break;
            }
            if chunk == CHUNK_CNAM {
                if marked {
                    let size = e.call(FILE_CHUNK_SIZE, &args![file]).u32();
                    e.with_stack(size, |e, buffer| {
                        e.call(FILE_GET_CHUNK_DATA, &args![file, buffer, size]);
                        e.call(STRING_SET, &args![LOG_ENTRY_TEXT, buffer, 0u32]);
                    });
                }
            } else if chunk == CHUNK_QSDT {
                if index == e.mem.u8(this.addr() + ITEM_INDEX) {
                    marked = true;
                }
                index = index.wrapping_add(1);
            }
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, LOG_ENTRY_TEXT)
            ) != 0
            {
                break;
            }
            if !e.call(FILE_NEXT_CHUNK, &args![file]).bool() {
                break;
            }
        }
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, LOG_ENTRY_TEXT)
    ) != 0
    {
        typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, LOG_ENTRY_TEXT)
        )
    } else {
        0
    }
}
