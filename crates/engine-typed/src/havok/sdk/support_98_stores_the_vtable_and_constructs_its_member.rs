use engine_core::prelude::*;

// Typed from 00db7c40
pub fn stores_the_vtable_and_constructs_its_member(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_ce28);
        e.call(0x00cb_0a70, &args![base + 0x38, 0u32]);
        e.mem.u32(base)
    })
}
