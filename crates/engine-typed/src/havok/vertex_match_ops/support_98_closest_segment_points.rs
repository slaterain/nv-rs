use engine_core::prelude::*;
const ONES: u32 = 0x010e_c7f0;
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
fn vertex_offsets(e: &Engine, record: u32) -> [u32; 4] {
    std::array::from_fn(|i| {
        u32::from(
            e.mem
                .u8(record + 4 + u32::try_from(i).expect("index fits in a game word")),
        )
    })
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
fn cmpltps(dest: Vec4, source: Vec4) -> Vec4 {
    from_lane_bits(std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            u32::MAX
        } else {
            0
        }
    }))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn divss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a / b),
        dest[1],
        dest[2],
        dest[3],
    ]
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
fn table_word(e: &Engine, record: u32, count: u32, at: u32) -> u16 {
    let index = u32::from(e.mem.u8(at)) >> 3;
    e.mem.u16(record + 4 + count.wrapping_mul(8) + index)
}
// Typed from 00dad340
pub fn closest_segment_points(e: &mut Engine, eax: u32, ecx: u32, out: u32) -> u32 {
    let base = eax;
    let [o0, o1, o2, o3] = vertex_offsets(e, ecx);
    let p3 = load_vec(e, o3.wrapping_add(base));
    let p1 = load_vec(e, o1.wrapping_add(base));
    let p2 = load_vec(e, o2.wrapping_add(base));
    let p0 = load_vec(e, o0.wrapping_add(base));
    let d10 = subps(p1, p0);
    let d13 = subps(p1, p3);
    let d02 = subps(p0, p2);
    let d32 = subps(p3, p2);
    let bc = shufps(d32, d32, 0xc9);
    let a = shufps(d10, d10, 0xd2);
    let f = shufps(d32, d32, 0xd2);
    let g = shufps(d10, d10, 0xc9);
    let normal = subps(mulps(g, f), mulps(a, bc));
    let n_yzx = shufps(normal, normal, 0xc9);
    let n_zxy = shufps(normal, normal, 0xd2);
    let m2 = subps(mulps(n_zxy, g), mulps(n_yzx, a));
    let m0 = subps(mulps(n_zxy, bc), mulps(n_yzx, f));
    let extra = load_vec(e, base.wrapping_add(0x100));
    store_vec(e, out + 0x20, extra);
    let rows = [
        mulps(m0, d02),
        mulps(m2, d02),
        mulps(m0, d13),
        mulps(m2, d13),
    ];
    let sums = gather_sums(rows);
    let mask = movmskps(cmpltps(sums, [0.0; 4]));
    if mask != 3 && mask != 0xc {
        return 1;
    }
    let first = load_vec(e, o0.wrapping_add(base));
    let z = shufps(sums, sums, 0xaa);
    let along = divss(sums, subss(sums, z));
    let t = shufps(along, along, 0);
    let ones = load_vec(e, ONES);
    let q0 = addps(
        mulps(subps(ones, t), first),
        mulps(load_vec(e, o1.wrapping_add(base)), t),
    );
    let y = shufps(sums, sums, 0x55);
    let w = shufps(sums, sums, 0xff);
    store_vec(e, out, q0);
    let across = divss(y, subss(y, w));
    let second = load_vec(e, o2.wrapping_add(base));
    let u = shufps(across, across, 0);
    let q1 = addps(
        mulps(subps(load_vec(e, ONES), u), second),
        mulps(load_vec(e, o3.wrapping_add(base)), u),
    );
    store_vec(e, out + 0x10, subps(q0, q1));
    0
}

// Typed from 00dad4d0
pub fn match_vertex_key(e: &mut Engine, record: u32, key: u32) -> bool {
    let count = u32::from(e.mem.u8(record + 2));
    let key_a = e.mem.u8(key + 8);
    let key_b = e.mem.u8(key + 9);
    if count != 0 {
        let mut index = 0u32;
        let mut entry = record + 4;
        loop {
            let mut matched = e.mem.u8(entry) == key_a && e.mem.u8(entry + 1) == key_b;
            if matched {
                let words = u32::from(key_a) + u32::from(key_b);
                matched = e.mem.u16(key) == table_word(e, record, count, entry + 4)
                    && e.mem.u16(key + 2) == table_word(e, record, count, entry + 5);
                if matched && words > 2 {
                    matched = e.mem.u16(key + 4) == table_word(e, record, count, entry + 6);
                }
                if matched && words > 3 {
                    matched = e.mem.u16(key + 6) == table_word(e, record, count, entry + 7);
                }
            }
            if matched {
                if index != 0 {
                    let slot = record + index * 8;
                    let first = e.mem.u32(record + 4);
                    let moved = e.mem.u32(slot + 4);
                    let moved_second = e.mem.u32(slot + 8);
                    e.mem.set_u32(slot + 4, first);
                    let second = e.mem.u32(record + 8);
                    e.mem.set_u32(slot + 8, second);
                    e.mem.set_u32(record + 4, moved);
                    e.mem.set_u32(record + 8, moved_second);
                }
                return true;
            }
            index += 1;
            entry += 8;
            if index >= u32::from(e.mem.u8(record + 2)) {
                break;
            }
        }
    }
    let count = u32::from(e.mem.u8(record + 2));
    if (key_a != 1 && key_b != 1) || count == 0 {
        return false;
    }
    let mut entry = record + 4;
    for _ in 0..count {
        let mut hit = false;
        if key_a == 1 && e.mem.u8(entry) == 1 {
            hit = table_word(e, record, count, entry + 4) == e.mem.u16(key);
        }
        if !hit && key_b == 1 && e.mem.u8(entry + 1) == 1 {
            let skip = u32::from(e.mem.u8(entry));
            let indexed = table_word(e, record, count, entry + skip + 4);
            hit = indexed == e.mem.u16(key + 2 * u32::from(key_a));
        }
        if hit {
            e.mem.set_u8(entry + 1, 0);
            e.mem.set_u8(entry, 0);
            return false;
        }
        entry += 8;
    }
    false
}
