use engine_core::prelude::*;
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::addps(a, b)
}
fn load(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::mulps(a, b)
}
fn rotate_by_quaternion(
    e: &Engine,
    quaternion: Lanes,
    vector: Lanes,
    cross: Lanes,
    products: Lanes,
) -> Lanes {
    let mut y_sum = splat(products, 1);
    y_sum[0] = engine_core::sse::add(y_sum[0], products[0]);
    let mut dot = splat(products, 2);
    dot[0] = engine_core::sse::add(dot[0], y_sum[0]);
    let w = shufps(quaternion, quaternion, 0xff);
    let cross_w = mul(cross, w);
    let w_squared = mul(w, w);
    let half_offsets = load(e, 0x010c_71e0);
    let biased = add_lanes(w_squared, half_offsets);
    let along = mul(biased, vector);
    let dot_q = mul(splat(dot, 0), quaternion);
    let combined = add_lanes(along, dot_q);
    let sum = add_lanes(cross_w, combined);
    add_lanes(sum, sum)
}
fn shufps(dest: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dest, 0), pick(dest, 2), pick(src, 4), pick(src, 6)]
}
fn store(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    engine_core::sse::subps(a, b)
}
type Lanes = [f32; 4];
fn splat(v: Lanes, lane: usize) -> Lanes {
    [v[lane]; 4]
}
// Typed from 00c7f7a0
pub fn with_the_identity_rotation_scales_and_translates(
    e: &mut Engine,
    this: Ptr,
    transform: Ptr,
    vector: Ptr,
) {
    let t = transform.addr();
    let quaternion = load(e, t.wrapping_add(0x10));
    let scale = load(e, t.wrapping_add(0x20));
    let v = load(e, vector.addr());
    let scaled = mul(scale, v);
    let products = mul(quaternion, scaled);
    let left = mul(
        shufps(quaternion, quaternion, 0xc9),
        shufps(scaled, scaled, 0xd2),
    );
    let right = mul(
        shufps(quaternion, quaternion, 0xd2),
        shufps(scaled, scaled, 0xc9),
    );
    let cross = sub(left, right);
    let rotated = rotate_by_quaternion(e, quaternion, scaled, cross, products);
    store(e, this.addr(), rotated);
    let translation = load(e, t);
    store(e, this.addr(), add_lanes(translation, rotated));
}

// Typed from 00c7f840
pub fn undoes_the_transform_of(e: &mut Engine, this: Ptr, transform: Ptr, vector: Ptr) {
    let t = transform.addr();
    let quaternion = load(e, t.wrapping_add(0x10));
    let translation = load(e, t);
    let difference = sub(load(e, vector.addr()), translation);
    let products = mul(quaternion, difference);
    let left = mul(
        shufps(quaternion, quaternion, 0xc9),
        shufps(difference, difference, 0xd2),
    );
    let right = mul(
        shufps(quaternion, quaternion, 0xd2),
        shufps(difference, difference, 0xc9),
    );
    let cross = sub(right, left);
    let rotated = rotate_by_quaternion(e, quaternion, difference, cross, products);
    store(e, this.addr(), rotated);
    let scale = load(e, t.wrapping_add(0x20));
    let estimate: Lanes = std::array::from_fn(|lane| engine_core::estimate::rcp(scale[lane]));
    let estimate_times_scale = mul(estimate, scale);
    let twice = add_lanes(estimate, estimate);
    let refined_part = mul(estimate_times_scale, estimate);
    let refined = sub(twice, refined_part);
    store(e, this.addr(), mul(refined, rotated));
}
