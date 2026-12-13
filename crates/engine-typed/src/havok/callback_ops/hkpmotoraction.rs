use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const HALF: u32 = 0x0101_6248;
const MOTOR_ACTION_VTABLE: u32 = 0x010d_0944;
const THREE: u32 = 0x0101_7718;
const UNARY_ACTION_CONSTRUCT: u32 = 0x00d2_b260;
const ZERO: u32 = 0x0101_1d78;
// Typed from 00d4d720
pub fn hkp_motor_action_hkp_motor_action(
    e: &mut Engine,
    this: Ptr,
    entity: u32,
    axis: Ptr,
    target: u32,
    gain: u32,
) -> Ptr {
    let base = this.addr();
    e.call(UNARY_ACTION_CONSTRUCT, &args![this, entity, 0u32]);
    e.mem.set_u32(base, MOTOR_ACTION_VTABLE);
    let mut lanes = [0f32; 4];
    for (index, lane) in lanes.iter_mut().enumerate() {
        *lane = e
            .mem
            .f32(axis.addr() + 4 * u32::try_from(index).expect("index fits in a game word"));
    }
    let zero = e.mem.f32(ZERO);
    let three = e.mem.f32(THREE);
    let half = e.mem.f32(HALF);
    e.mem.set_u32(base + 0x30, x87_quiet_bits(target));
    e.mem.set_u32(base + 0x34, x87_quiet_bits(gain));
    e.mem.set_u8(base + 0x38, 1);
    let squares = lanes.map(|lane| lane * lane);
    let length = (squares[3] + squares[1]) + (squares[2] + squares[0]);
    let estimate = rsqrt_estimate(length);
    let scaled = length * estimate * estimate;
    let factor = half * estimate * (three - scaled);
    let factor = if length == zero { 0.0 } else { factor };
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            base + 0x20 + 4 * u32::try_from(index).expect("index fits in a game word"),
            factor * lane,
        );
    }
    this
}
