use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use engine_core::prelude::*;
use std::cmp::Ordering;
fn weld(e: &mut Engine, frame: u32, ctx: u32, bodies: u32, state: u32) {
    let list = e.mem.u32(state + 0x3080);
    let world = e.mem.u32(e.mem.u32(ctx));
    let mut handles = [0u16; 256];
    let mut queue = [0u16; 256];
    let mut queued = 0usize;
    let mut record_index = 0usize;
    let mut record = list + 0x408;
    if record < e.mem.u32(list) {
        loop {
            let contact = e.mem.u32(record);
            handles[record_index] = 0xffff;
            let mut conflict = false;
            let mut in_front = false;
            let mut other = list + 8;
            if other < e.mem.u32(list + 4) {
                loop {
                    let candidate = e.mem.u32(other);
                    if contact != candidate {
                        let limit = e.mem.u32(e.mem.u32(ctx + 0xc) + 0x60);
                        let tolerance = x87_quiet(e.mem.f32(world + 0x10));
                        let sum =
                            crate::native::to_float(f64::from(tolerance) + e.mem.f64(WELD_ADDEND));
                        match contact_relation(e, candidate, contact, tolerance, sum, limit) {
                            0 => {}
                            1 => {
                                in_front = true;
                                break;
                            }
                            _ => conflict = true,
                        }
                    }
                    other += 4;
                    if other >= e.mem.u32(list + 4) {
                        break;
                    }
                }
                if !in_front && conflict {
                    queue[queued] = u16::from_le_bytes([
                        record_index.to_le_bytes()[0],
                        record_index.to_le_bytes()[1],
                    ]);
                    queued += 1;
                }
            }
            if !in_front {
                let entry = e.mem.u32(record + 4);
                let key = e.mem.u32(entry + 8);
                let body = e.vcall(bodies, 0x14, &args![key, frame + 0x260]).u32();
                let first = e.mem.u32(ctx + 4);
                let first_word = e.mem.u32(first + 8);
                let entry_word = e.mem.u32(entry + 8);
                let shape = frame + 0x30;
                e.mem.set_u32(shape, body);
                e.mem.set_u32(shape + 4, entry_word);
                e.mem.set_u32(shape + 8, first_word);
                e.mem.set_u32(shape + 0xc, first);
                let contact = e.mem.u32(record);
                let callbacks = e.mem.u32(ctx + 0x10);
                let ctx0 = e.mem.u32(ctx);
                let dispatcher_holder = e.mem.u32(ctx + 0xc);
                let handle = u16::from_le_bytes(
                    (e.vcall(
                        callbacks,
                        0xc,
                        &args![ctx0, shape, dispatcher_holder, state, 0u32, contact],
                    )
                    .u32())
                    .to_le_bytes()[..2]
                        .try_into()
                        .unwrap(),
                );
                handles[record_index] = handle;
                if handle != 0xffff {
                    let callbacks = e.mem.u32(ctx + 0x10);
                    e.vcall(callbacks, 0x10, &args![0xffff_ffffu32]);
                }
            }
            record_index += 1;
            record += 0xc;
            if record >= e.mem.u32(list) {
                break;
            }
        }
    }
    let dispatcher = e.mem.u32(e.mem.u32(ctx + 0xc));
    for &index in &queue[..queued] {
        let at = list_record(list, u32::from(index));
        let entry = e.mem.u32(at + 4);
        let word = e.mem.u32(at + 8);
        let function = dispatcher_function(e, entry, dispatcher, 0x16c4);
        e.call(function, &args![entry, word, 0xffffu32]);
    }
    while queued >= 2 {
        profile_record(e, LABEL_CONFLICTS);
        let mut smallest = x87_quiet(e.mem.f32(INITIAL_DOT));
        let mut pair = (0usize, 1usize);
        for i in 0..queued {
            let first = e.mem.u32(list_record(list, u32::from(queue[i])));
            for (j, &index) in queue[..queued].iter().enumerate().skip(i + 1) {
                let second = e.mem.u32(list_record(list, u32::from(index)));
                let dot = normal_dot(e, first, second);
                if smallest > dot {
                    smallest = dot;
                    pair = (i, j);
                }
            }
        }
        let (i, j) = pair;
        let first_record = list_record(list, u32::from(queue[i]));
        let second_record = list_record(list, u32::from(queue[j]));
        let first_entry = e.mem.u32(first_record + 4);
        let second_entry = e.mem.u32(second_record + 4);
        let world_object = e.mem.u32(e.mem.u32(ctx));
        let flagged = |e: &Engine, object: u32| {
            let dispatcher = e.mem.u32(e.mem.u32(ctx + 0xc));
            let kind = e.mem.u32(object + 0xc);
            e.mem.u32(dispatcher + 0x110 + 4 * kind) & 0x40000 != 0
        };
        if !flagged(e, world_object) {
            break;
        }
        let key = e.mem.u32(first_entry + 8);
        let first_body = e.vcall(bodies, 0x14, &args![key, frame + 0x260]).u32();
        if !flagged(e, first_body) {
            break;
        }
        let key = e.mem.u32(second_entry + 8);
        let second_body = e.vcall(bodies, 0x14, &args![key, frame + 0x660]).u32();
        if !flagged(e, second_body) {
            break;
        }
        let first_contact = e.mem.u32(first_record);
        let second_contact = e.mem.u32(second_record);
        let shapes = frame + 0x30;
        let contacts = frame + 0x44;
        e.mem.set_u32(shapes, first_body);
        e.mem.set_u32(shapes + 4, second_body);
        e.mem.set_u32(contacts, first_contact);
        e.mem.set_u32(contacts + 4, second_contact);
        let ctx0 = e.mem.u32(ctx);
        let argument = e.mem.u32(ctx0 + 8);
        e.call(
            CALC_MULTI_PENETRATION_DEPTH,
            &args![argument, world_object, shapes, 2u32, ctx + 0x20, contacts],
        );
        queue[j] = queue[queued - 1];
        queued -= 2;
        queue[i] = queue[queued];
        profile_record(e, LABEL_END);
    }
    if queued != 0 {
        let index = usize::from(queue[0]);
        if handles[index] != 0xffff {
            let pool = e.mem.u32(state + 4);
            let callbacks = e.mem.u32(ctx + 0x10);
            e.vcall(callbacks, 0x14, &args![u32::from(handles[index]), pool]);
            handles[index] = 0xffff;
            let callbacks = e.mem.u32(ctx + 0x10);
            e.vcall(callbacks, 0x10, &args![1u32]);
        }
    }
    let dispatcher = e.mem.u32(e.mem.u32(ctx + 0xc));
    let mut end = e.mem.u32(list);
    let bytes = end.wrapping_sub(list).wrapping_sub(0x408) as i32;
    let mut index = bytes / 12 - 1;
    while index >= 0 {
        let handle = handles[index as usize];
        end -= 12;
        if handle != 0xffff {
            let entry = e.mem.u32(end + 4);
            let word = e.mem.u32(end + 8);
            let function = dispatcher_function(e, entry, dispatcher, 0x16c0);
            e.call(function, &args![entry, word, u32::from(handle)]);
            let contact = e.mem.u32(end);
            e.mem.set_u32(contact + 0x20, u32::from(handle));
        } else {
            let callbacks = e.mem.u32(ctx + 0x10);
            e.vcall(callbacks, 0x10, &args![0xffff_ffffu32]);
            let entry = e.mem.u32(end + 4);
            let word = e.mem.u32(end + 8);
            let function = dispatcher_function(e, entry, dispatcher, 0x16bc);
            e.call(function, &args![entry, word, 0xffffu32]);
            let top = e.mem.u32(state).wrapping_sub(0x30);
            e.mem.set_u32(state, top);
            let contact = e.mem.u32(end);
            for word in 0..9 {
                let value = e.mem.u32(top + 4 * word);
                e.mem.set_u32(contact + 4 * word, value);
            }
        }
        index -= 1;
    }
}
const CALC_MULTI_PENETRATION_DEPTH: u32 = 0x00df_aba0;
const INITIAL_DOT: u32 = 0x0101_62c0;
const LABEL_CONFLICTS: u32 = 0x010d_509c;
const LABEL_END: u32 = 0x010c_41f8;
const WELD_ADDEND: u32 = 0x0101_2060;
fn contact_relation(e: &Engine, this: u32, other: u32, a: f32, sum: f32, limit: u32) -> u32 {
    let load = |base: u32, lane: u32| e.mem.f32(base + 4 * lane);
    let difference: [f32; 3] = std::array::from_fn(|i| {
        load(this, u32::try_from(i).expect("index fits in a game word"))
            - load(other, u32::try_from(i).expect("index fits in a game word"))
    });
    let other_normal: [f32; 3] = std::array::from_fn(|i| {
        load(
            other,
            4 + u32::try_from(i).expect("index fits in a game word"),
        )
    });
    let this_normal: [f32; 3] = std::array::from_fn(|i| {
        load(
            this,
            4 + u32::try_from(i).expect("index fits in a game word"),
        )
    });

    let sum3 = |p: [f32; 3]| p[2] + (p[1] + p[0]);
    let along_other = sum3(std::array::from_fn(|i| other_normal[i] * difference[i]));
    let along_this = sum3(std::array::from_fn(|i| this_normal[i] * difference[i]));
    let normals = sum3(std::array::from_fn(|i| this_normal[i] * other_normal[i]));
    let one = e.mem.f64(ONE);
    let scaled = (f64::from(normals) - one) * f64::from(a);
    let behind = crate::native::to_float(-f64::from(along_this) + scaled);
    let ahead = crate::native::to_float(scaled + f64::from(along_other));

    if sum < behind {
        return 0;
    }
    let word = e.mem.u32(this + 0x20);
    if f64::from(normals) > e.mem.f64(PARALLEL_DOT) && word == 0xffff {
        return 0;
    }
    let distance_this = f64::from(e.mem.f32(this + 0x1c));
    let distance_other = f64::from(e.mem.f32(other + 0x1c));
    if word == 0xffff
        && f64::from(normals) < e.mem.f64(LOW_DOT)
        && f64::from(behind) + f64::from(ahead) < e.mem.f64(SMALL_DEPTH)
    {
        let bound = crate::native::to_float(-f64::from(sum) * 2.0);
        if distance_other + distance_this < f64::from(bound) {
            return 2;
        }
    }
    let tolerance = if word == 0xffff {
        0.0f32
    } else {
        crate::native::to_float(f64::from(e.mem.f32(limit)) * e.mem.f64(TOLERANCE_SCALE))
    };

    let remaining = (distance_this - f64::from(tolerance)).partial_cmp(&distance_other);
    u32::from(matches!(remaining, Some(Ordering::Less) | None))
}
fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}
fn list_record(list: u32, index: u32) -> u32 {
    list + 0x408 + 12 * index
}
fn normal_dot(e: &Engine, first: u32, second: u32) -> f32 {
    let product: [f32; 3] = std::array::from_fn(|i| {
        e.mem
            .f32(second + 0x10 + 4 * u32::try_from(i).expect("index fits in a game word"))
            * e.mem
                .f32(first + 0x10 + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    product[2] + (product[1] + product[0])
}
const LOW_DOT: u32 = 0x0102_17d8;
const ONE: u32 = 0x0101_2070;
const PARALLEL_DOT: u32 = 0x010c_c5d0;
const SMALL_DEPTH: u32 = 0x0101_ffa0;
const TOLERANCE_SCALE: u32 = 0x0103_c7c8;
// Typed from 00da3930
pub fn hk_agent1n_machine_weld(e: &mut Engine, context: Ptr, objects: Ptr, state: Ptr) {
    let (ctx, bodies, state) = (context.addr(), objects.addr(), state.addr());
    // The exe keeps its scratch buffers (the bodies at +0x260 and +0x660, the body record at
    // +0x30 and the contact pair at +0x44) in one frame.
    e.with_stack(0x860, |e, frame| weld(e, frame.addr(), ctx, bodies, state));
}
