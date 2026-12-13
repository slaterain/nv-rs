use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let mut result = f64::from(value as i32);
    if (value as i32) < 0 {
        result += f64::from(e.global::<f32>(UNSIGNED_BIAS));
    }
    result
}
fn fistp_truncate_low(value: f64) -> u32 {
    u32::from_le_bytes(
        engine_core::x87::fistp_chop64(value).to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}
const UNSIGNED_BIAS: u32 = 0x0109_9378;
const BLOCK_DECODE: u32 = 0x00e5_1a60;
const EXPAND_REAL: u32 = 0x00e5_1660;
const ROW_PASS: u32 = 0x00e5_1140;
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
// Typed from 00e2f7c0
pub fn hka_animation_get_frame_and_delta(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    frame_out: u32,
    delta_out: u32,
) {
    let frames = e.vcall(this.addr(), 0x20, &args![]).u32();
    let duration = e.mem.f32(this.addr() + 0xc);
    let quotient = f64::from(x87_quiet(time)) / f64::from(x87_quiet(duration));
    let last = frames.wrapping_sub(1);
    let scaled = fild_unsigned(e, last) * quotient;
    let position = f64::from(crate::native::to_float(scaled));
    let frame = fistp_truncate_low(position);
    e.mem.set_u32(frame_out, frame);
    let limit = frames.wrapping_sub(2);
    if frame > limit {
        e.mem.set_u32(frame_out, limit);
        e.mem.set_f32(delta_out, 1.0);
    } else {
        let delta = crate::native::to_float(position - fild_unsigned(e, frame));
        e.mem.set_f32(delta_out, delta);
    }
}

// Typed from 00e2f910
pub fn the_cache_block_is_released_through_the_cache_objects_slots(
    e: &mut Engine,
    animation: u32,
    frame: u32,
    holder: u32,
    count: u32,
) -> u32 {
    let key = e.vcall(animation, 0x40, &args![frame]).u32();
    let bytes = e
        .mem
        .u32(animation + 0x2c)
        .wrapping_mul(count)
        .wrapping_mul(4);
    let cache = e.mem.u32(holder);
    e.vcall(cache, 0x2c, &args![]);
    let cache = e.mem.u32(holder);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), count);
        e.vcall(cache, 0x1c, &args![slot, key, bytes]);
    });
    let cache = e.mem.u32(holder);
    e.vcall(cache, 0x30, &args![]).u32()
}

// Typed from 00e2fa60
pub fn a_block_is_described_by_its_aligned_address_misalignment_and_rounded_size(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    out: u32,
) {
    let t = this.addr();
    let data = e.mem.u32(t + 0x64);
    let table = e.mem.u32(t + 0x54).wrapping_add(data);
    let entry = table.wrapping_add(index.wrapping_mul(4));
    let address = e
        .mem
        .u32(t + 0x5c)
        .wrapping_add(data)
        .wrapping_add(e.mem.u32(entry));
    let misalignment = (address.to_le_bytes()[0]) & 0xf;
    e.mem.set_u32(out, address & 0xffff_fff0);
    e.mem.set_u8(out + 8, misalignment);
    let last = e.mem.u32(t + 0x58).wrapping_sub(1);
    if index == last {
        let size = e.mem.u32(t + 0x60).wrapping_sub(e.mem.u32(entry));
        e.mem.set_u32(out + 4, size);
    } else {
        let size = e.mem.u32(entry + 4).wrapping_sub(e.mem.u32(entry));
        e.mem.set_u32(out + 4, size);
    }
    let size = e.mem.u32(out + 4);
    e.mem.set_u32(
        out + 4,
        u32::from(misalignment).wrapping_add(size).wrapping_add(0xf) & 0xffff_fff0,
    );
}

// Typed from 00e300b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn decompress(
    e: &mut Engine,
    dest: u32,
    count: u32,
    block_size: u32,
    word: u32,
    minimums: u32,
    ranges: u32,
    widths: u32,
    stream: u32,
) {
    e.with_stack(0x30, |e, frame| {
        // The exe's frame: the two width bytes (`E - 0x18`), the float copies of the minimum
        // (`E - 0x10`) and the range (`E - 0x14`), and the parameter block (`E - 0xc`, `E - 8`).
        let f = frame.addr();
        let bytes = f + 0x18;
        let minimum_slot = f + 0x20;
        let range_slot = f + 0x1c;
        let parameters = f + 0x24;
        e.mem.set_u8(bytes, (word >> 8).to_le_bytes()[0]);
        e.mem.set_u8(bytes + 1, word.to_le_bytes()[0]);
        let size = typed_call!(
            FAMILY,
            0x00e5_1da0,
            crate::havok::scalar::hk_calc_quantized_size(e, block_size as i32, Ptr::new(bytes))
        ) as u32;
        let scratch = reserve(e, size);
        let mut stream = stream;
        let mut row_at = dest;
        let mut row: u32 = 0;
        while row < count {
            let minimum = x87_quiet_bits(e.mem.u32(minimums.wrapping_add(row.wrapping_mul(4))));
            e.mem.set_u32(minimum_slot, minimum);
            let range = x87_quiet_bits(e.mem.u32(ranges.wrapping_add(row.wrapping_mul(4))));
            e.mem.set_u32(range_slot, range);
            if widths != 0 {
                let width = e.mem.u8(widths.wrapping_add(row));
                e.mem.set_u8(bytes, width);
            } else {
                e.mem.set_u8(bytes, (word >> 8).to_le_bytes()[0]);
            }
            let step = typed_call!(
                FAMILY,
                0x00e5_1da0,
                crate::havok::scalar::hk_calc_quantized_size(e, block_size as i32, Ptr::new(bytes))
            ) as u32;
            let width = u32::from(e.mem.u8(bytes));
            let unit = 1u32 << (width & 31);
            e.mem.set_u32(parameters, width);
            let negated = -f64::from(f32::from_bits(minimum));
            let value = (negated * f64::from(unit as i32)) / f64::from(f32::from_bits(range));
            let mut quantised = fistp_truncate_low(value);
            e.mem.set_u32(parameters + 4, quantised);
            if quantised == unit {
                quantised = quantised.wrapping_sub(1);
                e.mem.set_u32(parameters + 4, quantised);
            }
            let used = e
                .call(BLOCK_DECODE, &args![stream, parameters, scratch, step])
                .u32();
            stream = stream.wrapping_add(used);
            e.call(EXPAND_REAL, &args![scratch, bytes, row_at, block_size]);
            e.call(ROW_PASS, &args![row_at, block_size]);
            row = row.wrapping_add(1);
            row_at = row_at.wrapping_add(block_size.wrapping_mul(4));
        }
        release(e, scratch);
    });
}
