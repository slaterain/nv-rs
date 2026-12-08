//! `NiColorExtraDataController`: the blend and pose interpolators it makes, its factory, clone and
//! destructor, the link that wraps an old file's colour data, the pose synchronization, the
//! per-frame `Update` and the viewer strings.
//!
//! Fields as the code reads them (Xbox PDB): `NiTimeController`'s flags (`u16` +8), scaled time
//! (+0x28) and target (+0x2c); `NiSingleInterpController`'s interpolator (+0x34);
//! `NiExtraDataController`'s extra data (+0x3c), a `NiColorExtraData` whose colour is at +0xc
//! (four floats). The class's vtable is `0109947c` and an object is 0x40 bytes.
//!
//! The family runs on main and on the AI threads. No arithmetic is done here: floats are only
//! copied through the x87 (`FLD`/`FSTP dword`), so a signalling NaN is quieted and both threads'
//! control words give the same bits.

use super::{
    color_blend, color_interp, controllers, extra_data_controller, floats_extra_controller, FAMILY,
};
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
/// `NiColorExtraData`'s colour.
const EXTRA_DATA_COLOR: u32 = 0xc;
/// The class's size and vtable.
const SIZE: u32 = 0x40;
const VTABLE: u32 = 0x0109_947c;
/// The class's `NiRTTI` record (`011f3fdc`, its first word the class name).
const RTTI: u32 = 0x011f_3fdc;
/// The float the scaled time is set to when flag 0x20 is set (`01096324`).
const SCALED_TIME_RESET: u32 = 0x0109_6324;
/// `NiStream::m_uiNifFileVersion` (Xbox PDB) +0xD8; files before 10.1.0.104
/// (`0x0a010068`) link colour data instead of an interpolator.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_10_1_0_104: u32 = 0x0a01_0068;

/// `LinkObject`'s base (`00a57630`, `thiscall`) and `NiStream::GetObjectFromLinkID`
/// (`00a63430`, `thiscall` on the stream).
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `00653290` (`thiscall` on an object, `RET 4`: an `NiRTTI` record): the object when it is of that
/// class (or derived), else 0; `NiColorInterpolator::ms_RTTI` (`011f3730`).
const OBJECT_CAST: u32 = 0x0065_3290;
const NI_COLOR_INTERPOLATOR_RTTI: u32 = 0x011f_3730;
/// `NiColorExtraData::SetValue` (`00a893b0`; `thiscall`: a colour by value, four words).
const COLOR_EXTRA_DATA_SET_VALUE: u32 = 0x00a8_93b0;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`00a7d330`, `cdecl`: the class name) and the viewer-string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// Virtual slots (Xbox PDB names): `NiRefObject::DeleteThis` +0x04, the interpolator's
/// `IsColorAValueSupported` +0xB4, `Collapse` +0xBC, `AlwaysUpdate` +0xD4 and colour `Update`
/// +0x90 (`(time, target, &colour)`).
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_IS_COLOR_VALUE_SUPPORTED: u32 = 0xb4;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_COLOR: u32 = 0x90;

/// The four words of the extra data's colour.
fn extra_data_color(e: &mut Engine, this: u32) -> [u32; 4] {
    let extra = e.mem.u32(this.wrapping_add(EXTRA_DATA));
    let color = extra.wrapping_add(EXTRA_DATA_COLOR);
    [0u32, 4, 8, 12].map(|offset| e.mem.u32(color.wrapping_add(offset)))
}

// Typed from 00a4fa70
/// `NiColorExtraDataController::CreateBlendInterpolator` (Xbox PDB; `thiscall`, five words,
/// `RET 0x14`; the first and third are not read): a 0x44-byte `NiBlendColorInterpolator` built
/// from `(flag, threshold, count)` (the threshold copied through the x87); 0 when the allocation
/// fails.
pub fn create_blend_interpolator(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    flag: u32,
    _unused_3: u32,
    threshold: u32,
    count: u32,
) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x44u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00a5_5f80,
        color_blend::construct(
            e,
            Ptr::new(block),
            flag,
            f32::from_bits(x87_quiet_bits(threshold)),
            count
        )
    )
}

// Typed from 00a4faa0
/// `NiColorExtraDataController::InterpolatorIsCorrectType` (Xbox PDB; `RET 8`: interpolator,
/// index; `this` and the index are not read): the interpolator's `IsColorAValueSupported`
/// (slot +0xB4).
pub fn interpolator_is_correct_type(
    e: &mut Engine,
    _this: Ptr,
    interpolator: Ptr,
    _unused_2: u32,
) -> bool {
    e.vcall(interpolator.addr(), SLOT_IS_COLOR_VALUE_SUPPORTED, &args![])
        .bool()
}

// Typed from 00a4fac0
/// `NiColorExtraDataController::CreateObject` (by its body; `cdecl`, no words): allocates 0x40
/// bytes and, when that succeeds, runs `NiExtraDataController`'s constructor and stores the
/// vtable. Returns the object, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00a5_72a0,
        extra_data_controller::constructor(e, Ptr::new(block))
    );
    e.mem.set_u32(block, VTABLE);
    Ptr::new(block)
}

// Typed from 00a4fb10
/// `NiColorExtraDataController::_scalar_deleting_destructor_` (Xbox PDB; `thiscall`, one word:
/// flags): runs the destructor body at `00a572d0`, then the sized delete (`00aa1460`,
/// `(this, size)`) of 0x40 bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00a5_72d0,
        extra_data_controller::destructor(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a4fb30
/// `NiColorExtraDataController::CreatePoseInterpolator` (Xbox PDB; `RET 4`; the index word is not
/// read): allocates 0x24 bytes and constructs an `NiColorInterpolator` holding the extra data's
/// colour (`00a3bd80`, the four words by value). Answers the constructor's result, 0 when the
/// allocation fails.
pub fn create_pose_interpolator(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x24u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    let [red, green, blue, alpha] = extra_data_color(e, this.addr());
    typed_call!(
        FAMILY,
        0x00a3_bd80,
        color_interp::construct_with_color(e, Ptr::new(block), red, green, blue, alpha)
    )
}

// Typed from 00a4fb80
/// `NiColorExtraDataController::CreateClone` (Xbox PDB; `RET 4`: cloning process): a new
/// 0x40-byte controller (`NiExtraDataController`'s constructor, then this class's vtable), filled
/// by the member copy (`00c312f0`; also called with a null clone when the allocation fails).
/// Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        typed_call!(
            FAMILY,
            0x00c3_12f0,
            floats_extra_controller::copy_members(e, this, Ptr::new(0), cloning)
        );
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00a5_72a0,
        extra_data_controller::constructor(e, Ptr::new(block))
    );
    e.mem.set_u32(block, VTABLE);
    typed_call!(
        FAMILY,
        0x00c3_12f0,
        floats_extra_controller::copy_members(e, this, Ptr::new(block), cloning)
    );
    Ptr::new(block)
}

// Typed from 00a4fc00
/// `NiColorExtraDataController::LinkObject` (Xbox PDB; `thiscall(this, stream)`): the base
/// `LinkObject` (`00a57630`); for files before 10.1.0.104 the linked colour data
/// (`NiStream::GetObjectFromLinkID`) gets a 0x24-byte `NiColorInterpolator` (`00a3bd10`; 0 when
/// the allocation fails), which becomes the interpolator (counted, the old one released), and its
/// `Collapse` (slot +0xBC) runs.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) >= VERSION_10_1_0_104 {
        return;
    }
    let object = this.addr();
    let data = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x24u32)
    );
    let interpolator = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00a3_bd10,
            color_interp::construct(e, Ptr::new(block), Ptr::new(data))
        )
        .addr()
    };
    let old = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if old != interpolator {
        if old != 0
            && e.call(INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
                .u32()
                == 0
        {
            e.vcall(old, SLOT_DELETE_THIS, &args![]);
        }
        e.mem
            .set_u32(object.wrapping_add(INTERPOLATOR), interpolator);
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
        }
    }
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
}

// Typed from 00a4fc90
/// `NiColorExtraDataController::SynchronizePoseInterpolator` (Xbox PDB; `RET 8`: interpolator,
/// index; the index word is not read): the interpolator cast to `NiColorInterpolator`
/// (`00653290`; a null interpolator gives 0 without the call) gets the extra data's colour
/// through `00a3bc60` (the four words by value; called on the cast result even when it is 0).
pub fn synchronize_pose_interpolator(e: &mut Engine, this: Ptr, interpolator: Ptr, _unused_2: u32) {
    let cast = if interpolator.addr() == 0 {
        0
    } else {
        e.call(
            OBJECT_CAST,
            &args![interpolator, NI_COLOR_INTERPOLATOR_RTTI],
        )
        .u32()
    };
    let [red, green, blue, alpha] = extra_data_color(e, this.addr());
    typed_call!(
        FAMILY,
        0x00a3_bc60,
        color_interp::set_pose_color(e, Ptr::new(cast), red, green, blue, alpha)
    );
}

// Typed from 00a4fce0
/// `NiColorExtraDataController::Update` (Xbox PDB; `RET 4`: the update data, whose first word is
/// the time). With flag 0x20 of the flags byte the scaled time becomes the float at `01096324`;
/// otherwise `NiTimeController::DontDoUpdate` decides, and when it says skip the update still
/// runs if the interpolator's `AlwaysUpdate` (slot +0xD4) answers true. With an interpolator, a
/// stack colour set to four zeros (`FLDZ`) goes to its colour `Update` (slot +0x90: scaled time,
/// target, address of the colour); on success, with extra data, `NiColorExtraData::SetValue`
/// takes the colour (four words by value).
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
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
    e.with_stack(16, |e, color| {
        let color = color.addr();
        for offset in [0u32, 4, 8, 12] {
            e.mem.set_u32(color.wrapping_add(offset), 0);
        }
        let target = e.mem.u32(object.wrapping_add(TARGET));
        let scaled_time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        if !e
            .vcall(
                interpolator,
                SLOT_UPDATE_COLOR,
                &args![scaled_time, target, color],
            )
            .bool()
        {
            return;
        }
        let extra = e.mem.u32(object.wrapping_add(EXTRA_DATA));
        if extra == 0 {
            return;
        }
        let [red, green, blue, alpha] =
            [0u32, 4, 8, 12].map(|offset| e.mem.u32(color.wrapping_add(offset)));
        e.call(
            COLOR_EXTRA_DATA_SET_VALUE,
            &args![extra, red, green, blue, alpha],
        );
    });
}

// Typed from 00a4fd90
/// `NiColorExtraDataController::GetViewerStrings` (Xbox PDB; `thiscall(this, strings)`):
/// `NiExtraDataController::GetViewerStrings`, then the class name (the `NiRTTI` record's first
/// word through `NiGetViewerString`), appended (the array grown by its step when full) through the
/// argument's own stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings = strings.addr();
    typed_call!(
        FAMILY,
        0x00a5_7420,
        extra_data_controller::get_viewer_strings(e, this, Ptr::new(strings))
    );
    let name = e.mem.u32(RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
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
