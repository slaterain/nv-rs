use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn close_to_one(e: &Engine, sum: f32, epsilon: f32) -> bool {
    let one: f64 = e.global(ONE);
    let difference = rounded(x87_load32(sum.to_bits()) - one);
    let magnitude = x87_load32(store_float(difference)).abs();
    let kept = x87_load32(store_float(magnitude));
    x87_load32(epsilon.to_bits()) > kept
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
type Lanes = [f32; 4];
const ONE: u32 = 0x0101_2070;
// Typed from 00c7f520
pub fn hk_vector4_is_normalized3(e: &mut Engine, this: Ptr, out: Ptr, epsilon: f32) -> Ptr {
    let finite = e.with_stack(4, |e, flag| {
        typed_call!(
            FAMILY,
            0x00c7_f4e0,
            crate::havok::service_ops::hkvector4::hk_vector4_is_ok3(e, this, flag)
        )
        .cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    let normalized = if finite {
        let squares = mul(load(e, this.addr()), load(e, this.addr()));
        close_to_one(e, squares[2] + (squares[1] + squares[0]), epsilon)
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(normalized));
    out
}

// Typed from 00c7f5b0
pub fn check_unit_vector(e: &mut Engine, this: Ptr, out: Ptr, epsilon: f32) -> Ptr {
    let finite = e.with_stack(4, |e, flag| {
        typed_call!(FAMILY,0x00c7_f500, crate::havok::service_ops::hkvector4::is_ok3_and_the_four_lane_form_differ_in_the_last_lane(e, this, flag)).cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    let normalized = if finite {
        let squares = mul(load(e, this.addr()), load(e, this.addr()));
        let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        close_to_one(e, sum, epsilon)
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(normalized));
    out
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
