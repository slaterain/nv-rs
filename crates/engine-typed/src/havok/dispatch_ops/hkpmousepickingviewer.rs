use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const SPRING_CONSTRUCT: u32 = 0x00cb_b560;
const SPRING_FIRST_FLOAT: u32 = 0x0101_6248;
const SPRING_SECOND_FLOAT: u32 = 0x0101_7870;
const SPRING_SET_MAX_FORCE: u32 = 0x00cb_b1b0;
const SPRING_THIRD_FLOAT: u32 = 0x0101_ffc0;
// Typed from 00d66c10
pub fn hkp_mouse_picking_viewer_release_object(e: &mut Engine, this: Ptr) {
    let viewer = this.addr();
    let action = e.mem.u32(viewer + 0x2c);
    if action != 0 {
        if e.mem.u32(action + 8) != 0 {
            let world = e.mem.u32(viewer + 0x28);
            typed_call!(
                FAMILY,
                0x00c9_7f50,
                crate::havok::hkpworld_c::remove_action(e, Ptr::new(world), action)
            );
            let action = e.mem.u32(viewer + 0x2c);
            let entity = e.mem.u32(action + 0x18);
            typed_call!(
                FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, Ptr::new(entity))
            );
        }
        let action = e.mem.u32(viewer + 0x2c);
        e.call(RELEASE_REFERENCE, &args![action]);
        e.mem.set_u32(viewer + 0x2c, 0);
    }
    e.mem.set_u32(viewer + 0x28, 0);
}

// Typed from 00d66d00
pub fn hkp_mouse_picking_viewer_pick_object(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    handle: u32,
    _unused_0: u32,
    position: Ptr,
) -> Ptr {
    let viewer = this.addr();
    let handle = match handle & 3 {
        3 => handle & !3,
        0 => handle,
        _ => {
            e.mem.set_u8(result.addr(), 0);
            return result;
        }
    };
    if e.mem.u8(handle + 0x18) == 1 {
        let entity = i32::from(e.mem.u8(handle + 0x10) as i8) as u32;
        let entity = entity.wrapping_add(handle);
        if entity != 0 {
            let world = e.mem.u32(entity + 8);
            e.mem.set_u32(viewer + 0x28, world);
            if e.mem.u8(entity + 0xe8) != 5 && e.mem.u32(entity + 8) == world {
                e.with_stack(0x10, |e, local| {
                    let local = local.addr();
                    typed_call!(
                        FAMILY,
                        0x00c7_f690,
                        crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                            e,
                            Ptr::new(local),
                            Ptr::new(entity + 0xf0),
                            position
                        )
                    );
                    let router =
                        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let allocator = e.mem.u32(router + 0x10);
                    let block = e.vcall(allocator, 4, &args![0x60u32]).u32();
                    e.mem.set_u16(block + 4, 0x60);
                    let first = x87_quiet_bits(e.mem.u32(SPRING_FIRST_FLOAT));
                    let second = x87_quiet_bits(e.mem.u32(SPRING_SECOND_FLOAT));
                    let third = x87_quiet_bits(e.mem.u32(SPRING_THIRD_FLOAT));
                    let spring = e
                        .call(
                            SPRING_CONSTRUCT,
                            &args![block, local, position, first, second, third, entity, 0u32],
                        )
                        .u32();
                    let force = x87_quiet_bits(e.mem.u32(viewer + 0x30));
                    e.mem.set_u32(viewer + 0x2c, spring);
                    e.call(SPRING_SET_MAX_FORCE, &args![spring, force]);
                    let spring = e.mem.u32(viewer + 0x2c);
                    let world = e.mem.u32(viewer + 0x28);
                    typed_call!(
                        FAMILY,
                        0x00c9_7370,
                        crate::havok::hkpworld_i::add_action(e, Ptr::new(world), spring)
                    );
                });
            }
        }
    }
    e.mem.set_u8(result.addr(), 1);
    result
}
