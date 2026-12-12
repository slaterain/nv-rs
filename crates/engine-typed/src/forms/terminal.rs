//! `BGSTerminal`'s unit (`004ffcb0` to `00501ae0`): the terminal's `InitItem`, `Load`, save, copy
//! and compare, its menu items' constructor, destructors, list and result script, the +0xa0 word's
//! setter (the password), the hacking difficulty, minimum skill and mini-game value, `Activate` and
//! `HandleOpenFinish`, and a reference's terminal state (hacked, locked out, lock level), with the
//! script referenced object's constructor and the thread word `InitItem` sets.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`; `0041bf80` and `00709470` log the words the exe pushes
//! (a whole -1, a sixth 0) that their callees don't read. Called by address: what has no native
//! body and the overridable addresses (`005b5e40`, `005ac1e0`, `007052f0`). Virtual calls stay
//! virtual. The one-line bodies are done in place: `005d43c0` (+0x44: a reference's extra data
//! list, a script's referenced objects), a list node's item and empty test (`006815c0`,
//! `008256d0`), the form type (`00401170`), the record writer's big-endian byte (`00401500`) and a
//! float setting's value (`00403e20`, the setting's +4).
//!
//! **Which thread.** The loaders' threads (`Load`, `InitItem`) and main. The hacking level's
//! multiply is the exe's x87 `FMUL` under the running thread's control word ([`x87_mul`]), its
//! product truncated as the exe's `FISTP qword` under the rounding it sets
//! ([`x87_fistp64_chop`]); the floats the exe loads and stores go through the x87's load and store,
//! and the karma reward and the skill in the message through the C runtime's typed `_ftol2`.

use super::{actor_base_data, conditions, debug_string, tesform, unplaced_members, FAMILY};
use crate::{cell_refs, crt, dispatch, draw_f, extra_data, game_update, interface, magic, scripts};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_fistp64_chop, x87_load32, x87_mul, x87_quiet_bits, x87_store32, X87Ext,
};
use engine_core::{args, typed_call, Engine, Ptr};

// ---- the terminal and its menu items ----
/// The terminal's fields: the full name (+0x30), the model (+0x3c), the script (+0x5c), the
/// destructible data (+0x68), the open/close form (+0x70), the sound (+0x74), the description
/// (+0x90), the menu item list (+0x98), the password (+0xa0), the difficulty (+0xa4) and the flags
/// byte (+0xa5).
const FULL_NAME: u32 = 0x30;
const MODEL: u32 = 0x3c;
const SCRIPT: u32 = 0x5c;
const DESTRUCTIBLE: u32 = 0x68;
const OPEN_CLOSE: u32 = 0x70;
const SOUND: u32 = 0x74;
const DESCRIPTION: u32 = 0x90;
const MENU_ITEMS: u32 = 0x98;
const PASSWORD: u32 = 0xa0;
const DIFFICULTY: u32 = 0xa4;
const FLAGS: u32 = 0xa5;
/// A menu item's size and fields: the response text (+0), the result text (+8), the result script
/// (+0x10), the conditions (+0x64), the display note (+0x6c), the submenu (+0x70), the flags byte
/// (+0x74).
const ITEM_SIZE: u32 = 0x78;
const RESULT_TEXT: u32 = 8;
const RESULT_SCRIPT: u32 = 0x10;
const CONDITIONS: u32 = 0x64;
const DISPLAY_NOTE: u32 = 0x6c;
const SUBMENU: u32 = 0x70;
const ITEM_FLAGS: u32 = 0x74;
/// A script referenced object's size, its form (+8) and its variable id (+0xc).
const REFERENCED_OBJECT_SIZE: u32 = 0x10;
const REFERENCED_FORM: u32 = 8;
const REFERENCED_VARIABLE: u32 = 0xc;
/// The byte of a script's header the item clears (+0x10 of `00500940`'s address).
const HEADER_BYTE: u32 = 0x10;
/// The form's slots: its name, its bound's load, its editor id's set.
const SLOT_NAME: u32 = 0x130;
const SLOT_LOAD_BOUND: u32 = 0xe0;
const SLOT_SET_EDITOR_ID: u32 = 0x134;
/// The thread word `004fffe0` sets (+0x2b8 of the TLS block).
const THREAD_WORD: u32 = 0x2b8;

// ---- the strings and lists ----
/// The string's constructor, destructor and set from a C string (`thiscall(string, text, 0)`).
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
const STRING_SET: u32 = 0x0040_37f0;
/// A string copied from another (`00501c10`) and compared with another (`00501c30`, true when
/// different).
const STRING_COPY: u32 = 0x0050_1c10;
const STRING_DIFFERS: u32 = 0x0050_1c30;
/// A list's first node removed (`0063f7b0`), an item appended through a pointer to it
/// (`00905820`), the item count (`005ae380`).
const LIST_REMOVE_FIRST: u32 = 0x0063_f7b0;
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const LIST_COUNT: u32 = 0x005a_e380;

// ---- `InitItem` ----
/// Form flag 0x8's test and `TESObjectACTI::InitItem`.
const FLAG_8_TEST: u32 = 0x0040_13e0;
const ACTIVATOR_INIT_ITEM: u32 = 0x0051_0770;
/// The type descriptors the casts name: `TESForm`, the note and the terminal.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_NOTE: u32 = 0x0118_640c;
const TYPE_TERMINAL: u32 = 0x0118_9ebc;
/// The warning log (YUP and xNVSE may replace it), the warning count and the warnings' disable.
const LOG_WARNING: u32 = 0x005b_5e40;
const WARNING_COUNT: u32 = 0x0046_e8a0;
const DISABLE_WARNINGS: u32 = 0x0043_b2b0;
/// The warnings: a missing password, display note and submenu, the result script's and the
/// conditions' errors.
const FORMAT_NO_PASSWORD: u32 = 0x0102_5c80;
const FORMAT_NO_NOTE: u32 = 0x0102_5c20;
const FORMAT_NO_SUBMENU: u32 = 0x0102_5bc8;
const FORMAT_SCRIPT_ERRORS: u32 = 0x0102_5b30;
const FORMAT_CONDITION_ERRORS: u32 = 0x0102_5a98;
/// The result script's and the conditions' `InitItem`.
const SCRIPT_INIT_ITEM: u32 = 0x005a_b400;
const CONDITIONS_INIT_ITEM: u32 = 0x0068_0a20;

// ---- `Load` ----
/// The file: the chunk's tag, the next chunk, a chunk word, chunk data of at most a size, the
/// chunk's size and whether its data needs swapping.
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const NEXT_CHUNK: u32 = 0x0047_26f0;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const CHUNK_SIZE: u32 = 0x0040_1660;
const FILE_NEEDS_SWAP: u32 = 0x0040_1680;
/// The editor id and a variable's name read at most this many bytes.
const NAME_MAX: u32 = 0x200;
/// The components' loads: the full name, the model's chunks, the texture swaps, the script's form
/// and its `InitItem`, the destructible data, the description, the sound.
const FULL_NAME_LOAD: u32 = 0x0048_7050;
const MODEL_LOAD: u32 = 0x0048_92d0;
const TEXTURE_SWAPS_LOAD: u32 = 0x0048_a7b0;
const SCRIPT_SET: u32 = 0x006e_cd40;
const SCRIPTABLE_INIT_ITEM: u32 = 0x0048_cd90;
const DESTRUCTIBLE_LOAD: u32 = 0x0047_81e0;
const DESCRIPTION_LOAD: u32 = 0x0048_2d50;
const SET_SOUND: u32 = 0x004f_ebb0;
/// A menu item's chunks: the conditions' load, the result script's compile data.
const CONDITIONS_LOAD: u32 = 0x0068_0960;
const SET_COMPILE_DATA: u32 = 0x005a_ae70;
/// The script variable being loaded (a global), its size, constructor and load, and the result
/// script's variable list; the result script's referenced objects.
const CURRENT_VARIABLE: u32 = 0x011c_83d4;
const VARIABLE_SIZE: u32 = 0x20;
const VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const VARIABLE_LOAD: u32 = 0x005e_2a20;
const VARIABLE_LIST: u32 = 0x005d_43e0;
/// A script's referenced objects (+0x44, `005d43c0` in place).
const REFERENCED_OBJECTS: u32 = 0x44;
/// A variable's name (+0x18).
const VARIABLE_NAME: u32 = 0x18;
const SIG_ANAM: u32 = 0x4d41_4e41;
const SIG_CTDA: u32 = 0x4144_5443;
const SIG_DESC: u32 = 0x4353_4544;
const SIG_DEST: u32 = 0x5453_4544;
const SIG_DNAM: u32 = 0x4d41_4e44;
const SIG_DSTD: u32 = 0x4454_5344;
const SIG_EDID: u32 = 0x4449_4445;
const SIG_FULL: u32 = 0x4c4c_5546;
const SIG_INAM: u32 = 0x4d41_4e49;
const SIG_ITXT: u32 = 0x5458_5449;
const SIG_MODD: u32 = 0x4444_4f4d;
const SIG_MODL: u32 = 0x4c44_4f4d;
const SIG_MODS: u32 = 0x5344_4f4d;
const SIG_MODT: u32 = 0x5444_4f4d;
const SIG_MOSD: u32 = 0x4453_4f4d;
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

// ---- the save, copy and compare ----
/// The components' saves: the full name, the model (three tags), the script, the destructible
/// data, the description; the result script's and the conditions'.
const FULL_NAME_SAVE: u32 = 0x0048_7010;
const MODEL_SAVE: u32 = 0x0048_a520;
const SCRIPTABLE_SAVE: u32 = 0x0048_cca0;
const DESTRUCTIBLE_SAVE: u32 = 0x0047_7f20;
const DESCRIPTION_SAVE: u32 = 0x0048_2cb0;
const RESULT_SCRIPT_SAVE: u32 = 0x005a_be00;
const CONDITIONS_SAVE: u32 = 0x0068_0910;
/// The password's getter (the word at +0xa0) and the record writer's big-endian byte (`00401500`
/// in place).
const GET_PASSWORD: u32 = 0x004f_d400;
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The result script's and the conditions' copy (the conditions' with 0) and compare; the
/// activator part's copy and compare.
const RESULT_SCRIPT_COPY: u32 = 0x005a_a420;
const RESULT_SCRIPTS_DIFFER: u32 = 0x005a_b240;
const CONDITIONS_COPY: u32 = 0x0068_0a70;
const CONDITIONS_DIFFER: u32 = 0x0068_0b70;
const ACTIVATOR_COPY: u32 = 0x0051_1120;
const ACTIVATOR_DIFFERS: u32 = 0x0051_11e0;
/// The menu item's result script's constructor and destructor.
const SCRIPT_CONSTRUCT: u32 = 0x005a_a0f0;
const SCRIPT_DESTRUCT: u32 = 0x005a_a1a0;

// ---- the hacking ----
/// A reference's extra data list (+0x44, `005d43c0` in place).
const EXTRA_LIST: u32 = 0x44;
/// The player (a global) and its level (a word).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_LEVEL: u32 = 0x0087_f9f0;
/// `fHackLevelMult`; `fHackingMinSkillVeryEasy` to `VeryHard` by lock level; the `float` past
/// them.
const HACK_LEVEL_MULT: u32 = 0x011c_83c4;
const HACKING_MIN_SKILL: [u32; 5] = [
    0x011d_961c,
    0x011d_9660,
    0x011d_9684,
    0x011d_95d4,
    0x011d_9640,
];
const UNHACKABLE_MIN_SKILL: u32 = 0x0101_6970;
/// The highest lock level and the highest mini-game value.
const MAX_LOCK_LEVEL: u32 = 4;
const MAX_MINI_GAME_VALUE: i32 = 0xc;
/// A terminal state's hacked bit and its lockout count's mask; the extra data type it is.
const HACKED: u8 = 0x80;
const LOCKOUT_COUNT: u8 = 0x7f;
const KIND_TERMINAL_STATE: u8 = 0x50;
/// The reference's changed-flags slot and the flag the terminal state sets.
const SLOT_SET_CHANGED: u32 = 0x48;
const CHANGED_TERMINAL: u32 = 0x8000_0000;
/// The lock levels `IsUnlocked` reads: unlocked, and none set.
const LOCK_UNLOCKED: i8 = -2;
const LOCK_NONE: i8 = -1;
/// The lock override for none: the whole word -1 the exe pushes to
/// `ExtraDataList::SetLockOverride` (`0041bf80`, a byte), which reads its low byte.
const NO_LOCK_OVERRIDE: u32 = 0xffff_ffff;
/// `BGSEntryPoint::HandleEntryPoint` (cdecl), its hacking point, and the `double` the answer is
/// compared with.
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const ENTRY_POINT_HACKING: u32 = 0x14;
const LOCKOUT_COMPARE: u32 = 0x0101_2060;
/// The reference's furniture tests: its object (`00569b80`), furniture (`00568680`), a free
/// marker (`00568260`, with 1).
const FURNITURE_OBJECT: u32 = 0x0056_9b80;
const IS_FURNITURE: u32 = 0x0056_8680;
const HAS_FREE_MARKER: u32 = 0x0056_8260;

// ---- `Activate` and `HandleOpenFinish` ----
/// `BGSOpenCloseForm::GetOpenState` and `HandleActivate` (cdecl: reference, activator, 0).
const GET_OPEN_STATE: u32 = 0x0047_b250;
const HANDLE_ACTIVATE: u32 = 0x0047_a560;
/// `PlayerCharacter::GetTerminalAccess` and the access that is too low a skill.
const GET_TERMINAL_ACCESS: u32 = 0x0096_6c60;
const ACCESS_SKILL_TOO_LOW: u32 = 4;
/// The open state that hands the activation to the open/close form.
const OPEN: u32 = 1;
/// The skill message: `004bd510` (cdecl, two floats), the actor value's name (`0066e950`) of 0x28,
/// the format setting's text (`004c69f0` on `011c8394`), the string's formatter.
const SKILL_ROUND: u32 = 0x004b_d510;
const ACTOR_VALUE_NAME: u32 = 0x0066_e950;
const ACTOR_VALUE_SCIENCE: u32 = 0x28;
const SETTING_TEXT: u32 = 0x004c_69f0;
const SKILL_MESSAGE_SETTING: u32 = 0x011c_8394;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// The message (cdecl: text, 0, icon, 0, a float, 0), its `float`, the two icons, the text of the
/// terminal in use (a string setting at `011d4810`).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_FLOAT: u32 = 0x0101_62c0;
const ICON_ANGRY: u32 = 0x0102_5cdc;
const ICON_SAD: u32 = 0x0102_08a0;
const IN_USE_TEXT: u32 = 0x011d_4810;
/// The pop-up sound: the handle by name (`thiscall(audio, handle, name, flags)`), its play (0),
/// its release; `"UIPopUpMessageGeneral"` and its flags.
const SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_PLAY: u32 = 0x00ad_8830;
const POPUP_SOUND: u32 = 0x0102_5cc4;
const POPUP_SOUND_FLAGS: u32 = 0x121;
/// The owner: whether the activator is one (`thiscall(reference, activator, 1)`), the form type
/// (`00401170`) of a faction (8), the karma's actor value (0x17) read through the owner's +0x100
/// slot 0xc, the alignments that give no reward (evil 2, very evil 4), the karma setting and the
/// player's reward.
const IS_AN_OWNER: u32 = 0x0057_85e0;
/// A form's type byte (+4, `00401170` in place).
const FORM_TYPE: u32 = 4;
const FORM_TYPE_FACTION: u32 = 8;
const OWNER_ACTOR_VALUES: u32 = 0x100;
const SLOT_ACTOR_VALUE: u32 = 0xc;
const ACTOR_VALUE_KARMA: u32 = 0x17;
const ALIGNMENT_EVIL: i32 = 2;
const ALIGNMENT_VERY_EVIL: i32 = 4;
const KARMA_SETTING: u32 = 0x011c_de20;
const REWARD_KARMA: u32 = 0x0094_fd30;
/// `Interface::QueueMenuCreate`'s menus (`00709470`, cdecl; the exe pushes a sixth word, 0, past
/// the five it reads): computers (3) and hacking (2).
const MENU_COMPUTERS: u32 = 3;
const MENU_HACKING: u32 = 2;
/// The script's run (`thiscall(script, reference, locals, 0, 1)`; JIP LN may replace it).
const SCRIPT_RUN: u32 = 0x005a_c1e0;

/// A list node's item address (`006815c0`, in place: the node itself).
fn node_item(node: u32) -> u32 {
    node
}

/// A list node's next (`00726070`).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// Whether a list node is empty (`008256d0`, in place: both words zero).
fn node_empty(e: &mut Engine, node: u32) -> bool {
    e.mem.u32(node) == 0 && e.mem.u32(node.wrapping_add(4)) == 0
}

/// A form's id (`0084e3a0`).
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// A string's characters (`00559450`).
fn chars(e: &mut Engine, string: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string))
}

/// The terminal's menu item list (`00461150`).
fn menu_items(e: &mut Engine, terminal: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0046_1150,
        unplaced_members::member_98(e, terminal)
    )
}

/// A script's header (`00500940`: +0x18).
fn header_of(e: &mut Engine, script: u32) -> u32 {
    typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(script))
    )
}

/// `operator new`.
fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// `__RTDynamicCast(form, 0, TESForm, target, 0)`.
fn cast(e: &mut Engine, form: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, TYPE_TES_FORM, target, 0u32)
    )
}

/// `00484ab0` (form flag 8 set or cleared).
fn set_flag_8(e: &mut Engine, form: u32, on: bool) {
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, form, on));
}

/// A float setting's value's address (`00403e20`, in place: the setting's +4).
fn setting_value(setting: u32) -> u32 {
    setting.wrapping_add(4)
}

/// `_ftol2_sse`'s low word.
fn truncate(e: &mut Engine, value: f64) -> u32 {
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    crt::low_word(whole)
}

/// A reference's extra data list.
fn extra_list(reference: u32) -> u32 {
    reference.wrapping_add(EXTRA_LIST)
}

/// A reference's terminal state (`0041bf50` on its extra data list).
fn terminal_state(e: &mut Engine, reference: u32) -> u8 {
    let list = extra_list(reference);
    typed_call!(
        extra_data::FAMILY,
        0x0041_bf50,
        extra_data::cell_data::terminal_state(e, list)
    )
}

/// A reference's terminal state set (`0041be10`), then the reference marked changed.
fn set_terminal_state(e: &mut Engine, reference: u32, state: u8) {
    let list = extra_list(reference);
    typed_call!(
        extra_data::FAMILY,
        0x0041_be10,
        extra_data::cell_data::set_terminal_state(e, list, state)
    );
    e.vcall(reference, SLOT_SET_CHANGED, &args![CHANGED_TERMINAL]);
}

/// A reference's lock level (`0041c060` on its extra data list, a signed byte).
fn lock_level(e: &mut Engine, reference: u32) -> i8 {
    let list = extra_list(reference);
    typed_call!(
        extra_data::FAMILY,
        0x0041_c060,
        extra_data::cell_data::lock_override(e, list)
    ) as i8
}

/// The form id at `id_at`, given the compile index of `terminal`'s file and looked up, cast to
/// `target`.
fn resolve(e: &mut Engine, terminal: u32, id_at: u32, target: u32) -> u32 {
    let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, terminal, -1));
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, id_at, file)
    );
    let id = e.mem.u32(id_at);
    let found = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    cast(e, found, target)
}

/// The terminal's form id and its name (slot 0x130), in the order the exe computes them.
fn id_and_name(e: &mut Engine, terminal: u32) -> (u32, u32) {
    let id = form_id(e, terminal);
    let name = e.vcall(terminal, SLOT_NAME, &args![]).u32();
    (id, name)
}

// Typed from 004ffcb0
/// `BGSTerminal::InitItem` (Xbox PDB, `thiscall`): nothing once form flag 8 is set (`004013e0`).
/// Else `TESObjectACTI::InitItem`, then the password's id at +0xa0 resolved to a note when set (a
/// warning with the id, the name and the form id when missing), then for each menu item, counted
/// from 0: its display note's and submenu's ids resolved when set (a warning each when missing),
/// then its result script's and its conditions' `InitItem` with the terminal, each with warnings
/// disabled and the thread word cleared around it, the word put back to the warning count from
/// before, and a warning when the count after is not 0. Flag 8 set.
pub fn init_item(e: &mut Engine, this: u32) {
    if e.call(FLAG_8_TEST, &args![this]).u8() != 0 {
        return;
    }
    e.call(ACTIVATOR_INIT_ITEM, &args![this]);
    e.with_stack(4, |e, id_at| {
        let id_at = id_at.addr();
        let password = e.mem.u32(this.wrapping_add(PASSWORD));
        e.mem.set_u32(id_at, password);
        if password != 0 {
            let note = resolve(e, this, id_at, TYPE_NOTE);
            e.mem.set_u32(this.wrapping_add(PASSWORD), note);
            if e.mem.u32(this.wrapping_add(PASSWORD)) == 0 {
                let (id, name) = id_and_name(e, this);
                let raw = e.mem.u32(id_at);
                e.call(LOG_WARNING, &args![FORMAT_NO_PASSWORD, raw, name, id]);
            }
        }
        let mut index = 0u32;
        let mut node = menu_items(e, this);
        while node != 0 && !node_empty(e, node) {
            let item_at = node_item(node);
            let item = e.mem.u32(item_at);
            node = node_next(e, node);
            for (field, target, format) in [
                (DISPLAY_NOTE, TYPE_NOTE, FORMAT_NO_NOTE),
                (SUBMENU, TYPE_TERMINAL, FORMAT_NO_SUBMENU),
            ] {
                let at = item.wrapping_add(field);
                if e.mem.u32(at) == 0 {
                    continue;
                }
                let raw = e.mem.u32(at);
                e.mem.set_u32(id_at, raw);
                let found = resolve(e, this, id_at, target);
                e.mem.set_u32(at, found);
                if e.mem.u32(at) == 0 {
                    let (id, name) = id_and_name(e, this);
                    let raw = e.mem.u32(id_at);
                    e.call(LOG_WARNING, &args![format, raw, index, name, id]);
                }
            }
            for (callee, offset, format) in [
                (SCRIPT_INIT_ITEM, RESULT_SCRIPT, FORMAT_SCRIPT_ERRORS),
                (CONDITIONS_INIT_ITEM, CONDITIONS, FORMAT_CONDITION_ERRORS),
            ] {
                let before = e.call(WARNING_COUNT, &args![]).u32();
                e.call(DISABLE_WARNINGS, &args![1u32]);
                typed_call!(FAMILY, 0x004f_ffe0, set_thread_word(e, 0));
                e.call(callee, &args![item.wrapping_add(offset), this]);
                e.call(DISABLE_WARNINGS, &args![0u32]);
                let errors = e.call(WARNING_COUNT, &args![]).u32();
                typed_call!(FAMILY, 0x004f_ffe0, set_thread_word(e, before));
                if errors != 0 {
                    let (id, name) = id_and_name(e, this);
                    e.call(LOG_WARNING, &args![format, index, name, id]);
                }
            }
            index = index.wrapping_add(1);
        }
    });
    set_flag_8(e, this, true);
}

// Typed from 004fffe0
/// Stores `value` in the calling thread's word at +0x2b8 of its TLS block (cdecl).
pub fn set_thread_word(e: &mut Engine, value: u32) {
    let block = e.tls();
    e.mem.set_u32(block.wrapping_add(THREAD_WORD), value);
}

/// `this + offset`, or 0 for a null `this` (the exe's base-class pointer adjust).
fn component(this: u32, offset: u32) -> u32 {
    if this == 0 {
        0
    } else {
        this.wrapping_add(offset)
    }
}

/// A chunk word read into the stack word at `at`, zeroed first.
fn chunk_word(e: &mut Engine, file: u32, at: u32) -> u32 {
    e.mem.set_u32(at, 0);
    e.call(GET_CHUNK_WORD, &args![file, at]);
    e.mem.u32(at)
}

/// The chunk's size.
fn chunk_size(e: &mut Engine, file: u32) -> u32 {
    e.call(CHUNK_SIZE, &args![file]).u32()
}

/// `SCRO`/`SCRV`: a new referenced object (null when the allocation fails) kept at `object_at`,
/// the chunk's word read into `value_at` (not zeroed first) and stored at its `field`, then the
/// object's address appended to the result script's referenced objects.
fn load_referenced_object(
    e: &mut Engine,
    file: u32,
    item: u32,
    object_at: u32,
    value_at: u32,
    field: u32,
) {
    let block = operator_new(e, REFERENCED_OBJECT_SIZE);
    let object = if block != 0 {
        typed_call!(FAMILY, 0x0050_0910, referenced_object_construct(e, block))
    } else {
        0
    };
    e.mem.set_u32(object_at, object);
    e.call(GET_CHUNK_WORD, &args![file, value_at]);
    let value = e.mem.u32(value_at);
    e.mem.set_u32(object.wrapping_add(field), value);
    let list = item
        .wrapping_add(RESULT_SCRIPT)
        .wrapping_add(REFERENCED_OBJECTS);
    e.call(LIST_ADD_TAIL, &args![list, object_at]);
}

// Typed from 00500000
/// The terminal's `Load` (`thiscall`, `RET 4`: the file): `TESForm::LoadForm`, flag 8 cleared,
/// then each chunk until the tag is 0 or the next chunk fails. The terminal's: `EDID` (slot
/// 0x134), `OBND` (slot 0xe0), `FULL`, `MODL`/`MODD`/`MOSD`/`MODT`, `MODS`, `SCRI` (the script and
/// its `InitItem`), `DSTD`/`DEST`, `DESC`, `SNAM`, `PNAM` (the password) and `DNAM` (4 bytes at
/// +0xa4); the component addresses are null for a null `this`. `ITXT` starts a menu item (its
/// response text from the chunk, appended); the item's chunks after it: `RNAM`, `ANAM`, `INAM`,
/// `TNAM` and `CTDA` (nothing without an item), `SCHR` (the script header, swapped when the file
/// needs it), `SCDA` (the compile data from a zeroed buffer), `SCRO`/`SCRV` (referenced objects),
/// and `SLSD`/`SCVR`: the current chunk's tag read again (`004726b0`); an `SLSD` makes a new script
/// variable (kept in `011c83d4`, loaded, appended to the script's variables), an `SCVR` names the
/// current variable, when there is one. Answers true.
pub fn load(e: &mut Engine, this: u32, file: u32) -> bool {
    typed_call!(FAMILY, 0x0048_5110, tesform::load_form(e, this, file));
    set_flag_8(e, this, false);
    let mut item = 0u32;
    e.with_stack(0x20, |e, frame| {
        let word_at = frame.addr();
        let scro_object_at = word_at.wrapping_add(4);
        let scro_value_at = word_at.wrapping_add(8);
        let scrv_object_at = word_at.wrapping_add(0xc);
        let scrv_value_at = word_at.wrapping_add(0x10);
        loop {
            let chunk = e.call(GET_TES_CHUNK, &args![file]).u32();
            if chunk == 0 {
                break;
            }
            match chunk {
                SIG_DNAM => {
                    let at = this.wrapping_add(DIFFICULTY);
                    e.call(GET_CHUNK_DATA, &args![file, at, 4u32]);
                }
                SIG_SLSD | SIG_SCVR => {
                    if e.call(GET_TES_CHUNK, &args![file]).u32() == SIG_SLSD {
                        let block = operator_new(e, VARIABLE_SIZE);
                        let variable = if block != 0 {
                            e.call(VARIABLE_CONSTRUCT, &args![block]).u32()
                        } else {
                            0
                        };
                        e.mem.set_u32(CURRENT_VARIABLE, variable);
                        let variable = e.mem.u32(CURRENT_VARIABLE);
                        e.call(VARIABLE_LOAD, &args![variable, file]);
                        let list = e
                            .call(VARIABLE_LIST, &args![item.wrapping_add(RESULT_SCRIPT)])
                            .u32();
                        e.call(LIST_ADD_TAIL, &args![list, CURRENT_VARIABLE]);
                    } else if e.mem.u32(CURRENT_VARIABLE) != 0 {
                        let size = chunk_size(e, file);
                        e.with_stack(size, |e, buffer| {
                            e.call(GET_CHUNK_DATA, &args![file, buffer, NAME_MAX]);
                            let name = e.mem.u32(CURRENT_VARIABLE).wrapping_add(VARIABLE_NAME);
                            e.call(STRING_SET, &args![name, buffer, 0u32]);
                        });
                    }
                }
                SIG_MODD | SIG_MODL | SIG_MOSD | SIG_MODT => {
                    e.call(MODEL_LOAD, &args![component(this, MODEL), file]);
                }
                SIG_SCDA => {
                    let size = chunk_size(e, file);
                    e.with_stack(size, |e, buffer| {
                        typed_call!(
                            crt::FAMILY,
                            0x0040_3d30,
                            crt::mem::memset_wrapper(e, buffer, 0, size)
                        );
                        e.call(GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                        let script = item.wrapping_add(RESULT_SCRIPT);
                        e.call(SET_COMPILE_DATA, &args![script, size, buffer]);
                    });
                }
                SIG_CTDA => {
                    if item != 0 {
                        let conditions = item.wrapping_add(CONDITIONS);
                        e.call(CONDITIONS_LOAD, &args![conditions, file]);
                    }
                }
                SIG_DESC => {
                    e.call(DESCRIPTION_LOAD, &args![component(this, DESCRIPTION), file]);
                }
                SIG_EDID => {
                    let size = chunk_size(e, file);
                    e.with_stack(size, |e, buffer| {
                        e.call(GET_CHUNK_DATA, &args![file, buffer, NAME_MAX]);
                        e.vcall(this, SLOT_SET_EDITOR_ID, &args![buffer]);
                    });
                }
                SIG_OBND => {
                    e.vcall(this, SLOT_LOAD_BOUND, &args![file]);
                }
                SIG_DSTD | SIG_DEST => {
                    e.call(
                        DESTRUCTIBLE_LOAD,
                        &args![component(this, DESTRUCTIBLE), file],
                    );
                }
                SIG_SCRI => {
                    let script = chunk_word(e, file, word_at);
                    e.call(SCRIPT_SET, &args![this.wrapping_add(SCRIPT), script]);
                    e.call(
                        SCRIPTABLE_INIT_ITEM,
                        &args![this.wrapping_add(SCRIPT), this],
                    );
                }
                SIG_FULL => {
                    e.call(FULL_NAME_LOAD, &args![component(this, FULL_NAME), file]);
                }
                SIG_ANAM => {
                    if item != 0 {
                        let at = item.wrapping_add(ITEM_FLAGS);
                        e.call(GET_CHUNK_DATA, &args![file, at, 1u32]);
                    }
                }
                SIG_SCHR => {
                    let header = header_of(e, item.wrapping_add(RESULT_SCRIPT));
                    e.call(GET_CHUNK_DATA, &args![file, header, 0u32]);
                    if e.call(FILE_NEEDS_SWAP, &args![file]).u8() != 0 {
                        let header = header_of(e, item.wrapping_add(RESULT_SCRIPT));
                        typed_call!(
                            extra_data::FAMILY,
                            0x0041_4220,
                            extra_data::records::swap_four_words(e, header)
                        );
                    }
                }
                SIG_PNAM => {
                    let note = chunk_word(e, file, word_at);
                    typed_call!(FAMILY, 0x0050_0a20, set_word_a0(e, this, note));
                }
                SIG_INAM => {
                    if item != 0 {
                        let note = chunk_word(e, file, word_at);
                        e.mem.set_u32(item.wrapping_add(DISPLAY_NOTE), note);
                    }
                }
                SIG_TNAM => {
                    if item != 0 {
                        let submenu = chunk_word(e, file, word_at);
                        e.mem.set_u32(item.wrapping_add(SUBMENU), submenu);
                    }
                }
                SIG_RNAM => {
                    if item != 0 {
                        let size = chunk_size(e, file);
                        e.with_stack(size, |e, buffer| {
                            e.call(GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                            let text = item.wrapping_add(RESULT_TEXT);
                            e.call(STRING_SET, &args![text, buffer, 0u32]);
                        });
                    }
                }
                SIG_SNAM => {
                    let sound = chunk_word(e, file, word_at);
                    e.call(SET_SOUND, &args![this, sound]);
                }
                SIG_SCRO => {
                    load_referenced_object(
                        e,
                        file,
                        item,
                        scro_object_at,
                        scro_value_at,
                        REFERENCED_FORM,
                    );
                }
                SIG_SCRV => {
                    load_referenced_object(
                        e,
                        file,
                        item,
                        scrv_object_at,
                        scrv_value_at,
                        REFERENCED_VARIABLE,
                    );
                }
                SIG_MODS => {
                    let size = chunk_size(e, file);
                    e.with_stack(size, |e, buffer| {
                        e.call(GET_CHUNK_DATA, &args![file, buffer, size]);
                        let swaps = typed_call!(
                            magic::FAMILY,
                            0x0040_3570,
                            magic::alchemy_item::form_version(e, Ptr::new(file))
                        );
                        e.call(
                            TEXTURE_SWAPS_LOAD,
                            &args![this.wrapping_add(MODEL), buffer, size, u32::from(swaps)],
                        );
                    });
                }
                SIG_ITXT => {
                    let size = chunk_size(e, file);
                    e.with_stack(size, |e, buffer| {
                        e.call(GET_CHUNK_DATA, &args![file, buffer, 0u32]);
                        let block = operator_new(e, ITEM_SIZE);
                        let new_item = if block != 0 {
                            typed_call!(FAMILY, 0x0050_0960, item_construct(e, block))
                        } else {
                            0
                        };
                        e.call(STRING_SET, &args![new_item, buffer, 0u32]);
                        typed_call!(FAMILY, 0x0050_1170, add_item(e, this, new_item));
                        item = new_item;
                    });
                }
                _ => {}
            }
            if e.call(NEXT_CHUNK, &args![file]).u8() == 0 {
                break;
            }
        }
    });
    true
}

// Typed from 00500910
/// A script referenced object's constructor (`thiscall`): its editor id string, then the form and
/// the variable id zeroed. Answers `this`.
pub fn referenced_object_construct(e: &mut Engine, this: u32) -> u32 {
    e.call(STRING_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.wrapping_add(REFERENCED_FORM), 0);
    e.mem.set_u32(this.wrapping_add(REFERENCED_VARIABLE), 0);
    this
}

// Typed from 00500960
/// A menu item's constructor (`thiscall`): its two strings, its result script and its
/// conditions; the script gets flag 8 cleared, is made temporary and has the byte at +0x10 of its
/// header cleared; no display note, submenu or flags. Answers `this`.
pub fn item_construct(e: &mut Engine, this: u32) -> u32 {
    let script = this.wrapping_add(RESULT_SCRIPT);
    e.call(STRING_CONSTRUCT, &args![this]);
    e.call(STRING_CONSTRUCT, &args![this.wrapping_add(RESULT_TEXT)]);
    e.call(SCRIPT_CONSTRUCT, &args![script]);
    typed_call!(
        FAMILY,
        0x0068_0890,
        conditions::construct(e, this.wrapping_add(CONDITIONS))
    );
    set_flag_8(e, script, false);
    typed_call!(FAMILY, 0x0048_4490, tesform::set_temporary(e, script));
    let header = header_of(e, script);
    e.mem.set_u8(header.wrapping_add(HEADER_BYTE), 0);
    e.mem.set_u32(this.wrapping_add(DISPLAY_NOTE), 0);
    e.mem.set_u32(this.wrapping_add(SUBMENU), 0);
    e.mem.set_u8(this.wrapping_add(ITEM_FLAGS), 0);
    this
}

// Typed from 00500a20
/// Stores a word at +0xa0 (`thiscall`, `RET 4`): the terminal's password, a pick data's cache.
pub fn set_word_a0(e: &mut Engine, this: u32, value: u32) {
    e.mem.set_u32(this.wrapping_add(PASSWORD), value);
}

/// One of a menu item's strings saved: its characters and their terminating zero when it has
/// any, else a zero word.
fn save_item_string(e: &mut Engine, string: u32, tag: u32) {
    if chars(e, string) == 0 {
        typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, tag, 0));
        return;
    }
    let text = chars(e, string);
    let length = typed_call!(FAMILY, 0x0044_a670, debug_string::text_length(e, text));
    let text = chars(e, string);
    typed_call!(
        FAMILY,
        0x0048_56f0,
        tesform::add_chunk_array(e, tag, text, length.wrapping_add(1))
    );
}

/// A form's id saved under `tag` when the form is set.
fn save_form_id(e: &mut Engine, form: u32, tag: u32) {
    if form != 0 {
        let id = form_id(e, form);
        typed_call!(FAMILY, 0x0048_5910, tesform::add_chunk_word(e, tag, id));
    }
}

/// The `DNAM` block's swap (`00483710`, which does nothing on this platform).
fn swap_difficulty(e: &mut Engine, this: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.wrapping_add(DIFFICULTY))
    );
}

// Typed from 00500a40
/// `BGSTerminal::Save` (Xbox PDB, `thiscall`): `StartForm`; the full name, the model (`MODL`,
/// `MODT`, `MODS`), the script, the destructible data and the description; `SNAM` with the
/// sound's id and `PNAM` with the password's (its getter read twice) when set; the 4 bytes of
/// `DNAM` (swapped before and after when the writer swaps); per menu item `ITXT`, `RNAM`, `ANAM`
/// (the flags byte), `INAM` and `TNAM` (the display note's and submenu's ids when set), the result
/// script and the conditions. `CloseForm`.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    e.call(FULL_NAME_SAVE, &args![this.wrapping_add(FULL_NAME)]);
    e.call(
        MODEL_SAVE,
        &args![this.wrapping_add(MODEL), SIG_MODL, SIG_MODT, SIG_MODS],
    );
    e.call(SCRIPTABLE_SAVE, &args![this.wrapping_add(SCRIPT)]);
    e.call(DESTRUCTIBLE_SAVE, &args![this.wrapping_add(DESTRUCTIBLE)]);
    e.call(DESCRIPTION_SAVE, &args![this.wrapping_add(DESCRIPTION)]);
    let sound = e.mem.u32(this.wrapping_add(SOUND));
    save_form_id(e, sound, SIG_SNAM);
    if e.call(GET_PASSWORD, &args![this]).u32() != 0 {
        let password = e.call(GET_PASSWORD, &args![this]).u32();
        save_form_id(e, password, SIG_PNAM);
    }
    if e.mem.u8(BIG_ENDIAN) != 0 {
        swap_difficulty(e, this);
    }
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, SIG_DNAM, this.wrapping_add(DIFFICULTY), 4)
    );
    if e.mem.u8(BIG_ENDIAN) != 0 {
        swap_difficulty(e, this);
    }
    let mut node = menu_items(e, this);
    while node != 0 && !node_empty(e, node) {
        let item_at = node_item(node);
        let item = e.mem.u32(item_at);
        node = node_next(e, node);
        save_item_string(e, item, SIG_ITXT);
        save_item_string(e, item.wrapping_add(RESULT_TEXT), SIG_RNAM);
        let flags = u32::from(e.mem.u8(item.wrapping_add(ITEM_FLAGS)));
        typed_call!(
            FAMILY,
            0x0048_58f0,
            tesform::add_chunk_byte(e, SIG_ANAM, flags)
        );
        let note = e.mem.u32(item.wrapping_add(DISPLAY_NOTE));
        save_form_id(e, note, SIG_INAM);
        let submenu = e.mem.u32(item.wrapping_add(SUBMENU));
        save_form_id(e, submenu, SIG_TNAM);
        e.call(RESULT_SCRIPT_SAVE, &args![item.wrapping_add(RESULT_SCRIPT)]);
        e.call(CONDITIONS_SAVE, &args![item.wrapping_add(CONDITIONS)]);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}

// Typed from 00500cb0
/// The terminal's copy (`thiscall`, `RET 4`: the other form): nothing unless the other is a
/// terminal. Else its password and its 4 `DNAM` bytes, this menu emptied, and for each of its menu
/// items a new one (null when the allocation fails) with copies of the two strings, the display
/// note, submenu and flags, the result script and the conditions, appended; then the activator
/// part's copy.
pub fn copy(e: &mut Engine, this: u32, other: u32) {
    let source = cast(e, other, TYPE_TERMINAL);
    if source == 0 {
        return;
    }
    let password = e.call(GET_PASSWORD, &args![source]).u32();
    typed_call!(FAMILY, 0x0050_0a20, set_word_a0(e, this, password));
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(
            e,
            Ptr::new(this.wrapping_add(DIFFICULTY)),
            Ptr::new(source.wrapping_add(DIFFICULTY)),
            4
        )
    );
    typed_call!(FAMILY, 0x0050_1050, clear_items(e, this));
    let mut node = menu_items(e, source);
    while node != 0 && !node_empty(e, node) {
        let theirs_at = node_item(node);
        let theirs = e.mem.u32(theirs_at);
        node = node_next(e, node);
        let block = operator_new(e, ITEM_SIZE);
        let mine = if block != 0 {
            typed_call!(FAMILY, 0x0050_0960, item_construct(e, block))
        } else {
            0
        };
        e.call(STRING_COPY, &args![mine, theirs]);
        e.call(
            STRING_COPY,
            &args![
                mine.wrapping_add(RESULT_TEXT),
                theirs.wrapping_add(RESULT_TEXT)
            ],
        );
        let note = e.mem.u32(theirs.wrapping_add(DISPLAY_NOTE));
        e.mem.set_u32(mine.wrapping_add(DISPLAY_NOTE), note);
        let submenu = e.mem.u32(theirs.wrapping_add(SUBMENU));
        e.mem.set_u32(mine.wrapping_add(SUBMENU), submenu);
        let flags = e.mem.u8(theirs.wrapping_add(ITEM_FLAGS));
        e.mem.set_u8(mine.wrapping_add(ITEM_FLAGS), flags);
        e.call(
            RESULT_SCRIPT_COPY,
            &args![
                mine.wrapping_add(RESULT_SCRIPT),
                theirs.wrapping_add(RESULT_SCRIPT)
            ],
        );
        e.call(
            CONDITIONS_COPY,
            &args![
                mine.wrapping_add(CONDITIONS),
                theirs.wrapping_add(CONDITIONS),
                0u32
            ],
        );
        typed_call!(FAMILY, 0x0050_1170, add_item(e, this, mine));
    }
    e.call(ACTIVATOR_COPY, &args![this, source]);
}

// Typed from 00500e60
/// The terminal's compare (`thiscall`, `RET 4`: the other form): true (they differ) when the other
/// is not a terminal, the passwords or the `DNAM` bytes (`memcmp`) differ, the menus' counts
/// differ, an item pair (walked together while both lists have one) differs in its strings, result
/// script, conditions, display note, submenu or flags, or the activator parts differ.
pub fn compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let source = cast(e, other, TYPE_TERMINAL);
    if source == 0 {
        return true;
    }
    let mine = e.call(GET_PASSWORD, &args![this]).u32();
    if mine != e.call(GET_PASSWORD, &args![source]).u32() {
        return true;
    }
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(
            e,
            this.wrapping_add(DIFFICULTY),
            source.wrapping_add(DIFFICULTY),
            4
        )
    ) != 0
    {
        return true;
    }
    let mut my_node = menu_items(e, this);
    let mut their_node = menu_items(e, source);
    let my_count = e.call(LIST_COUNT, &args![my_node]).u32();
    if my_count != e.call(LIST_COUNT, &args![their_node]).u32() {
        return true;
    }
    while their_node != 0 && !node_empty(e, their_node) && my_node != 0 && !node_empty(e, my_node) {
        let theirs_at = node_item(their_node);
        let theirs = e.mem.u32(theirs_at);
        let mine_at = node_item(my_node);
        let mine = e.mem.u32(mine_at);
        if e.call(STRING_DIFFERS, &args![mine, theirs]).u8() != 0 {
            return true;
        }
        let (my_text, their_text) = (
            mine.wrapping_add(RESULT_TEXT),
            theirs.wrapping_add(RESULT_TEXT),
        );
        if e.call(STRING_DIFFERS, &args![my_text, their_text]).u8() != 0 {
            return true;
        }
        let (my_script, their_script) = (
            mine.wrapping_add(RESULT_SCRIPT),
            theirs.wrapping_add(RESULT_SCRIPT),
        );
        if e.call(RESULT_SCRIPTS_DIFFER, &args![my_script, their_script])
            .u8()
            != 0
        {
            return true;
        }
        let (my_conditions, their_conditions) = (
            mine.wrapping_add(CONDITIONS),
            theirs.wrapping_add(CONDITIONS),
        );
        if e.call(CONDITIONS_DIFFER, &args![my_conditions, their_conditions])
            .u8()
            != 0
        {
            return true;
        }
        for field in [DISPLAY_NOTE, SUBMENU] {
            if e.mem.u32(mine.wrapping_add(field)) != e.mem.u32(theirs.wrapping_add(field)) {
                return true;
            }
        }
        if e.mem.u8(mine.wrapping_add(ITEM_FLAGS)) != e.mem.u8(theirs.wrapping_add(ITEM_FLAGS)) {
            return true;
        }
        their_node = node_next(e, their_node);
        my_node = node_next(e, my_node);
    }
    e.call(ACTIVATOR_DIFFERS, &args![this, source]).u8() != 0
}

// Typed from 00501050
/// Empties the menu item list (`thiscall`): while its first node is not empty, its item taken,
/// the node removed and the item deleted when set.
pub fn clear_items(e: &mut Engine, this: u32) {
    let list = this.wrapping_add(MENU_ITEMS);
    while !node_empty(e, list) {
        let item_at = node_item(list);
        let item = e.mem.u32(item_at);
        e.call(LIST_REMOVE_FIRST, &args![list]);
        if item != 0 {
            typed_call!(FAMILY, 0x0050_10c0, item_delete(e, item, 1));
        }
    }
}

// Typed from 005010c0
/// A menu item's scalar deleting destructor (`thiscall`, `RET 4`: flags): its destructor, then the
/// block freed when bit 0 is set. Answers `this`.
pub fn item_delete(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0050_10f0, item_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this))
        );
    }
    this
}

// Typed from 005010f0
/// A menu item's destructor (`thiscall`): its conditions, its result script, then its two strings
/// (the result text first).
pub fn item_destruct(e: &mut Engine, this: u32) {
    typed_call!(
        FAMILY,
        0x0068_08b0,
        conditions::destruct(e, this.wrapping_add(CONDITIONS))
    );
    e.call(SCRIPT_DESTRUCT, &args![this.wrapping_add(RESULT_SCRIPT)]);
    e.call(STRING_DESTRUCT, &args![this.wrapping_add(RESULT_TEXT)]);
    e.call(STRING_DESTRUCT, &args![this]);
}

// Typed from 00501170
/// Appends a menu item when it is set (`thiscall`, `RET 4`: the item, appended through the
/// address of its stack word).
pub fn add_item(e: &mut Engine, this: u32, item: u32) {
    if item == 0 {
        return;
    }
    e.with_stack(4, |e, item_at| {
        e.mem.set_u32(item_at.addr(), item);
        let list = this.wrapping_add(MENU_ITEMS);
        e.call(LIST_ADD_TAIL, &args![list, item_at]);
    });
}

// Typed from 005011a0
/// `BGSTerminal::GetHackDifficultyLockLevel` (Xbox PDB, `thiscall`, `RET 4`: a reference): the raw
/// difficulty; for a terminal with flag bit 0 it goes up by `fHackLevelMult` times a level (the
/// reference's `GetCalcLevel(0)`, else the player's), the product truncated, its low word added;
/// at most 4 (unsigned).
pub fn hack_lock_level(e: &mut Engine, this: u32, reference: u32) -> u32 {
    let raw = typed_call!(FAMILY, 0x0050_1a30, raw_difficulty(e, this, reference));
    let mut level = crt::unsigned(raw);
    if !typed_call!(FAMILY, 0x0050_1250, scales_with_level(e, this)) {
        return level;
    }
    let actor_level = if reference != 0 {
        typed_call!(
            cell_refs::FAMILY,
            0x0056_7e10,
            cell_refs::refr_ownership::calc_level(e, reference, 0)
        )
    } else {
        let player = e.mem.u32(PLAYER);
        u32::from(e.call(PLAYER_LEVEL, &args![player]).u16())
    };
    let multiplier_at = setting_value(HACK_LEVEL_MULT);
    let multiplier = x87_load32(e.mem.u32(multiplier_at));
    let product = x87_mul(multiplier, f64::from(actor_level));
    let whole = x87_fistp64_chop(X87Ext::from(product));
    let raise = crt::low_word(u64::from_ne_bytes(whole.to_ne_bytes()));
    level = raise.wrapping_add(level);
    level.min(MAX_LOCK_LEVEL)
}

// Typed from 00501250
/// Whether flag bit 0 (+0xa5) is set: the hacking difficulty scales with the level (`thiscall`).
pub fn scales_with_level(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(FLAGS)) & 1 != 0
}

// Typed from 00501270
/// `BGSTerminal::GetHackMiniGameValue` (Xbox PDB, `thiscall`, `RET 4`: a reference): twice the
/// hacking lock level, plus bit 0 of the terminal's form id, plus 4; at most 12 (signed).
pub fn hack_mini_game_value(e: &mut Engine, this: u32, reference: u32) -> i32 {
    let level = typed_call!(FAMILY, 0x0050_11a0, hack_lock_level(e, this, reference));
    let doubled = level << 1;
    let id = form_id(e, this);
    let value = crt::signed((id & 1).wrapping_add(doubled).wrapping_add(4));
    value.min(MAX_MINI_GAME_VALUE)
}

// Typed from 005012c0
/// `BGSTerminal::IsTerminalRefInUse` (Xbox PDB, cdecl: a reference): true for a reference whose
/// object is furniture without a free marker.
pub fn is_ref_in_use(e: &mut Engine, reference: u32) -> bool {
    if reference == 0 {
        return false;
    }
    let object = e.call(FURNITURE_OBJECT, &args![reference]).u32();
    if object == 0 || e.call(IS_FURNITURE, &args![object]).u8() == 0 {
        return false;
    }
    e.call(HAS_FREE_MARKER, &args![object, 1u32]).u8() == 0
}

/// The skill message: a stack string formatted from the setting at `011c8394` with the name of
/// actor value 0x28 and the minimum skill to hack (stored as a float, through `004bd510` with 1.0,
/// truncated), shown with `icon`; `Activate` plays the pop-up sound before the string is
/// destroyed.
fn show_skill_message(e: &mut Engine, terminal: u32, reference: u32, icon: u32, sound: bool) {
    e.with_stack(8, |e, text| {
        let text = text.addr();
        e.call(STRING_CONSTRUCT, &args![text]);
        let one = x87_store32(1.0);
        let minimum = typed_call!(
            FAMILY,
            0x0050_17a0,
            min_skill_to_hack(e, terminal, reference)
        );
        let minimum = x87_store32(minimum);
        let rounded = e.call(SKILL_ROUND, &args![minimum, one]).f64();
        let skill = truncate(e, rounded);
        let name = e.call(ACTOR_VALUE_NAME, &args![ACTOR_VALUE_SCIENCE]).u32();
        let format = e.call(SETTING_TEXT, &args![SKILL_MESSAGE_SETTING]).u32();
        e.call(STRING_FORMAT, &args![text, format, name, skill]);
        let value = x87_quiet_bits(e.mem.u32(MESSAGE_FLOAT));
        let shown = chars(e, text);
        e.call(SHOW_MESSAGE, &args![shown, 0u32, icon, 0u32, value, 0u32]);
        if sound {
            play_popup_sound(e);
        }
        e.call(STRING_DESTRUCT, &args![text]);
    });
}

/// `Activate`'s pop-up sound: a handle for `"UIPopUpMessageGeneral"` from the audio, played,
/// released (`00483710`).
fn play_popup_sound(e: &mut Engine) {
    e.with_stack(0xc, |e, handle| {
        let handle = handle.addr();
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        );
        let got = e
            .call(
                SOUND_HANDLE_BY_NAME,
                &args![audio, handle, POPUP_SOUND, POPUP_SOUND_FLAGS],
            )
            .u32();
        e.call(SOUND_PLAY, &args![got, 0u32]);
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, handle)
        );
    });
}

/// The reference's owner (`TESObjectREFR::GetOwner`).
fn owner_of(e: &mut Engine, reference: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0056_7790,
        cell_refs::refr_ownership::owner(e, reference)
    )
}

// Typed from 00501310
/// `BGSTerminal::Activate` (Xbox PDB, `thiscall`, `RET 0x14`: reference, activator and three words
/// it never reads): false while the Pip-Boy is opening. An open reference goes to the open/close
/// form's slot 0. The player with a terminal access of 4 gets the skill message (angry icon, the
/// pop-up sound); the player at a terminal in use gets the in-use message, and false. Otherwise an
/// owned reference whose owner the activator is not, on a terminal without flag bit 1, rewards
/// the player's karma (the karma setting, truncated) when the owner is a faction whose flag 2 is
/// clear, or another owner whose karma's alignment is neither evil nor very evil; then
/// `BGSOpenCloseForm::HandleActivate`. True.
pub fn activate(
    e: &mut Engine,
    this: u32,
    reference: u32,
    activator: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> bool {
    if typed_call!(
        interface::FAMILY,
        0x0070_9bc0,
        interface::interface_cpp_p3::interface_is_pipboy_opening(e)
    ) {
        return false;
    }
    if e.call(GET_OPEN_STATE, &args![reference]).u32() == OPEN {
        e.vcall(
            this.wrapping_add(OPEN_CLOSE),
            0,
            &args![reference, activator],
        );
        return true;
    }
    if activator == e.mem.u32(PLAYER) {
        let player = e.mem.u32(PLAYER);
        if e.call(GET_TERMINAL_ACCESS, &args![player, reference]).u32() == ACCESS_SKILL_TOO_LOW {
            show_skill_message(e, this, reference, ICON_ANGRY, true);
            return true;
        }
    }
    if activator == e.mem.u32(PLAYER)
        && typed_call!(FAMILY, 0x0050_12c0, is_ref_in_use(e, reference))
    {
        let value = x87_quiet_bits(e.mem.u32(MESSAGE_FLOAT));
        let text = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, IN_USE_TEXT)
        );
        e.call(SHOW_MESSAGE, &args![text, 0u32, 0u32, 0u32, value, 0u32]);
        return false;
    }
    if owner_of(e, reference) != 0
        && e.call(IS_AN_OWNER, &args![reference, activator, 1u32]).u8() == 0
        && !typed_call!(FAMILY, 0x0050_15d0, starts_unlocked(e, this))
    {
        let mut reward = false;
        let owner = owner_of(e, reference);
        if u32::from(e.mem.u8(owner.wrapping_add(FORM_TYPE))) == FORM_TYPE_FACTION {
            if !typed_call!(
                FAMILY,
                0x0047_d7c0,
                actor_base_data::faction_flag_2(e, owner)
            ) {
                reward = true;
            }
        } else if owner != 0 {
            let values = owner.wrapping_add(OWNER_ACTOR_VALUES);
            let karma = e
                .vcall(values, SLOT_ACTOR_VALUE, &args![ACTOR_VALUE_KARMA])
                .f64();
            let karma = f32::from_bits(x87_store32(karma));
            let alignment = typed_call!(
                FAMILY,
                0x0047_e040,
                actor_base_data::alignment_for_karma(e, karma)
            );
            if alignment != ALIGNMENT_EVIL && alignment != ALIGNMENT_VERY_EVIL {
                reward = true;
            }
        }
        if reward {
            let value_at = setting_value(KARMA_SETTING);
            let value = x87_load32(e.mem.u32(value_at));
            let amount = truncate(e, value);
            let player = e.mem.u32(PLAYER);
            e.call(REWARD_KARMA, &args![player, amount]);
        }
    }
    e.call(HANDLE_ACTIVATE, &args![reference, activator, 0u32]);
    true
}

// Typed from 005015d0
/// Whether flag bit 1 (+0xa5) is set: the terminal starts unlocked (`thiscall`).
pub fn starts_unlocked(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(this.wrapping_add(FLAGS)) & 2 != 0
}

// Typed from 005015f0
/// `BGSTerminal::HandleOpenFinish` (Xbox PDB, `thiscall` on the terminal's open/close form at
/// +0x70, `RET 8`: reference, activator): for a reference the player opened, by the player's
/// terminal access: 0 or 1 queue the computers menu, 2 or 3 the hacking menu, 4 shows the skill
/// message (sad icon); then `BGSOpenCloseForm::HandleActivate`.
pub fn handle_open_finish(e: &mut Engine, this: u32, reference: u32, activator: u32) {
    if reference == 0 || activator != e.mem.u32(PLAYER) {
        return;
    }
    let player = e.mem.u32(PLAYER);
    let access = e.call(GET_TERMINAL_ACCESS, &args![player, reference]).u32();
    let menu = match access {
        0 | 1 => Some(MENU_COMPUTERS),
        2 | 3 => Some(MENU_HACKING),
        _ => None,
    };
    if let Some(menu) = menu {
        typed_call!(
            interface::FAMILY,
            0x0070_9470,
            interface::interface_cpp_p2::interface_queue_menu_create(e, menu, reference, 0, 0, 1);
            words menu, reference, 0u32, 0u32, 1u32, 0u32
        );
    } else if access == ACCESS_SKILL_TOO_LOW {
        let terminal = this.wrapping_sub(OPEN_CLOSE);
        show_skill_message(e, terminal, reference, ICON_SAD, false);
    }
    e.call(HANDLE_ACTIVATE, &args![reference, activator, 0u32]);
}

// Typed from 00501760
/// `BGSTerminal::IsHackEligible` (Xbox PDB, `thiscall`, `RET 8`: a reference, a skill): whether
/// the skill is at least the minimum to hack (`FCOMPP`, so a NaN is not eligible).
pub fn is_hack_eligible(e: &mut Engine, this: u32, reference: u32, skill: f32) -> bool {
    let minimum = typed_call!(FAMILY, 0x0050_17a0, min_skill_to_hack(e, this, reference));
    x87_load32(skill.to_bits()) >= minimum
}

// Typed from 005017a0
/// `BGSTerminal::GetMinSkillRequiredToHack` (Xbox PDB, `thiscall`, `RET 4`: a reference): by the
/// hacking lock level 0 to 4, the value of `fHackingMinSkillVeryEasy` to `VeryHard`; past them the
/// float at `01016970`. Answered in `ST0`.
pub fn min_skill_to_hack(e: &mut Engine, this: u32, reference: u32) -> f64 {
    let level = typed_call!(FAMILY, 0x0050_11a0, hack_lock_level(e, this, reference));
    match HACKING_MIN_SKILL.get(level as usize) {
        Some(&setting) => {
            let value_at = setting_value(setting);
            x87_load32(e.mem.u32(value_at))
        }
        None => x87_load32(e.mem.u32(UNHACKABLE_MIN_SKILL)),
    }
}

// Typed from 00501830
/// `TERMINAL_MENU_ITEM::RunResultScript` (Xbox PDB, `thiscall`, `RET 4`: a reference): the byte at
/// +0x10 of the result script's header cleared, then the script run on the reference with its
/// script locals.
pub fn run_result_script(e: &mut Engine, this: u32, reference: u32) {
    let script = this.wrapping_add(RESULT_SCRIPT);
    let header = header_of(e, script);
    e.mem.set_u8(header.wrapping_add(HEADER_BYTE), 0);
    let list = extra_list(reference);
    let locals = typed_call!(
        extra_data::FAMILY,
        0x0041_8830,
        extra_data::access::script_locals(e, list)
    );
    e.call(SCRIPT_RUN, &args![script, reference, locals, 0u32, 1u32]);
}

// Typed from 00501870
/// `BGSTerminal::IsHacked` (Xbox PDB, cdecl: a reference): the hacked bit of its terminal state;
/// false without a reference.
pub fn is_hacked(e: &mut Engine, reference: u32) -> bool {
    reference != 0 && terminal_state(e, reference) & HACKED != 0
}

// Typed from 005018b0
/// `BGSTerminal::SetHacked` (Xbox PDB, cdecl: a reference, a byte): the hacked bit of its terminal
/// state set or cleared, then the reference marked changed.
pub fn set_hacked(e: &mut Engine, reference: u32, hacked: u32) {
    if reference == 0 {
        return;
    }
    let state = terminal_state(e, reference);
    let state = if crt::low_byte(hacked) != 0 {
        state | HACKED
    } else {
        state & !HACKED
    };
    set_terminal_state(e, reference, state);
}

// Typed from 00501930
/// `BGSTerminal::LockOut` (Xbox PDB, cdecl: a reference, a byte): its terminal state one up (a
/// byte) or 0, then the reference marked changed.
pub fn lock_out(e: &mut Engine, reference: u32, lock: u32) {
    if reference == 0 {
        return;
    }
    let state = terminal_state(e, reference);
    let state = if crt::low_byte(lock) != 0 {
        state.wrapping_add(1)
    } else {
        0
    };
    set_terminal_state(e, reference, state);
}

// Typed from 00501990
/// `BGSTerminal::IsLockedOut` (Xbox PDB, cdecl: a reference): false without one; by its terminal
/// state's lockout count: 0 false, 1 whether the hacking entry point (the player, a float from
/// 0.0) gives the `double` at `01012060` (not for a NaN), more true.
pub fn is_locked_out(e: &mut Engine, reference: u32) -> bool {
    if reference == 0 {
        return false;
    }
    match terminal_state(e, reference) & LOCKOUT_COUNT {
        0 => false,
        1 => e.with_stack(4, |e, value_at| {
            let value_at = value_at.addr();
            e.mem.set_u32(value_at, x87_store32(0.0));
            let player = e.mem.u32(PLAYER);
            e.call(
                HANDLE_ENTRY_POINT,
                &args![ENTRY_POINT_HACKING, player, value_at],
            );
            x87_load32(e.mem.u32(value_at)) == e.mem.f64(LOCKOUT_COMPARE)
        }),
        _ => true,
    }
}

// Typed from 00501a10
/// Removes the terminal state from a reference's extra data (cdecl: a reference, none for null).
pub fn remove_terminal_state(e: &mut Engine, reference: u32) {
    if reference != 0 {
        let list = extra_list(reference);
        typed_call!(
            cell_refs::FAMILY,
            0x0041_0140,
            cell_refs::extra_list::remove_extra_of_type(e, list, KIND_TERMINAL_STATE)
        );
    }
}

// Typed from 00501a30
/// `BGSTerminal::GetRawDifficulty` (Xbox PDB, `thiscall`, `RET 4`: a reference): the reference's
/// lock level (-1 without one); when negative the terminal's difficulty (+0xa4); sign-extended.
pub fn raw_difficulty(e: &mut Engine, this: u32, reference: u32) -> i32 {
    let mut level = LOCK_NONE;
    if reference != 0 {
        level = lock_level(e, reference);
    }
    if level < 0 {
        level = e.mem.u8(this.wrapping_add(DIFFICULTY)) as i8;
    }
    i32::from(level)
}

// Typed from 00501a80
/// Sets a reference's lock level (`thiscall`, `RET 8`: a reference, a level): none (-1) when the
/// whole level word is the terminal's difficulty and the terminal has no flag bit 1, else the
/// level's low byte.
pub fn set_lock_level(e: &mut Engine, this: u32, reference: u32, level: u32) {
    if reference == 0 {
        return;
    }
    let difficulty = u32::from(e.mem.u8(this.wrapping_add(DIFFICULTY)));
    let value =
        if level == difficulty && !typed_call!(FAMILY, 0x0050_15d0, starts_unlocked(e, this)) {
            NO_LOCK_OVERRIDE
        } else {
            u32::from(crt::low_byte(level))
        };
    let list = extra_list(reference);
    typed_call!(
        extra_data::FAMILY,
        0x0041_bf80,
        extra_data::cell_data::set_lock_override(e, list, crt::low_byte(value));
        words list, value
    );
}

// Typed from 00501ae0
/// `BGSTerminal::IsUnlocked` (Xbox PDB, `thiscall`, `RET 4`: a reference): flag bit 1, unless the
/// reference's lock level says otherwise: -2 unlocked, -1 keeps the flag, any other locked.
pub fn is_unlocked(e: &mut Engine, this: u32, reference: u32) -> bool {
    let mut unlocked = typed_call!(FAMILY, 0x0050_15d0, starts_unlocked(e, this));
    if reference != 0 {
        let level = lock_level(e, reference);
        if level == LOCK_UNLOCKED {
            unlocked = true;
        } else if level != LOCK_NONE {
            unlocked = false;
        }
    }
    unlocked
}
