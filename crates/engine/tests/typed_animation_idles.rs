//! The differential tests of the animation family's idle functions (`engine_typed::animation`'s
//! `sequence_map`, `idle`, `idle_save`, `special`, `clear`, `save_game`, `bs_group` and `buffers`)
//! against their translations.
//!
//! The idles share one world: the `BSSimpleList` node pool their lists draw nodes from (the free
//! list at `011c5f58` behind the spin lock `011c5f80`, its import calls stood in and its free
//! nodes prefilled, so a test that stays within them never grows the pool), the bucket arrays'
//! allocator (`00aa1070` and `00aa10f0`, stood in with fresh dirty blocks) and the memory
//! manager's free (`00aa4060`, a no-op; its getter `00401020` the typed `operator delete` does in
//! place). The maps' vtables are copied from the executable's (`0101ded0`, `0101def0`), so the
//! hash (`0049c4c0`, the key mod the bucket count), the key compare (`00691e50`), the no-op clear
//! (`004534f0`), the node allocator (`00486a90`, the pool's `AddHead`) and the node free
//! (`00666050`, back to the pool) run as themselves on both sides — and the map functions the
//! family owns (`0049c4e0`'s `SetValue`) run translated on one side and native on the other.
//!
//! What stands in beyond the world: the work the functions hand on, listed by each module below.
//! Floats compare bit for bit.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::leaf;
use engine_typed::animation;
use engine_typed::{crt, dispatch, draw_f};

// The list node pool: the free list's head and the spin lock's word, and the imports the lock
// makes.
pub const POOL_FREE: u32 = 0x011c_5f58;
pub const POOL_LOCK: u32 = 0x011c_5f80;
pub const GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
pub const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
/// The dirty word the stand-ins fill fresh blocks with.
pub const DIRTY: u32 = 0x5a5a_5a5a;
/// The bucket arrays' allocator and release.
pub const ARRAY_ALLOC: u32 = 0x00aa_1070;
pub const ARRAY_FREE: u32 = 0x00aa_10f0;
/// The memory manager's allocate and free (`operator new` and `operator delete` free through
/// them; the getter `00401020` runs as itself, and the typed side does it in place).
pub const ALLOCATE: u32 = 0x00aa_3e40;
pub const DEALLOCATE: u32 = 0x00aa_4060;
pub const MEMORY_MANAGER_GETTER: u32 = 0x0040_1020;
/// The log the stand-ins write (a count, then `(tag, word)` pairs), for the saves' output.
pub const LOG: u32 = 0x0300_0000;

pub fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

pub fn words(e: &mut Engine, at: u32, w: &[u32]) {
    for (i, v) in (0u32..).zip(w) {
        e.mem.set_u32(at + 4 * i, *v);
    }
}

pub fn block(e: &mut Engine, size: u32, w: &[u32]) -> u32 {
    let a = e.mem.alloc(size.max(4 * w.len() as u32));
    words(e, a, w);
    a
}

/// A block of `size` bytes filled with the dirty word.
pub fn dirty(e: &mut Engine, size: u32) -> u32 {
    let a = e.mem.alloc(size.max(4));
    for at in (0..size.max(4)).step_by(4) {
        e.mem.set_u32(a + at, DIRTY);
    }
    a
}

/// A string in guest memory.
pub fn text(e: &mut Engine, s: &str) -> u32 {
    let a = e.mem.alloc(s.len() as u32 + 4);
    for (i, b) in (0u32..).zip(s.bytes()) {
        e.mem.set_u8(a + i, b);
    }
    e.mem.set_u8(a + s.len() as u32, 0);
    a
}

pub fn log(e: &mut Engine, tag: u32, word: u32) {
    let n = e.mem.u32(LOG);
    e.mem.set_u32(LOG + 4 + 8 * n, tag);
    e.mem.set_u32(LOG + 8 + 8 * n, word);
    e.mem.set_u32(LOG, n + 1);
}

/// The pool's free nodes (`count` of them, each the next one's address and two dirty words) and
/// the lock's imports.
pub fn pool(e: &mut Engine, count: u32) {
    let mut free = 0;
    for _ in 0..count {
        free = block(e, 0xc, &[free, DIRTY, DIRTY]);
    }
    e.mem.set_u32(POOL_FREE, free);
    e.register(GET_CURRENT_THREAD_ID, |_, _| ret(0x11));
    e.register(INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
}

/// The pages and stand-ins the idle functions' world has: the log, the pool's page, the bucket
/// arrays' allocator and the memory manager's free.
pub fn world(e: &mut Engine) {
    e.map(LOG, 0x4000);
    e.map(0x011c_5000, 0x1000);
    pool(e, 12);
    e.register(ARRAY_ALLOC, |e, a| ret(dirty(e, a[0])));
    e.register(ARRAY_FREE, |_, _| ret(0));
    e.register(ALLOCATE, |e, a| ret(dirty(e, a[1].clamp(4, 0x400))));
    e.register(DEALLOCATE, |_, _| ret(0));
}

/// What every test adds: the families the idle functions reach and the stand-ins' addresses.
pub trait Common {
    fn common(self) -> Diff;
}

impl Common for Diff {
    fn common(self) -> Diff {
        self.family(&animation::ANIMATION)
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&draw_f::DRAW_F)
            .family(&leaf::LEAVES)
            // The getter `operator delete` frees through, which the typed one does in place, and
            // the list step `0057cbe0`, which the dispatch family's find walks in place.
            .ignore_calls(&[MEMORY_MANAGER_GETTER, 0x0057_cbe0])
    }
}

// The map the animation keeps its sequences in (`pAnimSequenceMap`).
#[path = "typed_animation_idles/sequence_map.rs"]
mod sequence_map;
