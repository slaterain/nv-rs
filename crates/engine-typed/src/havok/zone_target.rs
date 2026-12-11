//! `fallout shared/havok/bgszonetargetlistener`: the zone target listener, its entry list and the
//! derived zone entry. The listener keeps a list of target entries at +0x14 and a current one at
//! +0x14 of its own; entries are looked up by key, built in front of the list, walked and released.
//!
//! **Threads.** Havok's listeners are made, used and destroyed on the main thread:
//! `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::{run_0061fba0, FAMILY};

/// `00620180` (`run_00620180.rs`): the node after a node of the zone target list.
const ZONE_TARGET_NEXT: u32 = 0x0062_0180;
/// `006206d0` (`run_00620230.rs`): removes a node's target (`RET 8`).
const ZONE_TARGET_NODE_REMOVE: u32 = 0x0062_06d0;
/// `006207a0`: looks one pointer up in the member at the target's +0x10 (`RET 4`).
const ZONE_TARGET_LIST_FIND: u32 = 0x0062_07a0;
/// `0087e9b0` (the actor unit): releases a target (cdecl, one stack word).
const ZONE_TARGET_RELEASE: u32 = 0x0087_e9b0;
/// `operator new` (`00401000`), cdecl, one size word.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `operator delete` (`00401030`), cdecl, one pointer word.
const OPERATOR_DELETE: u32 = 0x0040_1030;
/// Block allocator (`00553300`), cdecl, one size word.
const ALLOCATE_BLOCK: u32 = 0x0055_3300;
/// `0057b730`: looks a key up in the zone entry list that starts at `this + 0x14` (`RET 4`).
const ZONE_ENTRY_FIND: u32 = 0x0057_b730;
/// `00620760` (`run_00620230.rs`): sets up the node at `entry + 0x10` (`RET 8`).
const ZONE_ENTRY_SET: u32 = 0x0062_0760;
/// `006ecd40`: links the node at `entry + 0x10` after the previous head's node (`RET 4`).
const ZONE_ENTRY_LINK: u32 = 0x006e_cd40;
/// `00620230` (`run_00620230.rs`): the scalar deleting destructor of a zone target node (`RET 4`).
const ZONE_TARGET_NODE_DESTROY: u32 = 0x0062_0230;
/// The listener's vtable (RTTI `.?AVBGSZoneTargetListener@@`).
const ZONE_LISTENER_VTABLE: u32 = 0x0104_d9e0;
/// The derived zone entry's vtable.
const ZONE_ENTRY_DERIVED_VTABLE: u32 = 0x0104_d9d8;

// Typed from 00620130
/// `BGSZoneTargetListener::RemoveTarget` (Xbox PDB): `thiscall`, `RET 4`. With a non-null target,
/// walks the node chain that starts at the listener's +4 list (`00726070`) and hands every node,
/// with the target, to `006206d0`; the next node is fetched (`00620180`) before the node is
/// handed over.
pub fn remove_target(e: &mut Engine, this: Ptr, target: Ptr) {
    if target.is_null() {
        return;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    while node != 0 {
        let next = e.call(ZONE_TARGET_NEXT, &args![node]).u32();
        e.call(ZONE_TARGET_NODE_REMOVE, &args![this, node, target]);
        node = next;
    }
}

// Typed from 0061ff30
/// Unnamed. `thiscall`, `RET 4`. With a non-null target: asks the target's member at +0x10
/// (`006207a0`) about the pointer `*(this + 0x14) + 0x10` (null when the listener has none),
/// stores the answer minus 0x10 (or null) back at `this + 0x14` and hands the target to
/// `0087e9b0`.
pub fn set_current_target(e: &mut Engine, this: Ptr, target: Ptr) {
    if target.is_null() {
        return;
    }
    let current = e.mem.u32(this.addr().wrapping_add(0x14));
    let key = if current == 0 {
        0
    } else {
        current.wrapping_add(0x10)
    };
    let found = e
        .call(
            ZONE_TARGET_LIST_FIND,
            &args![target.addr().wrapping_add(0x10), key],
        )
        .u32();
    let updated = if found == 0 {
        0
    } else {
        found.wrapping_sub(0x10)
    };
    e.mem.set_u32(this.addr().wrapping_add(0x14), updated);
    e.call(ZONE_TARGET_RELEASE, &args![target]);
}

// Typed from 00620110
/// Stores the listener's vtable at +0 and hands `this` to `006201c0`, which clears the list.
pub fn listener_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ZONE_LISTENER_VTABLE);
    typed_call!(FAMILY, 0x0062_01c0, clear_targets(e, this));
}

/// The shared body of `0061fc70` and `0061fd70`: looks the key up in the entry list at
/// `this + 0x14` (when the list is not null) and, when nothing is found, builds a new entry
/// (`derived` picks the constructor), fills it, links it in front of the previous head and makes
/// it the new head. Answers the entry found or built.
fn zone_entry_add_target_with(
    e: &mut Engine,
    this: Ptr,
    derived: bool,
    key: u32,
    second: u32,
    third: u32,
) -> u32 {
    let mut found = if e.mem.u32(this.addr().wrapping_add(0x14)) == 0 {
        0
    } else {
        e.call(ZONE_ENTRY_FIND, &args![this, key]).u32()
    };
    if found == 0 {
        let block = e.call(ALLOCATE_BLOCK, &args![0x50u32]).u32();
        let entry = if block == 0 {
            0
        } else if derived {
            typed_call!(
                FAMILY,
                0x0061_fe70,
                zone_entry_derived_construct(e, Ptr::new(block), key, second)
            )
            .addr()
        } else {
            typed_call!(
                FAMILY,
                0x0061_fba0,
                run_0061fba0::target_entry_construct(e, Ptr::new(block), key, second)
            )
            .addr()
        };
        found = entry;
        e.call(
            ZONE_ENTRY_SET,
            &args![entry.wrapping_add(0x10), third, 1u32],
        );
        let head = e.mem.u32(this.addr().wrapping_add(0x14));
        let previous = if head == 0 {
            0
        } else {
            head.wrapping_add(0x10)
        };
        e.call(ZONE_ENTRY_LINK, &args![entry.wrapping_add(0x10), previous]);
        e.mem.set_u32(this.addr().wrapping_add(0x14), entry);
    }
    found
}

// Typed from 0061fc70
/// `ZoneEntry::AddTarget` (engine map name): `thiscall`, `RET 0xC`. Looks the key up in the
/// entries at `this + 0x14` (`0057b730`) when there are any; when none matches, allocates 0x50
/// bytes (`00553300`), constructs an entry in it (`0061fba0`, key and `second`), sets it up
/// (`00620760` on `entry + 0x10`, with `third` and 1), links it in front of the previous head
/// (`006ecd40`) and stores it as the new head. Answers the entry found or built.
pub fn zone_entry_add_target(e: &mut Engine, this: Ptr, key: u32, second: u32, third: u32) -> u32 {
    zone_entry_add_target_with(e, this, false, key, second, third)
}

// Typed from 0061fd70
/// Unnamed: the body of `0061fc70` with the derived entry constructor (`0061fe70`) in place of
/// `0061fba0`. `thiscall`, `RET 0xC`.
pub fn zone_entry_add_target_derived(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    second: u32,
    third: u32,
) -> u32 {
    zone_entry_add_target_with(e, this, true, key, second, third)
}

// Typed from 0061fe70
/// The derived zone entry's constructor: runs `0061fba0` with the two arguments, then stores the
/// vtable `0104d9d8` at +0. `thiscall`, `RET 8`; answers `this`.
pub fn zone_entry_derived_construct(e: &mut Engine, this: Ptr, key: u32, second: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0061_fba0,
        run_0061fba0::target_entry_construct(e, this, key, second)
    );
    e.mem.set_u32(this.addr(), ZONE_ENTRY_DERIVED_VTABLE);
    this
}

// Typed from 0061fea0
/// Unnamed. `fastcall` (`this` in `ECX`), plain `RET`. Walks the entries from `this + 0x14`:
/// takes each entry's following one (`0061fef0`) before handing the entry to `0087e9b0`, then
/// clears `this + 0x14`.
pub fn release_entries(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr().wrapping_add(0x14));
    while node != 0 {
        let next = typed_call!(FAMILY, 0x0061_fef0, next_entry(e, Ptr::new(node)));
        e.call(ZONE_TARGET_RELEASE, &args![node]);
        node = next;
    }
    e.mem.set_u32(this.addr().wrapping_add(0x14), 0);
}

// Typed from 0061fef0
/// Unnamed (the decompiler's library match `UMSFreeVirtualProcessorRoot::SchedulerProxy` is not
/// its body). `thiscall`, plain `RET`. Asks `00726070` on `this + 0x10` and answers its result
/// minus 0x10, or null when it is null.
pub fn next_entry(e: &mut Engine, this: Ptr) -> u32 {
    let step = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this.addr().wrapping_add(0x10))
    );
    if step == 0 {
        0
    } else {
        step.wrapping_sub(0x10)
    }
}

// Typed from 0061ffb0
/// The listener's base constructor: stores the vtable `0104d9e0` at +0 and clears +4.
/// `fastcall`, plain `RET`; answers `this`.
pub fn listener_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ZONE_LISTENER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 0061ffe0
/// `FreeThreadProxyFactory::Create` is the decompiler's library match; the body allocates 0x18
/// bytes (`00401000`) and, when that worked, constructs them with `0061fc10` (`key`,
/// `second`). `thiscall`, `RET 8`; answers the object or null.
pub fn small_entry_create(e: &mut Engine, _this: Ptr, key: u32, second: u32) -> u32 {
    let block = e.call(OPERATOR_NEW, &args![0x18u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0061_fc10,
            run_0061fba0::zone_entry_construct(e, Ptr::new(block), key, second)
        )
        .addr()
    }
}

// Typed from 00620060
/// `BGSZoneTargetListener::CreateTargetEntry` (engine map name): allocates 0x50 bytes
/// (`00553300`) and, when that worked, constructs them with `0061fba0` (`key`, `second`).
/// `thiscall`, `RET 8`; answers the object or null.
pub fn create_target_entry(e: &mut Engine, _this: Ptr, key: u32, second: u32) -> u32 {
    let block = e.call(ALLOCATE_BLOCK, &args![0x50u32]).u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0061_fba0,
            run_0061fba0::target_entry_construct(e, Ptr::new(block), key, second)
        )
        .addr()
    }
}

// Typed from 006200e0
/// `BGSZoneTargetListener::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// (`00620110`) and, when bit 0 of `flags` is set, frees the object (`00401030`). `thiscall`,
/// `RET 4`; answers `this`.
pub fn listener_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_0110, listener_destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}

// Typed from 006201c0
/// Unnamed. `fastcall`, plain `RET`. Walks the nodes from `this + 4`: takes each node's
/// successor (`00620180`) and then destroys the node with `00620230` (flag 1), then clears
/// `this + 4`.
pub fn clear_targets(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr().wrapping_add(4));
    while node != 0 {
        let next = e.call(ZONE_TARGET_NEXT, &args![node]).u32();
        // The exe tests the node again before destroying it; it is never null here.
        if node != 0 {
            e.call(ZONE_TARGET_NODE_DESTROY, &args![node, 1u32]);
        }
        node = next;
    }
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
}
