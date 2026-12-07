//! The audio thread stopped at quit (`NV_QUIT_AUDIO_STOP`), a fix of the `fixes` preset
//! ([`crate::fixes`]): **not 1:1 with FalloutNV.exe**; in the `vanilla` preset nothing here runs.
//!
//! **What the original does.** With `bMultiThreadAudio=1` in `[Audio]` (the setting's default is
//! 0; Tale of Two Wastelands' `FalloutCustom.ini` sets it) `BSAudio::Init` starts the audio
//! thread (`BSAudioManager::StartAudioThread`, `00ad9f30`), whose loop (`00ae74b0`) runs
//! `BSAudioManager::Process` every millisecond and ends only through the stop message
//! (`MTERMINATE_THREAD`, 0x34): processed on the audio thread, it clears `bMultiThread` (`BSAudio`
//! +6), releases the thread's second semaphore and calls `ExitThread`. At quit, `main` (`0086a850`,
//! `0086b7cf`) calls the PC audio object's shutdown (`00aea4d0`, its vtable entry at +8). That clears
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
//! thread, the audio thread is stopped first, while messages are still queued, with
//! `StopAudioThread`'s own steps (`00ada0f0`: wake the thread if suspended, queue the stop message,
//! wait for the second semaphore and count it down) and one more before the thread is finished
//! (`00aa64f0`, which closes its handle): a wait for the thread's handle, so the thread has ended.
//! The stop step (`00ae7ac0`) releases the semaphore (`00ae7ae4`) and only then counts it up in
//! the thread object (`00ae7aee`) and calls `ExitThread`; without that wait the manager's shutdown
//! could free the thread object first (it deletes it, `00ad9870`), and the audio thread's count
//! would land in freed memory (with real threads the count is an atomic outside the kernel lock,
//! and the main thread runs on as soon as the release wakes it). Then the translation runs as it
//! is: `BSAudio::Shutdown` finds `bMultiThread` cleared by the stop message and shuts the manager
//! down as it does when the audio has no thread of its own. Without the audio thread nothing
//! changes.
//!
//! **Left as it is.** The audio thread ends inside `Process` (`00addc00`), which holds the
//! processing critical section (manager +0xf4) while it handles messages, so the section stays
//! held. The manager's shutdown then runs `Update` three times on the main thread, whose
//! `Process` only tries the section (`TryEnterCriticalSection`) and does nothing: the messages
//! still queued and the sounds' last update are not processed, and the shutdown then destroys
//! every queued message and every sound itself. Nothing waits for that section at quit and no
//! message writes a file, so the row does not release a section another thread owns.

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::bsaudio::bsaudio::BSAudio;
use engine::units::bsaudio::run_00aea4d0::fn_00aea4d0;

/// The PC audio object's shutdown (`BSAudio`'s vtable entry at +8, unnamed in the engine map).
pub const AUDIO_SHUTDOWN: u32 = 0x00ae_a4d0;
/// `BSAudioManager::GetSingleton` (engine map).
const MANAGER: u32 = 0x00ad_9060;
/// The manager's audio thread object (`pUpdateThread`, +0x13c).
const UPDATE_THREAD: u32 = 0x13c;
/// The thread object's handle (`BSThread::m_ThreadHandle`, +0x1c) and its second semaphore
/// (`m_SuspendedSema`: count +0x3c, handle +0x40).
const THREAD_HANDLE: u32 = 0x1c;
const STOPPED_COUNT: u32 = 0x3c;
const STOPPED_HANDLE: u32 = 0x40;
/// The thread object's wake when suspended (`00ae78e0`), the message queue (`00adb1a0`), the
/// stop message (`MTERMINATE_THREAD`) and its default vector (`011f426c`, three floats), and
/// `BSThread`'s finish (`00aa64f0`).
const WAKE_THREAD: u32 = 0x00ae_78e0;
const QUEUE_MESSAGE: u32 = 0x00ad_b1a0;
const STOP_MESSAGE: u32 = 0x34;
const DEFAULT_MESSAGE_VECTOR: u32 = 0x011f_426c;
const THREAD_FINISH: u32 = 0x00aa_64f0;
/// Imports: `WaitForSingleObject` and `InterlockedDecrement`.
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INFINITE: u32 = 0xffff_ffff;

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
        stop_audio_thread_and_wait_for_its_end(e, manager);
    }
    fn_00aea4d0(e, this);
}

/// `StopAudioThread`'s steps (`00ada0f0`), with a wait for the thread's handle before the
/// thread is finished.
fn stop_audio_thread_and_wait_for_its_end(e: &mut Engine, manager: u32) {
    let thread = e.mem.u32(manager + UPDATE_THREAD);
    if thread != 0 {
        e.call(WAKE_THREAD, &args![thread]);
    }
    let [x, y, z] = [0, 4, 8].map(|at| e.global::<u32>(DEFAULT_MESSAGE_VECTOR + at));
    e.call(
        QUEUE_MESSAGE,
        &args![manager, STOP_MESSAGE, 0u32, 0u32, 0u32, 0u32, x, y, z],
    );
    let thread = e.mem.u32(manager + UPDATE_THREAD);
    if thread == 0 {
        return;
    }
    let stopped = e.mem.u32(thread + STOPPED_HANDLE);
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![stopped, INFINITE]);
    e.call(INTERLOCKED_DECREMENT, &args![thread + STOPPED_COUNT]);
    let handle = e.mem.u32(thread + THREAD_HANDLE);
    if handle != 0 {
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, INFINITE]);
    }
    e.call(THREAD_FINISH, &args![thread]);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    /// The audio object's global (`BSAudio *`), which `00adb1a0` and the stop message read.
    const AUDIO_GLOBAL: u32 = 0x011f_6d98;
    /// `BSAudioManager::Shutdown` (Xbox PDB), which deletes the thread object, and
    /// `BSAudioManager::ProcessMessage` (Xbox PDB).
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
    /// Imports: `ReleaseSemaphore`, `GetCurrentThreadId`, `CloseHandle`, `CoUninitialize`.
    const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
    const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
    const CLOSE_HANDLE: u32 = 0x00fd_f07c;
    const CO_UNINITIALIZE: u32 = 0x00fd_f464;
    /// The manager's `dwAudioThreadID`, and the two handles of the thread object here.
    const AUDIO_THREAD_ID: u32 = 0x138;
    const STOPPED_SEMAPHORE: u32 = 0x0000_5e3a;
    const AUDIO_THREAD: u32 = 0x0000_7a01;

    /// What the quit did, in order.
    #[derive(Debug, PartialEq)]
    enum Step {
        /// A message queued: its kind and `bInitialized` as it was queued.
        Queued(u32, u8),
        /// The audio thread's `ExitThread`.
        Exit,
        /// The wait for the stopped semaphore: whether the audio thread had released it.
        StoppedWait(bool),
        /// A wait for the audio thread's handle: whether the thread had ended.
        ThreadWait(bool),
        Close(u32),
        ManagerShutdown,
    }

    /// The audio object (initialized; `enabled` and `own_thread` give `bAudioEnabled` and
    /// `bMultiThread`), the manager and its thread object (which `BSAudioManager::Initialize`,
    /// `00ad9640`, makes whenever audio is on, with or without its own thread). The wait for the
    /// stopped semaphore is the audio thread's turn: it processes what was queued (the
    /// translation's `ProcessMessage`, on the thread the manager names as its audio thread) and
    /// the wait answers whether the semaphore was released.
    fn quit(row: bool, enabled: u8, own_thread: u8) -> (Engine, u32, Vec<Step>) {
        let mut e = Engine::new();
        e.on_open = Some(Rc::new(RefCell::new(
            |_: &mut Engine, _: u32, _: &[u32]| Some(Ret::default()),
        )));
        let steps: Rc<RefCell<Vec<Step>>> = Rc::default();
        let audio = e.mem.alloc(0x40);
        e.mem.set_u8(audio + 4, enabled);
        e.mem.set_u8(audio + 5, 1);
        e.mem.set_u8(audio + 6, own_thread);
        e.map(AUDIO_GLOBAL, 4);
        e.map(DEFAULT_MESSAGE_VECTOR, 12);
        e.mem.set_u32(AUDIO_GLOBAL, audio);
        let manager = e.mem.alloc(0x188);
        let thread = e.mem.alloc(0x4c);
        e.mem.set_u32(manager + UPDATE_THREAD, thread);
        let id = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
        e.mem.set_u32(manager + AUDIO_THREAD_ID, id);
        e.mem.set_u32(thread + STOPPED_HANDLE, STOPPED_SEMAPHORE);
        e.mem.set_u32(thread + THREAD_HANDLE, AUDIO_THREAD);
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
        let log = steps.clone();
        e.register_double(LIST_APPEND_POINTER, move |e, a| {
            let message = e.mem.u32(a[1]);
            appended.borrow_mut().push(message);
            let kind = e.mem.u32(message);
            log.borrow_mut()
                .push(Step::Queued(kind, e.mem.u8(audio + 5)));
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
        let exited = Rc::new(RefCell::new(false));
        let exit = exited.clone();
        let log = steps.clone();
        e.register_double(THREAD_STOP_STEP, move |_, _| {
            *exit.borrow_mut() = true;
            log.borrow_mut().push(Step::Exit);
            Ret::default()
        });
        let log = steps.clone();
        e.register_double(WAIT_FOR_SINGLE_OBJECT, move |e, a| {
            if a[0] == STOPPED_SEMAPHORE {
                let pending: Vec<u32> = queue.borrow_mut().drain(..).collect();
                for message in pending {
                    e.call(PROCESS_MESSAGE, &args![manager, message]);
                }
                let signalled = *released.borrow();
                log.borrow_mut().push(Step::StoppedWait(signalled));
            } else if a[0] == AUDIO_THREAD {
                let ended = *exited.borrow();
                log.borrow_mut().push(Step::ThreadWait(ended));
            }
            Ret::default()
        });
        let log = steps.clone();
        e.register_double(CLOSE_HANDLE, move |_, a| {
            log.borrow_mut().push(Step::Close(a[0]));
            1u32.into_ret()
        });
        let log = steps.clone();
        e.register_double(MANAGER_SHUTDOWN, move |_, _| {
            log.borrow_mut().push(Step::ManagerShutdown);
            Ret::default()
        });
        e.register_double(CO_UNINITIALIZE, |_, _| Ret::default());
        if row {
            install(&mut e);
        }
        e.call(AUDIO_SHUTDOWN, &args![audio]);
        let steps = steps.take();
        (e, audio, steps)
    }

    /// The stop message queued while `bInitialized` is set; the audio thread ends and releases
    /// the semaphore; its handle is waited for before it is closed and before the manager's
    /// shutdown deletes the thread object.
    #[test]
    fn with_the_row_quit_stops_the_audio_thread_and_waits_for_its_end_before_freeing_it() {
        let (e, audio, steps) = quit(true, 1, 1);
        assert_eq!(
            steps,
            vec![
                Step::Queued(STOP_MESSAGE, 1),
                Step::Exit,
                Step::StoppedWait(true),
                Step::ThreadWait(true),
                Step::Close(AUDIO_THREAD),
                Step::ManagerShutdown,
            ]
        );
        assert_eq!(
            e.mem.u8(audio + 6),
            0,
            "bMultiThread cleared by the stop message"
        );
        assert_eq!(e.mem.u8(audio + 5), 0, "bInitialized cleared");
    }

    #[test]
    fn without_the_row_the_stop_message_is_dropped_and_the_wait_never_ends_as_in_the_original() {
        let (e, audio, steps) = quit(false, 1, 1);
        assert_eq!(
            steps,
            vec![
                Step::StoppedWait(false),
                Step::Close(AUDIO_THREAD),
                Step::ManagerShutdown,
            ],
            "00adb1a0 queues nothing once bInitialized is clear: the original's wait has no end"
        );
        assert_eq!(e.mem.u8(audio + 6), 1);
    }

    /// Without the audio thread (`bMultiThreadAudio` off, the setting's default: nearly every
    /// quit) or with the audio off, the row runs the translation and nothing else: no stop
    /// message, no thread end, no wait for the thread.
    /// With the audio off the world still has the thread object and is initialized, which the
    /// game would not be: that is what lets the (off, own thread) case catch a row that stops
    /// checking `bAudioEnabled`. Keep it so.
    #[test]
    fn with_the_row_a_quit_without_the_audio_thread_is_the_translation() {
        for (enabled, own_thread) in [(1, 0), (0, 1), (0, 0)] {
            let (_, _, with_row) = quit(true, enabled, own_thread);
            let (_, _, without) = quit(false, enabled, own_thread);
            assert_eq!(
                with_row, without,
                "audio on {enabled}, own thread {own_thread}"
            );
            assert!(
                !with_row
                    .iter()
                    .any(|s| matches!(s, Step::Queued(..) | Step::Exit | Step::ThreadWait(_))),
                "audio on {enabled}, own thread {own_thread}: {with_row:?}"
            );
        }
    }
}
