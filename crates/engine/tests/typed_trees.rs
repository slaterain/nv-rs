//! The differential tests of the tree nodes, tree models and tree manager
//! (`engine_typed::scene::{tree_node, tree_collision, tree_contacts, tree_art, tree_model,
//! tree_geometry, tree_init, tree_manager, tree_wind}`) and of the loaded area's walls (`engine_typed::havok::area_bound`)
//! against their translations.
//!
//! Every stand-in writes its words to the log, which the comparison reads as memory, and the
//! allocators fill their blocks with [`DIRTY`].

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::{
    ai, ai_queries, animation, collision, crt, dispatch, draw, draw_f, extra_data, facegen, forms,
    game_update, havok, lockfree, magic, multibound, pathing, save, scene, scripts, speedtree,
};

#[path = "typed_trees/area_bound.rs"]
mod area_bound;
#[path = "typed_trees/art.rs"]
mod art;
#[path = "typed_trees/contacts.rs"]
mod contacts;
#[path = "typed_trees/create.rs"]
mod create;
#[path = "typed_trees/geometry.rs"]
mod geometry;
#[path = "typed_trees/init.rs"]
mod init;
#[path = "typed_trees/leaves.rs"]
mod leaves;
#[path = "typed_trees/manager.rs"]
mod manager;
#[path = "typed_trees/model.rs"]
mod model;
#[path = "typed_trees/node.rs"]
mod node;
#[path = "typed_trees/speed_tree.rs"]
mod speed_tree;
#[path = "typed_trees/wind.rs"]
mod wind;

#[path = "speedtree/crt_fixture.rs"]
mod crt_fixture;
#[path = "speedtree/invalid_parameter_fixture.rs"]
mod invalid_parameter_fixture;
#[path = "speedtree/parse_error.rs"]
mod parse_error;
#[path = "speedtree/printf_fixture.rs"]
mod printf_fixture;
#[path = "speedtree/rt_fixture.rs"]
mod rt_fixture;

/// What the stand-ins were called with: a count, then (tag, word) pairs.
const LOG: u32 = 0x0300_0000;
const LOG_SIZE: u32 = 0x8000;
/// The byte that fills a block the game has not written.
const DIRTY: u8 = 0x6b;
const MAX_CALLS: usize = 20_000;
const FLOAT_SWEEP: usize = 64;

/// What the crt family's `sprintf_s` (`00406d00`) reads, so it runs as it is on both sides: a
/// thread block in the C locale (`__lookuptable` and `__lookuptable_s` with it), the invalid
/// parameter handler for a null or short buffer (it returns), and each of `formats` at its address.
fn crt_printf(e: &mut Engine, formats: &[(u32, &[u8])]) {
    let thread = e.mem.alloc(0x214);
    rt_fixture::thread_data(e, thread);
    printf_fixture::install_printf(e, thread);
    invalid_parameter_fixture::install_invalid_parameter(e, |_, _| Ret::default());
    for &(at, text) in formats {
        e.map(at, text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
    }
}

fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    assert!(8 * n + 12 <= LOG_SIZE, "the stand-ins' log is full");
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// Registers a stand-in at `at` that logs its first `WORDS` words under its address, then does
/// `answer`.
fn stand_in(
    e: &mut Engine,
    at: u32,
    words: usize,
    answer: impl Fn(&mut Engine, &[u32]) -> Ret + Send + Sync + 'static,
) {
    e.register_double(at, move |e, a| {
        for &word in &a[..words] {
            log(e, at, word);
        }
        answer(e, a)
    });
}

/// `size` bytes of [`DIRTY`].
fn dirty(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![DIRTY; size as usize]);
    at
}

/// The log, the pages of globals and constants the trees use, the interlocked counters and the
/// allocators.
fn world(e: &mut Engine) {
    e.map(LOG, LOG_SIZE);
    for page in [0x011d_5000, 0x011f_9000, 0x0120_2000] {
        e.map(page, 0x1000);
    }
    for (at, step) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        stand_in(e, at, 1, move |e, a| {
            let count = e.mem.u32(a[0]).wrapping_add(step);
            e.mem.set_u32(a[0], count);
            count.into_ret()
        });
    }
    // `MemoryManager::Allocate` and `Deallocate` (`operator new` and `delete` are native), and the
    // Gamebryo allocator behind `00aa13e0` and `00aa1460` (native in the CRT family): the reference
    // at `011f6080`, through a word to an allocator whose vtable's +4 allocates (thiscall: after the
    // allocator, the first word points at the size) and +8 frees (block, 3, size).
    stand_in(e, 0x00aa_3e40, 2, |e, a| dirty(e, a[1]).into_ret());
    stand_in(e, 0x00aa_4060, 2, |_, _| Ret::default());
    const NI_FREE: u32 = 0x00ff_e104;
    e.map(0x011f_6000, 0x1000);
    let vtable = e.mem.alloc(0xc);
    e.mem.set_u32(vtable + 4, NI_ALLOCATE);
    e.mem.set_u32(vtable + 8, NI_FREE);
    let allocator = e.mem.alloc(4);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(0x011f_6080, holder);
    ni_allocate(e, |e, size| dirty(e, size).into_ret());
    e.register_double(NI_FREE, |e, a| {
        for &word in &a[1..4] {
            log(e, NI_FREE, word);
        }
        Ret::default()
    });
}

/// The Gamebryo allocator's allocate slot, which `00aa13e0` calls.
const NI_ALLOCATE: u32 = 0x00ff_e100;

/// Answers the Gamebryo allocator's allocate (behind `00aa13e0`) from the size, logged.
fn ni_allocate(e: &mut Engine, answer: impl Fn(&mut Engine, u32) -> Ret + Send + Sync + 'static) {
    e.register_double(NI_ALLOCATE, move |e, a| {
        let size = e.mem.u32(a[1]);
        log(e, NI_ALLOCATE, size);
        answer(e, size)
    });
}

/// A counted object with `count` references whose `DeleteThis` (slot 1) logs it.
fn counted(e: &mut Engine, count: u32) -> u32 {
    const DELETE_THIS: u32 = 0x00ff_5000;
    stand_in(e, DELETE_THIS, 1, |_, _| Ret::default());
    let vtable = e.mem.alloc(8);
    e.mem.set_u32(vtable + 4, DELETE_THIS);
    let object = dirty(e, 0x10);
    e.mem.set_u32(object, vtable);
    e.mem.set_u32(object + 4, count);
    object
}

/// The crt functions the tests with [`Trees::trees_crt_by_address`] reach with `typed_call!`,
/// which run as their translations there. Those tests reach `asin` (`00ec9610`), a crt member,
/// with `e.call`: its translation reaches its x87 body's helpers both plainly and by address, so
/// they name no crt family and have [`asin_stand_in`], as `typed_dispatch`'s tree tests do.
const CRT_BY_ADDRESS: &[u32] = &[
    0x0040_1000,
    0x0040_1460,
    0x0040_3d30,
    0x0040_6d30,
    0x0040_6d50,
    0x00ec_44d0,
    0x00ec_5fce,
    0x00ec_6130,
    0x00ec_62c0,
    0x00ec_6cde,
    0x00ec_75b1,
    0x00ec_9760,
];

/// `asin` as plain `f64` maths of its double, logged, for [`Trees::trees_crt_by_address`].
fn asin_stand_in(e: &mut Engine) {
    stand_in(e, 0x00ec_9610, 2, |_, a| {
        let x = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        Ret {
            st0: x.asin(),
            ..Ret::default()
        }
    });
}

trait Trees {
    /// The families the trees' code reaches.
    fn trees(self) -> Diff;
    /// [`Trees::trees`] without the crt family, for the tests that reach `asin`: the crt calls go by
    /// address.
    fn trees_crt_by_address(self) -> Diff;
    /// What `add` sets, for the settings several tests share.
    fn with(self, add: impl FnOnce(Diff) -> Diff) -> Diff;
}

impl Trees for Diff {
    fn trees(self) -> Diff {
        tree_families(self.family(&crt::CRT))
    }

    fn trees_crt_by_address(self) -> Diff {
        tree_families(self).goes_by_address(CRT_BY_ADDRESS)
    }

    fn with(self, add: impl FnOnce(Diff) -> Diff) -> Diff {
        add(self)
    }
}

/// The families of [`Trees::trees`] but the crt family.
fn tree_families(d: Diff) -> Diff {
    d.family(&scene::SCENE)
        .family(&speedtree::SPEEDTREE)
        .family(&havok::HAVOK)
        .family(&dispatch::DISPATCH)
        .family(&animation::ANIMATION)
        .family(&game_update::GAME_UPDATE)
        .family(&collision::COLLISION)
        .family(&multibound::MULTIBOUND)
        .family(&extra_data::EXTRA_DATA)
        .family(&forms::FORMS)
        .family(&facegen::FACEGEN)
        .family(&magic::MAGIC)
        .family(&draw_f::DRAW_F)
        .family(&leaf::LEAVES)
        // The cast inside `NiDynamicCast`. (`atan2`'s translation calls its dispatcher, `00ed60eb`, by
        // address, so it needs no listing.)
        .translation_calls_plainly(&[0x0065_3290])
        // A reference's scale, the cell references' (typed_cell_refs.rs).
        .goes_by_address(&[0x0056_7400])
        // The geometry data's flag byte setters (`cell_refs`) and the vector copy (`lockfree`).
        .goes_by_address(&[0x0044_10d0, 0x0044_10f0, 0x0044_d600])
        .max_calls(MAX_CALLS)
}
