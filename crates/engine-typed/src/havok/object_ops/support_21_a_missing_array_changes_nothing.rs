use engine_core::prelude::*;

// Typed from 00cafef0
pub fn a_missing_array_changes_nothing(e: &mut Engine, this: u32) {
    let mut cursor = e.mem.u32(this + 0x30);
    if cursor == 0 {
        return;
    }
    let first = x87_quiet(e.mem.f32(cursor + 8));
    let mut minimum = first;
    let mut maximum = first;
    let rows = e.mem.i32(this + 0x10);
    if rows > 0 {
        let columns = e.mem.i32(this + 0x14);
        for _ in 0..rows {
            for _ in 0..columns.max(0) {
                let value = x87_quiet(e.mem.f32(cursor + 8));
                if value.partial_cmp(&minimum) != Some(std::cmp::Ordering::Greater) {
                    minimum = value;
                }
                if maximum.partial_cmp(&value) != Some(std::cmp::Ordering::Greater) {
                    maximum = value;
                }
                cursor = cursor.wrapping_add(12);
            }
        }
    }
    let base = f64::from(e.mem.f32(this + 0x34));
    e.mem.set_f32(
        this + 0x1c,
        crate::native::to_float(base + f64::from(maximum)),
    );
    e.mem.set_f32(
        this + 0x18,
        crate::native::to_float(base + f64::from(minimum)),
    );
}
