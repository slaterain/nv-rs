use engine_core::prelude::*;
const INTEGRATE_INTERNAL: u32 = 0x00cf_8da0;
const PROFILE_INTEGRATE: u32 = 0x010c_c568;
fn make_step_info(start: f32, end: f32) -> [u32; 4] {
    let start = x87_quiet(start);
    let end = x87_quiet(end);
    let delta = crate::native::to_float(f64::from(end) - f64::from(start));
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0f64 / f64::from(delta))
    };
    [
        start.to_bits(),
        end.to_bits(),
        delta.to_bits(),
        inverse.to_bits(),
    ]
}
fn store_step_info(e: &mut Engine, at: u32, info: [u32; 4]) {
    for (index, word) in info.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00cf9340
pub fn hkp_simulation_integrate(e: &mut Engine, this: Ptr, delta_time: f32) -> u32 {
    let base = this.addr();
    profile_record(e, PROFILE_INTEGRATE);
    let delta_time = x87_quiet(delta_time);
    e.mem.set_f32(base + 0x1c, delta_time);
    let start = x87_quiet(e.mem.f32(base + 0x18));
    let end = crate::native::to_float(
        f64::from(delta_time) + f64::from(x87_quiet(e.mem.f32(base + 0x18))),
    );
    let info = make_step_info(start, end);
    let world = e.mem.u32(base + 0xc);
    store_step_info(e, world + 0x1d0, info);
    let collision_input = e.mem.u32(world + 0x78);
    store_step_info(e, collision_input + 0x50, info);
    let result = e.with_stack(0x10, |e, step| {
        store_step_info(e, step.addr(), info);
        let world = e.mem.u32(base + 0xc);
        let object = e.mem.u32(world + 0x4c);
        e.vcall(object, 0x10, &args![world, step]);
        e.call(INTEGRATE_INTERNAL, &args![this, step]).u32()
    });
    e.mem.set_u32(base + 0x28, result);
    if result == 0 {
        e.mem.set_u8(base + 0x10, 0);
    }
    profile_record(e, PROFILE_END);
    result
}
