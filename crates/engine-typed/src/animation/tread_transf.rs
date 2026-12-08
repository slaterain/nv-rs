//! `BSTreadTransfInterpolator`: a transform interpolator that lerps the links a tread controller
//! names, each link a start and an end `NiQuatTransform`, with the lerp value from its float data.
//!
//! The fields as the code reads them (Xbox PDB, same offsets on PC): the link array (+0xC, its
//! count in the word before), the link count (+0x10), the current and difference lerp (+0x14,
//! +0x18), the last lerp index (+0x1C) and the float data (+0x20, a `NiPointer`). A link
//! (`LinkInfo`, 0x44 bytes) holds its start (+0) and end (+0x20) transforms and its name (+0x40,
//! a pooled `NiFixedString` handle). The last time is `NiInterpolator`'s +8.
//!
//! The floats are the exe's x87 arithmetic on both threads ([`engine_core::x87`] reads the running
//! thread's control word), so the lerp rounds as the exe does at either precision.

use super::{forwarding, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

/// The class's vtable, and its size in the allocator's calls.
const VTABLE: u32 = 0x0109_79f4;
const OBJECT_SIZE: u32 = 0x24;
/// `BSTreadTransfInterpolator` fields: `Links` +0xC (`LinkInfo*`), `uiNumLinks` +0x10,
/// `fCurrLerp` +0x14, `fDiffLerp` +0x18, `uiLastLerpIdx` +0x1C, `spLerpData` +0x20.
const LINKS: u32 = 0xc;
const NUM_LINKS: u32 = 0x10;
const CURR_LERP: u32 = 0x14;
const DIFF_LERP: u32 = 0x18;
const LAST_LERP_INDEX: u32 = 0x1c;
const LERP_DATA: u32 = 0x20;
/// `NiInterpolator::m_fLastTime` +8.
const LAST_TIME: u32 = 0x8;
/// `BSTreadTransfInterpolator::LinkInfo` (Xbox PDB), 0x44 bytes: `Start` +0 and `End` +0x20
/// (`NiQuatTransform`, 8 words each), `Name` +0x40 (`NiFixedString`).
const LINK_INFO_SIZE: u32 = 0x44;
const LINK_END: u32 = 0x20;
const LINK_NAME: u32 = 0x40;
/// `NiFloatData` (Xbox PDB): `m_uiNumKeys` +8, `m_pkKeys` +0xC, `m_eType` +0x10, `m_ucKeySize`
/// +0x14.
const DATA_NUM_KEYS: u32 = 0x8;
const DATA_KEYS: u32 = 0xc;
const DATA_TYPE: u32 = 0x10;
const DATA_KEY_SIZE: u32 = 0x14;
/// The virtual slots the class's methods reach: the stream's `RegisterFixedString` (+0x20) and
/// `SaveLinkID` (+0x30), an object's `RegisterStreamables` (+0x54), and `GetChannelPosed`'s own
/// channel query (+0xE0).
const STREAM_SLOT_REGISTER_FIXED_STRING: u32 = 0x20;
const STREAM_SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_CHANNEL_QUERY: u32 = 0xe0;
/// The Ni allocator and the sized delete (`cdecl`), the `NiKeyBasedInterpolator` constructor
/// (`00a3ca10`) and destructor (`00a3ca30`), its `CopyMembers` (`00aa0ab0`), its
/// `RegisterStreamables` (`00aa0ad0`) and `SaveBinary` (`00a95ca0`, a folded thunk the family
/// holds as [`forwarding::bs_grab_ik_note_link_object`]).
const BASE_CONSTRUCTOR: u32 = 0x00a3_ca10;
const BASE_DESTRUCTOR: u32 = 0x00a3_ca30;
const BASE_COPY_MEMBERS: u32 = 0x00aa_0ab0;
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
/// The memory manager (`011f6238`) with its allocate and free, the compiler's vector constructor
/// iterator, the stream's fixed-string and link-id functions and `NiQuatTransform`'s stream
/// functions, and `InterlockedIncrement`/`InterlockedDecrement` (import slots, one word: the
/// address).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const STREAM_SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
const QUAT_TRANSFORM_SAVE_BINARY: u32 = 0x00a3_8b60;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiStream`'s output stream +0x250, whose write function is at +0xC and whose position is +4.
const STREAM_OUTPUT: u32 = 0x250;
/// `NiFloatKey::GenInterp` (`00a26b40`, `cdecl (time, keys, type, count, &last index, key size)`,
/// the value in `ST0`).
const FLOAT_KEY_GEN_INTERP: u32 = 0x00a2_6b40;
/// The pooled empty `NiFixedString` handle (`0109b220`), never counted.
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
/// The fresh transform's translation (`011a8400`, 3 words), rotation (`011f3704`, 4 words) and
/// scale (`01096b8c`, `float`) a new link copies.
const FRESH_TRANSLATE: u32 = 0x011a_8400;
const FRESH_ROTATE: u32 = 0x011f_3704;
const FRESH_SCALE: u32 = 0x0109_6b8c;

fn word(e: &Engine, address: u32) -> u32 {
    e.mem.u32(address)
}

/// The byte count of a counted `new[]` of `count` elements of `size` bytes: `count * size` (all
/// ones on overflow) plus the count word (all ones on a carry).
fn array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size).saturating_add(4)
}

/// Releases a pooled string: `InterlockedDecrement` of its count (`handle - 8`) unless it is the
/// empty string.
fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

/// Releases a reference-counted object: `InterlockedDecrement` of its count at +4 and, when that
/// reaches zero, `DeleteThis` (vtable +4).
fn release_object(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// The inline `NiPointer` assignment of `object` to the pointer at `slot`: nothing when it
/// already holds it; otherwise the old object released, the new one stored and counted
/// (`InterlockedIncrement` of its +4).
fn assign_object(e: &mut Engine, slot: u32, object: u32) {
    let old = word(e, slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_object(e, old);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// Destroys a counted `LinkInfo` array (`delete[]`): each name released, last first, then the
/// block (from its count word) freed.
fn delete_link_array(e: &mut Engine, links: u32) {
    let count = word(e, links.wrapping_sub(4));
    let mut index = count.wrapping_sub(1);
    while index as i32 >= 0 {
        let item = links.wrapping_add(index.wrapping_mul(LINK_INFO_SIZE));
        let name = word(e, item.wrapping_add(LINK_NAME));
        release_fixed_string(e, name);
        index = index.wrapping_sub(1);
    }
    e.call(
        MEMORY_MANAGER_FREE,
        &args![MEMORY_MANAGER, links.wrapping_sub(4)],
    );
}

/// A counted `new[]` of `count` `LinkInfo`s, each built by [`construct_link`]; null when the
/// allocation fails.
fn new_link_array(e: &mut Engine, count: u32) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, array_bytes(count, LINK_INFO_SIZE)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    let links = block.wrapping_add(4);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![links, LINK_INFO_SIZE, count, 0x00a4_33b0u32],
    );
    links
}

/// The fields a new interpolator gets after the base constructor: no links, both lerp floats 0.0
/// (one `FLDZ` stored twice), the vtable, no lerp data.
fn init_fields(e: &mut Engine, object: u32) {
    e.mem.set_f32(object.wrapping_add(CURR_LERP), 0.0);
    e.mem.set_u32(object.wrapping_add(LINKS), 0);
    e.mem.set_u32(object.wrapping_add(NUM_LINKS), 0);
    e.mem.set_f32(object.wrapping_add(DIFF_LERP), 0.0);
    e.mem.set_u32(object.wrapping_add(LAST_LERP_INDEX), 0);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(LERP_DATA), 0);
}

/// Copies the 8 words of a `NiQuatTransform` (`MOVSD.REP`).
fn copy_transform(e: &mut Engine, source: u32, target: u32) {
    for i in 0..8 {
        let value = word(e, source.wrapping_add(4 * i));
        e.mem.set_u32(target.wrapping_add(4 * i), value);
    }
}

/// One word through the stream's output: the component-size word set, the write function at the
/// output's +0xC run, and the output's position (+4) advanced by what it wrote.
fn stream_write(e: &mut Engine, stream: Ptr, buffer: u32, size: u32, component_size: u32) {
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

// Typed from 00a43350
/// `BSTreadTransfInterpolator::GetKeyContent` (`thiscall`, one stack word): 6 for any channel but
/// 0, 0 for channel 0 (`NEG`/`SBB`/`AND 6`); `this` is not read.
pub fn get_key_content(_e: &mut Engine, _this: Ptr, channel: u16) -> u32 {
    if channel != 0 {
        6
    } else {
        0
    }
}

// Typed from 00a43370
/// The class factory: `operator new(0x24)`, the `NiKeyBasedInterpolator` constructor, then no
/// links, both lerp floats 0.0, no lerp data and the class's vtable. Null when the allocation
/// fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    e.call(BASE_CONSTRUCTOR, &args![object]);
    init_fields(e, object);
    Ptr::new(object)
}

// Typed from 00a433b0
/// The `LinkInfo` constructor (given to the vector constructor iterator): `Start` and `End` each
/// take the fresh translation, rotation and scale (the scale through the FPU), and `Name` takes
/// the empty string's handle word without counting it. Answers `this`.
pub fn construct_link(e: &mut Engine, this: Ptr) -> Ptr {
    let item = this.addr();
    for transform in [item, item.wrapping_add(LINK_END)] {
        for i in 0..3 {
            let value = word(e, FRESH_TRANSLATE.wrapping_add(4 * i));
            e.mem.set_u32(transform.wrapping_add(4 * i), value);
        }
        for i in 0..4 {
            let value = word(e, FRESH_ROTATE.wrapping_add(4 * i));
            e.mem.set_u32(transform.wrapping_add(0xc + 4 * i), value);
        }
        let scale = x87_quiet_bits(word(e, FRESH_SCALE));
        e.mem.set_u32(transform.wrapping_add(0x1c), scale);
    }
    let empty = word(e, FIXED_STRING_EMPTY);
    e.mem.set_u32(item.wrapping_add(LINK_NAME), empty);
    this
}

// Typed from 00a43450
/// `BSTreadTransfInterpolator::RegisterStreamables`: the base `RegisterStreamables`
/// (`00aa0ad0`); when it is true, each link's name is registered with the stream (vtable +0x20)
/// and the lerp data registers itself (vtable +0x54) when there is one. Answers the base's
/// answer.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    let object = this.addr();
    let answer = e
        .call(BASE_REGISTER_STREAMABLES, &args![object, stream])
        .bool();
    if !answer {
        return false;
    }
    let mut index = 0u32;
    while index < word(e, object.wrapping_add(NUM_LINKS)) {
        let links = word(e, object.wrapping_add(LINKS));
        let name = links.wrapping_add(index.wrapping_mul(LINK_INFO_SIZE) + LINK_NAME);
        e.vcall(
            stream.addr(),
            STREAM_SLOT_REGISTER_FIXED_STRING,
            &args![name],
        );
        index = index.wrapping_add(1);
    }
    let data = word(e, object.wrapping_add(LERP_DATA));
    if data != 0 {
        e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    answer
}

// Typed from 00a434b0
/// `BSTreadTransfInterpolator::Update` (`thiscall`, three stack words, `RET 0xC`; the two words
/// after the time are not read): with lerp keys, the lerp value `v` at `time`
/// (`NiFloatKey::GenInterp`, the last index kept); when `time` went back (before the last time)
/// and `v` is below `fCurrLerp`, the lerp wrapped: `fDiffLerp = (1 - fCurrLerp) + v`; otherwise
/// `fDiffLerp = v - fCurrLerp`; `fCurrLerp = v`. The last time takes `time` in every case; true
/// is answered.
pub fn update(e: &mut Engine, this: Ptr, time: f32, _unused_2: u32, _unused_3: u32) -> bool {
    let object = this.addr();
    let time_bits = x87_quiet_bits(time.to_bits());
    let data = word(e, object.wrapping_add(LERP_DATA));
    let count = word(e, data.wrapping_add(DATA_NUM_KEYS));
    let key_size = u32::from(e.mem.u8(data.wrapping_add(DATA_KEY_SIZE)));
    let key_type = word(e, data.wrapping_add(DATA_TYPE));
    let keys = word(e, data.wrapping_add(DATA_KEYS));
    if count != 0 {
        let lerp = e.with_stack(4, |e, last_index| {
            let last_index = last_index.addr();
            let index = word(e, object.wrapping_add(LAST_LERP_INDEX));
            e.mem.set_u32(last_index, index);
            let value = e
                .call(
                    FLOAT_KEY_GEN_INTERP,
                    &args![time_bits, keys, key_type, count, last_index, key_size],
                )
                .f64();
            let index = word(e, last_index);
            e.mem.set_u32(object.wrapping_add(LAST_LERP_INDEX), index);
            x87_store32(value)
        });
        let value = x87_load32(lerp);
        let last = x87_load32(word(e, object.wrapping_add(LAST_TIME)));
        let current = x87_load32(word(e, object.wrapping_add(CURR_LERP)));
        if x87_load32(time_bits) < last && current > value {
            let one_minus = x87_sub(1.0, current);
            let diff = x87_add(one_minus, value);
            e.mem
                .set_u32(object.wrapping_add(DIFF_LERP), x87_store32(diff));
        } else {
            let diff = x87_sub(value, x87_m32(word(e, object.wrapping_add(CURR_LERP))));
            e.mem
                .set_u32(object.wrapping_add(DIFF_LERP), x87_store32(diff));
        }
        e.mem
            .set_u32(object.wrapping_add(CURR_LERP), x87_store32(value));
    }
    e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
    true
}

// Typed from 00a43560
/// `BSTreadTransfInterpolator::GetKeyCount`: for channel 0 with lerp data its key count; 0
/// otherwise.
pub fn get_key_count(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = word(e, this.addr().wrapping_add(LERP_DATA));
    if channel != 0 || data == 0 {
        return 0;
    }
    word(e, data.wrapping_add(DATA_NUM_KEYS))
}

// Typed from 00a43580
/// `BSTreadTransfInterpolator::GetKeyType`: for channel 0 with lerp data its key type; 0
/// otherwise.
pub fn get_key_type(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = word(e, this.addr().wrapping_add(LERP_DATA));
    if channel != 0 || data == 0 {
        return 0;
    }
    word(e, data.wrapping_add(DATA_TYPE))
}

// Typed from 00a435a0
/// `BSTreadTransfInterpolator::GetKeyArray`: for channel 0 with lerp data its keys; null
/// otherwise.
pub fn get_key_array(e: &mut Engine, this: Ptr, channel: u16) -> u32 {
    let data = word(e, this.addr().wrapping_add(LERP_DATA));
    if channel != 0 || data == 0 {
        return 0;
    }
    word(e, data.wrapping_add(DATA_KEYS))
}

// Typed from 00a435c0
/// `BSTreadTransfInterpolator::GetKeyStride`: for channel 0 with lerp data its key size byte; 0
/// otherwise (`AL` only).
pub fn get_key_stride(e: &mut Engine, this: Ptr, channel: u16) -> u8 {
    let data = word(e, this.addr().wrapping_add(LERP_DATA));
    if channel != 0 || data == 0 {
        return 0;
    }
    e.mem.u8(data.wrapping_add(DATA_KEY_SIZE))
}

// Typed from 00a435e0
/// `BSTreadTransfInterpolator::GetChannelPosed`: with lerp data its own virtual slot +0xE0 runs
/// on the channel word (its answer is dropped); always false.
pub fn get_channel_posed(e: &mut Engine, this: Ptr, channel: u32) -> bool {
    if word(e, this.addr().wrapping_add(LERP_DATA)) != 0 {
        e.vcall(this.addr(), SLOT_CHANNEL_QUERY, &args![channel]);
    }
    false
}

// Typed from 00a43600
/// `BSTreadTransfInterpolator::SaveBinary`: the base `SaveBinary` (`00a95ca0`), the link count
/// (4 bytes; the component size in the stack word, which then holds the loop counter), each
/// link's name (`SaveFixedString`) and its two transforms (`NiQuatTransform::SaveBinary`), then
/// the lerp data's link (`SaveLinkID`, the stream's vtable +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let object = this.addr();
    typed_call!(
        FAMILY,
        0x00a9_5ca0,
        forwarding::bs_grab_ik_note_link_object(e, this, stream)
    );
    e.with_stack(4, |e, argument| {
        let argument = argument.addr();
        e.mem.set_u32(argument, stream.addr());
        stream_write(e, stream, object.wrapping_add(NUM_LINKS), 4, argument);
        e.mem.set_u32(argument, 0);
        let mut offset = 0u32;
        while word(e, argument) < word(e, object.wrapping_add(NUM_LINKS)) {
            let links = word(e, object.wrapping_add(LINKS));
            let name = links.wrapping_add(offset + LINK_NAME);
            e.call(STREAM_SAVE_FIXED_STRING, &args![stream, name]);
            let start = word(e, object.wrapping_add(LINKS)).wrapping_add(offset);
            e.call(QUAT_TRANSFORM_SAVE_BINARY, &args![start, stream]);
            let end = word(e, object.wrapping_add(LINKS)).wrapping_add(offset + LINK_END);
            e.call(QUAT_TRANSFORM_SAVE_BINARY, &args![end, stream]);
            let counter = word(e, argument).wrapping_add(1);
            offset = offset.wrapping_add(LINK_INFO_SIZE);
            e.mem.set_u32(argument, counter);
        }
    });
    let data = word(e, object.wrapping_add(LERP_DATA));
    e.vcall(stream.addr(), STREAM_SLOT_SAVE_LINK_ID, &args![data]);
}

// Typed from 00a43690
/// `BSTreadTransfInterpolator::CopyMembers` (body): the base class's `CopyMembers`, then `dest`'s
/// link array destroyed and rebuilt with this one's count, each link's name assigned (counted)
/// and its two transforms copied word for word, the lerp data pointer assigned and both lerp
/// floats copied (through the FPU).
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: Ptr) {
    let this = this.addr();
    let dest = dest.addr();
    e.call(BASE_COPY_MEMBERS, &args![this, dest, cloning]);
    let old_links = word(e, dest.wrapping_add(LINKS));
    if old_links != 0 {
        delete_link_array(e, old_links);
    }
    let count = word(e, this.wrapping_add(NUM_LINKS));
    e.mem.set_u32(dest.wrapping_add(NUM_LINKS), count);
    let count = word(e, this.wrapping_add(NUM_LINKS));
    let links = new_link_array(e, count);
    e.mem.set_u32(dest.wrapping_add(LINKS), links);
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < word(e, this.wrapping_add(NUM_LINKS)) {
        let source = word(e, this.wrapping_add(LINKS)).wrapping_add(offset);
        let target = word(e, dest.wrapping_add(LINKS)).wrapping_add(offset);
        let name = word(e, source.wrapping_add(LINK_NAME));
        let target_name = target.wrapping_add(LINK_NAME);
        if word(e, target_name) != name {
            if name != e.global::<u32>(FIXED_STRING_EMPTY) {
                e.call(INTERLOCKED_INCREMENT, &args![name.wrapping_sub(8)]);
            }
            let old = word(e, target_name);
            release_fixed_string(e, old);
            e.mem.set_u32(target_name, name);
        }
        let target = word(e, dest.wrapping_add(LINKS)).wrapping_add(offset);
        let source = word(e, this.wrapping_add(LINKS)).wrapping_add(offset);
        copy_transform(e, source, target);
        let target = word(e, dest.wrapping_add(LINKS)).wrapping_add(offset + LINK_END);
        let source = word(e, this.wrapping_add(LINKS)).wrapping_add(offset + LINK_END);
        copy_transform(e, source, target);
        index = index.wrapping_add(1);
        offset = offset.wrapping_add(LINK_INFO_SIZE);
    }
    let data = word(e, this.wrapping_add(LERP_DATA));
    assign_object(e, dest.wrapping_add(LERP_DATA), data);
    let curr = x87_quiet_bits(word(e, this.wrapping_add(CURR_LERP)));
    e.mem.set_u32(dest.wrapping_add(CURR_LERP), curr);
    let diff = x87_quiet_bits(word(e, this.wrapping_add(DIFF_LERP)));
    e.mem.set_u32(dest.wrapping_add(DIFF_LERP), diff);
}

// Typed from 00a43840
/// `BSTreadTransfInterpolator::~BSTreadTransfInterpolator` (body): the class's vtable, the link
/// array destroyed (names released, block freed), the lerp data released, then the
/// `NiKeyBasedInterpolator` destructor (a tail jump).
pub fn destruct(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    let links = word(e, object.wrapping_add(LINKS));
    if links != 0 {
        delete_link_array(e, links);
    }
    let data = word(e, object.wrapping_add(LERP_DATA));
    if data != 0 {
        release_object(e, data);
    }
    e.call(BASE_DESTRUCTOR, &args![object]);
}

// Typed from 00a438d0
/// `BSTreadTransfInterpolator::LoadBinary`: the base class's `LoadBinary`; the link count read
/// (one 4-byte word through the stream reader's function at its +8, `cdecl (reader, this + 0x10,
/// 4, &4, 1)`, the answer added to the reader's +4); a new link array of that count (the old one
/// is not freed), each link's name, `Start` and `End` loaded; then the lerp data resolved from
/// its link id and assigned.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let object = this.addr();
    let stream_address = stream.addr();
    typed_call!(
        FAMILY,
        0x00aa_0ac0,
        forwarding::ni_key_based_interpolator_load_binary(e, this, stream)
    );
    let reader = word(e, stream_address.wrapping_add(0x24c));
    let read_function = word(e, reader.wrapping_add(8));
    let read = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(
            read_function,
            &args![reader, object.wrapping_add(NUM_LINKS), 4u32, size, 1u32],
        )
        .u32()
    });
    let position = word(e, reader.wrapping_add(4)).wrapping_add(read);
    e.mem.set_u32(reader.wrapping_add(4), position);
    let count = word(e, object.wrapping_add(NUM_LINKS));
    let links = new_link_array(e, count);
    e.mem.set_u32(object.wrapping_add(LINKS), links);
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < word(e, object.wrapping_add(NUM_LINKS)) {
        let item = word(e, object.wrapping_add(LINKS)).wrapping_add(offset);
        e.call(
            STREAM_LOAD_FIXED_STRING,
            &args![stream, item.wrapping_add(LINK_NAME)],
        );
        let item = word(e, object.wrapping_add(LINKS)).wrapping_add(offset);
        e.call(QUAT_TRANSFORM_LOAD_BINARY, &args![item, stream]);
        let item = word(e, object.wrapping_add(LINKS)).wrapping_add(offset);
        e.call(
            QUAT_TRANSFORM_LOAD_BINARY,
            &args![item.wrapping_add(LINK_END), stream],
        );
        index = index.wrapping_add(1);
        offset = offset.wrapping_add(LINK_INFO_SIZE);
    }
    let data = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    assign_object(e, object.wrapping_add(LERP_DATA), data);
}

// Typed from 00a439e0
/// `BSTreadTransfInterpolator::CreateClone`: a new object built as the factory builds it
/// (`operator new(0x24)`, base constructor, empty fields, the vtable), then this one's members
/// copied into it ([`copy_members`]); when the allocation fails the copy still runs, into null,
/// and null is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object != 0 {
        e.call(BASE_CONSTRUCTOR, &args![object]);
        init_fields(e, object);
    }
    typed_call!(
        FAMILY,
        0x00a4_3690,
        copy_members(e, this, Ptr::new(object), cloning)
    );
    Ptr::new(object)
}

// Typed from 00a43a50
/// `BSTreadTransfInterpolator::scalar deleting destructor`: the destructor ([`destruct`]), then
/// the sized delete of 0x24 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a4_3840, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}
