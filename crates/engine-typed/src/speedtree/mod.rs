//! The SpeedTree family: SpeedTreeRT, the tree library the game builds its trees' geometry with
//! (`crates/engine-speedtree`), native.
//!
//! **Threads.** A tree's geometry is computed when its model is made (`CSpeedTreeRT::Compute`,
//! `00b044a0`, from `BSTreeModel::InitFromBase`, `0066ac40`), and that runs from the loaders'
//! queued tree model (`QueuedTreeModel::Run`, `0043da00`, on the task threads) and from the tree
//! form's own load (`0050f810`, on main): [`Threads::Both`]. **Floats.** Each x87 step is computed
//! at the running thread's precision, 24 bits on main and 53 bits on the others, and stored as a
//! float where the exe stores one: through engine-core's x87 helpers (`x87_add`, `x87_mul`, ...,
//! which also keep the x87's choice of NaN and its double operands exact) or
//! `crate::native::Real`. A float the exe copies through the x87 (`FLD`, `FSTP`) is quieted as the
//! x87 quiets it.
//!
//! - [`branch`]: the Xbox PDB unit `SpeedTree/branch`, the branch builder (`CIdvBranch::Compute` and what it
//!   calls: the vertices, rings, normals, flares, buds and leaves), the `CVec3` and `CRotTransform`
//!   maths and the unit's `std::vector` code.
//! - [`indexedgeometry`]: the Xbox PDB unit `SpeedTree/indexedgeometry`, the geometry the branches fill: its
//!   detail levels and strips, the per-vertex arrays and the wind effect.
//! - [`spline`]: the Xbox PDB unit `SpeedTree/idvspline` (`idvspline.rs`), the Bézier curves,
//!   their control vectors, sampled points and parsed-spline cache.
//! - [`idv_random`]: the Xbox PDB unit `SpeedTree/idvrandom` (`idvrandom.rs`), the shared
//!   SpeedTree generator and the `Random` and `Uniform` virtual functions split into this unit.
//! - [`random`]: the Xbox PDB unit `SpeedTree/robertdavies_random` (`robertdavies_random.rs`),
//!   the shuffled Park–Miller generator and the positive, symmetric and normal samplers.
//! - [`run_00b0eca0`]: the translation file `run_00b0eca0.rs`, the checked iterators and the
//!   `std::vector` code for byte, 32-bit and 0x1C-byte elements.
//! - [`run_00b32410`]: the translation file `run_00b32410.rs`, the `std::vector` code for 16-bit
//!   and 32-bit elements and nested vectors of both, and `CWindEngine`'s constructor and its
//!   wind-strength and wind-info setters.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};
use run_00b0eca0::{CheckedIterator, StlVector};
use run_00b32410::{WindEngine, WindInfo};

pub mod branch;
pub mod idv_random;
pub mod indexedgeometry;
pub mod random;
pub mod run_00b0eca0;
pub mod run_00b32410;
pub mod spline;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(50);

/// `NV_TYPED=speedtree:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static SPEEDTREE: Family = Family {
    name: "speedtree",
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
        // the Xbox PDB unit `SpeedTree/branch`: CVec3 and CRotTransform maths.
        entry!(0x00b1_2720, branch::angle_between(Ptr, Ptr) -> f32),
        entry!(0x00b1_2790, branch::normalize(Ptr)),
        entry!(0x00b1_2810, branch::cross(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2890, branch::vector_times_matrix(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2940, branch::matrix_product(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2af0, branch::identity(Ptr) -> Ptr),
        entry!(0x00b1_2b50, branch::matrix_times_vector(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_2c00, branch::rotate_yz(Ptr, f32, f32)),
        entry!(0x00b1_2d50, branch::rotate_axis(Ptr, f32, f32, f32, f32)),
        entry!(0x00b1_2ec0, branch::rotate_axis_from_identity(Ptr, f32, f32, f32, f32)),
        entry!(0x00b1_3000, branch::interpolate(Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00b1_3040, branch::difference_of(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b1_34d0, branch::rotate_y(Ptr, f32)),
        entry!(0x00b1_4230, branch::fast_length(Ptr) -> f32),
        // CIdvBranch.
        entry!(0x00b1_0dc0, branch::construct(Ptr, Ptr) -> Ptr),
        entry!(0x00b1_0e90, branch::destruct(Ptr)),
        entry!(0x00b1_1050, branch::compute(Ptr, i32, f32, i32, Ptr, f32, f32, Ptr, Ptr, Ptr, Ptr, f32, i32, f32)),
        entry!(0x00b1_30a0, branch::vertex_construct(Ptr) -> Ptr),
        entry!(0x00b1_3100, branch::compute_bud(Ptr, Ptr, f32, u32, Ptr, f32, Ptr, Ptr, Ptr, f32, i32)),
        entry!(0x00b1_35a0, branch::build_strips(Ptr, u16, Ptr)),
        entry!(0x00b1_3820, branch::collect_branches(Ptr, Ptr)),
        entry!(0x00b1_3970, branch::parse_branch_parameter(Ptr) -> Ptr),
        entry!(0x00b1_3a40, branch::build_blossom_vectors(Ptr)),
        entry!(0x00b1_3b50, branch::is_blossom(Ptr, Ptr, f32) -> bool),
        entry!(0x00b1_3c10, branch::make_leaf(Ptr, Ptr, f32, Ptr, Ptr, Ptr, f32, i32, Ptr)),
        entry!(0x00b1_4280, branch::leaf_is_clear(Ptr, Ptr, u32, Ptr) -> bool),
        entry!(0x00b1_4450, branch::emit_ring(Ptr, Ptr, f32, f32, i32, Ptr, Ptr, f32, u32, f32, i32)),
        entry!(0x00b1_4980, branch::flare_influence(Ptr, f32, f32) -> f32),
        entry!(0x00b1_4ae0, branch::wind_at_marker(Ptr, i32, f32, f32) -> f32),
        entry!(0x00b1_4b10, branch::wind_blend(Ptr, f32, f32) -> f32),
        entry!(0x00b1_4b40, branch::compute_volume(Ptr)),
        entry!(0x00b1_4be0, branch::fill_branch(Ptr, Ptr, f32)),
        entry!(0x00b1_4ca0, branch::build_flares(Ptr, Ptr)),
        entry!(0x00b1_4e90, branch::random_between(f32, f32) -> f32),
        entry!(0x00b1_4ed0, branch::emit_normals(Ptr, Ptr, u16)),
        entry!(0x00b1_5110, branch::blended_percent(Ptr) -> f32),
        // The std::vector code of the branch unit.
        entry!(0x00b1_38c0, branch::whole_int_range(Ptr) -> u32),
        entry!(0x00b1_5170, branch::byte_vector_at(Ptr, u32) -> u32),
        entry!(0x00b1_51a0, branch::destroy_vector(Ptr)),
        entry!(0x00b1_5210, branch::destroy_flare_vector(Ptr)),
        entry!(0x00b1_5280, branch::push_flare(Ptr, Ptr)),
        entry!(0x00b1_5390, branch::push_int(Ptr, Ptr)),
        entry!(0x00b1_54d0, branch::insert_flare(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00b1_5600, branch::clear_flares(Ptr)),
        entry!(0x00b1_6950, branch::int_range(u32, u32, u32, u32, u8) -> u32),
        entry!(0x00b3_2350, branch::clear_ints(Ptr)),
        // the Xbox PDB unit `SpeedTree/indexedgeometry`.
        entry!(0x00b2_fb30, indexedgeometry::set_num_lod_levels(Ptr, u16)),
        entry!(0x00b2_fc50, indexedgeometry::transform_coords(Ptr, Ptr)),
        entry!(0x00b2_fdc0, indexedgeometry::add_strip(Ptr, u16, u32, u16)),
        entry!(0x00b3_0020, indexedgeometry::add_color(Ptr, Ptr)),
        entry!(0x00b3_0060, indexedgeometry::pack_color(Ptr, Ptr) -> u32),
        entry!(0x00b3_00c0, indexedgeometry::add_position(Ptr, Ptr)),
        entry!(0x00b3_0190, indexedgeometry::add_normal(Ptr, Ptr)),
        entry!(0x00b3_01f0, indexedgeometry::add_tex_coords(Ptr, Ptr, i16)),
        entry!(0x00b3_04f0, indexedgeometry::add_tex_coord1(Ptr, Ptr)),
        entry!(0x00b3_0560, indexedgeometry::add_wind(Ptr, f32, u8)),
        entry!(0x00b3_05f0, indexedgeometry::add_tangent(Ptr, Ptr)),
        entry!(0x00b3_0660, indexedgeometry::add_binormal(Ptr, Ptr)),
        entry!(0x00b3_06d0, indexedgeometry::reset_strip_counter(Ptr, u16)),
        entry!(0x00b3_0730, indexedgeometry::first_strip(Ptr, u16) -> Ptr),
        entry!(0x00b3_0800, indexedgeometry::compute_wind_effect(Ptr, u16) -> bool),
        entry!(0x00b3_1020, indexedgeometry::original_coords(Ptr, u32) -> Ptr),
        entry!(0x00b3_2210, indexedgeometry::push_color(Ptr, Ptr)),
        // The Xbox PDB unit `SpeedTree/idvspline`.
        entry!(0x00b37660, spline::cidv_bezier_spline_constructor(Ptr<spline::CIdvBezierSpline>, Ptr) -> Ptr<spline::CIdvBezierSpline>),
        entry!(0x00b377c0, spline::fn_00b377c0(Ptr<spline::CIdvBezierSpline>, Ptr<spline::CIdvBezierSpline>) -> Ptr<spline::CIdvBezierSpline>),
        entry!(0x00b37880, spline::cidv_bezier_spline_destructor(Ptr<spline::CIdvBezierSpline>)),
        entry!(0x00b37a00, spline::fn_00b37a00()),
        entry!(0x00b37ad0, spline::cidv_bezier_spline_evaluate(Ptr<spline::CIdvBezierSpline>, f32) -> f32),
        entry!(0x00b37cc0, spline::cidv_bezier_spline_parse(Ptr<spline::CIdvBezierSpline>, Ptr)),
        entry!(0x00b37f50, spline::next_token(u32, u32) -> u32),
        entry!(0x00b37fa0, spline::cidv_bezier_spline_scaled_variance(Ptr<spline::CIdvBezierSpline>, f32) -> f32),
        entry!(0x00b380e0, spline::fn_00b380e0(Ptr<spline::CIdvBezierSpline>, Ptr, Ptr, f32)),
        entry!(0x00b38430, spline::fn_00b38430(Ptr<spline::CIdvBezierSpline>, u32)),
        entry!(0x00b38b50, spline::fn_00b38b50(Ptr<spline::CIdvBezierSpline>, Ptr, f32) -> Ptr),
        entry!(0x00b38f40, spline::fn_00b38f40(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, f32) -> Ptr),
        entry!(0x00b39090, spline::cvec_vector_destructor(Ptr<spline::StdVector>)),
        entry!(0x00b39100, spline::cvec_vector_push_back(Ptr<spline::StdVector>, Ptr)),
        entry!(0x00b39210, spline::fn_00b39210(Ptr, Ptr) -> u32),
        entry!(0x00b393b0, spline::fn_00b393b0(Ptr, Ptr) -> Ptr),
        entry!(0x00b39400, spline::fn_00b39400(Ptr)),
        entry!(0x00b39460, spline::fn_00b39460(Ptr)),
        entry!(0x00b39490, spline::cvec_vector_resize(Ptr<spline::StdVector>, u32, spline::CVecArg)),
        entry!(0x00b396c0, spline::cvec_vector_insert_one(Ptr<spline::StdVector>, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00b397f0, spline::cvec_vector_tidy(Ptr<spline::StdVector>)),
        entry!(0x00b398c0, spline::fn_00b398c0(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00b3a050, spline::fn_00b3a050(Ptr, u32)),
        entry!(0x00b3a0d0, spline::cvec_vector_insert_n(Ptr<spline::StdVector>, u32, u32, u32, Ptr)),
        entry!(0x00b3a9b0, spline::fn_00b3a9b0(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00b3ac00, spline::fn_00b3ac00(Ptr, Ptr, u32, u32, Ptr) -> Ptr),
        entry!(0x00b3afe0, spline::fn_00b3afe0(Ptr, Ptr) -> u32),
        entry!(0x00b3b050, spline::fn_00b3b050(Ptr, u32, u32) -> Ptr),
        entry!(0x00b3b090, spline::fn_00b3b090(Ptr) -> u32),
        entry!(0x00b3b100, spline::fn_00b3b100(Ptr)),
        entry!(0x00b3b1d0, spline::fn_00b3b1d0(Ptr, u32)),
        entry!(0x00b3b280, spline::fn_00b3b280(Ptr, u32)),
        entry!(0x00b3b330, spline::fn_00b3b330(Ptr, u32, u32, u32, Ptr, u32) -> u32),
        entry!(0x00b3b440, spline::fn_00b3b440(Ptr)),
        entry!(0x00b3b540, spline::fn_00b3b540(u32, u32) -> u32),
        entry!(0x00b3b5a0, spline::fn_00b3b5a0(u32, u32, u32, u32) -> u32),
        entry!(0x00b3b5f0, spline::cvec_uninit_fill_n(u32, u32, Ptr, u32, u32, u32)),
        entry!(0x00b3b6f0, spline::fn_00b3b6f0(u32, u32, u32, u32) -> u32),
        entry!(0x00b3b770, spline::fn_00b3b770(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00b3b810, spline::fn_00b3b810(Ptr)),
        entry!(0x00b3b880, spline::fn_00b3b880(Ptr) -> u32),
        entry!(0x00b3b9d0, spline::fn_00b3b9d0(Ptr, u32) -> u32),
        entry!(0x00b3b9f0, spline::fn_00b3b9f0(Ptr, u32, u32) -> Ptr),
        entry!(0x00b3ba90, spline::fn_00b3ba90(Ptr)),
        entry!(0x00b3bb90, spline::fn_00b3bb90(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00b3bd80, spline::fn_00b3bd80(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00b3c500, spline::cvec_from_two(Ptr<spline::CVec>, f32, f32) -> Ptr<spline::CVec>),
        entry!(0x00b3c550, spline::cvec_from_five(Ptr<spline::CVec>, f32, f32, f32, f32, f32) -> Ptr<spline::CVec>),
        entry!(0x00b3c600, spline::cvec_normalize(Ptr<spline::CVec>)),
        entry!(0x00b3c660, spline::cvec_add(Ptr<spline::CVec>, Ptr<spline::CVec>, Ptr<spline::CVec>) -> Ptr<spline::CVec>),
        entry!(0x00b3c750, spline::cvec_subtract(Ptr<spline::CVec>, Ptr<spline::CVec>, Ptr<spline::CVec>) -> Ptr<spline::CVec>),
        entry!(0x00b3c840, spline::cvec_scale(Ptr<spline::CVec>, Ptr<spline::CVec>, f32) -> Ptr<spline::CVec>),
        // The Xbox PDB unit `SpeedTree/idvrandom`.
        entry!(0x00b3f100, idv_random::cidv_random_constructor(Ptr) -> Ptr),
        entry!(0x00b3f130, idv_random::cidv_random_get_uniform(Ptr, f32, f32) -> f32),
        entry!(0x00b3f160, idv_random::cidv_random_reseed(Ptr, i32)),
        entry!(0x00b3f210, idv_random::random_mean(Ptr, Ptr) -> Ptr),
        entry!(0x00b3f240, idv_random::random_variance(Ptr, Ptr) -> Ptr),
        entry!(0x00b3f270, idv_random::fn_00b3f270(Ptr) -> u32),
        entry!(0x00b3f280, idv_random::uniform_next(Ptr) -> f64),
        entry!(0x00b3f2a0, idv_random::uniform_density(Ptr, f32) -> f32),
        entry!(0x00b3f2e0, idv_random::random_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        // The Xbox PDB unit `SpeedTree/robertdavies_random`.
        entry!(0x00b43310, random::random_raw() -> f32),
        entry!(0x00b43390, random::random_density(Ptr, u32) -> f32),
        entry!(0x00b433a0, random::random_next(Ptr) -> f32),
        entry!(0x00b43480, random::fn_00b43480(u32)),
        entry!(0x00b43490, random::random_load(Ptr, u32, u32, u32)),
        entry!(0x00b43510, random::random_set(f64)),
        entry!(0x00b435f0, random::random_set_long(i32)),
        entry!(0x00b43630, random::fn_00b43630(Ptr<random::PosGen>) -> Ptr<random::PosGen>),
        entry!(0x00b43680, random::pos_gen_mean(Ptr<random::PosGen>, Ptr) -> Ptr),
        entry!(0x00b436b0, random::fn_00b436b0(Ptr<random::PosGen>)),
        entry!(0x00b43710, random::pos_gen_build(Ptr<random::PosGen>, u8)),
        entry!(0x00b43910, random::pos_gen_next(Ptr<random::PosGen>) -> f32),
        entry!(0x00b439e0, random::sym_gen_next(Ptr<random::PosGen>) -> f32),
        entry!(0x00b43ae0, random::fn_00b43ae0(Ptr<random::PosGen>) -> Ptr<random::PosGen>),
        entry!(0x00b43bc0, random::normal_mean(Ptr<random::PosGen>, Ptr) -> Ptr),
        entry!(0x00b43bf0, random::normal_variance(Ptr<random::PosGen>, Ptr) -> Ptr),
        entry!(0x00b43c20, random::normal_scalar_deleting_destructor(Ptr<random::PosGen>, u32) -> Ptr<random::PosGen>),
        entry!(0x00b43c50, random::fn_00b43c50(Ptr<random::PosGen>)),
        entry!(0x00b43c70, random::pos_gen_scalar_deleting_destructor(Ptr<random::PosGen>, u32) -> Ptr<random::PosGen>),
        entry!(0x00b43ca0, random::fn_00b43ca0(Ptr<random::PosGen>)),
        entry!(0x00b43ce0, random::normal_density(Ptr<random::PosGen>, f32) -> f32),
        entry!(0x00b43d60, random::random_name(Ptr) -> u32),
        entry!(0x00b43d70, random::uniform_name(Ptr) -> u32),
        entry!(0x00b43d80, random::normal_name(Ptr) -> u32),
        entry!(0x00b43d90, random::pos_gen_name(Ptr) -> u32),
        entry!(0x00b43da0, random::sym_gen_name(Ptr) -> u32),
        // run_00b0eca0 (24)
        entry!(0x00b0_eca0, run_00b0eca0::checked_iterator_eq(Ptr<CheckedIterator>, Ptr<CheckedIterator>) -> bool),
        entry!(0x00b0_ecf0, run_00b0eca0::byte_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)),
        entry!(0x00b0_f3c0, run_00b0eca0::byte_uninit_fill_n(Ptr, u32, u32, Ptr) -> u32),
        entry!(0x00b0_f410, run_00b0eca0::int_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)),
        entry!(0x00b0_fb80, run_00b0eca0::throw_vector_too_long()),
        entry!(0x00b0_fc00, run_00b0eca0::struct_vector_insert_n(Ptr<StlVector>, u32, u32, u32, Ptr)),
        entry!(0x00b1_0430, run_00b0eca0::checked_iterator_construct(Ptr<CheckedIterator>, u32, Ptr<StlVector>) -> Ptr<CheckedIterator>),
        entry!(0x00b1_0490, run_00b0eca0::checked_iterator_ne(Ptr<CheckedIterator>, Ptr<CheckedIterator>) -> bool),
        entry!(0x00b1_04f0, run_00b0eca0::checked_iterator_advance_struct(Ptr<CheckedIterator>, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b1_05b0, run_00b0eca0::checked_iterator_advance_int(Ptr<CheckedIterator>, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b1_0670, run_00b0eca0::checked_iterator_advance_byte(Ptr<CheckedIterator>, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b1_0730, run_00b0eca0::byte_copy(u32, u32, u32) -> u32),
        entry!(0x00b1_07a0, run_00b0eca0::byte_copy_backward(u32, u32, u32) -> u32),
        entry!(0x00b1_0830, run_00b0eca0::int_allocate(u32, u32) -> u32),
        entry!(0x00b1_0890, run_00b0eca0::struct_copy_backward_forwarder(u32, u32, u32) -> u32),
        entry!(0x00b1_08e0, run_00b0eca0::struct_allocate(u32, u32) -> u32),
        entry!(0x00b1_0940, run_00b0eca0::struct_uninit_copy_forwarder(u32, u32, u32, u32) -> u32),
        entry!(0x00b1_0990, run_00b0eca0::struct_uninit_fill_n(u32, u32, Ptr, u32, u32, u32)),
        entry!(0x00b1_0a60, run_00b0eca0::byte_uninit_copy_alt(u32, u32, u32, u32) -> u32),
        entry!(0x00b1_0b00, run_00b0eca0::struct_uninit_copy_tail_forwarder(u32, u32, u32, u32) -> u32),
        entry!(0x00b1_0b80, run_00b0eca0::struct_copy_backward(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b1_0c20, run_00b0eca0::struct_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b1_0cf0, run_00b0eca0::byte_fill_n(u32, u32, Ptr)),
        entry!(0x00b1_0d60, run_00b0eca0::byte_uninit_copy(u32, u32, u32, u32) -> u32),
        // run_00b32410 (59)
        entry!(0x00b3_2410, run_00b32410::short_vector_push_back(Ptr<StlVector>, u32)),
        entry!(0x00b3_2540, run_00b32410::short_vector_clear(Ptr<StlVector>)),
        entry!(0x00b3_2600, run_00b32410::word_vector_construct_fill(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_26e0, run_00b32410::vector_construct_proxy(Ptr<StlVector>, u32) -> Ptr<StlVector>),
        entry!(0x00b3_2780, run_00b32410::short_vectors_construct_fill(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_2880, run_00b32410::short_vectors_resize(Ptr<StlVector>, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00b3_2ad0, run_00b32410::short_vectors_erase(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_2bb0, run_00b32410::short_vectors_destroy_range(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_2c60, run_00b32410::short_vectors_tidy(Ptr<StlVector>)),
        entry!(0x00b3_2ce0, run_00b32410::word_vectors_construct_fill(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_2de0, run_00b32410::word_vectors_resize(Ptr<StlVector>, u32, u32, u32, u32, u32, u32, u32)),
        entry!(0x00b3_3030, run_00b32410::word_vectors_erase(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_3110, run_00b32410::word_vectors_destroy_range(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_31c0, run_00b32410::word_vectors_tidy(Ptr<StlVector>)),
        entry!(0x00b3_3240, run_00b32410::word_vector_insert_one(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_3370, run_00b32410::word_vector_destroy(Ptr<StlVector>)),
        entry!(0x00b3_33e0, run_00b32410::word_vector_resize(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_35c0, run_00b32410::word_vector_erase(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_36a0, run_00b32410::short_vector_default_construct(Ptr<StlVector>) -> Ptr<StlVector>),
        entry!(0x00b3_3780, run_00b32410::short_vector_destroy(Ptr<StlVector>)),
        entry!(0x00b3_37f0, run_00b32410::short_vector_resize(Ptr<StlVector>, u32, u32)),
        entry!(0x00b3_39d0, run_00b32410::short_vector_insert_one(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_3af0, run_00b32410::short_vector_erase(Ptr<StlVector>, Ptr<CheckedIterator>, u32, u32, u32, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_3bd0, run_00b32410::short_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)),
        entry!(0x00b3_4450, run_00b32410::word_vectors_insert_n(Ptr<StlVector>, u32, u32, u32, u32)),
        entry!(0x00b3_4cd0, run_00b32410::short_vector_buy(Ptr<StlVector>, u32) -> bool),
        entry!(0x00b3_4d90, run_00b32410::short_vector_tidy(Ptr<StlVector>)),
        entry!(0x00b3_4e10, run_00b32410::short_vector_insert_n(Ptr<StlVector>, u32, u32, u32, u32)),
        entry!(0x00b3_5580, run_00b32410::short_uninit_fill_n(Ptr<StlVector>, u32, u32, u32) -> u32),
        entry!(0x00b3_55d0, run_00b32410::word_vector_copy_construct(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>),
        entry!(0x00b3_57d0, run_00b32410::short_vector_copy_construct(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>),
        entry!(0x00b3_59d0, run_00b32410::checked_iterator_advance_short(Ptr<CheckedIterator>, u32) -> Ptr<CheckedIterator>),
        entry!(0x00b3_5a90, run_00b32410::short_vectors_assign_range(u32, u32, u32) -> u32),
        entry!(0x00b3_5b60, run_00b32410::word_vectors_assign_range(u32, u32, u32) -> u32),
        entry!(0x00b3_5c30, run_00b32410::short_copy(u32, u32, u32) -> u32),
        entry!(0x00b3_5ca0, run_00b32410::word_uninit_fill_n_alloc(u32, u32, u32, u32)),
        entry!(0x00b3_5ce0, run_00b32410::short_vectors_move_backward(u32, u32, u32) -> u32),
        entry!(0x00b3_5da0, run_00b32410::word_vectors_move_backward(u32, u32, u32) -> u32),
        entry!(0x00b3_5e60, run_00b32410::short_copy_backward(u32, u32, u32) -> u32),
        entry!(0x00b3_5f00, run_00b32410::short_allocate(u32, u32) -> u32),
        entry!(0x00b3_5f60, run_00b32410::short_vectors_assign_range_tagged(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6000, run_00b32410::word_vectors_assign_range_tagged(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_60a0, run_00b32410::short_vectors_uninit_fill_n(u32, u32, u32, u32, u32, u32)),
        entry!(0x00b3_61b0, run_00b32410::word_vectors_uninit_fill_n(u32, u32, u32, u32, u32, u32)),
        entry!(0x00b3_62c0, run_00b32410::short_uninit_copy_checked(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6330, run_00b32410::word_vector_assign(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>),
        entry!(0x00b3_6600, run_00b32410::short_vector_assign(Ptr<StlVector>, Ptr<StlVector>) -> Ptr<StlVector>),
        entry!(0x00b3_68d0, run_00b32410::short_vectors_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_69f0, run_00b32410::word_vectors_uninit_copy(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6b10, run_00b32410::word_fill_n(u32, u32, u32)),
        entry!(0x00b3_6b80, run_00b32410::short_fill_n(u32, u32, u32)),
        entry!(0x00b3_6bf0, run_00b32410::short_vectors_uninit_move(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6d70, run_00b32410::word_vectors_uninit_move(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6ef0, run_00b32410::short_uninit_copy(u32, u32, u32, u32) -> u32),
        entry!(0x00b3_6f60, run_00b32410::word_vector_swap(Ptr<StlVector>, Ptr<StlVector>)),
        entry!(0x00b3_7190, run_00b32410::short_vector_swap(Ptr<StlVector>, Ptr<StlVector>)),
        entry!(0x00b3_73c0, run_00b32410::wind_engine_construct(Ptr<WindEngine>) -> Ptr<WindEngine>),
        entry!(0x00b3_7470, run_00b32410::wind_engine_set_strength(Ptr<WindEngine>, f32, f32, f32) -> f32),
        entry!(0x00b3_7510, run_00b32410::wind_engine_set_info(Ptr<WindEngine>, Ptr<WindInfo>)),
    ]
}
