//! The render family (speed batch, family 10, stage 1): the render path's functions the crowded street
//! calls by address most often that the shader family left out, picked by calls through dispatch a
//! frame in a profiled street run (the frame-breakdown agent's crowded view, every family on), each
//! with the callers and callees whose calls then become Rust calls:
//!
//! - [`stage`]: binding a texture stage (`NiD3DTextureStage`'s apply, its texture, transform and
//!   sampler set-up through the render state cache) and the texture manager's query of a texture
//!   with the texture data getters it reaches through vtables;
//! - [`pass`]: the current pass's stage binding and the shadow light shader's plain geometry pass;
//! - [`passes`]: the lighting property's render passes (`GetRenderPasses`) and the small getters it
//!   calls;
//! - [`stream`]: preparing a draw's shader and streams with the geometry packing it calls;
//! - [`draw`]: the renderer's packed-geometry draw (the Direct3D draw calls) with its skinned test;
//! - [`texture_palette`]: the texture palette's maps, its lookups, `SetTexture`, the purge and the
//!   removals (its two overridable members stay translations);
//! - [`buffer_2d`]: `Ni2DBuffer`'s members.
//!
//! A call the exe makes through a vtable or a function pointer stays one, except where the typed
//! caller finds the slot holding a typed function ([`crate::slot_target`]): then it is a
//! `typed_call!`, a Rust call while that family is on, the same call by address otherwise.
//!
//! Stage 1: the objects stay in guest memory where the game made them and are read through their
//! [`layout`]. Each function stays registered at its exe address.
//!
//! **Threads.** The census (`t3/threads.tsv`) has these on the main thread and, about one call in
//! 4,000, the loading thread: [`Threads::Both`]. The render passes' floats (the camera
//! distance and the faded alpha) use the exact x87 helpers, the same under either control word.

use engine_core::ptr::Ptr;
use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn};

pub mod buffer_2d;
pub mod draw;
pub mod layout;
pub mod pass;
pub mod passes;
pub mod stage;
pub mod stream;
pub mod texture_palette;

/// This family's bit: what each `typed_call!` of it names.
pub const FAMILY: FamilyId = FamilyId::new(10);

/// `NV_TYPED=render`. Past its gate (2026-11-09: the crowded street A/B against main's default),
/// so on with no switch; `NV_TYPED=render:off` turns it off.
pub static RENDER: Family = Family {
    name: "render",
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
        // The texture stage.
        entry!(0x00e7_eb00, stage::bind(Ptr<_>, u8) -> bool),
        entry!(0x00e7_ea00, stage::apply(Ptr<_>)),
        entry!(0x00e7_e940, stage::send_transform(Ptr<_>)),
        entry!(0x00e7_dc90, stage::send_sampler_commands(Ptr, u32)),
        // The texture manager's query and the texture data getters.
        entry!(0x00e9_0b10, stage::texture_data(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00e6_8800, stage::d3d_texture(u32) -> u32),
        entry!(0x00e6_8810, stage::this_word(u32) -> u32),
        entry!(0x00e6_87f0, stage::levels(u32) -> u32),
        // The pass.
        entry!(0x00be_2170, pass::bind_pass_stages()),
        entry!(0x00b7_dde0, pass::geometry_pass(Ptr, Ptr)),
        entry!(0x00b6_71c0, pass::clamp_mode(u32) -> u32),
        // The lighting property's render passes and their getters.
        entry!(0x00b6_7be0, passes::render_passes(u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00b4_f5c0, passes::shader_accumulator() -> u32),
        entry!(0x004a_2020, passes::has_flag(u32, u32) -> bool),
        entry!(0x005b_b9b0, passes::camera_position(u32, u32) -> u32),
        entry!(0x00b6_6760, passes::lowered_pass_number(u32) -> u32),
        // The geometry packing and streams.
        entry!(0x00e8_12f0, stream::prepare_streams(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00e7_1fe0, stream::pack_geometry_buffer(Ptr, u32, u32, u32, u32, u8) -> bool),
        // The packed-geometry draw.
        entry!(0x00e7_4840, draw::draw_packed(Ptr, Ptr)),
        entry!(0x00e7_2c20, draw::is_skinned(Ptr, Ptr, u32) -> bool),
        entry!(0x00e8_0580, draw::pass_is_set(u32) -> u32),
        // The texture palette.
        entry!(0x00a6_14d0, texture_palette::keys_match(u32, u32) -> bool),
        entry!(0x00a6_1530, texture_palette::key_to_hash_index(u32) -> u32),
        entry!(0x00a6_1590, texture_palette::tex_map_new(Ptr) -> Ptr),
        entry!(0x00a6_15c0, texture_palette::entry_map_clear(Ptr<_>)),
        entry!(0x00a6_1610, texture_palette::entry_map_add(Ptr<_>, u32, u32)),
        entry!(0x00a6_1670, texture_palette::entry_map_remove(Ptr<_>, u32) -> u32),
        entry!(0x00a6_16e0, texture_palette::iterator_begin(Ptr<_>) -> bool),
        entry!(0x00a6_1750, texture_palette::size_class(u32) -> u32),
        entry!(0x00a6_17c0, texture_palette::find_or_add(Ptr<_>, u32) -> u32),
        entry!(0x00a6_1920, texture_palette::bucket_find(Ptr<_>, u32, u32, u32) -> bool),
        entry!(0x00a6_19b0, texture_palette::iterator_next(Ptr<_>, Ptr<_>, u32) -> bool),
        entry!(0x00a6_1ad0, texture_palette::create()),
        entry!(0x00a6_1b90, texture_palette::get_texture_by_path(u32, u32) -> bool),
        entry!(0x00a6_1c50, texture_palette::set_texture(u32, u32)),
        entry!(0x00a6_1cd0, texture_palette::purge_unused_textures()),
        entry!(0x00a6_1e60, texture_palette::get_item_for(u32) -> u32),
        entry!(0x00a6_1ec0, texture_palette::tex_map_clear(Ptr<_>)),
        entry!(0x00a6_1f30, texture_palette::remove_texture(u32) -> bool),
        entry!(0x00a6_1fb0, texture_palette::remove_texture_by_path(u32) -> bool),
        // `Ni2DBuffer`.
        entry!(0x00a8_8a50, buffer_2d::is_equal(Ptr<_>, Ptr) -> bool),
        entry!(0x00a8_f0a0, buffer_2d::fast_copy(Ptr<_>, Ptr<_>, u32, u32, u32) -> bool),
        entry!(0x00a8_f0f0, buffer_2d::copy(Ptr<_>, Ptr<_>, u32, u32, u32) -> bool),
        entry!(0x00a8_f140, buffer_2d::set_renderer_data(Ptr<_>, Ptr)),
        entry!(0x00a8_f190, buffer_2d::construct(Ptr<_>) -> Ptr<_>),
        entry!(0x00a8_f1b0, buffer_2d::get_rtti() -> Ptr),
        entry!(0x00a8_f1c0, buffer_2d::destructor(Ptr<_>)),
        entry!(0x00a8_f200, buffer_2d::create_renderer_data(Ptr<_>, u32, u32) -> bool),
        entry!(0x00a8_f260, buffer_2d::create(u32, u32) -> Ptr<_>),
        entry!(0x00a8_f2c0, buffer_2d::create_with_data(u32, u32, Ptr) -> Ptr<_>),
        entry!(0x00a8_f330, buffer_2d::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>),
        entry!(0x00a8_f380, buffer_2d::get_viewer_strings(Ptr, Ptr)),
    ]
}
