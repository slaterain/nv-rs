use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
fn turn_bone_body(e: &mut Engine, this: u32, entry: u32, target: Ptr, turn: u32, axis: u32) -> f32 {
    let current_at = entry.wrapping_add(0x120);
    e.call(0x00c7_4ac0, &args![turn, target, current_at]);
    let mut angle = store_float(f64::from(typed_call!(
        FAMILY,
        0x00c7_4c20,
        crate::havok::maths::quaternion_angle(e, Ptr::new(turn))
    )));
    let limit_at = if e.mem.u8(this + 0xb2) == 0 {
        ANGLE_LIMIT_SOFT
    } else {
        ANGLE_LIMIT_HARD
    };
    let limit_degrees = store_float(x87_load32(e.mem.u32(limit_at)));
    let radians: f64 = e.global(DEGREES_TO_RADIANS);
    let limit = rounded(x87_load32(limit_degrees) * radians);
    if x87_load32(angle) > limit {
        angle = store_float(limit);
        typed_call!(
            FAMILY,
            0x00c7_4c90,
            crate::havok::keyframe::quaternion_axis(e, Ptr::new(turn), Ptr::new(axis))
        );
        let normalised = refined_normal(e, load4(e, axis));
        store4(e, axis, normalised);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(turn),
                Ptr::new(axis),
                f32::from_bits(angle)
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(axis),
            Ptr::new(turn),
            Ptr::new(current_at)
        )
    );
    typed_call!(
        FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, Ptr::new(axis))
    );
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let object = e.mem.u32(entry.wrapping_add(0xf0));
    let transform = typed_call!(
        FAMILY,
        0x00cd_a8e0,
        crate::havok::object_ops::hkapose::hka_pose_access_bone_local_space(
            e,
            Ptr::new(object),
            bone as i32
        )
    );
    let result = load4(e, axis);
    store4(e, transform + 0x10, result);
    store4(e, current_at, result);
    f32::from_bits(angle)
}
const ANGLE_LIMIT_HARD: u32 = 0x0126_7d30;
const ANGLE_LIMIT_SOFT: u32 = 0x0126_7d24;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
type Lanes = [f32; 4];
fn refined_normal(e: &Engine, vector: Lanes) -> Lanes {
    let sum = dot_xyz(mulps(vector, vector));
    let fill = e.mem.f32(VECTOR_FILL);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    mulps([scale; 4], vector)
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
const VECTOR_FILL: u32 = 0x0101_1d78;
fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
// Typed from 00c755e0
pub fn a_target_close_to_the_current_quaternion_changes_nothing(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    target: Ptr,
) -> f32 {
    let this = this.addr();
    let entry = this.wrapping_add(index.wrapping_mul(5) << 4);
    let current_at = entry.wrapping_add(0x120);
    let difference = subps(load4(e, target.addr()), load4(e, current_at));
    let absolute = andps(difference, load4(e, QUATERNION_ABS_MASK));
    let tolerance = e.mem.f32(QUATERNION_TOLERANCE);
    if (0..3).all(|lane| absolute[lane] <= tolerance) {
        return 0.0;
    }
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x44`, three pushes): 0x50 bytes from a
    // 16-byte boundary; the turn at +0x30 (00c75650) and the axis / result at +0x20 (00c7569c).
    e.with_stack(0x60, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        turn_bone_body(e, this, entry, target, frame + 0x30, frame + 0x20)
    })
}

// Typed from 00c76010
pub fn small_stdcall_helpers_store_and_allocate(e: &mut Engine, _this: u32, item: Ptr) {
    e.mem.set_u16(item.addr() + 8, 0);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, item]);
}

// Typed from 00c7a600
pub fn bs_simple_array_bone_transf_reallocate(
    e: &mut Engine,
    _this: Ptr,
    block: u32,
    count: u32,
) -> u32 {
    e.call(
        0x00aa_4150,
        &args![MEMORY_MANAGER, block, count.wrapping_mul(0x38)],
    )
    .u32()
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
