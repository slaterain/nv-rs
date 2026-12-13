use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AABB_CAST: u32 = 0x00da_8180;
const HALF: u32 = 0x0101_6248;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_MOPP: u32 = 0x010c_e8e8;
type Lanes = [f32; 4];
const ONES: u32 = 0x010e_c7f0;
fn load_lanes(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn store_lanes(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d2f0d0
pub fn hkp_mopp_agent_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
    start_output: u32,
) {
    let (a, b, i) = (body_a.addr(), body_b.addr(), input.addr());
    profile_record(e, LABEL_MOPP);
    e.with_stack(0x100, |e, frame| {
        let transform = frame.addr();
        let low = frame.addr() + 0x40;
        let high = frame.addr() + 0x50;
        let moved = frame.addr() + 0x60;
        let record = frame.addr() + 0x70;
        let machine = frame.addr() + 0xb0;
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(e.mem.u32(b + 8)),
                Ptr::new(e.mem.u32(a + 8))
            )
        );
        let shape = e.mem.u32(a);
        let radius = x87_quiet(e.mem.f32(i + 8));
        e.vcall(shape, 0x1c, &args![transform, radius, low]);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(moved),
                Ptr::new(e.mem.u32(b + 8)),
                Ptr::new(i + 0x50)
            )
        );
        let radius = x87_quiet(e.mem.f32(i + 8));
        let half = e.global::<f32>(HALF);
        let ones = load_lanes(e, ONES);
        let minimum = load_lanes(e, low);
        let maximum = load_lanes(e, high);
        let path = load_lanes(e, moved);
        let center: Lanes =
            std::array::from_fn(|lane| (ones[lane] - half) * minimum[lane] + maximum[lane] * half);
        let far: Lanes = std::array::from_fn(|lane| path[lane] + center[lane]);
        let extent: Lanes =
            std::array::from_fn(|lane| half * (maximum[lane] - minimum[lane]) + radius);
        store_lanes(e, record, center);
        store_lanes(e, record + 0x10, far);
        store_lanes(e, record + 0x20, extent);
        e.mem.set_u32(record + 0x30, i);
        e.mem.set_u32(record + 0x34, a);
        e.mem.set_u32(record + 0x38, b);
        e.call(AABB_CAST, &args![machine, record, output, start_output]);
    });
    profile_record(e, LABEL_END);
}
