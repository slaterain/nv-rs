use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d5c110
pub fn hk_geometry_utility_create_geometry_from_plane_equations(
    e: &mut Engine,
    planes: u32,
    geometry: u32,
) {
    e.with_stack(0xc, |e, array| {
        let at = array.addr();
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00dd_6270, crate::havok::sdk::hkplaneequationutil::get_convex_vertices_from_plane_equations(e, Ptr::new(planes), array));
        let count = e.mem.i32(at + 4);
        if count > 0 {
            let data = e.mem.u32(at);
            e.with_stack(0xc, |e, strided| {
                let record = strided.addr();
                e.mem.set_u32(record + 4, count as u32);
                e.mem.set_u32(record, data);
                e.mem.set_u32(record + 8, 0x10);
                typed_call!(FAMILY,0x00d5_a5e0, crate::havok::dispatch_ops::hkgeometryutility::hk_geometry_utility_create_convex_geometry(e, record, geometry));
            });
        } else {
            e.mem.set_u32(geometry + 0x10, 0);
            e.mem.set_u32(geometry + 4, 0);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(at + 8);
        e.mem.set_u32(at + 4, 0);
        if (capacity as i32) >= 0 {
            let bytes = (capacity & 0x3fff_ffff) << 4;
            let data = e.mem.u32(at);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}
