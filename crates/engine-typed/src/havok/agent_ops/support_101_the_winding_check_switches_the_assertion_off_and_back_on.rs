use engine_core::prelude::*;
const ERROR_HANDLER: u32 = 0x0126_8360;
const SWITCHED_ASSERT_ID: u32 = 0xfe98_751e;
// Typed from 00dde930
pub fn the_winding_check_switches_the_assertion_off_and_back_on(
    e: &mut Engine,
    out: Ptr,
    key: u32,
    object: Ptr,
) -> Ptr {
    // The exe's frame: the byte at `+0x17`, the word at `+0x18`, the shape at `+0x1c` and the
    // shape buffer at `+0x20`.
    e.with_stack(0x220, |e, frame| {
        let f = frame.addr();
        let container = e.vcall(object.addr(), 0x10, &args![]).u32();
        let shape = e.vcall(container, 0x14, &args![key, f + 0x20]).u32();
        e.mem.set_u32(f + 0x1c, shape);
        let handler = e.mem.u32(ERROR_HANDLER);
        e.vcall(handler, 0x14, &args![f + 0x17, SWITCHED_ASSERT_ID]);
        let was_set = e.mem.u8(f + 0x17) != 0;
        if was_set {
            let handler = e.mem.u32(ERROR_HANDLER);
            e.vcall(
                handler,
                0x10,
                &args![SWITCHED_ASSERT_ID, handler & 0xffff_ff00],
            );
        }
        e.mem.set_u8(out.addr(), 1);
        e.mem.set_u32(f + 0x18, 0);
        for vertex in 0..3 {
            let shape = e.mem.u32(f + 0x1c);
            let found = e
                .call(
                    0x00dd_e4c0,
                    &args![object, shape, key, vertex, 0, Ptr::<()>::new(f + 0x18)],
                )
                .bool();
            if found {
                e.mem.set_u8(out.addr(), 0);
                break;
            }
        }
        if e.mem.u8(f + 0x17) != 0 {
            let handler = e.mem.u32(ERROR_HANDLER);
            e.vcall(
                handler,
                0x10,
                &args![SWITCHED_ASSERT_ID, (handler & 0xffff_ff00) | 1],
            );
        }
        out
    })
}
