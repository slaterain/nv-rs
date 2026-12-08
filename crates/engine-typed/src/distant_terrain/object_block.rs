use super::{assign_scene_pointer, coordinate_from_word, held, queue_texture, stream_object};
use engine_core::extend::Hook;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Layout, Ptr};

use super::calls::{
    ALPHA_PROPERTY_TYPE, ALPHA_SET_BLENDING, ALPHA_SET_TESTING, ALPHA_SET_TEST_FUNCTION,
    ALPHA_SET_THRESHOLD, BS_SHADER_MANAGER_GET_SHADER, BS_SHADER_PROPERTY_SET_FLAG,
    BS_STREAM_DESTRUCT, BS_STREAM_LOAD, BYTE_AT_24, CELL_ALL_3D_FADING_IN, FILE_EXISTS,
    GEOMETRY_DATA_SET_BYTE_38, GEOMETRY_DATA_SET_BYTE_39, GEOMETRY_GET_DATA,
    GEOMETRY_SET_CONSISTENCY, LIST_APPEND, LIST_REMOVE_ITEM, LOD_OBJECTS_OBJECT,
    LOD_PATH_HOOK_SITE, LOD_SHAPES_PREPARED_SITE, NI_ALPHA_PROPERTY_CONSTRUCT,
    NI_AV_OBJECT_ATTACH_PROPERTY, NI_AV_OBJECT_REMOVE_PROPERTY, NI_OPERATOR_NEW,
    NI_POINTER_DIFFERS, PRINT_WARNING, QUEUED_FILE_CANCEL, QUEUED_FILE_ENTRY_CONSTRUCT,
    QUEUED_FILE_ENTRY_DESTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY, QUEUED_FILE_ENTRY_GET_FILE,
    QUEUED_FILE_ENTRY_SET_FILE_NAME, RENDERER, RENDERER_AFTER_QUEUE, SHADER_ID,
    SHADER_PROPERTY_TYPE, SPRINTF_S, STREAM_CONSTRUCT, TASK_MANAGER_CANCEL_TASK,
    TASK_STATE_AT_LEAST_4, WORLD_GET_CELL_FROM_WORLD_COORD,
};
use super::layout::*;
use super::{call_loaded_list, init_update_data, world_names};
use super::{delete_terrain_allocation, runs, with_heap_context, FAMILY};
use crate::{
    ai, animation, cell_refs, crt, dispatch, draw, game_update, magic, multibound, scene, setup,
};

use crate::culling::layout::NiPoint3;

const PLAYER_POST_APOCALYPSE: u32 = 0xdf2;
const ASYNC_LOAD_LINE: u32 = 0x240;
const RELOAD_LINE: u32 = 0x250;
const HIGH_PRIORITY_RELOAD_LINE: u32 = 0x272;
const TASK_RUN_LINE: u32 = 0x39a;
const OBJECT_STREAM_STORAGE_SIZE: u32 = 0x5d4;
const SHADER_FLAG_22: u32 = 0x22;
const SHADER_FLAG_37: u32 = 0x37;
const SHADER_PROPERTY_KIND: u32 = 3;

const BLOCK_PATH_FORMAT: u32 = 0x0106_da7c;
const HIGH_PRIORITY_BLOCK_PATH_FORMAT: u32 = 0x0106_dab8;
const POST_APOCALYPSE_BLOCK_PATH_FORMAT: u32 = 0x0106_daf8;
const STINGER_PATH_FORMAT: u32 = 0x0106_db44;
const HIGH_PRIORITY_STINGER_PATH_FORMAT: u32 = 0x0106_db80;
const DIFFUSE_TEXTURE_PATH_FORMAT: u32 = 0x0106_dbc4;
const NORMAL_TEXTURE_PATH_FORMAT: u32 = 0x0106_dbfc;
const MISSING_SEGMENTED_SHAPE_MESSAGE: u32 = 0x0106_dc70;
const OBJECT_TASK_DESCRIPTION_FORMAT: u32 = 0x0106_dcbc;

fn write_mesh_path(
    e: &mut Engine,
    buffer: u32,
    world: u32,
    level: u32,
    x: u16,
    y: u16,
    format: u32,
) {
    let (filename_world, directory_world) = world_names(e, world);
    e.call(
        SPRINTF_S,
        &args![
            buffer,
            MAX_PATH,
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
    let (filename_world, directory_world) = world_names(e, world);
    e.call(
        SPRINTF_S,
        &args![buffer, MAX_PATH, format, directory_world, filename_world],
    );
}

// Typed from 006f55f0
pub fn block_path(e: &mut Engine, buffer: u32, world: u32, level: u32, x: u16, y: u16) {
    write_mesh_path(e, buffer, world, level, x, y, BLOCK_PATH_FORMAT);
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
    write_mesh_path(
        e,
        buffer,
        world,
        level,
        x,
        y,
        HIGH_PRIORITY_BLOCK_PATH_FORMAT,
    );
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
    write_mesh_path(
        e,
        buffer,
        world,
        level,
        x,
        y,
        POST_APOCALYPSE_BLOCK_PATH_FORMAT,
    );
}

// Typed from 006f56e0
pub fn stinger_path(e: &mut Engine, buffer: u32, world: u32, level: u32, x: u16, y: u16) {
    write_mesh_path(e, buffer, world, level, x, y, STINGER_PATH_FORMAT);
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
    write_mesh_path(
        e,
        buffer,
        world,
        level,
        x,
        y,
        HIGH_PRIORITY_STINGER_PATH_FORMAT,
    );
}

// Typed from 006f5780
pub fn diffuse_texture_path(e: &mut Engine, buffer: u32, world: u32) {
    write_texture_path(e, buffer, world, DIFFUSE_TEXTURE_PATH_FORMAT);
}

// Typed from 006f57c0
pub fn normal_texture_path(e: &mut Engine, buffer: u32, world: u32) {
    write_texture_path(e, buffer, world, NORMAL_TEXTURE_PATH_FORMAT);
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
pub fn reset_object_block_cull_results(e: &mut Engine) {
    let mut node = Ptr::<SimpleList>::new(BLOCKS_LOADED);
    while !node.is_null() {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node.addr()));
        let block = e.get(Ptr::new(item), SimpleList::item);
        if block != 0 && e.call(BYTE_AT_24, &args![block]).u8() == 0 {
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
pub fn show_subtree(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, object: u32) {
    if object != 0 {
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(object), 0)
        );
    }
    if e.vcall(object, SLOT_AS_NODE, &args![]).u32() == 0 {
        return;
    }
    let node = Ptr::new(e.vcall(object, SLOT_AS_NODE, &args![]).u32());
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
    if e.vcall(object, SLOT_AS_NODE, &args![]).u32() == 0 {
        return;
    }
    let node = Ptr::new(e.vcall(object, SLOT_AS_NODE, &args![]).u32());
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
    if e.vcall(object, SLOT_AS_NODE, &args![]).u32() != 0 {
        let node = Ptr::new(e.vcall(object, SLOT_AS_NODE, &args![]).u32());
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

    let cell_ready = e.with_stack(NiPoint3::SIZE, |e, point| {
        let position = typed_call!(
            draw::FAMILY,
            0x0045_bb80,
            draw::packet::world_translate(e, object)
        );
        for offset in POINT3_OFFSETS {
            e.mem
                .set_u32(point.addr() + offset, e.mem.u32(position + offset));
        }
        let tes: u32 = e.global(TES);
        let world = typed_call!(
            multibound::FAMILY,
            0x004f_d3e0,
            multibound::getters::world_space(e, Ptr::new(tes))
        );
        let cell = e
            .call(WORLD_GET_CELL_FROM_WORLD_COORD, &args![world, point])
            .u32();
        let tes: u32 = e.global(TES);
        typed_call!(
            cell_refs::FAMILY,
            0x0045_11e0,
            cell_refs::attach::is_cell_loaded(e, tes, cell, 1)
        ) && e.call(CELL_ALL_3D_FADING_IN, &args![cell]).bool()
    });
    typed_call!(
        FAMILY,
        0x006f_58e0,
        set_subtree_visibility(e, object, u8::from(!cell_ready))
    );
}

// Typed from 006f6090
pub fn list_loaded_block(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    call_loaded_list(e, LIST_APPEND, BLOCKS_LOADED, this.addr());
}

// Typed from 006f60c0
pub fn unlist_loaded_block(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    e.with_stack(WORD_SIZE, |e, item| {
        while typed_call!(FAMILY, 0x006f_6100, is_block_listed(e, this)) {
            e.mem.set_u32(item.addr(), this.addr());
            e.call(LIST_REMOVE_ITEM, &args![BLOCKS_LOADED, item]);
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
        if held(e, Ptr::new(holder)) == 0 {
            continue;
        }
        let task = held(e, Ptr::new(holder));
        if !e.call(TASK_STATE_AT_LEAST_4, &args![task]).bool() {
            continue;
        }
        if take {
            if holder == load_task {
                let task = Ptr::new(held(e, Ptr::new(holder)));
                typed_call!(
                    FAMILY,
                    0x006f_aa30,
                    runs::copy_loaded_mesh(e, task, this.byte_add(Block::mesh.off).cast())
                );
            }
            let task = Ptr::new(held(e, Ptr::new(holder)));
            typed_call!(
                FAMILY,
                0x006f_6250,
                copy_loaded_node(e, task, this.byte_add(output.off).cast())
            );
        }
        assign_task(e, holder, 0);
        if held(e, Ptr::new(other)) == 0 {
            e.set(this, Block::done_loading, 1);
        }
    }
}

// Typed from 006f6520
pub fn player_post_apocalypse(e: &mut Engine, player: Ptr) -> u8 {
    e.mem.u8(player.addr() + PLAYER_POST_APOCALYPSE)
}

// Typed from 006f73b0
pub fn mark_for_detach(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    e.set(this, BGSDistantObjectBlock::detach_flag, 1);
}

const SOURCE_FILE: u32 = 0x0106_da18;

fn copy_pointer(e: &mut Engine, to: Ptr, from: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, to, from)
    );
}

#[allow(clippy::too_many_arguments)]
fn allocate_load_task(
    e: &mut Engine,
    block: Ptr<BGSDistantObjectBlock>,
    world: u32,
    level: u32,
    x: i16,
    y: i16,
    flag: impl FnOnce(&mut Engine) -> u8,
    priority: u8,
) -> u32 {
    let task = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, BGSDistantObjectBlockLoadTask::SIZE)
    );
    if task.is_null() {
        return 0;
    }
    let flag = flag(e);
    typed_call!(
        FAMILY,
        0x006f_6d10,
        construct_load_task(
            e,
            task.cast(),
            block,
            world,
            i32::from(x) as u32,
            i32::from(y) as u32,
            level,
            flag,
            priority,
            0
        )
    )
    .addr()
}

// Typed from 006f6270
pub fn queue_high_priority_load(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    world: u32,
    level: u32,
    x: i16,
    y: i16,
) {
    type Block = BGSDistantObjectBlock;
    with_heap_context(e, HEAP_OBJECTS, SOURCE_FILE, ASYNC_LOAD_LINE, |e| {
        copy_pointer(
            e,
            this.byte_add(Block::old_mesh.off).cast(),
            this.byte_add(Block::mesh.off).cast(),
        );
        let task = allocate_load_task(e, this, world, level, x, y, |_| 1, 1);
        let holder = this.addr() + Block::load_task.off;
        assign_task(e, holder, task);
        let task = held(e, Ptr::new(holder));
        e.vcall(task, SLOT_TASK_QUEUE, &args![]);
        e.set(this, Block::done_loading, 0);
        e.set(this, Block::attached, 0);
    });
}

fn reload_block(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    world: u32,
    level: u32,
    x: i16,
    y: i16,
    high_priority: bool,
) {
    type Block = BGSDistantObjectBlock;
    let line = if high_priority {
        HIGH_PRIORITY_RELOAD_LINE
    } else {
        RELOAD_LINE
    };
    with_heap_context(e, HEAP_OBJECTS, SOURCE_FILE, line, |e| {
        copy_pointer(
            e,
            this.byte_add(Block::old_mesh.off).cast(),
            this.byte_add(Block::mesh.off).cast(),
        );
        copy_pointer(
            e,
            this.byte_add(Block::old_stinger.off).cast(),
            this.byte_add(Block::stinger.off).cast(),
        );
        for field in [Block::load_task, Block::stinger_task] {
            let holder = this.addr() + field.off;
            if held(e, Ptr::new(holder)) != 0 {
                let task = held(e, Ptr::new(holder));
                let manager: u32 = e.global(TASK_MANAGER);
                e.call(TASK_MANAGER_CANCEL_TASK, &args![manager, task, 0u32]);
                assign_task(e, holder, 0);
            }
        }
        let task = allocate_load_task(
            e,
            this,
            world,
            level,
            x,
            y,
            |e| {
                if high_priority {
                    0
                } else {
                    let player: u32 = e.global(PLAYER);
                    typed_call!(
                        FAMILY,
                        0x006f_6520,
                        player_post_apocalypse(e, Ptr::new(player))
                    )
                }
            },
            u8::from(high_priority),
        );
        let holder = this.addr() + Block::load_task.off;
        assign_task(e, holder, task);
        e.set(this, Block::detach_count, 0);
        let task = held(e, Ptr::new(holder));
        e.vcall(task, SLOT_TASK_QUEUE, &args![]);
        e.set(this, Block::done_loading, 0);
        e.set(this, Block::attached, 0);
        e.set(this, Block::high_priority, u8::from(high_priority));
        e.set(this, Block::prepared, 0);
    });
}

// Typed from 006f6370
pub fn reload(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    world: u32,
    level: u32,
    x: u32,
    y: u32,
) {
    reload_block(
        e,
        this,
        world,
        level,
        coordinate_from_word(x),
        coordinate_from_word(y),
        false,
    );
}

// Typed from 006f6540
pub fn reload_high_priority(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    world: u32,
    level: u32,
    x: u32,
    y: u32,
) {
    reload_block(
        e,
        this,
        world,
        level,
        coordinate_from_word(x),
        coordinate_from_word(y),
        true,
    );
}

// Typed from 006f6d10
#[allow(clippy::too_many_arguments)]
pub fn construct_load_task(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlockLoadTask>,
    block: Ptr<BGSDistantObjectBlock>,
    world: u32,
    x: u32,
    y: u32,
    level: u32,
    flag: u8,
    high_priority: u8,
    stinger: u8,
) -> Ptr<BGSDistantObjectBlockLoadTask> {
    type Task = BGSDistantObjectBlockLoadTask;
    e.call(QUEUED_FILE_ENTRY_CONSTRUCT, &args![this, BLOCK_FILE_TYPE]);
    e.set(this, Task::vtable, OBJECT_TASK_VTABLE);
    e.set(this, Task::finished_queuing, 0);
    e.set(this, Task::x, x);
    e.set(this, Task::y, y);
    e.set(this, Task::level, level);
    e.set(this, Task::block, block);
    e.set(this, Task::world, Ptr::new(world));
    for field in [Task::mesh, Task::scene_node] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, this.byte_add(field.off).cast(), Ptr::NULL)
        );
    }
    e.set(this, Task::canceled, 0);
    e.set(this, Task::stinger, stinger);
    e.with_stack(MAX_PATH, |e, name| {
        let name = name.addr();
        let world_space = e.get(this, Task::world).addr();
        let x16 = crt::low_half(x);
        let y16 = crt::low_half(y);
        let swapped = stinger == 0
            && high_priority == 0
            && e.hook_users(Hook::MakeObjLODPath) != 0
            && e.site(LOD_PATH_HOOK_SITE, &[world_space, level, x, y, name])
                .is_some();
        if swapped {
            if e.call(
                FILE_EXISTS,
                &args![name, NO_PATH_OUTPUT, DEFAULT_FILE_SEARCH_FLAGS, u32::MAX],
            )
            .u32()
                == 0
            {
                let world_space = e.get(this, Task::world).addr();
                typed_call!(
                    FAMILY,
                    0x006f_55f0,
                    block_path(e, name, world_space, level, x16, y16)
                );
            }
        } else if stinger == 0 {
            let post_apocalypse = flag != 0 || {
                let player: u32 = e.global(PLAYER);
                typed_call!(
                    FAMILY,
                    0x006f_6520,
                    player_post_apocalypse(e, Ptr::new(player))
                ) != 0
            };
            if high_priority != 0 {
                typed_call!(
                    FAMILY,
                    0x006f_5640,
                    high_priority_block_path(e, name, world_space, level, x16, y16)
                );
            } else if post_apocalypse {
                typed_call!(
                    FAMILY,
                    0x006f_5690,
                    post_apocalypse_block_path(e, name, world_space, level, x16, y16)
                );
                if e.call(
                    FILE_EXISTS,
                    &args![name, NO_PATH_OUTPUT, DEFAULT_FILE_SEARCH_FLAGS, u32::MAX],
                )
                .u32()
                    == 0
                {
                    let world_space = e.get(this, Task::world).addr();
                    typed_call!(
                        FAMILY,
                        0x006f_55f0,
                        block_path(e, name, world_space, level, x16, y16)
                    );
                }
            } else {
                typed_call!(
                    FAMILY,
                    0x006f_55f0,
                    block_path(e, name, world_space, level, x16, y16)
                );
            }
        } else if high_priority != 0 {
            typed_call!(
                FAMILY,
                0x006f_5730,
                high_priority_stinger_path(e, name, world_space, level, x16, y16)
            );
        } else {
            typed_call!(
                FAMILY,
                0x006f_56e0,
                stinger_path(e, name, world_space, level, x16, y16)
            );
        }
        e.call(
            QUEUED_FILE_ENTRY_SET_FILE_NAME,
            &args![this, name + DATA_PATH_PREFIX_LEN],
        );
    });
    e.call(
        QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
        &args![this, DEFAULT_ARCHIVE],
    );
    this
}

// Typed from 006f6fb0
pub fn delete_load_task(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlockLoadTask>,
    flags: u32,
) -> Ptr<BGSDistantObjectBlockLoadTask> {
    typed_call!(FAMILY, 0x006f_6fe0, destroy_load_task(e, this));
    if flags & DELETE_STORAGE != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006f6fe0
pub fn destroy_load_task(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>) {
    type Task = BGSDistantObjectBlockLoadTask;
    e.set(this, Task::vtable, OBJECT_TASK_VTABLE);
    let mesh = this.byte_add(Task::mesh.off).cast();
    let node = this.byte_add(Task::scene_node.off).cast();
    assign_scene_pointer(e, mesh, 0);
    assign_scene_pointer(e, node, 0);
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, node)
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, mesh)
    );
    e.call(QUEUED_FILE_ENTRY_DESTRUCT, &args![this]);
}

// Typed from 006f7070
pub fn queue_load_task(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>) {
    type Task = BGSDistantObjectBlockLoadTask;
    if e.get(this, Task::stinger) == 0 {
        e.with_stack(MAX_PATH, |e, diffuse| {
            e.with_stack(MAX_PATH, |e, normal| {
                let world = e.get(this, Task::world).addr();
                typed_call!(
                    FAMILY,
                    0x006f_5780,
                    diffuse_texture_path(e, diffuse.addr(), world)
                );
                queue_texture(e, this.cast(), diffuse);
                let world = e.get(this, Task::world).addr();
                typed_call!(
                    FAMILY,
                    0x006f_57c0,
                    normal_texture_path(e, normal.addr(), world)
                );
                queue_texture(e, this.cast(), normal);
            });
        });
    }
    e.set(this, Task::finished_queuing, 1);
    e.vcall(this.addr(), SLOT_TASK_CHECK_FINISHED, &args![]);
}

// Typed from 006f71a0
pub fn cancel_load_task(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>, a: u32, b: u32) {
    if e.get(this, BGSDistantObjectBlockLoadTask::canceled) == 0 {
        e.set(this, BGSDistantObjectBlockLoadTask::canceled, 1);
        e.call(QUEUED_FILE_CANCEL, &args![this, a, b]);
    }
}

fn task_name(e: &mut Engine, task: Ptr<BGSDistantObjectBlockLoadTask>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, task))
}

// Typed from 006f71e0
pub fn run_load_task(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>) {
    type Task = BGSDistantObjectBlockLoadTask;
    with_heap_context(e, HEAP_OBJECTS, SOURCE_FILE, TASK_RUN_LINE, |e| {
        let file = e
            .call(
                QUEUED_FILE_ENTRY_GET_FILE,
                &args![this, DEFAULT_ARCHIVE, QUEUED_FILE_OPEN_MODE],
            )
            .u32();
        let found = file != 0 || {
            let name = task_name(e, this);
            e.call(
                FILE_EXISTS,
                &args![name, NO_PATH_OUTPUT, FILE_CHECK_SEARCH_FLAGS, 1u32],
            )
            .u32()
                != 0
        };
        e.with_stack(OBJECT_STREAM_STORAGE_SIZE, |e, stream| {
            e.call(STREAM_CONSTRUCT, &args![stream]);
            let loaded = found && {
                let name = task_name(e, this);
                e.call(BS_STREAM_LOAD, &args![stream, name, file]).bool()
            };
            if loaded {
                let object = stream_object(e, stream, 0);
                let mesh = if e.vcall(object, SLOT_AS_NODE, &args![]).u32() != 0 {
                    let object = stream_object(e, stream, 0);
                    let holder = this.byte_add(Task::scene_node.off).cast::<()>();
                    assign_scene_pointer(e, holder, object);
                    let node = Ptr::new(held(e, holder));
                    typed_call!(
                        multibound::FAMILY,
                        0x0045_bc00,
                        multibound::getters::node_child(e, node, 0)
                    )
                } else {
                    stream_object(e, stream, 0)
                };
                assign_scene_pointer(e, this.byte_add(Task::mesh.off).cast(), mesh);
            } else {
                let block = e.get(this, Task::block);
                if typed_call!(FAMILY, 0x006f_6070, high_priority(e, block)) != 0 {
                    let block = e.get(this, Task::block);
                    typed_call!(FAMILY, 0x006f_73b0, mark_for_detach(e, block));
                }
            }
            e.call(BS_STREAM_DESTRUCT, &args![stream]);
        });
    });
}

// Typed from 006f73d0
pub fn finish_load_task(e: &mut Engine, this: Ptr<BGSDistantObjectBlockLoadTask>) {
    type Task = BGSDistantObjectBlockLoadTask;
    let mesh_slot = this.byte_add(Task::mesh.off).cast::<()>();
    if held(e, mesh_slot) != 0 {
        if e.get(this, Task::canceled) == 0 {
            let block = e.get(this, Task::block);
            typed_call!(FAMILY, 0x006f_6150, take_loaded_objects(e, block, true));
            let block = e.get(this, Task::block);
            let terrain = held(e, block.cast());
            let manager = held(e, Ptr::new(terrain));
            typed_call!(
                game_update::FAMILY,
                0x0092_9260,
                game_update::cell_frame::terrain_set_flag(e, manager, 1)
            );
            let mesh = held(e, mesh_slot);
            if e.vcall(mesh, SLOT_AS_SEGMENTED_TRI_SHAPE, &args![]).u32() == 0 {
                let level = e.get(this, Task::level);
                let x = e.get(this, Task::x);
                let y = e.get(this, Task::y);
                e.call(
                    PRINT_WARNING,
                    &args![MISSING_SEGMENTED_SHAPE_MESSAGE, level, x, y],
                );
            }
        } else {
            assign_scene_pointer(e, mesh_slot, 0);
            assign_scene_pointer(e, this.byte_add(Task::scene_node.off).cast(), 0);
        }
    } else if e.get(this, Task::canceled) == 0 && !e.get(this, Task::block).is_null() {
        let block = e.get(this, Task::block);
        typed_call!(FAMILY, 0x006f_6150, take_loaded_objects(e, block, false));
    }
}

// Typed from 006f74b0
pub fn load_task_description(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlockLoadTask>,
    buffer: u32,
    size: u32,
) -> bool {
    type Task = BGSDistantObjectBlockLoadTask;
    let x = e.get(this, Task::x);
    let y = e.get(this, Task::y);
    let level = e.get(this, Task::level);
    e.call(
        SPRINTF_S,
        &args![buffer, size, OBJECT_TASK_DESCRIPTION_FORMAT, x, y, level],
    );
    true
}

fn parent_node(e: &mut Engine, terrain: u32) -> u32 {
    let manager = held(e, Ptr::new(terrain));
    e.call(LOD_OBJECTS_OBJECT, &args![manager]).u32()
}

fn attach_child(e: &mut Engine, block: u32, member: u32) {
    let terrain = held(e, Ptr::new(block));
    let parent = parent_node(e, terrain);
    let child = held(e, Ptr::new(member));
    e.vcall(
        parent,
        SLOT_ATTACH_CHILD,
        &args![child, ATTACH_FIRST_AVAILABLE],
    );
}

fn replace_child(e: &mut Engine, block: u32, old_slot: u32, new_slot: u32) {
    let terrain = held(e, Ptr::new(block));
    let parent = parent_node(e, terrain);
    let old = held(e, Ptr::new(old_slot));
    e.vcall(parent, SLOT_DETACH_CHILD, &args![old]);
    attach_child(e, block, new_slot);
}

// Typed from 006f5af0
pub fn detach(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    type Block = BGSDistantObjectBlock;
    let base = this.addr();
    let node = base + Block::scene_node.off;
    let mesh = base + Block::mesh.off;
    let stinger = base + Block::stinger.off;
    typed_call!(FAMILY, 0x006f_60c0, unlist_loaded_block(e, this));
    if held(e, Ptr::new(node)) != 0
        || held(e, Ptr::new(mesh)) != 0
        || held(e, Ptr::new(stinger)) != 0
    {
        let count: u32 = e.global(LOW_PRIORITY_BLOCK_COUNT);
        e.set_global(LOW_PRIORITY_BLOCK_COUNT, count.wrapping_sub(1));
    }
    if held(e, Ptr::new(node)) != 0 || held(e, Ptr::new(mesh)) != 0 {
        let slots = [node, mesh, base + Block::old_mesh.off];
        for member in slots {
            let terrain = e.get(this, Block::node).addr();
            let parent = parent_node(e, terrain);
            let child = held(e, Ptr::new(member));
            e.vcall(parent, SLOT_DETACH_CHILD, &args![child]);
        }
        for member in slots {
            assign_scene_pointer(e, Ptr::new(member), 0);
        }
        assign_task(e, base + Block::load_task.off, 0);
    }
    if held(e, Ptr::new(stinger)) != 0 {
        let terrain = e.get(this, Block::node).addr();
        let parent = parent_node(e, terrain);
        let child = held(e, Ptr::new(stinger));
        e.vcall(parent, SLOT_DETACH_CHILD, &args![child]);
        assign_scene_pointer(e, Ptr::new(stinger), 0);
        assign_scene_pointer(e, this.byte_add(Block::old_stinger.off).cast(), 0);
        assign_task(e, base + Block::stinger_task.off, 0);
    }
    e.set(this, Block::detach_flag, 0);
}

// Typed from 006f5ca0
pub fn attach(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    type Block = BGSDistantObjectBlock;
    let base = this.addr();
    let node = base + Block::scene_node.off;
    let mesh = base + Block::mesh.off;
    let stinger = base + Block::stinger.off;
    let old_mesh = base + Block::old_mesh.off;
    let old_stinger = base + Block::old_stinger.off;

    if held(e, Ptr::new(mesh)) == 0 && held(e, Ptr::new(stinger)) == 0 {
        return;
    }
    if e.get(this, Block::attached) != 0 {
        return;
    }
    typed_call!(FAMILY, 0x006f_60c0, unlist_loaded_block(e, this));
    if held(e, Ptr::new(old_mesh)) != 0 {
        if held(e, Ptr::new(node)) != 0 {
            let terrain = held(e, Ptr::new(base));
            let parent = parent_node(e, terrain);
            let old = Ptr::new(held(e, Ptr::new(old_mesh)));
            let target = typed_call!(ai::FAMILY, 0x0096_11e0, ai::actor_frame::word_at_18(e, old));
            e.vcall(parent, SLOT_DETACH_CHILD, &args![target]);
            attach_child(e, base, node);
        } else {
            replace_child(e, base, old_mesh, mesh);
        }
    } else if held(e, Ptr::new(node)) != 0 {
        attach_child(e, base, node);
    } else if held(e, Ptr::new(mesh)) != 0 {
        attach_child(e, base, mesh);
    }
    if held(e, Ptr::new(old_stinger)) != 0 {
        if held(e, Ptr::new(stinger)) != 0 {
            replace_child(e, base, old_stinger, stinger);
        }
    } else if held(e, Ptr::new(stinger)) != 0 {
        attach_child(e, base, stinger);
    }

    let high = typed_call!(FAMILY, 0x006f_6070, high_priority(e, this)) != 0;
    let (old_count, new_count) = if high {
        (LOW_PRIORITY_BLOCK_COUNT, HIGH_PRIORITY_BLOCK_COUNT)
    } else {
        (HIGH_PRIORITY_BLOCK_COUNT, LOW_PRIORITY_BLOCK_COUNT)
    };
    if held(e, Ptr::new(old_mesh)) != 0 || held(e, Ptr::new(old_stinger)) != 0 {
        let count: u32 = e.global(old_count);
        e.set_global(old_count, count.wrapping_sub(1));
    }
    if held(e, Ptr::new(mesh)) != 0 || held(e, Ptr::new(stinger)) != 0 {
        let count: u32 = e.global(new_count);
        e.set_global(new_count, count.wrapping_add(1));
    }
    typed_call!(FAMILY, 0x006f_66e0, prepare(e, this));
    if (held(e, Ptr::new(mesh)) != 0 || held(e, Ptr::new(stinger)) != 0)
        && !typed_call!(FAMILY, 0x006f_6100, is_block_listed(e, this))
    {
        typed_call!(FAMILY, 0x006f_6090, list_loaded_block(e, this));
    }
    assign_scene_pointer(e, Ptr::new(old_mesh), 0);
    assign_scene_pointer(e, Ptr::new(old_stinger), 0);
    e.set(this, Block::attached, 1);
}

fn needs_prepare(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, current: u32, old: u32) -> bool {
    if e.get(this, BGSDistantObjectBlock::prepared) == 0 {
        return true;
    }
    held(e, Ptr::new(current)) != 0
        && held(e, Ptr::new(old)) != 0
        && e.call(NI_POINTER_DIFFERS, &args![current, old]).bool()
}

// Typed from 006f66e0
pub fn prepare(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>) {
    type Block = BGSDistantObjectBlock;
    let mesh = this.addr() + Block::mesh.off;
    let stinger = this.addr() + Block::stinger.off;
    let prepare_mesh = needs_prepare(e, this, mesh, this.addr() + Block::old_mesh.off);
    let prepare_stinger = needs_prepare(e, this, stinger, this.addr() + Block::old_stinger.off);

    if prepare_mesh && held(e, Ptr::new(mesh)) != 0 {
        if e.site(LOD_SHAPES_PREPARED_SITE, &[this.addr()]).is_some() {
            let first = held(e, Ptr::new(mesh));
            for shape in other_shapes(e, this, first) {
                let geometry = move |_: &mut Engine| shape;
                let property = shade_geometry(e, geometry);
                set_shader_and_update(e, geometry, property);
                finish_geometry(e, geometry, property);
            }
        }
        prepare_regular_geometry(e, this, mesh);
        flush_renderer(e);
        e.set(this, Block::prepared, 1);
    }
    if prepare_stinger && held(e, Ptr::new(stinger)) != 0 {
        let node = held(e, Ptr::new(stinger));
        typed_call!(FAMILY, 0x006f_6a90, prepare_stinger_subtree(e, this, node));
        flush_renderer(e);
        e.set(this, Block::prepared, 1);
    }
}

fn flush_renderer(e: &mut Engine) {
    let renderer = e.call(RENDERER, &args![]).u32();
    e.call(RENDERER_AFTER_QUEUE, &args![renderer]);
}

fn create_lod_property(e: &mut Engine) -> u32 {
    let allocation = e
        .call(NI_OPERATOR_NEW, &args![NI_ALPHA_PROPERTY_SIZE])
        .u32();
    let property = if allocation == 0 {
        0
    } else {
        e.call(NI_ALPHA_PROPERTY_CONSTRUCT, &args![allocation])
            .u32()
    };
    e.call(ALPHA_SET_TESTING, &args![property, 1u32]);
    e.call(ALPHA_SET_BLENDING, &args![property, 0u32]);
    e.call(ALPHA_SET_THRESHOLD, &args![property, LOD_ALPHA_THRESHOLD]);
    e.call(
        ALPHA_SET_TEST_FUNCTION,
        &args![property, LOD_ALPHA_TEST_FUNCTION],
    );
    property
}

/// The geometries of the block's scene node (`006f5800(block, false)`, answering as a node)
/// other than `first`, in the node's order: its children over the child array's used length
/// (`0043b480`, the bound `0045bc00` checks, empty slots included) that are not null and answer
/// as geometry. The shapes the row `NV_LOD_FIXES_INSTALLED` (LOD Fixes and Improvements built in)
/// prepares and segments with the block's mesh, at [`LOD_SHAPES_PREPARED_SITE`] and
/// `LOD_SHAPES_SEGMENTED_SITE`; none without a node.
pub(super) fn other_shapes(
    e: &mut Engine,
    block: Ptr<BGSDistantObjectBlock>,
    first: u32,
) -> Vec<u32> {
    let node = typed_call!(FAMILY, 0x006f_5800, block_scene_node(e, block, false));
    if node == 0 {
        return Vec::new();
    }
    let node = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if node == 0 {
        return Vec::new();
    }
    let node = Ptr::new(node);
    let count = typed_call!(
        dispatch::FAMILY,
        0x0043_b480,
        dispatch::scene::child_count(e, node.cast())
    );
    let mut shapes = Vec::new();
    for index in 0..u32::from(count) {
        let child = typed_call!(
            multibound::FAMILY,
            0x0045_bc00,
            multibound::getters::node_child(e, node, index)
        );
        if child != 0 && child != first && e.vcall(child, SLOT_AS_GEOMETRY, &args![]).u32() != 0 {
            shapes.push(child);
        }
    }
    shapes
}

fn prepare_regular_geometry(e: &mut Engine, block: Ptr<BGSDistantObjectBlock>, mesh: u32) {
    let target = move |e: &mut Engine| held(e, Ptr::new(mesh));
    let shader_property = shade_geometry(e, target);
    prepare_geometry_for_renderer(e, block, target, shader_property);
}

/// The first part of the mesh's preparation: its LOD property and its shader property's flags
/// and clone. Answers the shader property.
fn shade_geometry(e: &mut Engine, geometry: impl Fn(&mut Engine) -> u32 + Copy) -> u32 {
    let kind = e.call(ALPHA_PROPERTY_TYPE, &args![]).u32();
    let target = geometry(e);
    e.call(NI_AV_OBJECT_REMOVE_PROPERTY, &args![target, kind]);
    let property = create_lod_property(e);
    let target = geometry(e);
    e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![target, property]);
    let kind = e.call(SHADER_PROPERTY_TYPE, &args![]).i32();
    let target = geometry(e);
    let shader_property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, target, kind)
    );
    e.call(
        BS_SHADER_PROPERTY_SET_FLAG,
        &args![shader_property, SHADER_FLAG_22, 1u32],
    );
    e.call(
        BS_SHADER_PROPERTY_SET_FLAG,
        &args![shader_property, SHADER_FLAG_21, 0u32],
    );
    e.call(
        BS_SHADER_PROPERTY_SET_FLAG,
        &args![shader_property, 0u32, 0u32],
    );
    clone_shader_property(e, &geometry, shader_property)
}

// Typed from 006f6a90
pub fn prepare_stinger_subtree(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, object: u32) {
    if object == 0 {
        return;
    }
    if e.vcall(object, SLOT_AS_NODE, &args![]).u32() != 0 {
        let node = Ptr::new(e.vcall(object, SLOT_AS_NODE, &args![]).u32());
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
            typed_call!(FAMILY, 0x006f_6a90, prepare_stinger_subtree(e, this, child));
            index += 1;
        }
        return;
    }
    let geometry = e.vcall(object, SLOT_AS_GEOMETRY, &args![]).u32();
    let kind = e.call(SHADER_PROPERTY_TYPE, &args![]).i32();
    typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, geometry, kind)
    );
    let kind = e.call(SHADER_PROPERTY_TYPE, &args![]).i32();
    let shader_property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, geometry, kind)
    );
    let kind = e.call(ALPHA_PROPERTY_TYPE, &args![]).u32();
    e.call(NI_AV_OBJECT_REMOVE_PROPERTY, &args![geometry, kind]);
    let property = create_lod_property(e);
    e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![geometry, property]);
    e.call(
        BS_SHADER_PROPERTY_SET_FLAG,
        &args![shader_property, SHADER_FLAG_22, 1u32],
    );
    e.call(
        BS_SHADER_PROPERTY_SET_FLAG,
        &args![shader_property, SHADER_FLAG_37, 1u32],
    );
    let target = |_: &mut Engine| geometry;
    let shader_property = clone_shader_property(e, &target, shader_property);
    prepare_geometry_for_renderer(e, this, target, shader_property);
}

fn clone_shader_property(
    e: &mut Engine,
    geometry: &impl Fn(&mut Engine) -> u32,
    property: u32,
) -> u32 {
    let target = geometry(e);
    let clone = e
        .vcall(property, SLOT_CLONE_PROPERTY, &args![target, 0u32, 1u32])
        .u32();
    if clone != 0 {
        let target = geometry(e);
        e.call(
            NI_AV_OBJECT_REMOVE_PROPERTY,
            &args![target, SHADER_PROPERTY_KIND],
        );
        let target = geometry(e);
        e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![target, clone]);
        clone
    } else {
        property
    }
}

fn prepare_geometry_for_renderer(
    e: &mut Engine,
    block: Ptr<BGSDistantObjectBlock>,
    geometry: impl Fn(&mut Engine) -> u32 + Copy,
    property: u32,
) {
    set_shader_and_update(e, geometry, property);
    let terrain = e.get(block, BGSDistantObjectBlock::node);
    typed_call!(
        FAMILY,
        0x006f_ee90,
        super::terrain_node::update_block_visibility(e, terrain, 0)
    );
    finish_geometry(e, geometry, property);
}

/// The geometry's shader and its updates, before the visibility update.
fn set_shader_and_update(e: &mut Engine, geometry: impl Fn(&mut Engine) -> u32, property: u32) {
    let shader_id = e.call(SHADER_ID, &args![property]).u32();
    let shader = e
        .call(BS_SHADER_MANAGER_GET_SHADER, &args![shader_id])
        .u32();
    let target = Ptr::new(geometry(e));
    typed_call!(
        setup::FAMILY,
        0x0087_4460,
        setup::pass::set_operations(e, target, shader)
    );
    e.with_stack(UPDATE_DATA_SIZE, |e, update| {
        init_update_data(e, update.addr());
        let target = Ptr::new(geometry(e));
        typed_call!(
            scene::FAMILY,
            0x00a5_a040,
            scene::properties::update_properties(e, target)
        );
        let target = Ptr::new(geometry(e));
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, target, update.addr())
        );
    });
}

/// The part of the mesh's preparation after its visibility update: its geometry data's flags
/// and consistency, and the geometry handed to the renderer with its shader property's data.
fn finish_geometry(e: &mut Engine, geometry: impl Fn(&mut Engine) -> u32, property: u32) {
    for (setter, value) in [
        (GEOMETRY_DATA_SET_BYTE_38, 0u32),
        (GEOMETRY_SET_CONSISTENCY, SHADER_CONSISTENCY),
        (GEOMETRY_DATA_SET_BYTE_39, 1),
    ] {
        let target = geometry(e);
        let data = e.call(GEOMETRY_GET_DATA, &args![target]).u32();
        e.call(setter, &args![data, value]);
    }
    let target = Ptr::new(geometry(e));
    let owner = typed_call!(
        magic::FAMILY,
        0x0040_30b0,
        magic::alchemy_item::addiction_item(e, target)
    );
    let renderer = e.call(RENDERER, &args![]).u32();
    let target = geometry(e);
    let value = e
        .vcall(owner, SLOT_SHADER_OWNER_DATA, &args![target, property])
        .u32();
    let target = geometry(e);
    e.vcall(
        renderer,
        SLOT_PRECACHE_MESH,
        &args![target, 0u32, 0u32, value],
    );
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
        entry!(0x006f_5af0, detach(Ptr<BGSDistantObjectBlock>)),
        entry!(0x006f_5ca0, attach(Ptr<BGSDistantObjectBlock>)),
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
        entry!(
            0x006f_6270,
            queue_high_priority_load(Ptr<BGSDistantObjectBlock>, u32, u32, i16, i16)
        ),
        entry!(
            0x006f_6370,
            reload(Ptr<BGSDistantObjectBlock>, u32, u32, u32, u32)
        ),
        entry!(0x006f_6520, player_post_apocalypse(Ptr) -> u8),
        entry!(
            0x006f_6540,
            reload_high_priority(Ptr<BGSDistantObjectBlock>, u32, u32, u32, u32)
        ),
        entry!(0x006f_66e0, prepare(Ptr<BGSDistantObjectBlock>)),
        entry!(
            0x006f_6a90,
            prepare_stinger_subtree(Ptr<BGSDistantObjectBlock>, u32)
        ),
        entry!(
            0x006f_6d10,
            construct_load_task(
                Ptr<BGSDistantObjectBlockLoadTask>,
                Ptr<BGSDistantObjectBlock>,
                u32,
                u32,
                u32,
                u32,
                u8,
                u8,
                u8,
            ) -> Ptr
        ),
        entry!(
            0x006f_6fb0,
            delete_load_task(Ptr<BGSDistantObjectBlockLoadTask>, u32) -> Ptr
        ),
        entry!(
            0x006f_6fe0,
            destroy_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
        ),
        entry!(
            0x006f_7070,
            queue_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
        ),
        entry!(
            0x006f_71a0,
            cancel_load_task(Ptr<BGSDistantObjectBlockLoadTask>, u32, u32)
        ),
        entry!(
            0x006f_71e0,
            run_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
        ),
        entry!(0x006f_73b0, mark_for_detach(Ptr<BGSDistantObjectBlock>)),
        entry!(
            0x006f_73d0,
            finish_load_task(Ptr<BGSDistantObjectBlockLoadTask>)
        ),
        entry!(
            0x006f_74b0,
            load_task_description(Ptr<BGSDistantObjectBlockLoadTask>, u32, u32) -> bool
        ),
    ]
}
