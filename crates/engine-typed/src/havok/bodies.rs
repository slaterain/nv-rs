//! The bodies' accessors the step, the actors and the scene read for every moving body each frame:
//! `bhkRigidBody`'s position, rotation and centre of mass getters (a `bhkRigidBody` holds its Havok
//! `hkpRigidBody` at +8: position +0x120, world centre of mass +0x140, rotation +0x160, local
//! centre of mass +0x170), `hkpMotion`'s velocity setters, the keyframed body's word,
//! `bhkWorldObject::GethkWorld`, the character proxy's phantom, `hkpEntity::activate` and the
//! reference-counted pointer's assignment.

use engine_core::ptr::Ptr;
use engine_core::{args, sync_direct, Engine};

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
