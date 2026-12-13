//! The kd-tree ray cast job utilities: splitting a build into jobs, transposing the bundle's rows
//! into column sets, one ray's cast object, and the bundle cast that hands its frame to the kd-tree
//! walk.
//!
//! The stack frames are modelled as one zeroed block each (the exe leaves what it does not write
//! uninitialised; the callees get pointers into the block at the same offsets from the frame's low
//! end `L` (the stack pointer after the prologue)).

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

type Vec4 = [f32; 4];

fn load(e: &Engine, at: u32) -> Vec4 {
    [0u32, 4, 8, 12].map(|lane| e.mem.f32(at.wrapping_add(lane)))
}

fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in (0u32..).zip(v) {
        e.mem.set_f32(at.wrapping_add(4 * lane), value);
    }
}

/// `SHUFPS dst, src, imm`: lanes 0 and 1 from `dst`, lanes 2 and 3 from `src`.
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

/// The kd-tree single ray cast (`00d98ca0`, cdecl `(out byte, tree, ray, ray + 0x10,
/// collector)`) and the kd-tree bundle cast (`00d99570`, cdecl `(out byte, tree, rows, rows,
/// collector, table entry)`).
const KD_TREE_CAST_RAY: u32 = 0x00d9_8ca0;
const KD_TREE_CAST_BUNDLE: u32 = 0x00d9_9570;
/// The bundle cast collector's constructor (`00e4dde0`, `this` = the collector) and its
/// `getHitFractions` (`00e4dd90`, `this` = the collector, one stack argument: the out array).
const BUNDLE_COLLECTOR_CONSTRUCT: u32 = 0x00e4_dde0;
const BUNDLE_COLLECTOR_GET_HIT_FRACTIONS: u32 = 0x00e4_dd90;
/// Vtables the single ray cast's stack object holds, and the ray hit collector's.
const CAST_VTABLES: [u32; 4] = [0x010d_baf8, 0x010d_bae4, 0x010d_bad8, 0x010d_bacc];
const RAY_HIT_COLLECTOR_VTABLE: u32 = 0x010d_bb04;
/// The global the collector set-up stores the address of `00e2b9b0` in (a function pointer).
const COLLECTOR_CALLBACK_SLOT: u32 = 0x0126_ec04;
const COLLECTOR_CALLBACK: u32 = 0x00e2_b9b0;
/// Table of words indexed by the number of rays in the bundle (`011b3830`).
const BUNDLE_TABLE: u32 = 0x011b_3830;

// Typed from 00e2aa70
/// `hkKdTreeRayCastJobUtil::initializeBuildSetupJobs` (Xbox PDB), cdecl: `count` is first
/// limited to `total` (signed compare), then `total / count` (signed; `IDIV` faults when
/// `count` is 0, which panics here) is the share of each job. The first job (`0x70` bytes at
/// `jobs`) gets `p4` at `+0x10`, `first` at `+0x50`, `p3` at `+0x54`, 0 at `+0x58` and the share
/// at `+0x5c`; the others are copies of it with their own `+0x58` (the running start) and
/// `+0x5c` (the start of the next), and the last job's `+0x5c` is `total`. Parameters in
/// stack order: `first`, `total`, `p3`, `p4`, `count`, `jobs`.
pub fn initialize_build_setup_jobs(
    e: &mut Engine,
    first: u32,
    total: i32,
    p3: u32,
    p4: u32,
    count: i32,
    jobs: Ptr,
) {
    let count = count.min(total);
    let share = total
        .checked_div(count)
        .unwrap_or_else(|| panic!("00e2aa70: IDIV of {total} by {count} faults"));
    let base = jobs.addr();
    e.mem.set_u32(base.wrapping_add(0x10), p4);
    e.mem.set_u32(base.wrapping_add(0x50), first);
    e.mem.set_u32(base.wrapping_add(0x54), p3);
    e.mem.set_u32(base.wrapping_add(0x58), 0);
    e.mem.set_u32(base.wrapping_add(0x5c), share as u32);
    if count > 1 {
        let mut start = share;
        let mut job = base.wrapping_add(0x70);
        for _ in 1..count {
            let copy = e.mem.bytes(base, 0x70);
            e.mem.write(job, &copy);
            e.mem.set_u32(job.wrapping_add(0x58), start as u32);
            start = start.wrapping_add(share);
            e.mem.set_u32(job.wrapping_add(0x5c), start as u32);
            job = job.wrapping_add(0x70);
        }
    }
    let last = (count.wrapping_mul(0x70) as u32)
        .wrapping_add(base)
        .wrapping_sub(0x14);
    e.mem.set_u32(last, total as u32);
}

// Typed from 00e2ab00
/// Unnamed in the map (unconfirmed meaning): copies the rows at `+0x00`, `+0x30`, `+0x60` of
/// `source` to the first output and the rows at `+0x10`, `+0x40`, `+0x70` to the second, then
/// transposes each output's three rows together with a fourth row (`source + 0x90` for the first,
/// `source + 0xA0` for the second) into three columns, in place. Cdecl: `(source, first, second)`.
pub fn transpose_rows(e: &mut Engine, source: Ptr, first: Ptr, second: Ptr) {
    let (src, a, b) = (source.addr(), first.addr(), second.addr());
    for (out, from) in [(a, 0x00), (b, 0x10)] {
        for row in 0..3 {
            let v = load(e, src.wrapping_add(from + 0x30 * row));
            store(e, out.wrapping_add(0x10 * row), v);
        }
    }
    let fourth_a = load(e, src.wrapping_add(0x90));
    let fourth_b = load(e, src.wrapping_add(0xa0));
    for (out, fourth) in [(a, fourth_a), (b, fourth_b)] {
        let row0 = load(e, out);
        let row1 = load(e, out.wrapping_add(0x10));
        let row2 = load(e, out.wrapping_add(0x20));
        let low01 = shufps(row0, row1, 0x44);
        let high01 = shufps(row0, row1, 0xee);
        let low23 = shufps(row2, fourth, 0x44);
        let high23 = shufps(row2, fourth, 0xee);
        store(e, out.wrapping_add(0x10), shufps(low01, low23, 0xdd));
        store(e, out.wrapping_add(0x20), shufps(high01, high23, 0x88));
        store(e, out, shufps(low01, low23, 0x88));
    }
}

// Typed from 00e2abf0
/// Unnamed in the map (unconfirmed): casts one ray through the kd-tree `tree` (nothing when it
/// is 0). The ray is the record `ray` (its `+0x10` is the end point, `+0x20` a flag byte,
/// `+0x24` and `+0x30` floats, `+0x3C` a flag byte telling whether hits are collected); the
/// stack object handed to the cast (`00d98ca0`) holds the four vtables, `limit` (`+0x20`), 1.0
/// (`+0x24`), the ray twice (`+0x2C`, `+0x30`), `ray + 0x30` twice (`+0x34`, `+0x38`),
/// `ray + 0x24` (`+0x60`), `limit + 0x10` when the flag byte at `ray + 0x20` is set and `limit`
/// is not 0 (`+0x64`) and the collector (`+0x70`). The collector is `collector` (when the hit
/// flag is set and `collector` is not 0: 1.0 at `+4`, the vtable `010dbb04`, `ray + 0x30` at
/// `+8` and `+0xC`, `ray + 0x34` at `+0x10`, zeros at `+0x14` and `+0x18`); when the hit flag is
/// set the global at `0126ec04` is set to `00e2b9b0`. Cdecl: `(tree, ray, limit, collector)`.
///
/// The cast's first argument is the stack byte at `L + 0xF`; the object is not initialised
/// beyond the words above, so the callee sees whatever else the frame holds (zeros here).
pub fn cast_one_ray(e: &mut Engine, tree: u32, ray: Ptr, limit: u32, collector: Ptr) {
    if tree == 0 {
        return;
    }
    let ray_at = ray.addr();
    e.with_stack(0x90, |e, frame| {
        let l = frame.addr();
        let ray_flag = e.mem.u8(ray_at.wrapping_add(0x20));
        let float_30 = e.mem.u32(ray_at.wrapping_add(0x30));
        e.mem.set_f32(l.wrapping_add(0x24), 1.0);
        e.mem.set_u32(l.wrapping_add(0x34), float_30);
        e.mem.set_u32(l.wrapping_add(0x38), float_30);
        let float_24 = e.mem.u32(ray_at.wrapping_add(0x24));
        e.mem.set_u32(l.wrapping_add(0x60), float_24);
        let masked = if ray_flag != 0 { limit } else { 0 };
        for (slot, vtable) in (0u32..).zip(CAST_VTABLES) {
            e.mem.set_u32(l.wrapping_add(0x10 + 4 * slot), vtable);
        }
        e.mem.set_u8(l.wrapping_add(0x28), 0);
        e.mem.set_u32(l.wrapping_add(0x20), limit);
        e.mem.set_u32(l.wrapping_add(0x30), ray_at);
        e.mem.set_u32(l.wrapping_add(0x2c), ray_at);
        if masked == 0 {
            e.mem.set_u32(l.wrapping_add(0x64), 0);
        } else {
            e.mem
                .set_u32(l.wrapping_add(0x64), masked.wrapping_add(0x10));
        }
        if e.mem.u8(ray_at.wrapping_add(0x3c)) == 0 {
            e.mem.set_u32(l.wrapping_add(0x70), 0);
        } else if collector.addr() != 0 {
            let at = collector.addr();
            let float_34 = e.mem.u32(ray_at.wrapping_add(0x34));
            e.mem.set_f32(at.wrapping_add(4), 1.0);
            e.mem.set_u32(at, RAY_HIT_COLLECTOR_VTABLE);
            e.mem.set_u32(at.wrapping_add(8), float_30);
            e.mem.set_u32(at.wrapping_add(0xc), float_30);
            e.mem.set_u32(at.wrapping_add(0x10), float_34);
            e.mem.set_u32(at.wrapping_add(0x14), 0);
            e.mem.set_u32(at.wrapping_add(0x18), 0);
            e.mem.set_u32(l.wrapping_add(0x70), at);
            e.set_global(COLLECTOR_CALLBACK_SLOT, COLLECTOR_CALLBACK);
        } else {
            e.mem.set_u32(l.wrapping_add(0x70), 0);
            e.set_global(COLLECTOR_CALLBACK_SLOT, COLLECTOR_CALLBACK);
        }
        e.call(
            KD_TREE_CAST_RAY,
            &args![
                l.wrapping_add(0xf),
                tree,
                ray_at,
                ray_at.wrapping_add(0x10),
                l.wrapping_add(0x14)
            ],
        );
    });
}

/// One ray record of the bundle cast, copied between the caller's rays and the frame (the
/// same offsets on both sides): the vector at `+0x00`, the float at `+0x10` through the x87
/// stack (a signalling NaN is quieted), the words from `+0x14` to `+0x40`, and the word at
/// `+0x50`.
fn copy_ray_record(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let v = e.mem.u32(from.wrapping_add(4 * word));
        e.mem.set_u32(to.wrapping_add(4 * word), v);
    }
    let quiet = x87_quiet_bits(e.mem.u32(from.wrapping_add(0x10)));
    e.mem.set_u32(to.wrapping_add(0x10), quiet);
    for offset in (0x14..=0x40).step_by(4) {
        let v = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), v);
    }
    let v = e.mem.u32(from.wrapping_add(0x50));
    e.mem.set_u32(to.wrapping_add(0x50), v);
}

// Typed from 00e2acf0
/// `hkTreeRayCastJobUtil::castRayBundleKdTree` (Xbox PDB), cdecl `(tree, bundle, p3, hits)`:
/// nothing when `tree` is 0. The `bundle` holds the number of rays at `+0xC0` (at most four
/// are expected), a flag byte at `+0xC4`, one pointer per ray at `+0xC8` and one word per ray
/// at `+0xE0`; its rows at `+0x00` to `+0x70` and `+0x90`/`+0xA0` are what `00e2ab00` turns
/// into the two column sets. The frame gets: four ray records of `0x60` bytes from `L + 0x190`
/// (initialised with 1.0 at `+0x10`, -1 at `+0x14` and `+0x20`, 0 at `+0x40` and `+0x50`, then
/// the rays' own records copied in), four `0x30`-byte ray slots from `L + 0x20`, the bundle's
/// words saved at `L + 0xF0` while the hit fractions `hits` stand in their place in the
/// records' `+0x10`, the collector (constructed by `00e4dde0` at `L + 0x100`, with `p3` at
/// `+4`, the slots at `+0xC` and the bundle's fields at `+0x70`, `+0x84`, `+0x88`, `+0x8C`),
/// and the two column sets (`L + 0x310`, `L + 0x340`). `00d99570` casts the bundle (its last
/// argument is the word of `011b3830` for the ray count), the records and words are copied back
/// out and the collector's `getHitFractions` (`00e4dd90`) fills `hits`.
pub fn cast_ray_bundle(e: &mut Engine, tree: u32, bundle: Ptr, p3: u32, hits: Ptr) {
    if tree == 0 {
        return;
    }
    let esi = bundle.addr();
    e.with_stack(0x380, |e, frame| {
        let l = frame.addr();
        let count = e.mem.i32(esi.wrapping_add(0xc0));
        e.mem.set_f32(l.wrapping_add(0x1a0), 1.0);
        e.mem.set_f32(l.wrapping_add(0x200), 1.0);
        e.mem.set_f32(l.wrapping_add(0x260), 1.0);
        e.mem.set_f32(l.wrapping_add(0x2c0), 1.0);
        for (minus_one, zero) in [
            (0x1a4, 0x1d0),
            (0x1b0, 0x1e0),
            (0x204, 0x230),
            (0x210, 0x240),
            (0x264, 0x290),
            (0x270, 0x2a0),
            (0x2c4, 0x2f0),
            (0x2d0, 0x300),
        ] {
            e.mem.set_u32(l.wrapping_add(minus_one), u32::MAX);
            e.mem.set_u32(l.wrapping_add(zero), 0);
        }
        // The rays' records into the frame.
        if count > 0 {
            for ray in 0..count as u32 {
                let record = e.mem.u32(esi.wrapping_add(0xc8).wrapping_add(4 * ray));
                copy_ray_record(e, record, l.wrapping_add(0x190 + 0x60 * ray));
            }
        }
        let flag = e.mem.u8(esi.wrapping_add(0xc4));
        for slot in [0x40, 0x70, 0xa0, 0xd0] {
            e.mem.set_u8(l.wrapping_add(slot), 0);
            e.mem.set_u32(l.wrapping_add(slot + 4), 0);
        }
        e.mem.set_u8(l.wrapping_add(0xe0), flag);
        e.mem.set_u32(l.wrapping_add(0xe4), l.wrapping_add(0x190));
        if count > 0 {
            let mut ray = 0u32;
            loop {
                let slot = 0x30 * ray;
                let flag_byte = e.mem.u8(esi.wrapping_add(0x20 + slot));
                e.mem.set_u8(l.wrapping_add(0x40 + slot), flag_byte);
                let word = e.mem.u32(esi.wrapping_add(0x24 + slot));
                e.mem.set_u32(l.wrapping_add(0x44 + slot), word);
                let low = load(e, esi.wrapping_add(slot));
                store(e, l.wrapping_add(0x20 + slot), low);
                let high = load(e, esi.wrapping_add(0x10 + slot));
                let fraction = x87_quiet_bits(e.mem.u32(hits.addr().wrapping_add(4 * ray)));
                store(e, l.wrapping_add(0x30 + slot), high);
                e.mem
                    .set_u32(l.wrapping_add(0x190 + 0x60 * ray + 0x10), fraction);
                let saved = e.mem.u32(esi.wrapping_add(0xe0).wrapping_add(4 * ray));
                e.mem
                    .set_u32(l.wrapping_add(0xf0).wrapping_add(4 * ray), saved);
                ray += 1;
                if ray as i32 >= e.mem.i32(esi.wrapping_add(0xc0)) {
                    break;
                }
            }
        }
        e.call(BUNDLE_COLLECTOR_CONSTRUCT, &args![l.wrapping_add(0x100)]);
        e.mem.set_u32(l.wrapping_add(0x10c), l.wrapping_add(0x20));
        let word_24 = e.mem.u32(esi.wrapping_add(0x24));
        e.mem.set_u32(l.wrapping_add(0x170), word_24);
        let word_e4 = e.mem.u32(esi.wrapping_add(0xe4));
        e.mem.set_u32(l.wrapping_add(0x184), word_e4);
        e.mem.set_u32(l.wrapping_add(0x104), p3);
        let word_e8 = e.mem.u32(esi.wrapping_add(0xe8));
        e.mem.set_u32(l.wrapping_add(0x188), word_e8);
        let word_e0 = e.mem.u32(esi.wrapping_add(0xe0));
        e.mem.set_u32(l.wrapping_add(0x180), word_e0);
        let word_ec = e.mem.u32(esi.wrapping_add(0xec));
        e.mem.set_u32(l.wrapping_add(0x108), esi);
        e.mem.set_u32(l.wrapping_add(0x18c), word_ec);
        typed_call!(
            FAMILY,
            0x00e2_ab00,
            transpose_rows(
                e,
                bundle,
                Ptr::new(l.wrapping_add(0x310)),
                Ptr::new(l.wrapping_add(0x340))
            )
        );
        let entry = e
            .mem
            .u32(BUNDLE_TABLE.wrapping_add((e.mem.u32(esi.wrapping_add(0xc0))).wrapping_mul(4)));
        e.call(
            KD_TREE_CAST_BUNDLE,
            &args![
                l.wrapping_add(0x13),
                tree,
                l.wrapping_add(0x310),
                l.wrapping_add(0x340),
                l.wrapping_add(0x100),
                entry
            ],
        );
        // The rays' records and words back out of the frame.
        let mut ray = 0u32;
        while (ray as i32) < e.mem.i32(esi.wrapping_add(0xc0)) {
            let record = e.mem.u32(esi.wrapping_add(0xc8).wrapping_add(4 * ray));
            copy_ray_record(e, l.wrapping_add(0x190 + 0x60 * ray), record);
            let saved = e.mem.u32(l.wrapping_add(0xf0).wrapping_add(4 * ray));
            e.mem
                .set_u32(esi.wrapping_add(0xe0).wrapping_add(4 * ray), saved);
            ray += 1;
        }
        e.call(
            BUNDLE_COLLECTOR_GET_HIT_FRACTIONS,
            &args![l.wrapping_add(0x100), hits],
        );
    });
}
