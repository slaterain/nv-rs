//! The dialogue topic menu (the translation is engine-fallout-interface's
//! `units/fallout_dialogue/menutopic.rs`, which these functions replace at the same addresses):
//! `MenuTopicManager`, which keeps the list of topic lists shown in the dialogue menu and the
//! current topic of it, and its `MenuTopic` entries, plus the older save format's writer and
//! reader of both.
//!
//! Native as the rest of the family is: the manager singleton, the `MenuTopic` /
//! `MenuTopicManager` fields and the plain getters of the save code are read and written in
//! place, the family's own functions are called with `typed_call!`, and every other call the
//! exe makes stays a call by address, in the exe's order.

use engine_core::prelude::*;
use engine_core::typed_call;

layout! {
    /// `MenuTopic` (Xbox PDB), 0x2c bytes (the PC code allocates 0x2c); the fields this
    /// unit reads.
    pub struct MenuTopic: 0x2c {
        /// `pQuest` (Xbox PDB): `TESQuest*`.
        0x14 pQuest: u32,
        /// `pInfo` (Xbox PDB): `TESTopicInfo*`.
        0x18 pInfo: u32,
        /// `pCurrentResponse` (Xbox PDB): `BSSimpleList<DialogueResponse *>*`.
        0x20 pCurrentResponse: u32,
        /// `bGeneralTopic` (Xbox PDB).
        0x24 bGeneralTopic: u8,
    }

    /// `MenuTopicManager` (Xbox PDB), 0x18 bytes (the PC code allocates 0x18).
    pub struct MenuTopicManager: 0x18 {
        /// `pCurrentTopic` (Xbox PDB): `BSSimpleList<MenuTopic *>*`.
        0x00 pCurrentTopic: u32,
        /// `listTopicLists` (Xbox PDB): `BSSimpleList<BSSimpleList<MenuTopic *> *>`, inline.
        0x04 listTopicLists: u32,
        /// `pSpeaker` (Xbox PDB): `TESObjectREFR*`.
        0x0C pSpeaker: u32,
        /// `bSpeechChallengeLoss` (Xbox PDB).
        0x10 bSpeechChallengeLoss: u8,
        /// `iLastDialogXP` (Xbox PDB).
        0x14 iLastDialogXP: i32,
    }
}

/// List helpers: the removal of the first item, the add (given the address of the item) and the
/// add at the head. The item of a node (`006815c0`), the next node (`00726070`), whether a list
/// is empty (`008256d0`) and the membership test (`005f65d0`) are done in place, as this family
/// does them.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const LIST_ADD: u32 = 0x0090_5820;
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
/// The list destructor `0046ffb0`, the topic list's item destructor `00470470` and scalar
/// deleting destructor `004702f0`.
const LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const TOPIC_LIST_CLEAR: u32 = 0x0047_0470;
const TOPIC_LIST_DELETE: u32 = 0x0047_02f0;
/// `0083fd60`: sorts a topic list.
const TOPIC_LIST_SORT: u32 = 0x0083_fd60;
/// The allocator `00401000` and the free `00401030`.
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
/// The `MenuTopic` destructor body `0083dec0` and constructor `0083db00`.
const MENU_TOPIC_DESTRUCTOR: u32 = 0x0083_dec0;
const MENU_TOPIC_CONSTRUCTOR: u32 = 0x0083_db00;
/// `0083e0c0`: a byte of the topic, read as whether to keep it.
const MENU_TOPIC_KEEP: u32 = 0x0083_e0c0;
/// `0083de60`: a byte of a topic (`TESTopic`), compared with the fill flag.
const TOPIC_TEST: u32 = 0x0083_de60;
/// `TESTopicInfo::AddTopicList` (`0061f150`) and `TESTopicInfo::RunResult` (`0061f170`).
const ADD_TOPIC_LIST: u32 = 0x0061_f150;
const RUN_RESULT: u32 = 0x0061_f170;
/// `00619df0` and `00619b20`: bytes of a topic or an info.
const TOPIC_ANSWERS: u32 = 0x0061_9df0;
const INFO_ANSWERS: u32 = 0x0061_9b20;
/// `TESTopic::GetTopic` (`0061a2d0`).
const GET_TOPIC: u32 = 0x0061_a2d0;
/// `TESTopic::GetMatchingInfo_ov2` (`0061a760`) and `0061a790` (the topic's matching info).
const GET_MATCHING_INFO: u32 = 0x0061_a760;
const FIND_MATCHING_INFO: u32 = 0x0061_a790;
/// `00619d00` (the info's quest).
const INFO_QUEST: u32 = 0x0061_9d00;
/// `00965250` and the `float` it is given (`0107dd24`).
const SET_FLOAT_VALUE: u32 = 0x0096_5250;
const GREETING_FLOAT: u32 = 0x0107_dd24;
/// `0055d520`: the reference's name, for the message.
const REFERENCE_NAME: u32 = 0x0055_d520;
/// `005b5e40`: reports a message; the format at `0107dce4`.
const REPORT_MESSAGE: u32 = 0x005b_5e40;
const NO_GREETING_FORMAT: u32 = 0x0107_dce4;
/// `0062f2f0`: a byte of a menu topic.
const MENU_TOPIC_FLAG: u32 = 0x0062_f2f0;
/// `009e32d0` then `00413f40`: the info's topic list.
const INFO_OBJECT: u32 = 0x009e_32d0;
const OBJECT_LIST: u32 = 0x0041_3f40;
/// `00464e30` on the player: the player's topic list.
const PLAYER_TOPIC_LIST: u32 = 0x0046_4e30;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `__RTDynamicCast` (`00ec43fb`) from `011841cc` to `011846d4`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const CAST_SOURCE_TYPE: u32 = 0x0118_41cc;
const CAST_TARGET_TYPE: u32 = 0x0118_46d4;
/// `0087f510`: a byte of the cast speaker.
const SPEAKER_CAST_FLAG: u32 = 0x0087_f510;
/// The setting `011d0dc8` (its value's address through `0043d4d0`, done in place): the limit
/// the player's kind value is compared with.
const DIALOGUE_SETTING: u32 = 0x011d_0dc8;
/// `005d43c0`: the speaker's extra data list; `0042df90` and `0042dee0` on it.
const EXTRA_LIST: u32 = 0x005d_43c0;
const GENERAL_TOPIC: u32 = 0x0042_df90;
const SET_INFO_GENERAL_TOPIC: u32 = 0x0042_dee0;
/// The `MenuTopicManager` singleton (`011ddde4`).
const MANAGER_SINGLETON: u32 = 0x011d_dde4;
/// `00526ae0`: a `float` in ST0 (the menu topic's sort value).
const SORT_VALUE: u32 = 0x0052_6ae0;

/// The speech challenge's functions and slots: whether an info is a challenge, the speaker's
/// slots `0x100` (actor), `0x344` (a value), `0xfc` (a flag) and `0x460` (a set), and the
/// challenge's own helpers.
const INFO_IS_CHALLENGE: u32 = 0x0076_27c0;
const SPEAKER_IS_ACTOR_SLOT: u32 = 0x100;
const SPEAKER_VALUE_SLOT: u32 = 0x344;
const SPEAKER_FLAG_SLOT: u32 = 0xfc;
const SPEAKER_SET_SLOT: u32 = 0x460;
/// The setting `011d0a24` (its value's address through `00403e20`, done in place).
const CHALLENGE_DIFFICULTY_SETTING: u32 = 0x011d_0a24;
/// `0061f2b0` (the challenge's word), `0066ef50` (the player's clamped actor value),
/// `00648ea0` (the success chance) and `00648f60` (the chance's value).
const INFO_CHALLENGE: u32 = 0x0061_f2b0;
const CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef50;
const CHALLENGE_CHANCE: u32 = 0x0064_8ea0;
const CHALLENGE_VALUE: u32 = 0x0064_8f60;
/// `00487f50`: a random number.
const RANDOM_NUMBER: u32 = 0x0048_7f50;
/// `008041a0` (an info's level) and `006705b0` (the experience points).
const INFO_LEVEL: u32 = 0x0080_41a0;
const EXPERIENCE_POINTS: u32 = 0x0067_05b0;
/// `004d5c60`: increments a misc stat.
const MISC_STAT_INCREMENT: u32 = 0x004d_5c60;
/// The no-failure-info message (`0107dd28`), `0061f220`, `0061aef0` and `00935920`.
const NO_FAILURE_INFO_MESSAGE: u32 = 0x0107_dd28;
const INFO_CHALLENGE_DONE: u32 = 0x0061_f220;
const INFO_REMOVE_FLAG: u32 = 0x0061_aef0;
const SPEAKER_SET_INFO: u32 = 0x0093_5920;
/// `00905330`: removes an item from a list.
const LIST_REMOVE_ITEM: u32 = 0x0090_5330;

/// The save/load singleton holder (`011de45c`) and its helpers. The current position
/// (`00825c00`), the loading form (`004fd3c0`), the version byte (`008df040`) and the memset
/// wrapper (`00403d30`) are done in place, as this family does them.
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
const SAVE_WRITE: u32 = 0x0085_79b0;
const SAVE_NUMERIC_ID: u32 = 0x0085_7a10;
const LOAD_READ: u32 = 0x0085_79e0;
const LOAD_NUMERIC_ID: u32 = 0x0085_7aa0;
const USE_SAVE_GAME_BLOCKS: u32 = 0x0086_2110;
const SAVING_FORM: u32 = 0x004f_d3e0;
/// The setting at `011de4e8` (its value's address through `00408d60`, done in place).
const REPORT_SIZE_SETTING: u32 = 0x011d_e4e8;
/// The source file (`0107dd88`) and the messages: the save size, the save, the block size, the
/// block header and the overrun and underrun.
const SOURCE_FILE: u32 = 0x0107_dd88;
const SAVE_SIZE_FORM_MESSAGE: u32 = 0x0101_2cb0;
const SAVE_SIZE_MESSAGE: u32 = 0x0101_2c78;
const SAVE_FORM_MESSAGE: u32 = 0x0101_53a0;
const SAVE_MESSAGE: u32 = 0x0101_536c;
const BLOCK_TOO_LARGE_MESSAGE: u32 = 0x0101_5318;
const HEADER_FORM_MESSAGE: u32 = 0x0101_5718;
const HEADER_MESSAGE: u32 = 0x0101_56a8;
const OVERRUN_FORM_MESSAGE: u32 = 0x0101_5588;
const UNDERRUN_FORM_MESSAGE: u32 = 0x0101_5500;
const OVERRUN_MESSAGE: u32 = 0x0101_54a0;
const UNDERRUN_MESSAGE: u32 = 0x0101_5440;
/// The block tag `"KOLB"` read as a word.
const BLOCK_TAG: u32 = 0x424c_4f4b;
/// `strlen` (`0044a670`), `memset` (`00403d30`) and the string setters `004037f0` and
/// `00438390`.
const STRLEN: u32 = 0x0044_a670;
const STRING_SET_WITH_LENGTH: u32 = 0x0040_37f0;
const STRING_SET: u32 = 0x0043_8390;
/// `004839c0` (a form's cast source) and the type descriptors: the source `01183028` and the
/// targets quest (`01186500`), topic (`01184720`) and info (`01184738`).
const FORM_CAST_SOURCE: u32 = 0x0048_39c0;
const FORM_TYPE: u32 = 0x0118_3028;
const QUEST_TYPE: u32 = 0x0118_6500;
const TOPIC_TYPE: u32 = 0x0118_4720;
const INFO_TYPE: u32 = 0x0118_4738;
/// The save buffer's writers and readers.
const SAVE_STRING: u32 = 0x0086_5e70;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const LOAD_STRING: u32 = 0x0086_49a0;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
/// The security cookie (`011c16bc`) and `__security_check_cookie` (`00ec408c`).
const SECURITY_COOKIE: u32 = 0x011c_16bc;
const SECURITY_CHECK_COOKIE: u32 = 0x00ec_408c;

/// The low 16 bits of a word, as a 16-bit store or add keeps them.
#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: u32) -> u16 {
    value as u16
}

/// The low 8 bits of a word, as a byte store keeps them.
#[allow(clippy::cast_possible_truncation)]
fn low_u8(value: u32) -> u8 {
    value as u8
}

/// The item of a list node (`006815c0`: the node itself).
fn node_item(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The next node (`00726070`: the word at +4).
fn node_next(e: &mut Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// Whether a list is empty (`008256d0`: both its words zero, +4 read first).
fn list_is_empty(e: &mut Engine, list: u32) -> bool {
    e.mem.u32(list.wrapping_add(4)) == 0 && e.mem.u32(list) == 0
}

/// Whether the list at `list` holds a node whose item is the word at `wanted` (`005f65d0`).
fn list_contains(e: &mut Engine, list: u32, wanted: u32) -> bool {
    let mut node = list;
    while node != 0 && e.mem.u32(node) != e.mem.u32(wanted) {
        node = e.mem.u32(node.wrapping_add(4));
    }
    node != 0
}

/// The word at +0 of `at` (`00559450`; null goes through JIP LN's check or reads address 0).
fn word_at_0(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        return leaf::word_at_0_of_null(e);
    }
    e.mem.u32(at)
}

/// The word at +0xc (`0084e3a0`), at +0x18 (`009611e0`) and at +0x28 (`0045cd60`).
fn word_at_c(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0xc))
}

fn word_at_18(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0x18))
}

fn word_at_28(e: &mut Engine, at: u32) -> u32 {
    e.mem.u32(at.wrapping_add(0x28))
}

/// The 8-byte list's constructor (`0096a2d0`): two zero words. Returns the block.
fn topic_list_construct(e: &mut Engine, block: u32) -> u32 {
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block.wrapping_add(4), 0);
    block
}

/// The scratch word a null setting object uses (`01202800`).
const SCRATCH_SETTING: u32 = 0x0120_2800;

/// A setting object's value address (`0043d4d0`): its +4, or the zeroed scratch word.
fn setting_value_address(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        e.mem.set_u32(SCRATCH_SETTING, 0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

/// A float setting's value address (`00403e20`): its +4, or the zeroed scratch float.
fn setting_float_address(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        e.mem.set_f32(SCRATCH_SETTING, 0.0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

/// A setting's byte address (`00408d60`): its +4, or the zeroed scratch byte.
fn setting_byte_address(e: &mut Engine, at: u32) -> u32 {
    if at == 0 {
        e.mem.set_u8(SCRATCH_SETTING, 0);
        SCRATCH_SETTING
    } else {
        at.wrapping_add(4)
    }
}

/// The save position (`00825c00`: the timer's word at +0x14), the form being loaded
/// (`004fd3c0`: +0x84) and the save version byte (`008df040`: +0x80).
fn save_position(e: &mut Engine, saver: u32) -> u32 {
    e.mem.u32(saver.wrapping_add(0x14))
}

fn loading_form(e: &mut Engine, loader: u32) -> u32 {
    e.mem.u32(loader.wrapping_add(0x84))
}

fn save_version(e: &mut Engine, loader: u32) -> u8 {
    e.mem.u8(loader.wrapping_add(0x80))
}

/// `memset(at, 0, count)` (`00403d30` forwards to the runtime's `_memset`).
fn zero_bytes(e: &mut Engine, at: u32, count: u32) {
    let mut i = 0;
    while i < count {
        e.mem.set_u8(at.wrapping_add(i), 0);
        i += 1;
    }
}

/// Whether the current topic node is set and holds a topic.
fn current_holds_topic(e: &mut Engine, this: Ptr<MenuTopicManager>) -> bool {
    let current = e.get(this, MenuTopicManager::pCurrentTopic);
    current != 0 && node_item(e, current) != 0
}

/// Adds the menu topic in the word at `slot` to the shown list unless it is there already
/// (`005f65d0`, `00905820`).
fn add_unless_listed(e: &mut Engine, this: Ptr<MenuTopicManager>, slot: u32) {
    let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
    if !list_contains(e, shown, slot) {
        let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
        e.call(LIST_ADD, &args![shown, slot]);
    }
}

/// The save/load singleton.
fn save_load(e: &Engine) -> u32 {
    e.global::<u32>(SAVE_LOAD_GAME)
}

/// `__RTDynamicCast(004839c0(form), 0, 01183028, target, 0)`.
fn cast_form(e: &mut Engine, form: u32, target: u32) -> u32 {
    let object = e.call(FORM_CAST_SOURCE, &args![form]).u32();
    e.call(DYNAMIC_CAST, &args![object, 0u32, FORM_TYPE, target, 0u32])
        .u32()
}

/// Whether the setting at `011de4e8` is set (the byte at the address `00408d60` gives).
fn reporting_sizes(e: &mut Engine) -> bool {
    let value = setting_byte_address(e, REPORT_SIZE_SETTING);
    e.mem.u8(value) != 0
}

/// The size reports of [`fn_0083f280`] and [`fn_0083f3e0`]: with the form being saved
/// (`004fd3e0`), `Error(form_message, size, form id, its name (slot 0x130 of 004839c0(form)),
/// the word at +5, line, file)`; without, `Error(message, size, line, file)`.
fn report_size(e: &mut Engine, size: u32, line: u32, form_message: u32, message: u32) {
    let saver = save_load(e);
    let form = e.call(SAVING_FORM, &args![saver]).u32();
    if form != 0 {
        let id = e.mem.u32(form);
        let object = e.call(FORM_CAST_SOURCE, &args![id]).u32();
        let flags = e.mem.u32(form + 5);
        let name = e.vcall(object, 0x130, &args![]).u32();
        let id = e.mem.u32(form);
        e.call(
            0x0040_fbe0,
            &args![form_message, size, id, name, flags, line, SOURCE_FILE],
        );
    } else {
        e.call(0x0040_fbe0, &args![message, size, line, SOURCE_FILE]);
    }
}

/// The form-load reports of [`menu_topic_load_game`]: with the form being loaded (`004fd3c0`),
/// `005b5e40(form_message, file, line, form id, its name, the byte at +9, the word at +5)`;
/// without, `005b5e40(message, file, line, version)`.
fn report_load(e: &mut Engine, line: u32, form_message: u32, message: u32) {
    let loader = save_load(e);
    let form = loading_form(e, loader);
    if form != 0 {
        let id = e.mem.u32(form);
        let object = e.call(FORM_CAST_SOURCE, &args![id]).u32();
        let flags = e.mem.u32(form + 5);
        let version = u32::from(e.mem.u8(form + 9));
        let name = e.vcall(object, 0x130, &args![]).u32();
        let id = e.mem.u32(form);
        e.call(
            REPORT_MESSAGE,
            &args![form_message, SOURCE_FILE, line, id, name, version, flags],
        );
    } else {
        let loader = save_load(e);
        let version = u32::from(save_version(e, loader));
        e.call(REPORT_MESSAGE, &args![message, SOURCE_FILE, line, version]);
    }
}

// Typed from 00425ff0
/// The `MenuTopic` scalar deleting destructor (the body `0083dec0`; `thiscall`, `RET 4`: the
/// flags): runs the destructor body and frees the topic (`00401030`) when bit 0 of the flags is
/// set. Returns `this`.
pub fn fn_00425ff0(e: &mut Engine, this: Ptr<MenuTopic>, flags: u32) -> Ptr<MenuTopic> {
    e.call(MENU_TOPIC_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0083e170
/// `MenuTopic::GetCurrentResponse`: the response of `pCurrentResponse`, or null when it is not
/// set.
pub fn menu_topic_get_current_response(e: &mut Engine, this: Ptr<MenuTopic>) -> u32 {
    let current = e.get(this, MenuTopic::pCurrentResponse);
    if current == 0 {
        return 0;
    }
    node_item(e, current)
}

// Typed from 0083e1a0
/// The `MenuTopicManager` constructor: constructs the topic lists and clears the current topic
/// and the speaker. Returns `this`.
pub fn menu_topic_manager_constructor(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
) -> Ptr<MenuTopicManager> {
    topic_list_construct(e, this.addr() + 4);
    e.set(this, MenuTopicManager::pCurrentTopic, 0);
    e.set(this, MenuTopicManager::pSpeaker, 0);
    this
}

// Typed from 0083e1d0
/// The `MenuTopicManager` destructor: clears the data ([`menu_topic_manager_clear_data`]) and
/// destroys the topic lists (`0046ffb0`).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn menu_topic_manager_destructor(e: &mut Engine, this: Ptr<MenuTopicManager>) {
    typed_call!(
        super::FAMILY,
        0x0083_e230,
        menu_topic_manager_clear_data(e, this)
    );
    e.call(LIST_DESTRUCTOR, &args![this.addr() + 4]);
}

// Typed from 0083e230
/// `MenuTopicManager::ClearData`: clears the speaker, then while there are topic lists takes
/// the first off (`0063f7b0`), clears it ([`menu_topic_manager_clear_topic_list`] with whether
/// that was the last), destroys its items (`00470470`) and deletes it (`004702f0` with 1, when
/// not null).
pub fn menu_topic_manager_clear_data(e: &mut Engine, this: Ptr<MenuTopicManager>) {
    let lists = this.addr() + 4;
    e.set(this, MenuTopicManager::pSpeaker, 0);
    while !list_is_empty(e, lists) {
        let list = node_item(e, lists);
        e.call(LIST_REMOVE_HEAD, &args![lists]);
        let last = u8::from(list_is_empty(e, lists));
        typed_call!(
            super::FAMILY,
            0x0083_e2d0,
            menu_topic_manager_clear_topic_list(e, this, list, last)
        );
        e.call(TOPIC_LIST_CLEAR, &args![list]);
        if list != 0 {
            e.call(TOPIC_LIST_DELETE, &args![list, 1u32]);
        }
    }
}

// Typed from 0083e2d0
/// `MenuTopicManager::ClearTopicList` (`RET 8`: a topic list and a byte): clears the current
/// topic; unless the byte is set it starts at the list's second node; then while the node is
/// not an empty list it deletes the node's topic unless it is a general topic
/// (`bGeneralTopic`; [`fn_00425ff0`] with 1, when not null) and removes it (`0063f7b0`).
pub fn menu_topic_manager_clear_topic_list(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    list: u32,
    keep_first: u8,
) {
    e.set(this, MenuTopicManager::pCurrentTopic, 0);
    let mut node = list;
    if keep_first == 0 && node != 0 {
        node = node_next(e, node);
    }
    while node != 0 && !list_is_empty(e, node) {
        let topic = node_item(e, node);
        if e.mem.u8(topic + 0x24) == 0 {
            let topic = node_item(e, node);
            if topic != 0 {
                typed_call!(
                    super::FAMILY,
                    0x0042_5ff0,
                    fn_00425ff0(e, Ptr::new(topic), 1)
                );
            }
        }
        e.call(LIST_REMOVE_HEAD, &args![node]);
    }
}

// Typed from 0083e370
/// `MenuTopicManager::FirstTopic` (`RET 4`: a byte): makes the first node of the shown topic
/// list ([`fn_0083f260`]) current, its second when the byte is set, and answers whether it
/// holds a topic.
pub fn menu_topic_manager_first_topic(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    skip_first: u8,
) -> bool {
    let first = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
    e.set(this, MenuTopicManager::pCurrentTopic, first);
    if skip_first != 0 && e.get(this, MenuTopicManager::pCurrentTopic) != 0 {
        let current = e.get(this, MenuTopicManager::pCurrentTopic);
        let next = node_next(e, current);
        e.set(this, MenuTopicManager::pCurrentTopic, next);
    }
    current_holds_topic(e, this)
}

// Typed from 0083e3e0
/// `MenuTopicManager::NextTopic`: moves the current topic to the next node (when set) and
/// answers whether it holds a topic.
pub fn menu_topic_manager_next_topic(e: &mut Engine, this: Ptr<MenuTopicManager>) -> bool {
    let current = e.get(this, MenuTopicManager::pCurrentTopic);
    if current != 0 {
        let next = node_next(e, current);
        e.set(this, MenuTopicManager::pCurrentTopic, next);
    }
    current_holds_topic(e, this)
}

// Typed from 0083e430
/// Unnamed (`RET 4`: an index): walks from the shown list's second node `index` nodes on
/// (signed count, stopping at the end), makes the node current when there is one, and answers
/// whether it holds a topic (false without a node).
pub fn fn_0083e430(e: &mut Engine, this: Ptr<MenuTopicManager>, index: i32) -> bool {
    let mut count = 0i32;
    let mut node = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
    if node != 0 {
        node = node_next(e, node);
    }
    while node != 0 && count < index {
        node = node_next(e, node);
        count += 1;
    }
    if node != 0 {
        e.set(this, MenuTopicManager::pCurrentTopic, node);
    }
    node != 0 && {
        let current = e.get(this, MenuTopicManager::pCurrentTopic);
        node_item(e, current) != 0
    }
}

// Typed from 0083e4c0
/// `MenuTopicManager::GetCurrentTopic`: the current node's topic, or null without a current
/// node.
pub fn menu_topic_manager_get_current_topic(e: &mut Engine, this: Ptr<MenuTopicManager>) -> u32 {
    let current = e.get(this, MenuTopicManager::pCurrentTopic);
    if current == 0 {
        return 0;
    }
    node_item(e, current)
}

// Typed from 0083e4f0
/// `MenuTopicManager::GetGreeting`: the topic of the shown list's first node.
pub fn menu_topic_manager_get_greeting(e: &mut Engine, this: Ptr<MenuTopicManager>) -> u32 {
    let first = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
    node_item(e, first)
}

// Typed from 0083e510
/// Unnamed (no words): deletes the `MenuTopicManager` singleton at `011ddde4`
/// ([`fn_0083e560`] with 1) and clears it, when it exists.
pub fn fn_0083e510(e: &mut Engine) {
    let manager = e.mem.u32(MANAGER_SINGLETON);
    if manager == 0 {
        return;
    }
    typed_call!(
        super::FAMILY,
        0x0083_e560,
        fn_0083e560(e, Ptr::new(manager), 1)
    );
    e.mem.set_u32(MANAGER_SINGLETON, 0);
}

// Typed from 0083e560
/// The `MenuTopicManager` scalar deleting destructor (`RET 4`: the flags): runs
/// [`menu_topic_manager_destructor`] and frees the manager (`00401030`) when bit 0 of the flags
/// is set. Returns `this`.
pub fn fn_0083e560(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    flags: u32,
) -> Ptr<MenuTopicManager> {
    typed_call!(
        super::FAMILY,
        0x0083_e1d0,
        menu_topic_manager_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 0083e590
/// Unnamed (no words): the `MenuTopicManager` singleton at `011ddde4`, made on first use (0x18
/// bytes, [`menu_topic_manager_constructor`]; null when the allocation fails).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn fn_0083e590(e: &mut Engine) -> u32 {
    if e.mem.u32(MANAGER_SINGLETON) == 0 {
        let block = e.call(ALLOCATE, &args![0x18u32]).u32();
        let manager = if block != 0 {
            typed_call!(
                super::FAMILY,
                0x0083_e1a0,
                menu_topic_manager_constructor(e, Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(MANAGER_SINGLETON, manager);
    }
    e.mem.u32(MANAGER_SINGLETON)
}

// Typed from 0083e620
/// `MenuTopicManager::Initialize` (`RET 8`: the speaker and a topic). Clears the data, puts a
/// new empty topic list (8 bytes, `0096a2d0`; null when the allocation fails) at the head of
/// the topic lists, keeps the speaker and clears `bSpeechChallengeLoss` and `iLastDialogXP`.
/// The topic is the given one or `TESTopic::GetTopic(0, 0)`; its matching info for the speaker
/// and the player (`TESTopic::GetMatchingInfo_ov2`, with an out byte on the stack) makes the
/// greeting topic (a 0x2c-byte `MenuTopic`, `0083db00` with the info's quest, the topic, the
/// info, the speaker and 0), which gets the float at `0107dd24` (`00965250` on its word +4), is
/// asked `0083e0c0` and is added to the shown list. With a greeting its info's topic list is
/// added and its result script run (with 0 and the speaker); without one the format at
/// `0107dce4` is reported with the speaker's name (`005b5e40` with 6). The first topic is then
/// made current ([`menu_topic_manager_first_topic`] with 0), and the answer is whether the
/// greeting's info answers true from `00619df0`.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn menu_topic_manager_initialize(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    speaker: u32,
    topic: u32,
) -> bool {
    typed_call!(
        super::FAMILY,
        0x0083_e230,
        menu_topic_manager_clear_data(e, this)
    );
    e.with_stack(0xc, |e, locals| {
        let list_slot = locals.addr();
        let found = locals.addr() + 4;
        let greeting_slot = locals.addr() + 8;
        let block = e.call(ALLOCATE, &args![8u32]).u32();
        let list = if block != 0 {
            topic_list_construct(e, block)
        } else {
            0
        };
        e.mem.set_u32(list_slot, list);
        e.call(LIST_ADD_HEAD, &args![this.addr() + 4, list_slot]);
        e.set(this, MenuTopicManager::pSpeaker, speaker);
        e.set(this, MenuTopicManager::bSpeechChallengeLoss, 0);
        e.set(this, MenuTopicManager::iLastDialogXP, 0);
        let mut topic = topic;
        if topic == 0 {
            topic = e.call(GET_TOPIC, &args![0u32, 0u32]).u32();
        }
        e.mem.set_u32(greeting_slot, 0);
        if topic != 0 {
            let player = e.mem.u32(PLAYER);
            let speaker = e.get(this, MenuTopicManager::pSpeaker);
            let info = e
                .call(GET_MATCHING_INFO, &args![topic, found, speaker, player])
                .u32();
            if info != 0 {
                let quest = e.call(INFO_QUEST, &args![topic, info]).u32();
                let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
                let greeting = if block != 0 {
                    let speaker = e.get(this, MenuTopicManager::pSpeaker);
                    e.call(
                        MENU_TOPIC_CONSTRUCTOR,
                        &args![block, quest, topic, info, speaker, 0u32],
                    )
                    .u32()
                } else {
                    0
                };
                e.mem.set_u32(greeting_slot, greeting);
                let value = x87_quiet_bits(e.mem.u32(GREETING_FLOAT));
                let object = word_at_28(e, greeting);
                e.call(SET_FLOAT_VALUE, &args![object, value]);
                e.call(MENU_TOPIC_KEEP, &args![greeting]);
                let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
                e.call(LIST_ADD, &args![shown, greeting_slot]);
            }
        }
        let greeting = e.mem.u32(greeting_slot);
        if greeting != 0 {
            let info = word_at_18(e, greeting);
            e.call(ADD_TOPIC_LIST, &args![info]);
            let speaker = e.get(this, MenuTopicManager::pSpeaker);
            let info = word_at_18(e, greeting);
            e.call(RUN_RESULT, &args![info, 0u32, speaker]);
        } else {
            let speaker = e.get(this, MenuTopicManager::pSpeaker);
            let name = e.call(REFERENCE_NAME, &args![speaker]).u32();
            e.call(REPORT_MESSAGE, &args![6u32, NO_GREETING_FORMAT, name]);
        }
        typed_call!(
            super::FAMILY,
            0x0083_e370,
            menu_topic_manager_first_topic(e, this, 0)
        );
        greeting != 0 && {
            let info = word_at_18(e, greeting);
            info != 0 && {
                let info = word_at_18(e, greeting);
                e.call(TOPIC_ANSWERS, &args![info]).u8() != 0
            }
        }
    })
}

// Typed from 0083ebb0
/// `MenuTopicManager::ProcessCurrentTopic`: runs the result script (`TESTopicInfo::RunResult`
/// with 0 and the speaker) of the current topic's info, unless that info has bit 0x40 of its
/// byte +0x25 ([`fn_0083ec10`]).
pub fn menu_topic_manager_process_current_topic(e: &mut Engine, this: Ptr<MenuTopicManager>) {
    let topic = typed_call!(
        super::FAMILY,
        0x0083_e4c0,
        menu_topic_manager_get_current_topic(e, this)
    );
    let mut info = 0;
    if topic != 0 {
        let candidate = word_at_18(e, topic);
        if !typed_call!(
            super::FAMILY,
            0x0083_ec10,
            fn_0083ec10(e, Ptr::new(candidate))
        ) {
            info = word_at_18(e, topic);
        }
    }
    if info != 0 {
        let speaker = e.get(this, MenuTopicManager::pSpeaker);
        e.call(RUN_RESULT, &args![info, 0u32, speaker]);
    }
}

// Typed from 0083ec10
/// Unnamed: whether bit 0x40 of the byte at `this + 0x25` (of a topic info) is set.
pub fn fn_0083ec10(e: &mut Engine, this: Ptr) -> bool {
    (e.mem.i8(this.addr() + 0x25) as i32) & 0x40 != 0
}

// Typed from 0083ec30
/// `MenuTopicManager::LoadNextTopicList`. Adds the current topic's info topic list
/// (`TESTopicInfo::AddTopicList`) when it has an info. After a lost speech challenge
/// (`bSpeechChallengeLoss`) with a current topic whose `0062f2f0` answers false, the topic list
/// is popped ([`menu_topic_manager_pop_topic_list`]) and the flag cleared. Otherwise, for a
/// current topic that is not general: the next topics are its info's list (`009e32d0`,
/// `00413f40`) when `0062f2f0` answers true, else the player's (`00464e30`); with a list the
/// shown list is cleared ([`menu_topic_manager_clear_topic_list`] with 0) and filled
/// ([`menu_topic_manager_fill_topic_list`] with 0, that answer and the topic's word +4), and
/// `bSpeechChallengeLoss` is cleared when set.
pub fn menu_topic_manager_load_next_topic_list(e: &mut Engine, this: Ptr<MenuTopicManager>) {
    let topic = typed_call!(
        super::FAMILY,
        0x0083_e4c0,
        menu_topic_manager_get_current_topic(e, this)
    );
    if topic != 0 && word_at_18(e, topic) != 0 {
        let info = word_at_18(e, topic);
        e.call(ADD_TOPIC_LIST, &args![info]);
    }
    if e.get(this, MenuTopicManager::bSpeechChallengeLoss) != 0
        && topic != 0
        && e.call(MENU_TOPIC_FLAG, &args![topic]).u8() == 0
    {
        typed_call!(
            super::FAMILY,
            0x0083_f1d0,
            menu_topic_manager_pop_topic_list(e, this)
        );
        e.set(this, MenuTopicManager::bSpeechChallengeLoss, 0);
        return;
    }
    if topic == 0 || e.mem.u8(topic + 0x24) != 0 {
        return;
    }
    let from_info = e.call(MENU_TOPIC_FLAG, &args![topic]).u8();
    let list = if from_info != 0 {
        let info = word_at_18(e, topic);
        let object = e.call(INFO_OBJECT, &args![info]).u32();
        e.call(OBJECT_LIST, &args![object]).u32()
    } else {
        let player = e.mem.u32(PLAYER);
        e.call(PLAYER_TOPIC_LIST, &args![player]).u32()
    };
    let word = word_at_28(e, topic);
    if list != 0 {
        let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
        typed_call!(
            super::FAMILY,
            0x0083_e2d0,
            menu_topic_manager_clear_topic_list(e, this, shown, 0)
        );
        typed_call!(
            super::FAMILY,
            0x0083_ed50,
            menu_topic_manager_fill_topic_list(e, this, list, 0, from_info, word)
        );
    }
    if e.get(this, MenuTopicManager::bSpeechChallengeLoss) != 0 {
        e.set(this, MenuTopicManager::bSpeechChallengeLoss, 0);
    }
}

// Typed from 0083ed50
/// `MenuTopicManager::FillTopicList` (`RET 0x10`: a list of topics, a byte, a byte, a word).
/// The speaker is cast (`__RTDynamicCast` from `011841cc` to `011846d4`). For each topic of the
/// list (until an empty node):
///
/// - the topic is taken only when `0083de60` answers what the first byte asks;
/// - its kind ([`fn_0083f0d0`]) is compared with the player's value 9 against the word
///   `0043d4d0` returns for `011d0dc8` (signed): above it kind 1 is skipped, otherwise kind 3;
/// - when the topic answers true from `00619df0` and the cast speaker false from `0087f510`,
///   the speaker's general topic (`0042df90`) is added once (when `0083e0c0` keeps it and it is
///   not listed yet);
/// - its matching info (`0061a790` with an out byte, the speaker, the player, 0, the word, 0)
///   makes a `MenuTopic` (0x2c bytes, `0083db00`) unless the topic answers true from
///   `00619df0` while the general topic was added or the cast speaker answers true; it is added
///   when kept and not listed yet, deleted otherwise. A topic answering true from `00619df0`,
///   added before the general topic, whose info answers false from `00619b20`, becomes the
///   speaker's general topic and the speaker's slot +0x48 gets 0x80000000.
///
/// Unless the second byte is set, the shown list is then sorted (`0083fd60` with the compare
/// function `0083f110`).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn menu_topic_manager_fill_topic_list(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    list: u32,
    wanted: u8,
    keep_order: u8,
    word: u32,
) {
    let mut general_added = false;
    let speaker = e.get(this, MenuTopicManager::pSpeaker);
    let cast = e
        .call(
            DYNAMIC_CAST,
            &args![speaker, 0u32, CAST_SOURCE_TYPE, CAST_TARGET_TYPE, 0u32],
        )
        .u32();
    e.with_stack(0xc, |e, locals| {
        let general_slot = locals.addr();
        let found = locals.addr() + 4;
        let made_slot = locals.addr() + 8;
        let mut node = list;
        while node != 0 && node_item(e, node) != 0 {
            let topic = node_item(e, node);
            node = node_next(e, node);
            if wanted != 0 {
                if e.call(TOPIC_TEST, &args![topic]).u8() == 0 {
                    continue;
                }
            } else if e.call(TOPIC_TEST, &args![topic]).u8() != 0 {
                continue;
            }
            let kind = typed_call!(super::FAMILY, 0x0083_f0d0, fn_0083f0d0(e, Ptr::new(topic)));
            let player = e.mem.u32(PLAYER);
            let value = e.vcall(player.wrapping_add(0xa4), 8, &args![9u32]).i32();
            let limit = setting_value_address(e, DIALOGUE_SETTING);
            if value > e.mem.i32(limit) {
                if kind == 1 {
                    continue;
                }
            } else if kind == 3 {
                continue;
            }
            if e.call(TOPIC_ANSWERS, &args![topic]).u8() != 0
                && e.call(SPEAKER_CAST_FLAG, &args![cast]).u8() == 0
            {
                e.mem.set_u32(general_slot, 0);
                let speaker = e.get(this, MenuTopicManager::pSpeaker);
                let extra = e.call(EXTRA_LIST, &args![speaker]).u32();
                let general = e.call(GENERAL_TOPIC, &args![extra, speaker]).u32();
                e.mem.set_u32(general_slot, general);
                if general != 0 && !general_added {
                    if e.call(MENU_TOPIC_KEEP, &args![general]).u8() != 0 && !general_added {
                        add_unless_listed(e, this, general_slot);
                    }
                    general_added = true;
                }
            }
            e.mem.set_u8(found, 0);
            let speaker = e.get(this, MenuTopicManager::pSpeaker);
            let player = e.mem.u32(PLAYER);
            let info = e
                .call(
                    FIND_MATCHING_INFO,
                    &args![topic, found, speaker, player, 0u32, word, 0u32],
                )
                .u32();
            if info == 0 {
                continue;
            }
            let quest = e.call(INFO_QUEST, &args![topic, info]).u32();
            let mut make_general = false;
            let mut make = true;
            if e.call(TOPIC_ANSWERS, &args![topic]).u8() != 0 {
                if !general_added && e.call(SPEAKER_CAST_FLAG, &args![cast]).u8() == 0 {
                    make_general = true;
                } else {
                    make = false;
                }
            }
            e.mem.set_u32(made_slot, 0);
            if make {
                let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
                let made = if block != 0 {
                    let flag = u32::from(e.mem.u8(found));
                    let speaker = e.get(this, MenuTopicManager::pSpeaker);
                    e.call(
                        MENU_TOPIC_CONSTRUCTOR,
                        &args![block, quest, topic, info, speaker, flag],
                    )
                    .u32()
                } else {
                    0
                };
                e.mem.set_u32(made_slot, made);
            }
            let added = make && {
                let made = e.mem.u32(made_slot);
                e.call(MENU_TOPIC_KEEP, &args![made]).u8() != 0 && {
                    let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
                    !list_contains(e, shown, made_slot)
                }
            };
            if added {
                let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
                e.call(LIST_ADD, &args![shown, made_slot]);
            } else if e.mem.u32(made_slot) != 0 {
                let made = e.mem.u32(made_slot);
                typed_call!(
                    super::FAMILY,
                    0x0042_5ff0,
                    fn_00425ff0(e, Ptr::new(made), 1)
                );
                e.mem.set_u32(made_slot, 0);
            }
            let made = e.mem.u32(made_slot);
            if make_general && made != 0 {
                let info = word_at_18(e, made);
                if e.call(INFO_ANSWERS, &args![info]).u8() == 0 {
                    let speaker = e.get(this, MenuTopicManager::pSpeaker);
                    let extra = e.call(EXTRA_LIST, &args![speaker]).u32();
                    e.call(SET_INFO_GENERAL_TOPIC, &args![extra, made]);
                    let speaker = e.get(this, MenuTopicManager::pSpeaker);
                    e.vcall(speaker, 0x48, &args![0x8000_0000u32]);
                }
            }
        }
    });
    if keep_order == 0 {
        let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
        e.call(TOPIC_LIST_SORT, &args![shown, 0x0083_f110u32]);
    }
}

// Typed from 0083f0d0
/// Unnamed: a topic's kind from its byte +0x25: 1 when bit 0x10 is set, else 3 when bit 0x20
/// is set, else 2.
pub fn fn_0083f0d0(e: &mut Engine, this: Ptr) -> u32 {
    let flags = e.mem.i8(this.addr() + 0x25) as i32;
    if flags & 0x10 != 0 {
        1
    } else {
        u32::from(flags & 0x20 != 0) + 2
    }
}

// Typed from 0083f110
/// Unnamed: the compare function [`menu_topic_manager_fill_topic_list`] sorts with (`cdecl`,
/// two menu topics). Each topic's value is `00526ae0` (in ST0) of its word +4 (`0045cd60`),
/// the first kept as a `double`: -1 when the second's is below the first's, 1 when above, 0 when
/// equal or unordered (each comparison fetches both values again).
pub fn fn_0083f110(e: &mut Engine, first: u32, second: u32) -> i32 {
    let value = |e: &mut Engine, topic: u32| {
        let object = word_at_28(e, topic);
        e.call(SORT_VALUE, &args![object]).f64()
    };
    let a = value(e, first);
    let b = value(e, second);
    // FCOMP double; TEST AH,5; JP: -1 only when b < a.
    if b < a {
        return -1;
    }
    let a = value(e, first);
    let b = value(e, second);
    // TEST AH,0x41; JNZ: 1 only when b > a.
    i32::from(b > a)
}

// Typed from 0083f1a0
/// Unnamed (`RET 4`: a topic list): adds a non-null list at the head of the topic lists
/// (`005ae3d0` with the address of the stack word holding it).
pub fn fn_0083f1a0(e: &mut Engine, this: Ptr<MenuTopicManager>, list: u32) {
    if list == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), list);
        e.call(LIST_ADD_HEAD, &args![this.addr() + 4, slot]);
    });
}

// Typed from 0083f260
/// The shown topic list: the item of the topic lists' first node (`006815c0` on `this + 4`).
pub fn fn_0083f260(e: &mut Engine, this: Ptr<MenuTopicManager>) -> u32 {
    node_item(e, this.addr() + 4)
}

// Typed from 0083e850
/// `MenuTopicManager::DoSpeechChallengeCheck` (`RET 4`: a menu topic). For a topic whose info
/// (`009611e0`) is a speech challenge (`007627c0`): the difficulty is the speaker's slot
/// `0x344` (with the player and 0, an integer made a `float`) for an actor (slot `0x100`), else
/// the setting `011d0a24`'s `float`; the chance is `00648ea0(speech (the player's clamped actor
/// value 0x2b), difficulty, 0061f2b0(info))`. A random number (`00487f50`) mod 100 below the
/// chance (signed) wins: `iLastDialogXP` = `GetExperiencePoints(4, level - 1)`. Otherwise
/// `bSpeechChallengeLoss` is set, the stat `0x1f` incremented, and the failure topic
/// (`TESTopic::GetTopic(0, 0xb)`) gives a matching info (`0061a790` with a result byte, the
/// speaker, the player, 0, the topic's word at +4, 0); without one the message `0107dd28` is
/// reported (`005b5e40` with 6). With one a new topic list (`operator new(8)`, `0096a2d0`) gets
/// the greeting and a new menu topic (`operator new(0x2c)`, `0083db00` with the info's quest,
/// the failure topic, the info, the speaker, 0; `0083e0c0` on it); the challenged info gets
/// `0061f220`; when `00619b20` or `0061aef0` answer for it, `00935920` runs (when `0061aef0`
/// and the speaker's slot `0xfc` do) and the topic is removed from the shown list (`00905330`).
/// The list is shown ([`fn_0083f1a0`], [`menu_topic_manager_first_topic`] with 1). An actor
/// speaker then gets its slot `0x460` with the player and `00648f60(chance)`. Returns
/// `bSpeechChallengeLoss`.
pub fn menu_topic_manager_do_speech_challenge_check(
    e: &mut Engine,
    this: Ptr<MenuTopicManager>,
    topic: u32,
) -> u8 {
    let base = this.addr();
    let speaker = move |e: &Engine| e.mem.u32(base + 0xc);
    if topic == 0 {
        return e.get(this, MenuTopicManager::bSpeechChallengeLoss);
    }
    let info = word_at_18(e, topic);
    if e.call(INFO_IS_CHALLENGE, &args![info]).u8() == 0 {
        return e.get(this, MenuTopicManager::bSpeechChallengeLoss);
    }
    let difficulty = if e.vcall(speaker(e), SPEAKER_IS_ACTOR_SLOT, &args![]).u8() != 0 {
        let player = e.global::<u32>(PLAYER);
        let value = e
            .vcall(speaker(e), SPEAKER_VALUE_SLOT, &args![player, 0u32])
            .i32();
        x87_store32(f64::from(value))
    } else {
        let value = setting_float_address(e, CHALLENGE_DIFFICULTY_SETTING);
        x87_quiet_bits(e.mem.u32(value))
    };
    let info = word_at_18(e, topic);
    let challenge = e.call(INFO_CHALLENGE, &args![info]).u32();
    let player = e.global::<u32>(PLAYER);
    let speech = e
        .call(
            CLAMPED_ACTOR_VALUE,
            &args![player.wrapping_add(0xa4), 0x2bu32],
        )
        .f64();
    let chance = e
        .call(
            CHALLENGE_CHANCE,
            &args![x87_store32(speech), difficulty, challenge],
        )
        .i32();
    let roll = e.call(RANDOM_NUMBER, &args![]).u32() % 100;
    if (roll as i32) < chance {
        let info = word_at_18(e, topic);
        let level = e.call(INFO_LEVEL, &args![info]).u32();
        let points = e
            .call(EXPERIENCE_POINTS, &args![4u32, level.wrapping_sub(1)])
            .u32();
        e.mem.set_u32(base + 0x14, points);
        return e.get(this, MenuTopicManager::bSpeechChallengeLoss);
    }
    e.set(this, MenuTopicManager::bSpeechChallengeLoss, 1);
    e.call(MISC_STAT_INCREMENT, &args![0x1fu32]);
    let failure = e.call(GET_TOPIC, &args![0u32, 0xbu32]).u32();
    e.with_stack(0x10, |e, locals| {
        let found = locals.addr();
        let greeting_at = locals.addr() + 4;
        let topic_at = locals.addr() + 8;
        let argument_at = locals.addr() + 0xc;
        let word = word_at_28(e, topic);
        let player = e.global::<u32>(PLAYER);
        let matching = e
            .call(
                FIND_MATCHING_INFO,
                &args![failure, found, speaker(e), player, 0u32, word, 0u32],
            )
            .u32();
        if matching == 0 {
            e.call(REPORT_MESSAGE, &args![6u32, NO_FAILURE_INFO_MESSAGE]);
            return;
        }
        let block = e.call(ALLOCATE, &args![8u32]).u32();
        let list = if block != 0 {
            topic_list_construct(e, block)
        } else {
            0
        };
        let block = e.call(ALLOCATE, &args![0x2cu32]).u32();
        let made = if block != 0 {
            let quest = e.call(INFO_QUEST, &args![failure, matching]).u32();
            e.call(
                MENU_TOPIC_CONSTRUCTOR,
                &args![block, quest, failure, matching, speaker(e), 0u32],
            )
            .u32()
        } else {
            0
        };
        e.mem.set_u32(topic_at, made);
        e.call(MENU_TOPIC_KEEP, &args![made]);
        let info = word_at_18(e, topic);
        e.call(INFO_CHALLENGE_DONE, &args![info]);
        let info = word_at_18(e, topic);
        let mut remove = e.call(INFO_ANSWERS, &args![info]).u8() != 0;
        if !remove {
            let info = word_at_18(e, topic);
            remove = e.call(INFO_REMOVE_FLAG, &args![info]).u8() != 0;
        }
        if remove {
            let info = word_at_18(e, topic);
            if e.call(INFO_REMOVE_FLAG, &args![info]).u8() != 0
                && e.vcall(speaker(e), SPEAKER_FLAG_SLOT, &args![]).u8() != 0
            {
                let held = speaker(e);
                let info = word_at_18(e, topic);
                e.call(SPEAKER_SET_INFO, &args![held, info]);
            }
            e.mem.set_u32(argument_at, topic);
            let shown = typed_call!(super::FAMILY, 0x0083_f260, fn_0083f260(e, this));
            e.call(LIST_REMOVE_ITEM, &args![shown, argument_at]);
        }
        let greeting = typed_call!(
            super::FAMILY,
            0x0083_e4f0,
            menu_topic_manager_get_greeting(e, this)
        );
        e.mem.set_u32(greeting_at, greeting);
        e.call(LIST_ADD, &args![list, greeting_at]);
        e.call(LIST_ADD, &args![list, topic_at]);
        typed_call!(super::FAMILY, 0x0083_f1a0, fn_0083f1a0(e, this, list));
        typed_call!(
            super::FAMILY,
            0x0083_e370,
            menu_topic_manager_first_topic(e, this, 1)
        );
    });
    if e.vcall(speaker(e), SPEAKER_IS_ACTOR_SLOT, &args![]).u8() != 0 {
        let value = e.call(CHALLENGE_VALUE, &args![chance as u32]).f64();
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            speaker(e),
            SPEAKER_SET_SLOT,
            &args![player, x87_store32(value)],
        );
    }
    e.get(this, MenuTopicManager::bSpeechChallengeLoss)
}

// Typed from 0083f1d0
/// `MenuTopicManager::PopTopicList`: when the topic lists have a second node and the first
/// holds a list, that list is removed (`0063f7b0`), cleared
/// ([`menu_topic_manager_clear_topic_list`] with 0), its items destroyed (`00470470`) and
/// deleted (`004702f0` with 1). Returns the list now shown (the first node's item).
pub fn menu_topic_manager_pop_topic_list(e: &mut Engine, this: Ptr<MenuTopicManager>) -> u32 {
    let lists = this.addr() + 4;
    if node_next(e, lists) != 0 {
        let list = node_item(e, lists);
        if list != 0 {
            e.call(LIST_REMOVE_HEAD, &args![lists]);
            typed_call!(
                super::FAMILY,
                0x0083_e2d0,
                menu_topic_manager_clear_topic_list(e, this, list, 0)
            );
            e.call(TOPIC_LIST_CLEAR, &args![list]);
            if list != 0 {
                e.call(TOPIC_LIST_DELETE, &args![list, 1u32]);
            }
        }
    }
    node_item(e, lists)
}

// Typed from 0083f280
/// Unnamed (`thiscall` on a `MenuTopic`): its size in the older save format as a 16-bit
/// value: 6 with save-game blocks (`00862110`), then the text's length plus one (`strlen` of
/// `00559450`), three bytes and three words. With the setting `011de4e8` set the size is
/// reported (line `0x2d9`, the messages `01012cb0` / `01012c78`).
pub fn fn_0083f280(e: &mut Engine, this: Ptr<MenuTopic>) -> u16 {
    let start = 0u16;
    let mut size = start;
    let saver = save_load(e);
    if e.call(USE_SAVE_GAME_BLOCKS, &args![saver]).u8() != 0 {
        size = size.wrapping_add(4).wrapping_add(2);
    }
    let text = word_at_0(e, this.addr());
    size = size.wrapping_add(1);
    let length = e.call(STRLEN, &args![text]).u32();
    size = size.wrapping_add(low_u16(length));
    for step in [1u16, 1, 1, 4, 4, 4] {
        size = size.wrapping_add(step);
    }
    if reporting_sizes(e) {
        let reported = u32::from(size).wrapping_sub(u32::from(start));
        report_size(
            e,
            reported,
            0x2d9,
            SAVE_SIZE_FORM_MESSAGE,
            SAVE_SIZE_MESSAGE,
        );
    }
    size
}

// Typed from 0083f3e0
/// Unnamed (`thiscall` on a `MenuTopic`): saves it the older way through the
/// `TESSaveLoadGame` at `011de45c`. With save-game blocks: the tag `"KOLB"` and a 16-bit size
/// placeholder whose place is kept. Then the text (a length byte and, when not 0, the
/// characters), the bytes at `+8`, `+0x24`, `+0x25` and the save ids (`0084e3a0`, 0 for none)
/// of `+0x14`, `+0x28` and `pInfo`. With the setting `011de4e8` set the size written is
/// reported (line `0x2ff`); with blocks a block over `0xffff` bytes is reported (`01015318`)
/// and the size goes into its place.
pub fn fn_0083f3e0(e: &mut Engine, this: Ptr<MenuTopic>) {
    let base = this.addr();
    e.with_stack(0x10, |e, locals| {
        let size_at = locals.addr();
        let tag_at = locals.addr() + 4;
        let length_at = locals.addr() + 8;
        let id_at = locals.addr() + 0xc;
        e.mem.set_u16(size_at, 0);
        let mut place = 0u32;
        let mut start = save_position(e, save_load(e));
        if reporting_sizes(e) {
            start = save_position(e, save_load(e));
        }
        let saver = save_load(e);
        if e.call(USE_SAVE_GAME_BLOCKS, &args![saver]).u8() != 0 {
            e.mem.set_u32(tag_at, BLOCK_TAG);
            let saver = save_load(e);
            e.call(SAVE_WRITE, &args![saver, tag_at, 4u32]);
            place = save_position(e, save_load(e));
            let saver = save_load(e);
            e.call(SAVE_WRITE, &args![saver, size_at, 2u32]);
        }
        let text = word_at_0(e, base);
        let length = low_u8(e.call(STRLEN, &args![text]).u32());
        e.mem.set_u8(length_at, length);
        let saver = save_load(e);
        e.call(SAVE_WRITE, &args![saver, length_at, 1u32]);
        let length = e.mem.u8(length_at);
        if length != 0 {
            let saver = save_load(e);
            e.call(SAVE_WRITE, &args![saver, text, u32::from(length)]);
        }
        for offset in [8u32, 0x24, 0x25] {
            let saver = save_load(e);
            e.call(SAVE_WRITE, &args![saver, base + offset, 1u32]);
        }
        for offset in [0x14u32, 0x28, 0x18] {
            e.mem.set_u32(id_at, 0);
            let form = e.mem.u32(base + offset);
            if form != 0 {
                let id = word_at_c(e, form);
                e.mem.set_u32(id_at, id);
            }
            let saver = save_load(e);
            e.call(SAVE_NUMERIC_ID, &args![saver, id_at, 4u32]);
        }
        if reporting_sizes(e) {
            let now = save_position(e, save_load(e));
            report_size(
                e,
                now.wrapping_sub(start),
                0x2ff,
                SAVE_FORM_MESSAGE,
                SAVE_MESSAGE,
            );
        }
        let saver = save_load(e);
        if e.call(USE_SAVE_GAME_BLOCKS, &args![saver]).u8() != 0 {
            let now = save_position(e, save_load(e));
            if now > place.wrapping_add(0xffff) {
                e.call(
                    REPORT_MESSAGE,
                    &args![BLOCK_TOO_LARGE_MESSAGE, SOURCE_FILE, 0x2ffu32],
                );
            }
            e.mem.set_u16(place, low_u16(now.wrapping_sub(place)));
        }
    });
}

// Typed from 0083f680
/// `MenuTopic::LoadGame` (`RET 4`: one word it does not read): loads the topic the older way
/// through the `TESSaveLoadGame` at `011de45c`. With save-game blocks: the tag (a wrong one is
/// reported, line `0x305`), the block start (`00825c00`) and its 16-bit size. The text (a
/// length byte and, when not 0, the characters into a zeroed 0x104-byte stack buffer,
/// `004037f0` with 0), the bytes at `+8`, `+0x24`, `+0x25`, and the numeric ids of `+0x14`
/// (quest), `+0x28` (topic) and `pInfo`, each cast to its type. With blocks the end is checked
/// against the block's size: an overrun or underrun is reported (line `0x329`).
pub fn menu_topic_load_game(e: &mut Engine, this: Ptr<MenuTopic>, _unused_1: u32) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    let base = this.addr();
    e.with_stack(0x118, |e, locals| {
        let size_at = locals.addr();
        let tag_at = locals.addr() + 4;
        let length_at = locals.addr() + 8;
        let id_at = locals.addr() + 0xc;
        let text = locals.addr() + 0x10;
        e.mem.set_u16(size_at, 0);
        let mut start = 0u32;
        let loader = save_load(e);
        if e.call(USE_SAVE_GAME_BLOCKS, &args![loader]).u8() != 0 {
            let loader = save_load(e);
            e.call(LOAD_READ, &args![loader, tag_at, 4u32]);
            if e.mem.u32(tag_at) != BLOCK_TAG {
                report_load(e, 0x305, HEADER_FORM_MESSAGE, HEADER_MESSAGE);
            }
            start = save_position(e, save_load(e));
            let loader = save_load(e);
            e.call(LOAD_READ, &args![loader, size_at, 2u32]);
        }
        zero_bytes(e, text, 0x104);
        let loader = save_load(e);
        e.call(LOAD_READ, &args![loader, length_at, 1u32]);
        let length = e.mem.u8(length_at);
        if length != 0 {
            let loader = save_load(e);
            e.call(LOAD_READ, &args![loader, text, u32::from(length)]);
            e.call(STRING_SET_WITH_LENGTH, &args![base, text, 0u32]);
        }
        for offset in [8u32, 0x24, 0x25] {
            let loader = save_load(e);
            e.call(LOAD_READ, &args![loader, base + offset, 1u32]);
        }
        for (offset, target) in [(0x14u32, QUEST_TYPE), (0x28, TOPIC_TYPE), (0x18, INFO_TYPE)] {
            let loader = save_load(e);
            e.call(LOAD_NUMERIC_ID, &args![loader, id_at, 4u32]);
            let form = e.mem.u32(id_at);
            let cast = cast_form(e, form, target);
            e.mem.set_u32(base + offset, cast);
        }
        let loader = save_load(e);
        if e.call(USE_SAVE_GAME_BLOCKS, &args![loader]).u8() != 0 {
            let now = save_position(e, save_load(e));
            let loader = save_load(e);
            let form = loading_form(e, loader);
            let expected = |e: &Engine| u32::from(e.mem.u16(size_at)).wrapping_add(start);
            if form != 0 {
                let id = e.mem.u32(form);
                let object = e.call(FORM_CAST_SOURCE, &args![id]).u32();
                let (message, difference) = if now > expected(e) {
                    (OVERRUN_FORM_MESSAGE, now.wrapping_sub(expected(e)))
                } else if now < expected(e) {
                    (UNDERRUN_FORM_MESSAGE, expected(e).wrapping_sub(now))
                } else {
                    return;
                };
                let flags = e.mem.u32(form + 5);
                let version = u32::from(e.mem.u8(form + 9));
                let name = e.vcall(object, 0x130, &args![]).u32();
                let id = e.mem.u32(form);
                e.call(
                    REPORT_MESSAGE,
                    &args![
                        message,
                        difference,
                        SOURCE_FILE,
                        0x329u32,
                        id,
                        name,
                        version,
                        flags
                    ],
                );
            } else {
                let (message, difference) = if now > expected(e) {
                    (OVERRUN_MESSAGE, now.wrapping_sub(expected(e)))
                } else if now < expected(e) {
                    (UNDERRUN_MESSAGE, expected(e).wrapping_sub(now))
                } else {
                    return;
                };
                let loader = save_load(e);
                let version = u32::from(save_version(e, loader));
                e.call(
                    REPORT_MESSAGE,
                    &args![message, difference, SOURCE_FILE, 0x329u32, version],
                );
            }
        }
    });
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
}

// Typed from 0083fb10
/// `MenuTopic::SaveGame` (`RET 4`: the save buffer): the text (`SaveString` with its
/// characters and 0), the bytes at `+8`, `+0x24`, `+0x25`, `+9` and `+0xa` (one byte each),
/// then the form ids of `+0x14`, `+0x28`, `+0x1c` and `pInfo`.
pub fn menu_topic_save_game(e: &mut Engine, this: Ptr<MenuTopic>, buffer: u32) {
    let base = this.addr();
    let text = word_at_0(e, base);
    e.call(SAVE_STRING, &args![buffer, text, 0u32]);
    for offset in [8u32, 0x24, 0x25, 9, 0xa] {
        e.call(SAVE_DATA, &args![buffer, base + offset, 1u32, 0u32]);
    }
    for offset in [0x14u32, 0x28, 0x1c, 0x18] {
        let form = e.mem.u32(base + offset);
        e.call(SAVE_FORM_ID, &args![buffer, form, 0u32]);
    }
}

// Typed from 0083fbe0
/// `MenuTopic::LoadGame_ov2` (`RET 4`: the load buffer): the text (`LoadString` into a
/// 0x200-byte stack buffer, then `00438390`), the bytes at `+8`, `+0x24`, `+0x25`, `+9` and
/// `+0xa`, then from `LoadFormID` `+0x14` (cast to a quest), `+0x28` and `+0x1c` (topics) and
/// `pInfo` (an info).
pub fn menu_topic_load_game_ov2(e: &mut Engine, this: Ptr<MenuTopic>, buffer: u32) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    let base = this.addr();
    e.with_stack(0x200, |e, text| {
        e.call(LOAD_STRING, &args![buffer, text]);
        e.call(STRING_SET, &args![base, text]);
    });
    for offset in [8u32, 0x24, 0x25, 9, 0xa] {
        e.call(LOAD_DATA, &args![buffer, base + offset, 1u32]);
    }
    for (offset, target) in [
        (0x14u32, QUEST_TYPE),
        (0x28, TOPIC_TYPE),
        (0x1c, TOPIC_TYPE),
        (0x18, INFO_TYPE),
    ] {
        let form = e.call(LOAD_FORM_ID, &args![buffer]).u32();
        let cast = cast_form(e, form, target);
        e.mem.set_u32(base + offset, cast);
    }
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
}

/// This file's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0042_5ff0,
            fn_00425ff0(Ptr<MenuTopic>, u32) -> Ptr<MenuTopic>
        ),
        entry!(
            0x0083_e170,
            menu_topic_get_current_response(Ptr<MenuTopic>) -> u32
        ),
        entry!(
            0x0083_e1a0,
            menu_topic_manager_constructor(Ptr<MenuTopicManager>) -> Ptr<MenuTopicManager>
        ),
        entry!(
            0x0083_e1d0,
            menu_topic_manager_destructor(Ptr<MenuTopicManager>)
        ),
        entry!(
            0x0083_e230,
            menu_topic_manager_clear_data(Ptr<MenuTopicManager>)
        ),
        entry!(
            0x0083_e2d0,
            menu_topic_manager_clear_topic_list(Ptr<MenuTopicManager>, u32, u8)
        ),
        entry!(
            0x0083_e370,
            menu_topic_manager_first_topic(Ptr<MenuTopicManager>, u8) -> bool
        ),
        entry!(
            0x0083_e3e0,
            menu_topic_manager_next_topic(Ptr<MenuTopicManager>) -> bool
        ),
        entry!(0x0083_e430, fn_0083e430(Ptr<MenuTopicManager>, i32) -> bool),
        entry!(
            0x0083_e4c0,
            menu_topic_manager_get_current_topic(Ptr<MenuTopicManager>) -> u32
        ),
        entry!(
            0x0083_e4f0,
            menu_topic_manager_get_greeting(Ptr<MenuTopicManager>) -> u32
        ),
        entry!(0x0083_e510, fn_0083e510()),
        entry!(
            0x0083_e560,
            fn_0083e560(Ptr<MenuTopicManager>, u32) -> Ptr<MenuTopicManager>
        ),
        entry!(0x0083_e590, fn_0083e590() -> u32),
        entry!(
            0x0083_e620,
            menu_topic_manager_initialize(Ptr<MenuTopicManager>, u32, u32) -> bool
        ),
        entry!(
            0x0083_ebb0,
            menu_topic_manager_process_current_topic(Ptr<MenuTopicManager>)
        ),
        entry!(0x0083_ec10, fn_0083ec10(Ptr) -> bool),
        entry!(
            0x0083_ec30,
            menu_topic_manager_load_next_topic_list(Ptr<MenuTopicManager>)
        ),
        entry!(
            0x0083_ed50,
            menu_topic_manager_fill_topic_list(Ptr<MenuTopicManager>, u32, u8, u8, u32)
        ),
        entry!(0x0083_f0d0, fn_0083f0d0(Ptr) -> u32),
        entry!(0x0083_f110, fn_0083f110(u32, u32) -> i32),
        entry!(0x0083_f1a0, fn_0083f1a0(Ptr<MenuTopicManager>, u32)),
        entry!(0x0083_f260, fn_0083f260(Ptr<MenuTopicManager>) -> u32),
        entry!(
            0x0083_e850,
            menu_topic_manager_do_speech_challenge_check(Ptr<MenuTopicManager>, u32) -> u8
        ),
        entry!(
            0x0083_f1d0,
            menu_topic_manager_pop_topic_list(Ptr<MenuTopicManager>) -> u32
        ),
        entry!(0x0083_f280, fn_0083f280(Ptr<MenuTopic>) -> u16),
        entry!(0x0083_f3e0, fn_0083f3e0(Ptr<MenuTopic>)),
        entry!(0x0083_f680, menu_topic_load_game(Ptr<MenuTopic>, u32)),
        entry!(0x0083_fb10, menu_topic_save_game(Ptr<MenuTopic>, u32)),
        entry!(0x0083_fbe0, menu_topic_load_game_ov2(Ptr<MenuTopic>, u32)),
    ]
}
