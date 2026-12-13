use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const PROFILE_POST_SIMULATION: u32 = 0x010c_c540;
const PROFILE_END: u32 = 0x010c_41f8;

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
// Typed from 00cf8a40
pub fn hkp_simulation_advance_time(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let advanced = e.call(0x00cf_89c0, &args![this]).f32();
    let advanced = x87_quiet(advanced);
    e.mem.set_f32(base + 0x14, advanced);
    let limit = x87_quiet(e.mem.f32(base + 0x20));
    if matches!(
        limit.partial_cmp(&advanced),
        Some(Ordering::Less | Ordering::Equal)
    ) {
        let world = e.mem.u32(base + 0xc);
        if e.mem.u32(world + 0x168) != 0 {
            profile_record(e, PROFILE_POST_SIMULATION);
            let world = e.mem.u32(base + 0xc);
            typed_call!(
                FAMILY,
                0x00d0_1380,
                crate::havok::callbacks::fire_post_simulation_callback(e, Ptr::new(world))
            );
            profile_record(e, PROFILE_END);
        }
    }
    e.mem.set_u32(base + 0x28, 0);
    0
}

// Typed from 00cfa6e0
pub fn hkp_constraint_query_in_set(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
    step_info: Ptr,
    word: u32,
) {
    let (query, info, step) = (this.addr(), info.addr(), step_info.addr());
    let copy = |e: &mut Engine, from: u32, to: u32| {
        let bits = x87_quiet_bits(e.mem.u32(from));
        e.mem.set_u32(to, bits);
    };
    let product = |e: &mut Engine, a: u32, b: u32, to: u32| {
        let value = rounded(x87_load32(e.mem.u32(a)) * x87_m32(e.mem.u32(b)));
        e.mem.set_u32(to, store_float(value));
    };
    copy(e, info + 0x10c, query);
    product(e, info + 0x11c, info + 0x10c, query + 4);
    copy(e, info + 0x110, query + 8);
    copy(e, info + 0x120, query + 0x14);
    product(e, info + 0x120, info + 0x11c, query + 0x18);
    copy(e, info + 4, query + 0x40);
    let time = x87_quiet_bits(e.mem.u32(info + 8));
    e.mem.set_u32(query + 0x68, word);
    e.mem.set_u32(query + 0x44, time);
    product(e, info + 0x54, info + 0x110, query + 0x20);
    copy(e, info + 8, query + 0x24);
    product(e, info + 0x5c, info + 0x110, query + 0x28);
    let low = e.mem.u32(step + 8);
    e.mem.set_u32(query + 0xc, low);
    let high = e.mem.u32(step + 0xc);
    e.mem.set_u32(query + 0x10, high);
    let lanes = [e.mem.u32(info + 0x128), 0, 0, 0];
    for (lane, bits) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            query + 0x50 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            bits,
        );
    }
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
