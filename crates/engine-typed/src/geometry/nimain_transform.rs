//! The NiMain maths of this batch: the four-float value's arithmetic and comparisons are in
//! [`super::vectors`]; here the texture transform's matrix update, constructor, load, save and
//! comparison (`00a88cd0`, `00a88eb0`, `00a88f00`, `00a88c60`, `00a88f80`), the point
//! transforms and rotations the start-up installs as callbacks (`00a74880`, `00a74900`,
//! `00a74bc0`, `00a74cb0`, with the setters `00a74d80`/`00a74d90` and the installer
//! `00a74da0`), and the CPU probe `00a74a10` that chooses the transform mode.
//!
//! The x87 chains are the translations' own: each product and sum is one x87 helper in the
//! exe's operand order, and every stored float is rounded to a float, as the exe does under
//! either control word. The probe asks the host's `CPUID` (the real instruction on x86, the
//! fixed x86-64 answer elsewhere); a fault is modelled as the instruction answering `None`.

use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `_ftol2` (`00ec62c0`): the value in ST0 as an integer.
const FTOL: u32 = 0x00ec_62c0;
/// The `float` 2π.
const TWO_PI: u32 = 0x011a_b590;
/// The `double` 512.0.
const TABLE_ENTRIES_PER_TURN: u32 = 0x0102_8338;
/// The 512-entry `float` tables the angle is looked up in.
const TABLE_A: u32 = 0x011f_52e0;
const TABLE_B: u32 = 0x011f_4ae0;
/// The point loader and saver.
const POINT_LOAD: u32 = 0x00a6_8c80;
const POINT_SAVE: u32 = 0x00a6_8ce0;
/// The two-float point comparison.
const POINT_DIFFERS: u32 = 0x0051_c330;

/// The texture transform as the PC code uses it (Xbox PDB `NiTextureTransform`, PC offsets).
const TRANSLATE: u32 = 0;
const ROTATE: u32 = 8;
const SCALE: u32 = 0xc;
const CENTER: u32 = 0x14;
const MATRIX_DIRTY: u32 = 0x1c;
const MATRIX: u32 = 0x20;
const METHOD: u32 = 0x44;

/// `FLD dword` of the float at `address`.
fn load(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// A `float` memory operand of an x87 arithmetic instruction at `address`.
fn operand(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}

/// `FSTP dword` of `value` to `address`.
fn store(e: &mut Engine, address: u32, value: f64) {
    e.mem.set_u32(address, x87_store32(value));
}

// Typed from 00a88cd0
/// Rebuilds the transform's matrix: the angle index is `_ftol2(512.0 / 2π * rotate) & 0x1ff`,
/// the table entries `A` and `B` are kept as floats, and by method (+0x44) the first two
/// rows are built (method 0, 1 and 2 as the translation's doc gives); the third row is
/// `(0, 0, 1)`. Any other method leaves the matrix alone. Each product and sum is one x87
/// instruction; every stored element is rounded to a float. Clears the dirty byte.
pub fn matrix_update(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let per_turn = x87_div(
        e.mem.f64(TABLE_ENTRIES_PER_TURN),
        x87_load32(e.mem.u32(TWO_PI)),
    );
    let angle = x87_mul(per_turn, operand(e, base + ROTATE));
    let index = e.call(FTOL, &args![angle]).u32() & 0x1ff;
    let a_bits = x87_quiet_bits(e.mem.u32(TABLE_A + index * 4));
    let b_bits = x87_quiet_bits(e.mem.u32(TABLE_B + index * 4));
    let a = x87_load32(a_bits);
    let b = x87_load32(b_bits);
    let method = e.mem.u32(base + METHOD);
    let (m02, m12) = match method {
        0 => {
            let sx = load(e, base + SCALE);
            store(e, base + MATRIX + 0xc, x87_mul(sx, a));
            store(e, base + MATRIX, x87_mul(sx, b));
            store(e, base + MATRIX + 0x18, 0.0);
            let sy = load(e, base + SCALE + 4);
            let m11 = x87_mul(sy, b);
            let minus_a = -a;
            store(
                e,
                base + MATRIX + 4,
                x87_mul(minus_a, operand(e, base + SCALE + 4)),
            );
            store(e, base + MATRIX + 0x10, m11);
            store(e, base + MATRIX + 0x1c, 0.0);
            let d = x87_sub(load(e, base + TRANSLATE + 4), operand(e, base + CENTER + 4));
            let ex = x87_sub(load(e, base + TRANSLATE), operand(e, base + CENTER));
            let b_d = x87_mul(b, d);
            let a_e = x87_mul(a, ex);
            let sum = x87_add(b_d, a_e);
            let m12 = x87_add(sum, load(e, base + CENTER + 4));
            let minus_a_d = x87_mul(minus_a, d);
            let e_b = x87_mul(ex, b);
            (x87_add(e_b, minus_a_d), m12)
        }
        1 => {
            let m10 = x87_mul(-a, operand(e, base + SCALE + 4));
            let sx = load(e, base + SCALE);
            store(e, base + MATRIX, x87_mul(sx, b));
            store(e, base + MATRIX + 0xc, m10);
            store(e, base + MATRIX + 0x18, 0.0);
            let m11 = x87_mul(load(e, base + SCALE + 4), b);
            store(e, base + MATRIX + 4, x87_mul(load(e, base + SCALE), a));
            store(e, base + MATRIX + 0x10, m11);
            store(e, base + MATRIX + 0x1c, 0.0);
            let d = x87_sub(load(e, base + TRANSLATE + 4), operand(e, base + CENTER + 4));
            let f = x87_sub(-load(e, base + CENTER), operand(e, base + TRANSLATE));
            let b_d = x87_mul(b, d);
            let a_f = x87_mul(a, f);
            let difference = x87_sub(b_d, a_f);
            let scaled = x87_mul(difference, operand(e, base + SCALE + 4));
            let m12 = x87_add(scaled, operand(e, base + CENTER + 4));
            let b_f = x87_mul(b, f);
            let a_d = x87_mul(a, d);
            let sum = x87_add(a_d, b_f);
            (x87_mul(sum, operand(e, base + SCALE)), m12)
        }
        2 => {
            let minus_a = -a;
            let m10 = x87_mul(minus_a, operand(e, base + SCALE));
            let sx = load(e, base + SCALE);
            store(e, base + MATRIX, x87_mul(sx, b));
            store(e, base + MATRIX + 0xc, m10);
            store(e, base + MATRIX + 0x18, 0.0);
            let m11 = x87_mul(-b, operand(e, base + SCALE + 4));
            let m01 = x87_mul(minus_a, load(e, base + SCALE + 4));
            store(e, base + MATRIX + 4, m01);
            store(e, base + MATRIX + 0x10, m11);
            store(e, base + MATRIX + 0x1c, 0.0);
            let ty_cy = x87_add(load(e, base + TRANSLATE + 4), operand(e, base + CENTER + 4));
            let g = x87_sub(1.0, ty_cy);
            let h = x87_sub(load(e, base + CENTER), operand(e, base + TRANSLATE));
            let h_a = x87_mul(h, a);
            let b_g = x87_mul(b, g);
            let sum = x87_add(h_a, b_g);
            let m12 = x87_add(sum, operand(e, base + CENTER + 4));
            let tx_cx = x87_sub(load(e, base + TRANSLATE), operand(e, base + CENTER));
            let b_t = x87_mul(b, tx_cx);
            let a_g = x87_mul(a, g);
            (x87_add(a_g, b_t), m12)
        }
        _ => {
            e.mem.set_u8(base + MATRIX_DIRTY, 0);
            return;
        }
    };
    let m02 = x87_add(m02, operand(e, base + CENTER));
    store(e, base + MATRIX + 8, m02);
    store(e, base + MATRIX + 0x14, m12);
    store(e, base + MATRIX + 0x20, 1.0);
    e.mem.set_u8(base + MATRIX_DIRTY, 0);
}

// Typed from 00a88eb0
/// Constructor from a translation, a rotation, a scale, a center (the points by pointer, two
/// words each, copied as words; the rotation through `FLD`/`FSTP`) and the method; then
/// builds the matrix ([`matrix_update`]). Returns `this`.
pub fn transform_construct(
    e: &mut Engine,
    this: Ptr,
    translate: Ptr,
    rotate: f32,
    scale: Ptr,
    center: Ptr,
    method: u32,
) -> Ptr {
    let base = this.addr();
    let word = e.mem.u32(translate.addr());
    e.mem.set_u32(base, word);
    let second = e.mem.u32(translate.addr() + 4);
    e.mem
        .set_u32(base + ROTATE, x87_quiet_bits(rotate.to_bits()));
    e.mem.set_u32(base + 4, second);
    for (point, offset) in [(scale, SCALE), (center, CENTER)] {
        let first = e.mem.u32(point.addr());
        e.mem.set_u32(base + offset, first);
        let second = e.mem.u32(point.addr() + 4);
        e.mem.set_u32(base + offset + 4, second);
    }
    e.mem.set_u32(base + METHOD, method);
    typed_call!(FAMILY, 0x00a8_8cd0, matrix_update(e, this));
    this
}

// Typed from 00a88f00
/// Loads the transform from a stream: the translation and scale through the point loader
/// (`00a68c80`), then two 4-byte reads through the function pointer at +8 of the stream's
/// file object (`stream` +0x24c), each `(file, buffer, 4, &size, 1)` with `size` set to 4 and
/// its answer added to the file's +4: the rotation into +8, then the method into a local
/// whose first value is `this`, stored at +0x44; then the center through the point loader,
/// and the dirty byte set.
pub fn transform_load(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(POINT_LOAD, &args![base, stream]);
    e.call(POINT_LOAD, &args![base + SCALE, stream]);
    e.with_stack(8, |e, locals| {
        let size = locals.addr();
        let method = locals.addr() + 4;
        e.mem.set_u32(method, base);
        for buffer in [base + ROTATE, method] {
            let file = e.mem.u32(stream.addr() + 0x24c);
            let read = e.mem.u32(file + 8);
            e.mem.set_u32(size, 4);
            let count = e.call(read, &args![file, buffer, 4u32, size, 1u32]).u32();
            let position = e.mem.u32(file + 4);
            e.mem.set_u32(file + 4, position.wrapping_add(count));
        }
        let value = e.mem.u32(method);
        e.mem.set_u32(base + METHOD, value);
    });
    e.call(POINT_LOAD, &args![base + CENTER, stream]);
    e.mem.set_u8(base + MATRIX_DIRTY, 1);
}

// Typed from 00a88c60
/// The transforms' inequality (`thiscall`, the other transform; `RET 4`): 1 as soon as the
/// rotation, the translation's x or its y differ (`FUCOMPP`: a NaN differs from everything),
/// the scale points differ, the methods differ, or the center points differ; otherwise 0.
pub fn transform_differs(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let base = this.addr();
    let other_base = other.addr();
    for offset in [ROTATE, TRANSLATE, TRANSLATE + 4] {
        if load(e, base + offset) != load(e, other_base + offset) {
            return 1;
        }
    }
    if e.call(POINT_DIFFERS, &args![base + SCALE, other_base + SCALE])
        .u8()
        != 0
    {
        return 1;
    }
    if e.mem.u32(base + METHOD) != e.mem.u32(other_base + METHOD) {
        return 1;
    }
    if e.call(POINT_DIFFERS, &args![base + CENTER, other_base + CENTER])
        .u8()
        != 0
    {
        return 1;
    }
    0
}

// Typed from 00a88f80
/// Saves the transform to a stream (`thiscall`, the stream; `RET 4`): the translation and
/// scale through the point saver (`00a68ce0`), then the rotation (+8) and the method
/// (+0x44), 4 bytes each, through the stream output's write function (`NiStream` +0x250,
/// the function +0xc, the position +4 advanced by its answer; the byte count in the stream
/// argument's own word), then the center through the point saver.
pub fn transform_save(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    e.call(POINT_SAVE, &args![base, stream]);
    e.call(POINT_SAVE, &args![base + SCALE, stream]);
    e.with_stack(4, |e, count| {
        let count = count.addr();
        e.mem.set_u32(count, stream.addr());
        for source in [base + ROTATE, base + METHOD] {
            let output = e.mem.u32(stream.addr() + 0x250);
            let write = e.mem.u32(output + 0xc);
            e.mem.set_u32(count, 4);
            let done = e
                .call(write, &args![output, source, 4u32, count, 1u32])
                .u32();
            let position = e.mem.u32(output + 4);
            e.mem.set_u32(output + 4, position.wrapping_add(done));
        }
    });
    e.call(POINT_SAVE, &args![base + CENTER, stream]);
}

// Typed from 00a74cb0
/// A rotation callback (`cdecl`: the count (low 16 bits), source points, destination points,
/// a 3x3 matrix): destination row `r` is `(m[3r] * x + y * m[3r+1]) + z * m[3r+2]`, one x87
/// instruction at a time, each row stored before the next reads the source again.
pub fn rotate_points(e: &mut Engine, count: u16, source: Ptr, destination: Ptr, matrix: Ptr) {
    let matrix = matrix.addr();
    let mut source = source.addr();
    let mut destination = destination.addr();
    let mut i = 0u32;
    while i < u32::from(count) {
        for row in 0..3u32 {
            let m = matrix + 0xc * row;
            let first = x87_mul(load(e, m), operand(e, source));
            let second = x87_mul(load(e, source + 4), operand(e, m + 4));
            let sum = x87_add(first, second);
            let third = x87_mul(load(e, source + 8), operand(e, m + 8));
            let sum = x87_add(sum, third);
            store(e, destination + 4 * row, sum);
        }
        i += 1;
        source = source.wrapping_add(0xc);
        destination = destination.wrapping_add(0xc);
    }
}

// Typed from 00a74bc0
/// A transform callback (`cdecl`: the count, source points, destination points and a
/// transform: a 3x3 matrix, the translation at +0x24 and the scale at +0x30): destination
/// row `r` is `((m[3r] * x + y * m[3r+1]) + z * m[3r+2]) * scale + t[r]`, one x87
/// instruction at a time.
pub fn transform_points(e: &mut Engine, count: u16, source: Ptr, destination: Ptr, transform: Ptr) {
    let transform = transform.addr();
    let mut source = source.addr();
    let mut destination = destination.addr();
    let mut i = 0u32;
    while i < u32::from(count) {
        for row in 0..3u32 {
            let m = transform + 0xc * row;
            let first = x87_mul(load(e, m), operand(e, source));
            let second = x87_mul(load(e, source + 4), operand(e, m + 4));
            let sum = x87_add(first, second);
            let third = x87_mul(load(e, source + 8), operand(e, m + 8));
            let sum = x87_add(sum, third);
            let scaled = x87_mul(sum, operand(e, transform + 0x30));
            let moved = x87_add(scaled, operand(e, transform + 0x24 + 4 * row));
            store(e, destination + 4 * row, moved);
        }
        i += 1;
        source = source.wrapping_add(0xc);
        destination = destination.wrapping_add(0xc);
    }
}

// Typed from 00a74880
/// The same rotation of `count` points with the exe's other instruction order: each row is
/// `(x * m[3r] + y * m[3r+1]) + z * m[3r+2]`, the x87 stack interleaving the rows (the first
/// row is stored after the second row's `y` and `z` products are taken, the second after
/// the third's), so a source that is also the destination is read and written in that
/// order.
pub fn rotate_points_interleaved(
    e: &mut Engine,
    count: u16,
    source: Ptr,
    destination: Ptr,
    matrix: Ptr,
) {
    let m = matrix.addr();
    let mut s = source.addr();
    let mut d = destination.addr();
    for _ in 0..count {
        let a = x87_mul(load(e, s), operand(e, m));
        let b = x87_mul(load(e, s + 4), operand(e, m + 4));
        let c = x87_mul(load(e, s + 8), operand(e, m + 8));
        let ab = x87_add(a, b);
        let dx = x87_mul(load(e, s), operand(e, m + 0xc));
        let first = x87_add(c, ab);
        let ey = x87_mul(load(e, s + 4), operand(e, m + 0x10));
        let fz = x87_mul(load(e, s + 8), operand(e, m + 0x14));
        store(e, d, first);
        let de = x87_add(dx, ey);
        let gx = x87_mul(load(e, s), operand(e, m + 0x18));
        let second = x87_add(de, fz);
        let hy = x87_mul(load(e, s + 4), operand(e, m + 0x1c));
        let iz = x87_mul(load(e, s + 8), operand(e, m + 0x20));
        let gh = x87_add(gx, hy);
        store(e, d + 4, second);
        let third = x87_add(gh, iz);
        s = s.wrapping_add(0xc);
        d = d.wrapping_add(0xc);
        store(e, d.wrapping_sub(4), third);
    }
}

// Typed from 00a74900
/// The same transform of `count` points with the scale applied to the matrix first: the
/// translation and the scale are copied (`FLD`/`FSTP`, which quiets a signalling NaN) into
/// the frame, the nine matrix entries multiplied by the scale into a local matrix (`m[i] *
/// scale`, the last one `scale * m[8]`), then each destination row is
/// `((x * l[3r] + y * l[3r+1]) + z * l[3r+2]) + t[r]` in the exe's interleaved order. All
/// source reads of a point come before its stores.
pub fn transform_points_scaled(
    e: &mut Engine,
    count: u16,
    source: Ptr,
    destination: Ptr,
    transform: Ptr,
) {
    let t = transform.addr();
    // Frame: the scaled matrix (9 floats), the translation (3 floats), the scale.
    e.with_stack(0x34, |e, frame| {
        let local = frame.addr();
        let tx = local + 0x24;
        let ty = local + 0x28;
        let tz = local + 0x2c;
        let scale_at = local + 0x30;
        for (to, from) in [(tx, 0x24u32), (ty, 0x28), (tz, 0x2c), (scale_at, 0x30)] {
            let value = load(e, t + from);
            store(e, to, value);
        }
        let scale = load(e, scale_at);
        let first = x87_mul(load(e, t), scale);
        store(e, local, first);
        for i in 1..8u32 {
            let scaled = x87_mul(load(e, t + 4 * i), scale);
            store(e, local + 4 * i, scaled);
        }
        let last = x87_mul(scale, operand(e, t + 0x20));
        store(e, local + 0x20, last);

        let l = local;
        let mut s = source.addr();
        let mut d = destination.addr();
        for _ in 0..count {
            let a = x87_mul(load(e, s), operand(e, l));
            let b = x87_mul(load(e, s + 4), operand(e, l + 4));
            let c = x87_mul(load(e, s + 8), operand(e, l + 8));
            let ab = x87_add(a, b);
            let dx = x87_mul(load(e, s), operand(e, l + 0xc));
            let r0 = x87_add(c, ab);
            let ey = x87_mul(load(e, s + 4), operand(e, l + 0x10));
            let fz = x87_mul(load(e, s + 8), operand(e, l + 0x14));
            let de = x87_add(dx, ey);
            let first = x87_add(r0, operand(e, tx));
            let l6 = load(e, l + 0x18);
            let fde = x87_add(fz, de);
            let gx = x87_mul(l6, operand(e, s));
            let l7 = load(e, l + 0x1c);
            let l8 = load(e, l + 0x20);
            let hy = x87_mul(l7, operand(e, s + 4));
            let second = x87_add(fde, operand(e, ty));
            let iz = x87_mul(l8, operand(e, s + 8));
            let gh = x87_add(gx, hy);
            store(e, d, first);
            let ghi = x87_add(iz, gh);
            store(e, d + 4, second);
            let third = x87_add(ghi, operand(e, tz));
            s = s.wrapping_add(0xc);
            d = d.wrapping_add(0xc);
            store(e, d.wrapping_sub(4), third);
        }
    });
}

/// `011f4a54` (the probe done), `011f4a50` (the mode) and `011f4a58` (the feature word).
const SETUP_DONE_FLAG: u32 = 0x011f_4a54;
const MODE_WORD: u32 = 0x011f_4a50;
const FEATURE_WORD: u32 = 0x011f_4a58;

/// The probe's body with `CPUID` given as `cpuid(EAX)`, answering `[EAX, EBX, ECX, EDX]` or
/// `None` when it faults (the exe's three `__except` handlers).
fn probe_cpu(e: &mut Engine, mut ask: impl FnMut(u32) -> Option<[u32; 4]>) {
    e.mem.set_u8(SETUP_DONE_FLAG, 1);
    let Some(answer) = ask(0x8000_0000) else {
        e.mem.set_u32(MODE_WORD, 0);
        return;
    };
    e.mem.set_u32(FEATURE_WORD, answer[0]);
    let leaf = e.mem.u32(FEATURE_WORD) & 0x8000_0000;
    if leaf != 0 {
        match ask(leaf) {
            Some(answer) => e.mem.set_u32(FEATURE_WORD, answer[0]),
            None => e.mem.set_u32(FEATURE_WORD, 0),
        }
        if e.mem.u32(FEATURE_WORD) & 0x8000_0000 != 0 {
            e.mem.set_u32(MODE_WORD, 6);
            return;
        }
    }
    let Some(answer) = ask(1) else {
        e.mem.set_u32(MODE_WORD, 0);
        return;
    };
    e.mem.set_u32(FEATURE_WORD, answer[3]);
    if e.mem.u32(FEATURE_WORD) & 0x0080_0000 == 0 {
        if e.mem.u32(FEATURE_WORD) & 0x8000 != 0 {
            e.mem.set_u32(MODE_WORD, 3);
        } else {
            e.mem.set_u32(MODE_WORD, 1);
        }
    } else if e.mem.u32(FEATURE_WORD) & 0x8000 == 0 {
        e.mem.set_u32(MODE_WORD, 2);
    } else {
        e.mem.set_u32(MODE_WORD, 4);
        if e.mem.u32(FEATURE_WORD) & 0x0200_0000 != 0 {
            e.mem.set_u32(MODE_WORD, 5);
        }
    }
}

// Typed from 00a74a10
/// Probes the CPU with `CPUID` to choose the mode word at `011f4a50` (see the translation's
/// doc): 6 when the extended leaf answers with bit 31 set (twice), otherwise from leaf 1's
/// feature word: 1, 3, 2, 4 or 5; 0 when the instruction faults (the exe's exception
/// handlers, modelled as `CPUID` answering `None`).
pub fn probe_processor(e: &mut Engine) {
    probe_cpu(e, engine_core::processor::host_cpuid);
}

// Typed from 00a74d80
/// Stores its argument at `011aa04c`.
pub fn set_second_callback(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x011a_a04c, value);
}

// Typed from 00a74d90
/// Stores its argument at `011aa050`.
pub fn set_first_callback(e: &mut Engine, value: u32) {
    e.mem.set_u32(0x011a_a050, value);
}

// Typed from 00a74da0
/// The last step of the start-up `00a89cc0` (no arguments): when the byte `011f4a54` is 0
/// runs `00a74a10`; sets the callbacks `00a74bc0` (`00a74d90`) and `00a74cb0` (`00a74d80`);
/// and when the word `011f4a50` is from 1 to 6 (signed) sets `00a74900` and `00a74880` the
/// same way.
pub fn install_transform_callbacks(e: &mut Engine) {
    if e.mem.u8(SETUP_DONE_FLAG) == 0 {
        typed_call!(FAMILY, 0x00a7_4a10, probe_processor(e));
    }
    typed_call!(FAMILY, 0x00a7_4d90, set_first_callback(e, 0x00a7_4bc0));
    typed_call!(FAMILY, 0x00a7_4d80, set_second_callback(e, 0x00a7_4cb0));
    let mode = e.mem.u32(MODE_WORD) as i32;
    if (1..=6).contains(&mode) {
        typed_call!(FAMILY, 0x00a7_4d90, set_first_callback(e, 0x00a7_4900));
        typed_call!(FAMILY, 0x00a7_4d80, set_second_callback(e, 0x00a7_4880));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs [`probe_cpu`] with the answers of the first and second extended leaf and of leaf 1
    /// (`None`: the instruction faults); the mode word, the feature word and the leaves asked
    /// for.
    fn probe(
        first: Option<u32>,
        second: Option<u32>,
        features: Option<u32>,
    ) -> (u32, u32, Vec<u32>) {
        let mut e = Engine::new();
        e.map(0x011f_4000, 0x1000);
        let mut leaves = vec![];
        let mut extended = 0;
        probe_cpu(&mut e, |leaf| {
            leaves.push(leaf);
            if leaf == 1 {
                return features.map(|edx| [0, 0, 0, edx]);
            }
            extended += 1;
            let answer = if extended == 1 { first } else { second };
            answer.map(|eax| [eax, 0, 0, 0])
        });
        assert_eq!(e.mem.u8(SETUP_DONE_FLAG), 1);
        (e.mem.u32(MODE_WORD), e.mem.u32(FEATURE_WORD), leaves)
    }

    #[test]
    fn a_second_extended_answer_with_bit_31_selects_mode_six() {
        let (mode, feature, leaves) = probe(Some(0x8000_0008), Some(0x8000_0001), Some(0));
        assert_eq!((mode, feature), (6, 0x8000_0001));
        assert_eq!(leaves, vec![0x8000_0000, 0x8000_0000]);
    }

    #[test]
    fn feature_bits_select_the_mode() {
        for (features, mode) in [
            (0u32, 1u32),
            (0x8000, 3),
            (0x80_0000, 2),
            (0x80_8000, 4),
            (0x0280_8000, 5),
            (0x0200_0000, 1),
        ] {
            let (found, feature, leaves) = probe(Some(0x7fff_ffff), None, Some(features));
            assert_eq!(found, mode, "{features:#x}");
            assert_eq!(feature, features);
            assert_eq!(leaves, vec![0x8000_0000, 1]);
        }
    }

    #[test]
    fn faults_set_the_mode_to_zero_or_fall_through() {
        let (mode, feature, leaves) = probe(None, None, Some(0x80_8000));
        assert_eq!((mode, feature, leaves), (0, 0, vec![0x8000_0000]));
        let (mode, _, leaves) = probe(Some(0x8000_0000), None, Some(0x0280_8000));
        assert_eq!(mode, 5);
        assert_eq!(leaves, vec![0x8000_0000, 0x8000_0000, 1]);
        let (mode, _, _) = probe(Some(0x7fff_ffff), None, None);
        assert_eq!(mode, 0);
    }

    #[test]
    fn a_clear_second_answer_carries_on_with_leaf_one() {
        let (mode, _, leaves) = probe(Some(0x8000_0000), Some(1), Some(0x80_8000));
        assert_eq!(mode, 4);
        assert_eq!(leaves, vec![0x8000_0000, 0x8000_0000, 1]);
    }
}
