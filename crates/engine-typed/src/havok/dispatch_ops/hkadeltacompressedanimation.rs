use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EXPAND_REAL: u32 = 0x00e5_1660;
const INVERSE_DELTA_TRANSFORM: u32 = 0x00e5_92a0;
const BLOCK_SIZE: u32 = 0x2c;
const SLOT_FULL_CACHE_KEY: u32 = 0x40;
fn cache_call(e: &mut Engine, holder: u32, slot: u32, args: &[u32]) -> Ret {
    let object = e.mem.u32(holder);
    e.vcall(object, slot, args)
}
const BLOCK_BYTES: u32 = 0x64;
const DATA: u32 = 0x6c;
const LAST_BLOCK_BYTES: u32 = 0x68;
const STATIC_DATA_SIZE: u32 = 0x44;
// Typed from 00e349c0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn decompress_ov2(
    e: &mut Engine,
    dest: Ptr,
    count: u32,
    stride: u32,
    frames: u32,
    flags: u32,
    first: Ptr,
    second: Ptr,
    widths: Ptr,
    data: Ptr,
) {
    let default_byte = (flags >> 8).to_le_bytes()[0];
    let second_byte = flags.to_le_bytes()[0];
    let mut dest = dest.addr();
    let mut offset = 0u32;
    let mut track = 0u32;
    if count == 0 {
        return;
    }
    loop {
        let from_first = x87_quiet_bits(e.mem.u32(first.addr() + 4 * track));
        let from_second = x87_quiet_bits(e.mem.u32(second.addr() + 4 * track));
        let first_byte = if widths.is_null() {
            default_byte
        } else {
            e.mem.u8(widths.addr() + track)
        };
        // The exe's frame (`SUB ESP,0xc`, four pushes): 0x1c bytes, the quantization record at
        // +0x10 (00e349d5, 00e34a15).
        let size = e.with_stack(0x1c, |e, frame| {
            let record = frame.addr() + 0x10;
            e.mem.set_u8(record, first_byte);
            e.mem.set_u8(record + 1, second_byte);
            e.mem.set_u32(record + 4, from_second);
            e.mem.set_u32(record + 8, from_first);
            e.call(
                EXPAND_REAL,
                &args![data.addr().wrapping_add(offset), record, dest, frames],
            );
            e.call(INVERSE_DELTA_TRANSFORM, &args![dest, frames]);
            dest = dest.wrapping_add(stride.wrapping_mul(4));
            typed_call!(
                FAMILY,
                0x00e5_1da0,
                crate::havok::scalar::hk_calc_quantized_size(e, frames as i32, Ptr::new(record))
            ) as u32
        });
        track += 1;
        offset = offset.wrapping_add(size);
        if track >= count {
            break;
        }
    }
}

// Typed from 00e34ab0
pub fn handing_a_block_back_asks_for_the_key_and_unlocks(
    e: &mut Engine,
    anim: Ptr,
    frame: u32,
    holder: u32,
    floats: u32,
) -> u32 {
    let key = e
        .vcall(anim.addr(), SLOT_FULL_CACHE_KEY, &args![frame])
        .u32();
    let size = e
        .mem
        .u32(anim.addr() + BLOCK_SIZE)
        .wrapping_mul(floats)
        .wrapping_mul(4);
    cache_call(e, holder, 0x2c, &args![]);
    e.with_stack(0x20, |e, handle| {
        e.mem.set_u32(handle.addr(), floats);
        cache_call(e, holder, 0x1c, &args![handle.addr(), key, size]);
    });
    cache_call(e, holder, 0x30, &args![]).u32()
}

// Typed from 00e34bb0
pub fn a_block_chunk_is_aligned_and_the_last_one_is_shorter(
    e: &mut Engine,
    this: Ptr,
    block: u32,
    block_count: u32,
    out: Ptr,
) {
    let a = this.addr();
    let start = e
        .mem
        .u32(a + BLOCK_BYTES)
        .wrapping_mul(block)
        .wrapping_add(e.mem.u32(a + DATA))
        .wrapping_add(e.mem.u32(a + STATIC_DATA_SIZE));
    let low = (start & 0xf) as u8;
    e.mem.set_u32(out.addr(), start & 0xffff_fff0);
    e.mem.set_u8(out.addr() + 8, low);
    let bytes = if block == block_count.wrapping_sub(1) {
        e.mem.u32(a + LAST_BLOCK_BYTES)
    } else {
        e.mem.u32(a + BLOCK_BYTES)
    };
    e.mem
        .set_u32(out.addr() + 4, (u32::from(low) + bytes + 0xf) & 0xffff_fff0);
}
