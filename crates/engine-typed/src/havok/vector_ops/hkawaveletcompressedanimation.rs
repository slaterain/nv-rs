use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CALC_DYNAMIC_STATS: u32 = 0x00e4_e610;
const LABEL_DECOMPRESS_CHUNK: u32 = 0x010e_b324;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_RECOMPOSE_CHUNK: u32 = 0x010e_b310;
const LABEL_SAMPLE_CHUNK: u32 = 0x010e_b344;
const LABEL_STATIC: u32 = 0x010e_b338;
const RECOMPOSE: u32 = 0x00e4_f640;
const SAMPLE_CHUNKS_FRAME_SIZE: u32 = 0x7c;
fn cell(table: u32, row: u32, block_size: u32, column: u32) -> u32 {
    table.wrapping_add(
        row.wrapping_mul(block_size)
            .wrapping_add(column)
            .wrapping_mul(4),
    )
}
fn decompress_block(e: &mut Engine, table: u32, anim: u32, data: u32, count: u32, stream: u32) {
    let block_size = e.mem.u32(anim + 0x2c);
    let word = (u32::from(e.mem.u8(anim + 0x30)) << 8) | u32::from(e.mem.u8(anim + 0x31));
    let minimums = e.mem.u32(anim + 0x38).wrapping_add(data);
    let ranges = e.mem.u32(anim + 0x3c).wrapping_add(data);
    let widths = e.mem.u32(anim + 0x40).wrapping_add(data);
    e.call(
        DECOMPRESS,
        &args![table, count, block_size, word, minimums, ranges, widths, stream],
    );
}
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
const DECOMPRESS: u32 = 0x00e3_00b0;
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
// Typed from 00e30200
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn sample_partial_with_data_chunks(
    e: &mut Engine,
    frame: u32,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    chunks: u32,
    chunk_count: u32,
) {
    // The exe's frame (`SUB ESP,0x6c` and four pushes) holds the statistics block at +0x24
    // (00e302d0) and the analysis block at +0x5c (00e30544).
    e.with_stack(SAMPLE_CHUNKS_FRAME_SIZE, |e, locals| {
        let locals = locals.addr();
        let anim = e
            .mem
            .u32(chunks)
            .wrapping_add(u32::from(e.mem.u8(chunks + 8)));
        profile_start_record(e, LABEL_SAMPLE_CHUNK, LABEL_STATIC);
        let data = e
            .mem
            .u32(chunks + 0xc)
            .wrapping_add(u32::from(e.mem.u8(chunks + 0x14)));
        let mut count = e.mem.u32(anim + 0x34);
        let static_values = e.mem.u32(anim + 0x48).wrapping_add(data);
        let anim_tracks = e.mem.u32(anim + 0x10);
        let words = e.mem.u32(anim + 0x44).wrapping_add(data);
        if transform_count != anim_tracks || float_count != e.mem.u32(anim + 0x14) {
            let float_words = words.wrapping_add(anim_tracks.wrapping_mul(2));
            let stats = locals + 0x24;
            let sum = if float_count == 0 {
                e.call(
                    CALC_DYNAMIC_STATS,
                    &args![words, float_words, transform_count, 0u32, stats],
                );
                e.mem
                    .u32(stats + 0x20)
                    .wrapping_add(e.mem.u32(stats + 0x24))
            } else {
                e.call(
                    CALC_DYNAMIC_STATS,
                    &args![words, float_words, anim_tracks, float_count, stats],
                );
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x28))
                    .wrapping_add(e.mem.u32(stats + 0x20))
            };
            count = sum.wrapping_add(e.mem.u32(stats + 0x1c));
        }
        profile_record(e, LABEL_DECOMPRESS_CHUNK);
        let block_size = e.mem.u32(anim + 0x2c);
        let rest = crate::native::to_float(1.0 - f64::from(time));
        let table = reserve(e, block_size.wrapping_mul(count).wrapping_mul(4));
        let result = reserve(e, count.wrapping_mul(4));
        let first_stream =
            u32::from(e.mem.u8(chunks + 0x20)).wrapping_add(e.mem.u32(chunks + 0x18));
        decompress_block(e, table, anim, data, count, first_stream);
        let block_size = e.mem.u32(anim + 0x2c);
        if block_size == 0 {
            panic!("integer divide fault at 0x00e30404");
        }
        let column = frame % block_size;
        if chunk_count == 3 {
            for row in 0..count {
                let low = f64::from(e.mem.f32(cell(table, row, block_size, column)));
                let high = f64::from(e.mem.f32(cell(table, row, block_size, column) + 4));
                let value = crate::native::to_float(high * f64::from(time) + low * f64::from(rest));
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
            }
        } else {
            for row in 0..count {
                let low = f64::from(e.mem.f32(cell(table, row, block_size, column)));
                let value = crate::native::to_float(low * f64::from(rest));
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
            }
            let second_stream =
                u32::from(e.mem.u8(chunks + 0x2c)).wrapping_add(e.mem.u32(chunks + 0x24));
            decompress_block(e, table, anim, data, count, second_stream);
            let block_size = e.mem.u32(anim + 0x2c);
            for row in 0..count {
                let high = f64::from(e.mem.f32(cell(table, row, block_size, 0)));
                let at = result.wrapping_add(row.wrapping_mul(4));
                let value =
                    crate::native::to_float(high * f64::from(time) + f64::from(e.mem.f32(at)));
                e.mem.set_f32(at, value);
            }
        }
        profile_record(e, LABEL_RECOMPOSE_CHUNK);
        let analysis = locals + 0x5c;
        e.mem.set_u32(analysis, transform_count);
        e.mem.set_u32(analysis + 4, float_count);
        e.mem.set_u32(analysis + 8, words);
        let tracks = e.mem.u32(anim + 0x10);
        e.mem
            .set_u32(analysis + 0xc, words.wrapping_add(tracks.wrapping_mul(2)));
        e.mem.set_u32(analysis + 0x10, static_values);
        let static_count = e.mem.u32(anim + 0x4c);
        e.mem.set_u32(
            analysis + 0x14,
            static_values.wrapping_add(static_count.wrapping_mul(4)),
        );
        e.mem.set_u32(analysis + 0x18, result);
        let float_static = e.mem.u32(anim + 0x50);
        e.mem.set_u32(
            analysis + 0x1c,
            result.wrapping_add(float_static.wrapping_mul(4)),
        );
        e.call(RECOMPOSE, &args![analysis, transforms, floats]);
        release(e, result);
        release(e, table);
        profile_record(e, LABEL_END);
    })
}
