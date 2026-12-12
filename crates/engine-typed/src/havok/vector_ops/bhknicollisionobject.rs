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
// Typed from 00c6b860
pub fn the_second_lookup_reads_offset_0x88(e: &mut Engine, node: Ptr, name: u32) -> bool {
    named_object_float_is_positive(e, node, name, 0x88)
}
