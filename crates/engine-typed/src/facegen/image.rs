//! `BSFaceGenImage` (0x2C bytes: `NiRefObject`'s two words, the compressed texture's `NiPointer`
//! at +8, the colour vector at +0xC, the width and height at +0x24 and +0x28): its constructor
//! (`0064ccf0`), which the face's tint (`0065b410`) runs for each head it makes, its destructors
//! (`0064ce20`, `0064cdf0`), its colours read from the texture (`0064d880`), the debug texture flag
//! (`0064d870`), and the pixel data's small getters the compiler placed after them (`0064da80`,
//! `0064daa0`, `0064dac0`). The colour vector's own functions are in [`super::colours`].
//!
//! What stays by address: the `NiRefObject` base's constructor and destructor, every `NiPointer`
//! function (its constructor, assignment and destructor), the vector's constructor and destructor,
//! the texture's virtual width and height, its conversion and pixel data, and the game's free.
//! What is done in place: the colours' checked `operator[]` (`0064db20`), four calls a pixel in the
//! exe, whose index is always below the vector's size there (it was just resized to the pixel
//! count; an index at or past it still calls `_invalid_parameter_noinfo`).
//!
//! No float maths: a colour's channels are bytes made floats, which is exact.

use super::colours;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The image's vtable.
const VTABLE: u32 = 0x0106_53c4;
/// The compressed texture's `NiPointer`, the colour vector, the width and the height.
const TEXTURE: u32 = 8;
const COLOURS: u32 = 0xc;
const WIDTH: u32 = 0x24;
const HEIGHT: u32 = 0x28;
/// The image's size, for the game's free (`00aa1460`, cdecl: the block and its size).
const SIZE: u32 = 0x2c;
const FREE: u32 = 0x00aa_1460;
/// `NiRefObject`'s constructor (`004968b0`) and the image's base destructor (`00496910`), both
/// `thiscall`.
const BASE_CONSTRUCT: u32 = 0x0049_68b0;
const BASE_DESTRUCT: u32 = 0x0049_6910;
/// `NiPointer`: its constructor from a raw pointer (`00633c90`, `thiscall`: the pointer), its
/// assignment of a raw pointer (`0066b0d0`, `thiscall`: the pointer) and its destructor
/// (`0045cec0`, `thiscall`).
const POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const POINTER_SET: u32 = 0x0066_b0d0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// The colour vector's constructor (`0065c750`) and destructor (`0065c7c0`), `thiscall`.
const VECTOR_CONSTRUCT: u32 = 0x0065_c750;
const VECTOR_DESTRUCT: u32 = 0x0065_c7c0;
/// The texture's width and height (virtual, byte offsets 0x94 and 0x98, no words).
const TEXTURE_WIDTH_SLOT: u32 = 0x94;
const TEXTURE_HEIGHT_SLOT: u32 = 0x98;
/// The byte the debug texture hook tests.
const DEBUG_TEXTURE_FLAG: u32 = 0x011f_94b0;
/// The texture's conversion (`00b6bbd0`, cdecl: the texture and the format record `011aa2a0`;
/// answers the converted texture) and its pixel data (`004b70d0`, `thiscall`).
const CONVERT_TEXTURE: u32 = 0x00b6_bbd0;
const FOUR_CHANNELS: u32 = 0x011a_a2a0;
const PIXEL_DATA: u32 = 0x004b_70d0;
/// `_invalid_parameter_noinfo` (no words; it reports and comes back).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;

/// `NiPointer::operator T*` on the pointer at `slot` (the leaf `00559450`).
fn pointee(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 0064ccf0
/// `BSFaceGenImage::BSFaceGenImage(texture)` (`thiscall`, one word): the `NiRefObject` base, the
/// vtable, an empty texture pointer and an empty colour vector, then the texture assigned to the
/// pointer; the width and height from the texture (its virtual 0x94 and 0x98) when the pointer
/// holds one, else both 0 (the height first). Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr, texture: u32) -> Ptr {
    let image = this.addr();
    let pointer = image.wrapping_add(TEXTURE);
    e.call(BASE_CONSTRUCT, &args![image]);
    e.mem.set_u32(image, VTABLE);
    e.call(POINTER_CONSTRUCT, &args![pointer, 0u32]);
    e.call(VECTOR_CONSTRUCT, &args![image.wrapping_add(COLOURS)]);
    e.call(POINTER_SET, &args![pointer, texture]);
    if pointee(e, pointer) != 0 {
        let source = pointee(e, pointer);
        let width = e.vcall(source, TEXTURE_WIDTH_SLOT, &[]).u32();
        e.mem.set_u32(image.wrapping_add(WIDTH), width);
        let source = pointee(e, pointer);
        let height = e.vcall(source, TEXTURE_HEIGHT_SLOT, &[]).u32();
        e.mem.set_u32(image.wrapping_add(HEIGHT), height);
    } else {
        e.mem.set_u32(image.wrapping_add(HEIGHT), 0);
        e.mem.set_u32(image.wrapping_add(WIDTH), 0);
    }
    this
}

// Typed from 0064cdf0
/// `BSFaceGenImage`'s scalar deleting destructor (`thiscall`, one word: the flags): the destructor
/// (`0064ce20`), then the game's free of its 0x2C bytes when bit 0 of the flags is set. Answers
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0064_ce20, destruct(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this, SIZE]);
    }
    this
}

// Typed from 0064ce20
/// `BSFaceGenImage`'s destructor (`thiscall`): its vtable, the colours cleared (`0064db70`), the
/// texture pointer set to none, the colour vector and the texture pointer destroyed, then the
/// `NiRefObject` base's destructor.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let image = this.addr();
    e.mem.set_u32(image, VTABLE);
    let vector = Ptr::new(image.wrapping_add(COLOURS));
    typed_call!(super::FAMILY, 0x0064_db70, colours::clear(e, vector));
    e.call(POINTER_SET, &args![image.wrapping_add(TEXTURE), 0u32]);
    e.call(VECTOR_DESTRUCT, &args![vector]);
    e.call(POINTER_DESTRUCT, &args![image.wrapping_add(TEXTURE)]);
    e.call(BASE_DESTRUCT, &args![image]);
}

// Typed from 0064d870
/// The debug texture flag (no words): the byte at `011f94b0`.
pub fn debug_texture_flag(e: &mut Engine) -> u8 {
    e.mem.u8(DEBUG_TEXTURE_FLAG)
}

// Typed from 0064d880
/// The image's colours (`thiscall`): answers its colour vector (+0xC). When that is empty
/// (`0064db00`) and a texture is held, the texture is converted to four channels (`00b6bbd0` with
/// `011aa2a0`) into a local `NiPointer` (a frame of 4 bytes); with a result, the colours are
/// resized (`0064db50`) to its level 0's width times height (`0064da80`, `0064daa0`) of
/// (0, 0, 0, 0) (a frame of 16 bytes), and each pixel's four bytes (`0064dac0`) become its colour's
/// four floats; the local pointer is destroyed either way.
pub fn colour_vector(e: &mut Engine, this: Ptr) -> u32 {
    let image = this.addr();
    let vector = image.wrapping_add(COLOURS);
    if !typed_call!(
        super::FAMILY,
        0x0064_db00,
        colours::is_empty(e, Ptr::new(vector))
    ) {
        return vector;
    }
    if pointee(e, image.wrapping_add(TEXTURE)) == 0 {
        return vector;
    }
    let texture = pointee(e, image.wrapping_add(TEXTURE));
    let converted = e
        .call(CONVERT_TEXTURE, &args![texture, FOUR_CHANNELS])
        .u32();
    e.with_stack(4, |e, pointer| {
        let pointer = pointer.addr();
        e.call(POINTER_CONSTRUCT, &args![pointer, converted]);
        if pointee(e, pointer) != 0 {
            let texture = pointee(e, pointer);
            let data = e.call(PIXEL_DATA, &args![texture]).u32();
            let pixels = typed_call!(super::FAMILY, 0x0064_dac0, pixel_bytes(e, data, 0, 0));
            let width = typed_call!(super::FAMILY, 0x0064_da80, level_width(e, data, 0, 0));
            let height = typed_call!(super::FAMILY, 0x0064_daa0, level_height(e, data, 0, 0));
            let count = width.wrapping_mul(height);
            e.with_stack(16, |e, zero| {
                for word in 0..4 {
                    e.mem.set_u32(zero.addr() + 4 * word, 0);
                }
                typed_call!(
                    super::FAMILY,
                    0x0064_db50,
                    colours::resize_to(e, Ptr::new(vector), count, zero.addr())
                );
            });
            fill_colours(e, vector, pixels, count);
        }
        e.call(POINTER_DESTRUCT, &args![pointer]);
    });
    vector
}

/// Each of `count` pixels' four bytes from `pixels` on made its colour's four floats, in the
/// exe's order (a channel's byte read, then its element's address checked against the size).
/// The vector's pointers are read once: the loop writes only the elements.
fn fill_colours(e: &mut Engine, vector: u32, pixels: u32, count: u32) {
    let first = e.mem.u32(vector.wrapping_add(0xc));
    let held = ((e.mem.u32(vector.wrapping_add(0x10)).wrapping_sub(first) as i32) >> 4) as u32;
    let mut index = 0u32;
    while index < count {
        let element = (index << 4).wrapping_add(first);
        let pixel = pixels.wrapping_add(index.wrapping_mul(4));
        for channel in 0..4u32 {
            let byte = e.mem.u8(pixel.wrapping_add(channel));
            if index >= held {
                e.call(INVALID_PARAMETER, &[]);
            }
            e.mem
                .set_u32(element.wrapping_add(4 * channel), f32::from(byte).to_bits());
        }
        index += 1;
    }
}

// Typed from 0064dac0
/// The pixel data's bytes of a level and face (`thiscall`, two words: the level and the face): the
/// pixels (+0x50) plus the face times the offset table's (+0x5C) entry at the level count (+0x60),
/// plus the table's entry for the level.
pub fn pixel_bytes(e: &mut Engine, data: u32, level: u32, face: u32) -> u32 {
    let table = e.mem.u32(data.wrapping_add(0x5c));
    let levels = e.mem.u32(data.wrapping_add(0x60));
    let face_size = e.mem.u32(table.wrapping_add(levels.wrapping_mul(4)));
    let start = e
        .mem
        .u32(data.wrapping_add(0x50))
        .wrapping_add(face.wrapping_mul(face_size));
    let table = e.mem.u32(data.wrapping_add(0x5c));
    start.wrapping_add(e.mem.u32(table.wrapping_add(level.wrapping_mul(4))))
}

// Typed from 0064da80
/// The pixel data's width of a level (`thiscall`, two words: the level and one not read): the
/// word table at +0x54.
pub fn level_width(e: &mut Engine, data: u32, level: u32, _unused: u32) -> u32 {
    let widths = e.mem.u32(data.wrapping_add(0x54));
    e.mem.u32(widths.wrapping_add(level.wrapping_mul(4)))
}

// Typed from 0064daa0
/// The pixel data's height of a level (`thiscall`, two words: the level and one not read): the
/// word table at +0x58.
pub fn level_height(e: &mut Engine, data: u32, level: u32, _unused: u32) -> u32 {
    let heights = e.mem.u32(data.wrapping_add(0x58));
    e.mem.u32(heights.wrapping_add(level.wrapping_mul(4)))
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0064_ccf0, construct(Ptr, u32) -> Ptr),
        entry!(0x0064_cdf0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0064_ce20, destruct(Ptr)),
        entry!(0x0064_d870, debug_texture_flag() -> u8),
        entry!(0x0064_d880, colour_vector(Ptr) -> u32),
        entry!(0x0064_dac0, pixel_bytes(u32, u32, u32) -> u32),
        entry!(0x0064_da80, level_width(u32, u32, u32) -> u32),
        entry!(0x0064_daa0, level_height(u32, u32, u32) -> u32),
    ]
}
