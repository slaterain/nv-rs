//! The radio: its station and receiver lists, its periodic update, the Pip-Boy radio, the station
//! update that plays the responses, the save/load of the radio, and the `RadioConvTask`.
//!
//! The audio family runs on the main thread and on the media threads, so the row is
//! [`Threads::Both`](engine_core::typed::Threads) and the x87 maths is written over
//! [`Real`](crate::native::Real): it runs as `f32` on main and `f64` on the media threads, each
//! float store rounded as the exe rounds it.

use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, Engine};

// ---------------------------------------------------------------------------
// The radio's statics (`FalloutRadio`, Xbox PDB, has only statics). Which PDB
// static each address is is not confirmed; they are named by their use.

/// Set by `Shutdown`; every update stops while it is set.
const SHUTTING_DOWN: u32 = 0x011d_d436;
/// The station list (`BSSimpleList` of `FORadioStation *`, first node embedded).
const STATION_LIST: u32 = 0x011d_d554;
/// The receiver list (`BSSimpleList` of `FORadioReceiver *`).
const RECEIVER_LIST: u32 = 0x011d_d58c;
/// The list of stations already reported (references).
const DISCOVERED_LIST: u32 = 0x011d_d59c;
/// The time of the last periodic update.
const LAST_UPDATE: u32 = 0x011d_d424;
/// The setting with the periodic update interval.
const UPDATE_INTERVAL_SETTING: u32 = 0x011d_d5cc;
/// The timer object `00825c00` reads the time from.
const TIMER: u32 = 0x011f_6394;
/// A byte the update sets once the player's check (`00425fd0`) has passed.
const PLAYER_CHECK_SEEN: u32 = 0x011d_d435;
/// The queued and the current radio state flags.
const QUEUED_STATE: u32 = 0x011d_d438;
const RADIO_STATE: u32 = 0x011d_d43c;
/// The sound form the update looks up once (data handler `011c3f2c`).
const ATTENUATION_SOUND: u32 = 0x011d_d440;
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The Pip-Boy's current and lost stations.
const CURRENT_PIPBOY_STATION: u32 = 0x011d_d42c;
const LOST_PIPBOY_STATION: u32 = 0x011d_d430;
/// The other saved statics: a word, a byte and a string.
const SAVED_WORD: u32 = 0x011d_d428;
const SAVED_BYTE: u32 = 0x011d_d434;
const SAVED_STRING: u32 = 0x011d_d448;
/// A byte that suppresses the new-station message once.
const SKIP_DISCOVERY_MESSAGE: u32 = 0x011a_179c;
/// The setting `UpdateStations` scales signal strength with.
const SIGNAL_SETTING: u32 = 0x011d_d580;
/// The player (`PlayerCharacter *` global) and the task queue.
const PLAYER: u32 = 0x011d_ea3c;
const TASK_QUEUE: u32 = 0x0120_2d98;

/// List helpers: the add-at-head (address of the item), the removal (by the
/// item's address), the membership test, the clear and the destructor bodies
/// of a list, and the constructor of one.
const LIST_ADD_HEAD: u32 = 0x005a_e3d0;
const LIST_REMOVE: u32 = 0x0090_5330;
const LIST_CONTAINS: u32 = 0x005f_65d0;
const LIST_CLEAR: u32 = 0x0047_0470;
const LIST_DESTRUCTOR: u32 = 0x0046_ffb0;
const LIST_CONSTRUCTOR: u32 = 0x0096_a2d0;
/// The float list's clear and destructor bodies (`008373d0` builds one).
const FLOAT_LIST_CLEAR: u32 = 0x0083_7410;
const FLOAT_LIST_DESTRUCTOR: u32 = 0x0083_73f0;
/// `operator new` and `operator delete` (cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The deleting destructor of a `Conversation` (`this`, flags).
const CONVERSATION_DELETE: u32 = 0x0079_8450;
/// `Conversation::Conversation_ov2` (`this`, two references, topic).
const CONVERSATION_CONSTRUCT: u32 = 0x0083_b850;
/// `TESTopic::GetTopic` (cdecl: kind, word).
const GET_TOPIC: u32 = 0x0061_a2d0;
/// `BSSoundHandle` constructor, `Stop`, `Release`, `Play` and destructor.
const SOUND_HANDLE_CONSTRUCT: u32 = 0x0041_a250;
const SOUND_HANDLE_STOP: u32 = 0x00ad_88f0;
const SOUND_HANDLE_RELEASE: u32 = 0x00ad_8d10;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
/// A form's type byte.
const FORM_TYPE: u32 = 0x0040_1170;
/// The talking activator's radio station form (`this` = base form).
const RADIO_STATION_FORM: u32 = 0x004f_d3c0;
/// `BGSTalkingActivator::GetRadioStationsInRangeOfRef` (cdecl: reference,
/// reference list, float list).
const STATIONS_IN_RANGE: u32 = 0x004f_f1a0;
/// A word of a station reference (`this` only).
const REFERENCE_RADIO_WORD: u32 = 0x0056_b210;
/// `Script::IsPendingEnabledReference` (cdecl, one word).
const PENDING_ENABLED: u32 = 0x005a_a680;
/// `BSAudio::QInstance` and the audio time (`this` = the audio).
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const AUDIO_TIME: u32 = 0x0063_d040;
/// A random number in a range (cdecl: low, high).
const RANDOM_RANGE: u32 = 0x0094_4460;
/// The time of the timer object (`this` = timer).
const TIMER_TIME: u32 = 0x0082_5c00;
/// A setting's value address (`ECX` = the setting).
const SETTING_VALUE_ADDRESS: u32 = 0x0043_d4d0;
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// `Interface::GetLoadingMenuVisible` (no arguments).
const LOADING_MENU_VISIBLE: u32 = 0x0070_5e80;
/// The player's object and its test of the update (`008d6f30`, `00425fd0`).
const PLAYER_OBJECT: u32 = 0x008d_6f30;
const PLAYER_OBJECT_TEST: u32 = 0x0042_5fd0;
/// `TESDataHandler::GetSound_ov2` (`this`, editor id).
const GET_SOUND: u32 = 0x0046_16c0;
/// The save buffer's `SaveFormID_ov2`, plain data, `SaveString`,
/// `StartVariableSizedValue` and `SaveVariableSizedValue_ov2`.
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_STRING: u32 = 0x0086_5e70;
const SAVE_START_SIZED: u32 = 0x0086_5f20;
const SAVE_SIZED: u32 = 0x0086_5ff0;
/// `Conversation::SaveGame` (`this`, buffer).
const CONVERSATION_SAVE: u32 = 0x0083_c270;
/// `BSStringT` constructor, destructor, `Format` and C string.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTROY: u32 = 0x0040_37d0;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// A setting's string (`ECX` = the setting).
const SETTING_STRING: u32 = 0x004c_69f0;
/// The display name of a reference (`this` only).
const REFERENCE_NAME: u32 = 0x0055_d520;
/// `BSAudio::GetSoundHandleByName`.
const AUDIO_SOUND_BY_NAME: u32 = 0x00ad_7550;
/// The message box shower (cdecl, six words).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
/// `FalloutRadio::PipboyRadioEnable` (cdecl, one word) and the Pip-Boy
/// station setter `00832240` (cdecl: reference, word).
const PIPBOY_RADIO_ENABLE: u32 = 0x0083_24e0;
const SET_PIPBOY_STATION: u32 = 0x0083_2240;
/// Three float values of a station reference (`this` only; ST0).
const STATION_RANGE: u32 = 0x0056_b190;
const STATION_STRENGTH: u32 = 0x0056_b1d0;

/// The sound name and flags of the new-station message, its texts and
/// the message time.
const DISCOVERY_SOUND: u32 = 0x0107_ce94;
const DISCOVERY_SETTING: u32 = 0x011d_4348;
const DISCOVERY_TEXT: u32 = 0x0107_ce44;
const MESSAGE_TIME: u32 = 0x0101_62c0;
/// Constants of `UpdateStations`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
/// The editor id of the sound `Update` looks up.
const ATTENUATION_SOUND_ID: u32 = 0x0107_ce14;

/// The radio's critical section and its name in `UpdateStation`.
const RADIO_CRITICAL_SECTION: u32 = 0x011d_d5e8;
const UPDATE_STATION_NAME: u32 = 0x0107_ceb0;
/// The critical section's enter and leave.
const ENTER_CRITICAL_SECTION: u32 = 0x0045_38a0;
const LEAVE_CRITICAL_SECTION: u32 = 0x0045_38c0;
/// The audio listener's position (`this` = the audio, the output).
const AUDIO_LISTENER_POSITION: u32 = 0x00ad_78e0;
/// The conversation's current response, next item and first item.
const CURRENT_RESPONSE: u32 = 0x0083_c820;
const NEXT_ITEM: u32 = 0x0083_b9f0;
const FIRST_ITEM: u32 = 0x0083_b9a0;
const PRECACHE_SOUNDS: u32 = 0x0083_c470;
const FIRST_RESPONSE: u32 = 0x0083_c7b0;
const NEXT_RESPONSE: u32 = 0x0083_c7e0;
/// The topic info's test and the result script run.
const TOPIC_INFO_TEST: u32 = 0x0057_9200;
const RUN_RESULT: u32 = 0x0061_f170;
/// A state's value word and the call that takes it.
const STATE_VALUE_WORD: u32 = 0x0082_4060;
const STATE_SET_VALUE: u32 = 0x0063_2d20;
/// The state's power setter (`this` = state, power byte).
const STATE_SET_POWER: u32 = 0x0045_8b30;
/// The sound handle's validity, pause, duration and setters.
const SOUND_IS_VALID: u32 = 0x00ad_8ce0;
const SOUND_PAUSE: u32 = 0x00ad_88b0;
const SOUND_DURATION: u32 = 0x00ad_8b30;
const SOUND_SET_VOLUME: u32 = 0x00ad_89e0;
const SOUND_SET_POSITION: u32 = 0x00ad_8b60;
const SOUND_SET_MIN_MAX: u32 = 0x00ad_8be0;
const SOUND_SET_COMPLETION: u32 = 0x00ad_8e60;
const SOUND_SET_SYNCH_START: u32 = 0x00ad_8fd0;
const SOUND_SET_FLAG: u32 = 0x004f_15a0;
/// The handle assignment and the sound-by-file lookup.
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const AUDIO_SOUND_BY_FILE: u32 = 0x00ad_7480;
/// The reference's worldspace, the vector subtract and its length, the sound form's
/// byte, the actor's voice type and the topic info's speaker.
const REFERENCE_WORLD_SPACE: u32 = 0x0057_5d70;
const VECTOR_SUBTRACT: u32 = 0x0043_9ef0;
const VECTOR_LENGTH: u32 = 0x0045_7990;
const SOUND_FORM_BYTE: u32 = 0x0055_3b90;
const ACTOR_VOICE_TYPE: u32 = 0x0041_81e0;
const TOPIC_INFO_SPEAKER: u32 = 0x0063_9b40;
/// The response's parent and location, the list's count and the response's list.
const RESPONSE_PARENT: u32 = 0x0096_11e0;
const RESPONSE_LOCATION: u32 = 0x0044_1110;
const LIST_COUNT: u32 = 0x0044_a670;
const RESPONSE_LIST: u32 = 0x0046_0140;
/// The sound's file name, the string find (and its last) and the bounded copies.
const SOUND_FILE_NAME: u32 = 0x0051_1840;
const STRING_FIND: u32 = 0x0048_12f0;
const STRING_FIND_LAST: u32 = 0x0043_b9d0;
const COPY_BOUNDED: u32 = 0x0040_6d30;
const APPEND_BOUNDED: u32 = 0x0040_6d50;
/// The volume curve, the sound source cast and the RTTI cast.
const VOLUME_CURVE: u32 = 0x004d_d150;
const SOUND_SOURCE_CAST: u32 = 0x0040_7840;
const RTTI_CAST: u32 = 0x00ec_43fb;
/// The Pip-Boy's voice and static handles (`PipboyVoiceHndl`,
/// `PipboyStaticHndl` in the Xbox PDB; which is which is not confirmed).
const PIPBOY_HANDLE_5BC: u32 = 0x011d_d5bc;
const PIPBOY_HANDLE_638: u32 = 0x011d_d638;
/// Constants and settings of `00834260`.
const DEFAULT_RANGE: u32 = 0x0104_fca0;
const NO_POSITION: u32 = 0x011f_426c;
const LARGEST_FLOAT: u32 = 0x0101_6970;
const STATIC_SOUND: u32 = 0x0107_ce34;
const VOLUME_EXPONENT: u32 = 0x0101_6264;
const RANGE_SCALE: u32 = 0x0106_ebc8;
const ACTOR_RANGE_SETTING: u32 = 0x011d_d62c;
const ACTOR_RANGE_SCALE: u32 = 0x0102_90f8;
const MIN_RANGE_SETTING: u32 = 0x011d_d5b0;
const VOICE_SUFFIX: u32 = 0x0107_cea8;
const TYPE_FORM_BASE: u32 = 0x0118_3108;
const TYPE_SOUND_SOURCE: u32 = 0x0118_6584;
const COMPLETION_CALLBACK: u32 = 0x0083_57e0;
/// The byte `008325a0` stores (`011dd313`) and the byte `00833ce0` answers.
const MEDIA_HOLD_BYTE: u32 = 0x011d_d313;
const PIPBOY_STATE_BYTE: u32 = 0x011d_d437;
/// The byte `00833cf0` answers (`011dcfa4`).
const DIALOGUE_MENU_BYTE: u32 = 0x011d_cfa4;
/// `RadioConvTask`'s base constructor and vtable.
const TASK_BASE_CONSTRUCT: u32 = 0x00c3_ce60;
const RADIO_CONV_TASK_VTABLE: u32 = 0x0107_cf18;

/// The Pip-Boy update's texts, doubles and calls.
const SOUND_SIGNAL_LOST: u32 = 0x0107_ce80;
const TEXT_WAV: u32 = 0x0107_ce2c;
const TEXT_SOUND_PATH: u32 = 0x0107_ce20;
const TEXT_TWO_STRINGS: u32 = 0x0101_996c;
const DIALOGUE_VOLUME_FACTOR: u32 = 0x0101_ffa0;
const SETTING_SIGNAL_LOST: u32 = 0x011d_25f8;
const SETTING_TEXT: u32 = 0x0040_3df0;
const HUD: u32 = 0x011d_96c0;
const HUD_SHOW: u32 = 0x0077_5380;
const RESPONSE_LIST_TEST: u32 = 0x0070_0270;
const STRSTR: u32 = 0x00ec_7750;
const STRING_FROM_TEXT: u32 = 0x0040_c0e0;
const SOUND_IS_PLAYING: u32 = 0x00ad_8930;
const AUDIO_VOLUME: u32 = 0x00ad_7ae0;
const SHOW_SUBTITLE: u32 = 0x0070_5210;
/// The save buffer's string and form reads.
const BUFFER_READ_STRING: u32 = 0x0086_49a0;
const BUFFER_READ_FORM: u32 = 0x0086_48a0;
const RTTI_TES_BOUND_OBJECT: u32 = 0x0118_3108;
/// The node's item setter.
const NODE_SET_ITEM: u32 = 0x0072_6c60;
/// The form's broadcast state setter and the two lock names.
const FORM_SET_BROADCAST: u32 = 0x0051_1370;
const NAME_SET_BROADCAST_STATE: u32 = 0x0107_cecc;
const NAME_START_RADIO_CONVERSATION: u32 = 0x0107_ceec;
/// The import `EnableNPCRadio` calls for a station without a reference.
const RADIO_IMPORT: u32 = 0x00fd_f0c8;

/// The byte the Pip-Boy radio's on flag is stored in (`011dd434`).
const PIPBOY_RADIO_ON: u32 = SAVED_BYTE;
/// The save buffer's form id read, byte read and count.
const BUFFER_READ_FORM_ID: u32 = 0x0086_48e0;
const BUFFER_READ: u32 = 0x0086_4980;
const BUFFER_COUNT: u32 = 0x0086_4a60;
/// The RTTI type descriptors of `TESForm` and `TESObjectREFR`.
const RTTI_TES_FORM: u32 = 0x0118_3028;
const RTTI_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// The form lookup by id (`004839c0`, `cdecl`).
const LOOKUP_FORM: u32 = 0x0048_39c0;
/// `Conversation::Conversation`, `LoadGame_ov2` and the call `008363a0` makes.
const CONVERSATION_CONSTRUCTOR: u32 = 0x0083_b830;
const CONVERSATION_LOAD_GAME_OV2: u32 = 0x0083_c330;
const CONVERSATION_SET_LOCATION: u32 = 0x0083_c420;
/// `0063f7b0` (`thiscall` on a list node): removes the head node.
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
/// The text `"Radio conversation task"` and the bounded format.
const TEXT_RADIO_CONVERSATION_TASK: u32 = 0x0107_cf4c;
const FORMAT_BOUNDED: u32 = 0x0040_6d00;
/// The fill (`cdecl`: block, byte, size).
const FILL_BYTES: u32 = 0x0040_3d30;

/// `FalloutRadio::FORadioReceiver` (Xbox PDB), 0x20 bytes.
pub struct FORadioReceiver;
/// `pRadio` (Xbox PDB): `TESObjectREFR *`.
pub const RECEIVER_RADIO: u32 = 0x00;
/// `bShouldBePlaying` (Xbox PDB).
pub const RECEIVER_SHOULD_PLAY: u32 = 0x1c;
/// `bJustStarted` (Xbox PDB).
pub const RECEIVER_JUST_STARTED: u32 = 0x1d;
/// `bInRange` (Xbox PDB).
pub const RECEIVER_IN_RANGE: u32 = 0x1e;
/// `bIsActor` (Xbox PDB).
pub const RECEIVER_IS_ACTOR: u32 = 0x1f;

/// `FalloutRadio::StationState` (Xbox PDB), 0x20 bytes.
pub struct StationState;
/// `pConvo` (Xbox PDB): `Conversation *`.
pub const STATE_CONVO: u32 = 0x00;
/// `pNextConvo` (Xbox PDB).
pub const STATE_NEXT_CONVO: u32 = 0x04;
/// `iCurrentItemStartTime` (Xbox PDB).
pub const STATE_ITEM_START: u32 = 0x08;
/// `iCurrentItemDuration` (Xbox PDB).
pub const STATE_ITEM_DURATION: u32 = 0x0c;
/// `cStationPower` (Xbox PDB).
pub const STATE_POWER: u32 = 0x10;
/// `cTargetPower` (Xbox PDB).
pub const STATE_TARGET_POWER: u32 = 0x11;
/// `iStationFlags` (Xbox PDB).
pub const STATE_FLAGS: u32 = 0x14;
/// `StationUsers` list of the `StationState` (at +0x18 of the state).
pub const STATE_USERS: u32 = 0x18;
/// `FalloutRadio::FORadioStation` (Xbox PDB), 0x24 bytes: the station
/// reference, then its `StationState` at +4.
pub const STATION_STATE: u32 = 4;
pub const STATION_USERS: u32 = 0x1c;

fn item_of(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

/// The radio reference of the receiver at a node.
fn radio_of(e: &mut Engine, node: u32) -> u32 {
    let receiver = item_of(e, node);
    e.mem.u32(receiver)
}

/// A flag byte of the receiver at a node.
fn receiver_byte(e: &mut Engine, node: u32, offset: u32) -> u8 {
    let receiver = item_of(e, node);
    e.mem.u8(receiver + offset)
}

/// Whether the reference is an actor (its slot `+0x100`).
fn is_actor(e: &mut Engine, reference: u32) -> bool {
    e.vcall(reference, 0x100, &args![]).bool()
}

fn next_of(e: &mut Engine, node: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node))
}

fn is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

fn shutting_down(e: &Engine) -> bool {
    e.global::<u8>(SHUTTING_DOWN) != 0
}

/// Stops and releases a sound handle.
fn stop_and_release(e: &mut Engine, handle: u32) {
    e.call(SOUND_HANDLE_STOP, &args![handle]);
    e.call(SOUND_HANDLE_RELEASE, &args![handle]);
}

/// Deletes a conversation through its deleting destructor (when there is
/// one).
fn delete_conversation(e: &mut Engine, conversation: u32) {
    if conversation != 0 {
        e.call(CONVERSATION_DELETE, &args![conversation, 1u32]);
    }
}

/// The audio time (`BSAudio::QInstance()` then `0063d040`).
fn audio_time(e: &mut Engine) -> u32 {
    let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
    e.call(AUDIO_TIME, &args![audio]).u32()
}

/// Sets or clears `mask` in `iStationFlags`.
fn set_station_flag(e: &mut Engine, this: u32, mask: u32, on: u8) {
    let flags = e.mem.u32(this + STATE_FLAGS);
    let flags = if on != 0 { flags | mask } else { flags & !mask };
    e.mem.set_u32(this + STATE_FLAGS, flags);
}

fn station_flag(e: &Engine, this: u32, mask: u32) -> bool {
    e.mem.u32(this + STATE_FLAGS) & mask != 0
}

// Typed from 00832010
/// `FalloutRadio::Shutdown` (Xbox PDB name from the call graph, cdecl):
/// sets the shutting-down flag, clears every receiver
/// (`ClearInactiveReceivers(1)`), deletes each station's next conversation
/// and the station, clears the station list, deletes the receivers and
/// clears the receiver and discovered lists.
pub fn fallout_radio_shutdown(e: &mut Engine) {
    e.set_global(SHUTTING_DOWN, 1u8);
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 1)
    );
    let mut node = STATION_LIST;
    while node != 0 && !is_empty(e, node) {
        let station = item_of(e, node);
        if e.mem.u32(station.wrapping_add(4)) != 0 {
            let next_conversation = item_of(e, node);
            let next_conversation = e.mem.u32(next_conversation.wrapping_add(4));
            delete_conversation(e, next_conversation);
            let station = item_of(e, node);
            e.mem.set_u32(station.wrapping_add(4), 0);
        }
        let station = item_of(e, node);
        if station != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
        }
        node = next_of(e, node);
    }
    e.call(LIST_CLEAR, &args![STATION_LIST]);
    let mut node = RECEIVER_LIST;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
        }
        node = next_of(e, node);
    }
    e.call(LIST_CLEAR, &args![RECEIVER_LIST]);
    e.call(LIST_CLEAR, &args![DISCOVERED_LIST]);
}

// Typed from 00832160
/// The station's deleting destructor: `008321c0` (the station state's
/// destructor at +4) and, when bit 0 of `flags` is set, `operator delete`.
/// Returns `this`.
pub fn fn_00832160(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_21c0, fn_008321c0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00832190
/// The receiver's deleting destructor: `008321e0` and, when bit 0 of
/// `flags` is set, `operator delete`. Returns `this`.
pub fn fn_00832190(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_21e0, fn_008321e0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008321c0
/// Thin wrapper: calls `00836030` with `ECX` = `this + 0x4`.
pub fn fn_008321c0(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x0083_6030,
        fn_00836030(e, Ptr::new(this.addr().wrapping_add(4)))
    );
}

// Typed from 008321e0
/// The `FORadioReceiver` destructor: destroys the static handle (+0x10)
/// and the sound handle (+4).
pub fn fn_008321e0(e: &mut Engine, this: Ptr) {
    e.call(SOUND_HANDLE_DESTRUCTOR, &args![this.addr() + 0x10]);
    e.call(SOUND_HANDLE_DESTRUCTOR, &args![this.addr() + 4]);
}

// Typed from 00832240
/// The Pip-Boy station setter (`cdecl`, two words: a reference and a
/// byte; unnamed in the engine map): false unless the Pip-Boy radio is on
/// (`011dd434`) and not shutting down. Clears the saved string
/// (`011dd448`, 0x104 bytes). Without a reference, the first station in
/// range of the player (`004ff1a0` into a stack list) whose reference has
/// a form is taken; with one and `keep`, the lost station is cleared and
/// the stations updated (`00833d00` with 1). The current station
/// (`011dd42c`) becomes the reference's form's station (`00832830`), else a
/// new one (`00832cb0`; none turns the radio off, `008324e0` with 0), the
/// stations updated when not `keep`; a found station of the same form takes
/// the reference. When its flag `0x100` is set, its item restarts 50 after
/// the audio time (`00832490` with 0); then its flag 1 is set and the lost
/// station cleared. True.
pub fn fn_00832240(e: &mut Engine, reference: u32, keep: u32) -> bool {
    if e.global::<u8>(PIPBOY_RADIO_ON) == 0 || shutting_down(e) {
        return false;
    }
    let keep = low_byte(keep);
    let mut reference = reference;
    e.call(FILL_BYTES, &args![SAVED_STRING, 0u32, 0x104u32]);
    if reference == 0 {
        e.with_stack(8, |e, list| {
            e.call(LIST_CONSTRUCTOR, &args![list]);
            let player = e.global::<u32>(PLAYER);
            e.call(STATIONS_IN_RANGE, &args![player, list, 0u32]);
            let node = list.addr();
            if node != 0 && item_of(e, node) != 0 {
                let first = item_of(e, node);
                if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, first)) != 0 {
                    reference = item_of(e, node);
                }
            }
            e.call(LIST_DESTRUCTOR, &args![list]);
        });
    } else if keep != 0 {
        e.set_global(LOST_PIPBOY_STATION, 0u32);
        typed_call!(FAMILY, 0x0083_3d00, fallout_radio_update_stations(e, 1));
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    e.set_global(CURRENT_PIPBOY_STATION, station);
    if e.global::<u32>(CURRENT_PIPBOY_STATION) == 0 {
        let station = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, reference, 0));
        e.set_global(CURRENT_PIPBOY_STATION, station);
        if e.global::<u32>(CURRENT_PIPBOY_STATION) == 0 {
            typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
        }
        if keep == 0 {
            typed_call!(FAMILY, 0x0083_3d00, fallout_radio_update_stations(e, 1));
        }
    } else {
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        let station_reference = e.mem.u32(station);
        let station_form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, station_reference)
        );
        if station_form == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) {
            let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
            e.mem.set_u32(station, reference);
        }
    }
    let state = |e: &Engine| {
        Ptr::new(
            e.global::<u32>(CURRENT_PIPBOY_STATION)
                .wrapping_add(STATION_STATE),
        )
    };
    if typed_call!(FAMILY, 0x0083_2420, fn_00832420(e, state(e))) {
        let start = audio_time(e).wrapping_add(0x32);
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        e.mem.set_u32(station.wrapping_add(0xc), start);
        typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, state(e), 0));
    }
    typed_call!(FAMILY, 0x0083_2440, fn_00832440(e, state(e), 1));
    e.set_global(LOST_PIPBOY_STATION, 0u32);
    true
}

// Typed from 00832420
/// Whether flag `0x100` of `iStationFlags` is set.
pub fn fn_00832420(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x100)
}

// Typed from 00832440
/// Sets (`on`) or clears flag 1 of `iStationFlags`.
pub fn fn_00832440(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 1, on);
}

// Typed from 00832490
/// Sets (`on`) or clears flag `0x100` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00832490(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x100, on);
}

// Typed from 008324e0
/// `FalloutRadio::PipboyRadioEnable` (engine map; `cdecl`, one byte): false
/// while shutting down. On: unless the byte at `011dd437` is set, the media
/// is closed, `008325a0` gets 1, media 7 plays and `008304c0` runs. Off:
/// playing media is closed, both Pip-Boy sound handles stopped and released
/// and the current station cleared. The byte is stored at `011dd434` and
/// answered.
pub fn fallout_radio_pipboy_radio_enable(e: &mut Engine, on: u32) -> u8 {
    if shutting_down(e) {
        return 0;
    }
    let on = low_byte(on);
    if on != 0 {
        if e.global::<u8>(PIPBOY_STATE_BYTE) == 0 {
            typed_call!(
                FAMILY,
                0x0083_04a0,
                super::media::fallout_audio_media_media_close(e)
            );
            typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
            typed_call!(
                FAMILY,
                0x0083_00c0,
                super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
            );
            typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
        }
    } else {
        if typed_call!(FAMILY, 0x0083_0ad0, super::media::fn_00830ad0(e)) {
            typed_call!(
                FAMILY,
                0x0083_04a0,
                super::media::fallout_audio_media_media_close(e)
            );
            typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 0));
        }
        stop_and_release(e, PIPBOY_HANDLE_5BC);
        e.set_global(CURRENT_PIPBOY_STATION, 0u32);
        stop_and_release(e, PIPBOY_HANDLE_638);
    }
    e.set_global(PIPBOY_RADIO_ON, on);
    e.global::<u8>(PIPBOY_RADIO_ON)
}

// Typed from 008325a0
/// Unnamed in the engine map (`cdecl`, one word): stores its low byte at `011dd313`.
pub fn fn_008325a0(e: &mut Engine, value: u8) {
    e.set_global(MEDIA_HOLD_BYTE, value);
}

// Typed from 008325b0
/// Turns a radio reference on or off (cdecl). Nothing while shutting down,
/// when its receiver already is in the wanted state, or when the reference
/// is not a talking activator (`0x15`) with a radio station. On: finds or
/// creates the station, creates the receiver when there is none (added to
/// the receiver list), marks it playing and just started, adds it to the
/// station's users, sets the station's flag 1 and, with flag `0x100`,
/// restarts its item in 50 ms. Off: stops and releases both handles, marks
/// it not playing and clears the inactive receivers.
pub fn fn_008325b0(e: &mut Engine, radio: u32, on: u8) {
    if shutting_down(e) {
        return;
    }
    let receiver = typed_call!(
        FAMILY,
        0x0083_2930,
        fallout_radio_get_active_receiver(e, radio)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), receiver);
        let mut added = false;
        if receiver != 0 {
            let playing = e.mem.u8(receiver + RECEIVER_SHOULD_PLAY);
            if (on != 0 && playing != 0) || (on == 0 && playing == 0) {
                return;
            }
        }
        let mut station = 0u32;
        if radio != 0 {
            let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
            if e.call(FORM_TYPE, &args![base]).u32() == 0x15 {
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                station = e.call(RADIO_STATION_FORM, &args![base]).u32();
            }
        }
        if station == 0 {
            return;
        }
        let mut entry = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, station));
        if on != 0 {
            if entry == 0 {
                entry = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, radio, 0));
                if entry == 0 {
                    return;
                }
            }
            if e.mem.u32(slot.addr()) == 0 {
                let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
                let created = if block != 0 {
                    typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
                } else {
                    0
                };
                e.mem.set_u32(slot.addr(), created);
                added = true;
            }
            let at = e.mem.u32(slot.addr());
            e.mem.set_u32(at + RECEIVER_RADIO, radio);
            e.mem.set_u8(at + RECEIVER_SHOULD_PLAY, 1);
            e.mem.set_u8(at + RECEIVER_JUST_STARTED, 1);
            e.mem.set_u8(at + RECEIVER_IS_ACTOR, 0);
            if added {
                e.call(LIST_ADD_HEAD, &args![RECEIVER_LIST, slot]);
            }
            e.call(LIST_ADD_HEAD, &args![entry + STATION_USERS, slot]);
            let state = Ptr::new(entry + STATION_STATE);
            typed_call!(FAMILY, 0x0083_2440, fn_00832440(e, state, 1));
            if typed_call!(FAMILY, 0x0083_2420, fn_00832420(e, state)) {
                let now = audio_time(e);
                e.mem.set_u32(
                    entry + STATION_STATE + STATE_ITEM_START,
                    now.wrapping_add(0x32),
                );
                typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, state, 0));
            }
        } else if receiver != 0 {
            stop_and_release(e, receiver + 4);
            stop_and_release(e, receiver + 0x10);
            e.mem.set_u8(receiver + RECEIVER_SHOULD_PLAY, 0);
            typed_call!(
                FAMILY,
                0x0083_29a0,
                fallout_radio_clear_inactive_receivers(e, 0)
            );
        }
    });
}

// Typed from 008327d0
/// The `FORadioReceiver` constructor: constructs the sound handle (+4) and
/// the static handle (+0x10). Returns `this`.
pub fn fn_008327d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(SOUND_HANDLE_CONSTRUCT, &args![this.addr() + 4]);
    e.call(SOUND_HANDLE_CONSTRUCT, &args![this.addr() + 0x10]);
    this
}

// Typed from 00832830
/// Finds the station entry of a station form (cdecl): among the stations
/// whose reference's form is `form`, the first; a later one replaces it
/// when the first's reference passes `00440da0` and the later's does not,
/// when the best's `0056b210` word is 0 and the later's is not, or when the
/// best's word is not 1 and the later's is 1. 0 while shutting down.
pub fn fn_00832830(e: &mut Engine, form: u32) -> u32 {
    let mut best = 0u32;
    let mut best_word = 0i32;
    if shutting_down(e) {
        return 0;
    }
    let mut node = STATION_LIST;
    while node != 0 && !is_empty(e, node) {
        let station = item_of(e, node);
        let reference = e.mem.u32(station);
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) == form {
            let take = best == 0 || {
                let best_reference = e.mem.u32(best);
                let replaces = typed_call!(
                    leaf::FAMILY,
                    0x0044_0da0,
                    leaf::form_flag_800(e, best_reference)
                ) && {
                    let station = item_of(e, node);
                    let reference = e.mem.u32(station);
                    !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference))
                };
                replaces
                    || (best_word == 0 && {
                        let station = item_of(e, node);
                        let reference = e.mem.u32(station);
                        e.call(REFERENCE_RADIO_WORD, &args![reference]).u32() != 0
                    })
                    || (best_word != 1 && {
                        let station = item_of(e, node);
                        let reference = e.mem.u32(station);
                        e.call(REFERENCE_RADIO_WORD, &args![reference]).u32() == 1
                    })
            };
            if take {
                best = item_of(e, node);
                let reference = e.mem.u32(best);
                best_word = e.call(REFERENCE_RADIO_WORD, &args![reference]).i32();
            }
        }
        node = next_of(e, node);
    }
    best
}

// Typed from 00832930
/// `FalloutRadio::GetActiveReceiver` (Xbox PDB name from the call graph,
/// cdecl): the first receiver whose radio is `radio`, or 0.
pub fn fallout_radio_get_active_receiver(e: &mut Engine, radio: u32) -> u32 {
    let mut found = 0u32;
    let mut done = false;
    let mut node = RECEIVER_LIST;
    while node != 0 && !is_empty(e, node) && !done {
        let receiver = item_of(e, node);
        if radio == e.mem.u32(receiver) {
            found = item_of(e, node);
            done = true;
        }
        node = next_of(e, node);
    }
    found
}

// Typed from 008329a0
/// `FalloutRadio::ClearInactiveReceivers` (Xbox PDB name from the call
/// graph, cdecl): removes every receiver that should not be playing (all
/// of them with `force`) from the receiver list and from every station's
/// users (stopping and releasing its sound handle each time), then deletes
/// it; the walk restarts after each removal.
pub fn fallout_radio_clear_inactive_receivers(e: &mut Engine, force: u8) {
    e.with_stack(4, |e, slot| {
        let mut node = RECEIVER_LIST;
        while node != 0 && !is_empty(e, node) {
            let receiver = item_of(e, node);
            let playing = e.mem.u8(receiver.wrapping_add(0x1c));
            if playing != 0 && force == 0 {
                node = next_of(e, node);
                continue;
            }
            let receiver = item_of(e, node);
            e.mem.set_u32(slot.addr(), receiver);
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.call(LIST_REMOVE, &args![RECEIVER_LIST, item]);
            node = RECEIVER_LIST;
            let mut station_node = STATION_LIST;
            while station_node != 0 && !is_empty(e, station_node) {
                let station = item_of(e, station_node);
                if station != 0 {
                    while e
                        .call(LIST_CONTAINS, &args![station + STATION_USERS, slot])
                        .bool()
                    {
                        let receiver = e.mem.u32(slot.addr());
                        stop_and_release(e, receiver.wrapping_add(4));
                        e.call(LIST_REMOVE, &args![station + STATION_USERS, slot]);
                    }
                }
                station_node = next_of(e, station_node);
            }
            let receiver = e.mem.u32(slot.addr());
            if receiver != 0 {
                typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
            }
        }
    });
}

// Typed from 00832ad0
/// `FalloutRadio::Update` (Xbox PDB, cdecl): decides whether the stations
/// get a full update (the update interval setting passed and no loading
/// menu; the player's check once, the first time it passes; or `force`),
/// applies the queued state flags (1 or 2) to the radio state, clears the
/// inactive receivers, looks up the sound `0107ce14` once, updates the
/// stations, clears the inactive receivers again and clears the radio
/// state. Answers true.
pub fn fallout_radio_update(e: &mut Engine, force: u8) -> bool {
    let mut full = false;
    if e.global::<u32>(LAST_UPDATE) == 0 {
        let now = e.call(TIMER_TIME, &args![TIMER]).u32();
        e.set_global(LAST_UPDATE, now);
    }
    let elapsed = e
        .call(TIMER_TIME, &args![TIMER])
        .u32()
        .wrapping_sub(e.global::<u32>(LAST_UPDATE));
    let interval = e
        .call(SETTING_VALUE_ADDRESS, &args![UPDATE_INTERVAL_SETTING])
        .u32();
    if elapsed > e.mem.u32(interval) && !e.call(LOADING_MENU_VISIBLE, &args![]).bool() {
        full = true;
        let now = e.call(TIMER_TIME, &args![TIMER]).u32();
        e.set_global(LAST_UPDATE, now);
    }
    let player = e.global::<u32>(PLAYER);
    if player != 0 && e.call(PLAYER_OBJECT, &args![player]).u32() != 0 {
        let player = e.global::<u32>(PLAYER);
        let object = e.call(PLAYER_OBJECT, &args![player]).u32();
        if e.call(PLAYER_OBJECT_TEST, &args![object]).bool() {
            full = e.global::<u8>(PLAYER_CHECK_SEEN) == 0;
            e.set_global(PLAYER_CHECK_SEEN, 1u8);
        }
    }
    if force != 0 {
        full = true;
    }
    let queued = e.global::<u32>(QUEUED_STATE);
    if queued & 1 != 0 {
        let state = e.global::<u32>(RADIO_STATE) & !2;
        e.set_global(RADIO_STATE, state | 1);
    } else if queued & 2 != 0 {
        let state = e.global::<u32>(RADIO_STATE) & !1;
        e.set_global(RADIO_STATE, state | 2);
    }
    e.set_global(QUEUED_STATE, 0u32);
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 0)
    );
    if e.global::<u32>(ATTENUATION_SOUND) == 0 {
        let handler = e.global::<u32>(DATA_HANDLER);
        let sound = e
            .call(GET_SOUND, &args![handler, ATTENUATION_SOUND_ID])
            .u32();
        e.set_global(ATTENUATION_SOUND, sound);
    }
    typed_call!(
        FAMILY,
        0x0083_3d00,
        fallout_radio_update_stations(e, u8::from(full))
    );
    typed_call!(
        FAMILY,
        0x0083_29a0,
        fallout_radio_clear_inactive_receivers(e, 0)
    );
    e.set_global(RADIO_STATE, 0u32);
    true
}

// Typed from 00832c40
/// Unnamed in the engine map (`cdecl`, no words): queued radio state bit 1
/// cleared and bit 0 set (two writes), then the current Pip-Boy station,
/// when there is one, updated (`00834260`).
pub fn fn_00832c40(e: &mut Engine) {
    let state = e.global::<u32>(QUEUED_STATE) & 0xffff_fffd;
    e.set_global(QUEUED_STATE, state);
    let state = e.global::<u32>(QUEUED_STATE) | 1;
    e.set_global(QUEUED_STATE, state);
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        let station = e.global::<u32>(CURRENT_PIPBOY_STATION);
        typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
    }
}

// Typed from 00832c80
/// Unnamed in the engine map (`cdecl`, no words): queued radio state bit 0
/// cleared and bit 1 set (two writes).
pub fn fn_00832c80(e: &mut Engine) {
    let state = e.global::<u32>(QUEUED_STATE) & 0xffff_fffe;
    e.set_global(QUEUED_STATE, state);
    let state = e.global::<u32>(QUEUED_STATE) | 2;
    e.set_global(QUEUED_STATE, state);
}

// Typed from 00832cb0
/// Creates the station entry of a reference (cdecl): for a radio-kind
/// reference (form types `0x15`, `0x2a`..`0x2d`) that is not an actor, the
/// radio station of its talking activator found in range of itself
/// (`008356e0`); for an actor of those kinds with `other`, the station of
/// `other`'s form; for form type `0x16`, the reference itself. Without one
/// the new entry is deleted and the answer is 0. The entry starts with no
/// conversation, an item start a random 0..30 s in the past, duration 1,
/// flags `0x20`/`0x10` from the form's slot `+0xb4`, flag 2, both powers
/// 100, and is added to the station list.
pub fn fn_00832cb0(e: &mut Engine, reference: u32, other: u32) -> u32 {
    if reference == 0 {
        return 0;
    }
    let block = e.call(OPERATOR_NEW, &args![0x24u32]).u32();
    let entry = if block != 0 {
        typed_call!(FAMILY, 0x0083_3150, fn_00833150(e, Ptr::new(block))).addr()
    } else {
        0
    };
    let mut radio_kind = false;
    for kind in [0x15u32, 0x2a, 0x2b, 0x2c, 0x2d] {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if e.call(FORM_TYPE, &args![base]).u32() == kind {
            radio_kind = true;
            break;
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let talker_kind = e.call(FORM_TYPE, &args![base]).u32() == 0x16;
    let delete_entry = |e: &mut Engine| {
        if entry != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(entry), 1));
        }
    };
    let mut station = 0u32;
    if radio_kind && !e.vcall(reference, 0x100, &args![]).bool() {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        let form = e.call(RADIO_STATION_FORM, &args![base]).u32();
        if form == 0 {
            delete_entry(e);
            return 0;
        }
        station = typed_call!(FAMILY, 0x0083_56e0, fn_008356e0(e, form, reference));
        if station == 0 {
            delete_entry(e);
            return 0;
        }
    } else if radio_kind && e.vcall(reference, 0x100, &args![]).bool() && other != 0 {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, other));
        if form == 0 {
            delete_entry(e);
            return 0;
        }
        station = typed_call!(FAMILY, 0x0083_56e0, fn_008356e0(e, form, reference));
        if station == 0 {
            delete_entry(e);
            return 0;
        }
    } else if talker_kind {
        station = reference;
    }
    if station == 0 {
        delete_entry(e);
        return 0;
    }
    e.mem.set_u32(entry, station);
    let state = entry + STATION_STATE;
    e.mem.set_u32(state + STATE_CONVO, 0);
    e.mem.set_u32(state + STATE_NEXT_CONVO, 0);
    let now = audio_time(e);
    let back = e.call(RANDOM_RANGE, &args![0u32, 0x7530u32]).u32();
    e.mem
        .set_u32(state + STATE_ITEM_START, now.wrapping_sub(back));
    e.mem.set_u32(state + STATE_ITEM_DURATION, 1);
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, e.mem.u32(entry))
    );
    let flag = e.vcall(form, 0xb4, &args![]).u8();
    typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, Ptr::new(state), flag));
    let same = u8::from(typed_call!(
        FAMILY,
        0x0083_3040,
        fn_00833040(e, Ptr::new(state))
    ));
    typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), same));
    typed_call!(FAMILY, 0x0083_3060, fn_00833060(e, Ptr::new(state), 1));
    e.mem.set_u8(state + STATE_POWER, 100);
    e.mem.set_u8(state + STATE_TARGET_POWER, 100);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        e.call(LIST_ADD_HEAD, &args![STATION_LIST, slot]);
    });
    entry
}

// Typed from 00833040
/// Whether flag `0x20` of `iStationFlags` is set.
pub fn fn_00833040(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x20)
}

// Typed from 00833060
/// Sets (`on`) or clears flag 2 of `iStationFlags`.
pub fn fn_00833060(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 2, on);
}

// Typed from 008330b0
/// Sets (`on`) or clears flag `0x10` of `iStationFlags`.
pub fn fn_008330b0(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x10, on);
}

// Typed from 00833100
/// Sets (`on`) or clears flag `0x20` of `iStationFlags`.
pub fn fn_00833100(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x20, on);
}

// Typed from 00833150
/// The `FORadioStation` constructor: constructs the station state at +4.
/// Returns `this`.
pub fn fn_00833150(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0083_3170,
        fn_00833170(e, Ptr::new(this.addr() + STATION_STATE))
    );
    this
}

// Typed from 00833170
/// The `StationState` constructor: constructs the users list (+0x18) and
/// clears both conversations, the start time, the duration and the flags
/// (the two power bytes are left as they are). Returns `this`.
pub fn fn_00833170(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(LIST_CONSTRUCTOR, &args![this.addr() + STATE_USERS]);
    e.mem.set_u32(this.addr() + STATE_CONVO, 0);
    e.mem.set_u32(this.addr() + STATE_NEXT_CONVO, 0);
    e.mem.set_u32(this.addr() + STATE_ITEM_START, 0);
    e.mem.set_u32(this.addr() + STATE_ITEM_DURATION, 0);
    e.mem.set_u32(this.addr() + STATE_FLAGS, 0);
    this
}

/// The volume of a power byte, `power / 100.0` as `float`, at the running thread's precision.
fn power_volume_in<R: Real>(e: &Engine, power: u8) -> u32 {
    let value = f64::from(power) / e.global::<f64>(HUNDRED_DOUBLE);
    R::narrow(value).store()
}

fn power_volume(e: &Engine, power: u8) -> u32 {
    if float_precision() {
        power_volume_in::<f32>(e, power)
    } else {
        power_volume_in::<f64>(e, power)
    }
}

/// The static's volume: `004dd150((100 - power) / 100, exponent)`, at the running thread's
/// precision.
fn static_volume_in<R: Real>(e: &mut Engine, power: u8) -> u32 {
    let exponent = x87_quiet_bits(e.global::<u32>(VOLUME_EXPONENT));
    let lost = 100i32 - i32::from(power);
    let base = R::narrow(f64::from(lost) / e.global::<f64>(HUNDRED_DOUBLE)).store();
    let value = e
        .call(VOLUME_CURVE, &args![x87_quiet_bits(base), exponent])
        .f64();
    R::narrow(value).store()
}

fn static_volume(e: &mut Engine, power: u8) -> u32 {
    if float_precision() {
        static_volume_in::<f32>(e, power)
    } else {
        static_volume_in::<f64>(e, power)
    }
}

/// The `full` update's station power, from the range values, at the running thread's precision.
fn update_stations_power<R: Real>(
    e: &mut Engine,
    station: u32,
    range: u32,
    station_range: u32,
    falloff: &mut u32,
) -> u8 {
    let strength = e.call(STATION_STRENGTH, &args![e.mem.u32(station)]).f64();
    if strength != e.global::<f64>(ZERO_DOUBLE) {
        let strength = e.call(STATION_STRENGTH, &args![e.mem.u32(station)]).f64();
        let scaled = R::narrow(strength / e.global::<f64>(HUNDRED_DOUBLE)).wide();
        *falloff = (R::ONE - R::narrow(scaled)).store();
    }
    let mut power = 100u8;
    let zero = e.global::<f64>(ZERO_DOUBLE);
    if e.call(REFERENCE_RADIO_WORD, &args![e.mem.u32(station)])
        .u32()
        == 0
        && R::load(station_range).wide() > zero
        && R::load(range).wide() > zero
    {
        let ratio = (R::load(range) / R::load(station_range)).store();
        // FCOMPP; TEST AH,5; JP: only when the falloff is below the ratio.
        if R::load(*falloff).wide() < R::load(ratio).wide() {
            let over = R::load(ratio) - R::load(*falloff);
            let span = R::ONE - R::load(*falloff);
            let lost = (over / span) * R::narrow(e.global::<f64>(HUNDRED_DOUBLE));
            let lost = engine_core::x87::fistp_chop(lost.wide());
            power = 100u8.wrapping_sub(lost.to_le_bytes()[0]);
        }
    }
    power
}

/// The low 8 bits of a word.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The current Pip-Boy station's state (`011dd42c` read again, plus 4).
fn pipboy_state(e: &Engine) -> Ptr {
    Ptr::new(
        e.global::<u32>(CURRENT_PIPBOY_STATION)
            .wrapping_add(STATION_STATE),
    )
}

/// The current Pip-Boy station (`011dd42c`).
fn pipboy_station(e: &Engine) -> u32 {
    e.global::<u32>(CURRENT_PIPBOY_STATION)
}

/// The current response of `item` (`0083c820`).
fn current_response(e: &mut Engine, item: u32) -> u32 {
    e.call(CURRENT_RESPONSE, &args![item]).u32()
}

/// Media 7 restarted for the Pip-Boy.
fn restart_media(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x0083_04a0,
        super::media::fallout_audio_media_media_close(e)
    );
    typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
    typed_call!(
        FAMILY,
        0x0083_00c0,
        super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
    );
    typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
}

/// The Pip-Boy's voice handle given the volume: the strength times the double
/// `0101ffa0` in dialogue (`00833cf0`), else the audio's volume times the strength, at the
/// running thread's precision.
fn set_voice_volume_in<R: Real>(e: &mut Engine, strength: u32) {
    let volume = if typed_call!(FAMILY, 0x0083_3cf0, fn_00833cf0(e)) != 0 {
        let factor = f64::from_bits(e.mem.u64(DIALOGUE_VOLUME_FACTOR));
        R::narrow(R::load(strength).wide() * factor).store()
    } else {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let volume = e.call(AUDIO_VOLUME, &args![audio]).f64();
        R::narrow(volume * R::load(strength).wide()).store()
    };
    e.call(
        SOUND_SET_VOLUME,
        &args![PIPBOY_HANDLE_5BC, x87_quiet_bits(volume)],
    );
}

fn set_voice_volume(e: &mut Engine, strength: u32) {
    if float_precision() {
        set_voice_volume_in::<f32>(e, strength)
    } else {
        set_voice_volume_in::<f64>(e, strength)
    }
}

/// A sound by name into the handle at `handle`.
fn load_named_sound(e: &mut Engine, handle: u32, name: u32, flags: u32) {
    e.with_stack(0xc, |e, temporary| {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let found = e
            .call(AUDIO_SOUND_BY_NAME, &args![audio, temporary, name, flags])
            .u32();
        e.call(SOUND_HANDLE_ASSIGN, &args![handle, found]);
        e.call(SOUND_HANDLE_DESTRUCTOR, &args![temporary]);
    });
}

/// A sound by file into the voice handle (flags `0x100101` and the form).
fn load_voice_file(e: &mut Engine, file: u32, form: u32) {
    e.with_stack(0xc, |e, temporary| {
        let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
        let found = e
            .call(
                AUDIO_SOUND_BY_FILE,
                &args![audio, temporary, file, 0x0010_0101u32, form],
            )
            .u32();
        e.call(SOUND_HANDLE_ASSIGN, &args![PIPBOY_HANDLE_5BC, found]);
        e.call(SOUND_HANDLE_DESTRUCTOR, &args![temporary]);
    });
}

// Typed from 008331c0
/// `FalloutRadio::PipboyUpdate` (engine map; `cdecl`, one byte: force).
/// The strength is the current station's power over 100 (0 without a
/// station). A station that lost its signal (flag 4) plays
/// `"UIRadioSignalLost"`, becomes the lost station, turns the Pip-Boy radio
/// off, stops the static and shows the setting `011d25f8`'s message with
/// the station's name, and nothing else happens. Below full power the
/// static gets the curve volume of the missing power; at full power a valid
/// static stops. A station with no duration takes the voice's. With a
/// conversation, unless media 7 or the voice is playing (and not `force`):
/// the current item's response: a response with a form plays as news, a
/// response with a long enough text whose list passes `00700270`, or whose
/// sound file has `".wav"`, plays as music through the voice handle (a
/// subtitle when the voice is not valid), and news plays as media 7 from
/// the sound folder and the file. Without one, a station without flags
/// `0x20`, `0x80` and `0x10` and with the voice not playing plays the
/// static through the voice handle. The voice gets the volume unless music
/// started it.
pub fn fallout_radio_pipboy_update(e: &mut Engine, force: u32) {
    let force = low_byte(force);
    e.with_stack(0x1e0, |e, frame| {
        // The frame is EBP - 0x1e0.
        let f = frame.addr();
        let at = |offset: u32| f + 0x1e0 - offset;
        let strength = if pipboy_station(e) != 0 {
            let power = low_byte(typed_call!(
                FAMILY,
                0x0083_3c20,
                fn_00833c20(e, pipboy_state(e))
            ));
            power_volume(e, power)
        } else {
            0.0f32.to_bits()
        };
        let mut volume_set = false;
        if pipboy_station(e) != 0
            && typed_call!(FAMILY, 0x0083_3bc0, fn_00833bc0(e, pipboy_state(e)))
        {
            let message = at(0x1c);
            let temporary = at(0x28);
            e.call(STRING_CONSTRUCT, &args![message]);
            let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
            e.call(
                AUDIO_SOUND_BY_NAME,
                &args![audio, temporary, SOUND_SIGNAL_LOST, 0x0010_0121u32],
            );
            e.call(SOUND_HANDLE_PLAY, &args![temporary, 0u32]);
            let station = pipboy_station(e);
            let reference = e.mem.u32(station);
            let name = e.call(REFERENCE_NAME, &args![reference]).u32();
            let format = e.call(SETTING_TEXT, &args![SETTING_SIGNAL_LOST]).u32();
            e.call(STRING_FORMAT, &args![message, format, name]);
            let station = pipboy_station(e);
            e.set_global(LOST_PIPBOY_STATION, station);
            typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
            stop_and_release(e, PIPBOY_HANDLE_638);
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, message));
            let hud = e.global::<u32>(HUD);
            let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
            e.call(
                HUD_SHOW,
                &args![hud, text, 0u32, DISCOVERY_TEXT, 0u32, time, 0u32],
            );
            e.call(SOUND_HANDLE_DESTRUCTOR, &args![temporary]);
            e.call(STRING_DESTROY, &args![message]);
            return;
        }
        if pipboy_station(e) != 0
            && (typed_call!(FAMILY, 0x0083_3c20, fn_00833c20(e, pipboy_state(e))) & 0xff) < 100
        {
            if e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_638]).u32() & 0xff == 0 {
                stop_and_release(e, PIPBOY_HANDLE_638);
                load_named_sound(e, PIPBOY_HANDLE_638, STATIC_SOUND, 0x0010_0031);
                e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_638, 0u32]);
            }
            let power = low_byte(typed_call!(
                FAMILY,
                0x0083_3c20,
                fn_00833c20(e, pipboy_state(e))
            ));
            let volume = static_volume(e, power);
            e.call(
                SOUND_SET_VOLUME,
                &args![PIPBOY_HANDLE_638, x87_quiet_bits(volume)],
            );
        } else if pipboy_station(e) != 0
            && typed_call!(FAMILY, 0x0083_3c20, fn_00833c20(e, pipboy_state(e))) & 0xff == 100
            && e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_638]).u32() & 0xff != 0
        {
            stop_and_release(e, PIPBOY_HANDLE_638);
        }
        if pipboy_station(e) != 0
            && e.mem.u32(pipboy_station(e) + 0x10) as i32 <= 0
            && e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_5BC]).u32() & 0xff != 0
            && e.call(SOUND_DURATION, &args![PIPBOY_HANDLE_5BC]).u32() != 0
        {
            let duration = e.call(SOUND_DURATION, &args![PIPBOY_HANDLE_5BC]).u32();
            let station = pipboy_station(e);
            e.mem.set_u32(station + 0x10, duration);
        }
        let talking = pipboy_station(e) != 0
            && e.mem.u32(pipboy_station(e) + 4) != 0
            && ((!typed_call!(
                FAMILY,
                0x0083_0750,
                super::media::fallout_audio_media_media_is_playing(e, 7, true)
            ) && e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_5BC]).u32() & 0xff == 0)
                || force != 0);
        if talking {
            let conversation = e.mem.u32(pipboy_station(e) + 4);
            let item = current_response(e, conversation);
            if item == 0 {
                return;
            }
            let mut news = false;
            let mut music = false;
            if current_response(e, item) == 0 {
                e.call(FIRST_RESPONSE, &args![item]);
            }
            let response = current_response(e, item);
            let with_form = response != 0 && {
                let response = current_response(e, item);
                typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0
            };
            if with_form && typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                news = true;
                if pipboy_station(e) != 0 {
                    typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 1));
                }
            } else if pipboy_station(e) != 0 {
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
            }
            let has_text = current_response(e, item) != 0 && {
                let response = current_response(e, item);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0
            };
            if has_text {
                let response = current_response(e, item);
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let length = e.call(LIST_COUNT, &args![text]).u32();
                music = length > 2 && {
                    let response = current_response(e, item);
                    let list = e.call(RESPONSE_LIST, &args![response]).u32();
                    e.call(RESPONSE_LIST_TEST, &args![list, 0u32]).u32() & 0xff != 0
                };
                if !music {
                    let response = current_response(e, item);
                    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0 {
                        let response = current_response(e, item);
                        let form =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                        let file = e.call(SOUND_FILE_NAME, &args![form]).u32();
                        if e.call(STRSTR, &args![file, TEXT_WAV]).u32() != 0 {
                            music = true;
                        }
                    }
                }
            }
            let _elapsed = audio_time(e).wrapping_sub(e.mem.u32(pipboy_station(e) + 0xc));
            if music {
                let response = current_response(e, item);
                let has_form =
                    typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response)) != 0;
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if has_form {
                    let response = current_response(e, item);
                    let form =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                    let response = current_response(e, item);
                    let form_again =
                        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                    let file = e.call(SOUND_FILE_NAME, &args![form_again]).u32();
                    load_voice_file(e, file, form);
                } else {
                    let response = current_response(e, item);
                    let list = e.call(RESPONSE_LIST, &args![response]).u32();
                    let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
                    load_voice_file(e, file, 0);
                }
                let station = pipboy_station(e);
                e.call(
                    SOUND_SET_COMPLETION,
                    &args![PIPBOY_HANDLE_5BC, COMPLETION_CALLBACK, station],
                );
                let start = e.mem.u32(pipboy_station(e) + 0xc);
                e.call(SOUND_SET_SYNCH_START, &args![PIPBOY_HANDLE_5BC, start]);
                set_voice_volume(e, strength);
                volume_set = true;
                e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_5BC, 0u32]);
                if e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_5BC]).u32() & 0xff == 0 {
                    show_subtitle(e, item, at(0x184));
                }
            }
            if news && typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                let buffer = at(0x154);
                let path = at(0x15c);
                let response = current_response(e, item);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, response));
                let file = e.call(SOUND_FILE_NAME, &args![form]).u32();
                e.call(
                    FORMAT_BOUNDED,
                    &args![buffer, 0x104u32, TEXT_TWO_STRINGS, TEXT_SOUND_PATH, file],
                );
                e.call(STRING_FROM_TEXT, &args![path, buffer]);
                let start = e.mem.u32(pipboy_station(e) + 0xc);
                typed_call!(
                    FAMILY,
                    0x0083_00c0,
                    super::media::fn_008300c0(e, 7, Ptr::new(buffer), 0x1f4, 0, 1, 0.0f32, start)
                );
                e.call(COPY_BOUNDED, &args![SAVED_STRING, 0x104u32, buffer]);
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 1));
                if e.mem.u32(pipboy_station(e) + 0x10) as i32 <= 0
                    && typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7)) != 0
                {
                    let duration =
                        typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7));
                    let station = pipboy_station(e);
                    e.mem.set_u32(station + 0x10, duration);
                }
                e.call(STRING_DESTROY, &args![path]);
            } else {
                typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
            }
            if !news && !music {
                let station = pipboy_station(e);
                e.mem.set_u32(station + 0x10, 1);
            }
        } else if !typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, pipboy_state(e)))
            && !typed_call!(FAMILY, 0x0083_3c00, fn_00833c00(e, pipboy_state(e)))
            && !typed_call!(FAMILY, 0x0083_3be0, fn_00833be0(e, pipboy_state(e)))
            && e.call(SOUND_IS_PLAYING, &args![PIPBOY_HANDLE_5BC]).u32() & 0xff == 0
        {
            stop_and_release(e, PIPBOY_HANDLE_5BC);
            load_named_sound(e, PIPBOY_HANDLE_5BC, STATIC_SOUND, 0x0010_0031);
            e.call(SOUND_SET_FLAG, &args![PIPBOY_HANDLE_5BC, 1u32]);
            e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_5BC, 0u32]);
            typed_call!(FAMILY, 0x0083_3c90, fn_00833c90(e, pipboy_state(e), 1));
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, pipboy_state(e), 0));
        }
        if !volume_set {
            set_voice_volume(e, strength);
        }
    });
}

/// The subtitle of `PipboyUpdate` (`00705210`).
fn show_subtitle(e: &mut Engine, item: u32, handle_copy: u32) {
    let player = e.global::<u32>(PLAYER);
    let position = e.vcall(player, 0x1f4, &args![]).u32();
    let point: Vec<u32> = (0..3).map(|i| e.mem.u32(position + i * 4)).collect();
    e.call(SOUND_HANDLE_ASSIGN, &args![handle_copy, PIPBOY_HANDLE_5BC]);
    let handle: Vec<u32> = (0..3).map(|i| e.mem.u32(handle_copy + i * 4)).collect();
    let response = current_response(e, item);
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    e.call(
        SHOW_SUBTITLE,
        &args![text, handle[0], handle[1], handle[2], point[0], point[1], point[2], player, 0u32],
    );
}

// Typed from 00833bc0
/// Whether flag `4` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833bc0(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 4)
}

// Typed from 00833be0
/// Whether flag `0x10` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833be0(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x10)
}

// Typed from 00833c00
/// Whether flag `0x80` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00833c00(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 0x80)
}

// Typed from 00833c20
/// `cStationPower`, in `AL`; the code loads `this` into `EAX` first, so the
/// upper bytes of the result are `this`'s.
pub fn fn_00833c20(e: &mut Engine, this: Ptr) -> u32 {
    let power = e.mem.u8(this.addr() + STATE_POWER);
    (this.addr() & !0xff) | u32::from(power)
}

// Typed from 00833c40
/// Sets (`on`) or clears flag 8 of `iStationFlags`.
pub fn fn_00833c40(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 8, on);
}

// Typed from 00833c90
/// Sets (`on`) or clears flag `0x40` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00833c90(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x40, on);
}

// Typed from 00833ce0
/// Unnamed in the engine map (no arguments): the byte at `011dd437`, in `AL`.
pub fn fn_00833ce0(e: &mut Engine) -> u8 {
    e.global(PIPBOY_STATE_BYTE)
}

// Typed from 00833cf0
/// Unnamed in the engine map (no arguments): the byte at `011dcfa4`, in `AL`.
pub fn fn_00833cf0(e: &mut Engine) -> u8 {
    e.global(DIALOGUE_MENU_BYTE)
}

// Typed from 00833d00
/// `FalloutRadio::UpdateStations` (Xbox PDB, cdecl). With `full`: the
/// stations in range of the player (a reference list and a float list)
/// are walked and each new one (not pending-disabled, not yet reported) is
/// reported with a message (unless the skip byte is set) and remembered;
/// the skip byte is cleared. Then for each station: with `full` and the
/// station in range, its power is computed from the range values
/// (`0056b190`, `0056b1d0`, the signal setting `011dd580`, x87) and stored
/// (`00458b30`) and flag 4 cleared; out of range, flag 4 is set and the
/// power 0. A station in range that is the lost Pip-Boy station is
/// reported and handed back to the Pip-Boy. Each station is then updated
/// (`00834260`). Nothing while shutting down.
pub fn fallout_radio_update_stations(e: &mut Engine, full: u8) {
    if float_precision() {
        update_stations_in::<f32>(e, full);
    } else {
        update_stations_in::<f64>(e, full);
    }
}

fn update_stations_in<R: Real>(e: &mut Engine, full: u8) {
    e.with_stack(0x10, |e, lists| {
        let references = lists.addr();
        let ranges = lists.addr() + 8;
        e.call(LIST_CONSTRUCTOR, &args![references]);
        typed_call!(FAMILY, 0x0083_73d0, fn_008373d0(e, Ptr::new(ranges)));
        if shutting_down(e) {
            e.call(FLOAT_LIST_DESTRUCTOR, &args![ranges]);
            e.call(LIST_DESTRUCTOR, &args![references]);
            return;
        }
        if full != 0 {
            report_new_stations(e, references, ranges);
        }
        let signal = e.call(SETTING_FLOAT_ADDRESS, &args![SIGNAL_SETTING]).u32();
        let mut falloff = (R::ONE - R::load(e.mem.u32(signal))).store();
        let mut node = STATION_LIST;
        while node != 0 && !is_empty(e, node) {
            let mut reference_node = references;
            let mut range_node = ranges;
            let mut found = false;
            let station = item_of(e, node);
            if station != 0 {
                while full != 0 && reference_node != 0 && range_node != 0 {
                    if item_of(e, reference_node) != e.mem.u32(station) {
                        reference_node = next_of(e, reference_node);
                        range_node = next_of(e, range_node);
                        continue;
                    }
                    found = true;
                    typed_call!(
                        FAMILY,
                        0x0083_4210,
                        fn_00834210(e, Ptr::new(station + STATION_STATE), 0)
                    );
                    let slot =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, range_node));
                    let range = x87_quiet_bits(e.mem.u32(slot));
                    let value = e.call(STATION_RANGE, &args![e.mem.u32(station)]).f64();
                    let station_range = R::narrow(value).store();
                    let power =
                        update_stations_power::<R>(e, station, range, station_range, &mut falloff);
                    e.call(
                        STATE_SET_POWER,
                        &args![station + STATION_STATE, u32::from(power)],
                    );
                    reference_node = 0;
                    range_node = 0;
                }
                if full != 0 && !found {
                    typed_call!(
                        FAMILY,
                        0x0083_4210,
                        fn_00834210(e, Ptr::new(station + STATION_STATE), 1)
                    );
                    e.call(STATE_SET_POWER, &args![station + STATION_STATE, 0u32]);
                }
                if found && e.global::<u32>(LOST_PIPBOY_STATION) == station {
                    e.with_stack(0x14, |e, locals| {
                        let text = locals.addr();
                        let handle = locals.addr() + 8;
                        e.call(STRING_CONSTRUCT, &args![text]);
                        play_discovery_sound(e, handle);
                        show_discovery(e, text, e.mem.u32(station));
                        e.call(PIPBOY_RADIO_ENABLE, &args![1u32]);
                        e.call(SET_PIPBOY_STATION, &args![e.mem.u32(station), 0u32]);
                        e.set_global(LOST_PIPBOY_STATION, 0u32);
                        e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
                        e.call(STRING_DESTROY, &args![text]);
                    });
                }
                typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
            }
            node = next_of(e, node);
        }
        e.call(FLOAT_LIST_CLEAR, &args![ranges]);
        e.call(LIST_CLEAR, &args![references]);
        e.call(FLOAT_LIST_DESTRUCTOR, &args![ranges]);
        e.call(LIST_DESTRUCTOR, &args![references]);
    });
}

/// Plays the new-station sound into the handle on the stack (flags
/// `0x100121`, `Play(0)` on the handle).
fn play_discovery_sound(e: &mut Engine, handle: u32) {
    let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
    e.call(
        AUDIO_SOUND_BY_NAME,
        &args![audio, handle, DISCOVERY_SOUND, 0x0010_0121u32],
    );
    e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
}

/// Formats the station's name with the setting `011d4348` into the string
/// and shows it as a message.
fn show_discovery(e: &mut Engine, text: u32, reference: u32) {
    let name = e.call(REFERENCE_NAME, &args![reference]).u32();
    let format = e.call(SETTING_STRING, &args![DISCOVERY_SETTING]).u32();
    e.call(STRING_FORMAT, &args![text, format, name]);
    let time = x87_quiet_bits(e.global::<u32>(MESSAGE_TIME));
    let c_str = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
    e.call(
        SHOW_MESSAGE,
        &args![c_str, 0u32, DISCOVERY_TEXT, 0u32, time, 0u32],
    );
}

/// The `full` part of [`fallout_radio_update_stations`] that reports the
/// stations newly in range.
fn report_new_stations(e: &mut Engine, references: u32, ranges: u32) {
    let player = e.global::<u32>(PLAYER);
    e.call(STATIONS_IN_RANGE, &args![player, references, ranges]);
    let mut node = references;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let reference = item_of(e, node);
        let skip = typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) && {
            let reference = item_of(e, node);
            !e.call(PENDING_ENABLED, &args![reference]).bool()
        };
        if !skip {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if !e.call(LIST_CONTAINS, &args![DISCOVERED_LIST, slot]).bool() {
                if e.global::<u8>(SKIP_DISCOVERY_MESSAGE) == 0 {
                    e.with_stack(0x14, |e, locals| {
                        let text = locals.addr();
                        let handle = locals.addr() + 8;
                        e.call(STRING_CONSTRUCT, &args![text]);
                        play_discovery_sound(e, handle);
                        let reference = item_of(e, node);
                        show_discovery(e, text, reference);
                        e.call(SOUND_HANDLE_DESTRUCTOR, &args![handle]);
                        e.call(STRING_DESTROY, &args![text]);
                    });
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.call(LIST_ADD_HEAD, &args![DISCOVERED_LIST, slot]);
            }
        }
        node = next_of(e, node);
    }
    e.set_global(SKIP_DISCOVERY_MESSAGE, 0u8);
}

// Typed from 00834210
/// Sets (`on`) or clears flag 4 of `iStationFlags`.
pub fn fn_00834210(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 4, on);
}

/// Runs the result script of the response's topic info unless its test
/// (`00579200`) passes, then starts its first response and restarts the
/// item in 50 ms.
fn start_response(e: &mut Engine, station: u32) {
    let conversation = e.mem.u32(station + 4);
    let response = e.call(CURRENT_RESPONSE, &args![conversation]).u32();
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response)) != 0 {
        let conversation = e.mem.u32(station + 4);
        let response = e.call(CURRENT_RESPONSE, &args![conversation]).u32();
        let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
        if !e.call(TOPIC_INFO_TEST, &args![info]).bool() {
            let reference = e.mem.u32(station);
            let conversation = e.mem.u32(station + 4);
            let response = e.call(CURRENT_RESPONSE, &args![conversation]).u32();
            let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
            e.call(RUN_RESULT, &args![info, 0u32, reference]);
        }
    }
    let conversation = e.mem.u32(station + 4);
    let response = e.call(CURRENT_RESPONSE, &args![conversation]).u32();
    e.call(FIRST_RESPONSE, &args![response]);
    let now = audio_time(e);
    e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
    e.mem.set_u32(station + 0x10, 0);
}

/// Stops and releases every user's sound handle.
fn stop_users(e: &mut Engine, station: u32) {
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        e.call(SOUND_HANDLE_STOP, &args![receiver + 4]);
        let receiver = item_of(e, node);
        e.call(SOUND_HANDLE_RELEASE, &args![receiver + 4]);
        node = next_of(e, node);
    }
}

// Typed from 00834260
/// Updates one station (cdecl; `FalloutRadio::UpdateStation` by the name
/// it enters the radio's critical section `011dd5e8` with). Nothing for a
/// null station or reference. The body is [`update_station`]: it pauses or
/// stops the users when the station is disabled or the radio paused or
/// resumed, moves the conversation on when the item is over, and otherwise
/// gives each playing user its position, static and voice, leaving the
/// critical section at the end.
pub fn fn_00834260(e: &mut Engine, station: u32) {
    if station == 0 || e.mem.u32(station) == 0 {
        return;
    }
    e.with_stack(0x210, |e, frame| {
        let ebp = frame.addr() + 0x210;
        if float_precision() {
            update_station_in::<f32>(e, station, ebp);
        } else {
            update_station_in::<f64>(e, station, ebp);
        }
    });
}

/// The body of [`fn_00834260`]; `ebp` is the end of the modelled frame
/// (the address-taken locals sit below it at the exe's offsets).
fn update_station_in<R: Real>(e: &mut Engine, station: u32, ebp: u32) {
    let listener = ebp - 0x24;
    let position = ebp - 0x5c;
    let path = ebp - 0x17c;
    let extension = ebp - 0x184;
    let difference = ebp - 0x1a8;
    let state = station + STATION_STATE;
    let mut has_voice_file = false;
    let mut has_alternative = false;
    let mut pipboy_updated = false;
    let disabled = typed_call!(
        leaf::FAMILY,
        0x0044_0da0,
        leaf::form_flag_800(e, e.mem.u32(station))
    );
    let paused = e.global::<u32>(RADIO_STATE) & 1 != 0;
    let resumed = e.global::<u32>(RADIO_STATE) & 2 != 0;
    let is_pipboy = station == e.global::<u32>(CURRENT_PIPBOY_STATION);
    let mut range = x87_quiet_bits(e.global::<u32>(DEFAULT_RANGE));
    let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
    e.call(AUDIO_LISTENER_POSITION, &args![audio, listener]);
    e.call(
        ENTER_CRITICAL_SECTION,
        &args![RADIO_CRITICAL_SECTION, UPDATE_STATION_NAME],
    );
    let mut response = if e.mem.u32(station + 4) != 0 {
        e.call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
            .u32()
    } else {
        0
    };
    if shutting_down(e) {
        return;
    }
    if !is_pipboy && is_empty(e, station + STATION_USERS) {
        e.call(LEAVE_CRITICAL_SECTION, &args![RADIO_CRITICAL_SECTION]);
        return;
    }
    let mut sound = e.global::<u32>(ATTENUATION_SOUND);
    if e.mem.u32(station) != 0 {
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, e.mem.u32(station))
        );
        let source = e
            .call(
                RTTI_CAST,
                &args![form, 0i32, TYPE_FORM_BASE, TYPE_SOUND_SOURCE, 0i32],
            )
            .u32();
        if source != 0 && e.call(SOUND_SOURCE_CAST, &args![source]).u32() != 0 {
            sound = e.call(SOUND_SOURCE_CAST, &args![source]).u32();
        }
    }
    if disabled || paused || resumed {
        pause_or_stop(e, station, disabled, paused, resumed, is_pipboy);
        e.call(LEAVE_CRITICAL_SECTION, &args![RADIO_CRITICAL_SECTION]);
        return;
    }
    if e.mem.i32(state + STATE_ITEM_DURATION) <= 0 && is_pipboy {
        if e.call(SOUND_IS_VALID, &args![PIPBOY_HANDLE_5BC]).bool() {
            let duration = e.call(SOUND_DURATION, &args![PIPBOY_HANDLE_5BC]).u32();
            e.mem.set_u32(station + 0x10, duration);
        } else if response != 0 {
            let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current)) != 0
                && typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7)) != 0
            {
                let duration = typed_call!(FAMILY, 0x0083_08c0, super::media::fn_008308c0(e, 7));
                e.mem.set_u32(station + 0x10, duration);
            }
        }
    }
    let now = audio_time(e);
    if e.mem.u32(station + 0xc) > now.wrapping_add(100) {
        e.mem.set_u32(station + 0xc, now);
    }
    if e.mem.i32(station + 0x10) > 0
        && e.mem
            .u32(station + 0xc)
            .wrapping_add(e.mem.u32(station + 0x10))
            < now
    {
        if e.mem.u32(station + 4) != 0
            && e.call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
                .u32()
                != 0
        {
            if e.call(NEXT_ITEM, &args![e.mem.u32(station + 4)]).bool() {
                start_response(e, station);
                if is_empty(e, station + STATION_USERS)
                    && e.global::<u32>(CURRENT_PIPBOY_STATION) == 0
                {
                    typed_call!(FAMILY, 0x0083_2490, fn_00832490(e, Ptr::new(state), 1));
                }
            } else {
                let conversation = e.mem.u32(station + 4);
                delete_conversation(e, conversation);
                e.mem.set_u32(station + 4, 0);
                response = 0;
                e.mem.set_u32(station + 0xc, 0);
                e.mem.set_u32(station + 0x10, 0);
                if typed_call!(FAMILY, 0x0083_3c00, fn_00833c00(e, Ptr::new(state))) {
                    typed_call!(FAMILY, 0x0083_5690, fn_00835690(e, Ptr::new(state), 0));
                }
            }
            stop_users(e, station);
            if station == e.global::<u32>(CURRENT_PIPBOY_STATION) {
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                    typed_call!(
                        FAMILY,
                        0x0083_04a0,
                        super::media::fallout_audio_media_media_close(e)
                    );
                    typed_call!(FAMILY, 0x0083_25a0, fn_008325a0(e, 1));
                    typed_call!(
                        FAMILY,
                        0x0083_00c0,
                        super::media::fn_008300c0(e, 7, Ptr::new(0), 0x3e8, 0, 0, 0.0f32, 0)
                    );
                    typed_call!(FAMILY, 0x0083_04c0, super::media::fn_008304c0(e));
                }
            }
        }
        if e.mem.u32(station + 4) == 0
            || e.call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
                .u32()
                == 0
        {
            if typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, Ptr::new(state))) {
                typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), 1));
                typed_call!(FAMILY, 0x0083_7060, fn_00837060(e, station, 0));
                e.call(PRECACHE_SOUNDS, &args![e.mem.u32(station + 4)]);
                e.call(FIRST_ITEM, &args![e.mem.u32(station + 4)]);
                if e.call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
                    .u32()
                    != 0
                {
                    response = e
                        .call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
                        .u32();
                    start_response(e, station);
                    stop_users(e, station);
                    if station == e.global::<u32>(CURRENT_PIPBOY_STATION) {
                        stop_and_release(e, PIPBOY_HANDLE_5BC);
                    }
                }
            } else {
                typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, Ptr::new(state), 0));
            }
        }
    }
    if e.mem.u32(station + 4) != 0
        && e.call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
            .u32()
            != 0
    {
        response = e
            .call(CURRENT_RESPONSE, &args![e.mem.u32(station + 4)])
            .u32();
        if e.call(CURRENT_RESPONSE, &args![response]).u32() == 0
            && !e.call(NEXT_RESPONSE, &args![response]).bool()
        {
            let now = audio_time(e);
            e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
            e.mem.set_u32(station + 0x10, 1);
        }
    }
    let byte = e.call(STATE_VALUE_WORD, &args![state]).u32() & 0xff;
    e.call(STATE_SET_VALUE, &args![state, byte]);
    let power = low_byte(typed_call!(
        FAMILY,
        0x0083_3c20,
        fn_00833c20(e, Ptr::new(state))
    ));
    let static_on = power < 100;
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if e.mem.u8(receiver + 0x1c) == 0 {
            node = next_of(e, node);
            continue;
        }
        if e.mem.i32(station + 0x10) <= 0 {
            let receiver = item_of(e, node);
            if e.call(SOUND_IS_VALID, &args![receiver + 4]).bool() {
                let receiver = item_of(e, node);
                if e.call(SOUND_DURATION, &args![receiver + 4]).u32() != 0 {
                    let receiver = item_of(e, node);
                    let duration = e.call(SOUND_DURATION, &args![receiver + 4]).u32();
                    e.mem.set_u32(station + 0x10, duration);
                }
            }
        }
        for i in 0..3 {
            let word = e.mem.u32(NO_POSITION + 4 * i);
            e.mem.set_u32(position + 4 * i, word);
        }
        for i in 0..3 {
            let largest = x87_quiet_bits(e.global::<u32>(LARGEST_FLOAT));
            e.mem.set_u32(position + 4 * i, largest);
        }
        let receiver = item_of(e, node);
        if receiver != 0 && e.mem.u32(receiver) != 0 {
            let radio = radio_of(e, node);
            let at = e.vcall(radio, 0x1f4, &args![]).u32();
            for i in 0..3 {
                let word = e.mem.u32(at + 4 * i);
                e.mem.set_u32(position + 4 * i, word);
            }
        } else if receiver != 0 {
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
            node = next_of(e, node);
            continue;
        }
        if out_of_reach(e, node) {
            let receiver = item_of(e, node);
            e.call(SOUND_SET_VOLUME, &args![receiver + 4, 0.0f32]);
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
        }
        if item_of(e, node) != 0 {
            let receiver = item_of(e, node);
            if e.call(SOUND_IS_VALID, &args![receiver + 4]).bool() {
                let handle = item_of(e, node) + 4;
                set_position(e, handle, position);
            }
        }
        update_static(e, node, power, static_on, position);
        let receiver = item_of(e, node);
        let can_start = response != 0
            && !e.call(SOUND_IS_VALID, &args![receiver + 4]).bool()
            && typed_call!(FAMILY, 0x0083_5650, fn_00835650(e, Ptr::new(state)))
            && receiver_byte(e, node, 0x1c) != 0
            && radio_of(e, node) != 0;
        if !can_start {
            let receiver = item_of(e, node);
            if e.mem.u32(receiver) == 0 {
                e.mem.set_u8(receiver + 0x1c, 0);
            }
            node = next_of(e, node);
            continue;
        }
        if e.call(CURRENT_RESPONSE, &args![response]).u32() == 0 {
            if !e.call(NEXT_RESPONSE, &args![response]).bool()
                && !e.call(FIRST_RESPONSE, &args![response]).bool()
            {
                let now = audio_time(e);
                e.mem.set_u32(station + 0xc, now.wrapping_add(0x32));
                e.mem.set_u32(station + 0x10, 1);
            }
            node = next_of(e, node);
            continue;
        }
        let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
        if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current)) != 0 {
            has_voice_file = true;
        }
        let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
        if current != 0 {
            let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                let list = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                let count = e.call(LIST_COUNT, &args![list]).u32();
                has_alternative = count > 1 && {
                    let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
                    let alternatives = e.call(RESPONSE_LIST, &args![current]).u32();
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, alternatives)) != 0
                };
            }
        }
        if has_voice_file {
            let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
            let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, current));
            let name = e.call(SOUND_FILE_NAME, &args![form]).u32();
            e.call(COPY_BOUNDED, &args![path, 0x104u32, name]);
            if e.call(STRING_FIND, &args![path, VOICE_SUFFIX]).u32() == 0 {
                let dot = e.call(STRING_FIND_LAST, &args![path, 0x2ei32]).u32();
                if dot != 0 {
                    e.call(COPY_BOUNDED, &args![extension, 4u32, dot + 1]);
                    e.mem.set_u8(dot, 0);
                    e.call(APPEND_BOUNDED, &args![path, 0x104u32, VOICE_SUFFIX]);
                    e.call(APPEND_BOUNDED, &args![path, 0x104u32, extension]);
                }
            }
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 1));
        } else if has_alternative {
            let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
            let alternatives = e.call(RESPONSE_LIST, &args![current]).u32();
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, alternatives));
            e.call(COPY_BOUNDED, &args![path, 0x104u32, text]);
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 0));
        } else {
            e.mem.set_u32(station + 0x10, 1);
            node = next_of(e, node);
            typed_call!(FAMILY, 0x0083_3c40, fn_00833c40(e, Ptr::new(state), 0));
            continue;
        }
        let mut voice_match = false;
        let mut is_actor_speaker = false;
        let mut actor = 0u32;
        let radio = radio_of(e, node);
        if radio != 0 && is_actor(e, radio) {
            actor = radio_of(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response)) != 0 {
                let voice = e.call(ACTOR_VOICE_TYPE, &args![actor]).u32();
                let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, response));
                if voice == e.call(TOPIC_INFO_SPEAKER, &args![info]).u32() {
                    voice_match = true;
                }
            }
            if e.vcall(actor, 0x21c, &args![]).bool() {
                is_actor_speaker = true;
            }
        }
        if sound != 0 && !is_actor_speaker {
            let byte = e.call(SOUND_FORM_BYTE, &args![sound]).u8();
            range = R::narrow(f64::from(byte) * e.global::<f64>(RANGE_SCALE)).store();
        } else if is_actor_speaker {
            let setting = e
                .call(SETTING_FLOAT_ADDRESS, &args![ACTOR_RANGE_SETTING])
                .u32();
            range =
                R::narrow(R::load(e.mem.u32(setting)).wide() * e.global::<f64>(ACTOR_RANGE_SCALE))
                    .store();
        }
        let away = e
            .call(VECTOR_SUBTRACT, &args![listener, difference, position])
            .u32();
        let distance = e.call(VECTOR_LENGTH, &args![away]).f64();
        // FCOMPP; TEST AH,5; JP: a user beyond the range (the range below
        // the distance) is skipped; NaN is not.
        if R::load(range).wide() < distance {
            node = next_of(e, node);
            continue;
        }
        audio_time(e);
        if actor != 0 && voice_match {
            speak_with_actor(e, actor, node, response, path);
        } else {
            let voice = Voice {
                station,
                sound,
                is_actor_speaker,
                power,
                position,
                path,
                ebp,
            };
            play_voice_file(e, node, &voice);
        }
        if is_pipboy && receiver_byte(e, node, 0x1d) == 0 && !pipboy_updated {
            pipboy_updated = true;
            typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 1));
        }
        if receiver_byte(e, node, 0x1d) != 0 {
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1d, 0);
        }
        node = next_of(e, node);
    }
    if station == e.global::<u32>(CURRENT_PIPBOY_STATION) && !pipboy_updated {
        typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 0));
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![RADIO_CRITICAL_SECTION]);
}

/// Whether a user's radio is out of the player's reach: another
/// worldspace (when the player has one), or, when the player's object
/// passes `00425fd0`, another object (`008d6f30`).
fn out_of_reach(e: &mut Engine, node: u32) -> bool {
    let player = e.global::<u32>(PLAYER);
    if e.call(REFERENCE_WORLD_SPACE, &args![player]).u32() != 0 {
        let player = e.global::<u32>(PLAYER);
        let mine = e.call(REFERENCE_WORLD_SPACE, &args![player]).u32();
        let radio = radio_of(e, node);
        if mine != e.call(REFERENCE_WORLD_SPACE, &args![radio]).u32() {
            return true;
        }
    }
    let player = e.global::<u32>(PLAYER);
    let object = e.call(PLAYER_OBJECT, &args![player]).u32();
    if !e.call(PLAYER_OBJECT_TEST, &args![object]).bool() {
        return false;
    }
    let radio = radio_of(e, node);
    let theirs = e.call(PLAYER_OBJECT, &args![radio]).u32();
    let player = e.global::<u32>(PLAYER);
    theirs != e.call(PLAYER_OBJECT, &args![player]).u32()
}

/// Sets a handle's position from the three floats at `position` (each
/// copied as an `FLD`/`FSTP` copy).
fn set_position(e: &mut Engine, handle: u32, position: u32) {
    let x = x87_quiet_bits(e.mem.u32(position));
    let y = x87_quiet_bits(e.mem.u32(position + 4));
    let z = x87_quiet_bits(e.mem.u32(position + 8));
    e.call(SOUND_SET_POSITION, &args![handle, x, y, z]);
}

/// The disabled / paused / resumed part of [`fn_00834260`].
fn pause_or_stop(
    e: &mut Engine,
    station: u32,
    disabled: bool,
    paused: bool,
    resumed: bool,
    is_pipboy: bool,
) {
    let mut node = station + STATION_USERS;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        if e.call(SOUND_IS_VALID, &args![receiver + 4]).bool() {
            if disabled {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    e.call(SOUND_HANDLE_STOP, &args![receiver + offset]);
                    let receiver = item_of(e, node);
                    e.call(SOUND_HANDLE_RELEASE, &args![receiver + offset]);
                }
            } else if paused {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    e.call(SOUND_PAUSE, &args![receiver + offset]);
                }
            } else if resumed && receiver_byte(e, node, 0x1c) != 0 {
                for offset in [4u32, 0x10] {
                    let receiver = item_of(e, node);
                    e.call(SOUND_HANDLE_PLAY, &args![receiver + offset, 0u32]);
                }
            }
        }
        node = next_of(e, node);
    }
    if !is_pipboy {
        return;
    }
    if disabled {
        typed_call!(FAMILY, 0x0083_24e0, fallout_radio_pipboy_radio_enable(e, 0));
    }
    let current = e.global::<u32>(CURRENT_PIPBOY_STATION);
    if current != 0
        && typed_call!(
            FAMILY,
            0x0083_5670,
            fn_00835670(e, Ptr::new(current + STATION_STATE))
        )
    {
        if paused {
            e.call(SOUND_PAUSE, &args![PIPBOY_HANDLE_638]);
            typed_call!(
                FAMILY,
                0x0083_05e0,
                super::media::fallout_audio_media_media_pause(e)
            );
        } else if resumed {
            e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_638, 0u32]);
            typed_call!(
                FAMILY,
                0x0083_0610,
                super::media::fallout_audio_media_media_un_pause(e)
            );
        }
    } else if paused {
        e.call(SOUND_PAUSE, &args![PIPBOY_HANDLE_638]);
        e.call(SOUND_PAUSE, &args![PIPBOY_HANDLE_5BC]);
    } else if resumed {
        e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_638, 0u32]);
        e.call(SOUND_HANDLE_PLAY, &args![PIPBOY_HANDLE_5BC, 0u32]);
    }
}

/// The static of a user in [`fn_00834260`]: started (`0107ce34`) when the
/// power is below 100 and none plays, kept at the power's volume and the
/// position while it plays, stopped when the power is back to 100.
fn update_static(e: &mut Engine, node: u32, power: u8, static_on: bool, position: u32) {
    let handle = item_of(e, node) + 0x10;
    if static_on && !e.call(SOUND_IS_VALID, &args![handle]).bool() {
        let handle = item_of(e, node) + 0x10;
        stop_and_release(e, handle);
        e.with_stack(0xc, |e, temporary| {
            let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
            let created = e
                .call(
                    AUDIO_SOUND_BY_NAME,
                    &args![audio, temporary, STATIC_SOUND, 0x0010_0012u32],
                )
                .u32();
            let handle = item_of(e, node) + 0x10;
            e.call(SOUND_HANDLE_ASSIGN, &args![handle, created]);
            e.call(SOUND_HANDLE_DESTRUCTOR, &args![temporary]);
        });
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_FLAG, &args![handle, 1u32]);
        let handle = item_of(e, node) + 0x10;
        set_position(e, handle, position);
        let volume = static_volume(e, power);
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_VOLUME, &args![handle, volume]);
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
    } else if static_on {
        let volume = static_volume(e, power);
        let handle = item_of(e, node) + 0x10;
        e.call(SOUND_SET_VOLUME, &args![handle, volume]);
        let handle = item_of(e, node) + 0x10;
        set_position(e, handle, position);
    } else {
        let handle = item_of(e, node) + 0x10;
        if e.call(SOUND_IS_VALID, &args![handle]).bool() {
            let handle = item_of(e, node) + 0x10;
            stop_and_release(e, handle);
        }
    }
}

/// An NPC speaking the response itself (its slot `+0x284`, the float
/// result dropped).
fn speak_with_actor(e: &mut Engine, actor: u32, node: u32, response: u32, path: u32) {
    let radio = radio_of(e, node);
    let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
    let location = e.call(RESPONSE_LOCATION, &args![current]).u32();
    let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
    let parent = e.call(RESPONSE_PARENT, &args![current]).u32();
    let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
    let info = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, current));
    let current = e.call(CURRENT_RESPONSE, &args![response]).u32();
    let object = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, current));
    let handle = item_of(e, node) + 4;
    e.vcall(
        actor,
        0x284,
        &args![
            path, handle, object, info, 0x96u32, parent, location, radio, 0u32, 0u32, 0u32, 1u32,
            1u32
        ],
    );
}

/// What [`play_voice_file`] plays and where.
struct Voice {
    station: u32,
    sound: u32,
    is_actor_speaker: bool,
    power: u8,
    position: u32,
    path: u32,
    ebp: u32,
}

/// Starts the voice file at `path` on a user's handle with the completion
/// callback, start time, position and the power's volume (an actor
/// speaker's handle also gets the two range settings).
fn play_voice_file(e: &mut Engine, node: u32, voice: &Voice) {
    let flags = 0x0050_0102u32;
    let temporary = if voice.is_actor_speaker {
        voice.ebp - 0x1b4
    } else {
        voice.ebp - 0x1c0
    };
    let audio = e.call(AUDIO_INSTANCE, &args![]).u32();
    let form = if voice.is_actor_speaker {
        0
    } else {
        voice.sound
    };
    let created = e
        .call(
            AUDIO_SOUND_BY_FILE,
            &args![audio, temporary, voice.path, flags, form],
        )
        .u32();
    let handle = item_of(e, node) + 4;
    e.call(SOUND_HANDLE_ASSIGN, &args![handle, created]);
    e.call(SOUND_HANDLE_DESTRUCTOR, &args![temporary]);
    if voice.is_actor_speaker {
        let far = e
            .call(SETTING_FLOAT_ADDRESS, &args![ACTOR_RANGE_SETTING])
            .u32();
        let far = x87_quiet_bits(e.mem.u32(far));
        let near = e
            .call(SETTING_FLOAT_ADDRESS, &args![MIN_RANGE_SETTING])
            .u32();
        let near = x87_quiet_bits(e.mem.u32(near));
        let handle = item_of(e, node) + 4;
        e.call(SOUND_SET_MIN_MAX, &args![handle, near, far]);
    }
    let handle = item_of(e, node) + 4;
    e.call(
        SOUND_SET_COMPLETION,
        &args![handle, COMPLETION_CALLBACK, voice.station],
    );
    let handle = item_of(e, node) + 4;
    let start = e.mem.u32(voice.station + 0xc);
    e.call(SOUND_SET_SYNCH_START, &args![handle, start]);
    let handle = item_of(e, node) + 4;
    set_position(e, handle, voice.position);
    let volume = power_volume(e, voice.power);
    let handle = item_of(e, node) + 4;
    e.call(SOUND_SET_VOLUME, &args![handle, volume]);
    let handle = item_of(e, node) + 4;
    e.call(SOUND_HANDLE_PLAY, &args![handle, 0u32]);
}

// Typed from 00835650
/// Whether flag 1 of `iStationFlags` is set.
pub fn fn_00835650(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 1)
}

// Typed from 00835670
/// Whether flag `8` of `iStationFlags` is set (`EAX` exactly 0 or 1).
pub fn fn_00835670(e: &mut Engine, this: Ptr) -> bool {
    station_flag(e, this.addr(), 8)
}

// Typed from 00835690
/// Sets (`on`) or clears flag `0x80` of `iStationFlags` (`thiscall`, `RET 4`).
pub fn fn_00835690(e: &mut Engine, this: Ptr, on: u8) {
    set_station_flag(e, this.addr(), 0x80, on);
}

// Typed from 008356e0
/// The first station reference in range of `reference` (the player when
/// it is 0) whose form is `form` (cdecl), from a temporary reference list
/// (`BGSTalkingActivator::GetRadioStationsInRangeOfRef`); the walk stops
/// at an empty item or one without a form. 0 when none.
pub fn fn_008356e0(e: &mut Engine, form: u32, reference: u32) -> u32 {
    e.with_stack(8, |e, list| {
        e.call(LIST_CONSTRUCTOR, &args![list]);
        let center = if reference == 0 {
            e.global::<u32>(PLAYER)
        } else {
            reference
        };
        e.call(STATIONS_IN_RANGE, &args![center, list, 0u32]);
        let mut found = 0u32;
        let mut done = false;
        let mut node = list.addr();
        while !done && node != 0 {
            let candidate = item_of(e, node);
            if candidate == 0 {
                break;
            }
            let candidate = item_of(e, node);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, candidate)) == 0 {
                break;
            }
            let candidate = item_of(e, node);
            if form == typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, candidate)) {
                found = item_of(e, node);
                done = true;
            }
            node = next_of(e, node);
        }
        e.call(LIST_DESTRUCTOR, &args![list]);
        found
    })
}

// Typed from 008357e0
/// Sets the word at +0x10 of `object` to 1 unless `skip` is set or the
/// object is null (cdecl).
pub fn fn_008357e0(e: &mut Engine, object: u32, skip: u8) {
    if skip == 0 && object != 0 {
        e.mem.set_u32(object + 0x10, 1);
    }
}

// Typed from 00835810
/// `FalloutRadio::EnableNPCRadio` (engine map; `cdecl`: the radio and the
/// station references): nothing while shutting down. The station of the
/// station's form (the age of its item computed from the audio time), else
/// a new one (`00832cb0`; one without a reference calls the import at
/// `00fdf0c8`); none stops here. The radio's receiver (a new one, 0x20
/// bytes, added to the receiver list, when it has none) gets the radio,
/// should-be-playing, just-started and is-actor set, joins the station's
/// users and the station's flag 1 is set.
pub fn fallout_radio_enable_npc_radio(e: &mut Engine, radio: u32, station_reference: u32) {
    e.with_stack(4, |e, slot| {
        let receiver = typed_call!(
            FAMILY,
            0x0083_2930,
            fallout_radio_get_active_receiver(e, radio)
        );
        e.mem.set_u32(slot.addr(), receiver);
        if shutting_down(e) {
            return;
        }
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, station_reference)
        );
        let mut station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
        if station != 0 {
            let _age = audio_time(e).wrapping_sub(e.mem.u32(station + 0xc));
        } else {
            station = typed_call!(
                FAMILY,
                0x0083_2cb0,
                fn_00832cb0(e, radio, station_reference)
            );
            if station != 0 && e.mem.u32(station) == 0 {
                e.call(RADIO_IMPORT, &[]);
            }
            if station == 0 {
                return;
            }
        }
        let mut created = false;
        if e.mem.u32(slot.addr()) == 0 {
            let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
            let receiver = if block != 0 {
                typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), receiver);
            created = true;
        }
        let receiver = e.mem.u32(slot.addr());
        e.mem.set_u32(receiver, radio);
        e.mem.set_u8(receiver + 0x1c, 1);
        e.mem.set_u8(receiver + 0x1d, 1);
        e.mem.set_u8(receiver + 0x1f, 1);
        if created {
            e.call(LIST_ADD_HEAD, &args![RECEIVER_LIST, slot]);
        }
        e.call(LIST_ADD_HEAD, &args![station + STATION_USERS, slot]);
        typed_call!(
            FAMILY,
            0x0083_2440,
            fn_00832440(e, Ptr::new(station + STATION_STATE), 1)
        );
    });
}

// Typed from 00835980
/// `FalloutRadio::DisableNPCRadio` (Xbox PDB name from the call graph,
/// cdecl): for an actor with a receiver, stops and releases its sound
/// handle and clears its playing flag and radio.
pub fn fallout_radio_disable_npc_radio(e: &mut Engine, actor: u32) {
    if !e.vcall(actor, 0x100, &args![]).bool() {
        return;
    }
    let receiver = typed_call!(
        FAMILY,
        0x0083_2930,
        fallout_radio_get_active_receiver(e, actor)
    );
    if receiver == 0 {
        return;
    }
    stop_and_release(e, receiver + 4);
    e.mem.set_u8(receiver + 0x1c, 0);
    e.mem.set_u32(receiver, 0);
}

// Typed from 008359e0
/// The broadcast state setter (unnamed in the engine map; its lock is
/// named `"FalloutRadio::SetBroadcastState"`; `cdecl`: the station
/// reference and a byte): nothing while shutting down. Inside the radio's
/// critical section, the station's form gets the byte (`00511370`); a
/// station with flag `0x20` turned off has its users' voices stopped, the
/// Pip-Boy voice stopped and media 7 restarted when it is the Pip-Boy's
/// station (unless `00833ce0`), flag `0x10` cleared and its conversation
/// deleted; then the station's flag `0x20` takes the byte.
pub fn fn_008359e0(e: &mut Engine, station_reference: u32, on: u32) {
    if shutting_down(e) {
        return;
    }
    let on = low_byte(on);
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, station_reference)
    );
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    e.call(
        ENTER_CRITICAL_SECTION,
        &args![RADIO_CRITICAL_SECTION, NAME_SET_BROADCAST_STATE],
    );
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, station_reference)
    );
    e.call(FORM_SET_BROADCAST, &args![form, u32::from(on)]);
    if station != 0 {
        let state = Ptr::new(station + STATION_STATE);
        if typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, state)) && on == 0 {
            let mut node = station + STATION_USERS;
            while node != 0 && !is_empty(e, node) {
                let receiver = item_of(e, node);
                if e.call(SOUND_IS_VALID, &args![receiver + 4]).u32() & 0xff != 0 {
                    let receiver = item_of(e, node);
                    e.call(SOUND_HANDLE_STOP, &args![receiver + 4]);
                    let receiver = item_of(e, node);
                    e.call(SOUND_HANDLE_RELEASE, &args![receiver + 4]);
                }
                node = next_of(e, node);
            }
            if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
                stop_and_release(e, PIPBOY_HANDLE_5BC);
                if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) == 0 {
                    restart_media(e);
                }
            }
            typed_call!(FAMILY, 0x0083_30b0, fn_008330b0(e, state, 0));
            let next = e.mem.u32(station + 4);
            delete_conversation(e, next);
            e.mem.set_u32(station + 4, 0);
        }
        typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, on));
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![RADIO_CRITICAL_SECTION]);
}

// Typed from 00835b90
/// Unnamed in the engine map (`cdecl`, one word: a reference): false while
/// shutting down; otherwise whether the station of the reference's form
/// (`00832830`) has its `00833040` flag, false without a station.
pub fn fn_00835b90(e: &mut Engine, reference: u32) -> u8 {
    if shutting_down(e) {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, form));
    if station == 0 {
        return 0;
    }
    u8::from(typed_call!(
        FAMILY,
        0x0083_3040,
        fn_00833040(e, Ptr::new(station.wrapping_add(STATION_STATE)))
    ))
}

// Typed from 00835be0
/// `FalloutRadio::StartRadioConversation` (engine map; `cdecl`: the station
/// reference and a topic, 0 for topic 7 of `0061a2d0`): nothing while
/// shutting down, or when the station (found in the station list until a
/// null entry, else made by `00832cb0`) is missing or its reference passes
/// `00440da0`. Inside the radio's critical section: the conversation is run
/// to its end (`NextItem`); a station with flag `0x10` is updated
/// (`00834260`) with flag `0x20` cleared and duration 1; the Pip-Boy voice
/// stopped (media 7 restarted when `00833ce0` is set) for the Pip-Boy's
/// station; the users' voices stopped; the conversation started on the
/// topic (`00837060`) with duration 0, its sounds precached and its first
/// item made current; without a current response it is deleted (duration
/// 1), otherwise the Pip-Boy voice is handled again and the first response
/// started; a duration over 1 becomes 0; the item restarts in 50
/// (`00835690` with 1) and flag `0x20` gets its old value back.
pub fn fallout_radio_start_radio_conversation(e: &mut Engine, station_reference: u32, topic: u32) {
    if shutting_down(e) {
        return;
    }
    let mut station = 0u32;
    let mut node = STATION_LIST;
    while node != 0 && item_of(e, node) != 0 {
        let entry = item_of(e, node);
        if e.mem.u32(entry) == station_reference {
            station = item_of(e, node);
            break;
        }
        node = next_of(e, node);
    }
    if station == 0 {
        station = typed_call!(FAMILY, 0x0083_2cb0, fn_00832cb0(e, station_reference, 0));
    }
    let topic = if topic != 0 {
        topic
    } else {
        e.call(GET_TOPIC, &args![7u32, 0u32]).u32()
    };
    if station == 0 {
        return;
    }
    let reference = e.mem.u32(station);
    if typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, reference)) {
        return;
    }
    let state = Ptr::new(station + STATION_STATE);
    let old = u8::from(typed_call!(FAMILY, 0x0083_3040, fn_00833040(e, state)));
    e.call(
        ENTER_CRITICAL_SECTION,
        &args![RADIO_CRITICAL_SECTION, NAME_START_RADIO_CONVERSATION],
    );
    if e.mem.u32(station + 4) != 0 {
        loop {
            let conversation = e.mem.u32(station + 4);
            if e.call(NEXT_ITEM, &args![conversation]).u32() & 0xff == 0 {
                break;
            }
        }
    }
    if typed_call!(FAMILY, 0x0083_3be0, fn_00833be0(e, state)) {
        typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, 0));
        e.mem.set_u32(station + 0x10, 1);
        typed_call!(FAMILY, 0x0083_4260, fn_00834260(e, station));
    }
    if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
        stop_and_release(e, PIPBOY_HANDLE_5BC);
        if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) != 0 {
            restart_media(e);
        }
    }
    let mut node = station + STATION_USERS;
    while node != 0 && item_of(e, node) != 0 {
        let receiver = item_of(e, node);
        e.call(SOUND_HANDLE_STOP, &args![receiver + 4]);
        e.call(SOUND_HANDLE_RELEASE, &args![receiver + 4]);
        node = next_of(e, node);
    }
    typed_call!(FAMILY, 0x0083_7060, fn_00837060(e, station, topic));
    e.mem.set_u32(station + 0x10, 0);
    let conversation = e.mem.u32(station + 4);
    e.call(PRECACHE_SOUNDS, &args![conversation]);
    let conversation = e.mem.u32(station + 4);
    e.call(FIRST_ITEM, &args![conversation]);
    let conversation = e.mem.u32(station + 4);
    if current_response(e, conversation) == 0 {
        let conversation = e.mem.u32(station + 4);
        delete_conversation(e, conversation);
        e.mem.set_u32(station + 4, 0);
        e.mem.set_u32(station + 0x10, 1);
    } else {
        if pipboy_station(e) == station && e.global::<u8>(PIPBOY_RADIO_ON) != 0 {
            stop_and_release(e, PIPBOY_HANDLE_5BC);
            if typed_call!(FAMILY, 0x0083_3ce0, fn_00833ce0(e)) != 0 {
                restart_media(e);
            }
        }
        let conversation = e.mem.u32(station + 4);
        let response = current_response(e, conversation);
        e.call(FIRST_RESPONSE, &args![response]);
    }
    if e.mem.u32(station + 0x10) as i32 > 1 {
        e.mem.set_u32(station + 0x10, 0);
    }
    let start = audio_time(e).wrapping_add(0x32);
    e.mem.set_u32(station + 0xc, start);
    typed_call!(FAMILY, 0x0083_5690, fn_00835690(e, state, 1));
    typed_call!(FAMILY, 0x0083_3100, fn_00833100(e, state, old));
    e.call(LEAVE_CRITICAL_SECTION, &args![RADIO_CRITICAL_SECTION]);
}

// Typed from 00835f10
/// Saves a receiver: its radio's form id and its four flag bytes.
pub fn fn_00835f10(e: &mut Engine, this: Ptr, buffer: u32) {
    let radio = e.mem.u32(this.addr() + RECEIVER_RADIO);
    e.call(SAVE_FORM_ID, &args![buffer, radio, 0u32]);
    for offset in [0x1cu32, 0x1d, 0x1e, 0x1f] {
        e.call(SAVE_DATA, &args![buffer, this.addr() + offset, 1u32, 0u32]);
    }
}

// Typed from 00835f80
/// The receiver's load (unnamed in the engine map; `thiscall`, `RET 4`: the
/// load buffer): the radio's form id into `+0` (`008648e0`), then the four
/// flag bytes `+0x1c` to `+0x1f` (`00864980`, one byte each).
pub fn fn_00835f80(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(BUFFER_READ_FORM_ID, &args![buffer, this]);
    for offset in 0x1c..0x20u32 {
        e.call(BUFFER_READ, &args![buffer, this.addr() + offset, 1u32]);
    }
}

// Typed from 00835fe0
/// The receiver's load fix-up (unnamed in the engine map; `thiscall`,
/// `RET 4`, the stack word is not read): the form id at `+0` becomes its
/// reference (`004839c0`, cast to `TESObjectREFR`), or null for 0.
pub fn fn_00835fe0(e: &mut Engine, this: Ptr, _unused_1: u32) {
    resolve_reference(e, this.addr());
}

// Typed from 00836030
/// The `StationState` destructor: deletes the next conversation (when it
/// is not the current one) and the current one, clears both and destroys
/// the users list.
pub fn fn_00836030(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + STATE_NEXT_CONVO) != e.mem.u32(base + STATE_CONVO) {
        let next = e.mem.u32(base + STATE_NEXT_CONVO);
        delete_conversation(e, next);
        e.mem.set_u32(base + STATE_NEXT_CONVO, 0);
    }
    e.mem.set_u32(base + STATE_NEXT_CONVO, 0);
    if e.mem.u32(base + STATE_CONVO) != 0 {
        let current = e.mem.u32(base + STATE_CONVO);
        delete_conversation(e, current);
        e.mem.set_u32(base + STATE_CONVO, 0);
    }
    e.mem.set_u32(base + STATE_CONVO, 0);
    e.call(LIST_DESTRUCTOR, &args![base + STATE_USERS]);
}

// Typed from 00836110
/// Saves a station state: the time into the current item (0 without a
/// duration), the duration, both powers and the flags, the users' radio
/// form ids (a sized value with their count), whether there is a
/// conversation and then the conversation.
pub fn fn_00836110(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    e.with_stack(8, |e, locals| {
        let elapsed = locals.addr();
        let has_conversation = locals.addr() + 4;
        let now = audio_time(e);
        let start = e.mem.u32(base + STATE_ITEM_START);
        e.mem.set_u32(elapsed, now.wrapping_sub(start));
        if e.mem.i32(base + STATE_ITEM_DURATION) <= 0 {
            e.mem.set_u32(elapsed, 0);
        }
        e.call(SAVE_DATA, &args![buffer, elapsed, 4u32, 0u32]);
        for (offset, size) in [(0xcu32, 4u32), (0x10, 1), (0x11, 1), (0x14, 4)] {
            e.call(SAVE_DATA, &args![buffer, base + offset, size, 0u32]);
        }
        let mut count = 0u32;
        let mark = e.call(SAVE_START_SIZED, &args![buffer]).u32();
        let mut node = base + STATE_USERS;
        while node != 0 {
            let receiver = item_of(e, node);
            if receiver != 0 {
                e.call(SAVE_FORM_ID, &args![buffer, e.mem.u32(receiver), 0u32]);
                count = count.wrapping_add(1);
            }
            node = next_of(e, node);
        }
        e.call(SAVE_SIZED, &args![buffer, count, mark]);
        let has = u8::from(e.mem.u32(base + STATE_CONVO) != 0);
        e.mem.set_u8(has_conversation, has);
        e.call(SAVE_DATA, &args![buffer, has_conversation, 1u32, 0u32]);
        if has != 0 {
            let conversation = e.mem.u32(base + STATE_CONVO);
            e.call(CONVERSATION_SAVE, &args![conversation, buffer]);
        }
    });
}

// Typed from 00836240
/// The station state's load (unnamed in the engine map; `thiscall`,
/// `RET 4`: the load buffer): `+8` and `+0xc` (4 bytes), `+0x10` and
/// `+0x11` (1 byte), `+0x14` (4 bytes); the buffer's count of user form ids,
/// each user that is an active receiver (`GetActiveReceiver`) added to the
/// users at `+0x18` (`005ae3d0`); then a byte, and when it is set a new
/// conversation (`0083b830`, 0xc bytes; null when the allocation fails) at
/// `+0` loaded from the buffer (`0083c330`).
pub fn fn_00836240(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    for (offset, size) in [(8u32, 4u32), (0xc, 4), (0x10, 1), (0x11, 1), (0x14, 4)] {
        e.call(BUFFER_READ, &args![buffer, base + offset, size]);
    }
    e.with_stack(0xc, |e, locals| {
        let id = locals.addr();
        let receiver = locals.addr() + 4;
        let flag = locals.addr() + 8;
        let users = e.call(BUFFER_COUNT, &args![buffer]).u32();
        for _ in 0..users {
            e.mem.set_u32(id, 0);
            e.call(BUFFER_READ_FORM_ID, &args![buffer, id]);
            let radio = e.mem.u32(id);
            let found = typed_call!(
                FAMILY,
                0x0083_2930,
                fallout_radio_get_active_receiver(e, radio)
            );
            e.mem.set_u32(receiver, found);
            if found != 0 {
                e.call(LIST_ADD_HEAD, &args![base + 0x18, receiver]);
            }
        }
        e.mem.set_u8(flag, 0);
        e.call(BUFFER_READ, &args![buffer, flag, 1u32]);
        if e.mem.u8(flag) != 0 {
            let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
            let conversation = if block != 0 {
                e.call(CONVERSATION_CONSTRUCTOR, &args![block]).u32()
            } else {
                0
            };
            e.mem.set_u32(base, conversation);
            let conversation = e.mem.u32(base);
            e.call(CONVERSATION_LOAD_GAME_OV2, &args![conversation, buffer]);
        }
    });
}

// Typed from 008363a0
/// The station state's load fix-up (unnamed in the engine map;
/// `thiscall`, `RET 4`): the conversation (when set) gets `0083c420` with
/// the word; then the users at `+0x18` lose every entry without a receiver
/// or whose receiver has no radio (removed after the previous node,
/// `00905330`, or as the head, `0063f7b0`), until an empty node.
pub fn fn_008363a0(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    if e.mem.u32(base) != 0 {
        let conversation = e.mem.u32(base);
        e.call(CONVERSATION_SET_LOCATION, &args![conversation, value]);
    }
    let mut node = base + 0x18;
    let mut previous = 0u32;
    while node != 0 && !is_empty(e, node) {
        let receiver = item_of(e, node);
        let remove = receiver == 0 || e.mem.u32(receiver) == 0;
        if remove {
            if previous != 0 {
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                e.call(LIST_REMOVE, &args![previous, slot]);
                node = next_of(e, previous);
            } else {
                e.call(LIST_REMOVE_HEAD, &args![node]);
            }
        } else {
            previous = node;
            node = next_of(e, node);
        }
    }
}

// Typed from 00836470
/// The station state's load finish (unnamed in the engine map;
/// `thiscall`, `RET 4`, the stack word is not read): when the audio time is
/// before the item's start (`+8`) or the duration (`+0xc`) is not positive,
/// the item restarts (start 0, duration 1, the conversation deleted,
/// `00798450` with 1); otherwise the start becomes the audio time less it.
/// Then each user (until an empty node or a null entry) whose radio is
/// missing, has no form, or is a talking activator (`0x15`) without a
/// radio station (`004fd3c0`) has both sound handles stopped and released
/// and stops playing.
pub fn fn_00836470(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let base = this.addr();
    let now = audio_time(e);
    if now < e.mem.u32(base + 8) || e.mem.u32(base + 0xc) as i32 <= 0 {
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base + 0xc, 1);
        let conversation = e.mem.u32(base);
        delete_conversation(e, conversation);
        e.mem.set_u32(base, 0);
    } else {
        let start = audio_time(e).wrapping_sub(e.mem.u32(base + 8));
        e.mem.set_u32(base + 8, start);
    }
    let mut node = base + 0x18;
    while node != 0 && !is_empty(e, node) && item_of(e, node) != 0 {
        let stop = if radio_of(e, node) == 0 {
            true
        } else {
            let radio = radio_of(e, node);
            if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio)) == 0 {
                true
            } else {
                let radio = radio_of(e, node);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                if e.call(FORM_TYPE, &args![form]).u32() == 0x15 {
                    let radio = radio_of(e, node);
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, radio));
                    e.call(RADIO_STATION_FORM, &args![form]).u32() == 0
                } else {
                    false
                }
            }
        };
        if stop {
            for offset in [4u32, 0x10] {
                let receiver = item_of(e, node);
                e.call(SOUND_HANDLE_STOP, &args![receiver + offset]);
                let receiver = item_of(e, node);
                e.call(SOUND_HANDLE_RELEASE, &args![receiver + offset]);
            }
            let receiver = item_of(e, node);
            e.mem.set_u8(receiver + 0x1c, 0);
        }
        node = next_of(e, node);
    }
}

// Typed from 00836600
/// Saves a station: its reference's form id, then its state.
pub fn fn_00836600(e: &mut Engine, this: Ptr, buffer: u32) {
    let reference = e.mem.u32(this.addr());
    e.call(SAVE_FORM_ID, &args![buffer, reference, 0u32]);
    typed_call!(
        FAMILY,
        0x0083_6110,
        fn_00836110(e, Ptr::new(this.addr() + STATION_STATE), buffer)
    );
}

// Typed from 00836630
/// The station's load (unnamed in the engine map; `thiscall`, `RET 4`: the
/// load buffer): the reference's form id into `+0` (`008648e0`), then the
/// state at `+4` (`00836240`).
pub fn fn_00836630(e: &mut Engine, this: Ptr, buffer: u32) {
    e.call(BUFFER_READ_FORM_ID, &args![buffer, this]);
    typed_call!(
        FAMILY,
        0x0083_6240,
        fn_00836240(e, Ptr::new(this.addr() + STATION_STATE), buffer)
    );
}

// Typed from 00836660
/// The station's load fix-up (unnamed in the engine map; `thiscall`,
/// `RET 4`): the form id at `+0` resolved to its reference (null for 0),
/// then the state's fix-up (`008363a0`) with the word.
pub fn fn_00836660(e: &mut Engine, this: Ptr, value: u32) {
    resolve_reference(e, this.addr());
    typed_call!(
        FAMILY,
        0x0083_63a0,
        fn_008363a0(e, Ptr::new(this.addr() + STATION_STATE), value)
    );
}

// Typed from 008366c0
/// The station's load finish (unnamed in the engine map; `thiscall`,
/// `RET 4`): the state's (`00836470`) with the word.
pub fn fn_008366c0(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        FAMILY,
        0x0083_6470,
        fn_00836470(e, Ptr::new(this.addr() + STATION_STATE), value)
    );
}

// Typed from 008366e0
/// `FalloutRadio`'s save (cdecl): the saved word, byte and string, the
/// receivers and the stations (each a sized value with its count), the
/// forms of the current and the lost Pip-Boy stations, and the reported
/// stations.
pub fn fn_008366e0(e: &mut Engine, buffer: u32) {
    e.call(SAVE_DATA, &args![buffer, SAVED_WORD, 4u32, 0u32]);
    e.call(SAVE_DATA, &args![buffer, SAVED_BYTE, 1u32, 0u32]);
    e.call(SAVE_STRING, &args![buffer, SAVED_STRING, 0u32]);
    let mut count = 0u32;
    let mark = e.call(SAVE_START_SIZED, &args![buffer]).u32();
    let mut node = RECEIVER_LIST;
    while node != 0 {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(
                FAMILY,
                0x0083_5f10,
                fn_00835f10(e, Ptr::new(receiver), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    e.call(SAVE_SIZED, &args![buffer, count, mark]);
    let mut count = 0u32;
    let mark = e.call(SAVE_START_SIZED, &args![buffer]).u32();
    let mut node = STATION_LIST;
    while node != 0 {
        let station = item_of(e, node);
        if station != 0 {
            typed_call!(
                FAMILY,
                0x0083_6600,
                fn_00836600(e, Ptr::new(station), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    e.call(SAVE_SIZED, &args![buffer, count, mark]);
    for global in [CURRENT_PIPBOY_STATION, LOST_PIPBOY_STATION] {
        let station = e.global::<u32>(global);
        let form = if station != 0 {
            typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, e.mem.u32(station))
            )
        } else {
            0
        };
        e.call(SAVE_FORM_ID, &args![buffer, form, 0u32]);
    }
    let mut count = 0u32;
    let mark = e.call(SAVE_START_SIZED, &args![buffer]).u32();
    let mut node = DISCOVERED_LIST;
    while node != 0 {
        let reference = item_of(e, node);
        if reference != 0 {
            e.call(SAVE_FORM_ID, &args![buffer, reference, 0u32]);
            count = count.wrapping_add(1);
        }
        node = next_of(e, node);
    }
    e.call(SAVE_SIZED, &args![buffer, count, mark]);
}

/// A form id read from the buffer (`008648a0`) resolved to a
/// `TESBoundObject` (`004839c0`, `__RTDynamicCast` from `TESForm`).
fn read_bound_object(e: &mut Engine, buffer: u32) -> u32 {
    let id = e.call(BUFFER_READ_FORM, &args![buffer]).u32();
    let form = e.call(LOOKUP_FORM, &args![id]).u32();
    e.call(
        RTTI_CAST,
        &args![form, 0u32, RTTI_TES_FORM, RTTI_TES_BOUND_OBJECT, 0u32],
    )
    .u32()
}

// Typed from 008368b0
/// `FalloutRadio::LoadGame` (engine map; `cdecl`, one word: the load
/// buffer): the saved word (4 bytes), the Pip-Boy radio byte and the saved
/// string; the buffer's count of receivers (0x20 bytes each, `008327d0`,
/// loaded by `00835f80`) and of stations (0x24 bytes, `00833150`, loaded by
/// `00836630`), each added at the head of its list; the current and lost
/// Pip-Boy stations as `TESBoundObject`s (fixed up later); and from version
/// 10 on (the buffer's slot `+0`), the discovered stations' form ids.
pub fn fallout_radio_load_game(e: &mut Engine, buffer: u32) {
    e.call(BUFFER_READ, &args![buffer, SAVED_WORD, 4u32]);
    e.call(BUFFER_READ, &args![buffer, SAVED_BYTE, 1u32]);
    e.call(BUFFER_READ_STRING, &args![buffer, SAVED_STRING]);
    e.with_stack(4, |e, slot| {
        let receivers = e.call(BUFFER_COUNT, &args![buffer]).u32();
        for _ in 0..receivers {
            let block = e.call(OPERATOR_NEW, &args![0x20u32]).u32();
            let receiver = if block != 0 {
                typed_call!(FAMILY, 0x0083_27d0, fn_008327d0(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), receiver);
            typed_call!(
                FAMILY,
                0x0083_5f80,
                fn_00835f80(e, Ptr::new(receiver), buffer)
            );
            e.call(LIST_ADD_HEAD, &args![RECEIVER_LIST, slot]);
        }
        let stations = e.call(BUFFER_COUNT, &args![buffer]).u32();
        for _ in 0..stations {
            let block = e.call(OPERATOR_NEW, &args![0x24u32]).u32();
            let station = if block != 0 {
                typed_call!(FAMILY, 0x0083_3150, fn_00833150(e, Ptr::new(block))).addr()
            } else {
                0
            };
            e.mem.set_u32(slot.addr(), station);
            typed_call!(
                FAMILY,
                0x0083_6630,
                fn_00836630(e, Ptr::new(station), buffer)
            );
            e.call(LIST_ADD_HEAD, &args![STATION_LIST, slot]);
        }
    });
    let current = read_bound_object(e, buffer);
    e.set_global(CURRENT_PIPBOY_STATION, current);
    let lost = read_bound_object(e, buffer);
    e.set_global(LOST_PIPBOY_STATION, lost);
    if e.vcall(buffer, 0, &[]).u32() & 0xff >= 10 {
        let count = e.call(BUFFER_COUNT, &args![buffer]).u32();
        e.with_stack(4, |e, slot| {
            for _ in 0..count {
                e.mem.set_u32(slot.addr(), 0);
                e.call(BUFFER_READ_FORM_ID, &args![buffer, slot]);
                e.call(LIST_ADD_HEAD, &args![DISCOVERED_LIST, slot]);
            }
        });
    }
}

/// The pruning walk of `InitLoadGame` and `FinishLoadGame`: `keep` decides
/// for each entry (until an empty node) whether it stays; a dropped one is
/// removed after the previous node (`00905330`) or as the head
/// (`0063f7b0`).
fn prune(e: &mut Engine, list: u32, keep: &mut dyn FnMut(&mut Engine, u32) -> bool) {
    let mut node = list;
    let mut previous = 0u32;
    while node != 0 && !is_empty(e, node) {
        if keep(e, node) {
            previous = node;
            node = next_of(e, node);
        } else if previous != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            e.call(LIST_REMOVE, &args![previous, slot]);
            node = next_of(e, previous);
        } else {
            e.call(LIST_REMOVE_HEAD, &args![node]);
        }
    }
}

// Typed from 00836af0
/// `FalloutRadio::InitLoadGame` (engine map; `cdecl`, one word: the load
/// buffer): every receiver's radio resolved (`00835fe0`); stations fixed up
/// (`00836660`) and those without a reference deleted (`00832160` with 1)
/// and dropped, null ones dropped; receivers without a radio deleted
/// (`00832190` with 1) and dropped; the current and lost Pip-Boy stations
/// looked up from their objects (`00832830`); and from version 10 on the
/// discovered stations resolved to references (null ones dropped, the rest
/// stored back with `00726c60`).
pub fn fallout_radio_init_load_game(e: &mut Engine, buffer: u32) {
    let mut node = RECEIVER_LIST;
    while node != 0 {
        let receiver = item_of(e, node);
        if receiver != 0 {
            typed_call!(
                FAMILY,
                0x0083_5fe0,
                fn_00835fe0(e, Ptr::new(receiver), buffer)
            );
        }
        node = next_of(e, node);
    }
    prune(e, STATION_LIST, &mut |e, node| {
        let station = item_of(e, node);
        if station == 0 {
            return false;
        }
        typed_call!(
            FAMILY,
            0x0083_6660,
            fn_00836660(e, Ptr::new(station), buffer)
        );
        if e.mem.u32(station) == 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
            return false;
        }
        true
    });
    prune(e, RECEIVER_LIST, &mut |e, node| {
        let receiver = item_of(e, node);
        if receiver == 0 {
            return false;
        }
        if e.mem.u32(receiver) == 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
            return false;
        }
        true
    });
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        let object = e.global::<u32>(CURRENT_PIPBOY_STATION);
        let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, object));
        e.set_global(CURRENT_PIPBOY_STATION, station);
    }
    if e.global::<u32>(LOST_PIPBOY_STATION) != 0 {
        let object = e.global::<u32>(LOST_PIPBOY_STATION);
        let station = typed_call!(FAMILY, 0x0083_2830, fn_00832830(e, object));
        e.set_global(LOST_PIPBOY_STATION, station);
    }
    if e.vcall(buffer, 0, &[]).u32() & 0xff >= 10 {
        e.with_stack(4, |e, slot| {
            prune(e, DISCOVERED_LIST, &mut |e, node| {
                let id = item_of(e, node);
                e.mem.set_u32(slot.addr(), id);
                if id == 0 {
                    return false;
                }
                resolve_reference(e, slot.addr());
                if e.mem.u32(slot.addr()) == 0 {
                    return false;
                }
                e.call(NODE_SET_ITEM, &args![node, slot]);
                true
            });
        });
    }
}

// Typed from 00836e20
/// `FalloutRadio::FinishLoadGame` (engine map; `cdecl`, one word): each
/// station's load finish (`008366c0`), null entries dropped; the Pip-Boy
/// radio set to its loaded byte (`PipboyRadioEnable`), and with a Pip-Boy
/// station the Pip-Boy updated (`PipboyUpdate` with 1).
pub fn fallout_radio_finish_load_game(e: &mut Engine, value: u32) {
    prune(e, STATION_LIST, &mut |e, node| {
        let station = item_of(e, node);
        if station == 0 {
            return false;
        }
        typed_call!(
            FAMILY,
            0x0083_66c0,
            fn_008366c0(e, Ptr::new(station), value)
        );
        true
    });
    let on = e.global::<u8>(PIPBOY_RADIO_ON);
    typed_call!(
        FAMILY,
        0x0083_24e0,
        fallout_radio_pipboy_radio_enable(e, u32::from(on))
    );
    if e.global::<u32>(CURRENT_PIPBOY_STATION) != 0 {
        typed_call!(FAMILY, 0x0083_31c0, fallout_radio_pipboy_update(e, 1));
    }
}

// Typed from 00836ef0
/// `FalloutRadio::Revert` (engine map; `cdecl`): no current or lost
/// station, last update 1, saved word 0, radio off, the discovery message
/// shown again, empty saved string; every station deleted and every
/// receiver (its valid sound stopped and released) with their list heads
/// removed; the discovered list cleared; both Pip-Boy handles stopped and
/// released when valid.
pub fn fallout_radio_revert(e: &mut Engine) {
    e.set_global(CURRENT_PIPBOY_STATION, 0u32);
    e.set_global(LOST_PIPBOY_STATION, 0u32);
    e.set_global(LAST_UPDATE, 1u32);
    e.set_global(SAVED_WORD, 0u32);
    e.set_global(PIPBOY_RADIO_ON, 0u8);
    e.set_global(SKIP_DISCOVERY_MESSAGE, 1u8);
    e.set_global(SAVED_STRING, 0u8);
    while !is_empty(e, STATION_LIST) {
        let station = item_of(e, STATION_LIST);
        if station != 0 {
            typed_call!(FAMILY, 0x0083_2160, fn_00832160(e, Ptr::new(station), 1));
        }
        e.call(LIST_REMOVE_HEAD, &args![STATION_LIST]);
    }
    while !is_empty(e, RECEIVER_LIST) {
        let receiver = item_of(e, RECEIVER_LIST);
        if e.call(SOUND_IS_VALID, &args![receiver + 4]).u32() & 0xff != 0 {
            e.call(SOUND_HANDLE_STOP, &args![receiver + 4]);
            e.call(SOUND_HANDLE_RELEASE, &args![receiver + 4]);
        }
        if receiver != 0 {
            typed_call!(FAMILY, 0x0083_2190, fn_00832190(e, Ptr::new(receiver), 1));
        }
        e.call(LIST_REMOVE_HEAD, &args![RECEIVER_LIST]);
    }
    e.call(LIST_CLEAR, &args![DISCOVERED_LIST]);
    for handle in [PIPBOY_HANDLE_5BC, PIPBOY_HANDLE_638] {
        if e.call(SOUND_IS_VALID, &args![handle]).u32() & 0xff != 0 {
            stop_and_release(e, handle);
        }
    }
}

// Typed from 00837060
/// `FalloutRadio::GetNextConversation` (name used by the decompiler at its
/// call site, cdecl): with a next conversation queued, deletes the current
/// one, moves the next one in, deletes it through its deleting destructor
/// as the code does, clears the next slot and queues a `RadioConvTask`
/// (0x38 bytes, `00837250`) on the task queue (`01202d98`, slot `+0x48`),
/// answering true; otherwise deletes the current conversation and creates
/// a new one (0xc bytes, `0083b850`) on the station's reference with
/// `topic` (topic `7` from `TESTopic::GetTopic` when it is 0), answering
/// false.
pub fn fn_00837060(e: &mut Engine, station: u32, topic: u32) -> bool {
    let topic = if topic == 0 {
        e.call(GET_TOPIC, &args![7u32, 0u32]).u32()
    } else {
        topic
    };
    // The station's words: +4 the current conversation (`pConvo` of its
    // state), +8 the next one.
    if e.mem.u32(station + 8) != 0 {
        if e.mem.u32(station + 4) != 0 {
            let old = e.mem.u32(station + 4);
            delete_conversation(e, old);
            e.mem.set_u32(station + 4, 0);
        }
        let next = e.mem.u32(station + 8);
        e.mem.set_u32(station + 4, next);
        let next = e.mem.u32(station + 8);
        delete_conversation(e, next);
        e.mem.set_u32(station + 8, 0);
        let block = e.call(OPERATOR_NEW, &args![0x38u32]).u32();
        let task = if block != 0 {
            typed_call!(
                FAMILY,
                0x0083_7250,
                fn_00837250(e, Ptr::new(block), station)
            )
            .addr()
        } else {
            0
        };
        let queue = e.global::<u32>(TASK_QUEUE);
        e.vcall(queue, 0x48, &args![task]);
        return true;
    }
    if e.mem.u32(station + 4) != 0 {
        let old = e.mem.u32(station + 4);
        delete_conversation(e, old);
        e.mem.set_u32(station + 4, 0);
    }
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let conversation = if block != 0 {
        let reference = e.mem.u32(station);
        e.call(
            CONVERSATION_CONSTRUCT,
            &args![block, reference, reference, topic],
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(station + 4, conversation);
    false
}

// Typed from 00837250
/// `RadioConvTask`'s constructor (`thiscall`, `RET 4`): the base
/// (`00c3ce60` with 0), the vtable, the station at +0x30. Returns `this`.
pub fn fn_00837250(e: &mut Engine, this: Ptr, station: u32) -> Ptr {
    e.call(TASK_BASE_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this.addr(), RADIO_CONV_TASK_VTABLE);
    e.mem.set_u32(this.addr() + 0x30, station);
    this
}

// Typed from 00837280
/// Unnamed in the engine map (`thiscall`, plain `RET`; a `RadioConvTask`
/// slot): 3 in `AL`.
pub fn fn_00837280(_e: &mut Engine, _this: Ptr) -> u8 {
    3
}

// Typed from 00837290
/// `RadioConvTask`'s scalar deleting destructor (engine map; `thiscall`,
/// `RET 4`): the destructor (`008372c0`), then `00401030` frees `this` when
/// bit 0 of `flags` is set. Returns `this`.
pub fn radio_conv_task_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0083_72c0, fn_008372c0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008372c0
/// Stores the vtable `0107cf18` (RTTI `.?AVRadioConvTask@@`) at `+0` of
/// `this` (`ECX`), then hands `this` to `00c3cea0`.
pub fn fn_008372c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), RADIO_CONV_TASK_VTABLE);
    e.call(0x00c3_cea0, &args![this]);
}

// Typed from 008372e0
/// `RadioConvTask::Run` (engine map; `thiscall`, plain `RET`): a station
/// (`+0x30`) without a next conversation (`+8`) gets a new one (0xc bytes;
/// `Conversation::Conversation_ov2` with the station's reference twice and
/// topic 7 of `0061a2d0`; null when the allocation fails).
pub fn radio_conv_task_run(e: &mut Engine, this: Ptr) {
    let station = e.mem.u32(this.addr() + 0x30);
    if station == 0 || e.mem.u32(station + 8) != 0 {
        return;
    }
    let block = e.call(OPERATOR_NEW, &args![0xcu32]).u32();
    let conversation = if block != 0 {
        let topic = e.call(GET_TOPIC, &args![7u32, 0u32]).u32();
        let station = e.mem.u32(this.addr() + 0x30);
        let reference = e.mem.u32(station);
        let station = e.mem.u32(this.addr() + 0x30);
        let speaker = e.mem.u32(station);
        e.call(
            CONVERSATION_CONSTRUCT,
            &args![block, speaker, reference, topic],
        )
        .u32()
    } else {
        0
    };
    let station = e.mem.u32(this.addr() + 0x30);
    e.mem.set_u32(station + 8, conversation);
}

// Typed from 008373a0
/// `RadioConvTask::GetDescription` (engine map; `thiscall`, `RET 8`):
/// `"Radio conversation task"` formatted into the buffer (`00406d00`), and
/// true.
pub fn radio_conv_task_get_description(e: &mut Engine, _this: Ptr, buffer: u32, size: u32) -> bool {
    e.call(
        FORMAT_BOUNDED,
        &args![buffer, size, TEXT_RADIO_CONVERSATION_TASK],
    );
    true
}

// Typed from 008373d0
/// The constructor of a list of floats (first node embedded): item 0.0,
/// no next node. Returns `this`.
pub fn fn_008373d0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

/// Resolves a form id at `slot` to a reference (`004839c0`, then
/// `__RTDynamicCast` from `TESForm` to `TESObjectREFR`), or null for 0.
fn resolve_reference(e: &mut Engine, slot: u32) {
    let reference = if e.mem.u32(slot) != 0 {
        let id = e.mem.u32(slot);
        let form = e.call(LOOKUP_FORM, &args![id]).u32();
        e.call(
            RTTI_CAST,
            &args![form, 0u32, RTTI_TES_FORM, RTTI_TES_OBJECT_REFR, 0u32],
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(slot, reference);
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0083_2010, fallout_radio_shutdown()),
        entry!(0x0083_2160, fn_00832160(Ptr, u32) -> Ptr),
        entry!(0x0083_2190, fn_00832190(Ptr, u32) -> Ptr),
        entry!(0x0083_21c0, fn_008321c0(Ptr)),
        entry!(0x0083_21e0, fn_008321e0(Ptr)),
        entry!(0x0083_2240, fn_00832240(u32, u32) -> bool),
        entry!(0x0083_2420, fn_00832420(Ptr) -> bool),
        entry!(0x0083_2440, fn_00832440(Ptr, u8)),
        entry!(0x0083_2490, fn_00832490(Ptr, u8)),
        entry!(0x0083_24e0, fallout_radio_pipboy_radio_enable(u32) -> u8),
        entry!(0x0083_25a0, fn_008325a0(u8)),
        entry!(0x0083_25b0, fn_008325b0(u32, u8)),
        entry!(0x0083_27d0, fn_008327d0(Ptr) -> Ptr),
        entry!(0x0083_2830, fn_00832830(u32) -> u32),
        entry!(0x0083_2930, fallout_radio_get_active_receiver(u32) -> u32),
        entry!(0x0083_29a0, fallout_radio_clear_inactive_receivers(u8)),
        entry!(0x0083_2ad0, fallout_radio_update(u8) -> bool),
        entry!(0x0083_2c40, fn_00832c40()),
        entry!(0x0083_2c80, fn_00832c80()),
        entry!(0x0083_2cb0, fn_00832cb0(u32, u32) -> u32),
        entry!(0x0083_3040, fn_00833040(Ptr) -> bool),
        entry!(0x0083_3060, fn_00833060(Ptr, u8)),
        entry!(0x0083_30b0, fn_008330b0(Ptr, u8)),
        entry!(0x0083_3100, fn_00833100(Ptr, u8)),
        entry!(0x0083_3150, fn_00833150(Ptr) -> Ptr),
        entry!(0x0083_3170, fn_00833170(Ptr) -> Ptr),
        entry!(0x0083_31c0, fallout_radio_pipboy_update(u32)),
        entry!(0x0083_3bc0, fn_00833bc0(Ptr) -> bool),
        entry!(0x0083_3be0, fn_00833be0(Ptr) -> bool),
        entry!(0x0083_3c00, fn_00833c00(Ptr) -> bool),
        entry!(0x0083_3c20, fn_00833c20(Ptr) -> u32),
        entry!(0x0083_3c40, fn_00833c40(Ptr, u8)),
        entry!(0x0083_3c90, fn_00833c90(Ptr, u8)),
        entry!(0x0083_3ce0, fn_00833ce0() -> u8),
        entry!(0x0083_3cf0, fn_00833cf0() -> u8),
        entry!(0x0083_3d00, fallout_radio_update_stations(u8)),
        entry!(0x0083_4210, fn_00834210(Ptr, u8)),
        entry!(0x0083_4260, fn_00834260(u32)),
        entry!(0x0083_5650, fn_00835650(Ptr) -> bool),
        entry!(0x0083_5670, fn_00835670(Ptr) -> bool),
        entry!(0x0083_5690, fn_00835690(Ptr, u8)),
        entry!(0x0083_56e0, fn_008356e0(u32, u32) -> u32),
        entry!(0x0083_57e0, fn_008357e0(u32, u8)),
        entry!(0x0083_5810, fallout_radio_enable_npc_radio(u32, u32)),
        entry!(0x0083_5980, fallout_radio_disable_npc_radio(u32)),
        entry!(0x0083_59e0, fn_008359e0(u32, u32)),
        entry!(0x0083_5b90, fn_00835b90(u32) -> u8),
        entry!(
            0x0083_5be0,
            fallout_radio_start_radio_conversation(u32, u32)
        ),
        entry!(0x0083_5f10, fn_00835f10(Ptr, u32)),
        entry!(0x0083_5f80, fn_00835f80(Ptr, u32)),
        entry!(0x0083_5fe0, fn_00835fe0(Ptr, u32)),
        entry!(0x0083_6030, fn_00836030(Ptr)),
        entry!(0x0083_6110, fn_00836110(Ptr, u32)),
        entry!(0x0083_6240, fn_00836240(Ptr, u32)),
        entry!(0x0083_63a0, fn_008363a0(Ptr, u32)),
        entry!(0x0083_6470, fn_00836470(Ptr, u32)),
        entry!(0x0083_6600, fn_00836600(Ptr, u32)),
        entry!(0x0083_6630, fn_00836630(Ptr, u32)),
        entry!(0x0083_6660, fn_00836660(Ptr, u32)),
        entry!(0x0083_66c0, fn_008366c0(Ptr, u32)),
        entry!(0x0083_66e0, fn_008366e0(u32)),
        entry!(0x0083_68b0, fallout_radio_load_game(u32)),
        entry!(0x0083_6af0, fallout_radio_init_load_game(u32)),
        entry!(0x0083_6e20, fallout_radio_finish_load_game(u32)),
        entry!(0x0083_6ef0, fallout_radio_revert()),
        entry!(0x0083_7060, fn_00837060(u32, u32) -> bool),
        entry!(0x0083_7250, fn_00837250(Ptr, u32) -> Ptr),
        entry!(0x0083_7280, fn_00837280(Ptr) -> u8),
        entry!(
            0x0083_7290,
            radio_conv_task_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0083_72c0, fn_008372c0(Ptr)),
        entry!(0x0083_72e0, radio_conv_task_run(Ptr)),
        entry!(0x0083_73a0, radio_conv_task_get_description(Ptr, u32, u32) -> bool),
        entry!(0x0083_73d0, fn_008373d0(Ptr) -> Ptr),
    ]
}
