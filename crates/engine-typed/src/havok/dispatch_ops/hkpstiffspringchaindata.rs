use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHAIN_DATA_VTABLE: u32 = 0x010e_b98c;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00e3b060
pub fn the_loaded_object_constructor_runs_the_atom_init_twice_when_the_flag_is_set(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let atom = object + 0xc;
    if flag != 0 {
        let word = e.mem.u32(atom + 8);
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(word)
            )
        );
        if flag != 0 {
            typed_call!(
                FAMILY,
                0x00d2_1ce0,
                crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                    e,
                    Ptr::new(atom),
                    Ptr::new(object)
                )
            );
        }
    }
    this
}

// Typed from 00e3b0a0
pub fn the_destructor_body_frees_owned_storage_by_the_capacity(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(object + 0x20);
    e.mem.set_u32(object + 0x1c, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(object + 0x18);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(0x30);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(object + 0x18, 0);
    e.mem.set_u32(object + 0x20, 0x8000_0000);
    e.mem.set_u32(object, BASE_VTABLE);
}
