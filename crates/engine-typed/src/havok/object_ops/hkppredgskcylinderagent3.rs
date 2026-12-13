use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn replace_selected_cylinders(e: &mut Engine, flags: u32, saved: u32, slots: u32, records: u32) {
    for index in 0..2u32 {
        if e.mem.u32(flags + 4 * index) == 0 {
            e.mem.set_u32(saved + 4 * index, 0);
        } else {
            let cell = e.mem.u32(slots + 4 * index);
            let body = replace_with_capsule(e, cell, records + 0x10 * index);
            e.mem.set_u32(saved + 4 * index, body);
        }
    }
}
fn replace_with_capsule(e: &mut Engine, cell: u32, record: u32) -> u32 {
    let shape = e.mem.u32(e.mem.u32(cell));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let radius = x87_quiet(e.mem.f32(shape + 0x10));
    let cylinder_radius = typed_call!(
        FAMILY,
        0x00d5_71a0,
        crate::havok::sdk::hkpcylindershape::hkp_cylinder_shape_get_cylinder_radius(
            e,
            Ptr::new(shape)
        )
    );
    let margin: f64 = e.global(CAPSULE_MARGIN);
    let capsule_radius =
        crate::native::to_float(f64::from(cylinder_radius) + f64::from(radius) + margin);
    let capsule = e
        .call(
            CAPSULE_CONSTRUCT,
            &args![block, shape + 0x20, shape + 0x30, capsule_radius],
        )
        .u32();
    if record != 0 {
        let body = e.mem.u32(cell);
        let word2 = e.mem.u32(body + 8);
        e.mem.set_u32(record + 0xc, body);
        e.mem.set_u32(record + 8, word2);
    }
    e.mem.set_u32(record, capsule);
    e.mem.set_u32(record + 4, 0xffff_ffff);
    let saved = e.mem.u32(cell);
    e.mem.set_u32(cell, record);
    saved
}
const CAPSULE_CONSTRUCT: u32 = 0x00d2_2590;
const CAPSULE_MARGIN: u32 = 0x010c_f218;
// Typed from 00d40a10
pub fn replace_cylinders_with_capsules_in_cd_bodies(
    e: &mut Engine,
    flags: Ptr,
    saved: Ptr,
    slots: Ptr,
    records: Ptr,
) {
    replace_selected_cylinders(e, flags.addr(), saved.addr(), slots.addr(), records.addr());
}
