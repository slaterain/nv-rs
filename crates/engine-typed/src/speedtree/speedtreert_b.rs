//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`): a batch of its wind,
//! level-of-detail, static and geometry members, native.
//!
//! The tree object stays in guest memory where the game made it. `CSpeedTreeRT` is 0xA0 bytes: its
//! tree engine at `+0`, the branch, leaf and wind engines at `+4`, `+8`, `+0x10`, the shared
//! instance count at `+0x30`, the instance data at `+0x34`, the computed flag at `+0x45`, the frond
//! geometry at `+0x60` and the frond level count at `+0x64`.
//!
//! **Floats.** Every float moved through the x87 goes through engine-core's helpers: a float the
//! exe only copies is quieted as the x87 quiets it, and the discrete frond level's `(1 - level) *
//! count` runs through [`x87_sub`] and [`x87_mul`], so it rounds at the running thread's precision
//! (24 bits on main, 53 on the others) exactly as the exe does.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet_bits, x87_sub};
use engine_core::{args, typed_call, Engine};

/// `CSpeedTreeRT`'s fields read here (Xbox PDB).
const ENGINE: u32 = 0x00;
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_GEOMETRY: u32 = 0x08;
const WIND_ENGINE: u32 = 0x10;
const INSTANCE_REF_COUNT: u32 = 0x30;
const INSTANCE_DATA: u32 = 0x34;
const TREE_COMPUTED: u32 = 0x45;
const FROND_GEOMETRY: u32 = 0x60;
const NUM_FROND_LOD_LEVELS: u32 = 0x64;

/// The tree engine's branch geometry (`+0x5C`).
const ENGINE_BRANCH_GEOMETRY: u32 = 0x5c;

/// The statics: the wind matrices' count and array (`011f8d84`: a word, then the array pointer), the
/// discrete leaf level flag (`011f8b78`).
const WIND_MATRIX_SPAN: u32 = 0x011f_8d84;
const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;

/// `CSpeedTreeRT::SetError` (`00b09270`, `cdecl`, the message).
const SET_ERROR: u32 = 0x00b0_9270;
/// The wind engine's local matrices setter and the geometry's wind computation.
const SET_LOCAL_MATRICES: u32 = 0x00b3_7570;
const COMPUTE_WIND: u32 = 0x00b3_0800;
/// `CSpeedTreeRT::GetLodLevel` (`00b08440`), the C runtime's `_ftol2` (`00ec62c0`) and the engine's
/// two-float setter (`00b2bdc0`).
const GET_LOD_LEVEL: u32 = 0x00b0_8440;
const FTOL2: u32 = 0x00ec_62c0;
const SET_TWO_FLOATS: u32 = 0x00b2_bdc0;
/// The vectors' clears (`00ac2f70`, `0044a0a0`), the wind indices' clear (`00b0dc10`), the leaf
/// geometry's update (`00b28ed0`) and the branch geometry's destructor (`00b2e9c0`).
const CLEAR_VECTOR: u32 = 0x00ac_2f70;
const CLEAR_STRING_VECTOR: u32 = 0x0044_a0a0;
const CLEAR_WIND_INDICES: u32 = 0x00b0_dc10;
const UPDATE_LEAF_GEOMETRY: u32 = 0x00b2_8ed0;
const DESTROY_BRANCH_GEOMETRY: u32 = 0x00b2_e9c0;
/// `MemoryManager::Deallocate` (`00aa4060`) and its singleton (`011f6238`).
const DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// The double -1 the level-of-detail code compares a level with (`0101a6b0`).
const NO_LEVEL: u32 = 0x0101_a6b0;

/// The low word of a word.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

/// The low byte of a word.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low8(value: u32) -> u8 {
    value as u8
}

/// `FLD dword; FSTP dword`: the float at `value` stored at `at`, a signalling NaN quieted.
#[inline]
fn store_float(e: &mut Engine, at: u32, value: f32) {
    e.mem.set_u32(at, x87_quiet_bits(value.to_bits()));
}

/// The tree engine of a tree.
#[inline]
fn engine(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(ENGINE))
}

/// The wind engine of a tree.
#[inline]
fn wind_engine(e: &Engine, this: u32) -> u32 {
    e.mem.u32(this.wrapping_add(WIND_ENGINE))
}

// Typed from 00b07490
/// Stores a float (through the x87 stack) at the engine's `+0xCC`; nothing happens when the tree has
/// no engine (unnamed in the engine map).
pub fn store_engine_cc(e: &mut Engine, this: Ptr, value: f32) {
    let engine = engine(e, this.addr());
    if engine != 0 {
        store_float(e, engine.wrapping_add(0xcc), value);
    }
}

// Typed from 00b074c0
/// Stores a float (through the x87 stack) at the engine's `+0xD0`; nothing happens when the tree has
/// no engine (unnamed in the engine map).
pub fn store_engine_d0(e: &mut Engine, this: Ptr, value: f32) {
    let engine = engine(e, this.addr());
    if engine != 0 {
        store_float(e, engine.wrapping_add(0xd0), value);
    }
}

// Typed from 00b074f0
/// The leaf wind method: `m_eLeafMethod` (Xbox PDB, `+0x10`) of the wind engine.
pub fn leaf_wind_method(e: &mut Engine, this: Ptr) -> u32 {
    let wind = wind_engine(e, this.addr());
    e.mem.u32(wind.wrapping_add(0x10))
}

// Typed from 00b07510
/// `CSpeedTreeRT::SetLeafWindMethod` (Xbox PDB): before `Compute`, stores the method in the wind
/// engine (`+0x10`) and sets the leaf geometry's vertex-weighting flag (`+1`: the method is not 2);
/// afterwards reports through `SetError`.
pub fn set_leaf_wind_method(e: &mut Engine, this: Ptr, method: u32) {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(TREE_COMPUTED)) == 0 {
        let wind = wind_engine(e, t);
        e.mem.set_u32(wind.wrapping_add(0x10), method);
        let geometry = e.mem.u32(t.wrapping_add(LEAF_GEOMETRY));
        e.mem
            .set_u8(geometry.wrapping_add(1), u8::from(method != 2));
    } else {
        e.call(SET_ERROR, &args![0x010a_4e40u32]);
    }
}

// Typed from 00b076c0
/// The branch wind method: `m_eBranchMethod` (Xbox PDB, `+8`) of the wind engine.
pub fn branch_wind_method(e: &mut Engine, this: Ptr) -> u32 {
    let wind = wind_engine(e, this.addr());
    e.mem.u32(wind.wrapping_add(8))
}

/// The shared part of `SetBranchWindMethod` and `SetFrondWindMethod`: before `Compute`, a method of
/// 2 while the wind engine's method at `method_offset` is 1 clears the geometry's valid flag
/// (`+0x12`) and runs its wind computation (`00b30800`, level 0); then the method is stored in the
/// wind engine, the geometry's `+8` flag becomes "the method is not 2" and its wind method (`+0x14`)
/// the method. Afterwards `SetError` gets `message`.
fn set_geometry_wind_method(
    e: &mut Engine,
    this: u32,
    geometry_field: u32,
    method_offset: u32,
    method: u32,
    message: u32,
) {
    if e.mem.u8(this.wrapping_add(TREE_COMPUTED)) == 0 {
        if method == 2 {
            let wind = wind_engine(e, this);
            if e.mem.u32(wind.wrapping_add(method_offset)) == 1 {
                let geometry = e.mem.u32(this.wrapping_add(geometry_field));
                e.mem.set_u8(geometry.wrapping_add(0x12), 0);
                let geometry = e.mem.u32(this.wrapping_add(geometry_field));
                e.call(COMPUTE_WIND, &args![geometry, 0u32]);
            }
        }
        let wind = wind_engine(e, this);
        e.mem.set_u32(wind.wrapping_add(method_offset), method);
        let geometry = e.mem.u32(this.wrapping_add(geometry_field));
        e.mem
            .set_u8(geometry.wrapping_add(8), u8::from(method != 2));
        let geometry = e.mem.u32(this.wrapping_add(geometry_field));
        e.mem.set_u32(geometry.wrapping_add(0x14), method);
    } else {
        e.call(SET_ERROR, &args![message]);
    }
}

// Typed from 00b076e0
/// `CSpeedTreeRT::SetBranchWindMethod` (Xbox PDB): see [`set_geometry_wind_method`] (the branch
/// geometry, the wind engine's `+8`; the error message at `010a4ea8`).
pub fn set_branch_wind_method(e: &mut Engine, this: Ptr, method: u32) {
    set_geometry_wind_method(e, this.addr(), BRANCH_GEOMETRY, 8, method, 0x010a_4ea8);
}

// Typed from 00b078e0
/// The frond wind method: `m_eFrondMethod` (Xbox PDB, `+0xC`) of the wind engine.
pub fn frond_wind_method(e: &mut Engine, this: Ptr) -> u32 {
    let wind = wind_engine(e, this.addr());
    e.mem.u32(wind.wrapping_add(0xc))
}

// Typed from 00b07900
/// `CSpeedTreeRT::SetFrondWindMethod` (Xbox PDB): see [`set_geometry_wind_method`] (the frond
/// geometry, the wind engine's `+0xC`; the error message at `010a4f10`).
pub fn set_frond_wind_method(e: &mut Engine, this: Ptr, method: u32) {
    set_geometry_wind_method(e, this.addr(), FROND_GEOMETRY, 0xc, method, 0x010a_4f10);
}

// Typed from 00b07db0
/// A static function (`cdecl`, one word): `00b07f20` on the static at `011f8d84` with the low 16
/// bits of the argument (unnamed in the engine map).
pub fn set_num_wind_matrices(e: &mut Engine, value: u16) {
    typed_call!(
        FAMILY,
        0x00b0_7f20,
        resize_wind_matrices(e, Ptr::new(WIND_MATRIX_SPAN), value)
    );
}

// Typed from 00b07f20
/// Rebuilds the array of 0x40-byte matrices when its count changes. Every call resets all
/// requested matrices to the identity, including those in a retained array. As in the translation,
/// unwinding a throwing replacement matrix constructor omits the original array cleanup.
pub fn resize_wind_matrices(e: &mut Engine, this: Ptr, count: u16) {
    let table = this.addr();
    let array_field = table.wrapping_add(4);
    let matrix_size = 0x40;
    if e.mem.u16(table) != count {
        let old = e.mem.u32(array_field);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
        e.mem.set_u16(table, count);
        let size = u32::from(count) * matrix_size;
        let array = e.call(0x00aa_3e40, &args![MEMORY_MANAGER, size]).u32();
        if array != 0 {
            for index in 0..u32::from(count) {
                e.call(0x00b3_ccb0, &args![array.wrapping_add(index * matrix_size)]);
            }
        }
        e.mem.set_u32(array_field, array);
    }
    for index in 0..u32::from(count) {
        let array = e.mem.u32(array_field);
        e.call(0x00b3_ccd0, &args![array.wrapping_add(index * matrix_size)]);
    }
}

// Typed from 00b08050
/// `CSpeedTreeRT::SetLocalMatrices` (Xbox PDB): before `Compute`, when `first + count - 1` is below
/// the matrix count word at `011f8d84`, hands both to the wind engine's `SetLocalMatrices`
/// (`00b37570`); otherwise reports through `SetError` (a range error, or that the tree is already
/// computed).
pub fn set_local_matrices(e: &mut Engine, this: Ptr, first: u32, count: u32) {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(TREE_COMPUTED)) == 0 {
        let limit = u32::from(e.global::<u16>(WIND_MATRIX_SPAN));
        if first.wrapping_add(count).wrapping_sub(1) < limit {
            let wind = wind_engine(e, t);
            e.call(SET_LOCAL_MATRICES, &args![wind, first, count]);
        } else {
            e.call(SET_ERROR, &args![0x010a_5034u32]);
        }
    } else {
        e.call(SET_ERROR, &args![0x010a_4ff0u32]);
    }
}

// Typed from 00b084f0
/// A static function (`cdecl`, one word): stores the low byte of the argument at `011f8b78`
/// (unnamed in the engine map).
pub fn set_discrete_leaf_flag(e: &mut Engine, value: u32) {
    e.set_global(DISCRETE_LEAF_LOD_FLAG, low8(value));
}

// Typed from 00b08500
/// Hands two floats (through the x87 stack) to the engine's `00b2bdc0` (unnamed in the engine map).
pub fn set_two_engine_floats(e: &mut Engine, this: Ptr, first: f32, second: f32) {
    let engine = engine(e, this.addr());
    e.call(
        SET_TWO_FLOATS,
        &args![
            engine,
            x87_quiet_bits(first.to_bits()),
            x87_quiet_bits(second.to_bits())
        ],
    );
}

// Typed from 00b08730
/// `m_usNumFrondLodLevels` (Xbox PDB, `+0x64`) of the tree (unnamed in the engine map).
pub fn frond_lod_levels(e: &mut Engine, this: Ptr) -> u16 {
    e.mem.u16(this.addr().wrapping_add(NUM_FROND_LOD_LEVELS))
}

// Typed from 00b085a0
/// `CSpeedTreeRT::GetDiscreteFrondLodLevel` (Xbox PDB): a level of exactly -1 means the tree's own
/// (`00b08440`); then `(1 - level) * levels` (the frond level count, [`frond_lod_levels`]) through
/// `_ftol2`, one less when that is the level count itself.
pub fn discrete_frond_lod_level(e: &mut Engine, this: Ptr, level: f32) -> u16 {
    let mut level = level.to_bits();
    let sentinel: f64 = e.global(NO_LEVEL);
    if x87_load32(level) == sentinel {
        level = e.call(GET_LOD_LEVEL, &args![this]).f32().to_bits();
    }
    let count = u32::from(typed_call!(FAMILY, 0x00b0_8730, frond_lod_levels(e, this)));
    let scaled = x87_mul(x87_sub(1.0, x87_load32(level)), f64::from(count));
    let mut discrete = low16(e.call(FTOL2, &args![scaled]).u32());
    let signed = i32::from(i16::from_ne_bytes(discrete.to_ne_bytes()));
    if signed == i32::from_ne_bytes(count.to_ne_bytes()) {
        discrete = discrete.wrapping_sub(1);
    }
    discrete
}

// Typed from 00b08750
/// Clears a vector of the branch geometry when the tree has one (unnamed in the engine map):
/// `00ac2f70` on the geometry's `+0x70` (`m_vColors` in the Xbox PDB).
pub fn clear_branch_colors(e: &mut Engine, this: Ptr) {
    let geometry = e.mem.u32(this.addr().wrapping_add(BRANCH_GEOMETRY));
    if geometry != 0 {
        e.call(CLEAR_VECTOR, &args![geometry.wrapping_add(0x70)]);
    }
}

// Typed from 00b08780
/// Clears the wind vectors of the branch geometry when the tree has one (unnamed in the engine
/// map): `0044a0a0` on its `+0x160` (`m_vWindWeights` in the Xbox PDB), then the clear of
/// `00b0dc10` on its `+0x178` (`m_vWindMatrixIndices`).
pub fn clear_branch_wind(e: &mut Engine, this: Ptr) {
    let geometry = e.mem.u32(this.addr().wrapping_add(BRANCH_GEOMETRY));
    if geometry != 0 {
        e.call(CLEAR_STRING_VECTOR, &args![geometry.wrapping_add(0x160)]);
        e.call(
            CLEAR_WIND_INDICES,
            &args![Ptr::<()>::new(geometry.wrapping_add(0x178))],
        );
    }
}

// Typed from 00b088b0
/// Runs `00b28ed0` on the leaf geometry when the tree has one (unnamed in the engine map).
pub fn update_leaf_geometry(e: &mut Engine, this: Ptr) {
    let geometry = e.mem.u32(this.addr().wrapping_add(LEAF_GEOMETRY));
    if geometry != 0 {
        e.call(UPDATE_LEAF_GEOMETRY, &args![geometry]);
    }
}

// Typed from 00b088d0
/// Deletes the branch geometry of a computed tree that has one, has no instance data and is the
/// only user of its shared count (unnamed in the engine map): the geometry's destructor
/// (`00b2e9c0`), its block freed (the exe's delete flag is the constant 1), the tree's pointer
/// cleared and the engine's branch-geometry pointer (`+0x5C`) cleared.
pub fn delete_branch_geometry(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(TREE_COMPUTED)) != 0
        && e.mem.u32(t.wrapping_add(BRANCH_GEOMETRY)) != 0
        && e.mem.u32(t.wrapping_add(INSTANCE_DATA)) == 0
    {
        let count = e.mem.u32(t.wrapping_add(INSTANCE_REF_COUNT));
        if e.mem.u32(count) == 1 {
            let geometry = e.mem.u32(t.wrapping_add(BRANCH_GEOMETRY));
            if geometry != 0 {
                e.call(DESTROY_BRANCH_GEOMETRY, &args![geometry]);
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, geometry]);
            }
            e.mem.set_u32(t.wrapping_add(BRANCH_GEOMETRY), 0);
            let engine = engine(e, t);
            if engine != 0 {
                e.mem
                    .set_u32(engine.wrapping_add(ENGINE_BRANCH_GEOMETRY), 0);
            }
        }
    }
}
