use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use std::cmp::Ordering;
const FRAME: u32 = 0x394;
const PROFILE_BEGIN: u32 = 0x010c_f22c;
#[derive(Clone, Copy)]
struct Process {
    this: u32,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    frame: u32,
}
const fn esp(offset: u32) -> u32 {
    offset - 0xc
}

const BLOCK_B: u32 = esp(0x20);
fn process_collision_body(e: &mut Engine, p: Process) {
    let f = p.frame;
    let stored = f64::from(e.mem.f32(p.this + 0x18));
    let query = f64::from(e.mem.f32(p.input + 0x50));
    if stored != query {
        let params = e.mem.u32(p.input + 0x60);
        if e.mem.u32(params + 0x10) == 0 {
            p.copy_quiet(e, p.input + 0x54, p.this + 0x18);
            p.without_time_of_impact(e);
            return;
        }
        advance_to_query_time(e, p);
    }
    p.copy_quiet(e, p.input + 0x54, p.this + 0x18);
    let motion_a = e.mem.u32(p.body_a + 8);
    let motion_b = e.mem.u32(p.body_b + 8);
    let step = x87_quiet(e.mem.f32(p.input + 0x58));
    let scale_a = crate::native::to_float(f64::from(e.mem.f32(motion_a + 0x5c)) * f64::from(step));
    let scale_b = crate::native::to_float(f64::from(step) * f64::from(e.mem.f32(motion_b + 0x5c)));
    let drift_b = zip_with(
        load_vec(e, motion_b + 0x50),
        load_vec(e, motion_b + 0x40),
        |a, b| a - b,
    );
    let drift_a = zip_with(
        load_vec(e, motion_a + 0x40),
        load_vec(e, motion_a + 0x50),
        |a, b| a - b,
    );
    let term_b = (f64::from(e.mem.f32(motion_b + 0x9c)) * f64::from(scale_b))
        * f64::from(e.mem.f32(motion_b + 0xa0));
    let term_a = (f64::from(e.mem.f32(motion_a + 0x9c)) * f64::from(scale_a))
        * f64::from(e.mem.f32(motion_a + 0xa0));
    let mut velocity: Vec4 =
        std::array::from_fn(|lane| scale_b * drift_b[lane] + drift_a[lane] * scale_a);
    store_vec(e, f + VELOCITY, velocity);
    let angular = crate::native::to_float(term_b + term_a);
    e.mem.set_f32(f + VELOCITY + 0xc, angular);
    velocity = load_vec(e, f + VELOCITY);
    let axis = load_vec(e, p.this + 0x20);
    let projected = sum3(zip_with(velocity, axis, |a, b| a * b));
    let distance = e.mem.f32(p.this + 0x2c);
    let clamp =
        crate::native::to_float((f64::from(distance) - f64::from(projected)) - f64::from(angular));
    let clamp64 = f64::from(clamp);
    let params = e.mem.u32(p.input + 0x60);
    let half: f64 = e.global(HALF_F64);
    if f64::from(e.mem.f32(params)) < clamp64
        && f64::from(e.mem.f32(p.this + 0x1c)) * half < clamp64
    {
        e.mem.set_f32(p.this + 0x2c, clamp);
        if e.mem.u8(p.this + 0x32) != 0 {
            let owner = e.mem.u32(p.this + 8);
            let word = e.mem.u32(p.output + 4);
            typed_call!(
                FAMILY,
                0x00da_d640,
                crate::havok::manifold_ops::hkpgskmanifoldutil::hkgsk_manifold_cleanup(
                    e,
                    Ptr::new(p.this + 0x30),
                    Ptr::new(owner),
                    word
                )
            );
        }
        return;
    }
    if e.mem.u32(params + 0x10) != 0 {
        let owner = e.mem.u32(p.this + 8);
        e.mem.set_f32(f + TOI_CLAMP, clamp);
        let held = x87_quiet(e.mem.f32(p.this + 0x2c));
        e.mem.set_u32(f + TOI_INPUT + 0x10, owner);
        e.mem.set_u32(f + TOI_INPUT + 8, 0);
        e.mem.set_u32(f + TOI_INPUT, p.body_a);
        e.mem.set_u32(f + TOI_INPUT + 4, p.body_b);
        e.mem.set_u32(f + TOI_INPUT + 0xc, p.input);
        store_vec(e, f + TOI_VELOCITY, velocity);
        let growth = f64::from(e.mem.f32(p.this + 0x1c));
        let low = crate::native::to_float(f64::from(e.mem.f32(params + 0x18)) * growth);
        let high = crate::native::to_float(
            (f64::from(e.mem.f32(params + 0x1c)) * growth) + f64::from(held),
        );
        let first = if high > low { low } else { high };
        let reached = matches!(
            f64::from(first).partial_cmp(&clamp64),
            Some(Ordering::Less | Ordering::Equal)
        );
        if !reached {
            let low = crate::native::to_float(f64::from(e.mem.f32(params + 0x28)) * growth);
            let high = crate::native::to_float(
                f64::from(held) + (f64::from(e.mem.f32(params + 0x2c)) * growth),
            );
            let second = if high > low { low } else { high };
            let growth_bits = x87_quiet_bits(e.mem.u32(p.this + 0x1c));
            e.call(
                COLLIDE_CALC_TOI,
                &args![
                    f + TOI_INPUT,
                    growth_bits,
                    first,
                    second,
                    p.this + 0xc,
                    p.this + 0x20,
                    p.output
                ],
            );
            p.without_time_of_impact(e);
            return;
        }
    }
    if f64::from(e.mem.f32(params + 0xc)) < clamp64 {
        e.mem.set_f32(p.this + 0x2c, clamp);
        contact_points(e, p);
        return;
    }
    p.without_time_of_impact(e);
}
const COLLIDE_CALC_TOI: u32 = 0x00db_60c0;
const HALF_F64: u32 = 0x0101_1588;
const TOI_CLAMP: u32 = esp(0xc0);
const TOI_INPUT: u32 = esp(0x60);
const TOI_VELOCITY: u32 = esp(0xd0);
const VELOCITY: u32 = esp(0x40);
fn advance_to_query_time(e: &mut Engine, p: Process) {
    let f = p.frame;
    let shape_a = e.mem.u32(p.body_a);
    let shape_b = e.mem.u32(p.body_b);
    e.mem.set_u32(f + BLOCK_A + 8, f + LERP_A);
    e.mem.set_u32(f + BLOCK_A + 4, e.mem.u32(p.body_a + 4));
    e.mem.set_u32(f + BLOCK_A, shape_a);
    e.mem.set_u32(f + BLOCK_B + 8, f + LERP_B);
    e.mem.set_u32(f + BLOCK_B, shape_b);
    e.mem.set_u32(f + BLOCK_B + 0xc, p.body_b);
    e.mem.set_u32(f + BLOCK_A + 0xc, p.body_a);
    e.mem.set_u32(f + BLOCK_B + 4, e.mem.u32(p.body_b + 4));
    let time = x87_quiet_bits(e.mem.u32(p.input + 0x50));
    let motion_a = e.mem.u32(p.body_a + 8);
    typed_call!(
        FAMILY,
        0x00cf_1510,
        crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(
            e,
            Ptr::new(motion_a + 0x40),
            f32::from_bits(time),
            Ptr::new(f + LERP_A)
        )
    );
    let time = x87_quiet_bits(e.mem.u32(p.input + 0x50));
    let motion_b = e.mem.u32(p.body_b + 8);
    typed_call!(
        FAMILY,
        0x00cf_1510,
        crate::havok::link_ops::hkswepttransformutil::hk_swept_transform_util_lerp2(
            e,
            Ptr::new(motion_b + 0x40),
            f32::from_bits(time),
            Ptr::new(f + LERP_B)
        )
    );
    let counts = u32::from(e.mem.u8(p.this + 0x16));
    e.mem.set_u32(f + WORK, u32::from(e.mem.u8(p.this + 0x14)));
    e.mem
        .set_u32(f + WORK + 4, u32::from(e.mem.u8(p.this + 0x15)));
    e.mem.set_u32(f + WORK + 8, counts & 0xf);
    e.mem.set_u32(f + WORK + 0xc, counts >> 4);
    e.mem.set_u32(f + WORK + 0x10, 0);
    e.mem.set_u32(f + WORK + 0x14, 0);
    let count_a = e.mem.u32(f + WORK);
    e.vcall(shape_a, 0x3c, &args![p.this + 0xc, count_a, f + POINTS_A]);
    let count_b = e.mem.u32(f + WORK + 4);
    let count_a = e.mem.u32(f + WORK);
    e.vcall(
        shape_b,
        0x3c,
        &args![p.this + 0xc + 2 * count_a, count_b, f + POINTS_B],
    );
    let params = e.mem.u32(p.input + 0x60);
    let tolerance = x87_quiet_bits(e.mem.u32(params));
    typed_call!(
        FAMILY,
        0x00da_c020,
        crate::havok::link_ops::hkpgskbaseagent::hkp_gsk_base_agent_calc_separating_normal(
            e,
            Ptr::new(f + BLOCK_A),
            Ptr::new(f + BLOCK_B),
            tolerance,
            Ptr::new(f + WORK),
            Ptr::new(p.this + 0x20)
        )
    );
    if e.mem.u32(f + WORK + 0x14) != 0 {
        typed_call!(
            FAMILY,
            0x00da_9790,
            crate::havok::gsk::export_cache(e, Ptr::new(f + WORK), Ptr::new(p.this + 0xc))
        );
    }
}
fn contact_points(e: &mut Engine, p: Process) {
    let f = p.frame;
    let shape_a = e.mem.u32(p.body_a);
    let shape_b = e.mem.u32(p.body_b);
    let tolerance = x87_quiet(e.mem.f32(p.input + 8));
    let radius_a = x87_quiet(e.mem.f32(shape_a + 0x10));
    let radius_b = x87_quiet(e.mem.f32(shape_b + 0x10));
    let contacts = p.this + 0x30;
    let count = e.mem.u8(contacts + 2);
    let separation = load_bits(e, p.this + 0x20);
    store_bits(e, f + esp(0x1e0), separation);

    e.mem.set_f32(f + esp(0x1f0), radius_a);
    e.mem.set_f32(f + esp(0x1f4), radius_b);
    e.mem.set_f32(f + esp(0x1f8), tolerance);
    let sum =
        crate::native::to_float((f64::from(radius_a) + f64::from(tolerance)) + f64::from(radius_b));
    e.mem.set_f32(
        f + esp(0x1fc),
        crate::native::to_float(f64::from(sum) * f64::from(sum)),
    );
    let work = f + WORK;
    if count != 0 {
        let after_points = contacts + u32::from(count) * 8 + 4;
        let count_a = e.mem.u8(contacts);
        e.vcall(
            shape_a,
            0x3c,
            &args![after_points, u32::from(count_a), work],
        );
        let matrix_a = e.mem.u32(p.body_a + 8);
        let rows = copy_rows(
            e,
            matrix_a,
            [f + esp(0x30), f + esp(0x20), f + esp(0x50), f + esp(0x40)],
        );
        let count_a = e.mem.u8(contacts);
        transform_points(e, work, count_a, &rows);
        let count_b = e.mem.u8(contacts + 1);
        let second_work = work + (u32::from(count_a) << 4);
        e.vcall(
            shape_b,
            0x3c,
            &args![
                after_points + 2 * u32::from(count_a),
                u32::from(count_b),
                second_work
            ],
        );
        let matrix_b = e.mem.u32(p.body_b + 8);
        let rows = copy_rows(
            e,
            matrix_b,
            [f + esp(0x40), f + esp(0x50), f + esp(0x30), f + esp(0x20)],
        );
        let count_b = e.mem.u8(contacts + 1);
        transform_points(e, second_work, count_b, &rows);
    }
    let owner = e.mem.u32(p.this + 8);
    typed_call!(FAMILY,0x00da_e3a0, crate::havok::dispatch_ops::support_98_a_segment_entry_that_passes_writes_its_output_record::a_segment_entry_that_passes_writes_its_output_record(e, contacts, work, 0u32, p.output, owner));
}
const BLOCK_A: u32 = esp(0x30);
const LERP_A: u32 = esp(0x260);
const LERP_B: u32 = esp(0x60);
const POINTS_A: u32 = esp(0x100);
const POINTS_B: u32 = esp(0x1c0);
const WORK: u32 = esp(0xe0);
fn copy_rows(e: &mut Engine, matrix: u32, to: [u32; 4]) -> [Vec4; 4] {
    for (row, address) in to.iter().enumerate() {
        let bits = load_bits(
            e,
            matrix + 16 * u32::try_from(row).expect("index fits in a game word"),
        );
        store_bits(e, *address, bits);
    }
    to.map(|address| load_vec(e, address))
}
fn transform_points(e: &mut Engine, base: u32, count: u8, rows: &[Vec4; 4]) {
    let mut index = i32::from(count) - 1;
    let mut address = base.wrapping_add((index as u32) << 4);
    loop {
        let v = load_vec(e, address);
        let point: Vec4 = std::array::from_fn(|lane| {
            (v[1] * rows[1][lane] + v[0] * rows[0][lane]) + (v[2] * rows[2][lane] + rows[3][lane])
        });
        store_vec(e, address, point);
        index -= 1;
        address = address.wrapping_sub(0x10);
        if index < 0 {
            break;
        }
    }
}
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d42020
pub fn pred_gskf_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, PROFILE_BEGIN);
    e.with_stack(FRAME, |e, frame| {
        let p = Process {
            this: this.addr(),
            body_a: body_a.addr(),
            body_b: body_b.addr(),
            input: input.addr(),
            output: output.addr(),
            frame: frame.addr(),
        };
        process_collision_body(e, p);
    });
    profile_record(e, PROFILE_END);
}
impl Process {
    fn without_time_of_impact(self, e: &mut Engine) {
        typed_call!(
            FAMILY,
            0x00da_ccd0,
            crate::havok::scene_ops::hkpgskfagent::hkp_gskf_agent_process_collision_no_tim(
                e,
                Ptr::new(self.this),
                self.body_a,
                self.body_b,
                self.input,
                self.output
            )
        );
    }
    fn copy_quiet(self, e: &mut Engine, from: u32, to: u32) {
        let bits = x87_quiet_bits(e.mem.u32(from));
        e.mem.set_u32(to, bits);
    }
}
