use engine_core::prelude::*;

// Typed from 00da0010
pub fn the_pairs_are_sorted_by_key_and_stay_stable(
    e: &mut Engine,
    data: u32,
    count: i32,
    buffer: u32,
) {
    e.with_stack(0x2010, |e, frame| {
        let frame = frame.addr();
        // The histograms are zeroed first (four tables of 256 words).
        for table in [0x1010u32, 0x1810, 0x1410, 0x1c10] {
            for word in 0..0x100u32 {
                e.mem.set_u32(frame + table + 4 * word, 0);
            }
        }
        if count <= 0 {
            return;
        }
        // The groups of four elements of every pass.
        let groups = ((count as u32).wrapping_sub(1) >> 2).wrapping_add(1);
        let elements = groups.wrapping_mul(4);
        // Counting: the four key bytes of every element.
        let histograms = [0x1010u32, 0x1810, 0x1410, 0x1c10];
        for element in 0..elements {
            let key_at = data.wrapping_add(8 * element);
            for (byte, table) in histograms.iter().enumerate() {
                let digit = u32::from(e.mem.u8(
                    key_at.wrapping_add(u32::try_from(byte).expect("index fits in a game word")),
                ));
                let slot = frame + table + 4 * digit;
                let value = e.mem.u32(slot).wrapping_add(1);
                e.mem.set_u32(slot, value);
            }
        }
        // The first destination of each pass, then the running sums.
        let pointers = [0x0c10u32, 0x0810, 0x0410, 0x0010];
        let bases = [buffer, data, buffer, data];
        for (pointer_table, base) in pointers.iter().zip(bases) {
            e.mem.set_u32(frame + pointer_table, base);
        }
        for (count_table, pointer_table) in histograms.iter().zip(pointers) {
            for digit in 0..255u32 {
                let counted = e.mem.u32(frame + count_table + 4 * digit);
                let start = e.mem.u32(frame + pointer_table + 4 * digit);
                e.mem.set_u32(
                    frame + pointer_table + 4 * (digit + 1),
                    start.wrapping_add(counted.wrapping_mul(8)),
                );
            }
        }
        // The four passes: byte 0 from `data` into `buffer`, byte 1 back, byte 2 and byte 3.
        let passes = [
            (data, 0u32, pointers[0]),
            (buffer, 1, pointers[1]),
            (data, 2, pointers[2]),
            (buffer, 3, pointers[3]),
        ];
        for (source, byte, pointer_table) in passes {
            for element in 0..elements {
                let at = source.wrapping_add(8 * element);
                let key = e.mem.u32(at);
                let digit = u32::from(e.mem.u8(at.wrapping_add(byte)));
                let value = e.mem.u32(at.wrapping_add(4));
                let slot = frame + pointer_table + 4 * digit;
                let destination = e.mem.u32(slot);
                e.mem.set_u32(destination, key);
                e.mem.set_u32(destination.wrapping_add(4), value);
                e.mem.set_u32(slot, destination.wrapping_add(8));
            }
        }
    });
}

// Typed from 00da0760
pub fn stores_the_vtable_and_constructs_the_member_at_8(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_460c);
    e.call(0x00cb_0a70, &args![object.byte_add(8), flag]);
}

// Typed from 00da0780
pub fn stores_the_vtable_and_constructs_its_member(e: &mut Engine) -> u32 {
    e.with_stack(0x10, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010d_460c);
        e.call(0x00cb_0a70, &args![base + 0x8, 0u32]);
        e.mem.u32(base)
    })
}

// Typed from 00da07b0
pub fn stores_the_vtable_and_constructs_the_member_at_64(e: &mut Engine, object: Ptr, flag: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_461c);
    e.call(0x00cb_0a70, &args![object.byte_add(0x64), flag]);
}

// Typed from 00da07d0
pub fn stores_the_vtable_and_constructs_its_member_ov2(e: &mut Engine) -> u32 {
    e.with_stack(0x70, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, 0x010d_461c);
        e.call(0x00cb_0a70, &args![base + 0x64, 0u32]);
        e.mem.u32(base)
    })
}
