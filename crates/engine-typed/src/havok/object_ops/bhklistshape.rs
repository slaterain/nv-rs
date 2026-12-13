use super::enter_scope;
use super::increment_count;
use super::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLONE_CRIT_LOCK: u32 = 0x00c8_76f0;
const CLONE_CRIT_UNLOCK: u32 = 0x00c8_7700;
fn construct(e: &mut Engine, object: u32) {
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(object)));
    e.mem.set_u32(object, VTABLE_SHAPE);
    e.mem.set_u32(object + 0xc, 0);
    e.mem.set_u32(object + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(object, VTABLE_COLLECTION);
    increment_count(e, COUNT_COLLECTION);
    e.mem.set_u32(object, VTABLE_LIST_SHAPE);
    increment_count(e, COUNT_LIST_SHAPE);
}
const COUNT_COLLECTION: u32 = 0x0126_86d0;
const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const VTABLE_COLLECTION: u32 = 0x010c_44e4;
const VTABLE_LIST_SHAPE: u32 = 0x010c_485c;
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const ALLOCATE: u32 = 0x00aa_13e0;

const LIST_CONSTRUCT: u32 = 0x00cf_5640;
const LIST_SIZE: u32 = 0x70;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const FORMAT: u32 = 0x0040_6d00;
const FORMAT_OLD_VERSION: u32 = 0x010c_5fe0;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const IS_KIND_OF: u32 = 0x0065_3290;
const RTTI_CONVEX_LIST: u32 = 0x0126_86a0;
const RTTI_CONVEX_LIST_OTHER: u32 = 0x0126_8264;
const RTTI_WRAPPED_KIND: u32 = 0x0126_82e8;
const RTTI_WRAPPED_KIND_OTHER: u32 = 0x0126_82dc;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
fn derives_from(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, 8, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let size = e.mem.u32(array + 4);
    if size == e.mem.u32(array + 8) & CAPACITY_MASK {
        let heap = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(heap), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + size * 4, value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn release_array(e: &mut Engine, heap: u32, array: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) * 4]);
    }
}
fn reserve_array(e: &mut Engine, array: u32, wanted: i32) {
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                4u32 as i32
            )
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn child_count(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    e.vcall(container, 4, &args![]).u32()
}
fn child_entry(e: &mut Engine, this: u32, offset: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let shape = e.mem.u32(this + 8);
    if shape == 0 {
        return 0;
    }
    let children = e.mem.u32(shape + 0x18);
    e.mem.u32(children.wrapping_add(offset))
}
fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this != 0 {
        let shape = e.mem.u32(this + 8);
        if shape != 0 {
            return shape + 0x10;
        }
    }
    0
}
const INFO_SIZE: u32 = 0x1c;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn save_binary_in_frame(e: &mut Engine, this: Ptr, stream: u32, frame: u32) {
    let me = this.addr();
    let info = e.vcall(me, 0xb4, &args![frame + 0x17]).u32();
    let shapes = info + 4;
    let words = info + 0x10;
    let shapes_data = e.mem.u32(info + 4);
    e.mem.set_u32(info + 4, 0);
    let shapes_size = e.mem.u32(info + 8);
    e.mem.set_u32(info + 8, 0);
    let shapes_capacity = e.mem.u32(info + 0xc);
    e.mem.set_u32(info + 0xc, EMPTY_CAPACITY);
    let local = frame + 0x2c;
    let words_data = e.mem.u32(info + 0x10);
    e.mem.set_u32(info + 0x10, 0);
    let words_size = e.mem.u32(info + 0x14);
    e.mem.set_u32(info + 0x14, 0);
    let words_capacity = e.mem.u32(info + 0x18);
    e.mem.set_u32(info + 0x18, EMPTY_CAPACITY);
    e.mem.set_u32(local, words_data);
    e.mem.set_u32(local + 4, words_size);
    e.mem.set_u32(local + 8, words_capacity);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(words)
            )
        );
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(shapes)
            )
        );
    }
    let io = e.mem.u32(stream + 0x250);
    let count = frame + 0x1c;
    e.mem.set_u32(count, shapes_size);
    e.mem.set_u32(frame + 0x18, io);
    let size_slot = frame + 0x24;
    e.mem.set_u32(size_slot, 4);
    let writer = e.mem.u32(io + 0xc);
    let done = e
        .call(writer, &args![io, count, 4u32, size_slot, 1u32])
        .u32();
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
    for index in 0..shapes_size {
        let entry = e.mem.u32(shapes_data + index * 4);
        let shape = if entry != 0 { e.mem.u32(entry + 8) } else { 0 };
        e.vcall(stream, 0x30, &args![shape]);
    }
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    typed_call!(
        FAMILY,
        0x00cf_0e90,
        crate::havok::shape_actions::bhkstream::bhk_stream_save_binary_ov3(
            e,
            stream,
            Ptr::new(local)
        )
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        let size = e.vcall(me, 0xa8, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(words)
            )
        );
        typed_call!(
            FAMILY,
            0x00cf_0930,
            crate::havok::sdk::bhkstream::bhk_stream_swap_hk_array(
                e,
                info,
                size as i32,
                Ptr::new(shapes)
            )
        );
    }
    let heap = allocator(e);
    e.mem.set_u32(local + 4, 0);
    release_array(e, heap, local);
    e.mem.set_u32(local, 0);
    e.mem.set_u32(local + 8, EMPTY_CAPACITY);
    let heap = allocator(e);
    if (shapes_capacity as i32) >= 0 {
        e.vcall(
            heap,
            0x10,
            &args![shapes_data, (shapes_capacity & CAPACITY_MASK) * 4],
        );
    }
}
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
const COLLECTION_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
const FORMAT_CHILD: u32 = 0x010c_6040;
const NAME_COUNT: u32 = 0x010c_41b0;
const NAME_GLOBAL: u32 = 0x0126_81a8;
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const VIEWER_STRING_NAME_INT: u32 = 0x00a7_d4d0;

const INFO_DESTRUCT: u32 = 0x00c7_1120;
const POOL_FREE: u32 = 0x00aa_4060;
// Typed from 00c8af10
pub fn bhk_list_shape_create_clone(e: &mut Engine, this: Ptr, process_info: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_CRIT_LOCK, &args![]);
    let block = e.call(ALLOCATE, &args![0x14u32]).u32();
    let clone = if block == 0 {
        0
    } else {
        construct(e, block);
        block
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process_info]);
    e.call(CLONE_CRIT_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00c8b090
pub fn bhk_list_shape_init(e: &mut Engine, this: Ptr, info: u32) {
    let (word, saved) = enter_scope(e);
    let children = e.mem.u32(info + 4);
    let wanted = e.mem.u32(info + 8);
    let block = allocate_sized(e, LIST_SIZE);
    let list = e
        .call(LIST_CONSTRUCT, &args![block, children, wanted, 1u32])
        .u32();
    let key = e.vcall(list + 0x10, 8, &args![]).u32();
    let count = wanted.min(e.mem.u32(info + 0x14));
    for index in 0..count {
        let shapes = e.mem.u32(info + 0x10);
        let shape = e.mem.u32(shapes + index * 4);
        typed_call!(
            FAMILY,
            0x00cf_50a0,
            crate::havok::scalar::store_indexed_word(e, Ptr::new(list), key, shape)
        );
        e.vcall(list + 0x10, 0xc, &args![key]);
    }
    e.vcall(this.addr(), 0x8c, &args![list]);
    e.call(REMOVE_REFERENCE, &args![list]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8b5e0
pub fn bhk_list_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
    let links = e.call(GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    let array = info + 4;
    let heap = allocator(e);
    e.mem.set_u32(array + 4, 0);
    release_array(e, heap, array);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    reserve_array(e, array, links as i32);
    for _ in 0..links {
        let mut object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        if object == 0 {
            continue;
        }
        let wrapped = derives_from(e, object, RTTI_WRAPPED_KIND);
        if wrapped
            || e.call(IS_KIND_OF, &args![object, RTTI_WRAPPED_KIND_OTHER])
                .u32()
                != 0
        {
            let block = e.call(ALLOCATE, &args![0x14u32]).u32();
            let wrapper = if block != 0 {
                typed_call!(FAMILY,0x00cc_a4e0, crate::havok::shape_actions::bhkmoppbvtreeshape::bhk_mopp_bv_tree_shape_construct(e, Ptr::new(block), object)).addr()
            } else {
                0
            };
            if wrapper != 0 {
                object = wrapper;
            }
        }
        let shape = e.mem.u32(object + 8);
        push_word(e, array, shape);
    }
    if e.mem.u32(stream + 4) < 0x11 {
        let count = e.mem.u32(info + 8);
        let mut stopped = false;
        for index in 0..count {
            let entries = e.mem.u32(array);
            let entry = e.mem.u32(entries + index * 4);
            if entry == 0 {
                continue;
            }
            let wrapper = e.mem.u32(entry + 8);
            if wrapper == 0 {
                continue;
            }
            if !derives_from(e, wrapper, RTTI_CONVEX_LIST)
                && !derives_from(e, wrapper, RTTI_CONVEX_LIST_OTHER)
            {
                stopped = true;
                break;
            }
        }
        if !stopped {
            let version = e.mem.u32(stream + 4);
            e.with_stack(1000, |e, buffer| {
                e.call(
                    FORMAT,
                    &args![buffer, 1000u32, FORMAT_OLD_VERSION, stream + 0xe0, version],
                );
            });
        }
    }
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8b8a0
pub fn bhk_list_shape_copy_cinfo(e: &mut Engine, this: Ptr, info: u32) {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00c8_4e20,
        crate::havok::scalar::bhk_shape_copy_cinfo(e, this, Ptr::new(info))
    );
    let count = child_count(e, me);
    let shapes = info + 4;
    e.mem.set_u32(info + 8, 0);
    reserve_array(e, shapes, count as i32);
    e.mem.set_u32(info + 8, count);
    let words = info + 0x10;
    reserve_array(e, words, count as i32);
    e.mem.set_u32(info + 0x14, count);
    let container = container_of(e, me);
    let mut key = if container != 0 {
        e.vcall(container, 8, &args![]).u32()
    } else {
        0
    };
    for index in 0..count {
        let entry = child_entry(e, me, index * 0x10);
        let data = e.mem.u32(info + 4);
        e.mem.set_u32(data + index * 4, entry);
        let container = container_of(e, me);
        let word = if container != 0 {
            e.vcall(container, 0x10, &args![key]).u32()
        } else {
            0
        };
        let data = e.mem.u32(info + 0x10);
        e.mem.set_u32(data + index * 4, word);
        let container = container_of(e, me);
        key = if container != 0 {
            e.vcall(container, 0xc, &args![key]).u32()
        } else {
            0
        };
    }
}

// Typed from 00c8b9e0
pub fn bhk_list_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let was_empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created, u8::from(was_empty));
    if was_empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, INFO_SIZE]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 8, 0);
            e.mem.set_u32(block + 0xc, EMPTY_CAPACITY);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block + 0x14, 0);
            e.mem.set_u32(block + 0x18, EMPTY_CAPACITY);
        }
        e.mem.set_u32(me + 0xc, block);
        if e.mem.u32(me + 8) != 0 {
            typed_call!(
                FAMILY,
                0x00c8_b8a0,
                crate::havok::object_ops::bhklistshape::bhk_list_shape_copy_cinfo(e, this, block)
            );
        }
    }
    e.mem.set_u32(word, saved);
    e.mem.u32(me + 0xc)
}

// Typed from 00c8baa0
pub fn bhk_list_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    // The exe's frame (exception record, `SUB ESP,0x30`, four pushes and the cookie): 0x50
    // bytes. The created byte at +0x17 (00c8bad2), the count word at +0x1c and its size word
    // at +0x24 (00c8bb90, 00c8bba1), the local word array at +0x2c (00c8bc12).
    e.with_stack(0x50, |e, frame| {
        save_binary_in_frame(e, this, stream, frame.addr())
    });
}

// Typed from 00c8bcd0
pub fn bhk_list_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(COLLECTION_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(NAME_GLOBAL);
    let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
    push_viewer_string(e, strings, text);
    let count = child_count(e, this.addr());
    let text = e
        .call(VIEWER_STRING_NAME_INT, &args![NAME_COUNT, count])
        .u32();
    push_viewer_string(e, strings, text);
    for index in 0..count as i32 {
        e.with_stack(0x20, |e, buffer| {
            e.call(FORMAT, &args![buffer, 0x20u32, FORMAT_CHILD, index as u32]);
        });
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8be30
pub fn bhk_list_shape_kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag.to_le_bytes()[0] != 0 {
        let info = e.mem.u32(this.addr() + 0xc);
        if info != 0 {
            e.call(INFO_DESTRUCT, &args![info]);
            e.call(POOL_FREE, &args![POOL_OBJECT, info]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}
