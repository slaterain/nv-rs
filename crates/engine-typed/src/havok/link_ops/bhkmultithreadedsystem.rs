use super::layouts::BhkMultithreadedSystem;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
// Typed from 00cbf6b0
pub fn bhk_multithreaded_system_acquire_mt_resources(
    e: &mut Engine,
    this: Ptr<BhkMultithreadedSystem>,
    arg: u32,
) {
    let current = e.call(GET_CURRENT_THREAD_ID, &args![]).u32();
    if e.get(this, BhkMultithreadedSystem::uiMTResourceOwner) != current {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), current);
            typed_call!(FAMILY,0x00cb_f540, crate::havok::service_ops::bhkmultithreadedsystem::bhk_multithreaded_system_init_mt_system(e, this.cast(), local, arg));
        });
    }
}
