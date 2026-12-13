//! The shader family (F7 of the migration plan, stage 1): the shader set-up and batch renderer layer
//! the main thread spends the most time in once threads run. A visible geometry is registered with
//! the accumulator (`RegisterObject`, the render mode's register function), which files each of its
//! render passes with the thread's batch renderer by pass type ([`batch`]); the batch renderer then
//! draws the groups type by type, beginning each shader pass and drawing each geometry, while the
//! render state setters keep the device's states behind lock counters and a cache ([`state`]); the
//! shaders' per-geometry set-ups (world matrix, light colour, blend states) are in [`accumulator`], the
//! shadow light shader's per-geometry constants (`SetupGeometryConstants` and the sixteen constant
//! set-ups it calls) in [`geometry`], its per-geometry textures in [`textures`], the per-light set-up its
//! light loop runs in [`lighting`], a constant map's upload of its entries for each draw in [`constants`], the shadow maps the shadow
//! lights take and give back in [`shadow_maps`].
//!
//! Stage 1: the objects stay in guest memory where the game made them and are read through their
//! [`layout`]. Each function stays registered at its exe address; a call inside the family is a
//! `typed_call!`, and a function pointer that names one of them (the register function, the alpha
//! sort's comparison) is called directly when it does.
//!
//! **Floats** (ADR-0014's float rule). The per-thread census (`t3/threads.tsv`) has this layer on the
//! main thread, a few of its functions also on another game thread (about 1 call in 2,000 for the stage
//! caches and the transform). So the family is [`Threads::Both`], and each function's maths follows
//! where it runs, in the exe's order: the world matrix ([`accumulator::make_matrix`],
//! [`accumulator::set_world_transform`]) and the range ([`state::set_range`]) in `f64` locals rounded
//! where the exe stores a float ([`crate::anim_keys::wide`], [`crate::anim_keys::narrow`]), the exe's
//! own arithmetic at the other thread's 53-bit precision; what only the main thread runs (the constant
//! set-ups in [`geometry`] and [`lighting`], the alpha sort's [`batch::compare_by_depth`], the light
//! direction, colour and alpha in [`accumulator`]) in plain `f32`, the exe's own rounding at the main
//! thread's 24-bit precision while the values stay inside the float range (the x87 keeps a wider
//! exponent), with a step that has a `double` operand done by [`mul_d`] and its kin. A float the exe copies
//! through the x87 stack is copied as it is (a signalling NaN keeps its payload), but for the depth bias
//! (`00b98320`), which the exe reloads through the x87 so that a signalling NaN comes out quiet
//! (`x87_quiet_bits`, the one x87 helper left in the family).

use engine_core::abi::Unread;
use engine_core::ptr::{Field, Ptr};
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod accumulator;
pub mod batch;
pub mod bs_shader;
pub mod constants;
pub mod creators;
pub mod distant_tree;
pub mod effects;
pub mod geometry;
pub mod layout;
pub mod lighting;
pub mod loaders;
pub mod misc;
pub mod particle_property;
pub mod pp_lighting;
pub mod property;
mod shader_inline;
pub mod shadow_maps;
pub mod sky;
pub mod sky_property;
pub mod state;
pub mod tall_grass;
pub mod tasks;
pub mod textures;

use effects::forward_to_effect_0;
use geometry::{eye_pos_words, lights_words};

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(17);

/// `NV_TYPED=shader`. Past its speed gate (2026-11-08, together with the other five families of this crate: real
/// threads, the fixes preset, the same exe off and on, BAAB): Goodsprings 55.0 to 60.1 fps (+9.3%), the crowded
/// street at 2560x1440 8x AA 52.3 to 57.7 fps (+10.3%), the sky above it 117 to 134 fps (+14%). On unless
/// `NV_TYPED` says otherwise (`NV_TYPED=off` or `shader:off`).
pub static SHADER: Family = Family {
    name: "shader",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

/// The guest address of element `i` of an array field, `stride` bytes apart.
#[inline(always)]
pub(crate) fn elem_addr<S, A>(p: Ptr<S>, f: Field<S, A>, i: u32, stride: u32) -> u32 {
    p.addr()
        .wrapping_add(f.off)
        .wrapping_add(i.wrapping_mul(stride))
}

/// The low byte of a word (a `bool` or `char` argument the exe pushes as a word).
#[inline(always)]
#[allow(clippy::cast_possible_truncation)]
pub(crate) fn low8(word: u32) -> u8 {
    word as u8
}

// A step of main-thread code with a `double` operand (an exe constant, or a value a callee leaves in
// ST0): done in `f64` and rounded to a float once. The x87 rounds the exact result once at 24-bit
// precision; the `f64` rounds it to 53 bits first, which changes the float only where that lands
// exactly halfway between two floats.

/// `a * b` for a float and a `double` (`FMUL qword`, or ST0 times a float), rounded to a float once.
#[inline(always)]
pub(crate) fn mul_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow(f64::from(a) * b)
}

/// `a / b` for a float and a `double` (`FDIV qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn div_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow(f64::from(a) / b)
}

/// `a + b` for a float and a `double` (`FADD qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn add_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow(f64::from(a) + b)
}

/// `a - b` for a float and a `double` (`FSUB qword`), rounded to a float once.
#[inline(always)]
pub(crate) fn sub_d(a: f32, b: f64) -> f32 {
    crate::anim_keys::narrow(f64::from(a) - b)
}

/// The family's functions, by exe address.
fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        // The render state setters.
        entry!(0x00b9_7de0, state::set_z_enable(u8, u32)),
        entry!(0x00b9_7e30, state::set_z_write_enable(u8, u32)),
        entry!(0x00b9_7ed0, state::set_alpha_test_enable(u8, u32)),
        entry!(0x00b9_7fa0, state::set_alpha_blend_enable(u8, u32)),
        entry!(0x00b9_8380, state::set_color_write(u32, u32)),
        entry!(0x00b9_8070, state::set_stencil_enable(u8, u32)),
        entry!(0x00b9_8480, state::set_fill_mode(u8, u32)),
        entry!(
            0x00b9_80c0,
            state::set_stencil_operations(u32, u32, u32, u32)
        ),
        entry!(0x00b9_8180, state::set_stencil_function(u32, u32, u32, u32)),
        entry!(0x00b9_8230, state::set_stencil_write_mask(u32, u32)),
        entry!(0x00b9_83d0, state::set_color_writes(u32, u32, u32, u32)),
        entry!(
            0x00b9_8280,
            state::set_clip_planes(u8, u8, u8, u8, u8, u8, u32)
        ),
        entry!(0x00b9_8320, state::set_depth_bias(u32, u32)),
        entry!(0x00b9_7e80, state::set_z_function(u32, u32)),
        entry!(0x00b9_7f20, state::set_alpha_function(u32, u32, u32)),
        entry!(0x00b9_7ff0, state::set_blend(u32, u32, u32)),
        entry!(0x00b9_7d90, state::set_state(u32, u32, u32)),
        entry!(0x00b9_8540, state::set_alpha_to_coverage(u8, u32)),
        entry!(0x00b9_84d0, state::set_cull_mode_of_renderer(u32, u32)),
        // The renderer's state cache.
        entry!(0x00e8_79b0, state::set_cull_mode(Ptr<_>, u32, u32)),
        entry!(
            0x00e8_8780,
            state::set_render_state(Ptr<_>, u32, u32, u32, u8)
        ),
        entry!(
            0x00e8_8930,
            state::set_stage_state(Ptr<_>, u32, u32, u32, u32)
        ),
        entry!(
            0x00e9_10a0,
            state::set_sampler_state(Ptr<_>, u32, u32, u32, u32)
        ),
        entry!(0x00e8_8a20, state::set_texture(Ptr<_>, u32, u32)),
        entry!(0x00e9_0e00, state::set_vertex_shader(Ptr<_>, u32, u8)),
        entry!(0x00e8_8870, state::set_pixel_shader(Ptr<_>, u32, u8)),
        entry!(0x00e9_0fc0, state::set_declaration(Ptr<_>, u32, u8)),
        entry!(0x00e8_79e0, state::set_alpha_test_of(Ptr<_>, u32)),
        entry!(0x00e8_8730, state::set_range(Ptr<_>, f32, f32)),
        entry!(0x00e8_8750, state::cull_side_set(Ptr<_>) -> bool),
        entry!(0x00e8_8690, state::set_vertex_blend(Ptr<_>, u32)),
        entry!(0x00e8_8ad0, state::set_byte_10f5(Ptr<_>, u8)),
        // The texture stage caches.
        entry!(
            0x00e8_9060,
            state::cached_stage_state(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(0x00e8_9250, state::apply_stage_states(Ptr<_>, u32) -> u32),
        entry!(0x00e8_92d0, state::apply_sampler_states(Ptr<_>, u32) -> u32),
        entry!(0x00e8_9410, state::apply_states(Ptr<_>, u32) -> u32),
        entry!(0x00e7_de90, state::set_address_modes(Ptr<_>, u32)),
        entry!(0x00e7_def0, state::set_filter_mode(Ptr<_>, u32)),
        // Geometry buffers and groups, constant maps.
        entry!(0x00e8_eeb0, state::has_streams(Ptr<_>) -> bool),
        entry!(
            0x00e8_8dc0,
            state::add_object_to_group(u32, u32, Ptr<_>, Ptr<_>, u8, u32, u32) -> bool
        ),
        entry!(0x00e8_6f40, state::array_set_at(Ptr<_>, u32, u32)),
        entry!(0x00e8_70c0, state::sort_entries_by_enabled(u32, Ptr<_>)),
        entry!(0x00e8_7200, state::sort_by_enabled(Ptr<_>)),
        entry!(
            0x00e8_26d0,
            constants::set_shader_constants(
                Ptr<_>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> bool
        ),
        // The batch renderer.
        entry!(0x00b9_8ae0, batch::first_list(Ptr<_>, u32, u32) -> bool),
        entry!(0x00b9_9730, batch::pop_active(Ptr<_>)),
        entry!(0x00b9_9900, batch::next_active(Ptr<_>, u32, u32) -> bool),
        entry!(
            0x00b9_a090,
            batch::next_group(Ptr<_>, u32, u32, u32) -> bool
        ),
        entry!(
            0x00b9_a120,
            batch::render_group(Ptr<_>, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00b9_94f0, batch::render_pass(Ptr<_>, u32, u32, u32, u32)),
        entry!(0x00b9_8e80, batch::render_standard(Ptr<_>, u32, u32, u32)),
        entry!(0x00b9_9110, batch::render_skinned(Ptr<_>, u32, u32, u32)),
        entry!(0x00b9_9390, batch::begin_pass(u32, u32)),
        entry!(0x00b9_88e0, batch::end_pass()),
        entry!(0x00b9_8b20, batch::compare_by_depth(u32, u32) -> i32),
        entry!(0x00b9_9a10, batch::sort_alphas(Ptr<_>, u32, u8)),
        entry!(0x00b9_9630, batch::sort_list(Ptr<_>, u32)),
        entry!(0x00b9_9840, batch::list_append(Ptr<_>, u32)),
        entry!(0x00b9_9890, batch::list_prepend(Ptr<_>, u32)),
        entry!(0x00b9_abc0, batch::add_pass(Ptr<_>, Ptr<_>, u32)),
        entry!(
            0x00b9_b3b0,
            batch::register_pass(Ptr<_>, Ptr<_>, u32, u32) -> u32
        ),
        entry!(
            0x00b9_b3d0,
            batch::register_alpha(Ptr<_>, Ptr<_>, u32) -> u32
        ),
        entry!(0x00b9_a490, batch::clear_holder(Ptr<_>)),
        entry!(0x00b9_9a50, batch::clear_group(Ptr<_>, u32)),
        entry!(0x00b9_9bc0, batch::clear_renderer(Ptr<_>, u32)),
        entry!(0x00b6_3e90, batch::release_spare(Ptr<_>) -> u32),
        entry!(0x00b9_9c90, batch::add_to_group(Ptr<_>, Ptr<_>, u32)),
        entry!(0x00b9_9770, batch::insert_active(Ptr<_>, u32, u32)),
        entry!(0x00b9_9a90, batch::group_prepend(Ptr<_>, u32, Ptr<_>)),
        entry!(0x00b9_9b00, batch::group_append(Ptr<_>, u32, Ptr<_>)),
        // The accumulator and the shaders' per-geometry set-ups.
        entry!(
            0x00b6_4020,
            accumulator::process_commands(Ptr<_>, Ptr<_>, u32, Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00b6_3f10,
            accumulator::register_object(Ptr<_>, Ptr<_>) -> bool
        ),
        entry!(0x00b6_5e80, accumulator::finish(Ptr<_>)),
        entry!(0x00b6_4f90, accumulator::draw_sorted(Ptr<_>)),
        entry!(0x00be_1ff0, accumulator::set_blend_of(u32, u32)),
        entry!(
            0x00b7_1a40,
            accumulator::make_matrix(u32, Ptr<_>, Ptr<_>, f32)
        ),
        entry!(
            0x00e6_fbb0,
            accumulator::set_world_transform(Ptr<_>, Ptr<_>, u8)
        ),
        entry!(
            0x00b7_c750,
            accumulator::set_world_view_constants(u32, u32, u32)
        ),
        entry!(0x00b7_c7b0, accumulator::set_light_direction(u32)),
        entry!(
            0x00b7_dab0,
            geometry::setup_geometry_constants(Ptr<_>, Ptr<_>)
        ),
        // The constant set-ups SetupGeometryConstants calls (plain Rust calls there, as in the exe).
        entry!(0x00b7_9050, geometry::vertex_entry_12(Ptr<_>, u32)),
        entry!(0x00b7_90d0, geometry::vertex_entry_15(Ptr<_>, Ptr<_>)),
        entry!(0x00b7_9100, geometry::vertex_entry_16(Ptr<_>, u32)),
        entry!(0x00b7_9180, geometry::vertex_entry_17(Ptr<_>, Ptr<_>)),
        entry!(
            0x00b7_91f0,
            geometry::vertex_entry_21(Ptr<_>, u32, Ptr<_>, Ptr<_>)
        ),
        entry!(0x00b7_9410, geometry::pixel_entry_2(Ptr<_>, u32, Ptr<_>)),
        entry!(
            0x00b7_95b0,
            geometry::toggles(Ptr<_>, u32, u32, Ptr<_>, u32, u32, Ptr<_>)
        ),
        entry!(0x00b7_96f0, geometry::pixel_entry_16(Ptr<_>, Ptr<_>)),
        entry!(0x00b7_9730, geometry::pixel_entry_19()),
        entry!(0x00b7_98c0, geometry::pixel_entry_20(Ptr<_>, Ptr<_>)),
        (0x00b7_8ef0, eye_pos_words as AbiFn),
        entry!(
            0x00b7_b930,
            geometry::shadow_proj(Ptr<_>, Ptr<_>, u32, Ptr<_>)
        ),
        entry!(
            0x00b7_b730,
            geometry::obj_to_cube(Ptr<_>, Ptr<_>, u32, u32, u32)
        ),
        entry!(
            0x00b7_be00,
            geometry::simple_shadow_clip_planes(Ptr<_>, u32)
        ),
        (0x00b7_8a90, lights_words as AbiFn),
        entry!(
            0x00b7_ba70,
            geometry::ambient_emittance(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, u32)
        ),
        // The shadow light shader's per-geometry textures and the stage set-ups it calls (plain Rust calls
        // there, as in the exe), and the per-light set-up of the light loop.
        entry!(
            0x00b7_d200,
            textures::setup_geometry_textures(Ptr<_>, Ptr<_>)
        ),
        entry!(0x00b7_c0a0, textures::stage_texture(Ptr<_>, u32, u32)),
        entry!(
            0x00b7_c0e0,
            textures::stage_second_texture(Ptr<_>, u32, u32)
        ),
        entry!(0x00b7_c120, textures::stage_light_texture(u32)),
        entry!(0x00b7_c190, textures::stage_shared_texture(u32)),
        entry!(0x00b7_c290, textures::stage_fourth_texture(u32, u32, u32)),
        entry!(0x00b7_c2c0, textures::stage_fifth_texture(Ptr<_>, u32, u32)),
        entry!(0x00b7_1b10, textures::stage_clamp(Ptr<_>, u32, u32)),
        entry!(0x00b7_0820, lighting::light_setup(u32, Ptr<_>, f32)),
        entry!(
            0x00c0_3230,
            accumulator::texture_by_index(Ptr<_>, u32) -> u32
        ),
        entry!(0x00c0_3010, accumulator::accumulate_light_color(Ptr<_>)),
        entry!(0x00c0_2d90, accumulator::set_tint(u32, Ptr<_>, u32, u32)),
        entry!(
            0x00ba_95e0,
            accumulator::check_create_pass_array(Ptr<_>, i32)
        ),
        entry!(0x00ba_8ab0, accumulator::set_alpha(Ptr<_>, f32)),
        entry!(0x00b5_ac20, accumulator::light_at(Ptr<_>, u32) -> u32),
        entry!(0x00b7_cfb0, accumulator::set_pair_textures(u32, u32)),
        entry!(0x00b7_c320, accumulator::restore_states(u32, u32)),
        // The frame's set-up: the rendering system's tasks and threads' stages, the shader manager's
        // accumulator, counters and field of view, the accumulator's lists.
        entry!(0x00ba_2f30, tasks::start_threads(Ptr)),
        entry!(0x00ba_2fa0, tasks::wait_threads(Ptr)),
        entry!(0x00ba_2d30, tasks::holder_slot_call(Ptr<_>) -> u32),
        entry!(0x00ba_2d40, tasks::semaphore_holder_new(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_2d70, tasks::semaphore_holder_destroy(Ptr<_>) -> u32),
        entry!(0x00ba_2d80, tasks::stop_threads(Ptr<_>)),
        entry!(0x00ba_3750, misc::set_borrowed_byte(Ptr<_>, u32)),
        entry!(0x00ba_3760, misc::set_word_at_c(Ptr<_>, u32)),
        entry!(0x00bb_7160, misc::shader_property_save_binary(Ptr<_>, u32)),
        entry!(
            0x00ba_6ce0,
            particle_property::set_geometry(Ptr<_>, u32) -> bool
        ),
        entry!(
            0x00ba_6cf0,
            particle_property::shift_birth_times(Ptr<_>, f32)
        ),
        // Image-space effects.
        entry!(0x00ba_a160, effects::effect_new(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_a0e0, effects::property_destroy(Ptr<_>)),
        entry!(0x00ba_a180, effects::effect_destroy(Ptr<_>)),
        entry!(0x00ba_a220, effects::effect_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00ba_a140, effects::property_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00ba_a240, effects::effect_setup(Ptr<_>, u32, u32)),
        (0x00ba_a210, forward_to_effect_0 as AbiFn),
        entry!(0x00ba_a330, effects::update_params(Ptr<_>, u32) -> bool),
        entry!(0x00ba_a3c0, effects::pass_each(Ptr<_>)),
        entry!(0x00ba_3b10, effects::set_one_input(Ptr<_>, u32, u32, u32)),
        entry!(
            0x00ba_3b50,
            effects::set_two_inputs(Ptr<_>, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3ba0,
            effects::set_three_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3c00,
            effects::set_four_inputs(Ptr<_>, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00ba_3c70,
            effects::set_effect_words(Ptr<_>, u32, u32, u32, u32)
        ),
        // The tall grass shader property.
        entry!(0x00ba_a630, tall_grass::tall_grass_get_rtti() -> Ptr<_>),
        entry!(
            0x00ba_a660,
            tall_grass::tall_grass_initialize(Ptr<_>) -> bool
        ),
        entry!(
            0x00ba_a640,
            tall_grass::tall_grass_set_fields(Ptr<_>, u32, u8)
        ),
        entry!(
            0x00ba_a700,
            tall_grass::tall_grass_pass_word(Ptr<_>, u32, u32, u32, Ptr<_>, u32, u32, u32) -> u32
        ),
        // The distant tree shader property.
        entry!(0x00bb_7200, distant_tree::get_rtti(Ptr<_>) -> u32),
        entry!(0x00bb_7210, distant_tree::create_clone(Ptr<_>, u32) -> u32),
        entry!(
            0x00bb_7290,
            distant_tree::fill_instance(Ptr<_>, u32, f32, f32, f32, f32, f32)
        ),
        entry!(0x00bb_7300, distant_tree::create_object() -> u32),
        entry!(
            0x00bb_7370,
            distant_tree::delete_object(Ptr<_>, u8) -> Ptr<_>
        ),
        entry!(
            0x00bb_73f0,
            distant_tree::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00bb_74e0, distant_tree::get_viewer_strings(Ptr<_>, u32)),
        // The HDR effect's update and the sky shader property's slots.
        entry!(0x00ba_e710, sky::is_equal(Ptr<_>, u32) -> u32),
        entry!(0x00ba_e720, sky::set_clamp_mode(Ptr<_>, u32)),
        entry!(0x00ba_e560, sky::hdr_update_params(Ptr<_>, u32) -> bool),
        entry!(0x00ba_e740, sky::post_link_object(Ptr<_>, u32)),
        entry!(0x00ba_e780, sky::setup_geometry(Ptr<_>, u32) -> bool),
        entry!(
            0x00ba_e7b0,
            sky::get_render_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        // The sky shader property's own methods.
        entry!(0x00ba_ea50, sky_property::load_binary(Ptr<_>, u32)),
        entry!(0x00ba_eb80, sky_property::construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00ba_ec70, sky_property::get_rtti(Ptr<_>) -> u32),
        entry!(0x00ba_ec90, sky_property::destroy(Ptr<_>)),
        entry!(0x00ba_ee40, sky_property::create_object() -> u32),
        entry!(
            0x00ba_eeb0,
            sky_property::delete_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(0x00ba_e980, sky_property::copy_members(Ptr<_>, u32, u32)),
        entry!(0x00ba_eb00, sky_property::save_binary(Ptr<_>, u32)),
        entry!(0x00ba_ec80, sky_property::set_clamp_mode(Ptr<_>, u32)),
        entry!(0x00ba_edc0, sky_property::create_clone(Ptr<_>, u32) -> u32),
        entry!(0x00ba_eee0, sky_property::get_viewer_strings(Ptr<_>, u32)),
        // The shader property's own slots (run_00bb04b0).
        entry!(0x00bb_0490, property::start_pass(Ptr<_>)),
        entry!(0x00bb_0540, property::record_c0(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0cf0, property::set_clamp_d3d(Ptr<_>, u32)),
        entry!(0x00bb_0d10, property::rtti(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0d20, property::get_word_94(Ptr<_>) -> u32),
        entry!(0x00bb_0d30, property::set_word_94(Ptr<_>, u32)),
        entry!(
            0x00bb_0d40,
            property::construct(Ptr<_>, u32, u32, u32, u32, u32, u32, u32) -> Ptr<_>
        ),
        entry!(0x00bb_0de0, property::destroy(Ptr<_>)),
        entry!(0x00bb_0e90, property::get_reference(Ptr<_>) -> u32),
        entry!(0x00bb_0ea0, property::delete_object(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00bb_0ed0, property::copy_into(Ptr<_>, u32, u32)),
        entry!(
            0x00bb_0fc0,
            property::rebuild_passes(Ptr<_>, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00bb_1080, property::create_clone(Ptr<_>, u32) -> u32),
        entry!(0x00bb_1160, property::get_viewer_strings(Ptr<_>, u32)),
        entry!(0x00bb_12e0, property::take_texture(Ptr<_>, u32) -> bool),
        entry!(0x00bb_0a80, property::create_constant_maps(Ptr<_>)),
        // The precipitation shader and two small shader slots (run_00bb04b0).
        entry!(0x00bb_04b0, bs_shader::shader_construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_0660, bs_shader::make_shader_1e() -> Ptr<_>),
        entry!(0x00bb_0550, bs_shader::shader_destroy(Ptr<_>)),
        entry!(0x00bb_09b0, bs_shader::shader_release(Ptr<_>) -> bool),
        entry!(0x00bb_0a50, bs_shader::shader_delete(Ptr<_>, u32) -> Ptr<_>),
        entry!(
            0x00bb_1390,
            bs_shader::set_global_floats(f32, f32, f32, f32)
        ),
        entry!(0x00bb_1a70, bs_shader::start_pass_384(Ptr<_>)),
        entry!(0x00bb_0770, bs_shader::precipitation_pass(Ptr<_>) -> bool),
        entry!(0x00bb_01c0, loaders::precipitation_vertex_shaders(Ptr<_>)),
        entry!(0x00bb_0360, loaders::precipitation_pixel_shaders(Ptr<_>)),
        entry!(0x00bb_13d0, loaders::leaf_shaders(Ptr<_>)),
        // The PP lighting property's derived class (run_00bb4520).
        entry!(0x00bb_44f0, pp_lighting::jump_68dc0(Ptr<_>, u32)),
        entry!(0x00bb_4500, pp_lighting::jump_667e0(Ptr<_>, u32) -> bool),
        entry!(0x00bb_4510, pp_lighting::post_link_object(Ptr<_>, u32)),
        entry!(0x00bb_4520, pp_lighting::construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_45b0, pp_lighting::destroy(Ptr<_>)),
        entry!(0x00bb_45c0, pp_lighting::rtti(Ptr<_>) -> Ptr<_>),
        entry!(0x00bb_45d0, pp_lighting::create_object() -> u32),
        entry!(0x00bb_5c90, pp_lighting::setup_passes(Ptr<_>, u32) -> u32),
        entry!(0x00bb_5fa0, pp_lighting::get_viewer_strings(Ptr<_>, u32)),
        entry!(
            0x00bb_4540,
            pp_lighting::construct_with_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00bb_4650,
            pp_lighting::delete_object(Ptr<_>, u32) -> Ptr<_>
        ),
        entry!(
            0x00bb_4680,
            pp_lighting::create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
        ),
        entry!(0x00bb_5dd0, pp_lighting::own_pass(Ptr<_>, u32) -> u32),
        entry!(
            0x00bb_5ff0,
            pp_lighting::setup_geometry(Ptr<_>, u32) -> bool
        ),
        // The shader manager's creators and the pass-on slots.
        entry!(0x00ba_58b0, creators::make_shader_18() -> Ptr<_>),
        entry!(0x00ba_8a00, creators::texture_set_create_object() -> u32),
        entry!(0x00ba_8a70, creators::link_object(Ptr<_>, u32)),
        entry!(
            0x00ba_8a80,
            creators::register_streamables(Ptr<_>, u32) -> u32
        ),
        entry!(
            0x00ba_8a90,
            creators::get_render_passes(
                Ptr<_>,
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
                Unread,
            ) -> u32
        ),
        entry!(0x00ba_8aa0, creators::copy_to(Ptr<_>, u32)),
        entry!(0x00ba_3030, tasks::task_destroy(Ptr)),
        entry!(0x00ba_30e0, tasks::task_new(Ptr) -> Ptr),
        entry!(0x00ba_30f0, tasks::set_thread_stage(Ptr, i32, u32)),
        entry!(0x00ba_3130, tasks::wait_thread_stage(Ptr, i32, i32)),
        entry!(
            0x00ba_3390,
            tasks::add_accum_task(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00b5_4ac0, tasks::set_accumulator(u32)),
        entry!(0x00b5_40d0, tasks::lower_counters()),
        entry!(0x00b5_4000, tasks::fov_ratio(f32)),
        entry!(0x00b6_5a90, tasks::append_item(u32, u32, u32, u32, u32) -> bool),
        entry!(0x00b6_30c0, tasks::clear_passes(Ptr)),
        entry!(0x00b6_3a90, tasks::group_items(Ptr) -> u32),
        entry!(0x00b6_3b60, tasks::clear_rooms(Ptr)),
        entry!(0x00b6_3680, tasks::occlusion_result(Ptr, u32, u32) -> u8),
        entry!(0x00b6_d3f0, shadow_maps::take_map(Ptr) -> u32),
        entry!(0x00b6_d4c0, shadow_maps::give_back_map(Ptr, u32)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The double-operand steps round once from the exact result where the `f64` holds it, to
    /// nearest, ties to even.
    #[test]
    fn double_steps_round_once() {
        assert_eq!(mul_d(3.0, 0.5), 1.5);
        assert_eq!(mul_d(1.0, 1.0 + 2f64.powi(-24)), 1.0);
        assert_eq!(mul_d(1.0, 1.0 + 3.0 * 2f64.powi(-24)), 1.0 + 2f32.powi(-22));
        // 3 (1 + 2^-24 + 2^-50) is 0.75 ulp above 3: one rounding gives 3 + 2^-22. Rounding the double
        // to a float first (1 + 2^-23) would give 3 + 1.5 ulp, then 3 + 2^-21.
        assert_eq!(
            mul_d(3.0, 1.0 + 2f64.powi(-24) + 2f64.powi(-50)),
            3.0 + 2f32.powi(-22)
        );
        assert_eq!(div_d(1.0, 3.0), 1.0 / 3.0);
        assert_eq!(div_d(3.0, 2.0), 1.5);
        assert_eq!(add_d(1.0, 0.5), 1.5);
        assert_eq!(add_d(1.0, 2f64.powi(-30)), 1.0);
        assert_eq!(sub_d(1.0, 0.25), 0.75);
        assert_eq!(sub_d(1.0, 2f64.powi(-30)), 1.0);
    }
}
