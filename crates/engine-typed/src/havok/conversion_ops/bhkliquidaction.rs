use super::layouts::BhkLiquidAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn update_holder(e: &mut Engine, this: Ptr<BhkLiquidAction>, holder: u32, step: f32) {
    e.with_stack(0xc0 + 0x10, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        update_holder_in_frame(e, this, holder, step, frame);
    });
}
fn update_holder_in_frame(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    holder: u32,
    step: f32,
    frame: u32,
) {
    let me = this.addr();
    let mut force = [
        f32::from_bits(e.mem.u32(ZERO_VECTOR)),
        f32::from_bits(e.mem.u32(ZERO_VECTOR + 4)),
        f32::from_bits(e.mem.u32(ZERO_VECTOR + 8)),
    ];
    if e.get(this, BhkLiquidAction::pTargetObject) == 0 {
        let hk_object = e.mem.u32(holder + 8);

        let out = frame + 0x30;
        let found = typed_call!(
            FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(e, Ptr::new(out), hk_object, PROPERTY_ID)
        )
        .addr();
        let value = e.mem.u32(found);
        if value != 0 {
            let reference = e.call(FIND_BY_KEY, &args![value, FIND_KEY]).u32();
            if reference != 0 {
                let node = e.mem.u32(reference + 8);
                if node != 0 {
                    let target = e.mem.u32(node + 0x18);
                    if target != 0 {
                        typed_call!(FAMILY,0x00cb_cbd0, crate::havok::service_ops::bhkliquidaction::bhk_liquid_action_set_target_object(e, this.cast(), target));
                    }
                }
            }
        }
    }
    let position = frame + 0x54;
    let velocity = frame + 0x80;
    let first_point = frame + 0x90;
    let second_point = frame + 0xa0;
    let vector = e.vcall(holder, 0xd4, &args![frame + 0x70]).u32();
    e.call(COPY_POINT, &args![position, vector]);
    let body = e.mem.u32(holder + 8);
    let mut gravity_flag = e.mem.u8(GRAVITY_FLAG);
    let mut stick_point_found = false;
    let source = if body != 0 {
        body + 0x1b0
    } else {
        DEFAULT_VECTOR
    };
    let bytes = e.mem.bytes(source, 16);
    e.mem.write(velocity, &bytes);
    if body != 0 && typed_call!(FAMILY,0x00c9_c380, crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(e, Ptr::new(body))) as u32 != 0 {
        let stick = me + 0x24;
        if e.call(POINT_EQUAL, &args![stick, ZERO_VECTOR]).bool()
            && e.call(POINT_EQUAL, &args![stick, ZERO_VECTOR]).bool()
        {
            let mut index = 0i32;
            loop {
                let count = typed_call!(FAMILY,0x00c9_c380, crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(e, Ptr::new(body)));
                if index >= count {
                    break;
                }
                let item = typed_call!(FAMILY,0x00c9_c390, crate::havok::forward_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves_2(e, Ptr::new(body), index));
                let owner = e.mem.u32(item + 0xc);
                if e.vcall(owner, 0x20, &args![]).u32() == 0xb {
                    let first = e.mem.u32(item + 0x14);
                    let second = e.mem.u32(item + 0x18);
                    let layer_word = if first == body && second != 0 {
                        Some(e.mem.u32(second + 0x2c))
                    } else if second == body && first != 0 {
                        Some(e.mem.u32(first + 0x2c))
                    } else {
                        None
                    };
                    if let Some(layer_word) = layer_word {
                        let layer = layer_word & 0x7f;
                        let points = e.mem.u32(owner + 0x28);
                        if (layer == 1 || layer == 0xd) && e.mem.u16(points + 4) != 0 {
                            let last = typed_call!(FAMILY,0x00cb_c8f0, crate::havok::dispatch_ops::bhkliquidaction::last_index_of_a_byte_walks_down_from_the_end(e, Ptr::new(owner), 0)) as u32 & 0xffff;
                            let data = e.mem.u32(owner + 0xc);
                            let entry = u32::from(e.mem.u8(data + last)) << 5;
                            let source = points + entry + 0x30;
                            let bytes = e.mem.bytes(source, 16);
                            e.mem.write(first_point, &bytes);
                            let bytes = e.mem.bytes(source + 0x10, 16);
                            e.mem.write(second_point, &bytes);
                            if e.global::<f32>(HALF_FLOAT) > e.mem.f32(frame + 0xa8) {
                                e.call(COPY_POINT, &args![stick, first_point]);
                                e.call(POINT_FROM_VECTOR, &args![me + 0x30, second_point]);
                                let zero = e.mem.u32(ZERO_FLOAT);
                                for lane in 0..4 {
                                    e.mem.set_u32(velocity + 4 * lane, zero);
                                }
                            }
                        }
                    }
                }
                index += 1;
                if !e.call(POINT_EQUAL, &args![stick, ZERO_VECTOR]).bool() {
                    break;
                }
            }
        }
    }
    let stick = [
        e.mem.f32(me + 0x24),
        e.mem.f32(me + 0x28),
        e.mem.f32(me + 0x2c),
    ];
    let zero = [
        e.mem.f32(ZERO_VECTOR),
        e.mem.f32(ZERO_VECTOR + 4),
        e.mem.f32(ZERO_VECTOR + 8),
    ];
    let factor_source = if stick[0] == zero[0] && stick[1] == zero[1] && stick[2] == zero[2] {
        FACTOR_FLOAT_RESTING
    } else {
        let to_stick = [
            crate::native::to_float(f64::from(stick[0]) - fld(e, position)),
            crate::native::to_float(f64::from(stick[1]) - fld(e, position + 4)),
            crate::native::to_float(f64::from(stick[2]) - fld(e, position + 8)),
        ];
        gravity_flag = 1;
        stick_point_found = true;
        let (tx, ty, tz) = (
            f64::from(to_stick[0]),
            f64::from(to_stick[1]),
            f64::from(to_stick[2]),
        );
        let squared = crate::native::to_float((tx * tx + ty * ty) + tz * tz);
        let length = crate::native::to_float(e.call(X87_SQRT, &args![f64::from(squared)]).f64());
        if length > e.global::<f32>(ZERO_FLOAT) {
            let normal = [fld(e, me + 0x30), fld(e, me + 0x34), fld(e, me + 0x38)];
            let along = crate::native::to_float((normal[1] * ty + normal[0] * tx) + normal[2] * tz);
            for lane in 0..3 {
                let part = crate::native::to_float(normal[lane] * f64::from(along));
                force[lane] = crate::native::to_float(f64::from(force[lane]) + f64::from(part));
            }
        }
        FACTOR_FLOAT_MOVING
    };
    let factor_value = x87_quiet(e.mem.f32(factor_source));
    let scaled = crate::native::to_float(
        (f64::from(factor_value) * e.global::<f64>(SPEED_FACTOR_DOUBLE)) * f64::from(step),
    );
    let decay = crate::native::to_float(e.call(X87_EXP, &args![f64::from(scaled)]).f64());
    let decay = x87_quiet(decay);
    let mut lanes = [0f32; 4];
    for (lane, value) in lanes.iter_mut().enumerate() {
        *value = e
            .mem
            .f32(velocity + 4 * u32::try_from(lane).expect("index fits in a game word"))
            * decay;
    }
    if gravity_flag != 0 {
        let zero_bits = e.mem.u32(ZERO_FLOAT);
        let pull = crate::native::to_float(
            (-f64::from(step) * fld(e, GRAVITY_SCALE_A)) * fld(e, GRAVITY_SCALE_B),
        );
        let pull = x87_quiet(pull);
        let gravity = [
            f32::from_bits(zero_bits),
            f32::from_bits(zero_bits),
            pull,
            f32::from_bits(zero_bits),
        ];

        #[allow(clippy::assign_op_pattern)]
        for lane in 0..4 {
            lanes[lane] = gravity[lane] + lanes[lane];
        }
    }
    for (lane, value) in lanes.iter().enumerate() {
        e.mem.set_f32(
            velocity + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
    let rigid_body = e.mem.u32(holder + 8);
    if rigid_body != 0 {
        e.call(BRACKET, &args![holder]);
        typed_call!(
            FAMILY,
            0x0056_16d0,
            crate::havok::keyframe::rigid_set_linear_velocity(
                e,
                Ptr::new(rigid_body),
                Ptr::new(velocity)
            )
        );
        e.call(BRACKET, &args![holder]);
    }
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    let list = map_get(e, target);
    if list != 0 {
        update_neighbours(e, this, list, frame, stick_point_found, &mut force);
    }
    update_stick_force(e, this, &mut force);
    let scale = fld(e, FORCE_SCALE);
    let result = [
        crate::native::to_float(f64::from(force[0]) * scale),
        crate::native::to_float(f64::from(force[1]) * scale),
        crate::native::to_float(f64::from(force[2]) * scale),
        0.0,
    ];
    let hk_object = e.mem.u32(me + 8);
    for (lane, value) in result.iter().enumerate() {
        e.mem.set_f32(
            hk_object + 0x20 + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
    if !(force[0] == zero[0] && force[1] == zero[1] && force[2] == zero[2]) {
        let rigid_body = e.mem.u32(holder + 8);
        if rigid_body != 0 {
            e.call(BRACKET, &args![holder]);
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(rigid_body))
            );
            e.call(BRACKET, &args![holder]);
        }
    }
}
const BRACKET: u32 = 0x00a2_9680;
const COPY_POINT: u32 = 0x0045_8620;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
const FACTOR_FLOAT_MOVING: u32 = 0x011b_2184;
const FACTOR_FLOAT_RESTING: u32 = 0x011b_2180;
const FIND_BY_KEY: u32 = 0x0065_3290;
const FIND_KEY: u32 = 0x0120_43f8;
const FORCE_SCALE: u32 = 0x0126_8428;
const GRAVITY_FLAG: u32 = 0x0126_842c;
const GRAVITY_SCALE_A: u32 = 0x011b_218c;
const GRAVITY_SCALE_B: u32 = 0x011b_217c;
const HALF_FLOAT: u32 = 0x0101_6248;
const POINT_EQUAL: u32 = 0x0043_90c0;
const POINT_FROM_VECTOR: u32 = 0x004a_3970;
const PROPERTY_ID: u32 = 0x0126_7b70;
const SPEED_FACTOR_DOUBLE: u32 = 0x0101_a6b0;
const X87_EXP: u32 = 0x00ec_ae6c;
const X87_SQRT: u32 = 0x00ec_6040;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const ZERO_VECTOR: u32 = 0x011f_426c;
fn fld(e: &Engine, address: u32) -> f64 {
    f64::from(e.mem.f32(address))
}
fn map_get(e: &mut Engine, key: u32) -> u32 {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        e.call(MAP_GET_AT, &args![TARGET_MAP, key, out]);
        e.mem.u32(out.addr())
    })
}
fn update_neighbours(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    list: u32,
    frame: u32,
    stick_point_found: bool,
    force: &mut [f32; 3],
) {
    let me = this.addr();
    let position = [
        e.mem.f32(frame + 0x54),
        e.mem.f32(frame + 0x58),
        e.mem.f32(frame + 0x5c),
    ];
    let mut node = list;
    loop {
        if e.mem.u32(node + 4) == 0 && e.mem.u32(node) == 0 {
            break;
        }
        let item = e.mem.u32(node);
        let hk_object = if item != 0 { e.mem.u32(item + 8) } else { 0 };
        let other = if hk_object != 0 {
            e.mem.u32(hk_object + 0x18)
        } else {
            0
        };
        let other_holder = if other != 0 {
            e.mem.u32(other + 0xc)
        } else {
            0
        };
        let vector = e.vcall(other_holder, 0xd4, &args![frame + 0x90]).u32();
        let scale = fld(e, NEIGHBOR_VELOCITY_SCALE);
        let moved = [
            crate::native::to_float(fld(e, vector) * scale),
            crate::native::to_float(fld(e, vector + 4) * scale),
            crate::native::to_float(fld(e, vector + 8) * scale),
        ];
        let away = frame + 0x20;
        for lane in 0..3 {
            let difference =
                crate::native::to_float(f64::from(position[lane]) - f64::from(moved[lane]));
            e.mem.set_f32(
                away + 4 * u32::try_from(lane).expect("index fits in a game word"),
                difference,
            );
        }
        let length = e.call(UNITIZE_GET_LENGTH, &args![away]).f32();
        let distance = fld(e, me + 0x14);
        if length > 0.0 && distance + distance > f64::from(length) {
            let ratio = crate::native::to_float(
                (distance - f64::from(length)) / (distance * fld(e, NEIGHBOR_RANGE_SCALE)),
            );
            let mut ratio = x87_quiet(ratio);
            if f64::from(ratio) > e.global::<f64>(CLAMP_HIGH_DOUBLE) {
                ratio = 1.0;
            }
            if f64::from(ratio) < e.global::<f64>(CLAMP_LOW_DOUBLE) {
                ratio = x87_quiet(e.global::<f32>(NEGATIVE_HALF_FLOAT));
            }
            let strength = crate::native::to_float(fld(e, me + 0x18) * f64::from(ratio));
            let mut pushed = [0f32; 3];
            for (lane, value) in pushed.iter_mut().enumerate() {
                *value = crate::native::to_float(
                    fld(
                        e,
                        away + 4 * u32::try_from(lane).expect("index fits in a game word"),
                    ) * f64::from(strength),
                );
            }
            if stick_point_found {
                let normal = [fld(e, me + 0x30), fld(e, me + 0x34), fld(e, me + 0x38)];
                let along = crate::native::to_float(
                    (normal[1] * f64::from(pushed[1]) + f64::from(pushed[0]) * normal[0])
                        + normal[2] * f64::from(pushed[2]),
                );
                for lane in 0..3 {
                    let part = crate::native::to_float(normal[lane] * f64::from(along));
                    pushed[lane] =
                        crate::native::to_float(f64::from(pushed[lane]) - f64::from(part));
                }
            }
            for lane in 0..3 {
                force[lane] =
                    crate::native::to_float(f64::from(pushed[lane]) + f64::from(force[lane]));
            }
        }
        node = e.mem.u32(node + 4);
        if node == 0 {
            break;
        }
    }
}
fn update_stick_force(e: &mut Engine, this: Ptr<BhkLiquidAction>, force: &mut [f32; 3]) {
    let me = this.addr();
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    if target == 0 {
        return;
    }
    let negated = f32::from_bits(x87_quiet_bits(e.mem.u32(me + 0x1c)) ^ 0x8000_0000);
    let direction = [
        fld(e, STICK_DIRECTION),
        fld(e, STICK_DIRECTION + 4),
        fld(e, STICK_DIRECTION + 8),
    ];
    let mut scaled = [0f64; 3];
    for lane in 0..3 {
        scaled[lane] = f64::from(crate::native::to_float(
            f64::from(negated) * direction[lane],
        ));
    }
    let matrix = |e: &Engine, row: u32, column: u32| fld(e, target + 0x68 + row * 12 + column * 4);
    let mut rotated = [0f32; 3];
    for (row, value) in rotated.iter_mut().enumerate() {
        let row = u32::try_from(row).expect("index fits in a game word");
        let first = matrix(e, row, 0) * scaled[0] + matrix(e, row, 1) * scaled[1];
        *value = crate::native::to_float(first + matrix(e, row, 2) * scaled[2]);
    }
    let decayed = crate::native::to_float(fld(e, me + 0x1c) * e.global::<f64>(STICK_DECAY_DOUBLE));
    e.mem.set_f32(me + 0x1c, decayed);
    for lane in 0..3 {
        force[lane] = crate::native::to_float(f64::from(rotated[lane]) + f64::from(force[lane]));
    }
}
const CLAMP_HIGH_DOUBLE: u32 = 0x0101_2070;
const CLAMP_LOW_DOUBLE: u32 = 0x0101_1598;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const NEGATIVE_HALF_FLOAT: u32 = 0x0102_295c;
const NEIGHBOR_RANGE_SCALE: u32 = 0x011b_2178;
const NEIGHBOR_VELOCITY_SCALE: u32 = 0x011b_2188;
const STICK_DECAY_DOUBLE: u32 = 0x0106_b9e8;
const STICK_DIRECTION: u32 = 0x011a_9484;
const TARGET_MAP: u32 = 0x011b_2190;
const UNITIZE_GET_LENGTH: u32 = 0x0045_7910;
// Typed from 00cbccb0
pub fn bhk_liquid_action_update(e: &mut Engine, this: Ptr<BhkLiquidAction>, step: f32) {
    let me = this.addr();
    let hk_object = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    let world_object = if hk_object != 0 {
        e.mem.u32(hk_object + 0x18)
    } else {
        0
    };
    if world_object != 0 {
        let holder = e.mem.u32(world_object + 0xc);
        if holder != 0 {
            update_holder(e, this, holder, step);
        }
    }
    e.set(this, BhkLiquidAction::bFirstUpdate, 0);
}
