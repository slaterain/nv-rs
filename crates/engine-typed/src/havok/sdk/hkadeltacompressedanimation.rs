use engine_core::prelude::*;
const NUM_FRAMES: u32 = 0x28;
const BLOCK_SIZE: u32 = 0x2c;
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
const SLOT_SAMPLE_PARTIAL_TRACKS: u32 = 0x10;
const DATA: u32 = 0x6c;
const FLOATS_PER_FRAME: u32 = 0x34;
const SLOT_NUM_FRAMES: u32 = 0x20;
const IDENTITY_ROTATION: u32 = 0x010c_71b0;
const ONE: u32 = 0x0101_2068;
// Typed from 00e34990
pub fn get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + NUM_FRAMES)
}

// Typed from 00e349a0
pub fn get_num_data_chunks(e: &mut Engine, this: Ptr, frame: u32, _unused_2: u32) -> u32 {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    let position = frame % block_size;
    if position + 1 != block_size {
        3
    } else {
        4
    }
}

// Typed from 00e34a60
pub fn sample_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transforms: u32,
    floats: u32,
    cache: u32,
) {
    let transform_tracks = e.mem.u32(this.addr() + NUM_TRANSFORM_TRACKS);
    let float_tracks = e.mem.u32(this.addr() + NUM_FLOAT_TRACKS);
    e.vcall(
        this.addr(),
        SLOT_SAMPLE_PARTIAL_TRACKS,
        &args![
            f32::from_bits(x87_quiet_bits(time.to_bits())),
            transform_tracks,
            transforms,
            float_tracks,
            floats,
            cache
        ],
    );
}

// Typed from 00e34a90
pub fn sample_individual_float_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    dest: Ptr,
) {
    for index in 0..count {
        e.mem.set_u32(dest.addr() + 4 * index, 0);
    }
}

// Typed from 00e34b40
pub fn get_full_cache_key(e: &mut Engine, this: Ptr, frame: u32) -> u32 {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    (frame / block_size).wrapping_add(e.mem.u32(this.addr() + DATA))
}

// Typed from 00e34b50
pub fn clear_all_cache_keys(e: &mut Engine, this: Ptr, cache: Ptr) {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    let frames = e.vcall(this.addr(), SLOT_NUM_FRAMES, &args![]).u32();
    let size = e
        .mem
        .u32(this.addr() + FLOATS_PER_FRAME)
        .wrapping_mul(block_size)
        .wrapping_mul(4);
    let blocks = ((frames.wrapping_sub(1) as i32) / (block_size as i32)).wrapping_add(1);
    let mut block = 0i32;
    // The scratch byte is the top byte of a saved register slot on the stack.
    e.with_stack(8, |e, scratch| {
        while block < blocks {
            let key = e.mem.u32(this.addr() + DATA).wrapping_add(block as u32);
            e.vcall(cache.addr(), 0x14, &args![scratch.addr() + 3, key, size]);
            block += 1;
        }
    });
}

// Typed from 00e34d30
pub fn sample_individual_transform_tracks(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    count: u32,
    dest: Ptr,
) {
    let one = e.mem.u32(ONE);
    for track in 0..count {
        let at = dest.addr().wrapping_add(track.wrapping_mul(0x30));
        for lane in 0..4 {
            e.mem.set_u32(at + 4 * lane, 0);
            let rotation = e.mem.u32(IDENTITY_ROTATION + 4 * lane);
            e.mem.set_u32(at + 0x10 + 4 * lane, rotation);
            e.mem.set_u32(at + 0x20 + 4 * lane, one);
        }
    }
}
