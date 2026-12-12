use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}
const SCOPE_WORD: u32 = 0x2b4;
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}
const DEFAULT_FIRST_FLOAT: u32 = 0x0101_e2bc;
const DEFAULT_SECOND_FLOAT: u32 = 0x0101_3ea4;
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const BINARY_ACTION_GET_VIEWER_STRINGS: u32 = 0x00c8_ad40;
const CLASS_TEXT: u32 = 0x0126_85c8;
const VIEWER_STRING: u32 = 0x00a7_d330;
fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    let index = e.mem.u16(list + 0xa) as u32;
    let capacity = e.mem.u16(list + 8) as u32;
    if index >= capacity {
        let grow_by = e.mem.u16(list + 0xe) as u32;
        e.call(ARRAY_GROW, &args![list, grow_by + index]);
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        e.call(ARRAY_SET_AT, &args![list, index, value]);
    });
}
const ARRAY_GROW: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
// Typed from 00cc3d60
pub fn bhk_dashpot_action_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c8_76f0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_lock(e)
    );
    let clone = typed_call!(FAMILY,0x00cc_3b30, crate::havok::dispatch_ops::bhkdashpotaction::allocate_and_construct_makes_a_0x10_byte_action(e)).cast::<()>();
    e.vcall(this.addr(), 0xd0, &args![clone, process]);
    typed_call!(
        FAMILY,
        0x00c8_7700,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, old);
    clone
}

// Typed from 00cc3e50
pub fn bhk_dashpot_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let raw = e.call(POOL_ALLOCATE, &args![POOL, 0x50u32]).u32();
        let adjust = 0x10 - (raw.to_le_bytes()[0] & 0xf);
        let cinfo = raw.wrapping_add(adjust as u32);
        e.mem.set_u8(cinfo.wrapping_sub(1), adjust);
        for offset in [0, 4, 8] {
            e.mem.set_u32(cinfo + offset, 0);
        }
        for offset in (0x10..0x30).step_by(4) {
            e.mem.set_u32(cinfo + offset, 0);
        }
        let first = x87_quiet_bits(e.mem.u32(DEFAULT_FIRST_FLOAT));
        e.mem.set_u32(cinfo + 0x30, first);
        let second = x87_quiet_bits(e.mem.u32(DEFAULT_SECOND_FLOAT));
        e.mem.set_u32(cinfo + 0x34, second);
        let has_action = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_action {
            typed_call!(
                FAMILY,
                0x00cc_3a50,
                crate::havok::dispatch_ops::bhkdashpotaction::bhk_dashpot_action_copy_cinfo(
                    e, this, cinfo
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00cc4070
pub fn bhk_dashpot_action_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    e.call(BINARY_ACTION_GET_VIEWER_STRINGS, &args![this, list]);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    e.with_stack(0x3c, |e, local| {
        let cinfo = local.addr();
        let first = x87_quiet_bits(e.mem.u32(DEFAULT_FIRST_FLOAT));
        let second = x87_quiet_bits(e.mem.u32(DEFAULT_SECOND_FLOAT));
        for offset in [0, 4, 8] {
            e.mem.set_u32(cinfo + offset, 0);
        }
        for offset in (0x10..=0x2c).step_by(4) {
            e.mem.set_u32(cinfo + offset, 0);
        }
        e.mem.set_u32(cinfo + 0x30, first);
        e.mem.set_u32(cinfo + 0x34, second);
        typed_call!(
            FAMILY,
            0x00cc_3a50,
            crate::havok::dispatch_ops::bhkdashpotaction::bhk_dashpot_action_copy_cinfo(
                e, this, cinfo
            )
        );
    });
    leave_scope(e, old);
}
