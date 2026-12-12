use engine_core::prelude::*;
fn angular_motor_begin(e: &mut Engine, info: u32, vector: u32, record: u32, out: u32) {
    let sum = angular_pair(e, info, vector, record);
    let epsilon: f64 = e.global(EPSILON);
    let total = crate::native::to_float(f64::from(sum) + epsilon);
    let inverse = crate::native::to_float(1.0f64 / f64::from(total));
    e.mem.set_f32(record + 0xc, inverse);
    e.mem.set_f32(out, inverse);
}
const EPSILON: u32 = 0x010c_9300;
fn angular_pair(e: &mut Engine, info: u32, vector: u32, record: u32) -> f32 {
    let body_a = e.mem.u32(info + 0x30);
    let body_b = e.mem.u32(info + 0x34);
    let v = load_vec(e, vector);
    let negated = negate(e, v);
    let rows_a = body_rows(e, body_a);
    let rows_b = body_rows(e, body_b);
    let angular_a = rotate_rows(v, rows_a);
    store_vec(e, record, angular_a);
    let angular_b = rotate_rows(negated, rows_b);
    store_vec(e, record + 0x10, angular_b);
    let terms = add_lanes(
        mul(mul(angular_a, angular_a), load_vec(e, body_a + 0x30)),
        mul(mul(angular_b, angular_b), load_vec(e, body_b + 0x30)),
    );
    sum3(terms)
}
fn body_rows(e: &Engine, body: u32) -> [Vec4; 3] {
    [
        load_vec(e, body + 0x50),
        load_vec(e, body + 0x60),
        load_vec(e, body + 0x70),
    ]
}
fn negate(e: &Engine, v: Vec4) -> Vec4 {
    let mask = load_bits(e, SIGN_MASK);
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn rotate_rows(c: Vec4, rows: [Vec4; 3]) -> Vec4 {
    add_lanes(
        add_lanes(mul(splat(c, 0), rows[0]), mul(splat(c, 1), rows[1])),
        mul(splat(c, 2), rows[2]),
    )
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const LINEAR_BILATERAL_USER_TAU: u32 = 0x00dc_f880;
fn linear_input_block(
    e: &mut Engine,
    atom: u32,
    bodies: u32,
    other: u32,
    callee: u32,
    tail: [u32; 2],
) {
    e.with_stack(0x40, |e, block| {
        let block = block.addr();
        let first = load_vec(e, other + 0x30);
        store_vec(e, block, first);
        let second = load_vec(e, bodies + 0x30);
        store_vec(e, block + 0x10, second);
        let axis = u32::from(e.mem.u8(atom + 2)) << 4;
        let third = load_vec(e, bodies + axis);
        store_vec(e, block + 0x20, third);
        let tau = x87_quiet(e.mem.f32(atom + 4));
        e.mem.set_f32(block + 0x30, tau);
        let limit = x87_quiet(e.mem.f32(atom + 8));
        e.mem.set_f32(block + 0x34, limit);
        e.call(callee, &args![block, tail[0], tail[1]]);
    });
}
const LINEAR_LIMIT: u32 = 0x00dc_fa30;
// Typed from 00d6cc80
pub fn begin_angular_motor(e: &mut Engine, info: Ptr, record: Ptr, vector: Ptr, out: Ptr) {
    angular_motor_begin(e, info.addr(), vector.addr(), record.addr(), out.addr());
}

// Typed from 00d6cd70
pub fn hk1d_angular_velocity_motor_begin_jacobian(
    e: &mut Engine,
    vector: Ptr,
    info: Ptr,
    record: Ptr,
    out: Ptr,
) {
    angular_motor_begin(e, info.addr(), vector.addr(), record.addr(), out.addr());
}

// Typed from 00d6d220
pub fn build_linear_bilateral_input(
    e: &mut Engine,
    atom: Ptr,
    bodies: Ptr,
    a: u32,
    other: Ptr,
    b: u32,
) {
    linear_input_block(
        e,
        atom.addr(),
        bodies.addr(),
        other.addr(),
        LINEAR_BILATERAL_USER_TAU,
        [a, b],
    );
}

// Typed from 00d6d280
pub fn build_linear_limit_input(
    e: &mut Engine,
    atom: Ptr,
    bodies: Ptr,
    a: u32,
    other: Ptr,
    b: u32,
) {
    linear_input_block(
        e,
        atom.addr(),
        bodies.addr(),
        other.addr(),
        LINEAR_LIMIT,
        [a, b],
    );
}
