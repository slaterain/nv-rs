//! `BSCore/bsthread_xenon` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSThread` wraps a Win32 thread: a critical section guards the handle,
//! `Initialize` creates the thread suspended or running and resumes it, the
//! thread runs the object's `ThreadProc` (vtable slot 1) through the start
//! routine `00aa64d0`. Win32 functions are called through their import
//! slots.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `BSThread`'s vtable (`.?AVBSThread@@` through its RTTI locator).
pub(crate) const BS_THREAD_VTABLE: u32 = 0x010a_27d4;

/// Import slot of `InitializeCriticalSection`.
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
/// Import slot of `DeleteCriticalSection`.
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
/// Import slot of `EnterCriticalSection`.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
/// Import slot of `LeaveCriticalSection`.
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
/// Import slot of `CloseHandle`.
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
/// Import slot of `GetCurrentThread`.
const GET_CURRENT_THREAD: u32 = 0x00fd_f120;
/// Import slot of `GetCurrentThreadId`.
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
/// Import slot of `CreateThread`.
const CREATE_THREAD: u32 = 0x00fd_f124;
/// Import slot of `ResumeThread`.
const RESUME_THREAD: u32 = 0x00fd_f158;
/// Import slot of `SetThreadPriority` (Win32).
const WIN32_SET_THREAD_PRIORITY: u32 = 0x00fd_f11c;

/// The thread start routine `Initialize` passes to `CreateThread`.
const THREAD_START: u32 = 0x00aa_64d0;
/// `CREATE_SUSPENDED`, the creation flag `Initialize` passes when asked.
const CREATE_SUSPENDED: u32 = 4;

crate::image! {
    /// `BSThread` (Xbox PDB), 0x40 bytes on the Xbox. On the PC the critical
    /// section is a 0x18-byte `CRITICAL_SECTION`, so the fields after it
    /// sit 0x10 lower than the PDB says (offsets from the PC code).
    pub struct BSThread / BSThreadImage: 0x30 {
0x00 vtable: u32,
0x04 CriticalSection: u32,
0x8 reserved_8: [u8; 20],
0x1C m_ThreadHandle: u32,
0x20 m_ParentHandle: u32,
0x24 m_ThreadID: u32,
0x28 m_ParentID: u32,
0x2C bThreadIsActive: bool,
0x2d reserved_2d: [u8; 3],
}
}

fn critical_section(this: Ptr<BSThread>) -> u32 {
    this.addr().wrapping_add(BSThread::CriticalSection.off)
}

// Typed from 00aa6360
/// `BSThread::BSThread` (Xbox PDB): sets the vtable, initializes the
/// critical section and clears the handles, ids and the active flag.
pub fn bs_thread_bs_thread(e: &mut Engine, this: Ptr<BSThread>) -> Ptr<BSThread> {
    e.set(this, BSThread::vtable, BS_THREAD_VTABLE);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![critical_section(this)]);
    e.set(this, BSThread::m_ThreadHandle, 0);
    e.set(this, BSThread::m_ParentHandle, 0);
    e.set(this, BSThread::m_ThreadID, 0);
    e.set(this, BSThread::m_ParentID, 0);
    e.set(this, BSThread::bThreadIsActive, false);
    this
}

// Typed from 00aa63c0
// Translation incomplete: 00aa63c0 - the FS:[0] exception-unwinding frame is not translated
/// The `BSThread` destructor body (no name in the engine map; the vtable it
/// stores is `BSThread`'s): resets the vtable, closes the thread handle
/// (`00aa64f0`) and deletes the critical section.
pub fn fn_00aa63c0(e: &mut Engine, this: Ptr<BSThread>) {
    e.set(this, BSThread::vtable, BS_THREAD_VTABLE);
    typed_call!(FAMILY, 0x00aa_64f0, fn_00aa64f0(e, this));
    e.call(DELETE_CRITICAL_SECTION, &args![critical_section(this)]);
}

// Typed from 00aa6430
/// `BSThread::Initialize` (Xbox PDB): if no thread exists yet, records the
/// creator's thread handle and id, creates the thread (`stack_size`, start
/// routine `00aa64d0` with this object, suspended when `create_suspended`),
/// then under the critical section sets the priority to -1, marks the
/// thread active and resumes it. The second word is never read.
pub fn bs_thread_initialize(
    e: &mut Engine,
    this: Ptr<BSThread>,
    stack_size: u32,
    _unused_2: u32,
    create_suspended: bool,
) {
    if e.get(this, BSThread::m_ThreadHandle) != 0 {
        return;
    }
    let parent_handle = e.call(GET_CURRENT_THREAD, &[]).u32();
    e.set(this, BSThread::m_ParentHandle, parent_handle);
    let parent_id = e.call(GET_CURRENT_THREAD_ID, &[]).u32();
    e.set(this, BSThread::m_ParentID, parent_id);
    let flags = if create_suspended {
        CREATE_SUSPENDED
    } else {
        0
    };
    let thread_id_out = this.addr().wrapping_add(BSThread::m_ThreadID.off);
    let handle = e
        .call(
            CREATE_THREAD,
            &args![0u32, stack_size, THREAD_START, this, flags, thread_id_out],
        )
        .u32();
    e.set(this, BSThread::m_ThreadHandle, handle);
    e.call(ENTER_CRITICAL_SECTION, &args![critical_section(this)]);
    typed_call!(
        FAMILY,
        0x00aa_6560,
        bs_thread_set_thread_priority(e, this, -1)
    );
    e.set(this, BSThread::bThreadIsActive, true);
    let handle = e.get(this, BSThread::m_ThreadHandle);
    e.call(RESUME_THREAD, &args![handle]);
    e.call(LEAVE_CRITICAL_SECTION, &args![critical_section(this)]);
}

// Typed from 00aa64d0
/// The thread start routine (`__stdcall`, one word): calls the thread
/// object's `ThreadProc` (vtable +0x04) and returns its result as the
/// thread's exit code.
pub fn fn_00aa64d0(e: &mut Engine, thread: Ptr<BSThread>) -> u32 {
    e.vcall(thread.addr(), 0x04, &[]).u32()
}

// Typed from 00aa64f0
/// Closes the thread: if there is a handle, clears the active flag, then
/// under the critical section closes the handle and clears it.
pub fn fn_00aa64f0(e: &mut Engine, this: Ptr<BSThread>) {
    if e.get(this, BSThread::m_ThreadHandle) == 0 {
        return;
    }
    e.set(this, BSThread::bThreadIsActive, false);
    e.call(ENTER_CRITICAL_SECTION, &args![critical_section(this)]);
    let handle = e.get(this, BSThread::m_ThreadHandle);
    e.call(CLOSE_HANDLE, &args![handle]);
    e.set(this, BSThread::m_ThreadHandle, 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![critical_section(this)]);
}

// Typed from 00aa6540
/// `BSThread::SetName` (Xbox PDB): does nothing on the PC (one word, unread).
pub fn bs_thread_set_name(_e: &mut Engine, _this: Ptr<BSThread>, _unused_1: u32) {}

// Typed from 00aa6550
/// `BSThread::SetThreadProcessor` (Xbox PDB): does nothing on the PC (one
/// word, unread).
pub fn bs_thread_set_thread_processor(_e: &mut Engine, _this: Ptr<BSThread>, _unused_1: u32) {}

// Typed from 00aa6560
/// `BSThread::SetThreadPriority` (Xbox PDB): sets the Win32 priority of the
/// thread when it has a handle.
pub fn bs_thread_set_thread_priority(e: &mut Engine, this: Ptr<BSThread>, priority: i32) {
    let handle = e.get(this, BSThread::m_ThreadHandle);
    if handle != 0 {
        e.call(WIN32_SET_THREAD_PRIORITY, &args![handle, priority]);
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_6360,
            bs_thread_bs_thread(Ptr<BSThread>) -> Ptr<BSThread>
        ),
        entry!(0x00aa_63c0, fn_00aa63c0(Ptr<BSThread>)),
        entry!(
            0x00aa_6430,
            bs_thread_initialize(Ptr<BSThread>, u32, u32, bool)
        ),
        entry!(0x00aa_64d0, fn_00aa64d0(Ptr<BSThread>) -> u32),
        entry!(0x00aa_64f0, fn_00aa64f0(Ptr<BSThread>)),
        entry!(0x00aa_6540, bs_thread_set_name(Ptr<BSThread>, u32)),
        entry!(
            0x00aa_6550,
            bs_thread_set_thread_processor(Ptr<BSThread>, u32)
        ),
        entry!(
            0x00aa_6560,
            bs_thread_set_thread_priority(Ptr<BSThread>, i32)
        ),
    ]
}
