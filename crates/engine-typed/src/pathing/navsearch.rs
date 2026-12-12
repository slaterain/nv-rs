//! The navmesh-search scrap arrays and `PathSmootherPOVSearch` set-up (the `run_006ad180` unit
//! of `fallout shared/pathfinding`): the two `BSScrapArray` constructors, the side-field packer,
//! the float quantizer, the POV search constructor and the point scaler.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_store32, x87_sub, X87Ext,
};
use engine_core::{args, typed_call, Engine};

/// The `BSScrapArray<NavMeshSearchNode,1024>` (`0106b88c`) and `<NavMeshSearchLink,1024>`
/// (`0106b8b4`) vtables, and `PathSmootherPOVSearch`'s (`0106b9cc`).
const NODE_SCRAP_VTABLE: u32 = 0x0106_b88c;
const LINK_SCRAP_VTABLE: u32 = 0x0106_b8b4;
const POV_SEARCH_VTABLE: u32 = 0x0106_b9cc;
/// The two arrays' base constructors and the POV search base (`006b31c0`).
const NODE_ARRAY_BASE: u32 = 0x006a_bf60;
const LINK_ARRAY_BASE: u32 = 0x006a_bf90;
const POV_SEARCH_BASE: u32 = 0x006b_31c0;
/// `00401020`: the memory manager; `00aa42e0` on it: the thread's scrap heap.
const MEMORY_MANAGER: u32 = 0x0040_1020;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
/// The nodes' set-up (`009a3d00`).
const NODE_ARRAY_SETUP: u32 = 0x009a_3d00;
/// The scale `006ad3b0` applies first (`011d7054`) and `0.25` (`010290b0`, a double).
const SCALE: u32 = 0x011d_7054;
const QUARTER: u32 = 0x0102_90b0;
/// `004e4430` (`cdecl`, one float, `ST0`): rounding up.
const ROUND_UP: u32 = 0x004e_4430;
const POV_NODE_ARRAY_NEW: u32 = 0x006b_35c0;
const POV_LINK_ARRAY_NEW: u32 = 0x006b_3610;
const EDGE_VERT_ARRAY_NEW: u32 = 0x006b_36e0;
/// The zero point (`011f426c`, three words).
const ZERO_POINT: u32 = 0x011f_426c;

/// The two scrap array constructors' shared body: the base constructor, the vtable, the scrap
/// heap at `+0x10` (`heap`, or the thread's when null), then the set-up.
#[allow(clippy::too_many_arguments)]
fn scrap_array_construct(
    e: &mut Engine,
    this: Ptr,
    base_construct: u32,
    vtable: u32,
    setup: u32,
    reserve: u32,
    size: u32,
    heap: u32,
) -> Ptr {
    let base = this.addr();
    if base_construct == NODE_ARRAY_BASE {
        typed_call!(
            FAMILY,
            0x006a_bf60,
            super::search::search_node_array_new(e, this.cast())
        );
    } else {
        typed_call!(
            FAMILY,
            0x006a_bf90,
            super::search::search_link_array_new(e, this.cast())
        );
    }
    e.mem.set_u32(base, vtable);
    let heap = if heap != 0 {
        heap
    } else {
        let manager = e.call(MEMORY_MANAGER, &args![]).u32();
        e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32()
    };
    e.mem.set_u32(base + 0x10, heap);
    if setup == 0x006b_3f40 {
        typed_call!(
            FAMILY,
            0x006b_3f40,
            super::search::init_nodes(e, this.cast(), reserve, size)
        );
    } else {
        e.call(setup, &args![base, reserve, size]);
    }
    this
}

/// `FISTP qword` with chop rounding: the low word.
fn truncate(value: f64) -> u32 {
    u32::from_ne_bytes(
        x87_fistp64_chop(X87Ext::load64(value)).to_ne_bytes()[..4]
            .try_into()
            .unwrap(),
    )
}

// Typed from 006ad1b0
/// The `BSScrapArray<NavMeshSearchNode,1024>` constructor: the base (`006abf60`), the vtable
/// `0106b88c`, the scrap heap at `+0x10` (`heap`, or the thread's when null), then the set-up
/// `009a3d00(base, reserve, size)` (`thiscall(this, reserve, size, heap) -> this`).
pub fn node_scrap_array_new(e: &mut Engine, this: Ptr, reserve: u32, size: u32, heap: u32) -> Ptr {
    scrap_array_construct(
        e,
        this,
        NODE_ARRAY_BASE,
        NODE_SCRAP_VTABLE,
        NODE_ARRAY_SETUP,
        reserve,
        size,
        heap,
    )
}

// Typed from 006ad250
/// The `BSScrapArray<NavMeshSearchLink,1024>` constructor: as the node one with its own base
/// (`006abf90`), vtable (`0106b8b4`) and set-up (`006b3f40`)
/// (`thiscall(this, reserve, size, heap) -> this`).
pub fn link_scrap_array_new(e: &mut Engine, this: Ptr, reserve: u32, size: u32, heap: u32) -> Ptr {
    scrap_array_construct(
        e,
        this,
        LINK_ARRAY_BASE,
        LINK_SCRAP_VTABLE,
        0x006b_3f40,
        reserve,
        size,
        heap,
    )
}

// Typed from 006ad2f0
/// Stores a side's 6-bit field in the word at `+0xc` (`thiscall(this, side, count, first,
/// second)`): for `side` other than 2, the bits from `side * 6 + 0x10` (the shift modulo 32)
/// are cleared and get `count` (at most 15) and, for a count above 1, `first` at 4 bits above
/// and `second` at 5 bits above.
pub fn side_field_pack(e: &mut Engine, this: Ptr, side: u16, count: u16, first: u8, second: u8) {
    if side == 2 {
        return;
    }
    let count = if count > 0xf { 0xf } else { count };
    let mut shift = u32::from(side).wrapping_mul(6).wrapping_add(0x10);
    let field = this.addr() + 0xc;
    let cleared = !(0x3fu32 << (shift & 0x1f)) & e.mem.u32(field);
    e.mem.set_u32(field, cleared);
    if count == 0 {
        return;
    }
    let mut bits = u32::from(count) << (shift & 0x1f);
    if count > 1 {
        shift = shift.wrapping_add(4);
        bits |= u32::from(first) << (shift & 0x1f);
        shift = shift.wrapping_add(1);
        bits |= u32::from(second) << (shift & 0x1f);
    }
    let value = e.mem.u32(field) | bits;
    e.mem.set_u32(field, value);
}

// Typed from 006ad3b0
/// `value` times the scale at `011d7054`, rounded to an integer of at most 15 (`cdecl(value,
/// down, nearest) -> u32`): with `nearest`, down (`00406cc0`) unless the fraction is 0.25 or
/// more (or NaN), then up (`004e4430`); else down when `down` is set, otherwise up.
pub fn quantize_scaled(e: &mut Engine, value: f32, down: bool, nearest: bool) -> u32 {
    let scaled = x87_store32(x87_mul(
        x87_load32(value.to_bits()),
        x87_m32(e.global::<u32>(SCALE)),
    ));
    let result = if nearest {
        let low = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x0040_6cc0,
            crate::crt::game_wrappers::floor_float_copy(e, f32::from_bits(scaled))
        ));
        let low = x87_store32(low);
        let fraction = x87_store32(x87_sub(x87_load32(scaled), x87_m32(low)));
        let quarter: f64 = e.global(QUARTER);
        if x87_load32(fraction) < quarter {
            truncate(x87_load32(low))
        } else {
            let high = e.call(ROUND_UP, &args![scaled]).f64();
            truncate(high)
        }
    } else if down {
        let low = f64::from(typed_call!(
            crate::crt::FAMILY,
            0x0040_6cc0,
            crate::crt::game_wrappers::floor_float_copy(e, f32::from_bits(scaled))
        ));
        truncate(low)
    } else {
        let high = e.call(ROUND_UP, &args![scaled]).f64();
        truncate(high)
    };
    if result > 0xf {
        0xf
    } else {
        result
    }
}

// Typed from 006ad4c0
/// The `PathSmootherPOVSearch` constructor: the base (`006b31c0`), the vtable `0106b9cc`, its
/// members (`+0x2060`, `+0x206c`: `006815c0`; `+0x2084`, `+0x2094`, `+0x20a4`, `+0x20b4`:
/// `006b3570`; `+0x20cc`: `006b35c0`; `+0x20dc`: `006b3610`; `+0x20ec`, `+0x20fc`: `006b36e0`),
/// and its fields cleared (`thiscall(this) -> this`).
pub fn pov_search_new(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.call(POV_SEARCH_BASE, &args![base]);
    e.mem.set_u32(base, POV_SEARCH_VTABLE);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x2060));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x206c));
    for offset in [0x2084u32, 0x2094, 0x20a4, 0x20b4] {
        typed_call!(
            FAMILY,
            0x006b_3570,
            super::smoother_pov::pov_array_ctor(e, Ptr::new(base + offset))
        );
    }
    e.call(POV_NODE_ARRAY_NEW, &args![base + 0x20cc]);
    e.call(POV_LINK_ARRAY_NEW, &args![base + 0x20dc]);
    e.call(EDGE_VERT_ARRAY_NEW, &args![base + 0x20ec]);
    e.call(EDGE_VERT_ARRAY_NEW, &args![base + 0x20fc]);
    e.mem.set_u32(base + 0x2058, 0);
    e.with_stack(0x18, |e, points| {
        for copy in 0..2u32 {
            for i in 0..3u32 {
                let word = e.global::<u32>(ZERO_POINT + 4 * i);
                e.mem.set_u32(points.addr() + 0xc * copy + 4 * i, word);
            }
        }
    });
    e.mem.set_u32(base + 0x207c, 0);
    e.mem.set_u32(base + 0x2080, 0);
    e.mem.set_u32(base + 0x205c, 0);
    e.mem.set_u32(base + 0x20c4, 0);
    e.mem.set_u32(base + 0x20c8, 0);
    e.mem.set_u8(base + 0x2078, 0);
    e.mem.set_u32(base + 0x210c, 0);
    this
}

// Typed from 006ad180
/// Scales the 2D point at `this` by `scale` in place (`thiscall(this, scale) -> this`): each
/// coordinate is `FLD`, `FMUL` by the argument and `FSTP`.
pub fn scale_point_2d(e: &mut Engine, this: Ptr, scale: f32) -> Ptr {
    let base = this.addr();
    let x = x87_mul(x87_load32(e.mem.u32(base)), x87_m32(scale.to_bits()));
    e.mem.set_u32(base, x87_store32(x));
    let y = x87_mul(x87_load32(e.mem.u32(base + 4)), x87_m32(scale.to_bits()));
    e.mem.set_u32(base + 4, x87_store32(y));
    this
}
