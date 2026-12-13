use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d0a1a0
pub fn writes_vtables_and_calls_on_bit_zero(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr() + 4, 0x010c_cfac);
    e.mem.set_u32(this.addr(), 0x010c_cfa0);
    if flags & 1 != 0 {
        e.call(0x0040_1030, &args![this]);
    }
    this
}

// Typed from 00d0a270
pub fn hands_the_raised_word_to(e: &mut Engine, this: Ptr, value: u32) {
    let inner = e.mem.u32(this.addr().wrapping_add(0x10));
    typed_call!(
        FAMILY,
        0x00d9_7710,
        crate::havok::sdk::hkkdtree::the_node_with_the_key_is_cleared(
            e,
            Ptr::new(inner),
            value.wrapping_add(0x10)
        )
    );
}

// Typed from 00d0a340
pub fn sets_the_flag_or_jumps_to(e: &mut Engine, this: Ptr, value: u32) {
    if e.mem.u8(this.addr() + 0xd) == 0 {
        e.mem.set_u8(this.addr() + 0xc, 1);
        return;
    }
    typed_call!(FAMILY,0x00d0_a270, crate::havok::utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::hands_the_raised_word_to(e, Ptr::new(this.addr().wrapping_sub(0x14)), value));
}

// Typed from 00d0a360
pub fn sets_the_flag_or_jumps_to_ov2(e: &mut Engine, this: Ptr, other: Ptr) {
    if e.mem.u32(other.addr() + 0x10) == 0 {
        return;
    }
    if e.mem.u8(this.addr() + 9) != 0 {
        typed_call!(FAMILY,0x00d0_a270, crate::havok::utility_ops::support_91_writes_vtables_and_calls_on_bit_zero::hands_the_raised_word_to(e, Ptr::new(this.addr().wrapping_sub(0x18)), other.addr()));
        return;
    }
    e.mem.set_u8(this.addr() + 8, 1);
}

// Typed from 00d0a390
pub fn builds_the_record_and_calls(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.with_stack(0x18, |e, local| {
        let l = local.addr();
        e.mem.set_u32(l + 0x10, third);
        e.mem.set_u32(l + 0x14, 0);
        e.mem.set_u32(l, 0x010c_cfb8);
        e.mem.set_u32(l + 4, first);
        if second != 0 {
            e.mem.set_u32(l + 8, second.wrapping_add(0x14));
            e.mem.set_u32(l + 0xc, second.wrapping_add(0x10));
        } else {
            e.mem.set_u32(l + 8, 0);
            e.mem.set_u32(l + 0xc, 0);
        }
        let field = e.mem.u32(this.addr() + 0x10);
        // The first argument is the address of the stack word that held `third`.
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), third);
            e.call(
                0x00d9_8ca0,
                &args![slot, field, first, first.wrapping_add(0x10), local],
            );
        });
    });
}

// Typed from 00d0a400
pub fn builds_the_frame_and_calls(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.with_stack(0x90, |e, frame| {
        let s = frame.addr();
        e.mem.set_u32(s + 0x24, third);
        e.mem.set_u32(s + 0x10, 0x010c_cfb8);
        e.mem.set_u32(s + 0x14, first);
        if second != 0 {
            e.mem.set_u32(s + 0x18, second.wrapping_add(0x14));
            e.mem.set_u32(s + 0x1c, second.wrapping_add(0x10));
        } else {
            e.mem.set_u32(s + 0x18, 0);
            e.mem.set_u32(s + 0x1c, 0);
        }
        // FLD1 / FSTP.
        e.mem.set_u32(s + 0x3c, 0xffff_ffff);
        e.mem.set_u32(s + 0x38, 1.0f32.to_bits());
        e.mem.set_u32(s + 0x48, 0xffff_ffff);
        e.mem.set_u32(s + 0x20, s + 0x28);
        let field = e.mem.u32(this.addr() + 0x10);
        e.mem.set_u32(s + 0x68, 0);
        e.mem.set_u32(s + 0x78, 0);
        e.call(
            0x00d9_8ca0,
            &args![s + 0xf, field, first, first.wrapping_add(0x10), s + 0x10],
        );
    });
}

// Typed from 00d0a490
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn builds_the_object_and_calls(
    e: &mut Engine,
    this: Ptr,
    a1: u32,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
) {
    e.with_stack(0x90, |e, frame| {
        let s = frame.addr();
        let bits = x87_quiet_bits(e.mem.u32(0x0104_da4c));
        e.mem.set_u32(s + 0x80, bits);
        let field = e.mem.u32(this.addr() + 0x10);
        e.mem.set_u32(s, 0x010c_cfcc);
        e.mem.set_u32(s + 0x24, 0);
        typed_call!(FAMILY,0x00d9_84b0, crate::havok::utility_ops::support_97_the_first_cast_records_the_query_and_hands_the_box::the_first_cast_records_the_query_and_hands_the_box(e, frame, field, a1, a2, a3, a4, a5, a6, a7));
    });
}
