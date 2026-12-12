use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn generator_push(e: &mut Engine, generator: u32, byte: u8) {
    let at = e
        .mem
        .u32(generator + 0x10)
        .wrapping_sub(e.mem.u32(generator + 0xc))
        .wrapping_add(e.mem.u32(generator + 8))
        .wrapping_sub(1);
    e.mem.set_u8(at, byte);
    let used = e.mem.u32(generator + 0xc).wrapping_add(1);
    e.mem.set_u32(generator + 0xc, used);
    if used as i32 >= e.mem.i32(generator + 8) {
        e.call(GENERATOR_RESIZE, &args![generator]);
    }
}
const GENERATOR_RESIZE: u32 = 0x00e0_6490;
const FLOAT_TO_INT: u32 = 0x00cb_fef0;
const SCALE_FACTOR: u32 = 0x0106_b9e8;
const SCALE_INFO_FACTOR: u32 = 0x0108_e058;
const SCALE_INFO_FLOOR: u32 = 0x0101_2060;
const SCALE_INFO_NUMERATOR: u32 = 0x010e_a5c8;
const SPLIT_LANE_FILL: u32 = 0x0101_1d78;
fn store_lanes(e: &mut Engine, addr: u32, lanes: Lanes) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
type Lanes = [u32; 4];
fn array_push_slot(e: &mut Engine, array: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}
fn array_insert(e: &mut Engine, destination: u32, index: u32, source: u32) {
    let data = e.mem.u32(source);
    let count = e.mem.u32(source + 4);
    let allocator = router_allocator(e);
    e.call(
        ARRAY_INSERT_AT,
        &args![destination, allocator, index, data, count],
    );
}
fn array_push_word_from(e: &mut Engine, array: u32, source: u32) {
    let allocator = router_allocator(e);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let count = e.mem.u32(array + 4);
    let word = e.mem.u32(source);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), word);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
}
fn array_release(e: &mut Engine, array: u32) {
    let allocator = router_allocator(e);
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(allocator, 0x10, &args![data, (flags & 0x3fff_ffff) << 2]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn generator_used(e: &Engine, this: u32) -> u32 {
    let generator = e.mem.u32(this + 0x10);
    e.mem.u32(generator + 0xc)
}
fn terminal_embedder(e: &Engine, this: u32) -> u32 {
    let table = e.mem.u32(this + 0x14);
    e.mem.u32(table + 0x1c)
}
const ARRAY_INSERT_AT: u32 = 0x00cd_1e20;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
fn build_root_info(e: &mut Engine, info: Ptr, node: Ptr, origin: Ptr) {
    typed_call!(FAMILY,0x00e0_94a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_update_extents(e, info, node, origin));
    e.mem.set_i32(info.addr(), -1);
    e.mem.set_u8(info.addr() + 4, 0);
    e.mem.set_u32(info.addr() + 0x24, 0x10);
    for offset in [0x28, 0x2c, 0x30, 0x34] {
        e.mem.set_u32(info.addr() + offset, 0);
    }
    typed_call!(FAMILY,0x00e0_66f0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_update_offset_and_spread(e, info, node));
    typed_call!(FAMILY,0x00e0_9540, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(e, info));
}
fn significant_bits(mut value: u32) -> i32 {
    let mut bits = 0;
    while value != 0 {
        value >>= 1;
        bits += 1;
    }
    bits
}
const ASSEMBLER_VTABLE: u32 = 0x010e_a5dc;
const PLANE_DIRECTIONS: [(u32, [i8; 3]); 13] = [
    (0x000, [1, 0, 0]),
    (0x020, [0, 1, 0]),
    (0x040, [0, 0, 1]),
    (0x060, [0, 1, 1]),
    (0x080, [1, 0, 1]),
    (0x0a0, [1, 1, 0]),
    (0x0c0, [0, 1, -1]),
    (0x0e0, [1, 0, -1]),
    (0x100, [1, -1, 0]),
    (0x120, [1, 1, 1]),
    (0x140, [1, 1, -1]),
    (0x160, [1, -1, 1]),
    (0x180, [1, -1, -1]),
];
const PLANE_FIFTH: u32 = 0x0101_df44;
const PLANE_HALF: u32 = 0x0101_6248;
const PLANE_NEGATIVE_ONE: u32 = 0x0101_2054;
const PLANE_ONE: u32 = 0x0101_2068;
const PLANE_QUARTER: u32 = 0x0101_622c;
const PLANE_THREE: u32 = 0x0101_7718;
const PLANE_THREE_TENTHS: u32 = 0x0101_7870;
const PLANE_TWENTIETH: u32 = 0x0101_81bc;
const PLANE_VALUE_32: u32 = 0x010e_a5d4;
const PLANE_VALUE_34: u32 = 0x010e_a5d0;
fn lane_sum(lanes: Lanes) -> u32 {
    let low = sse(lanes[1], lanes[0], add_lanes);
    sse(lanes[2], low, add_lanes)
}
fn lanes_op(dest: Lanes, source: Lanes, op: fn(f32, f32) -> f32) -> Lanes {
    [0, 1, 2, 3].map(|lane| sse(dest[lane], source[lane], op))
}
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
fn mul(a: f32, b: f32) -> f32 {
    a * b
}
fn sse(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
fn sub(a: f32, b: f32) -> f32 {
    a - b
}
fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}
// Typed from 00e06db0
pub fn writes_a_command_only_for_the_right_flags(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
) {
    let (first, second, third) = (first.addr(), second.addr(), third.addr());
    if e.mem.u32(first) == 0 {
        if e.mem.u32(third + 0x44) != 0 {
            return;
        }
        let value = e.mem.i32(third + 0x40);
        if value == 0 {
            return;
        }
        typed_call!(
            FAMILY,
            0x00e0_6bc0,
            crate::havok::service_ops::hkpmoppdefaultassembler::a_command_is_sized_to_its_value(
                e, this, 0, value
            )
        );
    } else {
        if e.mem.u32(third + 0x44) != 0 {
            return;
        }
        if e.mem.u32(second + 0x44) == 0 {
            return;
        }
        let value = e.mem.i32(third + 0x40);
        typed_call!(
            FAMILY,
            0x00e0_6bc0,
            crate::havok::service_ops::hkpmoppdefaultassembler::a_command_is_sized_to_its_value(
                e, this, 0, value
            )
        );
    }
}

// Typed from 00e06e00
pub fn hkp_mopp_default_assembler_add_terminals(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    third: Ptr,
) -> i32 {
    let (node, second, third) = (node.addr(), second.addr(), third.addr());
    let generator = e.mem.u32(this.addr() + 0x10);
    let start = e.mem.u32(generator + 0xc);
    let terminals = e.mem.u32(node + 0x60);
    let distance = e.mem.u32(terminals).wrapping_sub(e.mem.u32(third + 0x34));
    if distance < 0x20 {
        generator_push(e, generator, (distance.to_le_bytes()[0]).wrapping_add(0x30));
    } else if distance < 0x100 {
        typed_call!(FAMILY,0x00e0_67b0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command8(e, Ptr::new(generator), 0x50, distance.to_le_bytes()[0]));
    } else if distance < 0x10000 {
        typed_call!(FAMILY,0x00e0_6800, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command16(e, Ptr::new(generator), 0x51, distance as i32));
    } else if distance < 0x100_0000 {
        typed_call!(FAMILY,0x00e0_6880, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command24(e, Ptr::new(generator), 0x52, distance as i32));
    } else {
        typed_call!(FAMILY,0x00e0_69a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::commands_write_the_value_bytes_then_the_command(e, Ptr::new(generator), 0x53, distance));
    }
    let mut index = 0i32;
    if 0 < e.mem.i32(node + 0x2c) {
        loop {
            let value = e.mem.u32(node + 0x30 + 4 * index as u32);
            if value != 0 && e.mem.u32(second + 0x44 + 4 * index as u32) != 0 {
                typed_call!(FAMILY,0x00e0_6bc0, crate::havok::service_ops::hkpmoppdefaultassembler::a_command_is_sized_to_its_value(e, this, index as u32, value as i32));
            }
            index += 1;
            if index >= e.mem.i32(node + 0x2c) {
                break;
            }
        }
    }
    let generator = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e07160
pub fn hkp_mopp_default_assembler_pre_calc_scale(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) -> i32 {
    visit_hkp_mopp_default_assembler_pre_calc_scale(e, this, node, parent, info)
}

fn visit_hkp_mopp_default_assembler_pre_calc_scale(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) -> i32 {
    let (this, node, parent, info) = (this.addr(), node.addr(), parent.addr(), info.addr());
    let shift = e.mem.i32(info + 8);
    if e.mem.u8(node + 4) != 0 {
        let mut best = x87_quiet(e.mem.f32(this + 0x58));
        let limit = (1u32.rotate_left(shift as u32 & 31)) as i32;
        let mut extent = this + 0x60;
        let mut low = node + 0xc;
        for lane in 0..3u32 {
            if e.mem.u8(node + 0x39) == 0 {
                e.mem.set_u8(node + 0x3b + lane, 1);
            }
            let value = x87_quiet(e.mem.f32(extent));
            let span =
                crate::native::to_float(f64::from(e.mem.f32(low + 4)) - f64::from(e.mem.f32(low)));
            if f64::from(value) > f64::from(span) && f64::from(best) > f64::from(value) {
                let scale = x87_quiet(e.mem.f32(this + 0x3c));
                let product = crate::native::to_float(rounded(f64::from(value) * f64::from(scale)));
                let converted = e.call(FLOAT_TO_INT, &args![product.to_bits()]).i32();
                if converted.wrapping_shl(7) >= limit {
                    best = value;
                } else if e.mem.u8(node + 0x39) == 0 {
                    e.mem.set_u8(node + 0x3b + lane, 2);
                }
            }
            extent += 4;
            low += 8;
        }
        let scale = x87_quiet(e.mem.f32(this + 0x3c));
        let factor = e.mem.f64(SCALE_FACTOR);
        let scaled = crate::native::to_float(rounded(
            rounded(f64::from(scale) * factor) * f64::from(best),
        ));
        let mut remaining = e.call(FLOAT_TO_INT, &args![scaled.to_bits()]).u32();
        let mut bits = 0i32;
        while remaining != 0 {
            remaining >>= 1;
            bits += 1;
        }
        return if bits + 6 > shift { bits + 6 } else { shift };
    }
    if e.mem.u8(node + 0x39) == 0
        && e.mem.i32(info) < e.mem.i32(this + 0x1c)
        && typed_call!(FAMILY,0x00e0_7040, crate::havok::dispatch_ops::hkpmoppdefaultassembler::the_shift_available_is_the_shift_minus_the_excess_of_the_size(e, Ptr::new(parent), Ptr::new(info))) > 2
    {
        e.mem.set_u8(node + 0x3a, 1);
    }
    if e.mem.u8(node + 0x3a) == 1 {
        e.with_stack(0x14, |e, out| {
            typed_call!(FAMILY,0x00e0_7070, crate::havok::service_ops::hkpmoppdefaultassembler::requantising_copies_the_words_when_there_is_no_room(e, Ptr::new(parent), Ptr::new(info), out));
        });
    }
    let children = [e.mem.u32(node + 0x70), e.mem.u32(node + 0x74)];
    let mut results = [-1i32, -1];
    let mut smallest = 0x7fff_ffffi32;
    for side in [1usize, 0] {
        let child = children[side];
        if child == 0 {
            continue;
        }
        e.with_stack(0x48, |e, copy| {
            typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, Ptr::new(info), Ptr::new(child), Ptr::<()>::new(this + 0x30)))
            .cast::<()>();
            results[side] = visit_hkp_mopp_default_assembler_pre_calc_scale(
                e,
                Ptr::new(this),
                Ptr::new(child),
                Ptr::new(info),
                copy,
            );
            let copied = e.mem.i32(copy.addr() + 8);
            if smallest >= copied {
                smallest = copied;
            }
        });
    }
    let mut current = smallest.wrapping_add(2);
    let ceiling = shift.wrapping_add(2);
    if ceiling < current {
        current = ceiling;
    }
    for side in 0..2 {
        let child = children[side];
        if child == 0 {
            continue;
        }
        let result = results[side];
        if e.mem.u8(node + 0x39) != 0 {
            if e.mem.u8(child + 0x39) == 0 && result < current {
                e.mem.set_u8(child + 0x3a, 1);
            }
        } else if result < shift {
            e.mem.set_u8(child + 0x3a, 1);
        }
        if e.mem.u8(child + 0x3a) == 0 && current >= result {
            current = result;
        }
    }
    current
}

// Typed from 00e07510
pub fn hkp_mopp_default_assembler_init_top_down(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    third: Ptr,
    fourth: Ptr,
) {
    if e.mem.u8(first.addr() + 0x3a) == 1 {
        typed_call!(FAMILY,0x00e0_7070, crate::havok::service_ops::hkpmoppdefaultassembler::requantising_copies_the_words_when_there_is_no_room(e, second, third, fourth));
    }
    e.call(0x00e0_6b50, &args![this, first, second, third]);
}

// Typed from 00e07b90
pub fn hkp_mopp_default_assembler_get_scale_info(e: &mut Engine, _this: Ptr, node: Ptr, out: Ptr) {
    let (node, out) = (node.addr(), out.addr());
    let fill = e.mem.u32(SPLIT_LANE_FILL);
    let lanes = [
        e.mem.u32(node + 0xc),
        e.mem.u32(node + 0x14),
        e.mem.u32(node + 0x1c),
        fill,
    ];
    store_lanes(e, out, lanes);
    let width = |e: &Engine, high: u32, low: u32| {
        crate::native::to_float(
            f64::from(e.mem.f32(node + high)) - f64::from(e.mem.f32(node + low)),
        )
    };
    let mut largest = 0.0f32;
    let first = width(e, 0x10, 0xc);
    if !(f64::from(first))
        .partial_cmp(&(e.mem.f64(SCALE_INFO_FLOOR)))
        .is_some_and(|order| order.is_lt())
    {
        largest = first;
    }
    let second = width(e, 0x18, 0x14);
    if !(f64::from(second))
        .partial_cmp(&(f64::from(largest)))
        .is_some_and(|order| order.is_lt())
    {
        largest = second;
    }
    let third = width(e, 0x20, 0x1c);
    if !(f64::from(third))
        .partial_cmp(&(f64::from(largest)))
        .is_some_and(|order| order.is_lt())
    {
        largest = third;
    }
    let quotient = rounded(e.mem.f64(SCALE_INFO_NUMERATOR) / f64::from(x87_quiet(largest)));
    let result = crate::native::to_float(rounded(quotient * e.mem.f64(SCALE_INFO_FACTOR)));
    e.mem.set_u32(out + 0xc, result.to_bits());
}

// Typed from 00e07c50
pub fn hkp_mopp_default_assembler_assemble_cut_and_terminal_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    third: Ptr,
) -> i32 {
    typed_call!(
        FAMILY,
        0x00e0_6b20,
        crate::havok::dispatch_ops::hkpmoppdefaultassembler::marking_stops_at_the_first_marked_node(
            e, node
        )
    );
    let generator = e.mem.u32(this.addr() + 0x10);
    let commands = e.mem.u32(this.addr() + 0x28).wrapping_add(1);
    e.mem.set_u32(this.addr() + 0x28, commands);
    let start = e.mem.u32(generator + 0xc);
    typed_call!(
        FAMILY,
        0x00e0_6e00,
        crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_terminals(
            e, this, node, second, third
        )
    );
    typed_call!(
        FAMILY,
        0x00e0_7550,
        crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_cut(
            e, this, node, third
        )
    );
    let generator = e.mem.u32(this.addr() + 0x10);
    let used = e.mem.u32(generator + 0xc);
    e.mem.set_u32(node.addr() + 0x5c, used);
    e.mem.set_u8(node.addr() + 0x38, 1);
    let generator = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e07ca0
pub fn hkp_mopp_default_assembler_assemble_non_terminal_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    rescale: Ptr,
) -> i32 {
    typed_call!(
        FAMILY,
        0x00e0_6b20,
        crate::havok::dispatch_ops::hkpmoppdefaultassembler::marking_stops_at_the_first_marked_node(
            e, node
        )
    );
    let generator = e.mem.u32(this.addr() + 0x10);
    let start = e.mem.u32(generator + 0xc);
    let vector = Ptr::<()>::new(e.mem.u32(node.addr() + 0x60));
    let code = e.call(0x00e0_6f20, &args![this, vector]).u32();
    let (high, low) = e.with_stack(8, |e, indices| {
        e.call(
            0x00e0_7880,
            &args![
                this,
                node,
                info,
                indices,
                Ptr::<()>::new(indices.addr() + 4),
            ],
        );
        (e.mem.i32(indices.addr()), e.mem.i32(indices.addr() + 4))
    });
    let later = e.mem.u32(node.addr() + 0x74);
    let later_end = e.mem.i32(later + 0x5c);
    let earlier = e.mem.u32(node.addr() + 0x70);
    let earlier_end = e.mem.i32(earlier + 0x5c);
    e.call(
        0x00e0_7680,
        &args![this, low, high, code as i32, earlier_end, later_end],
    );
    let difference = e
        .mem
        .u32(info.addr() + 0x34)
        .wrapping_sub(e.mem.u32(second.addr() + 0x34));
    if difference != 0 {
        typed_call!(FAMILY,0x00e0_6d70, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_check_and_add_properties(e, this, difference));
    }
    typed_call!(
        FAMILY,
        0x00e0_6db0,
        crate::havok::link_ops::hkpmoppdefaultassembler::writes_a_command_only_for_the_right_flags(
            e, this, node, second, info
        )
    );
    typed_call!(
        FAMILY,
        0x00e0_7550,
        crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_cut(
            e, this, node, info
        )
    );
    if e.mem.u8(rescale.addr()) != 0 {
        typed_call!(FAMILY,0x00e0_6cb0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_rescale(e, this, rescale));
    }
    let generator = e.mem.u32(this.addr() + 0x10);
    let used = e.mem.u32(generator + 0xc);
    e.mem.set_u32(node.addr() + 0x5c, used);
    e.mem.set_u8(node.addr() + 0x38, 1);
    let generator = e.mem.u32(this.addr() + 0x10);
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e07da0
pub fn hkp_mopp_default_assembler_pre_calc_cut_positions(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) {
    visit_hkp_mopp_default_assembler_pre_calc_cut_positions(e, this, node, parent, info)
}

fn visit_hkp_mopp_default_assembler_pre_calc_cut_positions(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    parent: Ptr,
    info: Ptr,
) {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    if e.mem.u8(node_addr + 0x38) != 0 {
        return;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        typed_call!(FAMILY,0x00e0_6730, crate::havok::dispatch_ops::hkpmoppdefaultassembler::extents_are_snapped_down_and_up_to_the_shift(e, info));
        typed_call!(FAMILY,0x00e0_7400, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_calc_term_cut(e, this, node, info));
        return;
    }
    if e.mem.u8(node_addr + 0x3a) == 1 {
        e.with_stack(0x14, |e, out| {
            typed_call!(FAMILY,0x00e0_7070, crate::havok::service_ops::hkpmoppdefaultassembler::requantising_copies_the_words_when_there_is_no_room(e, parent, info, out));
        });
    }
    typed_call!(FAMILY,0x00e0_6730, crate::havok::dispatch_ops::hkpmoppdefaultassembler::extents_are_snapped_down_and_up_to_the_shift(e, info));
    let vector: Ptr = Ptr::new(e.mem.u32(node_addr + 0x60));
    let code = e.call(0x00e0_6f20, &args![this, vector]).u32() as i32;
    e.with_stack(8, |e, indices| {
        e.call(
            0x00e0_7880,
            &args![
                this,
                node,
                info,
                indices,
                Ptr::<()>::new(indices.addr() + 4),
            ],
        );
    });
    let later = e.mem.u32(node_addr + 0x74);
    let earlier = e.mem.u32(node_addr + 0x70);
    for lane in 0..3u32 {
        let scale = x87_quiet(e.mem.f32(this_addr + 0x3c));
        let product = crate::native::to_float(rounded(
            f64::from(x87_quiet(e.mem.f32(this_addr + 0x54))) * f64::from(scale),
        ));
        e.call(FLOAT_TO_INT, &args![product.to_bits()]);
        e.mem.set_u32(node_addr + 0x44 + 4 * lane, 0);
        e.mem.set_u32(node_addr + 0x50 + 4 * lane, 0x7fff_ffff);
    }
    for child in [later, earlier] {
        if child == 0 {
            continue;
        }
        e.with_stack(0x48, |e, copy| {
            typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, info, Ptr::new(child), Ptr::<()>::new(this_addr + 0x30)))
            .cast::<()>();
            visit_hkp_mopp_default_assembler_pre_calc_cut_positions(e, this, Ptr::new(child), info, copy);
        });
        if child == later {
            if code <= 2 {
                e.mem
                    .set_u32(child.wrapping_add((code as u32).wrapping_mul(4)) + 0x44, 0);
            }
        } else if code <= 2 {
            e.mem.set_u32(
                child.wrapping_add((code as u32).wrapping_mul(4)) + 0x50,
                0x7fff_ffff,
            );
        }
        for lane in 0..3u32 {
            let flag = e.mem.i8(child + 0x3b + lane);
            let child_low = e.mem.i32(child + 0x44 + 4 * lane);
            let child_high = e.mem.i32(child + 0x50 + 4 * lane);
            if flag == 1 {
                if !(child_low > e.mem.i32(info_addr + 0x48 + 4 * lane))
                    && !(child_high < e.mem.i32(info_addr + 0x54 + 4 * lane))
                {
                    let current = e.mem.i8(node_addr + 0x3b + lane);
                    e.mem.set_i8(node_addr + 0x3b + lane, current.max(1));
                    e.mem.set_u8(child + 0x3b + lane, 0);
                }
            } else if flag == 2
                && !(child_low > e.mem.i32(info_addr + 0xc + 8 * lane))
                && !(child_high < e.mem.i32(info_addr + 0x10 + 8 * lane))
            {
                e.mem.set_u8(node_addr + 0x3b + lane, 2);
                e.mem.set_u8(child + 0x3b + lane, 0);
            }
            if e.mem.u8(child + 0x3b + lane) == 0 {
                let node_low = e.mem.i32(node_addr + 0x44 + 4 * lane);
                e.mem
                    .set_i32(node_addr + 0x44 + 4 * lane, node_low.max(child_low));
                let node_high = e.mem.i32(node_addr + 0x50 + 4 * lane);
                e.mem
                    .set_i32(node_addr + 0x50 + 4 * lane, node_high.min(child_high));
            }
        }
    }
}

// Typed from 00e08040
pub fn hkp_mopp_default_assembler_assemblesub_node(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
) -> i32 {
    visit_hkp_mopp_default_assembler_assemblesub_node(e, this, node, second, info)
}

fn visit_hkp_mopp_default_assembler_assemblesub_node(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
) -> i32 {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    if e.mem.u8(node_addr + 0x38) != 0 {
        return 3;
    }
    let level = e.mem.i32(info_addr);
    if !(level > e.mem.i32(this_addr + 0x18))
        && level % e.mem.i32(this_addr + 0x70) == 0
        && e.mem.u8(info_addr + 4) == 0
    {
        e.mem.set_u8(info_addr + 4, 1);
        let saved = e.mem.u32(this_addr + 0x18);
        let mut result = -1;
        if e.mem.u8(node_addr + 0x38) == 0 {
            loop {
                let generator = e.mem.u32(this_addr + 0x10);
                let used = e.mem.u32(generator + 0xc);
                result = e.with_stack(0x48, |e, copy| {
                    for word in 0..0x12u32 {
                        let value = e.mem.u32(info_addr + 4 * word);
                        e.mem.set_u32(copy.addr() + 4 * word, value);
                    }
                    visit_hkp_mopp_default_assembler_assemblesub_node(e, this, node, second, copy)
                });
                if e.mem.i32(this_addr + 0x28) > e.mem.i32(this_addr + 0x24) {
                    break;
                }
                let generator = e.mem.u32(this_addr + 0x10);
                if used == e.mem.u32(generator + 0xc) {
                    let limit = e.mem.i32(this_addr + 0x18);
                    if limit < 0 {
                        break;
                    }
                    let lowered = limit.wrapping_sub(e.mem.i32(this_addr + 0x70));
                    e.mem.set_i32(this_addr + 0x18, lowered);
                }
                if e.mem.u8(node_addr + 0x38) != 0 {
                    break;
                }
            }
        }
        e.mem.set_u32(this_addr + 0x18, saved);
        e.mem.set_u8(info_addr + 4, 0);
        return result;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        typed_call!(FAMILY,0x00e0_6b20, crate::havok::dispatch_ops::hkpmoppdefaultassembler::marking_stops_at_the_first_marked_node(e, node));
        let allowed = e.with_stack(4, |e, flag| {
            let flag = typed_call!(FAMILY,0x00e0_6af0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::the_limit_check_allows_small_nodes_and_levels_above_the_limit(e, this, flag, node, info))
                .cast::<()>();
            e.mem.u8(flag.addr()) != 0
        });
        if !allowed {
            return -1;
        }
        return typed_call!(FAMILY,0x00e0_7c50, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(e, this, node, second, info));
    }
    e.with_stack(0x14, |e, commands| {
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        typed_call!(FAMILY,0x00e0_7510, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_init_top_down(e, this, node, second, info, commands));
        let later = e.mem.u32(node_addr + 0x74);
        let mut later_result = -1;
        if later != 0 {
            later_result = e.with_stack(0x48, |e, copy| {
                typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, info, Ptr::new(later), Ptr::<()>::new(this_addr + 0x30)))
                .cast::<()>();
                visit_hkp_mopp_default_assembler_assemblesub_node(e, this, Ptr::new(later), info, copy)
            });
            if later_result >= 0 {
                typed_call!(FAMILY,0x00e0_6aa0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_release_node(e, this, Ptr::new(later)));
            }
        }
        let earlier = e.mem.u32(node_addr + 0x70);
        if earlier == 0 {
            return -1;
        }
        let earlier_result = e.with_stack(0x48, |e, copy| {
            typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, info, Ptr::new(earlier), Ptr::<()>::new(this_addr + 0x30)))
            .cast::<()>();
            visit_hkp_mopp_default_assembler_assemblesub_node(e, this, Ptr::new(earlier), info, copy)
        });
        if earlier_result < 0 {
            return -1;
        }
        typed_call!(FAMILY,0x00e0_6aa0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_release_node(e, this, Ptr::new(earlier)));
        if later_result < 0 {
            return -1;
        }
        let allowed = e.with_stack(4, |e, flag| {
            let flag = typed_call!(FAMILY,0x00e0_6af0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::the_limit_check_allows_small_nodes_and_levels_above_the_limit(e, this, flag, node, info))
                .cast::<()>();
            e.mem.u8(flag.addr()) != 0
        });
        if !allowed {
            return -1;
        }
        let commands_count = e.mem.u32(this_addr + 0x28).wrapping_add(1);
        e.mem.set_u32(this_addr + 0x28, commands_count);
        typed_call!(FAMILY,0x00e0_7ca0, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_non_terminal_command(e, this, node, second, info, commands))
        .wrapping_add(earlier_result)
        .wrapping_add(later_result)
    })
}

// Typed from 00e08470
pub fn hkp_mopp_default_assembler_assemble_jump_chunk_command(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
) -> i32 {
    let (this_addr, node_addr) = (this.addr(), node.addr());
    let generator = e.mem.u32(this_addr + 0x10);
    let start = e.mem.u32(generator + 0xc);
    let target = e.mem.u32(node_addr + 0x40);
    typed_call!(
        FAMILY,
        0x00e0_6c20,
        crate::havok::service_ops::hkpmoppdefaultassembler::the_raw_word_command_returns_five(
            e, this, target
        )
    );
    let generator = e.mem.u32(this_addr + 0x10);
    let used = e.mem.u32(generator + 0xc);
    e.mem.set_u32(node_addr + 0x5c, used);
    e.mem.set_u8(node_addr + 0x38, 1);
    let generator = e.mem.u32(this_addr + 0x10);
    let slot = array_push_slot(e, generator + 0x14);
    let target = e.mem.u32(node_addr + 0x40);
    e.mem.set_u32(slot + 4, target);
    e.mem.set_u32(slot, used);
    let generator = e.mem.u32(this_addr + 0x10);
    typed_call!(
        FAMILY,
        0x00e0_6480,
        crate::havok::registry::hkp_mopp_code_generator_validate_jump_commands(
            e,
            Ptr::new(generator)
        )
    );
    used.wrapping_sub(start) as i32
}

// Typed from 00e084f0
pub fn hkp_mopp_default_assembler_calc_chunk_points(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    terminals_out: Ptr,
) -> i32 {
    visit_hkp_mopp_default_assembler_calc_chunk_points(e, this, node, second, info, terminals_out)
}

fn visit_hkp_mopp_default_assembler_calc_chunk_points(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    terminals_out: Ptr,
) -> i32 {
    let (this_addr, node_addr, second_addr, info_addr, out) = (
        this.addr(),
        node.addr(),
        second.addr(),
        info.addr(),
        terminals_out.addr(),
    );
    if terminal_embedder(e, this_addr) != 0 {
        let carried = e.mem.u32(second_addr + 0x34);
        e.mem.set_u32(info_addr + 0x34, carried);
    }
    if e.mem.u8(node_addr + 4) != 0 {
        if terminal_embedder(e, this_addr) != 0 {
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(info_addr + 0x34, first);
        }
        let start = generator_used(e, this_addr);
        typed_call!(FAMILY,0x00e0_7c50, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(e, this, node, second, info));
        let size = generator_used(e, this_addr).wrapping_sub(start) as i32;
        let terminals = e.mem.u32(node_addr + 0x60);
        array_push_word_from(e, out, terminals);
        let terminals = e.mem.u32(node_addr + 0x60);
        let first = e.mem.u32(terminals);
        let embedder = terminal_embedder(e, this_addr);
        if embedder == 0 {
            return size;
        }
        let added = e.with_stack(4, |e, word| {
            e.mem.set_u32(word.addr(), first);
            e.vcall(embedder, 4, &args![word, 1u32]).i32()
        });
        return added.wrapping_add(size);
    }
    e.with_stack(0x80, |e, frame| {
        let copy = Ptr::new(frame.addr());
        let later_list = frame.addr() + 0x48;
        let earlier_list = frame.addr() + 0x54;
        let merged = frame.addr() + 0x60;
        let commands = Ptr::new(frame.addr() + 0x6c);
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        typed_call!(FAMILY,0x00e0_7510, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_init_top_down(e, this, node, second, info, commands));
        let carried = e.mem.u32(second_addr + 0x34);
        e.mem.set_u32(info_addr + 0x34, carried);
        for list in [later_list, earlier_list, merged] {
            e.mem.set_u32(list, 0);
            e.mem.set_u32(list + 4, 0);
            e.mem.set_u32(list + 8, 0x8000_0000);
        }
        let mut totals = [0i32; 2];
        let mut used = [0i32; 3];
        for (side, (child_offset, list)) in [(0x74u32, later_list), (0x70, earlier_list)]
            .into_iter()
            .enumerate()
        {
            let child = Ptr::new(e.mem.u32(node_addr + child_offset));
            typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, info, child, Ptr::<()>::new(this_addr + 0x30)))
            .cast::<()>();
            let start = generator_used(e, this_addr);
            visit_hkp_mopp_default_assembler_calc_chunk_points(
                e,
                this,
                child,
                info,
                copy,
                Ptr::new(list),
            );
            let size = generator_used(e, this_addr).wrapping_sub(start) as i32;
            used[side] = size;
            totals[side] = size;
            let embedder = terminal_embedder(e, this_addr);
            if embedder != 0 && e.mem.u32(list + 4) != 0 {
                let data = e.mem.u32(list);
                let count = e.mem.u32(list + 4);
                let added = e.vcall(embedder, 4, &args![data, count]).i32();
                totals[side] = added.wrapping_add(size);
            }
        }
        let start = generator_used(e, this_addr);
        typed_call!(FAMILY,0x00e0_7ca0, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_non_terminal_command(e, this, node, second, info, commands));
        used[2] = generator_used(e, this_addr).wrapping_sub(start) as i32;
        array_insert(e, merged, 0, later_list);
        let at = e.mem.u32(merged + 4);
        array_insert(e, merged, at, earlier_list);
        let mut sum = used[1].wrapping_add(used[2]).wrapping_add(used[0]);
        let embedder = terminal_embedder(e, this_addr);
        if embedder != 0 && e.mem.u32(merged + 4) != 0 {
            let data = e.mem.u32(merged);
            let count = e.mem.u32(merged + 4);
            sum = sum.wrapping_add(e.vcall(embedder, 4, &args![data, count]).i32());
        }
        let mut later_jumped = false;
        let mut earlier_jumped = false;
        let table_limit = |e: &Engine| {
            let table = e.mem.u32(this_addr + 0x14);
            e.mem.i32(table).wrapping_sub(e.mem.i32(table + 0x20))
        };
        if sum >= table_limit(e) {
            loop {
                let table = e.mem.u32(this_addr + 0x14);
                let chunk = e.mem.u32(table + 0x14);
                let slot = array_push_slot(e, table + 0x10);
                let (chosen_total, chosen_used, child) = if totals[1] > totals[0] {
                    let chosen = (totals[1], used[1], e.mem.u32(node_addr + 0x70));
                    totals[1] = 5;
                    earlier_jumped = true;
                    sum = if later_jumped {
                        used[2].wrapping_add(10)
                    } else {
                        used[2].wrapping_add(totals[0]).wrapping_add(5)
                    };
                    chosen
                } else {
                    let chosen = (totals[0], used[0], e.mem.u32(node_addr + 0x74));
                    totals[0] = 5;
                    later_jumped = true;
                    sum = if earlier_jumped {
                        used[2].wrapping_add(10)
                    } else {
                        used[2].wrapping_add(totals[1]).wrapping_add(5)
                    };
                    chosen
                };
                let reserve = e.mem.i32(table + 0x20);
                let target = reserve.wrapping_add(chosen_total).wrapping_add(5);
                e.mem.set_i32(slot + 4, target);
                e.mem.set_u32(child + 0x40, chunk);
                let shrink = 5i32.wrapping_sub(chosen_used);
                let generator = e.mem.u32(this_addr + 0x10);
                let count = e.mem.i32(generator + 0xc).wrapping_add(shrink);
                e.mem.set_i32(generator + 0xc, count);
                if later_jumped {
                    let later = e.mem.u32(node_addr + 0x74);
                    let position = e.mem.i32(later + 0x5c).wrapping_add(shrink);
                    e.mem.set_i32(later + 0x5c, position);
                }
                let earlier = e.mem.u32(node_addr + 0x70);
                let position = e.mem.i32(earlier + 0x5c).wrapping_add(shrink);
                e.mem.set_i32(earlier + 0x5c, position);
                let position = e.mem.i32(node_addr + 0x5c).wrapping_add(shrink);
                e.mem.set_i32(node_addr + 0x5c, position);
                if sum < table_limit(e) {
                    break;
                }
            }
        }
        e.mem.set_u32(out + 4, 0);
        if !later_jumped {
            array_insert(e, out, 0, later_list);
        }
        if !earlier_jumped {
            let at = e.mem.u32(out + 4);
            array_insert(e, out, at, earlier_list);
        }
        array_release(e, merged);
        array_release(e, earlier_list);
        array_release(e, later_list);
        sum
    })
}

// Typed from 00e08a60
pub fn hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    chunk: i32,
    list: Ptr,
) {
    visit_hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
        e, this, node, second, info, chunk, list,
    )
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: Ptr,
    info: Ptr,
    chunk: i32,
    list: Ptr,
) {
    let (this_addr, node_addr, info_addr) = (this.addr(), node.addr(), info.addr());
    let target = e.mem.i32(node_addr + 0x40);
    if target > 0 && e.mem.u8(info_addr + 4) == 0 {
        let saved = e.mem.u32(this_addr + 0x10);
        let table = e.mem.u32(this_addr + 0x14);
        let records = e.mem.u32(table + 0x10);
        let record = records.wrapping_add((target as u32).wrapping_mul(8));
        let capacity = e.mem.u32(record + 4);
        e.with_stack(0x20, |e, temporary| {
            typed_call!(FAMILY,0x00e0_65f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(e, temporary, capacity));
            e.mem.set_u32(this_addr + 0x10, temporary.addr());
            e.with_stack(0xc, |e, terminals| {
                e.mem.set_u32(terminals.addr(), 0);
                e.mem.set_u32(terminals.addr() + 4, 0);
                e.mem.set_u32(terminals.addr() + 8, 0x8000_0000);
                e.mem.set_u8(info_addr + 4, 1);
                visit_hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
                    e, this, node, second, info, target, terminals,
                );
                if terminal_embedder(e, this_addr) != 0 {
                    let used = generator_used(e, this_addr).wrapping_add(5);
                    let aligned = (used.wrapping_neg() & 3).wrapping_add(used);
                    let count = e.mem.i32(terminals.addr() + 4);
                    typed_call!(FAMILY,0x00e0_6c40, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_data_offset(e, this, aligned as i32, count));
                }
                let allocator = router_allocator(e);
                let object = e.vcall(allocator, 4, &args![0x20u32]).u32();
                e.mem.set_u16(object + 4, 0x20);
                let capacity = e.mem.u32(record + 4);
                let generator = typed_call!(FAMILY,0x00e0_65f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(e, Ptr::new(object), capacity)).addr();
                e.mem.set_u32(record, generator);
                let source = e.mem.u32(this_addr + 0x10);
                let assembler = e.mem.u32(this_addr + 0x14);
                typed_call!(FAMILY,0x00e0_8380, crate::havok::service_ops::hkpmoppdefaultassembler::copy_code_and_embed_terminals(e, Ptr::new(generator), Ptr::new(assembler), Ptr::new(source), terminals));
                let source = e.mem.u32(this_addr + 0x10);
                e.mem.set_u32(source + 0x18, 0);
                array_release(e, terminals.addr());
            });
            typed_call!(FAMILY,0x00e0_6650, crate::havok::dispatch_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_destructor(e, temporary));
        });
        e.mem.set_u32(this_addr + 0x10, saved);
        typed_call!(FAMILY,0x00e0_8470, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_jump_chunk_command(e, this, node));
        return;
    }
    if e.mem.u8(node_addr + 4) != 0 {
        typed_call!(FAMILY,0x00e0_7c50, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_cut_and_terminal_command(e, this, node, second, info));
        let terminals = e.mem.u32(node_addr + 0x60);
        array_push_word_from(e, list.addr(), terminals + 0x10);
        return;
    }
    e.with_stack(0x14, |e, commands| {
        e.mem.set_u8(commands.addr(), 0);
        e.mem.set_i32(commands.addr() + 4, -1);
        typed_call!(FAMILY,0x00e0_7510, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_init_top_down(e, this, node, second, info, commands));
        for child_offset in [0x74u32, 0x70] {
            let child = Ptr::new(e.mem.u32(node_addr + child_offset));
            e.with_stack(0x48, |e, copy| {
                typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, copy, info, child, Ptr::<()>::new(this_addr + 0x30)))
                .cast::<()>();
                visit_hkp_mopp_default_assembler_assemble_sub_node_into_chunks(
                    e, this, child, info, copy, chunk, list,
                );
            });
        }
        typed_call!(FAMILY,0x00e0_7ca0, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_non_terminal_command(e, this, node, second, info, commands));
    });
}

// Typed from 00e08cc0
pub fn hkp_mopp_default_assembler_assemble(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    owner: u32,
    command_limit: i32,
) {
    let this_addr = this.addr();
    let node_addr = node.addr();
    e.mem.set_u32(this_addr + 0xc, owner);
    e.mem.set_i32(this_addr + 0x24, command_limit);
    e.mem.set_u32(this_addr + 0x28, 0);
    e.vcall(this_addr, 0x18, &args![node, this_addr + 0x30]);
    if node_addr == 0 {
        return;
    }
    let bits = significant_bits(e.mem.u32(node_addr + 0x28));
    e.mem.set_i32(this_addr + 0x18, bits);
    e.mem.set_i32(this_addr + 0x1c, bits >> 1);
    let step = e.mem.i32(this_addr + 0x70);
    let range = (bits / step)
        .wrapping_add(2)
        .wrapping_mul(step)
        .wrapping_sub(1);
    e.mem.set_i32(this_addr + 0x18, range);
    let origin = Ptr::new(this_addr + 0x30);
    e.with_stack(0x184, |e, frame| {
        let at = |offset: u32| Ptr::new(frame.addr() + offset);
        let (info_a, info_b, info_c, info_d) = (at(0x20), at(0x68), at(0x130), at(0xe8));
        build_root_info(e, info_a, node, origin);
        typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, info_b, info_a, node, origin))
            .cast::<()>();
        typed_call!(FAMILY,0x00e0_7160, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_pre_calc_scale(e, this, node, info_a, info_b));
        build_root_info(e, info_b, node, origin);
        typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, info_c, info_b, node, origin))
            .cast::<()>();
        typed_call!(FAMILY,0x00e0_7da0, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_pre_calc_cut_positions(e, this, node, info_b, info_c));
        typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, info_d, info_a, node, origin))
            .cast::<()>();
        if e.mem.u32(this_addr + 0x14) == 0 {
            typed_call!(FAMILY,0x00e0_8040, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemblesub_node(e, this, node, info_a, info_d));
            return;
        }
        e.mem.set_u32(node_addr + 0x40, 0);
        let table = e.mem.u32(this_addr + 0x14);
        array_push_slot(e, table + 0x10);
        let saved = e.mem.u32(this_addr + 0x10);
        typed_call!(FAMILY,0x00e0_95d0, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_construct(e, info_b, info_a, node, origin))
            .cast::<()>();
        let list = at(0x10);
        let temporary = at(0xc8);
        e.mem.set_u32(list.addr(), 0);
        e.mem.set_u32(list.addr() + 4, 0);
        e.mem.set_u32(list.addr() + 8, 0x8000_0000);
        typed_call!(FAMILY,0x00e0_65f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(e, temporary, 0x10_0000u32));
        e.mem.set_u32(this_addr + 0x10, temporary.addr());
        typed_call!(FAMILY,0x00e0_84f0, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_calc_chunk_points(e, this, node, info_a, info_b, list));
        let chunk = e.mem.u32(node_addr + 0x40);
        typed_call!(FAMILY,0x00e0_8240, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(e, this, node, chunk, 0));
        typed_call!(FAMILY,0x00e0_6650, crate::havok::dispatch_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_destructor(e, temporary));
        array_release(e, list.addr());
        typed_call!(FAMILY,0x00e0_65f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(e, temporary, 0x10_0000u32));
        e.mem.set_u32(this_addr + 0x10, temporary.addr());
        let chunk = e.mem.i32(node_addr + 0x40);
        typed_call!(FAMILY,0x00e0_8a60, crate::havok::link_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_assemble_sub_node_into_chunks(e, this, node, info_a, info_d, chunk, list));
        if terminal_embedder(e, this_addr) != 0 {
            let used = generator_used(e, this_addr).wrapping_add(5);
            let aligned = (used.wrapping_neg() & 3).wrapping_add(used);
            let count = e.mem.i32(list.addr() + 4);
            typed_call!(FAMILY,0x00e0_6c40, crate::havok::service_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_add_data_offset(e, this, aligned as i32, count));
        }
        let assembler = e.mem.u32(this_addr + 0x14);
        e.mem.set_u32(this_addr + 0x10, saved);
        typed_call!(FAMILY,0x00e0_8380, crate::havok::service_ops::hkpmoppdefaultassembler::copy_code_and_embed_terminals(e, Ptr::new(saved), Ptr::new(assembler), temporary, list));
        let table = e.mem.u32(this_addr + 0x14);
        let records = e.mem.u32(table + 0x10);
        let record = records.wrapping_add(e.mem.u32(node_addr + 0x40).wrapping_mul(8));
        let generator = e.mem.u32(this_addr + 0x10);
        e.mem.set_u32(record, generator);
        e.call(ADD_REFERENCE, &args![generator]);
        let generator = e.mem.u32(this_addr + 0x10);
        let used = e.mem.u32(generator + 0xc);
        e.mem.set_u32(record + 4, used);
        typed_call!(FAMILY,0x00e0_6650, crate::havok::dispatch_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_destructor(e, temporary));
        array_release(e, list.addr());
    });
}

// Typed from 00e090c0
pub fn the_constructor_lays_out_thirteen_normalized_planes(
    e: &mut Engine,
    this: Ptr,
    settings: Ptr,
    generator: u32,
    third: u32,
) -> Ptr {
    let this_addr = this.addr();
    e.mem.set_u16(this_addr + 6, 1);
    e.mem.set_u32(this_addr, ASSEMBLER_VTABLE);
    e.mem.set_u32(this_addr + 0x40, 0);
    e.mem.set_u32(this_addr + 0x44, 0);
    e.mem.set_u32(this_addr + 0x48, 0x8000_0000);
    let allocator = router_allocator(e);
    let (block, granted) = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 0x1a0);
        let block = e.vcall(allocator, 0xc, &args![size]).u32();
        (block, e.mem.i32(size.addr()))
    });
    let count = granted.wrapping_add((granted >> 31) & 0x1f) >> 5;
    let flags = if count == 0 {
        0x8000_0000
    } else {
        count as u32
    };
    e.mem.set_u32(this_addr + 0x40, block);
    e.mem.set_i32(this_addr + 0x44, count);
    e.mem.set_u32(this_addr + 0x48, flags);
    let float_a = e.mem.u32(PLANE_FIFTH);
    let half = e.mem.u32(PLANE_HALF);
    let float_b = e.mem.u32(PLANE_TWENTIETH);
    let zero = e.mem.u32(SPLIT_LANE_FILL);
    let one = e.mem.u32(PLANE_ONE);
    let negative_one = e.mem.u32(PLANE_NEGATIVE_ONE);
    let quarter = e.mem.u32(PLANE_QUARTER);
    let three_tenths = e.mem.u32(PLANE_THREE_TENTHS);
    let small = e.mem.u32(PLANE_VALUE_32);
    let large = e.mem.u32(PLANE_VALUE_34);
    let three = e.mem.u32(PLANE_THREE);
    e.mem.set_u32(this_addr + 0x50, x87_quiet_bits(half));
    e.mem.set_u32(this_addr + 0x54, x87_quiet_bits(float_a));
    e.mem.set_u32(this_addr + 0x58, 1.0f32.to_bits());
    e.mem.set_u32(this_addr + 0x70, 5);
    store_lanes(e, this_addr + 0x60, [float_a, float_a, float_b, zero]);
    e.mem.set_u8(this_addr + 0x74, 1);
    let lane = |direction: i8| match direction {
        0 => zero,
        1 => one,
        _ => negative_one,
    };
    for (offset, [x, y, z]) in PLANE_DIRECTIONS {
        store_lanes(e, block + offset, [lane(x), lane(y), lane(z), zero]);
    }
    let extras = [
        (0x010u32, 0u32),
        (0x030, 0),
        (0x050, 0),
        (0x070, x87_quiet_bits(float_a)),
        (0x090, x87_quiet_bits(float_a)),
        (0x0b0, x87_quiet_bits(float_a)),
        (0x0d0, x87_quiet_bits(quarter)),
        (0x0f0, x87_quiet_bits(quarter)),
        (0x110, x87_quiet_bits(quarter)),
        (0x130, x87_quiet_bits(three_tenths)),
        (0x150, x87_quiet_bits(small)),
        (0x170, x87_quiet_bits(small)),
        (0x190, x87_quiet_bits(large)),
    ];
    for (offset, bits) in extras {
        e.mem.set_u32(block + offset, bits);
    }
    for index in 0..13u32 {
        let at = block + 0x20 * index;
        let direction = load_lanes(e, at);
        let squares = lanes_op(direction, direction, mul);
        let length = lane_sum(squares);
        let estimate = rsqrt_estimate(f32::from_bits(length)).to_bits();
        let scaled = sse(sse(length, estimate, mul), estimate, mul);
        let correction = sse(three, scaled, sub);
        let factor = sse(sse(half, estimate, mul), correction, mul);
        let factor = if f32::from_bits(length) == 0.0 {
            0
        } else {
            factor
        };
        store_lanes(e, at, lanes_op([factor; 4], direction, mul));
        e.mem.set_u32(at + 0x14, index);
    }
    typed_call!(FAMILY,0x00e0_7d60, crate::havok::dispatch_ops::hkpmoppdefaultassembler::the_settings_are_copied_into_the_assembler(e, this, settings));
    e.mem.set_u32(this_addr + 8, third);
    e.mem.set_u32(this_addr + 0x10, generator);
    e.mem.set_u32(this_addr + 0xc, 0);
    this
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
