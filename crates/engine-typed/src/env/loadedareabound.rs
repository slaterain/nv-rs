//! The `LoadedAreaBound` unit (`fallout_shared_havok/loadedareabound.rs`): the loaded-area
//! bound's destructor and warp helpers, and the `NiTMap`/`hkArray`/`BSSimpleArray` template
//! bodies the hit map it embeds is made of. Converted from
//! `crates/engine-fallout-env/src/units/fallout_shared_havok/loadedareabound.rs`.
//!
//! The warp runs on the main thread; the hit map's helpers are template bodies any thread may
//! reach. The row is [`Threads::Both`], as the family's. All of it is integer, pointer and
//! memory work: no float is computed here.
//!
//! The exception-unwinding frames (`FS:[0]`) of the functions the translation marks
//! `Translation incomplete` are not modeled here either, as in the rest of the family.

use super::FAMILY;
use crate::image;
use engine_core::ptr::{Layout, Ptr};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The vtables the constructors install: `LoadedAreaBound`, the hit map, the map base and the
/// simple array.
const LOADED_BOUND_VTABLE: u32 = 0x0104_e130;
const HIT_MAP_VTABLE: u32 = 0x0104_e150;
const MAP_BASE_VTABLE: u32 = 0x0104_e170;
const SIMPLE_ARRAY_VTABLE: u32 = 0x0104_e190;
/// The `TES` singleton `FindWarpLocation` looks a cell up through.
const TES_SINGLETON: u32 = 0x011d_ea10;

/// The sized free (`00aa1460`: the object, its size) and the plain one (`00401030`).
const SIZED_FREE: u32 = 0x00aa_1460;
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `BSHandleRefObject::Release`-style release of a phantom pointer (`0066b0d0`: the slot, the new
/// value), and the interface release (`00438af0`).
const PHANTOM_RELEASE: u32 = 0x0066_b0d0;
const INTERFACE_RELEASE: u32 = 0x0043_8af0;
/// The element destructor (`0045cec0`) and the vector destructor iterator (`00ec5fce`: first
/// element, element size, count, destructor) that tears the six phantom slots down.
const ELEMENT_DESTRUCTOR: u32 = 0x0045_cec0;
const VECTOR_DESTRUCTOR: u32 = 0x00ec_5fce;
/// The base object's destructor (`00496910`) and the reference release `00629b40` ends with
/// (`00483710`).
const BASE_DESTRUCT: u32 = 0x0049_6910;
const BASE_RELEASE: u32 = 0x0048_3710;

/// `MobileObject::GetCharController` (`009306d0`): the character controller of an actor.
const CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `TESObjectCELL::GetWorldSpace` (`0054ddd0`) and `Pathing::GetNavMeshZForLocation`
/// (`006d97b0`: the point, the cell, the world, the Z out).
const CELL_WORLD_SPACE: u32 = 0x0054_ddd0;
const NAV_MESH_Z: u32 = 0x006d_97b0;
/// `TES`'s find at a point (`004519d0`: the TES singleton, x, y and z) and the object type
/// (`00450fd0`: a cell is 5, the test here asks for 6).
const TES_FIND_AT: u32 = 0x0045_19d0;
const OBJECT_TYPE: u32 = 0x0045_0fd0;
/// The transform and shape helpers of the warp: the shape point (`004a3e00`), a transform
/// reset (`00437c10`), the transform's constructor (`006295a0`) and one more point into it
/// (`00629560`), the body-handle to collision-object step (`00620b80`), and the body lookup
/// (`00984230`).
const SHAPE_POINT: u32 = 0x004a_3e00;
const TRANSFORM_RESET: u32 = 0x0043_7c10;
const TRANSFORM_CONSTRUCT: u32 = 0x0062_95a0;
const TRANSFORM_POINT: u32 = 0x0062_9560;
const COLLISION_OBJECT: u32 = 0x0062_0b80;
const BODY_LOOKUP: u32 = 0x0098_4230;
/// `TESObjectCELL::GetCOCPlacementInfo` (`0054cfd0`: the cell, the point out, the normal).
const COC_PLACEMENT: u32 = 0x0054_cfd0;
/// The collision-shape helpers of `00629930`: point (`00458a60`), combine (`00628cc0`) and the
/// shape test (`00458990`: the shape, mode 7).
const SHAPE_POINT_CHECK: u32 = 0x0045_8a60;
const SHAPE_COMBINE: u32 = 0x0062_8cc0;
const SHAPE_TEST: u32 = 0x0045_8990;

/// The container allocator accessor (`004a4840`: a one-byte temporary, the container), the
/// `hkArray` grow (`00c90940`: allocator, array, element size), its capacity (`0062a100`), its
/// reserve (`00c908c0`: allocator, array, capacity, element size), the element copy
/// (`00559a00`: destination, count, source, flag), the bucket allocation and clear
/// (`00aa1070`, `00403d30`: the table, the fill word, bytes), the bucket free (`00aa10f0`),
/// the map item's free (`006b8310`: the map's item manager, the item), the simple array's
/// init and release (`006b3eb0`, `008454f0`) and the array release body (`0062a0b0`).
const CONTAINER_ALLOCATOR: u32 = 0x004a_4840;
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_CAPACITY: u32 = 0x0062_a100;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ELEMENT_COPY: u32 = 0x0055_9a00;
const BUCKETS_ALLOCATE: u32 = 0x00aa_1070;
const MEMORY_CLEAR: u32 = 0x0040_3d30;
const BUCKETS_FREE: u32 = 0x00aa_10f0;
const MAP_ITEM_FREE: u32 = 0x006b_8310;
const SIMPLE_ARRAY_INIT: u32 = 0x006b_3eb0;
const SIMPLE_ARRAY_RELEASE: u32 = 0x0084_54f0;
const ARRAY_RELEASE_BODY: u32 = 0x0062_a0b0;

image! {
    /// `LoadedAreaBound` (Xbox PDB), 0x44 bytes.
    pub struct LoadedAreaBound / LoadedAreaBoundImage: 0x44 {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 0x1c],
        /// `pCurrentCell` (Xbox PDB).
        0x20 pCurrentCell: u32,
        0x24 padding_24: [u8; 0x20],
    }
}

/// Copies a three-word point from `src` to `dst`.
fn copy_point(e: &mut Engine, dst: u32, src: u32) {
    for offset in [0, 4, 8] {
        e.mem.set_u32(dst + offset, e.mem.u32(src + offset));
    }
}

// Typed from 006270c0
/// `LoadedAreaBound::_scalar_deleting_destructor_` (Xbox PDB): the normal destruction, then the
/// sized free when bit 0 of `flags` asks for it.
pub fn loaded_area_bound_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    flags: u32,
) -> Ptr<LoadedAreaBound> {
    typed_call!(FAMILY, 0x0062_70f0, fn_006270f0(e, this));
    if flags & 1 != 0 {
        e.call(SIZED_FREE, &args![this, LoadedAreaBound::SIZE]);
    }
    this
}

// Typed from 006270f0
/// Normal destruction of `LoadedAreaBound`: the vtable, the six phantom slots at +8, the hit
/// map at +0x24, and the vector and the base. The exception cleanup of `006270f0` is not
/// modeled, as in its translation.
pub fn fn_006270f0(e: &mut Engine, this: Ptr<LoadedAreaBound>) {
    e.mem.set_u32(this.addr(), LOADED_BOUND_VTABLE);
    for index in 0..6 {
        e.call(PHANTOM_RELEASE, &args![this.addr() + 8 + index * 4, 0u32]);
    }
    e.call(INTERFACE_RELEASE, &args![this.addr() + 0x24]);
    typed_call!(FAMILY, 0x0062_9e50, fn_00629e50(e, this.byte_add(0x24)));
    e.call(
        VECTOR_DESTRUCTOR,
        &args![this.addr() + 8, 4u32, 6u32, ELEMENT_DESTRUCTOR],
    );
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 006295e0
/// `LoadedAreaBound::WarpActor` (Xbox PDB): finds a warp point for the actor and applies it,
/// then clears the character controller's flag 0x20. JIP LN NVSE's ToggleNoZPosReset seam is at
/// `0x6295E9`, in place of the point's constructor: an answer of 1 skips the warp, 0 goes on
/// without it, and no answer builds the point as the exe does.
pub fn loaded_area_bound_warp_actor(e: &mut Engine, this: Ptr<LoadedAreaBound>, actor: Ptr) {
    let jip = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0062_95e9, &[actor.addr()])
    } else {
        None
    };
    if jip.is_some_and(|answer| answer != 0) {
        return;
    }
    e.with_stack(12, |e, point| {
        if jip.is_none() {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        }
        let actor_point = e.vcall(actor.addr(), 0x1f4, &[]).u32();
        typed_call!(
            FAMILY,
            0x0062_96d0,
            loaded_area_bound_find_warp_location(e, this, actor, Ptr::new(actor_point), point)
        );
        e.vcall(actor.addr(), 0x2a8, &args![point]);
        let controller = e.call(CHAR_CONTROLLER, &args![actor]).u32();
        if controller != 0 {
            let controller = e.call(CHAR_CONTROLLER, &args![actor]).u32();
            typed_call!(
                FAMILY,
                0x0062_9650,
                fn_00629650(e, Ptr::new(controller + 0x410), false)
            );
        }
    });
}

// Typed from 00629650
/// Sets or clears controller flag 0x20.
pub fn fn_00629650(e: &mut Engine, this: Ptr, enabled: bool) {
    typed_call!(FAMILY, 0x0062_9670, fn_00629670(e, this, 0x20, enabled));
}

// Typed from 00629670
/// Sets a controller flag mask, or clears it.
pub fn fn_00629670(e: &mut Engine, this: Ptr, mask: u32, enabled: bool) {
    if enabled {
        e.mem
            .set_u32(this.addr() + 4, e.mem.u32(this.addr() + 4) | mask);
    } else {
        typed_call!(FAMILY, 0x0062_96b0, fn_006296b0(e, this, mask));
    }
}

// Typed from 006296b0
/// Clears a controller flag mask.
pub fn fn_006296b0(e: &mut Engine, this: Ptr, mask: u32) {
    e.mem
        .set_u32(this.addr() + 4, e.mem.u32(this.addr() + 4) & !mask);
}

// Typed from 006296d0
/// `LoadedAreaBound::FindWarpLocation` (Xbox PDB): tries the navmesh Z at the requested point,
/// then the actor's current cell point, then a collision check against the cell, and writes the
/// first valid point to `out`. A point that no step accepts gets the cell's COC placement.
pub fn loaded_area_bound_find_warp_location(
    e: &mut Engine,
    this: Ptr<LoadedAreaBound>,
    actor: Ptr,
    requested: Ptr,
    out: Ptr,
) {
    e.with_stack(0x80, |e, stack| {
        let base = stack.addr();
        let transform = base;
        let shape = base + 0x20;
        let alternate = base + 0x3c;
        let nav_z = base + 0x48;
        let candidate = base + 0x4c;
        let normal = base + 0x5c;
        let auxiliary = base + 0x74;
        e.mem.set_u32(auxiliary, 0);
        let cell = e.get(this, LoadedAreaBound::pCurrentCell);
        let eligible = !actor.is_null() && e.vcall(actor.addr(), 0x100, &[]).bool();
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
        copy_point(e, candidate, requested.addr());
        let mut valid = false;
        if !actor.is_null() {
            let world = e.call(CELL_WORLD_SPACE, &args![cell]).u32();
            if e.call(NAV_MESH_Z, &args![candidate, cell, world, nav_z])
                .bool()
            {
                // The exe's copy quiets a signaling NaN (FLD then FSTP).
                let mut bits = e.mem.u32(nav_z);
                if bits & 0x7f80_0000 == 0x7f80_0000 && bits & 0x007f_ffff != 0 {
                    bits |= 0x0040_0000;
                }
                e.mem.set_u32(candidate + 8, bits);
                copy_point(e, out.addr(), candidate);
                valid = true;
            }
        }
        if !valid && eligible {
            let current_cell = e.vcall(actor.addr(), 0x298, &[]).u32();
            // The exe reloads pCurrentCell from the bound after the callback.
            if current_cell == e.get(this, LoadedAreaBound::pCurrentCell) {
                let point = e.vcall(actor.addr(), 0x29c, &args![alternate]).u32();
                copy_point(e, out.addr(), point);
                valid = true;
            }
        }
        if !valid
            && !eligible
            && !actor.is_null()
            && e.vcall(
                actor.addr(),
                0x138,
                &args![candidate, normal, auxiliary, 0u32],
            )
            .bool()
        {
            let tes: u32 = e.global(TES_SINGLETON);
            let found = e
                .call(
                    TES_FIND_AT,
                    &args![
                        tes,
                        e.mem.u32(candidate),
                        e.mem.u32(candidate + 4),
                        e.mem.u32(candidate + 8)
                    ],
                )
                .u32();
            if found != 0 && e.call(OBJECT_TYPE, &args![found]).u32() == 6 {
                copy_point(e, out.addr(), candidate);
                valid = true;
            }
        }
        if valid {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, shape));
            e.call(SHAPE_POINT, &args![shape, out]);
            e.call(TRANSFORM_RESET, &args![transform]);
            e.call(TRANSFORM_CONSTRUCT, &args![transform]);
            for (offset, addend) in [(0x10, 0x10), (0x1c, 0)] {
                let body = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, this.addr() + offset)
                );
                let body = e.call(COLLISION_OBJECT, &args![body]).u32();
                let body = e.call(BODY_LOOKUP, &args![body]).u32();
                e.call(TRANSFORM_POINT, &args![transform, body + addend]);
            }
            valid = typed_call!(
                FAMILY,
                0x0062_9930,
                fn_00629930(e, Ptr::new(transform), Ptr::new(shape))
            ) != 0;
        }
        if !valid {
            e.call(COC_PLACEMENT, &args![cell, out, normal]);
        }
    });
}

// Typed from 00629930
/// Transforms two collision shapes, combines them and returns whether the mode-7 test holds.
pub fn fn_00629930(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    e.with_stack(0x40, |e, stack| {
        let base = stack.addr();
        e.call(SHAPE_POINT_CHECK, &args![this, base + 0x20, other]);
        e.call(
            SHAPE_POINT_CHECK,
            &args![other, base + 0x10, this.addr() + 0x10],
        );
        e.call(SHAPE_COMBINE, &args![base, base + 0x20, base + 0x10]);
        e.call(SHAPE_TEST, &args![base, 7u32]).u32()
    })
}

// Typed from 006299a0
/// Constructs the embedded `hkArray`: empty, with the static-capacity flag.
pub fn fn_006299a0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0062_9a80, fn_00629a80(e, this));
    this
}

// Typed from 006299c0
/// Converts a body handle to the container's allocator and appends the supplied pointer.
pub fn fn_006299c0(e: &mut Engine, this: Ptr, value: Ptr) {
    e.with_stack(4, |e, temp| {
        e.mem.set_u8(temp.addr(), 0);
        let allocator = e.call(CONTAINER_ALLOCATOR, &args![temp, this]).u32();
        typed_call!(
            FAMILY,
            0x0062_9ad0,
            fn_00629ad0(e, this, Ptr::new(allocator), value)
        );
    });
}

// Typed from 006299f0
/// Constructs the hit map and installs its vtable.
pub fn fn_006299f0(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_9ba0, fn_00629ba0(e, this, hash_size));
    e.mem.set_u32(this.addr(), HIT_MAP_VTABLE);
    this
}

// Typed from 00629a20
/// Converts a body handle to the container's allocator and reserves array space.
pub fn fn_00629a20(e: &mut Engine, this: Ptr, size: i32) {
    e.with_stack(4, |e, temp| {
        e.mem.set_u8(temp.addr(), 0);
        let allocator = e.call(CONTAINER_ALLOCATOR, &args![temp, this]).u32();
        typed_call!(
            FAMILY,
            0x0062_9f70,
            fn_00629f70(e, this, Ptr::new(allocator), size)
        );
    });
}

// Typed from 00629a50
/// `NiTMap<bhkRigidBody *,unsigned short>` scalar deleting destructor (Xbox PDB).
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_9e50, fn_00629e50(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00629a80
/// Initializes an `hkArray` header: empty, with the static-capacity flag.
pub fn fn_00629a80(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, 0);
    e.mem.set_u32(this.addr() + 8, 0x8000_0000);
    this
}

// Typed from 00629ab0
/// Returns the address of an array entry, including out-of-range indices.
pub fn fn_00629ab0(e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    Ptr::new(
        e.mem
            .u32(this.addr())
            .wrapping_add((index as u32).wrapping_mul(4)),
    )
}

// Typed from 00629ad0
/// Grows an `hkArray` if full, copies one pointer in and increments its count.
pub fn fn_00629ad0(e: &mut Engine, this: Ptr, allocator: Ptr, value: Ptr) {
    let capacity = e.call(ARRAY_CAPACITY, &args![this]).u32();
    let count = e.mem.u32(this.addr() + 4);
    if count == capacity {
        e.call(ARRAY_GROW, &args![allocator, this, 4u32]);
    }
    let destination = e
        .mem
        .u32(this.addr())
        .wrapping_add(e.mem.u32(this.addr() + 4).wrapping_mul(4));
    e.call(ELEMENT_COPY, &args![destination, 1u32, value, 0u32]);
    e.mem
        .set_u32(this.addr() + 4, e.mem.u32(this.addr() + 4).wrapping_add(1));
}

// Typed from 00629b40
/// Normal destruction of a helper object: its array and then its base. The exception cleanup
/// of `00629b40` is not modeled, as in its translation.
pub fn fn_00629b40(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0062_a080, fn_0062a080(e, this));
    e.call(BASE_RELEASE, &args![this]);
}

// Typed from 00629ba0
/// Initializes a hash map: the base vtable, the hash size, the item count and the bucket array,
/// cleared after the allocator callback (which can change the hash size).
pub fn fn_00629ba0(e: &mut Engine, this: Ptr, hash_size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr() + 4, hash_size);
    e.mem.set_u32(this.addr() + 0xc, 0);
    let bytes = hash_size.wrapping_mul(4);
    let table = e.call(BUCKETS_ALLOCATE, &args![bytes]).u32();
    e.mem.set_u32(this.addr() + 8, table);
    let clear_bytes = e.mem.u32(this.addr() + 4).wrapping_mul(4);
    e.call(MEMORY_CLEAR, &args![table, 0u32, clear_bytes]);
    this
}

// Typed from 00629c10
/// Inserts a body-to-hit-count entry, or updates an existing one. Slot 4 hashes the key, slot 8
/// compares it, slot 0x14 allocates an item and slot 0xc sets key and value.
pub fn fn_00629c10(e: &mut Engine, this: Ptr, key: Ptr, value: u16) {
    let bucket = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.mem.u32(this.addr() + 8);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let equal = e
            .vcall(this.addr(), 8, &args![key, e.mem.u32(item + 4)])
            .bool();
        if equal {
            e.mem.set_u16(item + 8, value);
            return;
        }
        item = e.mem.u32(item);
    }
    item = e.vcall(this.addr(), 0x14, &[]).u32();
    e.vcall(this.addr(), 0xc, &args![item, key, value]);
    // Both callbacks can relocate the table; the exe reloads it.
    let table = e.mem.u32(this.addr() + 8);
    let slot = table.wrapping_add(bucket.wrapping_mul(4));
    e.mem.set_u32(item, e.mem.u32(slot));
    e.mem.set_u32(slot, item);
    e.mem.set_u32(
        this.addr() + 0xc,
        e.mem.u32(this.addr() + 0xc).wrapping_add(1),
    );
}

// Typed from 00629cf0
/// Looks up a body key, writing the 16-bit hit count only when it is found.
pub fn fn_00629cf0(e: &mut Engine, this: Ptr, key: Ptr, out: Ptr) -> bool {
    let bucket = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.mem.u32(this.addr() + 8);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        if e.vcall(this.addr(), 8, &args![key, e.mem.u32(item + 4)])
            .bool()
        {
            e.mem.set_u16(out.addr(), e.mem.u16(item + 8));
            return true;
        }
        item = e.mem.u32(item);
    }
    false
}

// Typed from 00629d70
/// Reads an iterator entry's key and value, then advances the iterator to the next chain item or
/// the next non-empty bucket.
pub fn fn_00629d70(e: &mut Engine, this: Ptr, iterator: Ptr, key_out: Ptr, value_out: Ptr) {
    let item = e.mem.u32(iterator.addr());
    e.mem.set_u32(key_out.addr(), e.mem.u32(item + 4));
    e.mem.set_u16(value_out.addr(), e.mem.u16(item + 8));
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(iterator.addr(), next);
        return;
    }
    let bucket = e.vcall(this.addr(), 4, &args![e.mem.u32(item + 4)]).u32();
    let count = e.mem.u32(this.addr() + 4);
    let table = e.mem.u32(this.addr() + 8);
    for index in bucket.wrapping_add(1)..count {
        let next = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if next != 0 {
            e.mem.set_u32(iterator.addr(), next);
            return;
        }
    }
    e.mem.set_u32(iterator.addr(), 0);
}

// Typed from 00629e20
/// `NiTMapBase<...>::SetValue` (Xbox PDB): stores the key at +4 and the 16-bit value at +8.
pub fn ni_t_map_base_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: Ptr, value: u16) {
    e.mem.set_u32(item.addr() + 4, key.addr());
    e.mem.set_u16(item.addr() + 8, value);
}

// Typed from 00629e50
/// Normal destruction of the hit map: its vtable, the interface release and the map base. The
/// exception cleanup of `00629e50` is not modeled, as in its translation.
pub fn fn_00629e50(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), HIT_MAP_VTABLE);
    e.call(INTERFACE_RELEASE, &args![this]);
    typed_call!(FAMILY, 0x0062_9eb0, fn_00629eb0(e, this));
}

// Typed from 00629eb0
/// Destroys a map base: its vtable, the interface release and the bucket table's free.
pub fn fn_00629eb0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MAP_BASE_VTABLE);
    e.call(INTERFACE_RELEASE, &args![this]);
    e.call(BUCKETS_FREE, &args![e.mem.u32(this.addr() + 8)]);
}

// Typed from 00629ee0
/// `NiTMap<bhkRigidBody *,unsigned short>::DeleteItem` (Xbox PDB): clears the item's value and
/// frees it through the map's item manager at +0xc.
pub fn ni_t_map_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    e.mem.set_u16(item.addr() + 8, 0);
    e.call(MAP_ITEM_FREE, &args![this.addr() + 0xc, item]);
}

// Typed from 00629f10
/// Finds a needle pointer in `[start, end)`, where a negative `end` means the array's size, or
/// returns -1.
pub fn fn_00629f10(e: &mut Engine, this: Ptr, needle: Ptr, start: i32, end: i32) -> i32 {
    let end = if end < 0 {
        e.mem.u32(this.addr() + 4) as i32
    } else {
        end
    };
    let mut index = start;
    while index < end {
        let base = e.mem.u32(this.addr());
        let at = base.wrapping_add((index as u32).wrapping_mul(4));
        if e.mem.u32(at) == e.mem.u32(needle.addr()) {
            return index;
        }
        index = index.wrapping_add(1);
    }
    -1
}

// Typed from 00629f70
/// Reserves at least `required` elements: doubles the capacity when that is larger.
pub fn fn_00629f70(e: &mut Engine, this: Ptr, allocator: Ptr, required: i32) {
    let capacity = e.call(ARRAY_CAPACITY, &args![this]).i32();
    if capacity < required {
        let doubled = capacity.wrapping_shl(1);
        let target = if doubled > required {
            doubled
        } else {
            required
        };
        e.call(ARRAY_RESERVE, &args![allocator, this, target, 4u32]);
    }
}

// Typed from 00629fd0
/// Constructs a simple pointer array with zero initial size.
pub fn fn_00629fd0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_INIT, &args![this, 0u32, 0u32]);
    this
}

// Typed from 0062a000
/// Destroys the simple pointer array's contents.
pub fn fn_0062a000(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SIMPLE_ARRAY_VTABLE);
    e.call(SIMPLE_ARRAY_RELEASE, &args![this, 1u32]);
}

// Typed from 0062a020
/// Scalar deleting destructor of the map base (Xbox PDB).
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_9eb0, fn_00629eb0(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0062a050
/// Scalar deleting destructor of `BSSimpleArray<bhkRigidBody *,1024>` (Xbox PDB).
pub fn bs_simple_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_a000, fn_0062a000(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 0062a080
/// Converts an array handle to the container's allocator and releases it.
pub fn fn_0062a080(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, temp| {
        e.mem.set_u8(temp.addr(), 0);
        let allocator = e.call(CONTAINER_ALLOCATOR, &args![temp, this]).u32();
        e.call(ARRAY_RELEASE_BODY, &args![this, allocator]);
    });
}

/// This unit's typed functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0062_70c0,
            loaded_area_bound_scalar_deleting_destructor(
                Ptr<LoadedAreaBound>,
                u32,
            ) -> Ptr<LoadedAreaBound>
        ),
        entry!(0x0062_70f0, fn_006270f0(Ptr<LoadedAreaBound>)),
        entry!(
            0x0062_95e0,
            loaded_area_bound_warp_actor(Ptr<LoadedAreaBound>, Ptr)
        ),
        entry!(0x0062_9650, fn_00629650(Ptr, bool)),
        entry!(0x0062_9670, fn_00629670(Ptr, u32, bool)),
        entry!(0x0062_96b0, fn_006296b0(Ptr, u32)),
        entry!(
            0x0062_96d0,
            loaded_area_bound_find_warp_location(Ptr<LoadedAreaBound>, Ptr, Ptr, Ptr)
        ),
        entry!(0x0062_9930, fn_00629930(Ptr, Ptr) -> u32),
        entry!(0x0062_99a0, fn_006299a0(Ptr) -> Ptr),
        entry!(0x0062_99c0, fn_006299c0(Ptr, Ptr)),
        entry!(0x0062_99f0, fn_006299f0(Ptr, u32) -> Ptr),
        entry!(0x0062_9a20, fn_00629a20(Ptr, i32)),
        entry!(0x0062_9a50, ni_t_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0062_9a80, fn_00629a80(Ptr) -> Ptr),
        entry!(0x0062_9ab0, fn_00629ab0(Ptr, i32) -> Ptr),
        entry!(0x0062_9ad0, fn_00629ad0(Ptr, Ptr, Ptr)),
        entry!(0x0062_9b40, fn_00629b40(Ptr)),
        entry!(0x0062_9ba0, fn_00629ba0(Ptr, u32) -> Ptr),
        entry!(0x0062_9c10, fn_00629c10(Ptr, Ptr, u16)),
        entry!(0x0062_9cf0, fn_00629cf0(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0062_9d70, fn_00629d70(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x0062_9e20, ni_t_map_base_set_value(Ptr, Ptr, Ptr, u16)),
        entry!(0x0062_9e50, fn_00629e50(Ptr)),
        entry!(0x0062_9eb0, fn_00629eb0(Ptr)),
        entry!(0x0062_9ee0, ni_t_map_delete_item(Ptr, Ptr)),
        entry!(0x0062_9f10, fn_00629f10(Ptr, Ptr, i32, i32) -> i32),
        entry!(0x0062_9f70, fn_00629f70(Ptr, Ptr, i32)),
        entry!(0x0062_9fd0, fn_00629fd0(Ptr) -> Ptr),
        entry!(0x0062_a000, fn_0062a000(Ptr)),
        entry!(
            0x0062_a020,
            ni_t_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x0062_a050,
            bs_simple_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0062_a080, fn_0062a080(Ptr)),
    ]
}
