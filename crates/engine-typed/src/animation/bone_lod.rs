//! The bone LOD controller (`NiBoneLODController`): a time controller that switches a skeleton's
//! bones and skin instances by level of detail. It registers its skin instances as streamables,
//! links its bones, skin infos and skinned geometry, compares itself with another controller,
//! applies a LOD (bone flags and each skin's instance), clones itself, saves and loads its binary
//! form, and builds its viewer strings.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): the LOD (+0x34), the LOD
//! count (+0x38), two `NiTArray`s of `NiTPrimitiveSet` pointers (bones per LOD +0x3c, skin infos
//! per LOD +0x4c) and the `NiTPrimitiveSet` of skinned geometry (+0x5c). The animation runs on
//! the AI threads as well as main, but nothing here does float maths: the time `Update` takes is
//! not read, so every value is an integer, a pointer or a copy.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The class's `NiRTTI` record (`011f405c`), its vtable and object size (0x68 bytes).
const RTTI: u32 = 0x011f_405c;
const VTABLE: u32 = 0x0109_a2d4;
const OBJECT_SIZE: u32 = 0x68;
/// The vtables of the two arrays, and those the destructor lowers them to before freeing.
const BONE_ARRAY_VTABLE: u32 = 0x0109_a2c0;
const SKIN_ARRAY_VTABLE: u32 = 0x0109_a2c8;
const BONE_NI_T_ARRAY_VTABLE: u32 = 0x0109_a2a4;
const SKIN_NI_T_ARRAY_VTABLE: u32 = 0x0109_a2ac;
/// `NiBoneLODController`'s fields: the LOD, the LOD count, the bone sets, the skin infos and the
/// skinned geometry.
const LOD: u32 = 0x34;
const NUM_LODS: u32 = 0x38;
const BONE_ARRAY: u32 = 0x3c;
const SKIN_ARRAY: u32 = 0x4c;
const SKIN_SET: u32 = 0x5c;
/// `NiTArray`'s fields: the block (+4), capacity (+8), size (+0xa), count (+0xc) and grow-by (+0xe).
const ARRAY_BASE: u32 = 4;
const ARRAY_MAX_SIZE: u32 = 8;
const ARRAY_SIZE: u32 = 0xa;
const ARRAY_COUNT: u32 = 0xc;
const ARRAY_GROW_BY: u32 = 0xe;
/// `NiTPrimitiveSet`'s fields: the block (+0), capacity (+4) and used count (+8).
const SET_BASE: u32 = 0;
const SET_ALLOCED: u32 = 4;
const SET_USED: u32 = 8;
/// `NiBoneLODController::SkinInfo` (8 bytes): the geometry (+0) and the skin instance (+4).
const SKIN_INFO_GEOMETRY: u32 = 0;
const SKIN_INFO_INSTANCE: u32 = 4;
/// The geometry's skin-instance `NiPointer` (+0xbc) and `NiAVObject`'s flags (+0x30).
const GEOMETRY_SKIN_INSTANCE: u32 = 0xbc;
const AV_FLAGS: u32 = 0x30;
/// `NiTimeController`'s target (+0x2c).
const TARGET: u32 = 0x2c;
/// `NiNode::ms_RTTI` (`011f4428`) and the LOD every bone LOD controller is asked to show
/// (`011a90c4`, -1 for none).
const NI_NODE_RTTI: u32 = 0x011f_4428;
const GLOBAL_LOD: u32 = 0x011a_90c4;
/// `NiTimeController` functions (engine map names): `RegisterStreamables` (`00a6d0f0`),
/// `LinkObject` (`00a6d500`), `IsEqual` (`00a6cc80`), `ProcessClone` (`00a6d0c0`), `SaveBinary`
/// (`00a6d730`), `LoadBinary` (`00a6d5e0`); the constructor body (`00a6d220`), the destructor
/// body (`00a6d290`) and the member copy (`00a6cfe0`), unnamed in the engine map.
const TIME_CONTROLLER_REGISTER_STREAMABLES: u32 = 0x00a6_d0f0;
const TIME_CONTROLLER_LINK_OBJECT: u32 = 0x00a6_d500;
const TIME_CONTROLLER_IS_EQUAL: u32 = 0x00a6_cc80;
const TIME_CONTROLLER_PROCESS_CLONE: u32 = 0x00a6_d0c0;
const TIME_CONTROLLER_SAVE_BINARY: u32 = 0x00a6_d730;
const TIME_CONTROLLER_LOAD_BINARY: u32 = 0x00a6_d5e0;
const TIME_CONTROLLER_CONSTRUCT: u32 = 0x00a6_d220;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const TIME_CONTROLLER_COPY_MEMBERS: u32 = 0x00a6_cfe0;
/// The base `PostLinkObject` (`00a89af0`, a 3-byte body with no engine map name).
const BASE_POST_LINK_OBJECT: u32 = 0x00a8_9af0;
/// `NiStream::GetObjectFromLinkID` (`00a63430`) and the link-id read (`00a645b0`), and the
/// stream's vtable slot a linked object is saved through.
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_SAVE_LINK_SLOT: u32 = 0x30;
/// `NiTPointerMap::GetAt` (`00a53c30`), the pointer array's `SetSize` (`00a90180`) and `SetAt`
/// (`00ba3aa0`), and `NiTSet<NiNode*>::Realloc` (`00a311e0`).
const MAP_GET_AT: u32 = 0x00a5_3c30;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const SET_REALLOC: u32 = 0x00a3_11e0;
/// The `cdecl` allocate (`00aa1070`) and free (`00aa10f0`), `operator new` (`00aa13e0`) and the
/// sized delete (`00aa1460`).
const ALLOCATE: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
/// The allocator at `011f6238` whose `00aa3e40` hands out the sets and skin infos and whose
/// `00aa4060` takes them back.
const SMALL_ALLOCATOR: u32 = 0x011f_6238;
const SMALL_ALLOCATE: u32 = 0x00aa_3e40;
const SMALL_FREE: u32 = 0x00aa_4060;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`00a7d330`), its signed (`00a7d4d0`) and unsigned (`00a7d510`)
/// overloads, the viewer-string array's grow (`0096ad30`) and store (`0096ae90`), and the names
/// `"m_iLOD"` (`0109a394`) and `"m_uiNumLODs"` (`0109a388`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_SIGNED: u32 = 0x00a7_d4d0;
const NI_GET_VIEWER_STRING_UNSIGNED: u32 = 0x00a7_d510;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const NAME_LOD: u32 = 0x0109_a394;
const NAME_NUM_LODS: u32 = 0x0109_a388;

/// Releases a reference-counted object (`InterlockedDecrement` of +4, its vtable +4 deleting it
/// at zero).
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, 4, &args![]);
    }
}

/// `*slot = new` as `NiPointer` assignment does: when it changes, the old object is released and
/// the new one gains a reference.
fn assign_pointer(e: &mut Engine, slot: u32, new: u32) {
    let old = e.mem.u32(slot);
    if old == new {
        return;
    }
    if old != 0 {
        release(e, old);
    }
    e.mem.set_u32(slot, new);
    if new != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![new.wrapping_add(4)]);
    }
}

/// The element `index` of a pointer array.
fn array_item(e: &Engine, array: u32, index: u32) -> u32 {
    let base = e.mem.u32(array.wrapping_add(ARRAY_BASE));
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

/// The element `index` of a primitive set.
fn set_item(e: &Engine, set: u32, index: u32) -> u32 {
    let base = e.mem.u32(set.wrapping_add(SET_BASE));
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

/// A zeroed `NiTPrimitiveSet` from the small allocator, null when the allocation fails.
fn new_set(e: &mut Engine) -> u32 {
    let set = e
        .call(SMALL_ALLOCATE, &args![SMALL_ALLOCATOR, 0xcu32])
        .u32();
    if set != 0 {
        for offset in [0u32, 4, 8] {
            e.mem.set_u32(set.wrapping_add(offset), 0);
        }
    }
    set
}

/// A `SkinInfo` from the small allocator with its instance pointer cleared (the geometry word is
/// left as it is), null when the allocation fails.
fn new_skin_info(e: &mut Engine) -> u32 {
    let info = e.call(SMALL_ALLOCATE, &args![SMALL_ALLOCATOR, 8u32]).u32();
    if info != 0 {
        e.mem.set_u32(info.wrapping_add(SKIN_INFO_INSTANCE), 0);
    }
    info
}

/// The inlined `NiTPrimitiveArray::SetAt(index, value)`: the array grows (`SetSize` to the
/// grow-by plus the index) when the index reaches the capacity; the size becomes `index + 1`
/// past the end, and the count of non-null elements follows the change; then the element is
/// stored.
#[allow(clippy::cast_possible_truncation)]
fn array_set_at_inline(e: &mut Engine, array: u32, index: u32, value: u32) {
    if index >= u32::from(e.mem.u16(array.wrapping_add(ARRAY_MAX_SIZE))) {
        let grow_by = u32::from(e.mem.u16(array.wrapping_add(ARRAY_GROW_BY)));
        e.call(ARRAY_SET_SIZE, &args![array, grow_by.wrapping_add(index)]);
    }
    if index >= u32::from(e.mem.u16(array.wrapping_add(ARRAY_SIZE))) {
        e.mem
            .set_u16(array.wrapping_add(ARRAY_SIZE), index.wrapping_add(1) as u16);
        if value != 0 {
            let count = e.mem.u16(array.wrapping_add(ARRAY_COUNT));
            e.mem
                .set_u16(array.wrapping_add(ARRAY_COUNT), count.wrapping_add(1));
        }
    } else if value != 0 {
        if array_item(e, array, index) == 0 {
            let count = e.mem.u16(array.wrapping_add(ARRAY_COUNT));
            e.mem
                .set_u16(array.wrapping_add(ARRAY_COUNT), count.wrapping_add(1));
        }
    } else if array_item(e, array, index) != 0 {
        let count = e.mem.u16(array.wrapping_add(ARRAY_COUNT));
        e.mem
            .set_u16(array.wrapping_add(ARRAY_COUNT), count.wrapping_add(0xffff));
    }
    let base = e.mem.u32(array.wrapping_add(ARRAY_BASE));
    e.mem
        .set_u32(base.wrapping_add(index.wrapping_mul(4)), value);
}

/// The inlined `NiTPrimitiveSet::Add(value)`: a full set grows to twice its capacity (1 when
/// empty) into a new block (`00aa1070`; none for a size of 0) holding the used elements, the old
/// block freed (`00aa10f0`); then the value is appended.
fn set_add_inline(e: &mut Engine, set: u32, value: u32) {
    let alloced = e.mem.u32(set.wrapping_add(SET_ALLOCED));
    if e.mem.u32(set.wrapping_add(SET_USED)) == alloced {
        let size = if alloced > 0 {
            alloced.wrapping_add(alloced)
        } else {
            1
        };
        if size != alloced {
            let block = if size != 0 {
                let block = e.call(ALLOCATE, &args![size.wrapping_mul(4)]).u32();
                let mut index = 0u32;
                while index < e.mem.u32(set.wrapping_add(SET_USED)) {
                    let item = set_item(e, set, index);
                    e.mem
                        .set_u32(block.wrapping_add(index.wrapping_mul(4)), item);
                    index += 1;
                }
                block
            } else {
                0
            };
            let old = e.mem.u32(set.wrapping_add(SET_BASE));
            e.call(FREE, &args![old]);
            e.mem.set_u32(set.wrapping_add(SET_BASE), block);
            e.mem.set_u32(set.wrapping_add(SET_ALLOCED), size);
        }
    }
    let used = e.mem.u32(set.wrapping_add(SET_USED));
    let base = e.mem.u32(set.wrapping_add(SET_BASE));
    e.mem
        .set_u32(base.wrapping_add(used.wrapping_mul(4)), value);
    e.mem
        .set_u32(set.wrapping_add(SET_USED), used.wrapping_add(1));
}

/// The inlined clone-map lookup (`NiTPointerMap::GetAt` on the cloning process's map, its first
/// word): the map's hash (vtable +4) picks the bucket (+8), whose items (next +0, key +4, value
/// +8) are compared by the map's key compare (vtable +8). The value of the first match, if any.
fn clone_lookup(e: &mut Engine, cloning: Ptr, key: u32) -> Option<u32> {
    let map = e.mem.u32(cloning.addr());
    let bucket = e.vcall(map, 4, &args![key]).u32();
    let buckets = e.mem.u32(map.wrapping_add(8));
    let mut item = e.mem.u32(buckets.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item.wrapping_add(4));
        if e.vcall(map, 8, &args![key, item_key]).bool() {
            return Some(e.mem.u32(item.wrapping_add(8)));
        }
        item = e.mem.u32(item);
    }
    None
}

/// One 4-byte write through the stream's output (+0x250, its function at +0xC,
/// `cdecl (output, source, 4, component slot, 1)`), the answer added to the output's +4.
fn write_word(e: &mut Engine, stream: Ptr, source: u32, component: u32) {
    let output = e.mem.u32(stream.addr().wrapping_add(0x250));
    let write = e.mem.u32(output.wrapping_add(0xc));
    let answer = e
        .call(write, &args![output, source, 4u32, component, 1u32])
        .u32();
    let total = e.mem.u32(output.wrapping_add(4)).wrapping_add(answer);
    e.mem.set_u32(output.wrapping_add(4), total);
}

/// One 4-byte read through the stream's input (+0x24C, its function at +8,
/// `cdecl (input, destination, 4, component slot, 1)` with the component slot set to 4), the
/// answer added to the input's +4.
fn read_word(e: &mut Engine, stream: Ptr, destination: u32, component: u32) {
    let input = e.mem.u32(stream.addr().wrapping_add(0x24c));
    let read = e.mem.u32(input.wrapping_add(8));
    e.mem.set_u32(component, 4);
    let answer = e
        .call(read, &args![input, destination, 4u32, component, 1u32])
        .u32();
    let total = e.mem.u32(input.wrapping_add(4)).wrapping_add(answer);
    e.mem.set_u32(input.wrapping_add(4), total);
}

/// Appends `text` to a viewer-string array as the exe's inlined `Add` does: when the 16-bit size
/// (+0xA) has reached the capacity (+0x8) the array grows to the step (+0xE) plus the size, then
/// the string is stored at the old size (through a stack slot holding it).
fn push_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step.wrapping_add(size)]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a53d00
/// `NiBoneLODController::RegisterStreamables` (Xbox PDB; `thiscall`, one word: the stream):
/// false when `NiTimeController::RegisterStreamables` answers false; otherwise every skin
/// info's skin instance (when set) registers itself (vtable +0x54) and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(TIME_CONTROLLER_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let skins = this.addr().wrapping_add(SKIN_ARRAY);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(skins.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, skins, index);
        if set != 0 {
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let info = set_item(e, set, item);
                let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                if instance != 0 {
                    e.vcall(instance, 0x54, &args![stream]);
                }
                item += 1;
            }
        }
        index += 1;
    }
    true
}

// Typed from 00a53d70
/// `NiBoneLODController::LinkObject` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiTimeController::LinkObject`, then the linked objects in order
/// (`NiStream::GetObjectFromLinkID`): each bone of every LOD's set (stored while the index is
/// below the set's count, as the exe checks), each skin info's geometry and skin instance (a
/// `NiPointer` assignment), and each skinned geometry.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LINK_OBJECT, &args![this, stream]);
    let object = this.addr();
    let bones = object.wrapping_add(BONE_ARRAY);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(bones.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, bones, index);
        if set != 0 {
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
                if item < e.mem.u32(set.wrapping_add(SET_USED)) {
                    let base = e.mem.u32(set.wrapping_add(SET_BASE));
                    e.mem
                        .set_u32(base.wrapping_add(item.wrapping_mul(4)), linked);
                }
                item += 1;
            }
        }
        index += 1;
    }
    let skins = object.wrapping_add(SKIN_ARRAY);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(skins.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, skins, index);
        if set != 0 {
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let info = set_item(e, set, item);
                let geometry = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
                e.mem
                    .set_u32(info.wrapping_add(SKIN_INFO_GEOMETRY), geometry);
                let instance = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
                assign_pointer(e, info.wrapping_add(SKIN_INFO_INSTANCE), instance);
                item += 1;
            }
        }
        index += 1;
    }
    let geometries = object.wrapping_add(SKIN_SET);
    let mut item = 0u32;
    while item < e.mem.u32(geometries.wrapping_add(SET_USED)) {
        let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        if item < e.mem.u32(geometries.wrapping_add(SET_USED)) {
            let base = e.mem.u32(geometries.wrapping_add(SET_BASE));
            e.mem
                .set_u32(base.wrapping_add(item.wrapping_mul(4)), linked);
        }
        item += 1;
    }
}

// Typed from 00a53ea0
/// `NiBoneLODController::IsEqual` (Xbox PDB; `thiscall`, one word: the other controller):
/// `NiTimeController::IsEqual`, the same LOD, LOD count, array sizes (16-bit) and
/// skinned-geometry count; then for each LOD both bone sets null or both set with the same count
/// and every bone equal (its `IsEqual`, vtable +0x5C), the same for the skin sets (each info's
/// geometry, then its skin instance), and every skinned geometry equal.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(TIME_CONTROLLER_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let ours = this.addr();
    let theirs = other.addr();
    if e.mem.u32(ours.wrapping_add(LOD)) != e.mem.u32(theirs.wrapping_add(LOD))
        || e.mem.u32(ours.wrapping_add(NUM_LODS)) != e.mem.u32(theirs.wrapping_add(NUM_LODS))
    {
        return false;
    }
    let bone_size = e.mem.u16(ours.wrapping_add(BONE_ARRAY + ARRAY_SIZE));
    if bone_size != e.mem.u16(theirs.wrapping_add(BONE_ARRAY + ARRAY_SIZE)) {
        return false;
    }
    if e.mem.u16(ours.wrapping_add(SKIN_ARRAY + ARRAY_SIZE))
        != e.mem.u16(theirs.wrapping_add(SKIN_ARRAY + ARRAY_SIZE))
    {
        return false;
    }
    if e.mem.u32(ours.wrapping_add(SKIN_SET + SET_USED))
        != e.mem.u32(theirs.wrapping_add(SKIN_SET + SET_USED))
    {
        return false;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(ours.wrapping_add(BONE_ARRAY + ARRAY_SIZE))) {
        let set = array_item(e, ours.wrapping_add(BONE_ARRAY), index);
        let other_set = array_item(e, theirs.wrapping_add(BONE_ARRAY), index);
        if set == 0 {
            if other_set != 0 {
                return false;
            }
        } else {
            if other_set == 0 {
                return false;
            }
            let count = e.mem.u32(set.wrapping_add(SET_USED));
            if count != e.mem.u32(other_set.wrapping_add(SET_USED)) {
                return false;
            }
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let bone = set_item(e, set, item);
                let other_bone = set_item(e, other_set, item);
                if !e.vcall(bone, 0x5c, &args![other_bone]).bool() {
                    return false;
                }
                item += 1;
            }
        }
        index += 1;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(ours.wrapping_add(SKIN_ARRAY + ARRAY_SIZE))) {
        let set = array_item(e, ours.wrapping_add(SKIN_ARRAY), index);
        let other_set = array_item(e, theirs.wrapping_add(SKIN_ARRAY), index);
        if set == 0 {
            if other_set != 0 {
                return false;
            }
        } else {
            if other_set == 0 {
                return false;
            }
            let count = e.mem.u32(set.wrapping_add(SET_USED));
            if count != e.mem.u32(other_set.wrapping_add(SET_USED)) {
                return false;
            }
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let info = set_item(e, set, item);
                let other_info = set_item(e, other_set, item);
                let geometry = e.mem.u32(info.wrapping_add(SKIN_INFO_GEOMETRY));
                let other_geometry = e.mem.u32(other_info.wrapping_add(SKIN_INFO_GEOMETRY));
                if !e.vcall(geometry, 0x5c, &args![other_geometry]).bool() {
                    return false;
                }
                let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                let other_instance = e.mem.u32(other_info.wrapping_add(SKIN_INFO_INSTANCE));
                if !e.vcall(instance, 0x5c, &args![other_instance]).bool() {
                    return false;
                }
                item += 1;
            }
        }
        index += 1;
    }
    let mut item = 0u32;
    while item < e.mem.u32(ours.wrapping_add(SKIN_SET + SET_USED)) {
        let geometry = set_item(e, ours.wrapping_add(SKIN_SET), item);
        let other_geometry = set_item(e, theirs.wrapping_add(SKIN_SET), item);
        if !e.vcall(geometry, 0x5c, &args![other_geometry]).bool() {
            return false;
        }
        item += 1;
    }
    true
}

// Typed from 00a541f0
/// `NiBoneLODController::SetBoneLOD` (Xbox PDB; `thiscall`, one word: the LOD). False without
/// LODs, for the current LOD, or for one that is neither -1 nor in `0..m_uiNumLODs`. Otherwise
/// every bone of the LOD's set and of all later sets gets flag 2 in its `NiAVObject` flags and
/// the bones of earlier sets lose it; every skinned geometry gets flag 1 and loses flag 2; for a
/// LOD other than -1 each of its skin infos' geometry loses flag 1, gets flag 2 and takes the
/// info's skin instance (a `NiPointer` assignment at +0xBC). The LOD is stored and the answer
/// is true.
pub fn set_bone_lod(e: &mut Engine, this: Ptr, lod: i32) -> bool {
    let count = e.mem.u32(this.addr().wrapping_add(NUM_LODS));
    if count == 0 || e.mem.u32(this.addr().wrapping_add(LOD)) == lod as u32 {
        return false;
    }
    if lod != -1 && (lod <= -1 || lod as u32 >= count) {
        return false;
    }
    let object = this.addr();
    let bones = object.wrapping_add(BONE_ARRAY);
    let mut flagged = false;
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(bones.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, bones, index);
        if set != 0 {
            if index == lod as u32 {
                flagged = true;
            }
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let node = set_item(e, set, item);
                let flags = e.mem.u32(node.wrapping_add(AV_FLAGS));
                let flags = if flagged { flags | 2 } else { flags & !2 };
                e.mem.set_u32(node.wrapping_add(AV_FLAGS), flags);
                item += 1;
            }
        }
        index += 1;
    }
    let geometries = object.wrapping_add(SKIN_SET);
    let mut item = 0u32;
    while item < e.mem.u32(geometries.wrapping_add(SET_USED)) {
        let geometry = set_item(e, geometries, item);
        item += 1;
        let flags = e.mem.u32(geometry.wrapping_add(AV_FLAGS));
        e.mem
            .set_u32(geometry.wrapping_add(AV_FLAGS), (flags & !2) | 1);
    }
    if lod != -1 {
        let set = array_item(e, object.wrapping_add(SKIN_ARRAY), lod as u32);
        if set != 0 {
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let info = set_item(e, set, item);
                let geometry = e.mem.u32(info.wrapping_add(SKIN_INFO_GEOMETRY));
                let flags = e.mem.u32(geometry.wrapping_add(AV_FLAGS));
                e.mem
                    .set_u32(geometry.wrapping_add(AV_FLAGS), (flags & !1) | 2);
                let info = set_item(e, set, item);
                let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                assign_pointer(e, geometry.wrapping_add(GEOMETRY_SKIN_INSTANCE), instance);
                item += 1;
            }
        }
    }
    e.mem.set_u32(this.addr().wrapping_add(LOD), lod as u32);
    true
}

// Typed from 00a54340
/// `NiBoneLODController::PostLinkObject` (Xbox PDB; `thiscall`, one word: the stream): the base
/// `PostLinkObject` (`00a89af0`), then the stored LOD applied again ([`set_bone_lod`] after
/// setting the LOD to -1).
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_POST_LINK_OBJECT, &args![this, stream]);
    let lod = e.mem.u32(this.addr().wrapping_add(LOD));
    e.mem.set_u32(this.addr().wrapping_add(LOD), u32::MAX);
    e.call(0x00a5_41f0, &args![this, lod as i32]);
}

// Typed from 00a54440
/// `NiBoneLODController::ProcessClone` (Xbox PDB; `thiscall`, one word: the cloning process):
/// `NiTimeController::ProcessClone`, then this controller's clone from the cloning process's
/// map (`00a53c30` into a stack word the exe does not set first) is filled. For each LOD a new
/// bone set (null when this one has none) goes into the clone's bone array (grown when needed,
/// then `SetAt`, `00ba3aa0`), holding each bone's clone from the map (the bone itself when it
/// has none; full sets grow by `NiTSet::Realloc`); a new skin set (stored the inlined way) holds
/// new skin infos with each geometry's clone (or the geometry) and a clone of each skin instance
/// (vtable +0x48, a `NiPointer` assignment), after which the original instance's
/// `ProcessClone` (vtable +0x68) runs; every skinned geometry's clone (or the geometry) joins
/// the clone's set. Finally the clone's LOD is applied again ([`set_bone_lod`] after setting it
/// to -1).
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(TIME_CONTROLLER_PROCESS_CLONE, &args![this, cloning]);
    let object = this.addr();
    // The frame: the clone +0, the new set handed to `SetAt` +4.
    e.with_stack(8, |e, frame| {
        let clone_slot = frame.addr();
        let set_slot = clone_slot.wrapping_add(4);
        let map = e.mem.u32(cloning.addr());
        e.call(MAP_GET_AT, &args![map, this, clone_slot]);
        let clone = e.mem.u32(clone_slot);
        let clone_bones = clone.wrapping_add(BONE_ARRAY);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(object.wrapping_add(BONE_ARRAY + ARRAY_SIZE))) {
            let old = array_item(e, object.wrapping_add(BONE_ARRAY), index);
            let new = if old != 0 { new_set(e) } else { 0 };
            e.mem.set_u32(set_slot, new);
            if index >= u32::from(e.mem.u16(clone_bones.wrapping_add(ARRAY_MAX_SIZE))) {
                let grow_by = u32::from(e.mem.u16(clone_bones.wrapping_add(ARRAY_GROW_BY)));
                e.call(
                    ARRAY_SET_SIZE,
                    &args![clone_bones, grow_by.wrapping_add(index)],
                );
            }
            e.call(ARRAY_SET_AT, &args![clone_bones, index, set_slot]);
            if old != 0 {
                let mut item = 0u32;
                while item < e.mem.u32(old.wrapping_add(SET_USED)) {
                    let bone = set_item(e, old, item);
                    let value = clone_lookup(e, cloning, bone).unwrap_or(bone);
                    let alloced = e.mem.u32(new.wrapping_add(SET_ALLOCED));
                    if e.mem.u32(new.wrapping_add(SET_USED)) == alloced {
                        let size = if alloced > 0 {
                            alloced.wrapping_add(alloced)
                        } else {
                            1
                        };
                        e.call(SET_REALLOC, &args![new, size]);
                    }
                    let used = e.mem.u32(new.wrapping_add(SET_USED));
                    let base = e.mem.u32(new.wrapping_add(SET_BASE));
                    e.mem
                        .set_u32(base.wrapping_add(used.wrapping_mul(4)), value);
                    e.mem
                        .set_u32(new.wrapping_add(SET_USED), used.wrapping_add(1));
                    item += 1;
                }
            }
            index += 1;
        }
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(object.wrapping_add(SKIN_ARRAY + ARRAY_SIZE))) {
            let old = array_item(e, object.wrapping_add(SKIN_ARRAY), index);
            if old != 0 {
                let new = new_set(e);
                array_set_at_inline(e, clone.wrapping_add(SKIN_ARRAY), index, new);
                let mut item = 0u32;
                while item < e.mem.u32(old.wrapping_add(SET_USED)) {
                    let info = set_item(e, old, item);
                    let new_info = new_skin_info(e);
                    set_add_inline(e, new, new_info);
                    let geometry = e.mem.u32(info.wrapping_add(SKIN_INFO_GEOMETRY));
                    let value = match clone_lookup(e, cloning, geometry) {
                        Some(found) => found,
                        None => e.mem.u32(info.wrapping_add(SKIN_INFO_GEOMETRY)),
                    };
                    e.mem
                        .set_u32(new_info.wrapping_add(SKIN_INFO_GEOMETRY), value);
                    let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                    let instance_clone = e.vcall(instance, 0x48, &args![cloning]).u32();
                    assign_pointer(e, new_info.wrapping_add(SKIN_INFO_INSTANCE), instance_clone);
                    let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                    e.vcall(instance, 0x68, &args![cloning]);
                    item += 1;
                }
            } else {
                array_set_at_inline(e, clone.wrapping_add(SKIN_ARRAY), index, 0);
            }
            index += 1;
        }
        let mut item = 0u32;
        while item < e.mem.u32(object.wrapping_add(SKIN_SET + SET_USED)) {
            let geometry = set_item(e, object.wrapping_add(SKIN_SET), item);
            let value = clone_lookup(e, cloning, geometry).unwrap_or(geometry);
            set_add_inline(e, clone.wrapping_add(SKIN_SET), value);
            item += 1;
        }
        let lod = e.mem.u32(clone.wrapping_add(LOD));
        e.mem.set_u32(clone.wrapping_add(LOD), u32::MAX);
        e.call(0x00a5_41f0, &args![clone, lod as i32]);
    });
}

// Typed from 00a549d0
/// `NiBoneLODController::SaveBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiTimeController::SaveBinary`, then 4-byte writes of the LOD, the LOD count and the bone
/// array size; per LOD the bone set's count (0 for none) and each bone's link (the stream's
/// vtable +0x30); the skin array size, per LOD the skin set's count (0 for none) and each info's
/// geometry and skin instance links; the skinned-geometry count and their links. The counts are
/// written from two stack words and the stream argument's own word, as the exe swaps them
/// between value and component size.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    let link = |e: &mut Engine, linked: u32| {
        e.vcall(stream.addr(), STREAM_SAVE_LINK_SLOT, &args![linked]);
    };
    // The frame: two locals +0 and +4, then the stream argument's word (+0xC, past the return
    // address).
    e.with_stack(0x10, |e, frame| {
        let low = frame.addr();
        let high = low.wrapping_add(4);
        let argument = low.wrapping_add(0xc);
        e.mem.set_u32(argument, stream.addr());
        e.mem.set_u32(argument, 4);
        write_word(e, stream, object.wrapping_add(LOD), argument);
        e.mem.set_u32(argument, 4);
        write_word(e, stream, object.wrapping_add(NUM_LODS), argument);
        let bones = object.wrapping_add(BONE_ARRAY);
        let size = u32::from(e.mem.u16(bones.wrapping_add(ARRAY_SIZE)));
        e.mem.set_u32(low, size);
        e.mem.set_u32(argument, 4);
        write_word(e, stream, low, argument);
        e.mem.set_u32(argument, 0);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(bones.wrapping_add(ARRAY_SIZE))) {
            let set = array_item(e, bones, index);
            if set != 0 {
                let used = e.mem.u32(set.wrapping_add(SET_USED));
                e.mem.set_u32(high, used);
                e.mem.set_u32(low, 4);
                write_word(e, stream, high, low);
                let mut item = 0u32;
                while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                    let bone = set_item(e, set, item);
                    link(e, bone);
                    item += 1;
                }
            } else {
                e.mem.set_u32(low, 0);
                e.mem.set_u32(high, 4);
                write_word(e, stream, low, high);
            }
            index += 1;
            e.mem.set_u32(argument, index);
        }
        let skins = object.wrapping_add(SKIN_ARRAY);
        let size = u32::from(e.mem.u16(skins.wrapping_add(ARRAY_SIZE)));
        e.mem.set_u32(high, size);
        e.mem.set_u32(argument, 4);
        write_word(e, stream, high, argument);
        e.mem.set_u32(argument, 0);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(skins.wrapping_add(ARRAY_SIZE))) {
            let set = array_item(e, skins, index);
            e.mem.set_u32(high, 4);
            if set != 0 {
                let used = e.mem.u32(set.wrapping_add(SET_USED));
                e.mem.set_u32(low, used);
                write_word(e, stream, low, high);
                let mut item = 0u32;
                while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                    let info = set_item(e, set, item);
                    e.mem.set_u32(high, info);
                    let geometry = e.mem.u32(info.wrapping_add(SKIN_INFO_GEOMETRY));
                    link(e, geometry);
                    let info = e.mem.u32(high);
                    let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                    link(e, instance);
                    item += 1;
                }
            } else {
                e.mem.set_u32(low, 0);
                write_word(e, stream, low, high);
            }
            index += 1;
            e.mem.set_u32(argument, index);
        }
        let geometries = object.wrapping_add(SKIN_SET);
        let count = e.mem.u32(geometries.wrapping_add(SET_USED));
        e.mem.set_u32(high, count);
        e.mem.set_u32(argument, 4);
        write_word(e, stream, high, argument);
        let mut item = 0u32;
        while item < e.mem.u32(geometries.wrapping_add(SET_USED)) {
            let geometry = set_item(e, object.wrapping_add(SKIN_SET), item);
            link(e, geometry);
            item += 1;
        }
    });
}

// Typed from 00a54c40
/// `NiBoneLODController::LoadBinary` (Xbox PDB; `thiscall`, one word: the stream):
/// `NiTimeController::LoadBinary`, then 4-byte reads of the LOD, the LOD count and the bone set
/// count; per bone set a new set (null when the allocation fails) stored the inlined `SetAt`
/// way, its bone count read and, per bone, `this` added as a placeholder and a link id read
/// (`00a645b0`); the skin set count, per skin set a new set, its info count and per info a new
/// `SkinInfo` added and two link ids read; the skinned-geometry count and per geometry `this`
/// added to the controller's own set and a link id read.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(TIME_CONTROLLER_LOAD_BINARY, &args![this, stream]);
    let object = this.addr();
    // The frame: the inner count +0, the bone set count +4, the skin set count +8, the geometry
    // count +0xC, the component-size word +0x10.
    e.with_stack(0x14, |e, frame| {
        let inner = frame.addr();
        let bone_count = inner.wrapping_add(4);
        let skin_count = inner.wrapping_add(8);
        let geometry_count = inner.wrapping_add(0xc);
        let component = inner.wrapping_add(0x10);
        read_word(e, stream, object.wrapping_add(LOD), component);
        read_word(e, stream, object.wrapping_add(NUM_LODS), component);
        e.mem.set_u32(bone_count, 0);
        read_word(e, stream, bone_count, component);
        let mut index = 0u32;
        while index < e.mem.u32(bone_count) {
            let set = new_set(e);
            array_set_at_inline(e, object.wrapping_add(BONE_ARRAY), index, set);
            e.mem.set_u32(inner, 0);
            read_word(e, stream, inner, component);
            let mut item = 0u32;
            while item < e.mem.u32(inner) {
                set_add_inline(e, set, object);
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                item += 1;
            }
            index += 1;
        }
        e.mem.set_u32(skin_count, 0);
        read_word(e, stream, skin_count, component);
        let mut index = 0u32;
        while index < e.mem.u32(skin_count) {
            let set = new_set(e);
            array_set_at_inline(e, object.wrapping_add(SKIN_ARRAY), index, set);
            e.mem.set_u32(inner, 0);
            read_word(e, stream, inner, component);
            let mut item = 0u32;
            while item < e.mem.u32(inner) {
                let info = new_skin_info(e);
                e.mem.set_u32(component, info);
                set_add_inline(e, set, info);
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                e.call(STREAM_READ_LINK_ID, &args![stream]);
                item += 1;
            }
            index += 1;
        }
        e.mem.set_u32(geometry_count, 0);
        read_word(e, stream, geometry_count, component);
        let mut item = 0u32;
        while item < e.mem.u32(geometry_count) {
            set_add_inline(e, object.wrapping_add(SKIN_SET), object);
            e.call(STREAM_READ_LINK_ID, &args![stream]);
            item += 1;
        }
    });
}

// Typed from 00a550b0
/// The `NiBoneLODController` constructor (`thiscall`, no words; the engine map gives it no
/// name): the `NiTimeController` constructor body (`00a6d220`), the vtable, LOD -1, no LODs,
/// both arrays empty with their vtables and a grow-by of 1, and an empty skinned-geometry set.
/// Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(TIME_CONTROLLER_CONSTRUCT, &args![this]);
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(LOD), u32::MAX);
    e.mem.set_u32(object.wrapping_add(NUM_LODS), 0);
    let bones = object.wrapping_add(BONE_ARRAY);
    e.mem.set_u32(bones.wrapping_add(ARRAY_BASE), 0);
    e.mem.set_u32(bones, BONE_ARRAY_VTABLE);
    e.mem.set_u16(bones.wrapping_add(ARRAY_GROW_BY), 1);
    e.mem.set_u16(bones.wrapping_add(ARRAY_COUNT), 0);
    e.mem.set_u16(bones.wrapping_add(ARRAY_MAX_SIZE), 0);
    e.mem.set_u16(bones.wrapping_add(ARRAY_SIZE), 0);
    let skins = object.wrapping_add(SKIN_ARRAY);
    e.mem.set_u16(skins.wrapping_add(ARRAY_GROW_BY), 1);
    e.mem.set_u32(skins.wrapping_add(ARRAY_BASE), 0);
    e.mem.set_u16(skins.wrapping_add(ARRAY_MAX_SIZE), 0);
    e.mem.set_u16(skins.wrapping_add(ARRAY_SIZE), 0);
    e.mem.set_u32(skins, SKIN_ARRAY_VTABLE);
    e.mem.set_u16(skins.wrapping_add(ARRAY_COUNT), 0);
    let geometries = object.wrapping_add(SKIN_SET);
    e.mem.set_u32(geometries.wrapping_add(SET_BASE), 0);
    e.mem.set_u32(geometries.wrapping_add(SET_ALLOCED), 0);
    e.mem.set_u32(geometries.wrapping_add(SET_USED), 0);
    this
}

// Typed from 00a55130
/// `NiBoneLODController::TargetIsRequiredType` (Xbox PDB; `thiscall`, no words): true when the
/// target's `NiRTTI` (vtable +8) or one of its bases (+4) is `NiNode`'s; false without a target.
pub fn target_is_required_type(e: &mut Engine, this: Ptr) -> bool {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return false;
    }
    let mut rtti = e.vcall(target, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == NI_NODE_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

// Typed from 00a55160
/// `NiBoneLODController::Update` (Xbox PDB; `thiscall`, one word: the time, not read): the LOD
/// at `011a90c4`, unless it is -1 or the current one, limited to `m_uiNumLODs - 1` when above
/// the count (signed compare), is applied ([`set_bone_lod`]) when it differs from the current
/// LOD.
pub fn update(e: &mut Engine, this: Ptr, _unused_time: f32) {
    let mut lod: i32 = e.global(GLOBAL_LOD);
    if lod == -1 {
        return;
    }
    let current = e.mem.u32(this.addr().wrapping_add(LOD)) as i32;
    if lod == current {
        return;
    }
    let count = e.mem.u32(this.addr().wrapping_add(NUM_LODS)) as i32;
    if lod > count {
        lod = count.wrapping_sub(1);
    }
    if lod == current {
        return;
    }
    e.call(0x00a5_41f0, &args![this, lod]);
}

// Typed from 00a55190
/// Frees the controller's sets (`thiscall`, no words; the engine map gives it no name; the
/// destructor's first step): each bone set's block (`00aa10f0`) and the set itself (`00aa4060`
/// on `011f6238`), the bone array cleared (elements nulled, size and count 0); each skin set's
/// infos (their skin instances released, the infos freed), its block and the set, the skin
/// array cleared the same way; the skinned-geometry count 0.
pub fn free_sets(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let bones = object.wrapping_add(BONE_ARRAY);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(bones.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, bones, index);
        if set != 0 {
            let block = e.mem.u32(set.wrapping_add(SET_BASE));
            e.call(FREE, &args![block]);
            e.call(SMALL_FREE, &args![SMALL_ALLOCATOR, set]);
        }
        index += 1;
    }
    let mut index = 0u16;
    while index < e.mem.u16(bones.wrapping_add(ARRAY_SIZE)) {
        let base = e.mem.u32(bones.wrapping_add(ARRAY_BASE));
        e.mem.set_u32(base.wrapping_add(4 * u32::from(index)), 0);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(bones.wrapping_add(ARRAY_SIZE), 0);
    e.mem.set_u16(bones.wrapping_add(ARRAY_COUNT), 0);
    let skins = object.wrapping_add(SKIN_ARRAY);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(skins.wrapping_add(ARRAY_SIZE))) {
        let set = array_item(e, skins, index);
        if set != 0 {
            let mut item = 0u32;
            while item < e.mem.u32(set.wrapping_add(SET_USED)) {
                let info = set_item(e, set, item);
                if info != 0 {
                    let instance = e.mem.u32(info.wrapping_add(SKIN_INFO_INSTANCE));
                    if instance != 0 {
                        release(e, instance);
                    }
                    e.call(SMALL_FREE, &args![SMALL_ALLOCATOR, info]);
                }
                item += 1;
            }
            let block = e.mem.u32(set.wrapping_add(SET_BASE));
            e.call(FREE, &args![block]);
            e.call(SMALL_FREE, &args![SMALL_ALLOCATOR, set]);
        }
        index += 1;
    }
    let mut index = 0u16;
    while index < e.mem.u16(skins.wrapping_add(ARRAY_SIZE)) {
        let base = e.mem.u32(skins.wrapping_add(ARRAY_BASE));
        e.mem.set_u32(base.wrapping_add(4 * u32::from(index)), 0);
        index = index.wrapping_add(1);
    }
    e.mem.set_u16(skins.wrapping_add(ARRAY_SIZE), 0);
    e.mem.set_u16(skins.wrapping_add(ARRAY_COUNT), 0);
    e.mem.set_u32(object.wrapping_add(SKIN_SET + SET_USED), 0);
}

// Typed from 00a552c0
/// `NiBoneLODController::CreateClone` (Xbox PDB; `thiscall`, one word: the cloning process): a
/// 0x68-byte block constructed by [`construct`] (null when the allocation fails), the
/// `NiTimeController` member copy (`00a6cfe0`) into it, then the LOD and the LOD count (into
/// address 0 when the allocation failed, as the exe does). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    let clone = if block != 0 {
        let clone = Ptr::new(block);
        e.call(0x00a5_50b0, &args![clone]);
        clone
    } else {
        Ptr::NULL
    };
    e.call(TIME_CONTROLLER_COPY_MEMBERS, &args![this, clone, cloning]);
    let lod = e.mem.u32(this.addr().wrapping_add(LOD));
    e.mem.set_u32(clone.addr().wrapping_add(LOD), lod);
    let count = e.mem.u32(this.addr().wrapping_add(NUM_LODS));
    e.mem.set_u32(clone.addr().wrapping_add(NUM_LODS), count);
    clone
}

// Typed from 00a55300
/// The class's `CreateObject` (`cdecl`, no words; registered for `"NiBoneLODController"` by
/// `00a2d8a0`; Ghidra has no function here and the engine map no name): a 0x68-byte block
/// constructed by [`construct`] (a tail jump), null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    let this = Ptr::new(block);
    e.call(0x00a5_50b0, &args![this]);
    this
}

// Typed from 00a55320
/// `NiBoneLODController::GetViewerStrings` (Xbox PDB; `thiscall`, one word: the strings array):
/// the class name (the first word of the `NiRTTI` record), `m_iLOD` (signed) and
/// `m_uiNumLODs`, each appended (no base class strings).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let class_name: u32 = e.global(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let lod = e.mem.u32(this.addr().wrapping_add(LOD));
    let text = e
        .call(NI_GET_VIEWER_STRING_SIGNED, &args![NAME_LOD, lod])
        .u32();
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(this.addr().wrapping_add(NUM_LODS));
    let text = e
        .call(NI_GET_VIEWER_STRING_UNSIGNED, &args![NAME_NUM_LODS, count])
        .u32();
    push_viewer_string(e, strings, text);
}

// Typed from 00a553f0
/// `NiBoneLODController::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word: flags):
/// the vtable, the sets freed ([`free_sets`]), the skinned-geometry block, then each array's
/// `NiTArray` vtable and block (`00aa10f0`), the `NiTimeController` destructor body
/// (`00a6d290`) and with flag bit 0 the sized delete of 0x68 bytes. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.call(0x00a5_5190, &args![this]);
    let geometries = e.mem.u32(object.wrapping_add(SKIN_SET + SET_BASE));
    e.call(FREE, &args![geometries]);
    let skins = e.mem.u32(object.wrapping_add(SKIN_ARRAY + ARRAY_BASE));
    e.mem
        .set_u32(object.wrapping_add(SKIN_ARRAY), SKIN_NI_T_ARRAY_VTABLE);
    e.call(FREE, &args![skins]);
    let bones = e.mem.u32(object.wrapping_add(BONE_ARRAY + ARRAY_BASE));
    e.mem
        .set_u32(object.wrapping_add(BONE_ARRAY), BONE_NI_T_ARRAY_VTABLE);
    e.call(FREE, &args![bones]);
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}
