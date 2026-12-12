use super::layouts::HkpVehicleDefaultEngine;
use engine_core::prelude::*;
const HALF: f64 = 0.5;
// Typed from 00e440a0
pub fn calc_engine_info(
    e: &mut Engine,
    this: Ptr<HkpVehicleDefaultEngine>,
    _unused_1: u32,
    _unused_2: u32,
    throttle: Ptr,
    rpm: Ptr,
    output: Ptr,
) {
    // The x87 stack code with the x87 choice of NaN: `ld` is an `FLD` of a field (quiet), `mem`
    // a field as the memory operand of `FADD`/`FSUB`/`FMUL`/`FDIV` (a signalling NaN stays
    // one there) and `rounded` a store to a scratch float and the load back.
    let (fadd, fsub, fmul, fdiv) = (x87_add, x87_sub, x87_mul, x87_div);
    let me = this.addr();
    let ld = |e: &Engine, offset: u32| x87_load32(e.mem.u32(me + offset));
    let mem = |e: &Engine, offset: u32| x87_m32(e.mem.u32(me + offset));
    let rounded = |value: f64| x87_load32(store_float(value));
    let (min_rpm, opt_rpm, max_rpm, max_torque) = (0x08, 0x0c, 0x10, 0x14);
    let (torque_min, torque_max, resistance_min, resistance_opt, resistance_max, slip) =
        (0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c);
    let out = output.addr();
    let r = x87_quiet(e.mem.f32(rpm.addr()));
    e.mem.set_f32(out + 4, r);
    let t = x87_load32(e.mem.u32(throttle.addr()));
    let min = e.get(this, HkpVehicleDefaultEngine::m_min_rpm);
    let max = e.get(this, HkpVehicleDefaultEngine::m_max_rpm);
    if min > r {
        let g = rounded(fmul(ld(e, slip), t));
        let h = rounded(fmul(ld(e, min_rpm), HALF));
        if h > f64::from(r) {
            let sum = fadd(g, mem(e, min_rpm));
            e.mem.set_u32(out + 4, store_float(sum));
        } else {
            let lift = fmul(fsub(f64::from(r), h), g);
            let corrected = fdiv(lift, fsub(mem(e, min_rpm), h));
            let sum = fadd(corrected, ld(e, min_rpm));
            e.mem.set_u32(out + 4, store_float(sum));
        }
    }
    let rpm_out = x87_load32(e.mem.u32(out + 4));
    let d = rounded(fsub(rpm_out, mem(e, opt_rpm)));
    if !(d).partial_cmp(&(0.0)).is_some_and(|order| order.is_lt()) {
        let rpm_out = x87_quiet(e.mem.f32(out + 4));
        if !(max)
            .partial_cmp(&(rpm_out))
            .is_some_and(|order| order.is_gt())
        {
            e.mem.set_f32(out + 4, x87_quiet(max));
            let drag = rounded(fmul(ld(e, resistance_max), mem(e, max_torque)));
            let torque = fsub(fmul(t, 0.0), drag);
            e.mem.set_u32(out, store_float(torque));
            return;
        }
        let k = rounded(fdiv(1.0, fsub(ld(e, max_rpm), mem(e, opt_rpm))));
        let u = rounded(fmul(fsub(ld(e, resistance_max), mem(e, resistance_opt)), k));
        let v = fmul(fadd(fmul(u, d), mem(e, resistance_opt)), mem(e, max_torque));
        let v = rounded(v);
        let w = rounded(fmul(k, fmul(fsub(ld(e, torque_max), 1.0), k)));
        let z = fmul(fadd(fmul(fmul(d, d), w), 1.0), mem(e, max_torque));
        let z = rounded(z);
        e.mem.set_u32(out, store_float(fsub(fmul(t, z), v)));
        return;
    }
    let k = rounded(fdiv(1.0, fsub(ld(e, min_rpm), mem(e, opt_rpm))));
    let u = rounded(fmul(fsub(ld(e, resistance_min), mem(e, resistance_opt)), k));
    let p4 = fmul(fadd(fmul(u, d), mem(e, resistance_opt)), mem(e, max_torque));
    let p4 = rounded(p4);
    let w = rounded(fmul(k, fmul(fsub(ld(e, torque_min), 1.0), k)));
    let p1 = fmul(fadd(fmul(fmul(d, d), w), 1.0), mem(e, max_torque));
    let p1 = rounded(p1);
    let r2 = x87_quiet(e.mem.f32(rpm.addr()));
    let torque = if min > r2 {
        let y = rounded(fmul(fdiv(f64::from(r2), mem(e, min_rpm)), p4));
        fsub(fmul(t, p1), y)
    } else {
        fsub(fmul(t, p1), p4)
    };
    e.mem.set_u32(out, store_float(torque));
}
fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
