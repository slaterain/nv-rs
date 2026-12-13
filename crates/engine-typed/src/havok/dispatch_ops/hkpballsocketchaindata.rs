use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn load_bits_16(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_bits_16(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, word) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
const CHAIN_DATA_VTABLE: u32 = 0x010d_0c8c;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00d53d30
pub fn push_pair_copies_both_vectors_after_the_last_element(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let array = this.addr() + 0x18;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                0x20u32 as i32
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = (size << 5).wrapping_add(e.mem.u32(array));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    let first_vector = load_bits_16(e, first.addr());
    store_bits_16(e, slot, first_vector);
    let second_vector = load_bits_16(e, second.addr());
    store_bits_16(e, slot + 0x10, second_vector);
}

// Typed from 00d53df0
pub fn loaded_constructor_runs_the_atom_init_twice_only_with_the_flag(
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

// Typed from 00d53e30
pub fn destructor_frees_owned_storage_and_restores_the_base_vtable(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, CHAIN_DATA_VTABLE);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(object + 0x20);
    e.mem.set_u32(object + 0x1c, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(object + 0x18);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 5]);
    }
    e.mem.set_u32(object + 0x18, 0);
    e.mem.set_u32(object + 0x20, 0x8000_0000);
    e.mem.set_u32(object, BASE_VTABLE);
}
