use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BLOCK_SIZE: u32 = 0x2c;
const DATA: u32 = 0x6c;
const NUM_FRAMES: u32 = 0x28;
const STATIC_DATA_SIZE: u32 = 0x44;
const BLOCK_BYTES: u32 = 0x64;
const BYTE_ARRAY: u32 = 0x40;
const FIRST_FLOAT_ARRAY: u32 = 0x38;
const LABEL_DECOMPRESS_BLOCK_CACHE: u32 = 0x010e_b77c;
const LABEL_END: u32 = 0x010c_41f8;
const QUANTISATION_BYTE_0: u32 = 0x30;
const QUANTISATION_BYTE_1: u32 = 0x31;
const SECOND_FLOAT_ARRAY: u32 = 0x3c;
fn profile_record(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00e34c10
pub fn get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
    out: Ptr,
    count: u32,
) {
    let a = this.addr();
    let o = out.addr();
    e.mem.set_u8(o + 8, (a & 0xf) as u8);
    e.mem.set_u32(o, a);
    e.mem.set_u32(o + 4, 0x80);
    let data = e.mem.u32(a + DATA);
    e.mem.set_u32(o + 0xc, data);
    let static_size = e.mem.u32(a + STATIC_DATA_SIZE).wrapping_add(0xf) & 0xffff_fff0;
    e.mem.set_u8(o + 0x14, (data & 0xf) as u8);
    e.mem.set_u32(o + 0x10, static_size);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let block = frame / block_size;
    let frames = e.mem.u32(a + NUM_FRAMES);
    let blocks = (frames.wrapping_add(block_size).wrapping_sub(1) as i32) / (block_size as i32);
    let blocks = blocks as u32;
    typed_call!(FAMILY,0x00e3_4bb0, crate::havok::dispatch_ops::hkadeltacompressedanimation::a_block_chunk_is_aligned_and_the_last_one_is_shorter(e, this, block, blocks, Ptr::<()>::new(o + 0x18)));
    if count == 4 {
        typed_call!(FAMILY,0x00e3_4bb0, crate::havok::dispatch_ops::hkadeltacompressedanimation::a_block_chunk_is_aligned_and_the_last_one_is_shorter(e, this, block.wrapping_add(1) % blocks, blocks, Ptr::<()>::new(o + 0x24)));
    }
}

// Typed from 00e34c90
pub fn get_max_size_of_combined_data_chunks(e: &mut Engine, this: Ptr) -> i32 {
    let a = this.addr();
    let frames = e.mem.u32(a + NUM_FRAMES);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let blocks = (frames.wrapping_add(block_size).wrapping_sub(1) as i32) / (block_size as i32);
    let blocks = blocks as u32;
    let mut maximum = 0i32;
    if blocks == 0 {
        return 0;
    }
    let static_size = e.mem.u32(a + STATIC_DATA_SIZE).wrapping_add(0xf) & 0xffff_fff0;
    // The exe's frame (`SUB ESP,0x14`, four pushes): 0x24 bytes, the chunk record at +0x18
    // (00e34cc9..00e34cd1).
    e.with_stack(0x24, |e, frame| {
        let chunk = frame.addr() + 0x18;
        let mut block = 0u32;
        loop {
            e.mem.set_u32(chunk, 0);
            e.mem.set_u32(chunk + 4, 0);
            e.mem.set_u8(chunk + 8, 0);
            typed_call!(FAMILY,0x00e3_4bb0, crate::havok::dispatch_ops::hkadeltacompressedanimation::a_block_chunk_is_aligned_and_the_last_one_is_shorter(e, this, block, blocks, Ptr::new(chunk)));
            let mut total = e
                .mem
                .u32(chunk + 4)
                .wrapping_add(static_size)
                .wrapping_add(0x80);
            if block < blocks.wrapping_sub(1) {
                typed_call!(FAMILY,0x00e3_4bb0, crate::havok::dispatch_ops::hkadeltacompressedanimation::a_block_chunk_is_aligned_and_the_last_one_is_shorter(e, this, block + 1, blocks, Ptr::new(chunk)));
                total = total.wrapping_add(e.mem.u32(chunk + 4));
            }
            if total as i32 > maximum {
                maximum = total as i32;
            }
            block += 1;
            if block >= blocks {
                break;
            }
        }
    });
    maximum
}

// Typed from 00e34d80
pub fn decompress_block_to_cache_ov2(e: &mut Engine, anim: Ptr, frame: u32, dest: Ptr, count: u32) {
    let a = anim.addr();
    profile_record(e, LABEL_DECOMPRESS_BLOCK_CACHE);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let num_frames = e.mem.u32(a + NUM_FRAMES);
    let mut block = frame / block_size;
    let mut in_block = block_size;
    if (block_size as i32) > (num_frames as i32) {
        in_block = num_frames;
        block = 0;
    }
    let first_frame = block_size.wrapping_mul(block);
    if (first_frame.wrapping_add(in_block) as i32) > (num_frames as i32) {
        in_block = num_frames.wrapping_sub(first_frame);
    }
    let data = e.mem.u32(a + DATA);
    // Only the low two bytes of this word are written; the other two are never read.
    let flags = u32::from(e.mem.u8(a + QUANTISATION_BYTE_0)) << 8
        | u32::from(e.mem.u8(a + QUANTISATION_BYTE_1));
    let first = e.mem.u32(a + FIRST_FLOAT_ARRAY).wrapping_add(data);
    let second = e.mem.u32(a + SECOND_FLOAT_ARRAY).wrapping_add(data);
    let widths = e.mem.u32(a + BYTE_ARRAY).wrapping_add(data);
    let block_data = e
        .mem
        .u32(a + BLOCK_BYTES)
        .wrapping_mul(block)
        .wrapping_add(e.mem.u32(a + STATIC_DATA_SIZE))
        .wrapping_add(data);
    typed_call!(
        FAMILY,
        0x00e3_49c0,
        crate::havok::dispatch_ops::hkadeltacompressedanimation::decompress_ov2(
            e,
            dest,
            count,
            block_size,
            in_block,
            flags,
            Ptr::new(first),
            Ptr::new(second),
            Ptr::new(widths),
            Ptr::new(block_data)
        )
    );
    profile_record(e, LABEL_END);
}
