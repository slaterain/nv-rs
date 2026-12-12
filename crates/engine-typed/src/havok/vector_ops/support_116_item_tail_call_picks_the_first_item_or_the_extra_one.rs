use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use engine_core::prelude::*;
type Vec4 = [f32; 4];
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
const LANE_THREE: u32 = 0x0101_1d78;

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

// Typed from 00e49290
pub fn item_tail_call_picks_the_first_item_or_the_extra_one(
    e: &mut Engine,
    this: Ptr,
    index: u32,
) -> u32 {
    let this = this.addr();
    let owner = e.mem.u32(this.wrapping_add(8));
    let polygons = e.mem.u32(owner.wrapping_add(0x18));
    let item = if index < polygons {
        let numbers = e.mem.u32(owner.wrapping_add(0x14));
        let number = e.mem.u32(numbers.wrapping_add(index.wrapping_mul(4)));
        let words = e.mem.u32(owner.wrapping_add(8));
        e.mem
            .u32(words.wrapping_add(number.wrapping_mul(4)).wrapping_add(4))
    } else {
        let extra = e.mem.u32(owner.wrapping_add(0x20));
        e.mem
            .u32(extra.wrapping_add(index.wrapping_sub(polygons).wrapping_mul(4)))
    };
    let source = e.mem.u32(this.wrapping_add(0xc));
    e.vcall(source.wrapping_add(0x10), 0x10, &args![item]).u32()
}

// Typed from 00e492d0
pub fn iterator_boxes_are_merged_into_the_output(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    scale: f32,
    out: u32,
) {
    let iterator = this.addr().wrapping_add(0x10);
    let minimum = f32::from_bits(e.mem.u32(BOX_MINIMUM_START));
    let lane_three = f32::from_bits(e.mem.u32(LANE_THREE));
    store_vec(e, out, [minimum, minimum, minimum, lane_three]);
    let maximum = f32::from_bits(e.mem.u32(BOX_MAXIMUM_START));
    store_vec(
        e,
        out.wrapping_add(0x10),
        [maximum, maximum, maximum, lane_three],
    );
    e.with_stack(0x240, |e, frame| {
        let frame = frame.addr();
        let (local, buffer) = (frame.wrapping_add(0x10), frame.wrapping_add(0x30));
        let mut index = e.vcall(iterator, 8, &[]).u32();
        while index != u32::MAX {
            let object = e.vcall(iterator, 0x14, &args![index, buffer]).u32();
            e.vcall(object, 0x1c, &args![first, x87_quiet(scale), local]);
            let merged = minps(load_vec(e, out), load_vec(e, local));
            store_vec(e, out, merged);
            let merged = maxps(
                load_vec(e, out.wrapping_add(0x10)),
                load_vec(e, local.wrapping_add(0x10)),
            );
            store_vec(e, out.wrapping_add(0x10), merged);
            index = e.vcall(iterator, 0xc, &args![index]).u32();
        }
    });
}
