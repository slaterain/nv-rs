//! An `NiPixelFormat`'s layout and its stream load and save (`00a7c9f0`, `00a7ced0`,
//! `00a7d1a0`): the setter that chooses one of the exe's static formats from a format value, the
//! bits per pixel and the channel masks, the loader of both the old and the new stream versions,
//! and the saver of the new one.
//!
//! The field offsets are the PC code's (the Xbox PDB's `NiPixelFormat`, 0x44 bytes): the flags
//! byte +0, the bits per pixel byte +1, the format +4, the tiling +8, the renderer hint +0xc, the
//! extra data +0x10 and from +0x14 four 12-byte component specifications.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `m_uFlags` (u8).
const FLAGS: u32 = 0;
/// `m_ucBitsPerPixel` (u8).
const BITS_PER_PIXEL: u32 = 1;
/// `m_eFormat`.
const FORMAT: u32 = 4;
/// `m_eTiling`.
const TILING: u32 = 8;
/// `m_uiRendererHint`.
const RENDERER_HINT: u32 = 0xc;
/// `m_uiExtraData`.
const EXTRA_DATA: u32 = 0x10;
/// The size of the format in words (the `REP MOVSD` count).
const PIXEL_FORMAT_WORDS: u32 = 0x11;
/// The format stored when no static format matches.
const UNKNOWN_FORMAT: u32 = 0x10;
/// The static formats the exe copies from `.data` (their fields).
const PRESET_FORMAT_2_8: u32 = 0x011a_a210;
const PRESET_FORMAT_3_8: u32 = 0x011a_a258;
const PRESET_FORMAT_1_32_B: u32 = 0x011a_a2a0;
const PRESET_FORMAT_0_24_BGR: u32 = 0x011a_a2e8;
const PRESET_FORMAT_1_16_A: u32 = 0x011a_a330;
const PRESET_FORMAT_1_16_B: u32 = 0x011a_a3c0;
const PRESET_FORMAT_8: u32 = 0x011a_a408;
const PRESET_FORMAT_9: u32 = 0x011a_a450;
const PRESET_FORMAT_4: u32 = 0x011a_a498;
const PRESET_FORMAT_5: u32 = 0x011a_a4e0;
const PRESET_FORMAT_6: u32 = 0x011a_a528;
const PRESET_FORMAT_0_16: u32 = 0x011a_a8d0;
const PRESET_FORMAT_1_16_C: u32 = 0x011a_a9f0;
const PRESET_FORMAT_0_24_RGB: u32 = 0x011a_aa80;
const PRESET_FORMAT_1_32_A: u32 = 0x011a_aac8;

/// Whether the four masks at `masks` are `expected`, compared in order (the exe's short-circuit
/// compares).
fn masks_are(e: &Engine, masks: u32, expected: [u32; 4]) -> bool {
    expected.iter().enumerate().all(|(i, mask)| {
        let offset = u32::try_from(i).unwrap().wrapping_mul(4);
        e.mem.u32(masks.wrapping_add(offset)) == *mask
    })
}

/// Copies the 0x44-byte format at `preset` over `this` (`REP MOVSD`).
fn copy_preset(e: &mut Engine, this: u32, preset: u32) {
    for i in 0..PIXEL_FORMAT_WORDS {
        let word = e.mem.u32(preset + 4 * i);
        e.mem.set_u32(this + 4 * i, word);
    }
}

// Typed from 00a7c9f0
/// The format setter (`thiscall`, `RET 0xc`: the format value, the bits per pixel, the address of
/// four masks). Stores the bits, the format, renderer hint 0xffffffff, extra data 0, flags 1 and
/// tiling 0, then copies the matching static format over `this` or sets the format to 0x10.
pub fn set_from_masks(e: &mut Engine, this: Ptr, format: u32, bits: u8, masks: Ptr) {
    let base = this.addr();
    let masks = masks.addr();
    e.mem.set_u8(base + BITS_PER_PIXEL, bits);
    e.mem.set_u32(base + FORMAT, format);
    e.mem.set_u32(base + RENDERER_HINT, 0xffff_ffff);
    e.mem.set_u32(base + EXTRA_DATA, 0);
    e.mem.set_u8(base + FLAGS, 1);
    e.mem.set_u32(base + TILING, 0);
    let preset = match format {
        0 => match bits {
            0x10 if masks_are(e, masks, [0xf800, 0x7e0, 0x1f, 0]) => Some(PRESET_FORMAT_0_16),
            0x18 if masks_are(e, masks, [0xff, 0xff00, 0x00ff_0000, 0]) => {
                Some(PRESET_FORMAT_0_24_BGR)
            }
            0x18 if masks_are(e, masks, [0x00ff_0000, 0xff00, 0xff, 0]) => {
                Some(PRESET_FORMAT_0_24_RGB)
            }
            _ => None,
        },
        1 => match bits {
            0x10 if masks_are(e, masks, [0x1f, 0x3e0, 0x7c00, 0x8000]) => {
                Some(PRESET_FORMAT_1_16_A)
            }
            0x10 if masks_are(e, masks, [0x7c00, 0x3e0, 0x1f, 0x8000]) => {
                Some(PRESET_FORMAT_1_16_B)
            }
            0x10 if masks_are(e, masks, [0xf00, 0xf0, 0xf, 0xf000]) => Some(PRESET_FORMAT_1_16_C),
            0x20 if masks_are(e, masks, [0x00ff_0000, 0xff00, 0xff, 0xff00_0000]) => {
                Some(PRESET_FORMAT_1_32_A)
            }
            0x20 => Some(PRESET_FORMAT_1_32_B),
            _ => None,
        },
        2 if bits == 8 => Some(PRESET_FORMAT_2_8),
        3 if bits == 8 => Some(PRESET_FORMAT_3_8),
        4 => Some(PRESET_FORMAT_4),
        5 => Some(PRESET_FORMAT_5),
        6 => Some(PRESET_FORMAT_6),
        8 => Some(PRESET_FORMAT_8),
        9 => Some(PRESET_FORMAT_9),
        _ => None,
    };
    match preset {
        Some(preset) => copy_preset(e, base, preset),
        None => e.mem.set_u32(base + FORMAT, UNKNOWN_FORMAT),
    }
}

/// One read through the stream's input (`NiStream` +0x24c, the read function +8, the position
/// +4): the byte-count word at `count` set to `size` first, the answer added to the position.
fn stream_read(e: &mut Engine, stream: u32, destination: u32, size: u32, count: u32) {
    let input = e.mem.u32(stream + 0x24c);
    let function = e.mem.u32(input + 8);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![input, destination, size, count, 1u32])
        .u32();
    let position = e.mem.u32(input + 4).wrapping_add(done);
    e.mem.set_u32(input + 4, position);
}

/// One write through the stream's output (`NiStream` +0x250, the write function +0xc, the
/// position +4): the byte-count word at `count` set to `size` first.
fn stream_write(e: &mut Engine, stream: u32, source: u32, size: u32, count: u32) {
    let output = e.mem.u32(stream + 0x250);
    let function = e.mem.u32(output + 0xc);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output + 4).wrapping_add(done);
    e.mem.set_u32(output + 4, position);
}

// Typed from 00a7ced0
/// `NiPixelFormat`'s stream load (`thiscall`, the stream; `RET 4`): files older than version
/// 0x0a030003 read the format, four masks, the bits and three words (a fourth from 0x0a00010b)
/// and choose the format with [`set_from_masks`]; newer ones read every field and the four
/// component specifications directly.
pub fn load(e: &mut Engine, this: Ptr, stream: Ptr) {
    let this = this.addr();
    let stream = stream.addr();
    // Frame: W0..W7 at +0..+0x1c, the return address word +0x20, the argument word +0x24.
    e.with_stack(0x28, |e, frame| {
        let w = |i: u32| frame.addr() + 4 * i;
        let argument = frame.addr() + 0x24;
        e.mem.set_u32(argument, stream);
        if e.mem.u32(stream + 0xd8) < 0x0a03_0003 {
            stream_read(e, stream, w(0), 4, argument);
            let format = e.mem.u32(w(0));
            e.mem.set_u32(this + FORMAT, format);
            e.mem.set_u32(argument, w(4));
            e.mem.set_u32(w(0), 4);
            loop {
                let mask = e.mem.u32(argument);
                stream_read(e, stream, mask, 4, w(1));
                e.mem.set_u32(argument, mask.wrapping_add(4));
                let left = e.mem.u32(w(0)).wrapping_sub(1);
                e.mem.set_u32(w(0), left);
                if left == 0 {
                    break;
                }
            }
            stream_read(e, stream, w(2), 4, argument);
            let bits = e.mem.u8(w(2));
            e.mem.set_u8(this + BITS_PER_PIXEL, bits);
            stream_read(e, stream, w(3), 4, argument);
            stream_read(e, stream, w(3), 4, argument);
            if e.mem.u32(stream + 0xd8) >= 0x0a00_010b {
                stream_read(e, stream, w(1), 4, argument);
            }
            let bits = e.mem.u8(this + BITS_PER_PIXEL);
            let format = e.mem.u32(this + FORMAT);
            typed_call!(
                FAMILY,
                0x00a7_c9f0,
                set_from_masks(e, Ptr::new(this), format, bits, Ptr::new(w(4)))
            );
            return;
        }
        stream_read(e, stream, w(3), 4, argument);
        let format = e.mem.u32(w(3));
        e.mem.set_u32(this + FORMAT, format);
        stream_read(e, stream, this + BITS_PER_PIXEL, 1, argument);
        stream_read(e, stream, this + RENDERER_HINT, 4, argument);
        stream_read(e, stream, this + EXTRA_DATA, 4, argument);
        stream_read(e, stream, this, 1, argument);
        stream_read(e, stream, w(3), 4, argument);
        let tiling = e.mem.u32(w(3));
        e.mem.set_u32(this + TILING, tiling);
        let mut component = this + 0x18;
        e.mem.set_u32(w(0), 4);
        loop {
            stream_read(e, stream, w(2), 4, w(3));
            let first = e.mem.u32(w(2));
            e.mem.set_u32(component - 4, first);
            stream_read(e, stream, w(1), 4, w(3));
            let second = e.mem.u32(w(1));
            e.mem.set_u32(component, second);
            stream_read(e, stream, component + 4, 1, w(3));
            stream_read(e, stream, argument, 1, w(3));
            let flag = e.mem.u8(argument) > 0;
            e.mem.set_u8(component + 5, u8::from(flag));
            component += 0xc;
            let left = e.mem.u32(w(0)).wrapping_sub(1);
            e.mem.set_u32(w(0), left);
            if left == 0 {
                break;
            }
        }
    });
}

// Typed from 00a7d1a0
/// `NiPixelFormat`'s stream save (`thiscall`, the stream; `RET 4`): the fields in the order
/// [`load`] reads them for a newer file, each component's two words, its byte and its bool (the
/// last through the argument word's low byte).
pub fn save(e: &mut Engine, this: Ptr, stream: Ptr) {
    let this = this.addr();
    let stream = stream.addr();
    // Frame: two locals at +0 and +4 (the loop counter and the components' count word), the
    // return address word +8, the argument word +0xc.
    e.with_stack(0x10, |e, frame| {
        let counter = frame.addr();
        let count = frame.addr() + 4;
        let argument = frame.addr() + 0xc;
        e.mem.set_u32(argument, stream);
        stream_write(e, stream, this + FORMAT, 4, argument);
        stream_write(e, stream, this + BITS_PER_PIXEL, 1, argument);
        stream_write(e, stream, this + RENDERER_HINT, 4, argument);
        stream_write(e, stream, this + EXTRA_DATA, 4, argument);
        stream_write(e, stream, this, 1, argument);
        stream_write(e, stream, this + TILING, 4, argument);
        let mut component = this + 0x18;
        e.mem.set_u32(counter, 4);
        loop {
            stream_write(e, stream, component - 4, 4, count);
            stream_write(e, stream, component, 4, count);
            stream_write(e, stream, component + 4, 1, count);
            let flag = e.mem.u8(component + 5);
            e.mem.set_u8(argument, flag);
            stream_write(e, stream, argument, 1, count);
            component += 0xc;
            let left = e.mem.u32(counter).wrapping_sub(1);
            e.mem.set_u32(counter, left);
            if left == 0 {
                break;
            }
        }
    });
}
