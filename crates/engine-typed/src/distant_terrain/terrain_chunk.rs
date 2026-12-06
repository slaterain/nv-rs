use engine_core::ptr::Field;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{
    BGSTerrainChunk, BGSTerrainChunkLoadTask, BGSTerrainManager, BGSTerrainNode, CHUNKS_LOADED,
    CHUNK_COUNT, CHUNK_TASK_VTABLE, MODEL_LOADER, TASK_MANAGER, TES, WATER_LOD_SETTING,
    WATER_LOD_SWITCH,
};
use super::{object_block, runs, with_heap_context, FAMILY};
use crate::{
    ai, ai_queries, animation, archives, cell_refs, crt, dispatch, forms, game_update, magic,
    multibound, pathing, scene, scripts,
};

const MESH_PATH: u32 = 0x0106_e0c8;
const DIFFUSE_PATH: u32 = 0x0106_e100;
const NORMAL_MAP_PATH: u32 = 0x0106_e140;
const SPRINTF: u32 = 0x00ec_623a;
const SPRINTF_S: u32 = 0x0040_6d00;
const SOURCE_FILE: u32 = 0x0106_e068;

// Typed from 006fa990
pub fn take_loaded_chunk(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    let task_slot = this.byte_add(BGSTerrainChunk::load_task.off);
    let task = Ptr::new(held(e, task_slot));
    let mesh = this.byte_add(BGSTerrainChunk::mesh.off);
    typed_call!(FAMILY, 0x006f_aa30, runs::copy_loaded_mesh(e, task, mesh));
    let task = Ptr::new(held(e, task_slot));
    let water = this.byte_add(BGSTerrainChunk::water.off);
    typed_call!(
        FAMILY,
        0x006f_6250,
        object_block::copy_loaded_node(e, task, water)
    );
    let task = Ptr::new(held(e, task_slot));
    let reflected_water = this.byte_add(BGSTerrainChunk::reflected_water.off);
    typed_call!(
        FAMILY,
        0x006f_aa50,
        runs::copy_loaded_reflected_water(e, task, reflected_water)
    );
    let task = Ptr::new(held(e, task_slot));
    let scene = this.byte_add(BGSTerrainChunk::scene_node.off);
    typed_call!(FAMILY, 0x006f_aa70, runs::copy_loaded_scene(e, task, scene));
    typed_call!(
        cell_refs::FAMILY,
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(e, task_slot.addr(), 0)
    );
    e.set(this, BGSTerrainChunk::done_loading, 1);
    let node = e.get(this, BGSTerrainChunk::node);
    let manager = manager_from_node(e, node);
    typed_call!(
        game_update::FAMILY,
        0x0092_9260,
        game_update::cell_frame::terrain_set_flag(e, manager.addr(), 1)
    );
}

fn stream_object(e: &mut Engine, stream: Ptr, index: u32) -> u32 {
    e.call(0x0043_b200, &args![stream, index]).u32()
}

fn water_enabled(e: &mut Engine) -> bool {
    let setting = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, WATER_LOD_SETTING)
    );
    e.mem.u8(setting) != 0
}

fn load_stream_objects(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>, stream: Ptr) {
    let first = stream_object(e, stream, 0);
    let mesh_slot = this.byte_add(BGSTerrainChunkLoadTask::mesh.off);
    let water_slot = this.byte_add(BGSTerrainChunkLoadTask::water.off);
    if e.vcall(first, 0xc, &[]).u32() == 0 {
        let mesh = stream_object(e, stream, 0);
        assign(e, mesh_slot, mesh);
        if e.call(0x0043_b1e0, &args![stream]).u32() > 1 {
            let water = stream_object(e, stream, 1);
            assign(e, water_slot, water);
        }
        return;
    }

    let scene_slot = this.byte_add(BGSTerrainChunkLoadTask::scene_node.off);
    let node = stream_object(e, stream, 0);
    assign(e, scene_slot, node);
    let node = Ptr::new(held(e, scene_slot));
    let mesh = typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, node, 0)
    );
    assign(e, mesh_slot, mesh.addr());

    let node = Ptr::new(held(e, scene_slot));
    let count = typed_call!(
        dispatch::FAMILY,
        0x0045_3470,
        dispatch::scene::esize_of_children(e, node)
    );
    if count > 1 && water_enabled(e) {
        let node = Ptr::new(held(e, scene_slot));
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, node, 1)
        );
        let water = e.vcall(child.addr(), 0x18, &[]).u32();
        assign(e, water_slot, water);
        let water = held(e, water_slot);
        if e.vcall(water, 0x28, &[]).u32() != 0 {
            let water = held(e, water_slot);
            let segmented = e.vcall(water, 0x28, &[]).ptr();
            if typed_call!(FAMILY, 0x006f_bfe0, num_segments(e, segmented)) == 3 {
                assign(e, water_slot, 0);
            }
        }
    }

    let node = Ptr::new(held(e, scene_slot));
    let count = typed_call!(
        dispatch::FAMILY,
        0x0045_3470,
        dispatch::scene::esize_of_children(e, node)
    );
    if count > 2 && water_enabled(e) {
        let node = Ptr::new(held(e, scene_slot));
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, node, 2)
        );
        let water = e.vcall(child.addr(), 0x18, &[]).u32();
        assign(
            e,
            this.byte_add(BGSTerrainChunkLoadTask::reflected_water.off),
            water,
        );
    }
}

// Typed from 006fbd00
/// BGSTerrainChunkLoadTask::Run (Xbox PDB), dispatched by the IO task thread.
pub fn run_chunk_load(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>) {
    e.with_stack(0x5d4, |e, guard| {
        let stream = guard.byte_add(4);
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, guard, 0x23, 1, SOURCE_FILE, 0x298)
        );
        let file = e.call(0x00c3_cff0, &args![this, 0u32, 1u32]).u32();
        e.call(0x0043_cfd0, &args![stream]);
        let name = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this.addr()));
        if e.call(0x00c3_a8a0, &args![stream, name, file]).bool() {
            load_stream_objects(e, this, stream);
        }
        e.call(0x0043_d090, &args![stream]);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, guard)
        );
    });
}

// Typed from 006fc020
pub fn finish_chunk_load(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>) {
    let mesh = this.byte_add(BGSTerrainChunkLoadTask::mesh.off);
    if held(e, mesh) == 0 {
        return;
    }
    if e.get(this, BGSTerrainChunkLoadTask::canceled) != 0 {
        if e.get(this, BGSTerrainChunkLoadTask::canceled) != 0 {
            for field in [
                BGSTerrainChunkLoadTask::mesh,
                BGSTerrainChunkLoadTask::water,
                BGSTerrainChunkLoadTask::reflected_water,
            ] {
                assign(e, this.byte_add(field.off), 0);
            }
        }
        return;
    }
    e.with_stack(0x114, |e, buffer| {
        let format_string = buffer.byte_add(0x10c);
        let name_string = buffer.byte_add(0x110);
        for (index, (field, format)) in [
            (BGSTerrainChunkLoadTask::mesh, 0x0106_e274u32),
            (BGSTerrainChunkLoadTask::water, 0x0106_e244),
            (BGSTerrainChunkLoadTask::reflected_water, 0x0106_e20c),
        ]
        .into_iter()
        .enumerate()
        {
            let slot = this.byte_add(field.off);
            if index != 0 && held(e, slot) == 0 {
                continue;
            }
            let x = e.get(this, BGSTerrainChunkLoadTask::x);
            let y = e.get(this, BGSTerrainChunkLoadTask::y);
            let level = e.get(this, BGSTerrainChunkLoadTask::level);
            let far_x = x.wrapping_add(level).wrapping_sub(1);
            let far_y = y.wrapping_add(level).wrapping_sub(1);
            let string = e.call(0x0043_8170, &args![format_string, format]).u32();
            let text = e.call(0x0043_b1b0, &args![string]).u32();
            e.call(SPRINTF, &args![buffer, text, level, x, y, far_x, far_y]);
            e.call(0x0043_81b0, &args![format_string]);
            let name = e.call(0x0043_8170, &args![name_string, buffer]).u32();
            let object = held(e, slot);
            e.call(0x00a5_b950, &args![object, name]);
            e.call(0x0043_81b0, &args![name_string]);
        }
    });
    let chunk = e.get(this, BGSTerrainChunkLoadTask::chunk);
    typed_call!(FAMILY, 0x006f_a990, take_loaded_chunk(e, chunk));
}

// Typed from 006fc440
pub fn chunk_file_index(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>) -> u32 {
    if typed_call!(
        ai_queries::FAMILY,
        0x0055_b980,
        ai_queries::queries::word_at_2c(e, this.addr())
    ) != 0
    {
        let file = typed_call!(
            ai_queries::FAMILY,
            0x0055_b980,
            ai_queries::queries::word_at_2c(e, this.addr())
        );
        let archive = typed_call!(
            archives::FAMILY,
            0x00af_6910,
            archives::lookup::owner_of(e, Ptr::new(file), 1)
        );
        if archive != 0 {
            return e.call(0x0043_c030, &args![archive]).u32().wrapping_add(4);
        }
    }
    1
}

pub(super) fn held(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot.addr()))
}

pub(super) fn assign(e: &mut Engine, slot: Ptr, object: u32) -> Ptr {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, slot, Ptr::new(object))
    )
}

// Typed from 006fa210
pub fn chunk_new(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunk>,
    node: Ptr<BGSTerrainNode>,
    level: u32,
    x: i16,
    y: i16,
) -> Ptr<BGSTerrainChunk> {
    let task_slot = this.byte_add(BGSTerrainChunk::load_task.off);
    for field in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::reflected_water,
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
    ] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, this.byte_add(field.off), Ptr::NULL)
        );
    }
    e.call(0x0052_8cb0, &args![task_slot, 0u32]);
    let lighting = this.byte_add(BGSTerrainChunk::lighting_property.off);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, lighting, Ptr::NULL)
    );

    with_heap_context(e, 0x23, SOURCE_FILE, 0x30, |e| {
        e.set(this, BGSTerrainChunk::node, node);
        let manager = manager_from_node(e, node);
        let world = Ptr::new(held(e, manager.cast()));
        let allocation = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x60));
        let task = if allocation.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                FAMILY,
                0x006f_b980,
                load_task_new(
                    e,
                    allocation.cast(),
                    this,
                    world,
                    i32::from(x) as u32,
                    i32::from(y) as u32,
                    level
                )
            )
        };
        typed_call!(
            cell_refs::FAMILY,
            0x006f_74f0,
            cell_refs::queue::task_pointer_assign(e, task_slot.addr(), task.addr())
        );
        let task = held(e, task_slot);
        e.vcall(task, 0x20, &[]);
        e.set(this, BGSTerrainChunk::done_loading, 0);
        e.set(this, BGSTerrainChunk::attached, 0);
        e.set(this, BGSTerrainChunk::prepared, 0);
        let reflected_water = assign(e, this.byte_add(BGSTerrainChunk::reflected_water.off), 0);
        let water = typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(
                e,
                this.byte_add(BGSTerrainChunk::water.off),
                reflected_water,
            )
        );
        typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(
                e,
                this.byte_add(BGSTerrainChunk::mesh.off),
                Ptr::new(water)
            )
        );
        assign(e, this.byte_add(BGSTerrainChunk::scene_node.off), 0);
        let reflected_node = assign(
            e,
            this.byte_add(BGSTerrainChunk::reflected_water_node.off),
            0,
        );
        typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(
                e,
                this.byte_add(BGSTerrainChunk::water_node.off),
                reflected_node
            )
        );
        assign(e, lighting, 0);
        e.set(this, BGSTerrainChunk::water_reference, Ptr::NULL);
        e.set(this, BGSTerrainChunk::reflected_water_reference, Ptr::NULL);
    });
    this
}

fn release(e: &mut Engine, slot: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, slot)
    );
}

// Typed from 006fa420
pub fn chunk_drop(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    let mesh_slot = this.byte_add(BGSTerrainChunk::mesh.off);
    let scene_slot = this.byte_add(BGSTerrainChunk::scene_node.off);
    let task_slot = this.byte_add(BGSTerrainChunk::load_task.off);
    if held(e, mesh_slot) != 0 {
        typed_call!(FAMILY, 0x006f_a6a0, runs::remove_loaded_chunk(e, this));
    }
    if held(e, mesh_slot) != 0 {
        let count = e.global::<u32>(CHUNK_COUNT).wrapping_sub(1);
        e.set_global(CHUNK_COUNT, count);
        let slot = if held(e, scene_slot) != 0 {
            scene_slot
        } else {
            mesh_slot
        };
        let node = e.get(this, BGSTerrainChunk::node);
        let manager = manager_from_node(e, node);
        let parent = e.call(0x004e_a9a0, &args![manager]).u32();
        let object = held(e, slot);
        e.vcall(parent, 0xe8, &args![object]);
    } else if held(e, task_slot) != 0 {
        let task = held(e, task_slot);
        let manager = e.global::<u32>(TASK_MANAGER);
        e.call(0x0044_ac40, &args![manager, task, 0u32]);
    }
    typed_call!(FAMILY, 0x006f_b3d0, detach_water(e, this, 0));
    for field in [
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
    ] {
        let object = held(e, this.byte_add(field.off));
        e.call(0x00c4_5830, &args![object]);
    }
    typed_call!(
        cell_refs::FAMILY,
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(e, task_slot.addr(), 0)
    );
    for field in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
        BGSTerrainChunk::lighting_property,
    ] {
        assign(e, this.byte_add(field.off), 0);
    }
    let purge_source = e.global::<u32>(0x011d_ea0c);
    if e.call(0x005b_b4d0, &args![purge_source]).u8() != 0 {
        e.call(0x00a6_1cd0, &args![]);
    }
    release(e, this.byte_add(BGSTerrainChunk::lighting_property.off));
    typed_call!(
        cell_refs::FAMILY,
        0x0044_cbf0,
        cell_refs::queue::task_pointer_release(e, task_slot.addr())
    );
    for field in [
        BGSTerrainChunk::reflected_water_node,
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::scene_node,
        BGSTerrainChunk::reflected_water,
        BGSTerrainChunk::water,
        BGSTerrainChunk::mesh,
    ] {
        release(e, this.byte_add(field.off));
    }
}

fn manager_from_node(e: &mut Engine, node: Ptr<BGSTerrainNode>) -> Ptr<BGSTerrainManager> {
    Ptr::new(held(e, node.cast()))
}

fn chunk_manager(e: &mut Engine, this: Ptr<BGSTerrainChunk>) -> Ptr<BGSTerrainManager> {
    let node = Ptr::new(held(e, this.cast()));
    manager_from_node(e, node)
}

fn manager_water_root(e: &mut Engine, manager: Ptr<BGSTerrainManager>) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, manager.cast())
    )
}

fn water_system(e: &mut Engine) -> u32 {
    let tes = Ptr::new(e.global(TES));
    typed_call!(
        multibound::FAMILY,
        0x0070_ec90,
        multibound::getters::word_at_64(e, tes)
    )
}

struct WaterPart {
    shape: Field<BGSTerrainChunk, Ptr>,
    node: Field<BGSTerrainChunk, Ptr>,
    reference: Field<BGSTerrainChunk, Ptr>,
}

const WATER: WaterPart = WaterPart {
    shape: BGSTerrainChunk::water,
    node: BGSTerrainChunk::water_node,
    reference: BGSTerrainChunk::water_reference,
};
const REFLECTED_WATER: WaterPart = WaterPart {
    shape: BGSTerrainChunk::reflected_water,
    node: BGSTerrainChunk::reflected_water_node,
    reference: BGSTerrainChunk::reflected_water_reference,
};

// Typed from 006fb170
pub fn attach_water(e: &mut Engine, this: Ptr<BGSTerrainChunk>, force: u8) {
    if e.global::<u8>(WATER_LOD_SWITCH) == 0 && force == 0 {
        return;
    }
    for (part, reflected) in [(REFLECTED_WATER, 1u32), (WATER, 0)] {
        let shape_slot = this.byte_add(part.shape.off);
        let node_slot = this.byte_add(part.node.off);
        if held(e, shape_slot) == 0 {
            continue;
        }
        let node = held(e, node_slot);
        let manager = chunk_manager(e, this);
        let water_root = manager_water_root(e, manager);
        let manager = chunk_manager(e, this);
        let world = held(e, manager.cast());
        let shape = held(e, shape_slot);
        let system = water_system(e);
        let reference = e
            .call(
                0x004e_4c80,
                &args![system, shape, world, water_root, node, reflected],
            )
            .ptr();
        e.set(this, part.reference, reference);
        assign(e, node_slot, 0);

        let reference = e.get(this, part.reference);
        if !reference.is_null() {
            let root = e.vcall(reference.addr(), 0x1d0, &[]).u32();
            let object = e.vcall(root, 0xc, &[]).ptr();
            let child = typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, object, 0)
            );
            let water = e.vcall(child.addr(), 0x14, &[]).u32();
            assign(e, node_slot, water);
        }

        let shape = held(e, shape_slot);
        if e.vcall(shape, 0x28, &[]).u32() != 0 {
            let shape = held(e, shape_slot);
            let segmented = e.vcall(shape, 0x28, &[]).u32();
            e.call(0x00a8_72d0, &args![segmented]);
        }
    }
}

// Typed from 006fb3d0
pub fn detach_water(e: &mut Engine, this: Ptr<BGSTerrainChunk>, force: u8) {
    if e.global::<u8>(WATER_LOD_SWITCH) == 0 && force == 0 {
        return;
    }
    for part in [WATER, REFLECTED_WATER] {
        if held(e, this.byte_add(part.shape.off)) == 0 || e.get(this, part.reference).is_null() {
            continue;
        }
        if water_system(e) != 0 {
            let manager = manager_from_node(e, e.get(this, BGSTerrainChunk::node));
            let water_root = manager_water_root(e, manager);
            let manager = manager_from_node(e, e.get(this, BGSTerrainChunk::node));
            let world = held(e, manager.cast());
            let reference = e.get(this, part.reference);
            let system = water_system(e);
            e.call(0x004e_5140, &args![system, reference, world, water_root]);
        }
        let node_slot = this.byte_add(part.node.off);
        if held(e, node_slot) != 0 {
            let manager = chunk_manager(e, this);
            let water_root = manager_water_root(e, manager);
            let node = held(e, node_slot);
            e.vcall(water_root.addr(), 0xe8, &args![node]);
        }
        let reference = e.get(this, part.reference);
        if !reference.is_null() {
            e.vcall(reference.addr(), 0x10, &args![1u32]);
        }
        e.set(this, part.reference, Ptr::NULL);
    }
}

fn lighting_property(e: &mut Engine, mesh_slot: Ptr) -> u32 {
    let kind = e.call(0x0043_8220, &args![]).i32();
    let mesh = held(e, mesh_slot);
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, mesh, kind)
    )
}

// Typed from 006fabc0
pub fn texture(e: &mut Engine, this: Ptr<BGSTerrainChunk>, index: u32) -> u32 {
    let mesh_slot = this.byte_add(BGSTerrainChunk::mesh.off);
    if held(e, mesh_slot) == 0 {
        return 0;
    }
    let property = lighting_property(e, mesh_slot);
    if property != 0
        && typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(property))
        ) as i32
            >= 8
        && typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, Ptr::new(property))
        ) as i32
            <= 12
    {
        let getter = if index == 0 { 0x0054_0540 } else { 0x0054_0570 };
        return e.call(getter, &args![property, 0u32]).u32();
    }
    let node = e.get(this, BGSTerrainChunk::node);
    let x = typed_call!(
        forms::FAMILY,
        0x0047_d3f0,
        forms::actor_base_data::bartergold(e, node.addr())
    );
    let node = e.get(this, BGSTerrainChunk::node);
    let y = typed_call!(
        forms::FAMILY,
        0x004a_8ae0,
        forms::actor_base_data::fatigue(e, node.addr())
    );
    let node = e.get(this, BGSTerrainChunk::node);
    let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node.addr()));
    e.call(
        0x005b_5e40,
        &args![0x0106_e180u32, level, y as i16, x as i16],
    );
    0
}

// Typed from 006fb7e0
pub fn prepare(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    let mesh_slot = this.byte_add(BGSTerrainChunk::mesh.off);
    if e.get(this, BGSTerrainChunk::prepared) != 0 || held(e, mesh_slot) == 0 {
        return;
    }
    let property = lighting_property(e, mesh_slot);
    e.call(0x0044_1130, &args![property, 0x21u32, 1u32]);
    typed_call!(
        FAMILY,
        0x006f_b940,
        set_blend_weights(e, Ptr::new(property), 0.0, 0.0, 1.0)
    );
    let mesh = held(e, mesh_slot);
    e.call(0x00b5_7e30, &args![mesh, 0u32, 0u32]);
    assign(
        e,
        this.byte_add(BGSTerrainChunk::lighting_property.off),
        property,
    );
    for (setter, value) in [(0x0044_10d0, 0u32), (0x00a6_7050, 0x4000), (0x0044_10f0, 1)] {
        let mesh = held(e, mesh_slot);
        let data = e.call(0x0054_95f0, &args![mesh]).u32();
        e.call(setter, &args![data, value]);
    }
    let mesh = held(e, mesh_slot);
    let renderer_object = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, Ptr::new(mesh))
    );
    let precache = e.call(0x0043_c4b0, &args![]).u32();
    let mesh = held(e, mesh_slot);
    let made = e
        .vcall(renderer_object, 0x118, &args![mesh, property])
        .u32();
    let mesh = held(e, mesh_slot);
    e.vcall(precache, 0xec, &args![mesh, 0u32, 0u32, made]);
    let renderer = e.call(0x0043_c4b0, &args![]).u32();
    e.call(0x00e7_4120, &args![renderer]);
    e.set(this, BGSTerrainChunk::prepared, 1);
}

fn new_object(e: &mut Engine, size: u32, constructor: u32) -> u32 {
    let allocation = e.call(0x00aa_13e0, &args![size]).u32();
    if allocation == 0 {
        0
    } else {
        e.call(constructor, &args![allocation]).u32()
    }
}

fn parent_of_chunk(e: &mut Engine, this: Ptr<BGSTerrainChunk>) -> u32 {
    let manager = chunk_manager(e, this);
    e.call(0x004e_a9a0, &args![manager]).u32()
}

fn copy_bound_vector(e: &mut Engine, to: Ptr, from: u32) {
    for offset in [0, 4, 8] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.addr().wrapping_add(offset), word);
    }
}

fn make_water_bounds(e: &mut Engine, this: Ptr<BGSTerrainChunk>, center: Ptr, extent: Ptr) {
    let scene = held(e, this.byte_add(BGSTerrainChunk::scene_node.off));
    let bound = typed_call!(
        multibound::FAMILY,
        0x0066_29f0,
        multibound::getters::multibound_of(e, Ptr::new(scene))
    );
    let shape = typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(bound))
    );
    let source = typed_call!(
        animation::FAMILY,
        0x0048_d150,
        animation::transform::rotate_of(e, shape)
    );
    copy_bound_vector(e, center, source.addr());
    let source = typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, shape)
    );
    copy_bound_vector(e, extent, source);
    for part in [WATER, REFLECTED_WATER] {
        let shape = new_object(e, 0x24, 0x00c3_7ec0);
        let node = e.get(this, BGSTerrainChunk::node);
        let manager = manager_from_node(e, node);
        let world = held(e, manager.cast());
        let height = e.call(0x0045_36e0, &args![world]).f64();
        e.mem.set_u32(center.addr() + 8, x87_store32(height));
        e.mem.set_u32(extent.addr() + 8, 0);
        e.vcall(shape, 0xb8, &args![center]);
        e.call(0x0043_9680, &args![shape, extent]);
        let node = new_object(e, 0xb4, 0x00c4_6970);
        let slot = this.byte_add(part.node.off);
        assign(e, slot, node);
        let bound = new_object(e, 0x10, 0x00c3_5e00);
        e.call(0x004a_ddc0, &args![bound, shape]);
        let node = held(e, slot);
        e.call(0x0043_9920, &args![node, bound]);
    }
}

fn zero_update(e: &mut Engine, update: Ptr) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, update.addr(), 0.0, 0, 0)
    );
}

// Typed from 006facb0
pub fn attach(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    if e.get(this, BGSTerrainChunk::done_loading) == 0
        || e.get(this, BGSTerrainChunk::attached) != 0
    {
        return;
    }
    let count = e.global::<u32>(CHUNK_COUNT).wrapping_add(1);
    e.set_global(CHUNK_COUNT, count);
    let scene_slot = this.byte_add(BGSTerrainChunk::scene_node.off);
    let mesh_slot = this.byte_add(BGSTerrainChunk::mesh.off);
    e.with_stack(0x40, |e, frame| {
        if held(e, scene_slot) != 0 {
            let parent = parent_of_chunk(e, this);
            let scene = held(e, scene_slot);
            e.vcall(parent, 0xdc, &args![scene, 1u32]);
            make_water_bounds(e, this, frame, frame.byte_add(0x10));
        } else {
            let parent = parent_of_chunk(e, this);
            let mesh = held(e, mesh_slot);
            e.vcall(parent, 0xdc, &args![mesh, 1u32]);
        }
        let mesh = held(e, mesh_slot);
        typed_call!(
            scene::FAMILY,
            0x00a5_a040,
            scene::properties::update_properties(e, Ptr::new(mesh))
        );
        let update = frame.byte_add(0x20);
        zero_update(e, update);
        let mesh = held(e, mesh_slot);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(mesh), update.addr())
        );
        typed_call!(FAMILY, 0x006f_b170, attach_water(e, this, 0));
        let update = frame.byte_add(0x30);
        zero_update(e, update);
        let parent = parent_of_chunk(e, this);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(parent), update.addr())
        );
    });
    typed_call!(FAMILY, 0x006f_b7e0, prepare(e, this));
    typed_call!(FAMILY, 0x006f_a670, add_loaded_chunk(e, this));
    e.set(this, BGSTerrainChunk::attached, 1);
    let node = e.get(this, BGSTerrainChunk::node);
    if typed_call!(FAMILY, 0x006f_b150, node_is_persistent(e, node)) != 0 {
        let node = e.get(this, BGSTerrainChunk::node);
        if typed_call!(FAMILY, 0x006f_a840, runs::node_is_split(e, node)) != 0 {
            typed_call!(FAMILY, 0x006f_b6e0, hide_geometry(e, this));
        }
    }
}

// Typed from 006f7140
/// CheckFinished for the chunk and object-block load tasks, whose queue flag is at +0x30.
pub fn check_finished(e: &mut Engine, this: Ptr) {
    if !e.call(0x0043_caa0, &args![this]).bool() || e.mem.u8(this.addr().wrapping_add(0x30)) == 0 {
        return;
    }
    if typed_call!(
        pathing::FAMILY,
        0x0069_b080,
        pathing::vertex_map::map_is_empty(e, this)
    ) {
        e.vcall(e.global(TASK_MANAGER), 0x48, &args![this]);
    } else {
        e.call(0x00c3_c930, &args![this]);
    }
}

// Typed from 006fa670
pub fn add_loaded_chunk(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), this.addr());
        e.call(0x0090_5820, &args![CHUNKS_LOADED, item]);
    });
}

fn world_names(e: &mut Engine, world: Ptr) -> (u32, u32) {
    let first = e.vcall(world.addr(), 0x130, &[]).u32();
    let second = e.vcall(world.addr(), 0x130, &[]).u32();
    (first, second)
}

// Typed from 006faad0
pub fn mesh_path(e: &mut Engine, buffer: Ptr, world: Ptr, level: u32, x: u16, y: u16) {
    let (first, second) = world_names(e, world);
    e.call(
        SPRINTF_S,
        &args![buffer, 0x104u32, MESH_PATH, second, first, level, x as i16, y as i16],
    );
}

fn texture_path(e: &mut Engine, buffer: Ptr, world: Ptr, level: u32, x: u16, y: u16, format: u32) {
    let (first, second) = world_names(e, world);
    e.call(
        SPRINTF,
        &args![buffer, format, second, first, level, x as i16, y as i16],
    );
}

// Typed from 006fab20
pub fn diffuse_path(e: &mut Engine, buffer: Ptr, world: Ptr, level: u32, x: u16, y: u16) {
    texture_path(e, buffer, world, level, x, y, DIFFUSE_PATH);
}

// Typed from 006fab70
pub fn normal_map_path(e: &mut Engine, buffer: Ptr, world: Ptr, level: u32, x: u16, y: u16) {
    texture_path(e, buffer, world, level, x, y, NORMAL_MAP_PATH);
}

// Typed from 006fb980
pub fn load_task_new(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunkLoadTask>,
    chunk: Ptr<BGSTerrainChunk>,
    world: Ptr,
    x: u32,
    y: u32,
    level: u32,
) -> Ptr<BGSTerrainChunkLoadTask> {
    e.call(0x00c3_ce60, &args![this, 3u32]);
    e.set(this, BGSTerrainChunkLoadTask::vtable, CHUNK_TASK_VTABLE);
    e.set(this, BGSTerrainChunkLoadTask::finished_queuing, 0);
    e.set(this, BGSTerrainChunkLoadTask::x, x);
    e.set(this, BGSTerrainChunkLoadTask::y, y);
    e.set(this, BGSTerrainChunkLoadTask::level, level);
    e.set(this, BGSTerrainChunkLoadTask::chunk, chunk);
    e.set(this, BGSTerrainChunkLoadTask::world, world);
    for field in [
        BGSTerrainChunkLoadTask::mesh,
        BGSTerrainChunkLoadTask::water,
        BGSTerrainChunkLoadTask::reflected_water,
        BGSTerrainChunkLoadTask::scene_node,
    ] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, this.byte_add(field.off), Ptr::NULL)
        );
    }
    e.set(this, BGSTerrainChunkLoadTask::canceled, 0);
    e.with_stack(0x104, |e, buffer| {
        let world = e.get(this, BGSTerrainChunkLoadTask::world);
        typed_call!(
            FAMILY,
            0x006f_aad0,
            mesh_path(e, buffer, world, level, crt::low_half(x), crt::low_half(y))
        );
        e.call(0x00c3_cee0, &args![this, buffer.byte_add(5)]);
    });
    e.call(0x00c3_cf60, &args![this, 0u32]);
    this
}

// Typed from 006fbae0
pub fn load_task_delete(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunkLoadTask>,
    flags: u32,
) -> Ptr<BGSTerrainChunkLoadTask> {
    typed_call!(FAMILY, 0x006f_bb10, load_task_drop(e, this));
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 006fbb10
pub fn load_task_drop(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>) {
    e.set(this, BGSTerrainChunkLoadTask::vtable, CHUNK_TASK_VTABLE);
    for field in [
        BGSTerrainChunkLoadTask::mesh,
        BGSTerrainChunkLoadTask::water,
        BGSTerrainChunkLoadTask::reflected_water,
    ] {
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, this.byte_add(field.off), Ptr::NULL)
        );
    }
    for field in [
        BGSTerrainChunkLoadTask::scene_node,
        BGSTerrainChunkLoadTask::reflected_water,
        BGSTerrainChunkLoadTask::water,
        BGSTerrainChunkLoadTask::mesh,
    ] {
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, this.byte_add(field.off))
        );
    }
    e.call(0x00c3_cea0, &args![this]);
}

fn queue_texture(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>, buffer: Ptr) {
    let priority = e.call(0x0043_cc60, &args![this]).u32();
    let loader = e.global::<u32>(MODEL_LOADER);
    e.call(0x0044_36c0, &args![loader, buffer, priority, this]);
}

// Typed from 006fbbd0
pub fn queue_chunk_load(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>) {
    e.with_stack(0x108 + 0x10c, |e, diffuse| {
        let world = e.get(this, BGSTerrainChunkLoadTask::world);
        let level = e.get(this, BGSTerrainChunkLoadTask::level);
        let x = e
            .mem
            .u16(this.byte_add(BGSTerrainChunkLoadTask::x.off).addr());
        let y = e
            .mem
            .u16(this.byte_add(BGSTerrainChunkLoadTask::y.off).addr());
        typed_call!(
            FAMILY,
            0x006f_ab20,
            diffuse_path(e, diffuse, world, level, x, y)
        );
        queue_texture(e, this, diffuse);

        let normal_map = diffuse.byte_add(0x108);
        let world = e.get(this, BGSTerrainChunkLoadTask::world);
        let level = e.get(this, BGSTerrainChunkLoadTask::level);
        let x = e
            .mem
            .u16(this.byte_add(BGSTerrainChunkLoadTask::x.off).addr());
        let y = e
            .mem
            .u16(this.byte_add(BGSTerrainChunkLoadTask::y.off).addr());
        typed_call!(
            FAMILY,
            0x006f_ab70,
            normal_map_path(e, normal_map, world, level, x, y)
        );
        queue_texture(e, this, normal_map);
    });
    e.set(this, BGSTerrainChunkLoadTask::finished_queuing, 1);
    e.vcall(this.addr(), 0x28, &[]);
}

// Typed from 006fbcd0
pub fn cancel_chunk_load(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunkLoadTask>,
    first: u32,
    second: u32,
) {
    e.set(this, BGSTerrainChunkLoadTask::canceled, 1);
    e.call(0x00c3_cb70, &args![this, first, second]);
}

// Typed from 006fc400
pub fn describe_chunk_load(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunkLoadTask>,
    buffer: Ptr,
    size: u32,
) -> bool {
    let x = e.get(this, BGSTerrainChunkLoadTask::x);
    let y = e.get(this, BGSTerrainChunkLoadTask::y);
    let level = e.get(this, BGSTerrainChunkLoadTask::level);
    e.call(SPRINTF_S, &args![buffer, size, 0x0106_e2a4u32, x, y, level]);
    true
}

// Typed from 006fb150
pub fn node_is_persistent(e: &mut Engine, node: Ptr<BGSTerrainNode>) -> u8 {
    e.get(node, BGSTerrainNode::persistent)
}

fn visit_nonempty_list(e: &mut Engine, visit: impl Fn(&mut Engine, Ptr<BGSTerrainChunk>)) {
    let mut list = CHUNKS_LOADED;
    while list != 0 {
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            return;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let chunk = Ptr::new(e.mem.u32(item));
        visit(e, chunk);
        list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
    }
}

// Typed from 006fb5d0
pub fn show_persistent_chunks(e: &mut Engine) {
    visit_nonempty_list(e, |e, chunk| {
        let node = Ptr::new(held(e, chunk.cast()));
        if typed_call!(FAMILY, 0x006f_b150, node_is_persistent(e, node)) != 0 {
            typed_call!(FAMILY, 0x006f_b760, show_geometry(e, chunk));
        } else {
            typed_call!(FAMILY, 0x006f_b6e0, hide_geometry(e, chunk));
        }
    });
}

// Typed from 006fb640
pub fn restore_geometry_visibility(e: &mut Engine) {
    visit_nonempty_list(e, |e, chunk| {
        let node = Ptr::new(held(e, chunk.cast()));
        let persistent = typed_call!(FAMILY, 0x006f_b150, node_is_persistent(e, node)) != 0;
        let split = persistent && {
            let node = Ptr::new(held(e, chunk.cast()));
            typed_call!(FAMILY, 0x006f_a840, runs::node_is_split(e, node)) != 0
        };
        if split && {
            let node = e.get(chunk, BGSTerrainChunk::node);
            e.call(0x006f_e920, &args![node, 0u32]).bool()
        } {
            typed_call!(FAMILY, 0x006f_b6e0, hide_geometry(e, chunk));
        } else {
            typed_call!(FAMILY, 0x006f_b760, show_geometry(e, chunk));
        }
    });
}

fn set_geometry_culled(e: &mut Engine, this: Ptr<BGSTerrainChunk>, culled: u8) {
    for field in [
        BGSTerrainChunk::mesh,
        BGSTerrainChunk::water,
        BGSTerrainChunk::reflected_water,
    ] {
        let slot = this.addr().wrapping_add(field.off);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
            let geometry = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(geometry), culled)
            );
        }
    }
}

// Typed from 006fb6e0
pub fn hide_geometry(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    set_geometry_culled(e, this, 1);
}

// Typed from 006fb760
pub fn show_geometry(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    set_geometry_culled(e, this, 0);
}

// Typed from 006fb940
/// Stores the lighting property's three blend weights.
pub fn set_blend_weights(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    e.mem
        .set_u32(this.addr().wrapping_add(0xf0), x87_quiet_bits(x.to_bits()));
    e.mem
        .set_u32(this.addr().wrapping_add(0xf4), x87_quiet_bits(y.to_bits()));
    e.mem
        .set_u32(this.addr().wrapping_add(0xf8), x87_quiet_bits(z.to_bits()));
}

// Typed from 006fbfe0
/// BSSegmentedTriShape::GetNumSegments (Xbox PDB).
pub fn num_segments(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(0xcd)) != 0 {
        1
    } else {
        e.mem.u32(this.addr().wrapping_add(0xc8))
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_7140, check_finished(Ptr)),
        entry!(
            0x006f_a210,
            chunk_new(
                Ptr<BGSTerrainChunk>,
                Ptr<BGSTerrainNode>,
                u32,
                i16,
                i16,
            ) -> Ptr<BGSTerrainChunk>
        ),
        entry!(0x006f_a420, chunk_drop(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_a670, add_loaded_chunk(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_a990, take_loaded_chunk(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_aad0, mesh_path(Ptr, Ptr, u32, u16, u16)),
        entry!(0x006f_ab20, diffuse_path(Ptr, Ptr, u32, u16, u16)),
        entry!(0x006f_ab70, normal_map_path(Ptr, Ptr, u32, u16, u16)),
        entry!(0x006f_abc0, texture(Ptr<BGSTerrainChunk>, u32) -> u32),
        entry!(0x006f_acb0, attach(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_b170, attach_water(Ptr<BGSTerrainChunk>, u8)),
        entry!(0x006f_b3d0, detach_water(Ptr<BGSTerrainChunk>, u8)),
        entry!(0x006f_b5d0, show_persistent_chunks()),
        entry!(0x006f_b640, restore_geometry_visibility()),
        entry!(0x006f_b7e0, prepare(Ptr<BGSTerrainChunk>)),
        entry!(
            0x006f_b980,
            load_task_new(
                Ptr<BGSTerrainChunkLoadTask>,
                Ptr<BGSTerrainChunk>,
                Ptr,
                u32,
                u32,
                u32,
            ) -> Ptr<BGSTerrainChunkLoadTask>
        ),
        entry!(
            0x006f_bae0,
            load_task_delete(Ptr<BGSTerrainChunkLoadTask>, u32) -> Ptr<BGSTerrainChunkLoadTask>
        ),
        entry!(0x006f_bb10, load_task_drop(Ptr<BGSTerrainChunkLoadTask>)),
        entry!(0x006f_bbd0, queue_chunk_load(Ptr<BGSTerrainChunkLoadTask>)),
        entry!(
            0x006f_bcd0,
            cancel_chunk_load(Ptr<BGSTerrainChunkLoadTask>, u32, u32)
        ),
        entry!(0x006f_bd00, run_chunk_load(Ptr<BGSTerrainChunkLoadTask>)),
        entry!(0x006f_c020, finish_chunk_load(Ptr<BGSTerrainChunkLoadTask>)),
        entry!(
            0x006f_c400,
            describe_chunk_load(Ptr<BGSTerrainChunkLoadTask>, Ptr, u32) -> bool
        ),
        entry!(
            0x006f_c440,
            chunk_file_index(Ptr<BGSTerrainChunkLoadTask>) -> u32
        ),
        entry!(0x006f_b150, node_is_persistent(Ptr<BGSTerrainNode>) -> u8),
        entry!(0x006f_b6e0, hide_geometry(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_b760, show_geometry(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_b940, set_blend_weights(Ptr, f32, f32, f32)),
        entry!(0x006f_bfe0, num_segments(Ptr) -> u32),
    ]
}
