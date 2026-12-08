//! `NiLookAtInterpolator` (Xbox PDB): the interpolator that aims an object at another. Its small
//! methods (dependencies, time range, cloning, streamables, equality, construction, destruction,
//! member copy, allocation and binary streaming) and its transform `Update`, the per-frame work of
//! a look-at controller: the position, roll and scale of three child interpolators, the target's
//! parent transform and the rotation that turns toward the look-at object.
//!
//! Stage 1: the object stays in guest memory; each function stays registered at its exe address.
//! **Floats.** The AI threads run animations too, so every x87 step is written with engine-core's
//! x87 helpers ([`engine_core::x87`]): they round as the running thread's control word does
//! (24-bit on main, 53-bit on the other threads), which is exactly the exe's arithmetic.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// `NiLookAtInterpolator::ms_RTTI` (the class's `NiRTTI` record).
const NI_LOOK_AT_INTERPOLATOR_RTTI: u32 = 0x011f_3f90;

/// `NiLookAtInterpolator`'s vtable (the address the constructor and destructor store) and size.
const VTABLE: u32 = 0x0109_8b0c;
const OBJECT_SIZE: u32 = 0x44;
/// Fields (Xbox PDB names, PC offsets as the code uses them): `NiInterpolator::m_fLastTime`
/// +0x08, `m_uFlags` +0x0c (16 bits: bit 0 flip, bits 1-2 the axis), `m_pkLookAt` +0x10,
/// `m_kLookAtName` +0x14, `m_kTransformValue` +0x18 (translate +0x18, rotate +0x24, scale +0x34)
/// and `m_aspInterpolators` +0x38 (three pointers).
const LAST_TIME: u32 = 0x08;
const FLAGS: u32 = 0x0c;
const LOOK_AT: u32 = 0x10;
const LOOK_AT_NAME: u32 = 0x14;
const TRANSFORM: u32 = 0x18;
const ROTATE: u32 = 0x24;
const SCALE: u32 = 0x34;
const INTERPOLATORS: u32 = 0x38;
/// The empty fixed string's handle (`0109b220`) and the handle at `011f49e0` the name goes back
/// to without a look-at target.
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NO_LOOK_AT_NAME: u32 = 0x011f_49e0;
/// The floats the active time range starts from (`01098b04`, `01015f5c`) and the doubles it is
/// compared with at the end (`010231b0`, `010241b0`); `01015f5c` is also the float an invalid
/// transform part is set to.
const RANGE_START_FLOAT: u32 = 0x0109_8b04;
const INVALID_FLOAT: u32 = 0x0101_5f5c;
const RANGE_START_DOUBLE: u32 = 0x0102_31b0;
const INVALID_DOUBLE: u32 = 0x0102_41b0;
/// The constructor's initial values: the translation (`011a8400`, three words), the rotation
/// (`011f3704`, four words) and the scale float (`01096b8c`).
const INITIAL_TRANSLATE: u32 = 0x011a_8400;
const INITIAL_ROTATE: u32 = 0x011f_3704;
const INITIAL_SCALE: u32 = 0x0109_6b8c;
/// `Update`'s constants: the smallest squared distance that turns the target (`01017d00`), the
/// bounds of a direction's z near +1 (`01098c00` float, `01098bf8` double) and near -1
/// (`01098bf0` float, `01098be8` double), the up vectors for those cases (`011a9478`) and the
/// others (`011a9484`), and the identity matrix (`011a9448`).
const MIN_DISTANCE_SQUARED: u32 = 0x0101_7d00;
const POLE_ABOVE: u32 = 0x0109_8c00;
const POLE_BELOW: u32 = 0x0109_8bf8;
const ANTIPOLE_BELOW: u32 = 0x0109_8bf0;
const ANTIPOLE_ABOVE: u32 = 0x0109_8be8;
const POLE_UP: u32 = 0x011a_9478;
const UP: u32 = 0x011a_9484;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// Callees (thiscall unless noted): `NiInterpolator`'s constructor (`00a56ff0`), destructor
/// (`00a57010`), `GetSequenceInterpolator` (`00a57050`), `LoadBinary` (`00a88a40`) and
/// `GetViewerStrings` (`00a570b0`); `NiKeyBasedInterpolator::CopyMembers` (`00aa1000`); the base
/// `RegisterStreamables` (`00a81fe0`), `IsEqual` (`00ba87d0`) and `SaveBinary` (`00a724d0`);
/// `NiObject::ProcessClone` (`00a5d430`) and `NiObject::Clone` (`00a5d680`); the clone map's
/// lookup (`00a53c30`, `(key, &value)`); `NiQuatTransform`'s `operator==` (`00a391c0`),
/// `LoadBinary` (`00a38bb0`), `SaveBinary` (`00a38b60`) and `GetViewerStrings` (`00a38cb0`).
const NI_INTERPOLATOR_CONSTRUCT: u32 = 0x00a5_6ff0;
const NI_INTERPOLATOR_DESTRUCT: u32 = 0x00a5_7010;
const NI_INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR: u32 = 0x00a5_7050;
const NI_INTERPOLATOR_LOAD_BINARY: u32 = 0x00a8_8a40;
const NI_INTERPOLATOR_GET_VIEWER_STRINGS: u32 = 0x00a5_70b0;
const KEY_BASED_COPY_MEMBERS: u32 = 0x00aa_1000;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a8_1fe0;
const BASE_IS_EQUAL: u32 = 0x00ba_87d0;
const BASE_SAVE_BINARY: u32 = 0x00a7_24d0;
const NI_OBJECT_PROCESS_CLONE: u32 = 0x00a5_d430;
const NI_OBJECT_CLONE: u32 = 0x00a5_d680;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const QUAT_TRANSFORM_EQUALS: u32 = 0x00a3_91c0;
const QUAT_TRANSFORM_LOAD_BINARY: u32 = 0x00a3_8bb0;
const QUAT_TRANSFORM_SAVE_BINARY: u32 = 0x00a3_8b60;
const QUAT_TRANSFORM_GET_VIEWER_STRINGS: u32 = 0x00a3_8cb0;
/// The stream: `ResolveLinkID` (`00a64620`), `LoadCStringAsFixedString` (`00a64ea0`),
/// `LoadFixedString` (`00a64df0`) and `SaveFixedString` (`00a641f0`); `SaveLinkID` (virtual
/// slot `0x30`) and `RegisterFixedString` (slot `0x20`).
const RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const LOAD_CSTRING_AS_FIXED_STRING: u32 = 0x00a6_4ea0;
const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const SAVE_FIXED_STRING: u32 = 0x00a6_41f0;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_FIXED_STRING: u32 = 0x20;
/// `NiStream::m_uiNifFileVersion` +0xd8, `m_pkIstr` +0x24c and `m_pkOstr` +0x250 (Xbox PDB
/// names, PC offsets), and the binary stream's position (+4), read (+8) and write (+0xc).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// Viewer strings: `NiGetViewerString` (`00a7d330`) and its pointer form (`00a7d5a0`), cdecl;
/// the array's resize (`0096ad30`) and `SetAt` (`0096ae90`); the label `"m_pkLookAt"`.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
const TEXT_LOOK_AT: u32 = 0x0109_8c04;
/// `00aa13e0` (cdecl, one word): allocates from the Ni allocator; `00a5b690` (cdecl): the
/// fixed-string handle for a C string.
const GET_FIXED_STRING: u32 = 0x00a5_b690;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// Math callees of `Update` (thiscall): the matrix times a point (`004b4500`, `(&result,
/// &point)`), `NiPoint3::Unitize` (`004a0c10`), `NiMatrix3::TransposeTimes` (`00a588a0`,
/// `(&result, &matrix)`), the z rotation (`004a0c90`, the angle), the matrix product
/// (`0043f8d0`, `(&result, &matrix)`) and `NiQuaternion::FromRotation` (`00a6df40`, the
/// matrix); each answers its result's address where it has one.
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
const POINT_UNITIZE: u32 = 0x004a_0c10;
const MATRIX_TRANSPOSE_TIMES: u32 = 0x00a5_88a0;
const MATRIX_MAKE_Z_ROTATION: u32 = 0x004a_0c90;
const MATRIX_TIMES_MATRIX: u32 = 0x0043_f8d0;
const QUATERNION_FROM_ROTATION: u32 = 0x00a6_df40;
/// Virtual slots: `DeleteThis` (`0x04`), `IsEqual` (`0x5c`), `RegisterStreamables` (`0x54`),
/// `GetViewerStrings` (`0x60`); on interpolators the point3 update (`0x94`), the float update
/// (`0x9c`), `Collapse` (`0xbc`), `GetActiveTimeRange` (`0xc0`), `GuaranteeTimeRange`
/// (`0xc4`) and `GetSequenceInterpolator` (`0xc8`); the palette's object lookup (`0x8c`).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_GET_VIEWER_STRINGS: u32 = 0x60;
const SLOT_UPDATE_POINT3: u32 = 0x94;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_GET_ACTIVE_TIME_RANGE: u32 = 0xc0;
const SLOT_GUARANTEE_TIME_RANGE: u32 = 0xc4;
const SLOT_GET_SEQUENCE_INTERPOLATOR: u32 = 0xc8;
const SLOT_PALETTE_GET: u32 = 0x8c;

/// The low 16 bits of a word, as the exe keeps the flag fields.
#[allow(clippy::cast_possible_truncation)]
fn low16(value: u32) -> u16 {
    value as u16
}

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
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

/// The inline `NiFixedString::operator=` of the handle at `slot` to `handle`: the new handle
/// counted and the old one uncounted (neither when it is the empty string's).
fn assign_fixed_string(e: &mut Engine, slot: u32, handle: u32) {
    if e.mem.u32(slot) == handle {
        return;
    }
    if handle != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_INCREMENT, &args![handle.wrapping_sub(8)]);
    }
    let old = e.mem.u32(slot);
    if old != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
    }
    e.mem.set_u32(slot, handle);
}

/// The three interpolator slots' addresses.
fn interpolator_slots(this: u32) -> [u32; 3] {
    [0u32, 4, 8].map(|k| this.wrapping_add(INTERPOLATORS + k))
}

// Typed from 00a4b8d0
/// `NiLookAtInterpolator::ResolveDependencies` (Xbox PDB): without a look-at object, the
/// palette finds the one named by the look-at name (its slot `0x8c`, the name's address);
/// false when it finds none. True otherwise.
pub fn resolve_dependencies(e: &mut Engine, this: Ptr, palette: Ptr) -> bool {
    let this = this.addr();
    if e.mem.u32(this.wrapping_add(LOOK_AT)) == 0 {
        let name = this.wrapping_add(LOOK_AT_NAME);
        let found = e
            .vcall(palette.addr(), SLOT_PALETTE_GET, &args![name])
            .u32();
        if found == 0 {
            return false;
        }
        e.mem.set_u32(this.wrapping_add(LOOK_AT), found);
    }
    true
}

// Typed from 00a4b900
/// `NiLookAtInterpolator::Collapse` (Xbox PDB): each of the three interpolators collapses
/// (slot `0xbc`).
pub fn collapse(e: &mut Engine, this: Ptr) {
    for slot in interpolator_slots(this.addr()) {
        let interpolator = e.mem.u32(slot);
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
        }
    }
}

// Typed from 00a4b930
/// `NiLookAtInterpolator::GetActiveTimeRange` (Xbox PDB): the range starts from the floats at
/// `01098b04` and `01015f5c`; each interpolator's active time range (slot `0xc0`, into the
/// two argument stack words) that is not empty (start equal to end; unordered counts as not
/// equal) lowers the start and raises the end (NaN changes nothing). A range still at both
/// starting values (compared with the doubles at `010231b0` and `010241b0`) becomes 0.0 to
/// 0.0.
pub fn get_active_time_range(e: &mut Engine, this: Ptr, start: Ptr, end: Ptr) {
    let start = start.addr();
    let end = end.addr();
    let value = x87_quiet_bits(e.mem.u32(RANGE_START_FLOAT));
    e.mem.set_u32(start, value);
    let value = x87_quiet_bits(e.mem.u32(INVALID_FLOAT));
    e.mem.set_u32(end, value);
    // Frame: the argument words, reused for each interpolator's range.
    e.with_stack(8, |e, frame| {
        let range_start = frame.addr();
        let range_end = range_start + 4;
        e.mem.set_u32(range_start, start);
        e.mem.set_u32(range_end, end);
        for slot in interpolator_slots(this.addr()) {
            let interpolator = e.mem.u32(slot);
            if interpolator == 0 {
                continue;
            }
            e.vcall(
                interpolator,
                SLOT_GET_ACTIVE_TIME_RANGE,
                &args![range_start, range_end],
            );
            let first_bits = e.mem.u32(range_start);
            let last_bits = e.mem.u32(range_end);
            let first = x87_load32(first_bits);
            let last = x87_load32(last_bits);
            if last == first {
                continue;
            }
            if x87_load32(e.mem.u32(start)) > first {
                e.mem.set_u32(start, x87_quiet_bits(first_bits));
            }
            if x87_load32(e.mem.u32(end)) < last {
                e.mem.set_u32(end, x87_quiet_bits(last_bits));
            }
        }
    });
    let unchanged_start = f64::from_bits(e.mem.u64(RANGE_START_DOUBLE));
    if x87_load32(e.mem.u32(start)) == unchanged_start {
        let unchanged_end = f64::from_bits(e.mem.u64(INVALID_DOUBLE));
        if x87_load32(e.mem.u32(end)) == unchanged_end {
            e.mem.set_f32(start, 0.0);
            e.mem.set_f32(end, 0.0);
        }
    }
}

// Typed from 00a4b9f0
/// `NiLookAtInterpolator::GuaranteeTimeRange` (Xbox PDB): each interpolator gets
/// `GuaranteeTimeRange(start, end)` (slot `0xc4`).
pub fn guarantee_time_range(e: &mut Engine, this: Ptr, start: f32, end: f32) {
    for slot in interpolator_slots(this.addr()) {
        let interpolator = e.mem.u32(slot);
        if interpolator != 0 {
            let start = x87_quiet(start).to_bits();
            let end = x87_quiet(end).to_bits();
            e.vcall(interpolator, SLOT_GUARANTEE_TIME_RANGE, &args![start, end]);
        }
    }
}

// Typed from 00a4ba30
/// `NiLookAtInterpolator::GetSequenceInterpolator` (Xbox PDB): the clone
/// `NiInterpolator::GetSequenceInterpolator` makes, whose interpolators become this one's
/// interpolators' sequence interpolators (slot `0xc8` with the same range; counted, the
/// clone's old ones released).
pub fn get_sequence_interpolator(e: &mut Engine, this: Ptr, start: f32, end: f32) -> u32 {
    let start = x87_quiet(start).to_bits();
    let end = x87_quiet(end).to_bits();
    let clone = e
        .call(
            NI_INTERPOLATOR_GET_SEQUENCE_INTERPOLATOR,
            &args![this, start, end],
        )
        .u32();
    let ours = interpolator_slots(this.addr());
    let theirs = interpolator_slots(clone);
    for (mine, slot) in ours.iter().zip(theirs) {
        let interpolator = e.mem.u32(*mine);
        if interpolator == 0 {
            continue;
        }
        let sequence = e
            .vcall(
                interpolator,
                SLOT_GET_SEQUENCE_INTERPOLATOR,
                &args![start, end],
            )
            .u32();
        assign_pointer(e, slot, sequence);
    }
    clone
}

// Typed from 00a4bae0
/// `NiLookAtInterpolator::SetUpDependencies` (Xbox PDB): with a name on the look-at object
/// (+8), the look-at name becomes that name's fixed string (`00a5b690`, the temporary
/// uncounted afterwards), the look-at object is cleared and true is returned; without one the
/// name becomes the handle at `011f49e0` and false is returned.
pub fn set_up_dependencies(e: &mut Engine, this: Ptr) -> bool {
    let this = this.addr();
    let look_at = e.mem.u32(this.wrapping_add(LOOK_AT));
    let name = e.mem.u32(look_at.wrapping_add(8));
    let slot = this.wrapping_add(LOOK_AT_NAME);
    if name == 0 {
        let handle = e.mem.u32(NO_LOOK_AT_NAME);
        assign_fixed_string(e, slot, handle);
        return false;
    }
    let handle = e.call(GET_FIXED_STRING, &args![name]).u32();
    assign_fixed_string(e, slot, handle);
    if handle != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
    e.mem.set_u32(this.wrapping_add(LOOK_AT), 0);
    true
}

// Typed from 00a4bb80
/// `NiLookAtInterpolator::ProcessClone` (Xbox PDB): `NiObject::ProcessClone`; then the clone
/// of this interpolator is looked up in the cloning process's map (`00a53c30` on its first
/// word, into the argument's stack word set to 0) and its look-at object becomes the look-at
/// object's clone when the map has one, the same object otherwise.
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    e.call(NI_OBJECT_PROCESS_CLONE, &args![this, cloning]);
    let map = e.mem.u32(cloning.addr());
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, 0);
        e.call(CLONE_MAP_GET_AT, &args![map, this, slot]);
        let look_at = e.mem.u32(this.addr().wrapping_add(LOOK_AT));
        let clone = e.mem.u32(slot);
        let map = e.mem.u32(cloning.addr());
        let found = e.call(CLONE_MAP_GET_AT, &args![map, look_at, slot]).bool();
        let value = if found {
            e.mem.u32(slot)
        } else {
            e.mem.u32(this.addr().wrapping_add(LOOK_AT))
        };
        e.mem.set_u32(clone.wrapping_add(LOOK_AT), value);
    });
}

// Typed from 00a4bbe0
/// `NiLookAtInterpolator::RegisterStreamables` (Xbox PDB): false when the base's
/// `RegisterStreamables` (`00a81fe0`) or one of the interpolators' (slot `0x54`) is; then the
/// look-at name registers with the stream (its slot `0x20`). True.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    for slot in interpolator_slots(this.addr()) {
        let interpolator = e.mem.u32(slot);
        if interpolator != 0
            && !e
                .vcall(interpolator, SLOT_REGISTER_STREAMABLES, &args![stream])
                .bool()
        {
            return false;
        }
    }
    let name = this.addr().wrapping_add(LOOK_AT_NAME);
    e.vcall(stream.addr(), SLOT_REGISTER_FIXED_STRING, &args![name]);
    true
}

// Typed from 00a4bc40
/// `NiLookAtInterpolator::IsEqual` (Xbox PDB): the base's `IsEqual` (`00ba87d0`), the same
/// flags, both or neither look-at object (this one's `IsEqual` the other's, slot `0x5c`), the
/// same transform (`NiQuatTransform::operator==`), and per interpolator both or neither, this
/// one's `IsEqual` the other's.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let this = this.addr();
    let other = other.addr();
    if e.mem.u16(this.wrapping_add(FLAGS)) != e.mem.u16(other.wrapping_add(FLAGS)) {
        return false;
    }
    let look_at = e.mem.u32(this.wrapping_add(LOOK_AT));
    let other_look_at = e.mem.u32(other.wrapping_add(LOOK_AT));
    if (look_at != 0) != (other_look_at != 0) {
        return false;
    }
    if look_at != 0 {
        let other_look_at = e.mem.u32(other.wrapping_add(LOOK_AT));
        if other_look_at != 0 {
            let look_at = e.mem.u32(this.wrapping_add(LOOK_AT));
            if !e
                .vcall(look_at, SLOT_IS_EQUAL, &args![other_look_at])
                .bool()
            {
                return false;
            }
        }
    }
    if !e
        .call(
            QUAT_TRANSFORM_EQUALS,
            &args![this.wrapping_add(TRANSFORM), other.wrapping_add(TRANSFORM)],
        )
        .bool()
    {
        return false;
    }
    for (mine, theirs) in interpolator_slots(this)
        .iter()
        .zip(interpolator_slots(other))
    {
        let ours = e.mem.u32(*mine);
        let other_interpolator = e.mem.u32(theirs);
        if ours != 0 {
            if other_interpolator == 0 {
                return false;
            }
            if !e
                .vcall(ours, SLOT_IS_EQUAL, &args![other_interpolator])
                .bool()
            {
                return false;
            }
        } else if other_interpolator != 0 {
            return false;
        }
    }
    true
}

// Typed from 00a4bcf0
/// `NiLookAtInterpolator::NiLookAtInterpolator` (Xbox PDB; `(look-at object, axis, flip)`):
/// the `NiInterpolator` constructor, the vtable, the look-at object, flags 0, the empty name,
/// the translation from `011a8400`, the rotation from `011f3704`, the scale from the float at
/// `01096b8c` and no interpolators; flag bit 0 is the low byte of `flip`, bits 1-2 the low 16
/// bits of `axis * 2` (or-ed into the cleared bits), and the (null) interpolators are
/// released as the member reset does. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, look_at: u32, axis: u32, flip: u32) -> Ptr {
    e.call(NI_INTERPOLATOR_CONSTRUCT, &args![this]);
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(LOOK_AT), look_at);
    e.mem.set_u16(object.wrapping_add(FLAGS), 0);
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(object.wrapping_add(LOOK_AT_NAME), empty);
    for k in 0..3 {
        let word = e.mem.u32(INITIAL_TRANSLATE + 4 * k);
        e.mem.set_u32(object.wrapping_add(TRANSFORM + 4 * k), word);
    }
    for k in 0..4 {
        let word = e.mem.u32(INITIAL_ROTATE + 4 * k);
        e.mem.set_u32(object.wrapping_add(ROTATE + 4 * k), word);
    }
    let scale = x87_quiet_bits(e.mem.u32(INITIAL_SCALE));
    e.mem.set_u32(object.wrapping_add(SCALE), scale);
    for slot in interpolator_slots(object) {
        e.mem.set_u32(slot, 0);
    }
    let at = object.wrapping_add(FLAGS);
    let flags = e.mem.u16(at);
    e.mem.set_u16(
        at,
        if flip & 0xff != 0 {
            flags | 1
        } else {
            flags & 0xfffe
        },
    );
    let flags = e.mem.u16(at);
    e.mem
        .set_u16(at, (flags & 0xfff9) | low16(axis.wrapping_mul(2)));
    for slot in interpolator_slots(object) {
        let interpolator = e.mem.u32(slot);
        if interpolator != 0 {
            release(e, interpolator);
            e.mem.set_u32(slot, 0);
        }
    }
    this
}

// Typed from 00a4be20
/// Unnamed in the engine map: the `NiLookAtInterpolator` destructor body (the deleting
/// destructor `00a4c5c0` runs it). Stores the vtable, sets the look-at name to the handle at
/// `011f49e0`, releases the interpolators from the last, uncounts the name (unless it is the
/// empty string's) and ends in the `NiInterpolator` destructor (`00a57010`).
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    let handle = e.mem.u32(NO_LOOK_AT_NAME);
    assign_fixed_string(e, object.wrapping_add(LOOK_AT_NAME), handle);
    for slot in interpolator_slots(object).iter().rev() {
        let interpolator = e.mem.u32(*slot);
        if interpolator != 0 {
            release(e, interpolator);
        }
    }
    let name = e.mem.u32(object.wrapping_add(LOOK_AT_NAME));
    if name != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    e.call(NI_INTERPOLATOR_DESTRUCT, &args![this]);
}

/// The x87 values `FLD dword` gives for the floats at `address`, `address + 4` and
/// `address + 8`.
fn load3(e: &Engine, address: u32) -> [f64; 3] {
    [0u32, 4, 8].map(|k| x87_load32(e.mem.u32(address.wrapping_add(k))))
}

/// Stores the bits of three floats at `address`.
fn store3(e: &mut Engine, address: u32, bits: [u32; 3]) {
    for (k, word) in bits.iter().enumerate() {
        e.mem
            .set_u32(address.wrapping_add(4 * u32::try_from(k).unwrap()), *word);
    }
}

/// `FCHS` of a loaded float, stored back: its quiet bits with the sign flipped.
fn negated(bits: u32) -> u32 {
    x87_quiet_bits(bits) ^ 0x8000_0000
}

/// Sets the translation x (+0x18), the rotation's second word (+0x28) and the scale (+0x34)
/// to the float at `01015f5c`, as `Update` marks a transform invalid.
fn invalidate(e: &mut Engine, this: u32) {
    let invalid = x87_quiet_bits(e.mem.u32(INVALID_FLOAT));
    for offset in [TRANSFORM, 0x28, SCALE] {
        e.mem.set_u32(this.wrapping_add(offset), invalid);
    }
}

// Typed from 00a4bec0
/// `NiLookAtInterpolator::Update` (Xbox PDB; the transform form: time, target, out
/// transform). Without a look-at object the out transform's translation x (+0), rotation x
/// (+0x10) and scale (+0x1c) and this one's matching fields become the float at `01015f5c`
/// (false). The position is the first interpolator's point3 update (slot `0x94`; false and
/// this transform invalidated when it fails, else it becomes this translation) or the
/// target's local translation (+0x58); with the target's parent (+0x18) it goes through the
/// parent's world rotation (+0x68, `004b4500`), scale (+0x98) and translation (+0x8c),
/// without one the rotation is the identity (`011a9448`). The direction to the look-at
/// object's world translation (+0x8c), when its squared length is at least the float at
/// `01017d00`, is unitized (`004a0c10`); the up vector is `011a9478` when its z is near +1 or
/// -1 (the bounds at `01098c00`/`01098bf8` and `01098bf0`/`01098be8`), `011a9484` otherwise,
/// made perpendicular (minus the direction times its y or z) and unitized; the direction is
/// negated unless flag bit 0 is set; with the cross product of up and direction the axis
/// (flag bits 1-2) chooses the columns (0: direction, up, -cross; 1: cross, direction, -up;
/// 2: cross, up, direction; 3 leaves the rotation stack words as they are, the frame's
/// memory here). The rotation is the parent's transposed times it (`00a588a0`), rolled when
/// the second interpolator's float update gives an angle (a z rotation of minus the angle,
/// `004a0c90`, applied after, `0043f8d0`; false and invalid when that fails). A short
/// direction gives the identity rotation without the roll. The rotation becomes this
/// rotation (`NiQuaternion::FromRotation`), the third interpolator's float update this scale
/// (false and invalid when it fails). When the scale, rotation x and translation x all equal
/// the double at `010241b0`, the out transform is marked invalid (false); otherwise this
/// transform is copied out, the time becomes the last time and the answer is true.
pub fn update(e: &mut Engine, this: Ptr, time: f32, target: u32, out: Ptr) -> bool {
    let object = this.addr();
    let out = out.addr();
    let look_at = e.mem.u32(object.wrapping_add(LOOK_AT));
    if look_at == 0 {
        let invalid = x87_quiet_bits(e.mem.u32(INVALID_FLOAT));
        for offset in [0u32, 0x10, 0x1c] {
            e.mem.set_u32(out.wrapping_add(offset), invalid);
        }
        invalidate(e, object);
        return false;
    }
    let time_bits = x87_quiet(time).to_bits();
    // Frame (offsets from the stack pointer after the 0xe0 bytes of locals): the scale and
    // update floats +0, the look-at position (then the up vector's offset) +4, the world
    // position (then the cross product) +0x10, the direction +0x1c, the transformed position
    // (then the up vector) +0x28, the rotation +0x34, the position +0x58, the quaternion
    // +0x64, the parent's rotation +0x74 and two matrix results +0x98 and +0xbc.
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr();
        let scale_word = base;
        let look_at_position = base + 4;
        let world = base + 0x10;
        let direction = base + 0x1c;
        let up = base + 0x28;
        let rotation = base + 0x34;
        let position = base + 0x58;
        let quaternion = base + 0x64;
        let parent_rotation = base + 0x74;
        let product = base + 0x98;
        let rolled = base + 0xbc;
        for k in 0..3 {
            let word = e.mem.u32(look_at.wrapping_add(0x8c + 4 * k));
            e.mem.set_u32(look_at_position + 4 * k, word);
        }
        let parent = e.mem.u32(target.wrapping_add(0x18));
        let first = e.mem.u32(object.wrapping_add(INTERPOLATORS));
        if first != 0 {
            let ok = e
                .vcall(
                    first,
                    SLOT_UPDATE_POINT3,
                    &args![time_bits, target, position],
                )
                .bool();
            if !ok {
                invalidate(e, object);
                return false;
            }
            for k in 0..3 {
                let word = e.mem.u32(position + 4 * k);
                e.mem.set_u32(object.wrapping_add(TRANSFORM + 4 * k), word);
            }
        } else {
            for k in 0..3 {
                let word = e.mem.u32(target.wrapping_add(0x58 + 4 * k));
                e.mem.set_u32(position + 4 * k, word);
            }
        }
        if parent != 0 {
            for k in 0..9 {
                let word = e.mem.u32(parent.wrapping_add(0x68 + 4 * k));
                e.mem.set_u32(parent_rotation + 4 * k, word);
            }
            let scale = x87_quiet_bits(e.mem.u32(parent.wrapping_add(0x98)));
            e.mem.set_u32(scale_word, scale);
            let turned = e
                .call(MATRIX_TIMES_POINT, &args![parent_rotation, up, position])
                .u32();
            let s = x87_load32(e.mem.u32(scale_word));
            let tx = x87_load32(e.mem.u32(turned));
            e.mem.set_u32(world, x87_store32(x87_mul(tx, s)));
            let ty = x87_load32(e.mem.u32(turned.wrapping_add(4)));
            e.mem.set_u32(world + 4, x87_store32(x87_mul(ty, s)));
            let tz = x87_m32(e.mem.u32(turned.wrapping_add(8)));
            e.mem.set_u32(world + 8, x87_store32(x87_mul(s, tz)));
            for k in 0..3 {
                let translate = x87_load32(e.mem.u32(parent.wrapping_add(0x8c + 4 * k)));
                let scaled = x87_m32(e.mem.u32(world + 4 * k));
                let sum = x87_store32(x87_add(translate, scaled));
                e.mem.set_u32(up + 4 * k, sum);
                e.mem.set_u32(world + 4 * k, sum);
            }
        } else {
            for k in 0..9 {
                let word = e.mem.u32(IDENTITY_MATRIX + 4 * k);
                e.mem.set_u32(parent_rotation + 4 * k, word);
            }
            for k in 0..3 {
                let word = e.mem.u32(position + 4 * k);
                e.mem.set_u32(world + 4 * k, word);
            }
        }
        for k in 0..3 {
            let to = x87_load32(e.mem.u32(look_at_position + 4 * k));
            let from = x87_m32(e.mem.u32(world + 4 * k));
            e.mem
                .set_u32(direction + 4 * k, x87_store32(x87_sub(to, from)));
        }
        let [dx, dy, dz] = load3(e, direction);
        let sum = x87_add(x87_mul(dx, dx), x87_mul(dy, dy));
        let length = x87_store32(x87_add(sum, x87_mul(dz, dz)));
        e.mem.set_u32(scale_word, length);
        let length = x87_load32(length);
        let threshold = x87_m32(e.mem.u32(MIN_DISTANCE_SQUARED));
        if length < threshold {
            let identity = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            for (k, value) in (0u32..).zip(identity) {
                e.mem.set_f32(rotation + 4 * k, value);
            }
        } else {
            e.call(POINT_UNITIZE, &args![direction]);
            let z = x87_load32(e.mem.u32(direction + 8));
            let pole = (z < x87_m32(e.mem.u32(POLE_ABOVE))
                && z > f64::from_bits(e.mem.u64(POLE_BELOW)))
                || (x87_m32(e.mem.u32(ANTIPOLE_BELOW)) < z
                    && z < f64::from_bits(e.mem.u64(ANTIPOLE_ABOVE)));
            let (factor, source) = if pole {
                (e.mem.u32(direction + 4), POLE_UP)
            } else {
                (e.mem.u32(direction + 8), UP)
            };
            e.mem.set_u32(scale_word, x87_quiet_bits(factor));
            for k in 0..3 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(up + 4 * k, word);
            }
            let [dx, dy, dz] = load3(e, direction);
            let factor = x87_load32(e.mem.u32(scale_word));
            let along = [
                x87_store32(x87_mul(dx, factor)),
                x87_store32(x87_mul(dy, factor)),
                x87_store32(x87_mul(dz, factor)),
            ];
            store3(e, look_at_position, along);
            for k in 0..3 {
                let u = x87_load32(e.mem.u32(up + 4 * k));
                let a = x87_m32(e.mem.u32(look_at_position + 4 * k));
                e.mem.set_u32(up + 4 * k, x87_store32(x87_sub(u, a)));
            }
            e.call(POINT_UNITIZE, &args![up]);
            if e.mem.u8(object.wrapping_add(FLAGS)) & 1 == 0 {
                for k in 0..3 {
                    let flipped = negated(e.mem.u32(direction + 4 * k));
                    e.mem.set_u32(look_at_position + 4 * k, flipped);
                    e.mem.set_u32(direction + 4 * k, flipped);
                }
            }
            let axis = (u32::from(e.mem.u16(object.wrapping_add(FLAGS))) >> 1) & 3;
            let dz = x87_load32(e.mem.u32(direction + 8));
            let dy = x87_load32(e.mem.u32(direction + 4));
            let [ux, uy, uz] = load3(e, up);
            let dx_operand = x87_m32(e.mem.u32(direction));
            let cross = [
                x87_store32(x87_sub(x87_mul(uy, dz), x87_mul(uz, dy))),
                x87_store32(x87_sub(x87_mul(uz, dx_operand), x87_mul(ux, dz))),
                x87_store32(x87_sub(x87_mul(ux, dy), x87_mul(uy, dx_operand))),
            ];
            store3(e, world, cross);
            let quiet = |e: &Engine, address: u32| -> [u32; 3] {
                [0u32, 4, 8].map(|k| x87_quiet_bits(e.mem.u32(address + k)))
            };
            let columns = match axis {
                0 => {
                    let d = quiet(e, direction);
                    let u = quiet(e, up);
                    let minus = quiet(e, world).map(negated);
                    store3(e, look_at_position, minus);
                    Some([d, u, minus])
                }
                1 => {
                    let c = quiet(e, world);
                    let d = quiet(e, direction);
                    let minus = quiet(e, up).map(negated);
                    store3(e, look_at_position, minus);
                    Some([c, d, minus])
                }
                2 => Some([quiet(e, world), quiet(e, up), quiet(e, direction)]),
                _ => None,
            };
            if let Some(columns) = columns {
                for (column, values) in columns.iter().enumerate() {
                    for (row, bits) in values.iter().enumerate() {
                        let at = rotation + 4 * u32::try_from(3 * row + column).unwrap();
                        e.mem.set_u32(at, x87_quiet_bits(*bits));
                    }
                }
            }
            let result = e
                .call(
                    MATRIX_TRANSPOSE_TIMES,
                    &args![parent_rotation, product, rotation],
                )
                .u32();
            for k in 0..9 {
                let word = e.mem.u32(result.wrapping_add(4 * k));
                e.mem.set_u32(rotation + 4 * k, word);
            }
            let roll = e.mem.u32(object.wrapping_add(INTERPOLATORS + 4));
            if roll != 0 {
                let ok = e
                    .vcall(
                        roll,
                        SLOT_UPDATE_FLOAT,
                        &args![time_bits, target, scale_word],
                    )
                    .bool();
                if !ok {
                    invalidate(e, object);
                    return false;
                }
                let angle = negated(e.mem.u32(scale_word));
                e.call(MATRIX_MAKE_Z_ROTATION, &args![product, angle]);
                let result = e
                    .call(MATRIX_TIMES_MATRIX, &args![rotation, rolled, product])
                    .u32();
                for k in 0..9 {
                    let word = e.mem.u32(result.wrapping_add(4 * k));
                    e.mem.set_u32(rotation + 4 * k, word);
                }
            }
        }
        e.call(QUATERNION_FROM_ROTATION, &args![quaternion, rotation]);
        for k in 0..4 {
            let word = e.mem.u32(quaternion + 4 * k);
            e.mem.set_u32(object.wrapping_add(ROTATE + 4 * k), word);
        }
        let scaler = e.mem.u32(object.wrapping_add(INTERPOLATORS + 8));
        if scaler != 0 {
            let ok = e
                .vcall(
                    scaler,
                    SLOT_UPDATE_FLOAT,
                    &args![time_bits, target, scale_word],
                )
                .bool();
            if !ok {
                invalidate(e, object);
                return false;
            }
            let scale = x87_quiet_bits(e.mem.u32(scale_word));
            e.mem.set_u32(object.wrapping_add(SCALE), scale);
        }
        let invalid = f64::from_bits(e.mem.u64(INVALID_DOUBLE));
        if x87_load32(e.mem.u32(object.wrapping_add(SCALE))) == invalid
            && x87_load32(e.mem.u32(object.wrapping_add(0x28))) == invalid
            && x87_load32(e.mem.u32(object.wrapping_add(TRANSFORM))) == invalid
        {
            let value = x87_quiet_bits(e.mem.u32(INVALID_FLOAT));
            for offset in [0u32, 0x10, 0x1c] {
                e.mem.set_u32(out.wrapping_add(offset), value);
            }
            return false;
        }
        for k in 0..8 {
            let word = e.mem.u32(object.wrapping_add(TRANSFORM + 4 * k));
            e.mem.set_u32(out.wrapping_add(4 * k), word);
        }
        e.mem.set_u32(object.wrapping_add(LAST_TIME), time_bits);
        true
    })
}

// Typed from 00a4c4b0
/// `NiLookAtInterpolator::CopyMembers` (Xbox PDB): `NiKeyBasedInterpolator::CopyMembers`,
/// the flags (bit 0 and bits 1-2 as this one's), the look-at object, the look-at name set to
/// the handle at `011f49e0`, the transform (eight words) and a clone of each interpolator
/// (`NiObject::Clone`, counted into the destination; the old one released).
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(KEY_BASED_COPY_MEMBERS, &args![this, destination, cloning]);
    let source = this.addr();
    let copy = destination.addr();
    let flags_at = copy.wrapping_add(FLAGS);
    let flags = e.mem.u16(source.wrapping_add(FLAGS));
    e.mem.set_u16(flags_at, flags);
    let flags = if e.mem.u8(source.wrapping_add(FLAGS)) & 1 != 0 {
        flags | 1
    } else {
        flags & 0xfffe
    };
    e.mem.set_u16(flags_at, flags);
    let change = (flags ^ e.mem.u16(source.wrapping_add(FLAGS))) & 6;
    e.mem.set_u16(flags_at, e.mem.u16(flags_at) ^ change);
    let look_at = e.mem.u32(source.wrapping_add(LOOK_AT));
    e.mem.set_u32(copy.wrapping_add(LOOK_AT), look_at);
    let handle = e.mem.u32(NO_LOOK_AT_NAME);
    assign_fixed_string(e, copy.wrapping_add(LOOK_AT_NAME), handle);
    for k in 0..8 {
        let word = e.mem.u32(source.wrapping_add(TRANSFORM + 4 * k));
        e.mem.set_u32(copy.wrapping_add(TRANSFORM + 4 * k), word);
    }
    for (mine, slot) in interpolator_slots(source)
        .iter()
        .zip(interpolator_slots(copy))
    {
        let interpolator = e.mem.u32(*mine);
        if interpolator == 0 {
            continue;
        }
        let clone = e.call(NI_OBJECT_CLONE, &args![interpolator]).u32();
        assign_pointer(e, slot, clone);
    }
}

// Typed from 00a4c5a0
/// `NiLookAtInterpolator::CreateObject` (registered as the `"NiLookAtInterpolator"` loader at
/// `00a2bde0`; Ghidra has no function here): allocates 0x44 bytes and, when that succeeds,
/// constructs an interpolator in it with no look-at object, axis 0 and no flip. Returns it,
/// or 0.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        return 0;
    }
    e.call(0x00a4_bcf0, &args![block, 0u32, 0u32, 0u32]).u32()
}

// Typed from 00a4c5c0
/// `NiLookAtInterpolator::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00a4be20`, then the sized delete (`00aa1460`, `(this, size)`) of 0x44 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00a4_be20, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a4c5e0
/// `NiLookAtInterpolator::CreateClone` (Xbox PDB): a new interpolator (0x44 bytes,
/// constructed with no look-at object, axis 0 and no flip) and the member copy into it; when
/// the allocation fails the member copy still runs, into address 0, and 0 is returned.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if block == 0 {
        e.call(0x00a4_c4b0, &args![this, 0u32, cloning]);
        return 0;
    }
    let clone = e.call(0x00a4_bcf0, &args![block, 0u32, 0u32, 0u32]).u32();
    e.call(0x00a4_c4b0, &args![this, clone, cloning]);
    clone
}

/// One transfer of `size` bytes in one component through the binary stream at
/// `stream + side` with its function at `function`: the word at `slot` is set to `size` and
/// passed as the component size; the position advances by the bytes moved.
fn stream_transfer(
    e: &mut Engine,
    stream: u32,
    side: u32,
    function: u32,
    buffer: u32,
    size: u32,
    slot: u32,
) {
    let binary = e.mem.u32(stream.wrapping_add(side));
    let transfer = e.mem.u32(binary.wrapping_add(function));
    e.mem.set_u32(slot, size);
    let bytes = e
        .call(transfer, &args![binary, buffer, size, slot, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a4c630
/// `NiLookAtInterpolator::LoadBinary` (Xbox PDB): `NiInterpolator::LoadBinary`, the flags (2
/// bytes; the argument's own stack word is the component size word), the look-at object's
/// link (`ResolveLinkID`, not counted), the name (a C string made a fixed string before file
/// version `0x14010001`, a fixed string from then on), the transform
/// (`NiQuatTransform::LoadBinary`) and the three interpolators' links (counted; the old ones
/// released).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_INTERPOLATOR_LOAD_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream);
        let flags = object.wrapping_add(FLAGS);
        let input = (STREAM_INPUT, BINARY_STREAM_READ);
        stream_transfer(e, stream, input.0, input.1, flags, 2, slot.addr());
    });
    let look_at = e.call(RESOLVE_LINK_ID, &args![stream]).u32();
    e.mem.set_u32(object.wrapping_add(LOOK_AT), look_at);
    let name = object.wrapping_add(LOOK_AT_NAME);
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x1401_0001 {
        e.call(LOAD_CSTRING_AS_FIXED_STRING, &args![stream, name]);
    } else {
        e.call(LOAD_FIXED_STRING, &args![stream, name]);
    }
    e.call(
        QUAT_TRANSFORM_LOAD_BINARY,
        &args![object.wrapping_add(TRANSFORM), stream],
    );
    for slot in interpolator_slots(object) {
        let interpolator = e.call(RESOLVE_LINK_ID, &args![stream]).u32();
        assign_pointer(e, slot, interpolator);
    }
}

// Typed from 00a4c700
/// `NiLookAtInterpolator::SaveBinary` (Xbox PDB): the base's `SaveBinary` (`00a724d0`), the
/// flags (2 bytes; the argument's own stack word is the component size word), the look-at
/// object's link ID (the stream's slot `0x30`), the name (`SaveFixedString`), the transform
/// (`NiQuatTransform::SaveBinary`) and the three interpolators' link IDs.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream);
        let flags = object.wrapping_add(FLAGS);
        let output = (STREAM_OUTPUT, BINARY_STREAM_WRITE);
        stream_transfer(e, stream, output.0, output.1, flags, 2, slot.addr());
    });
    let look_at = e.mem.u32(object.wrapping_add(LOOK_AT));
    e.vcall(stream, SLOT_SAVE_LINK_ID, &args![look_at]);
    e.call(
        SAVE_FIXED_STRING,
        &args![stream, object.wrapping_add(LOOK_AT_NAME)],
    );
    e.call(
        QUAT_TRANSFORM_SAVE_BINARY,
        &args![object.wrapping_add(TRANSFORM), stream],
    );
    for slot in interpolator_slots(object) {
        let interpolator = e.mem.u32(slot);
        e.vcall(stream, SLOT_SAVE_LINK_ID, &args![interpolator]);
    }
}

/// The viewer-string array append the compiler inlined with the string in the stack word
/// `slot`: grows the array (16-bit size +0xA, capacity +8, grow-by +0xE) when full, then
/// `SetAt` at the old size with the slot's address.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(VIEWER_STRINGS_GROW, &args![strings, step + size]);
    }
    e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a4c780
/// `NiLookAtInterpolator::GetViewerStrings` (Xbox PDB): `NiInterpolator::GetViewerStrings`,
/// the class name (`011f3f90`) and `"m_pkLookAt"` with the look-at object (held in the
/// argument's own stack word), the transform's strings (`NiQuatTransform::GetViewerStrings`)
/// and each interpolator's (slot `0x60`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_INTERPOLATOR_GET_VIEWER_STRINGS, &args![this, strings]);
    let object = this.addr();
    let strings = strings.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings);
        let class_name = e.mem.u32(NI_LOOK_AT_INTERPOLATOR_RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let look_at = e.mem.u32(object.wrapping_add(LOOK_AT));
        let text = e
            .call(NI_GET_VIEWER_STRING_POINTER, &args![TEXT_LOOK_AT, look_at])
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
    });
    e.call(
        QUAT_TRANSFORM_GET_VIEWER_STRINGS,
        &args![object.wrapping_add(TRANSFORM), strings],
    );
    for slot in interpolator_slots(object) {
        let interpolator = e.mem.u32(slot);
        if interpolator != 0 {
            e.vcall(interpolator, SLOT_GET_VIEWER_STRINGS, &args![strings]);
        }
    }
}
