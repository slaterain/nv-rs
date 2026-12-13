use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![block, size]);
}
const TABLE_FALLBACK: u32 = 0x00df_2640;
fn start_record(e: &mut Engine, out: u32, ty: u8, flag: u8, size: u16, source: u32) -> u32 {
    let record = out.wrapping_add(0x10);
    if record == 0 {
        return 0;
    }
    e.mem.set_u8(record, ty);
    e.mem.set_u8(record + 1, 0);
    e.mem.set_u8(record + 2, flag);
    e.mem.set_u16(record + 4, size);
    e.mem.set_u16(record + 6, 0xffff);
    let half = e.mem.u16(source.wrapping_add(0x10));
    e.mem.set_u16(record + 0x10, half);
    for offset in [0x14u32, 0x18, 0x1c] {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(record + offset, word);
    }
    record
}
fn queue_job(e: &mut Engine, queue: u32, second: u32, source: u32) {
    e.with_stack(0x20, |e, record| {
        let record = record.addr();
        e.mem.set_u16(record + 4, 0x20);
        let half = e.mem.u16(source.wrapping_add(0x10));
        e.mem.set_u16(record + 6, 0xffff);
        let word = e.mem.u32(source.wrapping_add(0x14));
        e.mem.set_u16(record + 0x10, half);
        e.mem.set_u32(record + 0x14, word);
        let word = e.mem.u32(source.wrapping_add(0x18));
        e.mem.set_u32(record + 0x18, word);
        let word = e.mem.u32(source.wrapping_add(0x1c));
        e.mem.set_u8(record, 5);
        e.mem.set_u8(record + 1, 0);
        e.mem.set_u8(record + 2, 2);
        e.mem.set_u32(record + 0x1c, word);
        e.call(ADD_JOB_QUEUE_LOCKED, &args![queue, second, record, 0u32]);
    });
}
const ADD_JOB_QUEUE_LOCKED: u32 = 0x00d0_4b00;
const BASE_INIT: u32 = 0x00cf_6d20;
const COUNTED_BLOCK_VTABLE: u32 = 0x010d_3f7c;
// Typed from 00d965b0
pub fn the_counted_block_frees_each_pointer_and_then_itself(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    let mut index = 0i32;
    if e.mem.i32(this) > 0 {
        loop {
            let size = e.mem.u32(this + 8);
            let pointer = e.mem.u32(
                this.wrapping_add(0xc)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            router_free(e, pointer, size);
            index = index.wrapping_add(1);
            if index >= e.mem.i32(this) {
                break;
            }
        }
    }
    let words = i32::from(e.mem.i16(this)) as u32;
    let bytes = words.wrapping_mul(4).wrapping_add(0xc);
    router_free(e, this, bytes);
}

// Typed from 00d96600
pub fn the_callback_copies_the_record_and_looks_up_the_table_entry(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    source: u32,
    destination: u32,
) -> u32 {
    for block in 0..8u32 {
        for word in 0..4u32 {
            let value = e.mem.u32(source.wrapping_add(16 * block + 4 * word));
            e.mem
                .set_u32(destination.wrapping_add(16 * block + 4 * word), value);
        }
    }
    let outer = e.mem.u32(source.wrapping_add(0x1c));
    let table_owner = e.mem.u32(outer);
    let index = u32::from(e.mem.u16(destination.wrapping_add(0x10)));
    let table = e.mem.u32(table_owner.wrapping_add(0x28));
    let entry = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    let table_start = table_owner.wrapping_add(0x28);
    e.mem.set_u32(destination.wrapping_add(0x14), entry);
    let kind = e.mem.u8(source);
    match kind {
        0 => {
            let remaining = e.mem.i32(source.wrapping_add(0x20));
            if remaining > 1 {
                let word = e.mem.u16(source.wrapping_add(0x10)).wrapping_add(1);
                e.mem.set_u16(source.wrapping_add(0x10), word);
                e.mem
                    .set_u32(source.wrapping_add(0x20), (remaining - 1) as u32);
                e.mem.set_u32(destination.wrapping_add(0x20), 1);
                return 1;
            }
            0
        }
        1 => {
            let size = e.mem.u16(source.wrapping_add(0x26));
            if size > 0x80 {
                e.mem
                    .set_u16(source.wrapping_add(0x26), size.wrapping_sub(0x80));
                let word = e.mem.u16(source.wrapping_add(0x24)).wrapping_add(0x80);
                e.mem.set_u16(source.wrapping_add(0x24), word);
                e.mem.set_u16(destination.wrapping_add(0x26), 0x80);
                return 1;
            }
            0
        }
        3 | 6 | 14 => {
            for word in 0..0x20u32 {
                let value = e.mem.u32(source.wrapping_add(4 * word));
                e.mem.set_u32(destination.wrapping_add(4 * word), value);
            }
            0
        }
        4 | 10 => {
            let next = e.mem.u32(source.wrapping_add(0x20));
            if e.mem.u32(next) != 0 {
                let value = e.mem.u32(next);
                e.mem.set_u32(source.wrapping_add(0x20), value);
                return 1;
            }
            0
        }
        7 | 9 => {
            let advanced = e.mem.u32(source.wrapping_add(0x20)).wrapping_add(0x4000);
            if advanced < e.mem.u32(source.wrapping_add(0x24)) {
                e.mem.set_u32(source.wrapping_add(0x20), advanced);
                e.mem.set_u32(destination.wrapping_add(0x24), advanced);
                return 1;
            }
            0
        }
        8 => {
            let node = e.mem.u32(source.wrapping_add(0x2c));
            if e.mem.u8(node.wrapping_add(0x1c)) == 0 {
                let next = e.mem.u32(node);
                e.mem.set_u32(source.wrapping_add(0x2c), next);
                return 1;
            }
            0
        }
        11 => {
            let size = e.mem.u16(source.wrapping_add(0x34));
            if size > 0x80 {
                e.mem
                    .set_u16(source.wrapping_add(0x34), size.wrapping_sub(0x80));
                let word = e.mem.u16(source.wrapping_add(0x36)).wrapping_add(0x80);
                e.mem.set_u16(source.wrapping_add(0x36), word);
                e.mem.set_u16(destination.wrapping_add(0x34), 0x80);
                return 1;
            }
            if e.mem.u32(source.wrapping_add(0x20)) != 0 {
                e.mem.set_u8(source, 0xa);
                return 1;
            }
            0
        }
        12 => e
            .call(TABLE_FALLBACK, &args![source, table_start, destination])
            .u32(),
        _ => 0,
    }
}

// Typed from 00d967a0
pub fn splits_kind_0xd_by_the_part_size(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    source: u32,
    destination: u32,
) -> u32 {
    for block in 0..8u32 {
        for word in 0..4u32 {
            let value = e.mem.u32(source.wrapping_add(16 * block + 4 * word));
            e.mem
                .set_u32(destination.wrapping_add(16 * block + 4 * word), value);
        }
    }
    let outer = e.mem.u32(source.wrapping_add(0x1c));
    let table_owner = e.mem.u32(outer);
    let index = u32::from(e.mem.u16(destination.wrapping_add(0x10)));
    let table = e.mem.u32(table_owner.wrapping_add(0x28));
    let entry = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    e.mem.set_u32(destination.wrapping_add(0x14), entry);
    match e.mem.u8(source) {
        0xd => {
            let total = e.mem.u16(source.wrapping_add(0x28));
            let part = e.mem.u16(source.wrapping_add(0x2a));
            if total <= part {
                return 0;
            }
            let counter = e.mem.u16(source.wrapping_add(0x24)).wrapping_add(1);
            e.mem.set_u16(source.wrapping_add(0x24), counter);
            e.mem
                .set_u16(source.wrapping_add(0x28), total.wrapping_sub(part));
            let moved = e.mem.u32(source.wrapping_add(0x40));
            e.mem.set_u32(
                source.wrapping_add(0x40),
                moved.wrapping_add(u32::from(part)),
            );
            e.mem.set_u16(destination.wrapping_add(0x44), 0x200);
            e.mem.set_u16(destination.wrapping_add(0x28), part);
            1
        }
        0xe => {
            for word in 0..0x20u32 {
                let value = e.mem.u32(source.wrapping_add(4 * word));
                e.mem.set_u32(destination.wrapping_add(4 * word), value);
            }
            0
        }
        0xf => {
            let total = e.mem.u16(source.wrapping_add(0x28));
            let part = e.mem.u16(source.wrapping_add(0x2a));
            if total <= part {
                return 0;
            }
            let counter = e.mem.u16(source.wrapping_add(0x24)).wrapping_add(1);
            e.mem.set_u16(source.wrapping_add(0x24), counter);
            e.mem
                .set_u16(source.wrapping_add(0x28), total.wrapping_sub(part));
            e.mem.set_u16(destination.wrapping_add(0x28), part);
            1
        }
        _ => 0,
    }
}

// Typed from 00d968e0
pub fn answers_one_for_other_kinds_and_for_a_shared_count_above_one(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    source: u32,
    destination: u32,
) -> u32 {
    if e.mem.u8(source) != 0xd {
        return 1;
    }
    let shared = e.mem.u32(source.wrapping_add(0x20));
    if shared == 0 {
        return 1;
    }
    let count = e.mem.u32(shared.wrapping_add(4)).wrapping_sub(1);
    e.mem.set_u32(shared.wrapping_add(4), count);
    if count != 0 {
        return 1;
    }
    let record = start_record(e, destination, 0xe, 2, 0x30, source);
    if record != 0 {
        let word = e.mem.u32(source.wrapping_add(0x20));
        e.mem.set_u32(record.wrapping_add(0x20), word);
    }
    e.mem.set_u32(destination, 0);
    0
}

// Typed from 00d96970
pub fn the_queue_helper_builds_the_kind_5_record(
    e: &mut Engine,
    ecx: u32,
    eax: u32,
    queue: u32,
    second: u32,
) {
    if e.mem.u8(ecx.wrapping_add(0x21)) != 0 {
        queue_job(e, queue, second, eax);
    }
}

// Typed from 00d97010
pub fn the_constructor_fills_the_header_and_runs_the_base_init(e: &mut Engine, this: Ptr) -> Ptr {
    let this = this.addr();
    e.mem.set_u16(this + 6, 1);
    e.mem.set_u32(this, COUNTED_BLOCK_VTABLE);
    e.mem.set_u32(this + 8, 0xffff_fff1);
    e.mem.set_u16(this + 0xc, 0x8000);
    e.mem.set_u32(this + 0x10, 0);
    e.call(BASE_INIT, &args![this + 8]);
    Ptr::new(this)
}
