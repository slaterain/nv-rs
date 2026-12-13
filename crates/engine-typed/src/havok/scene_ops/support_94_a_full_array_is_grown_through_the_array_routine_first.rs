use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SCHEME_VECTORS: u32 = 0x10;
const SCHEME_VECTOR_COUNT: u32 = 0x14;
fn push_command_pair(e: &mut Engine, kit: Ptr, first: u32, second: u32) {
    let scheme = scheme_of(e, kit);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), first);
    let scheme = scheme_of(e, kit);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), second);
}
fn push_vector_from(e: &mut Engine, array: u32, source: u32) {
    make_room(e, array, 16);
    let lanes = load_lanes(e, source);
    store_pushed(e, array, lanes);
}
fn scheme_of(e: &Engine, kit: Ptr) -> u32 {
    e.mem.u32(kit.addr().wrapping_add(4))
}
const SCHEME_COMMANDS: u32 = 0x1c;
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
        e.mem.u32(address.wrapping_add(12)),
    ]
}
fn make_room(e: &mut Engine, array: u32, element_size: u32) {
    make_room_with(e, array, element_size, 0x10);
}
fn push_word(e: &mut Engine, array: u32, value: u32) {
    push_word_with(e, array, value, 0x10);
}
fn store_pushed(e: &mut Engine, array: u32, lanes: Lanes) {
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    store_lanes(e, data.wrapping_add(size.wrapping_shl(4)), lanes);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
type Lanes = [u32; 4];
fn make_room_with(e: &mut Engine, array: u32, element_size: u32, allocator_slot: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK;
    if e.mem.u32(array.wrapping_add(4)) == capacity {
        let allocator = e.mem.u32(router.wrapping_add(allocator_slot));
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}
fn push_word_with(e: &mut Engine, array: u32, value: u32, allocator_slot: u32) {
    make_room_with(e, array, 4, allocator_slot);
    let size = e.mem.u32(array.wrapping_add(4));
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array.wrapping_add(4), size.wrapping_add(1));
}
fn store_lanes(e: &mut Engine, address: u32, lanes: Lanes) {
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")),
            lane,
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const SCHEME_COUNT_A: u32 = 0x08;
const SCHEME_COUNT_B: u32 = 0x0c;
const SCHEME_SIZE: u32 = 0x04;
fn add_to(e: &mut Engine, address: u32, amount: u32) {
    let value = e.mem.u32(address);
    e.mem.set_u32(address, value.wrapping_add(amount));
}
fn add_costs(e: &mut Engine, scheme: u32, size: u32, a: u32, b: u32) {
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), a);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), b);
}
fn push_command(e: &mut Engine, kit: Ptr, command: u32) {
    let scheme = scheme_of(e, kit);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), command);
}
fn push_scheme_vector(e: &mut Engine, kit: Ptr, lanes: Lanes) -> u32 {
    let scheme = scheme_of(e, kit);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_lanes(e, scheme.wrapping_add(SCHEME_VECTORS), lanes);
    old
}
fn vector_with_fill(e: &Engine, x: u32, y: u32) -> Lanes {
    let fill = e.mem.u32(FILL_LANE);
    [x, y, fill, fill]
}
const FILL_LANE: u32 = 0x0101_1d78;
fn push_lanes(e: &mut Engine, array: u32, lanes: Lanes) {
    make_room(e, array, 16);
    store_pushed(e, array, lanes);
}
const COSINE_SECOND_LANE: u32 = 0x0101_6410;
const CRT_COSINE: u32 = 0x00ec_9f70;
fn stored_twice(value: f64) -> u32 {
    x87_quiet_bits(store_float(value))
}
const CRT_SINE: u32 = 0x00ec_a0a0;
fn push_object_command(
    e: &mut Engine,
    this: Ptr,
    command: u32,
    kind: u8,
    object: u32,
    size: u32,
) -> u32 {
    push_command_pair(e, this, command, u32::from(kind));
    let scheme = scheme_of(e, this);
    let count = e.mem.i32(scheme.wrapping_add(SCHEME_OBJECT_COUNT)) as f32;
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    let fill = e.mem.u32(FILL_LANE);
    let lanes = [count.to_bits(), fill, fill, fill];
    e.call(ADD_REFERENCE, &args![object]);
    let scheme = scheme_of(e, this);
    push_lanes(e, scheme.wrapping_add(SCHEME_VECTORS), lanes);
    let scheme = scheme_of(e, this);
    push_word(e, scheme.wrapping_add(SCHEME_OBJECTS), object);
    let scheme = scheme_of(e, this);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 3);
    old
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const SCHEME_OBJECTS: u32 = 0x34;
const SCHEME_OBJECT_COUNT: u32 = 0x38;
fn push_value_command(
    e: &mut Engine,
    this: Ptr,
    command: u32,
    kind: u8,
    value: f32,
    size: u32,
) -> u32 {
    push_command_pair(e, this, command, u32::from(kind));
    let fill = e.mem.u32(FILL_LANE);
    let lanes = [value.to_bits(), fill, fill, fill];
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 2);
    old
}
const SCHEME_WORDS: u32 = 0x28;
const NORMALISE_HALF: u32 = 0x0101_6248;
const NORMALISE_THREE: u32 = 0x0101_7718;
fn mulps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_mul(dest[lane], source[lane]))
}
fn normalised(v: Lanes, half: u32, three: u32, zero: u32) -> Lanes {
    let squares = mulps(v, v);
    let len2 = sse_add(squares[2], sse_add(squares[1], squares[0]));
    let r = rsqrt_estimate(f32::from_bits(len2)).to_bits();
    let product = sse_mul(sse_mul(len2, r), r);
    let correction = sse_sub(three, product);
    let scaled = sse_mul(sse_mul(half, r), correction);
    let scale = if f32::from_bits(len2) == f32::from_bits(zero) {
        0
    } else {
        scaled
    };
    mulps([scale; 4], v)
}
fn shufps(dest: Lanes, source: Lanes, imm: u8) -> Lanes {
    let pick = |from: Lanes, shift: u8| from[usize::from((imm >> shift) & 3)];
    [
        pick(dest, 0),
        pick(dest, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}
fn subps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_sub(dest[lane], source[lane]))
}
fn rsqrt_estimate(x: f32) -> f32 {
    engine_core::estimate::rsqrt(x)
}
fn sse_add(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a + b)
}
fn sse_mul(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a * b)
}
fn sse_sub(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a - b)
}
fn sse_lane(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
// Typed from 00d51890
pub fn a_full_array_is_grown_through_the_array_routine_first(
    e: &mut Engine,
    this: Ptr,
    vector: Ptr,
    index: u32,
) -> u32 {
    push_command_pair(e, this, 3, index);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vector.addr());
    e.mem
        .set_u8(this.addr().wrapping_add(index).wrapping_add(0x10), 1);
    old
}

// Typed from 00d51970
pub fn appends_command_four_and_flags_the_index(
    e: &mut Engine,
    this: Ptr,
    vector: Ptr,
    index: u32,
) -> u32 {
    push_command_pair(e, this, 4, index);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vector.addr());
    e.mem
        .set_u8(this.addr().wrapping_add(index).wrapping_add(0x13), 1);
    old
}

// Typed from 00d51a50
pub fn appends_command_five_and_flags_both_indices(
    e: &mut Engine,
    this: Ptr,
    vector: Ptr,
    index: u32,
) -> u32 {
    push_command_pair(e, this, 5, index);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vector.addr());
    e.mem
        .set_u8(this.addr().wrapping_add(index).wrapping_add(0x10), 1);
    e.mem
        .set_u8(this.addr().wrapping_add(index).wrapping_add(0x13), 1);
    old
}

// Typed from 00d51b30
pub fn appends_command_six_and_its_word(e: &mut Engine, this: Ptr, value: u32) {
    push_command_pair(e, this, 6, value);
    let scheme = scheme_of(e, this);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 1);
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), 0x30);
}

// Typed from 00d51bc0
pub fn appends_command_seven_and_three_costs(e: &mut Engine, this: Ptr) {
    push_command(e, this, 7);
    for _ in 0..3 {
        let scheme = scheme_of(e, this);
        add_costs(e, scheme, 0x30, 1, 1);
    }
}

// Typed from 00d51c30
pub fn appends_command_eight_and_three_vectors(e: &mut Engine, this: Ptr, vectors: Ptr) -> u32 {
    push_command(e, this, 8);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vectors.addr());
    for offset in [0x10, 0x20] {
        let scheme = scheme_of(e, this);
        push_vector_from(
            e,
            scheme.wrapping_add(SCHEME_VECTORS),
            vectors.addr().wrapping_add(offset),
        );
    }
    e.mem.set_u8(this.addr().wrapping_add(0x16), 1);
    old
}

// Typed from 00d51d40
pub fn appends_command_nine_and_three_vectors(e: &mut Engine, this: Ptr, vectors: Ptr) -> u32 {
    push_command(e, this, 9);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vectors.addr());
    for offset in [0x10, 0x20] {
        let scheme = scheme_of(e, this);
        push_vector_from(
            e,
            scheme.wrapping_add(SCHEME_VECTORS),
            vectors.addr().wrapping_add(offset),
        );
    }
    e.mem.set_u8(this.addr().wrapping_add(0x17), 1);
    old
}

// Typed from 00d51e50
pub fn appends_command_ten_and_flags_0x16(e: &mut Engine, this: Ptr) {
    push_command(e, this, 0xa);
    e.mem.set_u8(this.addr().wrapping_add(0x16), 1);
}

// Typed from 00d51ea0
pub fn appends_command_eleven_and_flags_0x17(e: &mut Engine, this: Ptr) {
    push_command(e, this, 0xb);
    e.mem.set_u8(this.addr().wrapping_add(0x17), 1);
}

// Typed from 00d51ef0
pub fn appends_command_twelve_and_two_costs(e: &mut Engine, this: Ptr, value: u32) {
    push_command_pair(e, this, 0xc, value);
    for _ in 0..2 {
        let scheme = scheme_of(e, this);
        add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), 1);
        add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), 1);
        add_to(e, scheme.wrapping_add(SCHEME_SIZE), 0x30);
    }
}

// Typed from 00d51f90
pub fn appends_command_thirteen_and_three_costs(e: &mut Engine, this: Ptr) {
    push_command(e, this, 0xd);
    for _ in 0..3 {
        let scheme = scheme_of(e, this);
        add_costs(e, scheme, 0x30, 1, 1);
    }
}

// Typed from 00d52000
pub fn appends_command_one_and_a_vector(e: &mut Engine, this: Ptr, vector: Ptr) -> u32 {
    push_command(e, this, 1);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vector.addr());
    e.mem.set_u8(this.addr().wrapping_add(0x18), 1);
    old
}

// Typed from 00d520a0
pub fn appends_command_two_and_a_vector(e: &mut Engine, this: Ptr, vector: Ptr) -> u32 {
    push_command(e, this, 2);
    let scheme = scheme_of(e, this);
    let old = e.mem.u32(scheme.wrapping_add(SCHEME_VECTOR_COUNT));
    push_vector_from(e, scheme.wrapping_add(SCHEME_VECTORS), vector.addr());
    e.mem.set_u8(this.addr().wrapping_add(0x19), 1);
    old
}

// Typed from 00d52140
pub fn takes_the_point_into_both_frames(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    point: Ptr,
) -> u32 {
    e.with_stack(0x20, |e, frame| {
        let (first_local, second_local) = (frame, frame.byte_add(0x10));
        typed_call!(FAMILY,0x00c7_f690, crate::havok::sdk::hkvector4::set_transformed_inverse_pos(e, first_local, Ptr::new(first.addr().wrapping_add(0xf0)), point));
        typed_call!(FAMILY,0x00c7_f690, crate::havok::sdk::hkvector4::set_transformed_inverse_pos(e, second_local, Ptr::new(second.addr().wrapping_add(0xf0)), point));
        let old = typed_call!(FAMILY,0x00d5_2000, crate::havok::scene_ops::support_94_a_full_array_is_grown_through_the_array_routine_first::appends_command_one_and_a_vector(e, this, first_local));
        typed_call!(FAMILY,0x00d5_20a0, crate::havok::scene_ops::support_94_a_full_array_is_grown_through_the_array_routine_first::appends_command_two_and_a_vector(e, this, second_local));
        e.mem.set_u8(this.addr().wrapping_add(0x18), 1);
        e.mem.set_u8(this.addr().wrapping_add(0x19), 1);
        old
    })
}

// Typed from 00d522b0
pub fn pushes_two_floats_and_the_fill(e: &mut Engine, this: Ptr, kind: u8, x: f32, y: f32) -> u32 {
    push_command_pair(e, this, 0x11, u32::from(kind));
    let lanes = vector_with_fill(e, x.to_bits(), y.to_bits());
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_costs(e, scheme, 0x30, 1, 1);
    old
}

// Typed from 00d523b0
pub fn pushes_the_cosine_and_the_constants(e: &mut Engine, this: Ptr, kind: u8, angle: f32) -> u32 {
    push_command_pair(e, this, 0x12, u32::from(kind));
    let cosine = e
        .call(CRT_COSINE, &args![x87_load32(angle.to_bits())])
        .f64();
    let second = e.mem.u32(COSINE_SECOND_LANE);
    let lanes = vector_with_fill(e, stored_twice(cosine), second);
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_costs(e, scheme, 0x30, 1, 1);
    old
}

// Typed from 00d524d0
pub fn pushes_both_sines_in_the_exe_order(
    e: &mut Engine,
    this: Ptr,
    first_kind: u8,
    second_kind: u8,
    first_angle: f32,
    second_angle: f32,
) -> u32 {
    let scheme = scheme_of(e, this);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), 0x13);
    push_command_pair(e, this, u32::from(first_kind), u32::from(second_kind));
    let second_sine = e
        .call(CRT_SINE, &args![x87_load32(second_angle.to_bits())])
        .f64();
    let second = stored_twice(second_sine);
    let first_sine = e
        .call(CRT_SINE, &args![x87_load32(first_angle.to_bits())])
        .f64();
    let first = stored_twice(first_sine);
    let lanes = vector_with_fill(e, first, second);
    let old = push_scheme_vector(e, this, lanes);
    let scheme = scheme_of(e, this);
    add_costs(e, scheme, 0x30, 1, 1);
    old
}

// Typed from 00d52640
pub fn keeps_the_object_and_takes_a_reference(
    e: &mut Engine,
    this: Ptr,
    kind: u8,
    object: u32,
) -> u32 {
    push_object_command(e, this, 0xe, kind, object, 0x40)
}

// Typed from 00d52790
pub fn keeps_the_object_and_takes_a_reference_ov2(
    e: &mut Engine,
    this: Ptr,
    kind: u8,
    object: u32,
) -> u32 {
    push_object_command(e, this, 0xf, kind, object, 0x50)
}

// Typed from 00d528e0
pub fn pushes_a_float_and_the_fill(e: &mut Engine, this: Ptr, kind: u8, value: f32) -> u32 {
    push_value_command(e, this, 0x14, kind, value, 0x30)
}

// Typed from 00d529e0
pub fn pushes_a_float_and_the_fill_ov2(e: &mut Engine, this: Ptr, kind: u8, value: f32) -> u32 {
    push_value_command(e, this, 0x15, kind, value, 0x40)
}

// Typed from 00d52ae0
pub fn counts_up_and_pushes_a_float(e: &mut Engine, this: Ptr, value: f32) -> u32 {
    let scheme = scheme_of(e, this);
    add_to(e, this.addr().wrapping_add(8), 1);
    push_word(e, scheme.wrapping_add(SCHEME_COMMANDS), 0x16);
    let fill = e.mem.u32(FILL_LANE);
    let lanes = [value.to_bits(), fill, fill, fill];
    push_scheme_vector(e, this, lanes)
}

// Typed from 00d52ba0
pub fn counts_down_and_appends_command_23(e: &mut Engine, this: Ptr) {
    let value = e.mem.u32(this.addr().wrapping_add(8));
    e.mem
        .set_u32(this.addr().wrapping_add(8), value.wrapping_sub(1));
    push_command(e, this, 0x17);
}

// Typed from 00d52be0
pub fn keeps_the_word_between_two_commands(e: &mut Engine, this: Ptr, word: u32, command: u32) {
    push_command(e, this, 0x18);
    let scheme = scheme_of(e, this);
    push_word(e, scheme.wrapping_add(SCHEME_WORDS), word);
    push_command(e, this, command);
}

// Typed from 00d52ca0
pub fn appends_the_end_marker(e: &mut Engine, this: Ptr) {
    push_command(e, this, 0);
}

// Typed from 00d52ce0
pub fn normalises_four_vectors_and_crosses_two_pairs(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) {
    let at = this.addr();
    let first_raw = load_lanes(e, first.addr());
    store_lanes(e, at.wrapping_add(0x20), first_raw);
    let first_copy = load_lanes(e, at.wrapping_add(0x20));
    let zero = e.mem.u32(FILL_LANE);
    let half = e.mem.u32(NORMALISE_HALF);
    let three = e.mem.u32(NORMALISE_THREE);
    let result = normalised(first_copy, half, three, zero);
    store_lanes(e, at.wrapping_add(0x20), result);

    let third_raw = load_lanes(e, third.addr());
    store_lanes(e, at.wrapping_add(0x30), third_raw);
    let third_copy = load_lanes(e, at.wrapping_add(0x30));
    let result = normalised(third_copy, half, three, zero);
    store_lanes(e, at.wrapping_add(0x30), result);

    // Cross product of the raw first (a) and third (b) vectors.
    let a = load_lanes(e, first.addr());
    let b = load_lanes(e, third.addr());
    let a_zxy = shufps(a, a, 0xd2);
    let b_yzx = shufps(b, b, 0xc9);
    let positive = mulps(b_yzx, a_zxy);
    let b_zxy = shufps(b, b, 0xd2);
    let a_yzx = shufps(a, a, 0xc9);
    let negative = mulps(b_zxy, a_yzx);
    store_lanes(e, at.wrapping_add(0x40), subps(negative, positive));

    let second_raw = load_lanes(e, second.addr());
    store_lanes(e, at.wrapping_add(0x50), second_raw);
    let second_copy = load_lanes(e, at.wrapping_add(0x50));
    let result = normalised(second_copy, half, three, zero);
    store_lanes(e, at.wrapping_add(0x50), result);

    let fourth_raw = load_lanes(e, fourth.addr());
    store_lanes(e, at.wrapping_add(0x60), fourth_raw);
    let fourth_copy = load_lanes(e, at.wrapping_add(0x60));
    let result = normalised(fourth_copy, half, three, zero);
    store_lanes(e, at.wrapping_add(0x60), result);

    // Cross product of the raw second (a) and fourth (b) vectors.
    let a = load_lanes(e, second.addr());
    let b = load_lanes(e, fourth.addr());
    let a_yzx = shufps(a, a, 0xc9);
    let b_zxy = shufps(b, b, 0xd2);
    let first_product = mulps(a_yzx, b_zxy);
    let a_zxy = shufps(a, a, 0xd2);
    let b_yzx = shufps(b, b, 0xc9);
    let second_product = mulps(a_zxy, b_yzx);
    store_lanes(
        e,
        at.wrapping_add(0x70),
        subps(first_product, second_product),
    );
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
