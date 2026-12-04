//! The reference maps a save builds (`BGSSaveLoadReferencesMap`, Xbox PDB): the object's three maps
//! and the bucket tables under them, their initializers and the item delete, made native.
//!
//! `00852a70` builds the object: a `NiTPointerMap<unsigned int, unsigned int>` at `+0`
//! (`00852fd0`), a `BGSCellNumericIDArrayMap` at `+0x10` (`00852810`) and a
//! `NiTPointerMap<unsigned int, BGSCellNumericIDArrayMap*>` at `+0x20` (`00853000`). Each wrapper
//! runs a bucket-table initializer (`00853270`, `008530c0`, `00853370`) and then stores its own
//! vtable. The maps stay in guest memory where the game made them, as the family's stage 1. The
//! work is integer and pointer only: no floats. The save runs on the main thread, but the object's
//! members are the same maps other threads reach, so the family says `Threads::Both`.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `00aa1070`: the allocator (cdecl, byte count).
const ALLOCATE: u32 = 0x00aa_1070;
/// `00403d30` (`memset`, cdecl: destination, value, byte count).
const MEMSET: u32 = 0x0040_3d30;
/// The bucket count `00852810` and `00852a70` pass on.
const BUCKET_COUNT: u32 = 0x25;
/// `006b8310` (`thiscall`, two words): releases the map item `item` through the allocator at `+0xc`.
const ITEM_DELETE: u32 = 0x006b_8310;

/// Shared body of `00853270`, `00853370` and `008530c0`: stores `vtable`, the bucket count at +4 and
/// 0 at +0xc, allocates `4 * count` bytes for the table (+8) and zeroes it.
fn init_bucket_table(e: &mut Engine, this: Ptr, vtable: u32, bucket_count: u32) {
    let t = this.addr();
    e.mem.set_u32(t, vtable);
    e.mem.set_u32(t.wrapping_add(4), bucket_count);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.call(ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let bytes = e.mem.u32(t.wrapping_add(4)) << 2;
    let table = e.mem.u32(t.wrapping_add(8));
    e.call(MEMSET, &args![table, 0u32, bytes]);
}

// Typed from 00853240
/// Clears the item's value then releases it through the allocator at `+0xc`.
pub fn delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    e.mem.set_u32(item.addr().wrapping_add(8), 0);
    e.call(ITEM_DELETE, &args![this.addr().wrapping_add(0xc), item]);
}

// Typed from 00853270
/// Unnamed in the engine map: bucket-table initializer with the vtable `010800a8`. Returns `this`.
pub fn new_bucket_table_a8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00a8, bucket_count);
    this
}

// Typed from 00853370
/// Unnamed in the engine map: bucket-table initializer with the vtable `010800c8`. Returns `this`.
pub fn new_bucket_table_c8(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_00c8, bucket_count);
    this
}

// Typed from 008530c0
/// Unnamed in the engine map: the bucket-table initializer with the vtable `01080088` (same body as
/// `00853270`). Returns `this`.
pub fn new_bucket_table_88(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    init_bucket_table(e, this, 0x0108_0088, bucket_count);
    this
}

// Typed from 00852fa0
/// Unnamed in the engine map: `008530c0(this, word)` and then the vtable `01080028`. Returns `this`.
pub fn new_map_28(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    typed_call!(FAMILY, 0x0085_30c0, new_bucket_table_88(e, this, word));
    e.mem.set_u32(this.addr(), 0x0108_0028);
    this
}

// Typed from 00852fd0
/// Unnamed in the engine map: `00853270(this, bucket_count)`, then the vtable `01080048`. Returns
/// `this`.
pub fn new_map_48(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_3270,
        new_bucket_table_a8(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), 0x0108_0048);
    this
}

// Typed from 00853000
/// Unnamed in the engine map: `00853370(this, bucket_count)`, then the vtable `01080068`. Returns
/// `this`.
pub fn new_map_68(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0085_3370,
        new_bucket_table_c8(e, this, bucket_count)
    );
    e.mem.set_u32(this.addr(), 0x0108_0068);
    this
}

// Typed from 00852810
/// Unnamed in the engine map: `00852fa0(this, 0x25)`, then the vtable `0107fef4`. Returns `this`.
pub fn new_cell_numeric_id_array_map(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_2fa0, new_map_28(e, this, BUCKET_COUNT));
    e.mem.set_u32(this.addr(), 0x0107_fef4);
    this
}

// Typed from 00852a70
/// Unnamed in the engine map: the constructor of the object that holds three maps: `00852fd0(this,
/// 0x25)`, `00852810` on the member at +0x10 and `00853000(this + 0x20, 0x25)`. Returns `this`.
pub fn new_references_map(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0085_2fd0, new_map_48(e, this, BUCKET_COUNT));
    typed_call!(
        FAMILY,
        0x0085_2810,
        new_cell_numeric_id_array_map(e, this.byte_add(0x10))
    );
    typed_call!(
        FAMILY,
        0x0085_3000,
        new_map_68(e, this.byte_add(0x20), BUCKET_COUNT)
    );
    this
}
