//! Gamebryo animation notes and the collection that owns them.

use super::FAMILY;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The animation note keeps its time at +0xc.
const TIME: u32 = 0xc;

// Typed from 00a44840
pub fn return_self(_e: &mut Engine, this: Ptr, _unused: u32) -> Ptr {
    this
}

// Typed from 00a44920
pub fn collection_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(0x011f_3f00)
}

// Typed from 00a44930
pub fn parse_text_key(e: &mut Engine, this: Ptr, key: Ptr) -> bool {
    let time = x87_quiet_bits(e.mem.u32(key.addr()));
    e.mem.set_u32(this.addr().wrapping_add(TIME), time);
    true
}

// Typed from 00a44830
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_7bf4);
    e.call(0x00a5_d3d0, &args![this]);
}

// Typed from 00a44910
pub fn collection_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a5_d6e0, &args![this, strings]);
}

// Typed from 00a44850
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(0x00a5_d450, &args![this, clone, cloning]);
    let kind = e.mem.u32(this.addr().wrapping_add(8));
    e.mem.set_u32(clone.addr().wrapping_add(8), kind);
    let time = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(TIME)));
    e.mem.set_u32(clone.addr().wrapping_add(TIME), time);
}

// Typed from 00a44880
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_d470, &args![this, other]).bool()
        && e.mem.u32(this.addr().wrapping_add(8)) == e.mem.u32(other.addr().wrapping_add(8))
        && engine_core::x87::x87_load32(e.mem.u32(this.addr().wrapping_add(TIME)))
            == engine_core::x87::x87_load32(e.mem.u32(other.addr().wrapping_add(TIME)))
}

// Typed from 00a44940
pub fn create_collection(e: &mut Engine) -> Ptr {
    let object = e.call(0x00aa_13e0, &args![16u32]).u32();
    if object != 0 {
        e.call(0x00a5_d3a0, &args![object]);
        e.mem.set_u32(object, 0x0109_7dd4);
    }
    Ptr::new(object)
}

// Typed from 00a448c0
pub fn register_collection(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    let mut registered = e.call(0x00a5_d2f0, &args![this, stream]).bool();
    let mut index = 0;
    while index < u32::from(e.mem.u16(this.addr().wrapping_add(12))) && registered {
        let array = e.mem.u32(this.addr().wrapping_add(8));
        let note = e.mem.u32(array.wrapping_add(index * 4));
        registered = e.vcall(note, 0x54, &args![stream]).bool();
        index += 1;
    }
    registered
}

// Typed from 00a44970
pub fn destruct_collection(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_7dd4);
    let mut index = 0;
    while index < u32::from(e.mem.u16(this.addr().wrapping_add(12))) {
        let array = e.mem.u32(this.addr().wrapping_add(8));
        let note = e.mem.u32(array.wrapping_add(index * 4));
        if note != 0 {
            e.vcall(note, 0, &args![1u32]);
        }
        index += 1;
    }
    let array = e.mem.u32(this.addr().wrapping_add(8));
    e.call(0x00aa_4060, &args![0x011f_6238u32, array]);
    e.call(0x00a5_d3d0, &args![this]);
}

// Typed from 00a44a10
pub fn delete_collection(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a4_4970, destruct_collection(e, this));
    if flags & 1 != 0 {
        e.call(0x00aa_1460, &args![this, 16u32]);
    }
    this
}

// Typed from 00a449c0
pub fn link_collection(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this, stream.addr())
    );
    let mut index = 0;
    while index < u32::from(e.mem.u16(this.addr().wrapping_add(12))) {
        let linked = e.call(0x00a6_3430, &args![stream]).u32();
        let array = e.mem.u32(this.addr().wrapping_add(8));
        e.mem.set_u32(array.wrapping_add(index * 4), linked);
        // The store can change the array pointer if the stream links into the collection itself.
        let array = e.mem.u32(this.addr().wrapping_add(8));
        let linked = e.mem.u32(array.wrapping_add(index * 4));
        e.call(0x00fd_f1c0, &args![linked.wrapping_add(4)]);
        index += 1;
    }
}

// Typed from 00a84c70
pub fn register_note(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    e.call(0x00a5_d2f0, &args![this, stream]).bool()
}
