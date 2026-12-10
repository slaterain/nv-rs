//! The array of 4-byte `NiPointer` elements (the Xbox PDB unit `fallout/magic`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_00822780.rs`), native: building the
//! elements in place, the array object's constructor, destroying them in place, and the
//! element's scalar deleting destructor.
//!
//! **Threads.** Arrays of forms are made and destroyed on the main thread (menus, loading) and
//! read by the AI threads: [`super::MAGIC`] is `Threads::Both`. No floats.

use engine_core::prelude::*;

/// The placement call `006e6da0` (`cdecl`: element size 4, the element's address) and the
/// pointer constructor `00633c90` (`thiscall`: the object, 0).
const PLACE_ELEMENT: u32 = 0x006e_6da0;
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
/// The `NiPointer` destructor body `0045cec0` (`thiscall`) and the free `00401030`.
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const FREE: u32 = 0x0040_1030;

/// Builds `count` elements at `block`: each placed by `006e6da0(4, address)` and, when it
/// answers an object, constructed by `00633c90(object, 0)`.
fn build_elements(e: &mut Engine, block: u32, count: u32) {
    for index in 0..count {
        let object = e
            .call(
                PLACE_ELEMENT,
                &args![4u32, block.wrapping_add(index.wrapping_mul(4))],
            )
            .u32();
        if object != 0 {
            e.call(POINTER_CONSTRUCT, &args![object, 0u32]);
        }
    }
}

// Typed from 00822780
/// Unnamed (`thiscall`, `RET 8`: `block` and `count`; the array in `ECX` is saved and never
/// read): for each index below `count` (unsigned) calls `006e6da0(4, block + index * 4)` and,
/// when that returns a non-null object, runs `00633c90(object, 0)` on it.
pub fn construct_elements(e: &mut Engine, _this: Ptr, block: u32, count: u32) {
    build_elements(e, block, count);
}

// Typed from 00822860
/// The array object's constructor (`RET 8`, `this` in `ECX`): clears +4 (block), +8 (used
/// count) and +0xc (capacity); `size` is raised to `used` when `used` is larger (unsigned);
/// when `size` is non-zero the block is `vtable[+4](size)` and the capacity is `size`; when
/// `used` is non-zero the block's elements are built with `00822780(this, block, used)` and
/// the used count is `used`.
pub fn array_object_construct(e: &mut Engine, this: Ptr, size: u32, used: u32) {
    let base = this.addr();
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, 0);
    let size = size.max(used);
    if size != 0 {
        let block = e.vcall(base, 4, &args![size]).u32();
        e.mem.set_u32(base + 4, block);
        e.mem.set_u32(base + 0xc, size);
    }
    if used != 0 {
        let block = e.mem.u32(base + 4);
        typed_call!(
            super::FAMILY,
            0x0082_2780,
            construct_elements(e, this, block, used)
        );
        e.mem.set_u32(base + 8, used);
    }
}

/// The element's scalar deleting destructor body: the pointer destructor, then the free when
/// bit 0 of `flags` is set.
fn delete_element(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(POINTER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 008228f0
/// The scalar deleting destructor of a 4-byte `NiPointer` element (`thiscall`, `RET 4`: the
/// flags): the destructor body `0045cec0` and the free `00401030` when bit 0 of the flags is
/// set. Returns `this`.
pub fn element_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_element(e, this, flags)
}

// Typed from 00822820
/// Destroys `count` elements at `block` in place (`thiscall`, `RET 8`; the array in `ECX` is
/// not read): for each index below `count` (unsigned) runs `008228f0` on
/// `block + index * 4` with 0 (destroy without freeing).
pub fn destroy_elements(e: &mut Engine, _this: Ptr, block: u32, count: u32) {
    for index in 0..count {
        typed_call!(
            super::FAMILY,
            0x0082_28f0,
            element_delete(e, Ptr::new(block.wrapping_add(index.wrapping_mul(4))), 0)
        );
    }
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_2780, construct_elements(Ptr, u32, u32)),
        entry!(0x0082_2860, array_object_construct(Ptr, u32, u32)),
        entry!(0x0082_2820, destroy_elements(Ptr, u32, u32)),
        entry!(0x0082_28f0, element_delete(Ptr, u32) -> Ptr),
    ]
}
