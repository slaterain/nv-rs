use super::layouts::BhkPackedNiTriStripsShape;
use engine_core::prelude::*;
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
const OBJECT_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
fn havok_of(e: &Engine, this: u32) -> u32 {
    if this == 0 {
        0
    } else {
        e.mem.u32(this + 8)
    }
}
const SHAPE_IS_EQUAL: u32 = 0x00c8_4dc0;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
fn write_stream_bytes(e: &mut Engine, stream: u32, data: u32, size: u32) {
    let io = e.mem.u32(stream + 0x250);
    let function = e.mem.u32(io + 0xc);
    let written = e.with_stack(4, |e, cell| {
        e.mem.set_u32(cell.addr(), size);
        e.call(function, &args![io, data, size, cell, 1u32]).u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(written));
}
const CLASS_RTTI: u32 = 0x0126_82dc;
const NAME_MATERIAL: u32 = 0x010c_59cc;
const NAME_PART: u32 = 0x010c_7700;
const NAME_SUBPARTS: u32 = 0x010c_7708;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_MATERIAL: u32 = 0x00a7_d4d0;
const NI_GET_VIEWER_STRING_NUMBER: u32 = 0x00a7_d510;
const PART_ADD_VIEWER_STRINGS: u32 = 0x00c8_49b0;
const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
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
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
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
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
fn release_reference(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca5460
pub fn bhk_packed_ni_tri_strips_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    destination: Ptr,
    process: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    assert_aligned(cinfo + 0x10);
    for lane in 0..4 {
        let address = cinfo + 0x10 + 4 * lane;
        let value = e.mem.f32(address);
        e.mem.set_f32(address, scale * value);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, destination, process]);
}

// Typed from 00ca54c0
pub fn bhk_packed_ni_tri_strips_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    stream: Ptr,
) -> u8 {
    let havok = havok_of(e, this.addr());
    let data = e.mem.u32(havok + 0x84);
    e.vcall(data, 0x54, &args![stream]);
    e.call(OBJECT_REGISTER_STREAMABLES, &args![this, stream])
        .u8()
}

// Typed from 00ca54f0
pub fn bhk_packed_ni_tri_strips_shape_is_equal(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    other: Ptr<BhkPackedNiTriStripsShape>,
) -> bool {
    if !e.call(SHAPE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let theirs = havok_of(e, other.addr());
    let ours = havok_of(e, this.addr());
    e.mem.u32(ours + 0x84) == e.mem.u32(theirs + 0x84)
}

// Typed from 00ca5540
pub fn bhk_packed_ni_tri_strips_shape_q_sub_material(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    index: u32,
) -> u32 {
    let havok = havok_of(e, this.addr());
    let part = index >> 24;
    if index != 0xffff_ffff {
        let data = e.mem.u32(havok + 0x84);
        if part < u32::from(e.mem.u16(data + 0x10)) {
            let table = e.mem.u32(data + 0x24);
            return e.mem.u32(table + part * 12 + 8);
        }
    }
    e.get(this, BhkPackedNiTriStripsShape::eMaterial) & 0x1f
}

// Typed from 00ca59d0
pub fn bhk_packed_ni_tri_strips_shape_save_binary(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    stream: Ptr,
) {
    let created = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]);
        e.mem.u8(created.addr())
    });
    let havok = e.mem.u32(this.addr() + 8);
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    let scale = x87_quiet_bits(e.mem.u32(havok + 0xa0));
    e.with_stack(4, |e, copy| {
        e.mem.set_u32(copy.addr(), scale);
        write_stream_bytes(e, stream.addr(), copy.addr(), 4);
    });
    write_stream_bytes(e, stream.addr(), havok + 0x90, 0x10);
    let data = e.mem.u32(havok + 0x84);
    e.vcall(stream.addr(), 0x30, &args![data]);
    e.vcall(this.addr(), 0xa4, &args![u32::from(created)]);
}

// Typed from 00ca5b20
pub fn bhk_packed_ni_tri_strips_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    let array = strings.addr();
    e.call(SHAPE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, array, text);
    let havok = havok_of(e, this.addr());
    let data = e.mem.u32(havok + 0x84);
    let total = u32::from(e.mem.u16(data + 0x10));
    let text = e
        .call(NI_GET_VIEWER_STRING_NUMBER, &args![NAME_SUBPARTS, total])
        .u32();
    push_viewer_string(e, array, text);
    for index in 0..total.min(5) {
        let text = e
            .call(NI_GET_VIEWER_STRING_NUMBER, &args![NAME_PART, index])
            .u32();
        set_viewer_string_inline(e, array, text);
        let data = e.mem.u32(havok + 0x84);
        let record = e.mem.u32(data + 0x24) + index * 12;
        let first = e.mem.u32(record);
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), first);
            e.call(PART_ADD_VIEWER_STRINGS, &args![local, strings]);
        });
        let data = e.mem.u32(havok + 0x84);
        let record = e.mem.u32(data + 0x24) + index * 12;
        let material = e.mem.u32(record + 8);
        let text = e
            .call(
                NI_GET_VIEWER_STRING_MATERIAL,
                &args![NAME_MATERIAL, material],
            )
            .u32();
        set_viewer_string_inline(e, array, text);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc3b0
pub fn link_object_stores_the_linked_object_as_a_counted_pointer(
    e: &mut Engine,
    this: Ptr<BhkPackedNiTriStripsShape>,
    stream: Ptr,
) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let object = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let old = e.mem.u32(cinfo + 4);
    if old != object {
        release_reference(e, old);
        e.mem.set_u32(cinfo + 4, object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
        }
    }
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
}
