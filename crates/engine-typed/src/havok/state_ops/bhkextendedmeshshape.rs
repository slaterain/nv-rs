use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_LOAD_BINARY: u32 = 0x00c8_4d00;
const STREAM_AFTER_LOAD: u32 = 0x00a6_45b0;
fn stream_transfer(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    length: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = match length {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
const BASE_IS_EQUAL: u32 = 0x00c8_4dc0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn assign_pointer(e: &mut Engine, slot: u32, source: u32) {
    let old = e.mem.u32(slot);
    if old != e.mem.u32(source) {
        if old != 0 {
            release_ni_object(e, old);
        }
        let new = e.mem.u32(source);
        e.mem.set_u32(slot, new);
        if new != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
        }
    }
}
fn construct_shape(e: &mut Engine, block: u32) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00c8_7c30, crate::havok::sdk::support_21_the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word::the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(e, Ptr::new(block)));
    e.mem.set_u32(block, SHAPE_BASE_VTABLE_A);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    bump(e, COUNT_BASE_A);
    e.mem.set_u32(block, SHAPE_BASE_VTABLE_B);
    bump(e, COUNT_BASE_B);
    e.mem.set_u32(block, SHAPE_VTABLE);
    e.mem.set_u32(block + 0x14, 0);
    bump(e, COUNT_SHAPE);
    block
}
const COUNT_BASE_A: u32 = 0x0126_80f8;
const COUNT_BASE_B: u32 = 0x0126_86d0;
const COUNT_SHAPE: u32 = 0x0126_8678;
const SHAPE_BASE_VTABLE_A: u32 = 0x0103_0bf4;
const SHAPE_BASE_VTABLE_B: u32 = 0x010c_44e4;
const SHAPE_VTABLE: u32 = 0x010c_a744;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const BASE_COPY_MEMBERS: u32 = 0x00c8_4df0;
fn mulps_lane(first: u32, second: u32) -> u32 {
    if f32::from_bits(first).is_nan() {
        x87_quiet_bits(first)
    } else if f32::from_bits(second).is_nan() {
        x87_quiet_bits(second)
    } else {
        (f32::from_bits(first) * f32::from_bits(second)).to_bits()
    }
}
const CINFO_VECTOR_CONSTANT: u32 = 0x0101_2068;
fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block.to_le_bytes()[0] & 0xf);
    let aligned = block.wrapping_add(u32::from(distance));
    e.mem.set_u8(aligned.wrapping_sub(1), distance);
    aligned
}
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const HK_SHAPE_CONSTRUCT: u32 = 0x00d5_69c0;
const HK_SHAPE_FLOAT: u32 = 0x011b_153c;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn saturating_times(a: u32, b: u32) -> u32 {
    a.saturating_mul(b)
}
const SUBPART_CONSTRUCTOR: u32 = 0x00e4_6e80;
const SUBPART_DESTRUCTOR: u32 = 0x00cc_bb50;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const BASE_SAVE_BINARY: u32 = 0x00c8_4d50;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00cd_2fd0;
const SHAPE_RTTI: u32 = 0x0126_867c;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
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
// Typed from 00ca5940
pub fn bhk_extended_mesh_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.with_stack(8, |e, locals| {
        let cinfo = e.vcall(this.addr(), 0xb4, &args![locals.addr() + 3]).u32();
        e.call(BASE_LOAD_BINARY, &args![this, stream]);
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, cinfo + 8, 4, Some(4), 1);
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, cinfo + 0x10, 0x10, Some(4), 1);
    });
    e.call(STREAM_AFTER_LOAD, &args![stream]);
}

// Typed from 00ccba30
pub fn bhk_extended_mesh_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 0x14);
    e.vcall(data, 0x54, &args![stream]);
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .u32()
}

// Typed from 00ccba50
pub fn bhk_extended_mesh_shape_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.mem.u32(this.addr() + 0x14) == e.mem.u32(other.addr() + 0x14)
}

// Typed from 00ccba70
pub fn bhk_extended_mesh_shape_q_sub_material(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let shape = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    if index == 0xffff_ffff {
        return 0x24;
    }
    let record = typed_call!(
        FAMILY,
        0x00d5_5530,
        crate::havok::record_ops::hkpextendedmeshshape::get_mesh_material(
            e,
            Ptr::new(shape),
            index
        )
    );
    e.mem.u32(record + 4)
}

// Typed from 00ccbaa0
pub fn pointer_wrapper_holds_a_counted_reference(e: &mut Engine, this: Ptr, object: u32) -> Ptr {
    let wrapper = this.addr();
    e.mem.set_u32(wrapper, 0);
    e.mem.set_u32(wrapper + 4, 0);
    let old = e.mem.u32(wrapper + 4);
    if old != object {
        if old != 0 {
            release_ni_object(e, old);
        }
        e.mem.set_u32(wrapper + 4, object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
    this
}

// Typed from 00ccbce0
pub fn bhk_extended_mesh_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(
        FAMILY,
        0x00c8_4e20,
        crate::havok::scalar::bhk_shape_copy_cinfo(e, this, Ptr::new(cinfo))
    );
    let me = this.addr();
    let shape = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    assign_pointer(e, cinfo + 4, me + 0x14);
    let scale = x87_quiet_bits(e.mem.u32(shape + 0xe4));
    e.mem.set_u32(cinfo + 8, scale);
    for lane in 0..4 {
        let word = e.mem.u32(shape + 0x80 + 4 * lane);
        e.mem.set_u32(cinfo + 0x10 + 4 * lane, word);
    }
}

// Typed from 00ccbd70
pub fn factory_builds_a_shape_or_nothing(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    construct_shape(e, block)
}

// Typed from 00ccbe10
pub fn bhk_extended_mesh_shape_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![0x18u32]).u32();
    let clone = construct_shape(e, block);
    e.vcall(this.addr(), 0xc4, &args![clone, context]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ccbf00
pub fn bhk_extended_mesh_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, context: u32) {
    let me = this.addr();
    let cinfo = e.with_stack(4, |e, flag| e.vcall(me, 0xb4, &args![flag]).u32());
    let scale = x87_quiet_bits(e.mem.u32(context + 0x10));
    let mut lanes = [0u32; 4];
    for (lane, word) in lanes.iter_mut().enumerate() {
        *word = e
            .mem
            .u32(cinfo + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"));
    }
    for (lane, word) in lanes.iter().enumerate() {
        e.mem.set_u32(
            cinfo + 0x10 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            mulps_lane(scale, *word),
        );
    }
    assign_pointer(e, clone + 0x14, me + 0x14);
    e.call(BASE_COPY_MEMBERS, &args![this, clone, context]);
}

// Typed from 00ccbfa0
pub fn bhk_extended_mesh_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let missing = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = aligned_allocate(e, 0x30);
        let constant = e.global::<u32>(CINFO_VECTOR_CONSTANT);
        e.mem.set_u32(block, 0);
        e.mem.set_u32(block + 4, 0);
        e.mem.set_u32(block + 8, 0);
        for lane in 0..4 {
            e.mem.set_u32(block + 0x10 + 4 * lane, constant);
        }
        e.mem.set_u32(me + 0xc, block);
        if e.mem.u32(me + 8) != 0 {
            typed_call!(
                FAMILY,
                0x00cc_bce0,
                crate::havok::state_ops::bhkextendedmeshshape::bhk_extended_mesh_shape_copy_cinfo(
                    e, this, block
                )
            );
        }
    }
    let cinfo = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00ccc080
pub fn bhk_extended_mesh_shape_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let block = havok_allocate(e, 0xf0);
    let float = x87_quiet_bits(e.global::<u32>(HK_SHAPE_FLOAT));
    let shape = e
        .call(HK_SHAPE_CONSTRUCT, &args![block, float, 0xcu32])
        .u32();
    e.mem.set_u32(shape + 0xb0, 0xf);
    let scale = x87_quiet_bits(e.mem.u32(cinfo + 8));
    e.mem.set_u32(shape + 0xe4, scale);
    typed_call!(
        FAMILY,
        0x00d5_54c0,
        crate::havok::sdk::support_94_the_count_is_computed_once_and_cached::copies_the_vector(
            e,
            Ptr::new(shape),
            Ptr::new(cinfo + 0x10)
        )
    );
    let data = e.mem.u32(cinfo + 4);
    if e.mem.u32(data + 8) != 0 {
        e.with_stack(0x54, |e, record| {
            let record = record.addr();
            let mut index = 0u32;
            let mut offset = 0u32;
            loop {
                let element = e.mem.u32(data + 0xc).wrapping_add(offset);
                e.mem.set_u8(record, 0);
                e.mem.set_u8(record + 1, 1);
                e.mem.set_u16(record + 2, 8);
                e.mem.set_u32(record + 4, 0);
                e.mem.set_u16(record + 8, 1);
                e.mem.set_u16(record + 0xa, 1);
                let block = e.mem.u32(element + 0x10);
                e.mem.set_u32(record + 0xc, block);
                e.mem.set_u32(record + 0x10, 0);
                let triangles = e.mem.u32(element + 8);
                e.mem.set_u32(record + 0x14, triangles);
                let vertices = e.mem.u32(element + 4);
                e.mem.set_u32(record + 0x18, vertices);
                e.mem.set_u32(record + 0x1c, 0xc);
                let vertex_count = e.mem.u32(element);
                e.mem.set_u32(record + 0x20, vertex_count);
                for lane in 0..4 {
                    e.mem.set_u32(record + 0x30 + 4 * lane, 0);
                }
                let indices = e.mem.u32(element + 0xc);
                e.mem.set_u32(record + 0x40, indices);
                e.mem.set_u32(record + 0x44, 6);
                e.mem.set_u8(record + 0x48, 2);
                e.mem.set_u8(record + 0x49, 0);
                e.mem.set_u32(record + 0x50, 0);
                e.vcall(shape, 0x34, &args![record]);
                offset = offset.wrapping_add(0x14);
                index += 1;
                if index >= e.mem.u32(data + 8) {
                    break;
                }
            }
        });
    }
    assign_pointer(e, me + 0x14, cinfo + 4);
    e.vcall(me, 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(me, 0xbc, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc440
pub fn sub_part_load_reads_the_arrays_and_the_block(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me, 4, Some(4), 1);
    let vertex_count = e.mem.u32(me);
    let size = saturating_times(vertex_count.wrapping_mul(3), 4);
    let vertices = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let vertex_bytes = e.mem.u32(me).wrapping_mul(12);
    e.mem.set_u32(me + 4, vertices);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, vertices, vertex_bytes, Some(4), 1);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me + 8, 4, Some(4), 1);
    let triangle_count = e.mem.u32(me + 8);
    let size = saturating_times(triangle_count.wrapping_mul(3), 2);
    let indices = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let index_bytes = e.mem.u32(me + 8).wrapping_mul(6);
    e.mem.set_u32(me + 0xc, indices);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, indices, index_bytes, Some(2), 1);
    let (first, second) = e.with_stack(8, |e, locals| {
        let locals = locals.addr();
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, locals, 4, Some(4), 1);
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, locals + 4, 4, Some(4), 1);
        (e.mem.u32(locals), e.mem.u32(locals + 4))
    });
    let block = aligned_allocate(e, 0x18);
    e.mem.set_u32(block + 4, second);
    e.mem.set_u32(block, first);
    e.mem.set_u32(me + 0x10, block);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc620
pub fn sub_part_save_writes_what_load_reads(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, me, 4, Some(4), 1);
    let vertex_bytes = e.mem.u32(me).wrapping_mul(12);
    let vertices = e.mem.u32(me + 4);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, vertices, vertex_bytes, Some(4), 1);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, me + 8, 4, Some(4), 1);
    let index_bytes = e.mem.u32(me + 8).wrapping_mul(6);
    let indices = e.mem.u32(me + 0xc);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, indices, index_bytes, Some(2), 1);
    let block = e.mem.u32(me + 0x10);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, block, 4, Some(4), 1);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, block + 4, 4, Some(4), 1);
}

// Typed from 00ccc7e0
pub fn bhk_extended_mesh_shape_data_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let (word, saved) = enter_scope(e);
    let me = this.addr();
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, me + 8, 4, Some(4), 1);
    let count = e.mem.u32(me + 8);
    let size = saturating_times(count, 0x14).saturating_add(4);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let array = if block != 0 {
        e.mem.set_u32(block, count);
        e.call(
            VECTOR_CONSTRUCTOR_ITERATOR,
            &args![
                block + 4,
                0x14u32,
                count,
                SUBPART_CONSTRUCTOR,
                SUBPART_DESTRUCTOR
            ],
        );
        block + 4
    } else {
        0
    };
    e.mem.set_u32(me + 0xc, array);
    if e.mem.u32(me + 8) != 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let element = e.mem.u32(me + 0xc).wrapping_add(offset);
            typed_call!(FAMILY,0x00cc_c440, crate::havok::state_ops::bhkextendedmeshshape::sub_part_load_reads_the_arrays_and_the_block(e, Ptr::new(element), stream));
            offset = offset.wrapping_add(0x14);
            index += 1;
            if index >= e.mem.u32(me + 8) {
                break;
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ccc920
pub fn bhk_extended_mesh_shape_data_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, me + 8, 4, Some(4), 1);
    if e.mem.u32(me + 8) != 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let element = e.mem.u32(me + 0xc).wrapping_add(offset);
            typed_call!(
                FAMILY,
                0x00cc_c620,
                crate::havok::state_ops::bhkextendedmeshshape::sub_part_save_writes_what_load_reads(
                    e,
                    Ptr::new(element),
                    stream
                )
            );
            index += 1;
            offset = offset.wrapping_add(0x14);
            if index >= e.mem.u32(me + 8) {
                break;
            }
        }
    }
}

// Typed from 00cccf00
pub fn bhk_extended_mesh_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let me = this.addr();
    e.with_stack(8, |e, locals| {
        let locals = locals.addr();
        e.vcall(me, 0xb4, &args![locals + 4]);
        let shape = e.mem.u32(me + 8);
        e.call(BASE_SAVE_BINARY, &args![this, stream]);
        let scale = x87_quiet_bits(e.mem.u32(shape + 0xe4));
        e.mem.set_u32(locals, scale);
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, locals, 4, Some(4), 1);
        let writer = e.mem.u32(stream + 0x250);
        stream_transfer(e, writer, 0xc, shape + 0x80, 0x10, Some(0x10), 1);
        let data = e.mem.u32(me + 0x14);
        e.vcall(stream, 0x30, &args![data]);
        let flag = e.mem.u32(locals + 4);
        e.vcall(me, 0xa4, &args![flag]);
    });
}

// Typed from 00cccfd0
pub fn bhk_extended_mesh_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(SHAPE_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
