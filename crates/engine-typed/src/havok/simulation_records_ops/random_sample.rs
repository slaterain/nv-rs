use engine_core::prelude::*;

// Typed from 00e62ac0
/// The caller uses both the next seed in EAX and the scaled sample in ST0.
pub fn advance_sample(e: &mut Engine, words: &[u32]) -> Ret {
    let next = words[0].wrapping_mul(0x3e39_b193);
    let sample = 0x3039u32.wrapping_sub(next) & 0x7fff_ffff;
    let scaled = f64::from(sample) * e.mem.f64(0x0102_29b8);
    let rounded = if crate::native::float_precision() {
        crate::native::round_to_24_bits(scaled)
    } else {
        scaled
    };
    Ret {
        eax: next,
        st0: f64::from(crate::native::to_float(rounded)),
        ..Ret::default()
    }
}
