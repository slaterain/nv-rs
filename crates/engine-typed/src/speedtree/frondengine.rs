//! SpeedTreeRT's frond engine (Xbox PDB unit `SpeedTree/frondengine`): tree-file settings,
//! frond guide collection and sorting, detail levels and blade or cross-section geometry.
//!
//! The PC vectors carry a checked-iterator proxy; their elements and the engine's fields stay in
//! guest memory. The x87 steps and stores follow the precision of the running thread.
//! ADR-0013 leaves the destructor-only frames unbuilt at 00b17fd0, 00b181b0, 00b18340, 00b188d0, 00b189f0, 00b18b70, 00b18fd0, 00b19ad0, 00b1b000, 00b1c850, 00b1d8a0, 00b1da90, 00b1df10, 00b1e090 and 00b1e170. Their guest objects leak on a throw.

use super::branch::{checked_iterator, vector_at, vector_len, INVALID_PARAMETER, OPERATOR_DELETE};
use super::{
    branch, frond_leaf_geometry, geometry, idv_random, indexedgeometry, run_00b0eca0, speedtreert,
    spline, tree_file, FAMILY,
};
use crate::{crt, forms, image, scene};
use engine_core::abi::OneWord;
use engine_core::abi::{Arg, Words};
use engine_core::ptr::{Inline, Ptr};
use engine_core::x87::{
    fistp_chop64, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet,
    x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

const ANGLE_DIVISOR: u32 = 0x010a_4d90;
const COS: u32 = 0x00ec_9f30;
const SIN: u32 = 0x00ec_a060;

/// `[010173f0]`: the `npos` the string assignments pass as their count.
const STRING_NPOS: u32 = 0x0101_73f0;
/// The exception object constructor (`00b09480`: this, message string, flag), the base
/// exception constructor (`00ec78e0`) and `_CxxThrowException` (`00ec7894`; it does not return).
const BASE_EXCEPTION_CONSTRUCT: u32 = 0x00ec_78e0;
const THROW: u32 = 0x00ec_7894;
/// The throw information of the file's `throw` statements (`01170384`) and of the "frond
/// vertices exceed" exception (`0117105c`), and that exception's vtable (`010a307c`).
const THROW_INFO: u32 = 0x0117_0384;
const OVERFLOW_THROW_INFO: u32 = 0x0117_105c;
const OVERFLOW_EXCEPTION_VTABLE: u32 = 0x010a_307c;
/// `vsprintf` (`00ec6cc4`).
const VSPRINTF: u32 = 0x00ec_6cc4;
/// The proxy allocation of the checked-iterator `std::vector` constructor (`0044d670`, `cdecl`,
/// `(1, 0)`).
const ALLOCATE_PROXY: u32 = 0x0044_d670;
const FLOAT_VECTOR_PUSH: u32 = 0x0065_78e0;
const FLOAT_VECTOR_AT: u32 = 0x0065_78b0;
const FLOAT_VECTOR_TIDY: u32 = 0x0065_f240;
const FLOAT_VECTOR_RELEASE: u32 = 0x0065_d6e0;
const VERTEX_VECTOR_TIDY: u32 = 0x00b1_e970;
/// The constants the file reads (all by address, as the exe does): `1.0` and `0.0` (`double`s),
/// `0.5` (`float`), the `double` the length and radius are scaled by (`01011588`), `180.0`-style
/// divisor base (`double`), the mirroring factor (`double`), the minimum normal length (`float`),
/// the texture-coordinate scale (`float`), the angle offset (`float`), the upper bound of the
/// random texture angle (`float`) and the default large-retention percent (`float`).
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_FLOAT: u32 = 0x0101_6248;
const SCALE_DOUBLE: u32 = 0x0101_1588;
const BLADE_ANGLE_NUMERATOR: u32 = 0x0104_ed58;
const MIRROR_FACTOR: u32 = 0x0101_a6b0;
const MINIMUM_NORMAL_LENGTH: u32 = 0x010a_54ec;
const TEXTURE_SCALE: u32 = 0x010a_54e8;
const PROFILE_ANGLE_OFFSET: u32 = 0x011f_8c9c;
const RANDOM_UPPER_BOUND: u32 = 0x0101_7130;
const LARGE_RETENTION_DEFAULT: u32 = 0x0101_81bc;
/// The text of the default profile spline (`010a54f0`) and the messages (`010a558c`,
/// `010a55ac`, `010a55dc`, `010a55f8`).
const DEFAULT_PROFILE_TEXT: u32 = 0x010a_54f0;
const MALFORMED_FROND_MESSAGE: u32 = 0x010a_558c;
const MALFORMED_TEXTURE_MESSAGE: u32 = 0x010a_55ac;
const VERTICES_EXCEED_MESSAGE: u32 = 0x010a_55dc;
const DEFAULT_REACHED_MESSAGE: u32 = 0x010a_55f8;
/// The destructor the linker shares between the empty classes (`CVec`, `CIdvRandom`): it does
/// nothing (`00aa7830`).
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;
/// The `std::vector<CVec>` helpers of `operator=` (`00b1d130`): clear (`00b1e750`), assign over
/// a range (`00b236a0`), construct a range at the end (`00b25a90`) and reserve (`00b1f590`).
const VECTOR_CLEAR: u32 = 0x00b1_e750;
/// The `std::vector<float>` helpers of `operator=` (`00b1d5d0`): clear (`0044a0a0`), copy a range
/// (`0044d600`), construct a range at the end (`0060c320`) and reserve (`0044a240`).
const FLOAT_COPY_RANGE: u32 = 0x0044_d600;
const FLOAT_CONSTRUCT_RANGE: u32 = 0x0060_c320;
/// The most elements the guide vector (`0xFFFFFFFF / 0x38`) and the texture vector
/// (`0xFFFFFFFF / 0x2C`) can hold.
const GUIDE_LIMIT: u32 = 0x0492_4924;
const TEXTURE_LIMIT: u32 = 0x05d1_745d;

image! {
    /// Checked MSVC vector proxy, allocator and storage pointers.
    pub struct StlVector / StlVectorImage: 0x18 {
        0x00 proxy: Ptr,
        0x04 _unknown: u32,
        0x08 allocator: u32,
        0x0C first: Ptr,
        0x10 last: Ptr,
        0x14 end: Ptr,
    }

    /// Three coordinates.
    pub struct CVec3 / CVec3Image: 0x0C {
        0x00 coordinates: [f32; 3],
    }

    /// A 3 by 3 rotation.
    pub struct CRotTransform / CRotTransformImage: 0x24 {
        0x00 matrix: [f32; 9],
    }

    /// `CFrondEngine` (Xbox PDB), 0x84 bytes on the PC: the three `std::vector`s are 8 bytes
    /// larger than on the Xbox (0x18 instead of 0x10), so the offsets after `m_vGuides` are 8
    /// higher than in the PDB, and 0x10 higher after `m_vGuideLods`.
    pub struct CFrondEngine / CFrondEngineImage: 0x84 {
        /// `m_pGeometry` (Xbox PDB).
        0x00 m_pGeometry: Ptr,
        /// `m_pLightingEngine` (Xbox PDB).
        0x04 m_pLightingEngine: Ptr,
        /// `m_vGuides` (Xbox PDB `+0x08`): a `std::vector<SFrondGuide>`.
        0x08 m_vGuides: Inline<StlVector> = [u32; 6],
        /// `m_vGuideLods` (Xbox PDB `+0x18`): a vector of `std::vector<SFrondGuide>`.
        0x20 m_vGuideLods: Inline<StlVector> = [u32; 6],
        /// `m_eFrondType` (Xbox PDB `+0x28`).
        0x38 m_eFrondType: u32,
        /// `m_nNumBlades` (Xbox PDB `+0x2C`).
        0x3C m_nNumBlades: u32,
        /// `m_pProfile` (Xbox PDB `+0x30`): a `CIdvBezierSpline *`.
        0x40 m_pProfile: Ptr,
        /// `m_nProfileSegments` (Xbox PDB `+0x34`).
        0x44 m_nProfileSegments: u32,
        /// `m_nLevel` (Xbox PDB `+0x38`).
        0x48 m_nLevel: u32,
        /// `m_bEnabled` (Xbox PDB `+0x3C`).
        0x4C m_bEnabled: u8,
        0x4D _pad: [u8; 3],
        /// `m_vTextures` (Xbox PDB `+0x40`): a `std::vector<SFrondTexture>`.
        0x50 m_vTextures: Inline<StlVector> = [u32; 6],
        /// `m_nNumLodLevels` (Xbox PDB `+0x50`).
        0x68 m_nNumLodLevels: u32,
        /// `m_fMaxSurfaceAreaPercent` (Xbox PDB `+0x54`).
        0x6C m_fMaxSurfaceAreaPercent: f32,
        /// `m_fMinSurfaceAreaPercent` (Xbox PDB `+0x58`).
        0x70 m_fMinSurfaceAreaPercent: f32,
        /// `m_fReductionFuzziness` (Xbox PDB `+0x5C`).
        0x74 m_fReductionFuzziness: f32,
        /// `m_fLargeRetentionPercent` (Xbox PDB `+0x60`).
        0x78 m_fLargeRetentionPercent: f32,
        /// `m_nMinLengthSegments` (Xbox PDB `+0x64`).
        0x7C m_nMinLengthSegments: u32,
        /// `m_nMinCrossSegments` (Xbox PDB `+0x68`).
        0x80 m_nMinCrossSegments: u32,
    }

    /// `SFrondVertex` (Xbox PDB), 0x38 bytes (no `std::vector` inside, so the same on the PC).
    pub struct SFrondVertex / SFrondVertexImage: 0x38 {
        /// `m_cPos` (Xbox PDB).
        0x00 m_cPos: Inline<CVec3> = [f32; 3],
        /// `m_cTrans` (Xbox PDB).
        0x0C m_cTrans: Inline<CRotTransform> = [f32; 9],
        /// `m_fCrossSectionWeight` (Xbox PDB).
        0x30 m_fCrossSectionWeight: f32,
        /// `m_nWindGroup` (Xbox PDB).
        0x34 m_nWindGroup: i32,
    }

    /// `SFrondGuide` (Xbox PDB), 0x38 bytes on the PC (its vertex vector is 8 bytes larger).
    pub struct SFrondGuide / SFrondGuideImage: 0x38 {
        /// `m_vVertices` (Xbox PDB): a `std::vector<SFrondVertex>`.
        0x00 m_vVertices: Inline<StlVector> = [u32; 6],
        /// `m_fLength` (Xbox PDB `+0x10`).
        0x18 m_fLength: f32,
        /// `m_fRadius` (Xbox PDB `+0x14`).
        0x1C m_fRadius: f32,
        /// `m_chFrondMapIndex` (Xbox PDB `+0x18`).
        0x20 m_chFrondMapIndex: u8,
        0x21 _pad: [u8; 3],
        /// `m_fOffsetAngle` (Xbox PDB `+0x1C`).
        0x24 m_fOffsetAngle: f32,
        /// `m_fSurfaceArea` (Xbox PDB `+0x20`).
        0x28 m_fSurfaceArea: f32,
        /// `m_fFuzzySurfaceArea` (Xbox PDB `+0x24`).
        0x2C m_fFuzzySurfaceArea: f32,
        /// `m_nVertexStartIndex` (Xbox PDB `+0x28`).
        0x30 m_nVertexStartIndex: u32,
        /// `m_nVerticesPerGuideVertex` (Xbox PDB `+0x2C`).
        0x34 m_nVerticesPerGuideVertex: u32,
    }

    /// `SFrondTexture` (Xbox PDB), 0x2C bytes: a `CIdvFilename` (a 0x1C-byte `std::string`) at
    /// `+0`, then the floats below.
    pub struct SFrondTexture / SFrondTextureImage: 0x2C {
        0x00 m_cFilename: [u32; 7],
        /// `m_fAspectRatio` (Xbox PDB).
        0x1C m_fAspectRatio: f32,
        /// `m_fSizeScale` (Xbox PDB).
        0x20 m_fSizeScale: f32,
        /// `m_fMinAngleOffset` (Xbox PDB).
        0x24 m_fMinAngleOffset: f32,
        /// `m_fMaxAngleOffset` (Xbox PDB).
        0x28 m_fMaxAngleOffset: f32,
    }
}

/// `FISTP qword` with the truncating rounding control (the exe sets the control word's rounding
/// bits to 11 around it), low dword: the "integer indefinite" `0x8000000000000000` of a NaN or
/// an out-of-range value has a zero low word.
fn truncate_low(value: f64) -> u32 {
    crt::low_word(u64::from_ne_bytes(fistp_chop64(value).to_ne_bytes()))
}

/// `FLD dword` quiets a signalling NaN.
fn ld(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// A memory operand of an x87 arithmetic instruction.
fn m32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

/// `FSTP dword` of an x87 value.
fn st(e: &mut Engine, address: u32, value: f64) {
    e.mem.set_u32(address, x87_store32(value));
}

fn narrow(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

fn mlocal(value: f32) -> f64 {
    x87_m32(value.to_bits())
}

#[allow(clippy::cast_possible_truncation)]
fn low_u16(value: u32) -> u16 {
    value as u16
}

fn wide(value: f32) -> f64 {
    x87_load32(value.to_bits())
}

fn copy_float(e: &mut Engine, to: u32, from: u32) {
    e.mem.set_u32(to, x87_quiet_bits(e.mem.u32(from)));
}

fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for offset in (0..count).map(|i| 4 * i) {
        e.mem.set_u32(
            to.wrapping_add(offset),
            e.mem.u32(from.wrapping_add(offset)),
        );
    }
}

fn ftol(e: &mut Engine, value: f64) -> i32 {
    crt::low_word(typed_call!(
        crt::FAMILY,
        0x00ec_62c0,
        crt::math::ftol2_sse(e, value)
    )) as i32
}

fn scaled_trig(e: &mut Engine, callee: u32, angle: f32, divisor: f64) -> f32 {
    let argument = narrow(x87_div(wide(angle), divisor));
    narrow(e.call(callee, &args![wide(argument)]).f64())
}

/// The capacity of a `std::vector` whose elements are `size` bytes: zero without storage, else
/// `(end - first) / size` as the compiler's signed `IDIV`.
fn vector_capacity(e: &Engine, vector: u32, size: i32) -> u32 {
    if e.mem.u32(vector + 0x0C) == 0 {
        0
    } else {
        (e.mem
            .u32(vector + 0x14)
            .wrapping_sub(e.mem.u32(vector + 0x0C)) as i32
            / size) as u32
    }
}

/// The `push_back` of the exe's `std::vector` instantiations whose elements are `size` bytes:
/// with spare capacity the element at `value` is constructed at the end by `construct`
/// (destination, value, allocator at `this + 8`) and the end advanced by `size`; otherwise the
/// checked insert `insert` (`this`, an out iterator, the iterator at the end, the value) is used.
fn push_back_element(
    e: &mut Engine,
    this: Ptr,
    value: Ptr,
    size: i32,
    construct: impl FnOnce(&mut Engine, u32, u32, u32),
    insert_at_end: impl FnOnce(&mut Engine, Ptr, Ptr, u32, u32, Ptr),
) {
    let base = this.addr();
    let count = vector_len(e, base, size);
    let capacity = vector_capacity(e, base, size);
    if count < capacity {
        let last = e.mem.u32(base + 0x10);
        construct(e, last, value.addr(), base + 8);
        e.mem.set_u32(base + 0x10, last.wrapping_add(size as u32));
    } else {
        let last = e.mem.u32(base + 0x10);
        let proxy = checked_iterator(e, base, last);
        e.with_stack(8, |e, out| {
            insert_at_end(e, this, out, proxy, last, value);
        });
    }
}

/// The checked insert of one element before the iterator (`proxy`, `position`) in the exe's
/// `std::vector` instantiations whose elements are `size` bytes: remembers the index of the
/// position (0 for an empty vector, otherwise after checking that the iterator belongs to the
/// vector), inserts with `insert_n` (`this`, proxy, position, 1, value), then writes to `out`
/// the iterator (proxy, first element) advanced by that index (`advance`: the iterator, the
/// count). Returns `out`.
#[allow(clippy::too_many_arguments)]
fn insert_one(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
    size: i32,
    insert_n: impl FnOnce(&mut Engine, Ptr, u32, u32, Ptr),
    advance: impl FnOnce(&mut Engine, Ptr, i32),
) -> Ptr {
    let base = this.addr();
    let index = if vector_len(e, base, size) == 0 {
        0
    } else {
        let first = e.mem.u32(base + 0x0C);
        let iterator_proxy = checked_iterator(e, base, first);
        if proxy == 0 || proxy != iterator_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32) / size
    };
    insert_n(e, this, proxy, position, value);
    let first = e.mem.u32(base + 0x0C);
    let first_proxy = checked_iterator(e, base, first);
    e.with_stack(8, |e, iterator| {
        e.mem.set_u32(iterator.addr(), first_proxy);
        e.mem.set_u32(iterator.addr() + 4, first);
        advance(e, iterator, index);
        let proxy_out = e.mem.u32(iterator.addr());
        let position_out = e.mem.u32(iterator.addr() + 4);
        e.mem.set_u32(out.addr(), proxy_out);
        e.mem.set_u32(out.addr() + 4, position_out);
    });
    out
}

/// The `clear` of the exe's `std::vector` instantiations: erases the whole range with `erase`
/// (`this`, an out iterator, the iterators at the first and at the last element).
fn erase_all(
    e: &mut Engine,
    this: Ptr,
    erase_vector_range: impl FnOnce(&mut Engine, Ptr, Ptr, u32, u32, u32, u32),
) {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    let last_proxy = checked_iterator(e, base, last);
    let first = e.mem.u32(base + 0x0C);
    let first_proxy = checked_iterator(e, base, first);
    e.with_stack(8, |e, out| {
        erase_vector_range(e, this, out, first_proxy, first, last_proxy, last);
    });
}

/// The checked-iterator `std::vector` constructor: allocates the proxy (`0044d670`), points its
/// first word back at the vector (none when the allocation fails), stores it as the vector's
/// proxy and calls `reserve` (`this`, 0). Returns `this`.
fn construct_vector(
    e: &mut Engine,
    this: Ptr,
    reserve_empty_storage: impl FnOnce(&mut Engine, Ptr),
) -> Ptr {
    let proxy = e.call(ALLOCATE_PROXY, &args![1u32, 0u32]).u32();
    if proxy != 0 {
        e.mem.set_u32(proxy, this.addr());
    }
    e.mem.set_u32(this.addr(), proxy);
    reserve_empty_storage(e, this);
    this
}

/// Reads the iterator (proxy at `+0`, position at `+4`) at `iterator`.
fn iterator_words(e: &Engine, iterator: u32) -> (u32, u32) {
    (e.mem.u32(iterator), e.mem.u32(iterator + 4))
}

/// Formats `format` with the word `value` into a string (`IdvFormatString`), builds the
/// exception object from it (`00b09480`) and throws it (`_CxxThrowException`); the throw does
/// not return in the exe.
fn throw_formatted(e: &mut Engine, format: u32, value: u32) {
    // The message string at +0, the 0x28-byte exception 00b09480 builds (std::exception and
    // its string at +0xc) at +0x20, so the frame runs to +0x48.
    e.with_stack(0x48, |e, frame| {
        let message = frame;
        let object: Ptr = Ptr::new(frame.addr() + 0x20);
        let text = typed_call!(
            FAMILY,
            0x00b1_8860,
            format_string(e, message, Ptr::new(format), value)
        );
        typed_call!(
            FAMILY,
            0x00b0_9480,
            tree_file::construct_parse_error(e, object, text, 0)
        );
        e.call(THROW, &args![object, THROW_INFO]);
    });
}

/// Throws the "default reached in CFrondEngine::Compute()" exception: the message string is
/// built from its text (`0044a4c0`), the exception object from it (`00b09480`) and thrown; the
/// throw does not return in the exe.
fn throw_default_reached(e: &mut Engine) {
    // The message string at +0, the 0x28-byte exception 00b09480 builds (std::exception and
    // its string at +0xc) at +0x20, so the frame runs to +0x48.
    e.with_stack(0x48, |e, frame| {
        let message = frame;
        let object: Ptr = Ptr::new(frame.addr() + 0x20);
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, message.addr(), DEFAULT_REACHED_MESSAGE)
        );
        typed_call!(
            FAMILY,
            0x00b0_9480,
            tree_file::construct_parse_error(e, object, message, 0)
        );
        e.call(THROW, &args![object, THROW_INFO]);
    });
}

// Typed from 00b17fd0
/// `CFrondEngine::CFrondEngine` (Xbox PDB): clears the geometry and lighting-engine pointers,
/// constructs the guide vector (`00b1d8a0`), the guide-lod vector (`00b31270`) and the texture
/// vector (`00b1e090`), and sets the defaults: frond type 1, 2 blades, 4 profile segments,
/// level 1, disabled, 4 LOD levels, a maximum surface-area percent of 1, minimum percent and
/// fuzziness 0, a large-retention percent copied from `010181bc`, 2 minimum length segments and
/// 1 minimum cross-section segment. The profile is a new 0x84-byte spline constructed from the
/// string at `010a54f0` (none when the allocation fails). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.set(this.cast(), CFrondEngine::m_pGeometry, Ptr::NULL);
    e.set(this.cast(), CFrondEngine::m_pLightingEngine, Ptr::NULL);
    typed_call!(
        FAMILY,
        0x00b1_d8a0,
        construct_guide_vector(e, Ptr::new(base + 8))
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, Ptr::new(base + 0x20))
    );
    e.set(this.cast(), CFrondEngine::m_eFrondType, 1);
    e.set(this.cast(), CFrondEngine::m_nNumBlades, 2);
    e.set(this.cast(), CFrondEngine::m_nProfileSegments, 4);
    e.set(this.cast(), CFrondEngine::m_nLevel, 1);
    e.set(this.cast(), CFrondEngine::m_bEnabled, 0);
    typed_call!(
        FAMILY,
        0x00b1_e090,
        construct_texture_vector(e, Ptr::new(base + 0x50))
    );
    e.set(this.cast(), CFrondEngine::m_nNumLodLevels, 4);
    e.set(this.cast(), CFrondEngine::m_fMaxSurfaceAreaPercent, 1.0);
    e.set(this.cast(), CFrondEngine::m_fMinSurfaceAreaPercent, 0.0);
    e.set(this.cast(), CFrondEngine::m_fReductionFuzziness, 0.0);
    copy_float(e, base + 0x78, LARGE_RETENTION_DEFAULT);
    e.set(this.cast(), CFrondEngine::m_nMinLengthSegments, 2);
    e.set(this.cast(), CFrondEngine::m_nMinCrossSegments, 1);
    let memory = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 0x84)).addr();
    e.with_stack(0x1C, |e, text| {
        let spline = if memory != 0 {
            let text = typed_call!(
                forms::FAMILY,
                0x0044_a4c0,
                forms::debug_string::construct_from_text(e, text.addr(), DEFAULT_PROFILE_TEXT)
            );
            typed_call!(
                FAMILY,
                0x00b3_7660,
                spline::cidv_bezier_spline_constructor(e, Ptr::new(memory), Ptr::new(text))
            )
            .addr()
        } else {
            0
        };
        e.set(this.cast(), CFrondEngine::m_pProfile, Ptr::new(spline));
        if memory != 0 {
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, text.addr(), true, 0u32)
            );
        }
    });
    this
}

// Typed from 00b181b0
/// The destructor of the frond engine (the engine map gives it no name): destroys the profile
/// spline (`00b37880`, then `operator delete`; the delete flag is the constant 1) and clears the
/// pointer, then tidies and frees the proxies of the texture vector (`00b1f9e0`), the guide-lod
/// vector (`00b1f650`) and the guide vector (`00b1ec70`).
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let spline = e.get(this.cast(), CFrondEngine::m_pProfile).addr();
    if spline != 0 {
        typed_call!(
            FAMILY,
            0x00b3_7880,
            spline::cidv_bezier_spline_destructor(e, Ptr::new(spline))
        );
        // `MOV EAX,1; AND EAX,1; JZ`: the delete flag is always set.
        e.call(OPERATOR_DELETE, &args![spline]);
    }
    e.set(this.cast(), CFrondEngine::m_pProfile, Ptr::NULL);
    typed_call!(
        FAMILY,
        0x00b1_f9e0,
        tidy_texture_vector(e, Ptr::new(base + 0x50))
    );
    let proxy = e.mem.u32(base + 0x50);
    e.call(OPERATOR_DELETE, &args![proxy]);
    typed_call!(
        FAMILY,
        0x00b1_f650,
        tidy_lod_vector(e, Ptr::new(base + 0x20))
    );
    let proxy = e.mem.u32(base + 0x20);
    e.call(OPERATOR_DELETE, &args![proxy]);
    typed_call!(
        FAMILY,
        0x00b1_ec70,
        super::vector_storage::tidy_nested_records(e, Ptr::new(base + 8))
    );
    let proxy = e.mem.u32(base + 8);
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b18300
/// Returns `m_nLevel` (`+0x48`) of the frond engine (the engine map gives it no name).
pub fn level(e: &mut Engine, this: Ptr) -> u32 {
    e.get(this.cast(), CFrondEngine::m_nLevel)
}

// Typed from 00b18320
/// Returns `m_bEnabled` (`+0x4C`) of the frond engine (the engine map gives it no name).
pub fn enabled(e: &mut Engine, this: Ptr) -> u8 {
    e.get(this.cast(), CFrondEngine::m_bEnabled)
}

// Typed from 00b18340
/// `CFrondEngine::Parse` (Xbox PDB). Reads the frond settings and texture list. Unrecognized
/// tags go through the formatted parse error.
pub fn parse(e: &mut Engine, this: Ptr, file: Ptr) {
    let mut token = typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    );
    loop {
        match token {
            0x32ca => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nLevel, value);
            }
            0x32cb => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_eFrondType, value);
            }
            0x32cc => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nNumBlades, value);
            }
            0x32cd => {
                let spline =
                    typed_call!(FAMILY, 0x00b1_3970, branch::parse_branch_parameter(e, file));
                typed_call!(FAMILY, 0x00b1_8f60, set_profile(e, this, spline));
            }
            0x32ce => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nProfileSegments, value);
            }
            0x32cf => {
                let value = typed_call!(FAMILY, 0x00b0_6180, speedtreert::parse_bool(e, file));
                e.set(this.cast(), CFrondEngine::m_bEnabled, u8::from(value));
            }
            0x32d0 => {
                if !parse_textures(e, this, file) {
                    return;
                }
            }
            0x32d1 => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nNumLodLevels, value);
            }
            0x32d2 => {
                let value = narrow(
                    (typed_call!(
                        FAMILY,
                        0x00b3_ed20,
                        super::file_access::parse_float(e, file.cast())
                    ) as f64),
                );
                e.set(this.cast(), CFrondEngine::m_fMaxSurfaceAreaPercent, value);
            }
            0x32d3 => {
                let value = narrow(
                    (typed_call!(
                        FAMILY,
                        0x00b3_ed20,
                        super::file_access::parse_float(e, file.cast())
                    ) as f64),
                );
                e.set(this.cast(), CFrondEngine::m_fMinSurfaceAreaPercent, value);
            }
            0x32d4 => {
                let value = narrow(
                    (typed_call!(
                        FAMILY,
                        0x00b3_ed20,
                        super::file_access::parse_float(e, file.cast())
                    ) as f64),
                );
                e.set(this.cast(), CFrondEngine::m_fReductionFuzziness, value);
            }
            0x32d5 => {
                let value = narrow(
                    (typed_call!(
                        FAMILY,
                        0x00b3_ed20,
                        super::file_access::parse_float(e, file.cast())
                    ) as f64),
                );
                e.set(this.cast(), CFrondEngine::m_fLargeRetentionPercent, value);
            }
            0x36b7 => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nMinLengthSegments, value);
            }
            0x36b8 => {
                let value = (typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                ) as u32);
                e.set(this.cast(), CFrondEngine::m_nMinCrossSegments, value);
            }
            _ => {
                throw_formatted(e, MALFORMED_FROND_MESSAGE, token as u32);
                return;
            }
        }
        token = typed_call!(
            FAMILY,
            0x00b3_ed80,
            super::file_access::parse_int(e, file.cast())
        );
        if token == 0x32c9 {
            return;
        }
    }
}

/// The texture list of `Parse` (token `0x32D0`): clears the texture vector, reads the count and
/// for each texture a run of tokens up to `0x36B1`, then appends it. Returns false when a
/// malformed token threw (the exe does not come back from that).
fn parse_textures(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let textures = Ptr::new(this.addr() + 0x50);
    typed_call!(FAMILY, 0x00b1_e2f0, clear_textures(e, textures));
    let count = typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    );
    e.with_stack(0xA0, |e, frame| {
        let parsed = frame.addr();
        let copy = frame.addr() + 0x20;
        let no_path = frame.addr() + 0x40;
        let texture = frame.addr() + 0x60;
        let mut index = 0i32;
        while index < count {
            typed_call!(FAMILY, 0x00b1_d100, construct_texture(e, Ptr::new(texture)));
            copy_float(e, texture + 0x1C, HALF_FLOAT);
            e.mem.set_f32(texture + 0x20, 1.0);
            e.mem.set_f32(texture + 0x24, 0.0);
            e.mem.set_f32(texture + 0x28, 0.0);
            // The first token read is dropped, the second one decides.
            typed_call!(
                FAMILY,
                0x00b3_ed80,
                super::file_access::parse_int(e, file.cast())
            );
            let mut token = typed_call!(
                FAMILY,
                0x00b3_ed80,
                super::file_access::parse_int(e, file.cast())
            );
            loop {
                match token {
                    0x36b2 => {
                        typed_call!(
                            FAMILY,
                            0x00b3_ee40,
                            super::file_access::parse_string(e, file.cast(), Ptr::new(parsed))
                        );
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a730,
                            forms::debug_string::tidy(e, copy, false, 0u32)
                        );
                        let npos: u32 = e.global(STRING_NPOS);
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a580,
                            forms::debug_string::assign_range(e, copy, parsed, 0u32, npos)
                        );
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a730,
                            forms::debug_string::tidy(e, parsed, true, 0u32)
                        );
                        let npos: u32 = e.global(STRING_NPOS);
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a580,
                            forms::debug_string::assign_range(e, texture, copy, 0u32, npos)
                        );
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a730,
                            forms::debug_string::tidy(e, copy, true, 0u32)
                        );
                        let stripped = typed_call!(
                            FAMILY,
                            0x00b0_9f90,
                            tree_file::filename_no_path(e, Ptr::new(texture), Ptr::new(no_path))
                        )
                        .addr();
                        let npos: u32 = e.global(STRING_NPOS);
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a580,
                            forms::debug_string::assign_range(e, texture, stripped, 0u32, npos)
                        );
                        typed_call!(
                            forms::FAMILY,
                            0x0044_a730,
                            forms::debug_string::tidy(e, no_path, true, 0u32)
                        );
                    }
                    0x36b3..=0x36b6 => {
                        let value = narrow(
                            (typed_call!(
                                FAMILY,
                                0x00b3_ed20,
                                super::file_access::parse_float(e, file.cast())
                            ) as f64),
                        );
                        e.mem
                            .set_f32(texture + 0x1C + 4 * (token as u32 - 0x36b3), value);
                    }
                    _ => {
                        throw_formatted(e, MALFORMED_TEXTURE_MESSAGE, token as u32);
                        return false;
                    }
                }
                token = typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                );
                if token == 0x36b1 {
                    break;
                }
            }
            typed_call!(
                FAMILY,
                0x00b1_e1e0,
                push_texture(e, textures, Ptr::new(texture))
            );
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, texture, true, 0u32)
            );
            index += 1;
        }
        true
    })
}

/// The argument words after `IdvFormatString`'s two fixed parameters.
pub struct FormatArguments(Words);

impl Arg for FormatArguments {
    const WORDS: usize = 0;

    fn take(words: &[u32], index: &mut usize) -> Self {
        let arguments = Words::from(&words[*index..]);
        *index = words.len();
        Self(arguments)
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// A variadic argument list, provided in calls from a slice or as one word.
pub trait FormatWords {
    fn words(&self) -> &[u32];
}

impl FormatWords for FormatArguments {
    fn words(&self) -> &[u32] {
        &self.0
    }
}

/// The variadic words a native call supplies after the format string.
#[derive(Clone, Copy)]
pub(super) struct FormatCall<const N: usize>(pub(super) [u32; N]);

impl<const N: usize> Arg for FormatCall<N> {
    const WORDS: usize = N;

    fn take(words: &[u32], index: &mut usize) -> Self {
        Self(core::array::from_fn(|_| u32::take(words, index)))
    }

    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }

    fn put_words(self, out: &mut Words) {
        out.extend_from_slice(&self.0);
    }
}

impl<const N: usize> FormatWords for FormatCall<N> {
    fn words(&self) -> &[u32] {
        &self.0
    }
}

impl FormatWords for u32 {
    fn words(&self) -> &[u32] {
        core::slice::from_ref(self)
    }
}

// Typed from 00b18860
/// `IdvFormatString` (engine map): formats the argument list into a 0x400-byte guest stack buffer
/// with `vsprintf`, then constructs the result string from the buffer.
pub fn format_string(e: &mut Engine, out: Ptr, format: Ptr, arguments: impl FormatWords) -> Ptr {
    let words = arguments.words();
    let argument_bytes =
        u32::try_from(words.len().max(1) * 4).expect("argument list fits in guest memory");
    e.with_stack(0x400 + argument_bytes, |e, frame| {
        let buffer = frame.addr();
        let list = buffer + 0x400;
        for (i, &word) in (0u32..).zip(words) {
            e.mem.set_u32(list + 4 * i, word);
        }
        e.call(VSPRINTF, &args![buffer, format, list]);
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, out.addr(), buffer)
        );
    });
    out
}

// Typed from 00b188d0
/// `CFrondEngine::BeginGuide` (name unconfirmed; the engine map gives it none): appends a new,
/// default-constructed guide to the guide vector (`+8`): builds a temporary `SFrondGuide`
/// (`00b18970`), pushes it (`00b1db40`), then destroys the temporary (its vertex vector is
/// tidied with `00b1e970` and the proxy freed).
pub fn begin_guide(e: &mut Engine, this: Ptr) {
    e.with_stack(0x38, |e, guide| {
        typed_call!(FAMILY, 0x00b1_8970, construct_guide(e, guide));
        typed_call!(
            FAMILY,
            0x00b1_db40,
            push_guide(e, Ptr::new(this.addr() + 8), guide)
        );
        e.call(VERTEX_VECTOR_TIDY, &args![guide]);
        let proxy = e.mem.u32(guide.addr());
        e.call(OPERATOR_DELETE, &args![proxy]);
    });
}

// Typed from 00b18970
/// `SFrondGuide::SFrondGuide` (the engine map gives it no name): constructs the vertex vector
/// (`00b1d8a0`) and zeroes length, radius, map index, offset angle, the two surface areas, the
/// vertex start index and the vertices per guide vertex. Returns `this`.
pub fn construct_guide(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00b1_d8a0, construct_guide_vector(e, this.cast()));
    e.set(this.cast(), SFrondGuide::m_fLength, 0.0);
    e.set(this.cast(), SFrondGuide::m_fRadius, 0.0);
    e.set(this.cast(), SFrondGuide::m_chFrondMapIndex, 0);
    e.set(this.cast(), SFrondGuide::m_fOffsetAngle, 0.0);
    e.set(this.cast(), SFrondGuide::m_fSurfaceArea, 0.0);
    e.set(this.cast(), SFrondGuide::m_fFuzzySurfaceArea, 0.0);
    e.set(this.cast(), SFrondGuide::m_nVertexStartIndex, 0);
    e.set(this.cast(), SFrondGuide::m_nVerticesPerGuideVertex, 0);
    this
}

// Typed from 00b189f0
/// `SFrondGuide`'s destructor (the engine map gives it no name): tidies the vertex vector
/// (`00b1e970`) and frees its proxy.
pub fn destroy_guide(e: &mut Engine, this: Ptr) {
    e.call(VERTEX_VECTOR_TIDY, &args![this]);
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b18a60
/// `CFrondEngine::AddPoint` (name unconfirmed; the engine map gives it none): appends a vertex
/// to the last guide of the guide vector (`+8`): builds an `SFrondVertex` on the stack from the
/// position (three words), the nine matrix words, the cross-section weight (copied through the
/// x87 stack) and the wind group, and pushes it onto the vertex vector of the last guide
/// (`00b1d980`); an empty guide vector takes the invalid-parameter path.
#[allow(clippy::too_many_arguments)]
pub fn add_point(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    m0: u32,
    m1: u32,
    m2: u32,
    m3: u32,
    m4: u32,
    m5: u32,
    m6: u32,
    m7: u32,
    m8: u32,
    weight: f32,
    wind_group: u32,
) {
    e.with_stack(0x38, |e, vertex| {
        typed_call!(FAMILY, 0x00b1_8b20, construct_vertex(e, vertex));
        let v = vertex.addr();
        e.mem.set_u32(v, x);
        e.mem.set_u32(v + 4, y);
        e.mem.set_u32(v + 8, z);
        for (i, word) in (0u32..).zip(&[m0, m1, m2, m3, m4, m5, m6, m7, m8]) {
            e.mem.set_u32(v + 0x0C + 4 * i, *word);
        }
        e.mem.set_u32(v + 0x30, x87_quiet_bits(weight.to_bits()));
        e.mem.set_u32(v + 0x34, wind_group);
        let guides = this.addr() + 8;
        let last = vector_len(e, guides, 0x38).wrapping_sub(1);
        let guide = vector_at(e, guides, last, 0x38);
        typed_call!(FAMILY, 0x00b1_d980, push_vertex(e, Ptr::new(guide), vertex));
    });
}

// Typed from 00b18b20
/// `SFrondVertex::SFrondVertex` (the engine map gives it no name): zeroes the position, builds
/// the identity transform (`00b12af0`), zeroes the cross-section weight and the wind group.
/// Returns `this`.
pub fn construct_vertex(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in [8, 4, 0] {
        e.mem.set_f32(base + offset, 0.0);
    }
    typed_call!(
        FAMILY,
        0x00b1_2af0,
        branch::identity(e, Ptr::new(base + 0x0C))
    );
    e.set(this.cast(), SFrondVertex::m_fCrossSectionWeight, 0.0);
    e.set(this.cast(), SFrondVertex::m_nWindGroup, 0);
    this
}

fn draw_uniform(e: &mut Engine, random: Ptr, low: u32, high: u32) -> f64 {
    f64::from(typed_call!(
        FAMILY,
        0x00b3_f130,
        idv_random::cidv_random_get_uniform(e, random, f32::from_bits(low), f32::from_bits(high))
    ))
}

// Typed from 00b18b70
/// `CFrondEngine::EndGuide` (Xbox PDB): finishes the last guide of the guide vector. Its
/// length (`+0x18`) is the sum of the distances between consecutive vertices (`Distance`,
/// `00b04d40`, each rounded to a float when added). Without frond textures the map index
/// (`+0x20`) of the element of the guide vector at the loop's final index (the exe indexes the
/// guide vector, not the guide's vertices, with it) is cleared, the radius (`+0x1C`) is half the
/// length and the offset angle (`+0x24`) is zero. With textures a random texture is chosen
/// (`GetUniform(0, 100000.0)` truncated, modulo the texture count, stored as the map index),
/// the radius is half the length times the texture's aspect ratio and size scale, and the offset
/// angle is a random value between the texture's two angle offsets, mirrored for odd guide
/// counts. The surface area (`+0x28`) is the length times `area_scale`.
pub fn end_guide(e: &mut Engine, this: Ptr, area_scale: f32) {
    let base = this.addr();
    let guides = base + 8;
    let last_index = vector_len(e, guides, 0x38).wrapping_sub(1);
    let guide = vector_at(e, guides, last_index, 0x38);
    let mut i = 0u32;
    while i < vector_len(e, guide, 0x38).wrapping_sub(1) {
        let next = vector_at(e, guide, i + 1, 0x38);
        let current = vector_at(e, guide, i, 0x38);
        let distance = f64::from(typed_call!(
            scene::FAMILY,
            0x00b0_4d40,
            scene::speedtree::distance(e, Ptr::new(current), Ptr::new(next))
        ));
        let length = m32(e, guide + 0x18);
        st(e, guide + 0x18, x87_add(distance, length));
        i += 1;
    }
    e.with_stack(4, |e, random| {
        typed_call!(
            FAMILY,
            0x00b3_f100,
            idv_random::cidv_random_constructor(e, random)
        );
        let textures = base + 0x50;
        if vector_len(e, textures, 0x2C) == 0 {
            let element = vector_at(e, guides, i, 0x38);
            e.mem.set_u8(element + 0x20, 0);
            let radius = x87_mul(ld(e, guide + 0x18), e.global::<f64>(SCALE_DOUBLE));
            st(e, guide + 0x1C, radius);
            e.mem.set_f32(guide + 0x24, 0.0);
        } else {
            let texture_count = vector_len(e, textures, 0x2C);
            let high = x87_quiet_bits(e.global::<u32>(RANDOM_UPPER_BOUND));
            let draw = draw_uniform(e, random, 0, high);
            let choice = truncate_low(draw) % texture_count;
            e.mem.set_u8(guide + 0x20, crt::low_byte(choice));
            let index = u32::from(e.mem.u8(guide + 0x20));
            let texture = vector_at(e, textures, index, 0x2C);
            let radius = x87_mul(
                x87_mul(ld(e, guide + 0x18), m32(e, texture + 0x1C)),
                e.global::<f64>(SCALE_DOUBLE),
            );
            st(e, guide + 0x1C, radius);
            let index = u32::from(e.mem.u8(guide + 0x20));
            let texture = vector_at(e, textures, index, 0x2C);
            let radius = x87_mul_store32(e.mem.u32(guide + 0x1C), e.mem.u32(texture + 0x20));
            e.mem.set_u32(guide + 0x1C, radius);
            let index = u32::from(e.mem.u8(guide + 0x20));
            let high_texture = vector_at(e, textures, index, 0x2C);
            let index = u32::from(e.mem.u8(guide + 0x20));
            let low_texture = vector_at(e, textures, index, 0x2C);
            let low = x87_quiet_bits(e.mem.u32(low_texture + 0x24));
            let high = x87_quiet_bits(e.mem.u32(high_texture + 0x28));
            let angle = draw_uniform(e, random, low, high);
            st(e, guide + 0x24, angle);
            if vector_len(e, guides, 0x38) % 2 == 1 {
                let mirrored = x87_mul(ld(e, guide + 0x24), e.global::<f64>(MIRROR_FACTOR));
                st(e, guide + 0x24, mirrored);
            }
        }
        let area = x87_mul_store32(e.mem.u32(guide + 0x18), area_scale.to_bits());
        e.mem.set_u32(guide + 0x28, area);
        e.call(TRIVIAL_DESTRUCTOR, &args![random]);
    });
}

// Typed from 00b18f60
/// `CFrondEngine::SetProfile` (Xbox PDB): when `spline` is not the current profile, destroys the
/// current one (`00b37880`, then `operator delete`; the delete flag is the constant 1) and
/// stores the new one.
pub fn set_profile(e: &mut Engine, this: Ptr, spline: Ptr) {
    let current = e.get(this.cast(), CFrondEngine::m_pProfile);
    if current.addr() != spline.addr() {
        let old = e.get(this.cast(), CFrondEngine::m_pProfile);
        if !old.is_null() {
            typed_call!(
                FAMILY,
                0x00b3_7880,
                spline::cidv_bezier_spline_destructor(e, old.cast())
            );
            // `MOV EDX,1; AND EDX,1; JZ`: the delete flag is always set.
            e.call(OPERATOR_DELETE, &args![old]);
        }
        e.set(this.cast(), CFrondEngine::m_pProfile, spline);
    }
}

// Typed from 00b18fd0
/// `CFrondEngine::Compute` (Xbox PDB): stores the geometry and the lighting engine, builds the
/// guide lods (`BuildGuideLods`), then counts the vertices the geometry will receive: for each
/// guide of the first lod, twice its vertex count times the blade count (frond type 0) or its
/// vertex count times `2 * profile segments - 1` (type 1); any other type throws "default
/// reached in CFrondEngine::Compute()", a count above 0xFFFF throws "frond vertices exceed %d".
/// It sets the geometry's lod level count and writes every guide of the first lod
/// (`00b19ad0` for type 0, `00b1b000` for type 1), then for each lod level resets the strip
/// counter (`00b306d0`) and registers the strips of its guides: `00b1aed0` for type 0; for type
/// 1 the first lod's vertices-per-guide-vertex are copied to the lod's guides and `00b1b960`
/// builds the strips. The throws do not return in the exe.
pub fn compute(e: &mut Engine, this: Ptr, geometry: Ptr, lighting: Ptr) {
    let base = this.addr();
    let lods = base + 0x20;
    e.set(this.cast(), CFrondEngine::m_pGeometry, geometry);
    e.set(this.cast(), CFrondEngine::m_pLightingEngine, lighting);
    let mut total = 0i32;
    typed_call!(FAMILY, 0x00b1_c850, build_guide_lods(e, this));
    let mut guide_index = 0u32;
    loop {
        let first_lod = vector_at(e, lods, 0, 0x18);
        if guide_index >= vector_len(e, first_lod, 0x38) {
            break;
        }
        match e.get(this.cast(), CFrondEngine::m_eFrondType) {
            0 => {
                let lod = vector_at(e, lods, 0, 0x18);
                let guide = vector_at(e, lod, guide_index, 0x38);
                let vertices = (vector_len(e, guide, 0x38) << 1) as i32;
                let blades = e.get(this.cast(), CFrondEngine::m_nNumBlades) as i32;
                total = vertices.wrapping_mul(blades).wrapping_add(total);
            }
            1 => {
                let lod = vector_at(e, lods, 0, 0x18);
                let guide = vector_at(e, lod, guide_index, 0x38);
                let segments = e.get(this.cast(), CFrondEngine::m_nProfileSegments) as i32;
                let per_vertex = segments.wrapping_add(segments).wrapping_sub(1);
                let vertices = vector_len(e, guide, 0x38) as i32;
                total = vertices.wrapping_mul(per_vertex).wrapping_add(total);
            }
            _ => {
                throw_default_reached(e);
                return;
            }
        }
        guide_index += 1;
    }
    if total > 0xFFFF {
        e.with_stack(0x60, |e, frame| {
            let text = typed_call!(
                FAMILY,
                0x00b1_8860,
                format_string(e, frame, Ptr::new(VERTICES_EXCEED_MESSAGE), 0xFFFFu32)
            );
            let exception = frame.addr() + 0x20;
            e.call(BASE_EXCEPTION_CONSTRUCT, &args![exception]);
            e.mem.set_u32(exception, OVERFLOW_EXCEPTION_VTABLE);
            typed_call!(
                forms::FAMILY,
                0x0044_a500,
                forms::debug_string::copy_construct(e, exception + 0x0C, text.addr())
            );
            e.call(THROW, &args![exception, OVERFLOW_THROW_INFO]);
        });
        return;
    }
    let lod_levels = e.get(this.cast(), CFrondEngine::m_nNumLodLevels) & 0xFFFF;
    typed_call!(
        FAMILY,
        0x00b2_fb30,
        indexedgeometry::set_num_lod_levels(e, geometry, low_u16(lod_levels))
    );
    match e.get(this.cast(), CFrondEngine::m_eFrondType) {
        0 => {
            let mut guide_index = 0u32;
            loop {
                let first_lod = vector_at(e, lods, 0, 0x18);
                if guide_index >= vector_len(e, first_lod, 0x38) {
                    break;
                }
                let lod = vector_at(e, lods, 0, 0x18);
                let guide = vector_at(e, lod, guide_index, 0x38);
                typed_call!(
                    FAMILY,
                    0x00b1_9ad0,
                    build_blade_geometry(e, this, Ptr::new(guide))
                );
                guide_index += 1;
            }
            let mut level = 0u16;
            while u32::from(level) < vector_len(e, lods, 0x18) {
                let current = e.get(this.cast(), CFrondEngine::m_pGeometry);
                typed_call!(
                    FAMILY,
                    0x00b3_06d0,
                    indexedgeometry::reset_strip_counter(e, current, level)
                );
                let mut guide_index = 0u32;
                loop {
                    let lod = vector_at(e, lods, u32::from(level), 0x18);
                    if guide_index >= vector_len(e, lod, 0x38) {
                        break;
                    }
                    let lod = vector_at(e, lods, u32::from(level), 0x18);
                    let guide = vector_at(e, lod, guide_index, 0x38);
                    let first_lod = vector_at(e, lods, 0, 0x18);
                    let first_guide = vector_at(e, first_lod, guide_index, 0x38);
                    let start = e.mem.u32(first_guide + 0x30);
                    typed_call!(
                        FAMILY,
                        0x00b1_aed0,
                        add_blade_strips(e, this, level, start, Ptr::new(guide))
                    );
                    guide_index += 1;
                }
                level = level.wrapping_add(1);
            }
        }
        1 => {
            let mut guide_index = 0u32;
            loop {
                let first_lod = vector_at(e, lods, 0, 0x18);
                if guide_index >= vector_len(e, first_lod, 0x38) {
                    break;
                }
                let lod = vector_at(e, lods, 0, 0x18);
                let guide = vector_at(e, lod, guide_index, 0x38);
                typed_call!(
                    FAMILY,
                    0x00b1_b000,
                    build_cross_section_geometry(e, this, Ptr::new(guide))
                );
                guide_index += 1;
            }
            let mut level = 0u16;
            while u32::from(level) < vector_len(e, lods, 0x18) {
                let current = e.get(this.cast(), CFrondEngine::m_pGeometry);
                typed_call!(
                    FAMILY,
                    0x00b3_06d0,
                    indexedgeometry::reset_strip_counter(e, current, level)
                );
                let mut guide_index = 0u32;
                loop {
                    let lod = vector_at(e, lods, u32::from(level), 0x18);
                    if guide_index >= vector_len(e, lod, 0x38) {
                        break;
                    }
                    let first_lod = vector_at(e, lods, 0, 0x18);
                    let first_guide = vector_at(e, first_lod, guide_index, 0x38);
                    let lod = vector_at(e, lods, u32::from(level), 0x18);
                    let guide = vector_at(e, lod, guide_index, 0x38);
                    let per_vertex = e.mem.u32(first_guide + 0x34);
                    e.mem.set_u32(guide + 0x34, per_vertex);
                    let lod = vector_at(e, lods, u32::from(level), 0x18);
                    let guide = vector_at(e, lod, guide_index, 0x38);
                    let first_lod = typed_call!(
                        FAMILY,
                        0x00b3_19a0,
                        super::strip_vectors::row_at(e, Ptr::new(OneWord::one_word(lods)), 0u32)
                    );
                    let first_guide = typed_call!(
                        FAMILY,
                        0x00b1_db00,
                        guide_at(e, Ptr::new(first_lod), guide_index)
                    );
                    let start = e.mem.u32(first_guide.addr() + 0x30);
                    typed_call!(
                        FAMILY,
                        0x00b1_b960,
                        add_cross_section_strip(e, this, u32::from(level), start, Ptr::new(guide))
                    );
                    guide_index += 1;
                }
                level = level.wrapping_add(1);
            }
        }
        _ => throw_default_reached(e),
    }
}

/// The tail the two vertices of a blade share (`00b19ad0`): white colour (`00b30020`), the
/// guide direction as normal (`00b30190`), the blade direction as tangent (`00b305f0`), the
/// cross product of the two as binormal (`00b12810`) normalised unless it is shorter than the
/// minimum (then the direction is used), the binormal (`00b30660`), the vertex's wind weight
/// when the geometry has vertex weighting and the vertex counter increment. The first vertex
/// reads the vertex twice through checked accesses and takes the weight from the vector's
/// storage, the second reads it through `operator[]` (`00b1db00`).
#[allow(clippy::too_many_arguments)]
fn blade_vertex_tail(
    e: &mut Engine,
    this: Ptr,
    guide: u32,
    index: u32,
    direction: u32,
    profile: u32,
    binormal: u32,
    color: u32,
    cross: u32,
    second: bool,
) {
    let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
    for k in 0..4u32 {
        e.mem.set_f32(color + 4 * k, 1.0);
    }
    typed_call!(
        FAMILY,
        0x00b3_0020,
        indexedgeometry::add_color(e, geometry, Ptr::new(color))
    );
    typed_call!(
        FAMILY,
        0x00b3_0190,
        indexedgeometry::add_normal(e, geometry, Ptr::new(direction))
    );
    typed_call!(
        FAMILY,
        0x00b3_05f0,
        indexedgeometry::add_tangent(e, geometry, Ptr::new(profile))
    );
    let product = typed_call!(
        FAMILY,
        0x00b1_2810,
        branch::cross(e, Ptr::new(profile), Ptr::new(cross), Ptr::new(direction))
    )
    .addr();
    copy_words(e, binormal, product, 3);
    let length = wide(typed_call!(
        FAMILY,
        0x00b1_4230,
        branch::fast_length(e, Ptr::new(binormal))
    ));
    let minimum = f64::from(e.global::<f32>(MINIMUM_NORMAL_LENGTH));
    if minimum > length {
        copy_words(e, binormal, direction, 3);
    } else {
        typed_call!(
            FAMILY,
            0x00b1_2790,
            branch::normalize(e, Ptr::new(binormal))
        );
    }
    typed_call!(
        FAMILY,
        0x00b3_0660,
        indexedgeometry::add_binormal(e, geometry, Ptr::new(binormal))
    );
    if e.mem.u8(geometry.addr().wrapping_add(8)) != 0 {
        if second {
            let vertex = vector_at(e, guide, index, 0x38);
            let group = e.mem.u8(vertex + 0x34);
            let element =
                typed_call!(FAMILY, 0x00b1_db00, guide_at(e, Ptr::new(guide), index)).addr();
            let weight = x87_quiet_bits(e.mem.u32(element + 0x30));
            typed_call!(
                FAMILY,
                0x00b3_0560,
                indexedgeometry::add_wind(e, geometry, f32::from_bits(weight), group)
            );
        } else {
            let vertex = vector_at(e, guide, index, 0x38);
            let _ = vector_at(e, guide, index, 0x38);
            let group = e.mem.u8(vertex + 0x34);
            let first = e.mem.u32(guide + 0x0C);
            let weight = x87_quiet_bits(e.mem.u32(first + index.wrapping_mul(0x38) + 0x30));
            typed_call!(
                FAMILY,
                0x00b3_0560,
                indexedgeometry::add_wind(e, geometry, f32::from_bits(weight), group)
            );
        }
    }
    let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
    e.mem
        .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
}

// Typed from 00b19ad0
/// Emits one guide as blade geometry. Two vertices per guide point use the local profile
/// orientation.
pub fn build_blade_geometry(e: &mut Engine, this: Ptr, guide: Ptr) {
    let g = guide.addr();
    if e.get(this.cast(), CFrondEngine::m_pGeometry).is_null()
        || e.get(this.cast(), CFrondEngine::m_pLightingEngine)
            .is_null()
    {
        return;
    }
    let blades = e.get(this.cast(), CFrondEngine::m_nNumBlades);
    let step = narrow(x87_div(
        e.global::<f64>(BLADE_ANGLE_NUMERATOR),
        f64::from(blades),
    ));
    let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
    let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
    e.mem.set_u32(g + 0x30, u32::from(counter));
    e.mem.set_u32(g + 0x34, 2);
    e.with_stack(0x200, |e, frame| {
        let f = frame.addr();
        let rotation = f;
        let axis = f + 0x24;
        let direction = f + 0x30;
        let profile = f + 0x3C;
        let point_a = f + 0x48;
        let point_b = f + 0x54;
        let point_c = f + 0x60;
        let binormal = f + 0x6C;
        let texture = f + 0x78;
        let color = f + 0x80;
        let points = f + 0x90;
        let left_lengths = f + 0xA8;
        let right_lengths = f + 0xC0;
        let left_total = f + 0xD8;
        let right_total = f + 0xDC;
        let left_texture = f + 0xE0;
        let right_texture = f + 0xE8;
        let edge_a = f + 0xF0;
        let edge_b = f + 0xFC;
        let scratch = |k: u32| f + 0x108 + 0x0C * k;
        let mut blade = 0u32;
        while blade < e.get(this.cast(), CFrondEngine::m_nNumBlades) {
            let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
            let start = u32::from(e.mem.u16(geometry.addr().wrapping_add(0x22)));
            typed_call!(
                FAMILY,
                0x00b1_e3e0,
                super::vector_storage::construct_triples(e, Ptr::new(OneWord::one_word(points)))
            );
            for k in [8u32, 4, 0] {
                e.mem.set_f32(binormal + k, 0.0);
            }
            let mut i = 0u32;
            while i < vector_len(e, g, 0x38) {
                for (k, value) in (0u32..).zip(&[1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]) {
                    e.mem.set_f32(rotation + 4 * k, *value);
                }
                if i < vector_len(e, g, 0x38).wrapping_sub(1) {
                    let vertex = vector_at(e, g, i, 0x38);
                    copy_words(e, rotation, vertex + 0x0C, 9);
                } else {
                    let vertex = vector_at(e, g, i.wrapping_sub(1), 0x38);
                    copy_words(e, rotation, vertex + 0x0C, 9);
                }
                let angle = narrow(x87_add(
                    x87_mul(f64::from(blade), mlocal(step)),
                    m32(e, g + 0x24),
                ));
                typed_call!(FAMILY, 0x00b1_ae00, rotate_x(e, Ptr::new(rotation), angle));
                e.mem.set_f32(axis, 0.0);
                e.mem.set_f32(axis + 4, 1.0);
                e.mem.set_f32(axis + 8, 0.0);
                typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(
                        e,
                        Ptr::new(axis),
                        Ptr::new(profile),
                        Ptr::new(rotation)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b1_e4c0,
                    super::vector_storage::push_triple(
                        e,
                        Ptr::new(OneWord::one_word(points)),
                        Ptr::new(OneWord::one_word(profile))
                    )
                );
                for k in [8u32, 4, 0] {
                    e.mem.set_f32(direction + k, 0.0);
                }
                // The direction along the guide: the second vertex minus the first for the
                // first vertex, otherwise this vertex minus the first.
                if i == 0 {
                    let first = vector_at(e, g, 0, 0x38);
                    let second = vector_at(e, g, i.wrapping_add(1), 0x38);
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(second),
                            Ptr::new(scratch(0)),
                            Ptr::new(first)
                        )
                    )
                    .addr();
                    copy_words(e, direction, difference, 3);
                } else {
                    let first = vector_at(e, g, 0, 0x38);
                    let current = vector_at(e, g, i, 0x38);
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(current),
                            Ptr::new(scratch(0)),
                            Ptr::new(first)
                        )
                    )
                    .addr();
                    copy_words(e, direction, difference, 3);
                }
                typed_call!(
                    FAMILY,
                    0x00b1_2790,
                    branch::normalize(e, Ptr::new(direction))
                );
                for k in [8u32, 4, 0] {
                    e.mem.set_f32(point_a + k, 0.0);
                    e.mem.set_f32(point_b + k, 0.0);
                }
                let count = vector_len(e, g, 0x38);
                let radius = x87_quiet_bits(e.mem.u32(g + 0x1C));
                let half = x87_quiet_bits(e.global::<u32>(HALF_FLOAT));
                if i == count.wrapping_sub(1) && count != 0 {
                    // The last vertex: the previous vertex's direction.
                    let toward = vector_at(e, points, i.wrapping_sub(1), 0x0C);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(toward),
                            Ptr::new(scratch(1)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let sum = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(2)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_a, sum, 3);
                    let toward = vector_at(e, points, i.wrapping_sub(1), 0x0C);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(toward),
                            Ptr::new(scratch(3)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(4)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_b, difference, 3);
                } else if i > 0 && i < count.wrapping_sub(1) {
                    // A middle vertex: the average of the previous vertex's ring and its own.
                    for k in [8u32, 4, 0] {
                        e.mem.set_f32(point_c + k, 0.0);
                    }
                    let toward = vector_at(e, points, i.wrapping_sub(1), 0x0C);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(toward),
                            Ptr::new(scratch(5)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let sum = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(6)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_c, sum, 3);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(profile),
                            Ptr::new(scratch(7)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let sum = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(8)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_a, sum, 3);
                    let total = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(point_a),
                            Ptr::new(scratch(9)),
                            Ptr::new(point_c)
                        )
                    )
                    .addr();
                    let average = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(total),
                            Ptr::new(scratch(10)),
                            f32::from_bits(half)
                        )
                    )
                    .addr();
                    copy_words(e, point_a, average, 3);
                    let toward = vector_at(e, points, i.wrapping_sub(1), 0x0C);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(toward),
                            Ptr::new(scratch(11)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(12)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_c, difference, 3);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(profile),
                            Ptr::new(scratch(13)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(14)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_b, difference, 3);
                    let total = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(point_b),
                            Ptr::new(scratch(15)),
                            Ptr::new(point_c)
                        )
                    )
                    .addr();
                    let average = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(total),
                            Ptr::new(scratch(16)),
                            f32::from_bits(half)
                        )
                    )
                    .addr();
                    copy_words(e, point_b, average, 3);
                } else {
                    // The first vertex.
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(profile),
                            Ptr::new(scratch(5)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let sum = typed_call!(
                        FAMILY,
                        0x00b0_cf90,
                        geometry::add_vec3(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(6)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_a, sum, 3);
                    let vertex = vector_at(e, g, i, 0x38);
                    let scaled = typed_call!(
                        FAMILY,
                        0x00b0_cff0,
                        geometry::scale_vec3(
                            e,
                            Ptr::new(profile),
                            Ptr::new(scratch(7)),
                            f32::from_bits(radius)
                        )
                    )
                    .addr();
                    let difference = typed_call!(
                        FAMILY,
                        0x00b1_3040,
                        branch::difference_of(
                            e,
                            Ptr::new(vertex),
                            Ptr::new(scratch(8)),
                            Ptr::new(scaled)
                        )
                    )
                    .addr();
                    copy_words(e, point_b, difference, 3);
                }
                let along = narrow(x87_div(
                    f64::from(i),
                    x87_sub(
                        f64::from(vector_len(e, g, 0x38)),
                        e.global::<f64>(ONE_DOUBLE),
                    ),
                ));
                let map_index = u32::from(e.mem.u8(g + 0x20));
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                typed_call!(
                    FAMILY,
                    0x00b3_00c0,
                    indexedgeometry::add_position(e, geometry, Ptr::new(point_a))
                );
                e.mem.set_f32(texture, 1.0);
                e.mem.set_f32(texture + 4, x87_quiet(along));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(texture),
                        low_u16(map_index) as i16
                    )
                );
                blade_vertex_tail(
                    e,
                    this,
                    g,
                    i,
                    direction,
                    profile,
                    binormal,
                    color,
                    scratch(0),
                    false,
                );
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                typed_call!(
                    FAMILY,
                    0x00b3_00c0,
                    indexedgeometry::add_position(e, geometry, Ptr::new(point_b))
                );
                e.mem.set_f32(texture, 0.0);
                let map_index = u32::from(e.mem.u8(g + 0x20));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(texture),
                        low_u16(map_index) as i16
                    )
                );
                blade_vertex_tail(
                    e,
                    this,
                    g,
                    i,
                    direction,
                    profile,
                    binormal,
                    color,
                    scratch(1),
                    true,
                );
                i += 1;
            }
            // The accumulated lengths of the two edges of the blade.
            e.mem.set_f32(left_total, 0.0);
            e.mem.set_f32(right_total, 0.0);
            typed_call!(
                forms::FAMILY,
                0x0044_9fd0,
                forms::word_vector::word_vector_construct(e, left_lengths)
            );
            typed_call!(
                forms::FAMILY,
                0x0044_9fd0,
                forms::word_vector::word_vector_construct(e, right_lengths)
            );
            let count = vector_len(e, g, 0x38);
            let mut k = 0u32;
            while k < count.wrapping_sub(1) {
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let first = e.mem.u32(g + 0x30);
                let pair = first.wrapping_add(k.wrapping_mul(2));
                let near = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        pair
                    )
                );
                let far = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        first.wrapping_add(k.wrapping_mul(2)).wrapping_add(2)
                    )
                );
                for axis_index in 0..3u32 {
                    copy_float(e, edge_a + 4 * axis_index, near + 4 * axis_index);
                }
                typed_call!(
                    FAMILY,
                    0x00b1_ada0,
                    construct_vec3(
                        e,
                        Ptr::new(edge_b),
                        x87_quiet(e.mem.f32(far)),
                        x87_quiet(e.mem.f32(far + 4)),
                        x87_quiet(e.mem.f32(far + 8)),
                    )
                );
                let distance = f64::from(typed_call!(
                    scene::FAMILY,
                    0x00b0_4d40,
                    scene::speedtree::distance(e, Ptr::new(edge_a), Ptr::new(edge_b))
                ));
                let total = x87_add(distance, m32(e, left_total));
                st(e, left_total, total);
                e.call(FLOAT_VECTOR_PUSH, &args![left_lengths, left_total]);
                let near = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        first.wrapping_add(k.wrapping_mul(2)).wrapping_add(1)
                    )
                );
                let far = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        first.wrapping_add(k.wrapping_mul(2)).wrapping_add(3)
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b1_add0,
                    set_vec3(
                        e,
                        Ptr::new(edge_a),
                        x87_quiet(e.mem.f32(near)),
                        x87_quiet(e.mem.f32(near + 4)),
                        x87_quiet(e.mem.f32(near + 8)),
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b1_add0,
                    set_vec3(
                        e,
                        Ptr::new(edge_b),
                        x87_quiet(e.mem.f32(far)),
                        x87_quiet(e.mem.f32(far + 4)),
                        x87_quiet(e.mem.f32(far + 8)),
                    )
                );
                let distance = f64::from(typed_call!(
                    scene::FAMILY,
                    0x00b0_4d40,
                    scene::speedtree::distance(e, Ptr::new(edge_a), Ptr::new(edge_b))
                ));
                let total = x87_add(distance, m32(e, right_total));
                st(e, right_total, total);
                e.call(FLOAT_VECTOR_PUSH, &args![right_lengths, right_total]);
                k += 1;
            }
            let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
            e.mem.set_u16(
                geometry.addr().wrapping_add(0x22),
                low_u16(start.wrapping_add(2)),
            );
            let mut k = 1u32;
            while k < count.wrapping_sub(1) {
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let first = e.mem.u32(g + 0x30);
                let pointer = typed_call!(
                    FAMILY,
                    0x00b3_0fd0,
                    super::geometry_access::texture_coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        first.wrapping_add(k.wrapping_mul(2))
                    )
                );
                let u = x87_quiet_bits(e.mem.u32(pointer));
                e.mem.set_u32(left_texture, u);
                let length = e
                    .call(FLOAT_VECTOR_AT, &args![left_lengths, k.wrapping_sub(1)])
                    .u32();
                let v = narrow(x87_mul(
                    x87_div(ld(e, length), m32(e, left_total)),
                    m32(e, TEXTURE_SCALE),
                ));
                e.mem.set_f32(left_texture + 4, v);
                let map_index = u32::from(e.mem.u8(g + 0x20));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(left_texture),
                        low_u16(map_index) as i16
                    )
                );
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
                e.mem
                    .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
                let first = e.mem.u32(g + 0x30);
                let pointer = typed_call!(
                    FAMILY,
                    0x00b3_0fd0,
                    super::geometry_access::texture_coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        first.wrapping_add(k.wrapping_mul(2)).wrapping_add(1)
                    )
                );
                let u = x87_quiet_bits(e.mem.u32(pointer));
                e.mem.set_u32(right_texture, u);
                let length = e
                    .call(FLOAT_VECTOR_AT, &args![right_lengths, k.wrapping_sub(1)])
                    .u32();
                let v = narrow(x87_mul(
                    x87_div(ld(e, length), m32(e, right_total)),
                    m32(e, TEXTURE_SCALE),
                ));
                e.mem.set_f32(right_texture + 4, v);
                let map_index = u32::from(e.mem.u8(g + 0x20));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(right_texture),
                        low_u16(map_index) as i16
                    )
                );
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
                e.mem
                    .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
                k += 1;
            }
            for _ in 0..2 {
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
                e.mem
                    .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
            }
            e.call(FLOAT_VECTOR_TIDY, &args![right_lengths]);
            e.call(FLOAT_VECTOR_RELEASE, &args![right_lengths]);
            e.call(FLOAT_VECTOR_TIDY, &args![left_lengths]);
            e.call(FLOAT_VECTOR_RELEASE, &args![left_lengths]);
            typed_call!(
                FAMILY,
                0x00b1_fca0,
                super::vector_storage::tidy_triples(e, Ptr::new(OneWord::one_word(points)))
            );
            typed_call!(
                FAMILY,
                0x00b3_9460,
                spline::fn_00b39460(e, Ptr::new(points))
            );
            blade += 1;
        }
    });
}

// Typed from 00b1ada0
/// `CVec3::CVec3(x, y, z)` (the engine map gives it no name): stores the three floats (each
/// through the x87 stack) and returns `this`.
pub fn construct_vec3(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, x87_quiet_bits(x.to_bits()));
    e.mem.set_u32(base + 4, x87_quiet_bits(y.to_bits()));
    e.mem.set_u32(base + 8, x87_quiet_bits(z.to_bits()));
    this
}

// Typed from 00b1add0
/// Stores three floats (each through the x87 stack) at the `CVec3` `this` (the engine map gives
/// it no name; the code of `00b1ada0` without the return value).
pub fn set_vec3(e: &mut Engine, this: Ptr, x: f32, y: f32, z: f32) {
    let base = this.addr();
    e.mem.set_u32(base, x87_quiet_bits(x.to_bits()));
    e.mem.set_u32(base + 4, x87_quiet_bits(y.to_bits()));
    e.mem.set_u32(base + 8, x87_quiet_bits(z.to_bits()));
}

// Typed from 00b1ae00
/// Multiplies `this` on the left by the rotation about the X axis,
/// `[1, 0, 0; 0, c, s; 0, -s, c]` with `c` and `s` the cosine and sine of the angle divided by
/// the angle divisor (`010a4d90`), each rounded to a float (the engine map gives it no name; the
/// exe returns nothing): `this = rotation * this` through the matrix product (`00b12940`).
pub fn rotate_x(e: &mut Engine, this: Ptr, angle: f32) {
    e.with_stack(0x48, |e, frame| {
        let rotation = frame.addr();
        let product = frame.addr() + 0x24;
        typed_call!(FAMILY, 0x00b1_2af0, branch::identity(e, Ptr::new(rotation)));
        let cosine = scaled_trig(e, COS, angle, e.global::<f64>(ANGLE_DIVISOR));
        let sine = scaled_trig(e, SIN, angle, e.global::<f64>(ANGLE_DIVISOR));
        e.mem.set_f32(rotation, 1.0);
        e.mem.set_f32(rotation + 4, 0.0);
        e.mem.set_f32(rotation + 8, 0.0);
        e.mem.set_f32(rotation + 12, 0.0);
        e.mem.set_f32(rotation + 16, cosine);
        e.mem.set_f32(rotation + 20, sine);
        e.mem.set_f32(rotation + 24, 0.0);
        e.mem.set_u32(rotation + 28, sine.to_bits() ^ 0x8000_0000);
        e.mem.set_f32(rotation + 32, cosine);
        let result = typed_call!(
            FAMILY,
            0x00b1_2940,
            branch::matrix_product(e, Ptr::new(rotation), Ptr::new(product), this)
        )
        .addr();
        copy_words(e, this.addr(), result, 9);
    });
}

// Typed from 00b1aed0
/// For every blade (`+0x3C`) of an engine that has a geometry (the engine map gives it no
/// name): builds the triangle-strip index list of one guide's vertex vector, `2 * vertices`
/// indices of the form `(blade * 2) * vertices + offset + i`, in a new buffer (`operator new`
/// of twice the 16-bit index count), and registers it as a strip of detail level `level` in the
/// geometry (`00b2fdc0`), then increments the geometry's strip counter (`+0x26`).
pub fn add_blade_strips(e: &mut Engine, this: Ptr, level: u16, offset: u32, vertices: Ptr) {
    if e.get(this.cast(), CFrondEngine::m_pGeometry).is_null() {
        return;
    }
    let mut blade = 0u32;
    while blade < e.get(this.cast(), CFrondEngine::m_nNumBlades) {
        let length = low_u16(vector_len(e, vertices.addr(), 0x38) << 1);
        // `MUL` by 2 with the overflow of the 32-bit product turned into all ones: never
        // reached for a 16-bit count.
        let bytes = u32::from(length) * 2;
        let buffer =
            typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes)).addr();
        let mut written = 0u32;
        let mut index = 0u32;
        while index < vector_len(e, vertices.addr(), 0x38) << 1 {
            let per_blade = vector_len(e, vertices.addr(), 0x38);
            let value = (blade << 1)
                .wrapping_mul(per_blade)
                .wrapping_add(offset)
                .wrapping_add(index);
            e.mem.set_u16(buffer + written * 2, low_u16(value));
            written += 1;
            index += 1;
        }
        let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
        typed_call!(
            FAMILY,
            0x00b2_fdc0,
            indexedgeometry::add_strip(e, geometry, level, buffer, length)
        );
        let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
        let strips = e.mem.u16(geometry.addr().wrapping_add(0x26));
        e.mem
            .set_u16(geometry.addr().wrapping_add(0x26), strips.wrapping_add(1));
        blade += 1;
    }
}

// Typed from 00b1b000
/// Emits a cross-section ring at every guide point. The current guide supplies the orientation
/// and the frond profile supplies the ring.
pub fn build_cross_section_geometry(e: &mut Engine, this: Ptr, guide: Ptr) {
    let g = guide.addr();
    if e.get(this.cast(), CFrondEngine::m_pGeometry).is_null()
        || e.get(this.cast(), CFrondEngine::m_pLightingEngine)
            .is_null()
    {
        return;
    }
    e.with_stack(0x280, |e, frame| {
        let f = frame.addr();
        let normals = f;
        let column_lengths = f + 0x18;
        let column_totals = f + 0x30;
        let points = f + 0x48;
        let first_matrix = f + 0x60;
        let second_matrix = f + 0x84;
        let first_point = f + 0xA8;
        let second_point = f + 0xB4;
        let position = f + 0xC0;
        let tangent = f + 0xCC;
        let normal = f + 0xD8;
        let first_normal = f + 0xE4;
        let second_normal = f + 0xF0;
        let binormal = f + 0xFC;
        let texture = f + 0x108;
        let color = f + 0x110;
        let column = f + 0x120;
        let accumulated = f + 0x138;
        let zero = f + 0x13C;
        let edge_a = f + 0x140;
        let edge_b = f + 0x14C;
        let column_texture = f + 0x158;
        let scratch = |k: u32| f + 0x160 + 0x0C * k;
        typed_call!(
            FAMILY,
            0x00b1_e3e0,
            super::vector_storage::construct_triples(e, Ptr::new(OneWord::one_word(points)))
        );
        typed_call!(
            FAMILY,
            0x00b1_e3e0,
            super::vector_storage::construct_triples(e, Ptr::new(OneWord::one_word(normals)))
        );
        typed_call!(
            FAMILY,
            0x00b1_be50,
            build_profile(e, this, guide, Ptr::new(points), Ptr::new(normals))
        );
        let per_vertex = vector_len(e, points, 0x0C);
        e.mem.set_u32(g + 0x34, per_vertex);
        let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
        let start = e.mem.u16(geometry.addr().wrapping_add(0x22));
        e.mem.set_u32(g + 0x30, u32::from(start));
        let one = e.global::<f64>(ONE_DOUBLE);
        let mut i = 0u32;
        while i < vector_len(e, g, 0x38) {
            let along = narrow(x87_div(
                f64::from(i),
                x87_sub(f64::from(vector_len(e, g, 0x38)), one),
            ));
            let mut j = 0u32;
            while j < e.mem.u32(g + 0x34) {
                let across = narrow(x87_div(
                    f64::from(j),
                    x87_sub(f64::from(e.mem.u32(g + 0x34)), one),
                ));
                let vertex = vector_at(e, g, i, 0x38);
                copy_words(e, first_matrix, vertex + 0x0C, 9);
                let previous = if i == 0 {
                    first_matrix
                } else {
                    vector_at(e, g, i.wrapping_sub(1), 0x38) + 0x0C
                };
                copy_words(e, second_matrix, previous, 9);
                let offset_angle = x87_quiet(e.mem.f32(g + 0x24));
                typed_call!(
                    FAMILY,
                    0x00b1_ae00,
                    rotate_x(e, Ptr::new(first_matrix), offset_angle)
                );
                let offset_angle = x87_quiet(e.mem.f32(g + 0x24));
                typed_call!(
                    FAMILY,
                    0x00b1_ae00,
                    rotate_x(e, Ptr::new(second_matrix), offset_angle)
                );
                let point = vector_at(e, points, j, 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(
                        e,
                        Ptr::new(point),
                        Ptr::new(first_point),
                        Ptr::new(first_matrix)
                    )
                );
                let point = vector_at(e, points, j, 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(
                        e,
                        Ptr::new(point),
                        Ptr::new(second_point),
                        Ptr::new(second_matrix)
                    )
                );
                let vertex = vector_at(e, g, i, 0x38);
                let half = x87_quiet_bits(e.global::<u32>(HALF_FLOAT));
                let sum = typed_call!(
                    FAMILY,
                    0x00b0_cf90,
                    geometry::add_vec3(
                        e,
                        Ptr::new(first_point),
                        Ptr::new(scratch(0)),
                        Ptr::new(second_point)
                    )
                )
                .addr();
                let average = typed_call!(
                    FAMILY,
                    0x00b0_cff0,
                    geometry::scale_vec3(
                        e,
                        Ptr::new(sum),
                        Ptr::new(scratch(1)),
                        f32::from_bits(half)
                    )
                )
                .addr();
                typed_call!(
                    FAMILY,
                    0x00b0_cf90,
                    geometry::add_vec3(e, Ptr::new(vertex), Ptr::new(position), Ptr::new(average))
                );
                typed_call!(
                    FAMILY,
                    0x00b0_cf90,
                    geometry::add_vec3(
                        e,
                        Ptr::new(first_point),
                        Ptr::new(tangent),
                        Ptr::new(second_point)
                    )
                );
                typed_call!(FAMILY, 0x00b1_2790, branch::normalize(e, Ptr::new(tangent)));
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                typed_call!(
                    FAMILY,
                    0x00b3_00c0,
                    indexedgeometry::add_position(e, geometry, Ptr::new(position))
                );
                e.mem.set_f32(texture, x87_quiet(across));
                e.mem.set_f32(texture + 4, x87_quiet(along));
                let map_index = u32::from(e.mem.u8(g + 0x20));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(texture),
                        low_u16(map_index) as i16
                    )
                );
                let element = vector_at(e, normals, j, 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(
                        e,
                        Ptr::new(element),
                        Ptr::new(first_normal),
                        Ptr::new(first_matrix)
                    )
                );
                let element = vector_at(e, normals, j, 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b1_2890,
                    branch::vector_times_matrix(
                        e,
                        Ptr::new(element),
                        Ptr::new(second_normal),
                        Ptr::new(second_matrix)
                    )
                );
                let half = x87_quiet_bits(e.global::<u32>(HALF_FLOAT));
                let sum = typed_call!(
                    FAMILY,
                    0x00b0_cf90,
                    geometry::add_vec3(
                        e,
                        Ptr::new(first_normal),
                        Ptr::new(scratch(2)),
                        Ptr::new(second_normal)
                    )
                )
                .addr();
                typed_call!(
                    FAMILY,
                    0x00b0_cff0,
                    geometry::scale_vec3(e, Ptr::new(sum), Ptr::new(normal), f32::from_bits(half))
                );
                typed_call!(FAMILY, 0x00b1_2790, branch::normalize(e, Ptr::new(normal)));
                for k in 0..4u32 {
                    e.mem.set_f32(color + 4 * k, 1.0);
                }
                typed_call!(
                    FAMILY,
                    0x00b3_0020,
                    indexedgeometry::add_color(e, geometry, Ptr::new(color))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_0190,
                    indexedgeometry::add_normal(e, geometry, Ptr::new(normal))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_05f0,
                    indexedgeometry::add_tangent(e, geometry, Ptr::new(tangent))
                );
                typed_call!(
                    FAMILY,
                    0x00b1_2810,
                    branch::cross(e, Ptr::new(normal), Ptr::new(binormal), Ptr::new(tangent))
                );
                typed_call!(
                    FAMILY,
                    0x00b1_2790,
                    branch::normalize(e, Ptr::new(binormal))
                );
                typed_call!(
                    FAMILY,
                    0x00b3_0660,
                    indexedgeometry::add_binormal(e, geometry, Ptr::new(binormal))
                );
                if e.mem.u8(geometry.addr().wrapping_add(8)) != 0 {
                    let element = typed_call!(FAMILY, 0x00b1_db00, guide_at(e, guide, i)).addr();
                    let group = e.mem.u8(element + 0x34);
                    let element = typed_call!(FAMILY, 0x00b1_db00, guide_at(e, guide, i)).addr();
                    let weight = x87_quiet_bits(e.mem.u32(element + 0x30));
                    typed_call!(
                        FAMILY,
                        0x00b3_0560,
                        indexedgeometry::add_wind(e, geometry, f32::from_bits(weight), group)
                    );
                }
                let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
                e.mem
                    .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
                j += 1;
            }
            i += 1;
        }
        // The accumulated length of every profile column.
        typed_call!(
            forms::FAMILY,
            0x0044_9fd0,
            forms::word_vector::word_vector_construct(e, column_totals)
        );
        typed_call!(
            FAMILY,
            0x00b3_1270,
            super::strip_vectors::construct_rows(e, Ptr::new(OneWord::one_word(column_lengths)))
        );
        let mut c = 0u32;
        while c < e.mem.u32(g + 0x34) {
            e.mem.set_f32(accumulated, 0.0);
            typed_call!(
                forms::FAMILY,
                0x0044_9fd0,
                forms::word_vector::word_vector_construct(e, column)
            );
            e.mem.set_f32(zero, 0.0);
            e.call(FLOAT_VECTOR_PUSH, &args![column, zero]);
            let mut r = 1u32;
            while r < vector_len(e, g, 0x38) {
                let per_vertex = e.mem.u32(g + 0x34);
                let start = e.mem.u32(g + 0x30);
                let index_a = start
                    .wrapping_add(r.wrapping_mul(per_vertex))
                    .wrapping_add(c);
                let index_b = start
                    .wrapping_add(r.wrapping_sub(1).wrapping_mul(per_vertex))
                    .wrapping_add(c);
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                let pointer_a = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        index_a
                    )
                );
                let pointer_b = typed_call!(
                    FAMILY,
                    0x00b3_0f80,
                    super::geometry_access::coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        index_b
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b1_ada0,
                    construct_vec3(
                        e,
                        Ptr::new(edge_a),
                        x87_quiet(e.mem.f32(pointer_a)),
                        x87_quiet(e.mem.f32(pointer_a + 4)),
                        x87_quiet(e.mem.f32(pointer_a + 8)),
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00b1_ada0,
                    construct_vec3(
                        e,
                        Ptr::new(edge_b),
                        x87_quiet(e.mem.f32(pointer_b)),
                        x87_quiet(e.mem.f32(pointer_b + 4)),
                        x87_quiet(e.mem.f32(pointer_b + 8)),
                    )
                );
                let distance = f64::from(typed_call!(
                    scene::FAMILY,
                    0x00b0_4d40,
                    scene::speedtree::distance(e, Ptr::new(edge_a), Ptr::new(edge_b))
                ));
                let total = x87_add(distance, m32(e, accumulated));
                st(e, accumulated, total);
                e.call(FLOAT_VECTOR_PUSH, &args![column, accumulated]);
                r += 1;
            }
            typed_call!(
                FAMILY,
                0x00b1_e640,
                push_float_vector(e, Ptr::new(column_lengths), Ptr::new(column))
            );
            e.call(FLOAT_VECTOR_PUSH, &args![column_totals, accumulated]);
            e.call(FLOAT_VECTOR_TIDY, &args![column]);
            e.call(FLOAT_VECTOR_RELEASE, &args![column]);
            c += 1;
        }
        let mut c = 0u32;
        while c < e.mem.u32(g + 0x34) {
            let mut r = 1u32;
            while r < vector_len(e, g, 0x38) {
                let per_vertex = e.mem.u32(g + 0x34);
                let start = e.mem.u32(g + 0x30);
                let index = start
                    .wrapping_add(r.wrapping_mul(per_vertex))
                    .wrapping_add(c);
                let index = low_u16(index);
                let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
                e.mem.set_u16(geometry.addr().wrapping_add(0x22), index);
                let pointer = typed_call!(
                    FAMILY,
                    0x00b3_0fd0,
                    super::geometry_access::texture_coordinates(
                        e,
                        Ptr::new(OneWord::one_word(geometry)),
                        u32::from(index)
                    )
                );
                let across = x87_quiet_bits(e.mem.u32(pointer));
                e.mem.set_u32(column_texture, across);
                let row = typed_call!(
                    FAMILY,
                    0x00b3_19a0,
                    super::strip_vectors::row_at(e, Ptr::new(OneWord::one_word(column_lengths)), c)
                );
                let length = e.call(FLOAT_VECTOR_AT, &args![row, r]).u32();
                let total = e.call(FLOAT_VECTOR_AT, &args![column_totals, c]).u32();
                let along = narrow(x87_mul(
                    x87_div(ld(e, length), m32(e, total)),
                    m32(e, TEXTURE_SCALE),
                ));
                e.mem.set_f32(column_texture + 4, along);
                let map_index = u32::from(e.mem.u8(g + 0x20));
                typed_call!(
                    FAMILY,
                    0x00b3_01f0,
                    indexedgeometry::add_tex_coords(
                        e,
                        geometry,
                        Ptr::new(column_texture),
                        low_u16(map_index) as i16
                    )
                );
                let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
                e.mem
                    .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
                r += 1;
            }
            c += 1;
        }
        typed_call!(
            FAMILY,
            0x00b1_fe80,
            super::vector_storage::tidy_records(e, Ptr::new(OneWord::one_word(column_lengths)))
        );
        typed_call!(
            FAMILY,
            0x00b3_9460,
            spline::fn_00b39460(e, Ptr::new(column_lengths))
        );
        e.call(FLOAT_VECTOR_TIDY, &args![column_totals]);
        e.call(FLOAT_VECTOR_RELEASE, &args![column_totals]);
        typed_call!(
            FAMILY,
            0x00b1_fca0,
            super::vector_storage::tidy_triples(e, Ptr::new(OneWord::one_word(normals)))
        );
        typed_call!(
            FAMILY,
            0x00b3_9460,
            spline::fn_00b39460(e, Ptr::new(normals))
        );
        typed_call!(
            FAMILY,
            0x00b1_fca0,
            super::vector_storage::tidy_triples(e, Ptr::new(OneWord::one_word(points)))
        );
        typed_call!(
            FAMILY,
            0x00b3_9460,
            spline::fn_00b39460(e, Ptr::new(points))
        );
    });
}

/// The index of a strip column of `add_cross_section_strip`: `column * cross_step` truncated, the last
/// column and anything above the largest index (`verticesPerGuideVertex - 1`) clamped to it.
fn strip_column_index(
    e: &Engine,
    guide: u32,
    column: i32,
    cross_count: i32,
    cross_step: f32,
) -> u32 {
    let last = e.mem.u32(guide + 0x34).wrapping_sub(1);
    let mut index = truncate_low(x87_mul(f64::from(column), mlocal(cross_step)));
    if column == cross_count.wrapping_sub(1) || index > last {
        index = last;
    }
    index
}

// Typed from 00b1b960
/// Builds the strip indices for one cross-section guide. Odd rows run in reverse to preserve
/// strip winding.
pub fn add_cross_section_strip(e: &mut Engine, this: Ptr, level: u32, offset: u32, guide: Ptr) {
    let g = guide.addr();
    if e.get(this.cast(), CFrondEngine::m_pGeometry).is_null() {
        return;
    }
    let lod_count = e.get(this.cast(), CFrondEngine::m_nNumLodLevels);
    let scale = if lod_count == 1 {
        1.0f32
    } else {
        let ratio = x87_div(
            f64::from(level),
            x87_sub(f64::from(lod_count), e.global::<f64>(ONE_DOUBLE)),
        );
        narrow(x87_sub(1.0, ratio))
    };
    let vertex_count = vector_len(e, g, 0x38);
    let minimum_length = narrow(f64::from(
        e.get(this.cast(), CFrondEngine::m_nMinLengthSegments)
            .wrapping_add(1),
    ));
    let length_value = narrow(x87_add(
        x87_mul(
            wide(scale),
            x87_sub(f64::from(vertex_count), wide(minimum_length)),
        ),
        mlocal(minimum_length),
    ));
    let length_count = ftol(e, f64::from(length_value));
    let length_step = narrow(x87_div(
        f64::from(vector_len(e, g, 0x38)),
        f64::from(length_count.wrapping_sub(1)),
    ));
    let minimum_cross = narrow(f64::from(
        e.get(this.cast(), CFrondEngine::m_nMinCrossSegments)
            .wrapping_mul(2)
            .wrapping_add(1),
    ));
    let per_vertex = e.mem.u32(g + 0x34);
    let cross_value = narrow(x87_add(
        x87_mul(
            wide(scale),
            x87_sub(f64::from(per_vertex), wide(minimum_cross)),
        ),
        mlocal(minimum_cross),
    ));
    let cross_count = ftol(e, f64::from(cross_value));
    let cross_step = narrow(x87_div(
        f64::from(e.mem.u32(g + 0x34)),
        f64::from(cross_count.wrapping_sub(1)),
    ));
    let rows = length_count.wrapping_sub(1);
    let total = cross_count
        .wrapping_mul(2)
        .wrapping_add(1)
        .wrapping_mul(rows)
        .wrapping_sub(1);
    // `MUL` by 2: an overflow of the 32-bit product gives all ones.
    let bytes = crt::unsigned(total).saturating_mul(2);
    let buffer = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes)).addr();
    let mut written = 0u32;
    let mut row = 0i32;
    while row < length_count.wrapping_sub(1) {
        let near = ftol(e, x87_mul(f64::from(row), mlocal(length_step)));
        let mut far = ftol(
            e,
            x87_mul(f64::from(row.wrapping_add(1)), mlocal(length_step)),
        );
        let last_vertex = (vector_len(e, g, 0x38) as i32).wrapping_sub(1);
        if row == length_count.wrapping_sub(2) || far > last_vertex {
            far = (vector_len(e, g, 0x38) as i32).wrapping_sub(1);
        }
        let gap = far.wrapping_sub(near);
        let per_vertex = e.mem.u32(g + 0x34);
        let base = crt::unsigned(near).wrapping_mul(per_vertex);
        if row % 2 == 0 {
            let mut column = 0i32;
            while column < cross_count {
                let index = strip_column_index(e, g, column, cross_count, cross_step);
                let first = offset.wrapping_add(base).wrapping_add(index);
                e.mem.set_u16(buffer + 2 * written, low_u16(first));
                written += 1;
                let across = crt::unsigned(gap).wrapping_mul(e.mem.u32(g + 0x34));
                let second = offset
                    .wrapping_add(base)
                    .wrapping_add(index)
                    .wrapping_add(across);
                e.mem.set_u16(buffer + 2 * written, low_u16(second));
                written += 1;
                column += 1;
            }
        } else {
            let mut column = cross_count.wrapping_sub(1);
            while column >= 0 {
                let index = strip_column_index(e, g, column, cross_count, cross_step);
                let first = offset.wrapping_add(base).wrapping_add(index);
                e.mem.set_u16(buffer + 2 * written, low_u16(first));
                written += 1;
                let across = crt::unsigned(gap).wrapping_mul(e.mem.u32(g + 0x34));
                let second = offset
                    .wrapping_add(base)
                    .wrapping_add(index)
                    .wrapping_add(across);
                e.mem.set_u16(buffer + 2 * written, low_u16(second));
                written += 1;
                column -= 1;
            }
        }
        if row < length_count.wrapping_sub(2) {
            let previous = e.mem.u16(buffer + 2 * written.wrapping_sub(1));
            e.mem.set_u16(buffer + 2 * written, previous);
            written += 1;
        }
        row += 1;
    }
    let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
    typed_call!(
        FAMILY,
        0x00b2_fdc0,
        indexedgeometry::add_strip(
            e,
            geometry,
            low_u16(level & 0xffff),
            buffer,
            low_u16(crt::unsigned(total) & 0xffff)
        )
    );
    let geometry = e.get(this.cast(), CFrondEngine::m_pGeometry);
    let strips = e.mem.u16(geometry.addr().wrapping_add(0x26));
    e.mem
        .set_u16(geometry.addr().wrapping_add(0x26), strips.wrapping_add(1));
}

/// The direction (as an angle) of the profile between two of its points (`00b1be50`): the
/// points are fetched with four checked accesses (the exe's two reads of each) and `atan2(dz,
/// dy)` is taken of the float differences of their Z and Y components, to, from.
fn profile_slope(e: &mut Engine, points: u32, from: u32, to: u32) -> f32 {
    let to_y = vector_at(e, points, to, 0x0C);
    let from_y = vector_at(e, points, from, 0x0C);
    let to_z = vector_at(e, points, to, 0x0C);
    let from_z = vector_at(e, points, from, 0x0C);
    let dz = narrow(x87_sub(m32(e, to_z + 8), ld(e, from_z + 8)));
    let dy = narrow(x87_sub(m32(e, to_y + 4), ld(e, from_y + 4)));
    narrow(typed_call!(
        crt::FAMILY,
        0x00ec_9760,
        crt::crt_e::atan2(e, wide(dz), wide(dy))
    ))
}

// Typed from 00b1be50
/// Builds the profile of a cross-section frond for the guide `guide` (the engine map gives it no
/// name): `points` receives, for each of the profile's segments (`+0x44`) with `t = 1 - i /
/// (segments - 1)`, the point `(0, -t * radius, spline(t) * radius - spline(0) * radius)`
/// (`CVec3` pushes, `00b1e4c0`), then the same points mirrored (the second component times the
/// mirror factor) from the second to last back to the first. `normals` receives one normal per
/// point: `(0, cos(a), sin(a))` normalised, where `a` is the direction of the profile at the
/// point (`atan2` of the differences of the neighbouring points, the mean of the two for a
/// middle point, a fixed angle for the point at `segments - 1`) plus the angle offset at
/// `011f8c9c`.
pub fn build_profile(e: &mut Engine, this: Ptr, guide: Ptr, points: Ptr, normals: Ptr) {
    let g = guide.addr();
    let p = points.addr();
    let profile = e.get(this.cast(), CFrondEngine::m_pProfile).cast();
    let initial_height = f64::from(typed_call!(
        FAMILY,
        0x00b3_7ad0,
        spline::cidv_bezier_spline_evaluate(e, profile, 0.0)
    ));
    let offset = narrow(x87_mul(initial_height, m32(e, g + 0x1C)));
    let one = e.global::<f64>(ONE_DOUBLE);
    let mut i = 0u32;
    while i < e.get(this.cast(), CFrondEngine::m_nProfileSegments) {
        let segments = e.get(this.cast(), CFrondEngine::m_nProfileSegments);
        let t = narrow(x87_sub(
            1.0,
            x87_div(f64::from(i), x87_sub(f64::from(segments), one)),
        ));
        e.with_stack(0x0C, |e, point| {
            let at = point.addr();
            for k in [8u32, 4, 0] {
                e.mem.set_f32(at + k, 0.0);
            }
            e.mem.set_f32(at, 0.0);
            let y = narrow(x87_mul(-wide(t), m32(e, g + 0x1C)));
            e.mem.set_f32(at + 4, y);
            let spline = e.get(this.cast(), CFrondEngine::m_pProfile);
            let value = f64::from(typed_call!(
                FAMILY,
                0x00b3_7ad0,
                spline::cidv_bezier_spline_evaluate(e, spline.cast(), x87_quiet(t))
            ));
            let z = narrow(x87_sub(x87_mul(value, m32(e, g + 0x1C)), mlocal(offset)));
            e.mem.set_f32(at + 8, z);
            typed_call!(
                FAMILY,
                0x00b1_e4c0,
                super::vector_storage::push_triple(
                    e,
                    points.cast(),
                    Ptr::new(OneWord::one_word(point))
                )
            );
        });
        i += 1;
    }
    let mut k = e
        .get(this.cast(), CFrondEngine::m_nProfileSegments)
        .wrapping_sub(2) as i32;
    while k >= 0 {
        let element = vector_at(e, p, k as u32, 0x0C);
        e.with_stack(0x0C, |e, copy| {
            copy_words(e, copy.addr(), element, 3);
            let mirrored = x87_mul(ld(e, copy.addr() + 4), e.global::<f64>(MIRROR_FACTOR));
            st(e, copy.addr() + 4, mirrored);
            typed_call!(
                FAMILY,
                0x00b1_e4c0,
                super::vector_storage::push_triple(
                    e,
                    points.cast(),
                    Ptr::new(OneWord::one_word(copy))
                )
            );
        });
        k -= 1;
    }
    let mut i = 0u32;
    while i < vector_len(e, p, 0x0C) {
        let segments = e.get(this.cast(), CFrondEngine::m_nProfileSegments);
        let angle = if i == segments.wrapping_sub(1) {
            x87_quiet(e.global::<f32>(PROFILE_ANGLE_OFFSET))
        } else if i == 0 {
            let slope = profile_slope(e, p, 0, i.wrapping_add(1));
            narrow(x87_add(wide(slope), m32(e, PROFILE_ANGLE_OFFSET)))
        } else if i == vector_len(e, p, 0x0C).wrapping_sub(1) {
            let slope = profile_slope(e, p, i.wrapping_sub(1), i);
            narrow(x87_add(wide(slope), m32(e, PROFILE_ANGLE_OFFSET)))
        } else {
            let forward = profile_slope(e, p, i, i.wrapping_add(1));
            let backward = profile_slope(e, p, i.wrapping_sub(1), i);
            narrow(x87_add(
                x87_mul(
                    x87_add(wide(backward), mlocal(forward)),
                    e.global::<f64>(SCALE_DOUBLE),
                ),
                m32(e, PROFILE_ANGLE_OFFSET),
            ))
        };
        let sine = narrow(e.call(SIN, &args![wide(angle)]).f64());
        let cosine = narrow(e.call(COS, &args![wide(angle)]).f64());
        e.with_stack(0x0C, |e, normal| {
            let at = normal.addr();
            e.mem.set_f32(at, 0.0);
            e.mem.set_f32(at + 4, cosine);
            e.mem.set_f32(at + 8, sine);
            typed_call!(FAMILY, 0x00b1_2790, branch::normalize(e, normal));
            typed_call!(
                FAMILY,
                0x00b1_e4c0,
                super::vector_storage::push_triple(
                    e,
                    normals.cast(),
                    Ptr::new(OneWord::one_word(normal))
                )
            );
        });
        i += 1;
    }
}

// Typed from 00b1c6d0
/// Sets the texture coordinates of every vertex of `geometry` (the engine map gives it no
/// name; `this` is not read): copies the eight floats at `coords`, negates the odd ones when
/// `flip` is set (`FCHS`), resets the geometry's vertex counter (`+0x22`) and for each vertex
/// (the coordinate vector's float count over three) calls `00b31070` with the texture index and
/// the floats, counting the vertex counter up.
pub fn set_texture_coords(
    e: &mut Engine,
    _this: Ptr,
    geometry: Ptr,
    texture_index: u8,
    coords: Ptr,
    flip: u8,
) {
    e.with_stack(0x20, |e, local| {
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, local.addr(), coords.addr(), 0x20u32)
        );
        if flip != 0 {
            let mut k = 1u32;
            while k < 8 {
                let bits = x87_quiet_bits(e.mem.u32(local.addr() + 4 * k)) ^ 0x8000_0000;
                e.mem.set_u32(local.addr() + 4 * k, bits);
                k += 2;
            }
        }
        e.mem.set_u16(geometry.addr().wrapping_add(0x22), 0);
        let mut vertex = 0i32;
        loop {
            let floats =
                (e.mem
                    .u32(geometry.addr() + 0x88 + 0x10)
                    .wrapping_sub(e.mem.u32(geometry.addr() + 0x88 + 0x0C)) as i32
                    >> 2) as u32;
            let count = i32::from(low_u16(floats / 3));
            if vertex >= count {
                break;
            }
            typed_call!(
                FAMILY,
                0x00b3_1070,
                super::strip_vectors::remap_texture_coords(
                    e,
                    geometry.cast(),
                    texture_index,
                    Ptr::new(OneWord::one_word(local))
                )
            );
            let counter = e.mem.u16(geometry.addr().wrapping_add(0x22));
            e.mem
                .set_u16(geometry.addr().wrapping_add(0x22), counter.wrapping_add(1));
            vertex += 1;
        }
    });
}

// Typed from 00b1c7a0
/// The assignment of a `CIdvBezierSpline`'s fields (called from its constructor code at
/// `00b37794` and from `00b377c0`; the engine map gives it no name, so the identity is
/// unconfirmed): copies the three floats at `+0` (through the x87 stack) and the five vectors:
/// the `CVec` vectors at `+0x0C`, `+0x24`, `+0x54` and `+0x6C` (`00b1d130`) and the float
/// vector at `+0x3C` (`00b1d5d0`). Returns `this`.
pub fn assign_spline(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    for offset in [0u32, 4, 8] {
        copy_float(e, t + offset, o + offset);
    }
    typed_call!(
        FAMILY,
        0x00b1_d130,
        assign_point_vector(e, Ptr::new(t + 0x0C), Ptr::new(o + 0x0C))
    );
    typed_call!(
        FAMILY,
        0x00b1_d130,
        assign_point_vector(e, Ptr::new(t + 0x24), Ptr::new(o + 0x24))
    );
    typed_call!(
        FAMILY,
        0x00b1_d5d0,
        assign_float_vector(e, Ptr::new(t + 0x3C), Ptr::new(o + 0x3C))
    );
    typed_call!(
        FAMILY,
        0x00b1_d130,
        assign_point_vector(e, Ptr::new(t + 0x54), Ptr::new(o + 0x54))
    );
    typed_call!(
        FAMILY,
        0x00b1_d130,
        assign_point_vector(e, Ptr::new(t + 0x6C), Ptr::new(o + 0x6C))
    );
    this
}

// Typed from 00b1c850
/// `CFrondEngine::BuildGuideLods` (Xbox PDB). A guide crossing the surface-area budget belongs
/// to the current LOD.
pub fn build_guide_lods(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let guides = base + 8;
    let mut total = 0.0f32;
    let mut largest = 0.0f32;
    let mut i = 0u32;
    while i < vector_len(e, guides, 0x38) {
        let guide = vector_at(e, guides, i, 0x38);
        total = narrow(x87_add(wide(total), m32(e, guide + 0x28)));
        let guide = vector_at(e, guides, i, 0x38);
        let area = e.mem.f32(guide + 0x28);
        if largest < area {
            let guide = vector_at(e, guides, i, 0x38);
            largest = x87_quiet(e.mem.f32(guide + 0x28));
        }
        i += 1;
    }
    let largest_squared = f32::from_bits(x87_mul_store32(largest.to_bits(), largest.to_bits()));
    e.with_stack(0x20, |e, frame| {
        let removed = frame.addr();
        let random = frame.addr() + 0x18;
        typed_call!(
            FAMILY,
            0x00b3_f100,
            idv_random::cidv_random_constructor(e, Ptr::new(random))
        );
        let retention_gap = narrow(x87_sub(1.0, ld(e, base + 0x78)));
        typed_call!(
            FAMILY,
            0x00b1_d8a0,
            construct_guide_vector(e, Ptr::new(removed))
        );
        let mut i = 0u32;
        while i < vector_len(e, guides, 0x38) {
            let guide = vector_at(e, guides, i, 0x38);
            let area = x87_quiet(e.mem.f32(guide + 0x28));
            let threshold = x87_mul(wide(largest), mlocal(retention_gap));
            if f64::from(area) > threshold {
                // Set the large guides aside before sorting by fuzzy area.
                let guide = vector_at(e, guides, i, 0x38);
                typed_call!(
                    FAMILY,
                    0x00b1_db40,
                    push_guide(e, Ptr::new(removed), Ptr::new(guide))
                );
                let first = e.mem.u32(guides + 0x0C);
                e.with_stack(0x20, |e, iterators| {
                    let at = iterators.addr();
                    typed_call!(
                        FAMILY,
                        0x00b4_2980,
                        construct_guide_iterator(e, iterators, first, Ptr::new(guides))
                    );
                    let (proxy, position) = iterator_words(e, at);
                    e.mem.set_u32(at + 8, proxy);
                    e.mem.set_u32(at + 12, position);
                    typed_call!(
                        FAMILY,
                        0x00b2_3460,
                        super::frond_vectors::advance_vertex_iterator(
                            e,
                            Ptr::new(at + 8),
                            OneWord::one_word(i) as i32
                        )
                    );
                    let (proxy, position) = iterator_words(e, at + 8);
                    typed_call!(
                        FAMILY,
                        0x00b1_dd80,
                        erase_guide(e, Ptr::new(guides), Ptr::new(at + 0x10), proxy, position)
                    );
                });
                i = i.wrapping_sub(1);
            } else {
                let high = x87_quiet_bits(e.mem.u32(base + 0x74));
                let draw = narrow(draw_uniform(e, Ptr::new(random), 0, high));
                let complement = narrow(x87_sub(1.0, wide(draw)));
                let fuzzy = narrow(x87_add(
                    x87_mul(wide(complement), mlocal(area)),
                    x87_mul(wide(draw), mlocal(largest_squared)),
                ));
                let guide = vector_at(e, guides, i, 0x38);
                e.mem.set_f32(guide + 0x2C, x87_quiet(fuzzy));
            }
            i = i.wrapping_add(1);
        }
        sort_guides(e, guides);
        sort_guides(e, removed);
        let mut k = 0u32;
        while k < vector_len(e, removed, 0x38) {
            e.with_stack(0x20, |e, iterators| {
                let at = iterators.addr();
                let first = e.mem.u32(guides + 0x0C);
                typed_call!(
                    FAMILY,
                    0x00b4_2980,
                    construct_guide_iterator(e, iterators, first, Ptr::new(guides))
                );
                let (proxy, position) = iterator_words(e, at);
                let element = vector_at(e, removed, k, 0x38);
                typed_call!(
                    FAMILY,
                    0x00b1_dc50,
                    insert_guide(
                        e,
                        Ptr::new(guides),
                        Ptr::new(at + 8),
                        proxy,
                        position,
                        Ptr::new(element),
                    )
                );
            });
            k += 1;
        }
        let mut level = 0u32;
        while level < e.get(this.cast(), CFrondEngine::m_nNumLodLevels) {
            let percent = if e.get(this.cast(), CFrondEngine::m_nNumLodLevels) == 1 {
                x87_quiet(e.get(this.cast(), CFrondEngine::m_fMaxSurfaceAreaPercent))
            } else {
                let maximum = x87_quiet(e.get(this.cast(), CFrondEngine::m_fMaxSurfaceAreaPercent));
                let last_level = e
                    .get(this.cast(), CFrondEngine::m_nNumLodLevels)
                    .wrapping_sub(1);
                let t = narrow(x87_div(f64::from(level), f64::from(last_level)));
                let minimum = m32(e, base + 0x70);
                narrow(x87_add(
                    x87_mul(wide(t), x87_sub(minimum, wide(maximum))),
                    mlocal(maximum),
                ))
            };
            let budget = f32::from_bits(x87_mul_store32(percent.to_bits(), total.to_bits()));
            let mut accumulated = 0.0f32;
            e.with_stack(0x20, |e, lod| {
                let list = lod.addr();
                typed_call!(
                    FAMILY,
                    0x00b1_d8a0,
                    construct_guide_vector(e, Ptr::new(list))
                );
                if f64::from(budget) > e.global::<f64>(ZERO_DOUBLE) {
                    let mut j = 0u32;
                    while j < vector_len(e, guides, 0x38)
                        && f64::from(accumulated) <= f64::from(budget)
                    {
                        let guide = vector_at(e, guides, j, 0x38);
                        accumulated = narrow(x87_add(wide(accumulated), m32(e, guide + 0x28)));
                        let guide = vector_at(e, guides, j, 0x38);
                        typed_call!(
                            FAMILY,
                            0x00b1_db40,
                            push_guide(e, Ptr::new(list), Ptr::new(guide))
                        );
                        j += 1;
                    }
                }
                typed_call!(
                    FAMILY,
                    0x00b1_df80,
                    push_lod(e, Ptr::new(base + 0x20), Ptr::new(list))
                );
                typed_call!(
                    FAMILY,
                    0x00b1_ec70,
                    super::vector_storage::tidy_nested_records(e, Ptr::new(list))
                );
                typed_call!(FAMILY, 0x00b3_9460, spline::fn_00b39460(e, Ptr::new(list)));
            });
            level += 1;
        }
        typed_call!(
            FAMILY,
            0x00b1_ec70,
            super::vector_storage::tidy_nested_records(e, Ptr::new(removed))
        );
        typed_call!(
            FAMILY,
            0x00b3_9460,
            spline::fn_00b39460(e, Ptr::new(removed))
        );
        e.call(TRIVIAL_DESTRUCTOR, &args![random]);
    });
}

/// `std::sort` of a whole guide vector (0x38-byte elements): the iterators at the last and at
/// the first element (`00b42980`), their distance (`00b1ff00`) and the sort itself
/// (`00b23cd0`: first position, last position, the element count, an empty comparison object).
fn sort_guides(e: &mut Engine, vector: u32) {
    e.with_stack(0x10, |e, iterators| {
        let last_iterator = iterators.addr();
        let first_iterator = iterators.addr() + 8;
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b4_2980,
            construct_guide_iterator(e, iterators, last, Ptr::new(vector))
        );
        let first = e.mem.u32(vector + 0x0C);
        typed_call!(
            FAMILY,
            0x00b4_2980,
            construct_guide_iterator(e, Ptr::new(first_iterator), first, Ptr::new(vector))
        );
        let count = typed_call!(
            FAMILY,
            0x00b1_ff00,
            guide_iterator_distance(e, Ptr::new(last_iterator), Ptr::new(first_iterator))
        );
        let (_, last_position) = iterator_words(e, last_iterator);
        let (_, first_position) = iterator_words(e, first_iterator);
        typed_call!(
            FAMILY,
            0x00b2_3cd0,
            super::frond_vectors::sort_guides(
                e,
                first_position,
                last_position,
                OneWord::one_word(count as u32) as i32,
                0u8
            )
        );
    });
}

// Typed from 00b1d100
/// `SFrondTexture::SFrondTexture` (the engine map gives it no name): makes the file-name string
/// empty (`_Tidy(false, 0)`, `0044a730`); the other fields are left as they are. Returns `this`.
pub fn construct_texture(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, this.addr(), false, 0u32)
    );
    this
}

// Typed from 00b1d130
/// `std::vector<CVec>::operator=` (the engine map gives it no name; 0x18-byte elements whose
/// destructor `00aa7830` does nothing). Nothing happens for a self-assignment; an empty source
/// clears the target (`00b1e750`); a source no longer than the target is copied over it
/// (`00b23e80`), the surplus elements destroyed and the end set after the copy; a source that
/// fits in the capacity is assigned over the existing elements (`00b236a0`) and the rest
/// constructed at the end (`00b25a90`); otherwise the old storage is destroyed and freed, the
/// source's size reserved (`00b1f590`) and the whole source constructed in it. Returns `this`.
pub fn assign_point_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    if t == o {
        return this;
    }
    if vector_len(e, o, 0x18) == 0 {
        e.call(VECTOR_CLEAR, &args![this]);
        return this;
    }
    let source = vector_len(e, o, 0x18);
    let current = vector_len(e, t, 0x18);
    if source <= current {
        let first = e.mem.u32(o + 0x0C);
        let last = e.mem.u32(o + 0x10);
        let target = e.mem.u32(t + 0x0C);
        // The three bytes the exe pushes after the three words are uninitialised stack.
        let copied_end = typed_call!(
            FAMILY,
            0x00b2_3e80,
            copy_point_range(e, first, last, target, 0, 0, 0)
        );
        let old_last = e.mem.u32(t + 0x10);
        let mut element = copied_end;
        while element != old_last {
            e.call(TRIVIAL_DESTRUCTOR, &args![element]);
            // `XOR EAX,EAX; AND EAX,1`: the delete flag is the constant 0.
            element = element.wrapping_add(0x18);
        }
        let end = vector_len(e, o, 0x18)
            .wrapping_mul(0x18)
            .wrapping_add(e.mem.u32(t + 0x0C));
        e.mem.set_u32(t + 0x10, end);
        return this;
    }
    let capacity = vector_capacity(e, t, 0x18);
    if source <= capacity {
        let middle = vector_len(e, t, 0x18)
            .wrapping_mul(0x18)
            .wrapping_add(e.mem.u32(o + 0x0C));
        let (first, target) = (e.mem.u32(o + 0x0C), e.mem.u32(t + 0x0C));
        typed_call!(
            FAMILY,
            0x00b2_36a0,
            super::frond_vectors::copy_six_words(e, first, middle, target)
        );
        let (end, last) = (e.mem.u32(t + 0x10), e.mem.u32(o + 0x10));
        let result = typed_call!(
            FAMILY,
            0x00b2_5a90,
            frond_leaf_geometry::copy_records(e, middle, last, end, t + 8, 0, 0)
        );
        e.mem.set_u32(t + 0x10, result);
        return this;
    }
    if e.mem.u32(t + 0x0C) != 0 {
        let first = e.mem.u32(t + 0x0C);
        let last = e.mem.u32(t + 0x10);
        let mut element = first;
        while element != last {
            e.call(TRIVIAL_DESTRUCTOR, &args![element]);
            element = element.wrapping_add(0x18);
        }
        e.call(OPERATOR_DELETE, &args![first]);
    }
    let size = vector_len(e, o, 0x18);
    if typed_call!(
        FAMILY,
        0x00b1_f590,
        super::vector_storage::buy_records(e, this.cast(), size)
    ) {
        let target = e.mem.u32(t + 0x0C);
        let (first, last) = (e.mem.u32(o + 0x0C), e.mem.u32(o + 0x10));
        let result = typed_call!(
            FAMILY,
            0x00b2_5a90,
            frond_leaf_geometry::copy_records(e, first, last, target, t + 8, 0, 0)
        );
        e.mem.set_u32(t + 0x10, result);
    }
    this
}

// Typed from 00b1d5d0
/// `std::vector<float>::operator=` (the engine map gives it no name; 4-byte elements): nothing
/// happens for a self-assignment; an empty source clears the target (`0044a0a0`); a source no
/// longer than the target is copied over it (`0044d600`: first, last, destination) and the end
/// set after the copy; a source that fits in the capacity is copied over the existing elements
/// and the rest constructed at the end (`0060c320`: first, last, destination, the allocator at
/// `+8`); otherwise the old storage is freed, the new size reserved (`0044a240`) and the whole
/// source constructed in it. Returns `this`.
pub fn assign_float_vector(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (t, o) = (this.addr(), other.addr());
    if t == o {
        return this;
    }
    if vector_len(e, o, 4) == 0 {
        typed_call!(
            forms::FAMILY,
            0x0044_a0a0,
            forms::word_vector::word_vector_clear(e, t)
        );
        return this;
    }
    let source = vector_len(e, o, 4);
    let current = vector_len(e, t, 4);
    if source <= current {
        let (first, last, target) = (
            e.mem.u32(o + 0x0C),
            e.mem.u32(o + 0x10),
            e.mem.u32(t + 0x0C),
        );
        e.call(FLOAT_COPY_RANGE, &args![first, last, target]);
        let end = e
            .mem
            .u32(t + 0x0C)
            .wrapping_add(vector_len(e, o, 4).wrapping_mul(4));
        e.mem.set_u32(t + 0x10, end);
        return this;
    }
    let capacity = vector_capacity(e, t, 4);
    if source <= capacity {
        let middle = e
            .mem
            .u32(o + 0x0C)
            .wrapping_add(vector_len(e, t, 4).wrapping_mul(4));
        let (first, target) = (e.mem.u32(o + 0x0C), e.mem.u32(t + 0x0C));
        e.call(FLOAT_COPY_RANGE, &args![first, middle, target]);
        let (end, last) = (e.mem.u32(t + 0x10), e.mem.u32(o + 0x10));
        let result = e
            .call(FLOAT_CONSTRUCT_RANGE, &args![middle, last, end, t + 8])
            .u32();
        e.mem.set_u32(t + 0x10, result);
    } else {
        if e.mem.u32(t + 0x0C) != 0 {
            let storage = e.mem.u32(t + 0x0C);
            e.call(OPERATOR_DELETE, &args![storage]);
        }
        let size = vector_len(e, o, 4);
        if typed_call!(
            forms::FAMILY,
            0x0044_a240,
            forms::word_vector::word_vector_buy(e, t, size)
        ) {
            let (target, last, first) = (
                e.mem.u32(t + 0x0C),
                e.mem.u32(o + 0x10),
                e.mem.u32(o + 0x0C),
            );
            let result = e
                .call(FLOAT_CONSTRUCT_RANGE, &args![first, last, target, t + 8])
                .u32();
            e.mem.set_u32(t + 0x10, result);
        }
    }
    this
}

// Typed from 00b1d8a0
/// The constructor of the guide vector (`std::vector<SFrondGuide>`, the engine map gives it no
/// name): allocates the checked-iterator proxy pointing back at the vector and reserves
/// nothing (`00b1eb00`, 0). Returns `this`.
pub fn construct_guide_vector(e: &mut Engine, this: Ptr) -> Ptr {
    construct_vector(e, this, |e, this| {
        typed_call!(
            FAMILY,
            0x00b1_eb00,
            super::vector_storage::buy_nested_records(e, this.cast(), 0u32)
        );
    })
}

// Typed from 00b1d980
/// `push_back` of the vertex vector (`std::vector<SFrondVertex>`, 0x38-byte elements; the engine
/// map gives it no name): constructs the element at `value` in spare capacity (`00b23f60`) or
/// inserts it at the end (`00b1e840`).
pub fn push_vertex(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(
        e,
        this,
        value,
        0x38,
        |e, last, value, allocator| {
            typed_call!(
                FAMILY,
                0x00b2_3f60,
                frond_leaf_geometry::fill_vertices(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, this, out, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_e840,
                insert_vertex(e, this, out, proxy, pos, value)
            );
        },
    );
}

// Typed from 00b1da90
/// The destructor of the guide vector (the engine map gives it no name): tidies it (`00b1ec70`)
/// and frees its proxy.
pub fn destroy_guide_vector(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x00b1_ec70,
        super::vector_storage::tidy_nested_records(e, this.cast())
    );
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b1db00
/// The checked `operator[]` of the 0x38-byte-element vectors (the engine map gives it no name):
/// the address of element `index`; an index not below the element count takes the
/// invalid-parameter path.
pub fn guide_at(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    Ptr::new(vector_at(e, this.addr(), index, 0x38))
}

// Typed from 00b1db40
/// `push_back` of the guide vector (`std::vector<SFrondGuide>`, 0x38-byte elements; the engine
/// map gives it no name): constructs the element at `value` in spare capacity (`00b24180`) or
/// inserts it at the end (`00b1dc50`).
pub fn push_guide(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(
        e,
        this,
        value,
        0x38,
        |e, last, value, allocator| {
            typed_call!(
                FAMILY,
                0x00b2_4180,
                frond_leaf_geometry::fill_guides(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, this, out, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_dc50,
                insert_guide(e, this, out, proxy, pos, value)
            );
        },
    );
}

// Typed from 00b1dc50
/// The checked insert of one guide before the iterator (`proxy`, `position`) (the engine map
/// gives it no name): inserts with `00b1ecf0` and writes to `out` the iterator at the same index
/// afterwards (advanced with `00b23460`). Returns `out`.
pub fn insert_guide(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        position,
        value,
        0x38,
        |e, this, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_ecf0,
                insert_guide_copies(e, this, proxy, pos, 1, value)
            );
        },
        |e, iterator, index| {
            typed_call!(
                FAMILY,
                0x00b2_3460,
                super::frond_vectors::advance_vertex_iterator(e, iterator, index)
            );
        },
    )
}

// Typed from 00b1dd80
/// The erase of one element of the guide vector at the iterator position `position` (the
/// engine map gives it no name): moves the later elements down (`00b23760`), destroys the last
/// element (`00b1ebc0`), shortens the vector by one element and writes the iterator at the
/// same position to `out` (an invalid position takes the invalid-parameter path). Returns `out`.
pub fn erase_guide(e: &mut Engine, this: Ptr, out: Ptr, _unused_2: u32, position: u32) -> Ptr {
    let base = this.addr();
    let last = e.mem.u32(base + 0x10);
    typed_call!(
        FAMILY,
        0x00b2_3760,
        super::frond_vectors::assign_guides(e, position.wrapping_add(0x38), last, position)
    );
    let last = e.mem.u32(base + 0x10);
    typed_call!(
        FAMILY,
        0x00b1_ebc0,
        super::vector_storage::destroy_nested_range(e, this.cast(), last.wrapping_sub(0x38), last)
    );
    let last = e.mem.u32(base + 0x10).wrapping_sub(0x38);
    e.mem.set_u32(base + 0x10, last);
    e.mem.set_u32(out.addr(), 0);
    let proxy = checked_iterator(e, base, position);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr() + 4, position);
    out
}

// Typed from 00b1de20
/// `clear` of the guide vector (the engine map gives it no name): erases the whole range with
/// `00b1ea20`.
pub fn clear_guides(e: &mut Engine, this: Ptr) {
    erase_all(
        e,
        this,
        |e, this, out, first_proxy, first, last_proxy, last| {
            typed_call!(
                FAMILY,
                0x00b1_ea20,
                erase_guides(e, this, out, first_proxy, first, last_proxy, last)
            );
        },
    );
}

// Typed from 00b1df10
/// The destructor of the guide-lod vector (a vector of guide vectors; the engine map gives it no
/// name): tidies it (`00b1f650`) and frees its proxy.
pub fn destroy_lod_vector(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b1_f650, tidy_lod_vector(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b1df80
/// `push_back` of the guide-lod vector (a vector of guide vectors, 0x18-byte elements; the
/// engine map gives it no name): constructs the element at `value` in spare capacity
/// (`00b24290`) or inserts it at the end (`00b1f460`).
pub fn push_lod(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(
        e,
        this,
        value,
        0x18,
        |e, last, value, allocator| {
            typed_call!(
                FAMILY,
                0x00b2_4290,
                frond_leaf_geometry::fill_guide_vectors(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, this, out, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_f460,
                insert_lod(e, this, out, proxy, pos, value)
            );
        },
    );
}

// Typed from 00b1e090
/// The constructor of the texture vector (`std::vector<SFrondTexture>`, the engine map gives it
/// no name): allocates the checked-iterator proxy pointing back at the vector and reserves
/// nothing (`00b1f920`, 0). Returns `this`.
pub fn construct_texture_vector(e: &mut Engine, this: Ptr) -> Ptr {
    construct_vector(e, this, |e, this| {
        typed_call!(FAMILY, 0x00b1_f920, reserve_textures(e, this, 0));
    })
}

// Typed from 00b1e170
/// The destructor of the texture vector (the engine map gives it no name): tidies it
/// (`00b1f9e0`) and frees its proxy.
pub fn destroy_texture_vector(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00b1_f9e0, tidy_texture_vector(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

// Typed from 00b1e1e0
/// `push_back` of the texture vector (0x2C-byte elements; the engine map gives it no name):
/// constructs the element at `value` in spare capacity (`00b243a0`) or inserts it at the end
/// (`00b1f6d0`).
pub fn push_texture(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(
        e,
        this,
        value,
        0x2C,
        |e, last, value, allocator| {
            typed_call!(
                FAMILY,
                0x00b2_43a0,
                frond_leaf_geometry::fill_textures(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, this, out, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_f6d0,
                insert_texture(e, this, out, proxy, pos, value)
            );
        },
    );
}

// Typed from 00b1e2f0
/// `std::vector<SFrondTexture>::clear` (engine map): erases the whole range with `00b1f800`.
pub fn clear_textures(e: &mut Engine, this: Ptr) {
    erase_all(
        e,
        this,
        |e, this, out, first_proxy, first, last_proxy, last| {
            typed_call!(
                FAMILY,
                0x00b1_f800,
                erase_textures(e, this, out, first_proxy, first, last_proxy, last)
            );
        },
    );
}

// Typed from 00b1e640
/// `push_back` of the vector of float vectors (0x18-byte elements; the engine map gives it no
/// name): constructs the element at `value` in spare capacity (`00b24580`) or inserts it at the
/// end (`00b1fd50`).
pub fn push_float_vector(e: &mut Engine, this: Ptr, value: Ptr) {
    push_back_element(
        e,
        this,
        value,
        0x18,
        |e, last, value, allocator| {
            typed_call!(
                FAMILY,
                0x00b2_4580,
                frond_leaf_geometry::fill_float_vectors(e, last, 1, value, allocator, 0, 0)
            );
        },
        |e, this, out, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b1_fd50,
                super::vector_storage::insert_record(
                    e,
                    this.cast(),
                    Ptr::new(OneWord::one_word(out)),
                    proxy,
                    pos,
                    value.cast()
                )
            );
        },
    );
}

// Typed from 00b1e840
/// The checked insert of one vertex before the iterator (`proxy`, `position`) of a vector with
/// 0x38-byte elements (the engine map gives it no name): inserts with `00b20360` and writes to
/// `out` the iterator at the same index afterwards (advanced with `00b23460`). Returns `out`.
pub fn insert_vertex(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        position,
        value,
        0x38,
        |e, this, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b2_0360,
                super::frond_vectors::insert_vertices(
                    e,
                    this.cast(),
                    proxy,
                    pos,
                    1u32,
                    value.cast()
                )
            );
        },
        |e, iterator, index| {
            typed_call!(
                FAMILY,
                0x00b2_3460,
                super::frond_vectors::advance_vertex_iterator(e, iterator, index)
            );
        },
    )
}

// Typed from 00b1ea20
/// The erase of the range [`first_position`, `last_position`) of the guide vector (the engine
/// map gives it no name; the proxy arguments are not read): the iterators of both positions
/// are built with the vector's own proxy and, when they differ (`00b16830`), the elements
/// after the range are moved down (`00b23760`), the vacated tail destroyed (`00b1ebc0`) and the
/// vector shortened. `out` receives the iterator at `first_position`. Returns `out`.
pub fn erase_guides(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_2: u32,
    first_position: u32,
    _unused_4: u32,
    last_position: u32,
) -> Ptr {
    let base = this.addr();
    let first_proxy = checked_iterator(e, base, first_position);
    let last_proxy = checked_iterator(e, base, last_position);
    e.with_stack(0x10, |e, frame| {
        let first = frame.addr();
        let last = frame.addr() + 8;
        e.mem.set_u32(first, first_proxy);
        e.mem.set_u32(first + 4, first_position);
        e.mem.set_u32(last, last_proxy);
        e.mem.set_u32(last + 4, last_position);
        if typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(e, Ptr::new(first), Ptr::new(last))
        ) {
            let end = e.mem.u32(base + 0x10);
            let new_end = typed_call!(
                FAMILY,
                0x00b2_3760,
                super::frond_vectors::assign_guides(e, last_position, end, first_position)
            );
            let end = e.mem.u32(base + 0x10);
            typed_call!(
                FAMILY,
                0x00b1_ebc0,
                super::vector_storage::destroy_nested_range(e, this.cast(), new_end, end)
            );
            e.mem.set_u32(base + 0x10, new_end);
        }
        let (proxy, position) = iterator_words(e, first);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, position);
    });
    out
}

// Typed from 00b1ecf0
/// Checked insertion of 0x38-byte frond guide copies. The source can alias the vector; the
/// exception frame is omitted under ADR-0013.
pub fn insert_guide_copies(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let t = this.addr();
    let mut capacity = vector_capacity(e, t, 0x38);
    if count == 0 {
        return;
    }
    // The maximum element count: `0xFFFFFFFF / 0x38` (at least one).
    let limit = GUIDE_LIMIT.max(1);
    let size = vector_len(e, t, 0x38);
    if limit.wrapping_sub(size) < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        return;
    }
    let required = vector_len(e, t, 0x38).wrapping_add(count);
    if capacity < required {
        let limit = GUIDE_LIMIT.max(1);
        capacity = if limit.wrapping_sub(capacity >> 1) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let required = vector_len(e, t, 0x38).wrapping_add(count);
        if capacity < required {
            capacity = required;
        }
        let storage = typed_call!(
            FAMILY,
            0x00b2_3980,
            super::frond_vectors::allocate_vertices(e, capacity, 0u32)
        );
        let first = e.mem.u32(t + 0x0C);
        let copied = typed_call!(
            FAMILY,
            0x00b2_6450,
            frond_leaf_geometry::copy_guide_range(e, first, position, storage, t + 8)
        );
        typed_call!(
            FAMILY,
            0x00b2_4180,
            frond_leaf_geometry::fill_guides(e, copied, count, value.addr(), t + 8, 0, 0)
        );
        let filled = count.wrapping_mul(0x38).wrapping_add(copied);
        let last = e.mem.u32(t + 0x10);
        typed_call!(
            FAMILY,
            0x00b2_4030,
            frond_leaf_geometry::copy_guides(e, position, last, filled, t + 8)
        );
        let new_size = vector_len(e, t, 0x38).wrapping_add(count);
        if e.mem.u32(t + 0x0C) != 0 {
            let first = e.mem.u32(t + 0x0C);
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b1_ebc0,
                super::vector_storage::destroy_nested_range(e, this.cast(), first, last)
            );
            e.call(OPERATOR_DELETE, &args![first]);
        }
        e.mem
            .set_u32(t + 0x14, capacity.wrapping_mul(0x38).wrapping_add(storage));
        e.mem
            .set_u32(t + 0x10, new_size.wrapping_mul(0x38).wrapping_add(storage));
        e.mem.set_u32(t + 0x0C, storage);
        return;
    }
    let after = (e.mem.u32(t + 0x10).wrapping_sub(position) as i32 / 0x38) as u32;
    e.with_stack(0x38, |e, temporary| {
        let temp = temporary.addr();
        typed_call!(
            FAMILY,
            0x00b1_ff50,
            super::frond_vectors::copy_guide(e, Ptr::new(temp), value.cast())
        );
        if after < count {
            // Fewer elements follow the position than are inserted.
            let last = e.mem.u32(t + 0x10);
            typed_call!(
                FAMILY,
                0x00b2_6450,
                frond_leaf_geometry::copy_guide_range(
                    e,
                    position,
                    last,
                    count.wrapping_mul(0x38).wrapping_add(position),
                    t + 8
                )
            );
            let last = e.mem.u32(t + 0x10);
            let surplus = count.wrapping_sub((last.wrapping_sub(position) as i32 / 0x38) as u32);
            typed_call!(
                FAMILY,
                0x00b2_4180,
                frond_leaf_geometry::fill_guides(e, last, surplus, temp, t + 8, 0, 0)
            );
            let end = count.wrapping_mul(0x38).wrapping_add(e.mem.u32(t + 0x10));
            e.mem.set_u32(t + 0x10, end);
            let stop = e.mem.u32(t + 0x10).wrapping_sub(count.wrapping_mul(0x38));
            let mut element = position;
            while element != stop {
                typed_call!(
                    FAMILY,
                    0x00b2_49d0,
                    frond_leaf_geometry::assign_guide(e, Ptr::new(element), temporary)
                );
                element = element.wrapping_add(0x38);
            }
            e.call(VERTEX_VECTOR_TIDY, &args![temp]);
            typed_call!(FAMILY, 0x00b3_9460, spline::fn_00b39460(e, Ptr::new(temp)));
        } else {
            let last = e.mem.u32(t + 0x10);
            let tail = last.wrapping_sub(count.wrapping_mul(0x38));
            let end = typed_call!(
                FAMILY,
                0x00b2_4030,
                frond_leaf_geometry::copy_guides(e, tail, last, last, t + 8)
            );
            e.mem.set_u32(t + 0x10, end);
            typed_call!(
                FAMILY,
                0x00b2_38e0,
                super::frond_vectors::move_guides_backward(e, position, tail, last)
            );
            let stop = count.wrapping_mul(0x38).wrapping_add(position);
            let mut element = position;
            while element != stop {
                typed_call!(
                    FAMILY,
                    0x00b2_49d0,
                    frond_leaf_geometry::assign_guide(e, Ptr::new(element), temporary)
                );
                element = element.wrapping_add(0x38);
            }
            e.call(VERTEX_VECTOR_TIDY, &args![temp]);
            let proxy = e.mem.u32(temp);
            e.call(OPERATOR_DELETE, &args![proxy]);
        }
    });
}

// Typed from 00b1f460
/// The checked insert of one guide vector before the iterator (`proxy`, `position`) of the
/// guide-lod vector (0x18-byte elements; the engine map gives it no name): inserts with
/// `00b20ce0` and writes to `out` the iterator at the same index afterwards (advanced with
/// `00b16890`). Returns `out`.
pub fn insert_lod(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        position,
        value,
        0x18,
        |e, this, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b2_0ce0,
                super::frond_vectors::insert_guide_vectors(
                    e,
                    this.cast(),
                    proxy,
                    pos,
                    1u32,
                    value.cast()
                )
            );
        },
        |e, iterator, index| {
            typed_call!(
                FAMILY,
                0x00b1_6890,
                super::flare_vectors::advance_flares(e, iterator, index as u32)
            );
        },
    )
}

// Typed from 00b1f650
/// Tidies the guide-lod vector (0x18-byte elements; the engine map gives it no name): when it
/// has storage, destroys the elements (`00b20c30`: first, last) and frees the storage, then
/// zeroes the first, last and end pointers.
pub fn tidy_lod_vector(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x0C) != 0 {
        let first = e.mem.u32(base + 0x0C);
        let last = e.mem.u32(base + 0x10);
        typed_call!(
            FAMILY,
            0x00b2_0c30,
            super::frond_vectors::destroy_guide_vectors(e, this.addr(), first, last)
        );
        let storage = e.mem.u32(base + 0x0C);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(base + 0x0C, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
}

// Typed from 00b1f6d0
/// The checked insert of one texture before the iterator (`proxy`, `position`) of the texture
/// vector (0x2C-byte elements; the engine map gives it no name): inserts with `00b21560` and
/// writes to `out` the iterator at the same index afterwards (advanced with `00b23520`).
/// Returns `out`.
pub fn insert_texture(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    insert_one(
        e,
        this,
        out,
        proxy,
        position,
        value,
        0x2C,
        |e, this, proxy, pos, value| {
            typed_call!(
                FAMILY,
                0x00b2_1560,
                super::frond_vectors::insert_textures(
                    e,
                    this.cast(),
                    proxy,
                    pos,
                    1u32,
                    value.cast()
                )
            );
        },
        |e, iterator, index| {
            typed_call!(
                FAMILY,
                0x00b2_3520,
                super::frond_vectors::advance_texture_iterator(e, iterator, index)
            );
        },
    )
}

// Typed from 00b1f800
/// The erase of the range [`first_position`, `last_position`) of the texture vector (the engine
/// map gives it no name; the proxy arguments are not read): the iterators of both positions
/// are built with the vector's own proxy and, when they differ (`00b16830`), the elements after
/// the range are moved down (`00b23830`), the vacated tail's strings destroyed (`_Tidy(1, 0)`)
/// and the vector shortened. `out` receives the iterator at `first_position`. Returns `out`.
pub fn erase_textures(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    _unused_2: u32,
    first_position: u32,
    _unused_4: u32,
    last_position: u32,
) -> Ptr {
    let base = this.addr();
    let first_proxy = checked_iterator(e, base, first_position);
    let last_proxy = checked_iterator(e, base, last_position);
    e.with_stack(0x10, |e, frame| {
        let first = frame.addr();
        let last = frame.addr() + 8;
        e.mem.set_u32(first, first_proxy);
        e.mem.set_u32(first + 4, first_position);
        e.mem.set_u32(last, last_proxy);
        e.mem.set_u32(last + 4, last_position);
        if typed_call!(
            FAMILY,
            0x00b1_6830,
            super::flare_vectors::iterators_differ(e, Ptr::new(first), Ptr::new(last))
        ) {
            let end = e.mem.u32(base + 0x10);
            let new_end = typed_call!(
                FAMILY,
                0x00b2_3830,
                super::frond_vectors::assign_textures(e, last_position, end, first_position)
            );
            let old_end = e.mem.u32(base + 0x10);
            let mut element = new_end;
            while element != old_end {
                typed_call!(
                    forms::FAMILY,
                    0x0044_a730,
                    forms::debug_string::tidy(e, element, true, 0u32)
                );
                // `XOR EDX,EDX; AND EDX,1`: the delete flag is the constant 0.
                element = element.wrapping_add(0x2C);
            }
            e.mem.set_u32(base + 0x10, new_end);
        }
        let (proxy, position) = iterator_words(e, first);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, position);
    });
    out
}

// Typed from 00b1f920
/// The storage reservation of the texture vector (the engine map gives it no name; `_Buy`):
/// clears the first, last and end pointers; a count of zero returns false; a count above the
/// maximum (`0x5D1745D` elements) raises the length error (`00b0fb80`); otherwise it allocates
/// `count` elements (`00b23b50`) and sets first, last and end (`count * 0x2C` further).
/// Returns true unless the count was zero.
pub fn reserve_textures(e: &mut Engine, this: Ptr, count: u32) -> bool {
    let base = this.addr();
    e.mem.set_u32(base + 0x0C, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
    if count == 0 {
        return false;
    }
    // The maximum element count, `0xFFFFFFFF / 0x2C` (at least one).
    let limit = TEXTURE_LIMIT.max(1);
    if limit < count {
        typed_call!(FAMILY, 0x00b0_fb80, run_00b0eca0::throw_vector_too_long(e));
        return true;
    }
    let storage = typed_call!(
        FAMILY,
        0x00b2_3b50,
        super::frond_vectors::allocate_textures(e, count, 0u32)
    );
    e.mem.set_u32(base + 0x0C, storage);
    e.mem.set_u32(base + 0x10, storage);
    e.mem
        .set_u32(base + 0x14, count.wrapping_mul(0x2C).wrapping_add(storage));
    true
}

// Typed from 00b1f9e0
/// Tidies the texture vector (the engine map gives it no name): when it has storage, destroys
/// the file-name string of each element (`_Tidy(1, 0)`) and frees the storage, then zeroes the
/// first, last and end pointers.
pub fn tidy_texture_vector(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x0C) != 0 {
        let first = e.mem.u32(base + 0x0C);
        let last = e.mem.u32(base + 0x10);
        let mut element = first;
        while element != last {
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, element, true, 0u32)
            );
            // `XOR EAX,EAX; AND EAX,1`: the delete flag is the constant 0.
            element = element.wrapping_add(0x2C);
        }
        let storage = e.mem.u32(base + 0x0C);
        e.call(OPERATOR_DELETE, &args![storage]);
    }
    e.mem.set_u32(base + 0x0C, 0);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0);
}

// Typed from 00b1ff00
/// The difference of two checked iterators of the guide vector (the engine map gives it no
/// name; `this` and `other` are the iterators, proxy at `+0`, position at `+4`): both must have
/// the same non-null proxy (otherwise the invalid-parameter path); the result is the position
/// difference over 0x38.
pub fn guide_iterator_distance(e: &mut Engine, this: Ptr, other: Ptr) -> i32 {
    let proxy = e.mem.u32(this.addr());
    if proxy == 0 || proxy != e.mem.u32(other.addr()) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let bytes = e
        .mem
        .u32(this.addr() + 4)
        .wrapping_sub(e.mem.u32(other.addr() + 4)) as i32;
    bytes / 0x38
}

// Typed from 00b23e80
/// Copies the 0x18-byte elements [`first`, `last`) to `destination` one after the other (six
/// words each; the engine map gives it no name; `cdecl`, six words, the last three never read)
/// and returns the end of the copy, `destination + count * 0x18`.
pub fn copy_point_range(
    e: &mut Engine,
    first: u32,
    last: u32,
    destination: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let count = (last.wrapping_sub(first) as i32) / 0x18;
    let end = (count as u32).wrapping_mul(0x18).wrapping_add(destination);
    let mut source = first;
    let mut target = destination;
    while source != last {
        copy_words(e, target, source, 6);
        source = source.wrapping_add(0x18);
        target = target.wrapping_add(0x18);
    }
    end
}

// Typed from 00b42980
/// `std::_Vector_const_iterator<SFrondGuide>`'s constructor (Xbox PDB name): the iterator at
/// `this` (proxy at `+0`, position at `+4`) for `position` in `vector`; clears the proxy first,
/// takes the invalid-parameter path unless the vector exists and `position` lies between its
/// first and last pointers, then stores the vector's proxy and the position. Returns `this`.
pub fn construct_guide_iterator(e: &mut Engine, this: Ptr, position: u32, vector: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    let proxy = checked_iterator(e, vector.addr(), position);
    e.mem.set_u32(this.addr(), proxy);
    e.mem.set_u32(this.addr() + 4, position);
    this
}
