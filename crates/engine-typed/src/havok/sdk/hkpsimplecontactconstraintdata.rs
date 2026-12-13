use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GET_CONSTRAINT_INFO_UTIL: u32 = 0x00d2_1a60;
const BEGIN_CALLBACK_TYPE_17: u32 = 0x00d2_1f10;
const BEGIN_CALLBACK_TYPE_18: u32 = 0x00d2_1e00;
const BEGIN_CALLBACK_TYPE_1A: u32 = 0x00d2_1f50;
const BEGIN_CALLBACK_TYPE_1C: u32 = 0x00d2_2160;
const ALLOCATE_ATOM: u32 = 0x00d9_2510;
const END_CALLBACK_TYPE_17: u32 = 0x00d2_1d10;
const END_CALLBACK_TYPE_18: u32 = 0x00d2_1d00;
const END_CALLBACK_TYPE_1A: u32 = 0x00d2_1fc0;
const END_CALLBACK_TYPE_1C: u32 = 0x00d2_2260;
// Typed from 00d927b0
pub fn hkp_simple_contact_constraint_data_get_constraint_info(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
) {
    let atom = e.mem.u32(this.addr() + 0x28);
    let size = u32::from(e.mem.u16(atom + 2));
    e.call(GET_CONSTRAINT_INFO_UTIL, &args![atom, size, info]);
}

// Typed from 00d92830
pub fn hkp_simple_contact_constraint_data_collision_response_begin_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) {
    let owner = e.mem.u32(this.addr() + 0x24);
    let mut atom = e.mem.u32(owner + 0x10);
    if atom == 0 || e.mem.u16(atom) < 0x17 {
        return;
    }
    loop {
        let callback = match e.mem.u16(atom) {
            0x17 => Some(BEGIN_CALLBACK_TYPE_17),
            0x18 => Some(BEGIN_CALLBACK_TYPE_18),
            0x1a => Some(BEGIN_CALLBACK_TYPE_1A),
            0x1c => Some(BEGIN_CALLBACK_TYPE_1C),
            _ => None,
        };
        if let Some(callback) = callback {
            e.call(
                callback,
                &args![atom, word_1, word_2, word_3, word_4, word_5],
            );
        }
        atom = e.mem.u32(atom + 0x14);
        if e.mem.u16(atom) < 0x17 {
            break;
        }
    }
}

// Typed from 00d92f20
pub fn the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(
    e: &mut Engine,
    this: Ptr,
    owner: u32,
    body_a: u32,
    body_b: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_c934);
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, base + 0x18);
    e.mem.set_u32(base + 0x10, 0);
    e.mem.set_u32(base + 0x14, 0x8000_0008);
    e.mem.set_u32(base + 0x24, owner);
    let bytes_a = u32::from(e.mem.u8(body_a + 0xd1));
    let bytes_b = u32::from(e.mem.u8(body_b + 0xd1));
    let divisor = (bytes_b + bytes_a) * 4 + 0x34;
    let quotient = 0x3400 / divisor;
    let atom = e
        .call(
            ALLOCATE_ATOM,
            &args![1u32, bytes_a, bytes_b, quotient & 0xffff],
        )
        .u32();
    e.mem.set_u32(base + 0x28, atom);
    e.mem.set_u16(atom + 0x10, 0);
    e.mem.set_u16(atom + 0x12, 3);
    for offset in (0x14..0x30).step_by(4) {
        e.mem.set_u32(atom + offset, 0);
    }
    let size = u32::from(e.mem.u16(atom + 2));
    e.mem.set_u32(base + 0x2c, size);
    this
}

// Typed from 00d92fd0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_simple_contact_constraint_data_collision_response_end_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    value: f32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) {
    let owner = e.mem.u32(this.addr() + 0x24);
    let first = e.mem.u32(owner + 0x10);
    if first == 0 {
        return;
    }
    e.with_stack(0x4c, |e, array| {
        let list = array.addr();
        e.mem.set_u32(list, list + 0xc);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0010);
        let mut atom = first;
        if e.mem.u16(atom) >= 0x17 {
            loop {
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
                if e.mem.u32(list + 4) == capacity {
                    let allocator = e.mem.u32(router + 0x10);
                    typed_call!(
                        FAMILY,
                        0x00c9_0940,
                        crate::havok::world::reserve_more(
                            e,
                            Ptr::new(allocator),
                            Ptr::new(list),
                            4u32 as i32
                        )
                    );
                }
                let size = e.mem.u32(list + 4);
                let data = e.mem.u32(list);
                e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), atom);
                e.mem.set_u32(list + 4, size.wrapping_add(1));
                atom = e.mem.u32(atom + 0x14);
                if e.mem.u16(atom) < 0x17 {
                    break;
                }
            }
        }
        let mut index = e.mem.i32(list + 4).wrapping_sub(1);
        while index >= 0 {
            let data = e.mem.u32(list);
            let atom = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let callback = match e.mem.u16(atom) {
                0x17 => Some(END_CALLBACK_TYPE_17),
                0x18 => Some(END_CALLBACK_TYPE_18),
                0x1a => Some(END_CALLBACK_TYPE_1A),
                0x1c => Some(END_CALLBACK_TYPE_1C),
                _ => None,
            };
            if let Some(callback) = callback {
                e.call(
                    callback,
                    &args![
                        atom,
                        word_1,
                        x87_quiet(value),
                        word_3,
                        word_4,
                        word_5,
                        word_6
                    ],
                );
            }
            index -= 1;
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
    });
}
