use engine_core::prelude::*;
const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;
const SQUARE_ROOT: u32 = 0x00ec_6040;
fn lanes(e: &Engine, at: u32) -> Lanes {
    [0u32, 1, 2, 3].map(|lane| e.mem.f32(at + lane * 4))
}
fn store(e: &mut Engine, at: u32, value: Lanes) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_u32(
            at + u32::try_from(lane).expect("index fits in a game word") * 4,
            word.to_bits(),
        );
    }
}
fn yzx(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn zxy(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
type Lanes = [f32; 4];
// Typed from 00d4e480
pub fn rotates_the_first_vector_about_the_second(e: &mut Engine, this: Ptr, angle: f32) {
    let me = this.addr();
    let wide = e
        .call(CRT_SECOND_TRIG, &args![x87_load32(angle.to_bits())])
        .f64();
    // FSTP / FLD / FSTP / FLD of the result: a float round trip, twice.
    let sine_bits = store_float(x87_load32(store_float(wide)));
    let sine = x87_load32(sine_bits);
    let remainder = rounded(1.0 - rounded(sine * sine));
    let remainder_bits = store_float(remainder);
    let root = e
        .call(SQUARE_ROOT, &args![x87_load32(remainder_bits)])
        .f64();
    let cosine_bits = store_float(x87_load32(store_float(root)));
    let (s, r) = (f32::from_bits(sine_bits), f32::from_bits(cosine_bits));
    let v2 = lanes(e, me + 0x150);
    let v1 = lanes(e, me + 0x140);
    let positive = [0usize, 1, 2, 3].map(|lane| yzx(v2)[lane] * zxy(v1)[lane]);
    let negative = [0usize, 1, 2, 3].map(|lane| zxy(v2)[lane] * yzx(v1)[lane]);
    let cross = [0usize, 1, 2, 3].map(|lane| (positive[lane] - negative[lane]) * s);
    let v1_again = lanes(e, me + 0x140);
    let q = [0usize, 1, 2, 3].map(|lane| cross[lane] + r * v1_again[lane]);
    store(e, me + 0x100, q);
    let v2 = lanes(e, me + 0x150);
    let positive = [0usize, 1, 2, 3].map(|lane| yzx(v2)[lane] * zxy(q)[lane]);
    let negative = [0usize, 1, 2, 3].map(|lane| zxy(v2)[lane] * yzx(q)[lane]);
    let result = [0usize, 1, 2, 3].map(|lane| negative[lane] - positive[lane]);
    store(e, me + 0x120, result);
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
