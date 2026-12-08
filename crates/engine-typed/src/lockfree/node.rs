//! A map's nodes (`HashListNode`, Xbox PDB): made with their key and value, and deleted, with or
//! without first telling the map (its slot +0x28) and releasing the value they hold. Through the
//! store ([`super::store`]): a node is a guest block or a moved one.

use super::layout::{BucketHead, HashListNode, Holder, LockFreeMap, Marked};
use super::store::{clear_word, free, holder_release, store};
use super::{holder, FAMILY};
use crate::dispatch;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `NiPointer<T>` made from an object (Xbox PDB name of the template; `thiscall(holder, object)`,
/// one body for every `T`), here with null.
const HOLDER_INIT: u32 = 0x0052_8cb0;
/// The constructor of a link (cleared; `thiscall`), as for a bucket head.
const LINK_CONSTRUCT: u32 = 0x0044_dee0;
/// The map's virtual release of a node's key (`thiscall(map, key)`).
const RELEASE_KEY_SLOT: u32 = 0x28;

// Typed from 006665a0
/// Clears a marked pointer (`thiscall(this)`). Also the body that clears a save's unloaded form buffer
/// and drops a door's teleport data, so it writes guest memory and not the maps' store.
pub fn clear_marked_pointer(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
}

// Typed from 0044df40
/// A node of a map of counted values (`thiscall(key, value holder)`, answers `this`): its holder
/// made empty (`00528cb0` with null), its link cleared (`0044dee0`), the key stored, and the value
/// assigned to its holder (`0092c820`).
pub fn construct(
    e: &mut Engine,
    this: Ptr<HashListNode>,
    key: u32,
    value: Ptr<Holder>,
) -> Ptr<HashListNode> {
    let s = store(e);
    let held = HashListNode::value_holder(this).addr();
    clear_word(e, s, HOLDER_INIT, held, &args![held, 0u32]);
    let link = HashListNode::next_link(this).addr();
    clear_word(e, s, LINK_CONSTRUCT, link, &args![link]);
    s.set(e, this, HashListNode::key, key);
    typed_call!(
        FAMILY,
        0x0092_c820,
        holder::assign(e, HashListNode::value_holder(this), value)
    );
    this
}

// Typed from 006ecbd0
/// A node of a map of plain words (`thiscall(key, value)`, answers `this`): its link cleared
/// (`0044dee0`), the key stored and the word at `value` copied.
pub fn construct_word(
    e: &mut Engine,
    this: Ptr<HashListNode>,
    key: u32,
    value: Ptr<u32>,
) -> Ptr<HashListNode> {
    let s = store(e);
    let link = HashListNode::next_link(this).addr();
    clear_word(e, s, LINK_CONSTRUCT, link, &args![link]);
    s.set(e, this, HashListNode::key, key);
    let word = e.mem.u32(value.addr());
    s.set(e, this, HashListNode::value, word);
    this
}

// Typed from 0044dd40
/// A counted node's destructor (`thiscall`): its holder's (`0044cbf0`), which releases the value.
pub fn destroy(e: &mut Engine, this: Ptr<HashListNode>) {
    let s = store(e);
    holder_release(e, s, HashListNode::value_holder(this).addr());
}

// Typed from 0044ed50
/// A counted node's deleting destructor (`thiscall(flags)`, answers `this`): [`destroy`], then the
/// node freed when bit 0 of `flags` is set.
pub fn delete(e: &mut Engine, this: Ptr<HashListNode>, flags: u32) -> Ptr<HashListNode> {
    typed_call!(FAMILY, 0x0044_dd40, destroy(e, this));
    if flags & 1 != 0 {
        let s = store(e);
        free(e, s, this.addr());
    }
    this
}

// Typed from 0044dde0
/// The map's deletion of a plain node (`thiscall(map, node)`): the node's key handed to the map's
/// slot +0x28, then the node freed.
pub fn delete_plain(e: &mut Engine, map: Ptr<LockFreeMap>, node: Ptr<HashListNode>) {
    let s = store(e);
    let key = s.get(e, node, HashListNode::key);
    e.vcall(map.addr(), RELEASE_KEY_SLOT, &args![key]);
    free(e, s, node.addr());
}

// Typed from 0044edd0
/// The map's deletion of a counted node (`thiscall(map, node)`): the node's key handed to the
/// map's slot +0x28 (read before the node is tested for null, as the exe does), then the node
/// deleted (`0044ed50`) unless null.
pub fn delete_counted(e: &mut Engine, map: Ptr<LockFreeMap>, node: Ptr<HashListNode>) {
    let s = store(e);
    let key = s.get(e, node, HashListNode::key);
    e.vcall(map.addr(), RELEASE_KEY_SLOT, &args![key]);
    if !node.is_null() {
        let _: Ptr<HashListNode> = typed_call!(FAMILY, 0x0044_ed50, delete(e, node, 1));
    }
}

// Typed from 004491c0
/// The link compare-and-swap (`cdecl(link, new, expected)`, `AL`): the interlocked exchange
/// (`0043b460`) of `expected` for `new` at `link`, the fence call (`0040fbe0`) after it; whether the
/// link held `expected`.
pub fn compare_and_swap(e: &mut Engine, link: Ptr, new: u32, expected: u32) -> bool {
    let held = typed_call!(
        dispatch::FAMILY,
        0x0043_b460,
        dispatch::refs::compare_exchange(e, link, expected as i32, new as i32)
    );
    let swapped = held as u32 == expected;
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    swapped
}

// Typed from 0044dec0
/// The node a marked pointer names, its mark cleared (`thiscall(this)`).
pub fn marked_node(e: &mut Engine, this: Ptr<BucketHead>) -> Ptr<HashListNode> {
    let s = store(e);
    s.get(e, this, BucketHead::head).node()
}

// Typed from 0044df00
/// [`marked_node`] again, under another name (`thiscall(this)`): the exe calls `0044dec0`.
pub fn marked_node_again(e: &mut Engine, this: Ptr<BucketHead>) -> Ptr<HashListNode> {
    typed_call!(FAMILY, 0x0044_dec0, marked_node(e, this))
}

// Typed from 0044df20
/// Whether the node is marked deleted (`thiscall(this)`): `0044dff0` on its link at +8.
pub fn is_deleted(e: &mut Engine, this: Ptr<HashListNode>) -> bool {
    typed_call!(
        FAMILY,
        0x0044_dff0,
        is_marked(e, HashListNode::next_link(this))
    )
}

// Typed from 0044dff0
/// Whether a marked pointer's mark is set (`thiscall(this)`).
pub fn is_marked(e: &mut Engine, this: Ptr<BucketHead>) -> bool {
    let s = store(e);
    s.get(e, this, BucketHead::head).is_marked()
}

// Typed from 0044e010
/// Sets or clears a marked pointer's mark (`thiscall(this, on)`, the low byte of `on`). Pathing's
/// search tags its own words with it, so the word may be any guest word.
pub fn set_mark(e: &mut Engine, this: Ptr<BucketHead>, on: bool) {
    let s = store(e);
    let word = s.get(e, this, BucketHead::head).word();
    let word = if on { word | MARK } else { word & !MARK };
    s.set(e, this, BucketHead::head, Marked(word));
}

/// The mark bit of a marked pointer.
const MARK: u32 = 1;
