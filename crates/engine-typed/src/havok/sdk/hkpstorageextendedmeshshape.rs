use engine_core::prelude::*;
const TRIANGLES_STORAGE_VTABLE: u32 = 0x010c_fd84;
// Typed from 00d4aef0
pub fn the_triangle_storage_constructor_empties_all_eight_arrays(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, TRIANGLES_STORAGE_VTABLE);
    e.mem.set_u16(object + 6, 1);
    for array in [8, 0x14, 0x20, 0x2c, 0x38, 0x44, 0x50, 0x5c] {
        e.mem.set_u32(object + array, 0);
        e.mem.set_u32(object + array + 4, 0);
        e.mem.set_u32(object + array + 8, 0x8000_0000);
    }
    this
}
