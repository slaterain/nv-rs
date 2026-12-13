use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn swap_bytes(e: &mut Engine, base: u32, first: i32, second: i32) {
    let first = first as u32;
    let second = second as u32;
    let held = e.mem.u8(base.wrapping_add(first));
    let other = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), other);
    e.mem.set_u8(base.wrapping_add(second), held);
}
// Typed from 00e06070
pub fn hkp_save_contact_points_endian_util_swap_endian_type_in_entry(
    e: &mut Engine,
    context: Ptr,
    entry: Ptr,
    track: Ptr,
    larger_layout: u8,
    size: Ptr,
    swapped_track: Ptr,
) {
    let entry = entry.addr();
    e.mem.set_u8(swapped_track.addr(), 0);
    let payload = match e.mem.u8(entry) {
        0 | 1 => {
            e.mem.set_u32(size.addr(), 0x10);
            return;
        }
        2 | 3 | 10 | 11 => {
            if larger_layout == 0 {
                e.call(0x00e0_5eb0, &args![entry]);
                entry.wrapping_add(0x10)
            } else {
                entry.wrapping_add(0x20)
            }
        }
        4..=6 | 12..=14 => {
            if larger_layout != 0 {
                e.call(0x00e0_5e20, &args![entry]);
                entry.wrapping_add(0x30)
            } else {
                e.call(0x00e0_5e50, &args![entry]);
                entry.wrapping_add(0x20)
            }
        }
        _ => return,
    };
    let agent = u32::from(e.mem.u8(entry + 1)).wrapping_mul(0x50);
    let agent = e.mem.u32(
        e.mem
            .u32(context.addr())
            .wrapping_add(agent)
            .wrapping_add(0x16dc),
    );
    let kind = typed_call!(
        FAMILY,
        0x00dc_d4d0,
        crate::havok::scalar::hkp_save_contact_points_util_get_serialized_agent_type(e, agent)
    );
    e.mem.set_u32(size.addr(), u32::from(e.mem.u8(entry + 3)));
    match kind.wrapping_sub(1) {
        0 => {
            e.call(0x00e0_5ef0, &args![payload]);
        }
        1 => {
            e.call(0x00e0_5f60, &args![payload]);
        }
        2 | 3 => {
            e.call(0x00e0_5fe0, &args![payload]);
            e.call(0x00e0_6010, &args![payload.wrapping_add(0xc)]);
        }
        4 => {
            if e.mem.u8(payload + 0xb) & 0x20 != 0 {
                e.call(0x00e0_5fe0, &args![payload]);
                e.call(0x00e0_6010, &args![payload.wrapping_add(0xc)]);
            } else {
                typed_call!(FAMILY,0x00e0_61c0, crate::havok::scene_ops::hkpsavecontactpointsendianutil::hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track(e, context, track));
                e.mem.set_u8(swapped_track.addr(), 1);
            }
        }
        5..=8 => {
            typed_call!(FAMILY,0x00e0_61c0, crate::havok::scene_ops::hkpsavecontactpointsendianutil::hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track(e, context, track));
            e.mem.set_u8(swapped_track.addr(), 1);
        }
        _ => {}
    }
}

// Typed from 00e061c0
pub fn hkp_save_contact_points_endian_util_swap_endian_type_in_1n_track(
    e: &mut Engine,
    context: Ptr,
    track: Ptr,
) {
    let track = track.addr();
    let (mut cursor, mut block): (i32, u32) = if e.mem.u32(track + 0x10) != 0 {
        (0, e.mem.u32(e.mem.u32(track + 0xc)))
    } else {
        (-1, 0)
    };
    if e.mem.i32(track + 4) <= 0 {
        return;
    }
    // The exe's frame (`SUB ESP,0x18`, four pushes) taken with the arguments: the entry size
    // at +0x1c (00e0626b) and the second out word in the `track` argument's own slot, +0x30
    // past the return address at +0x28 (00e06262).
    e.with_stack(0x34, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x2c, context.addr());
        e.mem.set_u32(frame + 0x30, track);
        let (size_at, second_at) = (frame + 0x1c, frame + 0x30);
        let mut item_index: i32 = 0;
        loop {
            let item = e.mem.u32(
                e.mem
                    .u32(track)
                    .wrapping_add((item_index as u32).wrapping_mul(4)),
            );
            let end = e.mem.u32(item).wrapping_add(item).wrapping_add(0x10);
            let mut entry = item.wrapping_add(0x10);
            if entry < end {
                // 00e0620f: from the block cursor, not the item index.
                let mut next = cursor.wrapping_add(1);
                loop {
                    e.mem.set_u32(size_at, 0);
                    if block != 0 {
                        let offset = entry.wrapping_sub(item).wrapping_sub(0x10) as i32;
                        if e.mem.i32(block + 0x18) != item_index || e.mem.i32(block + 0x1c) < offset
                        {
                            if next < e.mem.i32(track + 0x10) {
                                let list = e.mem.u32(track + 0xc);
                                block = e.mem.u32(
                                    list.wrapping_add((cursor as u32).wrapping_mul(4))
                                        .wrapping_add(4),
                                );
                                cursor += 1;
                                next += 1;
                            } else {
                                block = 0;
                            }
                        }
                    }
                    typed_call!(FAMILY,0x00e0_6070, crate::havok::scene_ops::hkpsavecontactpointsendianutil::hkp_save_contact_points_endian_util_swap_endian_type_in_entry(e, context, Ptr::new(entry), Ptr::new(block), 0u8, Ptr::new(size_at), Ptr::new(second_at)));
                    entry = entry.wrapping_add(e.mem.u32(size_at));
                    if entry >= end {
                        break;
                    }
                }
            }
            item_index = item_index.wrapping_add(1);
            if item_index >= e.mem.i32(track + 4) {
                break;
            }
        }
    });
}

// Typed from 00e062a0
pub fn hkp_save_contact_points_endian_util_swap_endian_type_in_collision_entry(
    e: &mut Engine,
    context: Ptr,
    entry: Ptr,
) {
    let entry = entry.addr();
    // The exe's frame (`PUSH ECX`, two pushes) taken with the arguments: the first out word in
    // the pushed slot at +0x8 (00e062ac) and the second in the `entry` argument's own slot,
    // +0x14 past the return address at +0xc (00e062a7).
    e.with_stack(0x18, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x10, context.addr());
        e.mem.set_u32(frame + 0x14, entry);
        // 00e062b1: the flag byte 1 is built in the first out word.
        e.mem.set_u8(frame + 8, 1);
        typed_call!(FAMILY,0x00e0_6070, crate::havok::scene_ops::hkpsavecontactpointsendianutil::hkp_save_contact_points_endian_util_swap_endian_type_in_entry(e, context, Ptr::new(entry.wrapping_add(0x74)), Ptr::new(entry.wrapping_add(0x114)), 1u8, Ptr::new(frame + 8), Ptr::new(frame + 0x14)));
    });
    let stride = u32::from(e.mem.u8(entry + 0x2a));
    assert!(
        stride != 0,
        "00e062a0: the stride at +0x2a is zero (divide error)"
    );
    let mut remaining = e.mem.i32(entry + 0x54) / stride as i32;
    e.mem.set_u32(entry + 0x12c, 0x103);
    if remaining <= 0 {
        return;
    }
    let mut offset: u32 = 0;
    loop {
        let record = e.mem.u32(entry + 0x50).wrapping_add(offset);
        for dword in [0x10, 0, 4, 8] {
            swap_bytes(e, record, dword, dword + 3);
            swap_bytes(e, record, dword + 1, dword + 2);
        }
        if e.mem.u8(entry + 0x28) != 0 {
            let mut index: i32 = 0;
            let mut at = record.wrapping_add(0x17);
            loop {
                swap_bytes(e, at, -3, 0);
                swap_bytes(e, at, -2, -1);
                index += 1;
                at = at.wrapping_add(4);
                if index >= i32::from(e.mem.u8(entry + 0x28)) * 2 {
                    break;
                }
            }
        }
        offset = offset.wrapping_add(stride);
        remaining -= 1;
        if remaining == 0 {
            break;
        }
    }
}
