use super::layouts::PrismaticCinfo;
use engine_core::prelude::*;
const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;
const CINFO_WRITE_MOTOR: u32 = 0x00c8_a4b0;
fn transfer(e: &mut Engine, stream: u32, input: bool, address: u32, size: u32, raw: bool) {
    let (io_pointer, slot) = if input { (0x24c, 8) } else { (0x250, 0xc) };
    let io = e.mem.u32(stream + io_pointer);
    let function = e.mem.u32(io + slot);
    let transferred = if raw {
        e.call(function, &args![io, address, size, 0u32, 0u32])
            .u32()
    } else {
        e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), size);
            e.call(function, &args![io, address, size, cell, 1u32])
                .u32()
        })
    };
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(transferred));
}
// Typed from 00cc7bc0
pub fn bhk_prismatic_constraint_save_binary(
    e: &mut Engine,
    this: Ptr<PrismaticCinfo>,
    stream: Ptr,
) {
    let stream_addr = stream.addr();
    e.call(CINFO_SAVE_BINARY, &args![this, stream]);
    let data = e.get(this, PrismaticCinfo::data).addr();
    transfer(e, stream_addr, false, data + 0x20, 0x40, false);
    transfer(e, stream_addr, false, data + 0x60, 0x40, false);
    transfer(e, stream_addr, false, data + 0xc8, 4, false);
    transfer(e, stream_addr, false, data + 0xcc, 4, false);
    transfer(e, stream_addr, false, data + 0xb4, 4, false);
    let motor = e.mem.u32(data + 0xac);
    // 00cc7ca0: `00c8a4b0` is stdcall (RET 8) and does not read the ECX (this) the
    // caller sets.
    e.call(CINFO_WRITE_MOTOR, &args![motor, stream]);
    if e.mem.u32(data + 0xac) != 0 {
        transfer(e, stream_addr, false, data + 0xa2, 1, false);
    }
}
