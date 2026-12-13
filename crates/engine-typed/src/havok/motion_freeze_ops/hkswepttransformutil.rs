use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00cf1d50
pub fn hk_swept_transform_util_freeze_motion_state(e: &mut Engine, time: f32, state: u32) {
    // The start time in the float at +0x4c decides what `T` is.
    let start_bits = e.mem.u32(state + 0x4c);
    let start = load_float(crate::havok::quiet_bits(start_bits));
    let requested = load_float(time.to_bits());
    let time_value = if start < requested {
        requested
    } else {
        load_float(store_float(start))
    };
    let elapsed = rounded(time_value - load_float(e.mem.u32(state + 0x4c)));
    let factor_bits = store_float(rounded(elapsed * load_float(e.mem.u32(state + 0x5c))));

    // The two rotations added, and the squared length of the sum.
    let old_rotation = load_vec(e, state + 0x70);
    let first_rotation = load_vec(e, state + 0x60);
    let sum: Vec4 = std::array::from_fn(|lane| old_rotation[lane] + first_rotation[lane]);
    let squares: Vec4 = std::array::from_fn(|lane| sum[lane] * sum[lane]);
    let swapped = shufps(squares, squares, 0x4e);
    let pairs: Vec4 = std::array::from_fn(|lane| swapped[lane] + squares[lane]);
    let swapped = shufps(pairs, pairs, 0xb1);
    let length_squared = swapped[0] + pairs[0];
    store_vec(e, state + 0x70, sum);

    // The scale of the sum (x87 steps with float stores in between).
    let constant_a: f64 = e.global(0x0109_24a8);
    let constant_b: f64 = e.global(0x0101_de30);
    let constant_c: f64 = e.global(0x0101_1588);
    let constant_d: f64 = e.global(0x0101_6ff0);
    let length_loaded = load_float(length_squared.to_bits());
    let guess_bits = store_float(rounded(constant_b - rounded(constant_a * length_loaded)));
    let half_length = rounded(length_loaded * constant_c);
    let guess = load_float(guess_bits);
    let cubed = rounded(rounded(half_length * guess) * guess);
    let scale_bits = store_float(rounded(rounded(constant_d - cubed) * guess));
    let scale = f32::from_bits(scale_bits);
    let scaled: Vec4 = std::array::from_fn(|lane| scale * sum[lane]);

    // The blend of the rotation.
    let half = load_float(e.global::<u32>(0x0101_6248));
    let factor = load_float(factor_bits);
    store_vec(e, state + 0x70, scaled);
    let doubled = rounded(factor + factor);
    let ones = load_vec(e, 0x010e_c7f0);
    let blended: Vec4 = if factor < half {
        let weight = f32::from_bits(store_float(doubled));
        std::array::from_fn(|lane| {
            (ones[lane] - weight) * first_rotation[lane] + scaled[lane] * weight
        })
    } else {
        let one: f64 = e.global(0x0101_2070);
        let weight = f32::from_bits(store_float(rounded(doubled - one)));
        std::array::from_fn(|lane| {
            (ones[lane] - weight) * scaled[lane] + weight * old_rotation[lane]
        })
    };
    store_vec(e, state + 0x70, blended);

    // Normalise it and keep it as both rotations.
    let rotation = load_vec(e, state + 0x70);
    let squares: Vec4 = std::array::from_fn(|lane| rotation[lane] * rotation[lane]);
    let swapped = shufps(squares, squares, 0x4e);
    let pairs: Vec4 = std::array::from_fn(|lane| swapped[lane] + squares[lane]);
    let swapped = shufps(pairs, pairs, 0xb1);
    let inverse = inverse_length(e, swapped[0] + pairs[0]);
    let normalised: Vec4 = std::array::from_fn(|lane| inverse * rotation[lane]);
    store_vec(e, state + 0x70, normalised);
    let centre_start = load_vec(e, state + 0x40);
    store_vec(e, state + 0x60, normalised);

    // The centres of mass.
    let weight = f32::from_bits(factor_bits);
    let centre_end = load_vec(e, state + 0x50);
    let centre: Vec4 = std::array::from_fn(|lane| {
        (ones[lane] - weight) * centre_start[lane] + weight * centre_end[lane]
    });
    store_vec(e, state + 0x40, centre);
    e.mem.set_u32(state + 0x4c, store_float(time_value));
    store_vec(e, state + 0x50, centre);
    e.mem.set_u32(state + 0x5c, 0);

    // The transform: columns from the quaternion, then the translation.
    typed_call!(
        FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(e, Ptr::new(state), Ptr::new(state + 0x70))
    );
    let local = load_vec(e, state + 0x80);
    let column0 = load_vec(e, state);
    let column1 = load_vec(e, state + 0x10);
    let column2 = load_vec(e, state + 0x20);
    let end = load_vec(e, state + 0x50);
    let moved: Vec4 = std::array::from_fn(|lane| {
        end[lane]
            - ((local[1] * column1[lane] + local[0] * column0[lane]) + local[2] * column2[lane])
    });
    store_vec(e, state + 0x30, moved);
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
fn load_float(bits: u32) -> f64 {
    f64::from(f32::from_bits(crate::havok::quiet_bits(bits)))
}
