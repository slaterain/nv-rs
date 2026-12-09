//! Solvers and arrays of `pathfind`: the teleport-door and low-path length solvers, the navmesh
//! normal and height for a location, the cell form query, the scrap-heap and candidate array
//! constructors and appends, and the cover-location array append.
//!
//! No floats are computed here: the lengths only move the solvers' `float` results, the normal and
//! height copy words, and the rest are pointers and integers. Every call outside the group goes by
//! address, as the translations do.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The stack frame of a translated function: a zeroed block standing in for the game's stack,
/// addressed by the `EBP`-relative offsets the code uses (the translations' `with_frame`).
#[derive(Clone, Copy)]
struct Frame(u32);

impl Frame {
    /// The address of the local at `EBP + offset` (the offsets are negative for locals).
    fn at(self, offset: i32) -> u32 {
        self.0.wrapping_add(offset as u32)
    }
}

/// Runs `body` with a zeroed frame of the size the function reserves (`locals`), plus the
/// translations' slack, at the same relative offsets.
fn with_frame<R>(e: &mut Engine, locals: u32, body: impl FnOnce(&mut Engine, Frame) -> R) -> R {
    e.with_stack(locals + 0x80, |e, block| {
        body(e, Frame(block.addr() + locals + 0x40))
    })
}

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The object an `NiPointer` slot holds (`00559450`).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006d4eb0
/// `Pathing::ComputeTeleportDoorPathLength` (Xbox PDB): builds the teleport-door path between
/// `from` and `to` into a local `TeleportPath` (`006d4d20` with 0 for its fourth argument) and
/// returns its length (`006f49c0`), or `FLT_MAX` (`01016970`) when there is no path.
pub fn compute_teleport_door_path_length(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    distance: f32,
    argument_a: u32,
    argument_b: u32,
) -> f32 {
    with_frame(e, 0x50, |e, f| {
        let path = f.at(-0x44);
        e.call(0x006f_48b0, &args![path]);
        let result = if e
            .call(
                0x006d_4d20,
                &args![
                    from,
                    to,
                    Ptr::<()>::new(path),
                    0u32,
                    distance,
                    argument_a,
                    argument_b
                ],
            )
            .bool()
        {
            e.call(0x006f_49c0, &args![path]).f32()
        } else {
            e.global::<f32>(0x0101_6970)
        };
        e.call(0x006f_4930, &args![path]);
        result
    })
}

// Typed from 006d6200
/// `Pathing::ComputeLowPathDistance` (Xbox PDB): builds the low path between `from` and `to` into
/// a local `TeleportPath` (`006d4f70` with arguments 0 and 1) and stores its length (`006f49c0`)
/// in `out`, or 0.0 when there is no path. Returns whether there was a path.
pub fn compute_low_path_distance(e: &mut Engine, from: Ptr, to: Ptr, out: Ptr) -> bool {
    with_frame(e, 0x50, |e, f| {
        let path = f.at(-0x44);
        e.call(0x006f_48b0, &args![path]);
        let found = e
            .call(
                0x006d_4f70,
                &args![from, to, Ptr::<()>::new(path), 0u32, 1u32],
            )
            .bool();
        let length = if found {
            e.call(0x006f_49c0, &args![path]).f32()
        } else {
            0.0
        };
        e.mem.set_f32(out.addr(), length);
        e.call(0x006f_4930, &args![path]);
        found
    })
}

// Typed from 006d9100
/// `Pathing::GetNavmeshNormalForLocation` (Xbox PDB): stores the normal of the navmesh triangle
/// the location lies on in `out` (three words). Returns false without navmesh info or without a
/// triangle.
pub fn get_navmesh_normal_for_location(e: &mut Engine, location: Ptr, out: Ptr) -> bool {
    with_frame(e, 0x80, |e, f| {
        if !e.call(0x006d_d6f0, &args![location, 0u32]).bool() {
            return false;
        }
        let holder = f.at(-0x10);
        e.call(0x0042_fb00, &args![holder]);
        let triangle = f.at(-0x14);
        if !e
            .call(0x006d_d640, &args![location, holder, triangle])
            .bool()
        {
            e.call(0x0042_fa40, &args![holder]);
            return false;
        }
        let navmesh = held(e, holder);
        let normal = e
            .call(
                0x0069_71e0,
                &args![navmesh, f.at(-0x24), e.mem.u16(triangle) as u32],
            )
            .u32();
        copy_words(e, out.addr(), normal, 3);
        e.call(0x0042_fa40, &args![holder]);
        true
    })
}

// Typed from 006d9350
/// Forwards to `0054dc00` on the cell a form designates: `form` itself, or for form type 0x41 the
/// word at +0x34 of the form; `results` is an array that gets room for at least 32 entries first.
/// Returns 0 for a null form, results array or cell.
pub fn query_cell_form(
    e: &mut Engine,
    form: Ptr,
    argument: u32,
    distance: f32,
    results: Ptr,
) -> u32 {
    if form.addr() == 0 || results.addr() == 0 {
        return 0;
    }
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, results)) < 0x20 {
        e.call(0x0084_b5c0, &args![results, 0x20u32]);
    }
    let cell = if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, form)
    )) == 0x41
    {
        e.call(0x005f_36f0, &args![form]).u32()
    } else {
        form.addr()
    };
    if cell == 0 {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_dc00,
        crate::cell_refs::cell_walks::door_references_near(
            e,
            cell,
            argument,
            distance,
            results.addr()
        )
    )
}

// Typed from 006d97b0
/// `Pathing::GetNavMeshZForLocation` (Xbox PDB): builds a location from `position`, `cell` and
/// `worldspace` and asks `006d9830` for its navmesh height, stored in `out`.
pub fn get_nav_mesh_z_for_location(
    e: &mut Engine,
    position: Ptr,
    cell: Ptr,
    worldspace: Ptr,
    out: Ptr,
) -> bool {
    with_frame(e, 0x80, |e, f| {
        let location = f.at(-0x34);
        e.call(0x006d_cee0, &args![location, position, cell, worldspace]);
        let found = e
            .call(0x006d_9830, &args![Ptr::<()>::new(location), out])
            .bool();
        e.call(0x004f_f7e0, &args![location]);
        found
    })
}

// Typed from 006db290
/// The constructor of the scrap-heap array: the base constructor (`006dc100`), the vtable
/// (`0106cc00`), the allocator (`allocator`, else the thread's scrap heap) at +0x10, and the array
/// initialization (`006b3eb0`) with `capacity` and `size`. Returns `this`.
pub fn scrap_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    e.call(0x006d_c100, &args![this]);
    e.mem.set_u32(this.addr(), 0x0106_cc00);
    let allocator = if allocator != 0 {
        allocator
    } else {
        let manager = e.call(0x0040_1020, &args![]).u32();
        e.call(0x00aa_42e0, &args![manager]).u32()
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    e.call(0x006b_3eb0, &args![this, capacity, size]);
    this
}

// Typed from 006db400
/// Appends a copy of `item` to the candidate array (entries of 0x20 bytes): reserves a slot
/// (`006b4060`), constructs the entry (`006dc130`), assigns `item` to it (`006dbb40`) and returns
/// the entry's index.
pub fn candidate_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = e.call(0x006b_4060, &args![this]).u32();
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        0x006d_c130,
        &args![this, index.wrapping_mul(0x20).wrapping_add(buffer), 1u32],
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        0x006d_bb40,
        &args![
            Ptr::<()>::new(index.wrapping_mul(0x20).wrapping_add(buffer)),
            item
        ],
    );
    index
}

// Typed from 006db7a0
/// The constructor of the float scrap-heap array: the base constructor (`0042f800`), the vtable
/// (`0106c6e0`), the allocator (`allocator`, else the thread's scrap heap) at +0x10, and the array
/// initialization (`0042fcb0`) with `capacity` and `size`. Returns `this`.
pub fn float_scrap_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    e.call(0x0042_f800, &args![this]);
    e.mem.set_u32(this.addr(), 0x0106_c6e0);
    let allocator = if allocator != 0 {
        allocator
    } else {
        let manager = e.call(0x0040_1020, &args![]).u32();
        e.call(0x00aa_42e0, &args![manager]).u32()
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    e.call(0x0042_fcb0, &args![this, capacity, size]);
    this
}

// Typed from 006db890
/// The constructor of the crossed-triangle scrap-heap array: like `006db7a0` with the base
/// constructor `006dc370`, the vtable `0106cc78` and the initialization `006dc440`. Returns
/// `this`.
pub fn crossed_triangle_scrap_array_ctor(
    e: &mut Engine,
    this: Ptr,
    capacity: u32,
    size: u32,
    allocator: u32,
) -> Ptr {
    e.call(0x006d_c370, &args![this]);
    e.mem.set_u32(this.addr(), 0x0106_cc78);
    let allocator = if allocator != 0 {
        allocator
    } else {
        let manager = e.call(0x0040_1020, &args![]).u32();
        e.call(0x00aa_42e0, &args![manager]).u32()
    };
    e.mem.set_u32(this.addr() + 0x10, allocator);
    e.call(0x006d_c440, &args![this, capacity, size]);
    this
}

// Typed from 006dbd90
/// Appends a copy of `item` to the cover location array (entries of 0x54 bytes): reserves a slot
/// (`006dc500`), constructs the entry (`006dbe40`), assigns `item` to it (`006e4430`) and returns
/// the entry's index.
pub fn cover_location_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = e.call(0x006d_c500, &args![this]).u32();
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        0x006d_be40,
        &args![this, index.wrapping_mul(0x54).wrapping_add(buffer), 1u32],
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        0x006e_4430,
        &args![index.wrapping_mul(0x54).wrapping_add(buffer), item],
    );
    index
}
