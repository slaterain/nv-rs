enum Leave {
    Counter,
    Finish,
}
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BODY_DESCRIPTOR_TABLE: u32 = 0x010c_eb44;
const LABEL_END: u32 = 0x0107_6f38;
const LABEL_LT_CVX_LST: u32 = 0x010c_eb84;
const LABEL_ST_STREAM: u32 = 0x010c_eb70;
const LABEL_ST_TIM: u32 = 0x010c_eb7c;
const MEMCPY: u32 = 0x00ec_44d0;
const NO_HIT_TIME: u32 = 0x010c_eb6c;
fn append_record(e: &mut Engine, stream: u32, label: u32, second_label: Option<u32>, size: u32) {
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        if let Some(second) = second_label {
            e.mem.set_u32(cursor + 0xc, second);
        }
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + size);
    }
}
fn profile_stream(e: &mut Engine) -> u32 {
    let slot: u32 = e.global(PROFILE_SLOT);
    e.call(TLS_GET_VALUE, &args![slot]).u32()
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00d32cd0
pub fn process(e: &mut Engine, pair: Ptr, input: u32, agent: Ptr, query: Ptr, context: Ptr) -> u32 {
    e.with_stack(0x1144, |e, frame| {
        // The exe's `ESP` once the prologue is done lies 12 bytes below the frame.
        let s = frame.addr().wrapping_sub(0xc);
        let (pair, agent, query, context) =
            (pair.addr(), agent.addr(), query.addr(), context.addr());
        let stream = profile_stream(e);
        append_record(e, stream, LABEL_LT_CVX_LST, Some(LABEL_ST_TIM), 0x10);
        let second_body = e.mem.u32(pair + 4);
        let owner = e.mem.u32(second_body);
        e.mem.set_u32(s + 0x24, owner);
        typed_call!(FAMILY,0x00d3_3670, crate::havok::object_ops::support_92_skips_the_copy_without_a_buffer::copies_the_record(e, Ptr::new(s + 0xd0), Ptr::new(context)));
        let mut entered_flagged = e.mem.u8(agent + 0xb) & 0x20 != 0;
        let leave = 'run: loop {
            if !entered_flagged {
                let stream = profile_stream(e);
                e.mem.set_u32(s + 0x28, stream);
                append_record(e, stream, LABEL_ST_STREAM, None, 0xc);
                let counter = e.mem.u16(agent + 0xc);
                e.mem.set_u16(agent + 0xc, counter.wrapping_sub(1));
                if (counter as i16) >= 0 {
                    break 'run Leave::Counter;
                }
                e.mem.set_u16(agent + 0xc, 0x19);
                let first_body = e.mem.u32(pair);
                let second_body = e.mem.u32(pair + 4);
                let first_transform = e.mem.u32(first_body + 8);
                let second_transform = e.mem.u32(second_body + 8);
                typed_call!(FAMILY,0x00cb_22f0, crate::havok::maths::set_mul_inverse_mul(e, Ptr::new(s + 0x40), Ptr::new(first_transform), Ptr::new(second_transform)));
                let first_body = e.mem.u32(pair);
                let second_body = e.mem.u32(pair + 4);
                let first_word = e.mem.u32(first_body);
                e.mem.set_u32(s + 0x34, first_word);
                let second_word = e.mem.u32(second_body);
                e.mem.set_u32(s + 0x38, second_word);
                let third = e.mem.u32(pair + 0xc);
                e.mem.set_u32(s + 0x2c, s + 0x40);
                let transform = e.mem.u32(first_body + 8);
                e.mem.set_u32(s + 0x30, transform);
                let reading = crate::havok::quiet_bits(e.mem.u32(third + 8));
                e.mem.set_u32(s + 0x3c, reading);
                let found = typed_call!(FAMILY,0x00da_bca0, crate::havok::gsk::closest_point(e, Ptr::new(s + 0x2c), Ptr::new(agent), Ptr::new(query), Ptr::new(s + 0xc0)));
                if found == 0 {
                    break 'run Leave::Counter;
                }
                let machine_owner = e.mem.u32(context + 4);
                let object = e.mem.u32(pair + 0x10);
                let third = e.mem.u32(pair + 0xc);
                let dispatcher = e.mem.u32(third);
                typed_call!(FAMILY,0x00da_42b0, crate::havok::contact_ops::hkpagent1nmachine::hk_agent1n_machine_destroy(e, Ptr::new(agent + 0x10), Ptr::new(dispatcher), object, machine_owner));
                let flags = e.mem.u8(agent + 0xb) | 0x20;
                e.mem.set_u8(agent + 0xb, flags);
                e.mem.set_u32(agent + 0xc, 0);
                let first_body = e.mem.u32(pair);
                let second_body = e.mem.u32(pair + 4);
                let object = e.mem.u32(pair + 0x10);
                typed_call!(FAMILY,0x00d3_3600, crate::havok::object_ops::support_92_skips_the_copy_without_a_buffer::skips_the_copy_without_a_buffer(e, Ptr::new(s + 0xd0), first_body, second_body, Ptr::new(context), Ptr::new(object)));
            }
            entered_flagged = false;
            // The body descriptor and the copy of the pair's record.
            e.mem.set_u16(s + 0x32, 1);
            e.mem.set_u32(s + 0x34, 2);
            e.mem.set_u32(s + 0x2c, BODY_DESCRIPTOR_TABLE);
            let object = e.mem.u32(pair + 0x10);
            e.mem.set_u32(s + 0x38, object);
            e.mem.set_u8(s + 0x3c, 0);
            typed_call!(FAMILY,0x00d3_3260, crate::havok::dispatch_ops::hkpconvexlistagent3::copy_record(e, Ptr::<()>::new(s + 0x40), Ptr::new(pair)));

            for (from, to) in [
                (0x60, 0xa0),
                (0x70, 0xb0),
                (0x74, 0xb4),
                (0x78, 0xb8),
                (0x7c, 0xbc),
            ] {
                let word = e.mem.u32(pair + from);
                e.mem.set_u32(s + to, word);
            }
            e.mem.set_u32(s + 0x50, s + 0x2c);
            let answer = typed_call!(FAMILY,0x00d4_1a30, crate::havok::agents::pred_gsk_process(e, Ptr::new(s + 0x40), Ptr::new(input), Ptr::new(agent), Ptr::new(query), Ptr::new(context)));
            e.mem.set_u32(s + 0x28, answer);
            let word = e.mem.u32(s + 0x38);
            e.mem.set_u32(s + 0x50, word);
            if e.mem.u8(s + 0x3c) == 0 {
                if e.mem.u8(agent + 0xe) == 0 || e.mem.u8(agent + 0xb) & 0x40 != 0 {
                    break 'run Leave::Finish;
                }
                // The smaller of the two parent chains' root floats, doubled and negated.
                let mut root = e.mem.u32(pair + 4);
                loop {
                    let parent = e.mem.u32(root + 0xc);
                    if parent == 0 {
                        break;
                    }
                    root = parent;
                }
                let second_float = f32::from_bits(crate::havok::quiet_bits(e.mem.u32(root + 0x4c)));
                let mut root = e.mem.u32(pair);
                loop {
                    let parent = e.mem.u32(root + 0xc);
                    if parent == 0 {
                        break;
                    }
                    root = parent;
                }
                let first_float = f32::from_bits(crate::havok::quiet_bits(e.mem.u32(root + 0x4c)));
                let smaller = if second_float > first_float {
                    first_float
                } else {
                    second_float
                };
                let doubled = crate::native::to_float(f64::from(smaller) + f64::from(smaller));
                let limit = f32::from_bits(e.mem.u32(query + 0xc));
                // `FCOMPP` then a test of the C0 and C3 bits: only a strictly greater,
                // ordered value goes on.
                let goes_on = -doubled > limit;
                if !goes_on {
                    break 'run Leave::Finish;
                }
            }
            // Publish the results in the context when the contact float changed.
            let current = f32::from_bits(e.mem.u32(context + 0x3030));
            let found = f32::from_bits(e.mem.u32(s + 0x1100));
            if found != current {
                let object = e.mem.u32(pair + 0x10);
                let machine_owner = e.mem.u32(context + 4);
                e.vcall(object, 0x20, &args![machine_owner, context + 0x3050]);
                for (from, to) in [
                    (0x1100, 0x3030),
                    (0x1104, 0x3034),
                    (0x1110, 0x3040),
                    (0x1114, 0x3044),
                    (0x1118, 0x3048),
                    (0x111c, 0x304c),
                ] {
                    let word = e.mem.u32(s + from);
                    e.mem.set_u32(context + to, word);
                }
                for (from, to) in [(0x10e0, 0x3010), (0x10f0, 0x3020)] {
                    for lane in 0..4 {
                        let word = e.mem.u32(s + from + 4 * lane);
                        e.mem.set_u32(context + to + 4 * lane, word);
                    }
                }
                for word in 0..12 {
                    let value = e.mem.u32(s + 0x1120 + 4 * word);
                    e.mem.set_u32(context + 0x3050 + 4 * word, value);
                }
            }
            let word = e.mem.u32(s + 0xd0);
            e.mem.set_u32(context, word);
            let buffer = e.mem.u32(context + 0x3080);
            if buffer != 0 {
                e.call(MEMCPY, &args![buffer, s + 0xd4, 0x1008u32]);
            }
            let machine_owner = e.mem.u32(context + 4);
            let object = e.mem.u32(pair + 0x10);
            typed_call!(FAMILY,0x00d4_1860, crate::havok::callback_ops::hkppredgskagent3::hkp_pred_gsk_agent3_cleanup(e, Ptr::new(input), Ptr::new(agent), object, machine_owner));
            let flags = e.mem.u8(agent + 0xb) & 0xdf;
            e.mem.set_u8(agent + 0xb, flags);
            if agent.wrapping_add(0xc) != 0 {
                e.mem.set_u32(agent + 0x10, 0);
                e.mem.set_u32(agent + 0x14, 0);
                e.mem.set_u32(agent + 0x18, 0x8000_0000);
            }
            typed_call!(FAMILY,0x00da_4430, crate::havok::contact_ops::hkpagent1nmachine::makes_a_track_with_one_end_sector(e, Ptr::new(agent + 0x10)));
            e.mem.set_u16(agent + 0xc, 0x19);
        };
        if matches!(leave, Leave::Counter) {
            let no_hit = crate::havok::quiet_bits(e.mem.u32(NO_HIT_TIME));
            e.mem.set_u32(query + 0xc, no_hit);
            let owner = e.mem.u32(s + 0x24);
            let entries = e.mem.u32(owner + 0x48);
            e.mem.set_u32(s + 0x18, entries);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let entries = e.mem.u32(s + 0x18);
            let list = e.mem.u32(router);
            let size = entries.wrapping_mul(4).wrapping_add(0x83) & 0xffff_ff80;
            e.mem.set_u32(router, size.wrapping_add(list));
            let entries = e.mem.u32(s + 0x18);
            e.mem.set_u32(s + 0x1c, list);
            let mut index = 0u32;
            while (index as i32) < (entries as i32) {
                e.mem.set_u32(list + 4 * index, index);
                index += 1;
            }
            e.mem.set_u32(list + entries.wrapping_mul(4), 0xffff_ffff);
            let machine_arguments = e.mem.u32(s + 0x24).wrapping_add(0x14);
            typed_call!(FAMILY,0x00da_4aa0, crate::havok::agent_tracks_ops::hkpagent1nmachineprocess::hk_agent1n_machine_process(e, Ptr::new(agent + 0x10), Ptr::new(pair), Ptr::new(machine_arguments), Ptr::new(list), Ptr::new(context)));
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let list = e.mem.u32(s + 0x1c);
            e.mem.set_u32(router, list);
            e.mem.set_u32(s + 0x28, agent + 0x1c);
        }
        let flags = e.mem.u8(agent + 0xb) | 0x40;
        e.mem.set_u8(agent + 0xb, flags);
        let stream = profile_stream(e);
        append_record(e, stream, LABEL_END, None, 0xc);
        e.mem.u32(s + 0x28).wrapping_add(0xf) & 0xffff_fff0
    })
}
