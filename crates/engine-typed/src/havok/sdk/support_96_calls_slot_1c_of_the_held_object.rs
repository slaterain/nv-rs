use engine_core::prelude::*;
const REGISTER_AGENT3: u32 = 0x00cf_bd60;
// Typed from 00d921e0
pub fn calls_slot_1c_of_the_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    _unused_2: u32,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x1c, &args![argument]).u32()
}

// Typed from 00d92250
pub fn calls_slot_24_of_the_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x24, &args![argument]).u32()
}

// Typed from 00d922a0
pub fn calls_slot_2c_of_the_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x2c, &args![argument]).u32()
}

// Typed from 00d922c0
pub fn calls_slot_30_of_the_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x30, &args![argument]).u32()
}

// Typed from 00d922e0
pub fn calls_slot_34_of_the_held_object(
    e: &mut Engine,
    _unused_0: u32,
    holder: Ptr,
    argument: u32,
) -> u32 {
    let object = e.mem.u32(holder.addr());
    e.vcall(object, 0x34, &args![argument]).u32()
}

// Typed from 00d92300
pub fn the_header_keeps_only_bit_three(e: &mut Engine, input: u32, header: u32, out: u32) -> u32 {
    let first = e.mem.u8(header);
    e.mem.set_u8(header, (first & 8) | 6);
    let fifth = e.mem.u32(input.wrapping_add(0x10));
    let second = e.mem.u32(input.wrapping_add(4));
    let second_shape = e.mem.u32(second);
    let type_b = e.mem.u32(second_shape.wrapping_add(0xc));
    let first_body = e.mem.u32(input);
    let context = e.mem.u32(input.wrapping_add(0xc));
    let nonzero = e.mem.u32(context.wrapping_add(0x14)) != 0;
    let dispatcher = e.mem.u32(context);
    let first_shape = e.mem.u32(first_body);
    let type_a = e.mem.u32(first_shape.wrapping_add(0xc));
    let table = if nonzero {
        dispatcher.wrapping_add(0x5a0)
    } else {
        dispatcher.wrapping_add(0x1a0)
    };
    let row = (type_a << 5).wrapping_add(table);
    let selector = u32::from(e.mem.u8(row.wrapping_add(type_b)));
    let function = e.mem.u32(
        dispatcher
            .wrapping_add(selector.wrapping_mul(5).wrapping_mul(4))
            .wrapping_add(0x9a0),
    );
    let result = e
        .call(function, &args![first_body, second, context, fifth])
        .u32();
    e.mem.set_u32(out, result);
    e.mem.set_u8(header.wrapping_add(2), 0xff);
    out.wrapping_add(0x10)
}

// Typed from 00d923b0
pub fn default_registration_builds_the_function_table_and_registers_it_for_all_types(
    e: &mut Engine,
    dispatcher: u32,
) -> u32 {
    e.with_stack(0x40, |e, table| {
        let table = table.addr();
        e.mem.set_u8(table + 0x31, 0);
        e.mem.set_u8(table + 0x32, 0);
        e.mem.set_u32(table + 0x28, 0);
        e.mem.set_u32(table + 8, 0);
        e.mem.set_u32(table + 0x10, 0x00d9_22c0);
        e.mem.set_u32(table + 0x14, 0x00d9_22e0);
        e.mem.set_u32(table + 0xc, 0x00d9_22a0);
        e.mem.set_u32(table, 0x00d9_2300);
        e.mem.set_u32(table + 0x2c, 0x00d9_2380);
        e.mem.set_u32(table + 4, 0x00d9_21e0);
        e.mem.set_u32(table + 0x18, 0x00d9_2200);
        e.mem.set_u32(table + 0x1c, 0x00d9_2230);
        e.mem.set_u32(table + 0x20, 0x00d9_2250);
        e.mem.set_u32(table + 0x24, 0x00d9_2270);
        e.mem.set_u8(table + 0x30, 1);
        e.call(
            REGISTER_AGENT3,
            &args![dispatcher, table, 0xffff_ffffu32, 0xffff_ffffu32],
        )
        .u32()
    })
}
