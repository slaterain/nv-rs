use engine_core::prelude::*;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const ISTREAM_VTABLE: u32 = 0x010d_7540;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SLOT_READ: u32 = 0x10;
const SLOT_REWIND_TO_MARK: u32 = 0x20;
const SLOT_SET_MARK: u32 = 0x1c;
const SLOT_SKIP: u32 = 0x14;
fn is_white_space(byte: u8) -> bool {
    byte == b' ' || byte == b'\t' || byte == b'\r' || byte == b'\n'
}
// Typed from 00dcc160
pub fn the_constructors_and_the_destructor_keep_the_reader_referenced(e: &mut Engine, this: u32) {
    let reader = e.mem.u32(this + 8);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    if reader != 0 {
        e.call(REMOVE_REFERENCE, &args![reader]);
    }
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}

// Typed from 00dcc1b0
pub fn leading_white_space_is_skipped_up_to_the_first_other_byte(e: &mut Engine, reader: u32) {
    e.with_stack(0x40, |e, buffer| {
        let buffer = buffer.addr();
        e.vcall(reader, SLOT_SET_MARK, &args![0x40u32]);
        let mut count = e.vcall(reader, SLOT_READ, &args![buffer, 0x40u32]).i32();
        if count == 0 {
            return;
        }
        loop {
            if count > 0 {
                let mut index = 0;
                while index < count {
                    if !is_white_space(e.mem.u8(buffer + index as u32)) {
                        e.vcall(reader, SLOT_REWIND_TO_MARK, &args![]);
                        e.vcall(reader, SLOT_SKIP, &args![index as u32]);
                        return;
                    }
                    index += 1;
                }
            }
            e.vcall(reader, SLOT_SET_MARK, &args![0x40u32]);
            count = e.vcall(reader, SLOT_READ, &args![buffer, 0x40u32]).i32();
            if count == 0 {
                return;
            }
        }
    });
}
