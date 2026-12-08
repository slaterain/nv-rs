//! The face family (stage 1): the vertex work of a head's face morphing, which every head close to
//! the camera redoes each frame (`BSFaceGenNiNode::UpdateMorphing` after the frame is shown, the
//! translated `00663050`): the base offsets copied into the face geometry's locked vertices, then each
//! morph whose weight is above zero added on top. In the translations every vertex costs several
//! calls by address (the strided cursor's read, write and step, the point's scale and add); here each
//! is a loop over the locked vertex array with direct loads and stores.
//!
//! - [`keyframe`]: `BSFaceGenKeyframe` and `BSFaceGenKeyframeMultiple` (`0064ea80`..`0064fcd0`, the
//!   folded `GetTime` `00488d50`): the weight array's getter, setter and count (`005dd4e0`,
//!   `0064a4d0`, `0044edb0`), the constructors, destructors and assignment, the copy, compare,
//!   strength, availability, the move toward a target and the two merges.
//! - [`morph`]: `BSFaceGenMorphDifferential::ApplyMorph` (`00660860`),
//!   `BSFaceGenMorphStatistical::ApplyMorph` (`00660a90`) and the base copy (`00653340`).
//! - [`head`]: making a head on a loading thread under the face generation lock: the EGM morphs moved
//!   into a new head part's vertices (`0065a970`), the face tint summed from the EGT morphs
//!   (`ApplyCoordinateTexturingToMesh`, `0065b410`) and packed into pixel bytes
//!   (`BSFaceGenImage::GetCompressedImage`, `0064ceb0`).
//! - [`coords`]: the sum of two face coordinate blocks (`00652af0`), which the race menu runs once
//!   a slider at every click.
//! - [`colours`]: the face image's colour vector and its library helpers (`0064db00`..`0064e9c0`):
//!   among them its `assign` (`0064dcf0`) and range `erase` (`0064dc50`), which fill a new tint image
//!   with a copy a texel (65,536 for a face) and empty it again, every click in the race menu.
//! - [`matrix`]: the face matrices' product (`00658360`) and the face shape statistic on it
//!   (`00652230`), which the race menu's slider refresh reads every slider's value with.
//! - [`vectors`]: the 6-byte element vector's `_Tidy` (`0065f430`) without its empty per-element
//!   destroys, which every record of the face data that holds one runs when it goes.
//! - [`sizes`]: the byte sizes of a face model's loaded EGM and EGT data (`0065c110`, `0065c490`), which
//!   the face model map adds up over every model it holds when it checks its memory budget.
//! - [`apply`]: the head's morph pass (`00663050`) with its appliers, the morph data's apply and tables,
//!   the animation data's weight getters, and the exact skip of a reshape that would change nothing.
//!
//! Converted with facegen-001..015 (#1483):
//! - [`streambuf`]: the FaceGen SDK's C++ stream buffers and locale facets.
//! - [`iostream`]: the FaceGen SDK's C++ iostreams.
//! - [`text`]: the FaceGen SDK's text utilities, strings and string containers.
//! - [`mesh_vectors`]: the FaceGen SDK's plain mesh vectors.
//! - [`record_vectors`]: the FaceGen SDK's vectors of mesh records.
//! - [`sdk_files`]: the FaceGen SDK's binary files, TRI/EGM/EGT readers and utilities.
//! - [`controls`]: the FaceGen controls (`FanCtl` files, FanGen controls).
//! - [`manager`]: the class `BSFaceGenManager`: its core, the face model map, the face generation lock and
//!   the string map.
//! - [`model_files`]: the face model file names and the statistics vector.
//! - [`model`]: the class `BSFaceGenModel`.
//! - [`ninode`]: the class `BSFaceGenNiNode`.
//! - [`animation`]: the class `BSFaceGenAnimationData`.
//! - [`image`]: the class `BSFaceGenImage`.
//!
//! What stays by address (a call a morph, not a vertex): the geometry's data and vertex count
//! getters, the locked array's start (`00a67410`), the morph extra data's getter, the data's
//! `MarkAsChanged`, the settings and the nearly-equal test; every virtual call whose slot does not
//! hold this class's own function. None of these functions is an extender's hook
//! (`data/overridable.tsv`), and each stays registered at its exe address, so a call by address
//! still reaches it.
//!
//! Stage 1: the objects stay in guest memory.
//! **Floats.** Heads are morphed on main after the frame is shown; the base copy and the keyframe
//! functions are also reached while a head is made, which may be a loading thread, so the row is
//! [`Threads::Both`] and the tests run under both threads' control words. The float maths is native (ADR-0014's float rule): a result that is
//! one operation on two floats, stored (every vertex step), is plain `f32`, the same float at
//! either precision; the keyframes' two chains run in [`crate::native::Real`] at the running
//! thread's precision and are stored where the exe stores them. The copy has no float maths.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod animation;
pub mod apply;
pub mod colours;
pub mod controls;
pub mod coords;
pub mod head;
pub mod image;
pub mod iostream;
pub mod keyframe;
pub mod manager;
pub mod matrix;
pub mod mesh_vectors;
pub mod model;
pub mod model_files;
pub mod morph;
pub mod ninode;
pub mod record_vectors;
pub mod sdk_files;
pub mod sizes;
pub mod streambuf;
pub mod text;
pub mod vectors;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(26);

/// `NV_TYPED=facegen`. Native code, so on by its differential tests and planted mutants (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static FACEGEN: Family = Family {
    name: "facegen",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = vec![
        entry!(0x0066_0860, morph::differential_apply(Ptr, u32, u32, f32)),
        entry!(0x0066_0a90, morph::statistical_apply(Ptr, u32, u32, f32)),
        entry!(0x0065_3340, morph::copy_base(u32, u32)),
        entry!(0x005d_d4e0, keyframe::quantity(Ptr, u32) -> f32),
        entry!(0x0064_a4d0, keyframe::set_quantity(Ptr, u32, f32) -> bool),
        entry!(0x0044_edb0, keyframe::word_at_10(Ptr) -> u32),
        entry!(0x0064_fb90, keyframe::is_valid_quantity(Ptr, u32) -> bool),
        entry!(0x0064_f5b0, keyframe::copy_from(Ptr, u32)),
        entry!(0x0064_f690, keyframe::compare(Ptr, u32) -> bool),
        entry!(0x0064_f760, keyframe::get_strength(Ptr) -> f64),
        entry!(0x0064_f880, keyframe::is_target_available(Ptr) -> bool),
        entry!(0x0064_f900, keyframe::update_to_target(Ptr, f32, u32) -> bool),
        entry!(0x0064_eea0, keyframe::merge_morph_data_from(Ptr, u32, f32, u8, u8) -> bool),
        entry!(0x0066_3050, apply::morph_pass(Ptr, u8)),
        entry!(0x0066_2bc0, apply::apply_expressions(Ptr, u32)),
        entry!(0x0066_2e90, apply::apply_phonemes(Ptr, u32)),
        entry!(0x0066_2f70, apply::apply_custom(Ptr, u32)),
        entry!(0x0066_2ca0, apply::apply_modifiers(Ptr, u32)),
        entry!(0x0066_2030, apply::apply_one(Ptr, u32, i32, u32, u32, f32)),
        entry!(0x0066_20d0, apply::expression_morph(Ptr, i32) -> u32),
        entry!(0x0066_2110, apply::modifier_morph(Ptr, i32) -> u32),
        entry!(0x0066_2150, apply::phoneme_morph(Ptr, i32) -> u32),
        entry!(0x0066_2190, apply::custom_morph(Ptr, i32) -> u32),
        entry!(0x0064_99e0, apply::expression_value(Ptr, i32) -> f32),
        entry!(0x0064_9aa0, apply::phoneme_value(Ptr, i32) -> f32),
        entry!(0x0064_9b10, apply::custom_value(Ptr, i32) -> f32),
        entry!(0x005d_d4a0, apply::modifier_value(Ptr, i32) -> f32),
        entry!(0x0065_3d70, apply::split_pair(f32, f32, u32, u32)),
        entry!(0x0065_a970, head::apply_coordinates(Ptr, u32, u32, u8) -> bool),
        entry!(0x0065_b410, head::apply_coordinate_texturing(Ptr, u32, u32, u32) -> bool),
        entry!(0x0064_ceb0, head::get_compressed_image(Ptr, f32, f32, f32, u32) -> u32),
        entry!(0x0065_2af0, coords::sum_coordinates(u32, u32, u32, u8, f32)),
        entry!(0x0064_dcf0, colours::assign(Ptr, u32, u32)),
        entry!(0x0064_dc50, colours::erase(Ptr, u32, u32, u32, u32, u32) -> u32),
        entry!(0x0065_8360, matrix::product(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x0065_2230, matrix::shape_statistic(u32, u32, u32, u32) -> f32),
        entry!(0x0044_9610, matrix::matrix_new(u32) -> u32),
        entry!(0x0044_9680, matrix::matrix_drop(u32)),
        entry!(0x0065_f430, vectors::tidy(Ptr)),
        entry!(0x0065_c110, sizes::egm_size(Ptr) -> u32),
        entry!(0x0065_c490, sizes::egt_size(Ptr) -> u32),
    ];
    all.extend(animation::funcs());
    all.extend(colours::funcs());
    all.extend(controls::funcs());
    all.extend(coords::funcs());
    all.extend(image::funcs());
    all.extend(iostream::funcs());
    all.extend(keyframe::funcs());
    all.extend(manager::funcs());
    all.extend(matrix::funcs());
    all.extend(mesh_vectors::funcs());
    all.extend(model::funcs());
    all.extend(model_files::funcs());
    all.extend(morph::funcs());
    all.extend(ninode::funcs());
    all.extend(record_vectors::funcs());
    all.extend(sdk_files::funcs());
    all.extend(streambuf::funcs());
    all.extend(text::funcs());
    all.extend(vectors::funcs());
    all
}
