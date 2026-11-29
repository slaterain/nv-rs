//! A particle object met by the visibility walk: `NiParticles::OnVisible` sorts its particles by
//! depth along the camera's direction before the geometry's own `OnVisible` appends it, so the
//! renderer draws them far to near. The sort (`NiParticlesData::SortParticles`) fills the render
//! order with 0, 1, 2, ..., computes each active particle's depth and quicksorts the order by it.
//!
//! **Floats.** The walk runs on main and, rarely, on a game thread (the family's [`Threads::Both`]
//! row; a parallel walk hands these objects to main, `par`), so the depth's three products and two
//! sums are written once over [`Real`]: plain `f32` at main's float precision, `f64` rounded where
//! the exe stores the depth elsewhere. The sort only compares stored floats, NaN-aware as the
//! exe's flag tests (a NaN is neither `<=` nor `>=` the pivot).
//!
//! [`Threads::Both`]: engine_core::typed::Threads::Both

use super::layout::{NiCullingProcess, NiGeometry};
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The object at +0x9c the sort depends on (its flags word at +0x18: bit 0 and any of bits 5-8)
/// and the particle data at +0xb8.
const SORT_PROPERTY: u32 = 0x9c;
const PROPERTY_FLAGS: u32 = 0x18;
const DATA: u32 = 0xb8;
/// The culling process's camera (+0xc) and the camera's direction: the floats at +0x68, +0x74 and
/// +0x80 (its world rotation's first column).
const PROCESS_CAMERA: u32 = 0xc;
const DIRECTION: [u32; 3] = [0x68, 0x74, 0x80];
/// `NiParticlesData`: the vertex count (`u16`, +0x08), the positions (+0x20, three floats each),
/// the render order (`u16` each, +0x44), the depths (+0x48) and the active count (`u16`, +0x50).
const VERTEX_COUNT: u32 = 0x08;
const VERTICES: u32 = 0x20;
const RENDER_ORDER: u32 = 0x44;
const DEPTHS: u32 = 0x48;
const ACTIVE: u32 = 0x50;
/// The memory manager and its `Allocate` (`00aa3e40`, overridable: by address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;

// Typed from 00a9b2a0
/// `NiParticles::OnVisible` (Xbox PDB, `thiscall(this, process)`): with the object at +0x9c set and
/// its flags word's bit 0 and any of bits 5 to 8 set, the particles sorted along the process's
/// camera (`SortParticles`); then `NiGeometry::OnVisible` with the process.
pub fn on_visible(e: &mut Engine, this: Ptr<NiGeometry>, process: Ptr<NiCullingProcess>) {
    let base = this.addr();
    let property = e.mem.u32(base.wrapping_add(SORT_PROPERTY));
    if property != 0 {
        let flags = e.mem.u16(property.wrapping_add(PROPERTY_FLAGS));
        if flags & 1 != 0 && flags & 0x1e0 != 0 {
            let data = e.mem.u32(base.wrapping_add(DATA));
            let camera = e.mem.u32(process.addr().wrapping_add(PROCESS_CAMERA));
            typed_call!(
                FAMILY,
                0x00a9_6910,
                sort(e, Ptr::new(data), Ptr::new(camera))
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00a7_fd90,
        super::visible::geometry_on_visible(e, this, process)
    );
}

/// `count` elements of `size` bytes from the memory manager (`count` is a 16-bit count and `size`
/// at most 4: the product never overflows).
fn allocate(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.wrapping_mul(size);
    e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32()
}

/// One particle's depth: `y * dy + x * dx`, then `+ z * dz`, at the thread's precision, stored.
#[inline(always)]
fn depth<R: Real>(e: &Engine, vertex: u32, direction: [u32; 3]) -> u32 {
    let at = |k: u32| R::load(e.mem.u32(vertex.wrapping_add(4 * k)));
    let [dx, dy, dz] = direction.map(R::load);
    let sum = at(1) * dy + at(0) * dx;
    (sum + at(2) * dz).store()
}

// Typed from 00a96910
/// `NiParticlesData::SortParticles` (Xbox PDB, `thiscall(this, camera)`): the render order and depth
/// arrays made (one entry per vertex) when there is no order yet; the order set to 0, 1, 2, ...
/// for the active particles; with more than one, each one's depth along the camera's direction and
/// the order quicksorted by it far to near (`00a966c0`).
pub fn sort(e: &mut Engine, this: Ptr, camera: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(RENDER_ORDER)) == 0 {
        let count = u32::from(e.mem.u16(base.wrapping_add(VERTEX_COUNT)));
        let order = allocate(e, count, 2);
        e.mem.set_u32(base.wrapping_add(RENDER_ORDER), order);
        let count = u32::from(e.mem.u16(base.wrapping_add(VERTEX_COUNT)));
        let depths = allocate(e, count, 4);
        e.mem.set_u32(base.wrapping_add(DEPTHS), depths);
    }
    let order = e.mem.u32(base.wrapping_add(RENDER_ORDER));
    let active = e.mem.u16(base.wrapping_add(ACTIVE));
    for i in 0..active {
        e.mem.set_u16(order.wrapping_add(u32::from(i) * 2), i);
    }
    if active <= 1 {
        return;
    }
    let camera = camera.addr();
    let direction = DIRECTION.map(|at| e.mem.u32(camera.wrapping_add(at)));
    let vertices = e.mem.u32(base.wrapping_add(VERTICES));
    let depths = e.mem.u32(base.wrapping_add(DEPTHS));
    let float = float_precision();
    for i in 0..u32::from(active) {
        let vertex = vertices.wrapping_add(i * 12);
        let value = if float {
            depth::<f32>(e, vertex, direction)
        } else {
            depth::<f64>(e, vertex, direction)
        };
        e.mem.set_u32(depths.wrapping_add(i * 4), value);
    }
    let last = i32::from(active) - 1;
    typed_call!(FAMILY, 0x00a9_66c0, quick_sort(e, this, 0, last));
}

// Typed from 00a966c0
/// The quicksort `SortParticles` runs (`thiscall(this, left, right)`, signed and inclusive, unnamed
/// in the engine map): the render order's 16-bit particle indices from `left` to `right` ordered by
/// depth far to near. The pivot is the first entry's depth; from the right, entries stay while their
/// depth is `<=` the pivot, from the left while `>=` (both false for a NaN); the left part recurses,
/// the right part loops.
pub fn quick_sort(e: &mut Engine, this: Ptr, left: i32, right: i32) {
    let base = this.addr();
    let order = e.mem.u32(base.wrapping_add(RENDER_ORDER));
    let depths = e.mem.u32(base.wrapping_add(DEPTHS));
    #[allow(clippy::cast_sign_loss)] // the exe's index arithmetic on the signed position
    let slot = |i: i32| order.wrapping_add((i as u32).wrapping_mul(2));
    let depth = |e: &Engine, i: i32| {
        let particle = u32::from(e.mem.u16(slot(i)));
        e.mem.f32(depths.wrapping_add(particle * 4))
    };
    let mut left = left;
    loop {
        let pivot_index = e.mem.u16(slot(left));
        let pivot = e.mem.f32(depths.wrapping_add(u32::from(pivot_index) * 4));
        let (mut i, mut j) = (left, right);
        if left < right {
            loop {
                while depth(e, j) <= pivot && i < j {
                    j -= 1;
                }
                if i != j {
                    let moved = e.mem.u16(slot(j));
                    e.mem.set_u16(slot(i), moved);
                    i += 1;
                }
                while depth(e, i) >= pivot && i < j {
                    i += 1;
                }
                if i == j {
                    break;
                }
                let moved = e.mem.u16(slot(i));
                e.mem.set_u16(slot(j), moved);
                j -= 1;
                if i >= j {
                    break;
                }
            }
        }
        e.mem.set_u16(slot(i), pivot_index);
        if left < i {
            typed_call!(FAMILY, 0x00a9_66c0, quick_sort(e, this, left, i - 1));
        }
        if right <= i {
            return;
        }
        left = i + 1;
    }
}
