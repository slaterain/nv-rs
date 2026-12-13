use engine_core::prelude::*;
const PULLEY_VTABLE: u32 = 0x010d_a04c;
fn forward_query(e: &mut Engine, child: u32, offset: u32, slot: u32, words: &[u32]) -> bool {
    if child == 0 {
        return true;
    }

    e.with_stack(8, |e, scratch| {
        let mut all = vec![scratch.addr()];
        all.extend_from_slice(words);
        let result = e.vcall(child.wrapping_add(offset), slot, &all).u32();
        e.mem.u8(result) != 0
    })
}
// Typed from 00deefd0
pub fn the_pulley_constructor_stores_the_defaults(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(6), 1);
    e.mem.set_u32(me.wrapping_add(8), 0);
    e.mem.set_u32(me, PULLEY_VTABLE);
    e.mem.set_u16(me.wrapping_add(0x10), 3);
    e.mem.set_u16(me.wrapping_add(0x40), 0x14);
    e.mem.set_f32(me.wrapping_add(0x70), 0.0);
    e.mem.set_f32(me.wrapping_add(0x74), 1.0);
    for vector in [0x20u32, 0x30, 0x50, 0x60] {
        for lane in 0..4 {
            e.mem.set_u32(me.wrapping_add(vector + 4 * lane), 0);
        }
    }
    this
}

// Typed from 00def020
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_five_word_query_allows_without_a_child(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x30));
    let allowed = forward_query(e, child, 0xc, 4, &[a2, a3, a4, a5, a6]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}

// Typed from 00def070
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_seven_word_query_forwards_to_slot_zero_of_the_child(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x30));
    let allowed = forward_query(e, child, 0xc, 0, &[a2, a3, a4, a5, a6, a7, a8]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}

// Typed from 00def0d0
pub fn the_four_word_query_forwards_to_the_sub_object_at_0x10(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x2c));
    let allowed = forward_query(e, child, 0x10, 0, &[a2, a3, a4, a5]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}
