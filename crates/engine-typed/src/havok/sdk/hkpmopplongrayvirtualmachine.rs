use engine_core::prelude::*;
fn run_query(e: &mut Engine, this: Ptr, tree: Ptr, ray: Ptr) {
    let this_addr = this.addr();
    let extent = e.mem.f32(tree.addr() + 0x1c);
    e.mem.set_u32(this_addr + 0x10, tree.addr());
    e.mem.set_f32(
        this_addr + 0x14,
        crate::native::to_float(1.0f64 / f64::from(extent)),
    );
    let bytecode = e.mem.u32(tree.addr() + 0x20);
    let scale = extent * SCALE;
    let origin = lanes(e, tree.addr() + 0x10);
    let start = lanes(e, ray.addr());
    let end = lanes(e, ray.addr() + 0x10);
    for offset in (0..0x10).step_by(4) {
        let from = e.mem.u32(ray.addr() + offset);
        e.mem.set_u32(this_addr + 0x20 + offset, from);
        let to = e.mem.u32(ray.addr() + 0x10 + offset);
        e.mem.set_u32(this_addr + 0x30 + offset, to);
    }
    let first = e.mem.u32(ray.addr() + 0x20);
    e.mem.set_u32(this_addr + 0x40, first);
    let second = e.mem.u32(ray.addr() + 0x24);
    e.mem.set_u32(this_addr + 0x44, second);
    e.mem.set_u8(this_addr + 0x50, 0);
    let opcode = e.mem.u8(bytecode);
    let mode = if opcode != 0x0d { 0 } else { u32::MAX };
    e.mem.set_u32(this_addr + 0x68, mode);
    e.with_stack(0x60, |e, block| {
        let state = block.addr();
        let segment = state + 0x20;
        e.mem.set_f32(state + 0x14, scale);
        for lane in 0..4u32 {
            let i = lane as usize;
            e.mem
                .set_f32(segment + 4 * lane, scale * (start[i] - origin[i]));
            e.mem
                .set_f32(segment + 0x10 + 4 * lane, scale * (end[i] - origin[i]));
        }
        e.call(
            QUERY_RAY_ON_TREE,
            &args![this, state, bytecode, segment, 0u32],
        );
    });
}
const QUERY_RAY_ON_TREE: u32 = 0x00dd_1f30;
const SCALE: f32 = 1.0 / 65536.0;
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(at + offset))
}
// Typed from 00dd2df0
pub fn long_ray_query_fills_the_machine_and_reports_the_hit(
    e: &mut Engine,
    this: Ptr,
    out_hit: Ptr,
    collector: u32,
    tree: Ptr,
    ray: Ptr,
    extra: u32,
) -> Ptr {
    let one = x87_quiet_bits(0x3f80_0000);
    e.mem.set_u32(this.addr() + 0x54, one);
    e.mem.set_u32(this.addr() + 0x64, collector);
    e.mem.set_u32(this.addr() + 0x58, extra);
    run_query(e, this, tree, ray);
    let hit = e.mem.u8(this.addr() + 0x50);
    e.mem.set_u8(out_hit.addr(), hit);
    out_hit
}
