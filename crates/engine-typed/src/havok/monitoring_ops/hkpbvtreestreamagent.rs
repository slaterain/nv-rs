use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENT_1N_PROCESS: u32 = 0x00da_4aa0;
const GROWTH_FACTOR: u32 = 0x0102_31a8;
const HALF_F64: u32 = 0x0101_1588;
const LABEL_LT_BV_TREE3: u32 = 0x010c_e7ec;
const LABEL_ST_NARROW: u32 = 0x010c_e7d4;
const LABEL_ST_QUERY_TREE: u32 = 0x010c_e7e0;
const SWEEP_FACTOR: u32 = 0x0104_a494;
fn hit_storage_ready(e: &mut Engine, agent: u32, array: u32) -> bool {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let hits = e.mem.i32(array + 4);
    let wanted = (hits / 4)
        .wrapping_sub(e.mem.i32(agent + 0x34))
        .wrapping_add(1)
        << 9;
    if !e.vcall(allocator, 0x24, &args![wanted]).bool() {
        return false;
    }
    let hits = e.mem.i32(array + 4);
    if hits > 1 {
        let data = e.mem.u32(array);
        e.call(QUICK_SORT, &args![data, 0i32, hits - 1, 0u32]);
    }
    true
}
const QUICK_SORT: u32 = 0x00d2_da70;
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn rows_times(v: Vec4, r0: Vec4, r1: Vec4, r2: Vec4) -> Vec4 {
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shufps(movhlps(column_x, low), r2, 0xd4);
    let column_z = shufps(high, r2, 0xe4);
    let part_y = mul(splat(v, 1), column_y);
    let part_x = mul(splat(v, 0), column_x);
    let part_z = mul(column_z, splat(v, 2));
    add_lanes(add_lanes(part_y, part_x), part_z)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_END: u32 = 0x0107_6f38;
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
fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}
fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}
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
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
// Typed from 00d2df90
pub fn hkp_bv_tree_stream_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_start_record(e, LABEL_LT_BV_TREE3, LABEL_ST_QUERY_TREE);
    let agent = this.addr();
    let input_address = input.addr();
    let state_a = e.mem.u32(body_a.addr() + 8);
    let state_b = e.mem.u32(body_b.addr() + 8);
    let shape_a = e.mem.u32(body_a.addr());
    let shape_b = e.mem.u32(body_b.addr());
    let half: f64 = e.global(HALF_F64);
    // The exe's frame: the box at +0x20 (minimum) and +0x30 (maximum), the displacement in
    // B's frame at +0x40, the query block at +0x50, the relative transform at +0x70, the
    // displacement W at +0xC0, its inverse at +0xD0 and the stack array (data, size,
    // capacity) at +0x110 with its 0x80 entries at +0x11C.
    e.with_stack(0x320, |e, frame| {
        let frame = frame.addr();
        let bounds = frame + 0x20;
        let query = frame + 0x50;
        let transform = frame + 0x70;
        let inverse = frame + 0xd0;
        let array = frame + 0x110;
        e.mem.set_u32(query, body_a.addr());
        e.mem.set_u32(query + 4, body_b.addr());
        e.mem.set_u32(query + 8, 0);
        e.mem.set_u32(query + 0xc, input_address);
        e.mem.set_u32(query + 0x10, e.mem.u32(agent + 8));

        let time = x87_quiet(e.mem.f32(input_address + 0x58));
        let a_scale = crate::native::to_float(
            f64::from(x87_quiet(e.mem.f32(state_a + 0x5c))) * f64::from(time),
        );
        let b_scale =
            crate::native::to_float(f64::from(time) * f64::from(e.mem.f32(state_b + 0x5c)));
        let a_offset = sub(load_vec(e, state_a + 0x40), load_vec(e, state_a + 0x50));
        let b_offset = sub(load_vec(e, state_b + 0x50), load_vec(e, state_b + 0x40));
        let mut moved = add_lanes(mul(b_offset, [b_scale; 4]), mul(a_offset, [a_scale; 4]));
        moved[3] = crate::native::to_float(
            f64::from(x87_quiet(e.mem.f32(state_b + 0x9c)))
                * f64::from(b_scale)
                * f64::from(e.mem.f32(state_b + 0xa0))
                + f64::from(x87_quiet(e.mem.f32(state_a + 0x9c)))
                    * f64::from(a_scale)
                    * f64::from(e.mem.f32(state_a + 0xa0)),
        );
        store_vec(e, frame + 0xc0, moved);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(state_a),
                Ptr::new(state_b)
            )
        );
        e.mem.set_u32(array, frame + 0x11c);
        e.mem.set_u32(array + 8, 0x8000_0080);
        e.mem.set_u32(array + 0xc, 0xffff_ffff);
        e.mem.set_u32(array + 4, 1);
        typed_call!(
            FAMILY,
            0x00cb_21e0,
            crate::havok::maths::set_inverse(e, Ptr::new(inverse), Ptr::new(transform))
        );

        let rows = [
            load_vec(e, state_b),
            load_vec(e, state_b + 0x10),
            load_vec(e, state_b + 0x20),
        ];
        let carried = rows_times(moved, rows[0], rows[1], rows[2]);
        store_vec(e, frame + 0x40, carried);
        let sweeping = e.mem.u32(e.mem.u32(input_address + 0x60) + 0x10) != 0;
        let (lower, upper, extents, motion) = if sweeping {
            let radius = x87_quiet(e.mem.f32(state_b + 0x9c));
            let mass = e.mem.f32(state_b + 0xa0);
            let own_term =
                crate::native::to_float(f64::from(radius) * f64::from(radius) * f64::from(mass));
            let other_radius = x87_quiet(e.mem.f32(state_a + 0x9c));
            let other_mass = e.mem.f32(state_a + 0xa0);
            let combined = crate::native::to_float(
                (f64::from(other_radius) + f64::from(radius)) * f64::from(other_mass),
            );
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let tolerance =
                crate::native::to_float((f64::from(combined) + f64::from(own_term)) + margin);
            e.vcall(shape_a, 0x1c, &args![inverse, tolerance, bounds]);
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            let growth = crate::native::to_float(
                (margin + f64::from(e.mem.f32(state_a + 0xa0))) + f64::from(own_term),
            );
            let difference = sub(load_vec(e, state_a + 0x50), load_vec(e, state_b + 0x30));
            let local = rows_times(difference, rows[0], rows[1], rows[2]);
            let box_lower = load_vec(e, bounds);
            let box_upper = load_vec(e, bounds + 0x10);
            let spread = [growth; 4];
            let widened_lower = zip_with(box_lower, sub(local, spread), maxps);
            let widened_upper = zip_with(box_upper, add_lanes(local, spread), minps);
            store_vec(e, bounds, widened_lower);
            store_vec(e, bounds + 0x10, widened_upper);
            let box_extents = sub(widened_upper, widened_lower);
            let radius_positive = 0.0 < f64::from(radius);
            let total = if radius_positive {
                let scale = crate::native::to_float(
                    f64::from(x87_quiet(e.mem.f32(state_b + 0x5c)))
                        * f64::from(e.mem.f32(input_address + 0x58)),
                );
                let offset = sub(local, load_vec(e, state_b + 0x80));
                let spin = mul(cross(offset, load_vec(e, state_b + 0x90)), [scale; 4]);
                add_lanes(spin, carried)
            } else {
                carried
            };
            let zero = [0.0; 4];
            let below = zip_with(zero, total, minps);
            let above = zip_with(zero, total, maxps);
            let lower = add_lanes(below, widened_lower);
            let upper = add_lanes(above, widened_upper);
            store_vec(e, bounds, lower);
            store_vec(e, bounds + 0x10, upper);
            (lower, upper, box_extents, total)
        } else {
            let margin = f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half;
            e.vcall(
                shape_a,
                0x1c,
                &args![inverse, crate::native::to_float(margin), bounds],
            );
            let lower = load_vec(e, bounds);
            let upper = load_vec(e, bounds + 0x10);
            (lower, upper, sub(upper, lower), carried)
        };

        let cached = agent + 0x10;
        let cached_lower = load_vec(e, cached);
        let cached_upper = load_vec(e, cached + 0x10);
        let inside = (0..3)
            .all(|lane| cached_lower[lane] <= lower[lane] && upper[lane] <= cached_upper[lane]);
        if !inside {
            let margin =
                crate::native::to_float(f64::from(x87_quiet(e.mem.f32(input_address + 8))) * half);
            let growth_factor = x87_quiet(e.global::<f32>(GROWTH_FACTOR));
            let sweep_factor = x87_quiet(e.global::<f32>(SWEEP_FACTOR));
            let margin_vector = [margin; 4];
            let lowered = sub(lower, margin_vector);
            let raised = add_lanes(margin_vector, upper);
            let zero = [0.0; 4];
            let forward = mul([sweep_factor; 4], zip_with(zero, motion, maxps));
            let grown = mul([growth_factor; 4], extents);
            let sign = load_bits(e, SIGN_MASK);
            let negated: Vec4 =
                std::array::from_fn(|lane| f32::from_bits(grown[lane].to_bits() ^ sign[lane]));
            let backward = mul([sweep_factor; 4], zip_with(zero, motion, minps));
            let new_lower = add_lanes(zip_with(forward, negated, maxps), lowered);
            let new_upper = add_lanes(zip_with(backward, grown, minps), raised);
            store_vec(e, bounds, new_lower);
            store_vec(e, bounds + 0x10, new_upper);
            store_vec(e, cached, new_lower);
            store_vec(e, cached + 0x10, new_upper);
            e.vcall(shape_b, 0x30, &args![bounds, array]);
        }
        profile_record(e, LABEL_ST_NARROW);
        if inside || hit_storage_ready(e, agent, array) {
            let source = e.vcall(shape_b, 0x10, &args![]).u32();
            let data = if inside { 0 } else { e.mem.u32(array) };
            e.call(
                AGENT_1N_PROCESS,
                &args![agent + 0x30, query, source, data, output],
            );
        } else {
            typed_call!(
                FAMILY,
                0x00d8_8040,
                crate::havok::sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(
                    e, 1u32
                )
            );
        }
        profile_record(e, LABEL_END);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(array + 8);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(array);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) * 4]);
        }
    });
}
