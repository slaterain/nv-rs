use super::layouts::BhkPositionConstraintMotor;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn transfer_word(e: &mut Engine, stream: u32, io_pointer: u32, function_slot: u32, address: u32) {
    let io = e.mem.u32(stream + io_pointer);
    let function = e.mem.u32(io + function_slot);
    let transferred = e.with_stack(4, |e, size| {
        e.mem.set_u32(size.addr(), 4);
        e.call(function, &args![io, address, 4u32, size, 1u32])
            .u32()
    });
    let total = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, total.wrapping_add(transferred));
}
// Typed from 00cf41c0
pub fn the_reader_reads_the_four_words_through_the_input_object(
    e: &mut Engine,
    this: Ptr<BhkPositionConstraintMotor>,
    stream: Ptr,
) {
    typed_call!(FAMILY,0x00d8_6100, crate::havok::sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::stream_transfers_hand_both_fields_to_the_streams_function(e, stream.addr(), this.addr()));
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        transfer_word(e, stream.addr(), 0x24c, 8, this.addr() + offset);
    }
}

// Typed from 00cf4260
pub fn the_writer_writes_the_four_words_through_the_output_object(
    e: &mut Engine,
    this: Ptr<BhkPositionConstraintMotor>,
    stream: Ptr,
) {
    typed_call!(FAMILY,0x00d8_6160, crate::havok::sdk::support_96_broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records::the_second_transfer_uses_the_other_stream_slot(e, stream.addr(), this.addr()));
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        transfer_word(e, stream.addr(), 0x250, 0xc, this.addr() + offset);
    }
}
