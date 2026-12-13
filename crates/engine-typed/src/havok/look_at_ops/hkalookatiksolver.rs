use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn solve_in_frame(
    e: &mut Engine,
    result: u32,
    setup: u32,
    target: u32,
    gain: f32,
    bone: u32,
    limits: u32,
    frame: u32,
) {
    let mut max_angle = x87_quiet(e.mem.f32(setup + 0x30));
    if limits != 0 {
        let mut largest = absolute_quiet(e, limits + 8);
        for offset in [0xc, 0, 4] {
            let next = absolute_quiet(e, limits + offset);

            if !(next)
                .partial_cmp(&(largest))
                .is_some_and(|order| order.is_lt())
            {
                largest = next;
            }
        }
        max_angle = largest;
    }
    let position = load_lanes(e, bone);
    let goal = load_lanes(e, target);
    let delta = lanes_sub(goal, position);
    let distance = sum_xyz(lanes_mul(delta, delta)).sqrt();
    let direction_at = frame + 0x40;
    let direction = unit_length(e, delta);
    store_lanes(e, direction_at, direction);
    let reference = load_lanes(e, setup + 0x20);
    let along = sum_xyz(lanes_mul(reference, direction));
    e.mem.set_u8(result, 1);
    let cosine_limit = e.call(CRT_FIRST_TRIG, &args![f64::from(max_angle)]).f32();

    if f64::from(cosine_limit) > f64::from(along) {
        let axis = unit_length(e, cross_product(reference, direction));
        store_lanes(e, frame + 0x50, axis);

        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + 0x60),
                Ptr::new(frame + 0x50),
                max_angle
            )
        );
        let turn = load_lanes(e, frame + 0x60);
        let reference = load_lanes(e, setup + 0x20);
        let limited = rotate_vector(e, reference, turn);
        store_lanes(e, direction_at, limited);
        e.mem.set_u8(result, 0);
    }
    if limits != 0 {
        copy_lanes(e, direction_at, frame + 0x20);
        let reference = load_lanes(e, setup + 0x20);
        let around = load_lanes(e, limits + 0x10);
        store_lanes(e, frame + 0xc0, reference);
        store_lanes(e, frame + 0xd0, cross_product(around, reference));
        let around = load_lanes(e, limits + 0x10);
        store_lanes(e, frame + 0xe0, around);
        typed_call!(
            FAMILY,
            0x00cd_4ba0,
            crate::havok::maths::set_transpose(e, Ptr::new(frame + 0xf0), Ptr::new(frame + 0xc0))
        );
        typed_call!(
            FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                Ptr::new(frame + 0x60),
                Ptr::new(frame + 0xf0),
                Ptr::new(direction_at)
            )
        );
        typed_call!(FAMILY,0x00ce_01c0, crate::havok::sweep_ops::hkalookatiksolver::cartesian_to_spherical_computes_length_and_angles(e, Ptr::<()>::new(frame + 0x60)));
        let fill = e.mem.f32(LAST_LANE);
        let [first, second, third, fourth] =
            [0, 4, 8, 0xc].map(|offset| e.mem.f32(limits + offset));
        let upper = [e.mem.f32(OPEN_UPPER_BOUND), third, first, fill];
        let lower = [e.mem.f32(OPEN_LOWER_BOUND), fourth, second, fill];
        let spherical = load_lanes(e, frame + 0x60);
        let clamped = lanes_max(lanes_min(spherical, upper), lower);
        store_lanes(e, frame + 0x50, clamped);
        typed_call!(FAMILY,0x00ce_0110, crate::havok::sweep_ops::hkalookatiksolver::spherical_to_cartesian_uses_the_helpers_in_the_exe_order(e, Ptr::<()>::new(frame + 0x50)));
        typed_call!(
            FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                Ptr::new(direction_at),
                Ptr::new(frame + 0xc0),
                Ptr::new(frame + 0x50)
            )
        );
        let before = load_lanes(e, frame + 0x20);
        let after = load_lanes(e, direction_at);
        let mask = load_lanes(e, ABSOLUTE_MASK);
        let tolerance = e.mem.f32(COMPARE_TOLERANCE);
        let moved = lanes_sub(after, before);
        let difference: Lanes =
            [0, 1, 2, 3].map(|lane| f32::from_bits(moved[lane].to_bits() & mask[lane].to_bits()));
        if !(0..3).all(|lane| difference[lane] <= tolerance) {
            e.mem.set_u8(result, 0);
        }
    }

    let forward = load_lanes(e, setup);
    let rotation = load_lanes(e, bone + 0x10);
    let current = rotate_vector(e, forward, rotation);
    let direction = load_lanes(e, direction_at);
    let swing_axis = unit_length(e, cross_product(current, direction));
    store_lanes(e, frame + 0x60, swing_axis);
    let cosine = sum_xyz(lanes_mul(current, direction));

    let angle = if !(cosine.abs())
        .partial_cmp(&(e.mem.f32(UNIT_FLOAT)))
        .is_some_and(|order| order.is_ge())
    {
        e.call(CRT_ARC_COSINE, &args![f64::from(x87_quiet(cosine))])
            .f32()
    } else if 0.0 < cosine {
        0.0
    } else {
        e.mem.f32(PI_FLOAT)
    };
    let swing_angle = store_float(rounded(
        x87_load32(angle.to_bits()) * x87_m32(gain.to_bits()),
    ));
    typed_call!(
        FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(
            e,
            Ptr::new(frame + 0x50),
            Ptr::new(frame + 0x60),
            f32::from_bits(swing_angle)
        )
    );
    let roll_axis = load_lanes(e, setup + 0x10);
    let roll_length = sum_xyz(lanes_mul(roll_axis, roll_axis)).sqrt();

    if 0.0 < roll_length {
        let forward = load_lanes(e, setup);
        let side = unit_length(e, cross_product(forward, roll_axis));
        let up = unit_length(e, cross_product(side, forward));
        let squares = lanes_mul(up, up);
        let products = lanes_mul(up, roll_axis);
        let up_length = sum_xyz(squares).sqrt();
        let roll_ratio = sum_xyz(products) / up_length;
        let squared_distance = store_float(rounded(
            x87_load32(distance.to_bits()) * x87_load32(distance.to_bits()),
        ));
        let squared_ratio = store_float(rounded(
            x87_load32(roll_ratio.to_bits()) * x87_load32(roll_ratio.to_bits()),
        ));
        let gap = store_float(rounded(
            x87_load32(squared_distance) - x87_m32(squared_ratio),
        ));
        let gap_root = e
            .call(
                CRT_SQUARE_ROOT,
                &args![f64::from(f32::from_bits(gap).abs())],
            )
            .f64();
        let root_bits = store_float(gap_root);
        let squared_root = store_float(rounded(x87_load32(root_bits) * x87_load32(root_bits)));

        let factor: f64 = e.global(ROLL_FIRST_FACTOR);
        let l = x87_load32(squared_distance);
        let s = x87_load32(squared_root);
        let t = x87_load32(squared_ratio);
        let scaled_distance = rounded(l * factor);
        let product = rounded(rounded(factor * s) * t);
        let difference = rounded(product - rounded(s * scaled_distance));
        let sum = rounded(rounded(l * l) + difference);
        let sum = rounded(rounded(scaled_distance * t) + sum);
        let sum = rounded(sum + rounded(s * s));
        let total = rounded(rounded(t * t) + sum);
        let total_bits = store_float(total);
        let total_root = e
            .call(
                CRT_SQUARE_ROOT,
                &args![f64::from(f32::from_bits(total_bits).abs())],
            )
            .f64();
        let total_root_bits = store_float(total_root);
        let second_factor: f64 = e.global(ROLL_SECOND_FACTOR);
        let scaled = rounded(x87_load32(total_root_bits) * second_factor);
        let ratio_bits = store_float(rounded(scaled / x87_m32(root_bits)));

        let roll_angle = if f32::from_bits(ratio_bits) == 0.0 {
            0.0f32
        } else {
            let quotient = store_float(rounded(
                x87_m32(roll_ratio.to_bits()) / x87_load32(ratio_bits),
            ));
            typed_call!(
                FAMILY,
                0x00c7_4a70,
                crate::havok::maths::acos(e, f32::from_bits(quotient))
            )
        };
        let roll_rotation = rotate_vector(e, roll_axis, load_lanes(e, bone + 0x10));
        let roll_cross = unit_length(e, cross_product(current, roll_rotation));
        store_lanes(e, frame + 0x90, roll_cross);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + 0xb0),
                Ptr::new(frame + 0x90),
                -roll_angle
            )
        );
        typed_call!(FAMILY,0x00ce_0ca0, crate::havok::link_ops::support_90_multiplies_two_quaternions::multiplies_two_quaternions(e, frame + 0x50, frame + 0xb0));
    }
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(frame + 0x90),
            Ptr::new(frame + 0x50),
            Ptr::new(bone + 0x10)
        )
    );
    copy_lanes(e, frame + 0x90, bone + 0x10);
}
const ABSOLUTE_MASK: u32 = 0x0101_7d10;
const COMPARE_TOLERANCE: u32 = 0x0101_7d00;
const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;
const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;
const CRT_SQUARE_ROOT: u32 = 0x00ec_6040;
const LAST_LANE: u32 = 0x0101_1d78;
type Lanes = [f32; 4];
const OPEN_LOWER_BOUND: u32 = 0x0104_e148;
const OPEN_UPPER_BOUND: u32 = 0x0104_da48;
const PI_FLOAT: u32 = 0x0102_b3c8;
const ROLL_FIRST_FACTOR: u32 = 0x0101_1590;
const ROLL_SECOND_FACTOR: u32 = 0x0101_1588;
const UNIT_FLOAT: u32 = 0x0101_2068;
fn absolute_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address)).abs()
}
fn copy_lanes(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn cross_product(a: Lanes, b: Lanes) -> Lanes {
    lanes_sub(
        lanes_mul(shuffle(a, 0xc9), shuffle(b, 0xd2)),
        lanes_mul(shuffle(a, 0xd2), shuffle(b, 0xc9)),
    )
}
fn lanes_max(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| if a[lane] > b[lane] { a[lane] } else { b[lane] })
}
fn lanes_min(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| if a[lane] < b[lane] { a[lane] } else { b[lane] })
}
fn lanes_mul(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] * b[lane])
}
fn lanes_sub(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] - b[lane])
}
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn rotate_vector(e: &Engine, vector: Lanes, quaternion: Lanes) -> Lanes {
    let dot = sum_xyz(lanes_mul(vector, quaternion));
    let cross = cross_product(quaternion, vector);
    let w = shuffle(quaternion, 0xff);
    let by_w = lanes_mul(cross, w);
    let halves = load_lanes(e, NEGATIVE_HALVES);
    let scaled = lanes_mul(lanes_add(lanes_mul(w, w), halves), vector);
    let along = lanes_mul([dot; 4], quaternion);
    let total = lanes_add(by_w, lanes_add(scaled, along));
    lanes_add(total, total)
}
fn store_lanes(e: &mut Engine, address: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn unit_length(e: &Engine, vector: Lanes) -> Lanes {
    let sum = sum_xyz(lanes_mul(vector, vector));
    let fill = e.mem.f32(LAST_LANE);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    lanes_mul([scale; 4], vector)
}
const NEGATIVE_HALVES: u32 = 0x010c_71e0;
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
fn lanes_add(a: Lanes, b: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| a[lane] + b[lane])
}
fn shuffle(v: Lanes, selector: u8) -> Lanes {
    [0, 2, 4, 6].map(|shift| v[usize::from((selector >> shift) & 3)])
}
// Typed from 00ce0290
pub fn hka_look_at_ik_solver_solve(
    e: &mut Engine,
    result: Ptr,
    setup: Ptr,
    target: Ptr,
    gain: f32,
    bone: Ptr,
    limits: Ptr,
) -> Ptr {
    let (setup, target, bone, limits) = (setup.addr(), target.addr(), bone.addr(), limits.addr());
    e.with_stack(0x130, |e, frame| {
        solve_in_frame(
            e,
            result.addr(),
            setup,
            target,
            gain,
            bone,
            limits,
            frame.addr(),
        );
    });
    result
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
