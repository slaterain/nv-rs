//! The `NiTPointerList` removals the lights' and the renderer's lists share (every `NiPointer`
//! list of the exe uses the same bodies): the head (`00b602d0`), the tail (`00e7d5b0`), an item at a
//! position (`00e7d7f0`), the first item holding an element (`00e7db70`), and an item given back to
//! the item pool (`00e6e8a0`, and with its `NiPointer` let go `00e6e830`); the adds and the move the light
//! passes make on every pass over a light's or a property's list: a word at the tail (`00b58570`), an
//! `NiPointer` at the head (`00c1b4a0`), an item appended (`00b5a9a0`), an item moved before another
//! (`00b702e0`); and a lighting property's light list fence round each geometry's
//! light pass (`FenceAllLights` `00b718b0`, `RemoveFencedLights` `00b71600`).

use super::lists::{ITEM_ELEMENT, ITEM_NEXT, ITEM_PREVIOUS};
use super::FAMILY;
use crate::dispatch::layout::LightLock;
use crate::lights::{self, scene_light, ShadowSceneLight};
use crate::{dispatch, draw_f};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, typed_call, Engine};

/// A list's head (+0), tail (+4) and count (+8).
const LIST_HEAD: u32 = 0;
const LIST_TAIL: u32 = 4;
const LIST_COUNT: u32 = 8;
/// The item pool: its lock (`011c5f80`) and free list (`011c5f58`).
const POOL_LOCK: u32 = 0x011c_5f80;
const POOL_FREE_LIST: u32 = 0x011c_5f58;
/// A lighting property's light list (`lLightList`, +0x60), its changed byte (`bLightListChanged`,
/// +0x74), its fence (+0x78) and its last pass state (`iLastRenderPassState`, +0x38).
const LIGHT_LIST: u32 = 0x60;
const LIST_CHANGED: u32 = 0x74;
const FENCE: u32 = 0x78;
const LAST_PASS_STATE: u32 = 0x38;
/// The marker word the fence item holds (`011fa310`).
const FENCE_MARKER: u32 = 0x011f_a310;
/// A shadow scene light's `bCastShadow` (+0xec).
const CAST_SHADOW: u32 = 0xec;

/// The item pushed on the pool's free list under the pool's lock (`0040fbf0` with 0), its previous
/// cleared, as the exe inlines it.
fn push_free(e: &mut Engine, item: u32) {
    let lock = Ptr::<LightLock>::new(POOL_LOCK);
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, lock, 0u32)
    );
    e.mem.set_u32(item + ITEM_PREVIOUS, 0);
    let free = e.mem.u32(POOL_FREE_LIST);
    e.mem.set_u32(item + ITEM_NEXT, free);
    e.mem.set_u32(POOL_FREE_LIST, item);
    dispatch::refs::unlock_inline(e, lock);
}

/// The list's count down by one.
#[inline]
fn count_down(e: &mut Engine, list: u32) {
    let count = e.mem.u32(list + LIST_COUNT);
    e.mem.set_u32(list + LIST_COUNT, count.wrapping_sub(1));
}

// Typed from 00e6e8a0
/// A pointer list's item release (`thiscall(list, item)`, the list unread): the element cleared and
/// the item given back to the pool.
pub fn free_item(e: &mut Engine, _list: Ptr, item: Ptr) {
    let item = item.addr();
    e.mem.set_u32(item + ITEM_ELEMENT, 0);
    push_free(e, item);
}

// Typed from 00b602d0
/// `NiTPointerList` remove-head (`thiscall(list)`): the head's next becomes the head (its previous
/// cleared; the tail cleared instead when there is none), the item's element taken and cleared, the
/// item given back to the pool and the count down by one. Answers the element.
pub fn remove_head(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr();
    let item = e.mem.u32(list + LIST_HEAD);
    let next = e.mem.u32(item + ITEM_NEXT);
    e.mem.set_u32(list + LIST_HEAD, next);
    if next != 0 {
        e.mem.set_u32(next + ITEM_PREVIOUS, 0);
    } else {
        e.mem.set_u32(list + LIST_TAIL, 0);
    }
    let element = e.mem.u32(item + ITEM_ELEMENT);
    e.mem.set_u32(item + ITEM_ELEMENT, 0);
    push_free(e, item);
    count_down(e, list);
    element
}

// Typed from 00e7d5b0
/// `NiTPointerList` remove-tail (`thiscall(list)`): the tail's previous becomes the tail (its next
/// cleared; the head cleared instead when there is none), the item's element taken and cleared, the
/// item given back to the pool and the count down by one. Answers the element.
pub fn remove_tail(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr();
    let item = e.mem.u32(list + LIST_TAIL);
    let previous = e.mem.u32(item + ITEM_PREVIOUS);
    e.mem.set_u32(list + LIST_TAIL, previous);
    if previous != 0 {
        e.mem.set_u32(previous + ITEM_NEXT, 0);
    } else {
        e.mem.set_u32(list + LIST_HEAD, 0);
    }
    let element = e.mem.u32(item + ITEM_ELEMENT);
    e.mem.set_u32(item + ITEM_ELEMENT, 0);
    push_free(e, item);
    count_down(e, list);
    element
}

// Typed from 00e7d7f0
/// `NiTPointerList` remove at a position (`thiscall(list, position)`, the address of an item
/// pointer): at the head the position moves on and the head is removed; at the tail the position
/// becomes null and the tail is removed; otherwise the position moves on, the neighbours are linked
/// to each other, the item released (`00e6e8a0`) and the count down by one. Answers the element.
pub fn remove_at(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    let list = this.addr();
    let item = e.mem.u32(position.addr());
    if item == e.mem.u32(list + LIST_HEAD) {
        let next = e.mem.u32(item + ITEM_NEXT);
        e.mem.set_u32(position.addr(), next);
        return typed_call!(FAMILY, 0x00b6_02d0, remove_head(e, this));
    }
    if item == e.mem.u32(list + LIST_TAIL) {
        e.mem.set_u32(position.addr(), 0);
        return typed_call!(FAMILY, 0x00e7_d5b0, remove_tail(e, this));
    }
    let previous = e.mem.u32(item + ITEM_PREVIOUS);
    let next = e.mem.u32(item + ITEM_NEXT);
    e.mem.set_u32(position.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous + ITEM_NEXT, next);
    }
    if next != 0 {
        e.mem.set_u32(next + ITEM_PREVIOUS, previous);
    }
    let element = e.mem.u32(item + ITEM_ELEMENT);
    typed_call!(FAMILY, 0x00e6_e8a0, free_item(e, this, Ptr::new(item)));
    count_down(e, list);
    element
}

// Typed from 00e7db70
/// `NiTPointerList` remove of an element (`thiscall(list, element)`, the element's address): the
/// first item holding it removed at its position (`00e7d7f0`, the position in the argument's stack
/// slot) and what that answers; with none, the element.
pub fn remove_element(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    let wanted = e.mem.u32(element.addr());
    let mut item = e.mem.u32(this.addr() + LIST_HEAD);
    while item != 0 {
        if e.mem.u32(item + ITEM_ELEMENT) == wanted {
            return e.with_stack(4, |e, position| {
                e.mem.set_u32(position.addr(), item);
                typed_call!(FAMILY, 0x00e7_d7f0, remove_at(e, this, position))
            });
        }
        item = e.mem.u32(item + ITEM_NEXT);
    }
    e.mem.u32(element.addr())
}

// Typed from 00b718b0
/// `BSShaderLightingProperty::FenceAllLights` (`thiscall(this)`): any old fence item taken out of
/// the light list (`00e7db70` by the marker), a new item holding the marker put at the list's head
/// (`0043a010`), and that item kept as the fence.
pub fn fence_all_lights(e: &mut Engine, this: Ptr) {
    let list = this.addr() + LIGHT_LIST;
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), FENCE_MARKER);
        typed_call!(
            FAMILY,
            0x00e7_db70,
            remove_element(e, Ptr::new(list), local)
        );
    });
    let item = typed_call!(
        draw_f::FAMILY,
        0x0043_a010,
        draw_f::helpers::allocate_node(e, Ptr::new(list + LIST_COUNT))
    )
    .addr();
    e.mem.set_u32(item + ITEM_ELEMENT, FENCE_MARKER);
    e.mem.set_u32(item + ITEM_PREVIOUS, 0);
    let head = e.mem.u32(list + LIST_HEAD);
    e.mem.set_u32(item + ITEM_NEXT, head);
    if head != 0 {
        e.mem.set_u32(head + ITEM_PREVIOUS, item);
    } else {
        e.mem.set_u32(list + LIST_TAIL, item);
    }
    let count = e.mem.u32(list + LIST_COUNT);
    e.mem.set_u32(list + LIST_COUNT, count.wrapping_add(1));
    e.mem.set_u32(list + LIST_HEAD, item);
    e.mem.set_u32(this.addr() + FENCE, item);
}

// Typed from 00b71600
/// `BSShaderLightingProperty::RemoveFencedLights` (`thiscall(this, geometry)`): when the fence is
/// not the tail, the list is marked changed and every item after the fence removed (the head and
/// middle ones unlinked and given back to the pool inline, the tail through `00e7d5b0`), each light
/// losing the geometry (`ShadowSceneLight::RemoveTriGeom(geometry, 0)`) and a shadow caster clearing
/// the last pass state. Then the fence item itself is removed (`00e7d7f0`) and the fence cleared.
pub fn remove_fenced_lights(e: &mut Engine, this: Ptr, geometry: u32) {
    let t = this.addr();
    let list = t + LIGHT_LIST;
    let fence = e.mem.u32(t + FENCE);
    if fence != e.mem.u32(list + LIST_TAIL) {
        e.mem.set_u8(t + LIST_CHANGED, 1);
        let mut next = e.mem.u32(fence + ITEM_NEXT);
        while next != 0 {
            let head = e.mem.u32(list + LIST_HEAD);
            let item = next;
            let light = e.mem.u32(item + ITEM_ELEMENT);
            next = e.mem.u32(item + ITEM_NEXT);
            if item == head {
                let after = e.mem.u32(head + ITEM_NEXT);
                e.mem.set_u32(list + LIST_HEAD, after);
                if after != 0 {
                    e.mem.set_u32(after + ITEM_PREVIOUS, 0);
                } else {
                    e.mem.set_u32(list + LIST_TAIL, 0);
                }
                e.mem.set_u32(head + ITEM_ELEMENT, 0);
                push_free(e, head);
                count_down(e, list);
            } else if item == e.mem.u32(list + LIST_TAIL) {
                typed_call!(FAMILY, 0x00e7_d5b0, remove_tail(e, Ptr::new(list)));
            } else {
                let previous = e.mem.u32(item + ITEM_PREVIOUS);
                let after = e.mem.u32(item + ITEM_NEXT);
                if previous != 0 {
                    e.mem.set_u32(previous + ITEM_NEXT, after);
                }
                if after != 0 {
                    e.mem.set_u32(after + ITEM_PREVIOUS, previous);
                }
                e.mem.set_u32(item + ITEM_ELEMENT, 0);
                push_free(e, item);
                count_down(e, list);
            }
            typed_call!(
                lights::FAMILY,
                0x00ba_01a0,
                scene_light::remove_tri_geom(e, Ptr::<ShadowSceneLight>::new(light), geometry, 0)
            );
            if e.mem.u8(light + CAST_SHADOW) != 0 {
                e.mem.set_u32(t + LAST_PASS_STATE, 0);
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00e7_d7f0,
        remove_at(e, Ptr::new(list), Ptr::new(t + FENCE))
    );
    e.mem.set_u32(t + FENCE, 0);
}

/// An `NiPointer`'s count up, and down with the object deleted (its slot +4) at zero.
#[inline]
fn hold(e: &mut Engine, object: u32) {
    interlocked_increment(e, object + 4);
}

#[inline]
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object + 4) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// A new item from the item pool (the `draw_f` family's `0043a010`, on the list's count word).
#[inline]
fn new_item(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        draw_f::FAMILY,
        0x0043_a010,
        draw_f::helpers::allocate_node(e, Ptr::new(list + LIST_COUNT))
    )
    .addr()
}

// Typed from 00e6e830
/// A pointer list's or map's item release with its `NiPointer` (`thiscall(list, item)`, the list
/// unread): the element let go and cleared, the item given back to the pool.
pub fn delete_item(e: &mut Engine, _list: Ptr, item: Ptr) {
    let item = item.addr();
    let value = e.mem.u32(item + ITEM_ELEMENT);
    if value != 0 {
        release(e, value);
        e.mem.set_u32(item + ITEM_ELEMENT, 0);
    }
    push_free(e, item);
}

// Typed from 00b702e0
/// An item moved to just before another of the same list (`thiscall(list, item, before)`, the list
/// a head and a tail): nothing for the same item; the head and tail kept, the item unlinked from its
/// neighbours and linked between `before`'s previous item and `before`.
pub fn move_before(e: &mut Engine, this: Ptr, item: u32, before: u32) {
    if item == before {
        return;
    }
    let list = this.addr();
    if e.mem.u32(list + LIST_HEAD) == item {
        let next = e.mem.u32(item + ITEM_NEXT);
        e.mem.set_u32(list + LIST_HEAD, next);
    }
    if e.mem.u32(list + LIST_HEAD) == before {
        e.mem.set_u32(list + LIST_HEAD, item);
    }
    if e.mem.u32(list + LIST_TAIL) == item {
        let previous = e.mem.u32(item + ITEM_PREVIOUS);
        e.mem.set_u32(list + LIST_TAIL, previous);
    }
    let next = e.mem.u32(item + ITEM_NEXT);
    if next != 0 {
        let previous = e.mem.u32(item + ITEM_PREVIOUS);
        e.mem.set_u32(next + ITEM_PREVIOUS, previous);
    }
    let previous = e.mem.u32(item + ITEM_PREVIOUS);
    if previous != 0 {
        let next = e.mem.u32(item + ITEM_NEXT);
        e.mem.set_u32(previous + ITEM_NEXT, next);
    }
    let previous = e.mem.u32(before + ITEM_PREVIOUS);
    e.mem.set_u32(item + ITEM_PREVIOUS, previous);
    e.mem.set_u32(item + ITEM_NEXT, before);
    if previous != 0 {
        e.mem.set_u32(previous + ITEM_NEXT, item);
    }
    e.mem.set_u32(before + ITEM_PREVIOUS, item);
}

// Typed from 00b58570
/// A word added at a list's tail (`thiscall(list, element)`, the word's address): a new item from
/// the pool holding it, the old tail (if any) linked to it, one more, the item the tail (and the
/// head of an empty list).
pub fn add_tail(e: &mut Engine, this: Ptr, element: Ptr) {
    let list = this.addr();
    let item = new_item(e, list);
    let value = e.mem.u32(element.addr());
    e.mem.set_u32(item + ITEM_ELEMENT, value);
    e.mem.set_u32(item + ITEM_NEXT, 0);
    let tail = e.mem.u32(list + LIST_TAIL);
    e.mem.set_u32(item + ITEM_PREVIOUS, tail);
    let count = e.mem.u32(list + LIST_COUNT).wrapping_add(1);
    if tail != 0 {
        e.mem.set_u32(tail + ITEM_NEXT, item);
        e.mem.set_u32(list + LIST_COUNT, count);
    } else {
        e.mem.set_u32(list + LIST_COUNT, count);
        e.mem.set_u32(list + LIST_HEAD, item);
    }
    e.mem.set_u32(list + LIST_TAIL, item);
}

// Typed from 00c1b4a0
/// An `NiPointer` added at a list's head (`thiscall(list, pointer)`, the pointer's address): a new
/// item from the pool takes the object (an old one it held let go, the new one held), its previous
/// link cleared and its next the old head; the old head (or, with none, the tail) linked to it, one
/// more, the item the head.
pub fn add_head(e: &mut Engine, this: Ptr, element: Ptr) {
    let list = this.addr();
    let item = new_item(e, list);
    let held = e.mem.u32(item + ITEM_ELEMENT);
    let object = e.mem.u32(element.addr());
    if held != object {
        if held != 0 {
            release(e, held);
        }
        let object = e.mem.u32(element.addr());
        e.mem.set_u32(item + ITEM_ELEMENT, object);
        if object != 0 {
            hold(e, object);
        }
    }
    e.mem.set_u32(item + ITEM_PREVIOUS, 0);
    let head = e.mem.u32(list + LIST_HEAD);
    e.mem.set_u32(item + ITEM_NEXT, head);
    let head = e.mem.u32(list + LIST_HEAD);
    let count = e.mem.u32(list + LIST_COUNT).wrapping_add(1);
    if head != 0 {
        e.mem.set_u32(head + ITEM_PREVIOUS, item);
        e.mem.set_u32(list + LIST_COUNT, count);
    } else {
        e.mem.set_u32(list + LIST_COUNT, count);
        e.mem.set_u32(list + LIST_TAIL, item);
    }
    e.mem.set_u32(list + LIST_HEAD, item);
}

// Typed from 00b5a9a0
/// An item (its element untouched) appended at a list's tail (`thiscall(list, item)`): its next
/// cleared and its previous the old tail; the old tail (if any) linked to it, otherwise it is also
/// the head; one more.
pub fn append_item(e: &mut Engine, this: Ptr, item: Ptr) {
    let list = this.addr();
    let item = item.addr();
    e.mem.set_u32(item + ITEM_NEXT, 0);
    let tail = e.mem.u32(list + LIST_TAIL);
    e.mem.set_u32(item + ITEM_PREVIOUS, tail);
    let tail = e.mem.u32(list + LIST_TAIL);
    let count = e.mem.u32(list + LIST_COUNT).wrapping_add(1);
    if tail != 0 {
        e.mem.set_u32(tail + ITEM_NEXT, item);
    } else {
        e.mem.set_u32(list + LIST_HEAD, item);
    }
    e.mem.set_u32(list + LIST_COUNT, count);
    e.mem.set_u32(list + LIST_TAIL, item);
}
