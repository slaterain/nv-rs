use super::layouts::{HkgpConvexHull, HkgpConvexHullImpl};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn guard_mass_properties(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    break_address: u32,
) -> Ptr<HkgpConvexHullImpl> {
    let implementation = e.get(this, HkgpConvexHull::implementation);
    if !e.get(implementation, HkgpConvexHullImpl::mass_properties_valid) {
        report_with_number(
            e,
            MESSAGE_NO_MASS_PROPERTIES,
            implementation.addr() + 0x1b0,
            0x79f9_d887,
            0x14e,
            break_address,
        );
    }
    e.get(this, HkgpConvexHull::implementation)
}
const MESSAGE_NO_MASS_PROPERTIES: u32 = 0x010d_358c;
fn report_with_number(
    e: &mut Engine,
    message: u32,
    number_address: u32,
    id: u32,
    line: u32,
    break_address: u32,
) {
    e.with_stack(0x20, |e, builder| {
        e.with_stack(0x200, |e, buffer| {
            let (builder, buffer) = (builder.addr(), buffer.addr());
            typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), buffer, 0x200u32));
            let number = e.mem.u32(number_address);
            let text = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(message))).addr();
            let text = e.call(REPORT_BUILDER_NUMBER, &args![text, number]).u32();
            typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(text), Ptr::new(REPORT_CLOSE)));
            let sink = e.global::<u32>(REPORT_SINK);
            let answer = e
                .vcall(sink, 0xc, &args![3u32, id, buffer, REPORT_FILE, line])
                .u32();
            if answer != 0 {
                panic!("INT3 at {break_address:08x} (assertion break)");
            }
            typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        });
    });
}
const REPORT_BUILDER_NUMBER: u32 = 0x00cc_02d0;
const REPORT_CLOSE: u32 = 0x0103_d078;
const REPORT_FILE: u32 = 0x010d_3540;
const REPORT_SINK: u32 = 0x0126_8360;
// Typed from 00d75560
pub fn and_answer_block_addresses(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> u32 {
    guard_mass_properties(e, this, 0x00d7_55d8);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    implementation.wrapping_add(0x170)
}

// Typed from 00d75600
pub fn and_answer_block_addresses_ov2(e: &mut Engine, this: Ptr<HkgpConvexHull>) -> u32 {
    guard_mass_properties(e, this, 0x00d7_5678);
    let implementation = e.get(this, HkgpConvexHull::implementation).addr();
    implementation.wrapping_add(0x150)
}
