//! `BSAudioManager` (Xbox PDB): the audio manager singleton, its
//! construction and teardown, the audio thread, the message pools and queues, the sound-state
//! map, the sound cache and the per-sound update, translated from
//! `crates/engine-bs/src/units/bsaudio/bsaudiomanager.rs`.
//!
//! The functions here run on the main thread and on the audio thread, so they follow the
//! family's [`Threads::Both`](engine_core::typed::Threads). The float maths mirrors the
//! translation's: values are loaded and stored as floats and the arithmetic is done in `f64`
//! with a float store wherever the exe stores one, so it does not depend on the running
//! thread's x87 precision.

use super::FAMILY;
use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::types::{NiTPointerList, NiTPointerMap};
use engine_core::x87::{fistp_chop64, x87_quiet};
use engine_core::{args, entry, typed_call, Engine};

// ---------------------------------------------------------------------------
// Statics and addresses (from the translation).

/// The static `BSAudioManager` object `00ad9060` hands out.
const MANAGER_OBJECT: u32 = 0x011f_6ef0;
/// Bit 0 of this word records that [`MANAGER_OBJECT`] has been built.
const MANAGER_BUILT_GUARD: u32 = 0x011f_7078;
/// The function `00ad9060` registers with `atexit` (destroys the manager).
const MANAGER_EXIT_THUNK: u32 = 0x00fd_bfd0;
/// `_atexit` (CRT, cdecl).
const ATEXIT: u32 = 0x00ec_658f;
/// The `BSAudio` object the audio code reads its flags from.
const AUDIO_GLOBAL: u32 = 0x011f_6d98;
/// The game's memory manager object.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::Allocate` `(manager, size)`.
const ALLOCATE: u32 = 0x00aa_3e40;
/// `MemoryManager::Deallocate` `(manager, block)`.
const DEALLOCATE: u32 = 0x00aa_4060;
/// A table free (`00aa10f0`, cdecl, one argument).
const FREE_TABLE: u32 = 0x00aa_10f0;
/// The setting byte `Initialize` tests (audio enabled).
const AUDIO_ENABLED_SETTING: u32 = 0x011f_6da0;
/// The debug-information setting byte `SetVoiceState` tests.
const AUDIO_DEBUG_INFORMATION_SETTING: u32 = 0x011f_6e60;
/// The byte whose value `Shutdown` clears around its last cache flush.
const CACHE_FLUSH_FLAG: u32 = 0x011f_6ec0;
/// The three words of the default message vector.
const DEFAULT_MESSAGE_VECTOR: u32 = 0x011f_426c;
/// A double, 1000.0, by which seconds are scaled to milliseconds.
const MILLISECOND_SCALE: u32 = 0x0101_7b70;
/// The `fMasterVolumeMult` setting value that scales every volume.
const MASTER_VOLUME_MULT: u32 = 0x011f_6e78;
/// The TLS word the audio methods set to 0xb while they run.
const AUDIO_TLS_CONTEXT: u32 = 0x2b4;
/// The value stored in [`AUDIO_TLS_CONTEXT`] while an audio method runs.
const AUDIO_CONTEXT_VALUE: u32 = 0xb;
/// The name `StartAudioThread` gives the audio thread (`"LibAudioUpdate"`).
const AUDIO_THREAD_NAME: u32 = 0x010a_33d8;
/// The `BSThread` processor setting word `StartAudioThread` hands on.
const AUDIO_THREAD_PROCESSOR: u32 = 0x011f_6ee4;
/// The text `SetVoiceState` copies when a sound has no name (`"NotTESSound"`).
const NOT_TES_SOUND_TEXT: u32 = 0x010a_3478;
/// The double 3.4028235e+37 `SetVoiceState` compares distances against.
const HUGE_DISTANCE_LIMIT: u32 = 0x010a_3470;
/// The float written instead of a distance that exceeds [`HUGE_DISTANCE_LIMIT`].
const HUGE_DISTANCE_REPLACEMENT: u32 = 0x0101_2054;

/// `EnterCriticalSection` import slot.
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
/// `LeaveCriticalSection` import slot.
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// `InitializeCriticalSection` import slot.
const IMPORT_INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
/// `DeleteCriticalSection` import slot.
const IMPORT_DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
/// `GetTickCount` import slot.
const IMPORT_GET_TICK_COUNT: u32 = 0x00fd_f060;
/// `InterlockedIncrement` import slot.
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
/// `InterlockedDecrement` import slot.
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `WaitForSingleObject` import slot.
const IMPORT_WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
/// `TryEnterCriticalSection` import slot.
const IMPORT_TRY_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f1b0;

/// `_eh_vector_constructor_iterator_` (CRT, cdecl).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// `_eh_vector_destructor_iterator_` (CRT, cdecl).
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
/// The constructor of the message-list elements.
const MESSAGE_LIST_CONSTRUCTOR: u32 = 0x00a1_b940;
/// The destructor of those list elements.
const MESSAGE_LIST_DESTRUCTOR: u32 = 0x00a1_bbd0;
/// `memset` (CRT, cdecl).
const MEMSET: u32 = 0x00ec_61c0;
/// `strcpy_s` (CRT, cdecl).
const STRCPY_S: u32 = 0x00ec_65a6;
/// `_ftol2`: truncates the float in `ST0`.
const FTOL2: u32 = 0x00ec_62c0;
/// `fabs` (CRT, cdecl, double in and out).
const FABS: u32 = 0x00ec_6cde;
/// `_rand` (CRT, cdecl).
const RAND: u32 = 0x00ec_adb8;

/// Constructor of an `AudioMessageStack`.
const MESSAGE_STACK_CONSTRUCTOR: u32 = 0x00ae_7510;
/// Destructor of an `AudioMessageStack`.
const MESSAGE_STACK_DESTRUCTOR: u32 = 0x00ae_7550;
/// `AudioMessageStack::Push`.
const MESSAGE_STACK_PUSH: u32 = 0x00ae_75f0;
/// The pop of an `AudioMessageStack`.
const MESSAGE_STACK_POP: u32 = 0x00ae_76b0;
/// Constructor of the audio thread object.
const THREAD_CONSTRUCTOR: u32 = 0x00ae_77d0;
/// `BSSemaphore::Signal` on the audio thread's semaphore.
const THREAD_SEMAPHORE_SIGNAL: u32 = 0x00ae_78e0;
/// Constructor of a `BSSoundMessage`.
const MESSAGE_CONSTRUCTOR: u32 = 0x00ae_8650;
/// `BSSoundMessage::~BSSoundMessage`.
const MESSAGE_DESTRUCTOR: u32 = 0x00ae_86d0;
/// The copy-assignment of a `BSSoundMessage`.
const MESSAGE_ASSIGN: u32 = 0x00ae_7990;
/// `BSSoundInfo::BSSoundInfo`.
const SOUND_INFO_CONSTRUCTOR: u32 = 0x00ae_89f0;
/// `BSSoundInfo::BSSoundInfo` copy constructor.
const SOUND_INFO_COPY_CONSTRUCTOR: u32 = 0x00ae_8a40;
/// `BSSoundInfo::~BSSoundInfo`.
const SOUND_INFO_DESTRUCTOR: u32 = 0x00ae_8af0;
/// `BSSoundInfo::operator=`.
const SOUND_INFO_ASSIGN: u32 = 0x00ae_7920;
/// `BSDebugSoundInfo::BSDebugSoundInfo`.
const DEBUG_SOUND_INFO_CONSTRUCTOR: u32 = 0x00ae_8770;
/// `BSDebugSoundInfo::~BSDebugSoundInfo`.
const DEBUG_SOUND_INFO_DESTRUCTOR: u32 = 0x00ae_8830;
/// `BSDebugSoundInfo::operator=`.
const DEBUG_SOUND_INFO_ASSIGN: u32 = 0x00ae_88c0;
/// The append of a pointer, passed by address, to a message list.
const LIST_APPEND_POINTER: u32 = 0x00ae_8bf0;
/// `NiTPointerListBase<..>::RemoveHead`.
const LIST_REMOVE_HEAD: u32 = 0x00ae_7f90;
/// Removes every node of a pointer map.
const MAP_CLEAR: u32 = 0x00ae_91f0;
/// A list clear.
const LIST_CLEAR: u32 = 0x00ae_8370;
/// Constructors of the `NiTPointerMap` instances, `(map, bucket count)`.
const MAP_CONSTRUCTOR_SOUND_LIST: u32 = 0x00ae_7b40;
const MAP_CONSTRUCTOR_SOUND_STATES: u32 = 0x00ae_7bc0;
const MAP_CONSTRUCTOR_MOVING_REFERENCES: u32 = 0x00ae_7c40;
/// `GetNext`: `(map, position slot, key out, value out)`.
const MAP_GET_NEXT: u32 = 0x00a0_c850;
/// `GetAt`: `(map, key, value out)`.
const MAP_GET_VALUE: u32 = 0x00a1_e380;
/// `RemoveKey`: `(map, key)`.
const MAP_REMOVE: u32 = 0x00a1_e240;
/// `SetAt`: `(map, key, value)`.
const MAP_SET_VALUE: u32 = 0x00a0_c6c0;

/// `NiPointer<..>::operator=` `(destination, source slot)`.
const SMART_POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// Destructor of a smart-pointer temporary.
const SMART_POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
/// Sets a smart pointer slot to a pointer, `(slot, pointer)`.
const SMART_POINTER_SET: u32 = 0x0066_b0d0;
/// The function `FreeMessage` calls with the pointer a message was holding.
const RELEASE_MESSAGE_POINTER: u32 = 0x00c4_5830;
/// `BSThread::Initialize` `(thread, stack size, name, 0)`.
const THREAD_INITIALIZE: u32 = 0x00aa_6430;
/// `BSThread::SetName`.
const THREAD_SET_NAME: u32 = 0x00aa_6540;
/// `BSThread::SetThreadProcessor`.
const THREAD_SET_PROCESSOR: u32 = 0x00aa_6550;
/// `SetThreadName` (cdecl): `(thread id, name)`.
const SET_THREAD_NAME: u32 = 0x00aa_2740;
/// The call `StopAudioThread` makes on the audio thread once it has stopped.
const THREAD_FINISH: u32 = 0x00aa_64f0;
/// Tests the sound's flag the debug fill needs (`00ae9cf0`, bool).
const SOUND_IS_EMITTER_SOUND: u32 = 0x00ae_9cf0;
/// Second test of the same condition (`00ae9d10`, bool).
const SOUND_HAS_EMITTER: u32 = 0x00ae_9d10;
/// `BSGameSound::GetNameHash`-like: the hash of a file name (`00ae9d80`, cdecl, one argument).
const SOUND_NAME_HASH: u32 = 0x00ae_9d80;
/// `BSGameSound::CalculateHashes` (`00ae9d50`, thiscall, one byte).
const SOUND_CALCULATE_HASHES: u32 = 0x00ae_9d50;
/// The range test of a sound (`00ae9b50`, thiscall, two words: 0 and the game hour as a float).
const SOUND_RANGE_TEST: u32 = 0x00ae_9b50;

/// `BSAudioSynchTimer` update, run on the `BSAudio` object +0x14.
const SYNCH_TIMER_UPDATE: u32 = 0x00ae_a100;
/// The `AudioLoadTask` constructor (thiscall, the sound).
const LOAD_TASK_CONSTRUCTOR: u32 = 0x00ae_6f50;

/// `BSAudio` fields (Xbox PDB names, PC offsets).
const AUDIO_ENABLED: u32 = 0x04;
const AUDIO_LISTENER: u32 = 0x10;
const AUDIO_ID_CALLBACK: u32 = 0x20;
const AUDIO_NAME_CALLBACK: u32 = 0x24;
const AUDIO_SETTINGS_CALLBACK: u32 = 0x2c;
/// The `BSAudio` virtual slots the code calls.
const AUDIO_SLOT_GET_LOOP_POINT_CALLBACK: u32 = 0x10;
const AUDIO_SLOT_CREATE_NEW_GAME_SOUND: u32 = 0x14;
const AUDIO_SLOT_FIX_SOUND_PATH: u32 = 0x18;
const LISTENER_SLOT_GET_POSITION: u32 = 0x0c;
const LISTENER_SLOT_AFTER_UPDATE: u32 = 0x10;

/// The pointer-list steps.
const LIST_ADD_HEAD: u32 = 0x00a0_c9f0;
const LIST_POP_TAIL: u32 = 0x00ae_8010;
const LIST_REMOVE_AT: u32 = 0x00ae_8090;
const LIST_NEW_NODE: u32 = 0x0043_a010;
const LIST_ADD_NODE_TAIL: u32 = 0x00a1_1db0;

/// The sound's virtual slots (`BSGameSound`, Xbox PDB vtable offsets).
const SOUND_SLOT_DESTRUCTOR: u32 = 0x00;
const SOUND_SLOT_IS_PLAYING: u32 = 0x04;
const SOUND_SLOT_IS_PAUSED: u32 = 0x0c;
const SOUND_SLOT_GET_VOLUME: u32 = 0x10;
const SOUND_SLOT_SET_INAUDIBLE: u32 = 0x14;
const SOUND_SLOT_PREPARE: u32 = 0x28;
const SOUND_SLOT_COPY: u32 = 0x2c;
const SOUND_SLOT_PLAY: u32 = 0x30;
const SOUND_SLOT_STOP: u32 = 0x38;
const SOUND_SLOT_UPDATE: u32 = 0x44;
const SOUND_SLOT_SET_EMITTER_POSITION: u32 = 0x4c;
const SOUND_SLOT_GET_EMITTER_POSITION: u32 = 0x54;
const SOUND_SLOT_SET_FREQUENCY: u32 = 0x64;
const SOUND_SLOT_GET_FREQUENCY: u32 = 0x68;

/// Fields of a sound (`BSGameSound`, Xbox PDB names, PC offsets).
const SOUND_ID: u32 = 0x04;
const SOUND_TYPE_FLAGS: u32 = 0x08;
const SOUND_MODIFIER_FLAGS: u32 = 0x0c;
const SOUND_STATE_FLAGS: u32 = 0x10;
const SOUND_DURATION: u32 = 0x14;
const SOUND_STATIC_ATTENUATION: u32 = 0x18;
const SOUND_SYSTEM_ATTENUATION: u32 = 0x1c;
const SOUND_DISTANCE_ATTENUATION: u32 = 0x1e;
const SOUND_FILENAME: u32 = 0x36;
const SOUND_MAX_DISTANCE: u32 = 0x13c;
const SOUND_MIN_DISTANCE: u32 = 0x140;
const SOUND_HASH: u32 = 0x144;
const SOUND_DIRECTORY_HASH: u32 = 0x148;
const SOUND_SIZE: u32 = 0x14c;
const SOUND_DISTANCE_TO_LISTENER: u32 = 0x150;
const SOUND_CLEANUP_DELAY: u32 = 0x160;
const SOUND_COMPLETION_CALLBACK: u32 = 0x164;
const SOUND_COMPLETION_CONTEXT: u32 = 0x16c;
const SOUND_LOOP_START: u32 = 0x174;
const SOUND_LOOP_END: u32 = 0x178;
const SOUND_QUEUED_MESSAGES: u32 = 0x18c;

/// The settings the cache and the update read.
const CACHE_ENABLED_SETTING: u32 = CACHE_FLUSH_FLAG;
const AUDIO_CACHE_SIZE_SETTING: u32 = 0x011f_6ecc;
const MAX_CACHED_SOUND_SIZE_SETTING: u32 = 0x011f_6ed8;
/// The global the audio update scales its playback speed by.
const TIME_MULTIPLIER: u32 = 0x011a_c3a0;
/// A double, 0.25.
const MINIMUM_SPEED_DOUBLE: u32 = 0x0102_90b0;
/// A float, 0.25.
const MINIMUM_SPEED: u32 = 0x0101_622c;
/// A double, 1.05.
const RANGE_MARGIN: u32 = 0x0108_2d20;
/// A double, 0.0.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// A double, 0.01.
const FREQUENCY_TOLERANCE: u32 = 0x0101_6408;
/// A double, 200.0.
const EMITTER_HEIGHT_OFFSET: u32 = 0x0101_79e0;
/// A float, 38.0.
const FADE_MESSAGE_X: u32 = 0x010a_3484;
/// The global load queue object, whose slot 0x48 takes a load task.
const LOAD_QUEUE_GLOBAL: u32 = 0x0120_2d98;
const LOAD_QUEUE_SLOT_ADD: u32 = 0x48;

/// The `BSAudioManager` vtable.
const MANAGER_VTABLE: u32 = 0x010a_3368;
/// The map vtables the destructor and constructor set.
const SOUND_MAP_BASE_VTABLE: u32 = 0x010a_3370;
const SOUND_MAP_VTABLE: u32 = 0x010a_3348;
const STATE_MAP_BASE_VTABLE: u32 = 0x010a_3390;
const STATE_MAP_VTABLE: u32 = 0x010a_3328;
const REFERENCE_MAP_BASE_VTABLE: u32 = 0x010a_33b0;
const REFERENCE_MAP_VTABLE: u32 = 0x010a_3308;

/// The interface sounds `Update` precaches the first time it runs.
const PRECACHED_INTERFACE_SOUNDS: [(u32, u32); 10] = [
    (0x0106_f060, 0),
    (0x0106_f39c, 0x20000),
    (0x0106_f360, 0x20001),
    (0x010a_3444, 0x20000),
    (0x0106_f380, 0x20001),
    (0x0106_f38c, 1),
    (0x010a_342c, 0x102),
    (0x010a_3418, 0x102),
    (0x010a_33fc, 0x101),
    (0x010a_33e8, 0x101),
];

// ---------------------------------------------------------------------------
// Layouts.

image! {
    /// `BSAudioManager` (Xbox PDB), 0x188 bytes on PC.
    pub struct BSAudioManager / BSAudioManagerImage: 0x188 {
        0x00 vtable: u32,
        0x04 iMessageListIndex: u32,
        0x08 iMessageProcessingListIndex: u32,
        /// `Messages`: two lists of 0xc bytes.
        0x0C Messages: Inline<NiTPointerList> = [u8; 0x0C],
        0x18 padding_18: [u8; 0x0C],
        0x24 FreeMessages: Inline<AudioMessageStack> = AudioMessageStackImage,
        0x34 FreeQueueMessages: Inline<AudioMessageStack> = AudioMessageStackImage,
        0x44 GarbageMessages: Inline<AudioMessageStack> = AudioMessageStackImage,
        0x54 SoundList: Inline<NiTPointerMap> = [u8; 0x10],
        0x64 SoundStateMap: Inline<NiTPointerMap> = [u8; 0x10],
        0x74 StateUpdateMap: Inline<NiTPointerMap> = [u8; 0x10],
        0x84 MovingRefrList: Inline<NiTPointerMap> = [u8; 0x10],
        0x94 CachedSoundList: Inline<NiTPointerList> = [u8; 0x0C],
        0xA0 iCurrentCachSize: u32,
        0xA4 iWeatherFlags: u32,
        0xA8 fCurrentGamehour: f32,
        0xAC MessageCritSection: [u8; 0x18],
        0xC4 StateCritSection: [u8; 0x18],
        0xDC CacheCritSection: [u8; 0x18],
        0xF4 ProcessingCritSection: [u8; 0x18],
        0x10C CacheLoadTaskCritSection: [u8; 0x18],
        0x124 CacheLoadTaskList: Inline<NiTPointerList> = [u8; 0x0C],
        0x130 iDelayTimerDelta: u32,
        0x134 bPrecacheCompleted: bool,
        0x135 bListenerMoved: bool,
        0x136 padding_136: [u8; 2],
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
        0x176 padding_176: [u8; 2],
        0x178 pPauseEntries: u32,
        0x17C iPauseListSize: u32,
        0x180 iNextID: u32,
        0x184 bIgnoreGlobalTimeMultiplier: bool,
    }

    /// `AudioMessageStack` (Xbox PDB), 0x10 bytes.
    pub struct AudioMessageStack / AudioMessageStackImage: 0x10 {
        0x00 iCount: u32,
        0x04 bBottomless: bool,
        0x05 padding_05: [u8; 3],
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

    /// `BSDebugSoundInfo` (Xbox PDB), 0x23c bytes.
    pub struct BSDebugSoundInfo / BSDebugSoundInfoImage: 0x23C {
        0x00 pName: u32,
        0x04 Name: [u8; 0x104],
        0x108 pFileName: u32,
        0x10C FileName: [u8; 0x104],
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

    /// `BSSoundInfo` (Xbox PDB), 0x254 bytes.
    pub struct BSSoundInfo / BSSoundInfoImage: 0x254 {
        0x00 iID: u32,
        0x04 fFrequency: f32,
        0x08 fVolume: f32,
        0x0C uiSoundType: u32,
        0x10 uiDuration: u32,
        0x14 bIsPlaying: u8,
        0x15 padding_15: [u8; 3],
        0x18 pDebugInfo: Inline<BSDebugSoundInfo> = BSDebugSoundInfoImage,
    }

    /// `AudioLoadTask` (Xbox PDB), 0x38 bytes.
    pub struct AudioLoadTask / AudioLoadTaskImage: 0x38 {
        0x00 head: [u8; 0x30],
        0x30 pSound: u32,
        0x34 tail: [u8; 4],
    }

    /// `BSAudioManagerThread` (Xbox PDB), 0x4c bytes on PC.
    pub struct BSAudioManagerThread / BSAudioManagerThreadImage: 0x4C {
        0x00 head: [u8; 0x24],
        0x24 m_ThreadID: u32,
        0x28 middle: [u8; 0x20],
        0x48 m_bSuspended: bool,
        0x49 tail: [u8; 3],
    }
}

// ---------------------------------------------------------------------------
// Helpers.

/// Enters the critical section at `section`.
fn enter_section(e: &mut Engine, section: u32) {
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![section]);
}

/// Leaves the critical section at `section`.
fn leave_section(e: &mut Engine, section: u32) {
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![section]);
}

/// Runs `body` with the audio TLS context word set to 0xb, restoring the previous value.
fn in_audio_context<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let at = e.tls().wrapping_add(AUDIO_TLS_CONTEXT);
    let previous = e.mem.u32(at);
    e.mem.set_u32(at, AUDIO_CONTEXT_VALUE);
    let result = body(e);
    e.mem.set_u32(at, previous);
    result
}

/// Adds a reference to the reference-counted object at `object`.
fn add_reference(e: &mut Engine, object: u32) {
    if object != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

/// Drops a reference of the object at `object`.
fn drop_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(IMPORT_INTERLOCKED_DECREMENT, &args![object + 4])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

/// Destroys a manager-owned object: its destructor, then the free.
fn destroy_object(e: &mut Engine, destructor: u32, object: u32) {
    if object != 0 {
        e.call(destructor, &args![object]);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, object]);
    }
}

/// Adds `element` at the head of the pointer list at `list`.
fn list_add_head(e: &mut Engine, list: u32, element: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        e.call(LIST_ADD_HEAD, &args![list, slot.addr()]);
    });
}

/// Removes the node `node` from the pointer list at `list`.
fn list_remove_node(e: &mut Engine, list: u32, node: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), node);
        e.call(LIST_REMOVE_AT, &args![list, slot.addr()]);
    });
}

/// Appends the pointer `element` to the pointer list at `list`.
fn list_append_pointer(e: &mut Engine, list: u32, element: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        e.call(LIST_APPEND_POINTER, &args![list, slot.addr()]);
    });
}

/// The first item of the first non-empty bucket of a map, or 0.
fn map_first_item(e: &Engine, map: u32) -> u32 {
    let buckets = e.mem.u32(map + 4);
    let table = e.mem.u32(map + 8);
    for index in 0..buckets {
        let item = e.mem.u32(table.wrapping_add(index * 4));
        if item != 0 {
            return item;
        }
    }
    0
}

/// `GetNext` on a map: the item's key and value, moving `position` on.
fn map_next(e: &mut Engine, map: u32, position: &mut u32) -> (u32, u32) {
    let current = *position;
    e.with_stack(12, |e, slots| {
        e.mem.set_u32(slots.addr(), current);
        e.call(
            MAP_GET_NEXT,
            &args![map, slots.addr(), slots.addr() + 4, slots.addr() + 8],
        );
        *position = e.mem.u32(slots.addr());
        (e.mem.u32(slots.addr() + 4), e.mem.u32(slots.addr() + 8))
    })
}

/// `GetAt` on a map: whether the key is present, and the value afterwards.
fn map_get(e: &mut Engine, map: u32, key: u32, initial: u32) -> (bool, u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), initial);
        let found = e.call(MAP_GET_VALUE, &args![map, key, slot.addr()]).bool();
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

/// Queues a message of type `kind` with the three words and the default vector.
fn queue_plain(e: &mut Engine, this: Ptr<BSAudioManager>, kind: u32, a: u32, b: u32, c: u32) {
    let (x, y, z) = default_message_vector(e);
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, kind, a, b, c, 0, x, y, z)
    );
}

/// The low word of the `float * 1000` truncated by an inline `FISTP`.
fn scaled_milliseconds_inline(e: &Engine, seconds: f32) -> u32 {
    let scale = e.mem.f64(MILLISECOND_SCALE);
    let scaled = f64::from(seconds) * scale;
    let [a, b, c, d, ..] = fistp_chop64(scaled).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

/// The `float * 1000` converted through `_ftol2` (`00ec62c0`).
fn scaled_milliseconds_ftol(e: &mut Engine, seconds: f32) -> u32 {
    let scale = e.mem.f64(MILLISECOND_SCALE);
    let scaled = f64::from(seconds) * scale;
    e.call(FTOL2, &args![scaled]).u32()
}

/// Appends `message` to the message list `iMessageListIndex` selects.
fn append_message(e: &mut Engine, this: Ptr<BSAudioManager>, message: Ptr<BSSoundMessage>) {
    let index = e.get(this, BSAudioManager::iMessageListIndex);
    let list = this.addr() + 0x0c + index.wrapping_mul(0x0c);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), message.addr());
        e.call(LIST_APPEND_POINTER, &args![list, slot.addr()]);
    });
}

/// The shared tail of `SuspendAudioThread` and `StopAudioThread`.
fn wait_for_thread_semaphore(e: &mut Engine, thread: u32) {
    let handle = e.mem.u32(thread + 0x40);
    e.call(IMPORT_WAIT_FOR_SINGLE_OBJECT, &args![handle, u32::MAX]);
    e.call(IMPORT_INTERLOCKED_DECREMENT, &args![thread + 0x3c]);
}

/// Clamps a distance the way `SetVoiceState` does for the debug record.
fn clamp_distance(e: &Engine, distance: f32) -> f32 {
    let limit = e.mem.f64(HUGE_DISTANCE_LIMIT);
    if f64::from(distance) > limit {
        x87_quiet(e.global::<f32>(HUGE_DISTANCE_REPLACEMENT))
    } else {
        x87_quiet(distance)
    }
}

/// The debug-record fill of `SetVoiceState`.
fn fill_debug_record(e: &mut Engine, record: Ptr<BSDebugSoundInfo>, sound: u32) {
    e.call(MEMSET, &args![record.addr(), 0, 0x23c]);
    let buffer = record.addr() + 0x10c;
    if e.get(record, BSDebugSoundInfo::pFileName) != buffer {
        e.set(record, BSDebugSoundInfo::pFileName, buffer);
    }
    let name_pointer = e.get(record, BSDebugSoundInfo::pFileName);
    if sound.wrapping_add(SOUND_FILENAME) != 0 {
        e.call(
            STRCPY_S,
            &args![name_pointer, 0x104, sound.wrapping_add(SOUND_FILENAME)],
        );
    } else {
        e.call(STRCPY_S, &args![name_pointer, 0x104, NOT_TES_SOUND_TEXT]);
    }
    let positioned = e.call(SOUND_IS_EMITTER_SOUND, &args![sound]).bool()
        || e.call(SOUND_HAS_EMITTER, &args![sound]).bool();
    if positioned {
        let distance = clamp_distance(e, e.mem.f32(sound + SOUND_DISTANCE_TO_LISTENER));
        e.set(record, BSDebugSoundInfo::distanceToListener, distance);
        let x = e.with_stack(12, |e, out| {
            let position = e
                .vcall(sound, SOUND_SLOT_GET_EMITTER_POSITION, &args![out.addr()])
                .u32();
            x87_quiet(e.mem.f32(position))
        });
        e.set(record, BSDebugSoundInfo::locationX, x);
        let y = e.with_stack(12, |e, out| {
            let position = e
                .vcall(sound, SOUND_SLOT_GET_EMITTER_POSITION, &args![out.addr()])
                .u32();
            x87_quiet(e.mem.f32(position + 4))
        });
        e.set(record, BSDebugSoundInfo::locationY, y);
        let minimum = clamp_distance(e, e.mem.f32(sound + SOUND_MIN_DISTANCE));
        e.set(record, BSDebugSoundInfo::fRadiusMin, minimum);
        let maximum = clamp_distance(e, e.mem.f32(sound + SOUND_MAX_DISTANCE));
        e.set(record, BSDebugSoundInfo::fRadiusMax, maximum);
    } else {
        e.set(record, BSDebugSoundInfo::distanceToListener, 0.0);
        e.set(record, BSDebugSoundInfo::locationX, 0.0);
        e.set(record, BSDebugSoundInfo::locationY, 0.0);
        e.set(record, BSDebugSoundInfo::fRadiusMin, 0.0);
        e.set(record, BSDebugSoundInfo::fRadiusMax, 0.0);
    }
    let static_attenuation = u32::from(e.mem.u16(sound + SOUND_STATIC_ATTENUATION));
    e.set(
        record,
        BSDebugSoundInfo::iStaticAttenuation,
        static_attenuation,
    );
    let system_attenuation = u32::from(e.mem.u16(sound + SOUND_SYSTEM_ATTENUATION));
    e.set(
        record,
        BSDebugSoundInfo::iSystemAttenuation,
        system_attenuation,
    );
    let distance_attenuation = u32::from(e.mem.u16(sound + SOUND_DISTANCE_ATTENUATION));
    e.set(
        record,
        BSDebugSoundInfo::iDistanceAttenuation,
        distance_attenuation,
    );
}

/// Copies the debug record at `record` into a temporary, assigns it to the debug part of
/// `target` and destroys the temporary.
fn assign_debug_record(e: &mut Engine, target: u32, record: Ptr<BSDebugSoundInfo>) {
    let bytes = e.mem.bytes(record.addr(), 0x23c);
    e.with_stack(0x23c, |e, copy| {
        e.mem.write(copy.addr(), &bytes);
        e.call(DEBUG_SOUND_INFO_ASSIGN, &args![target + 0x18, copy.addr()]);
        e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &args![copy.addr()]);
    });
}

/// The volume a sound of type mask `flags` plays at.
fn volume_for(e: &mut Engine, this: Ptr<BSAudioManager>, volume: f32, flags: u32) -> f32 {
    let master = f64::from(e.get(this, BSAudioManager::fMasterVolume));
    let master_secondary = f64::from(e.get(this, BSAudioManager::fMasterSecondaryVolume));
    let multiplier = f64::from(e.global::<f32>(MASTER_VOLUME_MULT));
    let scaled =
        crate::native::to_float((master * master_secondary) * multiplier * f64::from(volume));
    let category = |e: &Engine,
                    volume_field: engine_core::Field<BSAudioManager, f32>,
                    secondary: engine_core::Field<BSAudioManager, f32>| {
        (
            f64::from(e.get(this, volume_field)),
            f64::from(e.get(this, secondary)),
        )
    };
    if flags & 0x80_0000 != 0 {
        let (music, music_secondary) = category(
            e,
            BSAudioManager::fMusicVolume,
            BSAudioManager::fMusicSecondaryVolume,
        );
        return crate::native::to_float(f64::from(scaled) * music * music_secondary);
    }
    let (category_volume, category_secondary) = if flags & 8 != 0 {
        category(
            e,
            BSAudioManager::fFootVolume,
            BSAudioManager::fFootSecondaryVolume,
        )
    } else if flags & 4 != 0 {
        category(
            e,
            BSAudioManager::fVoiceVolume,
            BSAudioManager::fVoiceSecondaryVolume,
        )
    } else if flags & 0x800 != 0 {
        category(
            e,
            BSAudioManager::fMusicVolume,
            BSAudioManager::fMusicSecondaryVolume,
        )
    } else if flags & 0x10_0000 != 0 {
        category(
            e,
            BSAudioManager::fRadioVolume,
            BSAudioManager::fRadioSecondaryVolume,
        )
    } else {
        category(
            e,
            BSAudioManager::fEffectsVolume,
            BSAudioManager::fEffectsSecondaryVolume,
        )
    };
    crate::native::to_float(category_volume * category_secondary * f64::from(scaled))
}

/// The common part of `FreeMessage` and `FreeQueueMessage`.
fn free_message_to(e: &mut Engine, stack: u32, message: Ptr<BSSoundMessage>) {
    let message_address = message.addr();
    let (x, y, z) = default_message_vector(e);
    e.with_stack(4, |e, held| {
        e.call(
            SMART_POINTER_ASSIGN,
            &args![held.addr(), message_address + 0x10],
        );
        let object = e.mem.u32(held.addr());
        if object != 0 {
            e.with_stack(4, |e, empty| {
                e.call(
                    SMART_POINTER_ASSIGN,
                    &args![message_address + 0x10, empty.addr()],
                );
                e.call(SMART_POINTER_DESTRUCTOR, &args![empty.addr()]);
            });
            e.call(RELEASE_MESSAGE_POINTER, &args![object]);
            e.call(SMART_POINTER_SET, &args![held.addr(), 0]);
        }
        e.set(message, BSSoundMessage::msg, 0);
        e.set(message, BSSoundMessage::iID, 0);
        e.set(message, BSSoundMessage::iData, 0);
        e.set(message, BSSoundMessage::pData, 0);
        e.with_stack(4, |e, empty| {
            e.call(
                SMART_POINTER_ASSIGN,
                &args![message_address + 0x10, empty.addr()],
            );
        });
        e.set(message, BSSoundMessage::vector3_x, x87_quiet(x));
        e.set(message, BSSoundMessage::vector3_y, x87_quiet(y));
        e.set(message, BSSoundMessage::vector3_z, x87_quiet(z));
        e.call(MESSAGE_STACK_PUSH, &args![stack, message_address]);
        let remaining = e.mem.u32(held.addr());
        drop_reference(e, remaining);
    });
}

/// The shared opening of `Precache` and `Precache_ov2`.
fn precache_callback(
    e: &mut Engine,
    callback_offset: u32,
    name: u32,
    flags: u32,
    body: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let callback = e.mem.u32(audio + callback_offset);
    if e.mem.u8(audio + AUDIO_ENABLED) == 0 || callback == 0 {
        return;
    }
    e.with_stack(0x108 + 8, |e, block| {
        let buffer = block.addr();
        let flags_slot = buffer + 0x108;
        let extra_slot = buffer + 0x10c;
        e.mem.set_u32(flags_slot, flags);
        e.mem.set_u32(extra_slot, 0);
        if e.call(callback, &args![name, buffer, flags_slot, extra_slot])
            .bool()
        {
            let flags = e.mem.u32(flags_slot);
            let extra = e.mem.u32(extra_slot);
            body(e, buffer, flags, extra);
        }
    });
}

/// Releases a followed object the way `00adea90` does.
fn release_followed_object(e: &mut Engine, slot: u32, object: u32) {
    if object != 0 {
        add_reference(e, object);
        e.call(RELEASE_MESSAGE_POINTER, &args![object]);
        e.call(SMART_POINTER_SET, &args![slot, 0]);
        drop_reference(e, object);
    }
}

// ---------------------------------------------------------------------------
// The manager singleton, construction and teardown.

// Typed from 00ad9060
/// `BSAudioManager::QInstance` (Xbox PDB): the manager singleton. The first call runs the
/// constructor on the static object and registers its destruction with `atexit`.
pub fn bs_audio_manager_q_instance(e: &mut Engine) -> Ptr<BSAudioManager> {
    let guard = e.mem.u32(MANAGER_BUILT_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(MANAGER_BUILT_GUARD, guard | 1);
        typed_call!(
            FAMILY,
            0x00ad_90e0,
            fn_00ad90e0(e, Ptr::new(MANAGER_OBJECT))
        );
        e.call(ATEXIT, &args![MANAGER_EXIT_THUNK]);
    }
    Ptr::new(MANAGER_OBJECT)
}

// Typed from 00ad90e0
/// The `BSAudioManager` constructor (unnamed in the engine map): the vtable, the two message
/// lists, the three message stacks, the four maps and the lists, the critical sections, and
/// the zeroed state; `iDelayTimerDelta` takes `GetTickCount`. Returns `this`.
pub fn fn_00ad90e0(e: &mut Engine, this: Ptr<BSAudioManager>) -> Ptr<BSAudioManager> {
    let base = this.addr();
    e.mem.set_u32(base, MANAGER_VTABLE);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            base + 0x0c,
            0x0c,
            2,
            MESSAGE_LIST_CONSTRUCTOR,
            MESSAGE_LIST_DESTRUCTOR
        ],
    );
    e.call(MESSAGE_STACK_CONSTRUCTOR, &args![base + 0x24]);
    e.call(MESSAGE_STACK_CONSTRUCTOR, &args![base + 0x34]);
    e.call(MESSAGE_STACK_CONSTRUCTOR, &args![base + 0x44]);
    e.call(MAP_CONSTRUCTOR_SOUND_LIST, &args![base + 0x54, 0x25]);
    e.mem.set_u32(base + 0x54, SOUND_MAP_VTABLE);
    e.call(MAP_CONSTRUCTOR_SOUND_STATES, &args![base + 0x64, 0x25]);
    e.mem.set_u32(base + 0x64, STATE_MAP_VTABLE);
    e.call(MAP_CONSTRUCTOR_SOUND_STATES, &args![base + 0x74, 0x25]);
    e.mem.set_u32(base + 0x74, STATE_MAP_VTABLE);
    e.call(MAP_CONSTRUCTOR_MOVING_REFERENCES, &args![base + 0x84, 0x25]);
    e.mem.set_u32(base + 0x84, REFERENCE_MAP_VTABLE);
    // CachedSoundList: an empty NiTPointerList.
    let cached = this.at(BSAudioManager::CachedSoundList);
    e.set(cached, NiTPointerList::m_uiCount, 0);
    e.set(cached, NiTPointerList::m_pkHead, 0);
    e.set(cached, NiTPointerList::m_pkTail, 0);
    for section in [0xac, 0xc4, 0xdc, 0xf4, 0x10c] {
        e.call(IMPORT_INITIALIZE_CRITICAL_SECTION, &args![base + section]);
    }
    // CacheLoadTaskList: an empty NiTPointerList.
    let tasks = this.at(BSAudioManager::CacheLoadTaskList);
    e.set(tasks, NiTPointerList::m_uiCount, 0);
    e.set(tasks, NiTPointerList::m_pkHead, 0);
    e.set(tasks, NiTPointerList::m_pkTail, 0);
    e.set(this, BSAudioManager::dwAudioThreadID, 0);
    for volume in [
        BSAudioManager::fMasterVolume,
        BSAudioManager::fFootVolume,
        BSAudioManager::fVoiceVolume,
        BSAudioManager::fEffectsVolume,
        BSAudioManager::fMusicVolume,
        BSAudioManager::fRadioVolume,
        BSAudioManager::fMasterSecondaryVolume,
        BSAudioManager::fFootSecondaryVolume,
        BSAudioManager::fVoiceSecondaryVolume,
        BSAudioManager::fEffectsSecondaryVolume,
        BSAudioManager::fMusicSecondaryVolume,
        BSAudioManager::fRadioSecondaryVolume,
    ] {
        e.set(this, volume, 0.0);
    }
    e.set(this, BSAudioManager::bPrecacheCompleted, false);
    e.set(this, BSAudioManager::iWeatherFlags, 0);
    e.set(this, BSAudioManager::iNextID, 1);
    e.set(this, BSAudioManager::iMessageListIndex, 0);
    e.set(this, BSAudioManager::iMessageProcessingListIndex, 1);
    e.set(this, BSAudioManager::iCurrentCachSize, 0);
    e.set(this, BSAudioManager::pUpdateThread, 0);
    e.set(this, BSAudioManager::iMuteMask, 0);
    e.set(this, BSAudioManager::bListenerMoved, false);
    e.set(this, BSAudioManager::iWeatherFlags, 0);
    e.set(this, BSAudioManager::fCurrentGamehour, 0.0);
    let ticks = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    e.set(this, BSAudioManager::iDelayTimerDelta, ticks);
    e.set(this, BSAudioManager::bDialogueFade, false);
    e.set(this, BSAudioManager::bListenerUnderwater, false);
    this
}

// Typed from 00ad93f0
/// The `BSAudioManager` destructor body (unnamed in the engine map): the vtable, the lists
/// emptied, the critical sections deleted, the four maps cleared and their tables freed, the
/// three message stacks emptied and the two message lists destroyed.
pub fn fn_00ad93f0(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let base = this.addr();
    e.mem.set_u32(base, MANAGER_VTABLE);
    e.call(LIST_CLEAR, &args![base + 0x124]);
    for section in [0x10c, 0xf4, 0xdc, 0xc4, 0xac] {
        e.call(IMPORT_DELETE_CRITICAL_SECTION, &args![base + section]);
    }
    e.call(LIST_CLEAR, &args![base + 0x94]);
    // Each map: the derived vtable, a clear, the base vtable, a clear and the table freed.
    for (map, derived, base_vtable) in [
        (base + 0x84, REFERENCE_MAP_VTABLE, REFERENCE_MAP_BASE_VTABLE),
        (base + 0x74, STATE_MAP_VTABLE, STATE_MAP_BASE_VTABLE),
        (base + 0x64, STATE_MAP_VTABLE, STATE_MAP_BASE_VTABLE),
        (base + 0x54, SOUND_MAP_VTABLE, SOUND_MAP_BASE_VTABLE),
    ] {
        e.mem.set_u32(map, derived);
        e.call(MAP_CLEAR, &args![map]);
        e.mem.set_u32(map, base_vtable);
        e.call(MAP_CLEAR, &args![map]);
        let table = e.mem.u32(map + 8);
        e.call(FREE_TABLE, &args![table]);
    }
    e.call(MESSAGE_STACK_DESTRUCTOR, &args![base + 0x44]);
    e.call(MESSAGE_STACK_DESTRUCTOR, &args![base + 0x34]);
    e.call(MESSAGE_STACK_DESTRUCTOR, &args![base + 0x24]);
    e.call(
        VECTOR_DESTRUCTOR_ITERATOR,
        &args![base + 0x0c, 0x0c, 2, MESSAGE_LIST_DESTRUCTOR],
    );
}

// Typed from 00ad9640
/// `BSAudioManager::Initialize` (Xbox PDB): with the audio setting on, the pause list
/// allocated and cleared, the volumes set, the free-message and free-queue stacks filled
/// with 0x100 messages each, and the audio thread object constructed.
pub fn bs_audio_manager_initialize(e: &mut Engine, this: Ptr<BSAudioManager>) {
    if e.mem.u8(AUDIO_ENABLED_SETTING) == 0 {
        return;
    }
    e.set(this, BSAudioManager::iWeatherFlags, 0);
    e.set(this, BSAudioManager::iPauseListSize, 8);
    let entries = e.get(this, BSAudioManager::iPauseListSize);
    let bytes = u64::from(entries) * 8;
    let [a, b, c, d, _, _, _, _] = bytes.to_le_bytes();
    let size = if bytes >> 32 != 0 {
        u32::MAX
    } else {
        u32::from_le_bytes([a, b, c, d])
    };
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.set(this, BSAudioManager::pPauseEntries, block);
    let entries = e.get(this, BSAudioManager::iPauseListSize);
    e.call(MEMSET, &args![block, 0, entries << 3]);
    typed_call!(FAMILY, 0x00ad_9da0, fn_00ad9da0(e, this));
    for _ in 0..0x100 {
        let raw = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x20]).u32();
        let message = if raw != 0 {
            e.call(MESSAGE_CONSTRUCTOR, &args![raw]).u32()
        } else {
            0
        };
        e.call(MESSAGE_STACK_PUSH, &args![this.addr() + 0x24, message]);
    }
    e.set(
        this.at(BSAudioManager::FreeMessages),
        AudioMessageStack::bBottomless,
        true,
    );
    for _ in 0..0x100 {
        let raw = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x20]).u32();
        let message = if raw != 0 {
            e.call(MESSAGE_CONSTRUCTOR, &args![raw]).u32()
        } else {
            0
        };
        e.call(MESSAGE_STACK_PUSH, &args![this.addr() + 0x34, message]);
    }
    e.set(
        this.at(BSAudioManager::FreeQueueMessages),
        AudioMessageStack::bBottomless,
        true,
    );
    e.set(
        this.at(BSAudioManager::GarbageMessages),
        AudioMessageStack::bBottomless,
        false,
    );
    let raw = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x4c]).u32();
    let thread = if raw != 0 {
        e.call(THREAD_CONSTRUCTOR, &args![raw]).u32()
    } else {
        0
    };
    e.set(this, BSAudioManager::pUpdateThread, thread);
}

// Typed from 00ad9870
/// `BSAudioManager::Shutdown` (Xbox PDB): the message lists emptied, the audio thread
/// deleted, every sound removed, the moving references cleared, the state records deleted,
/// the cache flushed and the pause list freed.
pub fn bs_audio_manager_shutdown(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + 6) == 0 {
        for _ in 0..3 {
            typed_call!(FAMILY, 0x00ad_a1d0, bs_audio_manager_update(e, this, 0));
        }
    }
    for list in [this.addr() + 0x0c, this.addr() + 0x18] {
        while e.mem.u32(list + 8) != 0 {
            let message = e.call(LIST_REMOVE_HEAD, &args![list]).u32();
            destroy_object(e, MESSAGE_DESTRUCTOR, message);
        }
    }
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread != 0 {
        // The scalar deleting destructor, first slot, with the delete flag.
        e.vcall(thread, 0, &args![1]);
        e.set(this, BSAudioManager::pUpdateThread, 0);
    }
    // Every sound: removed from the list, its voice state cleared, deleted.
    let sounds = this.at(BSAudioManager::SoundList);
    let mut position = map_first_item(e, sounds.addr());
    while position != 0 {
        let (_key, sound) = map_next(e, sounds.addr(), &mut position);
        let id = e.mem.u32(sound + SOUND_ID);
        e.call(MAP_REMOVE, &args![sounds.addr(), id]);
        let id = e.mem.u32(sound + SOUND_ID);
        typed_call!(
            FAMILY,
            0x00ad_a5d0,
            bs_audio_manager_set_voice_state(e, this, id, Ptr::NULL)
        );
        if sound != 0 {
            e.vcall(sound, 0, &args![1]);
        }
    }
    e.call(MAP_CLEAR, &args![this.addr() + 0x84]);
    // Every pending state update, with the record it replaces.
    let updates = this.at(BSAudioManager::StateUpdateMap);
    let states = this.at(BSAudioManager::SoundStateMap);
    let mut position = map_first_item(e, updates.addr());
    let mut old = 0;
    while position != 0 {
        let (key, update) = map_next(e, updates.addr(), &mut position);
        loop {
            let (found, record) = map_get(e, states.addr(), key, old);
            old = record;
            if !found {
                break;
            }
            while e.call(MAP_REMOVE, &args![states.addr(), key]).bool() {}
            destroy_object(e, SOUND_INFO_DESTRUCTOR, old);
        }
        destroy_object(e, SOUND_INFO_DESTRUCTOR, update);
    }
    e.call(MAP_CLEAR, &args![this.addr() + 0x74]);
    let saved = e.mem.u8(CACHE_FLUSH_FLAG);
    e.mem.set_u8(CACHE_FLUSH_FLAG, 0);
    typed_call!(FAMILY, 0x00ad_cd80, fn_00adcd80(e, this, 0));
    e.mem.set_u8(CACHE_FLUSH_FLAG, saved);
    let pause_entries = e.get(this, BSAudioManager::pPauseEntries);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, pause_entries]);
}

// Typed from 00ad9da0
/// Sets the six volumes from the `f...VolumeDefault` settings and the six secondary
/// volumes to 1.0.
pub fn fn_00ad9da0(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let defaults = [
        (0x011f_6e18, BSAudioManager::fMasterVolume),
        (0x011f_6e24, BSAudioManager::fFootVolume),
        (0x011f_6e30, BSAudioManager::fVoiceVolume),
        (0x011f_6e3c, BSAudioManager::fEffectsVolume),
        (0x011f_6e48, BSAudioManager::fMusicVolume),
        (0x011f_6e54, BSAudioManager::fRadioVolume),
    ];
    for (setting, field) in defaults {
        let value = x87_quiet(e.global::<f32>(setting));
        e.set(this, field, value);
    }
    for field in [
        BSAudioManager::fMasterSecondaryVolume,
        BSAudioManager::fFootSecondaryVolume,
        BSAudioManager::fVoiceSecondaryVolume,
        BSAudioManager::fEffectsSecondaryVolume,
        BSAudioManager::fMusicSecondaryVolume,
        BSAudioManager::fRadioSecondaryVolume,
    ] {
        e.set(this, field, 1.0);
    }
}

// ---------------------------------------------------------------------------
// The audio thread.

// Typed from 00ad9f30
/// `BSAudioManager::StartAudioThread` (Xbox PDB): initializes the audio thread when it has
/// no id yet, remembers the id, sets its processor and name, then signals its semaphore.
pub fn bs_audio_manager_start_audio_thread(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread == 0 {
        return;
    }
    if e.mem.u32(thread + 0x24) == 0 {
        e.call(
            THREAD_INITIALIZE,
            &args![thread, 0x8000, AUDIO_THREAD_NAME, 0],
        );
        let id = e.mem.u32(thread + 0x24);
        e.set(this, BSAudioManager::dwAudioThreadID, id);
        let processor = e.global::<u32>(AUDIO_THREAD_PROCESSOR);
        e.call(THREAD_SET_PROCESSOR, &args![thread, processor]);
        e.call(THREAD_SET_NAME, &args![thread, AUDIO_THREAD_NAME]);
        let id = e.mem.u32(thread + 0x24);
        e.call(SET_THREAD_NAME, &args![id, AUDIO_THREAD_NAME]);
    }
    e.call(THREAD_SEMAPHORE_SIGNAL, &args![thread]);
}

// Typed from 00ada020
/// `BSAudioManager::SuspendAudioThread` (Xbox PDB): signals the thread, queues the suspend
/// message (0x35) and waits for its acknowledgement.
pub fn bs_audio_manager_suspend_audio_thread(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread != 0 {
        e.call(THREAD_SEMAPHORE_SIGNAL, &args![thread]);
    }
    queue_plain(e, this, 0x35, 0, 0, 0);
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread != 0 {
        wait_for_thread_semaphore(e, thread);
    }
}

// Typed from 00ada0f0
/// `BSAudioManager::StopAudioThread` (Xbox PDB): like the suspend with the stop message
/// (0x34), and afterwards the thread is finished.
pub fn bs_audio_manager_stop_audio_thread(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread != 0 {
        e.call(THREAD_SEMAPHORE_SIGNAL, &args![thread]);
    }
    queue_plain(e, this, 0x34, 0, 0, 0);
    let thread = e.get(this, BSAudioManager::pUpdateThread);
    if thread != 0 {
        wait_for_thread_semaphore(e, thread);
        let thread = e.get(this, BSAudioManager::pUpdateThread);
        e.call(THREAD_FINISH, &args![thread]);
    }
}

// ---------------------------------------------------------------------------
// Update and the sound-state map.

// Typed from 00ada1d0
/// `BSAudioManager::Update` (Xbox PDB): precaches ten interface sounds the first time,
/// then syncs the voice states and, without a separate audio thread, runs `Process`.
pub fn bs_audio_manager_update(e: &mut Engine, this: Ptr<BSAudioManager>, _unused_1: u32) {
    if !e.get(this, BSAudioManager::bPrecacheCompleted) {
        let audio = e.global::<u32>(AUDIO_GLOBAL);
        for (name, flags) in PRECACHED_INTERFACE_SOUNDS {
            typed_call!(
                FAMILY,
                0x00ad_7fa0,
                super::bsaudio::bs_audio_precache(e, Ptr::new(audio), Ptr::new(name), flags)
            );
        }
        e.set(this, BSAudioManager::bPrecacheCompleted, true);
    }
    typed_call!(
        FAMILY,
        0x00ad_a330,
        bs_audio_manager_synch_voice_states(e, this)
    );
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + 6) == 0 {
        let manager = typed_call!(FAMILY, 0x00ad_9060, bs_audio_manager_q_instance(e));
        typed_call!(FAMILY, 0x00ad_dc00, bs_audio_manager_process(e, manager));
    }
}

// Typed from 00ada300
/// Stores the weather flags and the game hour (unnamed in the engine map).
pub fn fn_00ada300(e: &mut Engine, this: Ptr<BSAudioManager>, game_hour: f32, weather_flags: u32) {
    e.set(this, BSAudioManager::iWeatherFlags, weather_flags);
    e.set(this, BSAudioManager::fCurrentGamehour, x87_quiet(game_hour));
}

// Typed from 00ada330
/// `BSAudioManager::SynchVoiceStates` (Xbox PDB): under the state critical section, the
/// pending updates replace the state records (or are deleted when their id is 0), and the
/// pending map is cleared.
pub fn bs_audio_manager_synch_voice_states(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    if e.get(
        this.at(BSAudioManager::StateUpdateMap),
        NiTPointerMap::m_uiCount,
    ) != 0
    {
        let updates = this.at(BSAudioManager::StateUpdateMap);
        let states = this.at(BSAudioManager::SoundStateMap);
        let mut position = map_first_item(e, updates.addr());
        let mut old = 0;
        while position != 0 {
            let (key, update) = map_next(e, updates.addr(), &mut position);
            let (found, record) = map_get(e, states.addr(), key, old);
            old = record;
            if found {
                while e.call(MAP_REMOVE, &args![states.addr(), key]).bool() {}
                destroy_object(e, SOUND_INFO_DESTRUCTOR, old);
            }
            if e.mem.u32(update) != 0 {
                e.call(MAP_SET_VALUE, &args![states.addr(), key, update]);
            } else {
                destroy_object(e, SOUND_INFO_DESTRUCTOR, update);
            }
        }
        e.call(MAP_CLEAR, &args![updates.addr()]);
    }
    leave_section(e, section);
}

// Typed from 00ada5d0
/// `BSAudioManager::SetVoiceState` (Xbox PDB): records the state of `sound` under `id` in
/// the pending-update map, building a local `BSSoundInfo` (and a debug record when the
/// debug setting is on).
pub fn bs_audio_manager_set_voice_state(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    sound: Ptr,
) {
    let sound = sound.addr();
    in_audio_context(e, |e| {
        // The game's frame: the working record, two debug records, the temporary
        // built from the sound and a copy slot.
        e.with_stack(0xb5c, |e, frame| {
            let info = frame.addr();
            let debug_a = Ptr::<BSDebugSoundInfo>::new(info + 0x254);
            let debug_b = info + 0x490;
            let temporary = info + 0x6cc;
            e.call(SOUND_INFO_CONSTRUCTOR, &args![info]);
            e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &args![debug_a.addr()]);
            e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &args![debug_b]);
            let debug = e.mem.u8(AUDIO_DEBUG_INFORMATION_SETTING) != 0;
            if sound != 0 {
                let duration = e.mem.u32(sound + SOUND_DURATION);
                let sound_type = e.mem.u32(sound + SOUND_TYPE_FLAGS);
                let sound_id = e.mem.u32(sound + SOUND_ID);
                let volume = e.vcall(sound, SOUND_SLOT_GET_VOLUME, &args![]).f32();
                let playing = e.vcall(sound, SOUND_SLOT_IS_PLAYING, &args![]).u8();
                e.call(DEBUG_SOUND_INFO_CONSTRUCTOR, &args![temporary + 0x18]);
                e.mem.set_u32(temporary, sound_id);
                e.mem.set_f32(temporary + 4, 1.0);
                e.mem.set_f32(temporary + 8, volume);
                e.mem.set_u32(temporary + 0xc, sound_type);
                e.mem.set_u32(temporary + 0x10, duration);
                e.mem.set_u8(temporary + 0x14, playing);
                e.call(SOUND_INFO_ASSIGN, &args![info, temporary]);
                e.call(SOUND_INFO_DESTRUCTOR, &args![temporary]);
                if debug {
                    fill_debug_record(e, debug_a, sound);
                }
            }
            let section = this.addr() + 0xc4;
            enter_section(e, section);
            let updates = this.at(BSAudioManager::StateUpdateMap);
            let (found, existing) = map_get(e, updates.addr(), id, 0);
            if found {
                if debug {
                    assign_debug_record(e, existing, debug_a);
                }
                let record = Ptr::<BSSoundInfo>::new(existing);
                let source = Ptr::<BSSoundInfo>::new(info);
                let value = e.get(source, BSSoundInfo::iID);
                e.set(record, BSSoundInfo::iID, value);
                let value = x87_quiet(e.get(source, BSSoundInfo::fFrequency));
                e.set(record, BSSoundInfo::fFrequency, value);
                let value = x87_quiet(e.get(source, BSSoundInfo::fVolume));
                e.set(record, BSSoundInfo::fVolume, value);
                let value = e.get(source, BSSoundInfo::uiSoundType);
                e.set(record, BSSoundInfo::uiSoundType, value);
                let value = e.get(source, BSSoundInfo::uiDuration);
                e.set(record, BSSoundInfo::uiDuration, value);
                let value = e.get(source, BSSoundInfo::bIsPlaying);
                e.set(record, BSSoundInfo::bIsPlaying, value);
            } else {
                let raw = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x254]).u32();
                let created = if raw != 0 {
                    e.call(SOUND_INFO_COPY_CONSTRUCTOR, &args![raw, info]).u32()
                } else {
                    0
                };
                if debug {
                    assign_debug_record(e, created, debug_a);
                }
                e.call(MAP_SET_VALUE, &args![updates.addr(), id, created]);
            }
            leave_section(e, section);
            e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &args![debug_b]);
            e.call(DEBUG_SOUND_INFO_DESTRUCTOR, &args![debug_a.addr()]);
            e.call(SOUND_INFO_DESTRUCTOR, &args![info]);
        });
    });
}

// Typed from 00adac30
/// The volume a sound of type mask `flags` plays at (unnamed in the engine map): the master
/// volume, its secondary and the master multiplier, then the category's volume and
/// secondary volume.
pub fn fn_00adac30(e: &mut Engine, this: Ptr<BSAudioManager>, volume: f32, flags: u32) -> f32 {
    volume_for(e, this, volume, flags)
}

// ---------------------------------------------------------------------------
// The message pools and the queue.

// Typed from 00adad60
/// Takes a message from the free-message stack (unnamed in the engine map).
pub fn fn_00adad60(e: &mut Engine, this: Ptr<BSAudioManager>) -> Ptr<BSSoundMessage> {
    e.call(MESSAGE_STACK_POP, &args![this.addr() + 0x24]).ptr()
}

// Typed from 00adad80
/// `BSAudioManager::FreeMessage` (Xbox PDB): clears a message and pushes it on
/// `FreeMessages`.
pub fn bs_audio_manager_free_message(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    free_message_to(e, this.addr() + 0x24, message);
}

// Typed from 00adaf80
/// Takes a message from the free-queue-message stack (unnamed in the engine map).
pub fn fn_00adaf80(e: &mut Engine, this: Ptr<BSAudioManager>) -> Ptr<BSSoundMessage> {
    e.call(MESSAGE_STACK_POP, &args![this.addr() + 0x34]).ptr()
}

// Typed from 00adafa0
/// `BSAudioManager::FreeQueueMessage` (Xbox PDB): the same as `FreeMessage` for the
/// `FreeQueueMessages` stack.
pub fn bs_audio_manager_free_queue_message(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    message: Ptr<BSSoundMessage>,
) {
    free_message_to(e, this.addr() + 0x34, message);
}

// Typed from 00adb1a0
/// Queues a message (unnamed in the engine map): under the message critical section, takes a
/// message from `FreeMessages`, fills it and appends it to the selected message list.
#[allow(clippy::too_many_arguments)]
pub fn fn_00adb1a0(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    kind: u32,
    a: u32,
    b: u32,
    c: u32,
    pointer: u32,
    x: f32,
    y: f32,
    z: f32,
) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + 5) != 0 {
        in_audio_context(e, |e| {
            let section = this.addr() + 0xac;
            enter_section(e, section);
            let message = typed_call!(FAMILY, 0x00ad_ad60, fn_00adad60(e, this));
            if !message.is_null() {
                // The smart-pointer temporary built from the argument.
                e.with_stack(4, |e, temporary| {
                    e.mem.set_u32(temporary.addr(), pointer);
                    add_reference(e, pointer);
                    e.set(message, BSSoundMessage::msg, kind);
                    e.set(message, BSSoundMessage::iID, a);
                    e.set(message, BSSoundMessage::iData, b);
                    e.set(message, BSSoundMessage::pData, c);
                    e.call(
                        SMART_POINTER_ASSIGN,
                        &args![message.addr() + 0x10, temporary.addr()],
                    );
                    e.set(message, BSSoundMessage::vector3_x, x87_quiet(x));
                    e.set(message, BSSoundMessage::vector3_y, x87_quiet(y));
                    e.set(message, BSSoundMessage::vector3_z, x87_quiet(z));
                    let held = e.mem.u32(temporary.addr());
                    drop_reference(e, held);
                });
                append_message(e, this, message);
            }
            leave_section(e, section);
        });
    }
    drop_reference(e, pointer);
}

// Typed from 00adb3e0
/// `BSAudioManager::Play` (Xbox PDB): unless the sound is already playing, queues message
/// 0x2d (when `flag` is set) and message 1. Always true.
pub fn bs_audio_manager_play(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, flag: u8) -> bool {
    if typed_call!(
        FAMILY,
        0x00ad_c910,
        bs_audio_manager_is_playing(e, this, id)
    ) {
        return true;
    }
    if flag != 0 {
        queue_plain(e, this, 0x2d, id, 0, 0);
    }
    queue_plain(e, this, 0x01, id, 0, 0);
    true
}

// Typed from 00adb4e0
/// `BSAudioManager::PlayAfter` (Xbox PDB): unless the sound is already playing, queues
/// message 5 with the time `delay` milliseconds (at most 10000) after `GetTickCount`.
pub fn bs_audio_manager_play_after(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    delay: u32,
    _unused_3: u32,
) -> bool {
    if typed_call!(
        FAMILY,
        0x00ad_c910,
        bs_audio_manager_is_playing(e, this, id)
    ) {
        return true;
    }
    let delay = delay.min(10000);
    let now = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    queue_plain(e, this, 0x05, id, now.wrapping_add(delay), 0);
    true
}

// Typed from 00adb590
/// `BSAudioManager::Pause` (Xbox PDB): queues message 3 for the sound. Returns false.
pub fn bs_audio_manager_pause(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> bool {
    queue_plain(e, this, 0x03, id, 0, 0);
    false
}

// Typed from 00adb610
/// `BSAudioManager::Stop` (Xbox PDB): queues message 4 for the sound. Returns false.
pub fn bs_audio_manager_stop(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> bool {
    queue_plain(e, this, 0x04, id, 0, 0);
    false
}

// Typed from 00adb690
/// `BSAudioManager::StopMovingSounds` (Xbox PDB): queues message 0x29 with the object,
/// `seconds` in milliseconds and the last word.
pub fn bs_audio_manager_stop_moving_sounds(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    object: u32,
    seconds: f32,
    value: u32,
) {
    let (x, y, z) = default_message_vector(e);
    add_reference(e, object);
    let milliseconds = scaled_milliseconds_ftol(e, seconds);
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, 0x29, 0, milliseconds, value, object, x, y, z)
    );
}

// Typed from 00adb720
/// `BSAudioManager::SetStaticAttenuation` (Xbox PDB): queues message 0x21 with the
/// attenuation limited to 10000. Returns false.
pub fn bs_audio_manager_set_static_attenuation(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    attenuation: u16,
) -> bool {
    let attenuation = u32::from(attenuation.min(10000));
    queue_plain(e, this, 0x21, id, attenuation, 0);
    false
}

// Typed from 00adb7c0
/// Queues message 0x13 with `seconds` in milliseconds (unnamed in the engine map).
pub fn fn_00adb7c0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, seconds: f32) -> bool {
    let milliseconds = scaled_milliseconds_ftol(e, seconds);
    queue_plain(e, this, 0x13, id, milliseconds, 0);
    false
}

// Typed from 00adb850
/// `BSAudioManager::SetModFrequency` (Xbox PDB): queues message 0x42 with the value times
/// 1000.
pub fn bs_audio_manager_set_mod_frequency(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    value: f32,
) -> bool {
    let scaled = scaled_milliseconds_ftol(e, value);
    queue_plain(e, this, 0x42, id, scaled, 0);
    false
}

// Typed from 00adb8e0
/// Queues message 0x14 with a byte (unnamed in the engine map). Returns false.
pub fn fn_00adb8e0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, flag: u8) -> bool {
    queue_plain(e, this, 0x14, id, u32::from(flag), 0);
    false
}

// Typed from 00adb960
/// Does nothing and returns false (unnamed in the engine map).
pub fn fn_00adb960(
    _e: &mut Engine,
    _this: Ptr<BSAudioManager>,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    false
}

/// Queues a message whose three floats are `x`, `y`, `z`.
fn queue_with_vector(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    kind: u32,
    id: u32,
    (x, y, z): (f32, f32, f32),
) {
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, kind, id, 0, 0, 0, x, y, z)
    );
}

// Typed from 00adb970
/// `BSAudioManager::SetPosition` (Xbox PDB): queues message 0x1e with the coordinates.
pub fn bs_audio_manager_set_position(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    queue_with_vector(e, this, 0x1e, id, (x, y, z));
    false
}

// Typed from 00adb9f0
/// Queues message 0x1f with three floats (unnamed in the engine map).
pub fn fn_00adb9f0(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    queue_with_vector(e, this, 0x1f, id, (x, y, z));
    false
}

// Typed from 00adba70
/// `BSAudioManager::SetMinMax` (Xbox PDB): queues message 0x23 with the minimum and
/// maximum distances times 1000.
pub fn bs_audio_manager_set_min_max(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    minimum: f32,
    maximum: f32,
) {
    let maximum = scaled_milliseconds_inline(e, maximum);
    let minimum = scaled_milliseconds_inline(e, minimum);
    queue_plain(e, this, 0x23, id, minimum, maximum);
}

// Typed from 00adbb30
/// Queues message 0x24 with five 16-bit values, each limited to 100 (unnamed in the engine
/// map): a local message is built and assigned to the pooled one, then the values are
/// stored over its vector words.
#[allow(clippy::too_many_arguments)]
pub fn fn_00adbb30(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    value_0: u16,
    value_1: u16,
    value_2: u16,
    value_3: u16,
    value_4: u16,
) {
    let values = [value_0, value_1, value_2, value_3, value_4].map(|value| value.min(100));
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u8(audio + 5) == 0 {
        return;
    }
    in_audio_context(e, |e| {
        let section = this.addr() + 0xac;
        enter_section(e, section);
        let message = typed_call!(FAMILY, 0x00ad_ad60, fn_00adad60(e, this));
        let (x, y, z) = default_message_vector(e);
        // Locals: the null smart pointer that is assigned into the local message, and
        // the local message itself.
        e.with_stack(4 + 0x20, |e, frame| {
            let pointer_slot = frame.addr();
            let local = frame.addr() + 4;
            e.mem.set_u32(local, 0x24);
            e.mem.set_u32(local + 4, id);
            e.mem.set_u32(local + 8, 0);
            e.mem.set_u32(local + 0xc, 0);
            e.call(SMART_POINTER_ASSIGN, &args![local + 0x10, pointer_slot]);
            e.mem.set_f32(local + 0x14, x87_quiet(x));
            e.mem.set_f32(local + 0x18, x87_quiet(y));
            e.mem.set_f32(local + 0x1c, x87_quiet(z));
            e.call(SMART_POINTER_DESTRUCTOR, &args![pointer_slot]);
            e.call(MESSAGE_ASSIGN, &args![message.addr(), local]);
            e.call(MESSAGE_DESTRUCTOR, &args![local]);
        });
        for (value, index) in values.iter().zip(0u32..) {
            // The curve words overlay the message's vector at 0x14.
            e.mem.set_u16(message.addr() + 0x14 + 2 * index, *value);
        }
        append_message(e, this, message);
        leave_section(e, section);
    });
}

// Typed from 00adbec0
/// Queues message 0x22 with a 16-bit value (unnamed in the engine map).
pub fn fn_00adbec0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, value: u16) {
    queue_plain(e, this, 0x22, id, u32::from(value), 0);
}

// Typed from 00adbf40
/// Does nothing and returns false (unnamed in the engine map).
pub fn fn_00adbf40(
    _e: &mut Engine,
    _this: Ptr<BSAudioManager>,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> bool {
    false
}

// Typed from 00adbf50
/// `BSAudioManager::Release` (Xbox PDB): queues message 0x26. Returns true.
pub fn bs_audio_manager_release(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> bool {
    queue_plain(e, this, 0x26, id, 0, 0);
    true
}

// Typed from 00adbfd0
/// `BSAudioManager::SetCompletionCallback` (Xbox PDB): queues message 0x3a with the first
/// word as the third message word and the second as the second.
pub fn bs_audio_manager_set_completion_callback(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    first: u32,
    second: u32,
) -> bool {
    queue_plain(e, this, 0x3a, id, second, first);
    true
}

// Typed from 00adc050
/// Queues message 0x3b with the two words laid out like `SetCompletionCallback`.
pub fn fn_00adc050(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    first: u32,
    second: u32,
) -> bool {
    queue_plain(e, this, 0x3b, id, second, first);
    true
}

// Typed from 00adc0d0
/// `BSAudioManager::SetVolume` (Xbox PDB): queues message 0x10 with the volume times 1000.
pub fn bs_audio_manager_set_volume(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    volume: f32,
) -> bool {
    let scaled = scaled_milliseconds_ftol(e, volume);
    queue_plain(e, this, 0x10, id, scaled, 0);
    true
}

// Typed from 00adc160
/// `BSAudioManager::VolumeChanged` (Xbox PDB): queues message 0x0e with no data.
pub fn bs_audio_manager_volume_changed(e: &mut Engine, this: Ptr<BSAudioManager>) {
    queue_plain(e, this, 0x0e, 0, 0, 0);
}

// Typed from 00adc1e0
/// `BSAudioManager::SetObjectToFollow` (Xbox PDB): queues message 0x27 with the object as
/// the message's smart pointer.
pub fn bs_audio_manager_set_object_to_follow(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    object: u32,
) {
    let (x, y, z) = default_message_vector(e);
    add_reference(e, object);
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, 0x27, id, 0, 0, object, x, y, z)
    );
}

// Typed from 00adc260
/// Queues message 0x3f with a word (unnamed in the engine map).
pub fn fn_00adc260(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, value: u32) {
    queue_plain(e, this, 0x3f, id, value, 0);
}

// Typed from 00adc2e0
/// Queues message 0x40 with a byte (unnamed in the engine map).
pub fn fn_00adc2e0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, flag: u8) {
    queue_plain(e, this, 0x40, id, u32::from(flag), 0);
}

// Typed from 00adc360
/// `BSAudioManager::SetSynchStartTime` (Xbox PDB): queues message 0x3c with the time in
/// both the second and third word.
pub fn bs_audio_manager_set_synch_start_time(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    time: u32,
) {
    queue_plain(e, this, 0x3c, id, time, time);
}

// Typed from 00adc3e0
/// Queues message 0x3d for the sound (unnamed in the engine map).
pub fn fn_00adc3e0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) {
    queue_plain(e, this, 0x3d, id, 0, 0);
}

// Typed from 00adc460
/// `BSAudioManager::SetPriority` (Xbox PDB): queues message 0x41 with the priority.
pub fn bs_audio_manager_set_priority(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    priority: u32,
) {
    queue_plain(e, this, 0x41, id, priority, 0);
}

// Typed from 00adc4e0
/// Queues message 0x3e with two bytes (unnamed in the engine map).
pub fn fn_00adc4e0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, first: u8, second: u8) {
    queue_plain(e, this, 0x3e, id, u32::from(first), u32::from(second));
}

// Typed from 00adc560
/// `BSAudioManager::FadeOut` (Xbox PDB): queues message 9 with `value` as the third word
/// and `time` as a float.
pub fn bs_audio_manager_fade_out(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    id: u32,
    value: u32,
    time: u32,
) {
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, 0x09, id, 0, value, 0, time as f32, 0.0, 0.0)
    );
}

// Typed from 00adc5f0
/// Queues message 0x0b with a word as the third word (unnamed in the engine map).
pub fn fn_00adc5f0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, value: u32, _unused_3: u32) {
    queue_plain(e, this, 0x0b, id, 0, value);
}

// Typed from 00adc670
/// Unless the sound is already playing, queues messages 7 and 1 and then message 0x0b.
pub fn fn_00adc670(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32, value: u32) {
    if typed_call!(
        FAMILY,
        0x00ad_c910,
        bs_audio_manager_is_playing(e, this, id)
    ) {
        return;
    }
    queue_plain(e, this, 0x07, id, 0, 0);
    queue_plain(e, this, 0x01, id, 0, 0);
    queue_plain(e, this, 0x0b, id, 0, value);
}

// ---------------------------------------------------------------------------
// The sound-state queries.

// Typed from 00adc7d0
/// `BSAudioManager::IsValid` (Xbox PDB): whether the state map has a record for `id` whose
/// own id is `id`.
pub fn bs_audio_manager_is_valid(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> bool {
    let (_found, record) = map_get(e, this.at(BSAudioManager::SoundStateMap).addr(), id, 0);
    record != 0 && e.mem.u32(record) == id
}

// Typed from 00adc830
/// `BSAudioManager::GetDuration` (Xbox PDB): the duration in the sound's state record, 0
/// when there is none, under the state critical section.
pub fn bs_audio_manager_get_duration(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> u32 {
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    let (_found, record) = map_get(e, this.at(BSAudioManager::SoundStateMap).addr(), id, 0);
    leave_section(e, section);
    if record != 0 {
        e.get(Ptr::<BSSoundInfo>::new(record), BSSoundInfo::uiDuration)
    } else {
        0
    }
}

// Typed from 00adc8b0
/// `BSAudioManager::GetVolume` (Xbox PDB): the volume in the sound's state record, 0.0
/// when there is none, under the state critical section.
pub fn bs_audio_manager_get_volume(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> f32 {
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    let (_found, record) = map_get(e, this.at(BSAudioManager::SoundStateMap).addr(), id, 0);
    leave_section(e, section);
    if record != 0 {
        x87_quiet(e.get(Ptr::<BSSoundInfo>::new(record), BSSoundInfo::fVolume))
    } else {
        0.0
    }
}

// Typed from 00adc910
/// `BSAudioManager::IsPlaying` (Xbox PDB): whether the sound's state record says it is
/// playing, under the state critical section.
pub fn bs_audio_manager_is_playing(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> bool {
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    let (found, record) = map_get(e, this.at(BSAudioManager::SoundStateMap).addr(), id, 0);
    let playing = found
        && record != 0
        && e.get(Ptr::<BSSoundInfo>::new(record), BSSoundInfo::bIsPlaying) != 0;
    leave_section(e, section);
    playing
}

// Typed from 00adc9a0
/// The sound type word of the sound's state record, 0 when there is none, under the state
/// critical section.
pub fn fn_00adc9a0(e: &mut Engine, this: Ptr<BSAudioManager>, id: u32) -> u32 {
    let section = this.addr() + 0xc4;
    enter_section(e, section);
    let (found, record) = map_get(e, this.at(BSAudioManager::SoundStateMap).addr(), id, 0);
    let value = if found && record != 0 {
        e.get(Ptr::<BSSoundInfo>::new(record), BSSoundInfo::uiSoundType)
    } else {
        0
    };
    leave_section(e, section);
    value
}

// Typed from 00adca20
/// `BSAudioManager::MuteAllOfType` (Xbox PDB): queues message 0x18 with the third word as
/// the first message word and the first two as the second and third.
pub fn bs_audio_manager_mute_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    first: u32,
    second: u32,
    third: u32,
) {
    queue_plain(e, this, 0x18, third, first, second);
}

// Typed from 00adcaa0
/// Queues message 0x19 with the two words as the second and third message word.
pub fn fn_00adcaa0(e: &mut Engine, this: Ptr<BSAudioManager>, first: u32, second: u32) {
    queue_plain(e, this, 0x19, 0, first, second);
}

// Typed from 00adcb20
/// Queues message 0x1c when `flag` is set and 0x1a otherwise, with `value` as the second
/// message word.
pub fn fn_00adcb20(e: &mut Engine, this: Ptr<BSAudioManager>, value: u32, flag: u8) {
    let kind = if flag != 0 { 0x1c } else { 0x1a };
    queue_plain(e, this, kind, 0, value, 0);
}

// Typed from 00adcc10
/// Queues message 0x1d when `flag` is set and 0x1b otherwise, with `value` as the second
/// message word.
pub fn fn_00adcc10(e: &mut Engine, this: Ptr<BSAudioManager>, value: u32, flag: u8) {
    let kind = if flag != 0 { 0x1d } else { 0x1b };
    queue_plain(e, this, kind, 0, value, 0);
}

// Typed from 00adcd00
/// `BSAudioManager::KillAllOfType` (Xbox PDB): queues message 0x2a with the two words as
/// the second and third message word.
pub fn bs_audio_manager_kill_all_of_type(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    first: u32,
    second: u32,
) {
    queue_plain(e, this, 0x2a, 0, first, second);
}

// ---------------------------------------------------------------------------
// The sound cache.

// Typed from 00adcd80
/// The cache upkeep after a sound has been prepared (unnamed in the engine map): under the
/// cache critical section, a copy of the sound is cached when it fits, and sounds leave the
/// tail until the cache size fits.
pub fn fn_00adcd80(e: &mut Engine, this: Ptr<BSAudioManager>, sound: u32) {
    let section = this.addr() + 0xdc;
    let list = this.addr() + 0x94;
    enter_section(e, section);
    let cache_enabled = e.mem.u8(CACHE_ENABLED_SETTING) != 0;
    if !cache_enabled && (e.mem.u32(list + 8) as i32) > 0 {
        while e.mem.u32(list + 8) != 0 {
            let removed = e.call(LIST_REMOVE_HEAD, &args![list]).u32();
            if removed != 0 {
                e.vcall(removed, SOUND_SLOT_DESTRUCTOR, &args![1]);
            }
        }
        leave_section(e, section);
        return;
    }
    let size_limit = e.mem.u32(MAX_CACHED_SOUND_SIZE_SETTING) << 10;
    if !cache_enabled
        || sound == 0
        || e.mem.u32(sound + SOUND_SIZE) > size_limit
        || e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x10000 != 0
    {
        leave_section(e, section);
        return;
    }
    let mut node = e.mem.u32(list);
    while node != 0 {
        let cached = e.mem.u32(node + 8);
        if e.mem.u32(sound + SOUND_HASH) == e.mem.u32(cached + SOUND_HASH) {
            leave_section(e, section);
            return;
        }
        node = e.mem.u32(node);
    }
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let copy = e
        .vcall(audio, AUDIO_SLOT_CREATE_NEW_GAME_SOUND, &args![0])
        .u32();
    let type_flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
    e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags);
    e.vcall(copy, SOUND_SLOT_COPY, &args![sound, 0]);
    let type_flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
    e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags | 0x8000);
    list_add_head(e, list, copy);
    if e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x2000_0000 == 0 {
        let size = e.mem.u32(copy + SOUND_SIZE);
        let total = e.get(this, BSAudioManager::iCurrentCachSize);
        e.set(
            this,
            BSAudioManager::iCurrentCachSize,
            total.wrapping_add(size),
        );
    }
    let mut round = 0i32;
    loop {
        let limit = e.mem.u32(AUDIO_CACHE_SIZE_SETTING) << 10;
        if e.get(this, BSAudioManager::iCurrentCachSize) <= limit || e.mem.u32(list + 8) == 0 {
            break;
        }
        let item = e.call(LIST_POP_TAIL, &args![list]).u32();
        let protected = item != 0 && {
            let flags = e.mem.u32(item + SOUND_TYPE_FLAGS);
            (flags & 0x2_0000 != 0 || flags & 0x2000_0000 != 0) && round <= 0x1e
        };
        if item != 0 && !protected {
            let size = e.mem.u32(item + SOUND_SIZE);
            let total = e.get(this, BSAudioManager::iCurrentCachSize);
            e.set(
                this,
                BSAudioManager::iCurrentCachSize,
                total.wrapping_sub(size),
            );
            e.vcall(item, SOUND_SLOT_DESTRUCTOR, &args![1]);
        } else if item != 0 {
            list_add_head(e, list, item);
        }
        round += 1;
    }
    leave_section(e, section);
}

// Typed from 00add1e0
/// Takes a sound out of the cache and hands back a fresh copy of it (unnamed in the engine
/// map; probably the PDB's `GetFromCache`, unconfirmed).
pub fn fn_00add1e0(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    sound_hash: u32,
    directory_hash: u32,
    type_flags: u32,
) -> u32 {
    let section = this.addr() + 0xdc;
    let list = this.addr() + 0x94;
    let pick_by_directory = directory_hash != 0 && sound_hash == 0;
    enter_section(e, section);
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let mut node = e.mem.u32(list);
    // The last directory match and the one before it, with their nodes.
    let (mut best_sound, mut best_node) = (0u32, 0u32);
    let (mut other_sound, mut other_node) = (0u32, 0u32);
    while node != 0 {
        let sound = e.mem.u32(node + 8);
        if sound_hash == e.mem.u32(sound + SOUND_HASH) {
            let copy = e
                .vcall(audio, AUDIO_SLOT_CREATE_NEW_GAME_SOUND, &args![0])
                .u32();
            e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags);
            e.vcall(copy, SOUND_SLOT_COPY, &args![sound, 1]);
            e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags);
            list_remove_node(e, list, node);
            if e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x2000_0000 == 0 {
                list_add_head(e, list, sound);
            } else {
                e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &args![1]);
            }
            leave_section(e, section);
            return copy;
        }
        let directory = e.mem.u32(sound + SOUND_DIRECTORY_HASH);
        if directory_hash == directory && directory != 0 {
            if best_sound != 0 && pick_by_directory && e.call(RAND, &args![]).i32() % 3 == 0 {
                other_sound = best_sound;
                other_node = best_node;
            }
            best_sound = sound;
            best_node = node;
        }
        node = e.mem.u32(node);
    }
    if pick_by_directory
        && other_sound != 0
        && best_sound != 0
        && e.call(RAND, &args![]).i32() % 2 == 0
    {
        best_sound = other_sound;
        best_node = other_node;
    }
    let mut copy = 0;
    if best_sound != 0 {
        list_remove_node(e, list, best_node);
        list_add_head(e, list, best_sound);
        copy = e
            .vcall(audio, AUDIO_SLOT_CREATE_NEW_GAME_SOUND, &args![0])
            .u32();
        e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags);
        e.vcall(copy, SOUND_SLOT_COPY, &args![best_sound, 1]);
        e.mem.set_u32(copy + SOUND_TYPE_FLAGS, type_flags);
    }
    leave_section(e, section);
    copy
}

// Typed from 00add480
/// `BSAudioManager::IsInCache` (Xbox PDB): whether a cached sound has the hash `hash`, and
/// with `match_directory` whether one has it as its (non-zero) directory hash. Under the
/// cache critical section.
pub fn bs_audio_manager_is_in_cache(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    hash: u32,
    match_directory: u8,
) -> bool {
    if hash == 0 {
        return false;
    }
    let section = this.addr() + 0xdc;
    enter_section(e, section);
    let mut found = false;
    let mut node = e.mem.u32(this.addr() + 0x94);
    while node != 0 {
        let sound = e.mem.u32(node + 8);
        if sound != 0 {
            if hash == e.mem.u32(sound + SOUND_HASH) {
                found = true;
                break;
            }
            let directory = e.mem.u32(sound + SOUND_DIRECTORY_HASH);
            if match_directory != 0 && hash == directory && directory != 0 {
                found = true;
                break;
            }
        }
        node = e.mem.u32(node);
    }
    leave_section(e, section);
    found
}

// ---------------------------------------------------------------------------
// Precache and the load queue.

// Typed from 00add570
/// `BSAudioManager::Precache` (Xbox PDB): asks the name callback about `name` and precaches
/// what it answers.
pub fn bs_audio_manager_precache(e: &mut Engine, this: Ptr<BSAudioManager>, name: u32, flags: u32) {
    precache_callback(
        e,
        AUDIO_NAME_CALLBACK,
        name,
        flags,
        |e, buffer, _, extra| {
            typed_call!(
                FAMILY,
                0x00ad_d6f0,
                bs_audio_manager_precache_ov3(e, this, buffer, flags, extra)
            );
        },
    );
}

// Typed from 00add630
/// `BSAudioManager::Precache_ov2` (Xbox PDB): like `Precache` through the ID callback; the
/// flags precached are the caller's flags or-ed with the ones the callback wrote back.
pub fn bs_audio_manager_precache_ov2(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    name: u32,
    flags: u32,
) {
    precache_callback(
        e,
        AUDIO_ID_CALLBACK,
        name,
        flags,
        |e, buffer, written, extra| {
            typed_call!(
                FAMILY,
                0x00ad_d6f0,
                bs_audio_manager_precache_ov3(e, this, buffer, flags | written, extra)
            );
        },
    );
}

// Typed from 00add6f0
/// `BSAudioManager::Precache_ov3` (Xbox PDB): creates a sound for `name` unless one with
/// its hash is cached, fills it from the callbacks and queues it for loading.
pub fn bs_audio_manager_precache_ov3(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    name: u32,
    flags: u32,
    extra: u32,
) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if name == 0 || e.mem.u8(audio + AUDIO_ENABLED) == 0 {
        return;
    }
    let id = e.get(this, BSAudioManager::iNextID);
    e.set(this, BSAudioManager::iNextID, id.wrapping_add(1));
    // The id record handed to the settings callback: the id, a byte and a word.
    e.with_stack(12 + 0x104 + 8, |e, block| {
        let record = block.addr();
        let buffer = record + 12;
        let out = buffer + 0x104;
        e.mem.set_u32(record, id);
        e.call(STRCPY_S, &args![buffer, 0x104, name]);
        e.vcall(audio, AUDIO_SLOT_FIX_SOUND_PATH, &args![buffer]);
        let hash = e.call(SOUND_NAME_HASH, &args![buffer]).u32();
        if typed_call!(
            FAMILY,
            0x00ad_d480,
            bs_audio_manager_is_in_cache(e, this, hash, 1)
        ) {
            return;
        }
        let sound = e
            .vcall(audio, AUDIO_SLOT_CREATE_NEW_GAME_SOUND, &args![name])
            .u32();
        e.mem.set_u32(sound + SOUND_ID, id);
        e.mem.set_u32(sound + SOUND_TYPE_FLAGS, flags);
        e.call(SOUND_CALCULATE_HASHES, &args![sound, 0]);
        let settings_callback = e.mem.u32(audio + AUDIO_SETTINGS_CALLBACK);
        e.mem.set_u32(out, 0);
        if settings_callback != 0 {
            e.call(settings_callback, &args![record, extra, out]);
        }
        let loop_callback = e
            .vcall(audio, AUDIO_SLOT_GET_LOOP_POINT_CALLBACK, &args![])
            .u32();
        if loop_callback != 0 {
            e.with_stack(8, |e, points| {
                if e.call(
                    loop_callback,
                    &args![extra, points.addr(), points.addr() + 4],
                )
                .bool()
                {
                    let start = e.mem.u32(points.addr());
                    let end = e.mem.u32(points.addr() + 4);
                    e.mem.set_u32(sound + SOUND_LOOP_START, start);
                    e.mem.set_u32(sound + SOUND_LOOP_END, end);
                }
            });
        }
        let settings = e.mem.u32(out);
        e.mem.set_u32(sound + SOUND_MODIFIER_FLAGS, settings);
        typed_call!(FAMILY, 0x00ad_d960, fn_00add960(e, this, sound));
    });
}

// Typed from 00add960
/// Queues a precached sound for loading (unnamed in the engine map), or deletes it when it
/// can't be loaded.
pub fn fn_00add960(e: &mut Engine, this: Ptr<BSAudioManager>, sound: u32) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let discard = e.mem.u8(audio + AUDIO_ENABLED) == 0
        || e.mem.u8(sound + SOUND_FILENAME) == 0
        || e.mem.u32(sound + SOUND_TYPE_FLAGS) & 0x10000 != 0
        || {
            let hash = e.mem.u32(sound + SOUND_HASH);
            typed_call!(
                FAMILY,
                0x00ad_d480,
                bs_audio_manager_is_in_cache(e, this, hash, 0)
            )
        };
    if discard {
        if sound != 0 {
            e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &args![1]);
        }
        return;
    }
    let section = this.addr() + 0x10c;
    enter_section(e, section);
    let mut queued = false;
    let mut node = e.mem.u32(this.addr() + 0x124);
    while node != 0 {
        // AudioLoadTask +0x30: the sound the task loads.
        let task = e.mem.u32(node + 8);
        let loading = e.mem.u32(task + 0x30);
        if e.mem.u32(loading + SOUND_HASH) == e.mem.u32(sound + SOUND_HASH)
            && e.mem.u32(loading + SOUND_DIRECTORY_HASH) == e.mem.u32(sound + SOUND_DIRECTORY_HASH)
        {
            queued = true;
            break;
        }
        node = e.mem.u32(node);
    }
    if queued {
        leave_section(e, section);
        e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &args![1]);
        return;
    }
    let type_flags = e.mem.u32(sound + SOUND_TYPE_FLAGS);
    e.mem.set_u32(sound + SOUND_TYPE_FLAGS, type_flags | 0x8000);
    let raw = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x38]).u32();
    let task = if raw != 0 {
        e.call(LOAD_TASK_CONSTRUCTOR, &args![raw, sound]).u32()
    } else {
        0
    };
    let state = e.mem.u32(sound + SOUND_STATE_FLAGS);
    e.mem.set_u32(sound + SOUND_STATE_FLAGS, state | 0x1000);
    let queue = e.global::<u32>(LOAD_QUEUE_GLOBAL);
    e.vcall(queue, LOAD_QUEUE_SLOT_ADD, &args![task]);
    list_append_pointer(e, this.addr() + 0x124, task);
    leave_section(e, section);
}

// ---------------------------------------------------------------------------
// Processing messages and sounds.

// Typed from 00addc00
/// `BSAudioManager::Process` (Xbox PDB): the synch timer update and, when the processing
/// critical section is free, the messages and then the sounds.
pub fn bs_audio_manager_process(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    e.call(SYNCH_TIMER_UPDATE, &args![audio + 0x14]);
    let section = this.addr() + 0xf4;
    if e.call(IMPORT_TRY_ENTER_CRITICAL_SECTION, &args![section])
        .u32()
        != 0
    {
        let manager = typed_call!(FAMILY, 0x00ad_9060, bs_audio_manager_q_instance(e));
        typed_call!(
            FAMILY,
            0x00ad_dc70,
            bs_audio_manager_process_messages(e, manager)
        );
        let manager = typed_call!(FAMILY, 0x00ad_9060, bs_audio_manager_q_instance(e));
        typed_call!(FAMILY, 0x00ad_ddd0, fn_00adddd0(e, manager));
        leave_section(e, section);
    }
}

// Typed from 00addc70
/// `BSAudioManager::ProcessMessages` (Xbox PDB): processes the messages of the selected
/// list, then swaps the two list indexes and frees the garbage messages under the message
/// critical section.
pub fn bs_audio_manager_process_messages(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let index = e.get(this, BSAudioManager::iMessageProcessingListIndex);
    let list = this.addr() + 0x0c + index.wrapping_mul(0x0c);
    while e.mem.u32(list + 8) != 0 && e.mem.u32(list) != 0 && e.mem.u32(list + 4) != 0 {
        let message = e.call(LIST_REMOVE_HEAD, &args![list]).u32();
        if e.call(0x00ad_f080, &args![this.addr(), message]).bool() {
            return;
        }
        e.call(MESSAGE_STACK_PUSH, &args![this.addr() + 0x44, message]);
    }
    if e.mem.u32(list + 8) != 0 && (e.mem.u32(list) == 0 || e.mem.u32(list + 4) == 0) {
        e.call(LIST_CLEAR, &args![list]);
    }
    let section = this.addr() + 0xac;
    enter_section(e, section);
    // `(x + 1) % 2` with the compiler's signed remainder.
    let next = ((e
        .get(this, BSAudioManager::iMessageListIndex)
        .wrapping_add(1) as i32)
        % 2) as u32;
    e.set(this, BSAudioManager::iMessageListIndex, next);
    let next = ((next.wrapping_add(1) as i32) % 2) as u32;
    e.set(this, BSAudioManager::iMessageProcessingListIndex, next);
    loop {
        let message = e.call(MESSAGE_STACK_POP, &args![this.addr() + 0x44]).u32();
        if message == 0 {
            break;
        }
        typed_call!(
            FAMILY,
            0x00ad_ad80,
            bs_audio_manager_free_message(e, this, Ptr::new(message))
        );
    }
    leave_section(e, section);
}

// Typed from 00adddd0
/// Updates every sound of the manager (unnamed in the engine map; runs after the messages
/// each `Process`): the elapsed time, the playback speed, and each sound by its state bits,
/// then the moving sounds and the listener's after-update.
pub fn fn_00adddd0(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let previous_delta = e.get(this, BSAudioManager::iDelayTimerDelta);
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    if e.mem.u32(audio + AUDIO_LISTENER) == 0 {
        return;
    }
    let ticks = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
    e.set(
        this,
        BSAudioManager::iDelayTimerDelta,
        ticks.wrapping_sub(previous_delta),
    );
    let mut speed = x87_quiet(e.global::<f32>(TIME_MULTIPLIER));
    if f64::from(speed) < e.mem.f64(MINIMUM_SPEED_DOUBLE) {
        speed = x87_quiet(e.global::<f32>(MINIMUM_SPEED));
    }
    if e.get(this, BSAudioManager::bIgnoreGlobalTimeMultiplier) {
        speed = 1.0;
    }
    // The exe's frame is 0x184 bytes; the moving-reference object slot is at +0x160.
    e.with_stack(0x184, |e, frame| {
        let object_slot = frame.addr() + 0x160;
        let sounds = this.at(BSAudioManager::SoundList);
        let mut position = map_first_item(e, sounds.addr());
        while position != 0 {
            let (_key, sound) = map_next(e, sounds.addr(), &mut position);
            update_sound(e, this, sound, speed, object_slot);
        }
        e.set(this, BSAudioManager::bListenerMoved, false);
        typed_call!(FAMILY, 0x00ad_ea90, fn_00adea90(e, this));
        let listener = e.mem.u32(audio + AUDIO_LISTENER);
        e.vcall(listener, LISTENER_SLOT_AFTER_UPDATE, &args![]);
        let ticks = e.call(IMPORT_GET_TICK_COUNT, &args![]).u32();
        e.set(this, BSAudioManager::iDelayTimerDelta, ticks);
        let held = e.mem.u32(object_slot);
        drop_reference(e, held);
    });
}

/// One sound of `00adddd0`.
fn update_sound(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    sound: u32,
    speed: f32,
    object_slot: u32,
) {
    let state = |e: &Engine| e.mem.u32(sound + SOUND_STATE_FLAGS);
    let kind = |e: &Engine| e.mem.u32(sound + SOUND_TYPE_FLAGS);
    let id = e.mem.u32(sound + SOUND_ID);
    if state(e) & 1 != 0 && state(e) & 0x800 == 0 && state(e) & 0x100 != 0 {
        e.vcall(sound, SOUND_SLOT_PREPARE, &args![]);
        typed_call!(FAMILY, 0x00ad_cd80, fn_00adcd80(e, this, sound));
        if state(e) & 0x800 != 0
            && state(e) & 0x100 != 0
            && e.mem.u32(sound + SOUND_QUEUED_MESSAGES + 8) != 0
        {
            replay_queued_messages(e, this, sound);
        }
    }
    if state(e) & 1 != 0 && state(e) & 0x800 != 0 && state(e) & 0x100 != 0 {
        let hour = x87_quiet(e.get(this, BSAudioManager::fCurrentGamehour));
        let in_range = |e: &mut Engine| e.call(SOUND_RANGE_TEST, &args![sound, 0u32, hour]).bool();
        if state(e) & 0x10000 == 0 {
            if !in_range(e) {
                let flags = state(e);
                e.mem.set_u32(sound + SOUND_STATE_FLAGS, flags | 0x10000);
            }
        } else if in_range(e) {
            let flags = state(e);
            e.mem.set_u32(sound + SOUND_STATE_FLAGS, flags & !0x10000);
        }
        e.vcall(sound, SOUND_SLOT_UPDATE, &args![0]);
    }
    if state(e) & 0x2000 != 0
        && !e.vcall(sound, SOUND_SLOT_IS_PLAYING, &args![]).bool()
        && kind(e) & 0x100 != 0
        && !e.vcall(sound, SOUND_SLOT_IS_PAUSED, &args![]).bool()
        && state(e) & 0x800 != 0
    {
        let flags = state(e);
        e.mem.set_u32(sound + SOUND_STATE_FLAGS, flags | 0x10);
    }
    if state(e) & 0x10 != 0
        && state(e) & 0x200 == 0
        && state(e) & 0x1000 == 0
        && e.mem.u32(sound + SOUND_CLEANUP_DELAY) != 0
    {
        let delay = e.mem.u32(sound + SOUND_CLEANUP_DELAY);
        let elapsed = e.get(this, BSAudioManager::iDelayTimerDelta);
        e.mem
            .set_u32(sound + SOUND_CLEANUP_DELAY, delay.saturating_sub(elapsed));
    }
    if state(e) & 0x10 != 0
        && state(e) & 0x200 == 0
        && state(e) & 0x1000 == 0
        && e.mem.u32(sound + SOUND_CLEANUP_DELAY) == 0
    {
        finish_sound(e, this, sound, id, object_slot);
        return;
    }
    if state(e) & 0x800 != 0 {
        typed_call!(
            FAMILY,
            0x00ad_a5d0,
            bs_audio_manager_set_voice_state(e, this, id, Ptr::new(sound))
        );
    }
    let distance = e.mem.f32(sound + SOUND_DISTANCE_TO_LISTENER);
    let maximum = e.mem.f32(sound + SOUND_MAX_DISTANCE);
    let mut handled = false;
    if (e.call(SOUND_IS_EMITTER_SOUND, &args![sound]).bool()
        || e.call(SOUND_HAS_EMITTER, &args![sound]).bool())
        && kind(e) & 0x100 == 0
        && state(e) & 0x2_0000 == 0
        && e.vcall(sound, SOUND_SLOT_IS_PLAYING, &args![]).bool()
    {
        let attenuated =
            kind(e) & 0x10 != 0 || kind(e) & 0x400_0000 != 0 || kind(e) & 0x200_0000 != 0;
        if attenuated
            && kind(e) & 0x200_0000 == 0
            && f64::from(distance) > f64::from(maximum) * e.mem.f64(RANGE_MARGIN)
        {
            e.vcall(sound, SOUND_SLOT_STOP, &args![]);
            e.vcall(sound, SOUND_SLOT_SET_INAUDIBLE, &args![1]);
            handled = true;
        }
    }
    if !handled
        && state(e) & 0x2_0000 != 0
        && !e.vcall(sound, SOUND_SLOT_IS_PAUSED, &args![]).bool()
        && distance < maximum
    {
        e.vcall(sound, SOUND_SLOT_SET_INAUDIBLE, &args![0]);
        e.vcall(sound, SOUND_SLOT_PLAY, &args![1]);
    }
    let frequency = e.vcall(sound, SOUND_SLOT_GET_FREQUENCY, &args![]).f32();
    let difference = crate::native::to_float(f64::from(speed) - f64::from(frequency));
    let flag_0080 = kind(e) & 0x80 != 0;
    let below = f64::from(difference) < e.mem.f64(ZERO_DOUBLE);
    let magnitude = crate::native::to_float(e.call(FABS, &args![f64::from(difference)]).f64());
    if f64::from(magnitude) > e.mem.f64(FREQUENCY_TOLERANCE)
        && (!flag_0080 || below)
        && state(e) & 0x800 != 0
        && kind(e) & 0x40_0000 == 0
        && kind(e) & 0x10_0000 == 0
        && kind(e) & 0x800 == 0
        && kind(e) & 0x20 == 0
        && kind(e) & 0x20_0000 == 0
    {
        e.vcall(sound, SOUND_SLOT_SET_FREQUENCY, &args![speed]);
    }
}

/// The part of `00adddd0` that replays a sound's queued messages.
fn replay_queued_messages(e: &mut Engine, this: Ptr<BSAudioManager>, sound: u32) {
    let queue = sound + SOUND_QUEUED_MESSAGES;
    e.with_stack(12, |e, local| {
        let list = local.addr();
        e.call(MESSAGE_LIST_CONSTRUCTOR, &args![list]);
        while e.mem.u32(queue + 8) != 0 {
            let message = e.call(LIST_REMOVE_HEAD, &args![queue]).u32();
            let node = e.call(LIST_NEW_NODE, &args![list + 8]).u32();
            e.mem.set_u32(node + 8, message);
            e.call(LIST_ADD_NODE_TAIL, &args![list, node]);
        }
        let mut node = e.mem.u32(list);
        while node != 0 {
            let message = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            if message != 0 && e.mem.u32(message) == 0x1e {
                e.call(0x00ad_f080, &args![this.addr(), message]);
            }
        }
        while e.mem.u32(list + 8) != 0 {
            let message = e.call(LIST_REMOVE_HEAD, &args![list]).u32();
            e.call(0x00ad_f080, &args![this.addr(), message]);
            typed_call!(
                FAMILY,
                0x00ad_afa0,
                bs_audio_manager_free_queue_message(e, this, Ptr::new(message))
            );
        }
        e.call(LIST_CLEAR, &args![list]);
    });
}

/// The end of a finished sound in `00adddd0`.
fn finish_sound(e: &mut Engine, this: Ptr<BSAudioManager>, sound: u32, id: u32, object_slot: u32) {
    e.vcall(sound, SOUND_SLOT_UPDATE, &args![0]);
    let callback = e.mem.u32(sound + SOUND_COMPLETION_CALLBACK);
    if callback != 0 {
        let prepared = u32::from(e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x100 != 0);
        let context = e.mem.u32(sound + SOUND_COMPLETION_CONTEXT);
        e.call(callback, &args![context, prepared]);
    }
    e.call(MAP_REMOVE, &args![this.addr() + 0x54, id]);
    e.call(
        0x00ae_7e60,
        &args![
            this.at(BSAudioManager::MovingRefrList).addr(),
            id,
            object_slot
        ],
    );
    e.call(MAP_REMOVE, &args![this.addr() + 0x84, id]);
    let object = e.mem.u32(object_slot);
    if object != 0 {
        e.call(RELEASE_MESSAGE_POINTER, &args![object]);
        e.call(SMART_POINTER_SET, &args![object_slot, 0]);
    }
    if e.mem.u32(sound + SOUND_QUEUED_MESSAGES + 8) != 0 {
        let queue = sound + SOUND_QUEUED_MESSAGES;
        while e.mem.u32(queue + 8) != 0 {
            let message = e.call(LIST_REMOVE_HEAD, &args![queue]).u32();
            typed_call!(
                FAMILY,
                0x00ad_afa0,
                bs_audio_manager_free_queue_message(e, this, Ptr::new(message))
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00ad_a5d0,
        bs_audio_manager_set_voice_state(e, this, id, Ptr::NULL)
    );
    e.vcall(sound, SOUND_SLOT_DESTRUCTOR, &args![1]);
}

// Typed from 00adea90
/// Moves the sounds that follow an object (unnamed in the engine map; run by `00adddd0`).
pub fn fn_00adea90(e: &mut Engine, this: Ptr<BSAudioManager>) {
    let audio = e.global::<u32>(AUDIO_GLOBAL);
    let listener = e.mem.u32(audio + AUDIO_LISTENER);
    if listener == 0 {
        return;
    }
    e.vcall(listener, LISTENER_SLOT_GET_POSITION, &args![]);
    let moving = this.at(BSAudioManager::MovingRefrList);
    let sounds = this.at(BSAudioManager::SoundList);
    // The exe's frame is 0x104 bytes; the followed-object slot is at +0xc0, the map
    // position at +0xf0 and the key at +0xdc.
    e.with_stack(0x104, |e, frame| {
        let frame = frame.addr();
        let object_slot = frame + 0xc0;
        let (position_slot, key_slot) = (frame + 0xf0, frame + 0xdc);
        let mut position = map_first_item(e, moving.addr());
        while position != 0 {
            e.mem.set_u32(position_slot, position);
            e.call(
                0x00ae_7ee0,
                &args![moving.addr(), position_slot, key_slot, object_slot],
            );
            position = e.mem.u32(position_slot);
            let key = e.mem.u32(key_slot);
            let (_, sound) = map_get(e, sounds.addr(), key, 0);
            let object = e.mem.u32(object_slot);
            let references = if object != 0 {
                e.mem.u32(object + 4)
            } else {
                0
            };
            if sound != 0
                && (e.vcall(sound, SOUND_SLOT_IS_PLAYING, &args![]).bool()
                    || e.mem.u32(sound + SOUND_STATE_FLAGS) & 0x2_0000 != 0)
                && object != 0
                && references > 2
            {
                // NiAVObject world translation (+0x8c).
                let x = e.mem.f32(object + 0x8c);
                let y = e.mem.f32(object + 0x90);
                let mut z = e.mem.f32(object + 0x94);
                if e.mem.u32(sound + SOUND_TYPE_FLAGS) & 4 != 0 {
                    z = crate::native::to_float(f64::from(z) + e.mem.f64(EMITTER_HEIGHT_OFFSET));
                }
                e.vcall(sound, SOUND_SLOT_SET_EMITTER_POSITION, &args![x, y, z]);
            } else if sound == 0 {
                e.call(MAP_REMOVE, &args![moving.addr(), key]);
                release_followed_object(e, object_slot, object);
            } else if object == 0 {
                let id = e.mem.u32(sound + SOUND_ID);
                let fade_x = x87_quiet(e.global::<f32>(FADE_MESSAGE_X));
                typed_call!(
                    FAMILY,
                    0x00ad_b1a0,
                    fn_00adb1a0(e, this, 9, id, 0, 0x3e8, 0, fade_x, 0.0, 0.0)
                );
                e.call(MAP_REMOVE, &args![moving.addr(), key]);
                release_followed_object(e, object_slot, object);
            }
        }
        let held = e.mem.u32(object_slot);
        drop_reference(e, held);
    });
}

// ---------------------------------------------------------------------------
// The listener.

// Typed from 00adef80
/// `BSAudioManager::PositionListener` (Xbox PDB): queues message 0x38 with the three
/// coordinates as the message vector.
pub fn bs_audio_manager_position_listener(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    x: f32,
    y: f32,
    z: f32,
) {
    typed_call!(
        FAMILY,
        0x00ad_b1a0,
        fn_00adb1a0(e, this, 0x38, 0, 0, 0, 0, x, y, z)
    );
}

// Typed from 00adeff0
/// `BSAudioManager::SetListenerUnderwater` (Xbox PDB): stores a changed `underwater` and
/// queues message 0x37 with the default vector.
pub fn bs_audio_manager_set_listener_underwater(
    e: &mut Engine,
    this: Ptr<BSAudioManager>,
    underwater: u8,
) {
    if underwater != e.mem.u8(this.addr() + 0x175) {
        e.mem.set_u8(this.addr() + 0x175, underwater);
        queue_plain(e, this, 0x37, 0, 0, 0);
    }
}

/// This module's typed functions, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x00ad9060, bs_audio_manager_q_instance() -> Ptr<BSAudioManager>),
        entry!(0x00ad90e0, fn_00ad90e0(Ptr<BSAudioManager>) -> Ptr<BSAudioManager>),
        entry!(0x00ad93f0, fn_00ad93f0(Ptr<BSAudioManager>)),
        entry!(0x00ad9640, bs_audio_manager_initialize(Ptr<BSAudioManager>)),
        entry!(0x00ad9870, bs_audio_manager_shutdown(Ptr<BSAudioManager>)),
        entry!(0x00ad9da0, fn_00ad9da0(Ptr<BSAudioManager>)),
        entry!(0x00ad9f30, bs_audio_manager_start_audio_thread(Ptr<BSAudioManager>)),
        entry!(0x00ada020, bs_audio_manager_suspend_audio_thread(Ptr<BSAudioManager>)),
        entry!(0x00ada0f0, bs_audio_manager_stop_audio_thread(Ptr<BSAudioManager>)),
        entry!(0x00ada1d0, bs_audio_manager_update(Ptr<BSAudioManager>, u32)),
        entry!(0x00ada300, fn_00ada300(Ptr<BSAudioManager>, f32, u32)),
        entry!(0x00ada330, bs_audio_manager_synch_voice_states(Ptr<BSAudioManager>)),
        entry!(0x00ada5d0, bs_audio_manager_set_voice_state(Ptr<BSAudioManager>, u32, Ptr)),
        entry!(0x00adac30, fn_00adac30(Ptr<BSAudioManager>, f32, u32) -> f32),
        entry!(0x00adad60, fn_00adad60(Ptr<BSAudioManager>) -> Ptr<BSSoundMessage>),
        entry!(0x00adad80, bs_audio_manager_free_message(Ptr<BSAudioManager>, Ptr<BSSoundMessage>)),
        entry!(0x00adaf80, fn_00adaf80(Ptr<BSAudioManager>) -> Ptr<BSSoundMessage>),
        entry!(0x00adafa0, bs_audio_manager_free_queue_message(Ptr<BSAudioManager>, Ptr<BSSoundMessage>)),
        entry!(0x00adb1a0, fn_00adb1a0(Ptr<BSAudioManager>, u32, u32, u32, u32, u32, f32, f32, f32)),
        entry!(0x00adb3e0, bs_audio_manager_play(Ptr<BSAudioManager>, u32, u8) -> bool),
        entry!(0x00adb4e0, bs_audio_manager_play_after(Ptr<BSAudioManager>, u32, u32, u32) -> bool),
        entry!(0x00adb590, bs_audio_manager_pause(Ptr<BSAudioManager>, u32) -> bool),
        entry!(0x00adb610, bs_audio_manager_stop(Ptr<BSAudioManager>, u32) -> bool),
        entry!(0x00adb690, bs_audio_manager_stop_moving_sounds(Ptr<BSAudioManager>, u32, f32, u32)),
        entry!(0x00adb720, bs_audio_manager_set_static_attenuation(Ptr<BSAudioManager>, u32, u16) -> bool),
        entry!(0x00adb7c0, fn_00adb7c0(Ptr<BSAudioManager>, u32, f32) -> bool),
        entry!(0x00adb850, bs_audio_manager_set_mod_frequency(Ptr<BSAudioManager>, u32, f32) -> bool),
        entry!(0x00adb8e0, fn_00adb8e0(Ptr<BSAudioManager>, u32, u8) -> bool),
        entry!(0x00adb960, fn_00adb960(Ptr<BSAudioManager>, u32, u32) -> bool),
        entry!(0x00adb970, bs_audio_manager_set_position(Ptr<BSAudioManager>, u32, f32, f32, f32) -> bool),
        entry!(0x00adb9f0, fn_00adb9f0(Ptr<BSAudioManager>, u32, f32, f32, f32) -> bool),
        entry!(0x00adba70, bs_audio_manager_set_min_max(Ptr<BSAudioManager>, u32, f32, f32)),
        entry!(0x00adbb30, fn_00adbb30(Ptr<BSAudioManager>, u32, u16, u16, u16, u16, u16)),
        entry!(0x00adbec0, fn_00adbec0(Ptr<BSAudioManager>, u32, u16)),
        entry!(0x00adbf40, fn_00adbf40(Ptr<BSAudioManager>, u32, u32, u32, u32) -> bool),
        entry!(0x00adbf50, bs_audio_manager_release(Ptr<BSAudioManager>, u32) -> bool),
        entry!(0x00adbfd0, bs_audio_manager_set_completion_callback(Ptr<BSAudioManager>, u32, u32, u32) -> bool),
        entry!(0x00adc050, fn_00adc050(Ptr<BSAudioManager>, u32, u32, u32) -> bool),
        entry!(0x00adc0d0, bs_audio_manager_set_volume(Ptr<BSAudioManager>, u32, f32) -> bool),
        entry!(0x00adc160, bs_audio_manager_volume_changed(Ptr<BSAudioManager>)),
        entry!(0x00adc1e0, bs_audio_manager_set_object_to_follow(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adc260, fn_00adc260(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adc2e0, fn_00adc2e0(Ptr<BSAudioManager>, u32, u8)),
        entry!(0x00adc360, bs_audio_manager_set_synch_start_time(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adc3e0, fn_00adc3e0(Ptr<BSAudioManager>, u32)),
        entry!(0x00adc460, bs_audio_manager_set_priority(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adc4e0, fn_00adc4e0(Ptr<BSAudioManager>, u32, u8, u8)),
        entry!(0x00adc560, bs_audio_manager_fade_out(Ptr<BSAudioManager>, u32, u32, u32)),
        entry!(0x00adc5f0, fn_00adc5f0(Ptr<BSAudioManager>, u32, u32, u32)),
        entry!(0x00adc670, fn_00adc670(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adc7d0, bs_audio_manager_is_valid(Ptr<BSAudioManager>, u32) -> bool),
        entry!(0x00adc830, bs_audio_manager_get_duration(Ptr<BSAudioManager>, u32) -> u32),
        entry!(0x00adc8b0, bs_audio_manager_get_volume(Ptr<BSAudioManager>, u32) -> f32),
        entry!(0x00adc910, bs_audio_manager_is_playing(Ptr<BSAudioManager>, u32) -> bool),
        entry!(0x00adc9a0, fn_00adc9a0(Ptr<BSAudioManager>, u32) -> u32),
        entry!(0x00adca20, bs_audio_manager_mute_all_of_type(Ptr<BSAudioManager>, u32, u32, u32)),
        entry!(0x00adcaa0, fn_00adcaa0(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adcb20, fn_00adcb20(Ptr<BSAudioManager>, u32, u8)),
        entry!(0x00adcc10, fn_00adcc10(Ptr<BSAudioManager>, u32, u8)),
        entry!(0x00adcd00, bs_audio_manager_kill_all_of_type(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00adcd80, fn_00adcd80(Ptr<BSAudioManager>, u32)),
        entry!(0x00add1e0, fn_00add1e0(Ptr<BSAudioManager>, u32, u32, u32) -> u32),
        entry!(0x00add480, bs_audio_manager_is_in_cache(Ptr<BSAudioManager>, u32, u8) -> bool),
        entry!(0x00add570, bs_audio_manager_precache(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00add630, bs_audio_manager_precache_ov2(Ptr<BSAudioManager>, u32, u32)),
        entry!(0x00add6f0, bs_audio_manager_precache_ov3(Ptr<BSAudioManager>, u32, u32, u32)),
        entry!(0x00add960, fn_00add960(Ptr<BSAudioManager>, u32)),
        entry!(0x00addc00, bs_audio_manager_process(Ptr<BSAudioManager>)),
        entry!(0x00addc70, bs_audio_manager_process_messages(Ptr<BSAudioManager>)),
        entry!(0x00adddd0, fn_00adddd0(Ptr<BSAudioManager>)),
        entry!(0x00adea90, fn_00adea90(Ptr<BSAudioManager>)),
        entry!(0x00adef80, bs_audio_manager_position_listener(Ptr<BSAudioManager>, f32, f32, f32)),
        entry!(0x00adeff0, bs_audio_manager_set_listener_underwater(Ptr<BSAudioManager>, u8)),
    ]
}
