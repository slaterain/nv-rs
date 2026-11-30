//! The scene graph's other update passes, beside the downward pass of [`super::walk`]: the selected
//! and rigid passes and the transform-and-bounds pass of a plain object, `NiNode`'s rigid pass, its
//! upward pass and its controllers' pass, the billboard node's three passes, the fade node's selected
//! pass, the attach updates, and the controller helpers the passes ask (the transform and property
//! controller tests, the controller of a class, a property's controllers' update).
//!
//! Every pass reaches a child, a parent or a slot through the dispatch of [`super::walk`], so a child
//! of a class whose slot holds one of these is a Rust call.

use super::walk::{self, world_bound, world_data};
use super::FAMILY;
use crate::culling::layout::{NiAVObject, NiNode};
use crate::{culling, dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// An object's parent (`+0x18`), controller list (`+0xc`), property list (`+0x24`), flags (`+0x30`).
const PARENT: u32 = 0x18;
const CONTROLLERS: u32 = 0xc;
const PROPERTIES: u32 = 0x24;
const FLAGS: u32 = 0x30;
/// A controller's next (`+0x30`).
const CONTROLLER_NEXT: u32 = 0x30;
/// A node's child array: the element block (`+0xa0`) and the used size (`+0xa6`).
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// The update data's flags: run the controllers (+4), skip the particle systems (+5).
const DATA_CONTROLLERS: u32 = 4;
const DATA_SKIP_PARTICLES: u32 = 5;
/// The billboard node's flag word (`m_uFlags`, `+0xac`, 16 bits) and saved time (`+0xb0`).
const BILLBOARD_FLAGS: u32 = 0xac;
const BILLBOARD_TIME: u32 = 0xb0;
/// The fade node's `fTimeSinceUpdate` (`+0xc0`), and the byte that turns fading on (`011ad7b4`).
const FADE_TIME: u32 = 0xc0;
const FADE_ENABLED: u32 = 0x011a_d7b4;
/// What the fade node asks before it touches its first child's controller (`00c80090`), and the
/// class that controller is cast to (`00653290` with `011f36ac`).
const FADE_CHECK: u32 = 0x00c8_0090;
const FADE_CONTROLLER_RTTI: u32 = 0x011f_36ac;
/// Vtable slots: a controller's `IsTransformController` (+0x9c), `Update` (+0x94) and `GetRTTI`
/// (+8); an object's `UpdateControllers` (+0x8c), `UpdateWorldBound` (+0xbc) and a node's
/// `DetachChild` (+0xe8).
const SLOT_IS_TRANSFORM_CONTROLLER: u32 = 0x9c;
const SLOT_CONTROLLER_UPDATE: u32 = 0x94;
const SLOT_RTTI: u32 = 8;
const SLOT_UPDATE_CONTROLLERS: u32 = 0x8c;
const SLOT_UPDATE_WORLD_BOUND: u32 = 0xbc;
const SLOT_DETACH_CHILD: u32 = 0xe8;

#[inline(always)]
fn flags(e: &Engine, object: u32) -> u32 {
    e.mem.u32(object + FLAGS)
}

/// The node's children: the used size, read once, and each non-null child in order, the element
/// block read again for each (as the exe's loops do).
fn each_child(e: &mut Engine, node: u32, visit: &mut dyn FnMut(&mut Engine, u32)) {
    let count = u32::from(e.mem.u16(node + CHILDREN_SIZE));
    for index in 0..count {
        let base = e.mem.u32(node + CHILDREN_BASE);
        let child = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if child != 0 {
            visit(e, child);
        }
    }
}

/// The controllers' pass of `object` with the update data, properties too (`004eff50` with 1).
#[inline]
fn object_controllers(e: &mut Engine, object: u32, data: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x004e_ff50,
        dispatch::scene::update_object_controllers(e, Ptr::new(object), Ptr::new(data), 1u8)
    );
}

/// The controllers' pass with the data's byte +4 set to flag bit 3 (`SelUpdatePropControllers`)
/// for the call and put back after: what the selected and rigid passes begin with.
fn selected_controllers(e: &mut Engine, object: u32, data: u32) {
    let saved = e.mem.u8(data + DATA_CONTROLLERS);
    e.mem
        .set_u8(data + DATA_CONTROLLERS, ((flags(e, object) >> 3) & 1) as u8);
    object_controllers(e, object, data);
    e.mem.set_u8(data + DATA_CONTROLLERS, saved);
}

// Typed from 00a59d80
/// `NiAVObject::UpdateTransformAndBounds` (`thiscall(this, data)`): with flag bit 2
/// (`SelUpdateTransforms`), `UpdateWorldData` (+0xb8) with the data, then `UpdateWorldBound`
/// (+0xbc).
pub fn object_transform_and_bounds(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr) {
    if (flags(e, this.addr()) >> 2) & 1 != 0 {
        world_data(e, this, data.addr());
        world_bound(e, this);
    }
}

// Typed from 00a59fd0
/// `NiAVObject`'s selected and rigid downward pass (vtable +0xa8 and +0xac,
/// `thiscall(this, data, flags)`): the controllers with the data's byte +4 set to flag bit 3 for the
/// call; then, with flag bit 2 set and the data's byte +5 clear, `UpdateWorldData` and
/// `UpdateWorldBound`. The flags word is not read.
pub fn object_update_selected(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr, _flags: u32) {
    let (t, d) = (this.addr(), data.addr());
    selected_controllers(e, t, d);
    if (flags(e, t) >> 2) & 1 != 0 && e.mem.u8(d + DATA_SKIP_PARTICLES) == 0 {
        world_data(e, this, d);
        world_bound(e, this);
    }
}

// Typed from 00a5db30
/// `NiNode::UpdateUpwardPass` (`thiscall(this)`): the parent read first, the node's
/// `UpdateWorldBound` (+0xbc; `NiNode`'s `00a5e2d0` directly when the slot holds it), then the
/// parent's `UpdateUpwardPass` (+0xfc) when there is a parent.
pub fn node_update_upward(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let parent = e.mem.u32(t + PARENT);
    if slot_target(e, t, SLOT_UPDATE_WORLD_BOUND) == 0x00a5_e2d0 {
        typed_call!(
            culling::FAMILY,
            0x00a5_e2d0,
            culling::update::node_update_world_bound(e, this.cast::<NiNode>())
        );
    } else {
        e.vcall(t, SLOT_UPDATE_WORLD_BOUND, &args![]);
    }
    if parent != 0 {
        walk::upward(e, parent);
    }
}

// Typed from 00a5e1f0
/// `NiNode::UpdateRigidDownwardPass` (`thiscall(this, data, flags)`): the controllers with the
/// data's byte +4 set to flag bit 3 for the call; with flag bit 2, `UpdateWorldData` with the data;
/// flag bit 0 adds bit 0 to the flags passed on. Then each child with flag bit 1 set gets its
/// `UpdateRigidDownwardPass` (+0xac) with the data and those flags (the child count read once).
pub fn node_update_rigid(e: &mut Engine, this: Ptr<NiNode>, data: u32, update_flags: u32) {
    let t = this.addr();
    selected_controllers(e, t, data);
    if (flags(e, t) >> 2) & 1 != 0 {
        world_data(e, this.cast(), data);
    }
    let update_flags = update_flags | (flags(e, t) & 1);
    each_child(e, t, &mut |e, child| {
        if (flags(e, child) >> 1) & 1 != 0 {
            walk::rigid(e, child, data, update_flags);
        }
    });
}

/// A child's `UpdateControllers` (+0x8c): `NiNode`'s or `NiAVObject`'s directly when the slot holds
/// it, any other through the vtable.
fn child_controllers(e: &mut Engine, child: u32, data: u32) {
    match slot_target(e, child, SLOT_UPDATE_CONTROLLERS) {
        0x00a5_e280 => typed_call!(
            FAMILY,
            0x00a5_e280,
            node_update_controllers(e, Ptr::new(child), data)
        ),
        0x00a5_a030 => typed_call!(
            FAMILY,
            0x00a5_a030,
            object_update_controllers(e, Ptr::new(child), Ptr::new(data))
        ),
        _ => {
            e.vcall(child, SLOT_UPDATE_CONTROLLERS, &args![data]);
        }
    }
}

// Typed from 00a5e280
/// `NiNode::UpdateControllers` (`thiscall(this, data)`): the node's controllers, properties too
/// (`004eff50` with 1), then each child's `UpdateControllers` (+0x8c) (the child count read once).
pub fn node_update_controllers(e: &mut Engine, this: Ptr<NiNode>, data: u32) {
    let t = this.addr();
    object_controllers(e, t, data);
    each_child(e, t, &mut |e, child| child_controllers(e, child, data));
}

// Typed from 00a5a030
/// `NiAVObject::UpdateControllers` (`thiscall(this, data)`): the object's controllers, properties
/// too (`004eff50` with 1).
pub fn object_update_controllers(e: &mut Engine, this: Ptr<NiAVObject>, data: Ptr) {
    object_controllers(e, this.addr(), data.addr());
}

// Typed from 00a5a0e0
/// `NiAVObject::HasTransformController` (`thiscall(this)`): whether one of the controllers (along
/// `+0x30`) answers `IsTransformController` (+0x9c).
pub fn has_transform_controller(e: &mut Engine, this: Ptr<NiAVObject>) -> bool {
    let mut controller = e.mem.u32(this.addr() + CONTROLLERS);
    while controller != 0 {
        if e.vcall(controller, SLOT_IS_TRANSFORM_CONTROLLER, &args![])
            .bool()
        {
            return true;
        }
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
    false
}

// Typed from 00a5a110
/// `NiAVObject::HasPropertyController` (`thiscall(this)`): whether a property of the list (`+0x24`;
/// each item's next at +0, its property at +8) has a controller (`+0xc`).
pub fn has_property_controller(e: &mut Engine, this: Ptr<NiAVObject>) -> bool {
    let mut item = e.mem.u32(this.addr() + PROPERTIES);
    while item != 0 {
        let property = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if property != 0 && e.mem.u32(property + CONTROLLERS) != 0 {
            return true;
        }
    }
    false
}

// Typed from 00a5c570
/// `NiObjectNET::GetController` (`thiscall(this, rtti)`): the first controller (along `+0x30`)
/// whose class (`GetRTTI`, +8) is `rtti` or derives from it (each record's base at +4), or null.
pub fn get_controller(e: &mut Engine, this: Ptr, rtti: Ptr) -> Ptr {
    let wanted = rtti.addr();
    let mut controller = e.mem.u32(this.addr() + CONTROLLERS);
    while controller != 0 {
        let mut class = e.vcall(controller, SLOT_RTTI, &args![]).u32();
        while class != 0 {
            if class == wanted {
                return Ptr::new(controller);
            }
            class = e.mem.u32(class + 4);
        }
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
    Ptr::NULL
}

// Typed from 00a5d7c0
/// `NiProperty::Update` (`thiscall(this, data)`): each controller's `Update` (+0x94) with the
/// word, the particle system's update controller (`00c271c0`) and the animation family's controllers
/// directly when the slot holds them.
pub fn property_update(e: &mut Engine, this: Ptr, data: u32) {
    let mut controller = e.mem.u32(this.addr().wrapping_add(CONTROLLERS));
    while controller != 0 {
        let update = slot_target(e, controller, SLOT_CONTROLLER_UPDATE);
        if update == 0x00c2_71c0 {
            typed_call!(
                crate::particles::FAMILY,
                0x00c2_71c0,
                crate::particles::system::update_ctlr(e, Ptr::new(controller), Ptr::new(data))
            );
        } else if !crate::animation::controllers::update_known(e, controller, update, data) {
            e.vcall(controller, SLOT_CONTROLLER_UPDATE, &args![data]);
        }
        controller = e.mem.u32(controller.wrapping_add(CONTROLLER_NEXT));
    }
}

/// The billboard node's saved time (`+0xb0`): the update's time (the float at `data`) as the exe
/// moves it, through the x87 (a signalling NaN comes out quiet).
#[inline]
fn keep_time(e: &mut Engine, node: u32, data: u32) {
    let time = x87_quiet_bits(e.mem.u32(data));
    e.mem.set_u32(node + BILLBOARD_TIME, time);
}

/// The billboard node's `UpdateWorldBound` (+0xbc): its own (`00a7e630`, the culling family's)
/// directly when the slot holds it, any other through the vtable.
fn billboard_world_bound(e: &mut Engine, node: u32) {
    if slot_target(e, node, SLOT_UPDATE_WORLD_BOUND) == 0x00a7_e630 {
        typed_call!(
            culling::FAMILY,
            0x00a7_e630,
            culling::billboard::update_world_bound(e, Ptr::new(node))
        );
    } else {
        e.vcall(node, SLOT_UPDATE_WORLD_BOUND, &args![]);
    }
}

// Typed from 00a7da80
/// `NiBillboardNode::UpdateSelectedDownwardPass` (`thiscall(this, data, flags)`): the update's
/// time kept at `+0xb0`, `NiNode::UpdateSelectedDownwardPass` (`00a5ded0`) with both words, then
/// the node's `UpdateWorldBound` (+0xbc).
pub fn billboard_update_selected(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, update_flags: u32) {
    let t = this.addr();
    keep_time(e, t, data.addr());
    typed_call!(
        dispatch::FAMILY,
        0x00a5_ded0,
        dispatch::scene::update_selected_downward(e, this, data.addr(), update_flags)
    );
    billboard_world_bound(e, t);
}

// Typed from 00a7dae0
/// `NiBillboardNode::UpdateDownwardPass` (`thiscall(this, data, flags)`): the update's time kept at
/// `+0xb0`, the data's byte +4 copied into bit 3 of the node's flag word (`+0xac`), then
/// `NiNode::UpdateDownwardPass` (`00a5dd70`) with both words and the node's `UpdateWorldBound`.
pub fn billboard_update_downward(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, update_flags: u32) {
    let (t, d) = (this.addr(), data.addr());
    keep_time(e, t, d);
    let own = e.mem.u16(t + BILLBOARD_FLAGS);
    let own = if e.mem.u8(d + DATA_CONTROLLERS) != 0 {
        own | 8
    } else {
        own & 0xfff7
    };
    e.mem.set_u16(t + BILLBOARD_FLAGS, own);
    typed_call!(
        dispatch::FAMILY,
        0x00a5_dd70,
        dispatch::scene::update_downward(e, this, d, update_flags)
    );
    billboard_world_bound(e, t);
}

// Typed from 00a7dab0
/// `NiBillboardNode::UpdateRigidDownwardPass` (`thiscall(this, data, flags)`): the update's time
/// kept at `+0xb0`, `NiNode::UpdateRigidDownwardPass` (`00a5e1f0`) with both words, then the node's
/// `UpdateWorldBound`.
pub fn billboard_update_rigid(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, update_flags: u32) {
    let t = this.addr();
    keep_time(e, t, data.addr());
    typed_call!(
        FAMILY,
        0x00a5_e1f0,
        node_update_rigid(e, this, data.addr(), update_flags)
    );
    billboard_world_bound(e, t);
}

// Typed from 00b4ea20
/// The fade node's selected pass (vtable +0xa8, `thiscall(this, data, flags)`): with fading off
/// (the byte at `011ad7b4` clear), the update's time goes to `fTimeSinceUpdate` (through the x87),
/// and when it is above 0.0, `00c80090` answers false and the node has children, the first child's
/// controller (`+0xc`, when both are there) is cast to the class at `011f36ac` (`00653290`). Then
/// `NiNode::UpdateSelectedDownwardPass` with both words.
pub fn fade_update_selected(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, update_flags: u32) {
    let (t, d) = (this.addr(), data.addr());
    if e.mem.u8(FADE_ENABLED) == 0 {
        let time = e.mem.u32(d);
        e.mem.set_u32(t + FADE_TIME, x87_quiet_bits(time));
        // The exe's `FLDZ; FCOMP [time]`: only when 0.0 < the time (a NaN is not).
        if 0.0 < f32::from_bits(time)
            && e.call(FADE_CHECK, &args![t]).u8() == 0
            && e.mem.u16(t + CHILDREN_SIZE) != 0
        {
            let child = e.mem.u32(e.mem.u32(t + CHILDREN_BASE));
            if child != 0 {
                let controller = e.mem.u32(child.wrapping_add(CONTROLLERS));
                if controller != 0 {
                    typed_call!(
                        dispatch::FAMILY,
                        0x0065_3290,
                        dispatch::scene::cast(e, Ptr::new(controller), FADE_CONTROLLER_RTTI)
                    );
                }
            }
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x00a5_ded0,
        dispatch::scene::update_selected_downward(e, this, d, update_flags)
    );
}

// Typed from 00a59cc0
/// `NiAVObject::PreAttachUpdate` (`thiscall(this, parent, data)`): the parent set for an
/// `UpdateDownwardPass` (+0xa4) with the data and 0, then cleared again.
pub fn pre_attach_update(e: &mut Engine, this: Ptr<NiAVObject>, parent: Ptr, data: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t + PARENT, parent.addr());
    walk::downward_slot(e, t, data.addr(), 0);
    e.mem.set_u32(t + PARENT, 0);
}

// Typed from 00a59cf0
/// `NiAVObject::PostAttachUpdate` (`thiscall(this)`): the parent's `UpdateUpwardPass` (+0xfc; the
/// parent is not checked for null).
pub fn post_attach_update(e: &mut Engine, this: Ptr<NiAVObject>) {
    let parent = e.mem.u32(this.addr() + PARENT);
    walk::upward(e, parent);
}

// Typed from 00a59d00
/// `NiAVObject::AttachParent` (`thiscall(this, parent)`): the old parent, if any, detaches the
/// object (`DetachChild`, +0xe8), then the new parent is stored.
pub fn attach_parent(e: &mut Engine, this: Ptr<NiAVObject>, parent: Ptr) {
    let t = this.addr();
    let old = e.mem.u32(t + PARENT);
    if old != 0 {
        e.vcall(old, SLOT_DETACH_CHILD, &args![t]);
    }
    e.mem.set_u32(t + PARENT, parent.addr());
}
