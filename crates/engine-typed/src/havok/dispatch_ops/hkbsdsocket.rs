use engine_core::prelude::*;
const CLOSE_SOCKET: u32 = 0x00ee_6d44;
const HANDLE: u32 = 0x20;
const NO_SOCKET: u32 = 0xffff_ffff;
const CREATE_SOCKET: u32 = 0x00ee_6d4a;
// Typed from 00da2dc0
pub fn hk_bsd_socket_close(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle != NO_SOCKET {
        e.call(CLOSE_SOCKET, &args![handle]);
        e.mem.set_u32(this.addr() + HANDLE, NO_SOCKET);
    }
}

// Typed from 00da2de0
pub fn open_socket(e: &mut Engine, this: Ptr) -> bool {
    e.vcall(this.addr(), 0x10, &args![]);
    let handle = e.call(CREATE_SOCKET, &args![2u32, 1u32, 0u32]).u32();
    e.mem.set_u32(this.addr() + HANDLE, handle);
    handle == NO_SOCKET
}
