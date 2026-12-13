use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const TEXT_SAMPLE_PARTIAL_POSE: u32 = 0x010d_dbd8;
fn report_not_implemented(e: &mut Engine, text: u32, id: u32, line: u32, break_address: &str) {
    e.with_stack(0x20c, |e, builder| {
        let builder = builder.addr();
        let buffer = builder + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(builder),
                buffer,
                0x200u32
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(builder),
                Ptr::new(text)
            )
        );
        let sink = e.mem.u32(REPORT_SINK);
        let answer = e
            .vcall(
                sink,
                0xc,
                &args![3u32, id, buffer, ANIMATION_INL_FILE, line],
            )
            .u32();
        if answer != 0 {
            panic!("INT3 at {break_address}: the report sink asked for a break");
        }
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(builder)
            )
        );
    });
}
const ANIMATION_INL_FILE: u32 = 0x010d_db80;
const REPORT_SINK: u32 = 0x0126_8360;
const TEXT_GET_DATA_CHUNKS: u32 = 0x010d_dc18;
// Typed from 00dfb610
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_animation_sample_partial_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) {
    report_not_implemented(e, TEXT_SAMPLE_PARTIAL_POSE, 0x54e3_2123, 0x19, "00dfb65b");
}

// Typed from 00dfb670
pub fn hka_animation_get_data_chunks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
    report_not_implemented(e, TEXT_GET_DATA_CHUNKS, 0x54e3_2124, 0x25, "00dfb6bb");
}
