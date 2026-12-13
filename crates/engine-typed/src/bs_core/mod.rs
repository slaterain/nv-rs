//! Core heaps and input devices from FalloutNV.exe 1.4.0.525.
//! Timers and rumble run with the game or worker thread’s precision. Integer
//! conversions use x87 truncation and the original store width.
//! HeapReplacer, the frame timing fixes and direct file access may replace entries.
//! Those calls use the address table, and registration disables direct family calls.
use engine_core::prelude::*;
use engine_core::typed::{Family, FamilyId, Threads};
pub const FAMILY: FamilyId = FamilyId::new(61);
pub static BS_CORE: Family = Family {
    name: "bs_core",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};
pub mod abstract_heap_setup;
pub mod abstractheap;
pub mod bsblockmemheap;
pub mod bscoremessage;
pub mod bsperformancetimer;
pub mod bsprecisiontimer;
pub mod bsrandom;
pub mod bsreadwritelock;
pub mod bsthread_xenon;
pub mod bstimer;
pub mod heap_lookup;
pub mod heap_visits;
pub mod lock_ops;
pub mod memory_heap;
pub mod memorymanager;
pub mod memorypool;
pub mod oei_io_thread;
pub mod pair;
pub mod performance_counter;
pub mod pool_lifetime;
pub mod pool_map;
pub mod pool_reserve;
pub mod pool_table;
pub mod scrapheap;
pub mod timer_state;
pub mod xcontrols;
pub mod xgamerprofile;
pub mod zerooverheadheap;
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut functions = vec![];
    functions.extend(zerooverheadheap::registrations());
    functions.extend(xcontrols::registrations());
    functions.extend(xgamerprofile::registrations());
    functions.extend(pool_map::registrations());
    functions.extend(performance_counter::registrations());
    functions.extend(timer_state::registrations());
    functions.extend(pair::registrations());
    functions.extend(lock_ops::registrations());
    functions.extend(pool_reserve::registrations());
    functions.extend(pool_lifetime::registrations());
    functions.extend(pool_table::registrations());
    functions.extend(memory_heap::registrations());
    functions.extend(abstract_heap_setup::registrations());
    functions.extend(scrapheap::registrations());
    functions.extend(abstractheap::registrations());
    functions.extend(bsblockmemheap::registrations());
    functions.extend(bscoremessage::registrations());
    functions.extend(bsperformancetimer::registrations());
    functions.extend(bsprecisiontimer::registrations());
    functions.extend(bsrandom::registrations());
    functions.extend(bsreadwritelock::registrations());
    functions.extend(bsthread_xenon::registrations());
    functions.extend(bstimer::registrations());
    functions.extend(memorymanager::registrations());
    functions.extend(memorypool::registrations());
    functions.extend(oei_io_thread::registrations());
    functions.extend(heap_visits::registrations());
    functions.extend(heap_lookup::registrations());
    functions
}
