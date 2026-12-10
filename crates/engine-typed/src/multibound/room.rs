//! `BSMultiBoundRoom`: the multibound room node (a `BSMultiBoundNode` with the portal, occluder and
//! joined-multi-bound lists, the compound frustum and the light array), its members, visibility and
//! bound passes and the light array's allocator bits.
//!
//! **Floats.** The bound update copies radii through the x87 (`FLD`/`FSTP`), done here with the
//! exe's quiet/load/store steps; the rest moves words. The family's row is `Threads::Both`.

use super::{node, FAMILY};
use crate::crt;
use crate::scene_node;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `BSMultiBoundRoom`'s vtable and RTTI.
const MULTI_BOUND_ROOM_VTABLE: u32 = 0x010c_1064;
const MULTI_BOUND_ROOM_RTTI: u32 = 0x0120_2828;
/// The light array's vtable.
const LIGHT_ARRAY_VTABLE: u32 = 0x010c_117c;
/// `BSMultiBoundRoom` fields (PC offsets).
const PORTAL_LIST: u32 = 0xb4;
const OCCLUDER_LIST: u32 = 0xc0;
const COMPOUND_FRUSTUM: u32 = 0xcc;
const JOINED_MULTI_BOUND_LIST: u32 = 0xd0;
const LIGHTS: u32 = 0xdc;
const AV_OBJECT_FLAGS: u32 = 0x30;
const MULTI_BOUND: u32 = 0xac;
const PORTAL_COUNT: u32 = 0xbc;
const JOINED_COUNT: u32 = 0xd8;
const CHILDREN: u32 = 0xa0;
const CHILD_COUNT: u32 = 0xa6;
const CHILDREN_USED: u32 = 0xa8;
const CULLING_MODE: u32 = 0xb0;
const WORLD_BOUND: u32 = 0x20;
/// The room's size.
const ROOM_SIZE: u32 = 0xec;
/// The culling process's mode and frustum words.
const CULLER_MODE: u32 = 0x90;
const CULLER_FRUSTUM: u32 = 0xc0;
/// The memory manager object.
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// Members' callees.
const LIGHT_ARRAY_CONSTRUCT: u32 = 0x00c3_a220;
const PORTAL_LIST_REMOVE_ALL: u32 = 0x00b7_1300;
const OCCLUDER_LIST_REMOVE_ALL: u32 = 0x004e_d900;
const JOINED_LIST_REMOVE_ALL: u32 = 0x00c3_a2e0;
const COMPOUND_FRUSTUM_PRETHREAD: u32 = 0x00c4_9850;
const NI_AV_OBJECT_CULL: u32 = 0x00a5_9e00;
const OCCLUDER_NODE_ALLOCATE: u32 = 0x0043_a010;
const OCCLUDER_NODE_INSERT: u32 = 0x0055_9a70;
const NI_OBJECT_IS_EQUAL: u32 = 0x00a5_d470;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE_SIZED: u32 = 0x00aa_4150;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `NiBound::Merge` (`00a7f3f0`), the culling family's; `005467e0` beside it is called by address.
const NI_BOUND_MERGE: u32 = 0x00a7_f3f0;
/// The bound used for a child without one and the `double` radii compare with.
const EMPTY_BOUND: u32 = 0x011f_4288;
const RADIUS_ZERO: u32 = 0x0101_2060;

/// Clears a `NiTPointerList` (count, head, tail in the exe's order).
fn clear_pointer_list(e: &mut Engine, list: u32) {
    e.mem.set_u32(list.wrapping_add(8), 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list.wrapping_add(4), 0);
}

// Typed from 00c39640
/// `BSMultiBoundRoom::BSMultiBoundRoom`: the `BSMultiBoundNode` base, the vtable, the three
/// pointer lists cleared, the light array constructed, flag 0x800 set and `pCompoundFrustum`
/// cleared. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00c4_6970, node::construct(e, this));
    e.mem.set_u32(base, MULTI_BOUND_ROOM_VTABLE);
    clear_pointer_list(e, base.wrapping_add(PORTAL_LIST));
    clear_pointer_list(e, base.wrapping_add(OCCLUDER_LIST));
    clear_pointer_list(e, base.wrapping_add(JOINED_MULTI_BOUND_LIST));
    e.call(LIGHT_ARRAY_CONSTRUCT, &args![base.wrapping_add(LIGHTS)]);
    // `MOV ECX,1; TEST ECX,ECX; JZ`: the set branch always runs.
    let flags = e.mem.u32(base.wrapping_add(AV_OBJECT_FLAGS));
    if std::hint::black_box(1u32) != 0 {
        e.mem
            .set_u32(base.wrapping_add(AV_OBJECT_FLAGS), flags | 0x800);
    } else {
        e.mem
            .set_u32(base.wrapping_add(AV_OBJECT_FLAGS), !0x800 & flags);
    }
    e.mem.set_u32(base.wrapping_add(COMPOUND_FRUSTUM), 0);
    this
}

// Typed from 00c39770
/// The `BSMultiBoundRoom` destructor body: the vtable; the portal, occluder and joined lists
/// emptied; the light array's clear; `0045c520` on the room when it has a compound frustum; then
/// the members' destructors in reverse order (the light array's, the three remove-alls again)
/// and the `BSMultiBoundNode` destructor body.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MULTI_BOUND_ROOM_VTABLE);
    e.call(
        PORTAL_LIST_REMOVE_ALL,
        &args![base.wrapping_add(PORTAL_LIST)],
    );
    e.call(
        OCCLUDER_LIST_REMOVE_ALL,
        &args![base.wrapping_add(OCCLUDER_LIST)],
    );
    e.call(
        JOINED_LIST_REMOVE_ALL,
        &args![base.wrapping_add(JOINED_MULTI_BOUND_LIST)],
    );
    typed_call!(
        scene_node::FAMILY,
        0x00b5_af80,
        scene_node::lists::clear(e, Ptr::new(base.wrapping_add(LIGHTS)), 1)
    );
    if e.mem.u32(base.wrapping_add(COMPOUND_FRUSTUM)) != 0 {
        e.call(0x0045_c520, &args![this]);
    }
    typed_call!(
        FAMILY,
        0x00c3_a620,
        light_array_destruct(e, Ptr::new(base.wrapping_add(LIGHTS)))
    );
    e.call(
        JOINED_LIST_REMOVE_ALL,
        &args![base.wrapping_add(JOINED_MULTI_BOUND_LIST)],
    );
    e.call(
        OCCLUDER_LIST_REMOVE_ALL,
        &args![base.wrapping_add(OCCLUDER_LIST)],
    );
    e.call(
        PORTAL_LIST_REMOVE_ALL,
        &args![base.wrapping_add(PORTAL_LIST)],
    );
    typed_call!(FAMILY, 0x00c4_6af0, node::destruct(e, this));
}

/// Whether the culler's mode (+0x90, read again for each test) is 3 or 1.
fn culler_passes_all(e: &Engine, culler: u32) -> bool {
    e.mem.u32(culler.wrapping_add(CULLER_MODE)) == 3
        || e.mem.u32(culler.wrapping_add(CULLER_MODE)) == 1
}

// Typed from 00c39890
/// `BSMultiBoundRoom::OnVisible`: nothing for a room without used children and portals, or when
/// the shape's state is not 1 and the culler's mode is neither 3 nor 1. Otherwise, keeping the
/// culler's frustum and mode: a mode other than 3 becomes the room's `CullingMode`; when that is
/// neither 3 nor 1, `pCompoundFrustum` becomes the culler's frustum (its pre-thread run before
/// and after). Every child is culled, then the mode (and, unless it passes all, the frustum) is
/// restored.
pub fn on_visible(e: &mut Engine, this: Ptr, culler: Ptr) {
    let room = this.addr();
    let process = culler.addr();
    if e.mem.u16(room.wrapping_add(CHILDREN_USED)) == 0
        && e.mem.u32(room.wrapping_add(PORTAL_COUNT)) == 0
    {
        return;
    }
    let shape = e
        .mem
        .u32(e.mem.u32(room.wrapping_add(MULTI_BOUND)).wrapping_add(0xc));
    let mut state = e.mem.u32(shape.wrapping_add(8));
    if culler_passes_all(e, process) {
        state = 1;
    }
    if state != 1 && !culler_passes_all(e, process) {
        return;
    }
    let saved_frustum = e.mem.u32(process.wrapping_add(CULLER_FRUSTUM));
    let frustum = e.mem.u32(room.wrapping_add(COMPOUND_FRUSTUM));
    let saved_mode = e.mem.u32(process.wrapping_add(CULLER_MODE));
    if e.mem.u32(process.wrapping_add(CULLER_MODE)) != 3 {
        let mode = e.mem.u32(room.wrapping_add(CULLING_MODE));
        e.mem.set_u32(process.wrapping_add(CULLER_MODE), mode);
    }
    if !culler_passes_all(e, process) {
        if frustum != 0 {
            e.call(COMPOUND_FRUSTUM_PRETHREAD, &args![frustum]);
        }
        e.mem.set_u32(process.wrapping_add(CULLER_FRUSTUM), frustum);
        if frustum != 0 {
            e.call(COMPOUND_FRUSTUM_PRETHREAD, &args![frustum]);
        }
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(room.wrapping_add(CHILD_COUNT))) {
        let child = e.mem.u32(
            e.mem
                .u32(room.wrapping_add(CHILDREN))
                .wrapping_add(4 * index),
        );
        if child != 0 {
            e.call(NI_AV_OBJECT_CULL, &args![child, culler]);
        }
        index += 1;
    }
    e.mem.set_u32(process.wrapping_add(CULLER_MODE), saved_mode);
    if !culler_passes_all(e, process) {
        e.mem
            .set_u32(process.wrapping_add(CULLER_FRUSTUM), saved_frustum);
    }
}

// Typed from 00c39a80
/// Adds a non-null `occluder` to the occluder list: a node allocated on the list's allocator, its
/// +8 set to the occluder, inserted.
pub fn add_occluder(e: &mut Engine, this: Ptr, occluder: u32) {
    if occluder == 0 {
        return;
    }
    let list = this.addr().wrapping_add(OCCLUDER_LIST);
    let node = e
        .call(OCCLUDER_NODE_ALLOCATE, &args![list.wrapping_add(8)])
        .u32();
    e.mem.set_u32(node.wrapping_add(8), occluder);
    e.call(OCCLUDER_NODE_INSERT, &args![list, node]);
}

// Typed from 00c39ad0
/// For a non-null `occluder`, `00c3a250` on the occluder list with the address of the argument
/// (a stack word holding it).
pub fn remove_occluder(e: &mut Engine, this: Ptr, occluder: u32) {
    if occluder == 0 {
        return;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), occluder);
        e.call(
            0x00c3_a250,
            &args![this.addr().wrapping_add(OCCLUDER_LIST), slot],
        );
    });
}

// Typed from 00c39b00
/// `BSMultiBoundRoom::QPointWithin`: the multi-bound's slot +0x8c; while that is false and the
/// joined list has entries, each joined multi-bound's slot +0x8c in list order until one is true.
pub fn q_point_within(e: &mut Engine, this: Ptr, point: Ptr) -> bool {
    let room = this.addr();
    let multi_bound = e.mem.u32(room.wrapping_add(MULTI_BOUND));
    let mut within = e.vcall(multi_bound, 0x8c, &args![point]).bool();
    if within || e.mem.u32(room.wrapping_add(JOINED_COUNT)) == 0 {
        return within;
    }
    let mut node = e.mem.u32(room.wrapping_add(JOINED_MULTI_BOUND_LIST));
    while !within && node != 0 {
        let joined = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        within = e.vcall(joined, 0x8c, &args![point]).bool();
    }
    within
}

/// `CheckBound`'s shared shape: the multi-bound's shape slot `slot`; while that is not 1 and the
/// joined list has entries, each joined multi-bound's shape slot in turn, a nonzero answer
/// replacing the result, until it is 1.
fn check_bound_with_joined(e: &mut Engine, this: Ptr, bound: Ptr, slot: u32) -> u32 {
    let room = this.addr();
    let shape = e
        .mem
        .u32(e.mem.u32(room.wrapping_add(MULTI_BOUND)).wrapping_add(0xc));
    let mut result = e.vcall(shape, slot, &args![bound]).u32();
    if result == 1 || e.mem.u32(room.wrapping_add(JOINED_COUNT)) == 0 {
        return result;
    }
    let mut node = e.mem.u32(room.wrapping_add(JOINED_MULTI_BOUND_LIST));
    while result != 1 && node != 0 {
        let joined = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        let shape = e.mem.u32(joined.wrapping_add(0xc));
        let answer = e.vcall(shape, slot, &args![bound]).u32();
        if answer != 0 {
            result = answer;
        }
    }
    result
}

// Typed from 00c39bb0
/// `BSMultiBoundRoom::CheckBound`: the multi-bound's shape slot +0x98 with the word; while the
/// answer is not 1, each joined multi-bound's shape slot +0x98, a nonzero answer replacing it.
pub fn check_bound(e: &mut Engine, this: Ptr, bound: Ptr) -> u32 {
    check_bound_with_joined(e, this, bound, 0x98)
}

// Typed from 00c39c80
/// `BSMultiBoundRoom::CheckBound`, the other overload: as `00c39bb0` with slot +0x94.
pub fn check_bound_ov2(e: &mut Engine, this: Ptr, bound: Ptr) -> u32 {
    check_bound_with_joined(e, this, bound, 0x94)
}

/// Whether a child has a world bound whose radius is not the `double` at `01012060`
/// (unordered counts as different).
fn child_has_radius(e: &Engine, child: u32) -> bool {
    let bound = e.mem.u32(child.wrapping_add(WORLD_BOUND));
    if bound == 0 {
        return false;
    }
    let radius = x87_load32(x87_quiet_bits(e.mem.u32(bound.wrapping_add(0xc))));
    radius != f64::from_bits(e.mem.u64(RADIUS_ZERO))
}

// Typed from 00c39d50
/// `BSMultiBoundRoom::UpdateWorldBound`: with a multi-bound that has a shape, `005467e0` runs,
/// the shape's slot +0xa4 sets the world bound, and every joined multi-bound's shape writes its
/// bound into a stack `NiBound` merged into the world bound. Otherwise as the node's update: the
/// radius cleared when there is a world bound and flag 0x80000 is set, the first child with a
/// non-zero radius copied in, every later one merged.
pub fn update_world_bound(e: &mut Engine, this: Ptr) {
    let room = this.addr();
    let multi_bound = e.mem.u32(room.wrapping_add(MULTI_BOUND));
    if multi_bound != 0 {
        let shape = e
            .mem
            .u32(e.mem.u32(room.wrapping_add(MULTI_BOUND)).wrapping_add(0xc));
        if shape != 0 {
            e.call(0x0054_67e0, &args![this]);
            let world = e.mem.u32(room.wrapping_add(WORLD_BOUND));
            e.vcall(shape, 0xa4, &args![world]);
            if e.mem.u32(room.wrapping_add(JOINED_COUNT)) == 0 {
                return;
            }
            let mut node = e.mem.u32(room.wrapping_add(JOINED_MULTI_BOUND_LIST));
            e.with_stack(0x10, |e, bound| {
                while node != 0 {
                    let joined = e.mem.u32(node.wrapping_add(8));
                    node = e.mem.u32(node);
                    let shape = e.mem.u32(joined.wrapping_add(0xc));
                    e.vcall(shape, 0xa4, &args![bound]);
                    let world = e.mem.u32(room.wrapping_add(WORLD_BOUND));
                    e.call(NI_BOUND_MERGE, &args![world, bound]);
                }
            });
            return;
        }
    }
    let world = e.mem.u32(room.wrapping_add(WORLD_BOUND));
    if world != 0 && e.mem.u32(room.wrapping_add(AV_OBJECT_FLAGS)) & 0x8_0000 != 0 {
        e.mem.set_u32(world.wrapping_add(0xc), x87_store32(0.0));
    }
    let count = u32::from(e.mem.u16(room.wrapping_add(CHILD_COUNT)));
    let bound_of = |e: &Engine, child: u32| {
        let bound = e.mem.u32(child.wrapping_add(WORLD_BOUND));
        if bound == 0 {
            EMPTY_BOUND
        } else {
            bound
        }
    };
    let mut index = 0u32;
    while index < count {
        let child = e.mem.u32(
            e.mem
                .u32(room.wrapping_add(CHILDREN))
                .wrapping_add(4 * index),
        );
        index += 1;
        if child != 0 && child_has_radius(e, child) {
            e.call(0x0054_67e0, &args![this]);
            let source = bound_of(e, child);
            let world = e.mem.u32(room.wrapping_add(WORLD_BOUND));
            let radius = x87_quiet_bits(e.mem.u32(source.wrapping_add(0xc)));
            for word in 0..3 {
                let value = e.mem.u32(source.wrapping_add(4 * word));
                e.mem.set_u32(world.wrapping_add(4 * word), value);
            }
            e.mem
                .set_u32(world.wrapping_add(0xc), x87_quiet_bits(radius));
            break;
        }
    }
    while index < count {
        let child = e.mem.u32(
            e.mem
                .u32(room.wrapping_add(CHILDREN))
                .wrapping_add(4 * index),
        );
        if child != 0 && child_has_radius(e, child) {
            let source = bound_of(e, child);
            let world = e.mem.u32(room.wrapping_add(WORLD_BOUND));
            e.call(NI_BOUND_MERGE, &args![world, source]);
        }
        index += 1;
    }
}

// Typed from 00c3a080
/// Slot +0x48 of the room's vtable (where the node has `CreateClone`): answers 0.
pub fn slot_48(_e: &mut Engine, _this: Ptr, _unused: u32) -> u32 {
    0
}

// Typed from 00c3a090
/// Slot +0x5c of the room's vtable (the node's `IsEqual`): `NiObject::IsEqual` with the other
/// object, its `EAX` passed through.
pub fn slot_5c(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    e.call(NI_OBJECT_IS_EQUAL, &args![this, other]).u32()
}

// Typed from 00c3a0c0
/// `BSMultiBoundRoom::GetViewerStrings`: the node's strings, then the class name added through
/// a local word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c4_6e70,
        node::get_viewer_strings(e, this, strings)
    );
    let name = e.mem.u32(MULTI_BOUND_ROOM_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, local]);
    });
}

// Typed from 00c3a100
/// Slot +0x50 of the room's vtable (the node's `LinkObject`): does nothing.
pub fn slot_50(_e: &mut Engine, _this: Ptr, _unused: u32) {}

// Typed from 00c3a110
/// Slot +0x4c of the room's vtable (the node's `LoadBinary`): does nothing.
pub fn slot_4c(_e: &mut Engine, _this: Ptr, _unused: u32) {}

// Typed from 00c3a120
/// Slot +0x58 of the room's vtable (the node's `SaveBinary`): does nothing.
pub fn slot_58(_e: &mut Engine, _this: Ptr, _unused: u32) {}

// Typed from 00c3a130
/// Slot +0x54 of the room's vtable (the node's `RegisterStreamables`): answers true.
pub fn slot_54(_e: &mut Engine, _this: Ptr, _unused: u32) -> bool {
    true
}

// Typed from 00c3a620
/// The `BSSimpleArray<ShadowSceneLight*,1024>` destructor body: its vtable, then its clear.
pub fn light_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), LIGHT_ARRAY_VTABLE);
    typed_call!(
        scene_node::FAMILY,
        0x00b5_af80,
        scene_node::lists::clear(e, this, 1)
    );
}

// Typed from 00c3a6a0
/// `BSSimpleArray<ShadowSceneLight*,1024>::_scalar_deleting_destructor_`: the destructor body,
/// then with flag bit 0 the object given back to the memory manager. Answers `this`.
pub fn light_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_a620, light_array_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c3a140
/// `BSMultiBoundRoom` scalar deleting destructor: the destructor body and, when bit 0 of the
/// flags is set, the sized free of 0xec bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c3_9770, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), ROOM_SIZE)
        );
    }
    this
}

// Typed from 00c3a610
/// `BSMultiBoundRoom::GetRTTI`: the class's RTTI address.
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    MULTI_BOUND_ROOM_RTTI
}

// Typed from 00c3a640
/// An allocator's allocate of `count` pointers (`count * 4` bytes) from the memory manager.
pub fn allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, count << 2])
        .u32()
}

// Typed from 00c3a670
/// `00aa4150` on the memory manager with `block` and `count * 4`, answering the block it gives
/// (a `BSSimpleArray`'s `_Reallocate`).
pub fn reallocate(e: &mut Engine, _this: Ptr, block: u32, count: u32) -> u32 {
    e.call(MEMORY_FREE_SIZED, &args![MEMORY_MANAGER, block, count << 2])
        .u32()
}
