//! The pieces of the translation's `units/crt/runtime.rs` (batch core-012, LIBCMT of MSVC 2008):
//! `__onexit` with the exit lock's two helpers (`_lockexit`, `_unlockexit`) and its `__finally`
//! block, `_V6_HeapAlloc` (the small-block heap's entry) with its `__finally` block, `__callnewh`,
//! and the `__finally` block of the `eh vector destructor iterator`.
//!
//! A `__finally` block runs on its function's frame; the frame words it reads are its arguments
//! here. The structured exception frames around `__onexit` and `_V6_HeapAlloc` are not modelled,
//! as in the translation: each runs its `__finally` block on the way out by calling it. `_lock`,
//! `_unlock`, `__onexit_nolock`, `__decode_pointer`, `___sbh_alloc_block` and `__ArrayUnwind` are
//! this family's.

use super::{crt_b, runtime, sbh, signed, threads, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The small-block threshold `_V6_HeapAlloc` compares a size with (`01270938`).
const SBH_THRESHOLD: u32 = 0x0127_0938;
/// The encoded new handler `__callnewh` decodes (`0127072c`).
const NEW_HANDLER: u32 = 0x0127_072c;
/// The heap lock (`_HEAP_LOCK`, 4) and the exit lock (`_EXIT_LOCK1`, 8).
const HEAP_LOCK: u32 = 4;
const EXIT_LOCK: u32 = 8;

// Typed from 00ecccc1
/// `_lockexit`, no arguments: `_lock(8)`.
pub fn lock_exit(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, EXIT_LOCK));
}

// Typed from 00ecccca
/// `_unlockexit`, no arguments: `_unlock(8)`.
pub fn unlock_exit(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, EXIT_LOCK));
}

// Typed from 00ec6589
/// `__onexit`'s `__finally` block (it reads nothing of the frame): `_unlockexit`.
pub fn onexit_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ec_ccca, unlock_exit(e));
}

// Typed from 00ec6553
/// `__onexit`, cdecl: the function to run at exit. With the exit lock taken (`_lockexit`),
/// `__onexit_nolock(function)` answers, and the `__finally` block gives the lock back.
pub fn onexit(e: &mut Engine, function: u32) -> u32 {
    typed_call!(FAMILY, 0x00ec_ccc1, lock_exit(e));
    let stored = typed_call!(FAMILY, 0x00ec_6468, runtime::onexit_nolock(e, function));
    typed_call!(FAMILY, 0x00ec_6589, onexit_finally(e));
    stored
}

// Typed from 00ecd1be
/// `_V6_HeapAlloc`'s `__finally` block (it reads nothing of the frame): `_unlock(4)`.
pub fn heap_alloc_finally(e: &mut Engine) {
    typed_call!(FAMILY, 0x00ed_de5f, threads::unlock(e, HEAP_LOCK));
}

// Typed from 00ecd178
/// `_V6_HeapAlloc`, cdecl: the size. A size above the small-block threshold (`01270938`, unsigned)
/// answers null at once; otherwise, with the heap lock taken (`_lock(4)`), `___sbh_alloc_block(size)`
/// answers and the `__finally` block gives the lock back.
pub fn v6_heap_alloc(e: &mut Engine, size: u32) -> u32 {
    if size > e.mem.u32(SBH_THRESHOLD) {
        return 0;
    }
    typed_call!(FAMILY, 0x00ed_df39, threads::lock(e, HEAP_LOCK));
    let block = typed_call!(FAMILY, 0x00ed_ea12, sbh::sbh_alloc_block(e, size));
    typed_call!(FAMILY, 0x00ec_d1be, heap_alloc_finally(e));
    block
}

// Typed from 00ede20b
/// `__callnewh`, cdecl: the size. The new handler (`0127072c`, decoded) is called with the size
/// (cdecl); answers 1 when there is one and it answers nonzero, else 0.
pub fn callnewh(e: &mut Engine, size: u32) -> u32 {
    let encoded = e.mem.u32(NEW_HANDLER);
    let handler = typed_call!(FAMILY, 0x00ed_0f92, crt_b::decode_pointer(e, encoded));
    u32::from(handler != 0 && e.call(handler, &args![size]).u32() != 0)
}

// Typed from 00ec6019
/// The `__finally` block of the `eh vector destructor iterator` (`00ec5fce`), on its frame: the
/// iterator's "done" local (`EBP-0x1c`, 1 once every destructor ran) and its four stack arguments as
/// the loop left them (the array cursor, the element size, the count, the destructor). When the
/// loop did not finish, `__ArrayUnwind(array, size, count, destructor)` destroys the rest.
pub fn eh_vector_destructor_finally(
    e: &mut Engine,
    done: u32,
    array: u32,
    size: u32,
    count: u32,
    destructor: u32,
) {
    if done == 0 {
        typed_call!(
            FAMILY,
            0x00ec_5f70,
            super::cxxframe::array_unwind(e, array, size, signed(count), destructor)
        );
    }
}

/// This file's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ec_ccc1, lock_exit()),
        entry!(0x00ec_ccca, unlock_exit()),
        entry!(0x00ec_6589, onexit_finally()),
        entry!(0x00ec_6553, onexit(u32) -> u32),
        entry!(0x00ec_d1be, heap_alloc_finally()),
        entry!(0x00ec_d178, v6_heap_alloc(u32) -> u32),
        entry!(0x00ed_e20b, callnewh(u32) -> u32),
        entry!(
            0x00ec_6019,
            eh_vector_destructor_finally(u32, u32, u32, u32, u32)
        ),
    ]
}
