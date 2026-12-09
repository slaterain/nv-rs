//! The constructors of the string-keyed hash map the game setting collection builds (`00404d50`),
//! base to derived, and its scalar deleting destructor (translated in engine-fallout-unplaced-a's
//! `run_00405570.rs`): the bucket array, then the copy flag, then each class's vtable.

use super::FAMILY;
use crate::draw_f;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The vtables, outermost class first.
const MAP_VTABLE: u32 = 0x0101_2298;
const STRING_MAP_VTABLE: u32 = 0x0101_2238;
const MAP_BASE_VTABLE: u32 = 0x0101_2258;
const HASH_MAP_VTABLE: u32 = 0x0101_2278;
/// The map's fields: the bucket count, the bucket array, the entry count, the copy flag.
const BUCKET_COUNT: u32 = 4;
const BUCKETS: u32 = 8;
const ENTRY_COUNT: u32 = 0xc;
const COPIES_KEYS: u32 = 0x10;
/// The bucket array's allocator (`cdecl(size)`).
const ALLOCATE: u32 = 0x00aa_1070;
/// The map's destructor body (`thiscall`).
const DESTROY: u32 = 0x0040_5230;
/// The bit of the deleting destructor's flags that frees the object.
const DELETE_FLAG: u32 = 1;

// Typed from 00405570
/// The outermost constructor (`thiscall`, `RET 8`): [`string_map_new`], then its vtable.
pub fn map_new(e: &mut Engine, this: Ptr, buckets: u32, copies_keys: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x0040_55d0,
        string_map_new(e, this, buckets, copies_keys)
    );
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    this
}

// Typed from 004055a0
/// The scalar deleting destructor (`thiscall`, `RET 4`): the destructor body, then `operator
/// delete` when bit 0 of `flags` is set. Returns `this`.
pub fn map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTROY, &args![this]);
    if flags & DELETE_FLAG != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, Ptr::new(this.addr()))
        );
    }
    this
}

// Typed from 004055d0
/// The string map's constructor (`thiscall`, `RET 8`): [`map_base_new`], the vtable, then whether
/// keys are copied.
pub fn string_map_new(e: &mut Engine, this: Ptr, buckets: u32, copies_keys: u8) -> Ptr {
    typed_call!(FAMILY, 0x0040_5600, map_base_new(e, this, buckets));
    e.mem.set_u32(this.addr(), STRING_MAP_VTABLE);
    e.mem
        .set_u8(this.addr().wrapping_add(COPIES_KEYS), copies_keys);
    this
}

// Typed from 00405600
/// A map base's constructor (`thiscall`, `RET 4`): [`hash_map_new`], then the vtable.
pub fn map_base_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    typed_call!(FAMILY, 0x0040_5630, hash_map_new(e, this, buckets));
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    this
}

// Typed from 00405630
/// The hash map's constructor (`thiscall`, `RET 4`): the vtable, the bucket count, no entries, and
/// a zeroed array of a word per bucket. The count is read back from the object for each size, as
/// the exe does.
pub fn hash_map_new(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.mem.set_u32(this.addr(), HASH_MAP_VTABLE);
    e.mem.set_u32(at(BUCKET_COUNT), buckets);
    e.mem.set_u32(at(ENTRY_COUNT), 0);
    let size = e.mem.u32(at(BUCKET_COUNT)) << 2;
    let array = e.call(ALLOCATE, &args![size]).u32();
    e.mem.set_u32(at(BUCKETS), array);
    let size = e.mem.u32(at(BUCKET_COUNT)) << 2;
    let array = e.mem.u32(at(BUCKETS));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, Ptr::new(array), 0, size)
    );
    this
}
