//! The scene graph's camera (`BSSceneGraph`, Xbox PDB, and the game's `SceneGraph` over it): the
//! frame's set-up gives the world's scene graph its field of view (`SetCameraFOV`, which builds the
//! camera's view frustum from the angle, the near distance, the far distance the scene graph's
//! `GetFarDistance` answers and the viewport or render target's proportions), moves the far plane by
//! the frame time when the automatic view distance is on, and keeps the camera under the root's
//! first child.
//!
//! The arithmetic is written once over [`Real`]: the exe's operations in its order at the running
//! thread's precision (the frame's set-up runs these on the main thread), a float rounded where the
//! exe stores one; a step with a `double` operand rounds once at that precision ([`mul_d`],
//! [`div_d`]). A float the exe moves through the x87 stack is moved quiet.
//!
//! The settings are read at their value words: the exe tests each setting's address for null first,
//! but the addresses are constants, so only the reading branch runs.

use super::{camera, FAMILY};
use crate::native::{float_precision, Real};
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `BSSceneGraph` (0xc0 bytes on PC): the children array's elements (+0xa0) and used size (+0xa6,
/// 16 bits), `spCamera` (+0xac), `bMenuSceneGraph` (+0xb8), `fCurrentFOV` (+0xbc).
const CHILDREN: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
const CAMERA: u32 = 0xac;
const MENU: u32 = 0xb8;
const CURRENT_FOV: u32 = 0xbc;
/// `NiAVObject::m_pkParent`.
const PARENT: u32 = 0x18;
/// `NiCamera`: the view frustum (+0xdc, seven words), `m_fMaxFarNearRatio` (+0xfc), the port (left
/// +0x100, right +0x104, top +0x108, bottom +0x10c), `m_fLODAdjust` (+0x110).
const VIEW_FRUSTUM: u32 = 0xdc;
const MAX_FAR_NEAR_RATIO: u32 = 0xfc;
const PORT_LEFT: u32 = 0x100;
const PORT_RIGHT: u32 = 0x104;
const PORT_TOP: u32 = 0x108;
const PORT_BOTTOM: u32 = 0x10c;
const LOD_ADJUST: u32 = 0x110;
/// `NiFrustum`: left, right, top, bottom, near, far, ortho (0x1c bytes).
const FRUSTUM_LEFT: u32 = 0x00;
const FRUSTUM_RIGHT: u32 = 0x04;
const FRUSTUM_TOP: u32 = 0x08;
const FRUSTUM_BOTTOM: u32 = 0x0c;
const FRUSTUM_NEAR: u32 = 0x10;
const FRUSTUM_FAR: u32 = 0x14;
const FRUSTUM_SIZE: u32 = 0x1c;
/// The scene graph's `GetFarDistance` (slot 0x100) and a node's `AttachChild(child, first)` (slot
/// 0xdc, which JIP LN hooks: always by address).
const SLOT_GET_FAR_DISTANCE: u32 = 0x100;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
/// The two `GetFarDistance`s the slot holds: `BSSceneGraph`'s and `SceneGraph`'s.
const BS_FAR_DISTANCE: u32 = 0x00c5_2450;
const GAME_FAR_DISTANCE: u32 = 0x0087_86b0;

/// The settings' value words: `fNoLODFarDistanceMin`, `Max`, `Pct`, `fNearDistance`, `fDefaultFOV`,
/// `bAutoViewDistance` (a byte), `iAutoViewLowFrameRate`, `iAutoViewHiFrameRate`,
/// `iAutoViewMinDistance` (all `:Display`).
const FAR_MIN: u32 = 0x0120_3124;
const FAR_MAX: u32 = 0x0120_3130;
const FAR_PCT: u32 = 0x0120_313c;
const NEAR_DISTANCE: u32 = 0x0120_3148;
const DEFAULT_FOV: u32 = 0x0120_3154;
const AUTO_VIEW: u32 = 0x0120_318c;
const AUTO_LOW_RATE: u32 = 0x0120_3198;
const AUTO_HI_RATE: u32 = 0x0120_31a4;
const AUTO_MIN_DISTANCE: u32 = 0x0120_31b0;
/// `SetViewDistanceBasedOnFrameRate`'s static `float` (the far distance it moves) and its guard.
const AUTO_FAR: u32 = 0x0120_3118;
const AUTO_FAR_GUARD: u32 = 0x0120_311c;
/// The exe's constants: the menu's far distance 20480 (`float`), pi / 180, 0.5, 0.75, 10.0, 1.0 and
/// 0.0 (`double`s).
const MENU_FAR: u32 = 0x0108_3c64;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const HALF: u32 = 0x0101_1588;
const ASPECT: u32 = 0x0101_de30;
const AUTO_STEP: u32 = 0x0102_0758;
const ONE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_2060;
/// The renderer global, its two scaled counts (`004dee70`, `004dee10`: `thiscall`, answered from its
/// default target's buffer), its slots: the current target (0xcc), the default one (0xc8), a target's
/// buffer (0xb0, by index; its width at +8, height at +0xc).
const RENDERER: u32 = 0x011f_4748;
const SLOT_TARGET: u32 = 0xcc;
const SLOT_DEFAULT_TARGET: u32 = 0xc8;
const SLOT_BUFFER: u32 = 0xb0;
/// The C runtime's tangent (`double` in, `double` out).
const TANGENT: u32 = 0x00ec_a590;
/// JohnnyGuitar NVSE's seam at `0xC5244A`, where both of `SetCameraFOV`'s exits meet
/// (`WriteRelJump(0xC5244A, NiCameraGetAltHook)`: the camera copy for `WorldToScreen`).
const JG_CAMERA_COPY: u32 = 0x00c5_244a;

/// `SceneGraph::GetFarDistance`'s constants: the default far distance (`float`), the `TES` singleton
/// (its world space +0x88, interior cell +0x34, the object at +0x68), the terrain manager of a world
/// space (`00586170`), the test of what +0x68 holds (`00476c90`, a plain getter of its +0xf8 word,
/// by address; no extender patches it: JIP LN's G118 patches `8c227f` and only names it), a cell's
/// distance (`00544bd0`, a float in `ST0`); the far distance's mix of three settings is the scene
/// family's interpolation (`004b3ab0`, [`scene::maths::lerp`]). The settings are those of [`FAR_MAX`],
/// [`FAR_PCT`] and [`FAR_MIN`].
const GAME_DEFAULT_FAR: u32 = 0x010c_26d8;
const TES: u32 = 0x011d_ea10;
const TES_WORLD_SPACE: u32 = 0x88;
const TES_INTERIOR: u32 = 0x34;
const TES_68: u32 = 0x68;
const TERRAIN_MANAGER: u32 = 0x0058_6170;
const CELL_DISTANCE: u32 = 0x0054_4bd0;

#[inline(always)]
fn word(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at)
}

/// A float the exe moves through the x87 stack (`FLD`/`FSTP`): a signalling NaN comes out quiet.
#[inline(always)]
fn moved(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// `FMUL double`: one rounding at the running precision.
#[inline(always)]
fn mul_d<R: Real>(a: R, d: f64) -> R {
    R::narrow(a.wide() * d)
}

/// `FDIVR double`: `d / a`, one rounding at the running precision.
#[inline(always)]
fn div_d<R: Real>(d: f64, a: R) -> R {
    R::narrow(d / a.wide())
}

/// `FILD` of an integer setting at the running precision. On main (`f32`) this rounds the integer to a
/// float first, where the exe's `FILD`, `FISUB` and `FIDIV` use it exactly: the two differ only for a
/// setting above 2^24 in magnitude, which no INI value reaches (on the other threads `f64` is exact).
#[inline(always)]
fn fild<R: Real>(value: i32) -> R {
    R::narrow(f64::from(value))
}

/// The scene graph's `GetFarDistance` (slot 0x100): either `GetFarDistance` answered in place, any
/// other slot by address.
fn far_distance_of(e: &mut Engine, this: u32) -> f32 {
    match crate::slot_target(e, this, SLOT_GET_FAR_DISTANCE) {
        BS_FAR_DISTANCE => typed_call!(FAMILY, 0x00c5_2450, far_distance(e, Ptr::new(this))),
        GAME_FAR_DISTANCE => {
            typed_call!(FAMILY, 0x0087_86b0, game_far_distance(e, Ptr::new(this)))
        }
        _ => e.vcall(this, SLOT_GET_FAR_DISTANCE, &args![]).f32(),
    }
}

/// `NiAVObject::Update` (`00a59c60`) of `object` with the update data the exe builds on its stack: a
/// zero time and five zero bytes.
fn update_with_zero_time(e: &mut Engine, object: u32) {
    e.with_stack(0x0c, |e, data| {
        e.mem.set_u32(data.addr(), 0);
        for byte in 4..9 {
            e.mem.set_u8(data.addr() + byte, 0);
        }
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(object), data.addr())
        );
    });
}

/// The arithmetic of [`far_distance`] for a scene graph that is not a menu's: `((pct - 0) / (1 - 0))
/// * (max - min) + min`, the two bounds stored as floats first.
fn far_distance_body<R: Real>(e: &Engine) -> u32 {
    let max = R::load(moved(e, FAR_MAX));
    let min = R::load(moved(e, FAR_MIN));
    let span = max - min;
    let share = (R::load(word(e, FAR_PCT)) - R::ZERO) / (R::ONE - R::ZERO);
    (share * span + min).store()
}

// Typed from 00c52450
/// `BSSceneGraph::GetFarDistance` (Xbox PDB, `thiscall`): 20480 (`01083c64`) for a menu scene graph,
/// otherwise `fNoLODFarDistancePct` of the way from `fNoLODFarDistanceMin` to `Max`.
pub fn far_distance(e: &mut Engine, this: Ptr) -> f32 {
    if e.mem.u8(this.addr() + MENU) != 0 {
        return f32::from_bits(moved(e, MENU_FAR));
    }
    let bits = if float_precision() {
        far_distance_body::<f32>(e)
    } else {
        far_distance_body::<f64>(e)
    };
    f32::from_bits(bits)
}

/// `m_fLODAdjust` = `fov / fDefaultFOV`, stored as a float and moved into the camera.
fn lod_adjust<R: Real>(e: &mut Engine, camera: u32, fov: u32) {
    let value = (R::load(fov) / R::load(moved(e, DEFAULT_FOV))).store();
    e.mem.set_u32(camera + LOD_ADJUST, x87_quiet_bits(value));
}

/// The tangent of the stored half angle, stored as a float.
fn tangent<R: Real>(e: &mut Engine, half_angle: u32) -> R {
    let angle = f64::from(f32::from_bits(x87_quiet_bits(half_angle)));
    let t = e.call(TANGENT, &args![angle]).f64();
    R::load(crate::native::to_float(t).to_bits())
}

/// The view's vertical and horizontal extents: the port's, scaled by the renderer's two counts when
/// there is a renderer; a render target other than the default one gives its buffer 0's height and
/// width instead.
fn extents<R: Real>(e: &mut Engine, camera: u32) -> (u32, u32) {
    let ld = |e: &Engine, at: u32| R::load(word(e, camera + at));
    let renderer = word(e, RENDERER);
    let (mut vertical, mut horizontal) = if renderer != 0 {
        let rows = typed_call!(
            crate::scene::FAMILY,
            0x004d_ee70,
            crate::scene::frame::renderer_height(e, Ptr::new(renderer))
        );
        let vertical = R::narrow(f64::from(rows) * (ld(e, PORT_TOP) - ld(e, PORT_BOTTOM)).wide());
        let columns = typed_call!(
            crate::scene::FAMILY,
            0x004d_ee10,
            crate::scene::frame::renderer_width(e, Ptr::new(renderer))
        );
        let horizontal =
            R::narrow(f64::from(columns) * (ld(e, PORT_RIGHT) - ld(e, PORT_LEFT)).wide());
        (vertical.store(), horizontal.store())
    } else {
        (
            (ld(e, PORT_TOP) - ld(e, PORT_BOTTOM)).store(),
            (ld(e, PORT_RIGHT) - ld(e, PORT_LEFT)).store(),
        )
    };
    if renderer != 0 && e.vcall(renderer, SLOT_TARGET, &args![]).u32() != 0 {
        let current = e.vcall(renderer, SLOT_TARGET, &args![]).u32();
        let default = e.vcall(renderer, SLOT_DEFAULT_TARGET, &args![]).u32();
        if current != default {
            let buffer_size = |e: &mut Engine, at: u32| {
                let group = e.vcall(renderer, SLOT_TARGET, &args![]).u32();
                let buffer = e.vcall(group, SLOT_BUFFER, &args![0u32]).u32();
                // `FILD` of the unsigned word, stored as a float.
                (word(e, buffer + at) as f32).to_bits()
            };
            vertical = buffer_size(e, 0x0c);
            horizontal = buffer_size(e, 0x08);
        }
    }
    (vertical, horizontal)
}

/// The frustum of [`set_camera_fov`] from the stored half angle (see there), set on `camera`.
fn set_frustum<R: Real>(e: &mut Engine, this: u32, camera: u32, own: bool, half_angle: u32) {
    e.with_stack(FRUSTUM_SIZE, |e, frustum| {
        let f = frustum.addr();
        typed_call!(FAMILY, 0x00a7_1b70, camera::frustum_new(e, frustum, 0));
        let far = far_distance_of(e, this);
        e.mem.set_u32(f + FRUSTUM_FAR, far.to_bits());
        let near = moved(e, NEAR_DISTANCE);
        e.mem.set_u32(f + FRUSTUM_NEAR, near);
        let ratio =
            (R::load(moved(e, f + FRUSTUM_FAR)) / R::load(moved(e, f + FRUSTUM_NEAR))).store();
        e.mem
            .set_u32(camera + MAX_FAR_NEAR_RATIO, x87_quiet_bits(ratio));

        let (vertical, horizontal) = extents::<R>(e, camera);
        let quotient = R::load(vertical) / R::load(horizontal);
        let ratio = R::load(quotient.store());
        let scale = if e.mem.u8(this + MENU) != 0 && own {
            R::ONE
        } else {
            R::load(div_d(e.global::<f64>(ASPECT), quotient).store())
        };
        let t = tangent::<R>(e, half_angle);
        e.mem.set_u32(f + FRUSTUM_LEFT, (-t * scale).store());
        let t = tangent::<R>(e, half_angle);
        e.mem.set_u32(f + FRUSTUM_RIGHT, (t * scale).store());
        let t = tangent::<R>(e, half_angle);
        e.mem
            .set_u32(f + FRUSTUM_BOTTOM, ((-t * ratio) * scale).store());
        let t = tangent::<R>(e, half_angle);
        e.mem
            .set_u32(f + FRUSTUM_TOP, ((t * ratio) * scale).store());
        typed_call!(
            FAMILY,
            0x00a6_faf0,
            camera::set_view_frustum(e, Ptr::new(camera), frustum)
        );
    });
}

/// [`set_camera_fov`] at the running precision: answers the camera set (`[ebp-8]`).
fn set_camera_fov_body<R: Real>(
    e: &mut Engine,
    this: u32,
    fov: u32,
    force: bool,
    given: u32,
    set_lod_adjust: bool,
) -> u32 {
    let own = given == 0;
    let camera = if own { word(e, this + CAMERA) } else { given };
    if own {
        // `FUCOMPP`, `TEST AH,0x44`, `JP`: kept only when the two are equal (ordered).
        if !force && f32::from_bits(fov) == f32::from_bits(word(e, this + CURRENT_FOV)) {
            if set_lod_adjust {
                lod_adjust::<R>(e, camera, fov);
            }
            return camera;
        }
        e.mem.set_u32(this + CURRENT_FOV, x87_quiet_bits(fov));
    }
    let half_angle = mul_d(
        mul_d(R::load(fov), e.global::<f64>(DEGREES_TO_RADIANS)),
        e.global::<f64>(HALF),
    )
    .store();
    set_frustum::<R>(e, this, camera, own, half_angle);
    update_with_zero_time(e, camera);
    if set_lod_adjust {
        lod_adjust::<R>(e, camera, fov);
    }
    camera
}

// Typed from 00c52020
/// `BSSceneGraph::SetCameraFOV` (Xbox PDB, `thiscall(this, fov, force, camera, set_lod_adjust)`):
/// the view frustum of `camera` (the scene graph's own when null) for `fov` degrees.
///
/// For the own camera nothing is rebuilt when `force` is clear and `fov` equals `fCurrentFOV`
/// (only the LOD adjustment is set); otherwise `fCurrentFOV` becomes `fov`. The frustum's near
/// plane is `fNearDistance`, its far plane `GetFarDistance`, the camera's far-to-near ratio their
/// quotient. With `v / h` the view's extents' quotient (the port's, or the render target's), `scale`
/// 1 for a menu scene graph's own camera and `0.75 / (v / h)` otherwise, and `t` the tangent of half
/// the angle in radians, the frustum is left `-t * scale`, right `t * scale`, bottom `-t * ratio *
/// scale`, top `t * ratio * scale`. The camera is updated with a zero time; with `set_lod_adjust`
/// its `m_fLODAdjust` becomes `fov / fDefaultFOV`.
///
/// Both exits meet at JohnnyGuitar NVSE's seam (`0xC5244A`), asked with the camera set and the
/// field of view as passed; the exe goes on (its `leave; ret 0x10`).
pub fn set_camera_fov(
    e: &mut Engine,
    this: Ptr,
    fov: f32,
    force: bool,
    camera: Ptr,
    set_lod_adjust: bool,
) {
    let (this, fov, camera) = (this.addr(), fov.to_bits(), camera.addr());
    let set = if float_precision() {
        set_camera_fov_body::<f32>(e, this, fov, force, camera, set_lod_adjust)
    } else {
        set_camera_fov_body::<f64>(e, this, fov, force, camera, set_lod_adjust)
    };
    e.site(JG_CAMERA_COPY, &[set, fov]);
}

// Typed from 00c52520
/// `thiscall(this)`: the camera's port back to (left 0, right 1, top 1, bottom 0) and the current
/// field of view applied again (forced, own camera, no LOD adjustment).
pub fn reset_port(e: &mut Engine, this: Ptr) {
    let camera = word(e, this.addr() + CAMERA);
    e.mem.set_u32(camera + PORT_LEFT, 0);
    e.mem.set_u32(camera + PORT_RIGHT, 1f32.to_bits());
    e.mem.set_u32(camera + PORT_TOP, 1f32.to_bits());
    e.mem.set_u32(camera + PORT_BOTTOM, 0);
    let fov = f32::from_bits(moved(e, this.addr() + CURRENT_FOV));
    typed_call!(
        FAMILY,
        0x00c5_2020,
        set_camera_fov(e, this, fov, true, Ptr::NULL, false)
    );
}

// Typed from 00c51f20
/// `thiscall(this)`: when the camera's parent is not the scene graph's first child (null with no
/// children), the first child takes the camera (`AttachChild(camera, 1)`, slot 0xdc) and the camera
/// is updated with a zero time.
pub fn camera_under_first_child(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let camera = word(e, this + CAMERA);
    let first = if e.mem.u16(this + CHILDREN_SIZE) == 0 {
        0
    } else {
        word(e, word(e, this + CHILDREN))
    };
    if word(e, camera + PARENT) != first {
        e.vcall(first, SLOT_ATTACH_CHILD, &args![camera, 1u32]);
        let camera = word(e, this + CAMERA);
        update_with_zero_time(e, camera);
    }
}

/// [`view_distance_by_frame_rate`] past the setting's test and the guard, at the running precision.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag tests.
fn view_distance_body<R: Real>(e: &mut Engine, this: u32, frame_time: u32) {
    let time = R::load(x87_quiet_bits(frame_time));
    let low = e.mem.i32(AUTO_LOW_RATE);
    // `FCOMP`, `TEST AH,0x41`: on past the first test only when `time > 1 / low`; the second
    // (`TEST AH,5`, `JP`) when `time < 1 / hi`.
    if !(time > R::ONE / fild::<R>(low)) {
        let hi = e.mem.i32(AUTO_HI_RATE);
        if !(time < R::ONE / fild::<R>(hi)) {
            return;
        }
    }
    let far = far_distance_of(e, this);
    let min = e.mem.i32(AUTO_MIN_DISTANCE) as f32;
    let one = e.global::<f64>(ONE);
    let zero = e.global::<f64>(ZERO);
    let low = fild::<R>(e.mem.i32(AUTO_LOW_RATE));
    let hi = fild::<R>(e.mem.i32(AUTO_HI_RATE));
    let share = R::load((mul_d(R::ONE / time - low, one) / hi).store());
    let goal = if share.wide() > one {
        far.to_bits()
    } else if share.wide() > zero {
        ((R::load(far.to_bits()) - R::load(min.to_bits())) * share + R::load(min.to_bits())).store()
    } else {
        min.to_bits()
    };
    let difference = (R::load(goal) - R::load(moved(e, AUTO_FAR))).store();
    // `fabs` of the stored difference, stored again.
    let distance = f32::from_bits(difference).abs();
    if !(f64::from(distance) > e.global::<f64>(AUTO_STEP)) {
        return;
    }
    let camera = word(e, this + CAMERA);
    e.with_stack(FRUSTUM_SIZE, |e, frustum| {
        for at in (0..FRUSTUM_SIZE).step_by(4) {
            let w = word(e, camera + VIEW_FRUSTUM + at);
            e.mem.set_u32(frustum.addr() + at, w);
        }
        let moved_far = (R::load(difference) * time + R::load(moved(e, AUTO_FAR))).store();
        e.mem.set_u32(AUTO_FAR, moved_far);
        e.mem
            .set_u32(frustum.addr() + FRUSTUM_FAR, x87_quiet_bits(moved_far));
        typed_call!(
            FAMILY,
            0x00a6_faf0,
            camera::set_view_frustum(e, Ptr::new(camera), frustum)
        );
    });
}

// Typed from 00c52590
/// `BSSceneGraph::SetViewDistanceBasedOnFrameRate` (Xbox PDB, `thiscall(this, frame_time)`): with
/// `bAutoViewDistance` on, moves the camera's far plane by the frame time. A static float
/// (`01203118`) holds the far distance it moves, first set from `GetFarDistance`. Only when the frame
/// time is above `1 / iAutoViewLowFrameRate` or below `1 / iAutoViewHiFrameRate`: with `s = ((1 /
/// frame_time - low) * 1) / hi`, the goal is `GetFarDistance` when `s > 1`, `(far - min) * s + min`
/// when `0 < s <= 1` and `iAutoViewMinDistance` otherwise; when it is more than 10 away from the
/// held distance, that moves by `(goal - held) * frame_time` and becomes the camera's far plane.
pub fn view_distance_by_frame_rate(e: &mut Engine, this: Ptr, frame_time: f32) {
    if e.mem.u8(AUTO_VIEW) == 0 {
        return;
    }
    let guard = word(e, AUTO_FAR_GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(AUTO_FAR_GUARD, guard | 1);
        let far = far_distance_of(e, this.addr());
        e.mem.set_u32(AUTO_FAR, far.to_bits());
    }
    if float_precision() {
        view_distance_body::<f32>(e, this.addr(), frame_time.to_bits());
    } else {
        view_distance_body::<f64>(e, this.addr(), frame_time.to_bits());
    }
}

/// Whether a distance leaves the compare with the `double` 0.0 on its "above" side: above it, or a
/// NaN (the x87 compare is unordered).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
fn above_or_unordered(value: f32, threshold: f64) -> bool {
    !(f64::from(value) <= threshold)
}

/// The interior cell's distance, when there is a cell and the test of the `TES`'s +0x68 object
/// (`00476c90`) answers 1.
fn interior_distance(e: &mut Engine, tes: u32) -> Option<f32> {
    if tes == 0 || word(e, tes + TES_INTERIOR) == 0 {
        return None;
    }
    let object = word(e, tes + TES_68);
    if typed_call!(
        crate::scene::FAMILY,
        0x0047_6c90,
        crate::scene::frame::word_at_f8(e, Ptr::new(object))
    ) != 1
    {
        return None;
    }
    let cell = word(e, tes + TES_INTERIOR);
    Some(e.call(CELL_DISTANCE, &args![cell]).f32())
}

/// A setting's value as the exe copies it.
fn setting(e: &Engine, value: u32) -> f32 {
    f32::from_bits(moved(e, value))
}

// Typed from 008786b0
/// `SceneGraph::GetFarDistance` (Xbox PDB, `thiscall`): the fixed 20480 (`01083c64`) for a menu
/// scene graph. Otherwise, when the `TES` has a world space whose terrain manager has its word +4
/// clear, the far distance mixed from the settings (`004b3ab0(min, d, 0, 1, pct)`, with `d` the
/// interior cell's distance when it is above 0 or NaN and not above `fNoLODFarDistanceMax`, else that
/// setting); in every other case the default (`010c26d8`), or the interior cell's distance when it is
/// above 0 or NaN and not above the default.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag tests.
pub fn game_far_distance(e: &mut Engine, this: Ptr) -> f32 {
    if e.mem.u8(this.addr() + MENU) != 0 {
        return f32::from_bits(moved(e, MENU_FAR));
    }
    let tes = word(e, TES);
    let zero = e.global::<f64>(ZERO);
    let mut mixed = false;
    if tes != 0 {
        let world_space = word(e, tes + TES_WORLD_SPACE);
        if world_space != 0 {
            let terrain = e.call(TERRAIN_MANAGER, &args![world_space]).u32();
            mixed = word(e, terrain + 4) == 0;
        }
    }
    if !mixed {
        let default = f32::from_bits(moved(e, GAME_DEFAULT_FAR));
        return match interior_distance(e, tes) {
            Some(d) if above_or_unordered(d, zero) && !(default < d) => d,
            _ => default,
        };
    }
    let d = match interior_distance(e, tes) {
        Some(d) if above_or_unordered(d, zero) && !(setting(e, FAR_MAX) < d) => d,
        _ => setting(e, FAR_MAX),
    };
    let pct = setting(e, FAR_PCT);
    let min = setting(e, FAR_MIN);
    typed_call!(
        scene::FAMILY,
        0x004b_3ab0,
        scene::maths::lerp(e, min, d, 0.0, 1.0, pct)
    )
}
