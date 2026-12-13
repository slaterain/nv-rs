fn stored(x: f64) -> f32 {
    f32::from_bits(engine_core::x87::x87_store32(x))
}
use crate::havok::{self, FAMILY};
use engine_core::{prelude::*, typed_call};

#[derive(Clone, Copy)]
struct Segment {
    start: [f32; 3],
    delta: [f32; 3],
    near: f32,
    far: f32,
}
impl Segment {
    fn clip(&mut self, axis: usize, low: f32, high: f32) {
        let origin = self.start[axis];
        let d = self.delta[axis];
        if d == 0. {
            if origin < low || origin > high {
                self.far = -1.;
            }
            return;
        }
        let t = (low - origin) / d;
        let u = (high - origin) / d;
        self.near = self.near.max(t.min(u));
        self.far = self.far.min(t.max(u));
    }
    fn active(self) -> bool {
        self.near < self.far
    }
}
#[allow(clippy::too_many_arguments)]
fn walk<const N: usize>(
    e: &mut Engine,
    result: u32,
    tree: u32,
    from: u32,
    to: u32,
    listener: u32,
    reach: [f32; 3],
    mode: u32,
    frame: u32,
) -> u32 {
    let root = e.mem.u32(tree);
    let entries = e.mem.u32(tree + 28);
    let capacity = match e.mem.i32(tree + 12) {
        n if n > 0 => n as u32,
        _ => 128,
    };
    let router = typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e));
    let scratch = e.mem.u32(router);
    let stride = 16 * u32::try_from(N).expect("bounded index");
    e.mem
        .set_u32(router, scratch + ((capacity * stride + 127) & !127));
    let axes = [0u32, 1, 2];
    let origin = axes.map(|i| e.mem.f32(tree + 48 + 4 * i));
    let scale = axes.map(|i| (e.mem.f32(tree + 64 + 4 * i) - origin[i as usize]) / 65535.);
    let mut rays: [Segment; N] = std::array::from_fn(|lane| {
        let offset = |i: u32| {
            4 * (i * u32::try_from(N).expect("bounded index")
                + u32::try_from(lane).expect("bounded index"))
        };
        let start = axes.map(|i| e.mem.f32(from + offset(i)));
        let delta = axes.map(|i| e.mem.f32(to + offset(i)) - start[i as usize]);
        let enabled = N == 1
            || e.mem
                .u32(0x0126_8460 + mode * 16 + 4 * u32::try_from(lane).expect("bounded index"))
                != 0;
        Segment {
            start,
            delta,
            near: 0.,
            far: if enabled { 1. } else { 0. },
        }
    });
    if N > 1 {
        for lane in 0..4 {
            e.mem
                .set_u32(frame + 0x170 + 4 * lane, e.mem.u32(0x0101_2068));
        }
    }
    let mut node = root;
    let mut pending = Vec::new();
    let mut refresh = true;
    loop {
        if refresh && N == 1 {
            let limit = stored(e.vcall(listener, 12, &[]).st0);
            rays[0].far = rays[0].far.min(limit);
        }
        let key = e.mem.u32(node);
        let data = e.mem.u32(node + 4);
        if key & 0x8000_0000 != 0 {
            let axis = (key & 3) as usize;
            let children = node + (key & 0x7fff_fffc);
            let split = |v: u32| origin[axis] + scale[axis] * v as f32;
            let low = split(data & 65535) + reach[axis];
            let high = split(data >> 16) - reach[axis];
            let mut left = rays;
            let mut right = rays;
            for lane in &mut left {
                lane.clip(axis, f32::NEG_INFINITY, low);
            }
            for lane in &mut right {
                lane.clip(axis, high, f32::INFINITY);
            }
            let mut pair = [(children, left), (children + 8, right)];
            if rays[0].delta[axis] < 0. {
                pair.swap(0, 1);
            }
            let mut iter = pair
                .into_iter()
                .filter(|(_, r)| r.iter().any(|a| a.active()));
            if let Some(first) = iter.next() {
                if let Some(second) = iter.next() {
                    let slot =
                        scratch + stride * u32::try_from(pending.len()).expect("bounded index");
                    e.mem.set_u32(slot, second.0);
                    for (i, s) in second.1.iter().enumerate() {
                        let off = u32::try_from(i).expect("bounded index") * 4;
                        e.mem.set_f32(slot + 4 + off, s.near);
                        e.mem.set_f32(
                            slot + 4 + 4 * u32::try_from(N).expect("bounded index") + off,
                            s.far,
                        );
                    }
                    pending.push(second);
                }
                (node, rays) = first;
                refresh = false;
                continue;
            }
        } else if key != 0x7fff_ffff {
            for i in 0..data as i32 {
                let p = entries + 16 * (key + i as u32);
                let mut hit = false;
                for (lane, mut segment) in rays.into_iter().enumerate() {
                    for j in 0..3 {
                        let q = p + 2 * u32::try_from(j).expect("bounded index");
                        let bound = |off: u32| origin[j] + scale[j] * f32::from(e.mem.u16(q + off));
                        segment.clip(j, bound(0) - reach[j], bound(8) + reach[j]);
                    }
                    hit |= segment.active();
                    if N > 1 {
                        e.mem.set_u32(
                            frame + 0x1e0 + 4 * u32::try_from(lane).expect("bounded index"),
                            if segment.active() { u32::MAX } else { 0 },
                        );
                    }
                }
                if hit {
                    let id = u32::from(e.mem.u16(p + 6)) | (u32::from(e.mem.u16(p + 14)) << 16);
                    if N == 1 {
                        e.vcall(listener, 4, &[frame + 63, id]);
                    } else {
                        e.vcall(listener, 4, &[id, frame + 0x1e0]);
                        e.vcall(listener, 8, &[frame + 0x170]);
                        for (i, r) in rays.iter_mut().enumerate() {
                            r.far =
                                r.far.min(e.mem.f32(
                                    frame + 0x170 + 4 * u32::try_from(i).expect("bounded index"),
                                ));
                        }
                    }
                }
            }
        }
        let Some(next) = pending.pop() else { break };
        (node, rays) = next;
        refresh = true;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, havok::agents::memory_router(e));
    e.mem.set_u32(router, scratch);
    if N == 1 {
        e.vcall(listener, 8, &[result]);
    } else {
        e.mem.set_u8(result, 1);
    }
    result
}
// Typed from 00df2750
pub fn sweep(e: &mut Engine, result: Ptr, tree: Ptr, path: Ptr, listener: Ptr, radius: f32) -> Ptr {
    let p = path.addr();
    let reach = [32, 36, 40].map(|off| radius + e.mem.f32(p + off));
    e.with_stack(0x1a0, |e, f| {
        walk::<1>(
            e,
            result.addr(),
            tree.addr(),
            p,
            p + 16,
            listener.addr(),
            reach,
            0,
            f.addr(),
        );
    });
    result
}
// Typed from 00d98ca0
pub fn cast(e: &mut Engine, result: u32, query: u32, from: u32, to: u32, collector: u32) -> u32 {
    e.with_stack(0x400, |e, f| {
        walk::<1>(
            e,
            result,
            query,
            from,
            to,
            collector,
            [0.; 3],
            0,
            f.addr() + 0x220,
        )
    })
}
// Typed from 00d99570
pub fn packet(
    e: &mut Engine,
    done: u32,
    query: u32,
    from: u32,
    to: u32,
    collector: u32,
    mode: u32,
) -> u32 {
    e.with_stack(0x400, |e, f| {
        walk::<4>(
            e,
            done,
            query,
            from,
            to,
            collector,
            [0.; 3],
            mode,
            f.addr() + 0xb0,
        )
    })
}
