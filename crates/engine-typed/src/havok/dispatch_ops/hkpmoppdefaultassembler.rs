use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn snap_down(value: i32, shift: u32) -> i32 {
    value.wrapping_shr(shift).wrapping_shl(shift)
}
fn snap_up(value: i32, shift: u32) -> i32 {
    value
        .wrapping_shr(shift)
        .wrapping_add(1)
        .wrapping_shl(shift)
}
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
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    [0, 1, 2, 3].map(|lane| e.mem.u32(addr + 4 * lane))
}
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
const ASSEMBLER_VTABLE: u32 = 0x010e_a5dc;
const BASE_ASSEMBLER_VTABLE: u32 = 0x0102_e388;
const FLOOR_TO_INT: u32 = 0x00cb_fe20;
fn significant_bits(mut value: u32) -> i32 {
    let mut bits = 0;
    while value != 0 {
        value >>= 1;
        bits += 1;
    }
    bits
}
// Typed from 00e066f0
pub fn hkp_mopp_assembler_node_info_update_offset_and_spread(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) {
    let (this, other) = (this.addr(), other.addr());
    let width = e
        .mem
        .u32(other + 0x28)
        .wrapping_sub(e.mem.u32(other + 0x24));
    e.mem.set_u32(this + 0x38, width);
    let count = e.mem.u32(other + 0x2c);
    e.mem.set_u32(this + 0x3c, count);
    if 0 < e.mem.i32(other + 0x2c) {
        let mut index = 0i32;
        let mut written = this + 0x44;
        let mut read = other + 0x30;
        loop {
            let first = e.mem.u32(read);
            e.mem.set_u32(written - 4, first);
            let spread = e.mem.u32(read + 4).wrapping_sub(e.mem.u32(read));
            e.mem.set_u32(written, spread);
            index += 1;
            read += 4;
            written += 4;
            if index >= e.mem.i32(other + 0x2c) {
                break;
            }
        }
    }
}

// Typed from 00e06730
pub fn extents_are_snapped_down_and_up_to_the_shift(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let shift = e.mem.u32(this + 0x24);
    let value = snap_up(e.mem.i32(this + 0x10), shift);
    e.mem.set_i32(this + 0x54, value);
    let value = snap_down(e.mem.i32(this + 0xc), shift);
    e.mem.set_i32(this + 0x48, value);
    let shift = e.mem.u32(this + 0x24);
    let value = snap_down(e.mem.i32(this + 0x14), shift);
    e.mem.set_i32(this + 0x4c, value);
    let value = snap_up(e.mem.i32(this + 0x18), shift);
    e.mem.set_i32(this + 0x58, value);
    let shift = e.mem.u32(this + 0x24);
    let value = snap_down(e.mem.i32(this + 0x1c), shift);
    e.mem.set_i32(this + 0x50, value);
    let value = snap_up(e.mem.i32(this + 0x20), shift);
    e.mem.set_i32(this + 0x5c, value);
}

// Typed from 00e067b0
pub fn hkp_mopp_code_generator_add_command8(e: &mut Engine, this: Ptr, command: u8, value: u8) {
    generator_push(e, this.addr(), value);
    generator_push(e, this.addr(), command);
}

// Typed from 00e06800
pub fn hkp_mopp_code_generator_add_command16(e: &mut Engine, this: Ptr, command: u8, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, (value >> 8).to_le_bytes()[0]);
    generator_push(e, generator, command);
}

// Typed from 00e06880
pub fn hkp_mopp_code_generator_add_command24(e: &mut Engine, this: Ptr, command: u8, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, (value >> 8).to_le_bytes()[0]);
    generator_push(e, generator, (value >> 16).to_le_bytes()[0]);
    generator_push(e, generator, command);
}

// Typed from 00e06920
pub fn hkp_mopp_code_generator_add_param24(e: &mut Engine, this: Ptr, value: i32) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, (value >> 8).to_le_bytes()[0]);
    generator_push(e, generator, (value >> 16).to_le_bytes()[0]);
}

// Typed from 00e069a0
pub fn commands_write_the_value_bytes_then_the_command(
    e: &mut Engine,
    this: Ptr,
    command: u8,
    value: u32,
) {
    let generator = this.addr();
    generator_push(e, generator, value.to_le_bytes()[0]);
    generator_push(e, generator, (value >> 8).to_le_bytes()[0]);
    generator_push(e, generator, (value >> 16).to_le_bytes()[0]);
    generator_push(e, generator, (value >> 24) as u8);
    generator_push(e, generator, command);
}

// Typed from 00e06a60
pub fn hkp_mopp_code_generator_pad(e: &mut Engine, this: Ptr, count: i32) {
    for _ in 0..count.max(0) {
        generator_push(e, this.addr(), 0xcd);
    }
}

// Typed from 00e06aa0
pub fn hkp_mopp_default_assembler_release_node(e: &mut Engine, this: Ptr, node: Ptr) {
    let (this, node) = (this.addr(), node.addr());
    if e.mem.u8(node + 4) == 0 && e.mem.u8(this + 0x74) != 0 {
        let owner = e.mem.u32(this + 0xc);
        let first = e.mem.u32(node + 0x70);
        e.vcall(owner, 0xc, &args![first]);
        let owner = e.mem.u32(this + 0xc);
        let second = e.mem.u32(node + 0x74);
        e.vcall(owner, 0xc, &args![second]);
        e.mem.set_u32(node + 0x70, 0);
        e.mem.set_u32(node + 0x74, 0);
    }
}

// Typed from 00e06af0
pub fn the_limit_check_allows_small_nodes_and_levels_above_the_limit(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    node: Ptr,
    limit: Ptr,
) -> Ptr {
    if e.mem.i32(node.addr() + 8) < 0x16 {
        e.mem.set_u8(out.addr(), 1);
        return out;
    }
    let value = e.mem.i32(limit.addr());
    let flag = u8::from(value > e.mem.i32(this.addr() + 0x18));
    e.mem.set_u8(out.addr(), flag);
    out
}

// Typed from 00e06b20
pub fn marking_stops_at_the_first_marked_node(e: &mut Engine, node: Ptr) {
    let mut node = node.addr();
    while node != 0 {
        if e.mem.u8(node + 0x39) != 0 {
            break;
        }
        e.mem.set_u8(node + 0x39, 1);
        node = e.mem.u32(node);
    }
}

// Typed from 00e06cb0
pub fn hkp_mopp_default_assembler_add_rescale(e: &mut Engine, this: Ptr, info: Ptr) {
    for offset in [0x10, 0xc, 8, 4] {
        let generator = e.mem.u32(this.addr() + 0x10);
        let byte = e.mem.u8(info.addr() + offset);
        generator_push(e, generator, byte);
    }
}

// Typed from 00e07040
pub fn the_shift_available_is_the_shift_minus_the_excess_of_the_size(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
) -> i32 {
    let limit = e.mem.i32(second.addr() + 8).wrapping_sub(8).max(0);
    let shift = e.mem.i32(first.addr() + 0x24);
    let result = shift.wrapping_sub(limit);
    if result > shift {
        shift
    } else {
        result
    }
}

// Typed from 00e07400
pub fn hkp_mopp_default_assembler_calc_term_cut(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let (this, first, second) = (this.addr(), first.addr(), second.addr());
    for lane in 0..3u32 {
        let shift = e.mem.u32(second + 0x24);
        let width = crate::native::to_float(
            f64::from(e.mem.f32(first + 0x10 + 8 * lane))
                - f64::from(e.mem.f32(first + 0xc + 8 * lane)),
        );
        let power = f64::from(1i32.wrapping_shl(shift));
        let mut quotient = crate::native::to_float(power / f64::from(e.mem.f32(this + 0x3c)));
        let limit = x87_quiet(e.mem.f32(this + 0x58));
        if f64::from(limit).partial_cmp(&f64::from(quotient)) != Some(std::cmp::Ordering::Less) {
            quotient = limit;
        }
        let extent = x87_quiet(e.mem.f32(this + 0x60 + 4 * lane));
        if f64::from(extent) > f64::from(width)
            && f64::from(quotient).partial_cmp(&f64::from(extent)) != Some(std::cmp::Ordering::Less)
        {
            quotient = extent;
        }
        let scale = x87_quiet(e.mem.f32(this + 0x3c));
        let product = crate::native::to_float(rounded(f64::from(scale) * f64::from(quotient)));
        let n = e.call(FLOAT_TO_INT, &args![product.to_bits()]).u32();
        let low = e.mem.u32(second + 0xc + 8 * lane).wrapping_sub(n);
        e.mem.set_u32(first + 0x44 + 4 * lane, low);
        let high = e
            .mem
            .u32(second + 0x10 + 8 * lane)
            .wrapping_add(n)
            .wrapping_add(1);
        e.mem.set_u32(first + 0x50 + 4 * lane, high);
    }
}

// Typed from 00e07d60
pub fn the_settings_are_copied_into_the_assembler(e: &mut Engine, this: Ptr, source: Ptr) {
    let (this, source) = (this.addr(), source.addr());
    for lane in 0..3u32 {
        let bits = x87_quiet_bits(e.mem.u32(source + 4 * lane));
        e.mem.set_u32(this + 0x50 + 4 * lane, bits);
    }
    let lanes = load_lanes(e, source + 0x10);
    store_lanes(e, this + 0x60, lanes);
    let word = e.mem.u32(source + 0x20);
    e.mem.set_u32(this + 0x70, word);
    let byte = e.mem.u8(source + 0x24);
    e.mem.set_u8(this + 0x74, byte);
}

// Typed from 00e08240
pub fn hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: u32,
    third: u32,
) -> u32 {
    visit_hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(e, this, node, second, third)
}

fn visit_hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    second: u32,
    third: u32,
) -> u32 {
    let (this_addr, node_addr) = (this.addr(), node.addr());
    e.mem.set_u8(node_addr + 0x38, 0);
    let (chunk, mut counter) = if e.mem.i32(node_addr + 0x40) >= 0 {
        (e.mem.u32(node_addr + 0x40), 0)
    } else {
        (second, third)
    };
    let table = e.mem.u32(this_addr + 0x14);
    if e.mem.u32(table + 0x1c) != 0 {
        e.mem.set_u32(node_addr + 0x24, counter);
    }
    if e.mem.u8(node_addr + 4) != 0 {
        let table = e.mem.u32(this_addr + 0x14);
        if e.mem.u32(table + 0x1c) != 0 {
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(terminals + 0x10, first);
            let table = e.mem.u32(this_addr + 0x14);
            let slot = array_push_slot(e, table + 4);
            e.mem.set_u32(slot + 4, (chunk << 8) | counter);
            let terminals = e.mem.u32(node_addr + 0x60);
            let first = e.mem.u32(terminals);
            e.mem.set_u32(slot, first);
            let terminals = e.mem.u32(node_addr + 0x60);
            e.mem.set_u32(terminals, counter);
            counter = counter.wrapping_add(1);
        }
    } else {
        let later = Ptr::new(e.mem.u32(node_addr + 0x74));
        let after_later = visit_hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
            e, this, later, chunk, counter,
        );
        let earlier = Ptr::new(e.mem.u32(node_addr + 0x70));
        counter = visit_hkp_mopp_default_assembler_calc_terminal_ids_for_chunks(
            e,
            this,
            earlier,
            chunk,
            after_later,
        );
    }
    let table = e.mem.u32(this_addr + 0x14);
    if e.mem.u32(table + 0x1c) != 0 {
        e.mem.set_u32(node_addr + 0x24, 0);
        e.mem.set_u32(node_addr + 0x28, counter);
    }
    if e.mem.i32(node_addr + 0x40) < 0 {
        counter
    } else {
        third
    }
}

// Typed from 00e08320
pub fn copy_jump_command_info(e: &mut Engine, destination: Ptr, source: Ptr, offset: i32) {
    let (destination, source) = (destination.addr(), source.addr());
    let mut index = 0u32;
    if 0 < e.mem.i32(source + 4) {
        loop {
            let slot = array_push_slot(e, destination);
            let data = e.mem.u32(source);
            let second = e.mem.u32(data.wrapping_add(index.wrapping_mul(8)) + 4);
            e.mem.set_u32(slot + 4, second);
            let data = e.mem.u32(source);
            let first = e
                .mem
                .u32(data.wrapping_add(index.wrapping_mul(8)))
                .wrapping_add(offset as u32);
            index += 1;
            e.mem.set_u32(slot, first);
            if index as i32 >= e.mem.i32(source + 4) {
                break;
            }
        }
    }
}

// Typed from 00e09450
pub fn hkp_mopp_default_assembler_destruct(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, ASSEMBLER_VTABLE);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let flags = e.mem.u32(this + 0x48);
    e.mem.set_u32(this + 0x44, 0);
    if flags as i32 >= 0 {
        let data = e.mem.u32(this + 0x40);
        e.vcall(allocator, 0x10, &args![data, (flags & 0x3fff_ffff) << 5]);
    }
    e.mem.set_u32(this + 0x40, 0);
    e.mem.set_u32(this + 0x48, 0x8000_0000);
    e.mem.set_u32(this, BASE_ASSEMBLER_VTABLE);
}

// Typed from 00e094a0
pub fn hkp_mopp_assembler_node_info_update_extents(
    e: &mut Engine,
    this: Ptr,
    node: Ptr,
    origin: Ptr,
) {
    let (this, node, origin) = (this.addr(), node.addr(), origin.addr());
    for lane in 0..3u32 {
        let scale = x87_quiet(e.mem.f32(origin + 0xc));
        let difference = rounded(
            f64::from(e.mem.f32(node + 0xc + 8 * lane)) - f64::from(e.mem.f32(origin + 4 * lane)),
        );
        let product = crate::native::to_float(rounded(difference * f64::from(scale)));
        let low = e.call(FLOOR_TO_INT, &args![product.to_bits()]).u32();
        e.mem.set_u32(this + 0xc + 8 * lane, low);
        let scale = x87_quiet(e.mem.f32(origin + 0xc));
        let difference = rounded(
            f64::from(e.mem.f32(node + 0x10 + 8 * lane)) - f64::from(e.mem.f32(origin + 4 * lane)),
        );
        let product = crate::native::to_float(rounded(difference * f64::from(scale)));
        let high = e
            .call(FLOOR_TO_INT, &args![product.to_bits()])
            .u32()
            .wrapping_add(1);
        e.mem.set_u32(this + 0x10 + 8 * lane, high);
    }
}

// Typed from 00e09540
pub fn hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut widest = e.mem.i32(this + 0x10).wrapping_sub(e.mem.i32(this + 0xc));
    let second = e.mem.i32(this + 0x18).wrapping_sub(e.mem.i32(this + 0x14));
    if widest <= second {
        widest = second;
    }
    let third = e.mem.i32(this + 0x20).wrapping_sub(e.mem.i32(this + 0x1c));
    if widest <= third {
        widest = third;
    }
    let bits = significant_bits(widest as u32);
    let rounded = 1u32
        .wrapping_shl(bits.wrapping_sub(4) as u32)
        .wrapping_add(widest as u32);
    e.mem.set_i32(this + 8, significant_bits(rounded).min(0x18));
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
