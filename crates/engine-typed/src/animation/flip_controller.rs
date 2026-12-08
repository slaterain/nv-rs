//! `NiFlipController`: the texture-flip controller of a texturing property. Its update takes the
//! interpolator's float, rounds it to a texture index and hands that texture to the affected map
//! (a plain map, or a shader map for map numbers from 0x400); the texture array's access, growth
//! and copy; the index as an unsigned float; the control-ID string; binary load and save; the
//! constructor, clone and object factories; the destructor and the class RTTI test.
//!
//! Fields as the code reads them (Xbox PDB, the same offsets on PC): `NiTimeController`'s flags
//! (+8), low and high key times (+0x14, +0x18), scaled time (+0x28), target (+0x2c) and
//! interpolator (+0x34); `m_kTextures` (`NiTObjectArray<NiPointer<NiTexture>>` +0x38: vtable,
//! `m_pBase` +0x3c, `m_usMaxSize` +0x40, `m_usSize` +0x42, `m_usESize` +0x44, `m_usGrowBy` +0x46),
//! `m_uiIndex` +0x48, `m_uiAffectedMap` +0x4c and `m_pcCtlrID` +0x50. `NiTexturingProperty`'s maps
//! (+0x20, count `u16` +0x26) and shader maps (+0x2c: entries at +4, count `u16` +0xa).
//!
//! **Floats.** The only arithmetic is the unsigned word-to-float conversion and the texture
//! index's `value + 0.01` truncated to an integer, both done with [`engine_core::x87`] as the
//! exe's code does, so they come out the same under either control word.

use super::{controllers, float_blend, forwarding, FAMILY};
use crate::pathing::low_word;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_fistp64_chop, x87_load32, x87_m32, x87_quiet_bits, x87_store32, X87Ext,
};
use engine_core::{args, typed_call, Engine};

/// `NiFlipController` fields.
const FLAGS: u32 = 0x08;
const LO_KEY_TIME: u32 = 0x14;
const HI_KEY_TIME: u32 = 0x18;
const SCALED_TIME: u32 = 0x28;
const TARGET: u32 = 0x2c;
const INTERPOLATOR: u32 = 0x34;
const TEXTURES: u32 = 0x38;
const TEXTURES_BASE: u32 = 0x3c;
const TEXTURES_MAX_SIZE: u32 = 0x40;
const TEXTURES_SIZE: u32 = 0x42;
const TEXTURES_ESIZE: u32 = 0x44;
const TEXTURES_GROW_BY: u32 = 0x46;
const INDEX: u32 = 0x48;
const AFFECTED_MAP: u32 = 0x4c;
const CONTROLLER_ID: u32 = 0x50;
/// The class's size, vtable (`NiFlipController`, RTTI `.?AVNiFlipController@@`), the two texture
/// array vtables (`NiTArray<NiPointer<NiTexture>>` and `NiTObjectArray<...>`) and the class's and
/// `NiTexturingProperty`'s `NiRTTI` records.
const SIZE: u32 = 0x54;
const VTABLE: u32 = 0x0109_9384;
const TEXTURE_ARRAY_VTABLE: u32 = 0x0103_d3e8;
const TEXTURE_OBJECT_ARRAY_VTABLE: u32 = 0x0103_d3f0;
const TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
/// `4294967296.0f` (`01099378`): added after an `FILD` of a negative word, the unsigned
/// conversion.
const TWO_POW_32: u32 = 0x0109_9378;
/// The `double` `01016408` (`0.01`, as a float widened) added before the texture index is
/// truncated.
const INDEX_ROUNDING: u32 = 0x0101_6408;
/// The float the scaled time is set to when flag 0x20 is set (`01096324`).
const SCALED_TIME_RESET: u32 = 0x0109_6324;
/// `"%d"`.
const FORMAT_DECIMAL: u32 = 0x0102_0764;

/// `00aa13e0` (`cdecl`, one word): allocates from the Ni allocator; `00aa1070` and `00aa10f0`
/// allocate and free through the allocator at `011f6080`; `NiSprintf` (`00a305b0`).
const NI_MALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
/// `005e0ba0` (`cdecl`: count): a pointer array of that many elements; `004b0220` (`cdecl`: the
/// elements): deletes one.
const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;
const POINTER_ARRAY_DELETE: u32 = 0x004b_0220;
/// The texture array's `SetSize` (`0060bef0`; `thiscall` on the array: new size) and `SetAt`
/// (`0060c120`; `thiscall` on the array: index, address of an `NiPointer`).
const TEXTURE_ARRAY_SET_SIZE: u32 = 0x0060_bef0;
const TEXTURE_ARRAY_SET_AT: u32 = 0x0060_c120;
/// Base-class functions this class calls (`thiscall`): the constructor, the member copy
/// (destination, cloning process), `IsEqual`, `RegisterStreamables`, `SaveBinary`, `LinkObject`
/// and the base destructor.
const BASE_CONSTRUCT: u32 = 0x00a5_7640;
const BASE_COPY_MEMBERS: u32 = 0x00a5_7620;
const BASE_IS_EQUAL: u32 = 0x00a5_7c10;
const BASE_REGISTER_STREAMABLES: u32 = 0x00a5_7780;
const BASE_SAVE_BINARY: u32 = 0x00a5_7c00;
const BASE_LINK_OBJECT: u32 = 0x00a5_7630;
const BASE_DESTRUCT: u32 = 0x00a6_d290;
/// `004dc540` (`thiscall` on a texturing-property map, `RET 4`: the texture): the map's texture
/// assignment; `00a463e0` (`thiscall` on an `NiTexturingProperty`, `RET 4`: index): the shader map
/// at that index of the array at +0x2C, or 0.
const MAP_SET_TEXTURE: u32 = 0x004d_c540;
const TEXTURING_PROPERTY_SHADER_MAP: u32 = 0x00a4_63e0;
/// `NiStream::GetObjectFromLinkID` (`00a63430`), `GetNumberOfLinkIDs` (`00a63460`) and
/// `ReadMultipleLinkIDs` (`00a64670`), `thiscall` on the stream with no stack word.
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_GET_NUMBER_OF_LINK_IDS: u32 = 0x00a6_3460;
const STREAM_READ_MULTIPLE_LINK_IDS: u32 = 0x00a6_4670;
/// `00aa3e40` (`thiscall` on the memory manager `011f6238`: size).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `NiObject::NiObject` (`00a5d3a0`), the `NiFloatData` vtable and
/// `NiFloatData::ReplaceAnim` (`00a3cdc0`).
const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_FLOAT_DATA_VTABLE: u32 = 0x0102_dabc;
const FLOAT_DATA_REPLACE_ANIM: u32 = 0x00a3_cdc0;
/// `00a3c340` (`thiscall`: an `NiFloatData*`): the `NiFloatInterpolator` constructor taking float
/// data.
const FLOAT_INTERPOLATOR_CONSTRUCT_WITH_DATA: u32 = 0x00a3_c340;
/// `NiStream::m_uiNifFileVersion` +0xD8; files from 10.1.0.104 (`0x0a010068`) on only read the
/// texture links.
const STREAM_FILE_VERSION: u32 = 0xd8;
const VERSION_10_1_0_104: u32 = 0x0a01_0068;
/// `NiStream::m_pkIstr` +0x24c and `m_pkOstr` +0x250, and the binary stream's position (+4),
/// read (+8) and write (+0xc) functions.
const STREAM_INPUT: u32 = 0x24c;
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
const BINARY_STREAM_WRITE: u32 = 0xc;
/// `InterlockedIncrement` / `InterlockedDecrement` (import slots).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The destructor body, called by the scalar deleting destructor.
const DESTRUCTOR: u32 = 0x00a4_f570;
/// Virtual slots (Xbox PDB names): `NiRefObject::DeleteThis` +0x04, `NiObject::GetRTTI` +0x08,
/// `NiObject::RegisterStreamables` +0x54, `NiStream::SaveLinkID` +0x30, the interpolator's
/// `AlwaysUpdate` +0xD4, its float `Update` +0x9C (`(time, target, &value)`) and `Collapse` +0xBC.
const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_UPDATE_FLOAT: u32 = 0x9c;
const SLOT_COLLAPSE: u32 = 0xbc;
const SLOT_ALWAYS_UPDATE: u32 = 0xd4;

/// The inline `NiPointer` release: `InterlockedDecrement` of the count at `+4` and, when it
/// reaches zero, the object's `DeleteThis`.
fn release(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32()
        == 0
    {
        e.vcall(object, SLOT_DELETE_THIS, &args![]);
    }
}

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

/// `FILD dword` of `word` and, when it is negative, `FADD` of the float 2^32 (the compiler's
/// unsigned-to-float conversion), stored as a float.
fn unsigned_to_float(e: &mut Engine, word: u32) -> u32 {
    let signed = word as i32;
    let mut value = f64::from(signed);
    if signed < 0 {
        value = x87_add(value, x87_m32(e.mem.u32(TWO_POW_32)));
    }
    x87_store32(value)
}

/// The texture at `index` of `m_kTextures` (no bounds check).
fn texture_at(e: &mut Engine, this: u32, index: u32) -> u32 {
    let base = e.mem.u32(this.wrapping_add(TEXTURES_BASE));
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00a4f270
/// `NiFlipController::GetTargetFloatValue` (`thiscall(this, out)`): `m_uiIndex` as an unsigned
/// float into `out`.
pub fn get_target_float_value(e: &mut Engine, this: Ptr, out: Ptr) {
    let index = e.mem.u32(this.addr().wrapping_add(INDEX));
    let value = unsigned_to_float(e, index);
    e.mem.set_u32(out.addr(), value);
}

// Typed from 00a4f290
/// `NiFlipController::IsEqual` (`thiscall(this, other)`): the base `IsEqual` (`00a57c10`) and the
/// same affected map.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !e.call(BASE_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    e.mem.u32(this.addr().wrapping_add(AFFECTED_MAP))
        == e.mem.u32(other.addr().wrapping_add(AFFECTED_MAP))
}

// Typed from 00a4f2c0
/// `NiFlipController::CreateBlendInterpolator` (`thiscall`, five stack words, `RET 0x14`; the
/// first and third are not read): a 0x34-byte `NiBlendFloatInterpolator` built from
/// `(flag, threshold, count)` (the float copied through the x87), with bit 1 of its byte +0xC
/// set. When the allocation fails the bit is still set, at address 0xC, and 0 is returned.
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
        crate::crt::ni_file::allocate(e, 0x34u32)
    );
    let interpolator = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00a4_0520,
            float_blend::construct(
                e,
                Ptr::new(block),
                flag,
                f32::from_bits(x87_quiet_bits(threshold)),
                count
            )
        )
        .addr()
    };
    let flags = e.mem.u8(interpolator.wrapping_add(0xc));
    e.mem.set_u8(interpolator.wrapping_add(0xc), flags | 2);
    Ptr::new(interpolator)
}

// Typed from 00a4f300
/// Unnamed in the engine map (`thiscall`, `RET 4`: index): the texture at `index` of
/// `m_kTextures`, 0 when `index` is not below the array's 16-bit size.
pub fn texture_at_index(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let this = this.addr();
    let size = u32::from(e.mem.u16(this.wrapping_add(TEXTURES_SIZE)));
    if index >= size {
        return 0;
    }
    texture_at(e, this, index)
}

// Typed from 00a4f320
/// `NiFlipController::GetCtlrID` (`thiscall(this) -> char*`): `m_pcCtlrID`, made on the first
/// call: a 15-byte buffer (`00aa1070`), stored, then filled with the affected map in decimal
/// (`NiSprintf(buffer, 15, "%d", map)`).
pub fn get_ctlr_id(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    let id = e.mem.u32(this.wrapping_add(CONTROLLER_ID));
    if id != 0 {
        return id;
    }
    let buffer = e.call(NI_MALLOC, &args![0xfu32]).u32();
    let map = e.mem.u32(this.wrapping_add(AFFECTED_MAP));
    e.mem.set_u32(this.wrapping_add(CONTROLLER_ID), buffer);
    e.call(NI_SPRINTF, &args![buffer, 0xfu32, FORMAT_DECIMAL, map]);
    e.mem.u32(this.wrapping_add(CONTROLLER_ID))
}

// Typed from 00a4f350
/// `NiFlipController::RegisterStreamables` (`thiscall(this, stream) -> bool`): false when the
/// base `RegisterStreamables` (`00a57780`) answers false; otherwise every non-null texture's
/// `RegisterStreamables` (slot +0x54; the count read once) and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(BASE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let this = this.addr();
    let count = u32::from(e.mem.u16(this.wrapping_add(TEXTURES_SIZE)));
    for index in 0..count {
        let texture = texture_at(e, this, index);
        if texture != 0 {
            e.vcall(texture, SLOT_REGISTER_STREAMABLES, &args![stream]);
        }
    }
    true
}

// Typed from 00a4f3a0
/// `NiFlipController::Update` (`thiscall(this, update data)`, `RET 4`; the data's first word is
/// the time). With flag 0x20 of the flags byte the scaled time becomes the float at `01096324`;
/// otherwise `NiTimeController::DontDoUpdate` decides, and when it says skip the update still
/// runs if the interpolator's `AlwaysUpdate` (slot +0xD4) answers true. With an interpolator its
/// float `Update` (slot +0x9C: scaled time, target, address of a stack float) runs; on success
/// the float plus the double 0.01 (`01016408`), truncated (`FISTP qword` under the chop mode, low
/// word), becomes `m_uiIndex`, limited to the texture count minus one (unsigned). Then, with a
/// target (an `NiTexturingProperty`): when the affected map is below the property's map count
/// (16 bits at +0x26) and that map (+0x20 array) is set, the texture at `m_uiIndex` goes to it
/// (`004dc540`); otherwise the affected map minus 0x400 is a shader map index, and when the
/// property has a shader map array (+0x2C) whose 16-bit size (+0xA) is above it and the shader
/// map (`00a463e0`) exists, the texture goes to that map.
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
    let value = e.with_stack(4, |e, value| {
        let scaled_time = x87_quiet_bits(e.mem.u32(object.wrapping_add(SCALED_TIME)));
        let target = e.mem.u32(object.wrapping_add(TARGET));
        let updated = e
            .vcall(
                interpolator,
                SLOT_UPDATE_FLOAT,
                &args![scaled_time, target, value],
            )
            .bool();
        updated.then(|| e.mem.u32(value.addr()))
    });
    let Some(value) = value else {
        return;
    };
    let count = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_SIZE)));
    let rounding = f64::from_bits(e.mem.u64(INDEX_ROUNDING));
    let sum = x87_add(x87_load32(value), rounding);
    let index = low_word(x87_fistp64_chop(X87Ext::from(sum)));
    e.mem.set_u32(object.wrapping_add(INDEX), index);
    if index >= count {
        e.mem
            .set_u32(object.wrapping_add(INDEX), count.wrapping_sub(1));
    }
    let target = e.mem.u32(object.wrapping_add(TARGET));
    if target == 0 {
        return;
    }
    // NiTexturingProperty: the maps' array at +0x20 and its 16-bit count at +0x26 (by this
    // code), the shader maps' array pointer at +0x2C.
    let map_count = u32::from(e.mem.u16(target.wrapping_add(0x26)));
    let affected = e.mem.u32(object.wrapping_add(AFFECTED_MAP));
    if affected < map_count {
        let maps = e.mem.u32(target.wrapping_add(0x20));
        let map = e.mem.u32(maps.wrapping_add(affected.wrapping_mul(4)));
        if map != 0 {
            let index = e.mem.u32(object.wrapping_add(INDEX));
            let texture = texture_at(e, object, index);
            e.call(MAP_SET_TEXTURE, &args![map, texture]);
            return;
        }
    }
    let shader_index = affected.wrapping_add(0xffff_fc00);
    let shader_maps = e.mem.u32(target.wrapping_add(0x2c));
    if shader_maps == 0 {
        return;
    }
    if shader_index >= u32::from(e.mem.u16(shader_maps.wrapping_add(0xa))) {
        return;
    }
    if e.call(TEXTURING_PROPERTY_SHADER_MAP, &args![target, shader_index])
        .u32()
        == 0
    {
        return;
    }
    let index = e.mem.u32(object.wrapping_add(INDEX));
    let texture = texture_at(e, object, index);
    let map = e
        .call(TEXTURING_PROPERTY_SHADER_MAP, &args![target, shader_index])
        .u32();
    e.call(MAP_SET_TEXTURE, &args![map, texture]);
}

// Typed from 00a4f4e0
/// `NiFlipController::SaveBinary` (`thiscall(this, stream)`): the base `SaveBinary` (`00a57c00`),
/// the affected map and the texture count (4 bytes each; the count goes through the argument's
/// own stack word, the component size through a local), then each texture's link ID
/// (`NiStream::SaveLinkID`, slot +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let object = this.addr();
    let stream = stream.addr();
    // The frame: the component size word +0, the argument's own word +4.
    e.with_stack(8, |e, frame| {
        let component_size = frame.addr();
        let count_word = component_size + 4;
        transfer_word(
            e,
            stream,
            STREAM_OUTPUT,
            BINARY_STREAM_WRITE,
            object.wrapping_add(AFFECTED_MAP),
            component_size,
        );
        let count = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_SIZE)));
        e.mem.set_u32(count_word, count);
        transfer_word(
            e,
            stream,
            STREAM_OUTPUT,
            BINARY_STREAM_WRITE,
            count_word,
            component_size,
        );
        let mut index = 0u32;
        while index < e.mem.u32(count_word) {
            let texture = texture_at(e, object, index);
            e.vcall(stream, SLOT_SAVE_LINK_ID, &args![texture]);
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00a4f570
/// `NiFlipController::~NiFlipController` (`thiscall(this)`): the vtable, the controller ID freed
/// (`00aa10f0`) and cleared, the texture array's vtable and its elements deleted (`004b0220`),
/// the interpolator released, then the base destructor (`00a6d290`, a jump).
pub fn destructor(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    let id = e.mem.u32(object.wrapping_add(CONTROLLER_ID));
    e.mem.set_u32(object, VTABLE);
    e.call(NI_FREE, &args![id]);
    e.mem.set_u32(object.wrapping_add(CONTROLLER_ID), 0);
    let base = e.mem.u32(object.wrapping_add(TEXTURES_BASE));
    e.mem
        .set_u32(object.wrapping_add(TEXTURES), TEXTURE_ARRAY_VTABLE);
    e.call(POINTER_ARRAY_DELETE, &args![base]);
    let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
    if interpolator != 0 {
        release(e, interpolator);
    }
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 00a4f5e0
/// `NiFlipController::InterpTargetIsCorrectType` (`thiscall`, `this` is not read): whether
/// `target` is an `NiTexturingProperty`: its `GetRTTI` (slot +0x08) and the base records (+4)
/// walked until `011f49a4`; false for a null target or the end of the chain.
pub fn interp_target_is_correct_type(e: &mut Engine, _this: Ptr, target: Ptr) -> bool {
    if target.addr() == 0 {
        return false;
    }
    let mut rtti = e.vcall(target.addr(), SLOT_GET_RTTI, &args![]).u32();
    while rtti != 0 {
        if rtti == TEXTURING_PROPERTY_RTTI {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

// Typed from 00a4f610
/// `NiFlipController::LoadBinary` (`thiscall(this, stream)`): `NiFloatInterpController::
/// LoadBinary`, then the affected map (4 bytes, the component size in the argument's own stack
/// word). Files from 10.1.0.104 on only read the texture links. Older files hold the start time
/// and the time per texture (4 bytes each) before the links; from those the controller makes its
/// interpolator: an `NiFloatData` (built inline in 0x18 bytes, or 0 when the allocation fails)
/// with, for `n` textures, `n + 1` step keys (type 5, 8 bytes each in an array whose count word
/// precedes it, allocated through the memory manager with the size saturating on overflow): key
/// `i` at the start time plus `i` times the step (each sum stored as a float) holding the float
/// `i`, the last key at the final time holding `n - 1`; `ReplaceAnim` takes them, the start and
/// final times become `m_fLoKeyTime` and `m_fHiKeyTime`. Then an `NiFloatInterpolator` on that
/// data (`00a3c340`, 0 when its allocation fails) becomes the interpolator (counted, the old one
/// released) and its `Collapse` (slot +0xBC) runs. With no textures only the interpolator part
/// runs, on null data.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00a5_7c70,
        forwarding::ni_float_interp_controller_load_binary(e, this, stream)
    );
    let object = this.addr();
    let stream_addr = stream.addr();
    // The frame: the argument's own word +0 (component sizes, then the running time), the start
    // time +4, the step +8.
    e.with_stack(12, |e, frame| {
        let argument_word = frame.addr();
        let start_word = argument_word + 4;
        let step_word = argument_word + 8;
        transfer_word(
            e,
            stream_addr,
            STREAM_INPUT,
            BINARY_STREAM_READ,
            object.wrapping_add(AFFECTED_MAP),
            argument_word,
        );
        if e.mem.u32(stream_addr.wrapping_add(STREAM_FILE_VERSION)) >= VERSION_10_1_0_104 {
            e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]);
            return;
        }
        transfer_word(
            e,
            stream_addr,
            STREAM_INPUT,
            BINARY_STREAM_READ,
            start_word,
            argument_word,
        );
        transfer_word(
            e,
            stream_addr,
            STREAM_INPUT,
            BINARY_STREAM_READ,
            step_word,
            argument_word,
        );
        let count = e.call(STREAM_READ_MULTIPLE_LINK_IDS, &args![stream]).u32();
        let data = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        );
        let data = if data == 0 {
            0
        } else {
            e.call(NI_OBJECT_CONSTRUCT, &args![data]);
            e.mem.set_u32(data, NI_FLOAT_DATA_VTABLE);
            e.mem.set_u32(data.wrapping_add(8), 0);
            e.mem.set_u32(data.wrapping_add(0xc), 0);
            e.mem.set_u32(data.wrapping_add(0x10), 0);
            e.mem.set_u8(data.wrapping_add(0x14), 0);
            data
        };
        if count != 0 {
            let key_count = count.wrapping_add(1);
            // `MUL` by 8 with `SETO`/`NEG`/`OR`, then `+ 4` with `SETC`/`NEG`/`OR`.
            let bytes = key_count.saturating_mul(8);
            let bytes = bytes.saturating_add(4);
            let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32();
            let keys = if block == 0 {
                0
            } else {
                e.mem.set_u32(block, key_count);
                block.wrapping_add(4)
            };
            let start = x87_quiet_bits(e.mem.u32(start_word));
            e.mem.set_u32(argument_word, start);
            let mut index = 0u32;
            while index < count {
                let time = x87_load32(e.mem.u32(argument_word));
                let key = keys.wrapping_add(index.wrapping_mul(8));
                e.mem.set_u32(key, x87_store32(time));
                e.mem.set_u32(argument_word, index);
                let value = unsigned_to_float(e, index);
                e.mem.set_u32(key.wrapping_add(4), value);
                index = index.wrapping_add(1);
                let next = x87_add(time, x87_m32(e.mem.u32(step_word)));
                e.mem.set_u32(argument_word, x87_store32(next));
            }
            let end = x87_quiet_bits(e.mem.u32(argument_word));
            let last = keys.wrapping_add(count.wrapping_mul(8));
            e.mem.set_u32(last, end);
            let value = unsigned_to_float(e, count.wrapping_sub(1));
            e.mem.set_u32(last.wrapping_add(4), value);
            e.call(FLOAT_DATA_REPLACE_ANIM, &args![data, keys, key_count, 5u32]);
            let start = x87_quiet_bits(e.mem.u32(start_word));
            e.mem.set_u32(object.wrapping_add(LO_KEY_TIME), start);
            let end = x87_quiet_bits(e.mem.u32(argument_word));
            e.mem.set_u32(object.wrapping_add(HI_KEY_TIME), end);
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        );
        let interpolator = if block == 0 {
            0
        } else {
            e.call(FLOAT_INTERPOLATOR_CONSTRUCT_WITH_DATA, &args![block, data])
                .u32()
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
        let interpolator = e.mem.u32(object.wrapping_add(INTERPOLATOR));
        e.vcall(interpolator, SLOT_COLLAPSE, &args![]);
    });
}

// Typed from 00a4f820
/// The `NiFlipController` constructor (unnamed in the engine map; by the vtable it stores;
/// `thiscall`, no stack word): the base constructor (`00a57640`), the vtable, an empty texture
/// array (capacity 1, grow-by 1, a one-element pointer array from `005e0ba0`; its vtable first
/// `0103d3e8`, then `0103d3f0`), index, affected map and controller ID 0. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(object, VTABLE);
    e.mem.set_u16(object.wrapping_add(TEXTURES_MAX_SIZE), 1);
    e.mem
        .set_u32(object.wrapping_add(TEXTURES), TEXTURE_ARRAY_VTABLE);
    e.mem.set_u16(object.wrapping_add(TEXTURES_GROW_BY), 1);
    e.mem.set_u16(object.wrapping_add(TEXTURES_SIZE), 0);
    e.mem.set_u16(object.wrapping_add(TEXTURES_ESIZE), 0);
    let base = e.call(POINTER_ARRAY_ALLOCATE, &args![1u32]).u32();
    e.mem.set_u32(object.wrapping_add(TEXTURES_BASE), base);
    e.mem
        .set_u32(object.wrapping_add(TEXTURES), TEXTURE_OBJECT_ARRAY_VTABLE);
    e.mem.set_u32(object.wrapping_add(INDEX), 0);
    e.mem.set_u32(object.wrapping_add(AFFECTED_MAP), 0);
    e.mem.set_u32(object.wrapping_add(CONTROLLER_ID), 0);
    this
}

// Typed from 00a4f880
/// `NiFlipController::_scalar_deleting_destructor_` (`thiscall(this, flags) -> this`): runs the
/// destructor body at `00a4f570`, then the sized delete (`00aa1460`, `(this, size)`) of 0x54
/// bytes when bit 0 of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(DESTRUCTOR, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), SIZE)
        );
    }
    this
}

// Typed from 00a4f8a0
/// Unnamed in the engine map (`thiscall`, `RET 8`: texture, index): stores `texture` at `index`
/// of `m_kTextures`. When `index` is not below the size the array's size becomes `index + 1`
/// (`SetSize`); the texture is held counted in the second argument's own word; when `index` is
/// not below the capacity the size grows by the grow-by step first, then `SetAt(index, &held)`,
/// and the hold is released.
pub fn set_texture_at(e: &mut Engine, this: Ptr, texture: Ptr, index: u32) {
    let object = this.addr();
    let array = object.wrapping_add(TEXTURES);
    let size = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_SIZE)));
    if size <= index {
        e.call(TEXTURE_ARRAY_SET_SIZE, &args![array, index.wrapping_add(1)]);
    }
    let texture = texture.addr();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), texture);
        if texture != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![texture.wrapping_add(4)]);
        }
        let capacity = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_MAX_SIZE)));
        if index >= capacity {
            let grow_by = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_GROW_BY)));
            e.call(
                TEXTURE_ARRAY_SET_SIZE,
                &args![array, grow_by.wrapping_add(index)],
            );
        }
        e.call(TEXTURE_ARRAY_SET_AT, &args![array, index, held]);
        if texture != 0 {
            release(e, texture);
        }
    });
}

// Typed from 00a4f920
/// Unnamed in the engine map (`thiscall`, `RET 8`: destination, cloning process):
/// `NiFlipController`'s member copy. The base copy (`00a57620`), the affected map, then every
/// texture stored into the destination at the same index ([`set_texture_at`]; the size reread
/// after each).
pub fn copy_members(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    e.call(BASE_COPY_MEMBERS, &args![this, destination, cloning]);
    let object = this.addr();
    let map = e.mem.u32(object.wrapping_add(AFFECTED_MAP));
    e.mem
        .set_u32(destination.addr().wrapping_add(AFFECTED_MAP), map);
    let size = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_SIZE)));
    if size == 0 {
        return;
    }
    let mut index = 0u32;
    // The first texture's bounds check (the loop's later ones are skipped).
    let mut texture = if index < size {
        texture_at(e, object, index)
    } else {
        0
    };
    loop {
        e.call(0x00a4_f8a0, &args![destination, texture, index]);
        let size = u32::from(e.mem.u16(object.wrapping_add(TEXTURES_SIZE)));
        index = index.wrapping_add(1);
        if index >= size {
            break;
        }
        texture = texture_at(e, object, index);
    }
}

// Typed from 00a4f970
/// `NiFlipController::CreateObject` (Ghidra has no function here; the loader's factory by its
/// body): allocates 0x54 bytes and, when that succeeds, runs the constructor ([`construct`], a
/// tail jump). Returns the object, or 0.
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    e.call(0x00a4_f820, &args![block]).ptr()
}

// Typed from 00a4f990
/// `NiFlipController::LinkObject` (`thiscall(this, stream)`): the base `LinkObject`
/// (`00a57630`), then, with a target, the texture array sized to the stream's link count
/// (`SetSize`) and each texture taken from the next link (`NiStream::GetObjectFromLinkID`), held
/// counted in a local and stored with `SetAt(index, &held)`, then the hold released.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(BASE_LINK_OBJECT, &args![this, stream]);
    let object = this.addr();
    if e.mem.u32(object.wrapping_add(TARGET)) == 0 {
        return;
    }
    let count = e.call(STREAM_GET_NUMBER_OF_LINK_IDS, &args![stream]).u32();
    let array = object.wrapping_add(TEXTURES);
    e.call(TEXTURE_ARRAY_SET_SIZE, &args![array, count]);
    e.with_stack(4, |e, held| {
        for index in 0..count {
            let texture = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
            e.mem.set_u32(held.addr(), texture);
            if texture != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![texture.wrapping_add(4)]);
            }
            e.call(TEXTURE_ARRAY_SET_AT, &args![array, index, held]);
            if texture != 0 {
                release(e, texture);
            }
        }
    });
}

// Typed from 00a4fa20
/// `NiFlipController::CreateClone` (`thiscall(this, cloning process) -> clone`): a new
/// 0x54-byte controller ([`construct`]), filled by the member copy ([`copy_members`]; also
/// called with a null clone when the allocation fails). Returns the clone, or 0.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, SIZE)
    );
    if block == 0 {
        e.call(0x00a4_f920, &args![this, 0u32, cloning]);
        return Ptr::new(0);
    }
    let clone = e.call(0x00a4_f820, &args![block]).u32();
    e.call(0x00a4_f920, &args![this, clone, cloning]);
    Ptr::new(clone)
}
