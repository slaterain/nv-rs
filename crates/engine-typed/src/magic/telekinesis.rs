//! `bhkTelekinesisListener` and the Havok array helpers (the Xbox PDB unit `fallout/magic`,
//! translated in `crates/engine-fallout-magic/src/units/fallout_magic/run_008070d0.rs` and
//! `run_00807bf0.rs`), native: the listener's constructor, destructor and callbacks, the contact
//! handler that draws a spell contact, the array-header helpers and the Havok memory router
//! allocation.
//!
//! **Threads.** The contact handler and the listener run on the main thread; the array helpers
//! wherever Havok asks. [`super::MAGIC`] is `Threads::Both`. **Floats.** The contact marker's
//! floats are constants (`1.0`, `0.0`) and loaded globals, quieted where the exe loads them into
//! `ST0`.

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// `bhkUtilFunctions::GetNiAVObject` (`00c7fa90`, `cdecl`, one word) and
/// `TESObjectREFR::FindReferenceFor3D` (`0056f930`, `cdecl`, one word).
const GET_NI_AV_OBJECT: u32 = 0x00c7_fa90;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;
/// `__RTDynamicCast` (`00ec43fb`, `cdecl`, five words) and the two type descriptors of the cast
/// in `008070d0`: from `011841cc` to `011a0e88`.
const DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_MAGIC_PROJECTILE: u32 = 0x011a_0e88;
/// `004b5950`, `004b59f0` and `004b5a80` (`cdecl`, one word).
const CONTACT_TEST: u32 = 0x004b_5950;
const CONTACT_OBJECT: u32 = 0x004b_59f0;
const CONTACT_OBJECT_FROM: u32 = 0x004b_5a80;
/// The player (`011dea3c`) and `0089f4e0` on it (`thiscall`: its word +0x638).
const PLAYER: u32 = 0x011d_ea3c;
const PLAYER_WORD_638: u32 = 0x0089_f4e0;
/// `008ace90` (`thiscall`, returns a byte).
const ACTOR_TEST: u32 = 0x008a_ce90;
/// `00408d60` (`thiscall`: the address of a setting's value) on
/// `bDrawSpellContact:General` (`011dbaa4`).
const SETTING_VALUE: u32 = 0x0040_8d60;
const DRAW_SPELL_CONTACT: u32 = 0x011d_baa4;
/// `00632d40` (`thiscall`, one word): copies the contact into a local.
const COPY_CONTACT: u32 = 0x0063_2d40;
/// `004a3a40` (`cdecl`, one word).
const NODE_OF_OBJECT: u32 = 0x004a_3a40;
/// The allocator `00aa13e0` (`cdecl`, the size) and the node constructor `00a5ecb0`
/// (`thiscall`, one word).
const ALLOCATE: u32 = 0x00aa_13e0;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
/// `00414430` (`thiscall`, four floats): fills a local with the floats.
const SET_FOUR: u32 = 0x0041_4430;
/// `00624b10` (`cdecl`, two words: copies three rows), `00458620` (`cdecl`, two words: copies a
/// point), `0043fa80` and `00440460` (`thiscall`, one word: store a rotation and a
/// translation).
const COPY_ROWS: u32 = 0x0062_4b10;
const COPY_POINT: u32 = 0x0045_8620;
const SET_ROTATE: u32 = 0x0043_fa80;
const SET_TRANSLATE: u32 = 0x0044_0460;
/// `MakeTriPoint` (`004b29b0`, `cdecl`, three words) and `TES::AddTempDebugObject`
/// (`00458e20`, `thiscall`, two words) on `TES` (`011dea10`).
const MAKE_TRI_POINT: u32 = 0x004b_29b0;
const ADD_TEMP_DEBUG_OBJECT: u32 = 0x0045_8e20;
const TES: u32 = 0x011d_ea10;
/// The floats 5.0 (`0101712c`) and 50.0 (`0101b268`) the debug marker is made with.
const MARKER_SIZE: u32 = 0x0101_712c;
const MARKER_TIME: u32 = 0x0101_b268;
/// `009185e0` (`thiscall`: the word at +0x94) and `MagicCaster::GetCasterAsActor`
/// (`00815410`).
const WORD_AT_94: u32 = 0x0091_85e0;
const GET_CASTER_AS_ACTOR: u32 = 0x0081_5410;
/// `1.0f` and `0.0f` as `FLD1` / `FLDZ` push them.
const ONE_BITS: u32 = 0x3f80_0000;
const ZERO_BITS: u32 = 0;
/// The `bhkTelekinesisListener` vtables (`01079744`, `01079728`, `01079718`).
const TELEKINESIS_LISTENER_VTABLE: u32 = 0x0107_9744;
const TELEKINESIS_LISTENER_VTABLE_4: u32 = 0x0107_9728;
const TELEKINESIS_LISTENER_VTABLE_8: u32 = 0x0107_9718;
/// The base and member constructors `006234b0`, `0061f580`, `006c0100` and `008c71b0`
/// (`thiscall`, one word), and the destructors `006234d0`, `00554650`, `006c0150`.
const BASE_CONSTRUCT: u32 = 0x0062_34b0;
const BASE_4_CONSTRUCT: u32 = 0x0061_f580;
const BASE_8_CONSTRUCT: u32 = 0x006c_0100;
const MEMBER_14_CONSTRUCT: u32 = 0x008c_71b0;
const BASE_DESTRUCT: u32 = 0x0062_34d0;
const BASE_4_DESTRUCT: u32 = 0x0055_4650;
const BASE_8_DESTRUCT: u32 = 0x006c_0150;
/// `006c1da0` and `006c1dd0` (`thiscall`, one word) on the world at +0x10.
const ADD_LISTENER_4: u32 = 0x006c_1da0;
const ADD_LISTENER_8: u32 = 0x006c_1dd0;
/// `bhkCharacterProxy::operatorP` (`004ae750`, `thiscall`) and `00c9c540` (`thiscall`, one
/// word).
const CHARACTER_PROXY_OPERATOR_P: u32 = 0x004a_e750;
const PROXY_ADD: u32 = 0x00c9_c540;
/// The free `00401030` (`cdecl`, one word).
const FREE: u32 = 0x0040_1030;
/// `00807cb0` (`cdecl`, two words).
const LISTENER_CALLBACK: u32 = 0x0080_7cb0;
/// `bhkTelekinesisListener::Finish` (`00807a10`, `thiscall`, one word).
const TELEKINESIS_LISTENER_FINISH: u32 = 0x0080_7a10;

// Typed from 00807770
/// Unnamed (`thiscall`, `RET 4`: an index): the address of element `index` of an array of
/// 0x70-byte elements whose base is the word at `this` (`base + index * 0x70`, 32-bit
/// wrap-around).
pub fn element_at(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    index
        .wrapping_mul(0x70)
        .wrapping_add(e.mem.u32(this.addr()))
}

/// The reference of the 3D object `body`, or 0.
fn reference_of_body(e: &mut Engine, body: u32) -> u32 {
    let object = e.call(GET_NI_AV_OBJECT, &args![body]).u32();
    if object != 0 {
        return e.call(FIND_REFERENCE_FOR_3D, &args![object]).u32();
    }
    0
}

// Typed from 00807730
/// Unnamed (`thiscall`, `RET 4`; `this` is not read): [`reference_of_body`] of the word.
pub fn reference_of_body_entry(e: &mut Engine, _this: Ptr, body: u32) -> u32 {
    reference_of_body(e, body)
}

/// The debug node of one side of the contact (`008070d0`): `holder` is the local word the
/// code reads the object from, `scale`, `rows` and `point` the locals it fills.
fn draw_contact_side(e: &mut Engine, holder: u32, scale: u32, rows: u32, point: u32) {
    let object = e.mem.u32(holder);
    let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, object));
    let parent = e.call(NODE_OF_OBJECT, &args![held]).u32();
    if parent == 0 {
        return;
    }
    let block = e.call(ALLOCATE, &args![0xacu32]).u32();
    let node = if block != 0 {
        e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
    } else {
        0
    };
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, scale, ONE_BITS, ONE_BITS, ONE_BITS)
    );
    e.vcall(parent, 0xd4, &args![node, scale]);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rows));
    let object = e.mem.u32(holder);
    let transform = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
    let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, transform));
    e.call(COPY_ROWS, &args![rows, source]);
    e.call(SET_ROTATE, &args![node, rows]);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
    let object = e.mem.u32(holder);
    let transform = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, object));
    let source = e.call(0x0043_6aa0, &args![transform]).u32();
    e.call(COPY_POINT, &args![point, source]);
    e.call(SET_TRANSLATE, &args![node, point]);
}

// Typed from 008070d0
/// Unnamed (`thiscall`, `RET 4`: a contact record; `this` is the listener `00806eb0` builds,
/// its owner at +0x650): handles a contact of the character proxy.
///
/// The caster is the reference of the contact's word +0x20 cast to `MagicProjectile`
/// (`__RTDynamicCast`), else the owner at +0x650; when its slot +0x30C answers false nothing
/// happens. The other side is the reference of the word +0x48 (`hit`), an actor when its slot
/// +0x100 answers true. When `004b5950` answers non-zero for the word +0x48, a missing actor,
/// an actor whose slot +0x22C (with 0) answers true, a saved acquire object whose slot +0x40C
/// is neither 0 nor 6, or an actor whose slot +0x214 is 4 or 9 end it. So do the player's word
/// +0x638 being `hit`, and `008ace90` on the actor answering true.
///
/// With `bDrawSpellContact:General` set, a node is put under each side's 3D object at that
/// object's rotation and position ([`draw_contact_side`]). The contact point (the record's
/// first three words) is copied; with the setting set a marker is added there (`MakeTriPoint`
/// with 5.0, `TES::AddTempDebugObject` for 50.0). Then the caster's word +0x94 and, on it,
/// `MagicCaster::GetCasterAsActor`, the slot +0x100 of `hit` again (both answers unused), and
/// the caster's slot +0x304 with the point, the object `004b5a80` gives for `004b59f0`'s answer
/// (or 0), `hit` and 0.
pub fn contact(e: &mut Engine, this: Ptr, contact: u32) {
    let first = e.mem.u32(contact.wrapping_add(0x20));
    let object = typed_call!(
        super::FAMILY,
        0x0080_7730,
        reference_of_body_entry(e, this, first)
    );
    let mut caster = e
        .call(
            DYNAMIC_CAST,
            &args![
                object,
                0u32,
                TYPE_TES_OBJECT_REFR,
                TYPE_MAGIC_PROJECTILE,
                0u32
            ],
        )
        .u32();
    if caster == 0 {
        caster = e.mem.u32(this.addr().wrapping_add(0x650));
    }
    if !e.vcall(caster, 0x30c, &[]).bool() {
        return;
    }
    let second = e.mem.u32(contact.wrapping_add(0x48));
    let hit = typed_call!(
        super::FAMILY,
        0x0080_7730,
        reference_of_body_entry(e, this, second)
    );
    let actor = if hit != 0 && e.vcall(hit, 0x100, &[]).bool() {
        hit
    } else {
        0
    };
    let second = e.mem.u32(contact.wrapping_add(0x48));
    if e.call(CONTACT_TEST, &args![second]).u32() != 0 {
        if actor == 0 {
            return;
        }
        if e.vcall(actor, 0x22c, &args![0u32]).bool() {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(acquired, 0x40c, &[]).u32() != 0 {
                let acquired = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(acquired, 0x40c, &[]).u32() != 6 {
                    return;
                }
            }
        }
        if e.vcall(actor, 0x214, &[]).u32() == 4 {
            return;
        }
        if e.vcall(actor, 0x214, &[]).u32() == 9 {
            return;
        }
    }
    if hit != 0 {
        let player = e.mem.u32(PLAYER);
        if hit == e.call(PLAYER_WORD_638, &args![player]).u32() {
            return;
        }
    }
    if actor != 0 && e.call(ACTOR_TEST, &args![actor]).bool() {
        return;
    }
    e.with_stack(0x190, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x190);
        let local = |offset: u32| ebp.wrapping_sub(offset);
        let draw = e.call(SETTING_VALUE, &args![DRAW_SPELL_CONTACT]).u32();
        if e.mem.u8(draw) != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local(0x40)));
            e.call(COPY_CONTACT, &args![local(0xb0), contact]);
            draw_contact_side(e, local(0x90), local(0xd0), local(0xf4), local(0x100));
            draw_contact_side(e, local(0x68), local(0x120), local(0x144), local(0x150));
        }
        let point = local(0x15c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        let source = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, contact));
        e.call(COPY_POINT, &args![point, source]);
        let draw = e.call(SETTING_VALUE, &args![DRAW_SPELL_CONTACT]).u32();
        if e.mem.u8(draw) != 0 {
            let colour = e
                .call(
                    SET_FOUR,
                    &args![local(0x16c), ONE_BITS, ZERO_BITS, ZERO_BITS, ONE_BITS],
                )
                .u32();
            let size = x87_quiet_bits(e.global::<u32>(MARKER_SIZE));
            let marker = e.call(MAKE_TRI_POINT, &args![size, colour, 1u32]).u32();
            e.call(SET_TRANSLATE, &args![marker, point]);
            let time = x87_quiet_bits(e.global::<u32>(MARKER_TIME));
            let tes = e.mem.u32(TES);
            e.call(ADD_TEMP_DEBUG_OBJECT, &args![tes, marker, time]);
        }
        let target = e.call(WORD_AT_94, &args![caster]).u32();
        if hit != 0 {
            e.vcall(hit, 0x100, &[]);
        }
        if target != 0 {
            e.call(GET_CASTER_AS_ACTOR, &args![target]);
        }
        let second = e.mem.u32(contact.wrapping_add(0x48));
        let found = e.call(CONTACT_OBJECT, &args![second]).u32();
        let source = if found != 0 {
            e.call(CONTACT_OBJECT_FROM, &args![found]).u32()
        } else {
            0
        };
        let x = e.mem.u32(point);
        let y = e.mem.u32(point.wrapping_add(4));
        let z = e.mem.u32(point.wrapping_add(8));
        e.vcall(caster, 0x304, &args![x, y, z, source, hit, 0u32]);
    });
}

/// The proxy add: `bhkCharacterProxy::operatorP` on `this`, then `00c9c540` with the listener.
fn proxy_add(e: &mut Engine, this: Ptr, listener: u32) {
    let proxy = e.call(CHARACTER_PROXY_OPERATOR_P, &args![this]).u32();
    if proxy != 0 {
        e.call(PROXY_ADD, &args![proxy, listener]);
    }
}

// Typed from 00807790
/// The `bhkTelekinesisListener` constructor (`thiscall`, `RET 0xC`): the bases (`006234b0`
/// on `this`, `0061f580` on +4, `006c0100` on +8), the three vtables, +0x14 constructed
/// (`008c71b0` with 0), the three words at +0xC, +0x10 and +0x14 stored, the byte +0x18
/// cleared, and the three bases registered with the word at +0x10 ([`proxy_add`] with `this`,
/// `006c1da0` with `this + 4`, `006c1dd0` with `this + 8`; a null `this` passes 0). Returns
/// `this`.
pub fn telekinesis_listener_construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    world: u32,
    third: u32,
) -> Ptr {
    let base = this.addr();
    e.call(BASE_CONSTRUCT, &args![base]);
    e.call(BASE_4_CONSTRUCT, &args![base.wrapping_add(4)]);
    e.call(BASE_8_CONSTRUCT, &args![base.wrapping_add(8)]);
    e.mem.set_u32(base, TELEKINESIS_LISTENER_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(4), TELEKINESIS_LISTENER_VTABLE_4);
    e.mem
        .set_u32(base.wrapping_add(8), TELEKINESIS_LISTENER_VTABLE_8);
    e.call(MEMBER_14_CONSTRUCT, &args![base.wrapping_add(0x14), 0u32]);
    e.mem.set_u32(base.wrapping_add(0xc), first);
    e.mem.set_u32(base.wrapping_add(0x10), world);
    e.mem.set_u32(base.wrapping_add(0x14), third);
    e.mem.set_u8(base.wrapping_add(0x18), 0);
    let world = e.mem.u32(base.wrapping_add(0x10));
    typed_call!(
        super::FAMILY,
        0x0080_78b0,
        listener_proxy_add(e, Ptr::new(world), base)
    );
    let second_base = if base != 0 { base.wrapping_add(4) } else { 0 };
    let world = e.mem.u32(base.wrapping_add(0x10));
    e.call(ADD_LISTENER_4, &args![world, second_base]);
    let third_base = if base != 0 { base.wrapping_add(8) } else { 0 };
    let world = e.mem.u32(base.wrapping_add(0x10));
    e.call(ADD_LISTENER_8, &args![world, third_base]);
    this
}

// Typed from 008078b0
/// Unnamed (`thiscall`, `RET 4`): when `bhkCharacterProxy::operatorP` (`004ae750`) answers an
/// object for `this`, calls `00c9c540` on it with the word.
pub fn listener_proxy_add(e: &mut Engine, this: Ptr, listener: u32) {
    proxy_add(e, this, listener);
}

/// The destructor body of the `bhkTelekinesisListener` class: the bases in reverse order.
fn listener_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(BASE_8_DESTRUCT, &args![base.wrapping_add(8)]);
    e.call(BASE_4_DESTRUCT, &args![base.wrapping_add(4)]);
    e.call(BASE_DESTRUCT, &args![base]);
}

// Typed from 00807910
/// The destructor body of the `bhkTelekinesisListener` class (`thiscall`): the bases in
/// reverse order (`006c0150` on +8, `00554650` on +4, `006234d0` on `this`).
pub fn listener_destruct_entry(e: &mut Engine, this: Ptr) {
    listener_destruct(e, this);
}

// Typed from 008078e0
/// The scalar deleting destructor of the `bhkTelekinesisListener` class (`thiscall`, `RET 4`):
/// the destructor body (`00807910`) and `00401030` when bit 0 is set. Returns `this`.
pub fn listener_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0080_7910, listener_destruct_entry(e, this));
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}

// Typed from 00807980
/// Unnamed (`thiscall` on the base at +4, `RET 4`): `00807cb0` with the object (`this - 4`)
/// and the word, then, when the object is not null, its slot +0xC with 1.
pub fn base_4_callback(e: &mut Engine, this: Ptr, argument: u32) {
    let object = this.addr().wrapping_sub(4);
    e.call(LISTENER_CALLBACK, &args![object, argument]);
    if object != 0 {
        e.vcall(object, 0xc, &args![1u32]);
    }
}

// Typed from 008079e0
/// Unnamed (`thiscall` on the base at +8, `RET 4`): when the byte +0x10 (the object's +0x18)
/// is set, calls `00807a10` on the object (`this - 8`) with the word.
pub fn base_8_finish(e: &mut Engine, this: Ptr, argument: u32) {
    if e.mem.u8(this.addr().wrapping_add(0x10)) != 0 {
        e.call(
            TELEKINESIS_LISTENER_FINISH,
            &args![this.addr().wrapping_sub(8), argument],
        );
    }
}

/// `00c85750` (no arguments): the thread's Havok memory router.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `0044edb0` (`thiscall`, no stack words): the word at +0x10 of the router, its heap
/// allocator.
const ROUTER_HEAP: u32 = 0x0044_edb0;
/// `hkMemoryAllocator::blockAlloc` (vtable +4; one word: the size) and `blockFree` (vtable +8;
/// two words: block, size).
const SLOT_BLOCK_ALLOC: u32 = 0x4;
const SLOT_BLOCK_FREE: u32 = 0x8;
/// `00c9c140`, `00c9c670`, `00c9c0f0` (`thiscall`, one stack word each).
const ENTITY_STEP_1: u32 = 0x00c9_c140;
const ENTITY_STEP_2: u32 = 0x00c9_c670;
const ENTITY_STEP_3: u32 = 0x00c9_c0f0;

/// The heap allocator of the thread's memory router.
fn router_heap(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.call(ROUTER_HEAP, &args![router]).u32()
}

// Typed from 00807bf0
/// Unnamed in the engine map (`cdecl`, one word): allocates `size` bytes from the heap
/// allocator of the thread's Havok memory router (vtable +4, `blockAlloc`) and returns the
/// block.
pub fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let heap = router_heap(e);
    e.vcall(heap, SLOT_BLOCK_ALLOC, &args![size]).u32()
}

// Typed from 00807c20
/// Unnamed (`cdecl`, one word): when `block` is not null, gives it back to the heap allocator
/// of the thread's Havok memory router as a 0x10-byte block (vtable +8, `blockFree`).
pub fn havok_free(e: &mut Engine, block: u32) {
    if block != 0 {
        let heap = router_heap(e);
        e.vcall(heap, SLOT_BLOCK_FREE, &args![block, 0x10u32]);
    }
}

/// An empty array header: the data word at +0 and the half-word at +4 cleared, the half-word
/// at +6 set to 0x8000.
fn header_init(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u16(this.addr() + 4, 0);
    e.mem.set_u16(this.addr() + 6, 0x8000);
}

// Typed from 00807d10
/// Unnamed (`thiscall`): an empty array header: the data word at +0 and the half-word at +4
/// cleared, the half-word at +6 set to 0x8000. Returns `this`.
pub fn array_header_init(e: &mut Engine, this: Ptr) -> Ptr {
    header_init(e, this);
    this
}

// Typed from 00807c50
/// Unnamed (`thiscall`, plain `RET`): initialises the two array headers at `this` and
/// `this + 8` (`00807d10`) and returns `this`.
pub fn two_array_headers_init(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(super::FAMILY, 0x0080_7d10, array_header_init(e, this));
    typed_call!(
        super::FAMILY,
        0x0080_7d10,
        array_header_init(e, this.byte_add(8))
    );
    this
}

// Typed from 00807da0
/// Unnamed (`thiscall`): the capacity, the low 14 bits of the half-word at +6.
pub fn array_capacity(e: &mut Engine, this: Ptr) -> u32 {
    capacity_of(e, this)
}

/// The capacity: the low 14 bits of the half-word at +6; shared with the release.
fn capacity_of(e: &Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u16(this.addr() + 6) & 0x3fff)
}

/// Gives `data` back to the router heap as `count * 4` bytes.
fn free_array_words(e: &mut Engine, data: u32, count: u32) {
    let heap = router_heap(e);
    e.vcall(heap, SLOT_BLOCK_FREE, &args![data, count << 2]);
}

// Typed from 00807dc0
/// Unnamed (`cdecl`; its one caller `00807d60` cleans three words, the third of which it
/// never reads): gives `data` back to the heap allocator of the thread's Havok memory router
/// as `count * 4` bytes (vtable +8, `blockFree`).
pub fn array_free_words(e: &mut Engine, data: u32, count: u32, _unused_2: u32) {
    free_array_words(e, data, count);
}

// Typed from 00807d60
/// Unnamed (`thiscall`): when bit 0x8000 of the half-word at +6 is clear, frees the array's
/// data (`00807dc0` with the word at +0 and the capacity `00807da0` answers); the exe's 0x18
/// stays on the stack as the third word of the cdecl call.
pub fn array_header_release(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 6) & 0x8000 == 0 {
        let capacity = typed_call!(super::FAMILY, 0x0080_7da0, array_capacity(e, this));
        let data = e.mem.u32(this.addr());
        // The exe's 0x18 is the third word of the cdecl call.
        typed_call!(
            super::FAMILY,
            0x0080_7dc0,
            array_free_words(e, data, capacity, 0x18)
        );
    }
}

// Typed from 00807d40
/// A forwarder: hands `this` to `00807d60`.
pub fn array_header_release_forward(e: &mut Engine, this: Ptr) {
    typed_call!(super::FAMILY, 0x0080_7d60, array_header_release(e, this));
}

// Typed from 00807cb0
/// Unnamed (`cdecl`, two words): calls `00c9c140` on `entity` with `object`, then `00c9c670`
/// with `object + 4` and `00c9c0f0` with `object + 8` (each 0 when `object` is null).
pub fn entity_steps(e: &mut Engine, object: u32, entity: u32) {
    e.call(ENTITY_STEP_1, &args![entity, object]);
    let second = if object == 0 {
        0
    } else {
        object.wrapping_add(4)
    };
    e.call(ENTITY_STEP_2, &args![entity, second]);
    let third = if object == 0 {
        0
    } else {
        object.wrapping_add(8)
    };
    e.call(ENTITY_STEP_3, &args![entity, third]);
}

// Typed from 00807df0
/// Thunk: moves `this` back by 0x4 (`SUB ECX,0x4`) and jumps to `008078e0` (`RET 4`), which
/// reads bit 0 of the one stack word. The caller gets its `EAX`.
pub fn listener_delete_thunk_4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0080_78e0,
        listener_delete(e, Ptr::new(this.addr().wrapping_sub(0x4)), flags)
    )
    .addr()
}

// Typed from 00807e00
/// Thunk: moves `this` back by 0x8 (`SUB ECX,0x8`) and jumps to `008078e0` (`RET 4`), which
/// reads bit 0 of the one stack word. The caller gets its `EAX`.
pub fn listener_delete_thunk_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0080_78e0,
        listener_delete(e, Ptr::new(this.addr().wrapping_sub(0x8)), flags)
    )
    .addr()
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_7770, element_at(Ptr, u32) -> u32),
        entry!(0x0080_7730, reference_of_body_entry(Ptr, u32) -> u32),
        entry!(0x0080_70d0, contact(Ptr, u32)),
        entry!(0x0080_7790, telekinesis_listener_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0080_78b0, listener_proxy_add(Ptr, u32)),
        entry!(0x0080_78e0, listener_delete(Ptr, u32) -> Ptr),
        entry!(0x0080_7910, listener_destruct_entry(Ptr)),
        entry!(0x0080_7980, base_4_callback(Ptr, u32)),
        entry!(0x0080_79e0, base_8_finish(Ptr, u32)),
        entry!(0x0080_7bf0, havok_allocate(u32) -> u32),
        entry!(0x0080_7c20, havok_free(u32)),
        entry!(0x0080_7c50, two_array_headers_init(Ptr) -> Ptr),
        entry!(0x0080_7cb0, entity_steps(u32, u32)),
        entry!(0x0080_7d10, array_header_init(Ptr) -> Ptr),
        entry!(0x0080_7d60, array_header_release(Ptr)),
        entry!(0x0080_7da0, array_capacity(Ptr) -> u32),
        entry!(0x0080_7dc0, array_free_words(u32, u32, u32)),
        entry!(0x0080_7d40, array_header_release_forward(Ptr)),
        entry!(0x0080_7df0, listener_delete_thunk_4(Ptr, u32) -> u32),
        entry!(0x0080_7e00, listener_delete_thunk_8(Ptr, u32) -> u32),
    ]
}
