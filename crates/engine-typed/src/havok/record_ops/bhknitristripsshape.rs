use super::layouts::BhkNiTriStripsShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_DESTRUCTOR_BODY: u32 = 0x00cd_2de0;
const OBJECT_COUNT: u32 = 0x0126_82e4;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const VTABLE: u32 = 0x010c_771c;
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
fn part_count(e: &Engine, this: u32) -> u32 {
    if this != 0 {
        let havok = e.mem.u32(this + 8);
        if havok != 0 {
            return e.mem.u32(havok + 0xa0);
        }
    }
    0
}
fn part_record(e: &Engine, this: u32, index: u32) -> u32 {
    if this != 0 {
        let havok = e.mem.u32(this + 8);
        if havok != 0 {
            return e.mem.u32(havok + 0x98).wrapping_add(index.wrapping_mul(8));
        }
    }
    EMPTY_SUBPART
}
const EMPTY_SUBPART: u32 = 0x0126_82f0;
const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
fn part_material(e: &Engine, record: u32) -> u32 {
    let data = e.mem.u32(record);
    if data == 0 {
        0
    } else {
        u32::from(e.mem.u16(data + 0xc) >> 6) & 0x1f
    }
}
const DISPLAY_NAME: u32 = 0x010c_3fdc;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const NI_TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
const NI_TRI_STRIPS_RTTI: u32 = 0x011f_4a70;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const SET_NAME: u32 = 0x00a5_b950;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const ARRAY_VTABLE: u32 = 0x010c_7600;
const MESH_SHAPE_COPY_SCALE: u32 = 0x00ca_4d20;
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
const FREED_CINFO_VTABLE: u32 = 0x010c_759c;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const OPERATOR_DELETE: u32 = 0x00aa_10f0;
const CLASS_RTTI: u32 = 0x0126_82e8;
const NAME_SUBPARTS: u32 = 0x010c_7708;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
fn add_part_strings(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, strings: u32, index: u32) {
    let text = e
        .call(NI_GET_VIEWER_STRING_NUMBER, &args![NAME_PART, index])
        .u32();
    set_viewer_string_inline(e, strings, text);
    let record = part_record(e, this.addr(), index);
    let material = part_material(e, record);
    let text = e
        .call(
            NI_GET_VIEWER_STRING_MATERIAL,
            &args![NAME_MATERIAL, material],
        )
        .u32();
    set_viewer_string_inline(e, strings, text);
    let word = e.mem.u32(record + 4);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), word);
        e.call(PART_ADD_VIEWER_STRINGS, &args![local, strings]);
    });
}
const NAME_MATERIAL: u32 = 0x010c_59cc;
const NAME_PART: u32 = 0x010c_7700;
const NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
const PART_ADD_VIEWER_STRINGS: u32 = 0x00c8_49b0;
fn set_viewer_string_inline(e: &mut Engine, strings: u32, text: u32) {
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + index]);
    }
    let data = e.mem.u32(strings + 4);
    let size = u32::from(e.mem.u16(strings + 0xa));
    let present = e.mem.u16(strings + 0xc);
    if index >= size {
        e.mem.set_u16(
            strings + 0xa,
            u16::from_le_bytes((index + 1).to_le_bytes()[..2].try_into().unwrap()),
        );
        if text != 0 {
            e.mem.set_u16(strings + 0xc, present.wrapping_add(1));
        }
    } else {
        let old = e.mem.u32(data + index * 4);
        if text != 0 {
            if old == 0 {
                e.mem.set_u16(strings + 0xc, present.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(strings + 0xc, present.wrapping_add(0xffff));
        }
    }
    e.mem.set_u32(data + index * 4, text);
}
const STRINGS_GROW: u32 = 0x0096_ad30;
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const ARRAY_SET_AT: u32 = 0x00ca_49a0;
const ARRAY_SET_SIZE: u32 = 0x00ca_47f0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const OBJECT_LINKED: u32 = 0x00a6_7000;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
const ARRAY_CLEAR: u32 = 0x00ca_4b20;
const CINFO_FLOAT: u32 = 0x010c_72c0;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [4u32, 0x20, 0x24, 0x28, 0x2c] {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}
fn write_stream_word(e: &mut Engine, stream: u32, value: u32) {
    let io = e.mem.u32(stream + 0x250);
    let function = e.mem.u32(io + 0xc);
    let written = e.with_stack(8, |e, cells| {
        e.mem.set_u32(cells.addr(), value);
        e.mem.set_u32(cells.addr() + 4, 4);
        e.call(function, &args![io, cells, 4u32, cells.addr() + 4, 1u32])
            .u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(written));
}
// Typed from 00ca6590
pub fn bhk_ni_tri_strips_shape_destructor(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    e.call(BASE_DESTRUCTOR_BODY, &args![this]);
}

// Typed from 00ca6620
pub fn radius_is_read_from_the_havok_object_or_one(e: &mut Engine, this: Ptr) -> f32 {
    if !this.is_null() {
        let havok = e.mem.u32(this.addr() + 8);
        if havok != 0 {
            return x87_quiet(e.mem.f32(havok + 0x80));
        }
    }
    1.0
}

// Typed from 00ca6720
pub fn bhk_ni_tri_strips_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    destination: Ptr,
    process: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    for offset in [0x20u32, 0x24, 0x28, 0x2c] {
        let value = e.mem.f32(cinfo + offset);
        e.mem.set_f32(cinfo + offset, scale * value);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, destination, process]);
}

// Typed from 00ca6810
pub fn bhk_ni_tri_strips_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) -> bool {
    let count = part_count(e, this.addr()) as i32;
    for index in 0..count {
        let record = part_record(e, this.addr(), index as u32);
        let data = e.mem.u32(record);
        if data != 0 {
            e.vcall(data, 0x54, &args![stream]);
        }
    }
    e.call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00ca6880
pub fn bhk_ni_tri_strips_shape_is_equal(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    other: Ptr<BhkNiTriStripsShape>,
) -> bool {
    if !e.call(SHAPE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let count = part_count(e, this.addr());
    if !other.is_null() && e.mem.u32(other.addr() + 8) != 0 {
        count == part_count(e, other.addr())
    } else {
        count == 0
    }
}

// Typed from 00ca68d0
pub fn bhk_ni_tri_strips_shape_q_sub_material(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    index: u32,
) -> u32 {
    if index == 0xffff_ffff {
        return e.get(this, BhkNiTriStripsShape::eMaterial) & 0x1f;
    }
    let record = part_record(e, this.addr(), index >> 0x14);
    part_material(e, record)
}

// Typed from 00ca6920
pub fn bhk_ni_tri_strips_shape_get_sub_material_var_type(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    index: u32,
    mask: u32,
) -> bool {
    if index == 0xffff_ffff {
        return e.get(this, BhkNiTriStripsShape::eMaterial) & mask != 0;
    }
    let record = part_record(e, this.addr(), index >> 0x14);
    let data = e.mem.u32(record);
    if data == 0 {
        return false;
    }
    match mask {
        0x20 => (e.mem.u8(data + 0xc) >> 5) & 1 != 0,
        0x40 => (e.mem.u16(data + 0xc) >> 0xb) & 1 != 0,
        _ => false,
    }
}

// Typed from 00ca6b60
pub fn bhk_ni_tri_strips_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    node: Ptr,
    flag: u32,
) {
    let (word, saved) = enter_context(e);
    let count = part_count(e, this.addr()) as i32;
    for index in 0..count {
        let record = part_record(e, this.addr(), index as u32);
        let data = e.mem.u32(record);
        if data == 0 {
            continue;
        }
        let mut class = e.vcall(data, 8, &args![]).u32();
        let mut is_strips = false;
        while class != 0 {
            if class == NI_TRI_STRIPS_RTTI {
                is_strips = true;
                break;
            }
            class = e.mem.u32(class + 4);
        }
        if !is_strips {
            continue;
        }
        let memory = e.call(OPERATOR_NEW, &args![0xc4u32]).u32();
        let display = if memory != 0 {
            e.call(NI_TRI_STRIPS_CONSTRUCT, &args![memory, data]).u32()
        } else {
            0
        };
        let handle = e.call(FIXED_STRING_CREATE, &args![DISPLAY_NAME]).u32();
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            e.call(SET_NAME, &args![display, slot]);
        });
        release_fixed_string(e, handle);
        let radius = typed_call!(FAMILY,0x00ca_6620, crate::havok::record_ops::bhknitristripsshape::radius_is_read_from_the_havok_object_or_one(e, this.cast()));
        e.mem.set_f32(display + 0x64, radius.abs());
        let material = part_material(e, record);
        typed_call!(
            FAMILY,
            0x00c8_11f0,
            crate::havok::sdk::bhkutilfunctions::bhk_util_functions_prepare_debug_geom(
                e,
                display,
                node.addr(),
                material,
                Ptr::new(flag)
            )
        );
        e.vcall(node.addr(), 0xdc, &args![display, 1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6d40
pub fn bhk_ni_tri_strips_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    created: Ptr,
) -> Ptr {
    let (word, saved) = enter_context(e);
    let empty = e.get(this, BhkNiTriStripsShape::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let cinfo = allocate_aligned(e, 0x40);
        e.mem.set_u32(cinfo, 0);
        e.mem.set_f32(cinfo + 4, 0.0);
        e.mem.set_u32(cinfo + 0x10, 0);
        e.mem.set_u32(cinfo + 0x1c, 1);
        e.mem.set_u32(cinfo + 0x14, 0);
        e.mem.set_u32(cinfo + 0x18, 0);
        e.mem.set_u32(cinfo + 0xc, 0);
        e.mem.set_u32(cinfo + 8, ARRAY_VTABLE);
        for offset in [0x20u32, 0x24, 0x28, 0x2c] {
            e.mem.set_f32(cinfo + offset, 0.0);
        }
        for offset in [0x20u32, 0x24, 0x28] {
            e.mem.set_f32(cinfo + offset, 1.0);
        }
        e.set(this, BhkNiTriStripsShape::pInfo, Ptr::new(cinfo));
        if !e.get(this, BhkNiTriStripsShape::phkObject).is_null() {
            typed_call!(
                FAMILY,
                0x00c8_4e20,
                crate::havok::scalar::bhk_shape_copy_cinfo(e, this.cast(), Ptr::new(cinfo))
            );
            let havok = e.get(this, BhkNiTriStripsShape::phkObject);
            if havok.is_null() {
                for offset in [0x20u32, 0x24, 0x28] {
                    e.mem.set_f32(cinfo + offset, 1.0);
                }
            } else {
                e.call(MESH_SHAPE_COPY_SCALE, &args![havok, cinfo]);
            }
        }
    }
    let info = e.get(this, BhkNiTriStripsShape::pInfo);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00ca6e60
pub fn bhk_ni_tri_strips_shape_kill_cinfo(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    destroy: u32,
) {
    let (word, saved) = enter_context(e);
    if destroy.to_le_bytes()[0] != 0 {
        let cinfo = e.get(this, BhkNiTriStripsShape::pInfo).addr();
        if cinfo != 0 {
            let data = e.mem.u32(cinfo + 0xc);
            e.mem.set_u32(cinfo + 8, FREED_CINFO_VTABLE);
            e.call(OPERATOR_DELETE, &args![data]);
            let shift = u32::from(e.mem.u8(cinfo - 1));
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, cinfo - shift]);
        }
        e.set(this, BhkNiTriStripsShape::pInfo, Ptr::NULL);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca6f10
pub fn bhk_ni_tri_strips_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    let array = strings.addr();
    e.call(SHAPE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, array, text);
    let total = part_count(e, this.addr());
    let text = e
        .call(NI_GET_VIEWER_STRING_NUMBER, &args![NAME_SUBPARTS, total])
        .u32();
    push_viewer_string(e, array, text);
    let mut first = total;
    let mut last = 0;
    if total > 5 {
        last = total - 5;
        first = 5;
        if last > 3 {
            last = 3;
        }
    }
    for index in 0..first {
        add_part_strings(e, this, array, index);
    }
    for back in 0..last {
        add_part_strings(e, this, array, total - back - 1);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca76b0
pub fn bhk_ni_tri_strips_shape_link_object(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let count = e.call(STREAM_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    let array = cinfo + 8;
    if e.mem.u32(stream.addr() + 4) < 2 {
        e.call(ARRAY_SET_SIZE, &args![array, count]);
        for _ in 0..count {
            let size = e.mem.u32(array + 0xc);
            if size >= e.mem.u32(array + 8) {
                let step = e.mem.u32(array + 0x14);
                e.call(ARRAY_SET_SIZE, &args![array, step + size]);
            }
            e.with_stack(8, |e, entry| {
                e.call(ARRAY_SET_AT, &args![array, size, entry]);
            });
        }
    }
    for index in 0..count {
        let object = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        e.call(OBJECT_LINKED, &args![object]);
        let slot = e.mem.u32(cinfo + 0xc) + index * 8;
        let old = e.mem.u32(slot);
        if old != object {
            release_reference(e, old);
            e.mem.set_u32(slot, object);
            if object != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
            }
        }
    }
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00ca77f0
pub fn bhk_ni_tri_strips_shape_save_binary(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) {
    let (word, saved) = enter_context(e);
    let stream_addr = stream.addr();
    let (cinfo, created) = e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![created]).u32();
        (cinfo, e.mem.u8(created.addr()))
    });
    let local = e.mem.alloc(0x18);
    e.mem.set_u32(local, ARRAY_VTABLE);
    e.mem.set_u32(local + 0x14, 1);
    let count = e.mem.u32(cinfo + 0x14) as i32;
    for index in 0..count {
        let entry = e.mem.u32(cinfo + 0xc).wrapping_add(index as u32 * 8);
        let size = e.mem.u32(local + 0xc);
        if size >= e.mem.u32(local + 8) {
            let step = e.mem.u32(local + 0x14);
            e.call(ARRAY_SET_SIZE, &args![local, step + size]);
        }
        e.call(ARRAY_SET_AT, &args![local, size, entry]);
    }
    let array = cinfo + 8;
    e.call(ARRAY_CLEAR, &args![array]);
    e.call(ARRAY_SET_SIZE, &args![array, 0u32]);
    let constant = x87_quiet_bits(e.mem.u32(CINFO_FLOAT));
    e.mem.set_u32(cinfo + 4, constant);
    let swap = e.mem.u8(stream_addr + 0x1e4) != 1;
    if swap {
        swap_cinfo_words(e, cinfo);
    }
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    write_stream_word(e, stream_addr, count as u32);
    for index in 0..count {
        let object = e.mem.u32(e.mem.u32(local + 4) + index as u32 * 8);
        e.vcall(stream_addr, 0x30, &args![object]);
    }
    write_stream_word(e, stream_addr, count as u32);
    for index in 0..count {
        let value = e.mem.u32(e.mem.u32(local + 4) + index as u32 * 8 + 4);
        write_stream_word(e, stream_addr, value);
    }
    if e.mem.u8(stream_addr + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    e.vcall(this.addr(), 0xa4, &args![u32::from(created)]);
    let data = e.mem.u32(local + 4);
    e.call(OPERATOR_DELETE, &args![data]);
    e.mem.free(local);
    e.mem.set_u32(word, saved);
}
