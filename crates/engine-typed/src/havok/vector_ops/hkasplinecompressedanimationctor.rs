use super::{add_lanes, load_bits, load_vec, mul, store_bits, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;

const ZERO_F32: u32 = 0x0101_1d78;

fn distance(a: f32, b: f32) -> f32 {
    crate::native::to_float(f64::from(a) - f64::from(b)).abs()
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
const ALIGN_FOR_KIND: u32 = 0x00e3_18a0;
const ELEMENT_SIZES: u32 = 0x010e_b3d0;
const PAD_ZEROS: u32 = 0x00e3_1800;
const FRAME_SIZE: u32 = 0x400;
fn initialize_in_frame(
    e: &mut Engine,
    frame: u32,
    this: u32,
    source: u32,
    params: u32,
    settings: u32,
) {
    e.mem.set_u32(this + 8, 5);
    e.mem.set_u32(this + 0x80, 0);
    let block_frames = u32::from(e.mem.u16(settings));
    e.mem.set_u32(this + 0x30, block_frames);
    let record_offsets = e.mem.u8(settings + 2) != 0;
    let frames = e.vcall(source, 0x20, &args![]).u32() as i32;
    let steps = (block_frames as i32).wrapping_sub(1);
    let numerator = (block_frames as i32).wrapping_add(frames).wrapping_sub(3);
    if steps == 0 || (numerator == i32::MIN && steps == -1) {
        panic!("integer divide fault at 0x00e31d9b");
    }
    let mut blocks = numerator / steps;
    e.mem.set_u32(this + 0x28, frames as u32);
    if blocks < 1 {
        blocks = 1;
    }
    let duration = f64::from(e.mem.f32(this + 0xc));
    let frame_time = duration / f64::from(frames.wrapping_sub(1));
    let tracks = e.mem.u32(this + 0x10);
    let float_tracks = e.mem.u32(this + 0x14);
    e.mem.set_u32(this + 0x2c, blocks as u32);
    e.mem.set_u32(
        this + 0x34,
        float_tracks
            .wrapping_add(tracks.wrapping_mul(4))
            .wrapping_add(3)
            & 0xffff_fffc,
    );
    let block_time = crate::native::to_float(f64::from(steps) * frame_time);
    e.mem.set_f32(this + 0x38, block_time);
    e.mem.set_f32(
        this + 0x3c,
        crate::native::to_float(1.0f64 / f64::from(block_time)),
    );
    e.mem
        .set_f32(this + 0x40, crate::native::to_float(frame_time));

    let mut frame_offset = 0i32;
    let mut block = 0i32;
    if blocks > 0 {
        loop {
            let used = e.mem.u32(this + 0x78);
            push_back_word(e, this + 0x44, used);
            let remaining = (e.mem.u32(this + 0x28) as i32).wrapping_sub(frame_offset);
            let block_size = e.mem.u32(this + 0x30) as i32;
            let frames_in_block = if block_size < remaining {
                block_size
            } else {
                remaining
            };
            let last_frame = frames_in_block.wrapping_sub(1);
            let mut cursor = e.mem.u32(this + 0x78);
            let frame_count = e.mem.u32(this + 0x28).wrapping_sub(1) as i32;
            let step = f64::from(e.mem.f32(this + 0xc)) / f64::from(frame_count);
            let header = e.mem.u32(this + 0x34);
            let ramp_end = crate::native::to_float(step * f64::from(last_frame));
            e.call(PAD_ZEROS, &args![header, this + 0x74]);

            for kind in 0..2u32 {
                let count = e.mem.u32(this + if kind == 0 { 0x10 } else { 0x14 }) as i32;
                let lanes = if kind == 0 { 3u32 } else { 1 };
                if kind == 1 {
                    let offsets = e.mem.u32(this + 0x44);
                    let start = e
                        .mem
                        .u32(offsets.wrapping_add((block as u32).wrapping_mul(4)));
                    let value = e.mem.u32(this + 0x78).wrapping_sub(start);
                    push_back_word(e, this + 0x50, value);
                }
                let mut track = 0i32;
                if count > 0 {
                    loop {
                        if record_offsets {
                            let offsets = e.mem.u32(this + 0x44);
                            let start = e
                                .mem
                                .u32(offsets.wrapping_add((block as u32).wrapping_mul(4)));
                            let value = e.mem.u32(this + 0x78).wrapping_sub(start);
                            push_back_word(e, this + if kind == 0 { 0x5c } else { 0x68 }, value);
                        }
                        let indices = e.mem.u32(params + if kind == 0 { 0xc } else { 0x18 });
                        let index = e
                            .mem
                            .u32(indices.wrapping_add((track as u32).wrapping_mul(4)));
                        let entry = e
                            .mem
                            .u32(params)
                            .wrapping_add(index.wrapping_mul(7).wrapping_mul(4));
                        for lane in 0..3 {
                            init_array(e, frame + POINT_ARRAYS + 12 * lane);
                            init_array(e, frame + KNOT_ARRAYS + 12 * lane);
                        }
                        for lane in 0..lanes {
                            let points = frame + POINT_ARRAYS + 12 * lane;
                            reserve_for(e, points, frames_in_block, 16);
                            e.mem.set_u32(points + 4, frames_in_block as u32);
                            let knots = frame + KNOT_ARRAYS + 12 * lane;
                            reserve_for(e, knots, frames_in_block, 4);
                            e.mem.set_u32(knots + 4, frames_in_block as u32);
                            typed_call!(FAMILY,0x00e3_1650, crate::havok::sdk::hkasplinecompressedanimationctor::fills_the_ramp_between_start_and_end(e, last_frame, knots, 0.0f32, ramp_end));
                        }
                        let mut degrees = [0u32; 3];
                        let mut tolerances = [0u32; 3];
                        if kind == 0 {
                            degrees[0] = u32::from(e.mem.u16(entry + 0x12));
                            tolerances[0] = quiet_word(e, entry + 4);
                            degrees[1] = u32::from(e.mem.u16(entry + 0x10));
                            tolerances[1] = quiet_word(e, entry);
                            tolerances[2] = quiet_word(e, entry + 8);
                            degrees[2] = u32::from(e.mem.u16(entry + 0x14));
                            let transforms = e.mem.u32(source + 0x28);
                            let track_count = e.mem.u32(this + 0x10);
                            typed_call!(FAMILY,0x00e3_10c0, crate::havok::vector_ops::hkasplinecompressedanimationctor::copies_the_transforms_of_a_track_into_three_vector_arrays(e, transforms, track_count as i32, frames_in_block, frame_offset, track, frame + POINT_ARRAYS, frame + POINT_ARRAYS + 12, frame + POINT_ARRAYS + 24));
                        } else {
                            degrees[0] = u32::from(e.mem.u16(entry + 0x16));
                            tolerances[0] = quiet_word(e, entry + 0xc);
                            let values = e.mem.u32(source + 0x34);
                            let track_count = e.mem.u32(this + 0x14);
                            typed_call!(FAMILY,0x00e3_1180, crate::havok::vector_ops::hkasplinecompressedanimationctor::copies_the_values_of_a_float_track(e, values, track_count as i32, frames_in_block, frame_offset, track, frame + POINT_ARRAYS));
                        }
                        let ctx = TrackContext {
                            frame,
                            this,
                            entry,
                            kind,
                            frames_in_block,
                        };
                        for lane in 0..lanes {
                            compress_lane(e, &ctx, lane, &degrees, &tolerances, &mut cursor);
                        }
                        for lane in (0..3).rev() {
                            release_array(e, frame + KNOT_ARRAYS + 12 * lane, 4);
                        }
                        for lane in (0..3).rev() {
                            release_array(e, frame + POINT_ARRAYS + 12 * lane, 16);
                        }
                        track = track.wrapping_add(1);
                        if track >= count {
                            break;
                        }
                    }
                }
            }
            frame_offset = frame_offset.wrapping_add(frames_in_block).wrapping_sub(1);
            e.call(ALIGN, &args![0x10u32, this + 0x74]);
            block = block.wrapping_add(1);
            if block >= e.mem.u32(this + 0x2c) as i32 {
                break;
            }
        }
    }
    report_compression(e, frame, this, source);
}
const ALIGN: u32 = 0x00e3_1850;
const KNOT_ARRAYS: u32 = 0xe8;
const POINT_ARRAYS: u32 = 0xc0;
struct TrackContext {
    frame: u32,
    this: u32,
    entry: u32,
    kind: u32,
    frames_in_block: i32,
}
fn compress_lane(
    e: &mut Engine,
    ctx: &TrackContext,
    lane: u32,
    degrees: &[u32; 3],
    tolerances: &[u32; 3],
    cursor: &mut u32,
) {
    let frame = ctx.frame;
    let this = ctx.this;
    let entry = ctx.entry;
    let lane_points = frame + POINT_ARRAYS + 12 * lane;
    typed_call!(
        FAMILY,
        0x00e3_1410,
        crate::havok::vector_ops::hkasplinecompressedanimationctor::averages_the_vectors(
            e,
            frame + AVERAGE_SLOT,
            lane_points
        )
    );
    typed_call!(
        FAMILY,
        0x00e3_1470,
        crate::havok::vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_minimum(
            e,
            frame + LOWEST_SLOT,
            lane_points
        )
    );
    typed_call!(
        FAMILY,
        0x00e3_14c0,
        crate::havok::vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_maximum(
            e,
            frame + HIGHEST_SLOT,
            lane_points
        )
    );
    let zero_word = e.mem.u32(ZERO_F32);
    let one_word = e.mem.u32(ONE_F32);
    if lane == 1 {
        let average = load_vec(e, frame + AVERAGE_SLOT);
        let squares = mul(average, average);
        let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        let zero: f32 = e.global(ZERO_F32);
        let half: f32 = e.global(HALF_F32);
        let three: f32 = e.global(THREE_F32);
        let scale = normalising_scale(sum, zero, half, three);
        store_vec(e, frame + AVERAGE_SLOT, mul([scale; 4], average));
    }

    let references = frame + REFERENCES;
    store_bits(e, references, [zero_word; 4]);
    store_bits(
        e,
        references + 0x10,
        [zero_word, zero_word, zero_word, one_word],
    );
    store_bits(
        e,
        references + 0x20,
        [one_word, one_word, one_word, zero_word],
    );
    let tolerance = tolerances[lane as usize];
    let mut descriptor = typed_call!(FAMILY,0x00e3_11f0, crate::havok::vector_ops::hkasplinecompressedanimationctor::flags_the_lanes_outside_the_bounds_or_the_reference(e, frame + AVERAGE_SLOT, frame + LOWEST_SLOT, frame + HIGHEST_SLOT, f32::from_bits(tolerance), references + 16 * lane));

    if ctx.kind == 1 && descriptor == 0 {
        descriptor = 1;
    }
    if ctx.kind == 0 && lane == 0 {
        let a = u32::from(e.mem.u8(entry + 0x19));
        let b = u32::from(e.mem.u8(entry + 0x18));
        let c = u32::from(e.mem.u8(entry + 0x1a));
        let packed = typed_call!(
            FAMILY,
            0x00e3_0f20,
            crate::havok::scalar::pack_three_indices(e, a, b, c)
        );
        let data = e.mem.u32(this + 0x74);
        e.mem
            .set_u8(data.wrapping_add(*cursor), packed.to_le_bytes()[0]);
        *cursor = cursor.wrapping_add(1);
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), descriptor);
    } else if ctx.kind == 0 {
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), descriptor);
    } else {
        let flags = u32::from(e.mem.u8(entry + 0x1b));
        let packed = typed_call!(
            FAMILY,
            0x00e3_0f40,
            crate::havok::scalar::pack_two_bits(e, descriptor, flags.to_le_bytes()[0])
        );
        let data = e.mem.u32(this + 0x74);
        e.mem
            .set_u8(data.wrapping_add(*cursor), packed.to_le_bytes()[0]);
    }
    *cursor = cursor.wrapping_add(1);

    let total = ctx.frames_in_block.wrapping_mul(3) as u32;
    let points = frame + FITTED_POINTS;
    init_array(e, points);
    allocate_chunk_array(e, frame + SIZE_SLOT, points, total, 16);
    let knots = frame + FITTED_KNOTS;
    init_array(e, knots);
    allocate_chunk_array(e, frame + SIZE_SLOT, knots, total.wrapping_add(2), 4);

    let animated = descriptor & 0xf0;
    if animated != 0 {
        fit_curve(e, ctx, lane, degrees[lane as usize], tolerance);
        let mut point_count = take_fit_counts(e, frame);
        if point_count > ctx.frames_in_block {
            fit_curve(e, ctx, lane, 1, tolerance);
            point_count = take_fit_counts(e, frame);
        }
        let knot_count = e.mem.u32(knots + 4) as i32;
        typed_call!(FAMILY,0x00e3_1ca0, crate::havok::sdk::hkasplinecompressedanimationctor::writes_the_header_and_the_quantised_knots(e, Ptr::new(this), point_count.wrapping_sub(1) as u32, knot_count.wrapping_sub(point_count).wrapping_sub(1) as u32, knots));
    }
    let point_count = e.mem.u32(points + 4);
    if lane == 1 {
        let kind_byte = u32::from(e.mem.u8(entry + 0x18));
        typed_call!(FAMILY,0x00e3_19e0, crate::havok::vector_ops::hkasplinecompressedanimationctor::normalises_and_writes_the_vectors_for_the_mask(e, Ptr::new(this), descriptor, kind_byte, frame + AVERAGE_SLOT, point_count.wrapping_sub(1) as i32, points));
    } else {
        if animated != 0 {
            let lowest = typed_call!(FAMILY,0x00e3_1470, crate::havok::vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_minimum(e, frame + LOWEST_COPY, points));
            let words = load_bits(e, lowest);
            store_bits(e, frame + LOWEST_SLOT, words);
            let highest = typed_call!(FAMILY,0x00e3_14c0, crate::havok::vector_ops::hkasplinecompressedanimationctor::takes_the_lane_wise_maximum(e, frame + HIGHEST_COPY, points));
            let words = load_bits(e, highest);
            store_bits(e, frame + HIGHEST_SLOT, words);
        }
        let wide = if ctx.kind == 0 {
            if lane == 0 {
                e.mem.u8(entry + 0x19)
            } else {
                e.mem.u8(entry + 0x1a)
            }
        } else {
            e.mem.u8(entry + 0x1b)
        };
        e.call(
            STORE_VECTOR,
            &args![
                this,
                u32::from(descriptor),
                u32::from(wide),
                frame + AVERAGE_SLOT,
                frame + LOWEST_SLOT,
                frame + HIGHEST_SLOT,
                point_count.wrapping_sub(1),
                points
            ],
        );
    }
    e.call(ALIGN, &args![4u32, this + 0x74]);
    release_array(e, knots, 4);
    release_array(e, points, 16);
}
fn init_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn push_back_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn quiet_word(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn report_compression(e: &mut Engine, frame: u32, this: u32, source: u32) {
    let stream = frame + STREAM;
    let buffer = frame + MESSAGE_BUFFER;
    let logger = e.mem.u32(LOGGER);
    e.vcall(logger, 0x1c, &args![LOG_CATEGORY_ID, TEXT_COMPRESSION]);

    e.call(STREAM_INIT, &args![stream, buffer, MESSAGE_SIZE]);
    let blocks = e.mem.u32(this + 0x2c);
    let text = e.call(STREAM_TEXT, &args![stream, TEXT_BLOCKS]).u32();
    e.call(STREAM_INT, &args![text, blocks]);
    log_message(e, buffer, 0x16e);
    e.call(STREAM_DROP, &args![stream]);

    e.call(STREAM_INIT, &args![stream, buffer, MESSAGE_SIZE]);
    let largest = e.vcall(this, SLOT_LARGEST_BLOCK, &args![]).u32();
    let text = e.call(STREAM_TEXT, &args![stream, TEXT_LARGEST]).u32();
    let text = e.call(STREAM_INT, &args![text, largest]).u32();
    e.call(STREAM_TEXT, &args![text, TEXT_BYTES]);
    log_message(e, buffer, 0x16f);
    e.call(STREAM_DROP, &args![stream]);

    let original = e
        .mem
        .u32(source + 0x2c)
        .wrapping_mul(16)
        .wrapping_add(e.mem.u32(source + 0x38))
        .wrapping_mul(4);
    e.call(STREAM_INIT, &args![stream, buffer, MESSAGE_SIZE]);
    let compressed = typed_call!(
        FAMILY,
        0x00e3_3330,
        crate::havok::scalar::compressed_storage_size(e, Ptr::new(this))
    );
    let text = e.call(STREAM_TEXT, &args![stream, TEXT_ORIGINAL]).u32();
    let text = e.call(STREAM_UNSIGNED, &args![text, original]).u32();
    let text = e.call(STREAM_TEXT, &args![text, TEXT_COMPRESSED]).u32();
    let text = e.call(STREAM_INT, &args![text, compressed]).u32();
    e.call(STREAM_TEXT, &args![text, TEXT_BYTES]);
    log_message(e, buffer, 0x174);
    e.call(STREAM_DROP, &args![stream]);

    e.call(STREAM_INIT, &args![stream, buffer, MESSAGE_SIZE]);
    let mut numerator = f64::from(original as i32);
    if (original as i32) < 0 {
        numerator += f64::from(e.mem.f32(TWO_POW_32_F32));
    }
    let numerator = crate::native::to_float(numerator);
    let compressed = typed_call!(
        FAMILY,
        0x00e3_3330,
        crate::havok::scalar::compressed_storage_size(e, Ptr::new(this))
    );
    let ratio = crate::native::to_float(f64::from(numerator) / f64::from(compressed as i32));
    let text = e.call(STREAM_TEXT, &args![stream, TEXT_RATIO]).u32();
    let text = e.call(STREAM_FLOAT, &args![text, x87_quiet(ratio)]).u32();
    e.call(STREAM_TEXT, &args![text, TEXT_RATIO_END]);
    log_message(e, buffer, 0x175);
    e.call(STREAM_DROP, &args![stream]);

    let logger = e.mem.u32(LOGGER);
    e.vcall(logger, 0x20, &args![]);
}
fn reserve_for(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                target,
                element_size as i32
            )
        );
    }
}
const AVERAGE_SLOT: u32 = 0x90;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const FITTED_KNOTS: u32 = 0x40;
const FITTED_POINTS: u32 = 0x20;
const HIGHEST_COPY: u32 = 0x180;
const HIGHEST_SLOT: u32 = 0xb0;
const LOGGER: u32 = 0x0126_8360;
const LOG_CATEGORY_ID: u32 = 0x3611_8e94;
const LOWEST_COPY: u32 = 0x170;
const LOWEST_SLOT: u32 = 0xa0;
const MESSAGE_BUFFER: u32 = 0x190;
const MESSAGE_SIZE: u32 = 0x200;
const NOT_OWNED: u32 = 0x8000_0000;
const ONE_F32: u32 = 0x0101_2068;
const REFERENCES: u32 = 0x140;
const SIZE_SLOT: u32 = 0x54;
const SLOT_LARGEST_BLOCK: u32 = 0x2c;
const STORE_VECTOR: u32 = 0x00e3_1b20;
const STREAM: u32 = 0x5c;
const STREAM_DROP: u32 = 0x00cc_00e0;
const STREAM_FLOAT: u32 = 0x00cc_0320;
const STREAM_INIT: u32 = 0x00cb_1600;
const STREAM_INT: u32 = 0x00cc_0280;
const STREAM_TEXT: u32 = 0x00cc_01c0;
const STREAM_UNSIGNED: u32 = 0x00cc_02d0;
const TEXT_BLOCKS: u32 = 0x010e_b4b4;
const TEXT_BYTES: u32 = 0x010e_b468;
const TEXT_COMPRESSED: u32 = 0x010e_b428;
const TEXT_COMPRESSION: u32 = 0x010e_b4c8;
const TEXT_LARGEST: u32 = 0x010e_b444;
const TEXT_ORIGINAL: u32 = 0x010e_b418;
const TEXT_RATIO: u32 = 0x010e_b400;
const TEXT_RATIO_END: u32 = 0x010e_b414;
const TWO_POW_32_F32: u32 = 0x0109_9378;
fn allocate_chunk_array(e: &mut Engine, slot: u32, array: u32, count: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    if count == 0 {
        return;
    }
    e.mem.set_u32(slot, count.wrapping_mul(element_size));
    let data = e.vcall(allocator, 0xc, &args![slot]).u32();
    let given = e.mem.u32(slot) as i32;
    let capacity = given / element_size as i32;
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, capacity as u32);
    e.mem.set_u32(
        array + 8,
        if capacity == 0 {
            NOT_OWNED
        } else {
            capacity as u32
        },
    );
}
fn fit_curve(e: &mut Engine, ctx: &TrackContext, lane: u32, degree: u32, tolerance: u32) {
    let frame = ctx.frame;
    let knots = e.mem.u32(frame + KNOT_ARRAYS + 12 * lane);
    let points = e.mem.u32(frame + POINT_ARRAYS + 12 * lane);
    let fitted_knots = e.mem.u32(frame + FITTED_KNOTS);
    let fitted_points = e.mem.u32(frame + FITTED_POINTS);
    e.call(
        FIT_CURVE,
        &args![
            ctx.frames_in_block as u32,
            knots,
            points,
            degree,
            tolerance,
            frame + KNOT_COUNT_SLOT,
            fitted_knots,
            frame + POINT_COUNT_SLOT,
            fitted_points
        ],
    );
}
fn log_message(e: &mut Engine, buffer: u32, line: u32) {
    let logger = e.mem.u32(LOGGER);
    e.vcall(
        logger,
        0xc,
        &args![0u32, 0xffff_ffffu32, buffer, TEXT_SOURCE_PATH, line],
    );
}
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn take_fit_counts(e: &mut Engine, frame: u32) -> i32 {
    let knot_count = e.mem.u32(frame + KNOT_COUNT_SLOT) as i32;
    reserve_for(e, frame + FITTED_KNOTS, knot_count, 4);
    e.mem.set_u32(frame + FITTED_KNOTS + 4, knot_count as u32);
    let point_count = e.mem.u32(frame + POINT_COUNT_SLOT) as i32;
    reserve_for(e, frame + FITTED_POINTS, point_count, 16);
    e.mem.set_u32(frame + FITTED_POINTS + 4, point_count as u32);
    point_count
}
const FIT_CURVE: u32 = 0x00e5_8740;
const KNOT_COUNT_SLOT: u32 = 0x74;
const POINT_COUNT_SLOT: u32 = 0x78;
const TEXT_SOURCE_PATH: u32 = 0x010e_b470;
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}
// Typed from 00e310c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn copies_the_transforms_of_a_track_into_three_vector_arrays(
    e: &mut Engine,
    transforms: u32,
    tracks: i32,
    frames: i32,
    first_frame: i32,
    track: i32,
    translations: u32,
    rotations: u32,
    scales: u32,
) {
    if frames <= 0 {
        return;
    }
    let zero = e.mem.u32(ZERO_F32);
    let stride = (tracks as u32).wrapping_mul(0x30);
    let first = (tracks.wrapping_mul(first_frame).wrapping_add(track) as u32).wrapping_mul(0x30);
    let mut element = transforms.wrapping_add(first);
    for frame in 0..frames as u32 {
        let at = frame.wrapping_mul(16);
        let translation = [
            e.mem.u32(element),
            e.mem.u32(element.wrapping_add(4)),
            e.mem.u32(element.wrapping_add(8)),
            zero,
        ];
        let out = e.mem.u32(translations);
        store_bits(e, out.wrapping_add(at), translation);
        let rotation = load_bits(e, element.wrapping_add(0x10));
        let out = e.mem.u32(rotations);
        store_bits(e, out.wrapping_add(at), rotation);
        let scale = [
            e.mem.u32(element.wrapping_add(0x20)),
            e.mem.u32(element.wrapping_add(0x24)),
            e.mem.u32(element.wrapping_add(0x28)),
            zero,
        ];
        let out = e.mem.u32(scales);
        store_bits(e, out.wrapping_add(at), scale);
        element = element.wrapping_add(stride);
    }
}

// Typed from 00e31180
pub fn copies_the_values_of_a_float_track(
    e: &mut Engine,
    values: u32,
    tracks: i32,
    frames: i32,
    first_frame: i32,
    track: i32,
    out: u32,
) {
    if frames <= 0 {
        return;
    }
    let zero = e.mem.u32(ZERO_F32);
    let stride = (tracks as u32).wrapping_mul(4);
    let first = (tracks.wrapping_mul(first_frame).wrapping_add(track) as u32).wrapping_mul(4);
    let mut at = values.wrapping_add(first);
    for frame in 0..frames as u32 {
        let value = e.mem.u32(at);
        let data = e.mem.u32(out);
        store_bits(
            e,
            data.wrapping_add(frame.wrapping_mul(16)),
            [value, zero, zero, zero],
        );
        at = at.wrapping_add(stride);
    }
}

// Typed from 00e311f0
pub fn flags_the_lanes_outside_the_bounds_or_the_reference(
    e: &mut Engine,
    value: u32,
    low: u32,
    high: u32,
    tolerance: f32,
    reference: u32,
) -> u8 {
    let mut found = 0u8;
    for lane in 0..4u32 {
        let at = 4 * lane;
        let v = e.mem.f32(value + at);
        let outside = !distance(v, e.mem.f32(low + at))
            .partial_cmp(&tolerance)
            .is_some_and(|order| order.is_le())
            || !distance(v, e.mem.f32(high + at))
                .partial_cmp(&tolerance)
                .is_some_and(|order| order.is_le());
        if outside {
            found |= 0x10 << lane;
        } else if !distance(v, e.mem.f32(reference + at))
            .partial_cmp(&tolerance)
            .is_some_and(|order| order.is_le())
        {
            found |= 1 << lane;
        }
    }
    found
}

// Typed from 00e31410
pub fn averages_the_vectors(e: &mut Engine, out: u32, array: u32) -> u32 {
    let size = e.mem.u32(array + 4) as i32;
    store_vec(e, out, [0.0; 4]);
    if size > 0 {
        let data = e.mem.u32(array);
        let mut sum = [0.0f32; 4];
        for i in 0..size as u32 {
            sum = add_lanes(load_vec(e, data.wrapping_add(i.wrapping_mul(16))), sum);
        }
        store_vec(e, out, sum);
    }
    let reciprocal = crate::native::to_float(1.0f64 / f64::from(size));
    let sum = load_vec(e, out);
    store_vec(e, out, mul([reciprocal; 4], sum));
    out
}

// Typed from 00e31470
pub fn takes_the_lane_wise_minimum(e: &mut Engine, out: u32, array: u32) -> u32 {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4) as i32;
    for lane in 0..4u32 {
        let word = e.mem.u32(data.wrapping_add(4 * lane));
        e.mem.set_u32(out + 4 * lane, word);
    }
    if size > 1 {
        let mut lowest = load_vec(e, out);
        for i in 1..size as u32 {
            lowest = zip_with(
                lowest,
                load_vec(e, data.wrapping_add(i.wrapping_mul(16))),
                minps,
            );
        }
        store_vec(e, out, lowest);
    }
    out
}

// Typed from 00e314c0
pub fn takes_the_lane_wise_maximum(e: &mut Engine, out: u32, array: u32) -> u32 {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4) as i32;
    for lane in 0..4u32 {
        let word = e.mem.u32(data.wrapping_add(4 * lane));
        e.mem.set_u32(out + 4 * lane, word);
    }
    if size > 1 {
        let mut highest = load_vec(e, out);
        for i in 1..size as u32 {
            highest = zip_with(
                highest,
                load_vec(e, data.wrapping_add(i.wrapping_mul(16))),
                maxps,
            );
        }
        store_vec(e, out, highest);
    }
    out
}

// Typed from 00e319e0
pub fn normalises_and_writes_the_vectors_for_the_mask(
    e: &mut Engine,
    this: Ptr,
    mask: u8,
    kind: u32,
    single: u32,
    last: i32,
    vectors: u32,
) {
    let this = this.addr();
    let array = this + 0x74;
    e.with_stack(0x10, |e, local| {
        let local = local.addr();
        if mask & 0xf0 != 0 {
            e.call(ALIGN_FOR_KIND, &args![kind, array]);
            let size = e.mem.u32(ELEMENT_SIZES + 4 * kind);
            if last >= 0 {
                for index in 0..=last as u32 {
                    let data = e.mem.u32(vectors);
                    let words = load_bits(e, data.wrapping_add(index.wrapping_mul(16)));
                    store_bits(e, local, words);
                    typed_call!(
                        FAMILY,
                        0x0056_11c0,
                        crate::havok::maths::normalize(e, Ptr::new(local))
                    );
                    e.call(PAD_ZEROS, &args![size, array]);
                    let destination = e
                        .mem
                        .u32(this + 0x78)
                        .wrapping_sub(size)
                        .wrapping_add(e.mem.u32(array));
                    typed_call!(
                        FAMILY,
                        0x00e3_0f50,
                        crate::havok::sdk::support_113_calls_the_table_entry::calls_the_table_entry(
                            e,
                            kind,
                            local,
                            destination
                        )
                    );
                }
            }
        } else if mask & 0xf != 0 {
            e.call(ALIGN_FOR_KIND, &args![kind, array]);
            let words = load_bits(e, single);
            let size = e.mem.u32(ELEMENT_SIZES + 4 * kind);
            store_bits(e, local, words);
            typed_call!(
                FAMILY,
                0x0056_11c0,
                crate::havok::maths::normalize(e, Ptr::new(local))
            );
            e.call(PAD_ZEROS, &args![size, array]);
            let destination = e
                .mem
                .u32(this + 0x78)
                .wrapping_sub(size)
                .wrapping_add(e.mem.u32(array));
            typed_call!(
                FAMILY,
                0x00e3_0f50,
                crate::havok::sdk::support_113_calls_the_table_entry::calls_the_table_entry(
                    e,
                    kind,
                    local,
                    destination
                )
            );
        }
    });
}

// Typed from 00e31d50
pub fn hka_spline_compressed_animation_initialize(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    params: u32,
    settings: u32,
) {
    let this = this.addr();
    e.with_stack(FRAME_SIZE, |e, frame| {
        initialize_in_frame(e, frame.addr(), this, source, params, settings);
    });
}
