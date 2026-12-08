use super::{
    array_len, array_slot, assign_scene_pointer, delete_terrain_allocation, held,
    with_heap_context, with_heap_context_at,
};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Layout, Ptr};

use super::calls::{
    ADDITIONAL_DATA_CONSTRUCT, ADDITIONAL_DATA_SET_BLOCK, ADDITIONAL_DATA_SET_BLOCK_COUNT,
    ADDITIONAL_DATA_SET_STREAM, ALPHA_SET_BLENDING, ALPHA_SET_TESTING, ALPHA_SET_TEST_FUNCTION,
    ALPHA_SET_THRESHOLD, ARRAY_APPEND_WORD, BOUND_CONSTRUCT, BS_FILE_READ,
    CLEAR_TREES_QUEUED_TO_HIDE, DESTROY_ELEMENTS, DISTANT_TREE_CONSTRUCT, FILE_FINDER_GET_FILE,
    FILE_FINDER_GET_FILE_OV2, GEOMETRY_DATA_SET_SHARED, LOD_TREES_OBJECT, MAP_REMOVE_ALL,
    NI_ALPHA_PROPERTY_CONSTRUCT, NI_AV_OBJECT_ATTACH_PROPERTY, NI_TRI_SHAPE_DATA_CONSTRUCT,
    PRINT_WARNING, QUEUED_FILE_CANCEL, QUEUED_FILE_CHECK_FINISHED, QUEUED_FILE_DONE,
    QUEUED_FILE_ENTRY_CONSTRUCT, QUEUED_FILE_ENTRY_DESTRUCT, QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
    QUEUED_FILE_ENTRY_SET_FILE_NAME, RESIZABLE_TRI_SHAPE_CONSTRUCT, SAME_WORD,
    SECURITY_CHECK_COOKIE, SET_DATA_STREAM_COUNT, SET_TREE_SHADER_INSTANCE,
    SHADER_MANAGER_PREPARE_OBJECT, SHADER_PROPERTY_TYPE, SPRINTF_S, TES_CREATE_TEXTURE_IMAGE,
    TWO_SIDED_PROPERTY_CONSTRUCT, TWO_SIDED_SET_MODE,
};
use super::layout::*;
use super::FAMILY;
use super::{init_update_data, read_world_name, world_names};
use crate::culling::layout::{NiBound, NiPoint3};
use crate::native::{float_precision, Real};
use crate::{
    ai, animation, cell_refs, crt, culling, dispatch, draw_f, extra_data, game_update, interface,
    pathing, scene, scripts,
};

const ADD_TREE_LINE: u32 = 0x14b;
const READ_TREE_BLOCK_LINE: u32 = 0x204;
const READ_TREE_TYPES_LINE: u32 = 0x27e;
const ALLOCATE_TYPE_LINE: u32 = 0x95;
const ATTACH_TREE_BLOCK_LINE: u32 = 0x240;
const ADDITIONAL_GEOMETRY_DATA_SIZE: u32 = 0x2c;
const TRI_SHAPE_DATA_SIZE: u32 = 0x58;
const TWO_SIDED_PROPERTY_SIZE: u32 = 0x24;
const RESIZABLE_TRI_SHAPE_SIZE: u32 = 0xd8;
const DISTANT_TREE_SHADER_PROPERTY_SIZE: u32 = 0x68;
const TREE_FILE_OPEN_BUFFER: u32 = 0x800;
const TREE_VERTEX_SHIFT: u32 = 3;
const TREE_TRIANGLE_SHIFT: u32 = 2;
const VERTICES_PER_TREE: u32 = 1 << TREE_VERTEX_SHIFT;
const VERTICES_PER_QUAD: u16 = 4;
const INDICES_PER_TRIANGLE: u32 = 3;
const INDICES_PER_QUAD: usize = 2 * INDICES_PER_TRIANGLE as usize;
const GROUP_BOUND_FRAME_SIZE: u32 = 0x70;
const LOCAL_BOUND_OFFSET: u32 = 0x48;
const MIN_INSTANCE_OFFSET: u32 = 0x58;
const MAX_INSTANCE_OFFSET: u32 = 0x30;
const BOUND_CENTER_OFFSET: u32 = 0x64;
const GROUP_EXTENT_OFFSET: u32 = 0x20;
const HALF_GROUP_EXTENT_OFFSET: u32 = 0x14;
const RADIUS_VECTOR_OFFSET: u32 = 8;
const ATTACH_TREE_FRAME_SIZE: u32 = 0x44;
const ATTACH_BOUND_OFFSET: u32 = 0x28;
const BOUND_WORD_OFFSETS: [u32; 4] = [
    NiPoint3::x.off,
    NiPoint3::y.off,
    NiPoint3::z.off,
    NiBound::m_fRadius.off,
];

const TREE_BILLBOARD_NORMAL_X: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
const MISSING_TREE_ATLAS_MESSAGE: u32 = 0x0106_dd94;
const TREE_ATLAS_PATH_FORMAT: u32 = 0x0106_ddb8;
const DLC4_TREE_ATLAS_NAME: u32 = 0x0106_dddc;
const DLC4_WORLD_PREFIX: u32 = 0x0106_ddf0;
const DEFAULT_TREE_ATLAS_NAME: u32 = 0x0106_ddf8;
const TREE_LIST_PATH_FORMAT: u32 = 0x0106_de08;
const UNKNOWN_TREE_TYPE_MESSAGE: u32 = 0x0106_de40;
const TREE_BLOCK_PATH_FORMAT: u32 = 0x0106_de90;
const TREE_TASK_DESCRIPTION_FORMAT: u32 = 0x0106_df00;
const SECURITY_COOKIE: u32 = 0x011c_16bc;

const TREE_SOURCE: u32 = 0x0106_dd30;
const MAX_INSTANCES: u32 = 0x00bb_6030;

fn array_word(e: &mut Engine, array: Ptr<SimpleArray>, index: u32) -> u32 {
    let at = array_slot(e, array, index);
    e.mem.u32(at)
}

fn record_at<T>(e: &mut Engine, array: Ptr<SimpleArray>, index: u32) -> Ptr<T> {
    typed_call!(
        pathing::FAMILY,
        0x006b_3120,
        pathing::smoother_pov::edge_vert_at(e, array.cast(), index)
    )
    .cast()
}

fn clear_array(e: &mut Engine, array: Ptr<SimpleArray>) {
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, array.cast(), 1)
    );
}

fn manager_for_tree_block(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) -> u32 {
    let member = typed_call!(
        ai::FAMILY,
        0x0080_41a0,
        ai::actor_frame::generic_location(e, this.cast())
    );
    held(e, Ptr::new(member))
}

// Typed from 006f7a60
pub fn set_shader_texture(e: &mut Engine, texture: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(TREE_SHADER_TEXTURE), Ptr::new(texture))
    );
}

// Typed from 006f83f0
pub fn release_static_data(e: &mut Engine) {
    let mut index = 0;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, TREE_TYPES)) {
        let item = typed_call!(
            pathing::FAMILY,
            0x006b_3120,
            pathing::smoother_pov::edge_vert_at(e, Ptr::new(TREE_TYPES), index)
        );
        let at = item.byte_add(TreeType::geometry.off);
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, at, Ptr::NULL)
        );
        index += 1;
    }
    for at in [TREE_SHARED_STENCIL, TREE_SHARED_ALPHA, TREE_ATLAS_TEXTURE] {
        typed_call!(
            scene::FAMILY,
            0x0066_b0d0,
            scene::helpers::pointer_assign(e, Ptr::new(at), Ptr::NULL)
        );
    }
    typed_call!(FAMILY, 0x006f_7a60, set_shader_texture(e, 0));
    e.set_global(TREE_STATIC_DATA_LOADED, 0u8);
}

fn set_instance_hidden(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlock>,
    id: u32,
    hidden: u8,
) -> bool {
    e.with_stack(WORD_SIZE, |e, result| {
        e.mem.set_u32(result.addr(), 0);
        let map = this.byte_add(BGSDistantTreeBlock::instances.off);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, map.cast(), id, result.cast())
        );
        if found == 0 {
            return false;
        }
        let instance = Ptr::new(e.mem.u32(result.addr()));
        e.set(instance, TreeInstance::hidden, hidden);
        let group = e.get(instance, TreeInstance::group);
        let groups = this.addr().wrapping_add(BGSDistantTreeBlock::groups.off);
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, groups, group)
        );
        let group = Ptr::new(e.mem.u32(slot));
        e.set(group, TreeGroup::shader_current, 0);
        true
    })
}

// Typed from 006f9230
pub fn hide_instance(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>, id: u32, queue: u8) {
    if !set_instance_hidden(e, this, id, 1) && queue != 0 {
        e.with_stack(WORD_SIZE, |e, argument| {
            e.mem.set_u32(argument.addr(), id);
            let queue = this
                .addr()
                .wrapping_add(BGSDistantTreeBlock::trees_queued_to_hide.off);
            e.call(ARRAY_APPEND_WORD, &args![queue, argument]);
        });
    }
}

// Typed from 006f92a0
pub fn show_instance(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>, id: u32) {
    set_instance_hidden(e, this, id, 0);
}

// Typed from 006f9c70
pub fn clear_tree_types(e: &mut Engine, this: Ptr<SimpleArray>, free: u8) {
    let data = e.get(this, SimpleArray::data);
    if data == 0 {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    typed_call!(FAMILY, 0x006f_a090, destroy_tree_types(e, this, data, size));
    if free != 0 {
        typed_call!(
            pathing::FAMILY,
            0x006a_8500,
            pathing::search::free_data(e, this)
        );
        e.set(this, SimpleArray::data, 0);
        e.set(this, SimpleArray::capacity, 0);
    }
    e.set(this, SimpleArray::size, 0);
}

// Typed from 006f9060
pub fn construct_tree_type(e: &mut Engine, this: Ptr<TreeType>) -> Ptr<TreeType> {
    let geometry = this.byte_add(TreeType::geometry.off);
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, geometry, Ptr::NULL)
    );
    this
}

// Typed from 006f9080
pub fn destroy_tree_type(e: &mut Engine, this: Ptr<TreeType>) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, this.byte_add(TreeType::geometry.off))
    );
}

// Typed from 006f9d90
pub fn assign_tree_type(
    e: &mut Engine,
    this: Ptr<TreeType>,
    source: Ptr<TreeType>,
) -> Ptr<TreeType> {
    e.set(this, TreeType::id, e.get(source, TreeType::id));
    for offset in (TreeType::width.off..TreeType::geometry.off).step_by(4) {
        let bits = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(offset)));
        e.mem.set_u32(this.addr().wrapping_add(offset), bits);
    }
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(
            e,
            this.byte_add(TreeType::geometry.off),
            source.byte_add(TreeType::geometry.off)
        )
    );
    this
}

fn array_element(e: &Engine, this: Ptr<SimpleArray>, index: u32, stride: u32) -> u32 {
    e.get(this, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(stride))
}

// Typed from 006f9c20
pub fn append_tree_type(e: &mut Engine, this: Ptr<SimpleArray>, item: Ptr<TreeType>) -> u32 {
    let index = typed_call!(
        pathing::FAMILY,
        0x006b_4060,
        pathing::search::next_slot(e, this)
    );
    let at = array_element(e, this, index, TreeType::SIZE);
    typed_call!(FAMILY, 0x006f_9ff0, construct_tree_types(e, this, at, 1));
    let at = array_element(e, this, index, TreeType::SIZE);
    typed_call!(FAMILY, 0x006f_9d90, assign_tree_type(e, Ptr::new(at), item));
    index
}

// Typed from 006fa180
pub fn init_tree_type_array(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    pathing::search::init_array(e, this, capacity, size, |e, buffer, size| {
        typed_call!(
            FAMILY,
            0x006f_9ff0,
            construct_tree_types(e, this, buffer, size)
        );
    });
}

// Typed from 006fa100
pub fn construct_tree_type_array(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, TREE_TYPE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006f_a180, init_tree_type_array(e, this, 0, 0));
    this
}

// Typed from 006f9ff0
pub fn construct_tree_types(e: &mut Engine, _this: Ptr<SimpleArray>, buffer: u32, count: u32) {
    for index in 0..count {
        let at = buffer.wrapping_add(index.wrapping_mul(TreeType::SIZE));
        let place = typed_call!(
            pathing::FAMILY,
            0x006e_6da0,
            pathing::placement_new::placement_new(e, TreeType::SIZE, at)
        );
        if place != 0 {
            typed_call!(FAMILY, 0x006f_9060, construct_tree_type(e, Ptr::new(place)));
        }
    }
}

fn delete_if_requested<T>(e: &mut Engine, this: Ptr<T>, flags: u32) -> Ptr<T> {
    if flags & DELETE_STORAGE != 0 {
        delete_terrain_allocation(e, this);
    }
    this
}

// Typed from 006fa0d0
pub fn delete_tree_type(e: &mut Engine, this: Ptr<TreeType>, flags: u32) -> Ptr<TreeType> {
    typed_call!(FAMILY, 0x006f_9080, destroy_tree_type(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006fa090
pub fn destroy_tree_types(e: &mut Engine, _this: Ptr<SimpleArray>, buffer: u32, count: u32) {
    for index in 0..count {
        let at = buffer.wrapping_add(index.wrapping_mul(TreeType::SIZE));
        typed_call!(FAMILY, 0x006f_a0d0, delete_tree_type(e, Ptr::new(at), 0));
    }
}

// Typed from 006fa130
pub fn delete_tree_type_array(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(
        FAMILY,
        0x006f_a160,
        super::runs::drop_tree_type_array(e, this)
    );
    delete_if_requested(e, this, flags)
}

fn construct_map(e: &mut Engine, this: Ptr<TreeMap>, buckets: u32, vtable: u32) -> Ptr<TreeMap> {
    e.set(this, TreeMap::vtable, vtable);
    e.set(this, TreeMap::bucket_count, buckets);
    e.set(this, TreeMap::size, 0);
    if buckets != 0 {
        let data = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, buckets.wrapping_mul(WORD_SIZE))
        );
        e.set(this, TreeMap::buckets, data.cast());
        let bytes = e.get(this, TreeMap::bucket_count).wrapping_mul(WORD_SIZE);
        typed_call!(
            crt::FAMILY,
            0x00ec_61c0,
            crt::mem::memset(e, data.addr(), 0, bytes)
        );
    }
    this
}

// Typed from 006f98c0
pub fn construct_instance_map_base(
    e: &mut Engine,
    this: Ptr<TreeMap>,
    buckets: u32,
) -> Ptr<TreeMap> {
    construct_map(e, this, buckets, TREE_INSTANCE_MAP_BASE_VTABLE)
}

// Typed from 006f9a00
pub fn construct_group_map_base(e: &mut Engine, this: Ptr<TreeMap>, buckets: u32) -> Ptr<TreeMap> {
    construct_map(e, this, buckets, TREE_GROUP_MAP_BASE_VTABLE)
}

// Typed from 006f9680
pub fn construct_instance_map(e: &mut Engine, this: Ptr<TreeMap>, buckets: u32) -> Ptr<TreeMap> {
    typed_call!(
        FAMILY,
        0x006f_98c0,
        construct_instance_map_base(e, this, buckets)
    );
    e.set(this, TreeMap::vtable, TREE_INSTANCE_MAP_VTABLE);
    this
}

// Typed from 006f96b0
pub fn construct_group_map(e: &mut Engine, this: Ptr<TreeMap>, buckets: u32) -> Ptr<TreeMap> {
    typed_call!(
        FAMILY,
        0x006f_9a00,
        construct_group_map_base(e, this, buckets)
    );
    e.set(this, TreeMap::vtable, TREE_GROUP_MAP_VTABLE);
    this
}

fn destroy_map(e: &mut Engine, this: Ptr<TreeMap>, vtable: u32) {
    e.set(this, TreeMap::vtable, vtable);
    let buckets = e.get(this, TreeMap::buckets);
    if !buckets.is_null() {
        delete_terrain_allocation(e, buckets);
    }
}

// Typed from 006f99a0
pub fn destroy_instance_map_base(e: &mut Engine, this: Ptr<TreeMap>) {
    destroy_map(e, this, TREE_INSTANCE_MAP_BASE_VTABLE);
}

// Typed from 006f9be0
pub fn destroy_group_map_base(e: &mut Engine, this: Ptr<TreeMap>) {
    destroy_map(e, this, TREE_GROUP_MAP_BASE_VTABLE);
}

// Typed from 006f9940
pub fn destroy_instance_map(e: &mut Engine, this: Ptr<TreeMap>) {
    e.set(this, TreeMap::vtable, TREE_INSTANCE_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006f_99a0, destroy_instance_map_base(e, this));
}

// Typed from 006f9b80
pub fn destroy_group_map(e: &mut Engine, this: Ptr<TreeMap>) {
    e.set(this, TreeMap::vtable, TREE_GROUP_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    typed_call!(FAMILY, 0x006f_9be0, destroy_group_map_base(e, this));
}

// Typed from 006f96e0
pub fn delete_instance_map(e: &mut Engine, this: Ptr<TreeMap>, flags: u32) -> Ptr<TreeMap> {
    typed_call!(FAMILY, 0x006f_9940, destroy_instance_map(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9710
pub fn delete_group_map(e: &mut Engine, this: Ptr<TreeMap>, flags: u32) -> Ptr<TreeMap> {
    typed_call!(FAMILY, 0x006f_9b80, destroy_group_map(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9d30
pub fn delete_instance_map_base(e: &mut Engine, this: Ptr<TreeMap>, flags: u32) -> Ptr<TreeMap> {
    typed_call!(FAMILY, 0x006f_99a0, destroy_instance_map_base(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9d60
pub fn delete_group_map_base(e: &mut Engine, this: Ptr<TreeMap>, flags: u32) -> Ptr<TreeMap> {
    typed_call!(FAMILY, 0x006f_9be0, destroy_group_map_base(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9a80
pub fn set_map_value(e: &mut Engine, this: Ptr<TreeMap>, key: u32, value: u32) {
    let address = this.addr();
    let bucket = e.vcall(address, SLOT_MAP_BUCKET, &args![key]).u32();
    let bucket_at = |e: &Engine| {
        e.get(this, TreeMap::buckets)
            .addr()
            .wrapping_add(bucket.wrapping_mul(WORD_SIZE))
    };
    let mut item = Ptr::new(e.mem.u32(bucket_at(e)));
    while !item.is_null() {
        let item_key = e.get(item, TreeMapItem::key);
        if e.vcall(address, SLOT_MAP_KEYS_EQUAL, &args![key, item_key])
            .u8()
            != 0
        {
            e.vcall(address, SLOT_MAP_CLEAR_VALUE, &args![item]);
            e.vcall(address, SLOT_MAP_SET_VALUE, &args![item, key, value]);
            return;
        }
        item = e.get(item, TreeMapItem::next);
    }
    let item = e
        .vcall(address, SLOT_MAP_NEW_ITEM, &args![])
        .ptr::<TreeMapItem>();
    e.vcall(address, SLOT_MAP_SET_VALUE, &args![item, key, value]);
    let at = bucket_at(e);
    e.set(item, TreeMapItem::next, Ptr::new(e.mem.u32(at)));
    e.mem.set_u32(at, item.addr());
    e.set(
        this,
        TreeMap::size,
        e.get(this, TreeMap::size).wrapping_add(1),
    );
}

// Typed from 006f9870
pub fn construct_group_array(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, TREE_GROUP_ARRAY_VTABLE);
    typed_call!(
        pathing::FAMILY,
        0x006b_3eb0,
        pathing::search::init_vertices(e, this, 0, 0)
    );
    this
}

// Typed from 006f98a0
pub fn destroy_group_array(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, TREE_GROUP_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this.cast(), 1)
    );
}

// Typed from 006f9d00
pub fn delete_group_array(e: &mut Engine, this: Ptr<SimpleArray>, flags: u32) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006f_98a0, destroy_group_array(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9740
pub fn construct_instance_array(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    e.set(this, SimpleArray::vtable, TREE_INSTANCE_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006f_9f60, init_instance_array(e, this, 0, 0));
    this
}

// Typed from 006f9770
pub fn destroy_instance_array(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.set(this, SimpleArray::vtable, TREE_INSTANCE_ARRAY_VTABLE);
    typed_call!(
        dispatch::FAMILY,
        0x0084_54f0,
        dispatch::refs::array_clear(e, this.cast(), 1)
    );
}

// Typed from 006f9cd0
pub fn delete_instance_array(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    flags: u32,
) -> Ptr<SimpleArray> {
    typed_call!(FAMILY, 0x006f_9770, destroy_instance_array(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f9f60
pub fn init_instance_array(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, size: u32) {
    pathing::search::init_array(e, this, capacity, size, |e, buffer, size| {
        typed_call!(
            FAMILY,
            0x006f_9e10,
            construct_instances(e, this, buffer, size)
        );
    });
}

// Typed from 006f9e10
pub fn construct_instances(e: &mut Engine, _this: Ptr<SimpleArray>, buffer: u32, count: u32) {
    for index in 0..count {
        let at = buffer.wrapping_add(index.wrapping_mul(TreeInstance::SIZE));
        let place = typed_call!(
            pathing::FAMILY,
            0x006e_6da0,
            pathing::placement_new::placement_new(e, TreeInstance::SIZE, at)
        );
        if place != 0 {
            e.call(BOUND_CONSTRUCT, &args![place]);
        }
    }
}

// Typed from 006f9eb0
pub fn resize_instance_buffer(e: &mut Engine, this: Ptr<SimpleArray>, capacity: u32, count: u32) {
    let address = this.addr();
    let old = e.get(this, SimpleArray::data);
    if old == 0 {
        let buffer = e
            .vcall(address, SLOT_ARRAY_ALLOCATE, &args![capacity])
            .u32();
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else if count == e.get(this, SimpleArray::capacity) {
        let buffer = e
            .vcall(address, SLOT_ARRAY_RESIZE, &args![old, capacity])
            .u32();
        e.set(this, SimpleArray::data, buffer);
    } else {
        let buffer = e
            .vcall(address, SLOT_ARRAY_ALLOCATE, &args![capacity])
            .u32();
        let source = e.get(this, SimpleArray::data);
        typed_call!(
            pathing::FAMILY,
            0x006d_c640,
            pathing::arrays::move_dc640(e, this.cast(), buffer, source, count)
        );
        typed_call!(
            pathing::FAMILY,
            0x006a_8500,
            pathing::search::free_data(e, this)
        );
        e.set(this, SimpleArray::data, buffer);
    }
}

// Typed from 006f9790
pub fn set_instance_capacity(e: &mut Engine, this: Ptr<SimpleArray>, count: u32) {
    if count == e.get(this, SimpleArray::capacity) {
        return;
    }
    let size = e.get(this, SimpleArray::size);
    if count < size {
        let start = array_element(e, this, count, TreeInstance::SIZE);
        e.call(DESTROY_ELEMENTS, &args![this, start, size - count]);
        e.set(this, SimpleArray::size, count);
    }
    let size = e.get(this, SimpleArray::size);
    typed_call!(
        FAMILY,
        0x006f_9eb0,
        resize_instance_buffer(e, this, count, size)
    );
    e.set(this, SimpleArray::capacity, count);
}

// Typed from 006f9800
pub fn append_instance(e: &mut Engine, this: Ptr<SimpleArray>, item: Ptr<TreeInstance>) -> u32 {
    let index = typed_call!(
        pathing::FAMILY,
        0x006b_4060,
        pathing::search::next_slot(e, this)
    );
    let at = array_element(e, this, index, TreeInstance::SIZE);
    typed_call!(FAMILY, 0x006f_9e10, construct_instances(e, this, at, 1));
    let at = array_element(e, this, index, TreeInstance::SIZE);
    for offset in (0..TreeInstance::SIZE).step_by(4) {
        let word = e.mem.u32(item.addr().wrapping_add(offset));
        e.mem.set_u32(at.wrapping_add(offset), word);
    }
    index
}

// Typed from 006f9850
pub fn reallocate_instances(
    e: &mut Engine,
    _this: Ptr<SimpleArray>,
    buffer: u32,
    count: u32,
) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0042_f5d0,
        extra_data::arrays::reallocate(e, buffer, count.wrapping_mul(TreeInstance::SIZE))
    )
}

// Typed from 006f8650
pub fn construct_group(e: &mut Engine, this: Ptr<TreeGroup>) -> Ptr<TreeGroup> {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, this.byte_add(TreeGroup::geometry.off), Ptr::NULL)
    );
    typed_call!(
        FAMILY,
        0x006f_9740,
        construct_instance_array(e, this.at(TreeGroup::instances))
    );
    this
}

// Typed from 006f8830
pub fn destroy_group(e: &mut Engine, this: Ptr<TreeGroup>) {
    typed_call!(
        FAMILY,
        0x006f_9770,
        destroy_instance_array(e, this.at(TreeGroup::instances))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, this.byte_add(TreeGroup::geometry.off))
    );
}

// Typed from 006f8800
pub fn delete_group(e: &mut Engine, this: Ptr<TreeGroup>, flags: u32) -> Ptr<TreeGroup> {
    typed_call!(FAMILY, 0x006f_8830, destroy_group(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f86e0
pub fn clear_groups(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    let groups = this.at(BGSDistantTreeBlock::groups);
    let mut index = 0;
    while index < array_len(e, groups) {
        let group: Ptr<TreeGroup> = Ptr::new(array_word(e, groups, index));
        clear_array(e, group.at(TreeGroup::instances));
        let group: Ptr<TreeGroup> = Ptr::new(array_word(e, groups, index));
        if held(e, group.byte_add(TreeGroup::geometry.off)) != 0 {
            let manager = manager_for_tree_block(e, this);
            let parent = e.call(LOD_TREES_OBJECT, &args![manager]).u32();
            let group: Ptr<TreeGroup> = Ptr::new(array_word(e, groups, index));
            let geometry = held(e, group.byte_add(TreeGroup::geometry.off));
            e.vcall(parent, SLOT_DETACH_CHILD, &args![geometry]);
            let group: Ptr<TreeGroup> = Ptr::new(array_word(e, groups, index));
            assign_scene_pointer(e, group.byte_add(TreeGroup::geometry.off), 0);
        }
        let group = Ptr::new(array_word(e, groups, index));
        if !group.is_null() {
            typed_call!(FAMILY, 0x006f_8800, delete_group(e, group, 1));
        }
        index += 1;
    }
    clear_array(e, groups);
}

// Typed from 006f8470
pub fn add_tree(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlock>,
    tree_type: u32,
    instance: Ptr<TreeInstance>,
) {
    with_heap_context(e, HEAP_TREES, TREE_SOURCE, ADD_TREE_LINE, |e| {
        e.with_stack(WORD_SIZE, |e, group_slot| {
            let group_slot: Ptr<u32> = group_slot.cast();
            e.mem.set_u32(group_slot.addr(), 0);
            let types = Ptr::new(TREE_TYPES);
            let groups = this.at(BGSDistantTreeBlock::groups);
            let groups_by_type = this.at(BGSDistantTreeBlock::groups_by_type);
            let found = typed_call!(
                dispatch::FAMILY,
                0x0085_3130,
                dispatch::refs::map_lookup(e, groups_by_type.cast(), tree_type, group_slot)
            );
            let read_group = |e: &Engine| Ptr::<TreeGroup>::new(e.mem.u32(group_slot.addr()));
            let existing = read_group(e);
            let needs_group = found == 0 || existing.is_null() || {
                let size = array_len(e, existing.at(TreeGroup::instances));
                size == e.call(MAX_INSTANCES, &args![]).u32()
            };
            if needs_group {
                if tree_type >= array_len(e, types) {
                    e.call(PRINT_WARNING, &args![UNKNOWN_TREE_TYPE_MESSAGE, tree_type]);
                    return;
                }
                let block = typed_call!(
                    crt::FAMILY,
                    0x0040_1000,
                    crt::crt_a::operator_new(e, TreeGroup::SIZE)
                );
                let group = if block.is_null() {
                    Ptr::NULL
                } else {
                    typed_call!(FAMILY, 0x006f_8650, construct_group(e, block.cast()))
                };
                e.mem.set_u32(group_slot.addr(), group.addr());
                let tree_type_record = record_at(e, types, tree_type);
                e.set(read_group(e), TreeGroup::tree_type, tree_type_record);
                e.call(ARRAY_APPEND_WORD, &args![groups, group_slot]);
                let group = read_group(e);
                typed_call!(
                    FAMILY,
                    0x006f_9a80,
                    set_map_value(e, groups_by_type, tree_type, group.addr())
                );
                let index = array_len(e, groups).wrapping_sub(1);
                e.set(read_group(e), TreeGroup::index, index);
                let capacity = e.call(MAX_INSTANCES, &args![]).u32();
                let instances = read_group(e).at(TreeGroup::instances);
                typed_call!(
                    FAMILY,
                    0x006f_9790,
                    set_instance_capacity(e, instances, capacity)
                );
                e.set(read_group(e), TreeGroup::shader_current, 0);
            }
            let instances = read_group(e).at(TreeGroup::instances);
            typed_call!(FAMILY, 0x006f_9800, append_instance(e, instances, instance));
            let last = array_len(e, read_group(e).at(TreeGroup::instances)).wrapping_sub(1);
            let added = record_at(e, read_group(e).at(TreeGroup::instances), last);
            e.set(
                added,
                TreeInstance::group,
                e.get(read_group(e), TreeGroup::index),
            );
            e.set(added, TreeInstance::hidden, 0);
            let id = e.get(added, TreeInstance::id);
            let map = this.at(BGSDistantTreeBlock::instances);
            typed_call!(FAMILY, 0x006f_9a80, set_map_value(e, map, id, added.addr()));
        });
    });
}

// Typed from 006f8890
pub fn format_tree_block_path(e: &mut Engine, buffer: u32, world: u32, level: u32, x: u32, y: u32) {
    let x = ((x << 16) as i32) >> 16;
    let y = ((y << 16) as i32) >> 16;
    let (file_world, directory_world) = world_names(e, world);
    e.call(
        SPRINTF_S,
        &args![
            buffer,
            MAX_PATH,
            TREE_BLOCK_PATH_FORMAT,
            directory_world,
            file_world,
            level,
            x,
            y
        ],
    );
}

// Typed from 006f88e0
pub fn finish_tree_block(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    e.set(this, BGSDistantTreeBlock::loaded, 1);
    let node = e.get(this, BGSDistantTreeBlock::node);
    let manager = held(e, node.cast());
    typed_call!(
        game_update::FAMILY,
        0x0092_9260,
        game_update::cell_frame::terrain_set_flag(e, manager, 1)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x006f_74f0,
        cell_refs::queue::task_pointer_assign(e, this.addr(), 0)
    );
}

// Typed from 006f9300
pub fn hide_queued_trees(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    let queue = this.at(BGSDistantTreeBlock::trees_queued_to_hide);
    let mut index = 0;
    while index < array_len(e, queue) {
        let id = array_word(e, queue, index);
        typed_call!(FAMILY, 0x006f_9230, hide_instance(e, this, id, 0));
        index += 1;
    }
    e.call(CLEAR_TREES_QUEUED_TO_HIDE, &args![this]);
}

#[allow(clippy::too_many_arguments)]
// Typed from 006f9360
pub fn construct_load_task(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlockLoadTask>,
    block: Ptr<BGSDistantTreeBlock>,
    world: u32,
    x: u32,
    y: u32,
    level: u32,
    _unused: u32,
) -> Ptr<BGSDistantTreeBlockLoadTask> {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    e.call(QUEUED_FILE_ENTRY_CONSTRUCT, &args![this, BLOCK_FILE_TYPE]);
    e.set(this, BGSDistantTreeBlockLoadTask::vtable, TREE_TASK_VTABLE);
    e.set(this, BGSDistantTreeBlockLoadTask::block, block);
    e.set(this, BGSDistantTreeBlockLoadTask::finished_queuing, 0);
    e.set(this, BGSDistantTreeBlockLoadTask::x, x);
    e.set(this, BGSDistantTreeBlockLoadTask::y, y);
    e.set(this, BGSDistantTreeBlockLoadTask::level, level);
    e.set(this, BGSDistantTreeBlockLoadTask::canceled, 0);
    e.with_stack(PADDED_PATH_SIZE, |e, path| {
        typed_call!(
            FAMILY,
            0x006f_8890,
            format_tree_block_path(
                e,
                path.addr(),
                world,
                level,
                x & u32::from(u16::MAX),
                y & u32::from(u16::MAX)
            )
        );
        e.call(
            QUEUED_FILE_ENTRY_SET_FILE_NAME,
            &args![this, path.addr() + DATA_PATH_PREFIX_LEN],
        );
    });
    e.call(
        QUEUED_FILE_ENTRY_FIND_FILE_ENTRY,
        &args![this, DEFAULT_ARCHIVE],
    );
    e.set(this, BGSDistantTreeBlockLoadTask::file_exists, 0);
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
    this
}

// Typed from 006f94a0
pub fn destroy_load_task(e: &mut Engine, this: Ptr<BGSDistantTreeBlockLoadTask>) {
    e.set(this, BGSDistantTreeBlockLoadTask::vtable, TREE_TASK_VTABLE);
    e.call(QUEUED_FILE_ENTRY_DESTRUCT, &args![this]);
}

// Typed from 006f9470
pub fn delete_load_task(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlockLoadTask>,
    flags: u32,
) -> Ptr<BGSDistantTreeBlockLoadTask> {
    typed_call!(FAMILY, 0x006f_94a0, destroy_load_task(e, this));
    delete_if_requested(e, this, flags)
}

// Typed from 006f94c0
pub fn queue_load_task(e: &mut Engine, this: Ptr<BGSDistantTreeBlockLoadTask>) {
    e.set(this, BGSDistantTreeBlockLoadTask::finished_queuing, 1);
    e.vcall(this.addr(), SLOT_TASK_CHECK_FINISHED, &args![]);
}

// Typed from 006f94e0
pub fn check_load_task_finished(e: &mut Engine, this: Ptr<BGSDistantTreeBlockLoadTask>) {
    if e.call(QUEUED_FILE_DONE, &args![this]).u8() == 0
        || e.get(this, BGSDistantTreeBlockLoadTask::finished_queuing) == 0
    {
        return;
    }
    if typed_call!(
        pathing::FAMILY,
        0x0069_b080,
        pathing::vertex_map::map_is_empty(e, this.cast())
    ) {
        let manager = e.global::<u32>(TASK_MANAGER);
        e.vcall(manager, SLOT_TASK_MANAGER_QUEUE, &args![this]);
    } else {
        e.call(QUEUED_FILE_CHECK_FINISHED, &args![this]);
    }
}

// Typed from 006f9540
pub fn cancel_load_task(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlockLoadTask>,
    first: u32,
    second: u32,
) {
    e.set(this, BGSDistantTreeBlockLoadTask::canceled, 1);
    e.call(QUEUED_FILE_CANCEL, &args![this, first, second]);
}

// Typed from 006f9570
pub fn run_load_task(e: &mut Engine, this: Ptr<BGSDistantTreeBlockLoadTask>) {
    let name = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
    let file = e
        .call(
            FILE_FINDER_GET_FILE_OV2,
            &args![name, 0u32, TREE_FILE_OPEN_BUFFER, 1u32],
        )
        .u32();
    if file == 0 || e.get(this, BGSDistantTreeBlockLoadTask::canceled) != 0 {
        e.set(this, BGSDistantTreeBlockLoadTask::file_exists, 0);
        return;
    }
    let block = e.get(this, BGSDistantTreeBlockLoadTask::block);
    typed_call!(FAMILY, 0x006f_8b40, read_tree_block(e, block, file));
    e.vcall(file, SLOT_FILE_DELETE, &args![FILE_DELETE_STORAGE]);
    e.set(this, BGSDistantTreeBlockLoadTask::file_exists, 1);
    let block = e.get(this, BGSDistantTreeBlockLoadTask::block);
    typed_call!(FAMILY, 0x006f_9300, hide_queued_trees(e, block));
}

// Typed from 006f9610
pub fn finish_load_task(e: &mut Engine, this: Ptr<BGSDistantTreeBlockLoadTask>) {
    if e.get(this, BGSDistantTreeBlockLoadTask::file_exists) != 0
        && e.get(this, BGSDistantTreeBlockLoadTask::canceled) == 0
    {
        let block = e.get(this, BGSDistantTreeBlockLoadTask::block);
        typed_call!(FAMILY, 0x006f_88e0, finish_tree_block(e, block));
    }
}

// Typed from 006f9640
pub fn load_task_description(
    e: &mut Engine,
    this: Ptr<BGSDistantTreeBlockLoadTask>,
    buffer: u32,
    size: u32,
) -> bool {
    let x = e.get(this, BGSDistantTreeBlockLoadTask::x);
    let y = e.get(this, BGSDistantTreeBlockLoadTask::y);
    let level = e.get(this, BGSDistantTreeBlockLoadTask::level);
    e.call(
        SPRINTF_S,
        &args![buffer, size, TREE_TASK_DESCRIPTION_FORMAT, x, y, level],
    );
    true
}

// Typed from 006f8b40
pub fn read_tree_block(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>, file: u32) {
    with_heap_context(e, HEAP_TREES, TREE_SOURCE, READ_TREE_BLOCK_LINE, |e| {
        e.with_stack(TreeInstance::SIZE + 3 * WORD_SIZE, |e, frame| {
            let instance = frame.cast();
            let tree_type = frame.addr() + TreeInstance::SIZE;
            let instance_count = tree_type + WORD_SIZE;
            let type_count = instance_count + WORD_SIZE;
            typed_call!(FAMILY, 0x006f_86e0, clear_groups(e, this));
            e.call(BS_FILE_READ, &args![file, type_count, WORD_SIZE]);
            let mut type_index = 0;
            while type_index < e.mem.u32(type_count) {
                e.call(BS_FILE_READ, &args![file, tree_type, WORD_SIZE]);
                e.call(BS_FILE_READ, &args![file, instance_count, WORD_SIZE]);
                let mut index = 0;
                while index < e.mem.u32(instance_count) {
                    e.call(BOUND_CONSTRUCT, &args![instance]);
                    e.call(BS_FILE_READ, &args![file, instance, TreeInstance::SIZE]);
                    let id = e.mem.u32(tree_type);
                    typed_call!(FAMILY, 0x006f_8470, add_tree(e, this, id, instance));
                    index += 1;
                }
                type_index += 1;
            }
        });
    });
}

// Typed from 006f8f80
pub fn read_tree_types(e: &mut Engine, file: u32) {
    with_heap_context(e, HEAP_TREES, TREE_SOURCE, READ_TREE_TYPES_LINE, |e| {
        e.with_stack(TreeType::SIZE + WORD_SIZE, |e, frame| {
            let this = Ptr::new(TREE_TYPES);
            let tree_type = frame.cast();
            let count = frame.addr() + TreeType::SIZE;
            typed_call!(FAMILY, 0x006f_9c70, clear_tree_types(e, this, 1));
            e.mem.set_u32(count, 0);
            e.call(BS_FILE_READ, &args![file, count, WORD_SIZE]);
            let mut index = 0;
            while index < e.mem.u32(count) {
                typed_call!(FAMILY, 0x006f_9060, construct_tree_type(e, tree_type));
                e.call(BS_FILE_READ, &args![file, tree_type, TreeType::SIZE]);
                assign_scene_pointer(e, tree_type.byte_add(TreeType::geometry.off), 0);
                typed_call!(
                    FAMILY,
                    0x006f_86b0,
                    append_and_allocate_tree_type(e, tree_type)
                );
                typed_call!(FAMILY, 0x006f_9080, destroy_tree_type(e, tree_type));
                index += 1;
            }
        });
    });
}

fn new_array(e: &mut Engine, count: u32, stride: u32) -> u32 {
    let size = count.saturating_mul(stride);
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

fn new_points(e: &mut Engine, count: u32, stride: u32) -> u32 {
    let array = new_array(e, count, stride);
    if array != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0040_1050,
            dispatch::math::construct_array(e, array, stride, count as i32, SAME_WORD)
        );
    }
    array
}

fn store_words(e: &mut Engine, address: u32, words: &[u32]) {
    for (index, &word) in (0u32..).zip(words) {
        e.mem.set_u32(address.wrapping_add(index * WORD_SIZE), word);
    }
}

// Typed from 006f7a80
pub fn allocate_static_data_for_tree_type(e: &mut Engine, tree_type: Ptr<TreeType>) {
    with_heap_context(e, HEAP_TREES, TREE_SOURCE, ALLOCATE_TYPE_LINE, |e| {
        e.with_stack(WORD_SIZE, |e, shape_pointer| {
            let triangles = e.call(MAX_INSTANCES, &args![]).u32() << TREE_TRIANGLE_SHIFT;
            let vertices = e.call(MAX_INSTANCES, &args![]).u32() << TREE_VERTEX_SHIFT;
            let positions = new_points(e, vertices, NiPoint3::SIZE);
            let uvs = new_points(e, vertices, POINT2_SIZE);
            let normals = new_points(e, vertices, NiPoint3::SIZE);
            let index_count = triangles.wrapping_mul(INDICES_PER_TRIANGLE);
            let indices = new_array(e, index_count, HALF_WORD_SIZE);

            let half_constant = e.global::<f64>(ONE_HALF);
            let width = e.get(tree_type, TreeType::width);
            let half = crate::native::to_float(f64::from(width) * half_constant);
            let height = x87_quiet_bits(e.get(tree_type, TreeType::height).to_bits());
            let uv = TreeType::uv.off + tree_type.addr();
            let [left, top, right, bottom] = [0, WORD_SIZE, 2 * WORD_SIZE, 3 * WORD_SIZE]
                .map(|off| x87_quiet_bits(e.mem.u32(uv + off)));
            let two = e.global::<f32>(TWO_FLOAT);
            typed_call!(
                pathing::FAMILY,
                0x0045_79e0,
                pathing::point::root_of(e, two)
            );

            let neg_half = (-half).to_bits();
            let half = half.to_bits();
            let corners = [
                ([neg_half, 0, height], [left, top]),
                ([half, 0, height], [right, top]),
                ([neg_half, 0, 0], [left, bottom]),
                ([half, 0, 0], [right, bottom]),
                ([0, neg_half, height], [left, top]),
                ([0, half, height], [right, top]),
                ([0, neg_half, 0], [left, bottom]),
                ([0, half, 0], [right, bottom]),
            ];
            let mut vertex = 0u32;
            while vertex < vertices {
                // The eight normal stores for a tree all target its first vertex.
                let normal = normals.wrapping_add(vertex.wrapping_mul(NiPoint3::SIZE));
                for (offset, (position, uv)) in (0u32..).zip(corners) {
                    let at = vertex.wrapping_add(offset);
                    store_words(
                        e,
                        positions.wrapping_add(at.wrapping_mul(NiPoint3::SIZE)),
                        &position,
                    );
                    store_words(e, uvs.wrapping_add(at.wrapping_mul(POINT2_SIZE)), &uv);
                    let x = x87_quiet_bits(e.global::<u32>(TREE_BILLBOARD_NORMAL_X));
                    store_words(e, normal, &[x, 1.0f32.to_bits(), 1.0f32.to_bits()]);
                    typed_call!(
                        dispatch::FAMILY,
                        0x004a_0c10,
                        dispatch::math::normalize(e, Ptr::new(normal))
                    );
                }
                vertex = vertex.wrapping_add(VERTICES_PER_TREE);
            }
            let mut first = 0u16;
            for index in (0..index_count).step_by(INDICES_PER_QUAD) {
                let at = indices.wrapping_add(index.wrapping_mul(HALF_WORD_SIZE));
                for (offset, delta) in (0u32..).zip([0, 1, 2, 1, 3, 2]) {
                    e.mem.set_u16(
                        at.wrapping_add(offset * HALF_WORD_SIZE),
                        first.wrapping_add(delta),
                    );
                }
                first = first.wrapping_add(VERTICES_PER_QUAD);
            }
            let tree_indices = new_array(e, vertices, WORD_SIZE);
            for index in 0..vertices {
                let tree = index >> TREE_VERTEX_SHIFT;
                e.mem.set_f32(
                    tree_indices.wrapping_add(index.wrapping_mul(WORD_SIZE)),
                    crate::native::to_float(f64::from(tree)),
                );
            }
            let vertex_count = vertices & u32::from(u16::MAX);
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, ADDITIONAL_GEOMETRY_DATA_SIZE)
            );
            let additional = if block == 0 {
                0
            } else {
                e.call(ADDITIONAL_DATA_CONSTRUCT, &args![block, vertex_count])
                    .u32()
            };
            e.call(ADDITIONAL_DATA_SET_BLOCK_COUNT, &args![additional, 1u32]);
            e.call(SET_DATA_STREAM_COUNT, &args![additional, 1u32]);
            e.call(
                ADDITIONAL_DATA_SET_BLOCK,
                &args![
                    additional,
                    0u32,
                    tree_indices,
                    vertices.wrapping_mul(WORD_SIZE),
                    1u32
                ],
            );
            e.call(
                ADDITIONAL_DATA_SET_STREAM,
                &args![additional, 0u32, 0u32, 0u32, 1u32, vertex_count, 4u32, 4u32],
            );
            delete_terrain_allocation(e, Ptr::<()>::new(tree_indices));

            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, TRI_SHAPE_DATA_SIZE)
            );
            let shape = if block == 0 {
                Ptr::NULL
            } else {
                e.call(
                    NI_TRI_SHAPE_DATA_CONSTRUCT,
                    &args![
                        block,
                        vertex_count,
                        positions,
                        normals,
                        0u32,
                        uvs,
                        1u32,
                        0u32,
                        triangles & u32::from(u16::MAX),
                        indices
                    ],
                )
                .ptr()
            };
            typed_call!(
                animation::FAMILY,
                0x0063_3c90,
                animation::queued::pointer_init(e, shape_pointer, shape)
            );
            let shape = held(e, shape_pointer);
            e.call(GEOMETRY_DATA_SET_SHARED, &args![shape, additional]);
            typed_call!(
                ai::FAMILY,
                0x006e_5cc0,
                ai::movement::ni_pointer_assign(
                    e,
                    tree_type.byte_add(TreeType::geometry.off),
                    shape_pointer
                )
            );
            assign_scene_pointer(e, shape_pointer, 0);
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, shape_pointer)
            );
        });
    });
}

// Typed from 006f86b0
pub fn append_and_allocate_tree_type(e: &mut Engine, tree_type: Ptr<TreeType>) {
    let types = Ptr::new(TREE_TYPES);
    typed_call!(FAMILY, 0x006f_9c20, append_tree_type(e, types, tree_type));
    let last = typed_call!(
        pathing::FAMILY,
        0x006b_3140,
        pathing::smoother_pov::edge_vert_last(e, types.cast())
    );
    typed_call!(
        FAMILY,
        0x006f_7a80,
        allocate_static_data_for_tree_type(e, last.cast())
    );
}

// Typed from 006f77a0
pub fn allocate_static_data(e: &mut Engine, world: u32) {
    let cookie = e.global::<u32>(SECURITY_COOKIE);
    e.with_stack(2 * PADDED_PATH_SIZE, |e, buffers| {
        let list = buffers.addr();
        let atlas = list + PADDED_PATH_SIZE;
        let world_name = read_world_name(e, world);
        e.call(
            SPRINTF_S,
            &args![list, MAX_PATH, TREE_LIST_PATH_FORMAT, world_name],
        );
        let file = e
            .call(
                FILE_FINDER_GET_FILE,
                &args![list, 0u32, TREE_FILE_OPEN_BUFFER],
            )
            .u32();
        if file != 0 {
            typed_call!(FAMILY, 0x006f_8f80, read_tree_types(e, file));
            e.vcall(file, SLOT_FILE_DELETE, &args![FILE_DELETE_STORAGE]);
        }
        let world_name = read_world_name(e, world);
        let starts_with_dlc = typed_call!(
            crt::FAMILY,
            0x00ec_8a19,
            crt::string::strncmp(e, world_name, DLC4_WORLD_PREFIX, 4)
        ) == 0;
        let name = if starts_with_dlc {
            DLC4_TREE_ATLAS_NAME
        } else {
            DEFAULT_TREE_ATLAS_NAME
        };
        e.call(
            SPRINTF_S,
            &args![atlas, MAX_PATH, TREE_ATLAS_PATH_FORMAT, name],
        );
        let tes = e.global::<u32>(TES);
        e.call(
            TES_CREATE_TEXTURE_IMAGE,
            &args![tes, atlas, TREE_ATLAS_TEXTURE, 1u32, 1u32],
        );
    });
    let atlas = Ptr::new(TREE_ATLAS_TEXTURE);
    if held(e, atlas) == 0 {
        e.call(PRINT_WARNING, &args![MISSING_TREE_ATLAS_MESSAGE]);
    }
    let texture = held(e, atlas);
    typed_call!(FAMILY, 0x006f_7a60, set_shader_texture(e, texture));
    e.set_global(TREE_STATIC_DATA_LOADED, 1u8);
    let stencil = Ptr::new(TREE_SHARED_STENCIL);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, TWO_SIDED_PROPERTY_SIZE)
    );
    let object = if block != 0 {
        e.call(TWO_SIDED_PROPERTY_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    assign_scene_pointer(e, stencil, object);
    let object = held(e, stencil);
    e.call(TWO_SIDED_SET_MODE, &args![object, 3u32]);
    let alpha = Ptr::new(TREE_SHARED_ALPHA);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_ALPHA_PROPERTY_SIZE)
    );
    let object = if block != 0 {
        e.call(NI_ALPHA_PROPERTY_CONSTRUCT, &args![block]).u32()
    } else {
        0
    };
    assign_scene_pointer(e, alpha, object);
    for (callee, value) in [
        (ALPHA_SET_TESTING, 1u32),
        (ALPHA_SET_BLENDING, 0),
        (ALPHA_SET_THRESHOLD, LOD_ALPHA_THRESHOLD),
        (ALPHA_SET_TEST_FUNCTION, LOD_ALPHA_TEST_FUNCTION),
    ] {
        let object = held(e, alpha);
        e.call(callee, &args![object, value]);
    }
    e.call(SECURITY_CHECK_COOKIE, &args![cookie]);
}

// Typed from 006f90a0
pub fn setup_shader_property(
    e: &mut Engine,
    _this: Ptr<BGSDistantTreeBlock>,
    property: u32,
    group: Ptr<TreeGroup>,
) {
    let instances = group.at(TreeGroup::instances);
    let maximum = e.call(MAX_INSTANCES, &args![]).u32();
    let count = array_len(e, instances);
    let used = typed_call!(
        extra_data::FAMILY,
        0x0042_f5a0,
        extra_data::arrays::min_word(e, count, maximum)
    );
    for index in 0..used {
        let instance = record_at(e, instances, index);
        let scale = if e.get(instance, TreeInstance::hidden) != 0 {
            0
        } else {
            x87_quiet_bits(e.get(instance, TreeInstance::scale).to_bits())
        };
        let position = instance.at(TreeInstance::position);
        let [x, y, z] = [NiPoint3::x, NiPoint3::y, NiPoint3::z]
            .map(|axis| x87_quiet_bits(e.get(position, axis).to_bits()));
        let rotation = x87_quiet_bits(e.get(instance, TreeInstance::rotation).to_bits());
        e.call(
            SET_TREE_SHADER_INSTANCE,
            &args![property, index, x, y, z, rotation, scale],
        );
    }
    let mut index = used;
    while index < e.call(MAX_INSTANCES, &args![]).u32() {
        e.call(
            SET_TREE_SHADER_INSTANCE,
            &args![property, index, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
        index += 1;
    }
    e.set(group, TreeGroup::shader_current, 1);
}

// Typed from 006f91a0
pub fn update_shader_properties(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    let groups = this.at(BGSDistantTreeBlock::groups);
    let mut index = 0;
    while index < array_len(e, groups) {
        let group = Ptr::new(array_word(e, groups, index));
        let slot = group.byte_add(TreeGroup::geometry.off);
        if e.get(group, TreeGroup::shader_current) == 0 && held(e, slot) != 0 {
            let kind = e.call(SHADER_PROPERTY_TYPE, &args![]).i32();
            let geometry = held(e, slot);
            let property = typed_call!(
                cell_refs::FAMILY,
                0x00a5_9d30,
                cell_refs::scenegraph::get_property(e, geometry, kind)
            );
            if property != 0 {
                typed_call!(
                    FAMILY,
                    0x006f_90a0,
                    setup_shader_property(e, this, property, group)
                );
            }
        }
        index += 1;
    }
}

fn bound_radius<R: Real>(length: f32, radius: f64) -> f32 {
    f32::from_bits((R::load(length.to_bits()) + R::narrow(radius)).store())
}

// Typed from 006f8910
pub fn group_bound(
    e: &mut Engine,
    _this: Ptr<BGSDistantTreeBlock>,
    result: Ptr<NiBound>,
    group: Ptr<TreeGroup>,
) -> Ptr<NiBound> {
    e.with_stack(GROUP_BOUND_FRAME_SIZE, |e, frame| {
        let bound = frame.byte_add(LOCAL_BOUND_OFFSET).cast();
        let minimum = frame.byte_add(MIN_INSTANCE_OFFSET).cast();
        let maximum = frame.byte_add(MAX_INSTANCE_OFFSET).cast();
        let center = frame.byte_add(BOUND_CENTER_OFFSET).cast();
        e.call(BOUND_CONSTRUCT, &args![bound]);
        let limit = e.global::<f32>(FLOAT_MAX);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, minimum, limit, limit, limit)
        );
        let negative = -limit;
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, maximum, negative, negative, negative)
        );
        let instances = group.at(TreeGroup::instances);
        let count = array_len(e, instances);
        for index in 0..count {
            for axis in [NiPoint3::x, NiPoint3::y, NiPoint3::z] {
                let instance: Ptr<TreeInstance> = record_at(e, instances, index);
                let value = x87_quiet(e.get(instance.at(TreeInstance::position), axis));
                let low = e.get(minimum, axis);
                let low = typed_call!(
                    draw_f::FAMILY,
                    0x0040_ebd0,
                    draw_f::helpers::float_min(e, low, value)
                );
                e.set(minimum, axis, low);
                let instance: Ptr<TreeInstance> = record_at(e, instances, index);
                let value = x87_quiet(e.get(instance.at(TreeInstance::position), axis));
                let high = e.get(maximum, axis);
                let high = typed_call!(
                    draw_f::FAMILY,
                    0x0040_4010,
                    draw_f::helpers::float_max(e, high, value)
                );
                e.set(maximum, axis, high);
            }
        }
        let divisor = e.global::<f32>(TWO_FLOAT);
        let extent = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                maximum,
                frame.byte_add(GROUP_EXTENT_OFFSET).cast(),
                minimum
            )
        );
        let half = typed_call!(
            dispatch::FAMILY,
            0x0053_d280,
            dispatch::math::divided(
                e,
                extent,
                frame.byte_add(HALF_GROUP_EXTENT_OFFSET).cast(),
                divisor
            )
        );
        typed_call!(
            pathing::FAMILY,
            0x0043_9e90,
            pathing::point::add(e, minimum, center, half)
        );
        let geometry = held(e, group.byte_add(TreeGroup::geometry.off));
        let mesh_bound = e.vcall(geometry, SLOT_GET_GEOMETRY_BOUND, &args![]).ptr();
        let mesh_radius = typed_call!(
            scripts::FAMILY,
            0x0084_d030,
            scripts::run::float_at_c(e, mesh_bound)
        );
        let offset = typed_call!(
            pathing::FAMILY,
            0x0043_9ef0,
            pathing::point::subtract(
                e,
                maximum,
                frame.byte_add(RADIUS_VECTOR_OFFSET).cast(),
                center
            )
        );
        let length = typed_call!(
            pathing::FAMILY,
            0x0045_7990,
            pathing::point::length(e, offset)
        );
        let radius = if float_precision() {
            bound_radius::<f32>(length, mesh_radius)
        } else {
            bound_radius::<f64>(length, mesh_radius)
        };
        typed_call!(
            culling::FAMILY,
            0x004a_51d0,
            culling::update::set_center_and_radius(e, bound, center, radius)
        );
        for offset in (0..NiBound::SIZE).step_by(4) {
            let word = e.mem.u32(bound.addr() + offset);
            e.mem.set_u32(result.addr().wrapping_add(offset), word);
        }
        result
    })
}

fn update_object(e: &mut Engine, object: u32, buffer: u32) {
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, Ptr::new(object), buffer)
    );
}

// Typed from 006f8c40
pub fn attach_tree_block(e: &mut Engine, this: Ptr<BGSDistantTreeBlock>) {
    e.with_stack(ATTACH_TREE_FRAME_SIZE, |e, frame| {
        with_heap_context_at(
            e,
            frame,
            HEAP_TREES,
            TREE_SOURCE,
            ATTACH_TREE_BLOCK_LINE,
            |e| {
                if e.get(this, BGSDistantTreeBlock::loaded) == 0 {
                    return;
                }
                if e.get(this, BGSDistantTreeBlock::attached) != 0 {
                    typed_call!(FAMILY, 0x006f_9300, hide_queued_trees(e, this));
                    return;
                }
                let update_geometry = frame.addr() + HEAP_CONTEXT_GUARD_SIZE;
                let update_node = update_geometry + UPDATE_DATA_SIZE;
                let update_bounded_geometry = update_node + UPDATE_DATA_SIZE;
                let bound = frame.byte_add(ATTACH_BOUND_OFFSET).cast();
                let groups = this.at(BGSDistantTreeBlock::groups);
                let mut index = 0;
                while index < array_len(e, groups) {
                    let group = Ptr::new(array_word(e, groups, index));
                    let slot = group.byte_add(TreeGroup::geometry.off);
                    let buffer = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, RESIZABLE_TRI_SHAPE_SIZE)
                    );
                    let geometry = if buffer != 0 {
                        let group = Ptr::new(array_word(e, groups, index));
                        let tree_type = e.get(group, TreeGroup::tree_type);
                        let data = held(e, tree_type.byte_add(TreeType::geometry.off));
                        e.call(RESIZABLE_TRI_SHAPE_CONSTRUCT, &args![buffer, data])
                            .u32()
                    } else {
                        0
                    };
                    assign_scene_pointer(e, slot, geometry);
                    let active = array_len(e, group.at(TreeGroup::instances)) << 2;
                    let geometry = held(e, slot);
                    typed_call!(
                        interface::FAMILY,
                        0x0070_5b10,
                        interface::interface_cpp_p2::fn_00705b10(e, geometry, active)
                    );
                    let buffer = typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_13e0,
                        crate::crt::ni_file::allocate(e, DISTANT_TREE_SHADER_PROPERTY_SIZE)
                    );
                    let property = if buffer != 0 {
                        e.call(DISTANT_TREE_CONSTRUCT, &args![buffer]).u32()
                    } else {
                        0
                    };
                    typed_call!(
                        FAMILY,
                        0x006f_90a0,
                        setup_shader_property(e, this, property, group)
                    );
                    let geometry = held(e, slot);
                    e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![geometry, property]);
                    let geometry = held(e, slot);
                    e.call(SHADER_MANAGER_PREPARE_OBJECT, &args![geometry, 0u32, 0u32]);
                    for shared in [TREE_SHARED_STENCIL, TREE_SHARED_ALPHA] {
                        let property = held(e, Ptr::new(shared));
                        let geometry = held(e, slot);
                        e.call(NI_AV_OBJECT_ATTACH_PROPERTY, &args![geometry, property]);
                    }
                    let manager = manager_for_tree_block(e, this);
                    let parent = e.call(LOD_TREES_OBJECT, &args![manager]).u32();
                    let geometry = held(e, slot);
                    e.vcall(
                        parent,
                        SLOT_ATTACH_CHILD,
                        &args![geometry, ATTACH_FIRST_AVAILABLE],
                    );
                    let geometry = held(e, slot);
                    typed_call!(
                        scene::FAMILY,
                        0x00a5_a040,
                        scene::properties::update_properties(e, Ptr::new(geometry))
                    );
                    init_update_data(e, update_geometry);
                    let geometry = held(e, slot);
                    update_object(e, geometry, update_geometry);
                    init_update_data(e, update_node);
                    let manager = manager_for_tree_block(e, this);
                    let node = typed_call!(
                        scene::FAMILY,
                        0x0055_85e0,
                        scene::frame::held_at_8(e, Ptr::new(manager))
                    );
                    update_object(e, node, update_node);
                    let geometry = held(e, slot);
                    let bound =
                        typed_call!(FAMILY, 0x006f_8910, group_bound(e, this, bound, group));
                    let words = BOUND_WORD_OFFSETS.map(|offset| e.mem.u32(bound.addr() + offset));
                    e.vcall(geometry, SLOT_SET_GEOMETRY_BOUND, &words);
                    init_update_data(e, update_bounded_geometry);
                    let geometry = held(e, slot);
                    update_object(e, geometry, update_bounded_geometry);
                    index += 1;
                }
                e.set(this, BGSDistantTreeBlock::attached, 1);
            },
        );
    });
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_77a0, allocate_static_data(u32)),
        entry!(
            0x006f_7a80,
            allocate_static_data_for_tree_type(Ptr<TreeType>)
        ),
        entry!(
            0x006f_8470,
            add_tree(Ptr<BGSDistantTreeBlock>, u32, Ptr<TreeInstance>)
        ),
        entry!(
            0x006f_8650,
            construct_group(Ptr<TreeGroup>) -> Ptr<TreeGroup>
        ),
        entry!(0x006f_86b0, append_and_allocate_tree_type(Ptr<TreeType>)),
        entry!(0x006f_86e0, clear_groups(Ptr<BGSDistantTreeBlock>)),
        entry!(
            0x006f_8800,
            delete_group(Ptr<TreeGroup>, u32) -> Ptr<TreeGroup>
        ),
        entry!(0x006f_8830, destroy_group(Ptr<TreeGroup>)),
        entry!(0x006f_8890, format_tree_block_path(u32, u32, u32, u32, u32)),
        entry!(0x006f_88e0, finish_tree_block(Ptr<BGSDistantTreeBlock>)),
        entry!(
            0x006f_8910,
            group_bound(Ptr<BGSDistantTreeBlock>, Ptr<NiBound>, Ptr<TreeGroup>) -> Ptr<NiBound>
        ),
        entry!(0x006f_8b40, read_tree_block(Ptr<BGSDistantTreeBlock>, u32)),
        entry!(0x006f_8c40, attach_tree_block(Ptr<BGSDistantTreeBlock>)),
        entry!(0x006f_8f80, read_tree_types(u32)),
        entry!(
            0x006f_90a0,
            setup_shader_property(Ptr<BGSDistantTreeBlock>, u32, Ptr<TreeGroup>)
        ),
        entry!(
            0x006f_91a0,
            update_shader_properties(Ptr<BGSDistantTreeBlock>)
        ),
        entry!(0x006f_9300, hide_queued_trees(Ptr<BGSDistantTreeBlock>)),
        entry!(
            0x006f_9360,
            construct_load_task(
                Ptr<BGSDistantTreeBlockLoadTask>,
                Ptr<BGSDistantTreeBlock>,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<BGSDistantTreeBlockLoadTask>
        ),
        entry!(
            0x006f_9470,
            delete_load_task(
                Ptr<BGSDistantTreeBlockLoadTask>,
                u32,
            ) -> Ptr<BGSDistantTreeBlockLoadTask>
        ),
        entry!(
            0x006f_94a0,
            destroy_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
        ),
        entry!(
            0x006f_94c0,
            queue_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
        ),
        entry!(
            0x006f_94e0,
            check_load_task_finished(Ptr<BGSDistantTreeBlockLoadTask>)
        ),
        entry!(
            0x006f_9540,
            cancel_load_task(Ptr<BGSDistantTreeBlockLoadTask>, u32, u32)
        ),
        entry!(0x006f_9570, run_load_task(Ptr<BGSDistantTreeBlockLoadTask>)),
        entry!(
            0x006f_9610,
            finish_load_task(Ptr<BGSDistantTreeBlockLoadTask>)
        ),
        entry!(
            0x006f_9640,
            load_task_description(Ptr<BGSDistantTreeBlockLoadTask>, u32, u32) -> bool
        ),
        entry!(0x006f_7a60, set_shader_texture(u32)),
        entry!(0x006f_83f0, release_static_data()),
        entry!(
            0x006f_9230,
            hide_instance(Ptr<BGSDistantTreeBlock>, u32, u8)
        ),
        entry!(0x006f_92a0, show_instance(Ptr<BGSDistantTreeBlock>, u32)),
        entry!(0x006f_9c70, clear_tree_types(Ptr<SimpleArray>, u8)),
        entry!(
            0x006f_9060,
            construct_tree_type(Ptr<TreeType>) -> Ptr<TreeType>
        ),
        entry!(0x006f_9080, destroy_tree_type(Ptr<TreeType>)),
        entry!(
            0x006f_9c20,
            append_tree_type(Ptr<SimpleArray>, Ptr<TreeType>) -> u32
        ),
        entry!(
            0x006f_9d90,
            assign_tree_type(Ptr<TreeType>, Ptr<TreeType>) -> Ptr<TreeType>
        ),
        entry!(
            0x006f_9ff0,
            construct_tree_types(Ptr<SimpleArray>, u32, u32)
        ),
        entry!(0x006f_a090, destroy_tree_types(Ptr<SimpleArray>, u32, u32)),
        entry!(
            0x006f_a0d0,
            delete_tree_type(Ptr<TreeType>, u32) -> Ptr<TreeType>
        ),
        entry!(
            0x006f_a100,
            construct_tree_type_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_a130,
            delete_tree_type_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_a180,
            init_tree_type_array(Ptr<SimpleArray>, u32, u32)
        ),
        entry!(
            0x006f_9680,
            construct_instance_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(
            0x006f_96b0,
            construct_group_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(
            0x006f_96e0,
            delete_instance_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(
            0x006f_9710,
            delete_group_map(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(
            0x006f_9740,
            construct_instance_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_9770, destroy_instance_array(Ptr<SimpleArray>)),
        entry!(0x006f_9790, set_instance_capacity(Ptr<SimpleArray>, u32)),
        entry!(
            0x006f_9800,
            append_instance(Ptr<SimpleArray>, Ptr<TreeInstance>) -> u32
        ),
        entry!(
            0x006f_9850,
            reallocate_instances(Ptr<SimpleArray>, u32, u32) -> u32
        ),
        entry!(
            0x006f_9870,
            construct_group_array(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_98a0, destroy_group_array(Ptr<SimpleArray>)),
        entry!(
            0x006f_98c0,
            construct_instance_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(0x006f_9940, destroy_instance_map(Ptr<TreeMap>)),
        entry!(0x006f_99a0, destroy_instance_map_base(Ptr<TreeMap>)),
        entry!(
            0x006f_9a00,
            construct_group_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(0x006f_9a80, set_map_value(Ptr<TreeMap>, u32, u32)),
        entry!(0x006f_9b80, destroy_group_map(Ptr<TreeMap>)),
        entry!(0x006f_9be0, destroy_group_map_base(Ptr<TreeMap>)),
        entry!(
            0x006f_9cd0,
            delete_instance_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_9d00,
            delete_group_array(Ptr<SimpleArray>, u32) -> Ptr<SimpleArray>
        ),
        entry!(
            0x006f_9d30,
            delete_instance_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(
            0x006f_9d60,
            delete_group_map_base(Ptr<TreeMap>, u32) -> Ptr<TreeMap>
        ),
        entry!(0x006f_9e10, construct_instances(Ptr<SimpleArray>, u32, u32)),
        entry!(
            0x006f_9eb0,
            resize_instance_buffer(Ptr<SimpleArray>, u32, u32)
        ),
        entry!(0x006f_9f60, init_instance_array(Ptr<SimpleArray>, u32, u32)),
    ]
}
