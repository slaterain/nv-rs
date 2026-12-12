use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CINFO_CONSTRUCT: u32 = 0x004b_4f40;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const DEFAULT_FLOATS: [u32; 4] = [0x0101_6248, 0x0101_7870, 0x0101_b2d0, 0x0101_ffc0];
const MOUSE_SPRING_RTTI: u32 = 0x0126_812c;
const NAME_DAMPING: u32 = 0x010c_38a0;
const NAME_ELASTICITY: u32 = 0x010c_5b28;
const NAME_MAX_FORCE: u32 = 0x010c_5b0c;
const NAME_OBJECT_DAMPING: u32 = 0x010c_5b18;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
// Typed from 00c87100
pub fn bhk_mouse_spring_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let empty = e.mem.u32(me + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(empty));
    if empty {
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x50u32]).u32();
        let pad = 0x10 - (block & 0xf) as u8;
        let aligned = block.wrapping_add(u32::from(pad));
        e.mem.set_u8(aligned.wrapping_sub(1), pad);
        let info = e.call(CINFO_CONSTRUCT, &args![aligned]).u32();
        let has_action = e.mem.u32(me + 8) != 0;
        e.mem.set_u32(me + 0xc, info);
        if has_action {
            typed_call!(FAMILY,0x00c8_6d20, crate::havok::dispatch_ops::bhkmousespringaction::bhk_mouse_spring_action_copy_cinfo(e, this, info));
        }
    }
    let info = e.mem.u32(me + 0xc);
    e.mem.set_u32(word, saved);
    info
}

// Typed from 00c873d0
pub fn bhk_mouse_spring_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(UNARY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(MOUSE_SPRING_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    let values = e.with_stack(0x40, |e, local| {
        let info = local.addr();
        e.mem.set_u32(info, 0);
        e.mem.set_u32(info + 4, 0);
        for offset in [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c] {
            e.mem.set_u32(info + offset, 0);
        }
        for (index, default) in DEFAULT_FLOATS.into_iter().enumerate() {
            let bits = x87_quiet_bits(e.mem.u32(default));
            e.mem.set_u32(
                info + 0x30 + 4 * u32::try_from(index).expect("index fits in a game word"),
                bits,
            );
        }
        typed_call!(
            FAMILY,
            0x00c8_6d20,
            crate::havok::dispatch_ops::bhkmousespringaction::bhk_mouse_spring_action_copy_cinfo(
                e, this, info
            )
        );
        [0x30, 0x34, 0x3c, 0x38].map(|offset| x87_quiet_bits(e.mem.u32(info + offset)))
    });
    for (name, bits) in [
        NAME_DAMPING,
        NAME_ELASTICITY,
        NAME_OBJECT_DAMPING,
        NAME_MAX_FORCE,
    ]
    .into_iter()
    .zip(values)
    {
        let text = e.call(VIEWER_STRING_FLOAT, &args![name, bits]).u32();
        push_viewer_string(e, strings, text);
    }
    e.mem.set_u32(word, saved);
}
