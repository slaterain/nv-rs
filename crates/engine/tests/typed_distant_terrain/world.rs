use engine_core::prelude::*;
use engine_typed::distant_terrain::calls::{LIST_APPEND, LIST_REMOVE_ITEM};
use engine_typed::distant_terrain::layout::*;

pub const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
pub const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
pub const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
pub const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const NODE_VTABLE: u32 = 0x0301_0000;
const SHAPE_VTABLE: u32 = 0x0301_0200;
const WORLD_VTABLE: u32 = 0x0301_0400;
const QUEUE_ARRAY_VTABLE: u32 = 0x0301_0600;
const AS_NODE: u32 = 0x0301_1000;
const AS_SHAPE: u32 = 0x0301_1004;
const GET_WORLD_NAME: u32 = 0x0301_1008;
const FREE_FIXTURE_ARRAY: u32 = 0x0301_100c;
const NOT_NODE: u32 = 0x0301_1010;
const ALLOCATE_FIXTURE_ARRAY: u32 = 0x0301_1014;
const CRT_FLS_GETTER: u32 = 0x0301_1018;
const WORLD_NAME: u32 = 0x0301_2000;

pub const TREE_ID: u32 = 0x459;
/// The formats of a chunk's diffuse and normal map paths.
pub const DIFFUSE_PATH: u32 = 0x0106_e100;
pub const NORMAL_MAP_PATH: u32 = 0x0106_e140;
/// The chunk's mesh path format (`0106e0c8`, read from the exe).
pub const MESH_PATH: u32 = 0x0106_e0c8;
pub const MESH_PATH_FORMAT: &[u8] = b"Data\\Meshes\\Landscape\\LOD\\%s\\%s.Level%i.X%i.Y%i.NIF";
pub const APPEND_WORD: u32 = 0x007c_b2e0;

/// The C runtime's thread block in the C locale, for the crt natives that read it (`sprintf`,
/// `_ismbblead`): the FLS getter in the TLS slot hands it out, and `GetLastError` and
/// `SetLastError` keep nothing, and the invalid parameter handler returns. Its locale info is the global one with `sprintf`'s state table
/// ([`super::printf_fixture::install_printf`]), and its multibyte info the global one, whose table
/// has no lead byte, so `_LocaleUpdate` brings neither up to date. Each of `formats` is written at
/// its address.
pub fn crt_thread(e: &mut Engine, formats: &[(u32, &[u8])]) {
    const GET_LAST_ERROR: u32 = 0x00fd_f094;
    const SET_LAST_ERROR: u32 = 0x00fd_f1dc;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const GLOBAL_MBC_INFO: u32 = 0x011c_2218;
    e.map(0x011c_1000, 0x1000);
    let thread = e.mem.alloc(0x214);
    super::printf_fixture::install_printf(e, thread);
    let mbc = e.mem.alloc(0x220);
    e.mem.set_u32(thread + 0x68, mbc);
    e.mem.set_u32(GLOBAL_MBC_INFO, mbc);
    e.register(GET_LAST_ERROR, |_, _| Ret::default());
    e.register(SET_LAST_ERROR, |_, _| Ret::default());
    e.register(TLS_GET_VALUE, |_, _| CRT_FLS_GETTER.into_ret());
    e.register_double(CRT_FLS_GETTER, move |_, _| thread.into_ret());
    // A buffer too small for `sprintf_s` reaches the invalid parameter handler, which returns.
    super::invalid_parameter_fixture::install_invalid_parameter(e, |_, _| Ret::default());
    for &(at, text) in formats {
        e.map(at, text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
    }
}

/// The reference `00aa13e0` (native in `crt`) reads its allocator through, and where its stand-in
/// allocate (vtable +4, `thiscall(size*, align*, kind, kind, 0, -1, 0)`) is registered.
const NI_ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
pub const NI_ALLOCATOR_ALLOCATE: u32 = 0x0ff0_0004;

/// Puts an allocator behind `00aa13e0` whose allocate answers `answer(e, size)`, so the native
/// and the translated `00aa13e0` both run and reach the same stand-in.
pub fn ni_allocator(e: &mut Engine, answer: impl Fn(&mut Engine, u32) -> u32 + 'static) {
    let holder = e.mem.alloc(4);
    let allocator = e.mem.alloc(4);
    let vtable = e.mem.alloc(0xc);
    e.map(NI_ALLOCATOR_REFERENCE, 4);
    e.mem.set_u32(NI_ALLOCATOR_REFERENCE, holder);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(allocator, vtable);
    e.mem.set_u32(vtable + 4, NI_ALLOCATOR_ALLOCATE);
    e.register_double(NI_ALLOCATOR_ALLOCATE, move |e, a| {
        let size = e.mem.u32(a[1]);
        answer(e, size).into_ret()
    });
}

pub fn storage(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![0x6b; size as usize]);
    at
}

fn object<T: Layout>(e: &mut Engine) -> Ptr<T> {
    Ptr::new(storage(e, T::SIZE))
}

pub struct World {
    pub manager: Ptr<BGSTerrainManager>,
    pub root: Ptr<BGSTerrainNode>,
    pub children: [Ptr<BGSTerrainNode>; 4],
    pub chunks: [Ptr<BGSTerrainChunk>; 4],
    pub blocks: [Ptr<BGSDistantObjectBlock>; 4],
    pub trees: [Ptr<BGSDistantTreeBlock>; 4],
}

impl World {
    pub fn new(e: &mut Engine) -> Self {
        install_data(e);
        install_services(e);

        let world_space = storage(e, 0x100);
        let tes = storage(e, 0x100);
        let manager = object(e);
        let root = object(e);
        let children = std::array::from_fn(|_| object(e));
        let chunks = std::array::from_fn(|_| object(e));
        let blocks = std::array::from_fn(|_| object(e));
        let trees = std::array::from_fn(|_| object(e));

        e.mem.set_u32(world_space, WORLD_VTABLE);
        e.mem.set_u32(world_space + 0x3c, manager.addr());
        e.mem.set_u32(world_space + 0x70, 0);
        e.mem.set_u32(tes + 0x88, world_space);
        e.set_global(TES, tes);
        e.set_global(ACTIVE_MANAGER, manager.addr());
        e.set(manager, BGSTerrainManager::world, Ptr::new(world_space));
        e.set(manager, BGSTerrainManager::root, root);
        let land_root = scene_object(e, &[]);
        let water_root = scene_object(e, &[]);
        e.set(manager, BGSTerrainManager::lod_root, land_root);
        e.set(manager, BGSTerrainManager::water_root, water_root);
        e.set(manager, BGSTerrainManager::min_x, -8);
        e.set(manager, BGSTerrainManager::min_y, -16);
        e.set(manager, BGSTerrainManager::max_x, 7);
        e.set(manager, BGSTerrainManager::max_y, -1);
        e.set(manager, BGSTerrainManager::root_level, 16);
        e.set(manager, BGSTerrainManager::min_level, 8);
        e.set(manager, BGSTerrainManager::max_level, 16);
        e.set(manager, BGSTerrainManager::block_level, 8);
        e.set(manager, BGSTerrainManager::needs_immediate_update, 0);
        e.set(manager, BGSTerrainManager::has_lod, 1);
        init_array(
            e,
            manager.addr() + BGSTerrainManager::trees_queued_to_hide.off,
            QUEUE_ARRAY_VTABLE,
            &[],
        );

        initialize_node(e, root, manager, Ptr::NULL, (-8, -16), 16);
        e.set(root, BGSTerrainNode::children_loaded, 1);
        e.set(root, BGSTerrainNode::split, 1);

        let tree_types = storage(e, 2 * TreeType::SIZE);
        initialize_array(e, TREE_TYPES, TREE_TYPE_ARRAY_VTABLE, tree_types, 2, 2);
        for index in 0..2 {
            let tree_type = Ptr::new(tree_types + index * TreeType::SIZE);
            e.set(tree_type, TreeType::id, index);
            e.set(tree_type, TreeType::width, 18.0 + index as f32);
            e.set(tree_type, TreeType::height, 28.0 + index as f32);
            let shape = scene_object(e, &[]);
            e.set(tree_type, TreeType::geometry, shape);
        }
        for (index, ((node, chunk), (block, tree))) in children
            .into_iter()
            .zip(chunks)
            .zip(blocks.into_iter().zip(trees))
            .enumerate()
        {
            let placement = [(-8, -16), (-8, -8), (0, -16), (0, -8)][index];
            initialize_node(e, node, manager, root, placement, 8);
            e.mem.set_u32(
                root.addr() + BGSTerrainNode::children.off + 4 * index as u32,
                node.addr(),
            );
            e.set(node, BGSTerrainNode::parent_position, [1, 3, 2, 4][index]);
            e.set(node, BGSTerrainNode::chunk, chunk);
            e.set(node, BGSTerrainNode::object_block, block);
            e.set(node, BGSTerrainNode::tree_block, tree);
            e.set(node, BGSTerrainNode::has_geometry, 1);
            e.set(node, BGSTerrainNode::persistent, 1);
            initialize_chunk(e, chunk, node, world_space);
            initialize_block(e, block, node, world_space);
            initialize_trees(e, tree, node, tree_types);
        }

        for (list, items) in [
            (BLOCKS_LOADED, blocks.map(Ptr::addr)),
            (CHUNKS_LOADED, chunks.map(Ptr::addr)),
        ] {
            for item in items {
                append_list(e, list, item);
            }
        }
        e.set_global(TREE_BLOCK_COUNT, 4u32);
        e.set_global(CHUNK_COUNT, 4u32);
        e.set_global(TREE_STATIC_DATA_LOADED, 1u8);

        Self {
            manager,
            root,
            children,
            chunks,
            blocks,
            trees,
        }
    }
}

fn initialize_node(
    e: &mut Engine,
    node: Ptr<BGSTerrainNode>,
    manager: Ptr<BGSTerrainManager>,
    parent: Ptr<BGSTerrainNode>,
    (x, y): (i16, i16),
    level: u32,
) {
    e.set(node, BGSTerrainNode::manager, manager);
    e.set(node, BGSTerrainNode::parent, parent);
    e.set(node, BGSTerrainNode::level, level);
    e.set(node, BGSTerrainNode::base_x, x);
    e.set(node, BGSTerrainNode::base_y, y);
    let at = node.addr();
    e.mem
        .set_f32(at + 0x34, (f32::from(x) + level as f32 * 0.5) * 4096.0);
    e.mem
        .set_f32(at + 0x38, (f32::from(y) + level as f32 * 0.5) * 4096.0);
    e.mem.set_f32(at + 0x3c, 0.0);
    e.set(
        node,
        BGSTerrainNode::corner_radius,
        level as f32 * 2896.3093,
    );
    e.set(node, BGSTerrainNode::split_distance, 20_000.0);
    e.set(node, BGSTerrainNode::start_morph_distance, 18_000.0);
    e.set(node, BGSTerrainNode::end_morph_distance, 30_000.0);
    e.set(node, BGSTerrainNode::fade_start_time, 0);
    e.set(node, BGSTerrainNode::texture_fading, 0);
    e.set(node, BGSTerrainNode::has_geometry, 0);
    e.set(node, BGSTerrainNode::children_loaded, 0);
    e.set(node, BGSTerrainNode::parent_position, 0);
    e.set(node, BGSTerrainNode::persistent, 0);
    e.set(node, BGSTerrainNode::split, 0);
    e.set(node, BGSTerrainNode::chunk, Ptr::NULL);
    e.set(node, BGSTerrainNode::object_block, Ptr::NULL);
    e.set(node, BGSTerrainNode::tree_block, Ptr::NULL);
    e.mem.write(at + BGSTerrainNode::children.off, &[0; 16]);
}

fn init_task_base(e: &mut Engine, at: u32, vtable: u32) {
    e.mem.write(at, &[0; 0x30]);
    e.mem.set_u32(at, vtable);
    e.mem.set_u32(at + 8, 3);
    e.mem.set_u32(at + 0xc, 5);
}

fn initialize_chunk(
    e: &mut Engine,
    chunk: Ptr<BGSTerrainChunk>,
    node: Ptr<BGSTerrainNode>,
    world: u32,
) {
    let mesh = shape(e);
    let water = shape(e);
    let reflected_water = shape(e);
    let scene = scene_object(e, &[mesh, water, reflected_water]);
    let water_node = scene_object(e, &[water]);
    let reflected_water_node = scene_object(e, &[reflected_water]);
    let property = Ptr::new(storage(e, 0x100));
    e.set(chunk, BGSTerrainChunk::node, node);
    e.set(chunk, BGSTerrainChunk::mesh, mesh);
    e.set(chunk, BGSTerrainChunk::water, water);
    e.set(chunk, BGSTerrainChunk::reflected_water, reflected_water);
    e.set(chunk, BGSTerrainChunk::scene_node, scene);
    e.set(chunk, BGSTerrainChunk::water_node, water_node);
    e.set(
        chunk,
        BGSTerrainChunk::reflected_water_node,
        reflected_water_node,
    );
    e.set(chunk, BGSTerrainChunk::lighting_property, property);
    e.set(chunk, BGSTerrainChunk::water_reference, Ptr::NULL);
    e.set(chunk, BGSTerrainChunk::reflected_water_reference, Ptr::NULL);
    e.set(chunk, BGSTerrainChunk::done_loading, 1);
    e.set(chunk, BGSTerrainChunk::attached, 0);
    e.set(chunk, BGSTerrainChunk::prepared, 1);

    let load = object(e);
    init_task_base(e, load.addr(), CHUNK_TASK_VTABLE);
    e.set(load, BGSTerrainChunkLoadTask::finished_queuing, 1);
    e.set(load, BGSTerrainChunkLoadTask::canceled, 0);
    e.set(load, BGSTerrainChunkLoadTask::chunk, chunk);
    e.set(load, BGSTerrainChunkLoadTask::world, Ptr::new(world));
    e.set(
        load,
        BGSTerrainChunkLoadTask::level,
        e.get(node, BGSTerrainNode::level),
    );
    e.set(
        load,
        BGSTerrainChunkLoadTask::x,
        e.get(node, BGSTerrainNode::base_x) as i32 as u32,
    );
    e.set(
        load,
        BGSTerrainChunkLoadTask::y,
        e.get(node, BGSTerrainNode::base_y) as i32 as u32,
    );
    e.set(load, BGSTerrainChunkLoadTask::mesh, mesh);
    e.set(load, BGSTerrainChunkLoadTask::water, water);
    e.set(
        load,
        BGSTerrainChunkLoadTask::reflected_water,
        reflected_water,
    );
    e.set(load, BGSTerrainChunkLoadTask::scene_node, scene);
    e.set(chunk, BGSTerrainChunk::load_task, load);
}

fn initialize_block(
    e: &mut Engine,
    block: Ptr<BGSDistantObjectBlock>,
    node: Ptr<BGSTerrainNode>,
    world: u32,
) {
    let mesh = shape(e);
    let normal = scene_object(e, &[mesh]);
    let stinger_mesh = shape(e);
    let stinger = scene_object(e, &[stinger_mesh]);
    e.set(block, BGSDistantObjectBlock::node, node);
    e.set(block, BGSDistantObjectBlock::mesh, mesh);
    e.set(block, BGSDistantObjectBlock::scene_node, normal);
    e.set(block, BGSDistantObjectBlock::stinger, stinger);
    e.set(block, BGSDistantObjectBlock::old_stinger, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::old_mesh, Ptr::NULL);
    e.set(block, BGSDistantObjectBlock::done_loading, 1);
    e.set(block, BGSDistantObjectBlock::attached, 1);
    e.set(block, BGSDistantObjectBlock::prepared, 1);
    e.set(block, BGSDistantObjectBlock::high_priority, 3);
    e.set(block, BGSDistantObjectBlock::detach_flag, 0);
    e.set(block, BGSDistantObjectBlock::detach_count, 0);
    let task = object(e);
    init_task_base(e, task.addr(), OBJECT_TASK_VTABLE);
    e.set(task, BGSDistantObjectBlockLoadTask::finished_queuing, 1);
    e.set(task, BGSDistantObjectBlockLoadTask::block, block);
    e.set(task, BGSDistantObjectBlockLoadTask::world, Ptr::new(world));
    e.set(
        task,
        BGSDistantObjectBlockLoadTask::level,
        e.get(node, BGSTerrainNode::level),
    );
    e.set(
        task,
        BGSDistantObjectBlockLoadTask::x,
        e.get(node, BGSTerrainNode::base_x) as i32 as u32,
    );
    e.set(
        task,
        BGSDistantObjectBlockLoadTask::y,
        e.get(node, BGSTerrainNode::base_y) as i32 as u32,
    );
    e.set(task, BGSDistantObjectBlockLoadTask::mesh, mesh);
    e.set(task, BGSDistantObjectBlockLoadTask::scene_node, normal);
    e.set(task, BGSDistantObjectBlockLoadTask::canceled, 0);
    e.set(task, BGSDistantObjectBlockLoadTask::stinger, 0);
    e.set(block, BGSDistantObjectBlock::load_task, task);
    e.set(block, BGSDistantObjectBlock::stinger_task, Ptr::NULL);
}

fn initialize_trees(
    e: &mut Engine,
    trees: Ptr<BGSDistantTreeBlock>,
    node: Ptr<BGSTerrainNode>,
    tree_types: u32,
) {
    let instance = object(e);
    e.mem.set_f32(instance.addr(), -11.0);
    e.mem.set_f32(instance.addr() + 4, 23.0);
    e.mem.set_f32(instance.addr() + 8, 41.0);
    e.set(instance, TreeInstance::rotation, 0.25);
    e.set(instance, TreeInstance::scale, 1.5);
    e.set(instance, TreeInstance::id, TREE_ID);
    e.set(instance, TreeInstance::group, 1);
    e.set(instance, TreeInstance::hidden, 0x6b);
    let first = object::<TreeGroup>(e);
    let group = object(e);
    let geometry = shape(e);
    e.set(
        group,
        TreeGroup::tree_type,
        Ptr::new(tree_types + TreeType::SIZE),
    );
    e.set(group, TreeGroup::geometry, geometry);
    e.set(group, TreeGroup::index, 1);
    e.set(group, TreeGroup::shader_current, 1);
    initialize_array(
        e,
        group.addr() + TreeGroup::instances.off,
        TREE_INSTANCE_ARRAY_VTABLE,
        instance.addr(),
        1,
        1,
    );
    e.set(first, TreeGroup::tree_type, Ptr::new(tree_types));
    e.set(first, TreeGroup::geometry, Ptr::NULL);
    e.set(first, TreeGroup::index, 0);
    e.set(first, TreeGroup::shader_current, 1);
    initialize_array(
        e,
        first.addr() + TreeGroup::instances.off,
        TREE_INSTANCE_ARRAY_VTABLE,
        0,
        0,
        0,
    );
    init_array(
        e,
        trees.addr() + BGSDistantTreeBlock::groups.off,
        TREE_GROUP_ARRAY_VTABLE,
        &[first.addr(), group.addr()],
    );
    init_array(
        e,
        trees.addr() + BGSDistantTreeBlock::trees_queued_to_hide.off,
        QUEUE_ARRAY_VTABLE,
        &[],
    );
    init_map(
        e,
        trees.addr() + BGSDistantTreeBlock::instances.off,
        TREE_INSTANCE_MAP_VTABLE,
        TREE_ID,
        instance.addr(),
    );
    init_map(
        e,
        trees.addr() + BGSDistantTreeBlock::groups_by_type.off,
        TREE_GROUP_MAP_VTABLE,
        1,
        group.addr(),
    );
    e.set(trees, BGSDistantTreeBlock::node, node);
    e.set(trees, BGSDistantTreeBlock::loaded, 1);
    e.set(trees, BGSDistantTreeBlock::attached, 1);
    let load = object(e);
    init_task_base(e, load.addr(), TREE_TASK_VTABLE);
    e.set(load, BGSDistantTreeBlockLoadTask::block, trees);
    e.set(load, BGSDistantTreeBlockLoadTask::finished_queuing, 1);
    e.set(
        load,
        BGSDistantTreeBlockLoadTask::level,
        e.get(node, BGSTerrainNode::level),
    );
    e.set(
        load,
        BGSDistantTreeBlockLoadTask::x,
        e.get(node, BGSTerrainNode::base_x) as i32 as u32,
    );
    e.set(
        load,
        BGSDistantTreeBlockLoadTask::y,
        e.get(node, BGSTerrainNode::base_y) as i32 as u32,
    );
    e.set(load, BGSDistantTreeBlockLoadTask::canceled, 0);
    e.set(load, BGSDistantTreeBlockLoadTask::file_exists, 1);
    e.set(trees, BGSDistantTreeBlock::load_task, load);
}

pub fn scene_object(e: &mut Engine, children: &[Ptr]) -> Ptr {
    let node = storage(e, 0x1f0);
    e.mem.set_u32(node, NODE_VTABLE);
    e.mem.set_u32(node + 4, 6);
    e.mem.set_u32(node + 0x30, 0x31);
    e.mem.set_u32(node + 0x18, 0);
    let buffer = storage(e, 4 * children.len() as u32);
    for (index, child) in children.iter().enumerate() {
        e.mem.set_u32(buffer + index as u32 * 4, child.addr());
        e.mem.set_u32(child.addr() + 0x18, node);
    }
    e.mem.set_u32(node + 0xa0, buffer);
    let count = children.len() as u16;
    e.mem.set_u16(node + 0xa4, count);
    e.mem.set_u16(node + 0xa6, count);
    e.mem.set_u16(node + 0xa8, count);
    e.mem.set_u16(node + 0xaa, 1);
    Ptr::new(node)
}

pub fn shape(e: &mut Engine) -> Ptr {
    let shape = storage(e, 0x140);
    e.mem.set_u32(shape, SHAPE_VTABLE);
    e.mem.set_u32(shape + 4, 8);
    e.mem.set_u32(shape + 0x18, 0);
    e.mem.set_u32(shape + 0x30, 0x31);
    e.mem.set_u32(shape + 0xc8, 3);
    e.mem.set_u8(shape + 0xcd, 0);
    Ptr::new(shape)
}

fn init_array(e: &mut Engine, at: u32, vtable: u32, items: &[u32]) {
    const CAPACITY: u32 = 16;
    let data = storage(e, 4 * CAPACITY);
    for (i, &item) in items.iter().enumerate() {
        e.mem.set_u32(data + i as u32 * 4, item);
    }
    initialize_array(e, at, vtable, data, items.len() as u32, CAPACITY);
}

fn initialize_array(e: &mut Engine, at: u32, vtable: u32, data: u32, size: u32, capacity: u32) {
    let array = Ptr::new(at);
    e.set(array, SimpleArray::vtable, vtable);
    e.set(array, SimpleArray::data, data);
    e.set(array, SimpleArray::size, size);
    e.set(array, SimpleArray::capacity, capacity);
}

fn init_map(e: &mut Engine, at: u32, vtable: u32, key: u32, value: u32) {
    const BUCKETS: u32 = 7;
    let buckets = e.mem.alloc(4 * BUCKETS);
    e.mem.write(buckets, &[0; 4 * BUCKETS as usize]);
    let item = object(e);
    e.set(item, TreeMapItem::next, Ptr::NULL);
    e.set(item, TreeMapItem::key, key);
    e.set(item, TreeMapItem::value, value);
    e.mem.set_u32(buckets + 4 * (key % BUCKETS), item.addr());
    let map = Ptr::new(at);
    e.set(map, TreeMap::vtable, vtable);
    e.set(map, TreeMap::bucket_count, BUCKETS);
    e.set(map, TreeMap::buckets, Ptr::new(buckets));
    e.set(map, TreeMap::size, 1);
}

fn append_list(e: &mut Engine, mut at: u32, value: u32) {
    if value == 0 {
        return;
    }
    loop {
        let next = e.mem.u32(at + 4);
        if next == 0 {
            break;
        }
        at = next;
    }
    if e.mem.u32(at) != 0 {
        let next = object::<SimpleList>(e);
        e.set(next, SimpleList::next, Ptr::NULL);
        e.mem.set_u32(at + 4, next.addr());
        at = next.addr();
    }
    e.mem.set_u32(at, value);
}

fn remove_list(e: &mut Engine, head: u32, value: u32) {
    if value == 0 {
        return;
    }
    let mut previous = 0;
    let mut at = head;
    while at != 0 {
        let next = e.mem.u32(at + 4);
        if e.mem.u32(at) == value {
            if previous != 0 {
                e.mem.set_u32(previous + 4, next);
                e.mem.free(at);
            } else if next != 0 {
                e.mem.set_u32(head, e.mem.u32(next));
                e.mem.set_u32(head + 4, e.mem.u32(next + 4));
                e.mem.free(next);
            } else {
                e.mem.set_u32(head, 0);
            }
            return;
        }
        previous = at;
        at = next;
    }
}

pub fn append_word(e: &mut Engine, a: &[u32]) -> Ret {
    let array = Ptr::new(a[0]);
    let len = e.get(array, SimpleArray::size);
    let capacity = e.get(array, SimpleArray::capacity);
    let mut data = e.get(array, SimpleArray::data);
    if len == capacity {
        let new_capacity = capacity.saturating_mul(2).max(1);
        let new_data = storage(e, 4 * new_capacity);
        for i in 0..len {
            e.mem.set_u32(new_data + 4 * i, e.mem.u32(data + 4 * i));
        }
        if data != 0 {
            e.mem.free(data);
        }
        e.set(array, SimpleArray::data, new_data);
        e.set(array, SimpleArray::capacity, new_capacity);
        data = new_data;
    }
    e.mem.set_u32(data + 4 * len, e.mem.u32(a[1]));
    e.set(array, SimpleArray::size, len + 1);
    len.into_ret()
}

pub fn decrement(e: &mut Engine, a: &[u32]) -> Ret {
    let count = e.mem.u32(a[0]).wrapping_sub(1);
    e.mem.set_u32(a[0], count);
    count.into_ret()
}

fn install_services(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, decrement);
    e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        old.into_ret()
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| storage(e, a[1]).into_ret());
    ni_allocator(e, storage);
    e.register(LIST_APPEND, |e, a| {
        append_list(e, a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(LIST_REMOVE_ITEM, |e, a| {
        remove_list(e, a[0], e.mem.u32(a[1]));
        Ret::default()
    });
    e.register(APPEND_WORD, append_word);
    e.register(AS_NODE, |_, a| a[0].into_ret());
    e.register(AS_SHAPE, |_, a| a[0].into_ret());
    e.register(NOT_NODE, |_, _| 0u32.into_ret());
    e.register(GET_WORLD_NAME, |_, _| WORLD_NAME.into_ret());
    e.register(ALLOCATE_FIXTURE_ARRAY, |e, a| {
        storage(e, 4 * a[1]).into_ret()
    });
    e.register(FREE_FIXTURE_ARRAY, |e, a| {
        e.mem.free(a[1]);
        Ret::default()
    });
}

fn install_data(e: &mut Engine) {
    e.map(0x011d_8000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    for address in [
        WATER_LOD_SWITCH,
        WATER_LOD_SETTING,
        GRIDS_TO_LOAD,
        MODEL_LOADER,
        TASK_MANAGER,
        TREE_SHADER_TEXTURE,
    ] {
        e.map(address, 12);
    }

    for (at, value) in [
        (SPLIT_DISTANCE_MULT, 1.5),
        (MORPH_START_DISTANCE_MULT, 0.8),
        (MORPH_END_DISTANCE_MULT, 1.1),
        (BLOCK_LOAD_DISTANCE, 95_000.0),
        (BLOCK_LOAD_DISTANCE_LOW, 35_000.0),
        (TREE_LOAD_DISTANCE, 70_000.0),
        (DETAIL_TEXTURE_SCALE, 3.0),
    ] {
        e.mem.set_f32(at + 4, value);
    }
    e.mem.set_u32(GRIDS_TO_LOAD + 4, 5);
    e.mem.set_u32(TEXTURE_FADE_TIME + 4, 250);
    e.mem.set_u8(KEEP_LOW_DETAIL_TERRAIN + 4, 1);
    e.mem.set_u8(WATER_LOD_SETTING + 4, 1);
    e.mem.set_u8(TERRAIN_UPDATE_ENABLED, 1);
    e.mem.set_u8(UPDATE_TERRAIN_SETTING + 4, 1);
    e.mem.set_u8(UPDATE_OBJECTS_SETTING + 4, 1);
    e.mem.set_u8(UPDATE_TREES_SETTING + 4, 1);

    // Numeric constants read from FalloutNV.exe 1.4.0.525.
    for (at, value) in [
        (0x0101_1588, 0.5),
        (0x0101_6968, 2048.0),
        (0x0101_7a10, 4096.0),
        (0x0101_db80, 4.0),
    ] {
        e.map(at, 8);
        e.mem.set_f64(at, value);
    }
    for (at, bits) in [
        (0x0101_2054, (-1.0f32).to_bits()),
        (0x0101_6248, 0.5f32.to_bits()),
        (0x0101_62c0, 2.0f32.to_bits()),
        (0x0101_6970, f32::MAX.to_bits()),
        (0x0102_efc4, f32::MIN_POSITIVE.to_bits()),
        (0x0106_e308, 0xbf7f_be77),
        (0x0106_e30c, 0xbf7f_be77),
    ] {
        e.map(at, 4);
        e.mem.set_u32(at, bits);
    }

    e.put_vtable(
        OBJECT_TASK_VTABLE,
        &[
            0x006f_6fb0,
            0x006f_71e0,
            0x006f_73d0,
            0x006f_71a0,
            0x006f_74b0,
            0x0048_3710,
            0x00c3_d440,
            0x00c3_cae0,
            0x006f_7070,
            0x0043_bde0,
            0x006f_7140,
            0x006f_c440,
        ],
    );
    e.put_vtable(
        TREE_TASK_VTABLE,
        &[
            0x006f_9470,
            0x006f_9570,
            0x006f_9610,
            0x006f_9540,
            0x006f_9640,
            0x0048_3710,
            0x00c3_d440,
            0x00c3_cae0,
            0x006f_94c0,
            0x0043_bde0,
            0x006f_94e0,
            0x006f_c440,
        ],
    );
    e.put_vtable(
        CHUNK_TASK_VTABLE,
        &[
            0x006f_bae0,
            0x006f_bd00,
            0x006f_c020,
            0x006f_bcd0,
            0x006f_c400,
            0x0048_3710,
            0x00c3_d440,
            0x00c3_cae0,
            0x006f_bbd0,
            0x0043_bde0,
            0x006f_7140,
            0x006f_c440,
        ],
    );
    e.put_vtable(
        TREE_INSTANCE_MAP_VTABLE,
        &[
            0x006f_96e0,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x006f_99e0,
            0x0048_b500,
        ],
    );
    e.put_vtable(
        TREE_GROUP_MAP_VTABLE,
        &[
            0x006f_9710,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x006f_99e0,
            0x0048_b500,
        ],
    );
    e.put_vtable(
        TREE_INSTANCE_MAP_BASE_VTABLE,
        &[
            0x006f_9d30,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x00ec_60fa,
            0x00ec_60fa,
        ],
    );
    e.put_vtable(
        TREE_GROUP_MAP_BASE_VTABLE,
        &[
            0x006f_9d60,
            0x006c_6a60,
            0x006b_81d0,
            0x0086_3840,
            0x0045_34f0,
            0x00ec_60fa,
            0x00ec_60fa,
        ],
    );
    e.put_vtable(
        TREE_INSTANCE_ARRAY_VTABLE,
        &[0x006f_9cd0, 0x006b_3780, 0x006d_b090, 0x006f_9850],
    );
    e.put_vtable(
        TREE_GROUP_ARRAY_VTABLE,
        &[0x006f_9d00, 0x0082_25d0, 0x006d_b090, 0x0084_b630],
    );
    e.put_vtable(
        TREE_TYPE_ARRAY_VTABLE,
        &[0x006f_a130, 0x006b_3780, 0x006d_b090, 0x006f_9850],
    );

    let mut node_slots = [0; 0x40];
    node_slots[slot_index(SLOT_AS_NODE)] = AS_NODE;
    e.put_vtable(NODE_VTABLE, &node_slots);
    let mut shape_slots = [0; 0x40];
    shape_slots[slot_index(SLOT_AS_NODE)] = NOT_NODE;
    shape_slots[slot_index(SLOT_AS_GEOMETRY)] = AS_SHAPE;
    shape_slots[slot_index(SLOT_AS_SEGMENTED_TRI_SHAPE)] = AS_SHAPE;
    e.put_vtable(SHAPE_VTABLE, &shape_slots);
    let mut world_slots = [0; 0x4d];
    world_slots[slot_index(SLOT_FORM_NAME)] = GET_WORLD_NAME;
    e.put_vtable(WORLD_VTABLE, &world_slots);
    e.put_vtable(
        QUEUE_ARRAY_VTABLE,
        &[0, ALLOCATE_FIXTURE_ARRAY, FREE_FIXTURE_ARRAY],
    );
    e.map(WORLD_NAME, 10);
    e.mem.write(WORLD_NAME, b"Wasteland\0");
}

pub const SLOT_DELETE_THIS: u32 = 0x4;
pub const SLOT_PROPERTY_KIND: u32 = 0x8c;
pub const SLOT_UPDATE_DOWNWARD: u32 = 0xa4;
pub const SLOT_APPLY_PROPERTIES: u32 = 0xb0;
pub const SLOT_UPDATE_UPWARD: u32 = 0xfc;
pub const SLOT_TEST_FRUSTUM: u32 = 0x9c;

pub fn slot_index(offset: u32) -> usize {
    (offset / WORD_SIZE) as usize
}

pub fn free_allocation(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.free(a[1]);
    Ret::default()
}
