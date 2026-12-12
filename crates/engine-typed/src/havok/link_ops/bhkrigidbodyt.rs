use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VSLOT_SET_HAVOK_ASSERT_STATE: u32 = 0xfc;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cb3a40
pub fn bhk_rigid_body_t_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![0u32]);
    let clone = typed_call!(
        FAMILY,
        0x00cb_39d0,
        crate::havok::service_ops::bhkrigidbodyt::allocates_an_aligned_block_and_constructs_it(e)
    )
    .cast::<()>();
    typed_call!(
        FAMILY,
        0x00cb_30d0,
        crate::havok::dispatch_ops::bhkrigidbodyt::bhk_rigid_body_t_copy_members(
            e,
            this,
            clone.addr(),
            process
        )
    );
    e.vcall(this.addr(), VSLOT_SET_HAVOK_ASSERT_STATE, &args![1u32]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}
