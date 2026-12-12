use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BUILD_DISPLAY_GEOMETRIES: u32 = 0x00de_0f90;
const HANDLER_WORD_A: u32 = 0x0126_8ff0;
const HANDLER_WORD_B: u32 = 0x0126_8ff4;
const SHOWN_TYPES: u32 = 0x0126_8fec;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn report_geometry_error(e: &mut Engine, stream: u32, buffer: u32) {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(GEOMETRY_ERROR_TEXT)
        )
    );
    let reporter: u32 = e.global(ERROR_REPORTER);
    e.vcall(
        reporter,
        0xc,
        &args![
            0u32,
            0xffff_ffffu32,
            buffer,
            GEOMETRY_ERROR_FILE,
            GEOMETRY_ERROR_LINE
        ],
    );
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const GEOMETRY_ERROR_FILE: u32 = 0x010d_1be8;
const GEOMETRY_ERROR_LINE: u32 = 0x91;
const GEOMETRY_ERROR_TEXT: u32 = 0x010d_196c;
// Typed from 00d66530
pub fn hkp_phantom_display_viewer_phantom_added_callback(e: &mut Engine, this: Ptr, phantom: Ptr) {
    let listener = this.addr();
    let phantom = phantom.addr();
    e.with_stack(0x250, |e, frame| {
        let frame = frame.addr();
        let geometries = frame + 0x10;
        let stream = frame + 0x20;
        let environment = frame + 0x2c;
        let builder = frame + 0x34;
        let buffer = frame + 0x48;
        let collidable = phantom + 0x10;
        let shape = e.mem.u32(collidable);
        let kind = e.vcall(phantom, 0x14, &args![]).u32();
        e.mem.set_u32(geometries, 0);
        e.mem.set_u32(geometries + 4, 0);
        e.mem.set_u32(geometries + 8, 0x8000_0000);
        let mut shown = kind == 1 || kind == 2;
        if !shown {
            let table: u32 = e.global(SHOWN_TYPES);
            let count = e.mem.i32(table + 0xc);
            let data = e.mem.u32(table + 8);
            shown = (0..count.max(0) as u32).any(|index| e.mem.u32(data + index * 4) == kind);
        }
        if shown && shape != 0 {
            typed_call!(
                FAMILY,
                0x00dd_fb70,
                crate::havok::scalar::hkp_shape_display_builder_environment_constructor(
                    e,
                    Ptr::new(environment)
                )
            );
            typed_call!(
                FAMILY,
                0x00dd_fb80,
                crate::havok::scalar::hkp_shape_display_builder_constructor(
                    e,
                    Ptr::new(builder),
                    Ptr::new(environment)
                )
            );
            e.call(BUILD_DISPLAY_GEOMETRIES, &args![builder, shape, geometries]);
            let mut index = e.mem.i32(geometries + 4).wrapping_sub(1);
            while index >= 0 {
                let data = e.mem.u32(geometries);
                let geometry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if e.mem.u32(geometry + 0x50) == 6 && e.mem.u32(geometry + 8) == 0 {
                    report_geometry_error(e, stream, buffer);
                    let size = e.mem.i32(geometries + 4).wrapping_sub(1);
                    e.mem.set_i32(geometries + 4, size);
                    if size != index {
                        let data = e.mem.u32(geometries);
                        let last = e.mem.u32(data.wrapping_add((size as u32).wrapping_mul(4)));
                        e.mem
                            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), last);
                    }
                }
                index -= 1;
            }
            let heap = allocator(e);
            let list = listener + 8;
            if e.mem.u32(list + 4) == e.mem.u32(list + 8) & 0x3fff_ffff {
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        Ptr::new(heap),
                        Ptr::new(list),
                        4u32 as i32
                    )
                );
            }
            let size = e.mem.u32(list + 4);
            let data = e.mem.u32(list);
            e.mem
                .set_u32(data.wrapping_add(size.wrapping_mul(4)), phantom);
            e.mem.set_u32(list + 4, size.wrapping_add(1));
            let handler = e.mem.u32(listener.wrapping_sub(0x10));
            let word_a: u32 = e.global(HANDLER_WORD_A);
            let owner = e.mem.u32(collidable + 8);
            e.vcall(
                handler,
                4,
                &args![geometries, owner, collidable, word_a, shape],
            );
            let handler = e.mem.u32(listener.wrapping_sub(0x10));
            let word_a: u32 = e.global(HANDLER_WORD_A);
            let word_b: u32 = e.global(HANDLER_WORD_B);
            e.vcall(handler, 0xc, &args![word_b, collidable, word_a]);
            let count = e.mem.i32(geometries + 4);
            let mut index = 0;
            while index < count {
                let data = e.mem.u32(geometries);
                let geometry = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                if geometry != 0 {
                    e.vcall(geometry, 0, &args![1u32]);
                }
                index += 1;
            }
        }
        let heap = allocator(e);
        e.mem.set_u32(geometries + 4, 0);
        let capacity = e.mem.u32(geometries + 8);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(geometries);
            e.vcall(
                heap,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
    });
}
