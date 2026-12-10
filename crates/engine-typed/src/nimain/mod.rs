//! The NiMain base classes' object lifecycle: their constructors, copy constructors, assignment,
//! equality, clone and deleting destructors, binary load and save, viewer strings and the small
//! maths that lives beside them (points, planes, quaternions and the Xenon fast square root).
//! The classes are `NiPalette`, `NiParticleMeshes`, `NiParticleMeshesData`, `NiParticles`,
//! `NiParticlesData`, `NiPersistentSrcTextureRendererData`, `NiPixelData`, `NiPixelFormat`,
//! `NiPlane`, `NiPoint3`, `NiPointLight`, `NiProperty` and `NiQuaternion`, from the Xbox PDB's
//! `NiMain` units (`crates/engine-gamebryo`).
//!
//! The objects are loaded by the main thread (and by the streaming threads when a cell's
//! textures and particle meshes load) and their maths also runs in the renderer and the scene
//! update: [`Threads::Both`].
//!
//! **Floats.** Written once over [`crate::native::Real`]: each arithmetic step is the exe's
//! x87 step at the running thread's precision (`f32` on main, 24 bits; `f64` on the other
//! threads, 53 bits) and each float the exe stores is rounded to a float. The functions with no
//! float maths are plain Rust over the guest memory.
//!
//! Stage 1: the objects stay in guest memory where the game made them, read and written through
//! the layouts declared here and in the translation units' own field lists.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::AbiFn;

pub mod layout;
pub mod palette;
pub mod particle_meshes;
pub mod particle_meshes_data;
pub mod particles;
pub mod particles_data;
pub mod persistent_src_texture_renderer_data;
pub mod pixel_data;
pub mod pixel_data_xenon;
pub mod pixel_format;
pub mod plane;
pub mod point3;
pub mod point3_xenon;
pub mod point_light;
pub mod property;
pub mod quaternion;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(55);

/// `NV_TYPED=nimain:off` turns it off. On by default, proved by its differential tests (each
/// planted mutant caught) and review.
pub static NIMAIN: Family = Family {
    name: "nimain",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The family's functions, by exe address: each file's list.
fn funcs() -> Vec<(u32, AbiFn)> {
    let mut all = palette::funcs();
    all.extend(particle_meshes::funcs());
    all.extend(particle_meshes_data::funcs());
    all.extend(particles::funcs());
    all.extend(particles_data::funcs());
    all.extend(persistent_src_texture_renderer_data::funcs());
    all.extend(pixel_data::funcs());
    all.extend(pixel_data_xenon::funcs());
    all.extend(pixel_format::funcs());
    all.extend(plane::funcs());
    all.extend(point3::funcs());
    all.extend(point3_xenon::funcs());
    all.extend(point_light::funcs());
    all.extend(property::funcs());
    all.extend(quaternion::funcs());
    all
}
