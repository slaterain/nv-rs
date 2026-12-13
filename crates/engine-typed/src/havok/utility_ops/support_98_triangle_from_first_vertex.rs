use engine_core::prelude::*;
fn gather_sums(rows: [Vec4; 4]) -> Vec4 {
    let [r0, r1, r2, r3] = rows;
    let high_a = shufps(r0, r1, 0xee);
    let high_b = shufps(r2, r3, 0xee);
    let high = shufps(high_a, high_b, 0x88);
    let low_a = shufps(r0, r1, 0x44);
    let low_b = shufps(r2, r3, 0x44);
    let odd = shufps(low_a, low_b, 0xdd);
    let even = shufps(low_a, low_b, 0x88);
    addps(high, addps(odd, even))
}
fn scaled_normal(e: &Engine, normal: Vec4) -> Vec4 {
    let squares = mulps(normal, normal);
    let sum = addss(shufps(squares, squares, 0x55), squares);
    let length_squared = addss(shufps(squares, squares, 0xaa), sum);
    let estimate = rsqrtss(length_squared, length_squared);
    let is_zero = cmpeqss(length_squared, scalar_vec(e, FLOAT_ZERO));
    let product = mulss(mulss(length_squared, estimate), estimate);
    let difference = subss(scalar_vec(e, FLOAT_THREE), product);
    let factor = mulss(mulss(scalar_vec(e, FLOAT_HALF), estimate), difference);
    let kept = andnps(is_zero, factor);
    mulps(shufps(kept, kept, 0), normal)
}
fn store_oriented_normal(e: &mut Engine, out: u32, scaled: Vec4, sums: Vec4) -> u32 {
    let mask = movmskps(cmpltps(sums, [0.0; 4]));
    store_vec(e, out + 0x20, scaled);
    if mask & 8 != 0 {
        let sign = load_vec(e, SIGN_BITS);
        store_vec(e, out + 0x20, xorps(scaled, sign));
    }
    !mask & 7
}
fn vertex_offsets(e: &Engine, record: u32) -> [u32; 4] {
    std::array::from_fn(|i| {
        u32::from(
            e.mem
                .u8(record + 4 + u32::try_from(i).expect("index fits in a game word")),
        )
    })
}
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const SIGN_BITS: u32 = 0x010c_44d0;
fn scalar_vec(e: &Engine, address: u32) -> Vec4 {
    [f32::from_bits(e.mem.u32(address)), 0.0, 0.0, 0.0]
}
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn andnps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| !d[lane] & s[lane]))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    std::array::from_fn(|lane| v[lane].to_bits())
}
fn cmpeqss(dest: Vec4, source: Vec4) -> Vec4 {
    let mask = if dest[0] == source[0] { u32::MAX } else { 0 };
    [f32::from_bits(mask), dest[1], dest[2], dest[3]]
}
fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn movmskps(v: Vec4) -> u32 {
    (0..4).fold(0, |mask, lane| mask | ((v[lane].to_bits() >> 31) << lane))
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn mulss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a * b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn rsqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        engine_core::estimate::rsqrt(source[0]),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn subss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a - b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn xorps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] ^ s[lane]))
}
// Typed from 00dacf10
pub fn triangle_from_first_vertex(e: &mut Engine, eax: u32, ecx: u32, out: u32) -> u32 {
    let [o0, o1, o2, o3] = vertex_offsets(e, eax);
    let address0 = o0.wrapping_add(ecx);
    let first = load_vec(e, address0);
    store_vec(e, out, first);
    let p1 = load_vec(e, o1.wrapping_add(ecx));
    let again = load_vec(e, address0);
    store_vec(e, out + 0x10, subps(again, p1));
    let p3 = load_vec(e, o3.wrapping_add(ecx));
    let p2 = load_vec(e, o2.wrapping_add(ecx));
    let p1 = load_vec(e, o1.wrapping_add(ecx));
    let d32 = subps(p3, p2);
    let a = shufps(d32, d32, 0xd2);
    let bc = shufps(d32, d32, 0xc9);
    let d13 = subps(p1, p3);
    let c = shufps(d13, d13, 0xc9);
    let d = shufps(d13, d13, 0xd2);
    let d21 = subps(p2, p1);
    let normal = subps(mulps(bc, d), mulps(a, c));
    let scaled = scaled_normal(e, normal);
    let p0 = load_vec(e, address0);
    let e02 = subps(p0, p2);
    let e01 = subps(p0, p1);
    let e03 = subps(p0, p3);
    let x0 = subps(
        mulps(shufps(e02, e02, 0xc9), a),
        mulps(shufps(e02, e02, 0xd2), bc),
    );
    let x1 = subps(
        mulps(shufps(e03, e03, 0xc9), d),
        mulps(shufps(e03, e03, 0xd2), c),
    );
    let x2 = subps(
        mulps(shufps(e01, e01, 0xc9), shufps(d21, d21, 0xd2)),
        mulps(shufps(e01, e01, 0xd2), shufps(d21, d21, 0xc9)),
    );
    let extra = load_vec(e, ecx.wrapping_add(0x100));
    let rows = [
        mulps(x0, scaled),
        mulps(x1, scaled),
        mulps(x2, scaled),
        mulps(extra, scaled),
    ];
    store_oriented_normal(e, out, scaled, gather_sums(rows))
}

// Typed from 00dad110
pub fn triangle_from_fourth_vertex(e: &mut Engine, eax: u32, ecx: u32, esi: u32) -> u32 {
    let out = esi;
    let [o0, o1, o2, o3] = vertex_offsets(e, eax);
    let (address0, address1) = (o0.wrapping_add(ecx), o1.wrapping_add(ecx));
    let (address2, address3) = (o2.wrapping_add(ecx), o3.wrapping_add(ecx));
    let first = load_vec(e, address3);
    store_vec(e, out, first);
    let p3 = load_vec(e, address3);
    let p0 = load_vec(e, address0);
    let g = subps(p0, p3);
    store_vec(e, out + 0x10, g);
    let p2 = load_vec(e, address2);
    let p0 = load_vec(e, address0);
    let p1 = load_vec(e, address1);
    let d02 = subps(p0, p2);
    let c = shufps(d02, d02, 0xc9);
    let d = shufps(d02, d02, 0xd2);
    let d21 = subps(p2, p1);
    let a = shufps(d21, d21, 0xd2);
    let bc = shufps(d21, d21, 0xc9);
    let a_times_c = mulps(a, c);
    let d10 = subps(p1, p0);
    let normal = subps(mulps(bc, d), a_times_c);
    let scaled = scaled_normal(e, normal);
    let p3 = load_vec(e, address3);
    let e31 = subps(p3, p1);
    let e32 = subps(p3, p2);
    let e30 = subps(p3, p0);
    let x0 = subps(
        mulps(shufps(e31, e31, 0xc9), a),
        mulps(shufps(e31, e31, 0xd2), bc),
    );
    let x1 = subps(
        mulps(shufps(e32, e32, 0xc9), d),
        mulps(shufps(e32, e32, 0xd2), c),
    );
    let x2 = subps(
        mulps(shufps(e30, e30, 0xc9), shufps(d10, d10, 0xd2)),
        mulps(shufps(e30, e30, 0xd2), shufps(d10, d10, 0xc9)),
    );
    let extra = load_vec(e, ecx.wrapping_add(0x100));
    let scaled_extra = mulps(extra, scaled);
    let rows = [
        mulps(x0, scaled),
        mulps(x1, scaled),
        mulps(x2, scaled),
        scaled_extra,
    ];
    let projected = mulps(g, scaled);
    let along = addss(shufps(projected, projected, 0x55), projected);
    let along = addss(shufps(projected, projected, 0xaa), along);
    let sums = gather_sums(rows);
    let offset = mulps(shufps(along, along, 0), scaled);
    let mask = movmskps(cmpltps(sums, [0.0; 4]));
    store_vec(e, out, addps(offset, p3));
    store_vec(e, out + 0x20, scaled);
    if mask & 8 != 0 {
        let sign = load_vec(e, SIGN_BITS);
        store_vec(e, out + 0x20, xorps(scaled, sign));
    }
    !mask & 7
}
