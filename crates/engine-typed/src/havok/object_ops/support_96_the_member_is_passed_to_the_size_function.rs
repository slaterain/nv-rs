use engine_core::prelude::*;
const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;
// Typed from 00d86bc0
pub fn the_member_is_passed_to_the_size_function(
    e: &mut Engine,
    member: u32,
    target: u32,
    value: u32,
) {
    match e.call(MEMBER_GET_SIZE_IN_BYTES, &args![member]).u32() {
        1 => e.mem.set_u8(target, value.to_le_bytes()[0]),
        2 => e.mem.set_u16(
            target,
            u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
        ),
        4 => e.mem.set_u32(target, value),
        _ => {}
    }
}
