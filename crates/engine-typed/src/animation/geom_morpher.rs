//! `NiGeomMorpherController` (the geometry morpher): its time range, streamables and
//! interpolators, its time extrema and pre-display, its morph bound, its binary load and save, its
//! cloning and its interpolator array's life. The update that blends the targets into the position
//! array is the geometry family's (`00a3b080`, `00a3aa10`).
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags byte (+8), low and high
//! key times (+0x14, +0x18), scaled time (+0x28) and target (+0x2c); the morpher's 16-bit flags
//! (+0x34), morph data (+0x38), 8-byte interpolator items (+0x3c: the interpolator, then its
//! weight) and four bools (+0x40). `NiMorphData`: the target count (+8), vertices a target
//! (+0xc), the targets (+0x10, 16 bytes each: vertices, name, weight) and the relative flag
//! (+0x14). The geometry's data (+0xb8): vertices (+8, 16 bits), data flags (+0xc, 16 bits), the
//! bound (+0x10), the position array (+0x20) and the normal, colour and texture arrays (+0x24,
//! +0x28, +0x2c).
//!
//! **Threads.** The animation family is [`Threads::Both`]; this file does no float arithmetic: it
//! copies floats through the x87 (a signalling NaN stored quiet, as the exe does) and compares
//! them, which the control word's precision does not change.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiTimeController` fields: the flags byte, the key times, the scaled time and the target.
const FLAGS: u32 = 0x08;
const LO_KEY_TIME: u32 = 0x14;
const HI_KEY_TIME: u32 = 0x18;
const TARGET: u32 = 0x2c;
/// The morpher's own fields.
const MORPHER_FLAGS: u32 = 0x34;
const MORPH_DATA: u32 = 0x38;
const INTERP_ITEMS: u32 = 0x3c;
const NEED_PRE_DISPLAY: u32 = 0x40;
const IGNORE_BASE_TARGET: u32 = 0x41;
const ALWAYS_UPDATE: u32 = 0x42;
const BOUND_CALCULATED: u32 = 0x43;
/// An `InterpItem`: 8 bytes, the weight at +4.
const INTERP_ITEM_SIZE: u32 = 8;
const ITEM_WEIGHT: u32 = 4;
/// `NiMorphData` fields.
const DATA_NUM_TARGETS: u32 = 0x08;
const DATA_NUM_VERTS: u32 = 0x0c;
const DATA_TARGETS: u32 = 0x10;
const MORPH_TARGET_SIZE: u32 = 0x10;
const TARGET_WEIGHT: u32 = 0x08;
/// The geometry's data pointer and the data's fields the code uses.
const GEOMETRY_DATA: u32 = 0xb8;
const GEOMETRY_BOUND: u32 = 0x10;

/// Constants and globals read from the exe: the scaled time of a forced update, the 16-bit "no
/// index" value, the weight thresholds, the zero centre of an empty bound, two flag bytes, the
/// update task owner and the start of the time extrema.
const NO_INDEX: u32 = 0x0109_6320;
const EMPTY_BOUND_CENTER: u32 = 0x011f_426c;
const ALWAYS_UPDATE_CLONES: u32 = 0x011f_3724;
const EXTREMA_START_LO: u32 = 0x0109_6ce0;
const EXTREMA_START_HI: u32 = 0x0101_5f5c;

/// Virtual slots: on the controller `0xc4` (interpolator at an index), `0xc8` (set an
/// interpolator, `(interpolator, index)`), `0xe0` (two floats), `0xe8` (the vertex buffer),
/// `0xec` (no arguments) and `0xb4` (the interpolator count); on an interpolator `0x68` (process
/// clone), `0x9c` (float update) and `0xc0`/`0xc4` (active/guaranteed time range); on any object
/// `0x54` (register streamables), `0x5c` (is equal), `0x30` (save a link ID), `0x08` (get RTTI) and
/// `0x04` (delete this); on the target `0x18`; on an update task `0x94`; on the task owner `0xa0`.
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_SET_INTERPOLATOR: u32 = 0xc8;
const SLOT_SET_KEY_TIMES: u32 = 0xe0;
const SLOT_AFTER_DATA: u32 = 0xec;
const SLOT_INTERPOLATOR_COUNT: u32 = 0xb4;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_GET_ACTIVE_TIME_RANGE: u32 = 0xc0;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_TARGET_CHECK: u32 = 0x18;
const SLOT_OWNER_QUEUE: u32 = 0xa0;
/// The geometry data's own virtual, no arguments (slot `0xa0`).
const SLOT_GEOMETRY_DATA_A0: u32 = 0xa0;

/// Callees by address (engine map names where it has them).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MARK_AS_CHANGED: u32 = 0x00a6_7090;
const BOUND_COMPUTE_FROM_DATA: u32 = 0x00a7_ee30;
const BOUND_MERGE: u32 = 0x00a7_f3f0;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const INTERPOLATOR_COUNT: u32 = 0x008d_3ed0;
const MORPH_TARGET_NAME: u32 = 0x00a4_1590;
const MORPH_TARGET_INTERPOLATOR: u32 = 0x00cc_0760;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_SET_TARGET: u32 = 0x00a6_d450;
const INTERP_CONTROLLER_LOAD_BINARY: u32 = 0x00a2_f910;
const INTERP_CONTROLLER_LINK_OBJECT: u32 = 0x00c9_a6b0;
const INTERP_CONTROLLER_COPY_MEMBERS: u32 = 0x00a2_f8a0;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a2_f8c0;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
const RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const OBJECT_CLONE: u32 = 0x00a5_d3f0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const INTERP_ITEM_CONSTRUCT: u32 = 0x00a3_a940;
/// The base class's `RegisterStreamables`, `IsEqual` and `SaveBinary` (`00a2f8b0`,
/// `00c283f0`, `00c27120`).
const BASE_REGISTER_STREAMABLES: u32 = 0x00a2_f8b0;
const BASE_IS_EQUAL: u32 = 0x00c2_83f0;
const BASE_SAVE_BINARY: u32 = 0x00c2_7120;
/// `NiFloatInterpolator::NiFloatInterpolator(float)` (`00a3c390`) and
/// `NiFloatInterpolator::SetPoseValue` (`00a3c500`).
const FLOAT_INTERPOLATOR_CONSTRUCT_VALUE: u32 = 0x00a3_c390;
const FLOAT_INTERPOLATOR_SET_POSE_VALUE: u32 = 0x00a3_c500;
/// `00653290` (thiscall on an object, an `NiRTTI` record): the object when it is of that class.
const DYNAMIC_CAST: u32 = 0x0065_3290;

/// `NiStream` fields: the file version (+0xd8), the 16-bit word old files take the flags from
/// (+0x286), the input and output streams (+0x24c, +0x250), and a binary stream's position (+4),
/// read function (+8) and write function (+0xc).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_OLD_FLAGS: u32 = 0x286;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

const NI_GEOM_MORPHER_CONTROLLER_VTABLE: u32 = 0x0109_6cec;
const NI_GEOM_MORPHER_CONTROLLER_SIZE: u32 = 0x44;
/// `NiRTTI` records: `NiGeometry` (`011f4acc`), `NiBlendFloatInterpolator` (`011f3e58`) and
/// `NiFloatInterpolator` (`011f3738`).
const NI_GEOMETRY_RTTI: u32 = 0x011f_4acc;
const NI_BLEND_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3e58;
const NI_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
/// The class name record the viewer strings start from.
const NI_GEOM_MORPHER_CONTROLLER_RTTI: u32 = 0x011f_3728;
/// `GetViewerStrings`: `NiGetViewerString` (`00a7d330`), its unsigned form (`00a7d510`), the
/// array's resize and `SetAt`, `sprintf` (`00ec623a`), the allocation (`00aa1070`) and `strcpy_s`
/// (`00ec65a6`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
const SPRINTF: u32 = 0x00ec_623a;
const NI_ALLOC: u32 = 0x00aa_1070;
const STRCPY_S: u32 = 0x00ec_65a6;
/// The labels `"NumTargets"` and `"NumVertsPerTarget"` and the formats `"%d %s"` and
/// `"%d %s = %0.2f"`.
const TEXT_NUM_TARGETS: u32 = 0x0109_6e00;
const TEXT_NUM_VERTS_PER_TARGET: u32 = 0x0109_6dec;
const FORMAT_INDEX_NAME: u32 = 0x0107_29ac;
const FORMAT_INDEX_NAME_WEIGHT: u32 = 0x0109_6ddc;
/// The value fields the viewer strings show: `NiBlendFloatInterpolator`'s float +0x30 and
/// `NiFloatInterpolator`'s float +0xc.
const BLEND_FLOAT_VALUE: u32 = 0x30;
const FLOAT_VALUE: u32 = 0xc;

/// The low 16 bits of a word (a 16-bit index or count the exe keeps).
#[allow(clippy::cast_possible_truncation)]
fn low_half(word: u32) -> u16 {
    word as u16
}

/// A length as the exe's 32-bit word.
#[allow(clippy::cast_possible_truncation)]
fn word_of_length(length: usize) -> u32 {
    length as u32
}

/// The low 32 bits of a 64-bit word.
#[allow(clippy::cast_possible_truncation)]
fn low_word(word: u64) -> u32 {
    word as u32
}

/// The high 32 bits of a 64-bit word.
#[allow(clippy::cast_possible_truncation)]
fn high_word(word: u64) -> u32 {
    (word >> 32) as u32
}

/// One read through the stream's read function into `buffer`: the word at `slot` is set to
/// `component` and passed as the component size; the position advances by the bytes read.
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// One write through the stream's output stream's write function from `buffer`: the word at
/// `slot` is set to `component` and passed as the component size; the position advances by the
/// bytes written.
fn stream_write(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(slot, component);
    let bytes = e
        .call(write, &args![output, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

/// The inline `NiPointer::operator=` for the pointer at `slot`.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old != new {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, new);
        if new != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
        }
    }
}

/// A new interpolator item array of `count` items behind a count word (memory manager; the size
/// all ones on overflow or carry), each item constructed through the vector constructor
/// iterator; null when the allocation fails.
fn new_interp_items(e: &mut Engine, count: u32) -> u32 {
    let bytes = count.saturating_mul(INTERP_ITEM_SIZE);
    let bytes = bytes.saturating_add(4);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    if block == 0 {
        return 0;
    }
    let items = block.wrapping_add(4);
    e.mem.set_u32(block, count);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![items, INTERP_ITEM_SIZE, count, INTERP_ITEM_CONSTRUCT],
    );
    items
}

/// Releases each item's interpolator, from the last, and deallocates the array (from its count
/// word).
fn delete_interp_items(e: &mut Engine, items: u32) {
    let block = items.wrapping_sub(4);
    let count = e.mem.u32(block);
    let mut item = items.wrapping_add(count.wrapping_mul(INTERP_ITEM_SIZE));
    let mut remaining = count as i32;
    loop {
        remaining = remaining.wrapping_sub(1);
        if remaining < 0 {
            break;
        }
        item = item.wrapping_sub(INTERP_ITEM_SIZE);
        let interpolator = e.mem.u32(item);
        if interpolator != 0 {
            release(e, interpolator);
        }
    }
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

/// The morph target at `index` of the morph data, or 0 when `index` is not below the target
/// count.
fn morph_target(e: &Engine, data: u32, index: u32) -> u32 {
    if index < e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS)) {
        e.mem
            .u32(data.wrapping_add(DATA_TARGETS))
            .wrapping_add(index.wrapping_mul(MORPH_TARGET_SIZE))
    } else {
        0
    }
}

/// The interpolator count (`008d3ed0`).
fn interpolator_count(e: &mut Engine, this: u32) -> u32 {
    e.call(INTERPOLATOR_COUNT, &args![this]).u32()
}

/// Item `index`'s weight as its bits (an `FLD`/`FSTP` copy), or 0.0 without items.
fn item_weight(e: &Engine, this: u32, index: u16) -> u32 {
    let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
    if items == 0 {
        return 0;
    }
    let at = items.wrapping_add(u32::from(index) * INTERP_ITEM_SIZE + ITEM_WEIGHT);
    x87_quiet_bits(e.mem.u32(at))
}

/// The constructor body `CreateObject` and `CreateClone` run on a new block: the
/// `NiInterpController` constructor, the vtable, no morph data and no items, flags 0 and the four
/// bools false.
fn construct_in(e: &mut Engine, object: u32) {
    e.call(INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, NI_GEOM_MORPHER_CONTROLLER_VTABLE);
    e.mem.set_u32(object.wrapping_add(MORPH_DATA), 0);
    e.mem.set_u16(object.wrapping_add(MORPHER_FLAGS), 0);
    e.mem.set_u32(object.wrapping_add(INTERP_ITEMS), 0);
    for flag in [
        NEED_PRE_DISPLAY,
        IGNORE_BASE_TARGET,
        ALWAYS_UPDATE,
        BOUND_CALCULATED,
    ] {
        e.mem.set_u8(object.wrapping_add(flag), 0);
    }
}

/// The body of [`rebuild_items`]: the old items' interpolators are released and the array freed;
/// the pointer is cleared; with morph data that has targets a new array of that many items takes
/// its place.
fn rebuild_items_in(e: &mut Engine, this: u32) {
    let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
    if items != 0 {
        delete_interp_items(e, items);
    }
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    e.mem.set_u32(this.wrapping_add(INTERP_ITEMS), 0);
    if data == 0 {
        return;
    }
    let count = e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS));
    if count == 0 {
        return;
    }
    let items = new_interp_items(e, count);
    e.mem.set_u32(this.wrapping_add(INTERP_ITEMS), items);
}

/// The body of [`set_morph_data`]: sets the morph data (counted; the old one released), rebuilds
/// the items and, when the low byte of `notify` is set, runs slot `0xec`.
fn set_morph_data_in(e: &mut Engine, this: u32, data: u32, notify: u32) {
    assign_pointer(e, this.wrapping_add(MORPH_DATA), data);
    rebuild_items_in(e, this);
    if notify & 0xff != 0 {
        e.vcall(this, SLOT_AFTER_DATA, &args![]);
    }
}

/// Whether the object's class (`GetRTTI`, slot 8) or one of its bases is `rtti`.
fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut record = e.vcall(object, SLOT_GET_RTTI, &args![]).u32();
    while record != 0 {
        if record == rtti {
            return true;
        }
        record = e.mem.u32(record.wrapping_add(4));
    }
    false
}

/// The viewer-string array append the compiler inlined with the string in the stack word
/// `slot`: grows the array (16-bit size +0xA, capacity +8, grow-by +0xE) when full, then `SetAt`
/// at the old size with the slot's address.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
}

/// The inline `NiTPrimitiveArray::SetAtGrow` of `string` at the array's size (data +4, 16-bit
/// size +0xA, capacity +8, used count +0xC, grow-by +0xE): grows when full; a slot at or past the
/// (new) size makes the size one more, the used count counting a non-null string; inside it the
/// used count follows the change between null and non-null; then the slot is set.
fn set_at_grow(e: &mut Engine, strings: u32, string: u32) {
    let index = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if index >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + index]);
    }
    let used = strings.wrapping_add(0xc);
    if index >= u32::from(e.mem.u16(strings.wrapping_add(0xa))) {
        e.mem
            .set_u16(strings.wrapping_add(0xa), low_half(index + 1));
        if string != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else if string != 0 {
        let data = e.mem.u32(strings.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index * 4)) == 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(1));
        }
    } else {
        let data = e.mem.u32(strings.wrapping_add(4));
        if e.mem.u32(data.wrapping_add(index * 4)) != 0 {
            e.mem.set_u16(used, e.mem.u16(used).wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(strings.wrapping_add(4));
    e.mem.set_u32(data.wrapping_add(index * 4), string);
}

// Typed from 00a3a730
/// Unnamed in the engine map (thiscall, two words): the
/// object's virtual slot `0xa0` with `(0, task, priority, 1)`; its result is returned. `Update`
/// queues its update task through it on the object at `011f5b04`.
pub fn queue_update_task(e: &mut Engine, this: Ptr, task: u32, priority: u32) -> u32 {
    e.vcall(
        this.addr(),
        SLOT_OWNER_QUEUE,
        &args![0u32, task, priority, 1u32],
    )
    .u32()
}

// Typed from 00a3a750
/// `NiGeomMorpherController::SetTarget` (Xbox PDB): when the target's slot `0x18` answers 0 the
/// controller's target is cleared (`NiTimeController::SetTarget(0)`); otherwise it is set and,
/// with morph data, slot `0xec` runs and the bound-calculated flag (+0x43) is set.
pub fn set_target(e: &mut Engine, this: Ptr, target: Ptr) {
    if e.vcall(target.addr(), SLOT_TARGET_CHECK, &args![]).u32() == 0 {
        e.call(TIME_CONTROLLER_SET_TARGET, &args![this, 0u32]);
        return;
    }
    e.call(TIME_CONTROLLER_SET_TARGET, &args![this, target]);
    if e.mem.u32(this.addr().wrapping_add(MORPH_DATA)) != 0 {
        e.vcall(this.addr(), SLOT_AFTER_DATA, &args![]);
        e.mem.set_u8(this.addr().wrapping_add(BOUND_CALCULATED), 1);
    }
}

// Typed from 00a3a7a0
/// `NiGeomMorpherController::GuaranteeTimeRange` (Xbox PDB): for each morph target index
/// (re-reading the target count each time), the interpolator at that index (slot `0xc4`) gets
/// `GuaranteeTimeRange(start, end)` (its slot `0xc4`), the floats copied through the x87 (a
/// signalling NaN quieted).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    let this = this.addr();
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    if e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS)) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let interpolator = e.vcall(this, SLOT_GET_INTERPOLATOR, &args![index]).u32();
        if interpolator != 0 {
            let start = x87_quiet(start).to_bits();
            let end = x87_quiet(end).to_bits();
            e.vcall(interpolator, SLOT_GUARANTEE_TIME_RANGE, &args![start, end]);
        }
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        index = index.wrapping_add(1);
        if index >= e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS)) {
            break;
        }
    }
}

// Typed from 00a3a7f0
/// `NiGeomMorpherController::RegisterStreamables` (Xbox PDB): false when the base's
/// `RegisterStreamables` (`00a2f8b0`) is; otherwise the morph data (when there is one) and each
/// interpolator (slot `0xc4`, for 16-bit indices below the interpolator count, slot `0xb4`, asked
/// again after each) register with the stream (their slot `0x54`). True.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let this = this.addr();
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    let mut index = 0u32;
    let mut count = e.vcall(this, SLOT_INTERPOLATOR_COUNT, &args![]).u16();
    while low_half(index) < count {
        let interpolator = e.vcall(this, SLOT_GET_INTERPOLATOR, &args![index]).u32();
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_REGISTER_STREAMABLES, &args![stream]);
        }
        index = index.wrapping_add(1);
        count = e.vcall(this, SLOT_INTERPOLATOR_COUNT, &args![]).u16();
    }
    true
}

// Typed from 00a3a870
/// `NiGeomMorpherController::GetInterpolatorID` (Xbox PDB): the name handle of the morph target
/// at `index` (`00a41590` gives the name's address); an index past the target count reads it
/// through a null target, as the exe does.
pub fn get_interpolator_id(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(MORPH_DATA));
    let target = morph_target(e, data, u32::from(index));
    let name = e.call(MORPH_TARGET_NAME, &args![target]).u32();
    e.mem.u32(name)
}

// Typed from 00a3a8b0
/// `NiGeomMorpherController::SetInterpolator` (Xbox PDB): stores `interpolator` (counted; the old
/// one released) as item `index`'s.
pub fn set_interpolator(e: &mut Engine, this: Ptr, interpolator: u32, index: u16) {
    let items = e.mem.u32(this.addr().wrapping_add(INTERP_ITEMS));
    let slot = items.wrapping_add(u32::from(index) * INTERP_ITEM_SIZE);
    assign_pointer(e, slot, interpolator);
}

// Typed from 00a3a900
/// `NiGeomMorpherController::CreatePoseInterpolator` (Xbox PDB): a new `NiFloatInterpolator`
/// (0x18 bytes, `00a3c390`) posed at item `index`'s weight (0.0 without items); 0 when the
/// allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, index: u16) -> u32 {
    let weight = item_weight(e, this.addr(), index);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    if block == 0 {
        return 0;
    }
    e.call(
        FLOAT_INTERPOLATOR_CONSTRUCT_VALUE,
        &args![block, x87_quiet_bits(weight)],
    )
    .u32()
}

// Typed from 00a3a940
/// The `InterpItem` constructor (Ghidra has no function here; the address `LoadBinary` and
/// `00a3b460` hand the vector constructor iterator): no interpolator, weight 0.0. Returns
/// `this`.
pub fn interp_item_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_f32(this.addr().wrapping_add(ITEM_WEIGHT), 0.0);
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 00a3a950
/// `NiGeomMorpherController::ResetTimeExtrema` (Xbox PDB): unless the controller is managed
/// (flag bit 5 of the byte at +8), the key times start from the floats at `01096ce0` (low) and
/// `01015f5c` (high) and widen to every interpolator's active time range (slot `0xc0` into two
/// stack floats that start from the same two values): a range start below the low key time or a
/// range end above the high one replaces it (NaN replaces nothing). The target count is read once
/// (0 without morph data).
pub fn reset_time_extrema(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    if (e.mem.u8(this.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        return;
    }
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    let count = if data != 0 {
        e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS))
    } else {
        0
    };
    let lo = x87_quiet_bits(e.mem.u32(EXTREMA_START_LO));
    e.mem.set_u32(this.wrapping_add(LO_KEY_TIME), lo);
    let hi = x87_quiet_bits(e.mem.u32(EXTREMA_START_HI));
    e.mem.set_u32(this.wrapping_add(HI_KEY_TIME), hi);
    // Frame: the range start +0, the range end +4.
    e.with_stack(8, |e, frame| {
        let start = frame.addr();
        let end = start + 4;
        for index in 0..count {
            let interpolator = e.vcall(this, SLOT_GET_INTERPOLATOR, &args![index]).u32();
            if interpolator == 0 {
                continue;
            }
            let hi = x87_quiet_bits(e.mem.u32(EXTREMA_START_HI));
            e.mem.set_u32(end, hi);
            let lo = x87_quiet_bits(e.mem.u32(EXTREMA_START_LO));
            e.mem.set_u32(start, lo);
            e.vcall(interpolator, SLOT_GET_ACTIVE_TIME_RANGE, &args![start, end]);
            let range_start = x87_load32(e.mem.u32(start));
            let lo = x87_load32(e.mem.u32(this.wrapping_add(LO_KEY_TIME)));
            if range_start < lo {
                e.mem.set_u32(
                    this.wrapping_add(LO_KEY_TIME),
                    x87_quiet_bits(e.mem.u32(start)),
                );
            }
            let range_end = x87_load32(e.mem.u32(end));
            let hi = x87_load32(e.mem.u32(this.wrapping_add(HI_KEY_TIME)));
            if hi < range_end {
                e.mem.set_u32(
                    this.wrapping_add(HI_KEY_TIME),
                    x87_quiet_bits(e.mem.u32(end)),
                );
            }
        }
    });
}

// Typed from 00a3aba0
/// `NiGeomMorpherController::OnPreDisplay` (Xbox PDB): with a target and the pre-display flag
/// (+0x40) set, the target's geometry data is marked changed (`MarkAsChanged(1)`), its slot
/// `0xa0` runs when bit 0 of the morpher flags (+0x34) is set and the data's word at +0x24 is
/// non-zero, and the flag is cleared.
pub fn on_pre_display(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let target = e.mem.u32(this.wrapping_add(TARGET));
    if target == 0 || e.mem.u8(this.wrapping_add(NEED_PRE_DISPLAY)) == 0 {
        return;
    }
    let geometry = e.mem.u32(target.wrapping_add(GEOMETRY_DATA));
    e.call(MARK_AS_CHANGED, &args![geometry, 1u32]);
    if e.mem.u8(this.wrapping_add(MORPHER_FLAGS)) & 1 != 0
        && e.mem.u32(geometry.wrapping_add(0x24)) != 0
    {
        e.vcall(geometry, SLOT_GEOMETRY_DATA_A0, &args![]);
    }
    e.mem.set_u8(this.wrapping_add(NEED_PRE_DISPLAY), 0);
}

// Typed from 00a3abe0
/// `NiGeomMorpherController::CalculateMorphBound` (Xbox PDB): the bound of all morph targets
/// (`NiBound::ComputeFromData` on the first, then on each other merged in with
/// `NiBound::Merge`; a target index past the count gives a null target), or the zero centre
/// (`011f426c`) and radius 0.0 without targets, stored as the geometry data's bound (the radius
/// through the x87 stack).
pub fn calculate_morph_bound(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    let count = e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS));
    // Frame: the bound being built +0 (centre, radius), the next target's bound +0x10.
    e.with_stack(0x20, |e, frame| {
        let bound = frame.addr();
        let other = bound + 0x10;
        if count == 0 {
            for k in 0..3 {
                let word = e.mem.u32(EMPTY_BOUND_CENTER + 4 * k);
                e.mem.set_u32(bound + 4 * k, word);
            }
            e.mem.set_f32(bound + 0xc, 0.0);
        } else {
            let first = e.mem.u32(data.wrapping_add(DATA_TARGETS));
            let vertices = e.mem.u32(first);
            let vertex_count = e.mem.u32(data.wrapping_add(DATA_NUM_VERTS));
            e.call(
                BOUND_COMPUTE_FROM_DATA,
                &args![bound, vertex_count, vertices],
            );
            let mut i = 1u32;
            while i < count {
                let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
                let target = morph_target(e, data, i);
                let vertices = e.mem.u32(target);
                let vertex_count = e.mem.u32(data.wrapping_add(DATA_NUM_VERTS));
                e.call(
                    BOUND_COMPUTE_FROM_DATA,
                    &args![other, vertex_count, vertices],
                );
                e.call(BOUND_MERGE, &args![bound, other]);
                i += 1;
            }
        }
        let target = e.mem.u32(this.wrapping_add(TARGET));
        let geometry = e
            .mem
            .u32(target.wrapping_add(GEOMETRY_DATA))
            .wrapping_add(GEOMETRY_BOUND);
        let x = e.mem.u32(bound);
        e.mem.set_u32(geometry, x);
        let y = e.mem.u32(bound + 4);
        e.mem.set_u32(geometry.wrapping_add(4), y);
        let radius = x87_quiet_bits(e.mem.u32(bound + 0xc));
        e.mem.set_u32(geometry.wrapping_add(0xc), radius);
        let z = e.mem.u32(bound + 8);
        e.mem.set_u32(geometry.wrapping_add(8), z);
    });
}

// Typed from 00a3acb0
/// `NiGeomMorpherController::ProcessClone` (Xbox PDB): `NiTimeController::ProcessClone`, then
/// each item's interpolator's process clone (slot `0x68`) for the items up to the interpolator
/// count (a 16-bit index).
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, cloning]);
    let this = this.addr();
    let mut counter = 0u32;
    if interpolator_count(e, this) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
        let interpolator = e.mem.u32(items.wrapping_add(index * INTERP_ITEM_SIZE));
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_PROCESS_CLONE, &args![cloning]);
        }
        counter = counter.wrapping_add(1);
        index = u32::from(low_half(counter));
        if index >= interpolator_count(e, this) {
            break;
        }
    }
}

// Typed from 00a3ad00
/// `NiGeomMorpherController::IsEqual` (Xbox PDB): the base's `IsEqual` (`00c283f0`), the morph
/// data's `IsEqual` with the other's data (slot `0x5c`), then per item up to the interpolator
/// count (`008d3ed0`, asked again after each): both or neither interpolator, the other's
/// interpolator `IsEqual` this one's, and equal weights (unordered is unequal).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let this = this.addr();
    let other = other.addr();
    let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
    let other_data = e.mem.u32(other.wrapping_add(MORPH_DATA));
    if !e.vcall(data, SLOT_IS_EQUAL, &args![other_data]).bool() {
        return false;
    }
    let mut index = 0u32;
    if interpolator_count(e, this) == 0 {
        return true;
    }
    loop {
        let offset = index.wrapping_mul(INTERP_ITEM_SIZE);
        let other_item = e
            .mem
            .u32(other.wrapping_add(INTERP_ITEMS))
            .wrapping_add(offset);
        let theirs = e.mem.u32(other_item);
        let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
        let ours = e.mem.u32(items.wrapping_add(offset));
        if theirs != 0 {
            if ours == 0 {
                return false;
            }
            if !e.vcall(theirs, SLOT_IS_EQUAL, &args![ours]).bool() {
                return false;
            }
        } else if ours != 0 {
            return false;
        }
        let other_weight = x87_load32(e.mem.u32(other_item.wrapping_add(ITEM_WEIGHT)));
        let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
        let weight = x87_load32(e.mem.u32(items.wrapping_add(offset + ITEM_WEIGHT)));
        if weight != other_weight {
            return false;
        }
        index = index.wrapping_add(1);
        if index >= interpolator_count(e, this) {
            return true;
        }
    }
}

// Typed from 00a3adc0
/// `NiGeomMorpherController::GetInterpolatorCount` (Xbox PDB): the morph data's target count in
/// AX (the upper half of EAX keeps the data pointer's), or 0 without morph data.
pub fn get_interpolator_count(e: &mut Engine, this: Ptr) -> u32 {
    let data = e.mem.u32(this.addr().wrapping_add(MORPH_DATA));
    if data == 0 {
        return 0;
    }
    (data & 0xffff_0000) | u32::from(e.mem.u16(data.wrapping_add(DATA_NUM_TARGETS)))
}

// Typed from 00a3add0
/// `NiGeomMorpherController::GetInterpolatorIndex` (Xbox PDB): the index of the morph target
/// named `name` (`NiStricmp`), or the "no index" word at `01096320` when `name` is null or no
/// target matches.
pub fn get_interpolator_index(e: &mut Engine, this: Ptr, name: u32) -> u16 {
    let this = this.addr();
    if name != 0 {
        let mut counter = 0u32;
        if interpolator_count(e, this) != 0 {
            let mut index = 0u32;
            loop {
                let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
                let target = morph_target(e, data, index);
                let target_name = e.call(MORPH_TARGET_NAME, &args![target]).u32();
                let text = e.mem.u32(target_name);
                if engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, text, name)
                ) == 0
                {
                    return low_half(counter);
                }
                counter = counter.wrapping_add(1);
                index = u32::from(low_half(counter));
                if index >= interpolator_count(e, this) {
                    break;
                }
            }
        }
    }
    e.mem.u16(NO_INDEX)
}

// Typed from 00a3ae50
/// `NiGeomMorpherController::SynchronizePoseInterpolator` (Xbox PDB):
/// `NiFloatInterpolator::SetPoseValue` with item `index`'s weight (0.0 without items) on the
/// interpolator as an `NiFloatInterpolator` (`00653290`), or on a null one when `interpolator` is
/// null.
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: u32, index: u16) {
    let weight = item_weight(e, this.addr(), index);
    let float_interpolator = if interpolator == 0 {
        0
    } else {
        e.call(
            DYNAMIC_CAST,
            &args![interpolator, NI_FLOAT_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    e.call(
        FLOAT_INTERPOLATOR_SET_POSE_VALUE,
        &args![float_interpolator, x87_quiet_bits(weight)],
    );
}

// Typed from 00a3aeb0
/// `NiGeomMorpherController::GetInterpolatorIndexFx` (Xbox PDB): the index of the morph target
/// whose name handle equals the fixed string at `name`, or the "no index" word at `01096320`.
pub fn get_interpolator_index_fx(e: &mut Engine, this: Ptr, name: Ptr) -> u16 {
    let this = this.addr();
    let mut counter = 0u32;
    if interpolator_count(e, this) != 0 {
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
            let target = morph_target(e, data, index);
            let target_name = e.call(MORPH_TARGET_NAME, &args![target]).u32();
            if e.mem.u32(target_name) == e.mem.u32(name.addr()) {
                return low_half(counter);
            }
            counter = counter.wrapping_add(1);
            index = u32::from(low_half(counter));
            if index >= interpolator_count(e, this) {
                break;
            }
        }
    }
    e.mem.u16(NO_INDEX)
}

// Typed from 00a3af10
/// Unnamed in the engine map: the `NiGeomMorpherController` destructor body (the deleting
/// destructor `00a3b530` runs it). Stores the vtable, releases the morph data and clears it,
/// releases every item's interpolator and frees the item array, releases the (now null) morph
/// data pointer again as the member destructor does, then jumps to the `NiTimeController`
/// destructor body (`00a6d290`).
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, NI_GEOM_MORPHER_CONTROLLER_VTABLE);
    let data = e.mem.u32(object.wrapping_add(MORPH_DATA));
    if data != 0 {
        release(e, data);
        e.mem.set_u32(object.wrapping_add(MORPH_DATA), 0);
    }
    let items = e.mem.u32(object.wrapping_add(INTERP_ITEMS));
    if items != 0 {
        delete_interp_items(e, items);
    }
    let data = e.mem.u32(object.wrapping_add(MORPH_DATA));
    if data != 0 {
        release(e, data);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
}

// Typed from 00a3afe0
/// `NiGeomMorpherController::TargetIsRequiredType` (Xbox PDB): whether there is a target and it
/// is an `NiGeometry` (its `GetRTTI` or a base is `011f4acc`).
pub fn target_is_required_type(e: &mut Engine, this: Ptr) -> bool {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    target != 0 && is_kind_of(e, target, NI_GEOMETRY_RTTI)
}

// Typed from 00a3b150
/// `NiGeomMorpherController::LoadBinary` (Xbox PDB): `NiInterpController::LoadBinary`; the flags
/// word (from the stream's word at +0x286, bits 5-10, before file version `0x0a000102`; read, 2
/// bytes, after); the morph data's link ID (`00a645b0`); from `0x04000002` the always-update
/// byte. From `0x0a010068`: before `0x14010003` the interpolators' link IDs
/// (`ReadMultipleLinkIDs`); from then on the item count (4 bytes), a new item array, and per item
/// (a 16-bit index) its interpolator (`ResolveLinkID`, counted) and weight (4 bytes).
///
/// Stack words follow the exe: two locals (`L1` at -8 and `L2` at -4 from the return address) and
/// the argument's own word.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(INTERP_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let this = this.addr();
    let stream = stream.addr();
    // Frame: L1 +0, L2 +4, the argument word +8.
    e.with_stack(12, |e, frame| {
        let l1 = frame.addr();
        let l2 = l1 + 4;
        let argument = l1 + 8;
        e.mem.set_u32(argument, stream);
        if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x0a00_0102 {
            let old = e.mem.u16(stream.wrapping_add(STREAM_OLD_FLAGS));
            e.mem
                .set_u16(this.wrapping_add(MORPHER_FLAGS), (old >> 5) & 0x3f);
        } else {
            stream_read(e, stream, this.wrapping_add(MORPHER_FLAGS), 2, 2, argument);
        }
        e.call(STREAM_READ_LINK_ID, &args![stream]);
        if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) >= 0x0400_0002 {
            stream_read(e, stream, argument, 1, 1, l1);
            let always = u8::from(e.mem.u8(argument) != 0);
            e.mem.set_u8(this.wrapping_add(ALWAYS_UPDATE), always);
        }
        let version = e.mem.u32(stream.wrapping_add(STREAM_VERSION));
        if version < 0x0a01_0068 {
            return;
        }
        if version < 0x1401_0003 {
            e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]);
            return;
        }
        stream_read(e, stream, argument, 4, 4, l1);
        let count = e.mem.u32(argument);
        let items = new_interp_items(e, count);
        e.mem.set_u32(this.wrapping_add(INTERP_ITEMS), items);
        if e.mem.u32(argument) == 0 {
            return;
        }
        let mut counter = 0u32;
        let mut index = 0u32;
        loop {
            let interpolator = e.call(RESOLVE_LINK_ID, &args![stream]).u32();
            let offset = index * INTERP_ITEM_SIZE;
            e.mem.set_u32(l2, offset);
            let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
            assign_pointer(e, items.wrapping_add(offset), interpolator);
            let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
            let weight = items.wrapping_add(offset).wrapping_add(ITEM_WEIGHT);
            stream_read(e, stream, weight, 4, 4, l2);
            counter = counter.wrapping_add(1);
            index = u32::from(low_half(counter));
            if index >= e.mem.u32(argument) {
                break;
            }
        }
    });
}

// Typed from 00a3b350
/// `NiGeomMorpherController::SaveBinary` (Xbox PDB): the base's `SaveBinary` (`00c27120`), the
/// flags word (2 bytes), the morph data's link ID (the stream's slot `0x30`), the always-update
/// byte (written from the argument's own stack word, its low byte), the target count (4 bytes; 0
/// without morph data), then per item its interpolator's link ID and its weight (4 bytes).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let this = this.addr();
    let stream = stream.addr();
    // Frame: the count +0, the component size word +4, the argument word +8.
    e.with_stack(12, |e, frame| {
        let count_word = frame.addr();
        let component = count_word + 4;
        let argument = count_word + 8;
        e.mem.set_u32(argument, stream);
        let flags = this.wrapping_add(MORPHER_FLAGS);
        stream_write(e, stream, flags, 2, 2, component);
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        e.vcall(stream, SLOT_SAVE_LINK_ID, &args![data]);
        let always = e.mem.u8(this.wrapping_add(ALWAYS_UPDATE));
        e.mem.set_u8(argument, always);
        stream_write(e, stream, argument, 1, 1, component);
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        let count = if data != 0 {
            e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS))
        } else {
            0
        };
        e.mem.set_u32(count_word, count);
        stream_write(e, stream, count_word, 4, 4, component);
        let mut index = 0u32;
        while index < e.mem.u32(count_word) {
            let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
            let interpolator = e.mem.u32(items.wrapping_add(index * INTERP_ITEM_SIZE));
            e.vcall(stream, SLOT_SAVE_LINK_ID, &args![interpolator]);
            let items = e.mem.u32(this.wrapping_add(INTERP_ITEMS));
            let weight = items.wrapping_add(index * INTERP_ITEM_SIZE + ITEM_WEIGHT);
            stream_write(e, stream, weight, 4, 4, component);
            index += 1;
        }
    });
}

// Typed from 00a3b460
/// Unnamed in the engine map : rebuilds the item array
/// ([`rebuild_items_in`]).
pub fn rebuild_items(e: &mut Engine, this: Ptr) {
    rebuild_items_in(e, this.addr());
}

// Typed from 00a3b530
/// `NiGeomMorpherController::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// at `00a3af10`, then the sized delete (`00aa1460`, `(this, size)`) of 0x44 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a3_af10, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 0x44u32)
        );
    }
    this
}

// Typed from 00a3b550
/// `NiGeomMorpherController::CreateObject` (registered through `NiStream::RegisterLoader` for
/// `"NiGeomMorpherController"` at `00a2daaf`; Ghidra has no function here): allocates 0x44 bytes
/// and, when that succeeds, constructs an empty controller in it. Returns it, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_GEOM_MORPHER_CONTROLLER_SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    construct_in(e, object);
    Ptr::new(object)
}

// Typed from 00a3b5a0
/// `NiGeomMorpherController::LinkObject` (Xbox PDB): `NiInterpController::LinkObject`, the morph
/// data from its link ID (counted). Before file version `0x14010003` the items are rebuilt
/// (`00a3b460`) and take the morph targets' weights. Then the interpolators: before
/// `0x0a010068`, with morph data, each target's (`00cc0760`) is set through slot `0xc8`;
/// otherwise, before `0x14010003`, each linked object (`GetNumberOfLinkIDs`,
/// `GetObjectFromLinkID`) is. Finally, with morph data, files up to `0x0401000c` pass the key
/// times to slot `0xe0`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(INTERP_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    let data = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign_pointer(e, object.wrapping_add(MORPH_DATA), data);
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x1401_0003 {
        rebuild_items_in(e, object);
        let mut i = 0u32;
        while i < interpolator_count(e, object) {
            let data = e.mem.u32(object.wrapping_add(MORPH_DATA));
            let target = morph_target(e, data, i);
            let weight = x87_quiet_bits(e.mem.u32(target.wrapping_add(TARGET_WEIGHT)));
            let items = e.mem.u32(object.wrapping_add(INTERP_ITEMS));
            e.mem.set_u32(
                items.wrapping_add(i * INTERP_ITEM_SIZE + ITEM_WEIGHT),
                weight,
            );
            i += 1;
        }
    }
    let version = e.mem.u32(stream.wrapping_add(STREAM_VERSION));
    let data = e.mem.u32(object.wrapping_add(MORPH_DATA));
    if version < 0x0a01_0068 && data != 0 {
        let count = e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS));
        for i in 0..count {
            let data = e.mem.u32(object.wrapping_add(MORPH_DATA));
            let target = morph_target(e, data, i);
            let interpolator = e.call(MORPH_TARGET_INTERPOLATOR, &args![target]).u32();
            e.vcall(object, SLOT_SET_INTERPOLATOR, &args![interpolator, i]);
        }
    } else if version < 0x1401_0003 {
        let count = e.call(GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
        for i in 0..count {
            let interpolator = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            e.vcall(object, SLOT_SET_INTERPOLATOR, &args![interpolator, i]);
        }
    }
    if e.mem.u32(object.wrapping_add(MORPH_DATA)) != 0
        && e.mem.u32(stream.wrapping_add(STREAM_VERSION)) <= 0x0401_000c
    {
        let lo = x87_quiet_bits(e.mem.u32(object.wrapping_add(LO_KEY_TIME)));
        let hi = x87_quiet_bits(e.mem.u32(object.wrapping_add(HI_KEY_TIME)));
        e.vcall(object, SLOT_SET_KEY_TIMES, &args![lo, hi]);
    }
}

// Typed from 00a3b700
// Translation incomplete: 00a3b700 - the /GS cookie check (00ec408c) guarding the 260-byte text buffer is not modelled
/// `NiGeomMorpherController::GetViewerStrings` (Xbox PDB; it does not run the base's): the class
/// name (`011f3728`), `"NumTargets"` and `"NumVertsPerTarget"` (0 without morph data), then one
/// string per morph target: `"%d %s = %0.2f"` with the index, the target's name and the
/// interpolator's value when the interpolator (slot `0xc4`) is an `NiBlendFloatInterpolator`
/// (+0x30) or else an `NiFloatInterpolator` (+0xc), otherwise `"%d %s"`; each formatted into the
/// stack buffer (`sprintf`), copied into a new block of length + 3 bytes (`00aa1070`,
/// `strcpy_s`) and stored with the inline `SetAtGrow`. A target index past the count gives a null
/// target, as the exe does.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let this = this.addr();
    let strings = strings.addr();
    // Frame (offsets from the stack pointer after the three saved registers): the string word
    // +0x20, the value float +0x2c, then the text buffer +0x38.
    e.with_stack(0x140, |e, frame| {
        let frame = frame.addr();
        let slot = frame + 0x20;
        let value_word = frame + 0x2c;
        let buffer = frame + 0x38;
        let class_name = e.mem.u32(NI_GEOM_MORPHER_CONTROLLER_RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        let count = if data != 0 {
            e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS))
        } else {
            0
        };
        let text = e
            .call(
                NI_GET_VIEWER_STRING_UNSIGNED,
                &args![TEXT_NUM_TARGETS, count],
            )
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        let verts = if data != 0 {
            e.mem.u32(data.wrapping_add(DATA_NUM_VERTS))
        } else {
            0
        };
        let text = e
            .call(
                NI_GET_VIEWER_STRING_UNSIGNED,
                &args![TEXT_NUM_VERTS_PER_TARGET, verts],
            )
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
        let count = if data != 0 {
            e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS))
        } else {
            0
        };
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < count {
            let data = e.mem.u32(this.wrapping_add(MORPH_DATA));
            let target = if index < e.mem.u32(data.wrapping_add(DATA_NUM_TARGETS)) {
                e.mem
                    .u32(data.wrapping_add(DATA_TARGETS))
                    .wrapping_add(offset)
            } else {
                0
            };
            let interpolator = e.vcall(this, SLOT_GET_INTERPOLATOR, &args![index]).u32();
            let mut value_at = None;
            if interpolator != 0 {
                let blend = is_kind_of(e, interpolator, NI_BLEND_FLOAT_INTERPOLATOR_RTTI);
                let plain = is_kind_of(e, interpolator, NI_FLOAT_INTERPOLATOR_RTTI);
                if blend {
                    value_at = Some(interpolator.wrapping_add(BLEND_FLOAT_VALUE));
                } else if plain {
                    value_at = Some(interpolator.wrapping_add(FLOAT_VALUE));
                }
            }
            if let Some(value_at) = value_at {
                let value = x87_quiet_bits(e.mem.u32(value_at));
                e.mem.set_u32(value_word, value);
                let name = e.call(MORPH_TARGET_NAME, &args![target]).u32();
                let name = e.mem.u32(name);
                let double = x87_load32(e.mem.u32(value_word)).to_bits();
                e.call(
                    SPRINTF,
                    &args![
                        buffer,
                        FORMAT_INDEX_NAME_WEIGHT,
                        index,
                        name,
                        low_word(double),
                        high_word(double)
                    ],
                );
            } else {
                let name = e.call(MORPH_TARGET_NAME, &args![target]).u32();
                let name = e.mem.u32(name);
                e.call(SPRINTF, &args![buffer, FORMAT_INDEX_NAME, index, name]);
            }
            let length = word_of_length(e.mem.cstr(buffer).len());
            let size = length.wrapping_add(3);
            let copy = e.call(NI_ALLOC, &args![size]).u32();
            e.call(STRCPY_S, &args![copy, size, buffer]);
            set_at_grow(e, strings, copy);
            offset = offset.wrapping_add(MORPH_TARGET_SIZE);
            index += 1;
        }
    });
}

// Typed from 00a3ba10
/// Unnamed in the engine map : sets the morph data (counted;
/// the old one released), rebuilds the items and, when the low byte of `notify` is set, runs slot
/// `0xec` ([`set_morph_data_in`]).
pub fn set_morph_data(e: &mut Engine, this: Ptr, data: u32, notify: u32) {
    set_morph_data_in(e, this.addr(), data, notify);
}

/// The body of [`copy_members`]: `NiGeomMorpherController`'s member copy into `destination` for
/// a clone made by `cloning`. The `NiInterpController` copy (`00a2f8a0`), the flags word, the
/// morph data (`00a3ba10`, notifying when the destination has a target), the always-update bytes
/// of both when the byte at `011f3724` is set, and per item (a 16-bit index, up to the
/// interpolator count) a clone of the interpolator (`00a5d3f0`, counted into the destination's
/// item) and the weight.
fn copy_members_in(e: &mut Engine, source: u32, target_controller: u32, cloning: u32) {
    e.call(
        INTERP_CONTROLLER_COPY_MEMBERS,
        &args![source, target_controller, cloning],
    );
    let flags = e.mem.u16(source.wrapping_add(MORPHER_FLAGS));
    e.mem
        .set_u16(target_controller.wrapping_add(MORPHER_FLAGS), flags);
    let data = e.mem.u32(source.wrapping_add(MORPH_DATA));
    if data != 0 {
        let notify = u32::from(e.mem.u32(target_controller.wrapping_add(TARGET)) != 0);
        set_morph_data_in(e, target_controller, data, notify);
    }
    if e.mem.u8(ALWAYS_UPDATE_CLONES) != 0 {
        e.mem.set_u8(source.wrapping_add(ALWAYS_UPDATE), 1);
        e.mem
            .set_u8(target_controller.wrapping_add(ALWAYS_UPDATE), 1);
    }
    let mut counter = 0u32;
    if interpolator_count(e, source) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let offset = index * INTERP_ITEM_SIZE;
        let item = e
            .mem
            .u32(source.wrapping_add(INTERP_ITEMS))
            .wrapping_add(offset);
        let interpolator = e.mem.u32(item);
        if interpolator != 0 {
            let clone = e.call(OBJECT_CLONE, &args![interpolator, cloning]).u32();
            let items = e.mem.u32(target_controller.wrapping_add(INTERP_ITEMS));
            assign_pointer(e, items.wrapping_add(offset), clone);
        }
        let weight = x87_quiet_bits(e.mem.u32(item.wrapping_add(ITEM_WEIGHT)));
        let items = e.mem.u32(target_controller.wrapping_add(INTERP_ITEMS));
        e.mem
            .set_u32(items.wrapping_add(offset + ITEM_WEIGHT), weight);
        counter = counter.wrapping_add(1);
        index = u32::from(low_half(counter));
        if index >= interpolator_count(e, source) {
            break;
        }
    }
}

// Typed from 00a3ba70
/// Unnamed in the engine map: `NiGeomMorpherController`'s member copy into `destination` for a
/// clone made by `cloning` ([`copy_members_in`]).
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    copy_members_in(e, this.addr(), destination.addr(), cloning);
}

// Typed from 00a3bb80
/// `NiGeomMorpherController::CreateClone` (Xbox PDB): allocates 0x44 bytes and, when that
/// succeeds, constructs an empty controller in it; then the member copy into it, and returns it.
/// When the allocation fails the member copy still runs, into address 0, and 0 is returned.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_GEOM_MORPHER_CONTROLLER_SIZE)
    );
    if object == 0 {
        copy_members_in(e, this.addr(), 0, cloning);
        return Ptr::new(0);
    }
    construct_in(e, object);
    copy_members_in(e, this.addr(), object, cloning);
    Ptr::new(object)
}
