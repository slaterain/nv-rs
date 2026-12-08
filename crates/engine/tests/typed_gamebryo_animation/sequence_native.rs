//! Differential coverage for `NiSequence`: the controllers array's assignment, the binary load,
//! the destructor body, the add, the stream link, the array base's deleting destructor, the
//! constructor and the sequence's deleting destructor.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::sequence_native::{self, NiSequence};

/// The callees the tests stand in for, by address.
const ATEXIT: u32 = 0x00ec_658f;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const CHAR_ALLOCATE: u32 = 0x00aa_1070;
const CHAR_FREE: u32 = 0x00aa_10f0;
const STRCPY_S: u32 = 0x00ec_65a6;
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;
const OBJECT_LINK_OBJECT: u32 = 0x00a8_9af0;
const STREAM_LOAD_CSTRING: u32 = 0x00a6_4ce0;
const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const NAMES_SET_SIZE: u32 = 0x0096_ad30;
const NAMES_SET_AT: u32 = 0x0096_ae90;
const CONTROLLERS_SET_SIZE: u32 = 0x00a4_7770;
const CONTROLLERS_GET_AT: u32 = 0x00a4_7540;
const CONTROLLERS_DELETE: u32 = 0x00a4_7600;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// `NiSequence`'s fields, as the code reads them: the name (+8), the names array (+0xc), the
/// controllers array (+0x1c), the text keys (+0x2c). An `NiTArray`'s elements are at +4, its
/// capacity at +8, size at +0xa, non-null count at +0xc and growth step at +0xe.
const NAME: u32 = 0x08;
const NAMES: u32 = 0x0c;
const CONTROLLERS: u32 = 0x1c;
const TEXT_KEYS: u32 = 0x2c;
const ARRAY_BASE: u32 = 0x04;
const ARRAY_CAPACITY: u32 = 0x08;
const ARRAY_SIZE: u32 = 0x0a;
const ARRAY_HELD: u32 = 0x0c;
const ARRAY_GROW_BY: u32 = 0x0e;
/// `NiStream`'s input binary stream (+0x24c).
const STREAM_INPUT: u32 = 0x24c;
/// The `DeleteThis` slot's stand-in.
const DELETE: u32 = 0x0300_0004;

/// The real counting functions, `atexit`, a virtual delete and the memory the static null
/// pointer lives in.
fn counting(e: &mut Engine) {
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
    e.register(DELETE, |_, _| Ret::default());
    e.register(ATEXIT, |_, _| Ret::default());
    e.map(0x011f_3000, 0x1000);
}

/// A counted object (its vtable's `DeleteThis` slot at [`DELETE`]) holding `count` references.
fn counted(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(8);
    let table = e.mem.alloc(8);
    e.mem.set_u32(table.wrapping_add(4), DELETE);
    e.mem.set_u32(object, table);
    e.mem.set_u32(object.wrapping_add(4), count);
    object
}

/// An inline `NiTArray` at `at` (inside a sequence or alone): a fresh block of `capacity`
/// elements, the given size, no non-null count and growth step 1. Answers the elements.
fn init_array(e: &mut Engine, at: u32, capacity: u16, size: u16) -> u32 {
    let base = e.mem.alloc(4 * u32::from(capacity.max(1)) + 0x20);
    e.mem.set_u32(at.wrapping_add(ARRAY_BASE), base);
    e.mem.set_u16(at.wrapping_add(ARRAY_CAPACITY), capacity);
    e.mem.set_u16(at.wrapping_add(ARRAY_SIZE), size);
    e.mem.set_u16(at.wrapping_add(ARRAY_HELD), 0);
    e.mem.set_u16(at.wrapping_add(ARRAY_GROW_BY), 1);
    base
}

/// A NUL-terminated copy of `text` in the engine's memory.
fn c_string(e: &mut Engine, text: &str) -> u32 {
    let at = e.mem.alloc(text.len() as u32 + 1);
    e.mem.write(at, text.as_bytes());
    e.mem.set_u8(at + text.len() as u32, 0);
    at
}

#[test]
fn set_at_counts_and_assigns() {
    // The index, the array's size, and what the value slot holds: null, a new object, or the
    // object already in element 1.
    Diff::new(entry!(
        0x00a4_7470,
        sequence_native::fn_00a47470(u32, u32, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 5]),
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        counting(e);
        let this = e.mem.alloc(0x10);
        let size = u16::try_from(case.word(1)).unwrap();
        let base = init_array(e, this, 8, size);
        let held = counted(e, 1);
        e.mem.set_u32(base.wrapping_add(4), held);
        let value = e.mem.alloc(4);
        let new = match case.word(2) {
            0 => 0,
            1 => counted(e, 1),
            _ => held,
        };
        e.mem.set_u32(value, new);
        vec![this, case.word(0), value]
    })
    .run()
    .assert_same();
}

#[test]
fn load_binary_reads_the_name_reference_and_object_names() {
    // The object count, the size the names array is left at, and the names answered: null, a
    // pointer, or a pointer then null.
    Diff::new(entry!(
        0x00a4_7660,
        sequence_native::ni_sequence_load_binary(Ptr<NiSequence>, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 4]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, case| {
        e.register(OBJECT_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
        let count = case.word(0);
        let names_base = e.mem.alloc(16);
        e.mem.set_u32(names_base.wrapping_add(4), 0x0400_0000);
        let size_after = match case.word(1) {
            0 => count,
            1 => count.saturating_sub(1),
            _ => case.word(1),
        };
        e.register_double(NAMES_SET_SIZE, move |e, a| {
            e.mem.set_u16(
                a[0].wrapping_add(ARRAY_SIZE),
                u16::try_from(size_after).unwrap(),
            );
            Ret::default()
        });
        let this = e.new_object::<NiSequence>();
        let t = this.addr();
        e.mem
            .set_u32(t.wrapping_add(NAMES + ARRAY_BASE), names_base);
        e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_CAPACITY), 4);
        e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_SIZE), 0);
        e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_GROW_BY), 1);
        e.mem.set_u32(t.wrapping_add(NAME), 0x1234);
        let stream = e.mem.alloc(0x250);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(stream.wrapping_add(STREAM_INPUT), input);
        e.mem.set_u32(input.wrapping_add(8), 0x0300_0000);
        let mut words = vec![7u32, count];
        e.register_double(0x0300_0000, move |e, a| {
            assert_eq!((a[2], e.mem.u32(a[3]), a[4]), (4, 4, 1));
            e.mem.set_u32(a[1], words.remove(0));
            4u32.into_ret()
        });
        let mode = case.word(2);
        let mut index = 0u32;
        e.register_double(STREAM_LOAD_CSTRING, move |e, a| {
            let name = match mode {
                0 => 0,
                1 => 0x0500_0000u32.wrapping_add(index),
                _ => {
                    if index % 2 == 0 {
                        0x0500_0000u32.wrapping_add(index)
                    } else {
                        0
                    }
                }
            };
            index = index.wrapping_add(1);
            e.mem.set_u32(a[1], name);
            Ret::default()
        });
        vec![t, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn destructor_releases_controllers_and_frees_names() {
    // The controllers' size, the names' size, which controller elements hold an object, whether
    // the name entries hold text, and whether the text keys are set.
    Diff::new(entry!(
        0x00a4_78f0,
        sequence_native::fn_00a478f0(Ptr<NiSequence>) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
        Input::Flag,
    ])
    .setup(|e, case| {
        counting(e);
        e.register(CHAR_FREE, |_, _| Ret::default());
        e.register(CONTROLLERS_DELETE, |_, _| Ret::default());
        e.register(OBJECT_DESTRUCT, |_, _| 0x55u32.into_ret());
        e.register_double(CONTROLLERS_GET_AT, |e, a| {
            let element = e
                .mem
                .u32(a[0].wrapping_add(ARRAY_BASE))
                .wrapping_add(4 * a[2]);
            let object = e.mem.u32(element);
            e.mem.set_u32(a[1], object);
            if object != 0 {
                let count = e.mem.u32(object.wrapping_add(4)).wrapping_add(1);
                e.mem.set_u32(object.wrapping_add(4), count);
            }
            element.into_ret()
        });
        let this = e.new_object::<NiSequence>();
        let t = this.addr();
        // The controllers array: its size is the case's, its elements objects by the mode.
        let controller_size = u16::try_from(case.word(0)).unwrap();
        let controllers = init_array(e, t + CONTROLLERS, 4, controller_size);
        for index in 0..u32::from(controller_size) {
            let held = match case.word(2) {
                0 => false,
                1 => index == 0,
                _ => true,
            };
            if held {
                let object = counted(e, 1);
                e.mem.set_u32(controllers.wrapping_add(4 * index), object);
            }
        }
        // The names array: its size is the case's, its entries text by the flag.
        let name_size = u16::try_from(case.word(1)).unwrap();
        let names = init_array(e, t + NAMES, 4, name_size);
        let mut present = 0u16;
        for index in 0..u32::from(name_size) {
            if case.word(3) == 1 {
                e.mem
                    .set_u32(names.wrapping_add(4 * index), 0x0600_0000 + index);
                present = present.wrapping_add(1);
            }
        }
        e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_HELD), present);
        if case.word(4) == 1 {
            let keys = counted(e, 1);
            e.mem.set_u32(t.wrapping_add(TEXT_KEYS), keys);
        }
        vec![t]
    })
    .run()
    .assert_same();
}

#[test]
fn add_appends_a_name_copy_and_the_controller() {
    // The names' size (the index), the names' capacity, the controllers' capacity, whether the
    // controller is set, and whether the name is empty.
    Diff::new(entry!(
        0x00a4_7a20,
        sequence_native::fn_00a47a20(Ptr<NiSequence>, u32, u32) -> u32
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1, 4]),
        Input::Of(&[0, 4]),
        Input::Flag,
        Input::Flag,
    ])
    .translation_calls_plainly(&[0x00a4_7470])
    .setup(|e, case| {
        counting(e);
        e.register(CHAR_ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(STRCPY_S, |_, _| Ret::default());
        e.register(NAMES_SET_SIZE, |_, _| Ret::default());
        e.register(NAMES_SET_AT, |_, _| Ret::default());
        e.register(CONTROLLERS_SET_SIZE, |_, _| Ret::default());
        let this = e.new_object::<NiSequence>();
        let t = this.addr();
        init_array(
            e,
            t + NAMES,
            u16::try_from(case.word(1)).unwrap(),
            u16::try_from(case.word(0)).unwrap(),
        );
        init_array(e, t + CONTROLLERS, u16::try_from(case.word(2)).unwrap(), 0);
        let name = if case.word(4) == 1 {
            c_string(e, "")
        } else {
            c_string(e, "Bip01")
        };
        let controller = if case.word(3) == 1 { counted(e, 1) } else { 0 };
        vec![t, name, controller]
    })
    .run()
    .assert_same();
}

#[test]
fn link_object_links_text_keys_and_controllers() {
    // The names' size, what the text-key slot holds (none, a counted object or the same as the
    // linked one), which object the stream links for the keys (none, a new one or the slot's),
    // and whether the controllers the stream links are set.
    Diff::new(entry!(
        0x00a4_7ae0,
        sequence_native::ni_sequence_link_object(Ptr<NiSequence>, u32)
    ))
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
        Input::Flag,
    ])
    .translation_calls_plainly(&[0x00a4_7470])
    .setup(|e, case| {
        counting(e);
        e.register(OBJECT_LINK_OBJECT, |_, _| Ret::default());
        e.register(CONTROLLERS_SET_SIZE, |_, _| Ret::default());
        let this = e.new_object::<NiSequence>();
        let t = this.addr();
        let count = u16::try_from(case.word(0)).unwrap();
        e.mem.set_u16(t.wrapping_add(NAMES + ARRAY_SIZE), count);
        init_array(e, t + CONTROLLERS, 4, 0);
        let old = if case.word(1) == 1 { counted(e, 1) } else { 0 };
        e.mem.set_u32(t.wrapping_add(TEXT_KEYS), old);
        let keys = match case.word(2) {
            0 => 0,
            1 => counted(e, 0),
            _ => old,
        };
        let mut linked = vec![keys];
        for _ in 0..count {
            linked.push(if case.word(3) == 1 { counted(e, 1) } else { 0 });
        }
        e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, move |_, _| {
            linked.remove(0).into_ret()
        });
        vec![t, 0x9000]
    })
    .run()
    .assert_same();
}

#[test]
fn array_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a4_7ba0,
        sequence_native::fn_00a47ba0(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(CONTROLLERS_DELETE, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this.wrapping_add(ARRAY_BASE), 0x4000);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn constructor_sets_up_arrays_and_copies_the_name() {
    // Whether there is a name, the array size, and the step.
    Diff::new(entry!(
        0x00a4_7bd0,
        sequence_native::fn_00a47bd0(Ptr<NiSequence>, u32, u32, u32) -> Ptr<NiSequence>
    ))
    .inputs(&[
        Input::Flag,
        Input::Of(&[0, 1, 3]),
        Input::Of(&[0, 0x0001_0002, 0xffff_ffff]),
    ])
    .setup(|e, case| {
        counting(e);
        e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(CHAR_ALLOCATE, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(STRCPY_S, |_, _| Ret::default());
        e.register(NAMES_SET_SIZE, |_, _| Ret::default());
        e.register(CONTROLLERS_SET_SIZE, |_, _| Ret::default());
        let this = e.new_object::<NiSequence>();
        let t = this.addr();
        for offset in (0..0x34).step_by(4) {
            e.mem.set_u32(t.wrapping_add(offset), 0xffff_ffff);
        }
        let name = if case.word(0) == 1 {
            c_string(e, "Walk")
        } else {
            0
        };
        vec![t, name, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn deleting_destructor_deletes_on_bit_0() {
    Diff::new(entry!(
        0x00a4_7cc0,
        sequence_native::ni_sequence_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        e.register(0x00a4_78f0, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        vec![0x5000, case.word(0)]
    })
    .goes_by_address(&[0x00aa_1460])
    .run()
    .assert_same();
}
