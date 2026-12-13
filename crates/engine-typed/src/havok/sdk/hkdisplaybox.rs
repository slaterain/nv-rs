use engine_core::prelude::*;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    assert_aligned(from);
    assert_aligned(to);
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn initialise(e: &mut Engine, this: u32) {
    assert_aligned(this);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0x50, 2);
    e.mem.set_u16(this + 6, 1);
    for offset in [0x10, 0x20, 0x30] {
        store_vector(e, this + offset, [0; 4]);
    }
    for offset in [0x10, 0x24, 0x38] {
        e.mem.set_u32(this + offset, 1.0f32.to_bits());
    }
    store_vector(e, this + 0x40, [0; 4]);
    e.mem.set_u32(this, VTABLE);
}
const VTABLE: u32 = 0x010d_8100;
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
fn store_vector(e: &mut Engine, address: u32, lanes: [u32; 4]) {
    assert_aligned(address);
    for (index, lane) in lanes.iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(index).expect("index fits in a game word"),
            *lane,
        );
    }
}
// Typed from 00de1f50
pub fn hk_display_box_construct(e: &mut Engine, this: Ptr, half_extents: Ptr) -> Ptr {
    initialise(e, this.addr());
    for word in 0..4 {
        let value = e.mem.u32(half_extents.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 0x60 + 4 * word, value);
    }
    copy_vector(e, half_extents.addr(), this.addr() + 0x60);
    this
}

// Typed from 00de1fc0
pub fn hk_display_box_construct_ov2(e: &mut Engine, this: Ptr) -> Ptr {
    initialise(e, this.addr());
    store_vector(e, this.addr() + 0x60, [0; 4]);
    this
}

// Typed from 00de2010
pub fn set_half_extents_and_transform_copies_the_five_vectors(
    e: &mut Engine,
    this: Ptr,
    half_extents: Ptr,
    transform: Ptr,
) {
    copy_vector(e, half_extents.addr(), this.addr() + 0x60);
    for row in 0..4 {
        copy_vector(
            e,
            transform.addr() + 0x10 * row,
            this.addr() + 0x10 * (row + 1),
        );
    }
}
