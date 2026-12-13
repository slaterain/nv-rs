//! `NiPointLight`: equality, RTTI, clone, binary load and save, and viewer strings.

use engine_core::extend::jip_patches;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `NiPointLight::ms_RTTI` (the class's `NiRTTI` record).
const NI_POINT_LIGHT_RTTI: u32 = 0x011f_4a98;

layout! {
    /// `NiPointLight` (Xbox PDB), 0xfc bytes: the fields this unit touches.
    pub struct NiPointLight: 0xfc {
        /// The byte the clone sets to 2.
        0x9d m_ucSeen : u8,
        /// The update counter `UpdateWorldData` bumps.
        0xa8 m_uiUpdateCount: u32,
        /// `m_fAtten0` (Xbox PDB).
        0xf0 m_fAtten0: f32,
        /// `m_fAtten1` (Xbox PDB).
        0xf4 m_fAtten1: f32,
        /// `m_fAtten2` (Xbox PDB).
        0xf8 m_fAtten2: f32,
    }
}

/// `NiLight::LoadBinary` (`00a72080`, thiscall, stream).
const NI_LIGHT_LOAD_BINARY: u32 = 0x00a7_2080;
/// `NiStream`'s input (+0x24C): read function at +8, position at +4.
const STREAM_INPUT: u32 = 0x24c;
/// `NiLight::IsEqual` (Xbox PDB, `thiscall`, the other object).
const NI_LIGHT_IS_EQUAL: u32 = 0x00a7_2160;
/// `00aa13e0` (`cdecl`, one word): allocates a block of that size.
const ALLOCATE: u32 = 0x00aa_13e0;
/// `00a71f60` (`thiscall`, the light unit): the light base constructor.
const NI_LIGHT_CONSTRUCTOR: u32 = 0x00a7_1f60;
/// `00a71ec0` (`thiscall`, (clone, cloning process); unnamed in the engine map): the light
/// base's member copy.
const NI_LIGHT_COPY_MEMBERS: u32 = 0x00a7_1ec0;
/// `NiPointLight`'s vtable (its RTTI names `NiPointLight`).
const NI_POINT_LIGHT_VTABLE: u32 = 0x0109_dd0c;
/// `NiLight::SaveBinary` (Xbox PDB, `thiscall`, stream).
const NI_LIGHT_SAVE_BINARY: u32 = 0x00a7_20f0;
/// `NiStream`'s output file (+0x250): write function at +0xc, position at +4.
const STREAM_OUTPUT: u32 = 0x250;
/// `NiLight::GetViewerStrings` (Xbox PDB, `thiscall`, the string array).
const NI_LIGHT_GET_VIEWER_STRINGS: u32 = 0x00a7_21e0;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word) and its `float` overload
/// `NiGetViewerString_ov9` (`cdecl`, name and the float's bits).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
/// `0096ad30` (`thiscall`, new capacity) and `0096ae90` (`thiscall`, index, pointer to the
/// element): the viewer-string array's set-size and set-at.
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
/// `"m_fAtten0"`, `"m_fAtten1"`, `"m_fAtten2"`.
const NAME_ATTEN0: u32 = 0x0109_de00;
const NAME_ATTEN1: u32 = 0x0109_ddf4;
const NAME_ATTEN2: u32 = 0x0109_dde8;

// Typed from 00a7d730
/// `NiPointLight::IsEqual` (Xbox PDB): `NiLight::IsEqual`, then the three attenuations
/// (+0xF0, +0xF4, +0xF8) compared in turn (`FUCOMPP`, equal only when ordered and equal, so
/// a NaN is never equal).
pub fn is_equal(e: &mut Engine, this: Ptr<NiPointLight>, other: Ptr<NiPointLight>) -> bool {
    if !e.call(NI_LIGHT_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    for offset in [0xf0u32, 0xf4, 0xf8] {
        let mine = f32::from_bits(e.mem.u32(this.addr().wrapping_add(offset)));
        let theirs = f32::from_bits(e.mem.u32(other.addr().wrapping_add(offset)));
        // `FUCOMPP`: unordered (a NaN either side) is not equal; -0.0 equals +0.0.
        if theirs != mine {
            return false;
        }
    }
    true
}

// Typed from 00a7d790
/// `NiPointLight::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_POINT_LIGHT_RTTI)
}

// Typed from 00a7d7c0
/// `NiPointLight::CreateClone` (Xbox PDB): a new point light (0xfc bytes from `00aa13e0`;
/// the light base constructor, the vtable `0109dd0c`, the byte +0x9D set to 2, attenuations
/// 0, 1, 0; null when the allocation fails), given the base's members (`00a71ec0`, called
/// on null too) and this one's three attenuations (`FLD`/`FSTP` copies, written even through
/// a null clone, as the exe does). Answers the clone. JIP's H03 seam sizes the allocation.
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiPointLight>,
    cloning_process: Ptr,
) -> Ptr<NiPointLight> {
    let size = if e.jip_patches() & jip_patches::INSTALLED != 0 {
        e.site(0x00a7_d7c3, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    };
    let block = e.call(ALLOCATE, &args![size]).u32();
    let clone = if block == 0 {
        0
    } else {
        e.call(NI_LIGHT_CONSTRUCTOR, &args![block]);
        e.mem.set_u32(block + 0xf0, 0.0f32.to_bits());
        e.mem.set_u32(block, NI_POINT_LIGHT_VTABLE);
        e.mem.set_u8(block + 0x9d, 2);
        e.mem.set_u32(block + 0xf4, 1.0f32.to_bits());
        e.mem.set_u32(block + 0xf8, 0.0f32.to_bits());
        block
    };
    e.call(NI_LIGHT_COPY_MEMBERS, &args![this, clone, cloning_process]);
    for offset in [0xf0u32, 0xf4, 0xf8] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(offset)));
        e.mem.set_u32(clone.wrapping_add(offset), value);
    }
    Ptr::new(clone)
}

// Typed from 00a7d840
/// `NiPointLight::LoadBinary` (Xbox PDB name in the engine map):
/// `NiLight::LoadBinary`, then reads the three 4-byte attenuations
/// (+0xF0, +0xF4, +0xF8) through the stream input's read function (cdecl:
/// file, destination, 4, byte-count word, 1), each adding the bytes read to
/// the input's position. The stream argument's stack word is the
/// byte-count word.
pub fn load_binary(e: &mut Engine, this: Ptr<NiPointLight>, stream: Ptr) {
    e.call(NI_LIGHT_LOAD_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for offset in [0xf0u32, 0xf4, 0xf8] {
            let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
            let read = e.mem.u32(input.wrapping_add(8));
            e.mem.set_u32(count.addr(), 4);
            let destination = this.addr().wrapping_add(offset);
            let done = e
                .call(read, &args![input, destination, 4u32, count, 1u32])
                .u32();
            let position = e.mem.u32(input.wrapping_add(4)).wrapping_add(done);
            e.mem.set_u32(input.wrapping_add(4), position);
        }
    });
}

// Typed from 00a7d8d0
/// `NiPointLight::SaveBinary` (Xbox PDB): `NiLight::SaveBinary`, then writes the three
/// 4-byte attenuations (+0xF0, +0xF4, +0xF8) through the stream output's write function
/// (cdecl: file, source, 4, byte-count word, 1), each adding the answer to the output's
/// position. The stream argument's stack word is the byte-count word.
pub fn save_binary(e: &mut Engine, this: Ptr<NiPointLight>, stream: Ptr) {
    e.call(NI_LIGHT_SAVE_BINARY, &args![this, stream]);
    e.with_stack(4, |e, count| {
        for offset in [0xf0u32, 0xf4, 0xf8] {
            let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
            let write = e.mem.u32(output.wrapping_add(0xc));
            e.mem.set_u32(count.addr(), 4);
            let source = this.addr().wrapping_add(offset);
            let done = e
                .call(write, &args![output, source, 4u32, count, 1u32])
                .u32();
            let position = e.mem.u32(output.wrapping_add(4)).wrapping_add(done);
            e.mem.set_u32(output.wrapping_add(4), position);
        }
    });
}

/// Appends the string pointer held in the word at `slot` to the viewer-string array: when
/// the count (`m_usSize`, +0xa) is not below the capacity (`m_usMaxSize`, +8) the array first
/// grows to count + `m_usGrowBy` (+0xe, `0096ad30`); then `0096ae90` stores it at the old
/// count.
fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32) {
    let count = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if count >= capacity {
        let grow_by = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow_by + count]);
    }
    e.call(ARRAY_SET_AT, &args![strings, count, slot]);
}

// Typed from 00a7d960
/// `NiPointLight::GetViewerStrings` (Xbox PDB): `NiLight::GetViewerStrings`, then four
/// strings appended to `strings`: `NiGetViewerString` of the class name (the first word of
/// `NiPointLight::ms_RTTI`, `011f4a98`) and `m_fAtten0`..`m_fAtten2` (`NiGetViewerString_ov9`
/// of each attenuation, pushed through `FLD`/`FSTP`). Each string pointer is kept in the
/// `strings` argument's stack word, whose address is what the array's set-at receives.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPointLight>, strings: Ptr) {
    e.call(NI_LIGHT_GET_VIEWER_STRINGS, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_POINT_LIGHT_RTTI);
        let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
        e.mem.set_u32(slot, text);
        append_viewer_string(e, strings, slot);
        for (name, offset) in [
            (NAME_ATTEN0, 0xf0u32),
            (NAME_ATTEN1, 0xf4),
            (NAME_ATTEN2, 0xf8),
        ] {
            let value =
                engine_core::x87::x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(offset)));
            let text = e.call(GET_VIEWER_STRING_FLOAT, &args![name, value]).u32();
            e.mem.set_u32(slot, text);
            append_viewer_string(e, strings, slot);
        }
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_d730,
            is_equal(Ptr<NiPointLight>, Ptr<NiPointLight>) -> bool
        ),
        entry!(0x00a7_d790, get_rtti() -> Ptr),
        entry!(
            0x00a7_d7c0,
            create_clone(Ptr<NiPointLight>, Ptr) -> Ptr<NiPointLight>
        ),
        entry!(0x00a7_d840, load_binary(Ptr<NiPointLight>, Ptr)),
        entry!(0x00a7_d8d0, save_binary(Ptr<NiPointLight>, Ptr)),
        entry!(0x00a7_d960, get_viewer_strings(Ptr<NiPointLight>, Ptr)),
    ]
}
