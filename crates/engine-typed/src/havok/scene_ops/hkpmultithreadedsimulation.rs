use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIM_ADD_PAIRS: u32 = 0x6c;
const SIM_WORLD: u32 = 0x0c;
fn classify_pair(e: &Engine, simulation: u32, pair: u32) -> (u32, u32, bool) {
    let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
    let (a, b) = (handle_owner(e, first), handle_owner(e, second));
    let first_object = a.wrapping_add(signed_byte(e, a + 0x10));
    let second_object = b.wrapping_add(signed_byte(e, b + 0x10));
    (
        a,
        b,
        pair_is_deferred(e, simulation, first_object, second_object),
    )
}
fn push_pair(e: &mut Engine, array: u32, pair: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 8u32 as i32)
        );
    }
    let slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(8));
    if slot != 0 {
        let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
        e.mem.set_u32(slot, first);
        e.mem.set_u32(slot + 4, second);
    }
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn signed_byte(e: &Engine, addr: u32) -> u32 {
    i32::from(e.mem.i8(addr)) as u32
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn handle_owner(e: &Engine, handle: u32) -> u32 {
    handle.wrapping_add(signed_byte(e, handle + 5))
}
fn pair_is_deferred(e: &Engine, simulation: u32, first_object: u32, second_object: u32) -> bool {
    e.mem.u8(simulation + SIM_IN_STEP) != 0
        && e.mem.u8(first_object + 0xe8) != 5
        && e.mem.u8(second_object + 0xe8) != 5
        && e.mem.u32(first_object + 0xcc) != e.mem.u32(second_object + 0xcc)
}
const SIM_IN_STEP: u32 = 0x68;
const FIND_AGENT: u32 = 0x00cf_dd70;
const REMOVE_AGENT: u32 = 0x00cc_10b0;
const SIM_REMOVE_PAIRS: u32 = 0x90;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const SIM_TOI_CAPACITY: u32 = 0x38;
const SIM_TOI_COUNT: u32 = 0x34;
const SIM_TOI_EVENTS: u32 = 0x30;
const TOI_LABEL: u32 = 0x010c_cc18;
fn fill_toi_event(e: &mut Engine, simulation: u32, element: u32, result: u32, entry: u32) {
    let time = x87_quiet_bits(e.mem.u32(result + 0x3030));
    e.mem.set_u32(element, time);
    let world = e.mem.u32(simulation + SIM_WORLD);
    let table = e.mem.u32(world + 0x80);
    let kind = signed_byte(e, entry + 0xc);
    let quality = e
        .mem
        .u8((kind << 6).wrapping_add(table).wrapping_add(0x1c34));
    e.mem.set_u8(element + 8, quality);
    let fraction = x87_quiet_bits(e.mem.u32(result + 0x3034));
    e.mem.set_u32(element + 4, fraction);
    for (from, to) in [(0x3010, 0x50), (0x3020, 0x60)] {
        let bytes = e.mem.bytes(result + from, 16);
        e.mem.write(element + to, &bytes);
    }
    for (handle_offset, to) in [(0x10, 0x0c), (0x14, 0x10)] {
        let handle = e.mem.u32(entry + handle_offset);
        let object = handle.wrapping_add(signed_byte(e, handle + 0x10));
        e.mem.set_u32(element + to, object);
    }
    for (from, to) in [
        (0x3050, 0x18),
        (0x3054, 0x1c),
        (0x3058, 0x20),
        (0x305c, 0x24),
        (0x3060, 0x28),
    ] {
        let word = e.mem.u32(result + from);
        e.mem.set_u32(element + to, word);
    }
    let word = e.mem.u32(entry + 8);
    e.mem.set_u32(element + 0x14, word);
    for word in 0..7 {
        let value = e.mem.u32(result + 0x3064 + 4 * word);
        e.mem.set_u32(element + 0x2c + 4 * word, value);
    }
}
fn report_toi_queue_full(e: &mut Engine) {
    e.with_stack(0x214, |e, frame| {
        let object = frame.addr();
        let buffer = object + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                Ptr::new(object),
                buffer,
                0x200u32
            )
        );
        typed_call!(
            FAMILY,
            0x00cc_01c0,
            crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
                e,
                Ptr::new(object),
                Ptr::new(0x010c_cc70u32)
            )
        );
        let reporter = e.global::<u32>(ERROR_REPORTER);
        e.vcall(
            reporter,
            0xc,
            &args![1u32, 0xf032_3454u32, buffer, 0x010c_cc30u32, 0x3f7u32],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                Ptr::new(object)
            )
        );
    });
}
const ERROR_REPORTER: u32 = 0x0126_8360;
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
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
const PROFILE_END: u32 = 0x010c_41f8;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
const MAP_INSERT: u32 = 0x00cb_1870;
const SIM_JOB_QUEUE: u32 = 0xc0;
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, DONT_DEALLOCATE_FLAG);
}
fn release_block(e: &mut Engine, data: u32, capacity: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
}
fn element(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(8))
}
fn swap(e: &mut Engine, first: u32, second: u32) {
    let (a0, a1) = (e.mem.u32(first), e.mem.u32(first + 4));
    let (b0, b1) = (e.mem.u32(second), e.mem.u32(second + 4));
    e.mem.set_u32(first, b0);
    e.mem.set_u32(first + 4, b1);
    e.mem.set_u32(second, a0);
    e.mem.set_u32(second + 4, a1);
}
// Typed from 00d026e0
pub fn mt_entity_entity_broad_phase_listener_add_collision_pair(
    e: &mut Engine,
    this: Ptr,
    pair: u32,
) {
    let simulation = e.mem.u32(this.addr() + 4);
    let (a, b, deferred) = classify_pair(e, simulation, pair);
    if deferred {
        push_pair(e, simulation + SIM_ADD_PAIRS, pair);
        return;
    }
    let world = e.mem.u32(simulation + SIM_WORLD);
    let holder = e.mem.u32(world + 0x78);
    let table = e.mem.u32(holder);
    let kinds = signed_byte(e, a + 0x1a).wrapping_mul(10);
    let at = table
        .wrapping_add(signed_byte(e, b + 0x1a))
        .wrapping_add(kinds)
        .wrapping_add(0x1bb0);
    let index = e.mem.u8(at);
    if index != 0 {
        let record_at = table
            .wrapping_add((i32::from(index as i8) as u32) << 6)
            .wrapping_add(0x1c30);
        let record = e.mem.u32(record_at);
        e.mem.set_u32(holder + 0x14, record);
        typed_call!(
            FAMILY,
            0x00cc_0f40,
            crate::havok::scene_ops::hkpworldagentutil::hkp_world_agent_util_add_agent(
                e,
                Ptr::new(a),
                Ptr::new(b),
                Ptr::new(holder)
            )
        );
    }
}

// Typed from 00d027c0
pub fn mt_entity_entity_broad_phase_listener_remove_collision_pair(
    e: &mut Engine,
    this: Ptr,
    pair: u32,
) {
    let simulation = e.mem.u32(this.addr() + 4);
    let (a, b, deferred) = classify_pair(e, simulation, pair);
    if deferred {
        push_pair(e, simulation + SIM_REMOVE_PAIRS, pair);
        return;
    }
    let agent = e.call(FIND_AGENT, &args![a, b]).u32();
    if agent != 0 {
        e.call(REMOVE_AGENT, &args![agent]);
    }
}

// Typed from 00d02e70
pub fn add_toi_event_with_critical_section_lock(
    e: &mut Engine,
    this: Ptr,
    result: u32,
    entry: u32,
    section: u32,
) {
    let me = this.addr();
    let capacity = e.mem.u32(me + SIM_TOI_CAPACITY) & CAPACITY_MASK;
    if e.mem.u32(me + SIM_TOI_COUNT) == capacity {
        report_toi_queue_full(e);
        return;
    }
    profile_record(e, TOI_LABEL);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let index = e.mem.u32(me + SIM_TOI_COUNT);
    let data = e.mem.u32(me + SIM_TOI_EVENTS);
    e.mem.set_u32(me + SIM_TOI_COUNT, index.wrapping_add(1));
    let offset = index.wrapping_mul(0x70);
    let slot = data.wrapping_add(offset);
    if slot != 0 {
        e.mem.set_u32(slot + 0x18, 0);
        e.mem.set_u32(slot + 0x1c, 0);
    }
    let element = e.mem.u32(me + SIM_TOI_EVENTS).wrapping_add(offset);
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    profile_record(e, PROFILE_END);
    fill_toi_event(e, me, element, result, entry);
}

// Typed from 00d03970
pub fn collide_entities_of_one_island_narrow_phase_continuous_toi_only(
    e: &mut Engine,
    this: Ptr,
    entities: u32,
    count: i32,
    input: u32,
    references: u32,
) {
    let me = this.addr();
    if e.mem.u32(me + SIM_JOB_QUEUE) == 0 {
        e.call(0x00d0_db40, &args![me, entities, count, input, me + 0x3c]);
        return;
    }
    let first = e.mem.u32(entities);
    let island = e.mem.u32(first + 0xcc);
    let size = e.mem.u32(island + 0x4c);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let flags = e.mem.u32(router);
    e.mem.set_u32(
        router,
        flags.wrapping_add(size.wrapping_add(0x7f) & 0xffff_ff80),
    );
    typed_call!(
        FAMILY,
        0x00cb_1280,
        crate::havok::callback_ops::hkstring::hk_string_mem_set(
            e,
            Ptr::new(flags),
            0u32 as i32,
            size
        )
    );
    e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        let (collisions, list) = (frame, frame + 0x10);
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, DONT_DEALLOCATE_FLAG);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let list_top = e.mem.u32(router);
        e.mem.set_u32(router, list_top.wrapping_add(0x1000));
        e.mem.set_u32(list, list_top);
        e.mem.set_u32(list + 8, 0x8000_03e8);
        e.mem.set_u32(collisions, 0);
        e.mem.set_u32(collisions + 4, 0);
        e.mem.set_u32(collisions + 8, DONT_DEALLOCATE_FLAG);
        for index in 0..count.max(0) as u32 {
            let entity = e.mem.u32(entities + index * 4);
            let flag_at = flags.wrapping_add(u32::from(e.mem.u16(entity + 0xa8)));
            e.mem.set_u8(flag_at, 1);
            typed_call!(FAMILY,0x00d0_8260, crate::havok::dispatch_ops::hkplinkedcollidable::hkp_linked_collidable_get_collision_entries_sorted(e, Ptr::new(entity + 0x10), Ptr::new(collisions)));
            let mut position = 0i32;
            while position < e.mem.i32(collisions + 4) {
                let data = e.mem.u32(collisions);
                let entry = e.mem.u32(data + position as u32 * 8);
                let other = e.mem.u32(data + position as u32 * 8 + 4);
                let other = other.wrapping_add(signed_byte(e, other + 0x10));
                position += 1;
                if e.mem.u32(other + 0xcc) == island
                    && e.mem
                        .u8(flags.wrapping_add(u32::from(e.mem.u16(other + 0xa8))))
                        != 0
                {
                    continue;
                }
                let world = e.mem.u32(me + SIM_WORLD);
                let table = e.mem.u32(world + 0x80);
                let kind = signed_byte(e, entry + 0xc)
                    .wrapping_shl(6)
                    .wrapping_add(table);
                if e.mem.u32(kind + 0x1c30) != 0 && e.mem.u8(kind + 0x1c34) == 0 {
                    let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                    if e.mem.u32(list + 4) == e.mem.u32(list + 8) & CAPACITY_MASK {
                        let allocator = e.mem.u32(router + 0x10);
                        typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(list), 4u32 as i32));
                    }
                    let used = e.mem.u32(list + 4);
                    let data = e.mem.u32(list);
                    e.mem
                        .set_u32(data.wrapping_add(used.wrapping_mul(4)), entry);
                    e.mem.set_u32(list + 4, used.wrapping_add(1));
                } else {
                    let key = e.mem.u32(entity + 0xd4);
                    let present = e
                        .call(MAP_GET_WITH_DEFAULT, &args![references, key, 0u32])
                        .u32();
                    if present == 0 {
                        e.call(ADD_REFERENCE, &args![entity]);
                        let key = e.mem.u32(entity + 0xd4);
                        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                        let allocator = e.mem.u32(router + 0x10);
                        e.call(MAP_INSERT, &args![references, allocator, key, entity]);
                    }
                }
            }
        }
        let used = e.mem.u32(list + 4);
        if used != 0 {
            let data = e.mem.u32(list);
            e.call(0x00d0_3030, &args![this, data, used as i32, input, island, 0]);
        }
        empty_array(e, collisions, 8);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        if e.mem.u32(list) == list_top {
            e.mem.set_u32(list + 4, 0);
        }
        e.mem.set_u32(router, list_top);
        empty_array(e, list, 4);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, flags);
        release_block(e, flags, size | DONT_DEALLOCATE_FLAG, 1);
    });
}

// Typed from 00d04200
pub fn hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(
    e: &mut Engine,
    array: Ptr,
    low: i32,
    high: i32,
    less: u32,
) {
    visit_hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(
        e, array, low, high, less,
    )
}

fn visit_hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(
    e: &mut Engine,
    array: Ptr,
    mut low: i32,
    high: i32,
    less: u32,
) {
    let array = array.addr();
    loop {
        let (mut i, mut j) = (low, high);
        let middle = element(array, low.wrapping_add(high) >> 1);
        let (pivot_first, pivot_second) = (e.mem.u32(middle), e.mem.u32(middle + 4));
        e.with_stack(8, |e, pivot| {
            let pivot = pivot.addr();
            e.mem.set_u32(pivot, pivot_first);
            e.mem.set_u32(pivot + 4, pivot_second);
            loop {
                if e.call(less, &args![element(array, i), pivot]).bool() {
                    loop {
                        i = i.wrapping_add(1);
                        if !e.call(less, &args![element(array, i), pivot]).bool() {
                            break;
                        }
                    }
                }
                if e.call(less, &args![pivot, element(array, j)]).bool() {
                    loop {
                        j = j.wrapping_sub(1);
                        if !e.call(less, &args![pivot, element(array, j)]).bool() {
                            break;
                        }
                    }
                }
                if j < i {
                    break;
                }
                if j != i {
                    swap(e, element(array, i), element(array, j));
                }
                j = j.wrapping_sub(1);
                i = i.wrapping_add(1);
                if i > j {
                    break;
                }
            }
        });
        if low < j {
            visit_hk_algorithm_quick_sort_recursive_hkp_typed_broad_phase_handle_pair(
                e,
                Ptr::new(array),
                low,
                j,
                less,
            );
        }
        if i < high {
            low = i;
        } else {
            return;
        }
    }
}
