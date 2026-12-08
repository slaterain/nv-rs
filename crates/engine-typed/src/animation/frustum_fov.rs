//! `BSFrustumFOVController`: a camera's field of view controller.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_load64, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, Engine};

/// `NiSingleInterpController::m_spInterpolator` (Xbox PDB; PC offset) and the controller's
/// `NiTimeController` fields: the flags byte (+8, bit 5 forces the update), the scaled time
/// (+0x28) and the target (+0x2c).
const INTERPOLATOR: u32 = 0x34;
const FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
/// `NiStream::m_uiNifFileVersion` (+0xd8) and the first version whose controllers link their
/// interpolator (older ones link float data).
const STREAM_VERSION: u32 = 0xd8;
const VERSION_WITH_INTERPOLATOR: u32 = 0x0a01_0068;
/// The size the link allocates for the interpolator it makes, and the controller's size.
const FLOAT_INTERPOLATOR_SIZE: u32 = 0x18;
const CONTROLLER_SIZE: u32 = 0x38;
/// The target camera's field of view (+0xe0) and its frustum (+0xdc, seven words: left, right,
/// top, bottom, near, far and the orthographic flag).
const CAMERA_FOV: u32 = 0xe0;
const CAMERA_FRUSTUM: u32 = 0xdc;
/// `NiCamera::ms_RTTI`.
const NI_CAMERA_RTTI: u32 = 0x011f_4a18;
/// The scaled time a forced update uses (a float in `.rdata`), and the two `double` factors the
/// field of view is scaled by for the frustum's top and bottom.
const FORCED_UPDATE_TIME: u32 = 0x0109_6324;
const TOP_FACTOR: u32 = 0x0101_de30;
const BOTTOM_FACTOR: u32 = 0x0109_7800;
/// The class's vtable and the functions it runs: `NiCamera::SetViewFrustum` (the culling
/// family, by address), the CRT arctangent (`00ec9050`), the base link,
/// `NiStream::GetObjectFromLinkID`, the `NiFloatInterpolator` constructor, the destructor body,
/// the allocator and the sized delete.
const VTABLE: u32 = 0x0109_780c;
const SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
const CRT_ATAN: u32 = 0x00ec_9050;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const FLOAT_INTERPOLATOR_CONSTRUCT: u32 = 0x00a3_c340;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots) and `NiRefObject::DeleteThis`
/// (virtual slot 1).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const SLOT_DELETE_THIS: u32 = 0x04;
/// The interpolator's virtual slots `Update` uses: `AlwaysUpdate` +0xd4 and the float `Update`
/// +0x9c (`(time, target, &value)`).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;
/// The interpolator's `Collapse` slot the link runs on one it made.
const SLOT_INTERPOLATOR_COLLAPSE: u32 = 0xbc;
/// `NiFloatInterpController`'s constructor body and member copy, and its `GetViewerStrings`
/// with `NiGetViewerString`.
const FLOAT_INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a5_7640;
const COPY_MEMBERS: u32 = 0x00a5_7620;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_76c0;
const VIEWER_STRING: u32 = 0x00a7_d330;
/// `NiTArray`'s size slot and element setter, which append a viewer string.
const STRINGS_SET_SIZE: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it reaches
/// zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

// Typed from 00a42cd0
/// `BSFrustumFOVController::GetTargetFloatValue` (Xbox PDB): the target's field of view (+0xE0)
/// through the CRT arctangent, rounded to a float, doubled and stored to `value`.
pub fn get_target_float_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let fov = x87_load32(e.mem.u32(target.wrapping_add(CAMERA_FOV)));
    let angle = e.call(CRT_ATAN, &args![fov]).f64();
    let angle = x87_load32(x87_store32(angle));
    e.mem
        .set_u32(value.addr(), x87_store32(x87_add(angle, angle)));
}

/// Whether `target`'s class is, or derives from, the class of `rtti`: its `GetRTTI` (vtable +8)
/// and then each base (`NiRTTI` +4) compared; false for a null target or chain end.
fn is_kind_of(e: &mut Engine, target: u32, rtti: u32) -> bool {
    if target == 0 {
        return false;
    }
    let mut class = e.vcall(target, 8, &args![]).u32();
    while class != 0 {
        if class == rtti {
            return true;
        }
        class = e.mem.u32(class.wrapping_add(4));
    }
    false
}

// Typed from 00a42d90
/// `BSFrustumFOVController::InterpTargetIsCorrectType` (`thiscall`, one stack word): whether the
/// target is an `NiCamera` (its RTTI chain reaches `NiCamera::ms_RTTI`); `this` is not read.
pub fn interp_target_is_correct_type(e: &mut Engine, _this: Ptr, target: Ptr) -> bool {
    is_kind_of(e, target.addr(), NI_CAMERA_RTTI)
}

// Typed from 00a42d00
/// An unnamed `LinkObject` (the frustum field-of-view controller unit): the base link, then, in files
/// older than version `0x0a010068`, the linked float data wrapped in a new 0x18-byte
/// `NiFloatInterpolator` (null when the allocation fails) that becomes the interpolator
/// (counted; the old one released), and its `Collapse` slot runs.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= VERSION_WITH_INTERPOLATOR {
        return;
    }
    let data = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, FLOAT_INTERPOLATOR_SIZE)
    );
    let interpolator = if block == 0 {
        0
    } else {
        e.call(FLOAT_INTERPOLATOR_CONSTRUCT, &args![block, data])
            .u32()
    };
    let slot = this.addr().wrapping_add(INTERPOLATOR);
    let old = e.mem.u32(slot);
    if old != interpolator {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(slot, interpolator);
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
        }
    }
    let interpolator = e.mem.u32(slot);
    e.vcall(interpolator, SLOT_INTERPOLATOR_COLLAPSE, &args![]);
}

// Typed from 00a42dc0
/// `BSFrustumFOVController::Update` (`thiscall (NiUpdateData&)`): a forced update (flags bit 5)
/// sets the scaled time to the float at `01096324`; otherwise `DontDoUpdate` runs on the data's
/// time and, when it says to skip, the update only goes on when there is an interpolator whose
/// `AlwaysUpdate` (vtable +0xD4) says so. Then the interpolator's float `Update` (vtable +0x9C,
/// the scaled time, the target and the argument's own stack word as the value); on success the
/// target camera's frustum is copied and set (`SetViewFrustum`) with left `-v`, right `v`, top
/// `v` times the `double` at `0101de30` and bottom `v` times the one at `01097800`.
pub fn update(e: &mut Engine, this: Ptr, data: Ptr) {
    use super::FAMILY;
    let at = this.addr();
    if (e.mem.u8(at.wrapping_add(FLAGS)) >> 5) & 1 != 0 {
        let forced = x87_quiet_bits(e.mem.u32(FORCED_UPDATE_TIME));
        e.mem.set_u32(at.wrapping_add(SCALED_TIME), forced);
    } else {
        let time = x87_quiet_bits(e.mem.u32(data.addr()));
        if engine_core::typed_call!(
            FAMILY,
            0x00a3_6250,
            super::controllers::dont_do_update(e, this, f32::from_bits(time))
        ) {
            let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &args![]).bool() {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(at.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    e.with_stack(0x20, |e, frame| {
        let frustum = frame.addr();
        let slot = frustum + 0x1c;
        e.mem.set_u32(slot, data.addr());
        let time = x87_quiet_bits(e.mem.u32(at.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(at.wrapping_add(TARGET));
        if !e
            .vcall(interpolator, SLOT_UPDATE_FLOAT, &args![time, target, slot])
            .bool()
        {
            return;
        }
        let camera = e.mem.u32(at.wrapping_add(TARGET));
        let value = x87_load32(e.mem.u32(slot));
        for i in 0..7 {
            let word = e.mem.u32(camera.wrapping_add(CAMERA_FRUSTUM + 4 * i));
            e.mem.set_u32(frustum + 4 * i, word);
        }
        e.mem.set_u32(frustum, x87_store32(-value));
        e.mem.set_u32(frustum + 4, x87_store32(value));
        let top = x87_mul(x87_load64(e.global::<u64>(TOP_FACTOR)), value);
        e.mem.set_u32(frustum + 8, x87_store32(top));
        let bottom = x87_mul(value, f64::from_bits(e.global::<u64>(BOTTOM_FACTOR)));
        e.mem.set_u32(frustum + 0xc, x87_store32(bottom));
        e.call(SET_VIEW_FRUSTUM, &args![camera, frustum]);
    });
}

// Typed from 00a42e90
/// `BSFrustumFOVController::CreateClone`: 0x38 bytes from the Ni allocator; when that succeeds
/// the constructor body and the class's vtable, then the member copy into it; when it fails the
/// copy still runs, into address 0, and 0 is answered.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, CONTROLLER_SIZE)
    );
    if object == 0 {
        e.call(COPY_MEMBERS, &args![this, 0u32, cloning]);
        return Ptr::NULL;
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    e.call(COPY_MEMBERS, &args![this, object, cloning]);
    Ptr::new(object)
}

// Typed from 00a42ee0
/// The class factory: 0x38 bytes from the Ni allocator and, when that succeeds, the constructor
/// body and the class's vtable. Null when the allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, CONTROLLER_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(FLOAT_INTERP_CONTROLLER_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, VTABLE);
    Ptr::new(object)
}

// Typed from 00a42f10
/// `BSFrustumFOVController::GetViewerStrings`: `NiFloatInterpController`'s strings, then the
// class name through the argument's stack word.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(0x011f_3ec8);
    let text = e.call(VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let size = u32::from(e.mem.u16(strings.addr().wrapping_add(0xa)));
        e.mem.set_u32(slot, text);
        if size >= u32::from(e.mem.u16(strings.addr().wrapping_add(8))) {
            let step = u32::from(e.mem.u16(strings.addr().wrapping_add(0xe)));
            e.call(STRINGS_SET_SIZE, &args![strings, step.wrapping_add(size)]);
        }
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00a56a90
/// `BSFrustumFOVController::_scalar_deleting_destructor_` (the body would fit any 0x38-byte
/// single-interpolator controller): releases the interpolator, runs the destructor body, then
/// the sized delete of 0x38 bytes when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), CONTROLLER_SIZE)
        );
    }
    this
}
