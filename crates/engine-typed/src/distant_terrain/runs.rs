use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Layout, Ptr};

use super::call_loaded_list;
use super::calls::{
    ATTACH_OBJECTS_AT_BLOCK_LEVEL, BYTE_AT_29, CULLING_PROCESS_SET_CAMERA, LIST_REMOVE_ITEM,
};
use super::layout::*;
use super::FAMILY;
use super::{terrain_chunk, terrain_manager, tree_block};
use crate::{ai, culling, dispatch, draw, forms, game_update, multibound, scene};

use crate::culling::layout::NiCullingProcess;

const HELD_SCENE_OFFSET: u32 = BGSTerrainChunk::scene_node.off;
const CULLING_PROCESS_STORAGE_SIZE: u32 = NiCullingProcess::SIZE + WORD_SIZE;
const LIGHTING_MORPH_FACTOR: u32 = 0x80;

const TERRAIN_FLAG: u32 = 0x011f_5b3c;

// Typed from 006fa6a0
pub fn remove_loaded_chunk(e: &mut Engine, this: Ptr<BGSTerrainChunk>) {
    call_loaded_list(e, LIST_REMOVE_ITEM, CHUNKS_LOADED, this.addr());
}

// Typed from 006fa820
/// A smart pointer at +0x10, shared by terrain chunks and collision objects.
pub fn held_at_10(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, this.addr().wrapping_add(HELD_SCENE_OFFSET))
    )
}

// Typed from 006fa840
pub fn node_is_split(e: &mut Engine, this: Ptr<BGSTerrainNode>) -> u8 {
    e.get(this, BGSTerrainNode::split)
}

fn visit_loaded_chunks(e: &mut Engine, mut visit: impl FnMut(&mut Engine, Ptr<BGSTerrainChunk>)) {
    let mut list = Ptr::<SimpleList>::new(CHUNKS_LOADED);
    while list != Ptr::NULL {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list.addr()));
        let chunk = Ptr::new(e.mem.u32(item));
        if chunk != Ptr::NULL {
            visit(e, chunk);
        }
        list = Ptr::new(typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, list.addr())
        ));
    }
}

// Typed from 006fa920
pub fn set_water_lod(e: &mut Engine, mode: u8) {
    if e.global::<u8>(WATER_LOD_SWITCH) == mode {
        return;
    }
    visit_loaded_chunks(e, |e, chunk| {
        if mode == 0 {
            typed_call!(
                FAMILY,
                0x006f_b3d0,
                terrain_chunk::detach_water(e, chunk, 1)
            );
        } else {
            typed_call!(
                FAMILY,
                0x006f_b170,
                terrain_chunk::attach_water(e, chunk, 1)
            );
        }
    });
    e.set_global(WATER_LOD_SWITCH, mode);
}

// Typed from 006fd010
pub fn show_tree(e: &mut Engine, this: Ptr<BGSTerrainManager>, object: Ptr) {
    let id = typed_call!(
        forms::FAMILY,
        0x0048_5b60,
        forms::tesform::packed_id(e, object.addr())
    );
    let key = e.vcall(object.addr(), SLOT_POSITION, &[]).u32();
    let block = typed_call!(
        FAMILY,
        0x006f_cef0,
        terrain_manager::tree_block(e, this, key)
    );
    if !block.is_null() {
        typed_call!(FAMILY, 0x006f_92a0, tree_block::show_instance(e, block, id));
    }
}

// Typed from 006fd060
pub fn visit_root_payloads(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let root = e.get(this, BGSTerrainManager::root);
    e.call(ATTACH_OBJECTS_AT_BLOCK_LEVEL, &args![root]);
}

// Typed from 006fd150
pub fn current_world_has_lod(e: &mut Engine) -> bool {
    let tes = Ptr::new(e.global(TES));
    let world = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, tes)
    );
    if world == 0
        || typed_call!(
            game_update::FAMILY,
            0x0058_6170,
            game_update::cell_frame::world_terrain_manager(e, world)
        ) == 0
    {
        return false;
    }
    let manager = typed_call!(
        game_update::FAMILY,
        0x0058_6170,
        game_update::cell_frame::world_terrain_manager(e, world)
    );
    e.call(BYTE_AT_29, &args![manager]).bool()
}

// Typed from 006fd1a0
pub fn select_persistent_chunks(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x006f_b5d0,
        terrain_chunk::show_persistent_chunks(e)
    );
}

// Typed from 006fd1b0
pub fn restore_chunk_visibility(e: &mut Engine) {
    typed_call!(
        FAMILY,
        0x006f_b640,
        terrain_chunk::restore_geometry_visibility(e)
    );
}

// Typed from 006fd1c0
pub fn enable_terrain_flag(e: &mut Engine) {
    typed_call!(FAMILY, 0x006f_d1d0, set_terrain_flag(e, 1));
}

// Typed from 006fd1d0
pub fn set_terrain_flag(e: &mut Engine, flag: u8) {
    e.set_global(TERRAIN_FLAG, flag);
}

// Typed from 006fd1e0
pub fn disable_terrain_flag(e: &mut Engine) {
    typed_call!(FAMILY, 0x006f_d1d0, set_terrain_flag(e, 0));
}

// Typed from 006fd1f0
pub fn update_water_lod(e: &mut Engine, mode: u8) {
    typed_call!(FAMILY, 0x006f_a920, set_water_lod(e, mode));
}

fn visit_chunk_nodes(
    e: &mut Engine,
    chunk: Ptr<BGSTerrainChunk>,
    mut visit: impl FnMut(&mut Engine, u32),
) {
    let scene = typed_call!(FAMILY, 0x006f_a820, held_at_10(e, chunk.cast()));
    if scene != 0 {
        visit(e, scene);
    }
    for field in [
        BGSTerrainChunk::water_node,
        BGSTerrainChunk::reflected_water_node,
    ] {
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, chunk.addr().wrapping_add(field.off))
        );
        if node != 0 {
            visit(e, node);
        }
    }
}

// Typed from 006fa6d0
pub fn cull_loaded_chunks(e: &mut Engine, camera: u32, process: u32) {
    let position = typed_call!(
        draw::FAMILY,
        0x0045_bb80,
        draw::packet::world_translate(e, camera)
    );
    let [x, y, z] = [0, 4, 8].map(|offset| e.mem.u32(position.wrapping_add(offset)));
    visit_loaded_chunks(e, |e, chunk| {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, chunk.addr()));
        if typed_call!(FAMILY, 0x006f_a840, node_is_split(e, Ptr::new(node))) == 0 {
            visit_chunk_nodes(e, chunk, |e, child| {
                let shadow = typed_call!(
                    multibound::FAMILY,
                    0x0045_0b80,
                    multibound::getters::shadow_scene_node(e, 0)
                );
                typed_call!(
                    multibound::FAMILY,
                    0x00b5_bbe0,
                    multibound::occlusion::add_object(e, Ptr::new(shadow), child, x, y, z, process)
                );
            });
        }
    });
}

// Typed from 006fa860
pub fn reset_loaded_chunk_culling(e: &mut Engine) {
    visit_loaded_chunks(e, |e, chunk| {
        visit_chunk_nodes(e, chunk, |e, child| {
            let bound = typed_call!(
                multibound::FAMILY,
                0x0066_29f0,
                multibound::getters::multibound_of(e, Ptr::new(child))
            );
            let shape = typed_call!(
                dispatch::FAMILY,
                0x0043_b230,
                dispatch::scene::first_controller(e, Ptr::new(bound))
            );
            typed_call!(
                multibound::FAMILY,
                0x0052_8820,
                multibound::getters::clear_cull_result(e, shape)
            );
        });
    });
}

// Typed from 006fd080
pub fn begin_culling_pass(e: &mut Engine, this: Ptr<BGSTerrainManager>, camera: u32) {
    // The following word is read as the mode. In the exe it is the SEH link, neither 1 nor 3.
    e.with_stack(CULLING_PROCESS_STORAGE_SIZE, |e, process| {
        typed_call!(
            culling::FAMILY,
            0x00a6_9400,
            culling::process::process_new(e, process.cast(), 0)
        );
        e.call(CULLING_PROCESS_SET_CAMERA, &args![process, camera]);
        let frustum = typed_call!(
            draw::FAMILY,
            0x0045_bbe0,
            draw::packet::camera_port(e, camera)
        );
        typed_call!(
            culling::FAMILY,
            0x00a6_94a0,
            culling::process::set_frustum(e, process.cast(), Ptr::new(frustum))
        );
        if e.get(this, BGSTerrainManager::root) != Ptr::NULL {
            typed_call!(
                FAMILY,
                0x006f_a6d0,
                cull_loaded_chunks(e, camera, process.addr())
            );
            typed_call!(
                FAMILY,
                0x006f_5840,
                super::object_block::reset_object_block_cull_results(e)
            );
        }
        typed_call!(
            scene::FAMILY,
            0x00a6_93e0,
            scene::frame::culling_process_base(e, process)
        );
    });
}

// Typed from 006fd130
pub fn end_culling_pass(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    if e.get(this, BGSTerrainManager::root) != Ptr::NULL {
        typed_call!(FAMILY, 0x006f_a860, reset_loaded_chunk_culling(e));
        typed_call!(
            FAMILY,
            0x006f_5840,
            super::object_block::reset_object_block_cull_results(e)
        );
    }
}

// Typed from 006fa160
pub fn drop_tree_type_array(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, TREE_TYPE_ARRAY_VTABLE);
    typed_call!(
        FAMILY,
        0x006f_9c70,
        tree_block::clear_tree_types(e, this, 1)
    );
}

// Typed from 006faa30
pub fn copy_loaded_mesh(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>, out: Ptr) -> Ptr {
    let source = this.byte_add(BGSDistantObjectBlockLoadTask::mesh.off);
    Ptr::new(typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    ))
}

// Typed from 006faa50
pub fn copy_loaded_reflected_water(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunkLoadTask>,
    out: Ptr,
) -> Ptr {
    let source = this.byte_add(BGSTerrainChunkLoadTask::reflected_water.off);
    Ptr::new(typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    ))
}

// Typed from 006faa70
pub fn copy_loaded_scene(e: &mut Engine, this: Ptr<BGSTerrainChunkLoadTask>, out: Ptr) -> Ptr {
    let source = this.byte_add(BGSTerrainChunkLoadTask::scene_node.off);
    Ptr::new(typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    ))
}

// Typed from 006faa90
pub fn set_morph_factor(e: &mut Engine, this: Ptr<BGSTerrainChunk>, value: f32) {
    let mesh_slot = this.addr().wrapping_add(BGSTerrainChunk::mesh.off);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, mesh_slot)) == 0 {
        return;
    }
    let property = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, this.cast())
    );
    if property != 0 {
        e.mem.set_u32(
            property.wrapping_add(LIGHTING_MORPH_FACTOR),
            x87_quiet_bits(value.to_bits()),
        );
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_a6a0, remove_loaded_chunk(Ptr<BGSTerrainChunk>)),
        entry!(0x006f_a6d0, cull_loaded_chunks(u32, u32)),
        entry!(0x006f_a820, held_at_10(Ptr) -> u32),
        entry!(0x006f_a840, node_is_split(Ptr<BGSTerrainNode>) -> u8),
        entry!(0x006f_a860, reset_loaded_chunk_culling()),
        entry!(0x006f_a920, set_water_lod(u8)),
        entry!(0x006f_d010, show_tree(Ptr<BGSTerrainManager>, Ptr)),
        entry!(0x006f_d060, visit_root_payloads(Ptr<BGSTerrainManager>)),
        entry!(0x006f_d080, begin_culling_pass(Ptr<BGSTerrainManager>, u32)),
        entry!(0x006f_d130, end_culling_pass(Ptr<BGSTerrainManager>)),
        entry!(0x006f_d150, current_world_has_lod() -> bool),
        entry!(0x006f_d1a0, select_persistent_chunks()),
        entry!(0x006f_d1b0, restore_chunk_visibility()),
        entry!(0x006f_d1c0, enable_terrain_flag()),
        entry!(0x006f_d1d0, set_terrain_flag(u8)),
        entry!(0x006f_d1e0, disable_terrain_flag()),
        entry!(0x006f_d1f0, update_water_lod(u8)),
        entry!(0x006f_a160, drop_tree_type_array(Ptr<SimpleArray>)),
        entry!(
            0x006f_aa30,
            copy_loaded_mesh(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> Ptr
        ),
        entry!(
            0x006f_aa50,
            copy_loaded_reflected_water(Ptr<BGSTerrainChunkLoadTask>, Ptr) -> Ptr
        ),
        entry!(
            0x006f_aa70,
            copy_loaded_scene(Ptr<BGSTerrainChunkLoadTask>, Ptr) -> Ptr
        ),
        entry!(0x006f_aa90, set_morph_factor(Ptr<BGSTerrainChunk>, f32)),
    ]
}
