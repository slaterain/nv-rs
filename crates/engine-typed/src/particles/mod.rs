//! The particles family (the update half's second group, stage 1): a particle system's update, from
//! its update controller down to the modifiers that move, age, turn, size, colour and bound the
//! particles. The systems sit in the actors' and the world's scene graphs: their controllers run in
//! the downward update pass (the typed controller walk calls the update controller directly), most of
//! them from the queued node updates main runs after the frame is shown. About 20 systems a frame in
//! the crowded Goodsprings street, a few hundred particles each (the profile of 2026-11-10).
//!
//! - [`system`]: `NiPSysUpdateCtlr::Update`, `NiParticleSystem::UpdateSystem` and `Do_UpdateSystem`,
//!   which runs each active modifier's `Update` (vtable +0x8c) with the time and the particle data;
//! - [`modifiers`]: the modifiers' `Update`s typed here (bomb, position, age and death with the data's
//!   particle removal, rotation, grow and fade, bound update, Bethesda's simple colour). Another
//!   modifier (gravity, a mesh or strip one, a mod's) goes through its vtable as before.
//! - [`emitter_ctlr`]: the emission's controllers: `NiPSysEmitterCtlr::Update` (how many particles were
//!   born since the last update, from the birth-rate and emitter-active interpolators) and
//!   `EmitParticles` with its interpolator getters, and the modifier on/off controller;
//! - [`emitters`]: `NiPSysEmitter::EmitParticles` (each new particle set up), the volume emitters' box,
//!   sphere and cylinder placement, `InitializeNewParticle` and the rotation modifier's `Initialize`;
//! - [`mesh_emitter`]: the mesh emitter's placement on a random face, edge or vertex of its geometries
//!   and the step into the system's space (the skinned emissions stay translated);
//! - [`data`]: the particle data's slots (`AddParticle`, `ResolveAddedParticles`, the particle removal,
//!   the change mark, a strip triangle's corners) and the getters the walks answer directly.
//!
//! The controller walks of the scene family's passes call this family's controllers directly
//! (`emitter_ctlr::update_known`).
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays registered
//! at its exe address; a call the exe makes through a vtable slot is a `typed_call!` when the slot holds
//! the typed function ([`crate::slot_target`]), and goes through the vtable otherwise.
//!
//! **Floats.** The systems update inside the scene graph's downward pass, so they run wherever the
//! scene family's pass runs (the main thread, and the AI threads for the actors' animated scenes): the
//! row is [`Threads::Both`]. The family's float maths is native (ADR-0014; [`crate::native::Real`]): each
//! function is written once and chosen once per call from the thread's control word: on the AI threads as
//! `f64` locals rounded at each float store (53 bits: the exe's own arithmetic, bit for bit); on main the
//! modifiers as plain `f32` (the exe's 24-bit precision there rounds every operation to a float) and the
//! emission ([`emitter_ctlr`], [`emitters`], [`mesh_emitter`]) through `main24::Main24`, engine-core's
//! x87 steps (each rounded at the control word's precision with the x87's wide exponent kept, so a step
//! that leaves the float's range gives the exe's value too). The position
//! modifier, every step of which is one operation on two floats stored as a float, is plain `f32` on every
//! thread: one operation rounds to the same float at either precision. Operations stay
//! in the exe's order; the square roots are `FSQRT`'s, not the CRT's; comparisons are NaN-aware as the
//! exe's flag tests; floats the exe only moves through the x87 are copied plain in the modifiers (only a
//! signalling NaN's payload could show the difference) and quiet in the emission. Float fields are declared as
//! their bits, as the code moves them.

use crate::culling::layout::{
    NiBound, NiBoundImage, NiGeometry, NiGeometryImage, NiPoint3, NiPoint3Image,
};
use crate::image;
use engine_core::ptr::{Inline, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod array_emitter;
pub mod bsmasterparticlesystem;
pub mod bspsysmultitargetemitterctlr;
pub mod bspsyssimplecolormodifier;
pub mod bspsysstripupdatemodifier;
pub mod collider;
pub mod data;
pub mod emitter_ctlr;
pub mod emitters;
mod main24;
pub mod mesh_emitter;
pub mod modifiers;
pub mod objects;
pub mod reset_on_loop;
pub mod rotation;
mod shared;
pub mod spawn;
pub mod sphere_emitter;
pub mod system;
pub mod turbulence;
pub mod update_ctlr;
pub mod update_task;
pub mod volume_emitter;
pub mod vortex;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(20);

/// `NV_TYPED=particles`. Proved by its differential tests (each planted mutant caught) and the
/// byte-identical recorded street run in both presets (on against `NV_TYPED=particles:off,scene:off`,
/// the queued node updates being the scene family's), so on unless `NV_TYPED` says otherwise.
pub static PARTICLES: Family = Family {
    name: "particles",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

image! {
    /// `NiTimeController` (Xbox PDB), 0x34 bytes on PC as on the Xbox.
    pub struct NiTimeController / NiTimeControllerImage: 0x34 {
        0x00 vtable: u32,
        /// `NiRefObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_uFlags` (Xbox PDB).
        0x08 m_uFlags: u16,
        0x0a padding_0a: u16,
        /// `m_fFrequency` (Xbox PDB), the float's bits; and so the times after it.
        0x0c m_fFrequency: u32,
        /// `m_fPhase` (Xbox PDB).
        0x10 m_fPhase: u32,
        /// `m_fLoKeyTime` (Xbox PDB).
        0x14 m_fLoKeyTime: u32,
        /// `m_fHiKeyTime` (Xbox PDB).
        0x18 m_fHiKeyTime: u32,
        /// `m_fStartTime` (Xbox PDB).
        0x1c m_fStartTime: u32,
        /// `m_fLastTime` (Xbox PDB).
        0x20 m_fLastTime: u32,
        /// `m_fWeightedLastTime` (Xbox PDB).
        0x24 m_fWeightedLastTime: u32,
        /// `m_fScaledTime` (Xbox PDB).
        0x28 m_fScaledTime: u32,
        /// `m_pkTarget` (Xbox PDB): the controlled `NiObjectNET`.
        0x2c m_pkTarget: u32,
        /// `m_spNext` (Xbox PDB): the next controller.
        0x30 m_spNext: u32,
    }

    /// `NiParticleSystem` (Xbox PDB), as far as its update reads it (0x110 bytes on PC).
    pub struct NiParticleSystem / NiParticleSystemImage: 0xdc {
        0x00 base: Inline<NiGeometry> = NiGeometryImage,
        0xc0 unknown_c0: u32,
        /// `m_bWorldSpace` (Xbox PDB).
        0xc4 m_bWorldSpace: u8,
        0xc5 padding_c5: [u8; 3],
        /// `m_kModifierList` (Xbox PDB): an `NiTPointerList`, its first item at +0 (each item: the
        /// next at +0, the modifier at +8).
        0xc8 m_kModifierList: [u32; 3],
        /// `m_fLastTime` (Xbox PDB), the float's bits.
        0xd4 m_fLastTime: u32,
        /// `m_bResetSystem` (Xbox PDB).
        0xd8 m_bResetSystem: u8,
        /// `m_bDynamicBounds` (Xbox PDB).
        0xd9 m_bDynamicBounds: u8,
        0xda padding_da: [u8; 2],
    }

    /// `NiPSysData` (Xbox PDB), 0x7c bytes: `NiGeometryData`'s fields to +0x40, then
    /// `NiParticlesData`'s, then its own.
    pub struct NiPSysData / NiPSysDataImage: 0x7c {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `NiGeometryData::m_usVertices` (Xbox PDB): the particle capacity.
        0x08 m_usVertices: u16,
        0x0a unknown_0a: u16,
        0x0c unknown_0c: u32,
        /// `NiGeometryData::m_kBound` (Xbox PDB): the model-space bound.
        0x10 m_kBound: Inline<NiBound> = NiBoundImage,
        /// `NiGeometryData::m_pkVertex` (Xbox PDB): the particles' positions (`NiPoint3`s).
        0x20 m_pkVertex: u32,
        /// `NiGeometryData::m_pkNormal` (Xbox PDB).
        0x24 m_pkNormal: u32,
        /// `NiGeometryData::m_pkColor` (Xbox PDB): `NiColorA`s, 16 bytes each.
        0x28 m_pkColor: u32,
        0x2c unknown_2c: [u32; 8],
        /// `NiParticlesData::m_pfRadii` (Xbox PDB).
        0x4c m_pfRadii: u32,
        /// `NiParticlesData::m_usActive` (Xbox PDB): the live particles.
        0x50 m_usActive: u16,
        0x52 unknown_52: u16,
        /// `NiParticlesData::m_pfSizes` (Xbox PDB).
        0x54 m_pfSizes: u32,
        /// `NiParticlesData::m_pkRotations` (Xbox PDB).
        0x58 m_pkRotations: u32,
        /// `NiParticlesData::m_pfRotationAngles` (Xbox PDB).
        0x5c m_pfRotationAngles: u32,
        /// `NiParticlesData::m_pkRotationAxes` (Xbox PDB).
        0x60 m_pkRotationAxes: u32,
        /// `NiParticlesData::m_pucTextureIndices` (Xbox PDB).
        0x64 m_pucTextureIndices: u32,
        /// `NiParticlesData::m_pkSubTextureOffsets` (Xbox PDB).
        0x68 m_pkSubTextureOffsets: u32,
        /// `NiParticlesData::m_ucSubTextureOffsetCount` (Xbox PDB).
        0x6c m_ucSubTextureOffsetCount: u8,
        0x6d padding_6d: [u8; 3],
        /// `m_pkParticleInfo` (Xbox PDB): an [`NiParticleInfo`] per particle.
        0x70 m_pkParticleInfo: u32,
        /// `m_pfRotationSpeeds` (Xbox PDB).
        0x74 m_pfRotationSpeeds: u32,
        /// `m_usNumAddedParticles` (Xbox PDB).
        0x78 m_usNumAddedParticles: u16,
        /// `m_usAddedParticlesBase` (Xbox PDB).
        0x7a m_usAddedParticlesBase: u16,
    }

    /// `NiParticleInfo` (Xbox PDB), 0x1c bytes, one per particle; floats as their bits.
    pub struct NiParticleInfo / NiParticleInfoImage: 0x1c {
        /// `m_kVelocity` (Xbox PDB).
        0x00 m_kVelocity: [u32; 3],
        /// `m_fAge` (Xbox PDB).
        0x0c m_fAge: u32,
        /// `m_fLifeSpan` (Xbox PDB).
        0x10 m_fLifeSpan: u32,
        /// `m_fLastUpdate` (Xbox PDB).
        0x14 m_fLastUpdate: u32,
        /// `m_usGeneration` (Xbox PDB).
        0x18 m_usGeneration: u16,
        /// `m_usCode` (Xbox PDB).
        0x1a m_usCode: u16,
    }

    /// `NiPSysModifier` (Xbox PDB), 0x18 bytes.
    pub struct NiPSysModifier / NiPSysModifierImage: 0x18 {
        0x00 vtable: u32,
        0x04 m_uiRefCount: u32,
        /// `m_kName` (Xbox PDB): an `NiFixedString` handle.
        0x08 m_kName: u32,
        /// `m_uiOrder` (Xbox PDB).
        0x0c m_uiOrder: u32,
        /// `m_pkTarget` (Xbox PDB): the `NiParticleSystem`.
        0x10 m_pkTarget: u32,
        /// `m_bActive` (Xbox PDB).
        0x14 m_bActive: u8,
        0x15 padding_15: [u8; 3],
    }

    /// `NiPSysBombModifier` (Xbox PDB), 0x38 bytes.
    pub struct NiPSysBombModifier / NiPSysBombModifierImage: 0x38 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_pkBombObj` (Xbox PDB): an `NiAVObject`.
        0x18 m_pkBombObj: u32,
        /// `m_kBombAxis` (Xbox PDB).
        0x1c m_kBombAxis: Inline<NiPoint3> = NiPoint3Image,
        /// `m_fDecay` (Xbox PDB).
        0x28 m_fDecay: u32,
        /// `m_fDeltaV` (Xbox PDB).
        0x2c m_fDeltaV: u32,
        /// `m_eDecayType` (Xbox PDB): 0 none, 1 linear, 2 exponential.
        0x30 m_eDecayType: u32,
        /// `m_eSymmType` (Xbox PDB): 0 spherical, 1 cylindrical, 2 planar.
        0x34 m_eSymmType: u32,
    }

    /// `NiPSysAgeDeathModifier` (Xbox PDB), 0x20 bytes.
    pub struct NiPSysAgeDeathModifier / NiPSysAgeDeathModifierImage: 0x20 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_bSpawnOnDeath` (Xbox PDB).
        0x18 m_bSpawnOnDeath: u8,
        0x19 padding_19: [u8; 3],
        /// `m_pkSpawnModifier` (Xbox PDB).
        0x1c m_pkSpawnModifier: u32,
    }

    /// `NiPSysGrowFadeModifier` (Xbox PDB), 0x2c bytes.
    pub struct NiPSysGrowFadeModifier / NiPSysGrowFadeModifierImage: 0x2c {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_fGrowTime` (Xbox PDB).
        0x18 m_fGrowTime: u32,
        /// `m_usGrowGeneration` (Xbox PDB).
        0x1c m_usGrowGeneration: u16,
        0x1e padding_1e: u16,
        /// `m_fFadeTime` (Xbox PDB).
        0x20 m_fFadeTime: u32,
        /// `m_usFadeGeneration` (Xbox PDB).
        0x24 m_usFadeGeneration: u16,
        0x26 padding_26: u16,
        /// `m_fBaseScale` (Xbox PDB).
        0x28 m_fBaseScale: u32,
    }

    /// `NiPSysBoundUpdateModifier` (Xbox PDB), 0x20 bytes.
    pub struct NiPSysBoundUpdateModifier / NiPSysBoundUpdateModifierImage: 0x20 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// `m_sUpdateSkip` (Xbox PDB).
        0x18 m_sUpdateSkip: i16,
        /// `m_usUpdateCount` (Xbox PDB).
        0x1a m_usUpdateCount: u16,
        /// `m_pkSkipBounds` (Xbox PDB): an `NiBound` per skip step.
        0x1c m_pkSkipBounds: u32,
    }

    /// `BSPSysSimpleColorModifier` (Xbox PDB), 0x60 bytes: three colours (`NiColorA`) and the age
    /// fractions where they start and end.
    pub struct BSPSysSimpleColorModifier / BSPSysSimpleColorModifierImage: 0x60 {
        0x00 base: Inline<NiPSysModifier> = NiPSysModifierImage,
        /// The three colours, red, green, blue and alpha each.
        0x18 colors: [u32; 12],
        /// The fade-in and fade-out fractions.
        0x48 fade_in: u32,
        0x4c fade_out: u32,
        /// Where colour 1 ends, colour 2 starts and ends, colour 3 starts.
        0x50 color1_end: u32,
        0x54 color2_start: u32,
        0x58 color2_end: u32,
        0x5c color3_start: u32,
    }
}

/// The family's functions, by exe address.
#[rustfmt::skip]
fn funcs() -> Vec<(u32, AbiFn)> {
    use engine_core::types::NiTArray;
    let mut functions = vec![
        entry!(0x00c2_71c0, system::update_ctlr(Ptr<NiTimeController>, Ptr)),
        entry!(0x00c1_ae40, system::update_system(Ptr<NiParticleSystem>, f32)),
        entry!(0x00c1_b260, system::do_update_system(Ptr<NiParticleSystem>, f32)),
        entry!(0x00c2_e670, modifiers::bomb(Ptr<NiPSysBombModifier>, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_8bc0, modifiers::position(Ptr, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_f010, modifiers::age_death(Ptr<NiPSysAgeDeathModifier>, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_4cc0, modifiers::remove_particle(Ptr<NiPSysData>, u32)),
        entry!(0x00c2_06b0, modifiers::rotation(Ptr, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_a390, modifiers::grow_fade(Ptr<NiPSysGrowFadeModifier>, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_df20, modifiers::bound_update(Ptr<NiPSysBoundUpdateModifier>, f32, Ptr<NiPSysData>)),
        entry!(0x00c2_d720, modifiers::set_update_skip(Ptr<NiPSysBoundUpdateModifier>, u32)),
        entry!(0x00c6_02e0, modifiers::simple_color(Ptr<BSPSysSimpleColorModifier>, u32, Ptr<NiPSysData>)),
        entry!(0x00c1_c630, emitter_ctlr::update(Ptr<NiTimeController>, Ptr)),
        entry!(0x00c1_c3c0, emitter_ctlr::emit(Ptr, f32, f32, f32, f32, f32, f32)),
        entry!(0x00c1_bf90, emitter_ctlr::emitter_active_interpolator(Ptr) -> Ptr),
        entry!(0x00c1_bb90, emitter_ctlr::blend_item_time(Ptr, u8) -> f32),
        entry!(0x0063_9b60, emitter_ctlr::birth_rate_interpolator(Ptr) -> u32),
        entry!(0x00c1_c2f0, emitter_ctlr::emitter_ctlr_rtti(Ptr) -> Ptr),
        entry!(0x00c2_9d40, emitter_ctlr::active_ctlr_rtti(Ptr) -> u32),
        entry!(0x00c3_2cb0, emitter_ctlr::bool_ctlr_update(Ptr<NiTimeController>, Ptr)),
        entry!(0x00c2_9d60, emitter_ctlr::set_target_bool(Ptr, u32)),
        entry!(0x00c2_20c0, emitters::emit_particles(Ptr, f32, u32, Ptr)),
        entry!(0x00c1_aee0, emitters::initialize_new_particle(Ptr, u32)),
        entry!(0x00c2_07a0, emitters::rotation_initialize(Ptr, Ptr<NiPSysData>, u32)),
        entry!(0x00c3_1cf0, emitters::volume_position_velocity(Ptr, Ptr, Ptr)),
        entry!(0x00c2_01d0, emitters::box_position_velocity(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c1_fe20, emitters::sphere_position_velocity(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c1_fa50, emitters::cylinder_position_velocity(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c1_f5f0, mesh_emitter::position_velocity(Ptr, Ptr, Ptr)),
        entry!(0x00c1_eb20, mesh_emitter::face_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_d9e0, mesh_emitter::vertex_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_dae0, mesh_emitter::edge_emit(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00c1_cf50, mesh_emitter::into_system(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00c1_ced0, mesh_emitter::fast_sqrt(f32) -> f32),
        entry!(0x00c1_d170, mesh_emitter::skinned_refresh(Ptr, Ptr) -> bool),
        entry!(0x00c2_4ea0, data::add_particle(Ptr<NiPSysData>) -> u16),
        entry!(0x00c2_4d20, data::resolve_added(Ptr<NiPSysData>)),
        entry!(0x00c2_4e90, data::data_rtti(Ptr) -> Ptr),
        entry!(0x00a9_64c0, data::particles_remove_particle(Ptr<NiPSysData>, u32)),
        entry!(0x00a6_7090, data::mark_as_changed(Ptr, u32)),
        entry!(0x00a7_5e40, data::strips_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr)),
        entry!(0x00ee_8990, data::answer_false(Ptr) -> bool),
        entry!(0x00c2_8410, reset_on_loop::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_8430, reset_on_loop::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_8490, reset_on_loop::update(Ptr<NiTimeController>, Ptr)),
        entry!(0x00c2_84f0, reset_on_loop::target_is_required_type(Ptr<NiTimeController>) -> bool),
        entry!(0x00c2_8520, reset_on_loop::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c28400, reset_on_loop::get_rtti() -> u32),
        entry!(0x00a2_f8b0, reset_on_loop::register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00c2_7120, reset_on_loop::save_binary(Ptr, Ptr)),
        entry!(0x00c2_83e0, reset_on_loop::load_binary(Ptr, Ptr)),
        entry!(0x00c2_83f0, reset_on_loop::is_equal(Ptr, Ptr) -> bool),
        // update_ctlr.rs
        entry!(0x00c27130, update_ctlr::get_rtti() -> u32),
        entry!(0x00c27140, update_ctlr::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_7160, update_ctlr::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_7290, update_ctlr::set_target(Ptr, Ptr)),
        entry!(0x00c2_7300, update_ctlr::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c2_70f0, update_ctlr::factory() -> Ptr),
        // update_task.rs
        entry!(0x00c25870, update_task::get_rtti() -> u32),
        entry!(0x00c2_5880, update_task::destructor(Ptr)),
        entry!(0x00c2_58e0, update_task::set_system_and_time(Ptr, Ptr, u32)),
        entry!(0x00c2_5930, update_task::do_task(Ptr)),
        entry!(0x00c2_5990, update_task::array_new(u32) -> u32),
        entry!(0x00c2_59f0, update_task::vector_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x00c2_5ac0, update_task::pool_cleanup()),
        entry!(0x00c2_5b30, update_task::pool_refill(Ptr, u32)),
        entry!(0x00c2_5be0, update_task::clear(Ptr) -> bool),
        entry!(0x00c2_5820, update_task::strip_particle_system() -> Ptr),
        entry!(0x00c2_5850, update_task::update_task_constructor(Ptr) -> Ptr),
        entry!(0x00c2_5c40, update_task::take_from_pool() -> u32),
        entry!(0x00c2_5ca0, update_task::strip_psys_data() -> Ptr),
        // objects.rs
        entry!(0x00c2_1910, objects::update_wrapper(Ptr, Ptr, u32)),
        entry!(0x00c2_1f00, objects::emitter_constructor(Ptr) -> Ptr),
        entry!(0x00c2_1f60, objects::emitter_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_4c90, objects::psys_data_constructor(Ptr<NiPSysData>) -> Ptr<NiPSysData>),
        // volume_emitter.rs
        entry!(0x00c3_1c70, volume_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c31bc0, volume_emitter::get_rtti() -> u32),
        entry!(0x00c3_1b20, volume_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c3_1b40, volume_emitter::link_object(Ptr, Ptr)),
        entry!(0x00c3_1c90, volume_emitter::process_clone(Ptr, Ptr)),
        entry!(0x00c3_1b60, volume_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c3_1b80, volume_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c3_1bd0, volume_emitter::constructor(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00c3_1db0, volume_emitter::get_viewer_strings(Ptr, Ptr)),
        // sphere_emitter.rs
        entry!(0x00c20020, sphere_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c1fe10, sphere_emitter::get_rtti() -> u32),
        entry!(0x00c1_ffa0, sphere_emitter::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c1_fff0, sphere_emitter::factory() -> Ptr),
        entry!(0x00c2_0040, sphere_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c1_fde0, sphere_emitter::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_0080, sphere_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c2_00c0, sphere_emitter::get_viewer_strings(Ptr, Ptr)),
        // rotation.rs
        entry!(0x00c206a0, rotation::get_rtti() -> u32),
        entry!(0x00c2_05e0, rotation::copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00c2_0640, rotation::factory() -> Ptr),
        entry!(0x00c2_0980, rotation::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_0a00, rotation::post_link_object(Ptr, Ptr)),
        entry!(0x00c2_0a60, rotation::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_0ae0, rotation::load_binary(Ptr, Ptr)),
        entry!(0x00c2_0c00, rotation::save_binary(Ptr, Ptr)),
        entry!(0x00c2_0d00, rotation::get_viewer_strings(Ptr, Ptr)),
        // spawn.rs
        entry!(0x00c23ce0, spawn::get_rtti() -> u32),
        entry!(0x00c2_3b20, spawn::factory() -> Ptr),
        entry!(0x00c2_3b70, spawn::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_3c00, spawn::matrix3_add(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3c70, spawn::matrix3_subtract(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3d10, spawn::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_3db0, spawn::spawn_particles(Ptr, u32, u32, u32, Ptr)),
        entry!(0x00c2_3ee0, spawn::spawn_particle(Ptr, u32, u32, u32, Ptr)),
        entry!(0x00c2_47f0, spawn::load_binary(Ptr, Ptr)),
        entry!(0x00c2_4920, spawn::save_binary(Ptr, Ptr)),
        entry!(0x00c2_4a50, spawn::get_viewer_strings(Ptr, Ptr)),
        // turbulence.rs
        entry!(0x00c2_6920, turbulence::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c273c0, turbulence::get_rtti() -> u32),
        entry!(0x00c2_7390, turbulence::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_73d0, turbulence::update_no_field(Ptr, u32, Ptr)),
        entry!(0x00c2_74c0, turbulence::upate_no_attenuation(Ptr, u32, Ptr)),
        entry!(0x00c2_7670, turbulence::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_7700, turbulence::load_binary(Ptr, Ptr)),
        entry!(0x00c2_77b0, turbulence::update(Ptr, u32, Ptr)),
        entry!(0x00c2_7a30, turbulence::get_viewer_strings(Ptr, Ptr)),
        // vortex.rs
        entry!(0x00c26810, vortex::get_rtti() -> u32),
        entry!(0x00c2_6790, vortex::factory() -> Ptr),
        entry!(0x00c2_67d0, vortex::load_binary(Ptr, Ptr)),
        entry!(0x00c2_6820, vortex::vortex_direction(Ptr, Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00c2_6940, vortex::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_69b0, vortex::update_with_max_distance(Ptr, u32, Ptr)),
        entry!(0x00c2_6c00, vortex::update_no_attenuation(Ptr, u32, Ptr)),
        entry!(0x00c2_6de0, vortex::update(Ptr, u32, Ptr)),
        entry!(0x00c2_7060, vortex::get_viewer_strings(Ptr, Ptr)),
        // collider.rs
        entry!(0x00c281f0, collider::get_rtti() -> u32),
        entry!(0x00c2_7ae0, collider::is_equal(Ptr, Ptr) -> bool),
        entry!(0x00c2_7b40, collider::resolve(Ptr, u32, Ptr, Ptr, u32) -> u32),
        entry!(0x00c2_7e20, collider::update(Ptr, u32, Ptr, u32)),
        entry!(0x00c2_7f60, collider::set_resolve_constants(Ptr)),
        entry!(0x00c2_8070, collider::load_binary(Ptr, Ptr)),
        entry!(0x00c2_80c0, collider::save_binary(Ptr, Ptr)),
        entry!(0x00c2_8110, collider::constructor(Ptr, u32, u32, u32, Ptr, Ptr, u32) -> Ptr),
        entry!(0x00c2_8200, collider::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c2_8250, collider::create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00c2_82a0, collider::factory() -> Ptr),
        entry!(0x00c2_82d0, collider::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c6_1b10, array_emitter::construct(Ptr) -> Ptr),
        entry!(0x00c6_1ba0, array_emitter::compute_volume_initial_position_and_velocity(Ptr, u32, u32, u32)),
        entry!(0x00c6_1bc0, array_emitter::create_clone(Ptr, u32) -> Ptr),
        entry!(0x00c6_1c50, array_emitter::copy_members(Ptr, Ptr, u32)),
        entry!(0x00c6_1cc0, array_emitter::process_clone(Ptr, u32)),
        entry!(0x00c6_1e70, array_emitter::create() -> Ptr),
        entry!(0x00c6_1ef0, array_emitter::load_binary(Ptr, Ptr)),
        entry!(0x00c6_1f30, array_emitter::post_link_object(Ptr, Ptr)),
        entry!(0x00c6_1fc0, array_emitter::get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c6_2090, array_emitter::get_viewer_string(Ptr, u32, u32) -> u32),
        entry!(0x00c6_2140, array_emitter::setup_array(Ptr)),
        entry!(0x00c6_2200, array_emitter::set_object_pointers(Ptr, u32)),
        entry!(0x00c6_2390, array_emitter::get_a_point(Ptr, u32, u32)),
        entry!(0x00c6_2470, array_emitter::object_point(Ptr, u32, u32, u32)),
        entry!(0x00c6_25f0, array_emitter::vertex_point(Ptr, u32, u32, u32)),
        entry!(0x00c6_27e0, array_emitter::set_emitter_obj(Ptr, u32)),
        entry!(0x00c6_2800, array_emitter::scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c6_2890, array_emitter::destroy_array(Ptr<NiTArray>)),
        entry!(0x00c6_28c0, array_emitter::resize_objects(Ptr<NiTArray>, u32)),
        entry!(0x00c6_2b90, array_emitter::set_at(Ptr<NiTArray>, u32, u32)),
        entry!(0x00c6_2cc0, array_emitter::append(Ptr<NiTArray>, u32) -> u32),
        entry!(0x00c6_2d10, array_emitter::remove_at(Ptr<NiTArray>, u32, u32) -> u32),
        entry!(0x00c6_2f40, array_emitter::ni_t_array_remove_all(Ptr<NiTArray>)),
        entry!(0x00c6_3030, array_emitter::compact(Ptr<NiTArray>)),
        entry!(0x00c6_3210, array_emitter::ni_t_primitive_array_scalar_deleting_destructor(Ptr<NiTArray>, u32) -> Ptr<NiTArray>),
        entry!(0x00c6_3260, array_emitter::init_array(Ptr<NiTArray>, u16, u16) -> Ptr<NiTArray>),
        entry!(0x00c6_32f0, array_emitter::delete_extra(Ptr, u32) -> Ptr),
        entry!(0x00c6_32e0, array_emitter::extra_rtti(Ptr) -> u32),
        entry!(0x00c6_3320, array_emitter::emitter_rtti(Ptr) -> u32),
        entry!(0x00c6_1f10, array_emitter::link_object(Ptr, Ptr)),
        entry!(0x00c6_1f60, array_emitter::register_streamables(Ptr, Ptr) -> u8),
        entry!(0x00c6_1f80, array_emitter::save_binary(Ptr, Ptr)),
        entry!(0x00c6_1fa0, array_emitter::is_equal(Ptr, Ptr) -> u8),
    ];
    functions.extend(bsmasterparticlesystem::registrations());
    functions.extend(bspsysmultitargetemitterctlr::registrations());
    functions.extend(bspsyssimplecolormodifier::registrations());
    functions.extend(bspsysstripupdatemodifier::registrations());
    functions
}
