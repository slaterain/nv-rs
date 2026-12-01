//! The downward update pass of the classes beside `NiNode`: a plain object (a geometry, a light),
//! the fade node's slot, the particle system, and the update's entry; and the slot dispatch the
//! typed passes use for a child, so a child of a common class is a Rust call.

use super::{classes, passes, trees, FAMILY};
use crate::culling::layout::{NiAVObject, NiGeometry, NiNode};
use crate::{culling, dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The update data's flags: run the controllers (+4), skip the particle systems (+5), and the
/// byte a skipped particle system sets (+6).
const DATA_CONTROLLERS: u32 = 4;
const DATA_SKIP_PARTICLES: u32 = 5;
const DATA_PARTICLES_SKIPPED: u32 = 6;
/// Vtable slots: `UpdateDownwardPass` (+0xa4), `UpdateWorldData` (+0xb8), `UpdateWorldBound`
/// (+0xbc); and the slot the update's entry calls on the object at +0x18 (+0xfc).
const SLOT_UPDATE_DOWNWARD: u32 = 0xa4;
const SLOT_UPDATE_WORLD_DATA: u32 = 0xb8;
const SLOT_UPDATE_WORLD_BOUND: u32 = 0xbc;
const SLOT_AFTER_UPDATE: u32 = 0xfc;
/// `UpdateSelectedDownwardPass` (+0xa8), `UpdateRigidDownwardPass` (+0xac),
/// `UpdateTransformAndBounds` (+0xc0) and `UpdateUpwardPass` (+0xfc, the slot the entry calls).
const SLOT_UPDATE_SELECTED: u32 = 0xa8;
const SLOT_UPDATE_RIGID: u32 = 0xac;
const SLOT_TRANSFORM_AND_BOUNDS: u32 = 0xc0;
const SLOT_UPDATE_UPWARD: u32 = SLOT_AFTER_UPDATE;

/// `UpdateWorldData` (vtable +0xb8) of `object` with the update data: `NiAVObject`'s (`00a68c60`),
/// the particle system's (`00c1add0`) or the point, directional or spot light's (`00a7d7a0`,
/// `00a75cb0`, `00a94d90`) directly when the slot holds it.
pub(crate) fn world_data(e: &mut Engine, object: Ptr<NiAVObject>, data: u32) {
    match slot_target(e, object.addr(), SLOT_UPDATE_WORLD_DATA) {
        0x00a6_8c60 => typed_call!(
            culling::FAMILY,
            0x00a6_8c60,
            culling::update::update_world_data(e, object, data)
        ),
        0x00c1_add0 => typed_call!(
            FAMILY,
            0x00c1_add0,
            classes::particles_world_data(e, object, data)
        ),
        0x00a7_d7a0 => typed_call!(
            FAMILY,
            0x00a7_d7a0,
            classes::point_light_world_data(e, object, data)
        ),
        0x00a7_5cb0 => typed_call!(
            FAMILY,
            0x00a7_5cb0,
            classes::directional_light_world_data(e, object, data)
        ),
        0x00a9_4d90 => typed_call!(
            FAMILY,
            0x00a9_4d90,
            classes::spot_light_world_data(e, object, data)
        ),
        _ => {
            e.vcall(object.addr(), SLOT_UPDATE_WORLD_DATA, &args![data]);
        }
    }
}

/// `UpdateWorldBound` (vtable +0xbc) of `object`: `NiGeometry`'s (`00a80710`), the particle
/// system's (`00c1af60`) or the multi-bound node's (`00c47250`) directly when the slot holds it.
pub(super) fn world_bound(e: &mut Engine, object: Ptr<NiAVObject>) {
    match slot_target(e, object.addr(), SLOT_UPDATE_WORLD_BOUND) {
        0x00a8_0710 => typed_call!(
            culling::FAMILY,
            0x00a8_0710,
            culling::update::geometry_update_world_bound(e, object.cast::<NiGeometry>())
        ),
        0x00c1_af60 => typed_call!(
            FAMILY,
            0x00c1_af60,
            classes::particles_world_bound(e, object)
        ),
        0x00c4_7250 => typed_call!(
            FAMILY,
            0x00c4_7250,
            classes::multi_bound_world_bound(e, object.cast::<NiNode>())
        ),
        _ => {
            e.vcall(object.addr(), SLOT_UPDATE_WORLD_BOUND, &args![]);
        }
    }
}

/// `UpdateDownwardPass` (vtable +0xa4) of `object` with the update data and the flags: the typed
/// pass of the classes whose slot holds one (`NiNode` 00a5dd70, the fade node 00b4ded0, a plain
/// object 00a59f90, the particle system 00c1ad90, the master particle system 00c5e350, the
/// multi-bound node 00c3a5b0, the temporary node manager 00c44e40, the tree node 0066bf80) as a
/// Rust call, any other through the vtable.
pub fn downward(e: &mut Engine, object: u32, data: u32, flags: u32) {
    // An actor's walk for the parallel bone pass: what must run on main is logged there instead.
    if crate::process::bones::walking() && crate::process::bones::logs_subtree(e, object, flags) {
        return;
    }
    downward_slot(e, object, data, flags);
}

/// [`downward`] without the bone pass's check: the slot answered as the vtable would (for a caller
/// that names the slot itself, such as the attach update).
pub(super) fn downward_slot(e: &mut Engine, object: u32, data: u32, flags: u32) {
    match slot_target(e, object, SLOT_UPDATE_DOWNWARD) {
        0x00a5_dd70 => typed_call!(
            dispatch::FAMILY,
            0x00a5_dd70,
            dispatch::scene::update_downward(e, Ptr::new(object), data, flags)
        ),
        0x00a5_9f90 => typed_call!(
            FAMILY,
            0x00a5_9f90,
            object_update_downward(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00b4_ded0 => typed_call!(
            FAMILY,
            0x00b4_ded0,
            fade_update_downward(e, Ptr::new(object), data, flags)
        ),
        0x00c1_ad90 => typed_call!(
            FAMILY,
            0x00c1_ad90,
            particles_update_downward(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00a7_dae0 => typed_call!(
            FAMILY,
            0x00a7_dae0,
            passes::billboard_update_downward(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c5_e350 => typed_call!(
            FAMILY,
            0x00c5_e350,
            super::master::update_downward(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c3_a5b0 => typed_call!(
            FAMILY,
            0x00c3_a5b0,
            classes::multi_bound_update_downward(e, Ptr::new(object), data, flags)
        ),
        0x00c4_4e40 => typed_call!(
            FAMILY,
            0x00c4_4e40,
            classes::temp_update_downward(e, Ptr::new(object), data, flags)
        ),
        0x0066_bf80 => typed_call!(
            FAMILY,
            0x0066_bf80,
            trees::update_downward(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        _ => {
            e.vcall(object, SLOT_UPDATE_DOWNWARD, &args![data, flags]);
        }
    }
}

/// `UpdateSelectedDownwardPass` (vtable +0xa8) of `object` with the update data and the flags: the
/// typed pass of the classes whose slot holds one (`NiNode` 00a5ded0, a plain object 00a59fd0, the
/// billboard node 00a7da80, the fade node 00b4ea20, the master particle system 00c5e3d0, the
/// particle system 00c1af20, the temporary node manager 00c44e70, the tree node 0066c070) as a Rust
/// call, any other through the vtable.
pub fn selected(e: &mut Engine, object: u32, data: u32, flags: u32) {
    match slot_target(e, object, SLOT_UPDATE_SELECTED) {
        0x00a5_ded0 => typed_call!(
            dispatch::FAMILY,
            0x00a5_ded0,
            dispatch::scene::update_selected_downward(e, Ptr::new(object), data, flags)
        ),
        0x00a5_9fd0 => typed_call!(
            FAMILY,
            0x00a5_9fd0,
            passes::object_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00a7_da80 => typed_call!(
            FAMILY,
            0x00a7_da80,
            passes::billboard_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00b4_ea20 => typed_call!(
            FAMILY,
            0x00b4_ea20,
            passes::fade_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c5_e3d0 => typed_call!(
            FAMILY,
            0x00c5_e3d0,
            super::master::update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c1_af20 => typed_call!(
            FAMILY,
            0x00c1_af20,
            classes::particles_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c4_4e70 => typed_call!(
            FAMILY,
            0x00c4_4e70,
            classes::temp_update_selected(e, Ptr::new(object), data, flags)
        ),
        0x0066_c070 => typed_call!(
            FAMILY,
            0x0066_c070,
            trees::update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        _ => {
            e.vcall(object, SLOT_UPDATE_SELECTED, &args![data, flags]);
        }
    }
}

/// `UpdateRigidDownwardPass` (vtable +0xac) of `object` with the update data and the flags:
/// `NiNode`'s (00a5e1f0), a plain object's (00a59fd0), the billboard node's (00a7dab0), the
/// master particle system's (00c5e450), the temporary node manager's (00c44ea0) or the particle
/// system's (its selected pass 00c1af20, which both its vtables hold here too) as a Rust call, any
/// other through the vtable.
pub fn rigid(e: &mut Engine, object: u32, data: u32, flags: u32) {
    match slot_target(e, object, SLOT_UPDATE_RIGID) {
        0x00a5_e1f0 => typed_call!(
            FAMILY,
            0x00a5_e1f0,
            passes::node_update_rigid(e, Ptr::new(object), data, flags)
        ),
        0x00a5_9fd0 => typed_call!(
            FAMILY,
            0x00a5_9fd0,
            passes::object_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00a7_dab0 => typed_call!(
            FAMILY,
            0x00a7_dab0,
            passes::billboard_update_rigid(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c5_e450 => typed_call!(
            FAMILY,
            0x00c5_e450,
            super::master::update_rigid(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        0x00c4_4ea0 => typed_call!(
            FAMILY,
            0x00c4_4ea0,
            classes::temp_update_rigid(e, Ptr::new(object), data, flags)
        ),
        0x00c1_af20 => typed_call!(
            FAMILY,
            0x00c1_af20,
            classes::particles_update_selected(e, Ptr::new(object), Ptr::new(data), flags)
        ),
        _ => {
            e.vcall(object, SLOT_UPDATE_RIGID, &args![data, flags]);
        }
    }
}

/// `UpdateTransformAndBounds` (vtable +0xc0) of `object` with the update data: `NiNode`'s
/// (00a5e0b0) or a plain object's (00a59d80) as a Rust call, any other through the vtable.
pub fn transform_and_bounds(e: &mut Engine, object: u32, data: u32) {
    match slot_target(e, object, SLOT_TRANSFORM_AND_BOUNDS) {
        0x00a5_e0b0 => typed_call!(
            dispatch::FAMILY,
            0x00a5_e0b0,
            dispatch::scene::update_transform_and_bounds(e, Ptr::new(object), data)
        ),
        0x00a5_9d80 => typed_call!(
            FAMILY,
            0x00a5_9d80,
            passes::object_transform_and_bounds(e, Ptr::new(object), Ptr::new(data))
        ),
        _ => {
            e.vcall(object, SLOT_TRANSFORM_AND_BOUNDS, &args![data]);
        }
    }
}

/// `UpdateUpwardPass` (vtable +0xfc) of `object`: `NiNode`'s (00a5db30) or the multi-bound node's
/// (00c3a5e0) as a Rust call, any other through the vtable.
pub fn upward(e: &mut Engine, object: u32) {
    match slot_target(e, object, SLOT_UPDATE_UPWARD) {
        0x00a5_db30 => typed_call!(
            FAMILY,
            0x00a5_db30,
            passes::node_update_upward(e, Ptr::new(object))
        ),
        0x00c3_a5e0 => typed_call!(
            FAMILY,
            0x00c3_a5e0,
            classes::multi_bound_update_upward(e, Ptr::new(object))
        ),
        _ => {
            e.vcall(object, SLOT_UPDATE_UPWARD, &args![]);
        }
    }
}

// Typed from 00a59f90
/// `NiAVObject::UpdateDownwardPass` (`thiscall(this, data, flags)`): the object's controllers when
/// the data's byte +4 is set (`004eff50`, properties too), then its `UpdateWorldData` (+0xb8) with
/// the data and its `UpdateWorldBound` (+0xbc). The flags word is not read.
pub fn object_update_downward(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr, _flags: u32) {
    if e.mem.u8(data.addr() + DATA_CONTROLLERS) != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x004e_ff50,
            dispatch::scene::update_object_controllers(e, this, data, 1u8)
        );
    }
    world_data(e, this, data.addr());
    world_bound(e, this);
}

// Typed from 00b4ded0
/// The fade node's `UpdateDownwardPass` slot (`thiscall(this, data, flags)`): `NiNode`'s pass
/// (`00a5dd70`) with the same two words.
pub fn fade_update_downward(e: &mut Engine, this: Ptr<NiNode>, data: u32, flags: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00a5_dd70,
        dispatch::scene::update_downward(e, this, data, flags)
    );
}

// Typed from 00c1ad90
/// `NiParticleSystem::UpdateDownwardPass` (`thiscall(this, data, flags)`): with the data's byte +5
/// set only its byte +6 is set; otherwise the system's `UpdateWorldData` (+0xb8) with the data, then
/// `NiAVObject`'s pass (`00a59f90`) with both words.
pub fn particles_update_downward(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr, flags: u32) {
    let d = data.addr();
    if e.mem.u8(d + DATA_SKIP_PARTICLES) != 0 {
        e.mem.set_u8(d + DATA_PARTICLES_SKIPPED, 1);
        return;
    }
    world_data(e, this, d);
    typed_call!(
        FAMILY,
        0x00a5_9f90,
        object_update_downward(e, this, data, flags)
    );
}

// Typed from 00a59c60
/// The update's entry (`thiscall(this, data)`): `UpdateDownwardPass` (+0xa4) of `this` with the data
/// and 0, then, with an object at +0x18, that object's slot +0xfc.
pub fn update(e: &mut Engine, this: Ptr, data: u32) {
    downward(e, this.addr(), data, 0);
    let after = e.mem.u32(this.addr() + 0x18);
    if after != 0 {
        upward(e, after);
    }
}
