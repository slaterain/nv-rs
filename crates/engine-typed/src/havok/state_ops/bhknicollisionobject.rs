use super::layouts::BhkNiCollisionObject;
use engine_core::prelude::*;
fn named_object_float_is_positive(e: &mut Engine, node: Ptr, name: u32, offset: u32) -> bool {
    if node.is_null() {
        return false;
    }
    let mut target = node.addr();
    if name != 0 {
        let handle = e.call(FIXED_STRING_CREATE, &args![name]).u32();
        let found = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            e.vcall(node.addr(), 0x9c, &args![slot]).u32()
        });
        release_fixed_string(e, handle);
        if found != 0 {
            target = found;
        }
    }
    0.0 < e.mem.f32(target + offset)
}
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const BASE_LOAD_BINARY: u32 = 0x00a8_0fd0;
const STREAM_FINISH_BINARY: u32 = 0x00a6_45b0;
fn stream_flags(
    e: &mut Engine,
    stream_io: u32,
    function_slot: u32,
    this: Ptr<BhkNiCollisionObject>,
) {
    let function = e.mem.u32(stream_io + function_slot);
    let moved = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 2);
        e.call(
            function,
            &args![stream_io, this.addr() + 0xc, 2u32, size, 1u32],
        )
        .u32()
    });
    let total = e.mem.u32(stream_io + 4);
    e.mem.set_u32(stream_io + 4, total.wrapping_add(moved));
}
// Typed from 00c6b7b0
pub fn bhk_ni_collision_object_get_face_up(e: &mut Engine, node: Ptr, name: u32) -> bool {
    named_object_float_is_positive(e, node, name, 0x84)
}

// Typed from 00c6c330
pub fn bhk_ni_collision_object_load_binary(
    e: &mut Engine,
    this: Ptr<BhkNiCollisionObject>,
    stream: Ptr,
) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let stream_io = e.mem.u32(stream.addr() + 0x24c);
    stream_flags(e, stream_io, 8, this);
    e.call(STREAM_FINISH_BINARY, &args![stream]);
}
