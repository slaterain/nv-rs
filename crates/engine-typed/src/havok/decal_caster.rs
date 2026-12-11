//! `fallout shared/havok/decalcaster`: `DecalCaster`, which keeps a sphere phantom in a smart
//! pointer at +0x3a0, names it, feeds it contact records and casts through it. The record, filter
//! and phantom helpers it calls stay by address.
//!
//! **Threads.** Main: `Threads::Main`. **Floats.** Main-thread code: plain `f32`, with the x87
//! quieting the translation does at each load (`x87_quiet`), since a `FLD`/`FSTP` pair only quiets
//! a signalling NaN here; a single x87 operation on two floats is the same at either precision,
//! and the stored results go through the x87 store the translation uses (`x87_store32`).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_store32};
use engine_core::{args, typed_call, Engine};

use super::{camera_caster, FAMILY};

/// Offset of the smart pointer that holds the phantom.
const PHANTOM_OFFSET: u32 = 0x3a0;
/// The string `"DecalCaster"` the initializer names the phantom with.
const NAME_STRING: u32 = 0x0104_dcf0;
/// The double the value of `00622f80` is compared with (0.0).
const ZERO: u32 = 0x0101_2060;

/// Block allocator `00aa13e0` (cdecl, one size word).
const ALLOCATE_OBJECT: u32 = 0x00aa_13e0;
/// `0056e950` (Ghidra names it `bhkSphereShape::bhkSphereShape`, unconfirmed): `thiscall`,
/// `RET 8`, a `float` and a flag.
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0056_e950;
/// `0056e090` (unnamed in the engine map): `thiscall`, plain `RET`; constructs the 0x60-byte
/// record `00622d60` keeps on its stack.
const RECORD_CONSTRUCT: u32 = 0x0056_e090;
/// `0056e120` (unnamed in the engine map): `thiscall`, plain `RET`; run on `record + 0x20`.
const RECORD_MEMBER_CONSTRUCT: u32 = 0x0056_e120;
/// `0056ea90` (unnamed in the engine map): `thiscall`, plain `RET`; the record's destructor.
const RECORD_DESTRUCT: u32 = 0x0056_ea90;
/// `008c71b0` (unnamed in the engine map): `thiscall`, `RET 4`; constructs the 4-byte word
/// `00622d60` keeps on its stack.
const FILTER_CONSTRUCT: u32 = 0x008c_71b0;
/// `004a39f0` (unnamed in the engine map): `thiscall`, `RET 4`; run on that word.
const FILTER_SET_LAYER: u32 = 0x004a_39f0;
/// `0059ce80` (unnamed in the engine map): `thiscall`, `RET 4`; run on that word.
const FILTER_SET_SOURCE: u32 = 0x0059_ce80;
/// `004ae750` (unnamed in the engine map): `thiscall`, plain `RET`: the pointer a smart pointer
/// holds.
const POINTER_GET: u32 = 0x004a_e750;
/// `0056e2d0` (Ghidra names it `bhkSimpleShapePhantom::bhkSimpleShapePhantom`, unconfirmed):
/// `thiscall`, `RET 4`.
const PHANTOM_CONSTRUCT: u32 = 0x0056_e2d0;
/// `0066b0d0` (unnamed in the engine map): `thiscall`, `RET 4`; assigns the phantom to the smart
/// pointer at `this + 0x3a0`.
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// `00c82870` (Ghidra names it `bhkCollisionFilter::SetMultiLayerCollision`, unconfirmed):
/// cdecl, three words.
const SET_MULTI_LAYER_COLLISION: u32 = 0x00c8_2870;
/// `00a29680` (unnamed in the engine map): `thiscall`, plain `RET`; run on the smart pointer
/// before and after a call through the pointer it holds.
const POINTER_SCOPE: u32 = 0x00a2_9680;
/// `00cb0c10` (unnamed in the engine map): `thiscall`, `RET 4`; run on `object + 0x74`.
const NAME_ASSIGN: u32 = 0x00cb_0c10;
/// `004a3e00` (unnamed in the engine map): cdecl, destination and source.
const COPY_RECORD: u32 = 0x004a_3e00;
/// `005609f0` (unnamed in the engine map): `thiscall`, plain `RET`; answers a byte in `AL`.
const RESULT_BYTE: u32 = 0x0056_09f0;
/// `00460140` (unnamed in the engine map): `thiscall`, plain `RET`.
const LIST_OF: u32 = 0x0046_0140;
/// `006219f0` (unnamed in the engine map): `thiscall`, `RET 4`.
const RECORD_CONSUME: u32 = 0x0062_19f0;
/// `00cabb00` (Ghidra names it `hkColor::rgbFromChars`, unconfirmed): cdecl, four words.
const COLOR_FROM_BYTES: u32 = 0x00ca_bb00;
/// `00c68e30` (Ghidra names it `bhkWorld::SetDebugObjectColor`, unconfirmed): `thiscall`,
/// `RET 8`.
const SET_DEBUG_COLOR: u32 = 0x00c6_8e30;
/// `00621480` (unnamed in the engine map): cdecl, one word.
const FIRST_OF: u32 = 0x0062_1480;
/// `004ae6c0` (unnamed in the engine map): `thiscall`, plain `RET`; answers a pointer.
const OWNER_OF: u32 = 0x004a_e6c0;
/// `004a3e90` (unnamed in the engine map): cdecl, one `float`; answers a value in `ST0`.
const CONVERT_VALUE: u32 = 0x004a_3e90;
/// `00621b20` (unnamed in the engine map): `thiscall`, `RET 4`; takes a `float`.
const OWNER_SET_VALUE: u32 = 0x0062_1b20;
/// `006233c0` (`run_00623370.rs`): `thiscall`, `RET 4`.
const CASTER_RESET: u32 = 0x0062_33c0;

// Typed from 00622d60
/// `DecalCaster::Init` (engine map name). `thiscall`, `RET 8` (a `float` and a word), the stack
/// realigned to 16 bytes. Builds a sphere shape of the radius (0x14 bytes from `00aa13e0`,
/// `0056e950` with the radius and 1), fills the 0x60-byte record kept on the stack (its first word
/// is what `00559450` answers for a 4-byte word built with `008c71b0`, layer `0x27` through
/// `004a39f0` and `source` through `0059ce80`; its second word the pointer `004ae750` answers for
/// the shape; `0056e120` on `record + 0x20`), makes the phantom from it (0x18 bytes,
/// `0056e2d0`), stores it in the smart pointer at `this + 0x3a0` (`0066b0d0`), names the held
/// object `"DecalCaster"` (`00622f20`), sets the multi-layer collision of layer `0x27`
/// (`00c82870` with `0x1fe3f637` and `0xfffffd47`) and destroys the record. The FS:[0]
/// exception frame is not modelled.
pub fn decal_caster_init(e: &mut Engine, this: Ptr, radius: f32, source: u32) {
    let shape_block = e.call(ALLOCATE_OBJECT, &args![0x14u32]).u32();
    let shape = if shape_block == 0 {
        0
    } else {
        // The radius travels through the x87 stack (`FLD`/`FSTP`).
        e.call(
            SPHERE_SHAPE_CONSTRUCT,
            &args![shape_block, x87_quiet(radius), 1u32],
        )
        .u32()
    };
    // The exe's frame: `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`), 0xb4 bytes below it;
    // the record at `EBP-0x90` and the filter at `EBP-0x94`.
    e.with_stack(0xb4 + 0x10, |e, raw| {
        let ebp = (raw.addr().wrapping_add(0xb4 + 0xf)) & !0xf;
        let record = ebp.wrapping_sub(0x90);
        e.call(RECORD_CONSTRUCT, &args![record]);
        let filter = ebp.wrapping_sub(0x94);
        e.call(FILTER_CONSTRUCT, &args![filter, 0u32]);
        e.call(FILTER_SET_LAYER, &args![filter, 0x27u32]);
        e.call(FILTER_SET_SOURCE, &args![filter, source]);
        let info = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter));
        e.mem.set_u32(record, info);
        let shape_pointer = e.call(POINTER_GET, &args![shape]).u32();
        e.mem.set_u32(record.wrapping_add(4), shape_pointer);
        e.call(RECORD_MEMBER_CONSTRUCT, &args![record.wrapping_add(0x20)]);
        let phantom_block = e.call(ALLOCATE_OBJECT, &args![0x18u32]).u32();
        let phantom = if phantom_block == 0 {
            0
        } else {
            e.call(PHANTOM_CONSTRUCT, &args![phantom_block, record])
                .u32()
        };
        let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
        e.call(POINTER_ASSIGN, &args![holder, phantom]);
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_2f20,
            name_phantom(e, Ptr::new(held), NAME_STRING)
        );
        e.call(
            SET_MULTI_LAYER_COLLISION,
            &args![0x27u32, 0x1fe3_f637u32, 0xffff_fd47u32],
        );
        e.call(RECORD_DESTRUCT, &args![record]);
    });
}

// Typed from 00622f20
/// Unnamed in the engine map. `thiscall`, `RET 4`. Asks the smart pointer `this` for its pointer
/// (`004ae750`); when there is one, brackets `00622f60` (given `name`) on it with `00a29680` on
/// `this` before and after.
pub fn name_phantom(e: &mut Engine, this: Ptr, name: u32) {
    let held = e.call(POINTER_GET, &args![this]).u32();
    if held != 0 {
        e.call(POINTER_SCOPE, &args![this]);
        typed_call!(
            FAMILY,
            0x0062_2f60,
            assign_phantom_name(e, Ptr::new(held), name)
        );
        e.call(POINTER_SCOPE, &args![this]);
    }
}

// Typed from 00622f60
/// Unnamed in the engine map. `thiscall`, `RET 4`: hands `value` to `00cb0c10` on `this + 0x74`.
pub fn assign_phantom_name(e: &mut Engine, this: Ptr, value: u32) {
    e.call(NAME_ASSIGN, &args![this.addr().wrapping_add(0x74), value]);
}

// Typed from 00623070
/// Unnamed in the engine map. `fastcall`, plain `RET`: asks `00460140` on `this` and answers what
/// `00726070` says on its result (the exe leaves that value in `EAX`).
pub fn list_link(e: &mut Engine, this: Ptr) -> u32 {
    let list = e.call(LIST_OF, &args![this]).u32();
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list))
}

// Typed from 00622f80
/// Unnamed in the engine map. `thiscall`, `RET 0xC`, the stack realigned to 16 bytes. When
/// `value` is not 0.0 (the compare is ordered: a NaN counts as not zero), hands it to
/// `00623310`; then runs `006233c0` with 0 and the object's vtable slot `+8`. When the smart
/// pointer at `this + 0x3a0` holds something, builds two 0x20-byte records on the stack
/// (`006815c0`, `00621290`), copies `first` and `second` into them (`004a3e00`), runs `00c9eba0`
/// on the held object with both records, `this` and 0, and asks `005609f0` on what `00621210`
/// answers for a stack byte (the byte it gets is not read afterwards). Ends with `00623070` on
/// `this`; its answer is left in `EAX` (returned here). The /GS stack cookie check is not
/// modelled.
pub fn cast_target(e: &mut Engine, this: Ptr, first: u32, second: u32, value: f32) -> u32 {
    // The stack frame: `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`), 0x50 bytes below it;
    // `frame` is `EBP-0x44`: the byte at `-0x41`, the record at `-0x40` and the record at `-0x20`.
    e.with_stack(0x50 + 0x10, |e, raw| {
        let frame = ((raw.addr().wrapping_add(0x50 + 0xf)) & !0xf).wrapping_sub(0x44);
        let second_record = frame.wrapping_add(4);
        let first_record = frame.wrapping_add(0x24);
        let zero: f64 = e.global(ZERO);
        if f64::from(x87_quiet(value)) != zero {
            typed_call!(FAMILY, 0x0062_3310, owner_set_value(e, this, value));
        }
        e.call(CASTER_RESET, &args![this, 0u32]);
        e.vcall(this.addr(), 8, &args![]);
        let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first_record));
            typed_call!(
                FAMILY,
                0x0062_1290,
                camera_caster::linear_cast_input_init(e, second_record)
            );
            e.call(COPY_RECORD, &args![first_record, first]);
            e.call(COPY_RECORD, &args![second_record, second]);
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                FAMILY,
                0x00c9_eba0,
                camera_caster::world_linear_cast(
                    e,
                    held,
                    first_record,
                    second_record,
                    this.addr(),
                    0
                )
            );
            let result = typed_call!(
                FAMILY,
                0x0062_1210,
                camera_caster::has_hits(e, this.addr(), frame.wrapping_add(3))
            );
            // The byte the exe keeps in `-9` is never read again.
            e.call(RESULT_BYTE, &args![result]);
        }
        typed_call!(FAMILY, 0x0062_3070, list_link(e, this))
    })
}

// Typed from 00623090
/// Unnamed in the engine map. `thiscall`, `RET 8`. When the smart pointer at `this + 0x3a0`
/// holds something: runs `006230f0` (with `first`) on it, the vtable slot `+8` of `second`, and
/// `00623150` (with `second`) on the held object.
pub fn pair_records(e: &mut Engine, this: Ptr, first: u32, second: Ptr) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_30f0,
            consume_record(e, Ptr::new(held), first)
        );
        e.vcall(second.addr(), 8, &args![]);
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_3150,
            target_pointer_slot(e, Ptr::new(held), second.addr())
        );
    }
}

// Typed from 006230f0
/// Unnamed in the engine map. `thiscall`, `RET 4`, the stack realigned to 16 bytes. Builds a
/// 0x1c-byte record on the stack (`006815c0`), copies `source` into it (`004a3e00`) and hands
/// what that answers to `006219f0` on `this`. The /GS stack cookie check is not modelled.
pub fn consume_record(e: &mut Engine, this: Ptr, source: u32) {
    // The record at `EBP-0x20`, `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`, `SUB ESP,0x20`).
    e.with_stack(0x20 + 0x10, |e, raw| {
        let record = ((raw.addr().wrapping_add(0x20 + 0xf)) & !0xf).wrapping_sub(0x20);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, record));
        let copied = e.call(COPY_RECORD, &args![record, source]).u32();
        e.call(RECORD_CONSUME, &args![this, copied]);
    });
}

// Typed from 00623150
/// Unnamed in the engine map. `thiscall`, `RET 4`. Asks the smart pointer `this` for its pointer
/// (`004ae750`); when there is one and its key (`0044ddc0`) is not zero, calls the pointer's
/// vtable slot `+0x44` with `target` and 0, bracketed by `00a29680` on `this`.
pub fn target_pointer_slot(e: &mut Engine, this: Ptr, target: u32) {
    let held = e.call(POINTER_GET, &args![this]).u32();
    if held != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != 0 {
        e.call(POINTER_SCOPE, &args![this]);
        e.vcall(held, 0x44, &args![target, 0u32]);
        e.call(POINTER_SCOPE, &args![this]);
    }
}

// Typed from 006231a0
/// `DecalCaster::Add` (engine map name). `thiscall`, `RET 4`. When the smart pointer at
/// `this + 0x3a0` holds something and `00623230` does not already answer `target`, calls the
/// held object's vtable slot `+0x9c` with `target`; for a non-null `target` it then makes a colour
/// (`00cabb00` with `0xff`, `0x10`, `0x10`, `0x19`) and hands the held object and the colour to
/// `00c68e30` on `target`.
pub fn decal_caster_add(e: &mut Engine, this: Ptr, target: u32) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0
        && typed_call!(FAMILY, 0x0062_3230, current_target(e, this)) != target
    {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.vcall(held, 0x9c, &args![target]);
        if target != 0 {
            let color = e
                .call(COLOR_FROM_BYTES, &args![0xffu32, 0x10u32, 0x10u32, 0x19u32])
                .u32();
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            e.call(SET_DEBUG_COLOR, &args![target, held, color]);
        }
    }
}

// Typed from 00623230
/// Unnamed in the engine map. `thiscall`, plain `RET`. When the smart pointer at `this + 0x3a0`
/// holds something, calls the held object's vtable slot `+0x94` and answers what `00621480` says
/// about its result; otherwise answers 0.
pub fn current_target(e: &mut Engine, this: Ptr) -> u32 {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    let mut answer = 0;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let value = e.vcall(held, 0x94, &args![]).u32();
        answer = e.call(FIRST_OF, &args![value]).u32();
    }
    answer
}

// Typed from 00623310
/// Unnamed in the engine map. `thiscall`, `RET 4`, a `float`. When the smart pointer at
/// `this + 0x3a0` holds something whose owner (`004ae6c0`) is not null, converts the value
/// (`004a3e90`, the answer in `ST0`) and hands it, as a `float`, to `00621b20` on the owner.
pub fn owner_set_value(e: &mut Engine, this: Ptr, value: f32) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let owner = e.call(OWNER_OF, &args![held]).u32();
        if owner != 0 {
            let converted = e.call(CONVERT_VALUE, &args![x87_quiet(value)]).f64();
            e.call(OWNER_SET_VALUE, &args![owner, x87_store32(converted)]);
        }
    }
}
