use engine_core::prelude::*;
const CHILD_BUFFER_SIZE: u32 = 0x200;
const END_KEY: u32 = 0xffff_ffff;
const VSLOT_CHILD_BUILD_DISPLAY: u32 = 0xd4;
const VSLOT_FIRST_KEY: u32 = 0x8;
const VSLOT_NEXT_KEY: u32 = 0xc;
fn child_shape(e: &mut Engine, container: u32, key: u32, buffer: Ptr) -> u32 {
    let child = e.vcall(container, VSLOT_CHILD, &args![key, buffer]).u32();
    if child != 0 {
        e.mem.u32(child + 8)
    } else {
        0
    }
}
fn container_of(e: &Engine, this: u32) -> u32 {
    let object = if this != 0 { e.mem.u32(this + 8) } else { 0 };
    object.wrapping_add(0x10)
}
const VSLOT_CHILD: u32 = 0x14;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const VSLOT_CHILD_CAN_SHARE: u32 = 0xd0;
// Typed from 00cd2e50
pub fn bhk_shape_collection_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    first_argument: u32,
    second_argument: u32,
) {
    let container = container_of(e, this.addr());
    let mut key = e.vcall(container, VSLOT_FIRST_KEY, &args![]).u32();
    // The 0x200-byte buffer is a local of the whole frame (stack offset -0x220, used for every key):
    // the child slot 0x14 answers can be built in it and its `+8` is read after the call, so
    // the buffer lives for the whole walk. (Scoped to the slot call alone, the `+8` was read
    // from a freed block.)
    e.with_stack(CHILD_BUFFER_SIZE, |e, buffer| {
        while key != END_KEY {
            let mut shape = 0;
            if this.addr() != 0 {
                let object = e.mem.u32(this.addr() + 8);
                if object != 0 {
                    shape = child_shape(e, object.wrapping_add(0x10), key, buffer);
                }
            }
            let container = container_of(e, this.addr());
            key = e.vcall(container, VSLOT_NEXT_KEY, &args![key]).u32();
            if shape == 0 {
                break;
            }
            e.vcall(
                shape,
                VSLOT_CHILD_BUILD_DISPLAY,
                &args![first_argument, second_argument],
            );
        }
    });
}

// Typed from 00cd2f10
pub fn bhk_shape_collection_can_share(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let mut result = e.call(SHAPE_CAN_SHARE, &args![this, other]).bool();
    if !result {
        return false;
    }
    let container = container_of(e, this.addr());
    let mut key = e.vcall(container, VSLOT_FIRST_KEY, &args![]).u32();
    // The frame's 0x200-byte buffer, live for the whole walk as in `BuildDisplayGeometry`.
    e.with_stack(CHILD_BUFFER_SIZE, |e, buffer| {
        while key != END_KEY && result {
            if this.addr() != 0 {
                let object = e.mem.u32(this.addr() + 8);
                if object != 0 {
                    let shape = child_shape(e, object.wrapping_add(0x10), key, buffer);
                    if shape != 0 {
                        result = e.vcall(shape, VSLOT_CHILD_CAN_SHARE, &args![other]).bool();
                    }
                }
            }
            let container = container_of(e, this.addr());
            key = e.vcall(container, VSLOT_NEXT_KEY, &args![key]).u32();
        }
    });
    result
}
