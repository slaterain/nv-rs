use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn release_path(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let flags = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
// Typed from 00e4a5a0
pub fn found_path_applies_the_clamped_transforms_in_order(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    out: u32,
    limit: i32,
) -> u32 {
    e.with_stack(0xa0, |e, frame| {
        let array = frame.addr();
        e.mem.set_u32(array, array.wrapping_add(0xc));
        e.mem.set_u32(array.wrapping_add(4), 0);
        e.mem.set_u32(array.wrapping_add(8), 0x8000_0020);
        let not_found = typed_call!(FAMILY,0x00e4_a540, crate::havok::dispatch_ops::support_116_tail_call_uses_the_node_at_0x14::tail_call_uses_the_node_at_0x14(e, this, target, array));
        if not_found != 0 {
            release_path(e, array);
            return 1;
        }
        for row in 0..4u32 {
            store_vec(e, out.wrapping_add(16 * row), [0.0; 4]);
        }
        for diagonal in [0u32, 0x14, 0x28, 0x3c] {
            e.mem.set_u32(out.wrapping_add(diagonal), 0x3f80_0000);
        }
        let mut index = 0i32;
        if e.mem.i32(array.wrapping_add(4)) > 0 {
            loop {
                let nodes = e.mem.u32(array);
                let node = e
                    .mem
                    .u32(nodes.wrapping_add((index as u32).wrapping_mul(4)));
                let count = e.mem.i32(node.wrapping_add(0x20));
                let chosen = if limit >= count {
                    count.wrapping_sub(1)
                } else {
                    limit
                };
                let transform = (chosen as u32)
                    .wrapping_shl(6)
                    .wrapping_add(e.mem.u32(node.wrapping_add(0x1c)));
                typed_call!(FAMILY,0x00de_8e50, crate::havok::matrix_four::postmultiply_four(e, Ptr::new(out), Ptr::new(transform)));
                index += 1;
                if index >= e.mem.i32(array.wrapping_add(4)) {
                    break;
                }
            }
        }
        release_path(e, array);
        0
    })
}
