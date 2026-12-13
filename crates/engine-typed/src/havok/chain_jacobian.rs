//! `hkpchainbuildjacobian`: the Jacobian rows of a ball-and-socket chain, block by block:
//! `buildConstraintMatrixLuDecompositionForBallAndSocketChain` and
//! `hkBallSocketChainBuildJacobian`.
//!
//! A block is three 3-row matrices (`0x30` bytes each) in the matrix array (`0x90` bytes per
//! block), and a link names its two bodies by the byte offsets `links[i]` and `links[i + 1]`
//! into the body array (the body's 4-vector at `+0x30`). The output rows of a block (`0x90`
//! bytes) are the matrix `+0` made from the previous block's carry, `+0x30` the diagonal block and
//! `+0x60` its product with the carry of this block.
//!
//! The vector maths is SSE (`f32` lane by lane); the diagonal add and the header bias are x87
//! steps, computed in `f64` and rounded where the exe stores a `float`.

use super::sdk;
use crate::native::to_float;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet;
use engine_core::{args, Engine};

/// `00cd5530` (cdecl, `(destination, a, b)`): the product of two 3-row matrices, row `i` of
/// the destination being `b[i].x * a[0] + b[i].y * a[1] + b[i].z * a[2]`.
const MULTIPLY_ROWS: u32 = 0x00cd_5530;
/// `00cd55a0` (cdecl, one argument): inverts the symmetric 3-row matrix it is given.
const PREPARE_ROWS: u32 = 0x00cd_55a0;
/// The float the diagonal of each block is kept above (`2^-23`).
const EPSILON: u32 = 0x0104_da4c;
/// The double added to the first word of the output header (`2^-23`).
const HEADER_BIAS: u32 = 0x010c_9300;

/// Scratch block of the block loop: the carried product (three rows), the result of the
/// first multiplication and the new carry matrix.
const CARRIED_PRODUCT: u32 = 0;
const FIRST_PRODUCT: u32 = 0x30;
const CARRY_MATRIX: u32 = 0x60;

fn load_rows(e: &Engine, at: u32) -> [sdk::Lanes; 3] {
    [0, 0x10, 0x20].map(|offset| sdk::load4(e, at + offset))
}

fn product(a: sdk::Lanes, b: sdk::Lanes) -> sdk::Lanes {
    sdk::mul4(a, b)
}

fn zip_with(a: sdk::Lanes, b: sdk::Lanes, f: impl Fn(f32, f32) -> f32) -> sdk::Lanes {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

/// `z + (y + x)`: the `SHUFPS`/`ADDSS` sum of the first three lanes.
fn sum3(v: sdk::Lanes) -> f32 {
    v[2] + (v[1] + v[0])
}

/// The block loop both functions share, for `count > 0` blocks. `rows` is the output (`0x90`
/// bytes a block), `diagonal` the float added to the diagonal of every block's `Q`.
// The exe's loops are over three rows and columns; its small indices narrow to words.
#[allow(clippy::cast_possible_truncation, clippy::needless_range_loop)]
fn build_blocks(
    e: &mut Engine,
    rows: u32,
    count: i32,
    diagonal: f32,
    matrices: u32,
    links: u32,
    bodies: u32,
) {
    let epsilon = e.mem.f32(EPSILON);
    let diagonal = x87_quiet(diagonal).to_bits();
    e.with_stack(0x90, |e, scratch| {
        let scratch = scratch.addr();
        let (carried_product, first_product, carry_matrix) = (
            scratch + CARRIED_PRODUCT,
            scratch + FIRST_PRODUCT,
            scratch + CARRY_MATRIX,
        );
        let mut carry = [[0.0f32; 4]; 3];
        let mut block = 0i32;
        while block < count {
            let index = block as u32;
            let output = rows + 0x90 * index;
            let matrix_at =
                |block: u32, which: usize| matrices + 0x90 * block + 0x30 * which as u32;
            let first = e.mem.u32(links + 4 * index);
            let second = e.mem.u32(links + 4 * index + 4);
            let body_a = sdk::load4(e, bodies.wrapping_add(first).wrapping_add(0x30));
            let body_b = sdk::load4(e, bodies.wrapping_add(second).wrapping_add(0x30));
            let mut q = [[0.0f32; 4]; 3];
            for j in 0..3 {
                let m = load_rows(e, matrix_at(index, j));
                for k in j..3 {
                    let n = load_rows(e, matrix_at(index, k));
                    let t = product(n[0], m[0]);
                    let weighted = zip_with(
                        product([body_a[3]; 4], t),
                        product([body_b[3]; 4], t),
                        |a, b| a + b,
                    );
                    let along = zip_with(
                        product(product(n[1], m[1]), body_a),
                        product(product(n[2], m[2]), body_b),
                        |a, b| a + b,
                    );
                    let sum = sum3(zip_with(weighted, along, |a, b| a + b));
                    q[k][j] = sum;
                    q[j][k] = sum;
                }
                q[j][j] = to_float(f64::from(q[j][j]) + f64::from(f32::from_bits(diagonal)));
            }
            let mut r = [[0.0f32; 4]; 3];
            if block < count.wrapping_sub(1) {
                for which in 0..3 {
                    let m = load_rows(e, matrix_at(index, which));
                    for k in 0..3 {
                        let n = load_rows(e, matrix_at(index + 1, k));
                        let weighted = product([body_b[3]; 4], product(n[0], m[0]));
                        let crossed = product(product(n[1], m[2]), body_b);
                        r[k][which] = sum3(zip_with(crossed, weighted, |a, b| a - b));
                    }
                }
            }
            for (row, lanes) in r.iter().enumerate() {
                sdk::store4(e, carry_matrix + 0x10 * row as u32, *lanes);
            }
            for row in 0..3 {
                let lanes = [
                    x87_quiet(carry[0][row]),
                    x87_quiet(carry[1][row]),
                    x87_quiet(carry[2][row]),
                    0.0,
                ];
                sdk::store4(e, output + 0x10 * row as u32, lanes);
            }
            e.call(
                MULTIPLY_ROWS,
                &args![first_product, output, carried_product],
            );
            for (row, lanes) in q.iter().enumerate() {
                let offset = 0x10 * row as u32;
                let difference =
                    zip_with(*lanes, sdk::load4(e, first_product + offset), |a, b| a - b);
                sdk::store4(e, output + 0x30 + offset, difference);
            }
            for at in [0x30, 0x44, 0x58] {
                let value = x87_quiet(e.mem.f32(output + at));
                e.mem
                    .set_f32(output + at, if value > epsilon { value } else { epsilon });
            }
            e.call(PREPARE_ROWS, &args![output + 0x30]);
            e.call(
                MULTIPLY_ROWS,
                &args![output + 0x60, output + 0x30, carry_matrix],
            );
            carry = [0, 0x10, 0x20].map(|offset| sdk::load4(e, carry_matrix + offset));
            for offset in [0, 0x10, 0x20] {
                let lanes = sdk::load4(e, output + 0x60 + offset);
                sdk::store4(e, carried_product + offset, lanes);
            }
            block += 1;
        }
    });
}

// Typed from 00dd0660
/// `buildConstraintMatrixLuDecompositionForBallAndSocketChain` (name from the engine map,
/// unconfirmed; cdecl, `rows` in `ECX`, so the register comes first): for `count` blocks (none
/// when `count <= 0`) of the `matrices` array it fills the output `rows` (`0x90` bytes a
/// block) as described at `build_blocks`: `diagonal` is added to the diagonal of each
/// block's matrix, `links` has the byte offsets of the bodies in `bodies`. Calls `0x00cd5530`
/// and `0x00cd55a0` for the matrix products.
pub fn build_constraint_matrix_lu_decomposition_for_ball_and_socket_chain(
    e: &mut Engine,
    rows: Ptr,
    count: i32,
    diagonal: f32,
    matrices: Ptr,
    links: Ptr,
    bodies: Ptr,
) {
    if count <= 0 {
        return;
    }
    build_blocks(
        e,
        rows.addr(),
        count,
        diagonal,
        matrices.addr(),
        links.addr(),
        bodies.addr(),
    );
}

// Typed from 00dd0ad0
/// `hkBallSocketChainBuildJacobian` (name from the engine map, unconfirmed; cdecl): writes the
/// header of a Jacobian record and its blocks to the buffer `*out` points at, then moves
/// `*out` on by the record size. With `n16` the low 16 bits of `count`: the header word `+0`
/// becomes the float it holds plus `2^-23` (x87, rounded to a float) with its bytes `+0` and
/// `+2`/`+3` then replaced by `0x1E` and `n16`, `+8` and `+0xC` get the two floats (x87
/// copies), `+4` the size `(n16 * 0x134 + 0x33) & !0xF`. The `count + 1` words of `links`
/// (when `count >= 0`) are copied to `+0x20 + n16 * 0x130`. For `count > 0` the matrices
/// (the buffer's `+0x10`, `0x90` bytes a block) are already in the buffer: the output rows
/// follow them (`+0x10 + n16 * 0x90`) and are filled as described at `build_blocks`
/// (`diagonal` is added to each block's diagonal). The two words after `bodies` are never
/// read.
#[allow(clippy::too_many_arguments)] // the exe's ten words
pub fn hk_ball_socket_chain_build_jacobian(
    e: &mut Engine,
    count: i32,
    word_8: f32,
    word_c: f32,
    diagonal: f32,
    links: Ptr,
    bodies: Ptr,
    _unused_7: u32,
    _unused_8: u32,
    out: Ptr,
) {
    let out = out.addr();
    let header = e.mem.u32(out);
    let value = x87_quiet(e.mem.f32(header));
    let bias = e.mem.f64(HEADER_BIAS);
    let biased = to_float(f64::from(value) + bias);
    e.mem.set_f32(header, biased);
    e.mem.set_f32(header + 8, x87_quiet(word_8));
    e.mem.set_f32(header + 0xc, x87_quiet(word_c));
    let n16 = count as u32 & 0xffff;
    e.mem.set_u32(header + 4, (n16 * 0x134 + 0x33) & !0xf);
    e.mem.set_u8(header, 0x1e);
    e.mem.set_u16(header + 2, n16 as u16);
    let copy = header + 0x20 + n16 * 0x130;
    for word in 0..count.wrapping_add(1).max(0) as u32 {
        let value = e.mem.u32(links.addr() + 4 * word);
        e.mem.set_u32(copy + 4 * word, value);
    }
    if count > 0 {
        let matrices = e.mem.u32(out) + 0x10;
        build_blocks(
            e,
            matrices + 0x90 * n16,
            count,
            diagonal,
            matrices,
            copy,
            bodies.addr(),
        );
    }
    let size = e.mem.u32(header + 4);
    let moved = e.mem.u32(out).wrapping_add(size);
    e.mem.set_u32(out, moved);
}
