use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ERROR_FILE: u32 = 0x010c_85ac;
const ERROR_REPORTER: u32 = 0x0126_8360;
// Typed from 00cb1750
pub fn report_map_error(e: &mut Engine, text: u32) {
    e.with_stack(0x20c, |e, frame| {
        let s = frame.addr();
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(s),
                s + 0xc,
                0x200
            )
        )
        .cast::<()>();
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(s),
                Ptr::new(text)
            )
        );
        let reporter: u32 = e.global(ERROR_REPORTER);
        let wanted_break = e
            .vcall(
                reporter,
                0xc,
                &args![3u32, 0x2636_fe25u32, s + 0xc, ERROR_FILE, 0x28u32],
            )
            .u32();
        if wanted_break != 0 {
            panic!("00cb1750: the exe's INT3 trap (the error reporter asked for a break)");
        }
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(s)
            )
        );
    });
}
