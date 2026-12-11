//! Array emitters from FalloutNV.exe 1.4.0.525. Selection rounds the random
//! fraction on store and the index multiplication at the current thread precision.
use super::FAMILY;
use crate::native::{float_precision, to_float};
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiTArray;
use engine_core::x87::fistp_chop64;
#[allow(clippy::cast_possible_truncation)]
fn low_word(n: u32) -> u16 {
    n as u16
}
#[allow(clippy::cast_possible_truncation)]
fn low_dword(n: i64) -> u32 {
    n as u32
}
/// `00c31b40` (named `NiPSysVolumeEmitter::LinkObject` in the engine map): the base body
/// the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const LINK_OBJECT_BASE: u32 = 0x00c3_1b40;

// Typed from 00c61f10
/// `BSPSysArrayEmitter::LinkObject` (engine map vtable name, vtable word 010c3714): forwards
/// `this` and the stream to `00c31b40` (`NiPSysVolumeEmitter::LinkObject`). Returns nothing:
/// Xbox PDB `?LinkObject@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream`
/// reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LINK_OBJECT_BASE, &args![this, stream]);
}

/// `00c2f4f0` (named `NiPSysAirFieldModifier::RegisterStreamables` in the engine map): the
/// base body the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const REGISTER_STREAMABLES_BASE: u32 = 0x00c2_f4f0;

// Typed from 00c61f60
/// `BSPSysArrayEmitter::RegisterStreamables` (engine map vtable name, vtable word 010c3718):
/// forwards `this` and the stream to `00c2f4f0`, a one-instruction jump to `00c28b60`, itself
/// a jump to `NiPSysModifier::RegisterStreamables` (`00c31670`). Returns the `bool` in `AL`:
/// Xbox PDB `?RegisterStreamables@NiObject@@UAA_NAAVNiStream@@@Z` returns `_N`; `stream` is
/// the `NiStream` reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    e.call(REGISTER_STREAMABLES_BASE, &args![this, stream]).u8()
}

/// `00c31b60` (named `NiPSysVolumeEmitter::SaveBinary` in the engine map): the base body
/// the wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const SAVE_BINARY_BASE: u32 = 0x00c3_1b60;

// Typed from 00c61f80
/// `BSPSysArrayEmitter::SaveBinary` (engine map vtable name, vtable word 010c371c): forwards
/// `this` and the stream to `00c31b60` (`NiPSysVolumeEmitter::SaveBinary`). Returns nothing:
/// Xbox PDB `?SaveBinary@NiObject@@UAAXAAVNiStream@@@Z` is void; `stream` is the `NiStream`
/// reference as an address. Parameter count from the `RET 4` of both bodies.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(SAVE_BINARY_BASE, &args![this, stream]);
}

/// `00c31b80` (named `NiPSysVolumeEmitter::IsEqual` in the engine map): the base body the
/// wrapper forwards to; `thiscall`, `this` plus one stack word (`RET 4`).
const IS_EQUAL_BASE: u32 = 0x00c3_1b80;

// Typed from 00c61fa0
/// `BSPSysArrayEmitter::IsEqual` (engine map vtable name, vtable word 010c3720): forwards
/// `this` and the other object to `00c31b80` (`NiPSysVolumeEmitter::IsEqual`). Returns the
/// `bool` in `AL`: Xbox PDB `?IsEqual@NiObject@@UAA_NPAV1@@Z` returns `_N` and the callee's
/// equal path ends `MOV AL,1`; `other` is the other `NiObject`. Parameter count from the `RET
/// 4` of both bodies.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(IS_EQUAL_BASE, &args![this, other]).u8()
}

// Typed from 00c632e0
/// Answers the constant address 012043b8 without reading the receiver. The map gives this body no name; it takes only `this` (plain `RET`).
pub fn extra_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43b8
}

// Typed from 00c63320
/// Answers the constant address 012043b0 without reading the receiver. The map names this body `BSPSysArrayEmitter::GetRTTI`; it takes only `this` (plain `RET`).
pub fn emitter_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43b0
}

/// `BSPSysArrayEmitter` (Xbox PDB, 0x6C bytes on PC): vtable `010c36c4`;
/// `NiPSysModifier::m_pkTarget` +0x10, `NiPSysVolumeEmitter::m_pkEmitterObj` +0x54, `eType`
/// +0x58 (0 vertices, 1 specific objects, 2 nodes, by the viewer strings) and `aObjects`
/// (`NiTPrimitiveArray<NiPointer<NiAVObject>>`, the shared `NiTArray` layout) +0x5C.
const VTABLE: u32 = 0x010c_36c4;
const EMITTER_SIZE: u32 = 0x6c;
const TARGET: u32 = 0x10;
const EMITTER_OBJECT: u32 = 0x54;
const ARRAY_TYPE: u32 = 0x58;
const OBJECTS: u32 = 0x5c;
/// The vtable the emitter's constructor gives its array (`010c36b8`) and the
/// `NiTPrimitiveArray` vtable (`010c377c`).
const OBJECTS_VTABLE: u32 = 0x010c_36b8;
const PRIMITIVE_ARRAY_VTABLE: u32 = 0x010c_377c;
/// `NiPSysVolumeEmitter`'s constructor (`00c31af0`), member copy (`00c31b10`, `(destination,
/// cloning)`), `ProcessClone` (`00c31c90`), `LoadBinary` (`00c31b20`) and `GetViewerStrings`
/// (`00c31db0`); `NiPSysModifier::~NiPSysModifier` (`00c31750`); all `thiscall`.
const VOLUME_EMITTER_CONSTRUCT: u32 = 0x00c3_1af0;
const VOLUME_EMITTER_COPY_MEMBERS: u32 = 0x00c3_1b10;
const VOLUME_EMITTER_PROCESS_CLONE: u32 = 0x00c3_1c90;
const VOLUME_EMITTER_LOAD_BINARY: u32 = 0x00c3_1b20;
const VOLUME_EMITTER_GET_VIEWER_STRINGS: u32 = 0x00c3_1db0;
const MODIFIER_DESTRUCT: u32 = 0x00c3_1750;
/// `00a89af0` (`thiscall`, `(stream)`), the base call of `PostLinkObject`.
const OBJECT_BASE_STREAM_CALL: u32 = 0x00a8_9af0;
/// The cloning process's object map lookup (`00a53c30`, `thiscall` on the map, `(key,
/// &value)`, answers a byte); the map is the cloning process's first word.
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
/// `NiPointer<T>::operator=` (`006e5cc0`, `thiscall` on the slot, `(&source)`).
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
/// The block allocation and free of the array storage (`00aa1070`, `00aa10f0`, `cdecl`,
/// one word), the Ni allocator (`00aa13e0`) and the sized delete (`00aa1460`, `(block,
/// size)`).
const NI_MALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
/// The global memory manager (`011f6238`), its `Allocate` (`00aa3e40`, `(size)`) and
/// `Deallocate` (`00aa4060`, `(block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// The imported `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The null pointer `SetAt` compares with (`012043c0`), its guard (`012043c4`, bit 0) and
/// the `atexit` registration (`_atexit` `00ec658f` with `00fddce0`).
const NULL_POINTER: u32 = 0x0120_43c0;
const NULL_POINTER_GUARD: u32 = 0x0120_43c4;
const ATEXIT: u32 = 0x00ec_658f;
const NULL_POINTER_EXIT: u32 = 0x00fd_dce0;
/// `NiObjectNET::GetExtraData` (`00a5bdd0`, `thiscall`, `(name)`) and the name a
/// specific object carries (`012043ac`, a fixed string).
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const SPECIFIC_OBJECT_NAME: u32 = 0x0120_43ac;
/// The node update `SetupArray` runs (`00a59c60`, `thiscall`, `(&update)`).
const NODE_UPDATE: u32 = 0x00a5_9c60;
/// `rand` (`00ecadb8`) and the double it is divided by (`01029790`, 32767.0 in the exe).
const RAND: u32 = 0x00ec_adb8;
const RAND_SCALE: u32 = 0x0102_9790;
/// `NiPoint3` helpers: `*=` a scalar (`00439180`, `(scale)`), `-` (`00439ef0`, `(&out,
/// &other)`), `+` (`00439e90`, `(&out, &other)`), `*` a scalar (`0045bb20`, `(&out,
/// scale)`), the length (`00457990`, a float in `ST0`) and the matrix product
/// (`004b4500` on an `NiMatrix3`, `(&out, &point)`); all `thiscall`.
const POINT_SCALE_IN_PLACE: u32 = 0x0043_9180;
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const POINT_ADD: u32 = 0x0043_9e90;
const POINT_SCALE: u32 = 0x0045_bb20;
const POINT_LENGTH: u32 = 0x0045_7990;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
/// `NiPoint3::ZERO` (`011f426c`) and the doubles 1.0 (`01012070`) and 0.0 (`01012060`).
const POINT_ZERO: u32 = 0x011f_426c;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `NiAVObject` (PC offsets): parent +0x18, world rotation +0x68, world translation +0x8C,
/// world scale +0x98; a geometry's data +0xB8 (its vertices +0x20, normals +0x24, and the
/// active vertex count through vtable slot 0x90).
const PARENT: u32 = 0x18;
const WORLD_ROTATE: u32 = 0x68;
const WORLD_TRANSLATE: u32 = 0x8c;
const WORLD_SCALE: u32 = 0x98;
const GEOMETRY_DATA: u32 = 0xb8;
/// `NiNode`'s children (`m_pBase` +0xA0, `m_usSize` +0xA6).
const CHILDREN_BASE: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
/// `NiGetViewerString` (`00a7d330`, `(name)`), its `(label, text)` form `00a7d5e0`, the
/// viewer-string array's add (`0096a610`, `thiscall`, `(&string)`), `strlen` and the
/// formatter `00406d00` (`cdecl`, `(buffer, size, format, text)`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
const STRLEN: u32 = 0x00ec_6130;
const FORMAT: u32 = 0x0040_6d00;
/// `BSPSysArrayEmitter::ms_RTTI` (its first word is the class name), `"ArrayType"`, the
/// object label (`01063e84`) and the three type formats (`"%s = AT_VERTICES"`,
/// `"%s = AT_SPECIFICOBJS"`, `"%s = AT_NODES"`).
const RTTI: u32 = 0x0120_43b0;
const ARRAY_TYPE_LABEL: u32 = 0x010c_3780;
const OBJECT_LABEL: u32 = 0x0106_3e84;
const VERTICES_FORMAT: u32 = 0x010c_37b4;
const SPECIFIC_OBJECTS_FORMAT: u32 = 0x010c_379c;
const NODES_FORMAT: u32 = 0x010c_378c;
/// `NiExtraData`'s destructor body (`00a7b300`).
const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;

type Objects = Ptr<NiTArray>;

/// `InterlockedIncrement` of the count at +4.
fn add_ref(e: &mut Engine, object: u32) {
    e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

/// Releases a counted reference held in a local: when set, `InterlockedDecrement` of its
/// count and its delete slot (+4) at zero.
fn release(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 4, &[]);
    }
}

/// The emitter's object array.
fn objects(this: Ptr) -> Objects {
    Ptr::new(this.addr().wrapping_add(OBJECTS))
}

/// The address of slot `index` of an array.
fn slot(e: &Engine, array: Objects, index: u32) -> u32 {
    e.get(array, NiTArray::m_pBase)
        .wrapping_add(index.wrapping_mul(4))
}

/// A float drawn as `rand() / 32767.0` (x87 `FILD`, `FDIV`, `FSTP dword`).
fn random_fraction(e: &mut Engine) -> u32 {
    let drawn = e.call(RAND, &[]).i32();
    let scale = e.mem.f64(RAND_SCALE);
    to_float(f64::from(drawn) / scale).to_bits()
}

/// The index `fraction * count` truncated (x87 `FMUL` by the count as a double, `FISTP` in
/// the truncating sequence), the low word.
fn scaled_index(fraction: u32, count: f64) -> u32 {
    let product = if float_precision() {
        f64::from(f32::from_bits(fraction) * to_float(count))
    } else {
        f64::from(f32::from_bits(fraction)) * count
    };
    low_dword(fistp_chop64(product))
}

// Typed from 00c61b10
/// Unnamed in the engine map: the `BSPSysArrayEmitter` constructor. `NiPSysVolumeEmitter`'s
/// constructor (`00c31af0`), the vtable, `eType` 2, and the object array made empty with a
/// grow-by of 1 (`00c63260`) and given the vtable `010c36b8`. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(VOLUME_EMITTER_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(ARRAY_TYPE), 2);
    let array = objects(this);
    typed_call!(FAMILY, 0x00c6_3260, init_array(e, array, 0, 1));
    e.mem.set_u32(array.addr(), OBJECTS_VTABLE);
    this
}

// Typed from 00c61ba0
/// `BSPSysArrayEmitter::ComputeVolumeInitialPositionAndVelocity` (Xbox PDB, engine map;
/// three stack words): `GetAPoint` with the second and third (the first is not read).
pub fn compute_volume_initial_position_and_velocity(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    velocity: u32,
) {
    typed_call!(
        FAMILY,
        0x00c6_2390,
        get_a_point(e, this, position, velocity)
    );
}

// Typed from 00c61bc0
/// `BSPSysArrayEmitter::CreateClone` (Xbox PDB, engine map): allocates 0x6C bytes,
/// constructs an emitter in it when that succeeds, copies the members into it (`00c61c50`;
/// into address 0 when the allocation failed) and returns it.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![EMITTER_SIZE]).u32();
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c6_1b10, construct(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c6_1c50, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c61c50
/// Unnamed in the engine map (`thiscall`, `(destination, cloning)`, the member copy):
/// `NiPSysVolumeEmitter`'s member copy (`00c31b10`), then, with objects in the array, the
/// destination's array sized to their number (`00c628c0`) and each of them stored at its
/// index (`00c62b90`, from the last).
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(
        VOLUME_EMITTER_COPY_MEMBERS,
        &args![this, destination, cloning],
    );
    let mut count = u32::from(e.get(objects(this), NiTArray::m_usSize));
    if count == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x00c6_28c0,
        resize_objects(e, objects(destination), count)
    );
    loop {
        let current = count;
        count = count.wrapping_sub(1);
        if current == 0 {
            break;
        }
        let source = slot(e, objects(this), count);
        typed_call!(
            FAMILY,
            0x00c6_2b90,
            set_at(e, objects(destination), count, source)
        );
    }
}

// Typed from 00c61cc0
/// `BSPSysArrayEmitter::ProcessClone` (Xbox PDB, engine map): `NiPSysVolumeEmitter::ProcessClone`,
/// then, when the cloning process's map holds this emitter's clone, each object of the
/// clone's array (from the last) is replaced by its own clone (`00c62b90`, through a counted
/// local) or, without one, removed (`00c62d10`, the removed reference released). When not
/// every object had a clone, the array is compacted (`00c63030`).
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: u32) {
    e.call(VOLUME_EMITTER_PROCESS_CLONE, &args![this, cloning]);
    // Locals: the emitter's clone (+0), an object's clone (+4), the counted pointer (+8)
    // and the removed pointer (+0xC).
    e.with_stack(0x10, |e, locals| {
        let clone_slot = locals.addr();
        let object_clone = clone_slot.wrapping_add(4);
        let held = clone_slot.wrapping_add(8);
        let removed = clone_slot.wrapping_add(0xc);
        let map = e.mem.u32(cloning);
        if e.call(CLONE_MAP_LOOKUP, &args![map, this, clone_slot]).u8() == 0 {
            return;
        }
        let clone = Ptr::new(e.mem.u32(clone_slot));
        let array = objects(clone);
        let mut count = u32::from(e.get(array, NiTArray::m_usSize));
        let mut cloned = 0u32;
        loop {
            let current = count;
            count = count.wrapping_sub(1);
            if current == 0 {
                break;
            }
            let object = e.mem.u32(slot(e, array, count));
            let map = e.mem.u32(cloning);
            if e.call(CLONE_MAP_LOOKUP, &args![map, object, object_clone])
                .u8()
                != 0
            {
                cloned = cloned.wrapping_add(1);
                let replacement = e.mem.u32(object_clone);
                e.mem.set_u32(held, replacement);
                if replacement != 0 {
                    add_ref(e, replacement);
                }
                typed_call!(FAMILY, 0x00c6_2b90, set_at(e, array, count, held));
                let pointer = e.mem.u32(held);
                release(e, pointer);
            } else {
                typed_call!(FAMILY, 0x00c6_2d10, remove_at(e, array, removed, count));
                let pointer = e.mem.u32(removed);
                release(e, pointer);
            }
        }
        if cloned != u32::from(e.get(array, NiTArray::m_usSize)) {
            typed_call!(FAMILY, 0x00c6_3030, compact(e, array));
        }
    });
}

// Typed from 00c61e70
/// Unnamed in the engine map (the `BSPSysArrayEmitter` loader `BSStream::InitLoaders`
/// registers, no arguments): allocates 0x6C bytes and constructs an emitter in it when that
/// succeeds. Returns it, or 0.
pub fn create(e: &mut Engine) -> Ptr {
    let block = e.call(NI_ALLOCATE, &args![EMITTER_SIZE]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c6_1b10, construct(e, Ptr::new(block)))
}

// Typed from 00c61ef0
/// `BSPSysArrayEmitter::LoadBinary` (Xbox PDB, engine map): `NiPSysVolumeEmitter::LoadBinary`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(VOLUME_EMITTER_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00c61f30
/// `BSPSysArrayEmitter::PostLinkObject` (Xbox PDB, engine map): `SetupArray`, then
/// `00a89af0` with the stream.
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(FAMILY, 0x00c6_2140, setup_array(e, this));
    e.call(OBJECT_BASE_STREAM_CALL, &args![this, stream]);
}

// Typed from 00c61fc0
/// `BSPSysArrayEmitter::GetViewerStrings` (Xbox PDB, engine map):
/// `NiPSysVolumeEmitter::GetViewerStrings`, the class name, `"ArrayType"` with the type
/// (`GetViewerString`), then, from the last, each set object's name (+8) with the label at
/// `01063e84`, each added to the list.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(VOLUME_EMITTER_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(0xc, |e, slots| {
        let first = slots.addr().wrapping_add(8);
        let name = e.global::<u32>(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
        e.mem.set_u32(first, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, first]);
        let kind = e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE));
        let text = typed_call!(
            FAMILY,
            0x00c6_2090,
            get_viewer_string(e, this, ARRAY_TYPE_LABEL, kind)
        );
        let second = slots.addr().wrapping_add(4);
        e.mem.set_u32(second, text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, second]);
        for count in (0..u32::from(e.get(objects(this), NiTArray::m_usSize))).rev() {
            let object = e.mem.u32(slot(e, objects(this), count));
            if object != 0 {
                let object_name = e.mem.u32(object.wrapping_add(8));
                let text = e
                    .call(NI_GET_VIEWER_STRING_TEXT, &args![OBJECT_LABEL, object_name])
                    .u32();
                e.mem.set_u32(slots.addr(), text);
                e.call(VIEWER_STRINGS_ADD, &args![strings, slots]);
            }
        }
    });
}

// Typed from 00c62090
/// `BSPSysArrayEmitter::GetViewerString` (Xbox PDB, engine map; `(label, type)`): a
/// memory-manager block of the label's length plus 0x10, filled (`00406d00`) with
/// `"%s = AT_VERTICES"`, `"%s = AT_SPECIFICOBJS"` or `"%s = AT_NODES"` for types 0, 1
/// and 2 (left as allocated for any other). Returns the block.
pub fn get_viewer_string(e: &mut Engine, _this: Ptr, label: u32, kind: u32) -> u32 {
    let size = e.call(STRLEN, &args![label]).u32().wrapping_add(0x10);
    let buffer = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let format = match kind {
        0 => Some(VERTICES_FORMAT),
        1 => Some(SPECIFIC_OBJECTS_FORMAT),
        2 => Some(NODES_FORMAT),
        _ => None,
    };
    if let Some(format) = format {
        e.call(FORMAT, &args![buffer, size, format, label]);
    }
    buffer
}

// Typed from 00c62140
/// `BSPSysArrayEmitter::SetupArray` (Xbox PDB, engine map): empties the object array
/// (`RemoveAll`); when the emitter object is a node (its vtable slot 0xC), updates it
/// (`00a59c60` with a local update record: time 0.0 and five zero bytes) and gives each of
/// its children, from the last, to `SetObjectPointers`.
pub fn setup_array(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00c6_2f40, ni_t_array_remove_all(e, objects(this)));
    let emitter_object = e.mem.u32(this.addr().wrapping_add(EMITTER_OBJECT));
    let node = if emitter_object != 0 {
        e.vcall(emitter_object, 0xc, &[]).u32()
    } else {
        0
    };
    if node == 0 {
        return;
    }
    e.with_stack(0xc, |e, update| {
        e.mem.set_u32(update.addr(), 0);
        for k in 4..9 {
            e.mem.set_u8(update.addr().wrapping_add(k), 0);
        }
        e.call(NODE_UPDATE, &args![node, update]);
    });
    for count in (0..u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE)))).rev() {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(children.wrapping_add(count.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00c6_2200, set_object_pointers(e, this, child));
    }
}

// Typed from 00c62200
/// `BSPSysArrayEmitter::SetObjectPointers` (Xbox PDB, engine map; `(object)`): nothing for no
/// object or the emitter object itself. Otherwise the object is added to the array
/// (`00c62cc0`, through a counted local) when it fits the type: type 0 a geometry (vtable
/// slot 0x18), type 1 an object with the extra data named at `012043ac`
/// (`NiObjectNET::GetExtraData`), any other a node (vtable slot 0xC). A node's children are
/// then walked the same way, from the last.
pub fn set_object_pointers(e: &mut Engine, this: Ptr, object: u32) {
    if object == 0 {
        return;
    }
    let node = e.vcall(object, 0xc, &[]).u32();
    if object == e.mem.u32(this.addr().wrapping_add(EMITTER_OBJECT)) {
        return;
    }
    let keep = match e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) {
        0 => e.vcall(object, 0x18, &[]).u32() != 0,
        1 => {
            let name = e.global::<u32>(SPECIFIC_OBJECT_NAME);
            e.call(GET_EXTRA_DATA, &args![object, name]).u32() != 0
        }
        _ => node != 0,
    };
    if keep {
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), object);
            add_ref(e, object);
            typed_call!(FAMILY, 0x00c6_2cc0, append(e, objects(this), held.addr()));
            let pointer = e.mem.u32(held.addr());
            release(e, pointer);
        });
    }
    if node == 0 {
        return;
    }
    for count in (0..u32::from(e.mem.u16(node.wrapping_add(CHILDREN_SIZE)))).rev() {
        let children = e.mem.u32(node.wrapping_add(CHILDREN_BASE));
        let child = e.mem.u32(children.wrapping_add(count.wrapping_mul(4)));
        typed_call!(FAMILY, 0x00c6_2200, set_object_pointers(e, this, child));
    }
}

// Typed from 00c62390
/// `BSPSysArrayEmitter::GetAPoint` (Xbox PDB, engine map; `(position, velocity)`): with
/// objects in the array, one is drawn (`rand() / 32767.0` times the count, truncated; the
/// count itself becomes the last index), else none; type 0 takes the point from a
/// geometry's vertices (`00c625f0`), any other type from the object's position
/// (`00c62470`).
pub fn get_a_point(e: &mut Engine, this: Ptr, position: u32, velocity: u32) {
    let count = u32::from(e.get(objects(this), NiTArray::m_usSize));
    let object = if count != 0 {
        let fraction = random_fraction(e);
        let mut index = scaled_index(fraction, f64::from(count));
        if index == count {
            index = index.wrapping_sub(1);
        }
        e.mem.u32(slot(e, objects(this), index))
    } else {
        0
    };
    if e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) == 0 {
        typed_call!(
            FAMILY,
            0x00c6_25f0,
            vertex_point(e, this, object, position, velocity)
        );
    } else {
        typed_call!(
            FAMILY,
            0x00c6_2470,
            object_point(e, this, object, position, velocity)
        );
    }
}

/// Copies three words (an `NiPoint3`).
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for k in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * k));
        e.mem.set_u32(to.wrapping_add(4 * k), word);
    }
}

// Typed from 00c62470
/// Unnamed in the engine map (`thiscall`, `(object, position, velocity)`, the object
/// point of `GetAPoint`): no object gives `NiPoint3::ZERO`. For type 1 or an object without
/// a parent, the position is the object's world translation and, for type 1, the velocity
/// is rotated by the object's world rotation. Otherwise the position is a random point on
/// the segment from the parent's translation to the object's (`parent + (object - parent) *
/// rand() / 32767.0`), divided by the target's world scale (+0x98 of `m_pkTarget`) when
/// there is a target whose scale is neither 1.0 nor 0.0.
pub fn object_point(e: &mut Engine, this: Ptr, object: u32, position: u32, velocity: u32) {
    if object == 0 {
        copy_point(e, position, POINT_ZERO);
        return;
    }
    let parent = e.mem.u32(object.wrapping_add(PARENT));
    let kind = e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE));
    if kind == 1 || parent == 0 {
        copy_point(e, position, object.wrapping_add(WORLD_TRANSLATE));
        if e.mem.u32(this.addr().wrapping_add(ARRAY_TYPE)) == 1 {
            e.with_stack(0xc, |e, rotated| {
                let result = e
                    .call(
                        MATRIX_TIMES_POINT,
                        &args![object.wrapping_add(WORLD_ROTATE), rotated, velocity],
                    )
                    .u32();
                copy_point(e, velocity, result);
            });
        }
        return;
    }
    e.with_stack(0x24, |e, points| {
        let difference = points.addr();
        let scaled = difference.wrapping_add(0xc);
        let sum = difference.wrapping_add(0x18);
        let result = e
            .call(
                POINT_SUBTRACT,
                &args![
                    object.wrapping_add(WORLD_TRANSLATE),
                    difference,
                    parent.wrapping_add(WORLD_TRANSLATE)
                ],
            )
            .u32();
        copy_point(e, position, result);
        let fraction = x87_quiet_bits(random_fraction(e));
        let product = e
            .call(POINT_SCALE, &args![position, scaled, fraction])
            .u32();
        let result = e
            .call(
                POINT_ADD,
                &args![parent.wrapping_add(WORLD_TRANSLATE), sum, product],
            )
            .u32();
        copy_point(e, position, result);
    });
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return;
    }
    let scale = x87_quiet_bits(e.mem.u32(target.wrapping_add(WORLD_SCALE)));
    let value = f64::from(f32::from_bits(scale));
    // FCOMP; TEST AH,0x44; JNP: only an ordered equal skips.
    if value == e.mem.f64(ONE_DOUBLE) || value == e.mem.f64(ZERO_DOUBLE) {
        return;
    }
    let inverse = to_float(1.0 / value).to_bits();
    e.call(
        POINT_SCALE_IN_PLACE,
        &args![position, x87_quiet_bits(inverse)],
    );
}

// Typed from 00c625f0
/// Unnamed in the engine map (`thiscall`, `(object, position, velocity)`, the vertex point
/// of `GetAPoint`): an object that is no geometry (vtable slot 0x18) gives
/// `NiPoint3::ZERO`. Otherwise a vertex is drawn from the geometry data's active vertices
/// (its vtable slot 0x90, 16 bits; `rand() / 32767.0` times the count, truncated, the count
/// itself becoming the last index): the position is that vertex scaled by the object's
/// world scale (`00439180`), and with normals, the velocity becomes the vertex's normal
/// rotated by the world rotation times the velocity's length (`00457990`).
pub fn vertex_point(e: &mut Engine, _this: Ptr, object: u32, position: u32, velocity: u32) {
    let geometry = if object != 0 {
        e.vcall(object, 0x18, &[]).u32()
    } else {
        0
    };
    if geometry == 0 {
        copy_point(e, position, POINT_ZERO);
        return;
    }
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    let count = e.vcall(data, 0x90, &[]).u16();
    let fraction = random_fraction(e);
    let mut index = scaled_index(fraction, f64::from(count));
    if index == u32::from(count) {
        index = index.wrapping_sub(1);
    }
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    let vertices = e.mem.u32(data.wrapping_add(0x20));
    copy_point(e, position, vertices.wrapping_add(index.wrapping_mul(0xc)));
    let scale = x87_quiet_bits(x87_quiet_bits(e.mem.u32(object.wrapping_add(WORLD_SCALE))));
    e.call(POINT_SCALE_IN_PLACE, &args![position, scale]);
    let data = e.mem.u32(geometry.wrapping_add(GEOMETRY_DATA));
    if e.mem.u32(data.wrapping_add(0x24)) == 0 {
        return;
    }
    let normals = e.mem.u32(data.wrapping_add(0x24));
    e.with_stack(0x24, |e, points| {
        let normal = points.addr();
        let rotated = normal.wrapping_add(0xc);
        let scaled = normal.wrapping_add(0x18);
        copy_point(e, normal, normals.wrapping_add(index.wrapping_mul(0xc)));
        let result = e
            .call(
                MATRIX_TIMES_POINT,
                &args![object.wrapping_add(WORLD_ROTATE), rotated, normal],
            )
            .u32();
        copy_point(e, normal, result);
        let length = e.call(POINT_LENGTH, &args![velocity]).f64();
        let result = e
            .call(
                POINT_SCALE,
                &args![normal, scaled, to_float(length).to_bits()],
            )
            .u32();
        copy_point(e, velocity, result);
    });
}

// Typed from 00c627e0
/// `BSPSysArrayEmitter::SetEmitterObj` (Xbox PDB, engine map): stores the emitter object
/// and runs `SetupArray`.
pub fn set_emitter_obj(e: &mut Engine, this: Ptr, object: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(EMITTER_OBJECT), object);
    typed_call!(FAMILY, 0x00c6_2140, setup_array(e, this));
}

// Typed from 00c62800
/// `BSPSysArrayEmitter::scalar deleting destructor` (Xbox PDB, engine map): the array's
/// `NiTPrimitiveArray` vtable and its storage freed (`00aa10f0`), then
/// `NiPSysModifier::~NiPSysModifier`, and the sized delete of 0x6C bytes with bit 0 of
/// `flags`. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let array = objects(this);
    e.mem.set_u32(array.addr(), PRIMITIVE_ARRAY_VTABLE);
    let base = e.get(array, NiTArray::m_pBase);
    e.call(NI_FREE, &args![base]);
    e.call(MODIFIER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, EMITTER_SIZE]);
    }
    this
}

// Typed from 00c62890
/// Unnamed in the engine map: the `NiTPrimitiveArray<NiPointer<NiAVObject>>` destructor
/// body. Its vtable, then its storage freed (`00aa10f0`).
pub fn destroy_array(e: &mut Engine, this: Objects) {
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    let base = e.get(this, NiTArray::m_pBase);
    e.call(NI_FREE, &args![base]);
}

/// The slot holds a pointer other than null (the code compares it with a null local
/// pointer whose construction and release do nothing).
fn slot_set(e: &Engine, array: Objects, index: u32) -> bool {
    e.mem.u32(slot(e, array, index)) != 0
}

/// `NiPointer::operator=` of the slot with a null local pointer.
fn clear_slot(e: &mut Engine, array: Objects, index: u32) {
    e.with_stack(4, |e, null| {
        e.mem.set_u32(null.addr(), 0);
        let target = slot(e, array, index);
        e.call(NI_POINTER_ASSIGN, &args![target, null]);
        let pointer = e.mem.u32(null.addr());
        release(e, pointer);
    });
}

// Typed from 00c628c0
/// Unnamed in the engine map (`thiscall` on the object array, `(new_max)`, its `SetSize`):
/// nothing when the capacity is already `new_max`. Below the size, the set slots from
/// `new_max` on are cleared (`NiPointer::operator=` with null, the element count lowered)
/// and the size cut. Then the capacity becomes `new_max` (16 bits) and, for a non-zero
/// one, new storage (`00aa1070`) takes the old slots by assignment and the rest are
/// assigned null; else the storage is null. The old storage is freed (`00aa10f0`).
pub fn resize_objects(e: &mut Engine, this: Objects, new_max: u32) {
    if new_max == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    if new_max < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = low_word(new_max);
        while index < e.get(this, NiTArray::m_usSize) {
            if slot_set(e, this, u32::from(index)) {
                clear_slot(e, this, u32::from(index));
                let present = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, low_word(new_max));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, low_word(new_max));
    if new_max == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let storage = e.call(NI_MALLOC, &args![capacity << 2]).u32();
        e.set(this, NiTArray::m_pBase, storage);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let source = old.wrapping_add(u32::from(index) * 4);
            let target = slot(e, this, u32::from(index));
            e.call(NI_POINTER_ASSIGN, &args![target, source]);
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            clear_slot(e, this, u32::from(index));
            index = index.wrapping_add(1);
        }
    }
    e.call(NI_FREE, &args![old]);
}

// Typed from 00c62b90
/// Unnamed in the engine map (`thiscall` on the object array, `(index, &pointer)`, its
/// `SetAt`): on first use the null pointer at `012043c0` is set up (guard bit at
/// `012043c4`, its `atexit` destructor `00fddce0` registered). At or beyond the size, the
/// size becomes `index + 1` and a non-null pointer counts an element; inside it, the element
/// count follows the slot changing between null and set. Then `NiPointer::operator=` stores
/// the pointer.
pub fn set_at(e: &mut Engine, this: Objects, index: u32, pointer: u32) {
    let guard = e.global::<u32>(NULL_POINTER_GUARD);
    if guard & 1 == 0 {
        e.set_global::<u32>(NULL_POINTER_GUARD, guard | 1);
        e.set_global::<u32>(NULL_POINTER, 0);
        let null = e.global::<u32>(NULL_POINTER);
        if null != 0 {
            add_ref(e, null);
        }
        e.call(ATEXIT, &args![NULL_POINTER_EXIT]);
    }
    let wanted = e.mem.u32(pointer);
    let null = e.global::<u32>(NULL_POINTER);
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.set(this, NiTArray::m_usSize, low_word(index.wrapping_add(1)));
        if wanted != null {
            let present = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, present.wrapping_add(1));
        }
    } else if wanted != null {
        if e.mem.u32(slot(e, this, index)) == e.global::<u32>(NULL_POINTER) {
            let present = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, present.wrapping_add(1));
        }
    } else if e.mem.u32(slot(e, this, index)) != e.global::<u32>(NULL_POINTER) {
        let present = e.get(this, NiTArray::m_usESize);
        e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
    }
    let target = slot(e, this, index);
    e.call(NI_POINTER_ASSIGN, &args![target, pointer]);
}

// Typed from 00c62cc0
/// Unnamed in the engine map (`thiscall` on the object array, `(&pointer)`, its `Add`): at
/// full capacity the array grows by its grow-by (`00c628c0`); the pointer is stored at the
/// old size (`00c62b90`), which is returned.
pub fn append(e: &mut Engine, this: Objects, pointer: u32) -> u32 {
    let index = u32::from(e.get(this, NiTArray::m_usSize));
    if index >= u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x00c6_28c0,
            resize_objects(e, this, grow_by.wrapping_add(index))
        );
    }
    typed_call!(FAMILY, 0x00c6_2b90, set_at(e, this, index, pointer));
    index
}

// Typed from 00c62d10
/// Unnamed in the engine map (`thiscall` on the object array, `(&out, index)`, its
/// `RemoveAt`, the pointer returned by value): beyond the size `out` is null. Otherwise the
/// slot's pointer (counted in a local) is taken out: the slot is assigned null, the element
/// count lowered when it was set, the size cut when it was the last slot, and `out` gets the
/// pointer (with its own reference; the local's is released). Returns `out`.
pub fn remove_at(e: &mut Engine, this: Objects, out: u32, index: u32) -> u32 {
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.mem.set_u32(out, 0);
        let pointer = e.mem.u32(out);
        if pointer != 0 {
            add_ref(e, pointer);
        }
        return out;
    }
    let held = e.mem.u32(slot(e, this, index));
    if held != 0 {
        add_ref(e, held);
    }
    clear_slot(e, this, index);
    if held != 0 {
        let present = e.get(this, NiTArray::m_usESize);
        e.set(this, NiTArray::m_usESize, present.wrapping_sub(1));
    }
    let last = u32::from(e.get(this, NiTArray::m_usSize).wrapping_sub(1));
    if index == last {
        let size = e.get(this, NiTArray::m_usSize);
        e.set(this, NiTArray::m_usSize, size.wrapping_sub(1));
    }
    e.mem.set_u32(out, held);
    if held != 0 {
        add_ref(e, held);
    }
    release(e, held);
    out
}

// Typed from 00c62f40
/// `NiTArray<NiPointer<NiAVObject>,NiTMallocInterface<NiPointer<NiAVObject>>>::RemoveAll`
/// (Xbox PDB, engine map): every slot up to the size assigned null, then the size and the
/// element count zeroed.
pub fn ni_t_array_remove_all(e: &mut Engine, this: Objects) {
    let mut index = 0u16;
    while index < e.get(this, NiTArray::m_usSize) {
        clear_slot(e, this, u32::from(index));
        index = index.wrapping_add(1);
    }
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

// Typed from 00c63030
/// Unnamed in the engine map (`thiscall` on the object array, its `Compact`): nothing when
/// every slot is set. Otherwise the set slots are moved to the front (assigned when they
/// differ), the size and the capacity become the element count, and new storage
/// (`00aa1070`; null for a count of 0) takes the slots by assignment; the old storage is
/// freed (`00aa10f0`) without releasing its pointers.
pub fn compact(e: &mut Engine, this: Objects) {
    if e.get(this, NiTArray::m_usESize) == e.get(this, NiTArray::m_usSize) {
        return;
    }
    if e.get(this, NiTArray::m_usESize) != 0 {
        let mut index = 0u16;
        let mut next = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            if slot_set(e, this, u32::from(index)) {
                let source = slot(e, this, u32::from(index));
                let target = slot(e, this, u32::from(next));
                if e.mem.u32(target) != e.mem.u32(source) {
                    e.call(NI_POINTER_ASSIGN, &args![target, source]);
                }
                next = next.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
    }
    let old = e.get(this, NiTArray::m_pBase);
    let present = e.get(this, NiTArray::m_usESize);
    e.set(this, NiTArray::m_usSize, present);
    e.set(this, NiTArray::m_usMaxSize, present);
    let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if capacity == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let storage = e.call(NI_MALLOC, &args![capacity << 2]).u32();
        e.set(this, NiTArray::m_pBase, storage);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let source = old.wrapping_add(u32::from(index) * 4);
            let target = slot(e, this, u32::from(index));
            e.call(NI_POINTER_ASSIGN, &args![target, source]);
            index = index.wrapping_add(1);
        }
    }
    e.call(NI_FREE, &args![old]);
}

// Typed from 00c63210
/// `NiTPrimitiveArray<NiPointer<NiAVObject>>::scalar deleting destructor` (Xbox PDB, engine
/// map): the vtable, the storage freed (`00aa10f0`), and with bit 0 of `flags` the array
/// itself given back to the memory manager (`MemoryManager::Deallocate`). Returns `this`.
pub fn ni_t_primitive_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Objects,
    flags: u32,
) -> Objects {
    typed_call!(FAMILY, 0x00c6_2890, destroy_array(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c63260
/// Unnamed in the engine map: the `NiTPrimitiveArray<NiPointer<NiAVObject>>` constructor
/// (`thiscall`, `(max, grow_by)`, 16 bits each): the vtable, the capacity and grow-by, an
/// empty size and element count, and storage for the capacity (`00aa1070`) or null.
/// Returns `this`.
pub fn init_array(e: &mut Engine, this: Objects, max: u16, grow_by: u16) -> Objects {
    e.mem.set_u32(this.addr(), PRIMITIVE_ARRAY_VTABLE);
    e.set(this, NiTArray::m_usMaxSize, max);
    e.set(this, NiTArray::m_usGrowBy, grow_by);
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
    let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if capacity == 0 {
        e.set(this, NiTArray::m_pBase, 0);
    } else {
        let storage = e.call(NI_MALLOC, &args![capacity << 2]).u32();
        e.set(this, NiTArray::m_pBase, storage);
    }
    this
}

// Typed from 00c632f0
/// Unnamed in the engine map: a scalar deleting destructor of a 0xC-byte `NiExtraData`
/// class of this unit (vtable word `010c361c`; its `GetRTTI` answers `012043b8`):
/// `NiExtraData`'s destructor body and the sized delete of 0xC bytes with bit 0 of `flags`.
/// Returns `this`.
pub fn delete_extra(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(EXTRA_DATA_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(NI_SIZED_DELETE, &args![this, 0xcu32]);
    }
    this
}
