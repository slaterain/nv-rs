use engine_core::prelude::*;

// Typed from 00e60660
pub fn base_member_address_or_null(_e: &mut Engine, this: Ptr) -> Ptr {
    if this.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(this.addr().wrapping_add(0x14))
    }
}

// Typed from 00e606c0
pub fn copy_the_vector_the_member_points_at(e: &mut Engine, this: Ptr, out: Ptr) {
    let source = e.mem.u32(this.addr().wrapping_add(0x18));
    for lane in 0..4u32 {
        let word = e.mem.u32(source.wrapping_add(4 * lane));
        e.mem.set_u32(out.addr().wrapping_add(4 * lane), word);
    }
}
