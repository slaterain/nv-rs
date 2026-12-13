use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn movaps(e: &Engine, at: u32) -> Xmm {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn store_xmm(e: &mut Engine, at: u32, v: Xmm) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
fn subps(a: Xmm, b: Xmm) -> Xmm {
    engine_core::sse::subps(a, b)
}
type Xmm = [f32; 4];
const BUILD_CHAIN_ROWS: u32 = 0x00df_19e0;
const OUTPUT_BIAS: u32 = 0x010c_9300;
// Typed from 00df11a0
pub fn the_forward_pass_alternates_the_apply_helper_with_the_row_subtraction(
    e: &mut Engine,
    context: Ptr,
    out: Ptr,
) {
    e.with_stack(0x40, |e, frame| {
        let temp = frame.addr().wrapping_add(0x20);
        let ctx = context.addr();
        store_xmm(e, out.addr(), [0.0; 4]);
        store_xmm(e, out.addr().wrapping_add(0x10), [0.0; 4]);
        if e.mem.i32(ctx.wrapping_add(4)) <= 0 {
            return;
        }
        let mut matrix_offset = 0u32;
        let mut rows_offset = 0u32;
        let mut index = 0u32;
        let mut target = out.addr().wrapping_add(0x20);
        loop {
            let rows = e.mem.u32(ctx.wrapping_add(0x2c)).wrapping_add(rows_offset);
            let matrix = e
                .mem
                .u32(ctx.wrapping_add(0x20))
                .wrapping_add(matrix_offset);
            typed_call!(
                FAMILY,
                0x00e2_9510,
                crate::havok::records::transform_pair(
                    e,
                    Ptr::new(temp),
                    Ptr::new(matrix),
                    Ptr::new(target.wrapping_sub(0x20))
                )
            );
            let low = subps(movaps(e, rows), movaps(e, temp));
            let matrices = e.mem.u32(ctx.wrapping_add(0x20));
            let temp_high = movaps(e, temp.wrapping_add(0x10));
            store_xmm(e, temp, low);
            let high = subps(movaps(e, rows.wrapping_add(0x10)), temp_high);
            store_xmm(e, temp.wrapping_add(0x10), high);
            typed_call!(
                FAMILY,
                0x00e2_9510,
                crate::havok::records::transform_pair(
                    e,
                    Ptr::new(target),
                    Ptr::new(matrices.wrapping_add(matrix_offset).wrapping_add(0xc0)),
                    Ptr::new(temp)
                )
            );
            rows_offset = rows_offset.wrapping_add(0x20);
            index = index.wrapping_add(1);
            target = target.wrapping_add(0x20);
            matrix_offset = matrix_offset.wrapping_add(0x3c0);
            if (index as i32) >= e.mem.i32(ctx.wrapping_add(4)) {
                break;
            }
        }
    });
}

// Typed from 00df21c0
pub fn a_chain_block_is_written_into_the_output_buffer(
    e: &mut Engine,
    source: Ptr,
    _unused_2: u32,
    cursor: Ptr,
) {
    let src = source.addr();
    let count = e.mem.u32(src);
    let mut records = e.mem.u32(src.wrapping_add(0x24));
    let first_float = x87_quiet_bits(e.mem.u32(src.wrapping_add(4)));
    let second_float = x87_quiet_bits(e.mem.u32(src.wrapping_add(8)));
    let mut array = e.mem.u32(src.wrapping_add(0x1c));
    let tail = e.mem.u32(src.wrapping_add(0x2c));
    let out = e.mem.u32(cursor.addr());
    let bias = x87_load32(e.mem.u32(out));
    e.mem.set_u32(out.wrapping_add(8), tail);
    let biased = rounded(bias + e.mem.f64(OUTPUT_BIAS));
    let count16 = count & 0xffff;
    e.mem.set_u32(out, store_float(biased));
    e.mem.set_u32(out.wrapping_add(0x18), first_float);
    e.mem.set_u32(out.wrapping_add(0x1c), second_float);
    let size = (count16.wrapping_mul(0x534).wrapping_add(0x53)) & 0xffff_fff0;
    e.mem.set_u32(out.wrapping_add(0x10), size);
    let plus_one = count.wrapping_add(1);
    e.mem.set_u8(out, 0x1f);
    e.mem.set_u16(
        out.wrapping_add(4),
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    let mut to = count16
        .wrapping_mul(0x4f0)
        .wrapping_add(out)
        .wrapping_add(0x40);
    if (plus_one as i32) > 0 {
        let mut left = plus_one;
        loop {
            let word = e.mem.u32(array);
            e.mem.set_u32(to, word);
            to = to.wrapping_add(4);
            array = array.wrapping_add(4);
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }
    let count16 = u32::from(e.mem.u16(out.wrapping_add(4)));
    let mut to = count16
        .wrapping_mul(0x4f4)
        .wrapping_add(out)
        .wrapping_add(0x44);
    if (count as i32) > 0 {
        let mut left = count;
        loop {
            let from = records;
            records = records.wrapping_add(0x40);
            for word in 0..16u32 {
                let value = e.mem.u32(from.wrapping_add(4 * word));
                e.mem.set_u32(to.wrapping_add(4 * word), value);
            }
            to = to.wrapping_add(0x40);
            left = left.wrapping_sub(1);
            if left == 0 {
                break;
            }
        }
    }
    let float = x87_quiet_bits(e.mem.u32(src.wrapping_add(0x28)));
    e.mem.set_u32(out.wrapping_add(0x14), float);
    let tail = e.mem.u32(src.wrapping_add(0x2c));
    e.mem.set_u32(out.wrapping_add(8), tail);
    let count16 = u32::from(e.mem.u16(out.wrapping_add(4)));
    let out = e.mem.u32(cursor.addr());
    let rows_a = out
        .wrapping_add(count16.wrapping_mul(0xf0))
        .wrapping_add(0x20);
    let rows_b = out
        .wrapping_add(count16.wrapping_mul(0x4f0))
        .wrapping_add(0x40);
    let words_b = out
        .wrapping_add(count.wrapping_mul(0x90))
        .wrapping_add(0x20);
    let chain = e.mem.u32(src.wrapping_add(0x20));
    let links = e.mem.u32(src.wrapping_add(0x24));
    e.call(
        BUILD_CHAIN_ROWS,
        &args![
            count,
            src.wrapping_add(0xc),
            links,
            out.wrapping_add(0x20),
            words_b,
            rows_b,
            chain,
            rows_a,
            count.wrapping_mul(0x3c0)
        ],
    );
    let size = e.mem.u32(out.wrapping_add(0x10));
    let advanced = e.mem.u32(cursor.addr()).wrapping_add(size);
    e.mem.set_u32(cursor.addr(), advanced);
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
