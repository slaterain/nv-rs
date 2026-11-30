//! The set-up family: the frame's drivers before the world is culled and drawn, which run on the main
//! thread every frame and grow with the outdoor scene (the shadow scene node's lights and casters):
//! the world frame's draw sequence `00870bd0` with its set-up calls, the shadow preparation `00871290`
//! with the shadow scene node's shadow-light list it walks, sorts and fills, and the frame's render
//! target `00872f50`.
//!
//! - [`world`], the world frame: `00870bd0`, and the set-up calls it makes first: `00872ad0`,
//!   `00872b00`, `008727d0`.
//! - [`shadows`], the shadow preparation: `00871290` (the depth-pass state, the casters, the walk over
//!   the shadow lights).
//! - [`lists`], the shadow scene node's shadow-light list: its iterator `00b5afc0` / `00b5b010`, a
//!   caster's light `00b5cbd0`, the sort around the fences `00b5cde0`, and the two shadow-map drops
//!   `00b5b060` and `00b5c3c0`.
//! - [`frame`], the target: `00872f50`.
//! - [`pass`], the world pass `00873200` with the camera's motion test `008744a0`, and the `Main`
//!   object's small getters and setters around it.
//! - [`overlay`], the world frame's smaller passes: the overlay target and its draws, the player's node
//!   into the offscreen target, the refraction normals, the water pass, the interface's target and end.
//!
//! Stage 1: the objects stay in guest memory; each function stays registered at its exe address. The
//! translated callers reach them through that address: the frame's draw (`008706b0`) calls the world
//! frame, and the draw sequences (`00870a00`, `008707c0`, `00872940`) the set-up calls, by address
//! (they were plain Rust calls, which would have skipped the typed functions).
//! The exe's one- and two-load getters these call are read in place instead of called.
//!
//! **Floats.** Main thread only ([`Threads::Main`]): the sort's fade share is one float operation
//! stored at once (plain `f32`), the rest compares stored floats with `double`s as the exe does.

use crate::shader;
use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, typed_call, AbiFn, Engine};

pub mod frame;
pub mod lists;
pub mod overlay;
pub mod pass;
pub mod shadows;
pub mod world;

/// The rendering system (`01200088`) the set-up drives its two task threads' stages through.
const MT_SYSTEM: u32 = 0x0120_0088;

/// `MTRenderingSystem::SetThreadStage(thread, stage)` (`00ba30f0`, the shader family's).
pub(crate) fn set_thread_stage(e: &mut Engine, thread: u32, stage: u32) {
    let thread = i32::from_ne_bytes(thread.to_ne_bytes());
    typed_call!(
        shader::FAMILY,
        0x00ba_30f0,
        shader::tasks::set_thread_stage(e, Ptr::new(MT_SYSTEM), thread, stage)
    );
}

/// The rendering system's wait for `thread` to reach `stage` (`00ba3130`, the shader family's).
pub(crate) fn wait_thread_stage(e: &mut Engine, thread: u32, stage: u32) {
    let (thread, stage) = (
        i32::from_ne_bytes(thread.to_ne_bytes()),
        i32::from_ne_bytes(stage.to_ne_bytes()),
    );
    typed_call!(
        shader::FAMILY,
        0x00ba_3130,
        shader::tasks::wait_thread_stage(e, Ptr::new(MT_SYSTEM), thread, stage)
    );
}

/// This family's bit (the id the lead assigned to the set-up drivers).
pub const FAMILY: FamilyId = FamilyId::new(15);

/// `NV_TYPED=setup`. Native code, so on by its differential tests and planted faults (the
/// native-code rule of 2026-11-11) unless `NV_TYPED` says otherwise.
pub static SETUP: Family = Family {
    name: "setup",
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
        entry!(0x0087_0bd0, world::world_frame(Ptr, u32, u8)),
        entry!(0x0087_2ad0, world::frame_begin(Ptr)),
        entry!(0x0087_2b00, world::camera_setup(Ptr) -> u32),
        entry!(0x0087_27d0, world::water_stages(Ptr)),
        entry!(0x0087_1290, shadows::prepare(Ptr)),
        entry!(0x0087_2f50, frame::frame_target(Ptr, u32, u32, u8, u8) -> u32),
        entry!(0x00b5_afc0, lists::first_shadow_light(Ptr) -> u32),
        entry!(0x00b5_b010, lists::next_shadow_light(Ptr) -> u32),
        entry!(0x00b5_cbd0, lists::shadow_light_of(Ptr, u32) -> u32),
        entry!(0x00b5_cde0, lists::sort_shadow_lights(Ptr, u32)),
        entry!(0x00b5_b060, lists::drop_lit_shadow_maps(Ptr)),
        entry!(0x00b5_c3c0, lists::drop_shadow_maps(Ptr)),
        // The world pass and the `Main` object's getters and setters around it.
        entry!(0x0087_3200, pass::world_pass(Ptr, u32, u32, u8, u8)),
        entry!(0x0087_44a0, pass::camera_motion(u32)),
        entry!(0x0087_4460, pass::set_operations(Ptr, u32)),
        entry!(0x0087_4480, pass::word_fc(Ptr) -> u32),
        entry!(0x0087_4650, pass::byte_1dc(Ptr) -> u8),
        entry!(0x0087_4670, pass::compound_frustum(Ptr) -> Ptr),
        entry!(0x0087_4690, pass::held_7840() -> u32),
        entry!(0x0087_46a0, pass::held_7810() -> u32),
        entry!(0x0087_46b0, pass::held_781c() -> u32),
        entry!(0x0087_46c0, pass::clear_f0f0()),
        entry!(0x0087_1220, pass::group_active(Ptr) -> bool),
        entry!(0x0087_1260, pass::held_7810_set() -> bool),
        entry!(0x0087_2dd0, pass::set_fc3_fc4(u8, u8)),
        entry!(0x0087_2df0, pass::set_fc5(u8)),
        // The world frame's smaller passes around the world pass and their getters.
        entry!(0x0087_46d0, overlay::first_person_node(Ptr, u32)),
        entry!(0x0087_48d0, overlay::borrow_texture(Ptr) -> u32),
        entry!(0x0087_4900, overlay::fov(Ptr) -> f32),
        entry!(0x0087_4920, overlay::refraction_normals(Ptr, u32, u32)),
        entry!(0x0087_49b0, overlay::overlay_target(Ptr) -> u8),
        entry!(0x0087_4aa0, overlay::byte_118(Ptr) -> u8),
        entry!(0x0087_4ac0, overlay::overlay_draws(Ptr, u32)),
        entry!(0x0087_4b50, overlay::texture_group(Ptr, u32, u32, u32)),
        entry!(0x0087_5e40, overlay::water_pass(Ptr, u32, u32)),
        entry!(0x0087_5fa0, overlay::water_accumulate(Ptr, u32, u32)),
        entry!(0x0087_6830, overlay::interface_target(Ptr, u32, u32)),
        entry!(0x0087_6a00, overlay::return_texture(Ptr)),
        entry!(0x0087_6a20, overlay::interface_end(Ptr, u32)),
    ]
}
