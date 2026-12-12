use super::layouts::HkCachedHashMap;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d87600
pub fn find_or_insert_returns_the_stored_value_or_inserts_the_given_one(
    e: &mut Engine,
    this: Ptr<HkCachedHashMap>,
    key: Ptr,
    value: u32,
) -> u32 {
    let index = e.call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(4, |e, out| {
        let out = typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                this.cast(),
                out,
                index
            )
        )
        .cast::<()>();
        e.mem.u8(out.addr()) != 0
    });
    if valid {
        return typed_call!(
            FAMILY,
            0x00d8_7440,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                e,
                this.cast(),
                index
            )
        );
    }
    e.call(0x00d8_74d0, &args![this, key, value]);
    value
}

// Typed from 00d87650
pub fn get_with_default_and_the_pointer_lookup(
    e: &mut Engine,
    this: Ptr<HkCachedHashMap>,
    key: Ptr,
    out: Ptr,
) -> u32 {
    let index = e.call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(4, |e, flag| {
        let flag = typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                this.cast(),
                flag,
                index
            )
        )
        .cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    if valid {
        let value = typed_call!(
            FAMILY,
            0x00d8_7440,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                e,
                this.cast(),
                index
            )
        );
        e.mem.set_u32(out.addr(), value);
        return 0;
    }
    1
}

// Typed from 00d87800
pub fn hk_cached_hash_map_get_with_default(
    e: &mut Engine,
    this: Ptr<HkCachedHashMap>,
    key: Ptr,
    default: u32,
) -> u32 {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), default);
        typed_call!(
            FAMILY,
            0x00d8_7650,
            crate::havok::link_ops::hkstringmap::get_with_default_and_the_pointer_lookup(
                e,
                this.cast(),
                key,
                slot
            )
        );
        e.mem.u32(slot.addr())
    })
}

// Typed from 00d87820
pub fn hk_cached_hash_map_remove(e: &mut Engine, this: Ptr<HkCachedHashMap>, key: Ptr) -> u32 {
    let index = e.call(0x00d8_7580, &args![this, key]).i32();
    let valid = e.with_stack(4, |e, flag| {
        let flag = typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                this.cast(),
                flag,
                index
            )
        )
        .cast::<()>();
        e.mem.u8(flag.addr()) != 0
    });
    if valid {
        e.call(0x00d8_76a0, &args![this, index as u32]);
        return 0;
    }
    1
}
