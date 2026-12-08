//! A lighting property's (`BSShaderLightingProperty`, Xbox PDB) light list as the light passes keep
//! it: a light added to an object's property when the light's walk reaches the object
//! (`00b71560`: found again, it moves before the fence; new, it goes in), the light's place in the
//! list (`00b70340`), the insert before an item (`00b713c0`), a light taken out (`RemoveLight`
//! `00b717a0`), the list's count (`00b704b0`), and the property's constructor and deleting
//! destructor (`00b71720`, `00b71760`). A moving light runs the add for every object it reaches,
//! every frame it moves.
//!
//! Typed calls: the search the add makes (this family's `00b70340`, whose only caller is the add),
//! the list moves, adds and removals (this family's [`super::pointer_list`]),
//! the list item pool (the `draw_f` family's `0043a010`) and the light list's `RemoveAll` (the draw
//! family's `00b71300`). What stays by address: the shader property's constructor and destructor,
//! the sized free and `DebugBreak` (the exe's check that a removed light is gone).
//!
//! **Floats.** None worked out: the constructor stores the exe's 1.0.

use super::pointer_list;
use super::FAMILY;
use crate::{draw, draw_f};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The property's members (PC offsets): `iShaderPropertyType` (+0x1c), `iLastRenderPassState`
/// (+0x38), `lLightList` (+0x60: head, tail +0x64, count +0x68), `fForcedDarkness` (+0x6c),
/// `uiReferenceID` (+0x70), `bLightListChanged` (+0x74) and the fence (+0x78).
const PROPERTY_TYPE: u32 = 0x1c;
const LAST_PASS_STATE: u32 = 0x38;
const LIGHT_LIST: u32 = 0x60;
const LIST_TAIL: u32 = 4;
const LIST_COUNT: u32 = 8;
const FORCED_DARKNESS: u32 = 0x6c;
const REFERENCE_ID: u32 = 0x70;
const LIST_CHANGED: u32 = 0x74;
const FENCE: u32 = 0x78;
/// A list item: next (+0), previous (+4), element (+8).
const ITEM_PREVIOUS: u32 = 4;
const ITEM_ELEMENT: u32 = 8;
/// A shadow scene light's `bCastShadow` (+0xec).
const CAST_SHADOW: u32 = 0xec;
/// The property's vtable (`010ae7b0`) and the exe's 1.0.
const VTABLE: u32 = 0x010a_e7b0;
const ONE: u32 = 0x3f80_0000;
/// By address: `BSShaderProperty`'s constructor (`00ba8e50`) and destructor (`00baa0e0`), the
/// sized free (`00aa1460`, `cdecl(block, size)`) and the `DebugBreak` import (`00fdf0c8`).
const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;
const SHADER_PROPERTY_DESTRUCT: u32 = 0x00ba_a0e0;
const DEBUG_BREAK: u32 = 0x00fd_f0c8;

/// The light list's `RemoveAll` (the draw family's `00b71300`).
#[inline]
fn remove_all(e: &mut Engine, list: u32) {
    typed_call!(draw::FAMILY, 0x00b7_1300, draw::own::remove_all(e, list));
}

/// The search of [`find_light`]: the item holding `light` from the head while the count is at least
/// one (the head itself not checked for null, as in the exe), stopping at a null light.
fn search(e: &Engine, this: u32, light: u32) -> u32 {
    if e.mem.u32(this.wrapping_add(LIGHT_LIST + LIST_COUNT)) < 1 {
        return 0;
    }
    let mut item = e.mem.u32(this.wrapping_add(LIGHT_LIST));
    loop {
        let element = e.mem.u32(item.wrapping_add(ITEM_ELEMENT));
        if element == 0 {
            return 0;
        }
        if element == light {
            return item;
        }
        item = e.mem.u32(item);
        if item == 0 {
            return 0;
        }
    }
}

// Typed from 00b70340
/// The item holding a light (`thiscall(property, light, unused, out)`): `out` gets the item (0
/// without one); answers whether there is one.
pub fn find_light(e: &mut Engine, this: Ptr, light: u32, _unused: u32, out: Ptr) -> bool {
    e.mem.set_u32(out.addr(), 0);
    let item = search(e, this.addr(), light);
    if item != 0 {
        e.mem.set_u32(out.addr(), item);
    }
    item != 0
}

// Typed from 00b713c0
/// A new item holding the word at `light` put before `before` (`thiscall(list, before, light)`):
/// the head when `before` has no previous item; one more in the list.
pub fn insert_before(e: &mut Engine, this: Ptr, before: u32, light: Ptr) {
    let list = this.addr();
    let item = typed_call!(
        draw_f::FAMILY,
        0x0043_a010,
        draw_f::helpers::allocate_node(e, Ptr::new(list.wrapping_add(LIST_COUNT)))
    )
    .addr();
    let value = e.mem.u32(light.addr());
    e.mem.set_u32(item.wrapping_add(ITEM_ELEMENT), value);
    e.mem.set_u32(item, before);
    let previous = e.mem.u32(before.wrapping_add(ITEM_PREVIOUS));
    e.mem.set_u32(item.wrapping_add(ITEM_PREVIOUS), previous);
    if previous != 0 {
        e.mem.set_u32(previous, item);
    } else {
        e.mem.set_u32(list, item);
    }
    e.mem.set_u32(before.wrapping_add(ITEM_PREVIOUS), item);
    let count = e.mem.u32(list.wrapping_add(LIST_COUNT));
    e.mem
        .set_u32(list.wrapping_add(LIST_COUNT), count.wrapping_add(1));
}

// Typed from 00b71560
/// A light added to the property (`thiscall(property, light, word)`; the word starts the search's
/// out slot). Between a fence and its removal (a geometry's light pass): a light already listed
/// moves before the fence (its item, or the tail when the search left none), a new one is put
/// before it and the list marked changed. Without a fence: a new light goes at the tail; the list is
/// marked changed and a shadow light clears the passes' key.
pub fn add_light(e: &mut Engine, this: Ptr, light: u32, word: u32) {
    let property = this.addr();
    let fence = e.mem.u32(property.wrapping_add(FENCE));
    let list = property.wrapping_add(LIGHT_LIST);
    // The exe's two words: the light (passed by address to the adds) and the search's out slot.
    e.with_stack(8, |e, slots| {
        let light_slot = slots.addr();
        let item_slot = light_slot + 4;
        e.mem.set_u32(light_slot, light);
        e.mem.set_u32(item_slot, word);
        let found = typed_call!(
            FAMILY,
            0x00b7_0340,
            find_light(e, this, light, word, Ptr::new(item_slot))
        );
        if fence != 0 {
            if found {
                let mut item = e.mem.u32(item_slot);
                if item == 0 {
                    item = e.mem.u32(list.wrapping_add(LIST_TAIL));
                }
                typed_call!(
                    FAMILY,
                    0x00b7_02e0,
                    pointer_list::move_before(e, Ptr::new(list), item, fence)
                );
                return;
            }
            typed_call!(
                FAMILY,
                0x00b7_13c0,
                insert_before(e, Ptr::new(list), fence, Ptr::new(light_slot))
            );
            e.mem.set_u8(property.wrapping_add(LIST_CHANGED), 1);
            return;
        }
        if !found {
            typed_call!(
                FAMILY,
                0x00b5_8570,
                pointer_list::add_tail(e, Ptr::new(list), Ptr::new(light_slot))
            );
        }
        e.mem.set_u8(property.wrapping_add(LIST_CHANGED), 1);
        if e.mem.u8(light.wrapping_add(CAST_SHADOW)) != 0 {
            e.mem.set_u32(property.wrapping_add(LAST_PASS_STATE), 0);
        }
    });
}

// Typed from 00b717a0
/// `BSShaderLightingProperty::RemoveLight` (`thiscall(property, light)`): only without a fence:
/// the light taken out of the list (`00e7db70`, through the argument's slot), the list marked
/// changed and a shadow light clearing the passes' key; then, still without a fence, any item
/// still holding the light stops in `DebugBreak` (the exe's check).
pub fn remove_light(e: &mut Engine, this: Ptr, light: u32) {
    let property = this.addr();
    if e.mem.u32(property.wrapping_add(FENCE)) != 0 {
        return;
    }
    let list = property.wrapping_add(LIGHT_LIST);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), light);
        typed_call!(
            FAMILY,
            0x00e7_db70,
            pointer_list::remove_element(e, Ptr::new(list), slot)
        );
    });
    e.mem.set_u8(property.wrapping_add(LIST_CHANGED), 1);
    if e.mem.u8(light.wrapping_add(CAST_SHADOW)) != 0 {
        e.mem.set_u32(property.wrapping_add(LAST_PASS_STATE), 0);
    }
    if e.mem.u32(property.wrapping_add(FENCE)) != 0 {
        return;
    }
    let mut item = e.mem.u32(list);
    while item != 0 {
        let element = e.mem.u32(item.wrapping_add(ITEM_ELEMENT));
        item = e.mem.u32(item);
        if element == light {
            e.call(DEBUG_BREAK, &[]);
        }
    }
}

// Typed from 00b704b0
/// The light list's count's low 16 bits (`thiscall(property)`).
#[allow(clippy::cast_possible_truncation)]
pub fn light_count(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u32(this.addr().wrapping_add(LIGHT_LIST + LIST_COUNT)) as u16
}

// Typed from 00b71720
/// `BSShaderLightingProperty`'s constructor (`thiscall(property)`): the shader property part, the
/// class's vtable, an empty light list (then its `RemoveAll`), reference ID 0, forced darkness 1.0,
/// not changed, no fence, shader property type 1. Answers the property.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let property = this.addr();
    e.call(SHADER_PROPERTY_CONSTRUCT, &args![this]);
    e.mem.set_u32(property, VTABLE);
    let list = property.wrapping_add(LIGHT_LIST);
    e.mem.set_u32(list.wrapping_add(LIST_COUNT), 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list.wrapping_add(LIST_TAIL), 0);
    remove_all(e, list);
    e.mem.set_u32(property.wrapping_add(REFERENCE_ID), 0);
    e.mem.set_u32(property.wrapping_add(FORCED_DARKNESS), ONE);
    e.mem.set_u8(property.wrapping_add(LIST_CHANGED), 0);
    e.mem.set_u32(property.wrapping_add(FENCE), 0);
    e.mem.set_u32(property.wrapping_add(PROPERTY_TYPE), 1);
    this
}

// Typed from 00b71760
/// `BSShaderLightingProperty`'s deleting destructor (`thiscall(property, flags)`): the class's
/// vtable, the light list emptied twice (the class's destructor, then the list's own), the shader
/// property's destructor, then with bit 0 of the flags its 0x7c bytes freed. Answers the property.
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let property = this.addr();
    e.mem.set_u32(property, VTABLE);
    let list = property.wrapping_add(LIGHT_LIST);
    remove_all(e, list);
    remove_all(e, list);
    e.call(SHADER_PROPERTY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x7cu32)
        );
    }
    this
}

/// The clone's allocation (`00aa13e0`, `cdecl(size)`), the shader property's member copy
/// (`00ba8b10`, `thiscall(this, copy, process)`) and the property's slot +0xc8 (the copy).
const SHADER_PROPERTY_COPY: u32 = 0x00ba_8b10;
const SLOT_COPY_MEMBERS: u32 = 0xc8;

// Typed from 00b71800
/// The property's clone (`thiscall(property, process)`): a new 0x7c-byte property (none when the
/// allocation fails) made as the constructor makes one (inlined, in the exe's order), then the
/// shader property's member copy into it and the property's slot +0xc8 with it. Answers the copy.
pub fn clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x7cu32)
    );
    if block != 0 {
        e.call(SHADER_PROPERTY_CONSTRUCT, &args![block]);
        e.mem.set_u32(block, VTABLE);
        let list = block.wrapping_add(LIGHT_LIST);
        e.mem.set_u32(list.wrapping_add(LIST_COUNT), 0);
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list.wrapping_add(LIST_TAIL), 0);
        remove_all(e, list);
        e.mem.set_u32(block.wrapping_add(FORCED_DARKNESS), ONE);
        e.mem.set_u32(block.wrapping_add(REFERENCE_ID), 0);
        e.mem.set_u8(block.wrapping_add(LIST_CHANGED), 0);
        e.mem.set_u32(block.wrapping_add(PROPERTY_TYPE), 1);
        e.mem.set_u32(block.wrapping_add(FENCE), 0);
    }
    e.call(SHADER_PROPERTY_COPY, &args![this, block, process]);
    e.vcall(this.addr(), SLOT_COPY_MEMBERS, &args![block]);
    block
}
