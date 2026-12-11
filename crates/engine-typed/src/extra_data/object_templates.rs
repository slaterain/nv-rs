//! The extra data objects unit's part 3 templates (`004382a0` to `00438a60`): the two `ExtraSpecialRenderFlags` methods, `BSStringT<char>::Set`,
//! and the compiler-emitted constructors, destructors and scalar deleting destructors of the
//! hash maps (`NiTMap<WaterZone *,int>`, `BSMap<TESFaction *,bool>` and their bases) and of the
//! `BSSimpleArray` instances (`DismemberedLimb *`, `CombatTimeStamp`, `unsigned int`) that the
//! unit holds.
//!
//! A hash map is vtable, bucket count (+4), bucket array (+8), item count (+0xc). The bucket
//! release (`00438af0`, another unit's helper) walks every chain and calls vtable slots `0x10`
//! and `0x18` on each node. Each scalar deleting destructor runs its destructor and then
//! `operator delete` for bit 0 of `flags`; each destructor stores its class's vtable first.
//! The functions call one another as typed calls; the leaves (the map's allocation and free,
//! the array's clear, `memset`, the memory manager's copy and set) are by address, as the
//! translation calls them.

use super::FAMILY;
use engine_core::{args, typed_call, Engine};

/// `operator delete` (`00401030`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `operator new` (`00401000`).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// The map's node release (`00438af0`, another unit's helper), its bucket allocation
/// (`00aa1070`) and free (`00aa10f0`).
const BUCKETS_RELEASE: u32 = 0x0043_8af0;
const BUCKETS_ALLOCATE: u32 = 0x00aa_1070;
const BUCKETS_FREE: u32 = 0x00aa_10f0;
/// The memory wrappers: `memcpy` (`00401460`), `memset` (`00403d30`) and the C runtime's
/// `memset` (`00ec61c0`).
const MEM_COPY: u32 = 0x0040_1460;
const MEM_SET: u32 = 0x0040_3d30;
const CRT_MEMSET: u32 = 0x00ec_61c0;

/// `BSStringT<char>`'s members: its constructor from a pointer (`004037f0`), length
/// (`004048e0`), capacity (`004039a0`), set capacity (`00403a00`) and set length
/// (`004039c0`).
const STRING_INIT: u32 = 0x0040_37f0;
const STRING_LENGTH: u32 = 0x0040_48e0;
const STRING_CAPACITY: u32 = 0x0040_39a0;
const STRING_SET_CAPACITY: u32 = 0x0040_3a00;
const STRING_SET_LENGTH: u32 = 0x0040_39c0;

/// The array's members: the constructor body (`006b3eb0`), the clear (`008454f0`), an element
/// (`006a7ad0`), the append's slot request (`00761540`) and the elements' construction
/// (`00430000`).
const ARRAY_CONSTRUCT: u32 = 0x006b_3eb0;
const SIMPLE_ARRAY_CLEAR: u32 = 0x0084_54f0;
const SIMPLE_ARRAY_AT: u32 = 0x006a_7ad0;
const ARRAY_ADD_SLOT: u32 = 0x0076_1540;
const ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x0043_0000;

/// `__RTDynamicCast` (`00ec43fb`) and the RTTI type descriptors of `BSExtraData` and
/// `ExtraSpecialRenderFlags`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const BS_EXTRA_DATA_TYPE: u32 = 0x0118_3b2c;
const EXTRA_SPECIAL_RENDER_FLAGS_TYPE: u32 = 0x0118_4078;
/// The word at +0xc setter (`0041fd00`) of the render flags.
const SET_FLAGS: u32 = 0x0041_fd00;

/// The vtables of the template classes.
const WATER_ZONE_MAP_VTABLE: u32 = 0x0101_5fbc;
const FACTION_MAP_VTABLE: u32 = 0x0101_5fdc;
const DISMEMBERED_LIMB_ARRAY_VTABLE: u32 = 0x0101_5ffc;
const COMBAT_TIME_STAMP_ARRAY_VTABLE: u32 = 0x0101_6010;
const UINT_ARRAY_VTABLE: u32 = 0x0101_6024;
const NI_T_MAP_BASE_VTABLE: u32 = 0x0101_6038;
const BS_MAP_BASE_VTABLE: u32 = 0x0101_6058;

/// `ExtraSpecialRenderFlags` (Xbox PDB), 0x14 bytes: the fade distance (+0x10).
const RENDER_FLAGS_DISTANCE: u32 = 0x10;

/// The map's words: bucket count, bucket array, item count.
const MAP_HASH_SIZE: u32 = 0x4;
const MAP_BUCKETS: u32 = 0x8;
const MAP_COUNT: u32 = 0xc;

/// The array's words: buffer, size, capacity; its vtable's allocate slot.
const ARRAY_BUFFER: u32 = 0x4;
const ARRAY_SIZE: u32 = 0x8;
const ARRAY_CAPACITY: u32 = 0xc;
const ARRAY_SLOT_ALLOCATE: u32 = 4;

/// `operator delete(this)` when bit 0 of `flags` is set (the tail of every scalar deleting
/// destructor).
fn delete_when_asked(e: &mut Engine, this: u32, flags: u32) {
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
}

/// `__RTDynamicCast(other, 0, BSExtraData, ExtraSpecialRenderFlags, 0)`.
fn cast_to_special_render_flags(e: &mut Engine, other: u32) -> u32 {
    e.call(
        DYNAMIC_CAST,
        &args![
            other,
            0u32,
            BS_EXTRA_DATA_TYPE,
            EXTRA_SPECIAL_RENDER_FLAGS_TYPE,
            0u32
        ],
    )
    .u32()
}

// Typed from 004382a0
/// `ExtraSpecialRenderFlags::Compare` (Xbox PDB): true when `other` is not an
/// `ExtraSpecialRenderFlags`, when `BSExtraData::Compare` says so, when the flags differ, or when
/// `m_fNodeMaxFadeDistance` differs (a NaN counts as different).
pub fn extra_special_render_flags_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let cast = cast_to_special_render_flags(e, other);
    if cast == 0 {
        return true;
    }
    if e.call(0x0040_f700, &args![this, other]).bool() {
        return true;
    }
    let ours = e.call(0x0084_e3a0, &args![this]).u32();
    let theirs = e.call(0x0084_e3a0, &args![cast]).u32();
    if ours != theirs {
        return true;
    }
    // `FUCOMPP`: unordered (NaN) floats count as different.
    e.mem.f32(this + RENDER_FLAGS_DISTANCE) != e.mem.f32(cast + RENDER_FLAGS_DISTANCE)
}

// Typed from 00438330
/// `ExtraSpecialRenderFlags::Copy` (Xbox PDB): when `other` is an `ExtraSpecialRenderFlags`,
/// copies its flags (through the setter) and its `m_fNodeMaxFadeDistance`.
pub fn extra_special_render_flags_copy(e: &mut Engine, this: u32, other: u32) {
    let cast = cast_to_special_render_flags(e, other);
    if cast == 0 {
        return;
    }
    let flags = e.call(0x0084_e3a0, &args![cast]).u32();
    e.call(SET_FLAGS, &args![this, flags]);
    let distance = e.mem.u32(cast + RENDER_FLAGS_DISTANCE);
    e.mem.set_u32(this + RENDER_FLAGS_DISTANCE, distance);
}

// Typed from 00438390
/// A forwarding constructor (the engine map has no name for it): runs `004037f0(this, arg, 0)`
/// and returns `this`.
pub fn fn_00438390(e: &mut Engine, this: u32, arg: u32) -> u32 {
    e.call(STRING_INIT, &args![this, arg, 0u32]);
    this
}

// Typed from 004383b0
/// The constructor of the map whose scalar deleting destructor the engine map calls
/// `NiTMap<WaterZone *,int>`: builds the hash map base (with the bucket count) and then stores
/// the derived vtable. Returns `this`.
pub fn fn_004383b0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_86b0, fn_004386b0(e, this, hash_size));
    e.mem.set_u32(this, WATER_ZONE_MAP_VTABLE);
    this
}

// Typed from 004383e0
/// The constructor of the map whose scalar deleting destructor the engine map calls
/// `BSMap<TESFaction *,bool>`: builds the base (with the bucket count) and then stores the
/// derived vtable. Returns `this`.
pub fn fn_004383e0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8820, fn_00438820(e, this, hash_size));
    e.mem.set_u32(this, FACTION_MAP_VTABLE);
    this
}

// Typed from 00438410
/// `NiTMap<WaterZone *,int>::scalar deleting destructor` (Xbox PDB name of the folded body):
/// runs the destructor (`00438720`) and frees the object when bit 0 of `flags` is set. Returns
/// `this`.
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8720, fn_00438720(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438440
/// `BSMap<TESFaction *,bool>::scalar deleting destructor` (Xbox PDB name of the folded body):
/// runs the destructor (`004388a0`) and frees the object when bit 0 of `flags` is set. Returns
/// `this`.
pub fn bs_map_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_88a0, fn_004388a0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438470
/// `BSStringT<char>::Set` (Xbox PDB): copies the string `other` into `this`. When it is longer
/// than `sMaxLen` a new buffer of `len + 1` bytes replaces the old one (which is freed); an empty
/// source frees the buffer and nulls it; otherwise the text is copied over the existing buffer.
/// `sLen` is set last. Returns whether the new string is non-empty.
pub fn bs_string_t_set(e: &mut Engine, this: u32, other: u32) -> bool {
    let mut length = e.call(STRING_LENGTH, &args![other]).u32();
    let capacity = e.call(STRING_CAPACITY, &args![this]).u32();
    if length > capacity {
        let old = e.mem.u32(this);
        let buffer = e.call(OPERATOR_NEW, &args![length + 1]).u32();
        e.mem.set_u32(this, buffer);
        let text = e.call(0x0055_9450, &args![other]).u32();
        e.call(MEM_COPY, &args![buffer, text, length + 1]);
        if old != 0 {
            e.call(OPERATOR_DELETE, &args![old]);
        }
        e.call(STRING_SET_CAPACITY, &args![this, length]);
    } else if length == 0 {
        let buffer = e.mem.u32(this);
        if buffer != 0 {
            e.call(OPERATOR_DELETE, &args![buffer]);
        }
        e.mem.set_u32(this, 0);
        length = 0;
        e.call(STRING_SET_CAPACITY, &args![this, 0u32]);
    } else {
        let text = e.call(0x0055_9450, &args![other]).u32();
        let buffer = e.mem.u32(this);
        e.call(MEM_COPY, &args![buffer, text, length + 1]);
    }
    e.call(STRING_SET_LENGTH, &args![this, length]);
    length != 0
}

// Typed from 00438570
/// The constructor of the array whose scalar deleting destructor the engine map calls
/// `BSSimpleArray<DismemberedLimb *,1024>`: stores the vtable and runs the array constructor
/// `006b3eb0(this, 0, 0)` (an empty array). Returns `this`.
pub fn fn_00438570(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, DISMEMBERED_LIMB_ARRAY_VTABLE);
    e.call(ARRAY_CONSTRUCT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 004385a0
/// The destructor of the `BSSimpleArray<DismemberedLimb *,1024>`: stores the vtable and clears
/// the array, freeing its buffer (`008454f0(this, 1)`).
pub fn fn_004385a0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, DISMEMBERED_LIMB_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 004385c0
/// The constructor of the `BSSimpleArray<CombatTimeStamp,1024>`: stores the vtable and builds an
/// empty array (`00438a60(this, 0, 0)`). Returns `this`.
pub fn fn_004385c0(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, COMBAT_TIME_STAMP_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x0043_8a60, fn_00438a60(e, this, 0, 0));
    this
}

// Typed from 004385f0
/// The destructor of the `BSSimpleArray<CombatTimeStamp,1024>`: stores the vtable and clears
/// the array, freeing its buffer.
pub fn fn_004385f0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, COMBAT_TIME_STAMP_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 00438610
/// The append of the `BSSimpleArray<CombatTimeStamp,1024>` (the engine map has no name for it):
/// takes the next slot (`00761540`), constructs it (`00430000(this, slot, 1)`), copies in the
/// word `*value` and returns the new index.
pub fn fn_00438610(e: &mut Engine, this: u32, value: u32) -> u32 {
    let index = e.call(ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.mem.u32(this + ARRAY_BUFFER);
    e.call(
        ARRAY_CONSTRUCT_ELEMENTS,
        &args![this, buffer + index * 4, 1u32],
    );
    let word = e.mem.u32(value);
    // The buffer is read again: the slot request can have moved it.
    let buffer = e.mem.u32(this + ARRAY_BUFFER);
    e.mem.set_u32(buffer + index * 4, word);
    index
}

// Typed from 00438660
/// The constructor of the `BSSimpleArray<unsigned int,1024>`: stores the vtable and runs the
/// array constructor `006b3eb0(this, 0, 0)`. Returns `this`.
pub fn fn_00438660(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, UINT_ARRAY_VTABLE);
    e.call(ARRAY_CONSTRUCT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 00438690
/// The destructor of the `BSSimpleArray<unsigned int,1024>`: stores the vtable and clears the
/// array, freeing its buffer.
pub fn fn_00438690(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, UINT_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_CLEAR, &args![this, 1u32]);
}

// Typed from 004386b0
/// The `NiTMapBase` constructor (the engine map has no name for it): stores the base vtable and
/// the bucket count, zeroes the item count, allocates the bucket array (`hash_size * 4` bytes,
/// `00aa1070`) and zeroes it. Returns `this`.
pub fn fn_004386b0(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    e.mem.set_u32(this + MAP_HASH_SIZE, hash_size);
    e.mem.set_u32(this + MAP_COUNT, 0);
    let buckets = e.call(BUCKETS_ALLOCATE, &args![hash_size << 2]).u32();
    e.mem.set_u32(this + MAP_BUCKETS, buckets);
    let size = e.mem.u32(this + MAP_HASH_SIZE) << 2;
    e.call(MEM_SET, &args![buckets, 0u32, size]);
    this
}

// Typed from 00438720
/// The destructor of the `NiTMap<WaterZone *,int>` (the engine map names the body after a
/// library function): stores the derived vtable, releases every node (`00438af0`) and runs the
/// base destructor (`00438780`). The exception-unwinding frame is not translated.
pub fn fn_00438720(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, WATER_ZONE_MAP_VTABLE);
    e.call(BUCKETS_RELEASE, &args![this]);
    typed_call!(FAMILY, 0x0043_8780, fn_00438780(e, this));
}

// Typed from 00438780
/// The `NiTMapBase` destructor body: stores the base vtable, releases every node (`00438af0`)
/// and frees the bucket array (`00aa10f0`).
pub fn fn_00438780(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, NI_T_MAP_BASE_VTABLE);
    e.call(BUCKETS_RELEASE, &args![this]);
    let buckets = e.mem.u32(this + MAP_BUCKETS);
    e.call(BUCKETS_FREE, &args![buckets]);
}

// Typed from 004387b0
/// `BSSimpleArray<TESBoundObject *,1024>::CompareBuffer<1024>` (Xbox PDB): true when `other`
/// has the same size as `this` and every element (one word) is equal.
pub fn bs_simple_array_compare_buffer(e: &mut Engine, this: u32, other: u32) -> bool {
    let other_size = e.call(0x0044_ddc0, &args![other]).u32();
    let our_size = e.call(0x0044_ddc0, &args![this]).u32();
    if other_size != our_size {
        return false;
    }
    let mut index = 0u32;
    while index < e.mem.u32(this + ARRAY_SIZE) {
        let theirs = e.call(SIMPLE_ARRAY_AT, &args![other, index]).u32();
        let ours = e.call(SIMPLE_ARRAY_AT, &args![this, index]).u32();
        if e.mem.u32(theirs) != e.mem.u32(ours) {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00438820
/// The `BSMapBase` constructor (the engine map has no name for it): stores the base vtable and
/// the bucket count, zeroes the item count and, for a non-zero count, allocates the bucket array
/// (`operator new`) and zeroes it (`memset`). With a zero count the bucket pointer is left as it
/// was. Returns `this`.
pub fn fn_00438820(e: &mut Engine, this: u32, hash_size: u32) -> u32 {
    e.mem.set_u32(this, BS_MAP_BASE_VTABLE);
    e.mem.set_u32(this + MAP_HASH_SIZE, hash_size);
    e.mem.set_u32(this + MAP_COUNT, 0);
    if hash_size != 0 {
        let bytes = e.mem.u32(this + MAP_HASH_SIZE) << 2;
        let buckets = e.call(OPERATOR_NEW, &args![bytes]).u32();
        e.mem.set_u32(this + MAP_BUCKETS, buckets);
        let bytes = e.mem.u32(this + MAP_HASH_SIZE) << 2;
        e.call(CRT_MEMSET, &args![buckets, 0u32, bytes]);
    }
    this
}

// Typed from 004388a0
/// The destructor of the `BSMap<TESFaction *,bool>` (the engine map names the body after a
/// folded library function): stores the derived vtable, releases every node (`00438af0`) and
/// runs the base destructor (`00438900`). The exception-unwinding frame is not translated.
pub fn fn_004388a0(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, FACTION_MAP_VTABLE);
    e.call(BUCKETS_RELEASE, &args![this]);
    typed_call!(FAMILY, 0x0043_8900, fn_00438900(e, this));
}

// Typed from 00438900
/// The `BSMapBase` destructor body: stores the base vtable and frees the bucket array when
/// there is one.
pub fn fn_00438900(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, BS_MAP_BASE_VTABLE);
    let buckets = e.mem.u32(this + MAP_BUCKETS);
    if buckets != 0 {
        e.call(OPERATOR_DELETE, &args![buckets]);
    }
}

// Typed from 00438940
/// A map node release (the engine map has no name for it; `this` is not used): clears the byte
/// at +8 of `node` and frees it.
pub fn fn_00438940(e: &mut Engine, _this: u32, node: u32) {
    e.mem.set_u8(node + 8, 0);
    e.call(OPERATOR_DELETE, &args![node]);
}

// Typed from 00438970
/// `BSSimpleArray<DismemberedLimb *,1024>::scalar deleting destructor` (Xbox PDB name of the
/// folded body): runs the destructor (`004385a0`) and frees the object when bit 0 of `flags` is
/// set. Returns `this`.
pub fn bs_simple_array_dismembered_limb_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_85a0, fn_004385a0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 004389a0
/// `BSSimpleArray<CombatTimeStamp,1024>::scalar deleting destructor` (Xbox PDB name of the
/// folded body): runs the destructor (`004385f0`) and frees the object when bit 0 of `flags` is
/// set. Returns `this`.
pub fn bs_simple_array_combat_time_stamp_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_85f0, fn_004385f0(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 004389d0
/// `BSSimpleArray<unsigned int,1024>::scalar deleting destructor` (Xbox PDB name of the folded
/// body): runs the destructor (`00438690`) and frees the object when bit 0 of `flags` is set.
/// Returns `this`.
pub fn bs_simple_array_uint_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    typed_call!(FAMILY, 0x0043_8690, fn_00438690(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a00
/// `NiTMapBase<...>::scalar deleting destructor` (Xbox PDB name of the folded body): runs the
/// base destructor (`00438780`) and frees the object when bit 0 of `flags` is set. Returns
/// `this`.
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8780, fn_00438780(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a30
/// `BSMapBase<TESFaction *,bool>::scalar deleting destructor` (Xbox PDB name of the folded
/// body): runs the base destructor (`00438900`) and frees the object when bit 0 of `flags` is
/// set. Returns `this`.
pub fn bs_map_base_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x0043_8900, fn_00438900(e, this));
    delete_when_asked(e, this, flags);
    this
}

// Typed from 00438a60
/// The constructor of the `BSSimpleArray<CombatTimeStamp,1024>` body (the engine map has no
/// name for it; the vtable is stored by the caller): zeroes the buffer, size and reserved words,
/// takes the larger of the two counts as the reservation, allocates it through vtable slot 4 and
/// constructs `size` elements (`00430000`).
pub fn fn_00438a60(e: &mut Engine, this: u32, reserve: u32, size: u32) {
    e.mem.set_u32(this + ARRAY_BUFFER, 0);
    e.mem.set_u32(this + ARRAY_SIZE, 0);
    e.mem.set_u32(this + ARRAY_CAPACITY, 0);
    let reserve = reserve.max(size);
    if reserve != 0 {
        let buffer = e.vcall(this, ARRAY_SLOT_ALLOCATE, &args![reserve]).u32();
        e.mem.set_u32(this + ARRAY_BUFFER, buffer);
        e.mem.set_u32(this + ARRAY_CAPACITY, reserve);
    }
    if size != 0 {
        let buffer = e.mem.u32(this + ARRAY_BUFFER);
        e.call(ARRAY_CONSTRUCT_ELEMENTS, &args![this, buffer, size]);
        e.mem.set_u32(this + ARRAY_SIZE, size);
    }
}
