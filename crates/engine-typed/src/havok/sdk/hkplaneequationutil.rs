use engine_core::prelude::*;
const BUILD_CONFIG_CONSTRUCT: u32 = 0x00d7_4d40;
const BUILD_FROM_PLANES: u32 = 0x00d7_74a0;
const CONVEX_HULL_CONSTRUCT: u32 = 0x00d7_6ca0;
const CONVEX_HULL_DESTRUCT: u32 = 0x00d7_6940;
const FETCH_POSITIONS: u32 = 0x00d7_6120;
// Typed from 00dd6270
pub fn get_convex_vertices_from_plane_equations(e: &mut Engine, planes: Ptr, out: Ptr) -> u32 {
    let count = e.mem.i32(planes.addr() + 4);
    if count < 4 {
        return 1;
    }
    // The exe's frame: the build configuration (0x10 bytes) below the hull (0x14 bytes).
    e.with_stack(0x24, |e, frame| {
        let config = frame.addr();
        let hull = frame.addr() + 0x10;
        e.call(CONVEX_HULL_CONSTRUCT, &args![hull]);
        let data = e.mem.u32(planes.addr());
        let count = e.mem.u32(planes.addr() + 4);
        let config = e.call(BUILD_CONFIG_CONSTRUCT, &args![config]).u32();
        let built = e
            .call(BUILD_FROM_PLANES, &args![hull, data, count, config])
            .i32();
        if built == -1 {
            e.call(CONVEX_HULL_DESTRUCT, &args![hull]);
            return 1;
        }
        e.call(FETCH_POSITIONS, &args![hull, 1u32, out]);
        e.call(CONVEX_HULL_DESTRUCT, &args![hull]);
        0
    })
}
