use super::layouts::BhkPrismaticConstraint;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_CLONE_STEP: u32 = 0x00c8_9730;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
// Typed from 00cc7890
pub fn bhk_prismatic_constraint_create_clone(
    e: &mut Engine,
    this: Ptr<BhkPrismaticConstraint>,
    process: Ptr,
) -> Ptr<BhkPrismaticConstraint> {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = e
        .call(0x00cc_7500, &args![])
        .ptr::<BhkPrismaticConstraint>();
    e.call(BASE_CLONE_STEP, &args![this, clone, process]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}
