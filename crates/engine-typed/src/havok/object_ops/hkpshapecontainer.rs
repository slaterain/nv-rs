use engine_core::prelude::*;

// Typed from 00d1f1e0
pub fn hkp_shape_container_get_num_child_shapes(e: &mut Engine, this: Ptr) -> i32 {
    let mut count = 0i32;
    let mut key = e.vcall(this.addr(), 0x8, &args![]).i32();
    while key != -1 {
        key = e.vcall(this.addr(), 0xc, &args![key]).i32();
        count = count.wrapping_add(1);
    }
    count
}
