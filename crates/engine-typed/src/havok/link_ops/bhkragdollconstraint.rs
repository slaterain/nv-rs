use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;
const CINFO_LOAD_MOTOR: u32 = 0x00c8_a330;
const DATA_SET_MOTOR_0: u32 = 0x00cd_ea70;
const DATA_SET_MOTOR_1: u32 = 0x00cd_eab0;
const DATA_SET_MOTOR_2: u32 = 0x00cd_ea90;
const DEFAULT_FRICTION_TORQUE: u32 = 0x0101_6410;
const HALF: u32 = 0x0101_6248;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn normalise_vector(e: &mut Engine, at: u32, zero: f32, three: f32, half: f32) {
    let lanes = [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ];
    let squares = lanes.map(|lane| lane * lane);
    let sum = squares[2] + (squares[1] + squares[0]);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let factor = if sum == zero {
        0.0
    } else {
        (half * estimate) * step
    };
    for (index, lane) in lanes.iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(index).expect("index fits in a game word"),
            factor * lane,
        );
    }
}
fn stream_transfer(e: &mut Engine, owner: u32, field: u32, slot: u32, buffer: u32, size: u32) {
    let stream = e.mem.u32(owner + field);
    let callback = e.mem.u32(stream + slot);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), size);
        let done = e
            .call(callback, &args![stream, buffer, size, count, 1u32])
            .u32();
        let position = e.mem.u32(stream + 4);
        e.mem.set_u32(stream + 4, position.wrapping_add(done));
    });
}
// Typed from 00cc6b80
pub fn hk_ragdoll_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, reader: Ptr) {
    e.call(CINFO_LOAD_BINARY, &args![this, reader]);
    let data = e.mem.u32(this.addr() + 4);
    let owner = reader.addr();
    for (offset, size) in [
        (0x20, 0x40),
        (0x60, 0x40),
        (0x11c, 4),
        (0x12c, 4),
        (0x130, 4),
        (0x104, 4),
        (0x108, 4),
        (0xf8, 4),
    ] {
        stream_transfer(e, owner, 0x24c, 8, data + offset, size);
    }
    if e.mem.f32(data + 0xf8) == 0.0 {
        let torque = x87_quiet_bits(e.global::<u32>(DEFAULT_FRICTION_TORQUE));
        e.mem.set_u32(data + 0xf8, torque);
    }
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    for offset in [0x30, 0x20, 0x70, 0x60] {
        normalise_vector(e, data + offset, zero, three, half);
    }
    if e.mem.u32(owner + 4) > 0x1d {
        let motor = e.call(CINFO_LOAD_MOTOR, &args![this, reader]).u32();
        e.call(DATA_SET_MOTOR_0, &args![data, motor]);
        e.call(DATA_SET_MOTOR_1, &args![data, motor]);
        e.call(DATA_SET_MOTOR_2, &args![data, motor]);
        if motor != 0 {
            stream_transfer(e, owner, 0x24c, 8, data + 0xa2, 1);
            e.call(REMOVE_REFERENCE, &args![motor]);
        }
    }
}
