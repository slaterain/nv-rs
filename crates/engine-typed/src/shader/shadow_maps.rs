//! The shader manager's (`011f91a8`) shadow maps as the shadow lights take and give them back: a
//! free map taken for a shadow light (`00b6d3f0`: from the free list's tail into the used list) and
//! a light's map given back (`00b6d4c0`: out of the used list into the free one). The scene node's
//! dynamic shadows (`UpdateDynamicShadows`) take one for each shadow light that has none, and a
//! light gives its map back when it stops casting shadows, is removed or is destroyed.
//!
//! Done in place: the `NiPointer` counts (`InterlockedIncrement` / `InterlockedDecrement` as direct
//! import calls). Typed calls: the free list's tail removal and the used list's removal by position
//! (the lights family's `00b9e850`, `00b9efa0`) and the lists' add at the tail (the cell references
//! family's `00a5a310`).
//!
//! **Floats.** None.

use crate::{cell_refs, lights};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::{args, typed_call, Engine};

/// The manager's lists of shadow maps (each an `NiTPointerList`: head, tail, count): the free ones
/// (+0x90, count +0x98) and the ones in use (+0x9c).
const FREE_MAPS: u32 = 0x90;
const FREE_COUNT: u32 = 0x98;
const USED_MAPS: u32 = 0x9c;
/// A list item's next (+0) and element (+8).
const ITEM_ELEMENT: u32 = 8;

/// An `NiPointer` let go: the count (+4) down, the object deleted (its slot +4) at zero.
fn release(e: &mut Engine, object: u32) {
    if interlocked_decrement(e, object.wrapping_add(4)) == 0 {
        e.vcall(object, 4, &args![]);
    }
}

/// The used list's add at the tail of the `NiPointer` at `slot` (the cell references family's
/// `00a5a310`).
fn add_used(e: &mut Engine, manager: u32, slot: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_a310,
        cell_refs::lighting::list_add_tail(e, manager.wrapping_add(USED_MAPS), slot)
    );
}

// Typed from 00b6d3f0
/// A free shadow map taken (`thiscall(manager)`): with free maps, the free list's tail taken into a
/// temporary `NiPointer` (`00b9e850`), held in a second one (the temporary let go), the map added
/// to the used list; the held map let go at the end. Answers the map (0 with none free).
pub fn take_map(e: &mut Engine, this: Ptr) -> u32 {
    let manager = this.addr();
    let mut map = 0u32;
    if e.mem.u32(manager.wrapping_add(FREE_COUNT)) != 0 {
        // The exe's two locals: the held `NiPointer` (passed by address to the add) and the
        // temporary the removal fills.
        map = e.with_stack(8, |e, frame| {
            let held = frame.addr();
            let temporary = held + 4;
            let out = typed_call!(
                lights::FAMILY,
                0x00b9_e850,
                lights::scene_light::pop_tail(
                    e,
                    Ptr::new(manager.wrapping_add(FREE_MAPS)),
                    Ptr::new(temporary)
                )
            );
            let taken = e.mem.u32(out.addr());
            if taken != 0 {
                e.mem.set_u32(held, taken);
                interlocked_increment(e, taken.wrapping_add(4));
            }
            let removed = e.mem.u32(temporary);
            if removed != 0 {
                release(e, removed);
            }
            add_used(e, manager, held);
            taken
        });
    }
    if map != 0 {
        release(e, map);
    }
    map
}

// Typed from 00b6d4c0
/// A light's shadow map given back (`thiscall(manager, map)`; nothing for none): the used list
/// walked from its head with the item's map held in a local `NiPointer` (the one held before let
/// go when it changes); at the map, the held map is added to the free list, the item removed by
/// position (`00b9efa0`, the removed map landing in the argument's own word, then let go) and the
/// walk ends. The held map is let go at the end.
pub fn give_back_map(e: &mut Engine, this: Ptr, map: u32) {
    if map == 0 {
        return;
    }
    let manager = this.addr();
    // The exe's words: the position, the held `NiPointer` and the argument's own word.
    e.with_stack(0xc, |e, frame| {
        let position = frame.addr();
        let held = position + 4;
        let argument = position + 8;
        e.mem.set_u32(argument, map);
        let mut current = 0u32;
        let mut item = e.mem.u32(manager.wrapping_add(USED_MAPS));
        e.mem.set_u32(position, item);
        while item != 0 {
            let element = e.mem.u32(item.wrapping_add(ITEM_ELEMENT));
            if current != element {
                if current != 0 {
                    release(e, current);
                }
                current = e.mem.u32(item.wrapping_add(ITEM_ELEMENT));
                e.mem.set_u32(held, current);
                if current != 0 {
                    interlocked_increment(e, current.wrapping_add(4));
                }
            }
            if current == e.mem.u32(argument) {
                e.mem.set_u32(position, item);
                typed_call!(
                    cell_refs::FAMILY,
                    0x00a5_a310,
                    cell_refs::lighting::list_add_tail(e, manager.wrapping_add(FREE_MAPS), held)
                );
                typed_call!(
                    lights::FAMILY,
                    0x00b9_efa0,
                    lights::lifetime::remove_pos(
                        e,
                        Ptr::new(manager.wrapping_add(USED_MAPS)),
                        Ptr::new(argument),
                        Ptr::new(position)
                    )
                );
                let removed = e.mem.u32(argument);
                if removed != 0 {
                    release(e, removed);
                }
                break;
            }
            item = e.mem.u32(item);
            if item == 0 {
                e.mem.set_u32(position, 0);
            }
        }
        if current != 0 {
            release(e, current);
        }
    });
}
