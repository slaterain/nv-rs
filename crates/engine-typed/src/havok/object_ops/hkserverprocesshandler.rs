use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
const MAP_CLEANUP: u32 = 0x00a2_9680;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;
const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;
const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;
const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;
const STRING_LEN: u32 = 0x00cb_10d0;
const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;
const COMMAND_ROUTER_VTABLE: u32 = 0x010d_1548;
const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;
const PROCESS_VTABLE: u32 = 0x010d_1508;
const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;
const SERVER_HANDLER_PROCESS_HANDLER_VTABLE: u32 = 0x010d_1578;
const SERVER_HANDLER_PROCESS_VTABLE: u32 = 0x010d_1558;
const SERVER_HANDLER_VTABLE: u32 = 0x010d_1598;
fn allocate_object(e: &mut Engine, allocator: u32, size: u32) -> u32 {
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00d47c90
pub fn hk_command_router_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let map = this.addr() + 8;
    let allocator = router_allocator(e);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
    e.call(MAP_CLEANUP, &args![map]);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
    if flags & 1 != 0 {
        let allocator = router_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00d60ca0
pub fn hk_server_process_handler_register_process(
    e: &mut Engine,
    this: u32,
    name: u32,
    id: u32,
) -> u32 {
    let length = e.call(STRING_LEN, &args![name]).i32();
    let length = if length > 0xffff { 0xffff } else { length };
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_32, &args![archive, length.wrapping_add(7)]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_BYTE, &args![archive, 0xc0u32]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_32, &args![archive, id]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_16, &args![archive, length]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_RAW, &args![archive, name, length]);
    0
}

// Typed from 00d60d10
pub fn writes_the_selection_record(e: &mut Engine, this: u32, value: u32) -> u32 {
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_32, &args![archive, 5u32]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_BYTE, &args![archive, 0xc1u32]);
    let archive = e.mem.u32(this + 0x10);
    e.call(OARCHIVE_WRITE_32, &args![archive, value]);
    0
}

// Typed from 00d60dd0
pub fn steps_the_processes_last_first_then_consumes_commands(e: &mut Engine, this: u32, step: f32) {
    let mut index = e.mem.i32(this + 0x30).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(this + 0x2c);
        let process = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(process, 0x18, &args![x87_quiet(step)]);
        index = index.wrapping_sub(1);
    }
    let archive = e.mem.u32(this + 8);
    if archive != 0 {
        // The exe's frame (two pushes) taken with the argument: the router gets `step`'s own
        // argument slot, +0xc past the return address at +0x8 (00d60e02).
        e.with_stack(0x10, |e, frame| {
            let slot = frame.addr() + 0xc;
            e.mem.set_u32(slot, step.to_bits());
            e.call(ROUTER_CONSUME_COMMANDS, &args![this + 0x18, slot, archive]);
        });
    }
}

// Typed from 00d60f30
pub fn hk_server_process_handler_constructor(
    e: &mut Engine,
    this: u32,
    commands: u32,
    input: u32,
    output: u32,
) -> u32 {
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this + 8, PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this + 0xc, PROCESS_VTABLE);
    e.mem.set_u8(this + 0x10, 0);
    e.mem.set_u32(this, SERVER_HANDLER_VTABLE);
    e.mem
        .set_u32(this + 8, SERVER_HANDLER_PROCESS_HANDLER_VTABLE);
    e.mem.set_u32(this + 0xc, SERVER_HANDLER_PROCESS_VTABLE);
    let router = this + 0x24;
    e.mem.set_u16(router + 6, 1);
    e.mem.set_u32(router, COMMAND_ROUTER_VTABLE);
    let map = router + 8;
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(MAP_RESERVE, &args![map, allocator, 0u32]);
    e.mem.set_u32(this + 0x38, 0);
    e.mem.set_u32(this + 0x3c, 0);
    e.mem.set_u32(this + 0x40, 0x8000_0000);
    e.mem.set_u32(this + 0x44, 0);
    e.mem.set_u32(this + 0x48, 0);
    e.mem.set_u32(this + 0x4c, 0x8000_0000);
    typed_call!(FAMILY,0x00dd_9600, crate::havok::sdk::support_99_every_byte_is_added_in_order::the_allocator_form_passes_the_allocator_and_the_source(e, router, this + 0xc));
    // The second array takes a copy of `commands` (words).
    let allocator = router_allocator(e);
    let flags = e.mem.u32(this + 0x4c);
    let capacity = (flags & 0x3fff_ffff) as i32;
    if capacity < e.mem.i32(commands + 4) {
        if (flags as i32) >= 0 {
            let data = e.mem.u32(this + 0x44);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity as u32).wrapping_mul(4)],
            );
        }
        let bytes = e.mem.u32(commands + 4).wrapping_mul(4);
        // The exe's frame (four pushes) taken with the arguments: the byte count goes to the
        // allocator through the `commands` argument's own slot, +0x14 past the return address
        // at +0x10 (00d61000).
        let size = e.with_stack(0x20, |e, frame| {
            let frame = frame.addr();
            let granted = frame + 0x14;
            e.mem.set_u32(frame + 0x18, input);
            e.mem.set_u32(frame + 0x1c, output);
            e.mem.set_u32(granted, bytes);
            let block = e.vcall(allocator, 0xc, &args![granted]).u32();
            e.mem.set_u32(this + 0x44, block);
            e.mem.i32(granted)
        });
        // `CDQ; AND EDX,3; ADD; SAR 2`: division by 4 rounding toward zero.
        e.mem
            .set_i32(this + 0x4c, size.wrapping_add((size >> 31) & 3) >> 2);
    }
    let count = e.mem.i32(commands + 4);
    let destination = e.mem.u32(this + 0x44);
    e.mem.set_i32(this + 0x48, count);
    let source = e.mem.u32(commands);
    if count > 0 {
        for word in 0..count as u32 {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(destination.wrapping_add(4 * word), value);
        }
    }
    let input_object = if input == 0 {
        0
    } else {
        let allocator = router_allocator(e);
        let block = allocate_object(e, allocator, 0x10);
        e.call(INPUT_OBJECT_CONSTRUCTOR, &args![block, input]).u32()
    };
    e.mem.set_u32(this + 0x14, input_object);
    let output_object = if output == 0 {
        0
    } else {
        let allocator = router_allocator(e);
        let block = allocate_object(e, allocator, 0x10);
        typed_call!(FAMILY,0x00dd_a6e0, crate::havok::object_ops::hkdisplayserializeostream::hk_display_serialize_o_stream_constructor(e, Ptr::new(block), output)).addr()
    };
    e.mem.set_u32(this + 0x18, output_object);
    let allocator = router_allocator(e);
    let block = allocate_object(e, allocator, 0x14);
    let made = e.mem.u32(this + 0x18);
    let made = e.call(ROUTER_OBJECT_CONSTRUCTOR, &args![block, made]).u32();
    let mut adjusted = 0;
    if made != 0 {
        adjusted = made.wrapping_add(8);
    }
    e.mem.set_u32(this + 0x20, this + 8);
    e.mem.set_u32(this + 0x1c, adjusted);
    this
}

// Typed from 00d611e0
pub fn hk_process_is_ok(e: &mut Engine, this: u32) -> bool {
    let archive = e.mem.u32(this + 0xc);
    if archive == 0 {
        return false;
    }
    // The exe's frame (`PUSH ECX`): the flag byte at +0x3 (00d611e8).
    e.with_stack(4, |e, frame| {
        let ok_at = typed_call!(
            FAMILY,
            0x00d6_07e0,
            crate::havok::object_ops::hkoarchive::hk_oarchive_is_ok(
                e,
                Ptr::new(archive),
                frame.addr() + 3
            )
        );
        e.mem.u8(ok_at) != 0
    })
}
