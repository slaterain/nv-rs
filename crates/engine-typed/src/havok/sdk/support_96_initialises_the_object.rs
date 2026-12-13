use engine_core::prelude::*;
const OBJECT_VTABLE: u32 = 0x010c_c040;
const STRING_POINTER_CONSTRUCT: u32 = 0x00cb_0a70;
// Typed from 00d6ae10
pub fn initialises_the_object(e: &mut Engine, object: Ptr, text: u32) {
    if object.is_null() {
        return;
    }
    let at = object.addr();
    e.mem.set_u32(at, OBJECT_VTABLE);
    e.mem.set_u16(at.wrapping_add(0x26), 0x8000);
    e.mem.set_u32(at.wrapping_add(0x20), 0);
    e.mem.set_u16(at.wrapping_add(0x24), 0);
    e.call(
        STRING_POINTER_CONSTRUCT,
        &args![at.wrapping_add(0x28), text],
    );
    e.mem.set_u32(at.wrapping_add(0x34), 0xffff_fff0);
}

// Typed from 00d6ae50
pub fn stores_the_vtable_and_constructs_its_member(e: &mut Engine) -> u32 {
    e.with_stack(0x40, |e, frame| {
        let base = frame.addr();
        e.mem.set_u16(base + 0x24, 0);
        e.mem.set_u32(base, 0x010c_c040);
        e.mem.set_u32(base + 0x20, 0);
        e.mem.set_u16(base + 0x26, 0x8000);
        e.call(0x00cb_0a70, &args![base + 0x28, 0u32]);
        e.mem.u32(base)
    })
}
