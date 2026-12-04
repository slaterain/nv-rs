//! The world pass (`00873200`): the scene culled into the world accumulator, then its two halves
//! drawn (handed to the drawing thread when it is on, `engine_core::draw_thread`), the two short
//! passes after it, the camera's motion test and the sun's query; and the `Main` object's small
//! getters and setters it and the frame's other passes use.
//!
//! With the global `011f94b4` clear the root's child is culled at once (`AccumulateScene`); set, the
//! shadow scene node's children are spread over three lists, the multithreaded task takes one and
//! `AccumulateSceneList` the other two through a culling process on the stack.

use super::world::{child, flag, root, set_flag, MAIN_WORLD_ACCUM};
use super::FAMILY;
use crate::{culling, dispatch, multibound, scene, scene_node, shader};
use engine_core::ptr::Ptr;
use engine_core::stage_time::{self, Column, Point};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The `Main` object's first-person accumulator `NiPointer` (+0x8c) and the second pass's (+0x94).
const MAIN_FIRST_PERSON_ACCUM: u32 = 0x8c;
const MAIN_SECOND_ACCUM: u32 = 0x94;
/// The player (`011dea3c`), the world (`011dea10`), the root `NiPointer` (`011deb7c`), the image-space
/// manager (`011f91ac`), the shadow scene node table (`011f91c8`), the threads setting (`011c3ea4`).
pub(super) const PLAYER: u32 = 0x011d_ea3c;
const WORLD: u32 = 0x011d_ea10;
const ROOT: u32 = 0x011d_eb7c;
pub(super) const IMAGE_SPACE: u32 = 0x011f_91ac;
const SCENE_NODE_TABLE: u32 = 0x011f_91c8;
const SETTING_THREADS: u32 = 0x011c_3ea4;
/// The sorted accumulation's switch (`011f94b4`), the camera motion test's (`011f94a9`).
const SORTED: u32 = 0x011f_94b4;
const MOTION_TEST: u32 = 0x011f_94a9;
/// The double zero the water group's float is compared with (`00871220`).
const DOUBLE_ZERO: u32 = 0x0101_2060;

/// The heap context scope the passes open (`00404eb0`: the scope, its value, 1, the source file and
/// line) and close (`00404ee0`, or its body `00404f70` where the exe calls that): the scene family's.
pub(super) fn scope_open(e: &mut Engine, guard: u32, value: u32, source: u32, line: u32) {
    typed_call!(
        scene::FAMILY,
        0x0040_4eb0,
        scene::helpers::scope_enter(e, Ptr::new(guard), value, 1, source, line)
    );
}

pub(super) fn scope_close(e: &mut Engine, guard: u32) {
    typed_call!(
        scene::FAMILY,
        0x0040_4ee0,
        scene::helpers::scope_leave(e, Ptr::new(guard))
    );
}

fn scope_restore(e: &mut Engine, guard: u32) {
    typed_call!(
        scene::FAMILY,
        0x0040_4f70,
        scene::helpers::scope_restore(e, Ptr::new(guard))
    );
}

/// The callees by address: the player's 3D (`00950bb0`), the image-space group (`004ebbc0`), the
/// culling process's accumulator set (`004a0fd0`), the scene's culling (`AccumulateScene` `00b6bee0`, `AccumulateSceneList`
/// `00b6bfc0`), the lists' constructor, push, `RemoveAll` and destructor (`0048f200`, `004ed8c0`,
/// `004ed900`, `004a1a30`), the rendering system's stage calls (`00ba30f0`, `00ba3130`) and task
/// (`AddAccumTask` `00ba3390`).
const PLAYER_NODE: u32 = 0x0095_0bb0;
const IMAGE_SPACE_GROUP: u32 = 0x004e_bbc0;
pub(super) const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const ACCUMULATE_SCENE_LIST: u32 = 0x00b6_bfc0;
const LIST_CTOR: u32 = 0x0048_f200;
const LIST_PUSH: u32 = 0x004e_d8c0;
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const LIST_DTOR: u32 = 0x004a_1a30;
const MT_SYSTEM: u32 = 0x0120_0088;
/// The profiler scope's source file name.
pub(super) const SOURCE_FILE_NAME: u32 = 0x0108_29c4;

/// The scene target of an object (`008d80e0`): its word +0xb4.
#[inline(always)]
pub(super) fn scene_target(e: &Engine, object: u32) -> u32 {
    e.mem.u32(object.wrapping_add(0xb4))
}

/// Shadow scene node `index` of the table (`00450b80`).
#[inline(always)]
fn scene_node(e: &Engine, index: u32) -> u32 {
    e.mem
        .u32(SCENE_NODE_TABLE.wrapping_add(index.wrapping_mul(4)))
}

/// The player's 3D (`00950bb0(player, n)`).
pub(super) fn player_node(e: &mut Engine, n: u32) -> u32 {
    let player = e.mem.u32(PLAYER);
    e.call(PLAYER_NODE, &args![player, n]).u32()
}

/// The `NiPointer` at `slot` (`00559450`).
pub(super) fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 00874460
/// `thiscall(process, value)`: the culling process's word +0xc0 (its compound frustum's operations).
pub fn set_operations(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xc0), value);
}

// Typed from 00874480
/// `thiscall(object)`: the word at +0xfc.
pub fn word_fc(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0xfc))
}

// Typed from 00874650
/// `thiscall(node)`: the shadow scene node's byte +0x1dc.
pub fn byte_1dc(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x1dc))
}

// Typed from 00874670
/// `thiscall(node)`: the address of the shadow scene node's +0x138 (its compound frustum).
pub fn compound_frustum(_e: &mut Engine, this: Ptr) -> Ptr {
    this.byte_add(0x138)
}

// Typed from 00874690
/// The object the `NiPointer` global `011c7840` holds.
pub fn held_7840(e: &mut Engine) -> u32 {
    held(e, 0x011c_7840)
}

// Typed from 008746a0
/// The object the `NiPointer` global `011c7810` holds.
pub fn held_7810(e: &mut Engine) -> u32 {
    held(e, 0x011c_7810)
}

// Typed from 008746b0
/// The object the `NiPointer` global `011c781c` holds.
pub fn held_781c(e: &mut Engine) -> u32 {
    held(e, 0x011c_781c)
}

// Typed from 008746c0
/// Clears the word `011ff0f0`.
pub fn clear_f0f0(e: &mut Engine) {
    e.set_global(0x011f_f0f0, 0u32);
}

// Typed from 00871220
/// `thiscall(group)`: whether the image-space group's float +0x70 is above the double zero.
pub fn group_active(e: &mut Engine, this: Ptr) -> bool {
    f64::from(e.mem.f32(this.addr().wrapping_add(0x70))) > e.global::<f64>(DOUBLE_ZERO)
}

// Typed from 00871260
/// Whether the `NiPointer` global `011c7810` holds an object for which `00453470` answers non-zero.
pub fn held_7810_set(e: &mut Engine) -> bool {
    if held(e, 0x011c_7810) == 0 {
        return false;
    }
    let object = held(e, 0x011c_7810);
    e.call(0x0045_3470, &args![object]).u32() != 0
}

// Typed from 00872dd0
/// `cdecl(first, second)`: the bytes `011f9fc3` and `011f9fc4`.
pub fn set_fc3_fc4(e: &mut Engine, first: u8, second: u8) {
    e.set_global(0x011f_9fc3, first);
    e.set_global(0x011f_9fc4, second);
}

// Typed from 00872df0
/// `cdecl(value)`: the byte `011f9fc5`.
pub fn set_fc5(e: &mut Engine, value: u8) {
    e.set_global(0x011f_9fc5, value);
}

/// The three floats at `from` as words.
fn point(e: &Engine, from: u32) -> [u32; 3] {
    [0, 4, 8].map(|k| e.mem.u32(from.wrapping_add(k)))
}

/// The camera's previous position and direction (`012003e0`, `012003d4`), the motion flag
/// (`012003cc`), the start direction (`011a9490`) and the limit (the double at `01031148`).
const LAST_POSITION: u32 = 0x0120_03e0;
const LAST_DIRECTION: u32 = 0x0120_03d4;
const MOVED: u32 = 0x0120_03cc;
const START_DIRECTION: u32 = 0x011a_9490;
const MOTION_LIMIT: u32 = 0x0103_1148;

// Typed from 008744a0
/// `cdecl(camera)`: whether the camera moved since the last call. With no camera, the start direction
/// becomes the last one and the flag clears. Otherwise the camera's position (+0x8c) and first
/// rotation column (`0045bba0`) less the last ones, each difference divided by the last value, set
/// the flag when any quotient is above the limit (0.01); the two become the last ones. The six
/// quotients are each one division of two floats, stored (plain `f32`, main only).
pub fn camera_motion(e: &mut Engine, camera: u32) {
    if camera == 0 {
        let start = point(e, START_DIRECTION);
        for (k, word) in (0u32..).zip(start) {
            e.set_global(LAST_DIRECTION.wrapping_add(4 * k), word);
        }
        e.set_global(MOVED, 0u8);
        return;
    }
    // `0045bb80`: the address of the camera's +0x8c.
    let position_at = camera.wrapping_add(0x8c);
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        let (position, direction) = (frame, frame + 0x10);
        let (moved_by, turned_by) = (frame + 0x20, frame + 0x30);
        let (quotient_a, quotient_b) = (frame + 0x40, frame + 0x50);
        for (k, word) in (0u32..).zip(point(e, position_at)) {
            e.mem.set_u32(position + 4 * k, word);
        }
        typed_call!(
            crate::draw::FAMILY,
            0x0045_bba0,
            crate::draw::packet::rotation_column_0(e, camera, direction)
        );
        for (from, to, last) in [
            (position, moved_by, LAST_POSITION),
            (direction, turned_by, LAST_DIRECTION),
        ] {
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(e, Ptr::new(from), Ptr::new(to), Ptr::new(last))
            );
        }
        for (difference, quotient, last) in [
            (moved_by, quotient_a, LAST_POSITION),
            (turned_by, quotient_b, LAST_DIRECTION),
        ] {
            let [x, y, z] =
                [0u32, 1, 2].map(|k| e.mem.f32(difference + 4 * k) / e.global::<f32>(last + 4 * k));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, quotient, x, y, z)
            );
        }
        let limit: f64 = e.global(MOTION_LIMIT);
        let moved = [quotient_a, quotient_b]
            .iter()
            .any(|&block| (0..3).any(|k| limit < f64::from(e.mem.f32(block + 4 * k))));
        e.set_global(MOVED, u8::from(moved));
        for k in 0..3 {
            let word = e.mem.u32(position + 4 * k);
            e.set_global(LAST_POSITION + 4 * k, word);
            let word = e.mem.u32(direction + 4 * k);
            e.set_global(LAST_DIRECTION + 4 * k, word);
        }
    });
}

/// `NiTPointerList::AddTail` of `value` through the cell (`004ed8c0` takes the cell's address).
fn push(e: &mut Engine, list: u32, cell: u32, value: u32) {
    e.mem.set_u32(cell, value);
    e.call(LIST_PUSH, &args![list, cell]);
}

/// `node` pushed when it is set and its flag is clear.
fn push_shown(e: &mut Engine, list: u32, cell: u32, node: u32) {
    if node != 0 && flag(e, node) == 0 {
        push(e, list, cell, node);
    }
}

/// `value` pushed on `odd` for an odd `index`, else on `even`.
fn push_by_parity(e: &mut Engine, (odd, even): (u32, u32), cell: u32, index: u32, value: u32) {
    push(e, if index & 1 != 0 { odd } else { even }, cell, value);
}

/// Child `slot` of a node's array (`0045bc00`, null past the count).
fn node_child(e: &mut Engine, node: u32, slot: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_bc00,
        multibound::getters::node_child(e, Ptr::new(node), slot)
    )
}

/// A node's child count (`0043b480`) and child `index` (`0043b4a0`).
fn child_count(e: &mut Engine, node: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, Ptr::new(node))
    ))
}
fn child_at(e: &mut Engine, node: u32, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(node), index)
    )
    .addr()
}

/// A node's object (virtual slot 0xc: its `NiNode` when it is one).
fn as_node(e: &mut Engine, object: u32) -> u32 {
    e.vcall(object, 0xc, &args![]).u32()
}

/// Each child of `group` from `first` on that is set and shown, pushed by its index's parity.
fn push_children(e: &mut Engine, lists: (u32, u32), cell: u32, group: u32, first: u32) {
    let mut i = first;
    while i < child_count(e, group) {
        let leaf = child_at(e, group, i);
        if leaf != 0 && flag(e, leaf) == 0 {
            push_by_parity(e, lists, cell, i, leaf);
        }
        i += 1;
    }
}

/// The exterior's spread: the group's children (by their index's parity), their children's
/// children, and the grandchildren's own children (from the second on under the seventh).
fn spread_exterior(e: &mut Engine, lists: (u32, u32), cell: u32, group: u32) {
    if group == 0 || flag(e, group) != 0 {
        return;
    }
    let mut i = 0;
    while i < child_count(e, group) {
        let outer = child_at(e, group, i);
        if outer != 0 {
            let middle = as_node(e, outer);
            if middle != 0 && flag(e, middle) == 0 {
                let mut j = 0;
                while j < child_count(e, middle) {
                    let item = child_at(e, middle, j);
                    if item != 0 {
                        let inner = as_node(e, item);
                        if inner == 0 {
                            push_by_parity(e, lists, cell, i, item);
                        } else if flag(e, inner) == 0 {
                            let mut k = u32::from(j == 6);
                            while k < child_count(e, inner) {
                                let leaf = child_at(e, inner, k);
                                if leaf != 0 && flag(e, leaf) == 0 {
                                    push_by_parity(e, lists, cell, i, leaf);
                                }
                                k += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
        }
        i += 1;
    }
}

/// The geometry of each listed object the target's process shares (`00c4f320`) pushed by a running
/// count: from a reference's list `list` (`0057cbe0` steps it), each item's geometry (`0045c4c0`).
/// With `members`, the list is a holder list whose holders' members are walked, a member that
/// `00874480` and `009b4440` pass handing its shared compound frustum to the shadow scene node first.
#[allow(clippy::too_many_arguments)] // the walk's own locals, as the exe keeps them
fn push_shared(
    e: &mut Engine,
    lists: (u32, u32),
    cell: u32,
    cursor: u32,
    target: u32,
    item: u32,
    counter: &mut u32,
) {
    let geometry = e.call(0x0045_c4c0, &args![item]).u32();
    let shared = typed_call!(
        culling::FAMILY,
        0x00c4_f320,
        culling::shared::add_shared(e, Ptr::new(target), geometry)
    );
    if shared == 0 {
        return;
    }
    let geometry = e.call(0x0045_c4c0, &args![item]).u32();
    if geometry == 0 {
        return;
    }
    if cursor != 0
        && typed_call!(FAMILY, 0x0087_4480, word_fc(e, Ptr::new(item))) != 0
        && e.call(0x009b_4440, &args![item]).u32() != 0
    {
        let frustum = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        let node = scene_node(e, 0);
        typed_call!(
            scene_node::FAMILY,
            0x00b5_ba80,
            scene_node::shared_frustum::build_shared_compound_frustum(
                e,
                Ptr::new(node),
                frustum,
                item
            )
        );
    }
    push_by_parity(e, lists, cell, *counter, geometry);
    *counter += 1;
}

/// The interior's spread: the room children, the portal-graph objects, the shared geometries of
/// the current cell's references, and the portal graph's always-rendered objects.
fn spread_interior(
    e: &mut Engine,
    (lists, list_c): ((u32, u32), u32),
    cell: u32,
    (iter_a, iter_b): (u32, u32),
    mut group: u32,
    target: u32,
) {
    let (odd, even) = lists;
    if typed_call!(FAMILY, 0x0087_4650, byte_1dc(e, Ptr::new(scene_node(e, 0)))) != 0 {
        let node = node_child(e, group, 0);
        push_shown(e, even, cell, node);
        let node = node_child(e, group, 1);
        push_shown(e, odd, cell, node);
        let node = node_child(e, group, 2);
        if node != 0 {
            group = as_node(e, node);
            if group != 0 && flag(e, group) == 0 {
                let mut i = 0;
                while i < child_count(e, group) {
                    let outer = child_at(e, group, i);
                    if outer != 0 && i != 4 && i != 0 {
                        let middle = as_node(e, outer);
                        if middle != 0 && flag(e, middle) == 0 {
                            push_children(e, lists, cell, middle, u32::from(i == 6));
                        }
                    }
                    i += 1;
                }
            }
        }
    } else {
        let node = node_child(e, group, 2);
        if node != 0 {
            group = as_node(e, node);
            if group != 0 && flag(e, group) == 0 {
                let node = node_child(e, group, 7);
                if node != 0 {
                    group = as_node(e, node);
                    if group != 0 {
                        push_children(e, lists, cell, group, 0);
                    }
                }
            }
        }
    }
    // The renderable objects of the shadow scene node's portal graph (`00454b30`, its +0x1e0).
    let owner = e.mem.u32(scene_node(e, 0).wrapping_add(0x1e0));
    // `00436aa0`: the address of the owner's +0x30.
    let list_head = if owner != 0 {
        owner.wrapping_add(0x30)
    } else {
        0
    };
    let first = if list_head != 0 {
        held(e, list_head)
    } else {
        0
    };
    let mut counter = 0u32;
    e.mem.set_u32(iter_a, first);
    while e.mem.u32(iter_a) != 0 {
        let slot = typed_call!(
            scene::FAMILY,
            0x0057_cbe0,
            scene::frame::list_step(e, Ptr::new(owner.wrapping_add(0x30)), Ptr::new(iter_a))
        );
        let holder = held(e, slot);
        if holder == 0 {
            continue;
        }
        let members = e.call(0x006a_b360, &args![holder]).u32();
        if typed_call!(
            scene::FAMILY,
            0x0076_b610,
            scene::helpers::word_8_is_zero(e, Ptr::new(members))
        ) {
            continue;
        }
        let members = e.call(0x006a_b360, &args![holder]).u32();
        let first_member = held(e, members);
        if first_member == 0 {
            continue;
        }
        e.mem.set_u32(iter_b, first_member);
        while e.mem.u32(iter_b) != 0 {
            let members = e.call(0x006a_b360, &args![holder]).u32();
            let slot = typed_call!(
                scene::FAMILY,
                0x0057_cbe0,
                scene::frame::list_step(e, Ptr::new(members), Ptr::new(iter_b))
            );
            let item = e.mem.u32(slot);
            if item != 0 {
                push_shared(e, lists, cell, 1, target, item, &mut counter);
            }
        }
    }
    if typed_call!(FAMILY, 0x0087_4650, byte_1dc(e, Ptr::new(scene_node(e, 0)))) != 0 {
        let list = typed_call!(
            scene::FAMILY,
            0x007d_6bb0,
            scene::frame::member_at_14(e, Ptr::new(owner))
        )
        .addr();
        let first = held(e, list);
        e.mem.set_u32(iter_a, first);
        while e.mem.u32(iter_a) != 0 {
            let list = typed_call!(
                scene::FAMILY,
                0x007d_6bb0,
                scene::frame::member_at_14(e, Ptr::new(owner))
            )
            .addr();
            let slot = typed_call!(
                scene::FAMILY,
                0x0057_cbe0,
                scene::frame::list_step(e, Ptr::new(list), Ptr::new(iter_a))
            );
            let item = e.mem.u32(slot);
            if item != 0 {
                push_shared(e, lists, cell, 0, target, item, &mut counter);
            }
        }
    }
    let world = e.mem.u32(WORLD);
    let current = e.call(0x0045_7070, &args![world]).u32();
    let graph = e.call(0x009d_9f20, &args![current]).u32();
    if graph != 0 {
        let mut i = 0;
        while i < u32::from(typed_call!(
            culling::FAMILY,
            0x00c5_b5d0,
            culling::shared::always_render_count(e, Ptr::new(graph))
        )) {
            let always = typed_call!(
                culling::FAMILY,
                0x00c5_b5a0,
                culling::shared::always_render_at(e, Ptr::new(graph), i)
            );
            if always != 0 {
                push(e, list_c, cell, always);
            }
            i += 1;
        }
    }
}

/// The sorted accumulation (the switch `011f94b4` set): the shadow scene node's children spread
/// over three lists (`a` odd positions, `b` even ones, `c` the fixed children), the multithreaded
/// task given `a`, and `AccumulateSceneList` run on `b` and `c` through a culling process.
fn sort_and_accumulate(e: &mut Engine, this: u32, target: u32, root_child: u32) {
    e.with_stack(0x110, |e, frame| {
        let frame = frame.addr();
        let (list_a, list_b, list_c) = (frame, frame + 0x0c, frame + 0x18);
        let cell = frame + 0x24;
        let iters = (frame + 0x28, frame + 0x2c);
        let culler = frame + 0x40;
        let lists = (list_a, list_b);
        for list in [list_a, list_b, list_c] {
            e.call(LIST_CTOR, &args![list]);
        }
        let node = scene_node(e, 0);
        let mut group = 0;
        let child = node_child(e, node, 0);
        push_shown(e, list_c, cell, child);
        let child = node_child(e, node, 1);
        push_shown(e, list_c, cell, child);
        let child = node_child(e, node, 2);
        if child != 0 && flag(e, child) == 0 {
            group = as_node(e, child);
        }
        if group != 0 {
            for slot in 0..3 {
                let child = node_child(e, group, slot);
                push_shown(e, list_a, cell, child);
            }
        }
        let child = node_child(e, node, 3);
        let group = as_node(e, child);
        let world = e.mem.u32(WORLD);
        // `005f36f0`: the world's word +0x34.
        if e.mem.u32(world.wrapping_add(0x34)) == 0 {
            spread_exterior(e, lists, cell, group);
        } else {
            spread_interior(e, (lists, list_c), cell, iters, group, target);
        }
        for (slot, list) in [(4, list_c), (5, list_c), (6, list_a)] {
            let child = node_child(e, node, slot);
            push_shown(e, list, cell, child);
        }
        push_children(e, lists, cell, node, 7);
        // `0041fd00`: the process's word +0xc.
        e.mem.set_u32(target.wrapping_add(0xc), root_child);
        let node = scene_node(e, 0);
        typed_call!(
            scene_node::FAMILY,
            0x00b5_e870,
            scene_node::visible::pre_on_visible(e, Ptr::new(node), target)
        );
        let node = scene_node(e, 0);
        let frustum = typed_call!(FAMILY, 0x0087_4670, compound_frustum(e, Ptr::new(node)));
        if frustum.addr() != 0 {
            let node = scene_node(e, 0);
            let frustum = typed_call!(FAMILY, 0x0087_4670, compound_frustum(e, Ptr::new(node)));
            e.call(0x00c4_9850, &args![frustum.addr()]);
        }
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        e.vcall(accumulator, 0x8c, &args![root_child]);
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        typed_call!(
            shader::FAMILY,
            0x00b5_4ac0,
            shader::tasks::set_accumulator(e, accumulator)
        );
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        // `0043c4b0`: the renderer.
        let renderer = e.global::<u32>(0x011f_4748);
        typed_call!(
            scene::FAMILY,
            0x004d_c540,
            scene::frame::assign_at_8(e, Ptr::new(renderer), Ptr::new(accumulator))
        );
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        let node = scene_node(e, 0);
        let operations = typed_call!(FAMILY, 0x0087_4670, compound_frustum(e, Ptr::new(node)));
        // `004ea970`: the rendering system.
        typed_call!(
            shader::FAMILY,
            0x00ba_3390,
            shader::tasks::add_accum_task(
                e,
                Ptr::new(MT_SYSTEM),
                root_child,
                operations.addr(),
                0,
                list_a,
                0,
                accumulator,
                0,
                0x15,
                1
            )
        );
        super::stage_release(e, 0, 0x15);
        let tls = e.tls();
        e.mem.set_u32(tls + 0x2bc, 0);
        e.call(0x004a_0eb0, &args![culler, 0u32]);
        e.mem.set_u32(culler.wrapping_add(0xc), root_child);
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(culler), Ptr::new(accumulator))
        );
        let node = scene_node(e, 0);
        let operations = typed_call!(FAMILY, 0x0087_4670, compound_frustum(e, Ptr::new(node)));
        typed_call!(
            FAMILY,
            0x0087_4460,
            set_operations(e, Ptr::new(culler), operations.addr())
        );
        e.call(ACCUMULATE_SCENE_LIST, &args![root_child, list_b, culler]);
        typed_call!(FAMILY, 0x0087_4460, set_operations(e, Ptr::new(culler), 0));
        e.call(ACCUMULATE_SCENE_LIST, &args![root_child, list_c, culler]);
        super::stage_wait(e, 1, 0x15);
        e.call(LIST_REMOVE_ALL, &args![list_a]);
        e.call(LIST_REMOVE_ALL, &args![list_b]);
        typed_call!(
            scene::FAMILY,
            0x004a_0f60,
            scene::frame::culling_process_destruct(e, Ptr::new(culler))
        );
        for list in [list_c, list_b, list_a] {
            e.call(LIST_DTOR, &args![list]);
        }
    });
}

/// One of the two short passes after the world pass: the objects of `00874690` (`second` false) or
/// of `008746a0` / `008746b0` (`second` true) accumulated and drawn with the second accumulator.
fn extra_pass(e: &mut Engine, this: u32, world_target: u32, second: bool) {
    typed_call!(FAMILY, 0x0087_46c0, clear_f0f0(e));
    let root = root(e);
    let target = scene_target(e, root);
    e.call(0x004f_b0b0, &args![target, 1u32]);
    let root_pointer = held(e, ROOT);
    let root_child = child(e, root_pointer);
    e.call(0x00b8_03b0, &args![root_child]);
    let first = if second {
        typed_call!(FAMILY, 0x0087_46b0, held_781c(e))
    } else {
        typed_call!(FAMILY, 0x0087_4690, held_7840(e))
    };
    e.mem.set_u32(target.wrapping_add(0xc), first);
    let accumulator = held(e, this.wrapping_add(MAIN_SECOND_ACCUM));
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, Ptr::new(target), Ptr::new(accumulator))
    );
    if second {
        let middle = typed_call!(FAMILY, 0x0087_46a0, held_7810(e));
        let list = typed_call!(FAMILY, 0x0087_46b0, held_781c(e));
        e.call(ACCUMULATE_SCENE, &args![list, middle, target]);
    } else {
        let middle = e.call(0x005b_ac50, &args![]).u32();
        let list = typed_call!(FAMILY, 0x0087_4690, held_7840(e));
        e.call(ACCUMULATE_SCENE, &args![list, middle, target]);
    }
    let accumulator = held(e, this.wrapping_add(MAIN_SECOND_ACCUM));
    let list = if second {
        typed_call!(FAMILY, 0x0087_46b0, held_781c(e))
    } else {
        typed_call!(FAMILY, 0x0087_4690, held_7840(e))
    };
    e.call(0x00b6_c0d0, &args![list, accumulator, 0u32]);
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, Ptr::new(world_target), Ptr::new(0))
    );
    e.call(0x004f_b0b0, &args![target, 0u32]);
}

/// `body` timed into the step `column` (off, one load).
fn timed<R>(column: Column, body: impl FnOnce() -> R) -> R {
    let _time = stage_time::scope(column);
    body()
}

// Typed from 00873200
/// `thiscall(main, object, _, skip_pass, overlay)`: the world pass. The root's child culled into the
/// world accumulator (its byte +0x38 on unless `skip_pass`, +0x3a and the first-person
/// accumulator's +0x3a on when the image-space water group is active and the pass not skipped) with
/// the player's first-person node hidden; the world draw's first half (handed to the drawing thread
/// when it is on), the overlay target drawn when `overlay`, the second half; the shadow scene
/// node's end of the sorted accumulation, the two short passes, the threads' wait when more than one,
/// the camera motion test when asked, the sun's query on `object` when it is set (`00642860` on it
/// first), the pass bytes cleared and the node's flag put back. The exception frame's unwinding and
/// the security cookie are not the exe's work here (as in the translation).
pub fn world_pass(
    e: &mut Engine,
    this: Ptr,
    object: u32,
    _unused: u32,
    skip_pass: u8,
    overlay: u8,
) {
    let _time = stage_time::scope(Column::WorldPass);
    let this = this.addr();
    let root = root(e);
    let target = scene_target(e, root);
    e.set_global(0x011f_9684, child(e, root));
    if object != 0 {
        e.call(0x0064_2860, &args![object]);
    }
    let node = player_node(e, 1);
    let saved_flag = flag(e, node);
    let node = player_node(e, 1);
    set_flag(e, node, 1);
    let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
    e.mem
        .set_u8(accumulator.wrapping_add(0x38), u8::from(skip_pass == 0));
    let water = e.global::<u32>(IMAGE_SPACE);
    let group = e.call(IMAGE_SPACE_GROUP, &args![water, 4u32]).u32();
    for slot in [MAIN_WORLD_ACCUM, MAIN_FIRST_PERSON_ACCUM] {
        let active =
            skip_pass == 0 && typed_call!(FAMILY, 0x0087_1220, group_active(e, Ptr::new(group)));
        let accumulator = held(e, this.wrapping_add(slot));
        e.mem
            .set_u8(accumulator.wrapping_add(0x3a), u8::from(active));
    }

    e.with_stack(0x10, |e, guard| {
        let guard = guard.addr();
        scope_open(e, guard, 0xf, SOURCE_FILE_NAME, 0x1eb7);
        let root_child = child(e, root);
        e.mem.set_u32(target.wrapping_add(0xc), root_child);
        // `0045bbe0`: the address of the root child's +0xdc (its frustum).
        let frustum = root_child.wrapping_add(0xdc);
        typed_call!(
            culling::FAMILY,
            0x00a6_94a0,
            culling::process::set_frustum(e, Ptr::new(target), Ptr::new(frustum))
        );
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(target), Ptr::new(accumulator))
        );
        if e.global::<u8>(SORTED) == 0 {
            e.call(ACCUMULATE_SCENE, &args![root_child, root, target]);
        } else {
            sort_and_accumulate(e, this, target, root_child);
        }
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        let root_child = child(e, root);
        // `00b6ba20`; with the drawing thread on, posted to it.
        stage_time::point(Point::Cut);
        engine_core::draw_thread::first_half(e, root_child, accumulator, 1, overlay);
        if overlay != 0 {
            e.call(0x00b9_8380, &args![0u32, 1u32]);
            let interface = e.call(0x0070_5910, &args![]).u32();
            e.call(
                0x0080_0f30,
                &args![interface, 0u32, 2u32, 1u32, 0u32, 0u32, 0u32],
            );
            e.call(0x004e_ced0, &args![1u32]);
        }
        let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
        let root_child = child(e, root);
        // `00b6b930`; skipped when the drawing thread's job took it.
        engine_core::draw_thread::second_half(e, root_child, accumulator, 1);
        stage_time::point(Point::DrawEnd);
        if e.global::<u8>(SORTED) != 0 {
            let node = scene_node(e, 0);
            typed_call!(
                scene::FAMILY,
                0x00a8_9af0,
                scene::helpers::nothing(e, Ptr::new(node), target)
            );
        }
        typed_call!(
            scene::FAMILY,
            0x004a_0fd0,
            scene::frame::set_accumulator(e, Ptr::new(target), Ptr::new(0))
        );
        scope_restore(e, guard);
        for at in [0x38, 0x3a] {
            let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
            e.mem.set_u8(accumulator.wrapping_add(at), 0);
        }
        timed(Column::ExtraPass1, || extra_pass(e, this, target, false));
        timed(Column::ExtraPass2, || extra_pass(e, this, target, true));
        // `0043d4d0`: the setting's value at +4.
        if e.mem.i32(SETTING_THREADS.wrapping_add(4)) > 1 {
            e.call(0x008c_80e0, &args![0u32]);
        }
        if e.global::<u8>(MOTION_TEST) != 0 {
            let root_child = child(e, root);
            timed(Column::CameraMotion, || {
                typed_call!(FAMILY, 0x0087_44a0, camera_motion(e, root_child));
            });
        }
        if object != 0 {
            let root_pointer = held(e, ROOT);
            let root_child = child(e, root_pointer);
            let accumulator = held(e, this.wrapping_add(MAIN_WORLD_ACCUM));
            timed(Column::SunQueryInPass, || {
                e.call(0x0064_26a0, &args![object, 1u32, accumulator, root_child])
            });
        }
        typed_call!(FAMILY, 0x0087_2dd0, set_fc3_fc4(e, 0, 0));
        let node = player_node(e, 1);
        set_flag(e, node, saved_flag);
        scope_close(e, guard);
    });
    stage_time::point(Point::PassEnd);
    // A join after this one overlapped the frame's tail (`engine_core::draw_thread`'s counts).
    engine_core::draw_thread::world_pass_end(e);
}
