use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{x87_fadd, x87_fmul};

fn stride(e: &Engine, m: Ptr) -> u32 {
    e.mem.u32(m.addr().wrapping_add(16))
}
fn count(e: &Engine, m: Ptr) -> i32 {
    stride(e, m).wrapping_mul(e.mem.u32(m.addr().wrapping_add(12))) as i32
}
fn flat(e: &Engine, m: Ptr, i: u32) -> u32 {
    e.mem.u32(m.addr()).wrapping_add(i.wrapping_mul(4))
}
fn at(e: &Engine, m: Ptr, row: i32, col: i32) -> u32 {
    flat(
        e,
        m,
        (row as u32)
            .wrapping_mul(stride(e, m))
            .wrapping_add(col as u32),
    )
}
// Typed from 00e58780
pub fn element_address(e: &mut Engine, m: Ptr, row: i32, col: i32) -> Ptr {
    Ptr::new(at(e, m, row, col))
}
// Typed from 00e587a0
pub fn columns(e: &mut Engine, m: Ptr) -> u32 {
    stride(e, m)
}
// Typed from 00e587b0
pub fn flat_address(e: &mut Engine, m: Ptr, i: i32) -> Ptr {
    Ptr::new(flat(e, m, i as u32))
}
// Typed from 00e587c0
pub fn element(e: &mut Engine, m: Ptr, row: i32, col: i32) -> f32 {
    x87_quiet(e.mem.f32(at(e, m, row, col)))
}
// Typed from 00e587e0
pub fn subtract(e: &mut Engine, m: Ptr, other: Ptr) {
    let mut i = 0;
    while i < count(e, m) {
        let dst = flat(e, m, i as u32);
        let v = x87_sub(
            x87_load32(e.mem.u32(dst)),
            x87_m32(e.mem.u32(flat(e, other, i as u32))),
        );
        e.mem.set_u32(dst, x87_store32(v));
        i += 1;
    }
}
// Typed from 00e58820
pub fn fill_matrix(e: &mut Engine, m: Ptr, value: Ptr) {
    for i in 0..count(e, m) {
        let dst = flat(e, m, i as u32);
        e.mem.set_u32(dst, x87_quiet_bits(e.mem.u32(value.addr())));
    }
}
// Typed from 00e58880
pub fn flat_value(e: &mut Engine, m: Ptr, i: i32) -> f32 {
    x87_quiet(e.mem.f32(flat(e, m, i as u32)))
}
// Typed from 00e58890
pub fn element_count(e: &mut Engine, m: Ptr) -> i32 {
    count(e, m)
}

fn size(e: &mut Engine, m: Ptr) -> i32 {
    typed_call!(FAMILY, 0x00e5_8890, element_count(e, m))
}
fn value_at(e: &mut Engine, m: Ptr, i: i32) -> f32 {
    typed_call!(FAMILY, 0x00e5_8880, flat_value(e, m, i))
}
fn destination(e: &mut Engine, m: Ptr, i: i32) -> u32 {
    typed_call!(FAMILY, 0x00e5_87b0, flat_address(e, m, i)).addr()
}
// Typed from 00e588a0
pub fn dot(e: &mut Engine, first: Ptr, second: Ptr) -> f32 {
    let mut sum = 0u32;
    for i in 0..size(e, first) {
        let a = X87Ext::load32(value_at(e, first, i).to_bits());
        let b = X87Ext::load32(value_at(e, second, i).to_bits());
        sum = x87_fadd(x87_fmul(b, a), X87Ext::load32(sum)).store32();
    }
    f32::from_bits(sum)
}
// Typed from 00e58900
pub fn multiply_add(e: &mut Engine, dest: Ptr, first: Ptr, scale: Ptr, second: Ptr) {
    for i in 0..size(e, first) {
        let dst = destination(e, dest, i);
        let v = value_at(e, second, i);
        let product = x87_mul(x87_load32(v.to_bits()), x87_m32(e.mem.u32(scale.addr())));
        let a = value_at(e, first, i);
        e.mem
            .set_u32(dst, x87_store32(x87_add(x87_load32(a.to_bits()), product)));
    }
}
// Typed from 00e58960
pub fn scaled_add(e: &mut Engine, dest: Ptr, scale: Ptr, source: Ptr) {
    for i in 0..size(e, dest) {
        let dst = destination(e, dest, i);
        let v = X87Ext::load32(value_at(e, source, i).to_bits());
        let product = x87_fmul(v, X87Ext::load32(e.mem.u32(scale.addr())));
        let result = x87_fadd(product, X87Ext::load32(e.mem.u32(dst)));
        e.mem.set_u32(dst, result.store32());
    }
}
// Typed from 00e589a0
pub fn negate_into(e: &mut Engine, dest: Ptr, source: Ptr) {
    for i in 0..size(e, dest) {
        let dst = destination(e, dest, i);
        let v = value_at(e, source, i);
        e.mem
            .set_u32(dst, x87_quiet_bits(v.to_bits()) ^ 0x8000_0000);
    }
}
// Typed from 00e589e0
pub fn negate(e: &mut Engine, m: Ptr) {
    for i in 0..size(e, m) {
        let dst = destination(e, m, i);
        let src = destination(e, m, i);
        e.mem
            .set_u32(dst, x87_quiet_bits(e.mem.u32(src)) ^ 0x8000_0000);
    }
}
fn empty(e: &mut Engine, base: u32) {
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.mem.set_u32(base.wrapping_add(8), 0x8000_0000);
}
fn allocator(e: &mut Engine) -> Ptr {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    Ptr::new(e.mem.u32(router.wrapping_add(16)))
}
// Typed from 00e58b50
pub fn new_sparse(e: &mut Engine, m: Ptr, rows: u32, cols: u32) {
    for off in [0, 12, 24] {
        empty(e, m.addr().wrapping_add(off));
    }
    e.mem.set_u32(m.addr().wrapping_add(36), rows);
    e.mem.set_u32(m.addr().wrapping_add(40), cols);
}
// Typed from 00e58b90
pub fn clear_sparse(e: &mut Engine, m: Ptr) {
    for off in [24, 12, 0] {
        let array = m.addr().wrapping_add(off);
        let heap = allocator(e);
        let cap = e.mem.u32(array.wrapping_add(8));
        e.mem.set_u32(array.wrapping_add(4), 0);
        if cap & 0x8000_0000 == 0 {
            let free = e.mem.u32(e.mem.u32(heap.addr()).wrapping_add(16));
            e.call(free, &args![heap, e.mem.u32(array), cap.wrapping_mul(4)]);
        }
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    }
}
fn dimensions(e: &mut Engine, m: Ptr, rows: i32, cols: i32) {
    empty(e, m.addr());
    e.mem.set_u32(m.addr().wrapping_add(12), rows as u32);
    e.mem.set_u32(m.addr().wrapping_add(16), cols as u32);
}
fn resize(e: &mut Engine, m: Ptr, n: i32) {
    let heap = allocator(e);
    let cap = (e.mem.u32(m.addr().wrapping_add(8)) & 0x3fff_ffff) as i32;
    if n > cap {
        let capacity = n.max(cap.wrapping_mul(2));
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, heap, m, capacity, 4)
        );
    }
    e.mem.set_u32(m.addr().wrapping_add(4), n as u32);
}
// Typed from 00e58cf0
pub fn filled(e: &mut Engine, m: Ptr, rows: i32, cols: i32, bits: u32) -> Ptr {
    dimensions(e, m, rows, cols);
    let n = rows.wrapping_mul(cols);
    resize(e, m, n);
    for i in 0..n {
        let dst = flat(e, m, i as u32);
        e.mem.set_u32(dst, x87_quiet_bits(bits));
    }
    m
}
// Typed from 00e58d90
pub fn unfilled(e: &mut Engine, m: Ptr, rows: i32, cols: i32) -> Ptr {
    dimensions(e, m, rows, cols);
    resize(e, m, rows.wrapping_mul(cols));
    m
}
// Typed from 00e58df0
pub fn copy_matrix(e: &mut Engine, m: Ptr, source: Ptr) -> Ptr {
    let rows = e.mem.i32(source.addr().wrapping_add(12));
    dimensions(e, m, rows, stride(e, source) as i32);
    let n = size(e, m);
    resize(e, m, n);
    for i in 0..n {
        let dst = flat(e, m, i as u32);
        let v = e.mem.u32(flat(e, source, i as u32));
        e.mem.set_u32(dst, x87_quiet_bits(v));
    }
    m
}
// Typed from 00e58e80
pub fn difference(e: &mut Engine, m: Ptr, out: Ptr, other: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x00e5_8df0, copy_matrix(e, out, m));
    typed_call!(FAMILY, 0x00e5_87e0, subtract(e, out, other));
    out
}
fn push_word(e: &mut Engine, array: Ptr, bits: u32) -> u32 {
    let heap = allocator(e);
    let base = array.addr();
    let len = base.wrapping_add(4);
    if e.mem.u32(len) == e.mem.u32(base.wrapping_add(8)) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, heap, array, 4)
        );
    }
    let index = e.mem.u32(len);
    let address = flat(e, array, index);
    e.mem.set_u32(address, bits);
    e.mem.set_u32(len, index.wrapping_add(1));
    address
}
// Typed from 00e58c30
pub fn append_sparse(e: &mut Engine, m: Ptr, row: u32, col: u32, value: f32) -> u32 {
    if value == 0.0 {
        return 0x4000;
    }
    push_word(e, Ptr::new(m.addr().wrapping_add(12)), row);
    push_word(e, Ptr::new(m.addr().wrapping_add(24)), col);
    push_word(e, m, x87_quiet_bits(value.to_bits()))
}
fn sparse_index(e: &Engine, m: Ptr, offset: u32, i: i32) -> i32 {
    let array = Ptr::new(m.addr().wrapping_add(offset));
    e.mem.i32(flat(e, array, i as u32))
}
fn position(e: &mut Engine, m: Ptr, row: i32, col: i32) -> u32 {
    typed_call!(FAMILY, 0x00e5_8780, element_address(e, m, row, col)).addr()
}
fn accumulate(e: &mut Engine, dst: u32, a: u32, b: u32) {
    let product = x87_fmul(X87Ext::load32(a), X87Ext::load32(b));
    let sum = x87_fadd(product, X87Ext::load32(e.mem.u32(dst)));
    e.mem.set_u32(dst, sum.store32());
}
// Typed from 00e58a20
pub fn normal_product(e: &mut Engine, m: Ptr, out: Ptr, source: Ptr, scratch: Ptr) {
    e.with_stack(0x300, |e, frame| {
        let zero: Ptr = Ptr::new(frame.addr() + 0x1fc);
        e.mem.set_u32(zero.addr(), 0);
        typed_call!(FAMILY, 0x00e5_8820, fill_matrix(e, scratch, zero));
        for transpose in [false, true] {
            let mut j = 0i32;
            while j < (typed_call!(FAMILY, 0x00e5_87a0, columns(e, out)) as i32) {
                let mut k = 0;
                while k < e.mem.i32(m.addr().wrapping_add(4)) {
                    let row = sparse_index(e, m, 12, k);
                    let col = sparse_index(e, m, 24, k);
                    if transpose {
                        let dst = position(e, out, col, j);
                        let src = position(e, scratch, row, j);
                        accumulate(e, dst, e.mem.u32(flat(e, m, k as u32)), e.mem.u32(src));
                    } else {
                        let dst = position(e, scratch, row, j);
                        let src = typed_call!(FAMILY, 0x00e5_87c0, element(e, source, col, j));
                        accumulate(e, dst, src.to_bits(), e.mem.u32(flat(e, m, k as u32)));
                    }
                    k += 1;
                }
                j += 1;
            }
        }
    });
}
// Typed from 00e58b10
pub fn cleared_product(e: &mut Engine, m: Ptr, out: Ptr, source: Ptr, scratch: Ptr) {
    e.with_stack(0x200, |e, frame| {
        let zero: Ptr = Ptr::new(frame.addr() + 0xfc);
        e.mem.set_u32(zero.addr(), 0);
        typed_call!(FAMILY, 0x00e5_8820, fill_matrix(e, out, zero));
        typed_call!(
            FAMILY,
            0x00e5_8a20,
            normal_product(e, m, out, source, scratch)
        );
    });
}
fn rows(e: &mut Engine, m: Ptr) -> i32 {
    e.call(0x00cc_0760, &args![m]).i32()
}
fn sparse_rows(e: &mut Engine, m: Ptr) -> i32 {
    let object = Ptr::<crate::havok::record_ops::layouts::HkDataArrayNative>::new(m.addr());
    typed_call!(
        FAMILY,
        0x00db_bc00,
        crate::havok::record_ops::hkdataobjectnative::two_shared_getters_read_the_fields(e, object)
    ) as i32
}
fn release(e: &mut Engine, m: Ptr) {
    typed_call!(
        FAMILY,
        0x00c7_b0f0,
        crate::havok::callback_ops::bhkragdollcontroller::empties_the_array_of_4_byte_elements(
            e, m
        )
    );
}
// Typed from 00e58ea0
pub fn new_product(e: &mut Engine, m: Ptr, out: Ptr, source: Ptr) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        let scratch: Ptr = Ptr::new(frame.addr() + 0x1ec);
        let width = typed_call!(FAMILY, 0x00e5_87a0, columns(e, source)) as i32;
        let height = rows(e, source);
        typed_call!(FAMILY, 0x00e5_8cf0, filled(e, out, height, width, 0u32));
        let width = typed_call!(FAMILY, 0x00e5_87a0, columns(e, source)) as i32;
        let height = sparse_rows(e, m);
        typed_call!(FAMILY, 0x00e5_8cf0, filled(e, scratch, height, width, 0u32));
        typed_call!(
            FAMILY,
            0x00e5_8a20,
            normal_product(e, m, out, source, scratch)
        );
        release(e, scratch);
    });
    out
}
fn init_column(e: &mut Engine, m: Ptr, height: i32) {
    typed_call!(FAMILY, 0x00e5_8d90, unfilled(e, m, height, 1i32));
}
fn inner(e: &mut Engine, a: Ptr, b: Ptr) -> f32 {
    typed_call!(FAMILY, 0x00e5_88a0, dot(e, a, b))
}
fn quotient(a: f32, b: f32) -> u32 {
    engine_core::x87::x87_fdiv(X87Ext::load32(a.to_bits()), X87Ext::load32(b.to_bits())).store32()
}
// Typed from 00e58f10
pub fn solve(
    e: &mut Engine,
    out: Ptr,
    system: Ptr,
    solution: Ptr,
    rhs: Ptr,
    iterations: i32,
    tolerance: f32,
) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        // Calls by address observe the scratch matrix and scalar addresses.
        let start = (frame.addr() + 0x1fc) & !7;
        let local = |offset: u32| Ptr::<()>::new(start - 0x80 + offset);
        let scale = local(0x10);
        let residual = local(0x1c);
        let direction = local(0x30);
        let product = local(0x44);
        let scratch = local(0x58);
        let initial = local(0x6c);
        let height = rows(e, solution);
        let image = typed_call!(
            FAMILY,
            0x00e5_8ea0,
            new_product(e, system, initial, solution)
        );
        typed_call!(FAMILY, 0x00e5_8e80, difference(e, rhs, residual, image));
        release(e, initial);
        typed_call!(FAMILY, 0x00e5_8df0, copy_matrix(e, direction, residual));
        init_column(e, product, height);
        let height = sparse_rows(e, system);
        init_column(e, scratch, height);
        let mut squared = inner(e, residual, residual);
        let threshold = f32::from_bits(x87_mul_store32(tolerance.to_bits(), tolerance.to_bits()));
        let mut converged = false;
        for round in 1..=iterations {
            if squared < threshold {
                converged = true;
                break;
            }
            typed_call!(
                FAMILY,
                0x00e5_8b10,
                cleared_product(e, system, product, direction, scratch)
            );
            let denom = inner(e, direction, product);
            let step = quotient(squared, denom);
            e.mem.set_u32(scale.addr(), step);
            typed_call!(
                FAMILY,
                0x00e5_8960,
                scaled_add(e, solution, scale, direction)
            );
            if round % 50 == 0 {
                typed_call!(FAMILY, 0x00e5_89a0, negate_into(e, residual, rhs));
                typed_call!(
                    FAMILY,
                    0x00e5_8a20,
                    normal_product(e, system, residual, solution, scratch)
                );
                typed_call!(FAMILY, 0x00e5_89e0, negate(e, residual));
            } else {
                e.mem.set_u32(scale.addr(), step ^ 0x8000_0000);
                typed_call!(FAMILY, 0x00e5_8960, scaled_add(e, residual, scale, product));
            }
            let previous = squared;
            squared = inner(e, residual, residual);
            e.mem.set_u32(scale.addr(), quotient(squared, previous));
            typed_call!(
                FAMILY,
                0x00e5_8900,
                multiply_add(e, direction, residual, scale, direction)
            );
        }
        e.mem.set_u8(out.addr(), u8::from(converged));
        for m in [scratch, product, direction, residual] {
            release(e, m);
        }
    });
    out
}
// Typed from 00e590f0
pub fn solve_columns(
    e: &mut Engine,
    out: Ptr,
    system: Ptr,
    solution: Ptr,
    rhs: Ptr,
    iterations: i32,
    tolerance: f32,
) -> Ptr {
    e.with_stack(0x300, |e, frame| {
        let column: Ptr = Ptr::new(frame.addr() + 0x1d8);
        let target: Ptr = Ptr::new(frame.addr() + 0x1ec);
        let status: Ptr = Ptr::new(frame.addr() + 0x1d3);
        let height = rows(e, solution);
        init_column(e, column, height);
        let height = rows(e, rhs);
        init_column(e, target, height);
        let mut success = true;
        let mut j = 0i32;
        while j < (typed_call!(FAMILY, 0x00e5_87a0, columns(e, solution)) as i32) {
            let mut i = 0;
            while i < rows(e, solution) {
                let src = position(e, solution, i, j);
                let dst = destination(e, column, i);
                e.mem.set_u32(dst, x87_quiet_bits(e.mem.u32(src)));
                let value = typed_call!(FAMILY, 0x00e5_87c0, element(e, rhs, i, j));
                let dst = destination(e, target, i);
                e.mem.set_u32(dst, x87_quiet_bits(value.to_bits()));
                i += 1;
            }
            let result = typed_call!(
                FAMILY,
                0x00e5_8f10,
                solve(
                    e,
                    status,
                    system,
                    column,
                    target,
                    iterations,
                    x87_quiet(tolerance)
                )
            );
            if e.mem.u8(result.addr()) == 0 {
                success = false;
                break;
            }
            let mut i = 0;
            while i < rows(e, solution) {
                let src = destination(e, column, i);
                let dst = position(e, solution, i, j);
                e.mem.set_u32(dst, x87_quiet_bits(e.mem.u32(src)));
                i += 1;
            }
            j += 1;
        }
        e.mem.set_u8(out.addr(), u8::from(success));
        release(e, target);
        release(e, column);
    });
    out
}
