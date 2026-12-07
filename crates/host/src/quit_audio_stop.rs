//! The audio thread stopped at quit (`NV_QUIT_AUDIO_STOP`), a fix of the `fixes` preset
//! ([`crate::fixes`]): **not 1:1 with FalloutNV.exe**; in the `vanilla` preset nothing here runs.
//!
//! **What the original does.** With `bMultiThreadAudio=1` in `[Audio]` (the setting's default is
//! 0; Tale of Two Wastelands' `FalloutCustom.ini` sets it) `BSAudio::Init` starts the audio
//! thread (`BSAudioManager::StartAudioThread`, `00ad9f30`), whose loop (`00ae74b0`) runs
//! `BSAudioManager::Process` every millisecond and ends only through the stop message
//! (`MTERMINATE_THREAD`, 0x34): processed on the audio thread, it clears `bMultiThread` (`BSAudio`
//! +6), releases the thread's second semaphore and calls `ExitThread`. At quit, `main` (`0086a850`,
//! `0086b7b3`) calls the PC audio object's shutdown (`00aea4d0`, its vtable slot 8). That clears
//! `bInitialized` (`BSAudio` +5, `00aea4dc`) first and then runs `BSAudio::Shutdown` (`00ad7150`),
//! which calls `BSAudioManager::StopAudioThread` (`00ada0f0`) while `bMultiThread` is set. Stop
//! queues the stop message through `00adb1a0`, which queues nothing while `bInitialized` is clear
//! (`00adb1e6`), and then waits for the second semaphore with no time limit (`00ada19f`). No
//! message reaches the thread, nothing releases the semaphore, and the game stops there for good,
//! its window open: the hang of slaterain/nv-rs#1283 (the main thread in `00ada0f0`'s wait, the
//! audio thread in its 1 ms sleep). New Vegas Tick Fix's `bFastExit` ("Prevents the game from
//! hanging on exit") ends the process before this point, which is why the original's players with
//! these settings do not see it.
//!
//! **What this does.** Registered over `00aea4d0`: when audio is enabled and runs on its own
//! thread, `StopAudioThread` runs first, as `BSAudio::Shutdown` would run it, while messages are
//! still queued. The audio thread takes the stop message, clears `bMultiThread` and ends, and the
//! wait returns. Then the translation runs as it is: `BSAudio::Shutdown` finds `bMultiThread`
//! clear and shuts the manager down as it does when the audio has no thread of its own. Without
//! the audio thread nothing changes.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::bsaudio::bsaudio::BSAudio;
use engine::units::bsaudio::run_00aea4d0::fn_00aea4d0;

/// The PC audio object's shutdown (`BSAudio`'s vtable slot 8, unnamed in the engine map).
pub const AUDIO_SHUTDOWN: u32 = 0x00ae_a4d0;
/// `BSAudioManager::GetSingleton` (engine map) and `BSAudioManager::StopAudioThread` (Xbox PDB).
const MANAGER: u32 = 0x00ad_9060;
const STOP_AUDIO_THREAD: u32 = 0x00ad_a0f0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "audio thread stopped at quit",
    env: "NV_QUIT_AUDIO_STOP",
    addresses: &[AUDIO_SHUTDOWN],
    summary: "quitting with the audio on its own thread (bMultiThreadAudio=1, as Tale of Two Wastelands sets it) stops that thread instead of waiting for it forever (the game hung there)",
    install,
};

/// Registers the row at [`AUDIO_SHUTDOWN`].
pub fn install(e: &mut Engine) {
    let (at, f) = engine::entry!(
        0x00ae_a4d0,
        shutdown_stopping_the_audio_thread(Ptr<BSAudio>)
    );
    e.register(at, f);
}

/// [`AUDIO_SHUTDOWN`] with the row: the audio thread stopped while `bInitialized` is still set,
/// then the translation.
pub fn shutdown_stopping_the_audio_thread(e: &mut Engine, this: Ptr<BSAudio>) {
    if e.get(this, BSAudio::bAudioEnabled) != 0 && e.get(this, BSAudio::bMultiThread) != 0 {
        let manager = e.call(MANAGER, &args![]).u32();
        e.call(STOP_AUDIO_THREAD, &args![manager]);
    }
    fn_00aea4d0(e, this);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The audio object's global (`BSAudio *`), which `00adb1a0` and the stop message read.
    const AUDIO_GLOBAL: u32 = 0x011f_6d98;
    /// The default message vector (three floats) `StopAudioThread` queues with.
    const DEFAULT_MESSAGE_VECTOR: u32 = 0x011f_426c;
    /// `BSAudioManager::Shutdown` (Xbox PDB) and `BSAudioManager::ProcessMessage` (Xbox PDB).
    const MANAGER_SHUTDOWN: u32 = 0x00ad_9870;
    const PROCESS_MESSAGE: u32 = 0x00ad_f080;
    /// The message pool's pop, the garbage stack's push, `NiPointer::operator=` and the message
    /// list's append, all doubles here.
    const MESSAGE_STACK_POP: u32 = 0x00ae_76b0;
    const MESSAGE_STACK_PUSH: u32 = 0x00ae_75f0;
    const SMART_POINTER_ASSIGN: u32 = 0x006e_5cc0;
    const LIST_APPEND_POINTER: u32 = 0x00ae_8bf0;
    /// The audio thread's `ExitThread` (`00aa6590`, the thread object's stop step).
    const THREAD_STOP_STEP: u32 = 0x00aa_6590;
    /// Imports: `WaitForSingleObject`, `ReleaseSemaphore`, `GetCurrentThreadId`, `CoUninitialize`.
    const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
    const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const CO_UNINITIALIZE: u32 = 0x00fd_f464;
    /// The manager's `dwAudioThreadID` and `pUpdateThread`; the thread object's second semaphore's
    /// handle (`m_SuspendedSema` +4), which `StopAudioThread` waits for.
    const AUDIO_THREAD_ID: u32 = 0x138;
    const UPDATE_THREAD: u32 = 0x13c;
    const STOPPED_SEMAPHORE_HANDLE: u32 = 0x40;
    const STOPPED_SEMAPHORE: u32 = 0x0000_5e3a;

    /// What the quit did.
    #[derive(Default)]
    struct Seen {
        /// The messages queued: their kind and `bInitialized` as they were queued.
        queued: Vec<(u32, u32)>,
        /// Each wait for the stopped semaphore: whether the audio thread had released it.
        waits: Vec<bool>,
        exits: u32,
        manager_shutdowns: u32,
    }

    /// The audio object (enabled, initialized, on its own thread), the manager and its thread
    /// object. The wait for the stopped semaphore is the audio thread's turn: it processes what
    /// was queued (the translation's `ProcessMessage`, on the thread the manager names as its
    /// audio thread) and the wait answers whether the semaphore was released.
    fn quit(row: bool) -> (Engine, u32, Rc<RefCell<Seen>>) {
        let mut e = Engine::new();
        e.on_open = Some(Rc::new(RefCell::new(
            |_: &mut Engine, _: u32, _: &[u32]| Some(Ret::default()),
        )));
        let seen: Rc<RefCell<Seen>> = Rc::default();
        let audio = e.mem.alloc(0x40);
        e.mem.set_u8(audio + 4, 1);
        e.mem.set_u8(audio + 5, 1);
        e.mem.set_u8(audio + 6, 1);
        e.map(AUDIO_GLOBAL, 4);
        e.map(DEFAULT_MESSAGE_VECTOR, 12);
        e.mem.set_u32(AUDIO_GLOBAL, audio);
        let manager = e.mem.alloc(0x188);
        let thread = e.mem.alloc(0x4c);
        e.mem.set_u32(manager + UPDATE_THREAD, thread);
        let id = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
        e.mem.set_u32(manager + AUDIO_THREAD_ID, id);
        e.mem
            .set_u32(thread + STOPPED_SEMAPHORE_HANDLE, STOPPED_SEMAPHORE);
        e.register_double(MANAGER, move |_, _| manager.into_ret());
        e.register_double(MESSAGE_STACK_POP, |e, _| e.mem.alloc(0x20).into_ret());
        e.register_double(MESSAGE_STACK_PUSH, |_, _| Ret::default());
        e.register_double(SMART_POINTER_ASSIGN, |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], value);
            a[0].into_ret()
        });
        let queue = Rc::new(RefCell::new(Vec::new()));
        let appended = queue.clone();
        let log = seen.clone();
        e.register_double(LIST_APPEND_POINTER, move |e, a| {
            let message = e.mem.u32(a[1]);
            appended.borrow_mut().push(message);
            log.borrow_mut()
                .queued
                .push((e.mem.u32(message), e.mem.u8(audio + 5) as u32));
            Ret::default()
        });
        let released = Rc::new(RefCell::new(false));
        let release = released.clone();
        e.register_double(RELEASE_SEMAPHORE, move |_, a| {
            if a[0] == STOPPED_SEMAPHORE {
                *release.borrow_mut() = true;
            }
            1u32.into_ret()
        });
        let log = seen.clone();
        e.register_double(THREAD_STOP_STEP, move |_, _| {
            log.borrow_mut().exits += 1;
            Ret::default()
        });
        let log = seen.clone();
        e.register_double(WAIT_FOR_SINGLE_OBJECT, move |e, a| {
            if a[0] == STOPPED_SEMAPHORE {
                let pending: Vec<u32> = queue.borrow_mut().drain(..).collect();
                for message in pending {
                    e.call(PROCESS_MESSAGE, &args![manager, message]);
                }
                let signalled = *released.borrow();
                log.borrow_mut().waits.push(signalled);
            }
            Ret::default()
        });
        let log = seen.clone();
        e.register_double(MANAGER_SHUTDOWN, move |_, _| {
            log.borrow_mut().manager_shutdowns += 1;
            Ret::default()
        });
        e.register_double(CO_UNINITIALIZE, |_, _| Ret::default());
        if row {
            install(&mut e);
        }
        e.call(AUDIO_SHUTDOWN, &args![audio]);
        (e, audio, seen)
    }

    #[test]
    fn with_the_row_quit_stops_the_audio_thread_and_its_wait_ends() {
        let (e, audio, seen) = quit(true);
        let seen = seen.borrow();
        assert_eq!(seen.queued, vec![(0x34, 1)], "the stop message, queued");
        assert_eq!(
            seen.waits,
            vec![true],
            "one wait, and the semaphore was released"
        );
        assert_eq!(seen.exits, 1, "the audio thread ended");
        assert_eq!(
            e.mem.u8(audio + 6),
            0,
            "bMultiThread cleared by the stop message"
        );
        assert_eq!(e.mem.u8(audio + 5), 0, "bInitialized cleared");
        assert_eq!(seen.manager_shutdowns, 1);
    }

    #[test]
    fn without_the_row_the_stop_message_is_dropped_and_the_wait_never_ends_as_in_the_original() {
        let (e, audio, seen) = quit(false);
        let seen = seen.borrow();
        assert!(
            seen.queued.is_empty(),
            "00adb1a0 queues nothing once bInitialized is clear"
        );
        assert_eq!(seen.waits, vec![false], "the original's wait has no end");
        assert_eq!(seen.exits, 0);
        assert_eq!(e.mem.u8(audio + 6), 1);
    }
}
