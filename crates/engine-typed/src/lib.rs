//! Typed families of the 64-bit migration that live above the core (ADR-0014, docs/ENGINE_CRATE.md,
//! "Typed code"). A family here is registered over the translations by engine-core's seam: this
//! crate's [`units::funcs`] hands the family to [`engine_core::typed::provide`], and
//! `Engine::new` registers it after every translation when `NV_TYPED` has it on.
//!
//! The first family is [`lockfree`]: the game's lock-free hash maps, their iterators and the
//! per-thread interfaces they keep. Stage 1 of the plan: the objects stay where the game made them
//! in guest memory, and the code that reads them is typed.
//!
//! Each class is declared once, with [`image!`]: the marker type and its fields for
//! [`Engine::get`](engine_core::Engine::get) and [`Engine::set`](engine_core::Engine::set), and a
//! `#[repr(C)]` image of the guest bytes whose field offsets and size are checked at compile time.

// Type-aware where the repository's text rule against `as` from a float can only read words. It
// also stops `u32 as u8` and `f64 as f32`: those go through a named helper with a local `allow`.
#![deny(clippy::cast_possible_truncation)]

pub mod ai;
pub mod ai_queries;
pub mod anim_keys;
pub mod animation;
pub mod archives;
pub mod audio;
pub mod bs_audio;
pub mod bs_core;
pub mod cell_refs;
pub mod collision;
pub mod crt;
pub mod culling;
pub mod dispatch;
pub mod distant_terrain;
pub mod door_lock;
pub mod draw;
pub mod draw_f;
pub mod env;
pub mod extra_data;
pub mod facegen;
pub mod forms;
pub mod game_update;
pub mod garbage;
pub mod geometry;
pub mod havok;
pub mod hud;
pub mod interface;
pub mod io_tasks;
pub mod lights;
pub mod lockfree;
pub mod magic;
#[path = "main/mod.rs"]
pub mod main_unit;
pub mod misc;
pub mod misc_arrays;
pub mod multibound;
pub(crate) mod native;
pub mod navmesh_edges;
pub mod nimain;
pub mod particles;
pub mod pathing;
pub mod process;
pub mod render;
pub mod save;
pub mod scene;
pub mod scene_node;
pub mod script_lines;
pub mod scripts;
pub mod setup;
pub mod shader;
pub mod sky;
pub mod speedtree;
pub mod task_queue;

/// The function a virtual call on `this` through vtable `slot` reaches: the word in that slot of
/// `this`'s vtable, read as `Engine::vcall` reads both words (an unmapped object or vtable stops here
/// as it would there). Typed code compares it with the typed function the game's classes hold in
/// the slot and makes that call a `typed_call!`, a Rust call while the callee's family is direct and
/// a call at the same address, with the same words, otherwise; any other target goes through
/// `Engine::vcall` as before. The target decides, so a class whose slot holds something else is
/// called as the exe calls it.
#[inline(always)]
pub(crate) fn slot_target(e: &engine_core::Engine, this: u32, slot: u32) -> u32 {
    let vtable = e.mem.u32(this);
    e.mem.u32(vtable.wrapping_add(slot))
}

/// Declares a class of the game once: a marker type with its PC size and fields at their PC offsets
/// (as [`engine_core::layout!`] does), and beside it a `#[repr(C)]` struct of the same bytes, whose
/// field offsets and size are asserted at compile time against the offsets written here. A field
/// whose type isn't its bytes (an embedded struct, `Inline<T>`) names its bytes after `=`.
///
/// The image is the guest form of the class: what the bytes are, field by field, with no gap left
/// unnamed. It isn't read through; typed code reads guest memory through the fields. It is what a
/// later stage moves to host memory, once nothing untyped reads the fields.
#[macro_export]
macro_rules! image {
    (@bytes $ty:ty) => { $ty };
    (@bytes $ty:ty = $bytes:ty) => { $bytes };
    ($(
        $(#[$m:meta])*
        $vis:vis struct $name:ident / $image:ident : $size:literal {
            $( $(#[$fm:meta])* $off:literal $field:ident : $ty:ty $(= $bytes:ty)? ),* $(,)?
        }
    )*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy)]
        $vis struct $name;
        impl ::engine_core::ptr::Layout for $name {
            const SIZE: u32 = $size;
        }
        #[allow(non_upper_case_globals)]
        impl $name {
            $( $(#[$fm])* pub const $field: ::engine_core::ptr::Field<$name, $ty> =
                ::engine_core::ptr::Field::new($off); )*
        }
        #[doc = concat!("The guest bytes of [`", stringify!($name), "`], field by field.")]
        #[repr(C)]
        #[allow(non_snake_case, dead_code)]
        $vis struct $image {
            $( $field: $crate::image!(@bytes $ty $(= $bytes)?), )*
        }
        const _: () = {
            $( assert!(::core::mem::offset_of!($image, $field) == $off); )*
            assert!(::core::mem::size_of::<$image>() == $size);
        };
    )*};
}

/// This crate's families, in the order [`units::funcs`] provides them: the one list the engine and
/// its tests read (a family left out here is never registered; the repository hygiene test
/// `every_declared_family_is_provided` finds a `pub static .. : Family` of any crate that no list
/// or `provide` call names).
pub static FAMILIES: [&engine_core::typed::Family; 51] = [
    &crate::lockfree::LOCKFREE,
    &crate::culling::CULLING,
    &crate::pathing::PATHING,
    &crate::shader::SHADER,
    &crate::crt::CRT,
    &crate::dispatch::DISPATCH,
    &crate::render::RENDER,
    &crate::draw::DRAW,
    &crate::scene::SCENE,
    &crate::particles::PARTICLES,
    &crate::collision::COLLISION,
    &crate::multibound::MULTIBOUND,
    &crate::geometry::GEOMETRY,
    &crate::animation::ANIMATION,
    &crate::draw_f::DRAW_F,
    &crate::anim_keys::ANIM_KEYS,
    &crate::process::PROCESS,
    &crate::lights::LIGHTS,
    &crate::scripts::SCRIPTS,
    &crate::hud::HUD,
    &crate::interface::INTERFACE,
    &crate::script_lines::SCRIPT_LINES,
    &crate::facegen::FACEGEN,
    &crate::save::SAVE,
    &crate::setup::SETUP,
    &crate::archives::ARCHIVES,
    &crate::ai_queries::AI_QUERIES,
    &crate::cell_refs::CELL_REFS,
    &crate::navmesh_edges::NAVMESH_EDGES,
    &crate::ai::AI,
    &crate::forms::FORMS,
    &crate::extra_data::EXTRA_DATA,
    &crate::scene_node::SCENE_NODE,
    &crate::game_update::GAME_UPDATE,
    &crate::havok::HAVOK,
    &crate::speedtree::SPEEDTREE,
    &crate::magic::MAGIC,
    &crate::distant_terrain::DISTANT_TERRAIN,
    &crate::task_queue::TASK_QUEUE,
    &crate::misc_arrays::MISC_ARRAYS,
    &crate::garbage::GARBAGE,
    &crate::audio::AUDIO,
    &crate::main_unit::MAIN,
    &crate::env::ENV,
    &crate::nimain::NIMAIN,
    &crate::misc::MISC,
    &crate::door_lock::DOOR_LOCK,
    &crate::sky::SKY,
    &crate::bs_audio::BS_AUDIO,
    &crate::io_tasks::IO_TASKS,
    &crate::bs_core::BS_CORE,
];

/// This crate's part in `Engine::new`, as the `engine` facade takes each engine crate's: it
/// registers nothing at an address itself, and hands its families to the core's seam, which
/// registers the ones `NV_TYPED` has on after every translation.
pub mod units {
    pub fn funcs(_out: &mut Vec<(u32, engine_core::AbiFn)>) {
        for family in crate::FAMILIES {
            engine_core::typed::provide(family);
        }
        engine_core::units::crt::fdiv::install(&crate::crt::fdiv::NATIVE);
        crate::render::stream::note_head_check();
    }
}

// This crate's unit tests: `Engine::new()` registers the core's functions and provides the family.
#[cfg(test)]
engine_core::assemble!(units::funcs);

#[cfg(test)]
mod tests {
    use engine_core::typed::{parse_switch, Family, Mode};

    /// This crate's families, in the order `units::funcs` provides them.
    fn families() -> [&'static Family; 51] {
        crate::FAMILIES
    }

    /// Which of this crate's families are past their gate, and so on with no switch: all of them, the first
    /// six since their speed gate together (2026-11-08), render since its own (2026-11-09), draw, scene,
    /// particles, collision and multibound since their recorded-run gates (2026-11-10), animation, draw_f and
    /// anim_keys on their tests and reviews (2026-11-11: no comparison runs for native code), process and
    /// lights on their own (2026-11-13), geometry since its recorded-run gate (2026-11-16), facegen and
    /// hud on their tests and reviews (2026-11-21), setup on its tests (2026-11-21), archives on its tests
    /// (2026-11-23), ai_queries, cell_refs and navmesh_edges on their tests (2026-11-25), interface, ai,
    /// forms, extra_data and scene_node on their tests (2026-11-25), game_update on its tests
    /// (2026-11-28), havok on its tests (2026-11-30), speedtree on its tests (2026-12-01),
    /// magic on its tests (2026-12-05), distant_terrain on its tests (2026-12-06), task_queue and
    /// misc_arrays on their tests (2026-12-06),
    /// audio on its tests (2026-12-07), main on its tests (2026-12-07), env on its tests
    /// (2026-12-08);
    /// `NV_TYPED=off` or `<family>:off` turns one off.
    #[test]
    fn families_past_their_gate_are_on_by_default() {
        let families = families();
        let past: Vec<&str> = families
            .iter()
            .filter(|f| f.past_gate)
            .map(|f| f.name)
            .collect();
        assert_eq!(
            past,
            [
                "lockfree",
                "culling",
                "pathing",
                "shader",
                "crt",
                "dispatch",
                "render",
                "draw",
                "scene",
                "particles",
                "collision",
                "multibound",
                "geometry",
                "animation",
                "draw_f",
                "anim_keys",
                "process",
                "lights",
                "scripts",
                "hud",
                "interface",
                "script_lines",
                "facegen",
                "save",
                "setup",
                "archives",
                "ai_queries",
                "cell_refs",
                "navmesh_edges",
                "ai",
                "forms",
                "extra_data",
                "scene_node",
                "game_update",
                "havok",
                "speedtree",
                "magic",
                "distant_terrain",
                "task_queue",
                "misc_arrays",
                "garbage",
                "audio",
                "main",
                "env",
                "nimain",
                "misc",
                "door_lock",
                "sky",
                "bs_audio",
                "io_tasks",
                "bs_core"
            ]
        );
        let defaults = parse_switch(None, &families).unwrap();
        for (f, m) in families.iter().zip(&defaults) {
            assert_eq!(*m == Mode::On, f.past_gate, "{}", f.name);
        }
        let off = parse_switch(Some("off"), &families).unwrap();
        assert!(off.iter().all(|m| *m == Mode::Off));
        let one_off = parse_switch(Some("shader:off"), &families).unwrap();
        assert_eq!(one_off[3], Mode::Off);
        assert!(one_off.iter().filter(|m| **m == Mode::On).count() == 50);
        // `NV_TYPED=geometry:off` still turns the geometry family (index 12) off, and only it.
        let geometry_off = parse_switch(Some("geometry:off"), &families).unwrap();
        assert_eq!(geometry_off[12], Mode::Off);
        assert!(geometry_off.iter().filter(|m| **m == Mode::On).count() == 50);
    }

    /// No two of this crate's families (with the core's) hold the same address, past their gate or not:
    /// two that are on together stop `typed::apply` ("in typed family .. and another family that is
    /// on"), and a family off by default is still turned on by `NV_TYPED` beside the others.
    #[test]
    fn no_two_families_share_an_address() {
        let mut seen = std::collections::BTreeMap::new();
        let all = families()
            .into_iter()
            .chain(engine_core::typed::FAMILIES.iter().copied());
        for f in all {
            for (addr, _) in (f.funcs)() {
                if let Some(other) = seen.insert(addr, f.name) {
                    panic!("{addr:08x} is in both {other} and {}", f.name);
                }
            }
        }
    }

    /// With no switch, `Engine::new` registers every function of each family past its gate, and its
    /// calls between typed functions go direct. Not the default, so not checked: a test process started with
    /// `NV_TYPED` set (the differential runs) or as a run compared with the original's record
    /// (`typed::COMPARED_RUN_VARIABLES`, every family off). A diagnostic the shell has on at start (a
    /// profile, a block check, a census, the touch record) keeps every call by address: the functions
    /// are registered, and only that is checked.
    #[test]
    fn engine_new_has_them_on_with_no_switch() {
        let set = |name: &str| std::env::var_os(name).is_some();
        if set("NV_TYPED")
            || engine_core::typed::COMPARED_RUN_VARIABLES
                .iter()
                .any(|n| set(n))
        {
            return;
        }
        let diagnosing = [
            "NV_PROFILE",
            "NV_BLOCK_CHECK",
            "NV_CENSUS",
            "NV_RACE_CENSUS",
            "NV_TOUCH",
        ]
        .iter()
        .any(|n| set(n));
        let e = engine_core::Engine::new();
        for f in families().into_iter().filter(|f| f.past_gate) {
            for (addr, _) in (f.funcs)() {
                assert!(e.is_registered(addr), "{} at {addr:08x}", f.name);
                if !diagnosing {
                    assert!(e.typed_direct(f.id, addr), "{} at {addr:08x}", f.name);
                }
            }
        }
    }
}
