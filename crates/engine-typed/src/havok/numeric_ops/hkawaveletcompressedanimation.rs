use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_CACHE: u32 = 0x010e_b370;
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
// Typed from 00e307b0
pub fn retrieve_from_cache(
    e: &mut Engine,
    holder: u32,
    animation: u32,
    frame: u32,
    count: u32,
) -> u32 {
    e.with_stack(12, |e, slots| {
        let slot_a = slots.addr();
        let slot_b = slot_a + 4;
        let slot_c = slot_a + 8;
        e.mem.set_u32(slot_a, animation);
        e.mem.set_u32(slot_b, frame);
        e.mem.set_u32(slot_c, count);
        // e307d9, e307dd: a written record's time stamp goes through the animation argument's slot.
        if let Some(stamp) = profile_record_with_stamp(e, LABEL_CACHE) {
            e.mem.set_u32(slot_a, stamp);
        }
        let key = e.vcall(animation, 0x40, &args![e.mem.u32(slot_b)]).u32();
        let bytes = e
            .mem
            .u32(animation + 0x2c)
            .wrapping_mul(e.mem.u32(slot_c))
            .wrapping_mul(4);
        let cache = e.mem.u32(holder);
        e.vcall(cache, 0x2c, &args![]);
        let cache = e.mem.u32(holder);
        let answer = e.vcall(cache, 0x28, &args![slot_a, key, bytes]).u32();
        let cache = e.mem.u32(holder);
        if e.mem.u8(answer) != 0 {
            e.vcall(cache, 0x30, &args![]);
            profile_record(e, PROFILE_END);
            return 0;
        }
        let cached = e.vcall(cache, 0xc, &args![key, bytes]).u32();
        let cache = e.mem.u32(holder);

        let result = if cached == 0 {
            let fresh = e.vcall(cache, 0x10, &args![key, bytes]).u32();
            let cache = e.mem.u32(holder);
            if fresh == 0 {
                e.vcall(cache, 0x30, &args![]);
                profile_record(e, PROFILE_END);
                return 0;
            }
            e.vcall(cache, 0x18, &args![slot_a, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x20, &args![slot_a, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            let frame = e.mem.u32(slot_b);
            let count = e.mem.u32(slot_c);
            typed_call!(
                FAMILY,
                0x00e3_06d0,
                crate::havok::service_ops::hkawaveletcompressedanimation::decompress_block_to_cache(
                    e, animation, frame, fresh, count
                )
            );
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x2c, &args![]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x24, &args![slot_c, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            fresh
        } else {
            e.vcall(cache, 0x18, &args![slot_c, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            cached
        };
        profile_record(e, PROFILE_END);
        result
    })
}

fn profile_record_with_stamp(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}
