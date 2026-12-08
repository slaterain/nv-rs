//! A shadow scene light's geometry list kept between walks and let go, and the light's own end:
//! the fence set-up before a walk (`00b9fba0`: a marker shape at the list's head, the fence on its
//! item), the removal of the geometries left behind the fence after it (`00ba02b0`), the cull of
//! every geometry of a light gone dark (`00b9ef30`), the geometry list's removals by position and
//! by element (`00b9efa0`, `00b9fcc0`), the lighting property's first light (`GetFirstLight`
//! `00b70490`), the shadow fade's target (`00b9bb10`), the light's destructor and its deleting form
//! (`00b9f0c0`, `00ba00e0`) and its arrays' (`00b9e8f0`, `00b9e920`). Lights come and go with every
//! shot fired (muzzle flashes, glowing projectiles), so the destructors are on the fights' path.
//!
//! Done in place: the `NiPointer` counts (`InterlockedIncrement` / `InterlockedDecrement` as direct
//! import calls). Typed calls: the head and tail removals and `RemoveTriGeom` (this family's), the
//! property's light removal, the list's add at the head, the item free and the lists' `RemoveAll`
//! (the scene node family's), the shadow map's return (the shader family's). What stays by
//! address: the allocation, `NiTriShape`'s constructor, the pooled string and the name setter
//! (`00a5b690` is overridable), the sized free, the memory manager's `Deallocate` (overridable),
//! and the arrays' frees through their vtables.
//!
//! **Floats.** Only the shadow fade's target (`00b9bb10`, from the shadow preparation on the main
//! thread): plain `f32`, each step and store the exe's in its order (the main thread's 24-bit
//! precision rounds each to a float), the `double` limit compared exactly.

use super::scene_light::{pop_head, pop_tail, release, remove_tri_geom};
use super::{ShadowSceneLight, FAMILY};
use crate::{scene_node, shader};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::types::{NiTListItem, NiTPointerList};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The light's members (PC offsets): `lGeomList` (+0xe0), `spSpecularAttenuationTexture` (+0xf0),
/// `spLight` (+0xf8), the shadow map (+0x10c), the view-cull word (+0x110), `spFrustumVis`
/// (+0x114), `spShadowScene` (+0x128), `lRootList` (+0x12c), the fence (+0x138) and its marker
/// shape (+0x13c), `spShadowCamera` (+0x140), `spShadowAccumulator` (+0x20c) and the three arrays
/// (+0x210, +0x220, +0x230).
const GEOMETRY_LIST: u32 = 0xe0;
const ROOT_LIST: u32 = 0x12c;
const FENCE: u32 = 0x138;
const FENCE_SHAPE: u32 = 0x13c;
const SHADOW_MAP: u32 = 0x10c;
const FRUSTUM_CULL: u32 = 0x110;
/// The shadow dimmer's target (+0xd8) and elapsed time (+0xdc).
const FADE_TARGET: u32 = 0xd8;
const FADE_ELAPSED: u32 = 0xdc;
/// A geometry's lighting property (+0xa8, its type at +0x1c).
const GEOMETRY_PROPERTY: u32 = 0xa8;
const PROPERTY_TYPE: u32 = 0x1c;
/// An array's free slot (+8).
const SLOT_ARRAY_FREE: u32 = 8;
/// The vtables: the light's (`010b7eb8`), `NiRefObject`'s (`0101dce4`), the rooms' and portals'
/// arrays' (`010b7ea8`, its free slot read from `010b7eb0`) and the nodes' array's (`0101a8e8`, its
/// free slot read from `0101a8f0`); `NiRefObject`'s live count (`011f4400`).
const LIGHT_VTABLE: u32 = 0x010b_7eb8;
const REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const ARRAY_VTABLE: u32 = 0x010b_7ea8;
const ARRAY_FREE_SLOT: u32 = 0x010b_7eb0;
const NODES_ARRAY_VTABLE: u32 = 0x0101_a8e8;
const NODES_ARRAY_FREE_SLOT: u32 = 0x0101_a8f0;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
/// By address: the allocation (`00aa13e0`, `cdecl(size)`), `NiTriShape`'s constructor (`00a74480`,
/// `thiscall(this, data)`), the pooled string (`00a5b690`, `cdecl(text)`, overridable), the name
/// setter (`00a5b950`, `thiscall(object, &name)`), the sized free (`00aa1460`, `cdecl(block,
/// size)`) and the memory manager (`011f6238`) with its `Deallocate` (`00aa4060`, overridable).
/// The renderer (`011f91a8`), whose shadow map release is the shader family's (`00b6d4c0`).
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const FIXED_STRING: u32 = 0x00a5_b690;
const SET_NAME: u32 = 0x00a5_b950;
const RENDERER: u32 = 0x011f_91a8;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The marker shape's name (`010b7ec0`) and the pooled empty string, never counted (`0109b220`).
const FENCE_SHAPE_NAME: u32 = 0x010b_7ec0;
const EMPTY_STRING: u32 = 0x0109_b220;
/// The shadow fade: its time (`011ad834`) and the `double` below which the elapsed share is 0
/// (`01012060`).
const FADE_TIME: u32 = 0x011a_d834;
const FADE_FLOOR: u32 = 0x0101_2060;

/// An item's next item and element.
#[inline]
fn next_of(e: &Engine, item: u32) -> u32 {
    e.get(Ptr::<NiTListItem>::new(item), NiTListItem::m_pkNext)
}

#[inline]
fn element_of(e: &Engine, item: u32) -> u32 {
    e.get(Ptr::<NiTListItem>::new(item), NiTListItem::m_element)
}

/// The counted list's `RemoveAll` (the scene node family's `00e74d40`).
#[inline]
fn remove_all(e: &mut Engine, list: u32) {
    typed_call!(
        scene_node::FAMILY,
        0x00e7_4d40,
        scene_node::lists::remove_all(e, Ptr::new(list))
    );
}

/// An `NiPointer` let go when it holds an object.
#[inline]
fn release_held(e: &mut Engine, object: u32) {
    if object != 0 {
        release(e, object);
    }
}

/// The `NiPointer` at `slot` let go and cleared when it holds an object.
fn release_and_clear(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        release(e, object);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00b9ef30
/// A dark or culled light's geometries let go (`thiscall(light)`): each geometry of `lGeomList`
/// whose lighting property has a type of 1 to 12 drops the light from that property
/// (`RemoveLight`); then `lGeomList` and `lRootList` are emptied.
pub fn cull_lit(e: &mut Engine, this: Ptr<ShadowSceneLight>) {
    let list = this.addr().wrapping_add(GEOMETRY_LIST);
    let mut item = e.mem.u32(list);
    while item != 0 {
        let geometry = element_of(e, item);
        item = next_of(e, item);
        if geometry == 0 {
            continue;
        }
        let property = e.mem.u32(geometry.wrapping_add(GEOMETRY_PROPERTY));
        if property != 0
            && e.mem
                .u32(property.wrapping_add(PROPERTY_TYPE))
                .wrapping_sub(1)
                <= 0xb
        {
            typed_call!(
                scene_node::FAMILY,
                0x00b7_17a0,
                scene_node::property::remove_light(e, Ptr::new(property), this.addr())
            );
        }
    }
    remove_all(e, list);
    remove_all(e, this.addr().wrapping_add(ROOT_LIST));
}

// Typed from 00b9fba0
/// The geometry list's fence set up before a walk (`thiscall(light)`): the first time, a marker
/// `NiTriShape` (0xc4 bytes, no data; none when the allocation fails) is assigned to the marker
/// `NiPointer` and named from `010b7ec0` (the pooled name let go after). The marker is added at the
/// list's head and the fence is the new head item.
pub fn set_up_fence(e: &mut Engine, this: Ptr<ShadowSceneLight>) {
    let light = this.addr();
    let slot = light.wrapping_add(FENCE_SHAPE);
    if e.mem.u32(slot) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xc4u32)
        );
        let shape = if block != 0 {
            e.call(TRI_SHAPE_CONSTRUCT, &args![block, 0u32]).u32()
        } else {
            0
        };
        let old = e.mem.u32(slot);
        if old != shape {
            release_held(e, old);
            e.mem.set_u32(slot, shape);
            if shape != 0 {
                interlocked_increment(e, shape.wrapping_add(4));
            }
        }
        let name = e.call(FIXED_STRING, &args![FENCE_SHAPE_NAME]).u32();
        e.with_stack(4, |e, handle| {
            e.mem.set_u32(handle.addr(), name);
            let shape = e.mem.u32(slot);
            e.call(SET_NAME, &args![shape, handle]);
            let name = e.mem.u32(handle.addr());
            if name != e.global::<u32>(EMPTY_STRING) {
                interlocked_decrement(e, name.wrapping_sub(8));
            }
        });
    }
    let list = light.wrapping_add(GEOMETRY_LIST);
    typed_call!(
        scene_node::FAMILY,
        0x00c1_b4a0,
        scene_node::pointer_list::add_head(e, Ptr::new(list), Ptr::new(slot))
    );
    let head = e.mem.u32(list);
    e.mem.set_u32(light.wrapping_add(FENCE), head);
}

// Typed from 00ba02b0
/// The geometries left behind the fence after a walk removed (`thiscall(light)`): from the fence
/// item on (the next item read before each removal), each geometry goes with its item
/// (`RemoveTriGeom`); then the fence is cleared.
pub fn remove_behind_fence(e: &mut Engine, this: Ptr<ShadowSceneLight>) {
    let light = this.addr();
    let mut item = e.mem.u32(light.wrapping_add(FENCE));
    while item != 0 {
        let geometry = element_of(e, item);
        let next = next_of(e, item);
        if geometry != 0 {
            typed_call!(
                FAMILY,
                0x00ba_01a0,
                remove_tri_geom(e, this, geometry, item)
            );
        }
        item = next;
    }
    e.mem.set_u32(light.wrapping_add(FENCE), 0);
}

// Typed from 00b9efa0
/// `NiTPointerList<NiPointer>::RemovePos` (`thiscall(list, out, position)`): the item at the
/// position (a word the caller holds) taken out into the `NiPointer` `out`, the position moved to
/// the next item. The head and the tail go through their own removals; any other item is unlinked,
/// its element held over the item's free, the count lowered, then held in `out` (the temporary let
/// go). Answers `out`.
pub fn remove_pos(e: &mut Engine, this: Ptr<NiTPointerList>, out: Ptr, position: Ptr) -> Ptr {
    let list = this.addr();
    let item = e.mem.u32(position.addr());
    if item == e.get(this, NiTPointerList::m_pkHead) {
        let next = next_of(e, item);
        e.mem.set_u32(position.addr(), next);
        return typed_call!(FAMILY, 0x00b9_e7c0, pop_head(e, this, out));
    }
    if item == e.get(this, NiTPointerList::m_pkTail) {
        e.mem.set_u32(position.addr(), 0);
        return typed_call!(FAMILY, 0x00b9_e850, pop_tail(e, this, out));
    }
    let at = Ptr::<NiTListItem>::new(item);
    let previous = e.get(at, NiTListItem::m_pkPrev);
    let next = e.get(at, NiTListItem::m_pkNext);
    e.mem.set_u32(position.addr(), next);
    if previous != 0 {
        e.set(
            Ptr::<NiTListItem>::new(previous),
            NiTListItem::m_pkNext,
            next,
        );
    }
    if next != 0 {
        e.set(
            Ptr::<NiTListItem>::new(next),
            NiTListItem::m_pkPrev,
            previous,
        );
    }
    let element = e.get(at, NiTListItem::m_element);
    if element != 0 {
        interlocked_increment(e, element.wrapping_add(4));
    }
    typed_call!(
        scene_node::FAMILY,
        0x00e6_e830,
        scene_node::pointer_list::delete_item(e, Ptr::new(list), Ptr::new(item))
    );
    let count = e.get(this, NiTPointerList::m_uiCount).wrapping_sub(1);
    e.set(this, NiTPointerList::m_uiCount, count);
    e.mem.set_u32(out.addr(), element);
    if element != 0 {
        interlocked_increment(e, element.wrapping_add(4));
        release(e, element);
    }
    out
}

// Typed from 00b9fcc0
/// `NiTPointerList<NiPointer>::Remove` (`thiscall(list, out, element)`, the element's address): the
/// first item from the head holding the element is taken out ([`remove_pos`], into a temporary
/// `NiPointer`), `out` then holds what was removed (or, with none found, the element asked for), and
/// the temporary is let go. Answers `out`.
pub fn remove(e: &mut Engine, this: Ptr<NiTPointerList>, out: Ptr, element: Ptr) -> Ptr {
    let wanted = e.mem.u32(element.addr());
    let mut item = e.get(this, NiTPointerList::m_pkHead);
    while item != 0 && element_of(e, item) != wanted {
        item = next_of(e, item);
    }
    let found = item;
    // The exe's two locals, passed by address to the removal: the temporary and the position.
    e.with_stack(8, |e, locals| {
        let temporary = locals.addr();
        let position = temporary + 4;
        e.mem.set_u32(position, found);
        let source = if found != 0 {
            typed_call!(
                FAMILY,
                0x00b9_efa0,
                remove_pos(e, this, Ptr::new(temporary), Ptr::new(position))
            )
            .addr()
        } else {
            element.addr()
        };
        let value = e.mem.u32(source);
        e.mem.set_u32(out.addr(), value);
        if value != 0 {
            interlocked_increment(e, value.wrapping_add(4));
        }
        if found != 0 {
            let removed = e.mem.u32(temporary);
            release_held(e, removed);
        }
    });
    out
}

// Typed from 00b70490
/// `BSShaderLightingProperty::GetFirstLight` (`thiscall(property, iterator)`): the iterator gets
/// the light list's head; with one it moves on to the next item and the head's light is answered,
/// else 0.
pub fn first_light(e: &mut Engine, this: Ptr, iterator: Ptr) -> u32 {
    let head = e.mem.u32(this.addr().wrapping_add(0x60));
    e.mem.set_u32(iterator.addr(), head);
    if head == 0 {
        return 0;
    }
    let next = next_of(e, head);
    e.mem.set_u32(iterator.addr(), next);
    element_of(e, head)
}

// Typed from 00b9bb10
/// The shadow fade's new target (`thiscall(light, target, restart)`): nothing for the same target
/// (a NaN never is). Otherwise the elapsed time restarts: the fade time with `restart`, else the
/// fade time times one less the share already gone (the elapsed time over the fade time, stored,
/// 0 below the `double` at `01012060`, at most 1; a NaN kept). The target is stored as the exe's
/// `FLD`/`FSTP` stores it (a signalling NaN made quiet).
pub fn set_fade_target(e: &mut Engine, this: Ptr<ShadowSceneLight>, target: u32, restart: u8) {
    let light = this.addr();
    let current = e.mem.f32(light.wrapping_add(FADE_TARGET));
    if f32::from_bits(target) == current {
        return;
    }
    let elapsed = if restart != 0 {
        1.0f32.to_bits()
    } else {
        let time = e.global::<f32>(FADE_TIME);
        let share = e.mem.f32(light.wrapping_add(FADE_ELAPSED)) / time;
        let share = if f64::from(share) < e.global::<f64>(FADE_FLOOR) {
            0.0
        } else {
            share
        };
        let share = if 1.0 < share { 1.0 } else { share };
        (time * (1.0 - share)).to_bits()
    };
    e.mem.set_u32(light.wrapping_add(FADE_ELAPSED), elapsed);
    e.mem
        .set_u32(light.wrapping_add(FADE_TARGET), x87_quiet_bits(target));
}

/// The rooms' and portals' arrays' destructor body (`010b7ea8`): the vtable, then a buffer freed
/// through the function at `010b7eb0` and the buffer, capacity and count cleared.
fn array_destruct_body(e: &mut Engine, array: u32, vtable: u32, free_slot: u32) {
    let buffer = e.mem.u32(array.wrapping_add(4));
    e.mem.set_u32(array, vtable);
    if buffer != 0 {
        let free = e.global::<u32>(free_slot);
        e.call(free, &args![array, buffer]);
        for offset in [4u32, 0xc, 8] {
            e.mem.set_u32(array.wrapping_add(offset), 0);
        }
    }
}

// Typed from 00b9e8f0
/// The rooms' and portals' arrays' destructor (`fastcall(array)`).
pub fn array_destruct(e: &mut Engine, this: Ptr) {
    array_destruct_body(e, this.addr(), ARRAY_VTABLE, ARRAY_FREE_SLOT);
}

// Typed from 00b9e920
/// That array's deleting destructor (`thiscall(array, flags)`): the destructor body, then with bit
/// 0 of the flags the array given back to the memory manager. Answers the array.
pub fn array_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    array_destruct_body(e, this.addr(), ARRAY_VTABLE, ARRAY_FREE_SLOT);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b9f0c0
/// `ShadowSceneLight`'s destructor (`thiscall(light)`): the class's vtable, its geometries let go
/// ([`cull_lit`]); the `NiPointer`s let go and cleared (the shadow map first handed to the
/// renderer's release), the view-cull word and the fence cleared; the three arrays' buffers freed
/// through their own free slots; then the members' destructors, last first: the arrays' bodies
/// (their buffers already gone), the `NiPointer`s (all clear by now), the root and geometry lists
/// emptied; last `NiRefObject`'s vtable and one live object fewer.
pub fn destruct(e: &mut Engine, this: Ptr<ShadowSceneLight>) {
    let light = this.addr();
    let at = |offset: u32| light.wrapping_add(offset);
    e.mem.set_u32(light, LIGHT_VTABLE);
    typed_call!(FAMILY, 0x00b9_ef30, cull_lit(e, this));
    release_and_clear(e, at(0xf0));
    release_and_clear(e, at(0xf8));
    let map = e.mem.u32(at(SHADOW_MAP));
    if map != 0 {
        let renderer = e.global::<u32>(RENDERER);
        typed_call!(
            shader::FAMILY,
            0x00b6_d4c0,
            shader::shadow_maps::give_back_map(e, Ptr::new(renderer), map)
        );
    }
    release_and_clear(e, at(SHADOW_MAP));
    e.mem.set_u16(at(FRUSTUM_CULL), 0);
    for offset in [0x114u32, 0x140, 0x128, 0x20c] {
        release_and_clear(e, at(offset));
    }
    e.mem.set_u32(at(FENCE), 0);
    release_and_clear(e, at(FENCE_SHAPE));
    for offset in [0x210u32, 0x220, 0x230] {
        let array = at(offset);
        let buffer = e.mem.u32(array.wrapping_add(4));
        if buffer != 0 {
            e.vcall(array, SLOT_ARRAY_FREE, &args![buffer]);
            for word in [4u32, 0xc, 8] {
                e.mem.set_u32(array.wrapping_add(word), 0);
            }
        }
    }
    array_destruct_body(e, at(0x230), NODES_ARRAY_VTABLE, NODES_ARRAY_FREE_SLOT);
    array_destruct_body(e, at(0x220), ARRAY_VTABLE, ARRAY_FREE_SLOT);
    array_destruct_body(e, at(0x210), ARRAY_VTABLE, ARRAY_FREE_SLOT);
    for offset in [0x20cu32, 0x140, 0x13c] {
        let object = e.mem.u32(at(offset));
        release_held(e, object);
    }
    remove_all(e, at(ROOT_LIST));
    for offset in [0x128u32, 0x114, SHADOW_MAP, 0xf8, 0xf0] {
        let object = e.mem.u32(at(offset));
        release_held(e, object);
    }
    remove_all(e, at(GEOMETRY_LIST));
    e.mem.set_u32(light, REF_OBJECT_VTABLE);
    interlocked_decrement(e, REF_OBJECT_COUNT);
}

// Typed from 00ba00e0
/// `ShadowSceneLight`'s deleting destructor (`thiscall(light, flags)`): the destructor, then with
/// bit 0 of the flags its 0x250 bytes freed. Answers the light.
pub fn delete(e: &mut Engine, this: Ptr<ShadowSceneLight>, flags: u32) -> Ptr<ShadowSceneLight> {
    typed_call!(FAMILY, 0x00b9_f0c0, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x250u32)
        );
    }
    this
}
