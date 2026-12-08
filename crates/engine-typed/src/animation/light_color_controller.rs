//! `NiLightColorController` (an Xbox PDB NiAnimation source unit): the light
//! color controller drives a light's ambient or diffuse color from its interpolator. This module
//! covers its update (the interpolated color clamped to 0..1 and stored in the light), the channel
//! it names and the color it reads, its RTTI-chain target test, and its cloning, loading, saving,
//! destruction and viewer strings.
//!
//! The family runs on both kinds of thread, so its float work is done at the running thread's
//! precision where the exe rounds. Here the only float work is the x87 load/store of a color
//! channel: the clamp compares (exact at either precision) and the copied word is quieted as an
//! `FLD`/`FSTP` pair quiets it.
//!
//! Fields as the code reads them (Xbox PDB): a time controller's flags byte (+8), scaled time
//! (+0x28), target (+0x2c) and interpolator (+0x34), and this class's 16-bit flags (+0x38, bit 0:
//! the ambient color). The light's ambient (+0xc8) and diffuse (+0xd4) colors, three floats each.
//! Callees already native in this family go through `typed_call!`; every other one goes by
//! address.

use super::{controllers, forwarding, point3_interp, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// A time controller's fields.
const TIME_FLAGS: u32 = 0x08;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// This class's flags (bit 0: the ambient color).
const COLOR_FLAGS: u32 = 0x38;
/// The light's colors as `GetTargetPoint3Value` reads them.
const LIGHT_AMBIENT: u32 = 0xc8;
const LIGHT_DIFFUSE: u32 = 0xd4;
/// The names `"Ambient"` and `"Diffuse"`.
const TEXT_AMBIENT: u32 = 0x0109_8dc4;
const TEXT_DIFFUSE: u32 = 0x0109_8dbc;
/// `NiLight::ms_RTTI` and the color `Update` gives the other channel.
const NI_LIGHT_RTTI: u32 = 0x011f_4a28;
const OTHER_COLOR: u32 = 0x011f_4998;
/// `GetRTTI` (virtual slot `0x08`); an `NiRTTI` record's base-class pointer is at +4.
const SLOT_GET_RTTI: u32 = 0x08;
/// The interpolator's slots `0xd4` (always update), `0x94` (point3 update) and `0xbc`
/// (collapse), and `DeleteThis` (slot 1).
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;
const SLOT_UPDATE_POINT3: u32 = 0x94;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_DELETE_THIS: u32 = 0x04;

/// Callees that stay by address: the parent's `GetViewerStrings` (`00a57d10`),
/// `NiGetViewerString` (`00a7d330`), the viewer-string array's grow (`0096ad30`) and store
/// (`0096ae90`), the `NiPoint3InterpController` constructor (`00a38e00`), the base
/// `RegisterStreamables` (`00a57780`), `LinkObject` (`00a57630`) and `CopyMembers` (`00a57620`),
/// the dynamic cast (`00653290`), the light's color setters (`004bc280`, `004bc2e0`), the
/// stream's link reads (`00a63430`, `00a645b0`), the Ni allocator (`00aa13e0`), the sized delete
/// (`00aa1460`), the `NiTimeController` destructor (`00a6d290`) and the interlocked
/// increment/decrement imports (`00fdf1c0`, `00fdf1c4`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7d10;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const INTERP_CONTROLLER_CONSTRUCT: u32 = 0x00a3_8e00;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a5_7780;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const DYNAMIC_CAST: u32 = 0x0065_3290;
const LIGHT_SET_AMBIENT: u32 = 0x004b_c280;
const LIGHT_SET_DIFFUSE: u32 = 0x004b_c2e0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// The class's `NiRTTI` record's name pointer (`011f3fa8`) and its vtable and size
/// (`01098dd4`, `0x3c` bytes); and the `NiPoint3InterpController` vtable the constructor stores
/// (`0109ad74`).
const CLASS_NAME_POINTER: u32 = 0x011f_3fa8;
const NI_LIGHT_COLOR_CONTROLLER_VTABLE: u32 = 0x0109_8dd4;
const NI_LIGHT_COLOR_CONTROLLER_SIZE: u32 = 0x3c;
const NI_POINT3_INTERP_CONTROLLER_VTABLE: u32 = 0x0109_ad74;

/// The time a forced controller takes (`01096324`).
const FORCED_TIME: u32 = 0x0109_6324;

/// `NiStream::m_uiNifFileVersion` +0xd8, `m_pkIstr` +0x24c and `m_pkOstr` +0x250, the stream's
/// 16-bit word +0x286 old files take the flags from, and the binary stream's position (+4), read
/// (+8) and write (+0xc) functions.
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const STREAM_OLD_FLAGS: u32 = 0x286;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at +4 and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &[]);
    }
}

/// One transfer of `size` bytes in one component through the binary stream at
/// `stream + side` (input or output) with its function at `function`: the word at `slot` is
/// set to `size` and passed as the component size; the position advances by the bytes moved.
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

/// A color channel as the exe's compares clamp it: below 0 gives 0, above 1 gives 1,
/// anything else (NaN included) is kept as loaded, quieted by the x87 load/store.
fn clamp_channel(bits: u32) -> u32 {
    let value = x87_load32(bits);
    if value < 0.0 {
        0.0f32.to_bits()
    } else if value > 1.0 {
        1.0f32.to_bits()
    } else {
        x87_quiet_bits(bits)
    }
}

// Typed from 00a461c0
/// `NiLightColorController::RegisterStreamables` (Xbox PDB name in the engine map; thiscall on
/// `this`, one word): whether the base's `RegisterStreamables` (`00a57780`) succeeded.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00a4b840
/// `NiLightColorController::SaveBinary` (Xbox PDB name in the engine map; thiscall on `this`,
/// one word): the base's `SaveBinary` (`00a57c00`), then the 16-bit flags (2 bytes; the
/// argument's own stack word is the component size word).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7c00,
        forwarding::ni_bool_interp_controller_save_binary(e, this, stream)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), stream.addr());
        let flags = this.addr().wrapping_add(COLOR_FLAGS);
        stream_transfer(
            e,
            stream.addr(),
            STREAM_OUTPUT,
            BINARY_STREAM_WRITE,
            flags,
            2,
            slot.addr(),
        );
    });
}

// Typed from 00a4d150
/// `NiLightColorController::GetTargetPoint3Value` (Xbox PDB; thiscall on `this`, the output
/// point): with a target, its ambient color (+0xc8) when flag bit 0 is set, its diffuse color
/// (+0xd4) otherwise, each of the three words copied into `value` through the x87 (a signalling
/// NaN stored quiet).
pub fn get_target_point3_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    if target == 0 {
        return;
    }
    let color = if e.mem.u8(this.addr().wrapping_add(COLOR_FLAGS)) & 1 != 0 {
        LIGHT_AMBIENT
    } else {
        LIGHT_DIFFUSE
    };
    let source = target.wrapping_add(color);
    let lanes = [0u32, 4, 8].map(|lane| e.mem.u32(source.wrapping_add(lane)));
    for (k, bits) in (0u32..).zip(lanes) {
        let at = value.addr().wrapping_add(4 * k);
        e.mem.set_u32(at, x87_quiet_bits(bits));
    }
}

// Typed from 00a4d1b0
/// `NiLightColorController::GetCtlrID` (Xbox PDB; thiscall on `this`): `"Ambient"` when flag
/// bit 0 is set, `"Diffuse"` otherwise.
pub fn get_ctlr_id(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u8(this.addr().wrapping_add(COLOR_FLAGS)) & 1 != 0 {
        TEXT_AMBIENT
    } else {
        TEXT_DIFFUSE
    }
}

// Typed from 00a4d1d0
/// `NiLightColorController::IsEqual` (Xbox PDB; thiscall on `this`, the other object): the
/// base's `IsEqual` (`00a57c10`; its false is returned as is) and the same flag bit 0.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    let base = typed_call!(
        FAMILY,
        0x00a5_7c10,
        forwarding::ni_bool_interp_controller_is_equal(e, this, other)
    );
    if !base {
        return 0;
    }
    let theirs = e.mem.u8(other.addr().wrapping_add(COLOR_FLAGS));
    let ours = e.mem.u8(this.addr().wrapping_add(COLOR_FLAGS));
    (!theirs ^ ours) & 1
}

// Typed from 00a4d210
/// `NiLightColorController::InterpTargetIsCorrectType` (Xbox PDB; thiscall on `this`, which is
/// unread, the target): whether `target` is non-null and an `NiLight` (its `GetRTTI` or a base
/// is `011f4a28`).
pub fn interp_target_is_correct_type(e: &mut Engine, _unused_0: Ptr, target: Ptr) -> bool {
    if target.addr() == 0 {
        return false;
    }
    let mut record = e.vcall(target.addr(), SLOT_GET_RTTI, &[]).u32();
    while record != 0 {
        if record == NI_LIGHT_RTTI {
            return true;
        }
        record = e.mem.u32(record.wrapping_add(4));
    }
    false
}

// Typed from 00a4d240
/// `NiLightColorController::Update` (Xbox PDB; thiscall on `this`, the update data): a forced
/// controller (flag bit 5 of the byte at +8) sets its scaled time to the float at `01096324`;
/// otherwise, when `DontDoUpdate` (with the update's time) says so, it stops unless the
/// interpolator's slot `0xd4` answers true. The interpolator's point3 update (slot `0x94`:
/// scaled time, target, out color) gives a color whose channels are clamped to 0..1; with a
/// target, the light (`00653290` with `NiLight`'s record) gets it as its ambient color
/// (`004bc280`) and the color at `011f4998` as its diffuse one (`004bc2e0`) when flag bit 0 is
/// set, the other way round otherwise.
pub fn update(e: &mut Engine, this: Ptr, update: Ptr) {
    let object = this.addr();
    if (e.mem.u8(object.wrapping_add(TIME_FLAGS)) >> 5) & 1 != 0 {
        let forced = x87_quiet_bits(e.mem.u32(FORCED_TIME));
        e.mem.set_u32(object.wrapping_add(SCALED_TIME), forced);
    } else {
        let time = f32::from_bits(x87_quiet_bits(e.mem.u32(update.addr())));
        if typed_call!(
            FAMILY,
            0x00a3_6250,
            controllers::dont_do_update(e, this, time)
        ) {
            let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
            if interpolator == 0 || !e.vcall(interpolator, SLOT_ALWAYS_UPDATE, &[]).bool() {
                return;
            }
        }
    }
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if interpolator == 0 {
        return;
    }
    // Frame: the clamped color +0, the interpolated color +0xc.
    e.with_stack(0x18, |e, frame| {
        let clamped = frame.addr();
        let color = clamped.wrapping_add(0xc);
        let time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if !e
            .vcall(
                interpolator,
                SLOT_UPDATE_POINT3,
                &args![time, target, color],
            )
            .bool()
        {
            return;
        }
        for lane in [0u32, 4, 8] {
            let bits = clamp_channel(e.mem.u32(color.wrapping_add(lane)));
            e.mem.set_u32(clamped.wrapping_add(lane), bits);
        }
        let target = e.mem.u32(object.wrapping_add(TARGET));
        if target == 0 {
            return;
        }
        let light = e.call(DYNAMIC_CAST, &args![target, NI_LIGHT_RTTI]).u32();
        if e.mem.u8(object.wrapping_add(COLOR_FLAGS)) & 1 != 0 {
            e.call(LIGHT_SET_AMBIENT, &args![light, clamped]);
            e.call(LIGHT_SET_DIFFUSE, &args![light, OTHER_COLOR]);
        } else {
            e.call(LIGHT_SET_AMBIENT, &args![light, OTHER_COLOR]);
            e.call(LIGHT_SET_DIFFUSE, &args![light, clamped]);
        }
    });
}

// Typed from 00a4d3a0
/// `NiLightColorController::LinkObject` (Xbox PDB; thiscall on `this`, the stream): the base's
/// `LinkObject` (`00a57630`); files before version `0x0a010068` make an
/// `NiPoint3Interpolator` (0x20 bytes, `00a495f0`; null when the allocation fails) on the data
/// of the stream's next link (counted while it is used), make it the interpolator (counted; the
/// old one released) and collapse it (slot `0xbc`).
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    let object = this.addr();
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= 0x0a01_0068 {
        return;
    }
    let data = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    if data != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![data.wrapping_add(4)]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x20u32)
    );
    let interpolator = if block != 0 {
        typed_call!(
            FAMILY,
            0x00a4_95f0,
            point3_interp::construct_with_data(e, Ptr::new(block), data)
        )
        .addr()
    } else {
        0
    };
    let old = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if old != interpolator {
        if old != 0 {
            release(e, old);
        }
        e.mem
            .set_u32(object.wrapping_add(INTERPOLATOR), interpolator);
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
        }
    }
    let current = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    e.vcall(current, SLOT_COLLAPSE, &[]);
    if data != 0 {
        release(e, data);
    }
}

// Typed from 00a4d460
/// `NiLightColorController::_scalar_deleting_destructor_` (Xbox PDB; thiscall on `this`, the
/// flags): stores the vtable, releases the interpolator, runs the `NiTimeController` destructor
/// (`00a6d290`) and frees the 0x3C bytes when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_LIGHT_COLOR_CONTROLLER_VTABLE);
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_LIGHT_COLOR_CONTROLLER_SIZE)
        );
    }
    this
}

// Typed from 00a4d4b0
/// `NiLightColorController::CreateClone` (Xbox PDB; thiscall on `this`, the cloning process): a
/// new controller (0x3C bytes; the `NiPoint3InterpController` constructor `00a57c80`, the
/// vtable, flags 0), the base's `CopyMembers` (`00a57620`, also for a null clone, as the exe
/// does) and the flags.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_LIGHT_COLOR_CONTROLLER_SIZE)
    );
    if object != 0 {
        typed_call!(FAMILY, 0x00a5_7c80, fn_00a57c80(e, Ptr::new(object)));
        e.mem.set_u32(object, NI_LIGHT_COLOR_CONTROLLER_VTABLE);
        e.mem.set_u16(object.wrapping_add(COLOR_FLAGS), 0);
    }
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    let flags = e.mem.u16(this.addr().wrapping_add(COLOR_FLAGS));
    e.mem.set_u16(object.wrapping_add(COLOR_FLAGS), flags);
    object
}

// Typed from 00a4d500
/// `NiLightColorController::CreateObject` (the `"NiLightColorController"` loader's factory,
/// registered at `00a2bde0`): allocates 0x3C bytes and, when that succeeds, runs the
/// `NiPoint3InterpController` constructor (`00a57c80`), clears the flags and stores the vtable.
/// Returns it, or 0.
pub fn create_object(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_LIGHT_COLOR_CONTROLLER_SIZE)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00a5_7c80, fn_00a57c80(e, Ptr::new(object)));
    e.mem.set_u16(object.wrapping_add(COLOR_FLAGS), 0);
    e.mem.set_u32(object, NI_LIGHT_COLOR_CONTROLLER_VTABLE);
    object
}

// Typed from 00a4d530
/// `NiLightColorController::LoadBinary` (Xbox PDB; thiscall on `this`, the stream): the base's
/// `LoadBinary` (`00a57c70`); files before version `0x0a000102` take the flags from bits 5-10
/// of the stream's word at +0x286, newer ones read them (2 bytes; the argument's own stack word
/// is the component size word); files before `0x0a010068` then run `00a645b0` on the stream.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7c70,
        forwarding::ni_float_interp_controller_load_binary(e, this, stream)
    );
    let object = this.addr();
    let stream = stream.addr();
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x0a00_0102 {
        let old = e.mem.u16(stream.wrapping_add(STREAM_OLD_FLAGS));
        e.mem
            .set_u16(object.wrapping_add(COLOR_FLAGS), (old >> 5) & 0x3f);
    } else {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), stream);
            let flags = object.wrapping_add(COLOR_FLAGS);
            stream_transfer(
                e,
                stream,
                STREAM_INPUT,
                BINARY_STREAM_READ,
                flags,
                2,
                slot.addr(),
            );
        });
    }
    if e.mem.u32(stream.wrapping_add(STREAM_VERSION)) < 0x0a01_0068 {
        e.call(STREAM_READ_LINK_ID, &args![stream]);
    }
}

// Typed from 00a4d5a0
/// `NiLightColorController::GetViewerStrings` (Xbox PDB; thiscall on `this`, the strings
/// array): runs the parent's `GetViewerStrings` (`00a57d10`) on it, then appends the class name
/// (the first word of the `NiRTTI` record at `011f3fa8`, through `NiGetViewerString`) to the
/// array: when the 16-bit size (+0xA) has reached the capacity (+0x8) the array is grown by
/// the step (+0xE) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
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

// Typed from 00a57c80
/// The constructor the engine map names `NiLightColorController::CopyMembers` but whose body is
/// the `NiPoint3InterpController` constructor (Xbox PDB): the base constructor (`00a38e00`),
/// then that class's vtable. Returns `this`.
pub fn fn_00a57c80(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(INTERP_CONTROLLER_CONSTRUCT, &args![this]);
    e.mem
        .set_u32(this.addr(), NI_POINT3_INTERP_CONTROLLER_VTABLE);
    this
}
