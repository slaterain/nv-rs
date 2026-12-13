use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
struct ContactEventContext {
    frame: u32,
    data: Ptr,
    world: u32,
    entity_a: u32,
    entity_b: u32,
    word: u32,
    motion_a: u32,
    motion_b: u32,
}
fn fire_contact_point(
    e: &mut Engine,
    context: &ContactEventContext,
    contact: (u32, u32),
    order: (bool, bool),
    flag: u8,
    impulse: u32,
) {
    let (point, properties) = contact;
    let (first, last) = order;
    let event = context.frame + 0x6c;
    e.mem.set_u32(event, 2);
    let manager = typed_call!(FAMILY,0x00d9_2820, crate::havok::dispatch_ops::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_get_simple_constraint_contact_mgr(e, context.data)).cast::<()>();
    e.mem.set_u32(event + 0xc, manager.addr());
    e.mem.set_u32(event + 8, context.entity_b);
    e.mem.set_u32(event + 0x10, context.word);
    e.mem.set_u32(event + 0x14, point);
    e.mem.set_u8(event + 0x1c, flag);
    e.mem.set_u8(event + 0x1d, u8::from(first));
    e.mem.set_u32(event + 0x28, properties.wrapping_add(0x14));
    e.mem.set_u32(event + 0x2c, context.motion_a);
    e.mem.set_u8(event + 0x1e, u8::from(last));
    e.mem.set_u32(event + 0x20, impulse);
    e.mem.set_u32(event + 4, context.entity_a);
    e.mem.set_u32(event + 0x18, properties);
    e.mem.set_u32(event + 0x24, 0);
    e.mem.set_u32(event + 0x30, context.motion_b);
    typed_call!(
        FAMILY,
        0x00d0_0ca0,
        crate::havok::callbacks::fire_contact_point_callback(e, Ptr::new(context.world), event)
    );
    e.mem.set_u32(event, 0);
    if e.mem.u16(context.entity_a + 0x204) != 0 {
        typed_call!(
            FAMILY,
            0x00cf_ff00,
            crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(
                e,
                Ptr::new(context.entity_a),
                event
            )
        );
    }
    e.mem.set_u32(event, 1);
    if e.mem.u16(context.entity_b + 0x204) != 0 {
        typed_call!(
            FAMILY,
            0x00cf_ff00,
            crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(
                e,
                Ptr::new(context.entity_b),
                event
            )
        );
    }
}
fn respond_to_contact(
    e: &mut Engine,
    context: &ContactEventContext,
    info: u32,
    contact: (u32, u32),
    impulse_bits: u32,
) {
    let (point, properties) = contact;
    let frame = context.frame;
    let flags = properties + 0xf;
    if e.mem.u8(flags) & 8 != 0 {
        let value = x87_quiet_bits(e.mem.u32(DISABLED_CONTACT_VALUE));
        e.mem.set_u32(point + 0x1c, value);
        e.mem.set_u32(properties, 0);
        e.mem.set_u32(properties + 4, 0);
        e.mem.set_u32(properties + 0x10, 0);
        e.mem.set_u8(flags, e.mem.u8(flags) & 0xfe);
        return;
    }
    let restitution_byte = e.mem.u8(properties + 0xd);
    let collision_input = e.mem.u32(context.world + 0x78);
    let tolerances = e.mem.u32(collision_input + 0x68);
    let restitution_bits = store_float(rounded(
        f64::from(i32::from(restitution_byte)) * e.mem.f64(RESTITUTION_SCALE),
    ));
    let restitution = x87_load32(restitution_bits);
    let impulse = x87_load32(impulse_bits);
    let negated_tolerance = -x87_load32(e.mem.u32(tolerances + 0x70));

    let solve =
        negated_tolerance > impulse && x87_load32(e.mem.u32(RESTITUTION_LIMIT)) < restitution;
    if solve {
        let parameters = frame + 0x6c;
        let limit_index = u32::from(e.mem.u8(properties + 0xc));
        let limit = x87_quiet_bits(e.mem.u32(LIMIT_TABLE + 4 * limit_index));
        e.mem.set_u32(parameters, limit);
        e.mem.set_u32(parameters + 4, store_float(restitution));
        e.mem.set_u32(parameters + 0x10, 0);
        e.mem.set_u32(parameters + 0x14, 0);
        e.mem.set_u32(parameters + 0xc, store_float(impulse));
        let maximum = x87_quiet_bits(e.mem.u32(DEFAULT_MAX_IMPULSE));
        e.mem.set_u32(parameters + 8, maximum);
        let maximum_index = u32::from(e.mem.u8(properties + 0xe));
        if maximum_index != 0 {
            let maximum = x87_quiet_bits(e.mem.u32(LIMIT_TABLE + 4 * maximum_index));
            e.mem.set_u32(parameters + 8, maximum);
        }
        let (motion_a, motion_b) = (e.mem.u32(info + 0x30), e.mem.u32(info + 0x34));
        typed_call!(FAMILY,0x00d9_ee50, crate::havok::agent_ops::hkpsimplecollisionresponse::hk_simple_collision_response_solve_single_contact2(e, context.data.addr(), point, parameters, context.entity_a, context.entity_b, motion_a, motion_b, frame + 0x4c));
        if e.mem.u8(frame + 0x84) != 0 {
            let event = frame + 0x50;
            e.mem.set_u16(event, 1);
            let owner = e.mem.u32(info + 0x60);
            e.mem.set_u32(event + 4, owner);
            e.mem.set_u16(event + 2, 1);
            e.mem.set_u32(event + 0xc, point);
            e.mem.set_u32(event + 8, properties);
            typed_call!(
                FAMILY,
                0x00d0_1700,
                crate::havok::callbacks::fire_contact_impulse_limit_breached(
                    e,
                    Ptr::new(context.world),
                    event,
                    1u32
                )
            );
        }
        e.mem.set_u32(properties, 0);
        e.mem.set_u32(properties + 0x10, 0);
        e.mem.set_u8(flags, e.mem.u8(flags) & 0xfe);
        return;
    }

    let inverse_mass_b = e.mem.u32(context.entity_b + 0x1ac);
    let inverse_mass_a = e.mem.u32(context.entity_a + 0x1ac);
    let sum = store_float(rounded(
        x87_load32(inverse_mass_b) + x87_m32(inverse_mass_a),
    ));
    let sum = rounded(x87_load32(sum) + e.mem.f64(INVERSE_MASS_EPSILON));
    let inverse = store_float(rounded(1.0 / sum));
    let scaled = rounded(x87_load32(inverse) * e.mem.f64(IMPULSE_FACTOR));
    let scaled = rounded(scaled * impulse);
    let bounce = rounded(1.0 + restitution);
    let first = rounded(scaled * bounce);
    e.mem.set_u32(properties, store_float(first));
    let velocity = rounded(impulse * restitution);
    let velocity = store_float(rounded(velocity * x87_m32(e.mem.u32(info))));
    let velocity = store_float(rounded(x87_load32(velocity) * e.mem.f64(VELOCITY_FACTOR)));
    e.mem
        .set_u32(properties + 4, store_float(x87_load32(velocity)));

    let last = if 0.0 < restitution {
        let total = store_float(rounded(
            x87_load32(velocity) + x87_m32(e.mem.u32(point + 0x1c)),
        ));
        store_float(x87_load32(total))
    } else {
        store_float(x87_load32(store_float(0.0)))
    };
    e.mem.set_u32(properties + 0x10, last);
    e.mem.set_u8(flags, e.mem.u8(flags) & 0xfe);
}
const DEFAULT_MAX_IMPULSE: u32 = 0x0104_da48;
const DISABLED_CONTACT_VALUE: u32 = 0x010c_c3b0;
const IMPULSE_FACTOR: u32 = 0x010c_c8d8;
const INVERSE_MASS_EPSILON: u32 = 0x0109_cc78;
const LIMIT_TABLE: u32 = 0x010c_7948;
const RESTITUTION_LIMIT: u32 = 0x0101_7870;
const RESTITUTION_SCALE: u32 = 0x010c_c8d0;
const VELOCITY_FACTOR: u32 = 0x010d_3dc0;
// Typed from 00d92900
pub fn hk_simple_contact_constraint_data_fire_callbacks(
    e: &mut Engine,
    data: Ptr,
    info: Ptr,
    atom: Ptr,
    word: u32,
) {
    let (info, atom) = (info.addr(), atom.addr());
    let owner = e.mem.u32(info + 0x60);
    let entity_b = e.mem.u32(owner + 0x18);
    let entity_a = e.mem.u32(owner + 0x14);
    let world = e.mem.u32(entity_a + 8);
    let motion_a = e.mem.u32(info + 0x30);
    let motion_b = e.mem.u32(info + 0x34);
    let notify = e.mem.u8(e.mem.u32(owner + 0x30) + 0x12) & 8 != 0;
    let stride = u32::from(e.mem.u8(atom + 0xa));
    let mut point = atom + 0x30;
    let mut properties = (u32::from(e.mem.u16(atom + 6)) << 5)
        .wrapping_add(atom)
        .wrapping_add(0x30);
    let last = i32::from(e.mem.u16(atom + 4)) - 1;
    e.with_stack(0xa0, |e, frame| {
        let context = ContactEventContext {
            frame: frame.addr(),
            data,
            world,
            entity_a,
            entity_b,
            word,
            motion_a,
            motion_b,
        };
        let mut previous = 0u32;
        let mut index = last;
        while index >= 0 {
            let contact = (point, properties);
            let order = (index == last, index == 0);
            let active = e.mem.u8(properties + 0xf) & 1 != 0;
            let mut impulse = None;
            if active {
                let motion_a = e.mem.u32(info + 0x30);
                let motion_b = e.mem.u32(info + 0x34);
                let estimate = f64::from(typed_call!(FAMILY,0x00df_2510, crate::havok::contact_ops::support_101_the_drift_along_the_normal_is_a_difference_of_two_cross_products::the_drift_along_the_normal_is_a_difference_of_two_cross_products(e, Ptr::new(entity_a), Ptr::new(entity_b), Ptr::new(motion_a.wrapping_add(0x40)), Ptr::new(motion_b.wrapping_add(0x40)), Ptr::new(point))));
                let slot = context.frame + 0x30;
                e.mem.set_u32(slot, store_float(estimate));
                fire_contact_point(e, &context, contact, order, u8::from(notify), slot);
                impulse = Some(slot);
            } else if notify {
                fire_contact_point(e, &context, contact, order, 1, 0);
            }
            if (active || notify) && index < last && e.mem.u8(previous + 0xe) != 0 {
                let flags = e.mem.u8(properties + 0xf) & 0xfd;
                e.mem.set_u8(properties + 0xf, flags);
            }
            if let Some(slot) = impulse {
                // The response reads the impulse back after the callbacks had its address.
                let bits = e.mem.u32(slot);
                respond_to_contact(e, &context, info, contact, bits);
            }
            index -= 1;
            point = point.wrapping_add(0x20);
            previous = properties;
            properties = properties.wrapping_add(stride);
        }
    });
    let bits = e.mem.u32(owner + 0x30) + 0x12;
    e.mem.set_u8(bits, e.mem.u8(bits) & 0xf6);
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
