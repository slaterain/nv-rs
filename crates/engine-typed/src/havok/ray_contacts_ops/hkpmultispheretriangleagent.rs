use engine_core::prelude::*;
const CACHE: u32 = 0x0c;
const FRAME_SIZE: u32 = 0x1c0;
const IDS: u32 = 0x1c;
const MANAGER: u32 = 0x08;
const MANAGER_ADD_POINT: u32 = 0x0c;
const MANAGER_REMOVE_POINT: u32 = 0x14;
const NO_ID: u16 = 0xffff;
const POINT_SIZE: u32 = 0x30;
const PROCESS_COLLISION_LABEL: u32 = 0x010c_eec0;
const RECORD_ID: u32 = 0x20;
const SPHERE_RADIUS: u32 = 0x2c;
const TRIANGLE_RADIUS: u32 = 0x10;
fn closest_point(e: &mut Engine, frame: u32, index: u32, cache: u32) -> f32 {
    let result = frame + FRAME_RESULT;
    e.call(
        CLOSEST_POINT_TRIANGLE,
        &args![
            frame + FRAME_SPHERES + 16 * index,
            frame + FRAME_VERTICES,
            cache,
            result,
            0u32
        ],
    );
    e.mem.f32(result + RESULT_DISTANCE)
}
fn transform_into(e: &mut Engine, frame: u32, body_a: u32, body_b: u32) -> i32 {
    let multi = e.mem.u32(body_a);
    let triangle = e.mem.u32(body_b);
    let transform_b = e.mem.u32(body_b + 8);
    let matrix = load_matrix(e, transform_b);
    for vertex in (0..3).rev() {
        let at = triangle + TRIANGLE_VERTICES + 16 * vertex;
        let v = load_vec(e, at);
        store_vec(
            e,
            frame + FRAME_VERTICES + 16 * vertex,
            transform_point(&matrix, v),
        );
    }
    let transform_a = e.mem.u32(body_a + 8);
    let matrix = load_matrix(e, transform_a);
    let count = e.mem.i32(multi + SPHERE_COUNT);
    let mut index = count - 1;
    loop {
        let offset = (index as u32).wrapping_mul(16);
        let v = load_vec(e, (multi + SPHERES).wrapping_add(offset));
        let centre = transform_point(&matrix, v);
        store_vec(e, (frame + FRAME_SPHERES).wrapping_add(offset), centre);
        index -= 1;
        if index < 0 {
            break;
        }
    }
    count
}
fn write_record(
    e: &mut Engine,
    frame: u32,
    index: u32,
    record: u32,
    scale: f32,
    distance_minus_radii: f32,
) {
    let direction = load_vec(e, frame + FRAME_RESULT);
    let centre = load_vec(e, frame + FRAME_SPHERES + 16 * index);
    store_vec(
        e,
        record,
        std::array::from_fn(|lane| scale * direction[lane] + centre[lane]),
    );
    store_vec(e, record + RECORD_NORMAL, direction);
    e.mem
        .set_f32(record + RECORD_DISTANCE, distance_minus_radii);
}
fn rounded_difference(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(a) - f64::from(b)))
}
fn rounded_sum(a: f32, b: f32) -> f32 {
    crate::native::to_float(rounded(f64::from(a) + f64::from(b)))
}
const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
const FRAME_RESULT: u32 = 0x130;
const FRAME_SPHERES: u32 = 0x30;
const FRAME_VERTICES: u32 = 0x00;
const RECORD_DISTANCE: u32 = 0x1c;
const RECORD_NORMAL: u32 = 0x10;
const RESULT_DISTANCE: u32 = 0x10;
const SPHERES: u32 = 0x20;
const SPHERE_COUNT: u32 = 0x10;
const TRIANGLE_VERTICES: u32 = 0x20;
fn load_matrix(e: &Engine, at: u32) -> Matrix {
    std::array::from_fn(|column| {
        load_vec(
            e,
            at + 16 * u32::try_from(column).expect("index fits in a game word"),
        )
    })
}
fn transform_point(matrix: &Matrix, v: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        (v[0] * matrix[0][lane] + v[1] * matrix[1][lane])
            + (v[2] * matrix[2][lane] + matrix[3][lane])
    })
}
type Matrix = [Vec4; 4];
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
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
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d38b00
pub fn hkp_multi_sphere_triangle_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    profile_record(e, PROCESS_COLLISION_LABEL);
    let me = this.addr();
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let count = transform_into(e, frame, body_a, body_b);
        let multi = e.mem.u32(body_a);
        let triangle = e.mem.u32(body_b);
        for index in 0..count.max(0) as u32 {
            let slot = me + IDS + 2 * (count as u32 - 1 - index);
            let sum = rounded_sum(
                e.mem.f32(multi + SPHERE_RADIUS + 16 * index),
                e.mem.f32(triangle + TRIANGLE_RADIUS),
            );
            let distance = closest_point(e, frame, index, me + CACHE);
            let threshold = rounded_sum(sum, e.mem.f32(input + 8));
            let manager = e.mem.u32(me + MANAGER);
            if distance < threshold {
                let scale = rounded_difference(e.mem.f32(triangle + TRIANGLE_RADIUS), distance);
                let record = e.mem.u32(output);
                write_record(
                    e,
                    frame,
                    index,
                    record,
                    scale,
                    rounded_difference(distance, sum),
                );
                if e.mem.u16(slot) == NO_ID {
                    let id = e
                        .vcall(
                            manager,
                            MANAGER_ADD_POINT,
                            &args![body_a, body_b, input, output, 0u32, record],
                        )
                        .eax;
                    let id = u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]);
                    e.mem.set_u16(slot, id);
                    if id == NO_ID {
                        continue;
                    }
                }
                let write_pointer = e.mem.u32(output);
                e.mem.set_u32(output, write_pointer + POINT_SIZE);
                e.mem
                    .set_u32(record + RECORD_ID, u32::from(e.mem.u16(slot)));
            } else {
                let id = e.mem.u16(slot);
                if id != NO_ID {
                    let extra = e.mem.u32(output + 4);
                    e.vcall(manager, MANAGER_REMOVE_POINT, &args![u32::from(id), extra]);
                    e.mem.set_u16(slot, NO_ID);
                }
            }
        }
    });
    profile_record(e, PROFILE_END);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
