//! `NiProperty`: its viewer strings and binary load.

use engine_core::ptr::Ptr;
use engine_core::{args, entry, AbiFn, Engine};

/// `NiStream::m_uiNifFileVersion` (Xbox PDB) +0xD8.
const STREAM_FILE_VERSION: u32 = 0xd8;
/// `NiStream::m_pkIstr` (Xbox PDB) +0x24C: the `NiBinaryStream*` read from.
const STREAM_INPUT: u32 = 0x24c;
/// `NiStream::m_usNiPropertyFlags` (Xbox PDB) +0x288.
const STREAM_PROPERTY_FLAGS: u32 = 0x288;
/// `NiBinaryStream::m_uiAbsoluteCurrentPos` (Xbox PDB) +4.
const BINARY_STREAM_POSITION: u32 = 0x4;
/// `NiBinaryStream::m_pfnRead` (Xbox PDB) +8.
const BINARY_STREAM_READ: u32 = 0x8;
/// The first file version that no longer stores the property flags here.
const FLAGS_IN_SUBCLASS_VERSION: u32 = 0x0a00_0102;
/// `NiObjectNET::LoadBinary` (`00a5c080`, `RET 4`).
const NI_OBJECT_NET_LOAD_BINARY: u32 = 0x00a5_c080;

/// `NiProperty::ms_RTTI` (the class's `NiRTTI` record).
const NI_PROPERTY_RTTI: u32 = 0x011f_4420;
/// `NiObjectNET::GetViewerStrings` (`00a5ca80`), `NiGetViewerString` (`00a7d330`) and the
/// viewer-string array's grow (`0096ad30`) and set-at (`0096ae90`).
const PARENT_GET_VIEWER_STRINGS: u32 = 0x00a5_ca80;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00a5d7f0
/// `NiProperty::LoadBinary` (Xbox PDB): `NiObjectNET::LoadBinary`, then, for files before
/// version `0x0A000102`, reads the 2-byte property flags through the input stream's
/// `m_pfnRead` (`(istr, buffer, 2, &component size = 2, 1)`), advances the stream's position
/// by the bytes read and keeps the flags in the stream's `m_usNiPropertyFlags` (+0x288).
/// The buffer is the stack word of the stream argument (its low half is kept), the
/// component size a local.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_OBJECT_NET_LOAD_BINARY, &args![this, stream]);
    if e.mem.u32(stream.addr().wrapping_add(STREAM_FILE_VERSION)) >= FLAGS_IN_SUBCLASS_VERSION {
        return;
    }
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    let flags = e.with_stack(8, |e, frame| {
        let buffer = frame.addr();
        let component_size = buffer + 4;
        e.mem.set_u32(buffer, stream.addr());
        e.mem.set_u32(component_size, 2);
        let got = e
            .call(read, &args![input, buffer, 2u32, component_size, 1u32])
            .u32();
        let position = input.wrapping_add(BINARY_STREAM_POSITION);
        let advanced = e.mem.u32(position).wrapping_add(got);
        e.mem.set_u32(position, advanced);
        e.mem.u16(buffer)
    });
    e.mem
        .set_u16(stream.addr().wrapping_add(STREAM_PROPERTY_FLAGS), flags);
}

// Typed from 00a5d850
/// `NiProperty::GetViewerStrings` (Xbox PDB): runs the parent class's `GetViewerStrings`
/// (`00a5ca80`) on `strings`, then appends the class name (the first word of the
/// `NiRTTI` record at `011f4420`, passed through `NiGetViewerString`) to the viewer-string
/// array: when the 16-bit size (`+0xA`) has reached the capacity (`+0x8`) the array is
/// grown by the step (`+0xE`) plus the size first, then the string is stored at the old size.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(PARENT_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(NI_PROPERTY_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_d7f0, load_binary(Ptr, Ptr)),
        entry!(0x00a5_d850, get_viewer_strings(Ptr, Ptr)),
    ]
}
