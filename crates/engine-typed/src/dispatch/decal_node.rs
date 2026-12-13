//! `BGSDecalNode` (Xbox PDB): a `NiNode` that owns the decal objects hanging on it and registers
//! itself in a global list while it lives. Its constructors (default and from a source object),
//! its destructor and deleting destructor, the decal list's creation and teardown, the attach and
//! detach of children, the visible walk that culls each decal's node, the clone, and the list's
//! shared head removal.
//!
//! Fields as the code reads them (PC offsets): the decal list at +0xac and the skinned flag at
//! +0xb0. The global node list is at `011c7d20`, the released objects' list at `011d6a30` with its
//! counter at `011d6a20`.
//!
//! **Native.** The exe's order of work. The one-word leaves are the C runtime's or the leaf
//! family's where they are native; the `NiNode` constructors and destructor, the list operations,
//! the pointer holders and `NiAVObject`'s calls stay by address.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

/// The class's vtable and RTTI, the global node list, the released list and its counter, the
/// default node value and the node's size.
const DECAL_NODE_VTABLE: u32 = 0x0102_3734;
const DECAL_NODE_RTTI: u32 = 0x011c_7d34;
const DECAL_NODE_LIST: u32 = 0x011c_7d20;
const RELEASED_LIST: u32 = 0x011d_6a30;
const RELEASED_COUNT: u32 = 0x011d_6a20;
const DEFAULT_NODE_VALUE: u32 = 0x011c_61d4;
const DECAL_NODE_SIZE: u32 = 0xb4;
const LIST_NODE_SIZE: u32 = 8;
/// The node's fields.
const DECAL_LIST: u32 = 0xac;
const SKINNED: u32 = 0xb0;
/// The `NiNode` base's constructor (`00a5ecb0`) and destructor body (`00a5e930`).
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NI_NODE_DESTRUCT: u32 = 0x00a5_e930;
/// List operations: an add (`005ae3d0`), a removal of an entry (`00905330`), a node's emptiness
/// (`004a4460`), the list's clear (`004ee920`), a holder's object removal (`00631620`) and the
/// head removal (`004ee8a0`, this module's).
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_REMOVE_ENTRY: u32 = 0x0090_5330;
const LIST_NODE_IS_EMPTY: u32 = 0x004a_4460;
const LIST_CLEAR: u32 = 0x004e_e920;
const LIST_REMOVE: u32 = 0x0063_1620;
/// Pointer holders: construct (`00633c90`), release (`0045cec0`), assign a raw word (`0066b0d0`)
/// and assign another holder (`006e5cc0`).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
const POINTER_ASSIGN_RAW: u32 = 0x0066_b0d0;
const POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// The game's allocator (`00401000`) and its free (`00401030`), and `NiMemObject`'s new and
/// sized delete (`00aa13e0`, `00aa1460`).
const ALLOCATE: u32 = 0x0040_1000;
const FREE: u32 = 0x0040_1030;
const NI_OPERATOR_NEW: u32 = 0x00aa_13e0;
const NI_OPERATOR_DELETE: u32 = 0x00aa_1460;
/// A test on the node (`004b2960`), the update data's constructor (`0043d410`), the object's
/// set from a struct (`00a59c60`), its property getter (`00a59d30`), the child attach and detach
/// (`00a5ed10`, `00a5e780`), its cull (`00a59e00`), the set from a pointed word (`00a5b950`),
/// the skinned node's value (`004a2c60`) and the child count (`0043b480`).
const NODE_IS_ACTIVE: u32 = 0x004b_2960;
const SMALL_STRUCT_CONSTRUCT: u32 = 0x0043_d410;
const SET_FROM_STRUCT: u32 = 0x00a5_9c60;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const NODE_ATTACH_CHILD: u32 = 0x00a5_ed10;
const NODE_DETACH_CHILD: u32 = 0x00a5_e780;
const OBJECT_CULL: u32 = 0x00a5_9e00;
const SET_FROM_POINTED_WORD: u32 = 0x00a5_b950;
const SKINNED_NODE_VALUE: u32 = 0x004a_2c60;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
/// The slot a child answers its node with.
const SLOT_CHILD_NODE: u32 = 0x98;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// Adds `node` to the global node list through a stack slot holding it.
fn add_to_node_list(e: &mut Engine, node: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), node);
        e.call(LIST_ADD, &args![DECAL_NODE_LIST, slot.addr()]);
    });
}

// Typed from 004ee050
/// The default constructor of `BGSDecalNode` (`thiscall(this)`): the `NiNode` base with no
/// children, the class's vtable, the decal list, and the node added to the global list. Answers
/// `this`.
pub fn construct(e: &mut Engine, this: u32) -> u32 {
    e.call(NI_NODE_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this, DECAL_NODE_VTABLE);
    typed_call!(FAMILY, 0x004e_e390, make_decal_list(e, this));
    add_to_node_list(e, this);
    this
}

// Typed from 004ee0d0
/// `BGSDecalNode::GetRTTI` (`thiscall`): the class's RTTI address.
pub fn get_rtti(_e: &mut Engine, _this: u32) -> u32 {
    DECAL_NODE_RTTI
}

// Typed from 004ee0e0
/// `BGSDecalNode::_scalar_deleting_destructor_` (`thiscall(this, flags)`): the destructor, then,
/// when bit 0 of `flags` is set, `NiMemObject::operator delete` of the 0xb4-byte block. Answers
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(FAMILY, 0x004e_e1e0, destructor(e, this));
    if flags & 1 != 0 {
        e.call(NI_OPERATOR_DELETE, &args![this, DECAL_NODE_SIZE]);
    }
    this
}

// Typed from 004ee120
/// `BGSDecalNode::BGSDecalNode` (`thiscall(this, source, skinned)`): the `NiNode` base, the
/// vtable, the skinned flag, the decal list, `source`'s slot 0xdc given the node and 1, a zeroed
/// 12-byte struct (`0043d410`) passed to `00a59c60` on `source`, and the node added to the global
/// list. Answers `this`.
pub fn construct_from(e: &mut Engine, this: u32, source: u32, skinned: u8) -> u32 {
    e.call(NI_NODE_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this, DECAL_NODE_VTABLE);
    e.mem.set_u8(at(this, SKINNED), skinned);
    typed_call!(FAMILY, 0x004e_e390, make_decal_list(e, this));
    e.vcall(source, 0xdc, &args![this, 1u32]);
    e.with_stack(12, |e, zero| {
        e.call(
            SMALL_STRUCT_CONSTRUCT,
            &args![zero.addr(), 0.0f32.to_bits(), 0u32, 0u32],
        );
        e.call(SET_FROM_STRUCT, &args![source, zero.addr()]);
    });
    add_to_node_list(e, this);
    this
}

// Typed from 004ee1e0
/// `BGSDecalNode` destructor (`thiscall(this)`): the vtable restored, the node removed from the
/// global list, every object of the decal list released (`004ee2e0`, then the head removed), the
/// list deleted, and the `NiNode` destructor body.
pub fn destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, DECAL_NODE_VTABLE);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), this);
        e.call(LIST_REMOVE_ENTRY, &args![DECAL_NODE_LIST, slot.addr()]);
    });
    let list = e.mem.u32(at(this, DECAL_LIST));
    if list != 0 {
        while !e.call(LIST_NODE_IS_EMPTY, &args![list]).bool() {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
            typed_call!(FAMILY, 0x004e_e2e0, release_object(e, object));
            typed_call!(FAMILY, 0x004e_e8a0, remove_head(e, Ptr::new(list)));
        }
        typed_call!(FAMILY, 0x004e_e360, free_list(e, Ptr::new(list), 1));
        e.mem.set_u32(at(this, DECAL_LIST), 0);
    }
    e.call(NI_NODE_DESTRUCT, &args![this]);
}

// Typed from 004ee2e0
/// `cdecl(object)`: removes `object` from the released list (through a temporary pointer holder),
/// then lowers the counter.
pub fn release_object(e: &mut Engine, object: u32) {
    e.with_stack(4, |e, holder| {
        e.call(POINTER_CONSTRUCT, &args![holder.addr(), object]);
        e.call(LIST_REMOVE, &args![RELEASED_LIST, holder.addr()]);
        e.call(POINTER_DESTRUCT, &args![holder.addr()]);
    });
    let count = e.mem.u32(RELEASED_COUNT);
    e.mem.set_u32(RELEASED_COUNT, count.wrapping_sub(1));
}

// Typed from 004ee360
/// The deleting destructor of the list the node owns (`thiscall(this, flags)`): the list emptied
/// (`004ee840`) and, when bit 0 of `flags` is set, freed. Answers `this`.
pub fn free_list(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004e_e840, destroy_list(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 004ee840
/// The list's destructor (`thiscall(this)`): the list emptied (`004ee920`) and its item holder
/// released (`0045cec0`).
pub fn destroy_list(e: &mut Engine, this: Ptr) {
    e.call(LIST_CLEAR, &args![this]);
    e.call(POINTER_DESTRUCT, &args![this]);
}

// Typed from 004ee390
/// Allocates the node's decal list (8 bytes, built by `004ee810`; null when the allocation
/// fails), stores it in the node and calls `00a5b950` on the node with the skinned node's value
/// for a skinned node, else the word at `011c61d4`.
pub fn make_decal_list(e: &mut Engine, this: u32) {
    let block = e.call(ALLOCATE, &args![LIST_NODE_SIZE]).u32();
    let list = if block == 0 {
        0
    } else {
        e.call(0x004e_e810, &args![block]).u32()
    };
    e.mem.set_u32(at(this, DECAL_LIST), list);
    let value = if e.mem.u8(at(this, SKINNED)) != 0 {
        e.call(SKINNED_NODE_VALUE, &args![]).u32()
    } else {
        e.mem.u32(DEFAULT_NODE_VALUE)
    };
    e.call(SET_FROM_POINTED_WORD, &args![this, value]);
}

// Typed from 004ee440
/// The word at `011c61d4`.
pub fn default_node_value(e: &mut Engine) -> u32 {
    e.mem.u32(DEFAULT_NODE_VALUE)
}

// Typed from 004ee450
/// `BGSDecalNode::AttachChild` (`thiscall(this, child, flag)`): the node `child`'s slot 0x98
/// returns; when it has a property of type 3, the float at 0x5c of the property is set to 1.0
/// (`004ee4b0`); then the node the slot returns is attached with `flag`.
pub fn attach_child(e: &mut Engine, this: u32, child: u32, flag: u8) {
    let node = e.vcall(child, SLOT_CHILD_NODE, &args![]).u32();
    let property = e.call(GET_PROPERTY, &args![node, 3u32]).u32();
    if property != 0 {
        typed_call!(FAMILY, 0x004e_e4b0, set_property_float(e, property, 1.0));
    }
    let node = e.vcall(child, SLOT_CHILD_NODE, &args![]).u32();
    e.call(NODE_ATTACH_CHILD, &args![this, node, u32::from(flag)]);
}

// Typed from 004ee4b0
/// Stores `value` at 0x5c (through the x87's load and store: a signalling NaN is quieted).
pub fn set_property_float(e: &mut Engine, this: u32, value: f32) {
    e.mem.set_u32(at(this, 0x5c), x87_quiet(value).to_bits());
}

// Typed from 004ee4d0
/// `BGSDecalNode::AttachChild_ov2` (`thiscall(this, child, flag)`): `NiNode::AttachChild`.
pub fn attach_child_ov2(e: &mut Engine, this: u32, child: u32, flag: u8) {
    e.call(NODE_ATTACH_CHILD, &args![this, child, u32::from(flag)]);
}

// Typed from 004ee4f0
/// `thiscall(this, object)`: removes `object` from the node's decal list through a temporary
/// pointer holder.
pub fn remove_object(e: &mut Engine, this: u32, object: u32) {
    let list = e.mem.u32(at(this, DECAL_LIST));
    e.with_stack(4, |e, holder| {
        e.call(POINTER_CONSTRUCT, &args![holder.addr(), object]);
        e.call(LIST_REMOVE, &args![list, holder.addr()]);
        e.call(POINTER_DESTRUCT, &args![holder.addr()]);
    });
}

// Typed from 004ee560
/// `thiscall(this, object)`: calls [`detach_object`] with a temporary pointer holder built from
/// null, released afterwards.
pub fn detach_with_holder(e: &mut Engine, this: u32, object: u32) {
    e.with_stack(4, |e, holder| {
        e.call(POINTER_CONSTRUCT, &args![holder.addr(), 0u32]);
        typed_call!(
            FAMILY,
            0x004e_e5d0,
            detach_object(e, this, object, holder.addr())
        );
        e.call(POINTER_DESTRUCT, &args![holder.addr()]);
    });
}

// Typed from 004ee5d0
/// `thiscall(this, object, holder)`: removes `object` from the decal list ([`remove_object`]),
/// then detaches the node `object`'s slot 0x98 returns from this node, with `holder` as the
/// second argument.
pub fn detach_object(e: &mut Engine, this: u32, object: u32, holder: u32) {
    typed_call!(FAMILY, 0x004e_e4f0, remove_object(e, this, object));
    let node = e.vcall(object, SLOT_CHILD_NODE, &args![]).u32();
    e.call(NODE_DETACH_CHILD, &args![this, node, holder]);
}

// Typed from 004ee610
/// `BGSDecalNode::OnVisible` (`thiscall(this, argument)`): when `004b2960` is non-zero, walks
/// the decal list from its first node; for each entry the slot 0x98 of the held object gives a
/// node, culled with `argument` when it is not null. The walk ends at a null node or when
/// `004a4460` reports the node.
pub fn on_visible(e: &mut Engine, this: u32, argument: u32) {
    if e.call(NODE_IS_ACTIVE, &args![this]).u32() == 0 {
        return;
    }
    let mut cursor = e.mem.u32(at(this, DECAL_LIST));
    while cursor != 0 && !e.call(LIST_NODE_IS_EMPTY, &args![cursor]).bool() {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, cursor));
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
        let node = e.vcall(object, SLOT_CHILD_NODE, &args![]).u32();
        e.with_stack(4, |e, holder| {
            e.call(POINTER_CONSTRUCT, &args![holder.addr(), node]);
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder.addr())) != 0 {
                let target =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder.addr()));
                e.call(OBJECT_CULL, &args![target, argument]);
            }
            cursor = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cursor));
            e.call(POINTER_DESTRUCT, &args![holder.addr()]);
        });
    }
}

// Typed from 004ee6f0
/// `BGSDecalNode::CreateClone` (`thiscall(this, unused)`): 0xb4 bytes from `NiMemObject`'s
/// `operator new` and a default node built in them (null when the allocation fails). The
/// argument is never read.
pub fn create_clone(e: &mut Engine, _this: u32, _unused: u32) -> u32 {
    let block = e.call(NI_OPERATOR_NEW, &args![DECAL_NODE_SIZE]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x004e_e050, construct(e, block))
    }
}

// Typed from 004ee770
/// `thiscall(this)`: empties the node's decal list when it has one, then calls the slot at 0xf0
/// with each index below the child count (read again every time).
pub fn clear_and_detach(e: &mut Engine, this: u32) {
    let list = e.mem.u32(at(this, DECAL_LIST));
    if list != 0 {
        e.call(LIST_CLEAR, &args![list]);
    }
    let mut index = 0u32;
    while index < e.call(NODE_CHILD_COUNT, &args![this]).u32() {
        e.vcall(this, 0xf0, &args![index]);
        index = index.wrapping_add(1);
    }
}

// Typed from 004ee7d0
/// Runs [`clear_and_detach`] on the item of every node of the global node list whose item is not
/// null.
pub fn clear_all_nodes(e: &mut Engine) {
    let mut node = DECAL_NODE_LIST;
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            typed_call!(FAMILY, 0x004e_e770, clear_and_detach(e, item));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 004ee810
/// Builds an empty list node: its item holder from null (`00633c90`) and the next link cleared.
/// Answers `this`.
pub fn list_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(POINTER_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 004ee8a0
/// `BSSimpleList<NiPointer<BSTempEffect>>::RemoveHead` (`thiscall(this)`): with a second node,
/// the head takes the second node's item (`006e5cc0`), links past it and the second node is
/// deleted (`004ee360`, flag 1); with only the head, its item is set to null (`0066b0d0`).
pub fn remove_head(e: &mut Engine, this: Ptr) {
    let second = e.mem.u32(this.addr().wrapping_add(4));
    if second != 0 {
        let after = e.mem.u32(second.wrapping_add(4));
        e.mem.set_u32(this.addr().wrapping_add(4), after);
        e.call(POINTER_ASSIGN, &args![this, second]);
        e.mem.set_u32(second.wrapping_add(4), 0);
        typed_call!(FAMILY, 0x004e_e360, free_list(e, Ptr::new(second), 1));
    } else {
        e.call(POINTER_ASSIGN_RAW, &args![this, 0u32]);
    }
}
