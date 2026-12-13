use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_START: u32 = 0x010c_b7b8;
const ONE: u32 = 0x0101_2068;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn find_or_make_modifier(e: &mut Engine, owner: u32, entity: u32, kind: u32) -> (u32, bool) {
    let found = typed_call!(
        FAMILY,
        0x00d2_77c0,
        crate::havok::sdk::hkpworldconstraintutil::hkp_world_constraint_util_find_modifier(
            e,
            Ptr::new(owner),
            kind
        )
    );
    if found != 0 {
        return (found, false);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![MODIFIER_SIZE]).u32();
    let modifier = if block != 0 {
        e.mem.set_u16(
            block,
            u16::from_le_bytes([kind.to_le_bytes()[0], kind.to_le_bytes()[1]]),
        );
        e.mem.set_u16(
            block + 0x10,
            u16::from_le_bytes([
                MODIFIER_SIZE.to_le_bytes()[0],
                MODIFIER_SIZE.to_le_bytes()[1],
            ]),
        );
        block
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00d2_7960,
        crate::havok::service_ops::hkpworldconstraintutil::hkp_world_constraint_util_add_modifier(
            e,
            Ptr::new(owner),
            Ptr::new(entity),
            Ptr::new(modifier)
        )
    );
    (modifier, true)
}
fn profile_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const MODIFIER_SIZE: u32 = 0x40;
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cdf960
pub fn the_one_vector_function_handles_new_and_existing_modifiers(
    e: &mut Engine,
    first_object: u32,
    side: u32,
    second_object: u32,
    vector: Ptr,
) {
    let owner = e.vcall(first_object, 0x40, &args![]).u32();
    if owner == 0 {
        return;
    }
    e.vcall(second_object, 0x18, &args![]);
    profile_record(e, LABEL_START);
    let (modifier, made) = find_or_make_modifier(e, owner, second_object, 0x18);
    let same_side = side == e.mem.u32(owner + 0x14);
    if made {
        let one = e.mem.u32(ONE);
        let (vector_at, ones_at) = if same_side {
            (modifier + 0x20, modifier + 0x30)
        } else {
            (modifier + 0x30, modifier + 0x20)
        };
        copy_vector(e, vector.addr(), vector_at);
        for lane in 0..4 {
            e.mem.set_u32(ones_at + 4 * lane, one);
        }
    } else {
        let target = if same_side { 0x20 } else { 0x30 };
        copy_vector(e, vector.addr(), modifier + target);
        let first = x87_m32(e.mem.u32(modifier + 0x2c));
        if first == 0.0 {
            let second = x87_m32(e.mem.u32(modifier + 0x3c));
            if second == 0.0 {
                e.mem.set_u32(modifier + 0x2c, 0x3f80_0000);
                e.mem.set_u32(modifier + 0x3c, 0x3f80_0000);
            }
        }
    }
    profile_record(e, LABEL_END);
}
