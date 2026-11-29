//! The path manager's list constructors: the free-list item and list-node base vtables, the
//! spin-locked free list's empty state and its lock-guarded prepend, and the pathing list's
//! thread-local data init.

use crate::dispatch;
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{Engine, args, typed_call};

image! {
    /// The free-list item's base (`BSTFreeListItemBase`): only its vtable.
    pub struct ItemBase / ItemBaseImage: 0x4 {
        0x0 vtable: u32,
    }

    /// The list node's base (`BSTListNodeBase`): only its vtable.
    pub struct NodeBase / NodeBaseImage: 0x4 {
        0x0 vtable: u32,
    }

    /// The spin-locked free list (`BSTFreeListBase`, vtable `0106d63c`): the lock word at +4 that
    /// `InterlockedCompareExchange` (`0043b460`) guards, and the head of the free items at +8.
    pub struct FreeList / FreeListImage: 0xc {
        0x0 vtable: u32,
        0x4 lock: u32,
        0x8 head: u32,
    }

    /// A free-list item as the prepend links it: the value word and the next link at +8.
    pub struct FreeListItem / FreeListItemImage: 0xc {
        0x0 value: u32,
        0x4 pad: u32,
        0x8 next: u32,
    }
}

// Typed from 006ecc00
/// The free-list item base constructor: installs its vtable (`0106d6b8`).
pub fn item_base_new(e: &mut Engine, this: Ptr<ItemBase>) -> Ptr<ItemBase> {
    e.set(this, ItemBase::vtable, 0x0106_d6b8);
    this
}

// Typed from 006ecc20
/// The list-node base constructor: installs its vtable (`0106d710`).
pub fn node_base_new(e: &mut Engine, this: Ptr<NodeBase>) -> Ptr<NodeBase> {
    e.set(this, NodeBase::vtable, 0x0106_d710);
    this
}

// Typed from 006ecc40
/// The free list's empty state: the base vtable (`0106d63c`), the lock word cleared, no head.
pub fn free_list_new(e: &mut Engine, this: Ptr<FreeList>) -> Ptr<FreeList> {
    e.set(this, FreeList::vtable, 0x0106_d63c);
    e.set(this, FreeList::lock, 0);
    e.set(this, FreeList::head, 0);
    this
}

// Typed from 006ecc70
/// Prepends the item in `item_slot` to the free list under its spin lock: the lock word at +4 is
/// taken with `InterlockedCompareExchange` (`0043b460`, 0 to 1, spinning until it was 0), the
/// item's next link at +8 becomes the old head, the head becomes the item, the slot is cleared,
/// and the lock is given back (1 to 0). The empty `0040fbe0` around the update is the exe's
/// compiler barrier.
pub fn free_list_prepend(e: &mut Engine, this: Ptr<FreeList>, item_slot: Ptr) {
    let lock = this.cast::<()>().byte_add(4);
    while typed_call!(
        dispatch::FAMILY,
        0x0043_b460,
        dispatch::refs::compare_exchange(e, lock, 0, 1)
    ) != 0
    {}
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    let node = Ptr::<FreeListItem>::new(e.mem.u32(item_slot.addr()));
    let head = e.get(this, FreeList::head);
    e.set(node, FreeListItem::next, head);
    e.set(this, FreeList::head, node.addr());
    e.mem.set_u32(item_slot.addr(), 0);
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    typed_call!(
        dispatch::FAMILY,
        0x0043_b460,
        dispatch::refs::compare_exchange(e, lock, 1, 0)
    );
}

// Typed from 006ecce0
/// Initializes the pathing list's thread-local data: the deleting-destructor thunk `007b3fa0`
/// with flags 0, which runs the empty member destructor (`00483710`).
pub fn tls_data_init(e: &mut Engine, this: Ptr) {
    e.call(0x007b_3fa0, &args![this, 0u32]);
}
