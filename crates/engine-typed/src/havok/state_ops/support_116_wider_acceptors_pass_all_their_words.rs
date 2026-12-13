use engine_core::prelude::*;
fn all_accept(
    e: &mut Engine,
    out: u32,
    list: (u32, i32),
    interface_offset: u32,
    slot: u32,
    words: &[u32],
) {
    let (array_address, count) = list;
    let last = words.last().copied().unwrap_or(0);
    let mut index = count.wrapping_sub(1);
    let mut accepted = true;
    while index >= 0 {
        let array = e.mem.u32(array_address);
        let object = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        let answer = e.with_stack(4, |e, answer_slot| {
            e.mem.set_u32(answer_slot.addr(), last);
            let mut call_words = vec![answer_slot.addr()];
            call_words.extend_from_slice(words);
            let at = e
                .vcall(object.wrapping_add(interface_offset), slot, &call_words)
                .u32();
            e.mem.u8(at)
        });
        if answer == 0 {
            accepted = false;
            break;
        }
        index -= 1;
    }
    e.mem.set_u8(out, u8::from(accepted));
}
// Typed from 00e49c90
pub fn wider_acceptors_pass_all_their_words(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x24));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x20), count),
        0x10,
        0,
        &[word_2, word_3, word_4, word_5],
    );
    out
}

// Typed from 00e49cf0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn wider_acceptors_pass_all_their_words_ov2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x28));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x24), count),
        0xc,
        0,
        &[word_2, word_3, word_4, word_5, word_6, word_7, word_8],
    );
    out
}

// Typed from 00e49d60
pub fn wider_acceptors_pass_all_their_words_ov3(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x20));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x1c), count),
        0x14,
        4,
        &[first, second],
    );
    out
}
