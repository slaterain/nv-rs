//! Gamebryo animation notes and the collection that owns them.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::Engine;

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
    e.call(0x00a5_d3d0, &engine_core::args![this]);
}

// Typed from 00a44910
pub fn collection_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(0x00a5_d6e0, &engine_core::args![this, strings]);
}

// Typed from 00a44850
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    e.call(0x00a5_d450, &engine_core::args![this, clone, cloning]);
    let kind = e.mem.u32(this.addr().wrapping_add(8));
    e.mem.set_u32(clone.addr().wrapping_add(8), kind);
    let time = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(TIME)));
    e.mem.set_u32(clone.addr().wrapping_add(TIME), time);
}

// Typed from 00a44880
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(0x00a5_d470, &engine_core::args![this, other]).bool()
        && e.mem.u32(this.addr().wrapping_add(8)) == e.mem.u32(other.addr().wrapping_add(8))
        && engine_core::x87::x87_load32(e.mem.u32(this.addr().wrapping_add(TIME)))
            == engine_core::x87::x87_load32(e.mem.u32(other.addr().wrapping_add(TIME)))
}

// Typed from 00a44940
pub fn create_collection(e: &mut Engine) -> Ptr {
    let object = e.call(0x00aa_13e0, &engine_core::args![16u32]).u32();
    if object != 0 {
        e.call(0x00a5_d3a0, &engine_core::args![object]);
        e.mem.set_u32(object, 0x0109_7dd4);
    }
    Ptr::new(object)
}
