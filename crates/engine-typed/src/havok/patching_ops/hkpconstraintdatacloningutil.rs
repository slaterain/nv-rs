use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_constraint_atoms(
    e: &mut Engine,
    source: Ptr,
    size: u32,
    initialize_block: impl FnOnce(&mut Engine, Ptr) -> Ptr,
    offset: u32,
    length: u32,
) -> Ptr {
    let block = allocate_block(e, size);
    let object = initialize_block(e, Ptr::new(block));
    typed_call!(
        FAMILY,
        0x00cb_1260,
        crate::havok::callback_ops::hkstring::hk_string_mem_cpy(
            e,
            Ptr::new(object.addr() + offset),
            Ptr::new(source.addr() + offset),
            length
        )
    );
    object
}
fn allocate_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d855c0
pub fn the_unnamed_copy_runs_this_units_constructor(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(
        e,
        source,
        0xb0,
        |e, block| {
            typed_call!(FAMILY,0x00d8_4bd0,crate::havok::sdk::hkpconstraintdatacloningutil::the_constructor_sets_the_identity_blocks(e,block))
        },
        0x10,
        0x94,
    )
}
