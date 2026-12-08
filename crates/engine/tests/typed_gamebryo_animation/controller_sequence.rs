//! The differential test of the controller sequence functions in
//! `engine_typed::animation::controller_sequence` against their translations in
//! `engine_gamebryo`'s `nicontrollersequence.rs`. Each test runs the native function and the
//! translation on the same memory and inputs and compares the results, the memory written and
//! the calls made, under both x87 control words. The world: sequences, their item and tag arrays,
//! objects with a vtable whose slots are stand-ins for the virtual calls, and the exe's constants.
//!
//! Functions of this batch that the native code calls are reached by address while this batch is
//! not yet in `animation/mod.rs`: the call's words still compare through
//! `translation_calls_plainly`, and `goes_by_address` accepts the direct run's by-address call
//! (their own tests cover them directly).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::{self, controller_sequence};

// ---- The exe's addresses and constants ----

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const FIXED_STRING_011F49E0: u32 = 0x011f_49e0;
const NEGATIVE_FLT_MAX_FLOAT: u32 = 0x0101_5f5c;
const NEGATIVE_FLT_MAX_DOUBLE: u32 = 0x0102_41b0;
const FLT_MAX_FLOAT: u32 = 0x0109_6548;
const FLT_MAX_DOUBLE: u32 = 0x0102_31b0;
const INVALID_INDEX: u32 = 0x0109_6320;
const INVALID_BLEND_INDEX: u32 = 0x0109_6968;
const TEXT_PROP: u32 = 0x0109_6554;
const TEXT_PROP_MARKER: u32 = 0x0109_6614;
const TEXT_TREAD_TRANSF_CONTROLLER: u32 = 0x0109_6564;
const TEXT_BIP01: u32 = 0x0101_e460;
const MORPH_TAG_POINTER: u32 = 0x011a_8244;
const MORPH_TAG_LENGTH: u32 = 0x011a_8248;
const STRING_COPY_SECURE: u32 = 0x00ec_65a6;
const STRCHR: u32 = 0x00ec_7690;
const SPRINTF: u32 = 0x00ec_623a;
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_STRNICMP: u32 = 0x00aa_1370;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x0040_1050;
const ATEXIT: u32 = 0x00ec_658f;
const ID_TAG_RESET: u32 = 0x00a3_0640;
const ID_TAG_DESTRUCT: u32 = 0x00a3_0750;
const INTERP_ITEM_DESTRUCT: u32 = 0x00a3_0700;

const SLOT_DELETE_THIS: u32 = 0x04;
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_DEACTIVATE: u32 = 0x8c;
const SLOT_GET_AV_OBJECT: u32 = 0x8c;
const SLOT_SET_TARGET: u32 = 0x98;
const SLOT_SELECTIVE_UPDATE_FLAGS: u32 = 0xa0;
const SLOT_GET_INTERPOLATOR_COUNT: u32 = 0xb4;
const SLOT_GET_INTERPOLATOR_ID: u32 = 0xb8;
const SLOT_GET_INTERPOLATOR_INDEX: u32 = 0xbc;
const SLOT_GET_INTERPOLATOR_INDEX_FX: u32 = 0xc0;
const SLOT_GET_INTERPOLATOR: u32 = 0xc4;
const SLOT_INTERPOLATOR_ACCEPTS_PALETTE: u32 = 0xcc;
const SLOT_GET_CTLR_ID: u32 = 0xd0;
const SLOT_CREATE_POSE_INTERPOLATOR: u32 = 0xd4;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_CREATE_CLONE: u32 = 0x48;

/// The vtable of the test objects: slot `n` is the stand-in at `target(n)`.
const OBJECT_VTABLE: u32 = 0x0300_0000;
const STREAM_VTABLE: u32 = 0x0300_2000;

fn target(slot: u32) -> u32 {
    0x0300_1000 + slot
}

// ---- Fixtures ----

/// Maps the exe pages the fixtures read and fills the constants they need.
fn exe_data(e: &mut Engine) {
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_4000,
        0x0101_5000,
        0x0101_e000,
        0x0102_3000,
        0x0102_4000,
        0x0104_4000,
        0x0105_a000,
        0x0109_6000,
        0x0109_b000,
        0x011a_8000,
        0x011f_3000,
        0x011f_4000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x0120_0000, 0x1000);
    e.mem.set_u32(0x0120_0000, 0x0120_0100);
    e.mem.set_u32(0x0120_0004, 0);
    e.mem.set_u32(NEGATIVE_FLT_MAX_FLOAT, 0xff7f_ffff);
    e.mem
        .set_u64(NEGATIVE_FLT_MAX_DOUBLE, f64::from(f32::MIN).to_bits());
    e.mem.set_u32(FLT_MAX_FLOAT, 0x7f7f_ffff);
    e.mem.set_u64(FLT_MAX_DOUBLE, f64::from(f32::MAX).to_bits());
    e.mem.set_u16(INVALID_INDEX, 0xffff);
    e.mem.set_u8(INVALID_BLEND_INDEX, 0xfe);
    e.mem.set_u32(EMPTY_FIXED_STRING, 0x9000);
    e.mem.set_u32(FIXED_STRING_011F49E0, 0x7800);
    put_text(e, TEXT_PROP, "PROP\n");
    put_text(e, TEXT_PROP_MARKER, "PROP");
    put_text(e, TEXT_TREAD_TRANSF_CONTROLLER, "BSTreadTransfController");
    put_text(e, TEXT_BIP01, "Bip01");
}

/// A vtable of stand-in slots, each registered by the caller as it needs.
fn object_vtable(e: &mut Engine) {
    let slots: Vec<u32> = (0..0x38).map(|slot| target(slot * 4)).collect();
    e.put_vtable(OBJECT_VTABLE, &slots);
}

/// The reference-counting stand-ins: the counts live in memory.
fn interlocked(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
}

/// A counted test object (vtable [`OBJECT_VTABLE`], count 1), `size` bytes.
fn object(e: &mut Engine, size: u32) -> u32 {
    let object = e.mem.alloc(size.max(0x10));
    e.mem.set_u32(object, OBJECT_VTABLE);
    e.mem.set_u32(object.wrapping_add(4), 1);
    object
}

/// The element constructor stand-in: tag elements start with the five handles of the empty
/// string; other elements are left as they are.
fn element_constructor(e: &mut Engine) {
    e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
        if a[1] == 0x14 {
            for index in 0..a[2] {
                for word in 0..5 {
                    e.mem.set_u32(
                        a[0].wrapping_add(index.wrapping_mul(a[1]))
                            .wrapping_add(4 * word),
                        0x9000,
                    );
                }
            }
        }
        Ret::default()
    });
}

/// Allocates a test object of `size` bytes and stores it at `at`.
fn put_object(e: &mut Engine, at: u32, size: u32) {
    let object = object(e, size);
    e.mem.set_u32(at, object);
}

/// A sequence of `count` items, its item and tag arrays made and its vtable the test one.
fn sequence(e: &mut Engine, count: u32) -> u32 {
    let this = e.mem.alloc(0x74);
    e.mem.set_u32(this, OBJECT_VTABLE);
    let (items, tags) = if count != 0 {
        let item_block = e.mem.alloc(4 + count * 0x10);
        e.mem.set_u32(item_block, count);
        let tag_block = e.mem.alloc(4 + count * 0x14);
        e.mem.set_u32(tag_block, count);
        for index in 0..count {
            for word in 0..5 {
                e.mem
                    .set_u32(tag_block.wrapping_add(4 + index * 0x14 + 4 * word), 0x9000);
            }
        }
        (item_block.wrapping_add(4), tag_block.wrapping_add(4))
    } else {
        (0, 0)
    };
    e.mem.set_u32(this.wrapping_add(0xc), count);
    e.mem.set_u32(this.wrapping_add(0x14), items);
    e.mem.set_u32(this.wrapping_add(0x18), tags);
    this
}

/// Writes `text` (NUL terminated) at `address`.
fn put_text(e: &mut Engine, address: u32, text: &str) {
    for (offset, byte) in text.bytes().enumerate() {
        e.mem.set_u8(address.wrapping_add(offset as u32), byte);
    }
    e.mem.set_u8(address.wrapping_add(text.len() as u32), 0);
}

/// Writes `text` into a new heap block and answers its address.
fn string(e: &mut Engine, text: &str) -> u32 {
    let address = e.mem.alloc(text.len() as u32 + 1);
    put_text(e, address, text);
    address
}

fn set_float(e: &mut Engine, address: u32, value: f32) {
    e.mem.set_u32(address, value.to_bits());
}

/// A list of text keys: each key's time and its text pointer.
type KeyList = Vec<(f32, u32)>;

/// A text-key object at `+0x20`: the count at `+0xc` and the array at `+0x10` of 8-byte entries
/// (the time, then the text pointer).
fn text_keys(e: &mut Engine, keys: &[(f32, u32)]) -> u32 {
    let object = e.mem.alloc(0x14);
    let array = e.mem.alloc(8 * keys.len() as u32 + 8);
    e.mem.set_u32(object.wrapping_add(0xc), keys.len() as u32);
    e.mem.set_u32(object.wrapping_add(0x10), array);
    for (index, (time, text)) in keys.iter().enumerate() {
        let key = array.wrapping_add(8 * index as u32);
        set_float(e, key, *time);
        e.mem.set_u32(key.wrapping_add(4), *text);
    }
    object
}

/// The `NiStrnicmp` and `NiStricmp` stand-ins: a case-insensitive prefix and full comparison,
/// over the morph tag at `011a8244` (length `011a8248`).
fn string_compare_doubles(e: &mut Engine) {
    let morph = string(e, "morph:");
    e.mem.set_u32(MORPH_TAG_POINTER, morph);
    e.mem.set_u32(MORPH_TAG_LENGTH, 6);
    fn read(e: &Engine, address: u32) -> String {
        let mut text = String::new();
        let mut offset = 0;
        while e.mem.u8(address.wrapping_add(offset)) != 0 {
            text.push(char::from(e.mem.u8(address.wrapping_add(offset))).to_ascii_lowercase());
            offset += 1;
        }
        text
    }
    e.register(NI_STRNICMP, |e, a| {
        let text = read(e, a[0]);
        let prefix = read(e, a[1]);
        u32::from(!text.starts_with(&prefix[..a[2] as usize])).into_ret()
    });
    e.register(NI_STRICMP, |e, a| {
        u32::from(read(e, a[0]) != read(e, a[1])).into_ret()
    });
}

// ---- The tests ----

#[test]
fn controller_sequence_get_object_name_at() {
    // The index (an empty item, one with an interpolator); the destination (none, a buffer); the
    // tag's property type (none, set).
    Diff::new(entry!(
        0x00a3_07c0,
        controller_sequence::ni_controller_sequence_get_object_name_at(Ptr<_>, u32, u32)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        e.register(STRING_COPY_SECURE, |_, _| Ret::default());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let this = sequence(e, 2);
        let items = e.mem.u32(this.wrapping_add(0x14));
        let tags = e.mem.u32(this.wrapping_add(0x18));
        let name = string(e, "Bip01");
        let property = string(e, "NiAlpha");
        e.mem.set_u32(items.wrapping_add(0x10), 0x1234);
        e.mem.set_u32(tags, name);
        e.mem.set_u32(tags.wrapping_add(0x14), name);
        let property_type = if case.word(2) == 0 { 0 } else { property };
        e.mem
            .set_u32(tags.wrapping_add(0x14).wrapping_add(4), property_type);
        let destination = if case.word(1) == 0 {
            0
        } else {
            e.mem.alloc(64)
        };
        vec![this, case.word(0), destination]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_release_items() {
    // The state (inactive, active) and whether the first item has a controller.
    Diff::new(entry!(
        0x00a3_0880,
        controller_sequence::fn_00a30880(Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DEACTIVATE), |_, _| Ret::default());
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        let this = sequence(e, 2);
        let items = e.mem.u32(this.wrapping_add(0x14));
        if case.word(0) & 1 != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(items.wrapping_add(4), o);
        }
        e.mem.set_u32(items.wrapping_add(8), 0x4444);
        e.mem
            .set_u32(items.wrapping_add(0x10).wrapping_add(8), 0x5555);
        e.mem.set_u32(
            this.wrapping_add(0x44),
            [0u32, 2, 0, 2][case.word(0) as usize],
        );
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_get_viewer_string() {
    // The state, 0 to 7 (past the names prints a null pointer).
    Diff::new(entry!(
        0x00a3_1140,
        controller_sequence::ni_controller_sequence_get_viewer_string(u32, u32) -> u32
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, case| {
        exe_data(e);
        let name = string(e, "Walk");
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(SPRINTF, |_, _| Ret::default());
        vec![name, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_reset_item() {
    // Whether the item has an interpolator and a controller.
    Diff::new(entry!(
        0x00a3_1260,
        controller_sequence::fn_00a31260(Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        let item = e.mem.alloc(0x10);
        if case.word(0) != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(item, o);
            let o = object(e, 0x40);
            e.mem.set_u32(item.wrapping_add(4), o);
        }
        e.mem.set_u32(item.wrapping_add(8), 0x4444);
        e.mem.set_u8(item.wrapping_add(0xc), 3);
        e.mem.set_u8(item.wrapping_add(0xd), 1);
        vec![item]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_tag_construct() {
    // The five handles: distinct, one the empty string's, all the empty string's.
    Diff::new(entry!(
        0x00a3_12d0,
        controller_sequence::fn_00a312d0(Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        exe_data(e);
        silent_interlocked(e);
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        let tag = e.mem.alloc(0x14);
        let sets: [[u32; 5]; 3] = [
            [0x7100, 0x7101, 0x7102, 0x7103, 0x7104],
            [0x9000, 0x7101, 0x9000, 0x7103, 0x7104],
            [0x9000; 5],
        ];
        let handles = sets[case.word(0) as usize];
        let sources: Vec<u32> = handles
            .iter()
            .map(|handle| {
                let source = e.mem.alloc(4);
                e.mem.set_u32(source, *handle);
                source
            })
            .collect();
        vec![
            tag, sources[0], sources[1], sources[2], sources[3], sources[4],
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_tag_assign() {
    // The handles assigned: distinct, with empty strings.
    Diff::new(entry!(
        0x00a3_1400,
        controller_sequence::fn_00a31400(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        silent_interlocked(e);
        let this = e.mem.alloc(0x14);
        let other = e.mem.alloc(0x14);
        for word in 0..5u32 {
            e.mem.set_u32(this.wrapping_add(4 * word), 0x6100 + word);
            let handle = if case.word(0) == 0 {
                0x7100 + word
            } else if word % 2 == 0 {
                0x9000
            } else {
                0x7100 + word
            };
            e.mem.set_u32(other.wrapping_add(4 * word), handle);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_item_array_destructor() {
    // The flags: bit 1 (the whole array), bit 0 (free).
    Diff::new(entry!(
        0x00a3_1500,
        controller_sequence::fn_00a31500(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(INTERP_ITEM_DESTRUCT, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let block = e.mem.alloc(4 + 2 * 0x10);
        e.mem.set_u32(block, 2);
        let elements = block.wrapping_add(4);
        for index in 0..2u32 {
            let item = elements.wrapping_add(index * 0x10);
            let o = object(e, 0x40);
            e.mem.set_u32(item, o);
            let o = object(e, 0x40);
            e.mem.set_u32(item.wrapping_add(4), o);
        }
        vec![elements, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_tag_array_destructor() {
    // The flags: bit 1 (the whole array), bit 0 (free).
    Diff::new(entry!(
        0x00a3_15b0,
        controller_sequence::fn_00a315b0(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        e.register(ID_TAG_DESTRUCT, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let block = e.mem.alloc(4 + 2 * 0x14);
        e.mem.set_u32(block, 2);
        let elements = block.wrapping_add(4);
        for index in 0..2u32 {
            let tag = elements.wrapping_add(index * 0x14);
            for word in 0..5u32 {
                let handle = if index == 1 && word == 3 {
                    0x9000
                } else {
                    0x7100 + 4 * index + word
                };
                e.mem.set_u32(tag.wrapping_add(4 * word), handle);
            }
        }
        vec![elements, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_pointer_array_destructor() {
    // The flags: bit 1 (the whole array), bit 0 (free).
    Diff::new(entry!(
        0x00a3_1740,
        controller_sequence::fn_00a31740(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let block = e.mem.alloc(4 + 2 * 4);
        e.mem.set_u32(block, 2);
        let elements = block.wrapping_add(4);
        let o = object(e, 0x40);
        e.mem.set_u32(elements, o);
        e.mem.set_u32(elements.wrapping_add(4), 0);
        vec![elements, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_take_interpolator_out() {
    // The item's interpolator (none, one); the destination's old object (none, one).
    Diff::new(entry!(
        0x00a3_17e0,
        controller_sequence::fn_00a317e0(Ptr<_>, u32, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1260])
    .goes_by_address(&[0x00a3_1260])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        let this = sequence(e, 2);
        let items = e.mem.u32(this.wrapping_add(0x14));
        if case.word(0) != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(items.wrapping_add(0x10), o);
        }
        let destination = e.mem.alloc(4);
        if case.word(1) != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(destination, o);
        }
        vec![this, 1, destination]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_assign_item() {
    // The two items' objects (none or one each).
    Diff::new(entry!(
        0x00a3_1880,
        controller_sequence::fn_00a31880(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        let other = e.mem.alloc(0x10);
        for (index, item) in [(0u32, this), (1, other)] {
            if (case.word(index as usize) != 0 && index == 0) || (case.word(1) != 0 && index == 1) {
                let o = object(e, 0x40);
                e.mem.set_u32(item, o);
                let o = object(e, 0x40);
                e.mem.set_u32(item.wrapping_add(4), o);
            }
            e.mem.set_u32(item.wrapping_add(8), 0x4000 + index);
            e.mem.set_u8(item.wrapping_add(0xc), 1 + index as u8);
            e.mem.set_u8(item.wrapping_add(0xd), 5 + index as u8);
        }
        vec![this, other]
    })
    .run()
    .assert_same();
}

/// Counting stand-ins that do not touch memory (for handle tests, whose handles are not
/// addresses in the test heap): the increment answers 2 and the decrement 1.
fn silent_interlocked(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |_, _| 2u32.into_ret());
    e.register(INTERLOCKED_DECREMENT, |_, _| 1u32.into_ret());
}

#[test]
fn controller_sequence_create_object() {
    // Whether the allocation succeeds.
    Diff::new(entry!(
        0x00a3_26c0,
        controller_sequence::fn_00a326c0() -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        if case.word(0) == 0 {
            e.register(OPERATOR_NEW, |_, _| 0u32.into_ret());
        } else {
            e.register(OPERATOR_NEW, |e, _| e.mem.alloc(0x74).into_ret());
        }
        e.register(0x00a3_16a0, |_, a| a[0].into_ret());
        vec![]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_set_at() {
    // The index (below the size, at it, past it); the element (none, one); the element already
    // there (none, one).
    Diff::new(entry!(
        0x00a3_2940,
        controller_sequence::fn_00a32940(Ptr<_>, u32, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        exe_data(e);
        silent_interlocked(e);
        e.register(ATEXIT, |_, _| Ret::default());
        let base = e.mem.alloc(16);
        if case.word(2) != 0 {
            e.mem.set_u32(base, 0x0a0a_0001);
        }
        let array = e.mem.alloc(16);
        e.mem.set_u32(array.wrapping_add(4), base);
        e.mem.set_u16(array.wrapping_add(8), 2);
        e.mem.set_u16(array.wrapping_add(0xa), 2);
        e.mem.set_u16(
            array.wrapping_add(0xc),
            if case.word(2) != 0 { 1 } else { 0 },
        );
        e.mem.set_u16(array.wrapping_add(0xe), 1);
        let element = e.mem.alloc(4);
        if case.word(1) != 0 {
            e.mem.set_u32(element, 0x0a0a_0001);
        }
        vec![array, [0u32, 1, 2, 3][case.word(0) as usize], element]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_construct() {
    // The size (none, one, two); the name (the empty string, another); the growth.
    Diff::new(entry!(
        0x00a3_2a10,
        controller_sequence::fn_00a32a10(Ptr<_>, Ptr<_>, u32, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 4]),
    ])
    .setup(|e, case| {
        exe_data(e);
        silent_interlocked(e);
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        element_constructor(e);
        let this = e.mem.alloc(0x74);
        let name = e.mem.alloc(4);
        e.mem
            .set_u32(name, if case.word(1) == 0 { 0x9000 } else { 0x7100 });
        vec![
            this,
            name,
            [0u32, 1, 2][case.word(0) as usize],
            case.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_take_out_and_release() {
    // The item's interpolator (none, one).
    Diff::new(entry!(
        0x00a3_2b80,
        controller_sequence::fn_00a32b80(Ptr<_>, u32)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_17e0, 0x00a3_1260])
    .goes_by_address(&[0x00a3_17e0])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        let this = sequence(e, 2);
        let items = e.mem.u32(this.wrapping_add(0x14));
        if case.word(0) != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(items.wrapping_add(0x10), o);
        }
        vec![this, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_add_interpolator() {
    // Whether the second item is free; the growth (none, two).
    Diff::new(entry!(
        0x00a3_2bc0,
        controller_sequence::fn_00a32bc0(Ptr<_>, Ptr<_>, Ptr<_>, u8) -> u32
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[
        0x00a3_1400,
        0x00a3_2330,
        0x00a3_1880,
        0x00a3_1500,
        0x00a3_15b0,
    ])
    .goes_by_address(&[0x00a3_1400, 0x00a3_2330])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        element_constructor(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let this = sequence(e, 2);
        let items = e.mem.u32(this.wrapping_add(0x14));
        // The first item is used; the second is free only in the first variant.
        let used = object(e, 0x40);
        e.mem.set_u32(items, used);
        if case.word(0) != 0 {
            let second = object(e, 0x40);
            e.mem.set_u32(items.wrapping_add(0x10), second);
        }
        e.mem.set_u32(this.wrapping_add(0x10), case.word(1));
        let interpolator = object(e, 0x40);
        let tag = e.mem.alloc(0x14);
        for word in 0..5u32 {
            e.mem.set_u32(tag.wrapping_add(4 * word), 0x9000);
        }
        vec![this, interpolator, tag, 3]
    })
    .run()
    .assert_same();
}

/// One read through a binary stream: writes `size` bytes of a marker at `data`, sets the sizes
/// word and answers the size read.
fn read_double(e: &mut Engine, a: &[u32]) -> Ret {
    let size = a[2];
    for offset in 0..size {
        e.mem.set_u8(a[1].wrapping_add(offset), 0);
    }
    // Counts read as one; the words that are dropped do not matter.
    if size == 4 {
        e.mem.set_u32(a[1], 1);
    }
    e.mem.set_u32(a[3], size);
    size.into_ret()
}

/// One write through a binary stream: the sizes word set and the size written answered.
fn write_double(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.set_u32(a[3], a[2]);
    a[2].into_ret()
}

/// A stream object of the words this module reads: the header's version, the NIF version, the
/// input and output streams and the top objects. Its vtable's slot 0x30 is `target(0x30)`.
fn stream(e: &mut Engine, version: u32, bs_version: u32, read: u32, write: u32) -> u32 {
    let stream = e.mem.alloc(0x5c4);
    let mut slots = [0u32; 13];
    slots[0x30 / 4] = target(0x30);
    e.put_vtable(STREAM_VTABLE, &slots);
    e.mem.set_u32(stream, STREAM_VTABLE);
    e.mem.set_u32(stream.wrapping_add(4), bs_version);
    e.mem.set_u32(stream.wrapping_add(0xd8), version);
    if read != 0 {
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input.wrapping_add(8), read);
        e.mem.set_u32(stream.wrapping_add(0x24c), input);
    }
    if write != 0 {
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output.wrapping_add(0xc), write);
        e.mem.set_u32(stream.wrapping_add(0x250), output);
    }
    stream
}

#[test]
fn controller_sequence_item_load_binary() {
    // The NIF version (old, new); the BS stream version (none, one); the link ids' objects
    // (none, one).
    Diff::new(entry!(
        0x00a3_3950,
        controller_sequence::fn_00a33950(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        let read = target(0x77);
        e.register(read, read_double);
        e.register(0x00a6_4620, |e, _| {
            if e.mem.u32(0x0380_0000) == 0 {
                0u32.into_ret()
            } else {
                0x0380_0004u32.into_ret()
            }
        });
        e.map(0x0380_0000, 0x1000);
        e.mem.set_u32(0x0380_0000, case.word(2));
        let stream = stream(
            e,
            if case.word(0) == 0 {
                0x0a01_0000
            } else {
                0x0a01_0070
            },
            case.word(1),
            read,
            0,
        );
        let item = e.mem.alloc(0x10);
        vec![item, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_id_tag_load_binary() {
    // The NIF version (a C string, the middle format, a fixed string).
    Diff::new(entry!(
        0x00a3_3a50,
        controller_sequence::ni_controller_sequence_id_tag_load_binary(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        exe_data(e);
        let read = target(0x77);
        e.register(read, read_double);
        e.register(0x00a6_4ea0, |_, _| Ret::default());
        e.register(0x00a6_4df0, |_, _| Ret::default());
        e.register(0x00a6_4620, |_, _| 0x0444u32.into_ret());
        let version = [0x0a01_0000u32, 0x0a01_0080, 0x1401_0001][case.word(0) as usize];
        let stream = stream(e, version, 0, read, 0);
        let tag = e.mem.alloc(0x14);
        let interpolator = e.mem.alloc(4);
        vec![tag, stream, interpolator]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_save_binary() {
    // The item count (none, one); the note count (none, one).
    Diff::new(entry!(
        0x00a3_3bf0,
        controller_sequence::ni_controller_sequence_save_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        let write = target(0x78);
        e.register(write, write_double);
        e.register(target(SLOT_SAVE_LINK_ID), |_, _| Ret::default());
        e.register(0x00a8_9af0, |_, _| Ret::default());
        e.register(0x00a6_41f0, |_, _| Ret::default());
        let stream = stream(e, 0x0a01_0070, 0, 0, write);
        let this = sequence(e, case.word(0));
        if case.word(1) != 0 {
            let notes = e.mem.alloc(4);
            e.mem.set_u32(notes, 0x1234);
            e.mem.set_u32(this.wrapping_add(0x6c), notes);
            e.mem.set_u16(this.wrapping_add(0x70), 1);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_interp_controller_array_destructor() {
    // Bit 0 of the flags: free the array.
    Diff::new(entry!(
        0x00a3_4450,
        controller_sequence::fn_00a34450(Ptr<_>, u32) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        e.register(0x00a4_7600, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        let elements = e.mem.alloc(8);
        e.mem.set_u32(this.wrapping_add(4), elements);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_set_controller() {
    // The class chain (has `NiInterpController` first, after a parent, not at all); the text
    // (none, one).
    Diff::new(entry!(
        0x00a3_4480,
        controller_sequence::fn_00a34480(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_3130])
    .goes_by_address(&[0x00a3_3130])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        e.register(target(SLOT_GET_RTTI), |e, a| {
            e.mem.u32(a[0].wrapping_add(0x24)).into_ret()
        });
        e.register(target(SLOT_GET_INTERPOLATOR_COUNT), |_, _| 0u32.into_ret());
        let this = sequence(e, 1);
        e.mem.set_u32(this.wrapping_add(0x24), 1);
        e.mem.set_u32(this.wrapping_add(0x28), 0x3f00_0000);
        let controller = object(e, 0x40);
        e.mem.set_u16(controller.wrapping_add(8), 0xffff);
        e.mem.set_u32(controller.wrapping_add(0xc), 0x1111_1111);
        // The RTTI chain: `NiInterpController` at once, after one parent, or never.
        let interp = e.mem.alloc(8);
        e.mem.set_u32(interp, 0x0109_0000);
        let parent = e.mem.alloc(8);
        e.mem.set_u32(parent, 0x0109_0001);
        e.mem.set_u32(parent.wrapping_add(4), 0);
        e.mem.set_u32(interp.wrapping_add(4), parent);
        let chain = match case.word(0) {
            0 => 0x011f_36b4,
            1 => interp,
            _ => parent,
        };
        e.mem.set_u32(controller.wrapping_add(0x24), chain);
        let text = if case.word(1) == 0 {
            0
        } else {
            string(e, "Bip01")
        };
        vec![this, text, controller]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_morph_keys_correspond() {
    // The scenario: no keys, one sequence without keys, matching morph keys, a morph key of one
    // missing from the other (each way), no morph keys.
    Diff::new(entry!(
        0x00a3_0ab0,
        controller_sequence::fn_00a30ab0(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        exe_data(e);
        string_compare_doubles(e);
        let open = string(e, "morph:open");
        let close = string(e, "morph:close");
        let note = string(e, "sound");
        let wide = string(e, "morph:wide");
        let this = sequence(e, 1);
        let other = sequence(e, 1);
        let (ours, theirs): (Option<KeyList>, Option<KeyList>) = match case.word(0) {
            0 => (None, None),
            1 => (Some(vec![(0.0, open)]), None),
            2 => (
                Some(vec![(0.0, open), (1.0, note), (2.0, close)]),
                Some(vec![(0.0, open), (2.0, close), (3.0, note)]),
            ),
            3 => (
                Some(vec![(0.0, open), (2.0, close)]),
                Some(vec![(0.0, open), (2.0, close), (4.0, wide)]),
            ),
            4 => (
                Some(vec![(0.0, open), (2.0, close), (4.0, wide)]),
                Some(vec![(0.0, open), (2.0, note)]),
            ),
            _ => (Some(vec![(0.0, note)]), Some(vec![(0.0, note)])),
        };
        if let Some(keys) = ours {
            let object = text_keys(e, &keys);
            e.mem.set_u32(this.wrapping_add(0x20), object);
        }
        if let Some(keys) = theirs {
            let object = text_keys(e, &keys);
            e.mem.set_u32(other.wrapping_add(0x20), object);
        }
        vec![this, other]
    })
    .goes_by_address(&[0x00aa_1370])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_items_equal() {
    // The scenario: both null; one null; both set and equal; the interpolators differ; the
    // controllers differ; the priorities differ; the second IsEqual answers false.
    Diff::new(entry!(
        0x00a3_0cc0,
        controller_sequence::fn_00a30cc0(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        let equal = case.word(0) != 6;
        e.register_double(target(SLOT_IS_EQUAL), move |_, _| {
            u32::from(equal).into_ret()
        });
        let first = e.mem.alloc(0x10);
        let second = e.mem.alloc(0x10);
        let interpolator = object(e, 0x40);
        let controller = object(e, 0x40);
        match case.word(0) {
            0 => {}
            1 => e.mem.set_u32(first, interpolator),
            2..=4 => {
                e.mem.set_u32(first, interpolator);
                let other_interpolator = if case.word(0) == 4 {
                    object(e, 0x40)
                } else {
                    interpolator
                };
                e.mem.set_u32(second, other_interpolator);
            }
            5 => {
                e.mem.set_u32(first, interpolator);
                e.mem.set_u32(second, interpolator);
                e.mem.set_u32(first.wrapping_add(4), controller);
                e.mem.set_u32(second.wrapping_add(4), controller);
                e.mem.set_u8(first.wrapping_add(0xd), 4);
                e.mem.set_u8(second.wrapping_add(0xd), 5);
            }
            _ => {
                e.mem.set_u32(first, interpolator);
                e.mem.set_u32(second, interpolator);
                e.mem.set_u32(first.wrapping_add(4), controller);
                e.mem.set_u32(second.wrapping_add(4), controller);
                e.mem.set_u8(first.wrapping_add(0xd), 4);
                e.mem.set_u8(second.wrapping_add(0xd), 4);
            }
        }
        vec![first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_is_equal() {
    // The difference: none; the name text; the item count; the growth; an item; a tag word; the
    // weight; the text keys; the cycle type; the frequency; the owner; the accum root name.
    Diff::new(entry!(
        0x00a3_0fb0,
        controller_sequence::ni_controller_sequence_is_equal(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_0cc0])
    .goes_by_address(&[0x00a3_0cc0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        e.register(target(SLOT_IS_EQUAL), |_, _| 1u32.into_ret());
        e.register(0x00a5_d470, |_, _| 1u32.into_ret());
        string_compare_doubles(e);
        let this = sequence(e, 1);
        let other = sequence(e, 1);
        let name = string(e, "Walk");
        for sequence in [this, other] {
            e.mem.set_u32(sequence.wrapping_add(8), name);
            e.mem.set_u32(sequence.wrapping_add(0x10), 4);
            e.mem.set_u32(sequence.wrapping_add(0x5c), 0x6100);
            set_float(e, sequence.wrapping_add(0x1c), 1.0);
            set_float(e, sequence.wrapping_add(0x28), 2.0);
            set_float(e, sequence.wrapping_add(0x2c), 3.0);
            set_float(e, sequence.wrapping_add(0x30), 4.0);
            let tags = e.mem.u32(sequence.wrapping_add(0x18));
            for word in 0..5u32 {
                e.mem.set_u32(tags.wrapping_add(4 * word), 0x6200 + word);
            }
        }
        match case.word(0) {
            1 => {
                let other_name = string(e, "run");
                e.mem.set_u32(other.wrapping_add(8), other_name);
            }
            2 => e.mem.set_u32(other.wrapping_add(0xc), 2),
            3 => e.mem.set_u32(other.wrapping_add(0x10), 9),
            4 => {
                let items = e.mem.u32(other.wrapping_add(0x14));
                e.mem.set_u8(items.wrapping_add(0xd), 1);
            }
            5 => {
                let tags = e.mem.u32(other.wrapping_add(0x18));
                e.mem.set_u32(tags.wrapping_add(8), 1);
            }
            6 => set_float(e, other.wrapping_add(0x1c), f32::NAN),
            7 => {
                let keys = object(e, 0x40);
                e.mem.set_u32(other.wrapping_add(0x20), keys);
            }
            8 => e.mem.set_u32(other.wrapping_add(0x24), 1),
            9 => set_float(e, other.wrapping_add(0x28), 5.0),
            10 => {
                let owner = object(e, 0x80);
                e.mem.set_u32(other.wrapping_add(0x40), owner);
            }
            11 => e.mem.set_u32(other.wrapping_add(0x5c), 0x6101),
            _ => {}
        }
        vec![this, other]
    })
    .goes_by_address(&[0x00aa_1360])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_tag_from_palette() {
    // The palette offsets: none set, some set, all set.
    Diff::new(entry!(
        0x00a3_0d40,
        controller_sequence::fn_00a30d40(Ptr<_>, Ptr<_>, u32)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        exe_data(e);
        silent_interlocked(e);
        e.register(0x00a5_b690, |_, a| (a[0].wrapping_add(0x10000)).into_ret());
        let tag = e.mem.alloc(0x14);
        let offsets: [u32; 5] = match case.word(0) {
            0 => [0xffff_ffff; 5],
            1 => [4, 0xffff_ffff, 10, 0xffff_ffff, 0],
            _ => [4, 5, 10, 0, 1],
        };
        for (word, offset) in offsets.into_iter().enumerate() {
            e.mem.set_u32(tag.wrapping_add(4 * word as u32), offset);
        }
        let table = e.mem.alloc(0x20);
        for (offset, byte) in b"abcdefghijklmnopqrstuvwxyz".iter().enumerate() {
            e.mem.set_u8(table.wrapping_add(offset as u32), *byte);
        }
        e.mem.set_u8(table.wrapping_add(0x1f), 0);
        let palette = e.mem.alloc(16);
        e.mem.set_u32(palette.wrapping_add(8), table);
        vec![tag, palette, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_register_streamables() {
    // The base class's answer (false, true); the item count (none, two); the notes (none, two).
    Diff::new(entry!(
        0x00a3_0ea0,
        controller_sequence::ni_controller_sequence_register_streamables(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        let base_ok = case.word(0) != 0;
        e.register_double(0x00a5_d2f0, move |_, _| u32::from(base_ok).into_ret());
        e.register(target(SLOT_REGISTER_STREAMABLES), |_, _| Ret::default());
        e.register(target(0x20), |_, _| Ret::default());
        let this = sequence(e, case.word(1));
        let stream = object(e, 0x40);
        let items = e.mem.u32(this.wrapping_add(0x14));
        for index in 0..case.word(1) {
            let item = items.wrapping_add(index * 0x10);
            put_object(e, item, 0x40);
            put_object(e, item.wrapping_add(4), 0x40);
        }
        if case.word(1) != 0 {
            put_object(e, this.wrapping_add(0x20), 0x40);
        }
        if case.word(2) != 0 {
            let notes = e.mem.alloc(8);
            put_object(e, notes, 0x40);
            put_object(e, notes.wrapping_add(4), 0x40);
            e.mem.set_u32(this.wrapping_add(0x6c), notes);
            e.mem.set_u16(this.wrapping_add(0x70), 2);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_copy_members() {
    // The owner (none, one); the item's interpolator (none, one); the notes (none, two).
    Diff::new(entry!(
        0x00a3_3570,
        controller_sequence::fn_00a33570(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1400])
    .goes_by_address(&[0x00a3_1400])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 2])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(target(SLOT_CREATE_CLONE), |e, _| {
            e.mem.alloc(0x40).into_ret()
        });
        e.register(0x00a5_d450, |_, _| Ret::default());
        e.register(0x00a5_d3f0, |e, _| e.mem.alloc(0x40).into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        element_constructor(e);
        let this = sequence(e, 1);
        let dest = e.mem.alloc(0x74);
        for (base, handle) in [(this, 0x9000u32), (dest, 0x9000)] {
            e.mem.set_u32(base.wrapping_add(8), handle);
            e.mem.set_u32(base.wrapping_add(0x5c), handle);
        }
        if case.word(0) != 0 {
            put_object(e, this.wrapping_add(0x40), 0x80);
        }
        let items = e.mem.u32(this.wrapping_add(0x14));
        if case.word(1) != 0 {
            put_object(e, items, 0x40);
            put_object(e, items.wrapping_add(4), 0x40);
        }
        if case.word(2) != 0 {
            let notes = e.mem.alloc(8);
            put_object(e, notes, 0x40);
            e.mem.set_u32(notes.wrapping_add(4), 0);
            e.mem.set_u32(this.wrapping_add(0x6c), notes);
            e.mem.set_u16(this.wrapping_add(0x70), 2);
        }
        e.mem.set_u32(this.wrapping_add(0x24), 3);
        set_float(e, this.wrapping_add(0x1c), 0.75);
        set_float(e, this.wrapping_add(0x28), 2.5);
        set_float(e, this.wrapping_add(0x2c), 1.5);
        set_float(e, this.wrapping_add(0x30), 4.5);
        vec![this, dest, 0x1111]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_copy_over() {
    // The destination's item count (none, one).
    Diff::new(entry!(
        0x00a3_43c0,
        controller_sequence::fn_00a343c0(Ptr<_>, Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[
        0x00a3_17e0,
        0x00a3_1260,
        0x00a3_1500,
        0x00a3_15b0,
        0x00a3_3570,
        0x00a3_1400,
    ])
    .goes_by_address(&[0x00a3_17e0, 0x00a3_1500, 0x00a3_15b0, 0x00a3_3570])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(target(SLOT_CREATE_CLONE), |e, _| {
            e.mem.alloc(0x40).into_ret()
        });
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        element_constructor(e);
        e.register(0x00a5_d450, |_, _| Ret::default());
        e.register(0x00a5_d3f0, |e, _| e.mem.alloc(0x40).into_ret());
        let this = sequence(e, 1);
        let dest = sequence(e, case.word(0));
        for base in [this, dest] {
            e.mem.set_u32(base.wrapping_add(8), 0x9000);
            e.mem.set_u32(base.wrapping_add(0x5c), 0x9000);
        }
        if case.word(0) != 0 {
            let items = e.mem.u32(dest.wrapping_add(0x14));
            put_object(e, items, 0x40);
        }
        vec![this, dest, 0x1111]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_create_clone() {
    // Whether the allocation succeeds.
    Diff::new(entry!(
        0x00a3_44f0,
        controller_sequence::ni_controller_sequence_create_clone(Ptr<_>, Ptr<_>) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_3570, 0x00a3_1400])
    .goes_by_address(&[0x00a3_3570])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        element_constructor(e);
        e.register(0x00a5_d450, |_, _| Ret::default());
        e.register(0x00a3_16a0, |_, a| a[0].into_ret());
        e.map(0, 0x1000);
        if case.word(0) == 0 {
            e.register(OPERATOR_NEW, |_, _| 0u32.into_ret());
        } else {
            e.register(OPERATOR_NEW, |e, _| e.mem.alloc(0x74).into_ret());
        }
        let this = sequence(e, 0);
        vec![this, 0x1111]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_destructor() {
    // The arrays (none, set); the notes (none, two); the palette and text keys (none, set).
    Diff::new(entry!(
        0x00a3_5640,
        controller_sequence::ni_controller_sequence_destructor(Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1500, 0x00a3_15b0, 0x00a3_1740])
    .goes_by_address(&[0x00a3_1500, 0x00a3_15b0, 0x00a3_1740])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        let this = sequence(e, case.word(0));
        e.mem.set_u32(this.wrapping_add(8), 0x9000);
        e.mem.set_u32(this.wrapping_add(0x5c), 0x9000);
        if case.word(0) != 0 {
            let items = e.mem.u32(this.wrapping_add(0x14));
            put_object(e, items, 0x40);
        }
        if case.word(1) != 0 {
            let notes = e.mem.alloc(8);
            put_object(e, notes, 0x40);
            put_object(e, notes.wrapping_add(4), 0x40);
            e.mem.set_u32(this.wrapping_add(0x6c), notes);
            e.mem.set_u16(this.wrapping_add(0x70), 2);
        }
        if case.word(2) != 0 {
            put_object(e, this.wrapping_add(0x64), 0x40);
            put_object(e, this.wrapping_add(0x20), 0x40);
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_scalar_deleting_destructor() {
    // Bit 0 of the flags: delete.
    Diff::new(entry!(
        0x00a3_5820,
        controller_sequence::ni_controller_sequence_scalar_deleting_destructor(
            Ptr<_>,
            u32,
        ) -> Ptr<_>
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1500, 0x00a3_15b0, 0x00a3_1740])
    .goes_by_address(&[0x00a3_5640])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(0x00a5_d3d0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = sequence(e, 0);
        e.mem.set_u32(this.wrapping_add(8), 0x9000);
        e.mem.set_u32(this.wrapping_add(0x5c), 0x9000);
        vec![this, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_grow_arrays() {
    // The growth (none, one, two); the old size (none, one).
    Diff::new(entry!(
        0x00a3_2330,
        controller_sequence::fn_00a32330(Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1880, 0x00a3_1400, 0x00a3_1500, 0x00a3_15b0])
    .goes_by_address(&[0x00a3_1880, 0x00a3_1400, 0x00a3_1500, 0x00a3_15b0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
            // A tag's five handles start as the empty string's.
            if a[1] == 0x14 {
                for index in 0..a[2] {
                    for word in 0..5 {
                        e.mem.set_u32(
                            a[0].wrapping_add(index.wrapping_mul(a[1]))
                                .wrapping_add(4 * word),
                            0x9000,
                        );
                    }
                }
            }
            Ret::default()
        });
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let this = sequence(e, case.word(1));
        e.mem.set_u32(this.wrapping_add(0x10), case.word(0));
        if case.word(1) != 0 {
            let items = e.mem.u32(this.wrapping_add(0x14));
            put_object(e, items, 0x40);
            put_object(e, items.wrapping_add(4), 0x40);
            let tags = e.mem.u32(this.wrapping_add(0x18));
            for word in 0..5u32 {
                e.mem.set_u32(tags.wrapping_add(4 * word), 0x9000);
            }
        }
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_process_clone() {
    // The owner (none, one); the state (none, another); the item's interpolator (none, one);
    // the clone map (miss, hit).
    Diff::new(entry!(
        0x00a3_2470,
        controller_sequence::ni_controller_sequence_process_clone(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
    ])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(target(SLOT_PROCESS_CLONE), |_, _| Ret::default());
        e.register(0x00a5_d430, |_, _| Ret::default());
        e.register(0x00a5_f860, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register(0x00c6_63d0, |e, a| {
            let value = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], value);
            Ret::default()
        });
        let process = e.mem.alloc(0x10);
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(process, map);
        let clone = e.mem.alloc(0x74);
        let clone_items = e.mem.alloc(0x10);
        e.mem.set_u32(clone.wrapping_add(0x14), clone_items);
        e.mem.set_u32(map.wrapping_add(0x10), clone);
        e.map(0x0390_0000, 0x1000);
        e.mem.set_u32(0x0390_0000, 0);
        e.mem.set_u32(0x0390_0004, case.word(3));
        e.mem.set_u32(0x0390_0008, clone);
        e.register(0x00a5_3c30, |e, a| {
            let calls = e.mem.u32(0x0390_0000);
            e.mem.set_u32(0x0390_0000, calls + 1);
            if calls == 0 || e.mem.u32(0x0390_0004) != 0 {
                let value = e.mem.u32(0x0390_0008);
                e.mem.set_u32(a[2], value);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = sequence(e, 1);
        if case.word(0) != 0 {
            let o = object(e, 0x80);
            e.mem.set_u32(this.wrapping_add(0x40), o);
        }
        e.mem.set_u32(this.wrapping_add(0x44), case.word(1));
        if case.word(2) != 0 {
            let items = e.mem.u32(this.wrapping_add(0x14));
            put_object(e, items, 0x40);
            put_object(e, items.wrapping_add(4), 0x40);
        }
        vec![this, process]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_link_object() {
    // The NIF version (old, new); the BS stream version (none, between, past); the notes (none,
    // two).
    Diff::new(entry!(
        0x00a3_26e0,
        controller_sequence::ni_controller_sequence_link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 2]),
    ])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(0x00a8_9af0, |_, _| Ret::default());
        e.register(0x00a6_3430, |_, _| 0u32.into_ret());
        let bs = [0u32, 0x16, 0x1e][case.word(1) as usize];
        let stream = stream(
            e,
            if case.word(0) == 0 {
                0x0a01_0000
            } else {
                0x0a01_0070
            },
            bs,
            0,
            0,
        );
        let this = sequence(e, 2);
        if case.word(2) != 0 {
            let notes = e.mem.alloc(8);
            e.mem.set_u32(this.wrapping_add(0x6c), notes);
            e.mem.set_u16(this.wrapping_add(0x70), 2);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_top_object() {
    // The index (in, past the end); the top object (none, one); the output's old object (none,
    // one).
    Diff::new(entry!(
        0x00a3_5700,
        controller_sequence::fn_00a35700(Ptr<_>, u32, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(0x0065_3290, |_, a| a[0].into_ret());
        e.register(0x0066_b0d0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let stream = stream(e, 0x0500_0000, 0, 0, 0);
        let objects = e.mem.alloc(8);
        e.mem.set_u32(stream.wrapping_add(0x220), objects);
        e.mem.set_u32(stream.wrapping_add(0x228), 2);
        if case.word(1) != 0 {
            let o = object(e, 0x74);
            e.mem.set_u32(objects, o);
        }
        let out = e.mem.alloc(4);
        if case.word(2) != 0 {
            let o = object(e, 0x40);
            e.mem.set_u32(out, o);
        }
        vec![stream, case.word(0), out]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_morph_frame() {
    // The scenario: the time between the keys, below them, above them; one key; this
    // sequence's keys not matching; only the second matching.
    Diff::new(entry!(
        0x00a3_2010,
        controller_sequence::ni_controller_sequence_find_corresponding_morph_frame(
            Ptr<_>,
            Ptr<_>,
            f32,
        ) -> f32
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        exe_data(e);
        string_compare_doubles(e);
        e.register(0x00ec_913a, |_, a| {
            let dividend = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
            let divisor = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
            Ret {
                st0: dividend % divisor,
                ..Ret::default()
            }
        });
        let open = string(e, "morph:open");
        let close = string(e, "morph:close");
        let (other_keys, this_keys, time): (KeyList, KeyList, f32) = match case.word(0) {
            0 => (
                vec![(0.0, open), (2.0, close)],
                vec![(0.0, open), (2.0, close)],
                1.0,
            ),
            1 => (
                vec![(0.0, open), (2.0, close)],
                vec![(0.0, open), (2.0, close)],
                -1.0,
            ),
            2 => (
                vec![(0.0, open), (2.0, close)],
                vec![(0.0, open), (2.0, close)],
                5.0,
            ),
            3 => (vec![(1.0, open)], vec![(1.0, open)], 2.0),
            4 => (vec![(0.0, open), (2.0, close)], vec![(2.0, close)], 1.0),
            _ => (vec![(0.0, open), (2.0, close)], vec![(0.0, close)], 1.0),
        };
        let this = sequence(e, 1);
        let other = sequence(e, 1);
        for sequence in [this, other] {
            e.mem.set_u32(sequence.wrapping_add(0x24), 1);
            e.mem.set_u32(sequence.wrapping_add(0x28), 1.0f32.to_bits());
            e.mem.set_u32(sequence.wrapping_add(0x2c), 0);
            e.mem.set_u32(sequence.wrapping_add(0x30), 4.0f32.to_bits());
            e.mem
                .set_u32(sequence.wrapping_add(0x34), f32::MIN.to_bits());
            e.mem.set_u32(sequence.wrapping_add(0x38), 0);
        }
        let keys = text_keys(e, &other_keys);
        e.mem.set_u32(other.wrapping_add(0x20), keys);
        let keys = text_keys(e, &this_keys);
        e.mem.set_u32(this.wrapping_add(0x20), keys);
        vec![this, other, time.to_bits()]
    })
    .goes_by_address(&[0x00aa_1360, 0x00aa_1370])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_cross_fade() {
    // The duration (zero, positive, NaN); which sequence is active (neither, the other, this).
    Diff::new(entry!(
        0x00a3_50d0,
        controller_sequence::fn_00a350d0(Ptr<_>, Ptr<_>, f32, f32, u32, f32, f32, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::F32, Input::Of(&[1, 2])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        e.register(target(SLOT_DEACTIVATE), |_, _| Ret::default());
        let this = sequence(e, 1);
        let other = sequence(e, 1);
        match case.word(1) {
            1 => e.mem.set_u32(other.wrapping_add(0x44), 1),
            2 => e.mem.set_u32(this.wrapping_add(0x44), 1),
            _ => {}
        }
        let duration = case.f32(0);
        vec![
            this,
            other,
            duration.to_bits(),
            2.0f32.to_bits(),
            0,
            0.5f32.to_bits(),
            0.25f32.to_bits(),
            0,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_morph() {
    // The deactivate vcall stops alike: the function calls the overridable `00a34f20` plainly in
    // the translation right after it, which this batch does not change.
    Diff::new(entry!(
        0x00a3_51d0,
        controller_sequence::fn_00a351d0(Ptr<_>, Ptr<_>, f32, u32, f32, f32) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _case| {
        exe_data(e);
        object_vtable(e);
        // The deactivate stand-in stops both runs alike: the function calls the overridable
        // `00a34f20` plainly right after it, which this batch does not change.
        e.register(target(SLOT_DEACTIVATE), |e, _| {
            e.mem.u32(0xdead_0000);
            Ret::default()
        });
        let this = sequence(e, 1);
        let other = sequence(e, 1);
        vec![
            this,
            other,
            1.0f32.to_bits(),
            0,
            0.5f32.to_bits(),
            0.25f32.to_bits(),
        ]
    })
    .expect_stops(|_| true)
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_make_controllers() {
    // No tag needs a controller; an existing transform controller links an item.
    Diff::new(entry!(
        0x00a3_1910,
        controller_sequence::fn_00a31910(Ptr<_>, Ptr<_>, Ptr<_>, u32) -> bool
    ))
    .family(&animation::ANIMATION)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(target(SLOT_GET_RTTI), |_, _| 0x0120_0000u32.into_ret());
        e.register(target(SLOT_GET_AV_OBJECT), |e, _| {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object, OBJECT_VTABLE);
            e.mem.set_u32(object.wrapping_add(4), 1);
            object.into_ret()
        });
        e.register(0x00a5_c570, |_, _| 0u32.into_ret());
        e.register(0x00a5_c480, |_, _| Ret::default());
        e.register(0x00a5_b690, |_, _| 0x7777u32.into_ret());
        e.register(ATEXIT, |_, _| Ret::default());
        let existing = e.mem.alloc(0x48);
        e.mem.set_u32(existing, OBJECT_VTABLE);
        e.mem.set_u32(existing.wrapping_add(4), 1);
        let table = e.mem.alloc(4);
        e.mem.set_u32(existing.wrapping_add(0x38), table);
        e.mem.set_u16(existing.wrapping_add(0x3c), 1);
        let interpolators = e.mem.alloc(0x30);
        e.mem.set_u32(existing.wrapping_add(0x34), interpolators);
        let transform = case.word(0) != 0;
        e.register_double(0x00a5_c570, move |_, a| {
            if transform && a[1] == 0x011f_36bc {
                existing.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = sequence(e, 1);
        let items = e.mem.u32(this.wrapping_add(0x14));
        let tags = e.mem.u32(this.wrapping_add(0x18));
        let owner = e.mem.alloc(0x80);
        e.mem.set_u32(this.wrapping_add(0x40), owner);
        let target = e.mem.alloc(0x80);
        let palette = e.mem.alloc(0x80);
        e.mem.set_u32(palette, OBJECT_VTABLE);
        if transform {
            let type_name = string(e, "NiTransformController");
            e.mem.set_u32(tags.wrapping_add(8), type_name);
            let interpolator = e.mem.alloc(0x20);
            e.mem.set_u32(items, interpolator);
        }
        vec![this, target, palette, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_attach() {
    // The accum root name (none, one); whether an item's interpolator accepts the palette.
    Diff::new(entry!(
        0x00a3_2c70,
        controller_sequence::fn_00a32c70(Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1910])
    .goes_by_address(&[0x00a3_1910])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(target(SLOT_GET_RTTI), |_, _| 0x0120_0000u32.into_ret());
        e.register(target(SLOT_GET_AV_OBJECT), |e, _| {
            let object = e.mem.alloc(0x80);
            e.mem.set_u32(object, OBJECT_VTABLE);
            e.mem.set_u32(object.wrapping_add(4), 1);
            object.into_ret()
        });
        e.register(target(SLOT_INTERPOLATOR_ACCEPTS_PALETTE), |_, _| {
            1u32.into_ret()
        });
        e.register(target(SLOT_SET_TARGET), |_, _| Ret::default());
        e.register(target(SLOT_GET_INTERPOLATOR_INDEX), |_, _| {
            0xffffu32.into_ret()
        });
        e.register(target(SLOT_SELECTIVE_UPDATE_FLAGS), |_, _| Ret::default());
        e.register(0x00a5_c570, |_, _| 0u32.into_ret());
        e.register(0x00a5_c480, |_, _| Ret::default());
        e.register(0x00a5_b690, |_, _| 0x7777u32.into_ret());
        e.register(ATEXIT, |_, _| Ret::default());
        let this = sequence(e, 1);
        let items = e.mem.u32(this.wrapping_add(0x14));
        let target = e.mem.alloc(0x80);
        e.mem.set_u32(target, OBJECT_VTABLE);
        let owner = e.mem.alloc(0x80);
        e.mem.set_u32(this.wrapping_add(0x40), owner);
        e.mem.set_u32(owner.wrapping_add(0x2c), target);
        let o = object(e, 0x80);
        e.mem.set_u32(owner.wrapping_add(0x78), o);
        if case.word(0) != 0 {
            e.mem.set_u32(this.wrapping_add(0x5c), 0x7100);
        }
        let interpolator = e.mem.alloc(0x20);
        e.mem.set_u32(interpolator, OBJECT_VTABLE);
        e.mem.set_u32(items, interpolator);
        let o = object(e, 0x40);
        e.mem.set_u32(items.wrapping_add(4), o);
        if case.word(1) != 0 {
            e.mem.set_u32(items.wrapping_add(8), 0);
        } else {
            e.mem.set_u32(items.wrapping_add(8), 0x4444);
        }
        vec![this, target]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_copy_pose_interpolators() {
    // Whether the destination is cleared first; whether the controller knows the tag's index.
    Diff::new(entry!(
        0x00a3_2fa0,
        controller_sequence::fn_00a32fa0(Ptr<_>, Ptr<_>, u32, u32, u8)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[
        0x00a3_17e0,
        0x00a3_1260,
        0x00a3_12d0,
        0x00a3_2bc0,
        0x00a3_2330,
        0x00a3_1880,
        0x00a3_1400,
        0x00a3_1500,
        0x00a3_15b0,
    ])
    .goes_by_address(&[0x00a3_17e0, 0x00a3_12d0, 0x00a3_2bc0])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(ID_TAG_DESTRUCT, |_, _| Ret::default());
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
            if a[1] == 0x14 {
                for index in 0..a[2] {
                    for word in 0..5 {
                        e.mem.set_u32(
                            a[0].wrapping_add(index.wrapping_mul(a[1]))
                                .wrapping_add(4 * word),
                            0x9000,
                        );
                    }
                }
            }
            Ret::default()
        });
        let valid = case.word(1) != 0;
        e.register_double(target(SLOT_GET_INTERPOLATOR_INDEX_FX), move |_, _| {
            if valid {
                0u32.into_ret()
            } else {
                0xffffu32.into_ret()
            }
        });
        e.register(target(SLOT_CREATE_POSE_INTERPOLATOR), |e, _| {
            e.mem.alloc(0x40).into_ret()
        });
        let this = sequence(e, 1);
        let destination = sequence(e, 1);
        for base in [this, destination] {
            e.mem.set_u32(base.wrapping_add(8), 0x9000);
            e.mem.set_u32(base.wrapping_add(0x5c), 0x9000);
        }
        let items = e.mem.u32(this.wrapping_add(0x14));
        let o = object(e, 0x40);
        e.mem.set_u32(items, o);
        let o = object(e, 0x40);
        e.mem.set_u32(items.wrapping_add(4), o);
        let dest_items = e.mem.u32(destination.wrapping_add(0x14));
        let o = object(e, 0x40);
        e.mem.set_u32(dest_items, o);
        e.mem.set_u8(items.wrapping_add(0xd), 3);
        e.mem.set_u32(destination.wrapping_add(0x10), 1);
        vec![this, destination, 0, 0, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_add_controller_interpolators() {
    // The controller's interpolator count (none, one, two); the object text (a plain name, a
    // name with a property).
    Diff::new(entry!(
        0x00a3_3130,
        controller_sequence::fn_00a33130(Ptr<_>, Ptr<_>, Ptr<_>) -> bool
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[
        0x00a3_12d0,
        0x00a3_2bc0,
        0x00a3_2330,
        0x00a3_1880,
        0x00a3_1400,
        0x00a3_1500,
        0x00a3_15b0,
    ])
    .goes_by_address(&[0x00a3_12d0, 0x00a3_2bc0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(STRING_COPY_SECURE, |e, a| {
            let mut offset = 0;
            loop {
                let byte = e.mem.u8(a[2].wrapping_add(offset));
                e.mem.set_u8(a[0].wrapping_add(offset), byte);
                if byte == 0 {
                    break;
                }
                offset += 1;
            }
            Ret::default()
        });
        e.register(STRCHR, |e, a| {
            let mut at = a[0];
            loop {
                let byte = e.mem.u8(at);
                if byte == 0 {
                    return 0u32.into_ret();
                }
                if u32::from(byte) == a[1] {
                    return at.into_ret();
                }
                at = at.wrapping_add(1);
            }
        });
        e.register(0xa5_b690, |_, a| a[0].wrapping_add(0x10000).into_ret());
        e.register(ID_TAG_RESET, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
            if a[1] == 0x14 {
                for index in 0..a[2] {
                    for word in 0..5 {
                        e.mem.set_u32(
                            a[0].wrapping_add(index.wrapping_mul(a[1]))
                                .wrapping_add(4 * word),
                            0x9000,
                        );
                    }
                }
            }
            Ret::default()
        });
        let count = case.word(0);
        e.register_double(target(SLOT_GET_INTERPOLATOR_COUNT), move |_, _| {
            count.into_ret()
        });
        e.register(target(SLOT_GET_RTTI), |_, _| 0x011f_36ecu32.into_ret());
        e.register(target(SLOT_GET_CTLR_ID), |_, _| 0x7200u32.into_ret());
        e.register(target(SLOT_GET_INTERPOLATOR_ID), |_, _| {
            0x7300u32.into_ret()
        });
        e.register(target(SLOT_GET_INTERPOLATOR), |e, _| {
            e.mem.alloc(0x40).into_ret()
        });
        e.mem.set_u32(0x011f_36ec, 0x7400);
        let this = sequence(e, 2);
        e.mem.set_u32(this.wrapping_add(0x10), 1);
        let controller = e.mem.alloc(0x80);
        e.mem.set_u32(controller, OBJECT_VTABLE);
        let text = if case.word(1) == 0 {
            string(e, "Bip01")
        } else {
            string(e, "Bip01\nPROP\nNiAlpha")
        };
        vec![this, text, controller]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_from_source_object() {
    // The controller count (none, one); the controller's cycle flags (0, 2); whether the
    // allocation succeeds.
    Diff::new(entry!(
        0x00a3_49e0,
        controller_sequence::fn_00a349e0(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_2a10, 0x00a3_4480, 0x00a3_3130])
    .goes_by_address(&[0x00a3_2a10, 0x00a3_4480])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[2, 0]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(0x00a5_d3a0, |_, _| Ret::default());
        e.register(0x00a5_b690, |_, a| a[0].into_ret());
        e.register(target(SLOT_GET_RTTI), |_, _| 0x0120_0000u32.into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
            if a[1] == 0x14 {
                for index in 0..a[2] {
                    for word in 0..5 {
                        e.mem.set_u32(
                            a[0].wrapping_add(index.wrapping_mul(a[1]))
                                .wrapping_add(4 * word),
                            0x9000,
                        );
                    }
                }
            }
            Ret::default()
        });
        e.register(OPERATOR_NEW, |e, _| e.mem.alloc(0x74).into_ret());
        let count = case.word(0);
        let source = e.mem.alloc(0x30);
        let text = string(e, "Walk");
        e.mem.set_u32(source.wrapping_add(8), text);
        e.mem.set_u16(source.wrapping_add(0x16), count as u16);
        let texts = e.mem.alloc(4 * count + 4);
        let controllers = e.mem.alloc(4 * count + 4);
        e.mem.set_u32(source.wrapping_add(0x10), texts);
        e.mem.set_u32(source.wrapping_add(0x20), controllers);
        let o = object(e, 0x40);
        e.mem.set_u32(source.wrapping_add(0x2c), o);
        for index in 0..count {
            let text = string(e, "Bip01");
            e.mem.set_u32(texts.wrapping_add(4 * index), text);
            let controller = e.mem.alloc(0x40);
            e.mem.set_u32(controller, OBJECT_VTABLE);
            e.mem
                .set_u16(controller.wrapping_add(8), case.word(1) as u16);
            e.mem
                .set_u32(controllers.wrapping_add(4 * index), controller);
        }
        let out = e.mem.alloc(4);
        vec![source, out]
    })
    .goes_by_address(&[0x00aa_13e0])
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_load_binary() {
    // The version: old, middle, new, new with a BS header.
    Diff::new(entry!(
        0x00a3_3e40,
        controller_sequence::ni_controller_sequence_load_binary(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_3950, 0x00a3_3a50])
    .goes_by_address(&[0x00a3_3950, 0x00a3_3a50])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        let read = target(0x77);
        e.register(read, read_double);
        e.register(0x00a5_d610, |_, _| Ret::default());
        e.register(0x00a6_4ea0, |e, a| {
            e.mem.set_u32(a[1], 0x9000);
            Ret::default()
        });
        e.register(0x00a6_4df0, |_, _| Ret::default());
        e.register(0x00a6_45b0, |_, _| Ret::default());
        e.register(0x00a6_4620, |_, _| 0u32.into_ret());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(VECTOR_CONSTRUCTOR_ITERATOR, |e, a| {
            if a[1] == 0x14 {
                for index in 0..a[2] {
                    for word in 0..5 {
                        e.mem.set_u32(
                            a[0].wrapping_add(index.wrapping_mul(a[1]))
                                .wrapping_add(4 * word),
                            0x9000,
                        );
                    }
                }
            }
            Ret::default()
        });
        e.register(0x00b5_4620, |_, _| Ret::default());
        let (version, bs) = match case.word(0) {
            0 => (0x0a01_0000, 0),
            1 => (0x0a01_0070, 0),
            2 => (0x1401_0001, 0x16),
            _ => (0x1401_0001, 0x1e),
        };
        let stream = stream(e, version, bs, read, 0);
        let this = e.mem.alloc(0x74);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_get_viewer_strings() {
    // The array's capacity (enough, grown), whether the item line's text is set.
    Diff::new(entry!(
        0x00a3_4540,
        controller_sequence::ni_controller_sequence_get_viewer_strings(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_1140])
    .goes_by_address(&[0x00a3_1140])
    .inputs(&[Input::Of(&[8, 1]), Input::Of(&[0, 1])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        silent_interlocked(e);
        e.register(0x00a5_d6e0, |_, _| Ret::default());
        e.register(0x00a7_d330, |e, _| string(e, "class").into_ret());
        e.register(0x00a7_d510, |e, _| string(e, "int").into_ret());
        e.register(0x00a7_d550, |e, _| string(e, "float").into_ret());
        e.register(0x00a7_d5e0, |e, _| string(e, "line").into_ret());
        e.register(0x00a6_d190, |e, _| string(e, "cycle").into_ret());
        e.register(0x00a3_05b0, |_, _| Ret::default());
        e.register(0x00ec_623a, |_, _| Ret::default());
        let text_set = case.word(1) != 0;
        e.register_double(0x00a7_d5e0, move |e, _| {
            if text_set {
                string(e, "line").into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x0096_ad30, |e, a| {
            e.mem.set_u16(a[0].wrapping_add(8), a[1] as u16);
            Ret::default()
        });
        e.register(0x0096_ae90, |e, a| {
            let text = e.mem.u32(a[2]);
            let elements = e.mem.u32(a[0].wrapping_add(4));
            e.mem.set_u32(elements.wrapping_add(4 * a[1]), text);
            Ret::default()
        });
        let this = sequence(e, 1);
        let items = e.mem.u32(this.wrapping_add(0x14));
        let tags = e.mem.u32(this.wrapping_add(0x18));
        e.mem.set_u8(items.wrapping_add(0xd), 3);
        e.mem.set_u32(tags, 0x7000);
        e.mem.set_u32(tags.wrapping_add(8), 0x7008);
        let strings = e.mem.alloc(0x40);
        let elements = e.mem.alloc(0x40);
        e.mem.set_u32(strings.wrapping_add(4), elements);
        e.mem.set_u16(strings.wrapping_add(8), case.word(0) as u16);
        e.mem.set_u16(strings.wrapping_add(0xa), 0);
        e.mem.set_u16(strings.wrapping_add(0xc), 0);
        e.mem.set_u16(strings.wrapping_add(0xe), 1);
        vec![this, strings]
    })
    .run()
    .assert_same();
}

#[test]
fn controller_sequence_post_link_object() {
    // The palette (none, one) and the version (new, old with no items, old with an item).
    Diff::new(entry!(
        0x00a3_52f0,
        controller_sequence::ni_controller_sequence_post_link_object(Ptr<_>, Ptr<_>)
    ))
    .family(&animation::ANIMATION)
    .translation_calls_plainly(&[0x00a3_0d40, 0x00a3_2940, 0x00a3_4480, 0x00a3_3130])
    .goes_by_address(&[0x00a3_0d40, 0x00a3_2940, 0x00a3_4480])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        exe_data(e);
        object_vtable(e);
        interlocked(e);
        e.register(target(SLOT_DELETE_THIS), |_, _| Ret::default());
        e.register(0x00a8_9af0, |_, _| Ret::default());
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00a4_7600, |_, _| Ret::default());
        e.register(0x00ec_65a6, |e, a| {
            let mut offset = 0;
            loop {
                let byte = e.mem.u8(a[2].wrapping_add(offset));
                e.mem.set_u8(a[0].wrapping_add(offset), byte);
                if byte == 0 {
                    break;
                }
                offset += 1;
            }
            Ret::default()
        });
        e.register(0x00a3_0640, |_, _| Ret::default());
        e.register(target(SLOT_GET_RTTI), |_, _| 0x0120_0000u32.into_ret());
        e.register(target(SLOT_IS_EQUAL), |_, _| 0u32.into_ret());
        e.register(ATEXIT, |_, _| Ret::default());
        e.register(0x00a5_b690, |_, _| 0x7777u32.into_ret());
        let (count, old) = match case.word(0) {
            0 | 1 => (1u32, false),
            2 => (0, true),
            _ => (1, true),
        };
        let stream = stream(e, if old { 0x0a01_0000 } else { 0x1401_0001 }, 0, 0, 0);
        let this = sequence(e, count);
        e.mem.set_u32(this.wrapping_add(8), 0x9000);
        e.mem.set_u32(this.wrapping_add(0x5c), 0x9000);
        if case.word(0) == 1 {
            let o = object(e, 0x40);
            e.mem.set_u32(this.wrapping_add(0x64), o);
        }
        if count != 0 {
            let items = e.mem.u32(this.wrapping_add(0x14));
            let o = object(e, 0x40);
            e.mem.set_u32(items.wrapping_add(4), o);
            let tags = e.mem.u32(this.wrapping_add(0x18));
            for word in 0..5u32 {
                e.mem.set_u32(tags.wrapping_add(4 * word), 0x9000);
            }
            let text = string(e, "Bip01");
            e.mem.set_u32(tags, text);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}
