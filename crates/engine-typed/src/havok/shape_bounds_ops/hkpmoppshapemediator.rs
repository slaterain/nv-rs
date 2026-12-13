use engine_core::prelude::*;
const PRIMITIVE_SIZE: u32 = 0x14;
const EXTENT_FRAME: u32 = 0x10 + 524;
fn primitive_extent(
    e: &mut Engine,
    mediator: u32,
    key: u32,
    direction: u32,
    frame: u32,
) -> (f32, f32) {
    let container = e.mem.u32(mediator + 8);
    let shape = e.vcall(container, 0x14, &args![key, frame + 0x10]).u32();
    if shape == 0 {
        return (0.0, 0.0);
    }
    let upper = e.vcall(shape, 0xc, &args![direction]).f32();
    for lane in 0..4 {
        let negated = e.mem.u32(direction + 4 * lane) ^ e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(frame + 4 * lane, negated);
    }
    let lower = -e.vcall(shape, 0xc, &args![frame]).f32();
    (lower, upper)
}
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00dd5210
pub fn hkp_mopp_shape_mediator_get_primitives(e: &mut Engine, this: Ptr, primitives: Ptr) {
    let mediator = this.addr();
    let container = e.mem.u32(mediator + 8);
    let mut count = e.mem.u32(mediator + 0xc) as i32;
    let mut key = e.vcall(container, 8, &args![]).u32();
    let mut primitive = primitives.addr();
    while count > 0 {
        e.mem.set_u32(primitive, key);
        e.mem.set_u32(primitive + 4, 0);
        primitive = primitive.wrapping_add(PRIMITIVE_SIZE);
        let container = e.mem.u32(mediator + 8);
        key = e.vcall(container, 0xc, &args![key]).u32();
        count -= 1;
    }
}

// Typed from 00dd52d0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_mopp_shape_mediator_project_primitives(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    _unused_0: u32,
    primitives: Ptr,
    count: i32,
    lowest: Ptr,
    highest: Ptr,
) {
    let mediator = this.addr();
    let direction = direction.addr();
    let first = primitives.addr();
    e.with_stack(EXTENT_FRAME, |e, frame| {
        let frame = frame.addr();
        let key = e.mem.u32(first);
        let (lower, upper) = primitive_extent(e, mediator, key, direction, frame);
        e.mem.set_f32(first + 8, lower);
        e.mem.set_f32(first + 0xc, upper);
        let mut lowest_so_far = lower;
        let mut highest_so_far = upper;
        if count > 1 {
            let mut primitive = first;
            for _ in 1..count {
                primitive = primitive.wrapping_add(PRIMITIVE_SIZE);
                let key = e.mem.u32(primitive);
                let (lower, upper) = primitive_extent(e, mediator, key, direction, frame);
                e.mem.set_f32(primitive + 8, lower);
                e.mem.set_f32(primitive + 0xc, upper);
                if lower < lowest_so_far {
                    lowest_so_far = lower;
                }
                if highest_so_far < upper {
                    highest_so_far = upper;
                }
            }
        }
        e.mem.set_f32(lowest.addr(), lowest_so_far);
        e.mem.set_f32(highest.addr(), highest_so_far);
    });
}

// Typed from 00dd5440
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_mopp_shape_mediator_find_extents(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
    _unused_0: u32,
    primitives: Ptr,
    count: i32,
    lowest: Ptr,
    highest: Ptr,
) {
    let mediator = this.addr();
    let direction = direction.addr();
    let first = primitives.addr();
    e.with_stack(EXTENT_FRAME, |e, frame| {
        let frame = frame.addr();
        let key = e.mem.u32(first);
        let (mut lowest_so_far, mut highest_so_far) =
            primitive_extent(e, mediator, key, direction, frame);
        if count > 1 {
            let mut primitive = first;
            for _ in 1..count {
                primitive = primitive.wrapping_add(PRIMITIVE_SIZE);
                let key = e.mem.u32(primitive);
                let (lower, upper) = primitive_extent(e, mediator, key, direction, frame);
                if lower < lowest_so_far {
                    lowest_so_far = lower;
                }
                if highest_so_far < upper {
                    highest_so_far = upper;
                }
            }
        }
        e.mem.set_f32(lowest.addr(), lowest_so_far);
        e.mem.set_f32(highest.addr(), highest_so_far);
    });
}
