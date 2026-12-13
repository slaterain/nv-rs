use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const PROCESS_ID: u32 = 0x0126_8fe0;
const MAP_INSERT: u32 = 0x00cb_1870;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CREATE_VIEWER: u32 = 0x00d6_5910;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_NAME: u32 = 0x010c_41b0;
fn announce_island(e: &mut Engine, listener: u32, island: u32) {
    let mut index = 0;
    while index < e.mem.i32(island + 0x4c) {
        let data = e.mem.u32(island + 0x48);
        let entity = e.mem.u32(data + 4 * index as u32);
        e.vcall(listener, 4, &args![entity]);
        index += 1;
    }
}
fn push_back(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data + 4 * size, value);
    e.mem.set_u32(array + 4, size + 1);
}
const KEY_DISPLAY_ID: u32 = 0x1134;
fn find_property(e: &Engine, object: u32, key: u32) -> Option<u32> {
    let count = e.mem.i32(object + 0x7c);
    let mut index = 0;
    if count > 0 {
        let records = e.mem.u32(object + 0x78);
        loop {
            if e.mem.u32(records + 16 * index) == key {
                return Some(index);
            }
            index += 1;
            if index as i32 >= count {
                break;
            }
        }
    }
    None
}
// Typed from 00d655e0
pub fn list_index_finds_the_entry_with_the_key(e: &mut Engine, this: Ptr, key: u32) -> i32 {
    let this = this.addr();
    let count = e.mem.i32(this + 0x34);
    let mut index = 0;
    if count > 0 {
        let entries = e.mem.u32(this + 0x30);
        loop {
            let entry = e.mem.u32(entries + 4 * index as u32);
            if e.mem.u32(entry) == key {
                return index;
            }
            index += 1;
            if index >= count {
                break;
            }
        }
    }
    -1
}

// Typed from 00d65610
pub fn display_update_hands_the_transform_words_to_the_handler(
    e: &mut Engine,
    this: Ptr,
    body: Ptr,
) {
    let handler = e.mem.u32(this.addr() - 0x14);
    let vtable = e.mem.u32(handler);
    let process_id: u32 = e.global(PROCESS_ID);
    let id = typed_call!(FAMILY,0x00d6_6180, crate::havok::utility_ops::hkpshapedisplayviewer::display_id_is_the_property_value_or_an_address_in(e, body));
    let target = e.mem.u32(vtable + 0x10);
    e.call(target, &args![handler, body.addr() + 0xf0, id, process_id]);
}

// Typed from 00d65640
pub fn entity_removed_drops_the_display_id_from_the_list(e: &mut Engine, this: Ptr, body: Ptr) {
    let this = this.addr();
    let body = body.addr();
    let use_first = e.mem.u32(this - 0x18) == 0 && e.mem.u32(this - 0x14) == 0;
    let mut shape = e.with_stack(4, |e, out| {
        e.call(0x00d6_52c0, &args![body, u8::from(use_first), out])
            .u32()
    });
    let key = e.mem.u32(body + 8);
    let index = typed_call!(
        FAMILY,
        0x00d6_55e0,
        crate::havok::utility_ops::hkpshapedisplayviewer::list_index_finds_the_entry_with_the_key(
            e,
            Ptr::<()>::new(this - 0x28),
            key
        )
    );
    if index < 0 {
        return;
    }
    let lists = e.mem.u32(this + 8);
    let list = e.mem.u32(lists + 4 * index as u32);
    if shape == 0 {
        shape = e.mem.u32(body + 0x10);
    }
    let id = typed_call!(FAMILY,0x00d6_6180, crate::havok::utility_ops::hkpshapedisplayviewer::display_id_is_the_property_value_or_an_address_in(e, Ptr::new(body)));
    let display = e.mem.u32(this - 0x10);
    let process_id: u32 = e.global(PROCESS_ID);
    e.vcall(display, 0x14, &args![id, process_id, shape]);
    if e.mem.u8(this + 0x39) != 0 && shape != 0 {
        let map = this + 0x20;
        let count = typed_call!(
            FAMILY,
            0x00cb_1930,
            crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(
                e,
                Ptr::new(map),
                shape,
                0u32
            )
        );
        let remaining = count.wrapping_sub(1);
        if remaining == 0 {
            typed_call!(
                FAMILY,
                0x00cb_1fb0,
                crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(
                    e,
                    Ptr::new(this + 0x14),
                    shape
                )
            );
            typed_call!(
                FAMILY,
                0x00cb_1fb0,
                crate::havok::group_ops::hkmap::remove_by_key_answers_whether_the_key_was_there(
                    e,
                    Ptr::new(map),
                    shape
                )
            );
        } else {
            let allocator = router_allocator(e);
            e.call(MAP_INSERT, &args![map, allocator, shape, remaining]);
        }
    }
    let size = e.mem.i32(list + 8);
    let mut at = 0;
    let mut found = false;
    if size > 0 {
        let data = e.mem.u32(list + 4);
        loop {
            if e.mem.u32(data + 4 * at as u32) == id {
                found = true;
                break;
            }
            at += 1;
            if at >= size {
                break;
            }
        }
    }
    if found && at >= 0 {
        let last = size - 1;
        e.mem.set_i32(list + 8, last);
        if last != at {
            let data = e.mem.u32(list + 4);
            let moved = e.mem.u32(data + 4 * last as u32);
            e.mem.set_u32(data + 4 * at as u32, moved);
        }
    }
}

// Typed from 00d65750
pub fn list_clear_hands_every_item_to_the_handler_and_empties(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) {
    let this = this.addr();
    let lists = e.mem.u32(this + 0x30);
    let list = e.mem.u32(lists + 4 * index);
    let mut at = 0;
    while at < e.mem.i32(list + 8) {
        let data = e.mem.u32(list + 4);
        let item = e.mem.u32(data + 4 * at as u32);
        let first = e.mem.u32(item);
        let handler = e.mem.u32(this + 0x18);
        let process_id: u32 = e.global(PROCESS_ID);
        e.vcall(handler, 0x14, &args![item, process_id, first]);
        at += 1;
    }
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(list + 0xc) & 0x3fff_ffff) as i32;
    if capacity < 0 {
        let doubled = capacity.wrapping_mul(2);
        let new_capacity = if doubled <= 0 { 0 } else { doubled };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(list + 4),
                new_capacity,
                4u32 as i32
            )
        );
    }
    e.mem.set_u32(list + 8, 0);
}

// Typed from 00d65950
pub fn register_keeps_the_process_id(e: &mut Engine) -> u32 {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = typed_call!(
        FAMILY,
        0x00dd_9380,
        crate::havok::scene_ops::hkprocessfactory::hk_process_factory_register_process(
            e,
            Ptr::new(factory),
            PROCESS_NAME,
            CREATE_VIEWER
        )
    );
    e.set_global(PROCESS_ID, id);
    id
}

// Typed from 00d65970
pub fn registration_registers_the_listeners_and_announces_the_bodies(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
) {
    let this = this.addr();
    let world = world.addr();
    let entity_listener = if this != 0 { this + 0x28 } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(e, Ptr::new(world), entity_listener)
    );
    let post_listener = if this != 0 { this + 0x2c } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(
            e,
            Ptr::new(world),
            post_listener
        )
    );
    let allocator = router_allocator(e);
    let allocated = e.vcall(allocator, 4, &args![0x10u32]).u32();
    let mut record = 0;
    if allocated != 0 {
        e.mem.set_u32(allocated + 4, 0);
        e.mem.set_u32(allocated + 8, 0);
        e.mem.set_u32(allocated + 0xc, 0x8000_0000);
        record = allocated;
    }
    e.mem.set_u32(record, world);
    push_back(e, this + 0x30, record);
    let mut index = 0;
    while index < e.mem.i32(world + 0x2c) {
        let islands = e.mem.u32(world + 0x28);
        let island = e.mem.u32(islands + 4 * index as u32);
        announce_island(e, this + 0x28, island);
        index += 1;
    }
    let mut index = 0;
    while index < e.mem.i32(world + 0x38) {
        let islands = e.mem.u32(world + 0x34);
        let island = e.mem.u32(islands + 4 * index as u32);
        announce_island(e, this + 0x28, island);
        index += 1;
    }
    let fixed = e.mem.u32(world + 0x20);
    if fixed != 0 {
        announce_island(e, this + 0x28, fixed);
    }
}

// Typed from 00d66180
pub fn display_id_is_the_property_value_or_an_address_in(e: &mut Engine, body: Ptr) -> u32 {
    let body = body.addr();
    if find_property(e, body, KEY_DISPLAY_ID).is_some() {
        return e.with_stack(8, |e, out| {
            let found = typed_call!(
                FAMILY,
                0x00c6_d840,
                crate::havok::bodies::get_property(
                    e,
                    Ptr::new(body),
                    Ptr::new(out.addr()),
                    0x1134u32,
                    0u32
                )
            )
            .addr();
            e.mem.u32(found)
        });
    }
    body + 0x10
}
