//! `NiBillboardNode` (Xbox PDB) in the visibility walk and the update: the node turned to face the
//! culler's camera before its children are walked (`RotateToCamera`, the hottest translated function
//! the street's set-up had left: 21 of 14,390 main-thread samples, MEASURED 2026-11-20 on nov20a),
//! the camera frame its modes 3 and 4 build, and its world bound.
//!
//! The rotation's arithmetic is written once over [`Real`]: the exe's at the running thread's
//! precision. The transform and matrix products, the division by the world scale, the angle and the
//! square roots are the dispatch, CRT and extra-data families' typed functions, called with the
//! exe's stack frame (their results land in the locals the children's update record sits beside);
//! the vector product and the unit cross product (`004b3ae0`, `0053d1a0`) stay translated, by
//! address; a child's update goes through the scene family's slot dispatch.

use super::FAMILY;
use crate::native::{float_precision, Real};
use crate::{crt, dispatch, scene};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiAVObject`'s parent (+0x18), world bound (+0x20), local transform (+0x34), world rotation
/// (+0x68), translation (+0x8c) and scale (+0x98); `NiNode`'s child block (+0xa0), its size (+0xa6)
/// and used count (+0xa8); the billboard's flags (+0xac, 16 bits: the mode in bits 0-2, bit 3 passed
/// down) and saved time (+0xb0).
const PARENT: u32 = 0x18;
const WORLD_BOUND: u32 = 0x20;
const LOCAL: u32 = 0x34;
const ROTATE: u32 = 0x68;
const TRANSLATE: u32 = 0x8c;
const SCALE: u32 = 0x98;
const CHILDREN: u32 = 0xa0;
const CHILDREN_SIZE: u32 = 0xa6;
const CHILDREN_USED: u32 = 0xa8;
const FLAGS: u32 = 0xac;
const TIME: u32 = 0xb0;
/// The bound pool, its allocation (`thiscall(pool, size)`, called by address: overridable) and the
/// object's bound setter (slot 0x78).
const BOUND_POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const SLOT_SET_BOUND: u32 = 0x78;
/// `NiPoint3::ZERO`, the new bound's centre.
const POINT_ZERO: u32 = 0x011f_426c;
/// The float the camera's squared distance must reach (`01017d00`) and the double the direction's
/// dot with the camera's forward axis must be under to turn it (`0109deb0`).
const NEAR_SQUARED: u32 = 0x0101_7d00;
const ALIGNED: u32 = 0x0109_deb0;
/// The floats the turn's lengths are compared with (`010959f4`, `0109deb8`) and the matrix the
/// rotation starts from (`011a9448`).
const MIN_LENGTH_A: u32 = 0x0109_59f4;
const MIN_LENGTH_B: u32 = 0x0109_deb8;
const START_MATRIX: u32 = 0x011a_9448;
/// `NiPoint3::UnitCross` (`0053d1a0`, `thiscall(this, out, other)`): translated, by address (`NiPoint3
/// * NiMatrix3`, `004b3ae0`, is the scene family's [`scene::maths::row_times`]).
const UNIT_CROSS: u32 = 0x0053_d1a0;

/// `count` words from `from` to `to` (`REP MOVSD` or word moves: no float is quieted).
fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for i in 0..count {
        let w = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), w);
    }
}

/// A float moved through the x87 stack (`FLD`/`FSTP`): a signalling NaN arrives quiet.
#[inline(always)]
fn move_float(e: &mut Engine, from: u32, to: u32) {
    let w = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, w);
}

/// A float negated through the x87 stack (`FLD`, `FCHS`, `FSTP`).
#[inline(always)]
fn move_negated(e: &mut Engine, from: u32, to: u32) {
    let w = x87_quiet_bits(e.mem.u32(from)) ^ 0x8000_0000;
    e.mem.set_u32(to, w);
}

/// `00ec6040` (the CRT's square root of `ST0`) of a sum stored as a float, the root stored as a
/// float: its bits.
fn root_bits<R: Real>(e: &mut Engine, sum: R) -> u32 {
    let stored = f32::from_bits(sum.store());
    let root = typed_call!(
        crt::FAMILY,
        0x00ec_6040,
        crt::math::ci_sqrt(e, f64::from(stored))
    );
    R::narrow(root).store()
}

// Typed from 00a7e630
/// `NiBillboardNode::UpdateWorldBound` (`thiscall(this)`): nothing without children in use. Without
/// a world bound one comes from the bound pool (slot 0x78), centred at `NiPoint3::ZERO` with radius
/// 0. Then the bound is centred on the world translation (moved as words) and its radius grows by
/// the distance the centre moved: `sqrt((dx^2 + dy^2) + dz^2)` (`00ec6040`), each difference stored as
/// a float. One operation on two floats at a time but the squared sum, which is over [`Real`].
pub fn update_world_bound(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u16(t + CHILDREN_USED) == 0 {
        return;
    }
    if e.mem.u32(t + WORLD_BOUND) == 0 {
        let block = e.call(POOL_ALLOCATE, &args![BOUND_POOL, 0x10u32]).u32();
        e.vcall(t, SLOT_SET_BOUND, &args![block]);
        let bound = e.mem.u32(t + WORLD_BOUND);
        copy_words(e, POINT_ZERO, bound, 2);
        e.mem.set_u32(bound + 0xc, 0);
        copy_words(e, POINT_ZERO + 8, bound + 8, 1);
    }
    let bound = e.mem.u32(t + WORLD_BOUND);
    let moved: [f32; 3] = [0u32, 4, 8].map(|k| {
        f32::from_bits(e.mem.u32(bound + k)) - f32::from_bits(e.mem.u32(t + TRANSLATE + k))
    });
    let radius = f32::from_bits(x87_quiet_bits(e.mem.u32(bound + 0xc)));
    copy_words(e, t + TRANSLATE, bound, 3);
    let bits = moved.map(f32::to_bits);
    let length = if float_precision() {
        moved_length::<f32>(e, bits)
    } else {
        moved_length::<f64>(e, bits)
    };
    let grown = f32::from_bits(length) + radius;
    e.mem.set_u32(bound + 0xc, grown.to_bits());
}

/// The length of the move `d`: `(d0 d0 + d1 d1) + d2 d2` stored, its root stored.
fn moved_length<R: Real>(e: &mut Engine, d: [u32; 3]) -> u32 {
    let [x, y, z] = d.map(R::load);
    root_bits(e, (x * x + y * y) + z * z)
}

// Typed from 00a7dc40
/// `stdcall(camera, position, forward, up, right)`: false when the squared distance from `position`
/// to the camera's world translation is under the float at `01017d00` (ordered). Otherwise the
/// direction `d` to the camera is made a unit (`004a0c10`); `forward` is the camera's first rotation
/// column negated, `up` and `right` its second and third; when `forward . d` is under the double at
/// `0109deb0` they are turned onto `d`: the axis `d x forward` made a unit (`0053d1a0`), the angle
/// its clamped arc cosine (`00a58510`), the rotation `004168a0`, `forward` becomes `d` and `up` and
/// `right` are rotated (`004b4500`). True. The frame is the exe's: `d` at +0, the column copies at
/// +0xc, the axis at +0x18, the rotation at +0x24.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag tests.
pub fn camera_frame(
    e: &mut Engine,
    camera: Ptr,
    position: Ptr,
    forward: Ptr,
    up: Ptr,
    right: Ptr,
) -> bool {
    let (cam, pos) = (camera.addr(), position.addr());
    e.with_stack(0x48, |e, frame| {
        let f = frame.addr();
        let float = float_precision();
        let d: [u32; 3] = [0u32, 4, 8].map(|k| {
            let a = f32::from_bits(e.mem.u32(cam + TRANSLATE + k));
            (a - f32::from_bits(e.mem.u32(pos + k))).to_bits()
        });
        for (i, w) in (0u32..).zip(d) {
            e.mem.set_u32(f + 4 * i, w);
        }
        let distance = if float {
            squared::<f32>(d)
        } else {
            squared::<f64>(d)
        };
        let near: f32 = e.global(NEAR_SQUARED);
        if f32::from_bits(distance) < near {
            return false;
        }
        typed_call!(
            dispatch::FAMILY,
            0x004a_0c10,
            dispatch::math::normalize(e, frame.cast())
        );
        let out = forward.addr();
        for (i, at) in (0u32..).zip([0x68u32, 0x74, 0x80]) {
            move_float(e, cam + at, f + 0xc + 4 * i);
        }
        for i in 0..3 {
            move_negated(e, f + 0xc + 4 * i, out + 4 * i);
        }
        for (to, columns) in [
            (up.addr(), [0x6cu32, 0x78, 0x84]),
            (right.addr(), [0x70, 0x7c, 0x88]),
        ] {
            for (i, at) in (0u32..).zip(columns) {
                move_float(e, cam + at, to + 4 * i);
            }
        }
        let a = [0, 4, 8].map(|k| e.mem.u32(out + k));
        let b = [0, 4, 8].map(|k| e.mem.u32(f + k));
        let dot = if float {
            facing::<f32>(a, b)
        } else {
            facing::<f64>(a, b)
        };
        let aligned: f64 = e.global(ALIGNED);
        if !(f64::from(f32::from_bits(dot)) < aligned) {
            return true;
        }
        let axis = f + 0x18;
        e.call(UNIT_CROSS, &args![frame, axis, forward]);
        let angle = typed_call!(
            dispatch::FAMILY,
            0x00a5_8510,
            dispatch::math::clamped_acos(e, f32::from_bits(x87_quiet_bits(dot)))
        );
        let words = [0, 4, 8].map(|k| x87_quiet_bits(e.mem.u32(axis + k)));
        let matrix = f + 0x24;
        let [x, y, z] = words.map(f32::from_bits);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_68a0,
            crate::extra_data::records::rotation_matrix(e, matrix, angle, x, y, z)
        );
        copy_words(e, f, out, 3);
        for to in [up.addr(), right.addr()] {
            let rotated = typed_call!(
                dispatch::FAMILY,
                0x004b_4500,
                dispatch::math::rotate(e, Ptr::new(matrix), Ptr::new(axis), Ptr::new(to))
            );
            copy_words(e, rotated.addr(), to, 3);
        }
        true
    })
}

/// `(d0 d0 + d1 d1) + d2 d2`, stored.
fn squared<R: Real>(d: [u32; 3]) -> u32 {
    let [x, y, z] = d.map(R::load);
    ((x * x + y * y) + z * z).store()
}

/// `(a1 b1 + a0 b0) + a2 b2`, stored: the order the exe adds the forward axis's dot.
fn facing<R: Real>(a: [u32; 3], b: [u32; 3]) -> u32 {
    let p = |i: usize| R::load(a[i]) * R::load(b[i]);
    ((p(1) + p(0)) + p(2)).store()
}

/// The frame of `RotateToCamera` (0x140 bytes): `forward`/`direction` at +0x10, the direction's
/// difference at +0x20, `right` at +0x2c, `up` at +0x38, `M` at +0x48, the children's update record
/// at +0x6c, the vector products' outputs at +0x78 to +0xcc, the parent's world at +0xd8 and the
/// product transform at +0x10c.
struct Frame(u32);

impl Frame {
    #[inline(always)]
    fn at(&self, offset: u32) -> u32 {
        self.0 + offset
    }

    /// `M`'s element `k` (row-major).
    #[inline(always)]
    fn m(&self, k: u32) -> u32 {
        self.0 + 0x48 + 4 * k
    }
}

/// The vector at `vector` times the world rotation (`004b3ae0` into `out`), copied back over it.
fn rotate_in_place(e: &mut Engine, out: u32, vector: u32, rotation: u32) {
    let result = typed_call!(
        scene::FAMILY,
        0x004b_3ae0,
        scene::maths::row_times(e, Ptr::new(out), Ptr::new(vector), Ptr::new(rotation))
    )
    .addr();
    copy_words(e, result, vector, 3);
}

/// The camera's rotation columns into the frame's vectors: column 0 negated into `negated`, column
/// 1 into `second`, column 2 into `third`, each moved through the x87 stack.
fn camera_columns(e: &mut Engine, camera: u32, negated: u32, second: u32, third: u32) {
    for (i, row) in (0u32..).zip([0x68u32, 0x74, 0x80]) {
        let i = 4 * i;
        move_negated(e, camera + row, negated + i);
        move_float(e, camera + row + 4, second + i);
        move_float(e, camera + row + 8, third + i);
    }
}

/// The direction from the node to the camera (each difference stored as a float into `delta`),
/// times the world rotation (`004b3ae0` into `scratch`), divided by the world scale (`0053d280`)
/// into `out`.
fn camera_direction(e: &mut Engine, me: u32, camera: u32, delta: u32, scratch: u32, out: u32) {
    for i in 0..3u32 {
        let k = 4 * i;
        let a = f32::from_bits(e.mem.u32(camera + TRANSLATE + k));
        let d = a - f32::from_bits(e.mem.u32(me + TRANSLATE + k));
        e.mem.set_u32(delta + k, d.to_bits());
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(me + SCALE)));
    let rotated = typed_call!(
        scene::FAMILY,
        0x004b_3ae0,
        scene::maths::row_times(e, Ptr::new(scratch), Ptr::new(delta), Ptr::new(me + ROTATE))
    )
    .cast();
    typed_call!(
        dispatch::FAMILY,
        0x0053_d280,
        dispatch::math::divided(e, rotated, Ptr::new(out), scale)
    );
}

/// Modes 0 and 3: with `forward` (+0x10), `up` (+0x38) and `right` (+0x2c) in the node's frame, `M`'s
/// first two columns are `right` and `up` turned about `forward` so that `up` lies in the y-z plane
/// (by the inverse length of `(up.y, right.y)`, when above the float at `010959f4`), or both
/// negated; its third column is `forward`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag tests.
fn facing_columns<R: Real>(e: &mut Engine, o: &Frame) {
    let ld = |e: &Engine, offset: u32| R::load(e.mem.u32(o.at(offset)));
    let (b1, c1) = (ld(e, 0x3c), ld(e, 0x30));
    let length = R::load(root_bits(e, b1 * b1 + c1 * c1));
    let limit = R::load(e.mem.u32(MIN_LENGTH_A));
    if length > limit {
        let inverse = R::load((R::ONE / length).store());
        let p = R::load((inverse * b1).store());
        let q = R::load((inverse * -c1).store());
        let (b0, b2) = (ld(e, 0x38), ld(e, 0x40));
        let (c0, c2) = (ld(e, 0x2c), ld(e, 0x34));
        let put = |k: u32, v: R| e.mem.set_u32(o.m(k), v.store());
        put(0, c0 * p + b0 * q);
        put(3, q * b1 + p * c1);
        put(6, b2 * q + c2 * p);
        put(1, b0 * p - c0 * q);
        put(4, b1 * p - c1 * q);
        put(7, p * b2 - q * c2);
    } else {
        for (from, k) in [
            (0x2c, 0),
            (0x30, 3),
            (0x34, 6),
            (0x38, 1),
            (0x3c, 4),
            (0x40, 7),
        ] {
            move_negated(e, o.at(from), o.m(k));
        }
    }
    for (from, k) in [(0x10, 2), (0x14, 5), (0x18, 8)] {
        move_float(e, o.at(from), o.m(k));
    }
}

/// Modes 1 and 5: the direction (+0x10) made a unit in the plane of its components `first` and `x`
/// (+0x18 and +0x10 for mode 1, a turn about y; +0x14 and +0x10 for mode 5, about z) when its length
/// there is at least the float at `0109deb8` (NaN too); answers that unit's `(first, x)`, or `None`.
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe's flag tests.
fn turn<R: Real>(e: &mut Engine, o: &Frame, first: u32) -> Option<(u32, u32)> {
    let (a, x) = (
        R::load(e.mem.u32(o.at(first))),
        R::load(e.mem.u32(o.at(0x10))),
    );
    let length = R::load(root_bits(e, a * a + x * x));
    if length < R::load(e.mem.u32(MIN_LENGTH_B)) {
        return None;
    }
    let inverse = R::load((R::ONE / length).store());
    let x = (x * inverse).store();
    e.mem.set_u32(o.at(0x10), x);
    let a = (inverse * R::load(e.mem.u32(o.at(first)))).store();
    e.mem.set_u32(o.at(first), a);
    Some((a, x))
}

// Typed from 00a7de40
/// `NiBillboardNode::RotateToCamera` (`thiscall(this, camera)`): the world transform becomes the
/// parent's (identity without a parent, `00a86bf0`) times the local one (`0062c250`); then a rotation
/// `M` (from the matrix at `011a9448`) is built by the mode (flag bits 0-2) from the camera's
/// rotation columns or its direction, taken into the node's frame (`004b3ae0`): 0 and 3 (3 through
/// [`camera_frame`], which can leave `M`) [`facing_columns`]; 1 a turn about y, 5 the world rotation
/// reset to identity and a turn about z ([`turn`]); 2 and 4 (4 through [`camera_frame`]) the three
/// vectors as `M`'s columns; other modes leave `M`. The world rotation becomes itself times `M`
/// (`0043f8d0`), and each child's `UpdateDownwardPass` (slot 0xa4, the children's array and size
/// read for each) gets an update record of the saved time, flag bit 3 and four zero bytes, and 0.
pub fn rotate_to_camera(e: &mut Engine, this: Ptr, camera: Ptr) {
    let me = this.addr();
    let cam = camera.addr();
    let rotation = me + ROTATE;
    e.with_stack(0x140, |e, frame| {
        let o = Frame(frame.addr());
        let parent = e.mem.u32(me + PARENT);
        if parent != 0 {
            copy_words(e, parent + ROTATE, o.at(0xd8), 13);
        } else {
            typed_call!(
                dispatch::FAMILY,
                0x00a8_6bf0,
                dispatch::math::make_identity(e, Ptr::new(o.at(0xd8)))
            );
        }
        let world = typed_call!(
            dispatch::FAMILY,
            0x0062_c250,
            dispatch::math::compose(
                e,
                Ptr::new(o.at(0xd8)),
                Ptr::new(o.at(0x10c)),
                Ptr::new(me + LOCAL)
            )
        );
        let mode = e.mem.u16(me + FLAGS) & 7;
        copy_words(e, world.addr(), rotation, 13);
        copy_words(e, START_MATRIX, o.m(0), 9);
        let float = float_precision();
        match mode {
            0 | 3 => {
                let built = if mode == 3 {
                    let at = |k: u32| Ptr::new(o.at(k));
                    typed_call!(
                        FAMILY,
                        0x00a7_dc40,
                        camera_frame(
                            e,
                            camera,
                            Ptr::new(me + TRANSLATE),
                            at(0x10),
                            at(0x38),
                            at(0x2c)
                        )
                    )
                } else {
                    camera_columns(e, cam, o.at(0x10), o.at(0x38), o.at(0x2c));
                    true
                };
                if built {
                    rotate_in_place(e, o.at(0xb4), o.at(0x10), rotation);
                    rotate_in_place(e, o.at(0x78), o.at(0x38), rotation);
                    rotate_in_place(e, o.at(0x90), o.at(0x2c), rotation);
                    if float {
                        facing_columns::<f32>(e, &o);
                    } else {
                        facing_columns::<f64>(e, &o);
                    }
                }
            }
            1 => {
                camera_direction(e, me, cam, o.at(0x20), o.at(0xc0), o.at(0x10));
                let unit = if float {
                    turn::<f32>(e, &o, 0x18)
                } else {
                    turn::<f64>(e, &o, 0x18)
                };
                if let Some((z, x)) = unit {
                    let negated = x87_quiet_bits(x) ^ 0x8000_0000;
                    for (k, w) in [(0, z), (3, 0), (6, negated), (1, 0), (4, 0x3f80_0000)] {
                        e.mem.set_u32(o.m(k), w);
                    }
                    for (k, w) in [(7, 0), (5, 0), (2, x), (8, z)] {
                        e.mem.set_u32(o.m(k), w);
                    }
                }
            }
            2 | 4 => {
                let built = if mode == 4 {
                    let at = |k: u32| Ptr::new(o.at(k));
                    typed_call!(
                        FAMILY,
                        0x00a7_dc40,
                        camera_frame(
                            e,
                            camera,
                            Ptr::new(me + TRANSLATE),
                            at(0x2c),
                            at(0x38),
                            at(0x10)
                        )
                    )
                } else {
                    camera_columns(e, cam, o.at(0x2c), o.at(0x38), o.at(0x10));
                    true
                };
                if built {
                    rotate_in_place(e, o.at(0xa8), o.at(0x2c), rotation);
                    rotate_in_place(e, o.at(0xcc), o.at(0x38), rotation);
                    rotate_in_place(e, o.at(0x84), o.at(0x10), rotation);
                    for (from, k) in [
                        (0x10, 0),
                        (0x14, 3),
                        (0x18, 6),
                        (0x38, 1),
                        (0x3c, 4),
                        (0x40, 7),
                        (0x2c, 2),
                        (0x30, 5),
                        (0x34, 8),
                    ] {
                        move_float(e, o.at(from), o.m(k));
                    }
                }
            }
            5 => {
                for (k, w) in (0u32..).zip([1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]) {
                    e.mem.set_u32(rotation + 4 * k, w.to_bits());
                }
                camera_direction(e, me, cam, o.at(0x20), o.at(0x9c), o.at(0x10));
                let unit = if float {
                    turn::<f32>(e, &o, 0x14)
                } else {
                    turn::<f64>(e, &o, 0x14)
                };
                if let Some((y, x)) = unit {
                    let negated = x87_quiet_bits(y) ^ 0x8000_0000;
                    for (k, w) in [(0, negated), (3, x), (6, 0), (7, 0), (2, 0)] {
                        e.mem.set_u32(o.m(k), w);
                    }
                    for (k, w) in [(5, 0), (1, x), (4, y), (8, 0x3f80_0000)] {
                        e.mem.set_u32(o.m(k), w);
                    }
                }
            }
            _ => {}
        }
        let product = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(
                e,
                Ptr::new(rotation),
                Ptr::new(o.at(0x10c)),
                Ptr::new(o.m(0))
            )
        );
        let time = x87_quiet_bits(e.mem.u32(me + TIME));
        let flag = (e.mem.u8(me + FLAGS) >> 3) & 1;
        copy_words(e, product.addr(), rotation, 9);
        let record = o.at(0x6c);
        e.mem.set_u32(record, time);
        e.mem.set_u8(record + 4, flag);
        e.mem.set_u32(record + 5, 0);
        if e.mem.u16(me + CHILDREN_SIZE) != 0 {
            let mut i = 0u32;
            loop {
                let child = e.mem.u32(e.mem.u32(me + CHILDREN).wrapping_add(4 * i));
                if child != 0 {
                    scene::walk::downward(e, child, record, 0);
                }
                i += 1;
                if i >= u32::from(e.mem.u16(me + CHILDREN_SIZE)) {
                    break;
                }
            }
        }
    });
}
