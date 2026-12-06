//! Bézier splines, their control vectors, and the cache of parsed splines.

use crate::image;
use engine_core::abi::OneWord;
use engine_core::prelude::*;
use engine_core::ptr::Ptr;
use engine_core::typed_call;

use super::{frondengine, random::truncate, FAMILY};
use crate::native::to_float;
use crate::{crt, forms};

/// `operator delete(pointer)` (`cdecl`).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// The CRT's invalid-parameter handler (`cdecl`, no arguments).
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
/// `isspace(int)` (`cdecl`).
const ISSPACE: u32 = 0x00ec_8965;
/// `sscanf(buffer, format, ...)` (`cdecl`).
const SSCANF: u32 = 0x00ec_a4a6;
/// `atof(string)` (`cdecl`; `double` in ST0).
const ATOF: u32 = 0x00ec_a573;
/// `atol(string)` (`cdecl`).
const ATOL: u32 = 0x00ec_a6d3;
/// `std::basic_string::compare(const string&)` (`thiscall`, `int` result).
const STRING_COMPARE: u32 = 0x00ac_9da0;
/// `_CxxThrowException(object, throw_info)`.
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
/// `std::exception::exception(const char* const&)` (`thiscall`), the base
/// of `std::bad_alloc`.
const EXCEPTION_FROM_MESSAGE: u32 = 0x00ec_78f1;
/// `std::string::npos`.
const STRING_NPOS: u32 = 0x0101_73f0;
/// `"%s"`.
const FORMAT_STRING: u32 = 0x0101_9f08;
/// `"BezierSpline"`.
const BEZIER_SPLINE_TAG: u32 = 0x010a_57e8;
/// `499.0` (`double`): the index scale of the 500-sample table.
const SAMPLE_SCALE: u32 = 0x010a_57e0;
/// `1/499 = 0.002004008f`: the spacing of the samples.
const SAMPLE_SPACING: u32 = 0x010a_57dc;
/// `0.5` (`double`).
const HALF: u32 = 0x0101_1588;

/// The cache of splines by name (`std::map<std::string, CIdvBezierSpline*>`,
/// a global; unnamed in the engine map).
const SPLINE_CACHE: u32 = 0x011f_8e2c;
/// The map's `_Myhead` pointer slot (the cache object plus 0x18).
const SPLINE_CACHE_HEAD: u32 = 0x011f_8e44;
/// `std::vector<float>::_Tidy()` (`thiscall`, `0065f240`).
const VECTOR_FLOAT_TIDY: u32 = 0x0065_f240;
/// `std::vector<float>::push_back(const float&)` (`thiscall`, `006578e0`).
const VECTOR_FLOAT_PUSH_BACK: u32 = 0x0065_78e0;
/// The vector's capacity growth helper (`thiscall`, `00b0fb80`): the
/// `length_error` throw for a too long vector.
/// `CVec`'s destructor (`thiscall`, `00aa7830`): does nothing; the linker
/// shares it with other empty destructors.
const TRIVIAL_DESTRUCTOR: u32 = 0x00aa_7830;

/// The static `CIdvRandom` of `Evaluate`, its init flag and its atexit
/// destructor.
const EVALUATE_RANDOM: (u32, u32, u32) = (0x011f_8e10, 0x011f_8e14, 0x00fd_c700);
/// The static `CIdvRandom` of `ScaledVariance`, its init flag and its atexit
/// destructor.
const VARIANCE_RANDOM: (u32, u32, u32) = (0x011f_8e18, 0x011f_8e1c, 0x00fd_c710);

image! {
    /// A PC `std::vector` as the code reads it: the iterator-debugging proxy
    /// word, then the first, last and end pointers.
    pub struct StdVector / StdVectorImage: 0x18 {
        /// The container proxy (iterator checking).
        0x00 proxy: u32,
        0x04 reserved: [u8; 8],
        /// `_Myfirst`.
        0x0C first: u32,
        /// `_Mylast`.
        0x10 last: u32,
        /// `_Myend`.
        0x14 end: u32,
    }

    /// `CVec` (Xbox PDB), 0x18 bytes: up to five floats and their count.
    pub struct CVec / CVecImage: 0x18 {
        /// `m_afData[0]` (Xbox PDB).
        0x00 m_afData0: f32,
        /// `m_afData[1]` (Xbox PDB).
        0x04 m_afData1: f32,
        /// `m_afData[2]` (Xbox PDB).
        0x08 m_afData2: f32,
        /// `m_afData[3]` (Xbox PDB).
        0x0C m_afData3: f32,
        /// `m_afData[4]` (Xbox PDB).
        0x10 m_afData4: f32,
        /// `m_nSize` (Xbox PDB).
        0x14 m_nSize: i32,
    }

    /// `CIdvBezierSpline` (Xbox PDB) on PC, 0x84 bytes; each of the five
    /// vectors is 0x18 bytes (0x10 on Xbox).
    pub struct CIdvBezierSpline / CIdvBezierSplineImage: 0x84 {
        /// `m_fMin` (Xbox PDB).
        0x00 m_fMin: f32,
        /// `m_fMax` (Xbox PDB).
        0x04 m_fMax: f32,
        /// `m_fVariance` (Xbox PDB).
        0x08 m_fVariance: f32,
        /// `m_vControlPoints` (Xbox PDB): `vector<CVec>`.
        0x0C m_vControlPoints: Inline<StdVector> = StdVectorImage,
        /// `m_vControlPointTangents` (Xbox PDB): `vector<CVec>`.
        0x24 m_vControlPointTangents: Inline<StdVector> = StdVectorImage,
        /// `m_vControlPointTangentLengths` (Xbox PDB): `vector<float>`.
        0x3C m_vControlPointTangentLengths: Inline<StdVector> = StdVectorImage,
        /// `m_vEvenlySpacedPoints` (Xbox PDB): `vector<CVec>`.
        0x54 m_vEvenlySpacedPoints: Inline<StdVector> = StdVectorImage,
        /// `m_vSplinePoints` (Xbox PDB): `vector<CVec>`.
        0x6C m_vSplinePoints: Inline<StdVector> = StdVectorImage,
    }
}

/// The number of elements of the vector at `vector`: the byte difference of
/// the last and first pointers divided (signed) by `stride`.
fn element_count(e: &Engine, vector: u32, stride: i32) -> i32 {
    let first = e.mem.u32(vector.wrapping_add(0x0c));
    let last = e.mem.u32(vector.wrapping_add(0x10));
    (last.wrapping_sub(first) as i32) / stride
}

/// The checked vector access: the invalid-parameter handler runs unless
/// `index` is below `count` (an unsigned compare).
fn check_index(e: &mut Engine, index: u32, count: i32) {
    if index >= count as u32 {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// The address of element `index` of the `CVec` vector at `vector`.
fn cvec_element(e: &Engine, vector: u32, index: u32) -> u32 {
    index
        .wrapping_mul(0x18)
        .wrapping_add(e.mem.u32(vector.wrapping_add(0x0c)))
}

/// The debug iterator check the vector code makes: the invalid-parameter
/// handler runs when the vector is null or `position` is outside
/// `[first, last]`.
fn check_position(e: &mut Engine, vector: u32, position: u32) {
    let first = e.mem.u32(vector.wrapping_add(0x0c));
    let last = e.mem.u32(vector.wrapping_add(0x10));
    if vector == 0 || first > position || position > last {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// Copies the six words of a `CVec` from `from` to `to`.
fn copy_cvec(e: &mut Engine, from: u32, to: u32) {
    for i in 0..6 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The data of a `std::string` (`c_str()`): the inline buffer, or the heap
/// pointer once the reserve reaches 0x10.
fn string_data(e: &Engine, string: u32) -> u32 {
    if e.mem.u32(string.wrapping_add(0x18)) < 0x10 {
        string.wrapping_add(4)
    } else {
        e.mem.u32(string.wrapping_add(4))
    }
}

/// Linear interpolation at the running x87 precision, retaining the exponent until the store.
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    let a = f64::from(x87_quiet(a));
    let delta = x87_sub(f64::from(b), a);
    f32::from_bits(x87_store32(x87_add(x87_mul(delta, f64::from(t)), a)))
}

/// The first use of a function-local static `CIdvRandom`: sets the init flag,
/// constructs the object and registers its destructor with `atexit`.
fn init_static_random(e: &mut Engine, (object, flag, destructor): (u32, u32, u32)) {
    if e.global::<u32>(flag) & 1 == 0 {
        let flags = e.global::<u32>(flag);
        e.set_global(flag, flags | 1);
        typed_call!(
            FAMILY,
            0x00b3_f100,
            super::idv_random::cidv_random_constructor(e, Ptr::new(object))
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(destructor))
        );
    }
}

/// `operator new`-style allocation of the container proxy
/// (`thiscall`-free helper at `0044d670`: count, hint).
const PROXY_ALLOCATE: u32 = 0x0044_d670;
/// `std::_Uninit_copy(first, last, dest, allocator, tag, tag)` (`cdecl`,
/// `00b25a90`; unnamed in the engine map).
/// The `std::exception` base constructor (`thiscall`, `00ec78f1`) for the
/// `bad_alloc` throw.
const BAD_ALLOC_CONSTRUCTOR: u32 = EXCEPTION_FROM_MESSAGE;
/// The `std::bad_alloc` vtable.
const BAD_ALLOC_VTABLE: u32 = 0x0101_76f8;
/// The `std::bad_alloc` throw info.
const BAD_ALLOC_THROW_INFO: u32 = 0x0114_0ef8;
/// `"invalid map/set<T> iterator"`, the text of the erase-at-end throw.
const MAP_ITERATOR_TEXT: u32 = 0x010a_5804;
/// The vtable of the exception thrown by that erase.
const MAP_ITERATOR_VTABLE: u32 = 0x010a_57fc;
/// The throw info of that exception.
const MAP_ITERATOR_THROW_INFO: u32 = 0x0117_327c;
/// `"map/set<T> too long"`.
const MAP_TOO_LONG_TEXT: u32 = 0x010a_31a0;
/// The vtable of the `length_error` thrown for it.
const MAP_TOO_LONG_VTABLE: u32 = 0x0101_73dc;
/// The throw info of that exception.
const MAP_TOO_LONG_THROW_INFO: u32 = 0x0114_0cb0;

/// The largest element count of a `vector<CVec>` (`0xaaaaaaa`, the maximum
/// the allocator reports for 0x18 byte elements).
const CVEC_MAX_COUNT: u32 = 0x0aaa_aaaa;
/// The largest node count of the map (`0x7ffffff`).
const MAP_MAX_COUNT: u32 = 0x07ff_ffff;
/// The red colour of a tree node.
const NODE_RED: u8 = 0;
/// The black colour of a tree node.
const NODE_BLACK: u8 = 1;

/// `CIdvBezierSpline::CIdvBezierSpline(const std::string& name)` (Xbox PDB):
/// builds the five empty vectors, then looks `name` up in the cache of
/// splines. A miss parses the text description, builds the 500 samples,
/// stores a copy of the spline in the cache (a null pointer when the
/// allocation fails); a hit assigns the cached spline. Returns `this`.
// Typed from 00b37660
pub fn cidv_bezier_spline_constructor(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    name: Ptr,
) -> Ptr<CIdvBezierSpline> {
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, this.at(CIdvBezierSpline::m_vControlPoints).cast())
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(
            e,
            this.at(CIdvBezierSpline::m_vControlPointTangents).cast()
        )
    );
    typed_call!(
        forms::FAMILY,
        0x0044_9fd0,
        forms::word_vector::word_vector_construct(
            e,
            this.at(CIdvBezierSpline::m_vControlPointTangentLengths)
                .addr()
        )
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(
            e,
            this.at(CIdvBezierSpline::m_vEvenlySpacedPoints).cast()
        )
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, this.at(CIdvBezierSpline::m_vSplinePoints).cast())
    );
    let slot = typed_call!(
        FAMILY,
        0x00b3_9210,
        fn_00b39210(e, Ptr::new(SPLINE_CACHE), name)
    );
    let cached = e.mem.u32(slot);
    if cached == 0 {
        typed_call!(FAMILY, 0x00b3_7cc0, cidv_bezier_spline_parse(e, this, name));
        typed_call!(FAMILY, 0x00b3_8430, fn_00b38430(e, this, 500u32));
        let object = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x84u32)
        )
        .addr();
        let copy = if object == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00b3_77c0, fn_00b377c0(e, Ptr::new(object), this)).addr()
        };
        let slot = typed_call!(
            FAMILY,
            0x00b3_9210,
            fn_00b39210(e, Ptr::new(SPLINE_CACHE), name)
        );
        e.mem.set_u32(slot, copy);
    } else {
        typed_call!(
            FAMILY,
            0x00b1_c7a0,
            frondengine::assign_spline(e, this.cast(), Ptr::new(cached))
        );
    }
    this
}

/// `CIdvBezierSpline::CIdvBezierSpline(const CIdvBezierSpline&)` (identified
/// from its use as the copy for the cache): the five empty vectors, then the
/// field-wise assignment from `other`. Returns `this`.
// Typed from 00b377c0
pub fn fn_00b377c0(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    other: Ptr<CIdvBezierSpline>,
) -> Ptr<CIdvBezierSpline> {
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, this.at(CIdvBezierSpline::m_vControlPoints).cast())
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(
            e,
            this.at(CIdvBezierSpline::m_vControlPointTangents).cast()
        )
    );
    typed_call!(
        forms::FAMILY,
        0x0044_9fd0,
        forms::word_vector::word_vector_construct(
            e,
            this.at(CIdvBezierSpline::m_vControlPointTangentLengths)
                .addr()
        )
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(
            e,
            this.at(CIdvBezierSpline::m_vEvenlySpacedPoints).cast()
        )
    );
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, this.at(CIdvBezierSpline::m_vSplinePoints).cast())
    );
    typed_call!(
        FAMILY,
        0x00b1_c7a0,
        frondengine::assign_spline(e, this.cast(), other.cast())
    );
    this
}

/// `CIdvBezierSpline::~CIdvBezierSpline` (Xbox PDB): destroys the five
/// vectors in reverse order of construction (spline points, evenly spaced
/// points, tangent lengths, tangents, control points); each is tidied and
/// its container proxy freed.
// Typed from 00b37880
pub fn cidv_bezier_spline_destructor(e: &mut Engine, this: Ptr<CIdvBezierSpline>) {
    for field in [
        CIdvBezierSpline::m_vSplinePoints,
        CIdvBezierSpline::m_vEvenlySpacedPoints,
    ] {
        let vector = this.at(field);
        typed_call!(FAMILY, 0x00b3_97f0, cvec_vector_tidy(e, vector));
        let proxy = e.mem.u32(vector.addr());
        e.call(OPERATOR_DELETE, &args![proxy]);
    }
    let lengths = this.at(CIdvBezierSpline::m_vControlPointTangentLengths);
    e.call(VECTOR_FLOAT_TIDY, &args![lengths]);
    let proxy = e.mem.u32(lengths.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
    for field in [
        CIdvBezierSpline::m_vControlPointTangents,
        CIdvBezierSpline::m_vControlPoints,
    ] {
        let vector = this.at(field);
        typed_call!(FAMILY, 0x00b3_97f0, cvec_vector_tidy(e, vector));
        let proxy = e.mem.u32(vector.addr());
        e.call(OPERATOR_DELETE, &args![proxy]);
    }
}

/// Empties the spline cache (identified from the code; the engine map has
/// no name): every cached spline is destroyed and freed, its slot cleared,
/// then the map is cleared.
// Typed from 00b37a00
pub fn fn_00b37a00(e: &mut Engine) {
    // The exe's frame (`SUB ESP,0x3c` under `EBP`): 0x3c bytes, the iterator at +0x34
    // (`EBP-8`) and the end iterator at +0x2c (`EBP-0x10`).
    e.with_stack(0x3c, |e, frame| {
        let frame = frame.addr();
        let iterator = frame + 0x34;
        typed_call!(
            FAMILY,
            0x00b3_93b0,
            fn_00b393b0(e, Ptr::new(SPLINE_CACHE), Ptr::new(iterator))
        );
        let end = frame + 0x2c;
        loop {
            // The end iterator: the cache's proxy and its head node. (The null
            // check of the cache's address is always satisfied.)
            let head = e.mem.u32(SPLINE_CACHE_HEAD);
            let proxy = e.mem.u32(SPLINE_CACHE);
            e.mem.set_u32(end, proxy);
            e.mem.set_u32(end + 4, head);
            if !typed_call!(
                FAMILY,
                0x00b1_6830,
                super::flare_vectors::iterators_differ(
                    e,
                    Ptr::new(OneWord::one_word(iterator)),
                    Ptr::new(OneWord::one_word(end))
                )
            ) {
                break;
            }
            let pair = typed_call!(FAMILY, 0x00b3_b090, fn_00b3b090(e, Ptr::new(iterator)));
            let spline = e.mem.u32(pair.wrapping_add(0x1c));
            if spline != 0 {
                typed_call!(
                    FAMILY,
                    0x00b3_7880,
                    cidv_bezier_spline_destructor(e, Ptr::new(spline))
                );
                // The scalar-deleting-destructor flag is the constant 1 here, so
                // the delete always runs.
                e.call(OPERATOR_DELETE, &args![spline]);
            }
            let pair = typed_call!(FAMILY, 0x00b3_b090, fn_00b3b090(e, Ptr::new(iterator)));
            e.mem.set_u32(pair.wrapping_add(0x1c), 0);
            typed_call!(FAMILY, 0x00b3_b100, fn_00b3b100(e, Ptr::new(iterator)));
        }
        typed_call!(FAMILY, 0x00b3_9400, fn_00b39400(e, Ptr::new(SPLINE_CACHE)));
    });
}

/// `CIdvBezierSpline::Evaluate(float t)` (Xbox PDB): the curve's value at
/// `t` in `0..=1`, scaled into `[min, max]`, plus a random amount within
/// the spline's variance. With a table of exactly 500 samples the value is
/// the sample at `trunc(t * 499)` (the last sample for 499), interpolated
/// linearly with the next one by the rest of `t * 499` expressed in sample
/// spacings. With any other table size the result is 0. The random draw uses
/// a function-local `CIdvRandom`.
// Typed from 00b37ad0
pub fn cidv_bezier_spline_evaluate(e: &mut Engine, this: Ptr<CIdvBezierSpline>, t: f32) -> f32 {
    let mut value = 0.0f32;
    let samples = this.addr() + 0x54;
    if element_count(e, samples, 0x18) == 500 {
        let scale = e.global::<f64>(SAMPLE_SCALE);
        let index = truncate(e, x87_mul(f64::from(t), scale));
        if index == 499 {
            check_index(e, index, element_count(e, samples, 0x18));
            let point = cvec_element(e, samples, index);
            value = x87_quiet(f32::from_bits(e.mem.u32(point + 4)));
        } else {
            let spacing = e.global::<f32>(SAMPLE_SPACING) as f64;
            let signed_index = i32::from_ne_bytes(index.to_ne_bytes());
            let base = x87_mul(f64::from(signed_index), spacing);
            let fraction =
                f32::from_bits(x87_store32(x87_div(x87_sub(f64::from(t), base), spacing)));
            let next = index.wrapping_add(1);
            check_index(e, next, element_count(e, samples, 0x18));
            let upper = cvec_element(e, samples, next);
            check_index(e, index, element_count(e, samples, 0x18));
            let lower = cvec_element(e, samples, index);
            let low = x87_quiet(f32::from_bits(e.mem.u32(lower + 4)));
            let high = f32::from_bits(e.mem.u32(upper + 4));
            value = lerp(low, high, fraction);
        }
        let min = e.get(this, CIdvBezierSpline::m_fMin);
        let max = e.get(this, CIdvBezierSpline::m_fMax);
        value = lerp(min, max, value);
        init_static_random(e, EVALUATE_RANDOM);
        let variance = x87_quiet(e.get(this, CIdvBezierSpline::m_fVariance));
        let drawn = f64::from(typed_call!(
            FAMILY,
            0x00b3_f130,
            super::idv_random::cidv_random_get_uniform(
                e,
                Ptr::new(EVALUATE_RANDOM.0),
                -variance,
                variance
            )
        ));
        value = f32::from_bits(x87_store32(x87_add(drawn, f64::from(value))));
    }
    x87_quiet(value)
}

/// `CIdvBezierSpline::Parse(const std::string& text)` (Xbox PDB): reads the
/// text description. The first token must be `BezierSpline`, followed by the
/// minimum, maximum and variance; a `{` then starts a point count and, for
/// each point, five numbers: the position (two floats), the tangent (two
/// floats) and the tangent length, which go to `AddPoint`. Anything else
/// leaves the spline as it was.
// Typed from 00b37cc0
pub fn cidv_bezier_spline_parse(e: &mut Engine, this: Ptr<CIdvBezierSpline>, text: Ptr) {
    // The exe's frame (`SUB ESP,0x12c` under `EBP`): 0x12c bytes, the token buffer at +0x24
    // (`EBP-0x108`) and the numbers at +8 (point `EBP-0x124`, tangent `EBP-0x118`).
    e.with_stack(0x12c, |e, frame| {
        let frame = frame.addr();
        let token = frame + 0x24;
        let numbers = frame + 8;
        let mut position = string_data(e, text.addr());
        position = typed_call!(FAMILY, 0x00b3_7f50, next_token(e, position, token));
        if typed_call!(
            crt::FAMILY,
            0x00ec_6da0,
            crt::string::strcmp(e, token, BEZIER_SPLINE_TAG)
        ) == 0
        {
            for field in [
                CIdvBezierSpline::m_fMin,
                CIdvBezierSpline::m_fMax,
                CIdvBezierSpline::m_fVariance,
            ] {
                position = typed_call!(FAMILY, 0x00b3_7f50, next_token(e, position, token));
                let value = to_float(e.call(ATOF, &args![token]).f64());
                e.set(this, field, value);
            }
            position = typed_call!(FAMILY, 0x00b3_7f50, next_token(e, position, token));
            if e.mem.u8(token) as i8 as i32 == 0x7b {
                position = typed_call!(FAMILY, 0x00b3_7f50, next_token(e, position, token));
                let count = e.call(ATOL, &args![token]).i32();
                let mut i = 0i32;
                while i < count {
                    // Five numbers: the point (two floats), the tangent (two
                    // floats) and the tangent length. The buffer holds them as
                    // the exe does: point at +0 and +4, length at +8, tangent
                    // at +0xc and +0x10.
                    for offset in [0u32, 4, 0xc, 0x10, 8] {
                        position = typed_call!(FAMILY, 0x00b3_7f50, next_token(e, position, token));
                        let value = to_float(e.call(ATOF, &args![token]).f64());
                        e.mem.set_f32(numbers + offset, value);
                    }
                    let length = x87_quiet(e.mem.f32(numbers + 8));
                    typed_call!(
                        FAMILY,
                        0x00b3_80e0,
                        fn_00b380e0(e, this, Ptr::new(numbers), Ptr::new(numbers + 0xc), length)
                    );
                    i = i.wrapping_add(1);
                }
            }
        }
    });
}

/// `NextToken(text, token)` (identified from the code; the engine map has
/// no name; `cdecl`): skips white space at `text`, reads the next
/// whitespace-delimited word into `token` with `sscanf("%s")` and returns the
/// position just after it.
// Typed from 00b37f50
pub fn next_token(e: &mut Engine, text: u32, token: u32) -> u32 {
    let mut text = text;
    loop {
        let character = e.mem.u8(text) as i8 as i32;
        if e.call(ISSPACE, &args![character]).i32() == 0 {
            break;
        }
        text = text.wrapping_add(1);
    }
    e.call(SSCANF, &args![text, FORMAT_STRING, token]);
    let length = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, token));
    length.wrapping_add(text)
}

/// `CIdvBezierSpline::ScaledVariance(float t)` (Xbox PDB): with exactly 500
/// samples, a random amount within `+-variance * sample(round(t * 499))`
/// (the sample's second component); otherwise 0. The draw uses a
/// function-local `CIdvRandom`.
// Typed from 00b37fa0
pub fn cidv_bezier_spline_scaled_variance(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    t: f32,
) -> f32 {
    let mut value = 0.0f32;
    let samples = this.addr() + 0x54;
    if element_count(e, samples, 0x18) == 500 {
        let scale = e.global::<f64>(SAMPLE_SCALE);
        let half = e.global::<f64>(HALF);
        let index = truncate(e, x87_add(x87_mul(f64::from(t), scale), half));
        check_index(e, index, element_count(e, samples, 0x18));
        let point = cvec_element(e, samples, index);
        value = x87_quiet(f32::from_bits(e.mem.u32(point + 4)));
        init_static_random(e, VARIANCE_RANDOM);
        let variance = e.get(this, CIdvBezierSpline::m_fVariance).to_bits();
        let high = f32::from_bits(x87_mul_store32(variance, value.to_bits()));
        let low = f32::from_bits(x87_mul_store32(variance ^ 0x8000_0000, value.to_bits()));
        value = typed_call!(
            FAMILY,
            0x00b3_f130,
            super::idv_random::cidv_random_get_uniform(e, Ptr::new(VARIANCE_RANDOM.0), low, high)
        );
    }
    x87_quiet(value)
}

/// A `CVec` passed by value: its six words, as the code pushes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CVecArg(pub [u32; 6]);

impl Arg for CVecArg {
    const WORDS: usize = 6;
    fn take(words: &[u32], i: &mut usize) -> Self {
        let mut value = [0u32; 6];
        for word in value.iter_mut() {
            *word = u32::take(words, i);
        }
        CVecArg(value)
    }
    fn put(self, out: &mut Vec<u32>) {
        out.extend_from_slice(&self.0);
    }
}

/// The six words of the `CVec` at `address`.
fn cvec_words(e: &Engine, address: u32) -> CVecArg {
    let mut words = [0u32; 6];
    for (i, word) in (0u32..).zip(words.iter_mut()) {
        *word = e.mem.u32(address.wrapping_add(4 * i));
    }
    CVecArg(words)
}

/// `CIdvBezierSpline::AddPoint` (identified from the code; the engine map
/// has no name): adds a control point (`point`, two floats) with a tangent
/// (`tangent`, two floats, normalised) and a tangent `length`. When there
/// already is a point, the Bezier handles are appended to the spline points:
/// the previous point plus its tangent times its length, and the new point
/// minus the new tangent times `length`. Then the point is appended to the
/// control points and the spline points, the tangent to the tangents and the
/// length to the lengths.
// Typed from 00b380e0
pub fn fn_00b380e0(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    point: Ptr,
    tangent: Ptr,
    length: f32,
) {
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x274`, the cookie): 0x284 bytes
    // below `EBP`, then the saved `EBP`, the return address and the three argument slots; the
    // float pushed for the lengths is `length`'s own slot (`EBP+0x10`, +0x294). The new point
    // at +0x260 (`EBP-0x24`), the new tangent at +0x248 (`EBP-0x3c`), the first scaled tangent
    // and handle at +0x22c and +0x214 (`EBP-0x58`, `EBP-0x70`), the second at +0x1fc and +0x1e4
    // (`EBP-0x88`, `EBP-0xa0`).
    e.with_stack(0x298, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x28c, point.addr());
        e.mem.set_u32(frame + 0x290, tangent.addr());
        e.mem.set_u32(frame + 0x294, length.to_bits());
        add_point_in_frame(e, this, point, tangent, length, frame);
    });
}

/// [`fn_00b380e0`] in the exe's frame (`frame` is its lowest address).
fn add_point_in_frame(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    point: Ptr,
    tangent: Ptr,
    length: f32,
    frame: u32,
) {
    let new_point = frame + 0x260;
    let x = x87_quiet(e.mem.f32(point.addr()));
    let y = x87_quiet(e.mem.f32(point.addr() + 4));
    typed_call!(
        FAMILY,
        0x00b3_c500,
        cvec_from_two(e, Ptr::new(new_point), x, y)
    );
    let new_tangent = frame + 0x248;
    let x = x87_quiet(e.mem.f32(tangent.addr()));
    let y = x87_quiet(e.mem.f32(tangent.addr() + 4));
    typed_call!(
        FAMILY,
        0x00b3_c500,
        cvec_from_two(e, Ptr::new(new_tangent), x, y)
    );
    typed_call!(
        FAMILY,
        0x00b3_c600,
        cvec_normalize(e, Ptr::new(new_tangent))
    );

    let controls = this.addr() + 0x0c;
    let tangents = this.addr() + 0x24;
    let lengths = this.addr() + 0x3c;
    let spline_points = this.addr() + 0x6c;
    if element_count(e, controls, 0x18) != 0 {
        let last = (element_count(e, controls, 0x18) - 1) as u32;
        let length_count = (e
            .mem
            .u32(lengths + 0x10)
            .wrapping_sub(e.mem.u32(lengths + 0x0c)) as i32)
            >> 2;
        check_index(e, last, length_count);
        let previous_length = e.mem.u32(lengths + 0x0c).wrapping_add(last.wrapping_mul(4));
        check_index(e, last, element_count(e, tangents, 0x18));
        let previous_tangent = cvec_element(e, tangents, last);
        let scaled = frame + 0x22c;
        let factor = x87_quiet(e.mem.f32(previous_length));
        let scaled = typed_call!(
            FAMILY,
            0x00b3_c840,
            cvec_scale(e, Ptr::new(previous_tangent), Ptr::new(scaled), factor)
        )
        .addr();
        check_index(e, last, element_count(e, controls, 0x18));
        let previous_point = cvec_element(e, controls, last);
        let handle = frame + 0x214;
        let handle = typed_call!(
            FAMILY,
            0x00b3_c660,
            cvec_add(
                e,
                Ptr::new(previous_point),
                Ptr::new(handle),
                Ptr::new(scaled)
            )
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b3_9100,
            cvec_vector_push_back(e, Ptr::new(spline_points), Ptr::new(handle))
        );
        e.call(TRIVIAL_DESTRUCTOR, &args![handle]);
        e.call(TRIVIAL_DESTRUCTOR, &args![scaled]);

        let scaled = frame + 0x1fc;
        let scaled = typed_call!(
            FAMILY,
            0x00b3_c840,
            cvec_scale(
                e,
                Ptr::new(new_tangent),
                Ptr::new(scaled),
                x87_quiet(length)
            )
        )
        .addr();
        let handle = frame + 0x1e4;
        let handle = typed_call!(
            FAMILY,
            0x00b3_c750,
            cvec_subtract(e, Ptr::new(new_point), Ptr::new(handle), Ptr::new(scaled))
        )
        .addr();
        typed_call!(
            FAMILY,
            0x00b3_9100,
            cvec_vector_push_back(e, Ptr::new(spline_points), Ptr::new(handle))
        );
        e.call(TRIVIAL_DESTRUCTOR, &args![handle]);
        e.call(TRIVIAL_DESTRUCTOR, &args![scaled]);
    }
    typed_call!(
        FAMILY,
        0x00b3_9100,
        cvec_vector_push_back(e, Ptr::new(controls), Ptr::new(new_point))
    );
    typed_call!(
        FAMILY,
        0x00b3_9100,
        cvec_vector_push_back(e, Ptr::new(spline_points), Ptr::new(new_point))
    );
    typed_call!(
        FAMILY,
        0x00b3_9100,
        cvec_vector_push_back(e, Ptr::new(tangents), Ptr::new(new_tangent))
    );
    let length_slot = frame + 0x294;
    e.call(VECTOR_FLOAT_PUSH_BACK, &args![lengths, length_slot]);
    e.call(TRIVIAL_DESTRUCTOR, &args![new_tangent]);
    e.call(TRIVIAL_DESTRUCTOR, &args![new_point]);
}

/// Builds the table of `count` evenly spaced samples (identified from the
/// code; the engine map has no name): evaluates the Bezier chain at
/// `i / count` into a temporary vector, then for each `k / count` finds the
/// segment of that vector whose first components bracket it and stores the
/// sample whose first component is `k / count` and second the linear
/// interpolation of the segment's second components. The first sample is the
/// first control point, the last one the last control point.
// Typed from 00b38430
pub fn fn_00b38430(e: &mut Engine, this: Ptr<CIdvBezierSpline>, count: u32) {
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x184`, the cookie): 0x194
    // bytes. The local vector at +0x170 (`EBP-0x24`), the first blank vector at +0x10c
    // (`EBP-0x88`) and the second at +0xc4 (`EBP-0xd0`), the point result at +0x12c
    // (`EBP-0x68`) and the sample at +0x14c (`EBP-0x48`).
    e.with_stack(0x194, |e, frame| {
        resample_in_frame(e, this, count, frame.addr())
    });
}

/// [`fn_00b38430`] in the exe's frame (`frame` is its lowest address).
fn resample_in_frame(e: &mut Engine, this: Ptr<CIdvBezierSpline>, count: u32, frame: u32) {
    let local = frame + 0x170;
    typed_call!(
        FAMILY,
        0x00b3_1270,
        super::strip_vectors::construct_rows(e, Ptr::new(OneWord::one_word(local)))
    );
    let blank = frame + 0x10c;
    typed_call!(
        FAMILY,
        0x00b3_c470,
        super::cvec::construct(e, Ptr::new(OneWord::one_word(blank)))
    );
    let blank_value = cvec_words(e, blank);
    typed_call!(
        FAMILY,
        0x00b3_9490,
        cvec_vector_resize(e, Ptr::new(local), count, blank_value)
    );
    e.call(TRIVIAL_DESTRUCTOR, &args![blank]);

    let mut i = 0u32;
    while i < count {
        let u = to_float(x87_div(f64::from(i), f64::from(count)));
        let result = frame + 0x12c;
        let point = typed_call!(
            FAMILY,
            0x00b3_8b50,
            fn_00b38b50(e, this, Ptr::new(result), u)
        )
        .addr();
        check_index(e, i, element_count(e, local, 0x18));
        let destination = cvec_element(e, local, i);
        copy_cvec(e, point, destination);
        e.call(TRIVIAL_DESTRUCTOR, &args![result]);
        i = i.wrapping_add(1);
    }

    let samples = this.addr() + 0x54;
    typed_call!(
        FAMILY,
        0x00b1_e750,
        super::frond_vectors::clear_cvec_vector(e, Ptr::new(samples))
    );
    let second_blank = frame + 0xc4;
    typed_call!(
        FAMILY,
        0x00b3_c470,
        super::cvec::construct(e, Ptr::new(OneWord::one_word(second_blank)))
    );
    let blank_value = cvec_words(e, second_blank);
    typed_call!(
        FAMILY,
        0x00b3_9490,
        cvec_vector_resize(e, Ptr::new(samples), count, blank_value)
    );
    e.call(TRIVIAL_DESTRUCTOR, &args![second_blank]);

    let mut start = 0u32;
    let controls = this.addr() + 0x0c;
    // The unsigned "above zero" test after `TEST` is a non-zero test.
    if element_count(e, controls, 0x18) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first_control = cvec_element(e, controls, 0);
    if element_count(e, samples, 0x18) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let first_sample = cvec_element(e, samples, 0);
    copy_cvec(e, first_control, first_sample);

    let mut k = 1u32;
    while k < count.wrapping_sub(1) {
        let mut t = to_float(x87_div(f64::from(k), f64::from(count)));
        let mut j = start;
        while j < count.wrapping_sub(1) {
            check_index(e, j, element_count(e, local, 0x18));
            let lower = cvec_element(e, local, j);
            let lower_x = e.mem.f32(lower);
            // `t >= lower.x`, false when either is a NaN.
            if lower_x <= t {
                let next = j.wrapping_add(1);
                check_index(e, next, element_count(e, local, 0x18));
                let upper = cvec_element(e, local, next);
                let upper_x = e.mem.f32(upper);
                // `upper.x > t`, false when either is a NaN.
                if upper_x > t {
                    start = j;
                    break;
                }
            }
            j = j.wrapping_add(1);
        }
        let sample = frame + 0x14c;
        typed_call!(
            FAMILY,
            0x00b3_c550,
            cvec_from_five(
                e,
                Ptr::new(sample),
                x87_quiet(t),
                0.0f32,
                0.0f32,
                0.0f32,
                0.0f32
            )
        );
        check_index(e, start, element_count(e, local, 0x18));
        let a = cvec_element(e, local, start);
        let next = start.wrapping_add(1);
        check_index(e, next, element_count(e, local, 0x18));
        let b = cvec_element(e, local, next);
        check_index(e, start, element_count(e, local, 0x18));
        let c = cvec_element(e, local, start);
        let offset = x87_sub(f64::from(t), f64::from(e.mem.f32(a)));
        let width = x87_sub(f64::from(e.mem.f32(b)), f64::from(e.mem.f32(c)));
        t = f32::from_bits(x87_store32(x87_div(offset, width)));
        check_index(e, next, element_count(e, local, 0x18));
        let d = cvec_element(e, local, next);
        check_index(e, start, element_count(e, local, 0x18));
        let f = cvec_element(e, local, start);
        let low = x87_quiet(e.mem.f32(f + 4));
        let y = lerp(low, e.mem.f32(d + 4), t);
        e.mem.set_f32(sample + 4, x87_quiet(y));
        check_index(e, k, element_count(e, samples, 0x18));
        let destination = cvec_element(e, samples, k);
        copy_cvec(e, sample, destination);
        e.call(TRIVIAL_DESTRUCTOR, &args![sample]);
        k = k.wrapping_add(1);
    }

    let control_count = element_count(e, controls, 0x18);
    let last = (control_count - 1) as u32;
    check_index(e, last, element_count(e, controls, 0x18));
    let last_control = cvec_element(e, controls, last);
    let end = count.wrapping_sub(1);
    check_index(e, end, element_count(e, samples, 0x18));
    let last_sample = cvec_element(e, samples, end);
    copy_cvec(e, last_control, last_sample);

    typed_call!(FAMILY, 0x00b3_97f0, cvec_vector_tidy(e, Ptr::new(local)));
    let proxy = e.mem.u32(local);
    e.call(OPERATOR_DELETE, &args![proxy]);
}

/// The point of the Bezier chain at `t` (identified from the code; the engine
/// map has no name): `t` is clamped to `0..=1` (a NaN becomes 0), scaled by
/// the number of segments (control points minus one); the integer part picks
/// the segment (the last control point at the end) and the rest is the
/// parameter of the cubic Bezier through the segment's four spline points.
/// With fewer than two control points the result is the zero point of size 2.
/// Returns `out`.
// Typed from 00b38b50
pub fn fn_00b38b50(e: &mut Engine, this: Ptr<CIdvBezierSpline>, out: Ptr, t: f32) -> Ptr {
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0xa8`, the cookie): 0xb8 bytes,
    // the result at +0x90 (`EBP-0x28`) and the segment point at +0x64 (`EBP-0x54`).
    e.with_stack(0xb8, |e, frame| {
        point_at_in_frame(e, this, out, t, frame.addr())
    })
}

/// [`fn_00b38b50`] in the exe's frame (`frame` is its lowest address).
fn point_at_in_frame(
    e: &mut Engine,
    this: Ptr<CIdvBezierSpline>,
    out: Ptr,
    t: f32,
    frame: u32,
) -> Ptr {
    let result = frame + 0x90;
    typed_call!(
        FAMILY,
        0x00b3_c4b0,
        super::cvec::construct_sized(e, Ptr::new(OneWord::one_word(result)), 2i32)
    );
    let controls = this.addr() + 0x0c;
    let count = element_count(e, controls, 0x18);
    if count > 1 {
        // `t > 0 ? t : 0`, then `1 > t ? t : 1` (a NaN takes the bound).
        let mut t = t;
        t = if t > 0.0 { t } else { 0.0 };
        t = x87_quiet(t);
        t = if 1.0 > t { t } else { 1.0 };
        t = x87_quiet(t);
        t = to_float(x87_mul(f64::from(count - 1), f64::from(t)));
        let index = i32::from_ne_bytes(truncate(e, f64::from(t)).to_ne_bytes());
        let fraction = to_float(x87_sub(f64::from(t), f64::from(index)));
        let mut found = false;
        let mut i = 0i32;
        let spline_points = this.addr() + 0x6c;
        while i < count && !found {
            if i == count - 1 {
                check_index(e, i as u32, element_count(e, controls, 0x18));
                let control = cvec_element(e, controls, i as u32);
                copy_cvec(e, control, result);
                found = true;
            } else if (t as f64) >= (i as f64) && (t as f64) < ((i + 1) as f64) {
                let mut addresses = [0u32; 4];
                // The four spline points of the segment: 3i + 3, 3i + 2,
                // 3i + 1 and 3i, each checked in that order.
                for (slot, step) in [3i32, 2, 1, 0].into_iter().enumerate() {
                    let index = i.wrapping_mul(3).wrapping_add(step) as u32;
                    check_index(e, index, element_count(e, spline_points, 0x18));
                    addresses[slot] = cvec_element(e, spline_points, index);
                }
                let temporary = frame + 0x64;
                let point = typed_call!(
                    FAMILY,
                    0x00b3_8f40,
                    fn_00b38f40(
                        e,
                        this.cast(),
                        Ptr::new(temporary),
                        Ptr::new(addresses[3]),
                        Ptr::new(addresses[2]),
                        Ptr::new(addresses[1]),
                        Ptr::new(addresses[0]),
                        fraction
                    )
                )
                .addr();
                copy_cvec(e, point, result);
                e.call(TRIVIAL_DESTRUCTOR, &args![temporary]);
                found = true;
            }
            i = i.wrapping_add(1);
        }
    }
    copy_cvec(e, result, out.addr());
    e.call(TRIVIAL_DESTRUCTOR, &args![result]);
    out
}

/// The cubic Bezier point (identified from the code; the engine map has no
/// name; `thiscall` with `this` unused): de Casteljau on the first two
/// components of the four control points `p0..p3` at `t`, each `lerp` being
/// `(b - a) * t + a` rounded to `f32`. Builds the two-float `CVec` at `out`
/// and returns it.
#[allow(clippy::too_many_arguments)]
// Typed from 00b38f40
pub fn fn_00b38f40(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    p0: Ptr,
    p1: Ptr,
    p2: Ptr,
    p3: Ptr,
    t: f32,
) -> Ptr {
    let at = |e: &Engine, p: Ptr, offset: u32| e.mem.f32(p.addr() + offset);
    let q0 = [
        lerp(at(e, p0, 0), at(e, p1, 0), t),
        lerp(at(e, p0, 4), at(e, p1, 4), t),
    ];
    let q1 = [
        lerp(at(e, p1, 0), at(e, p2, 0), t),
        lerp(at(e, p1, 4), at(e, p2, 4), t),
    ];
    let q2 = [
        lerp(at(e, p2, 0), at(e, p3, 0), t),
        lerp(at(e, p2, 4), at(e, p3, 4), t),
    ];
    let r0 = [lerp(q0[0], q1[0], t), lerp(q0[1], q1[1], t)];
    let r1 = [lerp(q1[0], q2[0], t), lerp(q1[1], q2[1], t)];
    let y = lerp(r0[1], r1[1], t);
    let x = lerp(r0[0], r1[0], t);
    typed_call!(
        FAMILY,
        0x00b3_c500,
        cvec_from_two(e, out.cast(), x87_quiet(x), x87_quiet(y))
    );
    out
}

/// `CVec::CVec(float x, float y)` (identified from the Xbox PDB layout it
/// fills; the engine map has no name): the first two components set, the
/// rest cleared, the size 2. Returns `this`.
// Typed from 00b3c500
pub fn cvec_from_two(e: &mut Engine, this: Ptr<CVec>, x: f32, y: f32) -> Ptr<CVec> {
    e.set(this, CVec::m_afData0, x87_quiet(x));
    e.set(this, CVec::m_afData1, x87_quiet(y));
    e.set(this, CVec::m_afData4, 0.0);
    e.set(this, CVec::m_afData3, 0.0);
    e.set(this, CVec::m_afData2, 0.0);
    e.set(this, CVec::m_nSize, 2);
    this
}

/// `CVec::CVec(float, float, float, float, float)` (identified from the Xbox
/// PDB layout it fills; the engine map has no name): all five components
/// set, the size 5. Returns `this`.
// Typed from 00b3c550
pub fn cvec_from_five(
    e: &mut Engine,
    this: Ptr<CVec>,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
    f: f32,
) -> Ptr<CVec> {
    e.set(this, CVec::m_afData0, x87_quiet(a));
    e.set(this, CVec::m_afData1, x87_quiet(b));
    e.set(this, CVec::m_afData2, x87_quiet(c));
    e.set(this, CVec::m_afData3, x87_quiet(d));
    e.set(this, CVec::m_afData4, x87_quiet(f));
    e.set(this, CVec::m_nSize, 5);
    this
}

/// `CVec::Normalize` (Xbox PDB): divides every component by the length
/// (`CVec::Length`, stored as a `float`), unless the length compares equal to
/// 0 (a NaN length divides).
// Typed from 00b3c600
pub fn cvec_normalize(e: &mut Engine, this: Ptr<CVec>) {
    let length = typed_call!(FAMILY, 0x00b3_c5a0, super::cvec::length(e, this.cast()));
    // FCOMP with 0.0, then `TEST AH, 0x44` / `JNP`: only an equal result
    // skips the loop.
    if length != 0.0 {
        let mut i = 0i32;
        while i < e.get(this, CVec::m_nSize) {
            let address = this.addr().wrapping_add((i as u32).wrapping_mul(4));
            let divided = x87_div(x87_load32(e.mem.u32(address)), x87_m32(length.to_bits()));
            e.mem.set_u32(address, x87_store32(divided));
            i = i.wrapping_add(1);
        }
    }
}

/// The component-wise `CVec` operators apply the operation to `0..this.size`
/// and copy the local's six words to `out`. For addition and subtraction the
/// local starts with the smaller size. Constructors cap the size at five,
/// but a malformed size above six reaches the loop. The exe's local starts
/// at `EBP-0x24`. Writes to components 6–8 overwrite the SEH record, 9–10 the
/// saved `EBP` and return address, 11–12 the arguments (`out` at `EBP+8`
/// and `factor` or `other` at `EBP+0xc`), and later components the caller's
/// frame. The emulator skips writes past the local.
/// The local sits at `local_offset` of the operator's `frame_size`-byte frame.
fn cvec_combine(
    e: &mut Engine,
    this: Ptr<CVec>,
    out: Ptr<CVec>,
    local_size: i32,
    (frame_size, local_offset): (u32, u32),
    component: impl FnMut(&Engine, i32) -> f32,
) -> Ptr<CVec> {
    e.with_stack(frame_size, |e, frame| {
        combine_into(
            e,
            this,
            out,
            local_size,
            frame.addr() + local_offset,
            component,
        )
    })
}

/// [`cvec_combine`] with its local `CVec` at `local`.
fn combine_into(
    e: &mut Engine,
    this: Ptr<CVec>,
    out: Ptr<CVec>,
    local_size: i32,
    local: u32,
    mut component: impl FnMut(&Engine, i32) -> f32,
) -> Ptr<CVec> {
    typed_call!(
        FAMILY,
        0x00b3_c4b0,
        super::cvec::construct_sized(e, Ptr::new(local), OneWord::one_word(local_size) as i32)
    );
    let mut i = 0i32;
    while i < e.get(this, CVec::m_nSize) {
        let value = component(e, i);
        if (0..6).contains(&i) {
            e.mem.set_f32(local + 4 * i as u32, value);
        }
        i = i.wrapping_add(1);
    }
    copy_cvec(e, local, out.addr());
    e.call(TRIVIAL_DESTRUCTOR, &args![local]);
    out
}

/// `CVec::operator+` (Xbox PDB): the result `out` has the smaller of the two
/// sizes; its components `0..this.size` are the sums, each rounded to `f32`.
/// Returns `out`.
// Typed from 00b3c660
pub fn cvec_add(e: &mut Engine, this: Ptr<CVec>, out: Ptr<CVec>, other: Ptr<CVec>) -> Ptr<CVec> {
    let size = e.get(this, CVec::m_nSize);
    let other_size = e.get(other, CVec::m_nSize);
    let local_size = if size < other_size { size } else { other_size };
    // The frame: 0x38 bytes, the local at +0x14 (`EBP-0x24`).
    cvec_combine(e, this, out, local_size, (0x38, 0x14), |e, i| {
        let offset = (i as u32).wrapping_mul(4);
        let a = e.mem.u32(this.addr().wrapping_add(offset));
        let b = e.mem.u32(other.addr().wrapping_add(offset));
        f32::from_bits(x87_store32(x87_add(x87_load32(a), x87_m32(b))))
    })
}

/// `CVec::operator-` (Xbox PDB): the result `out` has the smaller of the two
/// sizes; its components `0..this.size` are the differences, each rounded to
/// `f32`. Returns `out`.
// Typed from 00b3c750
pub fn cvec_subtract(
    e: &mut Engine,
    this: Ptr<CVec>,
    out: Ptr<CVec>,
    other: Ptr<CVec>,
) -> Ptr<CVec> {
    let size = e.get(this, CVec::m_nSize);
    let other_size = e.get(other, CVec::m_nSize);
    let local_size = if size < other_size { size } else { other_size };
    // The frame: 0x38 bytes, the local at +0x14 (`EBP-0x24`).
    cvec_combine(e, this, out, local_size, (0x38, 0x14), |e, i| {
        let offset = (i as u32).wrapping_mul(4);
        let a = e.mem.u32(this.addr().wrapping_add(offset));
        let b = e.mem.u32(other.addr().wrapping_add(offset));
        f32::from_bits(x87_store32(x87_sub(x87_load32(a), x87_m32(b))))
    })
}

/// `CVec::operator*(float)` (Xbox PDB): the result `out` has the size of
/// `this`; its components are the products with `factor`, each rounded to
/// `f32`. Returns `out`.
// Typed from 00b3c840
pub fn cvec_scale(e: &mut Engine, this: Ptr<CVec>, out: Ptr<CVec>, factor: f32) -> Ptr<CVec> {
    let size = e.get(this, CVec::m_nSize);
    // The frame: 0x34 bytes, the local at +0x10 (`EBP-0x24`).
    cvec_combine(e, this, out, size, (0x34, 0x10), |e, i| {
        let offset = (i as u32).wrapping_mul(4);
        let a = e.mem.u32(this.addr().wrapping_add(offset));
        f32::from_bits(x87_mul_store32(a, factor.to_bits()))
    })
}

/// `std::vector<CVec>::~vector` (`fastcall`; identified from the code): tidies
/// the vector, then frees its container proxy.
// Typed from 00b39090
pub fn cvec_vector_destructor(e: &mut Engine, this: Ptr<StdVector>) {
    typed_call!(FAMILY, 0x00b3_97f0, cvec_vector_tidy(e, this));
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

/// `std::vector<CVec>::push_back(const CVec&)` (identified from the code):
/// with room left (size below the capacity; a vector without a buffer has
/// capacity 0) the value is copied to the end and the end advanced; otherwise
/// the insert at the end reallocates.
// Typed from 00b39100
pub fn cvec_vector_push_back(e: &mut Engine, this: Ptr<StdVector>, value: Ptr) {
    let vector = this.addr();
    let size = element_count(e, vector, 0x18) as u32;
    let capacity = if e.mem.u32(vector + 0x0c) == 0 {
        0
    } else {
        let first = e.mem.u32(vector + 0x0c);
        let end = e.mem.u32(vector + 0x14);
        ((end.wrapping_sub(first) as i32) / 0x18) as u32
    };
    if size < capacity {
        let end = e.mem.u32(vector + 0x10);
        // The two byte arguments after the allocator are the allocator tags
        // of the call; the callee does not read them (the second is an
        // uninitialised stack byte in the exe).
        typed_call!(
            FAMILY,
            0x00b3_b5f0,
            cvec_uninit_fill_n(e, end, 1u32, value, vector + 8, 0u32, 0u32)
        );
        e.mem.set_u32(vector + 0x10, end.wrapping_add(0x18));
    } else {
        let end = e.mem.u32(vector + 0x10);
        check_position(e, vector, end);
        let proxy = e.mem.u32(vector);
        // The exe's frame (`SUB ESP,0x60` under `EBP`): the returned iterator at +0x48
        // (`EBP-0x18`).
        e.with_stack(0x60, |e, frame| {
            let out = frame.addr() + 0x48;
            typed_call!(
                FAMILY,
                0x00b3_96c0,
                cvec_vector_insert_one(e, this, Ptr::new(out), proxy, end, value)
            );
        });
    }
}

/// The map's `begin()` (identified from the code; the engine map has no
/// name): the iterator for the leftmost node (the head's left link): the
/// proxy word of the map, then the node. Returns `out`.
// Typed from 00b393b0
pub fn fn_00b393b0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let head = e.mem.u32(this.addr() + 0x18);
    let leftmost = e.mem.u32(head);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, leftmost);
    if this.addr() == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(this.addr());
    e.mem.set_u32(out.addr(), proxy);
    out
}

/// The map's `clear()` (identified from the code; the engine map has no
/// name): erases the tree below the root, then makes the head's parent, left
/// and right links point at the head and the size 0.
// Typed from 00b39400
pub fn fn_00b39400(e: &mut Engine, this: Ptr) {
    let map = this.addr();
    let head = e.mem.u32(map + 0x18);
    let root = e.mem.u32(head + 4);
    typed_call!(FAMILY, 0x00b3_a050, fn_00b3a050(e, this, root));
    let head = e.mem.u32(map + 0x18);
    e.mem.set_u32(head + 4, head);
    e.mem.set_u32(map + 0x1c, 0);
    let head = e.mem.u32(map + 0x18);
    e.mem.set_u32(head, head);
    let head = e.mem.u32(map + 0x18);
    e.mem.set_u32(head + 8, head);
}

/// Frees the container proxy at the start of the object (identified from the
/// code; the engine map has no name).
// Typed from 00b39460
pub fn fn_00b39460(e: &mut Engine, this: Ptr) {
    let proxy = e.mem.u32(this.addr());
    e.call(OPERATOR_DELETE, &args![proxy]);
}

/// `std::vector<CVec>::insert(position, value)` (identified from the code):
/// remembers the offset of `position` from the first element (0 for an empty
/// vector; the iterators are checked), inserts one copy of `value` there
/// (`00b3a0d0`, which may reallocate) and writes the iterator for the same
/// offset in the new buffer to `out`. Returns `out`.
// Typed from 00b396c0
pub fn cvec_vector_insert_one(
    e: &mut Engine,
    this: Ptr<StdVector>,
    out: Ptr,
    proxy: u32,
    position: u32,
    value: Ptr,
) -> Ptr {
    let vector = this.addr();
    let offset = if element_count(e, vector, 0x18) == 0 {
        0
    } else {
        let first = e.mem.u32(vector + 0x0c);
        check_position(e, vector, first);
        let own_proxy = e.mem.u32(vector);
        if proxy == 0 || proxy != own_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        (position.wrapping_sub(first) as i32) / 0x18
    };
    typed_call!(
        FAMILY,
        0x00b3_a0d0,
        cvec_vector_insert_n(e, this, proxy, position, 1u32, value)
    );
    let first = e.mem.u32(vector + 0x0c);
    check_position(e, vector, first);
    // The exe's frame (`SUB ESP,0x34` under `EBP`): the iterator at +0x10 (`EBP-0x24`).
    e.with_stack(0x34, |e, frame| {
        let iterator = frame.addr() + 0x10;
        e.mem.set_u32(iterator, e.mem.u32(vector));
        e.mem.set_u32(iterator + 4, first);
        typed_call!(
            FAMILY,
            0x00b1_6890,
            super::flare_vectors::advance_flares(e, Ptr::new(iterator), offset as u32)
        );
        let proxy = e.mem.u32(iterator);
        let position = e.mem.u32(iterator + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, position);
    });
    out
}

/// `std::vector<CVec>::_Tidy` (identified from the code): when there is a
/// buffer, runs the (empty) element destructor over `first..last` and frees
/// the buffer; then clears the three pointers.
// Typed from 00b397f0
pub fn cvec_vector_tidy(e: &mut Engine, this: Ptr<StdVector>) {
    let vector = this.addr();
    if e.mem.u32(vector + 0x0c) != 0 {
        let last = e.mem.u32(vector + 0x10);
        let mut element = e.mem.u32(vector + 0x0c);
        while element != last {
            e.call(TRIVIAL_DESTRUCTOR, &args![element]);
            element = element.wrapping_add(0x18);
        }
        let buffer = e.mem.u32(vector + 0x0c);
        e.call(OPERATOR_DELETE, &args![buffer]);
    }
    e.mem.set_u32(vector + 0x0c, 0);
    e.mem.set_u32(vector + 0x10, 0);
    e.mem.set_u32(vector + 0x14, 0);
}

/// `std::vector<CVec>::resize(new_size, value)` (identified from the code;
/// `value` is passed by value and destroyed at the end): grows with copies of
/// `value` (insert at the end) or erases the elements from `new_size` on. The
/// sizes are compared as unsigned numbers.
// Typed from 00b39490
pub fn cvec_vector_resize(e: &mut Engine, this: Ptr<StdVector>, new_size: u32, value: CVecArg) {
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0xb8`, the cookie): 0xc8 bytes
    // below `EBP`, then the saved `EBP`, the return address, `new_size` (+0xd0) and the `CVec`
    // passed by value (+0xd4, `EBP+0xc`), which is the copy inserted. The advanced iterator at
    // +0x68 (`EBP-0x60`) and the erase result at +0x7c (`EBP-0x4c`).
    e.with_stack(0xec, |e, frame| {
        resize_in_frame(e, this, new_size, value, frame.addr())
    });
}

/// [`cvec_vector_resize`] in the exe's frame (`frame` is its lowest address).
fn resize_in_frame(
    e: &mut Engine,
    this: Ptr<StdVector>,
    new_size: u32,
    value: CVecArg,
    frame: u32,
) {
    let vector = this.addr();
    e.mem.set_u32(frame + 0xd0, new_size);
    let copy = frame + 0xd4;
    for (i, word) in (0u32..).zip(value.0) {
        e.mem.set_u32(copy + 4 * i, word);
    }
    if (element_count(e, vector, 0x18) as u32) < new_size {
        let last = e.mem.u32(vector + 0x10);
        check_position(e, vector, last);
        let proxy = e.mem.u32(vector);
        let missing = new_size.wrapping_sub(element_count(e, vector, 0x18) as u32);
        typed_call!(
            FAMILY,
            0x00b3_a0d0,
            cvec_vector_insert_n(e, this, proxy, last, missing, Ptr::new(copy))
        );
    } else if new_size < element_count(e, vector, 0x18) as u32 {
        let last = e.mem.u32(vector + 0x10);
        check_position(e, vector, last);
        let last_proxy = e.mem.u32(vector);
        let first = e.mem.u32(vector + 0x0c);
        check_position(e, vector, first);
        let first_proxy = e.mem.u32(vector);
        let iterator = frame + 0x68;
        e.mem.set_u32(iterator, first_proxy);
        e.mem.set_u32(iterator + 4, first);
        typed_call!(
            FAMILY,
            0x00b1_6890,
            super::flare_vectors::advance_flares(
                e,
                Ptr::new(OneWord::one_word(iterator)),
                new_size
            )
        );
        let erase_proxy = e.mem.u32(iterator);
        let erase_position = e.mem.u32(iterator + 4);
        let result = frame + 0x7c;
        typed_call!(
            FAMILY,
            0x00b1_ffd0,
            super::frond_vectors::erase_guide_vectors(
                e,
                this.cast(),
                Ptr::new(OneWord::one_word(result)),
                erase_proxy,
                erase_position,
                last_proxy,
                last
            )
        );
    }
    e.call(TRIVIAL_DESTRUCTOR, &args![copy]);
}

/// `std::vector<CVec>::_Insert_n(where, count, value)` (identified from the
/// code; the first argument is the iterator's proxy and is not read).
/// Nothing happens for a count of 0; a count above the room left reports a
/// length error. Without room for the new size the buffer is replaced by one
/// of at least 1.5 times the capacity: the head is copied, `count` copies of
/// `value` are filled in, the tail is copied and the old buffer freed. With
/// room, the tail moves up by `count` elements: when the tail is shorter than
/// `count` the gap beyond the old end is filled with copies of `value` first,
/// and the elements from `where` to the old end are then overwritten with
/// `value`. `value` is copied to a local first, as it may point into the
/// vector.
// Typed from 00b3a0d0
pub fn cvec_vector_insert_n(
    e: &mut Engine,
    this: Ptr<StdVector>,
    _proxy: u32,
    position: u32,
    count: u32,
    value: Ptr,
) {
    let vector = this.addr();
    let first = e.mem.u32(vector + 0x0c);
    let capacity = if first == 0 {
        0
    } else {
        ((e.mem.u32(vector + 0x14).wrapping_sub(first)) as i32 / 0x18) as u32
    };
    if count == 0 {
        return;
    }
    // `max > 0 ? max : 1` takes the maximum: the constant is never 0.
    let size = element_count(e, vector, 0x18) as u32;
    if CVEC_MAX_COUNT.wrapping_sub(size) < count {
        typed_call!(
            FAMILY,
            0x00b0_fb80,
            super::run_00b0eca0::throw_vector_too_long(e)
        );
        return;
    }
    let needed = size.wrapping_add(count);
    if capacity < needed {
        let half = capacity >> 1;
        let mut new_capacity = if CVEC_MAX_COUNT.wrapping_sub(half) < capacity {
            0
        } else {
            capacity.wrapping_add(half)
        };
        if new_capacity < needed {
            new_capacity = needed;
        }
        let buffer = typed_call!(
            FAMILY,
            0x00b2_3aa0,
            super::frond_vectors::allocate_vectors(e, new_capacity, 0u32)
        );
        // The two byte arguments after the allocator of the helpers are
        // allocator tags that the callees do not read (the first is an
        // uninitialised stack byte in the exe).
        let first = e.mem.u32(vector + 0x0c);
        let head_end = typed_call!(
            FAMILY,
            0x00b3_b5a0,
            fn_00b3b5a0(e, first, position, buffer, vector + 8)
        );
        typed_call!(
            FAMILY,
            0x00b3_b5f0,
            cvec_uninit_fill_n(e, head_end, count, value, vector + 8, 0u32, 0u32)
        );
        let tail_start = head_end.wrapping_add(count.wrapping_mul(0x18));
        let last = e.mem.u32(vector + 0x10);
        typed_call!(
            FAMILY,
            0x00b3_b5a0,
            fn_00b3b5a0(e, position, last, tail_start, vector + 8)
        );
        let new_size = (element_count(e, vector, 0x18) as u32).wrapping_add(count);
        if e.mem.u32(vector + 0x0c) != 0 {
            let last = e.mem.u32(vector + 0x10);
            let mut element = e.mem.u32(vector + 0x0c);
            while element != last {
                e.call(TRIVIAL_DESTRUCTOR, &args![element]);
                element = element.wrapping_add(0x18);
            }
            let old_buffer = e.mem.u32(vector + 0x0c);
            e.call(OPERATOR_DELETE, &args![old_buffer]);
        }
        e.mem.set_u32(
            vector + 0x14,
            new_capacity.wrapping_mul(0x18).wrapping_add(buffer),
        );
        e.mem.set_u32(
            vector + 0x10,
            new_size.wrapping_mul(0x18).wrapping_add(buffer),
        );
        e.mem.set_u32(vector + 0x0c, buffer);
        return;
    }
    let last = e.mem.u32(vector + 0x10);
    let tail = (last.wrapping_sub(position) as i32 / 0x18) as u32;
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x248`, the cookie): 0x258
    // bytes. The copy of `value` is at +0x224 (`EBP-0x34`) when the tail is shorter than
    // `count`, else at +0x208 (`EBP-0x50`).
    e.with_stack(0x258, |e, frame| {
        let local = frame.addr() + if tail < count { 0x224 } else { 0x208 };
        copy_cvec(e, value.addr(), local);
        let span = count.wrapping_mul(0x18);
        if tail < count {
            typed_call!(
                FAMILY,
                0x00b3_b6f0,
                fn_00b3b6f0(e, position, last, position.wrapping_add(span), vector + 8)
            );
            let tail = (e.mem.u32(vector + 0x10).wrapping_sub(position) as i32 / 0x18) as u32;
            let missing = count.wrapping_sub(tail);
            let old_last = e.mem.u32(vector + 0x10);
            typed_call!(
                FAMILY,
                0x00b3_b5f0,
                cvec_uninit_fill_n(
                    e,
                    old_last,
                    missing,
                    Ptr::new(local),
                    vector + 8,
                    0u32,
                    0u32
                )
            );
            let grown = span.wrapping_add(e.mem.u32(vector + 0x10));
            e.mem.set_u32(vector + 0x10, grown);
            let end = e.mem.u32(vector + 0x10).wrapping_sub(span);
            let mut element = position;
            while element != end {
                copy_cvec(e, local, element);
                element = element.wrapping_add(0x18);
            }
        } else {
            let moved_from = last.wrapping_sub(span);
            let current_last = e.mem.u32(vector + 0x10);
            let new_last = typed_call!(
                FAMILY,
                0x00b3_b6f0,
                fn_00b3b6f0(e, moved_from, last, current_last, vector + 8)
            );
            e.mem.set_u32(vector + 0x10, new_last);
            typed_call!(
                FAMILY,
                0x00b1_6a10,
                super::branch_sort::copy_six_words_backward(e, position, moved_from, last)
            );
            let end = span.wrapping_add(position);
            let mut element = position;
            while element != end {
                copy_cvec(e, local, element);
                element = element.wrapping_add(0x18);
            }
        }
        e.call(TRIVIAL_DESTRUCTOR, &args![local]);
    });
}

/// The `CVec` range copy-construct (identified from the code): forwards
/// `first`, `last`, `dest` and the allocator to `_Uninit_copy` with the two
/// allocator tag bytes (the first an uninitialised stack byte in the exe, 0
/// here; the second 0). Returns what it returns, the end of the copy.
// Typed from 00b3b5a0
pub fn fn_00b3b5a0(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5a90,
        super::frond_leaf_geometry::copy_records(e, first, last, dest, allocator, 0u32, 0u32)
    )
}

/// The same range copy-construct as `00b3b5a0`, built from a deeper chain of
/// forwarding helpers (identified from the code): forwards `first`, `last`,
/// `dest` and the allocator to `_Uninit_copy` and returns its result.
// Typed from 00b3b6f0
pub fn fn_00b3b6f0(e: &mut Engine, first: u32, last: u32, dest: u32, allocator: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b2_5a90,
        super::frond_leaf_geometry::copy_records(e, first, last, dest, allocator, 0u32, 0u32)
    )
}

/// `std::_Uninit_fill_n` for `CVec` (identified from the code): copy-constructs
/// `count` copies of `*value` at `dest`, 0x18 bytes apart; a null destination
/// is skipped. The allocator and the two tag bytes are pushed by the callers
/// and not read.
// Typed from 00b3b5f0
pub fn cvec_uninit_fill_n(
    e: &mut Engine,
    dest: u32,
    count: u32,
    value: Ptr,
    _allocator: u32,
    _first_tag: u32,
    _second_tag: u32,
) {
    let mut dest = dest;
    let mut count = count;
    while count != 0 {
        if dest != 0 {
            copy_cvec(e, value.addr(), dest);
        }
        count = count.wrapping_sub(1);
        dest = dest.wrapping_add(0x18);
    }
}

/// The left link of tree node `node`.
fn node_left(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node)
}

/// The parent link of tree node `node`.
fn node_parent(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(4))
}

/// The right link of tree node `node`.
fn node_right(e: &Engine, node: u32) -> u32 {
    e.mem.u32(node.wrapping_add(8))
}

/// The colour byte of tree node `node`, sign-extended as the code reads it.
fn node_color(e: &Engine, node: u32) -> i32 {
    e.mem.u8(node.wrapping_add(0x2c)) as i8 as i32
}

/// Whether tree node `node` is the nil (head) node: the sign-extended
/// `_Isnil` byte is non-zero.
fn node_is_nil(e: &Engine, node: u32) -> bool {
    e.mem.u8(node.wrapping_add(0x2d)) as i8 != 0
}

/// The head node of the map at `map`.
fn map_head(e: &Engine, map: u32) -> u32 {
    e.mem.u32(map.wrapping_add(0x18))
}

/// The debug iterator check against a container proxy: the proxy must be
/// non-null and equal to `other`, or the invalid-parameter handler runs.
fn check_proxy(e: &mut Engine, proxy: u32, other: u32) {
    if proxy == 0 || proxy != other {
        e.call(INVALID_PARAMETER, &args![]);
    }
}

/// `string::compare(a, b) < 0`: the `SETL` of the result.
fn key_less(e: &mut Engine, a: u32, b: u32) -> bool {
    e.call(STRING_COMPARE, &args![a, b]).i32() < 0
}

/// Throws an exception built from a message: the text string, the
/// `runtime_error`-style constructor, the vtable stored over the object and
/// `_CxxThrowException`.
fn throw_with_text(e: &mut Engine, text: u32, vtable: u32, throw_info: u32) -> ! {
    e.with_stack(0x1c, |e, string| {
        typed_call!(
            forms::FAMILY,
            0x0044_a4c0,
            forms::debug_string::construct_from_text(e, string.addr(), text)
        );
        // A std::runtime_error is 0x28 bytes: the 0xc-byte std::exception (00ec78e0) and the
        // 0x1c-byte message string 0044a310 builds at +0xc.
        e.with_stack(0x28, |e, exception| {
            typed_call!(
                forms::FAMILY,
                0x0044_a310,
                forms::std_exceptions::logic_error_construct(e, exception.addr(), string.addr())
            );
            e.mem.set_u32(exception.addr(), vtable);
            e.call(CXX_THROW_EXCEPTION, &args![exception, throw_info]);
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}

/// The map iterator constructor (identified from the code; `iterator(node,
/// container)`): the node, and the container's proxy word (the container
/// must not be null). Returns `this`.
// Typed from 00b3b050
pub fn fn_00b3b050(e: &mut Engine, this: Ptr, node: u32, container: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + 4, node);
    if container == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(container);
    e.mem.set_u32(this.addr(), proxy);
    this
}

/// The map iterator's dereference (identified from the code): checks that
/// the iterator has a container and does not point at the head node, and
/// returns the address of the node's pair (node + 0xc).
// Typed from 00b3b090
pub fn fn_00b3b090(e: &mut Engine, this: Ptr) -> u32 {
    let iterator = this.addr();
    let proxy = e.mem.u32(iterator);
    if proxy == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let container = if e.mem.u32(iterator) != 0 {
        e.mem.u32(proxy)
    } else {
        0
    };
    let node = e.mem.u32(iterator + 4);
    if node == e.mem.u32(container.wrapping_add(0x18)) {
        e.call(INVALID_PARAMETER, &args![]);
    }
    node.wrapping_add(0xc)
}

/// The map iterator's `operator++` (identified from the code): the in-order
/// successor of the node. Incrementing the head node reports an invalid
/// parameter and leaves the iterator unchanged.
// Typed from 00b3b100
pub fn fn_00b3b100(e: &mut Engine, this: Ptr) {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let node = e.mem.u32(iterator + 4);
    if node_is_nil(e, node) {
        e.call(INVALID_PARAMETER, &args![]);
        return;
    }
    let right = node_right(e, node);
    if !node_is_nil(e, right) {
        let mut leftmost = right;
        while !node_is_nil(e, node_left(e, leftmost)) {
            leftmost = node_left(e, leftmost);
        }
        e.mem.set_u32(iterator + 4, leftmost);
    } else {
        loop {
            let current = e.mem.u32(iterator + 4);
            let parent = node_parent(e, current);
            if !node_is_nil(e, parent) && current == node_right(e, parent) {
                e.mem.set_u32(iterator + 4, parent);
            } else {
                e.mem.set_u32(iterator + 4, parent);
                break;
            }
        }
    }
}

/// The map iterator's `operator--` (identified from the code): the in-order
/// predecessor. From the head it moves to the rightmost node and reports an
/// invalid parameter if that node is nil.
// Typed from 00b3b440
pub fn fn_00b3b440(e: &mut Engine, this: Ptr) {
    let iterator = this.addr();
    if e.mem.u32(iterator) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let node = e.mem.u32(iterator + 4);
    if node_is_nil(e, node) {
        let rightmost = node_right(e, node);
        e.mem.set_u32(iterator + 4, rightmost);
        if node_is_nil(e, rightmost) {
            e.call(INVALID_PARAMETER, &args![]);
        }
        return;
    }
    let left = node_left(e, node);
    if !node_is_nil(e, left) {
        let mut rightmost = left;
        while !node_is_nil(e, node_right(e, rightmost)) {
            rightmost = node_right(e, rightmost);
        }
        e.mem.set_u32(iterator + 4, rightmost);
        return;
    }
    let parent = loop {
        let current = e.mem.u32(iterator + 4);
        let parent = node_parent(e, current);
        if !node_is_nil(e, parent) && current == node_left(e, parent) {
            e.mem.set_u32(iterator + 4, parent);
        } else {
            break parent;
        }
    };
    let current = e.mem.u32(iterator + 4);
    if node_is_nil(e, current) {
        e.call(INVALID_PARAMETER, &args![]);
    } else {
        e.mem.set_u32(iterator + 4, parent);
    }
}

/// The map's `lower_bound(key)` (identified from the code): walks down from
/// the root, going right while the node's key compares below `key` and
/// remembering the node (starting from the head node) where it goes left.
/// Returns the node, not an iterator.
// Typed from 00b3afe0
pub fn fn_00b3afe0(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    let head = map_head(e, this.addr());
    let mut node = node_parent(e, head);
    let mut result = head;
    while !node_is_nil(e, node) {
        if key_less(e, node.wrapping_add(0xc), key.addr()) {
            node = node_right(e, node);
        } else {
            result = node;
            node = node_left(e, node);
        }
    }
    result
}

/// The tree's left rotation about `node` (identified from the code): the
/// right child takes its place.
// Typed from 00b3b1d0
pub fn fn_00b3b1d0(e: &mut Engine, this: Ptr, node: u32) {
    let child = node_right(e, node);
    let inner = node_left(e, child);
    e.mem.set_u32(node.wrapping_add(8), inner);
    if !node_is_nil(e, node_left(e, child)) {
        let inner = node_left(e, child);
        e.mem.set_u32(inner.wrapping_add(4), node);
    }
    let parent = node_parent(e, node);
    e.mem.set_u32(child.wrapping_add(4), parent);
    let head = map_head(e, this.addr());
    if node == node_parent(e, head) {
        e.mem.set_u32(head.wrapping_add(4), child);
    } else {
        let parent = node_parent(e, node);
        if node == node_left(e, parent) {
            e.mem.set_u32(parent, child);
        } else {
            e.mem.set_u32(parent.wrapping_add(8), child);
        }
    }
    e.mem.set_u32(child, node);
    e.mem.set_u32(node.wrapping_add(4), child);
}

/// The tree's right rotation about `node` (identified from the code): the
/// left child takes its place.
// Typed from 00b3b280
pub fn fn_00b3b280(e: &mut Engine, this: Ptr, node: u32) {
    let child = node_left(e, node);
    let inner = node_right(e, child);
    e.mem.set_u32(node, inner);
    if !node_is_nil(e, node_right(e, child)) {
        let inner = node_right(e, child);
        e.mem.set_u32(inner.wrapping_add(4), node);
    }
    let parent = node_parent(e, node);
    e.mem.set_u32(child.wrapping_add(4), parent);
    let head = map_head(e, this.addr());
    if node == node_parent(e, head) {
        e.mem.set_u32(head.wrapping_add(4), child);
    } else {
        let parent = node_parent(e, node);
        if node == node_right(e, parent) {
            e.mem.set_u32(parent.wrapping_add(8), child);
        } else {
            e.mem.set_u32(parent, child);
        }
    }
    e.mem.set_u32(child.wrapping_add(8), node);
    e.mem.set_u32(node.wrapping_add(4), child);
}

/// The map's node allocator (identified from the code; `allocate(count,
/// hint)`, the hint unused): `operator new(count * 0x30)`. A count of 0
/// allocates 0 bytes; a count too large for the multiplication throws
/// `std::bad_alloc`.
// Typed from 00b3b540
pub fn fn_00b3b540(e: &mut Engine, count: u32, _hint: u32) -> u32 {
    if count > 0 && 0xffff_ffffu32 / count < 0x30 {
        // The bad_alloc is built from a pointer to a null `const char*`.
        e.with_stack(4, |e, message| {
            e.mem.set_u32(message.addr(), 0);
            e.with_stack(0xc, |e, exception| {
                e.call(BAD_ALLOC_CONSTRUCTOR, &args![exception, message]);
                e.mem.set_u32(exception.addr(), BAD_ALLOC_VTABLE);
                e.call(CXX_THROW_EXCEPTION, &args![exception, BAD_ALLOC_THROW_INFO]);
            });
        });
        unreachable!("__CxxThrowException does not return (00ec7894)")
    }
    // For a count of 0 the code sets the count to 0 and allocates 0 bytes.
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, count.wrapping_mul(0x30))
    )
    .addr()
}

/// The tree's `_Buynode(left, parent, right, value, color)` (identified from
/// the code): allocates one node; unless the allocation returned null, sets
/// its three links, copies the key string (an empty string assigned from the
/// pair's) and the mapped value, the colour byte and a clear nil flag.
/// Returns the allocation. ADR-0013 omits the catch at `00b3b400` that
/// frees the node and rethrows.
// Typed from 00b3b330
pub fn fn_00b3b330(
    e: &mut Engine,
    _this: Ptr,
    left: u32,
    parent: u32,
    right: u32,
    pair: Ptr,
    color: u32,
) -> u32 {
    let node = typed_call!(FAMILY, 0x00b3_b540, fn_00b3b540(e, 1u32, 0u32));
    if node != 0 {
        e.mem.set_u32(node, left);
        e.mem.set_u32(node.wrapping_add(4), parent);
        e.mem.set_u32(node.wrapping_add(8), right);
        let key = node.wrapping_add(0xc);
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, key, false, 0)
        );
        let npos = e.global::<u32>(STRING_NPOS);
        typed_call!(
            forms::FAMILY,
            0x0044_a580,
            forms::debug_string::assign_range(e, key, pair.addr(), 0, npos)
        );
        let mapped = e.mem.u32(pair.addr().wrapping_add(0x1c));
        e.mem.set_u32(key.wrapping_add(0x1c), mapped);
        e.mem
            .set_u8(node.wrapping_add(0x2c), color.to_le_bytes()[0]);
        e.mem.set_u8(node.wrapping_add(0x2d), 0);
    }
    node
}

/// The tree's `_Erase(node)` (identified from the code): erases the subtree
/// of `node` (recursing on the right links, looping on the left): every
/// node's key string is tidied and the node freed.
// Typed from 00b3a050
pub fn fn_00b3a050(e: &mut Engine, this: Ptr, node: u32) {
    let mut next = node;
    let mut current = node;
    while !node_is_nil(e, next) {
        let right = node_right(e, next);
        typed_call!(FAMILY, 0x00b3_a050, fn_00b3a050(e, this, right));
        next = node_left(e, next);
        typed_call!(
            forms::FAMILY,
            0x0044_a730,
            forms::debug_string::tidy(e, current.wrapping_add(0xc), true, 0)
        );
        e.call(OPERATOR_DELETE, &args![current]);
        current = next;
    }
}

/// The tree's node allocator for the head node (identified from the code;
/// `this` is the allocator inside the map): `allocate(count, 0)`.
// Typed from 00b3b9d0
pub fn fn_00b3b9d0(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    typed_call!(FAMILY, 0x00b3_b540, fn_00b3b540(e, count, 0u32))
}

/// The tree's `_Buyheadnode` (identified from the code): allocates the head
/// node through the allocator at map + 0xc, clears its three links (each only
/// when the address is non-null), and sets the colour byte 1 and the nil flag
/// 0. Returns the node.
// Typed from 00b3b880
pub fn fn_00b3b880(e: &mut Engine, this: Ptr) -> u32 {
    let node = typed_call!(
        FAMILY,
        0x00b3_b9d0,
        fn_00b3b9d0(e, Ptr::new(this.addr() + 0xc), 1u32)
    );
    if node != 0 {
        e.mem.set_u32(node, 0);
    }
    if node.wrapping_add(4) != 0 {
        e.mem.set_u32(node.wrapping_add(4), 0);
    }
    if node.wrapping_add(8) != 0 {
        e.mem.set_u32(node.wrapping_add(8), 0);
    }
    e.mem.set_u8(node.wrapping_add(0x2c), NODE_BLACK);
    e.mem.set_u8(node.wrapping_add(0x2d), 0);
    node
}

/// The tree's `_Init` (identified from the code): builds the head node, marks
/// it nil, points its parent, left and right links at itself and sets the
/// size to 0.
// Typed from 00b3b810
pub fn fn_00b3b810(e: &mut Engine, this: Ptr) {
    let map = this.addr();
    let head = typed_call!(FAMILY, 0x00b3_b880, fn_00b3b880(e, this));
    e.mem.set_u32(map + 0x18, head);
    let head = e.mem.u32(map + 0x18);
    e.mem.set_u8(head.wrapping_add(0x2d), 1);
    let head = e.mem.u32(map + 0x18);
    let own = e.mem.u32(map + 0x18);
    e.mem.set_u32(head.wrapping_add(4), own);
    let head = e.mem.u32(map + 0x18);
    let own = e.mem.u32(map + 0x18);
    e.mem.set_u32(head, own);
    let head = e.mem.u32(map + 0x18);
    let own = e.mem.u32(map + 0x18);
    e.mem.set_u32(head.wrapping_add(8), own);
    e.mem.set_u32(map + 0x1c, 0);
}

/// Builds the map's container proxy (identified from the code): a heap block
/// whose first word points back at the map (a null allocation stays null),
/// stored in the map's first word. The comparator byte and the allocator
/// pointer are not read. Returns `this`.
// Typed from 00b3b9f0
pub fn fn_00b3b9f0(e: &mut Engine, this: Ptr, _comparator: u32, _allocator: u32) -> Ptr {
    let block = e.call(PROXY_ALLOCATE, &args![1u32, 0u32]).u32();
    let proxy = if block != 0 {
        e.mem.set_u32(block, this.addr());
        block
    } else {
        0
    };
    e.mem.set_u32(this.addr(), proxy);
    this
}

/// The map constructor taking a comparator (identified from the code): reads
/// the comparator's byte, builds the container proxy and initialises the
/// tree. The second argument is not read. Returns `this`.
// Typed from 00b3b770
pub fn fn_00b3b770(e: &mut Engine, this: Ptr, comparator: Ptr, _allocator: u32) -> Ptr {
    let byte = e.mem.u8(comparator.addr()) as u32;
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x3c`, the cookie): 0x4c bytes.
    // The allocator goes by value in a slot made by `PUSH ECX` while `ECX` holds the address
    // of the byte at +0x1e (`EBP-0x2e`, 00b3b79e), so that address is the word pushed.
    e.with_stack(0x4c, |e, frame| {
        let allocator = frame.addr() + 0x1e;
        typed_call!(FAMILY, 0x00b3_b9f0, fn_00b3b9f0(e, this, byte, allocator));
        typed_call!(FAMILY, 0x00b3_b810, fn_00b3b810(e, this));
    });
    this
}

/// The map's `_Tidy` (identified from the code): erases every node (the range
/// from the first node to the head), frees the head node and clears the head
/// pointer and the size.
// Typed from 00b3ba90
pub fn fn_00b3ba90(e: &mut Engine, this: Ptr) {
    let map = this.addr();
    let head = map_head(e, map);
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let end_proxy = e.mem.u32(map);
    let begin = node_left(e, map_head(e, map));
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let begin_proxy = e.mem.u32(map);
    // The exe's frame (`SUB ESP,0x8c` under `EBP`): the erase result at +0x64 (`EBP-0x28`).
    e.with_stack(0x8c, |e, frame| {
        let out = frame.addr() + 0x64;
        typed_call!(
            FAMILY,
            0x00b3_bb90,
            fn_00b3bb90(e, this, Ptr::new(out), begin_proxy, begin, end_proxy, head)
        );
    });
    let head = map_head(e, map);
    e.call(OPERATOR_DELETE, &args![head]);
    e.mem.set_u32(map + 0x18, 0);
    e.mem.set_u32(map + 0x1c, 0);
}

/// Sets the colour byte of tree node `node`.
fn set_node_color(e: &mut Engine, node: u32, color: u8) {
    e.mem.set_u8(node.wrapping_add(0x2c), color);
}

/// The tree's `_Insert` call: writes the iterator of the new node to `out`
/// and returns the address the callee returns.
fn insert_node(e: &mut Engine, map: u32, out: u32, left: u32, parent: u32, pair: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00b3_ac00,
        fn_00b3ac00(
            e,
            Ptr::new(map),
            Ptr::new(out),
            left,
            parent,
            Ptr::new(pair)
        )
    )
    .addr()
}

/// The tree's `_Insert(left_flag, where, value)` (identified from the code):
/// adds one node as the left (`left_flag` byte set) or right child of
/// `where` and rebalances the red-black tree. A map already at its maximum
/// size throws a `length_error`. The first node becomes the root and the
/// leftmost and rightmost links; a new leftmost or rightmost child updates the
/// head's links. A red parent is repaired with the usual recolouring or one
/// or two rotations, and the root is made black. Writes the iterator of the
/// new node (the map's proxy, the node) to `out`, and returns `out`.
// Typed from 00b3ac00
pub fn fn_00b3ac00(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    left_flag: u32,
    place: u32,
    pair: Ptr,
) -> Ptr {
    let map = this.addr();
    // `max > 0 ? max : 1`: the constant is never 0.
    let limit = MAP_MAX_COUNT.wrapping_sub(1);
    if limit <= e.mem.u32(map + 0x1c) {
        throw_with_text(
            e,
            MAP_TOO_LONG_TEXT,
            MAP_TOO_LONG_VTABLE,
            MAP_TOO_LONG_THROW_INFO,
        );
    }
    let head = map_head(e, map);
    let node = typed_call!(
        FAMILY,
        0x00b3_b330,
        fn_00b3b330(e, this, head, place, head, pair, 0u32)
    );
    let size = e.mem.u32(map + 0x1c).wrapping_add(1);
    e.mem.set_u32(map + 0x1c, size);
    let head = map_head(e, map);
    if place == head {
        e.mem.set_u32(head.wrapping_add(4), node);
        let head = map_head(e, map);
        e.mem.set_u32(head, node);
        let head = map_head(e, map);
        e.mem.set_u32(head.wrapping_add(8), node);
    } else if left_flag & 0xff != 0 {
        e.mem.set_u32(place, node);
        let head = map_head(e, map);
        if place == node_left(e, head) {
            e.mem.set_u32(head, node);
        }
    } else {
        e.mem.set_u32(place.wrapping_add(8), node);
        let head = map_head(e, map);
        if place == node_right(e, head) {
            e.mem.set_u32(head.wrapping_add(8), node);
        }
    }
    let mut x = node;
    while node_color(e, node_parent(e, x)) == 0 {
        let parent = node_parent(e, x);
        let grand = node_parent(e, parent);
        if parent == node_left(e, grand) {
            let uncle = node_right(e, grand);
            if node_color(e, uncle) == 0 {
                set_node_color(e, parent, NODE_BLACK);
                set_node_color(e, uncle, NODE_BLACK);
                set_node_color(e, grand, NODE_RED);
                x = grand;
            } else {
                if x == node_right(e, parent) {
                    x = parent;
                    typed_call!(FAMILY, 0x00b3_b1d0, fn_00b3b1d0(e, this, x));
                }
                let parent = node_parent(e, x);
                set_node_color(e, parent, NODE_BLACK);
                let grand = node_parent(e, parent);
                set_node_color(e, grand, NODE_RED);
                typed_call!(FAMILY, 0x00b3_b280, fn_00b3b280(e, this, grand));
            }
        } else {
            let uncle = node_left(e, grand);
            if node_color(e, uncle) == 0 {
                set_node_color(e, parent, NODE_BLACK);
                set_node_color(e, uncle, NODE_BLACK);
                set_node_color(e, grand, NODE_RED);
                x = grand;
            } else {
                if x == node_left(e, parent) {
                    x = parent;
                    typed_call!(FAMILY, 0x00b3_b280, fn_00b3b280(e, this, x));
                }
                let parent = node_parent(e, x);
                set_node_color(e, parent, NODE_BLACK);
                let grand = node_parent(e, parent);
                set_node_color(e, grand, NODE_RED);
                typed_call!(FAMILY, 0x00b3_b1d0, fn_00b3b1d0(e, this, grand));
            }
        }
    }
    let head = map_head(e, map);
    let root = node_parent(e, head);
    set_node_color(e, root, NODE_BLACK);
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, node);
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(map);
    e.mem.set_u32(out.addr(), proxy);
    out
}

/// The unique insert's iterator at +0xa4, the begin iterator at +0x90, and the two
/// insertion results at +0x84 and +0x78.
fn insert_unique_in_frame(e: &mut Engine, this: Ptr, out: Ptr, pair: Ptr, frame: u32) -> Ptr {
    let map = this.addr();
    let head = map_head(e, map);
    let mut x = node_parent(e, head);
    let mut y = head;
    let mut left = true;
    while !node_is_nil(e, x) {
        y = x;
        left = key_less(e, pair.addr(), x.wrapping_add(0xc));
        x = if left {
            node_left(e, x)
        } else {
            node_right(e, x)
        };
    }
    let j = frame + 0xa4;
    typed_call!(
        FAMILY,
        0x00b3_b050,
        fn_00b3b050(e, Ptr::new(j), y, this.addr())
    );
    if left {
        let begin = frame + 0x90;
        let first = node_left(e, map_head(e, map));
        typed_call!(
            FAMILY,
            0x00b3_b050,
            fn_00b3b050(e, Ptr::new(begin), first, this.addr())
        );
        let j_proxy = e.mem.u32(j);
        let begin_proxy = e.mem.u32(begin);
        check_proxy(e, j_proxy, begin_proxy);
        if e.mem.u32(j + 4) == e.mem.u32(begin + 4) {
            let inserted = insert_node(e, map, frame + 0x84, 1, y, pair.addr());
            let proxy = e.mem.u32(inserted);
            let node = e.mem.u32(inserted + 4);
            e.mem.set_u32(out.addr(), proxy);
            e.mem.set_u32(out.addr() + 4, node);
            e.mem.set_u8(out.addr() + 8, 1);
            return out;
        }
        typed_call!(FAMILY, 0x00b3_b440, fn_00b3b440(e, Ptr::new(j)));
    }
    let previous = e.mem.u32(j + 4);
    if key_less(e, previous.wrapping_add(0xc), pair.addr()) {
        let inserted = insert_node(e, map, frame + 0x78, left as u32, y, pair.addr());
        let proxy = e.mem.u32(inserted);
        let node = e.mem.u32(inserted + 4);
        e.mem.set_u32(out.addr(), proxy);
        e.mem.set_u32(out.addr() + 4, node);
        e.mem.set_u8(out.addr() + 8, 1);
        return out;
    }
    let proxy = e.mem.u32(j);
    let node = e.mem.u32(j + 4);
    e.mem.set_u32(out.addr(), proxy);
    e.mem.set_u32(out.addr() + 4, node);
    e.mem.set_u8(out.addr() + 8, 0);
    out
}

/// The tree's unique `insert(value)` (identified from the code): finds the
/// leaf where the key belongs (left while the key compares below the node's
/// key) and writes a `pair<iterator, bool>` to `out` (the iterator's two
/// words, then the byte). When the leaf is on the left side and is the first
/// node, or when the node before the insertion point has a key below the new
/// key, the new node is inserted (`_Insert`) and the flag is 1; otherwise the
/// existing node with an equal key is returned with the flag 0. Returns `out`.
// Typed from 00b3a9b0
pub fn fn_00b3a9b0(e: &mut Engine, this: Ptr, out: Ptr, pair: Ptr) -> Ptr {
    e.with_stack(0xb8, |e, frame| {
        insert_unique_in_frame(e, this, out, pair, frame.addr())
    })
}

/// The iterator locals of the hint insert in `00b398c0`'s frame: the hint (the argument
/// itself), the begin and end iterators, the iterator stepped back or forward, and the end
/// iterator compared with the step forward.
#[derive(Clone, Copy)]
struct HintSlots {
    hint: u32,
    begin: u32,
    end: u32,
    step: u32,
    last: u32,
}

/// The hint insert's body for unique keys, the block the exe runs: tries the
/// cheap cases around the hint (before the first node, after the last node,
/// between the hint and its neighbour) and returns whether one inserted the
/// node (the result is in `out`); false falls to the plain insert.
fn hint_insert_unique(
    e: &mut Engine,
    this: u32,
    out: u32,
    hint_proxy: u32,
    hint_node: u32,
    pair: u32,
    slots: HintSlots,
) -> bool {
    let hint = slots.hint;
    e.mem.set_u32(hint, hint_proxy);
    e.mem.set_u32(hint + 4, hint_node);
    let begin = slots.begin;
    let first = node_left(e, map_head(e, this));
    typed_call!(
        FAMILY,
        0x00b3_b050,
        fn_00b3b050(e, Ptr::new(begin), first, this)
    );
    if typed_call!(
        FAMILY,
        0x00b2_ac30,
        super::tree_setup::iterators_equal(
            e,
            Ptr::new(OneWord::one_word(hint)),
            Ptr::new(OneWord::one_word(begin))
        )
    ) {
        if key_less(e, pair, hint_node.wrapping_add(0xc)) {
            insert_node(e, this, out, 1, hint_node, pair);
            return true;
        }
        return false;
    }
    let end = slots.end;
    let head = map_head(e, this);
    typed_call!(
        FAMILY,
        0x00b3_b050,
        fn_00b3b050(e, Ptr::new(end), head, this)
    );
    if typed_call!(
        FAMILY,
        0x00b2_ac30,
        super::tree_setup::iterators_equal(
            e,
            Ptr::new(OneWord::one_word(hint)),
            Ptr::new(OneWord::one_word(end))
        )
    ) {
        let rightmost = node_right(e, map_head(e, this));
        if key_less(e, rightmost.wrapping_add(0xc), pair) {
            let rightmost = node_right(e, map_head(e, this));
            insert_node(e, this, out, 0, rightmost, pair);
            return true;
        }
        return false;
    }
    if key_less(e, pair, hint_node.wrapping_add(0xc)) {
        let previous = slots.step;
        e.mem.set_u32(previous, hint_proxy);
        e.mem.set_u32(previous + 4, hint_node);
        typed_call!(FAMILY, 0x00b3_b440, fn_00b3b440(e, Ptr::new(previous)));
        let previous_node = e.mem.u32(previous + 4);
        if key_less(e, previous_node.wrapping_add(0xc), pair) {
            if node_is_nil(e, node_right(e, previous_node)) {
                insert_node(e, this, out, 0, previous_node, pair);
            } else {
                insert_node(e, this, out, 1, hint_node, pair);
            }
            return true;
        }
    }
    if key_less(e, hint_node.wrapping_add(0xc), pair) {
        let next = slots.step;
        e.mem.set_u32(next, hint_proxy);
        e.mem.set_u32(next + 4, hint_node);
        let end = slots.last;
        let head = map_head(e, this);
        typed_call!(
            FAMILY,
            0x00b3_b050,
            fn_00b3b050(e, Ptr::new(end), head, this)
        );
        typed_call!(FAMILY, 0x00b3_b100, fn_00b3b100(e, Ptr::new(next)));
        let next_node = e.mem.u32(next + 4);
        if typed_call!(
            FAMILY,
            0x00b2_ac30,
            super::tree_setup::iterators_equal(
                e,
                Ptr::new(OneWord::one_word(next)),
                Ptr::new(OneWord::one_word(end))
            )
        ) || key_less(e, pair, next_node.wrapping_add(0xc))
        {
            if node_is_nil(e, node_right(e, hint_node)) {
                insert_node(e, this, out, 0, hint_node, pair);
            } else {
                insert_node(e, this, out, 1, next_node, pair);
            }
            return true;
        }
    }
    false
}

/// The tree's `insert(hint, value)` (identified from the code): into an empty
/// tree the node becomes the root (`_Insert` left of the head). Otherwise the
/// hint is tried: the key before the first node goes left of it; the key
/// after the last node goes right of it; a key between the hint and the node
/// before or after it goes beside the hint (left or right child, depending on
/// whether the neighbour has a free right child); anything else falls to the
/// plain insert. Writes the new iterator to `out` and returns `out`.
// Typed from 00b398c0
pub fn fn_00b398c0(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    hint_proxy: u32,
    hint_node: u32,
    pair: Ptr,
) -> Ptr {
    let map = this.addr();
    if e.mem.u32(map + 0x1c) == 0 {
        let head = map_head(e, map);
        insert_node(e, map, out.addr(), 1, head, pair.addr());
        return out;
    }
    // The exe's frame (`SUB ESP,0x1c0` under `EBP`): 0x1c0 bytes, then the saved `EBP`, the
    // return address and the arguments (`out` +0x1c8, the hint +0x1cc, `pair` +0x1d4). The
    // unique path's iterators: begin +0x198 (`EBP-0x28`), end +0x190 (`EBP-0x30`), the step
    // +0x1b8 (`EBP-8`), the end compared with it +0x188 (`EBP-0x38`). The plain insert's result is at +0x17c (`EBP-0x44`).
    e.with_stack(0x1d8, |e, frame| {
        let frame = frame.addr();
        let slots = HintSlots {
            hint: frame + 0x1cc,
            begin: frame + 0x198,
            end: frame + 0x190,
            step: frame + 0x1b8,
            last: frame + 0x188,
        };
        let inserted = hint_insert_unique(
            e,
            map,
            out.addr(),
            hint_proxy,
            hint_node,
            pair.addr(),
            slots,
        );
        if !inserted {
            let plain = frame + 0x17c;
            let result = typed_call!(
                FAMILY,
                0x00b3_a9b0,
                fn_00b3a9b0(e, this, Ptr::new(plain), pair)
            )
            .addr();
            let proxy = e.mem.u32(result);
            let node = e.mem.u32(result + 4);
            e.mem.set_u32(out.addr(), proxy);
            e.mem.set_u32(out.addr() + 4, node);
        }
    });
    out
}

/// The tree's `erase(first, last)` (identified from the code; iterators are
/// passed as their two words): erasing the whole range, from the first node to
/// the head, clears the map and returns the first node. Otherwise each node in
/// the range is erased in turn, advancing the iterator first. Writes the
/// iterator of the node after the range (the map's proxy, the node) to `out`
/// and returns `out`.
// Typed from 00b3bb90
pub fn fn_00b3bb90(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    first_proxy: u32,
    first_node: u32,
    last_proxy: u32,
    last_node: u32,
) -> Ptr {
    let map = this.addr();
    let head = map_head(e, map);
    let begin = node_left(e, head);
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let own_proxy = e.mem.u32(map);
    if first_proxy == 0 || first_proxy != own_proxy {
        e.call(INVALID_PARAMETER, &args![]);
    }
    if first_node == begin {
        let head = map_head(e, map);
        if map == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let own_proxy = e.mem.u32(map);
        if last_proxy == 0 || last_proxy != own_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        if last_node == head {
            typed_call!(FAMILY, 0x00b3_9400, fn_00b39400(e, this));
            let head = map_head(e, map);
            let leftmost = node_left(e, head);
            e.mem.set_u32(out.addr(), 0);
            e.mem.set_u32(out.addr() + 4, leftmost);
            if map == 0 {
                e.call(INVALID_PARAMETER, &args![]);
            }
            let proxy = e.mem.u32(map);
            e.mem.set_u32(out.addr(), proxy);
            return out;
        }
    }
    // The exe's frame (`SUB ESP,0x5c` under `EBP`): 0x5c bytes, then the saved `EBP`, the
    // return address and the arguments (`out` +0x64, `first` +0x68, `last` +0x70). The cursor
    // is the `first` argument itself (`EBP+0xc`, 00b3bd05); the erase result is at +0x3c
    // (`EBP-0x20`).
    let node = e.with_stack(0x78, |e, frame| {
        let frame = frame.addr();
        let cursor = frame + 0x68;
        e.mem.set_u32(cursor, first_proxy);
        e.mem.set_u32(cursor + 4, first_node);
        if first_proxy == 0 || first_proxy != last_proxy {
            e.call(INVALID_PARAMETER, &args![]);
        }
        while e.mem.u32(cursor + 4) != last_node {
            let saved_proxy = e.mem.u32(cursor);
            let saved_node = e.mem.u32(cursor + 4);
            typed_call!(FAMILY, 0x00b3_b100, fn_00b3b100(e, Ptr::new(cursor)));
            let erased = frame + 0x3c;
            typed_call!(
                FAMILY,
                0x00b3_bd80,
                fn_00b3bd80(e, this, Ptr::new(erased), saved_proxy, saved_node)
            );
            if e.mem.u32(cursor) == 0 || e.mem.u32(cursor) != last_proxy {
                e.call(INVALID_PARAMETER, &args![]);
            }
        }
        e.mem.u32(cursor + 4)
    });
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, node);
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(map);
    e.mem.set_u32(out.addr(), proxy);
    out
}

/// The tree's `erase(iterator)` (identified from the code; the iterator is
/// passed as its two words): erasing the head node throws; otherwise the node
/// is unlinked as in the standard red-black deletion (a node with two
/// children is replaced by its in-order successor), the leftmost and
/// rightmost links of the head are updated, a black node's removal is
/// repaired by recolouring and rotations, the key string is tidied, the node
/// freed and the size reduced. Writes the iterator of the next node (the
/// map's proxy, the successor) to `out` and returns `out`.
// Typed from 00b3bd80
pub fn fn_00b3bd80(e: &mut Engine, this: Ptr, out: Ptr, iterator_proxy: u32, node: u32) -> Ptr {
    let map = this.addr();
    if node_is_nil(e, node) {
        throw_with_text(
            e,
            MAP_ITERATOR_TEXT,
            MAP_ITERATOR_VTABLE,
            MAP_ITERATOR_THROW_INFO,
        );
    }
    let erased = node;
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0xfc`, the cookie): 0x10c bytes,
    // then the saved `EBP`, the return address and the arguments; the iterator stepped is the
    // argument itself (`EBP+0xc`, +0x118, 00b3be0d).
    let successor = e.with_stack(0x120, |e, frame| {
        let cursor = frame.addr() + 0x118;
        e.mem.set_u32(cursor, iterator_proxy);
        e.mem.set_u32(cursor + 4, node);
        typed_call!(FAMILY, 0x00b3_b100, fn_00b3b100(e, Ptr::new(cursor)));
        e.mem.u32(cursor + 4)
    });
    let (y, x) = if node_is_nil(e, node_left(e, erased)) {
        (erased, node_right(e, erased))
    } else if node_is_nil(e, node_right(e, erased)) {
        (erased, node_left(e, erased))
    } else {
        (successor, node_right(e, successor))
    };
    let mut parent = node_parent(e, erased);
    if y == erased {
        if !node_is_nil(e, x) {
            e.mem.set_u32(x.wrapping_add(4), parent);
        }
        let head = map_head(e, map);
        if node_parent(e, head) == erased {
            e.mem.set_u32(head.wrapping_add(4), x);
        } else if node_left(e, parent) == erased {
            e.mem.set_u32(parent, x);
        } else {
            e.mem.set_u32(parent.wrapping_add(8), x);
        }
        let head = map_head(e, map);
        if node_left(e, head) == erased {
            let leftmost = if node_is_nil(e, x) {
                parent
            } else {
                let mut walk = x;
                while !node_is_nil(e, node_left(e, walk)) {
                    walk = node_left(e, walk);
                }
                walk
            };
            let head = map_head(e, map);
            e.mem.set_u32(head, leftmost);
        }
        let head = map_head(e, map);
        if node_right(e, head) == erased {
            let rightmost = if node_is_nil(e, x) {
                parent
            } else {
                let mut walk = x;
                while !node_is_nil(e, node_right(e, walk)) {
                    walk = node_right(e, walk);
                }
                walk
            };
            let head = map_head(e, map);
            e.mem.set_u32(head.wrapping_add(8), rightmost);
        }
    } else {
        let left = node_left(e, erased);
        e.mem.set_u32(left.wrapping_add(4), y);
        e.mem.set_u32(y, left);
        if y == node_right(e, erased) {
            parent = y;
        } else {
            parent = node_parent(e, y);
            if !node_is_nil(e, x) {
                e.mem.set_u32(x.wrapping_add(4), parent);
            }
            e.mem.set_u32(parent, x);
            let right = node_right(e, erased);
            e.mem.set_u32(y.wrapping_add(8), right);
            e.mem.set_u32(right.wrapping_add(4), y);
        }
        let head = map_head(e, map);
        if node_parent(e, head) == erased {
            e.mem.set_u32(head.wrapping_add(4), y);
        } else {
            let above = node_parent(e, erased);
            if node_left(e, above) == erased {
                e.mem.set_u32(above, y);
            } else {
                e.mem.set_u32(above.wrapping_add(8), y);
            }
        }
        let above = node_parent(e, erased);
        e.mem.set_u32(y.wrapping_add(4), above);
        // std::swap of the two colour bytes (the addresses always differ).
        let y_color = e.mem.u8(y.wrapping_add(0x2c));
        let erased_color = e.mem.u8(erased.wrapping_add(0x2c));
        e.mem.set_u8(y.wrapping_add(0x2c), erased_color);
        e.mem.set_u8(erased.wrapping_add(0x2c), y_color);
    }
    let mut x = x;
    if node_color(e, erased) == i32::from(NODE_BLACK) {
        let mut first_pass = true;
        loop {
            if !first_pass {
                parent = node_parent(e, x);
            }
            first_pass = false;
            let head = map_head(e, map);
            if x == node_parent(e, head) || node_color(e, x) != i32::from(NODE_BLACK) {
                break;
            }
            if x == node_left(e, parent) {
                let mut sibling = node_right(e, parent);
                if node_color(e, sibling) == i32::from(NODE_RED) {
                    set_node_color(e, sibling, NODE_BLACK);
                    set_node_color(e, parent, NODE_RED);
                    typed_call!(FAMILY, 0x00b3_b1d0, fn_00b3b1d0(e, this, parent));
                    sibling = node_right(e, parent);
                }
                if node_is_nil(e, sibling) {
                    x = parent;
                } else if node_color(e, node_left(e, sibling)) == i32::from(NODE_BLACK)
                    && node_color(e, node_right(e, sibling)) == i32::from(NODE_BLACK)
                {
                    set_node_color(e, sibling, NODE_RED);
                    x = parent;
                } else {
                    if node_color(e, node_right(e, sibling)) == i32::from(NODE_BLACK) {
                        let inner = node_left(e, sibling);
                        set_node_color(e, inner, NODE_BLACK);
                        set_node_color(e, sibling, NODE_RED);
                        typed_call!(FAMILY, 0x00b3_b280, fn_00b3b280(e, this, sibling));
                        sibling = node_right(e, parent);
                    }
                    let parent_color = e.mem.u8(parent.wrapping_add(0x2c));
                    set_node_color(e, sibling, parent_color);
                    set_node_color(e, parent, NODE_BLACK);
                    let outer = node_right(e, sibling);
                    set_node_color(e, outer, NODE_BLACK);
                    typed_call!(FAMILY, 0x00b3_b1d0, fn_00b3b1d0(e, this, parent));
                    break;
                }
            } else {
                let mut sibling = node_left(e, parent);
                if node_color(e, sibling) == i32::from(NODE_RED) {
                    set_node_color(e, sibling, NODE_BLACK);
                    set_node_color(e, parent, NODE_RED);
                    typed_call!(FAMILY, 0x00b3_b280, fn_00b3b280(e, this, parent));
                    sibling = node_left(e, parent);
                }
                if node_is_nil(e, sibling) {
                    x = parent;
                } else if node_color(e, node_right(e, sibling)) == i32::from(NODE_BLACK)
                    && node_color(e, node_left(e, sibling)) == i32::from(NODE_BLACK)
                {
                    set_node_color(e, sibling, NODE_RED);
                    x = parent;
                } else {
                    if node_color(e, node_left(e, sibling)) == i32::from(NODE_BLACK) {
                        let inner = node_right(e, sibling);
                        set_node_color(e, inner, NODE_BLACK);
                        set_node_color(e, sibling, NODE_RED);
                        typed_call!(FAMILY, 0x00b3_b1d0, fn_00b3b1d0(e, this, sibling));
                        sibling = node_left(e, parent);
                    }
                    let parent_color = e.mem.u8(parent.wrapping_add(0x2c));
                    set_node_color(e, sibling, parent_color);
                    set_node_color(e, parent, NODE_BLACK);
                    let outer = node_left(e, sibling);
                    set_node_color(e, outer, NODE_BLACK);
                    typed_call!(FAMILY, 0x00b3_b280, fn_00b3b280(e, this, parent));
                    break;
                }
            }
        }
        set_node_color(e, x, NODE_BLACK);
    }
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, erased.wrapping_add(0xc), true, 0)
    );
    e.call(OPERATOR_DELETE, &args![erased]);
    if e.mem.u32(map + 0x1c) > 0 {
        let size = e.mem.u32(map + 0x1c).wrapping_sub(1);
        e.mem.set_u32(map + 0x1c, size);
    }
    e.mem.set_u32(out.addr(), 0);
    e.mem.set_u32(out.addr() + 4, successor);
    if map == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    let proxy = e.mem.u32(map);
    e.mem.set_u32(out.addr(), proxy);
    out
}

/// The map's `operator[](key)` (identified from the code): `lower_bound`,
/// with the iterator checked against the map's own proxy. When the node is the
/// head or the key compares below its key, a pair (the key, a null mapped
/// pointer) is inserted with the node as the hint and the new iterator
/// replaces it. Returns the address of the mapped pointer (node pair + 0x1c).
// Typed from 00b39210
pub fn fn_00b39210(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    let map = this.addr();
    let node = typed_call!(FAMILY, 0x00b3_afe0, fn_00b3afe0(e, this, key));
    // The exe's frame (`EBP` frame, exception record, `SUB ESP,0x7c`, the cookie): 0x8c bytes,
    // the iterator at +0x78 (`EBP-0x14`), the key pair at +0x50 (`EBP-0x3c`) and the insert
    // result at +0x3c (`EBP-0x50`).
    e.with_stack(0x8c, |e, frame| {
        let frame = frame.addr();
        let iterator = frame + 0x78;
        e.mem.set_u32(iterator, 0);
        e.mem.set_u32(iterator + 4, node);
        let head = map_head(e, map);
        if map == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let proxy = e.mem.u32(map);
        e.mem.set_u32(iterator, proxy);
        if map == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        let end_proxy = e.mem.u32(map);
        check_proxy(e, proxy, end_proxy);
        if node == head || key_less(e, key.addr(), node.wrapping_add(0xc)) {
            let pair = frame + 0x50;
            e.mem.set_u32(pair + 0x1c, 0);
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, pair, false, 0)
            );
            let npos = e.global::<u32>(STRING_NPOS);
            typed_call!(
                forms::FAMILY,
                0x0044_a580,
                forms::debug_string::assign_range(e, pair, key.addr(), 0, npos)
            );
            e.mem.set_u32(pair + 0x1c, 0);
            let hint_proxy = e.mem.u32(iterator);
            let hint_node = e.mem.u32(iterator + 4);
            let out = frame + 0x3c;
            let result = typed_call!(
                FAMILY,
                0x00b3_98c0,
                fn_00b398c0(
                    e,
                    this,
                    Ptr::new(out),
                    hint_proxy,
                    hint_node,
                    Ptr::new(pair)
                )
            )
            .addr();
            let new_proxy = e.mem.u32(result);
            let new_node = e.mem.u32(result + 4);
            e.mem.set_u32(iterator, new_proxy);
            e.mem.set_u32(iterator + 4, new_node);
            typed_call!(
                forms::FAMILY,
                0x0044_a730,
                forms::debug_string::tidy(e, pair, true, 0)
            );
        }
        let value = typed_call!(FAMILY, 0x00b3_b090, fn_00b3b090(e, Ptr::new(iterator)));
        value.wrapping_add(0x1c)
    })
}
