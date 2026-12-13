use super::layouts::{HkgpConvexHull, HkgpConvexHullImpl};
use super::{load_bits, load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABS_MASK: u32 = 0x0101_7d10;
const ONES_VECTOR: u32 = 0x010c_7170;
const ZERO_VECTOR: u32 = 0x010c_7160;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn fld(value: f32) -> f64 {
    f64::from(x87_quiet(value))
}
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
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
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

type Vec4 = [f32; 4];
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

// Typed from 00d756a0
pub fn picks_the_row_of_the_largest_reciprocal(
    e: &mut Engine,
    this: Ptr<HkgpConvexHull>,
    out: Ptr,
) {
    guard_mass_properties(e, this, 0x00d7_571e);
    e.with_stack(0x40, |e, matrix| {
        e.with_stack(0x10, |e, vector| {
            typed_call!(
                FAMILY,
                0x00d7_5490,
                crate::havok::dispatch_ops::hkgpconvexhull::copies_the_mass_property_block(
                    e,
                    this.cast(),
                    matrix,
                    vector
                )
            );
            let v = load_vec(e, vector.addr());
            let ones = load_vec(e, ONES_VECTOR);
            let mixed = shufps(v, unpckhps(v, ones), 0xc4);
            let estimate: Vec4 = std::array::from_fn(|lane| rcp_estimate(mixed[lane]));
            let refined = sub(
                add_lanes(estimate, estimate),
                mul(mul(estimate, mixed), estimate),
            );
            let mask = load_bits(e, ABS_MASK);
            let absolute: Vec4 =
                std::array::from_fn(|lane| f32::from_bits(refined[lane].to_bits() & mask[lane]));
            store_vec(e, vector.addr(), absolute);
            let a = [fld(absolute[0]), fld(absolute[1]), fld(absolute[2])];
            let index = if a[1] > a[0] {
                if a[2] > a[1] {
                    2
                } else {
                    1
                }
            } else if a[2] > a[0] {
                2
            } else {
                0
            };
            let row3 = load_vec(e, matrix.addr() + 0x30);
            for word in 0..4 {
                let value = e.mem.u32(matrix.addr() + 0x10 * index + 4 * word);
                e.mem.set_u32(out.addr() + 4 * word, value);
            }
            let products = mul(load_vec(e, out.addr()), row3);
            let zero = e.mem.f32(ZERO_VECTOR);
            let offset = zero - sum3(products);
            e.mem
                .set_u32(out.addr() + 0xc, x87_quiet_bits(offset.to_bits()));
        });
    });
}
