//! The geometry family (family 23): the code that reads and writes the arrays of `NiGeometryData` (the
//! positions, the normals with the binormals and tangents after them, the colours and the texture
//! coordinates), typed so that a later step (stage 2 of ADR-0014) can keep those arrays outside the
//! game's 32-bit memory: about 23 to 40 MB of the guest heap on the census route, and what mesh mods
//! grow. Stage 2 can only start once every reader and writer of the arrays is typed; this family
//! grows to that, a batch at a time:
//!
//! - [`pack`]: the renderer's packing of a geometry's arrays into its vertex buffer (the hottest reader:
//!   about 52 million reads on the census route): the element pack that picks an array for each entry
//!   of a shader declaration's stream (the draw family's per-stream pack calls it), the converters that
//!   can receive one, the texture set getter, and the fixed-function packer with its strided copy.
//! - [`bound`]: the bound of a run of points, which the setters below compute over the positions;
//! - [`data`]: the geometry data's setters of a set of arrays (`Replace` gives up the old ones: the
//!   renderer's release of the arrays a static mesh does not keep after packing goes through it);
//! - [`morph`]: the geometry morpher, which blends its targets into the position array each update;
//! - [`lifecycle`]: where the arrays begin and end: the load from a stream (and so the deep copies FaceGen
//!   makes its heads with), the save, the destructor body, the normals' own allocation and release;
//! - [`tangent`]: the tangent space a lit geometry gets at load (the binormals and tangents after the
//!   normals, read from the positions, texture coordinates and normals);
//! - [`dismember`]: `BSDismemberSkinInstance`'s members: the partitions a dismembered skin shows,
//!   their load, save, copy, comparison and viewer strings;
//! - [`packed_agd`]: `BSPackedAdditionalGeometryData` and its data blocks' renderer buffers;
//! - [`pick`]: the pick of a geometry's triangles (the ray tests of the crosshair, VATS and decals read the
//!   positions, and for a hit the texture coordinates, normals and colours).
//!
//! Stage 1: the arrays and the objects stay in guest memory where the game made them and are read
//! through their [`layout`]. Each function stays registered at its exe address; a call the exe makes
//! through a function pointer is a `typed_call!` when the pointer holds one of this family's functions
//! (a Rust call while the family is on), the same call by address otherwise.
//!
//! **Threads.** The renderer packs on the thread that draws (the main thread, a render helper with the
//! parallel walk) and when the loaders precache geometry, so the family is [`Threads::Both`]: the colour
//! channels' products are exact in an `f64` under either control word (see `pack`'s channel), and the
//! float to integer stores go through `fistp` and `fistp_chop` or the exe's own `_ftol2`.

use crate::shader::layout::NiTArray;
use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};
use layout::{DismemberSkinInstance, PackedAdditionalGeometryData, PackedDataBlock};

pub mod bound;
pub mod data;
pub mod dismember;
pub mod layout;
pub mod lifecycle;
pub mod morph;
pub mod nimain_objects;
pub mod pack;
pub mod packed_agd;
pub mod pick;
pub mod tangent;
pub mod vectors;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(23);

/// `NV_TYPED=geometry:off` turns it off. On since its gate (2026-11-16: the recorded route, Doc's house and the
/// Goodsprings street, 5,400 frames on Vulkan, byte-identical with the family off).
pub static GEOMETRY: Family = Family {
    name: "geometry",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The low 16 bits of a word (a field the exe reads as a `u16`, a count it stores as one).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn low_half(word: u32) -> u16 {
    word as u16
}

/// A 32-bit integer's bits as a word (a `FISTP` result the code shifts and ors as a word).
#[inline(always)]
pub(crate) fn word_of(value: i32) -> u32 {
    value as u32
}

/// The low byte of a word (a byte the exe stores from a register).
#[allow(clippy::cast_possible_truncation)]
#[inline(always)]
pub(crate) fn low_byte(word: u32) -> u8 {
    word as u8
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // The element pack.
        entry!(0x00e7_a200, pack::pack_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        // The converters that can receive an array.
        entry!(0x00e7_8f80, pack::copy_same(u32) -> u32),
        entry!(0x00e7_8d50, pack::copy_narrower(u32) -> u32),
        entry!(0x00e7_8e30, pack::copy_wider(u32) -> u32),
        entry!(0x00e7_9d00, pack::colour(u32) -> u32),
        entry!(0x00e7_7950, pack::floats_to_bytes(Ptr) -> u32),
        entry!(0x00e7_6c30, pack::floats_to_shorts(Ptr) -> u32),
        // The texture set getter.
        entry!(0x00a6_6960, pack::texture_set(Ptr, u32) -> u32),
        // The fixed-function packer and its strided copy.
        entry!(0x00e8_c1e0, pack::pack_untransformed(Ptr, Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00e8_c090, pack::copy_strided(Ptr, u32, u32, u32, u32, u32)),
        // The bound of a run of points.
        entry!(0x00a7_ee30, bound::compute_from_data(Ptr, i32, Ptr)),
        // The geometry data's setters of a set of arrays.
        entry!(0x00a6_70c0, data::replace(Ptr, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00a6_6b30, data::set_data(Ptr, u32, Ptr, Ptr, Ptr, Ptr, u32, u32)),
        entry!(0x00a6_6bb0, data::replace_data(Ptr, u32, u32, u32, u32, u32, u32, u32)),
        // The geometry morpher.
        entry!(0x00a7_ec90, morph::add_scaled_points(Ptr, f32, Ptr, u32)),
        entry!(0x00a3_aa10, morph::gen_morph_interp(Ptr, u32)),
        entry!(0x00a3_a8a0, morph::get_interpolator(Ptr, u32) -> u32),
        entry!(0x00a3_b010, morph::vertex_data(Ptr) -> u32),
        entry!(0x00a3_b080, morph::update(Ptr, Ptr)),
        // Where the arrays begin and end: the load and save, the destructor body, the normals' own.
        entry!(0x00a6_7ea0, lifecycle::load_binary(Ptr, Ptr)),
        entry!(0x00a6_8520, lifecycle::save_binary(Ptr, Ptr)),
        entry!(0x00a6_7ae0, lifecycle::write_texture_coordinates(Ptr, u32, u32) -> u32),
        entry!(0x00a6_7c70, lifecycle::destruct(Ptr)),
        entry!(0x00a6_69f0, lifecycle::create_normals(Ptr, u32)),
        entry!(0x00a6_6a60, lifecycle::set_normal_method(Ptr, u32)),
        entry!(0x00a6_7000, lifecycle::release_normals(Ptr)),
        // The tangent space.
        entry!(0x00b5_4b60, tangent::create_tangent_space(u32) -> u32),
        // The pick of a geometry's triangles: the general one and the two it hands strips and shapes.
        entry!(0x00e9_b4f0, pick::pick_geometry(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_93d0, pick::pick_strips(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_a280, pick::pick_shape(Ptr, Ptr, Ptr, Ptr) -> bool),
        // BSDismemberSkinInstance.
        entry!(0x00a6_c670, dismember::link_object(Ptr, Ptr)),
        entry!(0x00a6_c680, dismember::register_streamables(Ptr<DismemberSkinInstance>, Ptr) -> bool),
        entry!(0x00a6_c6a0, dismember::is_equal(Ptr<DismemberSkinInstance>, Ptr<DismemberSkinInstance>) -> bool),
        entry!(0x00a6_c720, dismember::copy_members(Ptr<DismemberSkinInstance>, Ptr<DismemberSkinInstance>, Ptr)),
        entry!(0x00a6_c7c0, dismember::create_clone(Ptr<DismemberSkinInstance>, Ptr) -> Ptr<DismemberSkinInstance>),
        entry!(0x00a6_c8a0, dismember::create_object() -> Ptr<DismemberSkinInstance>),
        entry!(0x00a6_c900, dismember::load_binary(Ptr<DismemberSkinInstance>, Ptr)),
        entry!(0x00a6_c9c0, dismember::save_binary(Ptr<DismemberSkinInstance>, Ptr)),
        entry!(0x00a6_cac0, dismember::get_viewer_strings(Ptr<DismemberSkinInstance>, Ptr<NiTArray>)),
        // BSPackedAdditionalGeometryData and its data blocks.
        entry!(0x00a7_f560, packed_agd::allocate_buffer(Ptr<PackedDataBlock>, u32) -> u32),
        entry!(0x00a7_f570, packed_agd::protect_buffer(Ptr<PackedDataBlock>, u32, u32)),
        entry!(0x00a7_f5b0, packed_agd::unprotect_buffer(Ptr<PackedDataBlock>, u32, u32)),
        entry!(0x00a7_f5f0, packed_agd::free_buffer(Ptr<PackedDataBlock>, u32)),
        entry!(0x00a7_f620, packed_agd::is_equal(Ptr<PackedAdditionalGeometryData>, Ptr<PackedAdditionalGeometryData>) -> bool),
        entry!(0x00a7_f650, packed_agd::create_agd_data_block() -> Ptr<PackedDataBlock>),
        entry!(0x00a7_f680, packed_agd::save_binary(Ptr<PackedAdditionalGeometryData>, Ptr)),
        entry!(0x00a7_f6e0, packed_agd::load_binary(Ptr<PackedAdditionalGeometryData>, Ptr)),
        entry!(0x00a7_f740, packed_agd::create_object() -> Ptr<PackedAdditionalGeometryData>),
        entry!(0x00a7_f780, packed_agd::get_viewer_strings(Ptr<PackedAdditionalGeometryData>, Ptr<NiTArray>)),
        // The four-float value's arithmetic and comparisons.
        entry!(0x00a6_db70, vectors::add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a6_dba0, vectors::subtract(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a9_2660, vectors::equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_26b0, vectors::unequal(Ptr, Ptr) -> u32),
        // The objects that are only a constructor, a destructor or a factory.
        entry!(0x00a6_f000, nimain_objects::palette_create() -> u32),
        entry!(0x00a6_fae0, nimain_objects::av_object_construct(Ptr) -> u32),
        entry!(0x00a7_1ce0, nimain_objects::tri_strips_create() -> u32),
        entry!(0x00a7_44a0, nimain_objects::tri_shape_construct(Ptr) -> Ptr),
        entry!(0x00a7_44c0, nimain_objects::tri_shape_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a7_44d0, nimain_objects::tri_shape_create_object() -> Ptr),
        entry!(0x00a7_5dc0, nimain_objects::tri_strips_data_construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00a7_5e20, nimain_objects::tri_strips_data_default(Ptr) -> Ptr),
        entry!(0x00a8_0fa0, nimain_objects::collision_object_construct(Ptr) -> Ptr),
        entry!(0x00a8_0fc0, nimain_objects::collision_object_destruct(Ptr)),
        entry!(0x00a8_77a0, nimain_objects::screen_elements_create() -> Ptr),
        entry!(0x00a8_9740, nimain_objects::tri_based_geom_construct(Ptr) -> Ptr),
        entry!(0x00a8_9760, nimain_objects::tri_based_geom_destruct(Ptr)),
        entry!(0x00a8_a920, nimain_objects::tri_based_geom_data_construct(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00a8_a990, nimain_objects::tri_based_geom_data_destruct(Ptr)),
        entry!(0x00a8_ff50, nimain_objects::screen_element_construct(Ptr) -> Ptr),
        entry!(0x00a9_1fe0, nimain_objects::vector_extra_data_create() -> Ptr),
    ]
}
