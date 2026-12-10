//! `fallout/ai/run_009b7a20`: a projectile class's constructor and destructor pair and its
//! per-frame node update: the deleting destructor (`009b7a20`), the constructors (`009b7af0`,
//! `009b7a50`), the destructor (`009b7bc0`), the flag test it asks (`009b7c90`), the nine-flag
//! set-up (`009b7cc0`, whose JIP seam at `0x9b7e14` stays), the node update (`009b7e40`) and the
//! global key getter (`009b7cb0`).
//!
//! **Native.** Calls between these functions are this family's typed calls; the base class's
//! constructor and destructor, the object getter, the flag tests and the exe's helpers are other
//! addresses' calls, and the node slots are called through the slot, as the exe calls them. The
//! leaves (`0043d450`, `006815c0`, `00416870`) are the leaf family's typed calls.
//!
//! **Threads and floats.** The amount comparisons are x87 compares of a loaded float against
//! the exe's double zero, and the size and scale of the node update are x87 products and a
//! quotient at the running thread's precision, stored as floats. Main and the AI threads run
//! it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_div, x87_m32, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `operator delete` (`00401030`, `cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// `009bbef0` (`thiscall`, `RET 0x20`; unit `fallout/ai/combat/projectile`): the base
/// constructor the constructor runs first.
const BASE_CONSTRUCTOR: u32 = 0x009b_bef0;
/// `009bc470` (`thiscall`, no stack word; unit `fallout/ai/combat/projectile`): the base
/// destructor the destructor runs last.
const BASE_DESTRUCTOR: u32 = 0x009b_c470;
/// `004f15a0` (`thiscall`, `RET 4`).
const SET_KIND: u32 = 0x004f_15a0;
/// The class's two vtables (+0 and +0x18), set by the constructor and the destructor.
const VTABLE: u32 = 0x0108_fa44;
const SECOND_VTABLE: u32 = 0x0108_fa38;
/// `004181e0` (`thiscall`, no stack word; unit `fallout shared/extradatalist`): the object
/// the next call is made on.
const BASE_OBJECT: u32 = 0x0041_81e0;
/// `0043fcd0` (`thiscall`, no stack word; unit `fallout shared/modelloader`).
const GET_NODE: u32 = 0x0043_fcd0;
/// `009611e0` (`thiscall`, no stack word; unit `fallout/ai/playercharacter`).
const GET_OWNER: u32 = 0x0096_11e0;
/// `004fd420` (`thiscall`, `RET 4`).
const HAS_FLAG: u32 = 0x004f_d420;

// Typed from 009b7a20
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor. Runs the
/// destructor [`destruct`] and, for bit 0 of `flags`, `operator delete` on `this`. Returns
/// `this`.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009b_7bc0, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 009b7af0
/// Unnamed in the engine map (`thiscall`, `RET 0x20`): a constructor. Runs the base
/// constructor `009bbef0` with the eight words as they came (three words, three words passed
/// by value, two floats copied through the x87 stack), sets the vtables `0108fa44` (+0) and
/// `0108fa38` (+0x18), calls `004f15a0(0x3d)`, clears the word at +0x150 and the byte at
/// +0x154, and sets the floats at +0x158 and +0x15c to 0.0. Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn construct_with(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    first_float: f32,
    second_float: f32,
) -> Ptr {
    e.call(
        BASE_CONSTRUCTOR,
        &args![
            this,
            first,
            second,
            third,
            point_x,
            point_y,
            point_z,
            engine_core::x87::x87_quiet_bits(first_float.to_bits()),
            engine_core::x87::x87_quiet_bits(second_float.to_bits())
        ],
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), SECOND_VTABLE);
    e.call(SET_KIND, &args![this, 0x3du32]);
    e.mem.set_u32(base.wrapping_add(0x150), 0);
    e.mem.set_u8(base.wrapping_add(0x154), 0);
    e.mem.set_u32(base.wrapping_add(0x158), 0.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0x15c), 0.0f32.to_bits());
    this
}

// Typed from 009b7bc0
/// Unnamed in the engine map (`thiscall`, no stack word): the destructor. Sets the vtables
/// `0108fa44` (+0) and `0108fa38` (+0x18); when [`flag_test`] on the base object
/// (`004181e0`) answers nonzero and `0043fcd0` gives a node, asks the node (vtable slot +0x9c)
/// for the entry keyed by the word [`global_key`] returns; with an entry, calls vtable slot
/// +0xe8 of the entry's owner (`009611e0`) with the entry. Last, the base destructor
/// `009bc470`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), SECOND_VTABLE);
    let object = e.call(BASE_OBJECT, &args![this]).u32();
    if typed_call!(FAMILY, 0x009b_7c90, flag_test(e, Ptr::new(object))) & 0xff != 0
        && e.call(GET_NODE, &args![this]).u32() != 0
    {
        let node = e.call(GET_NODE, &args![this]).u32();
        let key = typed_call!(FAMILY, 0x009b_7cb0, global_key(e));
        let entry = e.vcall(node, 0x9c, &args![key]).u32();
        if entry != 0 {
            let owner = e.call(GET_OWNER, &args![entry]).u32();
            e.vcall(owner, 0xe8, &args![entry]);
        }
    }
    e.call(BASE_DESTRUCTOR, &args![this]);
}

// Typed from 009b7c90
/// Unnamed in the engine map (`thiscall`, no stack word): `004fd420(0x100)` on `this`; its
/// `EAX` is passed on (callers test the low byte).
pub fn flag_test(e: &mut Engine, this: Ptr) -> u32 {
    e.call(HAS_FLAG, &args![this, 0x100u32]).u32()
}

/// The object `0044ddc0` is called on (`011f2250`).
const STATE_OWNER: u32 = 0x011f_2250;
/// `004fdf60` (`thiscall`, no stack word; unit `fallout shared/bgsprojectile`).
const FIRST_TEST: u32 = 0x004f_df60;
/// `009a7f80` (`thiscall`, no stack word; unit `fallout/ai/combat/combatutilities`).
const SECOND_TEST: u32 = 0x009a_7f80;
/// `00966980` (`thiscall`, no stack word; returns a float in ST0).
const AMOUNT: u32 = 0x0096_6980;
/// `0.0` (`double`) the amount is compared with.
const ZERO_DOUBLE: u32 = 0x0101_2060;
/// `005de0a0` (`thiscall`, `RET 8`: a flag mask and a value; unit
/// `fallout shared/tesscriptfunctions`).
const SET_FLAG: u32 = 0x005d_e0a0;
/// `009bda10` (`thiscall`, no stack word; unit `fallout/ai/combat/projectile`).
const AFTER_FLAGS: u32 = 0x009b_da10;

// Typed from 009b7cc0
/// Unnamed in the engine map (`thiscall`, no stack word): sets nine flags through
/// `005de0a0(mask, value)`. With `first` the low byte `004fdf60` gives on the base object
/// (`004181e0`), `second` 0 when `0044ddc0` on `011f2250` answers 4 and otherwise the low
/// byte of `009a7f80` on the base object, and `positive` whether the amount `00966980`
/// gives on the base object is above the `double` at `01012060` (ordered): mask 0x10 gets
/// `first`, 1 and 8 get `second`, 0x20 `first && second`, 2 `!first && second`, 0x40
/// `positive && !second`, 0x100 gets 1, 0x8000 `second == 0`, 0x2000 `second`. Then
/// `009bda10`. At `0x9b7e14` JIP's O4 (`bProjImpactDmgFix`) may replace the 0x8000 call.
pub fn set_nine_flags(e: &mut Engine, this: Ptr) {
    let in_state_four =
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, STATE_OWNER)) == 4;
    let object = e.call(BASE_OBJECT, &args![this]).u32();
    let first = e.call(FIRST_TEST, &args![object]).u8();
    let second = if in_state_four {
        0u8
    } else {
        let object = e.call(BASE_OBJECT, &args![this]).u32();
        e.call(SECOND_TEST, &args![object]).u8()
    };
    let object = e.call(BASE_OBJECT, &args![this]).u32();
    let amount = e.call(AMOUNT, &args![object]).f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    let positive = amount > zero;
    let flags: [(u32, u32); 9] = [
        (0x10, u32::from(first)),
        (1, u32::from(second)),
        (8, u32::from(second)),
        (0x20, u32::from(first != 0 && second != 0)),
        (2, u32::from(first == 0 && second != 0)),
        (0x40, u32::from(positive && second == 0)),
        (0x100, 1),
        (0x8000, u32::from(second == 0)),
        (0x2000, u32::from(second)),
    ];
    for (mask, value) in flags {
        // 009b7e14: JIP's O4 (`bProjImpactDmgFix`) replaces the 0x8000 call: the seam sets
        // the flag only for a flagged projectile base and never clears it (words: the
        // projectile, the value). One load while JIP is not installed.
        if mask == 0x8000
            && e.jip_patches() & engine_core::extend::jip_patches::PROJ_IMPACT_DMG_FIX != 0
            && e.site(0x009b_7e14, &[this.addr(), value]).is_some()
        {
            continue;
        }
        e.call(SET_FLAG, &args![this, mask, value]);
    }
    e.call(AFTER_FLAGS, &args![this]);
}

/// `0043b300` (`cdecl`, two words; unit `fallout shared/modelloader`): tests the node
/// against the word given (`011f4428`).
const NODE_TEST: u32 = 0x0043_b300;
const NODE_TEST_KEY: u32 = 0x011f_4428;
/// `00450f90` (`thiscall`, `RET 4`; unit `fallout shared/tes`).
const NODE_SET: u32 = 0x0045_0f90;
/// `006a78f0` (`thiscall`, no stack word; returns a float in ST0).
const BASE_AMOUNT: u32 = 0x006a_78f0;
/// `0045bc00` (`thiscall`, `RET 4`; unit `fallout shared/tes`).
const NODE_CHILD_PRESENT: u32 = 0x0045_bc00;
/// `00444d00` (`thiscall`, `RET 4`; unit `fallout shared/modelloader`): a flag test
/// (low byte of `EAX`).
const TEST_FLAG: u32 = 0x0044_4d00;
/// `0043b4a0` (`thiscall`, `RET 4`; unit `fallout shared/modelloader`).
const NODE_CHILD: u32 = 0x0043_b4a0;
/// `0043c490` (`thiscall`, no stack word; unit `fallout shared/modelloader`).
const NODE_TRANSFORM: u32 = 0x0043_c490;
/// `00439ef0` (`thiscall`, `RET 8`; unit `fallout shared/multiboundmarkerdata`).
const TRANSFORM_APPLY: u32 = 0x0043_9ef0;
/// `00457990` (`thiscall`, no stack word; returns a float in ST0).
const LOCAL_LENGTH: u32 = 0x0045_7990;
/// `0084d030` (`thiscall`, no stack word; returns a float in ST0).
const BOUND_RADIUS: u32 = 0x0084_d030;
/// `009669c0` (`thiscall`, no stack word; returns a float in ST0).
const DIVISOR: u32 = 0x0096_69c0;
/// `009bf370` (`thiscall`, `RET 0x10`: a float and a point by value).
const SET_SCALED_POINT: u32 = 0x009b_f370;
/// `009bf470` (`thiscall`, `RET 8`; engine map `Projectile::Sync3DWithReference`).
const SYNC_WITH_REFERENCE: u32 = 0x009b_f470;
/// `0043d410` (`thiscall`, `RET 0xc`: a float and two words): builds the 0xc-byte local
/// passed to the node.
const MAKE_UPDATE: u32 = 0x0043_d410;
/// `00508070` and `00979260` (`thiscall`, no stack word; floats in ST0): compared at the
/// end.
const LIMIT: u32 = 0x0050_8070;
const ELAPSED: u32 = 0x0097_9260;

// Typed from 009b7e40
/// Unnamed in the engine map (`thiscall`, no stack word). Gets a node from vtable slot
/// +0x1d0; with a node that passes `0043b300(011f4428, node)`: `00450f90(0)` on it; when the
/// amount `006a78f0` gives on the base object (`004181e0`) is above the `double` at
/// `01012060` (ordered), for child 0 and child 1 present (`0045bc00`) sets the child
/// (`0043b4a0`, then `00450f90`) to `00444d00(0x10)` (child 0) or its negation (child 1).
/// Then, when `00444d00(0x10)` answers nonzero: copies the node's world bound (`0043d450`,
/// four words), applies the node's transform (`0043c490`, `00439ef0` with a local and the
/// bound's centre `006815c0`), computes `size = (float)(radius + length)` from `0084d030` on
/// the bound and `00457990` on the local (x87, rounded to `float`) and
/// `scale = (float)(size / 009669c0())`, calls `009bf370(scale, point(0, size, 0))` (the
/// point from `00416870`), `009bf470(0, 1)`, builds a local with `0043d410(0.0, 0, 0)` and
/// passes it to the node's vtable slot +0xb8; last, when the value `00979260` gives is below
/// the one `00508070` gives (ordered), `00450f90(1)` on the node.
pub fn update_node(e: &mut Engine, this: Ptr) {
    let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    if node == 0 {
        return;
    }
    if e.call(NODE_TEST, &args![NODE_TEST_KEY, node]).u8() == 0 {
        return;
    }
    e.call(NODE_SET, &args![node, 0u32]);
    let object = e.call(BASE_OBJECT, &args![this]).u32();
    let amount = e.call(BASE_AMOUNT, &args![object]).f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if amount > zero {
        if e.call(NODE_CHILD_PRESENT, &args![node, 0u32]).u32() != 0 {
            let value = u32::from(e.call(TEST_FLAG, &args![this, 0x10u32]).u8());
            let child = e.call(NODE_CHILD, &args![node, 0u32]).u32();
            e.call(NODE_SET, &args![child, value]);
        }
        if e.call(NODE_CHILD_PRESENT, &args![node, 1u32]).u32() != 0 {
            let value = u32::from(e.call(TEST_FLAG, &args![this, 0x10u32]).u8() == 0);
            let child = e.call(NODE_CHILD, &args![node, 1u32]).u32();
            e.call(NODE_SET, &args![child, value]);
        }
    }
    if e.call(TEST_FLAG, &args![this, 0x10u32]).u8() == 0 {
        return;
    }
    // The frame below `EBP`: offsets are `0x58 - k` for the exe's `[EBP - k]`.
    e.with_stack(0x58, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x58).wrapping_sub(k);
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        for word in 0..4u32 {
            let value = e.mem.u32(bound.wrapping_add(4 * word));
            e.mem.set_u32(at(0x1c).wrapping_add(4 * word), value);
        }
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x1c)));
        let transform = e.call(NODE_TRANSFORM, &args![node]).u32();
        e.call(TRANSFORM_APPLY, &args![transform, at(0x28), center]);
        let length = e.call(LOCAL_LENGTH, &args![at(0x28)]).f64();
        let radius = e.call(BOUND_RADIUS, &args![at(0x1c)]).f64();
        let size = x87_store32(x87_add(radius, length));
        let divisor = e.call(DIVISOR, &args![this]).f64();
        let scale = x87_store32(x87_div(x87_m32(size), divisor));
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x44), 0u32, size, 0u32)
        );
        let point_x = e.mem.u32(point);
        let point_y = e.mem.u32(point.wrapping_add(4));
        let point_z = e.mem.u32(point.wrapping_add(8));
        e.call(
            SET_SCALED_POINT,
            &args![this, scale, point_x, point_y, point_z],
        );
        e.call(SYNC_WITH_REFERENCE, &args![this, 0u32, 1u32]);
        e.call(MAKE_UPDATE, &args![at(0x38), 0u32, 0u32, 0u32]);
        e.vcall(node, 0xb8, &args![at(0x38)]);
    });
    let limit = e.call(LIMIT, &args![this]).f64();
    let elapsed = e.call(ELAPSED, &args![this]).f64();
    if elapsed < limit {
        e.call(NODE_SET, &args![node, 1u32]);
    }
}

/// `Projectile::Projectile` (`009bbc70`, Xbox PDB): `thiscall`, one word (`RET 4`).
const PROJECTILE_CONSTRUCT: u32 = 0x009b_bc70;
/// The word [`global_key`] returns (`0x011c6278`).
const GLOBAL_KEY: u32 = 0x011c_6278;

// Typed from 009b7a50
/// Unnamed in the engine map (`thiscall`, `RET 4`): the other constructor of this class.
/// `Projectile::Projectile` (`009bbc70`) with the byte `flag`, the vtables `0108fa44`
/// (+0) and `0108fa38` (+0x18), `004f15a0(0x3d)`, the word at +0x150 and the byte at
/// +0x154 cleared and the floats at +0x158 and +0x15c set to 0.0. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    let p = this.addr();
    e.call(PROJECTILE_CONSTRUCT, &args![this, u32::from(flag)]);
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u32(p.wrapping_add(0x18), SECOND_VTABLE);
    e.call(SET_KIND, &args![this, 0x3du32]);
    e.mem.set_u32(p.wrapping_add(0x150), 0);
    e.mem.set_u8(p.wrapping_add(0x154), 0);
    e.mem.set_u32(p.wrapping_add(0x158), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x15c), 0.0f32.to_bits());
    this
}

// Typed from 009b7cb0
/// Unnamed in the engine map (no words): the word at `0x011c6278`.
pub fn global_key(e: &mut Engine) -> u32 {
    e.mem.u32(GLOBAL_KEY)
}
