use engine_core::prelude::*;
const READ_SLOT: u32 = 0x10;
const SKIP_CHUNK: i32 = 0x200;
// Typed from 00cb14f0
pub fn hk_stream_reader_skip(e: &mut Engine, this: Ptr, count: i32) -> i32 {
    let mut remaining = count;
    if remaining != 0 {
        e.with_stack(SKIP_CHUNK as u32, |e, buffer| loop {
            let chunk = if remaining > SKIP_CHUNK {
                SKIP_CHUNK
            } else {
                remaining
            };
            let read = e.vcall(this.addr(), READ_SLOT, &args![buffer, chunk]).i32();
            if read == 0 {
                break;
            }
            remaining = remaining.wrapping_sub(read);
            if remaining == 0 {
                break;
            }
        });
    }
    count.wrapping_sub(remaining)
}

// Typed from 00cb1550
pub fn answers_minus_one_when_nothing_was_read(e: &mut Engine, this: Ptr) -> i32 {
    e.with_stack(4, |e, slot| {
        let byte_address = slot.addr() + 3;
        let read = e
            .vcall(this.addr(), READ_SLOT, &args![byte_address, 1u32])
            .u32();
        if read != 0 {
            i32::from(e.mem.i8(byte_address))
        } else {
            -1
        }
    })
}
