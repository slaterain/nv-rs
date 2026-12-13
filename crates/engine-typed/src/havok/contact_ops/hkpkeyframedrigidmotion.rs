use super::load_vec;
use engine_core::prelude::*;

// Typed from 00d1e090
pub fn hkp_keyframed_rigid_motion_get_projected_point_velocity(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    velocity: Ptr,
    distance: Ptr,
) {
    let me = this.addr();
    let centre = load_vec(e, me + 0x60);
    // `SUBPS`, `MULPS`, `ADDSS` with the SSE NaN rules, the destination operand first:
    // `normal.yzxw * arm.zxyw - normal.zxyw * arm.yzxw`.
    use engine_core::sse::{add as add_lanes, mulps, subps};
    let sum = |v: [f32; 4]| add_lanes(v[2], add_lanes(v[1], v[0]));
    let yzxw = |v: [f32; 4]| [v[1], v[2], v[0], v[3]];
    let zxyw = |v: [f32; 4]| [v[2], v[0], v[1], v[3]];
    let arm = subps(load_vec(e, point.addr()), centre);
    let direction = load_vec(e, normal.addr());
    let linear = mulps(load_vec(e, me + 0xd0), direction);
    let moment = subps(
        mulps(yzxw(direction), zxyw(arm)),
        mulps(zxyw(direction), yzxw(arm)),
    );
    let angular = mulps(moment, load_vec(e, me + 0xe0));
    let along = add_lanes(sum(angular), sum(linear));
    e.mem.set_f32(velocity.addr(), x87_quiet(along));
    e.mem.set_f32(distance.addr(), 0.0);
}
