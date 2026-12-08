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
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 16u32)
    );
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
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), 16u32)
        );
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

// Typed from 00a44a30
pub fn load_note(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_d610, &args![this, stream]);
    for offset in [8, TIME] {
        crate::geometry::lifecycle::read(e, stream.cast(), this.addr().wrapping_add(offset), 4, 4);
    }
}

// Typed from 00a44a90
pub fn save_note(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this, stream.addr())
    );
    for offset in [8, TIME] {
        crate::geometry::lifecycle::write(e, stream.cast(), this.addr().wrapping_add(offset), 4, 4);
    }
}

// Typed from 00a44af0
pub fn load_collection(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(0x00a5_d610, &args![this, stream]);
    let count_at = this.addr().wrapping_add(12);
    crate::geometry::lifecycle::read(e, stream.cast(), count_at, 2, 2);
    let count = u32::from(e.mem.u16(count_at));
    if count != 0 {
        let array = e.call(0x00aa_3e40, &args![0x011f_6238u32, 4 * count]).u32();
        e.mem.set_u32(this.addr().wrapping_add(8), array);
    }
    let mut index = 0;
    while index < u32::from(e.mem.u16(count_at)) {
        e.call(0x00a6_45b0, &args![stream]);
        index += 1;
    }
}

// Typed from 00a44b80
pub fn save_collection(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, this, stream.addr())
    );
    let count_at = this.addr().wrapping_add(12);
    crate::geometry::lifecycle::write(e, stream.cast(), count_at, 2, 2);
    let mut index = 0;
    while index < u32::from(e.mem.u16(count_at)) {
        let array = e.mem.u32(this.addr().wrapping_add(8));
        let note = e.mem.u32(array.wrapping_add(4 * index));
        e.vcall(stream.addr(), 0x30, &args![note]);
        index += 1;
    }
}

fn append_string(e: &mut Engine, strings: Ptr, slot: Ptr, value: u32) {
    let base = strings.addr();
    let index = u32::from(e.mem.u16(base.wrapping_add(10)));
    e.mem.set_u32(slot.addr(), value);
    if index >= u32::from(e.mem.u16(base.wrapping_add(8))) {
        let grow_by = u32::from(e.mem.u16(base.wrapping_add(14)));
        e.call(0x0096_ad30, &args![strings, index + grow_by]);
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(e, strings, index, slot)
    );
}

// Typed from 00a44bf0
pub fn note_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    const TYPE_LABEL: u32 = 0x0109_7e6c;
    e.call(0x00a5_d6e0, &args![this, strings]);
    e.with_stack(4, |e, slot| {
        let time = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(TIME)));
        let text = e.call(0x00a7_d550, &args![0x0109_7e74u32, time]).u32();
        append_string(e, strings, slot, text);
        if e.mem.u32(this.addr().wrapping_add(8)) == 1 {
            let grab = e
                .call(0x00a7_d5e0, &args![TYPE_LABEL, 0x0109_7dc4u32])
                .u32();
            append_string(e, strings, slot, grab);
        }
        let name = e
            .call(0x00a7_d5e0, &args![TYPE_LABEL, 0x0109_7e60u32])
            .u32();
        append_string(e, strings, slot, name);
    });
}
