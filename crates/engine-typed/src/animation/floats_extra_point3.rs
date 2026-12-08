//! The floats extra data point3 controller (`NiFloatsExtraDataPoint3Controller`, an Xbox PDB
//! NiAnimation source unit): the interpolator type query, the pose interpolator's creation and
//! synchronisation, the controller ID, the factory, the clone, the destructor, the update, the
//! binary load and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB names, PC offsets): `NiTimeController`'s flags byte
//! +8, `m_fScaledTime` +0x28 and `m_pkTarget` +0x2c, `NiSingleInterpController::m_spInterpolator`
//! +0x34, `NiExtraDataController`'s `m_kExtraDataName` +0x38 and `m_spExtraData` +0x3c, then this
//! class's `m_iFloatsExtraDataIndex` +0x40 and `m_kCtlrID` +0x44; the object is 0x48 bytes.
//!
//! **Floats.** This code runs on both threads: the three values it moves are only loaded and
//! stored through the x87 ([`x87_store32`], [`x87_quiet_bits`]), with no arithmetic of its own, so
//! both control words give the same words. The point3 interpolator's construction and pose, and
//! the time controller's skip test, are the animation family's own, called with `typed_call!`.

use super::{controllers, point3_interp, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The class's `NiRTTI` record and vtable, and its size.
const RTTI: u32 = 0x011f_3fc4;
const VTABLE: u32 = 0x0109_917c;
const OBJECT_SIZE: u32 = 0x48;
/// The fields.
const TIME_FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA_NAME: u32 = 0x38;
const EXTRA_DATA: u32 = 0x3c;
const FLOATS_INDEX: u32 = 0x40;
const CONTROLLER_ID: u32 = 0x44;
/// The empty fixed string's handle (`0109b220`) and `NiPoint3Interpolator::ms_RTTI`
/// (`011f3f70`).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NI_POINT3_INTERPOLATOR_RTTI: u32 = 0x011f_3f70;
/// `NiFloatsExtraData::GetValue` (`00a89020`, the index; a float in ST0) and `SetValue`
/// (`00a89000`, index and float).
const FLOATS_GET_VALUE: u32 = 0x00a8_9020;
const FLOATS_SET_VALUE: u32 = 0x00a8_9000;
/// The animation family's point3 interpolator construction (from a point) and pose, and the time
/// controller's skip test.
/// The class cast (`00653290`: the object when it is of the class, else 0) and the base class's
/// constructor (`00a572a0`), destructor (`00a572d0`), `LoadBinary` (`00a571a0`),
/// `GetViewerStrings` (`00a57420`) and `CopyMembers` (`00c312f0`; the engine map names some after
/// other classes, folded code).
const DYNAMIC_CAST: u32 = 0x0065_3290;
const BASE_CONSTRUCT: u32 = 0x00a5_72a0;
const BASE_DESTRUCT: u32 = 0x00a5_72d0;
const BASE_LOAD_BINARY: u32 = 0x00a5_71a0;
const BASE_GET_VIEWER_STRINGS: u32 = 0x00a5_7420;
const BASE_COPY_MEMBERS: u32 = 0x00c3_12f0;
/// The float a forced controller's scaled time becomes (`01096324`).
const FORCED_TIME: u32 = 0x0109_6324;
/// `00aa13e0` (cdecl, one word): allocates from the Ni allocator; `00aa1070` / `00aa10f0`
/// (cdecl: allocate / free); the sized delete (`00aa1460`); `NiSprintf` (`00a305b0`, cdecl) and
/// its format `"%s[%d]"` (`01099268`); `00a5b690` (cdecl): the fixed-string handle for a C string.
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const FORMAT_NAME_INDEX: u32 = 0x0109_9268;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
/// `InterlockedDecrement` (import slot), and the interpolator's slots `0xb0` (point3 values
/// supported), `0xd4` (always update) and `0x94` (point3 update).
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_IS_POINT3_VALUE_SUPPORTED: u32 = 0xb0;
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_POINT3: u32 = 0x94;
/// `NiStream::m_pkIstr` +0x24c (Xbox PDB name, PC offset) and the binary stream's position (+4)
/// and read function (+8).
const STREAM_INPUT: u32 = 0x24c;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
/// Viewer strings: `NiGetViewerString` (`00a7d330`) and its signed form (`00a7d4d0`), cdecl;
/// the array's resize (`0096ad30`) and `SetAt` (`0096ae90`); the label
/// `"m_iFloatsExtraDataIndex"` (`01099270`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;
const VIEWER_STRINGS_SET_AT: u32 = 0x0096_ae90;
const TEXT_FLOATS_INDEX: u32 = 0x0109_9270;

/// A length as the exe's 32-bit word.
#[allow(clippy::cast_possible_truncation)]
fn word_of_length(length: usize) -> u32 {
    length as u32
}

// Typed from 00a4ead0
/// `NiFloatsExtraDataPoint3Controller::InterpolatorIsCorrectType` (Xbox PDB; `this` and the
/// index word unread): the interpolator's answer to its slot `0xb0` (point3 values supported).
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _unused_0: Ptr,
    interpolator: Ptr,
    _unused_2: u32,
) -> u32 {
    e.vcall(
        interpolator.addr(),
        SLOT_IS_POINT3_VALUE_SUPPORTED,
        &args![],
    )
    .u32()
}

/// The three floats of the extra data at the controller's index (`GetValue` at index, index + 1
/// and index + 2), each stored as a float.
fn floats(e: &mut Engine, this: u32) -> [u32; 3] {
    let data = e.mem.u32(this.wrapping_add(EXTRA_DATA));
    [0u32, 1, 2].map(|k| {
        let index = e.mem.u32(this.wrapping_add(FLOATS_INDEX)).wrapping_add(k);
        x87_store32(e.call(FLOATS_GET_VALUE, &args![data, index]).f64())
    })
}

// Typed from 00a4eb50
/// `NiFloatsExtraDataPoint3Controller::CreatePoseInterpolator` (Xbox PDB; the index word is
/// unread): a new `NiPoint3Interpolator` (0x20 bytes, `00a49650`) posed at the extra data's three
/// floats from the controller's index; 0 when the allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    let point = floats(e, this.addr());
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x20u32)
    );
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00a4_9650,
        point3_interp::construct_with_value(e, Ptr::new(block), point[0], point[1], point[2])
    )
    .addr()
}

/// The inline `NiFixedString::operator=` the controller ID's setters use: the slot takes the
/// handle for `text` (`00a5b690`) unless it already is `text`, and the old handle is uncounted
/// (unless it is the empty string's).
fn set_controller_id(e: &mut Engine, slot: u32, text: u32) {
    let old = e.mem.u32(slot);
    if old == text {
        return;
    }
    let handle = e.call(GET_FIXED_STRING, &args![text]).u32();
    e.mem.set_u32(slot, handle);
    if old != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
    }
}

// Typed from 00a4ebd0
/// Unnamed in the engine map: the controller ID
/// (+0x44), built on first use: while it is the empty string's handle, a non-null handle is first
/// replaced by the one for a null string (`00a5b690(0)`); then, with an extra data name,
/// `"%s[%d]"` of the name and the index (`NiSprintf` into a block of the name's length + 15 bytes
/// from `00aa1070`) becomes the ID and the block is freed. Returns the ID.
pub fn fn_00a4ebd0(e: &mut Engine, this: Ptr) -> u32 {
    let controller = this.addr();
    let slot = controller.wrapping_add(CONTROLLER_ID);
    let current = e.mem.u32(slot);
    if current != e.mem.u32(EMPTY_FIXED_STRING) {
        return current;
    }
    if current != 0 {
        set_controller_id(e, slot, 0);
    }
    let name = e.mem.u32(controller.wrapping_add(EXTRA_DATA_NAME));
    if name != 0 {
        let length = word_of_length(e.mem.cstr(name).len());
        let size = length.wrapping_add(0xf);
        let text = e.call(NI_ALLOC, &args![size]).u32();
        let index = e.mem.u32(controller.wrapping_add(FLOATS_INDEX));
        e.call(
            NI_SPRINTF,
            &args![text, size, FORMAT_NAME_INDEX, name, index],
        );
        set_controller_id(e, slot, text);
        e.call(NI_FREE, &args![text]);
    }
    e.mem.u32(slot)
}

/// The constructor body `CreateObject` and `CreateClone` run on a new block: the base
/// constructor, the vtable, index -1 and the empty string's handle (not counted) as the ID.
fn construct_in(e: &mut Engine, object: u32) {
    e.call(BASE_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(FLOATS_INDEX), u32::MAX);
    let empty = e.mem.u32(EMPTY_FIXED_STRING);
    e.mem.set_u32(object.wrapping_add(CONTROLLER_ID), empty);
}

// Typed from 00a4ec80
/// `NiFloatsExtraDataPoint3Controller::CreateClone` (Xbox PDB): a new controller (0x48 bytes:
/// the base constructor `00a572a0`, the vtable, index -1, the empty string's handle as the ID),
/// the base's `CopyMembers` (`00c312f0`, also for a null clone, as the exe does) and the index.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object != 0 {
        construct_in(e, object);
    }
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
    e.mem.set_u32(object.wrapping_add(FLOATS_INDEX), index);
    object
}

// Typed from 00a4ecd0
/// `NiFloatsExtraDataPoint3Controller::CreateObject` (registered as the
/// `"NiFloatsExtraDataPoint3Controller"` loader at `00a2bde0`; Ghidra has no function here):
/// allocates 0x48 bytes and, when that succeeds, constructs an empty controller in it. Returns
/// it, or 0.
pub fn create_object(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, OBJECT_SIZE)
    );
    if object == 0 {
        return 0;
    }
    construct_in(e, object);
    object
}

// Typed from 00a4ed10
/// `NiFloatsExtraDataPoint3Controller::_scalar_deleting_destructor_` (Xbox PDB): stores the
/// vtable, uncounts the controller ID (unless it is the empty string's), runs the base
/// destructor (`00a572d0`) and, when bit 0 of `flags` is set, the sized delete of 0x48 bytes.
/// Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    let id = e.mem.u32(object.wrapping_add(CONTROLLER_ID));
    if id != e.mem.u32(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![id.wrapping_sub(8)]);
    }
    e.call(BASE_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), OBJECT_SIZE)
        );
    }
    this
}

// Typed from 00a4ed50
/// `NiFloatsExtraDataPoint3Controller::SynchronizePoseInterpolator` (Xbox PDB; the index word is
/// unread): `NiPoint3Interpolator::SetPoseValue` with the extra data's three floats on the
/// interpolator as an `NiPoint3Interpolator` (`00653290`), or on a null one when `interpolator`
/// is null.
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: u32, _unused_2: u32) {
    let target = if interpolator == 0 {
        0
    } else {
        e.call(
            DYNAMIC_CAST,
            &args![interpolator, NI_POINT3_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let point = floats(e, this.addr());
    typed_call!(
        FAMILY,
        0x00a4_94b0,
        point3_interp::set_pose_value(e, Ptr::new(target), point[0], point[1], point[2])
    );
}

// Typed from 00a4edd0
/// `NiFloatsExtraDataPoint3Controller::Update` (Xbox PDB): a forced controller (flag bit 5 of
/// the byte at +8) sets its scaled time to the float at `01096324`; otherwise, when
/// `DontDoUpdate` (with the update's time) says so, it stops unless the interpolator's slot
/// `0xd4` answers true. The interpolator's point3 update (slot `0x94`: scaled time, target, out
/// point) gives three floats that, with extra data, become its values at the index, index + 1
/// and index + 2 (`SetValue`).
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(TIME_FLAGS)) >> 5) & 1 != 0 {
        let forced = x87_quiet_bits(e.mem.u32(FORCED_TIME));
        e.mem.set_u32(object.wrapping_add(SCALED_TIME), forced);
    } else {
        let time = x87_quiet_bits(e.mem.u32(update.addr()));
        if typed_call!(
            FAMILY,
            0x00a3_6250,
            controllers::dont_do_update(e, this, f32::from_bits(time))
        ) {
            let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
            if interpolator == 0 {
                return;
            }
            if !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &args![]).bool() {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(0xc, |e, point| {
        let point = point.addr();
        let time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if !e
            .vcall(
                interpolator,
                SLOT_UPDATE_POINT3,
                &args![time, target, point],
            )
            .bool()
        {
            return;
        }
        let data = e.mem.u32(object.wrapping_add(EXTRA_DATA));
        if data == 0 {
            return;
        }
        for k in 0..3u32 {
            let value = x87_quiet_bits(e.mem.u32(point.wrapping_add(4 * k)));
            let index = e.mem.u32(object.wrapping_add(FLOATS_INDEX)).wrapping_add(k);
            e.call(FLOATS_SET_VALUE, &args![data, index, value]);
        }
    });
}

// Typed from 00a4ee90
/// `NiFloatsExtraDataPoint3Controller::LoadBinary` (Xbox PDB): the base's `LoadBinary`
/// (`00a571a0`), then the index (4 bytes; the argument's own stack word is the component size
/// word).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let stream = stream.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
        let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
        e.mem.set_u32(slot, 4);
        let index = this.addr().wrapping_add(FLOATS_INDEX);
        let bytes = e.call(read, &args![input, index, 4u32, slot, 1u32]).u32();
        let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
        e.mem.set_u32(
            input.wrapping_add(BINARY_STREAM_POSITION),
            position.wrapping_add(bytes),
        );
    });
}

/// The viewer-string array append the compiler inlined with the string in the stack word
/// `slot`: grows the array (16-bit size +0xA, capacity +8, grow-by +0xE) when full, then
/// `SetAt` at the old size with the slot's address.
fn add_viewer_string(e: &mut Engine, strings: u32, slot: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, step.wrapping_add(size)],
        );
    }
    e.call(VIEWER_STRINGS_SET_AT, &args![strings, size, slot]);
}

// Typed from 00a4eed0
/// `NiFloatsExtraDataPoint3Controller::GetViewerStrings` (Xbox PDB): the base's
/// `GetViewerStrings` (`00a57420`), then the class name (`011f3fc4`) and
/// `"m_iFloatsExtraDataIndex"` with the index (`00a7d4d0`), each held in the argument's own
/// stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let strings = strings.addr();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, strings);
        let class_name = e.mem.u32(RTTI);
        let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
        let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
        let text = e
            .call(NI_GET_VIEWER_STRING_INT, &args![TEXT_FLOATS_INDEX, index])
            .u32();
        e.mem.set_u32(slot, text);
        add_viewer_string(e, strings, slot);
    });
}
