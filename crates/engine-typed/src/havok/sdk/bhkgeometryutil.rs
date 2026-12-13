use engine_core::prelude::*;
const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a630;
const GEOMETRY_DESTRUCTOR: u32 = 0x00cc_e530;
// Typed from 00d5a510
pub fn bhk_geometry_util_compute_planes_from_vertices(
    e: &mut Engine,
    vertices: Ptr,
    word: u32,
    planes: Ptr,
) {
    e.with_stack(0x30, |e, frame| {
        let input = frame.addr();
        let geometry = frame.addr() + 0xc;
        let first = e.mem.u32(vertices.addr());
        let second = e.mem.u32(vertices.addr() + 4);
        e.mem.set_u32(input, first);
        e.mem.set_u32(input + 4, second);
        e.mem.set_u32(input + 8, 0x10);
        for array in [geometry, geometry + 0xc] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
        }
        e.call(CREATE_CONVEX_GEOMETRY, &args![input, geometry, word]);
        for offset in [0u32, 4, 8] {
            let made = e.mem.u32(geometry + offset);
            let old = e.mem.u32(planes.addr() + offset);
            e.mem.set_u32(geometry + offset, old);
            e.mem.set_u32(planes.addr() + offset, made);
        }
        e.call(GEOMETRY_DESTRUCTOR, &args![geometry]);
    });
}
