//! What else the scene graph asks of an object and a node: the selective update flags the update
//! passes read (`NiAVObject`'s `00a5a450` and `NiNode`'s `00a5e440`), the world bound's block
//! (`00a59dc0`), the effects' attach update (`00a59db0`), the search by name (`00a59e20`,
//! `00a5e560`), the classes' `GetRTTI` (`00a5a420`, `00a5e9c0`) and their making and taking down:
//! `NiAVObject`'s constructor and destructor body (`00a5aa20`, `00a5a390`), `NiNode`'s constructor,
//! destructor body and deleting destructor (`00a5ecb0`, `00a5e930`, `00a5ece0`).
//!
//! The names are the pool's handles, compared as words. The memory manager's free, the sized delete,
//! the `NiObjectNET` base and the child array's own constructor and block free stay calls by
//! address. A child's flags pass (slot +0xa0) and search (slot +0x9c), and a node's detach by index
//! (slot +0xec), are Rust calls when the slot holds the body this family has.

use super::{children, passes, FAMILY};
use crate::culling::layout::NiTransform;
use crate::{dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, typed_call, Engine};

/// An object's controllers (+0xc), parent (+0x18), world bound block (+0x20), property list head
/// (+0x24) and flags (+0x30), the name handle (+8), the collision object (+0x1c); the local and
/// world transforms (+0x34, +0x68).
const NAME: u32 = 8;
const CONTROLLERS: u32 = 0xc;
const PARENT: u32 = 0x18;
const COLLISION: u32 = 0x1c;
const WORLD_BOUND: u32 = 0x20;
const PROPERTY_HEAD: u32 = 0x24;
const PROPERTY_TAIL: u32 = 0x28;
const PROPERTY_COUNT: u32 = 0x2c;
const FLAGS: u32 = 0x30;
const LOCAL_TRANSFORM: u32 = 0x34;
const WORLD_TRANSFORM: u32 = 0x68;
/// A controller's next (+0x30), a property's controllers (+0xc).
const CONTROLLER_NEXT: u32 = 0x30;
const PROPERTY_CONTROLLERS: u32 = 0xc;
/// The child array (+0x9c), its block (+0xa0) and used size (+0xa6).
const CHILDREN: u32 = 0x9c;
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// Flag bits: the bound is held (19).
const FLAG_BOUND: u32 = 0x0008_0000;
/// The classes' vtables and `NiRTTI` records.
const NI_AV_OBJECT_VTABLE: u32 = 0x0109_b00c;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const NI_NODE_VTABLE: u32 = 0x0109_b5ac;
const NI_NODE_RTTI: u32 = 0x011f_4428;
/// The child array's vtable while the node is taken down.
const CHILD_ARRAY_VTABLE_DOWN: u32 = 0x0101_fbcc;
/// The empty name's handle (`0109b220`).
const EMPTY_NAME: u32 = 0x0109_b220;
/// The memory manager (`011f6238`) and its `Deallocate` (`overridable.tsv`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
/// `NiObjectNET`'s constructor and destructor body, the property list's `RemoveAll`, the child
/// array's constructor (initial size, grow-by) and block free, the sized delete.
const NET_CONSTRUCT: u32 = 0x00a5_c200;
const NET_DESTRUCT: u32 = 0x00a5_c240;
const LIST_REMOVE_ALL: u32 = 0x004a_4650;
const CHILD_ARRAY_CONSTRUCT: u32 = 0x004a_ff00;
const CHILD_ARRAY_FREE: u32 = 0x004b_0220;
/// Slots: a controller's `IsTransformController` (+0x9c), an object's flags pass (+0xa0) and search
/// by name (+0x9c), a node's detach by index with the hand-back (+0xec).
const SLOT_IS_TRANSFORM_CONTROLLER: u32 = 0x9c;
const SLOT_SELECTIVE_FLAGS: u32 = 0xa0;
const SLOT_OBJECT_BY_NAME: u32 = 0x9c;
const SLOT_DETACH_CHILD_AT_OUT: u32 = 0xec;

/// One reference fewer to `object`; at zero its `DeleteThis` (slot +4).
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn flags(e: &Engine, object: u32) -> u32 {
    e.mem.u32(object + FLAGS)
}

fn set_flags(e: &mut Engine, object: u32, value: u32) {
    e.mem.set_u32(object + FLAGS, value);
}

/// The node's children, each non-null one in order, the used size and the block read again for each.
fn each_child(e: &mut Engine, node: u32, visit: &mut dyn FnMut(&mut Engine, u32) -> bool) {
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(node + CHILDREN_SIZE)) {
        let base = e.mem.u32(node + CHILDREN_BASE);
        let child = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if child != 0 && !visit(e, child) {
            return;
        }
        index += 1;
    }
}

// Typed from 00a59db0
/// `NiAVObject::PreAttachUpdateEffects` (`thiscall(this, word)`): the parent cleared; the word is
/// not read.
pub fn pre_attach_update_effects(e: &mut Engine, this: Ptr, _word: u32) {
    e.mem.set_u32(this.addr() + PARENT, 0);
}

// Typed from 00a59dc0
/// `NiAVObject::SetBound` (`thiscall(this, bound)`): the old bound block given back to the memory
/// manager, the new one stored, flag bit 19 set when it is not null and cleared otherwise.
pub fn set_bound(e: &mut Engine, this: Ptr, bound: Ptr) {
    let t = this.addr();
    let old = e.mem.u32(t + WORLD_BOUND);
    if old != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    }
    e.mem.set_u32(t + WORLD_BOUND, bound.addr());
    let value = flags(e, t);
    if bound.is_null() {
        set_flags(e, t, value & !FLAG_BOUND);
    } else {
        set_flags(e, t, value | FLAG_BOUND);
    }
}

// Typed from 00a5a450
/// `NiAVObject::SetSelectiveUpdateFlags` (`thiscall(this, selective, transforms, rigid)`): rigid when
/// no controller is a transform controller and flag bit 7 is clear (written at `rigid`); transforms
/// need updating when `transforms` is set or it is not rigid. A selective update (written at
/// `selective`, flag bit 1, bit 2 the transforms answer) when that holds, a property has a
/// controller or it has controllers. Bit 3 is the property controller answer; bit 4 is set.
pub fn object_selective_flags(
    e: &mut Engine,
    this: Ptr,
    selective: Ptr,
    transforms: bool,
    rigid: Ptr,
) {
    let t = this.addr();
    let mut controller = e.mem.u32(t + CONTROLLERS);
    let mut transform_controller = false;
    while controller != 0 {
        if e.vcall(controller, SLOT_IS_TRANSFORM_CONTROLLER, &args![])
            .bool()
        {
            transform_controller = true;
            break;
        }
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
    let is_rigid = !transform_controller && (flags(e, t) >> 7) & 1 == 0;
    e.mem.set_u8(rigid.addr(), u8::from(is_rigid));
    let transforms = transforms || !is_rigid;
    let mut item = e.mem.u32(t + PROPERTY_HEAD);
    let mut property_controllers = false;
    while item != 0 {
        let property = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if property != 0 && e.mem.u32(property + PROPERTY_CONTROLLERS) != 0 {
            property_controllers = true;
            break;
        }
    }
    if property_controllers || transforms || e.mem.u32(t + CONTROLLERS) != 0 {
        e.mem.set_u8(selective.addr(), 1);
        let value = flags(e, t) | 2;
        set_flags(e, t, if transforms { value | 4 } else { value & !4 });
    } else {
        e.mem.set_u8(selective.addr(), 0);
        set_flags(e, t, flags(e, t) & !6);
    }
    let value = flags(e, t);
    if property_controllers {
        set_flags(e, t, value | 0x18);
    } else {
        set_flags(e, t, (value & !8) | 0x10);
    }
}

/// `child`'s flags pass (slot +0xa0) with the three words.
fn child_selective_flags(e: &mut Engine, child: u32, selective: u32, transforms: u32, rigid: u32) {
    match slot_target(e, child, SLOT_SELECTIVE_FLAGS) {
        0x00a5_e440 => typed_call!(
            FAMILY,
            0x00a5_e440,
            node_selective_flags(e, Ptr::new(child), selective, transforms, rigid)
        ),
        0x00a5_a450 => typed_call!(
            FAMILY,
            0x00a5_a450,
            object_selective_flags(
                e,
                Ptr::new(child),
                Ptr::new(selective),
                transforms & 0xff != 0,
                Ptr::new(rigid)
            )
        ),
        0x00c1_b020 => typed_call!(
            FAMILY,
            0x00c1_b020,
            super::classes::particles_selective_flags(
                e,
                Ptr::new(child),
                Ptr::new(selective),
                Ptr::new(transforms),
                Ptr::new(rigid)
            )
        ),
        _ => {
            e.vcall(
                child,
                SLOT_SELECTIVE_FLAGS,
                &args![selective, transforms, rigid],
            );
        }
    }
}

// Typed from 00a5e440
/// `NiNode::SetSelectiveUpdateFlags` (`thiscall(this, selective, transforms, rigid)`): the word's low
/// byte set (when clear) from a transform controller (`00a5a0e0`) or flag bit 7; it is the first
/// answer, the rigid answer starts at 1. Each child's flags pass (slot +0xa0) gets a cleared byte,
/// the word and a byte set to 1: a set first byte sets the first answer, a clear second one clears
/// the rigid answer. Flag bit 1 from a property controller (`00a5a110`, which also sets the first
/// answer) or controllers, else the first answer; bit 2 from the word's byte, bit 3 from the property
/// controller, bit 4 from the rigid answer; a transform controller clears the rigid answer at the end.
pub fn node_selective_flags(
    e: &mut Engine,
    this: Ptr,
    selective: u32,
    transforms: u32,
    rigid: u32,
) {
    let t = this.addr();
    let has_transform = typed_call!(
        FAMILY,
        0x00a5_a0e0,
        passes::has_transform_controller(e, this.cast())
    );
    let mut transforms = transforms;
    if transforms & 0xff == 0 {
        transforms &= !0xff;
        if has_transform || (flags(e, t) >> 7) & 1 != 0 {
            transforms |= 1;
        }
    }
    e.mem.set_u8(selective, transforms.to_le_bytes()[0]);
    e.mem.set_u8(rigid, 1);
    e.with_stack(8, |e, frame| {
        // The first answer's slot (the argument's own) and the second byte.
        let child_selective = frame.addr();
        let child_rigid = child_selective + 4;
        e.mem.set_u32(child_selective, selective);
        each_child(e, t, &mut |e, child| {
            e.mem.set_u8(child_selective, 0);
            e.mem.set_u8(child_rigid, 1);
            child_selective_flags(e, child, child_selective, transforms, child_rigid);
            if e.mem.u8(child_selective) != 0 {
                e.mem.set_u8(selective, 1);
            }
            if e.mem.u8(child_rigid) == 0 {
                e.mem.set_u8(rigid, 0);
            }
            true
        });
    });
    let has_property = typed_call!(
        FAMILY,
        0x00a5_a110,
        passes::has_property_controller(e, this.cast())
    );
    let mut value = flags(e, t);
    if has_property || e.mem.u32(t + CONTROLLERS) != 0 {
        e.mem.set_u8(selective, 1);
        value |= 2;
    } else if e.mem.u8(selective) != 0 {
        value |= 2;
    } else {
        value &= !2;
    }
    set_flags(e, t, value);
    let mut value = flags(e, t);
    value = if transforms & 0xff != 0 {
        value | 4
    } else {
        value & !4
    };
    value = if has_property { value | 8 } else { value & !8 };
    value = if e.mem.u8(rigid) != 0 {
        value | 0x10
    } else {
        value & !0x10
    };
    set_flags(e, t, value);
    if has_transform {
        e.mem.set_u8(rigid, 0);
    }
}

// Typed from 00a59e20
/// `NiAVObject::GetObjectByName` (`thiscall(this, name)`): the object when its name handle is the
/// one at `name`; null for the empty name.
pub fn object_by_name(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let handle = e.mem.u32(name.addr());
    if handle == e.mem.u32(EMPTY_NAME) {
        return Ptr::NULL;
    }
    if e.mem.u32(this.addr() + NAME) == handle {
        this
    } else {
        Ptr::NULL
    }
}

// Typed from 00a5e560
/// `NiNode::GetObjectByName` (`thiscall(this, name)`): the node itself when `NiAVObject`'s search
/// (`00a59e20`) finds it, else the first child whose search (slot +0x9c) finds something; 0.
pub fn node_by_name(e: &mut Engine, this: Ptr, name: u32) -> u32 {
    let found = typed_call!(FAMILY, 0x00a5_9e20, object_by_name(e, this, Ptr::new(name)));
    if !found.is_null() {
        return found.addr();
    }
    let mut answer = 0;
    each_child(e, this.addr(), &mut |e, child| {
        answer = match slot_target(e, child, SLOT_OBJECT_BY_NAME) {
            0x00a5_e560 => typed_call!(FAMILY, 0x00a5_e560, node_by_name(e, Ptr::new(child), name)),
            0x00a5_9e20 => typed_call!(
                FAMILY,
                0x00a5_9e20,
                object_by_name(e, Ptr::new(child), Ptr::new(name))
            )
            .addr(),
            _ => e.vcall(child, SLOT_OBJECT_BY_NAME, &args![name]).u32(),
        };
        answer == 0
    });
    answer
}

// Typed from 00a5a420
/// `NiAVObject::GetRTTI`: the class's `NiRTTI` record.
pub fn object_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(NI_AV_OBJECT_RTTI)
}

// Typed from 00a5e9c0
/// `NiNode::GetRTTI`: the class's `NiRTTI` record.
pub fn node_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_NODE_RTTI)
}

// Typed from 00a5aa20
/// `NiAVObject::NiAVObject` (`thiscall(this)`): the `NiObjectNET` base (`00a5c200`), the vtable, no
/// collision object, an empty property list, no parent, flags 0, identity local and world
/// transforms (`00a86bf0`), no world bound, then flags with bit 4 clear and bits 1, 2, 3 and 19 set.
/// Answers `this`.
pub fn object_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.call(NET_CONSTRUCT, &args![this]);
    e.mem.set_u32(t, NI_AV_OBJECT_VTABLE);
    e.mem.set_u32(t + COLLISION, 0);
    e.mem.set_u32(t + PROPERTY_COUNT, 0);
    e.mem.set_u32(t + PROPERTY_HEAD, 0);
    e.mem.set_u32(t + PROPERTY_TAIL, 0);
    e.mem.set_u32(t + PARENT, 0);
    set_flags(e, t, 0);
    for at in [LOCAL_TRANSFORM, WORLD_TRANSFORM] {
        typed_call!(
            dispatch::FAMILY,
            0x00a8_6bf0,
            dispatch::math::make_identity(e, Ptr::<NiTransform>::new(t + at))
        );
    }
    let value = (flags(e, t) & !0x10) | 0x0008_000e;
    e.mem.set_u32(t + WORLD_BOUND, 0);
    set_flags(e, t, value);
    // The collision pointer's assignment of null: it holds none, so nothing is released.
    let collision = e.mem.u32(t + COLLISION);
    if collision != 0 {
        release(e, collision);
        e.mem.set_u32(t + COLLISION, 0);
    }
    this
}

// Typed from 00a5a390
/// `NiAVObject`'s destructor body (`thiscall(this)`): the vtable, the world bound block given back,
/// flag bit 19 cleared, the property list emptied (`004a4650`) and the collision object released,
/// both twice as the exe does (the second release finds it null), then `NiObjectNET`'s body
/// (`00a5c240`).
pub fn object_drop(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, NI_AV_OBJECT_VTABLE);
    let bound = e.mem.u32(t + WORLD_BOUND);
    if bound != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, bound]);
    }
    set_flags(e, t, flags(e, t) & !FLAG_BOUND);
    e.mem.set_u32(t + WORLD_BOUND, 0);
    e.call(LIST_REMOVE_ALL, &args![t + PROPERTY_HEAD]);
    let collision = e.mem.u32(t + COLLISION);
    if collision != 0 {
        release(e, collision);
        e.mem.set_u32(t + COLLISION, 0);
    }
    e.call(LIST_REMOVE_ALL, &args![t + PROPERTY_HEAD]);
    let collision = e.mem.u32(t + COLLISION);
    if collision != 0 {
        release(e, collision);
    }
    e.call(NET_DESTRUCT, &args![this]);
}

// Typed from 00a5ecb0
/// `NiNode::NiNode` (`thiscall(this, size)`): `NiAVObject`'s constructor (`00a5aa20`), the vtable,
/// the child array with that initial size and a grow-by of 1 (`004aff00`). Answers `this`.
pub fn node_new(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a5_aa20, object_new(e, this));
    e.mem.set_u32(this.addr(), NI_NODE_VTABLE);
    e.call(
        CHILD_ARRAY_CONSTRUCT,
        &args![this.addr().wrapping_add(CHILDREN), size, 1u32],
    );
    this
}

// Typed from 00a5e930
/// `NiNode`'s destructor body (`thiscall(this)`): the vtable, every child detached through the
/// node's slot +0xec (`00a5e690` for a plain node: the index and a local cleared first, whose object
/// is then released), the child array's vtable for its taking down, its block freed (`004b0220`),
/// then `NiAVObject`'s body (`00a5a390`).
pub fn node_drop(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, NI_NODE_VTABLE);
    let mut index = 0;
    while index < u32::from(e.mem.u16(t + CHILDREN_SIZE)) {
        e.with_stack(4, |e, word| {
            let word = word.addr();
            e.mem.set_u32(word, 0);
            if slot_target(e, t, SLOT_DETACH_CHILD_AT_OUT) == 0x00a5_e690 {
                typed_call!(
                    FAMILY,
                    0x00a5_e690,
                    children::detach_child_at_out(e, this, index, word)
                );
            } else {
                e.vcall(t, SLOT_DETACH_CHILD_AT_OUT, &args![index, word]);
            }
            let held = e.mem.u32(word);
            if held != 0 {
                release(e, held);
            }
        });
        index += 1;
    }
    let block = e.mem.u32(t + CHILDREN_BASE);
    e.mem.set_u32(t + CHILDREN, CHILD_ARRAY_VTABLE_DOWN);
    e.call(CHILD_ARRAY_FREE, &args![block]);
    typed_call!(FAMILY, 0x00a5_a390, object_drop(e, this));
}

// Typed from 00a5ece0
/// `NiNode`'s deleting destructor (`thiscall(this, flags)`): the destructor body (`00a5e930`), then
/// the sized delete of 0xac bytes (`00aa1460`) when bit 0 of the flags is set. Answers `this`.
pub fn node_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a5_e930, node_drop(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0xacu32)
        );
    }
    this
}

// Typed from 00a5c000
/// `NiObjectNET`'s controller list set (`thiscall(this, controller)`, the Xbox PDB has no name): the
/// counted pointer at +0xc made `controller` unless it already is (the old one let go, the new one
/// counted).
pub fn set_controllers(e: &mut Engine, this: Ptr, controller: u32) {
    let at = this.addr() + CONTROLLERS;
    let old = e.mem.u32(at);
    if old == controller {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(at, controller);
    if controller != 0 {
        interlocked_increment(e, controller + 4);
    }
}
