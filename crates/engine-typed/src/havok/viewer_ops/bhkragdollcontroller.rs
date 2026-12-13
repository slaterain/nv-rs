use engine_core::prelude::*;
fn map_destruct(e: &mut Engine, this: u32, vtable: u32) {
    e.mem.set_u32(this, vtable);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let storage = e.mem.u32(this + 8);
    e.call(HEAP_FREE, &args![storage]);
}
const HEAP_FREE: u32 = 0x00aa_10f0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
fn derived_map_destruct(e: &mut Engine, this: u32, derived: u32, base: u32) {
    e.mem.set_u32(this, derived);
    e.call(MAP_REMOVE_ALL, &args![this]);
    map_destruct(e, this, base);
}
fn map_delete(e: &mut Engine, this: Ptr, vtable: u32, flags: u32) -> Ptr {
    map_destruct(e, this.addr(), vtable);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn simple_array_destruct(e: &mut Engine, this: u32, vtable: u32) {
    let data = e.mem.u32(this + 4);
    e.mem.set_u32(this, vtable);
    if data != 0 {
        let free = e.mem.u32(vtable + 8);
        e.call(free, &args![this, data]);
        e.mem.set_u32(this + 4, 0);
        e.mem.set_u32(this + 0xc, 0);
        e.mem.set_u32(this + 8, 0);
    }
}
// Typed from 00c75cc0
pub fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage(
    e: &mut Engine,
    this: Ptr,
) {
    map_destruct(e, this.addr(), 0x010c_4c64);
}

// Typed from 00c75d90
pub fn derived_map_destructors_run_both_levels(e: &mut Engine, this: Ptr) {
    derived_map_destruct(e, this.addr(), 0x010c_4c84, 0x010c_4c64);
}

// Typed from 00c75e00
pub fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov2(
    e: &mut Engine,
    this: Ptr,
) {
    map_destruct(e, this.addr(), 0x010c_4ca4);
}

// Typed from 00c75ed0
pub fn derived_map_destructors_run_both_levels_ov2(e: &mut Engine, this: Ptr) {
    derived_map_destruct(e, this.addr(), 0x010c_4cc4, 0x010c_4ca4);
}

// Typed from 00c75f80
pub fn map_destructor_bodies_store_their_vtable_empty_the_map_and_free_the_storage_ov3(
    e: &mut Engine,
    this: Ptr,
) {
    map_destruct(e, this.addr(), 0x010c_4cf8);
}

// Typed from 00c75fa0
pub fn derived_map_destructors_run_both_levels_ov3(e: &mut Engine, this: Ptr) {
    derived_map_destruct(e, this.addr(), 0x010c_4d18, 0x010c_4cf8);
}

// Typed from 00c76030
pub fn map_scalar_deleting_destructors_delete_only_on_bit_zero(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    map_delete(e, this, 0x010c_4c64, flags)
}

// Typed from 00c76070
pub fn map_scalar_deleting_destructors_delete_only_on_bit_zero_ov2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    map_delete(e, this, 0x010c_4ca4, flags)
}

// Typed from 00c760b0
pub fn map_scalar_deleting_destructors_delete_only_on_bit_zero_ov3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    map_delete(e, this, 0x010c_4cf8, flags)
}

// Typed from 00c7a630
pub fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(
    e: &mut Engine,
    this: Ptr,
) {
    simple_array_destruct(e, this.addr(), 0x010c_4db8);
}

// Typed from 00c7a660
pub fn simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(
    e: &mut Engine,
    this: Ptr,
) {
    simple_array_destruct(e, this.addr(), 0x010c_4ce4);
}
