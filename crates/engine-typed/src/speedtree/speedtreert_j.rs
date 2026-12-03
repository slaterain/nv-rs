//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native, ninth group:
//! `Compute` and the memory form of `LoadTree`, the two largest tree functions.
//!
//! The family runs on both thread kinds, so every float step goes through engine-core's x87
//! helpers in the exe's order, rounded at the running thread's precision, and a float copied
//! through the x87 stack is quieted.

use super::FAMILY;
use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const ENGINE: u32 = 0x00;
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_GEOMETRY: u32 = 0x08;
const LIGHTING_ENGINE: u32 = 0x0C;
const WIND_ENGINE: u32 = 0x10;
const LEAF_LOD_METHOD: u32 = 0x18;
const LEAF_TRANSITION_FACTOR: u32 = 0x28;
const FROND_LEVEL: u32 = 0x3C;
const TREE_SIZES: u32 = 0x40;
const TREE_COMPUTED: u32 = 0x45;
const BRANCH_WIND_LEVEL: u32 = 0x48;
const EMBEDDED_TEX_COORDS: u32 = 0x4C;
const PROJECTED_SHADOW: u32 = 0x50;
const COLLISION_OBJECTS: u32 = 0x58;
const FROND_ENGINE: u32 = 0x5C;
const FROND_GEOMETRY: u32 = 0x60;
const NUM_FROND_LOD_LEVELS: u32 = 0x64;

/// The statics: the frond engine `Compute` sets, the byte it hands to the frond texture set-up,
/// the flag a tree file's chunk 22000 sets, the wind matrices' span and the leaf-transition
/// factor a leaf lod method of 2 falls back to.
const CURRENT_FROND_ENGINE: u32 = 0x011f_8c00;
const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;
const TREE_FILE_FLAG: u32 = 0x011f_8c04;
const WIND_MATRIX_SPAN: u32 = 0x011f_8d84;
const LEAF_TRANSITION_FACTOR_FALLBACK: u32 = 0x0101_6248;

/// `MemoryManager::Allocate`'s manager singleton and `Deallocate`, `memcpy`, the empty
/// destructor, the string tidy, the formatting and the vector clear.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
const MEMCPY: u32 = 0x00ec_44d0;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
const STRING_TIDY: u32 = 0x0044_a730;
const FORMAT_STRING: u32 = 0x00b1_8860;
const CLEAR_BYTE_VECTOR: u32 = 0x0065_7f60;

/// The function names the try blocks report under and the catch formats (the exe's C strings).
const NAME_COMPUTE: u32 = 0x010a_4980;
const NAME_LOAD_TREE: u32 = 0x010a_4aec;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;
/// The second `Compute`'s error message.
const COMPUTE_TWICE_ERROR: u32 = 0x010a_4998;

/// A word read as a signed integer (the same bits).
#[inline]
fn signed(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

/// The low word of an integer, as the exe stores a `WORD`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

/// `FLD dword` then `FSTP dword`: a float copied through the x87 stack (a signalling NaN
/// quieted).
#[inline]
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// `FSTP dword`: the x87 value rounded to the float at `at`.
#[inline]
fn fstp(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u32(at, x87_store32(value));
}

/// The bits an argument push of the float at `addr` (`FLD`, `FSTP [ESP]`) leaves.
#[inline]
fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// `SetError`'s formatted message: the format and its words formatted into a string in a local,
/// its text stored as the error and the string tidied.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1c, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = if e.mem.u32(text.addr().wrapping_add(0x18)) >= 0x10 {
            e.mem.u32(text.addr().wrapping_add(4))
        } else {
            text.addr().wrapping_add(4)
        };
        typed_call!(
            FAMILY,
            0x00b0_9270,
            super::speedtreert_g::set_error(e, characters)
        );
        e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
    });
}

/// The two catch blocks of a public `CSpeedTreeRT` function, whose name is the C string `name`:
/// a `std::exception` reported with its `what()` (virtual `+4`), anything else as an unknown one.
#[cold]
fn report_caught(e: &mut Engine, thrown: Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, &[CAUGHT_FAILED_FORMAT, name, what]);
        }
        None => set_error_formatted(e, &[CAUGHT_UNKNOWN_FORMAT, name]),
    }
}

/// The exe's try states around `body`, reporting a caught exception through `SetError` and going
/// on to the continuation.
#[inline]
fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

// Typed from 00b044a0
/// `CSpeedTreeRT::Compute` (Xbox PDB): once only (a second call reports through `SetError`).
/// Sets the static frond engine, seeds and computes the tree engine (the leaf-lod float from
/// `+0x24`), the frond engine, copies the frond lod count, builds the leaf tables, the wind
/// matrices and the leaf geometry, hands the embedded texture coordinates to the leaf and frond
/// geometry, optionally runs the geometry's `00b2ed70` pass, applies `matrix` (when not null)
/// to the geometries and collision objects, takes the extents of the geometries into the tree
/// sizes (the largest distance of the box corners from the origin, doubled, at `+0x18`),
/// computes the projected shadow's texture coordinates when there is one, and marks the tree
/// computed. Returns the computed flag.
pub fn compute(e: &mut Engine, this: Ptr, matrix: Ptr, seed: u32, flag: bool) -> u8 {
    speedtree_try(e, NAME_COMPUTE, |e| {
        let tree = this.addr();
        if e.mem.u8(tree.wrapping_add(TREE_COMPUTED)) == 0 {
            let frond_engine = e.mem.u32(tree.wrapping_add(FROND_ENGINE));
            e.set_global(CURRENT_FROND_ENGINE, frond_engine);
            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
            e.call(0x00b2_c0c0, &args![engine, seed]);
            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
            let leaf_float = pushed_float(e, tree.wrapping_add(0x24));
            e.call(0x00b2_af80, &args![engine, leaf_float]);
            let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
            let frond_geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
            let frond_engine = e.mem.u32(tree.wrapping_add(FROND_ENGINE));
            e.call(0x00b1_8fd0, &args![frond_engine, frond_geometry, lighting]);
            let frond_geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
            let levels = e.mem.u16(frond_geometry.wrapping_add(0x20));
            e.mem
                .set_u16(tree.wrapping_add(NUM_FROND_LOD_LEVELS), levels);
            // The leaf info (`CTreeEngine` +0x94, `SIdvLeafInfo`) keeps a vector of 0x54-byte
            // entries at `+0x10` of it.
            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
            let entries = engine.wrapping_add(0xA4);
            let bytes = signed(
                e.mem
                    .u32(entries.wrapping_add(0x10))
                    .wrapping_sub(e.mem.u32(entries.wrapping_add(0x0C))),
            );
            e.call(0x00b3_cf40, &args![engine.wrapping_add(0x94), bytes / 0x54]);
            let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
            // `CLightingEngine` +0x38 is `m_eLeafLightingMethod` (Xbox PDB).
            if e.mem.u32(lighting.wrapping_add(0x38)) == 1 {
                typed_call!(
                    FAMILY,
                    0x00b0_8cc0,
                    super::speedtreert_c::compute_leaf_static_lighting(e, this)
                );
            }
            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
            let wind = e.mem.u32(tree.wrapping_add(WIND_ENGINE));
            e.call(0x00b3_7510, &args![wind, engine.wrapping_add(0x10C)]);
            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
            let leaf_info = engine.wrapping_add(0x94);
            let large_percent = e.mem.u32(engine.wrapping_add(0xEC));
            let leaf_count = e.mem.u32(engine.wrapping_add(0xD8));
            let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
            e.call(
                0x00b2_8480,
                &args![leaf_geometry, low16(leaf_count), large_percent, leaf_info],
            );
            let embedded = e.mem.u32(tree.wrapping_add(EMBEDDED_TEX_COORDS));
            if embedded != 0 {
                let mut index = 0i32;
                while index < signed(e.mem.u32(embedded)) {
                    let entries = e.mem.u32(embedded.wrapping_add(4));
                    let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
                    e.call(
                        0x00b2_8720,
                        &args![
                            leaf_geometry,
                            index,
                            entries.wrapping_add((index as u32) << 5)
                        ],
                    );
                    index += 1;
                }
                let mut index = 0i32;
                while index < signed(e.mem.u32(embedded.wrapping_add(0x10))) {
                    let entries = e.mem.u32(embedded.wrapping_add(0x14));
                    let flag_byte = e.global::<u8>(FROND_TEXTURE_FLAG);
                    let frond_geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
                    let frond_engine = e.mem.u32(tree.wrapping_add(FROND_ENGINE));
                    e.call(
                        0x00b1_c6d0,
                        &args![
                            frond_engine,
                            frond_geometry,
                            index,
                            entries.wrapping_add((index as u32) << 5),
                            flag_byte
                        ],
                    );
                    index += 1;
                }
            }
            if flag {
                let geometry = e.mem.u32(tree.wrapping_add(BRANCH_GEOMETRY));
                e.call(0x00b2_ed70, &args![geometry, 0u32]);
                let geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
                e.call(0x00b2_ed70, &args![geometry, 0u32]);
            }
            if !matrix.is_null() {
                e.with_stack(0x40, |e, local| {
                    e.call(0x00b3_ccb0, &args![local]);
                    e.call(MEMCPY, &args![local, matrix, 0x40u32]);
                    let geometry = e.mem.u32(tree.wrapping_add(BRANCH_GEOMETRY));
                    typed_call!(
                        FAMILY,
                        0x00b2_fc50,
                        super::indexedgeometry::transform_coords(e, Ptr::new(geometry), local)
                    );
                    let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
                    e.call(0x00b2_8280, &args![leaf_geometry, local]);
                    let geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
                    typed_call!(
                        FAMILY,
                        0x00b2_fc50,
                        super::indexedgeometry::transform_coords(e, Ptr::new(geometry), local)
                    );
                    let collision = e.mem.u32(tree.wrapping_add(COLLISION_OBJECTS));
                    if collision != 0 {
                        typed_call!(
                            FAMILY,
                            0x00b0_4db0,
                            super::speedtreert_e::transform_collision_shapes(
                                e,
                                Ptr::new(collision),
                                local
                            )
                        );
                    }
                });
            }
            // The two extents: the minimum at `+0`, the maximum at `+0x18`, 0x18 bytes each.
            e.with_stack(0x30, |e, extents| {
                e.call(0x00b3_c930, &args![extents]);
                let geometry = e.mem.u32(tree.wrapping_add(BRANCH_GEOMETRY));
                e.call(0x00b2_fa30, &args![geometry, extents]);
                let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
                e.call(0x00b2_7910, &args![leaf_geometry, extents]);
                let geometry = e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
                e.call(0x00b2_fa30, &args![geometry, extents]);
                let sizes = e.mem.u32(tree.wrapping_add(TREE_SIZES));
                e.call(MEMCPY, &args![sizes, extents, 0xCu32]);
                let sizes = e.mem.u32(tree.wrapping_add(TREE_SIZES));
                e.call(
                    MEMCPY,
                    &args![
                        sizes.wrapping_add(0xC),
                        extents.addr().wrapping_add(0x18),
                        0xCu32
                    ],
                );
                // The farthest of the four corners of the box's x/y rectangle,
                // `(+0|+0xC, +4|+0x10)`, from the origin; the exe measures a corner again when it
                // keeps it.
                let best = e.with_stack(0x18, |e, scratch| {
                    let origin = scratch.addr();
                    let corner = origin.wrapping_add(0xC);
                    let measure = |e: &mut Engine, x: u32, y: u32| {
                        let sizes = e.mem.u32(tree.wrapping_add(TREE_SIZES));
                        copy_float(e, corner, sizes.wrapping_add(x));
                        copy_float(e, corner.wrapping_add(4), sizes.wrapping_add(y));
                        e.mem.set_f32(corner.wrapping_add(8), 0.0);
                        e.call(0x00b0_4d40, &args![origin, corner]).f32()
                    };
                    let mut best = x87_quiet(measure(e, 0, 4));
                    for (x, y) in [(0u32, 0x10u32), (0xC, 4), (0xC, 0x10)] {
                        let distance = measure(e, x, y);
                        // `FCOMPP`: the new corner replaces the best unless best > distance.
                        best = if best > distance {
                            x87_quiet(best)
                        } else {
                            x87_quiet(measure(e, x, y))
                        };
                    }
                    best
                });
                let sizes = e.mem.u32(tree.wrapping_add(TREE_SIZES));
                let best = f64::from(best);
                fstp(e, sizes.wrapping_add(0x18), x87_add(best, best));
                e.call(
                    TRIVIAL_DESTRUCTOR,
                    &args![extents.addr().wrapping_add(0x18)],
                );
                e.call(TRIVIAL_DESTRUCTOR, &args![extents]);
            });
            if e.mem.u32(tree.wrapping_add(PROJECTED_SHADOW)) != 0 {
                typed_call!(
                    FAMILY,
                    0x00b0_cdd0,
                    super::speedtreert_d::compute_self_shadow_tex_coords(e, this)
                );
            }
            typed_call!(
                FAMILY,
                0x00b0_d5f0,
                super::speedtreert_d::horizontal_billboard_corners(e, this)
            );
            e.mem.set_u8(tree.wrapping_add(TREE_COMPUTED), 1);
        } else {
            typed_call!(
                FAMILY,
                0x00b0_9270,
                super::speedtreert_g::set_error(e, COMPUTE_TWICE_ERROR)
            );
        }
    });
    e.mem.u8(this.addr().wrapping_add(TREE_COMPUTED))
}

// Typed from 00b059e0
/// `CSpeedTreeRT::LoadTree` (Xbox PDB), the memory form (unnamed in the engine map): wraps
/// `size` bytes at `data` in a `CTreeFileAccess` (`00b06090`), lets the engine check the header
/// (`CTreeEngine::Parse`, `00b2b550`), then reads chunk tags until the data ends or a tag is
/// unknown, handing each to its parser: 8000 the lighting engine (`00b2a940`), 9000 lod info,
/// 10000, 11000 wind info, 12000 collision objects, 13000 the frond engine (`00b18340`), 15000,
/// 16000 and 16013 the tree engine (`00b2d090`, `00b2d2e0`, `00b2daf0`), 16014 a float into
/// `+0x28`, 18000, 19000 user data, 20000, 21000 and 21001 floats into the wind engine's
/// `+0x3C` and `+0x40`, and 22000 a byte flag. Then the three lighting methods are set again
/// from the lighting engine (`SetBranchLightingMethod` and its two siblings), the branch wind
/// level and the frond level are refreshed, a leaf lod method of 2 becomes 1 with the transition
/// factor from `01016248`, and the wind matrices are set up. Returns 1 when the engine accepted
/// the header.
pub fn load_tree_from_memory(e: &mut Engine, this: Ptr, data: u32, size: u32) -> u8 {
    let mut loaded = 0u8;
    // The `CTreeFileAccess` (0x1c bytes: the index and the 0x18-byte byte vector).
    e.with_stack(0x1c, |e, access| {
        let tree = this.addr();
        // The exe's state 1: the access object is built and not yet being destroyed. A throw
        // then destroys it before the catch block runs.
        let access_alive = std::cell::Cell::new(false);
        try_catch(
            e,
            |e| {
                let _: Ptr = typed_call!(
                    FAMILY,
                    0x00b0_6090,
                    construct_memory_access(e, access, data, size as i32)
                );
                access_alive.set(true);
                let engine = e.mem.u32(tree.wrapping_add(ENGINE));
                if e.call(0x00b2_b550, &args![engine, access]).bool() {
                    let at_end = |e: &Engine| {
                        let vector = access.addr().wrapping_add(4);
                        let length = e
                            .mem
                            .u32(vector.wrapping_add(0x10))
                            .wrapping_sub(e.mem.u32(vector.wrapping_add(0x0C)));
                        e.mem.u32(access.addr()) >= length
                    };
                    if !at_end(e) {
                        let mut done = false;
                        let mut tag = e.call(0x00b3_ed80, &args![access]).i32();
                        while !done {
                            let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
                            let engine = e.mem.u32(tree.wrapping_add(ENGINE));
                            match tag {
                                8000 => {
                                    e.call(0x00b2_a940, &args![lighting, access]);
                                }
                                9000 => {
                                    e.call(0x00b0_92a0, &args![this, access]);
                                }
                                11000 => {
                                    e.call(0x00b0_97e0, &args![this, access]);
                                }
                                10000 => {
                                    e.call(0x00b0_9960, &args![this, access]);
                                }
                                12000 => {
                                    e.call(0x00b0_a490, &args![this, access]);
                                }
                                13000 => {
                                    let frond_engine = e.mem.u32(tree.wrapping_add(FROND_ENGINE));
                                    e.call(0x00b1_8340, &args![frond_engine, access]);
                                }
                                15000 => {
                                    e.call(0x00b2_d090, &args![engine, access]);
                                }
                                16000 => {
                                    e.call(0x00b2_d2e0, &args![engine, access]);
                                }
                                16013 => {
                                    e.call(0x00b2_daf0, &args![engine, access]);
                                }
                                16014 => {
                                    let value = e.call(0x00b3_ed20, &args![access]).f32();
                                    e.mem.set_u32(
                                        tree.wrapping_add(0x28),
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                18000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_cd40,
                                        super::speedtreert_d::parse_projected_shadow(
                                            e, this, access
                                        )
                                    );
                                }
                                19000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_d500,
                                        super::speedtreert_d::parse_user_data(e, this, access)
                                    );
                                }
                                20000 => {
                                    e.call(0x00b0_d810, &args![this, access]);
                                }
                                21000 => {
                                    let value = e.call(0x00b3_ed20, &args![access]).f32();
                                    let wind = e.mem.u32(tree.wrapping_add(WIND_ENGINE));
                                    e.mem.set_u32(
                                        wind.wrapping_add(0x3C),
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                21001 => {
                                    let value = e.call(0x00b3_ed20, &args![access]).f32();
                                    let wind = e.mem.u32(tree.wrapping_add(WIND_ENGINE));
                                    e.mem.set_u32(
                                        wind.wrapping_add(0x40),
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                22000 => {
                                    let flag = typed_call!(
                                        FAMILY,
                                        0x00b0_6180,
                                        super::speedtreert_a::parse_bool(e, access)
                                    );
                                    e.set_global(TREE_FILE_FLAG, u8::from(flag));
                                }
                                _ => done = true,
                            }
                            if at_end(e) {
                                done = true;
                            } else {
                                tag = e.call(0x00b3_ed80, &args![access]).i32();
                            }
                        }
                    }
                    let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
                    let method = e.mem.u32(lighting);
                    typed_call!(
                        FAMILY,
                        0x00b0_6660,
                        super::speedtreert_a::set_branch_lighting_method(e, this, method)
                    );
                    let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
                    let method = e.mem.u32(lighting.wrapping_add(0x38));
                    typed_call!(
                        FAMILY,
                        0x00b0_6810,
                        super::speedtreert_a::set_leaf_lighting_method(e, this, method)
                    );
                    let lighting = e.mem.u32(tree.wrapping_add(LIGHTING_ENGINE));
                    let method = e.mem.u32(lighting.wrapping_add(0x78));
                    typed_call!(
                        FAMILY,
                        0x00b0_69c0,
                        super::speedtreert_a::set_frond_lighting_method(e, this, method)
                    );
                    let engine = e.mem.u32(tree.wrapping_add(ENGINE));
                    let level = e.mem.i32(engine.wrapping_add(0x108));
                    e.mem.set_i32(tree.wrapping_add(BRANCH_WIND_LEVEL), level);
                    let frond_engine = e.mem.u32(tree.wrapping_add(FROND_ENGINE));
                    let frond_level = e.call(0x00b1_8300, &args![frond_engine]).i32();
                    e.mem.set_i32(tree.wrapping_add(FROND_LEVEL), frond_level);
                    if e.mem.u32(tree.wrapping_add(LEAF_LOD_METHOD)) == 2 {
                        e.mem.set_u32(tree.wrapping_add(LEAF_LOD_METHOD), 1);
                        let factor =
                            x87_quiet_bits(e.global::<u32>(LEAF_TRANSITION_FACTOR_FALLBACK));
                        e.mem
                            .set_u32(tree.wrapping_add(LEAF_TRANSITION_FACTOR), factor);
                    }
                    let span = e.global::<u16>(WIND_MATRIX_SPAN);
                    let wind = e.mem.u32(tree.wrapping_add(WIND_ENGINE));
                    e.call(0x00b3_7570, &args![wind, 0u32, span]);
                    loaded = 1;
                }
                access_alive.set(false);
                // The access object's destructor, inlined: the vector's clear, then its block
                // freed.
                e.call(CLEAR_BYTE_VECTOR, &args![access.addr().wrapping_add(4)]);
                let block = e.mem.u32(access.addr().wrapping_add(4));
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
            },
            |e, thrown| {
                if access_alive.get() {
                    typed_call!(FAMILY, 0x00b0_61e0, destruct_memory_access(e, access));
                }
                report_caught(e, thrown, NAME_LOAD_TREE);
            },
        );
    });
    loaded
}

// Typed from 00b06090
/// Build the file access object's byte vector and copy the source through its checked index.
pub fn construct_memory_access(e: &mut Engine, this: Ptr, data: u32, size: i32) -> Ptr {
    let vector = this.addr().wrapping_add(4);
    e.mem.set_u32(this.addr(), 0);
    e.call(0x0065_7b50, &args![vector]);
    e.call(0x00b0_e200, &args![vector, size, 0u32]);
    for index in 0..size {
        let index = index as u32;
        let destination = super::branch::vector_at(e, vector, index, 1);
        let byte = e.mem.u8(data.wrapping_add(index));
        e.mem.set_u8(destination, byte);
    }
    this
}

// Typed from 00b061e0
/// Clear the access vector, then release the block left in its proxy field.
pub fn destruct_memory_access(e: &mut Engine, this: Ptr) {
    let vector = this.addr().wrapping_add(4);
    e.call(CLEAR_BYTE_VECTOR, &args![vector]);
    let proxy = e.mem.u32(vector);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, proxy]);
}
