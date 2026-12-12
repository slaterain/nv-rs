use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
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
// Typed from 00d365d0
pub fn keeps_the_constructed_object_when_the_holder_word_is_set(
    e: &mut Engine,
    info: Ptr,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
) -> u32 {
    profile_record(e, 0x010c_ed28);
    let result = e.with_stack(0x154, |e, frame| {
        let s = frame.addr();
        let at = info.addr();
        e.call(0x00d3_3260, &args![s + 0x64, info]);
        let word_70 = e.mem.u32(at + 0x70);
        let word_60 = e.mem.u32(at + 0x60);
        let word_74 = e.mem.u32(at + 0x74);
        e.mem.set_u32(s + 0xd4, word_70);
        let word_7c = e.mem.u32(at + 0x7c);
        e.mem.set_u32(s + 0xc4, word_60);
        let word_78 = e.mem.u32(at + 0x78);
        e.mem.set_u32(s + 0xe0, word_7c);
        e.mem.set_u32(s + 0xd8, word_74);
        let holder = e.mem.u32(at);
        e.mem.set_u32(s + 0xdc, word_78);
        let first_word = e.mem.u32(holder);
        e.mem.set_u32(s + 8, first_word);
        let object = e
            .call(0x00cf_5640, &args![s + 0xe4, s + 8, 1u32, 0u32])
            .u32();
        e.mem.set_u32(s + 0x14, 0);
        e.mem.set_u32(s + 0x1c, 0);
        e.mem.set_u32(s + 0x20, 0);
        e.mem.set_u32(s + 0x18, 0xffff_ffff);
        e.mem.set_u8(s + 0x24, 0);
        e.mem.set_u32(s + 0x28, 0);
        e.mem.set_u8(s + 0x2c, 0);
        e.mem.set_u32(s + 0x30, 0);
        e.mem.set_u8(s + 0x2e, 0xff);
        e.mem.set_u8(s + 0x2d, 0x7f);
        typed_call!(
            FAMILY,
            0x00d0_1a60,
            crate::havok::scalar::hkp_collidable_bounding_volume_data_constructor(
                e,
                Ptr::new(s + 0x34)
            )
        );
        let minus_one = x87_quiet_bits(e.mem.u32(0x0101_2054));
        e.mem.set_u32(s + 0x60, minus_one);
        e.mem.set_u16(s + 0x26, 0);
        let holder = e.mem.u32(at);
        // `SUB DL, AL` of the low bytes of the addresses of frame `+0x14` and frame `+0x28`.
        let distance = ((s + 0x14).to_le_bytes()[0]).wrapping_sub((s + 0x28).to_le_bytes()[0]);
        e.mem.set_u8(s + 0x2d, distance);
        e.mem.set_u8(s + 0x25, 0);
        if e.mem.u32(holder + 0xc) == 0 {
            for word in 0..11 {
                let value = e.mem.u32(holder + 0x20 + word * 4);
                e.mem.set_u32(s + 0x34 + word * 4, value);
            }
        }
        let word_8 = e.mem.u32(holder + 8);
        let word_c = e.mem.u32(holder + 0xc);
        e.mem.set_u32(s + 0x1c, word_8);
        e.mem.set_u32(s + 0x6c, holder);
        e.mem.set_u32(s + 0x20, word_c);
        e.mem.set_u32(s + 0x64, s + 0x14);
        e.mem.set_u32(s + 0x14, object);
        e.mem.set_u32(s + 0x18, 0xffff_ffff);
        let result = e
            .call(0x00d3_5770, &args![s + 0x64, second, third, fourth, fifth])
            .u32();
        e.mem.set_u32(s + 0x10, result);
        let array = object + 0x18;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        // The exe's `JGE` after the `AND`: never taken the other way, so this block is dead.
        if (capacity as i32) < 0 {
            let doubled = (capacity as i32).wrapping_add(capacity as i32);
            let wanted = if doubled <= 0 { 0 } else { doubled };
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    wanted,
                    0x10u32 as i32
                )
            );
        }
        e.mem.set_u32(array + 4, 0);
        e.vcall(object, 0, &args![0u32]);
        result
    });
    profile_record(e, 0x010c_41f8);
    result
}
