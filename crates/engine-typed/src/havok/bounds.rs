//! The bounding boxes the broad phase and the terrain's tree ask for every frame: Havok's box of an
//! oriented box under a transform (`hkAabbUtil::calcAabb`, the convex shapes' and the height
//! field's boxes go through it), the convex vertices shape's and the sampled height field's
//! `getAabbImpl`, and the terrain tree's query: the grid cells under a box
//! (`getExtentsForQueryAabb`), the keys of their triangles (`queryAabbImpl`) and the collection's
//! next key.
//!
//! A box is its minimum (+0) and maximum (+0x10), four lanes each; a transform three rotation
//! columns and the translation (+0x30). A key of the terrain's collection is `(z * 0x8000 + x) *
//! 2`, plus 1 for the second triangle of the cell.

use super::{height_field, FAMILY};
use crate::native::to_float;
use crate::slot_target;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

/// The height field's box slot (+0x1c, `(transform, tolerance, &aabb)`) and its height slot.
const SLOT_AABB: u32 = 0x1c;
/// The transform the terrain's query hands the height field's box (`01268370`, `.data`, set at
/// start-up), the lane mask its clamps are ANDed with (`012684b0`, `.data`) and the four floats
/// 65536.0 that put a cell's integer part in the mantissa (`011b3ce0`, `.data`).
const QUERY_TRANSFORM: u32 = 0x0126_8370;
const LANE_MASK: u32 = 0x0126_84b0;
const MANTISSA_BIAS: u32 = 0x011b_3ce0;

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

/// `ANDPS` with the absolute mask (`01017d10`) and `XORPS` with the sign mask (`010c44d0`).
fn abs(v: f32) -> f32 {
    f32::from_bits(v.to_bits() & 0x7fff_ffff)
}

fn negated(v: f32) -> f32 {
    f32::from_bits(v.to_bits() ^ 0x8000_0000)
}

// Typed from 00d26230
/// `hkAabbUtil::calcAabb` (map name `calcAabb_ov3`; `cdecl(&transform, &half_extents, &centre,
/// tolerance, &aabb)`): the box of an oriented box with half extents `(hx, hy, hz)` around `(cx,
/// cy, cz)` under the transform (columns `a0`, `a1`, `a2` and the translation `t`), lane by lane
/// `extent = (|hx a0| + |hy a1|) + (|hz a2| + tolerance)` and `middle = (cx a0 + cy a1) + (cz a2 +
/// t)`; the maximum `middle + extent` is stored first, then the minimum `-extent + middle`.
pub fn calc_aabb(e: &mut Engine, transform: Ptr, half: Ptr, centre: Ptr, tolerance: f32, out: Ptr) {
    let (h, c, t) = (half.addr(), centre.addr(), transform.addr());
    let read3 = |e: &Engine, at: u32| [0u32, 4, 8].map(|k| e.mem.f32(at.wrapping_add(k)));
    let [hx, hy, hz] = read3(e, h);
    let [cx, cy, cz] = read3(e, c);
    let columns = [0u32, 0x10, 0x20, 0x30].map(|k| load(e, t.wrapping_add(k)));
    let mut low = [0.0f32; 4];
    let mut high = [0.0f32; 4];
    for lane in 0..4 {
        let (a0, a1, a2) = (columns[0][lane], columns[1][lane], columns[2][lane]);
        let extent = (abs(hx * a0) + abs(hy * a1)) + (abs(hz * a2) + tolerance);
        let middle = (cx * a0 + cy * a1) + (cz * a2 + columns[3][lane]);
        low[lane] = negated(extent) + middle;
        high[lane] = middle + extent;
    }
    store(e, out.addr().wrapping_add(0x10), high);
    store(e, out.addr(), low);
}

// Typed from 00d591d0
/// `hkpConvexVerticesShape::getAabbImpl` (Xbox PDB; `thiscall(this, &transform, tolerance,
/// &aabb)`): [`calc_aabb`] of the shape's box (half extents +0x20, centre +0x30) widened by the
/// radius (+0x10) plus `tolerance` (an x87 sum stored as a float).
pub fn convex_aabb(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, out: Ptr) {
    let at = this.addr();
    let margin = to_float(f64::from(e.mem.f32(at.wrapping_add(0x10))) + f64::from(tolerance));
    let (half, centre) = (
        Ptr::new(at.wrapping_add(0x20)),
        Ptr::new(at.wrapping_add(0x30)),
    );
    typed_call!(
        FAMILY,
        0x00d2_6230,
        calc_aabb(e, transform, half, centre, margin, out)
    );
}

// Typed from 00d249f0
/// `hkpSampledHeightFieldShape::getAabbImpl` (map name; `thiscall(this, &transform, tolerance,
/// &aabb)`): the height at (0, 0) is always asked first; while the height range (+0x54) is negative
/// (not yet computed) every sample of the grid (+0x10 by +0x14 points, both counts read again each
/// step) is asked too, and the lowest and highest (x87 compares: a NaN replaces both) scaled by
/// +0x24 and ordered give the middle height (+0x18) and the range. Then [`calc_aabb`] of half the
/// extents (+0x50) around `(half x, middle, half z, half w)`, both in a 32-byte local.
pub fn field_aabb(e: &mut Engine, this: Ptr, transform: Ptr, tolerance: f32, out: Ptr) {
    let at = this.addr();
    let mut lowest = height_field::height(e, at, 0, 0);
    let mut highest = lowest;
    if e.mem.f32(at.wrapping_add(0x54)) < 0.0 {
        let mut x = 0i32;
        while x < e.mem.i32(at.wrapping_add(0x10)) {
            let mut z = 0i32;
            while z < e.mem.i32(at.wrapping_add(0x14)) {
                let height = height_field::height(e, at, x, z as u32);
                if height.partial_cmp(&lowest) != Some(std::cmp::Ordering::Greater) {
                    lowest = height;
                }
                if highest.partial_cmp(&height) != Some(std::cmp::Ordering::Greater) {
                    highest = height;
                }
                z += 1;
            }
            x += 1;
        }
        let scale = f64::from(e.mem.f32(at.wrapping_add(0x24)));
        let lowest = to_float(scale * f64::from(lowest));
        let highest = to_float(scale * f64::from(highest));
        let (low, high) = if highest > lowest {
            (lowest, highest)
        } else if lowest > highest {
            (highest, lowest)
        } else {
            (highest, highest)
        };
        let middle = to_float((f64::from(high) + f64::from(low)) * 0.5);
        e.mem.set_f32(at.wrapping_add(0x18), middle);
        let range = to_float(f64::from(high) - f64::from(low));
        e.mem.set_f32(at.wrapping_add(0x54), range);
    }
    let half = load(e, at.wrapping_add(0x50)).map(|lane| lane * 0.5);
    let middle = f32::from_bits(x87_quiet_bits(e.mem.u32(at.wrapping_add(0x18))));
    let tolerance = x87_quiet(tolerance);
    e.with_stack(0x20, |e, block| {
        let centre = block.addr();
        let extents = centre.wrapping_add(0x10);
        store(e, centre, [half[0], middle, half[2], half[3]]);
        store(e, extents, half);
        let (extents, centre) = (Ptr::new(extents), Ptr::new(centre));
        typed_call!(
            FAMILY,
            0x00d2_6230,
            calc_aabb(e, transform, extents, centre, tolerance, out)
        );
    });
}

/// A height field's box (slot 0x1c): [`field_aabb`] directly when the slot holds it.
pub(super) fn field_box(e: &mut Engine, field: u32, transform: u32, tolerance: f32, out: u32) {
    if slot_target(e, field, SLOT_AABB) == 0x00d2_49f0 {
        let (this, transform, out) = (Ptr::new(field), Ptr::new(transform), Ptr::new(out));
        typed_call!(
            FAMILY,
            0x00d2_49f0,
            field_aabb(e, this, transform, tolerance, out)
        );
    } else {
        e.vcall(field, SLOT_AABB, &args![transform, tolerance, out]);
    }
}

// Typed from 00d26940
/// `hkpTriSampledHeightFieldBvTreeShape::getExtentsForQueryAabb` (Xbox PDB; `cdecl(&found, &aabb,
/// collection, &x_min, &x_max, &z_min, &z_max)`, `found` answered): the box widened by the
/// collection's radius (+0x20; stored back), clamped lane by lane to the height field's own box
/// (with the transform at `01268370` and no tolerance; `CMPLTPS` masks ANDed with the lane mask
/// `012684b0`; stored back). Nothing is found when the clamped maximum is not above the minimum in
/// one of lanes 0 to 2. Else each corner's cell: `(corner + offset(+0x40)) * scale(+0x30)` clamped
/// to `(columns - 2, 0, rows - 2, 0)` and to 0, plus 65536.0, its mantissa bits from bit 7 (16
/// bits); lane 0 the x, lane 2 the z.
#[allow(clippy::too_many_arguments)]
pub fn query_extents(
    e: &mut Engine,
    found: Ptr,
    aabb: Ptr,
    collection: Ptr,
    x_min: Ptr,
    x_max: Ptr,
    z_min: Ptr,
    z_max: Ptr,
) -> Ptr {
    let field = height_field::height_field(e, collection.addr());
    let radius = x87_quiet(e.mem.f32(collection.addr().wrapping_add(0x20)));
    let at = aabb.addr();
    let max = load(e, at.wrapping_add(0x10)).map(|lane| lane + radius);
    store(e, at.wrapping_add(0x10), max);
    let min = load(e, at).map(|lane| lane - radius);
    store(e, at, min);
    let (box_min, box_max) = e.with_stack(0x20, |e, local| {
        field_box(e, field, QUERY_TRANSFORM, 0.0, local.addr());
        (
            load(e, local.addr()),
            load(e, local.addr().wrapping_add(0x10)),
        )
    });
    let mask = [0u32, 4, 8, 12].map(|k| e.mem.u32(LANE_MASK.wrapping_add(k)));
    let pick = |take: bool, mask: u32, chosen: f32, other: f32| -> f32 {
        let m = if take { mask } else { 0 };
        f32::from_bits((m & chosen.to_bits()) | (!m & other.to_bits()))
    };
    let new_min: Vec4 =
        std::array::from_fn(|l| pick(min[l] < box_min[l], mask[l], box_min[l], min[l]));
    let new_max: Vec4 =
        std::array::from_fn(|l| pick(box_max[l] < max[l], mask[l], box_max[l], max[l]));
    store(e, at.wrapping_add(0x10), new_max);
    store(e, at, new_min);
    if (0..3).any(|lane| new_max[lane] <= new_min[lane]) {
        e.mem.set_u8(found.addr(), 0);
        return found;
    }
    let columns = e.mem.u32(field.wrapping_add(0x10)).wrapping_sub(2) as i32 as f32;
    let rows = e.mem.u32(field.wrapping_add(0x14)).wrapping_sub(2) as i32 as f32;
    let limit = [columns, 0.0, rows, 0.0];
    let offset = load(e, field.wrapping_add(0x40));
    let scale = load(e, field.wrapping_add(0x30));
    let bias = load(e, MANTISSA_BIAS);
    let cell = |corner: Vec4, lane: usize| -> u32 {
        let scaled = (offset[lane] + corner[lane]) * scale[lane];
        let below = if scaled < limit[lane] {
            scaled
        } else {
            limit[lane]
        };
        let clamped = if below > 0.0 { below } else { 0.0 };
        ((clamped + bias[lane]).to_bits() >> 7) & 0xffff
    };
    e.mem.set_u32(x_min.addr(), cell(new_min, 0));
    e.mem.set_u32(z_min.addr(), cell(new_min, 2));
    e.mem.set_u32(x_max.addr(), cell(new_max, 0));
    e.mem.set_u32(z_max.addr(), cell(new_max, 2));
    e.mem.set_u8(found.addr(), 1);
    found
}

/// The rejection test's two flags: `below` stays set while no sample is above the box's bottom,
/// `above` while none is below its top (x87 compares: a NaN clears neither).
struct Rejection {
    bottom: f32,
    top: f32,
    below: bool,
    above: bool,
}

impl Rejection {
    fn sample(&mut self, e: &mut Engine, field: u32, x: u32, z: u32) {
        let height = height_field::height(e, field, x as i32, z);
        let scaled = e.mem.f32(field.wrapping_add(0x24)) * height;
        if scaled > self.bottom {
            self.below = false;
        }
        if self.top > scaled {
            self.above = false;
        }
    }

    fn rejects(&self) -> bool {
        self.below || self.above
    }
}

/// Keys written to `keys`: each cell's key and then its second triangle's, each while there is
/// room (a signed count).
struct Keys {
    at: u32,
    most: i32,
    count: i32,
}

impl Keys {
    fn cell(&mut self, e: &mut Engine, key: u32) {
        for k in [key, key | 1] {
            if self.count >= self.most {
                return;
            }
            let slot = self.at.wrapping_add((self.count as u32).wrapping_mul(4));
            e.mem.set_u32(slot, k);
            self.count += 1;
        }
    }
}

// Typed from 00d26ba0
/// `hkpTriSampledHeightFieldBvTreeShape::queryAabbImpl` (Xbox PDB; `thiscall(this, &aabb, keys,
/// most)`): the cells [`query_extents`] finds under a copy of the box (in a 64-byte local) give
/// their keys, x by x and z by z (0 when nothing is found). With the rejection test on (+0x20) the
/// heights are sampled too (each cell while a flag holds, then the row and the column past the
/// last), and the answer is 0 unless both flags were cleared.
pub fn tree_query_aabb(e: &mut Engine, this: Ptr, aabb: Ptr, keys: Ptr, most: i32) -> i32 {
    let collection = e.mem.u32(this.addr().wrapping_add(0x18));
    let found = e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let bytes = e.mem.bytes(aabb.addr(), 0x20);
        e.mem.write(frame, &bytes);
        let found = frame.wrapping_add(0x20);
        let w = frame.wrapping_add(0x24);
        let [box_at, xs, xe, zs, ze] = [frame, w, w + 4, w + 8, w + 12].map(Ptr::new);
        typed_call!(
            FAMILY,
            0x00d2_6940,
            query_extents(
                e,
                Ptr::new(found),
                box_at,
                Ptr::new(collection),
                xs,
                xe,
                zs,
                ze
            )
        );
        if e.mem.u8(found) == 0 {
            return None;
        }
        let bounds = (e.mem.f32(frame + 4), e.mem.f32(frame + 0x14));
        let cells = [w, w + 4, w + 8, w + 12].map(|k| e.mem.u32(k));
        Some((bounds, cells))
    });
    let Some(((bottom, top), [x_min, x_max, z_min, z_max])) = found else {
        return 0;
    };
    let field = height_field::height_field(e, collection);
    let mut out = Keys {
        at: keys.addr(),
        most,
        count: 0,
    };
    let test = e.mem.u8(this.addr().wrapping_add(0x20)) != 0;
    let mut rejection = Rejection {
        bottom,
        top,
        below: true,
        above: true,
    };
    let mut x = x_min;
    while x <= x_max {
        let mut z = z_min;
        while z <= z_max {
            out.cell(e, ((z << 15).wrapping_add(x)).wrapping_mul(2));
            if test && rejection.rejects() {
                rejection.sample(e, field, x, z);
            }
            z = z.wrapping_add(1);
            if z == 0 {
                break;
            }
        }
        x = x.wrapping_add(1);
        if x == 0 {
            break;
        }
    }
    if !test {
        return out.count;
    }
    if x_min <= x_max && !rejection.rejects() {
        return out.count;
    }
    let (x_edge, z_edge) = (x_max.wrapping_add(1), z_max.wrapping_add(1));
    let mut x = x_min;
    while x <= x_edge {
        rejection.sample(e, field, x, z_edge);
        x = x.wrapping_add(1);
        if x == 0 {
            break;
        }
    }
    let mut z = z_min;
    while z <= z_edge {
        rejection.sample(e, field, x_edge, z);
        z = z.wrapping_add(1);
        if z == 0 {
            break;
        }
    }
    if rejection.rejects() {
        0
    } else {
        out.count
    }
}

// Typed from 00d263a0
/// The terrain collection's container's next key (slot 0x0c; `thiscall(this, key)`): an even key's
/// second triangle (`key | 1`); after an odd one the next cell, `x + 1`, and at the last column
/// (`columns - 1` of the height field at +8) column 0 of the next row, `0xffffffff` past the last
/// row (`rows - 1`).
pub fn next_key(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    if key & 1 == 0 {
        return key | 1;
    }
    let mut column = ((key >> 1) & 0x7fff) + 1;
    let field = e.mem.u32(this.addr().wrapping_add(8));
    let mut row = key >> 16;
    if column == e.mem.u32(field.wrapping_add(0x10)).wrapping_sub(1) {
        row = row.wrapping_add(1);
        column = 0;
        if row == e.mem.u32(field.wrapping_add(0x14)).wrapping_sub(1) {
            return 0xffff_ffff;
        }
    }
    ((row << 15).wrapping_add(column)).wrapping_mul(2)
}
