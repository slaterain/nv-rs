use engine_core::prelude::*;

// Typed from 00dfb9f0
pub fn stores_the_vtable_and_constructs_the_member_at_8(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010c_4dec);
    e.call(0x00cb_0a70, &args![object.byte_add(8), flag]);
}

// Typed from 00dfba10
pub fn stores_the_vtable_and_constructs_its_member(e: &mut Engine) -> u32 {
    e.with_stack(0x50, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010c_4dec);
        e.call(0x00cb_0a70, &args![base + 0x8, 0u32]);
        e.mem.u32(base)
    })
}
