use engine_core::prelude::*;
type Vec4 = [f32; 4];
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum_of_three(mulps(a, b))
}
fn load(e: &Engine, at: Ptr) -> Vec4 {
    let at = at.addr();
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    subps(a, b)
}
fn sum_of_three(v: Vec4) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
// Typed from 00cd7530
pub fn weights(e: &mut Engine, p: Ptr, a: Ptr, b: Ptr, c: Ptr, out: Ptr) {
    let point = load(e, p);
    let va = load(e, a);
    let vb = load(e, b);
    let vc = load(e, c);
    let e1 = sub(va, vb);
    let e2 = sub(vc, vb);
    let n1 = dot3(e1, e1);
    let n2 = dot3(e2, e2);
    // `MULPS` with `e2` as the destination.
    let d = dot3(e2, e1);
    // The x87 stack code with the x87 choice of NaN; `rounded` is a store to a scratch
    // float, `wide` the load of one.
    let (fsub, fmul, fdiv) = (x87_sub, x87_mul, x87_div);
    let rounded = |value: f64| f32::from_bits(store_float(value));
    let wide = |value: f32| x87_load32(value.to_bits());
    let n1n2 = rounded(fmul(wide(n1), wide(n2)));
    let d2 = rounded(fmul(wide(d), wide(d)));
    let det = rounded(fsub(wide(n1n2), wide(d2)));
    let out = out.addr();
    if det > 0.0 {
        let inv = rounded(fdiv(1.0, wide(det)));
        let from_point = sub(vb, point);
        let p1 = dot3(from_point, e1);
        let p2 = dot3(from_point, e2);
        let (d, n1, n2) = (wide(d), wide(n1), wide(n2));
        let x = rounded(fsub(fmul(wide(p2), d), fmul(n2, wide(p1))));
        let y = rounded(fsub(fmul(wide(p1), d), fmul(n1, wide(p2))));
        let (x_d, y_d, inv_d) = (wide(x), wide(y), wide(inv));
        e.mem.set_u32(out, store_float(fmul(x_d, inv_d)));
        let rest = fsub(fsub(wide(det), x_d), y_d);
        e.mem.set_u32(out + 4, store_float(fmul(rest, inv_d)));
        e.mem.set_u32(out + 8, store_float(fmul(y_d, inv_d)));
        return;
    }
    let e3 = sub(va, vc);
    let n3 = dot3(e3, e3);
    // The fraction of the edge `from` + `edge`, `length` long, that `p` projects on (`FDIVR`
    // of the scratch float by the loaded length).
    let fraction = |from: Vec4, edge: Vec4, length: f32| -> f32 {
        let along = dot3(sub(point, from), edge);
        rounded(fdiv(wide(along), wide(length)))
    };
    let one_minus = |value: f32| f32::from_bits(store_float(fsub(1.0, wide(value))));
    if !(n1).partial_cmp(&(n2)).is_some_and(|order| order.is_ge()) {
        if !(n3).partial_cmp(&(n2)).is_some_and(|order| order.is_ge()) {
            let r = fraction(vb, e2, n2);
            e.mem.set_f32(out, 0.0);
            e.mem.set_f32(out + 8, r);
            e.mem.set_f32(out + 4, one_minus(r));
        } else {
            let q = fraction(vc, e3, n3);
            e.mem.set_f32(out, q);
            e.mem.set_f32(out + 4, 0.0);
            e.mem.set_f32(out + 8, one_minus(q));
        }
    } else if !(n3).partial_cmp(&(n1)).is_some_and(|order| order.is_ge()) {
        let r = fraction(vb, e1, n1);
        e.mem.set_f32(out, r);
        e.mem.set_f32(out + 4, one_minus(r));
        e.mem.set_f32(out + 8, 0.0);
    } else {
        e.mem.set_f32(out + 4, 0.0);
        if 0.0 < n3 {
            let q = fraction(vc, e3, n3);
            e.mem.set_f32(out, q);
            e.mem.set_f32(out + 8, one_minus(q));
        } else {
            e.mem.set_f32(out, 0.0);
            e.mem.set_f32(out + 8, 0.0);
        }
    }
}

fn mulps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn subps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
