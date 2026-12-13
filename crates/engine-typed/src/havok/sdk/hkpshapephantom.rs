use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_PHANTOM_BP: u32 = 0x00cb_5b10;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const FIRE_PHANTOM_SHAPE_SET: u32 = 0x00d0_7bd0;
const REMOVE_PHANTOM_BP: u32 = 0x00cb_5d00;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const PHANTOM_UPDATE_BROAD_PHASE: u32 = 0x00d0_7ec0;
fn collidable_half_radius(e: &Engine, collidable: u32) -> f32 {
    let owner = e.mem.u32(collidable + 0x78);
    let radius = f64::from(x87_quiet(e.mem.f32(owner + 8)));
    crate::native::to_float(radius * e.global::<f64>(HALF_DOUBLE))
}
const HALF_DOUBLE: u32 = 0x0101_1588;
// Typed from 00c9e820
pub fn hkp_shape_phantom_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x00d0_7e20,
        crate::havok::sdk::hkpphantom::hkp_phantom_deallocate_internal_arrays(e, this)
    );
}

// Typed from 00c9e830
pub fn hkp_shape_phantom_set_shape(e: &mut Engine, this: Ptr, shape: u32) -> bool {
    let base = this.addr();
    let world = e.mem.u32(base + 8);
    if world != 0 {
        if e.mem.u32(world + 0x94) != 0 {
            e.with_stack(0xc, |e, operation| {
                e.mem.set_u8(operation.addr(), 5);
                e.mem.set_u32(operation.addr() + 4, base);
                e.mem.set_u32(operation.addr() + 8, shape);
                typed_call!(
                    FAMILY,
                    0x00c9_1160,
                    crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world), operation)
                );
            });
            return false;
        }
        // The exe tests the world pointer a second time here; it is still non-zero.
        let locks = e.mem.u32(world + 0x94).wrapping_add(1);
        e.mem.set_u32(world + 0x94, locks);
        let world = e.mem.u32(base + 8);
        e.call(REMOVE_PHANTOM_BP, &args![world, this]);
    }
    e.call(ADD_REFERENCE, &args![shape]);
    let old_shape = e.mem.u32(base + 0x10);
    if old_shape != 0 {
        e.call(REMOVE_REFERENCE, &args![old_shape]);
    }
    let world = e.mem.u32(base + 8);
    e.mem.set_u32(base + 0x10, shape);
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00d0_08c0,
            crate::havok::callbacks::fire_phantom_shape_set(e, Ptr::new(world), this.addr())
        );
    }
    e.call(FIRE_PHANTOM_SHAPE_SET, &args![this]);
    let world = e.mem.u32(base + 8);
    if world != 0 {
        e.call(ADD_PHANTOM_BP, &args![world, this]);
        let world = e.mem.u32(base + 8);
        let locks = e.mem.u32(world + 0x94).wrapping_sub(1);
        e.mem.set_u32(world + 0x94, locks);
        if locks == 0 && e.mem.u8(world + 0x9c) == 0 {
            if e.mem.u32(world + 0x8c) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1120,
                    crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
                );
            }
            if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1140,
                    crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
                );
            }
        }
    }
    true
}

// Typed from 00c9e910
pub fn hkp_shape_phantom_set_transform(e: &mut Engine, this: Ptr, transform: Ptr) {
    for offset in (0..0x40).step_by(4) {
        let word = e.mem.u32(transform.addr() + offset);
        e.mem.set_u32(this.addr() + 0xb0 + offset, word);
    }
    let collidable = e.mem.u32(this.addr() + 8);
    if collidable != 0 {
        let tolerance = x87_quiet(collidable_half_radius(e, collidable));
        let shape = e.mem.u32(this.addr() + 0x10);
        e.with_stack(0x30, |e, aabb| {
            e.vcall(shape, 0x1c, &args![transform, tolerance, aabb]);
            e.call(PHANTOM_UPDATE_BROAD_PHASE, &args![this, aabb]);
        });
    }
}

// Typed from 00c9e990
pub fn hkp_shape_phantom_set_position(e: &mut Engine, this: Ptr, position: Ptr, tolerance: f32) {
    for offset in (0..0x10).step_by(4) {
        let word = e.mem.u32(position.addr() + offset);
        e.mem.set_u32(this.addr() + 0xe0 + offset, word);
    }
    let collidable = e.mem.u32(this.addr() + 8);
    if collidable != 0 {
        let half = x87_quiet(collidable_half_radius(e, collidable));
        let total = x87_quiet(crate::native::to_float(
            f64::from(half) + f64::from(x87_quiet(tolerance)),
        ));
        let shape = e.mem.u32(this.addr() + 0x10);
        let motion_state = this.addr() + 0xb0;
        e.with_stack(0x30, |e, aabb| {
            e.vcall(shape, 0x1c, &args![motion_state, total, aabb]);
            e.call(PHANTOM_UPDATE_BROAD_PHASE, &args![this, aabb]);
        });
    }
}

// Typed from 00c9ea00
pub fn hkp_shape_phantom_calc_aabb(e: &mut Engine, this: Ptr, out: Ptr) {
    let collidable = e.mem.u32(this.addr() + 8);
    let tolerance = x87_quiet(collidable_half_radius(e, collidable));
    let shape = e.mem.u32(this.addr() + 0x10);
    e.vcall(shape, 0x1c, &args![this.addr() + 0xb0, tolerance, out]);
}
