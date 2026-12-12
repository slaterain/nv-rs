use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONNECT: u32 = 0x00ee_6d62;
const GET_HOST_BY_NAME: u32 = 0x00ee_6d68;
const HANDLE: u32 = 0x20;
const HOST_TO_NET_SHORT: u32 = 0x00ee_6d74;
const INET_ADDR: u32 = 0x00ee_6d6e;
const LAST_ERROR: u32 = 0x00ee_6d50;
const MEM_COPY: u32 = 0x00cb_1260;
const MEM_SET: u32 = 0x00cb_1280;
const NO_SOCKET: u32 = 0xffff_ffff;
const WOULD_BLOCK: u32 = 0x2733;
const ACCEPT: u32 = 0x00ee_6db0;
const FORMAT_CONNECTION: u32 = 0x010d_5078;
const INET_NTOA: u32 = 0x00ee_6da4;
const IS_SET: u32 = 0x00ee_6db6;
const NET_TO_HOST_SHORT: u32 = 0x00ee_6daa;
const REPORT_SINK: u32 = 0x0126_8360;
const SELECT: u32 = 0x00ee_6dbc;
const SET_SOCKET_OPTION: u32 = 0x00ee_6d9e;
const SOURCE_FILE: u32 = 0x010d_4fdc;
const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;
const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;
const STRING_BUF_FORMAT: u32 = 0x00d6_1d00;
// Typed from 00da2ec0
pub fn hk_bsd_socket_connect(e: &mut Engine, this: Ptr, host: u32, port: u32) -> u32 {
    e.with_stack(0x10, |e, address| {
        let address = address.addr();
        e.call(MEM_SET, &args![address, 0u32, 0x10u32]);
        e.mem.set_u16(address, 2);
        let network_port = e.call(HOST_TO_NET_SHORT, &args![port]).u16();
        e.mem.set_u16(address + 2, network_port);
        let first = e.mem.u8(host) as i8 as i32 as u32;
        let numeric = e.with_stack(4, |e, flag| {
            e.call(0x00da_2eb0, &args![first, flag.addr()]).u32();
            e.mem.u8(flag.addr()) != 0
        });
        if numeric {
            let value = e.call(INET_ADDR, &args![host]).u32();
            e.mem.set_u32(address + 4, value);
        } else {
            let entry = e.call(GET_HOST_BY_NAME, &args![host]).u32();
            if entry == 0 {
                return 1;
            }
            let length = e.mem.u16(entry + 0xa) as i16 as i32 as u32;
            let list = e.mem.u32(entry + 0xc);
            let first_address = e.mem.u32(list);
            e.call(MEM_COPY, &args![address + 4, first_address, length]);
        }
        if e.mem.u32(this.addr() + HANDLE) == NO_SOCKET
            && typed_call!(
                FAMILY,
                0x00da_2de0,
                crate::havok::dispatch_ops::hkbsdsocket::open_socket(e, this)
            )
        {
            return 1;
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        let result = e.call(CONNECT, &args![handle, address, 0x10u32]).i32();
        if result != -1 {
            return 0;
        }
        if e.call(LAST_ERROR, &args![]).u32() == WOULD_BLOCK {
            return 0;
        }
        e.vcall(this.addr(), 0x10, &args![]);
        1
    })
}

// Typed from 00da3230
pub fn hk_bsd_socket_poll_for_new_client(e: &mut Engine, this: Ptr) -> Ptr {
    let handle = e.mem.u32(this.addr() + HANDLE);
    if handle == NO_SOCKET {
        return Ptr::new(0);
    }
    // The exe's frame (offsets from its stack pointer after the save): the option value at
    // +4, the address length at +8, the timeout at +0xc, the text builder at +0x14, the
    // client address at +0x20, the `hkStringBuf` at +0x30, the read set at +0xbc, the
    // exception set at +0x1c0 and the 512-byte message buffer at +0x2c4.
    e.with_stack(0x4c0, |e, frame| {
        let frame = frame.addr();
        let option = frame + 4;
        let address_length = frame + 8;
        let timeout = frame + 0xc;
        let builder = frame + 0x14;
        let client = frame + 0x20;
        let string_buf = frame + 0x30;
        let read_set = frame + 0xbc;
        let except_set = frame + 0x1c0;
        let message = frame + 0x2c4;
        e.mem.set_u32(read_set + 4, handle);
        e.mem.set_u32(except_set + 4, handle);
        e.mem.set_u32(read_set, 1);
        e.mem.set_u32(except_set, 1);
        e.mem.set_u32(timeout, 0);
        e.mem.set_u32(timeout + 4, 0);
        let ready = e
            .call(
                SELECT,
                &args![handle.wrapping_add(1), read_set, 0u32, except_set, timeout],
            )
            .i32();
        if ready <= 0 {
            return Ptr::new(0);
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        if e.call(IS_SET, &args![handle, read_set]).u32() == 0 {
            return Ptr::new(0);
        }
        let handle = e.mem.u32(this.addr() + HANDLE);
        e.mem.set_u32(address_length, 0x10);
        let accepted = e.call(ACCEPT, &args![handle, client, address_length]).u32();
        e.call(STRING_BUF_CONSTRUCT, &args![string_buf]);
        let port_word = e.mem.u32(client + 2);
        let port = e.call(NET_TO_HOST_SHORT, &args![port_word]).u16();
        let internet_address = e.mem.u32(client + 4);
        let text = e.call(INET_NTOA, &args![internet_address]).u32();
        e.call(
            STRING_BUF_FORMAT,
            &args![string_buf, FORMAT_CONNECTION, text, u32::from(port)],
        );
        typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(builder), message, 0x200u32));
        typed_call!(FAMILY,0x00cc_05f0, crate::havok::object_ops::hkostream::shl_of_a_sized_string_writes_size_minus_one_or_null(e, Ptr::new(builder), Ptr::new(string_buf)));
        let sink = e.mem.u32(REPORT_SINK);
        e.vcall(
            sink,
            0xc,
            &args![0u32, 0xffff_ffffu32, message, SOURCE_FILE, 0x193u32],
        );
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(builder)));
        if accepted == NO_SOCKET {
            e.call(STRING_BUF_DESTRUCT, &args![string_buf]);
            return Ptr::new(0);
        }
        e.mem.set_u32(option, 1);
        e.call(
            SET_SOCKET_OPTION,
            &args![accepted, 6u32, 1u32, option, 4u32],
        );
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let object = e.vcall(allocator, 4, &args![0x24u32]).u32();
        e.mem.set_u16(object + 4, 0x24);
        let client_socket = typed_call!(FAMILY,0x00da_30a0, crate::havok::service_ops::hkbsdsocket::construct(e, Ptr::new(object), accepted)).cast::<()>();
        e.call(STRING_BUF_DESTRUCT, &args![string_buf]);
        client_socket
    })
}
