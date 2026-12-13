//! `BSAudio/run_00aea4d0` (Xbox PDB source unit), subsystem `BSAudio`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::BSAudio;
use engine_core::prelude::*;

/// `BSAudio::Shutdown` (engine map, `00ad7150`, `thiscall`, no stack words).
const AUDIO_SHUTDOWN: u32 = 0x00ad_7150;
/// Imported `CoUninitialize` (import slot `00fdf464`, no arguments).
const IMPORT_CO_UNINITIALIZE: u32 = 0x00fd_f464;

// Typed from 00aea4d0
/// Unnamed in the engine map (`thiscall`, no stack words): the PC audio object's shutdown.
/// Clears `bInitialized` (+5), runs `BSAudio::Shutdown`, then `CoUninitialize`. Deletes the
/// listener (`pListener`, +0x10) through its vtable slot 0 with 1 when there is one and clears
/// the word; then releases the COM objects at +0x3c and at +0x38 (PC words past the Xbox
/// PDB's 0x38-byte `BSAudio`) through their vtable slot +8 (`Release`, the object pushed),
/// each when not null, and clears them. With the audio on its own thread, `BSAudio::Shutdown`'s
/// `StopAudioThread` then queues no stop message (`00adb1a0` queues only while `bInitialized` is
/// set) and waits for the thread for good: the original hangs at quit (the host's fixes preset
/// stops the thread first, `NV_QUIT_AUDIO_STOP`).
pub fn fn_00aea4d0(e: &mut Engine, this: Ptr<BSAudio>) {
    e.set(this, BSAudio::bInitialized, 0);
    e.call(AUDIO_SHUTDOWN, &args![this]);
    e.call(IMPORT_CO_UNINITIALIZE, &args![]);
    let listener = e.get(this, BSAudio::pListener);
    if !listener.is_null() {
        e.vcall(listener.addr(), 0, &args![1u32]);
        e.set(this, BSAudio::pListener, Ptr::new(0));
    }
    for offset in [0x3cu32, 0x38] {
        let object = e.mem.u32(this.addr() + offset);
        if object != 0 {
            e.vcall(object, 8, &args![]);
            e.mem.set_u32(this.addr() + offset, 0);
        }
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00ae_a4d0, fn_00aea4d0(Ptr<BSAudio>))]
}
