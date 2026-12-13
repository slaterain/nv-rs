use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn count_clear_channels(e: &mut Engine, words: u32, count: u32, stats: u32) {
    for i in 0..count {
        let low = e.mem.u8(words.wrapping_add(i.wrapping_mul(2)));
        for (mask, wanted, at, added) in [
            (0x03u8, 0x02u8, 0x10u32, 3u32),
            (0x0c, 0x08, 0x14, 4),
            (0x30, 0x20, 0x18, 3),
        ] {
            if low & mask == wanted {
                let total = e.mem.u32(stats + at).wrapping_add(added);
                e.mem.set_u32(stats + at, total);
            }
        }
    }
}
fn redundancy(numerator: u32, denominator: u32) -> f32 {
    crate::native::to_float(f64::from(numerator) / f64::from(denominator))
}
// Typed from 00e4e570
pub fn calc_dynamic_stats_qs_transform(e: &mut Engine, words: u32, count: u32, stats: u32) {
    e.mem.set_u32(stats + 0x1c, 0);
    e.mem.set_u32(stats + 0x20, 0);
    e.mem.set_u32(stats + 0x24, 0);
    for i in 0..count {
        let flags = u32::from(e.mem.u16(words.wrapping_add(i.wrapping_mul(2)))) >> 6;
        let bit = |n: u32| (flags >> n) & 1;
        let position = bit(2) + bit(1) + bit(0);
        let rotation = bit(6) + bit(5) + bit(4) + bit(3);
        let scale = bit(9) + bit(8) + bit(7);
        for (at, added) in [(0x1c, position), (0x20, rotation), (0x24, scale)] {
            let total = e.mem.u32(stats + at).wrapping_add(added);
            e.mem.set_u32(stats + at, total);
        }
    }
}

// Typed from 00e4e610
pub fn calc_dynamic_stats(
    e: &mut Engine,
    words: u32,
    float_words: u32,
    count: u32,
    float_count: u32,
    stats: u32,
) {
    typed_call!(
        FAMILY,
        0x00e4_e570,
        crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats_qs_transform(
            e, words, count, stats
        )
    );
    e.mem.set_u32(stats + 0x28, 0);
    for i in 0..float_count {
        if e.mem.u16(float_words.wrapping_add(i.wrapping_mul(2))) == 0 {
            let zeros = e.mem.u32(stats + 0x28).wrapping_add(1);
            e.mem.set_u32(stats + 0x28, zeros);
        }
    }
}

// Typed from 00e4ead0
pub fn transform_statistics_derive_the_static_dofs(
    e: &mut Engine,
    words: u32,
    count: u32,
    stats: u32,
) {
    e.mem.set_f32(stats + 0x34, 0.0);
    e.mem.set_u32(stats + 0x2c, count.wrapping_mul(10));
    for at in [0x30, 0x0, 0x4, 0x8, 0xc, 0x10, 0x14, 0x18, 0x28] {
        e.mem.set_u32(stats + at, 0);
    }
    count_clear_channels(e, words, count, stats);
    typed_call!(
        FAMILY,
        0x00e4_e570,
        crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats_qs_transform(
            e, words, count, stats
        )
    );

    let dynamic_position = e.mem.u32(stats + 0x1c);
    let dynamic_rotation = e.mem.u32(stats + 0x20);
    let dynamic_scale = e.mem.u32(stats + 0x24);
    let static_position = count
        .wrapping_mul(3)
        .wrapping_sub(dynamic_position)
        .wrapping_sub(e.mem.u32(stats + 0x10));
    e.mem.set_u32(stats, static_position);
    let static_rotation = count
        .wrapping_mul(4)
        .wrapping_sub(e.mem.u32(stats + 0x14))
        .wrapping_sub(dynamic_rotation);
    e.mem.set_u32(stats + 4, static_rotation);
    let static_scale = count
        .wrapping_mul(3)
        .wrapping_sub(dynamic_scale)
        .wrapping_sub(e.mem.u32(stats + 0x18));
    e.mem.set_u32(stats + 8, static_scale);

    let dynamic = dynamic_scale
        .wrapping_add(dynamic_rotation)
        .wrapping_add(dynamic_position);
    if dynamic != 0 {
        let total = e.mem.u32(stats + 0x2c);
        e.mem.set_f32(stats + 0x34, redundancy(total, dynamic));
    }
}

// Typed from 00e4ebb0
pub fn statistics_with_float_tracks(
    e: &mut Engine,
    words: u32,
    float_words: u32,
    count: u32,
    float_count: u32,
    stats: u32,
) {
    e.mem.set_f32(stats + 0x34, 0.0);
    e.mem.set_u32(stats + 0x2c, count.wrapping_mul(10));
    e.mem.set_u32(stats + 0x30, float_count);
    for at in [0x0, 0x4, 0x8, 0x10, 0x14, 0x18, 0x28] {
        e.mem.set_u32(stats + at, 0);
    }
    count_clear_channels(e, words, count, stats);
    typed_call!(
        FAMILY,
        0x00e4_e610,
        crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats(
            e,
            words,
            float_words,
            count,
            float_count,
            stats
        )
    );

    let dynamic_position = e.mem.u32(stats + 0x1c);
    let dynamic_rotation = e.mem.u32(stats + 0x20);
    let dynamic_scale = e.mem.u32(stats + 0x24);
    let dynamic_float = e.mem.u32(stats + 0x28);
    let static_position = count
        .wrapping_mul(3)
        .wrapping_sub(e.mem.u32(stats + 0x10))
        .wrapping_sub(dynamic_position);
    e.mem.set_u32(stats, static_position);
    let static_rotation = count
        .wrapping_mul(4)
        .wrapping_sub(dynamic_rotation)
        .wrapping_sub(e.mem.u32(stats + 0x14));
    e.mem.set_u32(stats + 4, static_rotation);
    let static_scale = count
        .wrapping_mul(3)
        .wrapping_sub(e.mem.u32(stats + 0x18))
        .wrapping_sub(dynamic_scale);
    e.mem.set_u32(stats + 8, static_scale);
    e.mem
        .set_u32(stats + 0xc, float_count.wrapping_sub(dynamic_float));

    let dynamic = dynamic_float
        .wrapping_add(dynamic_scale)
        .wrapping_add(dynamic_rotation)
        .wrapping_add(dynamic_position);
    if dynamic != 0 {
        let total = e
            .mem
            .u32(stats + 0x30)
            .wrapping_add(e.mem.u32(stats + 0x2c));
        e.mem.set_f32(stats + 0x34, redundancy(total, dynamic));
    }
}
