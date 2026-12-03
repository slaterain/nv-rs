//! The pathfind solvers' dispatch and base solver, the base solver's destructor, the safe
//! straight-line request's destructor, the path point constructor, the scrap array's destructor and
//! the path point array's append, all of `pathfind`.
//!
//! No float is computed here: the only floats are the words the array append copies through.

use super::layout::PathingRequest;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The scope timer every solver opens (`ECX` = the timer, stack: kind, 1, source file name, line)
/// and closes.
const TIMER_SCOPE_CONSTRUCT: u32 = 0x0040_4eb0;
const TIMER_SCOPE_DESTROY: u32 = 0x0040_4ee0;
const TIMER_SCOPE_KIND: u32 = 0x2d;
const PATHFIND_SOURCE_FILE_NAME: u32 = 0x0106_cb70;

/// The solver for each request type, called by [`solve_request`].
const FLEE_SOLVER: u32 = 0x006d_0be0;
const CLOSE_POINT_SOLVER: u32 = 0x006d_1c60;
const LOS_SOLVER: u32 = 0x006d_1660;
const HIDE_SOLVER: u32 = 0x006d_1f80;
const OPTIMAL_LOCATION_SOLVER: u32 = 0x006d_23d0;
const COVERED_MOVE_SOLVER: u32 = 0x006d_2c80;

/// The base solver's constructor, run and methods, and its members' destructors.
const BASE_SOLVER_CONSTRUCT: u32 = 0x006c_8d30;
const BASE_SOLVER_RUN: u32 = 0x006c_8e10;
const BASE_SOLVER_METHOD_006C9170: u32 = 0x006c_9170;
const BASE_SOLVER_METHOD_006C93D0: u32 = 0x006c_93d0;
const NAVMESH_LIST_DESTRUCT: u32 = 0x0042_f830;
const BASE_SOLVER_MEMBER_DESTRUCT: u32 = 0x005e_0540;

/// The request's base destructor, and the search vertex constructor.
const REQUEST_COPY_DESTRUCT: u32 = 0x006e_2620;
const PATH_POINT_CONSTRUCT: u32 = 0x006a_0480;

/// The scrap array's vtable, its clear and its base destructor.
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_cc00;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const SCRAP_ARRAY_BASE_DESTRUCT: u32 = 0x006d_b330;

/// The path point array's slot reservation, entry construction and assignment.
const PATH_POINT_ARRAY_ADD_SLOT: u32 = 0x006d_c260;
const PATH_POINT_ENTRY_CONSTRUCT: u32 = 0x006d_05e0;
const PATH_POINT_ASSIGN: u32 = 0x006c_f900;

// Typed from 006d0900
/// Solves a request into a solution: dispatches on the request's `GetType` (virtual slot +0x10) to
/// the solver of that type (0 base, 3 flee, 4 close point, 5 line of sight, 6 hide, 7 optimal
/// location, 8 covered move; types 1, 2 and anything above 8 do nothing and fail), inside a scope
/// timer for source line 0x6a.
pub fn solve_request(e: &mut Engine, request: Ptr<PathingRequest>, solution: Ptr) -> bool {
    e.with_stack(0x10, |e, timer| {
        let timer = timer.addr();
        e.call(
            TIMER_SCOPE_CONSTRUCT,
            &args![
                timer,
                TIMER_SCOPE_KIND,
                1u32,
                PATHFIND_SOURCE_FILE_NAME,
                0x6au32
            ],
        );
        let kind = e.vcall(request.addr(), 0x10, &args![]).u32();
        let found = match kind {
            0 => typed_call!(FAMILY, 0x006d_0b10, solve_base(e, request, solution)),
            3 => e.call(FLEE_SOLVER, &args![request, solution]).bool(),
            4 => e.call(CLOSE_POINT_SOLVER, &args![request, solution]).bool(),
            5 => e.call(LOS_SOLVER, &args![request, solution]).bool(),
            6 => e.call(HIDE_SOLVER, &args![request, solution]).bool(),
            7 => e
                .call(OPTIMAL_LOCATION_SOLVER, &args![request, solution])
                .bool(),
            8 => e
                .call(COVERED_MOVE_SOLVER, &args![request, solution])
                .bool(),
            _ => false,
        };
        e.call(TIMER_SCOPE_DESTROY, &args![timer]);
        found
    })
}

// Typed from 006d0b10
/// Solver for a type-0 request: builds the 0x34-byte base solver on the stack for the request and
/// the solution, runs it and destroys it. Returns what the run returned.
pub fn solve_base(e: &mut Engine, request: Ptr<PathingRequest>, solution: Ptr) -> bool {
    e.with_stack(0xb8, |e, block| {
        let solver = block.addr() + 0x38;
        e.call(BASE_SOLVER_CONSTRUCT, &args![solver, request, solution]);
        let found = e.call(BASE_SOLVER_RUN, &args![solver]).bool();
        typed_call!(
            FAMILY,
            0x006d_0b80,
            base_solver_destruct(e, Ptr::new(solver))
        );
        found
    })
}

// Typed from 006d0b80
/// Destructor of the base solver: destroys its members at +0x24 and +0x14, in that order.
pub fn base_solver_destruct(e: &mut Engine, this: Ptr) {
    e.call(NAVMESH_LIST_DESTRUCT, &args![this.addr() + 0x24]);
    e.call(BASE_SOLVER_MEMBER_DESTRUCT, &args![this.addr() + 0x14]);
}

// Typed from 006d3b20
/// Destructor of a `PathingRequestSafeStraightLine`: runs the base destructor `006dad70`.
pub fn safe_straight_line_destruct(e: &mut Engine, this: Ptr<PathingRequest>) {
    typed_call!(FAMILY, 0x006d_ad70, request_base_destruct(e, this.cast()));
}

// Typed from 006d4550
/// Constructor of the path point `006d4120` builds its candidates on: runs `006a0480` and returns
/// `this`.
pub fn path_point_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PATH_POINT_CONSTRUCT, &args![this]);
    this
}

// Typed from 006db350
/// Destructor of the scrap-heap array: the vtable, the clearing of the array with its buffer
/// (`008454f0` with 1) and the base destructor (`006db330`).
pub fn scrap_array_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    e.call(ARRAY_CLEAR, &args![this, 1u32]);
    e.call(SCRAP_ARRAY_BASE_DESTRUCT, &args![this]);
}

// Typed from 006d5340
/// Builds the base solver for a request and solution on the stack, calls its method `006c9170`
/// with the two extra words and destroys the solver. Returns what the method returned.
pub fn solve_base_with_arguments(
    e: &mut Engine,
    request: Ptr<PathingRequest>,
    solution: Ptr,
    third: u32,
    fourth: u32,
) -> u32 {
    e.with_stack(0xb8, |e, block| {
        let solver = block.addr() + 0x38;
        e.call(BASE_SOLVER_CONSTRUCT, &args![solver, request, solution]);
        let result = e
            .call(BASE_SOLVER_METHOD_006C9170, &args![solver, third, fourth])
            .u32();
        typed_call!(
            FAMILY,
            0x006d_0b80,
            base_solver_destruct(e, Ptr::new(solver))
        );
        result
    })
}

// Typed from 006d53b0
/// Builds the base solver for a request and solution on the stack, calls its method `006c93d0`
/// and destroys the solver. Returns what the method returned.
pub fn solve_base_no_arguments(e: &mut Engine, request: Ptr<PathingRequest>, solution: Ptr) -> u32 {
    e.with_stack(0xb8, |e, block| {
        let solver = block.addr() + 0x38;
        e.call(BASE_SOLVER_CONSTRUCT, &args![solver, request, solution]);
        let result = e.call(BASE_SOLVER_METHOD_006C93D0, &args![solver]).u32();
        typed_call!(
            FAMILY,
            0x006d_0b80,
            base_solver_destruct(e, Ptr::new(solver))
        );
        result
    })
}

// Typed from 006dad70
/// The destructor that runs the request's base destructor (`006e2620`).
pub fn request_base_destruct(e: &mut Engine, this: Ptr) {
    e.call(REQUEST_COPY_DESTRUCT, &args![this]);
}

// Typed from 006db450
/// Appends a copy of `item` to the array of 0x18-byte path points: reserves a slot, constructs the
/// entry, assigns `item` to it and returns the entry's index. The buffer is read again after the
/// construction because it can have been reallocated.
pub fn path_point_array_add(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = e.call(PATH_POINT_ARRAY_ADD_SLOT, &args![this]).u32();
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        PATH_POINT_ENTRY_CONSTRUCT,
        &args![this, index.wrapping_mul(0x18).wrapping_add(buffer), 1u32],
    );
    let buffer = e.mem.u32(this.addr() + 4);
    e.call(
        PATH_POINT_ASSIGN,
        &args![index.wrapping_mul(0x18).wrapping_add(buffer), item],
    );
    index
}
