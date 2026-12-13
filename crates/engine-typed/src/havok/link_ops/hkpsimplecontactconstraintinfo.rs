use super::{load_vec_wrapping as load_vec, sse_lane, sse_quiet, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const ABS_MASK: u32 = 0x0101_7d10;
const AXIS_TABLE: u32 = 0x0126_8370;
const COUPLING_SCALE: u32 = 0x0106_d508;
const EPSILON: u32 = 0x010c_9300;
const MIN_RADIUS: u32 = 0x0109_59f4;
const NEARLY_UNIT: u32 = 0x010c_c5d0;
const NEGATIVE_EPSILON: u32 = 0x010c_8440;
const NINE_TENTHS: u32 = 0x0106_b9e8;
const ONE_TENTH: u32 = 0x0101_ffa0;
const RECOVERY_LIMIT: u32 = 0x011b_6928;
const RECOVERY_SCALE: u32 = 0x011b_6924;
const SIGN_MASK: u32 = 0x010c_44d0;
const UFLOAT8_TABLE: u32 = 0x010c_7948;
const ZERO: u32 = 0x0101_1d78;
fn fld(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn friction_row(
    e: &mut Engine,
    row: u32,
    direction: Vec4,
    centre: Vec4,
    body_a: u32,
    body_b: u32,
    query: u32,
    epsilon: f64,
    atom_field: u32,
) {
    let virt_mass_bits = x87_quiet_bits(e.mem.u32(query + 0x24));
    store_vec(e, row, direction);
    let dir_d2 = shufps(direction, direction, 0xd2);
    let dir_c9 = shufps(direction, direction, 0xc9);

    let ra = subps(centre, load_vec(e, body_a.wrapping_add(0x40)));
    let rb = subps(centre, load_vec(e, body_b.wrapping_add(0x40)));
    let cross_a = subps(
        mulps(shufps(ra, ra, 0xc9), dir_d2),
        mulps(shufps(ra, ra, 0xd2), dir_c9),
    );
    let cross_b = subps(
        mulps(shufps(rb, rb, 0xd2), dir_c9),
        mulps(shufps(rb, rb, 0xc9), dir_d2),
    );
    let angular_a = rotate(e, body_a, cross_a);
    store_vec(e, row + 0x10, angular_a);
    let angular_b = rotate(e, body_b, cross_b);
    store_vec(e, row + 0x20, angular_b);
    let masses_b = inverse_masses(e, body_b);
    let masses_a = inverse_masses(e, body_a);
    let sum = mass_sum(
        mulps(mulps(angular_a, angular_a), masses_a),
        mulps(mulps(angular_b, angular_b), masses_b),
        masses_a,
        masses_b,
    );
    let mass = round_trip(rounded(x87_load32(sum.to_bits()) + epsilon));
    fstp(e, row + 0x2c, mass);
    fstp(e, row + 0x1c, rounded(x87_m32(virt_mass_bits) / mass));

    let rhs = rounded(fld(e, atom_field) * m32(e, query + 0x28));
    fstp(e, row + 0xc, rhs);
}
fn fstp(e: &mut Engine, address: u32, value: f64) {
    e.mem.set_u32(address, store_float(value));
}
fn inverse_masses(e: &Engine, accumulator: u32) -> Vec4 {
    load_vec(e, accumulator.wrapping_add(0x30))
}
fn m32(e: &Engine, address: u32) -> f64 {
    x87_m32(e.mem.u32(address))
}
fn mass_sum(first: Vec4, second: Vec4, masses_a: Vec4, masses_b: Vec4) -> f32 {
    let terms = addps(first, second);
    let masses = addps(masses_a, masses_b);
    let high = unpckhps(terms, masses);
    let joined = shufps(terms, high, 0xc4);
    let halves = addps(shufps(joined, joined, 0x4e), joined);
    addps(shufps(halves, halves, 0xb1), halves)[0]
}
fn pair_terms(k: f64, virt_mass: f64, loaded_first: f64, loaded_second: f64) -> (f64, f64, f64) {
    let k_squared = rounded(k * k);
    let product = rounded(loaded_first * loaded_second);
    let det = rounded(product - k_squared);
    let inverse = round_trip(rounded(virt_mass / det));
    (
        rounded(loaded_first * inverse),
        rounded(loaded_second * inverse),
        rounded(inverse * -k),
    )
}
fn parity_even(status: u8) -> bool {
    matches!(status & 5, 0 | 5)
}
fn reciprocal_length(e: &Engine, sum: Vec4, zero: Vec4) -> Vec4 {
    let estimate = rsqrtss(sum, sum);
    let zero_register = [zero[0], 0.0, 0.0, 0.0];
    let product = mulss(mulss(sum, estimate), estimate);
    let mask = cmpeqss(sum, zero_register);
    let three = [e.mem.f32(THREE), 0.0, 0.0, 0.0];
    let difference = subss(three, product);
    let half = [e.mem.f32(HALF), 0.0, 0.0, 0.0];
    let factor = mulss(mulss(half, estimate), difference);
    andnps(mask, factor)
}
fn rotate(e: &Engine, accumulator: u32, v: Vec4) -> Vec4 {
    let sum = addps(
        mulps(
            shufps(v, v, 0x55),
            load_vec(e, accumulator.wrapping_add(0x60)),
        ),
        mulps(
            shufps(v, v, 0x00),
            load_vec(e, accumulator.wrapping_add(0x50)),
        ),
    );
    addps(
        sum,
        mulps(
            shufps(v, v, 0xaa),
            load_vec(e, accumulator.wrapping_add(0x70)),
        ),
    )
}
fn round_trip(value: f64) -> f64 {
    x87_load32(store_float(value))
}
fn sum3(v: Vec4) -> Vec4 {
    let yx = addss(shufps(v, v, 0x55), v);
    addss(shufps(v, v, 0xaa), yx)
}
const HALF: u32 = 0x0101_6248;
const THREE: u32 = 0x0101_7718;
fn addps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a + b))
}

fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn andnps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| !d[lane] & s[lane]))
}
fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}
fn lane_bits(v: Vec4) -> [u32; 4] {
    std::array::from_fn(|lane| v[lane].to_bits())
}
fn andps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] & s[lane]))
}
fn cmpeqss(dest: Vec4, source: Vec4) -> Vec4 {
    let mask = if dest[0] == source[0] { u32::MAX } else { 0 };
    [f32::from_bits(mask), dest[1], dest[2], dest[3]]
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn mulss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a * b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn rsqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        engine_core::estimate::rsqrt(source[0]),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn sqrtss(dest: Vec4, source: Vec4) -> Vec4 {
    let root = if source[0].is_nan() {
        sse_quiet(source[0])
    } else {
        source[0].sqrt()
    };
    [root, dest[1], dest[2], dest[3]]
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
fn subss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a - b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn unpckhps(dest: Vec4, source: Vec4) -> Vec4 {
    [dest[2], source[2], dest[3], source[3]]
}
fn xorps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] ^ s[lane]))
}
// Typed from 00d72190
pub fn hk_simple_contact_constraint_data_build_jacobian(
    e: &mut Engine,
    atom: Ptr,
    query: Ptr,
    write_header: u8,
    schema_cursor: Ptr,
) {
    let atom = atom.addr();
    let query = query.addr();
    let cursor = schema_cursor.addr();
    // hkpSimpleContactConstraintAtom (Xbox PDB): m_numContactPoints +0x4,
    // m_numReservedContactPoints +0x6, m_contactPointPropertiesStriding +0xa; the contact
    // points (0x20 bytes each: position, then normal with the distance in w) from +0x30, the
    // properties after the reserved points.
    let count = u32::from(e.mem.u16(atom + 4));
    let inv_count_bits = store_float(rounded(1.0 / f64::from(count)));
    let reserved = u32::from(e.mem.u16(atom + 6));
    let striding = e.mem.u8(atom + 0xa);
    let properties = (reserved << 5).wrapping_add(atom).wrapping_add(0x30);
    let mut schema = e.mem.u32(cursor);
    // hkpConstraintQueryIn::m_bodyB / m_bodyA (Xbox PDB) +0x34 / +0x30.
    let body_b = e.mem.u32(query + 0x34);
    let body_a = e.mem.u32(query + 0x30);
    let mut position_sum: Vec4 = [0.0; 4];
    let mut normal_sum: Vec4 = [0.0; 4];
    let mut table_sum_bits = store_float(0.0);
    let mut impulse_sum_bits = store_float(0.0);
    let epsilon = x87_load64(e.mem.u64(EPSILON));
    if write_header != 0 {
        // hkpConstraintQueryIn (Xbox PDB): m_accumulatorBIndex +0x70, m_accumulatorAIndex
        // +0x6c, m_constraintInstance +0x60.
        let index_b = e.mem.u32(query + 0x70);
        let first = rounded(fld(e, schema) + epsilon);
        let index_a = e.mem.u32(query + 0x6c);
        let instance = e.mem.u32(query + 0x60);
        e.mem.set_u16(
            schema.wrapping_add(4),
            u16::from_le_bytes([index_a.to_le_bytes()[0], index_a.to_le_bytes()[1]]),
        );
        fstp(e, schema, first);
        e.mem.set_u16(
            schema.wrapping_add(6),
            u16::from_le_bytes([index_b.to_le_bytes()[0], index_b.to_le_bytes()[1]]),
        );
        e.mem.set_u32(schema.wrapping_add(0xc), instance);
        e.mem.set_u8(schema, 1);
        e.mem.set_u32(schema.wrapping_add(8), properties);
        e.mem.set_u8(schema.wrapping_add(1), striding);
        schema = schema.wrapping_add(0x10);
    }
    let mut ceiling = fld(e, NEGATIVE_EPSILON);
    let first_normal = atom + 0x40;
    let mut point = first_normal;
    // hkpContactPointProperties (Xbox PDB), addressed at its m_friction (+0xc):
    // m_impulseApplied -0xc, m_internalSolverData -0x8, m_maxImpulse +0x2, m_flags +0x3,
    // m_internalDataA +0x4.
    let mut property = properties.wrapping_add(0xc);
    let mut index: i32 = 0;
    loop {
        let paired = e.mem.u8(property.wrapping_add(3)) & 2;
        let position = load_vec(e, point.wrapping_sub(0x10));
        let normal = load_vec(e, point);
        let ra = subps(position, load_vec(e, body_a.wrapping_add(0x40)));
        let rb = subps(position, load_vec(e, body_b.wrapping_add(0x40)));
        let n_c9 = shufps(normal, normal, 0xc9);
        let n_d2 = shufps(normal, normal, 0xd2);
        let cross_a = subps(
            mulps(shufps(ra, ra, 0xc9), n_d2),
            mulps(shufps(ra, ra, 0xd2), n_c9),
        );
        let cross_b = subps(
            mulps(shufps(rb, rb, 0xd2), n_c9),
            mulps(shufps(rb, rb, 0xc9), n_d2),
        );
        let angular_a = rotate(e, body_a, cross_a);
        let angular_b = rotate(e, body_b, cross_b);
        let masses_b = inverse_masses(e, body_b);
        let masses_a = inverse_masses(e, body_a);
        store_vec(e, schema.wrapping_add(0x20), angular_b);
        let sum = mass_sum(
            mulps(mulps(angular_b, angular_b), masses_b),
            mulps(mulps(angular_a, angular_a), masses_a),
            masses_a,
            masses_b,
        );
        store_vec(e, schema, normal);
        let mass = round_trip(rounded(x87_load32(sum.to_bits()) + epsilon));
        store_vec(e, schema.wrapping_add(0x10), angular_a);
        fstp(e, schema.wrapping_add(0x2c), mass);
        // hkpConstraintQueryIn::m_virtMassFactor (Xbox PDB) +0x24.
        let inverse_mass = rounded(m32(e, query + 0x24) / mass);
        fstp(e, schema.wrapping_add(0x1c), inverse_mass);
        let friction = u32::from(e.mem.u8(property));
        let table_value = fld(e, UFLOAT8_TABLE + friction * 4);
        table_sum_bits = store_float(rounded(table_value + x87_m32(table_sum_bits)));
        let impulse = fld(e, property.wrapping_sub(0xc));
        impulse_sum_bits = store_float(rounded(impulse + x87_m32(impulse_sum_bits)));
        let internal = fld(e, property.wrapping_add(4));
        let distance = fld(e, point.wrapping_add(0xc));
        let gap = round_trip(rounded(distance - internal));
        let target = round_trip(rounded(-fld(e, property.wrapping_sub(8)) - gap));
        // hkpConstraintQueryIn::m_frameDeltaTime (Xbox PDB) +0xc.
        let allowed = round_trip(rounded(fld(e, query + 0xc) * m32(e, RECOVERY_SCALE)));
        let limit = round_trip(rounded(-fld(e, RECOVERY_LIMIT) * internal));
        let clamp = if fcom_status(allowed, limit) & 0x41 == 0 {
            limit
        } else {
            allowed
        };
        let mut lower = round_trip(rounded(internal + clamp));
        let mut rest = round_trip(rounded(gap - clamp));
        let reach = rounded(allowed + rounded(clamp + clamp));
        if !parity_even(fcom_status(reach, target)) {
            lower = round_trip(rounded(lower - target));
            rest = round_trip(rounded(target + rest));
        }
        if parity_even(fcom_status(lower, ceiling)) {
            lower = ceiling;
        }
        fstp(e, property.wrapping_add(4), lower);
        position_sum = addps(position_sum, position);
        // hkpConstraintQueryIn::m_rhsFactor (Xbox PDB) +0x20.
        let rhs = rounded(-rest * m32(e, query + 0x20));
        normal_sum = addps(normal_sum, normal);
        fstp(e, schema.wrapping_add(0xc), rhs);
        if paired == 0 {
            let maximum = u32::from(e.mem.u8(property.wrapping_add(2)));
            let row = schema;
            schema = schema.wrapping_add(0x30);
            let first = rounded(fld(e, row) + epsilon);
            fstp(e, row, first);
            e.mem.set_u8(row, 0x10);
            if maximum != 0 {
                let first = rounded(fld(e, row) + epsilon);
                fstp(e, row, first);
                e.mem.set_u8(row, 0x12);
                let limit = fld(e, UFLOAT8_TABLE + maximum * 4);
                fstp(e, row.wrapping_add(0x2c), limit);
            }
        } else {
            // Coupled with the previous row (0x30 bytes before this one).
            let current = load_vec(e, schema);
            let previous = load_vec(e, schema.wrapping_sub(0x30));
            let previous_mass = fld(e, schema.wrapping_sub(4));
            let previous_b = load_vec(e, schema.wrapping_sub(0x10));
            let current_mass = fld(e, schema.wrapping_add(0x2c));
            let previous_a = load_vec(e, schema.wrapping_sub(0x20));
            let masses_a = inverse_masses(e, body_a);
            let masses_b = inverse_masses(e, body_b);
            let normals = mulps(previous, current);
            let terms = addps(
                mulps(
                    mulps(load_vec(e, schema.wrapping_add(0x20)), previous_b),
                    masses_b,
                ),
                mulps(
                    mulps(load_vec(e, schema.wrapping_add(0x10)), previous_a),
                    masses_a,
                ),
            );
            let linear = addps(
                mulps(shufps(masses_a, masses_a, 0xff), normals),
                mulps(shufps(masses_b, masses_b, 0xff), normals),
            );
            let terms = addps(terms, linear);
            let k = x87_load32(sum3(terms)[0].to_bits());
            let k = round_trip(rounded(k * f64::from_bits(e.mem.u64(COUPLING_SCALE))));
            let (previous_term, current_term, coupling) =
                pair_terms(k, fld(e, query + 0x24), current_mass, previous_mass);
            let row = schema;
            schema = schema.wrapping_add(0x40);
            fstp(e, row.wrapping_sub(4), previous_term);
            fstp(e, row.wrapping_add(0x2c), current_term);
            fstp(e, row.wrapping_add(0x30), coupling);
            let first = rounded(fld(e, row.wrapping_sub(0x30)) + epsilon);
            fstp(e, row.wrapping_sub(0x30), first);
            e.mem.set_u8(row.wrapping_sub(0x30), 0x14);
            ceiling = fld(e, NEGATIVE_EPSILON);
        }
        property = property.wrapping_add(u32::from(striding));
        point = point.wrapping_add(0x20);
        index += 1;
        if index >= count as i32 {
            break;
        }
    }

    let inv_count = x87_load32(inv_count_bits);
    let product = rounded(x87_load32(table_sum_bits) * x87_m32(impulse_sum_bits));
    let mut friction_bits = store_float(rounded(product * inv_count));
    if parity_even(fcom_status(0.0, x87_m32(friction_bits))) {
        e.mem.set_u32(cursor, schema);
        return;
    }
    let zero = [e.mem.f32(ZERO), 0.0, 0.0, 0.0];
    let inv_count_squared = round_trip(rounded(inv_count * inv_count));
    let squares = mulps(normal_sum, normal_sum);
    let length_squared = x87_load32(sum3(squares)[0].to_bits());
    let point_one = x87_load64(e.mem.u64(ONE_TENTH));
    let averaged = rounded(inv_count_squared * length_squared);
    let nearly_unit = f64::from_bits(e.mem.u64(NEARLY_UNIT));
    let normal: Vec4 = if fcom_status(averaged, nearly_unit) & 0x41 == 0 {
        load_vec(e, first_normal)
    } else if !parity_even(fcom_status(point_one, length_squared)) {
        let factor = reciprocal_length(e, sum3(squares), zero);
        mulps(shufps(factor, factor, 0), normal_sum)
    } else {
        let first = load_vec(e, first_normal);
        let first_length = x87_load32(sum3(mulps(first, first))[0].to_bits());
        let nine_tenths = f64::from_bits(e.mem.u64(NINE_TENTHS));
        if parity_even(fcom_status(first_length, nine_tenths)) {
            first
        } else {
            // The zero vector the exe keeps at [ESP+0x90] (stored at entry) with 1.0 in y; the
            // friction product becomes 0.
            friction_bits = store_float(0.0);
            [0.0, 1.0, 0.0, 0.0]
        }
    };

    let n_c9 = shufps(normal, normal, 0xc9);
    let n_d2 = shufps(normal, normal, 0xd2);
    let axis_at = |e: &Engine, index: u16| load_vec(e, (u32::from(index) << 4) + AXIS_TABLE);
    // hkpSimpleContactConstraintAtom::m_info.m_index (Xbox PDB) +0x12.
    let axis = axis_at(e, e.mem.u16(atom + 0x12));
    let mut tangent = subps(
        mulps(shufps(axis, axis, 0xc9), n_d2),
        mulps(shufps(axis, axis, 0xd2), n_c9),
    );
    let tangent_length = x87_load32(sum3(mulps(tangent, tangent))[0].to_bits());
    if fcom_status(tangent_length, point_one) & 0x41 != 0 {
        // The axis is nearly parallel to the normal: pick another from the normal's components.
        let magnitude = andps(normal, load_vec(e, ABS_MASK));
        let x = x87_load32(magnitude[0].to_bits());
        let y = x87_load32(magnitude[1].to_bits());
        let z = x87_load32(magnitude[2].to_bits());
        let new_index: u16 = if fcom_status(y, x) & 0x41 != 0 {
            if fcom_status(z, y) & 0x41 == 0 {
                1
            } else {
                2
            }
        } else if fcom_status(z, x) & 0x41 != 0 {
            2
        } else {
            0
        };
        e.mem.set_u16(atom + 0x12, new_index);
        fstp(e, atom + 0x1c, 0.0);
        fstp(e, atom + 0x24, 0.0);
        let axis = axis_at(e, new_index);
        tangent = subps(
            mulps(shufps(axis, axis, 0xc9), n_d2),
            mulps(shufps(axis, axis, 0xd2), n_c9),
        );
    }
    let factor = reciprocal_length(e, sum3(mulps(tangent, tangent)), zero);
    let first_tangent = mulps(shufps(factor, factor, 0), tangent);
    let t1_c9 = shufps(first_tangent, first_tangent, 0xc9);
    let t1_d2 = shufps(first_tangent, first_tangent, 0xd2);
    let second_tangent = subps(mulps(t1_d2, n_c9), mulps(t1_c9, n_d2));
    let inv_count_register = [f32::from_bits(inv_count_bits), 0.0, 0.0, 0.0];
    let centre = mulps(
        shufps(inv_count_register, inv_count_register, 0),
        position_sum,
    );

    let row = schema;
    friction_row(
        e,
        row,
        second_tangent,
        centre,
        body_a,
        body_b,
        query,
        epsilon,
        atom + 0x1c,
    );
    friction_row(
        e,
        row.wrapping_add(0x30),
        first_tangent,
        centre,
        body_a,
        body_b,
        query,
        epsilon,
        atom + 0x24,
    );
    // The coupling of the two friction rows.
    let first_direction = load_vec(e, row);
    let second_direction = load_vec(e, row.wrapping_add(0x30));
    let first_mass = fld(e, row.wrapping_add(0x2c));
    let first_a = load_vec(e, row.wrapping_add(0x10));
    let first_b = load_vec(e, row.wrapping_add(0x20));
    let masses_a = inverse_masses(e, body_a);
    let masses_b = inverse_masses(e, body_b);
    let directions = mulps(second_direction, first_direction);
    let terms = addps(
        mulps(
            mulps(load_vec(e, row.wrapping_add(0x40)), first_a),
            masses_a,
        ),
        mulps(
            mulps(load_vec(e, row.wrapping_add(0x50)), first_b),
            masses_b,
        ),
    );
    let linear = addps(
        mulps(shufps(masses_a, masses_a, 0xff), directions),
        mulps(shufps(masses_b, masses_b, 0xff), directions),
    );
    let k = x87_load32(sum3(addps(terms, linear))[0].to_bits());
    let second_mass = fld(e, row.wrapping_add(0x5c));
    let (first_term, second_term, coupling) =
        pair_terms(k, fld(e, query + 0x24), second_mass, first_mass);
    fstp(e, row.wrapping_add(0x2c), first_term);
    fstp(e, row.wrapping_add(0x5c), second_term);
    let coupling = round_trip(coupling);
    // hkpConstraintQueryIn::m_invNumStepsTimesMicroSteps (Xbox PDB) +0x18.
    let scaled = round_trip(rounded(fld(e, query + 0x18) * x87_m32(friction_bits)));
    fstp(e, row.wrapping_add(0x60), coupling);
    e.mem.set_u32(row.wrapping_add(0x68), atom + 0x18);
    fstp(e, row.wrapping_add(0x64), scaled);
    let first = rounded(fld(e, row) + epsilon);
    fstp(e, row, first);
    e.mem.set_u8(row, 0x16);
    if count as i32 <= 1 {
        e.mem.set_u32(cursor, row.wrapping_add(0x70));
        return;
    }

    // hkpSimpleContactConstraintAtom::m_info.m_flags (Xbox PDB) +0x10; its bit 2 asks for the
    // average distance of the points from their centre, kept in the float at +0x14.
    if e.mem.u8(atom + 0x10) & 4 != 0 {
        let minimum = fld(e, MIN_RADIUS);
        loop {
            fstp(e, atom + 0x14, 0.0);
            let mut position = atom + 0x30;
            let mut remaining = count as i32 - 1;
            while remaining >= 0 {
                let total = fld(e, atom + 0x14);
                let offset = subps(load_vec(e, position), centre);
                let lengths = sum3(mulps(offset, offset));
                let length = sqrtss(lengths, lengths)[0];
                fstp(e, atom + 0x14, rounded(total + x87_m32(length.to_bits())));
                position = position.wrapping_add(0x20);
                remaining -= 1;
            }
            let average = round_trip(rounded(fld(e, atom + 0x14) * inv_count));
            fstp(e, atom + 0x14, average);
            if !parity_even(fcom_status(average, minimum)) {
                e.mem.set_u32(cursor, row.wrapping_add(0x70));
                return;
            }
            let flags = e.mem.u16(atom + 0x10) & 0xfffb;
            e.mem.set_u16(atom + 0x10, flags);
            // The exe tests the bit it has just cleared, so this never repeats.
            if e.mem.u8(atom + 0x10) & 4 == 0 {
                break;
            }
        }
    }

    // The twist row about the normal.
    let inverse_radius_bits = store_float(rounded(1.0 / fld(e, atom + 0x14)));
    let negated = xorps(normal, load_vec(e, SIGN_MASK));
    let twist = row.wrapping_add(0x60);
    let angular_a = rotate(e, body_a, normal);
    let virt_mass = fld(e, query + 0x24);
    store_vec(e, twist, angular_a);
    let angular_b = rotate(e, body_b, negated);
    let stored_a = load_vec(e, twist);
    store_vec(e, twist.wrapping_add(0x10), angular_b);
    let terms = addps(
        mulps(mulps(stored_a, stored_a), inverse_masses(e, body_a)),
        mulps(mulps(angular_b, angular_b), inverse_masses(e, body_b)),
    );
    let denominator_bits = store_float(rounded(x87_load32(sum3(terms)[0].to_bits()) + epsilon));
    fstp(
        e,
        twist.wrapping_add(0xc),
        rounded(virt_mass / x87_m32(denominator_bits)),
    );
    let rhs = rounded(fld(e, atom + 0x2c) * m32(e, query + 0x28));
    fstp(e, row.wrapping_add(0x7c), rhs);
    let scaled_mass = rounded(fld(e, twist.wrapping_add(0xc)) * x87_m32(inverse_radius_bits));
    fstp(e, twist.wrapping_add(0xc), scaled_mass);
    let radius_bits = store_float(fld(e, atom + 0x14));
    e.mem.set_u32(row.wrapping_add(0x8c), atom + 0x18);
    fstp(e, row.wrapping_add(0x80), coupling);
    fstp(e, row.wrapping_add(0x84), scaled);
    e.mem.set_u32(row.wrapping_add(0x88), radius_bits);
    let first = rounded(epsilon + m32(e, row));
    fstp(e, row, first);
    e.mem.set_u8(row, 0x17);
    e.mem.set_u32(cursor, row.wrapping_add(0x90));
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
