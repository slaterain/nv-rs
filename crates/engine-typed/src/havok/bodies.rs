//! The bodies' accessors the step, the actors and the scene read for every moving body each frame:
//! `bhkRigidBody`'s position, rotation and centre of mass getters (a `bhkRigidBody` holds its Havok
//! `hkpRigidBody` at +8: position +0x120, world centre of mass +0x140, rotation +0x160, local
//! centre of mass +0x170), `hkpMotion`'s velocity setters, the keyframed body's word,
//! `bhkWorldObject::GethkWorld`, the character proxy's phantom, `hkpEntity::activate` and the
//! reference-counted pointer's assignment.

use super::maths::{self, Vec4};
use super::{keyframe, FAMILY};
use crate::animation;
use engine_core::ptr::Ptr;
use engine_core::{args, sync_direct, typed_call, Engine};

/// The shared zero vector (`01267e30`) and the default rotation (`012683b0`) a body without a Havok
/// body answers.
const NO_POSITION: u32 = 0x0126_7e30;
const NO_ROTATION: u32 = 0x0126_83b0;

/// The 16 bytes at `offset` of the Havok body (or at `fallback` without one, or without `this`)
/// copied to `out`, which it answers.
fn copy(e: &mut Engine, this: Ptr, offset: u32, out: Ptr, fallback: u32) -> Ptr {
    let body = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr().wrapping_add(8))
    };
    let from = if body == 0 {
        fallback
    } else {
        body.wrapping_add(offset)
    };
    for word in 0..4u32 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(out.addr().wrapping_add(4 * word), value);
    }
    out
}

// Typed from 00c8d0f0
/// `bhkRigidBody::GetPosition` (Xbox PDB's `_ov2`; `thiscall(this, &out)`): the Havok body's
/// position (+0x120), or the zero vector at `01267e30` without one, copied to `out`; answers `out`.
pub fn position(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x120, out, NO_POSITION)
}

// Typed from 00c8d130
/// `bhkRigidBody::GetRotation` (Xbox PDB's `_ov2`; `thiscall(this, &out)`): the Havok body's
/// rotation (+0x160), or the default rotation at `012683b0` without one, copied to `out`; answers
/// `out`.
pub fn rotation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x160, out, NO_ROTATION)
}

// Typed from 00c8d200
/// `bhkRigidBody::GetCenterOfMassLocal` (Xbox PDB; `thiscall(this, &out)`): the Havok body's local
/// centre of mass (+0x170), or the zero vector at `01267e30` without one, copied to `out`; answers
/// `out`.
pub fn centre_of_mass_local(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x170, out, NO_POSITION)
}

// Typed from 00c8d240
/// `bhkRigidBody::GetCenterOfMassInWorld` (Xbox PDB; `thiscall(this, &out)`): the Havok body's world
/// centre of mass (+0x140), or the zero vector at `01267e30` without one, copied to `out`; answers
/// `out`.
pub fn centre_of_mass_in_world(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    copy(e, this, 0x140, out, NO_POSITION)
}

// Typed from 00cb32a0
/// `bhkRigidBodyT::GetCenterOfMassInWorld` (Xbox PDB; `thiscall(this, &out)`): `bhkRigidBody`'s
/// ([`centre_of_mass_in_world`], also for a null `this`), less, with a Havok body (+8), the local
/// translation (+0x30) turned by the body's rotation (+0xf0; `hkVector4::setMul3` into a 16-byte
/// local). Answers `out`. (The exe's stack cookie only guards that local.)
pub fn rigid_t_centre_in_world(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00c8_d240, centre_of_mass_in_world(e, this, out));
    if this.is_null() {
        return out;
    }
    let body = e.mem.u32(this.addr().wrapping_add(8));
    if body == 0 {
        return out;
    }
    e.with_stack(0x10, |e, moved| {
        let rotation = Ptr::new(body.wrapping_add(0xf0));
        let offset = Ptr::new(this.addr().wrapping_add(0x30));
        typed_call!(
            FAMILY,
            0x00c7_f750,
            maths::set_mul3(e, moved, rotation, offset)
        );
        let centre = maths::load(e, out.addr());
        let turned = maths::load(e, moved.addr());
        let less: Vec4 = std::array::from_fn(|l| centre[l] - turned[l]);
        maths::store(e, out.addr(), less);
    });
    out
}

/// The 16 bytes at `from` copied to `to`.
fn copy_vector(e: &mut Engine, to: u32, from: u32) {
    for word in 0..4u32 {
        let value = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), value);
    }
}

// Typed from 00c864b0
/// `hkpMotion::setLinearVelocity` (Xbox PDB; `thiscall(this, &velocity)`): the vector copied to
/// `m_linearVelocity` (+0xD0).
pub fn set_linear_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    copy_vector(e, this.addr().wrapping_add(0xd0), velocity.addr());
}

// Typed from 00c864d0
/// `hkpMotion::setAngularVelocity` (Xbox PDB; `thiscall(this, &velocity)`): the vector copied to
/// `m_angularVelocity` (+0xE0).
pub fn set_angular_velocity(e: &mut Engine, this: Ptr, velocity: Ptr) {
    copy_vector(e, this.addr().wrapping_add(0xe0), velocity.addr());
}

// Typed from 00ca86c0
/// The keyframed body's word (no map name; `thiscall`): the word at +0x1F8 of an `hkpRigidBody`
/// whose motion type (+0xE8) is 4 or 5 (keyframed or fixed), else 0.
pub fn keyframed_word(e: &mut Engine, this: Ptr) -> u32 {
    let body = this.addr();
    match e.mem.u8(body.wrapping_add(0xe8)) {
        4 | 5 => e.mem.u32(body.wrapping_add(0x1f8)),
        _ => 0,
    }
}

// Typed from 00c87a40
/// `bhkWorldObject::GethkWorld` (Xbox PDB; `thiscall`): the Havok object's (+8) world (its +8), 0
/// without a Havok object.
pub fn world_of(e: &mut Engine, this: Ptr) -> u32 {
    let object = e.mem.u32(this.addr().wrapping_add(8));
    if object == 0 {
        0
    } else {
        e.mem.u32(object.wrapping_add(8))
    }
}

// Typed from 00cac980
/// The character proxy's `m_shapePhantom` (+0x30; no map name, `thiscall`).
pub fn proxy_phantom(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x30))
}

/// `hkpSimulationIsland::activate`'s world operation (`00cb5500`, cdecl `(world, island)`) and
/// `hkpMotion`'s deactivation flags setter (`00c90ed0`, `thiscall(motion, three bytes)`).
const ACTIVATE_ISLAND: u32 = 0x00cb_5500;
const SET_DEACTIVATION_FLAGS: u32 = 0x00c9_0ed0;

// Typed from 00c9c1d0
/// `hkpEntity::activate` (Xbox PDB; `thiscall`): an entity whose island (+0xCC) is not already
/// active (bits 2 and 3 of its byte +0x26 clear), whose motion type (+0xE8) is not 5 (fixed) and
/// which has a world (+8) clears the words +0xEA and +0xEC, activates the island (`00cb5500`) and
/// hands the world's three bytes +0x305 to +0x307 (read after the call) to its motion (+0xE0).
pub fn activate(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let island = e.mem.u32(me.wrapping_add(0xcc));
    if island != 0 && (e.mem.u8(island.wrapping_add(0x26)) >> 2) & 3 != 0 {
        return;
    }
    if e.mem.u8(me.wrapping_add(0xe8)) == 5 {
        return;
    }
    let world = e.mem.u32(me.wrapping_add(8));
    if world == 0 {
        return;
    }
    e.mem.set_u16(me.wrapping_add(0xea), 0);
    e.mem.set_u16(me.wrapping_add(0xec), 0);
    e.call(ACTIVATE_ISLAND, &args![world, island]);
    let world = e.mem.u32(me.wrapping_add(8));
    let [first, second, third] =
        [0x305u32, 0x306, 0x307].map(|at| u32::from(e.mem.u8(world.wrapping_add(at))));
    e.call(
        SET_DEACTIVATION_FLAGS,
        &args![me.wrapping_add(0xe0), first, second, third],
    );
}

// Typed from 00c663d0
/// `hkRefPtr`'s assignment (no map name; `thiscall(this, &source)`): unless `this` already holds
/// the source's word, the old object loses a reference (`InterlockedDecrement` of its +4; at zero
/// its deleting destructor, slot +4), then the source's word (read again after the release) is
/// stored and gains one. Answers `this`.
pub fn ref_assign(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let old = e.mem.u32(this.addr());
    if old == e.mem.u32(source.addr()) {
        return this;
    }
    if old != 0 && sync_direct::interlocked_decrement(e, old.wrapping_add(4)) == 0 {
        e.vcall(old, 4, &[]);
    }
    let new = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr(), new);
    if new != 0 {
        sync_direct::interlocked_increment(e, new.wrapping_add(4));
    }
    this
}

/// The constant vector of four -0.5 (`010c71e0`) the offset's turn adds to `w * w`.
const MINUS_HALF: u32 = 0x010c_71e0;

// Typed from 00cb3200
/// `bhkRigidBodyT::GetRotation` (Xbox PDB; `thiscall(this, &out)`): the body's rotation
/// (`bhkRigidBody`'s, `00c8d130`) times the inverse of the local rotation (+0x20, `00c74ac0`), into
/// `out`; answers `out`.
pub fn rigid_t_rotation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    e.with_stack(0x10, |e, body_rotation| {
        typed_call!(FAMILY, 0x00c8_d130, rotation(e, this, body_rotation));
        let local = this.byte_add(0x20);
        typed_call!(
            animation::FAMILY,
            0x00c7_4ac0,
            animation::bhk_blend::relative_rotation(e, out, body_rotation, local)
        );
    });
    out
}

// Typed from 00cb3370
/// `bhkRigidBodyT::GetPosition` (Xbox PDB; `thiscall(this, &out)`): without `this` or a Havok body
/// the zero vector (`01267e30`); otherwise the body's position (`00c8d0f0`) less the local offset
/// (+0x30) turned by the rotation (slot 0xD8): `2 * (cross(q.xyz, o) * w + (w * w - 0.5) * o +
/// dot(o, q) * q)`. Answers `out`.
pub fn rigid_t_position(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    if this.is_null() || e.mem.u32(me.wrapping_add(8)) == 0 {
        copy_vector(e, out.addr(), NO_POSITION);
        return out;
    }
    let half = e.with_stack(0x10, |e, rotation| {
        keyframe::body_rotation(e, me, rotation.addr());
        let q = maths::load(e, rotation.addr());
        let o = maths::load(e, me.wrapping_add(0x30));
        let bias = maths::load(e, MINUS_HALF);
        let m = |a: Vec4, b: Vec4| -> Vec4 { std::array::from_fn(|i| a[i] * b[i]) };
        let s = |a: Vec4, b: Vec4| -> Vec4 { std::array::from_fn(|i| a[i] + b[i]) };
        let product = m(o, q);
        let dot = product[2] + (product[1] + product[0]);
        let backward = m([o[1], o[2], o[0], o[3]], [q[2], q[0], q[1], q[3]]);
        let forward = m([o[2], o[0], o[1], o[3]], [q[1], q[2], q[0], q[3]]);
        let w = [q[3]; 4];
        let cross = m(std::array::from_fn(|i| forward[i] - backward[i]), w);
        let along = m(s(m(w, w), bias), o);
        s(cross, s(along, m([dot; 4], q)))
    });
    typed_call!(FAMILY, 0x00c8_d0f0, position(e, this, out));
    let at = maths::load(e, out.addr());
    maths::store(
        e,
        out.addr(),
        std::array::from_fn(|i| at[i] - (half[i] + half[i])),
    );
    out
}

// Typed from 00c6d840
/// `hkpWorldObject::getProperty` (Xbox PDB; `thiscall(this, &out, key, unused)`): the 8-byte value
/// of the first property with `key` (+0x78 the 16-byte entries: key, pad, value; +0x7C their
/// count), or zeros, at `out`; answers `out`.
pub fn get_property(e: &mut Engine, this: Ptr, out: Ptr, key: u32, _unused: u32) -> Ptr {
    let me = this.addr();
    let count = e.mem.i32(me.wrapping_add(0x7c));
    let data = e.mem.u32(me.wrapping_add(0x78));
    let found = (0..count.max(0) as u32)
        .map(|index| data.wrapping_add(index << 4))
        .find(|entry| e.mem.u32(*entry) == key);
    let (low, high) = match found {
        Some(entry) => (e.mem.u32(entry + 8), e.mem.u32(entry + 0xc)),
        None => (0, 0),
    };
    e.mem.set_u32(out.addr().wrapping_add(4), high);
    e.mem.set_u32(out.addr(), low);
    out
}

// Typed from 00c85ef0
/// `bhkWorldObject::GetProperty` (map name; cdecl `(&out, object, key)`): the low word of the
/// Havok object's property `key` (`00c6d840`), 0 without an object, stored at `out` as a signed
/// 64-bit value; answers `out`.
pub fn world_object_property(e: &mut Engine, out: Ptr, object: u32, key: u32) -> Ptr {
    let value = if object == 0 {
        0
    } else {
        e.with_stack(8, |e, pair| {
            let property = typed_call!(
                FAMILY,
                0x00c6_d840,
                get_property(e, Ptr::new(object), pair, key, 0)
            );
            e.mem.u32(property.addr())
        })
    };
    e.mem.set_u32(out.addr(), value);
    e.mem
        .set_u32(out.addr().wrapping_add(4), ((value as i32) >> 31) as u32);
    out
}

// Typed from 00cac0f0
/// `bhkCharacterProxy::GethkWorld` (Xbox PDB; `thiscall`): the world (+8) of the Havok proxy's
/// (+8) shape phantom (`00cac980`), 0 without either.
pub fn proxy_world(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = e.mem.u32(this.addr().wrapping_add(8));
    if proxy == 0 {
        return 0;
    }
    let phantom = typed_call!(FAMILY, 0x00ca_c980, proxy_phantom(e, Ptr::new(proxy)));
    if phantom == 0 {
        0
    } else {
        e.mem.u32(phantom.wrapping_add(8))
    }
}

// Typed from 00cac110
/// `bhkCharacterProxy::UnMarkWrite` (Xbox PDB; `thiscall`): the object's slot 0x98, its answer.
pub fn un_mark_write(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), 0x98, &[]).u32()
}

// Typed from 00cfcc20
/// Deletes an object (no map name; `thiscall`): its deleting destructor (slot 0) with 1, unless
/// `this` is null.
pub fn release(e: &mut Engine, this: Ptr) {
    if !this.is_null() {
        e.vcall(this.addr(), 0, &args![1u32]);
    }
}

// Typed from 00621270
/// The flags word (+4) of a caster's record, masked (no map name; `thiscall(this, mask)`).
pub fn flags_masked(e: &mut Engine, this: u32, mask: u32) -> u32 {
    e.mem.u32(this.wrapping_add(4)) & mask
}

// Typed from 00626870
/// Empties a list's count (no map name; `fastcall`): the loop over its entries that `00626790`
/// makes has an empty body, so only the count (+4) is cleared.
pub fn clear_count(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
}

// Typed from 00626790
/// A loop over `count` entries with an empty body (no map name; cdecl `(unused, count)`): does
/// nothing.
pub fn empty_loop(_e: &mut Engine, _unused: u32, _count: i32) {}
