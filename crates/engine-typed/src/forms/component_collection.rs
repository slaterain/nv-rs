//! A form's component collection (`FormComponentCollection::pFCArray`, Xbox PDB: 38
//! `BaseFormComponent *` slots, a null slot meaning the form lacks that component): the four walks
//! `TESForm` makes over it, each a virtual call per present component.
//!
//! **Native.** Every call is through the component's vtable slot (the form classes override them).
//!
//! No floats.

use engine_core::{args, Engine};

/// The collection's slots (0x98 bytes).
const SLOTS: u32 = 0x26;
const SLOT_SIZE: u32 = 4;
/// `BaseFormComponent`'s vtable slots (Xbox PDB): `InitializeDataComponent`,
/// `ClearDataComponent`, `CopyComponent` and `CompareComponent`.
const SLOT_INITIALIZE: u32 = 0x0;
const SLOT_CLEAR: u32 = 0x4;
const SLOT_COPY: u32 = 0x8;
const SLOT_COMPARE: u32 = 0xc;

fn slot(e: &mut Engine, array: u32, index: u32) -> u32 {
    e.mem.u32(array.wrapping_add(index * SLOT_SIZE))
}

fn each_component(e: &mut Engine, this: u32, vslot: u32) {
    for index in 0..SLOTS {
        let component = slot(e, this, index);
        if component != 0 {
            e.vcall(component, vslot, &args![]);
        }
    }
}

// Typed from 0047c560
/// `InitializeDataComponent` of every present component, slot 0 first (`thiscall`, no stack word).
pub fn initialize_all(e: &mut Engine, this: u32) {
    each_component(e, this, SLOT_INITIALIZE);
}

// Typed from 0047c5b0
/// `ClearDataComponent` of every present component, slot 0 first (`thiscall`, no stack word).
pub fn clear_all(e: &mut Engine, this: u32) {
    each_component(e, this, SLOT_CLEAR);
}

// Typed from 0047c600
/// `CopyComponent` from `other`'s collection, for each slot where both hold a component
/// (`thiscall`, `RET 4`); a null `other` copies nothing.
pub fn copy_all(e: &mut Engine, this: u32, other: u32) {
    if other == 0 {
        return;
    }
    for index in 0..SLOTS {
        let mine = slot(e, this, index);
        if mine == 0 {
            continue;
        }
        let theirs = slot(e, other, index);
        if theirs != 0 {
            e.vcall(mine, SLOT_COPY, &args![theirs]);
        }
    }
}

// Typed from 0047c670
/// Whether the collection differs from `other`'s (`thiscall`, `RET 4`): a null `other` differs; else
/// the first slot whose component's `CompareComponent` with the other's (null included) answers
/// true, or where only the other holds one.
pub fn differs(e: &mut Engine, this: u32, other: u32) -> bool {
    if other == 0 {
        return true;
    }
    for index in 0..SLOTS {
        let mine = slot(e, this, index);
        if mine != 0 {
            let theirs = slot(e, other, index);
            if e.vcall(mine, SLOT_COMPARE, &args![theirs]).u8() != 0 {
                return true;
            }
        } else if slot(e, other, index) != 0 {
            return true;
        }
    }
    false
}
