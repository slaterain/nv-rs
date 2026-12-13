//! Shared drawing operations for the Havok constraint display.
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::{rsqrt_estimate, x87_load32, x87_m32, x87_quiet_bits};

fn mul(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn add_lanes(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] + b[lane])
}

const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const MINUS_TENTH: u32 = 0x0106_b170;
const TENTH: u32 = 0x0101_ffa0;
fn along(e: &Engine, f: u32, scalar: u32, centre: [f32; 4]) -> [f32; 4] {
    add_lanes(
        mul(broadcast(f32::from_bits(scalar)), load(e, f + 0x40)),
        centre,
    )
}
fn drawing_scale(e: &Engine, me: u32) -> f64 {
    let product = float_product(e, me + 0x1c, me);
    x87_load32(store_float(product))
}
type Lanes = [f32; 4];
fn broadcast(value: f32) -> Lanes {
    [value; 4]
}
fn copied_float(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}
fn float_product(e: &Engine, first: u32, second: u32) -> f64 {
    rounded(x87_load32(e.mem.u32(first)) * x87_m32(e.mem.u32(second)))
}
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("one of four lanes")))
    })
}
fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("one of four lanes")),
            *value,
        );
    }
}
const HALF_DOUBLE: u32 = 0x0101_1588;
// Typed from 00de71d0
pub fn draw_axis_marks(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0x70),
                Ptr::new(f + 0xb0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0x70),
                Ptr::new(data.wrapping_add(0x90))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0xb0),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                me + 0x50,
                0xffff_0000u32,
                first_word,
                second_word
            ],
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x60),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x60))
            )
        );
        // The line along V through P.
        let scale = drawing_scale(e, me);
        let direction = load(e, f + 0x60);
        let point = load(e, me + 0x50);
        let minus_half = store_float(rounded(e.mem.f64(MINUS_HALF_DOUBLE) * scale));
        let half = store_float(rounded(scale * e.mem.f64(HALF_DOUBLE)));
        store(
            e,
            f + 0x30,
            add_lanes(mul(broadcast(f32::from_bits(minus_half)), direction), point),
        );
        store(
            e,
            f + 0x40,
            add_lanes(mul(broadcast(f32::from_bits(half)), direction), point),
        );
        e.vcall(
            display_handler,
            0x24,
            &args![f + 0x30, f + 0x40, 0xff00_8000u32, first_word, second_word],
        );
        // The pairs of marks along W.
        let second_mark = copied_float(e, data.wrapping_add(0xa4));
        let first_mark = copied_float(e, data.wrapping_add(0xa8));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x40),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x70))
            )
        );
        for mark in [first_mark, second_mark] {
            let scale = drawing_scale(e, me);
            let direction = load(e, f + 0x60);
            let across = load(e, f + 0x40);
            let point = load(e, me + 0x50);
            let long = store_float(rounded(e.mem.f64(TENTH) * scale));
            let short = store_float(rounded(scale * e.mem.f64(MINUS_TENTH)));
            let centre = add_lanes(mul(broadcast(f32::from_bits(mark)), direction), point);
            store(
                e,
                f + 0x30,
                add_lanes(mul(broadcast(f32::from_bits(long)), across), centre),
            );
            store(
                e,
                f + 0x50,
                add_lanes(mul(broadcast(f32::from_bits(short)), across), centre),
            );
            e.vcall(
                display_handler,
                0x24,
                &args![f + 0x30, f + 0x50, 0xffff_ffffu32, first_word, second_word],
            );
        }
        // The two lines of the other vectors.
        for (vector, rotation, colour, anchor) in [
            (0x110u32, me + 0x90, 0xffff_ff00u32, me + 0x50),
            (0xd0, me + 0x60, 0xff00_00ff, me + 0x40),
        ] {
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(f + 0x40),
                    Ptr::new(rotation),
                    Ptr::new(data.wrapping_add(vector))
                )
            );
            let scale = drawing_scale(e, me);
            let anchor_point = load(e, anchor);
            let minus_half = store_float(rounded(e.mem.f64(MINUS_HALF_DOUBLE) * scale));
            let half = store_float(rounded(scale * e.mem.f64(HALF_DOUBLE)));
            store(e, f + 0x50, along(e, f, minus_half, anchor_point));
            store(e, f + 0x30, along(e, f, half, anchor_point));
            e.vcall(
                display_handler,
                0x24,
                &args![f + 0x50, f + 0x30, colour, first_word, second_word],
            );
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
struct Normaliser {
    zero: f32,
    three: f32,
    half: f32,
}
impl Normaliser {
    fn read(e: &Engine) -> Self {
        Normaliser {
            zero: e.mem.f32(ZERO),
            three: e.mem.f32(THREE),
            half: e.mem.f32(HALF),
        }
    }

    /// The scale that makes a vector of squared length `squared` a unit vector: `(half * r) *
    /// (three - (squared * r) * r)` for the estimate `r`, or `0.0` when `squared == zero`
    /// (`CMPEQSS` then `ANDNPS`; a NaN is never equal).
    fn scale(&self, squared: f32) -> f32 {
        let r = rsqrt_estimate(squared);
        let value = (self.half * r) * (self.three - (squared * r) * r);
        if squared == self.zero {
            0.0
        } else {
            value
        }
    }
}
const ORIGIN: u32 = 0x0126_7e30;
fn cross(first: Lanes, second: Lanes) -> Lanes {
    sub(
        mul(rotate_up(second), rotate_down(first)),
        mul(rotate_down(second), rotate_up(first)),
    )
}
fn draw_arrows(e: &mut Engine, me: u32, frame: u32, first_word: u32, second_word: u32) {
    let f = frame;
    let arrow_scale = pushed_float(float_product(e, me + 0x1c, me + 0xc));
    typed_call!(
        FAMILY,
        0x00e1_0d50,
        crate::havok::link_ops::hkpprimitivedrawer::hkp_primitive_drawer_display_arrow(
            e,
            Ptr::new(me + 0xc0),
            Ptr::new(me + 0x50),
            Ptr::new(f + 0x80),
            Ptr::new(f + 0x70),
            0xff00_8000u32,
            f32::from_bits(arrow_scale),
            first_word,
            second_word
        )
    );
    let arrow_scale = pushed_float(float_product(e, me + 0x1c, me + 0xc));
    let yellow = typed_call!(
        FAMILY,
        0x00ca_bb00,
        crate::havok::dispatch_ops::hkcolor::hk_color_rgb_from_chars(
            e, 0xffu32, 0xffu32, 0u32, 0xffu32
        )
    );
    typed_call!(
        FAMILY,
        0x00e1_0d50,
        crate::havok::link_ops::hkpprimitivedrawer::hkp_primitive_drawer_display_arrow(
            e,
            Ptr::new(me + 0xc0),
            Ptr::new(me + 0x40),
            Ptr::new(f + 0xc0),
            Ptr::new(f + 0x90),
            yellow,
            f32::from_bits(arrow_scale),
            first_word,
            second_word
        )
    );
}
fn show_limit_shapes(
    e: &mut Engine,
    me: u32,
    frame: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let f = frame;
    new_stack_array(e, f + 0x40);
    new_stack_array(e, f + 0x20);
    new_stack_array(e, f + 0x30);
    reserve_pointers(e, f + 0x40, 1);
    e.mem.set_u32(f + 0x44, 1);
    reserve_pointers(e, f + 0x30, 1);
    e.mem.set_u32(f + 0x34, 1);
    reserve_pointers(e, f + 0x20, 2);
    let first_data = e.mem.u32(f + 0x40);
    e.mem.set_u32(f + 0x24, 2);
    e.mem.set_u32(first_data, me + 0xd0);
    let second_data = e.mem.u32(f + 0x20);
    e.mem.set_u32(second_data, me + 0x160);
    let second_data = e.mem.u32(f + 0x20);
    e.mem.set_u32(second_data.wrapping_add(4), me + 0x1f0);
    let plane_data = e.mem.u32(f + 0x30);
    e.mem.set_u32(plane_data, me + 0x280);
    e.vcall(
        display_handler,
        0x38,
        &args![f + 0x40, 0xffff_ff00u32, first_word, second_word],
    );
    e.vcall(
        display_handler,
        0x38,
        &args![f + 0x20, 0xffff_0000u32, first_word, second_word],
    );
    let vtable = e.mem.u32(display_handler);
    let magenta = typed_call!(
        FAMILY,
        0x00ca_bb00,
        crate::havok::dispatch_ops::hkcolor::hk_color_rgb_from_chars(
            e, 0xffu32, 0u32, 0xffu32, 0xffu32
        )
    );
    let slot = e.mem.u32(vtable.wrapping_add(0x38));
    e.call(
        slot,
        &args![display_handler, f + 0x30, magenta, first_word, second_word],
    );
    release_pointers(e, f + 0x30);
    e.mem.set_u32(f + 0x30, 0);
    e.mem.set_u32(f + 0x38, NO_MEMORY);
    release_pointers(e, f + 0x20);
    e.mem.set_u32(f + 0x20, 0);
    e.mem.set_u32(f + 0x28, NO_MEMORY);
    release_pointers(e, f + 0x40);
}
fn squared_length(v: Lanes) -> f32 {
    let squares = mul(v, v);
    squares[2] + (squares[1] + squares[0])
}
fn update_limit_shapes(
    e: &mut Engine,
    me: u32,
    frame: u32,
    first_angle: u32,
    second_limit: u32,
    saved_limit: u32,
) {
    let f = frame;
    let cone_scale = pushed_float(float_product(e, me + 0x1c, me + 0x10));
    let sides = e.mem.u32(me + 0x18);
    typed_call!(FAMILY,0x00de_5370, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_setter_copies_the_vectors_and_the_parameters(e, Ptr::new(me + 0xd0), f32::from_bits(first_angle), f32::from_bits(cone_scale), sides, Ptr::new(f + 0x80), Ptr::new(me + 0x50)));
    let plane_scale = pushed_float(rounded(
        x87_load32(e.mem.u32(me + 0x14)) * x87_m32(e.mem.u32(me + 0x1c)),
    ));
    store(e, f + 0xa0, broadcast(f32::from_bits(plane_scale)));
    typed_call!(
        FAMILY,
        0x00de_4ee0,
        crate::havok::vector_ops::hkdisplayplane::copies_the_vectors_to_the_crossed_slots(
            e,
            Ptr::new(me + 0x280),
            Ptr::new(f + 0x60),
            Ptr::new(f + 0x70),
            Ptr::new(me + 0x50),
            Ptr::new(f + 0xa0)
        )
    );
    let cone_scale = pushed_float(float_product(e, me + 0x1c, me + 0x10));
    let sides = e.mem.u32(me + 0x18);
    let second_angle = limit_angle(e, second_limit);
    typed_call!(FAMILY,0x00de_5370, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_setter_copies_the_vectors_and_the_parameters(e, Ptr::new(me + 0x160), f32::from_bits(second_angle), f32::from_bits(cone_scale), sides, Ptr::new(f + 0x60), Ptr::new(me + 0x50)));
    let cone_scale = pushed_float(float_product(e, me + 0x1c, me + 0x10));
    let sides = e.mem.u32(me + 0x18);
    let direction = load(e, f + 0x60);
    let mask = load(e, SIGN_MASK);
    let flipped: Lanes = std::array::from_fn(|lane| {
        f32::from_bits(direction[lane].to_bits() ^ mask[lane].to_bits())
    });
    let third_angle = limit_angle(e, saved_limit);
    store(e, f + 0x60, flipped);
    typed_call!(FAMILY,0x00de_5370, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters_group_49::the_setter_copies_the_vectors_and_the_parameters(e, Ptr::new(me + 0x1f0), f32::from_bits(third_angle), f32::from_bits(cone_scale), sides, Ptr::new(f + 0x60), Ptr::new(me + 0x50)));
}
const NO_MEMORY: u32 = 0x8000_0000;
const SIGN_MASK: u32 = 0x010c_44d0;
fn limit_angle(e: &Engine, bits: u32) -> u32 {
    let magnitude = x87_load32(bits).abs();
    let stored = store_float(magnitude);
    let difference = rounded(e.mem.f64(HALF_PI) - x87_load32(stored));
    pushed_float(difference)
}
fn new_stack_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), NO_MEMORY);
}
fn pushed_float(value: f64) -> u32 {
    x87_quiet_bits(store_float(value))
}
fn release_pointers(e: &mut Engine, array: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(array.wrapping_add(8));
    e.mem.set_u32(array.wrapping_add(4), 0);
    if capacity & NO_MEMORY == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
}
fn reserve_pointers(e: &mut Engine, array: u32, wanted: i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = (e.mem.u32(array.wrapping_add(8)) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let capacity = if doubled > wanted { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(array), capacity, 4)
        );
    }
}
fn rotate_down(v: Lanes) -> Lanes {
    [v[1], v[2], v[0], v[3]]
}
fn rotate_up(v: Lanes) -> Lanes {
    [v[2], v[0], v[1], v[3]]
}
fn sub(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const HALF_PI: u32 = 0x0103_0f38;
const HALF: u32 = 0x0101_6248;
const MINUS_THREE_QUARTERS: u32 = 0x0109_7800;
const THREE_QUARTERS: u32 = 0x0101_de30;
// Typed from 00de59f0
pub fn draw_cone_plane(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0xd0),
                Ptr::new(f + 0x110)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0xd0),
                Ptr::new(ORIGIN)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0x110),
                Ptr::new(ORIGIN)
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x80),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        // The unit normal of data +0x50 and +0x60, rotated by the first frame.
        let normaliser = Normaliser::read(e);
        let first = load(e, data.wrapping_add(0x50));
        let second = load(e, data.wrapping_add(0x60));
        let normal = cross(first, second);
        let scale = normaliser.scale(squared_length(normal));
        store(e, f + 0x70, mul(broadcast(scale), normal));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x70),
                Ptr::new(me + 0x90),
                Ptr::new(f + 0x70)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x60),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x60))
            )
        );
        // The unit normal of data +0x30 and +0x20, rotated by the second frame.
        let first = load(e, data.wrapping_add(0x30));
        let second = load(e, data.wrapping_add(0x20));
        let normal = cross(first, second);
        let scale = normaliser.scale(squared_length(normal));
        store(e, f + 0xb0, mul(broadcast(scale), normal));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x90),
                Ptr::new(me + 0x60),
                Ptr::new(f + 0xb0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0xc0),
                Ptr::new(me + 0x60),
                Ptr::new(data.wrapping_add(0x20))
            )
        );
        draw_arrows(e, me, f, first_word, second_word);
        let first_angle = copied_float(e, data.wrapping_add(0xa0));
        let saved_limit = copied_float(e, data.wrapping_add(0xb0));
        let second_limit = e.mem.u32(data.wrapping_add(0xb4));
        update_limit_shapes(e, me, f, first_angle, second_limit, saved_limit);
        show_limit_shapes(e, me, f, display_handler, first_word, second_word);
    });
}
// Typed from 00de5fe0
pub fn draw_limit_fan(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        typed_call!(FAMILY,0x00de_47e0, crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(e, Ptr::new(me), Ptr::new(constraint), Ptr::new(f + 0x70), Ptr::new(f + 0xb0)));
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(me + 0x50), Ptr::new(f + 0x70), Ptr::new(ORIGIN)));
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(me + 0x40), Ptr::new(f + 0xb0), Ptr::new(ORIGIN)));
        typed_call!(FAMILY,0x00de_4530, crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(e, Ptr::new(me), first_word, second_word));
        typed_call!(FAMILY,0x00de_44c0, crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, Ptr::new(me), first_word, second_word));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x50), Ptr::new(me + 0x90), Ptr::new(data.wrapping_add(0x50))));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x60), Ptr::new(me + 0x90), Ptr::new(data.wrapping_add(0x70))));
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                me + 0x50,
                0xffff_0000u32,
                first_word,
                second_word
            ],
        );
        // The line through the point along the first rotated direction.
        let product = float_product(e, me + 0x1c, me);
        let product_float = x87_load32(store_float(product));
        let along = store_float(rounded(e.mem.f64(THREE_QUARTERS) *  product_float));
        let against = rounded(product_float *  e.mem.f64(MINUS_THREE_QUARTERS));
        let direction = load(e, f + 0x50);
        let point = load(e, me + 0x50);
        let forward = add_lanes(mul(broadcast(f32::from_bits(along)), direction), point);
        store(e, f + 0x40, forward);
        let against = store_float(against);
        let backward = add_lanes(mul(broadcast(f32::from_bits(against)), direction), point);
        let vtable = e.mem.u32(display_handler);
        let half = copied_float(e, HALF);
        store(e, f + 0x30, backward);
        let blue = typed_call!(FAMILY,0x00ca_bb30, crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(e, 0.0, f32::from_bits(half), 1.0, 1.0));
        let slot = e.mem.u32(vtable.wrapping_add(0x24));
        e.call(
            slot,
            &args![
                display_handler,
                f + 0x30,
                f + 0x40,
                blue,
                first_word,
                second_word
            ],
        );
        // The half circle.
        let sides = e.mem.u32(me + 0x18);
        let end_angle = copied_float(e, data.wrapping_add(0x88));
        let start_angle = copied_float(e, data.wrapping_add(0x84));
        let radius = pushed_float(float_product(e, me + 4, me + 0x1c));
        typed_call!(FAMILY,0x00de_4950, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters::the_setter_copies_the_vectors_and_the_parameters(e, Ptr::new(me + 0xd0), f32::from_bits(radius), f32::from_bits(start_angle), f32::from_bits(end_angle), sides, Ptr::new(me + 0x50), Ptr::new(f + 0x50), Ptr::new(f + 0x60)));
        new_stack_array(e, f + 0x20);
        reserve_pointers(e, f + 0x20, 1);
        let array_data = e.mem.u32(f + 0x20);
        e.mem.set_u32(f + 0x24, 1);
        e.mem.set_u32(array_data, me + 0xd0);
        e.vcall(
            display_handler,
            0x38,
            &args![f + 0x20, 0xffff_ffffu32, first_word, second_word],
        );
        release_pointers(e, f + 0x20);
        // The line through the point along the second rotated direction.
        let product = float_product(e, me + 0x1c, me);
        let vtable = e.mem.u32(display_handler);
        let point = load(e, me + 0x50);
        let product_float = x87_load32(store_float(product));
        store(e, f + 0x20, point);
        let along = store_float(rounded(product_float *  e.mem.f64(THREE_QUARTERS)));
        store(e, f + 0x30, point);
        let direction = load(e, f + 0x60);
        let end = add_lanes(mul(broadcast(f32::from_bits(along)), direction), point);
        store(e, f + 0x20, end);
        let slot = e.mem.u32(vtable.wrapping_add(0x24));
        e.call(
            slot,
            &args![
                display_handler,
                f + 0x30,
                f + 0x20,
                0xffff_ff00u32,
                first_word,
                second_word
            ],
        );
        // The line along the normalised rotated `data + 0x40`.
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x40), Ptr::new(me + 0x60), Ptr::new(data.wrapping_add(0x40))));
        let normaliser = Normaliser::read(e);
        let rotated = load(e, f + 0x40);
        let product = float_product(e, me + 0x1c, me);
        let product_float = x87_load32(store_float(product));
        let half_length = store_float(rounded(product_float *  e.mem.f64(HALF_DOUBLE)));
        let scale = normaliser.scale(squared_length(rotated));
        let point = load(e, me + 0x40);
        let unit = mul(broadcast(scale), rotated);
        store(e, f + 0x40, unit);
        store(e, f + 0x30, point);
        store(e, f + 0x20, point);
        let end = add_lanes(mul(broadcast(f32::from_bits(half_length)), unit), point);
        let vtable = e.mem.u32(display_handler);
        let slot = e.mem.u32(vtable.wrapping_add(0x24));
        store(e, f + 0x20, end);
        e.call(
            slot,
            &args![
                display_handler,
                f + 0x30,
                f + 0x20,
                0xffff_ff00u32,
                first_word,
                second_word
            ],
        );
    });
}
const UNSET_LIMIT: u32 = 0x0104_e138;
fn draw_line(
    e: &mut Engine,
    vtable: u32,
    handler: u32,
    from: u32,
    to: u32,
    colour: u32,
    words: (u32, u32),
) {
    let slot = e.mem.u32(vtable.wrapping_add(0x24));
    e.call(slot, &args![handler, from, to, colour, words.0, words.1]);
}
fn extent_colour(e: &mut Engine) -> u32 {
    let half = copied_float(e, HALF);
    typed_call!(
        FAMILY,
        0x00ca_bb30,
        crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
            e,
            0.0,
            f32::from_bits(half),
            1.0,
            1.0
        )
    )
}
const SPAN_LIMIT: u32 = 0x0106_ab98;
// Typed from 00de7730
pub fn draw_hinge(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    let words = (first_word, second_word);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x120, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0x60),
                Ptr::new(f + 0xa0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0x60),
                Ptr::new(data.wrapping_add(0x90))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0xa0),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x40),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x60))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x50),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x70))
            )
        );
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                me + 0x50,
                0xffff_0000u32,
                first_word,
                second_word
            ],
        );
        let limit = x87_load32(e.mem.u32(data.wrapping_add(0xcc)));
        let unset = e.mem.f64(UNSET_LIMIT);
        let axis = load(e, f + 0x40);
        let point = load(e, me + 0x50);
        if limit != unset {
            let high = copied_float(e, data.wrapping_add(0xcc));
            let low = copied_float(e, data.wrapping_add(0xc8));
            let first = add_lanes(mul(broadcast(f32::from_bits(high)), axis), point);
            store(e, f + 0x20, first);
            let second = add_lanes(mul(broadcast(f32::from_bits(low)), axis), point);
            store(e, f + 0x30, second);
            let vtable = e.mem.u32(display_handler);
            let colour = extent_colour(e);
            draw_line(
                e,
                vtable,
                display_handler,
                f + 0x30,
                f + 0x20,
                colour,
                words,
            );
        } else {
            let product = float_product(e, me + 0x1c, me);
            let positive_bits = store_float(product);
            let negative_bits = store_float(-x87_load32(positive_bits));
            let first = add_lanes(mul(broadcast(f32::from_bits(positive_bits)), axis), point);
            store(e, f + 0x20, first);
            let second = add_lanes(mul(broadcast(f32::from_bits(negative_bits)), axis), point);
            store(e, f + 0x30, second);
            let vtable = e.mem.u32(display_handler);
            let colour = extent_colour(e);
            draw_line(
                e,
                vtable,
                display_handler,
                f + 0x30,
                f + 0x20,
                colour,
                words,
            );
        }
        // Two lines along B through the points at the two ends of the range.
        for edge in [0xc8u32, 0xcc] {
            let offset = copied_float(e, data.wrapping_add(edge));
            let axis = load(e, f + 0x40);
            let across = load(e, f + 0x50);
            let centre = add_lanes(
                mul(broadcast(f32::from_bits(offset)), axis),
                load(e, me + 0x50),
            );
            let product = float_product(e, me + 0x1c, me);
            let product_float = x87_load32(store_float(product));
            let half = store_float(rounded(e.mem.f64(HALF_DOUBLE) * product_float));
            let minus_half = store_float(rounded(product_float * e.mem.f64(MINUS_HALF_DOUBLE)));
            store(
                e,
                f + 0x20,
                add_lanes(mul(broadcast(f32::from_bits(half)), across), centre),
            );
            store(
                e,
                f + 0x30,
                add_lanes(mul(broadcast(f32::from_bits(minus_half)), across), centre),
            );
            e.vcall(
                display_handler,
                0x24,
                &args![f + 0x20, f + 0x30, 0xffff_ffffu32, first_word, second_word],
            );
        }
    });
}
// Typed from 00de7a70
pub fn draw_range(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    let words = (first_word, second_word);
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x120, |e, frame| {
        let f = frame.addr();
        typed_call!(FAMILY,0x00de_47e0, crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(e, Ptr::new(me), Ptr::new(constraint), Ptr::new(f + 0x70), Ptr::new(f + 0xb0)));
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(me + 0x50), Ptr::new(f + 0x70), Ptr::new(data.wrapping_add(0x90))));
        typed_call!(FAMILY,0x00c7_f640, crate::havok::maths::set_transformed_pos(e, Ptr::new(me + 0x40), Ptr::new(f + 0xb0), Ptr::new(data.wrapping_add(0x50))));
        typed_call!(FAMILY,0x00de_4530, crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(e, Ptr::new(me), first_word, second_word));
        typed_call!(FAMILY,0x00de_44c0, crate::havok::sdk::hkpconstraintdrawer::draw_pivots(e, Ptr::new(me), first_word, second_word));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x50), Ptr::new(me + 0x90), Ptr::new(data.wrapping_add(0x60))));
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x60), Ptr::new(me + 0x90), Ptr::new(data.wrapping_add(0x80))));
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                me + 0x50,
                0xffff_0000u32,
                first_word,
                second_word
            ],
        );
        // The line along the first rotated vector.
        let product = float_product(e, me, me + 0x1c);
        let product_float = x87_load32(store_float(product));
        let axis = load(e, f + 0x50);
        let point = load(e, me + 0x50);
        let plus = store_float(rounded(e.mem.f64(THREE_QUARTERS) *  product_float));
        let minus = store_float(rounded(product_float *  e.mem.f64(MINUS_THREE_QUARTERS)));
        store(
            e,
            f + 0x40,
            add_lanes(mul(broadcast(f32::from_bits(plus)), axis), point),
        );
        store(
            e,
            f + 0x30,
            add_lanes(mul(broadcast(f32::from_bits(minus)), axis), point),
        );
        let vtable = e.mem.u32(display_handler);
        let colour = extent_colour(e);
        draw_line(
            e,
            vtable,
            display_handler,
            f + 0x30,
            f + 0x40,
            colour,
            words,
        );
        // The line along the second rotated vector, through the point `drawer + 0x40`.
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x40), Ptr::new(me + 0x60), Ptr::new(data.wrapping_add(0x20))));
        let product = float_product(e, me, me + 0x1c);
        let product_float = x87_load32(store_float(product));
        let axis = load(e, f + 0x40);
        let anchor = load(e, me + 0x40);
        let vtable = e.mem.u32(display_handler);
        let plus = store_float(rounded(e.mem.f64(THREE_QUARTERS) *  product_float));
        let minus = store_float(rounded(product_float *  e.mem.f64(MINUS_THREE_QUARTERS)));
        store(
            e,
            f + 0x30,
            add_lanes(mul(broadcast(f32::from_bits(plus)), axis), anchor),
        );
        store(
            e,
            f + 0x20,
            add_lanes(mul(broadcast(f32::from_bits(minus)), axis), anchor),
        );
        let colour = extent_colour(e);
        draw_line(
            e,
            vtable,
            display_handler,
            f + 0x20,
            f + 0x30,
            colour,
            words,
        );
        // The half circle of the range.
        if e.mem.u8(data.wrapping_add(0xc2)) != 0 {
            let end_angle = copied_float(e, data.wrapping_add(0xc8));
            let start_angle = copied_float(e, data.wrapping_add(0xc4));
            let span = rounded(x87_load32(end_angle) -  x87_load32(start_angle));
            if span < e.mem.f64(SPAN_LIMIT) {
                let sides = e.mem.u32(me + 0x18);
                let radius = pushed_float(float_product(e, me + 4, me + 0x1c));
                typed_call!(FAMILY,0x00de_4950, crate::havok::vector_ops::support_101_the_setter_copies_the_vectors_and_the_parameters::the_setter_copies_the_vectors_and_the_parameters(e, Ptr::new(me + 0xd0), f32::from_bits(radius), f32::from_bits(start_angle), f32::from_bits(end_angle), sides, Ptr::new(me + 0x50), Ptr::new(f + 0x50), Ptr::new(f + 0x60)));
                new_stack_array(e, f + 0x20);
                reserve_pointers(e, f + 0x20, 1);
                let array_data = e.mem.u32(f + 0x20);
                e.mem.set_u32(f + 0x24, 1);
                e.mem.set_u32(array_data, me + 0xd0);
                e.vcall(
                    display_handler,
                    0x38,
                    &args![f + 0x20, 0xffff_ffffu32, first_word, second_word],
                );
                release_pointers(e, f + 0x20);
            }
        }
        // The line from the point along the third rotated vector.
        let product = float_product(e, me, me + 0x1c);
        let product_float = x87_load32(store_float(product));
        let point = load(e, me + 0x50);
        let vtable = e.mem.u32(display_handler);
        let half = store_float(rounded(product_float *  e.mem.f64(HALF_DOUBLE)));
        store(e, f + 0x20, point);
        store(e, f + 0x30, point);
        let third = load(e, f + 0x60);
        let end = add_lanes(mul(broadcast(f32::from_bits(half)), third), point);
        store(e, f + 0x20, end);
        draw_line(
            e,
            vtable,
            display_handler,
            f + 0x30,
            f + 0x20,
            0xffff_ff00,
            words,
        );
        // The line along the unit vector of `data + 0x40` rotated by the second frame.
        typed_call!(FAMILY,0x00c7_f700, crate::havok::maths::set_rotated_dir(e, Ptr::new(f + 0x40), Ptr::new(me + 0x60), Ptr::new(data.wrapping_add(0x40))));
        let normaliser = Normaliser::read(e);
        let rotated = load(e, f + 0x40);
        let product = float_product(e, me, me + 0x1c);
        let product_float = x87_load32(store_float(product));
        let length = store_float(rounded(product_float *  e.mem.f64(THREE_QUARTERS)));
        let scale = normaliser.scale(squared_length(rotated));
        let anchor = load(e, me + 0x40);
        let unit = mul(broadcast(scale), rotated);
        store(e, f + 0x40, unit);
        store(e, f + 0x30, anchor);
        store(e, f + 0x20, anchor);
        let end = add_lanes(mul(broadcast(f32::from_bits(length)), unit), anchor);
        let vtable = e.mem.u32(display_handler);
        store(e, f + 0x20, end);
        draw_line(
            e,
            vtable,
            display_handler,
            f + 0x30,
            f + 0x20,
            0xffff_ff00,
            words,
        );
    });
}
// Typed from 00de7f20
pub fn draw_hinge_axis(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x120, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0x50),
                Ptr::new(f + 0x90)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0x50),
                Ptr::new(data.wrapping_add(0x90))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0x90),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                me + 0x50,
                0xffff_0000u32,
                first_word,
                second_word
            ],
        );
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x40),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(0x60))
            )
        );
        let product = float_product(e, me + 0x1c, me);
        let product_float = x87_load32(store_float(product));
        let axis = load(e, f + 0x40);
        let point = load(e, me + 0x50);
        let plus = store_float(rounded(e.mem.f64(THREE_QUARTERS) * product_float));
        let minus = store_float(rounded(product_float * e.mem.f64(MINUS_THREE_QUARTERS)));
        store(
            e,
            f + 0x20,
            add_lanes(mul(broadcast(f32::from_bits(plus)), axis), point),
        );
        store(
            e,
            f + 0x30,
            add_lanes(mul(broadcast(f32::from_bits(minus)), axis), point),
        );
        let vtable = e.mem.u32(display_handler);
        let colour = extent_colour(e);
        draw_line(
            e,
            vtable,
            display_handler,
            f + 0x30,
            f + 0x20,
            colour,
            (first_word, second_word),
        );
    });
}
const FLOAT_TO_INT: u32 = 0x00ec_62c0;
const HALF_NEGATIVE: u32 = 0x0101_1598;
const SPACING: u32 = 0x0104_eab4;
const ZERO: u32 = 0x0101_1d78;
fn byte(e: &Engine, at: u32) -> u32 {
    u32::from(e.mem.u8(at))
}
const DARK: u32 = 0x0101_7870;
const GREY: u32 = 0x0103_0ff0;
const MINUS_TWO: u32 = 0x0106_d4c8;
const SPREAD: u32 = 0x010b_7e90;
// Typed from 00de6550
pub fn draw_row(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0x70),
                Ptr::new(f + 0xb0)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0x70),
                Ptr::new(data.wrapping_add(0x30))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0xb0),
                Ptr::new(data.wrapping_add(0x20))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        e.vcall(
            display_handler,
            0x24,
            &args![
                data.wrapping_add(0x50),
                data.wrapping_add(0x60),
                0xffc0_c0c0u32,
                first_word,
                second_word
            ],
        );
        e.vcall(
            display_handler,
            0x24,
            &args![
                me + 0x40,
                data.wrapping_add(0x50),
                0xffff_ffffu32,
                first_word,
                second_word
            ],
        );
        // The count: max(1.0, float) through `FCOM`, then the truncation.
        let limit = x87_load32(e.mem.u32(data.wrapping_add(0x74)));
        let counted = if limit > 1.0 { limit } else { 1.0 };
        let counted = x87_load32(store_float(counted));
        let n = e.call(FLOAT_TO_INT, &args![counted]).i32();
        // The spacing vector rotated by the second body.
        let spacing = e.global::<f32>(SPACING);
        let zero = e.global::<f32>(ZERO);
        let second_body = e.mem.u32(constraint.wrapping_add(0x18));
        store(e, f + 0x30, [spacing, zero, zero, zero]);
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x30),
                Ptr::new(second_body.wrapping_add(0xf0)),
                Ptr::new(f + 0x30)
            )
        );
        let steps = store_float(rounded(
            f64::from(n.wrapping_sub(1)) * e.mem.f64(HALF_NEGATIVE),
        ));
        let base = mul(broadcast(f32::from_bits(steps)), load(e, f + 0x30));
        store(e, f + 0x40, base);
        let mut i: i32 = 0;
        while i < n {
            let index = f32::from_bits(store_float(f64::from(i)));
            let base = load(e, f + 0x40);
            let offset = add_lanes(mul(broadcast(index), load(e, f + 0x30)), base);
            let point = load(e, me + 0x50);
            store(e, f + 0x50, add_lanes(point, offset));
            let end_vector = load(e, data.wrapping_add(0x60));
            store(e, f + 0x60, add_lanes(offset, end_vector));
            e.vcall(
                display_handler,
                0x24,
                &args![f + 0x50, f + 0x60, 0xffff_ffffu32, first_word, second_word],
            );
            i = i.wrapping_add(1);
        }
    });
}
// Typed from 00de6730
pub fn draw_packed_cone(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x180, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0xd0),
                Ptr::new(f + 0x110)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0xd0),
                Ptr::new(data.wrapping_add(0x90))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0x110),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        let packed = data.wrapping_add(0x10);
        let selected = byte(e, data.wrapping_add(0xff)).wrapping_add(5) << 4;
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x80),
                Ptr::new(me + 0x90),
                Ptr::new(packed.wrapping_add(selected))
            )
        );
        // The unit normal of the two selected vectors, rotated by the first frame.
        let second_index = byte(e, packed.wrapping_add(0x118)) << 4;
        let first_index = byte(e, packed.wrapping_add(0x117)) << 4;
        let normaliser = Normaliser::read(e);
        let first = load(e, packed.wrapping_add(0x50).wrapping_add(first_index));
        let second = load(e, packed.wrapping_add(0x50).wrapping_add(second_index));
        let normal = cross(first, second);
        let scale = normaliser.scale(squared_length(normal));
        store(e, f + 0x70, mul(broadcast(scale), normal));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x70),
                Ptr::new(me + 0x90),
                Ptr::new(f + 0x70)
            )
        );
        let second_index = byte(e, packed.wrapping_add(0x118)) << 4;
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x60),
                Ptr::new(me + 0x90),
                Ptr::new(packed.wrapping_add(0x50).wrapping_add(second_index))
            )
        );
        // The unit normal of the two selected vectors of the other row, rotated by the second.
        let first_index = byte(e, packed.wrapping_add(0x117)) << 4;
        let second_index = byte(e, packed.wrapping_add(0x118)) << 4;
        let first = load(e, packed.wrapping_add(0x10).wrapping_add(second_index));
        let second = load(e, packed.wrapping_add(0x10).wrapping_add(first_index));
        let normal = cross(first, second);
        let scale = normaliser.scale(squared_length(normal));
        store(e, f + 0xb0, mul(broadcast(scale), normal));
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x90),
                Ptr::new(me + 0x60),
                Ptr::new(f + 0xb0)
            )
        );
        let selected = byte(e, packed.wrapping_add(0xef)) << 4;
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0xc0),
                Ptr::new(me + 0x60),
                Ptr::new(packed.wrapping_add(0x10).wrapping_add(selected))
            )
        );
        draw_arrows(e, me, f, first_word, second_word);
        let first_angle = copied_float(e, data.wrapping_add(0x11c));
        let saved_limit = copied_float(e, packed.wrapping_add(0x11c));
        let second_limit = e.mem.u32(packed.wrapping_add(0x120));
        update_limit_shapes(e, me, f, first_angle, second_limit, saved_limit);
        show_limit_shapes(e, me, f, display_handler, first_word, second_word);
    });
}
// Typed from 00de6d80
pub fn draw_frame_limits(
    e: &mut Engine,
    this: Ptr,
    constraint: u32,
    display_handler: u32,
    first_word: u32,
    second_word: u32,
) {
    let me = this.addr();
    let data = e.mem.u32(constraint.wrapping_add(0xc));
    typed_call!(
        FAMILY,
        0x00e1_0a10,
        crate::havok::scalar::hkp_primitive_drawer_set_display_handler(
            e,
            Ptr::new(me.wrapping_add(0xc0)),
            Ptr::new(display_handler)
        )
    );
    e.with_stack(0x1c0, |e, frame| {
        let f = frame.addr();
        typed_call!(
            FAMILY,
            0x00de_47e0,
            crate::havok::sdk::hkpconstraintdrawer::update_common_parameters(
                e,
                Ptr::new(me),
                Ptr::new(constraint),
                Ptr::new(f + 0x40),
                Ptr::new(f + 0x80)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x50),
                Ptr::new(f + 0x40),
                Ptr::new(data.wrapping_add(0x90))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(me + 0x40),
                Ptr::new(f + 0x80),
                Ptr::new(data.wrapping_add(0x50))
            )
        );
        typed_call!(
            FAMILY,
            0x00de_44c0,
            crate::havok::sdk::hkpconstraintdrawer::draw_pivots(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        typed_call!(
            FAMILY,
            0x00de_4530,
            crate::havok::link_ops::hkpconstraintdrawer::draw_body_frames(
                e,
                Ptr::new(me),
                first_word,
                second_word
            )
        );
        let axis = byte(e, data.wrapping_add(0xa2));
        let row = ((axis.wrapping_add(1) % 3) + 6) << 4;
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x30),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(row))
            )
        );
        let axis = byte(e, data.wrapping_add(0xa2));
        let row = ((axis.wrapping_add(2) % 3) + 6) << 4;
        typed_call!(
            FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                Ptr::new(f + 0x20),
                Ptr::new(me + 0x90),
                Ptr::new(data.wrapping_add(row))
            )
        );
        // The scale: s = [+0x1c] * [+0], twice that, and -2 times it, each stored as a float.
        let product = float_product(e, me + 0x1c, me);
        let product_float = x87_load32(store_float(product));
        let twice = f32::from_bits(store_float(rounded(product_float + product_float)));
        let minus_twice =
            f32::from_bits(store_float(rounded(e.mem.f64(MINUS_TWO) * product_float)));
        let spread = e.mem.f64(SPREAD);
        let point = load(e, me + 0x50);
        // The 12 vectors: for the outer index `o` the pairs at `+0xc0 + o * 0x60 + m * 0x20`.
        for outer in 0..2u32 {
            let (along, across) = if outer == 0 {
                (load(e, f + 0x20), load(e, f + 0x30))
            } else {
                (load(e, f + 0x30), load(e, f + 0x20))
            };
            for step in 0..3u32 {
                let j = f64::from(step as i32 - 1);
                let t = f32::from_bits(store_float(rounded(rounded(j * spread) * product_float)));
                let first = add_lanes(
                    mul(broadcast(t), across),
                    add_lanes(mul(broadcast(twice), along), point),
                );
                let second = add_lanes(
                    mul(broadcast(t), across),
                    add_lanes(mul(broadcast(minus_twice), along), point),
                );
                let at = f + 0xd0 + outer * 0x60 + step * 0x20;
                store(e, at - 0x10, first);
                store(e, at, second);
            }
        }
        // Six grey lines, one per pair.
        for pair in 0..6u32 {
            let grey = copied_float(e, GREY);
            let colour = typed_call!(
                FAMILY,
                0x00ca_bb30,
                crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
                    e,
                    f32::from_bits(grey),
                    f32::from_bits(grey),
                    f32::from_bits(grey),
                    1.0
                )
            );
            let from = f + 0xc0 + pair * 0x20;
            e.vcall(
                display_handler,
                0x24,
                &args![from, from + 0x10, colour, first_word, second_word],
            );
        }
        // The last line.
        let blue = copied_float(e, GREY);
        let dark = copied_float(e, DARK);
        let colour = typed_call!(
            FAMILY,
            0x00ca_bb30,
            crate::havok::service_ops::hkcolor::hk_color_rgb_from_floats(
                e,
                f32::from_bits(dark),
                f32::from_bits(dark),
                f32::from_bits(blue),
                1.0
            )
        );
        e.vcall(
            display_handler,
            0x24,
            &args![me + 0x40, me + 0x20, colour, first_word, second_word],
        );
    });
}
const THREE: u32 = 0x0101_7718;
