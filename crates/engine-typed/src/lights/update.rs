//! A light's full update (`00b5d300`): what the scene node does for a light that is new, moved or
//! a shadow light every frame. The light's geometries it no longer reaches are dropped and the ones
//! it reaches found again, by a walk over the loaded world (exteriors: the node's children, for the
//! world's node only the loaded cells, children 3 and 6) or, in interiors with rooms, over the rooms
//! and portals the light touches. A moving light (a muzzle flash, a glowing projectile, the
//! Pip-Boy light) runs it every frame it moves, and each shadow light every frame from the shadow
//! preparation (`00871290`).
//!
//! Typed calls: the walk (`AddObject`, `00ba0110`), the geometries' fence set-up (`00b9fba0`), the
//! cull of a dark light's geometries (`00b9ef30`) and the removal of those left behind the fence
//! (`00ba02b0`), all of this family; the arrays' search, slot reservation and removal (the scene
//! node family's `00b5a930`, `00b5c360`, `00b5aea0`), the search's word compare (`00b5a980`, this
//! family's, which the search calls through its pointer) and the portal graph's always-rendered
//! objects (the culling family's `00c5b5d0`, `00c5b5a0`). Done in place: the objects' `IsNode`
//! slot when it holds one of the exe's constant bodies ([`slot_word`]) and the searches the exe
//! inlines. What stays by address: the generic arrays' slot reservation (`00761540`), the arrays'
//! free slot, and the rooms' and their shapes' tests (virtual).
//!
//! `NV_LIGHT_CHECK`'s lines on the update are the translation's: with this family on they are not
//! printed (`NV_TYPED=lights:off` brings them back).
//!
//! **Floats.** Only a compare (the dimmer's `float` with the exe's `double` limit, exact under
//! either control word) and the radius moved as the exe's `FLD`/`FSTP` moves it (a signalling NaN
//! made quiet).

use super::lifetime;
use super::walk::{self, slot_word};
use super::{ShadowSceneLight, FAMILY};
use crate::{culling, scene_node};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiAVObject` and `NiLight` members (PC): the flags (+0x30, bit 0 culled), the world translation
/// (+0x8c), the dimmer (+0xc4) and the radius (+0xe0); a node's children (+0xa0, their used size
/// +0xa6); an object's parent (+0x18).
const FLAGS: u32 = 0x30;
const WORLD_TRANSLATE: u32 = 0x8c;
const DIMMER: u32 = 0xc4;
const RADIUS: u32 = 0xe0;
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
const PARENT: u32 = 0x18;
/// The `IsNode` slot (+0xc), an array's free slot (+8), a room's bound test (+0x110) and a room
/// shape's point test (+0xb4).
const SLOT_IS_NODE: u32 = 0xc;
const SLOT_ARRAY_FREE: u32 = 8;
const SLOT_ROOM_BOUND: u32 = 0x110;
const SLOT_SHAPE_POINT: u32 = 0xb4;
/// The node's portal graph (`pBSPortalGraph`, +0x1e0); the graph's "has rooms" word (+0x28), its
/// portals (list +0x14), rooms (list +0x20) and objects (+0x6c, count +0x70).
const NODE_PORTAL_GRAPH: u32 = 0x1e0;
const GRAPH_ROOMS_USED: u32 = 0x28;
const GRAPH_PORTALS: u32 = 0x14;
const GRAPH_ROOMS: u32 = 0x20;
const GRAPH_OBJECTS: u32 = 0x6c;
const GRAPH_OBJECT_COUNT: u32 = 0x70;
/// A room's shape holder (+0xac, the shape at its +0xc), portals (list +0xb4) and lights (array
/// +0xdc); a portal's far object (+0x104) and that object's lights (array +0xb0).
const ROOM_SHAPE_HOLDER: u32 = 0xac;
const ROOM_PORTALS: u32 = 0xb4;
const ROOM_LIGHTS: u32 = 0xdc;
const PORTAL_TARGET: u32 = 0x104;
const TARGET_LIGHTS: u32 = 0xb0;
/// The light's portal graph (+0x240) and its three arrays: rooms (+0x210), portals (+0x220) and
/// the portals' objects (+0x230).
const LIGHT_PORTAL_GRAPH: u32 = 0x240;
const LIGHT_ROOMS: u32 = 0x210;
const LIGHT_PORTALS: u32 = 0x220;
const LIGHT_PORTAL_OBJECTS: u32 = 0x230;
/// An array (`BSSimpleArray`-shaped): its buffer (+4), count (+8) and capacity (+0xc).
const ARRAY_BUFFER: u32 = 4;
const ARRAY_COUNT: u32 = 8;
const ARRAY_CAPACITY: u32 = 0xc;
/// The world's scene node (`011f91c8`) and the `double` a light's dimmer must reach (`0103c7c8`).
const WORLD_NODE: u32 = 0x011f_91c8;
const DIMMER_LIMIT: u32 = 0x0103_c7c8;
/// The generic arrays' slot reservation (`00761540`, `fastcall(array)`), by address.
const ARRAY_RESERVE: u32 = 0x0076_1540;
/// The search's compare the exe passes (`00b5a980`): this family's [`words_equal`].
const WORDS_EQUAL: u32 = 0x00b5_a980;
/// A search's answer for "not there".
const NONE: u32 = u32::MAX;

/// A list item's next item (+0) and element (+8).
#[inline]
fn next_of(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item)
}

#[inline]
fn element_of(e: &Engine, item: u32) -> u32 {
    e.mem.u32(item.wrapping_add(8))
}

// Typed from 00b5a980
/// The arrays' word compare the scene node's callers give their search (`cdecl(left, right)`, the
/// addresses of two words): whether the two words are equal.
pub fn words_equal(e: &mut Engine, left: Ptr, right: Ptr) -> bool {
    e.mem.u32(left.addr()) == e.mem.u32(right.addr())
}

/// The search of an array (the scene node family's `00b5a930`) for the word at `value` with the
/// word compare, from the start.
fn search(e: &mut Engine, array: u32, value: u32) -> u32 {
    typed_call!(
        scene_node::FAMILY,
        0x00b5_a930,
        scene_node::lists::find(e, Ptr::new(array), value, 0u32, WORDS_EQUAL)
    )
}

/// The search the exe inlines: the index of `value` in the array (its count and buffer read once,
/// a null buffer never matching), or none.
fn inline_index_of(e: &Engine, array: u32, value: u32) -> Option<u32> {
    let count = e.mem.u32(array.wrapping_add(ARRAY_COUNT));
    let buffer = e.mem.u32(array.wrapping_add(ARRAY_BUFFER));
    (0..count).find(|&i| buffer != 0 && e.mem.u32(buffer.wrapping_add(4 * i)) == value)
}

/// The inlined append: a reserved slot (the scene node family's `00b5c360`, or the generic
/// `00761540`) takes `value`.
fn append(e: &mut Engine, array: u32, value: u32, generic: bool) {
    let slot = if generic {
        e.call(ARRAY_RESERVE, &args![array]).u32()
    } else {
        typed_call!(
            scene_node::FAMILY,
            0x00b5_c360,
            scene_node::lists::reserve_slot(e, Ptr::new(array))
        )
    };
    let buffer = e.mem.u32(array.wrapping_add(ARRAY_BUFFER));
    e.mem.set_u32(buffer.wrapping_add(4 * slot), value);
}

/// `count` items from `index` taken out of an array (the scene node family's `00b5aea0`).
fn remove_from(e: &mut Engine, array: u32, index: u32) {
    typed_call!(
        scene_node::FAMILY,
        0x00b5_aea0,
        scene_node::lists::remove_run(e, Ptr::new(array), index, 1u32)
    );
}

/// An array emptied as the exe inlines it: with a buffer, the buffer freed through the array's
/// free slot (+8) and buffer, capacity and count cleared.
fn clear_array(e: &mut Engine, array: u32) {
    let buffer = e.mem.u32(array.wrapping_add(ARRAY_BUFFER));
    if buffer != 0 {
        e.vcall(array, SLOT_ARRAY_FREE, &args![buffer]);
        e.mem.set_u32(array.wrapping_add(ARRAY_BUFFER), 0);
        e.mem.set_u32(array.wrapping_add(ARRAY_CAPACITY), 0);
        e.mem.set_u32(array.wrapping_add(ARRAY_COUNT), 0);
    }
}

/// The walk of an object for the light (`AddObject`).
#[inline]
fn add_object(e: &mut Engine, light: Ptr<ShadowSceneLight>, object: u32) {
    typed_call!(FAMILY, 0x00ba_0110, walk::add_object(e, light, object));
}

/// A light linked with a portal: the light into the portal's far object's lights, that object into
/// the light's portal objects (walked when new) and the portal into the light's portals; each only
/// when missing (the exe's inlined searches).
fn link_portal(e: &mut Engine, light: Ptr<ShadowSceneLight>, portal: u32) {
    let l = light.addr();
    let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
    let lights = target.wrapping_add(TARGET_LIGHTS);
    if inline_index_of(e, lights, l).is_none() {
        append(e, lights, l, false);
    }
    let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
    let objects = l.wrapping_add(LIGHT_PORTAL_OBJECTS);
    if inline_index_of(e, objects, target).is_none() {
        add_object(e, light, target);
        let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
        append(e, objects, target, true);
    }
    let portals = l.wrapping_add(LIGHT_PORTALS);
    if inline_index_of(e, portals, portal).is_none() {
        append(e, portals, portal, false);
    }
}

/// The portal graph's always-rendered objects walked (`parentless`: only those without a parent);
/// the graph and the count read again for each.
fn add_always_rendered(e: &mut Engine, node: u32, light: Ptr<ShadowSceneLight>, parentless: bool) {
    let mut index = 0u32;
    loop {
        let graph = Ptr::new(e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH)));
        let count = typed_call!(
            culling::FAMILY,
            0x00c5_b5d0,
            culling::shared::always_render_count(e, graph)
        );
        if index >= u32::from(count) {
            return;
        }
        let graph = Ptr::new(e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH)));
        let object = typed_call!(
            culling::FAMILY,
            0x00c5_b5a0,
            culling::shared::always_render_at(e, graph, index)
        );
        if object != 0 && (!parentless || e.mem.u32(object.wrapping_add(PARENT)) == 0) {
            add_object(e, light, object);
        }
        index += 1;
    }
}

/// A node child walked when its `IsNode` answers.
fn add_child(e: &mut Engine, light: Ptr<ShadowSceneLight>, child: u32) {
    if child != 0 {
        let node = slot_word(e, child, SLOT_IS_NODE);
        if node != 0 {
            add_object(e, light, node);
        }
    }
}

// Typed from 00b5d300
/// The scene node's full update of a light (`thiscall(node, light)`). A light whose `NiLight` is
/// culled, or whose dimmer is below the `double` at `0103c7c8`, has its geometries culled
/// (`00b9ef30`) and nothing more. Otherwise the light takes the node's portal graph and sets up its
/// geometry list's fence (`00b9fba0`). Without a graph with rooms, the node's child nodes are walked
/// (for the world's node only children 3 and 6, the loaded cells) and, with a graph, its
/// always-rendered objects without a parent. With one: the light's three arrays emptied, each room
/// of the graph tested (its shape's point test on the light's position, else the room's bound test
/// on that position and the light's radius); a room the light is outside loses the light, and each
/// of its portals not in the light's portals loses it from its far object; a room it is inside gets
/// it, is linked with each of its portals, walked and put in the light's rooms. Then the graph's
/// objects are walked, its own portals linked and its always-rendered objects walked. Both ways end
/// with the removal of the geometries left behind the fence (`00ba02b0`).
pub fn update_light(e: &mut Engine, this: Ptr, light: Ptr<ShadowSceneLight>) {
    engine_core::draw_thread::finish_at(e, 0x00b5_d300);
    let node = this.addr();
    let l = light.addr();
    let ni_light = e.get(light, ShadowSceneLight::spLight);
    let culled = e.mem.u32(ni_light.wrapping_add(FLAGS)) & 1 != 0;
    if culled
        || f64::from(e.mem.f32(ni_light.wrapping_add(DIMMER))) < e.global::<f64>(DIMMER_LIMIT)
    {
        typed_call!(
            FAMILY,
            0x00b9_ef30,
            lifetime::cull_lit(e, light)
        );
        return;
    }
    let graph = e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH));
    e.mem.set_u32(l.wrapping_add(LIGHT_PORTAL_GRAPH), graph);
    typed_call!(
        FAMILY,
        0x00b9_fba0,
        lifetime::set_up_fence(e, light)
    );
    let graph = e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH));
    if graph == 0 || e.mem.u32(graph.wrapping_add(GRAPH_ROOMS_USED)) == 0 {
        walk_children(e, node, light);
        if e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH)) != 0 {
            add_always_rendered(e, node, light, true);
        }
    } else {
        walk_rooms(e, node, light);
    }
    typed_call!(
        FAMILY,
        0x00ba_02b0,
        lifetime::remove_behind_fence(e, light)
    );
}

/// The node's child nodes walked: for the world's node only children 3 and 6, else every child
/// (the size read again before each).
fn walk_children(e: &mut Engine, node: u32, light: Ptr<ShadowSceneLight>) {
    let size = |e: &Engine| u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE)));
    let child_at = |e: &Engine, i: u32| {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        e.mem.u32(children.wrapping_add(4 * i))
    };
    if node == e.global::<u32>(WORLD_NODE) {
        for index in [3u32, 6] {
            if size(e) > index {
                let child = child_at(e, index);
                add_child(e, light, child);
            }
        }
    } else {
        let mut index = 0u32;
        while index < size(e) {
            let child = child_at(e, index);
            add_child(e, light, child);
            index += 1;
        }
    }
}

/// The interior way: the light's arrays emptied, the rooms tested and walked, then the graph's
/// objects, portals and always-rendered objects.
fn walk_rooms(e: &mut Engine, node: u32, light: Ptr<ShadowSceneLight>) {
    let l = light.addr();
    for array in [LIGHT_ROOMS, LIGHT_PORTALS, LIGHT_PORTAL_OBJECTS] {
        clear_array(e, l.wrapping_add(array));
    }
    let ni_light = e.get(light, ShadowSceneLight::spLight);
    let position = [0u32, 4, 8].map(|i| e.mem.u32(ni_light.wrapping_add(WORLD_TRANSLATE + i)));
    let ni_light = e.get(light, ShadowSceneLight::spLight);
    // `FLD; FSTP; FLD; FSTP` of the radius.
    let radius = x87_quiet_bits(e.mem.u32(ni_light.wrapping_add(RADIUS)));
    // The frame the translation keeps (the light's word, the point, the bound and the portal word),
    // its words passed by address to the searches and the tests.
    e.with_stack(0x24, |e, frame| {
        let light_word = frame.addr();
        let point = light_word + 4;
        let bound = light_word + 0x10;
        let portal_word = light_word + 0x20;
        e.mem.set_u32(light_word, l);
        for (i, word) in (0u32..).zip(position) {
            e.mem.set_u32(point + 4 * i, word);
            e.mem.set_u32(bound + 4 * i, word);
        }
        e.mem.set_u32(bound + 0xc, radius);
        let graph = e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH));
        let mut rooms = e.mem.u32(graph.wrapping_add(GRAPH_ROOMS));
        while rooms != 0 {
            let room = element_of(e, rooms);
            rooms = next_of(e, rooms);
            if room != 0 {
                room_update(e, light, room, light_word, point, bound, portal_word);
            }
        }
    });
    let mut index = 0u32;
    loop {
        let graph = e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH));
        if index >= e.mem.u32(graph.wrapping_add(GRAPH_OBJECT_COUNT)) {
            break;
        }
        let objects = e.mem.u32(graph.wrapping_add(GRAPH_OBJECTS));
        let object = e.mem.u32(objects.wrapping_add(4 * index));
        add_object(e, light, object);
        index += 1;
    }
    let graph = e.mem.u32(node.wrapping_add(NODE_PORTAL_GRAPH));
    let mut portals = e.mem.u32(graph.wrapping_add(GRAPH_PORTALS));
    while portals != 0 {
        let portal = element_of(e, portals);
        portals = next_of(e, portals);
        if portal != 0 {
            link_portal(e, light, portal);
        }
    }
    add_always_rendered(e, node, light, false);
}

/// One room of the interior way (see [`update_light`]).
fn room_update(
    e: &mut Engine,
    light: Ptr<ShadowSceneLight>,
    room: u32,
    light_word: u32,
    point: u32,
    bound: u32,
    portal_word: u32,
) {
    let l = light.addr();
    let members = room.wrapping_add(ROOM_LIGHTS);
    let found = search(e, members, light_word);
    let holder = e.mem.u32(room.wrapping_add(ROOM_SHAPE_HOLDER));
    let shape = e.mem.u32(holder.wrapping_add(0xc));
    let inside = e.vcall(shape, SLOT_SHAPE_POINT, &args![point]).u8() != 0
        || e.vcall(room, SLOT_ROOM_BOUND, &args![bound]).u32() != 0;
    if inside {
        if found == NONE {
            append(e, members, l, false);
        }
        let mut portals = e.mem.u32(room.wrapping_add(ROOM_PORTALS));
        while portals != 0 {
            let portal = element_of(e, portals);
            portals = next_of(e, portals);
            if portal != 0 {
                link_portal(e, light, portal);
            }
        }
        add_object(e, light, room);
        append(e, l.wrapping_add(LIGHT_ROOMS), room, false);
        return;
    }
    if found == NONE {
        return;
    }
    remove_from(e, members, found);
    let mut portals = e.mem.u32(room.wrapping_add(ROOM_PORTALS));
    while portals != 0 {
        let portal = element_of(e, portals);
        portals = next_of(e, portals);
        e.mem.set_u32(portal_word, portal);
        if portal == 0 || search(e, l.wrapping_add(LIGHT_PORTALS), portal_word) != NONE {
            continue;
        }
        let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
        let index = search(e, target.wrapping_add(TARGET_LIGHTS), light_word);
        if index != NONE {
            let portal = e.mem.u32(portal_word);
            let target = e.mem.u32(portal.wrapping_add(PORTAL_TARGET));
            remove_from(e, target.wrapping_add(TARGET_LIGHTS), index);
        }
    }
}
