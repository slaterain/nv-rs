use super::layouts::BhkMultithreadedSystem;
use engine_core::prelude::*;
const NUM_THREADS_SETTING_NAME: u32 = 0x010c_9244;
const SETTING_CONSTRUCTOR: u32 = 0x0045_cfe0;
// Typed from 00cbf400
pub fn bhk_multithreaded_system_bhk_multithreaded_system(
    e: &mut Engine,
    this: Ptr<BhkMultithreadedSystem>,
) -> Ptr<BhkMultithreadedSystem> {
    e.call(
        SETTING_CONSTRUCTOR,
        &args![this, NUM_THREADS_SETTING_NAME, 1u32],
    );
    e.set(this, BhkMultithreadedSystem::uiMTResourceOwner, 0);
    e.set(this, BhkMultithreadedSystem::pCurrentMTWorld, Ptr::NULL);
    e.set(this, BhkMultithreadedSystem::pJobQueue, Ptr::NULL);
    e.set(this, BhkMultithreadedSystem::pJobThreadPool, Ptr::NULL);
    this
}
