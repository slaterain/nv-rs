//! `fallout shared/havok/run_0061fba0`'s `TargetEntry` and `ZoneEntry` constructors and the
//! `ZoneEntry` destructor body.
//!
//! The constructors build the embedded list node first, then store their vtable and set up their
//! members; `ZoneEntry`'s destructor body stores its vtable and releases its entry list.
//!
//! **Threads.** Havok's listeners are made and destroyed on the main thread: `Threads::Main`.
//! **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::{zone_target, FAMILY};

/// `00620720` (`run_00620230.rs`): the list node constructor the entries embed (two words).
const ENTRY_NODE_CONSTRUCT: u32 = 0x0062_0720;
/// `00538f40`: runs on each of the entry's two members after their set-up.
const MEMBER_SETUP_AFTER: u32 = 0x0053_8f40;
/// `TargetEntry`'s vtable (RTTI `.?AVTargetEntry@@`).
const TARGET_ENTRY_VTABLE: u32 = 0x0104_d9c4;
/// `ZoneEntry`'s vtable (RTTI `.?AVZoneEntry@@`).
const ZONE_ENTRY_VTABLE: u32 = 0x0104_d9cc;

// Typed from 0061fba0
/// The constructor of `TargetEntry` (RTTI `.?AVTargetEntry@@`): constructs the embedded node at
/// +0x10 with the two arguments, stores the vtable, sets up the members at +0x20 and +0x30
/// (`006815c0`) and runs `00538f40` on both, then sets the word at +0x40 to 0x24. `thiscall`,
/// `RET 8`; answers `this`.
pub fn target_entry_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    e.call(
        ENTRY_NODE_CONSTRUCT,
        &args![base.wrapping_add(0x10), first, second],
    );
    e.mem.set_u32(base, TARGET_ENTRY_VTABLE);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(0x20))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(0x30))
    );
    e.call(MEMBER_SETUP_AFTER, &args![base.wrapping_add(0x20)]);
    e.call(MEMBER_SETUP_AFTER, &args![base.wrapping_add(0x30)]);
    e.mem.set_u32(base.wrapping_add(0x40), 0x24);
    this
}

// Typed from 0061fc10
/// The constructor of `ZoneEntry` (RTTI `.?AVZoneEntry@@`): constructs the embedded node at +4
/// with the two arguments, stores the vtable and clears the word at +0x14. `thiscall`, `RET 8`;
/// answers `this`.
pub fn zone_entry_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    e.call(
        ENTRY_NODE_CONSTRUCT,
        &args![base.wrapping_add(4), first, second],
    );
    e.mem.set_u32(base, ZONE_ENTRY_VTABLE);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    this
}

// Typed from 0061fc50
/// `ZoneEntry`'s destructor body: stores its vtable at +0 and hands `this` to `0061fea0`, which
/// releases the entry list. One word, plain `RET`, returns nothing.
pub fn zone_entry_destroy(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ZONE_ENTRY_VTABLE);
    typed_call!(FAMILY, 0x0061_fea0, zone_target::release_entries(e, this));
}
