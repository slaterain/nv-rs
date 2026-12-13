//! `BGSSaveLoadChangesMap` (`fallout_misc/bgssaveloadchangesmap.rs`): the changed-form map a
//! save walks - its destructor chain, the record it stores per form, and the pointer-map base it
//! derives from.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. Integer and pointer work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `00438af0`: empties a hash map (`thiscall` on the map).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `00401030` (`cdecl`, one word): the game's `operator delete`.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `00401000` (`cdecl`: size): the game's `operator new`.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00aa1070` (`cdecl`: byte count): the map allocator.
const ALLOCATE: u32 = 0x00aa_1070;
/// `00aa10f0` (`cdecl`: the block): its free.
const FREE: u32 = 0x00aa_10f0;
/// `00403d30` (`memset`: destination, value, count).
const MEMSET: u32 = 0x0040_3d30;
/// `004b9ba0` (`thiscall`): a map's first position.
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
/// `006b7f20` (`thiscall`, `RET 0xc`: position, key out, value out): a map's next.
const MAP_NEXT: u32 = 0x006b_7f20;
/// `009a4250` (`thiscall`, `RET 4`): a map's value for a key, null when absent.
const MAP_VALUE: u32 = 0x009a_4250;
/// `008c71b0` (`thiscall`, `RET 4`): constructs the word at the first address from the second.
const WORD_CONSTRUCT: u32 = 0x008c_71b0;
/// `004280f0` (`thiscall`, `RET 4`): the flag test of a change record.
const FLAGS_TEST: u32 = 0x0042_80f0;
/// `00702220` (`thiscall`): destroys an unloaded-form-buffer member.
const UNLOADED_BUFFER_DESTRUCT: u32 = 0x0070_2220;
/// `00405430` (`thiscall`, `RET 4`): a map's removal of a key.
const MAP_REMOVE_AT: u32 = 0x0040_5430;
/// `00844700` (`thiscall`, `RET 8`: key, value): a map's `SetAt`.
const MAP_SET_AT: u32 = 0x0084_4700;
/// `0044dee0` (`thiscall`): constructs one embedded member.
const MEMBER_CONSTRUCT: u32 = 0x0044_dee0;
/// `00537e90` (`thiscall`, `RET 4`): stores a value in a change record's flags.
const STORE_FLAGS: u32 = 0x0053_7e90;
/// `00562210` (`thiscall`, `RET 4`): removes flags from a change record.
const REMOVE_FLAGS: u32 = 0x0056_2210;
/// `00469860` (`thiscall`, `RET 4`): whether a form id is a created form's.
const IS_CREATED_ID: u32 = 0x0046_9860;

// Typed from 00845580
/// `BGSSaveLoadChangesMap::_scalar_deleting_destructor_` (Xbox PDB): the destructor `008455b0`,
/// then `operator delete` on `this` when bit 0 of `flags` is set. Answers `this`.
pub fn changes_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_008455b0(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008455b0
/// Changes-map destructor; the decompiler's MFC name is a false library match. Installs its
/// vtable, deletes the records and destroys the base map.
pub fn fn_008455b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_ed68);
    fn_00845610(e, this);
    fn_00845c00(e, this);
}

// Typed from 00845610
/// Delete each nonnull change record before clearing the map's nodes.
pub fn fn_00845610(e: &mut Engine, this: Ptr) {
    e.with_stack(12, |e, temporary| {
        let cursor = e.call(MAP_FIRST_POSITION, &args![this]).u32();
        e.mem.set_u32(temporary.addr(), cursor);
        while e.mem.u32(temporary.addr()) != 0 {
            e.mem.set_u32(temporary.addr() + 4, 0);
            e.mem.set_u32(temporary.addr() + 8, 0);
            e.call(
                MAP_NEXT,
                &args![this, temporary, temporary.addr() + 4, temporary.addr() + 8],
            );
            let record = e.mem.u32(temporary.addr() + 8);
            if record != 0 {
                fn_00845690(e, Ptr::new(record), 1);
            }
        }
    });
    e.call(MAP_REMOVE_ALL, &args![this]);
}

// Typed from 00845690
/// Delete the eight-byte change record, optionally releasing its storage.
pub fn fn_00845690(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_008456c0(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 008456c0
/// Destroy `BGSFormChanges::UnloadedFormBuffer` (Xbox PDB).
pub fn fn_008456c0(e: &mut Engine, this: Ptr) {
    e.call(
        UNLOADED_BUFFER_DESTRUCT,
        &args![this.addr().wrapping_add(4)],
    );
}

// Typed from 008456e0
/// Copy the record's change flags into the caller-provided result word.
pub fn fn_008456e0(e: &mut Engine, this: Ptr, result: Ptr, key: u32) -> Ptr {
    let record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        e.call(WORD_CONSTRUCT, &args![result, 0u32]);
    } else {
        let value = e.mem.u32(record);
        e.mem.set_u32(result.addr(), value);
    }
    result
}

// Typed from 00845720
/// Test the supplied flags against a found change record; returns AL.
pub fn fn_00845720(e: &mut Engine, this: Ptr, key: u32, flags: u32) -> u8 {
    let record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        return 0;
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        e.call(FLAGS_TEST, &args![record, value]).u32() as u8
    })
}

// Typed from 00845760
/// Copy the record's unloaded-buffer word into the explicit result.
pub fn fn_00845760(e: &mut Engine, this: Ptr, result: Ptr, key: u32) -> Ptr {
    let record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        e.call(WORD_CONSTRUCT, &args![result, 0u32]);
    } else {
        let value = e.mem.u32(record.wrapping_add(4));
        e.mem.set_u32(result.addr(), value);
    }
    result
}

/// Allocates an eight-byte change record (`00401000`, then `00845880`), and enters it in the map
/// under `key` (`00844700`).
fn new_change_record(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let allocation = e.call(OPERATOR_NEW, &args![8u32]).u32();
    let record = if allocation == 0 {
        0
    } else {
        e.call(0x0084_5880, &args![allocation]).u32()
    };
    e.call(MAP_SET_AT, &args![this, key, record]);
    record
}

// Typed from 008458b0
/// Replace a record's flags, creating a record when absent.
pub fn fn_008458b0(e: &mut Engine, this: Ptr, key: u32, flags: u32) {
    let mut record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        record = new_change_record(e, this, key);
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        e.call(STORE_FLAGS, &args![record, value]);
    });
}

// Typed from 00845960
/// Replace the flags and unloaded-buffer word, creating a record when absent.
pub fn fn_00845960(e: &mut Engine, this: Ptr, key: u32, flags: u32, buffer: u32) {
    let mut record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        record = new_change_record(e, this, key);
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), flags);
        let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
        e.call(STORE_FLAGS, &args![record, value]);
    });
    e.mem.set_u32(record.wrapping_add(4), buffer);
}

// Typed from 00845880
/// Construct the two embedded words of `BGSFormChanges` (Xbox PDB).
pub fn fn_00845880(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(MEMBER_CONSTRUCT, &args![this]);
    e.call(MEMBER_CONSTRUCT, &args![this.addr().wrapping_add(4)]);
    this
}

// Typed from 00845a20
/// `BGSSaveLoadChangesMap::RemoveChanges` (Xbox PDB): deletes the record when present and removes
/// its key, answering whether it was there.
pub fn remove_changes(e: &mut Engine, this: Ptr, key: u32) -> bool {
    let record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record == 0 {
        return false;
    }
    fn_00845690(e, Ptr::new(record), 1);
    e.call(MAP_REMOVE_AT, &args![this, key]);
    true
}

// Typed from 00845a80
/// Remove selected flags, retaining a record while other flags or the manager require it.
pub fn fn_00845a80(e: &mut Engine, this: Ptr, key: u32, flags: u32) -> bool {
    let record = e.call(MAP_VALUE, &args![this, key]).u32();
    if record != 0
        && typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, record.wrapping_add(4))
        ) == 0
    {
        e.with_stack(4, |e, argument| {
            e.mem.set_u32(argument.addr(), flags);
            let value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, argument));
            e.call(REMOVE_FLAGS, &args![record, value]);
        });
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, record)) != 0 {
            return false;
        }
        let manager = e.mem.u32(0x011c_3f2c);
        if e.call(IS_CREATED_ID, &args![manager, key]).bool() {
            return false;
        }
        fn_00845690(e, Ptr::new(record), 1);
        e.call(MAP_REMOVE_AT, &args![this, key]);
    }
    true
}

// Typed from 00845b30
/// Construct the pointer-map specialization and install its vtable.
pub fn fn_00845b30(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    fn_00845b90(e, this, buckets);
    e.mem.set_u32(this.addr(), 0x0107_ed88);
    this
}

// Typed from 00845b60
/// `NiTPointerMap<unsigned int, BGSFormChanges*>::_scalar_deleting_destructor_` (Xbox PDB).
pub fn pointer_map_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_00845c00(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 00845b90
/// Initialize the map base and zero the freshly allocated bucket array.
pub fn fn_00845b90(e: &mut Engine, this: Ptr, buckets: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, 0x0107_eda8);
    e.mem.set_u32(t.wrapping_add(4), buckets);
    e.mem.set_u32(t.wrapping_add(0xc), 0);
    let size = e.mem.u32(t.wrapping_add(4)).wrapping_shl(2);
    let table = e.call(ALLOCATE, &args![size]).u32();
    e.mem.set_u32(t.wrapping_add(8), table);
    let size = e.mem.u32(t.wrapping_add(4)).wrapping_shl(2);
    let table = e.mem.u32(t.wrapping_add(8));
    e.call(MEMSET, &args![table, 0u32, size]);
    this
}

// Typed from 00845c00
/// Pointer-map destructor, including both normal-path clear calls.
pub fn fn_00845c00(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_ed88);
    e.call(MAP_REMOVE_ALL, &args![this]);
    fn_00845c60(e, this);
}

// Typed from 00845c60
/// Map-base destruction: clear nodes, then release the current bucket array.
pub fn fn_00845c60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0107_eda8);
    e.call(MAP_REMOVE_ALL, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(FREE, &args![table]);
}

// Typed from 00845c90
/// `NiTMapBase<NiTPointerAllocator<unsigned int>, unsigned int, BGSFormChanges*>::_scalar_deleting_destructor_`
/// (Xbox PDB): the base destructor, then `operator delete` on `this` when bit 0 of `flags` is set.
pub fn map_base_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    fn_00845c60(e, this);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
