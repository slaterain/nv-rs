use engine_core::prelude::*;
const NAME_FIRST_OBJECT: u32 = 0x010d_c4a0;
const NAME_INDICES16: u32 = 0x010c_fdf8;
const NAME_INDICES32: u32 = 0x010c_fdec;
const NAME_SECOND_OBJECT: u32 = 0x010c_da78;
const NAME_SECTIONS: u32 = 0x010e_9228;
fn report_array(
    e: &mut Engine,
    collector: Ptr,
    name: u32,
    data: u32,
    capacity: u32,
    size: u32,
    element_shift: u32,
) {
    if capacity as i32 >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
        let bytes = (capacity & CAPACITY_MASK) << element_shift;
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, name, data, size << element_shift, allocated],
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
// Typed from 00e4a0c0
pub fn hk_memory_mesh_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let base = this.addr();
    let (data, size, capacity) = (
        e.mem.u32(base + 0x14),
        e.mem.u32(base + 0x18),
        e.mem.u32(base + 0x1c),
    );
    report_array(e, collector, NAME_INDICES16, data, capacity, size, 1);
    let (data, size, capacity) = (
        e.mem.u32(base + 0x20),
        e.mem.u32(base + 0x24),
        e.mem.u32(base + 0x28),
    );
    report_array(e, collector, NAME_INDICES32, data, capacity, size, 2);
    let (data, size, capacity) = (
        e.mem.u32(base + 8),
        e.mem.u32(base + 0xc),
        e.mem.u32(base + 0x10),
    );
    report_array(e, collector, NAME_SECTIONS, data, capacity, size, 5);
    let count = e.mem.i32(base + 0xc);
    if count > 0 {
        let mut offset = 0u32;
        for _ in 0..count {
            let section = e.mem.u32(base + 8).wrapping_add(offset);
            let first = e.mem.u32(section);
            e.vcall(
                collector.addr(),
                0xc,
                &args![NAME_FIRST_OBJECT, first, 0u32],
            );
            let second = e.mem.u32(section + 4);
            e.vcall(
                collector.addr(),
                0xc,
                &args![NAME_SECOND_OBJECT, second, 0u32],
            );
            offset = offset.wrapping_add(0x20);
        }
    }
}
