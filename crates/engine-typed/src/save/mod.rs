//! The save family: the work a save does in its one frame, made native. A quicksave is one frame of
//! about 100 ms in the port (2026-11-20, the hitch log: 102-105 ms every time); most of it is the
//! body's walk of the changed forms, each form id it writes turned into a save index through the
//! form id map, and the forms' own save code (measure/smooth-200/SAVE-DESIGN.md).
//!
//! - [`refs`]: the form id map (`BGSSaveLoadFormIDMap`): an id's index, got or added (`00846c90`)
//!   and resolved back (`00846d20`); the word maps' `SetAt` (`00844700`) with the item functions
//!   their vtable holds; the three-byte index (`BGSNumericIDIndex`: `0084eaf0`, `00853500`,
//!   `00853570`) and the save buffer's two `SaveFormID`s (`00865db0`, `00865df0`), which every form
//!   reference a save writes goes through. The map's lookup (`00853130`) is the dispatch family's.
//! - [`references_map`]: the references of a save that wait for their cell to load
//!   (`BGSSaveLoadReferencesMap`), with its maps' constructors and destructors.
//!
//! What stays by address: the save buffer's append (`00865570`), the allocator (`00401000`) in
//! [`refs`] ([`references_map`] reaches it through the C runtime family's native `operator new`),
//! and any map whose vtable holds other functions than the word map's (called through the vtable,
//! as the exe calls them).
//!
//! Stage 1: the objects stay in guest memory where the game made them; each function stays
//! registered at its exe address. **Threads.** The save runs on the main thread, but `SetAt` is the
//! one body of every word map's insert (the combat maps the AI threads fill too), so the row says
//! [`Threads::Both`]. There are no floats here: every function is integer and pointer work, exact.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod references_map;
pub mod refs;

/// This family's bit: what each `typed_call!` of it names (assigned by the lead, 2026-11-21).
pub const FAMILY: FamilyId = FamilyId::new(16);

/// `NV_TYPED=save`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static SAVE: Family = Family {
    name: "save",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0046_9860, refs::is_created_id(Ptr, u32) -> bool),
        entry!(0x0084_4700, refs::set_at(Ptr, u32, u32)),
        entry!(0x0084_4a70, refs::new_item(Ptr) -> Ptr),
        entry!(0x006f_99e0, refs::allocate_item(Ptr) -> Ptr),
        entry!(0x0086_3840, refs::set_value(Ptr, Ptr, u32, u32)),
        entry!(0x0084_6c90, refs::get_or_add_index(Ptr, u32) -> u32),
        entry!(0x0084_6d20, refs::resolve_index(Ptr, u32) -> u32),
        entry!(0x0084_eaf0, refs::index_new(Ptr) -> Ptr),
        entry!(0x0085_3500, refs::get_numeric_id(Ptr) -> u32),
        entry!(0x0085_3570, refs::set_numeric_id(Ptr, u32)),
        entry!(0x0086_5db0, refs::save_numeric_form_id(Ptr, u32, u32)),
        entry!(0x0086_5df0, refs::save_form_id(Ptr, Ptr, u32)),
        entry!(0x0085_3240, references_map::delete_item(Ptr, Ptr)),
        entry!(0x0085_3270, references_map::new_bucket_table_a8(Ptr, u32) -> Ptr),
        entry!(0x0085_3370, references_map::new_bucket_table_c8(Ptr, u32) -> Ptr),
        entry!(0x0085_30c0, references_map::new_bucket_table_88(Ptr, u32) -> Ptr),
        entry!(0x0085_2fa0, references_map::new_map_28(Ptr, u32) -> Ptr),
        entry!(0x0085_2fd0, references_map::new_map_48(Ptr, u32) -> Ptr),
        entry!(0x0085_3000, references_map::new_map_68(Ptr, u32) -> Ptr),
        entry!(0x0085_2810, references_map::new_cell_numeric_id_array_map(Ptr) -> Ptr),
        entry!(0x0085_2a70, references_map::new_references_map(Ptr) -> Ptr),
        entry!(0x0085_3210, references_map::destroy_bucket_table_88(Ptr)),
        entry!(0x0085_3340, references_map::destroy_bucket_table_a8(Ptr)),
        entry!(0x0085_3440, references_map::destroy_bucket_table_c8(Ptr)),
        entry!(0x0085_31b0, references_map::destroy_map_28(Ptr)),
        entry!(0x0085_32e0, references_map::destroy_map_48(Ptr)),
        entry!(0x0085_33e0, references_map::destroy_map_68(Ptr)),
        entry!(0x0085_2870, references_map::destroy_cell_numeric_id_array_map(Ptr)),
        entry!(0x0085_2b60, references_map::clear_references_map(Ptr)),
        entry!(0x0085_2ae0, references_map::destroy_references_map(Ptr)),
        entry!(0x0085_2d20, references_map::load_references_for_cell(Ptr, Ptr, u32)),
        entry!(0x0085_2a10, references_map::remove_reference_from_cell_array_map(Ptr, u32, u32)),
        entry!(0x0085_2c00, references_map::add_reference_to_world_cell_array_map(Ptr, u32, u32, Ptr)),
        entry!(0x0085_2cd0, references_map::remove_reference_from_world_cell_array_map(Ptr, u32, u32, Ptr)),
        entry!(0x0085_2e40, references_map::load_changed_reference(Ptr, u32, u32)),
        entry!(0x0085_2840, references_map::delete_cell_numeric_id_array_map(Ptr, u32) -> Ptr),
        entry!(0x0085_3030, references_map::delete_map_28(Ptr, u32) -> Ptr),
        entry!(0x0085_3060, references_map::delete_map_48(Ptr, u32) -> Ptr),
        entry!(0x0085_3090, references_map::delete_map_68(Ptr, u32) -> Ptr),
        entry!(0x0085_3470, references_map::delete_bucket_table_88(Ptr, u32) -> Ptr),
        entry!(0x0085_34a0, references_map::delete_bucket_table_a8(Ptr, u32) -> Ptr),
        entry!(0x0085_34d0, references_map::delete_bucket_table_c8(Ptr, u32) -> Ptr),
    ]
}
