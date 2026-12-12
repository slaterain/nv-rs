use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLOCK_SIZE: u32 = 0x2c;
const LABEL_CACHE: u32 = 0x010e_b794;
const LABEL_END: u32 = 0x010c_41f8;
const SLOT_FULL_CACHE_KEY: u32 = 0x40;
fn cache_call(e: &mut Engine, holder: u32, slot: u32, args: &[u32]) -> Ret {
    let object = e.mem.u32(holder);
    e.vcall(object, slot, args)
}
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const DATA: u32 = 0x6c;
const FIRST_FLOAT_ARRAY: u32 = 0x38;
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
const SECOND_FLOAT_ARRAY: u32 = 0x3c;
const STATIC_FLOATS: u32 = 0x54;
const SWAP_FLAG: u32 = 0x4c;
fn swap_float_word(e: &mut Engine, address: u32) {
    let word = x87_quiet_bits(e.mem.u32(address));
    e.mem.set_u32(address, x87_quiet_bits(word.swap_bytes()));
}
const BYTE_ARRAY: u32 = 0x40;
const FLOATS_PER_FRAME: u32 = 0x34;
const LABEL_DECOMPRESS_CHUNK: u32 = 0x010e_b7b4;
const LABEL_RECOMPOSE_CHUNK: u32 = 0x010e_b7a0;
const LABEL_SAMPLE_CHUNK: u32 = 0x010e_b7d4;
const LABEL_SAMPLE_END: u32 = 0x0107_6f38;
const LABEL_STATIC: u32 = 0x010e_b7c8;
const NUM_FRAMES: u32 = 0x28;
const QUANTISATION_BYTE_0: u32 = 0x30;
const QUANTISATION_BYTE_1: u32 = 0x31;
const RECOMPOSE_DYNAMIC_RANGE: u32 = 0x60;
const RECOMPOSE_STATIC_RANGE: u32 = 0x5c;
struct RecomposeInput {
    transforms: u32,
    floats: u32,
    track_data: u32,
    own_transforms: u32,
    static_floats: u32,
    static_range: u32,
    dynamic: u32,
    dynamic_range: u32,
}
const TRACK_DESCRIPTION: u32 = 0x4c;
fn blend(first: f32, second: f32, first_weight: f32, second_weight: f32) -> f32 {
    crate::native::to_float(
        f64::from(second) * f64::from(second_weight) + f64::from(first) * f64::from(first_weight),
    )
}
fn profile_record_pair(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return;
    }
    e.mem.set_u32(cursor, first);
    e.mem.set_u32(cursor + 0xc, second);
    e.mem.set_u32(cursor + 4, time_stamp_low());
    e.mem.set_u32(stream + 4, cursor + 0x10);
}
fn recompose_description(e: &mut Engine, input: &RecomposeInput) -> u32 {
    let description = e.mem.alloc(0x20);
    let words = [
        input.transforms,
        input.floats,
        input.track_data,
        input
            .track_data
            .wrapping_add(input.own_transforms.wrapping_mul(2)),
        input.static_floats,
        input
            .static_floats
            .wrapping_add(input.static_range.wrapping_mul(4)),
        input.dynamic,
        input
            .dynamic
            .wrapping_add(input.dynamic_range.wrapping_mul(4)),
    ];
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            description + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
    description
}
fn recount_floats(
    e: &mut Engine,
    track_data: u32,
    own_transforms: u32,
    transforms: u32,
    floats: u32,
) -> u32 {
    let stats = e.mem.alloc(0x38);
    let end = track_data.wrapping_add(own_transforms.wrapping_mul(2));
    let total = if floats == 0 {
        typed_call!(
            FAMILY,
            0x00e4_e610,
            crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats(
                e, track_data, end, transforms, 0u32, stats
            )
        );
        e.mem
            .u32(stats + 0x24)
            .wrapping_add(e.mem.u32(stats + 0x20))
            .wrapping_add(e.mem.u32(stats + 0x1c))
    } else {
        typed_call!(
            FAMILY,
            0x00e4_e610,
            crate::havok::link_ops::hkatrackanalysis::calc_dynamic_stats(
                e,
                track_data,
                end,
                own_transforms,
                floats,
                stats
            )
        );
        e.mem
            .u32(stats + 0x28)
            .wrapping_add(e.mem.u32(stats + 0x24))
            .wrapping_add(e.mem.u32(stats + 0x20))
            .wrapping_add(e.mem.u32(stats + 0x1c))
    };
    e.mem.free(stats);
    total
}
const LABEL_DECOMPRESS: u32 = 0x010e_b804;
const LABEL_INTERPOLATE: u32 = 0x010e_b7f8;
const LABEL_RECOMPOSE: u32 = 0x010e_b7e8;
const LABEL_SAMPLE: u32 = 0x010e_b814;
fn fetch_block(
    e: &mut Engine,
    anim: Ptr,
    holder: u32,
    frame: u32,
    floats: u32,
    count: u32,
    buffer: u32,
) -> u32 {
    if e.mem.u32(holder) != 0 {
        let cached = typed_call!(
            FAMILY,
            0x00e3_4e80,
            crate::havok::link_ops::hkadeltacompressedanimation::retrieve_from_cache_ov2(
                e, holder, anim, frame, floats
            )
        );
        if cached != 0 {
            return cached;
        }
    }
    typed_call!(
        FAMILY,
        0x00e3_4d80,
        crate::havok::service_ops::hkadeltacompressedanimation::decompress_block_to_cache_ov2(
            e,
            anim,
            frame,
            Ptr::new(buffer),
            count
        )
    );
    buffer
}
fn local_array_init(e: &mut Engine, array: u32, count: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let cursor = e.mem.u32(router);
    let block = count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, block.wrapping_add(cursor));
    e.mem.set_u32(array, cursor);
    e.mem.set_u32(array + 8, count | EMPTY_CAPACITY);
    e.mem.set_u32(array + 0xc, cursor);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if (capacity as i32) < (count as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if (count as i32) < (doubled as i32) {
            doubled
        } else {
            count
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted as i32,
                4u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, count);
}
fn local_array_release(e: &mut Engine, array: u32, reset_after: bool) {
    let local = e.mem.u32(array + 0xc);
    if local == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, local);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if reset_after {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
// Typed from 00e34e80
pub fn retrieve_from_cache_ov2(
    e: &mut Engine,
    holder: u32,
    anim: Ptr,
    frame: u32,
    count: u32,
) -> u32 {
    e.with_stack(0x20, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, anim.addr());
        e.mem.set_u32(slot + 4, frame);
        e.mem.set_u32(slot + 8, count);
        if let Some(stamp) = profile_record(e, LABEL_CACHE) {
            e.mem.set_u32(slot, stamp);
        }
        let key = e
            .vcall(anim.addr(), SLOT_FULL_CACHE_KEY, &args![frame])
            .u32();
        let size = e
            .mem
            .u32(anim.addr() + BLOCK_SIZE)
            .wrapping_mul(count)
            .wrapping_mul(4);
        cache_call(e, holder, 0x2c, &args![]);
        let pending = cache_call(e, holder, 0x28, &args![slot, key, size]).u32();
        if e.mem.u8(pending) != 0 {
            cache_call(e, holder, 0x30, &args![]);
            profile_record(e, LABEL_END);
            return 0;
        }
        let existing = cache_call(e, holder, 0xc, &args![key, size]).u32();
        if existing != 0 {
            cache_call(e, holder, 0x18, &args![slot + 8, key, size]);
            cache_call(e, holder, 0x30, &args![]);
            profile_record(e, LABEL_END);
            return existing;
        }
        let fresh = cache_call(e, holder, 0x10, &args![key, size]).u32();
        if fresh == 0 {
            cache_call(e, holder, 0x30, &args![]);
            profile_record(e, LABEL_END);
            return 0;
        }
        cache_call(e, holder, 0x18, &args![slot, key, size]);
        cache_call(e, holder, 0x20, &args![slot, key, size]);
        cache_call(e, holder, 0x30, &args![]);
        let block_frame = e.mem.u32(slot + 4);
        let block_count = e.mem.u32(slot + 8);
        typed_call!(
            FAMILY,
            0x00e3_4d80,
            crate::havok::service_ops::hkadeltacompressedanimation::decompress_block_to_cache_ov2(
                e,
                anim,
                block_frame,
                Ptr::new(fresh),
                block_count
            )
        );
        cache_call(e, holder, 0x2c, &args![]);
        cache_call(e, holder, 0x24, &args![slot + 8, key, size]);
        cache_call(e, holder, 0x30, &args![]);
        profile_record(e, LABEL_END);
        fresh
    })
}

// Typed from 00e35050
pub fn the_animation_data_is_byte_swapped_in_place(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    if e.mem.u32(a + SWAP_FLAG) != 4 {
        return;
    }
    let data = e.mem.u32(a + DATA);
    if e.mem.u8(data) == 0 {
        return;
    }
    let tracks = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
    let floats = e.mem.u32(a + NUM_FLOAT_TRACKS);
    let values = data.wrapping_add(4);
    let mut index = 0i32;
    if (tracks.wrapping_add(floats) as i32) > 0 {
        loop {
            let at = values.wrapping_add((index as u32).wrapping_mul(2));
            let word = e.mem.u16(at);
            e.mem.set_u16(at, word.swap_bytes());
            let total = e
                .mem
                .u32(a + NUM_TRANSFORM_TRACKS)
                .wrapping_add(e.mem.u32(a + NUM_FLOAT_TRACKS));
            index += 1;
            if index >= total as i32 {
                break;
            }
        }
    }
    // The exe's frame (`SUB ESP,0x48`, four pushes): 0x58 bytes, the 14 words of statistics at
    // +0x20, zeroed first (e350c5, e350d5..e35105).
    e.with_stack(0x58, |e, frame| {
        let stats = frame.addr() + 0x20;
        for word in 0..14 {
            e.mem.set_u32(stats + 4 * word, 0);
        }
        typed_call!(
            FAMILY,
            0x00e4_ebb0,
            crate::havok::link_ops::hkatrackanalysis::statistics_with_float_tracks(
                e,
                values,
                values.wrapping_add(tracks.wrapping_mul(2)),
                tracks,
                floats,
                stats
            )
        );
        let stat = |e: &Engine, index: u32| e.mem.u32(stats + 4 * index);
        let static_total = stat(e, 2)
            .wrapping_add(stat(e, 3))
            .wrapping_add(stat(e, 1))
            .wrapping_add(stat(e, 0));
        let mut at = e.mem.u32(a + STATIC_FLOATS).wrapping_add(data);
        let mut done = 0u32;
        if (static_total as i32) >= 4 {
            let groups = (static_total.wrapping_sub(4) >> 2) + 1;
            done = groups * 4;
            for _ in 0..groups {
                for lane in 0..4 {
                    swap_float_word(e, at.wrapping_add(4 * lane));
                }
                at = at.wrapping_add(0x10);
            }
        }
        if (done as i32) < (static_total as i32) {
            for _ in 0..static_total.wrapping_sub(done) {
                swap_float_word(e, at);
                at = at.wrapping_add(4);
            }
        }
        let array_total = stat(e, 10)
            .wrapping_add(stat(e, 9))
            .wrapping_add(stat(e, 8))
            .wrapping_add(stat(e, 7));
        let mut first = e.mem.u32(a + FIRST_FLOAT_ARRAY).wrapping_add(data);
        let mut second = e.mem.u32(a + SECOND_FLOAT_ARRAY).wrapping_add(data);
        let mut done = 0u32;
        if (array_total as i32) >= 4 {
            let groups = (array_total.wrapping_sub(4) >> 2) + 1;
            done = groups * 4;
            for _ in 0..groups {
                for lane in 0..4 {
                    swap_float_word(e, first.wrapping_add(4 * lane));
                    swap_float_word(e, second.wrapping_add(4 * lane));
                }
                first = first.wrapping_add(0x10);
                second = second.wrapping_add(0x10);
            }
        }
        if done < array_total {
            for _ in 0..array_total - done {
                swap_float_word(e, first);
                swap_float_word(e, second);
                first = first.wrapping_add(4);
                second = second.wrapping_add(4);
            }
        }
    });
}

// Typed from 00e354b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sample_partial_with_data_chunks(
    e: &mut Engine,
    frame: u32,
    delta: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    chunks: Ptr,
    num_chunks: u32,
) {
    let c = chunks.addr();
    let anim = e.mem.u32(c).wrapping_add(u32::from(e.mem.u8(c + 8)));
    profile_record_pair(e, LABEL_SAMPLE_CHUNK, LABEL_STATIC);
    let base = u32::from(e.mem.u8(c + 0x14)).wrapping_add(e.mem.u32(c + 0xc));
    let track_data = e.mem.u32(anim + TRACK_DESCRIPTION).wrapping_add(base);
    let static_floats = e.mem.u32(anim + STATIC_FLOATS).wrapping_add(base);
    let mut float_count = e.mem.u32(anim + FLOATS_PER_FRAME);
    let own_transforms = e.mem.u32(anim + NUM_TRANSFORM_TRACKS);
    if num_transforms != own_transforms || num_floats != e.mem.u32(anim + NUM_FLOAT_TRACKS) {
        float_count = recount_floats(e, track_data, own_transforms, num_transforms, num_floats);
    }
    profile_record(e, LABEL_DECOMPRESS_CHUNK);
    let block_size = e.mem.u32(anim + BLOCK_SIZE);
    let omt = crate::native::to_float(1.0 - f64::from(delta));
    let block_floats = block_size.wrapping_mul(float_count);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block_buffer = e.mem.u32(router);
    let rounded = block_floats.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block_buffer));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let out = e.mem.u32(router);
    let rounded = float_count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(out));
    let num_frames = e.mem.u32(anim + NUM_FRAMES);
    let mut in_block = block_size;
    if (block_size as i32) > (num_frames as i32) {
        in_block = num_frames;
    } else {
        let block = frame / block_size;
        if (block.wrapping_add(1).wrapping_mul(block_size) as i32) > (num_frames as i32) {
            in_block = num_frames.wrapping_sub(block.wrapping_mul(block_size));
        }
    }
    // Only the low two bytes of the fourth word are written; the other two are never read.
    let flags = u32::from(e.mem.u8(anim + QUANTISATION_BYTE_0)) << 8
        | u32::from(e.mem.u8(anim + QUANTISATION_BYTE_1));
    let first = e.mem.u32(anim + FIRST_FLOAT_ARRAY).wrapping_add(base);
    let second = e.mem.u32(anim + SECOND_FLOAT_ARRAY).wrapping_add(base);
    let widths = e.mem.u32(anim + BYTE_ARRAY).wrapping_add(base);
    // The data pointer of chunk `at` (a chunk record is a pointer, a size and a misalignment byte).
    let chunk_data =
        |e: &Engine, at: u32| u32::from(e.mem.u8(c + at + 8)).wrapping_add(e.mem.u32(c + at));
    let own_block = chunk_data(e, 0x18);
    typed_call!(
        FAMILY,
        0x00e3_49c0,
        crate::havok::dispatch_ops::hkadeltacompressedanimation::decompress_ov2(
            e,
            Ptr::new(block_buffer),
            float_count,
            block_size,
            in_block,
            flags,
            Ptr::new(first),
            Ptr::new(second),
            Ptr::new(widths),
            Ptr::new(own_block)
        )
    );
    let stride = e.mem.u32(anim + BLOCK_SIZE);
    let position = frame % stride;
    if num_chunks == 3 {
        let mut index = position;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let result = blend(e.mem.f32(at), e.mem.f32(at.wrapping_add(4)), omt, delta);
            e.mem.set_f32(out.wrapping_add(4 * value), result);
            index = index.wrapping_add(stride);
        }
    } else {
        let mut index = position;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let scaled = crate::native::to_float(f64::from(e.mem.f32(at)) * f64::from(omt));
            e.mem.set_f32(out.wrapping_add(4 * value), scaled);
            index = index.wrapping_add(stride);
        }
        let next_block = chunk_data(e, 0x24);
        let next = frame.wrapping_add(1) / stride;
        let own_frames = e.mem.u32(anim + NUM_FRAMES);
        let end = next
            .wrapping_add(1)
            .wrapping_mul(e.mem.u32(anim + BLOCK_SIZE));
        if (end as i32) > (own_frames as i32) {
            in_block = own_frames.wrapping_sub(next.wrapping_mul(stride));
        }
        typed_call!(
            FAMILY,
            0x00e3_49c0,
            crate::havok::dispatch_ops::hkadeltacompressedanimation::decompress_ov2(
                e,
                Ptr::new(block_buffer),
                float_count,
                block_size,
                in_block,
                flags,
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(widths),
                Ptr::new(next_block)
            )
        );
        let step = e.mem.u32(anim + BLOCK_SIZE);
        let mut index = 0u32;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let target = out.wrapping_add(4 * value);
            let added = f64::from(e.mem.f32(at)) * f64::from(delta) + f64::from(e.mem.f32(target));
            e.mem.set_f32(target, crate::native::to_float(added));
            index = index.wrapping_add(step);
        }
    }
    profile_record(e, LABEL_RECOMPOSE_CHUNK);
    let input = RecomposeInput {
        transforms: num_transforms,
        floats: num_floats,
        track_data,
        own_transforms: e.mem.u32(anim + NUM_TRANSFORM_TRACKS),
        static_floats,
        static_range: e.mem.u32(anim + RECOMPOSE_STATIC_RANGE),
        dynamic: out,
        dynamic_range: e.mem.u32(anim + RECOMPOSE_DYNAMIC_RANGE),
    };
    let description = recompose_description(e, &input);
    typed_call!(
        FAMILY,
        0x00e4_f640,
        crate::havok::dispatch_ops::hkatrackanalysis::track_analysis_recompose(
            e,
            Ptr::new(description),
            transforms_out,
            floats_out
        )
    );
    e.mem.free(description);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, out);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, block_buffer);
    profile_record(e, LABEL_SAMPLE_END);
}

// Typed from 00e359f0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    cache: u32,
) {
    let a = this.addr();
    profile_record_pair(e, LABEL_SAMPLE, LABEL_STATIC);
    let track_data = e
        .mem
        .u32(a + TRACK_DESCRIPTION)
        .wrapping_add(e.mem.u32(a + DATA));
    let own_transforms = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
    let own_floats = e.mem.u32(a + FLOATS_PER_FRAME);
    let mut float_count = own_floats;
    if num_transforms != own_transforms || num_floats != e.mem.u32(a + NUM_FLOAT_TRACKS) {
        float_count = recount_floats(e, track_data, own_transforms, num_transforms, num_floats);
    }
    profile_record(e, LABEL_DECOMPRESS);
    // The time's word (later the frame), the delta, and the cache word.
    let words = e.mem.alloc(0x20);
    let holder = words + 0x14;
    let delta_word = words + 0x18;
    let time_bits = x87_quiet_bits(time.to_bits());
    e.mem.set_u32(words, time_bits);
    e.mem.set_u32(holder, cache);
    typed_call!(FAMILY,0x00e2_f7c0, crate::havok::dispatch_ops::hkawaveletcompressedanimation::hka_animation_get_frame_and_delta(e, this, f32::from_bits(time_bits), words, delta_word));
    let delta = e.mem.f32(delta_word);
    let omt = crate::native::to_float(1.0 - f64::from(delta));
    let arrays = e.mem.alloc(0x20);
    let out_array = arrays;
    let block_array = arrays + 0x10;
    local_array_init(e, out_array, float_count);
    let block_floats = e.mem.u32(a + BLOCK_SIZE).wrapping_mul(float_count);
    local_array_init(e, block_array, block_floats);
    let frame = e.mem.u32(words);
    let buffer = e.mem.u32(block_array);
    let block = fetch_block(e, this, holder, frame, own_floats, float_count, buffer);
    profile_record(e, LABEL_INTERPOLATE);
    let out = e.mem.u32(out_array);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let position = frame % block_size;
    if position + 1 != block_size {
        let mut index = position;
        for value in 0..float_count {
            let at = block.wrapping_add(index.wrapping_mul(4));
            let result = blend(e.mem.f32(at), e.mem.f32(at.wrapping_add(4)), omt, delta);
            e.mem.set_f32(out.wrapping_add(4 * value), result);
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if block != e.mem.u32(block_array) {
            typed_call!(FAMILY,0x00e3_4ab0, crate::havok::dispatch_ops::hkadeltacompressedanimation::handing_a_block_back_asks_for_the_key_and_unlocks(e, this, frame, holder, own_floats));
        }
    } else {
        let mut index = position;
        for value in 0..float_count {
            let at = block.wrapping_add(index.wrapping_mul(4));
            let scaled = crate::native::to_float(f64::from(e.mem.f32(at)) * f64::from(omt));
            e.mem.set_f32(out.wrapping_add(4 * value), scaled);
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if block != e.mem.u32(block_array) {
            typed_call!(FAMILY,0x00e3_4ab0, crate::havok::dispatch_ops::hkadeltacompressedanimation::handing_a_block_back_asks_for_the_key_and_unlocks(e, this, frame, holder, own_floats));
        }
        profile_record(e, LABEL_DECOMPRESS);
        let next = frame.wrapping_add(1);
        e.mem.set_u32(words, next);
        let buffer = e.mem.u32(block_array);
        let following = fetch_block(e, this, holder, next, own_floats, float_count, buffer);
        profile_record(e, LABEL_INTERPOLATE);
        let mut index = 0u32;
        for value in 0..float_count {
            let at = following.wrapping_add(index.wrapping_mul(4));
            let target = out.wrapping_add(4 * value);
            let added = f64::from(e.mem.f32(at)) * f64::from(delta) + f64::from(e.mem.f32(target));
            e.mem.set_f32(target, crate::native::to_float(added));
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if following != e.mem.u32(block_array) {
            let held = e.mem.u32(words);
            typed_call!(FAMILY,0x00e3_4ab0, crate::havok::dispatch_ops::hkadeltacompressedanimation::handing_a_block_back_asks_for_the_key_and_unlocks(e, this, held, holder, own_floats));
        }
    }
    // The next record's time stamp is stored over the cache word, which nothing reads again.
    profile_record(e, LABEL_RECOMPOSE);
    let input = RecomposeInput {
        transforms: num_transforms,
        floats: num_floats,
        track_data,
        own_transforms: e.mem.u32(a + NUM_TRANSFORM_TRACKS),
        static_floats: e
            .mem
            .u32(a + STATIC_FLOATS)
            .wrapping_add(e.mem.u32(a + DATA)),
        static_range: e.mem.u32(a + RECOMPOSE_STATIC_RANGE),
        dynamic: out,
        dynamic_range: e.mem.u32(a + RECOMPOSE_DYNAMIC_RANGE),
    };
    let description = recompose_description(e, &input);
    typed_call!(
        FAMILY,
        0x00e4_f640,
        crate::havok::dispatch_ops::hkatrackanalysis::track_analysis_recompose(
            e,
            Ptr::new(description),
            transforms_out,
            floats_out
        )
    );
    e.mem.free(description);
    profile_record(e, LABEL_SAMPLE_END);
    local_array_release(e, block_array, true);
    local_array_release(e, out_array, false);
    e.mem.free(arrays);
    e.mem.free(words);
}
