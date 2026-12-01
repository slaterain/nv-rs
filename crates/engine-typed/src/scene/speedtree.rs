//! SpeedTree's level of detail as each tree's per-frame update asks for it ([`super::trees`]): a
//! `CSpeedTreeRT`'s position, its level of detail (set `00b08480`, computed `00b08200`, read
//! `00b08440`), the discrete branch level for a level (`00b08530`), the branch and leaf level counts
//! (`00b086f0`, `00b08710`) and the tree an instance was made from (`00b051e0`); the tree engine's
//! level from the camera's distance (`CTreeEngine::ComputeLod` `00b2bd40` over `CVec3::Distance`
//! `00b04d40`); the geometry record the update fills (`00b029f0` with its parts `00b02b70`,
//! `00b02c90`, `00b02dc0`, and its destructor `00b02ac0` with theirs `00b02c10`, `00b02d40`,
//! `00b02e00`); and the leaf shader data's angle table (`00bb39e0`).
//!
//! A `CSpeedTreeRT` holds its tree engine (`CTreeEngine`, +0) and, for an instance, its instance
//! data (+0x34: the tree it was made from at +0, its position at +4, its level of detail at +0x10).
//! The engine keeps the position it computes from (+4), the level (+0x14), the far and near
//! distances (+0x40, +0x44) and the branch and leaf level counts (+0x78, +0xd8).
//!
//! **Floats.** The distance and the level are x87 arithmetic between float stores, done here
//! through engine-core's x87 steps (each rounds to the running control word's precision, as the
//! exe's instruction does on that thread, with the x87's choice of NaN); floats the exe only moves
//! through the x87 are copied with a signalling NaN quieted. The public functions' C++ `try`
//! blocks (`ComputeLodLevel`'s) have nothing left under them that throws: the level and the
//! distance are this module's own arithmetic.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::FAMILY;
use crate::{crt, speedtree as speedtree_family};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub,
};
use engine_core::{typed_call, Engine};

/// A `CSpeedTreeRT`'s tree engine (+0) and instance data (+0x34); the instance data's position (+4)
/// and level of detail (+0x10).
const ENGINE: u32 = 0;
const INSTANCE: u32 = 0x34;
const INSTANCE_PARENT: u32 = 0;
const INSTANCE_POSITION: u32 = 4;
const INSTANCE_LOD: u32 = 0x10;
/// The tree engine's position (+4), level of detail (+0x14), far and near distances (+0x40,
/// +0x44) and its branch and leaf level counts (+0x78, +0xd8: words, read as their low half).
const ENGINE_POSITION: u32 = 4;
const ENGINE_LOD: u32 = 0x14;
const ENGINE_FAR: u32 = 0x40;
const ENGINE_NEAR: u32 = 0x44;
const ENGINE_BRANCH_LEVELS: u32 = 0x78;
const ENGINE_LEAF_LEVELS: u32 = 0xd8;
/// The camera position every tree's distance is taken from (`CVec3` at `011f8e9c`).
const CAMERA_POSITION: u32 = 0x011f_8e9c;
/// The message `SetLodLevel` reports a level outside 0..1 with (`010a5094`).
const BAD_LOD_MESSAGE: u32 = 0x010a_5094;
/// The constants the exe compares and stores: the doubles 0.0 (`01012060`), 1.0 (`01012070`) and
/// -1.0 (`0101a6b0`), the float -1.0 (`01012054`).
const ZERO: f64 = 0.0;
const ONE: f64 = 1.0;
const NO_LEVEL: f64 = -1.0;
const MINUS_ONE_FLOAT: u32 = 0xbf80_0000;
/// The approximate square root's bias (`CVec3::Distance`): half the float exponent bias, shifted.
const SQRT_BIAS: u32 = 0x1fc0_0000;
/// The leaf shader data's angle table (+8) and its length in floats (0xc0).
const ANGLE_TABLE: u32 = 8;
const ANGLE_TABLE_LEN: u32 = 0xc0;

fn instance(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(INSTANCE))
}

fn engine(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(ENGINE))
}

// Typed from 00b065e0
/// `CSpeedTreeRT`'s position setter (unnamed in the engine map; `thiscall(this, x, y, z)`, `RET
/// 0xc`): the three floats, copied through the x87, into the instance data's position, or the
/// engine's when there is no instance data.
pub fn set_position(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let t = this.addr();
    let words = [x, y, z].map(|v| x87_quiet_bits(v.to_bits()));
    let data = instance(e, t);
    let target = if data != 0 {
        data.wrapping_add(INSTANCE_POSITION)
    } else {
        engine(e, t).wrapping_add(ENGINE_POSITION)
    };
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(target.wrapping_add(4 * i), word);
    }
}

// Typed from 00b08480
/// `CSpeedTreeRT::SetLodLevel` (Xbox PDB; `thiscall(this, lod)`, `RET 4`): a level from 0 to 1, ends
/// included, goes into the instance data's level (or the engine's without instance data); a level
/// below 0, above 1 or unordered is reported through `SetError`.
pub fn set_lod_level(e: &mut Engine, this: Ptr, lod: f32) {
    let t = this.addr();
    let level = x87_load32(lod.to_bits());
    // `FCOMP 0.0; TEST AH, 1`: below or unordered is the error; `FCOMP 1.0; TEST AH, 0x41; JP`:
    // above (or unordered) is too.
    if !(level >= ZERO) || level > ONE {
        typed_call!(
            speedtree_family::FAMILY,
            0x00b0_9270,
            speedtree_family::speedtreert::set_error(e, BAD_LOD_MESSAGE)
        );
        return;
    }
    let word = x87_quiet_bits(lod.to_bits());
    let data = instance(e, t);
    if data != 0 {
        e.mem.set_u32(data.wrapping_add(INSTANCE_LOD), word);
    } else {
        let tree = engine(e, t);
        e.mem.set_u32(tree.wrapping_add(ENGINE_LOD), word);
    }
}

// Typed from 00b08440
/// `CSpeedTreeRT::GetLodLevel` (Xbox PDB; `thiscall(this)`, `ST0`): the instance data's level, or the
/// engine's without instance data (through a float local: a signalling NaN comes back quiet).
pub fn get_lod_level(e: &mut Engine, this: Ptr) -> f32 {
    let t = this.addr();
    let data = instance(e, t);
    let word = if data != 0 {
        e.mem.u32(data.wrapping_add(INSTANCE_LOD))
    } else {
        e.mem.u32(engine(e, t).wrapping_add(ENGINE_LOD))
    };
    f32::from_bits(x87_quiet_bits(word))
}

// Typed from 00b08200
/// `CSpeedTreeRT::ComputeLodLevel` (Xbox PDB; `thiscall(this)`): with instance data, the engine's
/// position and level are saved (the level through the x87), the instance's position is lent to the
/// engine (word copies), the engine computes the level ([`compute_lod`]), which the instance keeps;
/// then the engine's level and position are put back. Without instance data the engine computes its
/// own and the answer is dropped.
pub fn compute_lod_level(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let tree = engine(e, t);
    let data = instance(e, t);
    if data == 0 {
        typed_call!(FAMILY, 0x00b2_bd40, compute_lod(e, Ptr::new(tree)));
        return;
    }
    let position = tree.wrapping_add(ENGINE_POSITION);
    let saved = [0u32, 4, 8].map(|i| e.mem.u32(position.wrapping_add(i)));
    let saved_lod = x87_quiet_bits(e.mem.u32(tree.wrapping_add(ENGINE_LOD)));
    for i in [0u32, 4, 8] {
        let word = e.mem.u32(data.wrapping_add(INSTANCE_POSITION + i));
        e.mem.set_u32(position.wrapping_add(i), word);
    }
    let lod = typed_call!(FAMILY, 0x00b2_bd40, compute_lod(e, Ptr::new(tree)));
    e.mem.set_u32(
        data.wrapping_add(INSTANCE_LOD),
        x87_quiet_bits(lod.to_bits()),
    );
    e.mem.set_u32(tree.wrapping_add(ENGINE_LOD), saved_lod);
    for (i, word) in [0u32, 4, 8].into_iter().zip(saved) {
        e.mem.set_u32(position.wrapping_add(i), word);
    }
}

// Typed from 00b2bd40
/// `CTreeEngine::ComputeLod` (Xbox PDB; `thiscall(this)`, `ST0`): the distance from the camera
/// ([`distance`]) stored as a float, then `1 - (distance - near) / (far - near)` stored as the
/// engine's level: above 1 it becomes 1, below 0 it becomes 0 (a NaN stays). Answers the level.
pub fn compute_lod(e: &mut Engine, this: Ptr) -> f32 {
    let t = this.addr();
    let d = typed_call!(
        FAMILY,
        0x00b0_4d40,
        distance(
            e,
            Ptr::new(CAMERA_POSITION),
            Ptr::new(t.wrapping_add(ENGINE_POSITION))
        )
    );
    let d = x87_quiet_bits(d.to_bits());
    let near = x87_m32(e.mem.u32(t.wrapping_add(ENGINE_NEAR)));
    let numerator = x87_sub(x87_load32(d), near);
    let far = x87_load32(e.mem.u32(t.wrapping_add(ENGINE_FAR)));
    let denominator = x87_sub(far, near);
    let level = x87_store32(x87_sub(ONE, x87_div(numerator, denominator)));
    let lod = t.wrapping_add(ENGINE_LOD);
    let value = x87_load32(level);
    // `FLD1` / `FLDZ` stored: 1.0 and +0.0.
    let level = if value > ONE {
        1.0f32.to_bits()
    } else if value < ZERO {
        0
    } else {
        level
    };
    e.mem.set_u32(lod, level);
    f32::from_bits(x87_quiet_bits(level))
}

// Typed from 00b04d40
/// `CVec3::Distance` (Xbox PDB; `thiscall(this, other)`, `RET 4`, `ST0`): the squared differences
/// `other - this` per axis (z, y, x), summed as the x87 stack adds them, stored as a float; the
/// distance is that float's bits shifted right (arithmetically) with `0x1fc00000` added, the exe's
/// approximate square root.
pub fn distance(e: &mut Engine, this: Ptr, other: Ptr) -> f32 {
    let (a, b) = (this.addr(), other.addr());
    let square = |e: &Engine, axis: u32| {
        let d = x87_sub(
            x87_m32(e.mem.u32(b.wrapping_add(axis))),
            x87_load32(e.mem.u32(a.wrapping_add(axis))),
        );
        // The difference is worked out twice and multiplied: the same value both times.
        x87_mul(d, d)
    };
    let (z, y, x) = (square(e, 8), square(e, 4), square(e, 0));
    let sum = x87_store32(x87_add(z, x87_add(y, x)));
    // `SAR` by one: the sign bit kept.
    let root = (sum >> 1) | (sum & 0x8000_0000);
    f32::from_bits(x87_quiet_bits(root.wrapping_add(SQRT_BIAS)))
}

// Typed from 00b08530
/// `CSpeedTreeRT::GetDiscreteBranchLodLevel` (Xbox PDB; `thiscall(this, lod)`, `RET 4`): a level of
/// exactly -1 means the tree's own ([`get_lod_level`]); then `(1 - lod) * levels` truncated
/// (`_ftol2`), one less when that is the level count itself.
pub fn discrete_branch_lod_level(e: &mut Engine, this: Ptr, lod: f32) -> u16 {
    let mut lod = lod.to_bits();
    if x87_load32(lod) == NO_LEVEL {
        let own = typed_call!(FAMILY, 0x00b0_8440, get_lod_level(e, this));
        lod = x87_quiet_bits(own.to_bits());
    }
    let levels = i32::from(typed_call!(FAMILY, 0x00b0_86f0, branch_lod_levels(e, this)));
    let value = x87_mul(x87_sub(ONE, x87_load32(lod)), f64::from(levels));
    let whole = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    let level = crt::low_half(crt::low_word(whole));
    if i32::from(i16::from_ne_bytes(level.to_ne_bytes())) == levels {
        level.wrapping_sub(1)
    } else {
        level
    }
}

// Typed from 00b086f0
/// `CSpeedTreeRT::GetNumBranchLodLevels` (Xbox PDB; `thiscall(this)`): the engine's branch level
/// count.
pub fn branch_lod_levels(e: &mut Engine, this: Ptr) -> u16 {
    let tree = engine(e, this.addr());
    e.mem.u16(tree.wrapping_add(ENGINE_BRANCH_LEVELS))
}

// Typed from 00b08710
/// `CSpeedTreeRT`'s leaf level count (unnamed in the engine map; `thiscall(this)`): the engine's.
pub fn leaf_lod_levels(e: &mut Engine, this: Ptr) -> u16 {
    let tree = engine(e, this.addr());
    e.mem.u16(tree.wrapping_add(ENGINE_LEAF_LEVELS))
}

// Typed from 00b051e0
/// The tree an instance was made from (unnamed in the engine map; `thiscall(this)`): the instance
/// data's first word, or null without instance data.
pub fn instance_parent(e: &mut Engine, this: Ptr) -> Ptr {
    let data = instance(e, this.addr());
    if data == 0 {
        return Ptr::NULL;
    }
    Ptr::new(e.mem.u32(data.wrapping_add(INSTANCE_PARENT)))
}

/// The float -1.0 the parts' constructors store (`FLD`/`FSTP` of the float at `01012054`).
fn minus_one() -> u32 {
    MINUS_ONE_FLOAT
}

// Typed from 00b029f0
/// The geometry record's constructor (`SGeometry`, 0x134 bytes; `thiscall(this)`, answers `this`):
/// the branch and frond parts (+0, +0x3c: [`indexed_new`]) with their alphas (+0x38, +0x74) at -1,
/// the two leaf parts (+0x78, +0xb4: [`leaf_new`]) and the three billboard parts (+0xf0, +0x104,
/// +0x118: [`billboard_new`]). The exe's unwinding frame for a part that throws has nothing to
/// unwind: no part's constructor throws.
pub fn geometry_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(FAMILY, 0x00b0_2b70, indexed_new(e, this));
    e.mem.set_u32(t.wrapping_add(0x38), minus_one());
    typed_call!(FAMILY, 0x00b0_2b70, indexed_new(e, this.byte_add(0x3c)));
    e.mem.set_u32(t.wrapping_add(0x74), minus_one());
    for part in [0x78, 0xb4] {
        typed_call!(FAMILY, 0x00b0_2c90, leaf_new(e, this.byte_add(part)));
    }
    for part in [0xf0, 0x104, 0x118] {
        typed_call!(FAMILY, 0x00b0_2dc0, billboard_new(e, this.byte_add(part)));
    }
    this
}

// Typed from 00b02ac0
/// The geometry record's destructor (`thiscall(this)`): the parts' destructors in the reverse order
/// of their construction (billboards +0x118, +0x104, +0xf0; leaves +0xb4, +0x78; the frond and the
/// branch parts +0x3c, +0).
pub fn geometry_drop(e: &mut Engine, this: Ptr) {
    for part in [0x118, 0x104, 0xf0] {
        typed_call!(FAMILY, 0x00b0_2e00, billboard_drop(e, this.byte_add(part)));
    }
    for part in [0xb4, 0x78] {
        typed_call!(FAMILY, 0x00b0_2d40, leaf_drop(e, this.byte_add(part)));
    }
    typed_call!(FAMILY, 0x00b0_2c10, indexed_drop(e, this.byte_add(0x3c)));
    typed_call!(FAMILY, 0x00b0_2c10, indexed_drop(e, this));
}

/// Words cleared at the given offsets.
fn clear(e: &mut Engine, at: u32, offsets: &[u32]) {
    for o in offsets {
        e.mem.set_u32(at.wrapping_add(*o), 0);
    }
}

// Typed from 00b02b70
/// The indexed geometry part's constructor (0x38 bytes; `thiscall(this)`, answers `this`): -1 at +0,
/// the halves +4 and +0x10 and the words +8, +0xc, +0x14 to +0x34 zero.
pub fn indexed_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, u32::MAX);
    e.mem.set_u16(t.wrapping_add(4), 0);
    clear(e, t, &[8, 0xc]);
    e.mem.set_u16(t.wrapping_add(0x10), 0);
    clear(
        e,
        t,
        &[0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34],
    );
    this
}

// Typed from 00b02c90
/// The leaf geometry part's constructor (0x3c bytes; `thiscall(this)`, answers `this`): the byte at
/// +0 zero, the alpha +4 at -1, -1 at +8, the half +0xc and the words +0x10 to +0x38 zero.
pub fn leaf_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u8(t, 0);
    e.mem.set_u32(t.wrapping_add(4), minus_one());
    e.mem.set_u32(t.wrapping_add(8), u32::MAX);
    e.mem.set_u16(t.wrapping_add(0xc), 0);
    clear(
        e,
        t,
        &[
            0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 0x38,
        ],
    );
    this
}

// Typed from 00b02dc0
/// The billboard geometry part's constructor (0x14 bytes; `thiscall(this)`, answers `this`): the
/// byte at +0 zero, the words +4 and +8 zero, the alpha +0xc at -1, the half +0x10 zero.
pub fn billboard_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u8(t, 0);
    clear(e, t, &[4, 8]);
    e.mem.set_u32(t.wrapping_add(0xc), minus_one());
    e.mem.set_u16(t.wrapping_add(0x10), 0);
    this
}

// Typed from 00b02e00
/// The billboard part's destructor (`thiscall(this)`): its words +4 and +8 cleared.
pub fn billboard_drop(e: &mut Engine, this: Ptr) {
    clear(e, this.addr(), &[4, 8]);
}

// Typed from 00b02d40
/// The leaf part's destructor (`thiscall(this)`): its pointers cleared in the exe's order (+0x10,
/// +0x14, +0x18, +0x24 to +0x30, +0x1c, +0x20, +0x34, +0x38).
pub fn leaf_drop(e: &mut Engine, this: Ptr) {
    clear(
        e,
        this.addr(),
        &[
            0x10, 0x14, 0x18, 0x24, 0x28, 0x2c, 0x30, 0x1c, 0x20, 0x34, 0x38,
        ],
    );
}

// Typed from 00b02c10
/// The indexed part's destructor (`thiscall(this)`): its pointers cleared in the exe's order (+0x14
/// to +0x34, +8, +0xc).
pub fn indexed_drop(e: &mut Engine, this: Ptr) {
    clear(
        e,
        this.addr(),
        &[0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x30, 0x34, 8, 0xc],
    );
}

// Typed from 00bb39e0
/// The leaf shader data's angle update (unnamed in the engine map; `thiscall(this, angles, count)`,
/// `RET 8`): with angles, a table (+8) and a count, the first `count` floats (at most 0xc0) are
/// copied into the table (`memcpy`) and the rest of its 0xc0 cleared (`memset`).
pub fn set_leaf_angles(e: &mut Engine, this: Ptr, angles: u32, count: u32) {
    let t = this.addr();
    if angles == 0 {
        return;
    }
    let table = e.mem.u32(t.wrapping_add(ANGLE_TABLE));
    if table == 0 || count == 0 {
        return;
    }
    let count = count.min(ANGLE_TABLE_LEN);
    let bytes = count * 4;
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, table, angles, bytes)
    );
    if count < ANGLE_TABLE_LEN {
        let table = e.mem.u32(t.wrapping_add(ANGLE_TABLE));
        let rest = (ANGLE_TABLE_LEN - count) * 4;
        typed_call!(
            crt::FAMILY,
            0x00ec_61c0,
            crt::mem::memset(e, table.wrapping_add(bytes), 0, rest)
        );
    }
}

// Typed from 00b08610
/// The discrete leaf level of a level of detail (unnamed in the engine map; `thiscall(this, lod)`,
/// `RET 4`): a level of exactly -1 means the tree's own ([`get_lod_level`], stored back as a float);
/// `(1 - lod) * n` (`FLD1; FSUBRP; FIMUL`) truncated by an inline `FISTP` under the chopping control
/// word, where `n` is the leaf level count ([`leaf_lod_levels`]) plus one while the discrete leaf flag
/// (`011f8b78`) is set; a level equal to `n` is pulled back by one.
pub fn discrete_leaf_lod_level(e: &mut Engine, this: Ptr, lod: f32) -> u16 {
    let mut lod = lod.to_bits();
    // `FCOMP qword -1.0; TEST AH, 0x44; JP`: only an ordered equality asks for the tree's own.
    if x87_load32(lod) == NO_LEVEL {
        let own = typed_call!(FAMILY, 0x00b0_8440, get_lod_level(e, this));
        lod = x87_store32(f64::from(own));
    }
    let levels = u32::from(typed_call!(FAMILY, 0x00b0_8710, leaf_lod_levels(e, this)));
    let count = if e.mem.u8(DISCRETE_LEAF_FLAG) != 0 {
        levels + 1
    } else {
        levels
    };
    let value = x87_mul(x87_sub(ONE, x87_load32(lod)), f64::from(count));
    let level = fistp_chop(value).to_le_bytes();
    let level = u16::from_le_bytes([level[0], level[1]]);
    if u32::from(level) == count {
        level.wrapping_sub(1)
    } else {
        level
    }
}

/// A `CLeafGeometry`'s fields: the wind engine (+4), the leaf vertex pointers (+0x10, their first
/// entry the vertex table), the word at +0xc, the texture and rocking group counts (+8, +0x1c, 16-bit
/// words), the vertex program table (+0x18), the origins (+0x20), the dimensions (+0x24), the level
/// count (+0x28, a 16-bit word) and the levels (+0x2c, 0x44 bytes each).
const LEAF_WIND: u32 = 4;
const LEAF_TEXTURES: u32 = 8;
const LEAF_WORD_C: u32 = 0xc;
const LEAF_VERTEXES: u32 = 0x10;
const LEAF_PROGRAM_TABLE: u32 = 0x18;
const LEAF_ROCKING_GROUPS: u32 = 0x1c;
const LEAF_ORIGINS: u32 = 0x20;
const LEAF_DIMENSIONS: u32 = 0x24;
const LEAF_LEVEL_COUNT: u32 = 0x28;
const LEAF_LEVELS: u32 = 0x2c;
/// The discrete leaf level flag byte (`011f8b78`).
const DISCRETE_LEAF_FLAG: u32 = 0x011f_8b78;

/// The `CSpeedTreeRT`'s leaf geometry (+8).
const LEAF_GEOMETRY: u32 = 8;

// Typed from 00b28e40
/// A leaf level's record (unnamed in the engine map; `thiscall(this, out, level, a, b, c)`, `RET
/// 0x14`; the last three not read): with the levels, the level below their count, the vertex
/// pointers, the dimensions, the origins, the wind engine and the word at +0xc all there, the
/// level's 15 words copied into `out` (`REP MOVSD`, forwards), its first byte set to 1 and its third
/// word to the level.
pub fn leaf_lod_record(e: &mut Engine, this: Ptr, out: Ptr, level: u16, _a: u32, _b: u32, _c: u32) {
    let t = this.addr();
    let levels = e.mem.u32(t.wrapping_add(LEAF_LEVELS));
    if levels == 0
        || i32::from(level) >= i32::from(e.mem.u16(t.wrapping_add(LEAF_LEVEL_COUNT)))
        || e.mem.u32(t.wrapping_add(LEAF_VERTEXES)) == 0
        || e.mem.u32(t.wrapping_add(LEAF_DIMENSIONS)) == 0
        || e.mem.u32(t.wrapping_add(LEAF_ORIGINS)) == 0
        || e.mem.u32(t.wrapping_add(LEAF_WIND)) == 0
        || e.mem.u32(t.wrapping_add(LEAF_WORD_C)) == 0
    {
        return;
    }
    let record = (u32::from(level) * 0x44).wrapping_add(e.mem.u32(t.wrapping_add(LEAF_LEVELS)));
    let o = out.addr();
    for i in 0..15u32 {
        let word = e.mem.u32(record.wrapping_add(4 * i));
        e.mem.set_u32(o.wrapping_add(4 * i), word);
    }
    e.mem.set_u8(o, 1);
    e.mem.set_u32(o.wrapping_add(8), u32::from(level));
}

/// `SUB; SAR 2`: the signed distance from `from` to `to` in words, as the word the exe stores.
fn words_between(to: u32, from: u32) -> u32 {
    let bytes = i32::from_ne_bytes(to.wrapping_sub(from).to_ne_bytes());
    u32::from_ne_bytes((bytes >> 2).to_ne_bytes())
}

// Typed from 00b27870
/// The leaf geometry's vertex program table filled (unnamed in the engine map; `thiscall(this, out)`,
/// `RET 4`): with a table (+0x18), vertex pointers (+0x10) whose first is not null, `textures *
/// rocking groups` blocks of 0x80 bytes copied (`memcpy`) from that first entry into the table and
/// the words from the table to the copy's end stored to `*out` (`SAR 2` of the byte distance, the
/// table read afresh). Answers the table (read afresh).
pub fn vertex_program_table(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let t = this.addr();
    let table = e.mem.u32(t.wrapping_add(LEAF_PROGRAM_TABLE));
    let blocks = u32::from(e.mem.u16(t.wrapping_add(LEAF_ROCKING_GROUPS)))
        .wrapping_mul(u32::from(e.mem.u16(t.wrapping_add(LEAF_TEXTURES))));
    let words = blocks << 5;
    let vertexes = e.mem.u32(t.wrapping_add(LEAF_VERTEXES));
    if table != 0
        && vertexes != 0
        && e.mem.u32(vertexes) != 0
        && e.mem.u32(t.wrapping_add(LEAF_PROGRAM_TABLE)) != 0
    {
        let source = e.mem.u32(e.mem.u32(t.wrapping_add(LEAF_VERTEXES)));
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, table, source, words << 2)
        );
        let end = table.wrapping_add(words.wrapping_mul(4));
        let now = e.mem.u32(t.wrapping_add(LEAF_PROGRAM_TABLE));
        e.mem.set_u32(out.addr(), words_between(end, now));
    }
    e.mem.u32(t.wrapping_add(LEAF_PROGRAM_TABLE))
}

// Typed from 00b08af0
/// The leaf billboard table (unnamed in the engine map; `thiscall(this, out)`, `RET 4`): the leaf
/// geometry's [`vertex_program_table`]. The exe's C++ `try` around it has nothing under it that throws.
pub fn leaf_billboard_table(e: &mut Engine, this: Ptr, out: Ptr) -> u32 {
    let geometry = e.mem.u32(this.addr().wrapping_add(LEAF_GEOMETRY));
    typed_call!(
        FAMILY,
        0x00b2_7870,
        vertex_program_table(e, Ptr::new(geometry), out)
    )
}
