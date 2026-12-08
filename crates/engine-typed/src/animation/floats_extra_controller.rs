//! `NiFloatsExtraDataController`: its `CopyMembers` and `IsEqual`, the pose interpolator's
//! creation and synchronization, the clone and object factories, the deleting destructor, the
//! per-frame `Update`, the binary load and save, and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (`u16` +8), scaled time
//! (+0x28) and target (+0x2c); `NiSingleInterpController`'s interpolator (+0x34);
//! `NiExtraDataController`'s extra-data name (`NiFixedString` +0x38) and extra data (+0x3c);
//! this class's floats index (+0x40) and controller ID (`NiFixedString` +0x44). Its vtable is
//! `0109928c` and an object is 0x48 bytes.
//!
//! The family runs on main and on the AI threads. No arithmetic is done here: the extra data's
//! float is handed to an interpolator through an x87 store (`FSTP dword`), and words moved
//! through the x87 are quieted as its loads do.

use super::{controllers, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// A time controller's flags, scaled time and target.
const FLAGS: u32 = 0x8;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
/// The single interpolator controller's interpolator, and the extra data controller's name and
/// data.
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA_NAME: u32 = 0x38;
const EXTRA_DATA: u32 = 0x3c;
/// This class's floats index and controller ID.
const FLOATS_INDEX: u32 = 0x40;
const CONTROLLER_ID: u32 = 0x44;
/// The class's vtable and the size `CreateObject` allocates.
const VTABLE: u32 = 0x0109_928c;
const SIZE: u32 = 0x48;

/// `NiExtraDataController`'s constructor (`00a572a0`) and destructor (`00a572d0`), its `IsEqual`
/// (`00a571e0`) and `GetViewerStrings` (`00a57420`).
const EXTRA_DATA_CONTROLLER_CONSTRUCT: u32 = 0x00a5_72a0;
const EXTRA_DATA_CONTROLLER_DESTRUCT: u32 = 0x00a5_72d0;
const EXTRA_DATA_CONTROLLER_IS_EQUAL: u32 = 0x00a5_71e0;
const EXTRA_DATA_CONTROLLER_GET_VIEWER_STRINGS: u32 = 0x00a5_7420;
/// The base `LoadBinary` (`00a571a0`) and `SaveBinary` (`00a57130`).
const BASE_LOAD_BINARY: u32 = 0x00a5_71a0;
const BASE_SAVE_BINARY: u32 = 0x00a5_7130;
/// `NiFloatsExtraData::GetValue` (`00a89020`, the float in ST0) and `SetValue` (`00a89000`).
const FLOATS_EXTRA_DATA_GET_VALUE: u32 = 0x00a8_9020;
const FLOATS_EXTRA_DATA_SET_VALUE: u32 = 0x00a8_9000;
/// `NiFloatInterpolator`'s constructor (`00a3c390`), `SetPoseValue` (`00a3c500`) and `NiRTTI`
/// record.
const FLOAT_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_c390;
const FLOAT_INTERPOLATOR_SET_POSE_VALUE: u32 = 0x00a3_c500;
const NI_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
/// `00653290` (`thiscall` on an object, `RET 4`: an `NiRTTI` record): the object when it is of
/// that class (or derived), else 0.
const OBJECT_CAST: u32 = 0x0065_3290;
/// The class's `NiRTTI` record (its first word is the class name).
const RTTI: u32 = 0x011f_3fcc;
/// The float the scaled time is set to when flag 0x20 is set (`01096324`).
const SCALED_TIME_RESET: u32 = 0x0109_6324;
/// The interpolator's "update even when the time is unchanged" test (slot +0xd4) and its float
/// `Update` (slot +0x9c: time, target, address of the value).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;
/// `00a645b0` (`thiscall` on the stream): reads one link ID and appends it to the stream's list.
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
/// The stream's file version (+0xd8); files before 10.1.0.104 carry an extra link ID.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_10_1_0_104: u32 = 0x0a01_0068;
/// The stream's input (+0x24c) and output (+0x250) binary streams, and the binary stream's
/// position (+4), read (+8) and write (+0xc) functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// `NiGetViewerString` (`00a7d330`) and `NiGetViewerString_ov7` (`00a7d4d0`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
/// `"m_iFloatsExtraDataIndex"`.
const LABEL_FLOATS_INDEX: u32 = 0x0109_9270;
/// The viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The base class's `CopyMembers` (`00a38ef0`) and the pooled empty `NiFixedString` handle
/// (`0109b220`), never counted.
const BASE_COPY_MEMBERS: u32 = 0x00a3_8ef0;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
/// `InterlockedIncrement` and `InterlockedDecrement` (import slots, one word: the address).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// One 4-byte transfer of `buffer` through the binary stream at `slot` of the `NiStream` and its
/// function at `function`, the component size word at `component_size` set to 4 first; advances
/// the position by the bytes moved.
fn transfer_word(
    e: &mut Engine,
    stream: u32,
    slot: u32,
    function: u32,
    buffer: u32,
    component_size: u32,
) {
    let binary = e.mem.u32(stream.wrapping_add(slot));
    let transfer = e.mem.u32(binary.wrapping_add(function));
    e.mem.set_u32(component_size, 4);
    let bytes = e
        .call(transfer, &args![binary, buffer, 4u32, component_size, 1u32])
        .u32();
    let position = e.mem.u32(binary.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        binary.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// Appends `text` to the viewer-string array at `strings` (grown by its step when full), through
/// a stack word holding it.
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// The constructor `CreateObject` and `CreateClone` inline: `NiExtraDataController`'s
/// constructor, the vtable, index -1 and the controller ID set to the empty string's handle
/// (read, not counted).
fn construct_inline(e: &mut Engine, object: u32) {
    e.call(EXTRA_DATA_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u32(object.wrapping_add(FLOATS_INDEX), u32::MAX);
    let empty = e.global::<u32>(FIXED_STRING_EMPTY);
    e.mem.set_u32(object.wrapping_add(CONTROLLER_ID), empty);
}

// Typed from 00c312f0
/// `NiFloatsExtraDataController::CopyMembers` (Xbox PDB; `thiscall(this, dest, cloning
/// process)`): the base class's `CopyMembers` (`00a38ef0`), then the extra-data name at +0x38
/// assigned to `dest`: when it differs, the new handle is counted unless it is the empty string's,
/// the old one released unless empty, and the new one stored.
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: Ptr) {
    e.call(BASE_COPY_MEMBERS, &args![this, dest, cloning]);
    let name = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA_NAME));
    let slot = dest.addr().wrapping_add(EXTRA_DATA_NAME);
    if e.mem.u32(slot) == name {
        return;
    }
    let empty = e.global::<u32>(FIXED_STRING_EMPTY);
    if name != empty {
        e.call(INTERLOCKED_INCREMENT, &args![name.wrapping_sub(8)]);
    }
    let old = e.mem.u32(slot);
    if old != e.global::<u32>(FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_sub(8)]);
    }
    e.mem.set_u32(slot, name);
}

// Typed from 00a4eb10
/// `NiFloatsExtraDataController::IsEqual` (Xbox PDB; `thiscall(this, other)`): the base class's
/// `IsEqual` (`00a571e0`) and the same floats index (+0x40).
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e
        .call(EXTRA_DATA_CONTROLLER_IS_EQUAL, &args![this, other])
        .bool()
    {
        return false;
    }
    e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX))
        == e.mem.u32(other.addr().wrapping_add(FLOATS_INDEX))
}

// Typed from 00a4ef70
/// `NiFloatsExtraDataController::CreatePoseInterpolator` (Xbox PDB; `thiscall`, `RET 4`; the
/// index word is not read): allocates 0x18 bytes and constructs a `NiFloatInterpolator`
/// (`00a3c390`) holding the extra data's float at the floats index (`NiFloatsExtraData::GetValue`,
/// stored as a float). Answers the constructor's result, 0 when the allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
    let extra = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA));
    let value = e
        .call(FLOATS_EXTRA_DATA_GET_VALUE, &args![extra, index])
        .f64();
    e.call(
        FLOAT_INTERPOLATOR_CONSTRUCT,
        &args![block, x87_store32(value)],
    )
    .ptr()
}

// Typed from 00a4efb0
/// `NiFloatsExtraDataController::CreateClone` (Xbox PDB; `RET 4`: cloning process): a new
/// 0x48-byte controller built as `CreateObject` builds it (0 when the allocation fails), the
/// member copy (`00c312f0`) into it, then the floats index copied (also through a null clone, at
/// address 0x40).
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block != 0 {
        construct_inline(e, block);
    }
    e.call(0x00c3_12f0, &args![this, block, cloning]);
    let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
    e.mem.set_u32(block.wrapping_add(FLOATS_INDEX), index);
    Ptr::new(block)
}

// Typed from 00a4f000
/// `NiFloatsExtraDataController::CreateObject` (Ghidra has no function here; the loader's
/// factory by its body): allocates 0x48 bytes and, when that succeeds, runs
/// `NiExtraDataController`'s constructor, stores the vtable, index -1 and the empty controller
/// ID. Returns the object, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    construct_inline(e, block);
    Ptr::new(block)
}

// Typed from 00a4f040
/// `NiFloatsExtraDataController::_scalar_deleting_destructor_` (Xbox PDB; `thiscall(this,
/// flags)`): the vtable, the controller ID released unless it is the empty string,
/// `NiExtraDataController`'s destructor (`00a572d0`), then the sized delete of 0x48 bytes when
/// bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let object = this.addr();
    e.mem.set_u32(object, VTABLE);
    let id = e.mem.u32(object.wrapping_add(CONTROLLER_ID));
    if id != e.global::<u32>(FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![id.wrapping_sub(8)]);
    }
    e.call(EXTRA_DATA_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a4f080
/// `NiFloatsExtraDataController::SynchronizePoseInterpolator` (Xbox PDB; `RET 8`: interpolator,
/// index; the index word is not read): the interpolator cast to `NiFloatInterpolator`
/// (`00653290`; a null interpolator gives 0 without the call) gets the extra data's float at the
/// floats index (`NiFloatsExtraData::GetValue`, stored as a float) as its pose value
/// (`SetPoseValue`, called on the cast result even when it is 0).
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused: u32) {
    let cast = if interpolator.addr() == 0 {
        0
    } else {
        e.call(
            OBJECT_CAST,
            &args![interpolator, NI_FLOAT_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
    let extra = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA));
    let value = e
        .call(FLOATS_EXTRA_DATA_GET_VALUE, &args![extra, index])
        .f64();
    e.call(
        FLOAT_INTERPOLATOR_SET_POSE_VALUE,
        &args![cast, x87_store32(value)],
    );
}

// Typed from 00a4f0c0
/// `NiFloatsExtraDataController::Update` (Xbox PDB; `RET 4`: the update data, whose first word
/// is the time). With flag 0x20 of the flags byte the scaled time becomes the float at
/// `01096324`; otherwise [`controllers::dont_do_update`] decides, and when it says skip the
/// update still runs if the interpolator's `AlwaysUpdate` (slot +0xd4) answers true. The
/// interpolator's float `Update` (slot +0x9c: scaled time, target, address of the value, which is
/// the argument's own word) then runs; on success, with extra data, `NiFloatsExtraData::SetValue`
/// stores the value at the floats index (x87 copy).
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        let reset = x87_quiet_bits(e.global::<u32>(SCALED_TIME_RESET));
        e.mem.set_u32(object.wrapping_add(SCALED_TIME), reset);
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
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), update.addr());
        let scaled_time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if !e
            .vcall(
                interpolator,
                SLOT_UPDATE_FLOAT,
                &args![scaled_time, target, value],
            )
            .bool()
        {
            return;
        }
        let extra = e.mem.u32(object.wrapping_add(EXTRA_DATA));
        if extra == 0 {
            return;
        }
        let stored = x87_quiet_bits(e.mem.u32(value.addr()));
        let index = e.mem.u32(object.wrapping_add(FLOATS_INDEX));
        e.call(FLOATS_EXTRA_DATA_SET_VALUE, &args![extra, index, stored]);
    });
}

// Typed from 00a4f150
/// `NiFloatsExtraDataController::LoadBinary` (Xbox PDB; `thiscall(this, stream)`): the base
/// `LoadBinary` (`00a571a0`), the floats index (4 bytes, the component size in the argument's own
/// stack word), then, for files before 10.1.0.104, one more link ID (`00a645b0`).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LOAD_BINARY, &args![this, stream]);
    let stream_addr = stream.addr();
    e.with_stack(4, |e, component_size| {
        transfer_word(
            e,
            stream_addr,
            STREAM_INPUT,
            BINARY_STREAM_READ,
            this.addr().wrapping_add(FLOATS_INDEX),
            component_size.addr(),
        );
    });
    if e.mem.u32(stream_addr.wrapping_add(STREAM_FILE_VERSION)) < VERSION_10_1_0_104 {
        e.call(STREAM_READ_LINK_ID, &args![stream]);
    }
}

// Typed from 00a4f1a0
/// `NiFloatsExtraDataController::SaveBinary` (Xbox PDB; `thiscall(this, stream)`): the base
/// `SaveBinary` (`00a57130`), then the floats index (4 bytes, the component size in the
/// argument's own stack word).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, component_size| {
        transfer_word(
            e,
            stream.addr(),
            STREAM_OUTPUT,
            BINARY_STREAM_WRITE,
            this.addr().wrapping_add(FLOATS_INDEX),
            component_size.addr(),
        );
    });
}

// Typed from 00a4f1e0
/// `NiFloatsExtraDataController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`):
/// `NiExtraDataController::GetViewerStrings`, then the class name (the `NiRTTI` record's first
/// word through `NiGetViewerString`) and the floats index
/// (`NiGetViewerString_ov7("m_iFloatsExtraDataIndex", index)`).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    e.call(
        EXTRA_DATA_CONTROLLER_GET_VIEWER_STRINGS,
        &args![this, strings],
    );
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    let index = e.mem.u32(this.addr().wrapping_add(FLOATS_INDEX));
    let text = e
        .call(NI_GET_VIEWER_STRING_INT, &args![LABEL_FLOATS_INDEX, index])
        .u32();
    add_viewer_string(e, strings, text);
}
