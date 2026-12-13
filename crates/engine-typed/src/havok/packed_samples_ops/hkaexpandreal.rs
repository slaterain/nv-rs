use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ROUNDING_OFFSET: u32 = 0x0101_1588;
const SCALE_BY_WIDTH: u32 = 0x010e_c880;
const TABLES_READY: u32 = 0x0126_ef84;
fn expand_value(e: &Engine, header: u32, scale: f64, half: f64, raw: i32) -> u32 {
    let widened = rounded(f64::from(raw) + half);
    let scaled = rounded(widened * scale);

    let offset = e.mem.u32(header + 8);
    store_float(rounded(super::combine(scaled, offset, |a, b| a + b)))
}
fn read_word(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at)) | (u32::from(e.mem.u8(at.wrapping_add(1))) << 8)
}
// Typed from 00e51660
pub fn hk_expand_real(e: &mut Engine, stream: Ptr, header: Ptr, out: Ptr, total: u32) {
    let head = header.addr();
    let out = out.addr();
    let mut source = stream.addr();
    let raw_count = u32::from(e.mem.u8(head + 1));
    for index in 0..raw_count {
        let word = read_word(e, source) | (read_word(e, source.wrapping_add(2)) << 16);
        source = source.wrapping_add(4);
        e.mem
            .set_u32(out.wrapping_add(4 * index), super::quiet(word));
    }
    if e.mem.u8(TABLES_READY) == 0 {
        typed_call!(
            FAMILY,
            0x00e6_3c60,
            crate::havok::geometry_ops::hkaprocessflyingcolors::hka_process_flying_colors(
                e,
                Ptr::new(TABLES_READY)
            )
        );
        if e.mem.u8(TABLES_READY) == 0 {
            return;
        }
    }
    let width = u32::from(e.mem.u8(head));
    let raw_count = u32::from(e.mem.u8(head + 1));
    let values = out.wrapping_add(raw_count * 4);
    let remaining = total.wrapping_sub(raw_count);
    // `FLD dword` of the table entry, `FMUL dword ptr [header + 4]` (a memory operand).
    let scale_bits = store_float(rounded(super::combine(
        f64::from(e.mem.f32(SCALE_BY_WIDTH.wrapping_add(width * 4))),
        e.mem.u32(head + 4),
        |a, b| a * b,
    )));
    let scale = f64::from(f32::from_bits(scale_bits));
    let half = e.mem.f64(ROUNDING_OFFSET);
    if width == 8 {
        for index in 0..remaining {
            let raw = i32::from(e.mem.u8(source));
            source = source.wrapping_add(1);
            let value = expand_value(e, head, scale, half, raw);
            e.mem.set_u32(values.wrapping_add(4 * index), value);
        }
    } else if width == 0x10 {
        for index in 0..remaining {
            let raw = read_word(e, source) as i32;
            source = source.wrapping_add(2);
            let value = expand_value(e, head, scale, half, raw);
            e.mem.set_u32(values.wrapping_add(4 * index), value);
        }
    } else {
        // Nothing is read or written when there is nothing to expand.
        if remaining == 0 {
            return;
        }
        assert!(
            width != 0,
            "hkExpandReal (00e51660): a bit width of 0 never ends in the exe"
        );
        let mask = 1u32.wrapping_shl(width).wrapping_sub(1) & 0xffff;
        let mut bits = 0u32;
        let mut available = 0i32;
        let mut index = 0u32;
        loop {
            while available >= width as i32 {
                // The exe counts the values past `remaining` too (they are not written).
                if index < remaining {
                    let value = expand_value(e, head, scale, half, (bits & mask) as i32);
                    e.mem.set_u32(values.wrapping_add(4 * index), value);
                }
                bits = bits.wrapping_shr(width);
                available -= width as i32;
                index = index.wrapping_add(1);
            }
            bits |= read_word(e, source).wrapping_shl(available as u32);
            source = source.wrapping_add(2);
            available += 16;
            if index >= remaining {
                return;
            }
        }
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
