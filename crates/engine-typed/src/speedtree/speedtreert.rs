//! SpeedTreeRT's instance and file-loading routines, camera, lighting, wind and tree geometry
//! accessors. Floats follow the executable's x87 operations and stores at the running thread's
//! precision. The public catch-and-continue paths use the engine's C++ exception model.

use engine_core::abi::OneWord;
use std::cell::Cell;

use super::branch::copy_float;
use super::{
    basic_vectors, extents, frond_leaf_geometry, frondengine, geometry, geometry_storage,
    indexedgeometry, run_00b0eca0, run_00b32410, tree_file, FAMILY,
};
use crate::{crt, forms, image, scene};
use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::{Field, Ptr};
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet, x87_quiet_bits,
    x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The memory manager and its allocation and release methods.
pub(super) const ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const DEALLOCATE: u32 = 0x00aa_4060;
pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
const ALL_REF_COUNT: u32 = 0x011f_8b7c;
const CAMERA_POSITION: u32 = 0x011f_8e9c;
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
pub(super) const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;
const UNIQUE_TREES_LOCK: u32 = 0x011f_8bc4;
const UNIQUE_TREES: u32 = 0x011f_8bdc;
const ERROR_STRING: u32 = 0x011f_8ba4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const ENGINE_TRANSIENT_DATA_INTACT: u32 = 0x21;
const CURRENT_FROND_ENGINE: u32 = 0x011f_8c00;
pub(super) const FROND_TEXTURE_FLAG: u32 = 0x011f_8b79;
const TREE_FILE_FLAG: u32 = 0x011f_8c04;
const WIND_TIME: u32 = 0x011f_8d80;
const WIND_MATRIX_SPAN: u32 = 0x011f_8d84;
const EXCEPTION_CONSTRUCT: u32 = 0x00ec_78f1;
const STRERROR: u32 = 0x00ec_db42;
const EXCEPTION_THROW_INFO: u32 = 0x0116_f904;
const FILE_FINDER_GET_FILE: u32 = 0x00af_df20;
const LOAD_TREE_FAILED_FORMAT: u32 = 0x010a_4a6c;
const LOAD_TREE_UNKNOWN_MESSAGE: u32 = 0x010a_4a30;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;
const NAME_INSTANCE_CONSTRUCTOR: u32 = 0x010a_4954;
const NAME_COMPUTE: u32 = 0x010a_4980;
const NAME_MAKE_INSTANCE: u32 = 0x010a_49d8;
const NAME_LOAD_TREE: u32 = 0x010a_4aec;
const NAME_SET_TREE_SIZE: u32 = 0x010a_4b04;
const NAME_SET_BRANCH_LIGHTING_METHOD: u32 = 0x010a_4ba8;
const NAME_SET_LEAF_LIGHTING_METHOD: u32 = 0x010a_4c18;
const NAME_SET_FROND_LIGHTING_METHOD: u32 = 0x010a_4c88;
const NAME_SET_CAMERA: u32 = 0x010a_4d34;
const NAME_SET_TIME: u32 = 0x010a_4d98;
const NAME_SET_LEAF_ROCKING_STATE: u32 = 0x010a_4db0;
const NAME_SET_LEAF_WIND_METHOD: u32 = 0x010a_4e20;
const NAME_SET_BRANCH_WIND_METHOD: u32 = 0x010a_4e84;
const NAME_SET_FROND_WIND_METHOD: u32 = 0x010a_4eec;
const NAME_SET_WIND_STRENGTH: u32 = 0x010a_4f54;
const NAME_SET_NUM_WIND_MATRICES: u32 = 0x010a_4fa8;
const NAME_SET_LOCAL_MATRICES: u32 = 0x010a_4fcc;
const NAME_DELETE_BRANCH_GEOMETRY: u32 = 0x010a_50d0;
const NAME_COMPUTE_LEAF_STATIC_LIGHTING: u32 = 0x010a_5148;
const NAME_NOTIFY_ALL_TREES_OF_EVENT: u32 = 0x010a_5170;
const INVALID_PARAMETER: u32 = super::branch::INVALID_PARAMETER;

image! {
    /// `CSpeedTreeRT` (Xbox PDB), 0xA0 bytes on the PC as on the Xbox (no `std::vector` member).
    pub struct CSpeedTreeRT / TreeImage: 0xA0 {
        /// `m_pEngine` (Xbox PDB): the `CTreeEngine`.
        0x00 m_pEngine: Ptr = u32,
        /// `m_pBranchGeometry` (Xbox PDB): a `CIndexedGeometry`.
        0x04 m_pBranchGeometry: Ptr = u32,
        /// `m_pLeafGeometry` (Xbox PDB): a `CLeafGeometry`.
        0x08 m_pLeafGeometry: Ptr = u32,
        /// `m_pLightingEngine` (Xbox PDB): a `CLightingEngine`.
        0x0C m_pLightingEngine: Ptr = u32,
        /// `m_pWindEngine` (Xbox PDB): a `CWindEngine`.
        0x10 m_pWindEngine: Ptr = u32,
        /// `m_pSimpleBillboard` (Xbox PDB).
        0x14 m_pSimpleBillboard: Ptr = u32,
        /// `m_eLeafLodMethod` (Xbox PDB).
        0x18 m_eLeafLodMethod: u32,
        /// `m_fLeafLodTransitionRadius` (Xbox PDB).
        0x1C m_fLeafLodTransitionRadius: f32,
        /// `m_fLeafLodCurveExponent` (Xbox PDB).
        0x20 m_fLeafLodCurveExponent: f32,
        /// `m_fLeafSizeIncreaseFactor` (Xbox PDB).
        0x24 m_fLeafSizeIncreaseFactor: f32,
        /// `m_fLeafTransitionFactor` (Xbox PDB).
        0x28 m_fLeafTransitionFactor: f32,
        /// `m_pLeafLodSizeFactors` (Xbox PDB).
        0x2C m_pLeafLodSizeFactors: Ptr = u32,
        /// `m_pInstanceRefCount` (Xbox PDB): the count shared by every instance of a tree.
        0x30 m_pInstanceRefCount: Ptr = u32,
        /// `m_pInstanceData` (Xbox PDB): this instance's `STreeInstanceData`.
        0x34 m_pInstanceData: Ptr<STreeInstanceData> = u32,
        /// `m_pInstanceList` (Xbox PDB): the `SInstanceList` shared by the instances.
        0x38 m_pInstanceList: Ptr = u32,
        /// `m_nFrondLevel` (Xbox PDB).
        0x3C m_nFrondLevel: i32,
        /// `m_pTreeSizes` (Xbox PDB): the bounding box, six floats, and the size at `+0x18`.
        0x40 m_pTreeSizes: Ptr = u32,
        /// `m_ucTargetAlphaValue` (Xbox PDB).
        0x44 m_ucTargetAlphaValue: u8,
        /// `m_bTreeComputed` (Xbox PDB).
        0x45 m_bTreeComputed: u8,
        0x46 padding_46: [u8; 2],
        /// `m_nBranchWindLevel` (Xbox PDB).
        0x48 m_nBranchWindLevel: i32,
        /// `m_pEmbeddedTexCoords` (Xbox PDB): an `SEmbeddedTexCoords`.
        0x4C m_pEmbeddedTexCoords: Ptr = u32,
        /// `m_pProjectedShadow` (Xbox PDB): a `CProjectedShadow`.
        0x50 m_pProjectedShadow: Ptr = u32,
        /// `m_usNum360Billboards` (Xbox PDB).
        0x54 m_usNum360Billboards: u16,
        0x56 padding_56: [u8; 2],
        /// `m_pCollisionObjects` (Xbox PDB): an `SCollisionObjects`.
        0x58 m_pCollisionObjects: Ptr = u32,
        /// `m_pFrondEngine` (Xbox PDB): a `CFrondEngine`.
        0x5C m_pFrondEngine: Ptr = u32,
        /// `m_pFrondGeometry` (Xbox PDB): a `CIndexedGeometry`.
        0x60 m_pFrondGeometry: Ptr = u32,
        /// `m_usNumFrondLodLevels` (Xbox PDB).
        0x64 m_usNumFrondLodLevels: u16,
        0x66 padding_66: [u8; 2],
        /// `m_pUserData` (Xbox PDB).
        0x68 m_pUserData: Ptr = u32,
        /// `m_b360Billboard` (Xbox PDB).
        0x6C m_b360Billboard: u8,
        /// `m_bHorizontalBillboard` (Xbox PDB).
        0x6D m_bHorizontalBillboard: u8,
        0x6E padding_6e: [u8; 2],
        /// `m_afHorizontalCoords` (Xbox PDB): twelve floats.
        0x70 m_afHorizontalCoords: f32 = [f32; 12],
    }

    /// `STreeInstanceData` (Xbox PDB), 0x14 bytes.
    pub struct STreeInstanceData / InstanceImage: 0x14 {
        /// `m_pParent` (Xbox PDB): the tree this instance was made from.
        0x00 m_pParent: Ptr<CSpeedTreeRT> = u32,
        /// `m_cPosition` (Xbox PDB): three floats.
        0x04 m_cPosition: f32 = [f32; 3],
        /// `m_fLodLevel` (Xbox PDB).
        0x10 m_fLodLevel: f32,
    }
}

/// `MOV` and `MOVSD` word copies in increasing address order.
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for word in 0..count {
        let bits = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, bits);
    }
}

/// `FLD dword`, which quiets a signalling NaN before arithmetic.
pub(super) fn fld(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// An x87 arithmetic memory operand, which can still be signalling.
fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

/// `FSTP dword` at the running control word's rounding mode.
pub(super) fn fstp(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_u32(addr, x87_store32(value));
}

pub(super) fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// `FLD dimension; FMUL factor; FSTP dimension`.
fn scale_dimension(e: &mut Engine, dimension: u32, factor: u32) {
    let bits = x87_mul_store32(e.mem.u32(dimension), e.mem.u32(factor));
    e.mem.set_u32(dimension, bits);
}

fn throw_formatted<const N: usize>(e: &mut Engine, format: u32, arguments: [u32; N]) -> ! {
    e.with_stack(0x1C, |e, text| {
        typed_call!(
            FAMILY,
            0x00b1_8860,
            frondengine::format_string(
                e,
                text,
                Ptr::new(format),
                frondengine::FormatCall(arguments)
            )
        );
        let reserve = e.mem.u32(text.addr() + 0x18);
        let characters = if reserve >= 0x10 {
            e.mem.u32(text.addr() + 4)
        } else {
            text.addr() + 4
        };
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), characters);
            e.with_stack(0xC, |e, exception| {
                e.call(EXCEPTION_CONSTRUCT, &args![exception, slot]);
                // The exception holds its own copy of the text. The string is `LoadTree`'s own
                // local (its states 1 to 3, `00f23bc0`..`00f23bd3`), which the exe destroys when
                // the throw unwinds to `LoadTree`'s catch, before the catch block: here just
                // before the throw, in the same order of heap calls.
                typed_call!(
                    forms::FAMILY,
                    0x0044_a730,
                    forms::debug_string::tidy(e, text.addr(), true, 0)
                );
                e.call(CXX_THROW_EXCEPTION, &args![exception, EXCEPTION_THROW_INFO]);
            });
        });
    });
    unreachable!("_CxxThrowException does not return (00ec7894)")
}

pub(super) fn set_error_formatted<const N: usize>(
    e: &mut Engine,
    format: u32,
    arguments: [u32; N],
) {
    e.with_stack(0x1C, |e, text| {
        typed_call!(
            FAMILY,
            0x00b1_8860,
            frondengine::format_string(
                e,
                text,
                Ptr::new(format),
                frondengine::FormatCall(arguments)
            )
        );
        let characters = if e.mem.u32(text.addr() + 0x18) >= 0x10 {
            e.mem.u32(text.addr() + 4)
        } else {
            text.addr() + 4
        };
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, characters));
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, text.addr(), true, 0)
        );
    });
}

fn report_caught(e: &mut Engine, thrown: Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, CAUGHT_FAILED_FORMAT, [name, what]);
        }
        None => set_error_formatted(e, CAUGHT_UNKNOWN_FORMAT, [name]),
    }
}

pub(super) fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

pub(super) fn last_error_text(e: &mut Engine) -> u32 {
    let code = typed_call!(crt::FAMILY, 0x00ec_85e3, crt::math::errno(e)).addr();
    let value = e.mem.u32(code);
    e.call(STRERROR, &args![value]).u32()
}

fn engine_branch_geometry_float(e: &Engine, this: Ptr<CSpeedTreeRT>, offset: u32) -> f32 {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if !engine.is_null() {
        let geometry = e.mem.u32(engine.addr() + 0x5C);
        if geometry != 0 {
            return f32::from_bits(x87_quiet_bits(e.mem.u32(geometry + offset)));
        }
    }
    0.0
}

fn set_geometry_wind_method(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    geometry_field: Field<CSpeedTreeRT, Ptr>,
    method_offset: u32,
    method: u32,
    message: u32,
) {
    if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
        if method == 2 {
            let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
            if e.mem.u32(wind.addr() + method_offset) == 1 {
                let geometry = e.get(this, geometry_field);
                e.mem.set_u8(geometry.addr() + 0x12, 0);
                let geometry = e.get(this, geometry_field);
                typed_call!(
                    FAMILY,
                    0x00b3_0800,
                    indexedgeometry::compute_wind_effect(e, geometry, 0u16)
                );
            }
        }
        let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
        e.mem.set_u32(wind.addr() + method_offset, method);
        let geometry = e.get(this, geometry_field);
        e.mem.set_u8(geometry.addr() + 8, u8::from(method != 2));
        let geometry = e.get(this, geometry_field);
        e.mem.set_u32(geometry.addr() + 0x14, method);
    } else {
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, message));
    }
}

// Typed from 00b036d0
/// The `CSpeedTreeRT` instance constructor (a copy of `source`, unnamed in the engine map): copies
/// every member except the instance-data pointer (`+0x34`), registers `this` in the instance
/// list (`00b0ddc0`), copies the horizontal-billboard coordinates (0x30 bytes), counts one more
/// instance in the shared count, allocates a fresh `STreeInstanceData` (0x14 bytes: the parent
/// `source`, the source engine's position, the source's level of detail) and counts one more
/// tree in the all-trees static.
pub fn construct_instance(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    source: Ptr<CSpeedTreeRT>,
) -> Ptr<CSpeedTreeRT> {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0x00u32, 0x04, 0x08, 0x0C, 0x10, 0x14, 0x18] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    // The four floats are copied through the x87 stack.
    for offset in [0x1Cu32, 0x20, 0x24, 0x28] {
        copy_float(e, to + offset, from + offset);
    }
    for offset in [0x2Cu32, 0x30, 0x38, 0x3C, 0x40] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    for offset in [0x44u32, 0x45] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    for offset in [0x48u32, 0x4C, 0x50] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    let word = e.mem.u16(from + 0x54);
    e.mem.set_u16(to + 0x54, word);
    for offset in [0x58u32, 0x5C, 0x60] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    let word = e.mem.u16(from + 0x64);
    e.mem.set_u16(to + 0x64, word);
    let word = e.mem.u32(from + 0x68);
    e.mem.set_u32(to + 0x68, word);
    for offset in [0x6Cu32, 0x6D] {
        let byte = e.mem.u8(from + offset);
        e.mem.set_u8(to + offset, byte);
    }
    speedtree_try(e, NAME_INSTANCE_CONSTRUCTOR, |e| {
        // The instance list gets the address of a local holding `this`.
        let list = e.get(this, CSpeedTreeRT::m_pInstanceList);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), to);
            typed_call!(
                FAMILY,
                0x00b0_ddc0,
                super::vector_storage::push_word(
                    e,
                    Ptr::new(OneWord::one_word(list)),
                    Ptr::new(OneWord::one_word(slot))
                )
            );
        });
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, to + 0x70, from + 0x70, 0x30u32)
        );
        let count = e.get(this, CSpeedTreeRT::m_pInstanceRefCount);
        let total = e.mem.u32(count.addr()).wrapping_add(1);
        e.mem.set_u32(count.addr(), total);
        let block: Ptr<STreeInstanceData> = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x14u32]).ptr();
        if !block.is_null() {
            e.mem.set_u32(block.addr(), 0);
            e.mem.set_f32(block.addr() + 0xC, 0.0);
            e.mem.set_f32(block.addr() + 8, 0.0);
            e.mem.set_f32(block.addr() + 4, 0.0);
            e.mem.set_f32(block.addr() + 0x10, 1.0);
        }
        e.set(this, CSpeedTreeRT::m_pInstanceData, block);
        let data = e.get(this, CSpeedTreeRT::m_pInstanceData);
        e.set(data, STreeInstanceData::m_pParent, source);
        // The position is copied word by word from the source engine's `CIdvCamera` position.
        let engine = e.mem.u32(from);
        copy_words(e, data.addr() + 4, engine + 4, 3);
        let level = typed_call!(
            scene::FAMILY,
            0x00b0_8440,
            scene::speedtree::get_lod_level(e, source.cast())
        );
        let data = e.get(this, CSpeedTreeRT::m_pInstanceData);
        e.mem.set_u32(data.addr() + 0x10, level.to_bits());
        let all = e.global::<u32>(ALL_REF_COUNT).wrapping_add(1);
        e.set_global(ALL_REF_COUNT, all);
    });
    this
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
/// computed. Returns the computed flag. A throw from `00b0cdd0` or `00b0d5f0` in try state 1
/// runs both trivial extent destructors (`00aa7830`) in the exe. The native skips this unwind
/// cleanup under ADR-0013.
pub fn compute(e: &mut Engine, this: Ptr<CSpeedTreeRT>, matrix: Ptr, seed: u32, flag: bool) -> u8 {
    speedtree_try(e, NAME_COMPUTE, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine);
            e.set_global(CURRENT_FROND_ENGINE, frond_engine.addr());
            let engine = e.get(this, CSpeedTreeRT::m_pEngine);
            typed_call!(
                FAMILY,
                0x00b2_c0c0,
                super::treeengine::set_seed(e, Ptr::new(OneWord::one_word(engine)), seed)
            );
            let engine = e.get(this, CSpeedTreeRT::m_pEngine);
            let leaf_float = pushed_float(e, this.addr() + 0x24);
            typed_call!(
                FAMILY,
                0x00b2_af80,
                super::treeengine::compute_tree(
                    e,
                    Ptr::new(OneWord::one_word(engine)),
                    f32::from_bits(leaf_float)
                )
            );
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            let frond_geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
            let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine);
            typed_call!(
                FAMILY,
                0x00b1_8fd0,
                frondengine::compute(e, frond_engine, frond_geometry, lighting)
            );
            let frond_geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
            let levels = e.mem.u16(frond_geometry.addr() + 0x20);
            e.set(this, CSpeedTreeRT::m_usNumFrondLodLevels, levels);
            // The leaf info (`CTreeEngine` +0x94, `SIdvLeafInfo`) keeps a vector of
            // 0x54-byte entries at its `+0x10`.
            let engine = e.get(this, CSpeedTreeRT::m_pEngine).addr();
            let entries = engine + 0xA4;
            let bytes = e
                .mem
                .u32(entries + 0x10)
                .wrapping_sub(e.mem.u32(entries + 0x0C)) as i32;
            typed_call!(
                FAMILY,
                0x00b3_cf40,
                super::leafinfo::init_tables(
                    e,
                    Ptr::new(engine + 0x94),
                    OneWord::one_word(bytes / 0x54) as i32
                )
            );
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            // `CLightingEngine` +0x38 is `m_eLeafLightingMethod` (Xbox PDB).
            if e.mem.u32(lighting.addr() + 0x38) == 1 {
                typed_call!(FAMILY, 0x00b0_8cc0, compute_leaf_static_lighting(e, this));
            }
            let engine = e.get(this, CSpeedTreeRT::m_pEngine).addr();
            let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
            typed_call!(
                FAMILY,
                0x00b3_7510,
                run_00b32410::wind_engine_set_info(e, wind.cast(), Ptr::new(engine + 0x10C))
            );
            let engine = e.get(this, CSpeedTreeRT::m_pEngine).addr();
            let leaf_info = engine + 0x94;
            let large_percent = e.mem.u32(engine + 0xEC);
            let leaf_count = crt::low_half(e.mem.u32(engine + 0xD8));
            let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
            typed_call!(
                FAMILY,
                0x00b2_8480,
                frond_leaf_geometry::set_leaf_data(
                    e,
                    leaf_geometry.cast(),
                    leaf_count,
                    large_percent,
                    Ptr::new(leaf_info)
                )
            );
            let embedded = e.get(this, CSpeedTreeRT::m_pEmbeddedTexCoords);
            if !embedded.is_null() {
                let mut index = 0i32;
                while index < e.mem.i32(embedded.addr()) {
                    let entries = e.mem.u32(embedded.addr() + 4);
                    let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
                    typed_call!(
                        FAMILY,
                        0x00b2_8720,
                        frond_leaf_geometry::set_texture_coordinates(
                            e,
                            leaf_geometry.cast(),
                            index as u32,
                            Ptr::new(entries.wrapping_add((index as u32) << 5))
                        )
                    );
                    index += 1;
                }
                let mut index = 0i32;
                while index < e.mem.i32(embedded.addr() + 0x10) {
                    let entries = e.mem.u32(embedded.addr() + 0x14);
                    let flag_byte = e.global::<u8>(FROND_TEXTURE_FLAG);
                    let frond_geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                    let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine);
                    typed_call!(
                        FAMILY,
                        0x00b1_c6d0,
                        super::frondengine::set_texture_coords(
                            e,
                            Ptr::new(OneWord::one_word(frond_engine)),
                            Ptr::new(OneWord::one_word(frond_geometry)),
                            crate::crt::low_byte(OneWord::one_word(index)),
                            Ptr::new(entries.wrapping_add((index as u32) << 5)),
                            crate::crt::low_byte(OneWord::one_word(flag_byte))
                        )
                    );
                    index += 1;
                }
            }
            if flag {
                let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_ed70,
                    geometry_storage::join_strips(e, geometry.cast(), 0u8)
                );
                let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_ed70,
                    geometry_storage::join_strips(e, geometry.cast(), 0u8)
                );
            }
            if !matrix.is_null() {
                e.with_stack(0x40, |e, local| {
                    typed_call!(FAMILY, 0x00b3_ccb0, extents::construct_matrix(e, local));
                    typed_call!(
                        crt::FAMILY,
                        0x00ec_44d0,
                        crt::mem::memcpy(e, local.addr(), matrix.addr(), 0x40u32)
                    );
                    let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
                    typed_call!(
                        FAMILY,
                        0x00b2_fc50,
                        indexedgeometry::transform_coords(e, geometry, local)
                    );
                    let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
                    typed_call!(
                        FAMILY,
                        0x00b2_8280,
                        frond_leaf_geometry::transform(e, leaf_geometry.cast(), local)
                    );
                    let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                    typed_call!(
                        FAMILY,
                        0x00b2_fc50,
                        indexedgeometry::transform_coords(e, geometry, local)
                    );
                    let collision = e.get(this, CSpeedTreeRT::m_pCollisionObjects);
                    if !collision.is_null() {
                        typed_call!(
                            FAMILY,
                            0x00b0_4db0,
                            transform_collision_shapes(e, collision, local)
                        );
                    }
                });
            }
            // The two extents: the minimum at `+0`, the maximum at `+0x18`, 0x18 bytes each.
            e.with_stack(0x30, |e, extents| {
                typed_call!(FAMILY, 0x00b3_c930, extents::construct_box(e, extents));
                let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_fa30,
                    geometry_storage::compute_extents(e, geometry.cast(), extents)
                );
                let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_7910,
                    frond_leaf_geometry::expand_extents(e, leaf_geometry.cast(), extents)
                );
                let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_fa30,
                    geometry_storage::compute_extents(e, geometry.cast(), extents)
                );
                let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes);
                typed_call!(
                    crt::FAMILY,
                    0x00ec_44d0,
                    crt::mem::memcpy(e, sizes.addr(), extents.addr(), 0xCu32)
                );
                let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
                typed_call!(
                    crt::FAMILY,
                    0x00ec_44d0,
                    crt::mem::memcpy(e, sizes + 0xC, extents.addr() + 0x18, 0xCu32)
                );
                // Find the corner of the x/y rectangle `(+0|+0xC, +4|+0x10)` farthest from the
                // origin. The exe measures a corner again when it keeps it.
                let best = e.with_stack(0x18, |e, scratch| {
                    let origin = scratch.addr();
                    let corner = origin + 0xC;
                    let measure = |e: &mut Engine, x: u32, y: u32| {
                        let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
                        copy_float(e, corner, sizes + x);
                        copy_float(e, corner + 4, sizes + y);
                        e.mem.set_f32(corner + 8, 0.0);
                        typed_call!(
                            scene::FAMILY,
                            0x00b0_4d40,
                            scene::speedtree::distance(e, Ptr::new(origin), Ptr::new(corner))
                        )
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
                let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes).addr();
                let best = f64::from(best);
                fstp(e, sizes + 0x18, x87_add(best, best));
                if !e.get(this, CSpeedTreeRT::m_pProjectedShadow).is_null() {
                    typed_call!(
                        FAMILY,
                        0x00b0_cdd0,
                        geometry::compute_self_shadow_tex_coords(e, this)
                    );
                }
                typed_call!(
                    FAMILY,
                    0x00b0_d5f0,
                    tree_file::set_horizontal_billboard_corners(e, this)
                );
                e.set(this, CSpeedTreeRT::m_bTreeComputed, 1);
                e.call(TRIVIAL_DESTRUCTOR, &args![extents.addr() + 0x18]);
                e.call(TRIVIAL_DESTRUCTOR, &args![extents]);
            });
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4998));
        }
    });
    e.get(this, CSpeedTreeRT::m_bTreeComputed)
}

/// `00b10430`: binds the checked iterator at `iterator` to `position` in the vector at `vector`.
fn iterator_at(e: &mut Engine, iterator: u32, position: u32, vector: u32) {
    typed_call!(
        FAMILY,
        0x00b1_0430,
        run_00b0eca0::checked_iterator_construct(e, Ptr::new(iterator), position, Ptr::new(vector))
    );
}

/// `00b0eca0`: whether two checked iterators of one vector are at the same position.
fn iterators_equal(e: &mut Engine, iterator: u32, other: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00b0_eca0,
        run_00b0eca0::checked_iterator_eq(e, Ptr::new(iterator), Ptr::new(other))
    )
}

// Typed from 00b04db0
/// The transform of the tree's collision shapes by `matrix` (a 16-float matrix; the unit's own
/// function, unnamed in the engine map): `this` is the `SCollisionObjects` (a vector of
/// `SShape` at `+0`). Each shape's position goes through the vector-times-matrix `00b05000`;
/// the dimensions are scaled by the matrix diagonal: type 0 scales the first by `m[0]`, type 1
/// the first two by `m[0]`, type 2 the three by `m[0]`, `m[5]` and `m[10]`.
pub fn transform_collision_shapes(e: &mut Engine, this: Ptr, matrix: Ptr) {
    let vector = this.addr();
    let m = matrix.addr();
    // The two iterators (8 bytes each), the position (12) and the vector-times-matrix result slot
    // (12) are locals of the exe.
    e.with_stack(0x28, |e, frame| {
        let begin = frame;
        let end = frame.addr() + 8;
        let position = frame.addr() + 0x10;
        let slot = frame.addr() + 0x1C;
        let start = e.mem.u32(vector + 0x0C);
        iterator_at(e, begin.addr(), start, vector);
        loop {
            let last = e.mem.u32(vector + 0x10);
            iterator_at(e, end, last, vector);
            if iterators_equal(e, begin.addr(), end) {
                break;
            }
            let for_z = typed_call!(
                FAMILY,
                0x00b0_ebb0,
                tree_file::dereference_iterator(e, begin)
            );
            let for_y = typed_call!(
                FAMILY,
                0x00b0_ebb0,
                tree_file::dereference_iterator(e, begin)
            );
            let for_x = typed_call!(
                FAMILY,
                0x00b0_ebb0,
                tree_file::dereference_iterator(e, begin)
            );
            copy_float(e, position, for_x + 4);
            copy_float(e, position + 4, for_y + 8);
            copy_float(e, position + 8, for_z + 0xC);
            let moved = typed_call!(
                FAMILY,
                0x00b0_5000,
                transform_point(e, Ptr::new(position), Ptr::new(slot), matrix)
            );
            copy_words(e, position, moved.addr(), 3);
            for axis in 0..3u32 {
                let shape = typed_call!(
                    FAMILY,
                    0x00b0_ebb0,
                    tree_file::dereference_iterator(e, begin)
                );
                copy_float(e, shape + 4 + 4 * axis, position + 4 * axis);
            }
            let shape = typed_call!(
                FAMILY,
                0x00b0_ebb0,
                tree_file::dereference_iterator(e, begin)
            );
            if e.mem.u32(shape) == 0 {
                let shape = typed_call!(
                    FAMILY,
                    0x00b0_ebb0,
                    tree_file::dereference_iterator(e, begin)
                );
                scale_dimension(e, shape + 0x10, m);
            } else {
                let shape = typed_call!(
                    FAMILY,
                    0x00b0_ebb0,
                    tree_file::dereference_iterator(e, begin)
                );
                if e.mem.u32(shape) == 1 {
                    let shape = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    scale_dimension(e, shape + 0x10, m);
                    let shape = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    scale_dimension(e, shape + 0x14, m);
                } else {
                    let shape = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    if e.mem.u32(shape) == 2 {
                        let shape = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        scale_dimension(e, shape + 0x10, m);
                        let shape = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        scale_dimension(e, shape + 0x14, m + 0x14);
                        let shape = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        scale_dimension(e, shape + 0x18, m + 0x28);
                    }
                }
            }
            typed_call!(
                FAMILY,
                0x00b0_eb30,
                tree_file::advance_shape_iterator(e, begin)
            );
        }
    });
}

// Typed from 00b05000
/// The vector `this` times the 4x4 matrix at `matrix` (the translation in the matrix's `+0x30`
/// column): `x = m[12] + (m[8]*z + (m[4]*y + m[0]*x))`, and the same with `m[13], m[9], m[5],
/// m[1]` for `y` and `m[14], m[10], m[6], m[2]` for `z` (indices in floats). The three results
/// are stored to `result`, which is returned.
pub fn transform_point(e: &mut Engine, this: Ptr, result: Ptr, matrix: Ptr) -> Ptr {
    let (v, m) = (this.addr(), matrix.addr());
    let mut out = [0u32; 3];
    for (axis, slot) in (0u32..).zip(&mut out) {
        let offset = 4 * axis;
        let z = x87_mul(fld(e, m + 0x20 + offset), operand(e, v + 8));
        let y = x87_mul(fld(e, m + 0x10 + offset), operand(e, v + 4));
        let x = x87_mul(fld(e, m + offset), operand(e, v));
        let sum = x87_add(fld(e, m + 0x30 + offset), x87_add(z, x87_add(y, x)));
        *slot = x87_store32(sum);
    }
    for (axis, bits) in (0u32..).zip(out) {
        e.mem
            .set_u32(result.addr() + 4 * axis, x87_quiet_bits(bits));
    }
    result
}

// Typed from 00b050d0
/// Destructor of the 0x54-byte record `00b05130` constructs (unnamed in the engine map): both of
/// its leading 0x18-byte members have the empty destructor, the second (at `+0x18`) first.
/// The exception frame is not translated.
pub fn destruct_embedded_coords(e: &mut Engine, this: Ptr) {
    e.call(TRIVIAL_DESTRUCTOR, &args![this.addr() + 0x18]);
    e.call(TRIVIAL_DESTRUCTOR, &args![this]);
}

// Typed from 00b05130
/// Constructor of a 0x54-byte record (unnamed in the engine map): zeroes the first six words,
/// has the `std::string` tidy (`0044a730`, no buffer, size 0) build the empty member at
/// `+0x18`, then stores the floats `1, 1, 0, 1, 0, 0, 1, 0` from `+0x34` on. Returns `this`.
pub fn construct_embedded_coords(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 4, 8, 0xC, 0x10, 0x14] {
        e.mem.set_u32(base + offset, 0);
    }
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, base + 0x18, false, 0)
    );
    for (offset, value) in [
        (0x34u32, 1.0f32),
        (0x38, 1.0),
        (0x3C, 0.0),
        (0x40, 1.0),
        (0x44, 0.0),
        (0x48, 0.0),
        (0x4C, 1.0),
        (0x50, 0.0),
    ] {
        e.mem.set_f32(base + offset, value);
    }
    this
}

// Typed from 00b05210
/// Makes a new instance of the tree (unnamed in the engine map): allocates 0xA0 bytes and
/// builds the `CSpeedTreeRT` in it from `this` (`00b036d0`); null when the allocation fails.
pub fn make_instance(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> Ptr<CSpeedTreeRT> {
    let mut made = Ptr::NULL;
    speedtree_try(e, NAME_MAKE_INSTANCE, |e| {
        let block: Ptr<CSpeedTreeRT> = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0xA0u32]).ptr();
        made = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x00b0_36d0, construct_instance(e, block, this))
        };
    });
    made
}

// Typed from 00b053e0
/// `CSpeedTreeRT::DeleteTransientData` (Xbox PDB): frees the engine's transient data
/// (`00b2b940`) while it is intact (`CTreeEngine` +0x21); otherwise reports through `SetError`.
pub fn delete_transient_data(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if e.mem.u8(engine.addr() + ENGINE_TRANSIENT_DATA_INTACT) != 0 {
        typed_call!(
            FAMILY,
            0x00b2_b940,
            super::treeengine::free_transient_data(e, Ptr::new(OneWord::one_word(engine)))
        );
    } else {
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_49f4));
    }
}

// Typed from 00b05420
/// `CSpeedTreeRT::LoadTree` (Xbox PDB), the file form: opens `filename` through the file finder
/// (`00afdf20`), asks the file object for its size (virtual `+0x28`), reads the whole file into
/// a buffer through the stream's own read word at `+8` of the object, not a virtual slot
/// (`cdecl`, `00b0551f`..`00b05527`: the file, the buffer, the size, the address of a word
/// holding 1, and 1; the file's position at `+4` moves on by the bytes read), loads the tree
/// from the buffer (`00b059e0`), frees the buffer and deletes the file (virtual `+0`, flag 1).
/// A file that does not open, is empty or reads short throws a
/// `std::exception` with a formatted message. A null name loads nothing. Returns whether the
/// tree loaded.
///
/// Its catch blocks (`00b057f2`, `00b058dd`) delete a file still open (virtual `+0`, flag 1),
/// forget the buffer without freeing it (`[EBP-0x18]`, as the exe does) and report through
/// `SetError` under their own messages; then the function returns 0 from `00b059c1`.
pub fn load_tree(e: &mut Engine, this: Ptr<CSpeedTreeRT>, filename: u32) -> u8 {
    let mut loaded = 0u8;
    // `[EBP-0x14]`: the file while it is open, what the catch blocks delete.
    let open_file = Cell::new(0u32);
    try_catch(
        e,
        |e| {
            if filename != 0 {
                let file = e
                    .call(
                        FILE_FINDER_GET_FILE,
                        &args![filename, 0u32, 0x2800u32, 1u32],
                    )
                    .u32();
                open_file.set(file);
                if file != 0 {
                    let size = e.vcall(file, 0x28, &args![]).i32();
                    // The exe also tests `0 >= 0` here; it always holds.
                    if size > 0 {
                        let buffer = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
                        let read = e.with_stack(4, |e, flag| {
                            e.mem.set_u32(flag.addr(), 1);
                            // 00b0551f..00b05525: the stream's own read word at `+8` (not a virtual
                            // slot), called cdecl with the file first (`ADD ESP,0x14` at 00b05527).
                            let read_word = e.mem.u32(file + 8);
                            e.call(read_word, &args![file, buffer, size, flag, 1u32])
                                .u32()
                        });
                        let position = e.mem.u32(file + 4).wrapping_add(read);
                        e.mem.set_u32(file + 4, position);
                        if read as i32 == size {
                            loaded = typed_call!(
                                FAMILY,
                                0x00b0_59e0,
                                load_tree_from_memory(e, this, buffer, size as u32)
                            );
                            e.call(DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
                        } else {
                            let reason = last_error_text(e);
                            throw_formatted(e, 0x010a_4acc, [read, size as u32, filename, reason]);
                        }
                    } else {
                        let reason = last_error_text(e);
                        throw_formatted(e, 0x010a_4aac, [filename, reason]);
                    }
                    e.vcall(file, 0, &args![1u32]);
                    open_file.set(0);
                } else {
                    let reason = last_error_text(e);
                    throw_formatted(e, 0x010a_4a8c, [filename, reason]);
                }
            }
        },
        |e, thrown| {
            let file = open_file.get();
            if file != 0 {
                e.vcall(file, 0, &args![1u32]);
            }
            match caught_as(e, thrown, STD_EXCEPTION_NAME) {
                Some(object) => {
                    let what = e.vcall(object, 4, &args![]).u32();
                    set_error_formatted(e, LOAD_TREE_FAILED_FORMAT, [what]);
                }
                None => set_error_formatted(e, LOAD_TREE_UNKNOWN_MESSAGE, []),
            }
        },
    );
    loaded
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
pub fn load_tree_from_memory(e: &mut Engine, this: Ptr<CSpeedTreeRT>, data: u32, size: u32) -> u8 {
    let mut loaded = 0u8;
    // The `CTreeFileAccess` (0x1c bytes: the index and the 0x18-byte byte vector, whose
    // constructor 00657ee0 clears its words up to +0x14; EBP-0x30 to EBP-0x14 in the exe).
    e.with_stack(0x1c, |e, access| {
        // The exe's state 1: the access object is built and not yet being destroyed. A throw then
        // destroys it (`00f23c20`) before the catch block runs.
        let access_alive = Cell::new(false);
        try_catch(
            e,
            |e| {
                typed_call!(
                    FAMILY,
                    0x00b0_6090,
                    construct_file_access(e, access, data, size as i32)
                );
                access_alive.set(true);
                let engine = e.get(this, CSpeedTreeRT::m_pEngine);
                if typed_call!(
                    FAMILY,
                    0x00b2_b550,
                    super::treeengine::parse_tree(
                        e,
                        Ptr::new(OneWord::one_word(engine)),
                        Ptr::new(OneWord::one_word(access))
                    )
                ) {
                    let at_end = |e: &Engine| {
                        let vector = access.addr() + 4;
                        let length = e
                            .mem
                            .u32(vector + 0x10)
                            .wrapping_sub(e.mem.u32(vector + 0x0C));
                        e.mem.u32(access.addr()) >= length
                    };
                    if !at_end(e) {
                        let mut done = false;
                        let mut tag = typed_call!(
                            FAMILY,
                            0x00b3_ed80,
                            super::file_access::parse_int(e, Ptr::new(OneWord::one_word(access)))
                        );
                        while !done {
                            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
                            let engine = e.get(this, CSpeedTreeRT::m_pEngine);
                            match tag {
                                8000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b2_a940,
                                        super::lightingengine::parse(
                                            e,
                                            Ptr::new(OneWord::one_word(lighting)),
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                }
                                9000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_92a0,
                                        tree_file::parse_lod_info(e, this, access)
                                    );
                                }
                                11000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_97e0,
                                        tree_file::parse_wind_info(e, this, access)
                                    );
                                }
                                10000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_9960,
                                        tree_file::parse_embedded_tex_coords(e, this, access)
                                    );
                                }
                                12000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_a490,
                                        tree_file::parse_collision_objects(e, this, access)
                                    );
                                }
                                13000 => {
                                    let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine);
                                    typed_call!(
                                        FAMILY,
                                        0x00b1_8340,
                                        frondengine::parse(e, frond_engine, access)
                                    );
                                }
                                15000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b2_d090,
                                        super::treeengine::parse_texture_controls(
                                            e,
                                            Ptr::new(OneWord::one_word(engine)),
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                }
                                16000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b2_d2e0,
                                        super::treeengine::parse_flare_info(
                                            e,
                                            Ptr::new(OneWord::one_word(engine)),
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                }
                                16013 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b2_daf0,
                                        super::tree_setup::parse_tree_word(
                                            e,
                                            Ptr::new(OneWord::one_word(engine)),
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                }
                                16014 => {
                                    let value = typed_call!(
                                        FAMILY,
                                        0x00b3_ed20,
                                        super::file_access::parse_float(
                                            e,
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                    e.mem.set_u32(
                                        this.addr() + 0x28,
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                18000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_cd40,
                                        tree_file::parse_projected_shadow(e, this, access)
                                    );
                                }
                                19000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_d500,
                                        tree_file::parse_user_data(e, this, access)
                                    );
                                }
                                20000 => {
                                    typed_call!(
                                        FAMILY,
                                        0x00b0_d810,
                                        tree_file::parse_composite_map(e, this, access)
                                    );
                                }
                                21000 => {
                                    let value = typed_call!(
                                        FAMILY,
                                        0x00b3_ed20,
                                        super::file_access::parse_float(
                                            e,
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                                    e.mem.set_u32(
                                        wind.addr() + 0x3C,
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                21001 => {
                                    let value = typed_call!(
                                        FAMILY,
                                        0x00b3_ed20,
                                        super::file_access::parse_float(
                                            e,
                                            Ptr::new(OneWord::one_word(access))
                                        )
                                    );
                                    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                                    e.mem.set_u32(
                                        wind.addr() + 0x40,
                                        x87_quiet_bits(value.to_bits()),
                                    );
                                }
                                22000 => {
                                    let flag =
                                        typed_call!(FAMILY, 0x00b0_6180, parse_bool(e, access));
                                    e.set_global(TREE_FILE_FLAG, u8::from(flag));
                                }
                                _ => done = true,
                            }
                            if at_end(e) {
                                done = true;
                            } else {
                                tag = typed_call!(
                                    FAMILY,
                                    0x00b3_ed80,
                                    super::file_access::parse_int(
                                        e,
                                        Ptr::new(OneWord::one_word(access))
                                    )
                                );
                            }
                        }
                    }
                    let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
                    let method = e.mem.u32(lighting.addr());
                    typed_call!(
                        FAMILY,
                        0x00b0_6660,
                        set_branch_lighting_method(e, this, method)
                    );
                    let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
                    let method = e.mem.u32(lighting.addr() + 0x38);
                    typed_call!(
                        FAMILY,
                        0x00b0_6810,
                        set_leaf_lighting_method(e, this, method)
                    );
                    let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
                    let method = e.mem.u32(lighting.addr() + 0x78);
                    typed_call!(
                        FAMILY,
                        0x00b0_69c0,
                        set_frond_lighting_method(e, this, method)
                    );
                    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
                    let level = e.mem.i32(engine.addr() + 0x108);
                    e.set(this, CSpeedTreeRT::m_nBranchWindLevel, level);
                    let frond_engine = e.get(this, CSpeedTreeRT::m_pFrondEngine);
                    let frond_level =
                        typed_call!(FAMILY, 0x00b1_8300, frondengine::level(e, frond_engine))
                            as i32;
                    e.set(this, CSpeedTreeRT::m_nFrondLevel, frond_level);
                    if e.get(this, CSpeedTreeRT::m_eLeafLodMethod) == 2 {
                        e.set(this, CSpeedTreeRT::m_eLeafLodMethod, 1);
                        let factor = x87_quiet_bits(e.global::<u32>(0x0101_6248));
                        e.mem.set_u32(this.addr() + 0x28, factor);
                    }
                    let span = e.global::<u16>(WIND_MATRIX_SPAN);
                    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                    typed_call!(
                        FAMILY,
                        0x00b3_7570,
                        super::wind::set_local_matrices(
                            e,
                            Ptr::new(OneWord::one_word(wind)),
                            0u32,
                            u32::from(span)
                        )
                    );
                    loaded = 1;
                }
                access_alive.set(false);
                // The inlined access destructor clears the vector (`00657f60`), then frees
                // its block.
                e.call(0x0065_7f60, &args![access.addr() + 4]);
                let block = e.mem.u32(access.addr() + 4);
                e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
            },
            |e, thrown| {
                if access_alive.get() {
                    typed_call!(FAMILY, 0x00b0_61e0, destruct_file_access(e, access));
                }
                report_caught(e, thrown, NAME_LOAD_TREE);
            },
        );
    });
    loaded
}

// Typed from 00b06090
/// `CTreeFileAccess::CTreeFileAccess` over memory (unnamed in the engine map): the index is
/// zero, the byte vector (`00657b50`) is grown to `size` zeroes (`00b0e200`) and filled from
/// `data` through the checked index. Returns `this`. The exception frame is not translated.
pub fn construct_file_access(e: &mut Engine, this: Ptr, data: u32, size: i32) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.call(0x0065_7b50, &args![this.addr() + 4]);
    typed_call!(
        FAMILY,
        0x00b0_e200,
        basic_vectors::resize_bytes(e, Ptr::new(this.addr() + 4), size as u32, 0u8)
    );
    let vector = this.addr() + 4;
    let mut index = 0i32;
    while index < size {
        let length = e
            .mem
            .u32(vector + 0x10)
            .wrapping_sub(e.mem.u32(vector + 0x0C));
        if (index as u32) >= length {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let first = e.mem.u32(vector + 0x0C);
        let byte = e.mem.u8(data.wrapping_add(index as u32));
        e.mem.set_u8(first.wrapping_add(index as u32), byte);
        index += 1;
    }
    this
}

// Typed from 00b06180
/// `CTreeFileAccess::ParseBool` (unnamed in the engine map): the byte at the file index (a
/// checked read of the byte vector), the index moving on; whether it is not zero.
pub fn parse_bool(e: &mut Engine, this: Ptr) -> bool {
    let index = e.mem.u32(this.addr());
    e.mem.set_u32(this.addr(), index.wrapping_add(1));
    let vector = this.addr() + 4;
    let length = e
        .mem
        .u32(vector + 0x10)
        .wrapping_sub(e.mem.u32(vector + 0x0C));
    if index >= length {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first = e.mem.u32(vector + 0x0C);
    e.mem.u8(first.wrapping_add(index)) != 0
}

// Typed from 00b061e0
/// `CTreeFileAccess::~CTreeFileAccess` (unnamed in the engine map): clears the byte vector
/// (`00657f60`) and frees its block. The exception frame is not translated.
pub fn destruct_file_access(e: &mut Engine, this: Ptr) {
    e.call(0x0065_7f60, &args![this.addr() + 4]);
    let block = e.mem.u32(this.addr() + 4);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, block]);
}

// Typed from 00b06260
/// Hands two output addresses to the engine (unnamed in the engine map): `00b2bcf0` stores the
/// engine's `+0x4C` and `+0x50` floats through them (`00b2bd20`, Ghidra's `CTreeEngine::SetSize`,
/// sets the same pair).
pub fn get_tree_size(e: &mut Engine, this: Ptr<CSpeedTreeRT>, size: u32, variance: u32) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    typed_call!(
        FAMILY,
        0x00b2_bcf0,
        super::treeengine::get_size(
            e,
            Ptr::new(OneWord::one_word(engine)),
            Ptr::new(size),
            Ptr::new(variance)
        )
    );
}

// Typed from 00b06280
/// `CSpeedTreeRT::SetTreeSize` (Xbox PDB): with the engine's transient data intact and a size
/// above zero (a NaN is rejected), hands both floats (through the x87 stack) to the engine
/// (`00b2bd20`); a size not above zero and intact data missing are reported through `SetError`.
pub fn set_tree_size(e: &mut Engine, this: Ptr<CSpeedTreeRT>, size: f32, variance: f32) {
    speedtree_try(e, NAME_SET_TREE_SIZE, |e| {
        let engine = e.get(this, CSpeedTreeRT::m_pEngine);
        if e.mem.u8(engine.addr() + ENGINE_TRANSIENT_DATA_INTACT) != 0 {
            let zero: f64 = e.global(0x0101_2060);
            if x87_load32(size.to_bits()) > zero {
                typed_call!(
                    FAMILY,
                    0x00b2_bd20,
                    super::treeengine::set_size(
                        e,
                        Ptr::new(OneWord::one_word(engine)),
                        f32::from_bits(x87_quiet_bits(size.to_bits())),
                        f32::from_bits(x87_quiet_bits(variance.to_bits()))
                    )
                );
            } else {
                typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4b68));
            }
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4b20));
        }
    });
}

// Typed from 00b06440
/// The engine's `+0x48` word (the branch wind level the engine holds), when the engine's
/// transient data is intact; otherwise `SetError` is told and 0 returned (unnamed in the engine
/// map).
pub fn branch_wind_level(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    let mut result = 0;
    speedtree_try(e, NAME_SET_TREE_SIZE, |e| {
        let engine = e.get(this, CSpeedTreeRT::m_pEngine);
        if e.mem.u8(engine.addr() + ENGINE_TRANSIENT_DATA_INTACT) != 0 {
            result = e.mem.u32(engine.addr() + 0x48);
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4b20));
        }
    });
    result
}

// Typed from 00b06660
/// `CSpeedTreeRT::SetBranchLightingMethod` (Xbox PDB): before `Compute`, sets the branch
/// geometry's manual-lighting flag (`+9`: the method is 1) and the lighting engine's branch
/// method (`+0`); afterwards reports through `SetError`.
pub fn set_branch_lighting_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_BRANCH_LIGHTING_METHOD, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
            e.mem.set_u8(geometry.addr() + 9, u8::from(method == 1));
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            e.mem.set_u32(lighting.addr(), method);
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4bd0));
        }
    });
}

// Typed from 00b06810
/// `CSpeedTreeRT::SetLeafLightingMethod` (Xbox PDB): before `Compute`, sets the lighting
/// engine's leaf method (`+0x38`) and the leaf geometry's manual-lighting flag (`+0`: the
/// method is 1); afterwards reports through `SetError`.
pub fn set_leaf_lighting_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_LEAF_LIGHTING_METHOD, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            e.mem.set_u32(lighting.addr() + 0x38, method);
            let geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
            e.mem.set_u8(geometry.addr(), u8::from(method == 1));
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4c40));
        }
    });
}

// Typed from 00b069c0
/// `CSpeedTreeRT::SetFrondLightingMethod` (Xbox PDB): before `Compute`, sets the frond
/// geometry's manual-lighting flag (`+9`: the method is 1) and the lighting engine's frond
/// method (`+0x78`); afterwards reports through `SetError`.
pub fn set_frond_lighting_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_FROND_LIGHTING_METHOD, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
            e.mem.set_u8(geometry.addr() + 9, u8::from(method == 1));
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            e.mem.set_u32(lighting.addr() + 0x78, method);
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4cb0));
        }
    });
}

// Typed from 00b06b70
/// `CSpeedTreeRT::GetCamera` (Xbox PDB), a static function (`cdecl`): copies the stored camera
/// position (`011f8e9c`) and direction (`011f8eac`), three floats each, to the two output
/// addresses; either output null reports through `SetError`.
pub fn get_camera(e: &mut Engine, position: u32, direction: u32) {
    if position != 0 && direction != 0 {
        e.with_stack(0x18, |e, locals| {
            let (stored_position, stored_direction) = (locals.addr(), locals.addr() + 0xC);
            for axis in 0..3 {
                e.mem.set_f32(stored_position + 4 * axis, 0.0);
                e.mem.set_f32(stored_direction + 4 * axis, 0.0);
            }
            copy_words(e, stored_position, CAMERA_POSITION, 3);
            copy_words(e, stored_direction, CAMERA_DIRECTION, 3);
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, position, stored_position, 0xCu32)
            );
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, direction, stored_direction, 0xCu32)
            );
        });
    } else {
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4cf8));
    }
}

// Typed from 00b06c10
/// `CSpeedTreeRT::SetCamera` (Xbox PDB), a static function (`cdecl`): `position` and `direction`
/// are each three floats (either null reports through `SetError`). When either differs from the
/// stored camera (`011f8e9c`, `011f8eac`; a NaN never equals) the new values are stored, the
/// camera-dependent state is refreshed (`00b08ec0(1)`, the direction handed to `00b27080`,
/// `00b08ec0(1)` again) and the blend `011ad124` is recomputed: the direction's z through the
/// `asin` (`00ec9610`) times the double at `010a4d90` is a pitch angle. The code clamps
/// `t = 1 - (angle - [011ad11c]) / ([011ad120] - [011ad11c])` to 0..1 (a NaN is kept).
/// The blend is `t * ([01023cd8] - [010a4d88]) + [010a4d88]`.
pub fn set_camera(e: &mut Engine, position: u32, direction: u32) {
    speedtree_try(e, NAME_SET_CAMERA, |e| {
        if position != 0 && direction != 0 {
            // The locals of the exe: the stored position and direction (12 bytes each), the new
            // position and direction, and a scratch copy of the direction.
            e.with_stack(0x3C, |e, frame| {
                let base = frame.addr();
                let (old_position, old_direction) = (base, base + 0xC);
                let (new_position, new_direction) = (base + 0x18, base + 0x24);
                let scratch = base + 0x30;
                copy_words(e, old_position, CAMERA_POSITION, 3);
                copy_words(e, old_direction, CAMERA_DIRECTION, 3);
                for axis in 0..3 {
                    copy_float(e, new_position + 4 * axis, position + 4 * axis);
                    copy_float(e, new_direction + 4 * axis, direction + 4 * axis);
                }
                let differs = |e: &Engine, new: u32, old: u32| {
                    (0..3u32).any(|axis| fld(e, new + 4 * axis) != fld(e, old + 4 * axis))
                };
                if differs(e, new_position, old_position)
                    || differs(e, new_direction, old_direction)
                {
                    copy_words(e, CAMERA_POSITION, new_position, 3);
                    copy_words(e, CAMERA_DIRECTION, new_direction, 3);
                    typed_call!(FAMILY, 0x00b0_8ec0, notify_trees(e, 1));
                    typed_call!(
                        FAMILY,
                        0x00b2_7080,
                        frond_leaf_geometry::billboard_directions(e, Ptr::new(new_direction))
                    );
                    typed_call!(FAMILY, 0x00b0_8ec0, notify_trees(e, 1));
                    copy_float(e, scratch, new_direction);
                    copy_float(e, scratch + 4, new_direction + 4);
                    copy_float(e, scratch + 8, new_direction + 8);
                    // The `[2]` element of the copy: the direction's z through the math function.
                    let z = fld(e, scratch + 8);
                    let result = e.call(0x00ec_9610, &args![z]).f64();
                    let rounded = f64::from(x87_quiet(f32::from_bits(x87_store32(result))));
                    let divisor: f64 = e.global(0x010a_4d90);
                    let angle = x87_store32(x87_mul(rounded, divisor));
                    let low = fld(e, 0x011a_d11c);
                    let span = x87_sub(operand(e, 0x011a_d120), low);
                    let offset = x87_sub(x87_m32(angle), low);
                    let mut blend = f64::from(f32::from_bits(x87_store32(x87_sub(
                        1.0,
                        x87_div(offset, span),
                    ))));
                    let zero: f64 = e.global(0x0101_2060);
                    // `FCOMP`, then a parity test of C0|C2: only a value below zero is replaced.
                    if blend < zero {
                        blend = 0.0;
                    }
                    let one: f64 = e.global(0x0101_2070);
                    if blend > one {
                        blend = 1.0;
                    }
                    let spread = x87_sub(operand(e, 0x0102_3cd8), fld(e, 0x010a_4d88));
                    let scaled = x87_add(x87_mul(blend, spread), operand(e, 0x010a_4d88));
                    fstp(e, 0x011a_d124, scaled);
                }
            });
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4d4c));
        }
    });
}

// Typed from 00b07060
/// `CSpeedTreeRT::SetTime` (unnamed in the engine map): stores the time float (through the x87
/// stack) at `011f8d80` and calls `00b08ec0(0)`.
pub fn set_time(e: &mut Engine, time: f32) {
    speedtree_try(e, NAME_SET_TIME, |e| {
        e.set_global(WIND_TIME, x87_quiet_bits(time.to_bits()));
        typed_call!(FAMILY, 0x00b0_8ec0, notify_trees(e, 0));
    });
}

// Typed from 00b071c0
/// Stores a flag byte at the wind engine's `+0x14` (`m_bRockingLeaves` in the Xbox PDB).
pub fn set_leaf_rocking(e: &mut Engine, this: Ptr<CSpeedTreeRT>, flag: u8) {
    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
    e.mem.set_u8(wind.addr() + 0x14, flag);
}

// Typed from 00b071f0
/// `CSpeedTreeRT::SetNumLeafRockingGroups` (Xbox PDB): before `Compute`, stores the count (a
/// zero becomes one) in the engine's `+0xD4`; afterwards reports through `SetError`.
pub fn set_num_leaf_rocking_groups(e: &mut Engine, this: Ptr<CSpeedTreeRT>, count: u32) {
    speedtree_try(e, NAME_SET_LEAF_ROCKING_STATE, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let count = if count == 0 { 1 } else { count };
            let engine = e.get(this, CSpeedTreeRT::m_pEngine);
            e.mem.set_u32(engine.addr() + 0xD4, count);
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4dd8));
        }
    });
}

// Typed from 00b07390
/// Stores a float (through the x87 stack) at the engine's `+0x9C`; nothing happens when the
/// tree has no engine (unnamed in the engine map).
pub fn set_leaf_info_08(e: &mut Engine, this: Ptr<CSpeedTreeRT>, value: f32) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if !engine.is_null() {
        e.mem
            .set_u32(engine.addr() + 0x9C, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00b073c0
/// Stores a float (through the x87 stack) at the engine's `+0x98`; nothing happens when the
/// tree has no engine (unnamed in the engine map).
pub fn set_leaf_dimming_scalar(e: &mut Engine, this: Ptr<CSpeedTreeRT>, value: f32) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if !engine.is_null() {
        e.mem
            .set_u32(engine.addr() + 0x98, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00b073f0
/// The trunk width: `m_fTrunkWidth` (Xbox PDB, `+0x18`) of the engine's branch geometry, or
/// zero without an engine or geometry (unnamed in the engine map).
pub fn trunk_width(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> f32 {
    engine_branch_geometry_float(e, this, 0x18)
}

// Typed from 00b07440
/// The trunk length: `m_fTrunkLength` (Xbox PDB, `+0x1C`) of the engine's branch geometry, or
/// zero without an engine or geometry (unnamed in the engine map).
pub fn trunk_length(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> f32 {
    engine_branch_geometry_float(e, this, 0x1C)
}

// Typed from 00b07490
/// Stores a float (through the x87 stack) at the engine's `+0xCC`; nothing happens when the
/// tree has no engine (unnamed in the engine map).
pub fn set_leaf_info_38(e: &mut Engine, this: Ptr<CSpeedTreeRT>, value: f32) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if !engine.is_null() {
        e.mem
            .set_u32(engine.addr() + 0xCC, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00b074c0
/// Stores a float (through the x87 stack) at the engine's `+0xD0`; nothing happens when the
/// tree has no engine (unnamed in the engine map).
pub fn set_leaf_info_3c(e: &mut Engine, this: Ptr<CSpeedTreeRT>, value: f32) {
    let engine = e.get(this, CSpeedTreeRT::m_pEngine);
    if !engine.is_null() {
        e.mem
            .set_u32(engine.addr() + 0xD0, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00b074f0
/// The leaf wind method: `m_eLeafMethod` (Xbox PDB, `+0x10`) of the wind engine.
pub fn leaf_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
    e.mem.u32(wind.addr() + 0x10)
}

// Typed from 00b07510
/// `CSpeedTreeRT::SetLeafWindMethod` (Xbox PDB): before `Compute`, stores the method in the
/// wind engine (`+0x10`) and sets the leaf geometry's vertex-weighting flag (`+1`: the method
/// is not 2); afterwards reports through `SetError`.
pub fn set_leaf_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_LEAF_WIND_METHOD, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
            e.mem.set_u32(wind.addr() + 0x10, method);
            let geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
            e.mem.set_u8(geometry.addr() + 1, u8::from(method != 2));
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4e40));
        }
    });
}

// Typed from 00b076c0
/// The branch wind method: `m_eBranchMethod` (Xbox PDB, `+8`) of the wind engine.
pub fn branch_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
    e.mem.u32(wind.addr() + 8)
}

// Typed from 00b076e0
/// `CSpeedTreeRT::SetBranchWindMethod` (Xbox PDB): see [`set_geometry_wind_method`] (the branch
/// geometry, the wind engine's `+8`; the error message at `010a4ea8`).
pub fn set_branch_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_BRANCH_WIND_METHOD, |e| {
        set_geometry_wind_method(
            e,
            this,
            CSpeedTreeRT::m_pBranchGeometry,
            8,
            method,
            0x010a_4ea8,
        );
    });
}

// Typed from 00b078e0
/// The frond wind method: `m_eFrondMethod` (Xbox PDB, `+0xC`) of the wind engine.
pub fn frond_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
    e.mem.u32(wind.addr() + 0xC)
}

// Typed from 00b07900
/// `CSpeedTreeRT::SetFrondWindMethod` (Xbox PDB): see [`set_geometry_wind_method`] (the frond
/// geometry, the wind engine's `+0xC`; the error message at `010a4f10`).
pub fn set_frond_wind_method(e: &mut Engine, this: Ptr<CSpeedTreeRT>, method: u32) {
    speedtree_try(e, NAME_SET_FROND_WIND_METHOD, |e| {
        set_geometry_wind_method(
            e,
            this,
            CSpeedTreeRT::m_pFrondGeometry,
            0xC,
            method,
            0x010a_4f10,
        );
    });
}

// Typed from 00b07b00
/// `CSpeedTreeRT::SetWindStrength` (Xbox PDB): with a strength of zero or more (a NaN is
/// rejected through `SetError`), a second and a third value equal to the double at `0101a6b0`
/// are replaced by the wind engine's `+4` and `+0` floats, the three go to the wind engine's
/// `00b37470` (the strength is the first), whose float result is kept; a branch or frond wind
/// method of 1 invalidates that geometry (`+0x12`), and the leaf geometry's `00b27820` runs
/// unless the leaf wind method is not 1 and the wind engine's rocking-leaves flag (`+0x14`)
/// is clear. Returns the engine's result (0 after an error).
pub fn set_wind_strength(
    e: &mut Engine,
    this: Ptr<CSpeedTreeRT>,
    strength: f32,
    second: f32,
    third: f32,
) -> f32 {
    let mut result = 0.0f32.to_bits();
    speedtree_try(e, NAME_SET_WIND_STRENGTH, |e| {
        let zero: f64 = e.global(0x0101_2060);
        if x87_load32(strength.to_bits()) >= zero {
            let sentinel: f64 = e.global(0x0101_a6b0);
            let mut second = second.to_bits();
            let mut third = third.to_bits();
            if x87_load32(second) == sentinel {
                let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                second = pushed_float(e, wind.addr() + 4);
            }
            if x87_load32(third) == sentinel {
                let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                third = pushed_float(e, wind.addr());
            }
            let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
            let value = typed_call!(
                FAMILY,
                0x00b3_7470,
                run_00b32410::wind_engine_set_strength(
                    e,
                    wind.cast(),
                    f32::from_bits(x87_quiet_bits(strength.to_bits())),
                    f32::from_bits(x87_quiet_bits(second)),
                    f32::from_bits(x87_quiet_bits(third))
                )
            );
            result = x87_quiet_bits(value.to_bits());
            if typed_call!(FAMILY, 0x00b0_76c0, branch_wind_method(e, this)) == 1 {
                let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
                if !geometry.is_null() {
                    e.mem.set_u8(geometry.addr() + 0x12, 0);
                }
            }
            if typed_call!(FAMILY, 0x00b0_78e0, frond_wind_method(e, this)) == 1 {
                let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
                if !geometry.is_null() {
                    e.mem.set_u8(geometry.addr() + 0x12, 0);
                }
            }
            if typed_call!(FAMILY, 0x00b0_74f0, leaf_wind_method(e, this)) == 1 || {
                let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                e.mem.u8(wind.addr() + 0x14) != 0
            } {
                let leaf_geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
                typed_call!(
                    FAMILY,
                    0x00b2_7820,
                    frond_leaf_geometry::invalidate(e, leaf_geometry.cast())
                );
            }
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4f74));
        }
    });
    f32::from_bits(result)
}

// Typed from 00b07db0
/// A static function (`cdecl`, one word): `00b07f20` on the static at `011f8d84` with the low
/// 16 bits of the argument (unnamed in the engine map).
pub fn set_num_wind_matrices(e: &mut Engine, value: u16) {
    speedtree_try(e, NAME_SET_NUM_WIND_MATRICES, |e| {
        typed_call!(
            FAMILY,
            0x00b0_7f20,
            resize_wind_matrices(e, Ptr::new(WIND_MATRIX_SPAN), value)
        );
    });
}

// Typed from 00b07f20
/// Sets the number of wind matrices of the table `this` (the static at `011f8d84`: the count
/// word at `+0`, the array of 0x40-byte matrices at `+4`; unnamed in the engine map). A changed
/// count frees the old array, stores the count and allocates `count * 0x40` bytes, constructing
/// each matrix with `00b3ccb0`. Resets every matrix with `00b3ccd0`.
/// The exception frame is not translated.
pub fn resize_wind_matrices(e: &mut Engine, this: Ptr, count: u16) {
    let base = this.addr();
    if e.mem.u16(base) != count {
        let old = e.mem.u32(base + 4);
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
        e.mem.set_u16(base, count);
        let size = u32::from(count) * 0x40;
        let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
        if block != 0 {
            for index in 0..u32::from(count) {
                let element = block.wrapping_add(index * 0x40);
                typed_call!(
                    FAMILY,
                    0x00b3_ccb0,
                    extents::construct_matrix(e, Ptr::new(element))
                );
            }
        }
        e.mem.set_u32(base + 4, block);
    }
    for index in 0..u32::from(count) {
        let element = e.mem.u32(base + 4).wrapping_add(index * 0x40);
        typed_call!(FAMILY, 0x00b3_ccd0, extents::identity(e, Ptr::new(element)));
    }
}

// Typed from 00b08050
/// `CSpeedTreeRT::SetLocalMatrices` (Xbox PDB): before `Compute`, when `first + count - 1` is
/// below the matrix count word at `011f8d84`, hands both to the wind engine's
/// `SetLocalMatrices` (`00b37570`); otherwise reports through `SetError` (a range error, or
/// that the tree is already computed).
pub fn set_local_matrices(e: &mut Engine, this: Ptr<CSpeedTreeRT>, first: u32, count: u32) {
    speedtree_try(e, NAME_SET_LOCAL_MATRICES, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) == 0 {
            let limit = u32::from(e.global::<u16>(WIND_MATRIX_SPAN));
            if first.wrapping_add(count).wrapping_sub(1) < limit {
                let wind = e.get(this, CSpeedTreeRT::m_pWindEngine);
                typed_call!(
                    FAMILY,
                    0x00b3_7570,
                    super::wind::set_local_matrices(
                        e,
                        Ptr::new(OneWord::one_word(wind)),
                        first,
                        count
                    )
                );
            } else {
                typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_5034));
            }
        } else {
            typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_4ff0));
        }
    });
}

// Typed from 00b084f0
/// A static function (`cdecl`, one word): stores the low byte of the argument at `011f8b78`
/// (unnamed in the engine map).
pub fn set_discrete_leaf_lod(e: &mut Engine, value: u32) {
    e.set_global(DISCRETE_LEAF_LOD_FLAG, value.to_le_bytes()[0]);
}

// Typed from 00b08500
/// Hands two floats (through the x87 stack) to the engine's `00b2bdc0` (unnamed in the engine
/// map).
pub fn set_lod_distances(e: &mut Engine, this: Ptr<CSpeedTreeRT>, first: f32, second: f32) {
    let engine = e.mem.u32(this.addr());
    typed_call!(
        FAMILY,
        0x00b2_bdc0,
        super::treeengine::set_lod_distances(
            e,
            Ptr::new(engine),
            f32::from_bits(x87_quiet_bits(first.to_bits())),
            f32::from_bits(x87_quiet_bits(second.to_bits()))
        )
    );
}

// Typed from 00b085a0
/// `CSpeedTreeRT::GetDiscreteFrondLodLevel` (Xbox PDB): truncates `(1 - level) * count`
/// with the frond level count. The signed result equal to the count is pulled back one.
/// A level of -1 uses the tree's current level.
pub fn get_discrete_frond_lod_level(e: &mut Engine, this: Ptr<CSpeedTreeRT>, level: f32) -> u16 {
    let mut level = level.to_bits();
    let sentinel: f64 = e.global(0x0101_a6b0);
    if x87_load32(level) == sentinel {
        level = typed_call!(
            scene::FAMILY,
            0x00b0_8440,
            scene::speedtree::get_lod_level(e, this.cast())
        )
        .to_bits();
    }
    let count = typed_call!(FAMILY, 0x00b0_8730, frond_lod_count(e, this));
    let scaled = x87_mul(x87_sub(1.0, x87_load32(level)), f64::from(count));
    let result = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, scaled));
    let [low, high, ..] = result.to_le_bytes();
    let mut discrete = u16::from_le_bytes([low, high]);
    if i32::from(i16::from_le_bytes([low, high])) == i32::from(count) {
        discrete = discrete.wrapping_sub(1);
    }
    discrete
}

// Typed from 00b0d5d0
/// Reads `m_pUserData` (Xbox PDB). The tree node searches this string for the `~CF` tag.
pub fn tree_user_data_word(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u32 {
    e.get(this, CSpeedTreeRT::m_pUserData).addr()
}

// Typed from 00b08730
/// `m_usNumFrondLodLevels` (Xbox PDB, `+0x64`) of the tree (unnamed in the engine map).
pub fn frond_lod_count(e: &mut Engine, this: Ptr<CSpeedTreeRT>) -> u16 {
    e.get(this, CSpeedTreeRT::m_usNumFrondLodLevels)
}

// Typed from 00b08750
/// Clears a vector of the branch geometry when the tree has one (unnamed in the engine map):
/// `00ac2f70` on the geometry's `+0x70` (`m_vColors` in the Xbox PDB).
pub fn clear_branch_colors(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
    if !geometry.is_null() {
        e.call(0x00ac_2f70, &args![geometry.addr() + 0x70]);
    }
}

// Typed from 00b08780
/// Clears the wind vectors of the branch geometry when the tree has one (unnamed in the engine
/// map): `0044a0a0` on its `+0x160` (`m_vWindWeights` in the Xbox PDB), then the clear of
/// `00b0dc10` on its `+0x178` (`m_vWindMatrixIndices`).
pub fn clear_branch_wind(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
    if !geometry.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0044_a0a0,
            forms::word_vector::word_vector_clear(e, geometry.addr() + 0x160)
        );
        typed_call!(
            FAMILY,
            0x00b0_dc10,
            tree_file::clear_byte_vector(e, geometry.byte_add(0x178))
        );
    }
}

// Typed from 00b087d0
/// Frees the transient parts of a computed tree (unnamed in the engine map): the projected
/// shadow (`+0x50`: its self-shadow map string at `+0x24` is tidied away, the block is freed
/// and the pointer cleared) and the texture-coordinate vector (`0044a0a0` on `+0x148`) of the
/// branch geometry and of the frond geometry (`+0x60`) when there are any. The exe's delete
/// flag is the compile-time constant 1, so the shadow's block is always freed.
pub fn delete_transient_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    let shadow = e.get(this, CSpeedTreeRT::m_pProjectedShadow);
    if !shadow.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, shadow.addr() + 0x24, true, 0)
        );
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, shadow]);
        e.set(this, CSpeedTreeRT::m_pProjectedShadow, Ptr::NULL);
    }
    let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
    if !geometry.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0044_a0a0,
            forms::word_vector::word_vector_clear(e, geometry.addr() + 0x148)
        );
    }
    let geometry = e.get(this, CSpeedTreeRT::m_pFrondGeometry);
    if !geometry.is_null() {
        typed_call!(
            forms::FAMILY,
            0x0044_a0a0,
            forms::word_vector::word_vector_clear(e, geometry.addr() + 0x148)
        );
    }
}

// Typed from 00b088b0
/// Runs `00b28ed0` on the leaf geometry when the tree has one (unnamed in the engine map).
pub fn delete_leaf_geometry_data(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    let geometry = e.get(this, CSpeedTreeRT::m_pLeafGeometry);
    if !geometry.is_null() {
        typed_call!(
            FAMILY,
            0x00b2_8ed0,
            frond_leaf_geometry::free_lod_arrays(e, geometry.cast())
        );
    }
}

// Typed from 00b088d0
/// Deletes the branch geometry of a computed tree that has one, has no instance data and is the
/// only user of its shared count (unnamed in the engine map): the geometry's destructor
/// (`00b2e9c0`), its block freed (the exe's delete flag is the constant 1), the tree's pointer
/// cleared and the engine's branch-geometry pointer (`+0x5C`) cleared.
pub fn delete_branch_geometry(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    speedtree_try(e, NAME_DELETE_BRANCH_GEOMETRY, |e| {
        if e.get(this, CSpeedTreeRT::m_bTreeComputed) != 0
            && !e.get(this, CSpeedTreeRT::m_pBranchGeometry).is_null()
            && e.get(this, CSpeedTreeRT::m_pInstanceData).is_null()
        {
            let count = e.get(this, CSpeedTreeRT::m_pInstanceRefCount);
            if e.mem.u32(count.addr()) == 1 {
                let geometry = e.get(this, CSpeedTreeRT::m_pBranchGeometry);
                if !geometry.is_null() {
                    typed_call!(
                        FAMILY,
                        0x00b2_e9c0,
                        geometry_storage::destruct(e, geometry.cast())
                    );
                    e.call(DEALLOCATE, &args![MEMORY_MANAGER, geometry]);
                }
                e.set(this, CSpeedTreeRT::m_pBranchGeometry, Ptr::NULL);
                let engine = e.get(this, CSpeedTreeRT::m_pEngine);
                if !engine.is_null() {
                    e.mem.set_u32(engine.addr() + 0x5C, 0);
                }
            }
        }
    });
}

// Typed from 00b08c80
/// `CSpeedTreeRT::GetBoundingBox` (Xbox PDB): copies the 0x18 bytes of the tree sizes
/// (`+0x40`: the box's six floats) to `box_out`; a null address reports through `SetError`.
pub fn get_bounding_box(e: &mut Engine, this: Ptr<CSpeedTreeRT>, box_out: u32) {
    if box_out != 0 {
        let sizes = e.get(this, CSpeedTreeRT::m_pTreeSizes);
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, box_out, sizes.addr(), 0x18u32)
        );
    } else {
        typed_call!(FAMILY, 0x00b0_9270, set_error(e, 0x010a_5118));
    }
}

// Typed from 00b08cc0
/// The static lighting of the leaves (unnamed in the engine map): takes the bounding box,
/// forms its centre (`(max + min) * [01011588]` per axis, the double), and runs the lighting
/// engine's `ComputeLeafStaticLighting` (`00b2a210`) with the centre, the engine's word at `+0xEC`
/// and the leaf level count (`00b08710`).
pub fn compute_leaf_static_lighting(e: &mut Engine, this: Ptr<CSpeedTreeRT>) {
    speedtree_try(e, NAME_COMPUTE_LEAF_STATIC_LIGHTING, |e| {
        e.with_stack(0x24, |e, frame| {
            let bounds = frame.addr();
            let centre = frame.addr() + 0x18;
            typed_call!(FAMILY, 0x00b0_8c80, get_bounding_box(e, this, bounds));
            let half: f64 = e.global(0x0101_1588);
            let mut sums = [0u32; 3];
            for (axis, slot) in (0u32..).zip(&mut sums) {
                let axis = 4 * axis;
                let sum = x87_add(fld(e, bounds + 0xC + axis), operand(e, bounds + axis));
                *slot = x87_store32(x87_mul(sum, half));
            }
            for (axis, bits) in (0u32..).zip(sums) {
                e.mem.set_u32(centre + 4 * axis, x87_quiet_bits(bits));
            }
            let engine = e.mem.u32(this.addr());
            let large_percent = e.mem.u32(engine + 0xEC);
            let levels = typed_call!(
                scene::FAMILY,
                0x00b0_8710,
                scene::speedtree::leaf_lod_levels(e, this.cast())
            );
            let lighting = e.get(this, CSpeedTreeRT::m_pLightingEngine);
            typed_call!(
                FAMILY,
                0x00b2_a210,
                super::lightingengine::compute_leaf_lighting(
                    e,
                    Ptr::new(OneWord::one_word(lighting)),
                    centre,
                    large_percent,
                    OneWord::one_word(levels) as i32
                )
            );
        });
    });
}

// Typed from 00b08ec0
/// A static function (`cdecl`, one word; unnamed in the engine map) over every tree in the
/// shared list of unique trees (the vector at `011f8bdc`, under the critical section at
/// `011f8bc4`, entered and left through `EnterCriticalSection` and `LeaveCriticalSection`):
/// with 0, a tree whose branch wind method is 1 gets the branch geometry invalidated (`+0x12`),
/// one whose frond wind method is 1 the frond geometry, and the leaf geometry's `00b27820`
/// runs unless the leaf wind method is not 1 and the rocking-leaves flag is clear; with 1,
/// `00b27820` runs on the leaf geometry and the simple billboard's valid byte (`+0x30`) is
/// cleared; any other value does nothing. The critical section is entered and left inside the try
/// states with no unwind action: a throw between them leaves it held, in the exe as here.
pub fn notify_trees(e: &mut Engine, mode: i32) {
    speedtree_try(e, NAME_NOTIFY_ALL_TREES_OF_EVENT, |e| {
        e.call(ENTER_CRITICAL_SECTION, &args![UNIQUE_TREES_LOCK]);
        e.with_stack(0x18, |e, frame| {
            let begin = frame;
            let end = frame.addr() + 8;
            let first = e.global::<u32>(UNIQUE_TREES + 0x0C);
            iterator_at(e, begin.addr(), first, UNIQUE_TREES);
            loop {
                let last = e.global::<u32>(UNIQUE_TREES + 0x10);
                iterator_at(e, end, last, UNIQUE_TREES);
                if iterators_equal(e, begin.addr(), end) {
                    break;
                }
                if mode == 0 {
                    let slot = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    let tree = Ptr::<CSpeedTreeRT>::new(e.mem.u32(slot));
                    if typed_call!(FAMILY, 0x00b0_76c0, branch_wind_method(e, tree)) == 1 {
                        let slot = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        let tree = e.mem.u32(slot);
                        let geometry = e.mem.u32(tree + 4);
                        e.mem.set_u8(geometry + 0x12, 0);
                    }
                    let slot = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    let tree = Ptr::<CSpeedTreeRT>::new(e.mem.u32(slot));
                    if typed_call!(FAMILY, 0x00b0_78e0, frond_wind_method(e, tree)) == 1 {
                        let slot = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        let tree = e.mem.u32(slot);
                        let geometry = e.mem.u32(tree + 0x60);
                        e.mem.set_u8(geometry + 0x12, 0);
                    }
                    let slot = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    let tree = Ptr::<CSpeedTreeRT>::new(e.mem.u32(slot));
                    let mut run = typed_call!(FAMILY, 0x00b0_74f0, leaf_wind_method(e, tree)) == 1;
                    if !run {
                        let slot = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        let tree = e.mem.u32(slot);
                        let wind = e.mem.u32(tree + 0x10);
                        run = e.mem.u8(wind + 0x14) != 0;
                    }
                    if run {
                        let slot = typed_call!(
                            FAMILY,
                            0x00b0_ebb0,
                            tree_file::dereference_iterator(e, begin)
                        );
                        let tree = e.mem.u32(slot);
                        let leaf_geometry = e.mem.u32(tree + 8);
                        typed_call!(
                            FAMILY,
                            0x00b2_7820,
                            frond_leaf_geometry::invalidate(e, Ptr::new(leaf_geometry))
                        );
                    }
                } else if mode == 1 {
                    let slot = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    let tree = e.mem.u32(slot);
                    let leaf_geometry = e.mem.u32(tree + 8);
                    typed_call!(
                        FAMILY,
                        0x00b2_7820,
                        frond_leaf_geometry::invalidate(e, Ptr::new(leaf_geometry))
                    );
                    let slot = typed_call!(
                        FAMILY,
                        0x00b0_ebb0,
                        tree_file::dereference_iterator(e, begin)
                    );
                    let tree = e.mem.u32(slot);
                    let billboard = e.mem.u32(tree + 0x14);
                    e.mem.set_u8(billboard + 0x30, 0);
                }
                typed_call!(
                    FAMILY,
                    0x00b0_ec20,
                    tree_file::advance_word_iterator(e, begin)
                );
            }
        });
        e.call(LEAVE_CRITICAL_SECTION, &args![UNIQUE_TREES_LOCK]);
    });
}

// Typed from 00b09270
/// `CSpeedTreeRT::SetError` (Xbox PDB), `cdecl`: stores the message, a C string, in the static
/// error string at `011f8ba4` (`std::string::assign(char *, length)`, `0044a7f0`, with the
/// length from `strlen`, `00ec6130`).
pub fn set_error(e: &mut Engine, message: u32) {
    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, message));
    typed_call!(
        forms::FAMILY,
        0x0044_a7f0,
        forms::debug_string::assign_chars(e, ERROR_STRING, message, length)
    );
}
