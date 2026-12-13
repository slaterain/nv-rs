use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d32be0
pub fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_1(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 == 0 {
        return entry.addr();
    }
    typed_call!(
        FAMILY,
        0x00d4_17b0,
        crate::havok::utility_ops::support_93_finds_the_entry_and_calls::finds_the_entry_and_calls(
            e,
            word_1,
            entry.addr(),
            word_3
        )
    )
}

// Typed from 00d32c00
pub fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_2(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 == 0 {
        return entry.addr();
    }
    typed_call!(
        FAMILY,
        0x00d4_17f0,
        crate::havok::sdk::support_93_registers_the_group_twice::stores_into_the_first_free_entry(
            e,
            word_1,
            entry.addr(),
            word_3
        )
    )
}

// Typed from 00d32c20
pub fn the_slot_0c_10_and_14_functions_jump_only_for_a_cleaned_up_entry_3(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 == 0 {
        return entry.addr();
    }
    typed_call!(
        FAMILY,
        0x00d4_1830,
        crate::havok::sdk::support_93_registers_the_group_twice::clears_the_first_entry_with_the_id(
            e,
            word_1,
            entry.addr(),
            word_3
        )
    )
}
