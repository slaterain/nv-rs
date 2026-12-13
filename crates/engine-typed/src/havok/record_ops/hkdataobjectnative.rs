use super::layouts::{HkDataArrayNative, HkDataObjectNative, HkDataWorldNative};
use engine_core::prelude::*;
fn element_address(e: &Engine, this: Ptr<HkDataArrayNative>, index: u32) -> u32 {
    let stride = e.get(this, HkDataArrayNative::stride);
    let data = e.get(this, HkDataArrayNative::data).addr();
    stride.wrapping_mul(index).wrapping_add(data)
}
// Typed from 00dbb610
pub fn hk_data_world_native_get_type(
    e: &mut Engine,
    _this: Ptr<HkDataWorldNative>,
    out: Ptr,
) -> Ptr {
    e.mem.set_u32(out.addr(), 0);
    out
}

// Typed from 00dbbc00
pub fn two_shared_getters_read_the_fields(e: &mut Engine, this: Ptr<HkDataArrayNative>) -> u32 {
    e.get(this, HkDataArrayNative::element_type)
}

// Typed from 00dbbc50
pub fn hk_data_array_native_as_vec(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u32 {
    element_address(e, this, index)
}

// Typed from 00dbbc60
pub fn hk_data_array_native_as_string(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u32 {
    let member_type = e.get(this, HkDataArrayNative::member_type);
    if member_type == 0x1d {
        let address = element_address(e, this, index);
        e.mem.u32(address)
    } else if member_type == 0x21 {
        let address = element_address(e, this, index);
        e.mem.u32(address) & 0xffff_fffe
    } else {
        0
    }
}

// Typed from 00dbbca0
pub fn hk_data_array_native_as_real(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> f32 {
    let member_type = e.get(this, HkDataArrayNative::member_type);
    if member_type == 0xb {
        let address = element_address(e, this, index);
        f32::from_bits(x87_quiet_bits(e.mem.u32(address)))
    } else if member_type == 0x20 {
        let address = element_address(e, this, index);
        let half = i32::from(e.mem.i16(address));
        f32::from_bits(x87_quiet_bits((half << 16) as u32))
    } else {
        0.0
    }
}

// Typed from 00dbbd70
pub fn hk_data_array_native_as_int64(
    e: &mut Engine,
    this: Ptr<HkDataArrayNative>,
    index: u32,
) -> u64 {
    let address = element_address(e, this, index);
    e.mem.u64(address)
}

// Typed from 00dc9520
pub fn hk_data_object_native_get_next_member(
    _e: &mut Engine,
    _this: Ptr<HkDataObjectNative>,
    index: i32,
) -> i32 {
    index.wrapping_add(1)
}
