//! The scene family (the update half's first group, stage 1): the downward update pass over the
//! scene graph's node classes the typed `NiNode` pass (`dispatch::scene::update_downward`) does not
//! cover itself, so that the walk stays native across a geometry, a fade node and a particle system,
//! and the skinned geometry's bound with the transform inverse it needs. The pass runs once a frame
//! over every attached scene (about 1,700 objects a frame in the crowded Goodsprings street: 1,267
//! nodes and 402 geometries, by the profile of 2026-11-10). With more than one thread the actors'
//! scene graphs reach it from the queued node updates ([`queue`]), which main runs after the frame
//! is shown.
//!
//! [`passes`] holds the other update passes: the selected, rigid and transform-and-bounds passes of
//! a plain object (`00a59fd0`, `00a59d80`), `NiNode`'s rigid, upward and controllers' passes
//! (`00a5e1f0`, `00a5db30`, `00a5e280`), the billboard node's three passes (`00a7da80`, `00a7dae0`,
//! `00a7dab0`), the fade node's selected pass (`00b4ea20`), an object's controllers' pass
//! (`00a5a030`), the attach updates (`00a59cc0`, `00a59cf0`, `00a59d00`) and the controller helpers
//! (`00a5a0e0`, `00a5a110`, `00a5c570`, `00a5d7c0`). [`walk`] dispatches each pass's slot
//! (`downward`, `selected`, `rigid`, `transform_and_bounds`, `upward`), which the typed `NiNode`
//! passes of the dispatch family use for their children too.
//!
//! [`master`]: `BSMasterParticleSystem`'s three downward passes (`00c5e350`, `00c5e3d0`,
//! `00c5e450`), its emitters' clearing (`00c5e080`), the child systems' active test (`00c5eb90`),
//! and the child list (`00c5de70` with its walk `00c5e280`, reached from `00c513f0` and
//! `PostLinkObject`, not from the passes; `00c5dea0`); the child array's constructor and deleting
//! destructor (`00c5ec10`, `00c5eca0`) and the system's (`00c5db90`, `00c5eb20`). Three have no
//! caller in the exe (no code or data reference): `00c5df00`, `00c5e010` and the array's plain
//! destructor `00c5eb60` (its vtable holds the deleting one); they are native for completeness only.
//!
//! Stage 1: the objects stay in guest memory where the game made them. Each function stays
//! registered at its exe address, so the vtables reach the typed version unchanged; a call into a
//! family is a `typed_call!`, and a virtual call is direct only when the slot holds the typed
//! function the game's classes put there ([`crate::slot_target`]).
//!
//! **Floats.** The pass runs on the main thread and, for the actors' animated scenes, on the AI
//! threads, so the family's row is [`Threads::Both`]. Its x87 code is native maths (ADR-0014's float
//! rule) with no emulation left: the skinned bound's per-axis sums and the transform inverse's
//! reciprocal are each one operation of floats stored at once, so plain `f32` gives the exe's float
//! on either thread's word; the bound's radius, which the exe moves through the x87, is copied with
//! a signalling NaN quieted as the x87 does (one bit).

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

use crate::culling::layout::{NiAVObject, NiNode};

pub mod master;
pub mod passes;
pub mod queue;
pub mod skin;
pub mod walk;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(19);

/// `NV_TYPED=scene`. Proved by its differential tests (each planted mutant caught) and the
/// byte-identical recorded street run in both presets (on against `NV_TYPED=scene:off`), so on
/// unless `NV_TYPED` says otherwise.
pub static SCENE: Family = Family {
    name: "scene",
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
        entry!(0x00a5_9f90, walk::object_update_downward(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00b4_ded0, walk::fade_update_downward(Ptr<NiNode>, u32, u32)),
        entry!(0x00c1_ad90, walk::particles_update_downward(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00a5_9c60, walk::update(Ptr, u32)),
        // The other update passes and the controller helpers they ask.
        entry!(0x00a5_9d80, passes::object_transform_and_bounds(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_9fd0, passes::object_update_selected(Ptr<NiAVObject>, Ptr, u32)),
        entry!(0x00a5_db30, passes::node_update_upward(Ptr)),
        entry!(0x00a5_e1f0, passes::node_update_rigid(Ptr<NiNode>, u32, u32)),
        entry!(0x00a5_e280, passes::node_update_controllers(Ptr<NiNode>, u32)),
        entry!(0x00a5_a030, passes::object_update_controllers(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a5_a0e0, passes::has_transform_controller(Ptr<NiAVObject>) -> bool),
        entry!(0x00a5_a110, passes::has_property_controller(Ptr<NiAVObject>) -> bool),
        entry!(0x00a5_c570, passes::get_controller(Ptr, Ptr) -> Ptr),
        entry!(0x00a5_d7c0, passes::property_update(Ptr, u32)),
        entry!(0x00a7_da80, passes::billboard_update_selected(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a7_dae0, passes::billboard_update_downward(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a7_dab0, passes::billboard_update_rigid(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00b4_ea20, passes::fade_update_selected(Ptr<NiNode>, Ptr, u32)),
        entry!(0x00a5_9cc0, passes::pre_attach_update(Ptr<NiAVObject>, Ptr, Ptr)),
        entry!(0x00a5_9cf0, passes::post_attach_update(Ptr<NiAVObject>)),
        entry!(0x00a5_9d00, passes::attach_parent(Ptr<NiAVObject>, Ptr)),
        entry!(0x00a8_6530, skin::skin_bound(Ptr, Ptr)),
        entry!(0x008b_42e0, skin::transform_inverse(Ptr, Ptr)),
        // The queued node updates main runs after the frame is shown.
        entry!(0x0055_2570, queue::run_queued()),
        entry!(0x0055_26b0, queue::waiting(Ptr) -> bool),
        entry!(0x0055_26d0, queue::set_waiting(Ptr, bool)),
        entry!(0x0055_26f0, queue::update_geometries(Ptr)),
        // BSMasterParticleSystem's passes and the child list they ask.
        entry!(0x00c5_eb90, master::child_has_active_particles(Ptr) -> bool),
        entry!(0x00c5_e080, master::clear_unreferenced_emitters(Ptr)),
        entry!(0x00c5_e350, master::update_downward(Ptr, Ptr, u32)),
        entry!(0x00c5_e3d0, master::update_selected(Ptr, Ptr, u32)),
        entry!(0x00c5_e450, master::update_rigid(Ptr, Ptr, u32)),
        entry!(0x00c5_de70, master::update_particle_system_list(Ptr)),
        entry!(0x00c5_e280, master::collect(Ptr, Ptr, Ptr)),
        entry!(0x00c5_dea0, master::mark_children(Ptr)),
        entry!(0x00c5_df00, master::counts(Ptr, Ptr)),
        entry!(0x00c5_e010, master::has_multi_target_emitter(Ptr) -> bool),
        entry!(0x00c5_ec10, master::array_new(Ptr, u16, u16) -> Ptr),
        entry!(0x00c5_eb60, master::array_drop(Ptr)),
        entry!(0x00c5_eca0, master::array_delete(Ptr, u32) -> Ptr),
        entry!(0x00c5_db90, master::destruct(Ptr)),
        entry!(0x00c5_eb20, master::delete(Ptr, u32) -> Ptr),
    ]
}
