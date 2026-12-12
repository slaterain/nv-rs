use super::layouts::BhkLiquidAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COUNT_LIQUID_ACTION: u32 = 0x0126_841c;
const LIST_CLEAR: u32 = 0x00b4_df30;
const MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const OBJECT_POOL: u32 = 0x011f_6238;
const POOL_FREE: u32 = 0x00aa_4060;
const TARGET_MAP: u32 = 0x011b_2190;
const UNARY_DESTRUCT: u32 = 0x00c8_6720;
const VTABLE_LIQUID_ACTION: u32 = 0x0108_f1bc;
fn map_get(e: &mut Engine, key: u32) -> u32 {
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), 0);
        e.call(MAP_GET_AT, &args![TARGET_MAP, key, out]);
        e.mem.u32(out.addr())
    })
}
const MAP_GET_AT: u32 = 0x00a5_3c30;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
const FIND_BY_KEY: u32 = 0x0065_3290;
const FIND_KEY: u32 = 0x0120_43f8;
const PROPERTY_ID: u32 = 0x0126_7b70;
fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cbc920
pub fn bhk_liquid_action_destruct(e: &mut Engine, this: Ptr<BhkLiquidAction>) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_LIQUID_ACTION);
    let (word, saved) = enter_scope(e);
    let target = e.get(this, BhkLiquidAction::pTargetObject);
    if target != 0 {
        let list = map_get(e, target);
        if list != 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), me);
                e.call(0x00cb_c810, &args![list, slot]);
            });
            if e.mem.u32(list + 4) == 0 && e.mem.u32(list) == 0 {
                let key = e.get(this, BhkLiquidAction::pTargetObject);
                e.call(MAP_REMOVE_AT, &args![TARGET_MAP, key]);
                e.call(LIST_CLEAR, &args![list]);
                e.call(POOL_FREE, &args![OBJECT_POOL, list]);
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c8_76a0,
        crate::havok::dispatch_ops::bhkserializable::bhk_serializable_kill(e, this.cast())
    );
    e.mem.set_u32(word, saved);
    let count = e.mem.u32(COUNT_LIQUID_ACTION);
    e.mem.set_u32(COUNT_LIQUID_ACTION, count.wrapping_sub(1));
    e.call(UNARY_DESTRUCT, &args![this]);
}

// Typed from 00cbd520
pub fn bhk_liquid_action_init(e: &mut Engine, this: Ptr<BhkLiquidAction>, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    copy_float(e, info + 8, me + 0x1c);
    copy_float(e, info + 0xc, me + 0x20);
    copy_float(e, info + 0x10, me + 0x14);
    copy_float(e, info + 0x14, me + 0x18);
    let block = allocate_sized(e, 0x30);
    let hk_object = e.mem.u32(info + 4);
    let action = typed_call!(
        FAMILY,
        0x00d2_c910,
        crate::havok::dispatch_ops::hkliquidaction::hk_liquid_action_hk_liquid_action(
            e, block, hk_object, 0u32
        )
    );
    e.vcall(me, 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    let hk_object = e.mem.u32(info + 4);
    // The `hkpPropertyValue` local `00c85ef0` returns by value (8 bytes).
    let value = e.with_stack(8, |e, out| {
        let found = typed_call!(
            FAMILY,
            0x00c8_5ef0,
            crate::havok::bodies::world_object_property(e, out, hk_object, PROPERTY_ID)
        )
        .addr();
        e.mem.u32(found)
    });
    if value != 0 {
        // 00cbd5fc: `00653290` (RET 4) is a thiscall on the value (ECX from 00cbd5ee).
        let reference = e.call(FIND_BY_KEY, &args![value, FIND_KEY]).u32();
        if reference != 0 {
            let node = e.mem.u32(reference + 8);
            if node != 0 {
                let target = e.mem.u32(node + 0x18);
                if target != 0 {
                    typed_call!(FAMILY,0x00cb_cbd0, crate::havok::service_ops::bhkliquidaction::bhk_liquid_action_set_target_object(e, this.cast(), target));
                }
            }
        }
    }
    e.vcall(me, 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}
