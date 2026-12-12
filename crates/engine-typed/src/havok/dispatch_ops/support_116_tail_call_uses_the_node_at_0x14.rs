use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e4a540
pub fn tail_call_uses_the_node_at_0x14(e: &mut Engine, this: Ptr, target: u32, path: u32) -> u32 {
    let node = e.mem.u32(this.addr().wrapping_add(0x14));
    typed_call!(FAMILY,0x00e3_ed00, crate::havok::dispatch_ops::support_113_counts_every_node_below::path_to_a_node_stays_in_the_array(e, Ptr::new(node), target, path))
}
