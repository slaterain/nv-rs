//! `PlayerCharacter` (its Xbox PDB source unit), part 4: the functions from `00967aa0` up to
//! `0096a7b0` in `FalloutNV.exe` 1.4.0.525, over the translation in `engine-fallout-ai`'s
//! `playercharacter_p4`.
//!
//! **Threads and floats.** The player character's code runs on main and the AI threads; the
//! family's row is [`Threads::Both`](engine_core::typed::Threads::Both) and the tests compare under
//! both control words. The floats are moved, compared, or a single x87 operation on floats; a value
//! that depends on the thread's precision is computed as the translation does (in `f64`, rounded
//! to a float where the exe stores one).

use super::FAMILY;
use crate::image;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---------------------------------------------------------------------------
// Globals

const PLAYER_POINTER: u32 = 0x011d_ea3c;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const CALENDAR: u32 = 0x011d_e7b8;
const COMBAT_MANAGER: u32 = 0x011f_1958;
const COMBAT_DIALOGUE_MANAGER: u32 = 0x011f_1708;
const TIMER_ACTIVE_FLAG: u32 = 0x011e_07ab;
const TIMER_START_SECONDS: u32 = 0x011e_07b4;
const LAST_VALUE_49: u32 = 0x011e_0d7c;
const LAST_VALUE_4A: u32 = 0x011e_0d78;
const LAST_VALUE_4B: u32 = 0x011e_0d74;
const NOW_VALUE_49: u32 = 0x011e_0d80;
const NOW_VALUE_4A: u32 = 0x011e_0d84;
const NOW_VALUE_4B: u32 = 0x011e_0d88;

const SETTING_COMBAT_RADIUS: u32 = 0x011c_e3a8;
const SETTING_LIMIT_49: u32 = 0x011d_0c48;
const SETTING_LIMIT_4B: u32 = 0x011d_1440;
const SETTING_LIMIT_4A: u32 = 0x011d_1014;
const SETTING_TIMER_SECONDS: u32 = 0x011d_3570;
const SETTING_TODDLER_TEXT: u32 = 0x011c_dd78;
const MESSAGE_FIRST: u32 = 0x011d_4474;
const MESSAGE_SECOND: u32 = 0x011d_28b0;
const MESSAGE_THIRD: u32 = 0x011d_4948;
const MESSAGE_FOURTH: u32 = 0x011d_2e50;
const MESSAGE_FIFTH: u32 = 0x011d_3e20;
const MESSAGE_SIXTH: u32 = 0x011d_20ac;
const MESSAGE_SEVENTH: u32 = 0x011d_4b10;
const MESSAGE_EIGHTH: u32 = 0x011d_47d4;

const DOUBLE_ZERO: u32 = 0x0101_2060;
const HARDCORE_DIVISOR: u32 = 0x0101_2638;
const MESSAGE_ICON: u32 = 0x0102_08a0;
const MESSAGE_TIME: u32 = 0x0101_62c0;
const SLEEP_TEST_DISTANCE: u32 = 0x0108_4d20;
const NEAREST_MARKER_START: u32 = 0x0101_6970;
const NEAREST_ACTOR_START: u32 = 0x0108_a8a0;

// ---------------------------------------------------------------------------
// Functions of other units

const TIME_IMPORT: u32 = 0x00fd_f060;
const OPERATOR_NEW: u32 = 0x0040_1000;
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const WORD_AT_0XA: u32 = 0x0065_8930;

const ANIMATION_SLOT: u32 = 0x0049_1040;
const ANIMATION_WORD_AT_0X74: u32 = 0x0048_f7f0;
const ANIMATION_GROUP_ID: u32 = 0x005f_2420;
const IS_IN_PIPBOY_MENU: u32 = 0x0070_5a00;

const EXTRA_GET_CAN_NOT_WEAR: u32 = 0x0041_8b10;
const EXTRA_GET_BY_TYPE: u32 = 0x0041_0220;
const GET_FORM_HEALTH: u32 = 0x0048_73d0;
const FORM_TYPE: u32 = 0x0040_1170;
const FORM_TEST_47BCF0: u32 = 0x0047_bcf0;
const FORM_TEST_80F7D0: u32 = 0x0080_f7d0;
const GET_CURRENT_WEAPON: u32 = 0x008a_1710;
const WEAPON_FIRST_FORM: u32 = 0x0047_4a00;
const WEAPON_SECOND_FORM: u32 = 0x0047_4a40;
const LIST_FORM_GET_ITEM_INDEX: u32 = 0x0058_ff60;

const PROCESS_LISTS_ENTRIES: u32 = 0x0097_1fd0;
const GROUP_MEMBER_COUNT: u32 = 0x0099_0890;
const GROUP_MEMBER_AT: u32 = 0x0090_3600;
const GROUP_TARGET_COUNT: u32 = 0x005a_4320;
const GET_FORCE_NEXT_UPDATE: u32 = 0x0056_6950;
const CREATE_COMBAT_GROUP: u32 = 0x0099_1e80;
const GROUP_COPY_TARGETS: u32 = 0x0098_6740;
const GROUP_IS_TARGET: u32 = 0x0098_65b0;
const GET_SHOULD_ATTACK_ACTOR: u32 = 0x008b_06d0;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_LENGTH: u32 = 0x004a_7290;
const GROUP_REMOVE_TARGET: u32 = 0x0098_6500;
const GROUP_ADD_MEMBER: u32 = 0x0098_67d0;
const IS_ANGRY_WITH_PLAYER: u32 = 0x008b_ffc0;
const START_DIALOGUE: u32 = 0x0098_39b0;
const SET_BYTE_AT_0X125: u32 = 0x005c_1ae0;
const PROCESS_LISTS_ACTOR_NODE: u32 = 0x0096_e290;
const GET_CURRENT_PACKAGE: u32 = 0x0093_44a0;
const PACKAGE_TYPE: u32 = 0x0041_ca90;
const PACKAGE_0X18_UPDATE: u32 = 0x009f_84d0;
const PACKAGE_0X16_UPDATE: u32 = 0x009f_1350;
const EVALUATE_PACKAGE: u32 = 0x008a_6ce0;
const GROUP_METHOD_9869A0: u32 = 0x0098_69a0;
const HANDLE_ENTRY: u32 = 0x008b_cbd0;
const ENTRY_DESTROY: u32 = 0x008f_25e0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_POP_FRONT: u32 = 0x0063_f7b0;

const ARRAY_IS_EMPTY: u32 = 0x0076_b610;
const RANDOM: u32 = 0x0048_7f50;
const ITEM_CHANGE_CONSTRUCTOR: u32 = 0x004b_c550;
const ITEM_CHANGE_DELETE_ALL_EXTRA: u32 = 0x004b_c780;
const SET_NUMBER: u32 = 0x006e_cd40;
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
const ARRAY_APPEND: u32 = 0x007c_b2e0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_NODE_CONSTRUCT: u32 = 0x0096_a2d0;
const EXTRA_DATA_LIST_CONSTRUCT: u32 = 0x0041_0360;
const EXTRA_DATA_LIST_DUPLICATE: u32 = 0x0041_2380;
const EXTRA_IS_DEFAULT_FOR_CONTAINER: u32 = 0x0041_d120;
const EXTRA_COMPARE_LIST_FOR_CONTAINER: u32 = 0x0041_26c0;
const EXTRA_GET_COUNT: u32 = 0x0041_8770;
const EXTRA_SET_COUNT: u32 = 0x0041_9ad0;
const GET_FORM_WEIGHT: u32 = 0x0048_ebc0;
const WEIGHT_FLAG_OF_PLAYER: u32 = 0x004d_1360;
const GET_INVENTORY_CHANGES: u32 = 0x004b_f220;
const INVENTORY_ADD_ITEM_CHANGE: u32 = 0x004c_3380;

const CREATE_PACKAGE: u32 = 0x0067_0b90;
const PACKAGE_SET_FLAG_2: u32 = 0x0082_6b40;
const PACKAGE_SET_FLAG_4: u32 = 0x0082_6b90;
const SET_PACKAGE_LOCATION: u32 = 0x0067_1d30;
const SET_PACKAGE_TARGET: u32 = 0x0067_2fc0;
const PACKAGE_LOCATION_CONSTRUCTOR: u32 = 0x0067_f030;
const PACKAGE_LOCATION_METHOD_67F140: u32 = 0x0067_f140;
const SET_LOC_REFERENCE: u32 = 0x0067_f3c0;
const PACKAGE_LOCATION_DESTRUCTOR: u32 = 0x0067_0b30;
const PACKAGE_TARGET_CONSTRUCTOR: u32 = 0x0067_ff70;
const SET_TARG_TYPE: u32 = 0x0068_00b0;
const SET_TARG_REFERENCE: u32 = 0x0068_0110;
const SET_TARGET_WORD_AT_8: u32 = 0x0040_3550;
const PACKAGE_TARGET_DESTRUCTOR: u32 = 0x007b_3fa0;
const SET_PACKAGE_WORD_AT_0X18: u32 = 0x0098_4f60;
const PROCESS_LISTS_QUEUE_TARGET: u32 = 0x0097_3710;
const PLAYER_SET_MODE_5CC7A0: u32 = 0x005c_c7a0;
const FORCE_TEMP_3RD_PERSON: u32 = 0x0095_0340;
const REFERENCE_EARLY_OUT_TEST: u32 = 0x008a_8170;
const REFERENCE_AFTER_PACKAGE: u32 = 0x008a_8060;
const PLAYER_ANY_FLAG: u32 = 0x0093_a740;

const PLAYER_GET_ANIMATION: u32 = 0x0095_0a60;
const PLAYER_PLAY_NAMED: u32 = 0x008b_73f0;
const ACTOR_REFRESH_8B78C0: u32 = 0x008b_78c0;
const ACTOR_REFRESH_8D3FA0: u32 = 0x008d_3fa0;
const POINT_LENGTH_SQUARED: u32 = 0x0059_5c80;
const REFERENCE_RADIUS: u32 = 0x0056_8cb0;
const AUDIO_MARKER_LOOKUP: u32 = 0x0048_39c0;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const SET_CARD_FLAG: u32 = 0x006e_2b50;
const PLAYER_IS_IN_STATE: u32 = 0x005a_03f0;
const PLAYER_NEEDS_TEST: u32 = 0x005a_1e50;
const PLAYER_RESET_NEEDS: u32 = 0x0095_90d0;
const CALENDAR_GET_TIME_SCALE: u32 = 0x0086_7950;
const CALENDAR_GET_VALUE: u32 = 0x0086_7ea0;
const EXTRA_GET_TYPE_0X15: u32 = 0x0041_8520;
const RESET_TYPE_0X15: u32 = 0x0096_3b00;
const EXTRA_LIST_OF_REFERENCE: u32 = 0x005d_43c0;
const CLEAR_BYTE_AT_0XE38: u32 = 0x005d_e9b0;
const GLOBAL_FLAG_7D6E60: u32 = 0x007d_6e60;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const CREATE_SLEEP_MENU: u32 = 0x0070_54f0;
const SLEEP_TEST_953C80: u32 = 0x0095_3c80;
const ACTOR_PROCESS_OF_THIS: u32 = 0x008d_6f30;
const SLEEP_TEST_885520: u32 = 0x0088_5520;
const REFERENCE_IS_INTERIOR: u32 = 0x0057_5d10;
const PROCESS_LISTS_TEST_9764A0: u32 = 0x0097_64a0;
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
const CONTROLLER_STATE: u32 = 0x005c_0880;
const CELL_TEST_5444C0: u32 = 0x0054_44c0;
const SLEEP_TEST_944360: u32 = 0x0094_4360;
const FURNITURE_TEST_5098E0: u32 = 0x0050_98e0;
const MAGIC_TEST_822E00: u32 = 0x0082_2e00;
const POSITION_OF: u32 = 0x0043_6aa0;
const CONTROLLER_LINEAR_VELOCITY: u32 = 0x0066_ca00;
const VECTOR_SCALE: u32 = 0x0045_bb20;
const VECTOR_ADD: u32 = 0x0063_c8a0;
const FREE_OBJECT: u32 = 0x0040_1030;
const ALLOCATE_BYTES: u32 = 0x00aa_1070;
const ALLOCATE_WORDS: u32 = 0x0096_afc0;
const FREE_BYTES: u32 = 0x00aa_10f0;
const FILL_MEMORY: u32 = 0x0040_3d30;
const HASH_TABLE_EMPTY: u32 = 0x0043_8af0;
const SUB_OBJECT_RELEASE: u32 = 0x006b_8310;
const ARRAY_INITIALISE_SIZED: u32 = 0x006b_3eb0;
const ARRAY_SET_AT_GROW: u32 = 0x0047_0000;

const SETTING_FLOAT_POINTER: u32 = 0x0040_3e20;
const SETTING_INT_POINTER: u32 = 0x0043_d4d0;
const SETTING_STRING: u32 = 0x0040_3df0;
const PASS_THROUGH: u32 = 0x0046_4f30;

const MAP_VTABLE: u32 = 0x0108_b474;
const HASH_TABLE_VTABLE: u32 = 0x0108_b494;
const ITEM_CHANGE_ARRAY_VTABLE: u32 = 0x0108_b4b4;
const AMMO_ARRAY_VTABLE: u32 = 0x0108_b4c8;
const TABLE_ARRAY_DERIVED_VTABLE: u32 = 0x0108_b4dc;
const CAPACITY_ARRAY_VTABLE: u32 = 0x0108_b4e4;

// ---------------------------------------------------------------------------
// Layout

image! {
    /// `PlayerCharacter` (Xbox PDB source unit), 0xE5C bytes on the Xbox; the PC size is not
    /// established, the code of this part reaches +0xE39. The fields of this part, at their PC
    /// offsets (0x10 lower than the PDB's, which are named in the comments).
    pub struct PlayerCharacter / PlayerCharacterImage: 0xe5c {
        0x000 padding_000: [u8; 0x68],
        /// The actor's process, the word at +0x68 (`008d8520` returns it).
        0x068 pProcess: Ptr,
        0x06c padding_06c: [u8; 0x190],
        /// The word `00973710`'s result is stored in.
        0x1fc field_01fc: u32,
        0x200 padding_200: [u8; 0x24],
        /// A pointer whose object has a word at +0x94.
        0x224 field_0224: Ptr,
        0x228 padding_228: [u8; 0x3e0],
        /// `bSpeaking` (Xbox PDB +0x618).
        0x608 bSpeaking: u8,
        0x609 padding_609: [u8; 0xb],
        /// `pInactiveListofCaravanCards` (Xbox PDB +0x624).
        0x614 pInactiveListofCaravanCards: Ptr,
        /// `pActiveListofCaravanCards` (Xbox PDB +0x628).
        0x618 pActiveListofCaravanCards: Ptr,
        0x61c padding_61c: [u8; 0x74],
        /// `p1stPersonAnimation` (Xbox PDB +0x6a0).
        0x690 p1stPersonAnimation: Ptr,
        0x694 padding_694: [u8; 0x128],
        /// `eHardcoreSetting` (Xbox PDB +0x7cc).
        0x7bc eHardcoreSetting: u32,
        0x7c0 padding_7c0: [u8; 5],
        /// `bIsYoung` (Xbox PDB +0x7d5).
        0x7c5 bIsYoung: u8,
        /// `bIsToddler` (Xbox PDB +0x7d6).
        0x7c6 bIsToddler: u8,
        0x7c7 padding_7c7: [u8; 0xd],
        /// `AudioMarkerList` (Xbox PDB +0x7e4): the head node embedded.
        0x7d4 AudioMarkerList: u32,
        0x7d8 padding_7d8: [u8; 4],
        /// `pClosestAudioMarkerInfo` (Xbox PDB +0x7ec).
        0x7dc pClosestAudioMarkerInfo: Ptr,
        0x7e0 padding_7e0: [u8; 0x584],
        /// `pCombatGroup` (Xbox PDB +0xd74).
        0xd64 pCombatGroup: Ptr,
        0xd68 padding_d68: [u8; 0x88],
        /// `bPlayerInCombat` (Xbox PDB +0xe00).
        0xdf0 bPlayerInCombat: u8,
        0xdf1 padding_df1: [u8; 3],
        /// `RockItLauncherAmmoList` (Xbox PDB +0xe04): the embedded `BSSimpleArray` head.
        0xdf4 RockItLauncherAmmoList: u32,
        0xdf8 padding_df8: [u8; 0xc],
        /// `fRockItLauncherAmmoWeight` (Xbox PDB +0xe14).
        0xe04 fRockItLauncherAmmoWeight: f32,
        0xe08 padding_e08: [u8; 0x30],
        /// `bAlwaysHardcore` (Xbox PDB +0xe48).
        0xe38 bAlwaysHardcore: u8,
        /// `bResetHardcoreTimers` (Xbox PDB +0xe49).
        0xe39 bResetHardcoreTimers: u8,
        0xe3a padding_e3a: [u8; 0x22],
    }
}

// ---------------------------------------------------------------------------
// Helpers

/// The item of a `BSSimpleList` node.
fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The next node of a `BSSimpleList` node.
fn node_next(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

/// The count of a `BSSimpleArray`.
fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// Element `index` of a `BSSimpleArray` of pointers.
fn array_item(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

/// The number of an `ItemChange`.
fn item_number(e: &mut Engine, item: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item))
}

/// The `float` setting stored in the setting object.
fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let at = e.call(SETTING_FLOAT_POINTER, &args![setting]).u32();
    e.mem.f32(at)
}

/// The player pointer.
fn player(e: &Engine) -> Ptr<PlayerCharacter> {
    e.global(PLAYER_POINTER)
}

/// Allocates a block with `operator new` and runs `construct` on it unless the
/// allocation failed; 0 when it failed.
fn new_object(e: &mut Engine, size: u32, construct: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![size]).u32();
    if block != 0 {
        e.call(construct, &args![block]).u32()
    } else {
        0
    }
}

/// Allocates and constructs an `ItemChange` (12 bytes) for `form` and
/// `number`; 0 when the allocation fails.
fn new_item_change(e: &mut Engine, form: u32, number: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    if block != 0 {
        e.call(ITEM_CHANGE_CONSTRUCTOR, &args![block, form, number])
            .u32()
    } else {
        0
    }
}

/// Allocates an `ExtraDataList` (0x20 bytes) and copies `source` into it for a
/// container, giving it `number` as its count.
fn new_extra_copy(e: &mut Engine, source: u32, number: u32) -> u32 {
    let list = new_object(e, 0x20, EXTRA_DATA_LIST_CONSTRUCT);
    e.call(EXTRA_DATA_LIST_DUPLICATE, &args![list, source]);
    e.call(EXTRA_SET_COUNT, &args![list, number]);
    list
}

/// Appends `extra` to the extra data list of `item`, through the address of a
/// temporary holding it.
fn add_extra_to_item(e: &mut Engine, item: u32, extra: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), extra);
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        e.call(LIST_ADD, &args![list, slot]);
    });
}

/// The weight of one unit of `form` the way the game asks.
fn form_weight(e: &mut Engine, this: Ptr<PlayerCharacter>, form: u32) -> f64 {
    let flag = e.call(WEIGHT_FLAG_OF_PLAYER, &args![this]).u8();
    e.call(GET_FORM_WEIGHT, &args![form, u32::from(flag)]).f64()
}

/// `MiddleHighProcess::GetForceNextUpdate` of an actor.
fn force_next_update(e: &mut Engine, actor: u32) -> bool {
    e.call(GET_FORCE_NEXT_UPDATE, &args![actor]).bool()
}

// ---------------------------------------------------------------------------
// Translations

// Typed from 00967aa0
/// Clears the player's byte at +0x608.
pub fn fn_00967aa0(e: &mut Engine) {
    let this = player(e);
    typed_call!(FAMILY, 0x0096_7ac0, fn_00967ac0(e, this, 0));
}

// Typed from 00967ac0
/// Stores a byte at +0x608 of the player.
pub fn fn_00967ac0(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    e.set(this, PlayerCharacter::bSpeaking, value);
}

// Typed from 00967ae0
/// `PlayerCharacter::IsPipboyActive` (Xbox PDB): true while the first person
/// animation plays animation group `0xe2` or `0xf0`, else whether the Pipboy
/// menu is open.
pub fn player_character_is_pipboy_active(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let animation = e.get(this, PlayerCharacter::p1stPersonAnimation);
    if !animation.is_null() {
        let sequence = e.call(ANIMATION_SLOT, &args![animation, 2u32]).u32();
        if sequence != 0 {
            for group in [0xe2u32, 0xf0] {
                let sequence = e.call(ANIMATION_SLOT, &args![animation, 2u32]).u32();
                let inner = e.call(ANIMATION_WORD_AT_0X74, &args![sequence]).u32();
                if e.call(ANIMATION_GROUP_ID, &args![inner]).u32() == group {
                    return true;
                }
            }
        }
    }
    e.call(IS_IN_PIPBOY_MENU, &args![]).bool()
}

// Typed from 00967b70
/// Whether the inventory entry passes the player's usability test.
pub fn fn_00967b70(e: &mut Engine, this: Ptr<PlayerCharacter>, entry: Ptr) -> bool {
    let mut usable = true;
    let (form, list) = {
        let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
        let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        (form, list)
    };
    let extra = if list != 0 { node_item(e, list) } else { 0 };
    if e.vcall(form, 0x94, &args![]).bool() {
        let kind = e.call(FORM_TYPE, &args![form]).u32();
        if (kind != 0x28 && e.call(FORM_TYPE, &args![form]).u32() != 0x18)
            || !e.call(FORM_TEST_47BCF0, &args![form]).bool()
        {
            usable = false;
        }
    }
    if extra != 0 && e.call(EXTRA_GET_CAN_NOT_WEAR, &args![extra]).bool() {
        usable = false;
    }
    let health_extra = if extra != 0 {
        e.call(EXTRA_GET_BY_TYPE, &args![extra, 0x25u32]).u32()
    } else {
        0
    };
    let health = if health_extra != 0 {
        e.mem.f32(health_extra + 0xc)
    } else {
        e.call(GET_FORM_HEALTH, &args![form]).u32() as f32
    };
    let entry_form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
    let kind = e.call(FORM_TYPE, &args![entry_form]).u32();
    match kind {
        0x18 | 0x28 => {
            if health <= 0.0 {
                usable = false;
            }
        }
        0x19 | 0x1d | 0x1e | 0x2f => {}
        0x1a => {
            if !e.call(FORM_TEST_80F7D0, &args![this, form, extra]).bool() {
                usable = false;
            }
        }
        0x29 => {
            usable = true;
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, entry));
            let weapon = e.call(GET_CURRENT_WEAPON, &args![this]).u32();
            if weapon == 0 || form == 0 {
                usable = false;
            } else {
                let first = e.call(WEAPON_FIRST_FORM, &args![weapon + 0xa4]).u32();
                let list = e.call(WEAPON_SECOND_FORM, &args![weapon + 0xa4]).u32();
                if first != form
                    && (list == 0
                        || e.call(LIST_FORM_GET_ITEM_INDEX, &args![list, form]).i32() == -1)
                {
                    usable = false;
                }
            }
        }
        _ => usable = false,
    }
    usable
}

// Typed from 00967da0
/// Gives up the player's fight with the other combat groups and returns how
/// many of their members it dealt with.
pub fn fn_00967da0(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let mut handled = 0u32;
    let radius = setting_float(e, SETTING_COMBAT_RADIUS);
    let entries = e
        .call(PROCESS_LISTS_ENTRIES, &args![PROCESS_LISTS, radius])
        .u32();
    if entries == 0 {
        return 0;
    }
    let group = e.get(this, PlayerCharacter::pCombatGroup).addr();
    let mut created = 0u32;
    let member_total = if group != 0 {
        e.call(GROUP_MEMBER_COUNT, &args![group]).u32()
    } else {
        0
    };
    let mut free_members = 0u32;
    for member_index in 0..member_total {
        let member = e.call(GROUP_MEMBER_AT, &args![group, member_index]).u32();
        if member == e.global::<u32>(PLAYER_POINTER) {
            continue;
        }
        if !force_next_update(e, member) {
            free_members += 1;
        }
    }
    let manager = e.global::<u32>(COMBAT_MANAGER);
    if free_members != 0 {
        created = e.call(CREATE_COMBAT_GROUP, &args![manager]).u32();
        e.call(GROUP_COPY_TARGETS, &args![created, group]);
    }
    let group_total = typed_call!(FAMILY, 0x0096_8650, fn_00968650(e, Ptr::new(manager)));
    for group_index in 0..group_total {
        let other = e.call(0x0096_8670, &args![manager, group_index]).u32();
        if other == 0 || other == group || other == created {
            continue;
        }
        if !e.call(GROUP_IS_TARGET, &args![other, this]).bool() {
            continue;
        }
        let mut hostile_free = true;
        let mut all_clear = true;
        let other_total = e.call(GROUP_MEMBER_COUNT, &args![other]).u32();
        e.with_stack(0xe8, |e, frame| {
            let out = frame.addr() + 0x88;
            for other_index in 0..other_total {
                let candidate = e.call(GROUP_MEMBER_AT, &args![other, other_index]).u32();
                e.mem.set_u32(out, 0);
                if e.call(
                    GET_SHOULD_ATTACK_ACTOR,
                    &args![candidate, this, 0u32, out, 1u32],
                )
                .bool()
                {
                    hostile_free = false;
                    break;
                }
                if all_clear && free_members != 0 {
                    for member_index in 0..member_total {
                        let member = e.call(GROUP_MEMBER_AT, &args![group, member_index]).u32();
                        if member == e.global::<u32>(PLAYER_POINTER) || force_next_update(e, member)
                        {
                            continue;
                        }
                        if e.call(
                            GET_SHOULD_ATTACK_ACTOR,
                            &args![candidate, member, 0u32, out, 1u32],
                        )
                        .bool()
                            || e.call(
                                GET_SHOULD_ATTACK_ACTOR,
                                &args![member, candidate, 0u32, out, 1u32],
                            )
                            .bool()
                        {
                            all_clear = false;
                            break;
                        }
                    }
                }
            }
        });
        if !hostile_free {
            continue;
        }
        let mut nearest = 0u32;
        let mut nearest_distance: f32 = e.global(NEAREST_ACTOR_START);
        e.with_stack(0xe8, |e, frame| {
            let work = frame.addr() + 0x94;
            let difference = frame.addr() + 0x5c;
            let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            for word in 0..3 {
                let value = e.mem.u32(position + 4 * word);
                e.mem.set_u32(work + 4 * word, value);
            }
            if group != 0 {
                for member_index in 0..member_total {
                    let member = e.call(GROUP_MEMBER_AT, &args![group, member_index]).u32();
                    if all_clear
                        || force_next_update(e, member)
                        || member == e.global::<u32>(PLAYER_POINTER)
                    {
                        e.call(GROUP_REMOVE_TARGET, &args![other, member]);
                    } else if created != 0 {
                        e.call(GROUP_ADD_MEMBER, &args![created, member]);
                    }
                }
            } else {
                e.call(GROUP_REMOVE_TARGET, &args![other, this]);
            }
            let mut target_index = 0u32;
            while target_index < e.call(GROUP_TARGET_COUNT, &args![other]).u32() {
                let target = typed_call!(
                    FAMILY,
                    0x0096_8630,
                    fn_00968630(e, Ptr::new(other), target_index)
                );
                if target != 0
                    && force_next_update(e, target)
                    && !e.call(IS_ANGRY_WITH_PLAYER, &args![target]).bool()
                {
                    e.call(GROUP_REMOVE_TARGET, &args![other, target]);
                    target_index = target_index.wrapping_sub(1);
                    e.vcall(target, 0x434, &args![0u32]);
                }
                target_index = target_index.wrapping_add(1);
            }
            for other_index in 0..other_total {
                let candidate = e.call(GROUP_MEMBER_AT, &args![other, other_index]).u32();
                handled += 1;
                if group != 0 {
                    e.call(GROUP_REMOVE_TARGET, &args![group, candidate]);
                }
                if all_clear && created != 0 {
                    e.call(GROUP_REMOVE_TARGET, &args![created, candidate]);
                }
                let candidate_position = e.vcall(candidate, 0x1f4, &args![]).u32();
                e.call(POINT_SUBTRACT, &args![work, difference, candidate_position]);
                let distance = e.call(POINT_LENGTH, &args![difference]).f32();
                if distance < nearest_distance {
                    nearest = candidate;
                    nearest_distance = distance;
                }
                let mut current = entries;
                let mut previous = 0u32;
                while current != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, current))
                {
                    let item = node_item(e, current);
                    let mut remove = false;
                    if item == 0 {
                        remove = true;
                    } else if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item))
                        == candidate
                    {
                        e.call(ENTRY_DESTROY, &args![item, 1u32]);
                        remove = true;
                    }
                    if remove {
                        if previous != 0 {
                            let slot =
                                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                            e.call(LIST_REMOVE, &args![previous, slot]);
                            current = node_next(e, previous);
                        } else {
                            e.call(LIST_POP_FRONT, &args![current]);
                        }
                    } else {
                        previous = current;
                        current = node_next(e, current);
                    }
                }
            }
        });
        if nearest != 0 {
            let dialogue: u32 = e.global(COMBAT_DIALOGUE_MANAGER);
            e.call(
                START_DIALOGUE,
                &args![dialogue, nearest, this, 2u32, 0xbu32, 1u32, 0u32],
            );
        }
    }
    if group != 0 && handled != 0 {
        let mut member_index = 0u32;
        while member_index < e.call(GROUP_MEMBER_COUNT, &args![group]).u32() {
            let member = e.call(GROUP_MEMBER_AT, &args![group, member_index]).u32();
            if member != 0 && e.vcall(member, 0x428, &args![]).u32() != 0 {
                let target = e.vcall(member, 0x428, &args![]).u32();
                e.call(SET_BYTE_AT_0X125, &args![target]);
            }
            member_index += 1;
        }
        while e.call(GROUP_TARGET_COUNT, &args![group]).u32() != 0 {
            let target = typed_call!(FAMILY, 0x0096_8630, fn_00968630(e, Ptr::new(group), 0));
            e.call(GROUP_REMOVE_TARGET, &args![group, target]);
        }
    }
    let mut node = e
        .call(PROCESS_LISTS_ACTOR_NODE, &args![PROCESS_LISTS])
        .u32();
    while node != 0 {
        let actor = node_item(e, node);
        if actor != 0 {
            let package = e.call(GET_CURRENT_PACKAGE, &args![actor]).u32();
            if package != 0 {
                let the_player = e.global::<u32>(PLAYER_POINTER);
                match e.call(PACKAGE_TYPE, &args![package]).i32() {
                    0x18 => {
                        e.call(PACKAGE_0X18_UPDATE, &args![package, the_player]);
                        e.call(EVALUATE_PACKAGE, &args![actor, 0u32, 0u32]);
                    }
                    0x16 => {
                        e.call(PACKAGE_0X16_UPDATE, &args![package, the_player]);
                        e.call(EVALUATE_PACKAGE, &args![actor, 0u32, 0u32]);
                    }
                    0x0a => {
                        e.call(EVALUATE_PACKAGE, &args![actor, 0u32, 0u32]);
                    }
                    _ => {}
                }
            }
        }
        node = node_next(e, node);
    }
    e.set(this, PlayerCharacter::bPlayerInCombat, 0);
    let mut node = entries;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            let actor = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            if actor != 0 {
                e.call(HANDLE_ENTRY, &args![actor, item]);
            }
        }
        node = node_next(e, node);
    }
    if created != 0 {
        let created_total = e.call(GROUP_MEMBER_COUNT, &args![created]).u32();
        for created_index in 0..created_total {
            let member = e
                .call(GROUP_MEMBER_AT, &args![created, created_index])
                .u32();
            e.vcall(member, 0x3fc, &args![created]);
            e.call(GROUP_METHOD_9869A0, &args![group, member]);
        }
    }
    handled
}

// Typed from 00968630
/// The actor of target `index` of a combat group.
pub fn fn_00968630(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let target = typed_call!(FAMILY, 0x0096_a2b0, fn_0096a2b0(e, this.byte_add(8), index));
    e.mem.u32(target.addr())
}

// Typed from 00968650
/// The 16-bit word at +0xa of the object.
pub fn fn_00968650(e: &mut Engine, this: Ptr) -> u32 {
    e.call(WORD_AT_0XA, &args![this]).u32()
}

// Typed from 00968690
/// The reference's position moved ahead by its character controller's linear
/// velocity times `time`, written to `result`, which is returned.
pub fn fn_00968690(e: &mut Engine, this: Ptr, result: Ptr, time: f32) -> Ptr {
    let position = e.call(POSITION_OF, &args![this]).u32();
    e.with_stack(0x28, |e, frame| {
        let velocity = frame.addr() + 0x10;
        let scaled = frame.addr() + 4;
        let sum = frame.addr() + 0x1c;
        for word in 0..3 {
            let value = e.mem.u32(position + 4 * word);
            e.mem.set_u32(sum + 4 * word, value);
        }
        if f64::from(time) > e.global::<f64>(DOUBLE_ZERO) {
            let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
            if controller != 0 {
                let controller = e.call(GET_CHAR_CONTROLLER, &args![this]).u32();
                e.call(CONTROLLER_LINEAR_VELOCITY, &args![controller, velocity]);
                let scaled_vector = e.call(VECTOR_SCALE, &args![velocity, scaled, time]).u32();
                e.call(VECTOR_ADD, &args![sum, scaled_vector]);
            }
        }
        for word in 0..3 {
            let value = e.mem.u32(sum + 4 * word);
            e.mem.set_u32(result.addr() + 4 * word, value);
        }
    });
    result
}

// Typed from 009687b0
/// `PlayerCharacter::AddRockItAmmo` (Xbox PDB).
pub fn player_character_add_rock_it_ammo(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    form: u32,
    extra: u32,
    number: i32,
) {
    let array = this.addr() + 0xdf4;
    let mut added = false;
    let mut index = 0u32;
    while !added && index < array_count(e, array) {
        let item = array_item(e, array, index);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == form {
            let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            let default_extras = !(list != 0 && {
                let first = node_item(e, list);
                first != 0
                    && !e
                        .call(EXTRA_IS_DEFAULT_FOR_CONTAINER, &args![first, 0u32])
                        .bool()
            });
            if extra == 0 {
                if default_extras {
                    let total = item_number(e, item).wrapping_add(number as u32);
                    e.call(SET_NUMBER, &args![item, total]);
                    added = true;
                }
            } else {
                let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                while !added && node != 0 && node_item(e, node) != 0 {
                    let held = node_item(e, node);
                    let differs = e
                        .call(
                            EXTRA_COMPARE_LIST_FOR_CONTAINER,
                            &args![held, extra, 1u32, 0u32],
                        )
                        .bool()
                        || e.call(
                            EXTRA_COMPARE_LIST_FOR_CONTAINER,
                            &args![extra, held, 1u32, 0u32],
                        )
                        .bool();
                    if !differs {
                        let total = item_number(e, item).wrapping_add(number as u32);
                        e.call(SET_NUMBER, &args![item, total]);
                        let held_number = e.call(EXTRA_GET_COUNT, &args![held]).u16() as i16 as i32;
                        e.call(
                            EXTRA_SET_COUNT,
                            &args![held, held_number.wrapping_add(number)],
                        );
                        added = true;
                    }
                    node = node_next(e, node);
                }
                if !added
                    && e.call(EXTRA_IS_DEFAULT_FOR_CONTAINER, &args![extra, 0u32])
                        .bool()
                    && default_extras
                {
                    let copy = new_extra_copy(e, extra, (number & 0xffff) as u32);
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item)) == 0 {
                        let node = new_object(e, 8, LIST_NODE_CONSTRUCT);
                        e.mem.set_u32(item, node);
                    }
                    add_extra_to_item(e, item, copy);
                    let total = item_number(e, item).wrapping_add(number as u32);
                    e.call(SET_NUMBER, &args![item, total]);
                    added = true;
                }
            }
        }
        index += 1;
    }
    if !added {
        let item = new_item_change(e, form, number as u32);
        if extra != 0 {
            let copy = new_extra_copy(e, extra, (number & 0xffff) as u32);
            add_extra_to_item(e, item, copy);
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            e.call(ARRAY_APPEND, &args![array, slot]);
        });
    }
    let weight = form_weight(e, this, form);
    let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
    e.set(
        this,
        PlayerCharacter::fRockItLauncherAmmoWeight,
        to_float(weight * f64::from(number) + f64::from(old)),
    );
}

// Typed from 00968be0
/// `PlayerCharacter::RemoveRockItAmmo` (Xbox PDB).
pub fn player_character_remove_rock_it_ammo(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    form: u32,
    extra: u32,
    number: i32,
    keep: u8,
) -> u32 {
    let array = this.addr() + 0xdf4;
    let mut done = false;
    let mut taken = 0u32;
    let mut remaining = number;
    let mut index = 0u32;
    while !done && index < array_count(e, array) {
        let item = array_item(e, array, index);
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) == form {
            if extra == 0 {
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                if list == 0 || node_item(e, list) == 0 {
                    if keep != 0 {
                        taken = new_item_change(e, form, remaining as u32);
                    }
                    let held = item_number(e, item) as i32;
                    if remaining >= held {
                        e.call(ARRAY_REMOVE, &args![array, index, 1u32]);
                    } else {
                        e.call(SET_NUMBER, &args![item, (held - remaining) as u32]);
                    }
                    done = true;
                }
            } else {
                let mut node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                while !done && node != 0 && node_item(e, node) != 0 {
                    if node_item(e, node) == extra {
                        let held = e.call(EXTRA_GET_COUNT, &args![extra]).u16() as i16 as i32;
                        let whole = held <= number;
                        if whole {
                            remaining = held;
                        }
                        if keep != 0 {
                            let mut moved = extra;
                            taken = new_item_change(e, form, remaining as u32);
                            if !whole {
                                moved = new_extra_copy(e, extra, (remaining & 0xffff) as u32);
                            }
                            add_extra_to_item(e, taken, moved);
                        }
                        if !whole {
                            e.call(EXTRA_SET_COUNT, &args![extra, (held - number) as u32]);
                        } else {
                            let list =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                            if list != 0 {
                                e.with_stack(4, |e, slot| {
                                    e.mem.set_u32(slot.addr(), extra);
                                    e.call(LIST_REMOVE, &args![list, slot]);
                                });
                            }
                            if keep == 0 {
                                e.vcall(extra, 0, &args![1u32]);
                            }
                        }
                        let held = item_number(e, item) as i32;
                        if remaining >= held {
                            e.call(ARRAY_REMOVE, &args![array, index, 1u32]);
                        } else {
                            e.call(SET_NUMBER, &args![item, (held - remaining) as u32]);
                        }
                        done = true;
                    }
                    node = node_next(e, node);
                }
            }
        }
        index += 1;
    }
    let weight = form_weight(e, this, form);
    let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
    e.set(
        this,
        PlayerCharacter::fRockItLauncherAmmoWeight,
        to_float(f64::from(old) - weight * f64::from(remaining)),
    );
    taken
}

// Typed from 00968f90
/// Takes one unit of a randomly chosen entry out of the RockIt launcher
/// ammunition list and returns the `ItemChange` it made; 0 when the list is
/// empty.
pub fn fn_00968f90(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let array = this.addr() + 0xdf4;
    if e.call(ARRAY_IS_EMPTY, &args![array]).bool() {
        return 0;
    }
    let random = e.call(RANDOM, &args![]).u32();
    let count = array_count(e, array);
    let item = array_item(e, array, random % count);
    let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
    let extra = if list != 0 { node_item(e, list) } else { 0 };
    let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
    typed_call!(
        FAMILY,
        0x0096_8be0,
        player_character_remove_rock_it_ammo(e, this, form, extra, 1, 1)
    )
}

// Typed from 00969040
/// `PlayerCharacter::GetNumRockItAmmo` (Xbox PDB): the sum of the numbers of
/// the entries.
pub fn player_character_get_num_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let array = this.addr() + 0xdf4;
    let mut total = 0u32;
    let mut index = 0;
    while index < array_count(e, array) {
        let item = array_item(e, array, index);
        total = total.wrapping_add(item_number(e, item));
        index += 1;
    }
    total
}

// Typed from 009690a0
/// `PlayerCharacter::ClearRockItAmmo` (Xbox PDB).
pub fn player_character_clear_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let array = this.addr() + 0xdf4;
    let mut index = 0;
    while index < array_count(e, array) {
        let item = array_item(e, array, index);
        e.call(ITEM_CHANGE_DELETE_ALL_EXTRA, &args![item]);
        index += 1;
    }
    e.call(ARRAY_CLEAR, &args![array, 1u32]);
    typed_call!(
        FAMILY,
        0x0096_9110,
        player_character_reset_rock_it_ammo_weight(e, this, 0)
    );
}

// Typed from 00969110
/// `PlayerCharacter::ResetRockItAmmoWeight` (Xbox PDB).
pub fn player_character_reset_rock_it_ammo_weight(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    recompute: u8,
) {
    e.set(this, PlayerCharacter::fRockItLauncherAmmoWeight, 0.0);
    if recompute != 0 {
        let array = this.addr() + 0xdf4;
        let mut index = 0;
        while index < array_count(e, array) {
            let item = array_item(e, array, index);
            let form = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item));
            let weight = form_weight(e, this, form);
            let number = item_number(e, item) as i32;
            let old = e.get(this, PlayerCharacter::fRockItLauncherAmmoWeight);
            e.set(
                this,
                PlayerCharacter::fRockItLauncherAmmoWeight,
                to_float(f64::from(number) * weight + f64::from(old)),
            );
            index += 1;
        }
    }
}

// Typed from 009691d0
/// `PlayerCharacter::ReturnRockItAmmo` (Xbox PDB).
pub fn player_character_return_rock_it_ammo(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let array = this.addr() + 0xdf4;
    let inventory = e.call(GET_INVENTORY_CHANGES, &args![player(e)]).u32();
    let mut index = 0;
    while inventory != 0 && index < array_count(e, array) {
        let item = array_item(e, array, index);
        e.call(INVENTORY_ADD_ITEM_CHANGE, &args![inventory, item, 1u32]);
        index += 1;
    }
    e.call(ARRAY_CLEAR, &args![array, 1u32]);
    typed_call!(
        FAMILY,
        0x0096_9110,
        player_character_reset_rock_it_ammo_weight(e, this, 0)
    );
}

/// The package set-up the two package starters share.
fn build_package(e: &mut Engine, kind: u32, word: u32, this: u32, reference: u32) -> u32 {
    let package = e.call(CREATE_PACKAGE, &args![kind]).u32();
    e.call(PACKAGE_SET_FLAG_2, &args![package, 1u32]);
    e.call(PACKAGE_SET_FLAG_4, &args![package, 1u32]);
    let location = new_object(e, 0xc, PACKAGE_LOCATION_CONSTRUCTOR);
    e.call(PACKAGE_LOCATION_METHOD_67F140, &args![location, 0u32]);
    e.call(SET_LOC_REFERENCE, &args![location, this]);
    e.call(SET_PACKAGE_LOCATION, &args![package, location]);
    if location != 0 {
        e.call(PACKAGE_LOCATION_DESTRUCTOR, &args![location, 1u32]);
    }
    let target = new_object(e, 0x10, PACKAGE_TARGET_CONSTRUCTOR);
    e.call(SET_PACKAGE_TARGET, &args![package, target]);
    if target != 0 {
        e.call(PACKAGE_TARGET_DESTRUCTOR, &args![target, 1u32]);
    }
    e.call(SET_PACKAGE_WORD_AT_0X18, &args![package, word]);
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    e.call(SET_TARG_TYPE, &args![object, 0u32]);
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    e.call(SET_TARG_REFERENCE, &args![object, reference]);
    let object = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, package));
    e.call(SET_TARGET_WORD_AT_8, &args![object, 0u32]);
    package
}

// Typed from 00969260
/// Starts a package of type 0x25 on the player.
pub fn fn_00969260(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    reference: u32,
    first: u32,
    third: u32,
    second: u8,
) {
    let queued = e
        .call(
            PROCESS_LISTS_QUEUE_TARGET,
            &args![PROCESS_LISTS, player(e), 0u32],
        )
        .u32();
    e.set(this, PlayerCharacter::field_01fc, queued);
    e.call(PLAYER_SET_MODE_5CC7A0, &args![this, 1u32]);
    e.call(FORCE_TEMP_3RD_PERSON, &args![this, 1u32]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x210, &args![0u32, this]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x644, &args![0u32]);
    let package = build_package(e, 0x25, 0x1d, this.addr(), reference);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(process, 0x28, &args![]);
    e.vcall(this.addr(), 0x370, &args![1u32]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x540, &args![first, u32::from(second), third]);
    e.vcall(this.addr(), 0x2f4, &args![package, 0u32, 1u32]);
    e.call(REFERENCE_AFTER_PACKAGE, &args![reference]);
}

// Typed from 009694d0
/// Starts a package of type 0x26 on the player for `reference` unless
/// `008a8170` says the reference is ruled out.
pub fn fn_009694d0(e: &mut Engine, this: Ptr<PlayerCharacter>, reference: u32) {
    if e.call(REFERENCE_EARLY_OUT_TEST, &args![reference]).bool() {
        return;
    }
    e.call(PLAYER_SET_MODE_5CC7A0, &args![this, 1u32]);
    e.call(FORCE_TEMP_3RD_PERSON, &args![this, 1u32]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x210, &args![0u32, this]);
    let process = e.get(this, PlayerCharacter::pProcess).addr();
    e.vcall(process, 0x644, &args![0u32]);
    let package = build_package(e, 0x26, 0x2f, this.addr(), reference);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
    e.vcall(process, 0x28, &args![]);
    e.vcall(this.addr(), 0x2f4, &args![package, 0u32, 1u32]);
}

/// Whether the player's current package has the type `kind`.
fn current_package_is(e: &mut Engine, this: Ptr<PlayerCharacter>, kind: i32) -> bool {
    if e.call(PLAYER_ANY_FLAG, &args![this]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        let package = e.vcall(process, 0x22c, &args![]).u32();
        if package != 0 && e.call(PACKAGE_TYPE, &args![package]).i32() == kind {
            return true;
        }
    }
    false
}

// Typed from 00969700
/// Whether the player's current package is of type 0x25.
pub fn fn_00969700(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    current_package_is(e, this, 0x25)
}

// Typed from 00969760
/// Whether the player's current package is of type 0x26.
pub fn fn_00969760(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    current_package_is(e, this, 0x26)
}

// Typed from 009697c0
/// Sets the toddler byte at +0x7c6.
pub fn fn_009697c0(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    if e.get(this, PlayerCharacter::bIsToddler) == value {
        return;
    }
    e.set(this, PlayerCharacter::bIsToddler, value);
    let text = e.call(SETTING_STRING, &args![SETTING_TODDLER_TEXT]).u32();
    let text = e.call(PASS_THROUGH, &args![text, 0u32]).u32();
    let animation = e.call(PLAYER_GET_ANIMATION, &args![this, 1u32]).u32();
    e.call(PLAYER_PLAY_NAMED, &args![this, 0u32, animation, text, 0u32]);
}

// Typed from 00969820
/// Sets the young byte at +0x7c5.
pub fn fn_00969820(e: &mut Engine, this: Ptr<PlayerCharacter>, value: u8) {
    if e.get(this, PlayerCharacter::bIsYoung) == value {
        return;
    }
    e.set(this, PlayerCharacter::bIsYoung, value);
    e.call(ACTOR_REFRESH_8B78C0, &args![this, 0u32]);
    e.call(ACTOR_REFRESH_8D3FA0, &args![this]);
}

// Typed from 00969860
/// Whether the object at +0x224 exists and has a non-zero word at +0x94.
pub fn fn_00969860(e: &mut Engine, this: Ptr<PlayerCharacter>) -> bool {
    let object = e.get(this, PlayerCharacter::field_0224);
    !object.is_null() && e.mem.u32(object.addr() + 0x94) != 0
}

// Typed from 009698a0
/// The lookup of the closest audio marker's word at +0x24.
pub fn fn_009698a0(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let cached = e.get(this, PlayerCharacter::pClosestAudioMarkerInfo);
    if !cached.is_null() && e.mem.u32(cached.addr() + 4) != 0 {
        let info = e.mem.u32(cached.addr() + 4);
        return typed_call!(FAMILY, 0x0096_9910, fn_00969910(e, Ptr::new(info)));
    }
    let closest = Ptr::<()>::new(typed_call!(FAMILY, 0x0096_9930, fn_00969930(e, this)));
    if !closest.is_null() && e.mem.u32(closest.addr() + 4) != 0 {
        let info = e.mem.u32(closest.addr() + 4);
        return typed_call!(FAMILY, 0x0096_9910, fn_00969910(e, Ptr::new(info)));
    }
    0
}

// Typed from 00969910
/// The lookup of the word at +0x24 of the object.
pub fn fn_00969910(e: &mut Engine, this: Ptr) -> u32 {
    let word = e.mem.u32(this.addr() + 0x24);
    e.call(AUDIO_MARKER_LOOKUP, &args![word]).u32()
}

// Typed from 00969930
/// The closest audio marker (cached at +0x7dc).
pub fn fn_00969930(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u32 {
    let cached = e.get(this, PlayerCharacter::pClosestAudioMarkerInfo);
    if !cached.is_null() {
        return cached.addr();
    }
    let head = this.addr() + 0x7d4;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, head)) {
        return 0;
    }
    let mut best = 0u32;
    let mut best_distance: f32 = e.global(NEAREST_MARKER_START);
    let mut best_inside = false;
    let mut node = head;
    while node != 0 && node_item(e, node) != 0 {
        let marker = node_item(e, node);
        node = node_next(e, node);
        let reference = e.mem.u32(marker);
        if reference == 0 {
            continue;
        }
        let jip_position = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
            match e.site(0x0096_99c5, &[reference]) {
                Some(0) => continue,
                answer => answer,
            }
        } else {
            None
        };
        let (distance, radius) = e.with_stack(0x40, |e, frame| {
            let work = frame.addr() + 0x1c;
            let difference = frame.addr() + 0x10;
            let position = match jip_position {
                Some(position) => position,
                None => e.vcall(reference, 0x1f4, &args![]).u32(),
            };
            for word in 0..3 {
                let value = e.mem.u32(position + 4 * word);
                e.mem.set_u32(work + 4 * word, value);
            }
            let mine = e.vcall(this.addr(), 0x1f4, &args![]).u32();
            e.call(POINT_SUBTRACT, &args![work, difference, mine]);
            let distance = e.call(POINT_LENGTH_SQUARED, &args![difference]).f32();
            let radius = e.call(REFERENCE_RADIUS, &args![reference]).f32();
            (distance, radius)
        });
        let inside = f64::from(distance) < f64::from(radius) * f64::from(radius);
        if best_distance > distance {
            if !best_inside {
                best_distance = distance;
                best = marker;
                best_inside = inside;
            }
        } else if inside && !best_inside {
            best_distance = distance;
            best = marker;
            best_inside = inside;
        }
    }
    e.set(
        this,
        PlayerCharacter::pClosestAudioMarkerInfo,
        Ptr::new(best),
    );
    best
}

// Typed from 00969ac0
/// Sets the timer flag byte.
pub fn fn_00969ac0(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_ACTIVE_FLAG, 1u8);
}

// Typed from 00969ae0
/// Clears the timer flag byte.
pub fn fn_00969ae0(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_ACTIVE_FLAG, 0u8);
}

// Typed from 00969b00
/// Clears the timer's start second.
pub fn fn_00969b00(e: &mut Engine, _this: Ptr) {
    e.set_global(TIMER_START_SECONDS, 0u32);
}

// Typed from 00969b20
/// Stores the current time in whole seconds as the timer's start second.
pub fn fn_00969b20(e: &mut Engine, _this: Ptr) {
    let milliseconds = e.call(TIME_IMPORT, &args![]).u32();
    e.set_global(TIMER_START_SECONDS, milliseconds / 1000);
}

// Typed from 00969b40
/// The seconds left on the timer.
pub fn fn_00969b40(e: &mut Engine, _this: Ptr) -> i32 {
    let at = e
        .call(SETTING_INT_POINTER, &args![SETTING_TIMER_SECONDS])
        .u32();
    let length = e.mem.u32(at);
    let started = e.global::<u32>(TIMER_START_SECONDS);
    let milliseconds = e.call(TIME_IMPORT, &args![]).u32();
    started
        .wrapping_add(length)
        .wrapping_sub(milliseconds / 1000) as i32
}

// Typed from 00969b80
/// Whether the timer is running with time left.
pub fn fn_00969b80(e: &mut Engine, this: Ptr) -> bool {
    if e.global::<u8>(TIMER_ACTIVE_FLAG) != 0
        && typed_call!(FAMILY, 0x0096_9b40, fn_00969b40(e, this)) > 0
    {
        return true;
    }
    typed_call!(FAMILY, 0x0096_9b00, fn_00969b00(e, this));
    typed_call!(FAMILY, 0x0096_9ae0, fn_00969ae0(e, this));
    false
}

// Typed from 00969bc0
/// Adds the caravan card `card` to the player's inactive caravan card list
/// unless either list holds it already. Always true.
pub fn fn_00969bc0(e: &mut Engine, this: Ptr<PlayerCharacter>, card: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), card);
        let inactive = e
            .get(this, PlayerCharacter::pInactiveListofCaravanCards)
            .addr();
        let active = e
            .get(this, PlayerCharacter::pActiveListofCaravanCards)
            .addr();
        if !e.call(LIST_CONTAINS, &args![inactive, slot]).bool()
            && !e.call(LIST_CONTAINS, &args![active, slot]).bool()
        {
            e.call(SET_CARD_FLAG, &args![card, 0u32]);
            let inactive = e
                .get(this, PlayerCharacter::pInactiveListofCaravanCards)
                .addr();
            e.call(LIST_ADD, &args![inactive, slot]);
        }
    });
    true
}

/// The limit of a hardcore need: its setting times the time scale over the
/// divisor.
fn hardcore_limit(e: &mut Engine, setting: u32, time_scale: f32, divisor: f64) -> f32 {
    let value = setting_float(e, setting);
    to_float(f64::from(value) * f64::from(time_scale) / divisor)
}

// Typed from 00969c30
/// `PlayerCharacter::UpdateHardcoreMode` (Xbox PDB).
pub fn player_character_update_hardcore_mode(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    let the_player = player(e);
    let jip_answer = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0096_9c41, &[the_player.addr()])
    } else {
        None
    };
    let in_state = match jip_answer {
        Some(answer) => answer & 0xff != 0,
        None => e.call(PLAYER_IS_IN_STATE, &args![the_player, 4u32]).bool(),
    };
    if in_state {
        return;
    }
    let time_scale = e.call(CALENDAR_GET_TIME_SCALE, &args![CALENDAR]).f32();
    let divisor: f64 = e.global(HARDCORE_DIVISOR);
    let limit_49 = hardcore_limit(e, SETTING_LIMIT_49, time_scale, divisor);
    let limit_4b = hardcore_limit(e, SETTING_LIMIT_4B, time_scale, divisor);
    let limit_4a = hardcore_limit(e, SETTING_LIMIT_4A, time_scale, divisor);
    let now = e.call(CALENDAR_GET_VALUE, &args![CALENDAR]).f32();
    e.set_global(NOW_VALUE_4B, now);
    let now: f32 = e.global(NOW_VALUE_4B);
    e.set_global(NOW_VALUE_4A, now);
    let now: f32 = e.global(NOW_VALUE_4A);
    e.set_global(NOW_VALUE_49, now);
    if f64::from(e.global::<f32>(LAST_VALUE_49)) == e.global::<f64>(DOUBLE_ZERO)
        || typed_call!(FAMILY, 0x0096_9e70, fn_00969e70(e, this)) != 0
    {
        let value: f32 = e.global(NOW_VALUE_49);
        e.set_global(LAST_VALUE_49, value);
        let value: f32 = e.global(NOW_VALUE_4A);
        e.set_global(LAST_VALUE_4A, value);
        let value: f32 = e.global(NOW_VALUE_4B);
        e.set_global(LAST_VALUE_4B, value);
        e.call(PLAYER_RESET_NEEDS, &args![this, 0u32]);
    }
    let passed_49 = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_49)) - f64::from(e.global::<f32>(LAST_VALUE_49)),
    );
    let passed_4a = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_4A)) - f64::from(e.global::<f32>(LAST_VALUE_4A)),
    );
    let passed_4b = to_float(
        f64::from(e.global::<f32>(NOW_VALUE_4B)) - f64::from(e.global::<f32>(LAST_VALUE_4B)),
    );
    if limit_49 <= passed_49 {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![f64::from(passed_49) / f64::from(limit_49)],
            )
            .i32();
        e.vcall(this.addr(), 0x3b0, &args![0x49u32, times, 0u32]);
        let value = e.call(CALENDAR_GET_VALUE, &args![CALENDAR]).f32();
        e.set_global(NOW_VALUE_49, value);
        let value: f32 = e.global(NOW_VALUE_49);
        e.set_global(LAST_VALUE_49, value);
    }
    if limit_4b <= passed_4b {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![f64::from(passed_4b) / f64::from(limit_4b)],
            )
            .i32();
        if !e.call(PLAYER_NEEDS_TEST, &args![the_player]).bool() {
            e.vcall(this.addr(), 0x3b0, &args![0x4bu32, times, 0u32]);
        }
        let value = e.call(CALENDAR_GET_VALUE, &args![CALENDAR]).f32();
        e.set_global(NOW_VALUE_4B, value);
        let value: f32 = e.global(NOW_VALUE_4B);
        e.set_global(LAST_VALUE_4B, value);
    }
    if limit_4a <= passed_4a {
        let times = e
            .call(
                FLOAT_TO_INT,
                &args![f64::from(passed_4a) / f64::from(limit_4a)],
            )
            .i32();
        e.vcall(this.addr(), 0x3b0, &args![0x4au32, times, 0u32]);
        let value = e.call(CALENDAR_GET_VALUE, &args![CALENDAR]).f32();
        e.set_global(NOW_VALUE_4A, value);
        let value: f32 = e.global(NOW_VALUE_4A);
        e.set_global(LAST_VALUE_4A, value);
    }
}

// Typed from 00969e70
/// The byte `bResetHardcoreTimers` at +0xe39.
pub fn fn_00969e70(e: &mut Engine, this: Ptr<PlayerCharacter>) -> u8 {
    e.get(this, PlayerCharacter::bResetHardcoreTimers)
}

// Typed from 00969e90
/// `PlayerCharacter::SetHardcore` (Xbox PDB).
pub fn player_character_set_hardcore(
    e: &mut Engine,
    this: Ptr<PlayerCharacter>,
    mode: u32,
    keep: u8,
) {
    let list = e.call(EXTRA_LIST_OF_REFERENCE, &args![this]).u32();
    let extra = e.call(EXTRA_GET_TYPE_0X15, &args![list]).u32();
    if extra != 0 {
        e.call(RESET_TYPE_0X15, &args![extra]);
    }
    if mode == 0 && keep == 0 {
        e.call(CLEAR_BYTE_AT_0XE38, &args![this]);
        if !e.call(GLOBAL_FLAG_7D6E60, &args![]).bool() {
            for value in [0x49u32, 0x4b, 0x4a] {
                let current = e.vcall(this.addr() + 0xa4, 0xc, &args![value]).f32();
                e.vcall(this.addr(), 0x3a4, &args![value, -current, 0u32]);
            }
        }
    }
    e.set(this, PlayerCharacter::eHardcoreSetting, mode);
}

/// Shows the message of the setting object `setting`.
fn show_message(e: &mut Engine, setting: u32) {
    let text = e.call(SETTING_STRING, &args![setting]).u32();
    let time: f32 = e.global(MESSAGE_TIME);
    e.call(
        SHOW_MESSAGE,
        &args![text, 0u32, MESSAGE_ICON, 0u32, time, 0u32],
    );
}

// Typed from 00969fa0
/// The player's sleep/wait request.
pub fn fn_00969fa0(e: &mut Engine, this: Ptr<PlayerCharacter>) {
    if e.vcall(this.addr(), 0x448, &args![]).bool() {
        show_message(e, MESSAGE_FIRST);
        return;
    }
    if e.call(SLEEP_TEST_953C80, &args![this]).bool() {
        show_message(e, MESSAGE_SECOND);
        return;
    }
    let distance: f32 = e.global(SLEEP_TEST_DISTANCE);
    let place = e.call(ACTOR_PROCESS_OF_THIS, &args![this]).u32();
    let position = e.vcall(this.addr(), 0x1f4, &args![]).u32();
    if e.call(SLEEP_TEST_885520, &args![this, position, place, distance])
        .bool()
    {
        show_message(e, MESSAGE_THIRD);
        return;
    }
    let the_player = player(e);
    let interior = e.call(REFERENCE_IS_INTERIOR, &args![the_player]).u8();
    if e.call(
        PROCESS_LISTS_TEST_9764A0,
        &args![PROCESS_LISTS, u32::from(interior)],
    )
    .bool()
    {
        show_message(e, MESSAGE_FOURTH);
        return;
    }
    let controller = e.call(GET_CHAR_CONTROLLER, &args![the_player]).u32();
    if e.call(CONTROLLER_STATE, &args![controller]).u32() == 1 {
        show_message(e, MESSAGE_FIFTH);
        return;
    }
    let controller = e.call(GET_CHAR_CONTROLLER, &args![the_player]).u32();
    if e.call(CONTROLLER_STATE, &args![controller]).u32() == 2 {
        show_message(e, MESSAGE_FIFTH);
        return;
    }
    let cell = e.call(ACTOR_PROCESS_OF_THIS, &args![the_player]).u32();
    if e.call(CELL_TEST_5444C0, &args![cell]).bool()
        || !e.call(SLEEP_TEST_944360, &args![the_player]).bool()
    {
        show_message(e, MESSAGE_SIXTH);
        return;
    }
    if e.call(FURNITURE_TEST_5098E0, &args![PROCESS_LISTS]).bool() {
        show_message(e, MESSAGE_SEVENTH);
        return;
    }
    if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, this));
        if e.vcall(process, 0x764, &args![]).f64() != 0.0 {
            show_message(e, MESSAGE_SEVENTH);
            return;
        }
    }
    if e.call(MAGIC_TEST_822E00, &args![the_player.addr() + 0x94])
        .bool()
    {
        show_message(e, MESSAGE_EIGHTH);
        return;
    }
    e.call(CREATE_SLEEP_MENU, &args![1u32]);
}

// Typed from 0096a280
/// Constructor: runs the base initialiser `0096a390(size)` and installs the
/// vtable `0108b474`.
pub fn fn_0096a280(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a390, fn_0096a390(e, this, size));
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 0096a2b0
/// The address of element `index` of a `BSSimpleArray` of 0x68-byte elements.
pub fn fn_0096a2b0(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    Ptr::new(typed_call!(
        FAMILY,
        0x0096_a330,
        fn_0096a330(e, this, index)
    ))
}

// Typed from 0096a2d0
/// Constructor of a two-word object: clears both words.
pub fn fn_0096a2d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 0096a300
/// `NiTMap<unsigned_int_unsigned_char>::_scalar_deleting_destructor_` (Xbox
/// PDB).
pub fn fn_0096a300(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a4b0, fn_0096a4b0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 0096a330
/// The address of element `index` of an array of 0x68-byte elements whose
/// buffer is the word at +4.
pub fn fn_0096a330(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(0x68)
        .wrapping_add(e.mem.u32(this.addr() + 4))
}

// Typed from 0096a350
/// The 16-bit word at +4 of the object.
pub fn fn_0096a350(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(this.addr() + 4))
}

// Typed from 0096a370
/// The address of element `index` of an array of 0x30-byte elements whose
/// buffer is the word at +0.
pub fn fn_0096a370(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(0x30)
        .wrapping_add(e.mem.u32(this.addr()))
}

// Typed from 0096a390
/// Initialiser of the hash table base.
pub fn fn_0096a390(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), HASH_TABLE_VTABLE);
    e.mem.set_u32(this.addr() + 4, size);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let bytes = size << 2;
    let buckets = e.call(ALLOCATE_BYTES, &args![bytes]).u32();
    e.mem.set_u32(this.addr() + 8, buckets);
    e.call(FILL_MEMORY, &args![buckets, 0u32, bytes]);
    this
}

// Typed from 0096a400
/// Advances a hash table iterator.
pub fn fn_0096a400(e: &mut Engine, this: Ptr, position: Ptr, key: Ptr, value: Ptr) {
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u32(item + 4);
    e.mem.set_u32(key.addr(), item_key);
    let item_value = e.mem.u8(item + 8);
    e.mem.set_u8(value.addr(), item_value);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let mut bucket = e.vcall(this.addr(), 4, &args![item_key]).u32();
    let count = e.mem.u32(this.addr() + 4);
    loop {
        bucket = bucket.wrapping_add(1);
        if bucket >= count {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let buckets = e.mem.u32(this.addr() + 8);
        let first = e.mem.u32(buckets + bucket * 4);
        if first != 0 {
            e.mem.set_u32(position.addr(), first);
            return;
        }
    }
}

// Typed from 0096a4b0
/// Destructor of the map class whose vtable is `0108b474`.
pub fn fn_0096a4b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(HASH_TABLE_EMPTY, &args![this]);
    typed_call!(FAMILY, 0x0096_a510, fn_0096a510(e, this));
}

// Typed from 0096a510
/// Destructor of the hash table base.
pub fn fn_0096a510(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), HASH_TABLE_VTABLE);
    e.call(HASH_TABLE_EMPTY, &args![this]);
    let buckets = e.mem.u32(this.addr() + 8);
    e.call(FREE_BYTES, &args![buckets]);
}

// Typed from 0096a540
/// Clears the item's byte at +8 and passes `item` to `006b8310` on the
/// sub-object at +0xc.
pub fn fn_0096a540(e: &mut Engine, this: Ptr, item: u32) {
    e.mem.set_u8(item.wrapping_add(8), 0);
    e.call(SUB_OBJECT_RELEASE, &args![this.addr() + 0xc, item]);
}

// Typed from 0096a570
/// Constructor of the `BSSimpleArray<ItemChange *>` (vtable `0108b4b4`).
pub fn fn_0096a570(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_ARRAY_VTABLE);
    e.call(ARRAY_INITIALISE_SIZED, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0096a5a0
/// Destructor of the `BSSimpleArray<ItemChange *>`.
pub fn fn_0096a5a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ITEM_CHANGE_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 0096a5c0
/// Constructor of the `BSSimpleArray<TESAmmo *>` (vtable `0108b4c8`).
pub fn fn_0096a5c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), AMMO_ARRAY_VTABLE);
    e.call(ARRAY_INITIALISE_SIZED, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0096a5f0
/// Destructor of the `BSSimpleArray<TESAmmo *>`.
pub fn fn_0096a5f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), AMMO_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 0096a610
/// `SetAtGrow` on the array object, at the 16-bit index stored at +0xa.
pub fn fn_0096a610(e: &mut Engine, this: Ptr, value: u32) {
    let index = u32::from(e.mem.u16(this.addr() + 0xa));
    e.call(ARRAY_SET_AT_GROW, &args![this, index, value]);
}

// Typed from 0096a640
/// Constructor: runs `0096a7b0(first, second)` and installs vtable
/// `0108b4dc`.
pub fn fn_0096a640(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a7b0, fn_0096a7b0(e, this, first, second));
    e.mem.set_u32(this.addr(), TABLE_ARRAY_DERIVED_VTABLE);
    this
}

// Typed from 0096a670
/// `NiTMapBase<...>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a670(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a510, fn_0096a510(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 0096a6a0
/// `BSSimpleArray<ItemChange *>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a6a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a5a0, fn_0096a5a0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 0096a6d0
/// `BSSimpleArray<TESAmmo *>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn fn_0096a6d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0096_a5f0, fn_0096a5f0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 0096a7b0
/// Constructor of a fixed-capacity array.
#[allow(clippy::cast_possible_truncation)] // The exe keeps the capacity and the grow size as 16-bit words.
pub fn fn_0096a7b0(e: &mut Engine, this: Ptr, capacity: u32, grow: u32) -> Ptr {
    let capacity = capacity as u16;
    e.mem.set_u32(this.addr(), CAPACITY_ARRAY_VTABLE);
    e.mem.set_u16(this.addr() + 8, capacity);
    e.mem.set_u16(this.addr() + 0xe, grow as u16);
    e.mem.set_u16(this.addr() + 0xa, 0);
    e.mem.set_u16(this.addr() + 0xc, 0);
    if capacity > 0 {
        let buffer = e.call(ALLOCATE_WORDS, &args![u32::from(capacity)]).u32();
        e.mem.set_u32(this.addr() + 4, buffer);
    } else {
        e.mem.set_u32(this.addr() + 4, 0);
    }
    this
}
