use engine_core::prelude::*;
const INVALIDATE_TIM: u32 = 0x00da_3510;
const PREDICATE_CREATE: u32 = 0x00d4_18d0;
const DESTROY_MACHINE: u32 = 0x00da_42b0;
const PREDICATE_DESTROY: u32 = 0x00d4_18b0;
const PREDICATE_CLEANUP: u32 = 0x00d4_1860;
const NO_HIT_ANSWER: u32 = 0x0126_8370;
const NO_HIT_TIME: u32 = 0x010c_eb6c;
const PREDICATE_SEP_NORMAL: u32 = 0x00d4_1930;
// Typed from 00d32b20
pub fn hands_the_track_to_the_invalidate_unless_the_entry_is_cleaned_up(
    e: &mut Engine,
    _unused_0: u32,
    entry: Ptr,
    word_3: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 != 0 {
        return entry.addr();
    }
    e.call(INVALIDATE_TIM, &args![entry.addr() + 0x10, word_3])
        .u32()
}

// Typed from 00d32b70
pub fn creates_then_marks_the_entry(e: &mut Engine, input: u32, word_2: u32, entry: Ptr) -> u32 {
    let result = e
        .call(PREDICATE_CREATE, &args![input, word_2, entry.addr()])
        .u32();
    let flags = e.mem.u8(entry.addr() + 0xb);
    e.mem.set_u8(entry.addr() + 0xb, (flags & 0xbf) | 0x20);
    result
}

// Typed from 00d32ba0
pub fn destroys_the_machine_or_jumps_to_the_predicate_function(
    e: &mut Engine,
    word_1: u32,
    entry: Ptr,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 != 0 {
        return e
            .call(
                PREDICATE_DESTROY,
                &args![word_1, entry.addr(), word_3, word_4],
            )
            .u32();
    }
    e.call(
        DESTROY_MACHINE,
        &args![entry.addr() + 0x10, word_5, word_3, word_4],
    )
    .u32()
}

// Typed from 00d32bd0
pub fn jumps_to_the_predicate_cleanup(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
) -> u32 {
    e.call(PREDICATE_CLEANUP, &args![word_1, word_2, word_3, word_4])
        .u32()
}

// Typed from 00d32ca0
pub fn fills_the_answer_buffer_or_jumps_to_the_separating_normal(
    e: &mut Engine,
    word_1: u32,
    word_2: u32,
    entry: Ptr,
    answer: Ptr,
) -> u32 {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 != 0 {
        return e
            .call(
                PREDICATE_SEP_NORMAL,
                &args![word_1, word_2, entry.addr(), answer.addr()],
            )
            .u32();
    }
    let time = x87_quiet_bits(e.mem.u32(NO_HIT_TIME));
    for lane in 0..4u32 {
        let word = e.mem.u32(NO_HIT_ANSWER + 4 * lane);
        e.mem.set_u32(answer.addr() + 4 * lane, word);
    }
    e.mem.set_u32(answer.addr() + 0xc, time);
    answer.addr()
}
