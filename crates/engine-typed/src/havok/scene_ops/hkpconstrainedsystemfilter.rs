use engine_core::prelude::*;

// Typed from 00e46cf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_constrained_system_filter_is_collision_enabled_ov3(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> Ptr {
    let filter = e.mem.u32(this.addr() + 0x28);
    if filter != 0 {
        let enabled = e.with_stack(4, |e, result| {
            let answer = e
                .vcall(
                    filter + 0xc,
                    4,
                    &args![result, word_1, word_2, word_3, word_4, word_5],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e46d40
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_constrained_system_filter_is_collision_enabled_ov4(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) -> Ptr {
    let filter = e.mem.u32(this.addr() + 0x28);
    if filter != 0 {
        let enabled = e.with_stack(4, |e, result| {
            let answer = e
                .vcall(
                    filter + 0xc,
                    0,
                    &args![result, word_1, word_2, word_3, word_4, word_5, word_6, word_7],
                )
                .u32();
            e.mem.u8(answer)
        });
        if enabled == 0 {
            e.mem.set_u8(out.addr(), 0);
            return out;
        }
    }
    e.mem.set_u8(out.addr(), 1);
    out
}
