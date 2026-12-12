use engine_core::prelude::*;
const BUILD_JACOBIAN_CONTACT: u32 = 0x00d7_2190;
const BUILD_JACOBIAN_NOT_CONTACT: u32 = 0x00d6_f460;
const HEADER_EPSILON: u32 = 0x010c_9300;
// Typed from 00d949a0
pub fn each_entry_loads_the_info_words_and_picks_the_builder_by_atoms_type(
    e: &mut Engine,
    job: u32,
    info: u32,
) -> u32 {
    let count = e.mem.i32(job.wrapping_add(4));
    let cursor_start = e.mem.u32(job.wrapping_add(0xc));
    let mut entry = e.mem.u32(job);
    // The local the callees update: the output cursor.
    let cursor = e.with_stack(8, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, cursor_start);
        let mut remaining = count;
        if count > 0 {
            loop {
                let atoms_entry = entry;
                let word = e.mem.u32(atoms_entry.wrapping_add(0xc));
                e.mem.set_u32(info.wrapping_add(0x38), word);
                let word = e.mem.u32(atoms_entry.wrapping_add(0x10));
                e.mem.set_u32(info.wrapping_add(0x3c), word);
                let first_index = u32::from(e.mem.u16(atoms_entry.wrapping_add(0x18)));
                let base = e.mem.u32(job.wrapping_add(8));
                entry = entry.wrapping_add(0x1c);
                e.mem.set_u32(
                    info.wrapping_add(0x30),
                    (first_index << 7).wrapping_add(base),
                );
                let second_index = u32::from(e.mem.u16(atoms_entry.wrapping_add(0x1a)));
                let base = e.mem.u32(job.wrapping_add(8));
                e.mem.set_u32(
                    info.wrapping_add(0x34),
                    (second_index << 7).wrapping_add(base),
                );
                let first_index = u32::from(e.mem.u16(atoms_entry.wrapping_add(0x18)));
                e.mem.set_u32(info.wrapping_add(0x6c), first_index);
                let second_index = u32::from(e.mem.u16(atoms_entry.wrapping_add(0x1a)));
                e.mem.set_u32(info.wrapping_add(0x70), second_index);
                let word = e.mem.u32(atoms_entry.wrapping_add(4));
                e.mem.set_u32(info.wrapping_add(0x60), word);
                let word = e.mem.u32(atoms_entry.wrapping_add(8));
                e.mem.set_u32(info.wrapping_add(0x64), word);
                let word = e.mem.u32(atoms_entry.wrapping_add(8));
                e.mem.set_u32(info.wrapping_add(0x74), word);
                let kind_word = u32::from(e.mem.u16(atoms_entry.wrapping_add(0x14)));
                let atoms = e.mem.u32(atoms_entry);
                if e.mem.u16(atoms) == 0x16 {
                    e.call(BUILD_JACOBIAN_CONTACT, &args![atoms, info, 1u32, local]);
                } else {
                    e.call(
                        BUILD_JACOBIAN_NOT_CONTACT,
                        &args![atoms, kind_word, info, local],
                    );
                }
                remaining = remaining.wrapping_sub(1);
                if remaining == 0 {
                    break;
                }
            }
        }
        e.mem.u32(local)
    });
    if e.mem.u8(job.wrapping_add(0x18)) == 0 {
        e.mem.set_u32(cursor, 0);
        return cursor;
    }
    let left = e.mem.u32(job.wrapping_add(0x10)).wrapping_sub(cursor) as i32;
    if left > 0 {
        let float = x87_load32(e.mem.u32(cursor));
        e.mem.set_u32(cursor.wrapping_add(4), left as u32);
        let epsilon = e.mem.f64(HEADER_EPSILON);
        let bits = store_float(rounded(float + epsilon));
        e.mem.set_u32(cursor, bits);
        e.mem.set_u8(cursor, 2);
    }
    cursor
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
