use super::{load_bits, store_bits};
use engine_core::prelude::*;
const PROFILE_BEGIN_CAST_RAY_OV2: u32 = 0x010c_c668;
fn begin_cast(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    input: Ptr,
    collision_filter: u32,
    output: u32,
    request: [u32; 3],
) {
    let base = this.addr();
    e.mem.set_u32(base + 4, input.addr());
    e.mem.set_u32(base + 0xc, output);
    let ray_filter = if collision_filter != 0 {
        collision_filter.wrapping_add(0x14)
    } else {
        0
    };
    e.mem.set_u32(base + 8, ray_filter);
    let collection_filter = if e.mem.u8(input.addr() + 0x20) != 0 && collision_filter != 0 {
        collision_filter.wrapping_add(0x10)
    } else {
        0
    };
    e.mem.set_u32(base + 0x34, collection_filter);
    let start = load_bits(e, input.addr());
    e.with_stack(0x20, |e, record| {
        let words = record.addr();
        store_bits(e, words, start);
        e.mem.set_u32(words + 0x10, request[0]);
        e.mem.set_u32(words + 0x14, input.addr().wrapping_add(0x10));
        e.mem.set_u32(words + 0x18, request[1]);
        e.mem.set_u32(words + 0x1c, request[2]);
        e.vcall(broad_phase.addr(), 0x5c, &args![record, this, 0u32]);
    });
}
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
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}

// Typed from 00cfab30
pub fn hkp_simple_world_ray_caster_cast_ray_ov2(
    e: &mut Engine,
    this: Ptr,
    broad_phase: Ptr,
    input: Ptr,
    collision_filter: u32,
    extra_word: u32,
    output: u32,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_OV2);
    begin_cast(
        e,
        this,
        broad_phase,
        input,
        collision_filter,
        output,
        [1, 0x10, extra_word],
    );
    profile_record(e, PROFILE_END);
}
