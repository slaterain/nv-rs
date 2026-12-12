use engine_core::prelude::*;
fn size_class(size: i32) -> Option<u32> {
    const LIMITS: [i32; 16] = [
        0x10, 0x20, 0x30, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0x100, 0x140, 0x200, 0x280, 0x400, 0x800,
        0x1000, 0x2000,
    ];
    LIMITS
        .iter()
        .position(|limit| size <= *limit)
        .map(|index| u32::try_from(index).expect("index fits in a game word") + 1)
}
// Typed from 00d2c100
pub fn the_tables_are_filled_from_the_sizes(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for n in 0..=0x28u32 {
        let size = n << 4;
        let class = size_class(size as i32).unwrap_or_else(|| {
            panic!("FalloutNV.exe executes INT3 at 00d2c1fe: size {size:#x} has no size class")
        });
        e.mem.set_u8(base + 0xd8 + n, class.to_le_bytes()[0]);
        e.mem.set_u32(base + 0x94 + class * 4, size);
    }
    let mut size = 0x400u32;
    let mut slot = base + 0x104;
    while (size as i32) < 0x2400 {
        let class = size_class(size as i32).unwrap_or_else(|| {
            panic!("FalloutNV.exe executes INT3 at 00d2c31e: size {size:#x} has no size class")
        });
        e.mem.set_u32(slot, class);
        e.mem.set_u32(base + 0x94 + class * 4, size);
        size += 0x400;
        slot += 4;
    }
}

// Typed from 00d2c3a0
pub fn the_setter_stores_both_words_or_clears_the_first(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    if first != 0 {
        e.mem.set_u32(this.addr() + 4, first);
        e.mem.set_u32(this.addr() + 8, second);
    } else {
        e.mem.set_u32(this.addr() + 4, 0);
    }
}
