//! The container template bodies the obstacle manager shares with the rest of the game: the
//! `NiTMap` walk, item delete and value store of the maps of `NiPointer`s, and the
//! `BSSimpleList` remove of an `NiPointer` item. The exe folds one body for every instance, so
//! each works for any key and any pointed-to type.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use crate::{ai, dispatch, scene};

/// Callees: the `NiPointer` assignment from another `NiPointer` (`006e5cc0`, the argument is the
/// address of the source), its `operator=(T *)` (`0066b0d0`) and release (`0045cec0`), the
/// first-word test (`00822510`), the list's empty test (`004a4460`), the node's item test
/// (`00631820`: the item differs from the value at the argument's address), the node's deleting
/// destructor (`004ee360`) and the map allocator's item free (`00659080`).
const LIST_NODE_DIFFERS: u32 = 0x0063_1820;
const LIST_NODE_DELETE: u32 = 0x004e_e360;
const MAP_FREE_ITEM: u32 = 0x0065_9080;

/// The map's hash (vtable slot 1, byte offset 4) and fields: the bucket count, the bucket table
/// and the allocator.
const MAP_HASH_SLOT: u32 = 4;
const MAP_HASH_SIZE: u32 = 4;
const MAP_HASH_TABLE: u32 = 8;
const MAP_ALLOCATOR: u32 = 0x0c;
/// An item's fields: the next item of its bucket, the key and the value.
const ITEM_NEXT: u32 = 0;
const ITEM_KEY: u32 = 4;
const ITEM_VALUE: u32 = 8;
/// A list node's next node (its item is at +0).
const NODE_NEXT: u32 = 4;

// Typed from 00559120
/// `NiTMapBase::GetNext` (Xbox PDB): reads the item at `*position`, stores its key at `key_out`,
/// assigns its value to the `NiPointer` at `value_out` (`006e5cc0`) and moves `*position` on: to
/// the next item of the bucket, else to the first item of a later bucket (the key's bucket from
/// the hash, vtable slot 1, plus one onwards, compared unsigned with the bucket count), else
/// null.
pub fn map_get_next(e: &mut Engine, this: Ptr, position: Ptr, key_out: Ptr, value_out: Ptr) {
    let map = this.addr();
    let item = e.mem.u32(position.addr());
    let key = e.mem.u32(item.wrapping_add(ITEM_KEY));
    e.mem.set_u32(key_out.addr(), key);
    let _: u32 = typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, value_out, Ptr::new(item.wrapping_add(ITEM_VALUE)))
    );
    let next = e.mem.u32(item.wrapping_add(ITEM_NEXT));
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let key = e.mem.u32(item.wrapping_add(ITEM_KEY));
    let mut bucket = e.vcall(map, MAP_HASH_SLOT, &args![key]).u32();
    loop {
        bucket = bucket.wrapping_add(1);
        if bucket >= e.mem.u32(map.wrapping_add(MAP_HASH_SIZE)) {
            e.mem.set_u32(position.addr(), 0);
            return;
        }
        let table = e.mem.u32(map.wrapping_add(MAP_HASH_TABLE));
        let candidate = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
        if candidate != 0 {
            e.mem.set_u32(position.addr(), candidate);
            return;
        }
    }
}

// Typed from 00631620
/// `BSSimpleList::Remove` (Xbox PDB) of an `NiPointer` item: removes the first node whose item
/// equals the pointer at `item` (`00631820`). Nothing happens when that pointer is null
/// (`00822510`) or the list is empty (`004a4460`). The head node is part of the list object and
/// stays: when it matches, a lone head has its item cleared (`0066b0d0`), otherwise it takes the
/// second node's item (`006e5cc0`) and next node and the second node is unlinked and deleted
/// (`004ee360`, flag 1). A later match is unlinked from its previous node and deleted.
pub fn ni_pointer_list_remove(e: &mut Engine, this: Ptr, item: Ptr) {
    if typed_call!(
        scene::FAMILY,
        0x0082_2510,
        scene::frame::word_equals(e, item, 0)
    ) != 0
    {
        return;
    }
    if typed_call!(
        scene::FAMILY,
        0x004a_4460,
        scene::frame::list_is_empty(e, this)
    ) {
        return;
    }
    let head = this.addr();
    let mut previous = head;
    let mut node = head;
    while node != 0 && e.call(LIST_NODE_DIFFERS, &args![node, item]).bool() {
        previous = node;
        node = e.mem.u32(node.wrapping_add(NODE_NEXT));
    }
    if node == 0 {
        return;
    }
    if node != head {
        let after = e.mem.u32(node.wrapping_add(NODE_NEXT));
        e.mem.set_u32(previous.wrapping_add(NODE_NEXT), after);
        e.mem.set_u32(node.wrapping_add(NODE_NEXT), 0);
        e.call(LIST_NODE_DELETE, &args![node, 1u32]);
        return;
    }
    let second = e.mem.u32(head.wrapping_add(NODE_NEXT));
    if second == 0 {
        let _: Ptr = typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(head), Ptr::new(0))
        );
        return;
    }
    let after = e.mem.u32(second.wrapping_add(NODE_NEXT));
    e.mem.set_u32(head.wrapping_add(NODE_NEXT), after);
    let _: u32 = typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(head), Ptr::new(second))
    );
    e.mem.set_u32(second.wrapping_add(NODE_NEXT), 0);
    e.call(LIST_NODE_DELETE, &args![second, 1u32]);
}

// Typed from 00691a30
/// `NiTMap::DeleteItem` (Xbox PDB): clears the item's `NiPointer` value (`0066b0d0`) and frees
/// the item through the map's allocator at `+0x0c` (`00659080`).
pub fn map_delete_item(e: &mut Engine, this: Ptr, item: Ptr) {
    let _: Ptr = typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(
            e,
            Ptr::new(item.addr().wrapping_add(ITEM_VALUE)),
            Ptr::new(0)
        )
    );
    e.call(
        MAP_FREE_ITEM,
        &args![this.addr().wrapping_add(MAP_ALLOCATOR), item],
    );
}

// Typed from 006a63e0
/// `NiTMapBase::SetValue` (Xbox PDB): stores `key` in the item and assigns `value`, an
/// `NiPointer` passed by value, to the item's value (`006e5cc0` with the argument's address);
/// the argument is then released (`0045cec0`), as its destructor at the end of the function.
pub fn map_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: u32, value: u32) {
    e.mem.set_u32(item.addr().wrapping_add(ITEM_KEY), key);
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), value);
        let _: u32 = typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(
                e,
                Ptr::new(item.addr().wrapping_add(ITEM_VALUE)),
                argument
            )
        );
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, argument)
        );
    });
}
