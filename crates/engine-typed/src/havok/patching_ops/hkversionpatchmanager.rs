use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STRING_MAP_INSERT: u32 = 0x00d8_74d0;
fn push_back_word(e: &mut Engine, array: u32, value: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const MAP_INSERT: u32 = 0x00cb_1870;
fn clear_array(e: &mut Engine, array: u32, entry_size: u32) {
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(entry_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const WORLD_ADD_MEMBER: u32 = 0x00dc_7d20;
const WORLD_REMOVE_CLASS: u32 = 0x00dc_8870;
const WORLD_REMOVE_MEMBER: u32 = 0x00dc_7600;
const WORLD_RENAME_MEMBER: u32 = 0x00dc_73f0;
const WORLD_SET_CLASS_PARENT: u32 = 0x00dc_7cc0;
fn release_u64_map(e: &mut Engine, map: u32) {
    let allocator = router_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1e40,
        crate::havok::service_ops::hkmap::hk_map_base_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(MAP_DESTRUCT, &args![map]);
}
const MAP_DESTRUCT: u32 = 0x00a2_9680;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const U64_MAP_RESERVE: u32 = 0x00cb_2030;
fn init_map(e: &mut Engine, map: u32, reserve: u32) {
    e.mem.set_u32(map, 0);
    e.mem.set_u32(map + 4, 0);
    e.mem.set_u32(map + 8, 0xffff_ffff);
    let allocator = router_allocator(e);
    e.call(reserve, &args![map, allocator, 0u32]);
}
fn init_multimap(e: &mut Engine, multimap: u32, reserve: u32) {
    e.mem.set_u32(multimap, 0);
    e.mem.set_u32(multimap + 4, 0);
    e.mem.set_u32(multimap + 8, 0x8000_0000);
    init_map(e, multimap + 0xc, reserve);
    e.mem.set_u32(multimap + 0x18, 0xffff_ffff);
}
fn recompute_first_pass(e: &mut Engine, manager: u32, frame: u32, cache: u32) -> Option<u32> {
    let map_a = frame + 0x40;
    let multimap = frame + 0x18;
    let uid_map = manager + 0x18;
    let pass_two_index = frame + 0x10;
    let mut index: i32 = 0;
    if e.mem.i32(manager + 0x10) <= 0 {
        return None;
    }
    loop {
        e.mem.set_i32(pass_two_index, index);
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        if e.call(0x00db_7cb0, &args![patch]).u32() == 0 {
            release_recompute_locals(e, frame, false);
            return Some(1);
        }
        let old_version = e.mem.u32(patch + 8);
        if old_version == 0xffff_ffff {
            let current = e.mem.u32(manager + 8);
            let new_name = e.mem.u32(patch + 4);
            let new_version = e.mem.u32(patch + 0xc);
            let uid = uid_get(e, current, new_name, new_version);
            let found = e.call(U64_MAP_FIND_KEY, &args![map_a, uid]).i32();
            if found <= e.mem.i32(map_a + 8) {
                release_recompute_locals(e, frame, false);
                return Some(1);
            }
            let allocator = router_allocator(e);
            let value = i64::from(index) as u64;
            e.call(U64_MAP_INSERT, &args![map_a, allocator, uid, value]);
        } else {
            let current = e.mem.u32(manager + 8);
            let old_name = e.mem.u32(patch);
            let uid = uid_get(e, current, old_name, old_version);
            let found = e.call(U64_MAP_FIND_KEY, &args![uid_map, uid]).i32();
            if found <= e.mem.i32(uid_map + 8) {
                release_recompute_locals(e, frame, false);
                return Some(1);
            }
            let allocator = router_allocator(e);
            let value = i64::from(index) as u64;
            e.call(U64_MAP_INSERT, &args![uid_map, allocator, uid, value]);
            let new_version = e.mem.u32(patch + 0xc);
            let new_name = e.mem.u32(patch + 4);
            if new_version == 0xffff_ffff
                || (new_name != 0
                    && typed_call!(
                        FAMILY,
                        0x00cb_0fa0,
                        crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                            e,
                            Ptr::new(old_name),
                            Ptr::new(new_name)
                        )
                    ) != 0)
            {
                typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::<()>::new(frame + 0x4c), old_name, Ptr::new(pass_two_index)));
            }
        }
        let new_version = e.mem.u32(patch + 0xc);
        if new_version != 0xffff_ffff {
            let new_name = e.mem.u32(patch + 4);
            let name = if new_name != 0 {
                new_name
            } else {
                e.mem.u32(patch)
            };
            let uid = uid_get(e, cache, name, new_version);
            typed_call!(FAMILY,0x00db_a360, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_insert(e, Ptr::new(multimap), uid, Ptr::new(pass_two_index)));
        }
        index += 1;
        if index >= e.mem.i32(manager + 0x10) {
            return None;
        }
    }
}
fn recompute_second_pass(e: &mut Engine, this: Ptr, s: u32, cache: u32) -> u32 {
    let manager = this.addr();
    let map_a = s + 0x40;
    let multimap_u64 = s + 0x18;
    let multimap_names = s + 0x4c;
    let multimap_all = s + 0x90;
    let multimap_late = s + 0x74;
    let string_map = s + 0xd8;
    let uid_map = manager + 0x18;
    let own_index = s + 0x10;
    let value_slot = s + 0xac;
    let late_value_slot = s + 0xb0;
    e.call(STRING_MAP_CONSTRUCT, &args![string_map, 0u32]);
    init_multimap(e, multimap_all, MAP_RESERVE);
    init_multimap(e, multimap_late, MAP_RESERVE);
    let mut k: i32 = 0;
    if e.mem.i32(manager + 0x10) > 0 {
        loop {
            let patches = e.mem.u32(manager + 0xc);
            let patch = e.mem.u32(patches.wrapping_add((k as u32).wrapping_mul(4)));
            let mut name = e.mem.u32(patch);
            let mut version = e.mem.u32(patch + 8);
            if version == 0xffff_ffff {
                name = e.mem.u32(patch + 4);
                version = e.mem.u32(patch + 0xc);
                if name == 0 || version == 0xffff_ffff {
                    release_recompute_locals(e, s, true);
                    return 1;
                }
            }
            let uid = uid_get(e, cache, name, version);
            e.mem.set_u32(
                s + 0xcc,
                u32::from_le_bytes((uid).to_le_bytes()[..4].try_into().unwrap()),
            );
            e.mem.set_u32(s + 0xd0, (uid >> 32) as u32);
            if e.mem.u32(patch + 8) == 0xffff_ffff {
                let found = map_index(e, map_a, uid, u64::MAX);
                e.mem.set_i32(own_index, found);
            } else {
                let found = map_index(e, uid_map, uid, u64::MAX);
                e.mem.set_i32(own_index, found);
                let mut link = typed_call!(
                    FAMILY,
                    0x00db_a210,
                    crate::havok::patching_ops::hkversionpatchmanager::reads_the_chain_head(
                        e,
                        Ptr::new(multimap_u64),
                        uid
                    )
                );
                while link != -1 {
                    let value = multimap_entry(e, multimap_u64, link, 0);
                    e.mem.set_u32(value_slot, value);
                    let key = e.mem.u32(own_index);
                    typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(multimap_all), key, Ptr::new(value_slot)));
                    link = multimap_entry(e, multimap_u64, link, 4) as i32;
                }
            }
            if e.mem.i32(patch + 0x14) > 0 {
                let mut entry_index: i32 = 0;
                loop {
                    let entries = e.mem.u32(patch + 0x10);
                    let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
                    if e.mem.u32(entry) == 6 {
                        let dependency = e.mem.u32(entry + 4);
                        let dependency_name = e.mem.u32(dependency);
                        let dependency_version = e.mem.u32(dependency + 4);
                        let depended = uid_get(e, cache, dependency_name, dependency_version);
                        let depended_index = map_index(e, uid_map, depended, u64::MAX);
                        if depended_index != -1 {
                            typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(multimap_all), depended_index as u32, Ptr::new(own_index)));
                        }
                        let mut link = typed_call!(
                            FAMILY,
                            0x00db_a210,
                            crate::havok::patching_ops::hkversionpatchmanager::reads_the_chain_head(
                                e,
                                Ptr::new(multimap_u64),
                                depended
                            )
                        );
                        while link != -1 {
                            let value = multimap_entry(e, multimap_u64, link, 0);
                            e.mem.set_u32(late_value_slot, value);
                            let key = e.mem.u32(own_index);
                            typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(multimap_all), key, Ptr::new(late_value_slot)));
                            link = multimap_entry(e, multimap_u64, link, 4) as i32;
                        }
                    }
                    entry_index += 1;
                    if entry_index >= e.mem.i32(patch + 0x14) {
                        break;
                    }
                }
            }
            if e.mem.u32(patch + 8) == 0xffff_ffff
                && typed_call!(
                    FAMILY,
                    0x00dc_8e30,
                    crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap_names, name)
                ) != -1
            {
                let first = typed_call!(
                    FAMILY,
                    0x00dc_8e30,
                    crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap_names, name)
                );
                if first != -1 {
                    let last =
                        typed_call!(FAMILY,0x00db_7de0, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_find_last_patch_index_for_uid(e, this, uid, 0));
                    let target = if last == -1 {
                        let known = typed_call!(FAMILY,0x00d8_7800, crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(e, Ptr::new(string_map), Ptr::new(name), last as u32)) as i32;
                        if known != last {
                            release_recompute_locals(e, s, true);
                            return 1;
                        }
                        e.call(STRING_MAP_INSERT, &args![string_map, name, k as u32]);
                        multimap_all
                    } else {
                        multimap_late
                    };
                    let mut link = first;
                    loop {
                        let value = multimap_entry(e, multimap_names, link, 0);
                        e.mem.set_u32(late_value_slot, value);
                        if last as u32 != value {
                            let key = e.mem.u32(own_index);
                            typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(target), key, Ptr::new(late_value_slot)));
                        }
                        link = multimap_entry(e, multimap_names, link, 4) as i32;
                        if link == -1 {
                            break;
                        }
                    }
                }
            }
            k += 1;
            if k >= e.mem.i32(manager + 0x10) {
                break;
            }
        }
    }

    let late_map = s + 0x80;
    let mut slot = first_occupied_slot(e, late_map, 0);
    while slot <= e.mem.i32(late_map + 8) {
        let data = e.mem.u32(late_map);
        let key = e.mem.u32(data.wrapping_add((slot as u32).wrapping_mul(8)));
        let mut link = typed_call!(
            FAMILY,
            0x00dc_8e30,
            crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap_late, key)
        );
        while link != -1 {
            let visited = s + 0xcc;
            e.mem.set_u32(visited, 0);
            e.mem.set_u32(visited + 4, 0);
            e.mem.set_u32(visited + 8, 0xffff_ffff);
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00cb_1fe0,
                crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(
                    e,
                    Ptr::new(visited),
                    Ptr::new(allocator),
                    0u32 as i32
                )
            );
            let value = multimap_entry(e, multimap_late, link, 0);
            e.mem.set_u32(late_value_slot, value);
            let reached = typed_call!(
                FAMILY,
                0x00db_7e70,
                crate::havok::patching_ops::hkversionpatchmanager::walks_the_multimap(
                    e,
                    key,
                    value,
                    Ptr::new(multimap_all),
                    Ptr::new(visited)
                )
            );
            if reached == 0 {
                typed_call!(FAMILY,0x00dc_9ec0, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_insert(e, Ptr::new(multimap_all), key, Ptr::new(late_value_slot)));
            }
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00cb_1a90,
                crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
                    e,
                    Ptr::new(visited),
                    Ptr::new(allocator)
                )
            );
            e.call(MAP_DESTRUCT, &args![visited]);
            link = multimap_entry(e, multimap_late, link, 4) as i32;
        }
        slot = first_occupied_slot(e, late_map, slot + 1);
    }
    recompute_third_pass(e, this, s)
}
const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;
const U64_MAP_FIND_KEY: u32 = 0x00cb_1c60;
const U64_MAP_INSERT: u32 = 0x00cb_1bc0;
fn first_occupied_slot(e: &Engine, map: u32, from: i32) -> i32 {
    let mask = e.mem.i32(map + 8);
    let data = e.mem.u32(map);
    let mut slot = from;
    if mask >= 0 && slot <= mask {
        loop {
            if e.mem.u32(data.wrapping_add((slot as u32).wrapping_mul(8))) != 0xffff_ffff {
                break;
            }
            slot += 1;
            if slot > mask {
                break;
            }
        }
    }
    slot
}
fn multimap_entry(e: &Engine, multimap: u32, link: i32, field: u32) -> u32 {
    let entries = e.mem.u32(multimap);
    e.mem
        .u32(entries.wrapping_add((link as u32).wrapping_mul(8)) + field)
}
fn recompute_third_pass(e: &mut Engine, this: Ptr, s: u32) -> u32 {
    let manager = this.addr();
    let patches_array = manager + 0xc;
    let uid_map = manager + 0x18;
    let multimap_all = s + 0x90;
    let copy = s + 0x34;
    let places = s + 0x68;
    let walk = s + 0xbc;
    e.mem.set_u32(copy, 0);
    e.mem.set_u32(copy + 4, 0);
    e.mem.set_u32(copy + 8, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00d9_ec10,
        crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
            e,
            Ptr::new(copy),
            Ptr::new(patches_array)
        )
    );
    let count = e.mem.i32(copy + 4);
    e.mem.set_u32(places, 0);
    e.mem.set_u32(places + 4, 0);
    e.mem.set_u32(places + 8, 0x8000_0000);
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(places + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(places),
                grown,
                4u32 as i32
            )
        );
    }
    let size = e.mem.i32(places + 4);
    let data = e.mem.u32(places);
    for step in 0..count.wrapping_sub(size).max(0) {
        let at = data.wrapping_add((size.wrapping_add(step) as u32).wrapping_mul(4));
        e.mem.set_u32(at, 0xffff_ffff);
    }
    e.mem.set_i32(places + 4, count);
    e.mem.set_u32(walk, 0);
    e.mem.set_u32(walk + 4, 0);
    e.mem.set_u32(walk + 8, 0x8000_0000);
    let mut counter = 0;
    if e.mem.i32(copy + 4) > 0 {
        let mut node = 0;
        loop {
            counter = typed_call!(FAMILY,0x00db_83c0, crate::havok::patching_ops::hkversionpatchmanager::the_sort_step_places_each_node_after_what_it_leads_to(e, node, Ptr::new(places), Ptr::new(multimap_all), counter, Ptr::new(walk), Ptr::new(copy)));
            node += 1;
            if node >= e.mem.i32(copy + 4) {
                break;
            }
        }
    }
    let count = e.mem.i32(copy + 4);
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(patches_array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(patches_array),
                grown,
                4u32 as i32
            )
        );
    }
    e.mem.set_i32(patches_array + 4, count);
    if e.mem.i32(copy + 4) > 0 {
        let mut index: i32 = 0;
        loop {
            let places_data = e.mem.u32(places);
            let place = e
                .mem
                .i32(places_data.wrapping_add((index as u32).wrapping_mul(4)));
            if place < 0 {
                typed_call!(
                    FAMILY,
                    0x00d9_ec10,
                    crate::havok::sdk::support_97_swaps_three_words::swaps_three_words(
                        e,
                        Ptr::new(patches_array),
                        Ptr::new(copy)
                    )
                );
                clear_array(e, walk, 4);
                clear_array(e, places, 4);
                clear_array(e, copy, 4);
                release_recompute_locals(e, s, true);
                return 1;
            }
            let copy_data = e.mem.u32(copy);
            let patch = e
                .mem
                .u32(copy_data.wrapping_add((index as u32).wrapping_mul(4)));
            let target = e.mem.u32(patches_array);
            e.mem
                .set_u32(target.wrapping_add((place as u32).wrapping_mul(4)), patch);
            index += 1;
            if index >= e.mem.i32(copy + 4) {
                break;
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00cb_1e00,
        crate::havok::dispatch_ops::hkmap::clear_keeps_only_the_not_owned_flag(
            e,
            Ptr::new(uid_map)
        )
    );
    if e.mem.i32(manager + 0x10) > 0 {
        let mut index: i32 = 0;
        loop {
            let data = e.mem.u32(patches_array);
            let patch = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.mem.u32(patch);
            if name != 0 {
                let version = e.mem.u32(patch + 8);
                let current = e.mem.u32(manager + 8);
                let uid = uid_get(e, current, name, version);
                let allocator = router_allocator(e);
                let value = i64::from(index) as u64;
                e.call(U64_MAP_INSERT, &args![uid_map, allocator, uid, value]);
            }
            index += 1;
            if index >= e.mem.i32(manager + 0x10) {
                break;
            }
        }
    }
    clear_array(e, walk, 4);
    clear_array(e, places, 4);
    clear_array(e, copy, 4);
    release_recompute_locals(e, s, true);
    0
}
fn release_recompute_locals(e: &mut Engine, frame: u32, second_pass: bool) {
    if second_pass {
        typed_call!(FAMILY,0x00db_a430, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_destructor(e, Ptr::<()>::new(frame + 0x74)));
        typed_call!(FAMILY,0x00db_a430, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_destructor(e, Ptr::<()>::new(frame + 0x90)));
        typed_call!(
            FAMILY,
            0x00d8_77d0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(
                e,
                Ptr::new(frame + 0xd8)
            )
        );
    }
    typed_call!(FAMILY,0x00db_a430, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_char_ptr_destructor(e, Ptr::<()>::new(frame + 0x4c)));
    typed_call!(
        FAMILY,
        0x00db_a3d0,
        crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_destructor(
            e,
            Ptr::<()>::new(frame + 0x18)
        )
    );
    release_u64_map(e, frame + 0x40);
}
fn uid_get(e: &mut Engine, cache: u32, name: u32, version: u32) -> u64 {
    typed_call!(FAMILY,0x00db_7d60, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_get(e, Ptr::new(cache), name, version))
}
const WORLD_CONSTRUCT: u32 = 0x00dc_8030;
fn prepare_collected_record(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: u32,
    out: Ptr,
    s: u32,
) -> Option<u32> {
    let manager = this.addr();
    let collected = s + 0x24;
    let states = s + 0x58;
    let new_classes = s + 0x48;
    let data = e.mem.u32(collected);
    let uid = u64::from(e.mem.u32(data)) | (u64::from(e.mem.u32(data + 4)) << 32);
    let index = e.mem.i32(data + 8);
    let size = e.mem.i32(collected + 4).wrapping_sub(1);
    e.mem.set_i32(collected + 4, size);
    let bytes = size.wrapping_mul(16);
    if bytes > 0 {
        let mut destination = data;
        let mut source = data + 16;
        for _ in 0..((bytes - 1) >> 3) + 1 {
            for word in 0..2 {
                let value = e.mem.u32(source + word * 4);
                e.mem.set_u32(destination + word * 4, value);
            }
            source += 8;
            destination += 8;
        }
    }
    let patches = e.mem.u32(manager + 0xc);
    let mut state = 2u32;
    if index != -1 {
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        if e.mem.u32(patch + 8) == 0xffff_ffff {
            state = 1;
        }
    }
    let allocator = router_allocator(e);
    e.call(
        U64_MAP_INSERT,
        &args![states, allocator, uid, u64::from(state)],
    );
    if index >= 0 {
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        push_back_word(e, out.addr(), patch);
        let patches = e.mem.u32(manager + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let new_name = e.mem.u32(patch + 4);
        let name = if new_name != 0 {
            new_name
        } else {
            e.mem.u32(patch)
        };
        let version = e.mem.u32(patch + 0xc);
        typed_call!(FAMILY,0x00db_94b0, crate::havok::patching_ops::hkversionpatchmanager::collecting_a_class_reaches_what_it_depends_on(e, Ptr::new(collected), name, version, world, this, Ptr::new(new_classes), Ptr::new(states)));
        return None;
    }
    let name = typed_call!(FAMILY,0x00db_7d40, crate::havok::patching_ops::hkversionpatchmanager::asks_the_class_name_function_of_the_cache(e, this, u32::from_le_bytes((uid).to_le_bytes()[..4].try_into().unwrap()), (uid >> 32) as u32));
    let version = typed_call!(FAMILY,0x00db_7c90, crate::havok::patching_ops::hkversionpatchmanager::asks_the_version_word_function_of_the_cache(e, this, u32::from_le_bytes((uid).to_le_bytes()[..4].try_into().unwrap()), (uid >> 32) as u32));
    if version == 0xffff_ffff {
        return None;
    }
    let class = e.vcall(registry, 0x10, &args![name]).u32();
    if class == 0 {
        release_prepare_locals(e, s, true);
        return Some(1);
    }
    let described = typed_call!(
        FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, Ptr::new(class))
    );
    if described == version {
        let class_name = typed_call!(
            FAMILY,
            0x00d4_6d40,
            crate::havok::reflection::hk_class_get_name(e, Ptr::new(class))
        );
        let known = typed_call!(
            FAMILY,
            0x00dc_7300,
            crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                e,
                Ptr::new(s + 0x3c),
                class_name
            )
        );
        if known == 0 {
            e.call(WORLD_WRAP_CLASS, &args![s + 0x3c, class]);
        }
        return None;
    }
    report_version_mismatch(e, s, class, name, version);
    release_prepare_locals(e, s, true);
    Some(1)
}
fn prepare_copy_missing_classes(e: &mut Engine, world: Ptr, s: u32) {
    let found = s + 0x24;
    let classes = s + 0x30;
    let by_name = s + 0x6c;
    let unused = s + 0x88;
    let valid = s + 0x13;
    e.mem.set_u32(found, 0);
    e.mem.set_u32(found + 4, 0);
    e.mem.set_u32(found + 8, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00dc_7390,
        crate::havok::hkdataobjectdict_b::hk_data_world_dict_find_all_classes(
            e,
            Ptr::new(s + 0x3c),
            found
        )
    );
    e.call(STRING_MAP_CONSTRUCT, &args![by_name, 0u32]);
    e.call(STRING_MAP_CONSTRUCT, &args![unused, 0u32]);
    let mut index: i32 = 0;
    while index < e.mem.i32(found + 4) {
        let data = e.mem.u32(found);
        let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        let name = e.vcall(class, 8, &args![]).u32();
        e.call(STRING_MAP_INSERT, &args![by_name, name, class]);
        index += 1;
    }
    let mut index: i32 = 0;
    while index < e.mem.i32(classes + 4) {
        let data = e.mem.u32(classes);
        let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
        let name = e.vcall(class, 8, &args![]).u32();
        let present = typed_call!(
            FAMILY,
            0x00d8_7800,
            crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
                e,
                Ptr::new(by_name),
                Ptr::new(name),
                0u32
            )
        );
        if present != 0 {
            let data = e.mem.u32(classes);
            let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let name = e.vcall(class, 8, &args![]).u32();
            typed_call!(
                FAMILY,
                0x00d8_7820,
                crate::havok::link_ops::hkstringmap::hk_cached_hash_map_remove(
                    e,
                    Ptr::new(by_name),
                    Ptr::new(name)
                )
            );
        }
        index += 1;
    }
    let mut iterator = typed_call!(
        FAMILY,
        0x00d8_7410,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(
            e,
            Ptr::new(by_name)
        )
    ) as u32;
    typed_call!(
        FAMILY,
        0x00d8_74b0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
            e,
            Ptr::new(by_name),
            Ptr::new(valid),
            iterator as i32
        )
    );
    while e.mem.u8(valid) != 0 {
        let class = typed_call!(
            FAMILY,
            0x00d8_7440,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                e,
                Ptr::new(by_name),
                iterator as i32
            )
        );
        let name = e.vcall(class, 8, &args![]).u32();
        e.call(WORLD_COPY_CLASS_FROM_WORLD, &args![world, name, s + 0x3c]);
        iterator = typed_call!(
            FAMILY,
            0x00d8_7480,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(
                e,
                Ptr::new(by_name),
                iterator as i32
            )
        ) as u32;
        typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                Ptr::new(by_name),
                Ptr::new(valid),
                iterator as i32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(unused))
    );
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(by_name))
    );
    clear_array(e, found, 4);
}
fn prepare_undo_patch(e: &mut Engine, patch: u32, s: u32) {
    let class = s + 0x20;
    let scratch = s + 0x3c;
    let old_name = e.mem.u32(patch);
    let new_name = e.mem.u32(patch + 4);
    let name = if new_name != 0 { new_name } else { old_name };
    let found = typed_call!(
        FAMILY,
        0x00dc_7300,
        crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(e, Ptr::new(scratch), name)
    );
    typed_call!(
        FAMILY,
        0x00db_a650,
        crate::havok::hkdataobject_a::hk_data_class_constructor(e, Ptr::new(class), found)
    );
    if typed_call!(
        FAMILY,
        0x00db_a670,
        crate::havok::hkdataobject_a::hk_data_class_is_null(e, Ptr::new(class))
    ) {
        let info = s + 0x88;
        e.mem.set_u32(info + 0xc, 0);
        e.mem.set_u32(info + 0x10, 0);
        e.mem.set_u32(info + 0x14, 0x8000_0000);
        e.mem.set_u32(info, name);
        let version = e.mem.u32(patch + 8);
        e.mem.set_u32(info + 4, version);
        e.mem.set_u32(info + 8, 0);
        let created = e.call(WORLD_CREATE_CLASS, &args![scratch, info]).u32();
        typed_call!(
            FAMILY,
            0x00db_a650,
            crate::havok::hkdataobject_a::hk_data_class_constructor(e, Ptr::new(s + 0x84), created)
        );
        let impl_word = e.mem.u32(s + 0x84);
        e.mem.set_u32(class, impl_word);
        typed_call!(
            FAMILY,
            0x00db_a660,
            crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(s + 0x84))
        );
        clear_array(e, info + 0xc, 16);
    }
    let mut entry_index = e.mem.i32(patch + 0x14).wrapping_sub(1);
    while entry_index >= 0 {
        let entries = e.mem.u32(patch + 0x10);
        let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
        let tag = e.mem.u32(entry);
        let record = e.mem.u32(entry + 4);
        match tag {
            3 => {
                let from = e.mem.u32(record);
                let to = e.mem.u32(record + 4);
                e.call(WORLD_RENAME_MEMBER, &args![scratch, class, to, from]);
            }
            2 => {
                let words: [u32; 4] = std::array::from_fn(|i| {
                    e.mem
                        .u32(record + 4 * u32::try_from(i).expect("index fits in a game word"))
                });
                e.call(
                    WORLD_ADD_MEMBER,
                    &args![scratch, class, words[0], words[1], words[2], words[3]],
                );
            }
            1 => {
                let member = e.mem.u32(record);
                e.call(WORLD_REMOVE_MEMBER, &args![scratch, class, member]);
            }
            6 => {
                let depended = e.mem.u32(record);
                let known = typed_call!(
                    FAMILY,
                    0x00dc_7300,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                        e,
                        Ptr::new(scratch),
                        depended
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a650,
                    crate::havok::hkdataobject_a::hk_data_class_constructor(
                        e,
                        Ptr::new(s + 0x54),
                        known
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00db_a660,
                    crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(s + 0x54))
                );
            }
            7 => {
                let parent_name = e.mem.u32(record);
                if parent_name != 0 {
                    let known = typed_call!(
                        FAMILY,
                        0x00dc_7300,
                        crate::havok::hkdataobjectdict_k::hk_data_world_dict_find_class(
                            e,
                            Ptr::new(scratch),
                            parent_name
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00db_a650,
                        crate::havok::hkdataobject_a::hk_data_class_constructor(
                            e,
                            Ptr::new(s + 0x7c),
                            known
                        )
                    );
                    e.call(WORLD_SET_CLASS_PARENT, &args![scratch, class, s + 0x7c]);
                    typed_call!(
                        FAMILY,
                        0x00db_a660,
                        crate::havok::hkdataobject_a::hk_data_class_destructor(
                            e,
                            Ptr::new(s + 0x7c)
                        )
                    );
                } else {
                    typed_call!(
                        FAMILY,
                        0x00db_a650,
                        crate::havok::hkdataobject_a::hk_data_class_constructor(
                            e,
                            Ptr::new(s + 0x80),
                            0u32
                        )
                    );
                    e.call(WORLD_SET_CLASS_PARENT, &args![scratch, class, s + 0x80]);
                    typed_call!(
                        FAMILY,
                        0x00db_a660,
                        crate::havok::hkdataobject_a::hk_data_class_destructor(
                            e,
                            Ptr::new(s + 0x80)
                        )
                    );
                }
            }
            _ => {}
        }
        entry_index -= 1;
    }
    if e.mem.u32(patch + 8) == 0xffff_ffff {
        e.call(WORLD_REMOVE_CLASS, &args![scratch, class]);
    } else {
        if name != old_name {
            typed_call!(
                FAMILY,
                0x00dc_7320,
                crate::havok::hkdataobjectdict_k::hk_data_world_dict_rename_class(
                    e,
                    Ptr::new(scratch),
                    class,
                    old_name
                )
            );
        }
        let version = e.mem.u32(patch + 8);
        typed_call!(
            FAMILY,
            0x00dc_72e0,
            crate::havok::hkdataobjectdict_d::set_class_version(
                e,
                Ptr::new(scratch),
                class,
                version as i32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00db_a660,
        crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class))
    );
}
fn release_prepare_locals(e: &mut Engine, frame: u32, with_collected: bool) {
    if with_collected {
        clear_array(e, frame + 0x24, 16);
    }
    release_u64_map(e, frame + 0x48);
    release_u64_map(e, frame + 0x58);
    typed_call!(
        FAMILY,
        0x00dc_8080,
        crate::havok::hkdataobjectdict_k::hk_data_world_dict_destruct(e, Ptr::new(frame + 0x3c))
    );
    clear_array(e, frame + 0x14, 8);
    clear_array(e, frame + 0x30, 4);
}
const WORLD_COPY_CLASS_FROM_WORLD: u32 = 0x00dc_85a0;
const WORLD_CREATE_CLASS: u32 = 0x00dc_80c0;
const WORLD_WRAP_CLASS: u32 = 0x00dc_8270;
fn report_version_mismatch(e: &mut Engine, frame: u32, class: u32, name: u32, version: u32) {
    let stream = frame + 0x6c;
    let buffer = frame + 0xa0;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    let to = typed_call!(
        FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, Ptr::new(class))
    );
    let found = typed_call!(
        FAMILY,
        0x00d4_7120,
        crate::havok::fields::hk_class_get_described_version(e, Ptr::new(class))
    );
    let mut out = append_text(e, stream, 0x010d_6168);
    out = append_text(e, out, name);
    out = append_text(e, out, 0x010d_6178);
    out = append_int(e, out, found);
    out = append_text(e, out, 0x010d_6188);
    out = append_int(e, out, version);
    out = append_text(e, out, 0x010d_61a0);
    out = append_text(e, out, name);
    out = append_text(e, out, 0x010d_61e4);
    out = append_int(e, out, version);
    out = append_text(e, out, 0x010d_61f4);
    out = append_int(e, out, to);
    out = append_text(e, out, 0x010d_61fc);
    out = append_int(e, out, version);
    append_text(e, out, 0x010d_6234);
    let handler = e.mem.u32(0x0126_8360);
    e.vcall(
        handler,
        0xc,
        &args![1u32, 0x3f79_ddb1u32, buffer, 0x010d_6144u32, 0x2feu32],
    );
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
fn append_int(e: &mut Engine, stream: u32, value: u32) -> u32 {
    e.call(OSTREAM_APPEND_INT, &args![stream, value]).u32()
}
fn append_text(e: &mut Engine, stream: u32, text: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(text)
        )
    )
    .addr()
}
const OSTREAM_APPEND_INT: u32 = 0x00cc_0280;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00db7c90
pub fn asks_the_version_word_function_of_the_cache(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u32 {
    let cache = e.mem.u32(this.addr() + 8);
    typed_call!(
        FAMILY,
        0x00db_7c70,
        crate::havok::fields::object_pass_through_ov3(e, Ptr::new(cache), first, second)
    )
}

// Typed from 00db7d00
pub fn interns_a_string_once(e: &mut Engine, this: Ptr, text: u32) -> u32 {
    if text == 0 {
        return 0;
    }
    let map = this.addr() + 0x1c;
    let mut interned = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(map),
            Ptr::new(text),
            0u32
        )
    );
    if interned == 0 {
        interned = typed_call!(
            FAMILY,
            0x00cb_1410,
            crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, text)
        );
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    interned
}

// Typed from 00db7d40
pub fn asks_the_class_name_function_of_the_cache(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u32 {
    let cache = e.mem.u32(this.addr() + 8);
    typed_call!(
        FAMILY,
        0x00db_7cf0,
        crate::havok::scalar::read_patch_entry(e, cache, first, second)
    )
}

// Typed from 00db7d60
pub fn hk_version_patch_manager_uid_from_class_version_get(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    version: u32,
) -> u64 {
    let base = this.addr();
    let interned = typed_call!(
        FAMILY,
        0x00db_7d00,
        crate::havok::patching_ops::hkversionpatchmanager::interns_a_string_once(e, this, name)
    );
    let size = e.mem.u32(base + 0x14);
    let index = typed_call!(FAMILY,0x00d8_7600, crate::havok::link_ops::hkstringmap::find_or_insert_returns_the_stored_value_or_inserts_the_given_one(e, this.cast(), Ptr::new(interned), size));
    if index == e.mem.u32(base + 0x14) {
        push_back_word(e, base + 0x10, interned);
    }
    (u64::from(version) << 32) | u64::from(index)
}

// Typed from 00db7dd0
pub fn hk_version_patch_manager_get_uid(e: &mut Engine, this: Ptr, name: u32, version: u32) -> u64 {
    let cache = e.mem.u32(this.addr() + 8);
    typed_call!(FAMILY,0x00db_7d60, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_get(e, Ptr::new(cache), name, version))
}

// Typed from 00db7de0
pub fn hk_version_patch_manager_find_last_patch_index_for_uid(
    e: &mut Engine,
    this: Ptr,
    uid: u64,
    flag: u32,
) -> i32 {
    let base = this.addr();
    let mut index = map_index(e, base + 0x18, uid, u64::MAX);
    while index != -1 {
        let patches = e.mem.u32(base + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let new_version = e.mem.u32(patch + 0xc);
        if new_version == 0xffff_ffff {
            return index;
        }
        if flag == 0 {
            let new_name = e.mem.u32(patch + 4);
            if new_name != 0 {
                let old_name = e.mem.u32(patch);
                if typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        Ptr::new(old_name),
                        Ptr::new(new_name)
                    )
                ) != 0
                {
                    return index;
                }
            }
        }
        let new_name = e.mem.u32(patch + 4);
        let cache = e.mem.u32(base + 8);
        let next = typed_call!(FAMILY,0x00db_7d60, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_get(e, Ptr::new(cache), new_name, new_version));
        index = map_index(e, base + 0x18, next, u64::MAX);
    }
    -1
}

// Typed from 00db7e70
pub fn walks_the_multimap(
    e: &mut Engine,
    target: u32,
    node: u32,
    multimap: Ptr,
    visited: Ptr,
) -> u32 {
    visit_walks_the_multimap(e, target, node, multimap, visited)
}

fn visit_walks_the_multimap(
    e: &mut Engine,
    target: u32,
    node: u32,
    multimap: Ptr,
    visited: Ptr,
) -> u32 {
    let map = visited.addr();
    let key_index = typed_call!(
        FAMILY,
        0x00cb_18f0,
        crate::havok::group_ops::hkmap::hk_map_base_u32_find_key(e, Ptr::new(map), node)
    ) as i32;
    if key_index <= e.mem.i32(map + 8) {
        return 0;
    }
    let allocator = router_allocator(e);
    e.call(MAP_INSERT, &args![map, allocator, node, 0u32]);
    let mut link = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap.addr(), node)
    );
    while link != -1 {
        let entries = e.mem.u32(multimap.addr());
        let entry = entries.wrapping_add((link as u32).wrapping_mul(8));
        let child = e.mem.u32(entry);
        if target == child {
            return 1;
        }
        if visit_walks_the_multimap(e, target, child, multimap, visited) != 0 {
            return 1;
        }
        let entries = e.mem.u32(multimap.addr());
        link = e
            .mem
            .i32(entries.wrapping_add((link as u32).wrapping_mul(8)) + 4);
    }
    0
}

// Typed from 00db7f50
pub fn hk_version_patch_manager_uid_from_class_version_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let map = base + 0x1c;
    e.with_stack(4, |e, valid| {
        let mut iterator = typed_call!(
            FAMILY,
            0x00d8_7410,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_iterator(
                e,
                Ptr::new(map)
            )
        ) as u32;
        typed_call!(
            FAMILY,
            0x00d8_74b0,
            crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                e,
                Ptr::new(map),
                valid,
                iterator as i32
            )
        );
        while e.mem.u8(valid.addr()) != 0 {
            let value = typed_call!(
                FAMILY,
                0x00d8_7440,
                crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_value(
                    e,
                    Ptr::new(map),
                    iterator as i32
                )
            );
            let allocator = router_allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                    e, allocator, value
                )
            );
            iterator = typed_call!(
                FAMILY,
                0x00d8_7480,
                crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_get_next(
                    e,
                    Ptr::new(map),
                    iterator as i32
                )
            ) as u32;
            typed_call!(
                FAMILY,
                0x00d8_74b0,
                crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_is_valid(
                    e,
                    Ptr::new(map),
                    valid,
                    iterator as i32
                )
            );
        }
    });
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, Ptr::new(map))
    );
    clear_array(e, base + 0x10, 4);
    typed_call!(
        FAMILY,
        0x00d8_77d0,
        crate::havok::dispatch_ops::hkstringmap::hk_cached_hash_map_dtor(e, this.cast())
    );
}

// Typed from 00db8000
pub fn apply_patches_finally(e: &mut Engine, world: Ptr, patches: Ptr) -> u32 {
    let world_address = world.addr();
    e.with_stack(0x68, |e, frame| {
        let s = frame.addr();
        let class = s + 0xc;
        let mut patch_index = 0;
        while patch_index < e.mem.i32(patches.addr() + 4) {
            let data = e.mem.u32(patches.addr());
            let patch = e
                .mem
                .u32(data.wrapping_add((patch_index as u32).wrapping_mul(4)));
            let old_name = e.mem.u32(patch);
            let name = if old_name != 0 {
                old_name
            } else {
                e.mem.u32(patch + 4)
            };
            e.mem.set_u32(s + 0x10, name);
            if e.mem.u32(patch + 8) == 0xffff_ffff {
                let info = s + 0x48;
                e.mem.set_u32(info, name);
                e.mem.set_u32(info + 4, e.mem.u32(patch + 0xc));
                e.mem.set_u32(info + 8, 0);
                e.mem.set_u32(info + 0xc, 0);
                e.mem.set_u32(info + 0x10, 0);
                e.mem.set_u32(info + 0x14, 0x8000_0000);
                let existing = e.vcall(world_address, 0x24, &args![name]).u32();
                if existing != 0 {
                    clear_array(e, info + 0xc, 16);
                    return 1;
                }
                e.vcall(world_address, 0xc, &args![info]);
                clear_array(e, info + 0xc, 16);
            }
            let found = e.vcall(world_address, 0x24, &args![name]).u32();
            typed_call!(
                FAMILY,
                0x00db_a650,
                crate::havok::hkdataobject_a::hk_data_class_constructor(e, Ptr::new(class), found)
            );
            let new_name = e.mem.u32(patch + 4);
            let old_name = e.mem.u32(patch);
            if old_name != 0
                && new_name != 0
                && typed_call!(
                    FAMILY,
                    0x00cb_0fa0,
                    crate::havok::dispatch_ops::hkstring::hk_string_str_cmp(
                        e,
                        Ptr::new(old_name),
                        Ptr::new(new_name)
                    )
                ) != 0
            {
                typed_call!(
                    FAMILY,
                    0x00dc_7320,
                    crate::havok::hkdataobjectdict_k::hk_data_world_dict_rename_class(
                        e, world, class, new_name
                    )
                );
            }
            let mut entry_index = 0;
            while entry_index < e.mem.i32(patch + 0x14) {
                let entries = e.mem.u32(patch + 0x10);
                let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
                let tag = e.mem.u32(entry);
                let record = e.mem.u32(entry + 4);
                match tag {
                    3 => {
                        let from = e.mem.u32(record);
                        let to = e.mem.u32(record + 4);
                        e.call(WORLD_RENAME_MEMBER, &args![world, class, from, to]);
                    }
                    1 => {
                        let words: [u32; 4] = std::array::from_fn(|i| {
                            e.mem.u32(
                                record + 4 * u32::try_from(i).expect("index fits in a game word"),
                            )
                        });
                        e.call(
                            WORLD_ADD_MEMBER,
                            &args![world, class, words[0], words[1], words[2], words[3]],
                        );
                    }
                    2 => {
                        let member = e.mem.u32(record);
                        e.call(WORLD_REMOVE_MEMBER, &args![world, class, member]);
                    }
                    4 => {
                        let function = e.mem.u32(record + 4);
                        let objects = s + 0x30;
                        e.mem.set_u32(objects, 0);
                        e.mem.set_u32(objects + 4, 0);
                        e.mem.set_u32(objects + 8, 0x8000_0000);
                        typed_call!(
                            FAMILY,
                            0x00dc_73c0,
                            crate::havok::hkdataobjectdict_d::find_objects_by_base_class(
                                e, world, name, objects
                            )
                        );
                        let mut index = 0;
                        while index < e.mem.i32(objects + 4) {
                            let list = e.mem.u32(objects);
                            let object =
                                e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                            typed_call!(
                                FAMILY,
                                0x00db_a760,
                                crate::havok::hkdataobject_a::hk_data_object_constructor(
                                    e,
                                    Ptr::new(s + 0x18),
                                    object
                                )
                            );
                            e.call(function, &args![s + 0x18]);
                            typed_call!(
                                FAMILY,
                                0x00db_a7f0,
                                crate::havok::hkdataobject_a::hk_data_object_destructor(
                                    e,
                                    Ptr::new(s + 0x18)
                                )
                            );
                            index += 1;
                        }
                        clear_array(e, objects, 4);
                    }
                    5 => {
                        let target_name = e.mem.u32(record);
                        let target = e.vcall(world_address, 0x24, &args![target_name]).u32();
                        typed_call!(
                            FAMILY,
                            0x00db_a650,
                            crate::havok::hkdataobject_a::hk_data_class_constructor(
                                e,
                                Ptr::new(s + 0x24),
                                target
                            )
                        );
                        let objects = s + 0x3c;
                        e.mem.set_u32(objects, 0);
                        e.mem.set_u32(objects + 4, 0);
                        e.mem.set_u32(objects + 8, 0x8000_0000);
                        typed_call!(
                            FAMILY,
                            0x00dc_73a0,
                            crate::havok::hkdataobjectdict_d::find_objects_by_exact_class(
                                e, world, name, objects
                            )
                        );
                        let mut index = 0;
                        while index < e.mem.i32(objects + 4) {
                            let list = e.mem.u32(objects);
                            let object =
                                e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
                            typed_call!(
                                FAMILY,
                                0x00db_a760,
                                crate::havok::hkdataobject_a::hk_data_object_constructor(
                                    e,
                                    Ptr::new(s + 0x20),
                                    object
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00dc_7dc0,
                                crate::havok::hkdataobjectdict_d::cast_object(
                                    e,
                                    world,
                                    s + 0x20,
                                    s + 0x24
                                )
                            );
                            typed_call!(
                                FAMILY,
                                0x00db_a7f0,
                                crate::havok::hkdataobject_a::hk_data_object_destructor(
                                    e,
                                    Ptr::new(s + 0x20)
                                )
                            );
                            index += 1;
                        }
                        clear_array(e, objects, 4);
                        typed_call!(
                            FAMILY,
                            0x00db_a660,
                            crate::havok::hkdataobject_a::hk_data_class_destructor(
                                e,
                                Ptr::new(s + 0x24)
                            )
                        );
                    }
                    7 => {
                        let parent_name = e.mem.u32(record + 4);
                        let parent = if parent_name != 0 {
                            e.vcall(world_address, 0x24, &args![parent_name]).u32()
                        } else {
                            0
                        };
                        typed_call!(
                            FAMILY,
                            0x00db_a650,
                            crate::havok::hkdataobject_a::hk_data_class_constructor(
                                e,
                                Ptr::new(s + 0x1c),
                                parent
                            )
                        );
                        e.call(WORLD_SET_CLASS_PARENT, &args![world, class, s + 0x1c]);
                        typed_call!(
                            FAMILY,
                            0x00db_a660,
                            crate::havok::hkdataobject_a::hk_data_class_destructor(
                                e,
                                Ptr::new(s + 0x1c)
                            )
                        );
                    }
                    _ => {}
                }
                entry_index += 1;
            }
            let new_version = e.mem.u32(patch + 0xc);
            let old_version = e.mem.u32(patch + 8);
            if new_version == 0xffff_ffff {
                e.call(WORLD_REMOVE_CLASS, &args![world, class]);
            } else if old_version != 0xffff_ffff && old_version != new_version {
                typed_call!(
                    FAMILY,
                    0x00dc_72e0,
                    crate::havok::hkdataobjectdict_d::set_class_version(
                        e,
                        world,
                        class,
                        new_version as i32
                    )
                );
            }
            typed_call!(
                FAMILY,
                0x00db_a660,
                crate::havok::hkdataobject_a::hk_data_class_destructor(e, Ptr::new(class))
            );
            patch_index += 1;
        }
        0
    })
}

// Typed from 00db83c0
pub fn the_sort_step_places_each_node_after_what_it_leads_to(
    e: &mut Engine,
    node: i32,
    state: Ptr,
    multimap: Ptr,
    count: i32,
    stack: Ptr,
    carried: Ptr,
) -> i32 {
    visit_the_sort_step_places_each_node_after_what_it_leads_to(
        e, node, state, multimap, count, stack, carried,
    )
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_the_sort_step_places_each_node_after_what_it_leads_to(
    e: &mut Engine,
    node: i32,
    state: Ptr,
    multimap: Ptr,
    count: i32,
    stack: Ptr,
    carried: Ptr,
) -> i32 {
    let node_slot = |e: &Engine, node: i32| {
        e.mem
            .u32(state.addr())
            .wrapping_add((node as u32).wrapping_mul(4))
    };
    let slot = node_slot(e, node);
    if e.mem.i32(slot) != -1 {
        return count;
    }
    e.mem.set_i32(slot, -2);
    push_back_word(e, stack.addr(), node as u32);
    let mut count = count;
    let mut link = typed_call!(
        FAMILY,
        0x00dc_8e30,
        crate::havok::hkdataobjectdict_h::fn_00dc8e30(e, multimap.addr(), node as u32)
    );
    while link != -1 {
        let entries = e.mem.u32(multimap.addr());
        let child = e
            .mem
            .i32(entries.wrapping_add((link as u32).wrapping_mul(8)));
        let child_state = e.mem.i32(node_slot(e, child));
        if child_state == -2 {
            push_back_word(e, stack.addr(), child as u32);
            e.with_stack(0x8c, |e, buffer| {
                typed_call!(FAMILY,0x00cb_bd80, crate::havok::group_ops::hkbasesystem::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(e, buffer.addr()));
                let size = e.mem.u32(stack.addr() + 4);
                e.mem.set_u32(stack.addr() + 4, size.wrapping_sub(1));
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let other = e.mem.u32(router + 0xc);
                let capacity = e.mem.u32(buffer.addr() + 8);
                e.mem.set_u32(buffer.addr() + 4, 0);
                if capacity & 0x8000_0000 == 0 {
                    let data = e.mem.u32(buffer.addr());
                    e.vcall(other, 0x10, &args![data, capacity & 0x3fff_ffff]);
                }
            });
        } else if child_state == -1 {
            count = visit_the_sort_step_places_each_node_after_what_it_leads_to(
                e, child, state, multimap, count, stack, carried,
            );
        }
        let entries = e.mem.u32(multimap.addr());
        link = e
            .mem
            .i32(entries.wrapping_add((link as u32).wrapping_mul(8)) + 4);
    }
    let size = e.mem.u32(stack.addr() + 4);
    e.mem.set_u32(stack.addr() + 4, size.wrapping_sub(1));
    let slot = node_slot(e, node);
    e.mem.set_i32(slot, count);
    count.wrapping_add(1)
}

// Typed from 00db85e0
pub fn hk_version_patch_manager_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let cache = e.mem.u32(base + 8);
    e.mem.set_u32(base, 0x010d_6138);
    if cache != 0 {
        typed_call!(FAMILY,0x00db_7f50, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_uid_from_class_version_destructor(e, Ptr::new(cache)));
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![cache, 0x2cu32]);
    }
    release_u64_map(e, base + 0x18);
    clear_array(e, base + 0xc, 4);
    e.mem.set_u32(base, 0x0102_e388);
}

// Typed from 00db8670
pub fn hk_version_patch_manager_recompute_patch_dependencies(e: &mut Engine, this: Ptr) -> u32 {
    let manager = this.addr();
    e.with_stack(0xe8, |e, frame| {
        let s = frame.addr();
        let map_a = s + 0x40;
        let multimap_u64 = s + 0x18;
        let multimap_names = s + 0x4c;
        let uid_map = manager + 0x18;
        init_map(e, map_a, U64_MAP_RESERVE);
        init_multimap(e, multimap_u64, U64_MAP_RESERVE);
        let cache = e.mem.u32(manager + 8);
        init_multimap(e, multimap_names, MAP_RESERVE);
        typed_call!(
            FAMILY,
            0x00cb_1e00,
            crate::havok::dispatch_ops::hkmap::clear_keeps_only_the_not_owned_flag(
                e,
                Ptr::new(uid_map)
            )
        );
        if let Some(result) = recompute_first_pass(e, manager, s, cache) {
            return result;
        }
        recompute_second_pass(e, this, s, cache)
    })
}

// Typed from 00db94b0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn collecting_a_class_reaches_what_it_depends_on(
    e: &mut Engine,
    collected: Ptr,
    name: u32,
    version: u32,
    world: Ptr,
    manager: Ptr,
    new_classes: Ptr,
    states: Ptr,
) {
    visit_collecting_a_class_reaches_what_it_depends_on(
        e,
        collected,
        name,
        version,
        world,
        manager,
        new_classes,
        states,
    )
}

#[allow(clippy::too_many_arguments)] // Registered argument list.
fn visit_collecting_a_class_reaches_what_it_depends_on(
    e: &mut Engine,
    collected: Ptr,
    name: u32,
    version: u32,
    world: Ptr,
    manager: Ptr,
    new_classes: Ptr,
    states: Ptr,
) {
    let uid = typed_call!(
        FAMILY,
        0x00db_7dd0,
        crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_get_uid(
            e, manager, name, version
        )
    );
    let class = e.vcall(world.addr(), 0x24, &args![name]).u32();
    let mut index = -1;
    if class == 0 || e.vcall(class, 0xc, &args![]).u32() != version {
        index = map_index(e, new_classes.addr(), uid, u64::MAX);
    }
    let state = map_index(e, states.addr(), uid, 0);
    if index == -1 || state == 1 {
        index = map_index(e, manager.addr() + 0x18, uid, u64::MAX);
    }
    if state != 2 {
        e.with_stack(0x10, |e, record| {
            e.mem.set_u32(
                record.addr(),
                u32::from_le_bytes((uid).to_le_bytes()[..4].try_into().unwrap()),
            );
            e.mem.set_u32(record.addr() + 4, (uid >> 32) as u32);
            e.mem.set_i32(record.addr() + 8, index);
            if !e.call(0x00db_a230, &args![collected, record]).bool() {
                typed_call!(
                    FAMILY,
                    0x00db_a4d0,
                    crate::havok::patching_ops::hkversionpatchmanager::inserts_a_record_in_order(
                        e, collected, record
                    )
                );
            }
        });
    }
    if index >= 0 {
        let patches = e.mem.u32(manager.addr() + 0xc);
        let patch = e
            .mem
            .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
        let mut entry_index = e.mem.i32(patch + 0x14) - 1;
        while entry_index >= 0 {
            let entries = e.mem.u32(patch + 0x10);
            let entry = entries.wrapping_add((entry_index as u32).wrapping_mul(8));
            if e.mem.u32(entry) == 6 {
                let dependency = e.mem.u32(entry + 4);
                let dependency_name = e.mem.u32(dependency);
                let dependency_version = e.mem.u32(dependency + 4);
                visit_collecting_a_class_reaches_what_it_depends_on(
                    e,
                    collected,
                    dependency_name,
                    dependency_version,
                    world,
                    manager,
                    new_classes,
                    states,
                );
            }
            entry_index -= 1;
        }
    }
}

// Typed from 00db95c0
pub fn hk_version_patch_manager_prepare_patches(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: Ptr,
    out: Ptr,
) -> u32 {
    let manager = this.addr();
    e.with_stack(0x2a0, |e, frame| {
        let s = frame.addr();
        let classes = s + 0x30;
        let pairs = s + 0x14;
        let collected = s + 0x24;
        let new_classes = s + 0x48;
        let states = s + 0x58;
        e.mem.set_u32(classes, 0);
        e.mem.set_u32(classes + 4, 0);
        e.mem.set_u32(classes + 8, 0x8000_0000);
        e.vcall(world.addr(), 0x20, &args![classes]);
        let count = e.mem.i32(classes + 4);
        e.mem.set_u32(pairs, 0);
        e.mem.set_u32(pairs + 4, 0);
        e.mem.set_u32(pairs + 8, 0x8000_0000);
        let allocator = router_allocator(e);
        let capacity = (e.mem.u32(pairs + 8) & 0x3fff_ffff) as i32;
        if capacity < count {
            typed_call!(FAMILY,0x00c9_08c0, crate::havok::world::reserve(e, Ptr::new(allocator), Ptr::new(pairs), count, 8u32 as i32));
        }
        let mut index: i32 = 0;
        if e.mem.i32(classes + 4) > 0 {
            loop {
                let data = e.mem.u32(classes);
                let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                let name = e.vcall(class, 8, &args![]).u32();
                let data = e.mem.u32(classes);
                let class = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
                let version = e.vcall(class, 0xc, &args![]).u32();
                let pair_data = e.mem.u32(pairs);
                let size = e.mem.u32(pairs + 4);
                let slot = pair_data.wrapping_add(size.wrapping_mul(8));
                if slot != 0 {
                    e.mem.set_u32(slot, name);
                    e.mem.set_u32(slot + 4, version);
                }
                e.mem.set_u32(pairs + 4, size.wrapping_add(1));
                index += 1;
                if index >= e.mem.i32(classes + 4) {
                    break;
                }
            }
        }
        e.call(WORLD_CONSTRUCT, &args![s + 0x3c]);
        init_map(e, states, U64_MAP_RESERVE);
        init_map(e, new_classes, U64_MAP_RESERVE);
        let mut index: i32 = 0;
        if e.mem.i32(manager + 0x10) > 0 {
            loop {
                let patches = e.mem.u32(manager + 0xc);
                let patch = e
                    .mem
                    .u32(patches.wrapping_add((index as u32).wrapping_mul(4)));
                if e.call(0x00db_7cb0, &args![patch]).u32() == 0 {
                    release_prepare_locals(e, s, false);
                    return 1;
                }
                if e.mem.u32(patch + 8) == 0xffff_ffff {
                    let cache = e.mem.u32(manager + 8);
                    let new_name = e.mem.u32(patch + 4);
                    let new_version = e.mem.u32(patch + 0xc);
                    let uid = uid_get(e, cache, new_name, new_version);
                    let found = e.call(U64_MAP_FIND_KEY, &args![new_classes, uid]).i32();
                    if found <= e.mem.i32(new_classes + 8) {
                        release_prepare_locals(e, s, false);
                        return 1;
                    }
                    let allocator = router_allocator(e);
                    let value = i64::from(index) as u64;
                    e.call(U64_MAP_INSERT, &args![new_classes, allocator, uid, value]);
                }
                index += 1;
                if index >= e.mem.i32(manager + 0x10) {
                    break;
                }
            }
        }
        e.mem.set_u32(out.addr() + 4, 0);
        e.mem.set_u32(collected, 0);
        e.mem.set_u32(collected + 4, 0);
        e.mem.set_u32(collected + 8, 0x8000_0000);
        if e.mem.i32(pairs + 4) > 0 {
            let mut index: i32 = 0;
            loop {
                let data = e.mem.u32(pairs);
                let entry = data.wrapping_add((index as u32).wrapping_mul(8));
                let name = e.mem.u32(entry);
                let version = e.mem.u32(entry + 4);
                typed_call!(FAMILY,0x00db_94b0, crate::havok::patching_ops::hkversionpatchmanager::collecting_a_class_reaches_what_it_depends_on(e, Ptr::new(collected), name, version, world, this, Ptr::new(new_classes), Ptr::new(states)));
                index += 1;
                if index >= e.mem.i32(pairs + 4) {
                    break;
                }
            }
            while e.mem.u32(collected + 4) != 0 {
                if let Some(result) =
                    prepare_collected_record(e, this, world, registry.addr(), out, s)
                {
                    return result;
                }
            }
        }
        clear_array(e, collected, 16);
        let mut undo = e.mem.i32(out.addr() + 4).wrapping_sub(1);
        while undo >= 0 {
            let data = e.mem.u32(out.addr());
            let patch = e.mem.u32(data.wrapping_add((undo as u32).wrapping_mul(4)));
            prepare_undo_patch(e, patch, s);
            undo -= 1;
        }
        prepare_copy_missing_classes(e, world, s);
        release_prepare_locals(e, s, false);
        0
    })
}

// Typed from 00dba0d0
pub fn hk_version_patch_manager_apply_patches(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    registry: Ptr,
) -> u32 {
    let base = this.addr();
    let mut registry = registry.addr();
    if registry == 0 {
        let object = e.mem.u32(0x0126_8b08);
        registry = e.vcall(object, 0x10, &args![]).u32();
    }
    e.call(ADD_REFERENCE, &args![registry]);
    if e.mem.u32(base + 0x1c) & 0x7fff_ffff == 0 && e.mem.u32(base + 0x10) != 0 {
        let result = typed_call!(FAMILY,0x00db_8670, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_recompute_patch_dependencies(e, this));
        if result == 1 {
            return 1;
        }
    }
    e.with_stack(0xc, |e, patches| {
        e.mem.set_u32(patches.addr(), 0);
        e.mem.set_u32(patches.addr() + 4, 0);
        e.mem.set_u32(patches.addr() + 8, 0x8000_0000);
        let mut result =
            typed_call!(FAMILY,0x00db_95c0, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_prepare_patches(e, this, world, Ptr::new(registry), patches));
        if result == 0 {
            result = typed_call!(FAMILY,0x00db_8000, crate::havok::patching_ops::hkversionpatchmanager::apply_patches_finally(e, world, patches));
        }
        e.call(REMOVE_REFERENCE, &args![registry]);
        clear_array(e, patches.addr(), 4);
        result
    })
}

// Typed from 00dba1a0
pub fn hk_version_patch_manager_apply_patches_debug(e: &mut Engine, this: Ptr, world: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u32(base + 0x1c) & 0x7fff_ffff == 0 && e.mem.u32(base + 0x10) != 0 {
        let result = typed_call!(FAMILY,0x00db_8670, crate::havok::patching_ops::hkversionpatchmanager::hk_version_patch_manager_recompute_patch_dependencies(e, this));
        if result == 1 {
            return 1;
        }
    }
    typed_call!(
        FAMILY,
        0x00db_8000,
        crate::havok::patching_ops::hkversionpatchmanager::apply_patches_finally(
            e,
            world,
            Ptr::<()>::new(base + 0xc)
        )
    )
}

// Typed from 00dba210
pub fn reads_the_chain_head(e: &mut Engine, this: Ptr, uid: u64) -> i32 {
    map_index(e, this.addr() + 0xc, uid, u64::MAX)
}

// Typed from 00dba270
pub fn splices_records(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    delete_count: i32,
    source: u32,
    insert_count: i32,
) {
    let base = this.addr();
    let size = e.mem.i32(base + 4);
    let tail = size.wrapping_sub(index).wrapping_sub(delete_count);
    let new_size = size.wrapping_sub(delete_count).wrapping_add(insert_count);
    let capacity = (e.mem.u32(base + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let grown = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(e, Ptr::new(allocator), this, grown, 16u32 as i32)
        );
    }
    let data = e.mem.u32(base);
    let destination = data.wrapping_add(index.wrapping_add(insert_count).wrapping_mul(16) as u32);
    let moved_from = data.wrapping_add(index.wrapping_add(delete_count).wrapping_mul(16) as u32);
    typed_call!(
        FAMILY,
        0x00d2_cc70,
        crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(
            e,
            destination,
            moved_from,
            tail.wrapping_mul(16) as u32
        )
    );
    let mut entry = e.mem.u32(base).wrapping_add(index.wrapping_mul(16) as u32);
    let mut from = source;
    let mut remaining = insert_count;
    while remaining > 0 {
        if entry != 0 {
            for word in 0..4 {
                let value = e.mem.u32(from.wrapping_add(word * 4));
                e.mem.set_u32(entry.wrapping_add(word * 4), value);
            }
        }
        entry = entry.wrapping_add(16);
        from = from.wrapping_add(16);
        remaining -= 1;
    }
    e.mem.set_i32(base + 4, new_size);
}

// Typed from 00dba320
pub fn inserts_records_without_deleting(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    source: u32,
    count: i32,
) {
    typed_call!(
        FAMILY,
        0x00db_a270,
        crate::havok::patching_ops::hkversionpatchmanager::splices_records(
            e, this, allocator, index, 0i32, source, count
        )
    );
}

// Typed from 00dba340
pub fn inserts_one_record(e: &mut Engine, this: Ptr, allocator: u32, index: i32, source: u32) {
    typed_call!(
        FAMILY,
        0x00db_a320,
        crate::havok::patching_ops::hkversionpatchmanager::inserts_records_without_deleting(
            e, this, allocator, index, source, 1i32
        )
    );
}

// Typed from 00dba360
pub fn hk_serialize_multi_map_u64_insert(e: &mut Engine, this: Ptr, key: u64, value: Ptr) {
    let base = this.addr();
    let head = u32::from_le_bytes(
        typed_call!(
            FAMILY,
            0x00cb_1cb0,
            crate::havok::group_ops::hkmap::hk_map_base_u64_get_with_default(
                e,
                Ptr::new(base + 0xc),
                u32::from_le_bytes((key).to_le_bytes()[..4].try_into().unwrap()),
                (key >> 32) as u32,
                u32::MAX,
                u32::MAX
            )
        )
        .to_le_bytes()[..4]
            .try_into()
            .unwrap(),
    );
    let index = typed_call!(FAMILY,0x00db_e710, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_get_free_index(e, this));
    let entry = e.mem.u32(base).wrapping_add((index as u32).wrapping_mul(8));
    let item = e.mem.u32(value.addr());
    e.mem.set_u32(entry, item);
    e.mem.set_u32(entry + 4, head);
    let allocator = router_allocator(e);
    e.call(
        U64_MAP_INSERT,
        &args![base + 0xc, allocator, key, i64::from(index) as u64],
    );
}

// Typed from 00dba3d0
pub fn hk_serialize_multi_map_u64_destructor(e: &mut Engine, this: Ptr) {
    release_u64_map(e, this.addr() + 0xc);
    clear_array(e, this.addr(), 8);
}

// Typed from 00dba430
pub fn hk_serialize_multi_map_char_ptr_destructor(e: &mut Engine, this: Ptr) {
    let map = this.addr() + 0xc;
    let allocator = router_allocator(e);
    typed_call!(
        FAMILY,
        0x00cb_1a90,
        crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(
            e,
            Ptr::new(map),
            Ptr::new(allocator)
        )
    );
    e.call(MAP_DESTRUCT, &args![map]);
    clear_array(e, this.addr(), 8);
}

// Typed from 00dba490
pub fn releases_the_record_array(e: &mut Engine, this: Ptr) {
    clear_array(e, this.addr() + 0xc, 16);
}

// Typed from 00dba4d0
pub fn inserts_a_record_in_order(e: &mut Engine, this: Ptr, item: Ptr) {
    let base = this.addr();
    let key = e.mem.i32(item.addr() + 8);
    let mut index = 0;
    if e.mem.i32(base + 4) > 0 {
        let mut entry = e.mem.u32(base);
        loop {
            if key < e.mem.i32(entry + 8) {
                let allocator = router_allocator(e);
                typed_call!(
                    FAMILY,
                    0x00db_a340,
                    crate::havok::patching_ops::hkversionpatchmanager::inserts_one_record(
                        e,
                        this,
                        allocator,
                        index,
                        item.addr()
                    )
                );
                return;
            }
            index += 1;
            entry = entry.wrapping_add(16);
            if index >= e.mem.i32(base + 4) {
                break;
            }
        }
    }
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
    if e.mem.u32(base + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), this, 16u32 as i32)
        );
    }
    let size = e.mem.u32(base + 4);
    let slot = e.mem.u32(base).wrapping_add(size.wrapping_mul(16));
    if slot != 0 {
        for word in 0..4 {
            let value = e.mem.u32(item.addr() + word * 4);
            e.mem.set_u32(slot.wrapping_add(word * 4), value);
        }
    }
    e.mem.set_u32(base + 4, size.wrapping_add(1));
}

// Typed from 00dbe710
pub fn hk_serialize_multi_map_u64_get_free_index(e: &mut Engine, this: Ptr) -> i32 {
    let base = this.addr();
    let head = e.mem.i32(base + 0x18);
    if head != -1 {
        let data = e.mem.u32(base);
        let next = e
            .mem
            .u32(data.wrapping_add((head as u32).wrapping_mul(8)) + 4);
        e.mem.set_u32(base + 0x18, next);
        return head;
    }
    let index = e.mem.i32(base + 4);
    let allocator = router_allocator(e);
    let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
    if e.mem.u32(base + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), this, 8u32 as i32)
        );
    }
    let size = e.mem.u32(base + 4);
    e.mem.set_u32(base + 4, size.wrapping_add(1));
    index
}

// Typed from 00dc8d20
pub fn hk_version_patch_manager_uid_from_class_version_cache(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    text: u32,
) -> Ptr {
    if text == 0 {
        e.mem.set_u32(out.addr(), 0);
        return out;
    }
    let map = this.addr() + 0x4c;
    let mut interned = typed_call!(
        FAMILY,
        0x00d8_7800,
        crate::havok::link_ops::hkstringmap::hk_cached_hash_map_get_with_default(
            e,
            Ptr::new(map),
            Ptr::new(text),
            0u32
        )
    );
    if interned == 0 {
        interned = typed_call!(
            FAMILY,
            0x00cb_1410,
            crate::havok::dispatch_ops::hkstring::hk_string_str_dup(e, text)
        );
        e.call(STRING_MAP_INSERT, &args![map, interned, interned]);
    }
    e.mem.set_u32(out.addr(), interned);
    out
}

// Typed from 00dc9ec0
pub fn hk_serialize_multi_map_char_ptr_insert(e: &mut Engine, this: Ptr, key: u32, value: Ptr) {
    let base = this.addr();
    let head = typed_call!(
        FAMILY,
        0x00cb_1930,
        crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(
            e,
            Ptr::new(base + 0xc),
            key,
            0xffff_ffffu32
        )
    );
    let index = typed_call!(FAMILY,0x00db_e710, crate::havok::patching_ops::hkversionpatchmanager::hk_serialize_multi_map_u64_get_free_index(e, this));
    let entry = e.mem.u32(base).wrapping_add((index as u32).wrapping_mul(8));
    let item = e.mem.u32(value.addr());
    e.mem.set_u32(entry, item);
    e.mem.set_u32(entry + 4, head);
    let allocator = router_allocator(e);
    e.call(MAP_INSERT, &args![base + 0xc, allocator, key, index]);
}

fn map_index(e: &mut Engine, map: u32, key: u64, fallback: u64) -> i32 {
    let lo = |word: u64| u32::from_le_bytes(word.to_le_bytes()[..4].try_into().unwrap());
    let value = typed_call!(
        FAMILY,
        0x00cb_1cb0,
        crate::havok::group_ops::hkmap::hk_map_base_u64_get_with_default(
            e,
            Ptr::new(map),
            lo(key),
            (key >> 32) as u32,
            lo(fallback),
            (fallback >> 32) as u32
        )
    );
    i32::from_le_bytes(value.to_le_bytes()[..4].try_into().unwrap())
}
