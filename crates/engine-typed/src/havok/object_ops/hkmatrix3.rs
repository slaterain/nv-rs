use engine_core::prelude::*;
const VECTOR4_IS_OK3: u32 = 0x00c7_f4e0;
// Typed from 00cd4af0
pub fn hk_matrix3_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    e.with_stack(4, |e, locals| {
        for column in 0..3u32 {
            let answer = e
                .call(
                    VECTOR4_IS_OK3,
                    &args![this.addr() + 0x10 * column, locals.addr() + 1 + column],
                )
                .u32();
            if e.mem.u8(answer) == 0 {
                e.mem.set_u8(out.addr(), 0);
                return out;
            }
        }
        e.mem.set_u8(out.addr(), 1);
        out
    })
}
