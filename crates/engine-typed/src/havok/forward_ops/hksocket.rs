use engine_core::prelude::*;

// Typed from 00d2b790
pub fn hk_socket_reader_adapter_is_ok(e: &mut Engine, this: u32, out: u32) -> u32 {
    let socket = e.mem.u32(this + 8);
    e.vcall(socket, 0xc, &args![out]);
    out
}

// Typed from 00d2b800
pub fn hk_socket_writer_adapter_is_ok(e: &mut Engine, this: u32, out: u32) -> u32 {
    let socket = e.mem.u32(this + 8);
    e.vcall(socket, 0xc, &args![out]);
    out
}
