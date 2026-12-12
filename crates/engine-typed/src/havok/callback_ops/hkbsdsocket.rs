use engine_core::prelude::*;
const HANDLE: u32 = 0x20;
const LAST_ERROR: u32 = 0x00ee_6d50;
const NO_SOCKET: u32 = 0xffff_ffff;
const RECEIVE: u32 = 0x00ee_6d56;
const WOULD_BLOCK: u32 = 0x2733;
const SEND: u32 = 0x00ee_6d5c;
// Typed from 00da2e10
pub fn hk_bsd_socket_read(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> i32 {
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == NO_SOCKET {
        return 0;
    }
    let count = e.call(RECEIVE, &args![handle, buffer, length, 0u32]).i32();
    // The exe also compares with -1 after the "positive" test; that is always true there.
    if count > 0 && count != -1 {
        return count;
    }
    if e.call(LAST_ERROR, &args![]).u32() != WOULD_BLOCK {
        e.vcall(this.addr(), 0x10, &args![]);
    }
    0
}

// Typed from 00da2e60
pub fn hk_bsd_socket_write(e: &mut Engine, this: Ptr, buffer: u32, length: u32) -> i32 {
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == NO_SOCKET {
        return 0;
    }
    let count = e.call(SEND, &args![handle, buffer, length, 0u32]).i32();
    // The exe also compares with -1 after the "positive" test; that is always true there.
    if count > 0 && count != -1 {
        return count;
    }
    if e.call(LAST_ERROR, &args![]).u32() != WOULD_BLOCK {
        e.vcall(this.addr(), 0x10, &args![]);
    }
    0
}
