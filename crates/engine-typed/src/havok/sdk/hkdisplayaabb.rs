use engine_core::prelude::*;
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
fn initialise(e: &mut Engine, this: u32) {
    assert_aligned(this);
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this + 0x50, 3);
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
const VTABLE: u32 = 0x010d_80d0;
fn store_vector(e: &mut Engine, address: u32, lanes: [u32; 4]) {
    assert_aligned(address);
    for (index, lane) in lanes.iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(index).expect("index fits in a game word"),
            *lane,
        );
    }
}
// Typed from 00de1170
pub fn hk_display_aabb_set_extents(e: &mut Engine, this: Ptr, minimum: Ptr, maximum: Ptr) {
    let extents = [(minimum.addr(), 0x60), (maximum.addr(), 0x70)];
    for (source, offset) in extents {
        assert_aligned(source);
        assert_aligned(this.addr() + offset);
        for word in 0..4 {
            let value = e.mem.u32(source + 4 * word);
            e.mem.set_u32(this.addr() + offset + 4 * word, value);
        }
    }
}

// Typed from 00de1190
pub fn construct_with_extents_copies_them_word_by_word(
    e: &mut Engine,
    this: Ptr,
    minimum: Ptr,
    maximum: Ptr,
) -> Ptr {
    initialise(e, this.addr());
    for word in 0..4 {
        let value = e.mem.u32(minimum.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 0x60 + 4 * word, value);
    }
    for word in 0..4 {
        let value = e.mem.u32(maximum.addr() + 4 * word);
        e.mem.set_u32(this.addr() + 0x70 + 4 * word, value);
    }
    this
}

// Typed from 00de1210
pub fn hk_display_aabb_construct(e: &mut Engine, this: Ptr) -> Ptr {
    initialise(e, this.addr());
    store_vector(e, this.addr() + 0x60, [0; 4]);
    store_vector(e, this.addr() + 0x70, [0; 4]);
    this
}
