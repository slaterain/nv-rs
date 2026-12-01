//! The shadow scene node's visibility walk: `OnVisible` (`00b5f9b0`), the root of every frame's
//! culling walk over the world (the portal graph's always-rendered objects, its rooms and portals,
//! the children), and `PreOnVisible` (`00b5e870`) before it (the lights' frustum test and update
//! queue, the lights that went away, the camera and fog published for the shaders).
//!
//! **Floats.** Only `PreOnVisible` works two out (the fog's span and the blend share), over
//! [`Real`] at the running thread's precision; the camera and fog values it publishes are moved
//! through the x87 as the exe moves them (a signalling NaN comes out quiet).

use super::lists::{self, element_of, head_of, next_of, ni_light_of, release, AV_FLAGS};
use super::lists::{LIGHT_LIST, LIGHT_PORTAL_GRAPH, PORTAL_GRAPH, SHADOW_LIGHT_LIST};
use super::{node, FAMILY};
use crate::culling::layout::{BSCullingProcess, NiAVObject, NiNode};
use crate::lights::{self, scene_frustum, ShadowSceneLight};
use crate::native::{float_precision, Real};
use crate::{culling, render};
use engine_core::ptr::Ptr;
use engine_core::sync_direct::interlocked_increment;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The node's `bVisibleUnboundSpace` (+0x1dc), `cSceneGraphIndex` (+0x120), `bDisableLightUpdate`
/// (+0x130) and `spFog` (+0x134); a node's child block (+0xa0) and used size (+0xa6).
const VISIBLE_UNBOUND_SPACE: u32 = 0x1dc;
const SCENE_GRAPH_INDEX: u32 = 0x120;
const DISABLE_LIGHT_UPDATE: u32 = 0x130;
const FOG: u32 = 0x134;
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// A shadow scene light's `bCastShadow` (+0xec) and `bDynamicLight` (+0xfc).
const CAST_SHADOW: u32 = 0xec;
const DYNAMIC_LIGHT: u32 = 0xfc;
/// The culling process's camera (+0xc), mode (+0x90) and current room (+0xc0).
const CULLER_CAMERA: u32 = 0xc;
const CULLER_MODE: u32 = 0x90;
const CULLER_ROOM: u32 = 0xc0;
/// The portal graph's room lists (+0x20 for the culler's modes 1 and 3, +0x30 otherwise), its own
/// portals (+0x14) and the object it shows with the always-rendered ones (+0x4c); a room's portals
/// (+0xb4, count +0xbc) and a portal's object (+0x104).
const GRAPH_ROOMS_ALL: u32 = 0x20;
const GRAPH_ROOMS: u32 = 0x30;
const GRAPH_PORTALS: u32 = 0x14;
const GRAPH_EXTRA: u32 = 0x4c;
const ROOM_PORTALS: u32 = 0xb4;
const ROOM_PORTAL_COUNT: u32 = 0xbc;
const PORTAL_OBJECT: u32 = 0x104;
/// The `OnVisible` slot of a room or a portal's object (+0xd4).
const SLOT_ON_VISIBLE: u32 = 0xd4;
/// The globals `PreOnVisible` publishes: the scene graph index, the camera, the switch that picks
/// the plain walk, the blend mode byte and words, the camera's position and rotation rows, the
/// fog's values, and the blend share's base, target, factor and result.
const SCENE_GRAPH_INDEX_GLOBAL: u32 = 0x011f_91c4;
const CAMERA_GLOBAL: u32 = 0x011f_917c;
const SWITCH: u32 = 0x011f_91c0;
const MODE_FLAG: u32 = 0x011f_91a7;
const SAVED_MODE: u32 = 0x011a_d868;
const MODE: u32 = 0x011f_91d8;
const CAMERA_VALUES: u32 = 0x011f_a2a0;
const FOG_VALUES: u32 = 0x011f_a280;
const BLEND_BASE: u32 = 0x0120_0500;
const BLEND_TARGET: u32 = 0x0120_0504;
const BLEND_FACTOR: u32 = 0x011a_d824;
const BLEND_RESULT: u32 = 0x0120_0558;
/// By address: the script test a shadow caster asks (`005bf7b0`), the thread's scrap heap
/// (`00aa42e0` on the memory manager `011f6238`), its allocation (`00aa54a0`, with the alignment
/// at `010a2720`) and free (`00aa5610`), the compound frustum's constructor (`00c47660`) and
/// destructor (`00c47770`), and
/// `BuildSharedCompoundFrustum` (`00b5ba80`).
const SCRIPT_TEST: u32 = 0x005b_f7b0;
const SCRAP_HEAP: u32 = 0x00aa_42e0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const SCRAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCRAP_FREE: u32 = 0x00aa_5610;
const COMPOUND_FRUSTUM_CONSTRUCT: u32 = 0x00c4_7660;
const COMPOUND_FRUSTUM_DESTRUCT: u32 = 0x00c4_7770;

/// `NiNode::OnVisible` of the node with the culler.
#[inline]
fn node_on_visible(e: &mut Engine, this: u32, culler: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a5_dbe0,
        culling::visible::node_on_visible(e, Ptr::<NiNode>::new(this), Ptr::new(culler))
    );
}

/// `NiAVObject::Cull` of an object with the culler.
#[inline]
fn cull(e: &mut Engine, object: u32, culler: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a5_9e00,
        culling::visible::cull(e, Ptr::<NiAVObject>::new(object), Ptr::new(culler))
    );
}

/// `BSCullingProcess::AddShared` of an object: whether it was added.
#[inline]
fn add_shared(e: &mut Engine, culler: u32, object: u32) -> bool {
    typed_call!(
        culling::FAMILY,
        0x00c4_f320,
        culling::shared::add_shared(e, Ptr::<BSCullingProcess>::new(culler), object)
    ) != 0
}

// Typed from 00b5e870
/// `ShadowSceneNode::PreOnVisible` (`thiscall(this, culler)`): the culler's accumulator set-up
/// (`00c4f360`). Unless `bDisableLightUpdate` is set, each light of the light list whose `NiLight`
/// is held elsewhere too (count not 1) is queued for update when dynamic (`00b5d270`) and
/// frustum-tested (`TestFrustumCull`) unless it casts shadows and the script test `005bf7b0` passes;
/// a light whose `NiLight` is gone or held only here is removed: from the shadow list (`00b9fcc0`)
/// or the light list (`00b9efa0` at its item) when it belongs to another portal graph, else with
/// `RemoveQueuedLight`. Then the scene graph index and the camera are published; with the switch at
/// `011f91c0` clear, `NiNode::OnVisible`; otherwise the blend mode words are swapped by the byte at
/// `011f91a7`, the camera's position and rotation rows and the fog's distances and colour copied to
/// their globals, and the blend share `[01200500] + ([01200504] - [01200500]) * [011ad824]` stored.
pub fn pre_on_visible(e: &mut Engine, this: Ptr, culler: u32) {
    let t = this.addr();
    typed_call!(
        culling::FAMILY,
        0x00c4_f360,
        culling::shared::begin(e, Ptr::new(culler))
    );
    let camera = e.mem.u32(culler.wrapping_add(CULLER_CAMERA));
    if e.mem.u8(t + DISABLE_LIGHT_UPDATE) == 0 {
        let mut item = head_of(e, t, LIGHT_LIST);
        while item != 0 {
            let current = item;
            let light = element_of(e, item);
            item = next_of(e, item);
            if light == 0 {
                continue;
            }
            let ni_light = ni_light_of(e, light);
            if ni_light != 0 && e.mem.u32(ni_light.wrapping_add(4)) != 1 {
                if e.mem.u8(light.wrapping_add(DYNAMIC_LIGHT)) != 0 {
                    typed_call!(FAMILY, 0x00b5_d270, lists::queue_update(e, this, light));
                }
                if e.mem.u8(light.wrapping_add(CAST_SHADOW)) != 0
                    && e.call(SCRIPT_TEST, &args![]).u8() != 0
                {
                    continue;
                }
                typed_call!(
                    lights::FAMILY,
                    0x00b9_e970,
                    scene_frustum::test_frustum_cull(
                        e,
                        Ptr::<ShadowSceneLight>::new(light),
                        culler
                    )
                );
                continue;
            }
            drop_light(e, t, light, current);
        }
    }
    e.mem
        .set_u8(SCENE_GRAPH_INDEX_GLOBAL, e.mem.u8(t + SCENE_GRAPH_INDEX));
    e.mem.set_u32(CAMERA_GLOBAL, camera);
    if e.mem.u32(SWITCH) == 0 {
        node_on_visible(e, t, culler);
        return;
    }
    if e.mem.u8(MODE_FLAG) == 1 {
        if e.mem.u32(SAVED_MODE) == u32::MAX {
            let mode = e.mem.u32(MODE);
            e.mem.set_u32(SAVED_MODE, mode);
        }
        e.mem.set_u32(MODE, 4);
    } else {
        let saved = e.mem.u32(SAVED_MODE);
        if saved != u32::MAX {
            e.mem.set_u32(MODE, saved);
            e.mem.set_u32(SAVED_MODE, u32::MAX);
        }
    }
    // The camera's position (+0x8c) and two rotation rows, each value moved through the x87, each
    // row ending with 0.0.
    let rows: [[u32; 3]; 3] = [[0x8c, 0x90, 0x94], [0x68, 0x74, 0x80], [0x70, 0x7c, 0x88]];
    for (row, offsets) in (0u32..).zip(rows.iter()) {
        let target = CAMERA_VALUES + 0x10 * row;
        for (column, offset) in (0u32..).zip(offsets.iter()) {
            let value = x87_quiet_bits(e.mem.u32(camera.wrapping_add(*offset)));
            e.mem.set_u32(target + 4 * column, value);
        }
        e.mem.set_u32(target + 0xc, 0);
    }
    if float_precision() {
        publish::<f32>(e, t);
    } else {
        publish::<f64>(e, t);
    }
}

/// The fog's values and the blend share, at the running thread's precision.
fn publish<R: Real>(e: &mut Engine, this: u32) {
    let fog = e.mem.u32(this + FOG);
    if fog != 0 {
        let far = x87_quiet_bits(e.mem.u32(fog.wrapping_add(0x30)));
        let near = e.mem.u32(fog.wrapping_add(0x2c));
        let span = (R::load(far) - R::load(near)).store();
        let value_60 = x87_quiet_bits(e.mem.u32(fog.wrapping_add(0x60)));
        let colour = [0x20u32, 0x24, 0x28].map(|o| x87_quiet_bits(e.mem.u32(fog.wrapping_add(o))));
        let values = [far, span, value_60, 0, colour[0], colour[1], colour[2], 0];
        for (i, value) in (0u32..).zip(values.iter()) {
            e.mem.set_u32(FOG_VALUES + 4 * i, *value);
        }
    }
    let base = R::load(e.mem.u32(BLEND_BASE));
    let target = R::load(e.mem.u32(BLEND_TARGET));
    let factor = R::load(e.mem.u32(BLEND_FACTOR));
    e.mem
        .set_u32(BLEND_RESULT, ((target - base) * factor + base).store());
}

/// A light whose `NiLight` went away (or is held only by the light), taken off the node's lists: the
/// exe's frame holds the item, a counted pointer and the removal's out pointer.
fn drop_light(e: &mut Engine, this: u32, light: u32, current: u32) {
    e.with_stack(0xc, |e, frame| {
        let item_slot = frame.addr();
        let held = item_slot + 4;
        let out = item_slot + 8;
        e.mem.set_u32(item_slot, current);
        let graph = e.mem.u32(this + PORTAL_GRAPH);
        if e.mem.u32(light.wrapping_add(LIGHT_PORTAL_GRAPH)) != graph {
            if e.mem.u8(light.wrapping_add(CAST_SHADOW)) != 0 {
                e.mem.set_u32(item_slot, light);
                interlocked_increment(e, light.wrapping_add(4));
                typed_call!(
                    lights::FAMILY,
                    0x00b9_fcc0,
                    lights::lifetime::remove(
                        e,
                        Ptr::new(this.wrapping_add(SHADOW_LIGHT_LIST)),
                        Ptr::new(out),
                        Ptr::new(item_slot)
                    )
                );
                let removed = e.mem.u32(out);
                if removed != 0 {
                    release(e, removed);
                }
                let held_light = e.mem.u32(item_slot);
                if held_light != 0 {
                    release(e, held_light);
                }
            } else {
                typed_call!(
                    lights::FAMILY,
                    0x00b9_efa0,
                    lights::lifetime::remove_pos(
                        e,
                        Ptr::new(this.wrapping_add(LIGHT_LIST)),
                        Ptr::new(out),
                        Ptr::new(item_slot)
                    )
                );
                let removed = e.mem.u32(out);
                if removed != 0 {
                    release(e, removed);
                }
            }
        } else {
            e.mem.set_u32(held, light);
            interlocked_increment(e, light.wrapping_add(4));
            typed_call!(
                FAMILY,
                0x00b5_d040,
                node::remove_queued_light(e, Ptr::new(this), Ptr::new(held), item_slot)
            );
            let held_light = e.mem.u32(held);
            if held_light != 0 {
                release(e, held_light);
            }
        }
    });
}

// Typed from 00b5f9b0
/// `ShadowSceneNode::OnVisible` (`thiscall(this, culler)`): `PreOnVisible`, then the shader
/// manager's accumulator held (twice when its count was 1 after the first hold). Without a portal
/// graph, `NiNode::OnVisible`; with one, [`visible_with_graph`]. The accumulator is let go once.
pub fn on_visible(e: &mut Engine, this: Ptr, culler: u32) {
    let t = this.addr();
    typed_call!(FAMILY, 0x00b5_e870, pre_on_visible(e, this, culler));
    let accumulator = typed_call!(
        render::FAMILY,
        0x00b4_f5c0,
        render::passes::shader_accumulator(e)
    );
    if accumulator != 0 {
        interlocked_increment(e, accumulator.wrapping_add(4));
    }
    if e.mem.u32(accumulator.wrapping_add(4)) == 1 {
        interlocked_increment(e, accumulator.wrapping_add(4));
    }
    let graph = e.mem.u32(t + PORTAL_GRAPH);
    if graph == 0 {
        node_on_visible(e, t, culler);
    } else {
        visible_with_graph(e, t, graph, culler);
    }
    release(e, accumulator);
}

/// The always-rendered objects' count (`GetAlwaysRenderArrayCount`).
#[inline]
fn always_count(e: &mut Engine, graph: u32) -> u32 {
    u32::from(typed_call!(
        culling::FAMILY,
        0x00c5_b5d0,
        culling::shared::always_render_count(e, Ptr::new(graph))
    ))
}

/// The always-rendered object at `index` (`GetAlwaysRenderAt`).
#[inline]
fn always_at(e: &mut Engine, graph: u32, index: u32) -> u32 {
    typed_call!(
        culling::FAMILY,
        0x00c5_b5a0,
        culling::shared::always_render_at(e, Ptr::new(graph), index)
    )
}

/// `OnVisible` with a portal graph: each always-rendered object's flag 1 saved in a scrap-heap byte
/// array and set, as is the graph's +0x4c object's. For a visible unbound space or a culler in mode
/// 1 or 3, `NiNode::OnVisible` and the shared portals of the graph's room list (+0x20 for those
/// modes, else +0x30; a null room's portals are the graph's own) added (`AddShared`, then the
/// portal object's `OnVisible`) with a local compound frustum; otherwise each room is visited (its
/// `OnVisible`) and its portals added with `BuildSharedCompoundFrustum`, and the children from index 4
/// are culled. Finally the always-rendered objects whose flag 1 was clear get it cleared again and
/// are culled, the +0x4c object's flag is cleared, and the byte array freed.
fn visible_with_graph(e: &mut Engine, this: u32, graph: u32, culler: u32) {
    let heap = e.call(SCRAP_HEAP, &args![MEMORY_MANAGER]).u32();
    let mut saved = 0u32;
    // The count is asked again at each test, as the exe asks it (a direct call: one load).
    if always_count(e, graph) != 0 {
        let alignment = e.mem.u32(SCRAP_ALIGNMENT);
        let size = always_count(e, graph);
        saved = e.call(SCRAP_ALLOCATE, &args![heap, size, alignment]).u32();
        let size = always_count(e, graph);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, saved, 0, size)
        );
    }
    let mut index = 0;
    while index < always_count(e, graph) {
        let object = always_at(e, graph, index);
        if object != 0 {
            let flags = e.mem.u32(object.wrapping_add(AV_FLAGS));
            e.mem.set_u8(saved.wrapping_add(index), (flags & 1) as u8);
            e.mem.set_u32(object.wrapping_add(AV_FLAGS), flags | 1);
        }
        index += 1;
    }
    let extra = e.mem.u32(graph.wrapping_add(GRAPH_EXTRA));
    if extra != 0 {
        let flags = e.mem.u32(extra.wrapping_add(AV_FLAGS));
        e.mem.set_u32(extra.wrapping_add(AV_FLAGS), flags | 1);
    }
    let mode = e.mem.u32(culler.wrapping_add(CULLER_MODE));
    if e.mem.u8(this + VISIBLE_UNBOUND_SPACE) != 0 || mode == 1 || mode == 3 {
        node_on_visible(e, this, culler);
        let mode = e.mem.u32(culler.wrapping_add(CULLER_MODE));
        let list = if mode == 1 || mode == 3 {
            GRAPH_ROOMS_ALL
        } else {
            GRAPH_ROOMS
        };
        let mut rooms = e.mem.u32(graph.wrapping_add(list));
        e.with_stack(0xa4, |e, frustum| {
            e.call(COMPOUND_FRUSTUM_CONSTRUCT, &args![frustum]);
            while rooms != 0 {
                let room = element_of(e, rooms);
                rooms = next_of(e, rooms);
                let portals = if room != 0 {
                    room.wrapping_add(ROOM_PORTALS)
                } else {
                    graph.wrapping_add(GRAPH_PORTALS)
                };
                if e.mem.u32(portals.wrapping_add(8)) != 0 {
                    let mut item = e.mem.u32(portals);
                    while item != 0 {
                        let portal = element_of(e, item);
                        item = next_of(e, item);
                        if portal == 0 {
                            continue;
                        }
                        let target = e.mem.u32(portal.wrapping_add(PORTAL_OBJECT));
                        if add_shared(e, culler, target) {
                            let target = e.mem.u32(portal.wrapping_add(PORTAL_OBJECT));
                            e.vcall(target, SLOT_ON_VISIBLE, &args![culler]);
                        }
                    }
                }
                e.mem.set_u32(culler.wrapping_add(CULLER_ROOM), 0);
            }
            e.call(COMPOUND_FRUSTUM_DESTRUCT, &args![frustum]);
        });
    } else {
        let mut rooms = e.mem.u32(graph.wrapping_add(GRAPH_ROOMS));
        while rooms != 0 {
            let room = element_of(e, rooms);
            rooms = next_of(e, rooms);
            if room == 0 {
                continue;
            }
            e.vcall(room, SLOT_ON_VISIBLE, &args![culler]);
            if e.mem.u32(room.wrapping_add(ROOM_PORTAL_COUNT)) != 0 {
                let mut item = e.mem.u32(room.wrapping_add(ROOM_PORTALS));
                while item != 0 {
                    let portal = element_of(e, item);
                    item = next_of(e, item);
                    if portal == 0 {
                        continue;
                    }
                    let target = e.mem.u32(portal.wrapping_add(PORTAL_OBJECT));
                    if add_shared(e, culler, target) {
                        let camera = e.mem.u32(culler.wrapping_add(CULLER_CAMERA));
                        typed_call!(
                            FAMILY,
                            0x00b5_ba80,
                            super::shared_frustum::build_shared_compound_frustum(
                                e,
                                Ptr::new(this),
                                camera,
                                portal
                            )
                        );
                        let target = e.mem.u32(portal.wrapping_add(PORTAL_OBJECT));
                        e.vcall(target, SLOT_ON_VISIBLE, &args![culler]);
                    }
                }
            }
            e.mem.set_u32(culler.wrapping_add(CULLER_ROOM), 0);
        }
        let mut index = 4u32;
        while index < u32::from(e.mem.u16(this + CHILDREN_SIZE)) {
            let children = e.mem.u32(this + CHILDREN_BASE);
            let child = e.mem.u32(children.wrapping_add(4 * index));
            if child != 0 {
                cull(e, child, culler);
            }
            index += 1;
        }
    }
    let mut index = 0;
    while index < always_count(e, graph) {
        let object = always_at(e, graph, index);
        if object != 0 && e.mem.u8(saved.wrapping_add(index)) == 0 {
            let flags = e.mem.u32(object.wrapping_add(AV_FLAGS));
            e.mem.set_u32(object.wrapping_add(AV_FLAGS), flags & !1);
            cull(e, object, culler);
        }
        index += 1;
    }
    let extra = e.mem.u32(graph.wrapping_add(GRAPH_EXTRA));
    if extra != 0 {
        let flags = e.mem.u32(extra.wrapping_add(AV_FLAGS));
        e.mem.set_u32(extra.wrapping_add(AV_FLAGS), flags & !1);
    }
    e.call(SCRAP_FREE, &args![heap, saved]);
}
