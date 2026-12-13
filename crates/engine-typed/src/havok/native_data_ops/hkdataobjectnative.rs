use super::layouts::{HkDataArrayNative, HkDataObjectNative};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn element_address(e: &Engine, this: Ptr<HkDataArrayNative>, index: u32) -> u32 {
    let stride = e.get(this, HkDataArrayNative::stride);
    let data = e.get(this, HkDataArrayNative::data).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}
fn with_member_accessor<R>(
    e: &mut Engine,
    owner: u32,
    name: u32,
    f: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(8, |e, accessor| {
        typed_call!(
            FAMILY,
            0x00d8_71a0,
            crate::havok::member_access::construct_ov2(e, accessor, Ptr::new(owner + 0xc), name)
        );
        f(e, accessor.addr())
    })
}
// Typed from 00dbbcf0
pub fn hk_data_array_native_as_int(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u32 {
    let address = element_address(e, this, index);
    match e.get(this, HkDataArrayNative::member_type) {
        1..=3 => i32::from(e.mem.i8(address)) as u32,
        4 => u32::from(e.mem.u8(address)),
        5 => i32::from(e.mem.i16(address)) as u32,
        6 => u32::from(e.mem.u16(address)),
        7..=10 | 0x1e => e.mem.u32(address),
        _ => 0,
    }
}

// Typed from 00dbc310
pub fn hk_data_object_native_as_string(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> u32 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        let member = typed_call!(
            FAMILY,
            0x00d8_7370,
            crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
        );
        let member_type = e.mem.u8(member + 0xc);
        if member_type == 0x1d {
            let address = typed_call!(
                FAMILY,
                0x00d8_7220,
                crate::havok::member_access::as_cstring(e, Ptr::new(accessor), 0u32 as i32)
            );
            e.mem.u32(address)
        } else if member_type == 0x21 {
            let address = typed_call!(
                FAMILY,
                0x00d8_7230,
                crate::havok::member_access::as_string_ptr(e, Ptr::new(accessor), 0u32 as i32)
            );
            e.mem.u32(address) & 0xffff_fffe
        } else {
            0
        }
    })
}

// Typed from 00dbc370
pub fn hk_data_object_native_as_int(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> u64 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        let member = typed_call!(
            FAMILY,
            0x00d8_7370,
            crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
        );
        let mut member_type = u32::from(e.mem.u8(member + 0xc));
        loop {
            match member_type {
                1..=3 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72e0,
                        crate::havok::member_access::element_stride_1_ov1(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return i64::from(e.mem.i8(address)) as u64;
                }
                4 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72f0,
                        crate::havok::member_access::element_stride_1_ov2(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return u64::from(e.mem.u8(address));
                }
                5 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72c0,
                        crate::havok::member_access::element_stride_2_ov2(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return i64::from(e.mem.i16(address)) as u64;
                }
                6 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72d0,
                        crate::havok::member_access::element_stride_2_ov3(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return u64::from(e.mem.u16(address));
                }
                7 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_7270,
                        crate::havok::member_access::element_stride_4_ov2(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return i64::from(e.mem.i32(address)) as u64;
                }
                8 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_7280,
                        crate::havok::member_access::element_stride_4_ov3(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return u64::from(e.mem.u32(address));
                }
                9 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_7290,
                        crate::havok::member_access::element_stride_8_ov1(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return e.mem.u64(address);
                }
                10 => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72a0,
                        crate::havok::member_access::element_stride_8_ov2(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return e.mem.u64(address);
                }
                0x1e => {
                    let address = typed_call!(
                        FAMILY,
                        0x00d8_72b0,
                        crate::havok::member_access::element_stride_4_ov4(
                            e,
                            Ptr::new(accessor),
                            0u32 as i32
                        )
                    );
                    return u64::from(e.mem.u32(address));
                }
                0x18 | 0x1f => member_type = u32::from(e.mem.u8(member + 0xd)),
                _ => return 0,
            }
        }
    })
}

// Typed from 00dbc5c0
pub fn hk_data_object_native_as_real(
    e: &mut Engine,
    this: Ptr<HkDataObjectNative>,
    name: u32,
) -> f32 {
    with_member_accessor(e, this.addr(), name, |e, accessor| {
        let member = typed_call!(
            FAMILY,
            0x00d8_7370,
            crate::havok::fields::hk_class_member_accessor_get_class_member(e, Ptr::new(accessor))
        );
        let member_type = e.mem.u8(member + 0xc);
        if member_type == 0xb {
            let address = typed_call!(
                FAMILY,
                0x00d8_7250,
                crate::havok::member_access::element_stride_4_ov1(
                    e,
                    Ptr::new(accessor),
                    0u32 as i32
                )
            );
            f32::from_bits(x87_quiet_bits(e.mem.u32(address)))
        } else if member_type == 0x20 {
            let address = typed_call!(
                FAMILY,
                0x00d8_7260,
                crate::havok::member_access::element_stride_2_ov1(
                    e,
                    Ptr::new(accessor),
                    0u32 as i32
                )
            );
            let half = i32::from(e.mem.i16(address));
            f32::from_bits(x87_quiet_bits((half << 16) as u32))
        } else {
            0.0
        }
    })
}
