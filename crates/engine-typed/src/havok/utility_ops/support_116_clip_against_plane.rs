use engine_core::prelude::*;
const PLANE_EPSILON: u32 = 0x0109_a3a0;
// Typed from 00e63af0
pub fn clip_against_plane(e: &mut Engine, this: Ptr, point: Ptr, low: Ptr, high: Ptr) -> u32 {
    let plane_point = e.mem.u32(this.addr() + 0x10);
    let terms = [0u32, 4, 8].map(|offset| {
        (e.mem.f32(point.addr() + offset) - e.mem.f32(plane_point + offset))
            * e.mem.f32(this.addr() + offset)
    });
    let dist = terms[2] + (terms[1] + terms[0]);
    let result = if e.mem.f32(low.addr()) < dist {
        if dist < e.mem.f32(high.addr()) {
            e.mem.set_f32(high.addr(), dist);
        }
        1
    } else {
        let epsilon = e.mem.f64(PLANE_EPSILON);
        let widened = dist as f64 + epsilon;
        if (e.mem.f32(low.addr()) as f64) < widened {
            e.mem.set_f32(low.addr(), crate::native::to_float(widened));
        }
        2
    };
    if e.mem.f32(high.addr()) <= e.mem.f32(low.addr()) {
        4
    } else {
        result
    }
}
