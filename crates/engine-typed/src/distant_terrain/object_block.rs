use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::{
    BGSDistantObjectBlock, BGSDistantObjectBlockLoadTask, SimpleList, BLOCKS_LOADED, TES,
};
use super::{runs, FAMILY};
use crate::{ai, cell_refs, dispatch, draw, multibound, scene};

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

// Typed from 006f58e0
pub fn set_subtree_visibility(e: &mut Engine, object: u32, visible: u8) {
    if object != 0 {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(object), u8::from(visible == 0))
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
        typed_call!(
            FAMILY,
            0x006f_58e0,
            set_subtree_visibility(e, child, visible)
        );
        index += 1;
    }
}

// Typed from 006f5970
pub fn update_stinger_visibility(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    object: u32,
    word: u32,
    first: u16,
    second: u16,
) {
    if e.vcall(object, 0x0c, &args![]).u32() != 0 {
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
            if child != 0 {
                typed_call!(
                    FAMILY,
                    0x006f_5970,
                    update_stinger_visibility(e, this, child, word, first, second)
                );
            }
            index += 1;
        }
        return;
    }

    let cell_ready = e.with_stack(0xc, |e, point| {
        let position = typed_call!(
            draw::FAMILY,
            0x0045_bb80,
            draw::packet::world_translate(e, object)
        );
        for offset in [0, 4, 8] {
            e.mem
                .set_u32(point.addr() + offset, e.mem.u32(position + offset));
        }
        let tes: u32 = e.global(TES);
        let world = typed_call!(
            multibound::FAMILY,
            0x004f_d3e0,
            multibound::getters::world_space(e, Ptr::new(tes))
        );
        let cell = e.call(0x0058_7550, &args![world, point]).u32();
        let tes: u32 = e.global(TES);
        typed_call!(
            cell_refs::FAMILY,
            0x0045_11e0,
            cell_refs::attach::is_cell_loaded(e, tes, cell, 1)
        ) && e.call(0x0055_7d30, &args![cell]).bool()
    });
    typed_call!(
        FAMILY,
        0x006f_58e0,
        set_subtree_visibility(e, object, u8::from(!cell_ready))
    );
}

// Typed from 006f6090
pub fn list_loaded_block(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), this.addr());
        e.call(0x0090_5820, &args![BLOCKS_LOADED, item]);
    });
}

// Typed from 006f60c0
pub fn unlist_loaded_block(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    e.with_stack(4, |e, item| {
        while typed_call!(FAMILY, 0x006f_6100, is_block_listed(e, this)) {
            e.mem.set_u32(item.addr(), this.addr());
            e.call(0x0090_5330, &args![BLOCKS_LOADED, item]);
        }
    });
}

// Typed from 006f6100
pub fn is_block_listed(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) -> bool {
    let mut node = BLOCKS_LOADED;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let block = e.get(Ptr::new(item), SimpleList::item);
        if block != 0 && block == this.addr() {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    false
}

fn pointer(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

fn assign_task(e: &mut Engine, holder: u32, task: u32) {
    typed_call!(
        cell_refs::FAMILY,
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(e, holder, task)
    );
}

// Typed from 006f6150
pub fn take_loaded_objects(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, take: bool) {
    type Block = BGSDistantObjectBlock;
    let base = this.addr();
    let load_task = base + Block::load_task.off;
    let stinger_task = base + Block::stinger_task.off;
    for (holder, other, output) in [
        (load_task, stinger_task, Block::scene_node),
        (stinger_task, load_task, Block::stinger),
    ] {
        if pointer(e, holder) == 0 {
            continue;
        }
        let task = pointer(e, holder);
        if !e.call(0x0044_9110, &args![task]).bool() {
            continue;
        }
        if take {
            if holder == load_task {
                let task = Ptr::new(pointer(e, holder));
                typed_call!(
                    FAMILY,
                    0x006f_aa30,
                    runs::copy_loaded_mesh(e, task, this.byte_add(Block::mesh.off).cast())
                );
            }
            let task = Ptr::new(pointer(e, holder));
            typed_call!(
                FAMILY,
                0x006f_6250,
                copy_loaded_node(e, task, this.byte_add(output.off).cast())
            );
        }
        assign_task(e, holder, 0);
        if pointer(e, other) == 0 {
            e.set(this, Block::done_loading, 1);
        }
    }
}

// Typed from 006f6520
pub fn player_post_apocalypse(e: &mut Engine, player: Ptr) -> u8 {
    e.mem.u8(player.addr() + 0xdf2)
}

// Typed from 006f73b0
pub fn mark_for_detach(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    e.set(this, BGSDistantObjectBlock::detach_flag, 1);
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
        entry!(0x006f_58e0, set_subtree_visibility(u32, u8)),
        entry!(
            0x006f_5970,
            update_stinger_visibility(Ptr<BGSDistantObjectBlock>, u32, u32, u16, u16)
        ),
        entry!(0x006f_5a70, show_subtree(Ptr<BGSDistantObjectBlock>, u32)),
        entry!(0x006f_6070, high_priority(Ptr<BGSDistantObjectBlock>) -> u8),
        entry!(0x006f_6090, list_loaded_block(Ptr<BGSDistantObjectBlock>)),
        entry!(0x006f_60c0, unlist_loaded_block(Ptr<BGSDistantObjectBlock>)),
        entry!(
            0x006f_6100,
            is_block_listed(Ptr<BGSDistantObjectBlock>) -> bool
        ),
        entry!(
            0x006f_6150,
            take_loaded_objects(Ptr<BGSDistantObjectBlock>, bool)
        ),
        entry!(
            0x006f_6250,
            copy_loaded_node(Ptr<BGSDistantObjectBlockLoadTask>, Ptr) -> u32
        ),
        entry!(0x006f_6520, player_post_apocalypse(Ptr) -> u8),
        entry!(0x006f_73b0, mark_for_detach(Ptr<BGSDistantObjectBlock>)),
    ]
}
