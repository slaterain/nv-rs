use super::{load_vec_wrapping as load_vec, sse_lane, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
fn high_mask(shift: u32) -> u32 {
    1u32.wrapping_shl(0x20u32.wrapping_sub(shift))
        .wrapping_sub(1)
}
fn search_entries(
    e: &mut Engine,
    this: u32,
    mut index: i32,
    shift: u32,
    mut low: u32,
    temp: u32,
) -> SearchResult {
    let count = e.mem.i32(this.wrapping_add(0x6c));
    if index >= count {
        return Err(low);
    }
    let base = e.mem.u32(this.wrapping_add(0x68));
    let mut entry = base
        .wrapping_add((index as u32).wrapping_mul(0x50))
        .wrapping_add(0x44);
    loop {
        let tag = e.mem.u16(entry);
        e.mem.set_u32(temp, 0);
        let source = if tag == 0xffff {
            entry.wrapping_sub(0x44)
        } else {
            u32::from(tag)
                .wrapping_mul(0x50)
                .wrapping_add(e.mem.u32(this.wrapping_add(0x68)))
        };
        let found = e.call(0x00e3_ca10, &args![source, low as i32, temp]).u32();
        if found != u32::MAX && (found as i32) <= e.mem.i32(this.wrapping_add(0x14)) {
            let parity = (e.mem.u32(temp) & 1).wrapping_shl(e.mem.u32(this.wrapping_add(8)));
            let high = (index.wrapping_add(1) as u32).wrapping_shl(shift);
            let kept = e.mem.u32(this.wrapping_add(0x10)) & found;
            return Ok(parity | high | kept);
        }
        index = index.wrapping_add(1);
        low = u32::MAX;
        entry = entry.wrapping_add(0x50);
        if index >= count {
            return Err(low);
        }
    }
}
type SearchResult = Result<u32, u32>;
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;

fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}

fn load_rows(e: &Engine, source: u32) -> [Vec4; 4] {
    std::array::from_fn(|row| {
        load_vec(
            e,
            source.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
        )
    })
}
fn store_rows(e: &mut Engine, target: u32, rows: &[Vec4; 4]) {
    for (row, vector) in rows.iter().enumerate() {
        store_vec(
            e,
            target.wrapping_add(16 * u32::try_from(row).expect("index fits in a game word")),
            *vector,
        );
    }
}
fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}

// Typed from 00e3cb10
pub fn next_key_with_a_zero_high_part_adds_one_below_the_limit(
    e: &mut Engine,
    this: Ptr,
    key: u32,
) -> u32 {
    let this = this.addr();
    let shift = e.mem.u32(this.wrapping_add(0xc));
    let mut low = e.mem.u32(this.wrapping_add(0x14)) & key;
    let mut high = key.wrapping_shr(shift);
    if high == 0 {
        low = low.wrapping_add(1);
        if (low as i32) < e.mem.i32(this.wrapping_add(0x60)) {
            return low;
        }
        high = 1;
        low = u32::MAX;
    }
    let mask = high_mask(shift);
    if high != mask {
        let first = (high as i32).wrapping_sub(1);
        let outcome = e.with_stack(4, |e, temp| {
            search_entries(e, this, first, shift, low, temp.addr())
        });
        match outcome {
            Ok(key) => return key,
            Err(last_low) => low = last_low,
        }
    }
    low = low.wrapping_add(1);
    if (low as i32) < e.mem.i32(this.wrapping_add(0x78)) {
        mask.wrapping_shl(shift) | low
    } else {
        u32::MAX
    }
}

// Typed from 00e3cf40
pub fn owner_box_merges_every_entry(e: &mut Engine, this: Ptr, out: u32) {
    let this = this.addr();
    let minimum = f32::from_bits(e.mem.u32(BOX_MINIMUM_START));
    store_vec(e, out, [minimum; 4]);
    let maximum = f32::from_bits(e.mem.u32(BOX_MAXIMUM_START));
    store_vec(e, out.wrapping_add(0x10), [maximum; 4]);
    if e.mem.i32(this.wrapping_add(0x7c)) <= 0 {
        return;
    }
    let mut index = 0i32;
    let mut offset = 0u32;
    e.with_stack(0x20, |e, local| {
        let local = local.addr();
        loop {
            let entry = e.mem.u32(this.wrapping_add(0x78)).wrapping_add(offset);
            let scale = x87_quiet(e.mem.f32(this.wrapping_add(0x90)));
            typed_call!(FAMILY,0x00e3_cd20, crate::havok::service_ops::support_113_box_function_reads_the_table_inside_the_object::box_function_reads_the_table_inside_the_object(e, Ptr::new(entry), scale, local, this.wrapping_add(0xe0)));
            let merged = minps(load_vec(e, out), load_vec(e, local));
            store_vec(e, out, merged);
            index += 1;
            let merged = maxps(
                load_vec(e, out.wrapping_add(0x10)),
                load_vec(e, local.wrapping_add(0x10)),
            );
            store_vec(e, out.wrapping_add(0x10), merged);
            offset = offset.wrapping_add(0x50);
            if index >= e.mem.i32(this.wrapping_add(0x7c)) {
                break;
            }
        }
    });
}

// Typed from 00e3d250
pub fn chunk_box_without_a_second_tag_only_builds_the_box(
    e: &mut Engine,
    this: Ptr,
    record: u32,
    out: u32,
) {
    let this = this.addr();
    let scale = x87_quiet(e.mem.f32(this.wrapping_add(0x90)));
    let first_tag = e.mem.u16(record.wrapping_add(0x44));
    let owner = if first_tag == 0xffff {
        record
    } else {
        u32::from(first_tag)
            .wrapping_mul(0x50)
            .wrapping_add(e.mem.u32(this.wrapping_add(0x78)))
    };
    typed_call!(FAMILY,0x00e3_cd20, crate::havok::service_ops::support_113_box_function_reads_the_table_inside_the_object::box_function_reads_the_table_inside_the_object(e, Ptr::new(owner), scale, out, this.wrapping_add(0xe0)));
    let second_tag = e.mem.u16(record.wrapping_add(0x46));
    if second_tag == 0xffff {
        return;
    }
    let source = (u32::from(second_tag) << 6).wrapping_add(e.mem.u32(this.wrapping_add(0x54)));
    let scale_vector = load_vec(e, this.wrapping_add(0xe0));
    let mut rows = load_rows(e, source);
    rows[3] = mulps(rows[3], scale_vector);
    e.with_stack(0x40, |e, transform| {
        let transform = transform.addr();
        store_rows(e, transform, &rows);
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(out.wrapping_add(0x10)),
                Ptr::new(transform),
                Ptr::new(out.wrapping_add(0x10))
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                Ptr::new(out),
                Ptr::new(transform),
                Ptr::new(out)
            )
        );
    });
}
