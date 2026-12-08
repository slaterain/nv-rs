//! `NiFloatExtraDataController`: the pose interpolator's creation and synchronization, the clone
//! factory, the per-frame `Update` and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (`u16` +8), scaled time
//! (+0x28) and target (+0x2c); `NiSingleInterpController`'s interpolator (+0x34);
//! `NiExtraDataController`'s extra data (+0x3c), a `NiFloatExtraData` whose float value is at
//! +0xc. The class's vtable is `010975fc` and an object is 0x40 bytes.
//!
//! The family runs on main and on the AI threads. No arithmetic is done here: floats are only
//! copied through the x87 (`FLD`/`FSTP dword`), so a signalling NaN is quieted and both threads'
//! control words give the same bits.

use super::{controllers, float_interpolator, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiTimeController`'s flags, scaled time and target.
const FLAGS: u32 = 0x8;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
/// The single interpolator controller's interpolator and the extra data controller's extra data.
const INTERPOLATOR: u32 = 0x34;
const EXTRA_DATA: u32 = 0x3c;
/// `NiFloatExtraData`'s float value.
const EXTRA_DATA_VALUE: u32 = 0xc;
/// The interpolator's virtual slots: "update even when the time is unchanged" (+0xd4) and the
/// float `Update` (+0x9c: time, target, address of the value).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;

/// `NiExtraDataController`'s constructor (`00a572a0`, `thiscall`, no stack word).
const EXTRA_DATA_CONTROLLER_CONSTRUCT: u32 = 0x00a5_72a0;
/// The member copy `CreateClone` runs (`00c312f0`; `thiscall`: source, destination, cloning
/// process).
const COPY_MEMBERS: u32 = 0x00c3_12f0;
/// The `NiFloatExtraDataController` virtual table (`010975fc`) and the size `CreateClone`
/// allocates.
const VTABLE: u32 = 0x0109_75fc;
const SIZE: u32 = 0x40;
/// `00653290` (`thiscall` on an object, `RET 4`: an `NiRTTI` record): the object when it is of
/// that class (or derived), else 0; `NiFloatInterpolator::ms_RTTI` (`011f3738`).
const OBJECT_CAST: u32 = 0x0065_3290;
const NI_FLOAT_INTERPOLATOR_RTTI: u32 = 0x011f_3738;
/// The float the scaled time is set to when flag 0x20 is set (`01096324`).
const SCALED_TIME_RESET: u32 = 0x0109_6324;
/// `NiExtraDataController::GetViewerStrings` (`00a57420`), `NiGetViewerString`
/// (`00a7d330`), the class's `NiRTTI` record (`011f3e6c`, its first word the class name) and the
/// viewer-string array's grow (`0096ad30`) and store (`0096ae90`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7420;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const CLASS_NAME_POINTER: u32 = 0x011f_3e6c;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a41240
/// `NiFloatExtraDataController::CreatePoseInterpolator` (Xbox PDB; `thiscall`, `RET 4`; the index
/// word is not read): allocates 0x18 bytes and constructs a `NiFloatInterpolator` holding the
/// extra data's float at +0xc (loaded through the x87). Answers the constructor's result, 0 when
/// the allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x18u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    let extra = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA));
    let value = f32::from_bits(x87_quiet_bits(
        e.mem.u32(extra.wrapping_add(EXTRA_DATA_VALUE)),
    ));
    typed_call!(
        FAMILY,
        0x00a3_c390,
        float_interpolator::construct(e, Ptr::new(block), value)
    )
}

// Typed from 00a41280
/// `NiFloatExtraDataController::CreateClone` (Xbox PDB; `thiscall`, `RET 4`: cloning process): a
/// new 0x40-byte controller (`NiExtraDataController`'s constructor `00a572a0`, then this class's
/// virtual table `010975fc`), filled by the source's member copy (`00c312f0`; also called with a
/// null clone when the allocation fails). Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        e.call(COPY_MEMBERS, &args![this, 0u32, cloning]);
        return Ptr::new(0);
    }
    e.call(EXTRA_DATA_CONTROLLER_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, VTABLE);
    e.call(COPY_MEMBERS, &args![this, block, cloning]);
    Ptr::new(block)
}

// Typed from 00a412d0
/// `NiFloatExtraDataController::SynchronizePoseInterpolator` (Xbox PDB; `thiscall`, `RET 8`:
/// interpolator, index; the index word is not read): the interpolator cast to
/// `NiFloatInterpolator` (`00653290`; a null interpolator gives 0 without the call) gets the extra
/// data's float at +0xc (loaded through the x87) as its pose value (`SetPoseValue`, called on the
/// cast result even when it is 0).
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
    let extra = e.mem.u32(this.addr().wrapping_add(EXTRA_DATA));
    let value = f32::from_bits(x87_quiet_bits(
        e.mem.u32(extra.wrapping_add(EXTRA_DATA_VALUE)),
    ));
    typed_call!(
        FAMILY,
        0x00a3_c500,
        float_interpolator::set_pose_value(e, Ptr::new(cast), value)
    );
}

// Typed from 00a41300
/// `NiFloatExtraDataController::Update` (Xbox PDB; `thiscall`, `RET 4`: the update data, whose
/// first word is the time). With flag 0x20 of the controller's flags byte the scaled time becomes
/// the float at `01096324`; otherwise [`controllers::dont_do_update`] decides, and when it says
/// skip the update still runs if the interpolator answers true from its virtual slot 0xd4. The
/// interpolator (virtual slot 0x9c: scaled time, target, address of the value) then updates; on
/// success the value is stored into the extra data's float at +0xc (an x87 copy). The value goes
/// into the argument's own word.
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if e.mem.u8(object.wrapping_add(FLAGS)) & 0x20 != 0 {
        let reset = x87_quiet_bits(e.mem.u32(SCALED_TIME_RESET));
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
        e.mem.set_u32(extra.wrapping_add(EXTRA_DATA_VALUE), stored);
    });
}

// Typed from 00a41380
/// `NiFloatExtraDataController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`): runs the
/// parent class's `GetViewerStrings` (`00a57420`) on `strings`, then appends the class name (the
/// first word of the `NiRTTI` record at `011f3e6c`, passed through `NiGetViewerString`) to the
/// viewer-string array: when the 16-bit size (+0xa) has reached the capacity (+0x8) the array is
/// grown by the step (+0xe) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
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
