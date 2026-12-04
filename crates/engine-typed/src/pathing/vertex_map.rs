//! The `NiTMap` containers of `navmesh_util`: the obstacle map's lookup (`NiTMapBase<UInt16,
//! NiPointer<ObstacleData>>::GetAt`), its emptiness test and its packed-value lookup, and the
//! fast-vertex map (`NiTMapBase<FastNavMeshVertexKey, UInt32>`): base constructor, `SetAt`,
//! `GetAt`, the iterator's advance, the key hash and compare, `SetValue`, the item allocation and
//! release, and the destructors.

use super::layout::MeshEdge;
use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// Callees.
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00438af0(this)`: removes all the map's items.
const REMOVE_ALL: u32 = 0x0043_8af0;
/// `00aa1070(bytes)`: allocates the bucket table.
const ALLOC_BUCKETS: u32 = 0x00aa_1070;
/// `00aa10f0(buckets)`: frees the bucket table.
const FREE_BUCKETS: u32 = 0x00aa_10f0;
/// `0069b920(item)`: constructs a map item.
const ITEM_CONSTRUCT: u32 = 0x0069_b920;
/// `006e5cc0(out, item + 8)`: `NiPointer::operator=`.
const NIPOINTER_ASSIGN: u32 = 0x006e_5cc0;

/// Vtables in the exe's data.
/// `0106b184`: the map's own vtable (the obstacle map and the fast-vertex map).
const MAP_VTABLE: u32 = 0x0106_b184;
/// `0106b1f4`: the fast-vertex map's base vtable.
const VERTEX_MAP_BASE_VTABLE: u32 = 0x0106_b1f4;

/// Virtual slots: the key's hash index (slot 4), the keys' compare (slot 8), `SetValue` (slot
/// `+0xC`) and the item allocation (slot `+0x14`).
const SLOT_HASH: u32 = 4;
const SLOT_COMPARE: u32 = 8;
const SLOT_SET_VALUE: u32 = 0xc;
const SLOT_NEW_ITEM: u32 = 0x14;

// Typed from 0069ad70
/// The map's scalar-deleting destructor (`thiscall(this, flags) -> this`): the contained map's
/// destructor (`0069b6d0`), the object freed (`00401030`) when bit 0 of `flags` is set.
pub fn map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0069_b6d0, map_destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0069afb0
/// `NiTMapBase<DFALL<NiTMapItem<unsigned short, NiPointer<ObstacleData>>>, unsigned short,
/// NiPointer<ObstacleData>>::GetAt` (Xbox PDB) (`thiscall(this, key, out)`): the bucket (slot 4)
/// walked until the compare (slot 8) accepts, then the item's `NiPointer` (its +8) assigned to
/// `out` (`006e5cc0`); whether it was found.
pub fn obstacle_map_get_at(e: &mut Engine, this: Ptr, key: u16, out: Ptr) -> bool {
    let bucket = e
        .vcall(this.addr(), SLOT_HASH, &args![u32::from(key)])
        .u32();
    let table = e.mem.u32(this.addr() + 8);
    let mut item = e.mem.u32(table + bucket * 4);
    while item != 0 {
        let stored_key = e.mem.u16(item + 4);
        if e.vcall(
            this.addr(),
            SLOT_COMPARE,
            &args![u32::from(key), u32::from(stored_key)],
        )
        .bool()
        {
            e.call(NIPOINTER_ASSIGN, &args![out, Ptr::<()>::new(item + 8)]);
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 0069b080
/// Whether the map's item count at `+0xC` is zero (`thiscall(this)`).
pub fn map_is_empty(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + 0xc) == 0
}

// Typed from 0069b0a0
/// Finds a 16-bit key in the map and copies the item's packed value at `item + 6` to `out`
/// (`thiscall(this, key, out)`): the bucket (slot 4) walked until the compare (slot 8) accepts;
/// whether it was found.
pub fn map_get_at(e: &mut Engine, this: Ptr, key: u16, out: Ptr) -> bool {
    let bucket = e
        .vcall(this.addr(), SLOT_HASH, &args![u32::from(key)])
        .u32();
    let table = e.mem.u32(this.addr() + 8);
    let mut item = e.mem.u32(table + bucket * 4);
    while item != 0 {
        let stored_key = e.mem.u16(item + 4);
        if e.vcall(
            this.addr(),
            SLOT_COMPARE,
            &args![u32::from(key), u32::from(stored_key)],
        )
        .bool()
        {
            e.mem.set_u32(out.addr(), e.mem.u32(item + 6));
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 0069b360
/// The fast-vertex map's base constructor (`thiscall(this, bucket_count) -> this`): the base
/// vtable, the bucket count at +4, zero items at +0xC, the bucket table allocated (`00aa1070`) and
/// zeroed (`00403d30`), at +8.
pub fn vertex_map_base_new(e: &mut Engine, this: Ptr, bucket_count: u32) -> Ptr {
    let bytes = bucket_count.wrapping_mul(4);
    e.mem.set_u32(this.addr(), VERTEX_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr() + 4, bucket_count);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let buckets = e.call(ALLOC_BUCKETS, &args![bytes]).u32();
    e.mem.set_u32(this.addr() + 8, buckets);
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::<()>::new(buckets), 0, bytes)
    );
    this
}

// Typed from 0069b3d0
/// The fast-vertex map's `SetAt` (`thiscall(this, key_low, key_high, value)`): the bucket (slot 4)
/// walked; an equal key's value at `item + 0xC` replaced, else a new item (slot `+0x14`), its key
/// stored by `SetValue` (slot `+0xC`), pushed onto the bucket and the count raised.
pub fn vertex_map_set_at(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32, value: u32) {
    let bucket = e
        .vcall(this.addr(), SLOT_HASH, &args![key_low, key_high])
        .u32();
    let buckets = e.mem.u32(this.addr() + 8);
    let slot = buckets + bucket * 4;
    let mut item = e.mem.u32(slot);
    while item != 0 {
        if e.vcall(
            this.addr(),
            SLOT_COMPARE,
            &args![key_low, key_high, e.mem.u32(item + 4), e.mem.u32(item + 8)],
        )
        .bool()
        {
            e.mem.set_u32(item + 0xc, value);
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(this.addr(), SLOT_NEW_ITEM, &[]).u32();
    // The native code constructs the key into a temporary and passes it by value with `item` and
    // `value` to the slot +0xC SetValue method.
    e.vcall(
        this.addr(),
        SLOT_SET_VALUE,
        &args![item, key_low, key_high, value],
    );
    e.mem.set_u32(item, e.mem.u32(slot));
    e.mem.set_u32(slot, item);
    let count = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(this.addr() + 0xc, count.wrapping_add(1));
}

// Typed from 0069b4d0
/// The fast-vertex map's `GetAt` (`thiscall(this, key_low, key_high, out)`): the bucket (slot 4)
/// walked until the compare (slot 8, the search key first) accepts, the item's value at `+0xC`
/// written to `out`; whether it was found.
pub fn vertex_map_get_at(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32, out: Ptr) -> bool {
    let bucket = e
        .vcall(this.addr(), SLOT_HASH, &args![key_low, key_high])
        .u32();
    let mut item = e.mem.u32(e.mem.u32(this.addr() + 8) + bucket * 4);
    while item != 0 {
        if e.vcall(
            this.addr(),
            SLOT_COMPARE,
            &args![key_low, key_high, e.mem.u32(item + 4), e.mem.u32(item + 8)],
        )
        .bool()
        {
            e.mem.set_u32(out.addr(), e.mem.u32(item + 0xc));
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 0069b560
/// Advances the fast-vertex map iterator (`thiscall(this, iterator, key_out, value_out)`): the
/// current item's key (+4, copied by `0069a690`) and value (+0xC) out; the next item, else the first
/// non-empty bucket after the current key's, else null.
pub fn vertex_map_next(e: &mut Engine, this: Ptr, iterator: Ptr, key_out: Ptr, value_out: Ptr) {
    let item = e.mem.u32(iterator.addr());
    typed_call!(
        FAMILY,
        0x0069_a690,
        super::pov::triangle_ref_copy(
            e,
            key_out.cast::<MeshEdge>(),
            Ptr::<()>::new(item + 4).cast::<MeshEdge>()
        )
    );
    e.mem.set_u32(value_out.addr(), e.mem.u32(item + 0xc));
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(iterator.addr(), next);
        return;
    }
    let low = e.mem.u32(key_out.addr());
    let high = e.mem.u32(key_out.addr() + 4);
    let start = e
        .vcall(this.addr(), SLOT_HASH, &args![low, high])
        .u32()
        .wrapping_add(1);
    let bucket_count = e.mem.u32(this.addr() + 4);
    let buckets = e.mem.u32(this.addr() + 8);
    for bucket in start..bucket_count {
        let candidate = e.mem.u32(buckets + bucket * 4);
        if candidate != 0 {
            e.mem.set_u32(iterator.addr(), candidate);
            return;
        }
    }
    e.mem.set_u32(iterator.addr(), 0);
}

// Typed from 0069b620
/// The fast-vertex key's hash index (`thiscall(this, low, high)`): the 64-bit hash (`0069b640` of
/// the key built in a local) reduced by the bucket count; the `DIV` clears EDX, so only the low word
/// of the hash takes part.
pub fn vertex_key_hash_index(e: &mut Engine, this: Ptr, low: u32, high: u32) -> u32 {
    let hash = e.with_stack(8, |e, key| {
        e.mem.set_u32(key.addr(), low);
        e.mem.set_u32(key.addr() + 4, high);
        typed_call!(FAMILY, 0x0069_b640, vertex_key_hash(e, key))
    });
    super::low_word(hash as i64) % e.mem.u32(this.addr() + 4)
}

// Typed from 0069b640
/// The 64-bit hash accumulator for the fast-vertex key at `key` (`cdecl(key)`): the low word
/// shifted into the high 32 bits plus the high word shifted 16.
pub fn vertex_key_hash(e: &mut Engine, key: Ptr) -> u64 {
    let low = e.mem.u32(key.addr());
    let high = e.mem.u16(key.addr() + 4);
    let shifted = i64::from(low as i32).wrapping_shl(32);
    let shifted_high_word = (u32::from(high) << 16) as i32;
    shifted.wrapping_add(i64::from(shifted_high_word)) as u64
}

// Typed from 0069b680
/// Whether two two-word fast-vertex keys are equal (`thiscall(_this, first_low, first_high,
/// second_low, second_high)`): the game's key comparator (`006d4ca0`) on the two keys built in a
/// local.
pub fn vertex_keys_equal(
    e: &mut Engine,
    _this: Ptr,
    first_low: u32,
    first_high: u32,
    second_low: u32,
    second_high: u32,
) -> bool {
    e.with_stack(16, |e, keys| {
        e.mem.set_u32(keys.addr(), first_low);
        e.mem.set_u32(keys.addr() + 4, first_high);
        e.mem.set_u32(keys.addr() + 8, second_low);
        e.mem.set_u32(keys.addr() + 12, second_high);
        typed_call!(
            FAMILY,
            0x006d_4ca0,
            super::search::edges_equal(
                e,
                keys.cast::<MeshEdge>(),
                keys.byte_add(8).cast::<MeshEdge>()
            )
        )
    })
}

// Typed from 0069b6a0
/// The fast-vertex map item's `SetValue` (`thiscall(_this, item, key_low, key_high, value)`): the
/// key built in a local and copied to `item + 4` (`0069a690`), the value at `item + 0xC`.
pub fn vertex_map_set_value(
    e: &mut Engine,
    _this: Ptr,
    item: Ptr,
    key_low: u32,
    key_high: u32,
    value: u32,
) {
    e.with_stack(8, |e, key| {
        e.mem.set_u32(key.addr(), key_low);
        e.mem.set_u32(key.addr() + 4, key_high);
        typed_call!(
            FAMILY,
            0x0069_a690,
            super::pov::triangle_ref_copy(
                e,
                item.byte_add(4).cast::<MeshEdge>(),
                key.cast::<MeshEdge>()
            )
        );
    });
    e.mem.set_u32(item.addr() + 0xc, value);
}

// Typed from 0069b6d0
/// Destroys the fast-vertex map (`thiscall(this)`): the vtable `0106b184`, all items removed
/// (`00438af0`), then the base destroyed (`0069b730`).
pub fn map_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x0069_b730, map_base_destroy(e, this));
}

// Typed from 0069b730
/// Destroys the map base (`thiscall(this)`): the base vtable `0106b1f4`, all items removed
/// (`00438af0`), the bucket table at +8 freed (`00aa10f0`).
pub fn map_base_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VERTEX_MAP_BASE_VTABLE);
    e.call(REMOVE_ALL, &args![this]);
    let buckets = e.mem.u32(this.addr() + 8);
    e.call(FREE_BUCKETS, &args![Ptr::<()>::new(buckets)]);
}

// Typed from 0069b760
/// Allocates and constructs a 16-byte map item (`thiscall(this) -> item`): the allocation
/// (`0069b8a0`) on the map's scrap heap at +0xC.
pub fn map_item_alloc(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0069_b8a0, map_item_new(e, this.byte_add(0xc)))
}

// Typed from 0069b780
/// Clears a map item's value and returns it to the allocator (`thiscall(this, item)`): the value at
/// `+0xC` zeroed, the item released (`006b8310`) to the heap at +0xC.
pub fn map_item_release(e: &mut Engine, this: Ptr, item: Ptr) {
    e.mem.set_u32(item.addr() + 0xc, 0);
    typed_call!(
        FAMILY,
        0x006b_8310,
        super::search::free_item(e, this.byte_add(0xc), item)
    );
}

// Typed from 0069b870
/// Scalar-deleting destructor for the fast-vertex map base (`thiscall(this, flags) -> this`): the
/// base destructor (`0069b730`), the object freed (`00401030`) when bit 0 of `flags` is set.
pub fn vertex_map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0069_b730, map_base_destroy(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0069b8a0
/// Allocates a 16-byte fast-vertex map item and constructs it when non-null (`thiscall(_this) ->
/// item`): `operator new` (`00401000`) of 0x10 bytes, then `0069b920` on it.
pub fn map_item_new(e: &mut Engine, _this: Ptr) -> Ptr {
    let item = e.call(OPERATOR_NEW, &args![0x10u32]).u32();
    if item == 0 {
        Ptr::NULL
    } else {
        e.call(ITEM_CONSTRUCT, &args![Ptr::<()>::new(item)]).ptr()
    }
}
