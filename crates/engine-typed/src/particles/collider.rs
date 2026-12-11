//! `NiPSysSphericalCollider`'s functions: its RTTI, equality, `Resolve` (the ray against the
//! sphere) and `Update` (the bounce), the resolve constants it keeps, the stream load and save, its
//! constructor, deleting destructor, clone, creation function and viewer strings.
//!
//! **Floats.** Over [`Real`] at the running thread's precision (ADR-0014): the exe keeps products
//! and sums in x87 registers between float stores, in its own operand order; the square roots go
//! through the exe's helper (`00ec6040`) as the translation does.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::shared::{push_viewer_string, stream_read, stream_write};
use super::FAMILY;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysCollider`'s fields (Xbox PDB names, PC offsets): the bounce (+8), the collision point
/// (+0x14), the collision time (+0x20), the manager (+0x24) and the next collider (+0x28); this
/// class's collider object (+0x2c), radius (+0x30), scaled radius (+0x34), radius square (+0x38),
/// position (+0x3c), last collider transform (+0x48) and last system transform (+0x7c).
const BOUNCE: u32 = 0x08;
const COLLISION_POINT: u32 = 0x14;
const COLLISION_TIME: u32 = 0x20;
const MANAGER: u32 = 0x24;
const NEXT: u32 = 0x28;
const COLLIDER_OBJECT: u32 = 0x2c;
const RADIUS: u32 = 0x30;
const SCALED_RADIUS: u32 = 0x34;
const RADIUS_SQUARED: u32 = 0x38;
const POSITION: u32 = 0x3c;
const LAST_COLLIDER_TRANSFORM: u32 = 0x48;
const LAST_SYSTEM_TRANSFORM: u32 = 0x7c;
/// An `NiAVObject`'s world transform (+0x68) and its `m_kName` (+8); the collider manager's
/// particle system (+0x10).
const WORLD: u32 = 0x68;
const OBJECT_NAME: u32 = 0x08;
const MANAGER_SYSTEM: u32 = 0x10;
/// `NiPSysData`: vertices (+0x20) and particle infos (+0x70, 0x1c each, the velocity first).
const DATA_VERTICES: u32 = 0x20;
const DATA_INFO: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
/// The class's vtable, its `NiRTTI` record, `NiPoint3::ZERO` (`011f426c`), the identity matrix
/// (`011f4248`), -FLT_MAX (`01015f5c`) and the resolve tolerance (`010be824`).
const VTABLE: u32 = 0x010b_e834;
const RTTI: u32 = 0x0120_26a0;
const POINT_ZERO: u32 = 0x011f_426c;
const IDENTITY_MATRIX: u32 = 0x011f_4248;
const NO_VALUE_FLOAT: u32 = 0x0101_5f5c;
const TOLERANCE: u32 = 0x010b_e824;
/// `NiPSysCollider`'s constructor (`00c32780`), member copy (`00c32510`), `Update` (`00c32490`),
/// `Resolve` (`00c32450`), `IsEqual` (`00c326b0`), `LoadBinary` (`00c32840`), `SaveBinary`
/// (`00c32900`) and `GetViewerStrings` (`00c329c0`).
const COLLIDER_CONSTRUCTOR: u32 = 0x00c3_2780;
const COLLIDER_COPY_MEMBERS: u32 = 0x00c3_2510;
const COLLIDER_UPDATE: u32 = 0x00c3_2490;
const COLLIDER_RESOLVE: u32 = 0x00c3_2450;
const COLLIDER_IS_EQUAL: u32 = 0x00c3_26b0;
const COLLIDER_LOAD_BINARY: u32 = 0x00c3_2840;
const COLLIDER_SAVE_BINARY: u32 = 0x00c3_2900;
const COLLIDER_GET_VIEWER_STRINGS: u32 = 0x00c3_29c0;
/// The Ni allocation (`00aa13e0`), the sized delete (`00aa1460`), the base destructor
/// (`00a5d3d0`) and the imported interlocked decrement.
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const OBJECT_DESTRUCTOR: u32 = 0x00a5_d3d0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The square-root helper (`00ec6040`), `NiTransform`'s inequality (`00a86c30`), identity maker
/// (`00a86bf0`), invert (`004b4880`) and product (`0062c250`).
const SQRT: u32 = 0x00ec_6040;
const TRANSFORM_DIFFERS: u32 = 0x00a8_6c30;
const TRANSFORM_MAKE_IDENTITY: u32 = 0x00a8_6bf0;
const TRANSFORM_INVERT: u32 = 0x004b_4880;
const TRANSFORM_TIMES_TRANSFORM: u32 = 0x0062_c250;
/// The collider object's `IsEqual` slot (+0x5c), the next collider's `SetResolveConstants` slot
/// (+0x94) and the stream's `SaveLinkID` slot (+0x30).
const OBJECT_IS_EQUAL_SLOT: u32 = 0x5c;
const SET_RESOLVE_CONSTANTS_SLOT: u32 = 0x94;
const SAVE_LINK_ID_SLOT: u32 = 0x30;
/// The first file version with the radius stored (`0x0a00_0113`).
const VERSION_RADIUS: u32 = 0x0a00_0113;
/// `NiStream`'s file version (+0xd8).
const STREAM_VERSION: u32 = 0xd8;
/// `NiGetViewerString` (`00a7d330`), its text (`00a7d5e0`) and float (`00a7d550`) overloads,
/// and the names "Collider Object", "None" and "Radius".
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const COLLIDER_OBJECT_NAME: u32 = 0x010b_e8cc;
const NONE_NAME: u32 = 0x0102_909c;
const RADIUS_NAME: u32 = 0x0101_5a9c;

/// Copies `words` words from `from` to `to`.
fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let value = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, value);
    }
}

// Typed from 00c281f0
/// `NiPSysSphericalCollider::GetRTTI`: the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c27ae0
/// `NiPSysSphericalCollider::IsEqual`: the collider comparison; then both collider objects null,
/// or both set and equal (the object's `IsEqual` slot +0x5c); then the radii (NaN unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(COLLIDER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let mine = e.mem.u32(this.addr() + COLLIDER_OBJECT);
    let theirs = e.mem.u32(other.addr() + COLLIDER_OBJECT);
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine != 0 && theirs != 0 && e.vcall(mine, OBJECT_IS_EQUAL_SLOT, &args![theirs]).u8() == 0 {
        return false;
    }
    e.mem.f32(this.addr() + RADIUS) == e.mem.f32(other.addr() + RADIUS)
}

// Typed from 00c27b40
/// `NiPSysSphericalCollider::Resolve` (`RET 0x10`: the time, the address of the earliest
/// collision time, the particle data, the particle's index in the low 16 bits). With `d` the
/// particle's offset from the sphere's centre and `e = |d|^2 - radius^2`: a particle inside
/// (`-e` above the tolerance) or outside (`e` above it) and moving towards the sphere
/// (`-(v . d)` above 0) is traced along its velocity to the sphere's surface; the hit time
/// (`b - sqrt(..)` outside, `b + sqrt(..)` inside) when before the earliest collision so far
/// becomes the collision. Then the base `Resolve`; its nonzero answer is passed on, else this
/// collider when it hit, else 0.
pub fn resolve(e: &mut Engine, this: Ptr, time: u32, earliest: Ptr, data: Ptr, index: u32) -> u32 {
    if float_precision() {
        resolve_in::<f32>(e, this, time, earliest, data, index)
    } else {
        resolve_in::<f64>(e, this, time, earliest, data, index)
    }
}

/// [`resolve`] in `R`.
fn resolve_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    time: u32,
    earliest: Ptr,
    data: Ptr,
    index: u32,
) -> u32 {
    let t = this.addr();
    let i = index & 0xffff;
    let vertex = e.mem.u32(data.addr() + DATA_VERTICES).wrapping_add(i * 12);
    let info = e
        .mem
        .u32(data.addr() + DATA_INFO)
        .wrapping_add(i * INFO_SIZE);
    let mut hit = false;
    let now = R::load(time);
    let d = [0u32, 4, 8]
        .map(|k| (R::load(e.mem.u32(vertex + k)) - R::load(e.mem.u32(t + POSITION + k))).store());
    let squared = R::load(d[2]) * R::load(d[2])
        + (R::load(d[0]) * R::load(d[0]) + R::load(d[1]) * R::load(d[1]));
    let squared = squared.store();
    let excess = (R::load(squared) - R::load(e.mem.u32(t + RADIUS_SQUARED))).store();
    let excess = R::load(excess);
    let tolerance = R::load(e.mem.u32(TOLERANCE));
    let inside = tolerance < -excess;
    'resolve: {
        if !inside && !(excess > tolerance) {
            break 'resolve;
        }
        let (v0, v1, v2) = (
            R::load(e.mem.u32(info)),
            R::load(e.mem.u32(info + 4)),
            R::load(e.mem.u32(info + 8)),
        );
        let along = R::load(d[2]) * v2 + (R::load(d[0]) * v0 + R::load(d[1]) * v1);
        let approach = -R::load(along.store());
        if !inside && !(R::ZERO < approach) {
            break 'resolve;
        }
        let speed = v2 * v2 + (v0 * v0 + v1 * v1);
        let speed = speed.store();
        let k = (approach / R::load(speed)).store();
        let kf = R::load(k);
        let s = [0u32, 4, 8].map(|off| (kf * R::load(e.mem.u32(info + off))).store());
        let p = [
            (R::load(e.mem.u32(vertex)) + R::load(s[0])).store(),
            (R::load(s[1]) + R::load(e.mem.u32(vertex + 4))).store(),
            (R::load(e.mem.u32(vertex + 8)) + R::load(s[2])).store(),
        ];
        let c = [0u32, 4, 8].map(|off| {
            (R::load(p[off as usize / 4]) - R::load(e.mem.u32(t + POSITION + off))).store()
        });
        let closest = (R::load(c[1]) * R::load(c[1]) + R::load(c[0]) * R::load(c[0]))
            + R::load(c[2]) * R::load(c[2]);
        let closest = closest.store();
        if !inside && !(R::load(e.mem.u32(t + RADIUS_SQUARED)) > R::load(closest)) {
            break 'resolve;
        }
        let h = (R::load(e.mem.u32(t + RADIUS_SQUARED)) - R::load(closest)).store();
        let hit_time = if inside {
            let q = (R::load(h) / R::load(speed)).store();
            let root = e.call(SQRT, &args![R::load(q).wide()]).f64();
            R::load((R::narrow(root)).store()) + R::load(k)
        } else {
            let k_double = kf;
            let q = (R::load(h) / R::load(speed)).store();
            let root = e.call(SQRT, &args![R::load(q).wide()]).f64();
            k_double - R::load(R::narrow(root).store())
        };
        let r = hit_time.store();
        let current = R::load(e.mem.u32(earliest.addr()));
        let window = current - now;
        if !(window > R::load(r)) {
            break 'resolve;
        }
        hit = true;
        let at = (R::load(r) + now).store();
        e.mem.set_u32(earliest.addr(), at);
        e.mem.set_u32(t + COLLISION_TIME, at);
        let q = [0u32, 4, 8].map(|off| (R::load(r) * R::load(e.mem.u32(info + off))).store());
        let point = [
            (R::load(e.mem.u32(vertex)) + R::load(q[0])).store(),
            (R::load(q[1]) + R::load(e.mem.u32(vertex + 4))).store(),
            (R::load(e.mem.u32(vertex + 8)) + R::load(q[2])).store(),
        ];
        for k in 0..3 {
            e.mem
                .set_u32(t + COLLISION_POINT + 4 * k, point[k as usize]);
        }
    }
    let base = e
        .call(
            COLLIDER_RESOLVE,
            &args![this, now.store(), earliest, data, index],
        )
        .u32();
    if base != 0 {
        base
    } else if hit {
        t
    } else {
        0
    }
}

// Typed from 00c27e20
/// `NiPSysSphericalCollider::Update` (`RET 0xC`: the time, the particle data, the index in the
/// low 16 bits): the normal at the collision point (`(point - centre) / scaledRadius`), the
/// particle's velocity reflected about it (`v - 2 (v . n) n`, each component stored), then scaled
/// by the bounce; then the base `Update` with the same words.
pub fn update(e: &mut Engine, this: Ptr, time: u32, data: Ptr, index: u32) {
    if float_precision() {
        update_in::<f32>(e, this, time, data, index);
    } else {
        update_in::<f64>(e, this, time, data, index);
    }
}

/// [`update`] in `R`.
fn update_in<R: Real>(e: &mut Engine, this: Ptr, time: u32, data: Ptr, index: u32) {
    let t = this.addr();
    let d = [0u32, 4, 8].map(|k| {
        (R::load(e.mem.u32(t + COLLISION_POINT + k)) - R::load(e.mem.u32(t + POSITION + k))).store()
    });
    let info = e
        .mem
        .u32(data.addr() + DATA_INFO)
        .wrapping_add((index & 0xffff) * INFO_SIZE);
    let inverse = (R::ONE / R::load(e.mem.u32(t + SCALED_RADIUS))).store();
    let n = [0u32, 4, 8].map(|k| (R::load(d[k as usize / 4]) * R::load(inverse)).store());
    let v = [
        R::load(e.mem.u32(info)),
        R::load(e.mem.u32(info + 4)),
        R::load(e.mem.u32(info + 8)),
    ];
    let dot = v[2] * R::load(n[2]) + (v[1] * R::load(n[1]) + v[0] * R::load(n[0]));
    let dot = dot.store();
    let p = [0u32, 4, 8].map(|k| (R::load(n[k as usize / 4]) * R::load(dot)).store());
    let mut reflected = [0.0f64; 3];
    for k in 0..3u32 {
        let twice = (R::load(p[k as usize]) + R::load(p[k as usize])).store();
        let address = info + 4 * k;
        let value = (R::load(e.mem.u32(address)) - R::load(twice)).store();
        e.mem.set_u32(address, value);
        reflected[k as usize] = f64::from(f32::from_bits(value));
    }
    let bounce = super::data::quiet(e.mem.u32(t + BOUNCE));
    e.mem
        .set_u32(info, (R::narrow(reflected[0]) * R::load(bounce)).store());
    e.mem.set_u32(
        info + 4,
        (R::narrow(reflected[1]) * R::load(bounce)).store(),
    );
    e.mem.set_u32(
        info + 8,
        (R::load(bounce) * R::narrow(reflected[2])).store(),
    );
    let time = super::data::quiet(time);
    e.call(COLLIDER_UPDATE, &args![this, time, data, index]);
}

// Typed from 00c27f60
/// `NiPSysSphericalCollider::SetResolveConstants`: when the collider object's world transform
/// (even for a null object) or the particle system's differs from the one kept, the collider's
/// transform in the system's space is rebuilt (the object's world, or the identity; the inverse of
/// the system's world times it): its translation is the centre, `radius * scale` the scaled radius
/// and its square, and both world transforms are kept. Ends by calling the next collider's
/// `SetResolveConstants` (slot +0x94) when there is one.
pub fn set_resolve_constants(e: &mut Engine, this: Ptr) {
    if float_precision() {
        set_resolve_constants_in::<f32>(e, this);
    } else {
        set_resolve_constants_in::<f64>(e, this);
    }
}

/// [`set_resolve_constants`] in `R`.
fn set_resolve_constants_in<R: Real>(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let object = e.mem.u32(t + COLLIDER_OBJECT);
    let mut changed = e
        .call(
            TRANSFORM_DIFFERS,
            &args![t + LAST_COLLIDER_TRANSFORM, object.wrapping_add(WORLD)],
        )
        .u8()
        != 0;
    if !changed {
        let system = e.mem.u32(e.mem.u32(t + MANAGER) + MANAGER_SYSTEM);
        changed = e
            .call(
                TRANSFORM_DIFFERS,
                &args![t + LAST_SYSTEM_TRANSFORM, system.wrapping_add(WORLD)],
            )
            .u8()
            != 0;
    }
    if changed {
        e.with_stack(0xe4, |e, frame| {
            let f = frame.addr();
            let object = e.mem.u32(t + COLLIDER_OBJECT);
            if object != 0 {
                copy_words(e, f + 0x48, object + WORLD, 13);
            } else {
                e.call(TRANSFORM_MAKE_IDENTITY, &args![f + 0x48]);
            }
            let system = e.mem.u32(e.mem.u32(t + MANAGER) + MANAGER_SYSTEM);
            copy_words(e, f + 0x7c, system + WORLD, 13);
            e.call(TRANSFORM_INVERT, &args![f + 0x7c, f + 0xb0]);
            e.call(
                TRANSFORM_TIMES_TRANSFORM,
                &args![f + 0xb0, f + 0x14, f + 0x48],
            );
            let scaled = R::load(e.mem.u32(t + RADIUS)) * R::load(e.mem.u32(f + 0x44));
            copy_words(e, t + POSITION, f + 0x38, 3);
            let scaled = scaled.store();
            e.mem.set_u32(t + SCALED_RADIUS, scaled);
            copy_words(e, t + LAST_SYSTEM_TRANSFORM, f + 0x7c, 13);
            e.mem.set_u32(
                t + RADIUS_SQUARED,
                (R::load(scaled) * R::load(scaled)).store(),
            );
            copy_words(e, t + LAST_COLLIDER_TRANSFORM, f + 0x48, 13);
        });
    }
    let next = e.mem.u32(t + NEXT);
    if next != 0 {
        e.vcall(next, SET_RESOLVE_CONSTANTS_SLOT, &args![]);
    }
}

// Typed from 00c28070
/// `NiPSysSphericalCollider::LoadBinary`: the collider part, the collider object's link id, and
/// from file version 10.0.1.19 the radius (four bytes; the count word is the argument slot).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLIDER_LOAD_BINARY, &args![this, stream]);
    e.call(0x00a6_45b0, &args![stream]);
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_RADIUS {
        e.with_stack(4, |e, slot| {
            stream_read(e, stream.addr(), this.addr() + RADIUS, 4, 4, slot.addr());
        });
    }
}

// Typed from 00c280c0
/// `NiPSysSphericalCollider::SaveBinary`: the collider part, the collider object's link id (the
/// stream's slot +0x30), then the radius through the stream's output (the count word is the
/// argument slot).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(COLLIDER_SAVE_BINARY, &args![this, stream]);
    let object = e.mem.u32(this.addr() + COLLIDER_OBJECT);
    e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![object]);
    e.with_stack(4, |e, count| {
        stream_write(e, stream.addr(), this.addr() + RADIUS, 4, count.addr());
    });
}

/// The inlined default construction: 0xb0 bytes constructed with bounce and radius 1.0 and every
/// other word 0 (0 when the allocation fails).
fn new_default(e: &mut Engine) -> u32 {
    let block = e.call(NI_ALLOCATE, &args![0xb0u32]).u32();
    if block == 0 {
        return 0;
    }
    let one = 1.0f32.to_bits();
    typed_call!(
        FAMILY,
        0x00c2_8110,
        constructor(e, Ptr::new(block), one, 0, 0, Ptr::NULL, Ptr::NULL, one)
    )
    .addr()
}

// Typed from 00c28110
/// `NiPSysSphericalCollider::NiPSysSphericalCollider` (`RET 0x18`: bounce, spawn-on-collide,
/// die-on-collide, spawn modifier, collider object, radius): the collider constructor with the
/// first four words (the bounce quieted), the radius and its square 1.0, the collider object, the
/// vtable and the centre `NiPoint3::ZERO`; the radius argument replaces the radius unless it is
/// below 0 or a NaN (the square stays 1.0); both kept transforms are the identity with every
/// translation component and the scale -FLT_MAX. Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn constructor(
    e: &mut Engine,
    this: Ptr,
    bounce: u32,
    spawn_on_collide: u32,
    die_on_collide: u32,
    spawn_modifier: Ptr,
    collider_object: Ptr,
    radius: u32,
) -> Ptr {
    let t = this.addr();
    let bounce = super::data::quiet(bounce);
    e.call(
        COLLIDER_CONSTRUCTOR,
        &args![
            this,
            bounce,
            spawn_on_collide,
            die_on_collide,
            spawn_modifier
        ],
    );
    let one = 1.0f32.to_bits();
    e.mem.set_u32(t + RADIUS, one);
    e.mem.set_u32(t + RADIUS_SQUARED, one);
    e.mem.set_u32(t + COLLIDER_OBJECT, collider_object.addr());
    e.mem.set_u32(t, VTABLE);
    copy_words(e, t + POSITION, POINT_ZERO, 3);
    let wanted = f32::from_bits(radius);
    if !(wanted < 0.0 || wanted.is_nan()) {
        e.mem.set_u32(t + RADIUS, super::data::quiet(radius));
    }
    let none = super::data::quiet(e.global::<u32>(NO_VALUE_FLOAT));
    for off in [0xa0, 0x6c, 0xa4, 0x70, 0xa8, 0x74] {
        e.mem.set_u32(t + off, none);
    }
    copy_words(e, t + LAST_SYSTEM_TRANSFORM, IDENTITY_MATRIX, 9);
    e.mem.set_u32(t + 0xac, none);
    e.mem.set_u32(t + 0x78, none);
    copy_words(e, t + LAST_COLLIDER_TRANSFORM, t + LAST_SYSTEM_TRANSFORM, 9);
    this
}

// Typed from 00c28200
/// `NiPSysSphericalCollider::_scalar_deleting_destructor_`: the next collider released (not
/// cleared), the base destructor, then the sized delete of 0xb0 bytes with bit 0 of `flags`.
/// Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let next = e.mem.u32(this.addr() + NEXT);
    if next != 0 && e.call(INTERLOCKED_DECREMENT, &args![next + 4]).u32() == 0 {
        e.vcall(next, 4, &args![]);
    }
    e.call(OBJECT_DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xb0u32]);
    }
    this
}

// Typed from 00c28250
/// `NiPSysSphericalCollider::CreateClone`: a default-constructed collider (null when the
/// allocation fails, then used anyway as the exe does), the collider members copied and the radius
/// copied (quieted). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let clone = new_default(e);
    e.call(COLLIDER_COPY_MEMBERS, &args![this, clone, process]);
    let radius = super::data::quiet(e.mem.u32(this.addr() + RADIUS));
    e.mem.set_u32(clone.wrapping_add(RADIUS), radius);
    Ptr::new(clone)
}

// Typed from 00c282a0
/// The class's creation function: a default-constructed collider (bounce and radius 1.0), or null
/// when the allocation fails.
pub fn factory(e: &mut Engine) -> Ptr {
    Ptr::new(new_default(e))
}

// Typed from 00c282d0
/// `NiPSysSphericalCollider::GetViewerStrings`: the collider strings, the class name, "Collider
/// Object" with the object's name (its fixed string at +8, or "None"), and "Radius" with the
/// radius (quieted).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(COLLIDER_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let object = e.mem.u32(this.addr() + COLLIDER_OBJECT);
    let name = if object != 0 {
        e.mem.u32(object + OBJECT_NAME)
    } else {
        NONE_NAME
    };
    let text = e
        .call(
            NI_GET_VIEWER_STRING_TEXT,
            &args![COLLIDER_OBJECT_NAME, name],
        )
        .u32();
    push_viewer_string(e, strings, text);
    let radius = super::data::quiet(e.mem.u32(this.addr() + RADIUS));
    let text = e
        .call(NI_GET_VIEWER_STRING_FLOAT, &args![RADIUS_NAME, radius])
        .u32();
    push_viewer_string(e, strings, text);
}
