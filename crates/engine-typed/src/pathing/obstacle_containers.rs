//! The template instances the `NavMeshObstacleManager`'s maps and lists use: the `NiTMapBase`
//! iteration step `GetNext` of the form-id map (`00559120`), the `BSSimpleList<NiPointer<ObstacleData>>`
//! `Remove` (`00631620`), the form-id map's `DeleteItem` (`00691a30`) and the rigid-body map's
//! `SetValue` (`006a63e0`).

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// Callees.
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const FIRST_WORD_EQUALS: u32 = 0x0082_2510;
const LIST_IS_EMPTY: u32 = 0x004a_4460;
const LIST_NODE_DIFFERS: u32 = 0x0063_1820;
const LIST_NODE_DELETE: u32 = 0x004e_e360;
const MAP_FREE_ITEM: u32 = 0x0065_9080;

/// The `NiTMapItem` field offsets: `m_pkNext`, `m_key`, `m_val`.
const ITEM_NEXT: u32 = 0x0;
const ITEM_KEY: u32 = 0x4;
const ITEM_VAL: u32 = 0x8;
/// The `NiTPointerMap` field offsets: `m_uiHashSize`, `m_ppkHashTable` (the vtable is at `+0`).
const HASH_SIZE: u32 = 0x4;
const HASH_TABLE: u32 = 0x8;
/// The map's allocator at `+0x0c`.
const MAP_ALLOCATOR: u32 = 0xc;
/// The `BSSimpleList` node's fields: the item at `+0`, the next node at `+4`.
const NODE_NEXT: u32 = 0x4;
/// The map's hash function: virtual slot `+4`.
const HASH_SLOT: u32 = 4;

// Typed from 00559120
/// `NiTMapBase<DFALL<NiTMapItem<unsigned int, NiPointer<ReferenceObstacleArray>>>, unsigned int,
/// NiPointer<ReferenceObstacleArray>>::GetNext` (Xbox PDB): reads the item at `*position`, gives its
/// key and (through `NiPointer::operator=`) its value, and moves `*position` to the next item: the
/// rest of the bucket chain, else the first item of a later bucket (the bucket of the key comes
/// from the map's hash function, vtable slot `+4`), else null.
pub fn reference_map_get_next(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    key_out: Ptr,
    value_out: Ptr,
) {
    let item = e.mem.u32(position.addr());
    let key = e.mem.u32(item + ITEM_KEY);
    e.mem.set_u32(key_out.addr(), key);
    e.call(NI_POINTER_ASSIGN, &args![value_out.addr(), item + ITEM_VAL]);
    let next = e.mem.u32(item + ITEM_NEXT);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let mut index = e.vcall(this.addr(), HASH_SLOT, &args![key]).u32();
    loop {
        index = index.wrapping_add(1);
        if index >= e.mem.u32(this.addr() + HASH_SIZE) {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let table = e.mem.u32(this.addr() + HASH_TABLE);
        let candidate = e.mem.u32(table + index * 4);
        if candidate != 0 {
            e.mem.set_u32(position.addr(), candidate);
            return;
        }
    }
}

// Typed from 00631620
/// `BSSimpleList<NiPointer<ObstacleData>>::Remove` (Xbox PDB): removes the first node whose item
/// equals the pointer at `item`. Does nothing when that pointer is null or the list is empty. The
/// head node stays; when it is the match it takes the next node's item and that node is freed.
pub fn obstacle_list_remove(e: &mut Engine, this: Ptr, item: Ptr) {
    if e.call(FIRST_WORD_EQUALS, &args![item, 0u32]).bool() {
        return;
    }
    if e.call(LIST_IS_EMPTY, &args![this]).bool() {
        return;
    }
    let head = this.addr();
    let mut previous = head;
    let mut node = head;
    while node != 0 && e.call(LIST_NODE_DIFFERS, &args![node, item]).bool() {
        previous = node;
        node = e.mem.u32(node + NODE_NEXT);
    }
    if node == 0 {
        return;
    }
    if node == head {
        let next = e.mem.u32(head + NODE_NEXT);
        if next == 0 {
            e.call(NI_POINTER_SET, &args![this, 0u32]);
        } else {
            let after = e.mem.u32(next + NODE_NEXT);
            e.mem.set_u32(head + NODE_NEXT, after);
            e.call(NI_POINTER_ASSIGN, &args![this, next]);
            e.mem.set_u32(next + NODE_NEXT, 0);
            e.call(LIST_NODE_DELETE, &args![next, 1u32]);
        }
    } else {
        let after = e.mem.u32(node + NODE_NEXT);
        e.mem.set_u32(previous + NODE_NEXT, after);
        e.mem.set_u32(node + NODE_NEXT, 0);
        e.call(LIST_NODE_DELETE, &args![node, 1u32]);
    }
}

// Typed from 00691a30
/// `NiTMap<unsigned int, NiPointer<ReferenceObstacleArray>>::DeleteItem` (Xbox PDB): releases the
/// item's value and frees the item through the map's allocator (`+0x0c`).
pub fn reference_map_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    e.call(NI_POINTER_SET, &args![item.addr() + ITEM_VAL, 0u32]);
    e.call(MAP_FREE_ITEM, &args![this.addr() + MAP_ALLOCATOR, item]);
}

// Typed from 006a63e0
/// `NiTMapBase<DFALL<NiTMapItem<bhkRigidBody *, NiPointer<ObstacleData>>>, bhkRigidBody *,
/// NiPointer<ObstacleData>>::SetValue` (Xbox PDB): stores the key and assigns the value to the item.
/// The value is an `NiPointer` passed by value, which the function destroys at its end.
pub fn rigid_body_map_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: u32, value: u32) {
    e.mem.set_u32(item.addr() + ITEM_KEY, key);
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), value);
        e.call(NI_POINTER_ASSIGN, &args![item.addr() + ITEM_VAL, argument]);
        e.call(NI_POINTER_RELEASE, &args![argument]);
    });
}
