//! The constraint solver's main loop, `hkSolveConstraints` (`00d8d030`), once per simulation island
//! and step: the solver elements' set-up, then for each iteration the sub-steps over the Jacobian
//! schema (every contact point, friction pair, limit and motor row of the island, each row's
//! impulse applied to the velocities of the two bodies it joins) and the elements' integration.
//!
//! The translation runs the exe's machine code instruction by instruction (`SolverMachine`); this is
//! the same work in plain Rust: one function per record type, the rows' dot products and impulses
//! as vector maths, the exe's small vector callees (`00c6ccc0`, `00c6cce0`, `00891060`,
//! `005dbf20`, `hkVector4::setMul3`) done in place, the byte table the accumulators advance by
//! read once per row, the chain solvers (`00d893a0`, `00d89690`, `00d8a3a0`) and the license
//! check (`00df22f0`) by address.
//!
//! An element (`0x80` bytes) holds its type byte at `+0`, its damping entry index at `+4`, its
//! inverse mass for the gravity at `+8`, the linear velocity at `+0x10`, the angular velocity at
//! `+0x20`, the inverse inertia with the inverse mass in the last lane at `+0x30` and the two
//! pseudo velocities at `+0x40` and `+0x50`. A row starts with its type byte (the low byte of its
//! first float).
//!
//! Floats: the SSE parts in `f32` lane by lane in the exe's order (each dot product is the three
//! products' lanes summed `z + (y + x)`); the x87 parts (the 2x2 and 3x3 solves of the contact
//! pairs and triples, the friction clamps, the limits with position correction, the motors'
//! bounds, the time step products) at the running thread's precision ([`Real`]), with a float
//! store wherever the exe stores one. The solver runs on the Havok threads and on main.

use super::maths::{self, Vec4};
use crate::crt;
use crate::native::Real;
use engine_core::{args, typed_call, Engine};

/// The license flag (`01269204`) and the check that sets it (`hkpProcessFlyingColors`).
const LICENSE_FLAG: u32 = 0x0126_9204;
const LICENSE_CHECK: u32 = 0x00df_22f0;
/// The number of accumulator floats each record type uses (`011b9434`, one byte a type).
const ACCUMULATOR_TABLE: u32 = 0x011b_9434;
/// The chain solvers: stiff spring (record 29), ball and socket (30), powered (31).
const STIFF_SPRING_CHAIN: u32 = 0x00d8_93a0;
const BALL_AND_SOCKET_CHAIN: u32 = 0x00d8_9690;
const POWERED_CHAIN: u32 = 0x00d8_a3a0;
/// The vector bad velocities are reset to (`01268370`) and the acceleration elements of types 1
/// and 2 integrate (`01267e30`), both in `.data`.
const RESET_VELOCITY: u32 = 0x0126_8370;
const CONSTANT_ACCELERATION: u32 = 0x0126_7e30;
/// The velocity check's limit (`010d3da0`, `1e6` in each lane).
const VELOCITY_LIMIT: f32 = 1.0e6;

/// An element's vectors.
const LINEAR: u32 = 0x10;
const ANGULAR: u32 = 0x20;
const INVERSE: u32 = 0x30;
const PSEUDO_LINEAR: u32 = 0x40;
const PSEUDO_ANGULAR: u32 = 0x50;

fn ld(e: &Engine, at: u32) -> Vec4 {
    maths::load(e, at)
}

fn st(e: &mut Engine, at: u32, v: Vec4) {
    maths::store(e, at, v);
}

fn fl(e: &Engine, at: u32) -> f32 {
    e.mem.f32(at)
}

fn add(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] + b[lane])
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] - b[lane])
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    core::array::from_fn(|lane| a[lane] * b[lane])
}

fn splat(x: f32) -> Vec4 {
    [x; 4]
}

/// The horizontal sum of three lanes as the exe adds them: `z + (y + x)`.
fn hsum(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

/// One lane of `MAXPS a, b`: `a` when it is greater, else `b` (also for a NaN or equal zeros).
fn max_lane(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

/// One lane of `MINPS a, b`: `a` when it is less, else `b`.
fn min_lane(a: f32, b: f32) -> f32 {
    if a < b {
        a
    } else {
        b
    }
}

/// A float into the x87 at the thread's precision.
fn x<R: Real>(value: f32) -> R {
    R::load(value.to_bits())
}

/// `FSTP dword`: the x87 value rounded to a float.
fn f<R: Real>(value: R) -> f32 {
    f32::from_bits(value.store())
}

/// The row's velocity error: lane by lane `(B's angular * ang_b + A's angular * ang_a) + (A's
/// linear - B's linear) * lin`, summed.
fn velocity(e: &Engine, a: u32, b: u32, lin: u32, ang_a: u32, ang_b: u32) -> f32 {
    let dv = sub(ld(e, a + LINEAR), ld(e, b + LINEAR));
    let angular = add(
        mul(ld(e, b + ANGULAR), ld(e, ang_b)),
        mul(ld(e, a + ANGULAR), ld(e, ang_a)),
    );
    hsum(add(angular, mul(dv, ld(e, lin))))
}

/// An angular row's velocity: lane by lane `B's angular * ang_b + A's angular * ang_a`, summed.
fn angular_velocity(e: &Engine, a: u32, b: u32, ang_a: u32, ang_b: u32) -> f32 {
    hsum(add(
        mul(ld(e, b + ANGULAR), ld(e, ang_b)),
        mul(ld(e, a + ANGULAR), ld(e, ang_a)),
    ))
}

/// The impulse `impulse` along a row: each body's inverse inertia (inverse mass last) times the
/// impulse, A's linear velocity plus the row's linear part times A's share, B's minus B's share,
/// each angular velocity plus its scaled inertia times its angular part. Loads and stores in the
/// exe's order (A's linear, B's linear, A's angular, B's angular), so one body as both sides comes
/// out as the exe's.
fn apply(e: &mut Engine, a: u32, b: u32, lin: u32, ang_a: u32, ang_b: u32, impulse: f32) {
    apply_split(e, a, b, [lin, lin], ang_a, ang_b, impulse);
}

/// [`apply`] with separate linear parts for A and B (record type 11).
fn apply_split(
    e: &mut Engine,
    a: u32,
    b: u32,
    lin: [u32; 2],
    ang_a: u32,
    ang_b: u32,
    impulse: f32,
) {
    let s = splat(impulse);
    let share_a = mul(ld(e, a + INVERSE), s);
    let share_b = mul(ld(e, b + INVERSE), s);
    let lin_a = mul(ld(e, lin[0]), splat(share_a[3]));
    let lin_b = mul(ld(e, lin[1]), splat(share_b[3]));
    let v = add(ld(e, a + LINEAR), lin_a);
    st(e, a + LINEAR, v);
    let v = sub(ld(e, b + LINEAR), lin_b);
    st(e, b + LINEAR, v);
    apply_angular_shares(e, a, b, ang_a, ang_b, share_a, share_b);
}

/// The angular half of an impulse: each angular velocity plus its body's scaled inertia times the
/// row's angular part.
fn apply_angular(e: &mut Engine, a: u32, b: u32, ang_a: u32, ang_b: u32, impulse: f32) {
    let s = splat(impulse);
    let share_a = mul(ld(e, a + INVERSE), s);
    let share_b = mul(ld(e, b + INVERSE), s);
    apply_angular_shares(e, a, b, ang_a, ang_b, share_a, share_b);
}

fn apply_angular_shares(
    e: &mut Engine,
    a: u32,
    b: u32,
    ang_a: u32,
    ang_b: u32,
    share_a: Vec4,
    share_b: Vec4,
) {
    let v = add(ld(e, a + ANGULAR), mul(share_a, ld(e, ang_a)));
    st(e, a + ANGULAR, v);
    let v = add(ld(e, b + ANGULAR), mul(share_b, ld(e, ang_b)));
    st(e, b + ANGULAR, v);
}

/// `*at += value` (`ADDSS`).
fn accumulate(e: &mut Engine, at: u32, value: f32) {
    let sum = fl(e, at) + value;
    e.mem.set_f32(at, sum);
}

/// What one solve keeps across the rows: the parameter block, the elements, the gravity vector
/// (`solver_info + 0x10`, read at the start), and the eight-byte block the chain solvers get (the
/// iteration number, then `1.0` in an iteration's first sub-step and `0.0` after).
struct Solve {
    info: u32,
    elements: u32,
    gravity: Vec4,
    block: u32,
}

impl Solve {
    fn iteration(&self, e: &Engine) -> i32 {
        e.mem.i32(self.block)
    }

    fn sub_step_factor(&self, e: &Engine) -> f32 {
        fl(e, self.block + 4)
    }
}

// Typed from 00d8d030
/// `hkSolveConstraints` (engine map; cdecl `(solver_info, schema, elements, accumulators)`):
/// answers `0` when the license flag stays clear after its check, else `1` after the iterations
/// (`solver_info + 0x114`, none when not above 0), each made of `solver_info + 0x118` sub-steps
/// over the schema (at least one) and one integration pass over the elements.
pub fn solve_constraints(
    e: &mut Engine,
    info: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
) -> u32 {
    if e.mem.u8(LICENSE_FLAG) == 0 {
        e.call(LICENSE_CHECK, &args![LICENSE_FLAG]);
        if e.mem.u8(LICENSE_FLAG) == 0 {
            return 0;
        }
    }
    let gravity = ld(e, info + 0x10);
    prepare_elements(e, elements, gravity);
    e.with_stack(0x10, |e, stack| {
        let solve = Solve {
            info,
            elements,
            gravity,
            block: stack.addr(),
        };
        at_precision!(iterations::<R>(e, &solve, schema, accumulators));
    });
    1
}

/// The elements' set-up: every element's pseudo velocities cleared; a type 0 element's linear
/// velocity plus its inverse mass times the gravity. Type 3 ends the walk.
fn prepare_elements(e: &mut Engine, elements: u32, gravity: Vec4) {
    let mut element = elements;
    while element != u32::MAX {
        match e.mem.u8(element) {
            0 => {
                let factor = fl(e, element + 8);
                st(e, element + PSEUDO_LINEAR, [0.0; 4]);
                st(e, element + PSEUDO_ANGULAR, [0.0; 4]);
                let v = add(ld(e, element + LINEAR), mul(splat(factor), gravity));
                st(e, element + LINEAR, v);
            }
            1 | 2 => {
                st(e, element + PSEUDO_LINEAR, [0.0; 4]);
                st(e, element + PSEUDO_ANGULAR, [0.0; 4]);
            }
            3 => return,
            kind => panic!("hkSolveConstraints: element type {kind} (INT3 at 00d8d0fe)"),
        }
        element = element.wrapping_add(0x80);
    }
}

fn iterations<R: Real>(e: &mut Engine, solve: &Solve, schema: u32, accumulators: u32) {
    let info = solve.info;
    let scale = f(x::<R>(fl(e, info + 0x120)) * x::<R>(fl(e, info + 0x40)));
    if e.mem.i32(info + 0x114) <= 0 {
        return;
    }
    let mut iteration = 0i32;
    loop {
        e.mem.set_i32(solve.block, iteration);
        e.mem.set_f32(solve.block + 4, 1.0);
        let mut left = e.mem.i32(info + 0x118);
        loop {
            sub_step::<R>(e, solve, schema, accumulators);
            left = left.wrapping_sub(1);
            e.mem.set_f32(solve.block + 4, 0.0);
            if left <= 0 {
                break;
            }
        }
        let last = iteration == e.mem.i32(info + 0x114).wrapping_sub(1);
        integrate(e, solve, last, splat(scale));
        iteration += 1;
        if iteration >= e.mem.i32(info + 0x114) {
            return;
        }
    }
}

/// The bodies a type 1 record selects: the elements at its 16-bit indices `+4` and `+6`.
fn select(e: &Engine, elements: u32, record: u32) -> (u32, u32) {
    let index = |offset: u32| u32::from(e.mem.u16(record + offset)) << 7;
    (
        elements.wrapping_add(index(4)),
        elements.wrapping_add(index(6)),
    )
}

/// The accumulator floats a row of the type at `row` uses.
fn table(e: &Engine, row: u32) -> u32 {
    let kind = e.mem.i8(row) as u32;
    4 * u32::from(e.mem.u8(ACCUMULATOR_TABLE.wrapping_add(kind)))
}

/// One walk over the schema. The first record selects the bodies whatever its type (unless it
/// is the end); every later one by its type: `0` ends the walk, `1` selects the bodies, `2` skips
/// the bytes at `+4`, `3` skips `0x10` bytes, `5` to `27` are rows, `29` to `31` the chains;
/// anything else is a breakpoint in the exe (a panic here).
fn sub_step<R: Real>(e: &mut Engine, solve: &Solve, schema: u32, accumulators: u32) {
    let mut row = schema;
    let mut acc = accumulators;
    if e.mem.u8(row) == 0 {
        return;
    }
    let (mut a, mut b) = select(e, solve.elements, row);
    row += 0x10;
    loop {
        let kind = e.mem.i8(row) as i32 as u32;
        let (size, used) = match kind {
            0 => return,
            1 => {
                (a, b) = select(e, solve.elements, row);
                (0x10, 0)
            }
            2 => (e.mem.u32(row + 4), 0),
            3 => (0x10, 0),
            5 => {
                one_dimensional(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            6 => {
                limited(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            7 => {
                position_corrected::<R>(e, solve, a, b, row, acc);
                (0x40, table(e, row))
            }
            8 => {
                two_limits::<R>(e, a, b, row, acc);
                (0x40, table(e, row))
            }
            9 => {
                friction::<R>(e, a, b, row, acc);
                (0x40, table(e, row))
            }
            10 => {
                motor::<R>(e, solve, a, b, row, acc);
                (0x50, table(e, row))
            }
            11 => {
                split_linear(e, a, b, row, acc);
                (0x40, 4)
            }
            12 => {
                angular(e, a, b, row, acc);
                (0x20, table(e, row))
            }
            13 => {
                angular_limits::<R>(e, solve, a, b, row, acc);
                (0x30, table(e, row))
            }
            14 => {
                angular_friction::<R>(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            15 => {
                angular_motor::<R>(e, solve, a, b, row, acc);
                (0x40, table(e, row))
            }
            16 | 17 => {
                one_sided(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            18 | 19 => {
                two_sided(e, a, b, row, acc);
                (0x30, table(e, row))
            }
            20 | 21 => {
                contact_pair::<R>(e, a, b, row, acc);
                (0x70, 8)
            }
            22 => {
                friction_2d::<R>(e, a, b, row, acc);
                (0x70, 0xc)
            }
            23 => {
                friction_3d::<R>(e, a, b, row, acc);
                (0x90, 0x10)
            }
            24 => {
                angular_friction_2d::<R>(e, a, b, row, acc);
                (0x50, table(e, row))
            }
            25 => {
                let v = ld(e, row);
                st(e, a + INVERSE, v);
                let v = ld(e, row + 0x10);
                st(e, b + INVERSE, v);
                (0x20, 0)
            }
            26 => {
                velocity_change::<R>(e, solve, a, b, row);
                (0x20, 0)
            }
            27 => {
                angular_to_linear(e, a, b, row);
                (0x60, 0)
            }
            29 => {
                chain(e, solve, STIFF_SPRING_CHAIN, row, acc);
                (e.mem.u32(row + 4), 4 * u32::from(e.mem.u16(row + 2)))
            }
            30 => {
                chain(e, solve, BALL_AND_SOCKET_CHAIN, row, acc);
                (e.mem.u32(row + 4), 12 * u32::from(e.mem.u16(row + 2)))
            }
            31 => {
                chain(e, solve, POWERED_CHAIN, row, acc);
                (e.mem.u32(row + 0x10), 24 * u32::from(e.mem.u16(row + 4)))
            }
            _ => panic!("hkSolveConstraints: record type {kind} (INT3 at 00d8f6eb)"),
        };
        row = row.wrapping_add(size);
        acc = acc.wrapping_add(used);
    }
}

/// A chain record: the chain solver by address with the parameter block, the chain block, the
/// elements, the record and the accumulators.
fn chain(e: &mut Engine, solve: &Solve, solver: u32, row: u32, acc: u32) {
    e.call(
        solver,
        &args![solve.info, solve.block, solve.elements, row, acc],
    );
}

/// Type 5, a bilateral row: `(rhs - J.v) * mass` with the right-hand side in the linear part's
/// last lane and the mass in A's angular part's, applied in full.
fn one_dimensional(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let impulse = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 6: the bilateral row's impulse kept so the accumulated impulse stays within plus and
/// minus the bound in B's angular part's last lane.
fn limited(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let accumulated = fl(e, acc);
    let bound = fl(e, row + 0x2c);
    let low = max_lane((0.0 - bound) - accumulated, candidate);
    let impulse = min_lane(bound - accumulated, low);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 16 and 17: a one-sided row (the accumulated impulse stays at or above zero).
fn one_sided(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let impulse = max_lane(0.0 - fl(e, acc), candidate);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 18 and 19: the accumulated impulse kept between zero and the bound in B's angular part's
/// last lane.
fn two_sided(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = velocity(e, a, b, row, row + 0x10, row + 0x20);
    let candidate = (fl(e, row + 0xc) - s) * fl(e, row + 0x1c);
    let accumulated = fl(e, acc);
    let low = max_lane(0.0 - accumulated, candidate);
    let impulse = min_lane(fl(e, row + 0x2c) - accumulated, low);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 11: a bilateral row with separate linear parts for A (`+0`) and B (`+0x10`) and angular
/// parts at `+0x20` and `+0x30`: `(rhs - (A's linear * JA - B's linear * JB + angular)) * mass`,
/// the right-hand side in `+0xc` and the mass in `+0x2c` (the exe's vector callees `00c6ccc0`,
/// `00891060` and `00c6cce0`, done in place).
fn split_linear(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let linear = sub(
        mul(ld(e, row), ld(e, a + LINEAR)),
        mul(ld(e, row + 0x10), ld(e, b + LINEAR)),
    );
    let angular = add(
        mul(ld(e, b + ANGULAR), ld(e, row + 0x30)),
        mul(ld(e, a + ANGULAR), ld(e, row + 0x20)),
    );
    let s = hsum(add(angular, linear));
    let impulse = (fl(e, row + 0xc) - s) * fl(e, row + 0x2c);
    apply_split(e, a, b, [row, row + 0x10], row + 0x20, row + 0x30, impulse);
    accumulate(e, acc, impulse);
}

/// Type 12: an angular row, `(rhs - J.w) * mass` (right-hand side in B's part's last lane, mass in
/// A's).
fn angular(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = angular_velocity(e, a, b, row, row + 0x10);
    let impulse = (fl(e, row + 0x1c) - s) * fl(e, row + 0xc);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

/// The pseudo velocities' share of a position-corrected row: lane by lane `factor *
/// relative + k * pseudo`, summed.
fn corrected(factor: f32, relative: Vec4, k: f32, pseudo: Vec4) -> f32 {
    hsum(add(mul(splat(factor), relative), mul(splat(k), pseudo)))
}

/// Type 7: a bilateral row with position correction: the velocities less the pseudo velocities
/// times the factor at `+0x34`, plus the pseudo velocities times `solver_info + 0x40` times the
/// tau at `+0x30`, from the tau times the right-hand side at `+0xc`; times the mass at `+0x1c`.
fn position_corrected<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let tau = fl(e, row + 0x30);
    let rhs = fl(e, row + 0xc);
    let factor = fl(e, row + 0x34);
    let dv = sub(
        sub(ld(e, a + LINEAR), ld(e, a + PSEUDO_LINEAR)),
        sub(ld(e, b + LINEAR), ld(e, b + PSEUDO_LINEAR)),
    );
    let relative = add(
        add(
            mul(
                sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
                ld(e, row + 0x20),
            ),
            mul(
                sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
                ld(e, row + 0x10),
            ),
        ),
        mul(ld(e, row), dv),
    );
    let pseudo = add(
        add(
            mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x20)),
            mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        ),
        mul(
            ld(e, row),
            sub(ld(e, a + PSEUDO_LINEAR), ld(e, b + PSEUDO_LINEAR)),
        ),
    );
    let k = f(x::<R>(fl(e, solve.info + 0x40)) * x::<R>(tau));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(rhs) - x::<R>(p));
    let impulse = d * fl(e, row + 0x1c);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 8: a row with two thresholds: `(error - low) * mass` applied when it pushes the
/// accumulated impulse above zero, then `(error - high) * mass` when it pulls it below.
fn two_limits<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let negated = -fl(e, acc);
    let mass = fl(e, row + 0x1c);
    let first = f(x::<R>(f(x::<R>(s) - x::<R>(fl(e, row + 0x30)))) * x::<R>(mass));
    if negated < first {
        apply(e, a, b, row, row + 0x10, row + 0x20, first);
        accumulate(e, acc, first);
    }
    let second = f(x::<R>(f(x::<R>(s) - x::<R>(fl(e, row + 0x34)))) * x::<R>(mass));
    if second < negated {
        apply(e, a, b, row, row + 0x10, row + 0x20, second);
        accumulate(e, acc, second);
    }
}

/// The friction clamp: the impulse `mass * error`; when its size passes the limit, it times
/// `limit / |impulse|`, and that factor goes to `factor_at` (else `1.0`).
fn clamp_friction<R: Real>(e: &mut Engine, impulse: f32, limit: f32, factor_at: u32) -> f32 {
    let size = impulse.abs();
    if limit < size {
        let factor = f(x::<R>(limit) / x::<R>(size));
        e.mem.set_f32(factor_at, factor);
        f(x::<R>(impulse) * x::<R>(factor))
    } else {
        e.mem.set_f32(factor_at, 1.0);
        impulse
    }
}

/// Type 9: a friction row: the mass (`+0x1c`) times the error, clamped to the limit at `+0x30`
/// (the factor to the second accumulator).
fn friction<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let impulse = f(x::<R>(fl(e, row + 0x1c)) * x::<R>(s));
    let impulse = clamp_friction::<R>(e, impulse, fl(e, row + 0x30), acc + 4);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 14: an angular friction row (mass at `+0xc`, right-hand side at `+0x1c`, limit at
/// `+0x20`).
fn angular_friction<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s = fl(e, row + 0x1c) - angular_velocity(e, a, b, row, row + 0x10);
    let impulse = f(x::<R>(fl(e, row + 0xc)) * x::<R>(s));
    let impulse = clamp_friction::<R>(e, impulse, fl(e, row + 0x20), acc + 4);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

/// A motor's impulse kept between its bounds: above `high` it is `high` and the second
/// accumulator gets `high / impulse`, below `low` the same with `low`, else that factor is `1.0`.
fn motor_bounds<R: Real>(e: &mut Engine, impulse: f32, high: f32, low: f32, factor_at: u32) -> f32 {
    if high < impulse {
        e.mem.set_f32(factor_at, f(x::<R>(high) / x::<R>(impulse)));
        high
    } else if low > impulse {
        e.mem.set_f32(factor_at, f(x::<R>(low) / x::<R>(impulse)));
        low
    } else {
        e.mem.set_f32(factor_at, 1.0);
        impulse
    }
}

/// The motor's target: the third accumulator plus the velocity at `velocity_at` times the
/// sub-step factor (stored back), plus the offset at `offset_at`.
fn motor_target<R: Real>(
    e: &mut Engine,
    solve: &Solve,
    acc: u32,
    velocity_at: u32,
    offset_at: u32,
) -> f32 {
    let step = x::<R>(fl(e, velocity_at)) * x::<R>(solve.sub_step_factor(e));
    let position = f(step + x::<R>(fl(e, acc + 8)));
    e.mem.set_f32(acc + 8, position);
    f(x::<R>(fl(e, offset_at)) + x::<R>(position))
}

/// Type 10: a linear motor with position correction (the target from the velocity at `+0x38`
/// and the offset at `+0xc`, tau at `+0x3c`, factor at `+0x40`, mass at `+0x1c`, bounds at `+0x30`
/// and `+0x34`); the accumulated impulse adds the impulse through the exe's `00c6cce0` (in
/// place).
fn motor<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let target = motor_target::<R>(e, solve, acc, row + 0x38, row + 0xc);
    let factor = fl(e, row + 0x40);
    let tau = fl(e, row + 0x3c);
    let dv = sub(
        sub(ld(e, a + LINEAR), ld(e, a + PSEUDO_LINEAR)),
        sub(ld(e, b + LINEAR), ld(e, b + PSEUDO_LINEAR)),
    );
    let relative = add(
        add(
            mul(
                sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
                ld(e, row + 0x20),
            ),
            mul(
                sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
                ld(e, row + 0x10),
            ),
        ),
        mul(dv, ld(e, row)),
    );
    let pseudo = add(
        add(
            mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x20)),
            mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        ),
        mul(
            sub(ld(e, a + PSEUDO_LINEAR), ld(e, b + PSEUDO_LINEAR)),
            ld(e, row),
        ),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(target) - x::<R>(p));
    let impulse = f(x::<R>(fl(e, row + 0x1c)) * x::<R>(d));
    let impulse = motor_bounds::<R>(e, impulse, fl(e, row + 0x30), fl(e, row + 0x34), acc + 4);
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// Type 13: an angular row with position correction and two thresholds (tau at `+0x28`, the
/// right-hand side at `+0x1c`, the factor `solver_info + 8`, mass at `+0xc`, thresholds at
/// `+0x20` and `+0x24`): the first applied when it pushes the accumulated impulse above zero,
/// else the second when it pulls it below.
fn angular_limits<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let tau = fl(e, row + 0x28);
    let rhs = fl(e, row + 0x1c);
    let factor = fl(e, solve.info + 8);
    let relative = add(
        mul(
            sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
            ld(e, row + 0x10),
        ),
        mul(
            ld(e, row),
            sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
        ),
    );
    let pseudo = add(
        mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        mul(ld(e, row), ld(e, a + PSEUDO_ANGULAR)),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(rhs) - x::<R>(p));
    let negated = -fl(e, acc);
    let mass = fl(e, row + 0xc);
    let first = f(x::<R>(f(x::<R>(d) - x::<R>(fl(e, row + 0x20)))) * x::<R>(mass));
    if negated < first {
        apply_angular(e, a, b, row, row + 0x10, first);
        accumulate(e, acc, first);
        return;
    }
    let second = f(x::<R>(f(x::<R>(d) - x::<R>(fl(e, row + 0x24)))) * x::<R>(mass));
    if second < negated {
        apply_angular(e, a, b, row, row + 0x10, second);
        accumulate(e, acc, second);
    }
}

/// Type 15: an angular motor (the target from the velocity at `+0x28` and the offset at `+0x1c`,
/// tau at `+0x2c`, factor at `+0x30`, mass at `+0xc`, bounds at `+0x20` and `+0x24`).
fn angular_motor<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32, acc: u32) {
    let target = motor_target::<R>(e, solve, acc, row + 0x28, row + 0x1c);
    let factor = fl(e, row + 0x30);
    let tau = fl(e, row + 0x2c);
    let relative = add(
        mul(
            sub(ld(e, b + ANGULAR), ld(e, b + PSEUDO_ANGULAR)),
            ld(e, row + 0x10),
        ),
        mul(
            sub(ld(e, a + ANGULAR), ld(e, a + PSEUDO_ANGULAR)),
            ld(e, row),
        ),
    );
    let pseudo = add(
        mul(ld(e, b + PSEUDO_ANGULAR), ld(e, row + 0x10)),
        mul(ld(e, a + PSEUDO_ANGULAR), ld(e, row)),
    );
    let k = f(x::<R>(tau) * x::<R>(fl(e, solve.info + 0x40)));
    let p = corrected(factor, relative, k, pseudo);
    let d = f(x::<R>(tau) * x::<R>(target) - x::<R>(p));
    let impulse = f(x::<R>(fl(e, row + 0xc)) * x::<R>(d));
    let impulse = motor_bounds::<R>(e, impulse, fl(e, row + 0x20), fl(e, row + 0x24), acc + 4);
    apply_angular(e, a, b, row, row + 0x10, impulse);
    accumulate(e, acc, impulse);
}

/// Type 20 and 21: two contact points solved together through their 2x2 inverse mass (`+0x2c`,
/// `+0x5c`, the shared `+0x60`): both impulses when both keep their accumulated impulses above
/// zero; else the second alone with its own mass (`+0x4c`) when that keeps its sum above zero;
/// else the first alone with its own mass (`+0x1c`), kept at or above zero.
fn contact_pair<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let shared = x::<R>(fl(e, row + 0x60));
    let first = f(r2 * shared + r1 * x::<R>(fl(e, row + 0x2c)));
    let second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (acc0, acc1) = (fl(e, acc), fl(e, acc + 4));
    if -acc0 < first {
        if -acc1 < second {
            apply(e, a, b, row, row + 0x10, row + 0x20, first);
            accumulate(e, acc, first);
            apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
            accumulate(e, acc + 4, second);
            return;
        }
    } else {
        let alone = f(r2 * x::<R>(fl(e, row + 0x4c)));
        if !matches!(
            (-acc1).partial_cmp(&alone),
            Some(core::cmp::Ordering::Greater | core::cmp::Ordering::Equal)
        ) {
            apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, alone);
            accumulate(e, acc + 4, alone);
            return;
        }
    }
    let impulse = max_lane(0.0 - fl(e, acc), s1 * fl(e, row + 0x1c));
    apply(e, a, b, row, row + 0x10, row + 0x20, impulse);
    accumulate(e, acc, impulse);
}

/// The circle clamp of a friction pair: when the squared limit is below the squared impulses'
/// sum, both times the root of their quotient (that factor to `factor_at`, else `1.0`).
fn clamp_pair<R: Real>(
    e: &mut Engine,
    first: f32,
    second: f32,
    limit_squared: f32,
    factor_at: u32,
) -> (f32, f32) {
    let (p, q) = (x::<R>(first), x::<R>(second));
    let sum = f(q * q + p * p);
    if limit_squared < sum {
        let quotient = f(x::<R>(limit_squared) / x::<R>(sum));
        let root = root::<R>(e, quotient);
        e.mem.set_f32(factor_at, root);
        (f(p * x::<R>(root)), f(x::<R>(second) * x::<R>(root)))
    } else {
        e.mem.set_f32(factor_at, 1.0);
        (first, second)
    }
}

/// The C runtime's root of a float, stored as a float.
fn root<R: Real>(e: &mut Engine, value: f32) -> f32 {
    let wide = x::<R>(value).wide();
    let root = typed_call!(crt::FAMILY, 0x00ec_6040, crt::math::ci_sqrt(e, wide));
    f(R::narrow(root))
}

/// Type 22: two friction directions solved through their 2x2 inverse mass (`+0x2c`, `+0x5c`, the
/// shared `+0x60`), kept within the circle of the radius at `+0x64` (the factor to the third
/// accumulator).
fn friction_2d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let radius = x::<R>(fl(e, row + 0x64));
    let limit_squared = f(radius * radius);
    let shared = x::<R>(fl(e, row + 0x60));
    let first = f(x::<R>(fl(e, row + 0x2c)) * r1 + r2 * shared);
    let second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (first, second) = clamp_pair::<R>(e, first, second, limit_squared, acc + 8);
    apply(e, a, b, row, row + 0x10, row + 0x20, first);
    accumulate(e, acc, first);
    apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
    accumulate(e, acc + 4, second);
}

/// Type 24: two angular friction directions (each with its own mass, `+0xc` and `+0x2c`), kept
/// within the circle of the radius at `+0x40` (the factor to the third accumulator).
fn angular_friction_2d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let radius = x::<R>(fl(e, row + 0x40));
    let limit_squared = f(radius * radius);
    let s1 = fl(e, row + 0x1c) - angular_velocity(e, a, b, row, row + 0x10);
    let first = f(x::<R>(fl(e, row + 0xc)) * x::<R>(s1));
    let s2 = fl(e, row + 0x3c) - angular_velocity(e, a, b, row + 0x20, row + 0x30);
    let second = f(x::<R>(fl(e, row + 0x2c)) * x::<R>(s2));
    let (p, q) = (x::<R>(first), x::<R>(second));
    let sum = f(q * q + p * p);
    let (first, second) = if limit_squared < sum {
        let quotient = f(x::<R>(limit_squared) / x::<R>(sum));
        let root = root::<R>(e, quotient);
        e.mem.set_f32(acc + 8, root);
        (f(x::<R>(root) * p), f(x::<R>(root) * q))
    } else {
        e.mem.set_f32(acc + 8, 1.0);
        (first, second)
    };
    apply_angular(e, a, b, row, row + 0x10, first);
    accumulate(e, acc, first);
    apply_angular(e, a, b, row + 0x20, row + 0x30, second);
    accumulate(e, acc + 4, second);
}

/// Type 23: two friction directions and a twist (an angular row at `+0x60` and `+0x70`, mass at
/// `+0x6c`) solved through the 2x2 inverse mass (`+0x2c`, `+0x5c`, the shared `+0x80`), the three
/// kept within the sphere of the radius at `+0x84` (one over the root of the sum, times the
/// radius; the factor to the fourth accumulator); the twist then times `+0x88`.
fn friction_3d<R: Real>(e: &mut Engine, a: u32, b: u32, row: u32, acc: u32) {
    let s1 = fl(e, row + 0xc) - velocity(e, a, b, row, row + 0x10, row + 0x20);
    let s2 = fl(e, row + 0x3c) - velocity(e, a, b, row + 0x30, row + 0x40, row + 0x50);
    let s3 = fl(e, row + 0x7c) - angular_velocity(e, a, b, row + 0x60, row + 0x70);
    let (r1, r2) = (x::<R>(s1), x::<R>(s2));
    let mut twist = f(x::<R>(s3) * x::<R>(fl(e, row + 0x6c)));
    let shared = x::<R>(fl(e, row + 0x80));
    let mut first = f(x::<R>(fl(e, row + 0x2c)) * r1 + r2 * shared);
    let mut second = f(r1 * shared + r2 * x::<R>(fl(e, row + 0x5c)));
    let (p, q, t) = (x::<R>(first), x::<R>(second), x::<R>(twist));
    let sum = f((q * q + p * p) + t * t);
    let radius = x::<R>(fl(e, row + 0x84));
    let limit_squared = f(radius * radius);
    if limit_squared < sum {
        let root = root::<R>(e, sum);
        let inverse = f(R::ONE / x::<R>(root));
        let factor = f(x::<R>(inverse) * radius);
        let k = x::<R>(factor);
        first = f(k * p);
        second = f(k * q);
        twist = f(k * t);
        e.mem.set_f32(acc + 0xc, factor);
    } else {
        e.mem.set_f32(acc + 0xc, 1.0);
    }
    let twist = f(x::<R>(fl(e, row + 0x88)) * x::<R>(twist));
    apply(e, a, b, row, row + 0x10, row + 0x20, first);
    accumulate(e, acc, first);
    apply(e, a, b, row + 0x30, row + 0x40, row + 0x50, second);
    accumulate(e, acc + 4, second);
    apply_angular(e, a, b, row + 0x60, row + 0x70, twist);
    accumulate(e, acc + 8, twist);
}

/// Type 26: one body (B when the word at `+0x10` selects it, as the exe's mask does, else A) gets
/// the vector at `+0` added to its linear velocity, then the vector times `solver_info + 0x30`
/// times the iteration number added to its linear and pseudo linear velocities (the exe's
/// `005dbf20`, in place).
fn velocity_change<R: Real>(e: &mut Engine, solve: &Solve, a: u32, b: u32, row: u32) {
    let word = e.mem.u32(row + 0x10);
    let body = ((a ^ b) & word.wrapping_neg()) ^ a;
    let product = f64::from(fl(e, solve.info + 0x30)) * f64::from(solve.iteration(e));
    let amount = f(R::narrow(product));
    let j = ld(e, row);
    let delta = mul(j, splat(amount));
    let v = add(ld(e, body + LINEAR), j);
    st(e, body + LINEAR, v);
    let v = add(ld(e, body + LINEAR), delta);
    st(e, body + LINEAR, v);
    let v = add(ld(e, body + PSEUDO_LINEAR), delta);
    st(e, body + PSEUDO_LINEAR, v);
}

/// Type 27: each body's linear and pseudo linear velocities plus the record's matrix (A's at `+0`,
/// B's at `+0x30`) times its angular and pseudo angular velocities (`hkVector4::setMul3`, in
/// place), all four products first.
fn angular_to_linear(e: &mut Engine, a: u32, b: u32, row: u32) {
    let (matrix_a, matrix_b) = (maths::columns(e, row), maths::columns(e, row + 0x30));
    let linear_a = maths::rotate(ld(e, a + ANGULAR), &matrix_a);
    let linear_b = maths::rotate(ld(e, b + ANGULAR), &matrix_b);
    let pseudo_a = maths::rotate(ld(e, a + PSEUDO_ANGULAR), &matrix_a);
    let pseudo_b = maths::rotate(ld(e, b + PSEUDO_ANGULAR), &matrix_b);
    let v = add(ld(e, a + LINEAR), linear_a);
    st(e, a + LINEAR, v);
    let v = add(ld(e, a + PSEUDO_LINEAR), pseudo_a);
    st(e, a + PSEUDO_LINEAR, v);
    let v = add(linear_b, ld(e, b + LINEAR));
    st(e, b + LINEAR, v);
    let v = add(ld(e, b + PSEUDO_LINEAR), pseudo_b);
    st(e, b + PSEUDO_LINEAR, v);
}

/// The integration pass: each element's velocities checked and damped by its entry (types 0 and
/// 2), then its pseudo velocities moved toward its velocities by `solver_info + 0x30`; before the
/// last iteration the velocities become the pseudo velocities plus the difference (plus the
/// inverse mass times the gravity, or times the acceleration at `01267e30` for types 1 and 2), in
/// the last the velocities keep the difference and the pseudo velocities are scaled by
/// `scale` (`solver_info + 0x120` times `solver_info + 0x40`).
fn integrate(e: &mut Engine, solve: &Solve, last: bool, scale: Vec4) {
    let info = solve.info;
    let mut element = solve.elements;
    while element != u32::MAX {
        let kind = e.mem.u8(element);
        match kind {
            0 | 2 => check_and_damp(e, info, element),
            1 => {}
            3 => return,
            _ => unreachable!("hkSolveConstraints: element type {kind} after the set-up"),
        }
        let factor = fl(e, element + 8);
        let linear = ld(e, element + LINEAR);
        let angular = ld(e, element + ANGULAR);
        let acceleration = if kind == 0 {
            solve.gravity
        } else {
            ld(e, CONSTANT_ACCELERATION)
        };
        let gravity = mul(splat(factor), acceleration);
        let dl = sub(linear, ld(e, element + PSEUDO_LINEAR));
        let da = sub(angular, ld(e, element + PSEUDO_ANGULAR));
        let rate = splat(fl(e, info + 0x30));
        let v = add(ld(e, element + PSEUDO_LINEAR), mul(rate, dl));
        st(e, element + PSEUDO_LINEAR, v);
        let rate = splat(fl(e, info + 0x30));
        let pseudo_angular = add(mul(rate, da), ld(e, element + PSEUDO_ANGULAR));
        st(e, element + PSEUDO_ANGULAR, pseudo_angular);
        let (linear, angular) = if last {
            let v = mul(scale, ld(e, element + PSEUDO_LINEAR));
            st(e, element + PSEUDO_LINEAR, v);
            let v = mul(ld(e, element + PSEUDO_ANGULAR), scale);
            st(e, element + PSEUDO_ANGULAR, v);
            (dl, da)
        } else {
            (
                add(add(ld(e, element + PSEUDO_LINEAR), dl), gravity),
                add(pseudo_angular, da),
            )
        };
        st(e, element + LINEAR, linear);
        st(e, element + ANGULAR, angular);
        element = element.wrapping_add(0x80);
    }
}

/// The velocity check and damping of a type 0 or 2 element, with the entry of `0x1c` bytes at
/// `solver_info + 0x64` its word at `+4` picks: velocities with a NaN or a lane at or above
/// `1e6` (lanes 0 to 2) are reset to the vector at `01268370`; when the entry's weighted speeds
/// (`+4` times the angular's, plus `+0` times the linear's) are all at or below `solver_info + 0`,
/// both velocities are cleared if they are also at or below the entry's `+0xc`, else scaled by
/// its `+8`.
fn check_and_damp(e: &mut Engine, info: u32, element: u32) {
    let entry = info
        .wrapping_add(e.mem.u32(element + 4).wrapping_mul(0x1c))
        .wrapping_add(0x64);
    let linear = ld(e, element + LINEAR);
    let angular = ld(e, element + ANGULAR);
    let (linear_size, angular_size) = (linear.map(f32::abs), angular.map(f32::abs));
    let valid = (0..3).all(|lane| {
        !linear[lane].is_nan()
            && !angular[lane].is_nan()
            && linear_size[lane] < VELOCITY_LIMIT
            && angular_size[lane] < VELOCITY_LIMIT
    });
    let weighted = add(
        mul(splat(fl(e, entry + 4)), angular_size),
        mul(splat(fl(e, entry)), linear_size),
    );
    if !valid {
        let v = ld(e, RESET_VELOCITY);
        st(e, element + LINEAR, v);
        let v = ld(e, RESET_VELOCITY);
        st(e, element + ANGULAR, v);
    }
    let limit = fl(e, info);
    if !(0..3).all(|lane| weighted[lane] <= limit) {
        return;
    }
    let rest = fl(e, entry + 0xc);
    if (0..3).all(|lane| weighted[lane] <= rest) {
        st(e, element + ANGULAR, [0.0; 4]);
        st(e, element + LINEAR, [0.0; 4]);
    } else {
        let damping = splat(fl(e, entry + 8));
        let v = mul(ld(e, element + ANGULAR), damping);
        st(e, element + ANGULAR, v);
        let damping = splat(fl(e, entry + 8));
        let v = mul(ld(e, element + LINEAR), damping);
        st(e, element + LINEAR, v);
    }
}

/// Run one schema pass without preparing or integrating the island. Chain handlers
/// receive the same two step parameters as the motor and velocity rows.
fn single_pass(
    e: &mut Engine,
    info: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
    step: u32,
    factor: f32,
) {
    e.with_stack(0x800, |e, frame| {
        let block = frame.addr() + 0x594;
        e.mem.set_u32(block, step);
        e.mem.set_f32(block + 4, factor);
        let solve = Solve {
            info,
            elements,
            gravity: [0.; 4],
            block,
        };
        at_precision!(sub_step::<R>(e, &solve, schema, accumulators));
    });
}

// Typed from 00d8aac0
pub fn solve_step_jacobians(
    e: &mut Engine,
    info: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
) {
    single_pass(e, info, schema, elements, accumulators, 0, 0.);
}

// Typed from 00d8fb70
pub fn solve_by_steps(
    e: &mut Engine,
    info: u32,
    step: u32,
    selector: u32,
    schema: u32,
    elements: u32,
    accumulators: u32,
) -> u32 {
    if e.mem.u8(LICENSE_FLAG) == 0 {
        e.call(LICENSE_CHECK, &args![LICENSE_FLAG]);
        if e.mem.u8(LICENSE_FLAG) == 0 {
            return 0;
        }
    }
    single_pass(
        e,
        info,
        schema,
        elements,
        accumulators,
        step,
        if selector == 0 { 1. } else { 0. },
    );
    1
}
