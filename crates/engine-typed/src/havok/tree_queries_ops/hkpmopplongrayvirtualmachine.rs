use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FRAME_SIZE: u32 = 0x2b0;
const GUARD_FLAG: u32 = 0x0126_9cbd;
fn run_tree(
    e: &mut Engine,
    this: u32,
    mut state: u32,
    mut pc: u32,
    segment: u32,
    mut chunk: u32,
    frame: u32,
) {
    loop {
        let opcode = e.mem.u8(pc);
        match opcode {
            0x00 => return,
            0x01..=0x04 => {
                state = rescale(e, state, segment, frame, opcode, pc);
                pc = pc.wrapping_add(4);
            }
            0x05 => pc = pc.wrapping_add(byte(e, pc + 1) + 2),
            0x06 => {
                let offset = (byte(e, pc + 1) << 8) + byte(e, pc + 2);
                pc = pc.wrapping_add(offset + 3);
            }
            0x07 => {
                let offset = (((byte(e, pc + 1) << 8) + byte(e, pc + 2)) << 8) + byte(e, pc + 3);
                pc = pc.wrapping_add(offset + 4);
            }
            0x09 | 0x0a => {
                let (value, len) = if opcode == 0x09 {
                    (byte(e, pc + 1), 2)
                } else {
                    ((byte(e, pc + 1) << 8) + byte(e, pc + 2), 3)
                };
                state = own_state(e, state, frame);
                let base = e.mem.u32(state + 0x18).wrapping_add(value);
                e.mem.set_u32(state + 0x18, base);
                pc = pc.wrapping_add(len);
            }
            0x0b => {
                let value = word32(e, pc);
                state = own_state(e, state, frame);
                e.mem.set_u32(state + 0x18, value);
                pc = pc.wrapping_add(5);
            }
            0x0c => {
                let offset = ((byte(e, pc + 1) << 8) | byte(e, pc + 2)) << 9;
                chunk = offset;
                pc = tree_code(e, this).wrapping_add(offset);
            }
            0x70 => {
                let offset = word32(e, pc);
                chunk = offset;
                pc = tree_code(e, this).wrapping_add(offset);
            }
            0x0d => pc = pc.wrapping_add(5),
            0x10..=0x1c | 0x20..=0x25 => {
                let split = decode_split(e, opcode, pc, segment);
                match run_split(e, this, state, segment, chunk, frame, &split) {
                    Some(next) => pc = next,
                    None => return,
                }
            }
            0x26..=0x2b => {
                let (axis, low, high) = if opcode <= 0x28 {
                    let axis = u32::from(opcode - 0x26);
                    let low = byte(e, pc + 1) as f32;
                    let high = byte(e, pc + 2) as f32;
                    pc = pc.wrapping_add(3);
                    (axis, low, high)
                } else {
                    let axis = u32::from(opcode - 0x29);
                    let low = bounds_plane(e, this, state, axis, word24(e, pc + 1));
                    let high = bounds_plane(e, this, state, axis, word24(e, pc + 4));
                    pc = pc.wrapping_add(7);
                    (axis, low, high)
                };
                if !run_bounds(e, segment, frame, axis, low, high) {
                    return;
                }
            }
            0x30..=0x53 => {
                let value = match opcode {
                    0x50 => byte(e, pc + 1),
                    0x51 => (byte(e, pc + 1) << 8) + byte(e, pc + 2),
                    0x52 => word24(e, pc + 1),
                    0x53 => word32(e, pc),
                    _ => u32::from(opcode - 0x30),
                };
                report_terminal(e, this, state, chunk, value, frame);
                return;
            }
            0x60..=0x6b => {
                let (value, len) = match opcode {
                    0x60..=0x63 => (byte(e, pc + 1), 2),
                    0x64..=0x67 => ((byte(e, pc + 1) << 8) + byte(e, pc + 2), 3),
                    _ => (word32(e, pc), 5),
                };
                let index = u32::from(opcode & 3);
                e.mem.set_u32(frame + FRAME_PROPERTY + 4 * index, value);
                pc = pc.wrapping_add(len);
                let kept = e.mem.u32(frame + FRAME_PROPERTY);
                state = own_state(e, state, frame);
                e.mem.set_u32(frame + FRAME_PROPERTY, kept);
            }
            _ => report_unknown_command(e, frame),
        }
    }
}
const FRAME_PROPERTY: u32 = 0x5c;
fn bounds_plane(e: &Engine, this: u32, state: u32, axis: u32, value: u32) -> f32 {
    let scaled = crate::native::to_float(f64::from(value as i32) * wide(e.mem.f32(this + 0x14)));
    let scaled = crate::native::to_float(wide(scaled) * wide(e.mem.f32(state + 0x14)));
    crate::native::to_float(wide(scaled) - wide(e.mem.f32(state + 4 * axis)))
}
fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
fn decode_split(e: &Engine, opcode: u8, pc: u32, segment: u32) -> Split {
    let b1 = byte(e, pc + 1);
    let b2 = byte(e, pc + 2);
    let point = lanes(e, segment);
    let other = lanes(e, segment + 0x10);

    let along = |axis: u32| {
        let i = axis as usize;
        (crate::havok::quiet(point[i]), crate::havok::quiet(other[i]))
    };
    let sum = |v: [f32; 4], x: usize, y: usize| crate::native::to_float(wide(v[x]) + wide(v[y]));
    let difference =
        |v: [f32; 4], x: usize, y: usize| crate::native::to_float(wide(v[x]) - wide(v[y]));
    let doubled = |b: u32| (2 * b as i32) as f32;
    let doubled_centered = |b: u32| (2 * b as i32 - 0xff) as f32;
    let tripled = |b: u32, bias: i32| (3 * (b as i32 - bias)) as f32;
    let combined = |high: f32, low: f32, start: f32, end: f32| Split {
        axis: NO_AXIS,
        high,
        low,
        start,
        end,
        first: 0,
        second: byte(e, pc + 3),
        next: pc + 4,
    };
    match opcode {
        0x10..=0x12 => {
            let axis = u32::from(opcode - 0x10);
            let (start, end) = along(axis);
            Split {
                axis: axis as i32,
                high: b1 as f32,
                low: b2 as f32,
                start,
                end,
                first: 0,
                second: byte(e, pc + 3),
                next: pc + 4,
            }
        }
        0x13 => combined(doubled(b1), doubled(b2), sum(point, 2, 1), sum(other, 2, 1)),
        0x14 => combined(
            doubled_centered(b1),
            doubled_centered(b2),
            difference(point, 1, 2),
            difference(other, 1, 2),
        ),
        0x15 => combined(doubled(b1), doubled(b2), sum(point, 2, 0), sum(other, 2, 0)),
        0x16 => combined(
            doubled_centered(b1),
            doubled_centered(b2),
            difference(point, 0, 2),
            difference(other, 0, 2),
        ),
        0x17 => combined(doubled(b1), doubled(b2), sum(point, 1, 0), sum(other, 1, 0)),
        0x18 => combined(
            doubled_centered(b1),
            doubled_centered(b2),
            difference(point, 0, 1),
            difference(other, 0, 1),
        ),
        0x19..=0x1c => {
            let bias = match opcode {
                0x19 => 0,
                0x1a | 0x1b => 0x55,
                _ => 0xaa,
            };

            let three = |v: [f32; 4]| {
                let (x, y, z) = (wide(v[0]), wide(v[1]), wide(v[2]));
                crate::native::to_float(match opcode {
                    0x19 => (y + x) + z,
                    0x1a => (y + x) - z,
                    0x1b => (x - y) + z,
                    _ => (x - y) - z,
                })
            };
            combined(
                tripled(b1, bias),
                tripled(b2, bias),
                three(point),
                three(other),
            )
        }
        0x20..=0x22 => {
            let axis = u32::from(opcode - 0x20);
            let (start, end) = along(axis);
            let low = b1 as f32;
            let one = e.mem.f64(ONE_DOUBLE);
            Split {
                axis: axis as i32,
                high: crate::native::to_float(one + wide(low)),
                low,
                start,
                end,
                first: 0,
                second: b2,
                next: pc + 3,
            }
        }
        _ => {
            let axis = u32::from(opcode - 0x23);
            let (start, end) = along(axis);
            Split {
                axis: axis as i32,
                high: b1 as f32,
                low: b2 as f32,
                start,
                end,
                first: (byte(e, pc + 3) << 8) + byte(e, pc + 4),
                second: (byte(e, pc + 5) << 8) + byte(e, pc + 6),
                next: pc + 7,
            }
        }
    }
}
fn own_state(e: &mut Engine, state: u32, frame: u32) -> u32 {
    let local = frame + FRAME_STATE;
    if state != local {
        typed_call!(FAMILY,0x00dd_1f00, crate::havok::dispatch_ops::hkpmopplongrayvirtualmachine::record_copy_moves_all_32_bytes(e, Ptr::new(local), Ptr::new(state)));
    }
    local
}
fn report_terminal(e: &mut Engine, this: u32, state: u32, chunk: u32, value: u32, frame: u32) {
    let high = (((chunk as i32) >> 9) << 8) as u32 & e.mem.u32(this + 0x68);
    let key = high | e.mem.u32(state + 0x18).wrapping_add(value);
    let container = e.mem.u32(this + 0x64);
    let buffer = frame + FRAME_BUFFER;
    let child = e.vcall(container, 0x14, &args![key, buffer]).u32();
    let input = this + 0x20;
    let result = frame + FRAME_RESULT;
    let filter = e.mem.u32(this + 0x44);
    if filter != 0 {
        let container = e.mem.u32(this + 0x64);
        let answer = e
            .vcall(filter, 0, &args![result, input, child, container, key])
            .u32();
        if e.mem.u8(answer) == 0 {
            return;
        }
    }
    let output = e.mem.u32(this + 0x58);
    if output != 0 {
        let depth = e.mem.u32(output + 0x40).wrapping_add(1);
        e.mem.set_u32(output + 0x40, depth);
        let output = e.mem.u32(this + 0x58);
        e.vcall(child, 0x20, &args![result, input, output]);
        let output = e.mem.u32(this + 0x58);
        let depth = e.mem.u32(output + 0x40).wrapping_sub(1);
        e.mem.set_u32(output + 0x40, depth);
        let hit = e.mem.u8(result);
        if hit == 0 {
            return;
        }
        e.mem.set_u8(this + 0x50, hit);
        let output = e.mem.u32(this + 0x58);
        let fraction = crate::havok::quiet_bits(e.mem.u32(output + 0x10));
        e.mem.set_u32(this + 0x54, fraction);
        let depth = e.mem.u32(output + 0x40);
        e.mem
            .set_u32(output.wrapping_add(depth.wrapping_mul(4)) + 0x20, key);
        return;
    }
    let parent = e.mem.u32(this + 0x60);
    let collector = e.mem.u32(this + 0x5c);
    let body = frame + FRAME_BODY;
    e.mem.set_u32(body + 0xc, parent);
    let motion = e.mem.u32(parent + 8);
    e.mem.set_u32(body + 8, motion);
    e.mem.set_u32(body, child);
    e.mem.set_u32(body + 4, key);
    e.vcall(child, 0x24, &args![input, body, collector]);
    let collector = e.mem.u32(this + 0x5c);
    let fraction = crate::havok::quiet_bits(e.mem.u32(collector + 4));
    e.mem.set_u32(this + 0x54, fraction);
}
fn report_unknown_command(e: &mut Engine, frame: u32) {
    let stream = frame + FRAME_STREAM;
    let buffer = frame + FRAME_BUFFER;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(UNKNOWN_COMMAND_TEXT)
        )
    );
    let reporter = e.mem.u32(ERROR_OBJECT);
    let stop = e
        .vcall(
            reporter,
            0xc,
            &args![
                3u32,
                UNKNOWN_COMMAND_ID,
                buffer,
                SOURCE_FILE_TEXT,
                UNKNOWN_COMMAND_LINE
            ],
        )
        .u32();
    if stop != 0 {
        panic!("INT3 at 00dd2b96: the Havok error object stopped on an unknown MOPP command");
    }
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
fn rescale(e: &mut Engine, state: u32, segment: u32, frame: u32, opcode: u8, pc: u32) -> u32 {
    let zero = e.mem.f32(FLOAT_ZERO);
    let shift = [
        byte(e, pc + 1) as f32,
        byte(e, pc + 2) as f32,
        byte(e, pc + 3) as f32,
        zero,
    ];
    let factor = (1i32 << opcode) as f32;
    for half in [0, 0x10] {
        let moved = lanes(e, segment + half);
        let moved = [0, 1, 2, 3].map(|i| moved[i] - shift[i]);
        store_lanes(e, segment + half, [0, 1, 2, 3].map(|i| factor * moved[i]));
    }
    let local = frame + FRAME_STATE;
    let offset = lanes(e, state);
    let offset = [0, 1, 2, 3].map(|i| factor * (shift[i] + offset[i]));
    store_lanes(e, local, offset);
    let shift_word = e.mem.u32(state + 0x10).wrapping_add(u32::from(opcode));
    e.mem.set_u32(local + 0x10, shift_word);
    let scale = crate::native::to_float(wide(e.mem.f32(state + 0x14)) * wide(factor));
    e.mem.set_f32(local + 0x14, scale);
    let property = e.mem.u32(state + 0x1c);
    e.mem.set_u32(local + 0x1c, property);
    let base = e.mem.u32(state + 0x18);
    e.mem.set_u32(local + 0x18, base);
    local
}
fn run_bounds(e: &mut Engine, segment: u32, frame: u32, axis: u32, low: f32, high: f32) -> bool {
    let start = crate::havok::quiet(e.mem.f32(segment + 4 * axis));
    let end = crate::havok::quiet(e.mem.f32(segment + 0x10 + 4 * axis));

    let falling = if end > start {
        if low > end || high < start {
            return false;
        }
        0
    } else {
        if low > start || high < end {
            return false;
        }
        1
    };
    copy_words(e, frame + FRAME_START, segment, 0x10);
    copy_words(e, frame + FRAME_BODY, segment + 0x10, 0x10);
    let point = lanes(e, frame + FRAME_START);
    let other = lanes(e, frame + FRAME_BODY);
    let start_high = crate::native::to_float(wide(start) - wide(high));
    let end_high = crate::native::to_float(wide(end) - wide(high));
    if 0.0 > wide(end_high) * wide(start_high) {
        let t = crossing(start_high, end_high);
        let clipped = blend(e, t, point, other);
        store_lanes(e, segment + 0x10 - 0x10 * falling, clipped);
    }
    let start_low = crate::native::to_float(wide(start) - wide(low));
    let end_low = crate::native::to_float(wide(end) - wide(low));
    if wide(end_low) * wide(start_low) < 0.0 {
        let t = crossing(start_low, end_low);
        let clipped = blend(e, t, point, other);
        store_lanes(e, segment + 0x10 * falling, clipped);
    }
    true
}
fn run_split(
    e: &mut Engine,
    this: u32,
    state: u32,
    segment: u32,
    chunk: u32,
    frame: u32,
    split: &Split,
) -> Option<u32> {
    let Split {
        axis,
        high,
        low,
        start,
        end,
        ..
    } = *split;
    let first = split.next.wrapping_add(split.first);
    let second = split.next.wrapping_add(split.second);

    if end < low && start < low {
        return Some(first);
    }

    if high < start && high < end {
        return Some(second);
    }
    let point = lanes(e, segment);
    let other = lanes(e, segment + 0x10);
    let ray = frame + FRAME_RAY;
    copy_words(e, ray, segment, 0x20);
    let start_high = crate::native::to_float(wide(start) - wide(high));
    let start_low = crate::native::to_float(wide(start) - wide(low));
    let end_high = crate::native::to_float(wide(end) - wide(high));
    let end_low = crate::native::to_float(wide(end) - wide(low));
    let zero = e.mem.f64(ZERO_DOUBLE);
    let one: f32 = 1.0;
    if end_high > start_high {
        if wide(end_high) * wide(start_high) < zero {
            let t = crossing(start_high, end_high);
            let clipped = blend(e, t, point, other);
            store_lanes(e, ray + 0x10, clipped);
        }
        hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(
            e,
            Ptr::new(this),
            Ptr::new(state),
            first,
            Ptr::new(ray),
            chunk,
        );

        if wide(end_low) * wide(start_low) < zero {
            let t = crossing(start_low, end_low);
            let (a, b) = (lanes(e, segment), lanes(e, segment + 0x10));
            let clipped = blend(e, t, a, b);
            store_lanes(e, segment, clipped);
        }
        let shortened = one > e.mem.f32(this + 0x54);
        if !shortened {
            return Some(second);
        }
        let new_end = shorten_to_hit(e, this, state, segment);
        if axis < 3 && low > new_end[axis as usize] {
            return None;
        }
        Some(second)
    } else {
        if wide(end_low) * wide(start_low) < zero {
            let t = crossing(start_low, end_low);
            let clipped = blend(e, t, point, other);
            store_lanes(e, ray + 0x10, clipped);
        }
        hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(
            e,
            Ptr::new(this),
            Ptr::new(state),
            second,
            Ptr::new(ray),
            chunk,
        );

        if wide(end_high) * wide(start_high) < zero {
            let t = crossing(start_high, end_high);
            let (a, b) = (lanes(e, segment), lanes(e, segment + 0x10));
            let clipped = blend(e, t, a, b);
            store_lanes(e, segment, clipped);
        }
        let shortened = one > e.mem.f32(this + 0x54);
        if !shortened {
            return Some(first);
        }
        let new_end = shorten_to_hit(e, this, state, segment);
        if axis < 3 && high < new_end[axis as usize] {
            return None;
        }
        Some(first)
    }
}
fn tree_code(e: &Engine, this: u32) -> u32 {
    let tree = e.mem.u32(this + 0x10);
    e.mem.u32(tree + 0x20)
}
fn word24(e: &Engine, at: u32) -> u32 {
    (((byte(e, at) << 8) + byte(e, at + 1)) << 8) + byte(e, at + 2)
}
fn word32(e: &Engine, pc: u32) -> u32 {
    let high = (((byte(e, pc + 1) << 8) + byte(e, pc + 2)) << 8) + byte(e, pc + 3);
    (high << 8).wrapping_add(byte(e, pc + 4))
}
const ERROR_OBJECT: u32 = 0x0126_8360;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FRAME_BODY: u32 = 0x60;
const FRAME_BUFFER: u32 = 0xb0;
const FRAME_RAY: u32 = 0x90;
const FRAME_RESULT: u32 = 0x2f;
const FRAME_START: u32 = 0x80;
const FRAME_STATE: u32 = 0x40;
const FRAME_STREAM: u32 = 0x74;
const NO_AXIS: i32 = 999;
const ONE_DOUBLE: u32 = 0x0101_2070;
const SOURCE_FILE_TEXT: u32 = 0x010d_7b2c;
struct Split {
    axis: i32,
    high: f32,
    low: f32,
    start: f32,
    end: f32,
    first: u32,
    second: u32,
    next: u32,
}
const UNKNOWN_COMMAND_ID: u32 = 0x1298_fedd;
const UNKNOWN_COMMAND_LINE: u32 = 0x22a;
const UNKNOWN_COMMAND_TEXT: u32 = 0x010d_5100;
const ZERO_DOUBLE: u32 = 0x0101_2060;
fn blend(e: &Engine, t: f32, a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let ones = lanes(e, ONES_VECTOR);
    [0, 1, 2, 3].map(|i| (ones[i] - t) * a[i] + t * b[i])
}
fn copy_words(e: &mut Engine, to: u32, from: u32, len: u32) {
    for offset in (0..len).step_by(4) {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn crossing(a: f32, b: f32) -> f32 {
    crate::native::to_float(wide(a) / (wide(a) - wide(b)))
}
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(at + offset))
}
fn shorten_to_hit(e: &mut Engine, this: u32, state: u32, segment: u32) -> [f32; 4] {
    let fraction = crate::havok::quiet(e.mem.f32(this + 0x54));
    let ones = lanes(e, ONES_VECTOR);
    let from = lanes(e, this + 0x20);
    let to = lanes(e, this + 0x30);
    let tree = e.mem.u32(this + 0x10);
    let origin = lanes(e, tree + 0x10);
    let scale = e.mem.f32(state + 0x14);
    let offset = lanes(e, state);
    let end = [0, 1, 2, 3].map(|i| {
        let point = (ones[i] - fraction) * from[i] + to[i] * fraction - origin[i];
        scale * point - offset[i]
    });
    store_lanes(e, segment + 0x10, end);
    end
}
fn store_lanes(e: &mut Engine, at: u32, values: [f32; 4]) {
    for (lane, value) in (0u32..).zip(values) {
        e.mem.set_f32(at + 4 * lane, value);
    }
}
fn wide(value: f32) -> f64 {
    f64::from(value)
}
const ONES_VECTOR: u32 = 0x010e_c7f0;
// Typed from 00dd1f30
pub fn hkp_mopp_long_ray_virtual_machine_query_ray_on_tree(
    e: &mut Engine,
    this: Ptr,
    state: Ptr,
    code: u32,
    segment: Ptr,
    chunk: u32,
) {
    if e.mem.u8(GUARD_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(GUARD_FLAG)
            )
        );
        if e.mem.u8(GUARD_FLAG) == 0 {
            return;
        }
    }
    e.with_stack(FRAME_SIZE, |e, frame| {
        run_tree(
            e,
            this.addr(),
            state.addr(),
            code,
            segment.addr(),
            chunk,
            frame.addr(),
        )
    });
}
