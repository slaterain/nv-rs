//! Addresses within reflected objects and arrays of class members.
use super::FAMILY;
use engine_core::{ptr::Ptr, typed_call, Engine};
fn element_address(e: &Engine, this: Ptr, index: i32, stride: u32) -> u32 {
    e.mem
        .u32(this.addr())
        .wrapping_add((index as u32).wrapping_mul(stride))
}

// Typed from 00d87130
pub fn bind_member(e: &mut Engine, this: Ptr, address: u32, member: Ptr) {
    let offset = u32::from(e.mem.u16(member.addr() + 0x12));
    e.mem.set_u32(this.addr() + 4, member.addr());
    e.mem.set_u32(this.addr(), offset.wrapping_add(address));
}

// Typed from 00d87150
pub fn bind_named_member(e: &mut Engine, this: Ptr, address: u32, class: Ptr, name: u32) {
    e.mem.set_u32(this.addr(), 0);
    let member = typed_call!(
        FAMILY,
        0x00d4_6fe0,
        super::reflection::hk_class_get_member_by_name(e, class, name)
    );
    e.mem.set_u32(this.addr() + 4, member);
    if member != 0 {
        let offset = u32::from(e.mem.u16(member + 0x12));
        e.mem.set_u32(this.addr(), offset.wrapping_add(address));
    }
}

// Typed from 00d87180
pub fn construct(e: &mut Engine, this: Ptr, address: u32, member: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00d8_7130, bind_member(e, this, address, member));
    this
}

// Typed from 00d871a0
pub fn construct_ov2(e: &mut Engine, this: Ptr, source: Ptr, name: u32) -> Ptr {
    let address = e.mem.u32(source.addr());
    let class = e.mem.u32(source.addr() + 4);
    typed_call!(
        FAMILY,
        0x00d8_7150,
        bind_named_member(e, this, address, Ptr::new(class), name)
    );
    this
}

// Typed from 00d871e0
pub fn is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let ok = e.mem.u32(this.addr()) != 0;
    e.mem.set_u8(out.addr(), u8::from(ok));
    out.addr()
}

// Typed from 00d87200
pub fn get_address(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

// Typed from 00d87210
pub fn as_pointer(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87220
pub fn as_cstring(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87230
pub fn as_string_ptr(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87250
pub fn element_stride_4_ov1(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87260
pub fn element_stride_2_ov1(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 2)
}

// Typed from 00d87270
pub fn element_stride_4_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87280
pub fn element_stride_4_ov3(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d87290
pub fn element_stride_8_ov1(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 8)
}

// Typed from 00d872a0
pub fn element_stride_8_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 8)
}

// Typed from 00d872b0
pub fn element_stride_4_ov4(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 4)
}

// Typed from 00d872c0
pub fn element_stride_2_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 2)
}

// Typed from 00d872d0
pub fn element_stride_2_ov3(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 2)
}

// Typed from 00d872e0
pub fn element_stride_1_ov1(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 1)
}

// Typed from 00d872f0
pub fn element_stride_1_ov2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 1)
}

// Typed from 00d87340
pub fn as_simple_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 8)
}

// Typed from 00d87350
pub fn as_homogeneous_array(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 12)
}

// Typed from 00d87360
pub fn as_variant(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    element_address(e, this, index, 8)
}

// Typed from 00d873b0
pub fn bind_class(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.mem.set_u32(this.addr(), first);
    e.mem.set_u32(this.addr() + 4, second);
    this
}

// Typed from 00d873d0
pub fn copy_class(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let first = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr(), first);
    let second = e.mem.u32(source.addr() + 4);
    e.mem.set_u32(this.addr() + 4, second);
    this
}
