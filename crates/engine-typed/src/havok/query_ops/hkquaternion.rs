use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VECTOR_SIGN_BITS: u32 = 0x010c_4c00;
type Vec4 = [f32; 4];
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.into_iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            part.to_bits(),
        );
    }
}
fn sum_three(x: Vec4) -> f32 {
    x[2] + (x[1] + x[0])
}
// Typed from 00cb2ca0
pub fn hk_quaternion_decompose_rest_axis(
    e: &mut Engine,
    this: Ptr,
    axis: Ptr,
    rest: Ptr,
    angle: Ptr,
) {
    let q = load_vec(e, this.addr());
    store_vec(e, rest.addr(), q);
    typed_call!(
        FAMILY,
        0x00cb_2a50,
        crate::havok::link_ops::hkquaternion::hk_quaternion_remove_axis_component(e, rest, axis)
    );
    let signs = load_vec(e, VECTOR_SIGN_BITS);
    let rest_value = load_vec(e, rest.addr());
    let conjugate: Vec4 = std::array::from_fn(|lane| {
        f32::from_bits(rest_value[lane].to_bits() ^ signs[lane].to_bits())
    });
    e.with_stack(0x20, |e, frame| {
        let result = frame.addr();
        let operand = frame.addr() + 0x10;
        store_vec(e, operand, conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(e, Ptr::new(result), Ptr::new(operand), this)
        );
        let twist = store_float(f64::from(typed_call!(
            FAMILY,
            0x00c7_4c20,
            crate::havok::maths::quaternion_angle(e, Ptr::new(result))
        )));
        let twist_bits = x87_quiet_bits(twist);
        e.mem.set_u32(angle.addr(), twist_bits);
        let result_value = load_vec(e, result);
        let a = load_vec(e, axis.addr());
        let w = result_value[3];
        let dot = sum_three(mul_ps(a, result_value));
        if w * dot < 0.0 {
            e.mem.set_u32(angle.addr(), twist_bits ^ 0x8000_0000);
        }
    });
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
