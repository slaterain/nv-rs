use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{
    BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask, SimpleList, BLOCKS_LOADED,
};
use super::FAMILY;
use crate::{ai, dispatch, multibound, scene};

const PRINT_FORMATTED: u32 = 0x0040_6d00;

fn world_name(e: &mut Engine, world: u32) -> u32 {
    e.vcall(world, 0x130, &args![]).u32()
}

fn write_mesh_path(
    e: &mut Engine,
    buffer: u32,
    world: u32,
    level: u32,
    x: u16,
    y: u16,
    format: u32,
) {
    let filename_world = world_name(e, world);
    let directory_world = world_name(e, world);
    e.call(
        PRINT_FORMATTED,
        &args![
            buffer,
            0x104u32,
            format,
            directory_world,
            filename_world,
            level,
            i32::from(x as i16),
            i32::from(y as i16)
        ],
    );
}

fn write_texture_path(e: &mut Engine, buffer: u32, world: u32, format: u32) {
    let filename_world = world_name(e, world);
    let directory_world = world_name(e, world);
    e.call(
        PRINT_FORMATTED,
        &args![buffer, 0x104u32, format, directory_world, filename_world],
    );
}

// Typed from 006f55f0
pub fn block_path(e: &mut Engine, buffer: u32, world: u32, level: u32, x: u16, y: u16) {
    write_mesh_path(e, buffer, world, level, x, y, 0x0106_da7c);
}

// Typed from 006f5640
pub fn high_priority_block_path(
    e: &mut Engine,
    buffer: u32,
    world: u32,
    level: u32,
    x: u16,
    y: u16,
) {
    write_mesh_path(e, buffer, world, level, x, y, 0x0106_dab8);
}

// Typed from 006f5690
pub fn post_apocalypse_block_path(
    e: &mut Engine,
    buffer: u32,
    world: u32,
    level: u32,
    x: u16,
    y: u16,
) {
    write_mesh_path(e, buffer, world, level, x, y, 0x0106_daf8);
}

// Typed from 006f56e0
pub fn stinger_path(e: &mut Engine, buffer: u32, world: u32, level: u32, x: u16, y: u16) {
    write_mesh_path(e, buffer, world, level, x, y, 0x0106_db44);
}

// Typed from 006f5730
pub fn high_priority_stinger_path(
    e: &mut Engine,
    buffer: u32,
    world: u32,
    level: u32,
    x: u16,
    y: u16,
) {
    write_mesh_path(e, buffer, world, level, x, y, 0x0106_db80);
}

// Typed from 006f5780
pub fn diffuse_texture_path(e: &mut Engine, buffer: u32, world: u32) {
    write_texture_path(e, buffer, world, 0x0106_dbc4);
}

// Typed from 006f57c0
pub fn normal_texture_path(e: &mut Engine, buffer: u32, world: u32) {
    write_texture_path(e, buffer, world, 0x0106_dbfc);
}

// Typed from 006f5800
pub fn block_scene_node(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, stinger: bool) -> u32 {
    let field = if stinger {
        BGSDistantObjectBlock::stinger
    } else {
        BGSDistantObjectBlock::scene_node
    };
    let slot = this.addr().wrapping_add(field.off);
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006f5840
/// Clears the cull results of the loaded object blocks' multibounds.
pub fn reset_object_block_cull_results(e: &mut Engine) {
    let mut node = Ptr::<SimpleList>::new(BLOCKS_LOADED);
    while !node.is_null() {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node.addr()));
        let block = e.get(Ptr::new(item), SimpleList::item);
        if block != 0 && e.call(0x0054_3c30, &args![block]).u8() == 0 {
            for stinger in [false, true] {
                let object = typed_call!(
                    FAMILY,
                    0x006f_5800,
                    block_scene_node(e, Ptr::new(block), stinger)
                );
                if object != 0 {
                    let bound = typed_call!(
                        multibound::FAMILY,
                        0x0066_29f0,
                        multibound::getters::multibound_of(e, Ptr::new(object))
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
                }
            }
        }
        node = Ptr::new(typed_call!(
            leaf::FAMILY,
            0x0072_6070,
            leaf::word_at_4(e, node.addr())
        ));
    }
}

// Typed from 006f5a70
/// Clears application culling on a scene object and its descendants.
pub fn show_subtree(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, object: u32) {
    if object != 0 {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(object), 0)
        );
    }
    if e.vcall(object, 0x0c, &args![]).u32() == 0 {
        return;
    }
    let node = Ptr::new(e.vcall(object, 0x0c, &args![]).u32());
    let mut index = 0;
    while index
        < typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, node)
        )
    {
        let child = typed_call!(
            multibound::FAMILY,
            0x0045_bc00,
            multibound::getters::node_child(e, node, index)
        );
        typed_call!(FAMILY, 0x006f_5a70, show_subtree(e, this, child));
        index += 1;
    }
}

// Typed from 006f6070
pub fn high_priority(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) -> u8 {
    e.get(this, BGSDistantObjectBlock::high_priority)
}

// Typed from 006f6250
pub fn copy_loaded_node(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>, out: Ptr) -> u32 {
    let source = this.byte_add(BGSDistantObjectBlockLoadTask::scene_node.off);
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, out, source.cast())
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_55f0, block_path(u32, u32, u32, u16, u16)),
        entry!(
            0x006f_5640,
            high_priority_block_path(u32, u32, u32, u16, u16)
        ),
        entry!(
            0x006f_5690,
            post_apocalypse_block_path(u32, u32, u32, u16, u16)
        ),
        entry!(0x006f_56e0, stinger_path(u32, u32, u32, u16, u16)),
        entry!(
            0x006f_5730,
            high_priority_stinger_path(u32, u32, u32, u16, u16)
        ),
        entry!(0x006f_5780, diffuse_texture_path(u32, u32)),
        entry!(0x006f_57c0, normal_texture_path(u32, u32)),
        entry!(
            0x006f_5800,
            block_scene_node(Ptr<BGSDistantObjectBlock>, bool) -> u32
        ),
        entry!(0x006f_5840, reset_object_block_cull_results()),
        entry!(0x006f_5a70, show_subtree(Ptr<BGSDistantObjectBlock>, u32)),
        entry!(0x006f_6070, high_priority(Ptr<BGSDistantObjectBlock>) -> u8),
        entry!(
            0x006f_6250,
            copy_loaded_node(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> u32
        ),
    ]
}
