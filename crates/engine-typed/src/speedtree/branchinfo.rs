//! Branch-level parameters: default values, owned spline curves, setters and tagged file parsing.

use super::{spline, tree_file, FAMILY};
use engine_core::abi::OneWord;
use engine_core::ptr::{Field, Ptr};
use engine_core::typed_call;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

use super::branch::OPERATOR_DELETE;
const CXX_THROW_EXCEPTION: u32 = 0x00ec_7894;
const DEFAULT_THIRTY_PERCENT: u32 = 0x0101_7870;
const DEFAULT_RADIAL_INFLUENCE: u32 = 0x0101_8f5c;
const DEFAULT_RADIAL_INFLUENCE_VARIANCE: u32 = 0x0101_7b78;
const DEFAULT_HALF: u32 = 0x0101_6248;
const DEFAULT_QUARTER: u32 = 0x0101_622c;
const DEFAULT_TENTH: u32 = 0x0101_e2bc;

const MESSAGE_MALFORMED_BRANCH: u32 = 0x010a_54cc;
const MESSAGE_MALFORMED_GENERAL: u32 = 0x010a_54a4;
const PARSE_THROW_INFO: u32 = 0x0117_0384;

crate::image! {
    /// `SIdvBranchInfo` (Xbox PDB), 0x74 bytes; the PC layout is the same.
    pub struct SIdvBranchInfo / SIdvBranchInfoImage: 0x74 {
        0x0 m_nCrossSectionSegments: i32,
        0x4 m_nSegments: i32,
        0x8 m_fFirstBranch: f32,
        0xc m_fLastBranch: f32,
        0x10 m_fFrequency: f32,
        0x14 m_fSTile: f32,
        0x18 m_fTTile: f32,
        0x1c m_bSTileAbsolute: bool,
        0x1d m_bTTileAbsolute: bool,
        0x1e m_bRandomTCoordOffset: bool,
        0x1f padding_1f: [u8; 1],
        0x20 m_fTwist: f32,
        0x24 m_fSegmentPackingExponent: f32,
        0x28 m_nNumFlares: i32,
        0x2c m_fFlareBalance: f32,
        0x30 m_fRadialInfluence: f32,
        0x34 m_fRadialInfluenceVariance: f32,
        0x38 m_fRadialExponent: f32,
        0x3c m_fRadialDistance: f32,
        0x40 m_fRadialVariance: f32,
        0x44 m_fLengthDistance: f32,
        0x48 m_fLengthVariance: f32,
        0x4c m_fLengthExponent: f32,
        0x50 m_pDisturbance: Ptr,
        0x54 m_pGravity: Ptr,
        0x58 m_pFlexibility: Ptr,
        0x5c m_pFlexibilityScale: Ptr,
        0x60 m_pLength: Ptr,
        0x64 m_pRadius: Ptr,
        0x68 m_pRadiusScale: Ptr,
        0x6c m_pStartAngle: Ptr,
        0x70 m_pAngleProfile: Ptr,
    }
}

const FILE_INDEX: u32 = 0;

/// The `SIdvBranchInfo` constructor (identified from the Xbox PDB layout it
/// fills; the engine map has no name): 6 cross-section segments, 3
/// segments, the defaults of every parameter, the three flags and the nine
/// curve pointers cleared; then six curves are allocated (0x84 bytes each,
/// `CIdvBezierSpline` default constructor) in the order flexibility,
/// gravity, radius, start angle, radius scale, length. The disturbance,
/// flexibility scale and angle profile curves stay null. Returns `this`.
/// The exception frame is not translated (ADR-0013); it only runs destructors on unwind.
// Typed from 00b3f310
pub fn construct(e: &mut Engine, this: Ptr<SIdvBranchInfo>) -> Ptr<SIdvBranchInfo> {
    e.set(this, SIdvBranchInfo::m_nCrossSectionSegments, 6);
    e.set(this, SIdvBranchInfo::m_nSegments, 3);
    let thirty_percent = x87_quiet(e.global::<f32>(DEFAULT_THIRTY_PERCENT));
    e.set(this, SIdvBranchInfo::m_fFirstBranch, thirty_percent);
    e.set(this, SIdvBranchInfo::m_fLastBranch, 1.0);
    e.set(this, SIdvBranchInfo::m_fFrequency, thirty_percent);
    e.set(this, SIdvBranchInfo::m_fSTile, 1.0);
    e.set(this, SIdvBranchInfo::m_fTTile, 1.0);
    e.set(this, SIdvBranchInfo::m_bSTileAbsolute, true);
    e.set(this, SIdvBranchInfo::m_bTTileAbsolute, false);
    e.set(this, SIdvBranchInfo::m_bRandomTCoordOffset, false);
    e.set(this, SIdvBranchInfo::m_fTwist, 0.0);
    e.set(this, SIdvBranchInfo::m_fSegmentPackingExponent, 1.0);
    e.set(this, SIdvBranchInfo::m_nNumFlares, 0);
    e.set(this, SIdvBranchInfo::m_fFlareBalance, 1.0);
    let radial_influence = x87_quiet(e.global::<f32>(DEFAULT_RADIAL_INFLUENCE));
    e.set(this, SIdvBranchInfo::m_fRadialInfluence, radial_influence);
    let radial_variance = x87_quiet(e.global::<f32>(DEFAULT_RADIAL_INFLUENCE_VARIANCE));
    e.set(
        this,
        SIdvBranchInfo::m_fRadialInfluenceVariance,
        radial_variance,
    );
    e.set(this, SIdvBranchInfo::m_fRadialExponent, 1.0);
    let half = x87_quiet(e.global::<f32>(DEFAULT_HALF));
    e.set(this, SIdvBranchInfo::m_fRadialDistance, half);
    let quarter = x87_quiet(e.global::<f32>(DEFAULT_QUARTER));
    e.set(this, SIdvBranchInfo::m_fRadialVariance, quarter);
    e.set(this, SIdvBranchInfo::m_fLengthDistance, thirty_percent);
    let tenth = x87_quiet(e.global::<f32>(DEFAULT_TENTH));
    e.set(this, SIdvBranchInfo::m_fLengthVariance, tenth);
    e.set(this, SIdvBranchInfo::m_fLengthExponent, 1.0);
    e.set(this, SIdvBranchInfo::m_pDisturbance, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pGravity, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pFlexibility, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pFlexibilityScale, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pLength, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pRadius, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pRadiusScale, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pStartAngle, Ptr::NULL);
    e.set(this, SIdvBranchInfo::m_pAngleProfile, Ptr::NULL);

    for field in [
        SIdvBranchInfo::m_pFlexibility,
        SIdvBranchInfo::m_pGravity,
        SIdvBranchInfo::m_pRadius,
        SIdvBranchInfo::m_pStartAngle,
        SIdvBranchInfo::m_pRadiusScale,
        SIdvBranchInfo::m_pLength,
    ] {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x84u32)
        )
        .cast::<()>();
        let spline = if memory.is_null() {
            Ptr::NULL
        } else {
            typed_call!(
                FAMILY,
                0x00b3_7590,
                super::bezier_defaults::construct_spline(e, Ptr::new(OneWord::one_word(memory)))
            )
            .cast::<()>()
        };
        e.set(this, field, spline);
    }
    this
}

/// Deletes a curve the way every owner of one does: the destructor body,
/// then `operator delete` (the compiler folded the "delete too" flag to 1,
/// so the other branch of its `flags & 1` test never runs).
fn delete_spline(e: &mut Engine, spline: Ptr) {
    typed_call!(
        FAMILY,
        0x00b3_7880,
        spline::cidv_bezier_spline_destructor(e, spline.cast())
    );
    e.call(OPERATOR_DELETE, &args![spline]);
}

/// `SIdvBranchInfo::~SIdvBranchInfo` (Xbox PDB): deletes the nine curves
/// that are set (flexibility, flexibility scale, gravity, disturbance, start
/// angle, radius, radius scale, length, angle profile), then clears all nine
/// pointers.
// Typed from 00b3f620
pub fn destructor(e: &mut Engine, this: Ptr<SIdvBranchInfo>) {
    for field in [
        SIdvBranchInfo::m_pFlexibility,
        SIdvBranchInfo::m_pFlexibilityScale,
        SIdvBranchInfo::m_pGravity,
        SIdvBranchInfo::m_pDisturbance,
        SIdvBranchInfo::m_pStartAngle,
        SIdvBranchInfo::m_pRadius,
        SIdvBranchInfo::m_pRadiusScale,
        SIdvBranchInfo::m_pLength,
        SIdvBranchInfo::m_pAngleProfile,
    ] {
        let spline = e.get(this, field);
        if !spline.is_null() {
            delete_spline(e, spline);
        }
    }
    for field in [
        SIdvBranchInfo::m_pFlexibility,
        SIdvBranchInfo::m_pFlexibilityScale,
        SIdvBranchInfo::m_pGravity,
        SIdvBranchInfo::m_pDisturbance,
        SIdvBranchInfo::m_pStartAngle,
        SIdvBranchInfo::m_pRadius,
        SIdvBranchInfo::m_pRadiusScale,
        SIdvBranchInfo::m_pLength,
        SIdvBranchInfo::m_pAngleProfile,
    ] {
        e.set(this, field, Ptr::NULL);
    }
}

/// The body of the nine curve setters: when `spline` is not the curve
/// already held, deletes the old one (if any) and keeps `spline`.
fn set_spline(
    e: &mut Engine,
    this: Ptr<SIdvBranchInfo>,
    field: Field<SIdvBranchInfo, Ptr>,
    spline: Ptr,
) {
    if e.get(this, field) != spline {
        let old = e.get(this, field);
        if !old.is_null() {
            delete_spline(e, old);
        }
        e.set(this, field, spline);
    }
}

/// `SIdvBranchInfo::SetDisturbance` (Xbox PDB): replaces the disturbance
/// curve (+0x50), deleting the old one.
// Typed from 00b3fc80
pub fn set_disturbance(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pDisturbance, spline);
}

/// `SIdvBranchInfo::SetGravity` (Xbox PDB): replaces the gravity curve
/// (+0x54), deleting the old one.
// Typed from 00b3fcf0
pub fn set_gravity(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pGravity, spline);
}

/// `SIdvBranchInfo::SetFlexibility` (Xbox PDB): replaces the flexibility
/// curve (+0x58), deleting the old one.
// Typed from 00b3fd60
pub fn set_flexibility(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pFlexibility, spline);
}

/// `SIdvBranchInfo::SetFlexibilityScale` (Xbox PDB): replaces the
/// flexibility scale curve (+0x5c), deleting the old one.
// Typed from 00b3fdd0
pub fn set_flexibility_scale(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pFlexibilityScale, spline);
}

/// `SIdvBranchInfo::SetLength` (Xbox PDB): replaces the length curve
/// (+0x60), deleting the old one.
// Typed from 00b3fe40
pub fn set_length(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pLength, spline);
}

/// `SIdvBranchInfo::SetRadius` (Xbox PDB): replaces the radius curve
/// (+0x64), deleting the old one.
// Typed from 00b3feb0
pub fn set_radius(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pRadius, spline);
}

/// `SIdvBranchInfo::SetRadiusScale` (Xbox PDB): replaces the radius scale
/// curve (+0x68), deleting the old one.
// Typed from 00b3ff20
pub fn set_radius_scale(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pRadiusScale, spline);
}

/// `SIdvBranchInfo::SetStartAngle` (Xbox PDB): replaces the start angle
/// curve (+0x6c), deleting the old one.
// Typed from 00b3ff90
pub fn set_start_angle(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pStartAngle, spline);
}

/// `SIdvBranchInfo::SetAngleProfile` (Xbox PDB): replaces the angle profile
/// curve (+0x70), deleting the old one.
// Typed from 00b40000
pub fn set_angle_profile(e: &mut Engine, this: Ptr<SIdvBranchInfo>, spline: Ptr) {
    set_spline(e, this, SIdvBranchInfo::m_pAngleProfile, spline);
}

/// Throws the parse exception for `message` (the string, an exception built
/// from it and a `false` flag, `_CxxThrowException`). Does not return.
fn throw_malformed(e: &mut Engine, message: u32) -> ! {
    e.with_stack(0x1c, |e, text| {
        typed_call!(
            crate::forms::FAMILY,
            0x0044_a4c0,
            crate::forms::debug_string::construct_from_text(e, text.addr(), message)
        );
        e.with_stack(0x28, |e, exception| {
            typed_call!(
                FAMILY,
                0x00b0_9480,
                tree_file::construct_parse_error(e, exception, text, 0)
            );
            e.call(CXX_THROW_EXCEPTION, &args![exception, PARSE_THROW_INFO]);
        });
    });
    unreachable!("__CxxThrowException does not return (00ec7894)")
}

/// A `bool` field read from the tree file's byte vector: the position is
/// taken and advanced, the byte fetched with the checked element access.
fn parse_flag(e: &mut Engine, file: Ptr) -> bool {
    let index = e.mem.u32(file.addr() + FILE_INDEX);
    e.mem
        .set_u32(file.addr() + FILE_INDEX, index.wrapping_add(1));
    let element = typed_call!(
        crate::speedtree::FAMILY,
        0x00b1_5170,
        crate::speedtree::branch::byte_vector_at(e, file.byte_add(4).cast(), index)
    );
    e.mem.u8(element) != 0
}

/// `SIdvBranchInfo::Parse` (Xbox PDB, cdecl). Reads one branch level from the tree file. An end
/// marker as the first field is malformed. The exception frame is not translated.
// Typed from 00b3f8e0
pub fn parse(e: &mut Engine, file: Ptr) -> Ptr<SIdvBranchInfo> {
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x74u32)
    )
    .cast::<SIdvBranchInfo>();
    let info = if memory.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00b3_f310, construct(e, memory))
    };
    let tag = (typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    ) as u32);
    if tag != 0x3f8 {
        throw_malformed(e, MESSAGE_MALFORMED_BRANCH);
    }
    let mut tag = (typed_call!(
        FAMILY,
        0x00b3_ed80,
        super::file_access::parse_int(e, file.cast())
    ) as u32);
    loop {
        // The compiler's switch: `tag - 0x1770` indexes a table of 18
        // entries (`00b3fc34`).
        match tag.wrapping_sub(0x1770) {
            index @ (0..=7 | 17) => {
                let spline = typed_call!(
                    crate::speedtree::FAMILY,
                    0x00b1_3970,
                    crate::speedtree::branch::parse_branch_parameter(e, file.cast())
                )
                .cast();
                match index {
                    0 => typed_call!(FAMILY, 0x00b3_fc80, set_disturbance(e, info, spline)),
                    1 => typed_call!(FAMILY, 0x00b3_fcf0, set_gravity(e, info, spline)),
                    2 => typed_call!(FAMILY, 0x00b3_fd60, set_flexibility(e, info, spline)),
                    3 => typed_call!(FAMILY, 0x00b3_fdd0, set_flexibility_scale(e, info, spline)),
                    4 => typed_call!(FAMILY, 0x00b3_fe40, set_length(e, info, spline)),
                    5 => typed_call!(FAMILY, 0x00b3_feb0, set_radius(e, info, spline)),
                    6 => typed_call!(FAMILY, 0x00b3_ff20, set_radius_scale(e, info, spline)),
                    7 => typed_call!(FAMILY, 0x00b3_ff90, set_start_angle(e, info, spline)),
                    _ => typed_call!(FAMILY, 0x00b4_0000, set_angle_profile(e, info, spline)),
                }
            }
            8 => {
                let value = typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                );
                e.set(info, SIdvBranchInfo::m_nCrossSectionSegments, value);
            }
            9 => {
                let value = typed_call!(
                    FAMILY,
                    0x00b3_ed80,
                    super::file_access::parse_int(e, file.cast())
                );
                e.set(info, SIdvBranchInfo::m_nSegments, value);
            }
            index @ 10..=14 => {
                let value = typed_call!(
                    FAMILY,
                    0x00b3_ed20,
                    super::file_access::parse_float(e, file.cast())
                );
                let field = match index {
                    10 => SIdvBranchInfo::m_fFirstBranch,
                    11 => SIdvBranchInfo::m_fLastBranch,
                    12 => SIdvBranchInfo::m_fFrequency,
                    13 => SIdvBranchInfo::m_fSTile,
                    _ => SIdvBranchInfo::m_fTTile,
                };
                e.set(info, field, value);
            }
            15 => {
                let flag = parse_flag(e, file);
                e.set(info, SIdvBranchInfo::m_bSTileAbsolute, flag);
            }
            16 => {
                let flag = parse_flag(e, file);
                e.set(info, SIdvBranchInfo::m_bTTileAbsolute, flag);
            }
            _ => throw_malformed(e, MESSAGE_MALFORMED_GENERAL),
        }
        tag = (typed_call!(
            FAMILY,
            0x00b3_ed80,
            super::file_access::parse_int(e, file.cast())
        ) as u32);
        if tag == 0x3f9 {
            return info;
        }
    }
}
