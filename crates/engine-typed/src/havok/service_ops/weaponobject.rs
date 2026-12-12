use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HAVOK_TO_NI_TRANSFORM: u32 = 0x0062_4ad0;
const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
const LOCK_COUNT: u32 = 0x0126_7b84;
const LOCK_OBJECT: u32 = 0x0126_7b80;
const POINT_TO_HAVOK: u32 = 0x004a_3e00;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
const RTTI_CAST: u32 = 0x0065_3290;
const RTTI_UPDATE_TARGET: u32 = 0x0120_43f8;
const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;
const WEAPON_VTABLE: u32 = 0x010c_5c1c;
// Typed from 00c88520
pub fn weapon_object_update_rigid_body_transforms(e: &mut Engine, node: u32, root: u32) {
    let mut collision = 0;
    let mut target = 0;
    if node != 0 {
        collision = typed_call!(FAMILY,0x00c8_02d0, crate::havok::dispatch_ops::bhkutilfunctions::bhk_util_functions_find_next_collision_object(e, Ptr::new(node)));
        if collision != 0 {
            target = e.mem.u32(collision + 8);
        }
    }
    let body = if collision != 0 {
        e.mem.u32(collision + 0x10)
    } else {
        0
    };
    let field = if root != 0 { e.mem.u32(root + 0x1c) } else { 0 };
    let cast = if field != 0 {
        e.call(RTTI_CAST, &args![field, RTTI_UPDATE_TARGET]).u32()
    } else {
        0
    };
    let source_body = if cast != 0 { e.mem.u32(cast + 0x10) } else { 0 };
    if body == 0 || source_body == 0 || target == 0 || root == 0 || e.mem.u32(root + 0x18) == 0 {
        return;
    }
    e.with_stack(0x130, |e, scratch| {
        let frame = scratch.addr();
        let havok_transform = frame + 0xd4;
        let ni_transform = frame + 0x18;
        let chain = frame + 0x80;
        let product = frame + 0x4c;
        let quaternion = frame + 8;
        let position = frame + 0xc4;
        let rotation = frame + 0xb4;
        e.vcall(source_body, 0xf4, &args![havok_transform]);
        e.call(HAVOK_TO_NI_TRANSFORM, &args![ni_transform, havok_transform]);
        let scale = x87_quiet_bits(e.mem.u32(root + 0x98));
        e.mem.set_u32(frame + 0x48, scale);
        typed_call!(
            FAMILY,
            0x00c8_84c0,
            crate::havok::dispatch_ops::weaponobject::get_transform_recursive(
                e, target, root, chain
            )
        );
        e.call(TRANSFORM_MULTIPLY, &args![ni_transform, product, chain]);
        e.call(QUATERNION_FROM_ROTATION, &args![quaternion, product]);
        e.call(POINT_TO_HAVOK, &args![position, product + 0x24]);
        for (lane, source) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let value = x87_quiet_bits(e.mem.u32(quaternion + 4 * source));
            e.mem.set_u32(rotation + 4 * lane, value);
        }
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(rotation))
        );
        e.call(LOCK_ACQUIRE, &args![LOCK_OBJECT, 0u32]);
        e.vcall(body, 0xe8, &args![position, rotation]);
        let count = e.mem.u32(LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(LOCK_COUNT, count);
        if count == 0 {
            e.mem.set_u32(LOCK_OBJECT, 0);
        }
    });
}

// Typed from 00c88930
pub fn weapon_object_destructor(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, WEAPON_VTABLE);
    typed_call!(
        FAMILY,
        0x00c8_86c0,
        crate::havok::dispatch_ops::weaponobject::weapon_object_kill(e, this)
    );
    typed_call!(FAMILY,0x00c8_1550, crate::havok::object_ops::support_21_stores_the_vtable_counts_down_and_runs_the_collision_object_body::stores_the_vtable_counts_down_and_runs_the_collision_object_body(e, Ptr::new(this)));
}
