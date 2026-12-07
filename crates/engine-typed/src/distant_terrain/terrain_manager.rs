use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

use super::layout::*;
use super::{array_len, array_slot, assign_scene_pointer, delete_terrain_allocation, held};
use super::{terrain_chunk, terrain_node, tree_block as trees, with_heap_context, FAMILY};
use crate::{ai, animation, crt, dispatch, facegen, forms, game_update, pathing, scene};

const SOURCE_FILE: u32 = 0x0106_e338;
const SETTINGS_PATH: u32 = 0x0106_e310;
const LOD_NODE: u32 = 0x011d_86a8;
const LOD_WATER_NODE: u32 = 0x011d_8690;
const DISTANT_TEXTURE_NODE: u32 = 0x011d_86bc;

fn read_file_value(e: &mut Engine, this: Ptr, out: Ptr, width: u32) -> Ptr {
    let count = e.call(0x0046_2d80, &args![this, out, width]).u32();
    e.mem.set_u32(this.addr().wrapping_add(0x148), count);
    this
}

// Typed from 006fc920
pub fn read_settings_short(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    read_file_value(e, this, out, 2)
}

// Typed from 006fc950
pub fn read_settings_word(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    read_file_value(e, this, out, 4)
}

fn open_settings(e: &mut Engine, world_name: u32) -> Ptr {
    e.with_stack(0x108, |e, path| {
        e.call(0x00ec_623a, &args![path, SETTINGS_PATH, world_name]);
        if e.call(0x0045_6a20, &args![path, 0u32, 6u32, 0x100u32])
            .u32()
            == 0
        {
            Ptr::NULL
        } else {
            e.call(0x00af_df00, &args![path, 0u32, 100u32]).ptr()
        }
    })
}

fn load_settings(e: &mut Engine, this: Ptr<BGSTerrainManager>, mut file: Ptr) {
    for field in [
        BGSTerrainManager::min_level,
        BGSTerrainManager::max_level,
        BGSTerrainManager::root_level,
    ] {
        let out = this.byte_add(field.off);
        file = typed_call!(FAMILY, 0x006f_c950, read_settings_word(e, file, out));
    }
    for field in [
        BGSTerrainManager::min_x,
        BGSTerrainManager::min_y,
        BGSTerrainManager::max_x,
        BGSTerrainManager::max_y,
    ] {
        let out = this.byte_add(field.off);
        file = typed_call!(FAMILY, 0x006f_c920, read_settings_short(e, file, out));
    }
    let out = this.byte_add(BGSTerrainManager::block_level.off);
    file = typed_call!(FAMILY, 0x006f_c950, read_settings_word(e, file, out));
    e.vcall(file.addr(), 0, &args![1u32]);
}

fn make_root(e: &mut Engine, this: Ptr<BGSTerrainManager>) -> Ptr<BGSTerrainNode> {
    let storage = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x60));
    if storage.is_null() {
        return Ptr::NULL;
    }
    let level = e.get(this, BGSTerrainManager::root_level);
    let x = e.get(this, BGSTerrainManager::min_x) as u16;
    let y = e.get(this, BGSTerrainManager::min_y) as u16;
    typed_call!(
        FAMILY,
        0x006f_d210,
        terrain_node::constructor(e, storage.cast(), this, Ptr::NULL, x, y, level, false)
    )
}

fn attach_lod_node(e: &mut Engine, parent: Ptr, slot: Ptr) {
    let storage = e.call(0x00aa_13e0, &args![0xacu32]).ptr::<()>();
    let node = if storage.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, storage, 0)
        )
    };
    assign_scene_pointer(e, slot, node.addr());
    let parent = held(e, parent);
    let child = held(e, slot);
    e.vcall(parent, 0xdc, &args![child, 1u32]);
}

// Typed from 006fc490
pub fn manager_new(
    e: &mut Engine,
    this: Ptr<BGSTerrainManager>,
    world: Ptr,
) -> Ptr<BGSTerrainManager> {
    let lod = this.byte_add(BGSTerrainManager::lod_root.off);
    let water = this.byte_add(BGSTerrainManager::water_root.off);
    let queue = this.at(BGSTerrainManager::trees_queued_to_hide);
    for slot in [lod, water] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, slot, Ptr::NULL)
        );
    }
    e.call(0x005e_04c0, &args![queue]);
    with_heap_context(e, 0x22, SOURCE_FILE, 0x2f, |e| {
        e.set(this, BGSTerrainManager::has_lod, 0);
        e.set(this, BGSTerrainManager::world, world);
        let name = e.vcall(world.addr(), 0x130, &[]).u32();
        let file = open_settings(e, name);
        if file.is_null() {
            e.set(this, BGSTerrainManager::root, Ptr::NULL);
        } else {
            load_settings(e, this, file);
            let root = make_root(e, this);
            e.set(this, BGSTerrainManager::root, root);
            e.set(this, BGSTerrainManager::has_lod, 1);
        }

        let tes = Ptr::new(e.global(TES));
        let root = typed_call!(
            facegen::FAMILY,
            0x0044_edb0,
            facegen::keyframe::word_at_10(e, tes)
        );
        assign_scene_pointer(e, lod, root);
        if held(e, lod) != 0 {
            let tes = Ptr::new(e.global(TES));
            let root = typed_call!(scene::FAMILY, 0x0082_5c00, scene::frame::word_at_14(e, tes));
            assign_scene_pointer(e, water, root);
            let scene = held(e, lod);
            e.call(0x0054_6780, &args![scene, 1u32]);
            let scene = Ptr::new(held(e, lod));
            let parent = typed_call!(
                ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, scene)
            );
            e.call(0x0054_6780, &args![parent, 1u32]);
        }

        e.set(this, BGSTerrainManager::needs_immediate_update, 0);
        let global_lod = Ptr::new(LOD_NODE);
        if held(e, global_lod) == 0 && held(e, lod) != 0 {
            attach_lod_node(e, lod, global_lod);
            attach_lod_node(e, lod, Ptr::new(LOD_WATER_NODE));
        }
    });
    this
}

// Typed from 006fc980
pub fn manager_drop(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let root = e.get(this, BGSTerrainManager::root);
    if !root.is_null() {
        typed_call!(FAMILY, 0x006f_ca40, delete_root(e, root, 1));
    }
    let lod = this.byte_add(BGSTerrainManager::lod_root.off);
    let water = this.byte_add(BGSTerrainManager::water_root.off);
    assign_scene_pointer(e, lod, 0);
    assign_scene_pointer(e, water, 0);
    e.call(
        0x005e_04f0,
        &args![this.at(BGSTerrainManager::trees_queued_to_hide)],
    );
    for slot in [water, lod] {
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, slot)
        );
    }
}

// Typed from 006fca40
pub fn delete_root(e: &mut Engine, this: Ptr<BGSTerrainNode>, flags: u32) -> Ptr<BGSTerrainNode> {
    typed_call!(FAMILY, 0x006f_d750, terrain_node::destruct(e, this));
    if flags & 1 != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006fca70
pub fn update_root_members(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let root = e.get(this, BGSTerrainManager::root);
    if !root.is_null() {
        typed_call!(
            FAMILY,
            0x006f_da10,
            terrain_node::delete_persistent_chunks(e, root)
        );
    }
}

fn setting_enabled(e: &mut Engine, setting: u32) -> bool {
    let address = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    );
    e.mem.u8(address) != 0
}

fn publish_view(e: &mut Engine) {
    e.with_stack(0x10, |e, rect| {
        let tes = e.global::<u32>(TES);
        e.call(0x0045_1020, &args![tes, rect, 0.0f32]);
        e.call(0x00b4_f300, &args![rect]);
    });
}

fn activate(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let previous = Ptr::new(e.global(ACTIVE_MANAGER));
    if !previous.is_null() && previous != this {
        e.set_global(ACTIVE_MANAGER, this.addr());
        typed_call!(FAMILY, 0x006f_ce00, unload_root(e, previous));
        let slot = Ptr::new(DISTANT_TEXTURE_NODE);
        if held(e, slot) != 0 {
            let texture_node = held(e, slot);
            e.call(0x0057_2160, &args![texture_node]);
        }
    }
    e.set_global(ACTIVE_MANAGER, this.addr());
}

fn hand_over_queued_trees(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let queue = this.at(BGSTerrainManager::trees_queued_to_hide);
    e.with_stack(0x10, |e, local| {
        let kept = local.cast();
        e.call(0x005e_04c0, &args![kept]);
        let count = array_len(e, queue);
        for index in 0..count {
            let slot = array_slot(e, queue, index);
            let tree = e.mem.u32(slot);
            let id = typed_call!(
                forms::FAMILY,
                0x0048_5b60,
                forms::tesform::packed_id(e, tree)
            );
            let slot = array_slot(e, queue, index);
            let tree = e.mem.u32(slot);
            let key = e.vcall(tree, 0x1f4, &[]).u32();
            let block = typed_call!(FAMILY, 0x006f_cef0, tree_block(e, this, key));
            if block.is_null() {
                let slot = array_slot(e, queue, index);
                e.call(0x007c_b2e0, &args![kept, slot]);
            } else {
                typed_call!(FAMILY, 0x006f_9230, trees::hide_instance(e, block, id, 1));
            }
        }
        typed_call!(
            dispatch::FAMILY,
            0x0084_54f0,
            dispatch::refs::array_clear(e, queue.cast(), 1)
        );
        if array_len(e, kept) != 0 {
            let count = array_len(e, kept);
            e.call(0x006f_2290, &args![queue, count, 1u32]);
            for index in 0..count {
                let element = typed_call!(
                    pathing::FAMILY,
                    0x006a_7ad0,
                    pathing::search::element(e, local, index)
                );
                e.call(0x0047_a110, &args![queue, index, element]);
            }
        }
        e.call(0x005e_04f0, &args![kept]);
    });
}

// Typed from 006fca90
pub fn update(e: &mut Engine, this: Ptr<BGSTerrainManager>, position: Ptr, flags: u32) {
    if e.global::<u8>(TERRAIN_UPDATE_ENABLED) != 0 && setting_enabled(e, UPDATE_TERRAIN_SETTING) {
        let position = [0, 4, 8].map(|offset| e.mem.u32(position.addr().wrapping_add(offset)));
        publish_view(e);
        activate(e, this);
        if !e.get(this, BGSTerrainManager::root).is_null() {
            e.with_stack(12, |e, local| {
                for (offset, word) in [0, 4, 8].into_iter().zip(position) {
                    e.mem.set_u32(local.addr().wrapping_add(offset), word);
                }
                let root = e.get(this, BGSTerrainManager::root);
                typed_call!(
                    FAMILY,
                    0x006f_daa0,
                    terrain_node::update_terrain(e, root, local.cast(), flags & 4 != 0)
                );
                let tes = e.global::<u32>(TES);
                e.call(0x0045_cac0, &args![tes]);
                if setting_enabled(e, UPDATE_OBJECTS_SETTING) {
                    let root = e.get(this, BGSTerrainManager::root);
                    typed_call!(
                        FAMILY,
                        0x006f_dfc0,
                        terrain_node::update_object_blocks(e, root, local.cast(), flags & 2 != 0)
                    );
                }
                if flags & 8 != 0 && setting_enabled(e, UPDATE_TREES_SETTING) {
                    let root = e.get(this, BGSTerrainManager::root);
                    typed_call!(
                        FAMILY,
                        0x006f_e330,
                        terrain_node::update_trees(e, root, local.cast())
                    );
                    if typed_call!(FAMILY, 0x006f_cda0, loaded_tree_block_count(e)) != 0
                        && array_len(e, this.at(BGSTerrainManager::trees_queued_to_hide)) != 0
                    {
                        hand_over_queued_trees(e, this);
                    }
                }
            });
        }
    }
    e.set(this, BGSTerrainManager::needs_immediate_update, 0);
}

// Typed from 006fcda0
pub fn loaded_tree_block_count(e: &mut Engine) -> u32 {
    e.global(TREE_BLOCK_COUNT)
}

// Typed from 006fcdb0
pub fn update_morph_parameters(e: &mut Engine, this: Ptr<BGSTerrainManager>, value: u32) {
    if e.global::<u8>(TERRAIN_UPDATE_ENABLED) != 0 && setting_enabled(e, UPDATE_TERRAIN_SETTING) {
        let root = e.get(this, BGSTerrainManager::root);
        if !root.is_null() {
            typed_call!(
                FAMILY,
                0x006f_ea70,
                terrain_node::update_morphs(e, root, Ptr::new(value))
            );
        }
    }
}

// Typed from 006fce00
pub fn unload_root(e: &mut Engine, this: Ptr<BGSTerrainManager>) {
    let root = e.get(this, BGSTerrainManager::root);
    if !root.is_null() {
        typed_call!(
            FAMILY,
            0x006f_d980,
            terrain_node::unload_subtree(e, root, 7)
        );
    }
}

fn texture_at(e: &mut Engine, this: Ptr<BGSTerrainManager>, key: u32, index: u32) -> u32 {
    let chunk = typed_call!(FAMILY, 0x006f_ceb0, chunk_at(e, this, key));
    if chunk.is_null() {
        0
    } else {
        typed_call!(FAMILY, 0x006f_abc0, terrain_chunk::texture(e, chunk, index))
    }
}

// Typed from 006fce30
pub fn diffuse_texture(e: &mut Engine, this: Ptr<BGSTerrainManager>, key: u32) -> u32 {
    texture_at(e, this, key, 0)
}

// Typed from 006fce70
pub fn normal_texture(e: &mut Engine, this: Ptr<BGSTerrainManager>, key: u32) -> u32 {
    texture_at(e, this, key, 1)
}

// Typed from 006fceb0
pub fn chunk_at(e: &mut Engine, this: Ptr<BGSTerrainManager>, key: u32) -> Ptr<BGSTerrainChunk> {
    let root = e.get(this, BGSTerrainManager::root);
    if root.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x006f_ec90,
            terrain_node::find_chunk(e, root, Ptr::new(key))
        )
    }
}

// Typed from 006fcef0
pub fn tree_block(
    e: &mut Engine,
    this: Ptr<BGSTerrainManager>,
    key: u32,
) -> Ptr<BGSDistantTreeBlock> {
    let root = e.get(this, BGSTerrainManager::root);
    if root.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x006f_ed30,
            terrain_node::find_tree_block(e, root, Ptr::new(key))
        )
    }
}

// Typed from 006fcf30
pub fn release_tree(e: &mut Engine, this: Ptr<BGSTerrainManager>, tree: u32) {
    let queue = this.at(BGSTerrainManager::trees_queued_to_hide);
    let mut count = array_len(e, queue);
    let mut index = 0;
    while index < count {
        let slot = array_slot(e, queue, index);
        if e.mem.u32(slot) == tree {
            e.call(0x006b_f8f0, &args![queue, index, 1u32]);
            count -= 1;
        } else {
            index += 1;
        }
    }
}

// Typed from 006fcfa0
pub fn hide_tree(e: &mut Engine, this: Ptr<BGSTerrainManager>, tree: u32, queue_if_missing: u8) {
    let id = typed_call!(
        forms::FAMILY,
        0x0048_5b60,
        forms::tesform::packed_id(e, tree)
    );
    let key = e.vcall(tree, 0x1f4, &[]).u32();
    let block = typed_call!(FAMILY, 0x006f_cef0, tree_block(e, this, key));
    if !block.is_null() {
        typed_call!(FAMILY, 0x006f_9230, trees::hide_instance(e, block, id, 1));
    } else if queue_if_missing != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), tree);
            e.call(
                0x007c_b2e0,
                &args![this.at(BGSTerrainManager::trees_queued_to_hide), slot],
            );
        });
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x006f_c490,
            manager_new(Ptr<BGSTerrainManager>, Ptr) -> Ptr<BGSTerrainManager>
        ),
        entry!(0x006f_c920, read_settings_short(Ptr, Ptr) -> Ptr),
        entry!(0x006f_c950, read_settings_word(Ptr, Ptr) -> Ptr),
        entry!(0x006f_c980, manager_drop(Ptr<BGSTerrainManager>)),
        entry!(
            0x006f_ca40,
            delete_root(Ptr<BGSTerrainNode>, u32) -> Ptr<BGSTerrainNode>
        ),
        entry!(0x006f_ca70, update_root_members(Ptr<BGSTerrainManager>)),
        entry!(0x006f_ca90, update(Ptr<BGSTerrainManager>, Ptr, u32)),
        entry!(0x006f_cda0, loaded_tree_block_count() -> u32),
        entry!(
            0x006f_cdb0,
            update_morph_parameters(Ptr<BGSTerrainManager>, u32)
        ),
        entry!(0x006f_ce00, unload_root(Ptr<BGSTerrainManager>)),
        entry!(
            0x006f_ce30,
            diffuse_texture(Ptr<BGSTerrainManager>, u32) -> u32
        ),
        entry!(
            0x006f_ce70,
            normal_texture(Ptr<BGSTerrainManager>, u32) -> u32
        ),
        entry!(
            0x006f_ceb0,
            chunk_at(Ptr<BGSTerrainManager>, u32) -> Ptr<BGSTerrainChunk>
        ),
        entry!(
            0x006f_cef0,
            tree_block(Ptr<BGSTerrainManager>, u32) -> Ptr<BGSDistantTreeBlock>
        ),
        entry!(0x006f_cf30, release_tree(Ptr<BGSTerrainManager>, u32)),
        entry!(0x006f_cfa0, hide_tree(Ptr<BGSTerrainManager>, u32, u8)),
    ]
}
