use engine_core::prelude::*;
const CX_LIST_LABEL: u32 = 0x010d_1094;
const END_LABEL: u32 = 0x010c_41f8;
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
// Typed from 00d5e500
pub fn hkp_convex_list_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    collector: Ptr,
) -> Ptr {
    profile_record(e, CX_LIST_LABEL);
    let collector_a = collector.addr();
    let level = e.mem.u32(collector_a + 0x40).wrapping_add(1);
    e.mem.set_u32(collector_a + 0x40, level);
    let iterator = this.addr() + 0x14;
    let mut best_key = u32::MAX;
    e.with_stack(0x214, |e, frame| {
        let byte = frame.addr() + 0x1f;
        let buffer = frame.addr() + 0x20;
        let mut key = e.vcall(iterator, 8, &args![]).u32();
        while key != u32::MAX {
            let child = e.vcall(iterator, 0x14, &args![key, buffer]).u32();
            e.vcall(child, 0x20, &args![byte, input, collector]);
            if e.mem.u8(byte) != 0 {
                best_key = key;
            }
            key = e.vcall(iterator, 0xc, &args![key]).u32();
        }
    });
    let level = e.mem.u32(collector_a + 0x40).wrapping_sub(1);
    e.mem.set_u32(collector_a + 0x40, level);
    if best_key != u32::MAX {
        e.mem
            .set_u32(collector_a + 0x20 + level.wrapping_mul(4), best_key);
    }
    e.mem.set_u8(result.addr(), (best_key != u32::MAX) as u8);
    profile_record(e, END_LABEL);
    result
}
