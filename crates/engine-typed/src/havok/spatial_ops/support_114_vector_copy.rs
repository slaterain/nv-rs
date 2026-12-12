use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copied_word(bits: u32) -> u32 {
    x87_quiet_bits(bits)
}
fn vector_operator(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    op: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> Ptr {
    e.with_stack(0x10, |e, temporary| {
        copy_words(e, temporary.addr(), this.addr());
        let changed = op(e, temporary);
        copy_words(e, result.addr(), changed.addr());
    });
    result
}
fn copy_words(e: &mut Engine, to: u32, from: u32) {
    for index in 0..4u32 {
        let word = e.mem.u32(from.wrapping_add(4 * index));
        e.mem.set_u32(to.wrapping_add(4 * index), word);
    }
}
const CRT_CEIL: u32 = 0x00ec_9e10;
const CRT_SQRT: u32 = 0x00ec_6040;
// Typed from 00e53180
pub fn vector_copy(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for index in 0..4u32 {
        let bits = e.mem.u32(source.addr().wrapping_add(4 * index));
        e.mem
            .set_u32(this.addr().wrapping_add(4 * index), copied_word(bits));
    }
    this
}

// Typed from 00e53260
pub fn vector_sum_into_a_result(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    vector_operator(e, this, result, |e, temporary| {
        e.call(0x00e5_31a0, &args![temporary, other]).ptr::<()>()
    })
}

// Typed from 00e532b0
pub fn vector_difference_into_a_result(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    vector_operator(e, this, result, |e, temporary| {
        e.call(0x00e5_31d0, &args![temporary, other]).ptr::<()>()
    })
}

// Typed from 00e53300
pub fn vector_times_scalar_into_a_result(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    scalar: f32,
) -> Ptr {
    vector_operator(e, this, result, |e, temporary| {
        e.call(
            0x00e5_3200,
            &args![temporary, f32::from_bits(copied_word(scalar.to_bits()))],
        )
        .ptr::<()>()
    })
}

// Typed from 00e53350
pub fn vector_over_scalar_into_a_result(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    scalar: f32,
) -> Ptr {
    vector_operator(e, this, result, |e, temporary| {
        e.call(
            0x00e5_3230,
            &args![temporary, f32::from_bits(copied_word(scalar.to_bits()))],
        )
        .ptr::<()>()
    })
}

// Typed from 00e533a0
pub fn scalar_times_vector(e: &mut Engine, result: Ptr, scalar: f32, vector: Ptr) -> Ptr {
    // FLD/FSTP of the scalar into the call's argument slot quiets a signalling NaN.
    let scalar = f32::from_bits(copied_word(scalar.to_bits()));
    typed_call!(
        FAMILY,
        0x00e5_3300,
        crate::havok::spatial_ops::support_114_vector_copy::vector_times_scalar_into_a_result(
            e, vector, result, scalar
        )
    )
    .cast::<()>();
    result
}

// Typed from 00e534c0
pub fn vector_ceiling_calls_the_crt_from_the_last_component(
    e: &mut Engine,
    this: Ptr,
    destination: Ptr,
) -> Ptr {
    let mut rounded = [0.0f32; 4];
    for index in (0..4u32).rev() {
        let component = e.mem.u32(this.addr().wrapping_add(4 * index));
        let answer = e.call(CRT_CEIL, &args![x87_load32(component)]).f64();
        rounded[index as usize] = f32::from_bits(copied_word(store_float(answer)));
    }
    typed_call!(FAMILY,0x00e5_3160, crate::havok::utility_ops::support_114_vector_set_stores_the_four_components_and_quiets_nans::vector_set_stores_the_four_components_and_quiets_nans(e, destination, rounded[0], rounded[1], rounded[2], rounded[3]));
    destination
}

// Typed from 00e53580
pub fn component_value(e: &mut Engine, this: Ptr, index: i32) -> f32 {
    let bits = e
        .mem
        .u32(this.addr().wrapping_add((index as u32).wrapping_mul(4)));
    f32::from_bits(copied_word(bits))
}

// Typed from 00e53590
pub fn component_address(_e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    Ptr::new(this.addr().wrapping_add((index as u32).wrapping_mul(4)))
}

// Typed from 00e54ad0
pub fn squared_length(e: &mut Engine, this: Ptr) -> f32 {
    e.call(0x00e5_35a0, &args![this, this]).f32()
}

// Typed from 00e54ae0
pub fn length_uses_the_crt_square_root(e: &mut Engine, this: Ptr) -> f32 {
    let squared = typed_call!(
        FAMILY,
        0x00e5_4ad0,
        crate::havok::spatial_ops::support_114_vector_copy::squared_length(e, this)
    );
    let root = e
        .call(CRT_SQRT, &args![x87_load32(squared.to_bits())])
        .f64();
    f32::from_bits(copied_word(store_float(root)))
}

// Typed from 00e54b00
pub fn normalised_vector(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let length = typed_call!(
        FAMILY,
        0x00e5_4ae0,
        crate::havok::spatial_ops::support_114_vector_copy::length_uses_the_crt_square_root(
            e, this
        )
    );
    typed_call!(
        FAMILY,
        0x00e5_3350,
        crate::havok::spatial_ops::support_114_vector_copy::vector_over_scalar_into_a_result(
            e,
            this,
            result,
            f32::from_bits(copied_word(length.to_bits()))
        )
    )
    .cast::<()>();
    result
}

// Typed from 00e54b20
pub fn distance_of_two_vectors(e: &mut Engine, first: Ptr, second: Ptr) -> f32 {
    e.with_stack(0x10, |e, difference| {
        typed_call!(
            FAMILY,
            0x00e5_32b0,
            crate::havok::spatial_ops::support_114_vector_copy::vector_difference_into_a_result(
                e, first, difference, second
            )
        )
        .cast::<()>();
        typed_call!(
            FAMILY,
            0x00e5_4ae0,
            crate::havok::spatial_ops::support_114_vector_copy::length_uses_the_crt_square_root(
                e, difference
            )
        )
    })
}

// Typed from 00e54ba0
pub fn distance_with_the_difference_reversed(e: &mut Engine, first: Ptr, second: Ptr) -> f32 {
    e.with_stack(0x10, |e, difference| {
        typed_call!(
            FAMILY,
            0x00e5_32b0,
            crate::havok::spatial_ops::support_114_vector_copy::vector_difference_into_a_result(
                e, second, difference, first
            )
        )
        .cast::<()>();
        typed_call!(
            FAMILY,
            0x00e5_4ae0,
            crate::havok::spatial_ops::support_114_vector_copy::length_uses_the_crt_square_root(
                e, difference
            )
        )
    })
}

// Typed from 00e54bd0
pub fn next_changed_knot(e: &mut Engine, start: i32, table: Ptr, limit: i32) -> i32 {
    let mut index = start;
    e.with_stack(0x10, |e, flag| {
        e.call(0x00e5_48f0, &args![flag, index, table, limit])
            .ptr::<()>();
        while e.mem.u8(flag.addr()) == 0 {
            index = index.wrapping_add(1);
            e.call(0x00e5_48f0, &args![flag, index, table, limit])
                .ptr::<()>();
        }
    });
    index
}

// Typed from 00e54c10
pub fn remove_a_word_from_an_array(e: &mut Engine, index: i32, array: Ptr) {
    let count_slot = array.addr().wrapping_add(4);
    let count = e.mem.u32(count_slot).wrapping_sub(1);
    e.mem.set_u32(count_slot, count);
    let data = e.mem.u32(array.addr());
    let bytes = count.wrapping_sub(index as u32).wrapping_mul(4) as i32;
    let mut destination = data.wrapping_add((index as u32).wrapping_mul(4));
    if bytes > 0 {
        for _ in 0..=((bytes as u32).wrapping_sub(1) >> 2) {
            let word = e.mem.u32(destination.wrapping_add(4));
            e.mem.set_u32(destination, word);
            destination = destination.wrapping_add(4);
        }
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
