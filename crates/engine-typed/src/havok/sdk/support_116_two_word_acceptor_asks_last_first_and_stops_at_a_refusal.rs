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
const BASE_CONSTRUCTOR: u32 = 0x00cb_fba0;
fn store_array_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010e_90e8);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_90dc);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_90c8);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_90bc);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_90b0);
}
// Typed from 00e49bc0
pub fn two_word_acceptor_asks_last_first_and_stops_at_a_refusal(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    first: u32,
    second: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x2c));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x28), count),
        8,
        4,
        &[first, second],
    );
    out
}

// Typed from 00e49c20
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn wider_acceptors_pass_all_their_words(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) -> u32 {
    let this = this.addr();
    let count = e.mem.i32(this.wrapping_add(0x28));
    all_accept(
        e,
        out,
        (this.wrapping_add(0x24), count),
        0xc,
        4,
        &[word_2, word_3, word_4, word_5, word_6],
    );
    out
}

// Typed from 00e49fe0
pub fn plain_constructor_stores_the_vtables_and_an_empty_array(e: &mut Engine, this: Ptr) -> u32 {
    let this = this.addr();
    e.call(BASE_CONSTRUCTOR, &args![this]);
    store_array_vtables(e, this);
    e.mem.set_u32(this.wrapping_add(0x30), 0);
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0x8000_0000);
    this
}
