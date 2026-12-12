use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NO_NUMBER: u32 = 0x0101_2054;
const SLOT_READ: u32 = 0x10;
const SLOT_REWIND_TO_MARK: u32 = 0x20;
const SLOT_SET_MARK: u32 = 0x1c;
const SLOT_SKIP: u32 = 0x14;
const TEXT_TO_FLOAT: u32 = 0x00ec_df2d;
// Typed from 00dcc3b0
pub fn a_leading_sign_and_point_are_a_number(e: &mut Engine, reader: u32) -> f32 {
    typed_call!(FAMILY,0x00dc_c1b0, crate::havok::dispatch_ops::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::leading_white_space_is_skipped_up_to_the_first_other_byte(e, reader));
    e.with_stack(0x100, |e, buffer| {
        let buffer = buffer.addr();
        e.vcall(reader, SLOT_SET_MARK, &args![0xffu32]);
        let count = e.vcall(reader, SLOT_READ, &args![buffer, 0xffu32]).i32();
        let mut taken = 0i32;
        if count != 0 {
            let first = e.mem.i8(buffer);
            let starts_number = (0x30..=0x39).contains(&first)
                || first == 0x2b
                || first == 0x2d
                || first == 0x2e
                || first == 0x2c;
            if starts_number {
                taken = 1;
                if count > taken {
                    loop {
                        let at = buffer + taken as u32;
                        let byte = e.mem.i8(at);
                        let continues = (0x30..=0x39).contains(&byte)
                            || byte == 0x2b
                            || byte == 0x2d
                            || byte == 0x45
                            || byte == 0x65;
                        if continues {
                            // Unreachable: a byte that passed the test above is never `.` or `,`.
                            if byte == 0x2e || byte == 0x2c {
                                e.mem.set_u8(at, 0x2e);
                            }
                        } else if byte == 0x2e || byte == 0x2c {
                            e.mem.set_u8(at, 0x2e);
                        } else {
                            break;
                        }
                        taken += 1;
                        if taken >= count {
                            break;
                        }
                    }
                }
            }
        }
        e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
        e.vcall(reader, SLOT_SKIP, &args![taken as u32]);
        e.mem.set_u8(buffer.wrapping_add(taken as u32), 0);
        if taken > 0 {
            let value = e.call(TEXT_TO_FLOAT, &args![buffer, 0u32]).f64();
            x87_quiet(f32::from_bits(store_float(value)))
        } else {
            f32::from_bits(x87_quiet_bits(e.mem.u32(NO_NUMBER)))
        }
    })
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
