use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SLOT_GET_VERTICES: u32 = 0x3c;
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00d41930
pub fn hkp_pred_gsk_agent3_sep_normal(
    e: &mut Engine,
    pair: Ptr,
    _unused: u32,
    data: Ptr,
    out: Ptr,
) {
    let (pair, data, out) = (pair.addr(), data.addr(), out.addr());
    // The frame's slots are addressed from the stack pointer after the prologue; the block
    // starts 0xc bytes above it.
    e.with_stack(0x194, |e, frame| {
        let f = frame.addr().wrapping_sub(0xc);
        let body_a = e.mem.u32(pair);
        let body_b = e.mem.u32(pair + 4);
        let shape_b = e.mem.u32(body_b);
        let shape_a = e.mem.u32(body_a);
        let count_a = u32::from(e.mem.u8(data + 8));
        let count_b = u32::from(e.mem.u8(data + 9));
        let flags = u32::from(e.mem.u8(data + 0xa));
        let solver = f + 0x20;
        e.mem.set_u32(solver, count_a);
        e.mem.set_u32(solver + 4, count_b);
        e.mem.set_u32(solver + 8, flags & 0xf);
        e.mem.set_u32(solver + 0xc, flags >> 4);
        e.mem.set_u32(solver + 0x10, 0);
        e.mem.set_u32(solver + 0x14, 0);
        e.vcall(shape_a, SLOT_GET_VERTICES, &args![data, count_a, f + 0x40]);
        e.vcall(
            shape_b,
            SLOT_GET_VERTICES,
            &args![data + count_a * 2, count_b, f + 0x100],
        );
        typed_call!(
            FAMILY,
            0x00da_ad40,
            crate::havok::numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(
                e,
                Ptr::new(solver),
                Ptr::new(shape_a),
                Ptr::new(shape_b),
                Ptr::new(pair + 0x20),
                Ptr::new(f + 0x10)
            )
        );
        if e.mem.u32(solver + 0x14) != 0 {
            typed_call!(
                FAMILY,
                0x00da_9790,
                crate::havok::gsk::export_cache(e, Ptr::new(solver), Ptr::new(data))
            );
        }
        let result = load_vec(e, f + 0x10);
        let fourth = x87_quiet(result[3]);
        let motion = e.mem.u32(e.mem.u32(pair) + 8);
        let column_0 = load_vec(e, motion);
        let column_1 = load_vec(e, motion + 0x10);
        let column_2 = load_vec(e, motion + 0x20);
        let turned: Vec4 = std::array::from_fn(|lane| {
            (result[1] * column_1[lane] + result[0] * column_0[lane]) + result[2] * column_2[lane]
        });
        store_vec(e, out, turned);
        let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
        let radius_a = x87_quiet(e.mem.f32(shape_a + 0x10));
        let radii = rounded(f64::from(radius_b) + f64::from(radius_a));
        let gap = f32::from_bits(store_float(rounded(f64::from(fourth) - radii)));
        e.mem.set_u32(out + 0xc, gap.to_bits());
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
