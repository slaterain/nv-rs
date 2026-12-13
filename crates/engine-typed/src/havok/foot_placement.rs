use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vector = [f32; 4];
fn read(e: &Engine, p: u32) -> Vector {
    [0, 4, 8, 12].map(|i| e.mem.f32(p + i))
}
fn write(e: &mut Engine, p: u32, v: Vector) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem
            .set_f32(p + 4 * u32::try_from(i).expect("bounded index"), x);
    }
}
fn dot(a: Vector, b: Vector) -> f32 {
    a[2] * b[2] + (a[1] * b[1] + a[0] * b[0])
}
fn rotate(q: Vector, v: Vector) -> Vector {
    let d = dot(q, v);
    let w = q[3] * q[3] - 0.5;
    [0, 1, 2, 3].map(|i| {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let cross = if i == 3 {
            0.
        } else {
            q[j] * v[k] - q[k] * v[j]
        };
        2. * (w * v[i] + (q[i] * d + q[3] * cross))
    })
}
fn transform(e: &Engine, p: u32, v: Vector) -> Vector {
    let scale = read(e, p + 32);
    let t = read(e, p);
    let r = rotate(read(e, p + 16), [0, 1, 2, 3].map(|i| scale[i] * v[i]));
    [0, 1, 2, 3].map(|i| r[i] + t[i])
}
// Typed from 00cd8d90
pub fn place(e: &mut Engine, this: Ptr, input: Ptr, out: Ptr, pose: Ptr) {
    let t = this.addr();
    let p = input.addr();
    let result = out.addr();
    let model = pose.addr();
    e.with_stack(0x280, |e, block| {
        let f = block.addr() + 64;
        let bone = u32::from(e.mem.u16(t + 24));
        let flags = e.mem.u32(model + 28) + 4 * bone;
        if e.mem.u8(flags) & 2 != 0 {
            typed_call!(FAMILY, 0x00cd_a180, crate::havok::object_ops::hkapose::hka_pose_calculate_bone_model_space(e, Ptr::new(model), bone as i32));
        }
        let joint = e.mem.u32(model + 16) + 48 * bone;
        let ankle = read(e, joint);
        let point = transform(e, p + 48, ankle);
        let direction = read(e, t + 64);
        let up = read(e, t + 80);
        let reference = dot(read(e, p), up);
        let height = dot(point, direction);
        let planted = e.mem.u8(p + 96) != 0;
        write(e, f + 48, point);
        let toe = transform(e, joint, read(e, t + 48));
        write(e, f + 32, transform(e, p + 48, toe));
        let hit = planted
            && typed_call!(
                FAMILY,
                0x00cd_8a50,
                crate::havok::dispatch_ops::support_90_single_cast_places_the_position::single_cast_places_the_position(e, Ptr::new(t), Ptr::new(p), Ptr::new(f + 48), Ptr::new(f + 32), Ptr::new(f + 64), Ptr::new(f + 96))
            );
        e.mem.set_u8(result + 4, u8::from(hit));
        let ground = if hit {
            let h = dot(read(e, f + 64), direction);
            write(e, t + 160, read(e, f + 96));
            e.mem.set_f32(result, h - (e.mem.f32(t + 96) + dot(read(e, p + 48), direction)));
            h
        } else {
            e.mem.set_u8(t + 180, 0);
            e.mem.set_f32(result, 0.);
            height + e.mem.f32(t + 176) - reference
        };
        let previous = e.mem.f32(t + 144);
        let target = if hit { 1. } else { 0. };
        let blend = previous + (target - previous) * e.mem.f32(p + 104);
        e.mem.set_f32(t + 144, blend);
        if blend > e.mem.f32(0x0101_3ea4) {
            let solver = f + 320;
            typed_call!(FAMILY, 0x00c7_4ed0, crate::havok::dispatch_ops::bhkragdollcontroller::fills_the_record_with_defaults(e, Ptr::new(solver)));
            for off in [0, 2, 4] {
                e.mem.set_u16(solver + off, e.mem.u16(t + 20 + off));
            }
            write(e, solver + 16, read(e, t + 32));
            e.mem.set_f32(solver + 32, e.mem.f32(t + 116));
            e.mem.set_f32(solver + 36, e.mem.f32(t + 120));
            for off in [40, 44, 48] {
                e.mem.set_f32(solver + off, blend);
            }
            let shift = (ground + reference - height).clamp(e.mem.f32(t + 112), e.mem.f32(t + 108));
            write(e, solver + 64, [0, 1, 2, 3].map(|i| ankle[i] + shift * up[i]));
            typed_call!(FAMILY, 0x00cd_bae0, crate::havok::joint_chain_ops::hkatwojointsiksolver::hka_two_joints_ik_solver_solve(e, f + 26, solver, model));
            let mut inv = read(e, p + 64);
            inv[..3].iter_mut().for_each(|x| *x = -*x);
            write(e, f + 304, up);
            write(e, f + 144, rotate(inv, read(e, t + 160)));
            typed_call!(
                FAMILY,
                0x00cd_9d10,
                crate::havok::link_ops::support_90_quaternion_identity_and_half_turn::quaternion_identity_and_half_turn(e, Ptr::new(f + 288), Ptr::new(f + 304), Ptr::new(f + 144))
            );
            typed_call!(FAMILY, 0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(f + 144), Ptr::new(f + 288), Ptr::new(p + 16)));
            let current = read(e, joint + 16);
            let desired = read(e, f + 144);
            let sign = if dot(current, desired) + current[3] * desired[3] < 0. { -1. } else { 1. };
            write(e, f + 64, [0, 1, 2, 3].map(|i| current[i] * (1. - blend) + sign * desired[i] * blend));
            typed_call!(FAMILY, 0x0056_11c0, crate::havok::maths::normalize(e, Ptr::new(f + 64)));
            let track = typed_call!(FAMILY, 0x00cd_ad80, crate::havok::object_ops::hkapose::accessing_a_bone_model_transform_marks_its_children_or_descendants(e, Ptr::new(model), bone as i32, 1u32));
            write(e, track + 16, read(e, f + 64));
        } else {
            e.mem.set_f32(result, 0.);
        }
        e.mem.set_f32(t + 148, ground);
    });
}
