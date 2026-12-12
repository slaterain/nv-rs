use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LARGE_FLOAT: u32 = 0x0104_da48;
fn push_node(e: &mut Engine, array: u32, node: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), node);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
// Typed from 00d1dbb0
pub fn grows_and_frees_a_deep_stack(e: &mut Engine, tree: Ptr, point: u32, callback: u32) {
    let root = e.mem.u32(tree.addr() + 0x10);
    if root == 0 {
        return;
    }
    let large = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
    e.with_stack(0x270, |e, frame| {
        let t = frame.addr();
        e.mem.set_u32(t + 0x14, large);
        e.mem.set_u32(t + 0x20, t + 0x2c);
        e.mem.set_u32(t + 0x24, 0);
        e.mem.set_u32(t + 0x28, 0x8000_0080);
        let stack = t + 0x20;
        if e.mem.u32(root + 0x28) & 0x8000_0000 != 0 {
            e.vcall(callback, 4, &args![root]);
        } else {
            push_node(e, stack, root);
            loop {
                let size = e.mem.u32(stack + 4);
                let data = e.mem.u32(stack);
                let node = e
                    .mem
                    .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4));
                e.mem.set_u32(stack + 4, size.wrapping_sub(1));
                if e.mem.u32(node + 0x28) & 0x8000_0000 != 0 {
                    let answer = e.vcall(callback, 4, &args![node]).f64();
                    let best_bits = store_float(answer);
                    e.mem.set_u32(t + 0x14, best_bits);
                    if x87_load32(best_bits) == 0.0 {
                        break;
                    }
                } else {
                    let container = tree.addr() + 0x1c;
                    let first_index = e.mem.u32(node + 0x20);
                    let first = typed_call!(FAMILY,0x00d9_a4c0, crate::havok::scalar::triangle_record_address(e, Ptr::new(container), first_index));
                    let second_index = e.mem.u32(node + 0x24);
                    let second = typed_call!(FAMILY,0x00d9_a4c0, crate::havok::scalar::triangle_record_address(e, Ptr::new(container), second_index));
                    for lane in 0..4 {
                        let low = e.mem.u32(first + lane * 4);
                        let high = e.mem.u32(first + 0x10 + lane * 4);
                        e.mem.set_u32(t + 0x230 + lane * 4, low);
                        e.mem.set_u32(t + 0x240 + lane * 4, high);
                    }
                    for lane in 0..4 {
                        let low = e.mem.u32(second + lane * 4);
                        let high = e.mem.u32(second + 0x10 + lane * 4);
                        e.mem.set_u32(t + 0x250 + lane * 4, low);
                        e.mem.set_u32(t + 0x260 + lane * 4, high);
                    }
                    let first_distance = f64::from(typed_call!(FAMILY,0x00d1_bad0, crate::havok::sdk::support_92_is_zero_inside_and_the_squared_distance_outside::is_zero_inside_and_the_squared_distance_outside(e, t + 0x230, point)));
                    e.mem.set_u32(t + 0x1c, store_float(first_distance));
                    let second_distance = f64::from(typed_call!(FAMILY,0x00d1_bad0, crate::havok::sdk::support_92_is_zero_inside_and_the_squared_distance_outside::is_zero_inside_and_the_squared_distance_outside(e, t + 0x250, point)));
                    e.mem.set_u32(t + 0x18, store_float(second_distance));
                    let a = x87_load32(e.mem.u32(t + 0x1c));
                    let best = x87_load32(e.mem.u32(t + 0x14));
                    let b = x87_load32(e.mem.u32(t + 0x18));
                    let selector = (u32::from(best > a) + if b < best { 2 } else { 0 }) & 3;
                    match selector {
                        1 => push_node(e, stack, first),
                        2 => push_node(e, stack, second),
                        3 => {
                            if b > a {
                                push_node(e, stack, second);
                                push_node(e, stack, first);
                            } else {
                                push_node(e, stack, first);
                                push_node(e, stack, second);
                            }
                        }
                        _ => {}
                    }
                }
                if e.mem.u32(stack + 4) == 0 {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(stack + 8);
        e.mem.set_u32(stack + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(stack);
            let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
    });
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
