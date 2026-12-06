//! The dispatch end of `Pathfind` (the `fallout shared/pathfinding` unit of
//! `engine-fallout-pathfinding`): `BSSimpleArray<ParentSpaceNode,1024>::Add`, `Pathing::Init`,
//! and the request solver `fn_006d0900` with its type-0 solver `fn_006d0b10` and the base
//! solver's destructor `fn_006d0b80`. The solvers the dispatch hands the other request types to
//! are the `pathfind_solvers`, `pathfind_points`, `pathfind_paths`, `pathfind_cover` and
//! `pathfind_query` modules of this batch.
//!
//! **Floats:** only `pathing_init` computes: one `float` widened and multiplied by a `double`
//! global, then stored back to a `float`. On the 53-bit threads each step is the f64 operation;
//! on main (24 bits) the product is not exact in an f64, so the step goes through the x87 model
//! there, as [`super::pathfind::random_angle_on`] does.

use super::layout::{PathingRequest, PathingSolution, SimpleArray};
use super::{pathbuilder, FAMILY};
use crate::native::{float_precision, to_float};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_mul;
use engine_core::{args, typed_call, Engine};

/// `ECX` = `BSSimpleArray`: reserves a slot, size + 1, returns the old size.
const ARRAY_ADD_SLOT: u32 = 0x0097_8bc0;
/// `ECX` = array, stack (slot, count): constructs `count` 12-byte elements from `slot` on.
const ARRAY_CONSTRUCT_ELEMENTS: u32 = 0x0049_f8f0;
/// `ECX` = setting object: the address of its `float` value.
const SETTING_FLOAT_ADDRESS: u32 = 0x0040_3e20;
/// `cdecl (angle)`, `float` in `ST0`: one of the two trigonometric functions of an angle in
/// radians; `005b9e80` applies it.
const ANGLE_COSF: u32 = 0x005b_9e80;
/// `double` `pi / 180`.
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// The three angle settings `Pathing::Init` converts (setting objects).
const SETTING_ANGLE_A: u32 = 0x011f_2ba8;
const SETTING_ANGLE_B: u32 = 0x011f_2af8;
const SETTING_ANGLE_C: u32 = 0x011f_2b04;
/// The three converted angles `Pathing::Init` stores (`float`s).
const CONVERTED_ANGLE_A: u32 = 0x011a_5cf4;
const CONVERTED_ANGLE_B: u32 = 0x011a_5cf8;
const CONVERTED_ANGLE_C: u32 = 0x011a_5cfc;
/// The scope timer the solver opens (`ECX` = the timer, stack: kind, 1, source file name,
/// line); closed by [`TIMER_SCOPE_DESTROY`].
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
/// The timer kind the solver passes.
const TIMER_SCOPE_KIND: u32 = 0x2d;
const PATHFIND_SOURCE_FILE_NAME: u32 = 0x0106_cb70;
/// `ECX` = the base solver's member at +0x14: destructor.
const BASE_SOLVER_MEMBER_DESTRUCT: u32 = 0x005e_0540;

/// Copies `count` words from `source` to `destination`.
fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// Opens the scope timer at `timer` for source line `line`.
fn scope_enter(e: &mut Engine, timer: u32, line: u32) {
    e.call(
        TIMER_SCOPE_CONSTRUCT,
        &args![
            timer,
            TIMER_SCOPE_KIND,
            1u32,
            PATHFIND_SOURCE_FILE_NAME,
            line
        ],
    );
}

/// Closes the scope timer at `timer`.
fn scope_leave(e: &mut Engine, timer: u32) {
    e.call(TIMER_SCOPE_DESTROY, &args![timer]);
}

// Superseded at 0049f210 by pathfind_array_entries::parent_space_node_add (kept for its callers).
/// `BSSimpleArray<ParentSpaceNode,1024>::Add` (Xbox PDB): reserves a new slot (`00978bc0`
/// bumps the size and returns the old size), constructs the 12-byte element in it (`0049f8f0`),
/// copies `item` over it and returns the index. The buffer is read again after the construction
/// because it can have been reallocated.
pub fn bs_simple_array_parent_space_node_add(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    item: Ptr,
) -> i32 {
    let index = e.call(ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.get(this, SimpleArray::data);
    let slot = index.wrapping_mul(12).wrapping_add(buffer);
    e.call(ARRAY_CONSTRUCT_ELEMENTS, &args![this, slot, 1u32]);
    let buffer = e.get(this, SimpleArray::data);
    let destination = buffer.wrapping_add(index.wrapping_mul(12));
    copy_words(e, destination, item.addr(), 3);
    index as i32
}

// Superseded at 006d0870 by pathfind_array_entries::pathing_init (kept for its callers).
/// `Pathing::Init` (Xbox PDB): converts three angle settings from degrees to radians, applies
/// the angle function (`005b9e80`) to each and stores the results in three globals. Always
/// returns true.
pub fn pathing_init(e: &mut Engine) -> bool {
    let degrees_to_radians = e.global::<f64>(DEGREES_TO_RADIANS);
    for (setting, destination) in [
        (SETTING_ANGLE_A, CONVERTED_ANGLE_A),
        (SETTING_ANGLE_B, CONVERTED_ANGLE_B),
        (SETTING_ANGLE_C, CONVERTED_ANGLE_C),
    ] {
        let value_address = e.call(SETTING_FLOAT_ADDRESS, &args![setting]).u32();
        let degrees = e.mem.f32(value_address);
        // `FLD` of the float, `FMUL` with the double, `FSTP dword` of the product: on the
        // 53-bit threads each step is the f64 operation; on main (24 bits) a float times a
        // double is not exact in an f64, so the product goes through the x87 model's exact
        // rounding there.
        let radians = if float_precision() {
            to_float(x87_mul(f64::from(degrees), degrees_to_radians))
        } else {
            to_float(f64::from(degrees) * degrees_to_radians)
        };
        let result = e.call(ANGLE_COSF, &args![radians]).f32();
        e.set_global(destination, result);
    }
    true
}

// Superseded at 006d0900 by pathfind_solvers_a::solve_request (kept for its callers).
/// Solves a `PathingRequest` into a `PathingSolution`: dispatches on the request's `GetType`
/// (virtual slot +0x10) to the solver of that type (0 base, 3 flee, 4 close point, 5 line of
/// sight, 6 hide, 7 optimal location, 8 covered move: named after the search and request
/// classes of the Xbox PDB each solver uses; types 1, 2 and anything above 8 do nothing and
/// fail). Runs inside a scope timer for source line 0x6a.
pub fn fn_006d0900(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    e.with_stack(0x10, |e, timer| {
        let timer = timer.addr();
        scope_enter(e, timer, 0x6a);
        let kind = e.vcall(request.addr(), 0x10, &args![]).u32();
        let found = match kind {
            0 => typed_call!(
                FAMILY,
                0x006d_0b10,
                super::pathfind_solvers_a::solve_base(e, request, solution.cast())
            ),
            3 => typed_call!(
                FAMILY,
                0x006d_0be0,
                super::pathfind_solvers::fn_006d0be0(e, request, solution)
            ),
            4 => typed_call!(
                FAMILY,
                0x006d_1c60,
                super::pathfind_solvers::fn_006d1c60(e, request, solution)
            ),
            5 => typed_call!(
                FAMILY,
                0x006d_1660,
                super::pathfind_solvers::fn_006d1660(e, request, solution)
            ),
            6 => typed_call!(
                FAMILY,
                0x006d_1f80,
                super::pathfind_solvers::fn_006d1f80(e, request, solution)
            ),
            7 => typed_call!(
                FAMILY,
                0x006d_23d0,
                super::pathfind_solvers::fn_006d23d0(e, request, solution)
            ),
            8 => typed_call!(
                FAMILY,
                0x006d_2c80,
                super::pathfind_solvers::fn_006d2c80(e, request, solution)
            ),
            _ => false,
        };
        scope_leave(e, timer);
        found
    })
}

// Superseded at 006d0b10 by pathfind_solvers_a::solve_base (kept for its callers).
/// Solver for a type-0 request: builds the 0x34-byte base solver on the stack for the request
/// and the solution (`006c8d30`), runs it (`006c8e10`) and destroys it (`fn_006d0b80`). Returns
/// what the run returned.
pub fn fn_006d0b10(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr<PathingSolution>,
) -> bool {
    // The frame the game keeps on its stack: `EBP` at `block + 0x38 + 0x40`, the solver at
    // `EBP - 0x40`.
    e.with_stack(0x38 + 0x80, |e, block| {
        let ebp = block.addr() + 0x38 + 0x40;
        let at = |off: i32| ebp.wrapping_add(off as u32);
        let solver = at(-0x40);
        typed_call!(
            FAMILY,
            0x006c_8d30,
            super::pathbuilder::builder_new(
                e,
                Ptr::<pathbuilder::PathBuilder>::new(solver),
                request.cast(),
                solution.cast()
            )
        );
        let found = typed_call!(
            FAMILY,
            0x006c_8e10,
            super::pathbuilder::prepare(e, Ptr::<pathbuilder::PathBuilder>::new(solver))
        );
        typed_call!(
            FAMILY,
            0x006d_0b80,
            super::pathfind_solvers_a::base_solver_destruct(e, Ptr::new(solver))
        );
        found
    })
}

// Superseded at 006d0b80 by pathfind_solvers_a::base_solver_destruct (kept for its callers).
/// Destructor of the base solver: destroys its members at +0x24 and +0x14, in that order.
pub fn fn_006d0b80(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_f830,
        crate::extra_data::arrays::navmesh_array_drop(e, this.addr() + 0x24)
    );
    e.call(BASE_SOLVER_MEMBER_DESTRUCT, &args![this.addr() + 0x14]);
}
