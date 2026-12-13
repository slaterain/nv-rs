use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00e31570
pub fn reads_the_length(e: &mut Engine, flags: u8, cursor: Ptr) -> u32 {
    if flags & 0xf0 == 0 {
        return 0xffff_ffff;
    }
    typed_call!(FAMILY,0x00e3_1510, crate::havok::dispatch_ops::support_113_swaps_two_and_four_byte_values::swaps_two_and_four_byte_values(e, 2, cursor));
    let at = e.mem.u32(cursor.addr());
    let skip = u32::from(e.mem.u8(at));
    let length = u32::from(e.mem.u16(at.wrapping_sub(2)));
    e.mem.set_u32(
        cursor.addr(),
        at.wrapping_add(skip).wrapping_add(length).wrapping_add(3),
    );
    length
}

// Typed from 00e315a0
pub fn steps_over_the_selected_fields(
    e: &mut Engine,
    flags: u8,
    count: i32,
    wide: u32,
    cursor: Ptr,
) {
    if flags == 0 {
        return;
    }
    let at = e.mem.u32(cursor.addr());
    e.mem
        .set_u32(cursor.addr(), at.wrapping_add(3) & 0xffff_fffc);
    let mut counted: i32 = 0;
    let mut bit: u32 = 1;
    for _ in 0..3 {
        if u32::from(flags) & bit.rotate_left(4) != 0 {
            typed_call!(FAMILY,0x00e3_1510, crate::havok::dispatch_ops::support_113_swaps_two_and_four_byte_values::swaps_two_and_four_byte_values(e, 4, cursor));
            typed_call!(FAMILY,0x00e3_1510, crate::havok::dispatch_ops::support_113_swaps_two_and_four_byte_values::swaps_two_and_four_byte_values(e, 4, cursor));
            counted += 1;
        } else if u32::from(flags) & bit != 0 {
            typed_call!(FAMILY,0x00e3_1510, crate::havok::dispatch_ops::support_113_swaps_two_and_four_byte_values::swaps_two_and_four_byte_values(e, 4, cursor));
        }
        bit = bit.rotate_left(1);
    }
    if counted == 0 {
        return;
    }
    let size = u32::from(wide != 0) + 1;
    if count < 0 {
        return;
    }
    let mut passes = count.wrapping_add(1);
    loop {
        // The exe re-tests the counter here; it is positive at this point, so the branch that
        // skips the inner loop is unreachable.
        if counted > 0 {
            for _ in 0..counted {
                typed_call!(FAMILY,0x00e3_1510, crate::havok::dispatch_ops::support_113_swaps_two_and_four_byte_values::swaps_two_and_four_byte_values(e, size, cursor));
            }
        }
        passes = passes.wrapping_sub(1);
        if passes == 0 {
            break;
        }
    }
}
