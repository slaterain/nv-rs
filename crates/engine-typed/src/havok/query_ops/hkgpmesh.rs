use engine_core::prelude::*;
const ELEMENT_NEXT: u32 = 0;
const MESH_TRIANGLE_HEAD: u32 = 0x2c;
fn static_zero_pair(e: &mut Engine) -> (u32, u32) {
    if e.mem.u8(0x0126_ebf0) & 1 == 0 {
        let guard = e.mem.u32(0x0126_ebf0);
        e.mem.set_u32(0x0126_ebf0, guard | 1);
        e.mem.set_u32(0x0126_ebe8, 0);
        e.mem.set_u32(0x0126_ebec, 0);
    }
    (e.mem.u32(0x0126_ebe8), e.mem.u32(0x0126_ebec))
}
// Typed from 00e122d0
pub fn finds_the_edge_between_two_vertices(e: &mut Engine, this: Ptr, out: Ptr, a: u32, b: u32) {
    let mut triangle = e.mem.u32(this.addr() + MESH_TRIANGLE_HEAD);
    while triangle != 0 {
        for (start, end, index) in [(2u32, 0u32, 2u32), (0, 1, 0), (1, 2, 1)] {
            if e.mem.u32(triangle + 8 + 4 * start) == a && e.mem.u32(triangle + 8 + 4 * end) == b {
                e.mem.set_u32(out.addr(), triangle);
                e.mem.set_u32(out.addr() + 4, index);
                return;
            }
        }
        triangle = e.mem.u32(triangle + ELEMENT_NEXT);
    }
    let (low, high) = static_zero_pair(e);
    e.mem.set_u32(out.addr(), low);
    e.mem.set_u32(out.addr() + 4, high);
}
