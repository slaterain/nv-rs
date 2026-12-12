use engine_core::prelude::*;
const LENGTH_EPSILON: u32 = 0x0104_da4c;
// Typed from 00ce1500
pub fn length_flag_compares_with_the_epsilon(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let lanes: [f32; 4] = std::array::from_fn(|lane| {
        e.mem
            .f32(this.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"))
    });
    let squares: [f32; 4] = std::array::from_fn(|lane| lanes[lane] * lanes[lane]);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let epsilon = x87_load32(e.mem.u32(LENGTH_EPSILON));
    // FCOMP: C0 is set when the constant is below the length, C2 when unordered.
    let longer = epsilon < f64::from(length);
    e.mem.set_u8(out.addr(), u8::from(longer));
    out
}
