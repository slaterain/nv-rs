//! The per-thread interfaces of a map (`ThreadSpecificInterfaceManager<..>`, Xbox PDB): each game
//! thread that touches a map gets its own `LockFreeMapInterface`, found again through a TLS slot.
//! The queues use the same manager functions with managers of their own, which stay in the game's
//! memory; a map's manager is the family's own, in the store ([`super::store`]).

use super::layout::{InterfaceEntry, InterfaceManager, LockFreeMap, MapInterface, QueueInterface};
use super::store::{alloc, construct_array, free, store, store_for, tag};
use super::{
    field_ptr, FAMILY, OPERATOR_DELETE, SCOPE_BEGIN, SCOPE_CONTEXT, SCOPE_END, SCOPE_MODE,
    SOURCE_FILE,
};
use engine_core::ptr::{Layout, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The interlocked increment (`cdecl`, the word's address; answers the new count).
const INTERLOCKED_INCREMENT: u32 = 0x0040_b460;
/// `GetCurrentThreadId`'s wrapper (no arguments).
const CURRENT_THREAD_ID: u32 = 0x0040_fc90;
/// The map's virtual `AllocateInterface(index)` (Xbox PDB name of the slot in the queues).
const ALLOCATE_INTERFACE_SLOT: u32 = 4;

// Typed from 0044d5c0
/// The current thread's interface to `map`: the value of the TLS slot at +4 (`0044d5b0`), or a new one (`0044e3a0`) when the slot holds none.
pub fn interface_for_thread(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    map: Ptr<LockFreeMap>,
) -> Ptr<MapInterface> {
    let s = store(e);
    let index = s.get(e, this, InterfaceManager::tls_index);
    let found: Ptr<MapInterface> =
        Ptr::new(typed_call!(FAMILY, 0x0044_d5b0, tls_get_value(e, index)));
    if !found.is_null() {
        return found;
    }
    typed_call!(FAMILY, 0x0044_e3a0, make_interface(e, this, map))
}

// Typed from 0044e3a0
/// Hands the current thread the next interface: counts it (interlocked, at +0xc); while the count
/// is within `max_threads`, has `map` make the interface for that index (its virtual slot +4), puts
/// it and the thread's id in that index's entry, and in the TLS slot (`0044e340`). Answers the
/// interface, or null past the limit, which is not counted back.
pub fn make_interface(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    map: Ptr<LockFreeMap>,
) -> Ptr<MapInterface> {
    let s = store(e);
    let mut made: Ptr<MapInterface> = Ptr::NULL;
    let handed_out = field_ptr(this, InterfaceManager::handed_out).addr();
    let count = s.add(e, handed_out, 1, |e| {
        e.call(INTERLOCKED_INCREMENT, &args![handed_out]).u32()
    });
    let index = count.wrapping_sub(1);
    if index < s.get(e, this, InterfaceManager::max_threads) {
        made = Ptr::new(
            e.vcall(map.addr(), ALLOCATE_INTERFACE_SLOT, &args![index])
                .u32(),
        );
        let entries = s.get(e, this, InterfaceManager::entries);
        s.set(
            e,
            InterfaceManager::entry(entries, index),
            InterfaceEntry::interface,
            made,
        );
        let thread = e.call(CURRENT_THREAD_ID, &[]).u32();
        let entries = s.get(e, this, InterfaceManager::entries);
        s.set(
            e,
            InterfaceManager::entry(entries, index),
            InterfaceEntry::thread_id,
            thread,
        );
        let tls = s.get(e, this, InterfaceManager::tls_index);
        typed_call!(FAMILY, 0x0044_e340, tls_set_value(e, tls, made.addr()));
    }
    made
}

/// The line `006c73b0` names in its scope.
const MANAGER_LINE: u32 = 0x14;
/// The constructor of an entry (both words cleared; `thiscall`).
const ENTRY_CONSTRUCT: u32 = 0x0096_a2d0;

// Typed from 006c73b0
/// The interface manager's constructor (`thiscall(max threads)`, answers `this`), in a
/// memory-context scope: none handed out yet, room for `max_threads` entries (`operator new` of
/// eight bytes each, all ones when that overflows; the entries cleared by the vector constructor
/// iterator, or null when the allocation failed), and a TLS slot of its own (`TlsAlloc`). The
/// queues' managers are made here too, in the game's memory.
pub fn construct(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    max_threads: u32,
) -> Ptr<InterfaceManager> {
    let s = store_for(e, this.addr());
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_BEGIN,
            &args![scope, SCOPE_CONTEXT, SCOPE_MODE, SOURCE_FILE, MANAGER_LINE],
        );
        s.set(e, this, InterfaceManager::handed_out, 0);
        s.set(e, this, InterfaceManager::max_threads, max_threads);
        let count = s.get(e, this, InterfaceManager::max_threads);
        let bytes = count.saturating_mul(InterfaceEntry::SIZE);
        let block: Ptr<InterfaceEntry> = Ptr::new(alloc(e, s, bytes, tag::ENTRIES));
        if !block.is_null() {
            construct_array(
                e,
                s,
                block.addr(),
                InterfaceEntry::SIZE,
                count,
                ENTRY_CONSTRUCT,
            );
        }
        s.set(e, this, InterfaceManager::entries, block);
        let tls = typed_call!(FAMILY, 0x0044_e330, tls_alloc(e));
        s.set(e, this, InterfaceManager::tls_index, tls);
        e.call(SCOPE_END, &args![scope]);
    });
    this
}

// Typed from 006665c0
/// The interface manager's destructor (`thiscall`): each thread's interface deleted
/// (`0044ed80`), the entries freed, and its TLS slot freed (`0044e360`). The thread count is read
/// afresh at each step, as `00559450` reads it.
pub fn destroy(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let s = store(e);
    let mut i = 0u32;
    while i < s.get(e, this, InterfaceManager::max_threads) {
        let entries = s.get(e, this, InterfaceManager::entries);
        let face = s.get(
            e,
            InterfaceManager::entry(entries, i),
            InterfaceEntry::interface,
        );
        if !face.is_null() {
            let _: Ptr<MapInterface> =
                typed_call!(FAMILY, 0x0044_ed80, super::iface::delete(e, face, 1));
        }
        i = i.wrapping_add(1);
    }
    let entries = s.get(e, this, InterfaceManager::entries);
    free(e, s, entries.addr());
    let tls = s.get(e, this, InterfaceManager::tls_index);
    let _ = typed_call!(FAMILY, 0x0044_e360, tls_free(e, tls));
}

// Typed from 00666570
/// The interface manager's deleting destructor (`thiscall(flags)`, answers `this`): [`destroy`],
/// then the manager freed when bit 0 of `flags` is set.
pub fn delete(e: &mut Engine, this: Ptr<InterfaceManager>, flags: u32) -> Ptr<InterfaceManager> {
    typed_call!(FAMILY, 0x0066_65c0, destroy(e, this));
    if flags & 1 != 0 {
        let s = store(e);
        free(e, s, this.addr());
    }
    this
}

// Typed from 00529330
/// [`destroy`] for the maps of counted values: each thread's interface deleted with `005293c0`
/// (which drains with the releasing scan), the entries and the TLS slot freed.
pub fn destroy_counted(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let s = store(e);
    let mut i = 0u32;
    while i < s.get(e, this, InterfaceManager::max_threads) {
        let entries = s.get(e, this, InterfaceManager::entries);
        let face = s.get(
            e,
            InterfaceManager::entry(entries, i),
            InterfaceEntry::interface,
        );
        if !face.is_null() {
            let _: Ptr<MapInterface> = typed_call!(
                FAMILY,
                0x0052_93c0,
                super::iface::delete_counted(e, face, 1)
            );
        }
        i = i.wrapping_add(1);
    }
    let entries = s.get(e, this, InterfaceManager::entries);
    free(e, s, entries.addr());
    let tls = s.get(e, this, InterfaceManager::tls_index);
    let _ = typed_call!(FAMILY, 0x0044_e360, tls_free(e, tls));
}

// Typed from 00529300
/// [`delete`] for the maps of counted values (`thiscall(flags)`, answers `this`):
/// [`destroy_counted`], then the manager freed when bit 0 of `flags` is set.
pub fn delete_counted(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    flags: u32,
) -> Ptr<InterfaceManager> {
    typed_call!(FAMILY, 0x0052_9330, destroy_counted(e, this));
    if flags & 1 != 0 {
        let s = store(e);
        free(e, s, this.addr());
    }
    this
}

/// The `kernel32` import slots: `TlsAlloc()`, `TlsFree(index)`.
const TLS_ALLOC_IMPORT: u32 = 0x00fd_f048;
const TLS_FREE_IMPORT: u32 = 0x00fd_f050;

// Typed from 0044d5b0
/// `TlsGetValue(index)` (`cdecl`).
pub fn tls_get_value(e: &mut Engine, index: u32) -> u32 {
    engine_core::sync_direct::tls_get_value(e, index)
}

// Typed from 0044e330
/// `TlsAlloc()` (`cdecl`).
pub fn tls_alloc(e: &mut Engine) -> u32 {
    e.call(TLS_ALLOC_IMPORT, &[]).u32()
}

// Typed from 0044e340
/// `TlsSetValue(index, value)` (`cdecl`).
pub fn tls_set_value(e: &mut Engine, index: u32, value: u32) -> u32 {
    u32::from_ne_bytes(engine_core::sync_direct::tls_set_value(e, index, value).to_ne_bytes())
}

// Typed from 0044e360
/// `TlsFree(index)` (`cdecl`).
pub fn tls_free(e: &mut Engine, index: u32) -> u32 {
    e.call(TLS_FREE_IMPORT, &args![index]).u32()
}

/// What a queue's interface manager hands its interfaces' deleting destructor: free them too.
const QUEUE_INTERFACE_DELETE_FLAGS: u32 = 1;

// Typed from 0044ee40
/// A queue's interface manager's destructor (`thiscall`), in the game's memory: each thread's
/// interface deleted (`0044f3b0` with 1), the thread count read afresh at each step as `00559450`
/// reads it; then the entries freed and the TLS slot freed (`0044e360`).
pub fn destroy_queue_manager(e: &mut Engine, this: Ptr<InterfaceManager>) {
    let mut i = 0u32;
    while i < typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this)) {
        let entries = e.get(this, InterfaceManager::entries);
        let face = e.get(
            InterfaceManager::entry(entries, i),
            InterfaceEntry::interface,
        );
        if !face.is_null() {
            let _: Ptr<QueueInterface> = typed_call!(
                FAMILY,
                0x0044_f3b0,
                super::queue::delete_interface(e, face.cast(), QUEUE_INTERFACE_DELETE_FLAGS)
            );
        }
        i += 1;
    }
    let entries = e.get(this, InterfaceManager::entries);
    e.call(OPERATOR_DELETE, &args![entries]);
    let tls = e.get(this, InterfaceManager::tls_index);
    let _ = typed_call!(FAMILY, 0x0044_e360, tls_free(e, tls));
}

// Typed from 0044ed20
/// A queue's interface manager's deleting destructor (`thiscall(flags)`, answers `this`):
/// [`destroy_queue_manager`], then the manager freed when bit 0 of `flags` is set.
pub fn delete_queue_manager(
    e: &mut Engine,
    this: Ptr<InterfaceManager>,
    flags: u32,
) -> Ptr<InterfaceManager> {
    typed_call!(FAMILY, 0x0044_ee40, destroy_queue_manager(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
