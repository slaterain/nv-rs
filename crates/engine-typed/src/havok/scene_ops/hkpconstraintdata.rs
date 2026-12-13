use engine_core::prelude::*;

// Typed from 00d21a60
pub fn hkp_constraint_data_get_constraint_info_util(
    e: &mut Engine,
    data: Ptr,
    size: u32,
    out: Ptr,
) {
    let record = out.addr();
    e.mem.set_u32(record + 0x10, data.addr());
    e.mem.set_u32(record + 0x14, size);
    for i in 0..4 {
        e.mem.set_u32(record + 4 * i, 0);
    }
    if e.mem.u16(data.addr()) == 0x16 {
        let n = u32::from(e.mem.u16(data.addr() + 4));
        let base = (n >> 1) * 0x70 + (n & 1) * 0x30 + 0x80;
        let total = base + 0x20;
        e.mem.set_u32(record + 4, base);
        e.mem.set_u32(record, total);
        e.mem.set_u32(record + 8, n + 2);
        e.mem.set_u32(record + 0xc, n + 3);
        if n >= 2 {
            e.mem.set_u32(record + 0xc, n + 4);
            e.mem.set_u32(record + 8, n + 3);
            e.mem.set_u32(record + 4, total);
        }
        return;
    }
    let end = data.addr().wrapping_add(size);
    e.mem.set_u32(record + 4, 0x10);
    let mut cursor = data.addr();
    if cursor >= end {
        return;
    }
    loop {
        let top = cursor;
        let mut kind = u32::from(e.mem.u16(cursor));
        loop {
            // (bytes for out[1], out[2], out[3], cursor advance)
            let step: (u32, u32, u32, u32) = match kind {
                _ if kind > 0x1b => break,
                0 => {
                    let aligned = cursor.wrapping_add(0xf) & 0xffff_fff0;
                    assert!(
                        aligned != cursor,
                        "00d21a60 loops forever on an aligned type-0 atom at {cursor:08x}"
                    );
                    cursor = aligned;
                    kind = u32::from(e.mem.u16(cursor));
                    continue;
                }
                1 | 23..=27 => return,
                21 | 22 => break,
                2 => (0, 0, 0, 0x90),
                3 => (0, 0, 0, 0x30),
                4 => (0, 0, 0, 0x70),
                5 => (0x90, 3, 3, 8),
                6 => (0x30, 1, 1, 8),
                7 => (0x30, 1, 1, 4),
                8 | 9 => (0x40, 1, 1, 0xc),
                10 => (0x40, 1, 2, 8),
                11 => (0x50, 1, 3, 0x10),
                12 => (0x60, 2, 2, 4),
                13 => {
                    let n = u32::from(e.mem.u8(cursor + 3));
                    (n * 0x30, n, n, 4)
                }
                14 => (0x30, 1, 1, 0x10),
                15 | 16 => (0x30, 1, 1, 0x14),
                17 => {
                    let n = u32::from(e.mem.u8(cursor + 4));
                    (n * 0x30, n, 2 * n, 0xc)
                }
                18 => (0x40, 1, 3, 0x14),
                19 => (0xc0, 3, 9, 0x50),
                20 => (0x40, 1, 1, 0x40),
                _ => unreachable!("type {kind} is handled above"),
            };
            for (i, add_lanes) in [step.0, step.1, step.2].into_iter().enumerate() {
                let field = record + 4 + 4 * u32::try_from(i).expect("index fits in a game word");
                let value = e.mem.u32(field).wrapping_add(add_lanes);
                e.mem.set_u32(field, value);
            }
            cursor = cursor.wrapping_add(step.3);
            break;
        }
        if cursor >= end {
            return;
        }
        assert!(
            cursor != top,
            "00d21a60 loops forever on an atom of type {kind} at {cursor:08x}"
        );
    }
}
