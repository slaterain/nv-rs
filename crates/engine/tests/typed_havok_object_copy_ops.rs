//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkdeepcopier {
    use std::collections::{HashMap, HashSet};
    const FREE_BLOCK: u32 = 0x0900_0010;
    const RESOLVE_CLASS: u32 = 0x0900_0110;
    const SINK_ENTRY: u32 = 0x0900_0210;
    /// The entries of every fake map, by the address of the map.
    type Maps = Rc<RefCell<HashMap<u32, Vec<(u32, u32)>>>>;
    /// What a copied object writes: its byte count, its local relocations `(offset, target)`
    /// and its references `(offset, key, value)`.
    #[derive(Clone, Default)]
    struct Written {
        bytes: u32,
        locals: Vec<[u32; 2]>,
        references: Vec<[u32; 3]>,
    }
    type Script = Rc<RefCell<HashMap<u32, Written>>>;
    fn push_record(e: &mut Engine, array: u32, words: &[u32]) {
        let bytes = words.len() as u32 * 4;
        if e.mem.u32(array + 8) & 0x8000_0000 != 0 {
            let data = e.mem.alloc(bytes * 16);
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, 16);
        }
        let size = e.mem.u32(array + 4);
        let data = e.mem.u32(array);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + size * bytes + i as u32 * 4, *word);
        }
        e.mem.set_u32(array + 4, size + 1);
    }
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::object_copy_ops;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;
    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;
    const COPIER_CONSTRUCT: u32 = 0x00e0_3120;
    const COPIER_COPY_OBJECT: u32 = 0x00e0_4920;
    const COPIER_DESTRUCT: u32 = 0x00e0_3160;
    const EASY_ALLOC: u32 = 0x00c8_5690;
    const LAYOUT_CONSTRUCT: u32 = 0x00dc_1680;
    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
    const MAP_FIND_KEY: u32 = 0x00cb_18f0;
    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;
    const MAP_INSERT: u32 = 0x00cb_1870;
    const MAP_RESERVE: u32 = 0x00cb_1fe0;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    const MEM_COPY: u32 = 0x00cb_1260;
    const NO_OP_DESTRUCTOR: u32 = 0x00a2_9680;
    const OSTREAM_CONSTRUCT: u32 = 0x00cc_0630;
    const OSTREAM_DESTRUCT: u32 = 0x00cc_00e0;
    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;
    #[test]
    fn hk_deep_copier_deep_copy() {
        Diff::new(
            entry!(0x00e4_afe0, object_copy_ops::hkdeepcopier::hk_deep_copier_deep_copy(Ptr, Ptr, Ptr, Ptr, Ptr, u32) -> Ptr),
        )

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let maps: Maps = Rc::default();
                let script: Script = Rc::default();
                let classes_with_vtable: Rc<RefCell<HashSet<u32>>> = Rc::default();
                let copier_state: Rc<RefCell<Vec<(u32, u32)>>> = Rc::default();
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0x10, FREE_BLOCK);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    FREE_BLOCK,
                    COPIER_DESTRUCT,
                    RELOCATION_INFO_DESTRUCT,
                    OSTREAM_DESTRUCT,
                    NO_OP_DESTRUCTOR,
                    MAP_CLEAR_AND_DEALLOCATE,
                ] {
                    e.register_double(address, |_, _| Ret::default());
                }
                e.register_double(ARRAY_GROW, |e, a| {
                    let (array, element) = (a[1], a[2]);
                    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
                    let size = e.mem.u32(array + 4);
                    let new_capacity = (capacity * 2).max(4);
                    let data = e.mem.alloc(new_capacity * element);
                    let old = e.mem.u32(array);
                    for i in 0..size * element {
                        let byte = e.mem.u8(old + i);
                        e.mem.set_u8(data + i, byte);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, new_capacity);
                    Ret::default()
                });
                e.register_double(EASY_ALLOC, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });
                e.register_double(MEM_COPY, |e, a| {
                    for i in 0..a[2] {
                        let byte = e.mem.u8(a[1] + i);
                        e.mem.set_u8(a[0] + i, byte);
                    }
                    Ret::default()
                });
                e.register_double(MAP_RESERVE, |e, a| {
                    e.mem.set_u32(a[0] + 8, 7);
                    Ret::default()
                });
                let sink = Rc::clone(&maps);
                e.register_double(MAP_INSERT, move |_, a| {
                    let mut maps = sink.borrow_mut();
                    let entries = maps.entry(a[0]).or_default();
                    match entries.iter_mut().find(|(key, _)| *key == a[2]) {
                        Some(entry) => entry.1 = a[3],
                        None => entries.push((a[2], a[3])),
                    }
                    Ret::default()
                });
                let source = Rc::clone(&maps);
                e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| {
                    let maps = source.borrow();
                    let found = maps
                        .get(&a[0])
                        .and_then(|entries| entries.iter().find(|(key, _)| *key == a[1]));
                    Ret {
                        eax: found.map_or(a[2], |entry| entry.1),
                        ..Ret::default()
                    }
                });
                let source = Rc::clone(&maps);
                e.register_double(MAP_FIND_KEY, move |e, a| {
                    let present = source
                        .borrow()
                        .get(&a[0])
                        .is_some_and(|entries| entries.iter().any(|(key, _)| *key == a[1]));
                    Ret {
                        eax: if present { 0 } else { e.mem.u32(a[0] + 8) + 1 },
                        ..Ret::default()
                    }
                });
                e.register_double(LAYOUT_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0], a[1]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register_double(OSTREAM_CONSTRUCT, |e, a| {
                    e.mem.set_u32(a[0] + 8, 0x5eed_0001);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                e.register_double(COPIER_CONSTRUCT, |e, a| {
                    let layout = e.mem.u32(a[1]);
                    e.mem.set_u32(a[0], layout);
                    e.mem.set_u32(a[0] + 4, a[3]);
                    Ret {
                        eax: a[0],
                        ..Ret::default()
                    }
                });
                let classes = Rc::clone(&classes_with_vtable);
                e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                    e.mem
                        .set_u8(a[1], u8::from(classes.borrow().contains(&a[0])));
                    Ret {
                        eax: a[1],
                        ..Ret::default()
                    }
                });
                e.register_double(CLASS_GET_NAME, |_, a| Ret {
                    eax: a[0] + 0x100,
                    ..Ret::default()
                });
                e.register_double(RESOLVE_CLASS, |_, a| Ret {
                    eax: a[1] + 0x200,
                    ..Ret::default()
                });
                e.register_double(SINK_ENTRY, |_, _| Ret::default());
                let scripted = Rc::clone(&script);
                let state = Rc::clone(&copier_state);
                e.register_double(COPIER_COPY_OBJECT, move |e, a| {
                    let (this, object, relocations) = (a[0], a[1], a[5]);
                    state
                        .borrow_mut()
                        .push((e.mem.u32(this), e.mem.u32(this + 4)));
                    let copy = scripted
                        .borrow()
                        .get(&object)
                        .cloned()
                        .expect("scripted object");
                    let buffer = relocations - 0x20;
                    let size = e.mem.u32(buffer + 4);
                    if copy.bytes != 0 && e.mem.u32(buffer + 8) & 0x8000_0000 != 0 {
                        let data = e.mem.alloc(0x100);
                        e.mem.set_u32(buffer, data);
                        e.mem.set_u32(buffer + 8, 0x100);
                    }
                    let data = e.mem.u32(buffer);
                    for i in 0..copy.bytes {
                        e.mem.set_u8(data + size + i, object as u8);
                    }
                    e.mem.set_u32(buffer + 4, size + copy.bytes);
                    for local in &copy.locals {
                        push_record(e, relocations, local);
                    }
                    for reference in &copy.references {
                        push_record(
                            e,
                            relocations + 0xc,
                            &[reference[0], reference[1], reference[2], 0],
                        );
                    }
                    Ret::default()
                });
                script.borrow_mut().insert(
                    0x1011,
                    Written {
                        bytes: 4,
                        ..Written::default()
                    },
                );
                args![0x1011u32, 0x2000u32, 0u32, 0u32, 0u32, 0xa5a5u32].to_vec()
            })
            .goes_by_address(&[0x00cc_0630,0x00c8_5750,0x00c9_0940,0x00cb_1fe0,0x00e0_3120,0x00d4_70f0,0x00d4_6d40,0x00e0_4920,0x00c8_5690,0x00cb_1260,0x00e0_3160,0x00cb_1a90,0x00e0_28e0,0x00cc_00e0]).run()
            .assert_same();
    }
}
