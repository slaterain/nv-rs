use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const OWNER_COUNTER_FIRST: u32 = 0xc;
const OWNER_COUNTER_SECOND: u32 = 0x10;
const OWNER_COUNTER_THIRD: u32 = 0x14;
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
const CI_SQRT: u32 = 0x00ec_6040;
const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;
const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
// Typed from 00cfcc60
pub fn hkp_simple_constraint_contact_mgr_get_constraint_instance(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    Ptr::new(this.addr() + 0x44)
}

// Typed from 00cfcc70
pub fn hkp_simple_constraint_contact_mgr_reserve_contact_points_impl(
    e: &mut Engine,
    this: Ptr,
    count: u32,
) -> u32 {
    let base = this.addr();
    let atom = e.mem.u32(base + 0x3c);
    let used = u32::from(e.mem.u16(atom + 4)).wrapping_add(count);
    let reserved = u32::from(e.mem.u16(base + 0x10));
    let total = reserved.wrapping_add(used);
    let limit = u32::from(e.mem.u16(atom + 0xc)).wrapping_sub(2);
    if (total as i32) > (limit as i32) {
        return 1;
    }
    let sum = e.mem.u8(base + 0x10).wrapping_add(count.to_le_bytes()[0]);
    e.mem.set_u16(base + 0x10, u16::from(sum));
    0
}

// Typed from 00cfccb0
pub fn hkp_simple_constraint_contact_mgr_toi_collision_response_begin_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
) {
    e.vcall(
        this.addr() + 0x14,
        0x40,
        &args![word_1, word_2, word_3, word_4, word_5],
    );
}

// Typed from 00cfccc0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_simple_constraint_contact_mgr_toi_collision_response_end_callback(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    value: f32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
) {
    e.vcall(
        this.addr() + 0x14,
        0x44,
        &args![word_1, x87_quiet(value), word_3, word_4, word_5, word_6],
    );
}

// Typed from 00cfccf0
pub fn hkp_simple_constraint_contact_mgr_remove_toi_impl(
    e: &mut Engine,
    this: Ptr,
    word_2: u32,
    word_3: u32,
) {
    let base = this.addr();
    let body_a = e.mem.u32(base + 0x58);
    let body_b = e.mem.u32(base + 0x5c);
    e.with_stack(0x1c, |e, event| {
        let at = event.addr();
        e.mem.set_u16(at, 0xffff);
        e.mem.set_u32(at + 4, word_3);
        e.mem.set_u32(at + 8, body_a);
        e.mem.set_u32(at + 0xc, body_b);
        e.mem.set_u32(at + 0x14, base);
        e.mem.set_u32(at + 0x18, word_2);
        let world = e.mem.u32(base + 0xc);
        typed_call!(
            FAMILY,
            0x00d0_1900,
            crate::havok::callbacks::fire_contact_point_removed(e, Ptr::new(world), event)
        );
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_01c0,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_removed_internal(
                    e,
                    Ptr::new(body_a),
                    event.addr()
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
                    event.addr()
                )
            );
        }
    });
}

// Typed from 00cfcd70
pub fn hkp_simple_constraint_contact_mgr_fire_callbacks_for_earliest_toi(
    e: &mut Engine,
    this: Ptr,
    toi_event: Ptr,
    word_2: u32,
) {
    let toi = toi_event.addr();
    let body_a = e.mem.u32(toi + 0xc);
    let body_b = e.mem.u32(toi + 0x10);
    e.with_stack(0x34, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at + 0xc, this.addr());
        e.mem.set_u32(at + 8, body_b);
        e.mem.set_u32(at + 0x14, toi + 0x50);
        e.mem.set_u32(at + 0x18, toi + 0x18);
        e.mem.set_u32(at + 0x20, toi + 4);
        e.mem.set_u32(at + 0x24, word_2);
        e.mem.set_u32(at, 2);
        e.mem.set_u32(at + 4, body_a);
        e.mem.set_u32(at + 0x10, 0);
        e.mem.set_u8(at + 0x1c, 0);
        e.mem.set_u8(at + 0x1d, 0);
        e.mem.set_u8(at + 0x1e, 0);
        e.mem.set_u32(at + 0x28, toi + 0x2c);
        e.mem.set_u32(at + 0x2c, 0);
        e.mem.set_u32(at + 0x30, 0);
        let world = e.mem.u32(body_a + 8);
        typed_call!(
            FAMILY,
            0x00d0_0ca0,
            crate::havok::callbacks::fire_contact_point_callback(e, Ptr::new(world), event.addr())
        );
        let body_a = e.mem.u32(toi + 0xc);
        e.mem.set_u32(at, 0);
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00cf_ff00,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(
                    e,
                    Ptr::new(body_a),
                    event.addr()
                )
            );
        }
        let body_b = e.mem.u32(toi + 0x10);
        e.mem.set_u32(at, 1);
        if e.mem.u16(body_b + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00cf_ff00,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_callback_internal(
                    e,
                    Ptr::new(body_b),
                    event.addr()
                )
            );
        }
    });
}

// Typed from 00cfce80
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_simple_constraint_contact_mgr_add_toi_impl(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    float_5: f32,
    word_6: u32,
    word_7: u32,
    float_pointer: Ptr,
    word_9: u32,
) -> u32 {
    let base = this.addr();
    let body_a = typed_call!(FAMILY,0x00cf_d800, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_set_contact_point_properties(e, this, word_1, word_2, 7u32 as i32, Ptr::new(word_9)));
    let body_b = e.mem.u32(base + 0x5c) ^ e.mem.u32(base + 0x58) ^ body_a;
    e.with_stack(0x34, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, word_1);
        e.mem.set_u32(at + 4, word_2);
        e.mem.set_u32(at + 8, 0);
        e.mem.set_u32(at + 0x10, word_6);
        e.mem.set_u32(at + 0x14, word_7);
        let float_bits = x87_quiet_bits(e.mem.u32(float_pointer.addr()));
        e.mem.set_u32(at + 0x1c, float_bits);
        e.mem.set_u32(at + 0x28, word_3);
        e.mem.set_u32(at + 0x30, x87_quiet(float_5).to_bits());
        e.mem.set_u32(at + 0x20, 0);
        let world = e.mem.u32(base + 0xc);
        e.mem.set_u32(at + 0x18, word_9);
        e.mem.set_u32(at + 0x24, base);
        e.mem.set_u32(at + 0x2c, word_4);
        typed_call!(
            FAMILY,
            0x00d0_1850,
            crate::havok::callbacks::fire_contact_point_added(e, Ptr::new(world), event.addr())
        );
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                crate::havok::scene_ops::hkpentitycallbackutil::contact_point_added_internal(
                    e,
                    Ptr::new(body_a),
                    event.addr()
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
                    event.addr()
                )
            );
        }
        let result = e.mem.u32(at + 0x20);
        if result == 1 {
            let target = e.mem.u32(word_4 + 4);
            e.vcall(base, 0x20, &args![target, word_9]);
            e.mem.u32(at + 0x20)
        } else {
            let back = x87_quiet_bits(e.mem.u32(at + 0x1c));
            e.mem.set_u32(float_pointer.addr(), back);
            result
        }
    })
}

// Typed from 00cfd200
pub fn hkp_simple_contact_constraint_data_free_contact_point(
    e: &mut Engine,
    this: Ptr,
    owner: Ptr,
    id: u16,
) -> i32 {
    let (data, owner) = (this.addr(), owner.addr());
    let table = e.mem.u32(data + 0xc);
    let index = u32::from(e.mem.u8(table.wrapping_add(u32::from(id))));
    let atom = e.mem.u32(data + 0x28);
    e.mem.set_u8(table.wrapping_add(u32::from(id)), 0xff);
    let old_atom = e.mem.u32(data + 0x28);
    let count = u32::from(e.mem.u16(atom + 4));
    let (mut second, mut third) = (0u32, 0u32);
    let mut size = 0u32;
    if count == 2 {
        size = count + 0x1e;
        second = 1;
        third = 1;
    }
    second += 1;
    if count & 1 != 0 {
        size += 0x30;
    } else {
        size += 0x40;
    }
    third += 1;
    typed_call!(FAMILY,0x00cf_d950, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_atom_util_remove_at_and_copy(e, Ptr::new(atom), index as i32));
    let stride = u32::from(e.mem.u8(atom + 0xa));
    let slot = stride
        .wrapping_mul(i32::from(i16::from_le_bytes(
            (index).to_le_bytes()[..2].try_into().unwrap(),
        )) as u32)
        .wrapping_add(atom)
        .wrapping_add(u32::from(e.mem.u16(atom + 6)) << 5)
        .wrapping_add(0x3f);
    let flags = e.mem.u8(slot);
    e.mem.set_u8(slot, flags & 0xfd);
    // The exe's frame (`SUB ESP,0x18`, four pushes) is 0x28 bytes; it keeps the flag byte in
    // its own `id` argument slot, +0x30 past the return address at +0x28 (00cfd287), so the frame
    // reaches over the arguments as the caller pushed them.
    let new_atom = e.with_stack(0x34, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x2c, owner);
        e.mem.set_u32(frame + 0x30, u32::from(id));
        let flag_byte = frame + 0x30;
        e.mem.set_u8(flag_byte, 0);
        let current = e.mem.u32(data + 0x28);
        let new_atom = typed_call!(FAMILY,0x00d9_2740, crate::havok::link_ops::hkpconstraintatomutil::hkp_simple_contact_constraint_atom_util_optimize_capacity(e, Ptr::new(current), 1u32 as i32, Ptr::new(flag_byte))).addr();
        e.mem.set_u32(data + 0x28, new_atom);
        typed_call!(FAMILY,0x00cf_d7d0, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::ids_above_the_threshold_are_decremented(e, Ptr::<()>::new(data + 0xc), index as i32));
        let constraint = e.mem.u32(data + 0x24);
        let block = e.mem.u32(constraint + 0x30);
        if block != 0 {
            let first_counter = e.mem.u32(owner + OWNER_COUNTER_FIRST).wrapping_sub(size);
            e.mem.set_u32(owner + OWNER_COUNTER_FIRST, first_counter);
            let second_counter = e.mem.u32(owner + OWNER_COUNTER_SECOND).wrapping_sub(second);
            e.mem.set_u32(owner + OWNER_COUNTER_SECOND, second_counter);
            let third_counter = e.mem.u32(owner + OWNER_COUNTER_THIRD).wrapping_sub(third);
            e.mem.set_u32(owner + OWNER_COUNTER_THIRD, third_counter);
            let block = e.mem.u32(constraint + 0x30);
            for (offset, share) in [(0x16u32, second), (0x18, third), (0x14, size)] {
                let value = e.mem.u16(block + offset).wrapping_sub(u16::from_le_bytes([share.to_le_bytes()[0],share.to_le_bytes()[1]]));
                e.mem.set_u16(block + offset, value);
            }
        }
        if e.mem.u8(flag_byte) != 0 {
            let current = e.mem.u32(data + 0x28);
            let atom_size = u32::from(e.mem.u16(current + 2));
            let constraint = e.mem.u32(data + 0x24);
            typed_call!(FAMILY,0x00d2_75a0, crate::havok::sdk::hkpworldconstraintutil::hkp_world_constraint_util_update_father_of_moved_atom(e, Ptr::new(constraint), old_atom, current, u16::from_le_bytes(atom_size.to_le_bytes()[..2].try_into().unwrap())));
            let current = e.mem.u32(data + 0x28);
            e.mem
                .set_u32(data + 0x2c, u32::from(e.mem.u16(current + 2)));
        }
        new_atom
    });
    let flags = e.mem.u16(new_atom + 0x10);
    e.mem.set_u16(new_atom + 0x10, flags | 5);
    count.wrapping_sub(1) as i32
}

// Typed from 00cfd3f0
pub fn hkp_simple_constraint_contact_mgr_get_contact_point(
    e: &mut Engine,
    this: Ptr,
    id: u16,
) -> u32 {
    let ids = e.mem.u32(this.addr() + 0x20);
    let index = u32::from(e.mem.u8(ids.wrapping_add(u32::from(id))));
    let atom = e.mem.u32(this.addr() + 0x3c);
    (index << 5).wrapping_add(atom).wrapping_add(0x30)
}

// Typed from 00cfd410
pub fn hkp_simple_constraint_contact_mgr_get_contact_point_properties(
    e: &mut Engine,
    this: Ptr,
    id: u16,
) -> u32 {
    contact_point_properties(e, this.addr(), u32::from(id))
}

// Typed from 00cfd450
pub fn the_small_constructor_sets_the_vtable_and_the_owner(
    e: &mut Engine,
    this: Ptr,
    word: u32,
) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), 0x010c_c8e4);
    e.mem.set_u32(this.addr() + 8, word);
    this
}

// Typed from 00cfd5e0
pub fn hkp_simple_constraint_contact_mgr_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let base = this.addr();
    let target = collector.addr();
    e.vcall(target, 0x18, &args![0x010c_c90cu32]);
    let atom = e.mem.u32(base + 0x3c);
    let atom_size = u32::from(e.mem.u16(atom + 2));
    typed_call!(
        FAMILY,
        0x00d0_6fb0,
        crate::havok::service_ops::hkstatisticscollector::hk_statistics_collector_add_normal_chunk(
            e,
            collector,
            0x010c_c900u32,
            atom,
            atom_size as i32,
            0u32
        )
    );
    let capacity = e.mem.u32(base + 0x28);
    if (capacity as i32) >= 0 || e.mem.u8(target + 0x10) != 0 {
        let ids = e.mem.u32(base + 0x20);
        let size = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, ids, capacity & 0x3fff_ffff));
        let ids = e.mem.u32(base + 0x20);
        let count = e.mem.u32(base + 0x24);
        e.vcall(target, 0x14, &args![3u32, 0x010c_c8f4u32, ids, count, size]);
    }
    e.vcall(target, 0x1c, &args![]);
}

// Typed from 00cfd660
pub fn hkp_simple_constraint_contact_mgr_get_all_contact_point_ids(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    e.call(0x00cf_d9f0, &args![Ptr::<()>::new(this.addr() + 0x20), out]);
}

// Typed from 00cfd670
pub fn the_contact_manager_constructor_sets_its_fields(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    body_a: u32,
    body_b: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base, 0x010c_c984);
    typed_call!(FAMILY,0x00d9_2f20, crate::havok::sdk::hkpsimplecontactconstraintdata::the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(e, Ptr::new(base + 0x14), base + 0x44, body_a, body_b));
    typed_call!(
        FAMILY,
        0x00cf_3f40,
        crate::havok::sdk::hkpconstraintinstance::construct_empty_instance(
            e,
            Ptr::new(base + 0x44),
            1u8
        )
    );
    e.mem.set_u32(base + 0x58, body_a);
    e.mem.set_u16(base + 0x12, 0);
    e.mem.set_u16(base + 0x10, 0);
    e.mem.set_u16(base + 0x18, 0);
    e.mem.set_u16(base + 0x48, 0);
    e.mem.set_u32(base + 0x50, base + 0x14);
    e.mem.set_u32(base + 0x5c, body_b);
    e.mem.set_u32(base + 0x78, 0xffff_ffff);
    e.mem.set_u32(base + 0xc, world);
    let type_a = e.mem.i8(body_a + 0x2a) as u32;
    let type_b = e.mem.i8(body_b + 0x2a) as u32;
    let tables = e.mem.u32(world + 0x80);
    let row = type_a.wrapping_mul(5);
    let slot = type_b
        .wrapping_add(tables)
        .wrapping_add(row.wrapping_mul(2))
        .wrapping_add(0x1bb0);
    let index = (e.mem.i8(slot) as u32) << 6;
    let priority = u32::from(e.mem.u16(index.wrapping_add(tables).wrapping_add(0x1c5c)));
    typed_call!(
        FAMILY,
        0x00cf_3070,
        crate::havok::scalar::set_priority(e, Ptr::new(base + 0x44), priority.to_le_bytes()[0]); words base + 0x44, priority
    );
    this
}

// Typed from 00cfd720
pub fn hkp_simple_constraint_contact_mgr_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let atom = e.mem.u32(base + 0x3c);
    e.mem.set_u32(base, 0x010c_c984);
    if e.mem.u16(atom + 4) != 0 {
        let world = e.mem.u32(base + 0xc);
        typed_call!(FAMILY,0x00cb_3dd0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_remove_constraint_immediately(e, Ptr::new(world), Ptr::new(base + 0x44), 1u32));
    }
    e.mem.set_u32(base + 0x58, 0);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u32(base + 0x50, 0);
    typed_call!(
        FAMILY,
        0x00cf_40b0,
        crate::havok::dispatch_ops::hkpconstraintinstance::destruct_instance(
            e,
            Ptr::new(base + 0x44)
        )
    );
    typed_call!(FAMILY,0x00cf_da50, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::hkp_simple_contact_constraint_data_destructor(e, Ptr::<()>::new(base + 0x14)));
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00cfd780
pub fn hkp_simple_constraint_contact_mgr_factory_create_contact_mgr(
    e: &mut Engine,
    this: Ptr,
    collidable_a: u32,
    collidable_b: u32,
    _unused_3: u32,
) -> Ptr {
    let body_a = collidable_a.wrapping_add(e.mem.i8(collidable_a + 0x10) as u32);
    let body_b = collidable_b.wrapping_add(e.mem.i8(collidable_b + 0x10) as u32);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x80u32]).u32();
    e.mem.set_u16(block + 4, 0x80);
    let world = e.mem.u32(this.addr() + 8);
    typed_call!(FAMILY,0x00cf_d670, crate::havok::group_ops::hkpsimpleconstraintcontactmgr::the_contact_manager_constructor_sets_its_fields(e, Ptr::new(block), world, body_a, body_b)).cast::<()>()
}

// Typed from 00cfd7d0
pub fn ids_above_the_threshold_are_decremented(e: &mut Engine, this: Ptr, threshold: i32) {
    let base = this.addr();
    let mut index = e.mem.i32(base + 4).wrapping_sub(1);
    if index < 0 {
        return;
    }
    loop {
        let data = e.mem.u32(base);
        let slot = data.wrapping_add(index as u32);
        let value = e.mem.u8(slot);
        if value != 0xff && i32::from(value) > threshold {
            e.mem.set_u8(slot, value.wrapping_sub(1));
        }
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
}

// Typed from 00cfd800
pub fn hkp_simple_constraint_contact_mgr_set_contact_point_properties(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    limit: i32,
    properties: Ptr,
) -> u32 {
    let (this, properties) = (this.addr(), properties.addr());
    let body_a = e.mem.u32(this + 0x58);
    let body_b = e.mem.u32(this + 0x5c);
    let product = store_float(rounded(
        x87_load32(e.mem.u32(body_b + 0x90)) * x87_m32(e.mem.u32(body_a + 0x90)),
    ));
    let root = store_float(e.call(CI_SQRT, &args![x87_load32(product)]).f64());
    let value = x87_quiet_bits(root);
    // The exe's frame (`PUSH ECX` and four pushes): 0x14 bytes, the root stored in the `ECX` slot
    // at +0x10 (00cfd819, 00cfd832).
    e.with_stack(0x14, |e, frame| {
        let value_at = frame.addr() + 0x10;
        e.mem.set_u32(value_at, value);
        e.call(UFLOAT8_ASSIGN, &args![properties + 0xc, value_at]);
    });
    let product = store_float(rounded(
        x87_load32(e.mem.u32(body_b + 0x94)) * x87_m32(e.mem.u32(body_a + 0x94)),
    ));
    let root = store_float(e.call(CI_SQRT, &args![x87_load32(product)]).f64());
    let scale: f64 = e.global(ONE_TWENTY_EIGHT);
    let scaled = store_float(rounded(x87_load32(root) * scale));
    let byte = (engine_core::x87::fistp(x87_load32(scaled))).to_le_bytes()[0];
    e.mem.set_u8(properties + 0xd, byte);
    e.mem.set_u8(properties + 0xe, 0);
    let mut end = first;
    let mut next = e.mem.u32(first + 0xc);
    while next != 0 {
        end = next;
        next = e.mem.u32(end + 0xc);
    }
    let adjust = i32::from(e.mem.i8(end + 0x10)) as u32;
    let mut result = end.wrapping_add(adjust);
    let atom = e.mem.u32(this + 0x3c);
    let second_count = i32::from(e.mem.u8(atom + 9));
    let first_count = i32::from(e.mem.u8(atom + 8));
    if second_count + first_count != 0 {
        let (mut near, mut far) = if result == body_a {
            (first, second)
        } else {
            result = body_b;
            (second, first)
        };
        let first_limit = first_count.min(limit);
        let second_limit = second_count.min(limit.wrapping_sub(first_limit));
        let tail = properties + 0x14 + 4 * first_limit as u32;
        if e.mem.i32(near + 4) == -1 && e.mem.u32(near + 0xc) != 0 {
            near = e.mem.u32(near + 0xc);
        }
        let mut index = 0;
        while near != 0 && index < first_limit {
            let id = e.mem.u32(near + 4);
            e.mem.set_u32(properties + 0x14 + 4 * index as u32, id);
            near = e.mem.u32(near + 0xc);
            index += 1;
        }
        if e.mem.i32(far + 4) == -1 && e.mem.u32(far + 0xc) != 0 {
            far = e.mem.u32(far + 0xc);
        }
        let mut index = 0;
        while far != 0 && index < second_limit {
            let id = e.mem.u32(far + 4);
            e.mem.set_u32(tail + 4 * index as u32, id);
            far = e.mem.u32(far + 0xc);
            index += 1;
        }
    }
    result
}

// Typed from 00cfd950
pub fn hkp_simple_contact_constraint_atom_util_remove_at_and_copy(
    e: &mut Engine,
    atom: Ptr,
    index: i32,
) {
    let base = atom.addr();
    let count = i32::from(e.mem.u16(base + 4));
    let stride = u32::from(e.mem.u8(base + 10));
    let scaled = stride.wrapping_mul(i32::from(i16::from_le_bytes(
        (index).to_le_bytes()[..2].try_into().unwrap(),
    )) as u32);
    let header = u32::from(e.mem.u16(base + 6)) << 5;
    let last = count.wrapping_sub(1);
    e.mem.set_u16(
        base + 4,
        u16::from_le_bytes([last.to_le_bytes()[0], last.to_le_bytes()[1]]),
    );
    let mut point = (index as u32)
        .wrapping_shl(5)
        .wrapping_add(base)
        .wrapping_add(0x30);
    let mut properties = header
        .wrapping_add(scaled.wrapping_add(base))
        .wrapping_add(0x30);
    if index >= last {
        return;
    }
    let words = stride >> 2;
    let mut remaining = last.wrapping_sub(index);
    loop {
        for offset in (0..0x20).step_by(4) {
            let word = e.mem.u32(point + 0x20 + offset);
            e.mem.set_u32(point + offset, word);
        }
        let next = properties.wrapping_add(stride);
        for word_index in 0..words {
            let word = e.mem.u32(next.wrapping_add(4 * word_index));
            e.mem.set_u32(properties.wrapping_add(4 * word_index), word);
        }
        point = point.wrapping_add(0x20);
        remaining = remaining.wrapping_sub(1);
        properties = next;
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00cfda50
pub fn hkp_simple_contact_constraint_data_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let atom = e.mem.u32(base + 0x28);
    e.mem.set_u32(base, 0x010c_c934);
    if atom != 0 {
        let size = typed_call!(
            FAMILY,
            0x00d9_2440,
            crate::havok::dispatch_ops::hkpconstraintatomutil::atom_size_round_up(
                e,
                u32::from(e.mem.u16(atom + 2)) as i32
            )
        ) as u32;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![atom, size]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x14);
    e.mem.set_u32(base + 0x10, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0xc);
        e.vcall(allocator, 0x10, &args![data, capacity & 0x3fff_ffff]);
    }
    e.mem.set_u32(base + 0xc, 0);
    e.mem.set_u32(base + 0x14, 0x8000_0000);
    e.mem.set_u32(base, 0x0102_e388);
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
