use engine_core::prelude::*;
const MEDIATOR_VTABLE: u32 = 0x010d_7bb8;
// Typed from 00dd5260
pub fn hkp_mopp_shape_mediator_split_primitive(
    e: &mut Engine,
    _unused_0: Ptr,
    primitive: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    copy: Ptr,
) {
    for word in 0..5 {
        let value = e.mem.u32(primitive.addr() + 4 * word);
        e.mem.set_u32(copy.addr() + 4 * word, value);
    }
}

// Typed from 00dd52a0
pub fn the_constructor_takes_the_count_from_the_container(
    e: &mut Engine,
    this: Ptr,
    container: u32,
) -> Ptr {
    let mediator = this.addr();
    e.mem.set_u16(mediator + 6, 1);
    e.mem.set_u32(mediator, MEDIATOR_VTABLE);
    e.mem.set_u32(mediator + 8, container);
    let count = e.vcall(container, 4, &args![]).u32();
    e.mem.set_u32(mediator + 0xc, count);
    this
}
