//! `NiPixelFormat`: the default format and the one built from RGBA masks.

use super::layout::{NiPixelFormat, COMPONENTS, COMPONENT_SIZE};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

/// The number of set bits of a mask, as a component spec's byte (at most 32).
fn bit_count(mask: u32) -> u8 {
    #[allow(clippy::cast_possible_truncation)] // A 32-bit mask has at most 32 bits set.
    let bits = mask.count_ones() as u8;
    bits
}

// Typed from 00a7cca0
/// `NiPixelFormat::NiPixelFormat` (engine map; `thiscall`, no stack word): the default
/// format. Flags 1, 8 bits per pixel, format 2, tiling 0, renderer hint `0xFFFFFFFF`, extra
/// data 0; the first component spec (3, 0x10, 8 bits, signed byte 1), the other three
/// (5, 0x13, 0 bits, signed byte 1). The numbers are stored as the exe has them; their enum
/// names are not confirmed here. Returns `this`.
pub fn default(e: &mut Engine, this: Ptr<NiPixelFormat>) -> Ptr<NiPixelFormat> {
    e.set(this, NiPixelFormat::m_ucBitsPerPixel, 8);
    e.set(this, NiPixelFormat::m_eFormat, 2);
    e.set(this, NiPixelFormat::m_uiRendererHint, 0xffff_ffff);
    e.set(this, NiPixelFormat::m_uiExtraData, 0);
    e.set(this, NiPixelFormat::m_uFlags, 1);
    e.set(this, NiPixelFormat::m_eTiling, 0);
    let first = this.addr() + COMPONENTS;
    e.mem.set_u32(first, 0x10);
    e.mem.set_u32(first + 4, 3);
    e.mem.set_u8(first + 8, 8);
    e.mem.set_u8(first + 9, 1);
    for index in 1..4u32 {
        let spec = first + COMPONENT_SIZE * index;
        e.mem.set_u32(spec, 0x13);
        e.mem.set_u32(spec + 4, 5);
        e.mem.set_u8(spec + 8, 0);
        e.mem.set_u8(spec + 9, 1);
    }
    this
}

// Typed from 00a7cd20
/// `NiPixelFormat::CreateFromRGBAMasks` (engine map; cdecl, the format returned through
/// `out` and five words): the default format with flag bit 0 set, `bits_per_pixel`, the
/// renderer hint 0xFFFFFFFF, tiling 0 and the format 1 when there is an alpha mask, else 0.
/// Each mask's bit count is taken; the red, green and blue masks (with their component
/// numbers 0, 1, 2 and counts) are put in ascending order by the exe's exchanges; then each
/// non-zero mask of the four gives the next component spec (its component number,
/// representation 0, its bit count, signed byte 1), and the remaining specs are
/// (0x13, 5, 0 bits, 1). Returns `out`.
pub fn create_from_rgba_masks(
    e: &mut Engine,
    out: Ptr<NiPixelFormat>,
    bits_per_pixel: u8,
    red: u32,
    green: u32,
    blue: u32,
    alpha: u32,
) -> Ptr<NiPixelFormat> {
    typed_call!(super::FAMILY, 0x00a7_cca0, default(e, out));
    let flags = e.get(out, NiPixelFormat::m_uFlags) | 1;
    e.set(out, NiPixelFormat::m_uFlags, flags);
    e.set(out, NiPixelFormat::m_ucBitsPerPixel, bits_per_pixel);
    e.set(out, NiPixelFormat::m_uiRendererHint, 0xffff_ffff);
    e.set(out, NiPixelFormat::m_eTiling, 0);
    e.set(out, NiPixelFormat::m_eFormat, u32::from(alpha != 0));
    let mut masks = [red, green, blue, alpha];
    let mut components = [0u32, 1, 2, 3];
    let mut bits = masks.map(bit_count);
    for i in 0..3usize {
        if masks[i] != 0 && i < 2 {
            for j in i + 1..3 {
                if masks[i] > masks[j] {
                    masks.swap(i, j);
                    bits.swap(i, j);
                    components.swap(i, j);
                }
            }
        }
    }
    let mut used = 0u32;
    for c in 0..4usize {
        if masks[c] != 0 {
            let spec = out.addr() + COMPONENTS + COMPONENT_SIZE * used;
            e.mem.set_u8(spec + 8, bits[c]);
            e.mem.set_u8(spec + 9, 1);
            e.mem.set_u32(spec + 4, 0);
            e.mem.set_u32(spec, components[c]);
            used += 1;
        }
    }
    while used < 4 {
        let spec = out.addr() + COMPONENTS + COMPONENT_SIZE * used;
        e.mem.set_u8(spec + 9, 1);
        e.mem.set_u8(spec + 8, 0);
        e.mem.set_u32(spec + 4, 5);
        e.mem.set_u32(spec, 0x13);
        used += 1;
    }
    out
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a7_cd20,
            create_from_rgba_masks(
                Ptr<NiPixelFormat>,
                u8,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<NiPixelFormat>
        ),
        entry!(
            0x00a7_cca0,
            default(Ptr<NiPixelFormat>) -> Ptr<NiPixelFormat>
        ),
    ]
}
