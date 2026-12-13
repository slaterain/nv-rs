use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MESH_SECTION_VTABLE: u32 = 0x010e_9b7c;
// Typed from 00e61720
pub fn makes_a_copy_with_the_vtable(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, MESH_SECTION_VTABLE);
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, 0);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x14, 0x8000_0000);
    e.mem.set_u32(t + 0x18, 0);
    e.mem.set_u32(t + 0x24, 0x8000_0000);
    e.mem.set_u32(t + 0x1c, 0);
    e.mem.set_u32(t + 0x20, 0);
    typed_call!(FAMILY,0x00e6_1770, crate::havok::dispatch_ops::support_116_assigns_pointers_and_arrays_with_reference_counts::assigns_pointers_and_arrays_with_reference_counts(e, this, source)).cast::<()>()
}
