use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn process_entry(
    e: &mut Engine,
    base: u32,
    entry: u32,
    ctx: u32,
    third: u32,
    counter: Option<u32>,
) {
    let mut kind = u32::from(e.mem.u8(entry));
    let mut first = e.mem.u32(entry + 0x10);
    let mut second = e.mem.u32(entry + 0x14);
    if kind.wrapping_sub(2) > 0xc {
        return;
    }
    loop {
        match kind {
            2 => {
                fill_agent_input(e, base, first, second, ctx, entry);
                let (motion_a, motion_b) = (e.mem.u32(first + 8), e.mem.u32(second + 8));
                let step = x87_quiet(e.mem.f32(ctx + 0x58));
                let vector = swept_offset(e, motion_a, motion_b, step);
                store_vec(e, base + 0x70, vector);
                typed_call!(
                    FAMILY,
                    0x00cb_22f0,
                    crate::havok::maths::set_mul_inverse_mul(
                        e,
                        Ptr::new(base + 0x20),
                        Ptr::new(motion_a),
                        Ptr::new(motion_b)
                    )
                );
                let dispatcher = e.mem.u32(ctx);
                let function = dispatcher_function(e, entry, dispatcher, 0x16dc);
                e.call(function, &args![base, entry, entry + 0x20, 0u32, third]);
                return;
            }
            4 => {
                sweep_entry(e, base, entry, ctx, third, (first, second), counter);
                return;
            }
            6 => {
                let object = e.mem.u32(entry + 0x20);
                e.vcall(object, 0x18, &args![first, second, ctx, third]);
                return;
            }
            10 | 12 | 14 => {
                let changed = base - 9;
                first = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(first), Ptr::new(base + 0x180), Ptr::new(base + 0x200), 4u32, Ptr::new(changed))).addr();
                second = typed_call!(FAMILY,0x00cf_e1d0, crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(e, Ptr::new(second), Ptr::new(base + 0x1c0), Ptr::new(base + 0x4c0), 4u32, Ptr::new(changed))).addr();
                kind &= 0xf7;
                if kind.wrapping_sub(2) > 0xc {
                    return;
                }
            }
            _ => return,
        }
    }
}
fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}
fn fill_agent_input(e: &mut Engine, base: u32, first: u32, second: u32, ctx: u32, entry: u32) {
    e.mem.set_u32(base, first);
    e.mem.set_u32(base + 4, second);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, ctx);
    let word = e.mem.u32(entry + 8);
    e.mem.set_u32(base + 0x10, word);
}

fn sweep_entry(
    e: &mut Engine,
    base: u32,
    entry: u32,
    ctx: u32,
    third: u32,
    bodies: (u32, u32),
    counter: Option<u32>,
) {
    let (first, second) = bodies;
    fill_agent_input(e, base, first, second, ctx, entry);
    let (motion_a, motion_b) = (e.mem.u32(first + 8), e.mem.u32(second + 8));
    let step = x87_quiet(e.mem.f32(ctx + 0x58));
    let vector = swept_offset(e, motion_a, motion_b, step);
    store_vec(e, base + 0x70, vector);
    let mut pending: Option<f32> = None;
    let mut update = false;
    if e.mem.f32(entry + 0x18) == e.mem.f32(ctx + 0x50) {
        update = true;
    } else {
        let object = e.mem.u32(ctx + 0x60);
        if e.mem.u32(object + 0x10) == 0 {
            copy_float(e, ctx + 0x54, entry + 0x18);
            for word in 0..4 {
                e.mem.set_u32(entry + 0x20 + 4 * word, 0);
            }
            let restarted = x87_quiet(e.mem.f32(UNSET_DISTANCE));
            e.mem.set_f32(entry + 0x2c, restarted);
            pending = Some(restarted);
        } else {
            prepare_at_time(e, base, entry, ctx);
            update = true;
        }
    }
    if update {
        copy_float(e, ctx + 0x54, entry + 0x18);
        let dot = entry_dot(e, entry + 0x20, base + 0x70);
        let remaining = f32::from_bits(store_float(rounded(
            x87_m32(e.mem.u32(entry + 0x2c)) - f64::from(dot),
        )));
        if e.mem.f32(ctx + 8) <= remaining {
            e.mem.set_f32(entry + 0x2c, remaining);
            if e.mem.u8(entry + 2) != 0 {
                let dispatcher = e.mem.u32(ctx);
                let function = dispatcher_function(e, entry, dispatcher, 0x16b8);
                let word = e.mem.u32(base + 0x10);
                let passed = e.mem.u32(third + 4);
                e.call(function, &args![entry, entry + 0x30, word, passed]);
            }
            if let Some(counter) = counter {
                let count = e.mem.u32(counter).wrapping_add(1);
                e.mem.set_u32(counter, count);
            }
            return;
        }
        pending = Some(remaining);
    }
    let Some(distance) = pending else { return };
    e.mem.set_f32(base + 0x60, distance);
    typed_call!(
        FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(base + 0x20),
            Ptr::new(motion_a),
            Ptr::new(motion_b)
        )
    );
    let dispatcher = e.mem.u32(ctx);
    let function = dispatcher_function(e, entry, dispatcher, 0x16dc);
    e.call(
        function,
        &args![base, entry, entry + 0x30, entry + 0x20, third],
    );
}
const UNSET_DISTANCE: u32 = 0x0104_e148;
type Vec4 = [f32; 4];
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn prepare_at_time(e: &mut Engine, base: u32, entry: u32, ctx: u32) {
    let first = e.mem.u32(base);
    e.mem.set_u32(base + 0x128, 0);
    let motion_a = e.mem.u32(first + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(ctx + 0x50));
    typed_call!(
        FAMILY,
        0x00cf_1510,
        crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(
            e,
            Ptr::new(motion_a),
            f32::from_bits(time),
            Ptr::new(base + 0xa0)
        )
    );
    let second = e.mem.u32(base + 4);
    let motion_b = e.mem.u32(second + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(e.mem.u32(base + 0xc) + 0x50));
    typed_call!(
        FAMILY,
        0x00cf_1510,
        crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(
            e,
            Ptr::new(motion_b),
            f32::from_bits(time),
            Ptr::new(base + 0xe0)
        )
    );
    let word = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0x130, word);
    let (first_words, second_words) = (
        [e.mem.u32(first), e.mem.u32(first + 4)],
        [e.mem.u32(second), e.mem.u32(second + 4)],
    );
    e.mem.set_u32(base + 0x120, base + 0x80);
    let word = e.mem.u32(base + 0xc);
    e.mem.set_u32(base + 0x12c, word);
    e.mem.set_u32(base + 0x124, base + 0x90);
    e.mem.set_u32(base + 0x84, first_words[1]);
    e.mem.set_u32(base + 0x80, first_words[0]);
    e.mem.set_u32(base + 0x9c, second);
    e.mem.set_u32(base + 0x94, second_words[1]);
    e.mem.set_u32(base + 0x98, base + 0xe0);
    e.mem.set_u32(base + 0x8c, first);
    e.mem.set_u32(base + 0x88, base + 0xa0);
    e.mem.set_u32(base + 0x90, second_words[0]);
    typed_call!(
        FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(base + 0x140),
            Ptr::new(base + 0xa0),
            Ptr::new(base + 0xe0)
        )
    );
    let dispatcher = e.mem.u32(ctx);
    let function = dispatcher_function(e, entry, dispatcher, 0x16d8);
    e.call(
        function,
        &args![base + 0x120, entry, entry + 0x30, entry + 0x20],
    );
}
fn entry_dot(e: &Engine, vec: u32, vector: u32) -> f32 {
    let a = load_vec(e, vec);
    let v = load_vec(e, vector);
    (a[2] * v[2] + v[3]) + (a[1] * v[1] + a[0] * v[0])
}

fn swept_offset(e: &Engine, x: u32, y: u32, step: f32) -> Vec4 {
    let a = crate::native::to_float(f64::from(e.mem.f32(x + 0x5c)) * f64::from(step));
    let b = crate::native::to_float(f64::from(step) * f64::from(e.mem.f32(y + 0x5c)));
    let (x40, x50) = (load_vec(e, x + 0x40), load_vec(e, x + 0x50));
    let (y40, y50) = (load_vec(e, y + 0x40), load_vec(e, y + 0x50));
    let mut vector: Vec4 =
        std::array::from_fn(|lane| (x40[lane] - x50[lane]) * a + (y50[lane] - y40[lane]) * b);
    let term = |motion: u32, factor: f32| {
        let scaled = rounded(x87_m32(e.mem.u32(motion + 0x9c)) * f64::from(factor));
        rounded(scaled * x87_m32(e.mem.u32(motion + 0xa0)))
    };
    vector[3] = f32::from_bits(store_float(rounded(term(x, a) + term(y, b))));
    vector
}
const NO_BEST_TIME: u32 = 0x0104_da48;
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const MINIMUM_TIME_LABEL: u32 = 0x010c_c9d0;
const SKIP_CREATE: u32 = 0x0126_9200;
// Typed from 00cfe370
pub fn hk_agent_nn_machine_inline_process_agent(
    e: &mut Engine,
    entry: Ptr,
    ctx: Ptr,
    counter: Ptr,
    third: Ptr,
) {
    e.with_stack(0x7c0, |e, frame| {
        process_entry(
            e,
            frame.addr() + 0x20,
            entry.addr(),
            ctx.addr(),
            third.addr(),
            Some(counter.addr()),
        );
    });
}

// Typed from 00cff3c0
pub fn hk_agent_nn_machine_process_track(e: &mut Engine, passed_on: u32, track: Ptr, ctx: Ptr) {
    let (track, ctx) = (track.addr(), ctx.addr());
    e.with_stack(0x3860, |e, frame| {
        let g = frame.addr();
        let (third, buffer) = (g + 0x7c0, g + 0x7d0);
        let counter = g + 0x24;
        copy_float(e, NO_BEST_TIME, third + 0x3030);
        e.mem.set_u32(third + 4, passed_on);
        e.mem.set_f32(third + 0x3050, 0.0);
        e.mem.set_f32(third + 0x3054, 0.0);
        e.mem.set_u32(counter, 0);
        let mut index = 0;
        while index < e.mem.i32(track + 8) {
            let sector = e.mem.u32(e.mem.u32(track + 4).wrapping_add(4 * index as u32));
            index += 1;
            let limit = if index == e.mem.i32(track + 8) {
                e.mem.u32(track).wrapping_add(sector)
            } else {
                sector.wrapping_add(0x200)
            };
            let mut entry = sector;
            while entry < limit {
                let first = e.mem.u32(entry + 0x10);
                let second = e.mem.u32(entry + 0x14);
                copy_float(e, NO_BEST_TIME, third + 0x3030);
                e.mem.set_u32(third + 0x3080, 0);
                e.mem.set_u32(third, buffer);
                process_entry(e, g + 0x40, entry, ctx, third, Some(counter));
                if e.mem.u32(SKIP_CREATE) == 1 {
                    return;
                }
                if e.mem.u32(third) != buffer {
                    let object = e.mem.u32(entry + 8);
                    e.vcall(object, 0x18, &args![first, second, ctx, third]);
                }
                let size = u32::from(e.mem.u8(entry + 3));
                assert!(
                    size != 0,
                    "hkAgentNnMachine_ProcessTrack (00cff3c0): an entry of size 0 would loop forever"
                );
                entry = entry.wrapping_add(size);
            }
        }
        let count = e.mem.i32(counter);
        let index: u32 = e.global(MONITOR_SLOT);
        let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
        let cursor = e.mem.u32(stream + 4);
        if cursor < e.mem.u32(stream + 0xc) {
            e.mem.set_u32(cursor, MINIMUM_TIME_LABEL);
            e.mem.set_f32(cursor + 4, crate::native::to_float(f64::from(count)));
            e.mem.set_u32(stream + 4, cursor + 8);
        }
    });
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
