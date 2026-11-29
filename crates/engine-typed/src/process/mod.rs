//! The process family (the update half's fifth group, stage 1): the process lists' passes over the
//! low, middle-low and middle-high process actors that `ProcessLists::UpdateProcessLists` runs on the
//! main thread, and the process array they walk. In the crowded Goodsprings street the low-process
//! pass (`0096b050`) runs on about one frame in three and walks about 2,000 actors each time, and
//! `ProcessArray::RemoveActor` searches the array from a level's start for each actor that leaves a
//! level (about 14 a frame, over 1,000 elements each): by the profile of 2026-11-11 a spike of about
//! 1 ms (quiet machine) on the frames the pass runs.
//!
//! - [`array`]: the process array (`ProcessArray`): the levels' starts and ends, the element
//!   store, the search (a plain loop over the element block), the removal and
//!   the cursors' correction;
//! - [`levels`]: the three level passes (`0096b050`, `0096b470`, `0096b810`) with the hour test,
//!   the actor update and the removal of the actors that left a level.
//! - [`bones`]: `ProcessLists::ParallelUpdateAnimationScenegraph` (`0096c970`), the actors' postponed
//!   bone updates after the frame is shown, and `NV_PAR_BONES`, which walks them on helper engines
//!   (other families' passes there; this family's code stays on main).
//! - [`forget`]: the clean-up when a reference goes away (`0096f600`, `00976680`), which walks every
//!   actor of the process lists for each reference a cell unload or a fast travel frees.
//! - [`update`]: `ProcessLists::UpdateProcessLists` (`0096d810`), the per-frame update that runs the
//!   three passes (P1, after the frame is shown), and the system time clock's getter and setter,
//!   with the queued list it empties (`008d1560`) and the player's first action's object and kind
//!   (`009640b0`, `00964060`) it reads.
//!
//! What stays by address: the actor's own update (its vtable slot `0x25c`), its script
//! (`TESObjectREFR::RunScript`), `LowProcess::ComputeLastTimeProcessed`, the process type,
//! `Calendar::GetHour`, the actor list container, the process objects' slots and the clock import.
//!
//! Stage 1: the objects stay in guest memory where the game made them; each function stays
//! registered at its exe address. **Threads and floats.** The three passes run on the main thread
//! only (`UpdateProcessLists` runs from the main loop), and they hold the family's only float
//! maths: the hours read as floats, their difference one `f32` subtraction (the main thread's
//! 24-bit precision), compared with the exe's double constants exactly. The array's level head and
//! tail, its element store and the last-hour getter are shared code that the loading, AI and Havok
//! threads reach too; they are integer or bit-exact (the getter's one float is moved, quieted as the
//! x87 moves it, never computed), so they are the same on any thread. The row says
//! [`Threads::Main`] because that is where its float maths runs, and the tests compare under the
//! main thread's control word.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod after_draw;
pub mod array;
pub mod bones;
pub mod forget;
pub mod levels;
pub mod update;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(28);

/// `NV_TYPED=process`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static PROCESS: Family = Family {
    name: "process",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Main,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005d_e0f0, array::level_head(Ptr, u32) -> u32),
        entry!(0x005b_e5c0, array::level_tail(Ptr, u32) -> u32),
        entry!(0x0096_ae90, array::set_element(Ptr, u32, Ptr)),
        entry!(0x0096_ab20, array::level_of(Ptr, u32) -> i32),
        entry!(0x0096_abc0, array::find(Ptr, u32, i32) -> u32),
        entry!(0x0096_aa40, array::remove_at(Ptr, u32)),
        entry!(0x0096_ac30, array::correct_cursors(Ptr)),
        entry!(0x0096_aaf0, array::remove_actor(Ptr, u32, i32)),
        entry!(0x007d_f1f0, levels::hour_last_processed(Ptr) -> f32),
        entry!(0x0096_b050, levels::update_low(Ptr, f32, u32)),
        entry!(0x0096_b470, levels::update_middle_low(Ptr, f32, u32)),
        entry!(0x0096_b810, levels::update_middle_high(Ptr, f32, u32)),
        entry!(0x0096_f600, forget::null_out_target_ref(Ptr, u32, u8)),
        entry!(0x0097_6680, forget::reference_destructed(Ptr, u32)),
        entry!(0x0096_c240, after_draw::projectiles_step(Ptr, u32)),
        entry!(0x0096_c710, after_draw::merge_detection(Ptr)),
        entry!(0x008f_63e0, after_draw::merge_detection_lists(Ptr, Ptr)),
        entry!(0x0097_81d0, after_draw::ragdoll_step(Ptr, f32)),
        entry!(0x0096_c970, bones::parallel_update_animation_scenegraph(Ptr)),
        entry!(0x0096_d810, update::update_process_lists(Ptr)),
        entry!(0x0096_d490, update::system_time_clock(Ptr) -> f32),
        entry!(0x0096_d4b0, update::set_system_time_clock(Ptr, f32)),
        entry!(0x008d_1560, update::run_queued_list()),
        entry!(0x0096_40b0, update::first_action_object(Ptr) -> u32),
        entry!(0x0096_4060, update::first_action_kind(Ptr) -> u32),
        entry!(0x0097_23f0, update::update_crimes(Ptr)),
        entry!(0x008d_5bc0, update::update_barks()),
    ]
}
