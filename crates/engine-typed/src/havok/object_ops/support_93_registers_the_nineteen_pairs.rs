use engine_core::prelude::*;

// Typed from 00d46410
pub fn registers_the_nineteen_pairs(e: &mut Engine, table: Ptr) {
    for (first, second) in [
        (1u32, 0x12u32),
        (3, 0x12),
        (4, 0x12),
        (5, 0x12),
        (2, 0x12),
        (6, 0x12),
        (0xb, 0x12),
        (0xc, 0x12),
        (0x14, 0x12),
        (0x17, 7),
        (9, 7),
        (0xe, 7),
        (0x10, 7),
        (0x1e, 7),
        (0x1f, 7),
        (0xa, 8),
        (0x12, 0x1a),
        (0x1c, 0x19),
        (0xd, 0x19),
    ] {
        e.call(0x00cf_bf60, &args![table, first, second]);
    }
}
