use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_constraint_atoms(
    e: &mut Engine,
    source: Ptr,
    size: u32,
    constructor: u32,
    offset: u32,
    length: u32,
) -> Ptr {
    let block = allocate_block(e, size);
    let object: Ptr = e.call(constructor, &args![block]).ptr();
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
// Typed from 00d85360
pub fn copy_constraint_atoms_ball_and_socket(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0x50, 0x00d5_4290, 0x10, 0x38)
}

// Typed from 00d853a0
pub fn copy_constraint_atoms_hinge(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xb0, 0x00cb_e7b0, 0x10, 0x9c)
}

// Typed from 00d853f0
pub fn copy_constraint_atoms_limited_hinge(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xe0, 0x00cb_9090, 0x10, 0xcc)
}

// Typed from 00d85440
pub fn copy_constraint_atoms_point_to_path(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xb0, 0x00de_e750, 0xc, 0xc)
}

// Typed from 00d85490
pub fn copy_constraint_atoms_prismatic(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xd0, 0x00d4_fe80, 0x10, 0xc0)
}

// Typed from 00d854e0
pub fn copy_constraint_atoms_ragdoll(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0x140, 0x00cd_f2f0, 0x10, 0x130)
}

// Typed from 00d85530
pub fn copy_constraint_atoms_stiff_spring(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0x50, 0x00d4_f0f0, 0x10, 0x38)
}

// Typed from 00d85570
pub fn copy_constraint_atoms_wheel(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0x160, 0x00d4_edc0, 0x10, 0x124)
}

// Typed from 00d85610
pub fn each_copy_function_builds_its_object_and_copies_its_range_17(
    e: &mut Engine,
    source: Ptr,
) -> Ptr {
    copy_constraint_atoms(e, source, 0x80, 0x00de_efd0, 0x10, 0x70)
}

// Typed from 00d85660
pub fn copy_constraint_atoms_hinge_limits(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xa0, 0x00d5_2fc0, 0x10, 0x84)
}

// Typed from 00d856b0
pub fn copy_constraint_atoms_ragdoll_limits(e: &mut Engine, source: Ptr) -> Ptr {
    copy_constraint_atoms(e, source, 0xc0, 0x00d4_f2a0, 0x10, 0xac)
}
