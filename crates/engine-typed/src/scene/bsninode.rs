//! `BSNiNode` (Xbox PDB): an `NiNode` with no members of its own. Its constructor, clone and
//! destructor, and the constructor `00c5f680` that builds a `BSNiNode` from an existing node
//! (taking over its name, controllers, collision object, children, properties, local transform and
//! extra data and replacing it in its parent; or keeping an animated node as its only child),
//! reparenting the skin instances below it.
//!
//! The objects stay in guest memory; each function is registered at its exe address.
//!
//! **Threads and floats.** These run on the main thread and on the loading thread that attaches
//! scene graphs (the same rows as [`super`]), so [`engine_core::typed::Threads::Both`]: the scale
//! copy goes through the x87 stack at the running thread's precision, done here with the exe's
//! load/quiet/store steps.

use crate::crt;
use crate::culling;
use crate::culling::layout::NiNode;
use crate::dispatch;
use crate::native::to_float;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::types::{NiTListItem, NiTPointerList};
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `BSNiNode`'s vtable and run-time type information.
const BS_NI_NODE_VTABLE: u32 = 0x010c_31a4;
const BS_NI_NODE_RTTI: u32 = 0x0120_4380;
/// `NiControllerManager`'s and `NiBillboardNode`'s RTTI blocks.
const NI_CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
const NI_BILLBOARD_NODE_RTTI: u32 = 0x011f_4aa0;
/// `"Anim"`, the suffix `00c5f680` passes to `00c5fb80`.
const ANIM_SUFFIX: u32 = 0x010c_32a8;
/// The critical section held around the extra-data move.
const EXTRA_DATA_LOCK: u32 = 0x011f_4380;
/// The memory manager instance (`this` of `00aa3e40`).
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// The memory manager's allocation (`00aa3e40`, thiscall on [`MEMORY_MANAGER`], size).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// `NiNode::CopyMembers(this, target, cloneProcess)` (`00a5dc80`).
const NI_NODE_COPY_MEMBERS: u32 = 0x00a5_dc80;
/// `NiFixedString` assignment into the node's name (`00a5b950`).
const SET_NAME: u32 = 0x00a5_b950;
/// `NiTimeController::SetTarget` (`00a6d450`).
const NI_TIME_CONTROLLER_SET_TARGET: u32 = 0x00a6_d450;
/// `NiAVObject::SetCollisionObject` (`0062bc90`).
const NI_AV_OBJECT_SET_COLLISION_OBJECT: u32 = 0x0062_bc90;
/// `NiAVObject::AttachProperty` (`00439410`) and the removal `00654640`.
const NI_AV_OBJECT_ATTACH_PROPERTY: u32 = 0x0043_9410;
const REMOVE_PROPERTY: u32 = 0x0065_4640;
/// `NiObjectNET::SetExtraDataSize` (`00a5bba0`), `AddExtraData_ov2` (`00a5bca0`) and the
/// removal at an index (`00a5bf50`).
const NI_OBJECT_NET_SET_EXTRA_DATA_SIZE: u32 = 0x00a5_bba0;
const NI_OBJECT_NET_ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
const REMOVE_EXTRA_DATA_AT: u32 = 0x00a5_bf50;
/// Imported `EnterCriticalSection`, `LeaveCriticalSection` and `InterlockedDecrement`.
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Vtable slots (byte offsets).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_IS_NODE: u32 = 0x0c;
const SLOT_IS_GEOMETRY: u32 = 0x18;
const SLOT_CONTROLLER_SET_TARGET: u32 = 0x98;
const SLOT_AFTER_CLONE: u32 = 0xbc;
const SLOT_DETACH_CHILD: u32 = 0xe4;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_REPARENT_SKIN_INSTANCES: u32 = 0x100;

/// `NiAVObject` fields the culling layout does not name, and the child array's.
const NAME: u32 = 0x08;
const CONTROLLERS: u32 = 0x0c;
const EXTRA_ARRAY: u32 = 0x10;
const EXTRA_SIZE: u32 = 0x14;
const PARENT: u32 = 0x18;
const COLLISION_OBJECT: u32 = 0x1c;
const PROPERTY_LIST: u32 = 0x24;
const LOCAL_ROTATE: u32 = 0x34;
const LOCAL_TRANSLATE: u32 = 0x58;
const LOCAL_SCALE: u32 = 0x64;
/// `NiTimeController::m_spNext`.
const CONTROLLER_NEXT: u32 = 0x30;
/// `NiGeometry::m_spSkinInstance` and `NiSkinInstance::m_pkRootParent`.
const GEOMETRY_SKIN_INSTANCE: u32 = 0xbc;
const SKIN_INSTANCE_ROOT_PARENT: u32 = 0x10;
/// `BSNiNode`'s size on PC.
const BS_NI_NODE_SIZE: u32 = 0xac;

type Node = Ptr<NiNode>;

// Typed from 00c5f570
/// `BSNiNode::BSNiNode`: builds the `NiNode` (initial child count 0) and sets the vtable.
/// Answers `this`.
pub fn construct(e: &mut Engine, this: Node) -> Node {
    typed_call!(
        FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, this.cast(), 0)
    );
    e.mem.set_u32(this.addr(), BS_NI_NODE_VTABLE);
    this
}

/// Child `index` of a node's child array.
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let node = Ptr::<NiNode>::new(node);
    let base = e.get(node, NiNode::m_pBase);
    e.mem.u32(base.index(index, 4).addr())
}

/// The number of child slots of a node (`m_usSize`).
fn child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.get(Ptr::<NiNode>::new(node), NiNode::m_usSize))
}

/// Releases an `NiPointer`: decrements the count and calls `DeleteThis` (slot 4) at zero.
fn release(e: &mut Engine, object: u32) {
    if object == 0 {
        return;
    }
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

// Typed from 00c5f5a0
/// `BSNiNode::ReparentSkinInstances`: with both `node` and `root` set, walks `node`'s child
/// slots: a child that is a node (slot 0xc) is passed to this object's slot 0x100 with `root`;
/// a geometry (slot 0x18) with a skin instance gets `root` as its root parent.
pub fn reparent_skin_instances(e: &mut Engine, this: Node, node: Ptr, root: Ptr) {
    if node.is_null() || root.is_null() {
        return;
    }
    let mut index = 0;
    while index < child_count(e, node.addr()) {
        let child = child_at(e, node.addr(), index);
        if child != 0 {
            let as_node = e.vcall(child, SLOT_IS_NODE, &args![]).u32();
            if as_node != 0 {
                e.vcall(
                    this.addr(),
                    SLOT_REPARENT_SKIN_INSTANCES,
                    &args![as_node, root],
                );
            } else {
                let geometry = e.vcall(child, SLOT_IS_GEOMETRY, &args![]).u32();
                if geometry != 0 {
                    let skin = e.mem.u32(geometry.wrapping_add(GEOMETRY_SKIN_INSTANCE));
                    if skin != 0 {
                        e.mem
                            .set_u32(skin.wrapping_add(SKIN_INSTANCE_ROOT_PARENT), root.addr());
                    }
                }
            }
        }
        index += 1;
    }
}

/// The inline `NiIsKindOf(NiControllerManager, controller)` of `00c5f680`: walks the type chain
/// from the controller's `GetRTTI` (slot 8) through each block's base pointer (+4).
fn is_controller_manager(e: &mut Engine, controller: u32) -> bool {
    if controller == 0 {
        return false;
    }
    let mut rtti = e.vcall(controller, SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_CONTROLLER_MANAGER_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

// Typed from 00c5f680
/// Builds a `BSNiNode` in `this` from `source`. With `check_animated`, an animated source (it has
/// controllers or is an `NiBillboardNode`) is kept whole: `00c5fb80` names it with `"Anim"` and it
/// becomes this node's child. Otherwise the source's parts are moved into this node and the source
/// leaves its parent; then the parent, if any, attaches this node, and the world bound updates.
/// Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn build_from_source(e: &mut Engine, this: Node, source: Ptr, check_animated: bool) -> Node {
    typed_call!(
        FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, this.cast(), 0)
    );
    e.mem.set_u32(this.addr(), BS_NI_NODE_VTABLE);
    let mut take_apart = true;
    let parent = e.mem.u32(source.addr().wrapping_add(PARENT));
    e.call(SET_NAME, &args![this, source.addr().wrapping_add(NAME)]);
    if check_animated {
        let has_controllers = e.mem.u32(source.addr().wrapping_add(CONTROLLERS)) != 0;
        let animated = has_controllers
            || (!source.is_null()
                && typed_call!(
                    dispatch::FAMILY,
                    0x0065_32c0,
                    dispatch::scene::is_kind_of(e, source, NI_BILLBOARD_NODE_RTTI)
                ));
        if animated {
            take_apart = false;
            typed_call!(
                FAMILY,
                0x00c5_fb80,
                name_with_suffix(e, source, ANIM_SUFFIX)
            );
        }
    }

    if take_apart {
        // Controllers.
        let mut controller = e.mem.u32(source.addr().wrapping_add(CONTROLLERS));
        while controller != 0 {
            let next = e.mem.u32(controller.wrapping_add(CONTROLLER_NEXT));
            if is_controller_manager(e, controller) {
                e.call(NI_TIME_CONTROLLER_SET_TARGET, &args![controller, this]);
            } else {
                e.vcall(controller, SLOT_CONTROLLER_SET_TARGET, &args![this]);
            }
            controller = next;
        }

        // Collision object.
        let collision = e.mem.u32(source.addr().wrapping_add(COLLISION_OBJECT));
        e.call(NI_AV_OBJECT_SET_COLLISION_OBJECT, &args![this, collision]);
        e.call(NI_AV_OBJECT_SET_COLLISION_OBJECT, &args![source, 0u32]);

        // Children.
        let mut index = 0;
        while index < child_count(e, source.addr()) {
            let child = child_at(e, source.addr(), index);
            if child != 0 {
                typed_call!(
                    FAMILY,
                    0x00a5_ed10,
                    scene::children::attach_child(e, this.cast(), child, 1)
                );
            }
            index += 1;
        }

        // Properties.
        let properties = Ptr::<NiTPointerList>::new(source.addr().wrapping_add(PROPERTY_LIST));
        while e.get(properties, NiTPointerList::m_uiCount) != 0 {
            let head = Ptr::<NiTListItem>::new(e.get(properties, NiTPointerList::m_pkHead));
            let property = e.get(head, NiTListItem::m_element);
            e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![this, property]);
            e.call(REMOVE_PROPERTY, &args![source, property]);
        }

        // Local transform: translation and rotation copied whole, scale as its absolute value.
        for word in 0..3 {
            let value = e
                .mem
                .u32(source.addr().wrapping_add(LOCAL_TRANSLATE + 4 * word));
            e.mem
                .set_u32(this.addr().wrapping_add(LOCAL_TRANSLATE + 4 * word), value);
        }
        for word in 0..9 {
            let value = e
                .mem
                .u32(source.addr().wrapping_add(LOCAL_ROTATE + 4 * word));
            e.mem
                .set_u32(this.addr().wrapping_add(LOCAL_ROTATE + 4 * word), value);
        }
        let scale = x87_quiet(e.mem.f32(source.addr().wrapping_add(LOCAL_SCALE)));
        let magnitude = typed_call!(
            crt::FAMILY,
            0x00ec_6cde,
            crt::math::fabs(e, f64::from(scale))
        );
        e.mem.set_f32(
            this.addr().wrapping_add(LOCAL_SCALE),
            x87_quiet(to_float(magnitude)),
        );

        // Extra data.
        e.call(ENTER_CRITICAL_SECTION, &args![EXTRA_DATA_LOCK]);
        let count = e.mem.u16(source.addr().wrapping_add(EXTRA_SIZE));
        e.call(
            NI_OBJECT_NET_SET_EXTRA_DATA_SIZE,
            &args![this, u32::from(count)],
        );
        while e.mem.u16(source.addr().wrapping_add(EXTRA_SIZE)) != 0 {
            let extras = e.mem.u32(source.addr().wrapping_add(EXTRA_ARRAY));
            let extra = e.mem.u32(extras);
            e.call(NI_OBJECT_NET_ADD_EXTRA_DATA, &args![this, extra]);
            e.call(REMOVE_EXTRA_DATA_AT, &args![source, 0u32]);
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![EXTRA_DATA_LOCK]);

        // Out of the parent.
        if parent != 0 {
            e.with_stack(4, |e, detached| {
                e.mem.set_u32(detached.addr(), 0);
                e.vcall(parent, SLOT_DETACH_CHILD, &args![source, detached]);
                let object = e.mem.u32(detached.addr());
                release(e, object);
            });
        }
        typed_call!(
            FAMILY,
            0x00c5_f5a0,
            reparent_skin_instances(e, this, this.cast(), this.cast())
        );
    } else {
        typed_call!(
            FAMILY,
            0x00a5_ed10,
            scene::children::attach_child(e, this.cast(), source.addr(), 1)
        );
    }

    if parent != 0 {
        e.vcall(parent, SLOT_ATTACH_CHILD, &args![this, 1u32]);
    }
    typed_call!(
        culling::FAMILY,
        0x00a5_e2d0,
        culling::update::node_update_world_bound(e, this)
    );
    this
}

// Typed from 00c5faa0
/// The `BSNiNode` destructor body: restores the vtable and runs the `NiNode` one.
pub fn destruct(e: &mut Engine, this: Node) {
    e.mem.set_u32(this.addr(), BS_NI_NODE_VTABLE);
    typed_call!(FAMILY, 0x00a5_e930, scene::node::node_drop(e, this.cast()));
}

// Typed from 00c5fac0
/// `BSNiNode::CreateClone`: allocates 0xac bytes and constructs a `BSNiNode` (null when the
/// allocation failed), copies this node's members into it (`00c5fb60`) and calls the clone's slot
/// 0xbc. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Node, clone_process: u32) -> Node {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, BS_NI_NODE_SIZE)
    );
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_f570, construct(e, Ptr::new(block)))
    };
    typed_call!(
        FAMILY,
        0x00c5_fb60,
        copy_members(e, this, clone, clone_process)
    );
    e.vcall(clone.addr(), SLOT_AFTER_CLONE, &args![]);
    clone
}

// Typed from 00c5fb60
/// The `CopyMembers` `CreateClone` calls: forwards to the `NiNode` one.
pub fn copy_members(e: &mut Engine, this: Node, target: Node, clone_process: u32) {
    e.call(NI_NODE_COPY_MEMBERS, &args![this, target, clone_process]);
}

// Typed from 00c5fb80
/// Builds the object's name followed by `suffix` in a new block from the memory manager
/// (`strlen` of both plus one; `strcpy_s` of the name when there is one, then `strcat_s` of the
/// suffix). The block is neither stored nor returned.
pub fn name_with_suffix(e: &mut Engine, object: Ptr, suffix: u32) {
    let name = e.mem.u32(object.addr().wrapping_add(NAME));
    let name_length = if name == 0 {
        0
    } else {
        typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, name))
    };
    let suffix_length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, suffix));
    let size = name_length.wrapping_add(suffix_length).wrapping_add(1);
    let text = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    if name != 0 {
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(text), size, Ptr::new(name))
        );
    }
    typed_call!(
        crt::FAMILY,
        0x00ec_6bd2,
        crt::string::strcat_s(e, text, size, suffix)
    );
}

// Typed from 00c5fc20
/// `BSNiNode::_scalar_deleting_destructor_`: the destructor body and, when bit 0 of `flags` is
/// set, the sized free of the 0xac bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Node, flags: u32) -> Node {
    typed_call!(FAMILY, 0x00c5_faa0, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), BS_NI_NODE_SIZE)
        );
    }
    this
}

// Typed from 00c5fc60
/// `BSNiNode::GetRTTI`: the class's run-time type information address.
pub fn get_rtti(_e: &mut Engine, _this: Ptr<NiNode>) -> u32 {
    BS_NI_NODE_RTTI
}
