//! The geometry of an obstacle cutter's vertices and edges: the free-slot test of an edge record, the
//! three-index setter, the range handed to the navmesh, and the tests of a triangle, an edge and a
//! vertex record against the cutter's vertices, edges and the navmesh's triangles.
//!
//! A vertex record starts with its navmesh vertex index (`u16`). The cutter holds the navmesh (`+0`),
//! a record whose array at `+0x20` lists triangles (`+8`), the vertex records (`+0x1c`) and the edges
//! (`+0x30`, two record pointers each). Floats are only moved here: the sums and scales are the
//! point helpers', the tests the callees'.

use super::layout::NavMesh;
use super::{navmesh, obstacle_build, point, pov, FAMILY};
use crate::culling::layout::NiPoint3;
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// One third (`0106c2dc`, and the rounded-up `0106c2e0`), one half, 128 and 180.
const ONE_THIRD_LOW: u32 = 0x0106_c2dc;
const ONE_THIRD: u32 = 0x0106_c2e0;
const ONE_HALF: u32 = 0x0101_6248;
const FLOAT_128: u32 = 0x0101_e704;
const FLOAT_180: u32 = 0x0106_b158;

/// Callees.
const RANGE_CALL: u32 = 0x0069_67f0;
const LIST_ELEMENT: u32 = 0x005e_eda0;
const SEGMENTS_CROSS: u32 = 0x006b_a010;
const TRIANGLE_TEST: u32 = 0x0069_7730;

/// A float constant as the exe pushes it (`FLD`, `FSTP`).
fn constant(e: &Engine, address: u32) -> f32 {
    f32::from_bits(x87_quiet_bits(e.global::<u32>(address)))
}

/// The navmesh point of the vertex record at `record`.
fn vertex_point(e: &mut Engine, this: Ptr, record: u32) -> Ptr<NiPoint3> {
    let mesh = Ptr::<NavMesh>::new(e.mem.u32(this.addr()));
    let index = e.mem.u16(record);
    typed_call!(FAMILY, 0x0068_f0a0, navmesh::vertex_point(e, mesh, index))
}

/// The vertex record's point copied to `to`.
fn copy_vertex_point(e: &mut Engine, this: Ptr, record: u32, to: u32) {
    let from = vertex_point(e, this, record);
    super::copy_point(e, from, Ptr::new(to));
}

/// The count of the array at `this + offset`.
fn count(e: &mut Engine, this: Ptr, offset: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, this.addr().wrapping_add(offset))
    )
}

/// The word of element `index` of the array at `this + offset`.
fn element(e: &mut Engine, this: Ptr, offset: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, this.addr().wrapping_add(offset), index)
    );
    e.mem.u32(slot)
}

/// `(a + b + c) * factor` into `result` through two temporaries (`00439e90` twice, `0045bb20`).
fn centroid(e: &mut Engine, points: [u32; 3], temporaries: [u32; 2], result: u32, factor: f32) {
    let [a, b, c] = points.map(Ptr::<NiPoint3>::new);
    let [first, second] = temporaries.map(Ptr::<NiPoint3>::new);
    let sum = typed_call!(FAMILY, 0x0043_9e90, point::add(e, a, first, b));
    let sum = typed_call!(FAMILY, 0x0043_9e90, point::add(e, sum, second, c));
    typed_call!(
        dispatch::FAMILY,
        0x0045_bb20,
        dispatch::math::times(e, sum, Ptr::new(result), factor)
    );
}

/// A 2-D point (`00452dc0`) at `to` from the x and y of `from`, each pushed through `FLD`/`FSTP`
/// (a signalling NaN quieted).
fn point2(e: &mut Engine, to: u32, from: Ptr<NiPoint3>) {
    let [y, x] = [NiPoint3::y, NiPoint3::x].map(|axis| x87_quiet(e.get(from, axis)));
    typed_call!(
        dispatch::FAMILY,
        0x0045_2dc0,
        dispatch::math::point2_new(e, Ptr::new(to), x, y)
    );
}

// Typed from 006be0c0
/// Whether an edge record has room (`thiscall(record)`): its first slot (`+8`) free (`0xffff`); with
/// it taken and the second (`+0xa`) free, unless the kind at `+0x10` is 1, 3 or 4.
pub fn edge_has_room(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    if e.mem.u16(at.wrapping_add(8)) == 0xffff {
        return true;
    }
    if e.mem.u16(at.wrapping_add(0xa)) != 0xffff {
        return false;
    }
    !matches!(e.mem.u32(at.wrapping_add(0x10)), 1 | 3 | 4)
}

// Typed from 006be630
/// Sets three 16-bit values at `+0`, `+2` and `+4` (`thiscall(this, first, second, third)`).
pub fn set_three(e: &mut Engine, this: Ptr, first: u16, second: u16, third: u16) {
    let at = this.addr();
    e.mem.set_u16(at, first);
    e.mem.set_u16(at.wrapping_add(2), second);
    e.mem.set_u16(at.wrapping_add(4), third);
}

// Typed from 006bebd0
/// Hands the record's range to the object at `+0` (`thiscall(this)`): when the record at `+8` has a
/// count (`+0x1c`), `006967f0` with the low half of its start (`+0x18`) and `start + count - 1`.
pub fn hand_range(e: &mut Engine, this: Ptr) {
    let record = e.mem.u32(this.addr().wrapping_add(8));
    let n = e.mem.u32(record.wrapping_add(0x1c));
    if n != 0 {
        let start = e.mem.u32(record.wrapping_add(0x18));
        let last = start.wrapping_add(n).wrapping_sub(1);
        let first = u32::from(e.mem.u16(record.wrapping_add(0x18)));
        let target = e.mem.u32(this.addr());
        e.call(RANGE_CALL, &args![target, first, last]);
    }
}

// Typed from 006bec40
/// Whether the triangle of three vertex records is empty (`thiscall(this, a, b, c)`): false when the
/// triangle test `006b9cf0` (128, 180) passes for any other vertex record's point; else whether
/// `006c3570` fails for the centroid (one third `0106c2dc`) against `this + 4` (128, 180).
pub fn triangle_is_clear(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> bool {
    e.with_stack(0x64, |e, frame| {
        let frame = frame.addr();
        let (first, second, third) = (frame + 0x4c, frame + 0x30, frame + 0x40);
        copy_vertex_point(e, this, a.addr(), first);
        copy_vertex_point(e, this, b.addr(), second);
        copy_vertex_point(e, this, c.addr(), third);
        let factor = constant(e, ONE_THIRD_LOW);
        centroid(
            e,
            [first, second, third],
            [frame + 0x10, frame + 0x04],
            frame + 0x58,
            factor,
        );
        let mut index = 0u32;
        while index < count(e, this, 0x1c) {
            let record = element(e, this, 0x1c, index);
            copy_vertex_point(e, this, record, frame + 0x20);
            if record != a.addr() && record != b.addr() && record != c.addr() {
                let (above, below) = (constant(e, FLOAT_128), constant(e, FLOAT_180));
                let hit = typed_call!(
                    FAMILY,
                    0x006b_9cf0,
                    pov::height_in(
                        e,
                        Ptr::new(first),
                        Ptr::new(second),
                        Ptr::new(third),
                        Ptr::new(frame + 0x20),
                        Ptr::new(frame + 0x3c),
                        above,
                        below
                    )
                );
                if hit {
                    return false;
                }
            }
            index = index.wrapping_add(1);
        }
        let (above, below) = (constant(e, FLOAT_128), constant(e, FLOAT_180));
        let slot = this.addr().wrapping_add(4);
        !typed_call!(
            FAMILY,
            0x006c_3570,
            obstacle_build::contains_point(e, frame + 0x58, slot, above, below)
        )
    })
}

// Typed from 006bede0
/// Whether the centroid of three vertex records' points (one third `0106c2e0`) lies on a listed
/// triangle (`thiscall(this, a, b, c)`, [`on_listed_triangle`]).
pub fn centroid_on_mesh(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr, c: Ptr) -> bool {
    e.with_stack(0x4c, |e, frame| {
        let frame = frame.addr();
        let (first, second, third) = (frame + 0x40, frame + 0x28, frame + 0x34);
        copy_vertex_point(e, this, a.addr(), first);
        copy_vertex_point(e, this, b.addr(), second);
        copy_vertex_point(e, this, c.addr(), third);
        let factor = constant(e, ONE_THIRD);
        centroid(
            e,
            [first, second, third],
            [frame + 0x10, frame + 0x04],
            frame + 0x1c,
            factor,
        );
        typed_call!(
            FAMILY,
            0x006b_f220,
            on_listed_triangle(e, this, Ptr::new(frame + 0x1c))
        )
    })
}

// Typed from 006beea0
/// Whether an edge may join two vertex records (`thiscall(this, a, b)`): false when both have the
/// byte at `+2` set, or either has it clear and `+6` set; when their `+2` bytes differ, the midpoint
/// (one half, `01016248`) must lie on a listed triangle ([`on_listed_triangle`]). Then from the
/// last edge down: one joining the two either way gives false, one touching either is skipped, and
/// any other whose 2-D segment crosses theirs (`006ba010`) gives false.
pub fn edge_is_clear(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) -> bool {
    let (a, b) = (a.addr(), b.addr());
    if e.mem.u8(a + 2) != 0 && e.mem.u8(b + 2) != 0 {
        return false;
    }
    if e.mem.u8(a + 2) == 0 && e.mem.u8(a + 6) != 0 {
        return false;
    }
    if e.mem.u8(b + 2) == 0 && e.mem.u8(b + 6) != 0 {
        return false;
    }
    e.with_stack(0x50, |e, frame| {
        let frame = frame.addr();
        let point_a = vertex_point(e, this, a);
        let point_b = vertex_point(e, this, b);
        point2(e, frame + 0x48, point_a);
        point2(e, frame + 0x3c, point_b);
        if e.mem.u8(a + 2) != e.mem.u8(b + 2) {
            let sum = typed_call!(
                FAMILY,
                0x0043_9e90,
                point::add(e, point_a, Ptr::new(frame + 0x04), point_b)
            );
            let half = constant(e, ONE_HALF);
            let midpoint = Ptr::new(frame + 0x2c);
            typed_call!(
                dispatch::FAMILY,
                0x0045_bb20,
                dispatch::math::times(e, sum, midpoint, half)
            );
            if !typed_call!(
                FAMILY,
                0x006b_f220,
                on_listed_triangle(e, this, midpoint.cast())
            ) {
                return false;
            }
        }
        let mut index = count(e, this, 0x30).wrapping_sub(1);
        while index != u32::MAX {
            let start = |e: &mut Engine| {
                let edge = element(e, this, 0x30, index);
                e.mem.u32(edge)
            };
            let end = |e: &mut Engine| {
                let edge = element(e, this, 0x30, index);
                e.mem.u32(edge.wrapping_add(4))
            };
            if start(e) == a && end(e) == b {
                return false;
            }
            if start(e) == b && end(e) == a {
                return false;
            }
            let touches = start(e) == a || end(e) == a || start(e) == b || end(e) == b;
            if !touches {
                let from = start(e);
                let from = vertex_point(e, this, from);
                let to = end(e);
                let to = vertex_point(e, this, to);
                point2(e, frame + 0x14, from);
                point2(e, frame + 0x1c, to);
                let crossed = e
                    .call(
                        SEGMENTS_CROSS,
                        &args![frame + 0x48, frame + 0x3c, frame + 0x14, frame + 0x1c],
                    )
                    .bool();
                if crossed {
                    return false;
                }
            }
            index = index.wrapping_sub(1);
        }
        true
    })
}

// Typed from 006bf170
/// The position of the first vertex record whose index is `vertex` (`thiscall(this, vertex)`), or
/// `0xffffffff`.
pub fn record_index(e: &mut Engine, this: Ptr, vertex: u16) -> u32 {
    let mut index = 0u32;
    while index < count(e, this, 0x1c) {
        let record = element(e, this, 0x1c, index);
        if e.mem.u16(record) == vertex {
            return index;
        }
        index = index.wrapping_add(1);
    }
    u32::MAX
}

// Typed from 006bf1d0
/// Whether a vertex record is settled (`thiscall(this, record)`): its byte at `+3` or `+4` set, else
/// whether its point lies on a listed triangle ([`on_listed_triangle`]).
pub fn record_is_settled(e: &mut Engine, this: Ptr, record: Ptr) -> bool {
    let record = record.addr();
    if e.mem.u8(record + 3) != 0 || e.mem.u8(record + 4) != 0 {
        return true;
    }
    let at = vertex_point(e, this, record);
    typed_call!(FAMILY, 0x006b_f220, on_listed_triangle(e, this, at.cast()))
}

// Typed from 006bf220
/// Whether `point` lies on one of the triangles listed at `[this + 8] + 0x20` (`thiscall(this,
/// point)`): the navmesh's test `00697730` (a local, 180, 180) on each until one passes.
pub fn on_listed_triangle(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let mut index = 0u32;
        loop {
            let list = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(0x20);
            if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) {
                return false;
            }
            let limit = constant(e, FLOAT_180);
            let list = e.mem.u32(this.addr().wrapping_add(8)).wrapping_add(0x20);
            let slot = e.call(LIST_ELEMENT, &args![list, index]).u32();
            let triangle = u32::from(e.mem.u16(slot));
            let mesh = e.mem.u32(this.addr());
            let hit = e
                .call(
                    TRIANGLE_TEST,
                    &args![mesh, triangle, point, local, limit, limit],
                )
                .bool();
            if hit {
                return true;
            }
            index = index.wrapping_add(1);
        }
    })
}
