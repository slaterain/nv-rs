use super::layouts::BhkOrientHingedBodyAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_COPY_MEMBERS: u32 = 0x00c8_6800;
const HAVOK_ACTION_CONSTRUCT: u32 = 0x00d2_acf0;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}
const THREAD_CONTEXT: u32 = 0x2b4;
const THREAD_CONTEXT_VALUE: u32 = 0x10;
fn havok_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;
const CLASS_RTTI: u32 = 0x0126_83ec;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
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
// Typed from 00cb8470
pub fn bhk_orient_hinged_body_action_copy_members(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    clone: Ptr,
    process: Ptr,
) {
    e.call(BASE_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00cb88d0
pub fn bhk_orient_hinged_body_action_init(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    cinfo: Ptr,
) {
    let (word, saved) = enter_context(e);
    let allocator = havok_allocator(e);
    let block = e.vcall(allocator, 4, &args![0x60u32]).u32();
    e.mem.set_u16(block + 4, 0x60);
    let info = cinfo.addr();
    let first = e.mem.u32(info + 4);
    let float_30 = x87_quiet_bits(e.mem.u32(info + 0x30));
    let float_34 = x87_quiet_bits(e.mem.u32(info + 0x34));
    let action = e
        .call(
            HAVOK_ACTION_CONSTRUCT,
            &args![
                block,
                first,
                info + 0x10,
                info + 0x20,
                float_30,
                float_34,
                0u32
            ],
        )
        .u32();
    e.vcall(this.addr(), 0x8c, &args![action]);
    e.call(HAVOK_RELEASE, &args![action]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00cb89c0
pub fn bhk_orient_hinged_body_action_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
