use engine_core::prelude::*;

// Typed from 00d2d3e0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn passes_the_record_to(
    e: &mut Engine,
    _unused_1: u32,
    first: u32,
    second: u32,
    holder: Ptr,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    let value = e.vcall(object, 0x10, &args![]).u32();
    e.with_stack(0x20, |e, record| {
        let r = record.addr();
        e.mem.set_u32(r, second);
        e.mem.set_u32(r + 0x10, fourth);
        e.mem.set_u32(r + 0x14, fifth);
        e.mem.set_u32(r + 0xc, value);
        e.mem.set_u32(r + 0x18, sixth);
        e.mem.set_u32(r + 4, holder.addr());
        e.call(0x00da_48e0, &args![first, record]).u32()
    })
}
