use engine_core::prelude::*;
const LOAD_FIXED_STRING: u32 = 0x00a6_4df0;
const LOAD_TRANSFORM: u32 = 0x00cf_0b00;
const NI_OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const STRING_CONSTRUCT: u32 = 0x0076_13f0;
const STRING_DESTRUCT: u32 = 0x0043_81b0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
fn array_bytes(count: u32) -> u32 {
    count.saturating_mul(4)
}
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}
const SCOPE_WORD: u32 = 0x2b4;
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}
fn stream_transfer(e: &mut Engine, object: u32, slot: u32, buffer: u32, size: u32) {
    let function = e.mem.u32(object + slot);
    let done = e.with_stack(4, |e, size_word| {
        e.mem.set_u32(size_word.addr(), size);
        e.call(function, &args![object, buffer, size, size_word, 1u32])
            .u32()
    });
    let count = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, count.wrapping_add(done));
}
// Typed from 00cc1730
pub fn bhk_pose_array_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let this = this.addr();
    let old = enter_scope(e);
    e.call(NI_OBJECT_LOAD_BINARY, &args![this, stream]);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, this + 8, 4);
    let names = e.mem.u32(this + 8);
    if names != 0 {
        let size = array_bytes(names).saturating_add(4);
        let block = e.call(POOL_ALLOCATE, &args![POOL, size]).u32();
        let array = if block == 0 {
            0
        } else {
            e.mem.set_u32(block, names);
            e.call(
                VECTOR_CONSTRUCTOR_ITERATOR,
                &args![block + 4, 4u32, names, STRING_CONSTRUCT, STRING_DESTRUCT],
            );
            block + 4
        };
        e.mem.set_u32(this + 0xc, array);
    }
    let mut index = 0u32;
    while index < e.mem.u32(this + 8) {
        let array = e.mem.u32(this + 0xc);
        e.call(LOAD_FIXED_STRING, &args![stream, array + index * 4]);
        index += 1;
    }
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, this + 0x10, 4);
    let poses = e.mem.u32(this + 0x10);
    if poses != 0 {
        let array = e
            .call(POOL_ALLOCATE, &args![POOL, array_bytes(poses)])
            .u32();
        e.mem.set_u32(this + 0x14, array);
    }
    let mut index = 0u32;
    while index < e.mem.u32(this + 0x10) {
        let pose = e.call(POOL_ALLOCATE, &args![POOL, 8u32]).u32();
        if pose != 0 {
            e.mem.set_u32(pose, 0);
            e.mem.set_u32(pose + 4, 0);
        }
        let slots = e.mem.u32(this + 0x14);
        e.mem.set_u32(slots + index * 4, pose);
        let pose = e.mem.u32(e.mem.u32(this + 0x14) + index * 4);
        let reader = e.mem.u32(stream + 0x24c);
        stream_transfer(e, reader, 8, pose, 4);
        let mut offset = 0u32;
        let mut done = 0u32;
        while done < e.mem.u32(pose) {
            let transforms = e.mem.u32(pose + 4);
            e.call(
                LOAD_TRANSFORM,
                &args![stream, transforms.wrapping_add(offset)],
            );
            offset = offset.wrapping_add(0x30);
            done += 1;
        }
        index += 1;
    }
    leave_scope(e, old);
}
