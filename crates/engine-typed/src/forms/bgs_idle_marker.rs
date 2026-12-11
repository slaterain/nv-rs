//! `BGSIdleMarker`'s functions (the Xbox PDB's `bgsidlemarker` source unit), each as the exe does
//! it.
//!
//! Its save is the form's own save wrapping the idle collection's at +0x30: `TESForm::StartForm`
//! and `CloseForm` are this family's typed calls, and the collection's save is
//! [`super::bgs_idle_collection::save`]'s.
//!
//! No floats.

use super::{bgs_idle_collection, tesform, FAMILY};
use engine_core::{typed_call, Engine};

/// The idle collection component.
const IDLE_COLLECTION: u32 = 0x30;

// Typed from 005e7ed0
/// `BGSIdleMarker::Save`: starts the form, saves the idle collection at +0x30 and closes the
/// form.
pub fn save(e: &mut Engine, this: u32) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this));
    typed_call!(
        FAMILY,
        0x0047_99f0,
        bgs_idle_collection::save(e, this + IDLE_COLLECTION)
    );
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this));
}
