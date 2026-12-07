use engine_core::prelude::*;

/// The encoded handler `_invalid_parameter` decodes and calls (`__pInvalidArgHandler`).
const HANDLER_SLOT: u32 = 0x0126_fd9c;
/// Where the handler stands: no address of the exe's.
const HANDLER: u32 = 0x0e7e_0000;
/// `TlsGetValue`, `GetModuleHandleW` and `GetProcAddress`, and the module handle the second answers
/// for `KERNEL32.DLL`.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const GET_MODULE_HANDLE_W: u32 = 0x00fd_f198;
const GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const KERNEL32: u32 = 0x7c80_0000;

/// What the C runtime's `_invalid_parameter_noinfo` reaches, which then runs as it is on both sides
/// of a comparison that names the crt family (a double over a member would run on one side only):
/// `_invalid_parameter` decodes the handler `_set_invalid_parameter_handler` stores and calls it
/// with its five words (zeros). Here the handler is `handler`, stored as it is: `__decode_pointer`
/// passes it unchanged, through the thread block's null `DecodePointer` where the fixture has a
/// block, else finding no `DecodePointer` in `KERNEL32.DLL` (`GetProcAddress` answers 0;
/// `TlsGetValue` answers 0, no block, where nothing else stands in for it).
pub fn install_invalid_parameter(
    e: &mut Engine,
    handler: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
) {
    e.map(0x011c_1000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.mem.set_u32(HANDLER_SLOT, HANDLER);
    if !e.is_registered(TLS_GET_VALUE) {
        e.register(TLS_GET_VALUE, |_, _| Ret::default());
    }
    e.register(GET_MODULE_HANDLE_W, |_, _| Ret {
        eax: KERNEL32,
        ..Ret::default()
    });
    e.register(GET_PROC_ADDRESS, |_, _| Ret::default());
    e.register_double(HANDLER, handler);
}
