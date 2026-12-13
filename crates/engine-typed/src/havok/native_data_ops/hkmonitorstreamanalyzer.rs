use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_NAME: u32 = 0x4c;
fn allocate_node(e: &mut Engine, parent: u32, name: u32, kind: u32) -> u32 {
    let allocator = heap_allocator(e);
    let block = e.vcall(allocator, 4, &args![NODE_SIZE]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY,0x00e0_d000, crate::havok::dispatch_ops::hkmonitorstreamanalyzer::the_node_constructor_clears_the_node_and_joins_its_parent(e, Ptr::new(block), Ptr::new(parent), name, kind))
        .addr()
}
fn child_at(e: &Engine, node: u32, index: u32) -> u32 {
    let data = e.mem.u32(node + CHILDREN);
    e.mem.u32(data.wrapping_add(index.wrapping_mul(4)))
}
fn child_count(e: &Engine, node: u32) -> i32 {
    e.mem.i32(node + CHILDREN + 4)
}
const CHILDREN: u32 = 0x30;
const NODE_SIZE: u32 = 0x58;
fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00e0d100
pub fn create_new_node(e: &mut Engine, parent: u32, name: u32, kind: u32, search: u8) -> u32 {
    if search != 0 && parent != 0 && name != 0 {
        let mut at = 0u32;
        while (at as i32) < child_count(e, parent) {
            let child = child_at(e, parent, at);
            let child_name = e.mem.u32(child + NODE_NAME);
            if child_name != 0
                && typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        Ptr::new(child_name),
                        Ptr::new(name)
                    )
                ) as u32
                    == 0
            {
                return child_at(e, parent, at);
            }
            at += 1;
        }
    }
    allocate_node(e, parent, name, kind)
}
