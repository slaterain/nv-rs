use super::layouts::HkpTriSampledHeightFieldBvTreeShape;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
struct Rejection {
    min_y: f32,
    max_y: f32,
    all_below: bool,
    all_above: bool,
}
fn append_key(e: &mut Engine, array: u32, key: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem.set_u32(data.wrapping_add(size.wrapping_mul(4)), key);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn query_cells(e: &mut Engine, collection: Ptr, aabb: Ptr) -> Option<(f32, f32, Cells)> {
    e.with_stack(0x40, |e, frame| {
        let bytes = e.mem.bytes(aabb.addr(), 0x20);
        e.mem.write(frame.addr(), &bytes);
        let found = frame.addr() + 0x20;
        let words = frame.addr() + 0x24;
        typed_call!(
            FAMILY,
            0x00d2_6940,
            crate::havok::bounds::query_extents(
                e,
                Ptr::new(found),
                frame,
                collection,
                Ptr::new(words),
                Ptr::new(words + 4),
                Ptr::new(words + 8),
                Ptr::new(words + 12)
            )
        );
        if e.mem.u8(found) == 0 {
            return None;
        }
        Some((
            e.mem.f32(frame.addr() + 4),
            e.mem.f32(frame.addr() + 0x14),
            Cells {
                x_min: e.mem.u32(words),
                x_max: e.mem.u32(words + 4),
                z_min: e.mem.u32(words + 8),
                z_max: e.mem.u32(words + 12),
            },
        ))
    })
}
fn walk_cells(e: &mut Engine, cells: Cells, emit: &mut dyn FnMut(&mut Engine, u32)) {
    let mut x = cells.x_min;
    if x > cells.x_max {
        return;
    }
    loop {
        if cells.z_min <= cells.z_max {
            let mut key = ((cells.z_min << 15).wrapping_add(x)).wrapping_mul(2);
            let mut left = cells.z_max.wrapping_sub(cells.z_min).wrapping_add(1);
            loop {
                emit(e, key);
                key = key.wrapping_add(0x10000);
                left = left.wrapping_sub(1);
                if left == 0 {
                    break;
                }
            }
        }
        x = x.wrapping_add(1);
        if x > cells.x_max {
            break;
        }
    }
}
fn walk_cells_sampling(
    e: &mut Engine,
    height_field: u32,
    cells: Cells,
    rejection: &mut Rejection,
    emit: &mut dyn FnMut(&mut Engine, u32),
) -> bool {
    if cells.x_min <= cells.x_max {
        let mut x = cells.x_min;
        loop {
            if cells.z_min <= cells.z_max {
                let mut key = ((cells.z_min << 15).wrapping_add(x)).wrapping_mul(2);
                let mut z = cells.z_min;
                loop {
                    emit(e, key);
                    if rejection.rejects() {
                        rejection.sample(e, height_field, x, z);
                    }
                    z = z.wrapping_add(1);
                    key = key.wrapping_add(0x10000);
                    if z > cells.z_max {
                        break;
                    }
                }
            }
            x = x.wrapping_add(1);
            if x > cells.x_max {
                break;
            }
        }
        if !rejection.rejects() {
            return true;
        }
    }
    let x_edge = cells.x_max.wrapping_add(1);
    let z_edge = cells.z_max.wrapping_add(1);
    if cells.x_min <= x_edge {
        let mut x = cells.x_min;
        loop {
            rejection.sample(e, height_field, x, z_edge);
            x = x.wrapping_add(1);
            if x > x_edge {
                break;
            }
        }
    }
    if cells.z_min <= z_edge {
        let mut z = cells.z_min;
        loop {
            rejection.sample(e, height_field, x_edge, z);
            z = z.wrapping_add(1);
            if z > z_edge {
                break;
            }
        }
    }
    !rejection.rejects()
}
struct Cells {
    x_min: u32,
    x_max: u32,
    z_min: u32,
    z_max: u32,
}
// Typed from 00d26e50
pub fn query_aabb(
    e: &mut Engine,
    this: Ptr<HkpTriSampledHeightFieldBvTreeShape>,
    aabb: Ptr,
    hits: Ptr,
) {
    let collection = e.get(this, HkpTriSampledHeightFieldBvTreeShape::m_child_shape);
    let Some((min_y, max_y, cells)) = query_cells(e, collection, aabb) else {
        return;
    };
    let height_field = typed_call!(
        FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, collection)
    )
    .addr();
    let original_size = e.mem.u32(hits.addr() + 4);
    let want_test = e.get(
        this,
        HkpTriSampledHeightFieldBvTreeShape::m_want_aabb_rejection_test,
    );
    let array = hits.addr();
    let mut emit = |e: &mut Engine, key: u32| {
        append_key(e, array, key);
        append_key(e, array, key | 1);
    };
    if want_test == 0 {
        walk_cells(e, cells, &mut emit);
        return;
    }
    let mut rejection = Rejection {
        min_y,
        max_y,
        all_below: true,
        all_above: true,
    };
    if walk_cells_sampling(e, height_field, cells, &mut rejection, &mut emit) {
        return;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    let wanted = original_size as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                new_capacity,
                4u32 as i32
            )
        );
    }
    e.mem.set_u32(array + 4, original_size);
}

impl Rejection {
    /// The height at cell corner `(x, z)` times the height field's scale (`+0x24`); then the
    /// two `FCOM`s clear the flags on a strict, ordered compare.
    fn sample(&mut self, e: &mut Engine, height_field: u32, x: u32, z: u32) {
        let height = e.vcall(height_field, 0x34, &args![x, z]).f32();
        let scaled = e.mem.f32(height_field + 0x24) * height;
        if scaled > self.min_y {
            self.all_below = false;
        }
        if self.max_y > scaled {
            self.all_above = false;
        }
    }

    fn rejects(&self) -> bool {
        self.all_below || self.all_above
    }
}
