use super::layouts::BhkPackedNiTriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn allocate_aligned(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let shift = 0x10 - (raw & 0xf) as u8;
    let block = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(block.wrapping_sub(1), shift);
    block
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const INDEX_ARRAY_VTABLE: u32 = 0x0109_b2d4;
const OPERATOR_DELETE: u32 = 0x00aa_10f0;
fn build_subparts(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
    shapes: u32,
    array: u32,
) {
    let subpart_count = u32::from(e.mem.u16(shapes + 0x10));
    let mut vertex_base = 0u32;
    let mut previous_triangles = 0u32;
    let mut triangle = 0u32;
    for subpart in 0..subpart_count {
        let record = e.mem.u32(shapes + 0x24) + subpart * 12;
        let mut run = 0u32;
        let mut first = 0u32;
        let mut second = 0u32;
        let mut third = 0u32;
        loop {
            let triangles = e.mem.u32(shapes + 0x14);
            let entry = triangles.wrapping_add((triangle & 0xffff) * 8);
            if u16::from_le_bytes([run.to_le_bytes()[0], run.to_le_bytes()[1]]) == 0 {
                first = u32::from(e.mem.u16(entry));
                second = u32::from(e.mem.u16(entry + 2));
                third = u32::from(e.mem.u16(entry + 4));
                if first >= part_vertex_limit(e, record, vertex_base) {
                    break;
                }
                for index in [first, second, third] {
                    append_index(e, array, index.wrapping_sub(vertex_base));
                }
                triangle = triangle.wrapping_add(1);
                run = 1;
            } else if u16::from_le_bytes([second.to_le_bytes()[0], second.to_le_bytes()[1]])
                == e.mem.u16(entry)
                && u16::from_le_bytes([third.to_le_bytes()[0], third.to_le_bytes()[1]])
                    == e.mem.u16(entry + 2)
            {
                let next = u32::from(e.mem.u16(entry + 4));
                for index in [second, third, next] {
                    append_index(e, array, index.wrapping_sub(vertex_base));
                }
                first = second;
                second = third;
                third = next;
                run = run.wrapping_add(1);
                triangle = triangle.wrapping_add(1);
            } else {
                run = 0;
            }
            if (first & 0xffff) >= part_vertex_limit(e, record, vertex_base)
                || (triangle & 0xffff) >= e.mem.u32(shapes + 8)
            {
                break;
            }
        }
        let part = PartSource {
            shapes,
            record,
            array,
            vertex_base,
            triangles: triangle.wrapping_sub(previous_triangles),
        };
        build_subpart_geometry(e, this, node, colour, &part);
        previous_triangles = triangle & 0xffff;
        vertex_base = vertex_base.wrapping_add(u32::from(e.mem.u16(record + 4)));
    }
}
fn havok_of(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        0
    } else {
        e.mem.u32(this + 8)
    }
}
struct PartSource {
    shapes: u32,
    record: u32,
    array: u32,
    vertex_base: u32,
    triangles: u32,
}
fn append_index(e: &mut Engine, array: u32, value: u32) {
    let index = u32::from(e.mem.u16(array + 0xa));
    if index >= u32::from(e.mem.u16(array + 8)) {
        let step = u32::from(e.mem.u16(array + 0xe));
        typed_call!(FAMILY,0x00a5_b790, crate::havok::dispatch_ops::bhkpackednitristripsshape::resizing_up_copies_the_elements_and_zeroes_the_rest(e, Ptr::new(array), step + index));
    }
    let data = e.mem.u32(array + 4);
    let size = u32::from(e.mem.u16(array + 0xa));
    let count = e.mem.u16(array + 0xc);
    let value = u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]);
    if index >= size {
        e.mem.set_u16(
            array + 0xa,
            u16::from_le_bytes((index + 1).to_le_bytes()[..2].try_into().unwrap()),
        );
        if value != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(1));
        }
    } else {
        let old = e.mem.u16(data + index * 2);
        if value != 0 {
            if old == 0 {
                e.mem.set_u16(array + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(array + 0xc, count.wrapping_add(0xffff));
        }
    }
    e.mem.set_u16(data + index * 2, value);
}
fn build_subpart_geometry(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
    part: &PartSource,
) {
    let PartSource {
        shapes,
        record,
        array,
        vertex_base,
        triangles,
    } = *part;
    let memory = e.call(OPERATOR_NEW, &args![0x58u32]).u32();
    let data = if memory == 0 {
        0
    } else {
        e.call(TRI_SHAPE_DATA_CONSTRUCT, &args![memory]).u32()
    };
    let vertex_count = u32::from(e.mem.u16(record + 4));
    let bytes = vertex_count.saturating_mul(12);
    let vertices = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    let scale = e.mem.f32(DISPLAY_SCALE);
    let first_vertex = vertex_base & 0xffff;
    let end = vertex_count + first_vertex;
    let source = e.mem.u32(shapes + 0x18);
    let mut index = first_vertex;
    while index < end {
        let from = source.wrapping_add(index * 12);
        let to = vertices.wrapping_add(index.wrapping_sub(first_vertex).wrapping_mul(12));
        for lane in 0..3 {
            let value = x87_quiet(e.mem.f32(from + 4 * lane));
            e.mem.set_f32(to + 4 * lane, value * scale);
        }
        index = (index + 1) & 0xffff;
    }
    e.call(
        SET_DATA,
        &args![data, vertex_count, vertices, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
    let triangle_count = triangles & 0xffff;
    let bytes = (triangle_count * 3).saturating_mul(2);
    let indices = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    let used = u32::from(e.mem.u16(array + 0xa));
    let collected = e.mem.u32(array + 4);
    e.call(MEMCPY, &args![indices, collected, used * 2]);
    e.call(SET_TRIANGLES, &args![data, triangle_count, indices]);
    let memory = e.call(OPERATOR_NEW, &args![0xc4u32]).u32();
    let display = if memory == 0 {
        0
    } else {
        e.call(TRI_SHAPE_CONSTRUCT, &args![memory, data]).u32()
    };
    let handle = e.call(FIXED_STRING_CREATE, &args![DISPLAY_NAME]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        e.call(SET_NAME, &args![display, slot]);
    });
    release_fixed_string(e, handle);
    let radius = typed_call!(FAMILY,0x00ca_5310, crate::havok::dispatch_ops::bhkpackednitristripsshape::scale_is_read_from_the_havok_object_or_one(e, Ptr::<()>::new(this.addr())));
    e.mem.set_f32(display + 0x64, radius.abs());
    for slot in 0..used {
        e.mem.set_u16(collected + slot * 2, 0);
    }
    e.mem.set_u16(array + 0xa, 0);
    e.mem.set_u16(array + 0xc, 0);
    let memory = e.call(OPERATOR_NEW, &args![0x4cu32]).u32();
    let material = if memory == 0 {
        0
    } else {
        e.call(MATERIAL_PROPERTY_CONSTRUCT, &args![memory]).u32()
    };
    let (red, green, blue) = (
        e.mem.u32(colour.addr()),
        e.mem.u32(colour.addr() + 4),
        e.mem.u32(colour.addr() + 8),
    );
    e.mem.set_u32(material + 0x28, red);
    e.mem.set_u32(material + 0x2c, green);
    let references = e.mem.u32(material + 0x44);
    e.mem.set_u32(material + 0x44, references.wrapping_add(1));
    e.mem.set_u32(material + 0x30, blue);
    e.call(ATTACH_PROPERTY, &args![display, material]);
    e.vcall(node.addr(), 0xdc, &args![display, 1u32]);
}
fn part_vertex_limit(e: &Engine, record: u32, vertex_base: u32) -> u32 {
    (vertex_base & 0xffff).wrapping_add(e.mem.u32(record + 4))
}
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const DISPLAY_NAME: u32 = 0x010c_3fc0;
const DISPLAY_SCALE: u32 = 0x011b_1864;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MEMCPY: u32 = 0x00ec_44d0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SET_DATA: u32 = 0x00a6_6b30;
const SET_NAME: u32 = 0x00a5_b950;
const SET_TRIANGLES: u32 = 0x00a7_b700;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const TRI_SHAPE_DATA_CONSTRUCT: u32 = 0x00a7_b690;
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca56b0
pub fn bhk_packed_ni_tri_strips_shape_create_clone(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    process: Ptr,
) -> Ptr<BhkPackedNiTriStripsShape> {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = e
        .call(0x00ca_53b0, &args![])
        .ptr::<BhkPackedNiTriStripsShape>();
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca57a0
pub fn bhk_packed_ni_tri_strips_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_context(e);
    let empty = e.get(this, BhkPackedNiTriStripsShape::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = allocate_aligned(e, 0x30);
        let cinfo = typed_call!(FAMILY,0x00ca_5580, crate::havok::dispatch_ops::bhkpackednitristripsshape::cinfo_initialiser_clears_the_words_and_sets_the_scale_vector(e, Ptr::new(block))).cast::<()>();
        e.set(this, BhkPackedNiTriStripsShape::pInfo, cinfo);
        if !e.get(this, BhkPackedNiTriStripsShape::phkObject).is_null() {
            typed_call!(FAMILY,0x00ca_5360, crate::havok::dispatch_ops::bhkpackednitristripsshape::bhk_packed_ni_tri_strips_shape_copy_cinfo(e, this.cast(), cinfo));
        }
    }
    let info = e.get(this, BhkPackedNiTriStripsShape::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00ca5a80
pub fn kill_cinfo_frees_the_info_only_when_asked(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    destroy: u32,
) {
    let (word, saved) = enter_context(e);
    if destroy.to_le_bytes()[0] != 0 {
        let cinfo = e.get(this, BhkPackedNiTriStripsShape::pInfo).addr();
        if cinfo != 0 {
            typed_call!(FAMILY,0x00ca_5620, crate::havok::dispatch_ops::bhkpackednitristripsshape::cinfo_destructor_releases_the_pointer_once_and_clears_it(e, Ptr::new(cinfo)));
            let shift = u32::from(e.mem.u8(cinfo - 1));
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, cinfo - shift]);
        }
        e.set(this, BhkPackedNiTriStripsShape::pInfo, Ptr::NULL);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca5da0
pub fn bhk_packed_ni_tri_strips_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    node: Ptr,
    colour: Ptr,
) {
    let (word, saved) = enter_context(e);
    let havok = havok_of(e, this.addr());
    let shapes = e.mem.u32(havok + 0x84);
    e.with_stack(0x10, |e, array| {
        e.mem.set_u32(array.addr(), INDEX_ARRAY_VTABLE);
        e.mem.set_u16(array.addr() + 0xe, 1);
        build_subparts(e, this, node, colour, shapes, array.addr());
        let data = e.mem.u32(array.addr() + 4);
        e.call(OPERATOR_DELETE, &args![data]);
    });
    e.mem.set_u32(word, saved);
}
