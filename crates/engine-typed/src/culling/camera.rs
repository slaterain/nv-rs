//! `NiCamera`'s per-frame work (Xbox PDB), the frustum and the planes the culling reads: the
//! world-to-camera matrix every camera rebuilds when its world data updates (the main camera, the
//! shadow lights' cameras, the first-person and water cameras: `WorldToCameraMatrix` had 10 of
//! 14,390 main-thread samples on the street, MEASURED 2026-11-20 on nov20a), its world bound, the
//! view frustum the shadow lights set each frame, the aspect refit, the projection of a point onto
//! the port, the frustum and plane constructors, and the camera's own constructor and deleting
//! destructor (`00a712f0`, about 11 calls a frame on the street in the 2026-11-16 profile;
//! `00a70050`).
//!
//! The arithmetic is written once over [`Real`]: the exe's operations in its order at the running
//! thread's precision, a float rounded where the exe stores one. A float the exe moves through the
//! x87 stack is moved quiet (`FLD`/`FSTP`).

use super::{update, FAMILY};
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiAVObject`'s world bound (+0x20), world rotation (+0x68, nine floats by rows) and translation
/// (+0x8c); `NiCamera`'s world-to-camera matrix (`m_aafWorldToCam`, +0x9c, 4x4 by rows), view
/// frustum (left +0xdc, right +0xe0, top +0xe4, bottom +0xe8, near +0xec, far +0xf0, the ortho byte
/// +0xf4), `m_fMinNearPlaneDist` (+0xf8), `m_fMaxFarNearRatio` (+0xfc) and port (left +0x100, right
/// +0x104, top +0x108, bottom +0x10c).
const WORLD_BOUND: u32 = 0x20;
const ROTATE: u32 = 0x68;
const TRANSLATE: u32 = 0x8c;
const TO_CAMERA: u32 = 0x9c;
const LEFT: u32 = 0xdc;
const RIGHT: u32 = 0xe0;
const TOP: u32 = 0xe4;
const BOTTOM: u32 = 0xe8;
const NEAR: u32 = 0xec;
const FAR: u32 = 0xf0;
const ORTHO: u32 = 0xf4;
const MIN_NEAR: u32 = 0xf8;
const MAX_FAR_NEAR_RATIO: u32 = 0xfc;
const PORT_LEFT: u32 = 0x100;
const PORT_RIGHT: u32 = 0x104;
const PORT_TOP: u32 = 0x108;
const PORT_BOTTOM: u32 = 0x10c;
/// The `double`s 2.0 (`01011590`) and 0.5 (`01011588`) the matrix and the port mapping multiply by.
const TWO: u32 = 0x0101_1590;
const HALF: u32 = 0x0101_1588;
/// The bound pool, its allocation (overridable: by address), the bound setter (slot 0x78) and
/// `NiPoint3::ZERO`.
const BOUND_POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const SLOT_SET_BOUND: u32 = 0x78;
const POINT_ZERO: u32 = 0x011f_426c;

/// `count` words from `from` to `to`, moved as integers.
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let w = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), w);
    }
}

/// A float moved through the x87 stack: a signalling NaN arrives quiet.
#[inline(always)]
fn move_float(e: &mut Engine, from: u32, to: u32) {
    let w = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, w);
}

/// A float stored and loaded back (`FSTP` to a local, `FLD`).
#[inline(always)]
fn rounded<R: Real>(value: R) -> R {
    R::load(value.store())
}

/// The world-to-camera matrix from the world transform and the frustum (see [`world_to_camera`]).
#[allow(clippy::many_single_char_names)]
fn world_to_camera_body<R: Real>(e: &mut Engine, me: u32) {
    let ld = |e: &Engine, at: u32| R::load(e.mem.u32(me + at));
    let quiet = |e: &Engine, at: u32| R::load(x87_quiet_bits(e.mem.u32(me + at)));
    let r: [[R; 3]; 3] =
        [0u32, 12, 24].map(|row| [0u32, 4, 8].map(|column| quiet(e, ROTATE + row + column)));
    let t: [R; 3] = [0u32, 4, 8].map(|k| quiet(e, TRANSLATE + k));
    // Minus the dot product of the translation with columns 2, 1 and 0, each stored.
    let dot =
        |column: usize| rounded((t[0] * r[0][column] + t[1] * r[1][column]) + t[2] * r[2][column]);
    let (n2, n1, n0) = (-dot(2), -dot(1), -dot(0));
    let sum_horizontal = rounded(ld(e, RIGHT) + ld(e, LEFT));
    let sum_vertical = rounded(ld(e, BOTTOM) + ld(e, TOP));
    let inverse_width = rounded(R::ONE / (ld(e, RIGHT) - ld(e, LEFT)));
    let inverse_height = rounded(R::ONE / (ld(e, TOP) - ld(e, BOTTOM)));
    let inverse_depth = rounded(R::ONE / (ld(e, FAR) - ld(e, NEAR)));
    // The double 2.0: exact at either precision.
    let two = R::narrow(e.global::<f64>(TWO));
    let a = rounded(two * inverse_width);
    let put = |e: &mut Engine, row: u32, column: u32, value: R| {
        e.mem
            .set_u32(me + TO_CAMERA + 4 * (4 * row + column), value.store());
    };
    if e.mem.u8(me + ORTHO) != 0 {
        let b = rounded(two * inverse_height);
        put(e, 0, 0, a * r[0][2]);
        put(e, 0, 1, a * r[1][2]);
        put(e, 0, 2, a * r[2][2]);
        let centre_x = rounded(inverse_width * sum_horizontal);
        put(e, 0, 3, centre_x + a * n2);
        put(e, 1, 0, b * r[0][1]);
        put(e, 1, 1, b * r[1][1]);
        put(e, 1, 2, b * r[2][1]);
        let centre_y = rounded(inverse_height * sum_vertical);
        put(e, 1, 3, centre_y + b * n1);
        put(e, 2, 0, inverse_depth * r[0][0]);
        put(e, 2, 1, inverse_depth * r[1][0]);
        put(e, 2, 2, inverse_depth * r[2][0]);
        let near_shift = rounded(-ld(e, NEAR) * inverse_depth);
        put(e, 2, 3, n0 * inverse_depth + near_shift);
        put(e, 3, 0, R::ZERO);
        put(e, 3, 1, R::ZERO);
        put(e, 3, 2, R::ZERO);
        put(e, 3, 3, R::ONE);
    } else {
        let p = rounded(-sum_horizontal * inverse_width);
        let b = rounded(two * inverse_height);
        let q = rounded(-sum_vertical * inverse_height);
        let far_scale = rounded(ld(e, FAR) * inverse_depth);
        put(e, 0, 0, a * r[0][2] + p * r[0][0]);
        put(e, 0, 1, p * r[1][0] + a * r[1][2]);
        put(e, 0, 2, p * r[2][0] + a * r[2][2]);
        put(e, 0, 3, p * n0 + a * n2);
        put(e, 1, 0, q * r[0][0] + b * r[0][1]);
        put(e, 1, 1, q * r[1][0] + b * r[1][1]);
        put(e, 1, 2, q * r[2][0] + b * r[2][1]);
        put(e, 1, 3, q * n0 + b * n1);
        put(e, 2, 0, far_scale * r[0][0]);
        put(e, 2, 1, far_scale * r[1][0]);
        put(e, 2, 2, far_scale * r[2][0]);
        let near_shift = rounded(-ld(e, NEAR) * far_scale);
        put(e, 2, 3, far_scale * n0 + near_shift);
        put(e, 3, 0, r[0][0]);
        put(e, 3, 1, r[1][0]);
        put(e, 3, 2, r[2][0]);
        put(e, 3, 3, n0);
    }
}

// Typed from 00a70ba0
/// `NiCamera::WorldToCameraMatrix` (`thiscall(this)`): the 4x4 world-to-camera matrix rebuilt from
/// the world transform and the frustum. The camera looks along the world rotation's column 0, its
/// x and y axes are columns 2 and 1. Row 3 is the homogeneous w row (the look axis and minus its dot
/// with the translation for a perspective camera, `(0, 0, 0, 1)` for an orthographic one); rows 0 and
/// 1 scale x and y by `2 / width` and `2 / height` and, for a perspective camera, shift them by the
/// frustum's centre; row 2 scales the depth by `far / (far - near)` (`1 / (far - near)` when
/// orthographic). The rotation and translation are moved through locals first (loaded quiet).
pub fn world_to_camera(e: &mut Engine, this: Ptr) {
    if float_precision() {
        world_to_camera_body::<f32>(e, this.addr());
    } else {
        world_to_camera_body::<f64>(e, this.addr());
    }
}

// Typed from 00a70b40
/// `NiCamera::UpdateWorldBound` (`thiscall(this)`): without a world bound one comes from the bound
/// pool (slot 0x78) with the centre `NiPoint3::ZERO` and radius 0; then the bound's centre is the
/// world translation (moved as words).
pub fn update_world_bound(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + WORLD_BOUND) == 0 {
        let block = e.call(POOL_ALLOCATE, &args![BOUND_POOL, 0x10u32]).u32();
        e.vcall(t, SLOT_SET_BOUND, &args![block]);
        let bound = e.mem.u32(t + WORLD_BOUND);
        copy_words(e, POINT_ZERO, bound, 3);
        e.mem.set_u32(bound + 0xc, 0);
    }
    let bound = e.mem.u32(t + WORLD_BOUND);
    copy_words(e, t + TRANSLATE, bound, 3);
}

// Typed from 00a711b0
/// `NiCamera::UpdateWorldData` (`thiscall(this, data)`): `NiAVObject`'s (`00a68c60`), then the
/// world-to-camera matrix.
pub fn update_world_data(e: &mut Engine, this: Ptr, data: u32) {
    typed_call!(
        FAMILY,
        0x00a6_8c60,
        update::update_world_data(e, this.cast(), data)
    );
    typed_call!(FAMILY, 0x00a7_0ba0, world_to_camera(e, this));
}

// Typed from 00a6faf0
/// `NiCamera::SetViewFrustum` (`thiscall(this, frustum)`): the frustum's near plane, raised to `far /
/// m_fMaxFarNearRatio` when that is above it (stored as a float, ordered), then to
/// `m_fMinNearPlaneDist` when that is above the result; the left, right, top, bottom and far planes
/// and the ortho byte copied. Every plane moves through the x87 stack (quiet); the quotient is one
/// operation on two floats, plain `f32` on either thread.
pub fn set_view_frustum(e: &mut Engine, this: Ptr, frustum: Ptr) {
    let (t, f) = (this.addr(), frustum.addr());
    let near = f32::from_bits(x87_quiet_bits(e.mem.u32(f + 0x10)));
    e.mem.set_u32(t + NEAR, near.to_bits());
    let limit =
        f32::from_bits(e.mem.u32(f + 0x14)) / f32::from_bits(e.mem.u32(t + MAX_FAR_NEAR_RATIO));
    let limit = f32::from_bits(x87_quiet_bits(limit.to_bits()));
    if limit > near {
        e.mem.set_u32(t + NEAR, limit.to_bits());
    }
    let minimum = f32::from_bits(e.mem.u32(t + MIN_NEAR));
    if minimum > f32::from_bits(e.mem.u32(t + NEAR)) {
        move_float(e, t + MIN_NEAR, t + NEAR);
    }
    for (from, to) in [(0, LEFT), (4, RIGHT), (8, TOP), (0xc, BOTTOM), (0x14, FAR)] {
        move_float(e, f + from, t + to);
    }
    let ortho = e.mem.u8(f + 0x18);
    e.mem.set_u8(t + ORTHO, ortho);
}

/// The aspect refit's arithmetic (see [`fit_aspect`]).
fn fit_aspect_body<R: Real>(e: &mut Engine, me: u32, ratio: u32, vertical: bool) {
    let ld = |e: &Engine, at: u32| R::load(e.mem.u32(me + at));
    let half = R::narrow(e.global::<f64>(HALF));
    let (span, sum, low, high) = if vertical {
        let width = rounded(ld(e, RIGHT) - ld(e, LEFT));
        (
            width / R::load(ratio),
            ld(e, BOTTOM) + ld(e, TOP),
            BOTTOM,
            TOP,
        )
    } else {
        let height = rounded(ld(e, TOP) - ld(e, BOTTOM));
        (
            height * R::load(ratio),
            ld(e, RIGHT) + ld(e, LEFT),
            LEFT,
            RIGHT,
        )
    };
    let delta = rounded(span * half);
    let centre = rounded(half * sum);
    e.mem.set_u32(me + high, (centre + delta).store());
    e.mem.set_u32(me + low, (centre - delta).store());
}

// Typed from 00a6fb90
/// `thiscall(this, ratio, vertical)`: the view frustum refitted to an aspect `ratio` about its
/// centre: with `vertical` the top and bottom become `centre_y +/- (right - left) / ratio * 0.5`,
/// otherwise the right and left `centre_x +/- (top - bottom) * ratio * 0.5` (the double 0.5 at
/// `01011588`, exact at either precision).
pub fn fit_aspect(e: &mut Engine, this: Ptr, ratio: f32, vertical: bool) {
    if float_precision() {
        fit_aspect_body::<f32>(e, this.addr(), ratio.to_bits(), vertical);
    } else {
        fit_aspect_body::<f64>(e, this.addr(), ratio.to_bits(), vertical);
    }
}

/// Row `row` of the world-to-camera matrix applied to the point `p`: `((m0 p0 + m1 p1) + m2 p2) + m3`.
fn project_row<R: Real>(e: &Engine, me: u32, row: u32, p: [R; 3]) -> R {
    let m = |column: u32| R::load(e.mem.u32(me + TO_CAMERA + 4 * (4 * row + column)));
    ((m(0) * p[0] + m(1) * p[1]) + m(2) * p[2]) + m(3)
}

/// The projection's arithmetic (see [`project`]).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag test.
fn project_body<R: Real>(e: &mut Engine, me: u32, point: u32, out: [u32; 3], min_w: u32) -> bool {
    let p: [R; 3] = [0u32, 4, 8].map(|k| R::load(e.mem.u32(point + k)));
    let w = f32::from_bits(project_row(e, me, 3, p).store());
    let magnitude = f32::from_bits(x87_quiet_bits(w.to_bits())).abs();
    if !(f32::from_bits(min_w) < magnitude) {
        return false;
    }
    let inverse = rounded(R::ONE / R::load(magnitude.to_bits()));
    let [out_x, out_y, out_depth] = out;
    e.mem.set_u32(out_x, project_row(e, me, 0, p).store());
    e.mem.set_u32(out_y, project_row(e, me, 1, p).store());
    let ld = |e: &Engine, at: u32| R::load(e.mem.u32(at));
    let x = (ld(e, out_x) * inverse).store();
    e.mem.set_u32(out_x, x);
    let y = (ld(e, out_y) * inverse).store();
    e.mem.set_u32(out_y, y);
    let half = R::narrow(e.global::<f64>(HALF));
    let width = (ld(e, me + PORT_RIGHT) - ld(e, me + PORT_LEFT)) * half;
    e.mem.set_u32(out_x, (width * ld(e, out_x)).store());
    let height = (ld(e, me + PORT_TOP) - ld(e, me + PORT_BOTTOM)) * half;
    e.mem.set_u32(out_y, (height * ld(e, out_y)).store());
    let centre_x = (ld(e, me + PORT_RIGHT) + ld(e, me + PORT_LEFT)) * half;
    e.mem.set_u32(out_x, (centre_x + ld(e, out_x)).store());
    let centre_y = half * (ld(e, me + PORT_BOTTOM) + ld(e, me + PORT_TOP));
    e.mem.set_u32(out_y, (centre_y + ld(e, out_y)).store());
    let depth = rounded(project_row(e, me, 2, p));
    e.mem.set_u32(out_depth, (inverse * depth).store());
    true
}

// Typed from 00a6fdb0
/// `thiscall(this, point, out_x, out_y, out_depth, min_w)`: the point projected with the
/// world-to-camera matrix when `min_w < |w|` (ordered; `w` stored, its magnitude stored): the port
/// position into `out_x` and `out_y` (`x / |w|` and `y / |w|`, then `* (right - left) * 0.5 + (right
/// + left) * 0.5` and the same with the top and bottom) and the depth (row 2 times `1 / |w|`) into
/// `out_depth`, true; otherwise nothing written, false.
pub fn project(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    out_x: Ptr,
    out_y: Ptr,
    out_depth: Ptr,
    min_w: f32,
) -> bool {
    let out = [out_x.addr(), out_y.addr(), out_depth.addr()];
    let (me, p, w) = (this.addr(), point.addr(), min_w.to_bits());
    if float_precision() {
        project_body::<f32>(e, me, p, out, w)
    } else {
        project_body::<f64>(e, me, p, out, w)
    }
}

// Typed from 00a71b70
/// `NiFrustum::NiFrustum(bOrtho)` (`thiscall(this, ortho)`): only the ortho byte stored. Answers
/// `this`.
pub fn frustum_new(e: &mut Engine, this: Ptr, ortho: u32) -> Ptr {
    e.mem.set_u8(this.addr() + 0x18, ortho.to_le_bytes()[0]);
    this
}

// Typed from 00a71b80
/// `NiFrustum::NiFrustum(left, right, top, bottom, near, far, ortho)` (`thiscall`): each plane moved
/// through the x87 stack (quiet), the ortho byte stored. Answers `this`.
#[allow(clippy::too_many_arguments)]
pub fn frustum_from_planes(
    e: &mut Engine,
    this: Ptr,
    left: f32,
    right: f32,
    top: f32,
    bottom: f32,
    near: f32,
    far: f32,
    ortho: u32,
) -> Ptr {
    let base = this.addr();
    for (k, plane) in (0u32..).zip([left, right, top, bottom, near, far]) {
        e.mem.set_u32(base + 4 * k, x87_quiet_bits(plane.to_bits()));
    }
    e.mem.set_u8(base + 0x18, ortho.to_le_bytes()[0]);
    this
}

// Typed from 00a69940
/// `NiPlane::NiPlane()` (`thiscall(this)`): the normal `NiPoint3::ZERO`'s words, the constant 0.
/// Answers `this`.
pub fn plane_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    copy_words(e, POINT_ZERO, base, 3);
    e.mem.set_u32(base + 0xc, 0);
    this
}

// Typed from 00a69970
/// `NiPlane::NiPlane(normal, constant)` (`thiscall(this, normal, constant)`): the normal's words,
/// the constant moved through the x87 stack (quiet). Answers `this`.
pub fn plane_from_normal(e: &mut Engine, this: Ptr, normal: Ptr, constant: f32) -> Ptr {
    let base = this.addr();
    copy_words(e, normal.addr(), base, 3);
    e.mem
        .set_u32(base + 0xc, x87_quiet_bits(constant.to_bits()));
    this
}

/// `(ny p0y + p0x nx) + nz p0z`, stored: the order the exe sums a plane's constant.
fn plane_constant<R: Real>(n: [u32; 3], p: [u32; 3]) -> u32 {
    let (n, p) = (n.map(R::load), p.map(R::load));
    ((n[1] * p[1] + p[0] * n[0]) + n[2] * p[2]).store()
}

// Typed from 00a699d0
/// `NiPlane::NiPlane(p0, p1, p2)` (`thiscall`): the plane through three points: the normal the unit
/// cross product (`0053d1a0`) of `p1 - p0` (at +0xc of the frame) and `p2 - p1` (at +0), each
/// difference stored as a float, its words copied; the constant the normal's dot with `p0`, as the
/// exe sums it ([`Real`]). Answers `this`.
pub fn plane_through_points(e: &mut Engine, this: Ptr, p0: Ptr, p1: Ptr, p2: Ptr) -> Ptr {
    let base = this.addr();
    let (p0, p1, p2) = (p0.addr(), p1.addr(), p2.addr());
    e.with_stack(0x24, |e, frame| {
        let second = frame.addr();
        let first = second + 0xc;
        let result = second + 0x18;
        let difference = |e: &mut Engine, to: u32, a: u32, b: u32| {
            for k in [0, 4, 8] {
                let d = f32::from_bits(e.mem.u32(a + k)) - f32::from_bits(e.mem.u32(b + k));
                e.mem.set_u32(to + k, d.to_bits());
            }
        };
        difference(e, first, p1, p0);
        difference(e, second, p2, p1);
        // `NiPoint3::UnitCross` (`0053d1a0`): translated, by address.
        let normal = e.call(0x0053_d1a0, &args![first, result, second]).u32();
        copy_words(e, normal, base, 3);
    });
    let n = [0, 4, 8].map(|k| e.mem.u32(base + k));
    let p = [0, 4, 8].map(|k| e.mem.u32(p0 + k));
    let constant = if float_precision() {
        plane_constant::<f32>(n, p)
    } else {
        plane_constant::<f64>(n, p)
    };
    e.mem.set_u32(base + 0xc, constant);
    this
}

/// `NiCamera`'s vtable, its size, and its `m_fLODAdjust` (+0x110).
const NI_CAMERA_VTABLE: u32 = 0x0109_cb9c;
const NI_CAMERA_SIZE: u32 = 0x114;
const LOD_ADJUST: u32 = 0x110;
/// The constants a new camera's frustum takes: far (`010162c0`), the half extent (`01016248`) and its
/// negative (`0102295c`), the minimum near plane (`0101e2bc`), the far-near ratio (`01022958`).
const DEFAULT_FAR: u32 = 0x0101_62c0;
const DEFAULT_HALF_EXTENT: u32 = 0x0101_6248;
const DEFAULT_NEGATIVE_HALF_EXTENT: u32 = 0x0102_295c;
const DEFAULT_MIN_NEAR: u32 = 0x0101_e2bc;
const DEFAULT_MAX_FAR_NEAR_RATIO: u32 = 0x0102_2958;
/// The sized delete (`00aa1460`).
const ONE: u32 = 0x3f80_0000;

// Typed from 00a712f0
/// `NiCamera::NiCamera` (`thiscall(this)`): `NiAVObject`'s constructor (`00a5aa20`), the vtable, the
/// frustum's ortho byte (`00a71b70` with 0); the port (0, 1, 1, 0), the frustum (left and bottom the
/// negative half extent, right and top the half extent, near 1.0, the far plane, not ortho), the
/// minimum near plane and the far-near ratio from the exe's constants, `m_fLODAdjust` 1.0. Then the
/// world data with a cleared update data (`00a68c60`), the world-to-camera matrix (`00a70ba0`) and
/// the world bound (`00a70b40`). Answers `this`.
pub fn camera_new(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, this)
    );
    e.mem.set_u32(t, NI_CAMERA_VTABLE);
    typed_call!(FAMILY, 0x00a7_1b70, frustum_new(e, Ptr::new(t + LEFT), 0));
    let half = e.mem.u32(DEFAULT_HALF_EXTENT);
    let negative = e.mem.u32(DEFAULT_NEGATIVE_HALF_EXTENT);
    for (at, value) in [
        (PORT_LEFT, 0),
        (PORT_RIGHT, ONE),
        (PORT_TOP, ONE),
        (PORT_BOTTOM, 0),
        (NEAR, ONE),
        (FAR, e.mem.u32(DEFAULT_FAR)),
        (TOP, half),
        (BOTTOM, negative),
        (LEFT, negative),
        (RIGHT, half),
        (MIN_NEAR, e.mem.u32(DEFAULT_MIN_NEAR)),
        (MAX_FAR_NEAR_RATIO, e.mem.u32(DEFAULT_MAX_FAR_NEAR_RATIO)),
        (LOD_ADJUST, ONE),
    ] {
        e.mem.set_u32(t + at, value);
    }
    e.mem.set_u8(t + ORTHO, 0);
    e.with_stack(0xc, |e, data| {
        let data = data.addr();
        // `NiUpdateData`: the time 0.0 and its five flag bytes cleared.
        e.mem.set_u32(data, 0);
        for flag in 4..9 {
            e.mem.set_u8(data + flag, 0);
        }
        typed_call!(
            FAMILY,
            0x00a6_8c60,
            update::update_world_data(e, this.cast(), data)
        );
    });
    typed_call!(FAMILY, 0x00a7_0ba0, world_to_camera(e, this));
    typed_call!(FAMILY, 0x00a7_0b40, update_world_bound(e, this));
    this
}

// Typed from 00a70050
/// `NiCamera`'s deleting destructor (`thiscall(this, flags)`): the vtable, `NiAVObject`'s destructor
/// body (`00a5a390`), then the sized delete of 0x114 bytes (`00aa1460`) with bit 0 of the flags.
/// Answers `this`.
pub fn camera_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_CAMERA_VTABLE);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a390,
        crate::scene::node::object_drop(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_CAMERA_SIZE)
        );
    }
    this
}
