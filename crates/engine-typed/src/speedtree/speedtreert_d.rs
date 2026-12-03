//! The Xbox PDB source unit `SpeedTree/speedtreert`, subsystem `SpeedTree`: the tree object's
//! geometry getters, its billboard and shadow set-up, the leaf lod size table, the texture names
//! and the unit's `std::vector<SShape>` iterator code.
//!
//! The family runs on both thread kinds, so every float step goes through engine-core's x87
//! helpers in the exe's order, rounded at the running thread's precision, and a float copied
//! through the x87 stack is quieted.

use super::branch::{checked_iterator, vector_at, vector_len, INVALID_PARAMETER};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32,
};
use engine_core::{args, typed_call, Engine};

/// `atan2` (`00ec9760`, `cdecl`, y then x) and the double the angles are scaled by
/// (`010a4d90`).
const ATAN2: u32 = 0x00ec_9760;
const ANGLE_SCALE: u32 = 0x010a_4d90;
/// `MemoryManager::Allocate` (`00aa3e40`) and the manager singleton (`011f6238`).
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `memcpy` (`00ec44d0`) and `strlen` (`00ec6130`).
const MEMCPY: u32 = 0x00ec_44d0;
const STRLEN: u32 = 0x00ec_6130;
/// The leaf level count getter (`00b08710`).
const LEAF_LEVELS: u32 = 0x00b0_8710;
/// The half and the centre factors from the exe's constants.
const HALF: u32 = 0x0101_1588;
const CENTRE_FACTOR: u32 = 0x0101_6248;

/// `CSpeedTreeRT`'s fields this unit reads (Xbox PDB; the PC offsets match).
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_LOD_SIZE_FACTORS: u32 = 0x2c;
const TREE_SIZES: u32 = 0x40;
const EMBEDDED_TEX_COORDS: u32 = 0x4c;
const PROJECTED_SHADOW: u32 = 0x50;
const FROND_ENGINE: u32 = 0x5c;
const FROND_GEOMETRY: u32 = 0x60;
const HORIZONTAL_BILLBOARD: u32 = 0x6d;

/// The four 12-byte corners of the simple billboard's unit table (`011f8d08`).
const BILLBOARD_CORNERS: [u32; 4] = [0x011f_8d08, 0x011f_8d14, 0x011f_8d20, 0x011f_8d2c];

/// `FLD dword; FSTP dword`: a float copied through the x87 stack (a signalling NaN quieted).
#[inline]
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The text of a `std::string`: its inline buffer (`+4`) or, from a reserve of 0x10 on, the heap
/// pointer there.
fn string_text(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(0x18)) >= 0x10 {
        e.mem.u32(string.wrapping_add(4))
    } else {
        string.wrapping_add(4)
    }
}

/// `vector.empty() ? 0 : &vector[0]` for the vector of `1 << shift`-byte elements at `vector`
/// (the element count is the byte size shifted right, arithmetically; the exe tests it for zero,
/// then again through the checked `operator[](0)`).
fn front_or_null(e: &mut Engine, vector: u32, shift: u32) -> u32 {
    let count = |e: &Engine| {
        (e.mem
            .u32(vector.wrapping_add(0x10))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(0x0c))) as i32)
            >> shift
    };
    if count(e) == 0 {
        return 0;
    }
    if count(e) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector.wrapping_add(0x0c))
}

// Typed from 00b0b830
/// The first wind weight of an indexed geometry (`this`; unnamed in the engine map): the first
/// element of its vector at `+0x160` (`m_vWindWeights`), or null when it is empty.
pub fn wind_weights(e: &mut Engine, this: Ptr) -> u32 {
    front_or_null(e, this.addr().wrapping_add(0x160), 2)
}

// Typed from 00b0c470
/// The azimuth of the `CVec3` at `vector` in degrees (`cdecl`; unnamed in the engine map):
/// `atan2(y, x)` (`00ec9760`) rounded to a float, times the double at `010a4d90`, rounded to a
/// float.
pub fn azimuth(e: &mut Engine, vector: Ptr) -> f32 {
    let at = vector.addr();
    let x = f32::from_bits(x87_quiet_bits(e.mem.u32(at)));
    let y = f32::from_bits(x87_quiet_bits(e.mem.u32(at.wrapping_add(4))));
    let angle = e.call(ATAN2, &args![f64::from(y), f64::from(x)]).f64();
    let angle = x87_quiet(f32::from_bits(x87_store32(angle)));
    let scale: f64 = e.global(ANGLE_SCALE);
    f32::from_bits(x87_quiet_bits(x87_store32(x87_mul(
        f64::from(angle),
        scale,
    ))))
}

// Typed from 00b0c780
/// Fills the vertices of the simple billboard `this` (a `CSimpleBillboard`; unnamed in the
/// engine map) once: unless its valid byte (`+0x30`) is set, each of the four corners (12-byte
/// entries of the unit table at `011f8d08`) is scaled by `(first, first, second)` into the
/// billboard's 48 floats, and the byte is set. Returns `this`.
pub fn fill_billboard_vertices(e: &mut Engine, this: Ptr, first: f32, second: f32) -> Ptr {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(0x30)) == 0 {
        let scales = [first, first, second];
        for (corner, table) in (0u32..).zip(BILLBOARD_CORNERS) {
            for (axis, scale) in (0u32..).zip(scales) {
                let offset = 4 * axis;
                let value = x87_mul(
                    x87_load32(scale.to_bits()),
                    x87_m32(e.mem.u32(table.wrapping_add(offset))),
                );
                e.mem.set_u32(
                    base.wrapping_add(12 * corner).wrapping_add(offset),
                    x87_store32(value),
                );
            }
        }
        e.mem.set_u8(base.wrapping_add(0x30), 1);
    }
    this
}

// Typed from 00b0cb10
/// The leaf lod size factors (unnamed in the engine map): made on first use, one float per leaf
/// level (`00b08710`) in a block of `levels * 4` bytes (a product that overflows becomes
/// 0xFFFFFFFF) at `+0x2C`, entry `i` being `i * [this+0x24] + 1` (computed in a `double`, stored
/// as a float). Returns the table.
pub fn leaf_lod_size_factors(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(LEAF_LOD_SIZE_FACTORS)) == 0 {
        let levels = i32::from(e.call(LEAF_LEVELS, &args![this]).u16());
        let size = (levels as u32).saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.mem
            .set_u32(base.wrapping_add(LEAF_LOD_SIZE_FACTORS), block);
        let mut index = 0i32;
        while index < levels {
            let factor = if levels > 0 {
                x87_add(
                    x87_mul(
                        f64::from(index),
                        x87_m32(e.mem.u32(base.wrapping_add(0x24))),
                    ),
                    1.0,
                )
            } else {
                1.0
            };
            let table = e.mem.u32(base.wrapping_add(LEAF_LOD_SIZE_FACTORS));
            e.mem
                .set_u32(table.wrapping_add((index as u32) << 2), x87_store32(factor));
            index += 1;
        }
    }
    e.mem.u32(base.wrapping_add(LEAF_LOD_SIZE_FACTORS))
}

// Typed from 00b0cd40
/// Installs the projected shadow and delegates its chunk to the shadow parser. As in the
/// translation, the allocation's exception cleanup is not modeled.
pub fn parse_projected_shadow(e: &mut Engine, this: Ptr, access: Ptr) {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x40u32]).u32();
    let shadow = if block == 0 {
        0
    } else {
        e.call(0x00b3_e6c0, &args![block]).u32()
    };
    e.mem
        .set_u32(this.addr().wrapping_add(PROJECTED_SHADOW), shadow);
    e.call(0x00b3_e750, &args![shadow, access]);
}

// Typed from 00b0cdd0
/// `CSpeedTreeRT::ComputeSelfShadowTexCoords` (Xbox PDB): with branch geometry, frond geometry
/// and a projected shadow, takes the box of the tree sizes (`+0x40`: minimum, then maximum),
/// the radius `Distance(minimum, maximum) * [01011588]` and the centre `(minimum + maximum) *
/// [01016248]`, and lets the projected shadow (`00b3ea10`) compute the shadow texture
/// coordinates for the branch geometry and for the frond geometry from the centre and the
/// radius into the embedded coordinates' `+0x34` floats (null when the tree has none).
pub fn compute_self_shadow_tex_coords(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(BRANCH_GEOMETRY)) == 0
        || e.mem.u32(base.wrapping_add(FROND_GEOMETRY)) == 0
        || e.mem.u32(base.wrapping_add(PROJECTED_SHADOW)) == 0
    {
        return;
    }
    e.with_stack(0x30, |e, frame| {
        let (minimum, maximum) = (frame.addr(), frame.addr() + 0xc);
        let (sum, centre) = (frame.addr() + 0x18, frame.addr() + 0x24);
        let sizes = e.mem.u32(base.wrapping_add(TREE_SIZES));
        for axis in 0..3u32 {
            let offset = 4 * axis;
            copy_float(e, minimum.wrapping_add(offset), sizes.wrapping_add(offset));
            copy_float(
                e,
                maximum.wrapping_add(offset),
                sizes.wrapping_add(0xc).wrapping_add(offset),
            );
        }
        let distance = e.call(0x00b0_4d40, &args![minimum, maximum]).f32();
        let half: f64 = e.global(HALF);
        let radius = x87_store32(x87_mul(f64::from(distance), half));
        let factor = f32::from_bits(x87_quiet_bits(e.mem.u32(CENTRE_FACTOR)));
        let total = typed_call!(
            FAMILY,
            0x00b0_cf90,
            vec3_add(e, Ptr::new(minimum), Ptr::new(sum), Ptr::new(maximum))
        );
        typed_call!(
            FAMILY,
            0x00b0_cff0,
            vec3_scale(e, total, Ptr::new(centre), factor)
        );
        let embedded = e.mem.u32(base.wrapping_add(EMBEDDED_TEX_COORDS));
        let target = if embedded != 0 {
            embedded.wrapping_add(0x34)
        } else {
            0
        };
        for geometry_field in [BRANCH_GEOMETRY, FROND_GEOMETRY] {
            let shadow = e.mem.u32(base.wrapping_add(PROJECTED_SHADOW));
            let geometry = e.mem.u32(base.wrapping_add(geometry_field));
            let mut centre_words = [0u32; 3];
            let mut offset = 0u32;
            for word in &mut centre_words {
                *word = e.mem.u32(centre.wrapping_add(offset));
                offset += 4;
            }
            e.call(
                0x00b3_ea10,
                &args![
                    shadow,
                    geometry,
                    centre_words[0],
                    centre_words[1],
                    centre_words[2],
                    radius,
                    target
                ],
            );
        }
    });
}

// Typed from 00b0cf90
/// `CVec3::operator+` (the sum `other + this`, unnamed in the engine map): the three sums
/// are formed first, then stored to `result` through the x87 stack. Returns `result`.
pub fn vec3_add(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let (a, b) = (this.addr(), other.addr());
    let mut sums = [0u32; 3];
    for (axis, slot) in (0u32..).zip(sums.iter_mut()) {
        let offset = 4 * axis;
        *slot = x87_store32(x87_add(
            x87_load32(e.mem.u32(b.wrapping_add(offset))),
            x87_m32(e.mem.u32(a.wrapping_add(offset))),
        ));
    }
    for (axis, bits) in (0u32..).zip(sums) {
        e.mem
            .set_u32(result.addr().wrapping_add(4 * axis), x87_quiet_bits(bits));
    }
    result
}

// Typed from 00b0cff0
/// `CVec3::operator*` by a scalar (`this * scalar`, unnamed in the engine map): the three
/// products are formed first, then stored to `result` through the x87 stack. Returns `result`.
pub fn vec3_scale(e: &mut Engine, this: Ptr, result: Ptr, scalar: f32) -> Ptr {
    let a = this.addr();
    let mut products = [0u32; 3];
    for (axis, slot) in (0u32..).zip(products.iter_mut()) {
        let offset = 4 * axis;
        *slot = x87_store32(x87_mul(
            x87_load32(scalar.to_bits()),
            x87_m32(e.mem.u32(a.wrapping_add(offset))),
        ));
    }
    for (axis, bits) in (0u32..).zip(products) {
        e.mem
            .set_u32(result.addr().wrapping_add(4 * axis), x87_quiet_bits(bits));
    }
    result
}

// Typed from 00b0d040
/// Fills the texture names record `out` (unnamed in the engine map): `+0` the engine's name
/// string's text (`CTreeEngine` `+0x24`), `+4` the number of leaf textures (the 0x54-byte
/// entries of the leaf info's vector at `CTreeEngine` `+0xA4`) and `+8` an array of their file
/// name texts (`entry +0x14`; null with none), `+0xC` the number of frond textures (the
/// 0x2C-byte entries of the frond engine's vector at `+0x50`) and `+0x10` an array of their
/// names (`00b0d490`), `+0x18` the projected shadow's map name (`+0x24` of it) and `+0x14` the
/// composite file name (`+0x18` of the embedded coordinates), the last two only when the
/// tree has those.
pub fn texture_names(e: &mut Engine, this: Ptr, out: u32) {
    let base = this.addr();
    let engine = e.mem.u32(base);
    let name = string_text(e, engine.wrapping_add(0x24));
    e.mem.set_u32(out, name);
    let leaf_vector = engine.wrapping_add(0xa4);
    let leaf_count = vector_len(e, leaf_vector, 0x54);
    e.mem.set_u32(out.wrapping_add(4), leaf_count);
    if e.mem.u32(out.wrapping_add(4)) > 0 {
        let size = e.mem.u32(out.wrapping_add(4)).saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.mem.set_u32(out.wrapping_add(8), block);
        let mut index = 0u32;
        while index < vector_len(e, leaf_vector, 0x54) {
            let entry = vector_at(e, leaf_vector, index, 0x54);
            let text = string_text(e, entry.wrapping_add(0x14));
            let names = e.mem.u32(out.wrapping_add(8));
            e.mem.set_u32(names.wrapping_add(index << 2), text);
            index += 1;
        }
    } else {
        e.mem.set_u32(out.wrapping_add(8), 0);
    }
    let frond_engine = e.mem.u32(base.wrapping_add(FROND_ENGINE));
    let frond_count = vector_len(e, frond_engine.wrapping_add(0x50), 0x2c);
    e.mem.set_u32(out.wrapping_add(0xc), frond_count);
    if e.mem.u32(out.wrapping_add(0xc)) > 0 {
        let size = e.mem.u32(out.wrapping_add(0xc)).saturating_mul(4);
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        e.mem.set_u32(out.wrapping_add(0x10), block);
        let mut index = 0u32;
        while index < e.mem.u32(out.wrapping_add(0xc)) {
            let text = typed_call!(
                FAMILY,
                0x00b0_d490,
                frond_texture_name(e, Ptr::new(frond_engine), index)
            );
            let names = e.mem.u32(out.wrapping_add(0x10));
            e.mem.set_u32(names.wrapping_add(index << 2), text);
            index += 1;
        }
    } else {
        e.mem.set_u32(out.wrapping_add(0x10), 0);
    }
    let shadow = e.mem.u32(base.wrapping_add(PROJECTED_SHADOW));
    if shadow != 0 {
        let text = string_text(e, shadow.wrapping_add(0x24));
        e.mem.set_u32(out.wrapping_add(0x18), text);
    }
    let embedded = e.mem.u32(base.wrapping_add(EMBEDDED_TEX_COORDS));
    if embedded != 0 {
        let text = string_text(e, embedded.wrapping_add(0x18));
        e.mem.set_u32(out.wrapping_add(0x14), text);
    }
}

// Typed from 00b0d490
/// The file name text of frond texture `index` (unnamed in the engine map; `this` the frond
/// engine): the string at the start of the entry (0x2C bytes) of the vector at `+0x50`, through
/// the checked index.
pub fn frond_texture_name(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let entry = vector_at(e, this.addr().wrapping_add(0x50), index, 0x2c);
    string_text(e, entry)
}

// Typed from 00b0d5f0
/// The horizontal billboard's corners (unnamed in the engine map): for a tree with a horizontal
/// billboard (`+0x6D`) the four corners of the tree sizes' x/y rectangle, at the height
/// `(z0 + z1) * [01011588]`, go to the 12 floats at `+0x70` in the order `(x1, y1)`, `(x0, y1)`,
/// `(x0, y0)`, `(x1, y0)` (each float copied through the x87 stack).
pub fn horizontal_billboard_corners(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(HORIZONTAL_BILLBOARD)) == 0 {
        return;
    }
    let sizes = e.mem.u32(base.wrapping_add(TREE_SIZES));
    let quiet = |e: &Engine, offset: u32| x87_quiet_bits(e.mem.u32(sizes.wrapping_add(offset)));
    let (x0, y0, z0) = (quiet(e, 0), quiet(e, 4), quiet(e, 8));
    let (x1, y1, z1) = (quiet(e, 0xc), quiet(e, 0x10), quiet(e, 0x14));
    let half: f64 = e.global(HALF);
    let height = x87_store32(x87_mul(x87_add(x87_load32(z0), x87_m32(z1)), half));
    let corners = [(x1, y1), (x0, y1), (x0, y0), (x1, y0)];
    for (corner, (x, y)) in (0u32..).zip(corners) {
        let at = base.wrapping_add(0x70).wrapping_add(12 * corner);
        e.mem.set_u32(at, x87_quiet_bits(x));
        e.mem.set_u32(at.wrapping_add(4), x87_quiet_bits(y));
        e.mem.set_u32(at.wrapping_add(8), x87_quiet_bits(height));
    }
}

// Typed from 00b0d500
/// Read user-data strings until the next tag ends the chunk. The reference translation
/// omits the temporary string's cleanup on a guest exception.
pub fn parse_user_data(e: &mut Engine, this: Ptr, access: Ptr) {
    let mut tag = e.call(0x00b3_ed80, &args![access]).u32();
    loop {
        if tag == 19002 {
            e.with_stack(0x1c, |e, text| {
                e.call(0x00b3_ee40, &args![access, text]);
                let characters = string_text(e, text.addr());
                let copy = typed_call!(FAMILY, 0x00b0_d7c0, copy_string(e, characters));
                e.mem.set_u32(this.addr().wrapping_add(0x68), copy);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a730,
                    crate::forms::debug_string::tidy(e, text.addr(), true, 0u32)
                );
            });
        }
        tag = e.call(0x00b3_ed80, &args![access]).u32();
        if tag == 19001 {
            break;
        }
    }
}

// Typed from 00b0d7c0
/// A copy of the C string `text` in a new block (`cdecl`; unnamed in the engine map): the length
/// from `strlen`, a block of length + 1 bytes from the memory manager, `memcpy` of the
/// terminator too. Returns the block.
pub fn copy_string(e: &mut Engine, text: u32) -> u32 {
    let length = e.call(STRLEN, &args![text]).u32();
    let block = e
        .call(ALLOCATE, &args![MEMORY_MANAGER, length.wrapping_add(1)])
        .u32();
    e.call(MEMCPY, &args![block, text, length.wrapping_add(1)]);
    block
}

// Typed from 00b0dc10
/// `vector::clear` as `erase(begin, end)` (unnamed in the engine map): both iterators are made
/// through the checked constructor (`this` null or an end/begin outside the vector takes the
/// invalid-parameter path) and handed to `00b0e510` with a result slot.
pub fn clear_vector(e: &mut Engine, this: Ptr) {
    let vector = this.addr();
    let last = e.mem.u32(vector.wrapping_add(0x10));
    let end_proxy = checked_iterator(e, vector, last);
    let first = e.mem.u32(vector.wrapping_add(0x0c));
    let begin_proxy = checked_iterator(e, vector, first);
    e.with_stack(8, |e, slot| {
        e.call(
            0x00b0_e510,
            &args![this, slot, begin_proxy, first, end_proxy, last],
        );
    });
}

// Typed from 00b0dfb0
/// Constructs the collision-shape vector and links its iterator proxy back to the vector.
/// The translation omits the constructor's exception frame.
pub fn construct_shape_vector(e: &mut Engine, this: Ptr) -> Ptr {
    let proxy = e.call(0x0044_d670, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    e.call(0x00b0_e9c0, &args![this, 0u32]);
    this
}

// Typed from 00b0e090
/// `std::vector<SShape>::push_back` (unnamed in the engine map): with room (the size is
/// below the capacity, a vector that holds nothing has capacity 0) the element is constructed
/// at the end by `00b10990` (the position, a count of 1, `value`, the allocator at `+8` and two
/// byte flags; the second is an uninitialised stack byte in the exe and passed as 0 here) and
/// the end moves on by 0x1C; otherwise a checked end iterator and `value` go to the insert
/// `00b0e880`.
pub fn push_shape(e: &mut Engine, this: Ptr, value: Ptr) {
    let vector = this.addr();
    let size = vector_len(e, vector, 0x1c);
    let capacity = if e.mem.u32(vector.wrapping_add(0x0c)) == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(vector.wrapping_add(0x14))
            .wrapping_sub(e.mem.u32(vector.wrapping_add(0x0c))) as i32;
        (bytes / 0x1c) as u32
    };
    if size < capacity {
        let position = e.mem.u32(vector.wrapping_add(0x10));
        e.call(
            0x00b1_0990,
            &args![position, 1u32, value, vector.wrapping_add(8), 0u32, 0u32],
        );
        e.mem
            .set_u32(vector.wrapping_add(0x10), position.wrapping_add(0x1c));
    } else {
        let last = e.mem.u32(vector.wrapping_add(0x10));
        let proxy = checked_iterator(e, vector, last);
        e.with_stack(8, |e, slot| {
            e.call(0x00b0_e880, &args![this, slot, proxy, last, value]);
        });
    }
}

/// `std::vector<SShape>` iterator helpers of this unit: `operator++` (`00b0eb30`, 0x1C bytes
/// per step) and `operator*` (`00b0ebb0`) share the checked-iterator test.
///
/// An iterator is two words: the vector's proxy (`+0`, whose first word is the vector) and
/// the element pointer (`+4`). The test calls the invalid-parameter path when the proxy is
/// null or the pointer is not below the vector's end pointer (`+0x10`).
fn check_iterator_in_range(e: &mut Engine, iterator: u32) {
    let proxy = e.mem.u32(iterator);
    if proxy == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    // A null proxy reads the vector through address 0, as the exe does.
    let vector = if e.mem.u32(iterator) != 0 {
        e.mem.u32(proxy)
    } else {
        0
    };
    if e.mem.u32(iterator.wrapping_add(4)) >= e.mem.u32(vector.wrapping_add(0x10)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

// Typed from 00b0eb30
/// Checked `operator++` of the `std::vector<SShape>` iterator at `this`: the range check, then
/// the element pointer moves on by 0x1C bytes. Returns `this`.
pub fn shape_iterator_next(e: &mut Engine, this: Ptr) -> Ptr {
    check_iterator_in_range(e, this.addr());
    let position = e.mem.u32(this.addr().wrapping_add(4)).wrapping_add(0x1c);
    e.mem.set_u32(this.addr().wrapping_add(4), position);
    this
}

// Typed from 00b0ebb0
/// Checked `operator*` of the `std::vector` iterator at `this`: the range check, then the
/// element pointer.
pub fn shape_iterator_deref(e: &mut Engine, this: Ptr) -> u32 {
    check_iterator_in_range(e, this.addr());
    e.mem.u32(this.addr().wrapping_add(4))
}

// Typed from 00b0ec20
/// Checked `operator++` of the iterator of a vector of 4-byte elements at `this`: the range
/// check, then the element pointer moves on by 4. Returns `this`.
pub fn word_iterator_next(e: &mut Engine, this: Ptr) -> Ptr {
    check_iterator_in_range(e, this.addr());
    let position = e.mem.u32(this.addr().wrapping_add(4)).wrapping_add(4);
    e.mem.set_u32(this.addr().wrapping_add(4), position);
    this
}
