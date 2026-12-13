//! Clip MOPP branches against a sphere or a packet of half spaces.
use crate::havok::{
    listener_ops::support_115_a_property_makes_the_local_record_current::{
        self as subtree, append_hit, big_endian, byte, copy_state,
    },
    FAMILY,
};
use engine_core::{
    prelude::*,
    typed_call,
    x87::{x87_div, x87_load32, x87_mul, x87_store32},
};
#[derive(Clone, Copy)]
struct Region {
    planes: bool,
    split: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Relation {
    Outside,
    Inside,
    Partial,
}
fn copy_bounds(e: &mut Engine, src: u32, dst: u32) {
    for j in (0..32).step_by(4) {
        e.mem.set_u32(dst + j, e.mem.u32(src + j));
    }
}
fn init(e: &mut Engine, object: u32, machine: u32, third: u32, fourth: u32) {
    let scale = x87_div(1.0, x87_load32(e.mem.u32(object + 28)));
    for j in [0, 4, 8, 12, 16] {
        e.mem.set_u32(machine - 56 + j, 0);
    }
    e.mem.set_u32(machine - 36, 16);
    let reciprocal = x87_store32(scale);
    let extent = x87_store32(x87_mul(x87_load32(reciprocal), e.mem.f64(0x0109_1c00)));
    for i in [0, 4, 8, 12] {
        e.mem.set_u32(machine - 32 + i, 0);
        e.mem.set_u32(machine - 16 + i, extent);
    }
    e.mem.set_u32(machine, third);
    e.mem.set_u32(machine + 32, fourth);
    e.mem.set_u32(machine + 16, reciprocal);
}
impl Region {
    fn setup(self, e: &mut Engine, object: Ptr, source: Ptr, third: u32, fourth: u32) {
        let obj = object.addr();
        let src = source.addr();
        let size = if self.planes { 0x900 } else { 0x300 };
        e.with_stack(size, |e, frame| {
            let top = (frame.addr() + size - 0x104) & !15;
            let machine = top - if self.planes { 0x440 } else { 0x40 };
            let code = e.mem.u32(obj + 32);
            init(e, obj, machine, third, fourth);
            if self.planes {
                let count = e.mem.u32(src);
                let input = e.mem.u32(src + 4);
                let groups = count.div_ceil(4);
                let [x, y, z] = [16, 20, 24].map(|j| e.mem.f32(obj + j));
                e.mem.set_u32(machine + 48, groups);
                for group in 0..groups {
                    let packet = machine + 64 + 64 * group;
                    for lane in 0..4 {
                        let index = group * 4 + lane;
                        let point = input + 16 * if index < count { index } else { group * 4 };
                        let [a, b, c, d] = [0, 4, 8, 12].map(|j| e.mem.f32(point + j));
                        let offset = ((y * b + x * a) + z * c) + d;
                        let dst = packet + lane * 4;
                        for (j, v) in [(0, a), (16, b), (32, c)] {
                            e.mem.set_f32(dst + j, v);
                            e.mem.set_u32(
                                dst + 0x200 + j,
                                v.to_bits() & e.mem.u32(0x0101_7d10 + lane * 4),
                            );
                        }
                        e.mem.set_f32(dst + 48, offset + offset);
                        e.mem.set_u32(dst + 0x230, 0);
                    }
                }
            } else {
                for j in [0, 4, 8] {
                    let diff = e.mem.f32(src + j) - e.mem.f32(obj + 16 + j);
                    e.mem.set_f32(machine + 48 + j, diff + diff);
                }
                let radius = crate::havok::quiet(e.mem.f32(src + 12));
                e.mem.set_f32(machine + 60, radius + radius);
            }
            self.descend(e, machine, machine - 56, code, machine - 32);
        });
    }
    fn descend(self, e: &mut Engine, m: u32, s: u32, c: u32, b: u32) {
        let (machine, state, code, bounds) = (Ptr::new(m), Ptr::new(s), Ptr::new(c), Ptr::new(b));
        match (self.planes, self.split) {
            (true, false) => typed_call!(
                FAMILY,
                0x00e5_d7d0,
                walk_planes(e, machine, state, code, bounds)
            ),
            (true, true) => typed_call!(
                FAMILY,
                0x00e5_e430,
                partition_planes(e, machine, state, code, bounds)
            ),
            (false, false) => typed_call!(
                FAMILY,
                0x00e5_f070,
                walk_sphere(e, machine, state, code, bounds)
            ),
            (false, true) => typed_call!(
                FAMILY,
                0x00e5_fb50,
                partition_sphere(e, machine, state, code, bounds)
            ),
        }
    }
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    fn classify(self, e: &Engine, m: u32, b: u32) -> Relation {
        let sum = [0, 4, 8].map(|j| e.mem.f32(b + 16 + j) + e.mem.f32(b + j));
        let extent = [0, 4, 8].map(|j| e.mem.f32(b + 16 + j) - e.mem.f32(b + j));
        if self.planes {
            let [x, y, z] = sum;
            let [dx, dy, dz] = extent;
            let mut inside = true;
            for group in 0..e.mem.u32(m + 48) {
                for lane in 0..4 {
                    let p = m + 64 + group * 64 + lane * 4;
                    let plane = |j| e.mem.f32(p + j);
                    let distance = (plane(16) * y + plane(0) * x) + (plane(32) * z + plane(48));
                    let radius = (plane(512) * dx + plane(528) * dy) + plane(544) * dz;
                    if !(distance - radius < 0.0) {
                        return Relation::Outside;
                    }
                    inside &= distance + radius < 0.0;
                }
            }
            if inside {
                Relation::Inside
            } else {
                Relation::Partial
            }
        } else {
            let mut near = [0.0; 3];
            let mut far = [0.0; 3];
            for (i, j) in [0, 4, 8].into_iter().enumerate() {
                let diff = f32::from_bits(
                    (sum[i] - e.mem.f32(m + 48 + j)).to_bits() & e.mem.u32(0x0101_7d10 + j),
                );
                near[i] = if diff < extent[i] { diff } else { extent[i] } - diff;
                far[i] = extent[i] + diff;
            }
            let squared = |[x, y, z]: [f32; 3]| z * z + (y * y + x * x);
            let radius = e.mem.f32(m + 60);
            let limit = radius * radius;
            if limit < squared(near) {
                Relation::Outside
            } else if squared(far) < limit {
                Relation::Inside
            } else {
                Relation::Partial
            }
        }
    }
    fn process(self, e: &mut Engine, m: u32, state: u32, code: u32, bounds: u32) -> bool {
        match self.classify(e, m, bounds) {
            Relation::Outside => false,
            Relation::Partial => true,
            Relation::Inside => {
                let dst = Ptr::new(m + 32);
                let s = Ptr::new(state);
                let c = Ptr::new(code);
                if self.split {
                    typed_call!(
                        FAMILY,
                        0x00e6_6600,
                        subtree::walk_near_subtree(e, dst, s, c)
                    );
                    typed_call!(FAMILY, 0x00e6_6290, subtree::walk_far_subtree(e, dst, s, c));
                } else {
                    typed_call!(
                        FAMILY,
                        0x00e6_5ee0,
                        subtree::a_property_makes_the_local_record_current(e, dst, s, c)
                    );
                }
                false
            }
        }
    }
    fn run(self, e: &mut Engine, m: u32, mut state: u32, mut c: u32, bounds: u32) {
        e.with_stack(0x500, |e, frame| {
            let top = (frame.addr() + 0x3fc) & !15;
            let base = top
                - match (self.planes, self.split) {
                    (true, false) => 0x2d0,
                    (true, true) => 0x2a0,
                    _ => 0x290,
                };
            let local = base
                + if self.planes && !self.split {
                    0x58
                } else {
                    0x28
                };
            let other = local + 24;
            loop {
                let op = byte(e, c);
                match op {
                    0 => return,
                    1..=4 => {
                        let shift = e.mem.u32(state + 20);
                        for j in 0..3 {
                            let v = byte(e, c + 1 + j).wrapping_shl(shift);
                            e.mem.set_u32(
                                local + 8 + 4 * j,
                                e.mem.u32(state + 8 + 4 * j).wrapping_add(v),
                            );
                        }
                        e.mem.set_u32(local + 20, shift.wrapping_sub(op));
                        for j in [0, 4] {
                            e.mem.set_u32(local + j, e.mem.u32(state + j));
                        }
                        state = local;
                        c += 4;
                    }
                    5..=7 => {
                        let width = op - 4;
                        c = c.wrapping_add(1 + width + big_endian(e, c + 1, width));
                    }
                    9..=11 | 96..=107 => {
                        let width = if op <= 11 {
                            1 << (op - 9)
                        } else {
                            1 << ((op - 96) / 4)
                        };
                        let word = big_endian(e, c + 1, width);
                        if op >= 96 {
                            e.mem.set_u32(local + 4 + 4 * (op & 3), word);
                        }
                        let property = e.mem.u32(local + 4);
                        if state != local {
                            copy_state(e, state, local);
                            state = local;
                        }
                        if op >= 96 {
                            e.mem.set_u32(local + 4, property);
                        } else {
                            let value = if op == 11 {
                                word
                            } else {
                                word.wrapping_add(e.mem.u32(state))
                            };
                            e.mem.set_u32(state, value);
                        }
                        c += width + 1;
                    }
                    19..=28 => {
                        let skip = byte(e, c + 3);
                        copy_bounds(e, bounds, other);
                        self.descend(e, m, state, c + 4, other);
                        c += 4 + skip;
                    }
                    16..=18 | 32..=37 => {
                        copy_bounds(e, bounds, other);
                        let (axis, first, second, left, right) = match op {
                            16..=18 => (
                                op - 16,
                                byte(e, c + 1),
                                byte(e, c + 2),
                                c + 4,
                                c + 4 + byte(e, c + 3),
                            ),
                            32..=34 => (
                                op - 32,
                                byte(e, c + 1) + 1,
                                byte(e, c + 1),
                                c + 3,
                                c + 3 + byte(e, c + 2),
                            ),
                            _ => (
                                op - 35,
                                byte(e, c + 1),
                                byte(e, c + 2),
                                c + 7 + big_endian(e, c + 3, 2),
                                c + 7 + big_endian(e, c + 5, 2),
                            ),
                        };
                        e.mem
                            .set_f32(bounds + 16 + axis * 4, coordinate(e, m, state, axis, first));
                        e.mem
                            .set_f32(other + axis * 4, coordinate(e, m, state, axis, second));
                        let left = clip(e, m, state, left, bounds);
                        let right = clip(e, m, state, right, other);
                        let visit_right = self.process(e, m, state, right, other);
                        let visit_left = self.process(e, m, state, left, bounds);
                        match (visit_left, visit_right) {
                            (false, false) => return,
                            (false, true) => {
                                copy_bounds(e, other, bounds);
                                c = right;
                            }
                            (true, true) => {
                                self.descend(e, m, state, right, other);
                                c = left;
                            }
                            (true, false) => c = left,
                        }
                    }
                    38..=43 => {
                        c = clip(e, m, state, c, bounds);
                        if !self.process(e, m, state, c, bounds) {
                            return;
                        }
                    }
                    48..=83 => {
                        let id = if op < 80 {
                            op - 48
                        } else {
                            big_endian(e, c + 1, op - 79)
                        };
                        append_hit(e, e.mem.u32(m), id.wrapping_add(e.mem.u32(state)));
                        return;
                    }
                    _ => corrupt(
                        e,
                        base + if self.planes {
                            if self.split {
                                0x64
                            } else {
                                0x94
                            }
                        } else {
                            0x84
                        },
                        top - 0x200,
                        op,
                    ),
                }
            }
        });
    }
}
fn coordinate(e: &Engine, m: u32, s: u32, axis: u32, value: u32) -> f32 {
    let integer = value
        .wrapping_shl(e.mem.u32(s + 20))
        .wrapping_add(e.mem.u32(s + 8 + axis * 4));
    f32::from_bits(x87_store32(x87_mul(
        f64::from(integer as i32),
        x87_load32(e.mem.u32(m + 16)),
    )))
}
fn clip(e: &mut Engine, m: u32, state: u32, mut code: u32, b: u32) -> u32 {
    loop {
        let op = byte(e, code);
        let (axis, low, high) = match op {
            38..=40 => {
                let j = op - 38;
                let lo = coordinate(e, m, state, j, byte(e, code + 1));
                let hi = coordinate(e, m, state, j, byte(e, code + 2));
                code += 3;
                (j, lo, hi)
            }
            41..=43 => {
                let scale = |offset| {
                    f32::from_bits(x87_store32(x87_mul(
                        f64::from(big_endian(e, code + offset, 3)),
                        x87_load32(e.mem.u32(m + 16)),
                    )))
                };
                let pair = (op - 41, scale(1), scale(4));
                code += 7;
                pair
            }
            _ => return code,
        };
        e.mem.set_f32(b + 4 * axis, low);
        e.mem.set_f32(b + 16 + 4 * axis, high);
    }
}
fn corrupt(e: &mut Engine, stream: u32, buffer: u32, op: u32) {
    let error_line = 0x12du32;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(0x010d_5100)
        )
    );
    let reporter: u32 = e.global(0x0126_8360);
    let wanted_break = e
        .vcall(
            reporter,
            0xc,
            &args![3u32, 0x1298_feddu32, buffer, 0x010e_cd88u32, error_line],
        )
        .u32();
    if wanted_break != 0 {
        panic!("the exe's INT3 trap (the error reporter asked for a break), command {op:#x}");
    }
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
// Typed from 00e5d070
pub fn query_planes(e: &mut Engine, object: Ptr, source: Ptr, third: u32, fourth: u32) {
    Region {
        planes: true,
        split: false,
    }
    .setup(e, object, source, third, fourth)
}
// Typed from 00e5d360
pub fn split_planes(e: &mut Engine, object: Ptr, source: Ptr, third: u32, fourth: u32) {
    Region {
        planes: true,
        split: true,
    }
    .setup(e, object, source, third, fourth)
}
// Typed from 00e5d650
pub fn query_sphere(e: &mut Engine, object: Ptr, source: Ptr, third: u32, fourth: u32) {
    Region {
        planes: false,
        split: false,
    }
    .setup(e, object, source, third, fourth)
}
// Typed from 00e5d710
pub fn split_sphere(e: &mut Engine, object: Ptr, source: Ptr, third: u32, fourth: u32) {
    Region {
        planes: false,
        split: true,
    }
    .setup(e, object, source, third, fourth)
}
// Typed from 00e5d7d0
pub fn walk_planes(e: &mut Engine, machine: Ptr, state: Ptr, code: Ptr, bounds: Ptr) {
    Region {
        planes: true,
        split: false,
    }
    .run(e, machine.addr(), state.addr(), code.addr(), bounds.addr())
}
// Typed from 00e5e430
pub fn partition_planes(e: &mut Engine, machine: Ptr, state: Ptr, code: Ptr, bounds: Ptr) {
    Region {
        planes: true,
        split: true,
    }
    .run(e, machine.addr(), state.addr(), code.addr(), bounds.addr())
}
// Typed from 00e5f070
pub fn walk_sphere(e: &mut Engine, machine: Ptr, state: Ptr, code: Ptr, bounds: Ptr) {
    Region {
        planes: false,
        split: false,
    }
    .run(e, machine.addr(), state.addr(), code.addr(), bounds.addr())
}
// Typed from 00e5fb50
pub fn partition_sphere(e: &mut Engine, machine: Ptr, state: Ptr, code: Ptr, bounds: Ptr) {
    Region {
        planes: false,
        split: true,
    }
    .run(e, machine.addr(), state.addr(), code.addr(), bounds.addr())
}
