use engine_core::prelude::*;
const SCALE_FLOAT: u32 = 0x010c_d644;
// Typed from 00df3170
pub fn the_word_differences_become_floats(e: &mut Engine, source: u32, destination: u32) {
    let scale = x87_quiet(e.mem.f32(SCALE_FLOAT));
    let word = |e: &Engine, index: u32| f32::from(e.mem.u16(source + 2 * index));
    // The high halves are all 0 (`CVTDQ2PS` gives +0.0), multiplied by `k`.
    let high_times_scale = 0.0f32 * scale;
    for lane in 0..4 {
        let upper = high_times_scale + word(e, lane + 4);
        let lower = high_times_scale + word(e, lane);
        e.mem.set_f32(destination + 4 * lane, upper - lower);
    }
}
