use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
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
const MEM_COPY: u32 = 0x00cb_1260;
// Typed from 00e06bc0
pub fn a_command_is_sized_to_its_value(e: &mut Engine, this: Ptr, command_base: u32, value: i32) {
    let generator: Ptr = Ptr::new(e.mem.u32(this.addr() + 0x10));
    if value < 0 {
        typed_call!(FAMILY,0x00e0_69a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::commands_write_the_value_bytes_then_the_command(e, generator, command_base.wrapping_add(0x68).to_le_bytes()[0], value as u32));
    } else if value < 0x100 {
        typed_call!(FAMILY,0x00e0_67b0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command8(e, generator, command_base.wrapping_add(0x60).to_le_bytes()[0], value.to_le_bytes()[0]));
    } else if value < 0x10000 {
        typed_call!(FAMILY,0x00e0_6800, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command16(e, generator, command_base.wrapping_add(0x64).to_le_bytes()[0], value));
    } else {
        typed_call!(FAMILY,0x00e0_69a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::commands_write_the_value_bytes_then_the_command(e, generator, command_base.wrapping_add(0x68).to_le_bytes()[0], value as u32));
    }
}

// Typed from 00e06c20
pub fn the_raw_word_command_returns_five(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    let generator: Ptr = Ptr::new(e.mem.u32(this.addr() + 0x10));
    typed_call!(FAMILY,0x00e0_69a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::commands_write_the_value_bytes_then_the_command(e, generator, 0x70, value));
    5
}

// Typed from 00e06c40
pub fn hkp_mopp_default_assembler_add_data_offset(
    e: &mut Engine,
    this: Ptr,
    first: i32,
    second: i32,
) -> u32 {
    let generator = e.mem.u32(this.addr() + 0x10);
    generator_push(e, generator, second.to_le_bytes()[0]);
    let generator = e.mem.u32(this.addr() + 0x10);
    generator_push(e, generator, (second >> 8).to_le_bytes()[0]);
    let generator: Ptr = Ptr::new(e.mem.u32(this.addr() + 0x10));
    typed_call!(
        FAMILY,
        0x00e0_6800,
        crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command16(
            e, generator, 0x0d, first
        )
    );
    5
}

// Typed from 00e06d70
pub fn hkp_mopp_default_assembler_check_and_add_properties(e: &mut Engine, this: Ptr, value: u32) {
    let generator: Ptr = Ptr::new(e.mem.u32(this.addr() + 0x10));
    if value < 0x100 {
        typed_call!(FAMILY,0x00e0_67b0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command8(e, generator, 9, value.to_le_bytes()[0]));
    } else if value < 0x10000 {
        typed_call!(FAMILY,0x00e0_6800, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_command16(e, generator, 0xa, value as i32));
    } else {
        typed_call!(FAMILY,0x00e0_69a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::commands_write_the_value_bytes_then_the_command(e, generator, 0xb, value));
    }
}

// Typed from 00e07070
pub fn requantising_copies_the_words_when_there_is_no_room(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    out: Ptr,
) {
    let (first, second, out) = (first.addr(), second.addr(), out.addr());
    let mut count = typed_call!(FAMILY,0x00e0_7040, crate::havok::dispatch_ops::hkpmoppdefaultassembler::the_shift_available_is_the_shift_minus_the_excess_of_the_size(e, Ptr::new(first), Ptr::new(second)));
    e.mem.set_u8(out, 0);
    if count <= 0 {
        for offset in [0x24, 0x28, 0x2c, 0x30] {
            let word = e.mem.u32(first + offset);
            e.mem.set_u32(second + offset, word);
        }
        return;
    }
    if count >= 4 {
        count = 4;
    }
    loop {
        let shift = e.mem.i32(first + 0x24).wrapping_sub(count);
        e.mem.set_i32(second + 0x24, shift);
        let mut lane = 0u32;
        while lane < 3 {
            let shift = e.mem.u32(first + 0x24);
            let base = e.mem.i32(first + 0x28 + 4 * lane);
            let quotient = e
                .mem
                .i32(second + 0xc + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            let snapped = quotient.wrapping_shl(shift).wrapping_add(base);
            e.mem.set_i32(second + 0x28 + 4 * lane, snapped);
            e.mem.set_i32(out + 8 + 4 * lane, quotient);
            let span = e
                .mem
                .i32(second + 0x10 + 8 * lane)
                .wrapping_sub(e.mem.i32(second + 0x28 + 4 * lane));
            let shift = e.mem.u32(second + 0x24);
            if span.wrapping_shr(shift) >= 0xff {
                break;
            }
            lane += 1;
        }
        if lane >= 3 {
            break;
        }
        count = count.wrapping_sub(1);
    }
    e.mem.set_i32(out + 4, count);
    e.mem.set_u8(out, 1);
}

// Typed from 00e07550
pub fn hkp_mopp_default_assembler_add_cut(e: &mut Engine, this: Ptr, node: Ptr, info: Ptr) {
    let (this, node, info) = (this.addr(), node.addr(), info.addr());
    for lane in 0..3u32 {
        if e.mem.u8(node + 0x3b + lane) == 1 {
            let base = e.mem.i32(info + 0x28 + 4 * lane);
            let shift = e.mem.u32(info + 0x24);
            let generator = e.mem.u32(this + 0x10);
            let high = e
                .mem
                .i32(info + 0x10 + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            let low = e
                .mem
                .i32(info + 0xc + 8 * lane)
                .wrapping_sub(base)
                .wrapping_shr(shift);
            generator_push(e, generator, (high.to_le_bytes()[0]).wrapping_add(1));
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, low.to_le_bytes()[0]);
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, (lane.to_le_bytes()[0]).wrapping_add(0x26));
        }
        if e.mem.u8(node + 0x3b + lane) == 2 {
            let high = e.mem.i32(info + 0x10 + 8 * lane).wrapping_add(1);
            let generator: Ptr = Ptr::new(e.mem.u32(this + 0x10));
            typed_call!(FAMILY,0x00e0_6920, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_param24(e, generator, high));
            let low = e.mem.i32(info + 0xc + 8 * lane);
            let generator = Ptr::new(e.mem.u32(this + 0x10));
            typed_call!(FAMILY,0x00e0_6920, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_add_param24(e, generator, low));
            let generator = e.mem.u32(this + 0x10);
            generator_push(e, generator, (lane.to_le_bytes()[0]).wrapping_add(0x29));
        }
    }
}

// Typed from 00e08380
pub fn copy_code_and_embed_terminals(
    e: &mut Engine,
    generator: Ptr,
    assembler: Ptr,
    source: Ptr,
    terminals: Ptr,
) -> i32 {
    let (generator, assembler, source, terminals) = (
        generator.addr(),
        assembler.addr(),
        source.addr(),
        terminals.addr(),
    );
    let padding = e.mem.u32(source + 0xc).wrapping_neg() & 3;
    if e.mem.u32(assembler + 0x1c) == 0 {
        e.mem.set_u32(terminals + 4, 0);
    }
    let count = e.mem.u32(terminals + 4);
    if count != 0 {
        let data = e.mem.u32(terminals);
        let object = e.mem.u32(assembler + 0x1c);
        let size = e.vcall(object, 4, &args![data, count]).u32();
        typed_call!(
            FAMILY,
            0x00e0_6a60,
            crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_pad(
                e,
                Ptr::new(generator),
                size as i32
            )
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let cursor = e.mem.u32(router);
        let rounded = size.wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, rounded.wrapping_add(cursor));
        let object = e.mem.u32(assembler + 0x1c);
        let count = e.mem.u32(terminals + 4);
        let data = e.mem.u32(terminals);
        e.vcall(object, 8, &args![data, count, cursor]);
        let target = e
            .mem
            .u32(generator + 0x10)
            .wrapping_sub(e.mem.u32(generator + 0xc))
            .wrapping_add(e.mem.u32(generator + 8));
        e.call(MEM_COPY, &args![target, cursor, size]);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, cursor);
    }
    let start = e.mem.u32(generator + 0xc);
    let length = e.mem.u32(source + 0xc);
    typed_call!(
        FAMILY,
        0x00e0_6a60,
        crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_code_generator_pad(
            e,
            Ptr::new(generator),
            length.wrapping_add(padding) as i32
        )
    );
    let from = e
        .mem
        .u32(source + 0x10)
        .wrapping_add(e.mem.u32(source + 8))
        .wrapping_sub(length);
    let to = e
        .mem
        .u32(generator + 0x10)
        .wrapping_add(e.mem.u32(generator + 8))
        .wrapping_sub(e.mem.u32(generator + 0xc));
    e.call(MEM_COPY, &args![to, from, length]);
    typed_call!(
        FAMILY,
        0x00e0_6480,
        crate::havok::registry::hkp_mopp_code_generator_validate_jump_commands(e, Ptr::new(source))
    );
    let offset = e
        .mem
        .u32(generator + 0xc)
        .wrapping_sub(e.mem.u32(source + 0xc)) as i32;
    typed_call!(
        FAMILY,
        0x00e0_8320,
        crate::havok::dispatch_ops::hkpmoppdefaultassembler::copy_jump_command_info(
            e,
            Ptr::<()>::new(generator + 0x14),
            Ptr::<()>::new(source + 0x14),
            offset
        )
    );
    typed_call!(
        FAMILY,
        0x00e0_6480,
        crate::havok::registry::hkp_mopp_code_generator_validate_jump_commands(
            e,
            Ptr::new(generator)
        )
    );
    e.mem.u32(generator + 0xc).wrapping_sub(start) as i32
}

// Typed from 00e095d0
pub fn hkp_mopp_assembler_node_info_construct(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    second: Ptr,
    third: Ptr,
) -> Ptr {
    for word in 0..0x12u32 {
        let value = e.mem.u32(source.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 4 * word, value);
    }
    typed_call!(FAMILY,0x00e0_66f0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_update_offset_and_spread(e, this, second));
    typed_call!(FAMILY,0x00e0_94a0, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_update_extents(e, this, second, third));
    let depth = e.mem.u32(source.addr()).wrapping_add(1);
    e.mem.set_u32(this.addr(), depth);
    e.mem.set_u8(this.addr() + 4, 0);
    typed_call!(FAMILY,0x00e0_9540, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_assembler_node_info_calc_max_extents_significant_bits(e, this));
    this
}
