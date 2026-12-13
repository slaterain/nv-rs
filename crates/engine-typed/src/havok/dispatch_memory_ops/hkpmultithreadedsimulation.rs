use engine_core::prelude::*;
fn handle_order(e: &Engine, handle: u32) -> i32 {
    e.mem.i32(handle_object(e, handle) + 0xd4)
}
fn handle_object(e: &Engine, handle: u32) -> u32 {
    let owner = handle_owner(e, handle);
    owner.wrapping_add(signed_byte(e, owner + 0x10))
}
fn handle_owner(e: &Engine, handle: u32) -> u32 {
    handle.wrapping_add(signed_byte(e, handle + 5))
}
fn signed_byte(e: &Engine, addr: u32) -> u32 {
    i32::from(e.mem.i8(addr)) as u32
}
// Typed from 00d02160
pub fn compare_handle_pairs(e: &mut Engine, left: u32, right: u32) -> bool {
    let (left_first, right_first) = (e.mem.u32(left), e.mem.u32(right));
    let (a, b) = (handle_order(e, left_first), handle_order(e, right_first));
    if a < b {
        return true;
    }
    if a != b {
        return false;
    }
    let (left_second, right_second) = (e.mem.u32(left + 4), e.mem.u32(right + 4));
    handle_order(e, left_second) < handle_order(e, right_second)
}
