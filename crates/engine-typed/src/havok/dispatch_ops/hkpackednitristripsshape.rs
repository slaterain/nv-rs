use engine_core::prelude::*;
const DATA_BASE_DESTRUCT: u32 = 0x00a5_d3d0;
const DATA_VTABLE: u32 = 0x010c_740c;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const BASE_ENDED_VTABLE: u32 = 0x010c_6fb0;
const CONTAINER_VTABLE: u32 = 0x010c_753c;
const SHAPE_ENDED_VTABLE: u32 = 0x0102_e388;
const SHAPE_VTABLE: u32 = 0x010c_755c;
fn release_ni_object(e: &mut Engine, object: u32) {
    let count = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .i32();
    if count == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00ca3570
pub fn the_data_destructor_frees_the_set_blocks_in_order(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, DATA_VTABLE);
    for offset in [0x14, 0x18, 0x24, 0x20] {
        let block = e.mem.u32(this + offset);
        if block != 0 {
            e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, block]);
        }
    }
    e.call(DATA_BASE_DESTRUCT, &args![this]);
}

// Typed from 00ca3b90
pub fn the_shape_destructor_releases_the_data_and_ends_with_its_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + 0x10, CONTAINER_VTABLE);
    let data = e.mem.u32(this + 0x84);
    if data != 0 {
        release_ni_object(e, data);
        e.mem.set_u32(this + 0x84, 0);
    }
    let data = e.mem.u32(this + 0x84);
    if data != 0 {
        release_ni_object(e, data);
    }
    e.mem.set_u32(this + 0x10, BASE_ENDED_VTABLE);
    e.mem.set_u32(this, SHAPE_ENDED_VTABLE);
}
