use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
#[derive(Clone, Copy)]
struct Calc {
    f: u32,
    t: u32,
    m: u32,
}
fn calc_manifold_frame(e: &mut Engine, c: Calc) {
    let Calc { f, t, .. } = c;
    typed_call!(
        FAMILY,
        0x00d4_0940,
        crate::havok::contact_ops::support_93_builds_the_packed_product::builds_the_packed_product(
            e,
            Ptr::new(t)
        )
    );
    let cell = e.mem.u32(t + 0x10);
    let records = e.mem.u32(cell);
    e.mem.set_u32(f + 0x10, records);
    check_entries(e, c);
    if !check_direction(e, c) {
        return;
    }
    if !separate(e, c) {
        return;
    }
    let result = find_closest(e, c);
    if result != 2 {
        return;
    }
    if !add_closest_point(e, c) {
        return;
    }
    add_neighbours(e, c);
}
fn add_closest_point(e: &mut Engine, c: Calc) -> bool {
    let Calc { f, t, m } = c;
    let kind_byte = e.mem.u8(f + 0x2c);
    let epsilon = e.global::<f64>(EPSILON);
    if kind_byte <= 6 {
        let point = if kind_byte <= 2 {
            transform_point(e, e.mem.u32(t + 0x18), load_vec(e, f + 0x70))
        } else {
            transform_point(e, e.mem.u32(t + 0x14), load_vec(e, f + 0x60))
        };
        if near_existing(e, epsilon, c, point, (f + 0x10, f + 0x24)) {
            return false;
        }
    }
    if e.mem.u8(m + 0x21) >= 8 {
        return false;
    }
    let id = add_point(e, c, f + 0x2c);
    e.mem.set_u32(f + 0x34, id);
    if (id as i32) < 0 {
        return true;
    }
    let cell = e.mem.u32(t + 0x10);
    let record = e.mem.u32(cell);
    let kind = e.mem.u32(f + 0x98);
    let mut negated = 0.0;
    if (kind as i32) <= 6 {
        let face_sign = f64::from(x87_quiet(e.mem.f32(f + 0x90)));
        let reversed_sign = -face_sign;
        e.mem
            .set_f32(f + 0x10, crate::native::to_float(reversed_sign));
        negated = e.mem.f32(f + 0x10);
    }
    let row_kind = u32::from(e.mem.u8(f + 0x2c));
    let word = u32::from(e.mem.u16(f + 0x2e));
    write_record(e, c, record, kind, row_kind, word, negated);
    let point = NewPoint {
        id,
        record,
        key: f + 0x2c,
        dot_slot: f + 0x10,
        update_word: true,
    };
    complete_point(e, c, point)
}
fn add_neighbours(e: &mut Engine, c: Calc) {
    let Calc { f, t, m } = c;
    let key = e.mem.u32(f + 0x2c);
    e.mem.set_u32(f + 0x3c, key);
    let count = u32::from(e.mem.u8(m + 0x21));
    if count < 1 {
        return;
    }
    let cell = e.mem.u32(t + 0x10);
    e.mem.set_u32(f + 0x38, count);
    let current = e.mem.u32(cell);
    let slots =
        divide_by_48(current.wrapping_sub(cell).wrapping_sub(0x10)).wrapping_sub(count as i32);
    let offset = (slots as u32).wrapping_mul(3) << 4;
    let normal = load_vec(e, cell.wrapping_add(offset).wrapping_add(0x20));
    let rotated_first = rows_times_columns(e, e.mem.u32(t + 0x14), normal);
    let rotated_second = rows_times_columns(e, e.mem.u32(t + 0x18), normal);
    let flipped = xorps(rotated_first, load_vec(e, SIGN_MASK));
    let abs = load_vec(e, ABS_MASK);
    store_vec(e, f + 0xb0, andps(flipped, abs));
    let first_x = f64::from(x87_quiet(e.mem.f32(f + 0xb0)));
    let first_y = f64::from(x87_quiet(e.mem.f32(f + 0xb4)));
    store_vec(e, f + 0x50, andps(rotated_second, abs));
    let result = compare(first_y, first_x);
    let (mut best_first, first_mask) = if result.c0 != result.c2 {
        (0, 0x10)
    } else {
        (1, 0x20)
    };
    e.mem.set_u32(f + 0x24, first_mask);
    let first_z = f64::from(x87_quiet(e.mem.f32(f + 0xb8)));
    e.mem.set_u32(f + 0x40, best_first);
    let first_best_xy = f64::from(x87_quiet(e.mem.f32(f + 0xb0 + best_first * 4)));
    let result = compare(first_best_xy, first_z);
    if result.c0 != result.c2 {
        best_first = 2;
        e.mem.set_u32(f + 0x40, best_first);
        e.mem.set_u32(f + 0x24, 0x40);
    }
    let second_x = f64::from(x87_quiet(e.mem.f32(f + 0x50)));
    let second_y = f64::from(x87_quiet(e.mem.f32(f + 0x54)));
    let result = compare(second_y, second_x);
    let (mut best_second, second_mask) = if result.c0 != result.c2 {
        (0, 0x10)
    } else {
        (1, 0x20)
    };
    e.mem.set_u32(f + 0x48, second_mask);
    let second_z = f64::from(x87_quiet(e.mem.f32(f + 0x58)));
    let second_best_xy = f64::from(x87_quiet(e.mem.f32(f + 0x50 + best_second * 4)));
    let result = compare(second_best_xy, second_z);
    if result.c0 != result.c2 {
        best_second = 2;
        e.mem.set_u32(f + 0x48, 0x40);
    }
    let first_alignment = f64::from(x87_quiet(e.mem.f32(f + 0xb0 + best_first * 4)));
    let alignment_limit = e.global::<f64>(ALIGNED_LIMIT);
    let result = compare(alignment_limit, first_alignment);
    if !result.c0 && !result.c3 {
        return;
    }
    let second_alignment = f64::from(x87_quiet(e.mem.f32(f + 0x50 + best_second * 4)));
    let result = compare(second_alignment, alignment_limit);
    if result.c0 != result.c2 {
        return;
    }
    let first_extent = f64::from(x87_quiet(e.mem.f32(t + 0xc0 + best_first * 4)));
    let tolerance = load_vec(e, f + 0xc0);
    e.mem
        .set_f32(f + 0x10, crate::native::to_float(first_extent));
    let bits_first = e.mem.u32(f + 0x10);
    let second_extent = f64::from(x87_quiet(e.mem.f32(t + 0xd0 + best_second * 4)));
    e.mem.set_u16(f + 0x4e, 0);
    e.mem
        .set_f32(f + 0x10, crate::native::to_float(second_extent));
    let first_code = feature_byte(movmskps(cmpltps(rotated_second, tolerance)), bits_first);
    let bits_second = e.mem.u32(f + 0x10);
    e.mem.set_u8(f + 0x3d, first_code);
    let second_code = feature_byte(movmskps(cmpltps(flipped, tolerance)), bits_second);
    e.mem.set_u8(f + 0x4d, second_code);
    let first_kind = e.mem.u8(f + 0x40);
    e.mem.set_f32(f + 0x40, 1.0);
    e.mem.set_u8(f + 0x3c, first_kind);
    e.mem.set_u8(f + 0x4c, best_second.to_le_bytes()[0] + 4);
    let mut address = cell.wrapping_add(offset).wrapping_add(0x2c);
    for _ in 0..e.mem.u8(m + 0x21) {
        let record_distance = f64::from(x87_quiet(e.mem.f32(address)));
        e.mem
            .set_f32(f + 0x10, crate::native::to_float(record_distance));
        let rounded_distance = f64::from(x87_quiet(e.mem.f32(f + 0x10)));
        let current_minimum = f64::from(x87_quiet(e.mem.f32(f + 0x40)));
        let result = compare(current_minimum, rounded_distance);
        if !result.c0 && !result.c3 {
            e.mem
                .set_f32(f + 0x40, crate::native::to_float(rounded_distance));
        }
        address = address.wrapping_add(0x30);
    }
    let mut word_address = NEIGHBOUR_MASKS;
    while word_address < NEIGHBOUR_MASKS_END {
        let word = u32::from(e.mem.u16(word_address));
        add_first_neighbour(e, c, word);
        word_address += 2;
    }
    let mut word_address = NEIGHBOUR_MASKS;
    while word_address < NEIGHBOUR_MASKS_END {
        let word = u32::from(e.mem.u16(word_address));
        add_second_neighbour(e, c, word);
        word_address += 2;
    }
    if e.mem.u8(m + 0x20) >= 4 {
        e.mem.set_u8(m + 0x22, 1);
        return;
    }
    let (first, second) = (e.mem.u32(f + 0x24), e.mem.u32(f + 0x48));
    typed_call!(
        FAMILY,
        0x00db_0b00,
        crate::havok::box_query_ops::hkpboxboxcollisiondetection::check_completeness(
            e,
            Ptr::new(m),
            first,
            second
        )
    );
}
fn check_direction(e: &mut Engine, c: Calc) -> bool {
    let Calc { f, t, m } = c;
    if e.mem.u8(m + 0x21) < 2 {
        e.mem.set_u8(m + 0x23, 0);
        e.mem.set_u8(f + 0x33, 1);
        return true;
    }
    if e.mem.u8(m + 0x23) == 0 {
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(f + 0xc0),
                Ptr::new(t + 0x20),
                Ptr::new(m + 0x30)
            )
        );
        e.mem.set_u8(m + 0x23, 1);
        let packed = typed_call!(
            FAMILY,
            0x00d9_75d0,
            crate::havok::maths::pack_quaternion(e, Ptr::new(f + 0xc0))
        );
        e.mem.set_u32(m + 0x24, packed);
        e.mem.set_u8(f + 0x33, 1);
        return true;
    }
    let packed = e.mem.u32(m + 0x24);
    let bytes = [
        (packed & 0xff) as i32 - 0x80,
        ((packed >> 8) & 0xff) as i32 - 0x80,
        ((packed >> 0x10) & 0xff) as i32 - 0x80,
        (packed >> 0x18) as i32 - 0x80,
    ];
    let packed_x = f64::from(bytes[0]);
    let direction_scale = e.global::<f64>(DIRECTION_SCALE);
    let decoded_x = packed_x * direction_scale;
    e.mem.set_f32(f + 0x50, crate::native::to_float(decoded_x));
    let packed_y = f64::from(bytes[1]);
    let decoded_y = packed_y * direction_scale;
    e.mem.set_f32(f + 0x54, crate::native::to_float(decoded_y));
    let packed_z = f64::from(bytes[2]);
    let decoded_z = packed_z * direction_scale;
    e.mem.set_f32(f + 0x58, crate::native::to_float(decoded_z));
    let decoded_w = direction_scale * f64::from(bytes[3]);
    e.mem.set_f32(f + 0x5c, crate::native::to_float(decoded_w));
    let direction = transform_direction(e, t + 0x20, load_vec(e, f + 0x50));
    let along = sum3(mul(direction, load_vec(e, m + 0x30)));
    e.mem.set_f32(f + 0x24, along);
    let alignment = f64::from(x87_quiet(e.mem.f32(f + 0x24)));
    let result = compare(alignment, e.global::<f64>(DIRECTION_LIMIT));
    let moved = result.c0 != result.c2;
    e.mem.set_u8(f + 0x33, u8::from(moved));
    if !moved && e.mem.u8(m + 0x22) != 0 {
        return false;
    }
    true
}
fn check_entries(e: &mut Engine, c: Calc) {
    let Calc { f, t, m } = c;
    if e.mem.u8(m + 0x21) == 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let entry = m + index * 4;
        let kind = u32::from(e.mem.u8(entry));
        e.mem.set_u32(f + 0x98, kind);
        let code = u32::from(e.mem.u8(entry + 1));
        if recheck_entry(e, c, entry, code) {
            index += 1;
        } else {
            if e.mem.u8(entry) <= 6 {
                let counted = e.mem.u8(m + 0x20).wrapping_sub(1);
                e.mem.set_u8(m + 0x20, counted);
            }
            let cell = e.mem.u32(t + 0x10);
            let other = e.mem.u32(cell + 4);
            let object = e.mem.u32(t + 0xc);
            let word = u32::from(e.mem.u16(entry + 2));
            e.vcall(object, 0x14, &args![word, other]);
            typed_call!(
                FAMILY,
                0x00db_0900,
                crate::havok::sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(
                    e,
                    Ptr::new(m),
                    index
                )
            );
        }
        if index >= u32::from(e.mem.u8(m + 0x21)) {
            break;
        }
    }
}
fn find_closest(e: &mut Engine, c: Calc) -> u32 {
    let Calc { f, t, m } = c;
    e.mem.set_u16(f + 0x2e, 0);
    store_vec(e, f + 0xc0, [0.0; 4]);
    store_vec(e, f + 0x80, [0.0; 4]);
    let result = typed_call!(
        FAMILY,
        0x00db_1ed0,
        crate::havok::box_axes_ops::hkpboxboxcollisiondetection::find_closest_point(
            e,
            Ptr::new(t),
            Ptr::new(m),
            Ptr::<()>::new(f + 0x2c),
            Ptr::<()>::new(f + 0x60)
        )
    );
    let face_sign = f64::from(x87_quiet(e.mem.f32(f + 0x90)));
    let kind = e.mem.u32(f + 0x98) as i32;
    e.mem.set_u32(f + 0x24, result);
    if e.mem.u8(f + 0x33) == 0 || result == 0 {
        return result;
    }
    let normal = m + 0x30;
    let axis = u32::from(e.mem.u8(f + 0x2c));
    if kind <= 2 {
        let first_sign = -face_sign;
        store_vec(e, normal, load_vec(e, f + 0xc0));
        e.mem
            .set_f32(normal + axis * 4, crate::native::to_float(first_sign));
    } else if kind <= 6 {
        let second_sign = -face_sign;
        e.mem
            .set_f32(f + 0x10, crate::native::to_float(second_sign));
        let negated = movss(e, f + 0x10);
        let row = load_vec(e, t.wrapping_add(axis.wrapping_sub(2) << 4));
        store_vec(e, normal, mul(splat(negated, 0), row));
    } else {
        if result == 2 {
            store_vec(e, normal, load_vec(e, f + 0x80));
        }
    }
    if e.mem.u8(m + 0x23) != 0 {
        update_direction(e, c);
    }
    result
}
fn separate(e: &mut Engine, c: Calc) -> bool {
    let Calc { f, t, m } = c;
    let count = u32::from(e.mem.u8(m + 0x21));
    let tolerance = if count == 0 {
        t + 0x80
    } else {
        let records = e.mem.u32(f + 0x10);
        let initial_distance = f64::from(x87_quiet(e.mem.f32(records + 0x1c)));
        e.mem
            .set_f32(f + 0x2c, crate::native::to_float(initial_distance));
        for index in (1..count).rev() {
            let next_distance = f64::from(x87_quiet(e.mem.f32(records + index * 0x30 + 0x1c)));
            e.mem
                .set_f32(f + 0x28, crate::native::to_float(next_distance));
            let current_minimum = f64::from(x87_quiet(e.mem.f32(f + 0x2c)));
            let candidate_distance = f64::from(x87_quiet(e.mem.f32(f + 0x28)));
            let result = compare(candidate_distance, current_minimum);
            if result.c0 || result.c3 {
                e.mem
                    .set_f32(f + 0x2c, crate::native::to_float(candidate_distance));
            }
        }
        let minimum_distance = f64::from(x87_quiet(e.mem.f32(f + 0x2c)));
        let scale_extent = f64::from(x87_quiet(e.mem.f32(t + 0x80)));
        let separation_margin = scale_extent * e.global::<f64>(MINIMUM_SCALE);
        let distance_limit = minimum_distance - separation_margin;
        e.mem
            .set_f32(f + 0x2c, crate::native::to_float(distance_limit));
        let lowered = movss(e, f + 0x2c);
        store_vec(e, f + 0xc0, splat(lowered, 0));
        f + 0xc0
    };
    typed_call!(
        FAMILY,
        0x00db_0ec0,
        crate::havok::box_axes_ops::hkpboxboxcollisiondetection::check_intersection(
            e,
            Ptr::new(t),
            Ptr::new(tolerance)
        )
    ) == 0
}
const ABS_MASK: u32 = 0x0101_7d10;
const ALIGNED_LIMIT: u32 = 0x010d_5378;
const DIRECTION_LIMIT: u32 = 0x0107_d1b8;
const DIRECTION_SCALE: u32 = 0x010c_e488;
const EPSILON: u32 = 0x010c_9300;
const MINIMUM_SCALE: u32 = 0x0103_c7c8;
const NEIGHBOUR_MASKS: u32 = 0x010d_5350;
const NEIGHBOUR_MASKS_END: u32 = 0x010d_535e;
#[derive(Clone, Copy)]
struct NewPoint {
    id: u32,
    record: u32,

    key: u32,

    dot_slot: u32,

    update_word: bool,
}
fn add_first_neighbour(e: &mut Engine, c: Calc, word: u32) {
    let Calc { f, t, m } = c;
    if u16::from_le_bytes(
        (e.mem.u32(f + 0x48) & word).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    ) != 0
    {
        return;
    }
    let entry = e.mem.u32(f + 0x3c);
    let mixed = word.to_le_bytes()[0] ^ e.mem.u8(f + 0x3d);
    e.mem.set_u32(f + 0x28, entry);
    let kind = entry.to_le_bytes()[0];
    let code = ((entry >> 8).to_le_bytes()[0] & 0xf) | mixed;
    let count = u32::from(e.mem.u8(m + 0x21));
    e.mem.set_u32(f + 0x38, count);
    e.mem.set_u8(f + 0x29, code);
    if has_entry(e, m, kind, code) {
        return;
    }
    e.mem.set_f32(f + 0x34, 1.0);
    let extents = mul(
        load_vec(e, SIGN_ROWS + (u32::from(code) & 0x70)),
        load_vec(e, t + 0x70),
    );
    let point = transform_point(e, t + 0x20, extents);
    store_vec(e, f + 0x70, extents);
    let bits = e.mem.u32(f + 0x34) | sign_bits(u32::from(code));
    e.mem.set_u32(f + 0x34, bits);
    let face_sign = f64::from(x87_quiet(e.mem.f32(f + 0x34)));
    let good = inside(e, point, t + 0x90);
    e.mem.set_f32(f + 0x90, crate::native::to_float(face_sign));
    e.mem.set_u32(f + 0x98, u32::from(kind));
    store_vec(e, f + 0xd0, splat(extents, 1));
    store_vec(e, f + 0xc0, splat(extents, 0));
    store_vec(e, f + 0x50, splat(extents, 2));
    store_vec(e, f + 0x60, point);
    if !good {
        return;
    }
    let projected_axis =
        face_sign * f64::from(x87_quiet(e.mem.f32(f + u32::from(kind) * 4 + 0x60)));
    let separation =
        projected_axis - f64::from(x87_quiet(e.mem.f32(t + u32::from(kind) * 4 + 0x60)));
    e.mem.set_f32(f + 0x94, crate::native::to_float(separation));
    let rounded_separation = f64::from(x87_quiet(e.mem.f32(f + 0x94)));
    let contact_limit = f64::from(x87_quiet(e.mem.f32(f + 0x40)));
    let epsilon = e.global::<f64>(EPSILON);
    let threshold = contact_limit - epsilon;
    if compare(rounded_separation, threshold).c0 {
        return;
    }
    let kind_byte = e.mem.u8(f + 0x28);
    if kind_byte <= 6 {
        let other = if kind_byte <= 2 {
            transform_point(e, e.mem.u32(t + 0x18), extents)
        } else {
            transform_point(e, e.mem.u32(t + 0x14), point)
        };
        if near_existing(e, epsilon, c, other, (f + 0x44, f + 0x38)) {
            return;
        }
    }
    if e.mem.u8(m + 0x21) >= 8 {
        return;
    }
    let id = add_point(e, c, f + 0x28);
    e.mem.set_u32(f + 0x38, id);
    if (id as i32) < 0 {
        return;
    }
    let cell = e.mem.u32(t + 0x10);
    let record = e.mem.u32(cell);
    let kind = e.mem.u32(f + 0x98);
    let mut negated = 0.0;
    if (kind as i32) <= 6 {
        let original_sign = f64::from(x87_quiet(e.mem.f32(f + 0x34)));
        let reversed_sign = -original_sign;
        e.mem
            .set_f32(f + 0x34, crate::native::to_float(reversed_sign));
        negated = e.mem.f32(f + 0x34);
    }
    let row_kind = u32::from(e.mem.u8(f + 0x28));
    let word = u32::from(e.mem.u16(f + 0x2a));
    write_record(e, c, record, kind, row_kind, word, negated);
    let point = NewPoint {
        id,
        record,
        key: f + 0x28,
        dot_slot: f + 0xac,
        update_word: false,
    };
    complete_point(e, c, point);
}
fn add_point(e: &mut Engine, c: Calc, key: u32) -> u32 {
    let (body_a, body_b) = (e.mem.u32(c.t), e.mem.u32(c.t + 4));
    typed_call!(
        FAMILY,
        0x00db_0960,
        crate::havok::service_ops::hkpboxboxmanifold::hkp_box_box_manifold_add_point(
            e,
            Ptr::new(c.m),
            body_a,
            body_b,
            Ptr::new(key)
        )
    )
}
fn add_second_neighbour(e: &mut Engine, c: Calc, word: u32) {
    let Calc { f, t, m } = c;
    if u16::from_le_bytes(
        (e.mem.u32(f + 0x24) & word).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    ) != 0
    {
        return;
    }
    let entry = e.mem.u32(f + 0x4c);
    let mixed = word.to_le_bytes()[0] ^ e.mem.u8(f + 0x4d);
    e.mem.set_u32(f + 0x28, entry);
    let code = ((entry >> 8).to_le_bytes()[0] & 0xf) | mixed;
    e.mem.set_u8(f + 0x29, code);
    let found = typed_call!(
        FAMILY,
        0x00db_09b0,
        crate::havok::dispatch_ops::hkpboxboxmanifold::hkp_box_box_manifold_find_in_manifold(
            e,
            Ptr::new(m),
            Ptr::new(f + 0x33),
            Ptr::new(f + 0x28)
        )
    )
    .addr();
    if e.mem.u8(found) != 0 {
        return;
    }
    e.mem.set_f32(f + 0x10, 1.0);
    let kind = u32::from(e.mem.u8(f + 0x28));
    let extents = mul(
        load_vec(e, SIGN_ROWS + (u32::from(code) & 0x70)),
        load_vec(e, t + 0x60),
    );
    let offset = sub(extents, load_vec(e, t + 0x50));
    let rotated = rows_times_columns(e, t + 0x20, offset);
    let bits = e.mem.u32(f + 0x10) | sign_bits(u32::from(code));
    e.mem.set_u32(f + 0x10, bits);
    let face_sign = f64::from(x87_quiet(e.mem.f32(f + 0x10)));
    let good = inside(e, rotated, t + 0xa0);
    e.mem.set_f32(f + 0x90, crate::native::to_float(face_sign));
    e.mem.set_u32(f + 0x98, kind);
    store_vec(e, f + 0x60, extents);
    store_vec(e, f + 0x70, rotated);
    if !good {
        return;
    }
    let reversed_sign = -face_sign;
    e.mem
        .set_f32(f + 0x10, crate::native::to_float(reversed_sign));
    let axis_value = f64::from(x87_quiet(e.mem.f32(f + kind * 4 + 0x60)));
    let projected_axis = axis_value * f64::from(x87_quiet(e.mem.f32(f + 0x10)));
    let separation = projected_axis - f64::from(x87_quiet(e.mem.f32(t + kind * 4 + 0x60)));
    e.mem.set_f32(f + 0x94, crate::native::to_float(separation));
    let rounded_separation = f64::from(x87_quiet(e.mem.f32(f + 0x94)));
    let contact_limit = f64::from(x87_quiet(e.mem.f32(f + 0x40)));
    let epsilon = e.global::<f64>(EPSILON);
    let threshold = contact_limit - epsilon;
    if compare(rounded_separation, threshold).c0 {
        return;
    }
    let kind_byte = e.mem.u8(f + 0x28);
    if kind_byte <= 6 {
        let other = if kind_byte <= 2 {
            transform_point(e, e.mem.u32(t + 0x18), rotated)
        } else {
            transform_point(e, e.mem.u32(t + 0x14), extents)
        };
        if near_existing(e, epsilon, c, other, (f + 0xac, f + 0x44)) {
            return;
        }
    }
    if e.mem.u8(m + 0x21) >= 8 {
        return;
    }
    let id = add_point(e, c, f + 0x28);
    e.mem.set_u32(f + 0x38, id);
    if (id as i32) < 0 {
        return;
    }
    let cell = e.mem.u32(t + 0x10);
    let record = e.mem.u32(cell);
    let kind = e.mem.u32(f + 0x98);
    let mut negated = 0.0;
    if (kind as i32) <= 6 {
        let stored_sign = f64::from(x87_quiet(e.mem.f32(f + 0x10)));
        e.mem
            .set_f32(f + 0x44, crate::native::to_float(stored_sign));
        negated = e.mem.f32(f + 0x44);
    }
    let row_kind = u32::from(e.mem.u8(f + 0x28));
    let word = u32::from(e.mem.u16(f + 0x2a));
    write_record(e, c, record, kind, row_kind, word, negated);
    let point = NewPoint {
        id,
        record,
        key: f + 0x28,
        dot_slot: f + 0x34,
        update_word: false,
    };
    complete_point(e, c, point);
}
fn andps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(a[lane] & b[lane]))
}
fn cmpltps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(if a[lane] < b[lane] { u32::MAX } else { 0 }))
}
fn complete_point(e: &mut Engine, c: Calc, p: NewPoint) -> bool {
    let Calc { f, t, m } = c;
    if e.mem.u8(m + 0x21) > 1 {
        let cell = e.mem.u32(t + 0x10);
        let current = e.mem.u32(cell);
        let normal = load_vec(e, p.record + 0x10);
        let previous = load_vec(e, current.wrapping_sub(0x20));
        let along = sum3(mul(previous, normal));
        e.mem.set_u32(p.dot_slot, along.to_bits());
        if !compare(0.0f64, f64::from(x87_quiet(e.mem.f32(p.dot_slot)))).c0 {
            typed_call!(
                FAMILY,
                0x00db_0900,
                crate::havok::sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(
                    e,
                    Ptr::new(m),
                    p.id
                )
            );
            return false;
        }
    }
    let object = e.mem.u32(t + 0xc);
    let (body_a, body_b, extra, cell) = (
        e.mem.u32(t),
        e.mem.u32(t + 4),
        e.mem.u32(t + 8),
        e.mem.u32(t + 0x10),
    );
    let created = e
        .vcall(
            object,
            0xc,
            &args![body_a, body_b, extra, cell, 0u32, p.record],
        )
        .u16();
    e.mem.set_u16(m + p.id * 4 + 2, created);
    if created == 0xffff {
        typed_call!(
            FAMILY,
            0x00db_0900,
            crate::havok::sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(
                e,
                Ptr::new(m),
                p.id
            )
        );
        return true;
    }
    let cell = e.mem.u32(t + 0x10);
    let advanced = e.mem.u32(cell).wrapping_add(0x30);
    e.mem.set_u32(cell, advanced);
    let stored = e.mem.u16(m + p.id * 4 + 2);
    if p.update_word {
        e.mem.set_u16(f + 0x2e, stored);
    }
    e.mem.set_u32(p.record + 0x20, u32::from(stored));
    if e.mem.u8(p.key) <= 6 {
        let counted = e.mem.u8(m + 0x20).wrapping_add(1);
        e.mem.set_u8(m + 0x20, counted);
    }
    true
}
fn divide_by_48(value: u32) -> i32 {
    let product = i64::from(value as i32) * 0x2aaa_aaab;
    let high = ((product >> 32) as i32) >> 3;
    high + ((high as u32) >> 31) as i32
}
fn feature_byte(mask: u32, flags: u32) -> u8 {
    (((mask & 7) << 4) | ((flags >> 0x1c) & 8)).to_le_bytes()[0]
}
fn movmskps(v: Vec4) -> u32 {
    lane_bits(v)
        .iter()
        .enumerate()
        .fold(0, |mask, (lane, bits)| mask | (bits >> 31) << lane)
}
fn movss(e: &Engine, addr: u32) -> Vec4 {
    [f32::from_bits(e.mem.u32(addr)), 0.0, 0.0, 0.0]
}
fn near_existing(e: &mut Engine, epsilon: f64, c: Calc, point: Vec4, slots: (u32, u32)) -> bool {
    let (sum_slot, total_slot) = slots;
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(c.m + 0x21)) {
        if e.mem.u8(c.m + index * 4) <= 6 {
            let records = e.mem.u32(c.t + 0x10);
            let radius = f64::from(x87_quiet(e.mem.f32(c.t + 0xb0)));
            let other = load_vec(e, records + index * 0x30 + 0x10);
            let difference = sub(point, other);
            let squared = sum3(mul(difference, difference));
            e.mem.set_u32(sum_slot, squared.to_bits());
            let distance_squared = f64::from(x87_quiet(e.mem.f32(sum_slot)));
            let radius_squared = radius * radius;
            let expanded_radius_squared = radius_squared + epsilon;
            e.mem
                .set_f32(total_slot, crate::native::to_float(expanded_radius_squared));
            let rounded_threshold = f64::from(x87_quiet(e.mem.f32(total_slot)));
            if !compare(rounded_threshold, distance_squared).c0 {
                return true;
            }
        }
        index += 1;
    }
    false
}
fn recheck_entry(e: &mut Engine, c: Calc, entry: u32, code: u32) -> bool {
    let Calc { f, t, .. } = c;
    let kind = e.mem.u32(f + 0x98);
    let sign = sign_bits(code);
    if kind <= 2 {
        e.mem.set_f32(f + 0x24, 1.0);
        let extents = mul(
            load_vec(e, SIGN_ROWS + (code & 0x70)),
            load_vec(e, t + 0x70),
        );
        let point = transform_point(e, t + 0x20, extents);
        store_vec(e, f + 0x70, extents);
        store_vec(e, f + 0x60, point);
        let bits = e.mem.u32(f + 0x24) | sign;
        e.mem.set_u32(f + 0x24, bits);
        let first_sign = f64::from(x87_quiet(e.mem.f32(f + 0x24)));
        let good = inside(e, point, t + 0x90);
        e.mem.set_f32(f + 0x90, crate::native::to_float(first_sign));
        if !good {
            return false;
        }
        let first_coordinate = f64::from(x87_quiet(e.mem.f32(f + 0x60 + kind * 4)));
        let first_projection = first_coordinate * first_sign;
        let first_distance =
            first_projection - f64::from(x87_quiet(e.mem.f32(t + 0x60 + kind * 4)));
        let record = take_record(e, t);
        let word = u32::from(e.mem.u16(entry + 2));
        e.mem
            .set_f32(f + 0x94, crate::native::to_float(first_distance));
        let reversed_first = -first_sign;
        e.mem
            .set_f32(f + 0x24, crate::native::to_float(reversed_first));
        let negated = e.mem.f32(f + 0x24);
        let row_kind = u32::from(e.mem.u8(entry));
        write_record(e, c, record, kind, row_kind, word, negated);
        true
    } else if kind <= 6 {
        e.mem.set_f32(f + 0x24, 1.0);
        let extents = mul(
            load_vec(e, SIGN_ROWS + (code & 0x70)),
            load_vec(e, t + 0x60),
        );
        let offset = sub(extents, load_vec(e, t + 0x50));
        let rotated = rows_times_columns(e, t + 0x20, offset);
        store_vec(e, f + 0x70, rotated);
        let bits = e.mem.u32(f + 0x24) | sign;
        e.mem.set_u32(f + 0x24, bits);
        let second_sign = f64::from(x87_quiet(e.mem.f32(f + 0x24)));
        let good = inside(e, rotated, t + 0xa0);
        e.mem
            .set_f32(f + 0x90, crate::native::to_float(second_sign));
        store_vec(e, f + 0x60, extents);
        if !good {
            return false;
        }
        let reversed_second = -second_sign;
        e.mem
            .set_f32(f + 0x24, crate::native::to_float(reversed_second));
        let second_coordinate = f64::from(x87_quiet(e.mem.f32(f + 0x60 + kind * 4)));
        let stored_sign = f64::from(x87_quiet(e.mem.f32(f + 0x24)));
        let second_projection = second_coordinate * stored_sign;
        let second_extent = f64::from(x87_quiet(e.mem.f32(t + 0x60 + kind * 4)));
        let record = take_record(e, t);
        let second_distance = second_projection - second_extent;
        let word = u32::from(e.mem.u16(entry + 2));
        e.mem
            .set_f32(f + 0x94, crate::native::to_float(second_distance));
        e.mem
            .set_f32(f + 0x24, crate::native::to_float(stored_sign));
        let negated = e.mem.f32(f + 0x24);
        let row_kind = u32::from(e.mem.u8(entry));
        write_record(e, c, record, kind, row_kind, word, negated);
        true
    } else {
        e.mem.set_u32(f + 0x9c, code);
        typed_call!(
            FAMILY,
            0x00db_15a0,
            crate::havok::box_axes_ops::hkpboxboxcollisiondetection::is_valid_edge_edge(
                e,
                Ptr::new(t),
                Ptr::<()>::new(f + 0x33),
                Ptr::<()>::new(f + 0x60)
            )
        );
        if e.mem.u8(f + 0x33) == 0 {
            return false;
        }
        let record = take_record(e, t);
        let word = u32::from(e.mem.u16(entry + 2));
        let row_kind = u32::from(e.mem.u8(entry));
        write_record(e, c, record, kind, row_kind, word, 0.0);
        true
    }
}
fn rows_times_columns(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let (r0, r1, r2) = (
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
    );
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
fn transform_direction(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let row = |index: u32| load_vec(e, matrix + 0x10 * index);
    let low = add_lanes(mul(splat(v, 1), row(1)), mul(splat(v, 0), row(0)));
    add_lanes(low, mul(splat(v, 2), row(2)))
}
fn transform_point(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let row = |index: u32| load_vec(e, matrix + 0x10 * index);
    let low = add_lanes(mul(splat(v, 1), row(1)), mul(splat(v, 0), row(0)));
    add_lanes(low, add_lanes(mul(splat(v, 2), row(2)), row(3)))
}
fn update_direction(e: &mut Engine, c: Calc) {
    let Calc { f, t, m } = c;
    let matrix = e.mem.u32(t + 0x14);
    typed_call!(
        FAMILY,
        0x00c7_f700,
        crate::havok::maths::set_rotated_dir(
            e,
            Ptr::new(f + 0x50),
            Ptr::new(matrix),
            Ptr::new(m + 0x30)
        )
    );
    let cell = e.mem.u32(t + 0x10);
    let kept = u32::from(e.mem.u8(m + 0x21));
    let current = e.mem.u32(cell);
    let slots =
        divide_by_48(current.wrapping_sub(cell).wrapping_sub(0x10)).wrapping_sub(kept as i32);
    let mut offset = (slots as u32).wrapping_mul(3) << 4;
    let mut index = 0u32;
    if kept > 0 {
        e.mem.set_u32(f + 0x10, offset);
        loop {
            let cell = e.mem.u32(t + 0x10);
            let normal = load_vec(e, offset.wrapping_add(cell).wrapping_add(0x20));
            let along = sum3(mul(normal, load_vec(e, f + 0x50)));
            e.mem.set_f32(f + 0x48, along);
            let alignment = f64::from(x87_quiet(e.mem.f32(f + 0x48)));
            let result = compare(alignment, e.global::<f64>(DIRECTION_LIMIT));
            if result.c0 == result.c2 {
                index += 1;
                offset = offset.wrapping_add(0x30);
                e.mem.set_u32(f + 0x10, offset);
            } else {
                let cell = e.mem.u32(t + 0x10);
                let last = e.mem.u32(cell).wrapping_sub(0x30);
                let slot = cell.wrapping_add(offset);
                store_vec(e, slot + 0x10, load_vec(e, last));
                store_vec(e, slot + 0x20, load_vec(e, last + 0x10));
                let word = e.mem.u32(last + 0x20);
                e.mem.set_u32(slot + 0x30, word);
                if e.mem.u8(m + index * 4) <= 6 {
                    let counted = e.mem.u8(m + 0x20).wrapping_sub(1);
                    e.mem.set_u8(m + 0x20, counted);
                }
                let other = e.mem.u32(e.mem.u32(t + 0x10) + 4);
                let object = e.mem.u32(t + 0xc);
                let id = u32::from(e.mem.u16(m + index * 4 + 2));
                e.vcall(object, 0x14, &args![id, other]);
                typed_call!(
                    FAMILY,
                    0x00db_0900,
                    crate::havok::sdk::hkpboxboxmanifold::hkp_box_box_manifold_remove_point(
                        e,
                        Ptr::new(m),
                        index
                    )
                );
                let cell = e.mem.u32(t + 0x10);
                let moved_back = e.mem.u32(cell).wrapping_sub(0x30);
                e.mem.set_u32(cell, moved_back);
                offset = e.mem.u32(f + 0x10);
            }
            if index >= u32::from(e.mem.u8(m + 0x21)) {
                break;
            }
        }
    }
    if e.mem.u8(m + 0x21) < 2 {
        e.mem.set_u8(m + 0x23, 0);
    } else {
        let rotated = rows_times_columns(e, t + 0x20, load_vec(e, m + 0x30));
        store_vec(e, f + 0xb0, rotated);
        let packed = typed_call!(
            FAMILY,
            0x00d9_75d0,
            crate::havok::maths::pack_quaternion(e, Ptr::new(f + 0xb0))
        );
        e.mem.set_u32(m + 0x24, packed);
        e.mem.set_u8(m + 0x23, 1);
    }
}
fn write_record(
    e: &mut Engine,
    c: Calc,
    record: u32,
    kind: u32,
    row_kind: u32,
    word: u32,
    negated: f32,
) {
    let Calc { f, t, .. } = c;
    e.mem.set_u32(record + 0x20, word);
    let (point, normal) = if (kind as i32) <= 2 {
        let point = transform_point(e, e.mem.u32(t + 0x18), load_vec(e, f + 0x70));
        let row = load_vec(e, (row_kind << 4).wrapping_add(e.mem.u32(t + 0x14)));
        (point, mul([negated; 4], row))
    } else if (kind as i32) <= 6 {
        let point = transform_point(e, e.mem.u32(t + 0x14), load_vec(e, f + 0x60));
        let row = load_vec(
            e,
            (row_kind.wrapping_sub(4) << 4).wrapping_add(e.mem.u32(t + 0x18)),
        );
        (point, mul([negated; 4], row))
    } else {
        let matrix = e.mem.u32(t + 0x14);
        let point = transform_point(e, matrix, load_vec(e, f + 0x60));
        (point, transform_direction(e, matrix, load_vec(e, f + 0x80)))
    };
    store_vec(e, record, point);
    store_vec(e, record + 0x10, normal);
    copy_quieted(e, f + 0x94, record + 0x1c);
}
fn xorps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(a[lane] ^ b[lane]))
}
const SIGN_ROWS: u32 = 0x010d_52d0;
fn copy_quieted(e: &mut Engine, from: u32, to: u32) {
    let value = x87_quiet(e.mem.f32(from));
    e.mem.set_f32(to, value);
}
fn has_entry(e: &Engine, manifold: u32, first: u8, second: u8) -> bool {
    let mut index = i32::from(e.mem.u8(manifold + 0x21)) - 1;
    while index >= 0 {
        let entry = manifold + index as u32 * 4;
        if e.mem.u8(entry) == first && e.mem.u8(entry + 1) == second {
            return true;
        }
        index -= 1;
    }
    false
}
fn inside(e: &Engine, v: Vec4, limit: u32) -> bool {
    movmskps(cmpltps(andps(v, load_vec(e, ABS_MASK)), load_vec(e, limit))) & 7 == 7
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    v.map(f32::to_bits)
}
fn sign_bits(code: u32) -> u32 {
    (code & 0xffff_fff8) << 0x1c
}
fn take_record(e: &mut Engine, t: u32) -> u32 {
    let cell = e.mem.u32(t + 0x10);
    let record = e.mem.u32(cell);
    e.mem.set_u32(cell, record.wrapping_add(0x30));
    record
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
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
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
const SIGN_MASK: u32 = 0x010c_44d0;
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
struct Compare {
    c0: bool,
    c2: bool,
    c3: bool,
}
fn compare(a: f64, b: f64) -> Compare {
    if a.is_nan() || b.is_nan() {
        Compare {
            c0: true,
            c2: true,
            c3: true,
        }
    } else {
        Compare {
            c0: a < b,
            c2: false,
            c3: a == b,
        }
    }
}
// Typed from 00db2960
pub fn calc_manifold(e: &mut Engine, this: Ptr, manifold: Ptr) {
    let (t, m) = (this.addr(), manifold.addr());
    e.with_stack(0x100, |e, frame| {
        calc_manifold_frame(
            e,
            Calc {
                f: frame.addr(),
                t,
                m,
            },
        );
    });
}
