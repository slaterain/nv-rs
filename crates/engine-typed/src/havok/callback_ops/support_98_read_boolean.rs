use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FALSE_TEXT: u32 = 0x0102_fd24;
const SLOT_READ: u32 = 0x10;
const SLOT_REWIND_TO_MARK: u32 = 0x20;
const SLOT_SET_MARK: u32 = 0x1c;
const SLOT_SKIP: u32 = 0x14;
const TRUE_TEXT: u32 = 0x0102_fd2c;
fn is_white_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t' || byte == b'\r' || byte == b'\n'
}
// Typed from 00dcc4a0
pub fn read_boolean(e: &mut Engine, this: u32, out: u32) -> u32 {
    let reader = e.mem.u32(this + 8);
    typed_call!(FAMILY,0x00dc_c1b0, crate::havok::dispatch_ops::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::leading_white_space_is_skipped_up_to_the_first_other_byte(e, reader));
    e.with_stack(8, |e, buffer| {
        let buffer = buffer.addr();
        let reader = e.mem.u32(this + 8);
        e.vcall(reader, SLOT_SET_MARK, &args![6u32]);
        let reader = e.mem.u32(this + 8);
        let count = e.vcall(reader, SLOT_READ, &args![buffer, 6u32]).i32();
        if count >= 4 {
            let same = typed_call!(
                FAMILY,
                0x00cb_0fd0,
                crate::havok::object_ops::hkstring::the_runtime_wrappers_forward_their_words(
                    e,
                    Ptr::new(buffer),
                    Ptr::new(TRUE_TEXT),
                    4u32
                )
            );
            if same == 0 && (count == 4 || is_white_space(e.mem.u8(buffer + 4))) {
                e.mem.set_u8(out, 1);
                let reader = e.mem.u32(this + 8);
                e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
                let reader = e.mem.u32(this + 8);
                e.vcall(reader, SLOT_SKIP, &args![4u32]);
                return this;
            }
        }
        if count >= 5 {
            let same = typed_call!(
                FAMILY,
                0x00cb_0fd0,
                crate::havok::object_ops::hkstring::the_runtime_wrappers_forward_their_words(
                    e,
                    Ptr::new(buffer),
                    Ptr::new(FALSE_TEXT),
                    4u32
                )
            );
            if same == 0 && (count == 5 || is_white_space(e.mem.u8(buffer + 5))) {
                e.mem.set_u8(out, 0);
                let reader = e.mem.u32(this + 8);
                e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
                let reader = e.mem.u32(this + 8);
                e.vcall(reader, SLOT_SKIP, &args![5u32]);
                return this;
            }
        }
        let reader = e.mem.u32(this + 8);
        e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
        this
    })
}

// Typed from 00dcc600
pub fn read_until(e: &mut Engine, this: u32, buffer: u32, capacity: i32, delimiter: u32) -> i32 {
    let reader = e.mem.u32(this + 8);
    typed_call!(FAMILY,0x00dc_c1b0, crate::havok::dispatch_ops::support_98_the_constructors_and_the_destructor_keep_the_reader_referenced::leading_white_space_is_skipped_up_to_the_first_other_byte(e, reader));
    let mut stored = 0i32;
    if capacity > 0 {
        loop {
            let reader = e.mem.u32(this + 8);
            let character = typed_call!(
                FAMILY,
                0x00cb_1550,
                crate::havok::sdk::hkstreamreader::answers_minus_one_when_nothing_was_read(
                    e,
                    Ptr::new(reader)
                )
            );
            if character == -1 || character == i32::from(delimiter.to_le_bytes()[0] as i8) {
                e.mem.set_u8(buffer.wrapping_add(stored as u32), 0);
                return stored;
            }
            e.mem.set_u8(
                buffer.wrapping_add(stored as u32),
                character.to_le_bytes()[0],
            );
            stored += 1;
            if stored >= capacity {
                break;
            }
        }
    }
    -1
}
