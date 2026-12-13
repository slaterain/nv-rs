//! The small functions of `fallout shared/sky` that sit in `run_*` units: a point's scale, a
//! flag word's bits, a float store, a chained list's first node, a flag test and a float pass-on.

use engine_core::abi::RetVal;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `004702f0` (`RET 4`): destroys a chained container's node, deleting it with bit 0 of the flags.
const NODE_DESTRUCT: u32 = 0x0047_02f0;
/// `004168a0` (`thiscall`, four `float` words, `RET 0x10`).
const EXTRADATA_CONSTRUCT: u32 = 0x0041_68a0;

// Typed from 00633b40
/// A point times a scalar (`NiPoint3` operator): each of the three floats of `this` multiplied by
/// `scale`, stored to `result`; answers `result`.
pub fn scale_point(e: &mut Engine, this: Ptr, result: Ptr, scale: f32) -> Ptr {
    let mut product = [0u32; 3];
    for i in 0..3u32 {
        let component = f32::from_bits(e.mem.u32(this.addr() + 4 * i));
        product[i as usize] = (component * scale).to_bits();
    }
    for i in 0..3u32 {
        e.mem.set_u32(result.addr() + 4 * i, product[i as usize]);
    }
    result
}

// Typed from 00633ba0
/// Sets (`set` true) or clears the bits `mask` of the 16-bit flags at `this + 0x18`.
pub fn set_flag_bits(e: &mut Engine, this: Ptr, set: bool, mask: u16) {
    let flags = e.mem.u16(this.addr() + 0x18);
    if set {
        e.mem.set_u16(this.addr() + 0x18, flags | mask);
    } else {
        e.mem.set_u16(this.addr() + 0x18, flags & !mask);
    }
}

// Typed from 006366b0
/// Tests flag bit 0x20 of the object's word at +0x30 and answers the test's result.
pub fn test_flag_0x20(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x20u32)
    )
    .into_ret()
    .u32()
}

// Typed from 0063f790
/// Stores a float at `this + 0xc`, quieted as `FLD`/`FSTP` does.
pub fn store_float_at_0c(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0xc),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 0063f7b0
/// Removes the first node of the chained container `this` (head value at +0, chain at +4): the
/// head value takes the node's value, the chain starts at its successor, and the node is
/// detached and deleted. An empty chain zeroes the head value.
pub fn pop_first_node(e: &mut Engine, this: Ptr) {
    let node = e.mem.u32(this.addr() + 4);
    if node == 0 {
        e.mem.set_u32(this.addr(), 0);
        return;
    }
    let next = e.mem.u32(node + 4);
    e.mem.set_u32(this.addr() + 4, next);
    let value = e.mem.u32(node);
    e.mem.set_u32(this.addr(), value);
    e.mem.set_u32(node + 4, 0);
    e.call(NODE_DESTRUCT, &args![node, 1u32]);
}

// Typed from 006404b0
/// Passes four floats on to `004168a0` on the member at `this + 0x34`, each quieted on the way.
pub fn extra_data_floats(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32, d: u32) {
    let member = this.addr().wrapping_add(0x34);
    let (a, b, c, d) = (
        x87_quiet_bits(a),
        x87_quiet_bits(b),
        x87_quiet_bits(c),
        x87_quiet_bits(d),
    );
    e.call(EXTRADATA_CONSTRUCT, &args![member, a, b, c, d]);
}

/// This family's part of the batch's `run_*` units, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_3b40, scale_point(Ptr, Ptr, f32) -> Ptr),
        entry!(0x0063_3ba0, set_flag_bits(Ptr, bool, u16)),
        entry!(0x0063_66b0, test_flag_0x20(Ptr) -> u32),
        entry!(0x0063_f790, store_float_at_0c(Ptr, f32)),
        entry!(0x0063_f7b0, pop_first_node(Ptr)),
        entry!(0x0064_04b0, extra_data_floats(Ptr, u32, u32, u32, u32)),
    ]
}
