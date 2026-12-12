use engine_core::prelude::*;
const HALF: u32 = 0x0101_1588;
const UNSET_SLOT: u32 = 0x0102_efc4;
// Typed from 00c6c720
pub fn an_unset_slot_takes_the_value(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    let slot = this
        .addr()
        .wrapping_add(0x50)
        .wrapping_add(index.wrapping_mul(4));
    let unset: f32 = e.global(UNSET_SLOT);
    let old = e.mem.f32(slot);
    if old == unset {
        // FLD / FSTP: a signalling NaN comes back quiet.
        e.mem.set_f32(slot, x87_quiet(value));
        return;
    }
    // FADD into a stack float (rounded to single), then FMUL by the double 0.5.
    let sum = crate::native::to_float(old as f64 + value as f64);
    let half: f64 = e.global(HALF);
    e.mem
        .set_f32(slot, crate::native::to_float(sum as f64 * half));
}
