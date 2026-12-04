//! The placement-new thunk of `fallout shared/pathfinding/run_006e6da0`: the pathing code's
//! `operator new(size, where)` is this cdecl function of two words, and it answers the second.

use engine_core::Engine;

// Typed from 006e6da0
/// `operator new(size, where)` (placement new): answers `where`; `size` is never read.
pub fn placement_new(_e: &mut Engine, _size: u32, at: u32) -> u32 {
    at
}
