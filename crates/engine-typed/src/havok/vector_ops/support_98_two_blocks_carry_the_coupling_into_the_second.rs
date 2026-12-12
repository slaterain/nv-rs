use engine_core::prelude::*;
type Vec4 = [f32; 4];
#[allow(clippy::too_many_arguments)] // Matches the layout of the solver or track inputs.
fn factor_blocks(
    e: &mut Engine,
    mut out: u32,
    mut diagonal: u32,
    count: i32,
    epsilon: f32,
    mut arr: u32,
    offset: u32,
    b_first: bool,
) {
    let floor = x87_load32(e.mem.u32(FLOOR_FLOAT));
    let tiny = e.mem.f64(TINY_DOUBLE);
    let epsilon = x87_load32(epsilon.to_bits());
    let mut previous = 0u32;
    let mut ratio = 0u32;
    let mut block = 0i32;
    loop {
        let second_entry = e.mem.u32(arr + 4).wrapping_add(offset);
        let first_entry = e.mem.u32(arr).wrapping_add(offset);
        let a = load_vec4(e, diagonal);
        let b = load_vec4(e, diagonal + 0x10);
        let va = load_vec4(e, first_entry.wrapping_add(0x30));
        let vb = load_vec4(e, second_entry.wrapping_add(0x30));
        let sum = diagonal_sum(a, b, va, vb, b_first);
        let with_coupling = block < count.wrapping_sub(1);
        let t1 = store_float(rounded(x87_load32(sum.to_bits()) + tiny));
        let w1 = store_float(rounded(x87_load32(t1) + epsilon));
        let mut term = store_float(0.0);
        if with_coupling {
            let vb_again = load_vec4(e, second_entry.wrapping_add(0x30));
            term = x87_quiet_bits(coupling(e, diagonal, vb_again).to_bits());
        }
        e.mem.set_u32(out.wrapping_sub(4), x87_quiet_bits(previous));
        let product = rounded(x87_load32(previous) * x87_load32(ratio));
        let result = rounded(x87_m32(w1) - product);
        e.mem.set_u32(out, store_float(result));
        let reloaded = x87_load32(e.mem.u32(out));
        let flags = compare_flags(reloaded, floor);
        previous = if flags & 0x41 == 0 {
            store_float(reloaded)
        } else {
            store_float(floor)
        };
        e.mem.set_u32(out, x87_quiet_bits(previous));
        let divisor = x87_m32(e.mem.u32(out));
        let term_value = x87_load32(term);
        let quotient = store_float(rounded(term_value / divisor));
        e.mem.set_u32(out.wrapping_add(4), x87_quiet_bits(quotient));
        ratio = x87_quiet_bits(quotient);
        previous = store_float(term_value);
        block += 1;
        out = out.wrapping_add(0xc);
        diagonal = diagonal.wrapping_add(0x30);
        arr = arr.wrapping_add(4);
        if block >= count {
            break;
        }
    }
}
const FLOOR_FLOAT: u32 = 0x0104_da4c;
const TINY_DOUBLE: u32 = 0x010c_9300;
fn coupling(e: &Engine, diagonal: u32, vb: Vec4) -> f32 {
    let m = load_vec4(e, diagonal - 0x10);
    let c = load_vec4(e, diagonal + 0x20);
    let b = load_vec4(e, diagonal + 0x10);
    let d = load_vec4(e, diagonal + 0x30);
    let cm = mul4(c, m);
    let cm = mul4(cm, [vb[3]; 4]);
    let db = mul4(mul4(d, b), vb);
    sum3(sub4(db, cm))
}
fn diagonal_sum(a: Vec4, b: Vec4, va: Vec4, vb: Vec4, b_first: bool) -> f32 {
    let a_squared = mul4(a, a);
    let b_squared = mul4(b, b);
    let s = if b_first {
        add4(mul4(b_squared, vb), mul4(a_squared, va))
    } else {
        add4(mul4(a_squared, va), mul4(b_squared, vb))
    };
    let w = add4(va, vb);
    let high = unpckhps(s, w);
    let x = shufps(s, high, 0xc4);
    let pairs = add4(shufps(x, x, 0x4e), x);
    add4(shufps(pairs, pairs, 0xb1), pairs)[0]
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
// Typed from 00dd0ff0
pub fn two_blocks_carry_the_coupling_into_the_second(
    e: &mut Engine,
    out: u32,
    blocks: u32,
    count: i32,
    epsilon: f32,
    arr: u32,
    offset: u32,
) {
    if count <= 0 {
        return;
    }
    factor_blocks(
        e,
        out.wrapping_add(4),
        blocks.wrapping_add(0x10),
        count,
        epsilon,
        arr,
        offset,
        false,
    );
}

// Typed from 00dd1180
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn a_record_is_built_with_its_header_copied_words_and_first_block(
    e: &mut Engine,
    count: u32,
    value_a: f32,
    value_b: f32,
    epsilon: f32,
    source: u32,
    offset: u32,
    _unused_6: u32,
    _unused_7: u32,
    cursor: u32,
) {
    let record = e.mem.u32(cursor);
    let first = e.mem.u32(record);
    let tiny = e.mem.f64(TINY_DOUBLE);
    let word = store_float(rounded(x87_load32(first) + tiny));
    e.mem.set_u32(record, word);
    e.mem.set_u32(record + 8, x87_quiet_bits(value_a.to_bits()));
    e.mem
        .set_u32(record + 0xc, x87_quiet_bits(value_b.to_bits()));
    let blocks = count & 0xffff;
    let size = blocks.wrapping_mul(0x44).wrapping_add(0x27) & 0xffff_fff0;
    e.mem.set_u32(record + 4, size);
    e.mem.set_u8(record, 0x1d);
    e.mem.set_u16(
        record + 2,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    let words = count.wrapping_add(1) as i32;
    let copy = record.wrapping_add(0x14).wrapping_add(blocks << 6);
    if words > 0 {
        for k in 0..words as u32 {
            let value = e.mem.u32(source.wrapping_add(4 * k));
            e.mem.set_u32(copy.wrapping_add(4 * k), value);
        }
    }
    let blocks = u32::from(e.mem.u16(record + 2));
    let out = record
        .wrapping_add(0x10)
        .wrapping_add(blocks.wrapping_mul(0x30));
    if count as i32 > 0 {
        let copy = record.wrapping_add(0x14).wrapping_add(blocks << 6);
        factor_blocks(
            e,
            out.wrapping_add(4),
            record.wrapping_add(0x20),
            count as i32,
            epsilon,
            copy,
            offset,
            true,
        );
    }
    let size = e.mem.u32(record + 4);
    let advanced = e.mem.u32(cursor).wrapping_add(size);
    e.mem.set_u32(cursor, advanced);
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
