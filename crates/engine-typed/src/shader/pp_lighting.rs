//! `BSShaderPPLightingProperty`-derived class (`010b9910`) methods the linker placed in
//! `run_00bb4520`: the constructor and destructor, the RTTI getter, the create function, the pass
//! list set-up and the small vtable jumps.
//!
//! The class is 0x108 bytes: the base `BSShaderPPLightingProperty`'s fields, then its own pass at
//! +0x100. Floats: one compare of a float with 0.0, exact in `f64`.

use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The class's vtable (`010b9910`) and RTTI record (`012007b0`).
const VTABLE: u32 = 0x010b_9910;
const RTTI: u32 = 0x0120_07b0;
/// The base class's constructor (`00b66f50`) and destructor (`00b67380`), and the allocation
/// (`00aa13e0`).
const PP_LIGHTING_CONSTRUCTOR: u32 = 0x00b6_6f50;
const PP_LIGHTING_DESTRUCTOR: u32 = 0x00b6_7380;
const NI_NEW: u32 = 0x00aa_13e0;
/// The class's own pass word (+0x100).
const OWN_PASS: u32 = 0x100;
/// The base methods the jumps reach: `00b68dc0`, `00b667e0`, `PostLinkObject` (`00b68fe0`)
/// and `GetViewerStrings` (`00b690d0`).
const PP_LIGHTING_00B68DC0: u32 = 0x00b6_8dc0;
const PP_LIGHTING_00B667E0: u32 = 0x00b6_67e0;
const PP_LIGHTING_POST_LINK_OBJECT: u32 = 0x00b6_8fe0;
/// The pass list's maker (`00ba97b0`) at +0x50, and `RenderPassArray::Add` (`00ba9ee0`).
const CHECK_CREATE_PASSES: u32 = 0x00ba_97b0;
const PASSES: u32 = 0x50;
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// The flags word at +0x20 (bit 1 read).
const FLAGS: u32 = 0x20;

// Typed from 00bb4520
/// The default constructor: the base constructor, the vtable, then the pass at +0x100 cleared.
/// Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(PP_LIGHTING_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OWN_PASS, 0);
    this
}

// Typed from 00bb44f0
/// A vtable entry: a jump to `00b68dc0` with the same `this` and word.
pub fn jump_68dc0(e: &mut Engine, this: Ptr, word: u32) {
    e.call(PP_LIGHTING_00B68DC0, &args![this, word]);
}

// Typed from 00bb4500
/// A vtable entry: a jump to `00b667e0` with the same `this` and word; answers its bool.
pub fn jump_667e0(e: &mut Engine, this: Ptr, word: u32) -> bool {
    e.call(PP_LIGHTING_00B667E0, &args![this, word]).bool()
}

// Typed from 00bb4510
/// A vtable entry: a jump to `BSShaderPPLightingProperty::PostLinkObject` with the same `this`
/// and word.
pub fn post_link_object(e: &mut Engine, this: Ptr, word: u32) {
    e.call(PP_LIGHTING_POST_LINK_OBJECT, &args![this, word]);
}

// Typed from 00bb45b0
/// The destructor: the vtable, then the base `BSShaderPPLightingProperty` destructor.
pub fn destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(PP_LIGHTING_DESTRUCTOR, &args![this]);
}

// Typed from 00bb45c0
/// A vtable entry (`ECX` unread): answers the address `012007b0`.
pub fn rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00bb45d0
/// The creator the stream's registration holds, no arguments: 0x108 bytes allocated; when that
/// succeeds the constructor's body runs on them. Answers the block or null.
pub fn create_object(e: &mut Engine) -> u32 {
    let block = e.call(NI_NEW, &args![0x108u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00bb_4520, construct(e, Ptr::new(block)));
    block
}

// Typed from 00bb5c90
/// One word (a geometry): answers 0 when 0.0 is below the float at +0xe0 (a NaN goes on). Else
/// makes the pass list at +0x50; when it is empty, adds one pass for the geometry: by whether the
/// geometry's +0xb8 block has +0x28 set, bit 9 of its +0x9c block's `u16` +0x18 (false without
/// one) and bit 1 of the flags at +0x20: 0x2ec/0x2ed, 0x2e6/0x2e7 with +0x28; 0x2e0/0x2e1,
/// 0x2da/0x2db without. Answers the pass list.
pub fn setup_passes(e: &mut Engine, this: Ptr, geometry: u32) -> u32 {
    let base = this.addr();
    let value = f64::from(f32::from_bits(e.mem.u32(base + 0xe0)));
    if 0.0 < value {
        return 0;
    }
    let block = e.mem.u32(geometry + 0x9c);
    let mut bit9 = false;
    if block != 0 {
        bit9 = (e.mem.u16(block + 0x18) >> 9) & 1 != 0;
    }
    let data = e.mem.u32(geometry + 0xb8);
    let set = e.mem.u32(data + 0x28) != 0;
    e.call(CHECK_CREATE_PASSES, &args![base, 1u32]);
    let list = e.mem.u32(base + PASSES);
    if e.mem.u32(list + 0x10) != 0 {
        return e.mem.u32(base + PASSES);
    }
    let bit1 = e.mem.u8(base + FLAGS) & 2 != 0;
    let pass: u32 = match (set, bit9, bit1) {
        (true, true, true) => 0x2ed,
        (true, true, false) => 0x2ec,
        (true, false, true) => 0x2e7,
        (true, false, false) => 0x2e6,
        (false, true, true) => 0x2e1,
        (false, true, false) => 0x2e0,
        (false, false, true) => 0x2db,
        (false, false, false) => 0x2da,
    };
    e.call(
        RENDER_PASS_ARRAY_ADD,
        &args![list, geometry, pass, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
    );
    e.mem.u32(base + PASSES)
}
