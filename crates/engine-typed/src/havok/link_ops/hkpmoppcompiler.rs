use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn read_command_word(e: &Engine, at: u32) -> u32 {
    let b = |offset: u32| u32::from(e.mem.u8(at + offset));
    (((b(1) << 8).wrapping_add(b(2)) << 8).wrapping_add(b(3)) << 8).wrapping_add(b(4))
}
const VTABLE_BASE: u32 = 0x0102_e388;
fn join_generators(e: &mut Engine, me: u32, list: u32) -> u32 {
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
    e.mem.set_u32(list + 8, 0x8000_0000);
    let count = e.mem.u32(e.mem.u32(me + 4) + 0x14);
    let wanted = count.wrapping_add(1) as i32;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    grow_words(e, allocator, list, wanted);
    e.mem.set_u32(list + 4, wanted as u32);
    let offsets = e.mem.u32(list);
    e.mem.set_u32(offsets, 0);

    if (e.mem.u32(e.mem.u32(me + 4) + 0x14) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let user = e.mem.u32(me + 4);
            let size = if e.mem.u32(user + 0x1c) == 0 {
                let entries = e.mem.u32(user + 0x10);
                let generator = e.mem.u32(entries + 8 * index);
                e.mem.u32(generator + 0xc).wrapping_add(0xf) & 0xffff_fff0
            } else {
                e.mem.u32(user)
            };
            let offsets = e.mem.u32(list);
            let next = e.mem.u32(offsets + 4 * index).wrapping_add(size);
            e.mem.set_u32(offsets + 4 * index + 4, next);
            index += 1;
            let user = e.mem.u32(me + 4);
            if (index as i32) >= e.mem.u32(user + 0x14) as i32 {
                break;
            }
        }
    }

    let user = e.mem.u32(me + 4);
    if (e.mem.u32(user + 0x14) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let user = e.mem.u32(me + 4);
            let entries = e.mem.u32(user + 0x10);
            let entry = entries + 8 * index;
            let generator = e.mem.u32(entry);
            let jumps = generator + 0x14;
            let mut jump = 0u32;
            while (jump as i32) < e.mem.u32(jumps + 4) as i32 {
                let generator = e.mem.u32(entry);
                let table = e.mem.u32(jumps);
                let at = e
                    .mem
                    .u32(generator + 0x10)
                    .wrapping_sub(e.mem.u32(table + 8 * jump))
                    .wrapping_add(e.mem.u32(generator + 8));
                let word = read_command_word(e, at);
                let offsets = e.mem.u32(list);
                let replacement = e.mem.u32(offsets.wrapping_add(word.wrapping_mul(4)));
                write_command_word(e, at, replacement);
                jump += 1;
            }
            index += 1;
            let user = e.mem.u32(me + 4);
            if (index as i32) >= e.mem.u32(user + 0x14) as i32 {
                break;
            }
        }
    }
    let size = e.mem.u32(list + 4);
    let offsets = e.mem.u32(list);
    let total = e.mem.u32(offsets + 4 * size - 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let code = e.vcall(allocator, 4, &args![0x30u32]).u32();
    let bytes = code + 0x20;
    e.mem.set_u16(code + 4, 0x30);
    e.mem.set_u16(code + 6, 1);
    e.mem.set_u32(code, VTABLE_CODE);
    e.mem.set_u32(bytes, 0);
    e.mem.set_u32(bytes + 4, 0);
    e.mem.set_u32(bytes + 8, 0x8000_0000);
    for word in 0..4 {
        e.mem.set_u32(code + 0x10 + 4 * word, 0);
    }
    e.mem.set_u8(code + 0x2c, 2);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(bytes + 8) & 0x3fff_ffff) as i32;
    if capacity < total as i32 {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(bytes),
                total as i32,
                1u32 as i32
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(bytes + 8) & 0x3fff_ffff) as i32;
    if capacity < total as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let count = if (total as i32) < doubled {
            doubled as u32
        } else {
            total
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(bytes),
                count as i32,
                1u32 as i32
            )
        );
    }
    let written = e.mem.u32(bytes + 4);
    let data = e.mem.u32(bytes);
    let missing = total.wrapping_sub(written) as i32;
    if missing > 0 {
        e.call(
            MEM_SET,
            &args![data.wrapping_add(written), 0xcdu32, missing as u32],
        );
    }
    e.mem.set_u32(bytes + 4, total);
    let mut index = 0u32;
    while (index as i32) < e.mem.u32(e.mem.u32(me + 4) + 0x14) as i32 {
        let offsets = e.mem.u32(list);
        let destination = e
            .mem
            .u32(offsets + 4 * index)
            .wrapping_add(e.mem.u32(bytes));
        let user = e.mem.u32(me + 4);
        let entries = e.mem.u32(user + 0x10);
        let generator = e.mem.u32(entries + 8 * index);
        let piece = typed_call!(
            FAMILY,
            0x00e0_64f0,
            crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_compile_code(
                e,
                Ptr::new(generator)
            )
        )
        .addr();
        let piece_size = e.mem.u32(piece + 0x24);
        let piece_data = e.mem.u32(piece + 0x20);
        e.call(MEM_COPY, &args![destination, piece_data, piece_size]);
        e.vcall(piece, 0, &args![1u32]);
        let user = e.mem.u32(me + 4);
        let entries = e.mem.u32(user + 0x10);
        let generator = e.mem.u32(entries + 8 * index);
        e.call(REMOVE_REFERENCE, &args![generator]);
        index += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(list + 8);
    e.mem.set_u32(list + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(list);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 8, 0x8000_0000);
    code
}
const MEM_COPY: u32 = 0x00cb_1260;
const MEM_SET: u32 = 0x00ec_61c0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE_CODE: u32 = 0x0102_e368;
fn grow_words(e: &mut Engine, allocator: u32, array: u32, wanted: i32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let count = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                count,
                4u32 as i32
            )
        );
    }
}
fn write_command_word(e: &mut Engine, at: u32, value: u32) {
    e.mem.set_u8(at + 1, (value >> 24) as u8);
    e.mem.set_u8(at + 2, (value >> 16).to_le_bytes()[0]);
    e.mem.set_u8(at + 3, (value >> 8).to_le_bytes()[0]);
    e.mem.set_u8(at + 4, value.to_le_bytes()[0]);
}
// Typed from 00dd4bb0
pub fn the_command_word_reads_and_writes_big_endian_at_one_to_four(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    read_command_word(e, this.addr())
}

// Typed from 00dd4cb0
pub fn hkp_mopp_compiler_compile(
    e: &mut Engine,
    this: Ptr,
    mediator: Ptr,
    buffer: u32,
    buffer_size: i32,
) -> Ptr {
    let me = this.addr();
    let p = mediator.addr();
    let code = e.with_stack(0x140, |e, frame| {
        let f = frame.addr();
        let list = f + 0x20;
        let pool = f + 0x34;
        let generator = f + 0x40;
        let settings = f + 0x60;
        let assembler = f + 0x80;
        let splitter = f + 0x104;
        let primitives = e.vcall(p, 0x10, &args![]).u32();
        let units = primitives.wrapping_add(e.mem.u32(me + 0xc));
        typed_call!(FAMILY,0x00e0_65f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_constructor(e, Ptr::new(generator), units.wrapping_mul(12)));
        typed_call!(FAMILY,0x00dd_51a0, crate::havok::dispatch_ops::hkpmoppcompiler::the_settings_constructor_sets_the_vtable_and_runs_its_two_initializers(e, Ptr::new(settings), Ptr::<()>::new(me + 0x20)))
            .cast::<()>();
        typed_call!(FAMILY,0x00e0_90c0, crate::havok::link_ops::hkpmoppdefaultassembler::the_constructor_lays_out_thirteen_normalized_planes(e, Ptr::new(assembler), Ptr::new(me + 0x40), generator, p));
        let user = e.mem.u32(me + 4);
        e.mem.set_u32(assembler + 0x14, user);
        // 00dd4d20..00dd4d49: the assembler's slot 0xC (the number of splitting directions,
        // `00e09620`) and slot 0x10 (their array, `00e09630`) take no arguments (plain `RET`);
        // the count is pushed first and stays on the stack across the second call, then the
        // array is pushed, so the mediator's `setSplittingPlaneDirections` (slot 0xC, `RET 8`)
        // gets `(directions, count)`.
        let count = e.vcall(assembler, 0xc, &args![]).u32();
        let directions = e.vcall(assembler, 0x10, &args![]).u32();
        e.vcall(p, 0xc, &args![directions, count]);
        let required = typed_call!(FAMILY,0x00dd_4b80, crate::havok::sdk::support_98_the_size_uses_the_object_count_and_the_fixed_capacity_flag::the_size_uses_the_object_count_and_the_fixed_capacity_flag(e, this.addr(), p)) as u32 as i32;
        let scratch = if buffer == 0 || buffer_size < required {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(FAMILY,0x00c8_5690, crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_alloc(e, allocator, required as u32))
        } else {
            buffer
        };
        let nodes_end = scratch.wrapping_add(units.wrapping_mul(20));
        e.mem.set_u32(pool, scratch);
        e.mem.set_u32(pool + 4, nodes_end);
        let records = if e.mem.u8(me + 0x1c) != 0 {
            0x1000
        } else {
            units
        };
        e.mem
            .set_u32(pool + 8, records.wrapping_mul(0x7c).wrapping_add(nodes_end));
        e.vcall(p, 0x14, &args![scratch]);
        typed_call!(FAMILY,0x00e0_9ba0, crate::havok::sdk::hkpmoppdefaultsplitter::hkp_mopp_default_splitter_constructor(e, Ptr::new(splitter)));
        let root = typed_call!(FAMILY,0x00e0_a550, crate::havok::link_ops::hkpmoppdefaultsplitter::hkp_mopp_default_splitter_build_tree(e, Ptr::new(splitter), Ptr::new(p), Ptr::new(settings), Ptr::new(assembler), Ptr::new(me + 8), Ptr::new(pool))).addr();
        typed_call!(FAMILY,0x00e0_9bd0, crate::havok::dispatch_ops::hkpmoppdefaultsplitter::the_constructor_and_the_destructor_set_the_vtables(e, Ptr::new(splitter)));
        if scratch != buffer {
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(FAMILY,0x00c8_56c0, crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(e, allocator, scratch));
        }
        e.mem.set_u32(me, root);
        let user = e.mem.u32(me + 4);
        let code = if user == 0 {
            typed_call!(FAMILY,0x00e0_64f0, crate::havok::object_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_compile_code(e, Ptr::new(generator))).addr()
        } else {
            join_generators(e, me, list)
        };
        e.vcall(assembler, 0x18, &args![root, code + 0x10]);
        typed_call!(FAMILY,0x00e0_9450, crate::havok::dispatch_ops::hkpmoppdefaultassembler::hkp_mopp_default_assembler_destruct(e, Ptr::new(assembler)));
        e.mem.set_u32(settings, VTABLE_BASE);
        typed_call!(FAMILY,0x00e0_6650, crate::havok::dispatch_ops::hkpmoppcodegenerator::hkp_mopp_code_generator_destructor(e, Ptr::new(generator)));
        code
    });
    Ptr::new(code)
}
