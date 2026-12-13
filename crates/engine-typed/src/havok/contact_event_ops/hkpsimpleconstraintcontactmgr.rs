use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DO_SIMPLE_COLLISION_RESPONSE: u32 = 0x00d0_c480;
const ENTITY_MASS: u32 = 0x00ca_c860;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const MINUS_ONE_FIFTH: u32 = 0x010c_c8d8;
const ONE_OVER_128: u32 = 0x010c_c8d0;
const TINY: u32 = 0x0109_cc78;
fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}
fn contact_point_properties(e: &Engine, this: u32, id: u32) -> u32 {
    let slot = e.mem.u32(this + 0x20).wrapping_add(id);
    let index = e.mem.u8(slot);
    if index == 0xff {
        return 0;
    }
    let atom = e.mem.u32(this + 0x3c);
    let stride = u32::from(e.mem.u8(atom + 10));
    let scaled = stride.wrapping_mul(u32::from(index));
    let header = u32::from(e.mem.u16(atom + 6)) << 5;
    header
        .wrapping_add(0x30)
        .wrapping_add(scaled)
        .wrapping_add(atom)
}
// Typed from 00cfce30
pub fn hkp_simple_constraint_contact_mgr_confirm_toi(
    e: &mut Engine,
    _this: Ptr,
    toi_event: Ptr,
    value: f32,
    word_3: u32,
) {
    let toi = toi_event.addr();
    let flags = e.mem.u8(toi + 0x27);
    let body_a = e.mem.u32(toi + 0xc);
    let world = e.mem.u32(body_a + 8);
    if flags & 8 != 0 {
        return;
    }
    let type_a = e.mem.u8(body_a + 0xe8);
    let body_b = e.mem.u32(toi + 0x10);
    if type_a == 5 || type_a == 4 {
        let type_b = e.mem.u8(body_b + 0xe8);
        if type_b == 5 || type_b == 4 {
            return;
        }
    }
    e.call(
        DO_SIMPLE_COLLISION_RESPONSE,
        &args![world, toi_event, x87_quiet(value), word_3],
    );
}

// Typed from 00cfcf80
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_simple_constraint_contact_mgr_add_contact_point_impl(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    info: Ptr,
    holder: Ptr,
    extra: u32,
    contact: Ptr,
) -> u16 {
    let (mgr, info, holder, contact) = (this.addr(), info.addr(), holder.addr(), contact.addr());
    let atom = e.mem.u32(mgr + 0x3c);
    let count = i32::from(e.mem.u16(atom + 4));
    let reserved = i32::from(e.mem.u16(mgr + 0x10));
    let capacity = i32::from(e.mem.u16(atom + 0xc));
    if reserved.wrapping_add(count) > capacity.wrapping_sub(2) {
        return 0xffff;
    }
    let owner = e.mem.u32(holder + 4);
    if count == 0 {
        e.vcall(owner, 0xc, &args![mgr + 0x44]);
    }
    // The exe aligns ESP, then `SUB ESP,0x74` and three pushes: a 0x80-byte frame with the
    // properties pointer at +0xc and the point pointer at +0x18 (00cfcfc5, 00cfcfca), the
    // velocities at +0x20 and +0x30 (00cfd013, 00cfd026) and the added-point event at +0x4c
    // (00cfd09e, 00cfd0aa).
    with_aligned_frame(e, 0x80, |e, frame| {
        let (point_out, properties_out) = (frame + 0x18, frame + 0xc);
        let id_word = typed_call!(FAMILY,0x00d9_2df0, crate::havok::service_ops::hkpsimplecontactconstraintdata::hkp_simple_contact_constraint_data_allocate_contact_point(e, Ptr::new(mgr + 0x14), Ptr::new(owner), Ptr::new(point_out), Ptr::new(properties_out)));
        let id = id_word as u32 & 0xffff;
        let point = e.mem.u32(point_out);
        let lanes = e.mem.bytes(contact, 0x20);
        e.mem.write(point, &lanes);
        let properties = e.mem.u32(properties_out);
        let body_a = typed_call!(FAMILY,0x00cf_d800, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_set_contact_point_properties(e, this, first, second, 10000i32, Ptr::new(properties)));
        let body_b = e.mem.u32(mgr + 0x5c) ^ e.mem.u32(mgr + 0x58) ^ body_a;
        let velocity_a = frame + 0x20;
        let velocity_b = frame + 0x30;
        typed_call!(FAMILY,0x00ca_0c40, crate::havok::contact_ops::support_21_adds_the_cross_product_to_the_base::adds_the_cross_product_to_the_base(e, Ptr::new(body_a), Ptr::new(contact), Ptr::new(velocity_a)));
        typed_call!(FAMILY,0x00ca_0c40, crate::havok::contact_ops::support_21_adds_the_cross_product_to_the_base::adds_the_cross_product_to_the_base(e, Ptr::new(body_b), Ptr::new(contact), Ptr::new(velocity_b)));
        e.mem.set_u32(properties, 0);
        let normal = [0u32, 1, 2].map(|lane| e.mem.f32(contact + 0x10 + 4 * lane));
        let difference = [0u32, 1, 2]
            .map(|lane| e.mem.f32(velocity_a + 4 * lane) - e.mem.f32(velocity_b + 4 * lane));
        e.mem.set_u32(properties + 8, 0);
        let squares = [0, 1, 2].map(|lane| difference[lane] * normal[lane]);
        let dot = squares[2] + (squares[1] + squares[0]);
        let event = frame + 0x4c;
        typed_call!(FAMILY,0x00cf_cba0, crate::havok::query_ops::support_91_record_is_filled_from_the_stack_words::record_is_filled_from_the_stack_words(e, Ptr::new(event), u16::try_from(id).unwrap(), Ptr::new(mgr), info, holder, first, second, contact, extra, properties, x87_quiet(dot)));
        let world = e.mem.u32(mgr + 0xc);
        typed_call!(
            FAMILY,
            0x00d0_1850,
            crate::havok::callbacks::fire_contact_point_added(e, Ptr::new(world), event)
        );
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_added_internal(
                    e,
                    Ptr::new(body_a),
                    event
                )
            );
        }
        if e.mem.u16(body_b + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_added_internal(
                    e,
                    Ptr::new(body_b),
                    event
                )
            );
        }
        let status = e.mem.u32(event + 0x20);
        let delay = e.mem.u16(event + 0x32);
        if status == 1 {
            e.vcall(mgr, 0x14, &args![id, owner]);
            return 0xffff;
        }
        e.mem.set_u16(mgr + 0x12, delay);
        let mut answered = false;
        if e.mem.u8(info + 0x6d) != 0 {
            let strength = e.mem.u8(properties + 0xd);
            let level = store_float(rounded(f64::from(strength) * e.global::<f64>(ONE_OVER_128)));
            let zero = x87_load32(e.global::<u32>(FLOAT_ZERO));
            if x87_load32(level) == zero
                && e.mem.u16(body_a + 0x204) == 0
                && e.mem.u16(body_b + 0x204) == 0
            {
                let mass_b = store_float(e.call(ENTITY_MASS, &args![body_b]).f64());
                let mass_a = e.call(ENTITY_MASS, &args![body_a]).f64();
                let sum = store_float(rounded(mass_a + x87_m32(mass_b)));
                let tiny: f64 = e.global(TINY);
                let inverse = store_float(rounded(1.0 / rounded(x87_load32(sum) + tiny)));
                let scale: f64 = e.global(MINUS_ONE_FIFTH);
                let impulse = store_float(rounded(
                    rounded(x87_load32(inverse) * scale) * x87_m32(dot.to_bits()),
                ));
                e.mem.set_u32(properties, impulse);
                e.mem.set_u32(properties + 4, 0);
                let fourth = x87_quiet_bits(e.mem.u32(contact + 0x1c));
                e.mem.set_u32(properties + 0x10, fourth);
                answered = true;
            }
        }
        if !answered {
            let removal_owner = e.mem.u32(mgr + 0x38);
            e.vcall(owner, 0x14, &args![removal_owner, 1u32]);
        }
        u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]])
    })
}

// Typed from 00cfd320
pub fn hkp_simple_constraint_contact_mgr_remove_contact_point_impl(
    e: &mut Engine,
    this: Ptr,
    id: u16,
    owner: Ptr,
) {
    let mgr = this.addr();
    // `NV_HKMEM_CHECK` (diagnostic only): who freed which id, for `check_contact_id`.
    engine_core::hkmem_check::note_contact_removed(e, mgr, u32::from(id));
    let properties = contact_point_properties(e, mgr, u32::from(id));
    let body_b = e.mem.u32(mgr + 0x5c);
    let body_a = e.mem.u32(mgr + 0x58);
    // The exe's frame (`SUB ESP,0x1c`, four pushes): 0x2c bytes, the removed-point event at
    // +0x10 (00cfd36a..00cfd388).
    e.with_stack(0x2c, |e, frame| {
        let event = frame.addr() + 0x10;
        e.mem.set_u16(event, id);
        e.mem.set_u32(event + 4, properties);
        e.mem.set_u32(event + 8, body_a);
        e.mem.set_u32(event + 0xc, body_b);
        e.mem.set_u32(event + 0x14, mgr);
        e.mem.set_u32(event + 0x18, owner.addr());
        let world = e.mem.u32(mgr + 0xc);
        typed_call!(
            FAMILY,
            0x00d0_1900,
            crate::havok::callbacks::fire_contact_point_removed(
                e,
                Ptr::new(world),
                Ptr::new(event)
            )
        );
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_removed_internal(
                    e,
                    Ptr::new(body_a),
                    event
                )
            );
        }
        if e.mem.u16(body_b + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_removed_internal(
                    e,
                    Ptr::new(body_b),
                    event
                )
            );
        }
    });
    let remaining = typed_call!(FAMILY,0x00cf_d200, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_data_free_contact_point(e, Ptr::<()>::new(mgr + 0x14), owner, id));
    if remaining == 0 {
        e.vcall(owner.addr(), 0x10, &args![mgr + 0x44]);
    }
}

// Typed from 00cfd470
pub fn hkp_simple_constraint_contact_mgr_process_contact_impl(
    e: &mut Engine,
    this: Ptr,
    collidable_a: Ptr,
    collidable_b: Ptr,
    _unused_3: u32,
    result: Ptr,
) {
    let base = this.addr();
    let counter = e.mem.u16(base + 0x12);
    let new_counter = if counter == 0 {
        let a = collidable_a.addr();
        let b = collidable_b.addr();
        let body_a = a.wrapping_add(e.mem.i8(a + 0x10) as u32);
        let body_b = b.wrapping_add(e.mem.i8(b + 0x10) as u32);
        let count_a = e.mem.u16(body_a + 0xaa);
        let count_b = e.mem.u16(body_b + 0xaa);
        let smaller = if count_a < count_b { count_a } else { count_b };
        let end = e.mem.u32(result.addr());
        e.with_stack(0x414, |e, event| {
            let at = event.addr();
            e.mem.set_u32(at, a);
            e.mem.set_u32(at + 4, b);
            e.mem.set_u32(at + 0xc, result.addr());
            e.mem.set_u32(at + 0x410, base);
            let mut cursor = result.addr() + 0x10;
            let mut out = at + 0x10;
            while cursor < end {
                let id = e.mem.u32(cursor + 0x20);
                let properties = contact_point_properties(e, base, id);
                e.mem.set_u32(out, properties);
                cursor = cursor.wrapping_add(0x30);
                out += 4;
            }
            let world = e.mem.u32(base + 0xc);
            typed_call!(
                FAMILY,
                0x00d0_19b0,
                crate::havok::callbacks::fire_contact_process(e, Ptr::new(world), event)
            );
            if e.mem.u16(body_a + 0x204) != 0 {
                typed_call!(
                    FAMILY,
                    0x00d0_0270,
                    crate::havok::scene_ops::hkpentitycallbackutil::contact_process_internal(
                        e,
                        Ptr::new(body_a),
                        event.addr()
                    )
                );
            }
            if e.mem.u16(body_b + 0x204) != 0 {
                typed_call!(
                    FAMILY,
                    0x00d0_0270,
                    crate::havok::scene_ops::hkpentitycallbackutil::contact_process_internal(
                        e,
                        Ptr::new(body_b),
                        event.addr()
                    )
                );
            }
        });
        let target = e.mem.u32(result.addr() + 4);
        let owner = e.mem.u32(base + 0x38);
        e.vcall(target, 0x14, &args![owner, 8u32]);
        smaller
    } else {
        counter.wrapping_sub(1)
    };
    e.mem.set_u16(base + 0x12, new_counter);
    let end = e.mem.u32(result.addr());
    let mut cursor = result.addr() + 0x10;
    while cursor < end {
        let id = e.mem.u32(cursor + 0x20);
        // `NV_HKMEM_CHECK` (diagnostic only, reads memory): the id must name a point in use.
        engine_core::hkmem_check::check_contact_id(e, base, id, cursor);
        let table = e.mem.u32(base + 0x20);
        let slot = u32::from(e.mem.u8(id.wrapping_add(table)));
        let atom = e.mem.u32(base + 0x3c);
        let target = (slot << 5).wrapping_add(atom).wrapping_add(0x30);
        for offset in (0..0x20).step_by(4) {
            let word = e.mem.u32(cursor + offset);
            e.mem.set_u32(target + offset, word);
        }
        cursor = cursor.wrapping_add(0x30);
    }
}

// Typed from 00cfd9f0
pub fn hkp_dynamics_cp_id_mgr_get_all_used_ids(e: &mut Engine, this: Ptr, out: Ptr) {
    let base = this.addr();
    let array = out.addr();
    let mut index: i32 = 0;
    if e.mem.i32(base + 4) <= 0 {
        return;
    }
    loop {
        let table = e.mem.u32(base);
        if e.mem.u8(table.wrapping_add(index as u32)) != 0xff {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
            if e.mem.u32(array + 4) == capacity {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(e, Ptr::new(allocator), out, 2u32 as i32)
                );
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem.set_u16(
                data.wrapping_add(size.wrapping_mul(2)),
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
            e.mem.set_u32(array + 4, size.wrapping_add(1));
        }
        index += 1;
        if index >= e.mem.i32(base + 4) {
            break;
        }
    }
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
