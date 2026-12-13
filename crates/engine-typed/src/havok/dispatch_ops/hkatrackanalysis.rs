use engine_core::prelude::*;
const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const ONE_F32: u32 = 0x0101_2068;
const TWO_F32: u32 = 0x010e_c620;
const X87_SQRT: u32 = 0x00ec_6040;
fn take_float(e: &mut Engine, cursor: &mut u32) -> u32 {
    let bits = x87_quiet_bits(e.mem.u32(*cursor));
    *cursor = cursor.wrapping_add(4);
    bits
}
// Typed from 00e4f640
pub fn track_analysis_recompose(e: &mut Engine, analysis: Ptr, transforms: u32, floats: u32) {
    let analysis = analysis.addr();
    let track_count = e.mem.u32(analysis);
    let float_count = e.mem.u32(analysis + 4);
    let masks = e.mem.u32(analysis + 8);
    let float_masks = e.mem.u32(analysis + 0xc);
    let mut clear_cursor = e.mem.u32(analysis + 0x10);
    let mut set_cursor = e.mem.u32(analysis + 0x18);
    let mut nonzero_cursor = e.mem.u32(analysis + 0x14);
    let mut zero_cursor = e.mem.u32(analysis + 0x1c);

    for track in 0..track_count {
        let word = u32::from(e.mem.u16(masks.wrapping_add(track.wrapping_mul(2))));
        let flags = word >> 6;
        let out = transforms.wrapping_add(track.wrapping_mul(0x30));

        if word & 3 == 2 {
            for lane in 0..4 {
                e.mem.set_u32(out + lane * 4, 0);
            }
        } else {
            for (lane, bit) in [(0u32, 4u32), (1, 2), (2, 1)] {
                let cursor = if flags & bit != 0 {
                    &mut set_cursor
                } else {
                    &mut clear_cursor
                };
                let bits = take_float(e, cursor);
                e.mem.set_u32(out + lane * 4, bits);
            }
        }

        if word & 0xc == 8 {
            for lane in 0..4 {
                let bits = e.mem.u32(IDENTITY_ROTATION + lane * 4);
                e.mem.set_u32(out + 0x10 + lane * 4, bits);
            }
        } else {
            for (lane, bit) in [(0u32, 0x40u32), (1, 0x20), (2, 0x10), (3, 0x8)] {
                let cursor = if flags & bit != 0 {
                    &mut set_cursor
                } else {
                    &mut clear_cursor
                };
                let bits = take_float(e, cursor);
                e.mem.set_u32(out + 0x10 + lane * 4, bits);
            }
            let w = e.mem.f32(out + 0x1c);
            if w.abs() == e.mem.f32(TWO_F32) {
                let x = f64::from(e.mem.f32(out + 0x10));
                let y = f64::from(e.mem.f32(out + 0x14));
                let z = f64::from(e.mem.f32(out + 0x18));
                let squared = crate::native::to_float(x * x + y * y + z * z);
                let remainder = if squared > 1.0 {
                    0.0
                } else {
                    1.0 - f64::from(squared)
                };
                let root = crate::native::to_float(
                    e.call(
                        X87_SQRT,
                        &args![f64::from(crate::native::to_float(remainder))],
                    )
                    .f64(),
                );
                let rebuilt = if w > 0.0 { root } else { -root };
                e.mem.set_f32(out + 0x1c, rebuilt);
            }
        }

        if word & 0x30 == 0x20 {
            let one = e.mem.u32(ONE_F32);
            for lane in 0..4 {
                e.mem.set_u32(out + 0x20 + lane * 4, one);
            }
        } else {
            for (lane, bit) in [(0u32, 0x200u32), (1, 0x100), (2, 0x80)] {
                let cursor = if flags & bit != 0 {
                    &mut set_cursor
                } else {
                    &mut clear_cursor
                };
                let bits = take_float(e, cursor);
                e.mem.set_u32(out + 0x20 + lane * 4, bits);
            }
        }
    }

    for index in 0..float_count {
        let mask = e.mem.u16(float_masks.wrapping_add(index.wrapping_mul(2)));
        let cursor = if mask == 0 {
            &mut zero_cursor
        } else {
            &mut nonzero_cursor
        };
        let bits = take_float(e, cursor);
        e.mem
            .set_u32(floats.wrapping_add(index.wrapping_mul(4)), bits);
    }
}
