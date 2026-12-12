use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ABORT_FLAG: u32 = 0x0126_9200;
const PROFILE_INTEGRATE: u32 = 0x010c_c568;
const PROFILE_POST_COLLIDE: u32 = 0x010c_c530;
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
// Typed from 00cf8bc0
pub fn hkp_simulation_collide(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    profile_record(e, PROFILE_INTEGRATE);
    if e.mem.u32(base + 0x28) != 0 {
        let result = typed_call!(
            FAMILY,
            0x00cf_8820,
            crate::havok::dispatch_ops::hkpsimulation::hkp_simulation_re_collide_after_step_failure(
                e, this
            )
        );
        profile_record(e, PROFILE_END);
        return result;
    }
    let start = x87_quiet(e.mem.f32(base + 0x18));
    let end = store_float(rounded(
        x87_load32(e.mem.u32(base + 0x18)) + x87_m32(e.mem.u32(base + 0x1c)),
    ));
    let info = make_step_info(start, f32::from_bits(end));
    e.with_stack(0x10, |e, step| {
        store_step_info(e, step.addr(), info);
        e.vcall(base, 0x34, &args![step]);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            e.mem.set_u32(base + 0x28, 2);
            profile_record(e, PROFILE_END);
            return 2;
        }
        let time = store_float(rounded(
            x87_load32(e.mem.u32(base + 0x18)) + x87_m32(e.mem.u32(base + 0x1c)),
        ));
        let world = e.mem.u32(base + 0xc);
        e.mem.set_u32(base + 0x18, time);
        if e.mem.u32(world + 0x180) != 0 {
            profile_record(e, PROFILE_POST_COLLIDE);
            let world = e.mem.u32(base + 0xc);
            typed_call!(
                FAMILY,
                0x00d0_14f0,
                crate::havok::callbacks::fire_post_collide_callback(
                    e,
                    Ptr::new(world),
                    step.addr()
                )
            );
            profile_record(e, PROFILE_END);
        }
        e.mem.set_u8(base + 0x10, 1);
        e.mem.set_u32(base + 0x28, 0);
        profile_record(e, PROFILE_END);
        0
    })
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
