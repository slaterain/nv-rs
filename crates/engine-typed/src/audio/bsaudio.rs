//! `BSAudio` (Xbox PDB): the audio singleton's own fields, its listener
//! forwarding, the channel-volume getters and setters and the manager forwarders, translated
//! from `crates/engine-bs/src/units/bsaudio/bsaudio.rs`.
//!
//! The functions here are integer, pointer and plain memory work: a float is only read from or
//! stored to memory, never computed. They run on the main thread and on the audio thread, so
//! they follow the family's [`Threads::Both`](engine_core::typed::Threads).

use super::FAMILY;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `BSAudioManager::QInstance` (`00ad9060`, the singleton getter the translation calls
/// `MANAGER_INSTANCE`).
const MANAGER_INSTANCE: u32 = 0x00ad_9060;
/// `BSAudioManager::VolumeChanged` (`00adc160`).
const MANAGER_VOLUME_CHANGED: u32 = 0x00ad_c160;
/// The TLS word the SEH-framed audio methods set to [`AUDIO_CONTEXT_VALUE`] while they run.
const AUDIO_TLS_CONTEXT: u32 = 0x2b4;
const AUDIO_CONTEXT_VALUE: u32 = 0xb;
/// The `bAudioEnabled` setting (`011f6da0`).
const AUDIO_ENABLED_SETTING: u32 = 0x011f_6da0;
/// The setting that permits the audio thread (`011f6e00`).
const MULTITHREAD_SETTING: u32 = 0x011f_6e00;
/// The default listener point (`011f426c`) the position query answers when there is no
/// listener.
const DEFAULT_LISTENER_POSITION: u32 = 0x011f_426c;

image! {
    /// `BSAudio` (Xbox PDB), 0x38 bytes; every offset verified in the PC body.
    pub struct BSAudio / BSAudioImage: 0x38 {
        0x00 vtable: u32,
        0x04 bAudioEnabled: u8,
        0x05 bInitialized: u8,
        0x06 bMultiThread: u8,
        0x07 padding_07: [u8; 9],
        0x10 pListener: u32,
        0x14 padding_14: [u8; 8],
        /// `SynchTimer.iFlags` (Xbox PDB); the timer is at +0x14.
        0x1c synchTimerFlags: u32,
        0x20 padding_20: [u8; 0x10],
        0x30 pfnSynchPausedCallback: u32,
        0x34 pfnSynchUnPausedCallback: u32,
    }
}

/// The normal-entry TLS context installed by the SEH-framed audio methods: the word kept and
/// set to [`AUDIO_CONTEXT_VALUE`] while `body` runs, then put back. Exception cleanup of the
/// frame is outside the engine memory model, as in the translation.
fn in_audio_context<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let at = e.tls().wrapping_add(AUDIO_TLS_CONTEXT);
    let prior = e.mem.u32(at);
    e.mem.set_u32(at, AUDIO_CONTEXT_VALUE);
    let result = body(e);
    e.mem.set_u32(at, prior);
    result
}

/// The audio manager singleton.
fn manager(e: &mut Engine) -> u32 {
    e.call(MANAGER_INSTANCE, &[]).u32()
}

/// A channel volume of the manager (the PC offsets are in the translation: master 0x140,
/// foot 0x144, voice 0x148, effects 0x14c, music 0x150, radio 0x154, and the secondary
/// channels 0x158 to 0x16c).
fn volume(e: &mut Engine, offset: u32) -> f32 {
    let p = manager(e);
    e.mem.f32(p + offset)
}

fn set_volume(e: &mut Engine, offset: u32, value: f32) {
    let p = manager(e);
    e.mem.set_f32(p + offset, value);
    e.call(MANAGER_VOLUME_CHANGED, &args![p]);
}

/// The dialogue wrappers: the default listener point captured first, then a command 13
/// queued on the manager with a null smart pointer.
fn dialogue_command(e: &mut Engine, enabled: u32) {
    let x = e.global::<u32>(DEFAULT_LISTENER_POSITION);
    let y = e.global::<u32>(DEFAULT_LISTENER_POSITION + 4);
    let z = e.global::<u32>(DEFAULT_LISTENER_POSITION + 8);
    let p = manager(e);
    e.call(
        0x00ad_b1a0,
        &args![p, 13u32, enabled, 0u32, 0u32, 0u32, x, y, z],
    );
}

/// The low 8 bits of a word.
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

// Typed from 0070bbc0
/// `BSAudio::UnPauseAllOfType` (Xbox PDB): unpauses mask 0x40000000.
pub fn bs_audio_un_pause_all_of_type(e: &mut Engine, this: Ptr<BSAudio>) {
    typed_call!(FAMILY, 0x00ad_8540, fn_00ad8540(e, this, 0x4000_0000, 1));
}

// Typed from 00ad7020
/// `BSAudio::Init` (Xbox PDB): applies the enable setting, initializes the synchronization
/// timer and starts the audio thread when selected.
pub fn bs_audio_init(e: &mut Engine, this: Ptr<BSAudio>, _unused_1: u32) {
    in_audio_context(e, |e| {
        if e.global::<u8>(AUDIO_ENABLED_SETTING) == 0 {
            e.set(this, BSAudio::bAudioEnabled, 0);
            e.set(this, BSAudio::bInitialized, 0);
        } else {
            e.call(0x00ae_a150, &args![this.addr() + 0x14]);
            if e.get(this, BSAudio::bMultiThread) != 0 {
                let p = manager(e);
                e.call(0x00ad_9f30, &args![p]);
            }
            e.set(this, BSAudio::bInitialized, 1);
        }
    });
}

// Typed from 00ad7150
/// `BSAudio::Shutdown` (Xbox PDB): stops the audio thread and the manager when the audio
/// instance's enabled byte is set.
pub fn bs_audio_shutdown(e: &mut Engine, this: Ptr<BSAudio>) {
    in_audio_context(e, |e| {
        if e.get(this, BSAudio::bAudioEnabled) != 0 {
            if e.get(this, BSAudio::bMultiThread) != 0 {
                let p = manager(e);
                e.call(0x00ad_a0f0, &args![p]);
            }
            e.set(this, BSAudio::bInitialized, 0);
            let p = manager(e);
            e.call(0x00ad_9870, &args![p]);
        }
    });
}

// Typed from 00ad7230
/// `BSAudio::SetMultiThreaded` (Xbox PDB): changes the audio thread state only when audio is
/// enabled and the setting permits enabling threads.
pub fn bs_audio_set_multi_threaded(e: &mut Engine, this: Ptr<BSAudio>, enabled: u8) {
    in_audio_context(e, |e| {
        if e.get(this, BSAudio::bAudioEnabled) == 0
            || (e.global::<u8>(MULTITHREAD_SETTING) == 0 && enabled != 0)
        {
            return;
        }
        let current = e.get(this, BSAudio::bMultiThread);
        if enabled != 0 && current == 0 {
            let p = manager(e);
            e.call(0x00ad_9f30, &args![p]);
        } else if enabled == 0 && current != 0 {
            let p = manager(e);
            e.call(0x00ad_a020, &args![p]);
        }
        e.set(this, BSAudio::bMultiThread, enabled);
    });
}

// Typed from 00ad73b0
/// `BSAudio::GetSoundHandleByNumericID` (Xbox PDB): fills and returns the caller's 12-byte
/// handle through the audio manager.
pub fn bs_audio_get_sound_handle_by_numeric_id(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    result: Ptr,
    numeric_id: u32,
    flags: u32,
) -> Ptr {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae_5870, &args![p, result, numeric_id, flags]);
    });
    result
}

// Typed from 00ad7480
/// `BSAudio::GetSoundHandleByFilename` (Xbox PDB): manager forwarding.
pub fn bs_audio_get_sound_handle_by_filename(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    result: Ptr,
    filename: Ptr,
    flags: u32,
    extra: u32,
) -> Ptr {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae_5a50, &args![p, result, filename, flags, extra]);
    });
    result
}

// Typed from 00ad7550
/// `BSAudio::GetSoundHandleByName` (Xbox PDB): manager forwarding.
pub fn bs_audio_get_sound_handle_by_name(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    result: Ptr,
    name: Ptr,
    flags: u32,
) -> Ptr {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae_5680, &args![p, result, name, flags]);
    });
    result
}

// Typed from 00ad7620
/// `BSAudio::SpawnSoundReference` (Xbox PDB): gets a numeric handle, positions and plays it,
/// then copies its three populated fields out.
#[allow(clippy::too_many_arguments)] // The exe ABI has seven stack arguments.
pub fn bs_audio_spawn_sound_reference(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    result: Ptr,
    numeric_id: u32,
    flags: u32,
    x: f32,
    y: f32,
    z: f32,
    _unused_7: u32,
) -> Ptr {
    in_audio_context(e, |e| {
        e.with_stack(12, |e, handle| {
            let p = manager(e);
            e.call(0x00ae_5870, &args![p, handle, numeric_id, flags]);
            e.call(0x00ad_8b60, &args![handle, x, y, z]);
            e.call(0x00ad_8830, &args![handle, 1u32]);
            e.mem.set_u32(result.addr(), e.mem.u32(handle.addr()));
            e.mem.set_u8(result.addr() + 4, e.mem.u8(handle.addr() + 4));
            e.mem
                .set_u32(result.addr() + 8, e.mem.u32(handle.addr() + 8));
        });
    });
    result
}

// Typed from 00ad7740
/// Forwards the low byte to `BSAudioManager::Update` (Xbox PDB).
pub fn fn_00ad7740(e: &mut Engine, _this: Ptr<BSAudio>, update_flag: u8) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ad_a1d0, &args![p, update_flag]);
    });
}

// Typed from 00ad77f0
/// Forwards a float and word to the manager routine at `00ada300`.
pub fn fn_00ad77f0(e: &mut Engine, _this: Ptr<BSAudio>, value: f32, flag: u32) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ad_a300, &args![p, value, flag]);
    });
}

// Typed from 00ad78b0
/// `BSAudio::PositionListener` (Xbox PDB): passes a point by value.
pub fn bs_audio_position_listener(e: &mut Engine, _this: Ptr<BSAudio>, x: f32, y: f32, z: f32) {
    let p = manager(e);
    e.call(0x00ad_ef80, &args![p, x, y, z]);
}

// Typed from 00ad78e0
/// Copies the listener's virtual-position result, or the PC default point.
pub fn fn_00ad78e0(e: &mut Engine, this: Ptr<BSAudio>, result: Ptr) -> Ptr {
    let listener = e.get(this, BSAudio::pListener);
    let source = if listener == 0 {
        DEFAULT_LISTENER_POSITION
    } else {
        e.vcall(listener, 0x0c, &[]).u32()
    };
    for offset in [0, 4, 8] {
        e.mem
            .set_u32(result.addr() + offset, e.mem.u32(source + offset));
    }
    result
}

// Typed from 00ad7940
/// `BSAudio::OrientListener` (Xbox PDB): passes two by-value points as addresses to the
/// listener's `SetOrientation` virtual slot.
#[allow(clippy::too_many_arguments)] // The exe ABI passes six coordinate words.
pub fn bs_audio_orient_listener(
    e: &mut Engine,
    this: Ptr<BSAudio>,
    front_x: f32,
    front_y: f32,
    front_z: f32,
    top_x: f32,
    top_y: f32,
    top_z: f32,
) {
    let listener = e.get(this, BSAudio::pListener);
    if listener == 0 {
        return;
    }
    e.with_stack(24, |e, points| {
        let mut at = points.addr();
        for coordinate in [front_x, front_y, front_z, top_x, top_y, top_z] {
            e.mem.set_f32(at, coordinate);
            at += 4;
        }
        e.vcall(listener, 0x14, &args![points, points.addr() + 12]);
    });
}

// Typed from 00ad7990
/// `BSAudio::SetListenerUnderwater` (Xbox PDB): forwards the low byte.
pub fn bs_audio_set_listener_underwater(e: &mut Engine, _this: Ptr<BSAudio>, underwater: u8) {
    let p = manager(e);
    e.call(0x00ad_eff0, &args![p, underwater]);
}

// Typed from 00ad79b0
/// `BSAudio::SetEnvironment` (Xbox PDB): listener slot +0x28, if present.
pub fn bs_audio_set_environment(e: &mut Engine, this: Ptr<BSAudio>, environment: u32) {
    let listener = e.get(this, BSAudio::pListener);
    if listener != 0 {
        e.vcall(listener, 0x28, &args![environment]);
    }
}

// Typed from 00ad79f0
/// Reads the PC manager's master volume at +0x140 (Xbox PDB field).
pub fn fn_00ad79f0(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x140)
}

// Typed from 00ad7a20
/// Reads the PC manager's foot volume at +0x144 (Xbox PDB field).
pub fn fn_00ad7a20(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x144)
}

// Typed from 00ad7a50
/// Reads the PC manager's voice volume at +0x148 (Xbox PDB field).
pub fn fn_00ad7a50(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x148)
}

// Typed from 00ad7a80
/// Reads the PC manager's effects volume at +0x14c (Xbox PDB field).
pub fn fn_00ad7a80(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x14c)
}

// Typed from 00ad7ab0
/// Reads the PC manager's music volume at +0x150 (Xbox PDB field).
pub fn fn_00ad7ab0(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x150)
}

// Typed from 00ad7ae0
/// Reads the PC manager's radio volume at +0x154 (Xbox PDB field).
pub fn bs_audio_get_radio_volume(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x154)
}

// Typed from 00ad7b10
/// Stores master volume at PC +0x140 and notifies the manager.
pub fn fn_00ad7b10(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x140, value);
}

// Typed from 00ad7b40
/// Stores foot volume at PC +0x144 and notifies the manager.
pub fn fn_00ad7b40(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x144, value);
}

// Typed from 00ad7b70
/// Stores voice volume at PC +0x148 and notifies the manager.
pub fn fn_00ad7b70(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x148, value);
}

// Typed from 00ad7ba0
/// Stores effects volume at PC +0x14c and notifies the manager.
pub fn fn_00ad7ba0(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x14c, value);
}

// Typed from 00ad7bd0
/// Stores music volume at PC +0x150 and notifies the manager.
pub fn fn_00ad7bd0(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x150, value);
}

// Typed from 00ad7c00
/// Stores radio volume at PC +0x154 and notifies the manager.
pub fn bs_audio_set_radio_volume(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x154, value);
}

// Typed from 00ad7c30
/// Calls `BSAudioManager::VolumeChanged` without changing a field.
pub fn fn_00ad7c30(e: &mut Engine, _this: Ptr<BSAudio>) {
    let p = manager(e);
    e.call(MANAGER_VOLUME_CHANGED, &args![p]);
}

// Typed from 00ad7c50
/// Reads the PC manager's listener-underwater byte at +0x175 (Xbox PDB; the setter at
/// `00adeff0` confirms the PC offset).
pub fn fn_00ad7c50(e: &mut Engine, _this: Ptr<BSAudio>) -> u8 {
    let p = manager(e);
    e.mem.u8(p + 0x175)
}

// Typed from 00ad7c80
/// Reads the PC manager's master secondary volume at +0x158 (Xbox PDB field).
pub fn fn_00ad7c80(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x158)
}

// Typed from 00ad7cb0
/// Reads the PC manager's foot secondary volume at +0x15c (Xbox PDB field).
pub fn fn_00ad7cb0(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x15c)
}

// Typed from 00ad7ce0
/// Reads the PC manager's voice secondary volume at +0x160 (Xbox PDB field).
pub fn fn_00ad7ce0(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x160)
}

// Typed from 00ad7d10
/// Reads the PC manager's effects secondary volume at +0x164 (Xbox PDB field).
pub fn fn_00ad7d10(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x164)
}

// Typed from 00ad7d40
/// Reads the PC manager's music secondary volume at +0x168 (Xbox PDB field).
pub fn fn_00ad7d40(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x168)
}

// Typed from 00ad7d70
/// Reads the PC manager's radio secondary volume at +0x16c (Xbox PDB field).
pub fn fn_00ad7d70(e: &mut Engine, _this: Ptr<BSAudio>) -> f32 {
    volume(e, 0x16c)
}

// Typed from 00ad7da0
/// Stores master secondary volume at PC +0x158 and notifies the manager.
pub fn bs_audio_set_master_secondary_volume(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x158, value);
}

// Typed from 00ad7dd0
/// Stores foot secondary volume at PC +0x15c and notifies the manager.
pub fn fn_00ad7dd0(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x15c, value);
}

// Typed from 00ad7e00
/// Stores voice secondary volume at PC +0x160 and notifies the manager.
pub fn fn_00ad7e00(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x160, value);
}

// Typed from 00ad7e30
/// Stores effects secondary volume at PC +0x164 and notifies the manager.
pub fn fn_00ad7e30(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x164, value);
}

// Typed from 00ad7e60
/// Stores music secondary volume at PC +0x168 and notifies the manager.
pub fn fn_00ad7e60(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x168, value);
}

// Typed from 00ad7e90
/// Sets the PC manager secondary radio volume and signals the change.
pub fn fn_00ad7e90(e: &mut Engine, _this: Ptr<BSAudio>, value: f32) {
    set_volume(e, 0x16c, value);
}

// Typed from 00ad7ec0
/// Resets all six secondary manager volumes.
pub fn fn_00ad7ec0(e: &mut Engine, _this: Ptr<BSAudio>) {
    let p = manager(e);
    typed_call!(FAMILY, 0x00ad_87d0, fn_00ad87d0(e, Ptr::new(p)));
}

// Typed from 00ad7ee0
/// `BSAudio::GetDebugString` (Xbox PDB): returns the manager list for a page.
pub fn bs_audio_get_debug_string(e: &mut Engine, _this: Ptr<BSAudio>, page: u32) -> Ptr {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae5ff0, &args![p, page]).ptr()
    })
}

// Typed from 00ad7fa0
/// `BSAudio::Precache` (Xbox PDB): named precache request.
pub fn bs_audio_precache(e: &mut Engine, _this: Ptr<BSAudio>, name: Ptr, flags: u32) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00add570, &args![p, name, flags]);
    });
}

// Typed from 00ad8050
/// `BSAudio::Precache_ov2` (Xbox PDB): numeric precache request.
pub fn bs_audio_precache_ov2(e: &mut Engine, _this: Ptr<BSAudio>, numeric_id: u32, flags: u32) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00add630, &args![p, numeric_id, flags]);
    });
}

// Typed from 00ad8100
/// `BSAudio::Precache_ov3` (Xbox PDB): filename precache request.
pub fn bs_audio_precache_ov3(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    filename: Ptr,
    flags: u32,
    extra: u32,
) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00add6f0, &args![p, filename, flags, extra]);
    });
}

// Typed from 00ad81c0
/// `BSAudio::SetAudioCacheSizeInK` (Xbox PDB): manager forwarding.
pub fn bs_audio_set_audio_cache_size_in_k(e: &mut Engine, _this: Ptr<BSAudio>, size: u32) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae6bf0, &args![p, size]);
    });
}

// Typed from 00ad8270
/// Returns the manager cache-size word.
pub fn fn_00ad8270(e: &mut Engine, _this: Ptr<BSAudio>) -> u32 {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae6c60, &args![p]).u32()
    })
}

// Typed from 00ad8320
/// Forwards the low argument byte to the manager.
pub fn fn_00ad8320(e: &mut Engine, _this: Ptr<BSAudio>, enabled: u8) {
    in_audio_context(e, |e| {
        let p = manager(e);
        e.call(0x00ae6ca0, &args![p, enabled]);
    });
}

// Typed from 00ad83d0
/// Returns the manager byte without boolean normalization.
pub fn fn_00ad83d0(e: &mut Engine, _this: Ptr<BSAudio>) -> u8 {
    in_audio_context(e, |e| {
        let p = manager(e);
        low_byte(e.call(0x00ae6cf0, &args![p]).u32())
    })
}

// Typed from 00ad8480
/// `BSAudio::MuteType` (Xbox PDB): forwards all three words.
pub fn bs_audio_mute_type(e: &mut Engine, _this: Ptr<BSAudio>, mask: u32, value: u32, extra: u32) {
    let p = manager(e);
    e.call(0x00adca20, &args![p, mask, value, extra]);
}

// Typed from 00ad84b0
/// Forwards both words to the manager.
pub fn fn_00ad84b0(e: &mut Engine, _this: Ptr<BSAudio>, mask: u32, value: u32) {
    let p = manager(e);
    e.call(0x00adcaa0, &args![p, mask, value]);
}

// Typed from 00ad84e0
/// `BSAudio::KillAllOfType` (Xbox PDB): manager forwarding.
pub fn bs_audio_kill_all_of_type(e: &mut Engine, _this: Ptr<BSAudio>, mask: u32, value: u32) {
    let p = manager(e);
    e.call(0x00adcd00, &args![p, mask, value]);
}

// Typed from 00ad8510
/// Forwards the mask and zero-extended low byte.
pub fn fn_00ad8510(e: &mut Engine, _this: Ptr<BSAudio>, mask: u32, enabled: u8) {
    let p = manager(e);
    e.call(0x00adcb20, &args![p, mask, enabled]);
}

// Typed from 00ad8540
/// Forwards the mask and zero-extended low byte.
pub fn fn_00ad8540(e: &mut Engine, _this: Ptr<BSAudio>, mask: u32, enabled: u8) {
    let p = manager(e);
    e.call(0x00adcc10, &args![p, mask, enabled]);
}

// Typed from 00ad8570
/// `BSAudio::StopMovingSounds` (Xbox PDB): manager forwarding.
pub fn bs_audio_stop_moving_sounds(
    e: &mut Engine,
    _this: Ptr<BSAudio>,
    source: u32,
    value: f32,
    flags: u32,
) {
    let p = manager(e);
    e.call(0x00adb690, &args![p, source, value, flags]);
}

// Typed from 00ad85a0
/// `BSAudio::EnterDialogue` (Xbox PDB): queues command 13.
pub fn bs_audio_enter_dialogue(e: &mut Engine, _this: Ptr<BSAudio>) {
    dialogue_command(e, 1);
}

// Typed from 00ad8650
/// `BSAudio::ExitDialogue` (Xbox PDB): queues command 13.
pub fn bs_audio_exit_dialogue(e: &mut Engine, _this: Ptr<BSAudio>) {
    dialogue_command(e, 0);
}

// Typed from 00ad8700
/// Calls the optional synchronization callback, then updates timer flag bit 0.
pub fn fn_00ad8700(e: &mut Engine, this: Ptr<BSAudio>) {
    let callback = e.get(this, BSAudio::pfnSynchPausedCallback);
    if callback != 0 {
        e.call(callback, &[]);
    }
    // The callback can change the flags; the PC reloads them afterwards.
    let flags = e.get(this, BSAudio::synchTimerFlags);
    e.set(this, BSAudio::synchTimerFlags, flags | 1);
}

// Typed from 00ad8740
/// Calls the optional synchronization callback, then updates timer flag bit 0.
pub fn fn_00ad8740(e: &mut Engine, this: Ptr<BSAudio>) {
    let callback = e.get(this, BSAudio::pfnSynchUnPausedCallback);
    if callback != 0 {
        e.call(callback, &[]);
    }
    // The callback can change the flags; the PC reloads them afterwards.
    let flags = e.get(this, BSAudio::synchTimerFlags);
    e.set(this, BSAudio::synchTimerFlags, flags & !1);
}

// Typed from 00ad8780
/// `BSAudio::EndAllSoundsOfType` (Xbox PDB): empty PC body, RET 4.
pub fn bs_audio_end_all_sounds_of_type(_e: &mut Engine, _this: Ptr<BSAudio>, _unused_1: u32) {}

// Typed from 00ad87d0
/// Resets the six secondary volumes on a manager receiver.
pub fn fn_00ad87d0(e: &mut Engine, this: Ptr) {
    for offset in [0x158, 0x15c, 0x160, 0x164, 0x168, 0x16c] {
        // FLD1 is an instruction constant, not an executable data read.
        e.mem.set_f32(this.addr() + offset, 1.0);
    }
    e.call(MANAGER_VOLUME_CHANGED, &args![this]);
}

/// This module's typed functions, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070bbc0, bs_audio_un_pause_all_of_type(Ptr<BSAudio>)),
        entry!(0x00ad7020, bs_audio_init(Ptr<BSAudio>, u32)),
        entry!(0x00ad7150, bs_audio_shutdown(Ptr<BSAudio>)),
        entry!(0x00ad7230, bs_audio_set_multi_threaded(Ptr<BSAudio>, u8)),
        entry!(0x00ad73b0, bs_audio_get_sound_handle_by_numeric_id(Ptr<BSAudio>, Ptr, u32, u32) -> Ptr),
        entry!(0x00ad7480, bs_audio_get_sound_handle_by_filename(Ptr<BSAudio>, Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00ad7550, bs_audio_get_sound_handle_by_name(Ptr<BSAudio>, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00ad7620, bs_audio_spawn_sound_reference(Ptr<BSAudio>, Ptr, u32, u32, f32, f32, f32, u32) -> Ptr),
        entry!(0x00ad7740, fn_00ad7740(Ptr<BSAudio>, u8)),
        entry!(0x00ad77f0, fn_00ad77f0(Ptr<BSAudio>, f32, u32)),
        entry!(0x00ad78b0, bs_audio_position_listener(Ptr<BSAudio>, f32, f32, f32)),
        entry!(0x00ad78e0, fn_00ad78e0(Ptr<BSAudio>, Ptr) -> Ptr),
        entry!(0x00ad7940, bs_audio_orient_listener(Ptr<BSAudio>, f32, f32, f32, f32, f32, f32)),
        entry!(0x00ad7990, bs_audio_set_listener_underwater(Ptr<BSAudio>, u8)),
        entry!(0x00ad79b0, bs_audio_set_environment(Ptr<BSAudio>, u32)),
        entry!(0x00ad79f0, fn_00ad79f0(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7a20, fn_00ad7a20(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7a50, fn_00ad7a50(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7a80, fn_00ad7a80(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7ab0, fn_00ad7ab0(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7ae0, bs_audio_get_radio_volume(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7b10, fn_00ad7b10(Ptr<BSAudio>, f32)),
        entry!(0x00ad7b40, fn_00ad7b40(Ptr<BSAudio>, f32)),
        entry!(0x00ad7b70, fn_00ad7b70(Ptr<BSAudio>, f32)),
        entry!(0x00ad7ba0, fn_00ad7ba0(Ptr<BSAudio>, f32)),
        entry!(0x00ad7bd0, fn_00ad7bd0(Ptr<BSAudio>, f32)),
        entry!(0x00ad7c00, bs_audio_set_radio_volume(Ptr<BSAudio>, f32)),
        entry!(0x00ad7c30, fn_00ad7c30(Ptr<BSAudio>)),
        entry!(0x00ad7c50, fn_00ad7c50(Ptr<BSAudio>) -> u8),
        entry!(0x00ad7c80, fn_00ad7c80(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7cb0, fn_00ad7cb0(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7ce0, fn_00ad7ce0(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7d10, fn_00ad7d10(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7d40, fn_00ad7d40(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7d70, fn_00ad7d70(Ptr<BSAudio>) -> f32),
        entry!(0x00ad7da0, bs_audio_set_master_secondary_volume(Ptr<BSAudio>, f32)),
        entry!(0x00ad7dd0, fn_00ad7dd0(Ptr<BSAudio>, f32)),
        entry!(0x00ad7e00, fn_00ad7e00(Ptr<BSAudio>, f32)),
        entry!(0x00ad7e30, fn_00ad7e30(Ptr<BSAudio>, f32)),
        entry!(0x00ad7e60, fn_00ad7e60(Ptr<BSAudio>, f32)),
        entry!(0x00ad7e90, fn_00ad7e90(Ptr<BSAudio>, f32)),
        entry!(0x00ad7ec0, fn_00ad7ec0(Ptr<BSAudio>)),
        entry!(0x00ad7ee0, bs_audio_get_debug_string(Ptr<BSAudio>, u32) -> Ptr),
        entry!(0x00ad7fa0, bs_audio_precache(Ptr<BSAudio>, Ptr, u32)),
        entry!(0x00ad8050, bs_audio_precache_ov2(Ptr<BSAudio>, u32, u32)),
        entry!(0x00ad8100, bs_audio_precache_ov3(Ptr<BSAudio>, Ptr, u32, u32)),
        entry!(0x00ad81c0, bs_audio_set_audio_cache_size_in_k(Ptr<BSAudio>, u32)),
        entry!(0x00ad8270, fn_00ad8270(Ptr<BSAudio>) -> u32),
        entry!(0x00ad8320, fn_00ad8320(Ptr<BSAudio>, u8)),
        entry!(0x00ad83d0, fn_00ad83d0(Ptr<BSAudio>) -> u8),
        entry!(0x00ad8480, bs_audio_mute_type(Ptr<BSAudio>, u32, u32, u32)),
        entry!(0x00ad84b0, fn_00ad84b0(Ptr<BSAudio>, u32, u32)),
        entry!(0x00ad84e0, bs_audio_kill_all_of_type(Ptr<BSAudio>, u32, u32)),
        entry!(0x00ad8510, fn_00ad8510(Ptr<BSAudio>, u32, u8)),
        entry!(0x00ad8540, fn_00ad8540(Ptr<BSAudio>, u32, u8)),
        entry!(0x00ad8570, bs_audio_stop_moving_sounds(Ptr<BSAudio>, u32, f32, u32)),
        entry!(0x00ad85a0, bs_audio_enter_dialogue(Ptr<BSAudio>)),
        entry!(0x00ad8650, bs_audio_exit_dialogue(Ptr<BSAudio>)),
        entry!(0x00ad8700, fn_00ad8700(Ptr<BSAudio>)),
        entry!(0x00ad8740, fn_00ad8740(Ptr<BSAudio>)),
        entry!(0x00ad8780, bs_audio_end_all_sounds_of_type(Ptr<BSAudio>, u32)),
        entry!(0x00ad87d0, fn_00ad87d0(Ptr)),
    ]
}
