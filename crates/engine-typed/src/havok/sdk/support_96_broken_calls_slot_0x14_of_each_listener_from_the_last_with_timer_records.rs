use engine_core::prelude::*;
const LABEL_BROKEN: u32 = 0x010c_cabc;
fn fire_listeners(e: &mut Engine, instance: u32, label: u32, slot: u32) {
    let array = e.mem.u32(instance + 4).wrapping_add(0x20);
    let mut index = u32::from(e.mem.u16(array + 4)).wrapping_sub(1) as i32;
    while index >= 0 {
        let data = e.mem.u32(array);
        if e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4))) != 0 {
            profile_record(e, label);
            let data = e.mem.u32(array);
            let listener = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            e.vcall(listener, slot, &args![instance]);
            profile_record(e, LABEL_END);
        }
        index = index.wrapping_sub(1);
    }
    e.call(CLEANUP_NULL_POINTERS, &args![array]);
}
const CLEANUP_NULL_POINTERS: u32 = 0x00d8_5d40;
const LABEL_END: u32 = 0x010c_41f8;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const LABEL_REPAIRED: u32 = 0x010c_cacc;
fn transfer_two_fields(
    e: &mut Engine,
    context: u32,
    data: u32,
    stream_offset: u32,
    callback_offset: u32,
) -> u32 {
    e.with_stack(4, |e, count| {
        let count = count.addr();
        let mut result = 0;
        for field in [0xcu32, 0x10] {
            let stream = e.mem.u32(context.wrapping_add(stream_offset));
            let callback = e.mem.u32(stream.wrapping_add(callback_offset));
            e.mem.set_u32(count, 4);
            result = e
                .call(
                    callback,
                    &args![stream, data.wrapping_add(field), 4u32, count, 1u32],
                )
                .u32();
            let total = e.mem.u32(stream.wrapping_add(4));
            e.mem
                .set_u32(stream.wrapping_add(4), total.wrapping_add(result));
        }
        result
    })
}
// Typed from 00d85fa0
pub fn broken_calls_slot_0x14_of_each_listener_from_the_last_with_timer_records(
    e: &mut Engine,
    instance: u32,
) {
    fire_listeners(e, instance, LABEL_BROKEN, 0x14);
}

// Typed from 00d86050
pub fn repaired_calls_slot_0x18_and_a_full_stream_takes_no_records(e: &mut Engine, instance: u32) {
    fire_listeners(e, instance, LABEL_REPAIRED, 0x18);
}

// Typed from 00d86100
pub fn stream_transfers_hand_both_fields_to_the_streams_function(
    e: &mut Engine,
    context: u32,
    data: u32,
) -> u32 {
    transfer_two_fields(e, context, data, 0x24c, 8)
}

// Typed from 00d86160
pub fn the_second_transfer_uses_the_other_stream_slot(
    e: &mut Engine,
    context: u32,
    data: u32,
) -> u32 {
    transfer_two_fields(e, context, data, 0x250, 0xc)
}
