use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const VTABLE: u32 = 0x010d_5030;
const HANDLE: u32 = 0x20;
const NO_SOCKET: u32 = 0xffff_ffff;
const BIND: u32 = 0x00ee_6d98;
const GET_HOST_NAME: u32 = 0x00ee_6d8c;
const HOST_TO_NET_SHORT: u32 = 0x00ee_6d74;
const LISTEN: u32 = 0x00ee_6d92;
const REPORT_SINK: u32 = 0x0126_8360;
const SET_SOCKET_OPTION: u32 = 0x00ee_6d9e;
const SOURCE_FILE: u32 = 0x010d_4fdc;
const STRING_BUF_ASSIGN: u32 = 0x00d6_1c10;
const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;
const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;
const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;
const TEXT_LISTENING: u32 = 0x010d_505c;
const TEXT_PORT: u32 = 0x010d_5070;
// Typed from 00da3080
pub fn destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    typed_call!(
        FAMILY,
        0x00da_2dc0,
        crate::havok::dispatch_ops::hkbsdsocket::hk_bsd_socket_close(e, this)
    );
    e.mem.set_u32(t + 0x14, BASE_VTABLE);
    e.mem.set_u32(t + 8, BASE_VTABLE);
    e.mem.set_u32(t, BASE_VTABLE);
}

// Typed from 00da30a0
pub fn construct(e: &mut Engine, this: Ptr, handle: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d2_b850,
        crate::havok::sdk::hksocket::hk_socket_constructor(e, this)
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + HANDLE, handle);
    if handle == NO_SOCKET {
        typed_call!(
            FAMILY,
            0x00da_2de0,
            crate::havok::dispatch_ops::hkbsdsocket::open_socket(e, this)
        );
    }
    this
}

// Typed from 00da30d0
pub fn hk_bsd_socket_listen(e: &mut Engine, this: Ptr, port: u32) -> u32 {
    if typed_call!(
        FAMILY,
        0x00da_2de0,
        crate::havok::dispatch_ops::hkbsdsocket::open_socket(e, this)
    ) {
        return 1;
    }
    // The exe's frame (offsets from its stack pointer after the saves): the option value at
    // +8, the address at +0xc, the text builder at +0x1c, the `hkStringBuf` at +0x28, the host
    // name (256 bytes) at +0xb4 and the 512-byte message buffer at +0x1b4.
    e.with_stack(0x3b4, |e, frame| {
        let frame = frame.addr();
        let option = frame + 8;
        let address = frame + 0xc;
        let builder = frame + 0x1c;
        let string_buf = frame + 0x28;
        let host_name = frame + 0xb4;
        let message = frame + 0x1b4;
        e.mem.set_u16(address, 2);
        e.mem.set_u32(address + 4, 0);
        let network_port = e.call(HOST_TO_NET_SHORT, &args![port]).u16();
        e.mem.set_u16(address + 2, network_port);
        e.mem.set_u32(option, 1);
        let handle = e.mem.u32(this.addr() + HANDLE);
        e.call(
            SET_SOCKET_OPTION,
            &args![handle, 0xffffu32, 4u32, option, 4u32],
        );
        let handle = e.mem.u32(this.addr() + HANDLE);
        if e.call(BIND, &args![handle, address, 0x10u32]).i32() != -1 {
            let handle = e.mem.u32(this.addr() + HANDLE);
            if e.call(LISTEN, &args![handle, 2u32]).i32() != -1 {
                e.call(STRING_BUF_CONSTRUCT, &args![string_buf]);
                e.call(GET_HOST_NAME, &args![host_name, 0x100u32]);
                e.call(STRING_BUF_ASSIGN, &args![string_buf, host_name]);
                typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), message, 0x200u32));
                let text = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(builder), Ptr::new(TEXT_LISTENING))).addr();
                let text = typed_call!(FAMILY,0x00cc_05f0, crate::havok::object_ops::hkostream::shl_of_a_sized_string_writes_size_minus_one_or_null(e, Ptr::new(text), Ptr::new(string_buf))).addr();
                let text = typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(text), Ptr::new(TEXT_PORT))).addr();
                e.call(TEXT_BUILDER_APPEND_INT, &args![text, port]);
                let sink = e.mem.u32(REPORT_SINK);
                e.vcall(
                    sink,
                    0xc,
                    &args![0u32, 0xffff_ffffu32, message, SOURCE_FILE, 0x16cu32],
                );
                typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
                e.call(STRING_BUF_DESTRUCT, &args![string_buf]);
                return 0;
            }
        }
        e.vcall(this.addr(), 0x10, &args![]);
        1
    })
}
