use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn allocate_aligned(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x50u32])
        .u32();
    let shift = 0x10u8.wrapping_sub(block.to_le_bytes()[0] & 0xf);
    let object = block.wrapping_add(u32::from(shift));
    e.mem.set_u8(object.wrapping_sub(1), shift);
    object
}
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00cb30a0
pub fn bhk_rigid_body_t_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cb_2ff0,
        crate::havok::dispatch_ops::bhkrigidbodyt::bhk_rigid_body_t_destructor(e, this)
    );
    if flags & 1 != 0 && !this.is_null() {
        let shift = u32::from(e.mem.u8(this.addr().wrapping_sub(1)));
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, this.addr().wrapping_sub(shift)],
        );
    }
    this
}

// Typed from 00cb39d0
pub fn allocates_an_aligned_block_and_constructs_it(e: &mut Engine) -> Ptr {
    let object = allocate_aligned(e);
    typed_call!(
        FAMILY,
        0x00cb_3860,
        crate::havok::dispatch_ops::bhkrigidbodyt::constructs_a_rigid_body_t(e, Ptr::new(object))
    )
    .cast::<()>()
}
