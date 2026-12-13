//! The third batch of `tesscriptfunctions_p4`: `005cbb50` to `005cd910` (the quest target and
//! log commands, Lock and Unlock, the package commands, flames, `MoveTo` and the remaining
//! commands).

use super::{
    cast_form, cast_to_actor, console_print, echo_enabled, parse_into, parse_text,
    saved_acquire_object, this_condition, this_condition_or_false, ScriptArgs,
};
use crate::scripts::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `operator new` (`size`), `cdecl`.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// Copies an `NiPoint3` into `this + 0x58` (`thiscall`, `RET 4`).
const SET_TRANSLATE: u32 = 0x0044_0460;
/// Size of the stack buffer the editor ID commands parse their text into.
const TEXT_BUFFER_SIZE: u32 = 0x200;
/// `this + 0x44`: the extra data list of a reference.
const EXTRA_DATA_LIST: u32 = 0x005d_43c0;
/// `thiscall` on a reference (`action`): whether the action is set.
const HAS_ACTION: u32 = 0x0057_2d30;
/// `thiscall` (unnamed): the byte at `+4` of a form, its form type.
const FORM_GET_TYPE: u32 = 0x0040_1170;
/// `PlayerCharacter::GetCurrentTargetList` (Xbox PDB), `thiscall` on the player.
const PLAYER_GET_CURRENT_TARGET_LIST: u32 = 0x0095_2ba0;
/// `TESQuestTarget::GetReference` (Xbox PDB), `thiscall` (`which`, 0 or 1).
const QUEST_TARGET_GET_REFERENCE: u32 = 0x0061_01b0;
/// `*(this + 4)` of a string global: its text (`thiscall`).
const BS_STRING_TEXT: u32 = 0x0040_3df0;
/// `__mbsnbcpy` (`dest, source, count`), `cdecl`: returns `dest`.
const MBS_NB_CPY: u32 = 0x00ec_a903;
/// `memset` (`dest, value, count`), `cdecl`.
const MEMSET: u32 = 0x0040_3d30;
/// `thiscall` on a two-word list head (`modelloader`-style unnamed
/// constructor): sets both words to 0.
const LIST_HEAD_CONSTRUCT: u32 = 0x0096_a2d0;
/// `thiscall` on a list head (unnamed): frees its nodes.
const LIST_HEAD_DESTROY: u32 = 0x0046_ffb0;
/// `cdecl` (unnamed; `list head, quest, flag, 0, 0`): fills the list head
/// with the entries of the player's quest log; `quest` (0 for all quests)
/// restricts them to one quest.
const QUEST_LOG_FILL_LIST: u32 = 0x0060_d8f0;
/// `thiscall` (unnamed): the dword at `+0x6c` of a quest log entry.
const ENTRY_GET_FIELD_6C: u32 = 0x005e_3fa0;
/// `TESQuestStageItem::GetLogEntry` (the engine map's name; `thiscall` on
/// the log entry, `RET 4`, the dword at `+0x6c` as argument): the text of
/// the entry.
const ENTRY_GET_TEXT: u32 = 0x0060_fdb0;
/// `thiscall` (unnamed): the word at `+2` of a date.
const DATE_GET_WORD_2: u32 = 0x004b_1050;
/// `thiscall` (unnamed): the first result of `004b1190` applied to the word
/// at `+0` of a date, an index into the table of string objects at
/// [`MONTH_TABLE`].
const DATE_GET_MONTH_INDEX: u32 = 0x004b_10a0;
/// `thiscall` (unnamed): the second result (a word) of `004b1190` applied to
/// the word at `+0` of a date.
const DATE_GET_DAY: u32 = 0x004b_1070;
/// `thiscall` (the engine map calls it `MapMarkerData::GetLocationName`, a
/// name identical-code folding put on it): the text of a string object
/// (`NiFixedString`-like, read through `NiPointer`) or the empty string.
const STRING_TEXT_OR_EMPTY: u32 = 0x0040_8da0;
/// `thiscall` on a `BSSimpleArray` of 0x10-byte elements (unnamed; `index`):
/// the address of the element.
const ARRAY_ELEMENT_ADDRESS: u32 = 0x0055_8dd0;

/// `Script::SetActionFlag` (Xbox PDB), `cdecl` (`target, extra data list,
/// flag`).
const SET_ACTION_FLAG: u32 = 0x005a_c750;
/// `MobileObject::IsinDialogue` (Xbox PDB), `thiscall`.
const IS_IN_DIALOGUE: u32 = 0x0093_36c0;
/// `Actor::GetPackageSetAsPcurrent` (Xbox PDB), `thiscall`.
const GET_PACKAGE_SET_AS_PCURRENT: u32 = 0x0088_1510;
/// `TESPackage::GetIsCreated` (Xbox PDB), `thiscall`.
const PACKAGE_GET_IS_CREATED: u32 = 0x0067_4d40;
/// `ExtraDataList::GetPackageExtra` (Xbox PDB), `thiscall`.
const GET_PACKAGE_EXTRA: u32 = 0x0041_cb10;
/// `ExtraDataList::RemovePackageExtra` (Xbox PDB), `thiscall`.
const REMOVE_PACKAGE_EXTRA: u32 = 0x0041_cc60;
/// `thiscall` on a package (unnamed): the dword at `+0x18`, its procedure
/// type (-1 when not yet calculated).
const PACKAGE_GET_PROCEDURE_TYPE: u32 = 0x0096_11e0;
/// `thiscall` on a reference (unnamed, the unit; `RET 0`): the
/// value `TESPackage::CalculateProcedureType` is given.
const REFERENCE_PROCEDURE_VALUE: u32 = 0x0056_9b80;
/// `TESPackage::CalculateProcedureType` (Xbox PDB), `thiscall` on the
/// package (`value`).
const PACKAGE_CALCULATE_PROCEDURE_TYPE: u32 = 0x0067_77b0;
/// `thiscall` on a package (unnamed, the unit; `flag`).
const PACKAGE_SET_FLAG: u32 = 0x0067_4e00;
/// `thiscall` on a reference (unnamed): the address of the dword at `+0x24`,
/// the reference's rotation (three floats).
const REFERENCE_ROTATION: u32 = 0x0043_0830;
/// `thiscall` on a reference (unnamed): the dword at `+0x40`, its cell.
const REFERENCE_PARENT_CELL: u32 = 0x008d_6f30;
/// `TESObjectREFR::GetWorldSpace` (Xbox PDB), `thiscall`.
const REFERENCE_GET_WORLD_SPACE: u32 = 0x0057_5d70;
/// `TESObjectREFR::SetPackageStartLocation` (Xbox PDB), `thiscall` (`world
/// space, cell, position, angle`).
const SET_PACKAGE_START_LOCATION: u32 = 0x0056_ae10;
/// `Calendar::GetHour` (Xbox PDB), `thiscall` on [`CALENDAR`]: the hour in
/// `ST0`.
const CALENDAR_GET_HOUR: u32 = 0x0086_7da0;
/// `thiscall` on a process (unnamed, `pathfinding`; `float`).
const PROCESS_SET_HOUR: u32 = 0x0069_3d50;
/// `ProcessLists::RemoveReference` (Xbox PDB), `thiscall` on
/// [`PROCESS_LISTS`] (`reference, value`).
const PROCESS_LISTS_REMOVE_REFERENCE: u32 = 0x0096_d470;
/// `ProcessLists::AddReference` (Xbox PDB), `thiscall` on [`PROCESS_LISTS`]
/// (`reference, value, 0, 0, 0`).
const PROCESS_LISTS_ADD_REFERENCE: u32 = 0x0096_d450;
/// `thiscall` on [`PROCESS_LISTS`] (unnamed, the unit; `actor,
/// 0`).
const PROCESS_LISTS_REMOVE_ACTOR: u32 = 0x0097_2840;
/// `thiscall` on [`PROCESS_LISTS`] (unnamed, the unit; `v2, v1,
/// actor, v0, 0, -1`): answers `AL`.
const PROCESS_LISTS_QUERY: u32 = 0x0097_2600;
/// `PlayerCharacter::GetAnimation` (Xbox PDB), `thiscall` (`first person`).
const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
/// `Animation::SpecialIdleFree` (Xbox PDB), `thiscall` (`1, 0`).
const SPECIAL_IDLE_FREE: u32 = 0x0049_8910;
/// `Actor::GetOutofFurnitureQuick` (Xbox PDB), `thiscall`.
const GET_OUT_OF_FURNITURE_QUICK: u32 = 0x0088_d640;
/// `TESObjectREFR::AddAddonNodes` (Xbox PDB), `cdecl` (`node`): `AL`.
const ADD_ADDON_NODES: u32 = 0x0057_7e20;
/// `TESObjectREFR::RemoveAddonNodes` (Xbox PDB), `cdecl` (`node`): `AL`.
const REMOVE_ADDON_NODES: u32 = 0x0057_8300;
/// `NiAVObject::UpdateProperties` (Xbox PDB), `thiscall`.
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `NiUpdateData` constructor (the unit, unnamed), `thiscall`
/// (`time`, two bytes), `RET 0xc`.
const NI_UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
/// `NiAVObject::Update`-style call (unnamed), `thiscall` (`update data`).
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `thiscall` on an `NiAVObject` (unnamed, the unit): copies the
/// `NiMatrix3` argument into it.
const SET_ROTATE: u32 = 0x0043_fa80;
/// `TESObjectREFR::GetOrientation` (Xbox PDB), `thiscall` (`NiMatrix3`
/// buffer): returns the buffer.
const GET_ORIENTATION: u32 = 0x0056_fa00;
/// `bhkNiCollisionObject::ResetSim` (Xbox PDB), `cdecl` (`object, 1`).
const RESET_SIM: u32 = 0x00c6_bd00;
/// `TES::IsCellLoaded` (Xbox PDB), `thiscall` on the `TES` singleton
/// (`cell, 0`).
const IS_CELL_LOADED: u32 = 0x0045_11e0;
/// `TESObjectREFR::SetLocationOnReference` (Xbox PDB), `thiscall` (the
/// address of three floats).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `thiscall` on a reference (unnamed, the unit): stores the
/// angle argument at `+0x2c`, clamping it for an actor, and calls virtual
/// slot `0x48` (`2`).
const SET_ANGLE_Z: u32 = 0x0057_57d0;
/// `thiscall` on a reference (unnamed, the unit): stores the
/// `float` argument at `+0x24` and calls virtual slot `0x48` (`2`).
const SET_FIELD_24: u32 = 0x0057_5770;
/// `TESObjectREFR::MoveRefToNewSpace` (Xbox PDB), `cdecl` (`reference, cell,
/// world space`).
const MOVE_REF_TO_NEW_SPACE: u32 = 0x0057_3800;
/// `MobileObject::GetCharController` (Xbox PDB), `thiscall`.
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `bhkCharacterController::SetPosition` (Xbox PDB), `thiscall` (the address
/// of three floats).
const CHAR_CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
/// `Actor::StopMoving` (Xbox PDB), `thiscall`.
const ACTOR_STOP_MOVING: u32 = 0x008b_3ab0;
/// `Actor::FadeIn` (Xbox PDB), `thiscall`.
const ACTOR_FADE_IN: u32 = 0x008b_cd20;
/// `Actor::UpdateAlpha` (Xbox PDB), `thiscall`.
const ACTOR_UPDATE_ALPHA: u32 = 0x008c_4640;
/// `PlayerCharacter::CheckForQuestTargetUpdate` (Xbox PDB), `thiscall`
/// (`reference`).
const CHECK_FOR_QUEST_TARGET_UPDATE: u32 = 0x0095_2c30;
/// `PlayerCharacter::RequestPositionPlayer` (Xbox PDB), `thiscall`
/// (`request`).
const REQUEST_POSITION_PLAYER: u32 = 0x0093_be30;
/// The constructor (unnamed) of the 0x34-byte position request, `thiscall`:
/// returns `this`.
const POSITION_REQUEST_CONSTRUCT: u32 = 0x0045_6540;
/// `thiscall` on a cell (unnamed): whether the cell is an interior cell
/// (the request then names the cell instead of a world space).
const CELL_IS_INTERIOR: u32 = 0x0042_5fd0;
/// `Interface::CloseConsole` (Xbox PDB), `cdecl`.
const CLOSE_CONSOLE: u32 = 0x0070_3da0;
/// The error report of the unit (`005b5e40`, `cdecl`,
/// format first).
const SCRIPT_ERROR: u32 = 0x005b_5e40;
/// `thiscall` on a reference (unnamed, the unit): whether the
/// reference can be moved by a script.
const CAN_BE_MOVED: u32 = 0x0057_2c80;
/// `thiscall` on the data handler (unnamed; `form
/// ID`): whether the form ID is in a loaded file.
const DATA_HANDLER_HAS_FORM_ID: u32 = 0x0046_9860;
/// The data handler singleton pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The task queue (`004537b0`, no arguments: the word at `011df1a8`) and its queueing of a
/// command (`0087a8b0`, `cdecl`: queue, opcode, reference, target and the three offsets as
/// `double`s).
const TASK_QUEUE_INTERFACE: u32 = 0x0045_37b0;
const QUEUE_COMMAND: u32 = 0x0087_a8b0;
/// `thiscall` (unnamed, the unit; `ECX`): `ECX + 4`, or the address
/// of a static zeroed dword when `ECX` is 0.
const GET_FIELD_4_ADDRESS: u32 = 0x0043_d4d0;
/// `HighProcess::FadeOutAndMove` (Xbox PDB), `thiscall` on the process
/// (`actor, target, x, y, z`).
const FADE_OUT_AND_MOVE: u32 = 0x008f_e9e0;
/// `MobileObject::GetCurrentProcessType` (Xbox PDB), `thiscall`.
const GET_CURRENT_PROCESS_TYPE: u32 = 0x0093_1850;
/// `BGSOpenCloseForm::SetOpenState` (Xbox PDB), `cdecl` (`reference, 0, 1`).
const SET_OPEN_STATE: u32 = 0x0047_aec0;
/// `TESObjectREFR::GetLock` (Xbox PDB), `thiscall`.
const GET_LOCK: u32 = 0x0056_9160;
/// `TESObjectREFR::AddLock` (Xbox PDB), `thiscall`.
const ADD_LOCK: u32 = 0x0056_90a0;
/// `REFR_LOCK::SetLocked` (Xbox PDB), `thiscall` on the lock (`locked`).
const LOCK_SET_LOCKED: u32 = 0x0043_0a90;
/// `TESObjectREFR::AddLockChange` (Xbox PDB), `thiscall`.
const ADD_LOCK_CHANGE: u32 = 0x0057_89b0;
/// `thiscall` on a reference (unnamed, the unit): the door
/// teleport data, or 0.
const GET_DOOR_TELEPORT_DATA: u32 = 0x0056_8e50;
/// `DoorTeleportData::SetConnectedCellsPublic` (Xbox PDB), `thiscall`
/// (`reference, public`).
const SET_CONNECTED_CELLS_PUBLIC: u32 = 0x0043_a210;
/// `thiscall` (unnamed, the unit) on the terminal form (`reference,
/// level`).
const TERMINAL_SET_LEVEL: u32 = 0x0050_1a80;
/// `BGSTerminal::SetHacked` (Xbox PDB), `cdecl` (`reference, 0`).
const TERMINAL_SET_HACKED: u32 = 0x0050_18b0;
/// `thiscall` (unnamed, the unit) on the terminal form
/// (`reference`).
const TERMINAL_LOCK_OUT_LEVEL: u32 = 0x0050_1b40;
/// `BGSTerminal::LockOut` (Xbox PDB), `cdecl` (`reference, 0`).
const TERMINAL_LOCK_OUT: u32 = 0x0050_1930;
/// `thiscall` on a reference (unnamed, the unit): its full name.
const REFERENCE_GET_NAME: u32 = 0x0055_d520;
/// `GetCrimeConditionFunction`'s twin of `Script::GetCrimeFunction`
/// (`Script::GetCrimeConditionFunction`, Xbox PDB), `cdecl` (`thisObj,
/// crime, victim, result`).
const GET_CRIME_CONDITION: u32 = 0x005a_0f90;
/// `Script::GetIsCurrentPackageConditionFunction` (Xbox PDB), `cdecl`
/// (`thisObj, package, 0, result`).
const GET_IS_CURRENT_PACKAGE_CONDITION: u32 = 0x005a_1c90;
/// `Script::IsGuardConditionFunction` (Xbox PDB), same arguments as
/// [`GET_ALERT_CONDITION`].
const IS_GUARD_CONDITION: u32 = 0x005a_10b0;
/// `Script::IsTalkingConditionFunction` (Xbox PDB), same arguments.
const IS_TALKING_CONDITION: u32 = 0x005a_1150;
/// `Script::GetWalkSpeedConditionFunction` (Xbox PDB), same arguments.
const GET_WALK_SPEED_CONDITION: u32 = 0x0059_c860;
/// Condition function of the unit (unnamed), same
/// arguments.
const CONDITION_ONE: u32 = 0x005a_1210;
/// Condition function of the unit (unnamed), same
/// arguments.
const CONDITION_TWO: u32 = 0x005a_1770;
/// `Script::IsTrespassingConditionFunction` (Xbox PDB), same arguments.
const IS_TRESPASSING_CONDITION: u32 = 0x005a_1900;
/// `Script::IsInMyOwnedCellConditionFunction` (Xbox PDB), same arguments.
const IS_IN_MY_OWNED_CELL_CONDITION: u32 = 0x005a_19a0;
/// `Script::IsContinuingPackagePCNearConditionFunction` (Xbox PDB), same
/// arguments.
const IS_CONTINUING_PACKAGE_PC_NEAR_CONDITION: u32 = 0x005a_1a40;
/// `Script::CanHaveFlamesConditionFunction` (Xbox PDB), same arguments.
const CAN_HAVE_FLAMES_CONDITION: u32 = 0x005a_1ad0;
/// `Script::HasFlamesConditionFunction` (Xbox PDB), same arguments.
const HAS_FLAMES_CONDITION: u32 = 0x005a_1b80;
/// `Script::GetOpenStateConditionFunction` (Xbox PDB), same arguments.
const GET_OPEN_STATE_CONDITION: u32 = 0x005a_1c30;
/// `Script::GetDayOfWeekConditionFunction` (Xbox PDB), same arguments.
const GET_DAY_OF_WEEK_CONDITION: u32 = 0x005a_1d80;
/// `Script::IsPCSleepingConditionFunction` (Xbox PDB), same arguments.
const IS_PC_SLEEPING_CONDITION: u32 = 0x005a_1de0;
/// `Script::IsPCAMurdererConditionFunction` (Xbox PDB), same arguments.
const IS_PC_A_MURDERER_CONDITION: u32 = 0x005a_1e70;
/// `thiscall` on the player (unnamed): the byte at `+0x658`, set while the
/// player sleeps or waits.
const PLAYER_GET_SLEEP_FLAG: u32 = 0x005a_1e50;
/// `thiscall` on the player (unnamed, the unit; `hours,
/// 1`): stores `hours` at `+0x654` and the byte `1` at `+0x658`.
const PLAYER_SET_SLEEP_HOURS: u32 = 0x005c_1a00;
/// `Interface::CloseSleepMenu` (Xbox PDB), `cdecl`.
const CLOSE_SLEEP_MENU: u32 = 0x0070_55c0;
/// `PlayerCharacter::SetSelectedSpell` (Xbox PDB), `thiscall` (`magic item`
/// or 0).
const PLAYER_SET_SELECTED_SPELL: u32 = 0x0094_c8e0;
/// `thiscall` on the player (unnamed, the unit; `book`):
/// selects a book (the command passes a `TESObjectBOOK`).
const PLAYER_SELECT_BOOK: u32 = 0x0094_c950;
/// `TESActorBaseData::SetFlagBit` (Xbox PDB), `thiscall` (`bit, value,
/// 1`).
const SET_FLAG_BIT: u32 = 0x0047_dd50;
/// `thiscall` on an actor (unnamed, the unit; `value`).
const ACTOR_APPLY_VALUE: u32 = 0x008a_8010;
/// `MiddleHighProcess::GetForceNextUpdate` (Xbox PDB), `thiscall` (the
/// engine map's name; it is called on the actor here).
const GET_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
/// `TESCreature::InitDefaultWorn` (Xbox PDB), `thiscall` on the creature
/// form (`actor, 1, 1, 1`).
const INIT_DEFAULT_WORN: u32 = 0x005f_9e00;
/// `thiscall` on the NPC form (unnamed, the unit; `actor, value, 1`).
const NPC_REFRESH_WORN: u32 = 0x0060_6540;

/// The `ProcessLists` object (the address the methods get as `this`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// The calendar object (the address `Calendar::GetHour` gets as `this`).
const CALENDAR: u32 = 0x011d_e7b8;
/// An object (the address `0043d4d0` gets as `this`) whose dword at `+4` the
/// `MoveTo` commands compare with 1: above it they send a message instead of
/// moving (unnamed).
const MOVE_COUNTER_OBJECT: u32 = 0x011c_3ea4;
/// Table of pointers to string objects (the month names, indexed by
/// [`DATE_GET_MONTH_INDEX`]).
const MONTH_TABLE: u32 = 0x0118_9588;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `FLT_MAX` (`0x7f7fffff`), the `float` the move commands store when a
/// moved actor's cell is not loaded.
const FLOAT_MAX: u32 = 0x0101_6970;
/// RTTI type descriptor of `SpellItem` (`.?AVSpellItem@@`).
const RTTI_SPELL_ITEM: u32 = 0x0118_3060;
/// RTTI type descriptor of `TESObjectBOOK` (`.?AVTESObjectBOOK@@`).
const RTTI_TES_OBJECT_BOOK: u32 = 0x0118_a650;
/// RTTI type descriptor of `TESForm` (`.?AVTESForm@@`).
const RTTI_TES_FORM: u32 = 0x0118_3028;

/// `"------------------------------------------------"`
const MSG_DASHES: u32 = 0x0103_b5dc;
/// `"%d of %s, %d"`
const FORMAT_DATE: u32 = 0x0103_b5cc;
/// `"%s"`
const FORMAT_TEXT: u32 = 0x0101_9f08;
/// `"%s cannot be moved."`
const FORMAT_CANNOT_BE_MOVED: u32 = 0x0103_a598;
/// `"SCRIPTS: Script '%s' (%08X) is attempting to move reference '%s'
/// (%08X), but it cannot be moved"`
const FORMAT_SCRIPT_CANNOT_MOVE: u32 = 0x0103_a538;
/// `"AI: Actor being moved is Disabled he has no process"`
const MSG_MOVED_ACTOR_HAS_NO_PROCESS: u32 = 0x0103_b66c;
/// `"AddFlames >> %0.2f"`
const FORMAT_ADD_FLAMES: u32 = 0x0103_b640;
/// `"RemoveFlames >> %0.2f"`
const FORMAT_REMOVE_FLAMES: u32 = 0x0103_b654;
/// `"Locked %s with lock level %d"`
const FORMAT_LOCKED: u32 = 0x0103_b610;
/// `"Unlocked %s "`
const FORMAT_UNLOCKED: u32 = 0x0103_b630;
/// `"Player Spell set to %s"`
const FORMAT_PLAYER_SPELL_SET: u32 = 0x0103_b6a0;
/// `"NONE"`
const TEXT_NONE: u32 = 0x0101_a6c0;
/// `"No current targets"`
const MSG_NO_CURRENT_TARGETS: u32 = 0x0103_b5a4;
/// `"No active quest"`
const MSG_NO_ACTIVE_QUEST: u32 = 0x0103_b514;

/// Size of the two-word list head the quest log commands keep on the stack.
const LIST_HEAD_SIZE: u32 = 8;
/// Size of the text buffer (`0x104` bytes) of the quest log commands.
const LOG_TEXT_BUFFER_SIZE: u32 = 0x104;
/// Longest log text copied (`0x103` bytes).
const LOG_TEXT_LENGTH: u32 = 0x103;
/// Size of the `NiUpdateData` the commands keep on the stack.
const UPDATE_DATA_SIZE: u32 = 0xc;
/// Size of an `NiMatrix3`.
const MATRIX_SIZE: u32 = 0x24;
/// Size of the position request `MoveToFunctionBase` allocates.
const POSITION_REQUEST_SIZE: u32 = 0x34;

/// What the two quest log commands do once their arguments are parsed:
/// fills a list head with `QUEST_LOG_FILL_LIST(list, quest, flag, 0, 0)`
/// and prints, for each entry, a separator line, the entry's date ("%d of
/// %s, %d"), the name at `+0x30` of the dword at `+0x6c` of the entry and
/// the entry's text (copied into a 0x104-byte buffer, at most 0x103 bytes).
fn print_quest_log(e: &mut Engine, quest: u32, flag: u32) {
    e.with_stack(LOG_TEXT_BUFFER_SIZE, |e, buffer| {
        e.with_stack(LIST_HEAD_SIZE, |e, list| {
            e.call(LIST_HEAD_CONSTRUCT, &args![list]);
            e.call(QUEST_LOG_FILL_LIST, &args![list, quest, flag, 0u32, 0u32]);
            let mut node = list.addr();
            while node != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                let field_6c = e.call(ENTRY_GET_FIELD_6C, &args![entry]).u32();
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                e.call(MEMSET, &args![buffer, 0u32, LOG_TEXT_BUFFER_SIZE]);
                let text = e.call(ENTRY_GET_TEXT, &args![entry, field_6c]).u32();
                e.call(MBS_NB_CPY, &args![buffer, text, LOG_TEXT_LENGTH]);
                let date = saved_acquire_object(e, entry);
                console_print(e, &[MSG_DASHES]);
                let word_2 = e.call(DATE_GET_WORD_2, &args![date]).u16() as u32;
                let month = e.call(DATE_GET_MONTH_INDEX, &args![date]).u32();
                let month_string = e.mem.u32(MONTH_TABLE + 4 * month);
                let month_name = e.call(BS_STRING_TEXT, &args![month_string]).u32();
                let day = e.call(DATE_GET_DAY, &args![date]).u16() as u32;
                console_print(e, &[FORMAT_DATE, day, month_name, word_2]);
                let field_6c = e.call(ENTRY_GET_FIELD_6C, &args![entry]).u32();
                let name = e.call(STRING_TEXT_OR_EMPTY, &args![field_6c + 0x30]).u32();
                console_print(e, &[FORMAT_TEXT, name]);
                console_print(e, &[FORMAT_TEXT, buffer.addr()]);
            }
            e.call(LIST_HEAD_DESTROY, &args![list]);
        });
    });
}

/// `f32` sum the x87 code makes: added in extended precision, stored as a
/// `float` (the bits).
fn float_sum_bits(word: u32, addend: f32) -> u32 {
    #[allow(clippy::cast_possible_truncation)] // The sum stored as a float.
    let sum = (f64::from(f32::from_bits(word)) + f64::from(addend)) as f32;
    sum.to_bits()
}

/// The part `MoveTo` and the command at `005cd0e0` share: parses the target
/// and the offsets, refuses (with messages) a `thisObj` that cannot be
/// moved. `None` when the parameters do not parse, otherwise the target and
/// the offsets as `float` bits, the target 0 when nothing is to be moved.
fn move_to_prologue(e: &mut Engine, a: ScriptArgs) -> Option<(u32, [u32; 3])> {
    let [target, x, y, z] = parse_into(e, a, [0, 0, 0, 0])?;
    if !a.this_obj.is_null() && !e.call(CAN_BE_MOVED, &args![a.this_obj]).bool() {
        if echo_enabled(e) {
            let name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            console_print(e, &[FORMAT_CANNOT_BE_MOVED, name]);
        }
        let handler = e.mem.u32(DATA_HANDLER);
        let script_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
        if !e
            .call(DATA_HANDLER_HAS_FORM_ID, &args![handler, script_id])
            .bool()
        {
            let this_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj));
            let this_name = e.vcall(a.this_obj.addr(), 0x130, &args![]).u32();
            let script_id =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj));
            let script_name = e.vcall(a.script_obj.addr(), 0x130, &args![]).u32();
            e.call(
                SCRIPT_ERROR,
                &args![
                    FORMAT_SCRIPT_CANNOT_MOVE,
                    script_name,
                    script_id,
                    this_name,
                    this_id
                ],
            );
        }
        return Some((0, [x, y, z]));
    }
    Some((target, [x, y, z]))
}

/// Whether the object at [`MOVE_COUNTER_OBJECT`] says to send the move as a
/// message (its dword at `+4` above 1).
fn move_is_messaged(e: &mut Engine) -> bool {
    let counter = e
        .call(GET_FIELD_4_ADDRESS, &args![MOVE_COUNTER_OBJECT])
        .u32();
    (e.mem.u32(counter) as i32) > 1
}

/// Builds and sends the message for a messaged move (see
/// [`move_is_messaged`]): `opcode` is `0x109e` or `0x124f`.
fn send_move_message(e: &mut Engine, opcode: u32, a: ScriptArgs, target: u32, offsets: [u32; 3]) {
    let [x, y, z] = offsets.map(|word| f64::from(f32::from_bits(word)));
    // 005cd09c..005cd0a7 (and 005cd233..005cd23e): the words are pushed before the getter
    // 004537b0, which takes none; they and its answer go to 0087a8b0.
    let queue = e.call(TASK_QUEUE_INTERFACE, &args![]).u32();
    e.call(
        QUEUE_COMMAND,
        &args![queue, opcode, a.this_obj, target, x, y, z],
    );
}

// Typed from 005cbb50
/// `thiscall` on the player: the active quest, the dword at `+0x6b8`
/// (`PlayerCharacter::pActiveQuest` at `+0x6c8` in the Xbox PDB).
pub fn fn_005cbb50(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x6b8)
}

// Typed from 005cbb70
/// `thiscall` on a quest target: the reference of the first door of its
/// teleport path (the `BSSimpleArray<TeleportLink>` at `+0x20`) when the path
/// has doors, else the target's own reference (`m_pTargetRef`, `+0xc`).
pub fn fn_005cbb70(e: &mut Engine, this: Ptr) -> u32 {
    let doors = this.addr() + 0x20;
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, doors)) != 0 {
        let link = e.call(ARRAY_ELEMENT_ADDRESS, &args![doors, 0u32]).u32();
        e.mem.u32(link)
    } else {
        e.mem.u32(this.addr() + 0xc)
    }
}

// Typed from 005cbbb0
/// A quest log command: parses one flag; prints the player's quest log
/// entries selected by the flag (see [`print_quest_log`]). False only when
/// the parameters do not parse. The compiler's exception frame and stack
/// protector are not translated.
pub fn fn_005cbbb0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([flag]) = parse_into(e, a, [0]) else {
        return false;
    };
    print_quest_log(e, 0, (flag != 0) as u32);
    true
}

// Typed from 005cbd90
/// A wrapper of `__mbsnbcpy(dest, source, count)`; returns what it returns.
pub fn fn_005cbd90(e: &mut Engine, dest: u32, source: u32, count: u32) -> u32 {
    e.call(MBS_NB_CPY, &args![dest, source, count]).u32()
}

// Typed from 005cbdb0
/// A quest log command: parses one quest argument; prints the player's quest
/// log entries of that quest (see [`print_quest_log`]). False only when the
/// parameters do not parse. The compiler's exception frame and stack
/// protector are not translated.
pub fn fn_005cbdb0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([quest]) = parse_into(e, a, [0]) else {
        return false;
    };
    print_quest_log(e, quest, 0);
    true
}

// Typed from 005cbf80
/// `Script::LockFunction` (Xbox PDB): false without `thisObj` or when the
/// parameters (lock level, "connected cells" flag) do not parse. When
/// [`HAS_ACTION`] says the reference has action 4, `BGSOpenCloseForm::
/// SetOpenState(reference, 0, 1)` is called first. Without a lock, a
/// reference whose form has type `0x17` is handed to the terminal functions
/// (`BGSTerminal::SetHacked`) with the level clamped to `0..=5`; any other reference gets a new lock. With a lock, the level
/// (when non-zero) is stored in its first byte, it is set locked, the change
/// is recorded, the connected cells are made non-public when the flag is
/// above 0, and virtual slot `0xc8` is called with `1`. With the echo flag it
/// prints "Locked %s with lock level %d". Always true after the parse.
pub fn script_lock_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    let this = a.this_obj.addr();
    let Some([mut level, connected]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if e.call(HAS_ACTION, &args![this, 4u32]).bool() {
        e.call(SET_OPEN_STATE, &args![this, 0u32, 1u32]);
    }
    let mut lock = e.call(GET_LOCK, &args![this]).u32();
    if lock == 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if e.call(FORM_GET_TYPE, &args![form]).u32() == 0x17 {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            let clamped = (level as i32).clamp(0, 5) as u32;
            e.call(TERMINAL_SET_LEVEL, &args![form, this, clamped]);
            e.call(TERMINAL_SET_HACKED, &args![this, 0u32]);
            level = clamped;
        } else {
            lock = e.call(ADD_LOCK, &args![this]).u32();
        }
    }
    if lock != 0 {
        if level != 0 {
            e.mem.set_u8(lock, super::low_byte(level));
        }
        e.call(LOCK_SET_LOCKED, &args![lock, 1u32]);
        e.call(ADD_LOCK_CHANGE, &args![this]);
        if (connected as i32) > 0 {
            let teleport = e.call(GET_DOOR_TELEPORT_DATA, &args![this]).u32();
            if teleport != 0 {
                e.call(SET_CONNECTED_CELLS_PUBLIC, &args![teleport, this, 0u32]);
            }
        }
        e.vcall(this, 0xc8, &args![1u32]);
    }
    if echo_enabled(e) {
        let name = e.call(REFERENCE_GET_NAME, &args![this]).u32();
        console_print(e, &[FORMAT_LOCKED, name, level]);
    }
    true
}

// Typed from 005cc120
/// `Script::UnlockFunction` (Xbox PDB): false without `thisObj` or when the
/// parameter (the "connected cells" flag) does not parse. A reference with a
/// lock gets it set unlocked, the change recorded, the connected cells made
/// public when the flag is above 0, and virtual slot `0xc8` called with `1`;
/// a reference without one whose form has type `0x17` is passed to the
/// terminal's lock-out functions. With the echo flag it prints "Unlocked %s
/// ". Always true after the parse.
pub fn script_unlock_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return false;
    }
    let this = a.this_obj.addr();
    let Some([connected]) = parse_into(e, a, [0]) else {
        return false;
    };
    let lock = e.call(GET_LOCK, &args![this]).u32();
    if lock != 0 {
        e.call(LOCK_SET_LOCKED, &args![lock, 0u32]);
        e.call(ADD_LOCK_CHANGE, &args![this]);
        if (connected as i32) > 0 {
            let teleport = e.call(GET_DOOR_TELEPORT_DATA, &args![this]).u32();
            if teleport != 0 {
                e.call(SET_CONNECTED_CELLS_PUBLIC, &args![teleport, this, 1u32]);
            }
        }
        e.vcall(this, 0xc8, &args![1u32]);
    } else {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if e.call(FORM_GET_TYPE, &args![form]).u32() == 0x17 {
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            e.call(TERMINAL_LOCK_OUT_LEVEL, &args![form, this]);
            e.call(TERMINAL_LOCK_OUT, &args![this, 0u32]);
        }
    }
    if echo_enabled(e) {
        let name = e.call(REFERENCE_GET_NAME, &args![this]).u32();
        console_print(e, &[FORMAT_UNLOCKED, name]);
    }
    true
}

// Typed from 005cc240
/// A command that zeroes the result, parses three arguments and answers
/// 1.0 when the `ProcessLists` object's `00972600` says so for them and
/// `thisObj` cast to an actor (`v2, v1, actor, v0, 0, -1`, with `v0..v2` the
/// arguments in order). False only when the parameters do not parse.
pub fn fn_005cc240(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([v0, v1, v2]) = parse_into(e, a, [0, 0, 0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if e.call(
        PROCESS_LISTS_QUERY,
        &args![PROCESS_LISTS, v2, v1, actor, v0, 0u32, 0xffff_ffffu32],
    )
    .bool()
    {
        e.mem.set_f64(a.result.addr(), 1.0);
    }
    true
}

// Typed from 005cc2f0
/// `Script::GetCrimeFunction` (Xbox PDB): zeroes the result and parses two
/// arguments (the second preset to -1); true without `thisObj`, else
/// `Script::GetCrimeConditionFunction(thisObj, first, second, result)`.
/// False when the parameters do not parse.
pub fn script_get_crime_function(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([crime, victim]) = parse_into(e, a, [0, 0xffff_ffff]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    e.call(
        GET_CRIME_CONDITION,
        &args![a.this_obj, crime, victim, a.result],
    )
    .bool()
}

// Typed from 005cc370
/// The command that is `Script::IsGuardConditionFunction(thisObj, 0, 0,
/// result)`; false without a call when there is no `thisObj`.
pub fn fn_005cc370(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, IS_GUARD_CONDITION)
}

// Typed from 005cc3a0
/// The command that is `Script::IsTalkingConditionFunction(thisObj, 0, 0,
/// result)`; false without a call when there is no `thisObj`.
pub fn fn_005cc3a0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, IS_TALKING_CONDITION)
}

// Typed from 005cc3d0
/// The command that is `Script::GetWalkSpeedConditionFunction(thisObj, 0, 0,
/// result)`; false without a call when there is no `thisObj`.
pub fn fn_005cc3d0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition_or_false(e, a, GET_WALK_SPEED_CONDITION)
}

// Typed from 005cc400
/// The command that is the condition function `005a1210(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc400(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CONDITION_ONE)
}

// Typed from 005cc430
/// The command that is the condition function `005a1770(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc430(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CONDITION_TWO)
}

// Typed from 005cc460
/// The command that is `Script::IsTrespassingConditionFunction(thisObj, 0,
/// 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc460(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_TRESPASSING_CONDITION)
}

// Typed from 005cc490
/// The command that is `Script::IsInMyOwnedCellConditionFunction(thisObj, 0,
/// 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc490(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_IN_MY_OWNED_CELL_CONDITION)
}

// Typed from 005cc4c0
/// The command that is
/// `Script::IsContinuingPackagePCNearConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc4c0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, IS_CONTINUING_PACKAGE_PC_NEAR_CONDITION)
}

// Typed from 005cc4f0
/// A package command: parses a package; when `thisObj` is an actor (a
/// dialogue in progress is first ended through slot `0x288`) with a process
/// and the package is given, the actor's current package (process slot
/// `0x22c`) gets the action flag `0x800` and is handed back to the process
/// (slot `0x59c`), the process is told slot `0x5a8(0)`, the new package gets
/// the action flag `0x200` and is given to the process (slot `0x598`), its
/// procedure type is calculated when still -1, the package start location
/// is set from the actor's position and angle, and the actor is evaluated
/// (slot `0x2f4`). With a process holding a value at `+0x28` the process is
/// told the hour minus 1 and, when that value is 1, the actor is removed
/// from and added again to the process lists; without one, the player gets
/// the flag byte at `+0x79b` set. Always true after the parse.
pub fn fn_005cc4f0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_into(e, a, [0]) else {
        return false;
    };
    let actor = cast_to_actor(e, a.this_obj);
    if actor != 0 && e.call(IS_IN_DIALOGUE, &args![actor]).bool() {
        e.vcall(actor, 0x288, &args![]);
    }
    if actor == 0 || package == 0 {
        return true;
    }
    if saved_acquire_object(e, actor) == 0 {
        return true;
    }
    let process = saved_acquire_object(e, actor);
    let current = e.vcall(process, 0x22c, &args![]).u32();
    if current != 0 {
        let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
        e.call(SET_ACTION_FLAG, &args![current, list, 0x800u32]);
        let process = saved_acquire_object(e, actor);
        e.vcall(process, 0x59c, &args![actor, current]);
    }
    let process = saved_acquire_object(e, actor);
    e.vcall(process, 0x5a8, &args![0u32]);
    let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
    e.call(SET_ACTION_FLAG, &args![package, list, 0x200u32]);
    let process = saved_acquire_object(e, actor);
    e.vcall(process, 0x598, &args![actor, package]);
    if e.call(PACKAGE_GET_PROCEDURE_TYPE, &args![package]).i32() == -1 {
        let value = e.call(REFERENCE_PROCEDURE_VALUE, &args![actor]).u32();
        e.call(PACKAGE_CALCULATE_PROCEDURE_TYPE, &args![package, value]);
    }
    let rotation = e.call(REFERENCE_ROTATION, &args![actor]).u32();
    let angle = e.mem.u32(rotation + 8);
    let position = e.vcall(actor, 0x1f4, &args![]).u32();
    let cell = e.call(REFERENCE_PARENT_CELL, &args![actor]).u32();
    let world_space = e.call(REFERENCE_GET_WORLD_SPACE, &args![actor]).u32();
    e.call(
        SET_PACKAGE_START_LOCATION,
        &args![actor, world_space, cell, position, angle],
    );
    e.call(PACKAGE_SET_FLAG, &args![package, 1u32]);
    e.vcall(actor, 0x2f4, &args![package, 0u32, 0u32]);
    if saved_acquire_object(e, actor) != 0 {
        let process = saved_acquire_object(e, actor);
        if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
            let hour = e.call(CALENDAR_GET_HOUR, &args![CALENDAR]).f64();
            let one: f64 = e.global(ONE);
            #[allow(clippy::cast_possible_truncation)] // The hour stored as a float.
            let value = (hour - one) as f32;
            let process = saved_acquire_object(e, actor);
            e.call(PROCESS_SET_HOUR, &args![process, value]);
            let process = saved_acquire_object(e, actor);
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 1 {
                let process = saved_acquire_object(e, actor);
                let state = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                e.call(
                    PROCESS_LISTS_REMOVE_REFERENCE,
                    &args![PROCESS_LISTS, actor, state],
                );
                let process = saved_acquire_object(e, actor);
                let state = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
                e.call(
                    PROCESS_LISTS_ADD_REFERENCE,
                    &args![PROCESS_LISTS, actor, state, 0u32, 0u32, 0u32],
                );
            }
            return true;
        }
    }
    let player = e.mem.u32(0x011d_ea3c);
    if actor == player {
        typed_call!(FAMILY, 0x005c_c7a0, fn_005cc7a0(e, Ptr::new(player), 1));
    }
    true
}

// Typed from 005cc7a0
/// `thiscall` on the player: stores the byte at `+0x79b`
/// (`bAiControlledPackage` at `+0x7ab` in the Xbox PDB).
pub fn fn_005cc7a0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x79b, value);
}

// Typed from 005cc7c0
/// A package command that reads no argument: when `thisObj` is an actor,
/// virtual slot `0x434(0)` is called and its package set as current (if any)
/// gets the action flag `0x400`: a created package leaves its package extra
/// (flagged and removed from the extra data list), another is told to stop
/// through its process (slots `0x234`, then `0x24(actor, 1)`). For the
/// player the flag byte at `+0x79b` is cleared and the first and third
/// person animations free their special idle. Always true.
pub fn fn_005cc7c0(e: &mut Engine, a: ScriptArgs) -> bool {
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    e.vcall(actor, 0x434, &args![0u32]);
    let package = e.call(GET_PACKAGE_SET_AS_PCURRENT, &args![actor]).u32();
    if package != 0 {
        if e.call(PACKAGE_GET_IS_CREATED, &args![package]).bool() {
            let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
            let package_extra = e.call(GET_PACKAGE_EXTRA, &args![list]).u32();
            let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
            e.call(SET_ACTION_FLAG, &args![package_extra, list, 0x400u32]);
            let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
            e.call(REMOVE_PACKAGE_EXTRA, &args![list]);
        } else {
            let list = e.call(EXTRA_DATA_LIST, &args![actor]).u32();
            e.call(SET_ACTION_FLAG, &args![package, list, 0x400u32]);
            let process = saved_acquire_object(e, actor);
            e.vcall(process, 0x234, &args![]);
            let process = saved_acquire_object(e, actor);
            e.vcall(process, 0x24, &args![actor, 1u32]);
        }
    }
    let player = e.mem.u32(0x011d_ea3c);
    if actor == player {
        typed_call!(FAMILY, 0x005c_c7a0, fn_005cc7a0(e, Ptr::new(player), 0));
        let animation = e.call(PLAYER_GET_ANIMATION, &args![player, 1u32]).u32();
        e.call(SPECIAL_IDLE_FREE, &args![animation, 1u32, 0u32]);
        let animation = e.call(PLAYER_GET_ANIMATION, &args![player, 0u32]).u32();
        e.call(SPECIAL_IDLE_FREE, &args![animation, 1u32, 0u32]);
    }
    true
}

// Typed from 005cc910
/// The command that is `Script::CanHaveFlamesConditionFunction(thisObj, 0,
/// 0, result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc910(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, CAN_HAVE_FLAMES_CONDITION)
}

// Typed from 005cc940
/// The command that is `Script::HasFlamesConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005cc940(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, HAS_FLAMES_CONDITION)
}

// Typed from 005cc970
/// `Script::AddFlamesFunction` (Xbox PDB): when `thisObj` has a 3D object
/// (virtual slot `0x1d0`), asks its node (slot `0xc` of that object, if any)
/// to get its addon nodes (`TESObjectREFR::AddAddonNodes`), stores the
/// answer as the result and, when it is not 0, updates the node's
/// properties and updates it. With the echo flag it prints "AddFlames >>
/// %0.2f". Always true; the result stays untouched without a 3D object.
pub fn script_add_flames_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return true;
    }
    let object = e.vcall(this, 0x1d0, &args![]).u32();
    let mut node = 0;
    if object != 0 {
        node = e.vcall(object, 0xc, &args![]).u32();
    }
    let added = e.call(ADD_ADDON_NODES, &args![node]).u8();
    e.mem.set_f64(a.result.addr(), f64::from(added));
    if added != 0 {
        e.call(UPDATE_PROPERTIES, &args![node]);
        e.with_stack(UPDATE_DATA_SIZE, |e, update_data| {
            e.call(
                NI_UPDATE_DATA_CONSTRUCT,
                &args![update_data, 0.0f32, 1u32, 0u32],
            );
            e.call(NODE_UPDATE, &args![node, update_data]);
        });
    }
    if echo_enabled(e) {
        let result = e.mem.f64(a.result.addr());
        console_print(e, &args![FORMAT_ADD_FLAMES, result]);
    }
    true
}

// Typed from 005cca50
/// `Script::RemoveFlamesFunction` (Xbox PDB): when `thisObj` has a 3D object
/// (virtual slot `0x1d0`), asks its node (slot `0xc` of that object) to
/// lose its addon nodes (`TESObjectREFR::RemoveAddonNodes`) and stores the
/// answer as the result. With the echo flag it prints "RemoveFlames >>
/// %0.2f" (the result as it stands). Always true.
pub fn script_remove_flames_function(e: &mut Engine, a: ScriptArgs) -> bool {
    if a.this_obj.is_null() {
        return true;
    }
    let this = a.this_obj.addr();
    if e.vcall(this, 0x1d0, &args![]).u32() == 0 {
        return true;
    }
    let object = e.vcall(this, 0x1d0, &args![]).u32();
    if object != 0 {
        let node = e.vcall(object, 0xc, &args![]).u32();
        let removed = e.call(REMOVE_ADDON_NODES, &args![node]).u8();
        e.mem.set_f64(a.result.addr(), f64::from(removed));
    }
    if echo_enabled(e) {
        let result = e.mem.f64(a.result.addr());
        console_print(e, &args![FORMAT_REMOVE_FLAMES, result]);
    }
    true
}

// Typed from 005ccaf0
/// The command that is `Script::GetOpenStateConditionFunction(thisObj, 0, 0,
/// result)`; true without a call when there is no `thisObj`.
pub fn fn_005ccaf0(e: &mut Engine, a: ScriptArgs) -> bool {
    this_condition(e, a, GET_OPEN_STATE_CONDITION)
}

// Typed from 005ccb20
/// `Script::MoveToFunctionBase` (Xbox PDB), `cdecl` (`reference, target,
/// dx, dy, dz`): moves `reference` to the position of `target` plus the
/// offsets. Does nothing when `reference` is the player and its virtual
/// slot `0x22c(0)` answers true, or when either is missing. An actor
/// (slot `0x100`) is first removed from the process lists (`00972840(actor,
/// 0)`) and gotten out of furniture when its process says so (slot
/// `0x4bc`). The target's rotation and cell/world space are read; the new
/// position is the target's (slot `0x1f4`) plus the offsets. The player is
/// moved by a `0x34`-byte position request (world space or interior cell,
/// position, the target's X and Z rotation, the target) given to
/// `PlayerCharacter::RequestPositionPlayer`, then the console is closed.
/// Anything else is placed (`SetLocationOnReference`); when the target's
/// cell is loaded its angle, 3D position and orientation are updated and
/// its collision object is reset, else (for an actor) a far value is set;
/// then the reference moves to the new space, a loaded cell is notified
/// (slot `0x1c4`), the character controller is positioned and an actor's
/// process is stopped, faded in and updated (with an error message when it
/// has none). `PlayerCharacter::CheckForQuestTargetUpdate(reference)` ends
/// every path that moved something. The compiler's exception frame is not
/// translated.
pub fn script_move_to_function_base(
    e: &mut Engine,
    reference: Ptr,
    target: Ptr,
    dx: f32,
    dy: f32,
    dz: f32,
) {
    let reference = reference.addr();
    let target = target.addr();
    let player = e.mem.u32(0x011d_ea3c);
    if reference == player && e.vcall(player, 0x22c, &args![0u32]).bool() {
        return;
    }
    if reference == 0 || target == 0 {
        return;
    }
    let is_actor = e.vcall(reference, 0x100, &args![]).bool();
    if is_actor {
        e.call(
            PROCESS_LISTS_REMOVE_ACTOR,
            &args![PROCESS_LISTS, reference, 0u32],
        );
        let process = saved_acquire_object(e, reference);
        if process != 0 && e.vcall(process, 0x4bc, &args![]).u32() != 0 {
            e.call(GET_OUT_OF_FURNITURE_QUICK, &args![reference]);
        }
    }
    let cell = e.call(REFERENCE_PARENT_CELL, &args![target]).u32();
    let world_space = e.call(REFERENCE_GET_WORLD_SPACE, &args![target]).u32();
    let rotation_address = e.call(REFERENCE_ROTATION, &args![target]).u32();
    let rotation = [
        e.mem.u32(rotation_address),
        e.mem.u32(rotation_address + 4),
        e.mem.u32(rotation_address + 8),
    ];
    let position_address = e.vcall(target, 0x1f4, &args![]).u32();
    let position = [
        e.mem.u32(position_address),
        e.mem.u32(position_address + 4),
        e.mem.u32(position_address + 8),
    ];
    let new_position = [
        float_sum_bits(position[0], dx),
        float_sum_bits(position[1], dy),
        float_sum_bits(position[2], dz),
    ];
    if reference == player {
        let request = e.call(OPERATOR_NEW, &args![POSITION_REQUEST_SIZE]).u32();
        // The game constructs the request only when the allocation worked
        // and then writes into it without looking.
        let request = if request != 0 {
            e.call(POSITION_REQUEST_CONSTRUCT, &args![request]).u32()
        } else {
            0
        };
        for (i, word) in new_position.iter().enumerate() {
            e.mem.set_u32(request + 8 + 4 * super::index(i), *word);
        }
        e.mem.set_u32(request + 0x1c, rotation[2]);
        e.mem.set_u32(request + 0x14, rotation[0]);
        e.mem.set_u8(request + 0x20, 1);
        if world_space != 0 {
            e.mem.set_u32(request, world_space);
        } else if cell != 0 && e.call(CELL_IS_INTERIOR, &args![cell]).bool() {
            e.mem.set_u32(request + 4, cell);
        }
        e.mem.set_u32(request + 0x2c, target);
        e.call(REQUEST_POSITION_PLAYER, &args![player, request]);
        e.call(CLOSE_CONSOLE, &args![]);
    } else {
        e.with_stack(12, |e, location| {
            let flag = e.vcall(reference, 0xfc, &args![]).bool();
            for (i, word) in new_position.iter().enumerate() {
                e.mem.set_u32(location.addr() + 4 * super::index(i), *word);
            }
            e.call(SET_LOCATION_ON_REFERENCE, &args![reference, location]);
            let tes = e.mem.u32(0x011d_ea10);
            if cell != 0 && e.call(IS_CELL_LOADED, &args![tes, cell, 0u32]).bool() {
                e.call(SET_ANGLE_Z, &args![reference, rotation[2]]);
                e.call(SET_FIELD_24, &args![reference, 0.0f32]);
                let node = e.vcall(reference, 0x1d0, &args![]).u32();
                if node != 0 {
                    let position = e.vcall(reference, 0x1f4, &args![]).u32();
                    e.call(SET_TRANSLATE, &args![node, position]);
                    e.with_stack(MATRIX_SIZE, |e, matrix| {
                        let orientation = e.call(GET_ORIENTATION, &args![reference, matrix]).u32();
                        e.call(SET_ROTATE, &args![node, orientation]);
                    });
                    e.call(RESET_SIM, &args![node, 1u32]);
                    e.with_stack(UPDATE_DATA_SIZE, |e, update_data| {
                        e.call(
                            NI_UPDATE_DATA_CONSTRUCT,
                            &args![update_data, 0.0f32, 0u32, 0u32],
                        );
                        e.call(NODE_UPDATE, &args![node, update_data]);
                    });
                }
            } else if reference != e.mem.u32(0x011d_ea3c) && flag {
                let far: u32 = e.global(FLOAT_MAX);
                e.call(SET_FIELD_24, &args![reference, far]);
            }
            e.call(MOVE_REF_TO_NEW_SPACE, &args![reference, cell, world_space]);
            if e.call(REFERENCE_PARENT_CELL, &args![reference]).u32() != 0 {
                let own_cell = e.call(REFERENCE_PARENT_CELL, &args![reference]).u32();
                let tes = e.mem.u32(0x011d_ea10);
                if e.call(IS_CELL_LOADED, &args![tes, own_cell, 0u32]).bool() {
                    e.vcall(reference, 0x1c4, &args![]);
                }
            }
            if flag {
                let controller = e.call(GET_CHAR_CONTROLLER, &args![reference]).u32();
                if controller != 0 {
                    e.call(CHAR_CONTROLLER_SET_POSITION, &args![controller, location]);
                }
            }
            if is_actor {
                if saved_acquire_object(e, reference) != 0 {
                    let process = saved_acquire_object(e, reference);
                    e.vcall(process, 0x28, &args![]);
                    e.call(ACTOR_STOP_MOVING, &args![reference]);
                    let process = saved_acquire_object(e, reference);
                    e.vcall(process, 0x24, &args![reference, 1u32]);
                    e.call(ACTOR_FADE_IN, &args![reference]);
                    e.call(ACTOR_UPDATE_ALPHA, &args![reference]);
                } else {
                    e.call(SCRIPT_ERROR, &args![MSG_MOVED_ACTOR_HAS_NO_PROCESS]);
                }
            }
        });
    }
    e.call(CHECK_FOR_QUEST_TARGET_UPDATE, &args![player, reference]);
}

// Typed from 005ccf50
/// `Script::MoveToFunction` (Xbox PDB): parses a target reference and three
/// offsets (see [`move_to_prologue`]; opcode `0x109e` for the message). With
/// a target: when the object at `011c3ea4` says to send messages the move is
/// sent as one, else `Script::MoveToFunctionBase(thisObj, target, offsets)`
/// does it. Always true after the parse.
pub fn script_move_to_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((target, offsets)) = move_to_prologue(e, a) else {
        return false;
    };
    if target != 0 {
        if move_is_messaged(e) {
            send_move_message(e, 0x109e, a, target, offsets);
        } else {
            let [x, y, z] = offsets.map(f32::from_bits);
            typed_call!(
                FAMILY,
                0x005c_cb20,
                script_move_to_function_base(e, a.this_obj, Ptr::new(target), x, y, z)
            );
        }
    }
    true
}

// Typed from 005cd0e0
/// The `MoveTo` variant that fades an actor out: same parameters and
/// messages as [`script_move_to_function`] (opcode `0x124f`), but when
/// `thisObj` is an actor with a process whose current process type is 0, the
/// process is asked to `HighProcess::FadeOutAndMove(actor, target,
/// offsets)` instead of moving at once. Always true after the parse.
pub fn fn_005cd0e0(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((target, offsets)) = move_to_prologue(e, a) else {
        return false;
    };
    if target == 0 {
        return true;
    }
    if move_is_messaged(e) {
        send_move_message(e, 0x124f, a, target, offsets);
        return true;
    }
    let [x, y, z] = offsets.map(f32::from_bits);
    let this = a.this_obj.addr();
    // An actor with a process of type 0 fades out; everything else moves at
    // once.
    let fades = e.vcall(this, 0x100, &args![]).bool()
        && saved_acquire_object(e, this) != 0
        && e.call(GET_CURRENT_PROCESS_TYPE, &args![this]).u32() == 0;
    if fades {
        let process = saved_acquire_object(e, this);
        e.call(
            FADE_OUT_AND_MOVE,
            &args![process, this, target, offsets[0], offsets[1], offsets[2]],
        );
    } else {
        typed_call!(
            FAMILY,
            0x005c_cb20,
            script_move_to_function_base(e, a.this_obj, Ptr::new(target), x, y, z)
        );
    }
    true
}

// Typed from 005cd330
/// `Script::MoveToQuestTargetFunction` (Xbox PDB): parses an index (preset
/// to 1). With an active quest, takes the second reference of the n-th
/// current target of the player's target list (messages "No current
/// targets" when the list is empty, "No active quest" without a quest) and
/// moves the player to it with `Script::MoveToFunctionBase`. False only when
/// the parameter does not parse.
pub fn script_move_to_quest_target_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([count]) = parse_into(e, a, [1]) else {
        return false;
    };
    let player = e.mem.u32(0x011d_ea3c);
    let mut target = 0;
    if typed_call!(FAMILY, 0x005c_bb50, fn_005cbb50(e, Ptr::new(player))) != 0 {
        let mut list = e.call(PLAYER_GET_CURRENT_TARGET_LIST, &args![player]).u32();
        if list == 0 {
            console_print(e, &[MSG_NO_CURRENT_TARGETS]);
        }
        let mut index = 0i32;
        while list != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            if e.mem.u32(slot) == 0 || index >= count as i32 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let item = e.mem.u32(slot);
            list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
            target = e.call(QUEST_TARGET_GET_REFERENCE, &args![item, 1u32]).u32();
            index += 1;
        }
    } else {
        console_print(e, &[MSG_NO_ACTIVE_QUEST]);
    }
    if target != 0 {
        typed_call!(
            FAMILY,
            0x005c_cb20,
            script_move_to_function_base(e, Ptr::new(player), Ptr::new(target), 0.0, 0.0, 0.0)
        );
    }
    true
}

// Typed from 005cd440
/// `Script::GetIsCurrentPackageFunction` (Xbox PDB): parses a package; true
/// without `thisObj` or without a package, else
/// `Script::GetIsCurrentPackageConditionFunction(thisObj, package, 0,
/// result)`. False when the parameter does not parse.
pub fn script_get_is_current_package_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([package]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() || package == 0 {
        return true;
    }
    e.call(
        GET_IS_CURRENT_PACKAGE_CONDITION,
        &args![a.this_obj, package, 0u32, a.result],
    )
    .bool()
}

// Typed from 005cd4b0
/// A command that parses a text (a 512-byte stack buffer) and, when
/// `thisObj` is set, hands it to the object returned by `thisObj`'s virtual
/// slot `0x1b8(0)` through that object's slot `0x124(text)`. False only when
/// the text does not parse. The stack protector cookie is not translated.
pub fn fn_005cd4b0(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(TEXT_BUFFER_SIZE, |e, buffer| {
        if !parse_text(e, a, buffer) {
            return false;
        }
        if !a.this_obj.is_null() {
            let object = e.vcall(a.this_obj.addr(), 0x1b8, &args![0u32]).u32();
            if object != 0 {
                e.vcall(object, 0x124, &args![buffer]);
            }
        }
        true
    })
}

// Typed from 005cd570
/// The command that is `Script::GetDayOfWeekConditionFunction(0, 0, 0,
/// result)` and answers what it answers.
pub fn fn_005cd570(e: &mut Engine, a: ScriptArgs) -> bool {
    e.call(
        GET_DAY_OF_WEEK_CONDITION,
        &args![0u32, 0u32, 0u32, a.result],
    )
    .bool()
}

// Typed from 005cd590
/// The command that is `Script::IsPCSleepingConditionFunction(0, 0, 0,
/// result)` and answers what it answers.
pub fn fn_005cd590(e: &mut Engine, a: ScriptArgs) -> bool {
    e.call(IS_PC_SLEEPING_CONDITION, &args![0u32, 0u32, 0u32, a.result])
        .bool()
}

// Typed from 005cd5b0
/// `Script::WakeUpPCFunction` (Xbox PDB): parses a number of hours. When the
/// player's sleep flag (byte at `+0x658`) is set, the hours (negative ones
/// as 0) are stored with the flag set again and, for 0, the sleep menu is
/// closed. False only when the parameter does not parse.
pub fn script_wake_up_pc_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([hours]) = parse_into(e, a, [0]) else {
        return false;
    };
    let player = e.mem.u32(0x011d_ea3c);
    if e.call(PLAYER_GET_SLEEP_FLAG, &args![player]).bool() {
        let hours = (hours as i32).max(0) as u32;
        e.call(PLAYER_SET_SLEEP_HOURS, &args![player, hours, 1u32]);
        if hours == 0 {
            e.call(CLOSE_SLEEP_MENU, &args![]);
        }
    }
    true
}

// Typed from 005cd630
/// The command that is `Script::IsPCAMurdererConditionFunction(0, 0, 0,
/// result)` and answers what it answers.
pub fn fn_005cd630(e: &mut Engine, a: ScriptArgs) -> bool {
    e.call(
        IS_PC_A_MURDERER_CONDITION,
        &args![0u32, 0u32, 0u32, a.result],
    )
    .bool()
}

// Typed from 005cd650
/// A command that parses one number and, when `thisObj` is an actor, passes
/// it to `008a8010`; if the actor's `GetForceNextUpdate` says so, the
/// actor's base form re-initialises its worn items: a creature (slot
/// `0x21c`) through `TESCreature::InitDefaultWorn(actor, 1, 1, 1)`, any
/// other through `00606540(actor, slot 0x1e8 result, 1)`. False only when
/// the parameter does not parse.
pub fn fn_005cd650(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([value]) = parse_into(e, a, [0]) else {
        return false;
    };
    if a.this_obj.is_null() {
        return true;
    }
    let actor = cast_to_actor(e, a.this_obj);
    if actor == 0 {
        return true;
    }
    e.call(ACTOR_APPLY_VALUE, &args![actor, value]);
    if !e.call(GET_FORCE_NEXT_UPDATE, &args![actor]).bool() {
        return true;
    }
    if e.vcall(actor, 0x21c, &args![]).bool() {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        e.call(INIT_DEFAULT_WORN, &args![form, actor, 1u32, 1u32, 1u32]);
    } else {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, actor));
        let value = e.vcall(actor, 0x1e8, &args![]).u32();
        // The seam around this call (`0x5CD736`, ADR-0016): JIP LN NVSE's LockEquipment hook
        // re-equips differently when `TESNPC::ReEquipAll` runs for this command (its hook reads the
        // return address `0x5CD73B`), so the call is marked (a guard). The seam itself has an
        // `e.site` too (no handler is registered there in the built-in port; the hook is answered
        // by the mark). While the hook has no user: one load.
        e.site(0x005c_d736, &args![form, actor, value, 1u32]);
        let mark = e.mark_caller(engine_core::extend::Hook::LockEquipment, 0x005c_d736);
        e.call(NPC_REFRESH_WORN, &args![form, actor, value, 1u32]);
        drop(mark);
    }
    true
}

// Typed from 005cd750
/// `Script::SelectPlayerSpellFunction` (Xbox PDB): parses a form. A
/// `TESObjectBOOK` is selected through `PlayerCharacter` (`0094c950`); any
/// other form is cast to `SpellItem` and the address of its magic item part
/// (`+0x18`, or 0) becomes the player's selected spell. With the echo flag it
/// prints "Player Spell set to %s" with the spell's name or "NONE". False
/// only when the parameter does not parse.
pub fn script_select_player_spell_function(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form]) = parse_into(e, a, [0]) else {
        return false;
    };
    if form == 0 {
        return true;
    }
    let player = e.mem.u32(0x011d_ea3c);
    let spell = cast_form(e, form, RTTI_TES_FORM, RTTI_SPELL_ITEM);
    let book = cast_form(e, form, RTTI_TES_FORM, RTTI_TES_OBJECT_BOOK);
    if book == 0 {
        let item = if spell != 0 { spell + 0x18 } else { 0 };
        e.call(PLAYER_SET_SELECTED_SPELL, &args![player, item]);
    } else {
        e.call(PLAYER_SELECT_BOOK, &args![player, book]);
    }
    if echo_enabled(e) {
        let name = if spell == 0 {
            TEXT_NONE
        } else {
            e.call(STRING_TEXT_OR_EMPTY, &args![spell + 0x18]).u32()
        };
        console_print(e, &[FORMAT_PLAYER_SPELL_SET, name]);
    }
    true
}

// Typed from 005cd870
/// A command that zeroes the result and parses an actor base and a number;
/// with the base set, its flag bit 2 (`TESActorBaseData` at `+0x30`) is set
/// when the number is above 0, else cleared (see [`fn_005cd8f0`]). False
/// only when the parameters do not parse.
pub fn fn_005cd870(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([base, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if base != 0 {
        typed_call!(
            FAMILY,
            0x005c_d8f0,
            fn_005cd8f0(e, Ptr::new(base + 0x30), ((number as i32) > 0) as u8)
        );
    }
    true
}

// Typed from 005cd8f0
/// `thiscall` on a `TESActorBaseData`: `TESActorBaseData::SetFlagBit(2,
/// value, 1)`.
pub fn fn_005cd8f0(e: &mut Engine, this: Ptr, value: u8) {
    e.call(SET_FLAG_BIT, &args![this, 2u32, value, 1u32]);
}

// Typed from 005cd910
/// A command that zeroes the result and parses a form and a number; with the
/// form set, calls its virtual slot `0xcc` with whether the number is above
/// 0. False only when the parameters do not parse.
pub fn fn_005cd910(e: &mut Engine, a: ScriptArgs) -> bool {
    e.mem.set_f64(a.result.addr(), 0.0);
    let Some([form, number]) = parse_into(e, a, [0, 0]) else {
        return false;
    };
    if form != 0 {
        e.vcall(form, 0xcc, &args![((number as i32) > 0) as u32]);
    }
    true
}
