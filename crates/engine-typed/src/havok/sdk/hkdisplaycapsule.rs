use engine_core::prelude::*;
const VTABLE: u32 = 0x010c_e2cc;
fn assert_aligned(address: u32) {
    assert_eq!(
        address & 0xf,
        0,
        "MOVAPS address {address:#010x} is not 16-byte aligned"
    );
}
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    assert_aligned(from);
    assert_aligned(to);
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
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
// Typed from 00d22dc0
pub fn hk_display_capsule_construct(
    e: &mut Engine,
    this: Ptr,
    start: Ptr,
    end: Ptr,
    radius: f32,
    field_84: u32,
    field_88: u32,
) -> Ptr {
    let capsule = this.addr();
    assert_aligned(capsule);
    e.mem.set_u32(capsule + 8, 0);
    e.mem.set_u32(capsule + 0x50, 8);
    e.mem.set_u16(capsule + 6, 1);
    for offset in [0x10, 0x20, 0x30] {
        store_vector(e, capsule + offset, [0; 4]);
    }
    for offset in [0x10, 0x24, 0x38] {
        e.mem.set_u32(capsule + offset, 1.0f32.to_bits());
    }
    store_vector(e, capsule + 0x40, [0; 4]);
    e.mem.set_u32(capsule + 0x84, field_84);
    e.mem.set_u32(capsule + 0x88, field_88);
    e.mem.set_u32(capsule, VTABLE);
    copy_vector(e, start.addr(), capsule + 0x60);
    copy_vector(e, end.addr(), capsule + 0x70);
    e.mem.set_f32(capsule + 0x80, x87_quiet(radius));
    this
}
