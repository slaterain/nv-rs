use engine_core::prelude::*;
const FIRST_EXPONENT_BITS: u64 = 0x3fb1_1111_2000_0000;
const POW: u32 = 0x00ec_9b00;
const SIXTEENTH: f64 = 0.0625;
const TABLE_ENTRIES: u32 = 15;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] + b[i])
}
fn load(e: &Engine, address: u32) -> f64 {
    f64::from(x87_quiet(e.mem.f32(address)))
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] * b[i])
}
fn read_vec4(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|i| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(i).expect("index fits in a game word")),
        )
    })
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|i| a[i] - b[i])
}
fn sum_xyz(a: Vec4) -> f32 {
    a[2] + (a[1] + a[0])
}
type Vec4 = [f32; 4];
// Typed from 00e593f0
pub fn hk_vehicle_friction_description_init_values(e: &mut Engine, description: Ptr, params: Ptr) {
    let d = description.addr();
    let p = params.addr();
    for (from, to) in [(0x90, 0x04), (0x9c, 0x5c), (0xa0, 0xc0)] {
        let bits = x87_quiet_bits(e.mem.u32(d + from));
        e.mem.set_u32(p + to, bits);
    }
    e.mem
        .set_f32(p + 0x60, crate::native::to_float(1.0 / load(e, d + 0x9c)));
    e.mem
        .set_f32(p + 0xc4, crate::native::to_float(1.0 / load(e, d + 0xa0)));
    e.mem.set_f32(
        p + 0x50,
        crate::native::to_float(load(e, d + 0x94) * load(e, p + 0x60)),
    );
    e.mem.set_f32(
        p + 0xb4,
        crate::native::to_float(load(e, d + 0x98) * load(e, p + 0xc4)),
    );
    e.mem
        .set_f32(p + 0x54, crate::native::to_float(1.0 / load(e, p + 0x50)));
    e.mem
        .set_f32(p + 0xb8, crate::native::to_float(1.0 / load(e, p + 0xb4)));

    let first = read_vec4(e, d);
    let second = read_vec4(e, d + 0x10);
    let reference = read_vec4(e, d + 0x40);
    let a = sum_xyz(mul(reference, first));
    let b = sum_xyz(mul(second, reference));
    let difference = x87_quiet(crate::native::to_float(f64::from(a) - f64::from(b))).abs();
    e.mem.set_f32(p, difference);
    let inverse = crate::native::to_float(1.0 / f64::from(difference));
    let damping = load(e, d + 0xa4);
    e.mem
        .set_f32(p + 0x64, crate::native::to_float(1.0 - damping));
    let first_ratio = x87_quiet(crate::native::to_float(-f64::from(b) * f64::from(inverse))).abs();
    e.mem.set_f32(
        p + 0x68,
        crate::native::to_float(f64::from(first_ratio) * damping),
    );
    e.mem
        .set_f32(p + 0xc8, crate::native::to_float(1.0 - damping));
    let second_ratio = x87_quiet(crate::native::to_float(f64::from(a) * f64::from(inverse))).abs();
    e.mem.set_f32(
        p + 0xcc,
        crate::native::to_float(f64::from(second_ratio) * damping),
    );

    let cross_a = read_vec4(e, d + 0x30);
    let weight_axis = read_vec4(e, d + 0x50);
    let offset = read_vec4(e, d + 0x20);
    let cross_a_yzx = [cross_a[1], cross_a[2], cross_a[0], cross_a[3]];
    let cross_a_zxy = [cross_a[2], cross_a[0], cross_a[1], cross_a[3]];
    let rows = [
        read_vec4(e, d + 0x60),
        read_vec4(e, d + 0x70),
        read_vec4(e, d + 0x80),
    ];
    let mut totals = [0.0f32; 2];
    for (i, total) in totals.iter_mut().enumerate() {
        let i = u32::try_from(i).expect("index fits in a game word");
        let vector = read_vec4(e, d + 0x10 * i);
        let negated = -x87_quiet(e.mem.f32(d + 0x9c + 4 * i));
        let g = add_lanes(mul([negated; 4], weight_axis), sub(vector, offset));
        let g_yzx = [g[1], g[2], g[0], g[3]];
        let g_zxy = [g[2], g[0], g[1], g[3]];
        let h = sub(mul(g_yzx, cross_a_zxy), mul(g_zxy, cross_a_yzx));
        let transformed = add_lanes(
            add_lanes(mul([h[0]; 4], rows[0]), mul([h[1]; 4], rows[1])),
            mul([h[2]; 4], rows[2]),
        );
        let s = sum_xyz(mul(transformed, h));
        *total = crate::native::to_float(load(e, p + 4) + f64::from(s));
    }

    for (j, total) in totals.iter().enumerate() {
        let base = p + 0x64 * u32::try_from(j).expect("index fits in a game word");
        let u = crate::native::to_float(f64::from(*total) * load(e, base + 0x50));
        e.mem.set_f32(base + 0x58, u);
        let v = crate::native::to_float(f64::from(u) * SIXTEENTH);
        e.mem.set_f32(base + 0x4c, v);
        let w = crate::native::to_float(1.0 / f64::from(v));
        let exponent = f64::from_bits(FIRST_EXPONENT_BITS);
        let x = crate::native::to_float(e.call(POW, &args![f64::from(w), exponent]).f64());
        e.mem.set_f32(base + 0x48, x);
        let y = crate::native::to_float(1.0 / f64::from(u));
        let mut v_k = v;
        for k in 0..TABLE_ENTRIES {
            let z = crate::native::to_float(1.0 - f64::from(v_k));
            let q = crate::native::to_float(e.call(POW, &args![f64::from(z), f64::from(y)]).f64());
            e.mem.set_f32(
                base + 8 + 4 * k,
                crate::native::to_float(1.0 - f64::from(q)),
            );
            v_k = crate::native::to_float(f64::from(x) * f64::from(v_k));
        }
        e.mem.set_f32(base + 0x44, 1.0);
    }
}
