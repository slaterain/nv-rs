use engine_core::prelude::*;
fn record_body(e: &mut Engine, this: u32, root_field: u32, body: u32) {
    let root = chain_root(e, body);
    e.mem.set_u32(this + root_field, root);
    let key = e.mem.u32(body + 4);
    e.mem.set_u32(this + root_field + 4, key);
    let depth = chain_depth(e, body);
    let keys = this + root_field + 8;
    e.mem.set_u32(keys + depth.wrapping_mul(4), 0xffff_ffff);
    let mut walker = body;
    for index in (0..depth).rev() {
        let key = e.mem.u32(walker + 4);
        e.mem.set_u32(keys + index * 4, key);
        walker = e.mem.u32(walker + 0xc);
    }
}
fn chain_depth(e: &Engine, body: u32) -> u32 {
    let mut depth = 0;
    let mut parent = e.mem.u32(body + 0xc);
    while parent != 0 {
        depth += 1;
        parent = e.mem.u32(parent + 0xc);
    }
    depth
}
fn chain_root(e: &Engine, body: u32) -> u32 {
    let mut root = body;
    loop {
        let parent = e.mem.u32(root + 0xc);
        if parent == 0 {
            return root;
        }
        root = parent;
    }
}
// Typed from 00cd3b20
pub fn hkp_closest_cd_point_collector_add_cd_point(e: &mut Engine, this: Ptr, point: Ptr) {
    let collector = this.addr();
    let new = point.addr();
    if e.mem.u32(collector + 0x30) != 0 {
        let stored = e.mem.f32(collector + 0x2c);
        let distance = e.mem.f32(new + 0x1c);
        if !(stored)
            .partial_cmp(&(distance))
            .is_some_and(|order| order.is_gt())
        {
            return;
        }
    }
    for word in 0..8 {
        let value = e.mem.u32(new + word * 4);
        e.mem.set_u32(collector + 0x10 + word * 4, value);
    }
    let body_a = e.mem.u32(new + 0x20);
    record_body(e, collector, 0x30, body_a);
    let body_b = e.mem.u32(new + 0x24);
    record_body(e, collector, 0x58, body_b);
    let distance = x87_quiet_bits(e.mem.u32(new + 0x1c));
    e.mem.set_u32(collector + 4, distance);
}
