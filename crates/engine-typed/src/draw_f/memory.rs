//! `operator delete` and the getter of the `MemoryManager` singleton it frees through, which the typed
//! families and the translations call by address for every block they free.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `MemoryManager` singleton (`011f6238`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager::Deallocate` (`00aa4060`, `thiscall`, the block; Xbox PDB): the platform layer's heap
/// in its place, and overridable (the heap replacer), so always called by address.
const DEALLOCATE: u32 = 0x00aa_4060;

// Typed from 00401020
/// `cdecl()`: answers the `MemoryManager` singleton's address; reads nothing.
pub fn memory_manager(_e: &mut Engine) -> Ptr {
    Ptr::new(MEMORY_MANAGER)
}

// Typed from 00401030
/// `operator delete` (`cdecl(block)`): the manager from [`memory_manager`], then its `Deallocate` with
/// the block, null included (the deallocation decides what a null block does).
pub fn operator_delete(e: &mut Engine, block: Ptr) {
    let manager: Ptr = typed_call!(FAMILY, 0x0040_1020, memory_manager(e));
    e.call(DEALLOCATE, &args![manager, block]);
}
