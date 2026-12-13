use engine_core::prelude::*;
const ABS_MASK: u32 = 0x0101_7d10;
const LARGEST_FLOAT: u32 = 0x0104_da48;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const NEAR_ZERO: u32 = 0x010c_6090;
const TIE_FACTOR: u32 = 0x0102_90f8;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
type Vec4 = [f32; 4];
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
fn float_to_x87(value: f32) -> f64 {
    let bits = crate::havok::quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn load_bits(e: &Engine, at: u32) -> [u32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.u32(at + 4 * i))
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
// Typed from 00e4b810
pub fn find_closest_triangle_ov2(e: &mut Engine, point: u32, tetrahedron: u32, scale: f32) -> i32 {
    let t = [0, 1, 2, 3].map(|i| load_vec4(e, tetrahedron + 0x10 * i));
    let p = load_vec4(e, point);
    let a = sub4(t[0], t[2]);
    let b = sub4(t[3], t[0]);
    let c = sub4(t[2], t[1]);
    let d = sub4(t[1], t[0]);
    let f = sub4(t[3], t[2]);
    let g = sub4(t[3], t[1]);
    let n1 = sub4(
        mul4(rotate_d2(g), rotate_c9(c)),
        mul4(rotate_c9(g), rotate_d2(c)),
    );
    let n2 = sub4(
        mul4(rotate_d2(f), rotate_c9(a)),
        mul4(rotate_c9(f), rotate_d2(a)),
    );
    let n3 = sub4(
        mul4(rotate_d2(b), rotate_c9(d)),
        mul4(rotate_c9(b), rotate_d2(d)),
    );
    let h = mul4([scale; 4], sub4(p, t[3]));
    let low = unpcklps(n1, n2);
    let high = unpckhps(n1, n2);
    let first = movlhps(low, n3);
    let second = shufps(movhlps(first, low), n3, 0xd4);
    let third = shufps(high, n3, 0xe4);
    let dots = add4(
        add4(
            mul4(shufps(h, h, 0x55), second),
            mul4(shufps(h, h, 0x00), first),
        ),
        mul4(shufps(h, h, 0xaa), third),
    );
    let mask = load_bits(e, ABS_MASK);
    let magnitude = [0, 1, 2, 3].map(|i| f32::from_bits(dots[i].to_bits() & mask[i]));
    let q = mul4(magnitude, dots);
    // Keep the comparison order, including the unordered case and later-face ties.
    let normals = [n1, n2, n3];
    let key = |i: usize| {
        let squared = sum3(mul4(normals[i], normals[i]));
        if squared == 0.0 {
            float_to_x87(e.mem.f32(LARGEST_FLOAT))
        } else {
            float_to_x87(crate::native::to_float(
                float_to_x87(q[i]) / float_to_x87(squared),
            ))
        }
    };
    let (mut largest, mut middle) = (key(1), key(0));
    let mut index = 1;
    if largest < middle {
        std::mem::swap(&mut largest, &mut middle);
        index = 0;
    }
    let last = key(2);
    if last < largest {
        if test_parity_even(compare_flags(last, middle), 5) {
            middle = last;
        }
    } else {
        middle = largest;
        largest = last;
        index = 2;
    }
    if float_to_x87(e.mem.f32(NEAR_ZERO)) > largest {
        return -1;
    }
    if middle * e.mem.f64(TIE_FACTOR) < largest {
        return index;
    }
    // The pairs (`d_i`, `d_(i+1)`) whose entries are both at least 0 (the entries of `dots` are
    // the words the code copies to its frame, lane 3 included).
    let mut entries = dots;
    for i in 0..3usize {
        let next = (i + 1) % 3;
        let skip = test_parity_even(compare_flags(0.0, float_to_x87(entries[i])), 0x41)
            || test_parity_even(compare_flags(0.0, float_to_x87(entries[next])), 0x41);
        if skip {
            continue;
        }
        let base = t[(i + 2) % 3];
        let to_c = sub4(t[i], base);
        let to_d = sub4(t[(i + 1) % 3], base);
        let to_point = sub4(p, base);
        let to_apex = sub4(t[3], base);
        let s_pc = sum3(mul4(to_point, to_c));
        let s_td = sum3(mul4(to_apex, to_d));
        let s_pd = sum3(mul4(to_point, to_d));
        let s_tc = sum3(mul4(to_apex, to_c));
        let value = s_pc * s_td - s_pd * s_tc;
        let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
        if value.to_bits() >> 31 != 0 {
            entries[next] = crate::havok::quiet(minus_one);
        } else {
            entries[i] = crate::havok::quiet(minus_one);
        }
    }
    for (i, entry) in entries.iter().take(3).enumerate() {
        if !test_parity_even(compare_flags(0.0, float_to_x87(*entry)), 5) {
            return i32::try_from(i).expect("one of three faces");
        }
    }
    -1
}
