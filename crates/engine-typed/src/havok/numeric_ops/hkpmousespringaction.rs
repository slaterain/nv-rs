use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const CI_SQRT: u32 = 0x00ec_6040;
const INVERT_EPSILON: u32 = 0x0106_c288;
const NEGATION_MASK: u32 = 0x010c_44d0;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
// Typed from 00cbb1e0
pub fn hkp_mouse_spring_action_apply_action(e: &mut Engine, this: Ptr, step: Ptr) {
    let (this, step) = (this.addr(), step.addr());
    // Locals of the exe frame, at their offsets from its base.
    // The exe aligns ESP, then `SUB ESP,0x174`: the frame base is 0x174 bytes under the 16-byte
    // boundary (00cbb1e3..00cbb1e6), its three pushes below it.
    with_aligned_frame(e, 0x174, |e, frame| {
        let at = |offset: u32| frame + offset;
        let (impulse, point, relative, matrix_inverse, direction) =
            (at(0x14), at(0x24), at(0x34), at(0x54), at(0x44));
        let (difference, skew, product_a, inertia, product_b) =
            (at(0xa4), at(0xb4), at(0xe4), at(0x114), at(0x144));
        let entity = e.mem.u32(this + 0x18);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(point),
                Ptr::new(entity + 0xf0),
                Ptr::new(this + 0x20)
            )
        );
        let mouse = load_vec(e, this + 0x30);
        let transformed = load_vec(e, point);
        store_vec(e, difference, sub_ps(transformed, mouse));
        let mut motion = typed_call!(
            FAMILY,
            0x00ca_86c0,
            crate::havok::bodies::keyframed_word(e, Ptr::new(entity))
        );
        if motion != 0 {
            motion = typed_call!(
                FAMILY,
                0x00ca_86c0,
                crate::havok::bodies::keyframed_word(e, Ptr::new(entity))
            );
        } else {
            motion = entity + 0xe0;
        }
        let fourth_lane = e.mem.u32(motion + 0xc0 + 0xc);
        let centre = load_vec(e, entity + 0x140);
        store_vec(e, relative, sub_ps(load_vec(e, point), centre));
        typed_call!(
            FAMILY,
            0x00cd_4cc0,
            crate::havok::sdk::hkmatrix3::hk_matrix3_set_cross_skew_symmetric(
                e,
                Ptr::new(skew),
                Ptr::new(relative)
            )
        );
        e.vcall(motion, 0x28, &args![inertia]);
        // The diagonal matrix with the loaded float on its diagonal.
        let diagonal = x87_quiet_bits(fourth_lane);
        for (column, lanes) in [
            (0u32, [diagonal, 0, 0, 0]),
            (0x10, [0, diagonal, 0, 0]),
            (0x20, [0, 0, diagonal, 0]),
        ] {
            for (lane, bits) in lanes.into_iter().enumerate() {
                e.mem.set_u32(
                    matrix_inverse + column + 4 * u32::try_from(lane).expect("four lanes"),
                    bits,
                );
            }
        }
        typed_call!(
            FAMILY,
            0x00cd_55b0,
            crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                e,
                Ptr::new(product_a),
                Ptr::new(skew),
                Ptr::new(inertia)
            )
        );
        typed_call!(
            FAMILY,
            0x00cd_55b0,
            crate::havok::dispatch_ops::hkmatrix3::hk_matrix3_set_mul_ov2(
                e,
                Ptr::new(product_b),
                Ptr::new(product_a),
                Ptr::new(skew)
            )
        );
        typed_call!(
            FAMILY,
            0x00cd_5180,
            crate::havok::state_ops::hkmatrix3::hk_matrix3_sub(
                e,
                Ptr::new(matrix_inverse),
                Ptr::new(product_b)
            )
        );
        let epsilon = x87_quiet_bits(e.mem.u32(INVERT_EPSILON));
        let failed = typed_call!(
            FAMILY,
            0x00cd_4f10,
            crate::havok::service_ops::hkmatrix3::hk_matrix3_invert(
                e,
                Ptr::new(matrix_inverse),
                f32::from_bits(epsilon)
            )
        ) != 0;
        if failed {
            return;
        }
        let object_damping = e.mem.f32(this + 0x4c);
        let linear = mul_ps([object_damping; 4], load_vec(e, entity + 0x1b0));
        let linear_at = at(0x84);
        store_vec(e, linear_at, linear);
        typed_call!(
            FAMILY,
            0x0056_16d0,
            crate::havok::keyframe::rigid_set_linear_velocity(
                e,
                Ptr::new(entity),
                Ptr::new(linear_at)
            )
        );
        let object_damping = e.mem.f32(this + 0x4c);
        let angular = mul_ps([object_damping; 4], load_vec(e, entity + 0x1c0));
        let angular_at = at(0x94);
        store_vec(e, angular_at, angular);
        typed_call!(
            FAMILY,
            0x0056_1800,
            crate::havok::keyframe::rigid_set_angular_velocity(
                e,
                Ptr::new(entity),
                Ptr::new(angular_at)
            )
        );
        typed_call!(FAMILY,0x00ca_0c40, crate::havok::contact_ops::support_21_adds_the_cross_product_to_the_base::adds_the_cross_product_to_the_base(e, Ptr::new(entity), Ptr::new(point), Ptr::new(relative)));
        let elasticity_step = f32::from_bits(store_float(rounded(
            x87_load32(e.mem.u32(this + 0x44)) * x87_m32(e.mem.u32(step + 0xc)),
        )));
        let scaled_difference = mul_ps([elasticity_step; 4], load_vec(e, difference));
        store_vec(e, direction, scaled_difference);
        let spring_damping = e.mem.f32(this + 0x40);
        let from_relative = mul_ps([spring_damping; 4], load_vec(e, relative));
        store_vec(e, direction, add_ps(from_relative, scaled_difference));
        typed_call!(
            FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                Ptr::new(impulse),
                Ptr::new(matrix_inverse),
                Ptr::new(direction)
            )
        );
        let mask = load_vec(e, NEGATION_MASK).map(|lane| lane.to_bits());
        let negated: Vec4 = {
            let lanes = load_vec(e, impulse);
            std::array::from_fn(|lane| f32::from_bits(lanes[lane].to_bits() ^ mask[lane]))
        };
        store_vec(e, impulse, negated);
        let squares = mul_ps(negated, negated);
        let length_squared = squares[2] + (squares[1] + squares[0]);
        let mass = store_float(f64::from(typed_call!(
            FAMILY,
            0x00c8_6430,
            crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(motion))
        )));
        let limit = store_float(rounded(
            rounded(x87_load32(e.mem.u32(step + 8)) * x87_m32(mass))
                * x87_m32(e.mem.u32(this + 0x48)),
        ));
        let limit_loaded = x87_load32(limit);
        let limit_squared = rounded(limit_loaded * limit_loaded);
        // `FCOM`: only an ordered "longer than the limit" scales the impulse.
        if x87_load32(length_squared.to_bits()) > limit_squared {
            let root = store_float(
                e.call(CI_SQRT, &args![x87_load32(length_squared.to_bits())])
                    .f64(),
            );
            let inverse = store_float(rounded(1.0 / x87_load32(root)));
            let factor = f32::from_bits(store_float(rounded(x87_load32(inverse) * x87_m32(limit))));
            let lanes = load_vec(e, impulse);
            store_vec(e, impulse, mul_ps([factor; 4], lanes));
        }
        typed_call!(
            FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, Ptr::new(entity))
        );
        e.vcall(entity + 0xe0, 0x50, &args![impulse, point]);
        let mut index = 0u32;
        while (index as i32) < (e.mem.u32(this + 0x58) as i32) {
            let callbacks = e.mem.u32(this + 0x54);
            let callback = e.mem.u32(callbacks.wrapping_add(index * 4));
            e.call(callback, &args![this, step, impulse]);
            index += 1;
        }
    });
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

fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("four lanes")),
        )
    })
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.into_iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(lane).expect("four lanes"),
            part.to_bits(),
        );
    }
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
