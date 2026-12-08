//! `NiBlendInterpolator`: the base of the blend interpolators, its item array and its streams.
//!
//! Fields as the code reads them (Xbox PDB): the flags (+0xc, bit 0 manager controlled, bit 1 only
//! the highest weight, bit 2 weights out of date), the array size (+0xd), the interpolator count
//! (+0xe), the single index (+0xf), both priorities (+0x10, +0x11), the item array (+0x14), the
//! single interpolator (+0x18), the weight threshold (+0x1c), the single time (+0x20), the three
//! cached sums (+0x24, +0x28, +0x2c); an item (0x18 bytes): its interpolator (+0), weight (+4),
//! normalized weight (+8), priority (+0xc), ease spinner (+0x10), update time (+0x14).
//!
//! These functions copy floats through the x87 (`FLD`/`FSTP`, which quiets a signalling NaN) and
//! compare them as the x87 does; they do no float arithmetic, so they are the same code on both
//! kinds of thread and use [`x87_quiet_bits`] where the exe moves a float through the x87. The
//! item array is the compiler's `new[]`/`delete[]` over the memory manager, and the interpolator
//! pointers are reference counted (`+4`, freed by vtable slot `+4`).

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::sync_direct::{interlocked_decrement, interlocked_increment};
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiBlendInterpolator::ms_RTTI` (the class's `NiRTTI` record).
const NI_BLEND_INTERPOLATOR_RTTI: u32 = 0x011f_36fc;
/// `NiBlendInterpolator`'s vtable (written by its constructor and destructor).
const NI_BLEND_INTERPOLATOR_VTABLE: u32 = 0x0109_697c;
/// `NiInterpolator::NiInterpolator` (`00a56ff0`, `thiscall`) and the `NiInterpolator` destructor
/// body (`00a57010`, reached by a tail jump).
const NI_INTERPOLATOR_CONSTRUCTOR: u32 = 0x00a5_6ff0;
const NI_INTERPOLATOR_DESTRUCTOR: u32 = 0x00a5_7010;
/// `NiObject::ProcessClone` (`00a5d430`, `RET 4`).
const NI_OBJECT_PROCESS_CLONE: u32 = 0x00a5_d430;
/// The clone map lookup (`00a53c30`, `thiscall (map, key, &value)`, answers whether the key was
/// found).
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// `NiBlendInterpolator::InterpArrayItem::LoadBinary` (`00a377b0`, `thiscall (item, stream)`).
const ITEM_LOAD_BINARY: u32 = 0x00a3_77b0;
/// `NiStream::ResolveLinkID` (`00a64620`, `thiscall`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// The memory manager's allocate and free (`00aa3e40`, `00aa4060`, `thiscall` on the manager at
/// `011f6238`, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
/// The compiler's vector constructor iterator (`00401050`, `stdcall (array, element size, count,
/// constructor)`).
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
/// `NiBlendInterpolator::InterpArrayItem`'s constructor (`00a370a0`) and assignment (`00a371f0`).
const ITEM_CONSTRUCTOR: u32 = 0x00a3_70a0;
const ITEM_ASSIGNMENT: u32 = 0x00a3_71f0;
/// `NiBlendInterpolator::ReallocateArrays` (vtable slot `+0xE8`).
const SLOT_REALLOCATE_ARRAYS: u32 = 0xe8;
/// `NiInterpolator::INVALID_FLOAT` (Xbox PDB static; `-FLT_MAX`).
const INVALID_FLOAT: u32 = 0x0109_696c;
/// `NiBlendInterpolator::ms_ucArrayGrowBy` (Xbox PDB static, a byte).
const ARRAY_GROW_BY: u32 = 0x011a_83ff;

/// `m_uFlags` (Xbox PDB) +0xC and its bits: 1 manager controlled, 2 only the highest weight, 4
/// weights out of date.
const FLAGS: u32 = 0xc;
const MANAGER_CONTROLLED: u8 = 1;
const ONLY_USE_HIGHEST_WEIGHT: u8 = 2;
const COMPUTE_NORMALIZED_WEIGHTS: u8 = 4;
/// `m_ucArraySize`, `m_ucInterpCount`, `m_ucSingleIdx` (Xbox PDB).
const ARRAY_SIZE: u32 = 0xd;
const INTERP_COUNT: u32 = 0xe;
const SINGLE_INDEX: u32 = 0xf;
/// `m_cHighPriority`, `m_cNextHighPriority` (Xbox PDB).
const HIGH_PRIORITY: u32 = 0x10;
const NEXT_HIGH_PRIORITY: u32 = 0x11;
/// `m_pkInterpArray`, `m_pkSingleInterpolator` (Xbox PDB).
const INTERP_ARRAY: u32 = 0x14;
const SINGLE_INTERPOLATOR: u32 = 0x18;
/// `m_fWeightThreshold`, `m_fSingleTime`, `m_fHighSumOfWeights`, `m_fNextHighSumOfWeights`,
/// `m_fHighEaseSpinner` (Xbox PDB).
const WEIGHT_THRESHOLD: u32 = 0x1c;
const SINGLE_TIME: u32 = 0x20;
const HIGH_SUM_OF_WEIGHTS: u32 = 0x24;
const NEXT_HIGH_SUM_OF_WEIGHTS: u32 = 0x28;
const HIGH_EASE_SPINNER: u32 = 0x2c;

/// `NiBlendInterpolator::InterpArrayItem` (Xbox PDB), 0x18 bytes:
/// `m_spInterpolator` +0, `m_fWeight` +4, `m_fNormalizedWeight` +8, `m_cPriority` +0xC,
/// `m_fEaseSpinner` +0x10, `m_fUpdateTime` +0x14.
const ITEM_SIZE: u32 = 0x18;
const ITEM_WEIGHT: u32 = 0x4;
const ITEM_NORMALIZED_WEIGHT: u32 = 0x8;
const ITEM_PRIORITY: u32 = 0xc;
const ITEM_EASE_SPINNER: u32 = 0x10;
const ITEM_UPDATE_TIME: u32 = 0x14;

/// `NiStream::m_uiNifFileVersion` (Xbox PDB) +0xD8, `m_pkIstr` +0x24C and `m_pkOstr` +0x250.
const STREAM_FILE_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
/// The file versions `LoadBinary` tells apart.
const VERSION_SINGLE_LINK: u32 = 0x0a01_006c;
const VERSION_BYTE_COUNTS: u32 = 0x0a01_006e;
const VERSION_FLAGS_FIRST: u32 = 0x0a01_0070;

/// `NiInterpolator`'s virtual slots (Xbox PDB order, the offsets the PC code uses): `IsEqual`
/// +0x5C, `RegisterStreamables` +0x54, `GetViewerStrings` +0x60, `Collapse` +0xBC,
/// `GuaranteeTimeRange` +0xC4.
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
/// `NiStream`'s `SaveLinkID` slot (+0x30, one word: the object).
const STREAM_SLOT_SAVE_LINK_ID: u32 = 0x30;

/// The address of item `index` of the interpolator's array.
fn item(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem
        .u32(this.addr().wrapping_add(INTERP_ARRAY))
        .wrapping_add(index.wrapping_mul(ITEM_SIZE))
}

fn byte(e: &Engine, this: Ptr, offset: u32) -> u8 {
    e.mem.u8(this.addr().wrapping_add(offset))
}

fn set_byte(e: &mut Engine, this: Ptr, offset: u32, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(offset), value);
}

/// `FLD dword` / `FSTP dword` of the float at `from` into `to`.
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// `FLD INVALID_FLOAT` / `FSTP` into `to`.
fn store_invalid(e: &mut Engine, to: u32) {
    copy_float(e, INVALID_FLOAT, to);
}

/// The compiler's smart-pointer assignment of a reference-counted object (count at `+4`, virtual
/// slot `+4` frees it) to the pointer at `slot`: nothing when `new` is already there; otherwise the
/// old object is released (freed through its vtable slot `+4` when its count reaches 0), `new` is
/// stored and `new` is counted.
fn assign_ref_counted(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 && interlocked_decrement(e, old.wrapping_add(4)) == 0 {
        e.vcall(old, 4, &args![]);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        interlocked_increment(e, new.wrapping_add(4));
    }
}

/// The compiler's `new InterpArrayItem[count]`: `count * 0x18 + 4` bytes (all ones on overflow) from
/// the memory manager, the count in the first word and every item constructed (`00a370a0`) by the
/// vector constructor iterator. The array (after the count), or 0 when the allocation failed.
fn new_item_array(e: &mut Engine, count: u32) -> u32 {
    // The exe's `new[]`: the count times the item size plus the count word, all ones on overflow.
    let size = count.saturating_mul(ITEM_SIZE).saturating_add(4);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let array = block.wrapping_add(4);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![array, ITEM_SIZE, count, ITEM_CONSTRUCTOR],
    );
    array
}

/// The compiler's `delete[]` of an item array (non-null): each item's interpolator released, last
/// first (`InterlockedDecrement` of its count at +4; vtable slot +4 when it reaches 0), for as many
/// items as the count word says while the count minus one is not negative; then the block freed
/// through the memory manager.
fn delete_item_array(e: &mut Engine, array: u32) {
    let block = array.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut remaining = count.wrapping_sub(1) as i32;
    let mut at = array.wrapping_add(count.wrapping_mul(ITEM_SIZE));
    while remaining >= 0 {
        at = at.wrapping_sub(ITEM_SIZE);
        let interpolator = e.mem.u32(at);
        if interpolator != 0 && interlocked_decrement(e, interpolator.wrapping_add(4)) == 0 {
            e.vcall(interpolator, 4, &args![]);
        }
        remaining -= 1;
    }
    e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00a370a0
/// `NiBlendInterpolator::InterpArrayItem`'s constructor (no Ghidra function; the vector constructor
/// iterator's callback): clears `m_spInterpolator` and answers `this`.
pub fn interp_array_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 00a371f0
/// `NiBlendInterpolator::InterpArrayItem`'s assignment from `other`: the reference-counted
/// interpolator (released and counted as a smart pointer), then the weight, normalized weight,
/// priority, ease spinner and update time (each float through the x87). Answers `this`.
pub fn interp_array_item_assign(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let interpolator = e.mem.u32(other.addr());
    assign_ref_counted(e, this.addr(), interpolator);
    let (to, from) = (this.addr(), other.addr());
    copy_float(e, from + ITEM_WEIGHT, to + ITEM_WEIGHT);
    copy_float(
        e,
        from + ITEM_NORMALIZED_WEIGHT,
        to + ITEM_NORMALIZED_WEIGHT,
    );
    let priority = e.mem.u8(from + ITEM_PRIORITY);
    e.mem.set_u8(to + ITEM_PRIORITY, priority);
    copy_float(e, from + ITEM_EASE_SPINNER, to + ITEM_EASE_SPINNER);
    copy_float(e, from + ITEM_UPDATE_TIME, to + ITEM_UPDATE_TIME);
    this
}

// Typed from 00a370b0
/// `NiBlendInterpolator::NiBlendInterpolator` (Xbox PDB): the `NiInterpolator` constructor, then
/// the weight threshold, the four cached sums and times `INVALID_FLOAT`, both priorities `0x80`,
/// the class's vtable, the array size, no interpolators (count 0, single index `0xFF`, no array, no
/// single interpolator), the manager-controlled flag (`flags = manager_controlled != 0`), and with
/// a non-zero size a new item array of that size. Answers `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    manager_controlled: u8,
    weight_threshold: f32,
    array_size: u8,
) -> Ptr {
    e.call(NI_INTERPOLATOR_CONSTRUCTOR, &args![this]);
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.mem.set_u32(
        at(WEIGHT_THRESHOLD),
        x87_quiet_bits(weight_threshold.to_bits()),
    );
    store_invalid(e, at(SINGLE_TIME));
    store_invalid(e, at(HIGH_SUM_OF_WEIGHTS));
    set_byte(e, this, HIGH_PRIORITY, 0x80);
    set_byte(e, this, NEXT_HIGH_PRIORITY, 0x80);
    store_invalid(e, at(NEXT_HIGH_SUM_OF_WEIGHTS));
    e.mem.set_u32(this.addr(), NI_BLEND_INTERPOLATOR_VTABLE);
    store_invalid(e, at(HIGH_EASE_SPINNER));
    set_byte(e, this, ARRAY_SIZE, array_size);
    set_byte(e, this, INTERP_COUNT, 0);
    set_byte(e, this, SINGLE_INDEX, 0xff);
    e.mem.set_u32(at(INTERP_ARRAY), 0);
    e.mem.set_u32(at(SINGLE_INTERPOLATOR), 0);
    set_byte(e, this, FLAGS, u8::from(manager_controlled != 0));
    if array_size > 0 {
        let array = new_item_array(e, u32::from(array_size));
        e.mem.set_u32(at(INTERP_ARRAY), array);
    }
    this
}

// Typed from 00a37170
/// `NiBlendInterpolator::~NiBlendInterpolator` (Xbox PDB): puts the class's vtable back, deletes
/// the item array when there is one (releasing each item's interpolator), then runs the
/// `NiInterpolator` destructor.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let array = e.mem.u32(this.addr().wrapping_add(INTERP_ARRAY));
    e.mem.set_u32(this.addr(), NI_BLEND_INTERPOLATOR_VTABLE);
    if array != 0 {
        delete_item_array(e, array);
    }
    e.call(NI_INTERPOLATOR_DESTRUCTOR, &args![this]);
}

/// The priorities' update for an item of priority `priority` being added: above the next-highest it
/// becomes the highest (the old highest moving to next-highest) or, below the highest, the
/// next-highest.
fn raise_priorities(e: &mut Engine, this: Ptr, priority: i8) {
    if priority <= byte(e, this, NEXT_HIGH_PRIORITY) as i8 {
        return;
    }
    let high = byte(e, this, HIGH_PRIORITY) as i8;
    if priority > high {
        set_byte(e, this, NEXT_HIGH_PRIORITY, high as u8);
        set_byte(e, this, HIGH_PRIORITY, priority as u8);
    } else if priority != high {
        set_byte(e, this, NEXT_HIGH_PRIORITY, priority as u8);
    }
}

/// Marks the weights out of date and the three cached sums unset (the end of `AddInterpInfo` and
/// `RemoveInterpInfo`).
fn invalidate_weights(e: &mut Engine, this: Ptr) {
    let flags = byte(e, this, FLAGS) | COMPUTE_NORMALIZED_WEIGHTS;
    set_byte(e, this, FLAGS, flags);
    let at = |offset: u32| this.addr().wrapping_add(offset);
    store_invalid(e, at(HIGH_SUM_OF_WEIGHTS));
    store_invalid(e, at(NEXT_HIGH_SUM_OF_WEIGHTS));
    store_invalid(e, at(HIGH_EASE_SPINNER));
}

// Typed from 00a36970
/// `NiBlendInterpolator::AddInterpInfo` (Xbox PDB): puts `interpolator` (reference counted) with
/// `weight`, `priority` and `ease_spinner` into the first free item (normalized weight 0, update
/// time `INVALID_FLOAT`), growing the array through `ReallocateArrays` (vtable +0xE8) when all are
/// used (`0xFF` when that fails); updates the priorities; with it the only interpolator it becomes
/// the single one, otherwise there is none (single index `0xFF`, single time `INVALID_FLOAT`);
/// marks the weights out of date. Answers the item's index.
pub fn add_interp_info(
    e: &mut Engine,
    this: Ptr,
    interpolator: Ptr,
    weight: f32,
    priority: i8,
    ease_spinner: f32,
) -> u8 {
    let size = byte(e, this, ARRAY_SIZE);
    let mut index = 0u8;
    while index < size {
        if e.mem.u32(item(e, this, u32::from(index))) == 0 {
            break;
        }
        index = index.wrapping_add(1);
    }
    if index == size
        && !e
            .vcall(this.addr(), SLOT_REALLOCATE_ARRAYS, &args![])
            .bool()
    {
        return 0xff;
    }
    let slot = item(e, this, u32::from(index));
    assign_ref_counted(e, slot, interpolator.addr());
    e.mem
        .set_u32(slot + ITEM_WEIGHT, x87_quiet_bits(weight.to_bits()));
    e.mem.set_u8(slot + ITEM_PRIORITY, priority as u8);
    e.mem.set_u32(slot + ITEM_NORMALIZED_WEIGHT, 0);
    e.mem.set_u32(
        slot + ITEM_EASE_SPINNER,
        x87_quiet_bits(ease_spinner.to_bits()),
    );
    store_invalid(e, slot + ITEM_UPDATE_TIME);
    raise_priorities(e, this, priority);
    let count = byte(e, this, INTERP_COUNT).wrapping_add(1);
    set_byte(e, this, INTERP_COUNT, count);
    if count == 1 {
        set_byte(e, this, SINGLE_INDEX, index);
        e.mem
            .set_u32(this.addr() + SINGLE_INTERPOLATOR, interpolator.addr());
    } else {
        set_byte(e, this, SINGLE_INDEX, 0xff);
        store_invalid(e, this.addr() + SINGLE_TIME);
        e.mem.set_u32(this.addr() + SINGLE_INTERPOLATOR, 0);
    }
    invalidate_weights(e, this);
    index
}

// Typed from 00a36a90
/// `NiBlendInterpolator::RemoveInterpInfo` (Xbox PDB): releases item `index`'s interpolator
/// (cleared); when its priority was the highest or next-highest, both are recomputed from the items
/// still holding one (from `0x80`); one fewer interpolator: with one left it becomes the single one
/// (for an array of two the other index, `index == 0`, otherwise the first used item; the single
/// index is left as it was when none is found) with its update time as the single time; with none
/// left the priorities are `0x80`, the single index `0xFF`, no single interpolator, single time
/// `INVALID_FLOAT`. The weights are marked out of date.
pub fn remove_interp_info(e: &mut Engine, this: Ptr, index: u8) {
    let slot = item(e, this, u32::from(index));
    let interpolator = e.mem.u32(slot);
    let priority = e.mem.u8(slot + ITEM_PRIORITY);
    if interpolator != 0 {
        if interlocked_decrement(e, interpolator.wrapping_add(4)) == 0 {
            e.vcall(interpolator, 4, &args![]);
        }
        e.mem.set_u32(slot, 0);
    }
    if priority == byte(e, this, HIGH_PRIORITY) || priority == byte(e, this, NEXT_HIGH_PRIORITY) {
        set_byte(e, this, NEXT_HIGH_PRIORITY, 0x80);
        set_byte(e, this, HIGH_PRIORITY, 0x80);
        let mut i = 0u8;
        while i < byte(e, this, ARRAY_SIZE) {
            let other = item(e, this, u32::from(i));
            if e.mem.u32(other) != 0 {
                let p = e.mem.u8(other + ITEM_PRIORITY) as i8;
                if p > byte(e, this, NEXT_HIGH_PRIORITY) as i8 {
                    let high = byte(e, this, HIGH_PRIORITY) as i8;
                    if p > high {
                        set_byte(e, this, NEXT_HIGH_PRIORITY, high as u8);
                        let p = e.mem.u8(other + ITEM_PRIORITY);
                        set_byte(e, this, HIGH_PRIORITY, p);
                    } else if p < high {
                        set_byte(e, this, NEXT_HIGH_PRIORITY, p as u8);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
    let count = byte(e, this, INTERP_COUNT).wrapping_add(0xff);
    set_byte(e, this, INTERP_COUNT, count);
    if count == 1 {
        let size = byte(e, this, ARRAY_SIZE);
        if size == 2 {
            set_byte(e, this, SINGLE_INDEX, u8::from(index == 0));
        } else {
            let mut i = 0u8;
            while i < size {
                if e.mem.u32(item(e, this, u32::from(i))) != 0 {
                    set_byte(e, this, SINGLE_INDEX, i);
                    break;
                }
                i = i.wrapping_add(1);
            }
        }
        let single = item(e, this, u32::from(byte(e, this, SINGLE_INDEX)));
        let interpolator = e.mem.u32(single);
        e.mem
            .set_u32(this.addr() + SINGLE_INTERPOLATOR, interpolator);
        copy_float(e, single + ITEM_UPDATE_TIME, this.addr() + SINGLE_TIME);
    } else if count == 0 {
        set_byte(e, this, NEXT_HIGH_PRIORITY, 0x80);
        set_byte(e, this, HIGH_PRIORITY, 0x80);
        set_byte(e, this, SINGLE_INDEX, 0xff);
        e.mem.set_u32(this.addr() + SINGLE_INTERPOLATOR, 0);
        store_invalid(e, this.addr() + SINGLE_TIME);
    }
    invalidate_weights(e, this);
}

// Typed from 00a36dc0
/// `NiBlendInterpolator::Collapse` (Xbox PDB): with exactly one interpolator a tail call of the
/// single interpolator's `Collapse` (vtable +0xBC); otherwise `Collapse` of every item's
/// interpolator.
pub fn collapse(e: &mut Engine, this: Ptr) {
    if byte(e, this, INTERP_COUNT) == 1 {
        let single = e.mem.u32(this.addr() + SINGLE_INTERPOLATOR);
        e.vcall(single, SLOT_COLLAPSE, &args![]);
        return;
    }
    let mut i = 0u8;
    while i < byte(e, this, ARRAY_SIZE) {
        let interpolator = e.mem.u32(item(e, this, u32::from(i)));
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00a36e10
/// `NiBlendInterpolator::GuaranteeTimeRange` (Xbox PDB): passes both times (each through
/// `FLD`/`FSTP`) to the single interpolator's `GuaranteeTimeRange` (vtable +0xC4) with exactly one
/// interpolator, otherwise to that of every item's interpolator.
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let start = x87_quiet_bits(start.to_bits());
    let end = x87_quiet_bits(end.to_bits());
    if byte(e, this, INTERP_COUNT) == 1 {
        let single = e.mem.u32(this.addr() + SINGLE_INTERPOLATOR);
        e.vcall(single, SLOT_GUARANTEE_TIME_RANGE, &args![start, end]);
        return;
    }
    let mut i = 0u8;
    while i < byte(e, this, ARRAY_SIZE) {
        let interpolator = e.mem.u32(item(e, this, u32::from(i)));
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_GUARANTEE_TIME_RANGE, &args![start, end]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00a36e80
/// `NiBlendInterpolator::ProcessClone` (Xbox PDB): `NiObject::ProcessClone`, looks up this
/// object's clone in the cloning process's clone map (`00a53c30` on the map at `cloning + 0`), runs
/// `ProcessClone` (vtable +0x68) of every item's interpolator, then sets the clone's single
/// interpolator to the clone of this one's (when the map has it) or this one's own.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(NI_OBJECT_PROCESS_CLONE, &args![this, cloning]);
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let map = e.mem.u32(cloning.addr());
        e.call(CLONE_MAP_LOOKUP, &args![map, this, found]);
        let clone = e.mem.u32(found.addr());
        let mut i = 0u8;
        while i < byte(e, this, ARRAY_SIZE) {
            let interpolator = e.mem.u32(item(e, this, u32::from(i)));
            if interpolator != 0 {
                e.vcall(interpolator, 0x68, &args![cloning]);
            }
            i = i.wrapping_add(1);
        }
        let single = e.mem.u32(this.addr() + SINGLE_INTERPOLATOR);
        if single == 0 {
            return;
        }
        let map = e.mem.u32(cloning.addr());
        let value = if e.call(CLONE_MAP_LOOKUP, &args![map, single, found]).bool() {
            e.mem.u32(found.addr())
        } else {
            e.mem.u32(this.addr() + SINGLE_INTERPOLATOR)
        };
        e.mem
            .set_u32(clone.wrapping_add(SINGLE_INTERPOLATOR), value);
    });
}

// Typed from 00a36f10
/// `NiBlendInterpolator::InterpArrayItem`'s equality with `other`: both interpolators null, or both
/// set and this one's `IsEqual` (vtable +0x5C) true of the other's; then the weights, the
/// normalized weights, the priorities and the ease spinners equal (the floats compared as the x87
/// does: a NaN is never equal).
pub fn interp_array_item_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (this, other) = (this.addr(), other.addr());
    let mine = e.mem.u32(this);
    let theirs = e.mem.u32(other);
    if mine == 0 {
        if theirs != 0 {
            return false;
        }
    } else if theirs == 0 || !e.vcall(mine, SLOT_IS_EQUAL, &args![theirs]).bool() {
        return false;
    }
    let equal = |e: &Engine, offset: u32| {
        x87_load32(e.mem.u32(this + offset)) == x87_load32(e.mem.u32(other + offset))
    };
    if !equal(e, ITEM_WEIGHT) || !equal(e, ITEM_NORMALIZED_WEIGHT) {
        return false;
    }
    if e.mem.u8(this + ITEM_PRIORITY) != e.mem.u8(other + ITEM_PRIORITY) {
        return false;
    }
    equal(e, ITEM_EASE_SPINNER)
}

// Typed from 00a36f80
/// `NiBlendInterpolator::RegisterStreamables` (Xbox PDB): the base `RegisterStreamables`
/// (`00a81fe0`); false when it is false. Unless the interpolator is manager controlled (flag 1),
/// every item's interpolator registers itself (vtable +0x54). Answers true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e.call(0x00a8_1fe0, &args![this, stream]).bool() {
        return false;
    }
    if byte(e, this, FLAGS) & MANAGER_CONTROLLED == 0 {
        let mut i = 0u8;
        while i < byte(e, this, ARRAY_SIZE) {
            let interpolator = e.mem.u32(item(e, this, u32::from(i)));
            if interpolator != 0 {
                e.vcall(interpolator, SLOT_REGISTER_STREAMABLES, &args![stream]);
            }
            i = i.wrapping_add(1);
        }
    }
    true
}

// Typed from 00a36fd0
/// `NiBlendInterpolator::IsEqual` (Xbox PDB): the base `IsEqual` (`00ba87d0`), then the same array
/// size and every item equal (`00a36f10`), the same flags, threshold (x87 compare), interpolator
/// count and single index; when this one has a single interpolator its `IsEqual` (vtable +0x5C) of
/// the other's must be true, and the two single interpolators must be the same object; then the
/// single times (x87 compare) and both priorities equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(0x00ba_87d0, &args![this, other]).bool() {
        return false;
    }
    let size = byte(e, this, ARRAY_SIZE);
    if size != byte(e, other, ARRAY_SIZE) {
        return false;
    }
    if size > 0 {
        let mut i = 0u8;
        loop {
            let offset = u32::from(i) * ITEM_SIZE;
            let theirs = e.mem.u32(other.addr() + INTERP_ARRAY).wrapping_add(offset);
            let mine = e.mem.u32(this.addr() + INTERP_ARRAY).wrapping_add(offset);
            if !e.call(0x00a3_6f10, &args![mine, theirs]).bool() {
                return false;
            }
            i = i.wrapping_add(1);
            if i >= byte(e, this, ARRAY_SIZE) {
                break;
            }
        }
    }
    let float = |e: &Engine, p: Ptr, offset: u32| x87_load32(e.mem.u32(p.addr() + offset));
    if byte(e, this, FLAGS) != byte(e, other, FLAGS)
        || float(e, this, WEIGHT_THRESHOLD) != float(e, other, WEIGHT_THRESHOLD)
        || byte(e, this, INTERP_COUNT) != byte(e, other, INTERP_COUNT)
        || byte(e, this, SINGLE_INDEX) != byte(e, other, SINGLE_INDEX)
    {
        return false;
    }
    let single = e.mem.u32(this.addr() + SINGLE_INTERPOLATOR);
    if single != 0 {
        let theirs = e.mem.u32(other.addr() + SINGLE_INTERPOLATOR);
        if !e.vcall(single, SLOT_IS_EQUAL, &args![theirs]).bool() {
            return false;
        }
    }
    if e.mem.u32(this.addr() + SINGLE_INTERPOLATOR) != e.mem.u32(other.addr() + SINGLE_INTERPOLATOR)
        || float(e, this, SINGLE_TIME) != float(e, other, SINGLE_TIME)
    {
        return false;
    }
    byte(e, this, HIGH_PRIORITY) == byte(e, other, HIGH_PRIORITY)
        && byte(e, this, NEXT_HIGH_PRIORITY) == byte(e, other, NEXT_HIGH_PRIORITY)
}

// Typed from 00a37510
/// `NiBlendInterpolator`'s `CopyMembers` (the target of `fn_00a40aa0`'s jump):
/// `NiKeyBasedInterpolator::CopyMembers`, then the flags and array size, a new item array of that
/// size and the weight threshold; unless the interpolator is manager controlled (flag 1), every
/// item is copied (its interpolator replaced by a clone made by `CreateClone`, vtable +0x48, when
/// it has one) and the interpolator count, single index, single time and both priorities.
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
    typed_call!(
        FAMILY,
        0x00aa_1000,
        super::forwarding::ni_key_based_interpolator_copy_members(e, this, destination, cloning)
    );
    let flags = byte(e, this, FLAGS);
    set_byte(e, destination, FLAGS, flags);
    let size = byte(e, this, ARRAY_SIZE);
    set_byte(e, destination, ARRAY_SIZE, size);
    let size = byte(e, this, ARRAY_SIZE);
    let array = new_item_array(e, u32::from(size));
    e.mem.set_u32(destination.addr() + INTERP_ARRAY, array);
    copy_float(
        e,
        this.addr() + WEIGHT_THRESHOLD,
        destination.addr() + WEIGHT_THRESHOLD,
    );
    if byte(e, this, FLAGS) & MANAGER_CONTROLLED != 0 {
        return;
    }
    let mut i = 0u8;
    while i < byte(e, this, ARRAY_SIZE) {
        let from = item(e, this, u32::from(i));
        let to = item(e, destination, u32::from(i));
        let interpolator = e.mem.u32(from);
        if interpolator != 0 {
            let clone = e.vcall(interpolator, 0x48, &args![cloning]).u32();
            assign_ref_counted(e, to, clone);
        }
        copy_float(e, from + ITEM_WEIGHT, to + ITEM_WEIGHT);
        copy_float(
            e,
            from + ITEM_NORMALIZED_WEIGHT,
            to + ITEM_NORMALIZED_WEIGHT,
        );
        let priority = e.mem.u8(from + ITEM_PRIORITY);
        e.mem.set_u8(to + ITEM_PRIORITY, priority);
        copy_float(e, from + ITEM_EASE_SPINNER, to + ITEM_EASE_SPINNER);
        copy_float(e, from + ITEM_UPDATE_TIME, to + ITEM_UPDATE_TIME);
        i = i.wrapping_add(1);
    }
    for offset in [INTERP_COUNT, SINGLE_INDEX] {
        let value = byte(e, this, offset);
        set_byte(e, destination, offset, value);
    }
    copy_float(
        e,
        this.addr() + SINGLE_TIME,
        destination.addr() + SINGLE_TIME,
    );
    for offset in [HIGH_PRIORITY, NEXT_HIGH_PRIORITY] {
        let value = byte(e, this, offset);
        set_byte(e, destination, offset, value);
    }
}

// Typed from 00a37670
/// `NiBlendInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a37170`, then the sized delete (`00aa1460`, `(this, size)`) of 0x30 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a3_7170, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x30u32)
        );
    }
    this
}

// Typed from 00a37690
/// `NiBlendInterpolator::ReallocateArrays` (Xbox PDB): `false` when the grow step
/// (`ms_ucArrayGrowBy`) is 0. Otherwise a new item array of `size + step` items (a byte; at least
/// 4), the old items assigned into it (`00a371f0`), the old array deleted, and the new array and
/// size kept. Answers `true`.
pub fn reallocate_arrays(e: &mut Engine, this: Ptr) -> bool {
    let grow_by = e.mem.u8(ARRAY_GROW_BY);
    if grow_by == 0 {
        return false;
    }
    let mut size = byte(e, this, ARRAY_SIZE).wrapping_add(grow_by);
    if size < 4 {
        size = 4;
    }
    let array = new_item_array(e, u32::from(size));
    let mut i = 0u8;
    while i < byte(e, this, ARRAY_SIZE) {
        let offset = u32::from(i) * ITEM_SIZE;
        let from = item(e, this, u32::from(i));
        e.call(ITEM_ASSIGNMENT, &args![offset.wrapping_add(array), from]);
        i = i.wrapping_add(1);
    }
    let old = e.mem.u32(this.addr() + INTERP_ARRAY);
    if old != 0 {
        delete_item_array(e, old);
    }
    e.mem.set_u32(this.addr() + INTERP_ARRAY, array);
    set_byte(e, this, ARRAY_SIZE, size);
    true
}

/// One read through the stream's input `m_pfnRead` (`cdecl (istr, buffer, size, &component size,
/// 1)`, component size `width` written first), the position (+4) advanced by the bytes read.
fn read(e: &mut Engine, stream: Ptr, buffer: u32, size: u32, component_size: u32, width: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let function = e.mem.u32(input.wrapping_add(8));
    e.mem.set_u32(component_size, width);
    let got = e
        .call(function, &args![input, buffer, size, component_size, 1u32])
        .u32();
    let position = input.wrapping_add(4);
    let advanced = e.mem.u32(position).wrapping_add(got);
    e.mem.set_u32(position, advanced);
}

// Typed from 00a377b0
/// `NiBlendInterpolator::InterpArrayItem::LoadBinary` (Xbox PDB): the interpolator from
/// `ResolveLinkID` (assigned as a smart pointer), then the weight and normalized weight (4 bytes
/// each), the priority (a 4-byte integer before file version `0x0A01006E`, `0x80000000` meaning
/// `0x80`, otherwise 1 byte) and the ease spinner (4 bytes). The component sizes go into the stream
/// argument's stack word; the 4-byte priority is read into the local the exe keeps there (which
/// held `this`).
pub fn interp_array_item_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    assign_ref_counted(e, this.addr(), link);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = local + 4;
        e.mem.set_u32(local, this.addr());
        e.mem.set_u32(argument, stream.addr());
        let at = |offset: u32| this.addr().wrapping_add(offset);
        read(e, stream, at(ITEM_WEIGHT), 4, argument, 4);
        read(e, stream, at(ITEM_NORMALIZED_WEIGHT), 4, argument, 4);
        if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) < VERSION_BYTE_COUNTS {
            read(e, stream, local, 4, argument, 4);
            let priority = e.mem.u32(local);
            let priority = if priority == 0x8000_0000 {
                0x80
            } else {
                priority.to_le_bytes()[0]
            };
            e.mem.set_u8(at(ITEM_PRIORITY), priority);
        } else {
            read(e, stream, at(ITEM_PRIORITY), 1, argument, 1);
        }
        read(e, stream, at(ITEM_EASE_SPINNER), 4, argument, 4);
    });
}

/// One write through the stream's output (`m_pkOstr`, its write function at +0xC,
/// `cdecl (ostr, buffer, size, &component size, 1)`), the position (+4) advanced by the bytes
/// written.
fn write(e: &mut Engine, stream: Ptr, buffer: u32, size: u32, component_size: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    let function = e.mem.u32(output.wrapping_add(0xc));
    e.mem.set_u32(component_size, size);
    let written = e
        .call(function, &args![output, buffer, size, component_size, 1u32])
        .u32();
    let position = output.wrapping_add(4);
    let advanced = e.mem.u32(position).wrapping_add(written);
    e.mem.set_u32(position, advanced);
}

// Typed from 00a378d0
/// `NiBlendInterpolator::InterpArrayItem::SaveBinary` (`thiscall (item, stream)`): the
/// interpolator's link (`SaveLinkID`, the stream's vtable +0x30), then the weight, the normalized
/// weight (4 bytes each), the priority (1 byte) and the ease spinner (4 bytes); the component
/// sizes go into the stream argument's stack word.
pub fn interp_array_item_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let interpolator = e.mem.u32(this.addr());
    e.vcall(
        stream.addr(),
        STREAM_SLOT_SAVE_LINK_ID,
        &args![interpolator],
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, stream.addr());
        let at = |offset: u32| this.addr().wrapping_add(offset);
        write(e, stream, at(ITEM_WEIGHT), 4, argument);
        write(e, stream, at(ITEM_NORMALIZED_WEIGHT), 4, argument);
        write(e, stream, at(ITEM_PRIORITY), 1, argument);
        write(e, stream, at(ITEM_EASE_SPINNER), 4, argument);
    });
}

// Typed from 00a37980
/// `NiBlendInterpolator::LoadBinary` (Xbox PDB): `NiInterpolator::LoadBinary`, then by file
/// version. From `0x0A010070`: the flags (1 byte, "weights out of date" cleared), the array size
/// (1 byte) and a new item array, the threshold, and unless manager controlled the count, single
/// index, both priorities (1 byte each), single time, the three sums (4 bytes each), every item
/// (`InterpArrayItem::LoadBinary`) and the single interpolator's link (`ResolveLinkID`). Before it:
/// the array size (2 bytes, a second 2 discarded before `0x0A01006E`, else 1 byte) and the array,
/// the items, the manager-controlled and only-highest flags (1 byte each), the threshold, the
/// count and single index (2 bytes each before `0x0A01006E`, else 1), from `0x0A01006C` the single
/// link and time, and the priorities (4-byte integers, `0x80000000` meaning `0x80`, before
/// `0x0A01006E`; else 1 byte each). The buffers and component sizes are the stack words the exe
/// uses (the stream argument's word and three locals).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a8_8a40,
        super::forwarding::ni_interpolator_load_binary(e, this, stream)
    );
    let at = |offset: u32| this.addr().wrapping_add(offset);
    let version = |e: &Engine| e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION));
    e.with_stack(16, |e, frame| {
        // The stream argument's stack word and the three locals.
        let argument = frame.addr();
        let first_local = argument + 4;
        let second_local = argument + 8;
        let third_local = argument + 0xc;
        e.mem.set_u32(argument, stream.addr());
        if version(e) >= VERSION_FLAGS_FIRST {
            read(e, stream, at(FLAGS), 1, argument, 1);
            let flags = byte(e, this, FLAGS) & !COMPUTE_NORMALIZED_WEIGHTS;
            set_byte(e, this, FLAGS, flags);
        }
        if version(e) < VERSION_BYTE_COUNTS {
            read(e, stream, argument, 2, first_local, 2);
            let size = e.mem.u8(argument);
            set_byte(e, this, ARRAY_SIZE, size);
            read(e, stream, second_local, 2, first_local, 2);
        } else {
            read(e, stream, at(ARRAY_SIZE), 1, argument, 1);
        }
        let size = byte(e, this, ARRAY_SIZE);
        let array = new_item_array(e, u32::from(size));
        if array != 0 {
            e.mem.set_u32(argument, array);
        }
        e.mem.set_u32(at(INTERP_ARRAY), array);
        let load_items = |e: &mut Engine| {
            e.mem.set_u8(argument, 0);
            while e.mem.u8(argument) < byte(e, this, ARRAY_SIZE) {
                let index = u32::from(e.mem.u8(argument));
                let entry = item(e, this, index);
                e.call(ITEM_LOAD_BINARY, &args![entry, stream]);
                let next = e.mem.u8(argument).wrapping_add(1);
                e.mem.set_u8(argument, next);
            }
        };
        if version(e) >= VERSION_FLAGS_FIRST {
            read(e, stream, at(WEIGHT_THRESHOLD), 4, argument, 4);
            if byte(e, this, FLAGS) & MANAGER_CONTROLLED != 0 {
                return;
            }
            for offset in [
                INTERP_COUNT,
                SINGLE_INDEX,
                HIGH_PRIORITY,
                NEXT_HIGH_PRIORITY,
            ] {
                read(e, stream, at(offset), 1, argument, 1);
            }
            for offset in [
                SINGLE_TIME,
                HIGH_SUM_OF_WEIGHTS,
                NEXT_HIGH_SUM_OF_WEIGHTS,
                HIGH_EASE_SPINNER,
            ] {
                read(e, stream, at(offset), 4, argument, 4);
            }
            load_items(e);
            let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
            e.mem.set_u32(at(SINGLE_INTERPOLATOR), link);
            return;
        }
        load_items(e);
        read(e, stream, third_local + 2, 1, argument, 1);
        let flags = if e.mem.u8(third_local + 2) != 0 {
            byte(e, this, FLAGS) | MANAGER_CONTROLLED
        } else {
            byte(e, this, FLAGS) & !MANAGER_CONTROLLED
        };
        set_byte(e, this, FLAGS, flags);
        read(e, stream, at(WEIGHT_THRESHOLD), 4, argument, 4);
        read(e, stream, third_local + 3, 1, argument, 1);
        let flags = if e.mem.u8(third_local + 3) != 0 {
            byte(e, this, FLAGS) | ONLY_USE_HIGHEST_WEIGHT
        } else {
            byte(e, this, FLAGS) & !ONLY_USE_HIGHEST_WEIGHT
        };
        set_byte(e, this, FLAGS, flags);
        if version(e) < VERSION_BYTE_COUNTS {
            read(e, stream, argument, 2, first_local, 2);
            let count = e.mem.u8(argument);
            set_byte(e, this, INTERP_COUNT, count);
            read(e, stream, second_local, 2, first_local, 2);
            let index = e.mem.u8(second_local);
            set_byte(e, this, SINGLE_INDEX, index);
        } else {
            read(e, stream, at(INTERP_COUNT), 1, argument, 1);
            read(e, stream, at(SINGLE_INDEX), 1, argument, 1);
        }
        if version(e) >= VERSION_SINGLE_LINK {
            let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
            e.mem.set_u32(at(SINGLE_INTERPOLATOR), link);
            read(e, stream, at(SINGLE_TIME), 4, argument, 4);
        }
        if version(e) < VERSION_BYTE_COUNTS {
            read(e, stream, first_local, 4, argument, 4);
            let high = e.mem.u32(first_local);
            let high = if high == 0x8000_0000 {
                0x80
            } else {
                high.to_le_bytes()[0]
            };
            set_byte(e, this, HIGH_PRIORITY, high);
            read(e, stream, second_local, 4, argument, 4);
            let next = e.mem.u32(second_local);
            let next = if next == 0x8000_0000 {
                0x80
            } else {
                next.to_le_bytes()[0]
            };
            set_byte(e, this, NEXT_HIGH_PRIORITY, next);
        } else {
            read(e, stream, at(HIGH_PRIORITY), 1, argument, 1);
            read(e, stream, at(NEXT_HIGH_PRIORITY), 1, argument, 1);
        }
    });
}

// Typed from 00a37ec0
/// `NiBlendInterpolator::SaveBinary` (Xbox PDB): the base `SaveBinary` (`00a724d0`), then the
/// flags and array size (1 byte each) and the threshold (4 bytes); unless manager controlled
/// (flag 1) the count, single index and both priorities (1 byte each), the single time and the
/// three sums (4 bytes each), every item (`00a378d0`) and the single interpolator's link
/// (`SaveLinkID`, the stream's vtable +0x30). The component sizes go into the stream argument's
/// stack word.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a7_24d0, &args![this, stream]);
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, stream.addr());
        write(e, stream, at(FLAGS), 1, argument);
        write(e, stream, at(ARRAY_SIZE), 1, argument);
        write(e, stream, at(WEIGHT_THRESHOLD), 4, argument);
        if byte(e, this, FLAGS) & MANAGER_CONTROLLED != 0 {
            return;
        }
        for offset in [
            INTERP_COUNT,
            SINGLE_INDEX,
            HIGH_PRIORITY,
            NEXT_HIGH_PRIORITY,
        ] {
            write(e, stream, at(offset), 1, argument);
        }
        for offset in [
            SINGLE_TIME,
            HIGH_SUM_OF_WEIGHTS,
            NEXT_HIGH_SUM_OF_WEIGHTS,
            HIGH_EASE_SPINNER,
        ] {
            write(e, stream, at(offset), 4, argument);
        }
        let mut i = 0u8;
        while i < byte(e, this, ARRAY_SIZE) {
            let entry = item(e, this, u32::from(i));
            e.call(0x00a3_78d0, &args![entry, stream]);
            i = i.wrapping_add(1);
        }
        let single = e.mem.u32(at(SINGLE_INTERPOLATOR));
        e.vcall(stream.addr(), STREAM_SLOT_SAVE_LINK_ID, &args![single]);
    });
}

/// `NiInterpolator::GetViewerStrings` (`00a570b0`, `thiscall (this, strings)`) and the
/// viewer-string makers (`cdecl`): `NiGetViewerString` (`00a7d330`, the class name), the byte form
/// (`00a7d410`, `(name, value)`), the bool form (`00a7d370`), the float form (`00a7d550`), the
/// signed form (`00a7d4d0`) and the string form (`00a7d5e0`).
const NI_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_70b0;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_BYTE: u32 = 0x00a7_d410;
const VIEWER_STRING_BOOL: u32 = 0x00a7_d370;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const VIEWER_STRING_SIGNED: u32 = 0x00a7_d4d0;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
/// The two sequence lookups `GetViewerStrings` tries (`00a2e570`, `thiscall (holder, interpolator,
/// 1)`, on the objects held at `011f36f4` and `011f36f8`).
const SEQUENCE_LOOKUP: u32 = 0x00a2_e570;
const SEQUENCE_HOLDER_FIRST: u32 = 0x011f_36f4;
const SEQUENCE_HOLDER_SECOND: u32 = 0x011f_36f8;
/// The viewer-string array's resize (`0096ad30`, `thiscall (array, new size)`) and its store
/// (`0096ae90`, `thiscall (array, index, &string)`).
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The inline append of a viewer string (`NiTPrimitiveArray<char*>`: size `u16` +0xA, capacity +0x8,
/// growth step +0xE): `text` goes into the stack word at `slot`; when the size has reached the
/// capacity the array is resized to the step plus the size (`0096ad30`); then the string is stored
/// at the old size (`0096ae90`, given `slot`).
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    e.mem.set_u32(slot, text);
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
    }
    e.call(STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a38080
/// `NiBlendInterpolator::GetViewerStrings` (Xbox PDB): `NiInterpolator`'s strings, then the class
/// name, `m_ucArraySize`, `ms_ucArrayGrowBy`, `ManagerControlled`, `m_fWeightThreshold`,
/// `m_cHighPriority`, `m_cNextHighPriority`, `m_fHighSumOfWeights`, `m_fNextHighSumOfWeights`,
/// `m_bOnlyUseHighestWeight`, `m_ucInterpCount` and `m_ucSingleIdx`. Then, for every item whose
/// interpolator a sequence is found for (the first holder's lookup, else the second holder's;
/// skipped when the first holder is null, or the second when the first lookup fails), the
/// sequence's name (+8), the item's priority, weight, normalized weight and ease spinner, and the
/// interpolator's own strings (vtable +0x60). The two bool strings pass the stack word whose low
/// byte the exe sets (its upper bytes are what the word held: the previous string's address); the
/// loop's strings go through the exe's local (which held `this`), the others through the
/// argument's word, which also holds the loop counter.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_INTERPOLATOR_GET_VIEWER_STRINGS, &args![this, strings]);
    let at = |offset: u32| this.addr().wrapping_add(offset);
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument = local + 4;
        e.mem.set_u32(local, this.addr());
        e.mem.set_u32(argument, strings.addr());
        let class_name = e.mem.u32(NI_BLEND_INTERPOLATOR_RTTI);
        let text = e.call(VIEWER_STRING, &args![class_name]).u32();
        append_viewer_string(e, strings, argument, text);
        let size = u32::from(byte(e, this, ARRAY_SIZE));
        let text = e
            .call(VIEWER_STRING_BYTE, &args![0x0109_6b68u32, size])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let grow_by = u32::from(e.mem.u8(ARRAY_GROW_BY));
        let text = e
            .call(VIEWER_STRING_BYTE, &args![0x0109_6b54u32, grow_by])
            .u32();
        append_viewer_string(e, strings, argument, text);
        e.mem.set_u8(argument, byte(e, this, FLAGS) & 1);
        let word = e.mem.u32(argument);
        let text = e
            .call(VIEWER_STRING_BOOL, &args![0x0109_6b40u32, word])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let threshold = x87_quiet_bits(e.mem.u32(at(WEIGHT_THRESHOLD)));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![0x0109_6b2cu32, threshold])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let high = i32::from(byte(e, this, HIGH_PRIORITY) as i8);
        let text = e
            .call(VIEWER_STRING_SIGNED, &args![0x0109_6b1cu32, high])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let next = i32::from(byte(e, this, NEXT_HIGH_PRIORITY) as i8);
        let text = e
            .call(VIEWER_STRING_SIGNED, &args![0x0109_6b08u32, next])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let high_sum = x87_quiet_bits(e.mem.u32(at(HIGH_SUM_OF_WEIGHTS)));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![0x0109_6af4u32, high_sum])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let next_sum = x87_quiet_bits(e.mem.u32(at(NEXT_HIGH_SUM_OF_WEIGHTS)));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![0x0109_6adcu32, next_sum])
            .u32();
        append_viewer_string(e, strings, argument, text);
        e.mem.set_u8(argument, (byte(e, this, FLAGS) >> 1) & 1);
        let word = e.mem.u32(argument);
        let text = e
            .call(VIEWER_STRING_BOOL, &args![0x0109_6ac4u32, word])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let count = u32::from(byte(e, this, INTERP_COUNT));
        let text = e
            .call(VIEWER_STRING_BYTE, &args![0x0109_6ab4u32, count])
            .u32();
        append_viewer_string(e, strings, argument, text);
        let single = u32::from(byte(e, this, SINGLE_INDEX));
        let text = e
            .call(VIEWER_STRING_BYTE, &args![0x0109_6aa4u32, single])
            .u32();
        append_viewer_string(e, strings, argument, text);
        e.mem.set_u32(argument, 0);
        if byte(e, this, ARRAY_SIZE) == 0 {
            return;
        }
        let mut offset = 0u32;
        loop {
            let entry = |e: &Engine| e.mem.u32(at(INTERP_ARRAY)).wrapping_add(offset);
            let interpolator = e.mem.u32(entry(e));
            let first = e.mem.u32(SEQUENCE_HOLDER_FIRST);
            if interpolator != 0 && first != 0 {
                let mut sequence = e
                    .call(SEQUENCE_LOOKUP, &args![first, interpolator, 1u32])
                    .u32();
                if sequence == 0 {
                    let second = e.mem.u32(SEQUENCE_HOLDER_SECOND);
                    if second != 0 {
                        let interpolator = e.mem.u32(entry(e));
                        sequence = e
                            .call(SEQUENCE_LOOKUP, &args![second, interpolator, 1u32])
                            .u32();
                    }
                }
                if sequence != 0 {
                    let name = e.mem.u32(sequence.wrapping_add(8));
                    let text = e
                        .call(VIEWER_STRING_TEXT, &args![0x0109_5dbcu32, name])
                        .u32();
                    append_viewer_string(e, strings, local, text);
                    let priority = u32::from(e.mem.u8(entry(e) + ITEM_PRIORITY));
                    let text = e
                        .call(VIEWER_STRING_BYTE, &args![0x0109_6a98u32, priority])
                        .u32();
                    append_viewer_string(e, strings, local, text);
                    for (name, field) in [
                        (0x0109_6a8cu32, ITEM_WEIGHT),
                        (0x0109_6a78, ITEM_NORMALIZED_WEIGHT),
                        (0x0109_6a68, ITEM_EASE_SPINNER),
                    ] {
                        let value = x87_quiet_bits(e.mem.u32(entry(e) + field));
                        let text = e.call(VIEWER_STRING_FLOAT, &args![name, value]).u32();
                        append_viewer_string(e, strings, local, text);
                    }
                    let interpolator = e.mem.u32(entry(e));
                    e.vcall(interpolator, SLOT_GET_VIEWER_STRINGS, &args![strings]);
                }
            }
            let counter = e.mem.u32(argument).wrapping_add(1);
            offset = offset.wrapping_add(ITEM_SIZE);
            e.mem.set_u32(argument, counter);
            if counter >= u32::from(byte(e, this, ARRAY_SIZE)) {
                break;
            }
        }
    });
}
