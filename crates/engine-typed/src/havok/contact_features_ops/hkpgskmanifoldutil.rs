use engine_core::prelude::*;

// Typed from 00dae220
pub fn hkgsk_manifold_remove_point(e: &mut Engine, manifold: Ptr) {
    let m = manifold.addr();
    let count = u32::from(e.mem.u8(m + 2));
    let mut flags = [0u8; 16];
    for point in 0..count {
        let p = m + 8 * point;
        let sum = u32::from(e.mem.u8(p + 5)) + u32::from(e.mem.u8(p + 4));
        flags[usize::from(e.mem.u8(p + 8) >> 4)] = 1;
        flags[usize::from(e.mem.u8(p + 9) >> 4)] = 1;
        if sum >= 3 {
            flags[usize::from(e.mem.u8(p + 10) >> 4)] = 1;
        }
        if sum == 4 {
            flags[usize::from(e.mem.u8(p + 11) >> 4)] = 1;
        }
    }
    let ids = m + count * 8 + 4;
    let total = usize::from(e.mem.u8(m + 1)) + usize::from(e.mem.u8(m));
    let mut prefix = vec![0u32; total.max(16)];
    let mut running = 0u32;
    let mut kept = 0u32;
    for (slot, entry) in prefix.iter_mut().enumerate().take(total) {
        *entry = running;
        if flags.get(slot).copied().unwrap_or(0) != 0 {
            let id = e
                .mem
                .u16(ids + 2 * u32::try_from(slot).expect("index fits in a game word"));
            e.mem.set_u16(ids + 2 * kept, id);
            kept += 1;
            running += 0x10;
        }
    }
    let first = prefix.get(usize::from(e.mem.u8(m))).copied().unwrap_or(0) >> 4;
    let first_low = first.to_le_bytes()[0];
    let second_low = (kept.to_le_bytes()[0]).wrapping_sub(first_low);
    e.mem.set_u8(m, first_low);
    e.mem.set_u8(m + 1, second_low);
    if e.mem.u8(m + 2) != 0 {
        let mut point = 0u32;
        loop {
            for byte in 8..12 {
                let address = m + 8 * point + byte;
                let slot = usize::from(e.mem.u8(address) >> 4);
                let recorded = prefix.get(slot).copied().unwrap_or(0);
                e.mem.set_u8(address, recorded.to_le_bytes()[0]);
            }
            point += 1;
            if point >= u32::from(e.mem.u8(m + 2)) {
                break;
            }
        }
    }
}
