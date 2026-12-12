use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const ERROR_HANDLER: u32 = 0x0126_8360;
const OSTREAM_CONSTRUCTOR: u32 = 0x00cb_1600;
const SOURCE_FILE: u32 = 0x010e_ccc8;
const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;
const STREAM_TEXT: u32 = 0x00cc_01c0;
const TEXT_ATTRIBUTE: u32 = 0x010e_cd48;
const TEXT_GROUP: u32 = 0x010e_cd0c;
const TEXT_NOT_FOUND_IN: u32 = 0x010e_ccfc;
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
// Typed from 00e5ca80
pub fn found_attribute_copies_its_vector(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    report: u8,
    out: u32,
) -> u32 {
    let this = this.addr();
    let found = typed_call!(FAMILY,0x00e5_c650, crate::havok::sdk::support_116_the_holder_is_asked_with_the_fixed_group_name::the_holder_is_asked_with_the_fixed_group_name(e, Ptr::new(this), name));
    if found != 0 {
        let value = e.mem.u32(found.wrapping_add(8));
        let vector = load_vec(e, value);
        store_vec(e, out, vector);
        return 0;
    }
    if report != 0 {
        e.with_stack(0x220, |e, frame| {
            let stream = frame.addr().wrapping_add(0x14);
            let buffer = frame.addr().wrapping_add(0x20);
            e.call(OSTREAM_CONSTRUCTOR, &args![stream, buffer, 0x200u32]);
            let next = e.call(STREAM_TEXT, &args![stream, TEXT_ATTRIBUTE]).u32();
            let next = e.call(STREAM_TEXT, &args![next, name]).u32();
            let next = e.call(STREAM_TEXT, &args![next, TEXT_NOT_FOUND_IN]).u32();
            let next = typed_call!(
                FAMILY,
                0x00cc_05a0,
                crate::havok::object_ops::hkostream::hk_ostream_shl_ov6(
                    e,
                    Ptr::new(next),
                    Ptr::new(this)
                )
            )
            .addr();
            e.call(STREAM_TEXT, &args![next, TEXT_GROUP]);
            let handler = e.mem.u32(ERROR_HANDLER);
            e.vcall(
                handler,
                0xc,
                &args![1u32, 0xabba_ab81u32, buffer, SOURCE_FILE, 0xa2u32],
            );
            e.call(STREAM_DESTRUCTOR, &args![stream]);
        });
    }
    1
}
