//! Indexed geometry's strip release routines, coordinate accessors and texture orientation flag.

use super::branch::{self, vector_at, vector_len, OPERATOR_DELETE};
use super::FAMILY;
use engine_core::abi::OneWord;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

const STRIPS: u32 = 0x58;
const COORDS: u32 = 0x88;
const TEX_COORDS: u32 = 0x100;
const TEXTURE_FLAG: u32 = 0x011f_8b79;

fn release_strip(e: &mut Engine, strips: u32, level: u32, index: u32) {
    let level_strips = vector_at(e, strips, level, 0x18);
    let slot = vector_at(e, level_strips, index, 4);
    e.call(OPERATOR_DELETE, &args![e.mem.u32(slot)]);
    let level_strips = vector_at(e, strips, level, 0x18);
    let slot = vector_at(e, level_strips, index, 4);
    e.mem.set_u32(slot, 0);
}

// Typed from 00b30c80
/// Frees the strip arrays of one `CIndexedGeometry` detail level and zeros their slots.
/// Asks for the unsigned strip count on every iteration and checks both the level and strip
/// indexes before reading or clearing the pointer.
pub fn release_lod_strips(e: &mut Engine, this: Ptr, level: u16) {
    let strips = this.addr().wrapping_add(STRIPS);
    let level = u32::from(level);
    let mut index = 0;
    while index
        < u32::from(typed_call!(
            FAMILY,
            0x00b0_a9a0,
            super::geometry::strip_count(
                e,
                this.cast(),
                crate::crt::low_half(OneWord::one_word(level))
            )
        ))
    {
        release_strip(e, strips, level, index);
        index += 1;
    }
}

// Typed from 00b30da0
/// Frees every strip array of `CIndexedGeometry` and zeros its slot. Checks the level and strip
/// indexes, then clears each level's pointer vector before clearing the outer strip vector.
pub fn release_all_strips(e: &mut Engine, this: Ptr) {
    let strips = this.addr().wrapping_add(STRIPS);
    let mut level = 0;
    while level < vector_len(e, strips, 0x18) {
        let mut index = 0;
        loop {
            let level_strips = vector_at(e, strips, level, 0x18);
            if index >= vector_len(e, level_strips, 4) {
                break;
            }
            release_strip(e, strips, level, index);
            index = index.wrapping_add(1);
        }
        let level_strips = vector_at(e, strips, level, 0x18);
        typed_call!(
            FAMILY,
            0x00b3_2350,
            branch::clear_ints(e, Ptr::new(level_strips))
        );
        level = level.wrapping_add(1);
    }
    typed_call!(
        FAMILY,
        0x00b3_2120,
        super::strip_vectors::clear_strips(e, Ptr::new(strips))
    );
}

// Typed from 00b30f80
/// Returns the base of `m_vCoords` plus 12 bytes per vertex. The vector access checks that it
/// holds at least one float and routes an empty vector through the invalid-parameter handler.
pub fn coordinates(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    vector_at(e, this.addr().wrapping_add(COORDS), 0, 4).wrapping_add(index.wrapping_mul(12))
}

// Typed from 00b30fd0
/// Returns the address of the first float in a vertex's `m_vTexCoords0` pair. Checks that twice
/// the vertex index is below the vector's float count before forming the address.
pub fn texture_coordinates(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    vector_at(e, this.addr().wrapping_add(TEX_COORDS), index << 1, 4)
}

// Typed from 00b0d7a0
/// Returns the byte at `011f8b79` that selects whether to negate the second texture coordinate.
pub fn texture_flip(e: &mut Engine) -> u8 {
    e.global(TEXTURE_FLAG)
}

// Typed from 00b0d7b0
/// Sets the texture-coordinate flip byte at `011f8b79` from the low byte of the argument.
pub fn set_texture_flip(e: &mut Engine, value: u8) {
    e.set_global(TEXTURE_FLAG, value);
}
