//! `BSAudio/bsaudiomanager` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! # Where the unit stands
//!
//! The unit has 147 functions. Session 1 translated the first 60 open
//! functions in address order, `00ad9060` to `00adcd00`: the singleton
//! getter, constructor, destructor, initialization and shutdown, the audio
//! thread control, `Update`, `SynchVoiceStates`, `SetVoiceState`, the message
//! pool (`FreeMessage`, `FreeQueueMessage`), the message queuing function
//! `00adb1a0` and the thin wrappers around it (`Play`, `Stop`, `SetVolume`,
//! ...), and the sound-state queries (`IsValid`, `IsPlaying`, ...). The next
//! session continues at `00adcd80`.
//!
//! Session 2 translated the next 60 not-done functions in address order,
//! `00adcd80` to `00ae8550`: the cache upkeep and lookup, the precache
//! functions, `Process` and `ProcessMessages`, the sound update (`00adddd0`,
//! `00adea90`), the whole of `ProcessMessage` (`00adf080`, one `message_*`
//! helper per case; kinds are the Xbox PDB `SOUND_MSG` values), the sound-handle
//! getters, `GetDebugString`, the cache and pause-table settings, `AudioLoadTask`,
//! the audio thread object, the message stack, the pointer-map constructors,
//! the moving-reference map (`SetAt`, `GetAt`, `GetNext`) and the list helpers.
//! The next session continues at `00ae8650`. The constants of this session are
//! in one block before the first `layout!`; the bits of a sound's state and type
//! flags are tested by value because their meanings are not confirmed.
//!
//! # Layout of the manager on PC
//!
//! `BSAudioManager` is a 0x188-byte singleton (the static object at
//! `011f6ef0`, built by `00ad9060`). Up to `CachedSoundList` (+0x94) its
//! offsets are the Xbox PDB's. The five critical sections are 0x18 bytes
//! here (0x28 in the PDB), so they sit at +0xac, +0xc4, +0xdc, +0xf4 and
//! +0x10c, `CacheLoadTaskList` is at +0x124 (PDB +0x174) and every later
//! field is 0x50 lower than in the PDB: `iDelayTimerDelta` at +0x130,
//! the volumes from +0x140, `iNextID` at +0x180.
//!
//! Message queuing: most public methods build a [`BSSoundMessage`] with the
//! type number, three words and (for a few) a smart pointer and three
//! floats, and hand it to `00adb1a0`, which takes a message from the
//! free-message stack, fills it and appends it to the current message list.
//! The methods that carry no extra data pass the three floats at
//! `011f426c` (a constant vector the audio code uses as its default
//! position) and a null smart pointer.

use super::handle::Handle as BSSoundHandle;
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::{BSSimpleList, NiTPointerList, NiTPointerMap};

/// The `BSAudio` object the audio code reads its flags from (see
/// `units/bsaudio/bsaudio.rs`): the byte at +5 says audio is initialized,
/// the byte at +6 says the audio runs on its own thread.
const AUDIO_GLOBAL: u32 = 0x011f_6d98;
/// The game's memory manager object: `ECX` of `Allocate` / `Deallocate`.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::Allocate` (platform): `(manager, size)`.
const ALLOCATE: u32 = 0x00aa_3e40;
/// `MemoryManager::Deallocate` (platform): `(manager, block)`.
const DEALLOCATE: u32 = 0x00aa_4060;
/// A free of a table (`00aa10f0`, cdecl, one argument), as the map
/// destructors do it.
const FREE_TABLE: u32 = 0x00aa_10f0;

/// The byte whose value `Shutdown` clears around its last cache flush.
const CACHE_FLUSH_FLAG: u32 = 0x011f_6ec0;
/// The three words of the default message vector.
const DEFAULT_MESSAGE_VECTOR: u32 = 0x011f_426c;
/// A double, 1000.0, by which seconds are scaled to milliseconds.
const MILLISECOND_SCALE: u32 = 0x0101_7b70;

/// The TLS word at +0x2b4 of the thread block that the audio methods set to
/// 0xb while they run (see `units/bsaudio/bsaudio.rs`).
const AUDIO_TLS_CONTEXT: u32 = 0x2b4;
/// The value stored in [`AUDIO_TLS_CONTEXT`] while an audio method runs.
const AUDIO_CONTEXT_VALUE: u32 = 0xb;

/// `EnterCriticalSection` import slot.
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
/// `LeaveCriticalSection` import slot.
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

/// `GetTickCount` import slot.
const IMPORT_GET_TICK_COUNT: u32 = 0x00fd_f060;
/// `InterlockedIncrement` import slot.
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `InterlockedDecrement` import slot.
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `WaitForSingleObject` import slot.
const IMPORT_WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;

/// `memset` (CRT, cdecl: block, byte, count).
const MEMSET: u32 = 0x00ec_61c0;
/// `strcpy_s` (CRT, cdecl: destination, size, source).
const STRCPY_S: u32 = 0x00ec_65a6;

/// `AudioMessageStack::Push` (Xbox PDB): `(stack, message)`.
const MESSAGE_STACK_PUSH: u32 = 0x00ae_75f0;

/// Constructor of a `BSSoundMessage` (`00ae8650`).
const MESSAGE_CONSTRUCTOR: u32 = 0x00ae_8650;
/// `BSSoundMessage::~BSSoundMessage` (Xbox PDB).
const MESSAGE_DESTRUCTOR: u32 = 0x00ae_86d0;

/// `BSDebugSoundInfo::BSDebugSoundInfo` (Xbox PDB).
const DEBUG_SOUND_INFO_CONSTRUCTOR: u32 = 0x00ae_8770;
/// `BSDebugSoundInfo::~BSDebugSoundInfo` (Xbox PDB).
const DEBUG_SOUND_INFO_DESTRUCTOR: u32 = 0x00ae_8830;
/// `BSDebugSoundInfo::operator=` (Xbox PDB).
const DEBUG_SOUND_INFO_ASSIGN: u32 = 0x00ae_88c0;
/// The append of a pointer, passed by address, to a message list: the
/// engine map names this `BSAudioManager::GetFromCache`, but the body
/// adds a node to the list and stores the pointer in it.
const LIST_APPEND_POINTER: u32 = 0x00ae_8bf0;

/// Removes every node of a pointer-map (`00ae91f0`).
const MAP_CLEAR: u32 = 0x00ae_91f0;

/// The pointer-map operations the manager's four maps use; all take the map
/// as `this`.
/// `GetNext`: `(map, position slot, key out, value out)`.
const MAP_GET_NEXT: u32 = 0x00a0_c850;
/// `GetAt`: `(map, key, value out)`, true when the key is present.
const MAP_GET_VALUE: u32 = 0x00a1_e380;
/// `RemoveKey`: `(map, key)`, true when something was removed.
const MAP_REMOVE: u32 = 0x00a1_e240;
/// `SetAt`: `(map, key, value)`.
const MAP_SET_VALUE: u32 = 0x00a0_c6c0;

/// `NiPointer<..>::operator=` (`006e5cc0`): `(destination, source slot)`.
const SMART_POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// Destructor of a smart-pointer temporary (`0045cec0`).
const SMART_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
/// `(0066b0d0)`: sets a smart pointer slot to a pointer, `(slot, pointer)`.
const SMART_POINTER_SET: u32 = 0x0066_b0d0;
/// The function (`00c45830`, cdecl, one argument) `FreeMessage` calls with
/// the pointer a message was holding.
const RELEASE_MESSAGE_POINTER: u32 = 0x00c4_5830;

// Virtual slots of a sound (`BSGameSound`, Xbox PDB vtable offsets).
/// `BSGameSound::IsPlaying`.
const SOUND_SLOT_IS_PLAYING: u32 = 0x04;

// Fields of a sound (`BSGameSound`, Xbox PDB names, offsets match on PC).
const SOUND_ID: u32 = 0x04;
const SOUND_TYPE_FLAGS: u32 = 0x08;

const SOUND_STATIC_ATTENUATION: u32 = 0x18;
const SOUND_SYSTEM_ATTENUATION: u32 = 0x1c;

const SOUND_FILENAME: u32 = 0x36;

// ---- constants of the second session (cache, sound updates, messages) ----
// The bits of a sound's `iStateFlags` (+0x10) and `iSoundTypeFlags` (+0x08)
// the code below tests are written as their values; what each one means is
// not confirmed here.

/// `bEnableAudioCache:Audio` (setting, byte): the same byte as
/// [`CACHE_FLUSH_FLAG`].
const CACHE_ENABLED_SETTING: u32 = CACHE_FLUSH_FLAG;
/// `iAudioCacheSize:Audio` (setting, KB).
const AUDIO_CACHE_SIZE_SETTING: u32 = 0x011f_6ecc;

/// `fAudioDebugDelay:Audio` (setting, seconds).
const AUDIO_DEBUG_DELAY_SETTING: u32 = 0x011f_6e6c;
/// `fDialogueFadeDecibels:Audio` (setting).
const DIALOGUE_FADE_DECIBELS: u32 = 0x011f_6e84;
/// `fDialogueFadeSecondsIn:Audio` (setting).
const DIALOGUE_FADE_SECONDS_IN: u32 = 0x011f_6e90;
/// `fDialogueFadeSecondsOut:Audio` (setting).
const DIALOGUE_FADE_SECONDS_OUT: u32 = 0x011f_6e9c;

/// A double, 100.0.
const PERCENT_SCALE: u32 = 0x0101_7a40;
/// A double, 2.0.
const TWO_DOUBLE: u32 = 0x0101_1590;
/// A double, 4294967296.0.
const TWO_POWER_32_DOUBLE: u32 = 0x0101_a6b8;
/// A double, 3500.0: the scale of a fade's system attenuation.
const FADE_ATTENUATION_SCALE: u32 = 0x0108_8f48;
/// A double, 0.09375: the scale of the time constraints of a sound.
const TIME_CONSTRAINT_SCALE: u32 = 0x0103_4200;
/// The global hash and tick of the sound the load task cached last.
const LAST_CACHED_HASH: u32 = 0x011f_6e0c;
const LAST_CACHED_TICK: u32 = 0x011f_6e10;
/// The global load queue object (`01202d98`), whose slot 0x48 takes a load
/// task.
const LOAD_QUEUE_GLOBAL: u32 = 0x0120_2d98;
const LOAD_QUEUE_SLOT_ADD: u32 = 0x48;
/// The global random generator (`BSRandom`) and the guard word whose bit 0
/// says it has been constructed.
const BSRANDOM_OBJECT: u32 = 0x011c_4180;
const BSRANDOM_GUARD: u32 = 0x011c_4b4c;
const BSRANDOM_CONSTRUCTOR: u32 = 0x00aa_5140;
const BSRANDOM_UNSIGNED_INT: u32 = 0x00aa_5230;

/// `_sprintf` (CRT, cdecl, variable arguments).
const SPRINTF: u32 = 0x00ec_623a;
/// `strcat` (CRT, cdecl).
const STRCAT: u32 = 0x00ec_6380;
/// `strstr` (CRT, cdecl).
const STRSTR: u32 = 0x00ec_7750;
/// The debug log call (`005b5e40`, cdecl, a format and its arguments).
const DEBUG_PRINT: u32 = 0x005b_5e40;
/// A table allocation (`00aa1070`, cdecl, one argument), the counterpart of
/// [`FREE_TABLE`].
const TABLE_ALLOCATE: u32 = 0x00aa_1070;

/// The `BSAudio` object's fields (Xbox PDB names, PC offsets).
const AUDIO_ENABLED: u32 = 0x04;
const AUDIO_LISTENER: u32 = 0x10;
const AUDIO_ID_CALLBACK: u32 = 0x20;
const AUDIO_NAME_CALLBACK: u32 = 0x24;
const AUDIO_SETTINGS_CALLBACK: u32 = 0x2c;
/// The `BSAudio` virtual slots the code calls. The Xbox PDB has
/// `GetLoopPointCallback` at +0x14, `CreateNewGameSound` at +0x18 and
/// `FixSoundPath` at +0x1c; the PC calls with the same meaning use the slots
/// 4 lower (matched by what they are passed and return).
const AUDIO_SLOT_GET_LOOP_POINT_CALLBACK: u32 = 0x10;
const AUDIO_SLOT_CREATE_NEW_GAME_SOUND: u32 = 0x14;

/// The listener object's slots called through `BSAudio` +0x10.
const LISTENER_SLOT_SET_POSITION: u32 = 0x08;

const LISTENER_SLOT_GET_ENVIRONMENT: u32 = 0x2c;

/// Removes the node `*slot` and moves `*slot` to the next node, answering
/// the element `(list, &slot)`.
const LIST_REMOVE_AT: u32 = 0x00ae_8090;
/// Allocates a node from the list's allocator `(list + 8)`.
const LIST_NEW_NODE: u32 = 0x0043_a010;
/// Links a node at the tail `(list, node)`.
const LIST_ADD_NODE_TAIL: u32 = 0x00a1_1db0;
/// Frees a node `(list + 8, node)`.
const LIST_NODE_FREE: u32 = 0x0045_cee0;
/// `BSSimpleList<AudioDebugString *>`'s append `(list, &element)`.
const SIMPLE_LIST_ADD: u32 = 0x00af_25b0;

/// `BSGameSound::CalculateHashes` (`00ae9d50`, thiscall, one byte).
const SOUND_CALCULATE_HASHES: u32 = 0x00ae_9d50;
/// The range test of a sound (`00ae9b50`, thiscall, two words: 0 and the
/// game hour as a float).
const SOUND_RANGE_TEST: u32 = 0x00ae_9b50;
/// A step run on a sound with a flag byte (`00ae8b90`).
const SOUND_ENVIRONMENT_STEP: u32 = 0x00ae_8b90;
/// `BSSoundInfo`'s debug record getter (`00ae8b40`, `(record, out)`).
const DEBUG_INFO_GETTER: u32 = 0x00ae_8b40;
/// The `AudioLoadTask` constructor [`fn_00ae6f50`] (thiscall, the sound).
const LOAD_TASK_CONSTRUCTOR: u32 = 0x00ae_6f50;
/// The base constructor of the task (`00c3ce60`, one word: 0).
const LOAD_TASK_BASE_CONSTRUCTOR: u32 = 0x00c3_ce60;
/// The base destructor of the task.
const LOAD_TASK_BASE_DESTRUCTOR: u32 = 0x00c3_cea0;
/// Sets the task's file name `(task, name)`.
const LOAD_TASK_SET_FILE_NAME: u32 = 0x00c3_cee0;
/// Sets the task's context `(task, 3)`.
const LOAD_TASK_SET_CONTEXT: u32 = 0x00c3_cf60;
/// The base description formatter (`00c3d0e0`, `(task, a, b, text)`).
const LOAD_TASK_DESCRIBE: u32 = 0x00c3_d0e0;
/// Fixes a file name into a buffer (`00af4310`, cdecl: source, destination,
/// size).
const FILE_NAME_FIX: u32 = 0x00af_4310;
/// `BSThread::BSThread` and `BSThread::~BSThread`-like base calls of the
/// audio thread (`00aa6360`, `00aa63c0`), and its stop step (`00aa6590`).
const THREAD_BASE_CONSTRUCTOR: u32 = 0x00aa_6360;
const THREAD_BASE_DESTRUCTOR: u32 = 0x00aa_63c0;
const THREAD_STOP_STEP: u32 = 0x00aa_6590;
/// The vtables: `AudioLoadTask`, `BSAudioManagerThread`.
const AUDIO_LOAD_TASK_VTABLE: u32 = 0x010a_3718;
const BSAUDIO_MANAGER_THREAD_VTABLE: u32 = 0x010a_33d0;
/// Strings the code logs or formats.
const NO_FILENAME_MESSAGE: u32 = 0x010a_34f8;
const NO_DIMENSION_MESSAGE: u32 = 0x010a_34b0;
const ADD_SOUND_MESSAGE: u32 = 0x010a_3488;
const CACHE_SIZE_MESSAGE: u32 = 0x010a_36c8;
const LOAD_TASK_DESCRIPTION: u32 = 0x010a_3748;
const DEBUG_PAGE_FORMAT: u32 = 0x010a_36c0;
const DEBUG_HEADER_FORMAT: u32 = 0x010a_35f8;
const DEBUG_3D_FORMAT: u32 = 0x010a_35c0;
const DEBUG_2D_FORMAT: u32 = 0x010a_35a0;
const DEBUG_2D_RADIUS_FORMAT: u32 = 0x010a_3560;
const DEBUG_ERROR_FORMAT: u32 = 0x010a_353c;
const DEBUG_PLAIN_FORMAT: u32 = 0x010a_3524;
const STOPPED_TEXT: u32 = 0x010a_352c;
const PLAYING_TEXT: u32 = 0x010a_3534;
const STOP_TEXT: u32 = 0x0106_39ec;
const PLAY_TEXT: u32 = 0x0106_3958;
const BACKSLASH_TEXT: u32 = 0x0101_3444;
/// `strcpy` (CRT, cdecl: destination, source).
const STRCPY: u32 = 0x00ec_6370;
/// The vtables of the three pointer-map pairs the manager owns. Each map
/// class has a `NiTMapBase<NiTPointerAllocator<unsigned int>, int, T>` base
/// vtable and an `NiTPointerMap<int, T>` vtable over it (the names are the
/// RTTI type descriptors of these vtables): `T` is `BSGameSound *`
/// (`010a3370` over `010a3348`), `BSSoundInfo *` (`010a3390` over
/// `010a3328`) and `NiPointer<NiAVObject>` (`010a33b0` over `010a3308`).
const SOUND_MAP_BASE_VTABLE: u32 = 0x010a_3370;
const SOUND_MAP_VTABLE: u32 = 0x010a_3348;
const STATE_MAP_BASE_VTABLE: u32 = 0x010a_3390;
const STATE_MAP_VTABLE: u32 = 0x010a_3328;
const REFERENCE_MAP_BASE_VTABLE: u32 = 0x010a_33b0;
const REFERENCE_MAP_VTABLE: u32 = 0x010a_3308;
/// The comparison `GetDebugString` sorts with (`00ae5fb0`).
const DEBUG_LINE_COMPARE: u32 = 0x00ae_5fb0;

/// The `NiTPointerMap` virtual slots the moving-reference map's functions use:
/// hash of a key, key comparison `(key, item key)`, node initialisation
/// `(node, key, value)` and node allocation.
const MAP_SLOT_HASH: u32 = 0x04;
const MAP_SLOT_KEY_EQUAL: u32 = 0x08;
const MAP_SLOT_INIT_NODE: u32 = 0x0c;
const MAP_SLOT_NEW_NODE: u32 = 0x14;

/// `GetCurrentThreadId` import slot.
const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;

/// `Sleep` import slot.
const IMPORT_SLEEP: u32 = 0x00fd_f104;
/// `CreateSemaphoreA` import slot.
const IMPORT_CREATE_SEMAPHORE: u32 = 0x00fd_f0b4;
/// `ReleaseSemaphore` import slot.
const IMPORT_RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
/// `CloseHandle` import slot.
const IMPORT_CLOSE_HANDLE: u32 = 0x00fd_f07c;
/// `DebugBreak` import slot.
const IMPORT_DEBUG_BREAK: u32 = 0x00fd_f0c8;

// More virtual slots of a sound (`BSGameSound`, Xbox PDB vtable offsets,
// which match the PC).
const SOUND_SLOT_DESTRUCTOR: u32 = 0x00;
const SOUND_SLOT_IS_IN_DECAY: u32 = 0x08;
const SOUND_SLOT_IS_PAUSED: u32 = 0x0c;

const SOUND_SLOT_SET_ENVIRONMENT_TYPE: u32 = 0x18;
const SOUND_SLOT_OPEN: u32 = 0x24;

const SOUND_SLOT_PLAY: u32 = 0x30;
const SOUND_SLOT_PAUSE: u32 = 0x34;
const SOUND_SLOT_STOP: u32 = 0x38;
const SOUND_SLOT_SET_VOLUME: u32 = 0x3c;

const SOUND_SLOT_PROCESS_DATA_REQUEST: u32 = 0x48;
const SOUND_SLOT_SET_EMITTER_POSITION: u32 = 0x4c;
const SOUND_SLOT_SET_MIN_MAX: u32 = 0x5c;
const SOUND_SLOT_SET_ATTENUATION_CURVE: u32 = 0x60;
const SOUND_SLOT_SET_FREQUENCY: u32 = 0x64;
const SOUND_SLOT_GET_FREQUENCY: u32 = 0x68;
const SOUND_SLOT_SEEK: u32 = 0x6c;
// More fields of a sound (`BSGameSound`, Xbox PDB names, PC offsets).
const SOUND_STATE_FLAGS: u32 = 0x10;
const SOUND_MODIFIER_FLAGS: u32 = 0x0c;
const SOUND_REVERB_ATTENUATION: u32 = 0x1a;
const SOUND_FADER_ATTENUATION: u32 = 0x20;
const SOUND_CURRENT_VOLUME: u32 = 0x24;
const SOUND_BEGIN_TIME: u32 = 0x28;
const SOUND_END_TIME: u32 = 0x2c;
const SOUND_SAMPLES_PER_SECOND: u32 = 0x34;
const SOUND_HASH: u32 = 0x144;
const SOUND_DIRECTORY_HASH: u32 = 0x148;

const SOUND_FREQUENCY_VARIANCE: u32 = 0x158;
const SOUND_MOD_SAMPLES_PER_SECOND: u32 = 0x15a;
const SOUND_SYNCH_START_TIME: u32 = 0x15c;
const SOUND_CLEANUP_DELAY: u32 = 0x160;
const SOUND_COMPLETION_CALLBACK: u32 = 0x164;
const SOUND_PLAYED_CALLBACK: u32 = 0x168;
const SOUND_COMPLETION_CONTEXT: u32 = 0x16c;
const SOUND_PLAY_CONTEXT: u32 = 0x170;
const SOUND_LOOP_START: u32 = 0x174;
const SOUND_LOOP_END: u32 = 0x178;
const SOUND_BEAM_END: u32 = 0x17c;
const SOUND_PRIORITY: u32 = 0x188;
const SOUND_QUEUED_MESSAGES: u32 = 0x18c;

crate::image! {
    /// A Win32 `CRITICAL_SECTION` (24 bytes), as the manager embeds it.
    pub struct BSCriticalSection / BSCriticalSectionImage: 0x18 {
0x0 reserved_0: [u8; 24],
}

    /// `AudioMessageStack` (Xbox PDB), 0x10 bytes: a stack of free
    /// messages linked through their `pData` word.
    pub struct AudioMessageStack / AudioMessageStackImage: 0x10 {
0x00 iCount: u32,
0x04 bBottomless: bool,
0x5 reserved_5: [u8; 3],
0x08 pTop: u32,
0x0C iTimeLastAllocated: u32,
}

    /// `BSSoundMessage` (Xbox PDB), 0x20 bytes.
    pub struct BSSoundMessage / BSSoundMessageImage: 0x20 {
0x00 msg: u32,
0x04 iID: u32,
0x08 iData: u32,
0x0C pData: u32,
0x10 spData: u32,
0x14 vector3_x: f32,
0x18 vector3_y: f32,
0x1C vector3_z: f32,
}

    /// `BSDebugSoundInfo` (Xbox PDB), 0x23c bytes. The PC code fills only
    /// the fields below.
    pub struct BSDebugSoundInfo / BSDebugSoundInfoImage: 0x23C {
0x00 pName: u32,
0x04 Name: u8,
0x5 reserved_5: [u8; 259],
0x108 pFileName: u32,
0x10C FileName: u8,
0x10d reserved_10d: [u8; 259],
0x210 fRadiusMin: f32,
0x214 fRadiusMax: f32,
0x218 locationX: f32,
0x21C locationY: f32,
0x220 distanceToListener: f32,
0x224 iStateFlags: u32,
0x228 fBeginTime: f32,
0x22C fEndTime: f32,
0x230 iStaticAttenuation: u32,
0x234 iSystemAttenuation: u32,
0x238 iDistanceAttenuation: u32,
}

    /// `BSSoundInfo` (Xbox PDB), 0x254 bytes: the manager's record of a
    /// sound for the voice-state sync, the debug record at +0x18.
    pub struct BSSoundInfo / BSSoundInfoImage: 0x254 {
0x00 iID: u32,
0x04 fFrequency: f32,
0x08 fVolume: f32,
0x0C uiSoundType: u32,
0x10 uiDuration: u32,
0x14 bIsPlaying: u8,
0x15 reserved_15: [u8; 3],
0x18 pDebugInfo: Inline<BSDebugSoundInfo> = [u8; 4],
0x1c reserved_1c: [u8; 568],
}

    /// `BSAudioManager` (Xbox PDB), 0x188 bytes on PC.
    pub struct BSAudioManager / BSAudioManagerImage: 0x188 {
0x00 vtable: u32,
0x04 iMessageListIndex: u32,
0x08 iMessageProcessingListIndex: u32,
0x0C Messages: Inline<NiTPointerList> = [u8; 12],
0x18 reserved_18: [u8; 12],
0x24 FreeMessages: Inline<AudioMessageStack> = [u8; 16],
0x34 FreeQueueMessages: Inline<AudioMessageStack> = [u8; 16],
0x44 GarbageMessages: Inline<AudioMessageStack> = [u8; 16],
0x54 SoundList: Inline<NiTPointerMap> = [u8; 16],
0x64 SoundStateMap: Inline<NiTPointerMap> = [u8; 16],
0x74 StateUpdateMap: Inline<NiTPointerMap> = [u8; 16],
0x84 MovingRefrList: Inline<NiTPointerMap> = [u8; 16],
0x94 CachedSoundList: Inline<NiTPointerList> = [u8; 12],
0xA0 iCurrentCachSize: u32,
0xA4 iWeatherFlags: u32,
0xA8 fCurrentGamehour: f32,
0xAC MessageCritSection: Inline<BSCriticalSection> = [u8; 24],
0xC4 StateCritSection: Inline<BSCriticalSection> = [u8; 24],
0xDC CacheCritSection: Inline<BSCriticalSection> = [u8; 24],
0xF4 ProcessingCritSection: Inline<BSCriticalSection> = [u8; 24],
0x10C CacheLoadTaskCritSection: Inline<BSCriticalSection> = [u8; 24],
0x124 CacheLoadTaskList: Inline<NiTPointerList> = [u8; 12],
0x130 iDelayTimerDelta: u32,
0x134 bPrecacheCompleted: bool,
0x135 bListenerMoved: bool,
0x136 reserved_136: [u8; 2],
0x138 dwAudioThreadID: u32,
0x13C pUpdateThread: u32,
0x140 fMasterVolume: f32,
0x144 fFootVolume: f32,
0x148 fVoiceVolume: f32,
0x14C fEffectsVolume: f32,
0x150 fMusicVolume: f32,
0x154 fRadioVolume: f32,
0x158 fMasterSecondaryVolume: f32,
0x15C fFootSecondaryVolume: f32,
0x160 fVoiceSecondaryVolume: f32,
0x164 fEffectsSecondaryVolume: f32,
0x168 fMusicSecondaryVolume: f32,
0x16C fRadioSecondaryVolume: f32,
0x170 iMuteMask: u32,
0x174 bDialogueFade: bool,
0x175 bListenerUnderwater: bool,
0x176 reserved_176: [u8; 2],
0x178 pPauseEntries: u32,
0x17C iPauseListSize: u32,
0x180 iNextID: u32,
0x184 bIgnoreGlobalTimeMultiplier: bool,
0x185 reserved_185: [u8; 3],
}
}

crate::image! {
    /// `AudioLoadTask` (Xbox PDB), 0x38 bytes, derived from `BSTask`: the
    /// fields before `pSound` are those of the task bases (not declared).
    pub struct AudioLoadTask / AudioLoadTaskImage: 0x38 {
0x0 reserved_0: [u8; 48],
0x30 pSound: u32,
0x34 reserved_34: [u8; 4],
}

    /// `BSAudioManagerThread` (Xbox PDB), 0x4c bytes on PC: a `BSThread`
    /// (0x30 bytes, its critical section 0x18 here) followed by the two
    /// semaphores (`m_SuspendSema` at +0x30 and `m_SuspendedSema` at +0x3c,
    /// each count, handle, maximum count).
    pub struct BSAudioManagerThread / BSAudioManagerThreadImage: 0x4C {
0x0 reserved_0: [u8; 36],
0x24 m_ThreadID: u32,
0x28 reserved_28: [u8; 32],
0x48 m_bSuspended: bool,
0x49 reserved_49: [u8; 3],
}
}

/// Appends the pointer `element` to the pointer list at `list` (`00ae8bf0`,
/// which the engine map names `GetFromCache`; its body adds a node and
/// stores the pointer in it).
fn list_append_pointer(e: &mut Engine, list: u32, element: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        e.call(LIST_APPEND_POINTER, &[list, slot.addr()]);
    });
}

/// Enters the critical section at `section`.
fn enter_section(e: &mut Engine, section: u32) {
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &[section]);
}

/// Leaves the critical section at `section`.
fn leave_section(e: &mut Engine, section: u32) {
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &[section]);
}

/// Adds a reference to the reference-counted object at `object` (the count
/// is at +4), as the inlined smart-pointer constructor does for a non-null
/// pointer.
fn add_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &[object + 4]);
    }
}

/// Drops a reference of the object at `object`; when the count reaches
/// zero calls its virtual method at +4 (the inlined smart-pointer
/// destructor).
fn drop_reference(e: &mut Engine, object: u32) {
    if object != 0 && e.call(IMPORT_INTERLOCKED_DECREMENT, &[object + 4]).u32() == 0 {
        e.vcall(object, 4, &[]);
    }
}

/// The inlined start of an `NiTPointerMap` walk: the first item of the
/// first non-empty bucket, or 0 for an empty map.
fn map_first_item(e: &Engine, map: Ptr<NiTPointerMap>) -> u32 {
    let buckets = e.get(map, NiTPointerMap::m_uiHashSize);
    let table = e.get(map, NiTPointerMap::m_ppkHashTable);
    for index in 0..buckets {
        let item = e.mem.u32(table.wrapping_add(index * 4));
        if item != 0 {
            return item;
        }
    }
    0
}

/// `GetNext` (`00a0c850`) on a map: returns the item's key and value and
/// moves `position` to the next item (0 at the end).
fn map_next(e: &mut Engine, map: Ptr<NiTPointerMap>, position: &mut u32) -> (u32, u32) {
    let current = *position;
    e.with_stack(12, |e, slots| {
        e.mem.set_u32(slots.addr(), current);
        e.call(
            MAP_GET_NEXT,
            &[map.addr(), slots.addr(), slots.addr() + 4, slots.addr() + 8],
        );
        *position = e.mem.u32(slots.addr());
        (e.mem.u32(slots.addr() + 4), e.mem.u32(slots.addr() + 8))
    })
}

/// `GetAt` (`00a1e380`) on a map: whether the key is present, and the value
/// slot afterwards (it keeps `initial` when the key is absent).
fn map_get(e: &mut Engine, map: Ptr<NiTPointerMap>, key: u32, initial: u32) -> (bool, u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), initial);
        let found = e
            .call(MAP_GET_VALUE, &[map.addr(), key, slot.addr()])
            .bool();
        (found, e.mem.u32(slot.addr()))
    })
}

/// Reads the three words at the default message vector.
fn default_message_vector(e: &Engine) -> (f32, f32, f32) {
    (
        e.global::<f32>(DEFAULT_MESSAGE_VECTOR),
        e.global::<f32>(DEFAULT_MESSAGE_VECTOR + 4),
        e.global::<f32>(DEFAULT_MESSAGE_VECTOR + 8),
    )
}

/// What most public methods do: queue a message of type `kind` with the
/// three words, a null smart pointer and the default vector.
fn queue_plain(e: &mut Engine, this: Ptr<BSAudioManager>, kind: u32, a: u32, b: u32, c: u32) {
    let (x, y, z) = default_message_vector(e);
    e.call(0x00ad_b1a0, &args![this, kind, a, b, c, 0, x, y, z]);
}

/// The `float * 1000` then truncate that several wrappers do inline
/// (`FISTP` with truncation, the low word of the 64-bit result).
fn scaled_milliseconds_inline(e: &Engine, seconds: f32) -> u32 {
    let scale = e.mem.f64(MILLISECOND_SCALE);
    let scaled = seconds as f64 * scale;
    truncated_dword(scaled)
}

/// Runs `body` with the audio TLS context word set to 0xb, restoring the
/// previous value afterwards (the prologue/epilogue of the audio methods
/// that save and set `+0x2b4` of the thread block).
fn in_audio_context<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let at = e.tls() + AUDIO_TLS_CONTEXT;
    let previous = e.mem.u32(at);
    e.mem.set_u32(at, AUDIO_CONTEXT_VALUE);
    let result = body(e);
    e.mem.set_u32(at, previous);
    result
}

/// Stores the handle of no sound in `result`.
fn set_invalid_handle(e: &mut Engine, result: Ptr<BSSoundHandle>) {
    e.set(result, BSSoundHandle::id, 0xffff_ffff);
    e.set(result, BSSoundHandle::assume_success, false);
    e.set(result, BSSoundHandle::state, 0);
}

/// The flag changes `GetSoundHandleByName` and `GetSoundHandleByNumericID`
/// make to the caller's flags from the bits the `BSAudio` callback wrote:
/// bit 0x2000000 or bit 0x4000000 of `written` selects that bit in the
/// flags and clears bit 0x10.
fn apply_written_sound_flags(written: u32, mut flags: u32) -> u32 {
    if written & 0x200_0000 != 0 {
        flags |= 0x200_0000;
        flags &= !0x10;
    } else if written & 0x400_0000 != 0 {
        flags |= 0x400_0000;
        flags &= !0x10;
    }
    flags
}

/// The shared opening of `GetSoundHandleByName` and
/// `GetSoundHandleByNumericID`: asks the `BSAudio` callback at
/// `callback_offset` about `argument` (it fills a 264-byte buffer, a word of
/// flags and a word of extra data). Returns the buffer's address, the
/// flags it wrote and the extra word when the audio is enabled and the
/// callback exists and answered true; `None` otherwise.
fn sound_handle_callback(
    e: &mut Engine,
    callback_offset: u32,
    argument: u32,
    body: impl FnOnce(&mut Engine, u32, u32, u32),
) -> bool {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let callback = e.mem.u32(audio + callback_offset);
    if callback == 0 {
        return false;
    }
    e.with_stack(0x108 + 8, |e, block| {
        let buffer = block.addr();
        let written_slot = buffer + 0x108;
        let extra_slot = buffer + 0x10c;
        if !e
            .call(callback, &[argument, buffer, written_slot, extra_slot])
            .bool()
        {
            return false;
        }
        let written = e.mem.u32(written_slot);
        let extra = e.mem.u32(extra_slot);
        body(e, buffer, written, extra);
        true
    })
}

// Typed from 00ae5680
/// `BSAudioManager::GetSoundHandleByName` (Xbox PDB): fills `result` with a
/// handle for the sound `name` stands for. The handle is empty (id -1) when
/// the audio is disabled, `BSAudio` has no name callback (`pfnNameCallback`,
/// +0x24), the callback answers false or leaves the file name empty.
/// Otherwise `flags` gets bits 0x1 and 0x8000000 when the callback set
/// 0x8000000 and bit 0x2000000 or 0x4000000 (instead of 0x10) as the
/// callback set them, and the handle comes from `GetSoundHandleByFilename`
/// with the file name and the callback's extra word. Returns `result`.
// Translation incomplete: 00ae5680 - the /GS stack cookie check (00ec408c) is not translated.
pub fn bs_audio_manager_get_sound_handle_by_name(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    result: Ptr<BSSoundHandle>,
    name: u32,
    mut flags: u32,
) -> Ptr<BSSoundHandle> {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + AUDIO_ENABLED) == 0 {
        set_invalid_handle(e, result);
        return result;
    }
    let found = sound_handle_callback(e, AUDIO_NAME_CALLBACK, name, |e, buffer, written, extra| {
        if written & 0x800_0000 != 0 {
            flags |= 1;
            flags |= 0x800_0000;
        }
        flags = apply_written_sound_flags(written, flags);
        if e.mem.u8(buffer) == 0 {
            set_invalid_handle(e, result);
        } else {
            e.call(0x00ae_5a50, &args![this, result, buffer, flags, extra]);
        }
    });
    if !found {
        set_invalid_handle(e, result);
    }
    result
}

// Typed from 00ae5870
/// `BSAudioManager::GetSoundHandleByNumericID` (Xbox PDB): like
/// `GetSoundHandleByName` through the ID callback (`pfnIDCallback`, +0x20)
/// with `id`, without the empty-name test. The flags change a little
/// differently: callback bit 0x1 with caller bit 0x2 turns 0x2 into 0x1, and
/// callback bit 0x8000000 sets 0x1 and 0x8000000 and clears 0x2.
// Translation incomplete: 00ae5870 - the /GS stack cookie check (00ec408c) is not translated.
pub fn bs_audio_manager_get_sound_handle_by_numeric_id(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    result: Ptr<BSSoundHandle>,
    id: u32,
    mut flags: u32,
) -> Ptr<BSSoundHandle> {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + AUDIO_ENABLED) == 0 {
        set_invalid_handle(e, result);
        return result;
    }
    let found = sound_handle_callback(e, AUDIO_ID_CALLBACK, id, |e, buffer, written, extra| {
        if written & 1 != 0 && flags & 2 != 0 {
            flags = (flags & !2) | 1;
        }
        if written & 0x800_0000 != 0 {
            flags |= 0x800_0000;
            flags |= 1;
            flags &= !2;
        }
        flags = apply_written_sound_flags(written, flags);
        e.call(0x00ae_5a50, &args![this, result, buffer, flags, extra]);
    });
    if !found {
        set_invalid_handle(e, result);
    }
    result
}

// Typed from 00ae5a50
/// `BSAudioManager::GetSoundHandleByFilename` (Xbox PDB): creates a sound
/// for `filename` and fills `result` with its handle (id = the next
/// `iNextID`). With the audio disabled or an empty file name (it logs
/// `00ae5b02`'s message, `0x10a34f8`) the handle is empty. A name with
/// neither bit 0x1 nor 0x2 in `flags` gets bit 0x1 (and is logged). The sound
/// (slot 0x14 of `BSAudio`) gets the flags, the id, the cleanup delay of
/// `fAudioDebugDelay` seconds in milliseconds, and the listener's
/// environment type (listener slot 0x2c, sound slot 0x18). A `BSSoundInfo`
/// record (0x254 bytes) for the id goes into the state map (+0x64) under the
/// state critical section. When `extra` is not 0 the settings callback
/// (`BSAudio` +0x2c) is asked for flags (bit 0x8000000 sets 0x1 and
/// 0x8000000 and clears 0x2; bits 0x10, 0x2000000 and 0x4000000 are taken
/// over from it) and a word that becomes the sound's modifier flags (+0xc);
/// then message 0x25 (add sound to list) is queued with the sound, the
/// callback is run again with no output, and the loop-point callback
/// (slot 0x10) fills the sound's loop points (+0x174, +0x178).
// Translation incomplete: 00ae5a50 - C++ exception unwinding (SEH frame state) and the sound-handle temporaries' cleanup are not translated.
pub fn bs_audio_manager_get_sound_handle_by_filename(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    result: Ptr<BSSoundHandle>,
    filename: u32,
    mut flags: u32,
    extra: u32,
) -> Ptr<BSSoundHandle> {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + AUDIO_ENABLED) == 0 {
        set_invalid_handle(e, result);
        return result;
    }
    let id = e.get(this, BSAudioManager::iNextID);
    e.set(this, BSAudioManager::iNextID, id.wrapping_add(1));
    if e.mem.u8(filename) == 0 {
        e.call(DEBUG_PRINT, &[NO_FILENAME_MESSAGE]);
        set_invalid_handle(e, result);
        return result;
    }
    if flags & 1 == 0 && flags & 2 == 0 {
        e.call(DEBUG_PRINT, &[NO_DIMENSION_MESSAGE, filename]);
        flags |= 1;
    }
    let sound = e
        .vcall(audio, AUDIO_SLOT_CREATE_NEW_GAME_SOUND, &[filename])
        .u32();
    e.mem.set_u32(sound + SOUND_TYPE_FLAGS, flags);
    e.mem.set_u32(sound + SOUND_ID, id);
    let delay = e.global::<f32>(AUDIO_DEBUG_DELAY_SETTING);
    let delay_ms = scaled_milliseconds_inline(e, delay);
    e.mem.set_u32(sound + SOUND_CLEANUP_DELAY, delay_ms);
    let listener = e.mem.u32(audio + AUDIO_LISTENER);
    if listener != 0 {
        let environment = e.vcall(listener, LISTENER_SLOT_GET_ENVIRONMENT, &[]).u32();
        e.vcall(sound, SOUND_SLOT_SET_ENVIRONMENT_TYPE, &[environment]);
    }
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0xb4`, the cookie): 0xc4 bytes.
    // The handle the caller gets (the id, no assumed success, state 0) at +0x94 (`EBP-0x30`),
    // the settings word at +0xac (`EBP-0x18`), the loop points at +0xa0 and +0xb0
    // (`EBP-0x24`, `EBP-0x14`).
    e.with_stack(0xc4, |e, frame| {
        let frame = frame.addr();
        let handle = frame + 0x94;
        e.mem.set_u32(handle, id);
        e.mem.set_u8(handle + 4, 0);
        e.mem.set_u32(handle + 8, 0);
        let section = this.addr() + 0xc4;
        enter_section(e, section);
        let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x254]).u32();
        let record = if raw != 0 {
            e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &[raw + 0x18]);
            e.mem.set_u32(raw, id);
            e.mem.set_u32(raw + 0xc, 0);
            e.mem.set_u32(raw + 0x10, 0);
            e.mem.set_u8(raw + 0x14, 0);
            raw
        } else {
            0
        };
        e.call(MAP_SET_VALUE, &[this.addr() + 0x64, id, record]);
        leave_section(e, section);
        let settings_callback = e.mem.u32(audio + AUDIO_SETTINGS_CALLBACK);
        let mut settings_flags = 0;
        let word = frame + 0xac;
        e.mem.set_u32(word, 0);
        if extra != 0 && settings_callback != 0 {
            settings_flags = e.call(settings_callback, &[handle, extra, word]).u32();
        }
        let settings_word = e.mem.u32(word);
        e.mem.set_u32(sound + SOUND_MODIFIER_FLAGS, settings_word);
        if settings_flags != 0 {
            if settings_flags & 0x800_0000 != 0 {
                flags = (flags & !2) | 1 | 0x800_0000;
            }
            if settings_flags & 0x10 != 0
                || settings_flags & 0x200_0000 != 0
                || settings_flags & 0x400_0000 != 0
            {
                flags = (settings_flags & 0x600_0010) | (flags & 0xf9ff_ffef);
            }
            e.mem.set_u32(sound + SOUND_TYPE_FLAGS, flags);
        }
        queue_plain(e, this, 0x25, id, 0, sound);
        if extra != 0 && settings_callback != 0 {
            e.call(settings_callback, &[handle, extra, 0]);
        }
        let loop_callback = e
            .vcall(audio, AUDIO_SLOT_GET_LOOP_POINT_CALLBACK, &[])
            .u32();
        let (start_slot, end_slot) = (frame + 0xa0, frame + 0xb0);
        e.mem.set_u32(start_slot, 0);
        e.mem.set_u32(end_slot, 0);
        if loop_callback != 0 && e.call(loop_callback, &[extra, start_slot, end_slot]).bool() {
            let start = e.mem.u32(start_slot);
            let end = e.mem.u32(end_slot);
            e.mem.set_u32(sound + SOUND_LOOP_START, start);
            e.mem.set_u32(sound + SOUND_LOOP_END, end);
        }
        // The caller gets the handle record as the callbacks left it.
        let handle_id = e.mem.u32(handle);
        let assumed = e.mem.u8(handle + 4) != 0;
        let state = e.mem.u32(handle + 8);
        e.set(result, BSSoundHandle::id, handle_id);
        e.set(result, BSSoundHandle::assume_success, assumed);
        e.set(result, BSSoundHandle::state, state);
    });
    result
}

// Typed from 00ae5f70
/// Fills `result` with the handle of no sound and returns it (unnamed in
/// the engine map). It takes six more stack words that it never reads.
#[allow(clippy::too_many_arguments)]
pub fn fn_00ae5f70(
    e: &mut Engine,
    _this: Ptr<BSAudioManager>,
    result: Ptr<BSSoundHandle>,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> Ptr<BSSoundHandle> {
    set_invalid_handle(e, result);
    result
}

// Typed from 00ae5fb0
/// Compares the unsigned words `a` and `b` point to (unnamed in the engine
/// map; the comparison `GetDebugString` sorts its lines with): -1 when the
/// first is smaller, 1 when the second is, else 0.
pub fn fn_00ae5fb0(e: &mut Engine, a: u32, b: u32) -> i32 {
    let first = e.mem.u32(a);
    let second = e.mem.u32(b);
    if first < second {
        -1
    } else {
        (second < first) as i32
    }
}

/// Appends a line to the debug list `list` (a head node of
/// `BSSimpleList<AudioDebugString *>`): an 8-byte record of the sort index
/// and the text, added through `00af25b0`.
fn add_debug_line(e: &mut Engine, list: u32, index: u32, text: u32) {
    let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 8]).u32();
    if raw != 0 {
        e.mem.set_u32(raw, index);
        e.mem.set_u32(raw + 4, text);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), raw);
        e.call(SIMPLE_LIST_ADD, &[list, slot.addr()]);
    });
}

/// The lines `GetDebugString` adds for the pages 1 to 10: the text appended
/// to `Page %i`, and the filter bits (or, for page 10, the stopped-sounds
/// mode).
const DEBUG_PAGES: [(u32, u32); 10] = [
    (0x010a_36b4, 2),
    (0x010a_36a8, 1),
    (0x010a_3694, 0x800_0000),
    (0x010a_3684, 4),
    (0x010a_3670, 8),
    (0x010a_3660, 0x20),
    (0x010a_3650, 0x1000),
    (0x010a_3638, 0x4000_0000),
    (0x010a_3624, 0x1000_0000),
    (0x010a_3608, 0),
];

/// Copies the debug record of the sound state `record` into `target` (a
/// `BSDebugSoundInfo`), through a temporary built by `00ae8b40`.
fn copy_debug_record(e: &mut Engine, target: u32, record: u32) {
    e.with_stack(0x23c, |e, temporary| {
        let source = e.call(DEBUG_INFO_GETTER, &[record, temporary.addr()]).u32();
        e.call(DEBUG_SOUND_INFO_ASSIGN, &[target, source]);
        e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &[temporary.addr()]);
    });
}

// Typed from 00ae5ff0
/// `BSAudioManager::GetDebugString` (Xbox PDB): builds the on-screen sound
/// list for `page` and returns it (the head node of a
/// `BSSimpleList<AudioDebugString *>`, each record a sort index and a
/// text). The voice states are synchronized first. Pages 0 to 98 start with
/// the lines `Page %i` plus the page's filter text (pages 1 to 10 select a
/// sound-type bit, page 10 the stopped or silent sounds) and `ID IsPlaying?`;
/// page 99 filters on type bit 0x800. Then, under the state critical
/// section, at most 19 entries of the state map are listed: those that are
/// playing and audible (largest attenuation at most 3000), or, on page 10,
/// the others, that pass the type filter. A sound with a file name gets one
/// line with its name (from the last backslash), playing state, distances
/// and attenuations (the format depends on its type bits 0x1, 0x2 and
/// 0x8000000); one without gets `id state`. The list is sorted by index
/// (`00ae81e0` with `00ae5fb0`).
// Translation incomplete: 00ae5ff0 - C++ exception unwinding (SEH frame state) and the /GS stack cookie check (00ec408c) are not translated.
pub fn bs_audio_manager_get_debug_string(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    page: u32,
) -> u32 {
    let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 8]).u32();
    let list = if raw != 0 {
        e.mem.set_u32(raw, 0);
        e.mem.set_u32(raw + 4, 0);
        raw
    } else {
        0
    };
    let mut filter = 0xffff_ffffu32;
    e.call(0x00ad_a330, &args![this]);
    let mut only_stopped = false;
    if page < 99 {
        let text = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x104]).u32();
        e.call(SPRINTF, &[text, DEBUG_PAGE_FORMAT, page.wrapping_add(1)]);
        if (1..=10).contains(&page) {
            let (suffix, bits) = DEBUG_PAGES[page as usize - 1];
            e.call(STRCAT, &[text, suffix]);
            if page == 10 {
                only_stopped = true;
            } else {
                filter = bits;
            }
        }
        add_debug_line(e, list, 0, text);
        let text = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x104]).u32();
        e.call(SPRINTF, &[text, DEBUG_HEADER_FORMAT]);
        add_debug_line(e, list, 1, text);
    } else if page == 99 {
        filter = 0x800;
    }
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    let states = this.at(BSAudioManager::SoundStateMap);
    let mut position = map_first_item(e, states);
    // The exe's frame: the exception record (three pushes) and `SUB ESP,0xa84` under `EBP`, 0xa90
    // bytes; the sound info record at `EBP - 0x494` (00ae6443).
    e.with_stack(0xa90, |e, frame| {
        let info = frame.addr() + 0xa90 - 0x494;
        e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &[info]);
        let mut counter = 1i32;
        while position != 0 && counter < 0x14 {
            let (_key, record) = map_next(e, states, &mut position);
            let text = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x104]).u32();
            let mut loudest = 0u32;
            if record != 0 {
                copy_debug_record(e, info, record);
                let static_attenuation = e.mem.u32(info + 0x230);
                let system_attenuation = e.mem.u32(info + 0x234);
                let distance_attenuation = e.mem.u32(info + 0x238);
                loudest = loudest.max(static_attenuation);
                loudest = loudest.max(system_attenuation);
                loudest = loudest.max(distance_attenuation);
            }
            let playing = record != 0 && e.mem.u8(record + 0x14) != 0;
            let audible = (loudest as i32) <= 0xbb8;
            let listed = if only_stopped && record != 0 {
                !playing || !audible
            } else {
                !only_stopped && record != 0 && playing && audible
            };
            if !listed || e.mem.u32(record + 0xc) & filter == 0 {
                continue;
            }
            copy_debug_record(e, info, record);
            let id = e.mem.u32(record);
            let state_text = if playing { PLAY_TEXT } else { STOP_TEXT };
            let name = e.mem.u32(info + 0x108);
            if name != 0 {
                // The name pointer is made to point at the record's own buffer.
                let name = info + 0x10c;
                e.mem.set_u32(info + 0x108, name);
                let mut last = 0;
                e.with_stack(0x104 + 0x104, |e, buffers| {
                    let path = buffers.addr();
                    let formatted = path + 0x104;
                    e.call(STRCPY_S, &[path, 0x104, name]);
                    let mut slash = e.call(STRSTR, &[path, BACKSLASH_TEXT]).u32();
                    while slash != 0 && e.call(STRSTR, &[slash + 1, BACKSLASH_TEXT]).u32() != 0 {
                        slash = e.call(STRSTR, &[slash + 1, BACKSLASH_TEXT]).u32();
                    }
                    if slash != 0 && e.mem.u8(slash + 1) != 0 {
                        e.call(STRCPY_S, &[name, 0x104, slash]);
                        let kind = e.mem.u32(record + 0xc);
                        let distance = e.mem.f32(info + 0x220) as f64;
                        let minimum = e.mem.f32(info + 0x210) as f64;
                        let maximum = e.mem.f32(info + 0x214) as f64;
                        let static_attenuation = e.mem.u32(info + 0x230);
                        let system_attenuation = e.mem.u32(info + 0x234);
                        let distance_attenuation = e.mem.u32(info + 0x238);
                        let words = if kind & 2 != 0 {
                            args![
                                formatted,
                                DEBUG_3D_FORMAT,
                                id,
                                name,
                                state_text,
                                distance,
                                minimum,
                                maximum,
                                static_attenuation,
                                system_attenuation,
                                distance_attenuation
                            ]
                        } else if kind & 1 != 0 && kind & 0x800_0000 == 0 {
                            args![
                                formatted,
                                DEBUG_2D_FORMAT,
                                id,
                                name,
                                state_text,
                                static_attenuation,
                                system_attenuation
                            ]
                        } else if kind & 1 != 0 {
                            args![
                                formatted,
                                DEBUG_2D_RADIUS_FORMAT,
                                id,
                                name,
                                state_text,
                                distance,
                                minimum,
                                maximum,
                                static_attenuation,
                                system_attenuation,
                                distance_attenuation
                            ]
                        } else {
                            args![
                                formatted,
                                DEBUG_ERROR_FORMAT,
                                id,
                                name,
                                state_text,
                                static_attenuation,
                                system_attenuation
                            ]
                        };
                        e.call(SPRINTF, &words);
                        e.call(STRCPY_S, &[text, 0x104, formatted]);
                        last = 1;
                    }
                });
                if last == 0 {
                    e.call(DEALLOCATE, &[MEMORY_MANAGER, text]);
                    continue;
                }
            } else {
                e.with_stack(0x104, |e, formatted| {
                    let shown = if playing { PLAYING_TEXT } else { STOPPED_TEXT };
                    e.call(SPRINTF, &[formatted.addr(), DEBUG_PLAIN_FORMAT, id, shown]);
                    e.call(STRCAT, &[text, formatted.addr()]);
                });
            }
            add_debug_line(e, list, id.wrapping_add(2), text);
            counter += 1;
        }
        leave_section(e, section);
        typed_call!(
            FAMILY,
            0x00ae_81e0,
            bs_simple_list_audio_debug_string_sort(e, Ptr::new(list), DEBUG_LINE_COMPARE)
        );
        e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &[info]);
    });
    list
}

// Typed from 00ae6bf0
/// `BSAudioManager::SetAudioCacheSizeInK` (Xbox PDB): a size of 0 first
/// switches the cache off (`00ae6ca0`); a size under 4096 becomes the
/// `iAudioCacheSize` setting, a larger one is logged
/// (`AUDIO: Attempted to set audio cache size to %i...`) and ignored.
pub fn bs_audio_manager_set_audio_cache_size_in_k(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    size_in_k: u32,
) {
    if size_in_k == 0 {
        typed_call!(FAMILY, 0x00ae_6ca0, fn_00ae6ca0(e, this, 0));
    }
    if size_in_k < 0x1000 {
        e.mem.set_u32(AUDIO_CACHE_SIZE_SETTING, size_in_k);
    } else {
        e.call(DEBUG_PRINT, &[CACHE_SIZE_MESSAGE, size_in_k]);
    }
}

// Typed from 00ae6c60
/// Returns the `iAudioCacheSize` setting (unnamed in the engine map).
pub fn fn_00ae6c60(e: &mut Engine, _this: Ptr<BSAudioManager>) -> u32 {
    e.mem.u32(AUDIO_CACHE_SIZE_SETTING)
}

// Typed from 00ae6ca0
/// Stores `enabled` as the `bEnableAudioCache` setting (unnamed in the
/// engine map); switching it off flushes the cache (`00adcd80` with no
/// sound).
pub fn fn_00ae6ca0(e: &mut Engine, this: Ptr<BSAudioManager>, enabled: u8) {
    e.mem.set_u8(CACHE_ENABLED_SETTING, enabled);
    if enabled == 0 {
        e.call(0x00ad_cd80, &args![this, 0]);
    }
}

// Typed from 00ae6cf0
/// Returns the `bEnableAudioCache` setting (unnamed in the engine map).
pub fn fn_00ae6cf0(e: &mut Engine, _this: Ptr<BSAudioManager>) -> u8 {
    e.mem.u8(CACHE_ENABLED_SETTING)
}

/// The address of entry `index` of the pause table (`pPauseEntries`, 8
/// bytes each: a type mask and a mode word; `iPauseListSize` entries).
fn pause_entry(e: &Engine, this: Ptr<BSAudioManager>, index: u32) -> u32 {
    e.get(this, BSAudioManager::pPauseEntries)
        .wrapping_add(index.wrapping_mul(8))
}

// Typed from 00ae6d30
/// Whether the sound type mask `mask` is held by the pause table (unnamed in
/// the engine map): an entry of mode 1 matches when all its bits are in
/// `mask`, one of mode 2 when any of them is.
pub fn fn_00ae6d30(e: &mut Engine, this: Ptr<BSAudioManager>, mask: u32) -> bool {
    let size = e.get(this, BSAudioManager::iPauseListSize);
    for index in 0..size {
        let entry = pause_entry(e, this, index);
        let held = e.mem.u32(entry);
        let mode = e.mem.u16(entry + 4);
        if mode == 1 && mask & held == held {
            return true;
        }
        if mode == 2 && mask & held != 0 {
            return true;
        }
    }
    false
}

// Typed from 00ae6de0
/// Puts `mask` into the first free entry of the pause table (unnamed in the
/// engine map): mode 1 when `exact` is set, else 2. False when the table is
/// full.
pub fn fn_00ae6de0(e: &mut Engine, this: Ptr<BSAudioManager>, mask: u32, exact: u8) -> bool {
    let size = e.get(this, BSAudioManager::iPauseListSize);
    for index in 0..size {
        let entry = pause_entry(e, this, index);
        if e.mem.u16(entry + 4) == 0 {
            e.mem.set_u16(entry + 4, if exact != 0 { 1 } else { 2 });
            e.mem.set_u32(entry, mask);
            return true;
        }
    }
    false
}

// Typed from 00ae6e60
/// Clears the pause-table entry that holds `mask` in mode 1 (`exact` set) or
/// mode 2 (unnamed in the engine map). False when there is none.
pub fn fn_00ae6e60(e: &mut Engine, this: Ptr<BSAudioManager>, mask: u32, exact: u8) -> bool {
    let size = e.get(this, BSAudioManager::iPauseListSize);
    for index in 0..size {
        let entry = pause_entry(e, this, index);
        let mode = e.mem.u16(entry + 4);
        if e.mem.u32(entry) == mask && ((exact == 0 && mode == 2) || (exact != 0 && mode == 1)) {
            e.mem.set_u16(entry + 4, 0);
            e.mem.set_u32(entry, 0);
            return true;
        }
    }
    false
}

// Typed from 00ae6f10
/// `BSAudioManager::RemoveLoadTask` (Xbox PDB): under the load-task
/// critical section (+0x10c), removes `task` from `CacheLoadTaskList`
/// (+0x124).
pub fn bs_audio_manager_remove_load_task(e: &mut Engine, this: Ptr<BSAudioManager>, task: u32) {
    let section = this.addr() + 0x10c;
    enter_section(e, section);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), task);
        typed_call!(
            FAMILY,
            0x00ae_8150,
            fn_00ae8150(e, this.addr() + 0x124, slot.addr())
        );
    });
    leave_section(e, section);
}

// Typed from 00ae6f50
/// The `AudioLoadTask` constructor (unnamed in the engine map): the base
/// constructor (`00c3ce60`, argument 0), the vtable `010a3718`, the sound
/// (+0x30), the sound's file name (+0x36) fixed into a 260-byte buffer
/// (`00af4310`) and set as the task's file name (`00c3cee0`), and context 3
/// (`00c3cf60`). Returns `this`.
// Translation incomplete: 00ae6f50 - C++ exception unwinding (SEH frame state) and the /GS stack cookie check (00ec408c) are not translated.
pub fn fn_00ae6f50(e: &mut Engine, this: Ptr<AudioLoadTask>, sound: u32) -> Ptr<AudioLoadTask> {
    e.call(LOAD_TASK_BASE_CONSTRUCTOR, &[this.addr(), 0]);
    e.mem.set_u32(this.addr(), AUDIO_LOAD_TASK_VTABLE);
    e.set(this, AudioLoadTask::pSound, sound);
    e.with_stack(0x104, |e, buffer| {
        let sound = e.get(this, AudioLoadTask::pSound);
        e.call(
            FILE_NAME_FIX,
            &[sound + SOUND_FILENAME, buffer.addr(), 0x104],
        );
        e.call(LOAD_TASK_SET_FILE_NAME, &[this.addr(), buffer.addr()]);
    });
    e.call(LOAD_TASK_SET_CONTEXT, &[this.addr(), 3]);
    this
}

// Typed from 00ae7020
/// The `AudioLoadTask` destructor body (unnamed in the engine map): resets
/// the vtable to `010a3718` and runs the base destructor (`00c3cea0`). The
/// sound pointer is copied onto itself and stays.
pub fn fn_00ae7020(e: &mut Engine, this: Ptr<AudioLoadTask>) {
    e.mem.set_u32(this.addr(), AUDIO_LOAD_TASK_VTABLE);
    e.call(LOAD_TASK_BASE_DESTRUCTOR, &[this.addr()]);
}

// Typed from 00ae7050
/// `AudioLoadTask::Run` (Xbox PDB): loads the task's sound. When the sound
/// has no hash but a directory hash, its hashes are calculated (`00ae9d50`);
/// if it is in the cache then (`IsInCache`, the manager singleton) a sound
/// without type bit 0x8000 loses state bits 0x200 and 0x1000 and gets 0x10,
/// and one with it is deleted. A sound with type bit 0x8000 whose hash is the
/// one `011f6e0c` remembers, less than a second after the tick
/// `011f6e10`, is deleted. Otherwise the sound is opened (slot 0x24); with
/// type bit 0x8000 a successful open remembers the hash and the tick and
/// queues message 0x33 (add sound to cache) with the sound, a failed one
/// deletes it.
// Translation incomplete: 00ae7050 - C++ exception unwinding (SEH frame state) around the message's temporary is not translated.
pub fn audio_load_task_run(e: &mut Engine, this: Ptr<AudioLoadTask>) {
    let sound = e.get(this, AudioLoadTask::pSound);
    let cache_flag = e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x8000 != 0;
    if e.mem.u32(sound + SOUND_HASH) == 0 && e.mem.u32(sound + SOUND_DIRECTORY_HASH) != 0 {
        e.call(SOUND_CALCULATE_HASHES, &[sound, 1]);
        let hash = e.mem.u32(sound + SOUND_HASH);
        let manager = e.call(0x00ad_9060, &args![]).ptr::<BSAudioManager>();
        if e.call(0x00ad_d480, &args![manager, hash, 0]).bool() {
            if !cache_flag {
                let mut state = e.mem.u32(sound + SOUND_STATE_FLAGS);
                state &= !0x200;
                state &= !0x1000;
                state |= 0x10;
                e.mem.set_u32(sound + SOUND_STATE_FLAGS, state);
            } else {
                e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
            }
            return;
        }
    }
    if cache_flag && e.mem.u32(LAST_CACHED_HASH) == e.mem.u32(sound + SOUND_HASH) {
        let now = e.call(IMPORT_GET_TICK_COUNT, &[]).u32();
        if now.wrapping_sub(e.mem.u32(LAST_CACHED_TICK)) < 1000 {
            e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
            return;
        }
    }
    let opened = e.vcall(sound, SOUND_SLOT_OPEN, &[]).bool();
    if !cache_flag {
        return;
    }
    if opened {
        let hash = e.mem.u32(sound + SOUND_HASH);
        e.mem.set_u32(LAST_CACHED_HASH, hash);
        let now = e.call(IMPORT_GET_TICK_COUNT, &[]).u32();
        e.mem.set_u32(LAST_CACHED_TICK, now);
        let manager = e.call(0x00ad_9060, &args![]).ptr::<BSAudioManager>();
        queue_plain(e, manager, 0x33, 0, 0, sound);
    } else {
        e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
    }
}

// Typed from 00ae7360
/// `AudioLoadTask::Finish` (Xbox PDB): removes the task from the manager's
/// load list (`RemoveLoadTask` on the singleton). The sound pointer is
/// copied onto itself.
pub fn audio_load_task_finish(e: &mut Engine, this: Ptr<AudioLoadTask>) {
    let manager = e.call(0x00ad_9060, &args![]).ptr::<BSAudioManager>();
    typed_call!(
        FAMILY,
        0x00ae_6f10,
        bs_audio_manager_remove_load_task(e, manager, this.addr())
    );
}

// Typed from 00ae7390
/// `AudioLoadTask::Cancel` (Xbox PDB): removes the task from the manager's
/// load list; a sound with type bit 0x8000 is deleted, any other loses state
/// bit 0x200 and gets 0x10. Both stack words are ignored.
pub fn audio_load_task_cancel(
    e: &mut Engine,
    this: Ptr<AudioLoadTask>,
    _unused_1: u32,
    _unused_2: u32,
) {
    let manager = e.call(0x00ad_9060, &args![]).ptr::<BSAudioManager>();
    typed_call!(
        FAMILY,
        0x00ae_6f10,
        bs_audio_manager_remove_load_task(e, manager, this.addr())
    );
    let sound = e.get(this, AudioLoadTask::pSound);
    if sound == 0 {
        return;
    }
    if e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x8000 != 0 {
        e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
    } else {
        let mut state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        state &= !0x200;
        state |= 0x10;
        e.mem.set_u32(sound + SOUND_STATE_FLAGS, state);
    }
}

// Typed from 00ae7480
/// `AudioLoadTask::GetDescription` (Xbox PDB): hands the two caller words
/// and the text `audio load task` to `00c3d0e0` (the base description
/// formatter) and returns its result.
pub fn audio_load_task_get_description(
    e: &mut Engine,
    this: Ptr<AudioLoadTask>,
    buffer: u32,
    size: u32,
) -> u32 {
    e.call(
        LOAD_TASK_DESCRIBE,
        &[this.addr(), buffer, size, LOAD_TASK_DESCRIPTION],
    )
    .u32()
}

// Typed from 00ae74b0
/// `BSAudioManagerThread::ThreadProc` (Xbox PDB): the audio thread
/// `StartAudioThread` starts when audio runs on its own thread
/// (`bMultiThreadAudio`). Waits for the thread's first semaphore
/// (`m_SuspendSema`), counts it down, clears `m_bSuspended` and then never
/// returns: every millisecond it runs `Process` on the manager singleton
/// while the IO manager (`01202d98`) exists. `TES`'s set-up sets it
/// (`0044fedc`), after the audio thread starts, and only `TES`'s destructor
/// clears it, after the audio's shutdown. The
/// thread ends inside `Process`, on the stop message (`MTERMINATE_THREAD`,
/// `ExitThread`), and is suspended there by the suspend message.
pub fn bs_audio_manager_thread_thread_proc(e: &mut Engine, this: Ptr<BSAudioManagerThread>) -> u32 {
    let semaphore = this.addr() + 0x30;
    let handle = e.mem.u32(semaphore + 4);
    e.call(IMPORT_WAIT_FOR_SINGLE_OBJECT, &[handle, 0xffff_ffff]);
    e.call(IMPORT_INTERLOCKED_DECREMENT, &[semaphore]);
    e.set(this, BSAudioManagerThread::m_bSuspended, false);
    loop {
        if e.mem.u32(LOAD_QUEUE_GLOBAL) != 0 {
            let manager = e.call(0x00ad_9060, &args![]).ptr::<BSAudioManager>();
            e.call(0x00ad_dc00, &args![manager]);
        }
        e.call(IMPORT_SLEEP, &[1]);
    }
}

// Typed from 00ae7510
/// The `AudioMessageStack` constructor (unnamed in the engine map): an empty
/// stack that is not bottomless. Returns `this`.
pub fn fn_00ae7510(e: &mut Engine, this: Ptr<AudioMessageStack>) -> Ptr<AudioMessageStack> {
    e.set(this, AudioMessageStack::iCount, 0);
    e.set(this, AudioMessageStack::pTop, 0);
    e.set(this, AudioMessageStack::bBottomless, false);
    e.set(this, AudioMessageStack::iTimeLastAllocated, 0);
    this
}

// Typed from 00ae7550
/// The `AudioMessageStack` destructor (unnamed in the engine map): pops
/// every message and destroys and frees it.
pub fn fn_00ae7550(e: &mut Engine, this: Ptr<AudioMessageStack>) {
    loop {
        let top = e.get(this, AudioMessageStack::pTop);
        if top == 0 {
            break;
        }
        let next = e.mem.u32(top + 0xc);
        e.set(this, AudioMessageStack::pTop, next);
        let count = e.get(this, AudioMessageStack::iCount);
        e.set(this, AudioMessageStack::iCount, count.wrapping_sub(1));
        e.mem.set_u32(top + 0xc, 0);
        e.call(MESSAGE_DESTRUCTOR, &[top]);
        e.call(DEALLOCATE, &[MEMORY_MANAGER, top]);
    }
}

// Typed from 00ae75f0
/// `AudioMessageStack::Push` (Xbox PDB): puts `message` on the stack. A
/// bottomless stack of more than 0x200 messages whose last allocation was
/// over a second ago deletes the message instead. A null message does
/// nothing.
pub fn audio_message_stack_push(e: &mut Engine, this: Ptr<AudioMessageStack>, message: u32) {
    if message == 0 {
        return;
    }
    if e.get(this, AudioMessageStack::bBottomless) && e.get(this, AudioMessageStack::iCount) > 0x200
    {
        let now = e.call(IMPORT_GET_TICK_COUNT, &[]).u32();
        if now.wrapping_sub(e.get(this, AudioMessageStack::iTimeLastAllocated)) > 1000 {
            e.call(MESSAGE_DESTRUCTOR, &[message]);
            e.call(DEALLOCATE, &[MEMORY_MANAGER, message]);
            return;
        }
    }
    let top = e.get(this, AudioMessageStack::pTop);
    e.mem.set_u32(message + 0xc, top);
    e.set(this, AudioMessageStack::pTop, message);
    let count = e.get(this, AudioMessageStack::iCount);
    e.set(this, AudioMessageStack::iCount, count.wrapping_add(1));
}

// Typed from 00ae76b0
/// The pop of an `AudioMessageStack` (unnamed in the engine map): the top
/// message with its link cleared; on an empty bottomless stack a new
/// message (0x20 bytes, built by `00ae8650`) with `iTimeLastAllocated` set
/// to now; else 0.
// Translation incomplete: 00ae76b0 - C++ exception unwinding (SEH frame state) around the allocation is not translated.
pub fn fn_00ae76b0(e: &mut Engine, this: Ptr<AudioMessageStack>) -> u32 {
    let top = e.get(this, AudioMessageStack::pTop);
    if top != 0 {
        let next = e.mem.u32(top + 0xc);
        e.set(this, AudioMessageStack::pTop, next);
        e.mem.set_u32(top + 0xc, 0);
        let count = e.get(this, AudioMessageStack::iCount);
        e.set(this, AudioMessageStack::iCount, count.wrapping_sub(1));
        return top;
    }
    if e.get(this, AudioMessageStack::bBottomless) {
        let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x20]).u32();
        let message = if raw != 0 {
            e.call(MESSAGE_CONSTRUCTOR, &[raw]).u32()
        } else {
            0
        };
        e.mem.set_u32(message + 0xc, 0);
        let now = e.call(IMPORT_GET_TICK_COUNT, &[]).u32();
        e.set(this, AudioMessageStack::iTimeLastAllocated, now);
        return message;
    }
    0
}

// Typed from 00ae77a0
/// `BSAudioManager::~BSAudioManager`'s scalar deleting destructor (Xbox
/// PDB): the destructor body (`00ad93f0`), then, when bit 0 of `flags` is
/// set, the object is freed. Returns `this`.
pub fn bs_audio_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    flags: u32,
) -> Ptr<BSAudioManager> {
    e.call(0x00ad_93f0, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &[MEMORY_MANAGER, this.addr()]);
    }
    this
}

// Typed from 00ae77d0
/// `BSAudioManagerThread::BSAudioManagerThread` (Xbox PDB): the `BSThread`
/// constructor (`00aa6360`), the vtable `010a33d0`, and the two semaphores
/// (+0x30 and +0x3c: count 0, maximum 1, each made with `CreateSemaphoreA`);
/// `m_bSuspended` starts set. Returns `this`.
pub fn bs_audio_manager_thread_constructor(
    e: &mut Engine,
    this: Ptr<BSAudioManagerThread>,
) -> Ptr<BSAudioManagerThread> {
    e.call(THREAD_BASE_CONSTRUCTOR, &[this.addr()]);
    e.mem.set_u32(this.addr(), BSAUDIO_MANAGER_THREAD_VTABLE);
    for semaphore in [this.addr() + 0x30, this.addr() + 0x3c] {
        e.mem.set_u32(semaphore, 0);
        e.mem.set_u32(semaphore + 8, 1);
        let handle = e.call(IMPORT_CREATE_SEMAPHORE, &[0, 0, 1, 0]).u32();
        e.mem.set_u32(semaphore + 4, handle);
    }
    e.set(this, BSAudioManagerThread::m_bSuspended, true);
    this
}

// Typed from 00ae7870
/// `BSAudioManagerThread`'s scalar deleting destructor (Xbox PDB): the
/// destructor body (`00ae78a0`), then, when bit 0 of `flags` is set, the
/// object is freed. Returns `this`.
pub fn bs_audio_manager_thread_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSAudioManagerThread>,
    flags: u32,
) -> Ptr<BSAudioManagerThread> {
    typed_call!(FAMILY, 0x00ae_78a0, fn_00ae78a0(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &[MEMORY_MANAGER, this.addr()]);
    }
    this
}

// Typed from 00ae78a0
/// The `BSAudioManagerThread` destructor body (unnamed in the engine map):
/// resets the vtable to `010a33d0`, closes the two semaphore handles (+0x40,
/// +0x34) and runs the `BSThread` destructor (`00aa63c0`).
pub fn fn_00ae78a0(e: &mut Engine, this: Ptr<BSAudioManagerThread>) {
    e.mem.set_u32(this.addr(), BSAUDIO_MANAGER_THREAD_VTABLE);
    let handle = e.mem.u32(this.addr() + 0x40);
    e.call(IMPORT_CLOSE_HANDLE, &[handle]);
    let handle = e.mem.u32(this.addr() + 0x34);
    e.call(IMPORT_CLOSE_HANDLE, &[handle]);
    e.call(THREAD_BASE_DESTRUCTOR, &[this.addr()]);
}

// Typed from 00ae7920
/// `BSSoundInfo::operator=` (Xbox PDB): member-wise copy of `other` (the id,
/// the two floats, the type, the duration, the playing byte) and
/// `BSDebugSoundInfo::operator=` for the debug record at +0x18. Returns
/// `this`.
pub fn bs_sound_info_operator_assign(
    e: &mut Engine,
    this: Ptr<BSSoundInfo>,
    other: Ptr<BSSoundInfo>,
) -> Ptr<BSSoundInfo> {
    let id = e.get(other, BSSoundInfo::iID);
    e.set(this, BSSoundInfo::iID, id);
    let frequency = x87_quiet(e.get(other, BSSoundInfo::fFrequency));
    e.set(this, BSSoundInfo::fFrequency, frequency);
    let volume = x87_quiet(e.get(other, BSSoundInfo::fVolume));
    e.set(this, BSSoundInfo::fVolume, volume);
    let sound_type = e.get(other, BSSoundInfo::uiSoundType);
    e.set(this, BSSoundInfo::uiSoundType, sound_type);
    let duration = e.get(other, BSSoundInfo::uiDuration);
    e.set(this, BSSoundInfo::uiDuration, duration);
    let playing = e.get(other, BSSoundInfo::bIsPlaying);
    e.set(this, BSSoundInfo::bIsPlaying, playing);
    e.call(
        DEBUG_SOUND_INFO_ASSIGN,
        &[this.addr() + 0x18, other.addr() + 0x18],
    );
    this
}

// Typed from 00ae7990
/// The member-wise assignment of a `BSSoundMessage` (unnamed in the engine
/// map): the four words, the smart pointer (`NiPointer::operator=`), the
/// three vector floats and then the five 16-bit curve values, which lie over
/// the first 10 bytes of the vector. The floats go through the x87 stack
/// (a signalling NaN comes back quiet), but the 16-bit copies then overwrite
/// the first ten bytes with the source's own, so only the last two bytes of
/// the third float keep the quieted value. Returns `this`.
pub fn fn_00ae7990(
    e: &mut Engine,
    this: Ptr<BSSoundMessage>,
    other: Ptr<BSSoundMessage>,
) -> Ptr<BSSoundMessage> {
    for offset in [0, 4, 8, 0xc] {
        let word = e.mem.u32(other.addr() + offset);
        e.mem.set_u32(this.addr() + offset, word);
    }
    e.call(
        SMART_POINTER_ASSIGN,
        &[this.addr() + 0x10, other.addr() + 0x10],
    );
    for index in 0..3 {
        let value = x87_quiet(e.mem.f32(other.addr() + 0x14 + index * 4));
        e.mem.set_f32(this.addr() + 0x14 + index * 4, value);
    }
    for index in 0..5 {
        let value = e.mem.u16(other.addr() + 0x14 + index * 2);
        e.mem.set_u16(this.addr() + 0x14 + index * 2, value);
    }
    this
}

/// The suspend step of the audio thread: sets `m_bSuspended`, releases the
/// second semaphore (`ReleaseSemaphore` by one and its count up).
fn thread_signal_suspended(e: &mut Engine, this: Ptr<BSAudioManagerThread>) {
    e.set(this, BSAudioManagerThread::m_bSuspended, true);
    let semaphore = this.addr() + 0x3c;
    let handle = e.mem.u32(semaphore + 4);
    e.call(IMPORT_RELEASE_SEMAPHORE, &[handle, 1, 0]);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &[semaphore]);
}

// Typed from 00ae7a50
/// A step of the audio thread (unnamed in the engine map): marks it
/// suspended and releases the second semaphore (+0x3c), then waits for the
/// first (+0x30, infinite), counts it down and clears the suspended flag.
pub fn fn_00ae7a50(e: &mut Engine, this: Ptr<BSAudioManagerThread>) {
    thread_signal_suspended(e, this);
    let semaphore = this.addr() + 0x30;
    let handle = e.mem.u32(semaphore + 4);
    e.call(IMPORT_WAIT_FOR_SINGLE_OBJECT, &[handle, 0xffff_ffff]);
    e.call(IMPORT_INTERLOCKED_DECREMENT, &[semaphore]);
    e.set(this, BSAudioManagerThread::m_bSuspended, false);
}

// Typed from 00ae7ac0
/// A step of the audio thread (unnamed in the engine map): marks it
/// suspended, releases the second semaphore (+0x3c) and calls `00aa6590`
/// with two zeros on the thread.
pub fn fn_00ae7ac0(e: &mut Engine, this: Ptr<BSAudioManagerThread>) {
    thread_signal_suspended(e, this);
    e.call(THREAD_STOP_STEP, &[this.addr(), 0, 0]);
}

// Typed from 00ae7b10
/// `AudioLoadTask`'s scalar deleting destructor (Xbox PDB): the destructor
/// body (`00ae7020`), then, when bit 0 of `flags` is set, the task is freed.
/// Returns `this`.
pub fn audio_load_task_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<AudioLoadTask>,
    flags: u32,
) -> Ptr<AudioLoadTask> {
    typed_call!(FAMILY, 0x00ae_7020, fn_00ae7020(e, this));
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &[MEMORY_MANAGER, this.addr()]);
    }
    this
}

/// The constructor of the sound-id and state maps: `vtable` (the map's
/// base vtable), `buckets` buckets in a table of `buckets * 4` bytes
/// (`00aa1070`) cleared with `memset`, no items. Returns `this`.
fn map_constructor(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    vtable: u32,
    buckets: u32,
) -> Ptr<NiTPointerMap> {
    e.mem.set_u32(this.addr(), vtable);
    e.set(this, NiTPointerMap::m_uiHashSize, buckets);
    e.set(this, NiTPointerMap::m_uiCount, 0);
    let size = buckets << 2;
    let table = e.call(TABLE_ALLOCATE, &[size]).u32();
    e.set(this, NiTPointerMap::m_ppkHashTable, table);
    e.call(MEMSET, &[table, 0, size]);
    this
}

// Typed from 00ae7b40
/// The constructor of `SoundList`'s map base (unnamed in the engine map):
/// vtable `010a3370`, `buckets` empty buckets. Returns `this`.
pub fn fn_00ae7b40(e: &mut Engine, this: Ptr<NiTPointerMap>, buckets: u32) -> Ptr<NiTPointerMap> {
    map_constructor(e, this, 0x010a_3370, buckets)
}

// Typed from 00ae7bc0
/// The constructor of the state maps' base (unnamed in the engine map):
/// vtable `010a3390`, `buckets` empty buckets. Returns `this`.
pub fn fn_00ae7bc0(e: &mut Engine, this: Ptr<NiTPointerMap>, buckets: u32) -> Ptr<NiTPointerMap> {
    map_constructor(e, this, 0x010a_3390, buckets)
}

// Typed from 00ae7c40
/// The constructor of the moving-reference map's base (unnamed in the
/// engine map): vtable `010a33b0`, `buckets` empty buckets. Returns `this`.
pub fn fn_00ae7c40(e: &mut Engine, this: Ptr<NiTPointerMap>, buckets: u32) -> Ptr<NiTPointerMap> {
    map_constructor(e, this, 0x010a_33b0, buckets)
}

// Typed from 00ae7cc0
/// Sets the value for `key` in the moving-reference map (the
/// `NiTPointerMap<int, NiPointer<NiAVObject>>`, unnamed in the engine map).
/// `value` is a smart pointer passed by value: the function drops that
/// reference when it is done. The bucket of the key (map slot 4) is searched
/// with the key comparison (slot 8); a match takes the value
/// (`NiPointer::operator=`). Without a match a node is made (slot 0x14),
/// filled with the key and the value (slot 0xc, which takes a reference to
/// the value) and put at the head of the bucket, and the item count grows.
// Translation incomplete: 00ae7cc0 - C++ exception unwinding (SEH frame state) around the node is not translated.
pub fn fn_00ae7cc0(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, value: u32) {
    let index = e.vcall(this.addr(), MAP_SLOT_HASH, &[key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut node = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node + 4);
        if e.vcall(this.addr(), MAP_SLOT_KEY_EQUAL, &[key, node_key])
            .bool()
        {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), value);
                e.call(SMART_POINTER_ASSIGN, &[node + 8, slot.addr()]);
            });
            drop_reference(e, value);
            return;
        }
        node = e.mem.u32(node);
    }
    let node = e.vcall(this.addr(), MAP_SLOT_NEW_NODE, &[]).u32();
    add_reference(e, value);
    e.vcall(this.addr(), MAP_SLOT_INIT_NODE, &[node, key, value]);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    e.mem.set_u32(node, head);
    e.mem
        .set_u32(table.wrapping_add(index.wrapping_mul(4)), node);
    let count = e.get(this, NiTPointerMap::m_uiCount);
    e.set(this, NiTPointerMap::m_uiCount, count.wrapping_add(1));
    drop_reference(e, value);
}

// Typed from 00ae7e60
/// Looks `key` up in the moving-reference map (unnamed in the engine map):
/// the bucket of the key (map slot 4) is searched with the key comparison
/// (slot 8); on a match the smart pointer at `out` takes the item's value
/// (`NiPointer::operator=`). Returns whether the key was found.
pub fn fn_00ae7e60(e: &mut Engine, this: Ptr<NiTPointerMap>, key: u32, out: u32) -> bool {
    let index = e.vcall(this.addr(), MAP_SLOT_HASH, &[key]).u32();
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    let mut node = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    while node != 0 {
        let node_key = e.mem.u32(node + 4);
        if e.vcall(this.addr(), MAP_SLOT_KEY_EQUAL, &[key, node_key])
            .bool()
        {
            e.call(SMART_POINTER_ASSIGN, &[out, node + 8]);
            return true;
        }
        node = e.mem.u32(node);
    }
    false
}

// Typed from 00ae7ee0
/// The `GetNext` of the moving-reference map (unnamed in the engine map):
/// `iterator` holds the current item; its key goes to `key_out`, its value
/// into the smart pointer at `value_out`, and `*iterator` moves to the next
/// item of the bucket, else to the first item of the next non-empty bucket,
/// else 0.
pub fn fn_00ae7ee0(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    iterator: u32,
    key_out: u32,
    value_out: u32,
) {
    let item = e.mem.u32(iterator);
    let key = e.mem.u32(item + 4);
    e.mem.set_u32(key_out, key);
    e.call(SMART_POINTER_ASSIGN, &[value_out, item + 8]);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(iterator, next);
        return;
    }
    let mut bucket = e.vcall(this.addr(), MAP_SLOT_HASH, &[key]).u32();
    let size = e.get(this, NiTPointerMap::m_uiHashSize);
    let table = e.get(this, NiTPointerMap::m_ppkHashTable);
    loop {
        bucket = bucket.wrapping_add(1);
        if bucket >= size {
            e.mem.set_u32(iterator, 0);
            return;
        }
        let found = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if found != 0 {
            e.mem.set_u32(iterator, found);
            return;
        }
    }
}

// Typed from 00ae8150
/// Removes the first node of the pointer list `list` whose element equals
/// the word `value` points at (unnamed in the engine map): the node is
/// removed through `00ae8090` and its element returned; without a match the
/// word itself is returned.
pub fn fn_00ae8150(e: &mut Engine, list: u32, value: u32) -> u32 {
    let wanted = e.mem.u32(value);
    let mut node = e.mem.u32(list);
    let mut found = 0;
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        if wanted == e.mem.u32(current + 8) {
            found = current;
            break;
        }
    }
    if found != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), found);
            e.call(LIST_REMOVE_AT, &[list, slot.addr()]).u32()
        })
    } else {
        wanted
    }
}

// Typed from 00ae81e0
/// `BSSimpleList<AudioDebugString *>::Sort` (Xbox PDB): sorts the list
/// starting at the node `this` with `compare` (a cdecl comparison of two
/// elements). The elements of the first nodes (as many as there are nodes
/// with a non-null element) are copied into an array, shell-sorted
/// (`00ae8550`); the list after the head is freed (`00ae83e0`) and rebuilt:
/// the head keeps the first element, a new 8-byte node (`Allocate`) holds
/// each other one. (The compiler's fallback for a failed stack allocation,
/// a bubble sort through `00ae8470`, cannot happen here.)
// Translation incomplete: 00ae81e0 - the /GS stack cookie check (00ec408c) is not translated.
pub fn bs_simple_list_audio_debug_string_sort(
    e: &mut Engine,
    this: Ptr<BSSimpleList>,
    compare: u32,
) {
    let head = this.addr();
    let mut count = 0u32;
    let mut node = head;
    while node != 0 {
        if e.mem.u32(node) != 0 {
            count += 1;
        }
        node = e.mem.u32(node + 4);
    }
    e.with_stack(count * 4 + 4, |e, array| {
        let mut node = head;
        for index in 0..count {
            let element = e.mem.u32(node);
            e.mem.set_u32(array.addr() + index * 4, element);
            node = e.mem.u32(node + 4);
        }
        typed_call!(
            FAMILY,
            0x00ae_8550,
            fn_00ae8550(e, Ptr::new(head), array.addr(), compare, count)
        );
        typed_call!(FAMILY, 0x00ae_83e0, fn_00ae83e0(e, Ptr::new(head)));
        let mut current = head;
        let mut previous = 0;
        for index in 0..count {
            let element = e.mem.u32(array.addr() + index * 4);
            if index == 0 {
                e.mem.set_u32(current, element);
                e.mem.set_u32(current + 4, 0);
            } else {
                let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 8]).u32();
                if raw != 0 {
                    e.mem.set_u32(raw, element);
                    e.mem.set_u32(raw + 4, 0);
                }
                current = raw;
            }
            if previous != 0 {
                e.mem.set_u32(previous + 4, current);
            }
            previous = current;
        }
    });
}

// Typed from 00ae8370
/// Empties a pointer list (unnamed in the engine map): every node's element
/// is cleared and the node freed (`0045cee0` on the list's allocator at
/// +8); then count, head and tail are 0.
pub fn fn_00ae8370(e: &mut Engine, list: Ptr<NiTPointerList>) {
    let mut node = e.get(list, NiTPointerList::m_pkHead);
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        e.mem.set_u32(current + 8, 0);
        e.call(LIST_NODE_FREE, &[list.addr() + 8, current]);
    }
    e.set(list, NiTPointerList::m_uiCount, 0);
    e.set(list, NiTPointerList::m_pkHead, 0);
    e.set(list, NiTPointerList::m_pkTail, 0);
}

// Typed from 00ae83e0
/// Destroys the nodes that follow `this` in a singly linked chain (next
/// pointer at +4; unnamed in the engine map): each follower is detached and
/// deleted (its own followers first, then it is freed), and the first word
/// of `this` is cleared.
pub fn fn_00ae83e0(e: &mut Engine, this: Ptr<BSSimpleList>) {
    loop {
        let follower = e.get(this, BSSimpleList::m_pkNext);
        if follower == 0 {
            break;
        }
        let after = e.mem.u32(follower + 4);
        e.mem.set_u32(follower + 4, 0);
        typed_call!(FAMILY, 0x00ae_83e0, fn_00ae83e0(e, Ptr::new(follower)));
        e.call(DEALLOCATE, &[MEMORY_MANAGER, follower]);
        e.set(this, BSSimpleList::m_pkNext, after);
    }
    e.set(this, BSSimpleList::m_item, 0);
}

// Typed from 00ae8470
/// A bubble sort of the chain of nodes starting at `this` (item at +0, next
/// at +4; unnamed in the engine map) by `compare` (cdecl, previous element
/// then current): as many passes as there are nodes with a non-null item,
/// swapping the (non-null) items of neighbours that compare greater, and
/// stopping at a pass without a swap. The current and previous nodes are set once
/// (00ae847c, 00ae847f), not per pass: the first pass leaves the current node null, so only
/// that pass walks the chain and the list comes out one pass sorted.
pub fn fn_00ae8470(e: &mut Engine, this: Ptr<BSSimpleList>, compare: u32) {
    let head = this.addr();
    let mut passes = 0i32;
    let mut node = head;
    while node != 0 {
        if e.mem.u32(node) != 0 {
            passes += 1;
        }
        node = e.mem.u32(node + 4);
    }
    let mut swapped = true;
    let mut current = head;
    let mut previous = 0;
    while passes != 0 && swapped {
        swapped = false;
        while current != 0 {
            if previous != 0 {
                let current_item = e.mem.u32(current);
                let previous_item = e.mem.u32(previous);
                if e.call(compare, &[previous_item, current_item]).i32() > 0 {
                    if previous_item != 0 {
                        e.mem.set_u32(current, previous_item);
                    }
                    if current_item != 0 {
                        e.mem.set_u32(previous, current_item);
                    }
                    swapped = true;
                }
            }
            previous = current;
            current = e.mem.u32(current + 4);
        }
        passes -= 1;
    }
}

// Typed from 00ae8550
/// A shell sort of the `count` words at `array` by `compare` (a cdecl
/// comparison; the word being inserted first, a negative answer moves it
/// down), with the gaps 1, 4, 13, ... below a ninth of the range (unnamed
/// in the engine map). `this` is not used.
pub fn fn_00ae8550(e: &mut Engine, _this: Ptr<BSSimpleList>, array: u32, compare: u32, count: u32) {
    let high = (count as i32).wrapping_sub(1);
    let mut gap = 1i32;
    while gap <= high / 9 {
        gap = gap * 3 + 1;
    }
    while gap > 0 {
        let mut index = gap;
        while index <= high {
            let mut position = index;
            let inserted = e.mem.u32(array.wrapping_add(index as u32 * 4));
            while position >= gap {
                let other = e.mem.u32(array.wrapping_add((position - gap) as u32 * 4));
                if e.call(compare, &[inserted, other]).i32() >= 0 {
                    break;
                }
                e.mem
                    .set_u32(array.wrapping_add(position as u32 * 4), other);
                position -= gap;
            }
            e.mem
                .set_u32(array.wrapping_add(position as u32 * 4), inserted);
            index += 1;
        }
        gap /= 3;
    }
}

/// Copies the float at `from` to `to` the way `FLD` / `FSTP` do.
fn copy_float_x87(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

// Typed from 00ae8650
/// The constructor of a `BSSoundMessage` (unnamed in the engine map): the
/// smart pointer at +0x10 is set to null (the inlined smart-pointer
/// constructor's reference increment can never run, the pointer having just
/// been cleared), the four words at +0 to +0xc are cleared and the three
/// vector floats at +0x14 are set to 0.0. Returns `this`.
pub fn fn_00ae8650(e: &mut Engine, this: Ptr<BSSoundMessage>) -> Ptr<BSSoundMessage> {
    e.set(this, BSSoundMessage::spData, 0);
    e.set(this, BSSoundMessage::msg, 0);
    e.set(this, BSSoundMessage::iID, 0);
    e.set(this, BSSoundMessage::iData, 0);
    e.set(this, BSSoundMessage::pData, 0);
    e.set(this, BSSoundMessage::vector3_x, 0.0);
    e.set(this, BSSoundMessage::vector3_y, 0.0);
    e.set(this, BSSoundMessage::vector3_z, 0.0);
    this
}

// Typed from 00ae86d0
// Translation incomplete: 00ae86d0 - the exception-unwinding frame (FS:[0] handler, state 0 then -1) is not modelled; the ordinary behaviour is complete
/// `BSSoundMessage::~BSSoundMessage` (Xbox PDB): when the smart pointer at
/// +0x10 is not null its object is handed to `00c45830`; then the smart
/// pointer's destructor drops the reference and, at zero, calls the
/// object's virtual method at +4.
pub fn bs_sound_message_destructor(e: &mut Engine, this: Ptr<BSSoundMessage>) {
    let object = e.get(this, BSSoundMessage::spData);
    if object != 0 {
        e.call(RELEASE_MESSAGE_POINTER, &[object]);
    }
    let object = e.get(this, BSSoundMessage::spData);
    drop_reference(e, object);
}

// Typed from 00ae8770
/// `BSDebugSoundInfo::BSDebugSoundInfo` (Xbox PDB): both name buffers start
/// empty and their pointers (+0 and +0x108) point at them (+4 and +0x10c),
/// the radii, times and attenuations are 0, the location is the default
/// vector at `011f426c` (copied as words) and the state flags are 0.
/// Returns `this`.
pub fn bs_debug_sound_info_constructor(
    e: &mut Engine,
    this: Ptr<BSDebugSoundInfo>,
) -> Ptr<BSDebugSoundInfo> {
    let base = this.addr();
    e.mem.set_u8(base + 0x04, 0);
    e.mem.set_u8(base + 0x10c, 0);
    e.set(this, BSDebugSoundInfo::pName, base + 0x04);
    e.set(this, BSDebugSoundInfo::pFileName, base + 0x10c);
    e.set(this, BSDebugSoundInfo::fRadiusMin, 0.0);
    e.set(this, BSDebugSoundInfo::fRadiusMax, 0.0);
    for index in 0..3 {
        let word = e.mem.u32(DEFAULT_MESSAGE_VECTOR + index * 4);
        e.mem.set_u32(base + 0x218 + index * 4, word);
    }
    e.set(this, BSDebugSoundInfo::iStateFlags, 0);
    e.set(this, BSDebugSoundInfo::fBeginTime, 0.0);
    e.set(this, BSDebugSoundInfo::fEndTime, 0.0);
    e.set(this, BSDebugSoundInfo::iStaticAttenuation, 0);
    e.set(this, BSDebugSoundInfo::iSystemAttenuation, 0);
    e.set(this, BSDebugSoundInfo::iDistanceAttenuation, 0);
    this
}

// Typed from 00ae8830
/// `BSDebugSoundInfo::~BSDebugSoundInfo` (Xbox PDB): clears the two name
/// pointers, the radii, the state flags, the times and the three
/// attenuations (the location and the name buffers stay as they are).
pub fn bs_debug_sound_info_destructor(e: &mut Engine, this: Ptr<BSDebugSoundInfo>) {
    e.set(this, BSDebugSoundInfo::pName, 0);
    e.set(this, BSDebugSoundInfo::pFileName, 0);
    e.set(this, BSDebugSoundInfo::fRadiusMin, 0.0);
    e.set(this, BSDebugSoundInfo::fRadiusMax, 0.0);
    e.set(this, BSDebugSoundInfo::iStateFlags, 0);
    e.set(this, BSDebugSoundInfo::fBeginTime, 0.0);
    e.set(this, BSDebugSoundInfo::fEndTime, 0.0);
    e.set(this, BSDebugSoundInfo::iStaticAttenuation, 0);
    e.set(this, BSDebugSoundInfo::iSystemAttenuation, 0);
    e.set(this, BSDebugSoundInfo::iDistanceAttenuation, 0);
}

// Typed from 00ae88c0
/// `BSDebugSoundInfo::operator=` (Xbox PDB): the first byte of both of this
/// record's name buffers is cleared, then each of the two names is copied
/// with `strcpy` (to this record's own name pointers) when the other
/// record's pointer is not null. The radii and times are copied as floats
/// through the x87 stack, the location, state flags and attenuations as
/// words. Returns `this`.
pub fn bs_debug_sound_info_operator_assign(
    e: &mut Engine,
    this: Ptr<BSDebugSoundInfo>,
    other: Ptr<BSDebugSoundInfo>,
) -> Ptr<BSDebugSoundInfo> {
    let (to, from) = (this.addr(), other.addr());
    e.mem.set_u8(to + 0x04, 0);
    e.mem.set_u8(to + 0x10c, 0);
    let source = e.mem.u32(from);
    if source != 0 {
        let destination = e.mem.u32(to);
        e.call(STRCPY, &[destination, source]);
    }
    let source = e.mem.u32(from + 0x108);
    if source != 0 {
        let destination = e.mem.u32(to + 0x108);
        e.call(STRCPY, &[destination, source]);
    }
    copy_float_x87(e, from + 0x210, to + 0x210);
    copy_float_x87(e, from + 0x214, to + 0x214);
    for offset in [0x218, 0x21c, 0x220, 0x224] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    copy_float_x87(e, from + 0x228, to + 0x228);
    copy_float_x87(e, from + 0x22c, to + 0x22c);
    for offset in [0x230, 0x234, 0x238] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    this
}

// Typed from 00ae89f0
/// `BSSoundInfo::BSSoundInfo` (Xbox PDB): constructs the debug record at
/// +0x18, then clears the id, the frequency (0.0), the type, the duration
/// and the playing byte (the volume at +8 is not set). Returns `this`.
pub fn bs_sound_info_constructor(e: &mut Engine, this: Ptr<BSSoundInfo>) -> Ptr<BSSoundInfo> {
    e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &[this.addr() + 0x18]);
    e.set(this, BSSoundInfo::iID, 0);
    e.set(this, BSSoundInfo::fFrequency, 0.0);
    e.set(this, BSSoundInfo::uiSoundType, 0);
    e.set(this, BSSoundInfo::uiDuration, 0);
    e.set(this, BSSoundInfo::bIsPlaying, 0);
    this
}

// Typed from 00ae8a40
// Translation incomplete: 00ae8a40 - the exception-unwinding frame (FS:[0] handler, state -1 then 0 then -1) is not modelled; the ordinary behaviour is complete
/// `BSSoundInfo::BSSoundInfo` overload 2 (Xbox PDB), the copy constructor:
/// constructs the debug record at +0x18, copies the id, the two floats (x87
/// load and store), the type, the duration and the playing byte of `other`
/// and assigns its debug record. Returns `this`.
pub fn bs_sound_info_copy_constructor(
    e: &mut Engine,
    this: Ptr<BSSoundInfo>,
    other: Ptr<BSSoundInfo>,
) -> Ptr<BSSoundInfo> {
    e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &[this.addr() + 0x18]);
    let (to, from) = (this.addr(), other.addr());
    let id = e.mem.u32(from);
    e.mem.set_u32(to, id);
    copy_float_x87(e, from + 0x04, to + 0x04);
    copy_float_x87(e, from + 0x08, to + 0x08);
    for offset in [0x0c, 0x10] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    let playing = e.mem.u8(from + 0x14);
    e.mem.set_u8(to + 0x14, playing);
    e.call(DEBUG_SOUND_INFO_ASSIGN, &[to + 0x18, from + 0x18]);
    this
}

// Typed from 00ae8af0
/// `BSSoundInfo::~BSSoundInfo` (Xbox PDB): clears the id, the two floats
/// (0.0), the type, the duration and the playing byte, then runs the debug
/// record's destructor (+0x18).
pub fn bs_sound_info_destructor(e: &mut Engine, this: Ptr<BSSoundInfo>) {
    e.set(this, BSSoundInfo::iID, 0);
    e.set(this, BSSoundInfo::fFrequency, 0.0);
    e.set(this, BSSoundInfo::fVolume, 0.0);
    e.set(this, BSSoundInfo::uiSoundType, 0);
    e.set(this, BSSoundInfo::uiDuration, 0);
    e.set(this, BSSoundInfo::bIsPlaying, 0);
    e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &[this.addr() + 0x18]);
}

// Typed from 00ae8b40
/// A getter of a `BSSoundInfo`'s debug record (unnamed in the engine map):
/// copies the 0x23c bytes at +0x18 to `out` (`REP MOVSD`, 0x8f words) and
/// returns `out`.
pub fn fn_00ae8b40(e: &mut Engine, this: Ptr<BSSoundInfo>, out: u32) -> u32 {
    for index in 0..0x8f {
        let word = e.mem.u32(this.addr() + 0x18 + index * 4);
        e.mem.set_u32(out + index * 4, word);
    }
    out
}

// Typed from 00ae8b80
/// A method that returns the constant 2 in `AL` (unnamed in the engine map;
/// its only reference is the data word at `010a3744`, which lies in the
/// vtable of `AudioLoadTask`, `010a3718`, as slot 11; which method that slot
/// is, is not confirmed). `this` is not used.
pub fn fn_00ae8b80(_e: &mut Engine, _this: u32) -> u8 {
    2
}

// Typed from 00ae8b90
/// A step on a sound (unnamed in the engine map; `ProcessMessage` calls it
/// to apply a flag): sets bit 0x400 of the sound's state flags (+0x10) when
/// the byte `flag` is not zero, clears it otherwise, then calls the sound's
/// virtual method at +0x3c (`SetVolume`) with the current volume (+0x24,
/// passed through the x87 stack).
pub fn fn_00ae8b90(e: &mut Engine, sound: u32, flag: u8) {
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    let state = if flag != 0 {
        state | 0x400
    } else {
        state & 0xffff_fbff
    };
    e.mem.set_u32(sound + SOUND_STATE_FLAGS, state);
    let volume = x87_quiet_bits(e.mem.u32(sound + SOUND_CURRENT_VOLUME));
    e.vcall(sound, SOUND_SLOT_SET_VOLUME, &args![volume]);
}

// Typed from 00ae8bf0
/// Appends a pointer to a pointer list (the engine map names this
/// `BSAudioManager::GetFromCache`, but the body adds a node and stores the
/// pointer in it): a node from the list's allocator (`0043a010` on
/// `list + 8`), the word `element_slot` points at stored at node +8, the node
/// linked at the tail (`00a11db0`).
pub fn fn_00ae8bf0(e: &mut Engine, list: u32, element_slot: u32) {
    let node = e.call(LIST_NEW_NODE, &[list + 8]).u32();
    let element = e.mem.u32(element_slot);
    e.mem.set_u32(node + 8, element);
    e.call(LIST_ADD_NODE_TAIL, &[list, node]);
}

/// The destructor body shared by the pointer-map classes of the manager:
/// the vtable is set to `vtable`, the items are removed (`00ae91f0`) and the
/// bucket table (`this + 8`) freed (`00aa10f0`).
fn map_destroy(e: &mut Engine, this: u32, vtable: u32) {
    e.mem.set_u32(this, vtable);
    e.call(MAP_CLEAR, &[this]);
    let table = e.mem.u32(this + 8);
    e.call(FREE_TABLE, &[table]);
}

/// The destructor of a derived map class: the derived part (vtable
/// `vtable`, items removed) first, then the base's [`map_destroy`].
fn map_destroy_derived(e: &mut Engine, this: u32, vtable: u32, base_vtable: u32) {
    e.mem.set_u32(this, vtable);
    e.call(MAP_CLEAR, &[this]);
    map_destroy(e, this, base_vtable);
}

/// The deleting step of the scalar deleting destructors: the map is freed
/// when bit 0 of `flags` is set.
fn map_delete(e: &mut Engine, this: u32, flags: u32) {
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &[MEMORY_MANAGER, this]);
    }
}

// Typed from 00ae8c30
/// The destructor of the `BSGameSound *` map's base class (vtable
/// `010a3370`, `NiTMapBase<NiTPointerAllocator<unsigned int>, int,
/// BSGameSound *>` by RTTI; unnamed in the engine map).
pub fn fn_00ae8c30(e: &mut Engine, this: u32) {
    map_destroy(e, this, SOUND_MAP_BASE_VTABLE);
}

// Typed from 00ae8c60
// Translation incomplete: 00ae8c60 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// The destructor of the `BSGameSound *` map (`NiTPointerMap<int,
/// BSGameSound *>` by RTTI, vtable `010a3348`; unnamed in the engine map):
/// the derived part, then the base's.
pub fn fn_00ae8c60(e: &mut Engine, this: u32) {
    map_destroy_derived(e, this, SOUND_MAP_VTABLE, SOUND_MAP_BASE_VTABLE);
}

// Typed from 00ae8ce0
/// The destructor of the `BSSoundInfo *` map's base class (vtable
/// `010a3390`, `NiTMapBase<NiTPointerAllocator<unsigned int>, int,
/// BSSoundInfo *>` by RTTI; unnamed in the engine map).
pub fn fn_00ae8ce0(e: &mut Engine, this: u32) {
    map_destroy(e, this, STATE_MAP_BASE_VTABLE);
}

// Typed from 00ae8d10
// Translation incomplete: 00ae8d10 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// The destructor of the `BSSoundInfo *` map (`NiTPointerMap<int,
/// BSSoundInfo *>` by RTTI, vtable `010a3328`; unnamed in the engine map):
/// the derived part, then the base's.
pub fn fn_00ae8d10(e: &mut Engine, this: u32) {
    map_destroy_derived(e, this, STATE_MAP_VTABLE, STATE_MAP_BASE_VTABLE);
}

// Typed from 00ae8d90
/// The destructor of the moving-reference map's base class (vtable
/// `010a33b0`, `NiTMapBase<NiTPointerAllocator<unsigned int>, int,
/// NiPointer<NiAVObject>>` by RTTI; unnamed in the engine map).
pub fn fn_00ae8d90(e: &mut Engine, this: u32) {
    map_destroy(e, this, REFERENCE_MAP_BASE_VTABLE);
}

// Typed from 00ae8de0
// Translation incomplete: 00ae8de0 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, int,
/// NiPointer<NiAVObject>>::SetValue` (Xbox PDB name): stores `key` at
/// `node` +4 and assigns the smart pointer `value` (passed by value) to the
/// one at `node` +8 (`NiPointer::operator=`); the by-value argument is then
/// destroyed, dropping its reference. The code works on `node` and never
/// reads `this`.
pub fn ni_t_map_base_reference_set_value(
    e: &mut Engine,
    _this: u32,
    node: u32,
    key: u32,
    value: u32,
) {
    e.mem.set_u32(node + 4, key);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        e.call(SMART_POINTER_ASSIGN, &[node + 8, slot.addr()]);
        let remaining = e.mem.u32(slot.addr());
        drop_reference(e, remaining);
    });
}

// Typed from 00ae8e70
// Translation incomplete: 00ae8e70 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// The destructor of the moving-reference map (`NiTPointerMap<int,
/// NiPointer<NiAVObject>>` by RTTI, vtable `010a3308`; unnamed in the engine
/// map): the derived part, then the base's.
pub fn fn_00ae8e70(e: &mut Engine, this: u32) {
    map_destroy_derived(e, this, REFERENCE_MAP_VTABLE, REFERENCE_MAP_BASE_VTABLE);
}

// Typed from 00ae8ef0
/// `NiTPointerMap<int, NiPointer<NiAVObject>>::DeleteItem` (Xbox PDB name):
/// sets the smart pointer in `node` +8 to null (`0066b0d0`), then frees the
/// node on the allocator at `this + 0xc` (`0045cee0`).
pub fn ni_t_pointer_map_reference_delete_item(e: &mut Engine, this: u32, node: u32) {
    e.call(SMART_POINTER_SET, &[node + 8, 0]);
    e.call(LIST_NODE_FREE, &[this + 0xc, node]);
}

// Typed from 00ae8f20
/// The scalar deleting destructor of the `BSGameSound *` map's base class
/// (vtable `010a3370`): the destructor body, then the object is freed when
/// bit 0 of `flags` is set. Returns `this`.
pub fn fn_00ae8f20(e: &mut Engine, this: u32, flags: u32) -> u32 {
    map_destroy(e, this, SOUND_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}

// Typed from 00ae8f70
// Translation incomplete: 00ae8f70 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// The scalar deleting destructor of the `BSGameSound *` map (vtable
/// `010a3348`): the derived and base destruction, then the free. Returns
/// `this`.
pub fn fn_00ae8f70(e: &mut Engine, this: u32, flags: u32) -> u32 {
    map_destroy_derived(e, this, SOUND_MAP_VTABLE, SOUND_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}

// Typed from 00ae9010
/// The scalar deleting destructor of the `BSSoundInfo *` map's base class
/// (vtable `010a3390`). Returns `this`.
pub fn fn_00ae9010(e: &mut Engine, this: u32, flags: u32) -> u32 {
    map_destroy(e, this, STATE_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}

// Typed from 00ae9060
// Translation incomplete: 00ae9060 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// The scalar deleting destructor of the `BSSoundInfo *` map (vtable
/// `010a3328`). Returns `this`.
pub fn fn_00ae9060(e: &mut Engine, this: u32, flags: u32) -> u32 {
    map_destroy_derived(e, this, STATE_MAP_VTABLE, STATE_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}

// Typed from 00ae9100
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, int,
/// NiPointer<NiAVObject>>::_scalar_deleting_destructor_` (Xbox PDB name):
/// the destructor body (vtable `010a33b0`), then the free when bit 0 of
/// `flags` is set. Returns `this`.
pub fn ni_t_map_base_reference_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    map_destroy(e, this, REFERENCE_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}

// Typed from 00ae9150
// Translation incomplete: 00ae9150 - the exception-unwinding frame (FS:[0] handler) is not modelled; the ordinary behaviour is complete
/// `NiTPointerMap<int, NiPointer<NiAVObject>>::_scalar_deleting_destructor_`
/// (Xbox PDB name): the derived (vtable `010a3308`) and base destruction,
/// then the free when bit 0 of `flags` is set. Returns `this`.
pub fn ni_t_pointer_map_reference_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    map_destroy_derived(e, this, REFERENCE_MAP_VTABLE, REFERENCE_MAP_BASE_VTABLE);
    map_delete(e, this, flags);
    this
}
/// The sound `message` is about: the sound list entry (+0x54) for the
/// message's id, when there is one that is not null.
fn message_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) -> Option<u32> {
    let id = e.get(message, BSSoundMessage::iID);
    let (found, sound) = map_get(e, this.at(BSAudioManager::SoundList), id, 0);
    if found && sound != 0 {
        Some(sound)
    } else {
        None
    }
}

/// Whether the sound is ready for messages to act on it: state bits 0x800
/// and 0x100 are both set. Otherwise the messages wait in its own queue.
fn sound_is_ready(e: &Engine, sound: u32) -> bool {
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    state & 0x800 != 0 && state & 0x100 != 0
}

/// Copies `message` (a `FreeQueueMessages` message takes its place) to the
/// end of the sound's own queue (+0x18c), where it waits until the sound is
/// ready (`00adcd80`'s caller replays it).
fn queue_on_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    sound: u32,
    message: Ptr<BSSoundMessage>,
) {
    let copy = e.call(0x00ad_af80, &args![this]).ptr::<BSSoundMessage>();
    typed_call!(FAMILY, 0x00ae_7990, fn_00ae7990(e, copy, message));
    list_append_pointer(e, sound + SOUND_QUEUED_MESSAGES, copy.addr());
}

/// Queues the message again for later (the manager's list, kind and the
/// three words as they came; no smart pointer, default vector).
fn requeue_message(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    let kind = e.get(message, BSSoundMessage::msg);
    let id = e.get(message, BSSoundMessage::iID);
    let data = e.get(message, BSSoundMessage::iData);
    let pointer_data = e.get(message, BSSoundMessage::pData);
    queue_plain(e, this, kind, id, data, pointer_data);
}

/// Sets bits of the sound's state flags.
fn set_state_bits(e: &mut Engine, sound: u32, bits: u32) {
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    e.mem.set_u32(sound + SOUND_STATE_FLAGS, state | bits);
}

/// Clears bits of the sound's state flags.
fn clear_state_bits(e: &mut Engine, sound: u32, bits: u32) {
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    e.mem.set_u32(sound + SOUND_STATE_FLAGS, state & !bits);
}

/// `SetVoiceState(id, sound)` with the sound's own id.
fn set_voice_state_of(e: &mut Engine, this: Ptr<BSAudioManager>, sound: u32) {
    let id = e.mem.u32(sound + SOUND_ID);
    e.call(0x00ad_a5d0, &args![this, id, sound]);
}

/// `SetVolume` (sound slot 0x3c) with the sound's current volume
/// (`fCurrentVolume`, +0x24).
fn apply_current_volume(e: &mut Engine, sound: u32) {
    let volume = x87_quiet(e.mem.f32(sound + SOUND_CURRENT_VOLUME));
    e.vcall(sound, SOUND_SLOT_SET_VOLUME, &args![volume]);
}

/// Message 0x25 (`MADD_SOUND_TO_LIST`): `message.pData` is a new sound. With
/// no load queue (`01202d98`) the message is queued again. Otherwise the
/// sound's hashes are calculated; unless its type has bit 0x10000, a
/// cached sound with its hashes is taken (`00add1e0`). Without one, the sound
/// gets an `AudioLoadTask` (state bit 0x1000, the load queue's slot 0x48)
/// and goes into the sound list. With one, the cached sound takes over: it
/// gets the new sound's type flags, the new sound is deleted when the hashes
/// are the same (or queued for precaching, `00add960`, when only the
/// directory hash is), and the cached sound, with the message's id, goes into
/// the sound list and gets its voice state.
fn message_add_sound_to_list(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let id = e.get(message, BSSoundMessage::iID);
    let sound = e.get(message, BSSoundMessage::pData);
    if e.mem.u32(LOAD_QUEUE_GLOBAL) == 0 {
        requeue_message(e, this, message);
        return;
    }
    if sound == 0 {
        return;
    }
    let no_hash = !e.call(SOUND_CALCULATE_HASHES, &[sound, 0]).bool();
    let mut cached = 0;
    let type_flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
    if type_flags & 0x10000 == 0 {
        let directory_hash = e.mem.u32(sound + SOUND_DIRECTORY_HASH);
        let hash = e.mem.u32(sound + SOUND_HASH);
        cached = e
            .call(0x00ad_d1e0, &args![this, hash, directory_hash, type_flags])
            .u32();
    }
    if cached == 0 {
        if e.mem.u8(sound + SOUND_FILENAME) == 0 {
            e.call(DEBUG_PRINT, &[ADD_SOUND_MESSAGE, sound + SOUND_FILENAME]);
        }
        let raw = e.call(ALLOCATE, &[MEMORY_MANAGER, 0x38]).u32();
        let task = if raw != 0 {
            e.call(LOAD_TASK_CONSTRUCTOR, &[raw, sound]).u32()
        } else {
            0
        };
        set_state_bits(e, sound, 0x1000);
        let queue = e.global::<u32>(LOAD_QUEUE_GLOBAL);
        e.vcall(queue, LOAD_QUEUE_SLOT_ADD, &[task]);
        e.call(MAP_SET_VALUE, &[this.addr() + 0x54, id, sound]);
        return;
    }
    let type_flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
    e.mem.set_u32(cached + SOUND_TYPE_FLAGS, type_flags);
    if !no_hash && e.mem.u32(sound + SOUND_HASH) == e.mem.u32(cached + SOUND_HASH) {
        e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
    } else {
        let directory = e.mem.u32(sound + SOUND_DIRECTORY_HASH);
        if directory == e.mem.u32(cached + SOUND_DIRECTORY_HASH)
            && e.mem.u32(cached + SOUND_DIRECTORY_HASH) != 0
        {
            e.call(0x00ad_d960, &args![this, sound]);
        }
    }
    e.mem.set_u32(cached + SOUND_ID, id);
    e.call(MAP_SET_VALUE, &[this.addr() + 0x54, id, cached]);
    e.call(0x00ad_a5d0, &args![this, id, cached]);
}

/// Message 0x26 (`MDELETE_SOUND`): the sound gets state bit 0x10 and loses
/// 0x200.
fn message_delete_sound(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        set_state_bits(e, sound, 0x10);
        clear_state_bits(e, sound, 0x200);
    }
}

/// Message 0x3a (`MSET_COMPLETION_CALLBACK`): the sound's completion
/// callback is `pData` and its context `iData`.
fn message_set_completion_callback(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let context = e.get(message, BSSoundMessage::iData);
        let callback = e.get(message, BSSoundMessage::pData);
        e.mem.set_u32(sound + SOUND_COMPLETION_CALLBACK, callback);
        e.mem.set_u32(sound + SOUND_COMPLETION_CONTEXT, context);
    }
}

/// Message 0x3b (`MSET_PLAY_CALLBACK`): the sound's played callback
/// (+0x168) is `pData` and its context (+0x170) `iData`.
fn message_set_play_callback(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let context = e.get(message, BSSoundMessage::iData);
        let callback = e.get(message, BSSoundMessage::pData);
        e.mem.set_u32(sound + SOUND_PLAYED_CALLBACK, callback);
        e.mem.set_u32(sound + SOUND_PLAY_CONTEXT, context);
    }
}

/// Message 0x27 (`MREGISTER_MOVING_SOUND`): the object in the message's
/// smart pointer becomes the one the sound follows. An entry already in the
/// moving-reference map for the id is removed (its object released when the
/// map held the only reference); the id is set to the object (`00ae7cc0`),
/// and the message lets go of the object.
fn message_register_moving_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let id = e.get(message, BSSoundMessage::iID);
    let moving = this.at(BSAudioManager::MovingRefrList);
    let slots = e.mem.alloc(8);
    let object_slot = slots;
    let old_slot = slots + 4;
    e.call(SMART_POINTER_ASSIGN, &[object_slot, message.addr() + 0x10]);
    if typed_call!(FAMILY, 0x00ae_7e60, fn_00ae7e60(e, moving, id, old_slot)) {
        e.call(MAP_REMOVE, &[moving.addr(), id]);
        let old = e.mem.u32(old_slot);
        if old != 0 && e.mem.u32(old + 4) == 1 {
            e.call(RELEASE_MESSAGE_POINTER, &[old]);
        }
        e.call(SMART_POINTER_SET, &[old_slot, 0]);
    }
    let object = e.mem.u32(object_slot);
    add_reference(e, object);
    typed_call!(FAMILY, 0x00ae_7cc0, fn_00ae7cc0(e, moving, id, object));
    e.with_stack(4, |e, empty| {
        e.call(SMART_POINTER_ASSIGN, &[message.addr() + 0x10, empty.addr()]);
        e.call(SMART_POINTER_DESTRUCTOR, &[empty.addr()]);
    });
    let old = e.mem.u32(old_slot);
    drop_reference(e, old);
    let object = e.mem.u32(object_slot);
    drop_reference(e, object);
    e.mem.free(slots);
}

/// Message 0x40 (`MSET_AT_LISTENER`): the sound's type bit 0x40000 is set
/// when `iData` is not 0, else cleared.
fn message_set_at_listener(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if e.get(message, BSSoundMessage::iData) != 0 {
            e.mem.set_u32(sound + SOUND_TYPE_FLAGS, flags | 0x4_0000);
        } else {
            e.mem.set_u32(sound + SOUND_TYPE_FLAGS, flags & !0x4_0000);
        }
    }
}

/// Message 0x3f (`MSEEK`): a ready sound seeks to `iData` (slot 0x6c); any
/// other keeps the message in its own queue.
fn message_seek(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            let position = e.get(message, BSSoundMessage::iData);
            e.vcall(sound, SOUND_SLOT_SEEK, &[position]);
        } else {
            queue_on_sound(e, this, sound, message);
        }
    }
}

/// Keep the low bytes of the x87 integer store, including the indefinite result.
fn truncated_dword(value: f64) -> u32 {
    let b = engine_core::x87::fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn truncated_word(value: f64) -> u16 {
    let b = engine_core::x87::fistp_chop(value).to_le_bytes();
    u16::from_le_bytes([b[0], b[1]])
}
fn low_word(value: u32) -> u16 {
    let b = value.to_le_bytes();
    u16::from_le_bytes([b[0], b[1]])
}

/// `BSRandom::UnsignedInt(0xffffffff)` on the global random generator
/// (`011c4180`), which is constructed the first time (the guard bit in
/// `011c4b4c`).
fn bs_random_unsigned_int(e: &mut Engine) -> u32 {
    let guard = e.mem.u32(BSRANDOM_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(BSRANDOM_GUARD, guard | 1);
        e.call(BSRANDOM_CONSTRUCTOR, &[BSRANDOM_OBJECT]);
    }
    e.call(BSRANDOM_UNSIGNED_INT, &[BSRANDOM_OBJECT, 0xffff_ffff])
        .u32()
}

/// The frequency variance step of a starting sound: a sound of type bit
/// 0x40 gets its frequency (slot 0x68) moved by a random amount of up to
/// its `iFreqVariance` percent either way (`BSRandom`), through
/// `SetFrequency` (slot 0x64).
fn vary_frequency(e: &mut Engine, sound: u32) {
    let frequency = e.vcall(sound, SOUND_SLOT_GET_FREQUENCY, &[]).f32();
    let variance = crate::native::to_float(
        e.mem.u8(sound + SOUND_FREQUENCY_VARIANCE) as f64 / e.mem.f64(PERCENT_SCALE),
    );
    let random = bs_random_unsigned_int(e);
    let range = crate::native::to_float(variance as f64 * e.mem.f64(TWO_DOUBLE));
    let offset =
        crate::native::to_float(range as f64 * random as f64 / e.mem.f64(TWO_POWER_32_DOUBLE));
    let varied = crate::native::to_float((offset as f64 - variance as f64) + frequency as f64);
    e.vcall(sound, SOUND_SLOT_SET_FREQUENCY, &args![varied]);
}

/// The part of starting a sound shared by `MPLAY` and `MPLAY_AFTER` once
/// the sound is ready: marks it out of range (state bit 0x10000) when the
/// range test (`00ae9b50`) fails; sets full volume (system attenuation
/// 10000) for a muted type (not type bit 0x800); sets the fader
/// attenuation from `fDialogueFadeDecibels` while the dialogue fade is on
/// and the type is none of bits 0x20, 0x4, 0x800 or 0x100000; varies the
/// frequency (type bit 0x40); runs `00ae8b90` with the listener-underwater
/// flag (modifier bit 1 or type bit 0x1000); sets the volume; plays
/// (`MPLAY_AFTER` only when the sound is not paused); then pauses it, stops
/// it (and gives it state bit 0x10) or runs `00ae8b90(1)` as the pause table
/// (`00ae6d30`) and the type bits 0x400000, 0x2000, 0x1000, 0x10, 0x4000000
/// and 0x2000000 say. Finally state bit 0x2000 is set and the voice state
/// updated.
fn start_ready_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    sound: u32,
    only_if_not_paused: bool,
) {
    let hour = x87_quiet(e.get(this, BSAudioManager::fCurrentGamehour));
    if !e.call(SOUND_RANGE_TEST, &args![sound, 0u32, hour]).bool() {
        set_state_bits(e, sound, 0x10000);
    }
    let kind = |e: &Engine| e.mem.u32(sound + SOUND_TYPE_FLAGS);
    if kind(e) & e.get(this, BSAudioManager::iMuteMask) != 0 && kind(e) & 0x800 == 0 {
        e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, 10000);
        apply_current_volume(e, sound);
    }
    if e.get(this, BSAudioManager::bDialogueFade)
        && kind(e) & 0x20 == 0
        && kind(e) & 4 == 0
        && kind(e) & 0x800 == 0
        && kind(e) & 0x10_0000 == 0
    {
        let decibels = e.global::<f32>(DIALOGUE_FADE_DECIBELS);
        let scaled = truncated_word(decibels as f64 * e.mem.f64(PERCENT_SCALE));
        e.mem.set_u16(sound + SOUND_FADER_ATTENUATION, scaled);
        apply_current_volume(e, sound);
    }
    if kind(e) & 0x40 != 0 {
        vary_frequency(e, sound);
    }
    if e.mem.u32(sound + SOUND_MODIFIER_FLAGS) & 1 != 0 || kind(e) & 0x1000 != 0 {
        let underwater = e.get(this, BSAudioManager::bListenerUnderwater) as u32;
        e.call(SOUND_ENVIRONMENT_STEP, &[sound, underwater]);
    }
    apply_current_volume(e, sound);
    if only_if_not_paused {
        if !e.vcall(sound, SOUND_SLOT_IS_PAUSED, &[]).bool() {
            e.vcall(sound, SOUND_SLOT_PLAY, &[0]);
        }
    } else {
        e.vcall(sound, SOUND_SLOT_PLAY, &[0]);
    }
    let paused_by_table = typed_call!(FAMILY, 0x00ae_6d30, fn_00ae6d30(e, this, kind(e)));
    if paused_by_table && kind(e) & 0x40_0000 == 0 && kind(e) & 0x2000 == 0 && kind(e) & 0x1000 == 0
    {
        e.vcall(sound, SOUND_SLOT_PAUSE, &[]);
    } else if paused_by_table && kind(e) & 0x40_0000 != 0 {
        e.call(SOUND_ENVIRONMENT_STEP, &[sound, 1]);
    } else if paused_by_table {
        let attenuated =
            kind(e) & 0x10 != 0 || kind(e) & 0x400_0000 != 0 || kind(e) & 0x200_0000 != 0;
        if !attenuated && (kind(e) & 0x2000 != 0 || kind(e) & 0x1000 != 0) {
            e.vcall(sound, SOUND_SLOT_STOP, &[]);
            set_state_bits(e, sound, 0x10);
        }
    }
    set_state_bits(e, sound, 0x2000);
    set_voice_state_of(e, this, sound);
}

/// Message 1 (`MPLAY`): a sound that is not ready is queued again through
/// the manager when it does not have state bit 1, else kept in its own
/// queue; a ready one starts (`start_ready_sound`).
fn message_play(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if !sound_is_ready(e, sound) {
            if e.mem.u32(sound + SOUND_STATE_FLAGS) & 1 == 0 {
                requeue_message(e, this, message);
            } else {
                queue_on_sound(e, this, sound, message);
            }
            return;
        }
        start_ready_sound(e, this, sound, false);
    }
}

/// Message 2 (`MPLAYLOOPING`): a ready sound plays with its argument 1 and
/// gets its voice state; any other keeps the message in its own queue.
fn message_play_looping(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            e.vcall(sound, SOUND_SLOT_PLAY, &[1]);
            set_voice_state_of(e, this, sound);
        } else {
            queue_on_sound(e, this, sound, message);
        }
    }
}

/// Message 3 (`MPAUSE`): a ready sound is paused (slot 0x34) and gets its
/// voice state; any other keeps the message in its own queue.
fn message_pause(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            e.vcall(sound, SOUND_SLOT_PAUSE, &[]);
            set_voice_state_of(e, this, sound);
        } else {
            queue_on_sound(e, this, sound, message);
        }
    }
}

/// Message 4 (`MSTOP`): a ready sound is stopped (slot 0x38) and gets its
/// voice state; any other keeps the message in its own queue.
fn message_stop(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            e.vcall(sound, SOUND_SLOT_STOP, &[]);
            set_voice_state_of(e, this, sound);
        } else {
            queue_on_sound(e, this, sound, message);
        }
    }
}

/// Message 5 (`MPLAY_AFTER`): before the time in `iData` the message is
/// queued again as it is. Then a sound that is not ready is queued as an
/// `MPLAY` message (kind 1, same words); a ready one starts like `MPLAY`,
/// but plays only if it is not paused.
fn message_play_after(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    if e.get(message, BSSoundMessage::iData) > now {
        requeue_message(e, this, message);
        return;
    }
    if let Some(sound) = message_sound(e, this, message) {
        if !sound_is_ready(e, sound) {
            let id = e.get(message, BSSoundMessage::iID);
            let data = e.get(message, BSSoundMessage::iData);
            let pointer_data = e.get(message, BSSoundMessage::pData);
            queue_plain(e, this, 1, id, data, pointer_data);
            return;
        }
        start_ready_sound(e, this, sound, true);
    }
}

/// The message to send when a fade is over: `message.vector_x`, read as an
/// integer (x87 truncation, low 32 bits), is the kind; a positive one is
/// queued for the sound with no data and the default vector.
fn send_fade_followup(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    sound: u32,
) {
    let value = e.get(message, BSSoundMessage::vector3_x);
    let kind = i32::from_ne_bytes(truncated_dword(f64::from(value)).to_ne_bytes());
    if kind > 0 {
        let id = e.mem.u32(sound + SOUND_ID);
        queue_plain(e, this, u32::from_ne_bytes(kind.to_ne_bytes()), id, 0, 0);
    }
}

/// Queues the fade message `kind` again for the sound with the message's
/// times (`iData`, `pData`) and its vector.
fn requeue_fade(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    kind: u32,
    sound: u32,
) {
    let id = e.mem.u32(sound + SOUND_ID);
    let start = e.get(message, BSSoundMessage::iData);
    let end = e.get(message, BSSoundMessage::pData);
    let x = e.get(message, BSSoundMessage::vector3_x);
    let y = e.get(message, BSSoundMessage::vector3_y);
    let z = e.get(message, BSSoundMessage::vector3_z);
    e.call(0x00ad_b1a0, &args![this, kind, id, start, end, 0, x, y, z]);
}

/// Message 9 (`MFADE_OUT`): `iData` is the start time (0 means now, and
/// `pData`, a duration then, becomes the end time) and `pData` the end time.
/// A ready sound at or past the end gets full system attenuation (10000)
/// and loses state bit 0x200, and the message in `vector_x` is sent
/// (`send_fade_followup`); one before it gets state bit 0x200 and a system
/// attenuation of `(1 - remaining / duration) * 3500`, and the message is
/// queued again. The volume is applied and the voice state set. A sound that
/// is not ready only takes the end-of-fade steps (full attenuation, no
/// 0x200, follow-up message) at the end time, else the message is queued
/// again.
fn message_fade_out(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    if sound_is_ready(e, sound) {
        if e.get(message, BSSoundMessage::iData) == 0 {
            e.set(message, BSSoundMessage::iData, now);
            let duration = e.get(message, BSSoundMessage::pData);
            e.set(message, BSSoundMessage::pData, duration.wrapping_add(now));
        }
        let start = e.get(message, BSSoundMessage::iData);
        let end = e.get(message, BSSoundMessage::pData);
        if now >= end {
            e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, 10000);
            apply_current_volume(e, sound);
            clear_state_bits(e, sound, 0x200);
            send_fade_followup(e, this, message, sound);
        } else {
            set_state_bits(e, sound, 0x200);
            let elapsed = end.wrapping_sub(start) as f64;
            let remaining = end.wrapping_sub(now) as f64;
            let scaled = (1.0 - remaining / elapsed) * e.mem.f64(FADE_ATTENUATION_SCALE);
            e.mem
                .set_u16(sound + SOUND_SYSTEM_ATTENUATION, truncated_word(scaled));
            apply_current_volume(e, sound);
            requeue_fade(e, this, message, 9, sound);
        }
        apply_current_volume(e, sound);
        set_voice_state_of(e, this, sound);
    } else if now >= e.get(message, BSSoundMessage::pData) {
        e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, 10000);
        apply_current_volume(e, sound);
        clear_state_bits(e, sound, 0x200);
        send_fade_followup(e, this, message, sound);
    } else {
        requeue_fade(e, this, message, 9, sound);
    }
}

/// Calls `body(key, sound)` for every entry of the sound list (+0x54), the
/// way the game walks the map: the first item of the first non-empty bucket,
/// then `GetNext` moving on before the body runs.
fn for_each_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    mut body: impl FnMut(&mut Engine, u32, u32),
) {
    let sounds = this.at(BSAudioManager::SoundList);
    let mut position = map_first_item(e, sounds);
    while position != 0 {
        let (key, sound) = map_next(e, sounds, &mut position);
        body(e, key, sound);
    }
}

/// Queues the fade message `kind` for the sound with the message's own id
/// (`iID`), its times and its vector (the "not ready" and "keep fading"
/// cases of `MFADE_FROM` and `MFADE_TO`).
fn requeue_fade_by_message_id(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    kind: u32,
    id: u32,
) {
    let start = e.get(message, BSSoundMessage::iData);
    let end = e.get(message, BSSoundMessage::pData);
    let x = e.get(message, BSSoundMessage::vector3_x);
    let y = e.get(message, BSSoundMessage::vector3_y);
    let z = e.get(message, BSSoundMessage::vector3_z);
    e.call(0x00ad_b1a0, &args![this, kind, id, start, end, 0, x, y, z]);
}

/// The low 32 bits of `message.vector_x` times 100, truncated (the target
/// level `MFADE_TO` and `MFADE_FROM` carry in the vector's first float).
fn fade_target_level(e: &Engine, message: Ptr<BSSoundMessage>) -> u32 {
    let value = e.get(message, BSSoundMessage::vector3_x);
    truncated_dword(value as f64 * e.mem.f64(PERCENT_SCALE))
}

/// Message 10 (`MFADE_TO`): the sound's fader attenuation (+0x20) moves
/// from 0 to the target level (`vector_x * 100`) between `iData` and `pData`.
/// A ready sound at or past the end gets the target, one before it
/// `target * (1 - remaining / duration)` and the message queued again; the
/// volume is applied and the voice state set. A sound that is not ready
/// (and not marked 0x10) has the message queued again.
fn message_fade_to(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let id = e.mem.u32(sound + SOUND_ID);
    if sound_is_ready(e, sound) {
        let target = fade_target_level(e, message);
        let start = e.get(message, BSSoundMessage::iData);
        let end = e.get(message, BSSoundMessage::pData);
        if now >= end {
            e.mem
                .set_u16(sound + SOUND_FADER_ATTENUATION, low_word(target));
            apply_current_volume(e, sound);
        } else {
            let elapsed = end.wrapping_sub(start) as f64;
            let remaining = end.wrapping_sub(now) as f64;
            let level = target as f64 * (1.0 - remaining / elapsed);
            e.mem
                .set_u16(sound + SOUND_FADER_ATTENUATION, truncated_word(level));
            apply_current_volume(e, sound);
            requeue_fade_by_message_id(e, this, message, 10, id);
        }
        apply_current_volume(e, sound);
        set_voice_state_of(e, this, sound);
    } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
        requeue_fade_by_message_id(e, this, message, 10, id);
    }
}

/// Message 12 (`MFADE_FROM`): the fader attenuation moves from the target
/// level (`vector_x * 100`) to 0: a ready sound at or past the end gets 0,
/// one before it `target * (remaining / duration)` and the message queued
/// again; then the voice state is set. A sound that is not ready (and not
/// marked 0x10) has the message queued again.
fn message_fade_from(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let id = e.get(message, BSSoundMessage::iID);
    if sound_is_ready(e, sound) {
        let target = fade_target_level(e, message);
        let start = e.get(message, BSSoundMessage::iData);
        let end = e.get(message, BSSoundMessage::pData);
        if now >= end {
            e.mem.set_u16(sound + SOUND_FADER_ATTENUATION, 0);
            apply_current_volume(e, sound);
        } else {
            let elapsed = end.wrapping_sub(start) as f64;
            let remaining = end.wrapping_sub(now) as f64;
            let level = target as f64 * (remaining / elapsed);
            e.mem
                .set_u16(sound + SOUND_FADER_ATTENUATION, truncated_word(level));
            apply_current_volume(e, sound);
            requeue_fade_by_message_id(e, this, message, 12, id);
        }
        set_voice_state_of(e, this, sound);
    } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
        requeue_fade_by_message_id(e, this, message, 12, id);
    }
}

/// Message 11 (`MFADE_IN`): the system attenuation falls from full to 0.
/// `iData` is the start time (0 means now, and `pData`, a duration then,
/// becomes the end time). A ready sound at or past the end gets 0 and loses
/// state bit 0x200; one before it gets bit 0x200 and
/// `remaining / duration * 3500` and the message queued again (default
/// vector); then the volume is applied and the voice state set. A sound that
/// is not ready: with state bit 0x800 and at or past the end, system
/// attenuation 0, no 0x200 and message 8 (`MUNMUTE`) queued; else the
/// message is queued again.
fn message_fade_in(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let id = e.get(message, BSSoundMessage::iID);
    if sound_is_ready(e, sound) {
        if e.get(message, BSSoundMessage::iData) == 0 {
            e.set(message, BSSoundMessage::iData, now);
            let duration = e.get(message, BSSoundMessage::pData);
            e.set(message, BSSoundMessage::pData, duration.wrapping_add(now));
        }
        let start = e.get(message, BSSoundMessage::iData);
        let end = e.get(message, BSSoundMessage::pData);
        if now >= end {
            e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, 0);
            apply_current_volume(e, sound);
            clear_state_bits(e, sound, 0x200);
        } else {
            set_state_bits(e, sound, 0x200);
            let elapsed = end.wrapping_sub(start) as f64;
            let remaining = end.wrapping_sub(now) as f64;
            let level = remaining / elapsed * e.mem.f64(FADE_ATTENUATION_SCALE);
            e.mem
                .set_u16(sound + SOUND_SYSTEM_ATTENUATION, truncated_word(level));
            apply_current_volume(e, sound);
            let start = e.get(message, BSSoundMessage::iData);
            let end = e.get(message, BSSoundMessage::pData);
            queue_plain(e, this, 11, id, start, end);
        }
        apply_current_volume(e, sound);
        set_voice_state_of(e, this, sound);
    } else {
        let start = e.get(message, BSSoundMessage::iData);
        let end = e.get(message, BSSoundMessage::pData);
        let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        if state & 0x800 != 0 && now >= end {
            e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, 0);
            apply_current_volume(e, sound);
            clear_state_bits(e, sound, 0x200);
            queue_plain(e, this, 8, id, start, end);
        } else {
            queue_plain(e, this, 11, id, start, end);
        }
    }
}

/// Message 13 (`MDIALOGUE_FADE`): `iID` switches the dialogue fade
/// (`bDialogueFade`). The fade time is `fDialogueFadeSecondsOut` (switching
/// on) or `...SecondsIn` (off) in milliseconds. Every sound whose type has
/// none of the bits 0x20, 0x4, 0x800 and 0x100000 gets a fade message of
/// that length: `MFADE_TO` (switching on) or `MFADE_FROM`, whose vector's
/// first float is `fDialogueFadeDecibels`.
fn message_dialogue_fade(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let on = e.get(message, BSSoundMessage::iID) != 0;
    e.set(this, BSAudioManager::bDialogueFade, on);
    let seconds = if on {
        e.global::<f32>(DIALOGUE_FADE_SECONDS_OUT)
    } else {
        e.global::<f32>(DIALOGUE_FADE_SECONDS_IN)
    };
    let milliseconds = truncated_dword(seconds as f64 * e.mem.f64(MILLISECOND_SCALE));
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if kind & 0x20 == 0 && kind & 4 == 0 && kind & 0x800 == 0 && kind & 0x10_0000 == 0 {
            let decibels = e.global::<f32>(DIALOGUE_FADE_DECIBELS);
            let id = e.mem.u32(sound + SOUND_ID);
            let message_kind = if e.get(this, BSAudioManager::bDialogueFade) {
                10
            } else {
                12
            };
            e.call(
                0x00ad_b1a0,
                &args![
                    this,
                    message_kind,
                    id,
                    now,
                    now.wrapping_add(milliseconds),
                    0,
                    decibels,
                    0.0f32,
                    0.0f32
                ],
            );
        }
    });
}

/// Message 14 (`MVOLUME_LEVELS_CHANGED`): every sound applies its current
/// volume again.
fn message_volume_levels_changed(e: &mut Engine, this: Ptr<BSAudioManager>) {
    for_each_sound(e, this, |e, _key, sound| {
        if sound != 0 {
            apply_current_volume(e, sound);
        }
    });
}

/// Message 16 (`MSET_VOLUME`): a ready sound takes `iData / 1000` as its
/// volume (slot 0x3c) and gets its voice state; a sound that is not ready
/// (and not marked 0x10) has the message queued again.
fn message_set_volume(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            let milli = e.get(message, BSSoundMessage::iData) as i32;
            let volume = crate::native::to_float(milli as f64 / e.mem.f64(MILLISECOND_SCALE));
            e.vcall(sound, SOUND_SLOT_SET_VOLUME, &args![volume]);
            set_voice_state_of(e, this, sound);
        } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
            let id = e.get(message, BSSoundMessage::iID);
            let data = e.get(message, BSSoundMessage::iData);
            queue_plain(e, this, 0x10, id, data, 0);
        }
    }
}

/// Message 19 (`MSET_FREQUENCY`): the sound's frequency (slot 0x64) becomes
/// `iData / 1000`.
fn message_set_frequency(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        let milli = e.get(message, BSSoundMessage::iData) as i32;
        let frequency = crate::native::to_float(milli as f64 / e.mem.f64(MILLISECOND_SCALE));
        e.vcall(sound, SOUND_SLOT_SET_FREQUENCY, &args![frequency]);
    }
}

/// Message 66 (`MSET_MOD_FREQUENCY`): the sound's modified sample rate
/// (+0x15a) becomes its sample rate (+0x34) times `iData / 1000`.
fn message_set_mod_frequency(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let samples_per_second = e.mem.u16(sound + SOUND_SAMPLES_PER_SECOND) as f64;
        let milli = e.get(message, BSSoundMessage::iData) as i32;
        let ratio = crate::native::to_float(milli as f64 / e.mem.f64(MILLISECOND_SCALE));
        let modified = truncated_word(samples_per_second * ratio as f64);
        e.mem
            .set_u16(sound + SOUND_MOD_SAMPLES_PER_SECOND, modified);
    }
}

/// Message 20 (`MSET_FREQUENCY_VARIANCE`): the sound gets type bit 0x40 and
/// the variance byte (+0x158) from `iData`.
fn message_set_frequency_variance(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        e.mem.set_u32(sound + SOUND_TYPE_FLAGS, kind | 0x40);
        let variance = e.get(message, BSSoundMessage::iData).to_le_bytes()[0];
        e.mem.set_u8(sound + SOUND_FREQUENCY_VARIANCE, variance);
    }
}

/// Appends `message` to the sound's queue the way the inlined list code of
/// `MMUTE` and `MUNMUTE` does (a node from the list's allocator, the
/// element, `AddNodeTail`) instead of through `00ae8bf0`.
fn queue_on_sound_inline(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    sound: u32,
    message: Ptr<BSSoundMessage>,
) {
    let copy = e.call(0x00ad_af80, &args![this]).ptr::<BSSoundMessage>();
    typed_call!(FAMILY, 0x00ae_7990, fn_00ae7990(e, copy, message));
    let list = sound + SOUND_QUEUED_MESSAGES;
    let node = e.call(LIST_NEW_NODE, &[list + 8]).u32();
    e.mem.set_u32(node + 8, copy.addr());
    e.call(LIST_ADD_NODE_TAIL, &[list, node]);
}

/// Message 7 (`MMUTE`, `iID` is the sound) and message 8 (`MUNMUTE`): a
/// ready sound gets full (10000) or no (0) system attenuation and applies its
/// volume; any other keeps the message in its own queue.
fn message_mute(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    attenuation: u16,
) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            e.mem.set_u16(sound + SOUND_SYSTEM_ATTENUATION, attenuation);
            apply_current_volume(e, sound);
        } else {
            queue_on_sound_inline(e, this, sound, message);
        }
    }
}

/// The step several type-wide messages run for a sound: `00ae8b90` with a
/// flag byte.
fn sound_environment_step(e: &mut Engine, sound: u32, flag: u32) {
    e.call(SOUND_ENVIRONMENT_STEP, &[sound, flag]);
}

/// Message 24 (`MMUTE_ALL_OFTYPE`): `iData` (a type mask) joins the mute mask
/// (+0x170). Each sound whose type has a bit of the mask but not 0x800 or
/// 0x100000 is faded out over `pData` milliseconds (message 9 from now) when
/// `pData` is not 0 and `iID` is over 5000; with `pData` 0 it is muted at
/// once (`00ae8b90(1)`, volume applied).
fn message_mute_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let gate = e.get(message, BSSoundMessage::iID);
    let mask = e.get(message, BSSoundMessage::iData);
    let duration = e.get(message, BSSoundMessage::pData);
    let muted = e.get(this, BSAudioManager::iMuteMask);
    e.set(this, BSAudioManager::iMuteMask, muted | mask);
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if kind & mask != 0 && kind & 0x800 == 0 && kind & 0x10_0000 == 0 {
            if duration != 0 && gate > 0x1388 {
                let id = e.mem.u32(sound + SOUND_ID);
                queue_plain(e, this, 9, id, now, now.wrapping_add(duration));
            } else if duration == 0 {
                sound_environment_step(e, sound, 1);
                apply_current_volume(e, sound);
            }
        }
    });
}

/// Message 25 (`MUNMUTE_ALL_OFTYPE`): `iData` (a type mask) leaves the mute
/// mask. Each sound whose type has a bit of the mask but not 0x800 or
/// 0x100000 is faded in (message 11 from now, `pData` milliseconds) when
/// `pData` is not 0, else unmuted at once (`00ae8b90(0)`, volume applied).
fn message_unmute_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    now: u32,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    let duration = e.get(message, BSSoundMessage::pData);
    let muted = e.get(this, BSAudioManager::iMuteMask);
    e.set(this, BSAudioManager::iMuteMask, !mask & muted);
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if kind & mask != 0 && kind & 0x800 == 0 && kind & 0x10_0000 == 0 {
            if duration != 0 {
                let id = e.mem.u32(sound + SOUND_ID);
                queue_plain(e, this, 11, id, now, now.wrapping_add(duration));
            } else {
                sound_environment_step(e, sound, 0);
                apply_current_volume(e, sound);
            }
        }
    });
}

/// Message 26 (`MPAUSE_ALL_OFTYPE`): the type mask in `iData` goes into the
/// pause table (`00ae6de0`, not exact). Each sound that is playing, has a
/// bit of the mask and none of 0x800, 0x100000 or 0x400000 is paused; a
/// sound with a bit of the mask and type bit 0x400000 runs `00ae8b90(1)`.
fn message_pause_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    typed_call!(FAMILY, 0x00ae_6de0, fn_00ae6de0(e, this, mask, 0));
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if !e.vcall(sound, SOUND_SLOT_IS_PLAYING, &[]).bool()
            || kind & mask == 0
            || kind & 0x800 != 0
            || kind & 0x10_0000 != 0
            || kind & 0x40_0000 != 0
        {
            if kind & mask != 0 && kind & 0x40_0000 != 0 {
                sound_environment_step(e, sound, 1);
            }
        } else {
            e.vcall(sound, SOUND_SLOT_PAUSE, &[]);
        }
    });
}

/// Message 27 (`MUNPAUSE_ALL_OFTYPE`): each sound that is not marked 0x10
/// and is paused, has a bit of the mask in `iData` and none of 0x800,
/// 0x100000 or 0x400000 plays again (slot 0x30, argument 0); a sound with a
/// bit of the mask and type bit 0x400000 runs `00ae8b90(0)`. Afterwards the
/// mask leaves the pause table (`00ae6e60`, not exact).
fn message_unpause_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        if state & 0x10 == 0
            && e.vcall(sound, SOUND_SLOT_IS_PAUSED, &[]).bool()
            && kind & mask != 0
            && kind & 0x800 == 0
            && kind & 0x10_0000 == 0
            && kind & 0x40_0000 == 0
        {
            e.vcall(sound, SOUND_SLOT_PLAY, &[0]);
        } else if kind & mask != 0 && kind & 0x40_0000 != 0 {
            sound_environment_step(e, sound, 0);
        }
    });
    typed_call!(FAMILY, 0x00ae_6e60, fn_00ae6e60(e, this, mask, 0));
}

/// Message 28 (`MPAUSE_ALL_OFTYPE_EXACT`): the mask in `iData` goes into the
/// pause table as exact (`00ae6de0`). A sound that is not in decay, is
/// playing, has all the bits of the mask and none of 0x800, 0x100000,
/// 0x400000, 0x2000 or 0x1000 and is not marked 0x10 is paused; one with all
/// the bits and type bit 0x400000, 0x1000 or 0x2000 runs `00ae8b90(1)`.
fn message_pause_all_of_type_exact(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    typed_call!(FAMILY, 0x00ae_6de0, fn_00ae6de0(e, this, mask, 1));
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        if !e.vcall(sound, SOUND_SLOT_IS_IN_DECAY, &[]).bool()
            && e.vcall(sound, SOUND_SLOT_IS_PLAYING, &[]).bool()
            && kind & mask == mask
            && kind & 0x800 == 0
            && kind & 0x10_0000 == 0
            && kind & 0x40_0000 == 0
            && kind & 0x2000 == 0
            && kind & 0x1000 == 0
            && state & 0x10 == 0
        {
            e.vcall(sound, SOUND_SLOT_PAUSE, &[]);
        } else if kind & mask == mask
            && (kind & 0x40_0000 != 0 || kind & 0x1000 != 0 || kind & 0x2000 != 0)
        {
            sound_environment_step(e, sound, 1);
        }
    });
}

/// Message 29 (`MUNPAUSE_ALL_OFTYPE_EXACT`): each sound not marked 0x10 that
/// is paused, has all the bits of the mask in `iData` and none of 0x800,
/// 0x100000, 0x400000, 0x2000 or 0x1000 plays again; one with all the bits
/// and type bit 0x400000, 0x1000 or 0x2000 runs `00ae8b90(0)`. Afterwards the
/// mask leaves the pause table as exact (`00ae6e60`).
fn message_unpause_all_of_type_exact(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        if state & 0x10 == 0
            && e.vcall(sound, SOUND_SLOT_IS_PAUSED, &[]).bool()
            && kind & mask == mask
            && kind & 0x800 == 0
            && kind & 0x10_0000 == 0
            && kind & 0x40_0000 == 0
            && kind & 0x2000 == 0
            && kind & 0x1000 == 0
        {
            e.vcall(sound, SOUND_SLOT_PLAY, &[0]);
        } else if kind & mask == mask
            && (kind & 0x40_0000 != 0 || kind & 0x1000 != 0 || kind & 0x2000 != 0)
        {
            sound_environment_step(e, sound, 0);
        }
    });
    typed_call!(FAMILY, 0x00ae_6e60, fn_00ae6e60(e, this, mask, 1));
}

/// Message 30 (`MSET_POS`): a ready sound moves its emitter to the message's
/// vector (slot 0x4c). Any other keeps only the latest position: a position
/// message already waiting in its queue (kind 0x1e) is overwritten with this
/// one, else this one is appended (the inlined list append).
fn message_set_position(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let x = e.get(message, BSSoundMessage::vector3_x);
    let y = e.get(message, BSSoundMessage::vector3_y);
    let z = e.get(message, BSSoundMessage::vector3_z);
    if sound_is_ready(e, sound) {
        e.vcall(sound, SOUND_SLOT_SET_EMITTER_POSITION, &args![x, y, z]);
        return;
    }
    let mut replaced = false;
    let mut node = e.mem.u32(sound + SOUND_QUEUED_MESSAGES);
    while node != 0 && !replaced {
        let waiting = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if waiting != 0 && e.mem.u32(waiting) == 0x1e {
            typed_call!(
                FAMILY,
                0x00ae_7990,
                fn_00ae7990(e, Ptr::new(waiting), message)
            );
            replaced = true;
        }
    }
    if !replaced {
        queue_on_sound_inline(e, this, sound, message);
    }
}

/// Message 31 (`MSET_BEAM_END`): a ready sound stores the vector as its beam
/// end (+0x17c) and gets state bit 0x8000; a sound that is not ready (and
/// not marked 0x10) has the message, with the object in its smart pointer,
/// queued again, and the original message lets go of the object.
fn message_set_beam_end(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let x = e.get(message, BSSoundMessage::vector3_x);
    let y = e.get(message, BSSoundMessage::vector3_y);
    let z = e.get(message, BSSoundMessage::vector3_z);
    if sound_is_ready(e, sound) {
        e.mem.set_f32(sound + SOUND_BEAM_END, x);
        e.mem.set_f32(sound + SOUND_BEAM_END + 4, y);
        e.mem.set_f32(sound + SOUND_BEAM_END + 8, z);
        set_state_bits(e, sound, 0x8000);
    } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
        let slot = e.mem.alloc(4);
        e.call(SMART_POINTER_ASSIGN, &[slot, message.addr() + 0x10]);
        let object = e.mem.u32(slot);
        add_reference(e, object);
        let id = e.get(message, BSSoundMessage::iID);
        let data = e.get(message, BSSoundMessage::iData);
        let pointer_data = e.get(message, BSSoundMessage::pData);
        e.call(
            0x00ad_b1a0,
            &args![this, 0x1f, id, data, pointer_data, object, x, y, z],
        );
        e.with_stack(4, |e, empty| {
            e.call(SMART_POINTER_ASSIGN, &[message.addr() + 0x10, empty.addr()]);
        });
        let held = e.mem.u32(slot);
        drop_reference(e, held);
        e.mem.free(slot);
    }
}

/// Message 33 (`MSET_STATIC_ATTENUATION`): the sound's static attenuation
/// (+0x18) takes the low 16 bits of `iData` and the volume is applied.
fn message_set_static_attenuation(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let value = low_word(e.get(message, BSSoundMessage::iData));
        e.mem.set_u16(sound + SOUND_STATIC_ATTENUATION, value);
        apply_current_volume(e, sound);
    }
}

/// Message 34 (`MSET_REVERB_ATTENUATION`): the sound's reverb attenuation
/// (+0x1a) takes the low 16 bits of `iData` and the volume is applied.
fn message_set_reverb_attenuation(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let value = low_word(e.get(message, BSSoundMessage::iData));
        e.mem.set_u16(sound + SOUND_REVERB_ATTENUATION, value);
        apply_current_volume(e, sound);
    }
}

/// Message 35 (`MSET_MINMAX_DISTANCE`): a ready sound gets the minimum
/// (`iData` / 1000, signed) and maximum (`pData` / 1000, unsigned) distances
/// (slot 0x5c); a sound that is not ready (and not marked 0x10) has the
/// message queued again.
fn message_set_min_max_distance(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let scale = e.mem.f64(MILLISECOND_SCALE);
    let maximum = crate::native::to_float(e.get(message, BSSoundMessage::pData) as f64 / scale);
    if sound_is_ready(e, sound) {
        let minimum =
            crate::native::to_float(e.get(message, BSSoundMessage::iData) as i32 as f64 / scale);
        e.vcall(sound, SOUND_SLOT_SET_MIN_MAX, &args![minimum, maximum]);
    } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
        requeue_message(e, this, message);
    }
}

/// Message 36 (`MSET_ATTENUATION_CURVE`): the five 16-bit curve values
/// (the message's first ten bytes of vector): a ready sound gets them
/// (slot 0x60), any other has them queued (`00adbb30`, which limits each to
/// 100).
fn message_set_attenuation_curve(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let curve = [
        e.mem.u16(message.addr() + 0x14),
        e.mem.u16(message.addr() + 0x16),
        e.mem.u16(message.addr() + 0x14 + 2 * 2),
        e.mem.u16(message.addr() + 0x14 + 2 * 3),
        e.mem.u16(message.addr() + 0x14 + 2 * 4),
    ];
    if sound_is_ready(e, sound) {
        let words = curve.map(|value| value as u32);
        e.vcall(sound, SOUND_SLOT_SET_ATTENUATION_CURVE, &words);
    } else {
        let id = e.get(message, BSSoundMessage::iID);
        e.call(
            0x00ad_bb30,
            &args![this, id, curve[0], curve[1], curve[2], curve[3], curve[4]],
        );
    }
}

/// Message 40 (`MPURGE_MOVING_SOUNDS`): every entry of the moving-reference
/// map is removed (its object released when the map held the only
/// reference) and its sound, if the id still has one, is stopped, marked
/// 0x10 and loses 0x200. (A sound slot is kept between entries: an id with
/// no sound reuses the previous entry's sound.)
fn message_purge_moving_sounds(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let moving = this.at(BSAudioManager::MovingRefrList);
    let sounds = this.at(BSAudioManager::SoundList);
    let object_slot = e.mem.alloc(4);
    let mut position = map_first_item(e, moving);
    let mut sound = 0;
    while position != 0 {
        let key = e.with_stack(8, |e, words| {
            e.mem.set_u32(words.addr(), position);
            typed_call!(
                FAMILY,
                0x00ae_7ee0,
                fn_00ae7ee0(e, moving, words.addr(), words.addr() + 4, object_slot)
            );
            position = e.mem.u32(words.addr());
            e.mem.u32(words.addr() + 4)
        });
        e.call(MAP_REMOVE, &[moving.addr(), key]);
        let object = e.mem.u32(object_slot);
        if e.mem.u32(object + 4) == 1 {
            e.call(RELEASE_MESSAGE_POINTER, &[object]);
        }
        e.call(SMART_POINTER_SET, &[object_slot, 0]);
        let (_, found) = map_get(e, sounds, key, sound);
        sound = found;
        if sound != 0 {
            e.vcall(sound, SOUND_SLOT_STOP, &[]);
            set_state_bits(e, sound, 0x10);
            clear_state_bits(e, sound, 0x200);
        }
    }
    let held = e.mem.u32(object_slot);
    drop_reference(e, held);
    e.mem.free(object_slot);
}

/// Message 41 (`MSTOP_MOVING_SOUNDS`): the message's smart pointer names an
/// object; every sound of the moving-reference map that follows that object
/// is stopped when the mask in `pData` is 0 or shares a bit with the sound's
/// type, and any sound with a non-zero type gets type bit 0x100. (A sound
/// slot is kept between entries.)
fn message_stop_moving_sounds(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let moving = this.at(BSAudioManager::MovingRefrList);
    let sounds = this.at(BSAudioManager::SoundList);
    let slots = e.mem.alloc(8);
    let wanted_slot = slots;
    let object_slot = slots + 4;
    e.call(SMART_POINTER_ASSIGN, &[wanted_slot, message.addr() + 0x10]);
    let mask = e.get(message, BSSoundMessage::pData);
    let mut position = map_first_item(e, moving);
    let mut sound = 0;
    while position != 0 {
        let key = e.with_stack(8, |e, words| {
            e.mem.set_u32(words.addr(), position);
            typed_call!(
                FAMILY,
                0x00ae_7ee0,
                fn_00ae7ee0(e, moving, words.addr(), words.addr() + 4, object_slot)
            );
            position = e.mem.u32(words.addr());
            e.mem.u32(words.addr() + 4)
        });
        if e.mem.u32(object_slot) == e.mem.u32(wanted_slot) {
            let (_, found) = map_get(e, sounds, key, sound);
            sound = found;
            if sound != 0 {
                let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
                if mask == 0 || kind & mask != 0 {
                    e.vcall(sound, SOUND_SLOT_STOP, &[]);
                }
                let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
                if kind != 0 {
                    e.mem.set_u32(sound + SOUND_TYPE_FLAGS, kind | 0x100);
                }
            }
        }
    }
    let held = e.mem.u32(object_slot);
    drop_reference(e, held);
    let held = e.mem.u32(wanted_slot);
    drop_reference(e, held);
    e.mem.free(slots);
}

/// Message 42 (`MKILL_ALL_OFTYPE`): every sound whose type shares a bit with
/// `iData` and has neither 0x800 nor 0x100000 is stopped, loses state bit
/// 0x200 and gets 0x10.
fn message_kill_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let mask = e.get(message, BSSoundMessage::iData);
    for_each_sound(e, this, |e, _key, sound| {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if kind & mask != 0 && kind & 0x800 == 0 && kind & 0x10_0000 == 0 {
            e.vcall(sound, SOUND_SLOT_STOP, &[]);
            clear_state_bits(e, sound, 0x200);
            set_state_bits(e, sound, 0x10);
        }
    });
}

/// Message 51 (`MADD_SOUND_TO_CACHE`): `pData` is a loaded sound; it goes
/// through the cache upkeep (`00adcd80`) and is then deleted.
fn message_add_sound_to_cache(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let sound = e.get(message, BSSoundMessage::pData);
    if sound != 0 {
        e.call(0x00ad_cd80, &args![this, sound]);
        e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &[1]);
    }
}

/// The step `MTERMINATE_THREAD` and `MSUSPEND_THREAD` begin with: the message
/// goes on the garbage stack (+0x44).
fn put_message_in_garbage(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    e.call(MESSAGE_STACK_PUSH, &[this.addr() + 0x44, message.addr()]);
}

/// Whether the audio runs on its own thread, `ProcessMessage` runs on it and
/// the manager has a thread object: the condition of the two thread
/// messages.
fn on_audio_thread(e: &mut Engine, this: Ptr<BSAudioManager>) -> bool {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    e.mem.u8(audio + 6) != 0
        && e.call(IMPORT_GET_CURRENT_THREAD_ID, &[]).u32()
            == e.get(this, BSAudioManager::dwAudioThreadID)
        && e.get(this, BSAudioManager::pUpdateThread) != 0
}

/// Message 52 (`MTERMINATE_THREAD`): the message goes on the garbage stack;
/// when it is running on the audio thread, the multi-thread flag
/// (`BSAudio` +6) is cleared and the thread object's stop step (`00ae7ac0`)
/// runs.
fn message_terminate_thread(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    put_message_in_garbage(e, this, message);
    if on_audio_thread(e, this) {
        let audio = e.global::<u32>(AUDIO_GLOBAL);
        e.mem.set_u8(audio + 6, 0);
        let thread = e.get(this, BSAudioManager::pUpdateThread);
        typed_call!(FAMILY, 0x00ae_7ac0, fn_00ae7ac0(e, Ptr::new(thread)));
    }
}

/// Message 53 (`MSUSPEND_THREAD`): the message goes on the garbage stack;
/// on the audio thread the multi-thread flag is cleared and, with the
/// processing critical section (+0xf4) left, the thread object's suspend
/// step (`00ae7a50`) runs before the section is entered again; `ProcessMessage`
/// then answers true. Off the audio thread, a thread id that is not the
/// manager's one raises a debugger break.
fn message_suspend_thread(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) -> bool {
    put_message_in_garbage(e, this, message);
    if on_audio_thread(e, this) {
        let audio = e.global::<u32>(AUDIO_GLOBAL);
        e.mem.set_u8(audio + 6, 0);
        let section = this.addr() + 0xf4;
        leave_section(e, section);
        let thread = e.get(this, BSAudioManager::pUpdateThread);
        typed_call!(FAMILY, 0x00ae_7a50, fn_00ae7a50(e, Ptr::new(thread)));
        enter_section(e, section);
        true
    } else {
        if e.call(IMPORT_GET_CURRENT_THREAD_ID, &[]).u32()
            != e.get(this, BSAudioManager::dwAudioThreadID)
        {
            e.call(IMPORT_DEBUG_BREAK, &[]);
        }
        false
    }
}

/// Message 55 (`MSET_UNDERWATER`): every sound that is not marked 0x10 and
/// has modifier bit 1 or type bit 0x1000 runs `00ae8b90` with the
/// listener-underwater flag.
fn message_set_underwater(e: &mut Engine, this: Ptr<BSAudioManager>) {
    for_each_sound(e, this, |e, _key, sound| {
        let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
        if state & 0x10 == 0
            && (e.mem.u32(sound + SOUND_MODIFIER_FLAGS) & 1 != 0
                || e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x1000 != 0)
        {
            let underwater = e.get(this, BSAudioManager::bListenerUnderwater) as u32;
            sound_environment_step(e, sound, underwater);
        }
    });
}

/// Message 56 (`MSET_LISTENER_POSITION`): with a listener (`BSAudio` +0x10)
/// its slot 8 gets a pointer to a stack copy of the message's vector
/// (`00ae4f7c`..`00ae5009`: copied to EBP-0x198, then `LEA`/`PUSH` of it),
/// and `bListenerMoved` is set.
fn message_set_listener_position(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    let x = e.get(message, BSSoundMessage::vector3_x);
    let y = e.get(message, BSSoundMessage::vector3_y);
    let z = e.get(message, BSSoundMessage::vector3_z);
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let listener = e.mem.u32(audio + AUDIO_LISTENER);
    if listener != 0 {
        e.with_stack(12, |e, position| {
            e.mem.set_f32(position.addr(), x);
            e.mem.set_f32(position.addr() + 4, y);
            e.mem.set_f32(position.addr() + 8, z);
            e.vcall(listener, LISTENER_SLOT_SET_POSITION, &[position.addr()]);
        });
        e.set(this, BSAudioManager::bListenerMoved, true);
    }
}

/// Message 57 (`MDATA_REQUEST`): a ready sound processes the data request
/// `iData` (slot 0x48); a sound that is not ready (and not marked 0x10) has
/// the message queued again.
fn message_data_request(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        if sound_is_ready(e, sound) {
            let request = e.get(message, BSSoundMessage::iData);
            e.vcall(sound, SOUND_SLOT_PROCESS_DATA_REQUEST, &[request]);
        } else if e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x10 == 0 {
            let id = e.get(message, BSSoundMessage::iID);
            let data = e.get(message, BSSoundMessage::iData);
            queue_plain(e, this, 0x39, id, data, 0);
        }
    }
}

/// Message 60 (`MSET_SYNCH_START`) and message 61 (`MCLEAR_SYNCH_START`):
/// a sound with state bit 0x100 gets the start time `iData` (message 60, and
/// type bit 0x1000000) or none (message 61, clearing the bit); a sound
/// without it (and not marked 0x10) has the message queued again.
fn message_synch_start(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
    set: bool,
) {
    let Some(sound) = message_sound(e, this, message) else {
        return;
    };
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    if state & 0x100 != 0 {
        let kind = e.mem.u32(sound + SOUND_TYPE_FLAGS);
        if set {
            let start = e.get(message, BSSoundMessage::iData);
            e.mem.set_u32(sound + SOUND_SYNCH_START_TIME, start);
            e.mem.set_u32(sound + SOUND_TYPE_FLAGS, kind | 0x100_0000);
        } else {
            e.mem.set_u32(sound + SOUND_SYNCH_START_TIME, 0);
            e.mem.set_u32(sound + SOUND_TYPE_FLAGS, kind & !0x100_0000);
        }
    } else if state & 0x10 == 0 {
        requeue_message(e, this, message);
    }
}

/// Message 62 (`MSET_TIME_CONSTRAINTS`): the sound's begin and end times
/// (+0x28, +0x2c) become `iData` and the low 16 bits of `pData`, times
/// 0.09375.
fn message_set_time_constraints(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    if let Some(sound) = message_sound(e, this, message) {
        let scale = e.mem.f64(TIME_CONSTRAINT_SCALE);
        let begin = e.get(message, BSSoundMessage::iData) as i32;
        e.mem.set_f32(
            sound + SOUND_BEGIN_TIME,
            crate::native::to_float(begin as f64 * scale),
        );
        let end = (e.get(message, BSSoundMessage::pData) & 0xffff) as i32;
        e.mem.set_f32(
            sound + SOUND_END_TIME,
            crate::native::to_float(end as f64 * scale),
        );
    }
}

/// Message 65 (`MSET_PRIORITY`): the sound's priority (+0x188) becomes
/// `iData`.
fn message_set_priority(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    if let Some(sound) = message_sound(e, this, message) {
        let priority = e.get(message, BSSoundMessage::iData);
        e.mem.set_u32(sound + SOUND_PRIORITY, priority);
    }
}

// Typed from 00adf080
/// `BSAudioManager::ProcessMessage` (Xbox PDB): carries out one queued
/// message and answers whether the caller must stop processing (only
/// `MSUSPEND_THREAD` on the audio thread). The audio TLS context word is 0xb
/// while it runs. The message kinds are the Xbox PDB's `SOUND_MSG`
/// (1 `MPLAY` to 66 `MSET_MOD_FREQUENCY`); a kind without a case does
/// nothing. Most cases look the sound up in the sound list (+0x54) by the
/// message's id and act on it only when it is ready (state bits 0x800 and
/// 0x100); others keep the message in the sound's own queue or queue it
/// again until it is.
// Translation incomplete: 00adf080 - C++ exception unwinding (SEH frame state) around the smart-pointer temporaries and the local message list is not translated.
pub fn fn_00adf080(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) -> bool {
    in_audio_context(e, |e| {
        let now = e.call(IMPORT_GET_TICK_COUNT, &[]).u32();
        let mut stop = false;
        match e.get(message, BSSoundMessage::msg) {
            1 => message_play(e, this, message),
            2 => message_play_looping(e, this, message),
            3 => message_pause(e, this, message),
            4 => message_stop(e, this, message),
            5 => message_play_after(e, this, message, now),
            7 => message_mute(e, this, message, 10000),
            8 => message_mute(e, this, message, 0),
            9 => message_fade_out(e, this, message, now),
            10 => message_fade_to(e, this, message, now),
            11 => message_fade_in(e, this, message, now),
            12 => message_fade_from(e, this, message, now),
            13 => message_dialogue_fade(e, this, message, now),
            14 => message_volume_levels_changed(e, this),
            16 => message_set_volume(e, this, message),
            19 => message_set_frequency(e, this, message),
            20 => message_set_frequency_variance(e, this, message),
            24 => message_mute_all_of_type(e, this, message, now),
            25 => message_unmute_all_of_type(e, this, message, now),
            26 => message_pause_all_of_type(e, this, message),
            27 => message_unpause_all_of_type(e, this, message),
            28 => message_pause_all_of_type_exact(e, this, message),
            29 => message_unpause_all_of_type_exact(e, this, message),
            30 => message_set_position(e, this, message),
            31 => message_set_beam_end(e, this, message),
            33 => message_set_static_attenuation(e, this, message),
            34 => message_set_reverb_attenuation(e, this, message),
            35 => message_set_min_max_distance(e, this, message),
            36 => message_set_attenuation_curve(e, this, message),
            37 => message_add_sound_to_list(e, this, message),
            38 => message_delete_sound(e, this, message),
            39 => message_register_moving_sound(e, this, message),
            40 => message_purge_moving_sounds(e, this),
            41 => message_stop_moving_sounds(e, this, message),
            42 => message_kill_all_of_type(e, this, message),
            51 => message_add_sound_to_cache(e, this, message),
            52 => message_terminate_thread(e, this, message),
            53 => stop = message_suspend_thread(e, this, message),
            // Kind 54 has no case in the exe (jump table word `0xAE5648` = the end, `0xAE5527`).
            // JIP LN NVSE's G108 (group GW's row and handler, not in yet:
            // `SafeWrite32(0xAE5648, SetSourceSoundRequestHook)`, which gives the sound with the
            // message's id the message's word +8 and a frequency, then goes to the end): the seam
            // with the manager and the message; its answer is not read. One load while JIP's fixes
            // are not in.
            54 => {
                if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                    e.site(0x00ae_5648, &[this.addr(), message.addr()]);
                }
            }
            55 => message_set_underwater(e, this),
            56 => message_set_listener_position(e, this, message),
            57 => message_data_request(e, this, message),
            58 => message_set_completion_callback(e, this, message),
            59 => message_set_play_callback(e, this, message),
            60 => message_synch_start(e, this, message, true),
            61 => message_synch_start(e, this, message, false),
            62 => message_set_time_constraints(e, this, message),
            63 => message_seek(e, this, message),
            64 => message_set_at_listener(e, this, message),
            65 => message_set_priority(e, this, message),
            66 => message_set_mod_frequency(e, this, message),
            _ => {}
        }
        stop
    })
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00ad_f080,
            fn_00adf080(Ptr<BSAudioManager>, Ptr<BSSoundMessage>) -> bool
        ),
        entry!(
            0x00ae_5680,
            bs_audio_manager_get_sound_handle_by_name(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
            ) -> Ptr<BSSoundHandle>
        ),
        entry!(
            0x00ae_5870,
            bs_audio_manager_get_sound_handle_by_numeric_id(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
            ) -> Ptr<BSSoundHandle>
        ),
        entry!(
            0x00ae_5a50,
            bs_audio_manager_get_sound_handle_by_filename(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
                u32,
            ) -> Ptr<BSSoundHandle>
        ),
        entry!(
            0x00ae_5f70,
            fn_00ae5f70(
                Ptr<BSAudioManager>,
                Ptr<BSSoundHandle>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<BSSoundHandle>
        ),
        entry!(0x00ae_5fb0, fn_00ae5fb0(u32, u32)-> i32),
        entry!(
            0x00ae_5ff0,
            bs_audio_manager_get_debug_string(Ptr<BSAudioManager>, u32) -> u32
        ),
        entry!(
            0x00ae_6bf0,
            bs_audio_manager_set_audio_cache_size_in_k(Ptr<BSAudioManager>, u32)
        ),
        entry!(0x00ae_6c60, fn_00ae6c60(Ptr<BSAudioManager>) -> u32),
        entry!(0x00ae_6ca0, fn_00ae6ca0(Ptr<BSAudioManager>, u8)),
        entry!(0x00ae_6cf0, fn_00ae6cf0(Ptr<BSAudioManager>) -> u8),
        entry!(0x00ae_6d30, fn_00ae6d30(Ptr<BSAudioManager>, u32) -> bool),
        entry!(
            0x00ae_6de0,
            fn_00ae6de0(Ptr<BSAudioManager>, u32, u8) -> bool
        ),
        entry!(
            0x00ae_6e60,
            fn_00ae6e60(Ptr<BSAudioManager>, u32, u8) -> bool
        ),
        entry!(
            0x00ae_6f10,
            bs_audio_manager_remove_load_task(Ptr<BSAudioManager>, u32)
        ),
        entry!(
            0x00ae_6f50,
            fn_00ae6f50(Ptr<AudioLoadTask>, u32) -> Ptr<AudioLoadTask>
        ),
        entry!(0x00ae_7020, fn_00ae7020(Ptr<AudioLoadTask>)),
        entry!(0x00ae_7050, audio_load_task_run(Ptr<AudioLoadTask>)),
        entry!(0x00ae_7360, audio_load_task_finish(Ptr<AudioLoadTask>)),
        entry!(
            0x00ae_7390,
            audio_load_task_cancel(Ptr<AudioLoadTask>, u32, u32)
        ),
        entry!(
            0x00ae_7480,
            audio_load_task_get_description(Ptr<AudioLoadTask>, u32, u32) -> u32
        ),
        entry!(
            0x00ae_74b0,
            bs_audio_manager_thread_thread_proc(Ptr<BSAudioManagerThread>) -> u32
        ),
        entry!(
            0x00ae_7510,
            fn_00ae7510(Ptr<AudioMessageStack>) -> Ptr<AudioMessageStack>
        ),
        entry!(0x00ae_7550, fn_00ae7550(Ptr<AudioMessageStack>)),
        entry!(
            0x00ae_75f0,
            audio_message_stack_push(Ptr<AudioMessageStack>, u32)
        ),
        entry!(0x00ae_76b0, fn_00ae76b0(Ptr<AudioMessageStack>) -> u32),
        entry!(
            0x00ae_77a0,
            bs_audio_manager_scalar_deleting_destructor(
                Ptr<BSAudioManager>,
                u32,
            ) -> Ptr<BSAudioManager>
        ),
        entry!(
            0x00ae_77d0,
            bs_audio_manager_thread_constructor(
                Ptr<BSAudioManagerThread>,
            ) -> Ptr<BSAudioManagerThread>
        ),
        entry!(
            0x00ae_7870,
            bs_audio_manager_thread_scalar_deleting_destructor(
                Ptr<BSAudioManagerThread>,
                u32,
            )
                -> Ptr<BSAudioManagerThread>
        ),
        entry!(0x00ae_78a0, fn_00ae78a0(Ptr<BSAudioManagerThread>)),
        entry!(
            0x00ae_7920,
            bs_sound_info_operator_assign(Ptr<BSSoundInfo>, Ptr<BSSoundInfo>) -> Ptr<BSSoundInfo>
        ),
        entry!(
            0x00ae_7990,
            fn_00ae7990(Ptr<BSSoundMessage>, Ptr<BSSoundMessage>) -> Ptr<BSSoundMessage>
        ),
        entry!(0x00ae_7a50, fn_00ae7a50(Ptr<BSAudioManagerThread>)),
        entry!(0x00ae_7ac0, fn_00ae7ac0(Ptr<BSAudioManagerThread>)),
        entry!(
            0x00ae_7b10,
            audio_load_task_scalar_deleting_destructor(
                Ptr<AudioLoadTask>,
                u32,
            ) -> Ptr<AudioLoadTask>
        ),
        entry!(
            0x00ae_7b40,
            fn_00ae7b40(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00ae_7bc0,
            fn_00ae7bc0(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(
            0x00ae_7c40,
            fn_00ae7c40(Ptr<NiTPointerMap>, u32) -> Ptr<NiTPointerMap>
        ),
        entry!(0x00ae_7cc0, fn_00ae7cc0(Ptr<NiTPointerMap>, u32, u32)),
        entry!(
            0x00ae_7e60,
            fn_00ae7e60(Ptr<NiTPointerMap>, u32, u32) -> bool
        ),
        entry!(0x00ae_7ee0, fn_00ae7ee0(Ptr<NiTPointerMap>, u32, u32, u32)),
        entry!(0x00ae_8150, fn_00ae8150(u32, u32)-> u32),
        entry!(
            0x00ae_81e0,
            bs_simple_list_audio_debug_string_sort(Ptr<BSSimpleList>, u32)
        ),
        entry!(0x00ae_8370, fn_00ae8370(Ptr<NiTPointerList>)),
        entry!(0x00ae_83e0, fn_00ae83e0(Ptr<BSSimpleList>)),
        entry!(0x00ae_8470, fn_00ae8470(Ptr<BSSimpleList>, u32)),
        entry!(0x00ae_8550, fn_00ae8550(Ptr<BSSimpleList>, u32, u32, u32)),
        entry!(
            0x00ae_8650,
            fn_00ae8650(Ptr<BSSoundMessage>) -> Ptr<BSSoundMessage>
        ),
        entry!(
            0x00ae_86d0,
            bs_sound_message_destructor(Ptr<BSSoundMessage>)
        ),
        entry!(
            0x00ae_8770,
            bs_debug_sound_info_constructor(Ptr<BSDebugSoundInfo>) -> Ptr<BSDebugSoundInfo>
        ),
        entry!(
            0x00ae_8830,
            bs_debug_sound_info_destructor(Ptr<BSDebugSoundInfo>)
        ),
        entry!(
            0x00ae_88c0,
            bs_debug_sound_info_operator_assign(
                Ptr<BSDebugSoundInfo>,
                Ptr<BSDebugSoundInfo>,
            ) -> Ptr<BSDebugSoundInfo>
        ),
        entry!(
            0x00ae_89f0,
            bs_sound_info_constructor(Ptr<BSSoundInfo>) -> Ptr<BSSoundInfo>
        ),
        entry!(
            0x00ae_8a40,
            bs_sound_info_copy_constructor(Ptr<BSSoundInfo>, Ptr<BSSoundInfo>) -> Ptr<BSSoundInfo>
        ),
        entry!(0x00ae_8af0, bs_sound_info_destructor(Ptr<BSSoundInfo>)),
        entry!(0x00ae_8b40, fn_00ae8b40(Ptr<BSSoundInfo>, u32) -> u32),
        entry!(0x00ae_8b80, fn_00ae8b80(u32)-> u8),
        entry!(0x00ae_8b90, fn_00ae8b90(u32, u8)),
        entry!(0x00ae_8bf0, fn_00ae8bf0(u32, u32)),
        entry!(0x00ae_8c30, fn_00ae8c30(u32)),
        entry!(0x00ae_8c60, fn_00ae8c60(u32)),
        entry!(0x00ae_8ce0, fn_00ae8ce0(u32)),
        entry!(0x00ae_8d10, fn_00ae8d10(u32)),
        entry!(0x00ae_8d90, fn_00ae8d90(u32)),
        entry!(
            0x00ae_8de0,
            ni_t_map_base_reference_set_value(u32, u32, u32, u32)
        ),
        entry!(0x00ae_8e70, fn_00ae8e70(u32)),
        entry!(
            0x00ae_8ef0,
            ni_t_pointer_map_reference_delete_item(u32, u32)
        ),
        entry!(0x00ae_8f20, fn_00ae8f20(u32, u32)-> u32),
        entry!(0x00ae_8f70, fn_00ae8f70(u32, u32)-> u32),
        entry!(0x00ae_9010, fn_00ae9010(u32, u32)-> u32),
        entry!(0x00ae_9060, fn_00ae9060(u32, u32)-> u32),
        entry!(0x00ae_9100, ni_t_map_base_reference_scalar_deleting_destructor(u32, u32)-> u32),
        entry!(0x00ae_9150, ni_t_pointer_map_reference_scalar_deleting_destructor(u32, u32)-> u32),
    ]
}
