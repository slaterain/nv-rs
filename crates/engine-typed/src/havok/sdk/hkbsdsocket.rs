use engine_core::prelude::*;
const HANDLE: u32 = 0x20;
const NO_SOCKET: u32 = 0xffff_ffff;
const ASYNC_SELECT: u32 = 0x00ee_6d7a;
const NETWORK_STARTED: u32 = 0x0126_9acc;
const NETWORK_STARTUP: u32 = 0x00ee_6d86;
const REPORT_SINK: u32 = 0x0126_8360;
const SOURCE_FILE: u32 = 0x010d_4fdc;
const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;
const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;
const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;
const TEXT_STARTUP_FAILED: u32 = 0x010d_5004;
// Typed from 00da2db0
pub fn hk_bsd_socket_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let open = e.mem.u32(this.addr() + HANDLE) != NO_SOCKET;
    e.mem.set_u8(out, u8::from(open));
    out
}

// Typed from 00da2f90
pub fn hk_bsd_socket_async_select(
    e: &mut Engine,
    this: Ptr,
    window: u32,
    message: u32,
    events: u32,
) -> bool {
    let flags = ((events & 0xc) << 2) | (events & 3);
    let handle = e.mem.u32(this.addr() + HANDLE);
    e.call(ASYNC_SELECT, &args![handle, window, message, flags])
        .u32()
        != 0
}

// Typed from 00da2ff0
pub fn hk_bsd_network_init(e: &mut Engine) {
    if e.mem.u8(NETWORK_STARTED) != 0 {
        return;
    }
    // The exe's frame: the text builder at +0, the `WSADATA` (0x190 bytes) at +0xc and the
    // 512-byte message buffer at +0x19c.
    e.with_stack(0x39c, |e, frame| {
        let builder = frame.addr();
        let data = builder + 0xc;
        let message = builder + 0x19c;
        let result = e.call(NETWORK_STARTUP, &args![0x202u32, data]).i32();
        if result == -1 {
            e.call(TEXT_BUILDER_CONSTRUCT, &args![builder, message, 0x200u32]);
            e.call(TEXT_BUILDER_APPEND, &args![builder, TEXT_STARTUP_FAILED]);
            let sink = e.mem.u32(REPORT_SINK);
            let answer = e
                .vcall(
                    sink,
                    0xc,
                    &args![3u32, 0x3218_25f8u32, message, SOURCE_FILE, 0x48u32],
                )
                .u32();
            if answer != 0 {
                panic!("INT3 at 00da305e: the report sink asked for a break");
            }
            e.call(TEXT_BUILDER_DESTRUCT, &args![builder]);
        }
    });
    e.mem.set_u8(NETWORK_STARTED, 1);
}
