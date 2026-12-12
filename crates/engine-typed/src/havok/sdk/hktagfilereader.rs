use engine_core::prelude::*;
const FORMAT_BINARY: u32 = 2;
const FORMAT_OTHER: u32 = 1;
const FORMAT_UNKNOWN: u32 = 0;
const IS_BINARY_MAGIC: u32 = 0x00d4_83a0;
// Typed from 00dcca60
pub fn hk_tagfile_reader_detect_format(e: &mut Engine, out: u32, stream: u32) -> u32 {
    e.vcall(stream, 0x1c, &args![0x10u32]);
    // The exe's frame (`SUB ESP,0x10`, one push) taken with the arguments: the 16 bytes read at
    // +0x4 (00dcca7a); the magic test's byte goes to the `stream` argument's own slot, +0x1c
    // past the return address at +0x14 (00dccaaa).
    let read_words = e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x18, out);
        e.mem.set_u32(frame + 0x1c, stream);
        let buffer = frame + 4;
        let read = e.vcall(stream, 0x10, &args![buffer, 0x10u32]).u32();
        if read != 0x10 {
            return None;
        }
        e.vcall(stream, 0x20, &args![]);
        let first = e.mem.u32(buffer);
        let second = e.mem.u32(buffer + 4);
        let flag = frame + 0x1c;
        let at = e.call(IS_BINARY_MAGIC, &args![flag, first, second]).u32();
        Some(e.mem.u8(at) != 0)
    });
    let Some(binary) = read_words else {
        e.mem.set_u32(out, FORMAT_UNKNOWN);
        return out;
    };
    e.mem
        .set_u32(out, if binary { FORMAT_BINARY } else { FORMAT_OTHER });
    out
}
