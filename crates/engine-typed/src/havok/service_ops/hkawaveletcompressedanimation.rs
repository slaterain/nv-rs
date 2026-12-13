use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const LABEL_DECOMPRESS_BLOCK: u32 = 0x010e_b358;
const PROFILE_END: u32 = 0x010c_41f8;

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
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00e2fac0
pub fn hka_wavelet_compressed_animation_get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
    out: u32,
    count: u32,
) {
    let t = this.addr();
    e.mem.set_u8(out + 8, (t.to_le_bytes()[0]) & 0xf);
    e.mem.set_u32(out, t);
    e.mem.set_u32(out + 4, 0x70);
    let data = e.mem.u32(t + 0x64);
    e.mem.set_u32(out + 0xc, data);
    let size = e.mem.u32(t + 0x5c).wrapping_add(0xf) & 0xffff_fff0;
    e.mem.set_u32(out + 0x10, size);
    e.mem.set_u8(out + 0x14, (data.to_le_bytes()[0]) & 0xf);
    let block_size = e.mem.u32(t + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2fafa");
    }
    let block = frame / block_size;
    typed_call!(FAMILY,0x00e2_fa60, crate::havok::dispatch_ops::hkawaveletcompressedanimation::a_block_is_described_by_its_aligned_address_misalignment_and_rounded_size(e, this, block, out + 0x18));
    if count == 4 {
        let blocks = e.mem.u32(t + 0x58);
        if blocks == 0 {
            panic!("integer divide fault at 0x00e2fb17");
        }
        typed_call!(FAMILY,0x00e2_fa60, crate::havok::dispatch_ops::hkawaveletcompressedanimation::a_block_is_described_by_its_aligned_address_misalignment_and_rounded_size(e, this, block.wrapping_add(1) % blocks, out + 0x24));
    }
}

// Typed from 00e306d0
pub fn decompress_block_to_cache(
    e: &mut Engine,
    animation: u32,
    frame: u32,
    dest: u32,
    count: u32,
) {
    profile_record(e, LABEL_DECOMPRESS_BLOCK);
    let data = e.mem.u32(animation + 0x64);
    let low = u32::from(e.mem.u8(animation + 0x31));
    let high = u32::from(e.mem.u8(animation + 0x30));
    let block_size = e.mem.u32(animation + 0x2c);
    let minimums = e.mem.u32(animation + 0x38).wrapping_add(data);
    let ranges = e.mem.u32(animation + 0x3c).wrapping_add(data);
    let widths = e.mem.u32(animation + 0x40).wrapping_add(data);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e30746");
    }
    let block = frame / block_size;
    let table = e.mem.u32(animation + 0x54);
    let entry = e
        .mem
        .u32(table.wrapping_add(block.wrapping_mul(4)).wrapping_add(data));
    let stream = entry
        .wrapping_add(e.mem.u32(animation + 0x5c))
        .wrapping_add(data);
    typed_call!(
        FAMILY,
        0x00e3_00b0,
        crate::havok::dispatch_ops::hkawaveletcompressedanimation::decompress(
            e,
            dest,
            count,
            block_size,
            (high << 8) | low,
            minimums,
            ranges,
            widths,
            stream
        )
    );
    profile_record(e, PROFILE_END);
}
