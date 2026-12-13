//! The platform's D3DX (`d3dx9_38.dll`), the maintainer's decision (2026-10-22, option b): D3DX
//! is Microsoft's code, a platform layer like the Win32 imports, so it is not translated. Each
//! function the game reaches is written here from its documented meaning and matched bit for
//! bit against what the player's DLL answers: `scripts/d3dx-measure` calls the DLL in a 32-bit
//! process on many inputs (random, edge cases, NaN/Inf/denormals, out and in pointers the same)
//! and records inputs and results; the tests here check against those records. The DLL picks a
//! CPU-specific path, so the records are the measuring machine's (AMD Ryzen AI 9 HX 370,
//! 2026-10-22).
//!
//! Functions reached so far (import slots of FalloutNV.exe 1.4.0.525):
//! - `D3DXMatrixMultiply` (slot `00fdf424`, thunk `00ee6de0`): first reached by
//!   `Do_SetCameraData` `00e6c780` in `NiDX9Renderer::Initialize` `00e72e60`.
//! - `D3DXMatrixMultiplyTranspose` (slot `00fdf410`, thunk `00ee6dfe`): first reached
//!   by `00e83db0` < `00e826d0` < `00bca980` (a shader pass's set-up, in `00b994f0`).
//! - `D3DXMatrixTranspose` (slot `00fdf42c`, thunk `00ee6dd4`): written ahead, from the same
//!   measurement.
//! - `D3DXVec3TransformNormal` (slot `00fdf420`, thunk `00ee6df2`) and `D3DXVec4Transform`
//!   (slot `00fdf3ec`): written ahead, from the same measurement. `D3DXVec3TransformCoord` is
//!   not: its division is not a plain divide (results 1-2 ulp below `x / w`, also for `w` = 2: a
//!   reciprocal estimate and refinement, CPU-specific), not modelled yet.
//! - `D3DXMatrixRotationYawPitchRoll` (slot `00fdf40c`, thunk `00ee6e04`, called from `00bb2fc0`):
//!   the DLL's SSE2 quaternion (its own packed sine and cosine) and x87 matrix, followed
//!   instruction by instruction from a private analysis of the player's DLL (no bytes copied);
//!   52,000 measured calls match.
//! - `D3DXVec3Normalize` (slot `00fdf41c`, thunk `00ee6dec`, called from `00b7dab0` <
//!   `00b9a120`): the DLL's SSE2 version (the processor's `RSQRTSS` estimate and one Newton
//!   step), from the same private analysis; all 4000 measured calls match.
//! - `D3DXVec3TransformCoord` (thunk `00ee6df8`), `D3DXMatrixInverse` (`00ee6dda`),
//!   `D3DXPlaneNormalize` (`00ee6dce`) and `D3DXPlaneTransform` (`00ee6dc8`; the DLL's table
//!   gives it `D3DXVec4Transform`'s function): their SSE2 versions from the same analysis (the
//!   inverse on a model of its XMM registers, instruction by instruction); `RCPSS`/`RCPPS` and
//!   `RSQRTSS` are the processor's own estimates. The vector transforms take one of two paths by
//!   whether the matrix sits on a 16-byte boundary (which operand comes first in each product,
//!   so which NaN wins). All 20,000 measured calls match (the measured matrices sat off the
//!   boundary).

use crate::{Engine, Ptr};

/// The nine maths imports typed code calls directly (`engine_core::d3dx_direct`), each as the import
/// table registers it at its slot (the layer's imports take these very values) and as itself. The
/// layer hands the table to the core ([`crate::LAYER`]).
pub static DIRECT: engine_core::d3dx_direct::D3dxFns = engine_core::d3dx_direct::D3dxFns {
    matrix_multiply_transpose: (
        crate::entry!(0, matrix_multiply_transpose(Ptr, Ptr, Ptr) -> u32).1,
        matrix_multiply_transpose,
    ),
    vec3_transform_coord: (
        crate::entry!(0, vec3_transform_coord(Ptr, Ptr, Ptr) -> u32).1,
        vec3_transform_coord,
    ),
    plane_transform: (
        crate::entry!(0, plane_transform(Ptr, Ptr, Ptr) -> u32).1,
        plane_transform,
    ),
    vec3_normalize: (
        crate::entry!(0, vec3_normalize(Ptr, Ptr) -> u32).1,
        vec3_normalize,
    ),
    vec3_transform_normal: (
        crate::entry!(0, vec3_transform_normal(Ptr, Ptr, Ptr) -> u32).1,
        vec3_transform_normal,
    ),
    matrix_multiply: (
        crate::entry!(0, matrix_multiply(Ptr, Ptr, Ptr) -> u32).1,
        matrix_multiply,
    ),
    matrix_inverse: (
        crate::entry!(0, matrix_inverse(Ptr, Ptr, Ptr) -> u32).1,
        matrix_inverse,
    ),
    matrix_transpose: (
        crate::entry!(0, matrix_transpose(Ptr, Ptr) -> u32).1,
        matrix_transpose,
    ),
    plane_normalize: (
        crate::entry!(0, plane_normalize(Ptr, Ptr) -> u32).1,
        plane_normalize,
    ),
};

/// IEEE single-precision words, with the NaN rules of the SSE instructions spelled out (an
/// operation with a NaN operand answers its first NaN operand, quieted; an invalid operation
/// answers the default NaN `ffc00000`), so results do not depend on how the compiler orders
/// commutative operations or on the host's NaN rules.
mod single {
    fn is_nan(x: u32) -> bool {
        x & 0x7fff_ffff > 0x7f80_0000
    }

    fn op(x: u32, y: u32, f: fn(f32, f32) -> f32) -> u32 {
        if is_nan(x) {
            return x | 0x0040_0000;
        }
        if is_nan(y) {
            return y | 0x0040_0000;
        }
        let r = f(f32::from_bits(x), f32::from_bits(y));
        if r.is_nan() {
            0xffc0_0000
        } else {
            r.to_bits()
        }
    }

    pub fn mul(x: u32, y: u32) -> u32 {
        op(x, y, |a, b| a * b)
    }

    pub fn add(x: u32, y: u32) -> u32 {
        op(x, y, |a, b| a + b)
    }

    pub fn sub(x: u32, y: u32) -> u32 {
        op(x, y, |a, b| a - b)
    }

    /// `RSQRTSS`: the processor's own reciprocal square root estimate (12 bits, its table is
    /// the processor maker's: the host's answer is the player's on the player's machine).
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    pub fn rsqrt(x: u32) -> u32 {
        #[cfg(target_arch = "x86")]
        use std::arch::x86::{_mm_cvtss_f32, _mm_rsqrt_ss, _mm_set_ss};
        #[cfg(target_arch = "x86_64")]
        use std::arch::x86_64::{_mm_cvtss_f32, _mm_rsqrt_ss, _mm_set_ss};
        // SSE is part of every x86-64 processor and of the targets this builds for.
        unsafe { _mm_cvtss_f32(_mm_rsqrt_ss(_mm_set_ss(f32::from_bits(x)))).to_bits() }
    }

    /// `RCPSS`: the processor's own reciprocal estimate (as [`rsqrt`]).
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    pub fn rcp(x: u32) -> u32 {
        #[cfg(target_arch = "x86")]
        use std::arch::x86::{_mm_cvtss_f32, _mm_rcp_ss, _mm_set_ss};
        #[cfg(target_arch = "x86_64")]
        use std::arch::x86_64::{_mm_cvtss_f32, _mm_rcp_ss, _mm_set_ss};
        unsafe { _mm_cvtss_f32(_mm_rcp_ss(_mm_set_ss(f32::from_bits(x)))).to_bits() }
    }

    /// Whether this processor's `RSQRTSS` and `RCPSS` estimates are the reference machine's
    /// (AMD Ryzen AI 9 HX 370, where the tests' DLL answers were measured; other makers'
    /// tables differ in the last bits): the tests that compare with those answers hold only
    /// on such a processor.
    #[cfg(all(test, any(target_arch = "x86", target_arch = "x86_64")))]
    pub fn reference_estimates() -> bool {
        [
            (0x4000_0000, 0x3f35_0000, 0x3eff_f000),
            (0x4040_0000, 0x3f13_c800, 0x3eaa_a800),
            (0x3f33_3333, 0x3f99_0000, 0x3fb6_e000),
            (0x4640_e6b6, 0x3c13_7800, 0x38a9_e800),
        ]
        .iter()
        .all(|&(x, r, c)| rsqrt(x) == r && rcp(x) == c)
    }

    /// Off x86 the estimates are the model of the reference machine's (engine-core `estimate`,
    /// whose tables were measured on it): the tests compare with its answers there too.
    #[cfg(all(test, not(any(target_arch = "x86", target_arch = "x86_64"))))]
    pub fn reference_estimates() -> bool {
        true
    }

    /// `RCPSS` off x86: the reference machine's, from engine-core's model of it.
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    pub fn rcp(x: u32) -> u32 {
        engine_core::estimate::rcp_model(x)
    }

    /// `RSQRTSS` off x86: the reference machine's, from engine-core's model of it.
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    pub fn rsqrt(x: u32) -> u32 {
        engine_core::estimate::rsqrt_model(x)
    }

    /// `COMISS x, y` then `JNC`: `x >= y` as the flags say it (an unordered compare, a NaN on
    /// either side, sets the carry: false).
    pub fn not_below(x: u32, y: u32) -> bool {
        let (a, b) = (f32::from_bits(x), f32::from_bits(y));
        !(is_nan(x) || is_nan(y)) && a >= b
    }
}

/// The 16 words of a `D3DXMATRIX` (row major) at `at`.
fn matrix(e: &Engine, at: u32) -> [u32; 16] {
    let mut m = [0u32; 16];
    for (i, w) in m.iter_mut().enumerate() {
        *w = e.mem.u32(at.wrapping_add(4 * i as u32));
    }
    m
}

/// `M1 * M2` as the measured DLL works it out. Each word is `sum over k of m1[i][k] * m2[k][j]`
/// in single precision, with these orders (found from the 40010 measured calls, which all match
/// bit for bit, NaN payloads included; the x87 control word and pointer aliasing make no
/// difference):
/// - rows 0, 1 and 2 multiply `m1[i][k] * m2[k][j]`; row 3 multiplies `m2[k][j] * m1[i][k]`
///   (which NaN wins when both are NaNs);
/// - rows 0 and 3 add `(p0 + p1) + (p2 + p3)`; rows 1 and 2 add `((p0 + p1) + p2) + p3`.
///
/// Worked out first with plain single-precision arithmetic in the same order: a NaN anywhere
/// in a word's working (a NaN input, or an invalid product or sum) makes that word NaN, so
/// when no word comes out NaN, every product and sum had ordinary operands and an ordinary
/// result, and each is the same IEEE operation the NaN rules wrap (a product of two ordinary
/// floats is the same either way round): the same bits. Otherwise the NaN rules decide which
/// NaN comes out ([`multiply_exact`]).
pub fn multiply(a: &[u32; 16], b: &[u32; 16]) -> [u32; 16] {
    let f = |w: u32| f32::from_bits(w);
    let mut out = [0u32; 16];
    for i in 0..4 {
        for j in 0..4 {
            let p: [f32; 4] = std::array::from_fn(|k| f(a[4 * i + k]) * f(b[4 * k + j]));
            let sum = if i == 0 || i == 3 {
                (p[0] + p[1]) + (p[2] + p[3])
            } else {
                ((p[0] + p[1]) + p[2]) + p[3]
            };
            out[4 * i + j] = sum.to_bits();
        }
    }
    if out.iter().any(|&w| w & 0x7fff_ffff > 0x7f80_0000) {
        return multiply_exact(a, b);
    }
    out
}

/// [`multiply`] with the NaN rules of the SSE instructions at each product and sum.
fn multiply_exact(a: &[u32; 16], b: &[u32; 16]) -> [u32; 16] {
    let mut out = [0u32; 16];
    for i in 0..4 {
        for j in 0..4 {
            let p: [u32; 4] = std::array::from_fn(|k| {
                if i == 3 {
                    single::mul(b[4 * k + j], a[4 * i + k])
                } else {
                    single::mul(a[4 * i + k], b[4 * k + j])
                }
            });
            out[4 * i + j] = if i == 0 || i == 3 {
                single::add(single::add(p[0], p[1]), single::add(p[2], p[3]))
            } else {
                single::add(single::add(single::add(p[0], p[1]), p[2]), p[3])
            };
        }
    }
    out
}

// Platform: replaces d3dx9_38.dll D3DXMatrixMultiply (import)
/// `D3DXMatrixMultiply(out, m1, m2)` (stdcall): `out = m1 * m2` (row-vector convention:
/// `out[i][j] = sum over k of m1[i][k] * m2[k][j]`, in [`multiply`]'s order), both read before
/// `out` is written, so `out` may be either input (measured); answers `out`.
pub fn matrix_multiply(e: &mut Engine, out: Ptr, m1: Ptr, m2: Ptr) -> u32 {
    let a = matrix(e, m1.addr());
    let b = matrix(e, m2.addr());
    let r = multiply(&a, &b);
    for (i, w) in r.iter().enumerate() {
        e.mem.set_u32(out.addr().wrapping_add(4 * i as u32), *w);
    }
    out.addr()
}

// Platform: replaces d3dx9_38.dll D3DXMatrixMultiplyTranspose (import)
/// `D3DXMatrixMultiplyTranspose(out, m1, m2)` (stdcall): `out = transpose(m1 * m2)`, the
/// product worked out exactly as [`multiply`] (all 4000 measured calls match bit for bit,
/// `measure/d3dx-functions-2026-10-22.tsv`), both inputs read before `out` is written (measured
/// with `out` = `m1`); answers `out`.
pub fn matrix_multiply_transpose(e: &mut Engine, out: Ptr, m1: Ptr, m2: Ptr) -> u32 {
    let a = matrix(e, m1.addr());
    let b = matrix(e, m2.addr());
    let r = multiply(&a, &b);
    for (i, w) in transpose(&r).iter().enumerate() {
        e.mem.set_u32(out.addr().wrapping_add(4 * i as u32), *w);
    }
    out.addr()
}

/// The transpose of a row-major matrix: word `4 * i + j` from word `4 * j + i`.
fn transpose(m: &[u32; 16]) -> [u32; 16] {
    std::array::from_fn(|n| m[4 * (n % 4) + n / 4])
}

/// The words of a vector of `N` floats at `at` (on the stack: no allocation per call).
fn vector<const N: usize>(e: &Engine, at: u32) -> [u32; N] {
    std::array::from_fn(|i| e.mem.u32(at.wrapping_add(4 * i as u32)))
}

/// `D3DXVec3TransformNormal`'s words for `v` and `m`: column `j` is
/// `(m[1][j]*v1 + m[0][j]*v0) + m[2][j]*v2`, each product with the matrix word first (the only
/// order of the products and sums that reproduces all 4000 measured calls bit for bit,
/// `measure/d3dx-functions-2026-10-22.tsv`).
pub fn transform_normal(v: &[u32], m: &[u32; 16]) -> [u32; 3] {
    std::array::from_fn(|j| {
        let p: [u32; 3] = std::array::from_fn(|k| single::mul(m[4 * k + j], v[k]));
        single::add(single::add(p[1], p[0]), p[2])
    })
}

/// `D3DXVec4Transform`'s words for `v` and `m`: column `j` is
/// `(m[3][j]*v3 + m[2][j]*v2) + (m[1][j]*v1 + m[0][j]*v0)`, each product with the matrix word
/// first (the only such order that reproduces all 4000 measured calls bit for bit).
pub fn vec4_transform(v: &[u32], m: &[u32; 16]) -> [u32; 4] {
    std::array::from_fn(|j| {
        let p: [u32; 4] = std::array::from_fn(|k| single::mul(m[4 * k + j], v[k]));
        single::add(single::add(p[3], p[2]), single::add(p[1], p[0]))
    })
}

/// `D3DXVec3Normalize`'s SSE2 version in the DLL (the one its start-up picks on a processor with
/// SSE2 and without 3DNow!, read from the player's d3dx9_38.dll in a private analysis): the
/// squared length `(x*x + y*y) + z*z`; below `2^-46` (`28800000`), or NaN (the compare is
/// unordered), the answer is the zero vector; else one Newton step on the processor's
/// reciprocal square root estimate `r`: `f = (3 - (r*s)*r) * (r * 0.5)` and each component
/// times `f`.
pub fn vec3_normalize_sse2(v: [u32; 3]) -> [u32; 3] {
    use single::{add, mul, sub};
    let s = add(add(mul(v[0], v[0]), mul(v[1], v[1])), mul(v[2], v[2]));
    if !single::not_below(s, 0x2880_0000) {
        return [0; 3];
    }
    let r = single::rsqrt(s);
    let t = mul(mul(r, s), r);
    let f = mul(sub(0x4040_0000, t), mul(r, 0x3f00_0000));
    v.map(|c| mul(c, f))
}

// Platform: replaces d3dx9_38.dll D3DXVec3Normalize (import, thunk 00ee6dec)
/// `D3DXVec3Normalize(out, v)` (stdcall): [`vec3_normalize_sse2`]; the input read before the
/// output is written (out and v may be the same); answers `out`.
pub fn vec3_normalize(e: &mut Engine, out: Ptr, v: Ptr) -> u32 {
    let input: [u32; 3] = std::array::from_fn(|i| e.mem.u32(v.addr() + 4 * i as u32));
    for (i, w) in vec3_normalize_sse2(input).iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *w);
    }
    out.addr()
}

/// Checks a function against a whole measurement file of `scripts/d3dx-measure functions`
/// (the path in `NV_D3DX_FUNCTIONS`; the machine-local file is not committed): the rows of
/// `name`, inputs (one argument's words each, `|` between arguments) and result words. Used by
/// the ignored tests that run on the measuring machine.
#[cfg(test)]
pub(crate) fn measured_rows(name: &str) -> Vec<(String, u16, Vec<Vec<u32>>, String)> {
    let Some(path) = std::env::var_os("NV_D3DX_FUNCTIONS") else {
        return Vec::new();
    };
    let text = std::fs::read_to_string(path).expect("the measurement file");
    let words = |t: &str| -> Vec<u32> {
        t.split(' ')
            .filter(|w| !w.is_empty())
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect()
    };
    text.lines()
        .filter(|l| l.starts_with(name) && l.as_bytes().get(name.len()) == Some(&b'\t'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (
                f[1].to_string(),
                u16::from_str_radix(f[2], 16).unwrap(),
                f[3].split('|').map(words).collect(),
                f[4].to_string(),
            )
        })
        .collect()
}

/// `SHUFPS d, s, imm`: lanes 0 and 1 from `d`, 2 and 3 from `s`, by the immediate's 2-bit fields.
fn shufps(d: [u32; 4], s: [u32; 4], imm: u32) -> [u32; 4] {
    let f = |k: u32| ((imm >> (2 * k)) & 3) as usize;
    [d[f(0)], d[f(1)], s[f(2)], s[f(3)]]
}

/// A packed operation lane by lane, the destination's word first (`MULPS`, `ADDPS`, `SUBPS`).
fn ps(d: [u32; 4], s: [u32; 4], op: fn(u32, u32) -> u32) -> [u32; 4] {
    std::array::from_fn(|i| op(d[i], s[i]))
}

/// `D3DXMatrixInverse`'s SSE2 version in the DLL (the one its start-up picks on a processor with
/// SSE2 and without 3DNow!; the cofactor scheme of Intel's streaming-SIMD 4x4 inverse), followed
/// instruction by instruction from a private analysis of the player's d3dx9_38.dll (no bytes
/// copied) on a model of its XMM registers and stack slots. `None` when the determinant compares
/// equal to zero or is a NaN (the out matrix and the determinant are left as they were); else
/// the determinant and the inverse (the cofactors times one Newton step on the processor's
/// `RCPSS` estimate of 1/det). The x87 control word plays no part.
#[allow(clippy::needless_late_init, unused_assignments)]
pub fn matrix_inverse_sse2(m: &[u32; 16]) -> Option<(u32, [u32; 16])> {
    use single::{add, mul, sub};
    let mut x = [[0u32; 4]; 8];
    x[0] = [0; 4];
    x[2][0] = m[2];
    x[2][1] = m[3];
    x[4][0] = m[10];
    x[4][1] = m[11];
    x[2][2] = m[6];
    x[2][3] = m[7];
    x[4][2] = m[14];
    x[4][3] = m[15];
    x[3][0] = m[8];
    x[3][1] = m[9];
    x[1][0] = m[0];
    x[1][1] = m[1];
    x[3][2] = m[12];
    x[3][3] = m[13];
    x[1][2] = m[4];
    x[1][3] = m[5];
    x[5] = x[2];
    x[5] = shufps(x[5], x[4], 0x88);
    x[4] = shufps(x[4], x[2], 0xdd);
    x[2] = x[4];
    x[2] = ps(x[2], x[5], mul);
    x[2] = shufps(x[2], x[2], 0xb1);
    x[6] = x[2];
    x[6] = shufps(x[6], x[6], 0x4e);
    x[7] = x[3];
    x[3] = shufps(x[3], x[1], 0xdd);
    x[1] = shufps(x[1], x[7], 0x88);
    x[7] = x[3];
    x[3] = ps(x[3], x[6], mul);
    x[6] = ps(x[6], x[1], mul);
    let st_d0 = x[6];
    x[6] = x[7];
    x[7] = ps(x[7], x[2], mul);
    x[2] = ps(x[2], x[1], mul);
    x[3] = ps(x[3], x[7], sub);
    x[7] = x[6];
    x[7] = ps(x[7], x[5], mul);
    x[5] = shufps(x[5], x[5], 0x4e);
    x[7] = shufps(x[7], x[7], 0xb1);
    let st_c0 = x[2];
    x[2] = x[4];
    x[2] = ps(x[2], x[7], mul);
    x[2] = ps(x[2], x[3], add);
    x[3] = x[7];
    x[7] = shufps(x[7], x[7], 0x4e);
    x[3] = ps(x[3], x[1], mul);
    let st_b0 = x[3];
    x[3] = x[4];
    x[3] = ps(x[3], x[7], mul);
    x[7] = ps(x[7], x[1], mul);
    x[2] = ps(x[2], x[3], sub);
    x[3] = x[6];
    x[3] = shufps(x[3], x[3], 0x4e);
    x[3] = ps(x[3], x[4], mul);
    x[3] = shufps(x[3], x[3], 0xb1);
    let st_a0 = x[7];
    x[7] = x[5];
    x[5] = ps(x[5], x[3], mul);
    x[5] = ps(x[5], x[2], add);
    x[2] = x[3];
    x[3] = shufps(x[3], x[3], 0x4e);
    x[2] = ps(x[2], x[1], mul);
    let st_90 = x[4];
    x[4] = x[7];
    x[7] = ps(x[7], x[3], mul);
    x[3] = ps(x[3], x[1], mul);
    x[5] = ps(x[5], x[7], sub);
    x[3] = ps(x[3], x[2], sub);
    x[2] = x[1];
    x[1] = ps(x[1], x[5], mul);
    x[3] = shufps(x[3], x[3], 0x4e);
    x[7] = x[1];
    x[1] = shufps(x[1], x[1], 0x4e);
    let st_e0 = x[5];
    x[1] = ps(x[1], x[7], add);
    x[5] = x[1];
    x[1] = shufps(x[1], x[1], 0xb1);
    x[1][0] = add(x[1][0], x[5][0]);
    let _st_f0 = x[1];
    x[5] = x[6];
    x[5] = ps(x[5], x[2], mul);
    x[5] = shufps(x[5], x[5], 0xb1);
    x[7] = x[5];
    x[5] = shufps(x[5], x[5], 0x4e);
    let st_80 = x[4];
    x[4] = st_90;
    let st_70 = x[6];
    x[6] = x[4];
    x[6] = ps(x[6], x[7], mul);
    x[6] = ps(x[6], x[3], add);
    x[3] = x[4];
    x[3] = ps(x[3], x[5], mul);
    x[3] = ps(x[3], x[6], sub);
    x[6] = x[4];
    x[6] = ps(x[6], x[2], mul);
    x[6] = shufps(x[6], x[6], 0xb1);
    let st_60 = x[5];
    x[5] = st_70;
    let st_50 = x[7];
    x[7] = x[6];
    x[7] = ps(x[7], x[5], mul);
    x[7] = ps(x[7], x[3], add);
    x[3] = x[6];
    x[3] = shufps(x[3], x[3], 0x4e);
    let st_40 = x[4];
    x[4] = x[5];
    x[5] = ps(x[5], x[3], mul);
    let st_30 = x[4];
    x[4] = x[6];
    x[6] = x[7];
    x[6] = ps(x[6], x[5], sub);
    x[5] = st_d0;
    x[7] = st_c0;
    x[5] = ps(x[5], x[7], sub);
    x[5] = shufps(x[5], x[5], 0x4e);
    x[7] = st_80;
    x[4] = ps(x[4], x[7], mul);
    x[3] = ps(x[3], x[7], mul);
    x[5] = ps(x[5], x[4], sub);
    x[2] = ps(x[2], x[7], mul);
    x[3] = ps(x[3], x[5], add);
    x[2] = shufps(x[2], x[2], 0xb1);
    x[4] = x[2];
    x[4] = shufps(x[4], x[4], 0x4e);
    x[5] = st_40;
    let st_20 = x[6];
    x[6] = x[5];
    x[5] = ps(x[5], x[2], mul);
    x[6] = ps(x[6], x[4], mul);
    x[5] = ps(x[5], x[3], add);
    x[3] = x[4];
    x[4] = x[5];
    x[4] = ps(x[4], x[6], sub);
    x[5] = st_a0;
    x[6] = st_b0;
    x[5] = ps(x[5], x[6], sub);
    x[5] = shufps(x[5], x[5], 0x4e);
    x[6] = st_50;
    x[6] = ps(x[6], x[7], mul);
    x[6] = ps(x[6], x[5], sub);
    x[5] = st_60;
    x[7] = ps(x[7], x[5], mul);
    x[6] = ps(x[6], x[7], sub);
    x[5] = st_30;
    x[2] = ps(x[2], x[5], mul);
    x[5] = ps(x[5], x[3], mul);
    x[6] = ps(x[6], x[2], sub);
    x[2] = x[5];
    x[2] = ps(x[2], x[6], add);
    let det = x[1][0];
    // COMISS det, 0 then JZ: equal or unordered.
    if det & 0x7fff_ffff == 0 || det & 0x7fff_ffff > 0x7f80_0000 {
        return None;
    }
    let r = single::rcp(det);
    let rr = mul(r, r);
    let inv = sub(add(r, r), mul(det, rr));
    let inv = [inv; 4];
    let rows = [
        ps(st_e0, inv, mul),
        ps(x[4], inv, mul),
        ps(st_20, inv, mul),
        ps(inv, x[2], mul),
    ];
    let mut out = [0u32; 16];
    for (i, row) in rows.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(row);
    }
    Some((det, out))
}

// Platform: replaces d3dx9_38.dll D3DXMatrixInverse (import, thunk 00ee6dda)
/// `D3DXMatrixInverse(out, determinant out or null, m)` (stdcall): [`matrix_inverse_sse2`]; the
/// matrix read before anything is written; answers `out`, or null (nothing written) for a
/// singular matrix.
pub fn matrix_inverse(e: &mut Engine, out: Ptr, determinant: Ptr, m: Ptr) -> u32 {
    let input = matrix(e, m.addr());
    let Some((det, inverse)) = matrix_inverse_sse2(&input) else {
        return 0;
    };
    if !determinant.is_null() {
        e.mem.set_u32(determinant.addr(), det);
    }
    for (i, w) in inverse.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *w);
    }
    out.addr()
}

// Platform: replaces d3dx9_38.dll D3DXVec3TransformNormal (import)
/// `D3DXVec3TransformNormal(out, v, m)` (stdcall): [`transform_normal`], the inputs read before
/// `out` is written (measured with `out` = `v`); answers `out`.
pub fn vec3_transform_normal(e: &mut Engine, out: Ptr, v: Ptr, m: Ptr) -> u32 {
    let r = transform_normal(&vector::<3>(e, v.addr()), &matrix(e, m.addr()));
    for (i, w) in r.iter().enumerate() {
        e.mem.set_u32(out.addr().wrapping_add(4 * i as u32), *w);
    }
    out.addr()
}

// Platform: replaces d3dx9_38.dll D3DXVec4Transform (import)
/// `D3DXVec4Transform(out, v, m)` (stdcall): [`vec4_transform`], the inputs read before `out`
/// is written (measured with `out` = `v`); answers `out`.
pub fn vec4_transform_import(e: &mut Engine, out: Ptr, v: Ptr, m: Ptr) -> u32 {
    let r = vec4_transform_sse2(
        &vector::<4>(e, v.addr()),
        &matrix(e, m.addr()),
        m.addr() & 0xf == 0,
    );
    for (i, w) in r.iter().enumerate() {
        e.mem.set_u32(out.addr().wrapping_add(4 * i as u32), *w);
    }
    out.addr()
}

/// `D3DXVec4Transform`'s (and `D3DXPlaneTransform`'s: the DLL's table gives both the same
/// function) SSE2 version: column `j` is `(w*m[3][j] + z*m[2][j]) + (y*m[1][j] + x*m[0][j])`.
/// The DLL takes one of two paths by the matrix's address: on a 16-byte boundary each product
/// has the vector's word first, else the matrix's (which NaN wins when both are NaNs; the
/// measured calls of 2026-10-22 all took the second path, [`vec4_transform`]).
pub fn vec4_transform_sse2(v: &[u32], m: &[u32; 16], aligned: bool) -> [u32; 4] {
    if !aligned {
        return vec4_transform(v, m);
    }
    std::array::from_fn(|j| {
        let p: [u32; 4] = std::array::from_fn(|k| single::mul(v[k], m[4 * k + j]));
        single::add(single::add(p[3], p[2]), single::add(p[1], p[0]))
    })
}

// Platform: replaces d3dx9_38.dll D3DXPlaneTransform (import, thunk 00ee6dc8)
/// `D3DXPlaneTransform(out, plane, m)` (stdcall): the DLL's own table points it at the same SSE2
/// function as `D3DXVec4Transform` ([`vec4_transform_sse2`]); answers `out`.
pub fn plane_transform(e: &mut Engine, out: Ptr, plane: Ptr, m: Ptr) -> u32 {
    vec4_transform_import(e, out, plane, m)
}

/// `D3DXPlaneNormalize`'s SSE2 version: as [`vec3_normalize_sse2`] on the normal `(a, b, c)`
/// (all four words zero below `2^-46` or for a NaN), and `d` times the same factor (the factor's
/// word first).
pub fn plane_normalize_sse2(p: [u32; 4]) -> [u32; 4] {
    use single::{add, mul, sub};
    let s = add(add(mul(p[0], p[0]), mul(p[1], p[1])), mul(p[2], p[2]));
    if !single::not_below(s, 0x2880_0000) {
        return [0; 4];
    }
    let r = single::rsqrt(s);
    let t = mul(mul(r, s), r);
    let f = mul(sub(0x4040_0000, t), mul(r, 0x3f00_0000));
    [mul(p[0], f), mul(p[1], f), mul(p[2], f), mul(f, p[3])]
}

// Platform: replaces d3dx9_38.dll D3DXPlaneNormalize (import, thunk 00ee6dce)
/// `D3DXPlaneNormalize(out, plane)` (stdcall): [`plane_normalize_sse2`]; answers `out`.
pub fn plane_normalize(e: &mut Engine, out: Ptr, plane: Ptr) -> u32 {
    let p: [u32; 4] = std::array::from_fn(|i| e.mem.u32(plane.addr() + 4 * i as u32));
    for (i, w) in plane_normalize_sse2(p).iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *w);
    }
    out.addr()
}

/// `D3DXVec3TransformCoord`'s SSE2 version: the homogeneous row
/// `s_j = (y*m[1][j] + x*m[0][j]) + (z*m[2][j] + m[3][j])` (each product with the vector's word
/// first when the matrix is on a 16-byte boundary, the matrix's otherwise), then one Newton
/// step on the processor's `RCPPS` estimate `r` of `1/w` (`w = s_3`):
/// `q = (r + r) - (r*w)*r`, and `x, y, z = q*s_j`.
pub fn vec3_transform_coord_sse2(v: &[u32], m: &[u32; 16], aligned: bool) -> [u32; 3] {
    use single::{add, mul, sub};
    let p = |k: usize, j: usize| {
        if aligned {
            mul(v[k], m[4 * k + j])
        } else {
            mul(m[4 * k + j], v[k])
        }
    };
    let s: [u32; 4] = std::array::from_fn(|j| add(add(p(1, j), p(0, j)), add(p(2, j), m[12 + j])));
    let r = single::rcp(s[3]);
    let q = sub(add(r, r), mul(mul(r, s[3]), r));
    [mul(q, s[0]), mul(q, s[1]), mul(q, s[2])]
}

// Platform: replaces d3dx9_38.dll D3DXVec3TransformCoord (import, thunk 00ee6df8)
/// `D3DXVec3TransformCoord(out, v, m)` (stdcall): [`vec3_transform_coord_sse2`], the path by the
/// matrix's address; the inputs read before `out` is written; answers `out`.
pub fn vec3_transform_coord(e: &mut Engine, out: Ptr, v: Ptr, m: Ptr) -> u32 {
    let r = vec3_transform_coord_sse2(
        &vector::<3>(e, v.addr()),
        &matrix(e, m.addr()),
        m.addr() & 0xf == 0,
    );
    for (i, w) in r.iter().enumerate() {
        e.mem.set_u32(out.addr() + 4 * i as u32, *w);
    }
    out.addr()
}

// Platform: replaces d3dx9_38.dll D3DXMatrixTranspose (import)
/// `D3DXMatrixTranspose(out, m)` (stdcall): `out[i][j] = m[j][i]`, each word copied as a float
/// load and store would copy it (a signalling NaN comes out quiet), except that with `out` the
/// same matrix as `m` the diagonal is not written (it keeps its bits). All 4000 measured calls
/// (`measure/d3dx-functions-2026-10-22.tsv`, both control words, `out` = `m` and not) match
/// this; answers `out`.
pub fn matrix_transpose(e: &mut Engine, out: Ptr, m: Ptr) -> u32 {
    let t = transpose(&matrix(e, m.addr()));
    for (n, w) in t.iter().enumerate() {
        if out == m && n % 5 == 0 {
            continue;
        }
        let quiet = if w & 0x7fff_ffff > 0x7f80_0000 {
            w | 0x0040_0000
        } else {
            *w
        };
        e.mem.set_u32(out.addr().wrapping_add(4 * n as u32), quiet);
    }
    out.addr()
}

/// The packed constants of the DLL's SSE2 sine and cosine (the same word in all four lanes):
/// 2/pi, the three-part pi/2 (1.5703125, 4.837513e-4, 7.5495336e-8, 2.563344e-12), 2^23, the
/// sine's coefficients (-1.9515282e-4, 8.33216e-3, -0.16666655, 1) and the cosine's (2.4433157e-5,
/// -1.3887316e-3, 0.041666646, -0.5, 1).
const TWO_OVER_PI: u32 = 0x3f22_f983;
const PI_OVER_2: [u32; 4] = [0x3fc9_0000, 0x39fd_a000, 0x33a2_2000, 0x2c34_611a];
const TWO_TO_23: u32 = 0x4b00_0000;
const SIN_COEFFICIENTS: [u32; 4] = [0xb94c_a1f0, 0x3c08_839d, 0xbe2a_aaa3, 0x3f80_0000];
const COS_COEFFICIENTS: [u32; 5] = [
    0x37cc_f5ce,
    0xbab6_061a,
    0x3d2a_aaa5,
    0xbf00_0000,
    0x3f80_0000,
];

/// One lane of the DLL's SSE2 sine and cosine of a float (`sin`, `cos` as words), the order of
/// its packed instructions followed one by one: `|x| * 2/pi + 2^23` keeps the quadrant `n` in
/// its low mantissa bits, `k = that - 2^23`, the reduced `r = |x| - k*c1 - k*c2 - k*c3 - k*c4`,
/// `z = r*r`; the sine polynomial `((((s1*z + s2)*z + s3)*z + s4) * r` and the cosine
/// `(((c1*z + c2)*z + c3)*z + c4)*z + c5`; an odd quadrant swaps them; the sine's sign is bit 1
/// of `n - (n & 1)` with the input's sign, the cosine's bit 1 of `n + (n & 1)`. Each operation is
/// the SSE one (first operand's NaN first, the default NaN for an invalid one).
pub fn sse2_sin_cos(x: u32) -> (u32, u32) {
    let abs = x & 0x7fff_ffff;
    let sign = x & 0x8000_0000;
    let biased = single::add(single::mul(abs, TWO_OVER_PI), TWO_TO_23);
    let k = single::sub(biased, TWO_TO_23);
    let mut r = abs;
    for c in PI_OVER_2 {
        r = single::sub(r, single::mul(c, k));
    }
    let z = single::mul(r, r);
    let n = biased & 0x007f_ffff;
    let odd = n & 1;
    let sin_sign = ((n.wrapping_sub(odd) & 2) << 30) ^ sign;
    let cos_sign = (n.wrapping_add(odd) & 2) << 30;
    let swap = odd != 0;
    let mut s = SIN_COEFFICIENTS[0];
    let mut c = COS_COEFFICIENTS[0];
    for i in 1..4 {
        s = single::add(single::mul(s, z), SIN_COEFFICIENTS[i]);
        c = single::add(single::mul(c, z), COS_COEFFICIENTS[i]);
    }
    s = single::mul(s, r);
    c = single::add(single::mul(c, z), COS_COEFFICIENTS[4]);
    if swap {
        (c ^ sin_sign, s ^ cos_sign)
    } else {
        (s ^ sin_sign, c ^ cos_sign)
    }
}

/// `D3DXQuaternionRotationYawPitchRoll`'s SSE2 version in the DLL (the one its start-up picks
/// on a processor with SSE2 and without 3DNow!): the half angles (`0.5 * angle`), their sines
/// and cosines ([`sse2_sin_cos`]), then `x = sy*sr*cp + cy*cr*sp`, `y = -(cy*sr*sp) + sy*cr*cp`,
/// `z = -(sy*cr*sp) + cy*sr*cp`, `w = sy*sr*sp + cy*cr*cp`, each product left to right as the
/// packed multiplies pair the lanes and the negation a sign flip.
pub fn quaternion_rotation_yaw_pitch_roll(yaw: u32, pitch: u32, roll: u32) -> [u32; 4] {
    let half = |a: u32| single::mul(0x3f00_0000, a);
    let (sr, cr) = sse2_sin_cos(half(roll));
    let (sp, cp) = sse2_sin_cos(half(pitch));
    let (sy, cy) = sse2_sin_cos(half(yaw));
    let m = single::mul;
    let first = [
        m(m(cy, cr), sp),
        m(m(sy, cr), cp),
        m(m(cy, sr), cp),
        m(m(cy, cr), cp),
    ];
    let second = [
        m(m(sy, sr), cp),
        m(m(cy, sr), sp) ^ 0x8000_0000,
        m(m(sy, cr), sp) ^ 0x8000_0000,
        m(m(sy, sr), sp),
    ];
    std::array::from_fn(|i| single::add(second[i], first[i]))
}

/// `D3DXMatrixRotationQuaternion`'s x87 version in the DLL (its only one), instruction by
/// instruction at the running thread's precision ([`crate::x87`]): the doubled components and
/// the nine products stored as floats, then `1 - yy - zz`, `xy + wz`, `xz - wy`, `xy - wz`,
/// `1 - xx - zz`, `yz + wx`, `xz + wy`, `yz - wx`, `1 - xx - yy` and the zero and one words.
pub fn matrix_rotation_quaternion(q: &[u32; 4]) -> [u32; 16] {
    use crate::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_store32, x87_sub};
    let [x, y, z, w] = q.map(x87_load32);
    let doubled = |v: f64| x87_store32(x87_add(v, v));
    let (x2, y2, z2) = (doubled(x), doubled(y), doubled(z));
    let wx = x87_store32(x87_mul(w, x87_m32(x2)));
    let wy = x87_store32(x87_mul(w, x87_m32(y2)));
    let z2_value = x87_load32(z2);
    let wz = x87_store32(x87_mul(w, z2_value));
    let xx = x87_store32(x87_mul(x, x87_m32(x2)));
    let xy = x87_store32(x87_mul(x, x87_m32(y2)));
    let xz = x87_store32(x87_mul(x, z2_value));
    let yy = x87_store32(x87_mul(y, x87_m32(y2)));
    let yz = x87_store32(x87_mul(y, z2_value));
    let zz = x87_store32(x87_mul(z2_value, x87_m32(q[2])));
    let one = 1.0f64;
    let load = x87_load32;
    let mut out = [0u32; 16];
    out[0] = x87_store32(x87_sub(x87_sub(one, load(yy)), load(zz)));
    out[1] = x87_store32(x87_add(load(xy), x87_m32(wz)));
    out[2] = x87_store32(x87_sub(load(xz), x87_m32(wy)));
    out[4] = x87_store32(x87_sub(load(xy), x87_m32(wz)));
    let one_less_xx = x87_sub(one, load(xx));
    out[5] = x87_store32(x87_sub(one_less_xx, load(zz)));
    out[6] = x87_store32(x87_add(load(yz), x87_m32(wx)));
    out[8] = x87_store32(x87_add(load(xz), x87_m32(wy)));
    out[9] = x87_store32(x87_sub(load(yz), x87_m32(wx)));
    out[10] = x87_store32(x87_sub(one_less_xx, load(yy)));
    out[15] = 0x3f80_0000;
    out
}

// Platform: replaces d3dx9_38.dll D3DXMatrixRotationYawPitchRoll (import)
/// `D3DXMatrixRotationYawPitchRoll(out, yaw, pitch, roll)` (stdcall, the angles as floats): as
/// the DLL's start-up leaves it on a processor with SSE2 and without 3DNow! (read from the
/// player's d3dx9_38.dll in a private analysis): the angles copied through the x87 (a
/// signalling NaN comes out quiet), [`quaternion_rotation_yaw_pitch_roll`]'s SSE2 version, then
/// [`matrix_rotation_quaternion`]. Matches the 2000 measured calls (both control words,
/// `measure/d3dx-functions-2026-10-22.tsv`) bit for bit; answers `out`. A processor with
/// 3DNow! (the DLL takes another version there) is not modelled.
pub fn matrix_rotation_yaw_pitch_roll(
    e: &mut Engine,
    out: Ptr,
    yaw: u32,
    pitch: u32,
    roll: u32,
) -> u32 {
    let q = quaternion_rotation_yaw_pitch_roll(
        crate::x87::x87_quiet_bits(yaw),
        crate::x87::x87_quiet_bits(pitch),
        crate::x87::x87_quiet_bits(roll),
    );
    let m = matrix_rotation_quaternion(&q);
    for (i, w) in m.iter().enumerate() {
        e.mem.set_u32(out.addr().wrapping_add(4 * i as u32), *w);
    }
    out.addr()
}

/// `D3DXERR_INVALIDDATA`.
pub const D3DXERR_INVALIDDATA: u32 = 0x8876_0b59;
/// `D3DRTYPE_TEXTURE`, `D3DXIFF_DDS`.
const D3DRTYPE_TEXTURE: u32 = 3;
const D3DXIFF_DDS: u32 = 4;
/// `DDS_HEADER` fields (after the 4-byte magic): height, width, depth, mip count, the pixel
/// format's flags, FourCC, bit count and the red, green, blue and alpha masks, `dwCaps2`.
const DDS_HEIGHT: usize = 12;
const DDS_WIDTH: usize = 16;
const DDS_MIP_COUNT: usize = 28;
const DDS_PF_FLAGS: usize = 80;
const DDS_PF_FOURCC: usize = 84;
const DDS_PF_BITS: usize = 88;
const DDS_PF_MASKS: usize = 92;
const DDS_CAPS2: usize = 112;
const DDS_HEADER_SIZE: usize = 128;
const DDPF_ALPHAPIXELS: u32 = 0x1;
const DDPF_FOURCC: u32 = 0x4;
const DDPF_RGB: u32 = 0x40;
const DDSCAPS2_CUBEMAP: u32 = 0x200;
/// `DDSCAPS2_CUBEMAP_POSITIVEX` .. `NEGATIVEZ`.
const DDSCAPS2_ALL_FACES: u32 = 0xfc00;
/// `D3DRTYPE_CUBETEXTURE`.
const D3DRTYPE_CUBETEXTURE: u32 = 5;
const DDSCAPS2_VOLUME: u32 = 0x20_0000;

/// What a DDS file describes (`D3DXIMAGE_INFO`'s words) and where its levels are.
#[derive(Debug, Clone, PartialEq)]
pub struct DdsImage {
    pub width: u32,
    pub height: u32,
    pub mip_levels: u32,
    pub format: u32,
    /// The side of the format's blocks in pixels (4 for DXT, 1 otherwise).
    pub block: u32,
    /// 1, or 6 for a cube map.
    pub faces: u32,
    /// Each level's bytes: (offset in the file, length), largest first, face by face.
    pub levels: Vec<(usize, usize)>,
}

/// The Direct3D 9 format of a DDS pixel format, for the formats measured with the player's
/// DLL (2026-10-22: DXT1, DXT3, DXT5; 24-bit RGB as `D3DFMT_R8G8B8`, 32-bit ARGB with alpha as
/// `D3DFMT_A8R8G8B8`, 16-bit 4444 as `D3DFMT_A4R4G4B4`), with each one's block side and bytes per
/// block. Others are not provided.
fn dds_format(flags: u32, fourcc: u32, bits: u32, masks: [u32; 4]) -> (u32, u32, u32) {
    if flags & DDPF_FOURCC != 0 {
        return match &fourcc.to_le_bytes() {
            b"DXT1" => (fourcc, 4, 8),
            b"DXT2" | b"DXT3" | b"DXT4" | b"DXT5" => (fourcc, 4, 16),
            _ => panic!("D3DX: a DDS file with FourCC {fourcc:#x} is not provided"),
        };
    }
    let alpha = flags & DDPF_ALPHAPIXELS != 0;
    match (flags & DDPF_RGB != 0, bits, masks, alpha) {
        (true, 24, [0xff_0000, 0xff00, 0xff, 0], false) => (20, 1, 3),
        (true, 32, [0xff_0000, 0xff00, 0xff, 0xff00_0000], true) => (21, 1, 4),
        (true, 16, [0xf00, 0xf0, 0xf, 0xf000], true) => (26, 1, 2),
        _ => panic!(
            "D3DX: a DDS pixel format (flags {flags:#x}, {bits} bits, masks {masks:08x?}) is not provided"
        ),
    }
}

/// Reads a DDS file the way the measured DLL does (2026-10-22, 983 of the game's textures and
/// variants of 99 of them): the magic `DDS ` and a 128-byte header; the mip count is the
/// header's field whatever `DDSD_MIPMAPCOUNT` says, 0 counting as 1; the file must hold every
/// level, or the answer is `D3DXERR_INVALIDDATA` (a file one byte short, the header alone, a
/// mip count beyond the data, a broken magic). Not provided (the run stops): other image file
/// formats, volume textures and cube maps without all six faces, more levels than the full chain, and the pixel formats
/// [`dds_format`] doesn't list.
pub fn read_dds(data: &[u8]) -> Result<DdsImage, u32> {
    // Measured: a DDS file with its first byte broken, or cut short of its header, is refused.
    // Anything else that is not a DDS file may be another format the DLL reads: not provided.
    if data.len() < 4 || &data[1..4] != b"DS " {
        panic!("D3DX: image files other than DDS are not provided");
    }
    if data[0] != b'D' || data.len() < DDS_HEADER_SIZE {
        return Err(D3DXERR_INVALIDDATA);
    }
    let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap());
    let caps2 = word(DDS_CAPS2);
    if caps2 & DDSCAPS2_VOLUME != 0 {
        panic!("D3DX: volume DDS files are not provided");
    }
    // A cube map with all six faces (measured: the game's six cube maps, 2026-10-23); one with
    // some faces only is not provided.
    let faces = if caps2 & DDSCAPS2_CUBEMAP != 0 {
        if caps2 & DDSCAPS2_ALL_FACES != DDSCAPS2_ALL_FACES {
            panic!("D3DX: a cube map DDS file without all six faces is not provided");
        }
        6
    } else {
        1
    };
    let (width, height) = (word(DDS_WIDTH), word(DDS_HEIGHT));
    let mip_levels = word(DDS_MIP_COUNT).max(1);
    let full = 32 - width.max(height).max(1).leading_zeros();
    if mip_levels > full {
        panic!("D3DX: a DDS file with {mip_levels} levels for {width}x{height} is not provided");
    }
    let masks = [0, 1, 2, 3].map(|i| word(DDS_PF_MASKS + 4 * i));
    let (format, block, bytes) = dds_format(
        word(DDS_PF_FLAGS),
        word(DDS_PF_FOURCC),
        word(DDS_PF_BITS),
        masks,
    );
    // Each level checked against the data as it is counted, in 64 bits with checked arithmetic:
    // a header's sizes can neither wrap nor overflow into a small one.
    let mut levels = Vec::new();
    let mut at = DDS_HEADER_SIZE as u64;
    for _face in 0..faces {
        for level in 0..mip_levels {
            let (w, h) = ((width >> level).max(1), (height >> level).max(1));
            let end = u64::from(w.div_ceil(block))
                .checked_mul(u64::from(h.div_ceil(block)))
                .and_then(|n| n.checked_mul(u64::from(bytes)))
                .and_then(|size| at.checked_add(size))
                .filter(|&end| end <= data.len() as u64)
                .ok_or(D3DXERR_INVALIDDATA)?;
            levels.push((at as usize, (end - at) as usize));
            at = end;
        }
    }
    Ok(DdsImage {
        width,
        height,
        mip_levels,
        format,
        block,
        faces,
        levels,
    })
}

// Platform: replaces d3dx9_38.dll D3DXGetImageInfoFromFileInMemory (import)
/// `D3DXGetImageInfoFromFileInMemory(data, size, info)` (stdcall): for a DDS file
/// ([`read_dds`]) `D3D_OK` and the `D3DXIMAGE_INFO` (width, height, depth 1, mip levels,
/// format, `D3DRTYPE_TEXTURE` or for a cube map `D3DRTYPE_CUBETEXTURE`, `D3DXIFF_DDS`); a file it
/// refuses answers its error and writes
/// nothing (measured). A null info is not provided.
///
/// With a real device behind one of the game's (`NV_D3D9=real`, Windows) and the DLL installed,
/// the player's DLL answers instead, in this process ([`texture_source`], the texture calls' own
/// rule): it reads every image file format and pixel format D3DX does.
///
/// By default ([`TextureMode::Translated`]) `d3dx_tex` answers first, for every DDS and TGA file it
/// reads (a colour-mapped TGA file's info too, though not its texture); the DLL or the reader below
/// only for the others.
pub fn get_image_info_from_file_in_memory(e: &mut Engine, data: Ptr, size: u32, info: Ptr) -> u32 {
    assert!(
        !info.is_null(),
        "D3DXGetImageInfoFromFileInMemory without an info is not provided"
    );
    let bytes = file_bytes(e, data.addr(), size);
    if texture_mode(e) == TextureMode::Translated {
        match d3dx_tex::get_image_info_from_file_in_memory(&bytes) {
            Ok(image) => {
                note_source(e, TextureSource::Translated);
                for (i, w) in image.words().iter().enumerate() {
                    e.mem.set_u32(info.addr() + 4 * i as u32, *w);
                }
                return 0;
            }
            Err(d3dx_tex::Error::D3dx(hr)) => {
                note_source(e, TextureSource::Translated);
                return hr;
            }
            Err(d3dx_tex::Error::NotProvided(kind, why)) => {
                note_not_translated(e, NotTranslated::Crate(kind), &why);
                if let Some(hr) = unreadable_without_dll(e, None) {
                    return hr;
                }
            }
        }
    }
    #[cfg(windows)]
    if choose_source(e, None) == TextureSource::Dll {
        let before: [u32; 7] = std::array::from_fn(|i| e.mem.u32(info.addr() + 4 * i as u32));
        let (hr, words) =
            super::d3dxreal::image_info(&bytes, before).expect("the DLL was found loaded");
        for (i, w) in words.iter().enumerate() {
            e.mem.set_u32(info.addr() + 4 * i as u32, *w);
        }
        return hr;
    }
    match read_dds(&bytes) {
        Ok(image) => {
            let words = [
                image.width,
                image.height,
                1,
                image.mip_levels,
                image.format,
                if image.faces == 6 {
                    D3DRTYPE_CUBETEXTURE
                } else {
                    D3DRTYPE_TEXTURE
                },
                D3DXIFF_DDS,
            ];
            for (i, w) in words.iter().enumerate() {
                e.mem.set_u32(info.addr() + 4 * i as u32, *w);
            }
            0
        }
        Err(hr) => hr,
    }
}

/// Where the texture calls' answers come from (maintainer, 2026-11-03).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureSource {
    /// The player's `d3dx9_38.dll` in this process (the 64-bit build in the system folder), on
    /// the real device behind the game's (`super::d3dxreal`). Every texture the DLL reads works,
    /// a mod's included: no cache entry is needed.
    Dll,
    /// The machine-local texture cache (`scripts/d3dx-texture-capture`), and why the DLL is not
    /// used: runs without the real Direct3D 9 (tests, other platforms), or a system without the
    /// DLL.
    Cache(&'static str),
    /// `d3dx_tex`: D3DX's texture loading translated, byte for byte the 32-bit DLL's (what the
    /// original game gets), on every platform, no DLL and no cache (maintainer, 2026-11-08).
    Translated,
}

/// What answers the texture calls first (`NV_TEXTURES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureMode {
    /// The default: `d3dx_tex` ([`TextureSource::Translated`]); a file it does not translate goes
    /// on to the DLL or the cache ([`texture_source`]).
    Translated,
    /// `NV_TEXTURES=dll`: the DLL or the cache, as before the translation (the 64-bit DLL's DXT
    /// levels differ from the 32-bit DLL's on 3,420 of the game's textures).
    Dll,
}

/// The texture mode: set by [`set_texture_mode`], else `NV_TEXTURES` (`dll`, or anything else for
/// the translation), read once.
pub fn texture_mode(e: &mut Engine) -> TextureMode {
    if let Some(mode) = state!(e).graphics.d3dx_texture_mode {
        return mode;
    }
    let mode = match std::env::var("NV_TEXTURES").as_deref() {
        Ok("dll") => TextureMode::Dll,
        _ => TextureMode::Translated,
    };
    state!(e).graphics.d3dx_texture_mode = Some(mode);
    mode
}

/// Sets the texture mode (tests; a host that chooses).
pub fn set_texture_mode(e: &mut Engine, mode: TextureMode) {
    state!(e).graphics.d3dx_texture_mode = Some(mode);
}

/// Prints a texture source the first time it answers.
fn note_source(e: &mut Engine, source: TextureSource) {
    if state!(e).graphics.d3dx_texture_sources.contains(&source) {
        return;
    }
    state!(e).graphics.d3dx_texture_sources.push(source);
    match source {
        TextureSource::Dll => eprintln!(
            "D3DX textures: through the player's 64-bit d3dx9_38.dll in this process, on the real device"
        ),
        TextureSource::Cache(why) => {
            eprintln!("D3DX textures: from the texture cache ({why})")
        }
        TextureSource::Translated => eprintln!(
            "D3DX textures: translated (d3dx-tex), byte for byte the 32-bit d3dx9_38.dll's"
        ),
    }
}

/// Why a texture call went to the DLL or the cache, by kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotTranslated {
    /// What `d3dx_tex` leaves to D3DX.
    Crate(d3dx_tex::Untranslated),
    /// A calling thread at an x87 precision other than 24 or 53 bits.
    Precision,
    /// A texture the translation made that the device refuses to create (a format its adapter
    /// table does not take after all).
    Refused,
}

/// Prints once per kind (with the first case's details) what the translation left to the DLL or
/// the cache.
fn note_not_translated(e: &mut Engine, kind: NotTranslated, why: &str) {
    if !state!(e).graphics.d3dx_not_translated.contains(&kind) {
        eprintln!(
            "D3DX textures: {why} is not translated; the player's DLL answers, or without it D3DXERR_INVALIDDATA (once per kind)"
        );
        state!(e).graphics.d3dx_not_translated.push(kind);
    }
}

/// The precision the calling game thread computes in: the precision control of its own x87
/// control word (`FSTCW`, kept in the game thread's block), since D3DX keeps the thread's
/// precision and a texture's bytes depend on it. The game's main thread is at 24 bits once it
/// has made the device (no `D3DCREATE_FPU_PRESERVE`); its loading threads (`BSTaskThread`),
/// which create most textures, at 53. `None` for 64 bits (and the reserved setting), which
/// `d3dx_tex` does not translate and the game never uses: the DLL or the cache answers.
fn calling_precision(e: &mut Engine) -> Option<d3dx_tex::Precision> {
    match engine_core::units::crt::x87_control_word(e) & 0x0300 {
        0x0000 => Some(d3dx_tex::Precision::Single),
        0x0200 => Some(d3dx_tex::Precision::Double),
        _ => None,
    }
}

/// `IDirect3DDevice9::GetDirect3D`, `GetCreationParameters`; `IDirect3D9::Release`,
/// `GetAdapterDisplayMode` (vtable offsets).
const DEVICE_GET_DIRECT3D: u32 = 4 * 6;
const DEVICE_GET_CREATION_PARAMETERS: u32 = 4 * 9;
const DIRECT3D_RELEASE: u32 = 4 * 2;
const DIRECT3D_GET_ADAPTER_DISPLAY_MODE: u32 = 4 * 8;

/// What the game's `device` takes, for the format d3dx-tex picks as D3DX does: of D3DX's format
/// table, the formats the layer's `CheckDeviceFormat` takes as a texture and as a cube texture,
/// asked as the layer's `CreateTexture` and `CreateCubeTexture` ask before they make the texture
/// (`super::d3d9device`: the device's adapter and type, the adapter's display mode's format, usage
/// 0), so every format picked is one they take. A format the player's adapter table has no answer
/// for counts as not taken. Asked once per device. Without a table (unit tests' doubles) the
/// reference machine's lists. When wgpu draws, a format it cannot make is not taken either
/// ([`leave_out_what_wgpu_lacks`]).
fn device_caps(e: &mut Engine, device: Ptr) -> d3dx_tex::Caps {
    if let Some((d, caps)) = &state!(e).graphics.d3dx_caps {
        if *d == device.addr() {
            return caps.clone();
        }
    }
    let mut caps = d3dx_tex::Caps::default();
    if super::d3d9::has_adapter_table(e) {
        let direct3d = e.with_stack(4, |e, slot| {
            let hr = e
                .vcall(device.addr(), DEVICE_GET_DIRECT3D, &[slot.addr()])
                .u32();
            assert_eq!(hr, 0, "GetDirect3D for the texture formats");
            e.mem.u32(slot.addr())
        });
        let (adapter, device_type) = e.with_stack(16, |e, params| {
            let hr = e
                .vcall(
                    device.addr(),
                    DEVICE_GET_CREATION_PARAMETERS,
                    &[params.addr()],
                )
                .u32();
            assert_eq!(hr, 0, "GetCreationParameters for the texture formats");
            (e.mem.u32(params.addr()), e.mem.u32(params.addr() + 4))
        });
        let display = e.with_stack(16, |e, mode| {
            let hr = e
                .vcall(
                    direct3d,
                    DIRECT3D_GET_ADAPTER_DISPLAY_MODE,
                    &[adapter, mode.addr()],
                )
                .u32();
            assert_eq!(hr, 0, "GetAdapterDisplayMode for the texture formats");
            e.mem.u32(mode.addr() + 0xc)
        });
        e.vcall(direct3d, DIRECT3D_RELEASE, &[]);
        let mut takes = |rtype: u32| -> Vec<u32> {
            d3dx_tex::table_formats()
                .filter(|&f| {
                    super::d3d9::captured_format_check(
                        e,
                        &[adapter, device_type, display, 0, rtype, f],
                    ) == Some(0)
                })
                .collect()
        };
        caps.texture_formats = takes(D3DRTYPE_TEXTURE);
        caps.cube_formats = takes(D3DRTYPE_CUBETEXTURE);
    }
    {
        let on_wgpu = super::d3d9real::wgpu_draws();
        #[cfg(test)]
        let on_wgpu = on_wgpu || tests::WGPU_DRAWS.with(std::cell::Cell::get);
        if on_wgpu {
            leave_out_what_wgpu_lacks(&mut caps);
        }
    }
    state!(e).graphics.d3dx_caps = Some((device.addr(), caps.clone()));
    if let Ok(mut seen) = CAPS_SEEN.lock() {
        seen.retain(|(d, _)| *d != device.addr());
        if seen.len() >= 8 {
            seen.remove(0);
        }
        seen.push((device.addr(), caps.clone()));
    }
    caps
}

/// The devices' formats [`device_caps`] worked out (the game has one device; a few kept), copied where a loading
/// thread may read them outside the kernel lock ([`prepare_texture`]); set under the kernel lock, read under this
/// mutex.
static CAPS_SEEN: std::sync::Mutex<Vec<(u32, d3dx_tex::Caps)>> = std::sync::Mutex::new(Vec::new());

/// A texture file's translation worked out ahead on this thread ([`prepare_texture`]): the file's bytes, the
/// precision, the device, the cube flag and what [`translated_texture`] answered.
struct Prepared {
    bytes: Vec<u8>,
    precision: d3dx_tex::Precision,
    device: u32,
    /// The device's formats the translation was worked out for.
    caps: d3dx_tex::Caps,
    cube: bool,
    made: TranslatedTexture,
}

/// What [`translated_texture`] answers.
type TranslatedTexture = Result<(CachedTexture, Vec<Vec<u8>>), d3dx_tex::Error>;

thread_local! {
    static PREPARED: std::cell::RefCell<Option<Prepared>> = const { std::cell::RefCell::new(None) };
}

// The seam `engine_core::texture_ahead` calls (installed by [`super::imports`]).
/// A texture file the game is about to give the renderer (the loading thread's file read before the renderer's
/// source-data lock, the fixes preset's "texture files read before the renderer's lock" row): its D3DX translation
/// worked out now, before the game takes that lock, so the `D3DXCreateTextureFromFileInMemory` the making calls
/// under it only finds the answer ([`take_prepared`]) and makes and fills the Direct3D texture. Pure work on a copy
/// of the file, no lock held. Only when the translation would run there (translated textures, a precision D3DX
/// has, the device's formats already known); a `size` of 0 drops what this thread kept.
pub fn prepare_texture(e: &mut Engine, buffer: u32, size: u32, device: u32) {
    PREPARED.with(|p| *p.borrow_mut() = None);
    if size == 0 || device == 0 {
        return;
    }
    let Some(precision) = calling_precision(e) else {
        return;
    };
    let caps = match CAPS_SEEN.lock() {
        Ok(seen) => match seen.iter().find(|(d, _)| *d == device) {
            Some((_, caps)) => caps.clone(),
            None => return,
        },
        Err(_) => return,
    };
    // The same bytes the create call will compare ([`file_bytes`]: no further than the DDS header describes), so a
    // file with bytes past its last level still finds this answer under the lock.
    let bytes = file_bytes(e, buffer, size);
    let made = translated_texture(&bytes, false, precision, &caps);
    PREPARED.with(|p| {
        *p.borrow_mut() = Some(Prepared {
            bytes,
            precision,
            device,
            caps,
            cube: false,
            made,
        });
    });
}

/// The translation [`prepare_texture`] worked out for exactly these bytes, cube flag, precision, device and device
/// formats (the ones it used), taken; `None` (nothing kept, or anything differs) and the caller translates.
fn take_prepared(
    bytes: &[u8],
    cube: bool,
    precision: d3dx_tex::Precision,
    device: u32,
    caps: &d3dx_tex::Caps,
) -> Option<TranslatedTexture> {
    let p = PREPARED.with(|p| p.borrow_mut().take())?;
    let same_caps = p.caps == *caps;
    (p.bytes == bytes
        && p.cube == cube
        && p.precision == precision
        && p.device == device
        && same_caps)
        .then_some(p.made)
}

/// On wgpu, the formats `d3d9_wgpu` does not provide are left out of what the card takes: a
/// texture in one would never be made (wgpu draws its stand-in), so D3DX picks among the rest, as
/// on a card without them (A4L4 files become A4R4G4B4, the same nibbles). Of D3DX's table, wgpu
/// lacks 22 of 57: R8G8B8, R3G3B2, A8R3G3B2, A2R10G10B10, A8P8 and P8, A4L4, L6V5U5, X8L8V8U8,
/// V16U16, A2W10V10U10, Q16W16V16U16, CxV8U8, UYVY, YUY2, R8G8_B8G8, G8R8_G8B8, D15S1, D24X4S4,
/// D24FS8 and the FourCCs AL16 and ` R16`.
fn leave_out_what_wgpu_lacks(caps: &mut d3dx_tex::Caps) {
    let makes = |f: &u32| d3d9_wgpu::format::format(*f).is_some();
    caps.texture_formats.retain(makes);
    caps.cube_formats.retain(makes);
}

/// `d3dx_tex`'s answer for the create calls at the calling thread's `precision`, on a device that
/// takes what `caps` says, as a texture cache entry with the bytes beside it. Pure work on the
/// file's bytes: it runs outside the kernel lock.
fn translated_texture(
    bytes: &[u8],
    cube: bool,
    precision: d3dx_tex::Precision,
    caps: &d3dx_tex::Caps,
) -> Result<(CachedTexture, Vec<Vec<u8>>), d3dx_tex::Error> {
    let t = if cube {
        d3dx_tex::create_cube_texture_from_file_in_memory(bytes, caps, precision)
    } else {
        d3dx_tex::create_texture_from_file_in_memory(bytes, caps, precision)
    }?;
    let surfaces = t
        .surfaces
        .iter()
        .map(|s| CachedSurface {
            format: s.format,
            width: s.width,
            height: s.height,
            bytes: None,
        })
        .collect();
    let entry = CachedTexture {
        hr: 0,
        levels: t.levels,
        faces: t.faces,
        surfaces,
    };
    Ok((entry, t.surfaces.into_iter().map(|s| s.bytes).collect()))
}

/// The texture calls' source: the DLL when there is a real device to make the texture on and
/// the DLL is installed; the cache otherwise.
pub fn texture_source(real_device: bool, dll: bool) -> TextureSource {
    match (real_device, dll) {
        (true, true) => TextureSource::Dll,
        (false, _) => TextureSource::Cache(
            "no real Direct3D 9 device: NV_D3D9=real is not set, its CreateDevice failed, or this is not Windows",
        ),
        (true, false) => TextureSource::Cache(
            "d3dx9_38.dll (the DirectX June 2010 runtime) is not in the system folder",
        ),
    }
}

/// [`texture_source`] for a call on the game's `device` (`None`: a call without one, the image
/// info, for which any of the game's devices with a real one behind it counts); each source
/// printed the first time it is used.
fn choose_source(e: &mut Engine, device: Option<u32>) -> TextureSource {
    let source = source_for(e, device);
    note_source(e, source);
    source
}

/// [`choose_source`] without printing it.
fn source_for(e: &mut Engine, device: Option<u32>) -> TextureSource {
    #[cfg(windows)]
    let real = match device {
        Some(d) => super::d3d9real::real_device(e, d).is_some(),
        None => super::d3d9real::any_real_device(e),
    };
    #[cfg(not(windows))]
    let real = {
        let _ = (&e, device);
        false
    };
    #[cfg(windows)]
    let dll = real && super::d3dxreal::textures_available();
    #[cfg(not(windows))]
    let dll = false;
    texture_source(real, dll)
}

/// What the translation leaves over goes to the player's DLL; without one (no real device, not
/// Windows) the answer is D3DX's for a file it cannot read, `D3DXERR_INVALIDDATA`, never the texture
/// cache (it holds the game's own textures, all translated) and its stop.
fn unreadable_without_dll(e: &mut Engine, device: Option<u32>) -> Option<u32> {
    (source_for(e, device) != TextureSource::Dll).then_some(D3DXERR_INVALIDDATA)
}

/// Gives the layer the machine-local texture cache folder (`scripts/d3dx-texture-capture`).
pub fn set_texture_cache(e: &mut Engine, dir: std::path::PathBuf) {
    state!(e).graphics.d3dx_texture_cache = Some(dir);
}

/// How to fill the texture cache, for the stop when an entry is missing (after the reason the
/// cache is used, [`TextureSource::Cache`]).
pub const TEXTURE_CACHE_HINT: &str =
    "run `scripts/d3dx-texture-capture` on this machine (it reads the game's textures and the \
     player's d3dx9_38.dll and writes the cache NV_D3DX_CACHE names, default \
     %LOCALAPPDATA%/nv-rs/d3dx-cache); no cache is needed when the game's device has a real one \
     behind it (NV_D3D9=real, Windows) and d3dx9_38.dll (the DirectX June 2010 runtime) is in \
     the system folder: the DLL then answers every texture in the game's process";

/// FNV-1a, 64 bits.
fn fnv(seed: u64, b: &[u8]) -> u64 {
    b.iter().fold(seed, |h, &x| {
        (h ^ u64::from(x)).wrapping_mul(0x100_0000_01b3)
    })
}

/// The texture cache's key of one call (the same as the capture tool's `key`): the call's
/// name, the data's length and the FNV-1a hash of the name then the data.
pub fn texture_key(call: &str, data: &[u8]) -> String {
    let h = fnv(fnv(0xcbf2_9ce4_8422_2325, call.as_bytes()), data);
    format!("{call}-{:x}-{h:016x}", data.len())
}

/// One surface of a cache entry: format, width, height, and the bytes D3DX made (`None` when
/// it left the file's level as stored).
#[derive(Debug, Clone, PartialEq)]
pub struct CachedSurface {
    pub format: u32,
    pub width: u32,
    pub height: u32,
    pub bytes: Option<Vec<u8>>,
}

/// A cache entry (`NVTX0001`): the call's HRESULT, its level and face counts and surfaces.
#[derive(Debug, Clone, PartialEq)]
pub struct CachedTexture {
    pub hr: u32,
    pub levels: u32,
    pub faces: u32,
    pub surfaces: Vec<CachedSurface>,
}

/// Reads a cache entry; `None` when it is not one.
pub fn parse_cached_texture(b: &[u8]) -> Option<CachedTexture> {
    if b.get(..8)? != b"NVTX0001" {
        return None;
    }
    let mut at = 8usize;
    fn take(b: &[u8], at: &mut usize) -> Option<u32> {
        let w = u32::from_le_bytes(b.get(*at..*at + 4)?.try_into().ok()?);
        *at += 4;
        Some(w)
    }
    let word = |at: &mut usize| take(b, at);
    let (_kind, hr, levels, faces) = (
        word(&mut at)?,
        word(&mut at)?,
        word(&mut at)?,
        word(&mut at)?,
    );
    let mut surfaces = Vec::new();
    for _ in 0..levels * faces {
        let (format, width, height, kept, len) = (
            word(&mut at)?,
            word(&mut at)?,
            word(&mut at)?,
            word(&mut at)?,
            word(&mut at)?,
        );
        let bytes = if kept != 0 {
            let start = at;
            at += len as usize;
            Some(b.get(start..at)?.to_vec())
        } else {
            None
        };
        surfaces.push(CachedSurface {
            format,
            width,
            height,
            bytes,
        });
    }
    Some(CachedTexture {
        hr,
        levels,
        faces,
        surfaces,
    })
}

/// The copy rule (measured 2026-10-23 on 983 of the game's textures): D3DX leaves a level as
/// the file stores it when the file has that level, the texture keeps the file's format and
/// size, and the level is at least one block on each side; it makes every other level itself
/// (sub-block DXT levels, the rest of the chain when the file stores fewer levels, converted
/// formats).
pub fn copies_level(image: &DdsImage, surface: &CachedSurface, level: u32) -> bool {
    let (w, h) = (
        (image.width >> level).max(1),
        (image.height >> level).max(1),
    );
    level < image.mip_levels
        && surface.format == image.format
        && (surface.width, surface.height) == (w, h)
        && w >= image.block
        && h >= image.block
}

/// `IDirect3DDevice9::CreateTexture`, `IDirect3DTexture9::LockRect`/`UnlockRect` (vtable
/// offsets: the tests' stand-in device; the loader goes through `engine_core::native_draw`) and
/// `D3DPOOL_MANAGED`.
#[cfg(test)]
const DEVICE_CREATE_TEXTURE: u32 = 4 * 23;
#[cfg(test)]
const TEXTURE_LOCK_RECT: u32 = 4 * 19;
#[cfg(test)]
const TEXTURE_UNLOCK_RECT: u32 = 4 * 20;
const D3DPOOL_MANAGED: u32 = 1;

// Platform: replaces d3dx9_38.dll D3DXCreateTextureFromFileInMemory (import)
/// `D3DXCreateTextureFromFileInMemory(device, data, size, out)` (stdcall): the texture D3DX
/// makes with its defaults (size, levels and format from the file, `D3DPOOL_MANAGED`), made
/// through the device's own `CreateTexture` and filled through `LockRect`, from one of two
/// sources ([`texture_source`]):
/// - with a real device behind the game's (`NV_D3D9=real`, Windows) and the DLL installed, the
///   player's 64-bit `d3dx9_38.dll` makes it in this process on that device; its answer, level
///   count, formats and every level's bytes are copied into the layer's texture as a cache
///   entry's are (`super::d3dxreal::texture_levels`), and its own texture is released. Any
///   texture the DLL reads works, a mod's new ones included.
/// - otherwise (tests, other platforms, no DLL) the machine-local texture cache: the levels D3DX
///   leaves as stored ([`copies_level`]) are copied from the file; the others come from the
///   cache, which also gives the call's answer and the texture's level count and formats; a
///   level the rule copies must be one the cache marks as left as stored. Not provided (the run
///   stops): a file the cache does not have (its bytes are saved beside the cache as
///   `missing-<key>.dds` so the capture can be run for it), cube and volume entries, a rule the
///   cache contradicts.
pub fn create_texture_from_file_in_memory(
    e: &mut Engine,
    device: Ptr,
    data: Ptr,
    size: u32,
    out: Ptr,
) -> u32 {
    create_from_file(e, device, data, size, out, false)
}

// Platform: replaces d3dx9_38.dll D3DXCreateCubeTextureFromFileInMemory (import)
/// `D3DXCreateCubeTextureFromFileInMemory(device, data, size, out)` (stdcall): as
/// [`create_texture_from_file_in_memory`] for a cube map, through the device's
/// `CreateCubeTexture`, face by face (the DDS order: +X, -X, +Y, -Y, +Z, -Z).
pub fn create_cube_texture_from_file_in_memory(
    e: &mut Engine,
    device: Ptr,
    data: Ptr,
    size: u32,
    out: Ptr,
) -> u32 {
    create_from_file(e, device, data, size, out, true)
}

/// The file's bytes at `data` (`size` of them), no further than its DDS header describes: the
/// exe's D3DX reads what the header needs of the buffer it is handed, and a caller may pass the
/// file's size with a shorter buffer. `fn_00e68a80` does exactly that when the level drop
/// (`dds_drop_levels`) kept the file's size for the shrunken buffer, as the exe does; reading
/// `size` bytes there would run past the buffer (and stop the run where the buffer is the heap's
/// last block). A file [`d3dx_tex::byte_len`] does not describe (not a DDS, a format it does not
/// read, a short file) is read as given, as the exe's callers expect.
fn file_bytes(e: &Engine, data: u32, size: u32) -> Vec<u8> {
    // The header first (no more than `size`), for the count its own parse asks of the file.
    let head = size.min(d3dx_tex::DDS_HEADER_LEN);
    let mut first = vec![0u8; head as usize];
    e.mem.read(data, &mut first);
    let described = (size >= d3dx_tex::DDS_HEADER_LEN)
        .then(|| d3dx_tex::byte_len(&first, u64::from(size)))
        .flatten()
        .map_or(size, |end| end.min(u64::from(size)) as u32);
    let len = described as usize;
    let mut bytes = vec![0u8; len];
    let given = first.len().min(len);
    bytes[..given].copy_from_slice(&first[..given]);
    if len > given {
        e.mem
            .read(data.wrapping_add(given as u32), &mut bytes[given..]);
    }
    bytes
}

fn create_from_file(
    e: &mut Engine,
    device: Ptr,
    data: Ptr,
    size: u32,
    out: Ptr,
    cube: bool,
) -> u32 {
    let bytes = file_bytes(e, data.addr(), size);
    let call = if cube {
        "CreateCubeTextureFromFileInMemory"
    } else {
        "CreateTextureFromFileInMemory"
    };
    if texture_mode(e) == TextureMode::Translated {
        match calling_precision(e) {
            None => {
                note_not_translated(
                    e,
                    NotTranslated::Precision,
                    "a texture made at an x87 precision other than 24 or 53 bits",
                );
                if let Some(hr) = unreadable_without_dll(e, Some(device.addr())) {
                    return hr;
                }
            }
            Some(precision) => {
                // On the copy of the file, with the kernel lock given back meanwhile: a loading
                // thread's encoding does not hold up other threads' platform calls. The device
                // calls that fill the texture come after, under the kernel lock again.
                let caps = device_caps(e, device);
                // Worked out ahead on this thread before the game took its renderer lock, when it could be. Else
                // here, with the table's last-error code kept across the window: another thread's platform call
                // meanwhile does not leave its own for the game to read after this call.
                let made = match take_prepared(&bytes, cube, precision, device.addr(), &caps) {
                    Some(made) => made,
                    None => engine_core::real_threads::keeping_table_last_error(e, |e| {
                        engine_core::real_threads::without_kernel_lock(e, || {
                            translated_texture(&bytes, cube, precision, &caps)
                        })
                    }),
                };
                match made {
                    Ok((entry, levels)) => {
                        let levels: Vec<&[u8]> = levels.iter().map(|l| &l[..]).collect();
                        match try_fill_texture(e, device, out, &entry, cube, &levels) {
                            Ok(hr) => {
                                note_source(e, TextureSource::Translated);
                                return hr;
                            }
                            // The device refuses the texture D3DX would make: left to the DLL,
                            // as a file the translation does not read is, never the stop below.
                            Err(hr) => {
                                let why = format!(
                                    "a texture of format {:#x} the device refuses ({hr:#x})",
                                    entry.surfaces[0].format
                                );
                                note_not_translated(e, NotTranslated::Refused, &why);
                                if let Some(hr) = unreadable_without_dll(e, Some(device.addr())) {
                                    return hr;
                                }
                            }
                        }
                    }
                    Err(d3dx_tex::Error::D3dx(hr)) => {
                        note_source(e, TextureSource::Translated);
                        return hr;
                    }
                    Err(d3dx_tex::Error::NotProvided(kind, why)) => {
                        note_not_translated(e, NotTranslated::Crate(kind), &why);
                        if let Some(hr) = unreadable_without_dll(e, Some(device.addr())) {
                            return hr;
                        }
                    }
                }
            }
        }
    }
    let source = choose_source(e, Some(device.addr()));
    #[cfg(windows)]
    if source == TextureSource::Dll {
        let real = super::d3d9real::real_device(e, device.addr()).expect("chosen for it");
        let entry =
            super::d3dxreal::texture_levels(&real, &bytes, cube).expect("the DLL was found loaded");
        if entry.hr != 0 {
            return entry.hr;
        }
        let levels: Vec<&[u8]> = entry
            .surfaces
            .iter()
            .map(|s| s.bytes.as_deref().expect("the DLL's own bytes"))
            .collect();
        return fill_texture(e, device, out, call, &entry, cube, &levels);
    }
    let TextureSource::Cache(why) = source else {
        unreachable!("the DLL answers only on Windows, above");
    };
    let key = texture_key(call, &bytes);
    let Some(dir) = state!(e).graphics.d3dx_texture_cache.clone() else {
        panic!(
            "D3DX{call}: no texture cache is set (the cache is used: {why}): {TEXTURE_CACHE_HINT}"
        );
    };
    let cached = std::fs::read(dir.join(format!("{key}.tex"))).ok();
    let Some(entry) = cached.as_deref().and_then(parse_cached_texture) else {
        let saved = dir.join(format!("missing-{key}.dds"));
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&saved, &bytes);
        panic!("D3DX{call}: {key} is not in the texture cache (input saved to {}; the cache is used: {why}): {TEXTURE_CACHE_HINT}", saved.display());
    };
    if entry.hr != 0 {
        return entry.hr;
    }
    let faces = if cube { 6 } else { 1 };
    assert_eq!(
        entry.faces, faces,
        "D3DX{call}: a {}-face entry is not provided",
        entry.faces
    );
    let image = read_dds(&bytes).expect("a file the DLL took");
    assert_eq!(
        image.faces, faces,
        "D3DX{call}: a file with {} faces is not provided",
        image.faces
    );
    // The file's level for (face, level), when it has one.
    let stored = |face: u32, level: u32| -> Option<(usize, usize)> {
        (level < image.mip_levels).then(|| image.levels[(face * image.mip_levels + level) as usize])
    };
    for (i, s) in entry.surfaces.iter().enumerate() {
        let (face, level) = (i as u32 / entry.levels, i as u32 % entry.levels);
        // A level the rule copies must be one D3DX left as stored. The other way round is
        // allowed: D3DX can make a level that comes out the same as the file's (a 1x1 DXT1
        // level re-encoded to the same block, 2026-10-23), and the cache then keeps no bytes
        // for it, so the file's are D3DX's.
        if copies_level(&image, s, level) && s.bytes.is_some() {
            panic!("D3DX{call} {key}: face {face} level {level}: the copy rule copies it, the cache has D3DX's own bytes (not provided)");
        }
        if s.bytes.is_none() && stored(face, level).is_none() {
            panic!("D3DX{call} {key}: face {face} level {level}: the cache says copy, the file has no such level");
        }
    }
    let levels: Vec<&[u8]> = entry
        .surfaces
        .iter()
        .enumerate()
        .map(|(i, s)| match &s.bytes {
            Some(b) => &b[..],
            None => {
                let (face, level) = (i as u32 / entry.levels, i as u32 % entry.levels);
                let (at, len) = stored(face, level).expect("checked above");
                &bytes[at..at + len]
            }
        })
        .collect();
    fill_texture(e, device, out, call, &entry, cube, &levels)
}

/// Makes the layer's texture for a D3DX answer `entry` (from the DLL or the cache) through the
/// game's `device` (`CreateTexture` or `CreateCubeTexture`, `D3DPOOL_MANAGED`, usage 0) and fills
/// each level (face by face) with `levels`' bytes (rows packed) through `LockRect`/`UnlockRect`,
/// as D3DX fills its texture; the texture to `out`, answers `D3D_OK`. A texture the device refuses
/// stops the run ([`try_fill_texture`] gives the refusal back).
fn fill_texture(
    e: &mut Engine,
    device: Ptr,
    out: Ptr,
    call: &str,
    entry: &CachedTexture,
    cube: bool,
    levels: &[&[u8]],
) -> u32 {
    match try_fill_texture(e, device, out, entry, cube, levels) {
        Ok(hr) => hr,
        Err(hr) => panic!("D3DX{call}: the device answered {hr:#x} (not provided)"),
    }
}

/// [`fill_texture`], or the device's answer when it refuses to make the texture.
fn try_fill_texture(
    e: &mut Engine,
    device: Ptr,
    out: Ptr,
    entry: &CachedTexture,
    cube: bool,
    levels: &[&[u8]],
) -> Result<u32, u32> {
    let top = &entry.surfaces[0];
    // Made natively when the run makes textures so (stage 4, PR 4.3: no device call; its levels
    // locked through the layer below), else through the device's `CreateTexture` or
    // `CreateCubeTexture` slot as before.
    let texture = engine_core::native_draw::NewTexture {
        cube,
        width: top.width,
        height: top.height,
        levels: entry.levels,
        usage: 0,
        format: top.format,
        pool: D3DPOOL_MANAGED,
        shared: 0,
    };
    let made = e.with_stack(4, |e, slot| {
        let hr =
            engine_core::native_draw::make_texture(e, device.addr(), texture, slot.addr()).u32();
        (hr, e.mem.u32(slot.addr()))
    });
    if made.0 != 0 {
        return Err(made.0);
    }
    let texture = made.1;
    for (i, s) in entry.surfaces.iter().enumerate() {
        let (face, level) = (i as u32 / entry.levels, i as u32 % entry.levels);
        let level_bytes = levels[i];
        let (pitch, bits) = e.with_stack(8, |e, locked| {
            let hr = if cube {
                engine_core::native_draw::cube_lock_rect(
                    e,
                    texture,
                    face,
                    level,
                    locked.addr(),
                    0,
                    0,
                )
            } else {
                engine_core::native_draw::lock_rect(e, texture, level, locked.addr(), 0, 0)
            }
            .u32();
            assert_eq!(hr, 0, "LockRect of a managed level");
            (e.mem.u32(locked.addr()), e.mem.u32(locked.addr() + 4))
        });
        // Rows of blocks for the DXT formats, of pixels for the others.
        let block = super::d3d9device::format_blocks(s.format).map_or(1, |(b, _)| b);
        let rows = s.height.div_ceil(block).max(1) as usize;
        let row = level_bytes.len() / rows;
        for r in 0..rows {
            e.mem.write(
                bits + r as u32 * pitch,
                &level_bytes[r * row..(r + 1) * row],
            );
        }
        if cube {
            engine_core::native_draw::cube_unlock_rect(e, texture, face, level);
        } else {
            engine_core::native_draw::unlock_rect(e, texture, level);
        }
    }
    e.mem.set_u32(out.addr(), texture);
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ret;

    /// The measured calls kept as test data (`data/d3dx/matrix_multiply.tsv`, from
    /// `scripts/d3dx-measure`): alias, control word, M1, M2, the DLL's result, returned.
    fn measured() -> Vec<(String, [u32; 16], [u32; 16], [u32; 16])> {
        let text = include_str!("../data/d3dx/matrix_multiply.tsv");
        let words = |t: &str| -> [u32; 16] {
            let v: Vec<u32> = t
                .split(' ')
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            v.try_into().unwrap()
        };
        text.lines()
            .filter(|l| l.starts_with("MatrixMultiply"))
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                assert_eq!(f[6], "1");
                (f[1].to_string(), words(f[3]), words(f[4]), words(f[5]))
            })
            .collect()
    }

    /// The cost of the matrix helpers the renderer calls per object (`D3DXMatrixMultiply`,
    /// `D3DXMatrixMultiplyTranspose`, `D3DXMatrixTranspose`), per call, on matrices of ordinary
    /// floats in engine memory (TEST DATA). `cargo test --release -p engine-platform --lib
    /// cost_of_d3dx -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost_of_d3dx_matrix_helpers() {
        let mut e = Engine::new();
        let n = 256u32;
        let block = e.mem.alloc(64 * n + 64);
        let mut x = 0x1234_5678u32;
        for i in 0..16 * n {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let f = (x >> 8) as f32 / 16_777_216.0 * 8.0 - 4.0;
            e.mem.set_u32(block + 4 * i, f.to_bits());
        }
        let out = block + 64 * n;
        let calls = 2_000_000u32;
        let mut time = |f: fn(&mut Engine, Ptr, Ptr, Ptr) -> u32| {
            let mut best = f64::MAX;
            for _ in 0..3 {
                let t = std::time::Instant::now();
                for i in 0..calls {
                    let a = block + 64 * (i % n);
                    let b = block + 64 * ((i * 7 + 3) % n);
                    f(&mut e, Ptr::new(out), Ptr::new(a), Ptr::new(b));
                }
                best = best.min(t.elapsed().as_nanos() as f64 / f64::from(calls));
            }
            best
        };
        let multiply_ns = time(matrix_multiply);
        let transpose_product_ns = time(matrix_multiply_transpose);
        let transpose_ns = time(|e, out, m, _| matrix_transpose(e, out, m));
        eprintln!(
            "cost of D3DX: MatrixMultiply {multiply_ns:.1} ns, MatrixMultiplyTranspose \
             {transpose_product_ns:.1} ns, MatrixTranspose {transpose_ns:.1} ns ({:08x})",
            e.mem.u32(out)
        );
    }

    /// The plain-arithmetic product answers what the NaN rules answer, word for word, on
    /// ordinary floats and on every kind of special one (TEST DATA: pseudo-random matrices
    /// whose words are drawn from zeros, denormals, infinities, quiet and signalling NaNs with
    /// payloads, huge and tiny values and random words).
    #[test]
    fn the_plain_product_is_the_product_with_the_nan_rules() {
        const SPECIAL: [u32; 14] = [
            0x0000_0000,
            0x8000_0000,
            0x0000_0001,
            0x807f_ffff,
            0x7f80_0000,
            0xff80_0000,
            0x7fc0_0000,
            0xffc0_0001,
            0x7f80_0001,
            0xffa0_0123,
            0x7f7f_ffff,
            0xff7f_ffff,
            0x0080_0000,
            0x3f80_0000,
        ];
        let mut x = 0x9e37_79b9u32;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            x
        };
        for case in 0..200_000 {
            // Some matrices of ordinary floats only, others with a few special words.
            let specials = case % 4;
            let mut m = || -> [u32; 16] {
                std::array::from_fn(|_| {
                    let r = next();
                    if specials > 0 && r % 16 < specials {
                        SPECIAL[(r >> 8) as usize % SPECIAL.len()]
                    } else if r % 7 == 0 {
                        next()
                    } else {
                        ((r >> 9) as f32 / 4_194_304.0 * 2.0 - 1.0).to_bits()
                    }
                })
            };
            let (a, b) = (m(), m());
            assert_eq!(
                multiply(&a, &b),
                multiply_exact(&a, &b),
                "{a:08x?} * {b:08x?}"
            );
        }
    }

    #[test]
    fn multiply_matches_the_measured_dll_bit_for_bit() {
        let cases = measured();
        assert!(cases.len() > 200);
        for (alias, a, b, out) in &cases {
            assert_eq!(&multiply(a, b), out, "{alias} {a:08x?} * {b:08x?}");
        }
    }

    #[test]
    fn the_import_writes_out_and_answers_it_even_when_out_is_an_input() {
        for (alias, a, b, out) in measured() {
            let mut e = Engine::new();
            let m1 = e.mem.alloc(64);
            let m2 = if alias.contains("m1=m2") {
                m1
            } else {
                e.mem.alloc(64)
            };
            let target = match alias.as_str() {
                "out=m1" | "out=m1=m2" => m1,
                "out=m2" => m2,
                _ => e.mem.alloc(64),
            };
            for k in 0..16u32 {
                e.mem.set_u32(m1 + 4 * k, a[k as usize]);
                if m2 != m1 {
                    e.mem.set_u32(m2 + 4 * k, b[k as usize]);
                }
            }
            let answer = matrix_multiply(&mut e, Ptr::new(target), Ptr::new(m1), Ptr::new(m2));
            assert_eq!(answer, target);
            assert_eq!(matrix(&e, target), out, "{alias}");
        }
    }

    type MeasuredCase = (String, [u32; 16], [u32; 16], [u32; 16]);

    fn measured_transpose() -> Vec<MeasuredCase> {
        let text = include_str!("../data/d3dx/matrix_multiply_transpose.tsv");
        let words = |t: &str| -> [u32; 16] {
            let v: Vec<u32> = t
                .split(' ')
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            v.try_into().unwrap()
        };
        text.lines()
            .filter(|l| l.starts_with("MatrixMultiplyTranspose"))
            .map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                (f[1].to_string(), words(f[3]), words(f[4]), words(f[5]))
            })
            .collect()
    }

    #[test]
    fn vector_transforms_match_the_measured_dll_bit_for_bit() {
        let text = include_str!("../data/d3dx/vector_transforms.tsv");
        let words = |t: &str| -> Vec<u32> {
            t.split(' ')
                .map(|w| u32::from_str_radix(w.trim(), 16).unwrap())
                .collect()
        };
        let mut n = [0; 2];
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let f: Vec<&str> = line.split('\t').collect();
            let (v, m, want) = (words(f[3]), words(f[4]), words(f[5]));
            let mut e = Engine::new();
            let at = e.mem.alloc(16);
            for (i, w) in v.iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, *w);
            }
            // Off a 16-byte boundary, as the measuring tool's buffers were: the DLL's path with the
            // matrix word first in each product.
            let mat = (e.mem.alloc(80) + 4) | 4;
            for (i, w) in m.iter().enumerate() {
                e.mem.set_u32(mat + 4 * i as u32, *w);
            }
            let out = if f[1] == "out=in" {
                at
            } else {
                e.mem.alloc(16)
            };
            let (o, v, m) = (Ptr::new(out), Ptr::new(at), Ptr::new(mat));
            let r = if f[0] == "Vec3TransformNormal" {
                n[0] += 1;
                vec3_transform_normal(&mut e, o, v, m)
            } else {
                n[1] += 1;
                vec4_transform_import(&mut e, o, v, m)
            };
            assert_eq!(r, out);
            let got: Vec<u32> = (0..want.len())
                .map(|i| e.mem.u32(out + 4 * i as u32))
                .collect();
            assert_eq!(got, want, "{line}");
        }
        assert_eq!(n, [250, 250]);
    }

    #[test]
    fn transpose_matches_the_measured_dll_bit_for_bit() {
        let text = include_str!("../data/d3dx/matrix_transpose.tsv");
        let words = |t: &str| -> [u32; 16] {
            let v: Vec<u32> = t
                .split(' ')
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect();
            v.try_into().unwrap()
        };
        let mut n = 0;
        for line in text.lines().filter(|l| l.starts_with("MatrixTranspose")) {
            let f: Vec<&str> = line.split('\t').collect();
            let (m, want) = (words(f[3]), words(f[4]));
            let mut e = Engine::new();
            let at = e.mem.alloc(64);
            for (i, w) in m.iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, *w);
            }
            let out = if f[1] == "out=in" {
                at
            } else {
                e.mem.alloc(64)
            };
            assert_eq!(matrix_transpose(&mut e, Ptr::new(out), Ptr::new(at)), out);
            assert_eq!(matrix(&e, out), want, "{} {m:08x?}", f[1]);
            n += 1;
        }
        assert!(n > 300);
    }

    #[test]
    fn multiply_transpose_matches_the_measured_dll_bit_for_bit() {
        let cases = measured_transpose();
        assert!(cases.len() > 250);
        for (alias, a, b, want) in cases {
            let mut e = Engine::new();
            let m1 = e.mem.alloc(64);
            let m2 = e.mem.alloc(64);
            for i in 0..16u32 {
                e.mem.set_u32(m1 + 4 * i, a[i as usize]);
                e.mem.set_u32(m2 + 4 * i, b[i as usize]);
            }
            let out = if alias == "out=in" {
                m1
            } else {
                e.mem.alloc(64)
            };
            let r = matrix_multiply_transpose(&mut e, Ptr::new(out), Ptr::new(m1), Ptr::new(m2));
            assert_eq!(r, out);
            assert_eq!(matrix(&e, out), want, "{alias} {a:08x?} * {b:08x?}");
        }
    }

    #[test]
    fn the_import_slot_is_registered_by_name() {
        assert!(crate::imports().iter().any(|(dll, name, _)| {
            *dll == "d3dx9_38.dll" && *name == "D3DXMatrixMultiplyTranspose"
        }));
        let table = crate::imports();
        assert!(table
            .iter()
            .any(|(dll, name, _)| *dll == "d3dx9_38.dll" && *name == "D3DXMatrixMultiply"));
    }

    /// A DDS header (TEST DATA, made from the documented layout): `width` x `height` DXT1 with
    /// `mips` levels, followed by `extra` bytes of level data.
    fn dxt1(width: u32, height: u32, mips: u32, data: usize) -> Vec<u8> {
        let mut v = vec![0u8; 128 + data];
        v[..4].copy_from_slice(b"DDS ");
        let mut put = |at: usize, w: u32| v[at..at + 4].copy_from_slice(&w.to_le_bytes());
        put(4, 124);
        put(8, 0x000a_1007);
        put(DDS_HEIGHT, height);
        put(DDS_WIDTH, width);
        put(DDS_MIP_COUNT, mips);
        put(76, 32);
        put(DDS_PF_FLAGS, DDPF_FOURCC);
        put(DDS_PF_FOURCC, u32::from_le_bytes(*b"DXT1"));
        v
    }

    #[test]
    fn dds_info_follows_the_measured_rules() {
        // 8x4 DXT1, 4 levels: 2x1 blocks, then 1x1, 1x1, 1x1: 16 + 8 + 8 + 8 bytes.
        let image = read_dds(&dxt1(8, 4, 4, 40)).unwrap();
        assert_eq!((image.width, image.height, image.mip_levels), (8, 4, 4));
        assert_eq!(image.format, u32::from_le_bytes(*b"DXT1"));
        assert_eq!(image.levels, vec![(128, 16), (144, 8), (152, 8), (160, 8)]);
        assert_eq!(read_dds(&dxt1(8, 4, 4, 39)), Err(D3DXERR_INVALIDDATA));
        assert_eq!(read_dds(&dxt1(8, 4, 0, 16)).unwrap().mip_levels, 1);
        assert_eq!(
            read_dds(&dxt1(8, 4, 1, 16)[..127]),
            Err(D3DXERR_INVALIDDATA)
        );
        let mut broken = dxt1(8, 4, 1, 16);
        broken[0] = b'X';
        assert_eq!(read_dds(&broken), Err(D3DXERR_INVALIDDATA));
        // Sizes far past the data, and past 32 bits, are refused without wrapping.
        assert_eq!(
            read_dds(&dxt1(0x8000_0000, 0x8000_0000, 1, 16)),
            Err(D3DXERR_INVALIDDATA)
        );
        assert_eq!(
            read_dds(&dxt1(0x2_0000, 0x2_0000, 1, 16)),
            Err(D3DXERR_INVALIDDATA)
        );
    }

    #[test]
    fn image_info_is_written_only_for_a_good_file() {
        let mut e = Engine::new();
        let file = dxt1(8, 4, 4, 40);
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let info = e.mem.alloc(28);
        let hr = get_image_info_from_file_in_memory(
            &mut e,
            Ptr::new(data),
            file.len() as u32,
            Ptr::new(info),
        );
        assert_eq!(hr, 0);
        let words: Vec<u32> = (0..7).map(|i| e.mem.u32(info + 4 * i)).collect();
        assert_eq!(words, [8, 4, 1, 4, u32::from_le_bytes(*b"DXT1"), 3, 4]);
        e.mem.write(info, &[0x55; 28]);
        let hr = get_image_info_from_file_in_memory(
            &mut e,
            Ptr::new(data),
            file.len() as u32 - 1,
            Ptr::new(info),
        );
        assert_eq!(hr, D3DXERR_INVALIDDATA);
        assert_eq!(e.mem.u32(info), 0x5555_5555);
    }

    /// The level drop (`fn_00e68a80`'s `dds_drop_levels`) hands D3DX a buffer shorter than the
    /// size it passes on, as the exe does. Reading that size would run past the buffer: here the
    /// buffer is one mapped page with nothing after it, and the size is a page and a bit.
    #[test]
    fn a_dds_is_read_to_what_its_header_describes_and_no_further() {
        let mut e = Engine::new();
        let file = dxt1(8, 4, 1, 16);
        let at = 0x3000_0000u32;
        e.map(at, 0x1000);
        e.mem.write(at, &file);
        let bytes = file_bytes(&e, at, 0x1004);
        assert_eq!(bytes, file, "the header's bytes, not the size given");
        // A file with its own size reads all of it; one that is not a DDS is read as given.
        let whole = e.mem.alloc(file.len() as u32);
        e.mem.write(whole, &file);
        assert_eq!(file_bytes(&e, whole, file.len() as u32), file);
        let other = e.mem.alloc(16);
        e.mem.write(other, &[0x42; 16]);
        assert_eq!(file_bytes(&e, other, 16), vec![0x42; 16]);
        // Shorter than a header: no header to ask, so read as given.
        let tiny = e.mem.alloc(4);
        e.mem.write(tiny, b"DDS ");
        assert_eq!(file_bytes(&e, tiny, 4), b"DDS ".to_vec());
    }

    /// The read [`file_bytes`] replaces: the size passed on, past a buffer with nothing mapped
    /// after it, stops the run at the first byte past it (issue #2's stop).
    #[test]
    #[should_panic(expected = "read of unmapped memory at 30001000")]
    fn reading_the_size_passed_on_past_the_buffer_stops_the_run() {
        let mut e = Engine::new();
        let at = 0x3000_0000u32;
        e.map(at, 0x1000);
        e.mem.write(at, &dxt1(8, 4, 1, 16));
        let _ = e.mem.bytes(at, 0x1004);
    }

    /// Checks every measured `D3DXGetImageInfoFromFileInMemory` answer against [`read_dds`]:
    /// `NV_D3DX_IMAGE_INFO=<measure dir>` with `d3dx-imageinfo-*.tsv` and the `dds` copies
    /// (`scripts/d3dx-measure image-info`; the files are the player's, so they stay there).
    #[test]
    #[ignore]
    fn image_info_matches_the_measured_dll() {
        let dir =
            std::path::PathBuf::from(std::env::var("NV_D3DX_IMAGE_INFO").expect("the measure dir"));
        // Every table: `d3dx-imageinfo-cube-*` for the cube maps in `dds-cube`, the others for `dds`.
        let tables: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|d| d.ok())
            .map(|d| d.path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("d3dx-imageinfo-")
            })
            .collect();
        assert!(!tables.is_empty(), "a d3dx-imageinfo table");
        let mut checked = 0;
        let lines: Vec<(String, String)> = tables
            .iter()
            .flat_map(|t| {
                let files = if t.to_string_lossy().contains("-cube-") {
                    "dds-cube"
                } else {
                    "dds"
                };
                std::fs::read_to_string(t)
                    .unwrap()
                    .lines()
                    .map(|l| (files.to_string(), l.to_string()))
                    .collect::<Vec<_>>()
            })
            .collect();
        for (files, line) in &lines {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] != "ImageInfo" {
                continue;
            }
            let file = std::fs::read(dir.join(files).join(f[1])).unwrap();
            let size = usize::from_str_radix(f[3], 16).unwrap();
            let mut data = file.clone();
            match f[2] {
                "as-is" => {}
                "header-only" | "short-127" | "minus-1" => data.truncate(size),
                "no-mipcount-flag" => {
                    let flags = u32::from_le_bytes(data[8..12].try_into().unwrap()) & !0x2_0000;
                    data[8..12].copy_from_slice(&flags.to_le_bytes());
                }
                "mipcount-0" => data[28..32].copy_from_slice(&0u32.to_le_bytes()),
                "mipcount-99" => continue, // more levels than the chain: not provided
                "bad-magic" => data[0] = b'X',
                other => panic!("variant {other}"),
            }
            let hr = u32::from_str_radix(f[4], 16).unwrap();
            let mut e = Engine::new();
            let at = e.mem.alloc(data.len() as u32 + 1);
            e.mem.write(at, &data);
            let info = e.mem.alloc(28);
            e.mem.write(info, &[0x55; 28]);
            let ours = get_image_info_from_file_in_memory(
                &mut e,
                Ptr::new(at),
                data.len() as u32,
                Ptr::new(info),
            );
            let bytes: String = e
                .mem
                .bytes(info, 28)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!((ours, bytes.as_str()), (hr, f[5]), "{} {}", f[1], f[2]);
            checked += 1;
        }
        assert!(checked > 1000, "{checked}");
    }

    /// A cache entry (TEST DATA) for `dxt1(8, 4, 4, 40)`: 8x4 and 4x2... levels: the first
    /// copied, the three sub-block ones (4x2, 2x1, 1x1) kept with made-up bytes.
    fn entry_for_8x4() -> Vec<u8> {
        let mut e = b"NVTX0001".to_vec();
        for w in [1u32, 0, 4, 1] {
            e.extend_from_slice(&w.to_le_bytes());
        }
        let dxt1 = u32::from_le_bytes(*b"DXT1");
        let surface = |e: &mut Vec<u8>, w: u32, h: u32, bytes: Option<&[u8]>| {
            let kept = bytes.map_or(0u32, |_| 1);
            let len = bytes.map_or(16, |b| b.len() as u32);
            for x in [dxt1, w, h, kept, len] {
                e.extend_from_slice(&x.to_le_bytes());
            }
            if let Some(b) = bytes {
                e.extend_from_slice(b);
            }
        };
        surface(&mut e, 8, 4, None);
        surface(&mut e, 4, 2, Some(&[0xa1; 8]));
        surface(&mut e, 2, 1, Some(&[0xa2; 8]));
        surface(&mut e, 1, 1, Some(&[0xa3; 8]));
        e
    }

    #[test]
    fn cache_entries_parse_and_the_copy_rule_agrees_with_them() {
        let entry = parse_cached_texture(&entry_for_8x4()).unwrap();
        assert_eq!((entry.hr, entry.levels, entry.faces), (0, 4, 1));
        let image = read_dds(&dxt1(8, 4, 4, 40)).unwrap();
        let rule: Vec<bool> = (0..4)
            .map(|l| copies_level(&image, &entry.surfaces[l], l as u32))
            .collect();
        assert_eq!(rule, [true, false, false, false]);
        assert_eq!(texture_key("Call", b"ab"), texture_key("Call", b"ab"));
        assert_ne!(texture_key("Call", b"ab"), texture_key("Call", b"ba"));
    }

    /// The texture calls go to the player's DLL only when there is a real device to make the
    /// texture on and the DLL is installed; otherwise to the cache, with the reason. An engine
    /// without the real Direct3D 9 (a test's) takes the cache.
    #[test]
    fn the_texture_calls_go_to_the_dll_only_with_a_real_device_and_the_dll() {
        assert_eq!(texture_source(true, true), TextureSource::Dll);
        for (real, dll) in [(false, true), (false, false), (true, false)] {
            let TextureSource::Cache(why) = texture_source(real, dll) else {
                panic!("{real} {dll}: the cache");
            };
            assert!(why.contains(if real { "d3dx9_38.dll" } else { "NV_D3D9=real" }));
        }
        let mut e = Engine::new();
        let device = e.mem.alloc(4);
        assert!(matches!(
            choose_source(&mut e, Some(device)),
            TextureSource::Cache(_)
        ));
        assert_eq!(
            state!(e).graphics.d3dx_texture_sources.len(),
            1,
            "said once"
        );
        choose_source(&mut e, Some(device));
        assert_eq!(state!(e).graphics.d3dx_texture_sources.len(), 1);
    }

    #[test]
    fn a_texture_is_made_through_the_device_from_the_file_and_the_cache() {
        let mut e = Engine::new();
        set_texture_mode(&mut e, TextureMode::Dll);
        let (device, texture, levels) = texture_doubles(&mut e);
        let dir = std::env::temp_dir().join(format!("nv-rs-d3dx-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let mut file = dxt1(8, 4, 4, 40);
        file[128..144].copy_from_slice(&[0x11; 16]);
        let key = texture_key("CreateTextureFromFileInMemory", &file);
        std::fs::write(dir.join(format!("{key}.tex")), entry_for_8x4()).unwrap();
        set_texture_cache(&mut e, dir.clone());
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let out = e.mem.alloc(4);
        let hr = create_texture_from_file_in_memory(
            &mut e,
            Ptr::new(device),
            Ptr::new(data),
            file.len() as u32,
            Ptr::new(out),
        );
        assert_eq!(hr, 0);
        assert_eq!(e.mem.u32(out), texture);
        assert_eq!(
            e.mem.bytes(levels, 16),
            vec![0x11; 16],
            "the stored level, copied"
        );
        assert_eq!(
            e.mem.bytes(levels + 16, 8),
            vec![0xa1; 8],
            "the made ones, from the cache"
        );
        assert_eq!(e.mem.bytes(levels + 32, 8), vec![0xa3; 8]);
        // A file the cache does not have stops the run with its bytes saved.
        e.mem.set_u8(data + 128, 0x12);
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            create_texture_from_file_in_memory(
                &mut e,
                Ptr::new(device),
                Ptr::new(data),
                file.len() as u32,
                Ptr::new(out),
            )
        }));
        assert!(stop.is_err());
        assert!(std::fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .any(|d| d.file_name().to_string_lossy().starts_with("missing-")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// By default the texture calls take `d3dx_tex`: no cache, no DLL. The layer's texture holds
    /// `d3dx_tex`'s levels for the file (the stored one as stored, the ones under a block
    /// re-encoded), at the calling game thread's precision (a loading thread's, 53 bits, here); the image info is
    /// the header's; a file D3DX refuses answers its error; the source is printed once.
    #[test]
    fn the_texture_calls_take_the_translation_by_default() {
        let mut e = Engine::new();
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
        assert_eq!(texture_mode(&mut e), TextureMode::Translated);
        let (device, texture, levels) = texture_doubles(&mut e);
        let mut file = dxt1(8, 4, 4, 40);
        file[128..144].copy_from_slice(&[0x11; 16]);
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let out = e.mem.alloc(4);
        let call = |e: &mut Engine, size: u32| {
            create_texture_from_file_in_memory(
                e,
                Ptr::new(device),
                Ptr::new(data),
                size,
                Ptr::new(out),
            )
        };
        assert_eq!(call(&mut e, file.len() as u32), 0);
        assert_eq!(e.mem.u32(out), texture);
        let want = d3dx_tex::create_texture_from_file_in_memory(
            &file,
            &d3dx_tex::Caps::default(),
            d3dx_tex::Precision::Double,
        )
        .expect("a DXT1 file");
        assert_eq!(want.levels, 4);
        for (i, at) in [levels, levels + 16, levels + 24, levels + 32]
            .into_iter()
            .enumerate()
        {
            let s = &want.surfaces[i];
            assert_eq!(e.mem.bytes(at, s.bytes.len() as u32), s.bytes, "level {i}");
        }
        assert_eq!(
            e.mem.bytes(levels, 16),
            vec![0x11; 16],
            "the stored level, copied"
        );
        assert_eq!(
            state!(e).graphics.d3dx_texture_sources,
            vec![TextureSource::Translated]
        );
        // The image info.
        let info = e.mem.alloc(28);
        assert_eq!(
            get_image_info_from_file_in_memory(
                &mut e,
                Ptr::new(data),
                file.len() as u32,
                Ptr::new(info)
            ),
            0
        );
        let words: Vec<u32> = (0..7).map(|i| e.mem.u32(info + 4 * i)).collect();
        assert_eq!(words, [8, 4, 1, 4, u32::from_le_bytes(*b"DXT1"), 3, 4]);
        // Cut short: D3DX's error, nothing made.
        assert_eq!(call(&mut e, file.len() as u32 - 1), D3DXERR_INVALIDDATA);
        assert_eq!(
            state!(e).graphics.d3dx_texture_sources.len(),
            1,
            "said once"
        );
    }

    /// A file translated ahead ([`prepare_texture`], before the game's renderer lock) is taken by the create call for
    /// exactly those bytes, and the texture made from it is the one made without it; a create call on other bytes
    /// translates them itself (the kept answer is dropped, never used for them); nothing is kept before the device's
    /// formats are known.
    #[test]
    fn a_texture_translated_ahead_is_taken_only_for_the_same_file() {
        let mut e = Engine::new();
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
        let (device, _texture, levels) = texture_doubles(&mut e);
        let mut file = dxt1(8, 4, 4, 40);
        for (i, b) in file[128..144].iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(37) ^ 0xa5;
        }
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let out = e.mem.alloc(4);
        let size = file.len() as u32;
        let make = |e: &mut Engine| {
            let hr = create_texture_from_file_in_memory(
                e,
                Ptr::new(device),
                Ptr::new(data),
                size,
                Ptr::new(out),
            );
            (hr, e.mem.bytes(levels, 40))
        };
        let plain = make(&mut e);
        assert_eq!(plain.0, 0);
        // Now known: prepared, taken by the create call, the same texture.
        prepare_texture(&mut e, data, size, device);
        assert!(PREPARED.with(|p| p.borrow().is_some()));
        assert_eq!(make(&mut e), plain);
        assert!(PREPARED.with(|p| p.borrow().is_none()), "taken");
        // Prepared for one file, then the create call meets other bytes: the kept answer is not used.
        prepare_texture(&mut e, data, size, device);
        let mut other = file.clone();
        other[128] ^= 0xff;
        e.mem.write(data, &other);
        let changed = make(&mut e);
        e.mem.write(data, &other);
        assert_eq!(changed.0, 0);
        let want = d3dx_tex::create_texture_from_file_in_memory(
            &other,
            &device_caps(&mut e, Ptr::new(device)),
            d3dx_tex::Precision::Double,
        )
        .expect("a DXT1 file");
        assert_eq!(
            &changed.1[..want.surfaces[0].bytes.len()],
            &want.surfaces[0].bytes[..],
            "the other bytes' own translation"
        );
        assert_ne!(changed.1, plain.1);
        // A size of 0 drops what was kept.
        prepare_texture(&mut e, data, size, device);
        prepare_texture(&mut e, 0, 0, 0);
        assert!(PREPARED.with(|p| p.borrow().is_none()));
    }

    /// A file with bytes past its last level (a tool's padding): the answer worked out ahead is kept for the bytes the
    /// create call compares (the file up to what its header describes), so the create call under the renderer's lock
    /// takes it instead of translating again.
    #[test]
    fn a_texture_with_bytes_past_its_last_level_is_taken_when_translated_ahead() {
        let mut e = Engine::new();
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
        let (device, _texture, _levels) = texture_doubles(&mut e);
        let mut file = dxt1(8, 4, 4, 40);
        for (i, b) in file[128..144].iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(59) ^ 0x3c;
        }
        file.extend_from_slice(&[0xee; 24]);
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let out = e.mem.alloc(4);
        let size = file.len() as u32;
        // The device's formats become known with a first create call.
        assert_eq!(
            create_texture_from_file_in_memory(
                &mut e,
                Ptr::new(device),
                Ptr::new(data),
                size,
                Ptr::new(out)
            ),
            0
        );
        prepare_texture(&mut e, data, size, device);
        let bytes = file_bytes(&e, data, size);
        assert!(
            bytes.len() < file.len(),
            "the padding is not part of the file the create call reads"
        );
        let caps = device_caps(&mut e, Ptr::new(device));
        assert!(
            take_prepared(&bytes, false, d3dx_tex::Precision::Double, device, &caps).is_some(),
            "the answer worked out ahead is the one taken"
        );
    }

    /// The precision comes from the calling game thread's own control word: 24 bits at 0x007f
    /// (the main thread after the device), 53 at 0x027f (a loading thread); none at 64 bits, where
    /// the translation steps aside for the DLL or the cache.
    #[test]
    fn the_translation_takes_the_game_threads_precision() {
        let mut e = Engine::new();
        let mut file = dxt1(8, 4, 4, 40);
        for (i, b) in file[128..144].iter_mut().enumerate() {
            *b = (i as u8).wrapping_mul(73) ^ 0x5a;
        }
        let caps = d3dx_tex::Caps::default();
        for (cw, precision) in [
            (0x007f, Some(d3dx_tex::Precision::Single)),
            (0x027f, Some(d3dx_tex::Precision::Double)),
            (0x037f, None),
        ] {
            engine_core::units::crt::set_x87_control_word(&mut e, cw);
            assert_eq!(calling_precision(&mut e), precision, "{cw:#x}");
            if let Some(p) = precision {
                let ours = translated_texture(&file, false, p, &d3dx_tex::Caps::default())
                    .map(|(_, levels)| levels);
                let want = d3dx_tex::create_texture_from_file_in_memory(&file, &caps, p)
                    .expect("a DXT1 file");
                let want: Vec<Vec<u8>> = want.surfaces.into_iter().map(|s| s.bytes).collect();
                assert_eq!(ours.expect("translated"), want, "{cw:#x}");
            }
        }
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
    }

    /// Without the player's DLL (no real device here) what the translation leaves over answers
    /// `D3DXERR_INVALIDDATA`, never the texture cache and its stop: a file that is not DDS, and a
    /// thread at 64-bit precision.
    #[test]
    fn what_is_not_translated_is_unreadable_without_the_dll() {
        let mut e = Engine::new();
        let (device, _, _) = texture_doubles(&mut e);
        let mut bmp = b"BM".to_vec();
        bmp.extend([0u8; 62]);
        let good = dxt1(8, 4, 4, 40);
        for (file, cw) in [(bmp, 0x027f), (good, 0x037f)] {
            engine_core::units::crt::set_x87_control_word(&mut e, cw);
            let data = e.mem.alloc(file.len() as u32);
            e.mem.write(data, &file);
            let (info, out) = (e.mem.alloc(28), e.mem.alloc(4));
            let size = file.len() as u32;
            if cw == 0x027f {
                let hr = get_image_info_from_file_in_memory(
                    &mut e,
                    Ptr::new(data),
                    size,
                    Ptr::new(info),
                );
                assert_eq!(hr, D3DXERR_INVALIDDATA, "image info, {cw:#x}");
            }
            let hr = create_texture_from_file_in_memory(
                &mut e,
                Ptr::new(device),
                Ptr::new(data),
                size,
                Ptr::new(out),
            );
            assert_eq!(hr, D3DXERR_INVALIDDATA, "create, {cw:#x}");
        }
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
    }

    /// What the translation leaves to the DLL or the cache is printed once per kind, not once per
    /// file or message.
    #[test]
    fn what_is_not_translated_is_noted_once_per_kind() {
        let mut e = Engine::new();
        let format = NotTranslated::Crate(d3dx_tex::Untranslated::PixelFormat);
        note_not_translated(&mut e, format, "DDS pixel format 0x32");
        note_not_translated(&mut e, format, "DDS pixel format 0x33");
        note_not_translated(
            &mut e,
            NotTranslated::Precision,
            "a texture made at 64 bits",
        );
        note_not_translated(
            &mut e,
            NotTranslated::Precision,
            "a texture made at 64 bits",
        );
        assert_eq!(
            state!(e).graphics.d3dx_not_translated,
            vec![format, NotTranslated::Precision]
        );
    }

    /// The device and texture doubles: CreateTexture (of an 8x4 DXT1 texture of 4 levels)
    /// records its words and hands out the texture, LockRect each level's memory with a pitch of
    /// the packed row; the device, the texture and the levels' memory.
    fn texture_doubles(e: &mut Engine) -> (u32, u32, u32) {
        const CREATE: u32 = 0x7f00_0100;
        const LOCK: u32 = 0x7f00_0200;
        const UNLOCK: u32 = 0x7f00_0204;
        let device_vtable = e.mem.alloc(4 * 30);
        e.mem.set_u32(device_vtable + DEVICE_CREATE_TEXTURE, CREATE);
        let device = e.mem.alloc(4);
        e.mem.set_u32(device, device_vtable);
        let texture_vtable = e.mem.alloc(4 * 30);
        e.mem.set_u32(texture_vtable + TEXTURE_LOCK_RECT, LOCK);
        e.mem.set_u32(texture_vtable + TEXTURE_UNLOCK_RECT, UNLOCK);
        let texture = e.mem.alloc(4);
        e.mem.set_u32(texture, texture_vtable);
        let levels = e.mem.alloc(4 * 16);
        e.register_double(CREATE, move |e, a| {
            assert_eq!(&a[1..7], &[8, 4, 4, 0, u32::from_le_bytes(*b"DXT1"), 1]);
            e.mem.set_u32(a[7], texture);
            Ret::default()
        });
        e.register_double(LOCK, move |e, a| {
            let (pitch, bits) = [
                (16, levels),
                (8, levels + 16),
                (8, levels + 24),
                (8, levels + 32),
            ][a[1] as usize];
            e.mem.set_u32(a[2], pitch);
            e.mem.set_u32(a[2] + 4, bits);
            Ret::default()
        });
        e.register(UNLOCK, |_, _| Ret::default());
        (device, texture, levels)
    }

    /// A device double for the texture formats' questions: `GetDirect3D` (an `IDirect3D9` double
    /// whose `GetAdapterDisplayMode` gives X8R8G8B8 and whose `Release` does nothing; the calls
    /// counted), `GetCreationParameters` (adapter 0, a HAL device), and a `CreateTexture` that
    /// refuses (`D3DERR_INVALIDCALL`).
    fn format_doubles(e: &mut Engine) -> (u32, std::rc::Rc<std::cell::Cell<u32>>) {
        const GET_DIRECT3D: u32 = 0x7f00_0300;
        const GET_PARAMS: u32 = 0x7f00_0304;
        const DISPLAY_MODE: u32 = 0x7f00_0308;
        const RELEASE: u32 = 0x7f00_030c;
        const CREATE: u32 = 0x7f00_0310;
        let direct3d_vtable = e.mem.alloc(4 * 20);
        e.mem.set_u32(direct3d_vtable + DIRECT3D_RELEASE, RELEASE);
        e.mem.set_u32(
            direct3d_vtable + DIRECT3D_GET_ADAPTER_DISPLAY_MODE,
            DISPLAY_MODE,
        );
        let direct3d = e.mem.alloc(4);
        e.mem.set_u32(direct3d, direct3d_vtable);
        let vtable = e.mem.alloc(4 * 30);
        e.mem.set_u32(vtable + DEVICE_GET_DIRECT3D, GET_DIRECT3D);
        e.mem
            .set_u32(vtable + DEVICE_GET_CREATION_PARAMETERS, GET_PARAMS);
        e.mem.set_u32(vtable + DEVICE_CREATE_TEXTURE, CREATE);
        let device = e.mem.alloc(4);
        e.mem.set_u32(device, vtable);
        let asked = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let counter = std::rc::Rc::clone(&asked);
        e.register_double(GET_DIRECT3D, move |e, a| {
            counter.set(counter.get() + 1);
            e.mem.set_u32(a[1], direct3d);
            Ret::default()
        });
        e.register_double(GET_PARAMS, |e, a| {
            e.mem.set_u32(a[1], 0);
            e.mem.set_u32(a[1] + 4, 1);
            Ret::default()
        });
        e.register_double(DISPLAY_MODE, |e, a| {
            e.mem.set_u32(a[2] + 0xc, 0x16);
            Ret::default()
        });
        e.register(RELEASE, |_, _| Ret::default());
        e.register_double(CREATE, |_, _| Ret {
            eax: 0x8876_086c,
            ..Ret::default()
        });
        (device, asked)
    }

    /// The formats d3dx-tex picks among are the player's adapter table's answers, asked as the
    /// layer's CreateTexture and CreateCubeTexture ask (the device's adapter and type, the display
    /// format, usage 0), in D3DX's order; a format the table has no answer for counts as not
    /// taken (the layer would stop on it); asked once per device.
    #[test]
    fn the_texture_formats_are_the_adapter_tables() {
        let mut e = Engine::new();
        super::super::d3d9::load_adapter_table(
            &mut e,
            "Domain\td0\t15,16,17,1a,1e,31545844\n\
             CheckDeviceFormat\t0 1 16 0 3\t8876086a\t15=0,16=0,17=0,31545844=0\td0\n\
             CheckDeviceFormat\t0 1 16 0 5\t8876086a\t15=0,31545844=0\td0",
        );
        let (device, asked) = format_doubles(&mut e);
        let caps = device_caps(&mut e, Ptr::new(device));
        let dxt1 = u32::from_le_bytes(*b"DXT1");
        assert_eq!(caps.texture_formats, vec![0x15, 0x16, 0x17, dxt1]);
        assert_eq!(caps.cube_formats, vec![0x15, dxt1]);
        assert_eq!(device_caps(&mut e, Ptr::new(device)), caps);
        assert_eq!(asked.get(), 1, "asked once");
    }

    thread_local! {
        /// Whether wgpu draws, for [`device_caps`] on this test's thread (the run-wide answer,
        /// `d3d9real::wgpu_draws`, is `NV_D3D9`'s).
        pub(super) static WGPU_DRAWS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// On wgpu the formats d3dx-tex picks among leave out every one `d3d9_wgpu` does not make
    /// (a texture in one would be drawn as wgpu's stand-in): on a card taking all 57 of D3DX's
    /// table, the 35 wgpu makes, so an A4L4 file becomes A4R4G4B4 (the same nibbles), not an A4L4
    /// texture wgpu draws black. Without wgpu the card's answers stand.
    #[test]
    fn on_wgpu_the_texture_formats_leave_out_what_wgpu_lacks() {
        let every: Vec<u32> = d3dx_tex::table_formats().collect();
        let hex: Vec<String> = every.iter().map(|f| format!("{f:x}")).collect();
        let taken: Vec<String> = hex.iter().map(|f| format!("{f}=0")).collect();
        let table = format!(
            "Domain\td0\t{}\n\
             CheckDeviceFormat\t0 1 16 0 3\t8876086a\t{}\td0\n\
             CheckDeviceFormat\t0 1 16 0 5\t8876086a\t{}\td0",
            hex.join(","),
            taken.join(","),
            taken.join(",")
        );
        let caps_of = |wgpu: bool| {
            let mut e = Engine::new();
            super::super::d3d9::load_adapter_table(&mut e, &table);
            let (device, _) = format_doubles(&mut e);
            WGPU_DRAWS.with(|w| w.set(wgpu));
            let caps = device_caps(&mut e, Ptr::new(device));
            WGPU_DRAWS.with(|w| w.set(false));
            caps
        };
        let card = caps_of(false);
        assert_eq!(card.texture_formats, every);
        assert_eq!(card.cube_formats, every);
        let cc = |s: &[u8; 4]| u32::from_le_bytes(*s);
        let lacking = [
            20,
            40,
            41,
            27,
            29,
            35,
            52,
            61,
            62,
            64,
            67,
            110,
            117,
            cc(b"UYVY"),
            cc(b"RGBG"),
            cc(b"YUY2"),
            cc(b"GRGB"),
            73,
            79,
            83,
            cc(b"AL16"),
            cc(b" R16"),
        ];
        let kept: Vec<u32> = every
            .iter()
            .copied()
            .filter(|f| !lacking.contains(f))
            .collect();
        assert_eq!(kept.len(), 35);
        for &f in &every {
            let makes = d3d9_wgpu::format::format(f).is_some();
            assert_eq!(makes, kept.contains(&f), "{f:#x}");
        }
        let wgpu = caps_of(true);
        assert_eq!(wgpu.texture_formats, kept);
        assert_eq!(wgpu.cube_formats, kept);
        let file = d3dx_tex::synthetic::formats()
            .into_iter()
            .find(|f| f.name == "a4l4-32-one")
            .expect("an A4L4 file");
        let made = |caps: &d3dx_tex::Caps| {
            let t = d3dx_tex::create_texture_from_file_in_memory(
                &file.data,
                caps,
                d3dx_tex::Precision::Single,
            );
            t.expect("made").surfaces[0].format
        };
        assert_eq!(made(&card), d3dx_tex::format::A4L4);
        assert_eq!(made(&wgpu), d3dx_tex::format::A4R4G4B4);
    }

    /// A texture the device refuses to make is left to the DLL as an untranslated one is: without
    /// the DLL (here) the answer is `D3DXERR_INVALIDDATA`, and the run does not stop.
    #[test]
    fn a_texture_the_device_refuses_is_left_to_the_dll() {
        let mut e = Engine::new();
        let (device, _) = format_doubles(&mut e);
        engine_core::units::crt::set_x87_control_word(&mut e, 0x007f);
        let file = dxt1(8, 4, 4, 40);
        let data = e.mem.alloc(file.len() as u32);
        e.mem.write(data, &file);
        let out = e.mem.alloc(4);
        let hr = create_texture_from_file_in_memory(
            &mut e,
            Ptr::new(device),
            Ptr::new(data),
            file.len() as u32,
            Ptr::new(out),
        );
        assert_eq!(hr, D3DXERR_INVALIDDATA);
        // Noted under a kind of its own, so an earlier pixel-format note does not hide it.
        assert_eq!(
            state!(e).graphics.d3dx_not_translated,
            vec![NotTranslated::Refused]
        );
        engine_core::units::crt::set_x87_control_word(&mut e, 0x027f);
    }
}

#[cfg(test)]
mod tests_yaw_pitch_roll {
    use super::*;

    /// Calls of the player's d3dx9_38.dll (TEST DATA from `scripts/d3dx-measure functions`,
    /// 2026-10-22 and 2026-10-27; all 52,000 measured calls match): control word, yaw, pitch,
    /// roll, the 16 words answered.
    const MEASURED: &[(u16, [u32; 3], &str)] = &[
        (0x027f, [0x3502_59ac, 0xbf80_0000, 0xaa41_20f1], "3f800000 a9e00000 b50259a9 00000000 b4db5f32 3f0a5140 bf576aa5 00000000 348cdb6b 3f576aa5 3f0a5140 00000000 00000000 00000000 00000000 3f800000"),
        (0x007f, [0xb19a_5166, 0xbf80_0000, 0x2e3d_00a7], "3f800000 2dcc3cc0 31991352 00000000 318060a4 3f0a5140 bf576aa5 00000000 b126c1b7 3f576aa5 3f0a5140 00000000 00000000 00000000 00000000 3f800000"),
        // At 24-bit precision the diagonal's two subtractions round each (53-bit would give
        // 3eed1081 first).
        (0x007f, [0xbf80_0000, 0xb8a0_cc29, 0x3f0a_a4ca], "3eed1080 3f03f704 3f389596 00000000 be8e92d6 3f5b5d97 bede1b83 00000000 bf576aa4 38a0d000 3f0a5140 00000000 00000000 00000000 00000000 3f800000"),
        (0x027f, [0x7fc1_2345, 0x4080_0000, 0x03d3_e5e5], "7fc12345 7fc12345 7fc12345 00000000 7fc12345 7fc12345 7fc12345 00000000 7fc12345 7fc12345 7fc12345 00000000 00000000 00000000 00000000 3f800000"),
        // A signalling NaN comes out quiet; an infinity gives the positive default NaN.
        (0x027f, [0x7f80_0001, 0x3eaa_aaab, 0x3400_0000], "7fc00001 7fc00001 7fc00001 00000000 7fc00001 7fc00001 7fc00001 00000000 7fc00001 7fc00001 7fc00001 00000000 00000000 00000000 00000000 3f800000"),
        (0x027f, [0x7f80_0000, 0x3eaa_aaab, 0x8080_0000], "7fc00000 7fc00000 7fc00000 00000000 7fc00000 7fc00000 7fc00000 00000000 7fc00000 7fc00000 7fc00000 00000000 00000000 00000000 00000000 3f800000"),
        // Angles too big for the reduction: NaNs of both signs.
        (0x007f, [0x5f80_0000, 0xff80_0000, 0xdc65_9399], "ffc00000 7fc00000 7fc00000 00000000 7fc00000 ffc00000 7fc00000 00000000 7fc00000 7fc00000 ffc00000 00000000 00000000 00000000 00000000 3f800000"),
        (0x007f, [0, 0, 0], "3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000 00000000 00000000 00000000 00000000 3f800000"),
    ];

    #[test]
    fn rotation_yaw_pitch_roll_matches_the_dll() {
        for (cw, [yaw, pitch, roll], want) in MEASURED {
            let mut e = Engine::new();
            engine_core::units::crt::set_x87_control_word(&mut e, *cw);
            let out = e.mem.alloc(64);
            assert_eq!(
                matrix_rotation_yaw_pitch_roll(&mut e, Ptr::new(out), *yaw, *pitch, *roll),
                out
            );
            let got: Vec<String> = (0..16)
                .map(|i| format!("{:08x}", e.mem.u32(out + 4 * i)))
                .collect();
            assert_eq!(
                got.join(" "),
                *want,
                "{yaw:08x} {pitch:08x} {roll:08x} at {cw:04x}"
            );
        }
    }

    #[test]
    fn sine_and_cosine_follow_the_quadrants() {
        let f = f32::from_bits;
        for (x, s, c) in [
            (0.0f32, 0.0f32, 1.0f32),
            (std::f32::consts::FRAC_PI_2, 1.0, 0.0),
            (std::f32::consts::PI, 0.0, -1.0),
            (-std::f32::consts::FRAC_PI_2, -1.0, 0.0),
        ] {
            let (sin, cos) = sse2_sin_cos(x.to_bits());
            assert!(
                (f(sin) - s).abs() < 1e-6 && (f(cos) - c).abs() < 1e-6,
                "{x}"
            );
        }
        // The import is registered under its name.
        assert!(crate::imports()
            .iter()
            .any(|(dll, name, _)| *dll == "d3dx9_38.dll"
                && *name == "D3DXMatrixRotationYawPitchRoll"));
    }
}

#[cfg(test)]
mod tests_vec3_normalize {
    use super::*;

    /// Every measured call (`NV_D3DX_FUNCTIONS` names the machine-local file; without it the
    /// test has nothing to check).
    #[test]
    fn vec3_normalize_matches_the_whole_measurement() {
        let rows = measured_rows("D3DXVec3Normalize");
        for (alias, cw, inputs, want) in &rows {
            let v: [u32; 3] = inputs[0].clone().try_into().unwrap();
            let got: Vec<String> = vec3_normalize_sse2(v)
                .iter()
                .map(|w| format!("{w:08x}"))
                .collect();
            assert_eq!(&got.join(" "), want, "{alias} {cw:04x} {v:08x?}");
        }
        eprintln!("D3DXVec3Normalize: {} measured calls match", rows.len());
    }

    /// Calls of the player's d3dx9_38.dll (TEST DATA from `scripts/d3dx-measure functions`,
    /// 2026-10-22, AMD Ryzen AI 9 HX 370; all 4000 measured calls match): control word, input,
    /// output. The SSE2 version does not read the x87 control word.
    const MEASURED: &[(u16, &str, &str)] = &[
        // A NaN anywhere: the length compare is unordered, the zero vector.
        (
            0x027f,
            "7fc12345 bd8a73f1 e67b2ff7",
            "00000000 00000000 00000000",
        ),
        (
            0x027f,
            "7f800001 2569bcb6 bd1eb497",
            "00000000 00000000 00000000",
        ),
        // Below 2^-46 squared (denormals, tiny normals): the zero vector.
        (
            0x027f,
            "1e3ce508 00800000 20000000",
            "00000000 00000000 00000000",
        ),
        (
            0x027f,
            "00800000 8d0cfe4e 81a2d0d6",
            "00000000 00000000 00000000",
        ),
        // An infinity: the estimate of 1/sqrt(inf) is 0, 0 * inf the default NaN.
        (
            0x027f,
            "4b30935a 00000000 ff800000",
            "ffc00000 ffc00000 ffc00000",
        ),
        // An overflowing square: the same.
        (
            0x007f,
            "80000001 6ac06de4 5d8ff60e",
            "ffc00000 ffc00000 ffc00000",
        ),
        // Ordinary vectors: one Newton step on the estimate.
        (
            0x027f,
            "40490fdb 34000000 00800000",
            "3f800000 3322f983 0028be61",
        ),
        (
            0x027f,
            "c0c9ff54 c024191f 40f2b5d2",
            "bf1e7fc1 be80c2d5 3f3e71db",
        ),
        (
            0x007f,
            "c0000000 bbb19cfb bf800000",
            "bf64f901 bb1edc92 bee4f901",
        ),
    ];

    #[test]
    fn vec3_normalize_matches_the_dll() {
        if !single::reference_estimates() {
            return; // RSQRTSS answers differ from the reference processor's
        }
        let words = |t: &str| -> Vec<u32> {
            t.split(' ')
                .map(|w| u32::from_str_radix(w, 16).unwrap())
                .collect()
        };
        for (cw, input, want) in MEASURED {
            let mut e = Engine::new();
            engine_core::units::crt::set_x87_control_word(&mut e, *cw);
            let v = e.mem.alloc(12);
            for (i, w) in words(input).iter().enumerate() {
                e.mem.set_u32(v + 4 * i as u32, *w);
            }
            // Out and v the same: the input is read first.
            assert_eq!(vec3_normalize(&mut e, Ptr::new(v), Ptr::new(v)), v);
            let got: Vec<String> = (0..3)
                .map(|i| format!("{:08x}", e.mem.u32(v + 4 * i)))
                .collect();
            assert_eq!(got.join(" "), *want, "{input} at {cw:04x}");
        }
    }
}

#[cfg(test)]
mod tests_measured_files {
    use super::*;

    fn hex(words: &[u32]) -> String {
        words
            .iter()
            .map(|w| format!("{w:08x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Every measured call of the four functions (`NV_D3DX_FUNCTIONS`, see [`measured_rows`]).
    /// The measurement did not record where its matrix buffers sat, so a transform must match
    /// one of the two paths.
    #[test]
    fn the_sse2_functions_match_the_whole_measurement() {
        let mut n = 0;
        for (alias, cw, i, want) in measured_rows("D3DXVec3Normalize") {
            let got = hex(&vec3_normalize_sse2(i[0].clone().try_into().unwrap()));
            assert_eq!(got, want, "Vec3Normalize {alias} {cw:04x} {:08x?}", i[0]);
            n += 1;
        }
        for (alias, cw, i, want) in measured_rows("D3DXPlaneNormalize") {
            let got = hex(&plane_normalize_sse2(i[0].clone().try_into().unwrap()));
            assert_eq!(got, want, "PlaneNormalize {alias} {cw:04x} {:08x?}", i[0]);
            n += 1;
        }
        for name in [
            "D3DXPlaneTransform",
            "D3DXVec3TransformCoord",
            "D3DXVec4Transform",
        ] {
            for (alias, cw, i, want) in measured_rows(name) {
                let m: [u32; 16] = i[1].clone().try_into().unwrap();
                // `/m16`, `/m4`: the matrix on or off a 16-byte boundary (the edge measurement);
                // no tag: not recorded, either path.
                let which: &[bool] = if alias.ends_with("/m16") {
                    &[true]
                } else if alias.ends_with("/m4") {
                    &[false]
                } else {
                    &[false, true]
                };
                let paths: Vec<String> = which
                    .iter()
                    .map(|&a| {
                        if name != "D3DXVec3TransformCoord" {
                            hex(&vec4_transform_sse2(&i[0], &m, a))
                        } else {
                            hex(&vec3_transform_coord_sse2(&i[0], &m, a))
                        }
                    })
                    .collect();
                assert!(
                    paths.contains(&want),
                    "{name} {alias} {cw:04x} {:08x?} {m:08x?}: {want} not in {paths:?}",
                    i[0]
                );
                n += 1;
            }
        }
        for (alias, cw, i, want) in measured_rows("D3DXMatrixInverse") {
            let m: [u32; 16] = i[0].clone().try_into().unwrap();
            let (result, det) = want.split_once('|').unwrap();
            match matrix_inverse_sse2(&m) {
                Some((d, inv)) => {
                    let base = if alias == "out=in" {
                        m
                    } else {
                        [0x5555_5555; 16]
                    };
                    let _ = base;
                    assert_eq!(hex(&inv), result, "Inverse {alias} {cw:04x} {m:08x?}");
                    if det != "-" {
                        assert_eq!(format!("{d:08x}"), det, "Inverse det {m:08x?}");
                    }
                }
                None => {
                    // Nothing written: the out buffer as the tool filled it (or the input).
                    let untouched = if alias == "out=in" {
                        hex(&m)
                    } else {
                        hex(&[0x5555_5555; 16])
                    };
                    assert_eq!(result, untouched, "Inverse singular {alias} {m:08x?}");
                    if det != "-" {
                        assert_eq!(det, "55555555", "Inverse singular det {m:08x?}");
                    }
                }
            }
            n += 1;
        }
        eprintln!("{n} measured calls match");
    }
}

#[cfg(test)]
mod tests_sse2_functions {
    use super::*;

    fn words(t: &str) -> Vec<u32> {
        t.split(' ')
            .map(|w| u32::from_str_radix(w, 16).unwrap())
            .collect()
    }

    fn hex(w: &[u32]) -> String {
        w.iter()
            .map(|w| format!("{w:08x}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    // Calls of the player's d3dx9_38.dll (TEST DATA from `scripts/d3dx-measure functions`,
    // 2026-10-22, AMD Ryzen AI 9 HX 370; all 20,000 measured calls of the four functions match):
    // input words, output words. The measured matrices sat off a 16-byte boundary.

    #[test]
    fn plane_normalize_matches_the_dll() {
        for (input, want) in [
            // A NaN in the normal: all four zero.
            (
                "d3feed54 5b1dadf9 7f800001 eb2d318b",
                "00000000 00000000 00000000 00000000",
            ),
            (
                "1e3ce508 7fc12345 1e3ce508 ffc00000",
                "00000000 00000000 00000000 00000000",
            ),
            // An overflowing square: the default NaN everywhere.
            (
                "5b0ad945 bd4dc548 7a33da59 dadf75b2",
                "ffc00000 ffc00000 ffc00000 ffc00000",
            ),
        ] {
            let p: [u32; 4] = words(input).try_into().unwrap();
            assert_eq!(hex(&plane_normalize_sse2(p)), want, "{input}");
        }
    }

    #[test]
    fn transforms_match_the_dll() {
        if !single::reference_estimates() {
            return; // RSQRTSS answers differ from the reference processor's
        }
        for (v, m, want) in [
            ("bf800000 7fc12345 bf800000", "3f080b70 bd666117 c107882d c20e7268 bf20fa26 39ae03dc c01c34ca bb686714 3f5111c0 3a337df8 3969a8ad 3b34abb8 4111a064 3f1b25e2 bec49d84 c2b9f7ba", "7fc12345 7fc12345 7fc12345"),
            ("6616aafd 2b2a6c45 3540d4a7", "398932ea 3b475c33 c11bc793 bdb4d888 c035b89b 422fc87a c4585b66 bd2ad4bd 395218a4 42983d67 bd5e4ee0 39e0b303 3d9731e3 bf744566 bd9b0072 3f24d23c", "bb4236f5 bd0d1aaa 42dc8458"),
        ] {
            let m: [u32; 16] = words(m).try_into().unwrap();
            assert_eq!(hex(&vec3_transform_coord_sse2(&words(v), &m, false)), want, "{v}");
        }
        for (v, m, want) in [
            ("2b1c723c e0ee1787 98e36450 ea6ef488", "420ebbeb 41a6fa8f 402db204 bf5d1ab0 3bdb78e1 c0a00442 bac0dd66 3f0193fc c0892191 3d98c3f7 c44f23df 43cb97c0 3f126d00 c4514d41 3f74ad22 c053716a", "ea08ad34 6f435dbf ea6462ad 6b455d65"),
            ("bcfdc8ba 4029713d b4703f8d b58eff69", "b9648796 c43c3652 c02f6d42 00000000 ba179c3e ba5526bb c4549196 00000000 bbad3619 3d5ffe57 bf606396 00000000 80800000 7fc12345 80800000 3f800000", "bac7cfd3 7fc12345 c50cb0c7 b58eff69"),
        ] {
            let m: [u32; 16] = words(m).try_into().unwrap();
            assert_eq!(hex(&vec4_transform_sse2(&words(v), &m, false)), want, "{v}");
        }
    }

    #[test]
    fn matrix_inverse_matches_the_dll() {
        let m: [u32; 16] = words("c4779013 c46d0c0d 439e49be 3d003fc3 4402c71e c227972c 3f403b3a 42e78421 ba6d58e4 3c1fc7e7 400d85ba c0ffa558 bf1ad120 3e2376d8 c080bfba bd7af630").try_into().unwrap();
        let (det, inv) = matrix_inverse_sse2(&m).expect("not singular");
        assert_eq!(det, 0xcb81_be35);
        assert_eq!(hex(&inv), "b8a10f25 3ae8c904 3cd24882 3c099229 ba80eb10 bb011313 bce3f7e5 bdbe9279 b7e5678f b9b425e5 bb476aeb be813f09 b712fe43 b8cceb6a be0113d9 bd8f5532");
        // A determinant of infinity: every word the default NaN, the determinant written.
        let m: [u32; 16] = words("5ff3eb27 fac1e3eb e1d816db 40408654 9cc61f6f 8d906b31 c298b5ff d2b8bdad 11b37d63 7856a80d 2fa573a2 bc087d0b 868ba278 9b4efcc8 b6a75f56 125dbdf1").try_into().unwrap();
        let (det, inv) = matrix_inverse_sse2(&m).expect("an infinite determinant is not zero");
        assert_eq!(det, 0x7f80_0000);
        assert!(inv.iter().all(|&w| w == 0xffc0_0000));
        // A NaN determinant: null, nothing written.
        let m: [u32; 16] = words("80800000 80800000 80800000 7fc00000 7f800000 ff7fffff 40490fdb 00000001 40490fdb 3eaaaaab 1e3ce508 7fc00000 7f800000 00800000 34000000 3eaaaaab").try_into().unwrap();
        assert_eq!(matrix_inverse_sse2(&m), None);
        let mut e = Engine::new();
        let (out, det, at) = (e.mem.alloc(64), e.mem.alloc(4), e.mem.alloc(64));
        e.mem.set_u32(det, 0x5555_5555);
        for (i, w) in m.iter().enumerate() {
            e.mem.set_u32(at + 4 * i as u32, *w);
        }
        assert_eq!(
            matrix_inverse(&mut e, Ptr::new(out), Ptr::new(det), Ptr::new(at)),
            0
        );
        assert_eq!(e.mem.u32(det), 0x5555_5555);
    }
}

/// `D3DXGetVertexShaderProfile` and `D3DXGetPixelShaderProfile` away from Windows (no
/// `d3dx9_38.dll` there): the profile named by the device's capabilities, as the DLL answers it
/// for a device of shader model 3 (`vs_3_0`, `ps_3_0`: compared with the DLL on Windows,
/// `d3dxreal`'s `tests_profiles`). The renderer asks them when it makes its program caches
/// (`NiXenonRenderer` vtable +0x90, `00e6bdc0`). A device of a lower model is not provided (the
/// machine table's card is model 3).
pub mod profiles {
    use crate::{Engine, Ptr};

    /// `D3DCAPS9`'s size and its `VertexShaderVersion` (+0xc4) and `PixelShaderVersion` (+0xcc).
    const CAPS_SIZE: u32 = 304;
    const VERTEX_SHADER_VERSION: u32 = 0xc4;
    const PIXEL_SHADER_VERSION: u32 = 0xcc;
    /// `IDirect3DDevice9::GetDeviceCaps`'s slot offset (slot 7).
    const GET_DEVICE_CAPS: u32 = 7 * 4;

    /// The profile of a shader version word (`0xFFFE0300` vertex 3.0, `0xFFFF0300` pixel 3.0),
    /// `None` below model 3 (not provided).
    pub fn profile(version: u32, pixel: bool) -> Option<&'static [u8]> {
        let major = (version >> 8) & 0xff;
        (major >= 3).then_some(if pixel { b"ps_3_0" } else { b"vs_3_0" })
    }

    /// The profile string in engine memory, made once per text.
    fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
        static MADE: std::sync::Mutex<Vec<(usize, Vec<u8>, u32)>> =
            std::sync::Mutex::new(Vec::new());
        let key = e as *const Engine as usize;
        let mut made = MADE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, _, at)) = made.iter().find(|(k, b, _)| *k == key && b == bytes) {
            return *at;
        }
        let at = e.mem.alloc(bytes.len() as u32 + 1);
        e.mem.write(at, bytes);
        e.mem.set_u8(at + bytes.len() as u32, 0);
        made.push((key, bytes.to_vec(), at));
        at
    }

    fn answer(e: &mut Engine, device: Ptr, pixel: bool) -> u32 {
        let caps = e.mem.alloc(CAPS_SIZE);
        let hr = e.vcall(device.addr(), GET_DEVICE_CAPS, &[caps]).u32();
        let version = e.mem.u32(
            caps + if pixel {
                PIXEL_SHADER_VERSION
            } else {
                VERTEX_SHADER_VERSION
            },
        );
        e.mem.free(caps);
        assert!(
            hr == 0,
            "D3DXGet*ShaderProfile: the device's GetDeviceCaps answered {hr:#x}"
        );
        match profile(version, pixel) {
            Some(bytes) => text(e, bytes),
            None => panic!(
                "D3DXGet{}ShaderProfile for a device of shader version {version:#x} is not provided",
                if pixel { "Pixel" } else { "Vertex" }
            ),
        }
    }

    // Platform: replaces d3dx9_38.dll D3DXGetVertexShaderProfile (import, off Windows)
    /// `D3DXGetVertexShaderProfile(device)` (see the module).
    pub fn get_vertex_shader_profile(e: &mut Engine, device: Ptr) -> u32 {
        answer(e, device, false)
    }

    // Platform: replaces d3dx9_38.dll D3DXGetPixelShaderProfile (import, off Windows)
    /// `D3DXGetPixelShaderProfile(device)` (see the module).
    pub fn get_pixel_shader_profile(e: &mut Engine, device: Ptr) -> u32 {
        answer(e, device, true)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn shader_model_3_names_its_profiles() {
            assert_eq!(super::profile(0xfffe_0300, false), Some(&b"vs_3_0"[..]));
            assert_eq!(super::profile(0xffff_0300, true), Some(&b"ps_3_0"[..]));
            assert_eq!(super::profile(0xffff_0200, true), None);
        }
    }
}

/// The core's direct calls of the D3DX maths imports (`engine_core::d3dx_direct`) against the calls
/// by address.
#[cfg(test)]
mod tests_direct {
    use super::*;
    use crate::AbiFn;
    use engine_core::d3dx_direct as direct;

    /// One import's function as itself, by its Rust name here.
    #[derive(Clone, Copy)]
    enum Plain {
        Two(direct::Fn2),
        Three(direct::Fn3),
    }

    /// The nine imports: their names, slots, the table's words form of each and the function of that
    /// name here (each row ties the four together).
    fn named() -> [(&'static str, u32, AbiFn, Plain); 9] {
        [
            (
                "D3DXMatrixMultiplyTranspose",
                direct::MATRIX_MULTIPLY_TRANSPOSE,
                DIRECT.matrix_multiply_transpose.0,
                Plain::Three(matrix_multiply_transpose),
            ),
            (
                "D3DXVec3TransformCoord",
                direct::VEC3_TRANSFORM_COORD,
                DIRECT.vec3_transform_coord.0,
                Plain::Three(vec3_transform_coord),
            ),
            (
                "D3DXPlaneTransform",
                direct::PLANE_TRANSFORM,
                DIRECT.plane_transform.0,
                Plain::Three(plane_transform),
            ),
            (
                "D3DXVec3Normalize",
                direct::VEC3_NORMALIZE,
                DIRECT.vec3_normalize.0,
                Plain::Two(vec3_normalize),
            ),
            (
                "D3DXVec3TransformNormal",
                direct::VEC3_TRANSFORM_NORMAL,
                DIRECT.vec3_transform_normal.0,
                Plain::Three(vec3_transform_normal),
            ),
            (
                "D3DXMatrixMultiply",
                direct::MATRIX_MULTIPLY,
                DIRECT.matrix_multiply.0,
                Plain::Three(matrix_multiply),
            ),
            (
                "D3DXMatrixInverse",
                direct::MATRIX_INVERSE,
                DIRECT.matrix_inverse.0,
                Plain::Three(matrix_inverse),
            ),
            (
                "D3DXMatrixTranspose",
                direct::MATRIX_TRANSPOSE,
                DIRECT.matrix_transpose.0,
                Plain::Two(matrix_transpose),
            ),
            (
                "D3DXPlaneNormalize",
                direct::PLANE_NORMALIZE,
                DIRECT.plane_normalize.0,
                Plain::Two(plane_normalize),
            ),
        ]
    }

    /// What the direct calls check a slot against is what the import table registers there: one
    /// value each, so in play the slot holds it.
    #[test]
    fn the_direct_table_is_what_the_imports_register() {
        let table = crate::imports();
        for (name, _, f, _) in named() {
            let registered = table
                .iter()
                .find(|(dll, n, _)| *dll == "d3dx9_38.dll" && *n == name)
                .unwrap_or_else(|| panic!("no import {name}"))
                .2;
            assert!(engine_core::abi::same_fn(registered, f), "{name}");
        }
        assert!(
            std::ptr::eq(crate::LAYER.d3dx, &DIRECT),
            "the layer hands the core this table"
        );
    }

    /// An engine with the nine imports at their exe slots, as the game's import table has them.
    fn engine_with_imports() -> Engine {
        let mut e = Engine::new();
        let imports: Vec<engine_core::exe::Import> = named()
            .iter()
            .map(|(name, slot, _, _)| engine_core::exe::Import {
                slot: *slot,
                dll: "d3dx9_38.dll".to_string(),
                name: name.to_string(),
            })
            .collect();
        assert_eq!(e.register_imports(&imports), 9);
        e
    }

    /// Each import called directly gives the memory and the answer of the call by address and of the
    /// function of its name called as itself, over matrices, vectors and planes with zeros, NaNs,
    /// infinities, denormals and ordinary values: the out words, the inverse's determinant word, and
    /// the inputs left as they were. All but each slot's first call go direct.
    #[test]
    fn each_import_called_directly_answers_as_by_address() {
        let mut e = engine_with_imports();
        let special = [
            0u32,
            0x8000_0000,
            0x7fc0_0000,
            0x7f80_0000,
            0xff80_0000,
            1,
            0x3f80_0000,
        ];
        let mut x = 0x9e37_79b9u32;
        let mut next = move || {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            if x >> 28 == 0 {
                special[(x >> 8) as usize % special.len()]
            } else {
                ((x >> 8) as f32 / 16_777_216.0 * 8.0 - 4.0).to_bits()
            }
        };
        // The inputs on a 16-byte boundary (an allocation is only sure of 8).
        let input = (e.mem.alloc(64 * 3 + 16 + 16) + 15) & !15;
        // By address, directly, and the function of the import's name as itself: an out matrix and a
        // determinant word each.
        let outs = [e.mem.alloc(64), e.mem.alloc(64), e.mem.alloc(64)];
        let dets = [e.mem.alloc(4), e.mem.alloc(4), e.mem.alloc(4)];
        let before = direct::direct_calls();
        let rounds = 64u32;
        for round in 0..rounds {
            for i in 0..52 {
                e.mem.set_u32(input + 4 * i, next());
            }
            let given = e.mem.bytes(input, 4 * 52);
            // The matrix on a 16-byte boundary in even rounds, off it in odd ones (the vector transforms
            // take one of two paths by that).
            let (a, b) = (Ptr::new(input), Ptr::new(input + 64 + 4 * (round % 2)));
            assert_eq!(
                b.addr() & 0xf == 0,
                round % 2 == 0,
                "round {round}: the boundary"
            );
            for (k, (name, slot, _, plain)) in named().iter().enumerate() {
                for out in outs {
                    for i in 0..16 {
                        e.mem.set_u32(out + 4 * i, 0xdead_beef);
                    }
                }
                for det in dets {
                    e.mem.set_u32(det, 0xdead_beef);
                }
                let words: Vec<u32> = match k {
                    3 | 7 | 8 => vec![outs[0], a.addr()],
                    6 => vec![outs[0], dets[0], b.addr()],
                    _ => vec![outs[0], a.addr(), b.addr()],
                };
                let first = e.call(*slot, &words).u32();
                let (out, det) = (Ptr::new(outs[1]), Ptr::new(dets[1]));
                let second = match k {
                    0 => direct::matrix_multiply_transpose(&mut e, out, a, b),
                    1 => direct::vec3_transform_coord(&mut e, out, a, b),
                    2 => direct::plane_transform(&mut e, out, a, b),
                    3 => direct::vec3_normalize(&mut e, out, a),
                    4 => direct::vec3_transform_normal(&mut e, out, a, b),
                    5 => direct::matrix_multiply(&mut e, out, a, b),
                    6 => direct::matrix_inverse(&mut e, out, det, b),
                    7 => direct::matrix_transpose(&mut e, out, a),
                    _ => direct::plane_normalize(&mut e, out, a),
                };
                let (out, det) = (Ptr::new(outs[2]), Ptr::new(dets[2]));
                let third = match (k, *plain) {
                    (3 | 7 | 8, Plain::Two(f)) => f(&mut e, out, a),
                    (6, Plain::Three(f)) => f(&mut e, out, det, b),
                    (0..=2 | 4 | 5, Plain::Three(f)) => f(&mut e, out, a, b),
                    _ => panic!("{name}: the function takes another number of words"),
                };
                // Each answer as which out it is, or its word (a singular matrix's inverse answers 0).
                let answer = |w: u32, i: usize| if w == outs[i] { u32::MAX } else { w };
                assert_eq!(
                    answer(second.addr(), 1),
                    answer(first, 0),
                    "{name}: the answer"
                );
                assert_eq!(
                    answer(third, 2),
                    answer(first, 0),
                    "{name}: by its function"
                );
                let written = |e: &Engine, i: usize| (e.mem.bytes(outs[i], 64), e.mem.u32(dets[i]));
                assert_eq!(
                    written(&e, 1),
                    written(&e, 0),
                    "{name}: out and determinant"
                );
                assert_eq!(written(&e, 2), written(&e, 0), "{name}: by its function");
                assert_eq!(
                    e.mem.bytes(input, 4 * 52),
                    given,
                    "{name}: the inputs left alone"
                );
            }
        }
        assert_eq!(direct::direct_calls() - before, u64::from(rounds) * 9);
    }

    /// A double registered over each slot (a test's, or a hook's) is what the calls reach from then
    /// on, by address with the words given: nothing goes direct past it.
    #[test]
    fn a_double_over_a_slot_is_called_by_address() {
        let mut e = engine_with_imports();
        let out = e.mem.alloc(16);
        let (a, b) = (Ptr::new(e.mem.alloc(64)), Ptr::new(e.mem.alloc(64)));
        for (_, slot, _, _) in named() {
            // Each import once by address, so the call cache holds the slot's registration.
            e.call(slot, &[out, a.addr(), b.addr()]);
            e.register(slot, |e, w| {
                e.mem.set_u32(w[0], 0x600d);
                e.mem.set_u32(w[0] + 4, w[1]);
                crate::Ret {
                    eax: 0x1234,
                    ..crate::Ret::default()
                }
            });
        }
        let before = direct::direct_calls();
        let o = Ptr::new(out);
        for k in 0..9 {
            e.mem.set_u32(out, 0);
            let answer = match k {
                0 => direct::matrix_multiply_transpose(&mut e, o, a, b),
                1 => direct::vec3_transform_coord(&mut e, o, a, b),
                2 => direct::plane_transform(&mut e, o, a, b),
                3 => direct::vec3_normalize(&mut e, o, a),
                4 => direct::vec3_transform_normal(&mut e, o, a, b),
                5 => direct::matrix_multiply(&mut e, o, a, b),
                6 => direct::matrix_inverse(&mut e, o, a, b),
                7 => direct::matrix_transpose(&mut e, o, a),
                _ => direct::plane_normalize(&mut e, o, a),
            };
            assert_eq!(answer.addr(), 0x1234, "import {k}: the double's answer");
            assert_eq!(e.mem.u32(out), 0x600d, "import {k}: the double ran");
            assert_eq!(e.mem.u32(out + 4), a.addr(), "import {k}: its words");
        }
        assert_eq!(direct::direct_calls(), before, "none went direct");
    }
}
