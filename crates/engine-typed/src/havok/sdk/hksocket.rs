use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn transfer_all(e: &mut Engine, this: u32, buffer: u32, count: i32, slot: u32) -> i32 {
    let mut total: i32 = 0;
    if count > 0 {
        loop {
            let socket = e.mem.u32(this + 8);
            let moved = e
                .vcall(
                    socket,
                    slot,
                    &args![buffer.wrapping_add(total as u32), count.wrapping_sub(total)],
                )
                .i32();
            total = total.wrapping_add(moved);
            if moved == 0 {
                return total;
            }
            if total >= count {
                break;
            }
        }
    }
    count
}
const NETWORK_INIT: u32 = 0x011b_3de8;
const NETWORK_STARTED: u32 = 0x0126_8a44;
const READER_ADAPTER_VTABLE: u32 = 0x010c_e5fc;
const SOCKET_VTABLE: u32 = 0x010c_e658;
const WRITER_ADAPTER_VTABLE: u32 = 0x010c_e630;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00d2b740
pub fn hk_socket_reader_adapter_read(e: &mut Engine, this: u32, buffer: u32, count: i32) -> i32 {
    transfer_all(e, this, buffer, count, 0x14)
}

// Typed from 00d2b7b0
pub fn hk_socket_writer_adapter_write(e: &mut Engine, this: u32, buffer: u32, count: i32) -> i32 {
    transfer_all(e, this, buffer, count, 0x18)
}

// Typed from 00d2b850
pub fn hk_socket_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base, SOCKET_VTABLE);
    e.mem.set_u32(base + 8, READER_ADAPTER_VTABLE);
    e.mem.set_u16(base + 0xe, 1);
    e.mem.set_u16(base + 0x1a, 1);
    e.mem.set_u32(base + 0x14, WRITER_ADAPTER_VTABLE);
    e.mem.set_u32(base + 0x10, base);
    e.mem.set_u32(base + 0x1c, base);
    if e.mem.u8(NETWORK_STARTED) == 0 {
        let init = e.mem.u32(NETWORK_INIT);
        if init != 0 {
            e.call(init, &args![]);
            e.mem.set_u8(NETWORK_STARTED, 1);
        }
    }
    this
}

// Typed from 00d2b8c0
pub fn hk_socket_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 0x14, BASE_OBJECT_VTABLE);
    e.mem.set_u32(base + 8, BASE_OBJECT_VTABLE);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(base + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
