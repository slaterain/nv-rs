use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn set_body_space_axes(e: &mut Engine, data: u32, transform: Ptr, setter: u32) {
    e.with_stack(0x60, |e, copies| {
        let slots: [u32; 6] = [0, 0x10, 0x20, 0x30, 0x40, 0x50].map(|slot| copies.addr() + slot);
        for (slot, offset) in slots.iter().zip([0x50, 0x90, 0x20, 0x60, 0x30, 0x70]) {
            copy_vector(e, data + offset, *slot);
        }
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(slots[1]),
                transform,
                Ptr::new(slots[1])
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(slots[3]),
                transform,
                Ptr::new(slots[3])
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(slots[5]),
                transform,
                Ptr::new(slots[5])
            )
        );
        e.call(
            setter,
            &args![data, slots[0], slots[1], slots[2], slots[3], slots[4], slots[5]],
        );
    });
}
fn set_body_space_hinge(e: &mut Engine, data: u32, transform: Ptr) {
    e.with_stack(0x40, |e, copies| {
        let [pivot, position, axis_a, axis_b] =
            [0, 0x10, 0x20, 0x30].map(|slot| copies.addr() + slot);
        copy_vector(e, data + 0x20, axis_a);
        copy_vector(e, data + 0x50, pivot);
        copy_vector(e, data + 0x60, axis_b);
        copy_vector(e, data + 0x90, position);
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(position), transform, Ptr::new(position)));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(axis_b), transform, Ptr::new(axis_b)));
        typed_call!(FAMILY,0x00cb_e400, crate::havok::scene_ops::hkphingeconstraintdata::hkp_hinge_constraint_data_set_in_body_space(e, Ptr::new(data), Ptr::new(pivot), Ptr::new(position), Ptr::new(axis_a), Ptr::new(axis_b)));
    });
}
fn set_body_space_plane(e: &mut Engine, data: u32, transform: Ptr) {
    e.with_stack(0x30, |e, copies| {
        let [first, position, normal] = [0, 0x10, 0x20].map(|slot| copies.addr() + slot);
        let normal_at = data + (u32::from(e.mem.u8(data + 0xa2)) + 6) * 0x10;
        copy_vector(e, data + 0x50, first);
        copy_vector(e, data + 0x90, position);
        copy_vector(e, normal_at, normal);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(position),
                transform,
                Ptr::new(position)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(e, Ptr::new(normal), transform, Ptr::new(normal))
        );
        typed_call!(
            FAMILY,
            0x00d8_49a0,
            crate::havok::link_ops::hkppointtoplaneconstraintdata::point_to_plane_set_in_body_space(
                e,
                Ptr::new(data),
                first,
                position,
                normal
            )
        );
    });
}
fn set_body_space_ragdoll(e: &mut Engine, data: u32, transform: Ptr) {
    e.with_stack(0x20, |e, copies| {
        let first = copies.addr();
        let position = copies.addr() + 0x10;
        copy_vector(e, data + 0x50, first);
        copy_vector(e, data + 0x90, position);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(position),
                transform,
                Ptr::new(position)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(data + 0x70),
                transform,
                Ptr::new(data + 0x70)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(data + 0x60),
                transform,
                Ptr::new(data + 0x60)
            )
        );
        e.call(
            0x00cd_ed30,
            &args![
                data,
                first,
                position,
                data + 0x30,
                data + 0x70,
                data + 0x20,
                data + 0x60
            ],
        );
    });
}
fn set_body_space_spring(e: &mut Engine, data: u32, transform: Ptr) {
    e.with_stack(0x20, |e, copies| {
        let first = copies.addr();
        let second = copies.addr() + 0x10;
        copy_vector(e, data + 0x20, first);
        let float = crate::havok::quiet_bits(e.mem.u32(data + 0x44));
        copy_vector(e, data + 0x30, second);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(second),
                transform,
                Ptr::new(second)
            )
        );
        e.mem.set_u32(data + 0x44, crate::havok::quiet_bits(float));
        copy_vector(e, first, data + 0x20);
        copy_vector(e, second, data + 0x30);
    });
}
fn set_body_space_wheel(e: &mut Engine, data: u32, transform: Ptr) {
    e.with_stack(0x60, |e, copies| {
        let slots: [u32; 6] = [0, 0x10, 0x20, 0x30, 0x40, 0x50].map(|slot| copies.addr() + slot);
        for (slot, offset) in slots.iter().zip([0x50, 0x90, 0xd0, 0x100, 0x60, 0x110]) {
            copy_vector(e, data + offset, *slot);
        }
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(slots[1]), transform, Ptr::new(slots[1])));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(slots[4]), transform, Ptr::new(slots[4])));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(slots[3]), transform, Ptr::new(slots[3])));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(slots[5]), transform, Ptr::new(slots[5])));
        typed_call!(FAMILY,0x00d4_e960, crate::havok::group_ops::hkpwheelconstraintdata::hkp_wheel_constraint_data_set_in_body_space(e, Ptr::new(data), slots[0], slots[1], slots[2], slots[3], slots[4], slots[5]));
    });
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
// Typed from 00cf30f0
pub fn transform_instance(e: &mut Engine, this: Ptr, transform: Ptr) {
    let constrained = e.with_stack(4, |e, out| {
        typed_call!(
            FAMILY,
            0x00cf_2fb0,
            crate::havok::group_ops::hkpconstraintinstance::is_constrained_to_world(e, this, out)
        )
        .cast::<()>();
        e.mem.u8(out.addr()) != 0
    });
    if !constrained {
        return;
    }
    let mut data = e.mem.u32(this.addr() + 0xc);
    let mut kind = e.vcall(data, 0x20, &args![]).u32();
    while kind <= 0xe {
        match kind {
            0 => {
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(
                        e,
                        Ptr::new(data + 0x30),
                        transform,
                        Ptr::new(data + 0x30)
                    )
                );
                typed_call!(FAMILY,0x00d5_41b0, crate::havok::sdk::hkpballandsocketconstraintdata::hkp_ball_and_socket_constraint_data_set_in_body_space(e, Ptr::new(data), Ptr::new(data + 0x20), Ptr::new(data + 0x30)));
                return;
            }
            1 => {
                set_body_space_hinge(e, data, transform);
                return;
            }
            2 => {
                set_body_space_axes(e, data, transform, 0x00cb_8da0);
                return;
            }
            6 => {
                set_body_space_axes(e, data, transform, 0x00d4_fba0);
                return;
            }
            7 => {
                set_body_space_ragdoll(e, data, transform);
                return;
            }
            8 => {
                set_body_space_spring(e, data, transform);
                return;
            }
            9 => {
                set_body_space_wheel(e, data, transform);
                return;
            }
            12 => data = e.mem.u32(data + 0x18),
            13 => {
                data = typed_call!(
                    FAMILY,
                    0x00cd_f6c0,
                    crate::havok::scalar::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        Ptr::new(data)
                    )
                )
                .addr()
            }
            14 => {
                set_body_space_plane(e, data, transform);
                return;
            }
            _ => return,
        }
        kind = e.vcall(data, 0x20, &args![]).u32();
    }
}
