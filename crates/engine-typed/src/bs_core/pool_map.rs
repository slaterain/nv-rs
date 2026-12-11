//! `BSCore/run_00aa4960` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! The memory pool for a block size, members of the thread-to-scrap-heap
//! map `BSMap<unsigned long, ScrapHeap*>` (vtable `010a25f8`; its base
//! `BSMapBase` `010a2618`; field and slot names from the Xbox PDB's
//! `BSMapBase`, whose seven slots the PC vtable has in the same places)
//! and `BSCoreMessage`'s constructor and destructor (vtable `010a2708`).

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `MemoryPool::pMemoryPoolsBySize` (Xbox PDB name, `memorypool.rs`): a
/// pool pointer per 4 bytes of block size.
const POOLS_BY_SIZE: u32 = 0x011f_67b8;
/// The table's entry for 0x240-byte blocks.
const POOL_0X240: u32 = 0x011f_69f8;
/// The `MemoryManager` singleton and its deallocation (`00aa4060`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// The map's vtables (RTTI `.?AV?$BSMap@IPAVScrapHeap@@@@` and
/// `.?AV?$BSMapBase@IPAVScrapHeap@@@@`) and its remove-all (`00ae91f0`).
const SCRAP_HEAP_MAP_VTABLE: u32 = 0x010a_25f8;
const SCRAP_HEAP_MAP_BASE_VTABLE: u32 = 0x010a_2618;
const MAP_REMOVE_ALL: u32 = 0x00ae_91f0;
/// `BSCoreMessage`'s vtable (RTTI `.?AVBSCoreMessage@@`).
const CORE_MESSAGE_VTABLE: u32 = 0x010a_2708;

/// The pool entry for `size` rounded up to `round` (a power of two), or 0
/// above 0x3fc bytes.
fn pool_for(e: &Engine, size: u32, round: u32) -> u32 {
    if size > 0x3fc {
        return 0;
    }
    let rounded = size.wrapping_add(round - 1) & !(round - 1);
    e.mem.u32(POOLS_BY_SIZE + (rounded >> 2) * 4)
}

// Typed from 00aa4960
/// The memory pool for blocks of `size` bytes (cdecl), or null: below
/// 0x12c the pool of the size rounded up to 16; below 0x200 that pool, or
/// else the one of the size rounded up to 32; below 0x240 the 0x240 pool;
/// none from 0x240 on.
pub fn fn_00aa4960(e: &mut Engine, size: u32) -> u32 {
    let mut pool = 0;
    if size < 0x12c {
        pool = pool_for(e, size, 0x10);
    } else if size < 0x200 {
        pool = pool_for(e, size, 0x10);
        if pool == 0 {
            pool = pool_for(e, size, 0x20);
        }
    } else if size < 0x240 {
        // `CMP 0x3fc, size; SBB; NOT; AND`: the entry, or 0 above 0x3fc.
        let mask = if 0x3fc < size { 0 } else { 0xffff_ffff };
        pool = mask & e.mem.u32(POOL_0X240);
    }
    if pool != 0 {
        pool
    } else {
        0
    }
}

// Typed from 00aa4a50
/// `BSMapBase<unsigned long, ScrapHeap*>::ClearValue` (slot `+0x10`): does
/// nothing to the value.
pub fn fn_00aa4a50(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00aa4a60
/// `BSMap<unsigned long, ScrapHeap*>::~BSMap`: removes every item
/// (`00ae91f0`) under the `BSMap` vtable, then, under the `BSMapBase`
/// vtable, gives the bucket table `m_ppkHashTable` (+8) back to the
/// `MemoryManager` when there is one.
// Translation incomplete: 00aa4a60 - the FS:[0] exception frame (runs the BSMapBase part if the remove-all throws) is not translated
pub fn fn_00aa4a60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_HEAP_MAP_VTABLE);
    e.call(MAP_REMOVE_ALL, &args![this]);
    e.mem.set_u32(this.addr(), SCRAP_HEAP_MAP_BASE_VTABLE);
    if e.mem.u32(this.addr() + 8) != 0 {
        let table = e.mem.u32(this.addr() + 8);
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, table]);
    }
}

// Typed from 00aa4b20
/// `BSMap<unsigned long, ScrapHeap*>::DeleteItem` (slot `+0x18`): clears
/// the item's `m_val` (+8) and gives the item back to the `MemoryManager`.
pub fn fn_00aa4b20(e: &mut Engine, _this: Ptr, item: Ptr) {
    e.mem.set_u32(item.addr() + 8, 0);
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, item]);
}

// Typed from 00aa4c60
/// `BSCoreMessage::BSCoreMessage` (the class by its vtable): installs the
/// vtable. Returns `this`.
pub fn bs_core_message_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), CORE_MESSAGE_VTABLE);
    this
}

// Typed from 00aa4c80
/// `BSCoreMessage::~BSCoreMessage` (the class by its vtable): restores
/// the vtable.
pub fn bs_core_message_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CORE_MESSAGE_VTABLE);
}

/// `BSCoreMessage`'s warning flags: a byte per warning type at `011f6370` (the Xbox PDB's
/// `BSCoreMessage::bWarningsDisabled`, `bool[24]`, by its shape; the address is not
/// confirmed against a name).
const WARNING_FLAGS: u32 = 0x011f_6370;
/// The object `00aa4ca0` and `00aa4ce0` hand themselves to (`011f6388`; written at
/// `00c3bd90`).
const HANDLER: u32 = 0x011f_6388;

// Typed from 00aa4ae0
/// Unnamed in the engine map: the `BSMapBase<unsigned long, ScrapHeap*>` destructor body
/// (`thiscall`, no stack words): the `BSMapBase` vtable (`010a2618`), then the bucket table
/// `m_ppkHashTable` (+8) given back to the `MemoryManager` when there is one.
pub fn fn_00aa4ae0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_HEAP_MAP_BASE_VTABLE);
    if e.mem.u32(this.addr() + 8) != 0 {
        let table = e.mem.u32(this.addr() + 8);
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, table]);
    }
}

// Typed from 00aa4b50
/// Unnamed in the engine map: slot 0 of the `BSMapBase` vtable (`010a2618`), its scalar
/// deleting destructor (`thiscall`, one word of flags): the inlined destructor body (as
/// `00aa4ae0`), then with flag bit 0 the object given back to the `MemoryManager`. Answers
/// `this`.
pub fn fn_00aa4b50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), SCRAP_HEAP_MAP_BASE_VTABLE);
    if e.mem.u32(this.addr() + 8) != 0 {
        let table = e.mem.u32(this.addr() + 8);
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, table]);
    }
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa4bb0
/// Unnamed in the engine map: slot 0 of the `BSMap<unsigned long, ScrapHeap*>` vtable
/// (`010a25f8`), its scalar deleting destructor (`thiscall`, one word of flags): the
/// destructor `00aa4a60`, then with flag bit 0 the object given back to the
/// `MemoryManager`. Answers `this`.
pub fn fn_00aa4bb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00aa_4a60, fn_00aa4a60(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa4be0
/// Unnamed in the engine map (cdecl, one word): the warning flag byte of `kind`
/// (`011f6370 + kind`), in `AL`; the rest of `EAX` keeps `kind`'s upper bytes (`MOV EAX,
/// kind; MOV AL, ..`).
pub fn fn_00aa4be0(e: &mut Engine, kind: u32) -> u32 {
    let flag = e.mem.u8(WARNING_FLAGS.wrapping_add(kind));
    (kind & 0xffff_ff00) | u32::from(flag)
}

// Typed from 00aa4bf0
/// Unnamed in the engine map (cdecl, two words): stores the low byte of `value` as the
/// warning flag of `kind` (`011f6370 + kind`). `EAX` is left holding `kind`.
pub fn fn_00aa4bf0(e: &mut Engine, kind: u32, value: u8) -> u32 {
    e.mem.set_u8(WARNING_FLAGS.wrapping_add(kind), value);
    kind
}

// Typed from 00aa4c10
/// Unnamed in the engine map (`thiscall`, one word; `this` not read): `00aa4be0(kind)`,
/// whose `EAX` it answers.
pub fn fn_00aa4c10(e: &mut Engine, _this: Ptr, kind: u32) -> u32 {
    typed_call!(FAMILY, 0x00aa_4be0, fn_00aa4be0(e, kind))
}

// Typed from 00aa4c40
/// Unnamed in the engine map (`thiscall`, one word; `this` not read): sets the warning flag
/// of `kind` (`00aa4bf0(kind, 1)`), whose `EAX` (`kind`) it answers.
pub fn fn_00aa4c40(e: &mut Engine, _this: Ptr, kind: u32) -> u32 {
    typed_call!(FAMILY, 0x00aa_4bf0, fn_00aa4bf0(e, kind, 1))
}

// Typed from 00aa4ca0
/// Unnamed in the engine map (no reference but its own call; `thiscall`, five words,
/// `RET 0x14`, `this` not read): when the object at `011f6388` is set, calls itself on that
/// object with the same five words (the fourth a float copied through `FLD`/`FSTP`, a
/// signalling NaN quieted). The global is read again by that call, so with an object set the
/// recursion does not end (as in the exe).
pub fn fn_00aa4ca0(
    e: &mut Engine,
    _this: Ptr,
    word_1: u32,
    word_2: u32,
    value: f32,
    word_4: u32,
    word_5: u32,
) {
    if e.mem.u32(HANDLER) != 0 {
        let handler = e.mem.u32(HANDLER);
        let value = f32::from_bits(x87_quiet_bits(value.to_bits()));
        typed_call!(
            FAMILY,
            0x00aa_4ca0,
            fn_00aa4ca0(e, Ptr::new(handler), word_1, word_2, value, word_4, word_5)
        );
    }
}

// Typed from 00aa4ce0
/// Unnamed in the engine map (no reference but its own call; `thiscall`, no stack words,
/// `this` not read): when the object at `011f6388` is set, calls itself on that object; the
/// global is read again by that call, so with an object set the recursion does not end (as
/// in the exe).
pub fn fn_00aa4ce0(e: &mut Engine, _this: Ptr) {
    if e.mem.u32(HANDLER) != 0 {
        let handler = e.mem.u32(HANDLER);
        typed_call!(FAMILY, 0x00aa_4ce0, fn_00aa4ce0(e, Ptr::new(handler)));
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_4ae0, fn_00aa4ae0(Ptr)),
        entry!(0x00aa_4b50, fn_00aa4b50(Ptr, u32)-> Ptr),
        entry!(0x00aa_4bb0, fn_00aa4bb0(Ptr, u32)-> Ptr),
        entry!(0x00aa_4be0, fn_00aa4be0(u32)-> u32),
        entry!(0x00aa_4bf0, fn_00aa4bf0(u32, u8)-> u32),
        entry!(0x00aa_4c10, fn_00aa4c10(Ptr, u32)-> u32),
        entry!(0x00aa_4c40, fn_00aa4c40(Ptr, u32)-> u32),
        entry!(0x00aa_4ca0, fn_00aa4ca0(Ptr, u32, u32, f32, u32, u32)),
        entry!(0x00aa_4ce0, fn_00aa4ce0(Ptr)),
        entry!(0x00aa_4960, fn_00aa4960(u32)-> u32),
        entry!(0x00aa_4a50, fn_00aa4a50(Ptr, u32)),
        entry!(0x00aa_4a60, fn_00aa4a60(Ptr)),
        entry!(0x00aa_4b20, fn_00aa4b20(Ptr, Ptr)),
        entry!(0x00aa_4c60, bs_core_message_construct(Ptr)-> Ptr),
        entry!(0x00aa_4c80, bs_core_message_destruct(Ptr)),
    ]
}
