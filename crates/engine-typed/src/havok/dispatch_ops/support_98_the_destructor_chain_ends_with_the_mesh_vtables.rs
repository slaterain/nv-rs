use engine_core::prelude::*;
const COLLECTION_INTERFACE_VTABLE: u32 = 0x010c_c344;
const COLLECTION_VTABLE: u32 = 0x010c_c364;
const CONTAINER_INTERFACE_VTABLE: u32 = 0x010c_6fb0;
const MESH_INTERFACE_VTABLE: u32 = 0x010d_7734;
const MESH_VTABLE: u32 = 0x010d_7754;
const SHAPE_VTABLE: u32 = 0x0103_05a8;
const SUBPART_SIZE: u32 = 0x38;
// Typed from 00dcd380
pub fn the_destructor_chain_ends_with_the_mesh_vtables(
    e: &mut Engine,
    this: u32,
    flag: u32,
) -> u32 {
    e.mem.set_u32(this, SHAPE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(this + 0xc, 0);
    }
    e.mem.set_u32(this + 0x10, CONTAINER_INTERFACE_VTABLE);
    e.mem.set_u32(this, COLLECTION_VTABLE);
    e.mem.set_u32(this + 0x10, COLLECTION_INTERFACE_VTABLE);
    if flag != 0 {
        e.mem.set_u32(this + 0xc, 7);
        e.mem.set_u8(this + 0x15, 3);
    }
    e.mem.set_u32(this, MESH_VTABLE);
    e.mem.set_u32(this + 0x10, MESH_INTERFACE_VTABLE);
    if flag != 0 {
        if e.mem.i32(this + 0x38) > 0 {
            let mut index = 0i32;
            let mut offset = 0u32;
            loop {
                let subparts = e.mem.u32(this + 0x34);
                let at = offset.wrapping_add(subparts).wrapping_add(0x11);
                if e.mem.u8(at) == 0 {
                    e.mem.set_u8(at, 1);
                }
                index += 1;
                offset = offset.wrapping_add(SUBPART_SIZE);
                if index >= e.mem.i32(this + 0x38) {
                    break;
                }
            }
        }
        e.mem.set_u32(this + 0xc, 0x17);
        e.mem.set_u8(this + 0x15, 5);
    }
    this
}
