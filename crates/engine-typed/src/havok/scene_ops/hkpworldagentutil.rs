use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cc0f40
pub fn hkp_world_agent_util_add_agent(
    e: &mut Engine,
    collidable_a: Ptr,
    collidable_b: Ptr,
    input: Ptr,
) -> u32 {
    let (mut first, mut second, input) = (collidable_a.addr(), collidable_b.addr(), input.addr());
    let owner_a = first.wrapping_add(i32::from(e.mem.i8(first.wrapping_add(0x10))) as u32);
    let owner_b = second.wrapping_add(i32::from(e.mem.i8(second.wrapping_add(0x10))) as u32);
    if e.mem.u8(owner_a.wrapping_add(0xe8)) != 5
        && e.mem.u8(owner_b.wrapping_add(0xe8)) != 5
        && e.mem.u32(owner_a.wrapping_add(0xcc)) != e.mem.u32(owner_b.wrapping_add(0xcc))
    {
        let world = e.mem.u32(owner_a.wrapping_add(8));
        typed_call!(FAMILY,0x00cb_5570, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_merge_islands(e, Ptr::new(world), Ptr::new(owner_a), Ptr::new(owner_b)));
    }
    let group_a = e.mem.u32(owner_a.wrapping_add(0xcc));
    let group_b = e.mem.u32(owner_b.wrapping_add(0xcc));
    let mut chosen = group_a;
    if e.mem.u16(group_a.wrapping_add(0x20)) == 0xffff {
        chosen = group_b;
        if e.mem.u16(group_b.wrapping_add(0x20)) == 0xffff {
            chosen = group_a;
        }
    }
    e.with_stack(0x630, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u8(frame.wrapping_add(0x18), 0);
        let mut first_value = first;
        let mut second_value = second;
        let shape = e.mem.u32(first);
        if e.mem.u32(shape.wrapping_add(0xc)) == 0xf {
            first_value = e
                .call(
                    0x00cf_e1d0,
                    &args![
                        first,
                        frame.wrapping_add(0x30),
                        frame.wrapping_add(0xb0),
                        4u32,
                        frame.wrapping_add(0x18)
                    ],
                )
                .u32();
        }
        let shape = e.mem.u32(second);
        if e.mem.u32(shape.wrapping_add(0xc)) == 0xf {
            second_value = e
                .call(
                    0x00cf_e1d0,
                    &args![
                        second,
                        frame.wrapping_add(0x70),
                        frame.wrapping_add(0x370),
                        4u32,
                        frame.wrapping_add(0x18)
                    ],
                )
                .u32();
        }
        e.call(
            0x00cf_df60,
            &args![
                first_value,
                second_value,
                input,
                frame.wrapping_add(0x2c),
                frame.wrapping_add(0x28)
            ],
        );
        if e.mem.u32(frame.wrapping_add(0x28)) != 0 {
            std::mem::swap(&mut first, &mut second);
            std::mem::swap(&mut first_value, &mut second_value);
        }
        let byte_a = i32::from(e.mem.i8(owner_a.wrapping_add(0x8c)));
        let byte_b = i32::from(e.mem.i8(owner_b.wrapping_add(0x8c)));
        let index = byte_b.wrapping_add(byte_a.wrapping_mul(8)) as u32;
        let table = e.mem.u32(input);
        let object = e
            .mem
            .u32(table.wrapping_add(index.wrapping_mul(4)).wrapping_add(0xc));
        let type_number = e.vcall(object, 0xc, &args![first, second, input]).u32();
        let output = e.mem.u32(frame.wrapping_add(0x2c));
        let flag = e.mem.u32(frame.wrapping_add(0x18));
        e.call(
            0x00cf_e8a0,
            &args![
                chosen.wrapping_add(0x58),
                first,
                first_value,
                second,
                second_value,
                flag,
                output,
                input,
                type_number
            ],
        )
        .u32()
    })
}
