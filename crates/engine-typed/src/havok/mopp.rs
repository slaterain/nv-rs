//! The MOPP trees (the compiled bounding-volume code of the world's meshes: buildings, rocks,
//! furniture): the shape's box query and its ray cast with a collector, and the virtual machines'
//! entries that set up the walk of the code: the box query's integer bounds and first record, the
//! long ray's segment in the code's own space. The walks themselves (`queryAabbOnTree`,
//! `queryRayOnTree`) stay by address.
//!
//! The shape (`hkpMoppBvTreeShape`): the code's offset and scale (+0x20, the scale +0x2c), the code
//! (+0x18, its size +0x1c) and the child shape (+0x34, its container at +0x10 of it). A code
//! description (`hkpMoppCode`, built on the stack): the offset and scale (+0x10), the code (+0x20),
//! its size twice (+0x24, +0x28) and the build type 2 (+0x2c).

use super::{agents, FAMILY};
use crate::native::{to_float, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{fistp, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

/// `hkpMoppObbVirtualMachine::queryAabbOnTree` and `hkpMoppLongRayVirtualMachine::queryRayOnTree`
/// (Xbox PDB): the walks.
const QUERY_AABB_ON_TREE: u32 = 0x00dd_1400;
const QUERY_RAY_ON_TREE: u32 = 0x00dd_1f30;
/// The largest integer extent of a code (`01091c00`, the double 2^24).
const QUERY_RANGE: f64 = 16_777_216.0;
/// The long ray's integer scale (1/65536).
const RAY_SCALE: f32 = 1.0 / 65536.0;
/// The profiling labels of the ray cast: `TtrcMopp` and the end.
const LABEL_MOPP: u32 = 0x010d_0de4;
const LABEL_END: u32 = 0x010c_41f8;

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

fn short(e: &Engine, at: u32) -> u32 {
    i32::from(e.mem.u16(at) as i16) as u32
}

/// The shape's code description at `blob`.
fn code_blob(e: &mut Engine, shape: u32, blob: u32) {
    for k in (0..16).step_by(4) {
        let w = e.mem.u32(shape.wrapping_add(0x20 + k));
        e.mem.set_u32(blob.wrapping_add(0x10 + k), w);
    }
    let code = e.mem.u32(shape.wrapping_add(0x18));
    let size = e.mem.u32(shape.wrapping_add(0x1c));
    e.mem.set_u32(blob.wrapping_add(0x20), code);
    e.mem.set_u32(blob.wrapping_add(0x24), size);
    e.mem.set_u32(blob.wrapping_add(0x28), size);
    e.mem.set_u8(blob.wrapping_add(0x2c), 2);
}

// Typed from 00dd1da0
/// `hkpMoppObbVirtualMachine::queryAabb` (Xbox PDB; `thiscall(this, &code, &box, &output)`): the
/// output (+0) and the code (+0x30) noted; each of the box's three lanes in the code's integers,
/// `FISTP((corner - origin) * scale) - 1` for the minimum (+0x20) and `+ 1` for the maximum (+0x10)
/// (the x87 steps at the thread's precision, the product stored as a float first); then the first
/// record of the walk from their low halves (the top's high half), whether the code starts with
/// the marker byte 0x0d (+0x34), and the walk.
pub fn obb_query_aabb(e: &mut Engine, this: Ptr, code: Ptr, bounds: Ptr, output: Ptr) {
    let (t, m, b) = (this.addr(), code.addr(), bounds.addr());
    e.mem.set_u32(t, output.addr());
    e.mem.set_u32(t.wrapping_add(0x30), m);
    let scale = x87_quiet_bits(e.mem.u32(m.wrapping_add(0x1c)));
    let integer = |e: &Engine, at: u32, origin: u32| -> i32 {
        let corner = x87_quiet_bits(e.mem.u32(at));
        let product = at_precision!(((R::load(corner) - R::load(origin)) * R::load(scale)).store());
        fistp(f64::from(f32::from_bits(product)))
    };
    for k in (0..12).step_by(4) {
        let origin = x87_quiet_bits(e.mem.u32(m.wrapping_add(0x10 + k)));
        let low = integer(e, b.wrapping_add(k), origin);
        e.mem.set_i32(t.wrapping_add(0x20 + k), low.wrapping_sub(1));
        let high = integer(e, b.wrapping_add(0x10 + k), origin);
        e.mem
            .set_i32(t.wrapping_add(0x10 + k), high.wrapping_add(1));
    }
    e.with_stack(0x40, |e, record| {
        let r = record.addr();
        for k in (0..0x40).step_by(4) {
            e.mem.set_u32(r.wrapping_add(k), 0);
        }
        let top = ((e.mem.u32(t.wrapping_add(0x18)) as i32) >> 16).wrapping_add(1) as u32;
        let words = [
            short(e, t.wrapping_add(0x12)).wrapping_add(1),
            short(e, t.wrapping_add(0x16)).wrapping_add(1),
            top,
            0,
            short(e, t.wrapping_add(0x22)),
            short(e, t.wrapping_add(0x26)),
            short(e, t.wrapping_add(0x2a)),
        ];
        for (k, w) in (0u32..).zip(words) {
            e.mem.set_u32(r.wrapping_add(4 * k), w);
        }
        let bytes = e.mem.u32(m.wrapping_add(0x20));
        let marker = u32::from(e.mem.u8(bytes) != 0x0d).wrapping_sub(1);
        e.mem.set_u32(t.wrapping_add(0x34), marker);
        e.call(QUERY_AABB_ON_TREE, &args![t, r, bytes, 0u32]);
    });
}

// Typed from 00d54810
/// `hkMoppBvTreeShapeBase::queryAabbImpl` (Xbox PDB; `thiscall(this, &aabb, buffer, capacity)`): the
/// box clamped to the code's range (`MAXPS(offset, min)`, `MINPS(2^24 / scale + offset, max)`),
/// [`obb_query_aabb`] on a code description into a stack `hkArray` `(buffer, 0, capacity | the
/// don't-free flag)`; answers the hits' count, and frees the array's block through the memory
/// router's allocator (slot 0x10) when the flag was cleared.
pub fn shape_query_aabb(e: &mut Engine, this: Ptr, aabb: Ptr, buffer: u32, capacity: u32) -> u32 {
    let at = this.addr();
    let offset = load(e, at.wrapping_add(0x20));
    let step = to_float(QUERY_RANGE / f64::from(e.mem.f32(at.wrapping_add(0x2c))));
    let (min, max) = (
        load(e, aabb.addr()),
        load(e, aabb.addr().wrapping_add(0x10)),
    );
    let lo: Vec4 = std::array::from_fn(|l| {
        if offset[l] > min[l] {
            offset[l]
        } else {
            min[l]
        }
    });
    let hi: Vec4 = std::array::from_fn(|l| {
        let high = step + offset[l];
        if high < max[l] {
            high
        } else {
            max[l]
        }
    });
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let array = frame.wrapping_add(0x10);
        e.mem.set_u32(array, buffer);
        e.mem.set_u32(array.wrapping_add(4), 0);
        e.mem.set_u32(array.wrapping_add(8), capacity | 0x8000_0000);
        store(e, frame.wrapping_add(0x20), lo);
        store(e, frame.wrapping_add(0x30), hi);
        let machine = frame.wrapping_add(0x40);
        let blob = frame.wrapping_add(0x80);
        code_blob(e, at, blob);
        let [m, c, b, o] = [machine, blob, frame.wrapping_add(0x20), array].map(Ptr::new);
        typed_call!(FAMILY, 0x00dd_1da0, obb_query_aabb(e, m, c, b, o));
        let hits = e.mem.u32(machine);
        let count = e.mem.u32(hits.wrapping_add(4));
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        e.mem.set_u32(array.wrapping_add(4), 0);
        let flags = e.mem.u32(array.wrapping_add(8));
        if flags as i32 >= 0 {
            let allocator = e.mem.u32(router.wrapping_add(0x10));
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (flags & 0x3fff_ffff) * 4]);
        }
        count
    })
}

// Typed from 00dd2ed0
/// `hkpMoppLongRayVirtualMachine::queryLongRay` with a collector (Xbox PDB; `thiscall(this,
/// container, &code, &ray, &body, collector)`): the shape container (+0x64), the collector (+0x5c),
/// the body record (+0x60), no hit yet (+0x58) and the collector's fraction (+0x54) noted; the code (+0x10) and its
/// inverse scale (`1 / scale`, +0x14), the ray (+0x20, +0x30) and its filter words (+0x40, +0x44),
/// the hit flag cleared (+0x50) and the marker test (+0x68); then the walk on the ray's segment in
/// the code's integers (`scale / 65536 * (point - origin)`, lane by lane).
pub fn long_ray(
    e: &mut Engine,
    this: Ptr,
    container: u32,
    tree: Ptr,
    ray: Ptr,
    body: u32,
    collector: Ptr,
) {
    let (t, tree, ray) = (this.addr(), tree.addr(), ray.addr());
    e.mem.set_u32(t.wrapping_add(0x64), container);
    e.mem.set_u32(t.wrapping_add(0x5c), collector.addr());
    e.mem.set_u32(t.wrapping_add(0x60), body);
    e.mem.set_u32(t.wrapping_add(0x58), 0);
    let fraction = x87_quiet_bits(e.mem.u32(collector.addr().wrapping_add(4)));
    e.mem.set_u32(t.wrapping_add(0x54), fraction);
    let extent = e.mem.f32(tree.wrapping_add(0x1c));
    e.mem.set_u32(t.wrapping_add(0x10), tree);
    let inverse = to_float(1.0f64 / f64::from(extent));
    e.mem.set_f32(t.wrapping_add(0x14), inverse);
    let bytes = e.mem.u32(tree.wrapping_add(0x20));
    let scale = extent * RAY_SCALE;
    let origin = load(e, tree.wrapping_add(0x10));
    let (start, end) = (load(e, ray), load(e, ray.wrapping_add(0x10)));
    for k in (0..0x10).step_by(4) {
        let from = e.mem.u32(ray.wrapping_add(k));
        e.mem.set_u32(t.wrapping_add(0x20 + k), from);
        let to = e.mem.u32(ray.wrapping_add(0x10 + k));
        e.mem.set_u32(t.wrapping_add(0x30 + k), to);
    }
    for k in [0x20u32, 0x24] {
        let w = e.mem.u32(ray.wrapping_add(k));
        e.mem.set_u32(t.wrapping_add(0x20 + k), w);
    }
    e.mem.set_u8(t.wrapping_add(0x50), 0);
    let marker = if e.mem.u8(bytes) != 0x0d { 0 } else { u32::MAX };
    e.mem.set_u32(t.wrapping_add(0x68), marker);
    e.with_stack(0x60, |e, block| {
        let state = block.addr();
        let segment = state.wrapping_add(0x20);
        e.mem.set_f32(state.wrapping_add(0x14), scale);
        let from: Vec4 = std::array::from_fn(|l| scale * (start[l] - origin[l]));
        let to: Vec4 = std::array::from_fn(|l| scale * (end[l] - origin[l]));
        store(e, segment, from);
        store(e, segment.wrapping_add(0x10), to);
        e.call(QUERY_RAY_ON_TREE, &args![t, state, bytes, segment, 0u32]);
    });
}

/// The vtable of `hkpMoppModifier` (confirmed through its RTTI locator) and the block release
/// (`00401030`, cdecl: the block).
const MOPP_MODIFIER_VTABLE: u32 = 0x010e_8894;
const RELEASE_BLOCK: u32 = 0x0040_1030;

// Typed from 00e00910
/// `hkpMoppModifier::_scalar_deleting_destructor_` (Xbox PDB name): sets the vtable of
/// `hkpMoppModifier` and, when bit 0 of `flags` (a byte) is set, releases the block through
/// `00401030`. Answers `this`.
pub fn mopp_modifier_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), MOPP_MODIFIER_VTABLE);
    if flags & 1 != 0 {
        e.call(RELEASE_BLOCK, &args![this]);
    }
    this
}

// Typed from 00d54720
/// `hkpMoppBvTreeShape::castRayWithCollectorImpl` (Xbox PDB; `thiscall(this, &input, &body,
/// collector)`): between the `TtrcMopp` and end profiling records, [`long_ray`] against the child's
/// container with a stack body record `(child, 0, body +8, body)` and a code description.
pub fn shape_cast_ray(e: &mut Engine, this: Ptr, input: u32, body: Ptr, collector: u32) {
    agents::profile_record(e, LABEL_MOPP);
    let child = e.mem.u32(this.addr().wrapping_add(0x34));
    let body_word = e.mem.u32(body.addr().wrapping_add(8));
    e.with_stack(0xd0, |e, frame| {
        let frame = frame.addr();
        let record = frame.wrapping_add(0x10);
        for (k, w) in (0u32..).zip([child, 0, body_word, body.addr()]) {
            e.mem.set_u32(record.wrapping_add(4 * k), w);
        }
        let blob = frame.wrapping_add(0x30);
        code_blob(e, this.addr(), blob);
        let machine = frame.wrapping_add(0x60);
        e.mem.set_u32(frame.wrapping_add(0xa0), 0);
        e.mem.set_u32(frame.wrapping_add(0xa4), 0);
        let container = if child == 0 {
            0
        } else {
            child.wrapping_add(0x10)
        };
        let [m, c, i, hits] = [machine, blob, input, collector].map(Ptr::new);
        typed_call!(
            FAMILY,
            0x00dd_2ed0,
            long_ray(e, m, container, c, i, record, hits)
        );
    });
    agents::profile_record(e, LABEL_END);
}
