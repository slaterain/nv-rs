use crate::havok::FAMILY;
use engine_core::typed_call;
// Export solver rows and accumulate limit records for the active constraint.
use engine_core::prelude::*;
type Lanes = [u32; 4];
const COMMAND_SIZES: u32 = 0x011b_9414;
const COMMAND_IMPULSES: u32 = 0x011b_9434;
const ONE_AND_A_HALF: u32 = 0x0101_6ff0;
const LIMIT_FRACTION: u32 = 0x0106_d508;
const INFO_DAMP_DIV_TAU: u32 = 0x50;
const INFO_DAMP_DIV_FRICTION_TAU: u32 = 0x58;
const INFO_DELTA_TIME: u32 = 0x10c;
const INFO_NUM_STEPS: u32 = 0x114;
const FRAME_SIZE: u32 = 0x210;
fn sse_lane(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
fn sse_add(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a + b)
}
fn sse_sub(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a - b)
}
fn sse_mul(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a * b)
}
fn subps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_sub(dest[lane], source[lane]))
}
fn mulps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_mul(dest[lane], source[lane]))
}
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
        e.mem.u32(address.wrapping_add(12)),
    ]
}
fn store_lanes(e: &mut Engine, address: u32, lanes: Lanes) {
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(index).expect("lane offset")),
            lane,
        );
    }
}
struct Constants {
    /// `[ESP+0x60]`: `m_dampDivTau * m_deltaTime`, as stored (a `float` memory operand).
    tau_dt: u32,
    /// `ST3` at the loop head: `m_dampDivFrictionTau * m_deltaTime`, stored and reloaded.
    friction_dt: f64,
    /// `ST2`: `m_numSteps * m_deltaTime`, stored and reloaded.
    steps_dt: f64,
    /// `ST1`: `m_deltaTime`, stored and reloaded.
    delta_time: f64,
    /// `ST0`: the `double` at `01016ff0`.
    one_and_a_half: f64,
}

/// `FLD dword`.
fn fld(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// A `float` memory operand of an x87 arithmetic instruction.
fn m32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

/// `FLD dword [source]; FSTP dword [dest]`: the float copied, a signalling NaN quieted.
fn copy_float(e: &mut Engine, dest: u32, source: u32) {
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(dest, bits);
}

/// `FSTP dword` then `FLD dword` of the same slot.
fn spill(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

/// `ADDPS dest, source`.
fn addps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_add(dest[lane], source[lane]))
}

/// The horizontal sum of the first three lanes the exe forms with `SHUFPS 0x55`, `ADDSS`,
/// `SHUFPS 0xAA`, `ADDSS`: `z + (y + x)`, as the bits `MOVSS` stores.
fn sum3(lanes: Lanes) -> u32 {
    sse_add(lanes[2], sse_add(lanes[1], lanes[0]))
}

/// `FLD sum; FMUL ST(steps); FSTP tmp; FSUB tmp`: `head - round(sum * steps_dt)`.
fn minus_rounded(head: f64, sum: u32, steps_dt: f64) -> f64 {
    let product = x87_store32(x87_mul(x87_load32(sum), steps_dt));
    x87_sub(head, x87_m32(product))
}

/// `FLD sum; FMUL ST(steps); FSUBP`: `head - sum * steps_dt`, the product kept on the stack.
fn minus_on_stack(head: f64, sum: u32, steps_dt: f64) -> f64 {
    x87_sub(head, x87_mul(x87_load32(sum), steps_dt))
}

/// The x87 condition bits `FCOM` leaves in `AH` (`C0` = 0x01, `C2` = 0x04, `C3` = 0x40).
fn fcom(st0: f64, source: f64) -> u8 {
    match st0.partial_cmp(&source) {
        None => 0x45,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        Some(std::cmp::Ordering::Greater) => 0x00,
    }
}

/// `TEST AH,0x5` then `JP`: the parity flag of `C0 | C2` (set for none or both).
fn parity_even(status: u8) -> bool {
    matches!(status & 0x05, 0x00 | 0x05)
}

/// The common row (`00def84f`): the velocity of `row` (`+0` linear, `+0x10` with body A's
/// angular, `+0x20` with body B's angular, `+0xC` the target) against the bodies; writes the
/// impulse and `target * tau_dt - velocity * steps_dt` to `out`.
fn plain_row(e: &mut Engine, k: &Constants, row: u32, a: u32, b: u32, impulse: u32, out: u32) {
    let head = x87_mul(fld(e, row + 0xc), x87_m32(k.tau_dt));
    let by_b = mulps(load_lanes(e, b + 0x50), load_lanes(e, row + 0x20));
    let by_a = mulps(load_lanes(e, a + 0x50), load_lanes(e, row + 0x10));
    let head = spill(head);
    let angular = addps(by_b, by_a);
    let linear = subps(load_lanes(e, a + 0x40), load_lanes(e, b + 0x40));
    let linear = mulps(linear, load_lanes(e, row));
    copy_float(e, out, impulse);
    let sum = sum3(addps(angular, linear));
    let value = minus_rounded(head, sum, k.steps_dt);
    e.mem.set_u32(out + 4, x87_store32(value));
}

/// A record (`[ESP+0x58]`): a 16-bit zero, the 16-bit kind, the tag word of the current
/// header and one more word.
fn put_record(e: &mut Engine, record: u32, kind: u16, tag: u32, word: u32) {
    e.mem.set_u16(record, 0);
    e.mem.set_u16(record + 2, kind);
    e.mem.set_u32(record + 4, tag);
    e.mem.set_u32(record + 8, word);
}

/// One limit of command `0x1f` (`00df04b7` / `00df0517`):
/// `round(round(limit / denominator) * m_deltaTime / divisor * 1.5)`.
fn friction_limit(
    e: &Engine,
    k: &Constants,
    info: u32,
    limit: u32,
    denominator: u32,
    divisor: u32,
) -> f64 {
    let value = spill(x87_div(fld(e, limit), m32(e, denominator)));
    let value = x87_mul(value, m32(e, info + INFO_DELTA_TIME));
    let value = x87_div(value, m32(e, divisor));
    spill(x87_mul(value, k.one_and_a_half))
}

// Typed from 00def570
pub fn export_rows(e: &mut Engine, info: u32, impulses: u32, schema: u32, bodies: u32) {
    let tau_dt = x87_store32(x87_mul(
        fld(e, info + INFO_DAMP_DIV_TAU),
        m32(e, info + INFO_DELTA_TIME),
    ));
    let friction_dt = x87_store32(x87_mul(
        fld(e, info + INFO_DAMP_DIV_FRICTION_TAU),
        m32(e, info + INFO_DELTA_TIME),
    ));
    let steps = e.mem.i32(info + INFO_NUM_STEPS);
    let steps_dt = x87_store32(x87_mul(f64::from(steps), m32(e, info + INFO_DELTA_TIME)));
    let delta_time = x87_store32(fld(e, info + INFO_DELTA_TIME));
    let mut k = Constants {
        tau_dt,
        friction_dt: x87_load32(friction_dt),
        steps_dt: x87_load32(steps_dt),
        delta_time: x87_load32(delta_time),
        one_and_a_half: x87_load64(e.mem.u64(ONE_AND_A_HALF)),
    };
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let copy_a = frame + 0x110;
        let copy_b = frame + 0x190;

        let mut cursor = schema;
        let mut impulses = impulses;
        let mut out = 0u32;
        let mut body_a = 0u32;
        let mut body_b = 0u32;
        let mut stride = 0u32;
        let mut count = 0u32;
        let mut tag = 0u32;
        let mut record = schema.wrapping_add(0x10);
        let mut over_limit = false;
        let table = |e: &Engine, base: u32, command: i8| -> u32 {
            u32::from(e.mem.u8(base.wrapping_add(i32::from(command) as u32)))
        };
        loop {
            let command = e.mem.i8(cursor);
            let row = cursor;
            match command {

                0 => break,

                1 => {
                    stride = u32::from(e.mem.u8(row + 1));
                    out = e.mem.u32(row + 8);
                    let next_tag = e.mem.u32(row + 0xc);
                    body_a = (u32::from(e.mem.u16(row + 4)) << 7).wrapping_add(bodies);
                    body_b = (u32::from(e.mem.u16(row + 6)) << 7).wrapping_add(bodies);
                    cursor = row + 0x10;
                    tag = next_tag;
                    if out == 0 {
                        let mut next = e.mem.i8(cursor);
                        while next > 4 && next < 0x1c {
                            let consumed = table(e, COMMAND_IMPULSES, next);
                            let size = table(e, COMMAND_SIZES, next);
                            next = e.mem.i8(cursor.wrapping_add(size));
                            cursor = cursor.wrapping_add(size);
                            impulses = impulses.wrapping_add(consumed * 4);
                        }
                    }
                }

                2 => cursor = cursor.wrapping_add(e.mem.u32(row + 4)),

                3 => {
                    let steps = u32::from(e.mem.u8(row + 4));
                    let stride_word = i32::from(i16::from_le_bytes(stride.to_le_bytes()[..2].try_into().unwrap())) as u32;
                    out = out.wrapping_add(steps.wrapping_mul(stride_word));
                    cursor = row + 0x10;
                }

                5..=8 | 0x10..=0x13 => {
                    match command {
                        7 | 8 => cursor = row + 0x40,
                        6 => {
                            let magnitude = x87_store32(fld(e, impulses).abs());
                            cursor = row + 0x30;
                            let fraction = f64::from_bits(e.mem.u64(LIMIT_FRACTION));
                            let limit = x87_mul(fld(e, row + 0x2c), fraction);
                            if !parity_even(fcom(limit, x87_load32(magnitude))) {
                                over_limit = true;
                            }
                            if e.mem.i8(cursor) != 6 && over_limit {
                                let at = record;
                                count = count.wrapping_add(1);
                                record = record.wrapping_add(0x10);
                                put_record(e, at, 0, tag, 0);
                                over_limit = false;
                            }
                        }
                        0x12 | 0x13 => {
                            let impulse = fld(e, impulses);
                            let fraction = f64::from_bits(e.mem.u64(LIMIT_FRACTION));
                            let limit = x87_mul(fld(e, row + 0x2c), fraction);
                            cursor = row + 0x30;
                            if !parity_even(fcom(spill(limit), impulse)) {
                                let at = record;
                                count = count.wrapping_add(1);
                                record = record.wrapping_add(0x10);
                                put_record(e, at, 1, tag, out);
                            }
                        }
                        _ => cursor = row + 0x30,
                    }
                    plain_row(e, &k, row, body_a, body_b, impulses, out);
                    out = out.wrapping_add(stride);
                    impulses = impulses.wrapping_add(4);
                }

                9 | 0xa => {
                    let scale = x87_quiet_bits(e.mem.u32(impulses + 4));
                    let kind = if command == 0xa {
                        cursor = row + 0x50;
                        let target = x87_add(fld(e, impulses + 8), m32(e, row + 0xc));
                        e.mem.set_u32(row + 0xc, x87_store32(target));
                        e.mem.i8(row)
                    } else {
                        cursor = row + 0x40;
                        command
                    };
                    let next_impulses =
                        impulses.wrapping_add(table(e, COMMAND_IMPULSES, kind) * 4);
                    let head = x87_mul(fld(e, row + 0xc), x87_m32(k.tau_dt));
                    let by_b = mulps(load_lanes(e, body_b + 0x50), load_lanes(e, row + 0x20));
                    let by_a = mulps(load_lanes(e, body_a + 0x50), load_lanes(e, row + 0x10));
                    let head = spill(head);
                    let angular = addps(by_b, by_a);
                    let linear =
                        subps(load_lanes(e, body_a + 0x40), load_lanes(e, body_b + 0x40));
                    let linear = mulps(linear, load_lanes(e, row));
                    copy_float(e, out, impulses);
                    impulses = next_impulses;
                    let sum = sum3(addps(angular, linear));
                    let value = spill(minus_rounded(head, sum, k.steps_dt));
                    let value = x87_mul(value, x87_m32(scale));
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                }

                0xb => {
                    let head = fld(e, row + 0xc);
                    let by_b = mulps(load_lanes(e, body_b + 0x50), load_lanes(e, row + 0x30));
                    let by_a = mulps(load_lanes(e, body_a + 0x50), load_lanes(e, row + 0x20));
                    let angular = addps(by_b, by_a);
                    let linear_b =
                        mulps(load_lanes(e, body_b + 0x40), load_lanes(e, row + 0x10));
                    let linear_a = mulps(load_lanes(e, body_a + 0x40), load_lanes(e, row));
                    copy_float(e, out, impulses);
                    let head = spill(x87_mul(spill(head), x87_m32(k.tau_dt)));
                    let linear = subps(linear_a, linear_b);
                    let sum = sum3(addps(angular, linear));
                    cursor = row + 0x40;
                    let value = minus_rounded(head, sum, k.steps_dt);
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                    impulses = impulses.wrapping_add(4);
                }

                0xc | 0xd => {
                    cursor = row + if command == 0xc { 0x20 } else { 0x30 };
                    let head = spill(fld(e, row + 0x1c));
                    let by_b = mulps(load_lanes(e, body_b + 0x50), load_lanes(e, row + 0x10));
                    copy_float(e, out, impulses);
                    let by_a = mulps(load_lanes(e, body_a + 0x50), load_lanes(e, row));
                    let sum = sum3(addps(by_b, by_a));
                    let head = x87_mul(head, k.delta_time);
                    let value = minus_on_stack(head, sum, k.steps_dt);
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                    impulses = impulses.wrapping_add(4);
                }

                0xe | 0xf => {
                    let scale = x87_quiet_bits(e.mem.u32(impulses + 4));
                    let kind = if command == 0xf {
                        cursor = row + 0x40;
                        let target = x87_add(fld(e, impulses + 8), m32(e, row + 0x1c));
                        e.mem.set_u32(row + 0x1c, x87_store32(target));
                        e.mem.i8(row)
                    } else {
                        cursor = row + 0x30;
                        command
                    };
                    let next_impulses =
                        impulses.wrapping_add(table(e, COMMAND_IMPULSES, kind) * 4);
                    let head = spill(fld(e, row + 0x1c));
                    let by_b = mulps(load_lanes(e, body_b + 0x50), load_lanes(e, row + 0x10));
                    copy_float(e, out, impulses);
                    let by_a = mulps(load_lanes(e, body_a + 0x50), load_lanes(e, row));
                    impulses = next_impulses;
                    let sum = sum3(addps(by_b, by_a));
                    let head = x87_mul(head, k.delta_time);
                    let value = spill(minus_on_stack(head, sum, k.steps_dt));
                    let value = x87_mul(value, x87_m32(scale));
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                }

                0x14 | 0x15 => {
                    let b_angular = load_lanes(e, body_b + 0x50);
                    let a_angular = load_lanes(e, body_a + 0x50);
                    let target = fld(e, row + 0xc);
                    let tau = x87_load32(k.tau_dt);
                    let linear =
                        subps(load_lanes(e, body_a + 0x40), load_lanes(e, body_b + 0x40));
                    let first_head = x87_mul(target, tau);
                    let by_b = mulps(load_lanes(e, row + 0x20), b_angular);
                    let by_a = mulps(load_lanes(e, row + 0x10), a_angular);
                    let first = addps(by_a, by_b);
                    let first_head = spill(first_head);
                    let first = addps(first, mulps(load_lanes(e, row), linear));
                    let second_head = spill(x87_mul(tau, m32(e, row + 0x3c)));
                    let first_sum = sum3(first);
                    let second_a = mulps(load_lanes(e, row + 0x40), a_angular);
                    let second_b = mulps(load_lanes(e, row + 0x50), b_angular);
                    let second_linear = load_lanes(e, row + 0x30);
                    copy_float(e, out, impulses);
                    let value = minus_rounded(first_head, first_sum, k.steps_dt);
                    let second = addps(second_a, second_b);
                    let second = addps(second, mulps(linear, second_linear));
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                    copy_float(e, out, impulses + 4);
                    let second_sum = sum3(second);
                    cursor = row + 0x70;
                    let value = minus_rounded(second_head, second_sum, k.steps_dt);
                    e.mem.set_u32(out + 4, x87_store32(value));
                    out = out.wrapping_add(stride);
                    impulses = impulses.wrapping_add(8);
                }

                0x16 => {
                    let scale = x87_quiet_bits(e.mem.u32(impulses + 8));
                    let b_angular = load_lanes(e, body_b + 0x50);
                    let a_angular = load_lanes(e, body_a + 0x50);
                    let linear =
                        subps(load_lanes(e, body_a + 0x40), load_lanes(e, body_b + 0x40));
                    let first_head = spill(x87_mul(fld(e, row + 0xc), k.friction_dt));
                    let by_b = mulps(load_lanes(e, row + 0x20), b_angular);
                    let by_a = mulps(load_lanes(e, row + 0x10), a_angular);
                    let first = addps(by_a, by_b);
                    let first = addps(first, mulps(load_lanes(e, row), linear));
                    let second_head = x87_store32(x87_mul(fld(e, row + 0x3c), k.friction_dt));
                    let second_impulse = x87_quiet_bits(e.mem.u32(impulses + 4));
                    let first_sum = sum3(first);
                    let second_a = mulps(load_lanes(e, row + 0x40), a_angular);
                    let second_b = mulps(load_lanes(e, row + 0x50), b_angular);
                    let second_linear = load_lanes(e, row + 0x30);
                    let dest = e.mem.u32(row + 0x68);
                    copy_float(e, dest, impulses);
                    let first_value = spill(minus_rounded(first_head, first_sum, k.steps_dt));
                    let second = addps(second_a, second_b);
                    let second = addps(second, mulps(linear, second_linear));
                    let second_sum = sum3(second);
                    let scale_value = x87_load32(scale);
                    cursor = row + 0x70;
                    impulses = impulses.wrapping_add(0xc);
                    let first_scaled = x87_store32(x87_mul(first_value, scale_value));
                    e.mem.set_u32(dest + 4, first_scaled);
                    e.mem.set_u32(dest + 8, second_impulse);
                    let second_value =
                        minus_rounded(x87_load32(second_head), second_sum, k.steps_dt);
                    let second_value = x87_mul(scale_value, x87_m32(x87_store32(second_value)));
                    e.mem.set_u32(dest + 0xc, x87_store32(second_value));
                }

                0x17 => {
                    let scale = x87_quiet_bits(e.mem.u32(impulses + 0xc));
                    let dest = e.mem.u32(row + 0x8c);
                    let a_angular = load_lanes(e, body_a + 0x50);
                    let second_head = x87_store32(x87_mul(fld(e, row + 0x3c), k.friction_dt));
                    let b_angular = load_lanes(e, body_b + 0x50);
                    let linear =
                        subps(load_lanes(e, body_a + 0x40), load_lanes(e, body_b + 0x40));
                    let third_target = x87_quiet_bits(e.mem.u32(row + 0x7c));
                    let first_head = fld(e, row + 0xc);
                    let by_a = mulps(load_lanes(e, row + 0x10), a_angular);
                    let first_head = spill(x87_mul(first_head, k.friction_dt));
                    let by_b = mulps(load_lanes(e, row + 0x20), b_angular);
                    let first = addps(by_a, by_b);
                    let first = addps(first, mulps(load_lanes(e, row), linear));
                    let first_sum = sum3(first);
                    let second_a = mulps(load_lanes(e, row + 0x40), a_angular);
                    let second_b = mulps(load_lanes(e, row + 0x50), b_angular);
                    let second = addps(second_a, second_b);
                    let first_value = spill(minus_rounded(first_head, first_sum, k.steps_dt));
                    let second = addps(second, mulps(load_lanes(e, row + 0x30), linear));
                    let second_sum = sum3(second);
                    let scale_value = x87_load32(scale);
                    let first_scaled = x87_store32(x87_mul(first_value, scale_value));
                    let second_impulse = x87_quiet_bits(e.mem.u32(impulses + 4));
                    let third_a = mulps(a_angular, load_lanes(e, row + 0x60));
                    let third_b = mulps(load_lanes(e, row + 0x70), b_angular);
                    let third = addps(third_b, third_a);
                    copy_float(e, dest, impulses);
                    e.mem.set_u32(dest + 4, first_scaled);
                    let third_sum = sum3(third);
                    cursor = row + 0x90;
                    let third_impulse = impulses.wrapping_add(8);
                    impulses = impulses.wrapping_add(0x10);
                    e.mem.set_u32(dest + 8, second_impulse);
                    let second_value = spill(minus_rounded(
                        x87_load32(second_head),
                        second_sum,
                        k.steps_dt,
                    ));
                    let second_value = x87_mul(second_value, scale_value);
                    e.mem.set_u32(dest + 0xc, x87_store32(second_value));
                    copy_float(e, dest + 0x10, third_impulse);
                    let third_head = x87_mul(x87_load32(third_target), k.friction_dt);
                    let third_value =
                        x87_store32(minus_on_stack(third_head, third_sum, k.steps_dt));
                    let third_value = x87_mul(scale_value, x87_m32(third_value));
                    e.mem.set_u32(dest + 0x14, x87_store32(third_value));
                }

                0x18 => {
                    let consumed = table(e, COMMAND_IMPULSES, command);
                    let scale = x87_quiet_bits(e.mem.u32(impulses + 8));
                    let b_angular = load_lanes(e, body_b + 0x50);
                    let a_angular = load_lanes(e, body_a + 0x50);
                    let first_target = x87_quiet_bits(e.mem.u32(row + 0x1c));
                    let second_target = x87_quiet_bits(e.mem.u32(row + 0x3c));
                    let by_b = mulps(load_lanes(e, row + 0x10), b_angular);
                    let by_a = mulps(load_lanes(e, row), a_angular);
                    let second_impulse = x87_quiet_bits(e.mem.u32(impulses + 4));
                    let first_sum = sum3(addps(by_b, by_a));
                    let second_b = mulps(load_lanes(e, row + 0x30), b_angular);
                    let second_a = mulps(a_angular, load_lanes(e, row + 0x20));
                    let dest = e.mem.u32(row + 0x44);
                    copy_float(e, dest, impulses);
                    let first_head = x87_mul(x87_load32(first_target), k.delta_time);
                    let second_sum = sum3(addps(second_b, second_a));
                    let first_value = spill(minus_on_stack(first_head, first_sum, k.steps_dt));
                    cursor = row + 0x50;
                    let scale_value = x87_load32(scale);
                    let first_scaled = x87_store32(x87_mul(first_value, scale_value));
                    e.mem.set_u32(dest + 4, first_scaled);
                    e.mem.set_u32(dest + 8, second_impulse);
                    let second_head = x87_mul(x87_load32(second_target), k.delta_time);
                    let second_value =
                        x87_store32(minus_on_stack(second_head, second_sum, k.steps_dt));
                    let second_value = x87_mul(scale_value, x87_m32(second_value));
                    e.mem.set_u32(dest + 0xc, x87_store32(second_value));
                    impulses = impulses.wrapping_add(consumed * 4);
                }

                0x19 => cursor = row + 0x20,

                0x1a => {
                    cursor = row + 0x20;
                    let target = if e.mem.u32(row + 0x10) == 0 {
                        typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(copy_a), Ptr::new(body_a)));
                        body_a = copy_a;
                        copy_a
                    } else {
                        typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(copy_b), Ptr::new(body_b)));
                        body_b = copy_b;
                        copy_b
                    };
                    let sum = addps(load_lanes(e, row), load_lanes(e, target + 0x10));
                    store_lanes(e, target + 0x10, sum);
                    let sum = addps(load_lanes(e, row), load_lanes(e, target + 0x40));
                    store_lanes(e, target + 0x40, sum);

                    k.one_and_a_half = x87_load64(e.mem.u64(ONE_AND_A_HALF));
                }

                0x1b => {
                    cursor = row + 0x60;
                    typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(copy_a), Ptr::new(body_a)));
                    body_a = copy_a;
                    typed_call!(FAMILY,0x00d7_2030, crate::havok::sdk::support_96_copies_the_record_but_not_the_word_at_0xc::copies_the_record_but_not_the_word_at_0xc(e, Ptr::new(copy_b), Ptr::new(body_b)));
                    body_b = copy_b;
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0xd0), Ptr::new(row), Ptr::new(copy_a + 0x20)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0xf0), Ptr::new(row), Ptr::new(copy_a + 0x50)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0x100), Ptr::new(row + 0x30), Ptr::new(copy_b + 0x20)));
                    typed_call!(FAMILY,0x00c7_f750, crate::havok::maths::set_mul3(e, Ptr::new(frame + 0xe0), Ptr::new(row + 0x30), Ptr::new(copy_b + 0x50)));
                    for (field, product) in [
                        (copy_a + 0x10, frame + 0xd0),
                        (copy_a + 0x40, frame + 0xf0),
                        (copy_b + 0x10, frame + 0x100),
                        (copy_b + 0x40, frame + 0xe0),
                    ] {
                        let sum = addps(load_lanes(e, field), load_lanes(e, product));
                        store_lanes(e, field, sum);
                    }

                    k.one_and_a_half = x87_load64(e.mem.u64(ONE_AND_A_HALF));
                }

                0x1d => {
                    let pairs_count = u32::from(e.mem.u16(row + 2));
                    if out == 0 {

                        impulses = impulses.wrapping_add(pairs_count * 4);
                        cursor = cursor.wrapping_add(e.mem.u32(row + 4));
                        continue;
                    }
                    let pairs = (pairs_count << 6).wrapping_add(row).wrapping_add(0x14);
                    let mut rows = row + 0x10;
                    let mut index = 0u32;
                    if pairs_count != 0 {
                        loop {
                            let head = x87_mul(fld(e, rows + 0xc), k.delta_time);
                            let a = e.mem.u32(pairs + index * 4).wrapping_add(bodies);
                            let b = e.mem.u32(pairs + index * 4 + 4).wrapping_add(bodies);
                            let head = spill(head);
                            let by_b = mulps(load_lanes(e, b + 0x50), load_lanes(e, rows + 0x20));
                            let by_a = mulps(load_lanes(e, a + 0x50), load_lanes(e, rows + 0x10));
                            let angular = addps(by_b, by_a);
                            let linear = subps(load_lanes(e, a + 0x40), load_lanes(e, b + 0x40));
                            let linear = mulps(linear, load_lanes(e, rows));
                            copy_float(e, out, impulses);
                            let sum = sum3(addps(angular, linear));
                            index += 1;
                            impulses = impulses.wrapping_add(4);
                            rows = rows.wrapping_add(0x30);
                            let value = minus_rounded(head, sum, k.steps_dt);
                            e.mem.set_u32(out + 4, x87_store32(value));
                            out = out.wrapping_add(stride);
                            if (index as i32) >= i32::from(e.mem.u16(row + 2)) {
                                break;
                            }
                        }
                    }
                    cursor = cursor.wrapping_add(e.mem.u32(row + 4));
                }

                0x1e => {
                    let pairs_count = u32::from(e.mem.u16(row + 2));
                    if out == 0 {

                        impulses = impulses.wrapping_add(pairs_count * 3 * 4);
                        cursor = cursor.wrapping_add(e.mem.u32(row + 4));
                        continue;
                    }
                    let pairs = pairs_count
                        .wrapping_mul(0x130)
                        .wrapping_add(row)
                        .wrapping_add(0x20);
                    let mut rows = row + 0x10;
                    let mut index = 0u32;
                    if pairs_count != 0 {
                        loop {
                            let a = e.mem.u32(pairs + index * 4).wrapping_add(bodies);
                            let b = e.mem.u32(pairs + index * 4 + 4).wrapping_add(bodies);
                            for _ in 0..3 {
                                let head = x87_mul(fld(e, rows + 0xc), k.delta_time);
                                let by_a =
                                    mulps(load_lanes(e, rows + 0x10), load_lanes(e, a + 0x50));
                                let head = spill(head);
                                let by_b =
                                    mulps(load_lanes(e, rows + 0x20), load_lanes(e, b + 0x50));
                                let angular = addps(by_a, by_b);
                                let linear =
                                    subps(load_lanes(e, a + 0x40), load_lanes(e, b + 0x40));
                                let linear = mulps(linear, load_lanes(e, rows));
                                copy_float(e, out, impulses);
                                let sum = sum3(addps(angular, linear));
                                impulses = impulses.wrapping_add(4);
                                rows = rows.wrapping_add(0x30);
                                let value = minus_rounded(head, sum, k.steps_dt);
                                e.mem.set_u32(out + 4, x87_store32(value));
                                out = out.wrapping_add(stride);
                            }
                            index += 1;
                            if (index as i32) >= i32::from(e.mem.u16(row + 2)) {
                                break;
                            }
                        }
                    }
                    cursor = cursor.wrapping_add(e.mem.u32(row + 4));
                }

                0x1f => {
                    // The pairs' mode bytes copied to the array at `+8`.
                    if e.mem.u16(row + 4) != 0 {
                        let mut index = 0u32;
                        let mut offset = 0u32;
                        loop {
                            let source = (u32::from(e.mem.u16(row + 4)) * 0x4f4)
                                .wrapping_add(offset)
                                .wrapping_add(row)
                                .wrapping_add(0x44);
                            offset = offset.wrapping_add(0x40);
                            let byte = e.mem.u8(source);
                            let dest = e.mem.u32(row + 8);
                            e.mem.set_u8(index.wrapping_add(dest), byte);
                            index += 1;
                            if (index as i32) >= i32::from(e.mem.u16(row + 4)) {
                                break;
                            }
                        }
                    }
                    let pairs_count = u32::from(e.mem.u16(row + 4));
                    let second_rows = (pairs_count * 0x90).wrapping_add(row).wrapping_add(0x20);
                    if out == 0 {

                        impulses = impulses.wrapping_add(pairs_count * 3 * 8);
                        cursor = cursor.wrapping_add(e.mem.u32(row + 0x10));
                        continue;
                    }
                    let pairs = (pairs_count * 0x4f0).wrapping_add(row).wrapping_add(0x40);
                    if pairs_count != 0 {
                        let out_step = stride.wrapping_mul(3).wrapping_mul(2);
                        let mut rows = row + 0x30;
                        let mut seconds = second_rows + 0xc;
                        let mut pair = 0u32;
                        loop {
                            let a = e.mem.u32(pairs + pair * 4).wrapping_add(bodies);
                            let b = e.mem.u32(pairs + pair * 4 + 4).wrapping_add(bodies);
                            let pair_offset = pair << 6;
                            let mut limit_offset = 0u32;
                            let mut shift = 0u32;
                            let mut out2 = out.wrapping_add(0x1c);
                            let mut impulse = impulses;
                            loop {

                                // A, `rows + 0x10` with B, the target at `rows - 4`; it always
                                // goes to the pair's first output slot.
                                let head = spill(x87_mul(fld(e, rows - 4), k.delta_time));
                                let by_b =
                                    mulps(load_lanes(e, rows + 0x10), load_lanes(e, b + 0x50));
                                let by_a = mulps(load_lanes(e, rows), load_lanes(e, a + 0x50));
                                let angular = addps(by_b, by_a);
                                let linear =
                                    subps(load_lanes(e, a + 0x40), load_lanes(e, b + 0x40));
                                copy_float(e, out, impulse);
                                let linear = mulps(linear, load_lanes(e, rows - 0x10));
                                let sum = sum3(addps(angular, linear));
                                let value = minus_rounded(head, sum, k.steps_dt);
                                e.mem.set_u32(out + 4, x87_store32(value));
                                // The second row: `seconds - 0xC` with A, `seconds + 4` with
                                // B, the target at `seconds + 0x10`.
                                let by_b =
                                    mulps(load_lanes(e, seconds + 4), load_lanes(e, b + 0x50));
                                let second_head = x87_mul(fld(e, seconds + 0x10), k.delta_time);
                                let by_a =
                                    mulps(load_lanes(e, seconds - 0xc), load_lanes(e, a + 0x50));
                                let second_sum = sum3(addps(by_b, by_a));
                                let second = x87_store32(minus_on_stack(
                                    second_head,
                                    second_sum,
                                    k.steps_dt,
                                ));
                                copy_float(e, out2 - 4, impulse + 0xc);
                                let mut current = x87_load32(second);
                                e.mem.set_u32(out2, x87_store32(current));
                                let modes = (u32::from(e.mem.u16(row + 4)) * 0x4f4)
                                    .wrapping_add(pair_offset)
                                    .wrapping_add(row)
                                    .wrapping_add(0x44);
                                let divisor = modes + limit_offset + 0x10;
                                if (e.mem.u8(modes) >> shift) & 3 == 3 {
                                    let limit = friction_limit(
                                        e,
                                        &k,
                                        info,
                                        modes + limit_offset + 8,
                                        seconds,
                                        divisor,
                                    );
                                    // FCOM; JNP 00df04f9: the value stays when the limit is
                                    // below it (ordered), else the limit.
                                    if parity_even(fcom(limit, current)) {
                                        current = limit;
                                    }
                                    e.mem.set_u32(out2, x87_store32(current));
                                }
                                if (e.mem.u8(modes) >> shift) & 3 == 1 {
                                    let limit = friction_limit(
                                        e,
                                        &k,
                                        info,
                                        modes + limit_offset + 4,
                                        seconds,
                                        divisor,
                                    );
                                    // FCOM; TEST AH,0x41; JZ 00df055f: the value stays when
                                    // the limit is above it (ordered), else the limit.
                                    let kept = if fcom(limit, current) & 0x41 == 0 {
                                        current
                                    } else {
                                        limit
                                    };
                                    e.mem.set_u32(out2, x87_store32(kept));
                                }
                                impulse = impulse.wrapping_add(4);
                                seconds = seconds.wrapping_add(0x20);
                                limit_offset += 0x14;
                                out2 = out2.wrapping_add(8);
                                shift += 2;
                                rows = rows.wrapping_add(0x30);
                                if shift >= 6 {
                                    break;
                                }
                            }
                            out = out.wrapping_add(out_step);
                            pair += 1;
                            impulses = impulses.wrapping_add(0x18);
                            if (pair as i32) >= i32::from(e.mem.u16(row + 4)) {
                                break;
                            }
                        }
                    }
                    cursor = cursor.wrapping_add(e.mem.u32(row + 0x10));
                }
                _ => panic!(
                    "00def5ff: schema command {command:#x} at {cursor:#010x}: the exe spins here for ever"
                ),
            }
        }

        e.mem.set_u32(schema, count);
    });
}
