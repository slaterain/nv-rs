use super::{addps, load_vec_wrapping as load_vec, mulps, store_vec_wrapping as store_vec, subps};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LINEAR_BUILD_JACOBIAN: u32 = 0x00dc_f280;

type Vec4 = [f32; 4];

fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}

fn combine_columns(columns: [Vec4; 3], v: Vec4) -> Vec4 {
    let by_x = mulps(shufps(v, v, 0x00), columns[0]);
    let by_y = mulps(shufps(v, v, 0x55), columns[1]);
    let sum = addps(by_x, by_y);
    let by_z = mulps(shufps(v, v, 0xaa), columns[2]);
    addps(sum, by_z)
}
fn load_columns(e: &Engine, address: u32) -> [Vec4; 3] {
    [
        load_vec(e, address),
        load_vec(e, address.wrapping_add(0x10)),
        load_vec(e, address.wrapping_add(0x20)),
    ]
}
fn transform_point(e: &Engine, columns_address: u32, v: Vec4) -> Vec4 {
    let c1 = load_vec(e, columns_address.wrapping_add(0x10));
    let c0 = load_vec(e, columns_address);
    let by_y = mulps(shufps(v, v, 0x55), c1);
    let by_x = mulps(shufps(v, v, 0x00), c0);
    let sum = addps(by_y, by_x);
    let c2 = load_vec(e, columns_address.wrapping_add(0x20));
    let by_z = mulps(shufps(v, v, 0xaa), c2);
    let translation = load_vec(e, columns_address.wrapping_add(0x30));
    let tail = addps(by_z, translation);
    addps(sum, tail)
}
const ANGULAR_BUILD_JACOBIAN: u32 = 0x00dc_ee80;
const AXIS_OFFSETS: u32 = 0x010d_33c0;
const SIGN_MASK: u32 = 0x010c_44d0;
// Typed from 00d6c030
pub fn axis_info_takes_the_pivots_and_the_axis_the_index_byte_picks(
    e: &mut Engine,
    ecx: u32,
    eax: u32,
    index_holder: u32,
    second: u32,
    third: u32,
) {
    let pivot_first = load_vec(e, ecx.wrapping_add(0x30));
    let k = u32::from(e.mem.u8(index_holder.wrapping_add(2)));
    let pivot_second = load_vec(e, eax.wrapping_add(0x30));
    let axis = load_vec(e, (k << 4).wrapping_add(eax));
    e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame, pivot_first);
        store_vec(e, frame + 0x10, pivot_second);
        store_vec(e, frame + 0x20, axis);
        e.call(LINEAR_BUILD_JACOBIAN, &args![frame, second, third]);
    });
}

// Typed from 00d6c080
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn cross_product_builder_combines_the_two_crosses_with_the_scale(
    e: &mut Engine,
    ecx: u32,
    edx: u32,
    edi: u32,
    first: u32,
    second: u32,
    numerator_scale: f32,
    scale: f32,
) {
    let edx_vector = load_vec(e, edx);
    let reciprocal = rounded(1.0 / x87_load32(numerator_scale.to_bits()));
    let scaled = rounded(reciprocal * x87_m32(scale.to_bits()));
    // The frame the exe addresses from its stack pointer after `PUSH ESI`: 0x70 bytes.
    e.with_stack(0x70, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0xc, store_float(scaled));
        let scalar = [e.mem.f32(frame + 0xc), 0.0, 0.0, 0.0];
        store_vec(e, frame + 0x10, scalar);
        let delta = subps(load_vec(e, ecx), edx_vector);
        store_vec(e, edi, delta);
        let second_axis = load_vec(e, first.wrapping_add(0x40));
        store_vec(e, frame + 0x40, delta);
        let between = subps(load_vec(e, edx), second_axis);
        let third_axis = load_vec(e, second.wrapping_add(0x40));
        store_vec(e, frame + 0x60, between);
        let from_ecx = subps(load_vec(e, ecx), third_axis);
        store_vec(e, frame + 0x30, from_ecx);
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(frame + 0x50),
                Ptr::new(first.wrapping_add(0x50)),
                Ptr::new(first.wrapping_add(0x20))
            )
        );
        typed_call!(
            FAMILY,
            0x004b_4ab0,
            crate::havok::maths::rows_times_vector(
                e,
                Ptr::new(frame + 0x20),
                Ptr::new(second.wrapping_add(0x50)),
                Ptr::new(second.wrapping_add(0x20))
            )
        );
        let second_result = load_vec(e, frame + 0x20);
        let scalar = load_vec(e, frame + 0x10);
        let factor = shufps(scalar, scalar, 0x00);
        let q = load_vec(e, frame + 0x30);
        let q_yzx = shufps(q, q, 0xd2);
        let mut product = mulps(shufps(second_result, second_result, 0xc9), q_yzx);
        let mut other = shufps(second_result, second_result, 0xd2);
        let first_result = load_vec(e, frame + 0x50);
        let q_zxy = shufps(q, q, 0xc9);
        other = mulps(other, q_zxy);
        let z = load_vec(e, frame + 0x60);
        other = subps(other, product);
        let z_yzx = shufps(z, z, 0xd2);
        product = mulps(shufps(first_result, first_result, 0xc9), z_yzx);
        let mut other_two = shufps(first_result, first_result, 0xd2);
        let z_zxy = shufps(z, z, 0xc9);
        other_two = mulps(other_two, z_zxy);
        other = mulps(other, factor);
        let kept = load_vec(e, frame + 0x40);
        other = addps(other, kept);
        other_two = subps(other_two, product);
        other_two = mulps(other_two, factor);
        other = subps(other, other_two);
        store_vec(e, edi, other);
    });
}

// Typed from 00d6c1d0
pub fn transform_product_scales_the_columns_and_adds_the_translation(
    e: &mut Engine,
    esi: u32,
    edi: u32,
    result: u32,
) {
    let columns = load_columns(e, esi);
    let mut source = edi.wrapping_add(0x30);
    let delta = result.wrapping_sub(edi);
    for _ in 0..4 {
        let v = load_vec(e, source);
        let out = combine_columns(columns, v);
        store_vec(e, delta.wrapping_add(source), out);
        source = source.wrapping_sub(0x10);
    }
    let translation = load_vec(e, result.wrapping_add(0x30));
    let left_translation = load_vec(e, esi.wrapping_add(0x30));
    store_vec(
        e,
        result.wrapping_add(0x30),
        addps(left_translation, translation),
    );
}

// Typed from 00d6c240
pub fn two_transforms_of_four_vectors_each_with_translations_added(
    e: &mut Engine,
    ecx: u32,
    source: u32,
    object: u32,
    second_destination: u32,
) {
    let columns_address = e.mem.u32(object.wrapping_add(0x38));
    let columns = load_columns(e, columns_address);
    let destination_translation = ecx.wrapping_add(0x30);
    let mut destination = destination_translation;
    let mut read = source.wrapping_add(0x40);
    for _ in 0..4 {
        let v = load_vec(e, read);
        store_vec(e, destination, combine_columns(columns, v));
        read = read.wrapping_sub(0x10);
        destination = destination.wrapping_sub(0x10);
    }
    let translation = load_vec(e, destination_translation);
    let columns_translation = load_vec(e, columns_address.wrapping_add(0x30));
    store_vec(
        e,
        destination_translation,
        addps(columns_translation, translation),
    );

    let columns_address = e.mem.u32(object.wrapping_add(0x3c));
    let columns = load_columns(e, columns_address);
    let destination_translation = second_destination.wrapping_add(0x30);
    let mut destination = destination_translation;
    let mut read = source.wrapping_add(0x80);
    for _ in 0..4 {
        let v = load_vec(e, read);
        store_vec(e, destination, combine_columns(columns, v));
        read = read.wrapping_sub(0x10);
        destination = destination.wrapping_sub(0x10);
    }
    let translation = load_vec(e, destination_translation);
    let columns_translation = load_vec(e, columns_address.wrapping_add(0x30));
    store_vec(
        e,
        destination_translation,
        addps(columns_translation, translation),
    );
}

// Typed from 00d6c320
pub fn point_transform_scales_adds_the_translation_and_stores_at_plus_0x30(
    e: &mut Engine,
    ecx: u32,
    edx: u32,
    first_destination: u32,
    second_destination: u32,
) {
    let v = load_vec(e, edx.wrapping_add(0x10));
    let transform = e.mem.u32(ecx.wrapping_add(0x38));
    let result = transform_point(e, transform, v);
    store_vec(e, first_destination.wrapping_add(0x30), result);
    let v = load_vec(e, edx.wrapping_add(0x20));
    let transform = e.mem.u32(ecx.wrapping_add(0x3c));
    let result = transform_point(e, transform, v);
    store_vec(e, second_destination.wrapping_add(0x30), result);
}

// Typed from 00d6c3c0
pub fn two_column_passes_read_the_second_pointer_after_the_first_pass(
    e: &mut Engine,
    esi: u32,
    edx: u32,
    edi: u32,
    second_destination: u32,
) {
    let columns_address = e.mem.u32(esi.wrapping_add(0x38));
    let columns = load_columns(e, columns_address);
    let mut destination = edx.wrapping_add(0x30);
    let mut read = edi.wrapping_add(0x40);
    for _ in 0..4 {
        let v = load_vec(e, read);
        store_vec(e, destination, combine_columns(columns, v));
        read = read.wrapping_sub(0x10);
        destination = destination.wrapping_sub(0x10);
    }
    let columns_address = e.mem.u32(esi.wrapping_add(0x3c));
    let columns = load_columns(e, columns_address);
    let mut destination = second_destination.wrapping_add(0x30);
    let mut read = edi.wrapping_add(0x70);
    for _ in 0..4 {
        let v = load_vec(e, read);
        store_vec(e, destination, combine_columns(columns, v));
        read = read.wrapping_sub(0x10);
        destination = destination.wrapping_sub(0x10);
    }
}

// Typed from 00d6c470
pub fn angular_info_calls_twice_with_the_next_axes_and_the_flipped_one(
    e: &mut Engine,
    eax: u32,
    ecx: u32,
    esi: u32,
    first: u32,
    second: u32,
) {
    let k = u32::from(e.mem.u8(eax.wrapping_add(2)));
    let b = u32::from(e.mem.u8(AXIS_OFFSETS + 2 + k));
    let a = u32::from(e.mem.u8(AXIS_OFFSETS + 1 + k));
    let own_axis = load_vec(e, (k << 4).wrapping_add(ecx));
    e.with_stack(0x38, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame + 8, own_axis);
        let next = load_vec(e, a.wrapping_add(esi));
        store_vec(e, frame + 0x28, next);
        let after = load_vec(e, b.wrapping_add(esi));
        store_vec(e, frame + 0x18, after);
        e.call(ANGULAR_BUILD_JACOBIAN, &args![frame + 8, first, second]);
        let after = load_vec(e, b.wrapping_add(esi));
        let next = load_vec(e, a.wrapping_add(esi));
        store_vec(e, frame + 0x28, after);
        let mask: Vec4 = std::array::from_fn(|lane| {
            e.mem
                .f32(SIGN_MASK + 4 * u32::try_from(lane).expect("index fits in a game word"))
        });
        let flipped: Vec4 =
            std::array::from_fn(|lane| f32::from_bits(mask[lane].to_bits() ^ next[lane].to_bits()));
        store_vec(e, frame + 0x18, flipped);
        e.call(ANGULAR_BUILD_JACOBIAN, &args![frame + 8, first, second]);
    });
}

// Typed from 00d6c500
pub fn angular_loop_runs_once_per_axis_and_not_at_all_for_a_zero_count(
    e: &mut Engine,
    edi: u32,
    first: u32,
    base_first: u32,
    base_second: u32,
    third: u32,
) {
    let count = u32::from(e.mem.u8(edi.wrapping_add(3)));
    let mut k = u32::from(e.mem.u8(edi.wrapping_add(2)));
    let end = count.wrapping_add(k);
    if (k as i32) >= (end as i32) {
        return;
    }
    e.with_stack(0x38, |e, frame| {
        let frame = frame.addr();
        loop {
            let offset_zero = u32::from(e.mem.u8(AXIS_OFFSETS + k));
            let vector_zero = load_vec(e, offset_zero.wrapping_add(base_first));
            let offset_one = u32::from(e.mem.u8(AXIS_OFFSETS + 1 + k));
            let offset_two = u32::from(e.mem.u8(AXIS_OFFSETS + 2 + k));
            store_vec(e, frame + 0x18, vector_zero);
            let vector_one = load_vec(e, offset_one.wrapping_add(base_first));
            store_vec(e, frame + 8, vector_one);
            let vector_two = load_vec(e, offset_two.wrapping_add(base_second));
            store_vec(e, frame + 0x28, vector_two);
            e.call(ANGULAR_BUILD_JACOBIAN, &args![frame + 8, first, third]);
            let end = u32::from(e.mem.u8(edi.wrapping_add(3)))
                .wrapping_add(u32::from(e.mem.u8(edi.wrapping_add(2))));
            k = k.wrapping_add(1);
            if (k as i32) >= (end as i32) {
                break;
            }
        }
    });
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
