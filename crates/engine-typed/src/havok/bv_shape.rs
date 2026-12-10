//! `hkpBvShape`: the bounding-volume shape that wraps another shape with its bounding shape,
//! and the single-shape container it holds. Its destructors, its constructor, the container
//! getter, the AABB and ray cast forwards and the content statistics report.

use super::sdk;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// `hkReferencedObject` reference count increment (`00c90510`) and release (`00c905b0`), both
/// with `this` in `ECX` and nothing on the stack.
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `hkReferencedObject::calcContentStatistics` (`this` in `ECX`, collector, class).
const REFERENCED_OBJECT_CALC_CONTENT_STATISTICS: u32 = 0x00c9_0360;
/// The `hkClass` `hkpBvShape::calcContentStatistics` passes to it, and the string the
/// collector's slot `0xC` is given first.
const BV_SHAPE_CLASS: u32 = 0x0126_8910;
const CONTAINER_LABEL: u32 = 0x010c_6fec;
/// Vtables: the shape container sub-object (`+0x14` of the shape) while it is alive and
/// after it is destroyed, the shape itself while it is alive and once its destructor is done.
const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
const CONTAINER_VTABLE_DESTROYED: u32 = 0x010c_6fb0;
const BV_SHAPE_VTABLE: u32 = 0x010c_6ff8;
const BASE_VTABLE: u32 = 0x0102_e388;
/// The shape type the constructor stores in `+0xC`.
const BV_SHAPE_TYPE: u32 = 0x1b;
/// The profiling label `"TtrcBvShape"`.
const PROFILE_BEGIN_BV_SHAPE: u32 = 0x010c_7024;
/// `hkpShapeRayCastOutput::m_shapeKeyIndex` (`+0x40`) and the start of its `m_shapeKeys`
/// (`+0x20`).
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const OUT_SHAPE_KEYS: u32 = 0x20;

// Typed from 00c9d8c0
/// `hkpSingleShapeContainer`'s scalar deleting destructor (engine map): `ECX` = container,
/// one stack word (the flags, which the code never reads and which free nothing). Sets the
/// live vtable `010c6fd0`, releases the shape at `+4` when there is one, then sets the
/// destroyed vtable `010c6fb0`. Returns `this`.
pub fn container_scalar_deleting_destructor(e: &mut Engine, this: Ptr, _flags: u32) -> Ptr {
    let shape = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), CONTAINER_VTABLE);
    if shape != 0 {
        e.call(REMOVE_REFERENCE, &args![shape]);
    }
    e.mem.set_u32(this.addr(), CONTAINER_VTABLE_DESTROYED);
    this
}

// Typed from 00c9d8f0
/// `hkpBvShape::calcContentStatistics` (engine map): `ECX` = shape, the collector and one
/// more word (never read) on the stack. Calls the collector's slot `0xC` with the label at
/// `010c6fec`, the shape at `+0x18` and 0, then `hkReferencedObject::calcContentStatistics`
/// with the class at `01268910`.
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: u32, _unused_1: u32) {
    let child = e.mem.u32(this.addr() + 0x18);
    e.vcall(collector, 0xc, &args![CONTAINER_LABEL, child, 0u32]);
    e.call(
        REFERENCED_OBJECT_CALC_CONTENT_STATISTICS,
        &args![this, collector, BV_SHAPE_CLASS],
    );
}

// Typed from 00c9d920
/// `hkpBvShape::getContainer` (engine map): the shape container sub-object, `this + 0x14`.
pub fn get_container(_e: &mut Engine, this: Ptr) -> u32 {
    this.addr() + 0x14
}

// Typed from 00c9d930
/// The destructor of the bounding-volume shape (no engine-map name; `ECX` = shape): sets the
/// vtable `010c6ff8`, releases the shape at `+0x10` (the code does not test it for null),
/// sets the container vtable at `+0x14` to `010c6fd0`, releases the shape at `+0x18` when
/// there is one, then sets the container vtable `010c6fb0` and the shape vtable `0102e388`.
pub fn destructor(e: &mut Engine, this: Ptr) {
    let shape = this.addr();
    let bounding = e.mem.u32(shape + 0x10);
    e.mem.set_u32(shape, BV_SHAPE_VTABLE);
    e.call(REMOVE_REFERENCE, &args![bounding]);
    let child = e.mem.u32(shape + 0x18);
    e.mem.set_u32(shape + 0x14, CONTAINER_VTABLE);
    if child != 0 {
        e.call(REMOVE_REFERENCE, &args![child]);
    }
    e.mem.set_u32(shape + 0x14, CONTAINER_VTABLE_DESTROYED);
    e.mem.set_u32(shape, BASE_VTABLE);
}

// Typed from 00c9d970
/// `hkpBvShape::getAabbImpl` (engine map): `ECX` = shape, three stack words (the transform,
/// the tolerance as a `float` loaded and stored on the x87 stack, the output). Calls the
/// bounding shape's (the one at `+0x10`) slot `0x1C` with them.
pub fn get_aabb_impl(e: &mut Engine, this: Ptr, transform: u32, tolerance: f32, out: u32) {
    let bounding = e.mem.u32(this.addr() + 0x10);
    e.vcall(bounding, 0x1c, &args![transform, x87_quiet(tolerance), out]);
}

// Typed from 00c9d990
/// The constructor of the bounding-volume shape (no engine-map name; `ECX` = shape, the
/// bounding shape and the contained shape on the stack): stores the bounding shape at
/// `+0x10`, the reference count word `+6` = 1, user data 0, type `0x1b`, the vtable, the
/// container vtable `010c6fd0` at `+0x14` and the contained shape at `+0x18`, then takes
/// a reference on each (the contained shape first). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, bounding: u32, child: u32) -> Ptr {
    let shape = this.addr();
    e.mem.set_u32(shape + 0x10, bounding);
    e.mem.set_u16(shape + 6, 1);
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, BV_SHAPE_TYPE);
    e.mem.set_u32(shape, BV_SHAPE_VTABLE);
    e.mem.set_u32(shape + 0x14, CONTAINER_VTABLE);
    e.mem.set_u32(shape + 0x18, child);
    e.call(ADD_REFERENCE, &args![child]);
    e.call(ADD_REFERENCE, &args![bounding]);
    this
}

// Typed from 00c9d9e0
/// `hkpBvShape::castRayImpl` (engine map): `ECX` = shape, three stack words (the hit flag
/// byte pointer, the input, the output). Between profiling records `"TtrcBvShape"` and `"Et"`
/// it counts a level in the output (`+0x40`), calls the contained shape's (`+0x18`) slot
/// `0x20` with the three words, drops the level and, when the flag byte is set, clears the
/// shape key at the new level (`+0x20 + level * 4`). Returns the flag byte pointer.
pub fn cast_ray_impl(e: &mut Engine, this: Ptr, hit: Ptr, input: u32, output: Ptr) -> Ptr {
    sdk::monitor_record(e, PROFILE_BEGIN_BV_SHAPE);
    let output_address = output.addr();
    let level = e
        .mem
        .u32(output_address + OUT_SHAPE_KEY_INDEX)
        .wrapping_add(1);
    e.mem.set_u32(output_address + OUT_SHAPE_KEY_INDEX, level);
    let child = e.mem.u32(this.addr() + 0x18);
    e.vcall(child, 0x20, &args![hit, input, output]);
    let level = e
        .mem
        .u32(output_address + OUT_SHAPE_KEY_INDEX)
        .wrapping_sub(1);
    e.mem.set_u32(output_address + OUT_SHAPE_KEY_INDEX, level);
    if e.mem.u8(hit.addr()) != 0 {
        let key = output_address
            .wrapping_add(OUT_SHAPE_KEYS)
            .wrapping_add(level.wrapping_mul(4));
        e.mem.set_u32(key, 0);
    }
    sdk::monitor_record(e, sdk::PROFILE_END);
    hit
}

// Typed from 00c9da80
/// `hkpBvShape::castRayWithCollectorImpl` (engine map): `ECX` = shape, three stack words
/// (`result`, `collector`, `third`). Between profiling records `"TtrcBvShape"` and `"Et"` it
/// calls the contained shape's (`+0x18`) slot `0x24` with `result`, the address of a 16-byte
/// record on the stack (the contained shape, 0, the word at `+8` of `collector`, `collector`)
/// and `third`.
pub fn cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    collector: u32,
    third: u32,
) {
    sdk::monitor_record(e, PROFILE_BEGIN_BV_SHAPE);
    let child = e.mem.u32(this.addr() + 0x18);
    let collector_word = e.mem.u32(collector + 8);
    e.with_stack(0x10, |e, record| {
        e.mem.set_u32(record.addr(), child);
        e.mem.set_u32(record.addr() + 4, 0);
        e.mem.set_u32(record.addr() + 8, collector_word);
        e.mem.set_u32(record.addr() + 0xc, collector);
        e.vcall(child, 0x24, &args![result, record, third]);
    });
    sdk::monitor_record(e, sdk::PROFILE_END);
}

// Typed from 00c9db30
/// Deleting destructor: runs the base destructor (`0x00c9_d930`) on `this` and, when bit 0 of
/// `flags` is set, returns the block to the memory router's allocator (slot `8`) with the
/// 16-bit size kept at `this + 4`. Returns `this`. The class is unconfirmed.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.call(0x00c9_d930, &args![this]);
    if flags & 1 != 0 {
        let router = e.call(0x00c8_5750, &args![]).u32();
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
