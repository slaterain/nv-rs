//! The terrain's height field as the collision agents see it: `hkBSHeightFieldShape`'s height at a
//! grid point and its triangle split, and `hkpTriSampledHeightFieldCollection`'s height field, child
//! shape (the triangle of one grid cell, built four corners at a time: the street's busiest Havok
//! leaf), bounding box and welding info.
//!
//! Fields as the code reads them (Xbox PDB): the height field's grid width (+0x10), scale vector
//! (+0x20), samples (+0x60, 12 bytes each, the height at +8), rows (+0x64) and height bias (+0x68);
//! the collection's height field (+0x18), radius (+0x20), welding array (+0x24, its size +0x28) and
//! triangle extrusion (+0x30). The collection's container sub-object sits at +0x10.

use super::FAMILY;
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The height field's slots: the height at a grid point (+0x34) and the triangle split (+0x38); its
/// box (+0x1c) is [`super::bounds::field_box`].
const SLOT_HEIGHT: u32 = 0x34;
const SLOT_FLIP: u32 = 0x38;
/// The vtable of the triangle shape a child shape is built in (`010c749c`) and the float its
/// corners take as their fourth lane (`01011d78`, 0.0).
const TRIANGLE_VTABLE: u32 = 0x010c_749c;
const VERTEX_LANE_FOUR: u32 = 0x0101_1d78;

type Vec4 = [f32; 4];

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

// Typed from 00cafec0
/// `hkBSHeightFieldShape::getHeightAtImpl` (Xbox PDB; `thiscall(this, x, z)`, a float in ST0): the
/// sample of grid point `(rows - z) * width + x` (32-bit wrapping) plus the height bias, as a float.
pub fn height_at(e: &mut Engine, this: Ptr, x: i32, z: i32) -> f32 {
    let at = this.addr();
    let rows = e.mem.i32(at.wrapping_add(0x64));
    let width = e.mem.i32(at.wrapping_add(0x10));
    let index = rows.wrapping_sub(z).wrapping_mul(width).wrapping_add(x) as u32;
    let heights = e.mem.u32(at.wrapping_add(0x60));
    let sample = e
        .mem
        .f32(heights.wrapping_add(index.wrapping_mul(12)).wrapping_add(8));
    let bias = e.mem.f32(at.wrapping_add(0x68));
    f32::from_bits(x87_quiet_bits((sample + bias).to_bits()))
}

// Typed from 00cb0020
/// The height field's triangle split (no engine-map name; `thiscall(this, &flip)`, `this` not read):
/// the split is never flipped, so the byte at `flip` is cleared; answers `flip`. It is the exe's
/// shared "clear a byte" body: the linker folded 27 vtable words onto it (the height field's +0x38 at
/// `010c8574` among them), so every one of those slots runs this.
pub fn triangle_flip(e: &mut Engine, _this: Ptr, flip: Ptr) -> Ptr {
    e.mem.set_u8(flip.addr(), 0);
    flip
}

// Typed from 00d26450
/// `hkpTriSampledHeightFieldCollection::getHeightFieldShape` (Xbox PDB): the collection's height
/// field (+0x18).
pub fn height_field_of(e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(this.addr().wrapping_add(0x18)))
}

/// The collection's height field ([`height_field_of`]).
pub(super) fn height_field(e: &mut Engine, collection: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00d2_6450,
        height_field_of(e, Ptr::new(collection))
    )
    .addr()
}

// Typed from 00d26460
/// The collection's bounding box (`getAabbImpl`, slot 0x1c of `010ce390`; `thiscall(this,
/// &transform, tolerance, &aabb)`): the height field's box (its slot +0x1c, into a 32-byte local)
/// with the radius plus `tolerance`, widened by the triangle extrusion: `MINPS(min, extrusion + min)`
/// and `MAXPS(max, extrusion + max)`.
pub fn collection_aabb(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, aabb: Ptr) {
    let at = this.addr();
    let field = height_field(e, at);
    let margin = f32::from_bits(x87_quiet_bits(
        (e.mem.f32(at.wrapping_add(0x20)) + tolerance).to_bits(),
    ));
    let (min, max) = e.with_stack(0x20, |e, local| {
        super::bounds::field_box(e, field, transform.addr(), margin, local.addr());
        (
            load(e, local.addr()),
            load(e, local.addr().wrapping_add(0x10)),
        )
    });
    let extrusion = load(e, at.wrapping_add(0x30));
    let lowest: Vec4 = core::array::from_fn(|i| {
        let other = extrusion[i] + min[i];
        if min[i] < other {
            min[i]
        } else {
            other
        }
    });
    let highest: Vec4 = core::array::from_fn(|i| {
        let other = extrusion[i] + max[i];
        if max[i] > other {
            max[i]
        } else {
            other
        }
    });
    store(e, aabb.addr(), lowest);
    store(e, aabb.addr().wrapping_add(0x10), highest);
}

/// The welding array's entry of the cell `(x, z)` and the triangle `second` (0 or 1).
fn welding_entry(e: &mut Engine, collection: u32, x: u32, z: u32, second: u32) -> u32 {
    let field = height_field(e, collection);
    let width = e.mem.u32(field.wrapping_add(0x10)).wrapping_sub(1);
    let cell = width.wrapping_mul(z).wrapping_add(x);
    let index = cell.wrapping_add(cell) | second;
    let array = e.mem.u32(collection.wrapping_add(0x24));
    array.wrapping_add(index.wrapping_mul(2))
}

// Typed from 00d264d0
/// The collection's `setWeldingInfo` (slot 0x30 of `010ce390`; `thiscall(this, key, info)`): the
/// low 16 bits of `info` into the welding array's entry of the key's cell (`key >> 16`, `key >> 1 &
/// 0x7fff`) and triangle (`key & 1`).
pub fn set_welding_info(e: &mut Engine, this: Ptr, key: u32, info: u16) {
    let entry = welding_entry(e, this.addr(), (key >> 1) & 0x7fff, key >> 16, key & 1);
    e.mem.set_u16(entry, info);
}

/// The height field's height at `(x, z)`: [`height_at`] directly when its slot holds it.
pub(super) fn height(e: &mut Engine, field: u32, x: i32, z: u32) -> f32 {
    if slot_target(e, field, SLOT_HEIGHT) == 0x00ca_fec0 {
        typed_call!(
            FAMILY,
            0x00ca_fec0,
            height_at(e, Ptr::new(field), x, z as i32)
        )
    } else {
        e.vcall(field, SLOT_HEIGHT, &args![x, z]).f32()
    }
}

/// Whether the height field's cells are split the other way: 0 in place when its slot holds
/// [`triangle_flip`] (which only clears the byte), else the slot's answer in a byte local (one the
/// exe does not clear first; the local starts at zero).
fn flipped(e: &mut Engine, field: u32) -> u32 {
    if slot_target(e, field, SLOT_FLIP) == 0x00cb_0020 {
        return 0;
    }
    e.with_stack(1, |e, local| {
        e.vcall(field, SLOT_FLIP, &args![local]);
        u32::from(e.mem.u8(local.addr()) != 0)
    })
}

// Typed from 00d26510
/// The collection's container's `getChildShape` (slot 0x14 of `010ce370`; `thiscall(container,
/// key, buffer)`, the container the collection + 0x10): builds the triangle of the key's cell in
/// `buffer` and answers it. The header (when `buffer` is set): reference count 1, the radius (an
/// x87 copy), vtable `010c749c`, three vertices, welding 0 and type 6 for now, no extrusion. The
/// four corners `(x + (i >> 1), height, z + (i & 1), 0)` times the height field's scale; the split
/// picks three of them (`f` the split, `b` the key's low bit): corners `3 * (b & !f)`, `(f + 1) * b
/// + 1` and `f - b + 2`. Then the welding info (the array's entry, type 0, when the array is not
/// empty), whether the extrusion's squared length (`z + (y + x)`) is above 0, and the extrusion.
pub fn child_shape(e: &mut Engine, this: Ptr, key: u32, buffer: Ptr) -> Ptr {
    let collection = this.addr().wrapping_sub(0x10);
    let field = height_field(e, collection);
    let (x0, z0) = ((key >> 1) & 0x7fff, key >> 16);
    let target = buffer.addr();
    if target != 0 {
        let radius = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x10)));
        e.mem.set_u16(target.wrapping_add(6), 1);
        e.mem.set_u32(target.wrapping_add(0x10), radius);
        e.mem.set_u32(target.wrapping_add(8), 0);
        e.mem.set_u32(target.wrapping_add(0xc), 3);
        e.mem.set_u32(target, TRIANGLE_VTABLE);
        e.mem.set_u16(target.wrapping_add(0x14), 0);
        e.mem.set_u8(target.wrapping_add(0x16), 6);
        e.mem.write(target.wrapping_add(0x50), &[0; 16]);
        e.mem.set_u8(target.wrapping_add(0x17), 0);
    }
    let lane_four = e.mem.f32(VERTEX_LANE_FOUR);
    // `getHeightAtImpl` writes no memory: a slot that holds it still holds it at the next corner.
    let known_height = slot_target(e, field, SLOT_HEIGHT) == 0x00ca_fec0;
    let mut corners = [[0f32; 4]; 4];
    for (i, corner) in (0u32..).zip(corners.iter_mut()) {
        let z = (i & 1).wrapping_add(z0);
        let x = ((i >> 1) as i32).wrapping_add(x0 as i32);
        let height = if known_height {
            typed_call!(
                FAMILY,
                0x00ca_fec0,
                height_at(e, Ptr::new(field), x, z as i32)
            )
        } else {
            height(e, field, x, z)
        };
        let scale = load(e, field.wrapping_add(0x20));
        let unscaled = [x as f32, height, z as i32 as f32, lane_four];
        *corner = core::array::from_fn(|lane| scale[lane] * unscaled[lane]);
    }
    let flip = flipped(e, field);
    let second = key & 1;
    let picks = [
        3 * (!flip & second),
        (flip + 1) * second + 1,
        (flip + 2).wrapping_sub(second),
    ];
    for (offset, pick) in [0x20u32, 0x30, 0x40].into_iter().zip(picks) {
        store(e, target.wrapping_add(offset), corners[pick as usize]);
    }
    let (welding, kind) = if e.mem.u32(collection.wrapping_add(0x28)) != 0 {
        let entry = welding_entry(e, collection, x0, z0, second);
        (e.mem.u16(entry), 0)
    } else {
        (0, 6)
    };
    e.mem.set_u16(target.wrapping_add(0x14), welding);
    e.mem.set_u8(target.wrapping_add(0x16), kind);
    let extrusion = load(e, collection.wrapping_add(0x30));
    let squares: Vec4 = core::array::from_fn(|lane| extrusion[lane] * extrusion[lane]);
    let length = squares[2] + (squares[1] + squares[0]);
    e.mem
        .set_u8(target.wrapping_add(0x17), u8::from(0.0 < length));
    store(e, target.wrapping_add(0x50), extrusion);
    buffer
}
