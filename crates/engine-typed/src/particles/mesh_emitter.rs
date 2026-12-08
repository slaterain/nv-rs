//! The mesh emitter's placement of a new particle (`NiPSysMeshEmitter`): one of its geometries is
//! picked at random and the particle starts on a random face, edge or vertex of it (the face
//! emission is the hottest translated code the crowded street ran in the scene graph's update), its
//! velocity along the surface's normal when the emitter says so; then position and velocity are
//! taken from the geometry's space into the particle system's. A skinned geometry's partition is
//! refreshed first; the skinned emissions themselves stay translated (by address).
//!
//! **Floats.** Over [`Real`] at the thread's precision (ADR-0014). The exe stores most steps as
//! floats; the edge emission and the step into the system's space hand their callees words at the exe's
//! frame offsets; the face emission hands its own 12-byte locals (the corners, the normal it
//! normalizes).

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::data::{low16, quiet};
use super::emitters::{rand, random_unit};
use super::main24::Main24;
use super::FAMILY;
use crate::native::{float_precision, Real};
use crate::{dispatch, draw, scene, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::fistp_chop64;
use engine_core::{args, typed_call, Engine};

/// `NiPSysMeshEmitter` (Xbox PDB) fields: the target system (+0x10), the speed and its variation
/// (+0x18, +0x1c), the geometries (`NiTArray` of `NiPointer<NiGeometry>`: items +0x58, effective
/// size +0x60), the skinned emitter data (items +0x68, effective size +0x70), the initial velocity
/// type (+0x74), the emission type (+0x78) and the emit axis (+0x7c).
const TARGET: u32 = 0x10;
const SPEED: u32 = 0x18;
const SPEED_VAR: u32 = 0x1c;
const GEOMETRIES: u32 = 0x58;
const GEOMETRY_COUNT: u32 = 0x60;
const SKINNED: u32 = 0x68;
const SKINNED_COUNT: u32 = 0x70;
const VELOCITY_TYPE: u32 = 0x74;
const EMISSION_TYPE: u32 = 0x78;
const EMIT_AXIS: u32 = 0x7c;
/// A geometry's world transform (+0x68, 13 words), model data (+0xb8) and skin instance (+0xbc); its
/// "triangle based" slot (+0x1c) and `GetRTTI` (+0x08). A geometry data's vertex count (+0x08),
/// vertices (+0x20) and normals (+0x24); its triangle count (slot +0xa8) and a triangle's corners
/// (slot +0xac).
const WORLD_TRANSFORM: u32 = 0x68;
const MODEL_DATA: u32 = 0xb8;
const SKIN_INSTANCE: u32 = 0xbc;
const SLOT_TRIANGLE_BASED: u32 = 0x1c;
const SLOT_GET_RTTI: u32 = 0x08;
const VERTEX_COUNT: u32 = 0x08;
const VERTICES: u32 = 0x20;
const NORMALS: u32 = 0x24;
const SLOT_TRIANGLE_COUNT: u32 = 0xa8;
const SLOT_TRIANGLE: u32 = 0xac;
/// The `NiRTTI` record a geometry that is not triangle based must derive from for the edge and face
/// emissions (`011f4a48`).
const LINES_RTTI: u32 = 0x011f_4a48;
/// The skinned emissions (`thiscall`, `(skinned data, geometry, position, velocity)`): by face
/// (`00c1e080`), by edge (`00c1e4e0`), by vertex (`00c1dec0`).
const EMIT_SKINNED_FACE: u32 = 0x00c1_e080;
const EMIT_SKINNED_EDGE: u32 = 0x00c1_e4e0;
const EMIT_SKINNED_VERTEX: u32 = 0x00c1_dec0;
/// `NiTransform * NiPoint3` (`00524c40`, `thiscall` on the transform: result, point) and the table
/// normalization of a point (`00525340`, `cdecl`... `thiscall` on the point).
const TRANSFORM_POINT: u32 = 0x0052_4c40;
const NORMALIZE_FAST: u32 = 0x0052_5340;
/// The doubles 0.5 (`01011588`), 1.0 (`01012070`), 1.5 (`01016ff0`), 1/3 (`01099ee0`) and 32767.0
/// (`01029790`).
const HALF: u32 = 0x0101_1588;
const ONE: u32 = 0x0101_2070;
const ONE_AND_HALF: u32 = 0x0101_6ff0;
const ONE_THIRD: u32 = 0x0109_9ee0;
const RAND_MAX: u32 = 0x0102_9790;
/// The skinned data's partition (+8), the skin instance's partition (+0x0c) and skin data (+8), the
/// skin data's bone count (+0x44); `NiNew` (`00aa13e0`), `NiSkinPartition`'s constructor
/// (`00a81f90`) and `MakePartitions` (`00a84980`), and the `NiPointer` assignment (`0066b0d0`).
const PARTITION: u32 = 0x08;
const SKIN_PARTITION: u32 = 0x0c;
const SKIN_DATA: u32 = 0x08;
const SKIN_BONES: u32 = 0x44;
const PARTITION_CONSTRUCT: u32 = 0x00a8_1f90;
const PARTITION_MAKE: u32 = 0x00a8_4980;

/// The word at `at`.
#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// `FLD dword` of the float at `at`.
#[inline(always)]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

/// A double global at precision `R` (each one this module reads but 1/3 is exact as a float).
fn double<R: Real>(e: &Engine, at: u32) -> R {
    R::narrow(e.global::<f64>(at))
}

/// `count` words from `from` to `to`.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for k in 0..count {
        let value = word(e, from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), value);
    }
}

/// `FISTP qword` of a register value under the truncating control word: the integer's low word.
fn chop_low<R: Real>(value: R) -> u32 {
    let [b0, b1, b2, b3, ..] = fistp_chop64(value.wide()).to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

// Typed from 00c1f5f0
/// `NiPSysMeshEmitter::ComputeInitialPositionAndVelocity` (`thiscall`, `RET 8`: the position, the
/// velocity). With geometries, one is picked at `rand()/32767 * count` (chopped; the count itself
/// becomes the last); when it is below the effective size and set, its skin instance and the skinned
/// data at the same index (none past that array's size) are taken, the data refreshed when both are
/// there and it has no partition ([`skinned_refresh`]), and the particle is emitted by the emission
/// type: 1 and 3 by face, 2 and 4 by edge, the rest by vertex (the skinned ones by address).
pub fn position_velocity(e: &mut Engine, this: Ptr, position: Ptr, velocity: Ptr) {
    let index = if float_precision() {
        pick_geometry::<Main24>(e, this)
    } else {
        pick_geometry::<f64>(e, this)
    };
    let Some(index) = index else {
        return;
    };
    let at = this.addr();
    let geometry = word(
        e,
        word(e, at.wrapping_add(GEOMETRIES)).wrapping_add(index * 4),
    );
    if geometry == 0 {
        return;
    }
    let skin = word(e, geometry.wrapping_add(SKIN_INSTANCE));
    let skinned = if index < u32::from(e.mem.u16(at.wrapping_add(SKINNED_COUNT))) {
        word(e, word(e, at.wrapping_add(SKINNED)).wrapping_add(index * 4))
    } else {
        0
    };
    if skin != 0 && skinned != 0 && word(e, skinned.wrapping_add(PARTITION)) == 0 {
        typed_call!(
            FAMILY,
            0x00c1_d170,
            skinned_refresh(e, Ptr::new(skinned), Ptr::new(geometry))
        );
    }
    let g = Ptr::new(geometry);
    match word(e, at.wrapping_add(EMISSION_TYPE)) {
        1 | 3 if skin != 0 => {
            e.call(
                EMIT_SKINNED_FACE,
                &args![this, skinned, geometry, position, velocity],
            );
        }
        1 | 3 => {
            typed_call!(
                FAMILY,
                0x00c1_eb20,
                face_emit(e, this, g, position, velocity)
            );
        }
        2 | 4 if skin != 0 => {
            e.call(
                EMIT_SKINNED_EDGE,
                &args![this, skinned, geometry, position, velocity],
            );
        }
        2 | 4 => {
            typed_call!(
                FAMILY,
                0x00c1_dae0,
                edge_emit(e, this, g, position, velocity)
            );
        }
        _ if skin != 0 => {
            e.call(
                EMIT_SKINNED_VERTEX,
                &args![this, skinned, geometry, position, velocity],
            );
        }
        _ => {
            typed_call!(
                FAMILY,
                0x00c1_d9e0,
                vertex_emit(e, this, g, position, velocity)
            );
        }
    }
}

/// The geometry index [`position_velocity`] picks, or `None` when there is none to pick.
fn pick_geometry<R: Real>(e: &mut Engine, this: Ptr) -> Option<u32> {
    let at = this.addr();
    let count = u32::from(e.mem.u16(at.wrapping_add(GEOMETRY_COUNT)));
    if count == 0 {
        return None;
    }
    let fraction = random_unit::<R>(e);
    // `FILD dword` of the zero-extended count: exact; `FMULP; FISTP qword` chopped.
    let mut index = chop_low(R::load(fraction) * R::narrow(f64::from(count)));
    if index == count {
        index = count - 1;
    }
    (index < u32::from(e.mem.u16(at.wrapping_add(GEOMETRY_COUNT)))).then_some(index)
}

/// A geometry data's triangle count (slot +0xa8): the typed one when the slot holds it.
fn triangle_count(e: &mut Engine, data: u32) -> u32 {
    let count = match slot_target(e, data, SLOT_TRIANGLE_COUNT) {
        0x00a7_5f20 => typed_call!(
            draw::FAMILY,
            0x00a7_5f20,
            draw::shapes::active_triangle_count(e, data)
        ),
        0x00a9_23b0 => typed_call!(
            draw::FAMILY,
            0x00a9_23b0,
            draw::shapes::strips_dynamic_active_triangle_count(e, data)
        ),
        _ => low16(e.vcall(data, SLOT_TRIANGLE_COUNT, &args![]).u32()),
    };
    u32::from(count)
}

/// A triangle's corners (slot +0xac: the triangle and the three corners' addresses): the strips
/// data's directly when the slot holds it.
fn triangle(e: &mut Engine, data: u32, index: u32, corners: [u32; 3]) {
    let [a, b, c] = corners;
    if slot_target(e, data, SLOT_TRIANGLE) == 0x00a7_5e40 {
        typed_call!(
            FAMILY,
            0x00a7_5e40,
            super::data::strips_triangle_indices(
                e,
                Ptr::new(data),
                index,
                Ptr::new(a),
                Ptr::new(b),
                Ptr::new(c)
            )
        );
    } else {
        e.vcall(data, SLOT_TRIANGLE, &args![index, a, b, c]);
    }
}

/// A random triangle of `count` (`rand() % count`, unsigned) whose corners differ, fetched into the
/// three slots: at most 6 tries, each moving to the next triangle (wrapping). A zero count is the
/// exe's division fault.
fn random_triangle(e: &mut Engine, geometry: u32, count: u32, slots: [u32; 3]) {
    let random = u32::from_ne_bytes(rand(e).to_ne_bytes());
    let mut index = random % count;
    for _ in 0..6 {
        let data = word(e, geometry.wrapping_add(MODEL_DATA));
        triangle(e, data, index, slots);
        let [a, b, c] = slots.map(|s| e.mem.u16(s));
        if a != b && a != c && b != c {
            return;
        }
        index += 1;
        if index >= count {
            index = 0;
        }
    }
}

/// Whether `geometry`'s class chain (its `GetRTTI`, then each record's base at +4) reaches the record
/// the edge and face emissions accept for a geometry that is not triangle based.
fn is_lines(e: &mut Engine, geometry: u32) -> bool {
    let mut rtti = e.vcall(geometry, SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == LINES_RTTI {
            return true;
        }
        rtti = word(e, rtti.wrapping_add(4));
    }
    false
}

/// The velocity's length the emissions use: the squared length (`vy*vy + vx*vx`, then `+ vz*vz`, in
/// registers) stored as a float in `slot`, its root (`_CIsqrt`, `FSQRT`'s) stored there again and
/// copied through the x87.
fn velocity_length<R: Real>(e: &mut Engine, velocity: u32, slot: u32) -> R {
    let (vy, vx, vz) = (
        ld::<R>(e, velocity.wrapping_add(4)),
        ld::<R>(e, velocity),
        ld::<R>(e, velocity.wrapping_add(8)),
    );
    let squared = (vy * vy + vx * vx + vz * vz).store();
    e.mem.set_u32(slot, squared);
    // `_CIsqrt`'s root is `FSQRT`'s at the thread's precision: taken in place, as the family's
    // modifiers do.
    let root = R::load(squared).sqrt();
    e.mem.set_u32(slot, root.store());
    let copied = quiet(word(e, slot));
    e.mem.set_u32(slot, copied);
    R::load(copied)
}

/// The length of the three words at `velocity` as the face and vertex emissions compute it (no
/// frame word): the squared length stored as a float, its root stored, copied and loaded.
fn length_of<R: Real>(e: &mut Engine, velocity: u32) -> R {
    let (vy, vx, vz) = (
        ld::<R>(e, velocity.wrapping_add(4)),
        ld::<R>(e, velocity),
        ld::<R>(e, velocity.wrapping_add(8)),
    );
    let squared = (vy * vy + vx * vx + vz * vz).store();
    let root = R::load(squared).sqrt();
    R::load(quiet(root.store()))
}

// Typed from 00c1eb20
/// The emission from a random face (`thiscall`, `RET 0xc`: geometry, position, velocity; a `bool`).
/// Without a geometry: false. A geometry that is not triangle based is emitted by edge when its class
/// chain holds the lines record, else false. Otherwise a random triangle whose corners differ; no
/// vertices: false. The position is the corners' centroid; with initial velocity type 0 and normals
/// the velocity is the normalized (`00525340`) normal centroid times the velocity's length; with
/// emission type 3 the position is a random point of the face instead. Then the particle goes into
/// the system's space ([`into_system`]) and the answer is true.
pub fn face_emit(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) -> bool {
    if float_precision() {
        face_emit_in::<Main24>(e, this, geometry, position, velocity)
    } else {
        face_emit_in::<f64>(e, this, geometry, position, velocity)
    }
}

fn face_emit_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let g = geometry.addr();
    if g == 0 {
        return false;
    }
    if e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() == 0 {
        if is_lines(e, g) {
            return typed_call!(
                FAMILY,
                0x00c1_dae0,
                edge_emit(e, this, geometry, position, velocity)
            );
        }
        return false;
    }
    let data = word(e, g.wrapping_add(MODEL_DATA));
    let count = triangle_count(e, data);
    // The three corner slots are words of the exe's frame; the call writes their low halves.
    let (a, b, c) = e.with_stack(0xc, |e, corners| {
        let slots = [0, 4, 8].map(|k| corners.addr() + k);
        random_triangle(e, g, count, slots);
        let [a, b, c] = slots.map(|s| u32::from(e.mem.u16(s)));
        (a, b, c)
    });
    let data = word(e, g.wrapping_add(MODEL_DATA));
    let vertices = word(e, data.wrapping_add(VERTICES));
    let normals = word(e, data.wrapping_add(NORMALS));
    if vertices == 0 {
        return false;
    }
    let (oa, ob, oc) = (a * 12, b * 12, c * 12);
    let corner = |e: &Engine, base: u32, offset: u32| -> [u32; 3] {
        let at = base.wrapping_add(offset);
        [
            word(e, at),
            word(e, at.wrapping_add(4)),
            word(e, at.wrapping_add(8)),
        ]
    };
    let [ax, ay, az] = corner(e, vertices, oa);
    let [bx, by, bz] = corner(e, vertices, ob);
    let [cx, cy, cz] = corner(e, vertices, oc);
    let l = R::load;
    let sum = [
        (l(bx) + l(ax)).store(),
        (l(ay) + l(by)).store(),
        (l(az) + l(bz)).store(),
    ];
    let total = [
        (l(sum[0]) + l(cx)).store(),
        (l(cy) + l(sum[1])).store(),
        (l(cz) + l(sum[2])).store(),
    ];
    let third = e.global::<f64>(ONE_THIRD);
    let p = position.addr();
    for (k, t) in (0u32..).zip(total) {
        e.mem
            .set_u32(p.wrapping_add(4 * k), mul_third(l(t), third).store());
    }
    let this_at = this.addr();
    if word(e, this_at.wrapping_add(VELOCITY_TYPE)) == 0 && normals != 0 {
        let [nax, nay, naz] = corner(e, normals, oa);
        let [nbx, nby, nbz] = corner(e, normals, ob);
        let [ncx, ncy, ncz] = corner(e, normals, oc);
        let u = [
            (l(nbx) + l(nax)).store(),
            (l(nay) + l(nby)).store(),
            (l(naz) + l(nbz)).store(),
        ];
        let w = [
            (l(u[0]) + l(ncx)).store(),
            (l(ncy) + l(u[1])).store(),
            (l(ncz) + l(u[2])).store(),
        ];
        let normal = w.map(|v| mul_third(l(v), third).store());
        let n = e.with_stack(0xc, |e, n| {
            for (k, value) in (0u32..).zip(normal) {
                e.mem.set_u32(n.addr() + 4 * k, value);
            }
            e.call(NORMALIZE_FAST, &args![n]);
            corner(e, n.addr(), 0)
        });
        let v = velocity.addr();
        let length = length_of::<R>(e, v);
        for (k, value) in (0u32..).zip(n) {
            e.mem
                .set_u32(v.wrapping_add(4 * k), (l(value) * length).store());
        }
    }
    if word(e, this_at.wrapping_add(EMISSION_TYPE)) != 3 {
        into_system_call(e, this, geometry, position, velocity);
        return true;
    }
    let edge1 = [
        (l(bx) - l(ax)).store(),
        (l(by) - l(ay)).store(),
        (l(bz) - l(az)).store(),
    ];
    let edge2 = [
        (l(cx) - l(ax)).store(),
        (l(cy) - l(ay)).store(),
        (l(cz) - l(az)).store(),
    ];
    let first = random_unit::<R>(e);
    let scale = typed_call!(
        FAMILY,
        0x00c1_ced0,
        fast_sqrt(e, f32::from_bits(quiet(first)))
    )
    .to_bits();
    let along = l(random_unit::<R>(e));
    let s = l(scale);
    for (k, i) in (0u32..).zip(0..3usize) {
        let q = (l(edge2[i]) * along).store();
        let d = (l(q) - l(edge1[i])).store();
        let m = (l(d) * s).store();
        let o = (l(m) + l([ax, ay, az][i])).store();
        e.mem
            .set_u32(p.wrapping_add(4 * k), (l(edge1[i]) + l(o)).store());
    }
    into_system_call(e, this, geometry, position, velocity);
    true
}

/// `value * (1/3)` with the double 1/3 as the exe's `FMUL qword`: rounded once at the thread's
/// precision.
fn mul_third<R: Real>(value: R, third: f64) -> R {
    super::emitters::mul_double(value, third)
}

/// [`into_system`] as the emissions call it.
fn into_system_call(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) {
    typed_call!(
        FAMILY,
        0x00c1_cf50,
        into_system(e, this, geometry, position, velocity)
    );
}

// Typed from 00c1d9e0
/// The emission from a random vertex (`thiscall`, `RET 0xc`: geometry, position, velocity; a
/// `bool`): `rand() % vertex count` (signed; a zero count is the exe's division fault); no vertices:
/// false. The position is the vertex; with initial velocity type 0 and normals the velocity is the
/// vertex normal (read even without normals) times the velocity's length. Then into the system's
/// space, and true.
pub fn vertex_emit(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) -> bool {
    if float_precision() {
        vertex_emit_in::<Main24>(e, this, geometry, position, velocity)
    } else {
        vertex_emit_in::<f64>(e, this, geometry, position, velocity)
    }
}

fn vertex_emit_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let random = rand(e);
    let g = geometry.addr();
    let data = word(e, g.wrapping_add(MODEL_DATA));
    let count = i32::from(e.mem.u16(data.wrapping_add(VERTEX_COUNT)));
    let index = u32::from_ne_bytes((random % count).to_ne_bytes());
    let vertices = word(e, data.wrapping_add(VERTICES));
    let normals = word(e, data.wrapping_add(NORMALS));
    if vertices == 0 {
        return false;
    }
    let offset = index.wrapping_mul(12);
    copy_words(e, vertices.wrapping_add(offset), position.addr(), 3);
    let normal = [0, 4, 8].map(|k| word(e, normals.wrapping_add(offset + k)));
    let data = word(e, g.wrapping_add(MODEL_DATA));
    if word(e, this.addr().wrapping_add(VELOCITY_TYPE)) == 0
        && word(e, data.wrapping_add(NORMALS)) != 0
    {
        let v = velocity.addr();
        let length = length_of::<R>(e, v);
        for (k, n) in (0u32..).zip(normal) {
            e.mem
                .set_u32(v.wrapping_add(4 * k), (R::load(n) * length).store());
        }
    }
    into_system_call(e, this, geometry, position, velocity);
    true
}

// Typed from 00c1dae0
/// The emission from a random edge (`thiscall`, `RET 0xc`: geometry, position, velocity; a `bool`).
/// Without a geometry: false. A triangle-based geometry gets a random triangle whose corners differ
/// (the third corner in the stack word of the geometry argument), then a random edge of it
/// (`rand() % 3`: the first and second corners, the second and third, the first and third). Another
/// geometry must hold the lines record in its class chain (else false) and gets a random vertex `i`
/// (a fraction times the vertex count minus one, chopped) and the edge `i`, `i + 1`. No vertices:
/// false. The position is the edge's middle; with initial velocity type 0 and normals the velocity
/// is the normalized mean of the two normals times the velocity's length; with emission type 4 the
/// position is a random point of the edge instead. Then into the system's space, and true. The
/// frame's words are the exe's.
pub fn edge_emit(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) -> bool {
    if geometry.is_null() {
        return false;
    }
    if float_precision() {
        edge_emit_in::<Main24>(e, this, geometry, position, velocity)
    } else {
        edge_emit_in::<f64>(e, this, geometry, position, velocity)
    }
}

fn edge_emit_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    geometry: Ptr,
    position: Ptr,
    velocity: Ptr,
) -> bool {
    let g = geometry.addr();
    e.with_stack(0x60, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        e.mem.set_u32(at(0x5c), g);
        e.mem.set_u32(at(0x18), this.addr());
        if e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() != 0 {
            let data = word(e, g.wrapping_add(MODEL_DATA));
            let count = triangle_count(e, data);
            random_triangle(e, g, count, [at(0x14), at(0x10), at(0x5c)]);
            match rand(e) % 3 {
                1 => {
                    let (b, c) = (e.mem.u16(at(0x10)), e.mem.u16(at(0x5c)));
                    e.mem.set_u32(at(0x14), u32::from(b));
                    e.mem.set_u32(at(0x10), u32::from(c));
                }
                2 => {
                    let c = e.mem.u16(at(0x5c));
                    e.mem.set_u32(at(0x10), u32::from(c));
                }
                _ => {}
            }
        } else {
            if !is_lines(e, g) {
                return false;
            }
            let random = rand(e);
            e.mem
                .set_u32(at(0x5c), u32::from_ne_bytes(random.to_ne_bytes()));
            let data = word(e, g.wrapping_add(MODEL_DATA));
            let last = u32::from(e.mem.u16(data.wrapping_add(VERTEX_COUNT))).wrapping_sub(1);
            let fraction =
                (R::narrow(f64::from(random)) / R::narrow(e.global::<f64>(RAND_MAX))).store();
            e.mem.set_u32(at(0x1c), fraction);
            e.mem.set_u32(at(0x5c), last);
            // `FILD dword` of the count minus one (signed), times the fraction, `FISTP qword` chopped.
            let wide = R::narrow(f64::from(i32::from_ne_bytes(last.to_ne_bytes())));
            let integer = fistp_chop64((wide * R::load(fraction)).wide());
            let [b0, b1, b2, b3, b4, b5, b6, b7] = integer.to_le_bytes();
            e.mem
                .set_u32(at(0x1c), u32::from_le_bytes([b0, b1, b2, b3]));
            e.mem
                .set_u32(at(0x20), u32::from_le_bytes([b4, b5, b6, b7]));
            let index = u32::from_le_bytes([b0, b1, b2, b3]);
            e.mem.set_u32(at(0x14), u32::from(low16(index)));
            e.mem
                .set_u32(at(0x10), u32::from(low16(index.wrapping_add(1))));
        }
        let data = word(e, g.wrapping_add(MODEL_DATA));
        let vertices = word(e, data.wrapping_add(VERTICES));
        let normals = word(e, data.wrapping_add(NORMALS));
        if vertices == 0 {
            return false;
        }
        let first = u32::from(e.mem.u16(at(0x14))) * 12;
        copy_words(e, vertices.wrapping_add(first), at(0x28), 3);
        let second = u32::from(e.mem.u16(at(0x10))) * 12;
        copy_words(e, vertices.wrapping_add(second), at(0x1c), 3);
        let lf = |e: &Engine, x: u32| ld::<R>(e, at(x));
        let sum = (lf(e, 0x1c) + lf(e, 0x28)).store();
        e.mem.set_u32(at(0x34), sum);
        let sum = (lf(e, 0x2c) + lf(e, 0x20)).store();
        e.mem.set_u32(at(0x38), sum);
        let sum = (lf(e, 0x30) + lf(e, 0x24)).store();
        e.mem.set_u32(at(0x3c), sum);
        let half = R::narrow(e.global::<f64>(HALF));
        let p = position.addr();
        for (k, (from, to)) in (0u32..).zip([(0x34, 0x40), (0x38, 0x44), (0x3c, 0x48)]) {
            let middle = (lf(e, from) * half).store();
            e.mem.set_u32(at(to), middle);
            e.mem.set_u32(p.wrapping_add(4 * k), middle);
        }
        if word(e, this.addr().wrapping_add(VELOCITY_TYPE)) == 0 && normals != 0 {
            copy_words(e, normals.wrapping_add(first), at(0x40), 3);
            copy_words(e, normals.wrapping_add(second), at(0x34), 3);
            let sum = (lf(e, 0x34) + lf(e, 0x40)).store();
            e.mem.set_u32(at(0x4c), sum);
            let sum = (lf(e, 0x44) + lf(e, 0x38)).store();
            e.mem.set_u32(at(0x50), sum);
            let sum = (lf(e, 0x48) + lf(e, 0x3c)).store();
            e.mem.set_u32(at(0x54), sum);
            let nx = (lf(e, 0x4c) * half).store();
            e.mem.set_u32(at(0x34), nx);
            let ny = (lf(e, 0x50) * half).store();
            e.mem.set_u32(at(0x38), ny);
            let nz = (half * lf(e, 0x54)).store();
            e.mem.set_u32(at(0x3c), nz);
            e.call(NORMALIZE_FAST, &args![at(0x34)]);
            let v = velocity.addr();
            let length = velocity_length::<R>(e, v, at(0x5c));
            for (k, (from, to)) in (0u32..).zip([(0x34, 0x4c), (0x38, 0x50), (0x3c, 0x54)]) {
                let value = (lf(e, from) * length).store();
                e.mem.set_u32(at(to), value);
                e.mem.set_u32(v.wrapping_add(4 * k), value);
            }
        }
        if word(e, this.addr().wrapping_add(EMISSION_TYPE)) == 4 {
            let random = rand(e);
            e.mem
                .set_u32(at(0x5c), u32::from_ne_bytes(random.to_ne_bytes()));
            let fraction =
                (R::narrow(f64::from(random)) / R::narrow(e.global::<f64>(RAND_MAX))).store();
            e.mem.set_u32(at(0x5c), fraction);
            let (ax, ay, az) = (lf(e, 0x28), lf(e, 0x2c), lf(e, 0x30));
            let d = (lf(e, 0x1c) - ax).store();
            e.mem.set_u32(at(0x4c), d);
            let d = (lf(e, 0x20) - ay).store();
            e.mem.set_u32(at(0x50), d);
            let d = (lf(e, 0x24) - az).store();
            e.mem.set_u32(at(0x54), d);
            let fraction = lf(e, 0x5c);
            for (from, to) in [(0x4c, 0x40), (0x50, 0x44), (0x54, 0x48)] {
                let value = (lf(e, from) * fraction).store();
                e.mem.set_u32(at(to), value);
            }
            for (k, (a, from, to)) in
                (0u32..).zip([(ax, 0x40, 0x4c), (ay, 0x44, 0x50), (az, 0x48, 0x54)])
            {
                let value = (a + lf(e, from)).store();
                e.mem.set_u32(at(to), value);
                e.mem.set_u32(p.wrapping_add(4 * k), value);
            }
        }
        into_system_call(e, this, geometry, position, velocity);
        true
    })
}

// Typed from 00c1cf50
/// The particle taken from the geometry's space into the system's (`thiscall`, `RET 0xc`: geometry,
/// position, velocity): with a geometry, its world transform into the system's space (the system's
/// world transform inverted, `004b4880`, times the geometry's, `0062c250`) is applied to the position
/// (`00524c40`), and the velocity by the initial velocity type: 0 turned by the transform; 1 a random
/// direction (three `2 * rand() / 32767 - 1`, normalized) times a random speed; 2 the emit axis turned
/// and normalized, times a random speed; any other left. The frame is the exe's (0xc4 bytes).
pub fn into_system(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) {
    if geometry.is_null() {
        return;
    }
    if float_precision() {
        into_system_in::<Main24>(e, this, geometry, position, velocity);
    } else {
        into_system_in::<f64>(e, this, geometry, position, velocity);
    }
}

/// The emitter's speed for one particle: `(rand()/32767 - 0.5) * m_fSpeedVar + m_fSpeed`, stored.
fn random_speed<R: Real>(e: &mut Engine, this: u32) -> u32 {
    let fraction = random_unit::<R>(e);
    let half = R::narrow(e.global::<f64>(HALF));
    ((R::load(fraction) - half) * ld::<R>(e, this.wrapping_add(SPEED_VAR))
        + ld::<R>(e, this.wrapping_add(SPEED)))
    .store()
}

fn into_system_in<R: Real>(e: &mut Engine, this: Ptr, geometry: Ptr, position: Ptr, velocity: Ptr) {
    let at = this.addr();
    e.with_stack(0xc4, |e, frame| {
        let f = frame.addr();
        let (geometry_world, world, inverse) = (f + 0x5c, f + 0x28, f + 0x90);
        copy_words(
            e,
            geometry.addr().wrapping_add(WORLD_TRANSFORM),
            geometry_world,
            13,
        );
        let target = word(e, at.wrapping_add(TARGET));
        copy_words(e, target.wrapping_add(WORLD_TRANSFORM), world, 13);
        typed_call!(
            dispatch::FAMILY,
            0x004b_4880,
            dispatch::math::invert_non_uniform(e, Ptr::new(world), Ptr::new(inverse))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0062_c250,
            dispatch::math::compose(
                e,
                Ptr::new(inverse),
                Ptr::new(world),
                Ptr::new(geometry_world)
            )
        );
        let moved = e
            .call(TRANSFORM_POINT, &args![world, f + 0x1c, position])
            .u32();
        copy_words(e, moved, position.addr(), 3);
        let v = velocity.addr();
        match word(e, at.wrapping_add(VELOCITY_TYPE)) {
            0 => {
                let rotated = typed_call!(
                    dispatch::FAMILY,
                    0x004b_4500,
                    dispatch::math::rotate(e, Ptr::new(world), Ptr::new(f + 0x10), velocity.cast())
                );
                copy_words(e, rotated.addr(), v, 3);
            }
            1 => {
                let (rand_max, one) = (
                    R::narrow(e.global::<f64>(RAND_MAX)),
                    R::narrow(e.global::<f64>(ONE)),
                );
                for k in 0..3 {
                    let r = R::narrow(f64::from(rand(e)));
                    e.mem.set_u32(v + 4 * k, ((r + r) / rand_max - one).store());
                }
                typed_call!(
                    dispatch::FAMILY,
                    0x004a_0c10,
                    dispatch::math::normalize(e, velocity.cast())
                );
                let speed = R::load(random_speed::<R>(e, at));
                let x = (ld::<R>(e, v) * speed).store();
                e.mem.set_u32(v, x);
                let y = (speed * ld::<R>(e, v + 4)).store();
                e.mem.set_u32(v + 4, y);
                let z = (speed * ld::<R>(e, v + 8)).store();
                e.mem.set_u32(v + 8, z);
            }
            2 => {
                typed_call!(
                    dispatch::FAMILY,
                    0x004b_4500,
                    dispatch::math::rotate(
                        e,
                        Ptr::new(world),
                        Ptr::new(f + 0x1c),
                        Ptr::new(at.wrapping_add(EMIT_AXIS))
                    )
                );
                let speed_bits = random_speed::<R>(e, at);
                typed_call!(
                    dispatch::FAMILY,
                    0x004a_0c10,
                    dispatch::math::normalize(e, Ptr::new(f + 0x1c))
                );
                let speed = R::load(speed_bits);
                let x = (ld::<R>(e, f + 0x1c) * speed).store();
                e.mem.set_u32(v, x);
                let y = (ld::<R>(e, f + 0x20) * speed).store();
                e.mem.set_u32(v + 4, y);
                let z = (speed * ld::<R>(e, f + 0x24)).store();
                e.mem.set_u32(v + 8, z);
            }
            _ => {}
        }
    });
}

// Typed from 00c1ced0
/// The square root by one Newton step of the `0x5f3759df` reciprocal square root estimate (`cdecl`,
/// one float, `ST0` out): `y = bits(0x5f3759df - (bits(x) >> 1))`, the reciprocal
/// `(1.5 - 0.5 * x * y * y) * y` stored, then `x` times it stored.
pub fn fast_sqrt(e: &mut Engine, value: f32) -> f32 {
    let bits = if float_precision() {
        fast_sqrt_in::<Main24>(e, value.to_bits())
    } else {
        fast_sqrt_in::<f64>(e, value.to_bits())
    };
    f32::from_bits(quiet(bits))
}

fn fast_sqrt_in<R: Real>(e: &Engine, value: u32) -> u32 {
    let x = R::load(value);
    // `FST` back into the argument's word: the integer trick reads those bits.
    let stored = quiet(value);
    let half_x = (double::<R>(e, HALF) * x).store();
    let guess = 0x5f37_59dfu32.wrapping_sub(u32::from_ne_bytes(
        (i32::from_ne_bytes(stored.to_ne_bytes()) >> 1).to_ne_bytes(),
    ));
    let y = R::load(guess);
    let half_x_y_y = R::load(half_x) * y * y;
    let reciprocal = ((double::<R>(e, ONE_AND_HALF) - half_x_y_y) * y).store();
    (x * R::load(reciprocal)).store()
}

// Typed from 00c1d170
/// The skinned emitter data's partition refresh (`thiscall` on the data, `RET 4`: the geometry; a
/// `bool`). False without a geometry, for one that is not triangle based or without a skin instance.
/// The instance's partition when it has one; otherwise, with skin data, a new `NiSkinPartition` made
/// from the geometry's data with `max(bones, 4)` bones a partition (false when that fails), the
/// instance's partition word staying 0 for the count. The partition goes into the data's pointer
/// (`0066b0d0`); true.
pub fn skinned_refresh(e: &mut Engine, this: Ptr, geometry: Ptr) -> bool {
    let g = geometry.addr();
    if g == 0 || e.vcall(g, SLOT_TRIANGLE_BASED, &args![]).u32() == 0 {
        return false;
    }
    let skin = word(e, g.wrapping_add(SKIN_INSTANCE));
    if skin == 0 {
        return false;
    }
    let mut partition = word(e, skin.wrapping_add(SKIN_PARTITION));
    if partition == 0 {
        let skin_data = word(e, skin.wrapping_add(SKIN_DATA));
        if skin_data == 0 {
            return false;
        }
        let mut bones = word(e, skin_data.wrapping_add(SKIN_BONES));
        if bones < 4 {
            // The exe adds 4 to the partition register, which is 0 here.
            bones = partition + 4;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x10u32)
        );
        partition = if block == 0 {
            0
        } else {
            e.call(PARTITION_CONSTRUCT, &args![block]).u32()
        };
        let skin_data = word(e, skin.wrapping_add(SKIN_DATA));
        let data = word(e, g.wrapping_add(MODEL_DATA));
        let made = e
            .call(
                PARTITION_MAKE,
                &args![partition, data, skin_data, bones, 4u32, 0u32, 0u32, 0u32, 0u32],
            )
            .bool();
        if !made {
            return false;
        }
    }
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(this.addr() + PARTITION), Ptr::new(partition))
    );
    true
}
