use super::layouts::BhkLiquidAction;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OBJECT_POOL: u32 = 0x011f_6238;
const POOL_FREE: u32 = 0x00aa_4060;
const MAP_SET_AT: u32 = 0x00b5_7ea0;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const TARGET_MAP: u32 = 0x011b_2190;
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
// Typed from 00cbc8b0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY,0x00cb_c720, crate::havok::dispatch_ops::bhkliquidaction::map_destructors_set_their_vtables_remove_everything_and_free_the_buckets(e, this));
    if flags & 1 != 0 {
        e.call(POOL_FREE, &args![OBJECT_POOL, this]);
    }
    this
}

// Typed from 00cbcbd0
pub fn bhk_liquid_action_set_target_object(
    e: &mut Engine,
    this: Ptr<BhkLiquidAction>,
    target: u32,
) {
    let (word, saved) = enter_scope(e);
    if target != 0 {
        e.set(this, BhkLiquidAction::pTargetObject, target);
        let mut list = map_get(e, target);
        if list == 0 {
            let head = e.call(POOL_ALLOCATE, &args![OBJECT_POOL, 8u32]).u32();
            if head != 0 {
                e.mem.set_u32(head, 0);
                e.mem.set_u32(head + 4, 0);
                list = head;
            }
            let key = e.get(this, BhkLiquidAction::pTargetObject);
            e.call(MAP_SET_AT, &args![TARGET_MAP, key, list]);
            if list == 0 {
                e.mem.set_u32(word, saved);
                return;
            }
        }
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), this.addr());
            typed_call!(FAMILY,0x00cb_c7b0, crate::havok::dispatch_ops::bhkliquidaction::ignores_a_null_word_and_fills_an_empty_head(e, Ptr::new(list), slot));
        });
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cbd4e0
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY,0x00cb_c740, crate::havok::dispatch_ops::bhkliquidaction::map_destructors_set_their_vtables_remove_everything_and_free_the_buckets_ov2(e, this));
    if flags & 1 != 0 {
        e.call(POOL_FREE, &args![OBJECT_POOL, this]);
    }
    this
}
