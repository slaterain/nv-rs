use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Layout, Ptr};

use super::calls::{
    BYTE_AT_20, BYTE_AT_24, BYTE_AT_29, CELL_ALL_3D_FADING_IN, END_TEXTURE_MORPH,
    GEOMETRY_SET_SCALE, LOD_SHAPES_SEGMENTED_SITE, POINT2_SUBTRACT, PRINT_WARNING,
    SHAPE_DISABLE_SEGMENT, SHAPE_ENABLE_ALL_SEGMENTS, SHAPE_ENABLE_SEGMENT, TREES_CONSTRUCT,
    TREES_DESTRUCT, WORD_AT_24, WORLD_GET_CELL, WORLD_USES_PARENT,
};
use super::layout::*;
use super::{
    delete_terrain_allocation, object_block, runs, terrain_chunk, tree_block, with_heap_context,
    FAMILY,
};
use crate::culling::layout::NiPoint3;
use crate::native::{float_precision, to_float, Real};
use crate::{
    ai, ai_queries, animation, cell_refs, crt, dispatch, draw, forms, game_update, multibound,
    pathing, scene,
};

use crate::draw::layout::{BSSegmentedTriShape, Segment};

const NODE_NEW_LINE: u32 = 0x4c;
const UPDATE_TERRAIN_LINE: u32 = 0x11c;
const UPDATE_OBJECTS_LINE: u32 = 0x1ae;
const UPDATE_TREES_LINE: u32 = 0x1ed;
const QUADRANT_COUNT: u32 = 4;
const CHILD_SLOTS_SIZE: u32 = QUADRANT_COUNT * WORD_SIZE;
const CELL_COORDINATE_SHIFT: u32 = 12;
const DISTANCE_FRAME_SIZE: u32 = 0x18;
const SQUARE_CORNER_OFFSET: u32 = 0x10;
const MAX_TERRAIN_X: i32 = 40;
const MAX_TERRAIN_Y: i32 = 44;
const UNLOAD_TERRAIN: u32 = 1;
const UNLOAD_OBJECTS: u32 = 2;
const UNLOAD_TREES: u32 = 4;
const UNLOAD_ALL: u32 = UNLOAD_TERRAIN | UNLOAD_OBJECTS | UNLOAD_TREES;

const SOURCE_FILE: u32 = 0x0106_e4e0;
const MORPH_DISTANCE_WARNING: u32 = 0x0106_e440;
const UNITS_PER_CELL: u32 = 0x0101_7a10;
const HALF_CELL: u32 = 0x0101_6968;
const ONE_HALF_FLOAT: u32 = 0x0101_6248;
const FOUR: u32 = 0x0101_db80;
const ROOT_MORPH_START: u32 = 0x0102_efc4;
const TIMER_OBJECT: u32 = 0x011f_6394;
const SCENE_NODE_FLAG: u32 = 0x0054_67c0;
const TREE_LEVEL: u32 = 8;

fn child(e: &Engine, this: Ptr<BGSTerrainNode>, index: u32) -> Ptr<BGSTerrainNode> {
    Ptr::new(
        e.mem
            .u32(this.addr() + BGSTerrainNode::children.off + WORD_SIZE * index),
    )
}

fn set_child(e: &mut Engine, this: Ptr<BGSTerrainNode>, index: u32, node: Ptr<BGSTerrainNode>) {
    e.mem.set_u32(
        this.addr() + BGSTerrainNode::children.off + WORD_SIZE * index,
        node.addr(),
    );
}

fn setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    e.mem.f32(value)
}

fn setting_unsigned(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(setting))
    );
    e.mem.u32(value)
}

fn manager_world(e: &mut Engine, this: Ptr<BGSTerrainNode>) -> u32 {
    let manager = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, manager))
}

fn node_size(e: &Engine, this: Ptr<BGSTerrainNode>) -> f32 {
    let level = e.get(this, BGSTerrainNode::level) as f64;
    to_float(level * e.global::<f64>(UNITS_PER_CELL))
}

fn distance_to_square(e: &mut Engine, this: Ptr<BGSTerrainNode>, position: Ptr<NiPoint3>) -> f32 {
    e.with_stack(2 * POINT2_SIZE, |e, locals| {
        let point = locals.addr();
        let center = point + POINT2_SIZE;
        let position_x = e.get(position, NiPoint3::x);
        let position_y = e.get(position, NiPoint3::y);
        typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(
                e,
                Ptr::new(point),
                x87_quiet(position_x),
                x87_quiet(position_y)
            )
        );
        let center_point = this.at(BGSTerrainNode::center);
        let center_x = e.get(center_point, NiPoint3::x);
        let center_y = e.get(center_point, NiPoint3::y);
        typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(
                e,
                Ptr::new(center),
                x87_quiet(center_x),
                x87_quiet(center_y)
            )
        );
        let size = node_size(e, this);
        let (center_x, center_y) = (e.mem.f32(center), e.mem.f32(center + POINT2_Y));
        let (point_x, point_y) = (e.mem.f32(point), e.mem.f32(point + POINT2_Y));
        let distance = typed_call!(
            FAMILY,
            0x006f_e830,
            distance_from_square(e, this, center_x, center_y, size, point_x, point_y)
        );
        to_float(distance)
    })
}

fn new_chunk(e: &mut Engine, this: Ptr<BGSTerrainNode>) -> Ptr<BGSTerrainChunk> {
    let storage = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, BGSTerrainChunk::SIZE)
    )
    .addr();
    if storage == 0 {
        return Ptr::NULL;
    }
    let level = e.get(this, BGSTerrainNode::level);
    let x = e.get(this, BGSTerrainNode::base_x) as u16 as u32;
    let y = e.get(this, BGSTerrainNode::base_y) as u16 as u32;
    typed_call!(
        FAMILY,
        0x006f_a210,
        terrain_chunk::chunk_new(e, Ptr::new(storage), this, level, x, y)
    )
}

// Typed from 006fd210
/// BGSTerrainNode::BGSTerrainNode (Xbox PDB).
#[allow(clippy::too_many_arguments)]
pub fn constructor(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    manager: Ptr<BGSTerrainManager>,
    parent: Ptr<BGSTerrainNode>,
    x: u16,
    y: u16,
    level: u32,
    persistent: bool,
) -> Ptr<BGSTerrainNode> {
    let center = this.at(BGSTerrainNode::center);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, center));
    with_heap_context(e, HEAP_MANAGER, SOURCE_FILE, NODE_NEW_LINE, |e| {
        e.set(this, BGSTerrainNode::split, 1);
        e.set(this, BGSTerrainNode::chunk, Ptr::NULL);
        e.set(this, BGSTerrainNode::object_block, Ptr::NULL);
        e.set(this, BGSTerrainNode::tree_block, Ptr::NULL);
        e.set(this, BGSTerrainNode::manager, manager);
        e.set(this, BGSTerrainNode::parent, parent);
        e.set(this, BGSTerrainNode::level, level);
        e.set(this, BGSTerrainNode::base_x, x as i16);
        e.set(this, BGSTerrainNode::base_y, y as i16);
        for index in 0..QUADRANT_COUNT {
            set_child(e, this, index, Ptr::NULL);
        }
        let max_level = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, manager.cast())
        );
        e.set(
            this,
            BGSTerrainNode::has_geometry,
            u8::from(level <= max_level),
        );

        let units_per_cell: f64 = e.global(UNITS_PER_CELL);
        let one_half: f64 = e.global(ONE_HALF);
        let size = (level << CELL_COORDINATE_SHIFT) as f32;
        let cell_x = e.get(this, BGSTerrainNode::base_x) as f64;
        let cell_y = e.get(this, BGSTerrainNode::base_y) as f64;
        let center_x = to_float(cell_x * units_per_cell + f64::from(size) * one_half);
        let center_y = to_float(cell_y * units_per_cell + f64::from(size) * one_half);
        let base_x = to_float(cell_x * units_per_cell);
        let base_y = to_float(cell_y * units_per_cell);
        let radius = e.with_stack(3 * NiPoint3::SIZE, |e, locals| {
            let base = locals.addr();
            let built = base + NiPoint3::SIZE;
            let difference = base + 2 * NiPoint3::SIZE;
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, base, base_x, base_y, 0.0f32)
            );
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, built, center_x, center_y, 0.0f32)
            );
            for offset in POINT3_OFFSETS {
                let word = e.mem.u32(point + offset);
                e.mem.set_u32(center.addr() + offset, word);
            }
            let point = typed_call!(
                pathing::FAMILY,
                0x0043_9ef0,
                pathing::point::subtract(e, center, Ptr::new(difference), Ptr::new(base))
            );
            typed_call!(
                pathing::FAMILY,
                0x0045_7990,
                pathing::point::length(e, point)
            )
        });
        e.set(this, BGSTerrainNode::corner_radius, radius);
        e.set(this, BGSTerrainNode::persistent, u8::from(persistent));

        let min_level = typed_call!(
            pathing::FAMILY,
            0x0044_1110,
            pathing::location::world_space(e, manager.cast())
        );
        if level > min_level {
            let half_level = level >> 1;
            let cell_offset = crt::low_half(half_level);
            let mid_x = x.wrapping_add(cell_offset);
            let mid_y = y.wrapping_add(cell_offset);
            let mut child_flag = false;
            let keep = typed_call!(
                game_update::FAMILY,
                0x0040_8d60,
                game_update::readers::setting_byte(e, KEEP_LOW_DETAIL_TERRAIN)
            );
            if e.mem.u8(keep) != 0 {
                let max_level = typed_call!(
                    ai::FAMILY,
                    0x0096_11e0,
                    ai::actor_frame::word_at_18(e, manager.cast())
                );
                if half_level == max_level {
                    child_flag = true;
                }
            }
            let quarters = [(x, y), (x, mid_y), (mid_x, y), (mid_x, mid_y)];
            for (index, (child_x, child_y)) in (0..4).zip(quarters) {
                let storage = typed_call!(
                    crt::FAMILY,
                    0x0040_1000,
                    crt::crt_a::operator_new(e, BGSTerrainNode::SIZE)
                )
                .addr();
                let node = if storage == 0 {
                    Ptr::NULL
                } else {
                    typed_call!(
                        FAMILY,
                        0x006f_d210,
                        constructor(
                            e,
                            Ptr::new(storage),
                            manager,
                            this,
                            child_x,
                            child_y,
                            half_level,
                            child_flag
                        )
                    )
                };
                set_child(e, this, index, node);
            }
            for (index, position) in [(0, 1u32), (1, 3), (2, 2), (3, 4)] {
                let node = child(e, this, index);
                e.set(node, BGSTerrainNode::parent_position, position);
            }
            let multiplier = setting_float(e, SPLIT_DISTANCE_MULT);
            let radius = e.get(this, BGSTerrainNode::corner_radius);
            let split = f32::from_bits(x87_mul_store32(radius.to_bits(), multiplier.to_bits()));
            e.set(this, BGSTerrainNode::split_distance, split);
        } else {
            typed_call!(
                crt::FAMILY,
                0x0040_3d30,
                crt::mem::memset_wrapper(
                    e,
                    Ptr::new(this.addr() + BGSTerrainNode::children.off),
                    0i32,
                    CHILD_SLOTS_SIZE
                )
            );
            e.set(this, BGSTerrainNode::split_distance, 0.0);
        }

        if parent.is_null() {
            let start = x87_quiet(e.global::<f32>(ROOT_MORPH_START));
            let end = x87_quiet(e.global::<f32>(FLOAT_MAX));
            e.set(this, BGSTerrainNode::start_morph_distance, start);
            e.set(this, BGSTerrainNode::end_morph_distance, end);
            e.set(this, BGSTerrainNode::parent_position, 0);
        } else {
            let multiplier = setting_float(e, MORPH_START_DISTANCE_MULT);
            let parent_radius = e.get(parent, BGSTerrainNode::corner_radius);
            let start = f32::from_bits(x87_mul_store32(
                parent_radius.to_bits(),
                multiplier.to_bits(),
            ));
            e.set(this, BGSTerrainNode::start_morph_distance, start);
            let multiplier = setting_float(e, MORPH_END_DISTANCE_MULT);
            let parent_radius = e.get(parent, BGSTerrainNode::corner_radius);
            let end = f32::from_bits(x87_mul_store32(
                parent_radius.to_bits(),
                multiplier.to_bits(),
            ));
            e.set(this, BGSTerrainNode::end_morph_distance, end);
            // `FCOMPP` of start against end, `TEST AH,5` / `JP`: the warning
            // only when start < end (not when unordered).
            let start = e.get(this, BGSTerrainNode::start_morph_distance);
            let end = e.get(this, BGSTerrainNode::end_morph_distance);
            if start < end {
                e.call(PRINT_WARNING, &args![MORPH_DISTANCE_WARNING]);
            }
        }
        e.set(this, BGSTerrainNode::children_loaded, 0);
    });
    this
}

// Typed from 006fd750
/// BGSTerrainNode destructor body, called by the scalar deleting destructor.
pub fn destruct(e: &mut Engine, this: Ptr<BGSTerrainNode>) {
    typed_call!(FAMILY, 0x006f_d7b0, unload(e, this, 7));
    for index in 0..QUADRANT_COUNT {
        let node = child(e, this, index);
        if !node.is_null() {
            typed_call!(
                FAMILY,
                0x006f_ca40,
                super::terrain_manager::delete_root(e, node, 1)
            );
        }
    }
}

// Typed from 006fd7b0
pub fn unload(e: &mut Engine, this: Ptr<BGSTerrainNode>, flags: u32) {
    if e.get(this, BGSTerrainNode::has_geometry) != 0
        && !e.get(this, BGSTerrainNode::chunk).is_null()
        && flags & UNLOAD_TERRAIN != 0
    {
        let keep = e.get(this, BGSTerrainNode::persistent) != 0
            && e.get(this, BGSTerrainNode::manager).addr()
                == typed_call!(FAMILY, 0x006f_d8e0, active_manager(e)).addr()
            && flags != UNLOAD_ALL;
        if keep {
            let chunk = e.get(this, BGSTerrainNode::chunk);
            typed_call!(FAMILY, 0x006f_b6e0, terrain_chunk::hide_geometry(e, chunk));
        } else {
            let chunk = e.get(this, BGSTerrainNode::chunk);
            if !chunk.is_null() {
                typed_call!(FAMILY, 0x006f_d8f0, delete_chunk(e, chunk, 1));
            }
            e.set(this, BGSTerrainNode::chunk, Ptr::NULL);
        }
    }
    let block = e.get(this, BGSTerrainNode::object_block);
    if !block.is_null() && flags & UNLOAD_OBJECTS != 0 {
        typed_call!(FAMILY, 0x006f_d920, delete_object_block(e, block, 1));
        e.set(this, BGSTerrainNode::object_block, Ptr::NULL);
    }
    let trees = e.get(this, BGSTerrainNode::tree_block);
    if !trees.is_null() && flags & UNLOAD_TREES != 0 {
        typed_call!(FAMILY, 0x006f_d950, delete_tree_block(e, trees, 1));
        e.set(this, BGSTerrainNode::tree_block, Ptr::NULL);
    }
    let parent = e.get(this, BGSTerrainNode::parent);
    if !parent.is_null() {
        e.set(parent, BGSTerrainNode::children_loaded, 0);
    }
}

// Typed from 006fd8e0
pub fn active_manager(e: &mut Engine) -> Ptr<BGSTerrainManager> {
    Ptr::new(e.global(ACTIVE_MANAGER))
}

// Typed from 006fd8f0
/// BGSTerrainChunk scalar deleting destructor.
pub fn delete_chunk(
    e: &mut Engine,
    this: Ptr<BGSTerrainChunk>,
    flags: u32,
) -> Ptr<BGSTerrainChunk> {
    typed_call!(FAMILY, 0x006f_a420, terrain_chunk::chunk_drop(e, this));
    if flags & DELETE_STORAGE != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006fd920
/// BGSDistantObjectBlock scalar deleting destructor.
pub fn delete_object_block(
    e: &mut Engine,
    this: Ptr<BGSDistantObjectBlock>,
    flags: u32,
) -> Ptr<BGSDistantObjectBlock> {
    typed_call!(
        pathing::FAMILY,
        0x006f_5370,
        pathing::virtual_node::distant_block_dtor(e, this.cast())
    );
    if flags & DELETE_STORAGE != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006fd950
/// BGSDistantTreeBlock scalar deleting destructor.
pub fn delete_tree_block(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlock>,
    flags: u32,
) -> Ptr<BGSDistantTreeBlock> {
    e.call(TREES_DESTRUCT, &args![this]);
    if flags & DELETE_STORAGE != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006fd980
pub fn unload_subtree(e: &mut Engine, this: Ptr<BGSTerrainNode>, flags: u32) {
    if !e.get(this, BGSTerrainNode::chunk).is_null()
        || !e.get(this, BGSTerrainNode::object_block).is_null()
    {
        typed_call!(FAMILY, 0x006f_d7b0, unload(e, this, flags));
    }
    for index in 0..QUADRANT_COUNT {
        let node = child(e, this, index);
        if !node.is_null() {
            typed_call!(FAMILY, 0x006f_d980, unload_subtree(e, node, flags));
        }
    }
    e.set(this, BGSTerrainNode::children_loaded, 0);
    if flags & UNLOAD_TREES != 0 {
        let manager = e.get(this, BGSTerrainNode::manager);
        let root = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, manager));
        if this.addr() == root {
            typed_call!(FAMILY, 0x006f_83f0, tree_block::release_static_data(e));
        }
    }
}

// Typed from 006fda10
pub fn delete_persistent_chunks(e: &mut Engine, this: Ptr<BGSTerrainNode>) {
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if !chunk.is_null() && e.get(this, BGSTerrainNode::persistent) != 0 {
        typed_call!(FAMILY, 0x006f_d8f0, delete_chunk(e, chunk, 1));
        e.set(this, BGSTerrainNode::chunk, Ptr::NULL);
    }
    for index in 0..QUADRANT_COUNT {
        let node = child(e, this, index);
        if !node.is_null() {
            typed_call!(FAMILY, 0x006f_da10, delete_persistent_chunks(e, node));
        }
    }
}

// Typed from 006fdaa0
/// BGSTerrainNode::UpdateTerrain (Xbox PDB).
pub fn update_terrain(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
    update_water: bool,
) {
    with_heap_context(e, HEAP_CHUNK, SOURCE_FILE, UPDATE_TERRAIN_LINE, |e| {
        let manager = e.get(this, BGSTerrainNode::manager);
        let max_level = typed_call!(
            ai::FAMILY,
            0x0096_11e0,
            ai::actor_frame::word_at_18(e, manager.cast())
        );
        let above_max = max_level < e.get(this, BGSTerrainNode::level);
        let in_split_range = typed_call!(FAMILY, 0x006f_e550, should_split(e, this, position));
        if in_split_range
            && typed_call!(
                FAMILY,
                0x006f_b150,
                terrain_chunk::node_is_persistent(e, this)
            ) != 0
        {
            let chunk = e.get(this, BGSTerrainNode::chunk);
            if !chunk.is_null() && !e.call(BYTE_AT_29, &args![chunk]).bool() {
                let chunk = e.get(this, BGSTerrainNode::chunk);
                typed_call!(FAMILY, 0x006f_acb0, terrain_chunk::attach(e, chunk));
            }
        }
        if above_max || in_split_range {
            e.set(this, BGSTerrainNode::split, 1);
            if typed_call!(
                FAMILY,
                0x006f_b150,
                terrain_chunk::node_is_persistent(e, this)
            ) != 0
                && e.get(this, BGSTerrainNode::chunk).is_null()
            {
                let chunk = new_chunk(e, this);
                e.set(this, BGSTerrainNode::chunk, chunk);
            }
            for index in 0..QUADRANT_COUNT {
                let node = child(e, this, index);
                if !node.is_null() {
                    typed_call!(
                        FAMILY,
                        0x006f_daa0,
                        update_terrain(e, node, position, update_water)
                    );
                }
            }
            if !e.get(this, BGSTerrainNode::chunk).is_null()
                && typed_call!(FAMILY, 0x006f_e920, children_ready(e, this, true))
            {
                for index in 0..QUADRANT_COUNT {
                    let node = child(e, this, index);
                    let chunk = e.get(node, BGSTerrainNode::chunk);
                    if !chunk.is_null()
                        && typed_call!(
                            ai::FAMILY,
                            0x0097_4d90,
                            ai::movement::byte_at_28(e, chunk.cast())
                        ) != 0
                    {
                        let node = child(e, this, index);
                        typed_call!(FAMILY, 0x006f_f2c0, start_texture_morph(e, node));
                    }
                }
                typed_call!(FAMILY, 0x006f_d7b0, unload(e, this, 1));
            }
            if typed_call!(FAMILY, 0x006f_e920, children_ready(e, this, true)) {
                e.set(this, BGSTerrainNode::children_loaded, 1);
            }
        } else if e.get(this, BGSTerrainNode::has_geometry) != 0 {
            let chunk = e.get(this, BGSTerrainNode::chunk);
            let pending = if chunk.is_null() {
                0
            } else {
                typed_call!(
                    ai_queries::FAMILY,
                    0x007f_a950,
                    ai_queries::queries::held_package(e, chunk.addr())
                )
            };
            e.set(this, BGSTerrainNode::split, 0);
            if e.get(this, BGSTerrainNode::chunk).is_null() {
                let chunk = new_chunk(e, this);
                e.set(this, BGSTerrainNode::chunk, chunk);
            } else {
                refresh_chunk(e, this);
            }
            let chunk = e.get(this, BGSTerrainNode::chunk);
            if e.call(BYTE_AT_29, &args![chunk]).bool()
                && e.get(this, BGSTerrainNode::children_loaded) != 0
            {
                for index in 0..QUADRANT_COUNT {
                    let node = child(e, this, index);
                    if !node.is_null() {
                        typed_call!(FAMILY, 0x006f_d980, unload_subtree(e, node, 1));
                    }
                }
                e.set(this, BGSTerrainNode::children_loaded, 0);
            }
            if pending != 0 {
                let world = manager_world(e, this);
                let tes = e.global::<u32>(TES);
                if world
                    != typed_call!(
                        multibound::FAMILY,
                        0x004f_d3e0,
                        multibound::getters::world_space(e, Ptr::new(tes))
                    )
                {
                    let tes = e.global::<u32>(TES);
                    let current = typed_call!(
                        multibound::FAMILY,
                        0x004f_d3e0,
                        multibound::getters::world_space(e, Ptr::new(tes))
                    );
                    if e.call(WORLD_USES_PARENT, &args![current, 1u32]).bool()
                        && !e.call(WORLD_USES_PARENT, &args![current, 0u32]).bool()
                        && typed_call!(FAMILY, 0x006f_ede0, intersects_loaded_grid(e, this))
                    {
                        typed_call!(
                            scene::FAMILY,
                            0x0045_0f90,
                            scene::trees::set_app_culled(e, Ptr::new(pending), 1u8)
                        );
                    }
                }
            }
            if update_water && !e.get(this, BGSTerrainNode::chunk).is_null() {
                let chunk = e.get(this, BGSTerrainNode::chunk);
                let first = typed_call!(
                    scene::FAMILY,
                    0x0055_85e0,
                    scene::frame::held_at_8(e, chunk.cast())
                );
                let chunk = e.get(this, BGSTerrainNode::chunk);
                let second = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b230,
                    dispatch::scene::first_controller(e, chunk.cast())
                )
                .addr();
                for object in [first, second] {
                    if object != 0 {
                        let shape = e.vcall(object, SLOT_AS_SEGMENTED_TRI_SHAPE, &args![]).ptr();
                        typed_call!(
                            FAMILY,
                            0x006f_f0d0,
                            update_water_visibility(e, this, shape, 0)
                        );
                    }
                }
            }
        }
    });
}

fn refresh_chunk(e: &mut Engine, this: Ptr<BGSTerrainNode>) {
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if typed_call!(
        ai::FAMILY,
        0x0097_4d90,
        ai::movement::byte_at_28(e, chunk.cast())
    ) != 0
        && e.call(BYTE_AT_29, &args![chunk]).bool()
        && typed_call!(
            FAMILY,
            0x006f_b150,
            terrain_chunk::node_is_persistent(e, this)
        ) != 0
    {
        let chunk = e.get(this, BGSTerrainNode::chunk);
        typed_call!(FAMILY, 0x006f_b760, terrain_chunk::show_geometry(e, chunk));
    }
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if typed_call!(
        ai::FAMILY,
        0x0097_4d90,
        ai::movement::byte_at_28(e, chunk.cast())
    ) == 0
        || e.call(BYTE_AT_29, &args![chunk]).bool()
    {
        return;
    }
    let parent = e.get(this, BGSTerrainNode::parent);
    if !parent.is_null() && !typed_call!(FAMILY, 0x006f_e920, children_ready(e, parent, true)) {
        return;
    }
    let chunk = e.get(this, BGSTerrainNode::chunk);
    typed_call!(FAMILY, 0x006f_acb0, terrain_chunk::attach(e, chunk));
    let level = e.get(this, BGSTerrainNode::level) as f64;
    let level_quarter = x87_div(level, e.global::<f64>(FOUR));
    let scale = setting_float(e, DETAIL_TEXTURE_SCALE);
    let value = to_float(x87_mul(x87_load32(scale.to_bits()), level_quarter));
    let chunk = e.get(this, BGSTerrainNode::chunk);
    let geometry = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, chunk.cast())
    );
    e.call(GEOMETRY_SET_SCALE, &args![geometry, x87_quiet(value)]);
    let manager = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this));
    let root = typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(manager))
    );
    e.call(SCENE_NODE_FLAG, &args![root, 0u32]);
    e.vcall(root, SLOT_UPDATE_WORLD_BOUND, &args![]);
    e.call(SCENE_NODE_FLAG, &args![root, 1u32]);
}

// Typed from 006fdfc0
pub fn update_object_blocks(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
    update_blocks: bool,
) {
    with_heap_context(e, HEAP_OBJECTS, SOURCE_FILE, UPDATE_OBJECTS_LINE, |e| {
        let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        let manager = e.get(this, BGSTerrainNode::manager);
        let block_level = e.call(WORD_AT_24, &args![manager]).u32();
        if level == block_level {
            if typed_call!(FAMILY, 0x006f_e620, within_object_range(e, this, position)) {
                let low = typed_call!(
                    FAMILY,
                    0x006f_e6d0,
                    within_low_object_range(e, this, position)
                );
                let block = e.get(this, BGSTerrainNode::object_block);
                if block.is_null() {
                    let storage = typed_call!(
                        crt::FAMILY,
                        0x0040_1000,
                        crt::crt_a::operator_new(e, BGSDistantObjectBlock::SIZE)
                    )
                    .addr();
                    let block = if storage == 0 {
                        Ptr::NULL
                    } else {
                        let level = e.get(this, BGSTerrainNode::level);
                        let x = e.get(this, BGSTerrainNode::base_x) as u16 as u32;
                        let y = e.get(this, BGSTerrainNode::base_y) as u16 as u32;
                        typed_call!(
                            pathing::FAMILY,
                            0x006f_5160,
                            pathing::virtual_node::distant_block_new(
                                e,
                                Ptr::new(storage),
                                this.cast(),
                                level,
                                x,
                                y,
                                u8::from(low)
                            )
                        )
                        .cast()
                    };
                    e.set(this, BGSTerrainNode::object_block, block);
                } else if typed_call!(FAMILY, 0x006f_e280, block_mesh(e, block, false)) != 0 {
                    let block = e.get(this, BGSTerrainNode::object_block);
                    if e.call(BYTE_AT_20, &args![block]).bool() {
                        typed_call!(FAMILY, 0x006f_5ca0, object_block::attach(e, block));
                    }
                    if update_blocks {
                        typed_call!(FAMILY, 0x006f_ee90, update_block_visibility(e, this, 0));
                    }
                }
                let block = e.get(this, BGSTerrainNode::object_block);
                if !block.is_null() {
                    let level = e.get(this, BGSTerrainNode::level);
                    let x = e.get(this, BGSTerrainNode::base_x) as u16 as u32;
                    let y = e.get(this, BGSTerrainNode::base_y) as u16 as u32;
                    if (typed_call!(FAMILY, 0x006f_6070, object_block::high_priority(e, block))
                        != 0)
                        && low
                    {
                        let world = manager_world(e, this);
                        typed_call!(
                            FAMILY,
                            0x006f_6370,
                            object_block::reload(e, block, world, level, x, y)
                        );
                    } else if typed_call!(
                        FAMILY,
                        0x006f_6070,
                        object_block::high_priority(e, block)
                    ) == 0
                        && !low
                    {
                        let world = manager_world(e, this);
                        typed_call!(
                            FAMILY,
                            0x006f_6540,
                            object_block::reload_high_priority(e, block, world, level, x, y)
                        );
                    }
                }
                let block = e.get(this, BGSTerrainNode::object_block);
                if e.call(BYTE_AT_24, &args![block]).bool() {
                    typed_call!(FAMILY, 0x006f_5af0, object_block::detach(e, block));
                }
            } else {
                let block = e.get(this, BGSTerrainNode::object_block);
                if !block.is_null() {
                    typed_call!(FAMILY, 0x006f_d920, delete_object_block(e, block, 1));
                    e.set(this, BGSTerrainNode::object_block, Ptr::NULL);
                }
            }
        } else {
            let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            let block_level = e.call(WORD_AT_24, &args![manager]).u32();
            if level > block_level {
                for index in 0..QUADRANT_COUNT {
                    let node = child(e, this, index);
                    if !node.is_null() {
                        typed_call!(
                            FAMILY,
                            0x006f_dfc0,
                            update_object_blocks(e, node, position, update_blocks)
                        );
                    }
                }
            }
        }
    });
}

// Typed from 006fe280
pub fn block_mesh(e: &mut Engine, this: Ptr<BGSDistantObjectBlock>, use_empty: bool) -> u32 {
    if use_empty {
        e.with_stack(WORD_SIZE, |e, local| {
            let pointer = typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, local, Ptr::NULL)
            )
            .addr();
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, local)
            );
            object
        })
    } else {
        typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, this.addr() + BGSTerrainNode::level.off)
        )
    }
}

// Typed from 006fe330
/// BGSTerrainNode::UpdateTrees (Xbox PDB).
pub fn update_trees(e: &mut Engine, this: Ptr<BGSTerrainNode>, position: Ptr<NiPoint3>) {
    with_heap_context(e, HEAP_TREES, SOURCE_FILE, UPDATE_TREES_LINE, |e| {
        let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        if level == typed_call!(FAMILY, 0x006f_e510, tree_level(e)) {
            if typed_call!(FAMILY, 0x006f_e540, tree_static_data_loaded(e)) == 0 {
                let world = manager_world(e, this);
                typed_call!(
                    FAMILY,
                    0x006f_77a0,
                    tree_block::allocate_static_data(e, world)
                );
            }
            if typed_call!(FAMILY, 0x006f_e780, within_tree_range(e, this, position)) {
                let trees = e.get(this, BGSTerrainNode::tree_block);
                if trees.is_null() {
                    let storage = typed_call!(
                        crt::FAMILY,
                        0x0040_1000,
                        crt::crt_a::operator_new(e, BGSDistantTreeBlock::SIZE)
                    )
                    .addr();
                    let trees = if storage == 0 {
                        Ptr::NULL
                    } else {
                        let level = e.get(this, BGSTerrainNode::level);
                        let x = e.get(this, BGSTerrainNode::base_x) as u16 as u32;
                        let y = e.get(this, BGSTerrainNode::base_y) as u16 as u32;
                        e.call(TREES_CONSTRUCT, &args![storage, this, level, x, y])
                            .ptr()
                    };
                    e.set(this, BGSTerrainNode::tree_block, trees);
                } else if typed_call!(FAMILY, 0x006f_e520, tree_loaded(e, trees)) != 0 {
                    typed_call!(FAMILY, 0x006f_8c40, tree_block::attach_tree_block(e, trees));
                    let trees = e.get(this, BGSTerrainNode::tree_block);
                    typed_call!(
                        FAMILY,
                        0x006f_91a0,
                        tree_block::update_shader_properties(e, trees)
                    );
                }
            } else {
                let trees = e.get(this, BGSTerrainNode::tree_block);
                if !trees.is_null() {
                    typed_call!(FAMILY, 0x006f_d950, delete_tree_block(e, trees, 1));
                    e.set(this, BGSTerrainNode::tree_block, Ptr::NULL);
                }
            }
        } else {
            let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            if level > typed_call!(FAMILY, 0x006f_e510, tree_level(e)) {
                for index in 0..QUADRANT_COUNT {
                    let node = child(e, this, index);
                    if !node.is_null() {
                        typed_call!(FAMILY, 0x006f_e330, update_trees(e, node, position));
                    }
                }
            }
        }
    });
}

// Typed from 006fe510
pub fn tree_level(_e: &mut Engine) -> u32 {
    TREE_LEVEL
}

// Typed from 006fe520
pub fn tree_loaded(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) -> u8 {
    e.get(this, BGSDistantTreeBlock::loaded)
}

// Typed from 006fe540
pub fn tree_static_data_loaded(e: &mut Engine) -> u8 {
    e.global::<u8>(TREE_STATIC_DATA_LOADED)
}

// Typed from 006fe550
pub fn should_split(e: &mut Engine, this: Ptr<BGSTerrainNode>, position: Ptr<NiPoint3>) -> bool {
    let manager = e.get(this, BGSTerrainNode::manager);
    let min_level = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, manager.cast())
    );
    if e.get(this, BGSTerrainNode::level) == min_level {
        return false;
    }
    if typed_call!(FAMILY, 0x006f_ede0, intersects_loaded_grid(e, this)) {
        return true;
    }
    let distance = distance_to_square(e, this, position);
    // `FCOMPP` of the split distance against the distance, `TEST AH,41h`:
    // true only when greater (not when unordered).
    let split = e.get(this, BGSTerrainNode::split_distance);
    split > distance
}

fn setting_above_distance(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
    setting: u32,
) -> bool {
    let distance = distance_to_square(e, this, position);
    let limit = setting_float(e, setting);
    limit > distance
}

// Typed from 006fe620
pub fn within_object_range(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> bool {
    setting_above_distance(e, this, position, BLOCK_LOAD_DISTANCE)
}

// Typed from 006fe6d0
pub fn within_low_object_range(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> bool {
    setting_above_distance(e, this, position, BLOCK_LOAD_DISTANCE_LOW)
}

// Typed from 006fe780
pub fn within_tree_range(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> bool {
    setting_above_distance(e, this, position, TREE_LOAD_DISTANCE)
}

// Typed from 006fe830
/// Distance to the nearest point of the square in the XY plane. The receiver is unused.
pub fn distance_from_square(
    e: &mut Engine,
    _node: Ptr<BGSTerrainNode>,
    center_x: f32,
    center_y: f32,
    size: f32,
    point_x: f32,
    point_y: f32,
) -> f64 {
    let one_half: f64 = e.global(ONE_HALF);
    let size = x87_quiet(size);
    let half = to_float(f64::from(size) * one_half);
    let (corner_x, corner_y) = e.with_stack(DISTANCE_FRAME_SIZE, |e, locals| {
        let center = locals.addr();
        let halves = center + POINT2_SIZE;
        let corner = center + SQUARE_CORNER_OFFSET;
        e.mem.set_f32(center, center_x);
        e.mem.set_f32(center + POINT2_Y, center_y);
        let other = typed_call!(
            dispatch::FAMILY,
            0x0045_2dc0,
            dispatch::math::point2_new(e, Ptr::new(halves), x87_quiet(half), x87_quiet(half))
        )
        .addr();
        e.call(POINT2_SUBTRACT, &args![center, corner, other]);
        (e.mem.f32(corner), e.mem.f32(corner + POINT2_Y))
    });
    let along = |corner: f32, point: f32| -> f32 {
        let (corner, point) = (x87_load32(corner.to_bits()), x87_m32(point.to_bits()));
        // `TEST AH,5` / `JP`: corner >= point, or unordered.
        if corner.partial_cmp(&point) != Some(std::cmp::Ordering::Less) {
            to_float(x87_sub(corner, point))
        } else {
            let far = x87_add(corner, f64::from(size));
            // `TEST AH,41h`: only when the point is strictly beyond.
            if point > far {
                to_float(x87_sub(point, far))
            } else {
                0.0
            }
        }
    };
    let dx = along(corner_x, point_x);
    let dy = along(corner_y, point_y);

    let (dx, dy) = (x87_load32(dx.to_bits()), x87_load32(dy.to_bits()));
    let sum = to_float(x87_add(x87_mul(dx, dx), x87_mul(dy, dy)));
    typed_call!(
        pathing::FAMILY,
        0x0040_19d0,
        pathing::point::root_rounded(e, x87_quiet(sum))
    ) as f64
}

// Typed from 006fe920
pub fn children_ready(e: &mut Engine, this: Ptr<BGSTerrainNode>, flag: bool) -> bool {
    let manager = e.get(this, BGSTerrainNode::manager);
    let min_level = typed_call!(
        pathing::FAMILY,
        0x0044_1110,
        pathing::location::world_space(e, manager.cast())
    );
    if e.get(this, BGSTerrainNode::level) == min_level {
        return false;
    }
    let mut ready = true;
    for index in 0..QUADRANT_COUNT {
        let node = child(e, this, index);
        if !typed_call!(FAMILY, 0x006f_ea10, node_ready(e, node, flag)) {
            ready = false;
            break;
        }
    }
    let x = typed_call!(
        forms::FAMILY,
        0x004a_8ae0,
        forms::actor_base_data::fatigue(e, this.addr())
    ) as i16 as i32;
    if x > MAX_TERRAIN_X {
        return true;
    }
    let x = typed_call!(
        forms::FAMILY,
        0x004a_8ae0,
        forms::actor_base_data::fatigue(e, this.addr())
    ) as i16 as i32;
    if x < -MAX_TERRAIN_X {
        return true;
    }
    let y = typed_call!(
        forms::FAMILY,
        0x0047_d3f0,
        forms::actor_base_data::bartergold(e, this.addr())
    ) as i16 as i32;
    if y > MAX_TERRAIN_Y {
        return true;
    }
    let y = typed_call!(
        forms::FAMILY,
        0x0047_d3f0,
        forms::actor_base_data::bartergold(e, this.addr())
    ) as i16 as i32;
    if y < -MAX_TERRAIN_Y {
        return true;
    }
    ready
}

// Typed from 006fea10
pub fn node_ready(e: &mut Engine, this: Ptr<BGSTerrainNode>, flag: bool) -> bool {
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if !chunk.is_null() && e.call(BYTE_AT_29, &args![chunk]).bool() {
        return true;
    }
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if !chunk.is_null()
        && typed_call!(
            ai::FAMILY,
            0x0097_4d90,
            ai::movement::byte_at_28(e, chunk.cast())
        ) != 0
    {
        return true;
    }
    typed_call!(FAMILY, 0x006f_e920, children_ready(e, this, flag))
}

// Typed from 006fea70
/// The terrain morph traversal used by the manager each frame.
pub fn update_morphs(e: &mut Engine, this: Ptr<BGSTerrainNode>, position: Ptr<NiPoint3>) {
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if !chunk.is_null()
        && typed_call!(
            ai::FAMILY,
            0x0097_4d90,
            ai::movement::byte_at_28(e, chunk.cast())
        ) != 0
    {
        let factor = typed_call!(FAMILY, 0x006f_eb20, morph_factor(e, this, position));
        let chunk = e.get(this, BGSTerrainNode::chunk);
        typed_call!(
            FAMILY,
            0x006f_aa90,
            runs::set_morph_factor(e, chunk, factor)
        );
        if e.get(this, BGSTerrainNode::texture_fading) != 0 {
            typed_call!(FAMILY, 0x006f_f3f0, advance_texture_morph(e, this));
        }
        if typed_call!(
            FAMILY,
            0x006f_b150,
            terrain_chunk::node_is_persistent(e, this)
        ) == 0
            && e.get(this, BGSTerrainNode::split) != 0
        {
            return;
        }
    }
    if !child(e, this, 0).is_null() {
        for index in 0..QUADRANT_COUNT {
            let node = child(e, this, index);
            typed_call!(FAMILY, 0x006f_ea70, update_morphs(e, node, position));
        }
    }
}

// Typed from 006feb20
pub fn morph_factor(e: &mut Engine, this: Ptr<BGSTerrainNode>, position: Ptr<NiPoint3>) -> f32 {
    let distance = distance_to_square(e, this, position);
    let end = e.get(this, BGSTerrainNode::end_morph_distance);
    // `TEST AH,41h`: 1 only when end > distance.
    if end > distance {
        return 1.0;
    }
    let start = e.get(this, BGSTerrainNode::start_morph_distance);
    // `TEST AH,5` / `JP`: 0 only when start < distance.
    if start < distance {
        return 0.0;
    }
    if start != end
        && [distance, start, end]
            .into_iter()
            .all(|value| value.abs() <= f32::MAX * 0.5)
    {
        if float_precision() {
            return interpolate_morph::<f32>(distance, start, end);
        }
        return interpolate_morph::<f64>(distance, start, end);
    }
    // The x87 keeps a wider exponent and propagates the operand NaN payload.
    let distance = x87_load32(distance.to_bits());
    let start = x87_load32(start.to_bits());
    let end = x87_m32(end.to_bits());
    to_float(x87_sub(
        1.0,
        x87_div(x87_sub(distance, end), x87_sub(start, end)),
    ))
}

fn interpolate_morph<R: Real>(distance: f32, start: f32, end: f32) -> f32 {
    let (distance, start, end) = (
        R::load(distance.to_bits()),
        R::load(start.to_bits()),
        R::load(end.to_bits()),
    );
    f32::from_bits((R::ONE - (distance - end) / (start - end)).store())
}

// Typed from 006fec00
pub fn contains_position(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> bool {
    let level = e.get(this, BGSTerrainNode::level) as f64;
    let half = f64::from(to_float(level * e.global::<f64>(HALF_CELL)));
    let center = this.at(BGSTerrainNode::center);
    for (point_offset, center_field) in [(4, NiPoint3::y), (0, NiPoint3::x)] {
        let point = e.mem.f32(position.addr() + point_offset) as f64;
        let offset = to_float(point - f64::from(e.get(center, center_field)));
        let distance = typed_call!(
            pathing::FAMILY,
            0x0040_8840,
            pathing::point::abs(e, x87_quiet(offset))
        ) as f64;
        // `TEST AH,5` / `JP`: outside only when half < distance.
        if half < distance {
            return false;
        }
    }
    true
}

// Typed from 006fec90
pub fn find_chunk(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> Ptr<BGSTerrainChunk> {
    let mut found = Ptr::NULL;
    if typed_call!(FAMILY, 0x006f_ec00, contains_position(e, this, position)) {
        let chunk = e.get(this, BGSTerrainNode::chunk);
        if !chunk.is_null()
            && typed_call!(
                ai::FAMILY,
                0x0097_4d90,
                ai::movement::byte_at_28(e, chunk.cast())
            ) != 0
            && e.get(this, BGSTerrainNode::split) == 0
        {
            found = e.get(this, BGSTerrainNode::chunk);
        } else if !child(e, this, 0).is_null() {
            for index in 0..QUADRANT_COUNT {
                let node = child(e, this, index);
                found = typed_call!(FAMILY, 0x006f_ec90, find_chunk(e, node, position));
                if !found.is_null() {
                    break;
                }
            }
        }
    }
    found
}

// Typed from 006fed30
pub fn find_tree_block(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    position: Ptr<NiPoint3>,
) -> Ptr<BGSDistantTreeBlock> {
    let mut found = Ptr::NULL;
    if typed_call!(FAMILY, 0x006f_ec00, contains_position(e, this, position)) {
        let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
        if level == typed_call!(FAMILY, 0x006f_e510, tree_level(e))
            && !e.get(this, BGSTerrainNode::tree_block).is_null()
        {
            found = e.get(this, BGSTerrainNode::tree_block);
        } else {
            let level = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
            if level > typed_call!(FAMILY, 0x006f_e510, tree_level(e))
                && !child(e, this, 0).is_null()
            {
                for index in 0..QUADRANT_COUNT {
                    let node = child(e, this, index);
                    found = typed_call!(FAMILY, 0x006f_ed30, find_tree_block(e, node, position));
                    if !found.is_null() {
                        break;
                    }
                }
            }
        }
    }
    found
}

// Typed from 006fede0
/// BGSTerrainNode::CheckIntersectsLoadedRange (Xbox PDB).
pub fn intersects_loaded_grid(e: &mut Engine, this: Ptr<BGSTerrainNode>) -> bool {
    let tes = e.global::<u32>(TES);
    let cell_x = e.call(WORD_AT_24, &args![tes]).u32();
    let grids = setting_unsigned(e, GRIDS_TO_LOAD);
    let start_x = cell_x.wrapping_sub(grids >> 1) as i32;
    let tes = e.global::<u32>(TES);
    let cell_y = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, tes));
    let grids = setting_unsigned(e, GRIDS_TO_LOAD);
    let start_y = cell_y.wrapping_sub(grids >> 1) as i32;
    let level = e.get(this, BGSTerrainNode::level) as i32;
    let x = e.get(this, BGSTerrainNode::base_x) as i32;
    let y = e.get(this, BGSTerrainNode::base_y) as i32;
    let grids = setting_unsigned(e, GRIDS_TO_LOAD) as i32;
    if start_x.wrapping_add(grids) < x || start_x > x.wrapping_add(level) {
        return false;
    }
    let grids = setting_unsigned(e, GRIDS_TO_LOAD) as i32;
    !(start_y.wrapping_add(grids) < y || start_y > y.wrapping_add(level))
}

fn update_segments(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    shape: Ptr,
    world: u32,
    fading_check: Option<u32>,
) {
    let mut row = 0u32;
    while row < e.get(this, BGSTerrainNode::level) {
        let mut column = 0u32;
        while column < e.get(this, BGSTerrainNode::level) {
            let level = e.get(this, BGSTerrainNode::level);
            let index = level.wrapping_mul(row).wrapping_add(column);
            let segments = typed_call!(
                FAMILY,
                0x006f_bfe0,
                terrain_chunk::num_segments(e, shape.cast())
            );
            if index < segments {
                let x = (e.get(this, BGSTerrainNode::base_x) as i32).wrapping_add(row as i32);
                let y = (e.get(this, BGSTerrainNode::base_y) as i32).wrapping_add(column as i32);
                let cell = e.call(WORLD_GET_CELL, &args![world, x, y]).u32();
                let disable = if !typed_call!(
                    FAMILY,
                    0x006f_f0a0,
                    segment_is_empty(e, shape, index as i32)
                ) {
                    let tes = e.global::<u32>(TES);
                    typed_call!(
                        cell_refs::FAMILY,
                        0x0045_11e0,
                        cell_refs::attach::is_cell_loaded(e, tes, cell, 1u8)
                    ) && fading_check.map_or(true, |check| e.call(check, &args![cell]).bool())
                } else {
                    false
                };
                if disable {
                    e.call(SHAPE_DISABLE_SEGMENT, &args![shape, index]);
                } else {
                    e.call(SHAPE_ENABLE_SEGMENT, &args![shape, index]);
                }
            }
            column += 1;
        }
        row += 1;
    }
    typed_call!(
        draw::FAMILY,
        0x00a8_7040,
        draw::shapes::merge_enabled_segments(e, shape.cast())
    );
}

// Typed from 006fee90
/// BGSTerrainNode::UpdateBlockVisibility (Xbox PDB).
pub fn update_block_visibility(e: &mut Engine, this: Ptr<BGSTerrainNode>, _unused_1: u32) {
    let tes = e.global::<u32>(TES);
    let world = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(tes))
    );
    let block = e.get(this, BGSTerrainNode::object_block);
    if !block.is_null() && typed_call!(FAMILY, 0x006f_e280, block_mesh(e, block, false)) != 0 {
        let block = e.get(this, BGSTerrainNode::object_block);
        let object = typed_call!(FAMILY, 0x006f_e280, block_mesh(e, block, false));
        let shape: Ptr = e.vcall(object, SLOT_AS_SEGMENTED_TRI_SHAPE, &args![]).ptr();
        let mut others = Vec::new();
        if e.site(
            LOD_SHAPES_SEGMENTED_SITE,
            &[this.addr(), block.addr(), object],
        )
        .is_some()
        {
            for other in object_block::other_shapes(e, block, object) {
                others.push(e.vcall(other, SLOT_AS_SEGMENTED_TRI_SHAPE, &args![]).ptr());
            }
        }
        let inside = typed_call!(FAMILY, 0x006f_ede0, intersects_loaded_grid(e, this));
        for shape in std::iter::once(shape).chain(others) {
            if inside {
                if !shape.is_null() {
                    update_segments(e, this, shape, world, Some(CELL_ALL_3D_FADING_IN));
                }
            } else if !shape.is_null() {
                e.call(SHAPE_ENABLE_ALL_SEGMENTS, &args![shape]);
            }
        }
    }
    let block = e.get(this, BGSTerrainNode::object_block);
    if !block.is_null()
        && typed_call!(
            FAMILY,
            0x006f_5800,
            object_block::block_scene_node(e, block, true)
        ) != 0
    {
        if typed_call!(FAMILY, 0x006f_ede0, intersects_loaded_grid(e, this)) {
            let level = e.get(this, BGSTerrainNode::level);
            let x = e.get(this, BGSTerrainNode::base_x) as u16;
            let y = e.get(this, BGSTerrainNode::base_y) as u16;
            let block = e.get(this, BGSTerrainNode::object_block);
            let objects = typed_call!(
                FAMILY,
                0x006f_5800,
                object_block::block_scene_node(e, block, true)
            );
            typed_call!(
                FAMILY,
                0x006f_5970,
                object_block::update_stinger_visibility(e, block, objects, level, x, y)
            );
        } else {
            let block = e.get(this, BGSTerrainNode::object_block);
            let objects = typed_call!(
                FAMILY,
                0x006f_5800,
                object_block::block_scene_node(e, block, true)
            );
            typed_call!(
                FAMILY,
                0x006f_5a70,
                object_block::show_subtree(e, block, objects)
            );
        }
    }
}

// Typed from 006ff0a0
pub fn segment_is_empty(e: &mut Engine, this: Ptr, index: i32) -> bool {
    let entries = e.mem.u32(this.addr() + BSSegmentedTriShape::pSegments.off);
    let entry = entries.wrapping_add((index as u32).wrapping_mul(Segment::SIZE));
    e.mem.u32(entry.wrapping_add(Segment::iNumPrimitives.off)) == 0
}

// Typed from 006ff0d0
/// BGSTerrainNode::UpdateWaterVisibility (Xbox PDB).
pub fn update_water_visibility(
    e: &mut Engine,
    this: Ptr<BGSTerrainNode>,
    shape: Ptr,
    _unused_2: u32,
) {
    let tes = e.global::<u32>(TES);
    let world = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, Ptr::new(tes))
    );
    if shape.is_null() {
        return;
    }
    if typed_call!(FAMILY, 0x006f_ede0, intersects_loaded_grid(e, this)) {
        update_segments(e, this, shape, world, None);
    } else {
        e.call(SHAPE_ENABLE_ALL_SEGMENTS, &args![shape]);
    }
}

// Typed from 006ff210
pub fn parent_texture_offset(e: &mut Engine, this: Ptr<BGSTerrainNode>, out: Ptr) -> Ptr {
    let half = x87_quiet(e.global::<f32>(ONE_HALF_FLOAT));
    let (x, y) = match e.get(this, BGSTerrainNode::parent_position) {
        1 => (half, 0.0),
        2 => (0.0, 0.0),
        3 => (half, half),
        4 => (0.0, half),
        _ => (0.0, 0.0),
    };
    typed_call!(
        dispatch::FAMILY,
        0x0045_2dc0,
        dispatch::math::point2_new(e, out, x87_quiet(x), x87_quiet(y))
    );
    out
}

// Typed from 006ff2c0
/// BGSTerrainNode::StartTextureMorph (Xbox PDB).
pub fn start_texture_morph(e: &mut Engine, this: Ptr<BGSTerrainNode>) {
    let parent = e.get(this, BGSTerrainNode::parent);
    let parent_chunk = e.get(parent, BGSTerrainNode::chunk);
    let first = typed_call!(
        FAMILY,
        0x006f_abc0,
        terrain_chunk::texture(e, parent_chunk, 0)
    );
    let parent = e.get(this, BGSTerrainNode::parent);
    let parent_chunk = e.get(parent, BGSTerrainNode::chunk);
    let second = typed_call!(
        FAMILY,
        0x006f_abc0,
        terrain_chunk::texture(e, parent_chunk, 1)
    );
    let chunk = e.get(this, BGSTerrainNode::chunk);
    let geometry = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, chunk.cast())
    );
    if geometry == 0 {
        return;
    }
    e.vcall(geometry, SLOT_SET_TEXTURE, &args![0u32, 1u32, first]);
    e.vcall(geometry, SLOT_SET_TEXTURE, &args![1u32, 1u32, second]);
    e.with_stack(POINT2_SIZE, |e, offset| {
        typed_call!(FAMILY, 0x006f_f210, parent_texture_offset(e, this, offset));
        let now = typed_call!(
            scene::FAMILY,
            0x0082_5c00,
            scene::frame::word_at_14(e, Ptr::new(TIMER_OBJECT))
        );
        e.set(this, BGSTerrainNode::fade_start_time, now);
        let x = x87_quiet(e.mem.f32(offset.addr()));
        let y = x87_quiet(e.mem.f32(offset.addr() + POINT2_Y));
        typed_call!(
            FAMILY,
            0x006f_b940,
            terrain_chunk::set_blend_weights(e, Ptr::new(geometry), x, y, 0.0f32)
        );
    });
    e.set(this, BGSTerrainNode::texture_fading, 1);
}

// Typed from 006ff3f0
pub fn advance_texture_morph(e: &mut Engine, this: Ptr<BGSTerrainNode>) {
    let now = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(TIMER_OBJECT))
    );
    let elapsed = now.wrapping_sub(e.get(this, BGSTerrainNode::fade_start_time));
    let chunk = e.get(this, BGSTerrainNode::chunk);
    if chunk.is_null()
        || typed_call!(
            scene::FAMILY,
            0x0056_c7f0,
            scene::helpers::held_at_2c(e, chunk.cast())
        ) == 0
    {
        return;
    }
    if elapsed > setting_unsigned(e, TEXTURE_FADE_TIME) {
        e.call(END_TEXTURE_MORPH, &args![this]);
        return;
    }
    let fade_time = setting_unsigned(e, TEXTURE_FADE_TIME);
    let fraction = to_float(x87_div(f64::from(elapsed), f64::from(fade_time)));
    e.with_stack(POINT2_SIZE, |e, offset| {
        typed_call!(FAMILY, 0x006f_f210, parent_texture_offset(e, this, offset));
        let x = x87_quiet(e.mem.f32(offset.addr()));
        let y = x87_quiet(e.mem.f32(offset.addr() + POINT2_Y));
        let chunk = e.get(this, BGSTerrainNode::chunk);
        let geometry = typed_call!(
            scene::FAMILY,
            0x0056_c7f0,
            scene::helpers::held_at_2c(e, chunk.cast())
        );
        typed_call!(
            FAMILY,
            0x006f_b940,
            terrain_chunk::set_blend_weights(e, Ptr::new(geometry), x, y, x87_quiet(fraction))
        );
    });
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006f_d210,
            constructor(
                Ptr<BGSTerrainNode>,
                Ptr<BGSTerrainManager>,
                Ptr<BGSTerrainNode>,
                u16,
                u16,
                u32,
                bool,
            ) -> Ptr<BGSTerrainNode>
        ),
        entry!(0x006f_d750, destruct(Ptr<BGSTerrainNode>)),
        entry!(0x006f_d7b0, unload(Ptr<BGSTerrainNode>, u32)),
        entry!(0x006f_d8e0, active_manager() -> Ptr<BGSTerrainManager>),
        entry!(
            0x006f_d8f0,
            delete_chunk(Ptr<BGSTerrainChunk>, u32) -> Ptr<BGSTerrainChunk>
        ),
        entry!(
            0x006f_d920,
            delete_object_block(Ptr<BGSDistantObjectBlock>, u32) -> Ptr<BGSDistantObjectBlock>
        ),
        entry!(
            0x006f_d950,
            delete_tree_block(Ptr<BGSDistantTreeBlock>, u32) -> Ptr<BGSDistantTreeBlock>
        ),
        entry!(0x006f_d980, unload_subtree(Ptr<BGSTerrainNode>, u32)),
        entry!(0x006f_da10, delete_persistent_chunks(Ptr<BGSTerrainNode>)),
        entry!(
            0x006f_daa0,
            update_terrain(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
        ),
        entry!(
            0x006f_dfc0,
            update_object_blocks(Ptr<BGSTerrainNode>, Ptr<NiPoint3>, bool)
        ),
        entry!(
            0x006f_e280,
            block_mesh(Ptr<BGSDistantObjectBlock>, bool) -> u32
        ),
        entry!(
            0x006f_e330,
            update_trees(Ptr<BGSTerrainNode>, Ptr<NiPoint3>)
        ),
        entry!(0x006f_e510, tree_level() -> u32),
        entry!(0x006f_e520, tree_loaded(Ptr<BGSDistantTreeBlock>) -> u8),
        entry!(0x006f_e540, tree_static_data_loaded() -> u8),
        entry!(
            0x006f_e550,
            should_split(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
        ),
        entry!(
            0x006f_e620,
            within_object_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
        ),
        entry!(
            0x006f_e6d0,
            within_low_object_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
        ),
        entry!(
            0x006f_e780,
            within_tree_range(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
        ),
        entry!(
            0x006f_e830,
            distance_from_square(Ptr<BGSTerrainNode>, f32, f32, f32, f32, f32) -> f64
        ),
        entry!(
            0x006f_e920,
            children_ready(Ptr<BGSTerrainNode>, bool) -> bool
        ),
        entry!(0x006f_ea10, node_ready(Ptr<BGSTerrainNode>, bool) -> bool),
        entry!(
            0x006f_ea70,
            update_morphs(Ptr<BGSTerrainNode>, Ptr<NiPoint3>)
        ),
        entry!(
            0x006f_eb20,
            morph_factor(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> f32
        ),
        entry!(
            0x006f_ec00,
            contains_position(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> bool
        ),
        entry!(
            0x006f_ec90,
            find_chunk(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> Ptr<BGSTerrainChunk>
        ),
        entry!(
            0x006f_ed30,
            find_tree_block(Ptr<BGSTerrainNode>, Ptr<NiPoint3>) -> Ptr<BGSDistantTreeBlock>
        ),
        entry!(
            0x006f_ede0,
            intersects_loaded_grid(Ptr<BGSTerrainNode>) -> bool
        ),
        entry!(
            0x006f_ee90,
            update_block_visibility(Ptr<BGSTerrainNode>, u32)
        ),
        entry!(0x006f_f0a0, segment_is_empty(Ptr, i32) -> bool),
        entry!(
            0x006f_f0d0,
            update_water_visibility(Ptr<BGSTerrainNode>, Ptr, u32)
        ),
        entry!(
            0x006f_f210,
            parent_texture_offset(Ptr<BGSTerrainNode>, Ptr) -> Ptr
        ),
        entry!(0x006f_f2c0, start_texture_morph(Ptr<BGSTerrainNode>)),
        entry!(0x006f_f3f0, advance_texture_morph(Ptr<BGSTerrainNode>)),
    ]
}
