use super::layouts::HkpMoppRayBundleVirtualMachine;
use engine_core::prelude::*;
const ONE_FLOAT: u32 = 0x0101_2068;
const QUERY_RAY_ON_TREE: u32 = 0x00dd_3210;
const SCALE_DOUBLE: u32 = 0x010d_5198;
const ZERO_VECTOR: u32 = 0x0126_8460;
fn ld(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .u32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}
fn shufps(v: Lanes, imm: u32) -> Lanes {
    std::array::from_fn(|i| v[((imm >> (2 * i)) & 3) as usize])
}
fn splat(word: u32) -> Lanes {
    [word; 4]
}
fn st(e: &mut Engine, address: u32, v: Lanes) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x - y)
}
type Lanes = [u32; 4];
fn lanewise(a: Lanes, b: Lanes, f: impl Fn(f32, f32) -> f32) -> Lanes {
    std::array::from_fn(|i| f(f32::from_bits(a[i]), f32::from_bits(b[i])).to_bits())
}
// Typed from 00dd4870
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn query_ray_bundle(
    e: &mut Engine,
    this: Ptr<HkpMoppRayBundleVirtualMachine>,
    result: Ptr,
    container: Ptr,
    info: Ptr,
    rays: Ptr,
    output: Ptr,
    mask: Ptr,
) -> Ptr {
    let this_addr = this.addr();
    let one = e.mem.u32(ONE_FLOAT);
    st(e, this_addr + 0xb0, splat(one));
    e.set(this, HkpMoppRayBundleVirtualMachine::m_container, container);
    e.set(this, HkpMoppRayBundleVirtualMachine::m_output, output);
    // The ray bundle is copied into the machine: the from vectors to +0x70, the to vectors
    // to +0x40.
    for (source, dest) in [
        (0x00, 0x70),
        (0x10, 0x80),
        (0x20, 0x90),
        (0x30, 0x40),
        (0x40, 0x50),
        (0x50, 0x60),
    ] {
        let v = ld(e, rays.addr() + source);
        st(e, this_addr + dest, v);
    }
    e.set(this, HkpMoppRayBundleVirtualMachine::m_info, info);
    let code = e.mem.u32(info.addr() + 0x20);
    let scale = e.mem.f32(info.addr() + 0x1c);
    // 1 / scale through the x87 stack (a double, then stored as a float).
    let inverse = crate::native::to_float(1.0f64 / f64::from(scale));
    st(e, this_addr + 0x20, splat(inverse.to_bits()));
    let step = crate::native::to_float(f64::from(scale) * e.mem.f64(SCALE_DOUBLE));
    let step_vec = splat(step.to_bits());
    let origin = ld(e, info.addr() + 0x10);
    let origin_x = shufps(origin, 0x00);
    let origin_y = shufps(origin, 0x55);
    let origin_z = shufps(origin, 0xaa);
    e.with_stack(0xc0, |e, frame| {
        let t = frame.addr();
        let from_x = ld(e, this_addr + 0x70);
        let to_x = ld(e, this_addr + 0x40);
        let from_y = ld(e, this_addr + 0x80);
        let to_y = ld(e, this_addr + 0x50);
        let from_z = ld(e, this_addr + 0x90);
        let to_z = ld(e, this_addr + 0x60);
        st(e, t + 0x10, mulps(subps(from_x, origin_x), step_vec));
        st(e, t + 0x40, mulps(step_vec, subps(to_x, origin_x)));
        st(e, t + 0x20, mulps(step_vec, subps(from_y, origin_y)));
        st(e, t + 0x50, mulps(step_vec, subps(to_y, origin_y)));
        st(e, t + 0x30, mulps(step_vec, subps(from_z, origin_z)));
        st(e, t + 0x60, mulps(subps(to_z, origin_z), step_vec));
        // The active-ray mask follows the six vectors; a zero vector, the walk state A
        // (zero offset, scale exponent and terminal offset, scale vector `step`) follows it.
        let mask_vec = ld(e, mask.addr());
        st(e, t + 0x70, mask_vec);
        st(e, t + 0x80, [0; 4]);
        e.mem.set_u32(t + 0x90, 0);
        st(e, t + 0xa0, step_vec);
        e.mem.set_u32(t + 0xb0, 0);
        e.mem.set_u32(t + 0xb4, 0);
        e.set(this, HkpMoppRayBundleVirtualMachine::m_rays, rays);
        let zero = ld(e, ZERO_VECTOR);
        st(e, this_addr + 0xa0, zero);
        let first_command = e.mem.u8(code);
        let chunk_mask = u32::from(first_command != 0x0d).wrapping_sub(1);
        e.set(
            this,
            HkpMoppRayBundleVirtualMachine::m_chunkMask,
            chunk_mask,
        );
        e.call(
            QUERY_RAY_ON_TREE,
            &args![this, t + 0x80, code, t + 0x10, 0u32],
        );
    });
    let hit = ld(e, this_addr + 0xa0);
    st(e, result.addr(), hit);
    result
}
