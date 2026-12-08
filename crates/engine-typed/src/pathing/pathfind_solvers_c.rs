//! The pathfind solvers' third group: the base-solver wrapper, the navmesh-list fill, the virtual
//! node append, `Pathing::CheckLineOfSight`, the teleport-door path builder, the navmesh height for
//! a location, the random point near a request's origin, the closest point on a navmesh, and the
//! float array insert.
//!
//! Only `006d33c0` does float maths (a scale of the random radius by the sine and cosine the angle
//! functions return): like the rest of the family it runs on the main thread and the AI threads, so
//! the product is written once over [`Real`](crate::native::Real) and rounds to the running
//! thread's precision. Every other function moves words, calls by address, or reads floats as
//! they are.

use super::{float, real};
use crate::game_update;
use crate::native::{float_precision, Real};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// A frame of locals below the caller's: the same shape the translation keeps, so the locals it
/// hands to callees are at the same offsets.
#[derive(Clone, Copy)]
struct Frame(u32);

impl Frame {
    fn at(self, offset: i32) -> u32 {
        self.0.wrapping_add(offset as u32)
    }
}

/// Runs `body` with a zeroed block of `locals` bytes (plus the translation's slack), the frame
/// pointer `0x40` bytes above the locals as the exe's `EBP` is.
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

/// Opens the scope timer at `timer` for source line `line` (the timer kind and source file name
/// the translation passes).
fn scope_enter(e: &mut Engine, timer: u32, line: u32) {
    e.call(
        0x0040_4eb0,
        &args![timer, 0x2du32, 1u32, 0x0106_cb70u32, line],
    );
}

/// Closes the scope timer at `timer`.
fn scope_leave(e: &mut Engine, timer: u32) {
    e.call(0x0040_4ee0, &args![timer]);
}

/// Adds every navmesh of a cell's navmesh array to `list`, using the holder at `scratch` for each
/// in turn (`006d91d0`'s helper).
fn add_cell_navmeshes(e: &mut Engine, list: Ptr, navmeshes: u32, scratch: u32) {
    let mut index = 0u32;
    while index < e.call(0x0062_0b80, &args![navmeshes]).u32() {
        let holder = e.call(0x0046_4f60, &args![navmeshes, scratch, index]).u32();
        e.call(0x0042_f850, &args![list, holder]);
        e.call(0x0042_fa40, &args![scratch]);
        index += 1;
    }
}

/// The object an `NiPointer` slot holds (`00559450`).
fn held(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

// Typed from 006d5420
/// Builds the base solver for a request and solution on the stack, calls its method `006c93f0`
/// with one extra word and destroys the solver. Returns what the method returned.
pub fn base_solver_run_with_word(
    e: &mut Engine,
    request: Ptr,
    solution: Ptr,
    argument_3: u32,
) -> u32 {
    with_frame(e, 0x38, |e, f| {
        let solver = f.at(-0x40);
        e.call(0x006c_8d30, &args![solver, request, solution]);
        let result = e.call(0x006c_93f0, &args![solver, argument_3]).u32();
        e.call(0x006d_0b80, &args![solver]);
        result
    })
}

// Typed from 006d91d0
/// Adds every navmesh of the loaded cells to `list` (a list of `NiPointer<NavMesh>`): those of the
/// `TES` interior cell when there is one (the word at +0x34 of the `TES` object), else those of all
/// exterior cells. Always returns true.
pub fn fill_navmesh_list(e: &mut Engine, list: Ptr) -> bool {
    with_frame(e, 0x80, |e, f| {
        let tes = e.global::<u32>(0x011d_ea10);
        if e.call(0x005f_36f0, &args![tes]).u32() != 0 {
            let interior = e.call(0x005f_36f0, &args![tes]).u32();
            let navmeshes = e.call(0x0070_ec90, &args![interior]).u32();
            if navmeshes != 0 {
                add_cell_navmeshes(e, list, navmeshes, f.at(-0x2c));
            }
        } else {
            let count = typed_call!(
                game_update::FAMILY,
                0x0045_3980,
                game_update::tes_helpers::loaded_cells_count(e, Ptr::new(tes))
            );
            let mut index = 0u32;
            while index < count {
                let cell = e.call(0x0045_9470, &args![tes, index]).u32();
                if cell != 0 {
                    let navmeshes = e.call(0x0070_ec90, &args![cell]).u32();
                    if navmeshes != 0 {
                        add_cell_navmeshes(e, list, navmeshes, f.at(-0x30));
                    }
                }
                index += 1;
            }
        }
        true
    })
}

// Typed from 006d1520
/// Appends a virtual node for a point to the solution: builds a `PathingLocation` from the
/// position, cell and worldspace, resolves its navmesh info, reserves a slot in the solution's
/// virtual node array (+8), constructs the 0x30-byte node there from the location and returns the
/// slot's index.
pub fn append_virtual_node(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    cell: u32,
    worldspace: u32,
) -> u32 {
    with_frame(e, 0x44, |e, f| {
        let location = f.at(-0x3c);
        e.call(0x006d_cee0, &args![location, position, cell, worldspace]);
        e.call(0x006d_d6f0, &args![location, 0u32]);
        let array = this.addr() + 8;
        let index = e.call(0x006c_ef10, &args![array]).u32();
        let element = e.call(0x006e_8f40, &args![array, index]).u32();
        let block = e.call(0x006e_6da0, &args![0x30u32, element]).u32();
        if block != 0 {
            e.call(0x006f_4d00, &args![block, location]);
        }
        e.call(0x004f_f7e0, &args![location]);
        index
    })
}

// Typed from 006d7350
/// `Pathing::CheckLineOfSight`: whether there is a line of sight from the location `from` to the
/// location `to`. A non-null `result` first receives a copy of `from` (it is updated by the walk).
/// When `to` has no navmesh info the answer is true only if `from` has none either. Otherwise
/// `006d74c0` walks from `from` towards the position of `to`, given `to`'s navmesh and triangle
/// when `GetNavMeshAndTriangle` finds them (else no navmesh and triangle 0xffff).
pub fn check_line_of_sight(e: &mut Engine, from: Ptr, to: Ptr, result: Ptr, filter: Ptr) -> bool {
    with_frame(e, 0x40, |e, f| {
        if result.addr() != 0 {
            e.call(0x006d_cce0, &args![result, from]);
        }
        if !e.call(0x006d_d6f0, &args![to, 0u32]).bool() {
            return !e.call(0x006d_d6f0, &args![from, 0u32]).bool();
        }
        let holder = f.at(-0x14);
        e.call(0x0042_fb00, &args![holder]);
        let triangle = f.at(-0x10);
        let found = if !e.call(0x006d_d640, &args![to, holder, triangle]).bool() {
            let position = e.call(0x005c_3420, &args![to, f.at(-0x24)]).u32();
            e.call(
                0x006d_74c0,
                &args![from, position, 0u32, 0xffffu32, result, filter],
            )
            .bool()
        } else {
            let navmesh = held(e, holder);
            let position = e.call(0x005c_3420, &args![to, f.at(-0x34)]).u32();
            e.call(
                0x006d_74c0,
                &args![
                    from,
                    position,
                    navmesh,
                    e.mem.u16(triangle) as u32,
                    result,
                    filter
                ],
            )
            .bool()
        };
        e.call(0x0042_fa40, &args![holder]);
        found
    })
}

// Typed from 006d4d20
/// `Pathing::BuildTeleportDoorPath`: builds a path between two locations through teleport doors
/// into `path` (a `TeleportPath`, cleared first, both arrays given room for 10 entries). On success
/// the path's start (+0x20) and end (+0x2C) are the two locations' positions. The scope timer of
/// line 0x582 covers the call. `argument_4`, `argument_5`, `argument_6` and `argument_7` go to
/// `TeleportDoorSearch::BuildNodePath` unchanged.
#[allow(clippy::too_many_arguments)]
pub fn build_teleport_door_path(
    e: &mut Engine,
    from: Ptr,
    to: Ptr,
    path: Ptr,
    argument_4: u32,
    argument_5: f32,
    argument_6: u32,
    argument_7: u32,
) -> bool {
    with_frame(e, 0x20f0, |e, f| {
        let timer = f.at(-0x20c8);
        scope_enter(e, timer, 0x582);
        let search = f.at(-0x20c4);
        e.call(0x006f_33b0, &args![search]);
        e.call(0x006f_4990, &args![path]);
        e.call(0x006c_ee30, &args![path, 10u32]);
        e.call(0x006c_eea0, &args![path.addr() + 0x10, 10u32]);
        let found = e
            .call(
                0x006f_34e0,
                &args![search, from, to, path, argument_4, argument_5, argument_6, argument_7],
            )
            .bool();
        if found {
            let position = e.call(0x005c_3420, &args![from, f.at(-0x20d4)]).u32();
            copy_words(e, path.addr() + 0x20, position, 3);
            let position = e.call(0x005c_3420, &args![to, f.at(-0x20e0)]).u32();
            copy_words(e, path.addr() + 0x2c, position, 3);
        }
        e.call(0x006f_3460, &args![search]);
        scope_leave(e, timer);
        found
    })
}

// Typed from 006d9830
/// `Pathing::GetNavMeshZForLocation_ov2`: stores in `out` the height of the navmesh triangle under
/// the location (computed by `NavMesh::ComputeTriangleZForLocation` with limits of 180.0), or the
/// location's own height when it has no navmesh info, no triangle, or the position is outside the
/// triangle. Returns whether the navmesh height was found.
pub fn nav_mesh_z_for_location(e: &mut Engine, location: Ptr, out: Ptr) -> bool {
    with_frame(e, 0xa0, |e, f| {
        let own_height = |e: &mut Engine, scratch: i32| {
            let position = e.call(0x005c_3420, &args![location, f.at(scratch)]).u32();
            let height = e.mem.f32(position + 8);
            e.mem.set_f32(out.addr(), height);
        };
        if !e.call(0x006d_d6f0, &args![location, 0u32]).bool() {
            own_height(e, -0x20);
            return false;
        }
        if !e.call(0x006d_d6a0, &args![location]).bool() {
            own_height(e, -0x2c);
            return false;
        }
        let holder = f.at(-0x14);
        e.call(0x0042_fb00, &args![holder]);
        let triangle = f.at(-0x10);
        if !e
            .call(0x006d_d640, &args![location, holder, triangle])
            .bool()
        {
            own_height(e, -0x38);
            e.call(0x0042_fa40, &args![holder]);
            return false;
        }
        let limit = e.global::<f32>(0x0106_b158);
        let position = e.call(0x005c_3420, &args![location, f.at(-0x48)]).u32();
        let navmesh = held(e, holder);
        let inside = e
            .call(
                0x0069_7980,
                &args![
                    navmesh,
                    e.mem.u16(triangle) as u32,
                    position,
                    limit,
                    limit,
                    out
                ],
            )
            .bool();
        if !inside {
            own_height(e, -0x54);
        }
        e.call(0x0042_fa40, &args![holder]);
        inside
    })
}

/// One multiply of a double scale by a float radius at the running thread's precision, stored as a
/// float (the exe's `FMUL` then `FSTP dword`).
fn scaled_radius<R: Real>(scale: f64, radius: f32) -> f32 {
    float(R::narrow(scale) * real::<R>(radius))
}

// Typed from 006d33c0
/// Picks a random point near the request's origin and stores it in `out`. First tries `006d34d0`
/// (a random point on the last triangle of a node path from the origin); if that gives a point
/// there is nothing more to do. Otherwise `out = origin position + (x, y, 0)` with `(x, y)` a point
/// on a circle of random radius between `006d2c20` and `006d2c40` at a random angle, and `out.z`
/// replaced by the origin cell's land height when the cell has one.
pub fn random_point_near_origin(e: &mut Engine, request: Ptr, out: Ptr) {
    if e.call(0x006d_34d0, &args![request, out]).bool() {
        return;
    }
    let angle = e.call(0x004a_4240, &args![]).f32();
    let maximum = e.call(0x006d_2c40, &args![request]).f32();
    let minimum = e.call(0x006d_2c20, &args![request]).f32();
    let radius = e.call(0x0047_6b70, &args![minimum, maximum]).f32();
    let y_scale = e.call(0x004e_44d0, &args![angle]).f64();
    let y = if float_precision() {
        scaled_radius::<f32>(y_scale, radius)
    } else {
        scaled_radius::<f64>(y_scale, radius)
    };
    let x_scale = e.call(0x004e_4490, &args![angle]).f64();
    let x = if float_precision() {
        scaled_radius::<f32>(x_scale, radius)
    } else {
        scaled_radius::<f64>(x_scale, radius)
    };
    with_frame(e, 0x3c, |e, f| {
        let offset = f.at(-0x10);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, offset, x, y, 0.0f32)
        );
        let origin = e.call(0x0048_d150, &args![request]).u32();
        let position = f.at(-0x28);
        let position = e.call(0x005c_3420, &args![origin, position]).u32();
        let sum_result = f.at(-0x34);
        let sum = e
            .call(0x0043_9e90, &args![position, sum_result, offset])
            .u32();
        copy_words(e, out.addr(), sum, 3);
        let origin = e.call(0x0048_d150, &args![request]).u32();
        let cell = e.call(0x006d_d4f0, &args![origin]).u32();
        if cell == 0 {
            return;
        }
        let height = f.at(-0x18);
        if e.call(0x0055_47c0, &args![cell, out, height]).bool() {
            let height = e.mem.f32(height);
            e.mem.set_f32(out.addr() + 8, height);
        }
    });
}

// Typed from 006d6f80
/// `Pathing::FindClosestPointOnNavmesh`: the point of the navmesh closest to `point` in a
/// worldspace and cell. A location built from the three that already has navmesh info keeps the
/// point as it is. Otherwise the location is resolved to the closest navmesh and triangle and `out`
/// is that triangle's center. Fails when it cannot resolve one. The scope timer of line 0x906
/// covers the call.
pub fn find_closest_point_on_navmesh(
    e: &mut Engine,
    worldspace: u32,
    cell: u32,
    point: Ptr,
    out: Ptr,
) -> bool {
    with_frame(e, 0x60, |e, f| {
        let timer = f.at(-0x10);
        scope_enter(e, timer, 0x906);
        let location = f.at(-0x38);
        e.call(0x006d_cee0, &args![location, point, cell, worldspace]);
        let finish = |e: &mut Engine, result: bool| {
            e.call(0x004f_f7e0, &args![location]);
            scope_leave(e, timer);
            result
        };
        if e.call(0x006d_d6f0, &args![location, 0u32]).bool()
            && e.call(0x006d_d6a0, &args![location]).bool()
        {
            copy_words(e, out.addr(), point.addr(), 3);
            return finish(e, true);
        }
        if e.call(0x006d_dc00, &args![location]).bool() {
            let holder = f.at(-0x40);
            e.call(0x0042_fb00, &args![holder]);
            let triangle = f.at(-0x3c);
            if e.call(0x006d_d640, &args![location, holder, triangle])
                .bool()
            {
                let navmesh = held(e, holder);
                let center = e
                    .call(
                        0x0055_8220,
                        &args![navmesh, f.at(-0x50), e.mem.u16(triangle) as u32],
                    )
                    .u32();
                copy_words(e, out.addr(), center, 3);
                e.call(0x0042_fa40, &args![holder]);
                return finish(e, true);
            }
            e.call(0x0042_fa40, &args![holder]);
        }
        finish(e, false)
    })
}

// Typed from 006db540
/// Inserts the float at `item` into the float array at `index`. At the end of the array it is
/// appended (`006dc320`). Otherwise, when the array is full (`00438b90`) the entries move to a
/// buffer of the grown capacity (`009a3910`, allocated through virtual slot 4): the ones before
/// `index`, then the ones from `index` on, one place up; the old buffer is freed (`006a8500`).
/// When it is not full the entries from `index` on move up one place in place. The size grows by
/// one and the value is stored.
pub fn float_array_insert(e: &mut Engine, this: Ptr, index: u32, item: Ptr) {
    let this = this.addr();
    if index == e.mem.u32(this + 8) {
        e.call(0x006d_c320, &args![this, item]);
        return;
    }
    if e.call(0x0043_8b90, &args![this]).bool() {
        let capacity = e.call(0x009a_3910, &args![this]).u32();
        let new_buffer = e.vcall(this, 4, &args![capacity]).u32();
        let old_buffer = e.mem.u32(this + 4);
        e.call(0x0042_fb60, &args![this, new_buffer, old_buffer, index]);
        e.call(
            0x0072_6bf0,
            &args![this, new_buffer.wrapping_add(index.wrapping_mul(4)), 1u32],
        );
        let size = e.mem.u32(this + 8);
        let old_buffer = e.mem.u32(this + 4);
        e.call(
            0x0042_fb60,
            &args![
                this,
                new_buffer
                    .wrapping_add(index.wrapping_mul(4))
                    .wrapping_add(4),
                old_buffer.wrapping_add(index.wrapping_mul(4)),
                size.wrapping_sub(index)
            ],
        );
        e.call(0x006a_8500, &args![this]);
        e.mem.set_u32(this + 4, new_buffer);
        e.mem.set_u32(this + 0xc, capacity);
    } else {
        let size = e.mem.u32(this + 8);
        let buffer = e.mem.u32(this + 4);
        e.call(
            0x0042_fb60,
            &args![
                this,
                buffer.wrapping_add(index.wrapping_mul(4)).wrapping_add(4),
                buffer.wrapping_add(index.wrapping_mul(4)),
                size.wrapping_sub(index)
            ],
        );
        let buffer = e.mem.u32(this + 4);
        e.call(
            0x0072_6bf0,
            &args![this, buffer.wrapping_add(index.wrapping_mul(4)), 1u32],
        );
    }
    let size = e.mem.u32(this + 8);
    e.mem.set_u32(this + 8, size.wrapping_add(1));
    let buffer = e.mem.u32(this + 4);
    // The game moves the float through the x87 stack; the bits are copied.
    let value = e.mem.u32(item.addr());
    e.mem
        .set_u32(buffer.wrapping_add(index.wrapping_mul(4)), value);
}
