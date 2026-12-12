use engine_core::prelude::*;
const GLOBAL_WORLD_MODE: u32 = 0x011a_fe5c;
const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
const SETTING_VALUE: u32 = 0x0040_3e20;
const STEP_CARRY: u32 = 0x0126_77b0;
const STEP_CARRY_SCALE: u32 = 0x0040_ebd0;
const STEP_CARRY_SETTING: u32 = 0x0126_7b34;
const STEP_COUNT: u32 = 0x0126_77b4;
const STEP_DELTA: u32 = 0x011a_fe64;
const STEP_FIXED: u32 = 0x0126_7b38;
const STEP_FIXED_SCALE: u32 = 0x011a_c3a0;
const STEP_FORCE: u32 = 0x0126_7b4c;
const STEP_FRAME_DELTA: u32 = 0x011a_fe68;
const STEP_HALF: u32 = 0x0101_1588;
const STEP_MAX_DELTA: u32 = 0x010c_3c28;
const STEP_MODE: u32 = 0x0126_77b8;
const STEP_SIZE: u32 = 0x0126_77ac;
const STEP_SKIP_THRESHOLD: u32 = 0x010c_3c24;
const STEP_SMOOTHED: u32 = 0x011a_fe6c;
const STEP_SMOOTH_RATE: u32 = 0x011a_fe70;
fn fcom_below_or_equal(st0: f64, src: f64) -> bool {
    st0.partial_cmp(&src) != Some(std::cmp::Ordering::Greater)
}
fn fild_unsigned(e: &Engine, count: u32) -> f64 {
    let value = f64::from(count as i32);
    if (count as i32) < 0 {
        rounded(value + x87_m32(e.global::<u32>(STEP_TWO_TO_32)))
    } else {
        value
    }
}
fn fistp_chop_low(value: f64) -> u32 {
    u32::from_le_bytes(
        x87_fistp64_chop(X87Ext::from(value)).to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}
const STEP_TWO_TO_32: u32 = 0x0109_9378;
// Typed from 00c661d0
pub fn bhk_world_set_update_mode(e: &mut Engine, mode: u32) {
    let value = match mode {
        0 => 1,
        _ => 2,
    };
    e.set_global(GLOBAL_WORLD_MODE, value);
}

// Typed from 00c66210
pub fn bhk_world_reset_step_accumulators(e: &mut Engine) {
    e.set_global(GLOBAL_WORLD_INTEGER, 0u32);
    e.set_global(GLOBAL_WORLD_FLOAT, 0.0f32);
}

// Typed from 00c66230
pub fn bhk_world_set_pick_count_override(e: &mut Engine, enabled: u8) {
    e.set_global(GLOBAL_PICK_COUNT_OVERRIDE, enabled);
}

// Typed from 00c662d0
pub fn runs_the_off_or_on_step_on_the_blend_object(
    e: &mut Engine,
    collision_object: Ptr,
    request: Ptr,
) {
    if collision_object.is_null() {
        return;
    }
    let blend = e.vcall(collision_object.addr(), 0x3c, &args![]).u32();
    if blend == 0 {
        return;
    }
    if e.mem.u32(request.addr().wrapping_add(0xc)) == 0 {
        e.call(0x00c8_1b40, &args![blend]);
    } else {
        e.call(0x00c8_1ae0, &args![blend]);
    }
}

// Typed from 00c66760
pub fn bhk_world_accumulate_step(e: &mut Engine, delta: u32, single_step: u8, forced: u8) {
    let d = x87_load32(delta);
    e.set_global(STEP_FRAME_DELTA, store_float(d));
    let force_step = forced != 0 || e.global::<u8>(STEP_FORCE) != 0;
    let carry = x87_load32(e.global::<u32>(STEP_CARRY));
    e.set_global(STEP_DELTA, store_float(rounded(carry + d)));
    let max_delta = x87_load32(e.global::<u32>(STEP_MAX_DELTA));
    let summed = x87_load32(e.global::<u32>(STEP_DELTA));
    let accumulated = if fcom_below_or_equal(summed, max_delta) {
        // 00c667e3: FCOM with 0, `JP` taken for "above" (no flag) and "unordered" (both).
        if summed > 0.0 || summed.is_nan() {
            summed
        } else {
            e.set_global(STEP_COUNT, 0u32);
            e.set_global(STEP_SIZE, store_float(0.0));
            return;
        }
    } else {
        e.set_global(STEP_DELTA, store_float(max_delta));
        x87_load32(e.global::<u32>(STEP_DELTA))
    };
    let max_steps: u32 = if single_step == 0 { 3 } else { 1 };
    // The jump table (00c669d8, by the byte map at 00c669ec): 0, 2 and 10 have their own
    // cases; 1, 3..=9 and anything above 10 share the last one.
    match e.global::<u32>(STEP_MODE) {
        0 => {
            let fixed = x87_load32(e.global::<u32>(STEP_FIXED));
            let size = rounded(fixed * x87_m32(e.global::<u32>(STEP_FIXED_SCALE)));
            e.set_global(STEP_SIZE, store_float(size));
            let size = x87_load32(e.global::<u32>(STEP_SIZE));
            let quotient = rounded(accumulated / size);
            let mut count = fistp_chop_low(quotient);
            e.set_global(STEP_COUNT, count);
            if count > max_steps {
                count = max_steps;
                e.set_global(STEP_COUNT, count);
            }
            if count != 0 {
                let product = rounded(size * fild_unsigned(e, count));
                let carried = rounded(accumulated - product);
                e.set_global(STEP_CARRY, store_float(carried));
                let used = rounded(accumulated - x87_m32(e.global::<u32>(STEP_CARRY)));
                e.set_global(STEP_DELTA, store_float(used));
                let setting = e.call(SETTING_VALUE, &args![STEP_CARRY_SETTING]).u32();
                let value = store_float(x87_load32(e.mem.u32(setting)));
                let carried = store_float(x87_load32(e.global::<u32>(STEP_CARRY)));
                let scaled = e.call(STEP_CARRY_SCALE, &args![carried, value]).f64();
                e.set_global(STEP_CARRY, store_float(scaled));
                return;
            }
            if !force_step {
                let half = rounded(size * e.global::<f64>(STEP_HALF));
                if !fcom_below_or_equal(half, accumulated) {
                    e.set_global(STEP_CARRY, store_float(accumulated));
                    e.set_global(STEP_DELTA, store_float(0.0));
                    e.set_global(STEP_SIZE, store_float(0.0));
                    return;
                }
            }
            // 00c6691d, then 00c66828.
            e.set_global(STEP_SIZE, store_float(accumulated));
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_CARRY, store_float(0.0));
        }
        2 => {
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_SIZE, store_float(d));
        }
        10 => {
            let smoothed = x87_load32(e.global::<u32>(STEP_SMOOTHED));
            let difference = rounded(accumulated - smoothed);
            let rate = x87_load32(e.global::<u32>(STEP_SMOOTH_RATE));
            let moved = rounded(rounded(difference * rate) + smoothed);
            e.set_global(STEP_SMOOTHED, store_float(moved));
            let moved = x87_load32(e.global::<u32>(STEP_SMOOTHED));
            e.set_global(STEP_SIZE, store_float(moved));
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_CARRY, store_float(0.0));
        }
        _ => {
            if !force_step {
                let threshold = x87_load32(e.global::<u32>(STEP_SKIP_THRESHOLD));
                if !fcom_below_or_equal(threshold, accumulated) {
                    e.set_global(STEP_COUNT, 0u32);
                    e.set_global(STEP_CARRY, store_float(accumulated));
                    e.set_global(STEP_DELTA, store_float(0.0));
                    e.set_global(STEP_SIZE, store_float(0.0));
                    return;
                }
            }
            e.set_global(STEP_CARRY, store_float(0.0));
            let quotient = rounded(accumulated / x87_m32(e.global::<u32>(STEP_FIXED)));
            let mut count = fistp_chop_low(quotient);
            e.set_global(STEP_COUNT, count);
            if count > max_steps {
                count = max_steps;
                e.set_global(STEP_COUNT, count);
            }
            if count == 0 {
                e.set_global(STEP_COUNT, 1u32);
                e.set_global(STEP_SIZE, store_float(accumulated));
                return;
            }
            let size = rounded(accumulated / fild_unsigned(e, count));
            e.set_global(STEP_SIZE, store_float(size));
        }
    }
}

// Typed from 00c67320
pub fn bhk_collision_agent_update_shape_transform(e: &mut Engine, agent: Ptr, transform: Ptr) {
    let material = e.vcall(agent.addr(), 0x3c, &[]).u32();
    let shape_owner = e.mem.u32(agent.addr() + 0x10);
    if shape_owner == 0 {
        return;
    }
    let shape = e.vcall(shape_owner, 0x40, &[]).u32();
    if shape == 0 {
        return;
    }
    let vector = e.mem.u32(transform.addr() + 0xc);
    if vector == 0 {
        return;
    }
    let mut offset = [0.0f32; 4];
    for (i, value) in offset.iter_mut().enumerate() {
        *value = e
            .mem
            .f32(vector + u32::try_from(i).expect("index fits in a game word") * 4);
    }
    if material != 0 {
        let scale = e.mem.f32(material + 0x18);
        if scale < 1.0 {
            if scale == 0.0 {
                return;
            }
            let multiplier = e.mem.f32(material + 0x1c);
            for component in &mut offset {
                *component *= crate::native::to_float(multiplier as f64);
            }
            let zero_vector = [
                e.global::<f32>(0x0126_7e30),
                e.global::<f32>(0x0126_7e34),
                e.global::<f32>(0x0126_7e38),
                e.global::<f32>(0x0126_7e3c),
            ];
            let epsilon = e.global::<f32>(0x0101_7d00);
            if (0..3).all(|i| (offset[i] - zero_vector[i]).abs() <= epsilon) {
                return;
            }
        }
    }
    e.with_stack(32, |e, vectors| {
        e.vcall(shape, 0xd4, &args![vectors.addr() + 16]);
        let mut result = [0u8; 16];
        for i in 0..4 {
            let base = e.mem.f32(
                vectors.addr() + 16 + u32::try_from(i).expect("index fits in a game word") * 4,
            );
            result[i * 4..i * 4 + 4].copy_from_slice(&(base + offset[i]).to_le_bytes());
        }
        e.mem.write(vectors.addr() + 16, &result);
        e.vcall(shape, 0xdc, &args![vectors.addr() + 16]);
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
