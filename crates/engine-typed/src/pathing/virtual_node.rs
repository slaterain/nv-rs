//! `VirtualPathingNode` (the `virtualpathingnode` unit of `fallout shared/pathfinding`) and the
//! save/load pair and the `BGSDistantObjectBlock` constructor and destructor of the `run_006f50b0`
//! unit: the node's constructors from a location, one object, an object with a point and a door, or
//! a point and an object, the point copier, the one-shot navmesh resolve, `SetLocation`, the
//! save-game pair that writes the flags, the door's form id and the location through its vtable,
//! and the distant-object block's construction (with its load task started through slot +0x20) and
//! teardown.
//!
//! These routines do not use floating-point arithmetic.

use super::layout::{PathingLocation, VirtualPathingNode};
use super::FAMILY;
use crate::{distant_terrain, image};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

image! {
    /// `BGSDistantObjectBlock` (Xbox PDB), 0x2C bytes: the terrain node, the mesh, scene-node,
    /// old-mesh and two stinger `NiPointer`s, the two load-task pointers, the flag bytes and the
    /// detach count.
    pub struct DistantObjectBlock / DistantObjectBlockImage: 0x2c {
        0x00 node: u32,
        0x04 mesh: u32,
        0x08 scene_node: u32,
        0x0c old_mesh: u32,
        0x10 node_stinger: u32,
        0x14 node_stinger_old: u32,
        0x18 load_task: u32,
        0x1c load_task_stinger: u32,
        0x20 done_loading: u8,
        0x21 attached: u8,
        0x22 prepared: u8,
        0x23 high_priority: u8,
        0x24 detach_flag: u8,
        0x25 pad: [u8; 3],
        0x28 detach_count: u32,
    }
}

/// Callees by address.
const LOCATION_SET_FROM: u32 = 0x006d_d3e0;
const LOCATION_RESOLVE: u32 = 0x006d_d6f0;
const SAVE_DATA: u32 = 0x0086_5e50;
const SAVE_FORM_ID: u32 = 0x0086_5df0;
const LOAD_DATA: u32 = 0x0086_4980;
const LOAD_FORM_ID: u32 = 0x0086_48a0;
const FORM_FOR_ID: u32 = 0x0048_39c0;
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
/// The type descriptors of `TESForm` and `TESObjectREFR` (RTTI names at +8).
const TESFORM_TYPE: u32 = 0x0118_3028;
const TESOBJECTREFR_TYPE: u32 = 0x0118_41cc;
/// `PathingLocation` vtable slots (Xbox PDB).
const SLOT_SAVE_GAME: u32 = 0x00;
const SLOT_LOAD_GAME: u32 = 0x04;
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const TASK_POINTER_CONSTRUCT: u32 = 0x0052_8cb0;
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
const TASK_POINTER_ASSIGN: u32 = 0x006f_74f0;
const FIRST_WORD: u32 = 0x0055_9450;
const SCOPE_BEGIN: u32 = 0x0040_4eb0;
const SCOPE_END: u32 = 0x0040_4ee0;
/// The `BGSDistantObjectBlock` source-file string the scope guard is pushed with (`0106da18`).
const SOURCE_FILE: u32 = 0x0106_da18;
const ALLOCATE: u32 = 0x0040_1000;
/// Vtable slot +0x20 of the load task, called with no arguments after the task is stored.
const SLOT_TASK_QUEUE: u32 = 0x20;
/// A counter the teardown decrements once per attached mesh pair.
const ATTACHED_BLOCKS: u32 = 0x011d_8514;
const NODE_OWNER: u32 = 0x004e_a9c0;
const SLOT_DETACH_CHILD: u32 = 0xe8;
/// The task manager (`01202d98`) and `BSTaskManager<__int64>::CancelTask` (`0044ac40`).
const TASK_MANAGER: u32 = 0x0120_2d98;
const CANCEL_TASK: u32 = 0x0044_ac40;
const RELEASE_NODE: u32 = 0x00c4_5830;
/// The object `005bb4d0` asks whether textures are purged; `00a61cd0` purges them.
const PURGE_SETTING_OWNER: u32 = 0x011d_ea0c;
const SHOULD_PURGE: u32 = 0x005b_b4d0;
const TASK_POINTER_DESTROY: u32 = 0x0044_cbf0;
const NI_POINTER_DESTROY: u32 = 0x0045_cec0;

/// The location member of `this`, at +4.
#[inline(always)]
fn location_of(node: Ptr<VirtualPathingNode>) -> Ptr<PathingLocation> {
    node.at(VirtualPathingNode::location)
}

// Typed from 006f4da0
/// `VirtualPathingNode::VirtualPathingNode` (Xbox PDB): the location (constructed, then assigned
/// from `location`), the door reference, flags 6, and flag 1 when the location resolves its navmesh
/// information (`006dd6f0` with 0). Returns `this` (`thiscall(this, location, door) -> this`).
pub fn from_location(e: &mut Engine, this: Ptr, location: u32, door: u32) -> Ptr {
    let node = this.cast::<VirtualPathingNode>();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, location_of(node))
    );
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(e, location_of(node), Ptr::<PathingLocation>::new(location))
    );
    e.set(node, VirtualPathingNode::door, door);
    e.set(node, VirtualPathingNode::flags, 6);
    if e.call(LOCATION_RESOLVE, &args![location_of(node).addr(), 0u32])
        .bool()
    {
        let flags = e.get(node, VirtualPathingNode::flags);
        e.set(node, VirtualPathingNode::flags, flags | 1);
    }
    this
}

// Typed from 006f4e40
/// A `VirtualPathingNode` constructor from one object: the location set from `source` (`006dd3e0`),
/// no door, the position copied from `source + 0x10` (`006f4ed0`), flags 1. Returns `this`
/// (`thiscall(this, source) -> this`).
pub fn from_object(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    let node = this.cast::<VirtualPathingNode>();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, location_of(node))
    );
    e.call(LOCATION_SET_FROM, &args![location_of(node).addr(), source]);
    e.set(node, VirtualPathingNode::door, 0);
    typed_call!(
        FAMILY,
        0x006f_4ed0,
        copy_point_to_location(e, location_of(node).cast(), source.wrapping_add(0x10))
    );
    e.set(node, VirtualPathingNode::flags, 1);
    this
}

// Typed from 006f4ed0
/// Copies the three words at `point` to +4 of `this` (a `PathingLocation`'s position)
/// (`thiscall(this, point)`).
pub fn copy_point_to_location(e: &mut Engine, this: Ptr, point: u32) {
    for i in 0..3 {
        let word = e.mem.u32(point + 4 * i);
        e.mem.set_u32(this.addr() + 4 + 4 * i, word);
    }
}

// Typed from 006f4f00
/// A `VirtualPathingNode` constructor: the location set from `source` (`006dd3e0`), the door
/// reference, the position copied from `point` (`006f4ed0`), flags 7. Returns `this`
/// (`thiscall(this, source, point, door) -> this`).
pub fn from_object_point_door(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    point: u32,
    door: u32,
) -> Ptr {
    let node = this.cast::<VirtualPathingNode>();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, location_of(node))
    );
    e.call(LOCATION_SET_FROM, &args![location_of(node).addr(), source]);
    e.set(node, VirtualPathingNode::door, door);
    typed_call!(
        FAMILY,
        0x006f_4ed0,
        copy_point_to_location(e, location_of(node).cast(), point)
    );
    e.set(node, VirtualPathingNode::flags, 7);
    this
}

// Typed from 006f4f90
/// A `VirtualPathingNode` constructor: the location set from `source` (`006dd3e0`), no door, the
/// position copied from `point` (`006f4ed0`), flags 3. Returns `this`
/// (`thiscall(this, point, source) -> this`).
pub fn from_point_object(e: &mut Engine, this: Ptr, point: u32, source: u32) -> Ptr {
    let node = this.cast::<VirtualPathingNode>();
    typed_call!(
        FAMILY,
        0x006d_cbb0,
        super::location::new(e, location_of(node))
    );
    e.call(LOCATION_SET_FROM, &args![location_of(node).addr(), source]);
    e.set(node, VirtualPathingNode::door, 0);
    typed_call!(
        FAMILY,
        0x006f_4ed0,
        copy_point_to_location(e, location_of(node).cast(), point)
    );
    e.set(node, VirtualPathingNode::flags, 3);
    this
}

// Typed from 006f5020
/// Resolves the node's navmesh information once: when flag 1 is clear and `006dd6f0` (with 0)
/// succeeds on the location, sets flag 1 (`thiscall(this)`).
pub fn resolve_navmesh(e: &mut Engine, this: Ptr) {
    let node = this.cast::<VirtualPathingNode>();
    if e.get(node, VirtualPathingNode::flags) & 1 == 0
        && e.call(LOCATION_RESOLVE, &args![location_of(node).addr(), 0u32])
            .bool()
    {
        let flags = e.get(node, VirtualPathingNode::flags);
        e.set(node, VirtualPathingNode::flags, flags | 1);
    }
}

// Typed from 006f5060
/// `VirtualPathingNode::SetLocation` (Xbox PDB; `thiscall(this, location)`, `RET 4`): the location
/// at +4 is assigned (`PathingLocation::operator=`), the flags become 2, and flag 1 is added when
/// the location resolves its navmesh information (`006dd6f0` with 0).
pub fn set_location(e: &mut Engine, this: Ptr, location: u32) {
    let node = this.cast::<VirtualPathingNode>();
    typed_call!(
        FAMILY,
        0x006d_cce0,
        super::location::assign(e, location_of(node), Ptr::<PathingLocation>::new(location))
    );
    e.set(node, VirtualPathingNode::flags, 2);
    if e.call(LOCATION_RESOLVE, &args![location_of(node).addr(), 0u32])
        .bool()
    {
        let flags = e.get(node, VirtualPathingNode::flags);
        e.set(node, VirtualPathingNode::flags, flags | 1);
    }
}

// Typed from 006f50b0
/// Saves a `VirtualPathingNode`: its 4-byte flags, the door reference's form id, then the location
/// through its `SaveGame` slot (`thiscall(this, buffer)`).
pub fn save_game(e: &mut Engine, this: Ptr<VirtualPathingNode>, buffer: Ptr) {
    e.call(SAVE_DATA, &args![buffer, this, 4u32, 0u32]);
    let door = e.get(this, VirtualPathingNode::door);
    e.call(SAVE_FORM_ID, &args![buffer, door, 0u32]);
    e.vcall(location_of(this).addr(), SLOT_SAVE_GAME, &args![buffer]);
}

// Typed from 006f5100
/// Loads a `VirtualPathingNode`: 4 bytes of flags, a form ID resolved and dynamic-cast from
/// `TESForm` to `TESObjectREFR` into the door reference, then the location through its `LoadGame`
/// slot (`thiscall(this, buffer)`).
pub fn load_game(e: &mut Engine, this: Ptr<VirtualPathingNode>, buffer: Ptr) {
    e.call(LOAD_DATA, &args![buffer, this, 4u32]);
    let id = e.call(LOAD_FORM_ID, &args![buffer]).u32();
    let form = e.call(FORM_FOR_ID, &args![id]).u32();
    let door = e
        .call(
            DYNAMIC_CAST,
            &args![form, 0u32, TESFORM_TYPE, TESOBJECTREFR_TYPE, 0u32],
        )
        .u32();
    e.set(this, VirtualPathingNode::door, door);
    e.vcall(location_of(this).addr(), SLOT_LOAD_GAME, &args![buffer]);
}

// Typed from 006f5160
/// `BGSDistantObjectBlock`'s constructor: empty pointers, the terrain node, cleared flags
/// (`bHighPriority` is `!low_priority`), then a new `BGSDistantObjectBlockLoadTask` (0x58 bytes)
/// for the node's grid position `x`, `y` stored in `spLoadTask` and started through its slot
/// +0x20, all inside a memory-context scope. Returns `this`
/// (`thiscall(this, node, task argument, x, y, low priority) -> this`).
#[allow(clippy::too_many_arguments)]
pub fn distant_block_new(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    task_argument: u32,
    x: u32,
    y: u32,
    low_priority: u8,
) -> Ptr {
    let block = this.cast::<DistantObjectBlock>();
    let base = this.addr();
    for field in [
        DistantObjectBlock::mesh,
        DistantObjectBlock::scene_node,
        DistantObjectBlock::old_mesh,
        DistantObjectBlock::node_stinger,
        DistantObjectBlock::node_stinger_old,
    ] {
        e.call(NI_POINTER_CONSTRUCT, &args![base + field.off, 0u32]);
    }
    e.call(
        TASK_POINTER_CONSTRUCT,
        &args![base + DistantObjectBlock::load_task.off, 0u32],
    );
    e.call(
        TASK_POINTER_CONSTRUCT,
        &args![base + DistantObjectBlock::load_task_stinger.off, 0u32],
    );
    e.with_stack(4, |e, scope| {
        e.call(
            SCOPE_BEGIN,
            &args![scope, 0x24u32, 1u32, SOURCE_FILE, 0x34u32],
        );
        e.set(block, DistantObjectBlock::node, node.addr());
        for field in [
            DistantObjectBlock::scene_node,
            DistantObjectBlock::mesh,
            DistantObjectBlock::old_mesh,
            DistantObjectBlock::node_stinger_old,
            DistantObjectBlock::node_stinger,
        ] {
            e.call(NI_POINTER_ASSIGN, &args![base + field.off, 0u32]);
        }
        e.set(block, DistantObjectBlock::done_loading, 0u8);
        e.set(block, DistantObjectBlock::attached, 0u8);
        e.set(block, DistantObjectBlock::prepared, 0u8);
        e.set(
            block,
            DistantObjectBlock::high_priority,
            u8::from(low_priority == 0),
        );
        e.set(block, DistantObjectBlock::detach_flag, 0u8);
        e.set(block, DistantObjectBlock::detach_count, 0);

        let first = e.call(FIRST_WORD, &args![node]).u32();
        let node_value = e.call(FIRST_WORD, &args![first]).u32();
        let allocated = e.call(ALLOCATE, &args![0x58u32]).u32();
        let task = if allocated == 0 {
            0
        } else {
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_6d10,
                crate::distant_terrain::object_block::construct_load_task(
                    e,
                    Ptr::new(allocated),
                    this.cast(),
                    node_value,
                    i32::from(distant_terrain::coordinate_from_word(x)) as u32,
                    i32::from(distant_terrain::coordinate_from_word(y)) as u32,
                    task_argument,
                    0,
                    u8::from(low_priority == 0),
                    0
                )
            )
            .addr()
        };
        e.call(
            TASK_POINTER_ASSIGN,
            &args![base + DistantObjectBlock::load_task.off, task],
        );
        e.set(block, DistantObjectBlock::detach_count, 0);
        let task = e
            .call(FIRST_WORD, &args![base + DistantObjectBlock::load_task.off])
            .u32();
        e.vcall(task, SLOT_TASK_QUEUE, &args![]);
        e.call(SCOPE_END, &args![scope]);
    });
    this
}

/// The block's `pNode`'s owner object (`004ea9c0` on the node's first word) detaches the scene
/// node held by the pointer at `pointer`.
fn detach_from_node(e: &mut Engine, base: u32, pointer: u32) {
    let node = e.mem.u32(base + DistantObjectBlock::node.off);
    let node_value = e.call(FIRST_WORD, &args![node]).u32();
    let owner = e.call(NODE_OWNER, &args![node_value]).u32();
    let child = e.call(FIRST_WORD, &args![pointer]).u32();
    e.vcall(owner, SLOT_DETACH_CHILD, &args![child]);
}

fn decrement_attached_blocks(e: &mut Engine) {
    let count: u32 = e.global(ATTACHED_BLOCKS);
    e.set_global(ATTACHED_BLOCKS, count.wrapping_sub(1));
}

// Typed from 006f5370
/// `BGSDistantObjectBlock`'s destructor body: `006f60c0`; detaches the mesh pair (scene node and
/// mesh) when either is set and the stinger node when set (each detachment decrements the counter
/// at `011d8514`); cancels both load tasks; releases the scene node and the stinger node
/// (`00c45830`); clears every pointer; purges unused textures when `005bb4d0` says so; then
/// destroys the pointers (`thiscall(this)`).
pub fn distant_block_dtor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_60c0,
        crate::distant_terrain::object_block::unlist_loaded_block(e, this.cast())
    );
    let has_scene_node = e
        .call(
            FIRST_WORD,
            &args![base + DistantObjectBlock::scene_node.off],
        )
        .u32()
        != 0;
    if has_scene_node
        || e.call(FIRST_WORD, &args![base + DistantObjectBlock::mesh.off])
            .u32()
            != 0
    {
        decrement_attached_blocks(e);
        detach_from_node(e, base, base + DistantObjectBlock::scene_node.off);
        detach_from_node(e, base, base + DistantObjectBlock::mesh.off);
    }
    if e.call(
        FIRST_WORD,
        &args![base + DistantObjectBlock::node_stinger.off],
    )
    .u32()
        != 0
    {
        decrement_attached_blocks(e);
        detach_from_node(e, base, base + DistantObjectBlock::node_stinger.off);
    }
    for field in [
        DistantObjectBlock::load_task,
        DistantObjectBlock::load_task_stinger,
    ] {
        let at = base + field.off;
        if e.call(FIRST_WORD, &args![at]).u32() != 0 {
            let task = e.call(FIRST_WORD, &args![at]).u32();
            let manager: u32 = e.global(TASK_MANAGER);
            e.call(CANCEL_TASK, &args![manager, task, 0u32]);
        }
    }
    for field in [
        DistantObjectBlock::scene_node,
        DistantObjectBlock::node_stinger,
    ] {
        let node = e.call(FIRST_WORD, &args![base + field.off]).u32();
        e.call(RELEASE_NODE, &args![node]);
    }
    e.call(
        TASK_POINTER_ASSIGN,
        &args![base + DistantObjectBlock::load_task.off, 0u32],
    );
    for field in [
        DistantObjectBlock::mesh,
        DistantObjectBlock::old_mesh,
        DistantObjectBlock::scene_node,
    ] {
        e.call(NI_POINTER_ASSIGN, &args![base + field.off, 0u32]);
    }
    e.call(
        TASK_POINTER_ASSIGN,
        &args![base + DistantObjectBlock::load_task_stinger.off, 0u32],
    );
    for field in [
        DistantObjectBlock::node_stinger_old,
        DistantObjectBlock::node_stinger,
    ] {
        e.call(NI_POINTER_ASSIGN, &args![base + field.off, 0u32]);
    }
    let owner: u32 = e.global(PURGE_SETTING_OWNER);
    if e.call(SHOULD_PURGE, &args![owner]).bool() {
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1cd0,
            crate::render::texture_palette::purge_unused_textures(e)
        );
    }
    e.call(
        TASK_POINTER_DESTROY,
        &args![base + DistantObjectBlock::load_task_stinger.off],
    );
    e.call(
        TASK_POINTER_DESTROY,
        &args![base + DistantObjectBlock::load_task.off],
    );
    for field in [
        DistantObjectBlock::node_stinger_old,
        DistantObjectBlock::node_stinger,
        DistantObjectBlock::old_mesh,
        DistantObjectBlock::scene_node,
        DistantObjectBlock::mesh,
    ] {
        e.call(NI_POINTER_DESTROY, &args![base + field.off]);
    }
}
