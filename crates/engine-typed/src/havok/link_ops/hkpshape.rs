use engine_core::prelude::*;
const LANE_MASK_VECTORS: u32 = 0x0126_8460;
const RAY_LANE_MASKS: u32 = 0x010c_92e0;
// Typed from 00c9e400
pub fn hkp_shape_cast_ray_bundle_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    bundle: Ptr,
    outputs: u32,
    lanes: Ptr,
) -> Ptr {
    let base = bundle.addr();
    // The transposed rays: lane `n` of each coordinate vector, with 0 as the fourth word.
    let ray_point = |e: &Engine, group: u32, n: u32| -> [u32; 4] {
        [
            e.mem.u32(base + group + 4 * n),
            e.mem.u32(base + group + 0x10 + 4 * n),
            e.mem.u32(base + group + 0x20 + 4 * n),
            0,
        ]
    };
    let rays: Vec<([u32; 4], [u32; 4])> = (0..4)
        .map(|n| (ray_point(e, 0, n), ray_point(e, 0x30, n)))
        .collect();
    let filter_info = e.mem.u32(base + 0x60);
    let user_data = e.mem.u32(base + 0x64);

    // The input (0x28 bytes) and the hit flag the cast returns through its first argument.
    let hits = e.with_stack(0x40, |e, frame| {
        let input = frame.addr();
        let flag = frame.addr() + 0x30;
        let mut hits = 0u32;
        for (n, (from, to)) in rays.iter().enumerate() {
            let lane_mask = e
                .mem
                .u32(RAY_LANE_MASKS + 4 * u32::try_from(n).expect("index fits in a game word"));
            let signs = (0..4).fold(0u32, |signs, lane| {
                signs | ((e.mem.u32(lanes.addr() + 4 * lane) >> 31) << lane)
            });
            if lane_mask & signs == 0 {
                continue;
            }
            for (word, value) in from.iter().chain(to.iter()).enumerate() {
                e.mem.set_u32(
                    input + 4 * u32::try_from(word).expect("index fits in a game word"),
                    *value,
                );
            }
            e.mem.set_u32(input + 0x20, filter_info);
            e.mem.set_u32(input + 0x24, user_data);
            let output =
                outputs.wrapping_add(0x50 * u32::try_from(n).expect("index fits in a game word"));
            e.vcall(this.addr(), 0x20, &args![flag, input, output]);
            if e.mem.u8(flag) != 0 {
                hits |= lane_mask;
            }
        }
        hits
    });
    let vector = e.mem.bytes(LANE_MASK_VECTORS + (hits << 4), 16);
    e.mem.write(result.addr(), &vector);
    result
}
