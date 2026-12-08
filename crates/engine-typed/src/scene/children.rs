//! A node's children: `NiNode::AttachChild` (`00a5ed10`) with the child array's first-free store
//! (`00a5eb20`), the detaches (`00a5d8f0`, `00a5d8a0` and the forms that hand the child back,
//! `00a5e780`, `00a5e690`) and the stores at an index (`00a5ee30`, `00a93ea0`).
//!
//! The children are counted pointers in an `NiTArray` at +0x9c (block +0xa0, capacity +0xa4, used
//! size +0xa6, count +0xa8, grow-by +0xaa). The array's own resize, store and remove (`0060bef0`,
//! `004b0310`, `00869260`: one body folded across many arrays) stay calls by address. A detach that
//! goes through the node's slot is a Rust call when the slot holds `NiNode`'s body.

use super::{passes, FAMILY};
use crate::scene;
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, typed_call, Engine};

/// The child array (+0x9c): its block (+0xa0), capacity (+0xa4), used size (+0xa6), count (+0xa8)
/// and grow-by (+0xaa).
const CHILDREN: u32 = 0x9c;
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_CAPACITY: u32 = 0xa4;
const CHILDREN_SIZE: u32 = 0xa6;
const CHILDREN_COUNT: u32 = 0xa8;
const CHILDREN_GROW_BY: u32 = 0xaa;
/// An object's parent (+0x18).
const PARENT: u32 = 0x18;
/// The array's resize (`0060bef0`, the new capacity), store at an index (`004b0310`, the index and
/// the address of the pointer) and remove (`00869260`, the word that gets the pointer and the index).
const ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const ARRAY_REMOVE_AT: u32 = 0x0086_9260;
/// The node's slots: the detach that hands the child back (+0xe4), the one by index (+0xec), the
/// store at an index (+0xf4).
const SLOT_DETACH_CHILD_OUT: u32 = 0xe4;
const SLOT_DETACH_CHILD_AT_OUT: u32 = 0xec;
const SLOT_SET_AT_OUT: u32 = 0xf4;

/// One more reference to `object` (its count at +4).
fn add_ref(e: &mut Engine, object: u32) {
    interlocked_increment(e, object.wrapping_add(4));
}

/// One reference fewer to `object`; at zero its `DeleteThis` (slot +4).
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn child_count(e: &Engine, node: u32) -> u32 {
    u32::from(e.mem.u16(node + CHILDREN_SIZE))
}

fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let base = e.mem.u32(node + CHILDREN_BASE);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

/// `child`'s `AttachParent` (`00a59d00`) with the node.
fn attach_parent(e: &mut Engine, child: u32, node: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_9d00,
        passes::attach_parent(e, Ptr::new(child), node)
    );
}

/// The array grown to `grow_by + at` when `at` is not below its capacity (`0060bef0`).
fn grow_for(e: &mut Engine, node: u32, at: u32) {
    if at >= u32::from(e.mem.u16(node + CHILDREN_CAPACITY)) {
        let grow_by = u32::from(e.mem.u16(node + CHILDREN_GROW_BY));
        e.call(
            ARRAY_SET_SIZE,
            &args![node + CHILDREN, grow_by.wrapping_add(at)],
        );
    }
}

/// The node's slot `slot` with `words` and the address of a local cleared first (the child handed
/// back), then the local's object released: the shape of the three plain detaches. `typed` runs
/// instead of the slot when it holds `body`.
fn through_slot(
    e: &mut Engine,
    node: u32,
    slot: u32,
    body: u32,
    words: &[u32],
    typed: fn(&mut Engine, Ptr, &[u32], u32),
) {
    e.with_stack(4, |e, word| {
        let word = word.addr();
        e.mem.set_u32(word, 0);
        if slot_target(e, node, slot) == body {
            typed(e, Ptr::new(node), words, word);
        } else {
            let mut call = words.to_vec();
            call.push(word);
            e.vcall(node, slot, &call);
        }
        let held = e.mem.u32(word);
        if held != 0 {
            release(e, held);
        }
    });
}

/// `out` gets `child` (the object there released, the child counted), then the reference the
/// detach held on the child is given up.
fn hand_back(e: &mut Engine, out: u32, child: u32) {
    let old = e.mem.u32(out);
    if old != child {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(out, child);
        if child == 0 {
            return;
        }
        add_ref(e, child);
    }
    if child != 0 {
        release(e, child);
    }
}

/// `out` cleared, its object released, when nothing is handed back.
fn clear_hand_back(e: &mut Engine, out: u32) {
    let old = e.mem.u32(out);
    if old != 0 {
        release(e, old);
        e.mem.set_u32(out, 0);
    }
}

/// The child at `index` taken out of the array (`00869260` into a local holding `held`, whose
/// object is then released), its parent cleared first.
fn remove_at(e: &mut Engine, node: u32, index: u32, held: u32, child: u32) {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, held);
        e.mem.set_u32(child + PARENT, 0);
        e.call(ARRAY_REMOVE_AT, &args![node + CHILDREN, slot, index]);
        let removed = e.mem.u32(slot);
        if removed != 0 {
            release(e, removed);
        }
    });
}

// Typed from 00a5ed10
/// `NiNode::AttachChild` (`thiscall(this, child, first_available)`): nothing for a null child.
/// The child counted, given the node as parent (`00a59d00`), and stored through a counted local:
/// with the flag's low byte in the first free slot (`00a5eb20`); otherwise at the used size, the
/// array grown first when full. Both references are then given up.
pub fn attach_child(e: &mut Engine, this: Ptr, child: u32, first_available: u32) {
    if child == 0 {
        return;
    }
    let node = this.addr();
    add_ref(e, child);
    attach_parent(e, child, this);
    e.with_stack(4, |e, temp| {
        e.mem.set_u32(temp.addr(), child);
        add_ref(e, child);
        if first_available & 0xff != 0 {
            typed_call!(
                FAMILY,
                0x00a5_eb20,
                add_first_empty(e, Ptr::new(node + CHILDREN), temp)
            );
        } else {
            let size = child_count(e, node);
            grow_for(e, node, size);
            typed_call!(
                scene::FAMILY,
                0x004b_0310,
                scene::containers::object_array_set_at(e, Ptr::new(node + CHILDREN), size, temp)
            );
        }
    });
    release(e, child);
    release(e, child);
}

// Typed from 00a5eb20
/// The child array's store in the first free slot (`thiscall(array, element)`, the address of a
/// counted pointer): `0xffffffff` for a null one. The first null slot below the used size takes it,
/// counted, and the count (+0xc) rises; that index is the answer. Without one, the array grows when
/// the used size (read before the search) reached the capacity (`0060bef0`) and the pointer is
/// stored at the used size (`004b0310`), which is the answer.
pub fn add_first_empty(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    let array = this.addr();
    let value = e.mem.u32(element.addr());
    if value == 0 {
        return 0xffff_ffff;
    }
    let size = e.mem.u16(array + (CHILDREN_SIZE - CHILDREN));
    let mut index: u16 = 0;
    while index < e.mem.u16(array + (CHILDREN_SIZE - CHILDREN)) {
        let base = e.mem.u32(array + (CHILDREN_BASE - CHILDREN));
        let slot = base.wrapping_add(u32::from(index).wrapping_mul(4));
        if e.mem.u32(slot) == 0 {
            // The slot is null, so the assignment's release of the old object never runs.
            let new = e.mem.u32(element.addr());
            e.mem.set_u32(slot, new);
            if new != 0 {
                add_ref(e, new);
            }
            let count_at = array + (CHILDREN_COUNT - CHILDREN);
            let count = e.mem.u16(count_at).wrapping_add(1);
            e.mem.set_u16(count_at, count);
            return u32::from(index);
        }
        index = index.wrapping_add(1);
    }
    let size = u32::from(size);
    if size >= u32::from(e.mem.u16(array + (CHILDREN_CAPACITY - CHILDREN))) {
        let grow_by = u32::from(e.mem.u16(array + (CHILDREN_GROW_BY - CHILDREN)));
        e.call(ARRAY_SET_SIZE, &args![array, grow_by.wrapping_add(size)]);
    }
    typed_call!(
        scene::FAMILY,
        0x004b_0310,
        scene::containers::object_array_set_at(e, Ptr::new(array), size, element)
    );
    size
}

/// [`detach_child_out`] with the slot's words.
fn detach_child_out_words(e: &mut Engine, node: Ptr, words: &[u32], out: u32) {
    typed_call!(
        FAMILY,
        0x00a5_e780,
        detach_child_out(e, node, words[0], out)
    );
}

/// [`detach_child_at_out`] with the slot's words.
fn detach_child_at_out_words(e: &mut Engine, node: Ptr, words: &[u32], out: u32) {
    typed_call!(
        FAMILY,
        0x00a5_e690,
        detach_child_at_out(e, node, words[0], out)
    );
}

/// [`set_at`] with the slot's words.
fn set_at_words(e: &mut Engine, node: Ptr, words: &[u32], out: u32) {
    typed_call!(
        FAMILY,
        0x00a5_ee30,
        set_at(e, node, words[0], words[1], out)
    );
}

// Typed from 00a5d8f0
/// `NiNode::DetachChild` (`thiscall(this, child)`): the node's slot +0xe4 (`00a5e780` for a plain
/// node) with the child and a local cleared first, then the local's object released.
pub fn detach_child(e: &mut Engine, this: Ptr, child: u32) {
    through_slot(
        e,
        this.addr(),
        SLOT_DETACH_CHILD_OUT,
        0x00a5_e780,
        &[child],
        detach_child_out_words,
    );
}

// Typed from 00a5d8a0
/// `NiNode::DetachChildAt` (`thiscall(this, index)`): the node's slot +0xec (`00a5e690` for a plain
/// node) with the index and a local cleared first, then the local's object released.
pub fn detach_child_at(e: &mut Engine, this: Ptr, index: u32) {
    through_slot(
        e,
        this.addr(),
        SLOT_DETACH_CHILD_AT_OUT,
        0x00a5_e690,
        &[index],
        detach_child_at_out_words,
    );
}

// Typed from 00a93ea0
/// `NiNode::SetAt` without the hand-back (`thiscall(this, index, child)`): the node's slot +0xf4
/// (`00a5ee30` for a plain node) with both and a local cleared first, then the local's object (the
/// child that was there) released.
pub fn set_at_dropping(e: &mut Engine, this: Ptr, index: u32, child: u32) {
    through_slot(
        e,
        this.addr(),
        SLOT_SET_AT_OUT,
        0x00a5_ee30,
        &[index, child],
        set_at_words,
    );
}

// Typed from 00a5e690
/// `NiNode::DetachChildAt` with the hand-back (`thiscall(this, index, out)`): an index past the
/// used size clears `out`. Otherwise the child there (when not null) is counted, loses its parent
/// and is removed (`00869260`); `out` gets it.
pub fn detach_child_at_out(e: &mut Engine, this: Ptr, index: u32, out: u32) {
    let node = this.addr();
    if index >= child_count(e, node) {
        clear_hand_back(e, out);
        return;
    }
    let child = child_at(e, node, index);
    if child != 0 {
        add_ref(e, child);
        remove_at(e, node, index, index, child);
    }
    hand_back(e, out, child);
}

// Typed from 00a5e780
/// `NiNode::DetachChild` with the hand-back (`thiscall(this, child, out)`): the children looked
/// through, each counted while it is looked at; the one found loses its parent, is removed
/// (`00869260`) and goes to `out`. Not found clears `out`.
pub fn detach_child_out(e: &mut Engine, this: Ptr, child: u32, out: u32) {
    let node = this.addr();
    let mut index = 0;
    while index < child_count(e, node) {
        let current = child_at(e, node, index);
        if current != 0 {
            add_ref(e, current);
            if current == child {
                remove_at(e, node, index, child, current);
                let old = e.mem.u32(out);
                if old != current {
                    if old != 0 {
                        release(e, old);
                    }
                    e.mem.set_u32(out, current);
                    add_ref(e, current);
                }
                release(e, current);
                return;
            }
            release(e, current);
        }
        index += 1;
    }
    clear_hand_back(e, out);
}

// Typed from 00a5ee30
/// `NiNode::SetAt` (`thiscall(this, index, child, out)`): the new child (when not null) gets the
/// node as parent (`00a59d00`) and is stored through a counted local (`004b0310`). Within the used
/// size the old child there is counted and loses its parent first, and `out` gets it; past it the
/// array grows when the index reached the capacity, and `out` is cleared.
pub fn set_at(e: &mut Engine, this: Ptr, index: u32, child: u32, out: u32) {
    let node = this.addr();
    let inside = child_count(e, node) > index;
    let old = if inside {
        let old = child_at(e, node, index);
        if old != 0 {
            add_ref(e, old);
            e.mem.set_u32(old + PARENT, 0);
        }
        old
    } else {
        0
    };
    if child != 0 {
        attach_parent(e, child, this);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), child);
        if child != 0 {
            add_ref(e, child);
        }
        if !inside {
            grow_for(e, node, index);
        }
        typed_call!(
            scene::FAMILY,
            0x004b_0310,
            scene::containers::object_array_set_at(e, Ptr::new(node + CHILDREN), index, slot)
        );
    });
    if child != 0 {
        release(e, child);
    }
    if inside {
        hand_back(e, out, old);
    } else {
        clear_hand_back(e, out);
    }
}
