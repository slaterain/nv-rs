use super::stream_transfer;
use engine_core::prelude::*;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
// Typed from 00d86520
pub fn hk_point_to_path_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CINFO_LOAD_BINARY, &args![this, stream]);
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [(0x1c, 4), (0x20, 1), (0x30, 0x40), (0x70, 0x40)] {
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, data + offset, size, true);
    }
}

// Typed from 00d865d0
pub fn hk_point_to_path_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let data = e.mem.u32(this.addr() + 4);
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    for (offset, size) in [(0x1c, 4), (0x20, 1), (0x30, 0x40), (0x70, 0x40)] {
        let io = e.mem.u32(stream + 0x250);
        stream_transfer(e, io, 0xc, data + offset, size, true);
    }
}
