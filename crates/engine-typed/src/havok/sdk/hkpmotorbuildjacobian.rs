use engine_core::prelude::*;
fn clamp_unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}
fn copy_bits(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}
fn fld(e: &Engine, addr: u32) -> f64 {
    f64::from(x87_quiet(e.mem.f32(addr)))
}
const EPSILON: u32 = 0x010c_9300;
// Typed from 00dcfff0
pub fn hk_calc_motor_data(e: &mut Engine, motor: Ptr, input: Ptr, output: Ptr) {
    let (motor, input, output) = (motor.addr(), input.addr(), output.addr());
    let kind = i32::from(e.mem.u8(motor + 8) as i8);
    let block = e.mem.u32(input + 4);
    let words: [u32; 6] = match kind {
        1 => {
            let speed = fld(e, input + 0x14);
            let block_factor = fld(e, block + 0xc);
            let reached = crate::native::to_float((fld(e, motor + 0x1c) * speed) * block_factor);
            let difference = crate::native::to_float(speed - f64::from(reached));
            let step = crate::native::to_float(fld(e, motor + 0x20) * block_factor);
            let moved = if step < difference.abs() {
                let step = if 0.0 < difference { step } else { -step };
                crate::native::to_float(f64::from(reached) + f64::from(step))
            } else {
                crate::native::to_float(speed)
            };
            let magnitude = f64::from(crate::native::to_float(speed).abs());
            let margin = fld(e, input + 0xc);
            let lower = crate::native::to_float((-magnitude) - margin);
            let upper = crate::native::to_float(magnitude - margin);
            let limited = if moved < lower {
                lower
            } else if upper < moved {
                upper
            } else {
                moved
            };
            let shifted = crate::native::to_float(
                (f64::from(limited) + fld(e, input + 0x10)) * fld(e, block + 0x10),
            );
            let axis = copy_bits(e, motor + 0x10);
            [
                copy_bits(e, input + 0xc),
                shifted.to_bits(),
                axis,
                axis ^ 0x8000_0000,
                copy_bits(e, motor + 0x14),
                copy_bits(e, motor + 0x18),
            ]
        }
        2 => {
            let shifted = if e.mem.u8(motor + 0x1c) == 0 {
                copy_bits(e, motor + 0x18)
            } else {
                crate::native::to_float(
                    (fld(e, input + 0x14) + fld(e, input + 0x10)) * fld(e, block + 0x10),
                )
                .to_bits()
            };
            [
                copy_bits(e, input + 0xc),
                shifted,
                copy_bits(e, motor + 0x10),
                copy_bits(e, motor + 0xc),
                copy_bits(e, motor + 0x14),
                copy_bits(e, motor + 0x14),
            ]
        }
        3 => {
            let total = crate::native::to_float(fld(e, input + 0x14) + fld(e, input + 0x10));
            let inverse = crate::native::to_float(1.0 / fld(e, input));
            let scale = f64::from(x87_quiet(e.mem.f32(block)));
            let first = ((fld(e, motor + 0x14) * scale) * scale) * f64::from(inverse);
            let second = f64::from(inverse) * (scale * fld(e, motor + 0x18));
            [
                total.to_bits(),
                0,
                copy_bits(e, motor + 0x10),
                copy_bits(e, motor + 0xc),
                clamp_unit(crate::native::to_float(first)).to_bits(),
                clamp_unit(crate::native::to_float(second)).to_bits(),
            ]
        }
        4 => {
            let target = e.mem.u32(motor + 0x14);
            e.call(target, &args![motor, input, output]);
            return;
        }
        _ => return,
    };
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(
            output + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
}

// Typed from 00dd03c0
pub fn hk1d_linear_velocity_motor_commit_jacobian(
    e: &mut Engine,
    block: Ptr,
    state: Ptr,
    begin: Ptr,
    cursor: Ptr,
) {
    let (block, state) = (block.addr(), state.addr());
    let product = fld(e, state + 8) * fld(e, block);
    e.mem
        .set_f32(begin.addr() + 0xc, crate::native::to_float(product));
    let record = e.mem.u32(cursor.addr());
    let epsilon: f64 = e.global(EPSILON);
    let first = crate::native::to_float(fld(e, record) + epsilon);
    e.mem.set_f32(record, first);
    e.mem.set_u8(record, 0xa);
    e.mem.set_u32(cursor.addr(), record + 0x50);
    let scale = fld(e, state + 4);
    e.mem.set_f32(
        record + 0x30,
        crate::native::to_float(fld(e, block + 8) * scale),
    );
    e.mem.set_f32(
        record + 0x34,
        crate::native::to_float(fld(e, block + 0xc) * scale),
    );
    for (to, from) in [(0x38, 4), (0x3c, 0x10), (0x40, 0x14)] {
        let bits = copy_bits(e, block + from);
        e.mem.set_u32(record + to, bits);
    }
}
