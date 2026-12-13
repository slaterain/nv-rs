//! `hkpCapsuleCapsuleAgent`: the collision agent of two capsule shapes - its cleanup, its
//! penetrations and closest points (static and through the agent), the fragments that take
//! their inputs in registers, its registration with the dispatcher and its per-pair
//! `processCollision`.
//!
//! A body is an `hkpCdBody` (shape `+0`, motion `+8`); a capsule shape holds its radius at
//! `+0x10` and its two end points at `+0x20` and `+0x30`; a motion starts with a 4-vector
//! matrix (three rotation rows and the translation). The vector maths is SSE (`f32` lane by
//! lane); the few x87 steps are computed in `f64` and rounded where the exe stores a `float`.

use super::sdk;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, Engine};

/// Profiling labels: the capsule-capsule label and the shared end label.
pub(super) const LABEL_CAPSULES: u32 = 0x010c_efcc;
pub(super) const LABEL_END: u32 = 0x010c_41f8;
/// `hkCollideCapsuleUtil` functions (cdecl). Manifold: `(ends A, radius A, ends B, radius B,
/// contacts)`; closest point: `(ends A, radius A, ends B, radius B, tolerance, out)`; both
/// answer 0 when they found contacts.
const MANIFOLD_CAPS_VS_CAPS: u32 = 0x00cd_58b0;
const CLOSEST_POINT_CAPS_VS_CAPS: u32 = 0x00cd_6260;
/// `hkLineSegmentUtil::closestLineSegLineSeg` (cdecl: start A, direction A, start B,
/// direction B, result); the result's `+0x20` is the squared distance.
const CLOSEST_LINE_SEG_LINE_SEG: u32 = 0x00d2_2e40;
/// `hkpCollisionDispatcher` agent registration (`00cfbbe0`, `this` = dispatcher, `RET 0xC`).
const REGISTER_AGENT: u32 = 0x00cf_bbe0;

type Vec4 = sdk::Lanes;

/// The low 16 bits of a contact point id, as the exe keeps it.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn low_id(id: u32) -> u16 {
    id as u16
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// The four rows of the matrix at the start of a motion.
pub(super) fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| sdk::load4(e, motion + offset))
}

/// Lane-exact `x * row0 + y * row1 + z * row2 + row3` the way the exe's SSE loop does it:
/// `((y * r1) + (x * r0)) + ((z * r2) + t)`, every lane of the rows.
pub(super) fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}

/// The two end points (`+0x20`, `+0x30`) of the capsule shape of `body`, moved to world space
/// by the body's motion matrix.
pub(super) fn world_ends(e: &Engine, body: u32) -> [Vec4; 2] {
    let shape = e.mem.u32(body);
    let motion = e.mem.u32(body + 8);
    let rows = load_matrix(e, motion);
    [0x20, 0x30].map(|offset| transform_point(&rows, sdk::load4(e, shape + offset)))
}

/// The capsule radius of the shape of `body`, as the bits an x87 load and store leaves.
pub(super) fn radius_bits(e: &Engine, body: u32) -> u32 {
    let shape = e.mem.u32(body);
    x87_quiet_bits(e.mem.u32(shape + 0x10))
}

/// Stores the two end points at `at` and `at + 0x10`.
pub(super) fn store_ends(e: &mut Engine, at: u32, ends: [Vec4; 2]) {
    sdk::store4(e, at, ends[0]);
    sdk::store4(e, at + 0x10, ends[1]);
}

// Typed from 00d3b3d0
/// `hkpCapsuleCapsuleAgent::cleanup` (Xbox PDB): gives every contact point id that is not
/// `0xFFFF` back to the contact manager (`[this + 8]`, slot `0x14`, with the id and `param`),
/// then runs the agent's deleting destructor (slot 0, argument 1).
pub fn cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let this = this.addr();
    for index in 0..3 {
        let id = e.mem.u16(this + 0xc + 2 * index);
        if id != 0xffff {
            let manager = e.mem.u32(this + 8);
            e.vcall(manager, 0x14, &args![u32::from(id), param]);
        }
    }
    if this != 0 {
        e.vcall(this, 0, &args![1u32]);
    }
}

// Typed from 00d3b420
/// `hkpCapsuleCapsuleAgent::staticGetPenetrations` (Xbox PDB): a cdecl function over the
/// bodies, a word it does not read and the collector. Profiled (`"TtCapsCaps"`). Moves both
/// capsules' end points to world space, finds the closest points of the two segments
/// (`00d22e40`) and tells the collector (slot 4, with the two bodies) when the squared
/// distance (result `+0x20`) is below the square of the radius sum (an x87 comparison: NaN
/// is not below).
pub fn static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    sdk::monitor_record(e, LABEL_CAPSULES);
    let a = world_ends(e, body_a.addr());
    let b = world_ends(e, body_b.addr());
    let direction_a = zip_with(a[1], a[0], |end, start| end - start);
    let direction_b = zip_with(b[1], b[0], |end, start| end - start);
    let squared = e.with_stack(0x70, |e, frame| {
        let frame = frame.addr();
        sdk::store4(e, frame, a[0]);
        sdk::store4(e, frame + 0x10, direction_a);
        sdk::store4(e, frame + 0x20, b[0]);
        sdk::store4(e, frame + 0x30, direction_b);
        e.call(
            CLOSEST_LINE_SEG_LINE_SEG,
            &args![
                frame,
                frame + 0x10,
                frame + 0x20,
                frame + 0x30,
                frame + 0x40
            ],
        );
        e.mem.f32(frame + 0x60)
    });
    let shape_a = e.mem.u32(body_a.addr());
    let shape_b = e.mem.u32(body_b.addr());
    let radius_a = e.mem.u32(shape_a + 0x10);
    let radius_b = e.mem.u32(shape_b + 0x10);
    let radius_sum =
        to_float(f64::from(f32::from_bits(radius_b)) + f64::from(f32::from_bits(radius_a)));
    let below = f64::from(squared) < f64::from(radius_sum) * f64::from(radius_sum);
    if below {
        e.vcall(collector.addr(), 4, &args![body_a, body_b]);
    }
    sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d3b6d0
/// `hkpCapsuleCapsuleAgent::getPenetrations` (Xbox PDB): `this` is not read; passes the four
/// stack words (two bodies, input, collector) to the static version `00d3b420`.
pub fn get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    e.call(0x00d3_b420, &args![body_a, body_b, input, collector]);
}

// Typed from 00d3b6f0
/// Unreferenced fragment of the capsule-capsule `processCollision` (no engine-map name) that
/// takes its inputs in registers: `eax` is the first body, `ecx` the input (its tolerance at
/// `+8`), `esi` the contact array (three 32-byte contacts), and the stack word is the second
/// body. Stores the tolerance (an x87 load and store of the float) in the distance lane
/// `+0x1C` of each of the three contacts, moves both capsules to world space and returns the
/// status of `hkCollideCapsuleUtilManifoldCapsVsCaps` (`00cd58b0`, 0 when it made contacts).
pub fn manifold_fragment(e: &mut Engine, eax: Ptr, ecx: Ptr, esi: Ptr, body_b: Ptr) -> u32 {
    let tolerance = x87_quiet_bits(e.mem.u32(ecx.addr() + 8));
    for slot in 0..3 {
        e.mem.set_u32(esi.addr() + 0x1c + 0x20 * slot, tolerance);
    }
    let a = world_ends(e, eax.addr());
    let b = world_ends(e, body_b.addr());
    let radius_a = radius_bits(e, eax.addr());
    let radius_b = radius_bits(e, body_b.addr());
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, a);
        store_ends(e, frame + 0x20, b);
        e.call(
            MANIFOLD_CAPS_VS_CAPS,
            &args![frame, radius_a, frame + 0x20, radius_b, esi],
        )
        .u32()
    })
}

// Typed from 00d3b8e0
/// Unreferenced fragment of the capsule-capsule `getClosestPoints` (no engine-map name) that
/// takes its inputs in registers: `eax` is the first body and `esi` the second; the stack
/// words are the input (tolerance at `+8`) and the output contact. Moves both capsules to
/// world space and returns the status of `hkCollideCapsuleUtilClostestPointCapsVsCaps`
/// (`00cd6260`, 0 when it found a point).
pub fn closest_point_fragment(e: &mut Engine, eax: Ptr, esi: Ptr, input: Ptr, out: Ptr) -> u32 {
    closest_point_status(e, eax.addr(), esi.addr(), input.addr(), out.addr())
}

/// The shared body of the closest point queries: both capsules in world space and the call to
/// `00cd6260`, whose status is returned.
fn closest_point_status(e: &mut Engine, body_a: u32, body_b: u32, input: u32, out: u32) -> u32 {
    let a = world_ends(e, body_a);
    let b = world_ends(e, body_b);
    let radius_a = radius_bits(e, body_a);
    let radius_b = radius_bits(e, body_b);
    let tolerance = x87_quiet_bits(e.mem.u32(input + 8));
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, a);
        store_ends(e, frame + 0x20, b);
        e.call(
            CLOSEST_POINT_CAPS_VS_CAPS,
            &args![frame, radius_a, frame + 0x20, radius_b, tolerance, out],
        )
        .u32()
    })
}

/// The body of both closest point entry points: profiled (`"TtCapsCaps"`). The exe's frame
/// holds an `hkpCdPoint` at `ESP + 0x70`: the 32-byte contact, then the two bodies at
/// `ESP + 0x90` and `ESP + 0x94`. The status goes into the contact; when it is 0 the point is
/// handed to the collector (slot 4).
fn get_closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    sdk::monitor_record(e, LABEL_CAPSULES);
    e.with_stack(0x28, |e, point| {
        let point = point.addr();
        e.mem.set_u32(point + 0x20, body_a.addr());
        e.mem.set_u32(point + 0x24, body_b.addr());
        let status = closest_point_status(e, body_a.addr(), body_b.addr(), input.addr(), point);
        if status == 0 {
            e.vcall(collector.addr(), 4, &args![point]);
        }
    });
    sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d3baf0
/// `hkpCapsuleCapsuleAgent::getClosestPoints` (Xbox PDB): `this` is not read; the two bodies,
/// the input and the collector are the stack words. Profiled (`"TtCapsCaps"`). Moves both
/// capsules to world space, asks `hkCollideCapsuleUtilClostestPointCapsVsCaps` (`00cd6260`)
/// with the radii, the input's tolerance (`+8`) and the contact of an `hkpCdPoint` on the
/// stack (the bodies at `+0x20`, `+0x24`), and gives the point to the collector (slot 4) when
/// the status is 0.
pub fn get_closest_points_agent(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    get_closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3bd80
/// The static (cdecl) twin of `getClosestPoints` (no engine-map name): the same code as
/// `00d3baf0` without a `this`; it is the closest point function of the dispatcher entry
/// that `00d3c010` registers.
pub fn get_closest_points_static(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    get_closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3c010
/// Registers the capsule-capsule agent with a dispatcher (no engine-map name): one agent
/// function entry of 5 words, built on the stack and handed to `00cfbbe0` (`this` = the
/// dispatcher) for the shape types (5, 5): `createFunc` `00d3b380`, `getPenetrations`
/// `00d3b420`, `getClosestPoints` `00d3bd80`, `linearCast` `00daf8e0`, both flag bytes 0.
pub fn register_agent(e: &mut Engine, dispatcher: Ptr) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (index, word) in (0u32..).zip([0x00d3_b380u32, 0x00d3_b420, 0x00d3_bd80, 0x00da_f8e0]) {
            e.mem.set_u32(entry + 4 * index, word);
        }
        e.mem.set_u8(entry + 0x10, 0);
        e.mem.set_u8(entry + 0x11, 0);
        e.call(REGISTER_AGENT, &args![dispatcher, entry, 5u32, 5u32]);
    });
}

// Typed from 00d3c060
/// `hkpCapsuleCapsuleAgent::processCollision` (Xbox PDB): profiled (`"TtCapsCaps"`). Fills the
/// distance lane (`+0x1C`) of three 32-byte contacts with the input's tolerance (`+8`, an x87
/// load and store), moves the capsules to world space and asks
/// `hkCollideCapsuleUtilManifoldCapsVsCaps` (`00cd58b0`) for contacts. For each contact `i`
/// with its id at `this + 0xC + 2 * i`: when its distance is below the tolerance (ordered
/// compare) the contact is added to the output (`[output]` is the next free 0x30-byte slot:
/// the 32 bytes, then the id as a word at `+0x20`), first asking the contact manager
/// (`[this + 8]`, slot `0xC`, with the bodies, input, output, 0 and the contact) for an id
/// when there is none; otherwise an existing id is given back to the manager (slot `0x14`,
/// with the id and `[output + 4]`) and cleared.
pub fn process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    sdk::monitor_record(e, LABEL_CAPSULES);
    let tolerance = x87_quiet_bits(e.mem.u32(input.addr() + 8));
    let a = world_ends(e, body_a.addr());
    let b = world_ends(e, body_b.addr());
    let radius_a = radius_bits(e, body_a.addr());
    let radius_b = radius_bits(e, body_b.addr());
    // Three contacts at `+0`, the end points of A at `+0x60` and of B at `+0x80`.
    e.with_stack(0xa0, |e, frame| {
        let contacts = frame.addr();
        for slot in 0..3 {
            e.mem.set_u32(contacts + 0x1c + 0x20 * slot, tolerance);
        }
        store_ends(e, contacts + 0x60, a);
        store_ends(e, contacts + 0x80, b);
        e.call(
            MANIFOLD_CAPS_VS_CAPS,
            &args![
                contacts + 0x60,
                radius_a,
                contacts + 0x80,
                radius_b,
                contacts
            ],
        );
        for slot in 0..3u32 {
            let contact = contacts + 0x20 * slot;
            let id_at = this.addr() + 0xc + 2 * slot;
            let distance = e.mem.f32(contact + 0x1c);
            let limit = e.mem.f32(input.addr() + 8);
            if limit > distance {
                if e.mem.u16(id_at) == 0xffff {
                    let manager = e.mem.u32(this.addr() + 8);
                    let id = low_id(
                        e.vcall(
                            manager,
                            0xc,
                            &args![body_a, body_b, input, output, 0u32, contact],
                        )
                        .u32(),
                    );
                    e.mem.set_u16(id_at, id);
                    if id == 0xffff {
                        continue;
                    }
                }
                let free = e.mem.u32(output.addr());
                e.mem.set_u32(output.addr(), free + 0x30);
                for word in 0..8 {
                    let value = e.mem.u32(contact + 4 * word);
                    e.mem.set_u32(free + 4 * word, value);
                }
                let id = u32::from(e.mem.u16(id_at));
                e.mem.set_u32(free + 0x20, id);
            } else if e.mem.u16(id_at) != 0xffff {
                let manager = e.mem.u32(this.addr() + 8);
                let id = u32::from(e.mem.u16(id_at));
                let second = e.mem.u32(output.addr() + 4);
                e.vcall(manager, 0x14, &args![id, second]);
                e.mem.set_u16(id_at, 0xffff);
            }
        }
    });
    sdk::monitor_record(e, LABEL_END);
}
