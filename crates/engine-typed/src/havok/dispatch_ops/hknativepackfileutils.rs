use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SECTION_SIZE: u32 = 0x30;
const DONT_DEALLOCATE: u32 = 0x8000_0000;
const LOADED_MAGIC: u32 = 0xd510_9142;
const MAP_CONSTRUCT: u32 = 0x00cb_1830;
const MAP_INSERT: u32 = 0x00cb_1870;
const MEM_COPY: u32 = 0x00cb_1260;
const REGISTRY_SINGLETON: u32 = 0x0126_8b08;
const SECTIONS_AT: u32 = 0x40;
fn quarter(difference: u32) -> i32 {
    (difference as i32) / 4
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const RETURN_ONLY: u32 = 0x00a2_9680;
// Typed from 00dc08f0
pub fn hk_native_packfile_utils_get_imports_exports(
    e: &mut Engine,
    loaded: Ptr,
    second: u32,
    third: u32,
) {
    let loaded = loaded.addr();
    if e.mem.i32(loaded + 0x18) <= 0 {
        return;
    }
    let mut offset = 0u32;
    let mut index = 0i32;
    loop {
        let header = e.mem.u32(loaded + 0x14).wrapping_add(offset);
        let data = e.mem.u32(header + 0x14).wrapping_add(loaded);
        typed_call!(
            FAMILY,
            0x00e0_2f60,
            crate::havok::records::collect_first_table(e, Ptr::new(header), data, Ptr::new(second))
        );
        typed_call!(
            FAMILY,
            0x00e0_3010,
            crate::havok::records::collect_second_table(e, Ptr::new(header), data, Ptr::new(third))
        );
        offset = offset.wrapping_add(SECTION_SIZE);
        index += 1;
        if index >= e.mem.i32(loaded + 0x18) {
            break;
        }
    }
}

// Typed from 00dc0940
pub fn hk_native_packfile_utils_load(
    e: &mut Engine,
    data: Ptr,
    _unused_2: u32,
    out: Ptr,
    size: i32,
    registry: u32,
) -> u32 {
    let (data, out) = (data.addr(), out.addr());
    let count = e.mem.i32(data + 0x14);
    let sections = if count > 0 { data + SECTIONS_AT } else { 0 };
    e.mem.set_u32(out, LOADED_MAGIC);
    let array = out.wrapping_add(0x14);
    if array != 0 {
        let sections_count = e.mem.u32(data + 0x14);
        e.mem.set_u32(array + 4, sections_count);
        e.mem.set_u32(array, out + 0x20);
        e.mem.set_u32(array + 8, sections_count | DONT_DEALLOCATE);
    }
    let mut next = (e.mem.u32(data + 0x14))
        .wrapping_mul(SECTION_SIZE)
        .wrapping_add(0x20);
    if e.mem.i32(data + 0x14) > 0 {
        let mut index = 0u32;
        loop {
            let header = sections.wrapping_add(SECTION_SIZE * index);
            let loaded = e.mem.u32(out + 0x14).wrapping_add(SECTION_SIZE * index);
            e.call(MEM_COPY, &args![loaded, header, 0x13u32]);
            let null_byte = e.mem.u8(header + 0x13);
            e.mem.set_u32(loaded + 0x14, next);
            e.mem.set_u8(loaded + 0x13, null_byte);
            for offset in [0x18, 0x1c, 0x20, 0x24] {
                let near_fixups = e.mem.u32(header + 0x18);
                e.mem.set_u32(loaded + offset, near_fixups);
            }
            let after_data = e
                .mem
                .u32(header + 0x28)
                .wrapping_sub(e.mem.u32(header + 0x24))
                .wrapping_add(e.mem.u32(header + 0x18));
            e.mem.set_u32(loaded + 0x28, after_data);
            let destination = out.wrapping_add(next);
            let end = e
                .mem
                .u32(header + 0x2c)
                .wrapping_sub(e.mem.u32(header + 0x24))
                .wrapping_add(e.mem.u32(header + 0x18));
            e.mem.set_u32(loaded + 0x2c, end);
            let source = e.mem.u32(header + 0x14).wrapping_add(data);
            let data_size = e.mem.u32(header + 0x18);
            e.call(MEM_COPY, &args![destination, source, data_size]);
            let exports = e.mem.u32(header + 0x24);
            let imports = e.mem.u32(header + 0x28);
            let exports_at = e.mem.u32(loaded + 0x24);
            e.call(
                MEM_COPY,
                &args![
                    exports_at.wrapping_add(destination),
                    exports.wrapping_add(source),
                    imports.wrapping_sub(exports)
                ],
            );
            let imports = e.mem.u32(header + 0x28);
            let end_of_imports = e.mem.u32(header + 0x2c);
            let imports_at = e.mem.u32(loaded + 0x28);
            e.call(
                MEM_COPY,
                &args![
                    imports_at.wrapping_add(destination),
                    imports.wrapping_add(source),
                    end_of_imports.wrapping_sub(imports)
                ],
            );
            if index as i32 == e.mem.i32(data + 0x18) {
                let contents = e.mem.u32(data + 0x1c).wrapping_add(next);
                e.mem.set_u32(out + 4, contents);
            }
            // The local fixups: pairs (offset in the section, target offset).
            let near_fixups = e.mem.u32(header + 0x18);
            let table = near_fixups.wrapping_add(source);
            let words = quarter(e.mem.u32(header + 0x1c).wrapping_sub(near_fixups));
            if words > 0 {
                let mut word = 0i32;
                loop {
                    let at = table.wrapping_add(word as u32 * 4);
                    let offset = e.mem.u32(at);
                    if offset != 0xffff_ffff {
                        let target = e.mem.u32(at + 4).wrapping_add(destination);
                        e.mem.set_u32(offset.wrapping_add(destination), target);
                    }
                    word += 2;
                    let words = quarter(
                        e.mem
                            .u32(header + 0x1c)
                            .wrapping_sub(e.mem.u32(header + 0x18)),
                    );
                    if word >= words {
                        break;
                    }
                }
            }
            next = next.wrapping_add(e.mem.u32(loaded + 0x2c));
            index += 1;
            if index as i32 >= e.mem.i32(data + 0x14) {
                break;
            }
        }
    }
    // The global fixups: triples (offset, section, target offset).
    if e.mem.i32(data + 0x14) > 0 {
        let mut index = 0u32;
        loop {
            let header = sections.wrapping_add(SECTION_SIZE * index);
            let loaded = e.mem.u32(out + 0x14).wrapping_add(SECTION_SIZE * index);
            let section_at = e.mem.u32(loaded + 0x14).wrapping_add(out);
            let table = e
                .mem
                .u32(header + 0x14)
                .wrapping_add(e.mem.u32(header + 0x1c))
                .wrapping_add(data);
            let words = quarter(
                e.mem
                    .u32(header + 0x20)
                    .wrapping_sub(e.mem.u32(header + 0x1c)),
            );
            if words > 0 {
                let mut word = 0i32;
                loop {
                    let at = table.wrapping_add(word as u32 * 4);
                    let offset = e.mem.u32(at);
                    if offset != 0xffff_ffff {
                        let other = e
                            .mem
                            .u32(out + 0x14)
                            .wrapping_add(e.mem.u32(at + 4).wrapping_mul(SECTION_SIZE));
                        let target = if e.mem.u32(other + 0x18) != 0 {
                            e.mem
                                .u32(other + 0x14)
                                .wrapping_add(e.mem.u32(at + 8))
                                .wrapping_add(out)
                        } else {
                            0
                        };
                        e.mem.set_u32(offset.wrapping_add(section_at), target);
                    }
                    word += 3;
                    let words = quarter(
                        e.mem
                            .u32(header + 0x20)
                            .wrapping_sub(e.mem.u32(header + 0x1c)),
                    );
                    if word >= words {
                        break;
                    }
                }
            }
            index += 1;
            if index as i32 >= e.mem.i32(data + 0x14) {
                break;
            }
        }
    }
    // The hash map goes in what is left of the buffer.
    let map = out.wrapping_add(8);
    if map != 0 {
        let rest = (size as u32).wrapping_sub(next);
        e.call(MAP_CONSTRUCT, &args![map, next.wrapping_add(out), rest]);
    }
    let mut registry = registry;
    if registry == 0 {
        let singleton = e.mem.u32(REGISTRY_SINGLETON);
        registry = e.vcall(singleton, 0xc, &args![]).u32();
    }
    // The virtual fixups: triples (offset, section, class name offset).
    if e.mem.i32(data + 0x14) > 0 {
        let mut index = 0u32;
        loop {
            let header = sections.wrapping_add(SECTION_SIZE * index);
            let loaded = e.mem.u32(out + 0x14).wrapping_add(SECTION_SIZE * index);
            let section_at = e.mem.u32(loaded + 0x14).wrapping_add(out);
            let table = e
                .mem
                .u32(header + 0x14)
                .wrapping_add(e.mem.u32(header + 0x20))
                .wrapping_add(data);
            let words = quarter(
                e.mem
                    .u32(header + 0x24)
                    .wrapping_sub(e.mem.u32(header + 0x20)),
            );
            if words > 0 {
                let mut word = 0i32;
                loop {
                    let at = table.wrapping_add(word as u32 * 4);
                    let offset = e.mem.u32(at);
                    if offset != 0xffff_ffff {
                        let other = e
                            .mem
                            .u32(out + 0x14)
                            .wrapping_add(e.mem.u32(at + 4).wrapping_mul(SECTION_SIZE));
                        let name = if e.mem.u32(other + 0x18) != 0 {
                            e.mem
                                .u32(other + 0x14)
                                .wrapping_add(e.mem.u32(at + 8))
                                .wrapping_add(out)
                        } else {
                            0
                        };
                        let object = offset.wrapping_add(section_at);
                        let type_info = e.vcall(registry, 0x10, &args![object, name]).u32();
                        if type_info != 0 {
                            let router = typed_call!(
                                FAMILY,
                                0x00c8_5750,
                                crate::havok::agents::memory_router(e)
                            );
                            let allocator = e.mem.u32(router + 0x10);
                            e.call(MAP_INSERT, &args![out + 8, allocator, object, type_info]);
                        }
                    }
                    word += 3;
                    let words = quarter(
                        e.mem
                            .u32(header + 0x24)
                            .wrapping_sub(e.mem.u32(header + 0x20)),
                    );
                    if word >= words {
                        break;
                    }
                }
            }
            index += 1;
            if index as i32 >= e.mem.i32(data + 0x14) {
                break;
            }
        }
    }
    e.mem.u32(out + 4).wrapping_add(out)
}

// Typed from 00dc0de0
pub fn hk_native_packfile_utils_unload(e: &mut Engine, loaded: Ptr, _unused_2: u32) {
    let loaded = loaded.addr();
    let map = loaded + 8;
    e.mem.set_u32(loaded, 0);
    let mut mask = e.mem.i32(map + 8);
    let mut index = 0i32;
    // The first occupied pair.
    if mask >= 0 {
        let pairs = e.mem.u32(map);
        loop {
            if e.mem.u32(pairs.wrapping_add(index as u32 * 8)) != 0xffff_ffff {
                break;
            }
            index += 1;
            if index > mask {
                break;
            }
        }
    }
    if index <= mask {
        loop {
            let pairs = e.mem.u32(map);
            let slot = pairs.wrapping_add(index as u32 * 8);
            let value = e.mem.u32(slot + 4);
            let function = e.mem.u32(value + 8);
            if function != 0 {
                let key = e.mem.u32(slot);
                e.call(function, &args![key]);
            }
            mask = e.mem.i32(map + 8);
            index += 1;
            if index <= mask {
                let pairs = e.mem.u32(map);
                loop {
                    if e.mem.u32(pairs.wrapping_add(index as u32 * 8)) != 0xffff_ffff {
                        break;
                    }
                    index += 1;
                    if index > mask {
                        break;
                    }
                }
            }
            if index > mask {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(loaded + 0x1c);
    e.mem.set_u32(loaded + 0x18, 0);
    if (capacity as i32) >= 0 {
        let sections = e.mem.u32(loaded + 0x14);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(SECTION_SIZE);
        e.vcall(allocator, 0x10, &args![sections, bytes]);
    }
    e.mem.set_u32(loaded + 0x14, 0);
    e.mem.set_u32(loaded + 0x1c, DONT_DEALLOCATE);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
    e.call(RETURN_ONLY, &args![map]);
}
