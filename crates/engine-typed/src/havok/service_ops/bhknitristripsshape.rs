use super::layouts::BhkNiTriStripsShape;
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
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
fn load_old_mesh_shape(e: &mut Engine, this: Ptr<BhkNiTriStripsShape>, stream: u32, cinfo: u32) {
    let name = if e.mem.u8(stream + 8) == 0 {
        WARNING_DEFAULT_NAME
    } else {
        stream + 8
    };
    let stream_ptr = Ptr::<()>::new(stream);
    e.with_stack(0x200, |e, buffer| {
        e.with_stack(0xc, |e, ostream| {
            typed_call!(FAMILY,0x00cc_0500, crate::havok::object_ops::hkostream::hk_ostream_constructor(e, ostream, buffer.addr(), 0x200u32, 1u32));
            let mut chain = ostream.addr();
            for text in [
                WARNING_FILE,
                stream + 0xe0,
                WARNING_MIDDLE,
                name,
                WARNING_END,
            ] {
                chain = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(chain), Ptr::new(text))).addr();
            }
            let logger = e.mem.u32(LOGGER);
            e.vcall(
                logger,
                0xc,
                &args![1u32, 0x234f_2250u32, buffer, WARNING_SOURCE, 0xaau32],
            );
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, ostream.cast()));
        });
    });
    e.call(OBJECT_LOAD_BINARY, &args![this, stream_ptr]);
    e.with_stack(0xc0, |e, block| {
        let base = block.addr();
        typed_call!(FAMILY,0x00ca_7310, crate::havok::dispatch_ops::bhknitristripsshape::mesh_block_initialiser_and_destructor_work_on_twelve_arrays(e, block));
        let io = e.mem.u32(stream + 0x24c);
        let function = e.mem.u32(io + 8);
        let read = e
            .call(function, &args![io, base, 0xc0u32, 0u32, 0u32])
            .u32();
        let total = e.mem.u32(io + 4);
        e.mem.set_u32(io + 4, total.wrapping_add(read));
        empty_cinfo_arrays(e, base, false);
        let swap = e.mem.u8(stream + 0x1e5) != 1;
        let mut material = e.mem.u32(base);
        if swap {
            material = material.swap_bytes();
            let second = e.mem.u32(base + 4).swap_bytes();
            e.mem.set_u32(base, material);
            e.mem.set_u32(base + 4, second);
        }
        let radius = x87_quiet_bits(e.mem.u32(base + 4));
        e.mem.set_u32(cinfo + 4, radius);
        if swap {
            for offset in [0x10u32, 0x14, 0x18, 0x1c] {
                let word = e.mem.u32(base + offset).swap_bytes();
                e.mem.set_u32(base + offset, word);
            }
        }
        if (material as i32) >= 0x24 {
            material = 0;
            e.mem.set_u32(base, 0);
        }
        e.set(this, BhkNiTriStripsShape::eMaterial, material);
        e.mem.set_u32(cinfo, 0);
        let constant = x87_quiet_bits(e.mem.u32(CINFO_FLOAT));
        e.mem.set_u32(cinfo + 4, constant);
        e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream_ptr]);
        typed_call!(FAMILY,0x00ca_73c0, crate::havok::dispatch_ops::bhknitristripsshape::mesh_block_destructor_frees_owned_arrays_last_first(e, block));
    });
}
const CINFO_FLOAT: u32 = 0x010c_72c0;
const LOGGER: u32 = 0x0126_8360;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const WARNING_DEFAULT_NAME: u32 = 0x010b_dd3c;
const WARNING_END: u32 = 0x010c_7878;
const WARNING_FILE: u32 = 0x010c_784c;
const WARNING_MIDDLE: u32 = 0x010c_7854;
const WARNING_SOURCE: u32 = 0x010c_7808;
fn empty_cinfo_arrays(e: &mut Engine, base: u32, last_first: bool) {
    let order: Vec<u32> = if last_first {
        (0..12).rev().collect()
    } else {
        (0..12).collect()
    };
    for k in order {
        let element_size = if k == 4 { 1 } else { 4 };
        empty_hk_array(e, base + 0x24 + 12 * k, element_size);
    }
}
fn empty_hk_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = havok_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) * element_size],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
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

// Typed from 00ca6990
pub fn bhk_ni_tri_strips_shape_create_clone(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    process: Ptr,
) -> Ptr<BhkNiTriStripsShape> {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = e.call(0x00ca_6670, &args![]).ptr::<BhkNiTriStripsShape>();
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca7a70
pub fn bhk_ni_tri_strips_shape_load_binary(
    e: &mut Engine,
    this: Ptr<BhkNiTriStripsShape>,
    stream: Ptr,
) {
    let stream_addr = stream.addr();
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), 0xb4, &args![created]).u32()
    });
    let version = e.mem.u32(stream_addr + 4);
    if version < 2 {
        load_old_mesh_shape(e, this, stream_addr, cinfo);
    } else {
        e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
        e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]);
        let io = e.mem.u32(stream_addr + 0x24c);
        let (count, read) = e.with_stack(8, |e, cells| {
            e.mem.set_u32(cells.addr() + 4, 4);
            let function = e.mem.u32(io + 8);
            let read = e
                .call(function, &args![io, cells, 4u32, cells.addr() + 4, 1u32])
                .u32();
            (e.mem.u32(cells.addr()), read)
        });
        let total = e.mem.u32(io + 4);
        e.mem.set_u32(io + 4, total.wrapping_add(read));
        let swap = e.mem.u8(stream_addr + 0x1e5) != 1;
        if swap {
            let word = e.mem.u32(cinfo + 4);
            e.mem.set_u32(cinfo + 4, word.swap_bytes());
        }
        let array = cinfo + 8;
        for _ in 0..count {
            let io = e.mem.u32(stream_addr + 0x24c);
            let (first, mut second, read) = e.with_stack(0xc, |e, cells| {
                e.mem.set_u32(cells.addr() + 8, 4);
                let function = e.mem.u32(io + 8);
                let read = e
                    .call(
                        function,
                        &args![io, cells.addr() + 4, 4u32, cells.addr() + 8, 1u32],
                    )
                    .u32();
                (e.mem.u32(cells.addr()), e.mem.u32(cells.addr() + 4), read)
            });
            let total = e.mem.u32(io + 4);
            e.mem.set_u32(io + 4, total.wrapping_add(read));
            if e.mem.u32(stream_addr + 4) < 9 && second & 0x20 != 0 {
                second = (second & 0xffff_ffdf) | 0x8000;
            }
            let size = e.mem.u32(array + 0xc);
            if size >= e.mem.u32(array + 8) {
                let step = e.mem.u32(array + 0x14);
                typed_call!(FAMILY,0x00ca_47f0, crate::havok::service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_size(e, array, step + size));
            }
            let leftover = e.with_stack(8, |e, entry| {
                e.mem.set_u32(entry.addr(), first);
                e.mem.set_u32(entry.addr() + 4, second);
                typed_call!(FAMILY,0x00ca_49a0, crate::havok::service_ops::hknitristripsshape::ni_t_large_array_hk_ni_tri_strips_data_set_at(e, array, size, entry.addr()));
                e.mem.u32(entry.addr())
            });
            release_reference(e, leftover);
        }
    }
}
