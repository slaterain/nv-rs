use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENDIAN_FRAME_SIZE: u32 = 0x5c;
fn swap_dword_through_x87(e: &mut Engine, at: u32) {
    let loaded = x87_quiet_bits(e.mem.u32(at));
    e.mem.set_u32(at, x87_quiet_bits(loaded.swap_bytes()));
}
const LABEL_DECOMPRESS: u32 = 0x010e_b398;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_INTERPOLATE: u32 = 0x010e_b38c;
const LABEL_RECOMPOSE: u32 = 0x010e_b37c;
const LABEL_SAMPLE: u32 = 0x010e_b3a8;
const LABEL_STATIC: u32 = 0x010e_b338;
const SAMPLE_TRACKS_FRAME_SIZE: u32 = 0x84;
fn release(e: &mut Engine, start: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, start);
}
fn reserve(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let start = e.mem.u32(router);
    e.mem.set_u32(
        router,
        start.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    start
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
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
// Typed from 00e2fb30
pub fn hka_wavelet_compressed_animation_get_max_size_of_combined_data_chunks(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let t = this.addr();
    let blocks = e.mem.u32(t + 0x58);
    let mut maximum: i32 = 0;
    if blocks != 0 {
        let fixed = e.mem.u32(t + 0x5c).wrapping_add(0xf) & 0xffff_fff0;
        let last = blocks.wrapping_sub(1);
        let mut index: u32 = 0;
        loop {
            let total = e.with_stack(12, |e, chunk| {
                let chunk = chunk.addr();
                typed_call!(FAMILY,0x00e2_fa60, crate::havok::dispatch_ops::hkawaveletcompressedanimation::a_block_is_described_by_its_aligned_address_misalignment_and_rounded_size(e, this, index, chunk));
                let mut total = fixed.wrapping_add(e.mem.u32(chunk + 4)).wrapping_add(0x70);
                if index < last {
                    typed_call!(FAMILY,0x00e2_fa60, crate::havok::dispatch_ops::hkawaveletcompressedanimation::a_block_is_described_by_its_aligned_address_misalignment_and_rounded_size(e, this, index.wrapping_add(1), chunk));
                    total = total.wrapping_add(e.mem.u32(chunk + 4));
                }
                total
            });
            if total as i32 > maximum {
                maximum = total as i32;
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(t + 0x58) {
                break;
            }
        }
    }
    maximum as u32
}

// Typed from 00e2fc10
pub fn the_endian_pass_reverses_halfwords_and_the_counted_dwords(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + 0x44) != 4 {
        return;
    }
    let data = e.mem.u32(t + 0x64);
    if e.mem.u8(data) == 0 {
        return;
    }
    let halfwords = data.wrapping_add(4);
    let count = e.mem.i32(t + 0x10).wrapping_add(e.mem.i32(t + 0x14));
    if count > 0 {
        let mut index: i32 = 0;
        let mut at = halfwords;
        loop {
            let value = e.mem.u16(at);
            e.mem.set_u16(at, value.swap_bytes());
            index += 1;
            at = at.wrapping_add(2);
            let count = e.mem.i32(t + 0x10).wrapping_add(e.mem.i32(t + 0x14));
            if index >= count {
                break;
            }
        }
    }
    let transforms = e.mem.u32(t + 0x10);
    let floats = e.mem.u32(t + 0x14);
    // The statistics block sits at +0x24 of the exe's frame (`SUB ESP,0x4c` and four pushes,
    // 00e2fc89).
    e.with_stack(ENDIAN_FRAME_SIZE, |e, frame| {
        let stats = frame.addr() + 0x24;
        typed_call!(
            FAMILY,
            0x00e4_ebb0,
            crate::havok::link_ops::hkatrackanalysis::statistics_with_float_tracks(
                e,
                halfwords,
                halfwords.wrapping_add(transforms.wrapping_mul(2)),
                transforms,
                floats,
                stats
            )
        );
        let stat = |e: &Engine, index: u32| e.mem.i32(stats + 4 * index);
        let first_count = stat(e, 2)
            .wrapping_add(stat(e, 3))
            .wrapping_add(stat(e, 1))
            .wrapping_add(stat(e, 0));
        let first = e.mem.u32(t + 0x48).wrapping_add(e.mem.u32(t + 0x64));
        if first_count > 0 {
            for index in 0..first_count as u32 {
                swap_dword_through_x87(e, first.wrapping_add(index.wrapping_mul(4)));
            }
        }
        let pair_count = stat(e, 9)
            .wrapping_add(stat(e, 10))
            .wrapping_add(stat(e, 8))
            .wrapping_add(stat(e, 7));
        let data = e.mem.u32(t + 0x64);
        let second = e.mem.u32(t + 0x38).wrapping_add(data);
        let third = e.mem.u32(t + 0x3c).wrapping_add(data);
        for index in 0..pair_count as u32 {
            swap_dword_through_x87(e, second.wrapping_add(index.wrapping_mul(4)));
            swap_dword_through_x87(e, third.wrapping_add(index.wrapping_mul(4)));
        }
        let table = e.mem.u32(t + 0x54).wrapping_add(e.mem.u32(t + 0x64));
        let mut index: u32 = 0;
        while index < e.mem.u32(t + 0x58) {
            let at = table.wrapping_add(index.wrapping_mul(4));
            let value = e.mem.u32(at);
            e.mem.set_u32(at, value.swap_bytes());
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00e30980
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hka_wavelet_compressed_animation_sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    cache: u32,
) {
    // The exe's frame (`SUB ESP,0x58` and four pushes, the return address, then the six
    // argument words as the caller pushed them): the statistics and later the analysis block at
    // +0x30.
    e.with_stack(SAMPLE_TRACKS_FRAME_SIZE, |e, locals| {
        let locals = locals.addr();
        for (slot, word) in [
            time.to_bits(),
            transform_count,
            transforms,
            float_count,
            floats,
            cache,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(locals + 0x6c + 4 * u32::try_from(slot).expect("index fits in a game word"), word);
        }
        let t = this.addr();
        profile_start_record(e, LABEL_SAMPLE, LABEL_STATIC);
        let words = e.mem.u32(t + 0x44).wrapping_add(e.mem.u32(t + 0x64));
        let tracks = e.mem.u32(t + 0x10);
        let default_count = e.mem.u32(t + 0x34);
        let mut count = default_count;
        if transform_count != tracks || float_count != e.mem.u32(t + 0x14) {
            let float_words = words.wrapping_add(tracks.wrapping_mul(2));
            let stats = locals + 0x30;
            let sum = if float_count == 0 {
                typed_call!(FAMILY,0x00e4_e610, crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats(e, words, float_words, transform_count, 0u32, stats));
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x20))
            } else {
                typed_call!(FAMILY,0x00e4_e610, crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats(e, words, float_words, tracks, float_count, stats));
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x28))
                    .wrapping_add(e.mem.u32(stats + 0x20))
            };
            count = sum.wrapping_add(e.mem.u32(stats + 0x1c));
        }
        profile_record(e, LABEL_DECOMPRESS);
        // The exe's frame slots the callees see: the argument slot that held `time` (+0x6c; the frame
        // goes there), the delta (+0x18) and the argument slot of the cache pointer (+0x80).
        let (frame_slot, delta_slot, holder) = (locals + 0x6c, locals + 0x18, locals + 0x80);
        typed_call!(FAMILY,0x00e2_f7c0, crate::havok::dispatch_ops::hkawaveletcompressedanimation::hka_animation_get_frame_and_delta(e, this, x87_quiet(time), frame_slot, delta_slot));
        let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
        let rest_value = crate::native::to_float(1.0 - delta);
        let block_size = e.mem.u32(t + 0x2c);
        let table = reserve(e, block_size.wrapping_mul(count).wrapping_mul(4));
        let result = reserve(e, count.wrapping_mul(4));
        let first_frame = e.mem.u32(frame_slot);
        let mut source = table;
        let mut cached = 0;
        if e.mem.u32(holder) != 0 {
            cached = e.call(0x00e3_07b0, &args![holder, t, first_frame, default_count]).u32();
        }
        if cached != 0 {
            source = cached;
        } else {
            typed_call!(FAMILY,0x00e3_06d0, crate::havok::service_ops::hkawaveletcompressedanimation::decompress_block_to_cache(e, t, first_frame, table, count));
        }
        profile_record(e, LABEL_INTERPOLATE);
        let block_size = e.mem.u32(t + 0x2c);
        let rest = f64::from(x87_quiet(rest_value));
        let frame = e.mem.u32(frame_slot);
        if block_size == 0 {
            panic!("integer divide fault at 0x00e30b7c");
        }
        let column = frame % block_size;
        if column.wrapping_add(1) != block_size {
            let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
            let mut index = column;
            for row in 0..count {
                let next = f64::from(x87_quiet(
                    e.mem
                        .f32(source.wrapping_add(index.wrapping_mul(4)).wrapping_add(4)),
                ));
                let this_value = f64::from(x87_quiet(
                    e.mem.f32(source.wrapping_add(index.wrapping_mul(4))),
                ));
                let value = crate::native::to_float(next * delta + this_value * rest);
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if source != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(FAMILY,0x00e2_f910, crate::havok::dispatch_ops::hkawaveletcompressedanimation::the_cache_block_is_released_through_the_cache_objects_slots(e, t, frame, holder, default_count));
            }
        } else {
            let mut index = column;
            for row in 0..count {
                let value = f64::from(x87_quiet(
                    e.mem.f32(source.wrapping_add(index.wrapping_mul(4))),
                ));
                e.mem.set_f32(
                    result.wrapping_add(row.wrapping_mul(4)),
                    crate::native::to_float(value * rest),
                );
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if source != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(FAMILY,0x00e2_f910, crate::havok::dispatch_ops::hkawaveletcompressedanimation::the_cache_block_is_released_through_the_cache_objects_slots(e, t, frame, holder, default_count));
            }
            profile_record(e, LABEL_DECOMPRESS);
            let next_frame = e.mem.u32(frame_slot).wrapping_add(1);
            e.mem.set_u32(frame_slot, next_frame);
            let mut second = table;
            let mut cached = 0;
            if e.mem.u32(holder) != 0 {
                cached = e.call(0x00e3_07b0, &args![holder, t, next_frame, default_count]).u32();
            }
            if cached != 0 {
                second = cached;
            } else {
                typed_call!(FAMILY,0x00e3_06d0, crate::havok::service_ops::hkawaveletcompressedanimation::decompress_block_to_cache(e, t, next_frame, table, count));
            }
            profile_record(e, LABEL_INTERPOLATE);
            let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
            let mut index: u32 = 0;
            for row in 0..count {
                let value = f64::from(x87_quiet(
                    e.mem.f32(second.wrapping_add(index.wrapping_mul(4))),
                ));
                let at = result.wrapping_add(row.wrapping_mul(4));
                let sum = f64::from(x87_quiet(e.mem.f32(at)));
                e.mem.set_f32(at, crate::native::to_float(value * delta + sum));
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if second != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(FAMILY,0x00e2_f910, crate::havok::dispatch_ops::hkawaveletcompressedanimation::the_cache_block_is_released_through_the_cache_objects_slots(e, t, frame, holder, default_count));
            }
        }
        profile_record(e, LABEL_RECOMPOSE);
        let static_values = e.mem.u32(t + 0x48).wrapping_add(e.mem.u32(t + 0x64));
        let analysis = locals + 0x30;
        e.mem.set_u32(analysis, transform_count);
        e.mem.set_u32(analysis + 4, float_count);
        e.mem.set_u32(analysis + 8, words);
        let float_words = words.wrapping_add(e.mem.u32(t + 0x10).wrapping_mul(2));
        e.mem.set_u32(analysis + 0xc, float_words);
        e.mem.set_u32(analysis + 0x10, static_values);
        e.mem.set_u32(
            analysis + 0x14,
            static_values.wrapping_add(e.mem.u32(t + 0x4c).wrapping_mul(4)),
        );
        e.mem.set_u32(analysis + 0x18, result);
        e.mem.set_u32(
            analysis + 0x1c,
            result.wrapping_add(e.mem.u32(t + 0x50).wrapping_mul(4)),
        );
        typed_call!(FAMILY,0x00e4_f640, crate::havok::dispatch_ops::hkatrackanalysis::track_analysis_recompose(e, Ptr::new(analysis), transforms, floats));
        profile_record(e, LABEL_END);
        release(e, result);
        release(e, table);
    })
}
