//! `NiMaterialColorController` (an Xbox PDB NiAnimation source unit): the controller that drives a
//! material's specular or emissive color from its interpolator. This module covers what
//! [`super::colors::material_color_update`] leaves: the factory, the clone, the destructor, the load
//! and link of a file's object, the color's name, the color it reads, equality, and its viewer
//! strings.
//!
//! The family runs on both kinds of thread, so its float work is done where the exe does it: the
//! only float work here is the x87 load/store of a color channel (`GetTargetPoint3Value`'s copy),
//! which quiets a signalling NaN as an `FLD`/`FSTP` pair does.
//!
//! Fields as the code reads them (Xbox PDB): a time controller's target (+0x2c) and interpolator
//! (+0x34); this class's 16-bit color selector (+0x38, bits 0-2: 0 ambient, 1 diffuse, 2 specular,
//! 3 emissive); a material's specular color (+0x1c) and emissive color (+0x28).
//!
//! Callees already native in this family go through `typed_call!`; every other one goes by
//! address. The interpolator's own virtual calls stay `e.vcall`.

use super::{forwarding, light_color_controller, point3_interp, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// A time controller's fields.
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
/// This class's color selector.
const COLOR_SELECTOR: u32 = 0x38;
/// A material's fields.
const SPECULAR: u32 = 0x1c;
const EMISSIVE: u32 = 0x28;
/// The class's vtable and its size (what the factory allocates and the destructor frees).
const VTABLE: u32 = 0x0109_8a14;
const SIZE: u32 = 0x3c;
/// The class's `NiRTTI` record (its first word is the class name).
const RTTI: u32 = 0x011f_3f88;
/// The color `GetTargetPoint3Value` gives the ambient and diffuse selectors (`011f4998`).
const BLACK_COLOR: u32 = 0x011f_4998;
/// The names of the colors, by selector: `"AMB"`, `"DIFF"`, `"SPEC"`, `"SELF_ILLUM"`.
const NAME_AMBIENT: u32 = 0x0109_8a0c;
const NAME_DIFFUSE: u32 = 0x0109_8a04;
const NAME_SPECULAR: u32 = 0x0109_89fc;
const NAME_EMISSIVE: u32 = 0x0109_89f0;

/// Callees that stay by address: the Ni allocator (`00aa13e0`), the sized delete (`00aa1460`),
/// the `NiTimeController` destructor (`00a6d290`), the base `CopyMembers` (`00a57620`),
/// `LinkObject` (`00a57630`), the stream's link reads (`00a63430`, `00a645b0`), the interlocked
/// increment/decrement imports (`00fdf1c0`, `00fdf1c4`), the parent's `GetViewerStrings`
/// (`00a57d10`), `NiGetViewerString` (`00a7d330`) and the viewer-string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const TIME_CONTROLLER_DESTRUCT: u32 = 0x00a6_d290;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_SKIP_LINK: u32 = 0x00a6_45b0;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_7d10;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// `DeleteThis`'s vtable slot.
const SLOT_DELETE_THIS: u32 = 4;

/// `NiStream`'s file version (+0xd8), input stream (+0x24c) and the 16-bit word old files take the
/// flags from (+0x286); the binary stream's position (+4) and read function (+8).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OLD_FLAGS: u32 = 0x286;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;

/// Releases a reference to `object` (non-null): `DeleteThis` (vtable +4) when the count at +4
/// drops to zero.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &[]);
    }
}

// Typed from 00a4b790
/// `NiMaterialColorController`'s create function (no Ghidra function; read from the bytes): allocates
/// 0x3C bytes and, when that succeeds, runs the `NiPoint3InterpController` constructor
/// (`00a57c80`), clears the color selector and stores the vtable. Returns the object, or 0.
pub fn create(e: &mut Engine) -> Ptr {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00a5_7c80,
        light_color_controller::fn_00a57c80(e, Ptr::new(object))
    );
    e.mem.set_u16(object.wrapping_add(COLOR_SELECTOR), 0);
    e.mem.set_u32(object, VTABLE);
    Ptr::new(object)
}

// Typed from 00a4b880
/// `NiMaterialColorController::GetViewerStrings` (Xbox PDB; thiscall on `this`, the strings
/// array): runs the parent class's `GetViewerStrings` (`00a57d10`) on it, then appends the class
/// name (the first word of the `NiRTTI` record at `011f3f88`, through `NiGetViewerString`) to the
/// array: when the 16-bit size (+0xA) has reached the capacity (+0x8) the array is grown by the
/// step (+0xE) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(RTTI);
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

// Typed from 00a4b3c0
/// `NiMaterialColorController::GetTargetPoint3Value` (Xbox PDB; thiscall on `this`, the output
/// point): by color selector bits 0-2, the color at `011f4998` for ambient (0) and diffuse (1), the
/// material's specular color (+0x1c) for 2, and for 3 the color the material's pointer at +0x34
/// points to, or its emissive color (+0x28) when that is null; three zero words for the other
/// selectors. Each lane is copied into `value` through the x87 (a signalling NaN stored quiet).
pub fn get_target_point3_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let target = e.mem.u32(this.addr().wrapping_add(TARGET));
    let source = match e.mem.u16(this.addr().wrapping_add(COLOR_SELECTOR)) & 7 {
        0 | 1 => Some(BLACK_COLOR),
        2 => Some(target.wrapping_add(SPECULAR)),
        3 => {
            let pointer = e.mem.u32(target.wrapping_add(INTERPOLATOR));
            Some(if pointer == 0 {
                target.wrapping_add(EMISSIVE)
            } else {
                pointer
            })
        }
        _ => None,
    };
    let lanes = match source {
        Some(source) => [0u32, 4, 8].map(|lane| e.mem.u32(source.wrapping_add(lane))),
        None => [0; 3],
    };
    for (k, bits) in (0u32..).zip(lanes) {
        let at = value.addr().wrapping_add(4 * k);
        e.mem.set_u32(at, x87_quiet_bits(bits));
    }
}

// Typed from 00a4b540
/// `NiMaterialColorController::IsEqual` (Xbox PDB; thiscall on `this`, the other controller): the
/// base's `IsEqual` (`00a57c10`; a false answer is returned as is) and the same color selector bits
/// 0-2.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    let base = typed_call!(
        FAMILY,
        0x00a5_7c10,
        forwarding::ni_bool_interp_controller_is_equal(e, this, other)
    );
    if !base {
        return 0;
    }
    let theirs = e.mem.u8(other.addr().wrapping_add(COLOR_SELECTOR));
    let ours = e.mem.u8(this.addr().wrapping_add(COLOR_SELECTOR));
    u8::from((theirs ^ ours) & 7 == 0)
}

// Typed from 00a4b7c0
/// `NiMaterialColorController::LoadBinary` (Xbox PDB; thiscall on `this`, the stream): the base's
/// `LoadBinary` (`00a57c70`); files before version 0x0A000102 take the flags from bits 5-12 of the
/// stream's word at +0x286, newer ones read them (2 bytes; the argument's own stack word is the
/// byte-count word) and advance the binary stream's position; files before 0x0A010068 then run
/// `00a645b0` on the stream.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7c70,
        forwarding::ni_float_interp_controller_load_binary(e, this, stream)
    );
    let s = stream.addr();
    if e.mem.u32(s.wrapping_add(STREAM_VERSION)) < 0x0a00_0102 {
        let flags = (e.mem.u16(s.wrapping_add(STREAM_OLD_FLAGS)) >> 5) & 0xff;
        e.mem
            .set_u16(this.addr().wrapping_add(COLOR_SELECTOR), flags);
    } else {
        e.with_stack(4, |e, count| {
            let input = e.mem.u32(s.wrapping_add(STREAM_INPUT));
            let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
            e.mem.set_u32(count.addr(), 2);
            let destination = this.addr().wrapping_add(COLOR_SELECTOR);
            let done = e
                .call(read, &args![input, destination, 2u32, count, 1u32])
                .u32();
            let position = e
                .mem
                .u32(input.wrapping_add(BINARY_STREAM_POSITION))
                .wrapping_add(done);
            e.mem
                .set_u32(input.wrapping_add(BINARY_STREAM_POSITION), position);
        });
    }
    if e.mem.u32(s.wrapping_add(STREAM_VERSION)) < 0x0a01_0068 {
        e.call(STREAM_SKIP_LINK, &args![stream]);
    }
}

// Typed from 00a4b4b0
/// `NiMaterialColorController::LinkObject` (Xbox PDB; thiscall on `this`, the stream): the base's
/// `LinkObject` (`00a57630`); for files before version 0x0A010068 makes an `NiPoint3Interpolator`
/// (0x20 bytes, `00a495f0`; null when the allocation fails) on the data of the stream's next link,
/// makes it the interpolator (counted; the old one released) and calls its vtable slot +0xBC.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let t = this.addr();
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_VERSION)) >= 0x0a01_0068 {
        return;
    }
    let data = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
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
    let old = e.mem.u32(t.wrapping_add(INTERPOLATOR));
    if old != interpolator {
        if old != 0 {
            release(e, old);
        }
        e.mem.set_u32(t.wrapping_add(INTERPOLATOR), interpolator);
        if interpolator != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![interpolator.wrapping_add(4)]);
        }
    }
    let current = e.mem.u32(t.wrapping_add(INTERPOLATOR));
    e.vcall(current, 0xbc, &[]);
}

// Typed from 00a4b470
/// `NiMaterialColorController::GetCtlrID` (Xbox PDB; thiscall on `this`): the name of the driven
/// color by selector bits 0-2: `"AMB"`, `"DIFF"`, `"SPEC"`, `"SELF_ILLUM"` (the jump table's four
/// cases), null otherwise.
pub fn get_ctlr_id(e: &mut Engine, this: Ptr) -> u32 {
    match e.mem.u16(this.addr().wrapping_add(COLOR_SELECTOR)) & 7 {
        0 => NAME_AMBIENT,
        1 => NAME_DIFFUSE,
        2 => NAME_SPECULAR,
        3 => NAME_EMISSIVE,
        _ => 0,
    }
}

// Typed from 00a4b740
/// `NiMaterialColorController::CreateClone` (Xbox PDB; thiscall on `this`, the cloning process): a
/// new controller (0x3C bytes; the `NiPoint3InterpController` constructor `00a57c80`, the vtable,
/// selector 0), the base's `CopyMembers` (`00a57620`, also for a null clone, as the exe does) and
/// the selector.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if object != 0 {
        typed_call!(
            FAMILY,
            0x00a5_7c80,
            light_color_controller::fn_00a57c80(e, Ptr::new(object))
        );
        e.mem.set_u32(object, VTABLE);
        e.mem.set_u16(object.wrapping_add(COLOR_SELECTOR), 0);
    }
    e.call(BASE_COPY_MEMBERS, &args![this, object, cloning]);
    let selector = e.mem.u16(this.addr().wrapping_add(COLOR_SELECTOR));
    e.mem.set_u16(object.wrapping_add(COLOR_SELECTOR), selector);
    object
}

// Typed from 00a4b6f0
/// `NiMaterialColorController`'s scalar deleting destructor (Xbox PDB; thiscall on `this`, the
/// flags): stores the vtable, releases the interpolator, runs the `NiTimeController` destructor
/// (`00a6d290`) and frees the 0x3C bytes when bit 0 of `flags` is set. Returns `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    let interpolator = e.mem.u32(this.addr().wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    e.call(TIME_CONTROLLER_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}
