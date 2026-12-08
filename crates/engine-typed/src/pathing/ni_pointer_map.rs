//! The `NiTMap` of `NiPointer`s (the debug geometry map) and the `NiPointer` array beside it.

use super::layout::SimpleArray;
use super::{search, FAMILY};
use crate::{ai, scene};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees: the slot preparation (`00822780`), the map's empty step (`00438af0`) and the block
/// free (`00aa10f0`).
const PREPARE_SLOT: u32 = 0x0082_2780;
const EMPTY_MAP: u32 = 0x0043_8af0;
const FREE_BLOCK: u32 = 0x00aa_10f0;
/// The map's vtable (`0106c654`).
const MAP_VTABLE: u32 = 0x0106_c654;

// Typed from 006c61b0
/// Adds `object` to the array of `NiPointer`s: a free slot index (`00761540`), the slot prepared
/// (`00822780(slot, 1)`), `object` assigned to it (`006e5cc0`). Returns the index.
pub fn array_add(e: &mut Engine, this: Ptr<SimpleArray>, object: u32) -> u32 {
    let index = typed_call!(
        scene::FAMILY,
        0x0076_1540,
        scene::helpers::array_add_slot(e, this.cast())
    );
    let slot = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(4));
    e.call(PREPARE_SLOT, &args![this, slot, 1u32]);
    let slot = e
        .get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(4));
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(slot), Ptr::new(object))
    );
    index
}

// Typed from 006c62d0
/// The map lookup: hashes `key` (vtable slot 1), walks the bucket's chain in the table at
/// `this + 8` (next at +0, key at +4, value at +8) comparing keys (vtable slot 2); on a match
/// assigns the item's value to the `NiPointer` at `value_out` (`006e5cc0`) and returns true.
pub fn map_get(e: &mut Engine, this: Ptr, key: u32, value_out: Ptr) -> bool {
    let t = this.addr();
    let bucket = e.vcall(t, 4, &args![key]).u32();
    let table = e.mem.u32(t.wrapping_add(8));
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(t, 8, &args![key, item_key]).bool() {
            typed_call!(
                ai::FAMILY,
                0x006e_5cc0,
                ai::movement::ni_pointer_assign(e, value_out, Ptr::new(item.wrapping_add(8)))
            );
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 006c63b0
/// The map's destructor: its vtable, the map emptied (`00438af0`) and the bucket block at +8
/// freed (`00aa10f0`).
pub fn map_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(EMPTY_MAP, &args![this]);
    let block = e.mem.u32(this.addr() + 8);
    e.call(FREE_BLOCK, &args![block]);
}

// Typed from 006c63e0
/// [`search::allocate_record`] on the member at `this + 0xC`; returns its result.
pub fn member_allocate_record(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x006c_72f0,
        search::allocate_record(e, this.byte_add(0xc).cast())
    )
}
