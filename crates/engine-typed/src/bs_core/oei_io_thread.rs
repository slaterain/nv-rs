//! `BSCore/oei_io_thread` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `OEI::IO` runs C file operations (`fseek`, `fread`, `fwrite`) on one
//! "Serialized IO Thread". A caller builds an `IO_Request` on its stack,
//! takes a wait semaphore from a pool of 32, queues the request (under a
//! critical section), signals the thread's request semaphore and waits on
//! its own semaphore until the thread has run the request and released it.
//! A request of type 4 makes the thread release the shutdown semaphore and
//! end.
//!
//! The globals (`011f6bf0` to `011f6c08`) are named here by the role the
//! code gives them; the exe has no names for them.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::units::platform::MEMORY_MANAGER;

/// `MemoryManager::Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`).
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `BSThread::BSThread` (Xbox PDB, `00aa6360`, `this` only).
const BS_THREAD_CONSTRUCTOR: u32 = 0x00aa_6360;
/// `BSThread`'s destructor body (`00aa63c0`, `this` only).
const BS_THREAD_DESTRUCTOR: u32 = 0x00aa_63c0;
/// `BSThread::Initialize` (Xbox PDB, `00aa6430`): `this`, stack size, name,
/// one more word.
const BS_THREAD_INITIALIZE: u32 = 0x00aa_6430;
/// `00aa64f0` (`bsthread_xenon` range, `this` only): called on the IO
/// thread at shutdown, before it is deleted.
const BS_THREAD_SHUTDOWN: u32 = 0x00aa_64f0;
/// `BSThread::SetThreadProcessor` (Xbox PDB, `00aa6550`): `this`, processor.
const BS_THREAD_SET_THREAD_PROCESSOR: u32 = 0x00aa_6550;
/// `_eh_vector_constructor_iterator_` (CRT: block, element size, count,
/// constructor, destructor).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
/// `_eh_vector_destructor_iterator_` (CRT: block, element size, count,
/// destructor).
const VECTOR_DESTRUCTOR_ITERATOR: u32 = 0x00ec_5fce;
/// The constructor (`0078d3b0`) and destructor (`0055a2d0`) the semaphore
/// array's iterators run on each 12-byte element.
const SEMAPHORE_CONSTRUCTOR: u32 = 0x0078_d3b0;
const SEMAPHORE_DESTRUCTOR: u32 = 0x0055_a2d0;
/// `fseek`, `fread`, `fwrite` (CRT, cdecl).
const FSEEK: u32 = 0x00ec_b65a;
const FREAD: u32 = 0x00ec_b3a8;
const FWRITE: u32 = 0x00ec_b086;

/// Import slots (`kernel32`, stdcall).
const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
/// `INFINITE` (the wait's timeout).
const INFINITE: u32 = 0xffff_ffff;

/// The IO thread (`IO_Thread*`).
pub const IO_THREAD: u32 = 0x011f_6bf0;
/// The semaphore the thread waits on: released once per queued request
/// (`BSSemaphore*`, maximum count 0xffff).
pub const REQUEST_SEMAPHORE: u32 = 0x011f_6bf4;
/// The semaphore the thread releases when it ends (`BSSemaphore*`,
/// maximum count 1).
pub const SHUTDOWN_SEMAPHORE: u32 = 0x011f_6bf8;
/// The critical section (`CRITICAL_SECTION*`, 0x18 bytes) guarding both
/// lists.
pub const LIST_LOCK: u32 = 0x011f_6bfc;
/// The queued requests (`BSList<OEI::IO::IO_Request *>*`).
pub const REQUEST_LIST: u32 = 0x011f_6c00;
/// The wait semaphores not in use (`BSList<BSSemaphore *>*`).
pub const SEMAPHORE_LIST: u32 = 0x011f_6c04;
/// The array of 32 wait semaphores (`BSSemaphore*`, its count in the word
/// before it).
pub const SEMAPHORE_ARRAY: u32 = 0x011f_6c08;
/// Wait semaphores in the array.
const SEMAPHORE_COUNT: u32 = 0x20;

/// Vtables (RTTI checked): `BSListBase`, `BSPointerListBase` and `BSList`
/// of `OEI::IO::IO_Request *` and of `BSSemaphore *`, and `IO_Thread`.
const REQUEST_LIST_BASE_VTABLE: u32 = 0x010a_29b0;
const REQUEST_POINTER_LIST_BASE_VTABLE: u32 = 0x010a_29a0;
const REQUEST_LIST_VTABLE: u32 = 0x010a_2990;
const SEMAPHORE_LIST_BASE_VTABLE: u32 = 0x010a_2980;
const SEMAPHORE_POINTER_LIST_BASE_VTABLE: u32 = 0x010a_2970;
const SEMAPHORE_LIST_VTABLE: u32 = 0x010a_2960;
const IO_THREAD_VTABLE: u32 = 0x010a_29c0;
/// `"Serialized IO Thread"`.
const THREAD_NAME: u32 = 0x010a_2944;

/// List vtable slots: `NewItem` (+4) and `DeleteItem` (+8).
const SLOT_NEW_ITEM: u32 = 0x04;
const SLOT_DELETE_ITEM: u32 = 0x08;

/// `IO_Request_Type` values the thread handles.
const REQUEST_SEEK: u32 = 1;
const REQUEST_READ: u32 = 2;
const REQUEST_WRITE: u32 = 3;
const REQUEST_QUIT: u32 = 4;

crate::image! {
    /// `OEI::IO::IO_Request` (Xbox PDB, 0x24 bytes there); 0x1C bytes on the
    /// PC, which has no `m_hFile` and `m_bWinResult`. Offsets are the PC
    /// code's.
    pub struct IoRequest / IoRequestImage: 0x1C {
0x00 m_pFile: u32,
0x04 m_eType: u32,
0x08 m_eWhence: u32,
0x0C m_pMemory: u32,
0x10 m_uiSize: u32,
0x14 m_wait_handle: u32,
0x18 result: u32,
}

    /// `BSListBase<T>` (Xbox PDB), 0x10 bytes: the layout of every list
    /// instance here.
    pub struct BSListBase / BSListBaseImage: 0x10 {
0x0 reserved_0: [u8; 4],
0x04 m_pkHead: u32,
0x08 m_pkTail: u32,
0x0C m_uiCount: u32,
}

    /// `BSListItem<T>` (Xbox PDB), 0x0C bytes.
    pub struct BSListItem / BSListItemImage: 0x0C {
0x00 m_pkNext: u32,
0x04 m_pkPrev: u32,
0x08 m_element: u32,
}
}

/// `BSSemaphore::iCount` (Xbox PDB) +0x00, `hSemaphore` +0x04, `iMaxCount`
/// +0x08 (the PC code uses the same offsets).
const SEMAPHORE_COUNT_FIELD: u32 = 0x00;
const SEMAPHORE_HANDLE_FIELD: u32 = 0x04;
const SEMAPHORE_MAX_FIELD: u32 = 0x08;

/// The inlined `BSSemaphore` wait: waits on the handle, then decrements the
/// count.
fn semaphore_wait(e: &mut Engine, semaphore: u32) {
    let handle = e.mem.u32(semaphore.wrapping_add(SEMAPHORE_HANDLE_FIELD));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, INFINITE]);
    e.call(INTERLOCKED_DECREMENT, &args![semaphore]);
}

/// The inlined `BSSemaphore` signal: releases the handle once, then
/// increments the count.
fn semaphore_signal(e: &mut Engine, semaphore: u32) {
    let handle = e.mem.u32(semaphore.wrapping_add(SEMAPHORE_HANDLE_FIELD));
    e.call(RELEASE_SEMAPHORE, &args![handle, 1u32, 0u32]);
    e.call(INTERLOCKED_INCREMENT, &args![semaphore]);
}

/// The inlined `BSSemaphore` constructor on a fresh 12-byte block.
fn semaphore_construct(e: &mut Engine, semaphore: u32, max_count: u32) {
    e.mem
        .set_u32(semaphore.wrapping_add(SEMAPHORE_COUNT_FIELD), 0);
    e.mem
        .set_u32(semaphore.wrapping_add(SEMAPHORE_MAX_FIELD), max_count);
    let initial = e.mem.u32(semaphore.wrapping_add(SEMAPHORE_COUNT_FIELD));
    let max = e.mem.u32(semaphore.wrapping_add(SEMAPHORE_MAX_FIELD));
    let handle = e
        .call(CREATE_SEMAPHORE_A, &args![0u32, initial, max, 0u32])
        .u32();
    e.mem
        .set_u32(semaphore.wrapping_add(SEMAPHORE_HANDLE_FIELD), handle);
}

/// The inlined `BSList` constructor: the three vtables in order, then an
/// empty list.
fn list_construct(e: &mut Engine, list: u32, vtables: [u32; 3]) {
    let l: Ptr<BSListBase> = Ptr::new(list);
    e.mem.set_u32(list, vtables[0]);
    e.set(l, BSListBase::m_uiCount, 0);
    e.set(l, BSListBase::m_pkHead, 0);
    e.set(l, BSListBase::m_pkTail, 0);
    e.mem.set_u32(list, vtables[1]);
    e.mem.set_u32(list, vtables[2]);
}

fn allocate(e: &mut Engine, size: u32) -> u32 {
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32()
}

fn deallocate(e: &mut Engine, block: u32) {
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

fn enter_list_lock(e: &mut Engine) {
    let section = e.global::<u32>(LIST_LOCK);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
}

fn leave_list_lock(e: &mut Engine) {
    let section = e.global::<u32>(LIST_LOCK);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
}

/// A new item from the list (`NewItem`, slot +4) holding `element`, added at
/// the tail.
fn queue_request(e: &mut Engine, request: u32) {
    let list = e.global::<u32>(REQUEST_LIST);
    let item = e.vcall(list, SLOT_NEW_ITEM, &args![]).u32();
    e.set(Ptr::<BSListItem>::new(item), BSListItem::m_element, request);
    typed_call!(FAMILY, 0x00aa_8b80, fn_00aa8b80(e, Ptr::new(list), item));
}

// Typed from 00aa7eb0
/// `OEI::IO::initialize` (Xbox PDB): creates the request semaphore (maximum
/// 0xffff), the shutdown semaphore (maximum 1), the critical section, the
/// request and semaphore lists and the array of 32 wait semaphores (each
/// added to the semaphore list's head), then the IO thread, which it
/// starts as "Serialized IO Thread" with a 0x4000-byte stack. A failed
/// allocation leaves its global null.
// Translation incomplete: 00aa7eb0 - SEH exception unwinding is unsupported.
pub fn oei_io_initialize(e: &mut Engine) {
    let semaphore = allocate(e, 0xc);
    if semaphore != 0 {
        semaphore_construct(e, semaphore, 0xffff);
    }
    e.set_global(REQUEST_SEMAPHORE, semaphore);

    let semaphore = allocate(e, 0xc);
    if semaphore != 0 {
        semaphore_construct(e, semaphore, 1);
    }
    e.set_global(SHUTDOWN_SEMAPHORE, semaphore);

    let section = allocate(e, 0x18);
    if section != 0 {
        e.call(INITIALIZE_CRITICAL_SECTION, &args![section]);
    }
    e.set_global(LIST_LOCK, section);

    let list = allocate(e, 0x10);
    if list != 0 {
        list_construct(
            e,
            list,
            [
                REQUEST_LIST_BASE_VTABLE,
                REQUEST_POINTER_LIST_BASE_VTABLE,
                REQUEST_LIST_VTABLE,
            ],
        );
    }
    e.set_global(REQUEST_LIST, list);

    let list = allocate(e, 0x10);
    if list != 0 {
        list_construct(
            e,
            list,
            [
                SEMAPHORE_LIST_BASE_VTABLE,
                SEMAPHORE_POINTER_LIST_BASE_VTABLE,
                SEMAPHORE_LIST_VTABLE,
            ],
        );
    }
    e.set_global(SEMAPHORE_LIST, list);

    let block = allocate(e, 0x184);
    let mut array = 0;
    if block != 0 {
        e.mem.set_u32(block, SEMAPHORE_COUNT);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0xcu32,
                SEMAPHORE_COUNT,
                SEMAPHORE_CONSTRUCTOR,
                SEMAPHORE_DESTRUCTOR
            ],
        );
        array = block + 4;
    }
    e.set_global(SEMAPHORE_ARRAY, array);

    for i in 0..SEMAPHORE_COUNT {
        e.with_stack(4, |e, element| {
            let semaphore = (i * 0xc).wrapping_add(e.global::<u32>(SEMAPHORE_ARRAY));
            e.mem.set_u32(element.addr(), semaphore);
            let list = e.global::<u32>(SEMAPHORE_LIST);
            typed_call!(FAMILY, 0x00aa_8a40, fn_00aa8a40(e, Ptr::new(list), element));
        });
    }

    let block = allocate(e, 0x30);
    let thread = if block != 0 {
        typed_call!(FAMILY, 0x00aa_8410, fn_00aa8410(e, Ptr::new(block))).addr()
    } else {
        0
    };
    e.set_global(IO_THREAD, thread);
    let thread = e.global::<u32>(IO_THREAD);
    e.call(
        BS_THREAD_INITIALIZE,
        &args![thread, 0x4000u32, THREAD_NAME, 0u32],
    );
}

// Typed from 00aa81d0
/// Shuts the IO thread down: queues a quit request, waits on the shutdown
/// semaphore, calls `00aa64f0` on the thread, deletes the thread, the
/// semaphore array, both lists (through their scalar deleting destructors),
/// the critical section and both semaphores (closing their handles), and
/// clears each global.
pub fn fn_00aa81d0(e: &mut Engine) {
    e.with_stack(0x1c, |e, local| {
        let request: Ptr<IoRequest> = local.cast();
        e.set(request, IoRequest::m_pFile, 0);
        e.set(request, IoRequest::m_eType, 0);
        e.set(request, IoRequest::m_pMemory, 0);
        e.set(request, IoRequest::m_wait_handle, 0);
        e.set(request, IoRequest::m_eType, REQUEST_QUIT);
        typed_call!(FAMILY, 0x00aa_86b0, fn_00aa86b0(e, local));
    });
    let shutdown = e.global::<u32>(SHUTDOWN_SEMAPHORE);
    semaphore_wait(e, shutdown);
    let thread = e.global::<u32>(IO_THREAD);
    e.call(BS_THREAD_SHUTDOWN, &args![thread]);

    let thread = e.global::<u32>(IO_THREAD);
    if thread != 0 {
        e.vcall(thread, 0, &args![1u32]);
    }
    e.set_global(IO_THREAD, 0u32);

    let array = e.global::<u32>(SEMAPHORE_ARRAY);
    if array != 0 {
        typed_call!(FAMILY, 0x00aa_8850, fn_00aa8850(e, Ptr::new(array), 3));
    }
    e.set_global(SEMAPHORE_ARRAY, 0u32);

    let list = e.global::<u32>(SEMAPHORE_LIST);
    if list != 0 {
        e.vcall(list, 0, &args![1u32]);
    }
    e.set_global(SEMAPHORE_LIST, 0u32);

    let list = e.global::<u32>(REQUEST_LIST);
    if list != 0 {
        e.vcall(list, 0, &args![1u32]);
    }
    e.set_global(REQUEST_LIST, 0u32);

    let section = e.global::<u32>(LIST_LOCK);
    if section != 0 {
        e.call(DELETE_CRITICAL_SECTION, &args![section]);
        deallocate(e, section);
    }
    e.set_global(LIST_LOCK, 0u32);

    for global in [SHUTDOWN_SEMAPHORE, REQUEST_SEMAPHORE] {
        let semaphore = e.global::<u32>(global);
        if semaphore != 0 {
            let handle = e.mem.u32(semaphore.wrapping_add(SEMAPHORE_HANDLE_FIELD));
            e.call(CLOSE_HANDLE, &args![handle]);
            deallocate(e, semaphore);
        }
        e.set_global(global, 0u32);
    }
}

// Typed from 00aa8410
/// `IO_Thread`'s constructor: the `BSThread` constructor, then the
/// `IO_Thread` vtable. Returns `this`.
pub fn fn_00aa8410(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BS_THREAD_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), IO_THREAD_VTABLE);
    this
}

// Typed from 00aa8430
/// `OEI::IO::IO_Thread::ThreadProc` (Xbox PDB): runs on processor 1; for
/// each signal of the request semaphore takes the first queued request and
/// runs it (1: `fseek(file, size, whence)`, 2: `fread(memory, 1, size,
/// file)`, 3: `fwrite(memory, 1, size, file)`, storing the result; other
/// types do nothing), then signals the request's wait semaphore if it has
/// one. A type-4 request signals the shutdown semaphore instead and ends
/// the loop. Returns 0.
pub fn oei_io_io_thread_thread_proc(e: &mut Engine, this: Ptr) -> u32 {
    e.call(BS_THREAD_SET_THREAD_PROCESSOR, &args![this, 1u32]);
    loop {
        let semaphore = e.global::<u32>(REQUEST_SEMAPHORE);
        semaphore_wait(e, semaphore);
        enter_list_lock(e);
        let list = e.global::<u32>(REQUEST_LIST);
        let request: Ptr<IoRequest> = Ptr::new(typed_call!(
            FAMILY,
            0x00aa_8a80,
            fn_00aa8a80(e, Ptr::new(list))
        ));
        leave_list_lock(e);
        let mut quit = false;
        match e.get(request, IoRequest::m_eType) {
            REQUEST_SEEK => {
                let whence = e.get(request, IoRequest::m_eWhence);
                let offset = e.get(request, IoRequest::m_uiSize);
                let file = e.get(request, IoRequest::m_pFile);
                let result = e.call(FSEEK, &args![file, offset, whence]).u32();
                e.set(request, IoRequest::result, result);
            }
            REQUEST_READ => {
                let file = e.get(request, IoRequest::m_pFile);
                let size = e.get(request, IoRequest::m_uiSize);
                let memory = e.get(request, IoRequest::m_pMemory);
                let result = e.call(FREAD, &args![memory, 1u32, size, file]).u32();
                e.set(request, IoRequest::result, result);
            }
            REQUEST_WRITE => {
                let file = e.get(request, IoRequest::m_pFile);
                let size = e.get(request, IoRequest::m_uiSize);
                let memory = e.get(request, IoRequest::m_pMemory);
                let result = e.call(FWRITE, &args![memory, 1u32, size, file]).u32();
                e.set(request, IoRequest::result, result);
            }
            REQUEST_QUIT => quit = true,
            _ => {}
        }
        if quit {
            let shutdown = e.global::<u32>(SHUTDOWN_SEMAPHORE);
            semaphore_signal(e, shutdown);
            return 0;
        }
        let wait = e.get(request, IoRequest::m_wait_handle);
        if wait != 0 {
            semaphore_signal(e, wait);
        }
    }
}

/// Builds a request on the stack (the words the three wrappers clear
/// first, then type, file, memory, size and whence as given), runs it
/// through [`fn_00aa8740`] and returns its result.
fn run_request(
    e: &mut Engine,
    kind: u32,
    file: u32,
    memory: Option<u32>,
    size: u32,
    whence: Option<u32>,
) -> u32 {
    e.with_stack(0x1c, |e, local| {
        let request: Ptr<IoRequest> = local.cast();
        e.set(request, IoRequest::m_pFile, 0);
        e.set(request, IoRequest::m_eType, 0);
        e.set(request, IoRequest::m_pMemory, 0);
        e.set(request, IoRequest::m_wait_handle, 0);
        e.set(request, IoRequest::m_eType, kind);
        e.set(request, IoRequest::m_pFile, file);
        if let Some(whence) = whence {
            e.set(request, IoRequest::m_eWhence, whence);
        }
        if let Some(memory) = memory {
            e.set(request, IoRequest::m_pMemory, memory);
        }
        e.set(request, IoRequest::m_uiSize, size);
        typed_call!(FAMILY, 0x00aa_8740, fn_00aa8740(e, local));
        e.get(request, IoRequest::result)
    })
}

// Typed from 00aa85c0
/// Seeks `file` on the IO thread (request type 1: offset, whence) and
/// returns `fseek`'s result.
pub fn fn_00aa85c0(e: &mut Engine, file: u32, offset: u32, whence: u32) -> u32 {
    run_request(e, REQUEST_SEEK, file, None, offset, Some(whence))
}

// Typed from 00aa8610
/// Reads `size` bytes of `file` into `memory` on the IO thread (request
/// type 2) and returns `fread`'s result. The second word (in `fread`'s
/// element-size position) is not read; the thread always passes 1.
pub fn fn_00aa8610(e: &mut Engine, memory: u32, _unused_1: u32, size: u32, file: u32) -> u32 {
    run_request(e, REQUEST_READ, file, Some(memory), size, None)
}

// Typed from 00aa8660
/// Writes `size` bytes from `memory` to `file` on the IO thread (request
/// type 3) and returns `fwrite`'s result. The second word is not read.
pub fn fn_00aa8660(e: &mut Engine, memory: u32, _unused_1: u32, size: u32, file: u32) -> u32 {
    run_request(e, REQUEST_WRITE, file, Some(memory), size, None)
}

// Typed from 00aa86b0
/// Queues a request without waiting for it: adds it at the request list's
/// tail (under the critical section) and signals the request semaphore.
pub fn fn_00aa86b0(e: &mut Engine, request: Ptr) {
    enter_list_lock(e);
    queue_request(e, request.addr());
    leave_list_lock(e);
    let semaphore = e.global::<u32>(REQUEST_SEMAPHORE);
    semaphore_signal(e, semaphore);
}

// Typed from 00aa8740
/// Runs a request and waits for it: takes a wait semaphore from the
/// semaphore list's head into the request and queues the request (under
/// the critical section), signals the request semaphore, waits on the wait
/// semaphore, then puts the semaphore back at the list's head.
pub fn fn_00aa8740(e: &mut Engine, request: Ptr) {
    let request: Ptr<IoRequest> = request.cast();
    enter_list_lock(e);
    let list = e.global::<u32>(SEMAPHORE_LIST);
    let semaphore = typed_call!(FAMILY, 0x00aa_8a80, fn_00aa8a80(e, Ptr::new(list)));
    e.set(request, IoRequest::m_wait_handle, semaphore);
    queue_request(e, request.addr());
    leave_list_lock(e);
    let signal = e.global::<u32>(REQUEST_SEMAPHORE);
    semaphore_signal(e, signal);
    let wait = e.get(request, IoRequest::m_wait_handle);
    semaphore_wait(e, wait);
    enter_list_lock(e);
    let list = e.global::<u32>(SEMAPHORE_LIST);
    let item = e.vcall(list, SLOT_NEW_ITEM, &args![]).u32();
    let wait = e.get(request, IoRequest::m_wait_handle);
    e.set(Ptr::<BSListItem>::new(item), BSListItem::m_element, wait);
    typed_call!(FAMILY, 0x00aa_8c40, fn_00aa8c40(e, Ptr::new(list), item));
    leave_list_lock(e);
}

// Typed from 00aa8850
/// `BSSemaphore`'s vector deleting destructor: with flag 2, destroys the
/// array (`count` in the word before it) through the CRT iterator, frees
/// the block with flag 1, and returns the block; otherwise closes the one
/// semaphore's handle, frees it with flag 1, and returns `this`.
pub fn fn_00aa8850(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    if flags & 2 != 0 {
        let count = e.mem.u32(this.addr().wrapping_sub(4));
        e.call(
            VECTOR_DESTRUCTOR_ITERATOR,
            &args![this, 0xcu32, count, SEMAPHORE_DESTRUCTOR],
        );
        let block = this.addr().wrapping_sub(4);
        if flags & 1 != 0 {
            deallocate(e, block);
        }
        return Ptr::new(block);
    }
    let handle = e.mem.u32(this.addr().wrapping_add(SEMAPHORE_HANDLE_FIELD));
    e.call(CLOSE_HANDLE, &args![handle]);
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

/// The pointer-list destructors' shared body: empties the list between the
/// two base vtables, then frees with flag 1.
fn pointer_list_destroy(e: &mut Engine, this: Ptr, flags: u32, vtables: [u32; 2]) -> Ptr {
    e.mem.set_u32(this.addr(), vtables[0]);
    typed_call!(
        FAMILY,
        0x00aa_8be0,
        bs_list_base_io_request_remove_all(e, this.cast())
    );
    e.mem.set_u32(this.addr(), vtables[1]);
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

// Typed from 00aa88d0
/// `BSPointerListBase<OEI::IO::IO_Request *>::scalar deleting destructor`
/// (Xbox PDB), the first slot of `BSList<OEI::IO::IO_Request *>`'s vtable:
/// empties the list, restores the base vtables and frees with flag 1.
/// Returns `this`.
// Translation incomplete: 00aa88d0 - SEH exception unwinding is unsupported.
pub fn bs_pointer_list_base_io_request_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    pointer_list_destroy(
        e,
        this,
        flags,
        [REQUEST_POINTER_LIST_BASE_VTABLE, REQUEST_LIST_BASE_VTABLE],
    )
}

// Typed from 00aa8950
/// `BSList<BSSemaphore *>::scalar deleting destructor` (Xbox PDB): empties
/// the list (through the shared `RemoveAll`), restores the base vtables
/// and frees with flag 1. Returns `this`.
// Translation incomplete: 00aa8950 - SEH exception unwinding is unsupported.
pub fn bs_list_bs_semaphore_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    pointer_list_destroy(
        e,
        this,
        flags,
        [
            SEMAPHORE_POINTER_LIST_BASE_VTABLE,
            SEMAPHORE_LIST_BASE_VTABLE,
        ],
    )
}

// Typed from 00aa89d0
/// `IO_Thread`'s scalar deleting destructor: the `BSThread` destructor
/// body (`00aa63c0`), then frees with flag 1. Returns `this`.
pub fn fn_00aa89d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(BS_THREAD_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

// Typed from 00aa8a00
/// `BSListBase<OEI::IO::IO_Request *>`'s destructor: restores its vtable.
pub fn fn_00aa8a00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), REQUEST_LIST_BASE_VTABLE);
}

// Typed from 00aa8a20
/// `BSListBase<BSSemaphore *>`'s destructor: restores its vtable.
pub fn fn_00aa8a20(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SEMAPHORE_LIST_BASE_VTABLE);
}

// Typed from 00aa8a40
/// Adds `*element` at the list's head in a new item (`NewItem`, slot +4).
pub fn fn_00aa8a40(e: &mut Engine, this: Ptr<BSListBase>, element: Ptr) {
    let item = e.vcall(this.addr(), SLOT_NEW_ITEM, &args![]).u32();
    let value = e.mem.u32(element.addr());
    e.set(Ptr::<BSListItem>::new(item), BSListItem::m_element, value);
    typed_call!(FAMILY, 0x00aa_8c40, fn_00aa8c40(e, this, item));
}

// Typed from 00aa8a80
/// Removes the list's head item (the list must not be empty), deletes it
/// (`DeleteItem`, slot +8) and returns its element.
pub fn fn_00aa8a80(e: &mut Engine, this: Ptr<BSListBase>) -> u32 {
    let item: Ptr<BSListItem> = Ptr::new(e.get(this, BSListBase::m_pkHead));
    let next = e.get(item, BSListItem::m_pkNext);
    e.set(this, BSListBase::m_pkHead, next);
    if next != 0 {
        e.set(Ptr::<BSListItem>::new(next), BSListItem::m_pkPrev, 0);
    } else {
        e.set(this, BSListBase::m_pkTail, 0);
    }
    let element = e.get(item, BSListItem::m_element);
    e.vcall(this.addr(), SLOT_DELETE_ITEM, &args![item]);
    let count = e.get(this, BSListBase::m_uiCount).wrapping_sub(1);
    e.set(this, BSListBase::m_uiCount, count);
    element
}

// Typed from 00aa8b00
/// `NewItem` of both lists: allocates a 12-byte item (`this` is not read).
pub fn fn_00aa8b00(e: &mut Engine, _this: Ptr) -> u32 {
    allocate(e, 0xc)
}

// Typed from 00aa8b20
/// `BSListBase<OEI::IO::IO_Request *>::scalar deleting destructor` (Xbox
/// PDB): restores the vtable and frees with flag 1. Returns `this`.
pub fn bs_list_base_io_request_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), REQUEST_LIST_BASE_VTABLE);
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

// Typed from 00aa8b50
/// `BSListBase<BSSemaphore *>`'s scalar deleting destructor: restores the
/// vtable and frees with flag 1. Returns `this`.
pub fn fn_00aa8b50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), SEMAPHORE_LIST_BASE_VTABLE);
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

// Typed from 00aa8b80
/// Links `item` at the list's tail and counts it.
pub fn fn_00aa8b80(e: &mut Engine, this: Ptr<BSListBase>, item: u32) {
    let node: Ptr<BSListItem> = Ptr::new(item);
    e.set(node, BSListItem::m_pkNext, 0);
    let tail = e.get(this, BSListBase::m_pkTail);
    e.set(node, BSListItem::m_pkPrev, tail);
    if tail != 0 {
        e.set(Ptr::<BSListItem>::new(tail), BSListItem::m_pkNext, item);
    } else {
        e.set(this, BSListBase::m_pkHead, item);
    }
    e.set(this, BSListBase::m_pkTail, item);
    let count = e.get(this, BSListBase::m_uiCount).wrapping_add(1);
    e.set(this, BSListBase::m_uiCount, count);
}

// Typed from 00aa8be0
/// `BSListBase<OEI::IO::IO_Request *>::RemoveAll` (Xbox PDB; both lists
/// share it): deletes every item (`DeleteItem`, slot +8) from the head and
/// empties the list.
pub fn bs_list_base_io_request_remove_all(e: &mut Engine, this: Ptr<BSListBase>) {
    let mut item = e.get(this, BSListBase::m_pkHead);
    while item != 0 {
        let current = item;
        item = e.get(Ptr::<BSListItem>::new(current), BSListItem::m_pkNext);
        e.vcall(this.addr(), SLOT_DELETE_ITEM, &args![current]);
    }
    e.set(this, BSListBase::m_uiCount, 0);
    e.set(this, BSListBase::m_pkHead, 0);
    e.set(this, BSListBase::m_pkTail, 0);
}

// Typed from 00aa8c40
/// Links `item` at the list's head and counts it.
pub fn fn_00aa8c40(e: &mut Engine, this: Ptr<BSListBase>, item: u32) {
    let node: Ptr<BSListItem> = Ptr::new(item);
    e.set(node, BSListItem::m_pkPrev, 0);
    let head = e.get(this, BSListBase::m_pkHead);
    e.set(node, BSListItem::m_pkNext, head);
    if head != 0 {
        e.set(Ptr::<BSListItem>::new(head), BSListItem::m_pkPrev, item);
    } else {
        e.set(this, BSListBase::m_pkTail, item);
    }
    e.set(this, BSListBase::m_pkHead, item);
    let count = e.get(this, BSListBase::m_uiCount).wrapping_add(1);
    e.set(this, BSListBase::m_uiCount, count);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_7eb0, oei_io_initialize()),
        entry!(0x00aa_81d0, fn_00aa81d0()),
        entry!(0x00aa_8410, fn_00aa8410(Ptr)-> Ptr),
        entry!(0x00aa_8430, oei_io_io_thread_thread_proc(Ptr)-> u32),
        entry!(0x00aa_85c0, fn_00aa85c0(u32, u32, u32)-> u32),
        entry!(0x00aa_8610, fn_00aa8610(u32, u32, u32, u32)-> u32),
        entry!(0x00aa_8660, fn_00aa8660(u32, u32, u32, u32)-> u32),
        entry!(0x00aa_86b0, fn_00aa86b0(Ptr)),
        entry!(0x00aa_8740, fn_00aa8740(Ptr)),
        entry!(0x00aa_8850, fn_00aa8850(Ptr, u32)-> Ptr),
        entry!(0x00aa_88d0, bs_pointer_list_base_io_request_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00aa_8950, bs_list_bs_semaphore_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00aa_89d0, fn_00aa89d0(Ptr, u32)-> Ptr),
        entry!(0x00aa_8a00, fn_00aa8a00(Ptr)),
        entry!(0x00aa_8a20, fn_00aa8a20(Ptr)),
        entry!(0x00aa_8a40, fn_00aa8a40(Ptr<BSListBase>, Ptr)),
        entry!(0x00aa_8a80, fn_00aa8a80(Ptr<BSListBase>) -> u32),
        entry!(0x00aa_8b00, fn_00aa8b00(Ptr)-> u32),
        entry!(0x00aa_8b20, bs_list_base_io_request_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00aa_8b50, fn_00aa8b50(Ptr, u32)-> Ptr),
        entry!(0x00aa_8b80, fn_00aa8b80(Ptr<BSListBase>, u32)),
        entry!(
            0x00aa_8be0,
            bs_list_base_io_request_remove_all(Ptr<BSListBase>)
        ),
        entry!(0x00aa_8c40, fn_00aa8c40(Ptr<BSListBase>, u32)),
    ]
}
