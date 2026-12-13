use super::mul;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const ATAN2: u32 = 0x00cb_ff80;
fn axis_sums(e: &Engine, data: u32, index: u32) -> (f32, f32) {
    let a = table_entry(e, TABLE_A, index);
    let b = table_entry(e, TABLE_B, index);
    let axis = load_vec(e, slot(data, a, 5));
    let sum_b = sum3(mul(load_vec(e, slot(data, b, 8)), axis));
    let sum_a = sum3(mul(load_vec(e, slot(data, a, 8)), axis));
    (sum_b, sum_a)
}
const TABLE_A: u32 = 0x011b_5a90;
const TABLE_B: u32 = 0x011b_5a94;
fn slot(base: u32, index: u32, bias: u32) -> u32 {
    base.wrapping_add(index.wrapping_add(bias) << 4)
}
fn table_entry(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

fn sum3(lanes: Vec4) -> f32 {
    lanes[2] + (lanes[1] + lanes[0])
}
const VTABLE: u32 = 0x010d_0b9c;
// Typed from 00d50450
pub fn passes_the_two_axis_sums_to_the_arc_tangent(e: &mut Engine, base: Ptr, index: u32) -> f64 {
    let (first, second) = axis_sums(e, base.addr(), index);
    e.call(ATAN2, &args![first.to_bits(), second.to_bits()])
        .f64()
}

// Typed from 00d50c00
pub fn initialises_the_atom_around_the_member_call_when_flagged(
    e: &mut Engine,
    this: Ptr,
    flag: u32,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    let atom = t + 0xc;
    if flag != 0 {
        let word = e.mem.u32(atom + 8);
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(word)
            )
        );
    }
    typed_call!(FAMILY,0x00dd_0420, crate::havok::dispatch_ops::support_98_a_zero_flag_changes_nothing::a_zero_flag_changes_nothing(e, t + 0x18, flag));
    if flag != 0 {
        typed_call!(
            FAMILY,
            0x00d2_1ce0,
            crate::havok::dispatch_ops::hkpconstraintatom::hkp_bridge_constraint_atom_init(
                e,
                Ptr::new(atom),
                Ptr::new(t)
            )
        );
    }
    this
}

// Typed from 00d51620
pub fn empties_the_four_arrays(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    for (array, shift) in [(0x34, 2), (0x28, 2), (0x1c, 2), (0x10, 4)] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(t + array + 8);
        e.mem.set_u32(t + array + 4, 0);
        if capacity & 0x8000_0000 == 0 {
            let block = e.mem.u32(t + array);
            e.vcall(
                allocator,
                0x10,
                &args![block, (capacity & 0x3fff_ffff) << shift],
            );
        }
        e.mem.set_u32(t + array, 0);
        e.mem.set_u32(t + array + 8, 0x8000_0000);
    }
}
