//! The differential tests of the havok-006 functions (the `engine_typed::havok` family):
//! the `bhkConvexShape` base, `bhkConvexSweepShape`, `bhkCylinderShape`, `bhkConvexListShape`,
//! `bhkConvexTransformShape` and `bhkConvexVerticesShape`, each native version against its
//! translation on the same memory and inputs.
//!
//! The family is [`Threads::Both`], so every comparison runs under the main thread's and the
//! Havok threads' control words. Callees outside the family are doubled; a callee that is a
//! family member runs for real, as it does in play, so its own callees are doubled too.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};

fn answer(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

/// What every test adds: the family.
trait Hk {
    fn hk(self) -> Diff;
}

impl Hk for Diff {
    fn hk(self) -> Diff {
        self.family_with_doubles(&engine_typed::havok::HAVOK)
    }
}

/// An object of `size` bytes with a vtable of 0x200 bytes whose slot `slot` holds `target`.
fn object_with_slot(e: &mut Engine, size: u32, slot: u32, target: u32) -> u32 {
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + slot, target);
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// An object of `size` bytes with a vtable of 0x200 bytes holding each `(slot, target)`.
fn object_with_slots(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x200);
    for (slot, target) in slots {
        e.mem.set_u32(vtable + slot, *target);
    }
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}

/// The allocation-scope word of the running thread.
fn scope_word(e: &mut Engine) -> u32 {
    e.tls() + 0x2b4
}

/// Maps the thread's memory router: the index at `01268108`, the platform TLS getter
/// answering `router` for it. The router is a family member, so it is never a double.
fn route_memory(e: &mut Engine, router: u32) {
    const ROUTER_INDEX: u32 = 0x0126_8108;
    const TLS_GET_VALUE: u32 = 0x00fd_f044;
    const ROUTER_CELL: u32 = 0x0900_0f00;
    e.map(ROUTER_INDEX, 4);
    e.set_global(ROUTER_INDEX, 7u32);
    e.map(ROUTER_CELL, 4);
    e.mem.set_u32(ROUTER_CELL, router);
    e.register_double(TLS_GET_VALUE, |e, a| {
        answer(if a[0] == 7 { e.mem.u32(ROUTER_CELL) } else { 0 })
    });
}

/// A shape whose virtual slot `0xB4` answers the word at `+0xC` (its Cinfo).
fn shape_with_cinfo(e: &mut Engine, cinfo: u32) -> u32 {
    const SLOT_B4: u32 = 0x0900_0100;
    let this = object_with_slot(e, 0x20, 0xb4, SLOT_B4);
    e.mem.set_u32(this + 0xc, cinfo);
    e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
    this
}

mod convex_shape {
    use super::*;
    use engine_typed::havok::convex_shape;

    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const RADIUS_SCALE: u32 = 0x011b_15c0;
    const CLASS_TEXT: u32 = 0x0126_8254;
    const COUNT: u32 = 0x0126_8250;
    const SCOPE_WORD: u32 = 0x2b4;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const VIEWER_STRING: u32 = 0x00a7_d330;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    #[test]
    fn destructor_sets_the_vtable_counts_down_and_destructs() {
        Diff::new(entry!(
            0x00c9_fb00,
            convex_shape::bhk_convex_shape_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT, 4);
            e.set_global(COUNT, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_cinfo_stores_the_havok_radius_or_the_default() {
        Diff::new(entry!(
            0x00c9_fb70,
            convex_shape::bhk_convex_shape_copy_cinfo(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.register(SHAPE_COPY_CINFO, nothing);
            let this = e.mem.alloc(0x20);
            let cinfo = e.mem.alloc(0x20);
            if c.word(0) != 0 {
                let havok = e.mem.alloc(0x20);
                // A signalling NaN radius comes out quiet.
                e.mem.set_u32(havok + 0x10, 0x7f80_0001);
                e.mem.set_u32(this + 8, havok);
            }
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_swaps_the_radius_unless_the_stream_byte_is_one() {
        Diff::new(entry!(
            0x00c9_fbc0,
            convex_shape::bhk_convex_shape_load_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(SHAPE_LOAD_BINARY, nothing);
            let cinfo = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 4, 0x0102_0304);
            let this = shape_with_cinfo(e, cinfo);
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e5, if c.word(0) == 0 { 1 } else { 0 });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_swaps_the_radius_around_the_base_save() {
        Diff::new(entry!(
            0x00c9_fc00,
            convex_shape::bhk_convex_shape_save_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let cinfo = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 4, 0x0102_0304);
            let this = shape_with_cinfo(e, cinfo);
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e4, if c.word(0) == 0 { 1 } else { 0 });
            // The base save sees the swapped value.
            e.register(SHAPE_SAVE_BINARY, |e, _a| {
                let cinfo = e.mem.u32(_a[0] + 0xc);
                let seen = e.mem.u32(cinfo + 4);
                e.mem.set_u32(cinfo + 8, seen);
                Ret::default()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_viewer_strings_adds_the_class_text_and_the_scaled_radius() {
        Diff::new(entry!(
            0x00c9_fc50,
            convex_shape::bhk_convex_shape_get_viewer_strings(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(CLASS_TEXT, 4);
            e.set_global(CLASS_TEXT, 0x1111u32);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.map(RADIUS_SCALE, 4);
            e.mem.set_f32(RADIUS_SCALE, 2.0);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            e.register(SPHERE_REP_STRINGS, nothing);
            e.register(VIEWER_STRING, |_, a| answer(a[0] + 1));
            e.register(VIEWER_STRING_FLOAT, |_, a| answer(a[1]));
            e.register(STRINGS_GROW, nothing);
            // The list stores each added text at its index and counts it.
            e.register(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let this = e.mem.alloc(0x20);
            if c.word(0) != 0 {
                let havok = e.mem.alloc(0x20);
                e.mem.set_f32(havok + 0x10, 3.0);
                e.mem.set_u32(this + 8, havok);
            }
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 1);
            e.mem.set_u16(list + 0xe, 2);
            vec![this, list]
        })
        .run()
        .assert_same();
    }
}

mod convex_sweep_shape {
    use super::*;
    use engine_typed::havok::convex_sweep_shape;

    const SCOPE_WORD: u32 = 0x2b4;
    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const COUNT_SHAPE: u32 = 0x0126_80f8;
    const COUNT_SPHERE_REP: u32 = 0x0126_8274;
    const COUNT_CONVEX: u32 = 0x0126_8250;
    const FIRST_FLOAT: u32 = 0x010c_72bc;
    const SECOND_FLOAT: u32 = 0x0101_7868;
    const THIRD_FLOAT: u32 = 0x0101_712c;

    #[test]
    fn q_cinfo_size_is_0x14() {
        Diff::new(entry!(0x00cc_74d0, convex_sweep_shape::fn_00cc74d0() -> u32))
            .hk()
            .run()
            .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00cc_f550,
            convex_sweep_shape::bhk_convex_sweep_shape_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_kills_and_destructs_the_convex_base() {
        Diff::new(entry!(
            0x00cc_f4f0,
            convex_sweep_shape::bhk_convex_sweep_shape_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_jumps_to_slot_0xbc_with_the_forwarded_words() {
        Diff::new((
            0x00cc_f560,
            convex_sweep_shape::bhk_convex_sweep_shape_init_entry as AbiFn,
        ))
        .hk()
        .inputs(&[Input::Of(&[0]), Input::Word])
        .setup(|e, c| {
            let this = object_with_slot(e, 0x20, 0xbc, 0x0900_0100);
            e.register(0x0900_0100, |_, a| {
                answer(a.iter().fold(0u32, |sum, w| sum.wrapping_add(*w)))
            });
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_resolves_loads_and_hands_the_id_to_the_stream() {
        Diff::new(entry!(
            0x00cc_f570,
            convex_sweep_shape::bhk_convex_sweep_shape_load_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.register(STREAM_RESOLVE_LINK_ID, |_, _| answer(0x1234));
            e.register(SHAPE_LOAD_BINARY, nothing);
            let cinfo = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 4, 0x0102_0304);
            let this = shape_with_cinfo(e, cinfo);
            let stream = object_with_slot(e, 0x300, 0x28, 0x0900_0102);
            e.register(0x0900_0102, nothing);
            e.mem.set_u8(stream + 0x1e5, 0);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_is_a_tail_jump_to_the_shape_link_object() {
        Diff::new(entry!(
            0x00cc_f5a0,
            convex_sweep_shape::bhk_convex_sweep_shape_link_object(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word])
        .setup(|e, _| {
            e.register(SHAPE_LINK_OBJECT, |_, _| answer(9));
            vec![e.mem.alloc(0x20), e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_builds_the_shape_chain() {
        Diff::new(entry!(0x00cc_f5d0, convex_sweep_shape::fn_00ccf5d0() -> Ptr))
            .hk()
            .setup(|e, _| {
                e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
                e.register(BASE_CONSTRUCT, nothing);
                for counter in [COUNT_SHAPE, COUNT_SPHERE_REP, COUNT_CONVEX] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn constructor_answers_null_when_the_allocation_fails() {
        Diff::new(entry!(0x00cc_f5d0, convex_sweep_shape::fn_00ccf5d0() -> Ptr))
            .hk()
            .setup(|e, _| {
                e.register(OPERATOR_NEW, nothing);
                e.register(BASE_CONSTRUCT, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn create_cinfo_builds_the_missing_cinfo_once() {
        Diff::new(entry!(
            0x00cc_f680,
            convex_sweep_shape::bhk_convex_sweep_shape_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 0x77);
            for (addr, bits) in [
                (FIRST_FLOAT, 0x3f80_0000u32),
                (SECOND_FLOAT, 0x7f80_0001),
                (THIRD_FLOAT, 0x4000_0000),
            ] {
                e.map(addr, 4);
                e.mem.set_u32(addr, bits);
            }
            e.register(0x00aa_3e40, |e, a| answer(e.mem.alloc(a[1])));
            let this = e.mem.alloc(0x20);
            if c.word(0) != 0 {
                let cinfo = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0xc, cinfo);
            }
            let created = e.mem.alloc(8);
            e.mem.set_u8(created, 9);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00cc_f5b0,
            convex_sweep_shape::bhk_convex_sweep_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(0)]
        })
        .run()
        .assert_same();
    }
}

mod cylinder_shape {
    use super::*;
    use engine_typed::havok::cylinder_shape;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
    const COPY_VECTOR: u32 = 0x004b_4db0;
    const GET_CYLINDER_RADIUS: u32 = 0x00d5_71a0;
    const HKP_CYLINDER_CONSTRUCT: u32 = 0x00d5_7aa0;
    const DISPLAY_SHAPE_CONSTRUCT: u32 = 0x00d5_8510;
    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
    const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
    const VECTOR_TO_POINT: u32 = 0x004a_3970;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const DEFAULT_VECTOR: u32 = 0x0126_7e30;
    const CINFO_WORD_CONSTANT: u32 = 0x010c_72bc;
    const PADDING_RADIUS_CONSTANT: u32 = 0x011b_153c;
    const CYLINDER_RTTI: u32 = 0x0126_8694;
    const CLASS_TEXT: u32 = 0x0126_8254;
    const RADIUS_SCALE: u32 = 0x011b_15c0;
    const COUNTERS: [u32; 4] = [0x0126_80f8, 0x0126_8274, 0x0126_8250, 0x0126_868c];

    /// The Havok allocator route: the thread's memory router (the index at `01268108`, the
    /// platform TLS getter answering the router for it) whose allocator (`+0x10`) has slot 4
    /// allocating a zeroed block; the heap and memory manager answer blocks too.
    fn allocator_doubles(e: &mut Engine) {
        const ROUTER_INDEX: u32 = 0x0126_8108;
        const TLS_GET_VALUE: u32 = 0x00fd_f044;
        const ROUTER_CELL: u32 = 0x0900_0f00;
        let router = e.mem.alloc(0x20);
        let allocator = e.mem.alloc(0x10);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.mem.set_u32(allocator, vtable);
        e.mem.set_u32(vtable + 4, 0x0900_0f04);
        e.map(ROUTER_INDEX, 4);
        e.set_global(ROUTER_INDEX, 7u32);
        e.map(ROUTER_CELL, 4);
        e.mem.set_u32(ROUTER_CELL, router);
        e.register_double(TLS_GET_VALUE, |e, a| {
            answer(if a[0] == 7 { e.mem.u32(ROUTER_CELL) } else { 0 })
        });
        e.register(0x0900_0f04, |e, a| answer(e.mem.alloc(a[1] + 8)));
        e.register(HEAP_ALLOCATE, |e, a| answer(e.mem.alloc(a[0])));
        e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
            answer(e.mem.alloc(a[1] + 0x20) + 3)
        });
        e.register(CLONE_LOCK, nothing);
        e.register(CLONE_UNLOCK, nothing);
    }

    /// The counters of the constructor and the Cinfo constant.
    fn construction_doubles(e: &mut Engine) {
        e.register(REF_OBJECT_CONSTRUCT, nothing);
        for counter in COUNTERS {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
        e.map(CINFO_WORD_CONSTANT, 4);
        e.mem.set_u32(CINFO_WORD_CONSTANT, 0x3dcc_cccd);
    }

    /// Doubles for the viewer-string machinery: the name lookup answers `0x7000 + name`, grow
    /// does nothing and set-at keeps the text and counts the entry.
    fn viewer_doubles(e: &mut Engine) {
        e.register(NI_GET_VIEWER_STRING, |_, a| answer(0x7000 + a[0]));
        e.register(STRINGS_GROW, nothing);
        e.register(STRINGS_SET_AT, |e, a| {
            let text = e.mem.u32(a[2]);
            e.mem.set_u32(a[0] + 0x20 + 4 * a[1], text);
            let size = e.mem.u16(a[0] + 0xa);
            e.mem.set_u16(a[0] + 0xa, size + 1);
            Ret::default()
        });
    }

    /// A viewer-string array header.
    fn strings_header(e: &mut Engine, size: u16, capacity: u16, step: u16) -> u32 {
        let strings = e.mem.alloc(0x80);
        e.mem.set_u16(strings + 8, capacity);
        e.mem.set_u16(strings + 0xa, size);
        e.mem.set_u16(strings + 0xe, step);
        strings
    }

    #[test]
    fn q_cinfo_size_is_0x40() {
        Diff::new(entry!(
            0x00cc_b140,
            cylinder_shape::bhk_cylinder_shape_q_cinfo_size() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00cc_d0f0,
            cylinder_shape::bhk_cylinder_shape_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_counts_down_and_runs_the_convex_destructor() {
        Diff::new(entry!(
            0x00cc_d080,
            cylinder_shape::bhk_cylinder_shape_destruct(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNTERS[3], 4);
            e.set_global(COUNTERS[3], 3u32);
            e.map(0x0126_8250, 4);
            e.set_global(0x0126_8250, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_raises_every_counter() {
        Diff::new(entry!(
            0x00cc_d100,
            cylinder_shape::fn_00ccd100(Ptr) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            construction_doubles(e);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00cc_d150,
            cylinder_shape::bhk_cylinder_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(COUNTERS[3], 4);
            e.set_global(COUNTERS[3], 3u32);
            e.map(0x0126_8250, 4);
            e.set_global(0x0126_8250, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scale_multiplies_the_nine_floats() {
        Diff::new(entry!(0x00cc_d170, cylinder_shape::fn_00ccd170(Ptr, f32)))
            .hk()
            .inputs(&[Input::F32])
            .setup(|e, c| {
                let cinfo = e.mem.alloc(0x50);
                for index in 0..9 {
                    e.mem.set_f32(cinfo + 0x10 + 4 * index, 1.0 + index as f32);
                }
                // Outside the nine floats: untouched.
                e.mem.set_f32(cinfo + 0x34, 99.0);
                vec![cinfo, c.f32(0).to_bits()]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_cinfo_takes_the_shape_vectors_and_radius() {
        Diff::new(entry!(
            0x00cc_d1d0,
            cylinder_shape::bhk_cylinder_shape_copy_cinfo(Ptr, Ptr)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(0x010c_72bc, 4);
            e.mem.set_u32(0x010c_72bc, 0x3f80_0000);
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(COPY_VECTOR, |e, a| {
                for lane in 0..4 {
                    let word = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                Ret::default()
            });
            e.register(GET_CYLINDER_RADIUS, |_, _| Ret {
                st0: 2.5,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x20);
            if c.word(0) != 0 {
                let shape = e.mem.alloc(0x60);
                e.mem.set_u32(this + 8, shape);
                for lane in 0..4 {
                    e.mem.set_f32(shape + 0x20 + 4 * lane, 1.0 + lane as f32);
                    e.mem.set_f32(shape + 0x30 + 4 * lane, 5.0 + lane as f32);
                }
            }
            vec![this, e.mem.alloc(0x50)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn factory_constructs_in_the_block_it_got() {
        Diff::new(entry!(0x00cc_d250, cylinder_shape::fn_00ccd250() -> u32))
            .hk()
            .setup(|e, _| {
                allocator_doubles(e);
                construction_doubles(e);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn factory_answers_zero_without_memory() {
        Diff::new(entry!(0x00cc_d250, cylinder_shape::fn_00ccd250() -> u32))
            .hk()
            .setup(|e, _| {
                e.register(HEAP_ALLOCATE, nothing);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_members_scales_unless_the_factor_is_exactly_one() {
        Diff::new(entry!(
            0x00cc_d2c0,
            cylinder_shape::bhk_cylinder_shape_copy_members(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(SHAPE_COPY_MEMBERS, nothing);
            let this = object_with_slot(e, 0x20, 0xb4, 0x0900_00b4);
            e.register(0x0900_00b4, |e, _| answer(e.mem.u32(0x0900_2000)));
            e.map(0x0900_2000, 4);
            let cinfo = e.mem.alloc(0x50);
            e.mem.set_u32(0x0900_2000, cinfo);
            let context = e.mem.alloc(0x20);
            match c.word(0) {
                0 => e.mem.set_f32(context + 0x10, 1.0),
                1 => e.mem.set_f32(context + 0x10, 3.0),
                _ => e.mem.set_u32(context + 0x10, 0x7fc0_0000),
            }
            vec![this, 0x55u32, context]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_swaps_the_cinfo_words_around_the_convex_save() {
        Diff::new(entry!(0x00cc_d3a0, cylinder_shape::fn_00ccd3a0(Ptr, u32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let cinfo = e.mem.alloc(0x50);
                for index in 0..8 {
                    e.mem.set_u32(cinfo + 0x10 + 4 * index, 0x1122_3344 + index);
                }
                e.mem.set_u32(cinfo + 0x30, 0x1122_3344);
                let this = object_with_slot(e, 0x20, 0xb4, 0x0900_00b4);
                e.mem.set_u32(this + 0xc, cinfo);
                e.register(0x0900_00b4, |e, _| answer(e.mem.u32(0x0900_2000)));
                e.map(0x0900_2000, 4);
                e.mem.set_u32(0x0900_2000, cinfo);
                e.register(SHAPE_SAVE_BINARY, |e, _| {
                    let cinfo = e.mem.u32(0x0900_2000);
                    let seen = e.mem.u32(cinfo + 0x10);
                    e.mem.set_u32(cinfo + 0x40, seen);
                    Ret::default()
                });
                let stream = e.mem.alloc(0x200);
                e.mem
                    .set_u8(stream + 0x1e4, if c.word(0) == 0 { 1 } else { 0 });
                vec![this, stream]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn create_clone_constructs_and_fills_through_slot_0xc4() {
        Diff::new(entry!(
            0x00cc_d460,
            cylinder_shape::bhk_cylinder_shape_create_clone(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            allocator_doubles(e);
            construction_doubles(e);
            let this = object_with_slot(e, 0x20, 0xc4, 0x0900_00c4);
            e.register(0x0900_00c4, nothing);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_builds_a_fresh_cinfo_once() {
        Diff::new(entry!(
            0x00cc_d520,
            cylinder_shape::bhk_cylinder_shape_create_cinfo(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            allocator_doubles(e);
            e.map(CINFO_WORD_CONSTANT, 4);
            e.mem.set_u32(CINFO_WORD_CONSTANT, 0x3dcc_cccd);
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(DEFAULT_VECTOR, |_, _| Ret::default());
            e.map(DEFAULT_VECTOR, 0x10);
            e.register(COPY_VECTOR, nothing);
            e.register(GET_CYLINDER_RADIUS, |_, _| Ret {
                st0: 1.0,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x14);
            if c.word(0) != 0 {
                let shape = e.mem.alloc(0x60);
                e.mem.set_u32(this + 8, shape);
            }
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_cylinder_and_hands_it_over() {
        Diff::new(entry!(
            0x00cc_d610,
            cylinder_shape::bhk_cylinder_shape_init(Ptr, u32, u32, f32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word, Input::F32])
        .setup(|e, c| {
            allocator_doubles(e);
            e.register(HKP_CYLINDER_CONSTRUCT, |_, a| answer(a[0] + 0x100));
            let this = object_with_slot(e, 0x20, 0x8c, 0x0900_008c);
            e.register(0x0900_008c, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            e.map(PADDING_RADIUS_CONSTANT, 4);
            e.mem.set_u32(PADDING_RADIUS_CONSTANT, 0x3d4c_cccd);
            vec![this, c.word(1), c.word(2), c.f32(3).to_bits()]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_display_geometry_hands_the_inner_object_to_slot_0xdc() {
        Diff::new(entry!(
            0x00cc_d6f0,
            cylinder_shape::bhk_cylinder_shape_build_display_geometry(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word])
        .setup(|e, c| {
            allocator_doubles(e);
            e.map(CINFO_WORD_CONSTANT, 4);
            e.mem.set_u32(CINFO_WORD_CONSTANT, 0x3dcc_cccd);
            e.map(DEFAULT_VECTOR, 0x10);
            // The Cinfo copy fills the fresh Cinfo from the shape.
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(COPY_VECTOR, |e, a| {
                for lane in 0..4 {
                    let word = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                Ret::default()
            });
            e.register(GET_CYLINDER_RADIUS, |_, _| Ret {
                st0: 4.0,
                ..Ret::default()
            });
            let display = e.mem.alloc(0x20);
            e.map(0x0900_3008, 4);
            e.mem.set_u32(0x0900_3008, display);
            e.register(DISPLAY_SHAPE_CONSTRUCT, |e, _| {
                answer(e.mem.u32(0x0900_3008))
            });
            let display_vtable = e.mem.alloc(0x40);
            e.mem.set_u32(display, display_vtable);
            e.mem.set_u32(display_vtable + 0x10, 0x0900_0010);
            e.register(0x0900_0010, nothing);
            e.mem.set_u32(display + 8, 0x3333);
            let this = object_with_slot(e, 0x20, 0xdc, 0x0900_00dc);
            e.register(0x0900_00dc, nothing);
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_ov2_passes_the_cinfo_vectors_and_radius_to_init() {
        Diff::new(entry!(
            0x00cc_d8c0,
            cylinder_shape::bhk_cylinder_shape_init_ov2(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            allocator_doubles(e);
            e.register(HKP_CYLINDER_CONSTRUCT, |_, a| answer(a[0] + 0x100));
            let this = object_with_slot(e, 0x20, 0x8c, 0x0900_008c);
            e.mem.set_u32(this + 0, e.mem.u32(this));
            e.register(0x0900_008c, nothing);
            e.register(REMOVE_REFERENCE, nothing);
            e.map(PADDING_RADIUS_CONSTANT, 4);
            e.mem.set_u32(PADDING_RADIUS_CONSTANT, 0x3d4c_cccd);
            // Slot 0xBC of the same vtable.
            let vtable = e.mem.u32(this);
            e.mem.set_u32(vtable + 0xbc, 0x0900_00bc);
            e.register(0x0900_00bc, nothing);
            let cinfo = e.mem.alloc(0x50);
            for index in 0..8 {
                e.mem.set_u32(cinfo + 0x10 + 4 * index, 0x100 + index);
            }
            e.mem.set_f32(cinfo + 0x30, 0.75);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_list_class_radius_and_both_points() {
        Diff::new(entry!(
            0x00cc_d960,
            cylinder_shape::bhk_cylinder_shape_get_viewer_strings(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            viewer_doubles(e);
            e.map(CLASS_TEXT, 4);
            e.set_global(CLASS_TEXT, 0x1111u32);
            e.map(0x010c_72bc, 4);
            e.mem.set_u32(0x010c_72bc, 0x3f80_0000);
            e.map(DEFAULT_VECTOR, 0x10);
            e.map(RADIUS_SCALE, 4);
            e.mem.set_f32(RADIUS_SCALE, 2.0);
            e.register(SPHERE_REP_STRINGS, nothing);
            e.register(NI_GET_VIEWER_STRING_FLOAT, |_, a| answer(0x9000 + a[1]));
            e.register(VECTOR_TO_POINT, |e, a| {
                let first = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], first);
                Ret::default()
            });
            e.register(NI_POINT3_GET_VIEWER_STRING, |e, a| {
                answer(0xa000 + e.mem.u32(a[0]) + a[1])
            });
            e.map(CYLINDER_RTTI, 4);
            e.mem.set_u32(CYLINDER_RTTI, 0x300);
            e.map(CINFO_WORD_CONSTANT, 4);
            e.mem.set_u32(CINFO_WORD_CONSTANT, 0x3dcc_cccd);
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(COPY_VECTOR, |e, a| {
                for lane in 0..4 {
                    let word = e.mem.u32(a[1] + 4 * lane);
                    e.mem.set_u32(a[0] + 4 * lane, word);
                }
                Ret::default()
            });
            e.register(GET_CYLINDER_RADIUS, |_, _| Ret {
                st0: 6.0,
                ..Ret::default()
            });
            let this = e.mem.alloc(0x14);
            if c.word(0) != 0 {
                let shape = e.mem.alloc(0x60);
                e.mem.set_u32(this + 8, shape);
            }
            let strings = strings_header(e, 0, 3, 2);
            vec![this, strings]
        })
        .run()
        .assert_same();
    }
}

mod convex_list_shape {
    use super::*;
    use engine_typed::havok::convex_list_shape as list;

    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const POOL_RELEASE: u32 = 0x00aa_4060;
    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
    const SHAPE_LINK: u32 = 0x00c8_4e50;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const STREAM_GET_LINK_COUNT: u32 = 0x00a6_3460;
    const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
    const HK_LIST_CONSTRUCT: u32 = 0x00d5_e750;
    const HK_LIST_FLAG: u32 = 0x00d5_e0c0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const VIEWER_STRING: u32 = 0x00a7_d330;
    const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const FORMAT_TEXT: u32 = 0x0040_6d00;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const RADIUS_SCALE: u32 = 0x011b_15c0;
    const CLASS_TEXT: u32 = 0x0126_86c4;
    const COUNT_CONVEX_LIST: u32 = 0x0126_86c0;
    const COUNT_CONVEX: u32 = 0x0126_8250;

    // The shape's own slots and the doubles they answer.
    const SLOT_B4: u32 = 0x0900_0100;
    const SLOT_A8: u32 = 0x0900_0101;
    const SLOT_C4: u32 = 0x0900_0102;
    const SLOT_8C: u32 = 0x0900_0103;
    const SLOT_BC: u32 = 0x0900_0104;
    const EMBEDDED_COUNT: u32 = 0x0900_0110;
    const EMBEDDED_FIRST: u32 = 0x0900_0111;
    const EMBEDDED_STEP: u32 = 0x0900_0112;
    const CHILD_DELETE: u32 = 0x0900_0120;
    const CHILD_CLONE: u32 = 0x0900_0121;
    const CHILD_REGISTER: u32 = 0x0900_0122;
    const CHILD_SHARE: u32 = 0x0900_0123;
    const CHILD_DISPLAY: u32 = 0x0900_0124;

    /// The thread's scope word set to a recognisable value, so its restore is visible.
    fn mark_scope(e: &mut Engine) {
        let word = scope_word(e);
        e.mem.set_u32(word, 0x77);
    }

    /// The memory router's allocator (slot 4 allocates, slot `0x10` records a free).
    fn install_allocator(e: &mut Engine) -> u32 {
        let allocator = object_with_slots(
            e,
            0x40,
            &[
                (4, 0x0900_0200),
                (0xc, 0x0900_0202),
                (0x10, 0x0900_0201),
                (0x14, 0x0900_0203),
            ],
        );
        e.register(0x0900_0200, |e, a| answer(e.mem.alloc(a[1])));
        // The reallocation and allocation slots write back what they granted.
        e.register(0x0900_0202, |e, a| {
            let granted = e.mem.u32(a[1]) + 16;
            e.mem.set_u32(a[1], granted);
            answer(e.mem.alloc(granted))
        });
        e.register(0x0900_0203, |e, a| {
            let granted = e.mem.u32(a[3]) + 16;
            e.mem.set_u32(a[3], granted);
            answer(e.mem.alloc(granted))
        });
        e.register(0x0900_0201, nothing);
        e.register(0x00ec_44d0, nothing);
        let router = e.mem.alloc(0x40);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
        allocator
    }

    /// A convex list shape with `count` children. The list's embedded object (at
    /// `list + 0x14`) answers `count` (kept at `list + 0x34`) from slot 4 and steps a token
    /// in slots 8 and `0xC`; each child has its slots `0xD0`, `0xD4`, `0x54`, `0x48` and
    /// `0x04` set to recording doubles. Returns `(this, list, hk children)`.
    fn shape(e: &mut Engine, count: u32) -> (u32, u32, Vec<u32>) {
        let this = object_with_slots(
            e,
            0x100,
            &[
                (0xb4, SLOT_B4),
                (0xa8, SLOT_A8),
                (0xc4, SLOT_C4),
                (0x8c, SLOT_8C),
                (0xbc, SLOT_BC),
            ],
        );
        let list = e.mem.alloc(0x80);
        let embedded = object_with_slots(
            e,
            0x40,
            &[
                (4, EMBEDDED_COUNT),
                (8, EMBEDDED_FIRST),
                (0xc, EMBEDDED_STEP),
            ],
        );
        e.mem.set_u32(list + 0x14, e.mem.u32(embedded));
        e.mem.set_u32(list + 0x34, count);
        e.mem.set_u32(this + 8, list);
        let mut children = vec![];
        // One word past the children: QSubMaterial's boundary read (index == count)
        // compares it.
        let wrappers = e.mem.alloc(4 * count.max(1) + 4);
        for i in 0..count {
            let child = object_with_slots(
                e,
                0x60,
                &[
                    (4, CHILD_DELETE),
                    (0x48, CHILD_CLONE),
                    (0x54, CHILD_REGISTER),
                    (0xd0, CHILD_SHARE),
                    (0xd4, CHILD_DISPLAY),
                ],
            );
            e.mem.set_u32(child + 0x10, 0x100 + i);
            let wrapper = e.mem.alloc(0x20);
            e.mem.set_u32(wrapper + 8, child);
            e.mem.set_u32(wrappers + 4 * i, wrapper);
            children.push(child);
        }
        e.mem.set_u32(list + 0x44, wrappers);
        e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
        e.register(SLOT_A8, |_, _| answer(9));
        e.register(SLOT_C4, nothing);
        e.register(SLOT_8C, nothing);
        e.register(SLOT_BC, nothing);
        e.register(EMBEDDED_COUNT, |e, a| answer(e.mem.u32(a[0] + 0x20)));
        e.register(EMBEDDED_FIRST, |_, _| answer(100));
        e.register(EMBEDDED_STEP, |_, a| answer(a[1] + 1));
        e.register(CHILD_DELETE, nothing);
        e.register(CHILD_REGISTER, nothing);
        e.register(CHILD_DISPLAY, nothing);
        e.register(CHILD_CLONE, |e, a| answer(e.mem.u32(a[0] + 0x30)));
        e.register(CHILD_SHARE, |e, _| answer(e.mem.u32(0x0900_2100)));
        e.map(0x0900_2100, 4);
        e.mem.set_u32(0x0900_2100, 0);
        (this, list, children)
    }

    #[test]
    fn q_cinfo_size_is_0x1c() {
        Diff::new(entry!(0x00cc_7d80, list::fn_00cc7d80() -> u32))
            .hk()
            .run()
            .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00cc_f7b0,
            list::bhk_convex_list_shape_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_counts_down_and_destructs_the_convex_base() {
        Diff::new(entry!(
            0x00cc_f740,
            list::bhk_convex_list_shape_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT_CONVEX_LIST, 4);
            e.set_global(COUNT_CONVEX_LIST, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_counts_every_class_on_the_way_down() {
        Diff::new(entry!(0x00cc_f7c0, list::fn_00ccf7c0(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(BASE_CONSTRUCT, nothing);
                for counter in [0x0126_80f8u32, 0x0126_8274, 0x0126_8250, COUNT_CONVEX_LIST] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn supporting_vertex_forward_the_words_to_the_list() {
        Diff::new((0x00cc_f810, list::get_supporting_vertex_entry as AbiFn))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Word, Input::Word])
            .setup(|e, c| {
                let (this, list, _) = shape(e, 0);
                let owner = object_with_slots(e, 0x100, &[(0x38, 0x0900_0131)]);
                e.mem.set_u32(list, e.mem.u32(owner));
                e.register(0x0900_0131, |_, a| {
                    answer(a.iter().fold(0u32, |sum, w| sum.wrapping_add(*w)))
                });
                vec![if c.word(0) == 0 { this } else { 0 }, c.word(1), c.word(2)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn convert_vertex_ids_forward_the_words_to_the_list() {
        Diff::new((
            0x00cc_f830,
            list::convert_vertex_ids_to_vertices_entry as AbiFn,
        ))
        .hk()
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            let (this, list, _) = shape(e, 0);
            let owner = object_with_slots(e, 0x100, &[(0x3c, 0x0900_0132)]);
            e.mem.set_u32(list, e.mem.u32(owner));
            e.register(0x0900_0132, |_, a| {
                answer(a.iter().fold(0u32, |sum, w| sum.wrapping_add(*w)))
            });
            vec![
                if c.word(0) == 0 { this } else { 0 },
                c.word(1),
                c.word(2),
                c.word(3),
            ]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn first_vertex_forwards_the_word_to_the_list() {
        Diff::new((0x00cc_f850, list::get_first_vertex_entry as AbiFn))
            .hk()
            .inputs(&[Input::Of(&[0]), Input::Word])
            .setup(|e, c| {
                let (this, list, _) = shape(e, 0);
                let owner = object_with_slots(e, 0x100, &[(0x34, 0x0900_0130)]);
                e.mem.set_u32(list, e.mem.u32(owner));
                e.register(0x0900_0130, |_, a| {
                    answer(a.iter().fold(0u32, |sum, w| sum.wrapping_add(*w)))
                });
                vec![if c.word(0) == 0 { this } else { 0 }, c.word(1)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00cc_f870,
            list::bhk_convex_list_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(COUNT_CONVEX_LIST, 4);
            e.set_global(COUNT_CONVEX_LIST, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn allocate_and_construct_makes_a_0x14_byte_shape() {
        Diff::new(entry!(0x00cc_f890, list::fn_00ccf890() -> Ptr))
            .hk()
            .translation_calls_plainly(&[0x00cc_f7c0])
            .setup(|e, _| {
                e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
                e.register(BASE_CONSTRUCT, nothing);
                for counter in [0x0126_80f8u32, 0x0126_8274, 0x0126_8250, COUNT_CONVEX_LIST] {
                    e.map(counter, 4);
                    e.set_global(counter, 10u32);
                }
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_members_clones_the_children_that_are_not_shared() {
        Diff::new(entry!(
            0x00cc_f900,
            list::bhk_convex_list_shape_copy_members(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Word, Input::Word, Input::Word])
        .setup(|e, c| {
            e.register(SHAPE_COPY_MEMBERS, nothing);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4)]);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, cinfo);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 0x10, data);
            e.mem.set_u32(cinfo + 0x14, 2);
            for i in 0..2 {
                let child = object_with_slots(e, 0x60, &[(0xd0, 0x0900_0300), (0x48, 0x0900_0301)]);
                let clone_block = e.mem.alloc(0x20);
                e.mem.set_u32(child + 0x30, clone_block);
                e.mem
                    .set_u32(child + 0x34, if c.word(0) == 0 { 0 } else { 1 });
                let wrapper = e.mem.alloc(0x20);
                e.mem.set_u32(wrapper + 8, child);
                e.mem.set_u32(data + 4 * i, wrapper);
            }
            // One child slot is null.
            if c.word(1) == 0 {
                e.mem.set_u32(data + 4, 0);
            }
            e.register(0x0900_0300, |e, a| answer(e.mem.u32(a[0] + 0x34)));
            e.register(0x0900_0301, |e, a| answer(e.mem.u32(a[0] + 0x30)));
            vec![this, c.word(2), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_streamables_registers_each_child_then_the_base() {
        Diff::new(entry!(
            0x00cc_f990,
            list::bhk_convex_list_shape_register_streamables(Ptr, u32) -> u8
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let (this, _, _) = shape(e, c.word(0) % 3);
            e.register(REGISTER_STREAMABLES, |_, _| answer(0x101));
            vec![this, 0x6000u32]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reference_children_raises_every_count_last_to_first() {
        Diff::new(entry!(0x00cc_fa00, list::fn_00ccfa00(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let (this, _, _) = shape(e, c.word(0));
                e.register(INTERLOCKED_INCREMENT, nothing);
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn can_share_ands_the_children_answers() {
        Diff::new(entry!(
            0x00cc_fa50,
            list::bhk_convex_list_shape_can_share(Ptr, u32) -> u8
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            let (this, _, _) = shape(e, 2);
            e.register(SHAPE_CAN_SHARE, |_, a| answer(a[1]));
            e.mem.set_u32(0x0900_2100, u32::from(c.word(0) != 0));
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_display_geometry_calls_every_child() {
        Diff::new(entry!(
            0x00cc_fad0,
            list::bhk_convex_list_shape_build_display_geometry(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word, Input::Word])
        .setup(|e, c| {
            let (this, _, _) = shape(e, c.word(0));
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn q_sub_material_takes_the_child_or_own_material() {
        Diff::new(entry!(
            0x00cc_fb40,
            list::bhk_convex_list_shape_q_sub_material(Ptr, u32) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
        .setup(|e, c| {
            let (this, list, _) = shape(e, c.word(0));
            e.mem.set_u32(this + 0x10, 0x1234_0027);
            // The word at the count's index: index == count still reads it (the check is
            // `<=`), so its child's material must be the one answered then.
            let wrappers = e.mem.u32(list + 0x44);
            let child = object_with_slots(e, 0x60, &[]);
            e.mem.set_u32(child + 0x10, 0xabcd_0099);
            let wrapper = e.mem.alloc(0x20);
            e.mem.set_u32(wrapper + 8, child);
            e.mem.set_u32(wrappers + 4 * c.word(0), wrapper);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_brackets_the_new_shape_with_the_lock() {
        Diff::new(entry!(
            0x00cc_fba0,
            list::bhk_convex_list_shape_create_clone(Ptr, u32) -> Ptr
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_f7c0])
        .inputs(&[Input::Word])
        .setup(|e, c| {
            mark_scope(e);
            e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
            e.register(BASE_CONSTRUCT, nothing);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            for counter in [0x0126_80f8u32, 0x0126_8274, 0x0126_8250, COUNT_CONVEX_LIST] {
                e.map(counter, 4);
                e.set_global(counter, 10u32);
            }
            e.register(SLOT_C4, nothing);
            let this = object_with_slots(e, 0x100, &[(0xc4, SLOT_C4)]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_list_and_hands_it_over() {
        Diff::new(entry!(
            0x00cc_fc60,
            list::bhk_convex_list_shape_init(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            mark_scope(e);
            let allocator = install_allocator(e);
            let _ = allocator;
            e.register(HK_LIST_CONSTRUCT, |_, a| answer(a[0] + 0x100));
            e.register(REMOVE_REFERENCE, nothing);
            e.register(SLOT_8C, nothing);
            e.register(SLOT_BC, nothing);
            let this = object_with_slots(e, 0x100, &[(0x8c, SLOT_8C), (0xbc, SLOT_BC)]);
            let cinfo = e.mem.alloc(0x40);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 0x10, data);
            e.mem.set_u32(cinfo + 0x14, 2);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_children_lowers_every_count_last_to_first() {
        Diff::new(entry!(0x00cc_fd40, list::fn_00ccfd40(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let (this, _, _) = shape(e, c.word(0));
                e.register(INTERLOCKED_DECREMENT, |_, _| answer(0));
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn link_references_or_releases_then_links_the_base() {
        Diff::new(entry!(
            0x00cc_fe20,
            list::bhk_convex_list_shape_link(Ptr, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_fa00, 0x00cc_fd40])
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            let (this, _, _) = shape(e, 2);
            e.register(INTERLOCKED_INCREMENT, nothing);
            e.register(INTERLOCKED_DECREMENT, |_, _| answer(0));
            e.register(SHAPE_LINK, nothing);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_cinfo_fills_the_radius_flag_and_child_array() {
        Diff::new(entry!(
            0x00cc_fe50,
            list::bhk_convex_list_shape_copy_cinfo(Ptr, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_fb70])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            mark_scope(e);
            install_allocator(e);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.register(SHAPE_COPY_CINFO, nothing);
            e.map(0x0900_2101, 4);
            e.mem.set_u32(0x0900_2101, c.word(0));
            e.register(HK_LIST_FLAG, |e, _| answer(e.mem.u32(0x0900_2101)));
            let (this, list, _) = shape(e, c.word(1) % 3);
            e.mem.set_u32(list + 0x18, 0x4000_0001);
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(cinfo + 0x18, 0x8000_0008);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(cinfo + 0x10, data);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_builds_a_fresh_cinfo_once() {
        Diff::new(entry!(
            0x00cc_ffd0,
            list::bhk_convex_list_shape_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            mark_scope(e);
            install_allocator(e);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.register(POOL_ALLOCATE, |e, a| answer(e.mem.alloc(a[1])));
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(HK_LIST_FLAG, |_, _| answer(1));
            let (this, list, _) = shape(e, if c.word(0) == 0 { 0 } else { 2 });
            e.mem.set_u32(list + 0x18, 0x4000_0001);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 0xc, 0);
            }
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_reads_the_ids_swaps_and_reads_the_fields() {
        Diff::new(entry!(
            0x00cd_00a0,
            list::bhk_convex_list_shape_load_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(STREAM_READ_LINK_IDS, nothing);
            e.register(SHAPE_LOAD_BINARY, nothing);
            e.register(SWAP_HK_ARRAY, nothing);
            let cinfo = e.mem.alloc(0x40);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4), (0xa8, SLOT_A8)]);
            e.mem.set_u32(this + 0xc, cinfo);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(SLOT_A8, |_, _| answer(9));
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e5, if c.word(0) == 0 { 1 } else { 0 });
            let reader = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x24c, reader);
            e.mem.set_u32(reader + 8, 0x0900_0400);
            e.register(0x0900_0400, |e, a| {
                // Copies the buffer's first byte as a record of what was passed.
                let value = e.mem.u32(a[1]);
                e.mem.set_u32(a[3], value);
                answer(a[2])
            });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_rebuilds_the_child_array() {
        Diff::new(entry!(
            0x00cd_0170,
            list::bhk_convex_list_shape_link_object(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            mark_scope(e);
            install_allocator(e);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4)]);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, cinfo);
            let data = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 0x10, data);
            e.mem.set_u32(cinfo + 0x14, 1);
            e.mem.set_u32(cinfo + 0x18, 0x8000_0002);
            e.register(STREAM_GET_LINK_COUNT, |_, _| answer(3));
            e.register(STREAM_GET_OBJECT_FROM_LINK_ID, |e, _| {
                answer(e.mem.alloc(0x20))
            });
            e.register(SHAPE_LINK_OBJECT, nothing);
            let stream = e.mem.alloc(0x40);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_writes_the_children_and_the_fields() {
        Diff::new(entry!(
            0x00cd_02d0,
            list::bhk_convex_list_shape_save_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            install_allocator(e);
            e.register(SWAP_HK_ARRAY, nothing);
            e.register(SHAPE_SAVE_BINARY, nothing);
            let (this, _, _) = shape(e, 2);
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, cinfo);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(cinfo + 0x10, array);
            e.mem.set_u32(cinfo + 0x14, 2);
            e.mem.set_u32(cinfo + 0x18, 0x8000_0002);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(array, entry);
            let stream = e.mem.alloc(0x300);
            let writer = e.mem.alloc(0x20);
            e.mem.set_u32(stream + 0x250, writer);
            e.mem.set_u32(writer + 0xc, 0x0900_0500);
            e.register(0x0900_0500, |_, a| answer(a[2]));
            e.mem
                .set_u8(stream + 0x1e4, if c.word(0) == 0 { 1 } else { 0 });
            e.mem.set_u32(stream + 0x30, 0);
            let stream_vtable = e.mem.alloc(0x100);
            e.mem.set_u32(stream, stream_vtable);
            e.mem.set_u32(stream_vtable + 0x30, 0x0900_0501);
            e.register(0x0900_0501, nothing);
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn viewer_strings_add_the_class_text_and_the_child_count() {
        Diff::new(entry!(
            0x00cd_0480,
            list::bhk_convex_list_shape_get_viewer_strings(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            mark_scope(e);
            e.map(CLASS_TEXT, 4);
            e.set_global(CLASS_TEXT, 0x1111u32);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.map(RADIUS_SCALE, 4);
            e.mem.set_f32(RADIUS_SCALE, 2.0);
            e.register(SPHERE_REP_STRINGS, nothing);
            e.register(VIEWER_STRING, |_, a| answer(a[0] + 1));
            e.register(VIEWER_STRING_INT, |_, a| answer(a[1] + 0x9000));
            e.register(VIEWER_STRING_FLOAT, |_, a| answer(a[1]));
            e.register(FORMAT_TEXT, nothing);
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let (this, _, _) = shape(e, c.word(0));
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 1);
            e.mem.set_u16(list + 0xe, 2);
            vec![this, list]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn kill_cinfo_releases_the_arrays_and_the_block() {
        Diff::new(entry!(
            0x00cd_05e0,
            list::bhk_convex_list_shape_kill_cinfo(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .translation_calls_plainly(&[0x00cc_e290])
        .setup(|e, c| {
            mark_scope(e);
            install_allocator(e);
            e.register(POOL_RELEASE, nothing);
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let cinfo = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0xc, cinfo);
                let data = e.mem.alloc(0x10);
                e.mem.set_u32(cinfo + 0x10, data);
                e.mem.set_u32(cinfo + 0x14, 1);
                e.mem
                    .set_u32(cinfo + 0x18, if c.word(1) == 0 { 0x8000_0001 } else { 1 });
            }
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }
}

mod convex_transform_shape {
    use super::*;
    use engine_typed::havok::convex_transform_shape as tf;

    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
    const SHAPE_LINK: u32 = 0x00c8_4e50;
    const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
    const REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
    const STREAM_UNNAMED_READ: u32 = 0x00a6_45b0;
    const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
    const ENDIAN: u32 = 0x00c8_c020;
    const MATRIX_TO_ROTATION: u32 = 0x0062_4b10;
    const COPY_POINT: u32 = 0x0045_8620;
    const HK_TRANSFORM_CONSTRUCT: u32 = 0x00d5_d7a0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
    const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
    const SET_NAME: u32 = 0x00a5_b950;
    const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
    const VIEWER_STRING: u32 = 0x00a7_d330;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const POINT3_VIEWER_STRING: u32 = 0x00a5_9af0;
    const MATRIX3_VIEWER_STRING: u32 = 0x00a5_98f0;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const COUNT_CONVEX_TRANSFORM: u32 = 0x0126_86ac;
    const COUNT_CONVEX: u32 = 0x0126_8250;
    const CLASS_TEXT: u32 = 0x0126_86b0;
    const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const SLOT_B4: u32 = 0x0900_0100;
    const SLOT_C4: u32 = 0x0900_0102;
    const SLOT_A8: u32 = 0x0900_0101;
    const SLOT_8C: u32 = 0x0900_0103;
    const SLOT_BC: u32 = 0x0900_0104;
    const SLOT_DC: u32 = 0x0900_0105;

    /// A transform shape with the slots it uses, wrapping `child`; returns
    /// `(this, havok shape, child wrapper)`.
    fn transform_shape(e: &mut Engine, child: u32) -> (u32, u32, u32) {
        let this = object_with_slots(
            e,
            0x100,
            &[
                (0xb4, SLOT_B4),
                (0xa8, SLOT_A8),
                (0xc4, SLOT_C4),
                (0x8c, SLOT_8C),
                (0xbc, SLOT_BC),
                (0xdc, SLOT_DC),
            ],
        );
        let havok = e.mem.alloc(0x80);
        let wrapper = e.mem.alloc(0x20);
        e.mem.set_u32(wrapper + 8, child);
        e.mem.set_u32(havok + 0x18, wrapper);
        e.mem.set_u32(this + 8, havok);
        e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
        e.register(SLOT_A8, |_, _| answer(9));
        e.register(SLOT_C4, nothing);
        e.register(SLOT_8C, nothing);
        e.register(SLOT_BC, nothing);
        e.register(SLOT_DC, nothing);
        (this, havok, wrapper)
    }

    fn counters(e: &mut Engine) {
        for counter in [
            0x0126_80f8u32,
            0x0126_8274,
            0x0126_8250,
            COUNT_CONVEX_TRANSFORM,
        ] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }

    #[test]
    fn q_cinfo_size_is_0x50() {
        Diff::new(entry!(
            0x00cc_e980,
            tf::bhk_convex_transform_shape_q_cinfo_size() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00cc_e970,
            tf::bhk_convex_transform_shape_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_counts_down_and_destructs_the_convex_base() {
        Diff::new(entry!(
            0x00cc_e900,
            tf::bhk_convex_transform_shape_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT_CONVEX_TRANSFORM, 4);
            e.set_global(COUNT_CONVEX_TRANSFORM, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_counts_every_class_on_the_way_down() {
        Diff::new(entry!(0x00cc_e990, tf::fn_00cce990(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(BASE_CONSTRUCT, nothing);
                counters(e);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_cinfo_copies_the_child_wrapper_and_the_transform() {
        Diff::new(entry!(
            0x00cc_ea00,
            tf::bhk_convex_transform_shape_copy_cinfo(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.map(DEFAULT_TRANSFORM, 0x40);
            e.mem.set_u32(DEFAULT_TRANSFORM, 0xd0d0);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.register(SHAPE_COPY_CINFO, nothing);
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let havok = e.mem.alloc(0x80);
                let wrapper = e.mem.alloc(0x20);
                e.mem.set_u32(havok + 0x18, wrapper);
                e.mem.set_u32(havok + 0x10, 0x3f00_0000);
                for i in 0..16 {
                    e.mem.set_u32(havok + 0x20 + 4 * i, 0x100 + i);
                }
                e.mem.set_u32(this + 8, havok);
            }
            vec![this, e.mem.alloc(0x60)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn allocate_and_construct_makes_a_0x14_byte_shape() {
        Diff::new(entry!(0x00cc_ea70, tf::fn_00ccea70() -> Ptr))
            .hk()
            .translation_calls_plainly(&[0x00cc_e990])
            .setup(|e, _| {
                e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
                e.register(BASE_CONSTRUCT, nothing);
                counters(e);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_members_clones_the_child_or_scales_the_translation_row() {
        Diff::new(entry!(
            0x00cc_eae0,
            tf::bhk_convex_transform_shape_copy_members(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(SHAPE_COPY_MEMBERS, nothing);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4)]);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let child = object_with_slots(e, 0x60, &[(0xd0, 0x0900_0300), (0x48, 0x0900_0301)]);
            let wrapper = e.mem.alloc(0x20);
            e.mem.set_u32(wrapper + 8, child);
            e.mem.set_u32(cinfo + 8, wrapper);
            let clone = e.mem.alloc(0x20);
            e.mem.set_u32(child + 0x38, clone);
            e.mem.set_u32(child + 0x34, c.word(0) % 2);
            for (i, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
                e.mem.set_u32(cinfo + 0x40 + 4 * i as u32, value.to_bits());
            }
            e.register(0x0900_0300, |e, a| answer(e.mem.u32(a[0] + 0x34)));
            e.register(0x0900_0301, |e, a| answer(e.mem.u32(a[0] + 0x38)));
            let process = e.mem.alloc(0x40);
            match c.word(0) {
                0 => e.mem.set_f32(process + 0x10, 1.0),
                1 => e.mem.set_f32(process + 0x10, 2.0),
                2 => e.mem.set_u32(process + 0x10, 0x7f80_0001),
                // Both operands NaN: the destination's (the scale) comes out first.
                _ => {
                    e.mem.set_u32(process + 0x10, 0x7f80_0001);
                    e.mem.set_u32(cinfo + 0x40, 0x7f80_0002);
                }
            }
            vec![this, 0x9999u32, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_clears_the_child_and_swaps_unless_the_stream_byte_is_one() {
        Diff::new(entry!(
            0x00cc_eb90,
            tf::bhk_convex_transform_shape_load_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(STREAM_UNNAMED_READ, nothing);
            e.register(SHAPE_LOAD_BINARY, nothing);
            e.register(ENDIAN, nothing);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4)]);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e5, if c.word(0) == 0 { 1 } else { 0 });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn save_binary_hands_over_the_child_and_swaps_around_the_base_save() {
        Diff::new(entry!(
            0x00cc_ec00,
            tf::bhk_convex_transform_shape_save_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(ENDIAN, nothing);
            e.register(SHAPE_SAVE_BINARY, nothing);
            let zero = e.mem.alloc(0);
            let (this, _, _) = transform_shape(e, zero);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            let stream = e.mem.alloc(0x300);
            let vtable = e.mem.alloc(0x100);
            e.mem.set_u32(stream, vtable);
            e.mem.set_u32(vtable + 0x30, 0x0900_0500);
            e.register(0x0900_0500, nothing);
            e.mem
                .set_u8(stream + 0x1e4, if c.word(0) == 0 { 1 } else { 0 });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn link_object_takes_the_havok_object_of_the_linked_object() {
        Diff::new(entry!(
            0x00cc_ecc0,
            tf::bhk_convex_transform_shape_link_object(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(SHAPE_LINK_OBJECT, nothing);
            let (this, _, _) = transform_shape(e, 0);
            let linked = e.mem.alloc(0x20);
            e.mem.set_u32(linked + 8, 0xbee);
            e.map(0x0900_2100, 4);
            e.mem
                .set_u32(0x0900_2100, if c.word(0) == 0 { 0 } else { linked });
            e.register_double(STREAM_GET_OBJECT_FROM_LINK_ID, |e, _| {
                answer(e.mem.u32(0x0900_2100))
            });
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(this + 0xc, cinfo);
            vec![this, 0x5000u32]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn register_streamables_registers_the_child_then_the_base() {
        Diff::new(entry!(
            0x00cc_ed20,
            tf::bhk_convex_transform_shape_register_streamables(Ptr, u32) -> u8
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(REGISTER_STREAMABLES, |_, _| answer(0x101));
            let child = object_with_slots(e, 0x40, &[(0x54, 0x0900_0160)]);
            e.register(0x0900_0160, nothing);
            let (this, _, _) = transform_shape(e, if c.word(0) == 0 { 0 } else { child });
            vec![this, 0x6000u32]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn can_share_asks_the_child_only_while_the_base_agrees() {
        Diff::new(entry!(
            0x00cc_ed60,
            tf::bhk_convex_transform_shape_can_share(Ptr, u32) -> u8
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(SHAPE_CAN_SHARE, |_, a| answer(a[1]));
            let child = object_with_slots(e, 0x40, &[(0xd0, 0x0900_0170)]);
            e.register(0x0900_0170, |e, _| answer(e.mem.u32(0x0900_2101)));
            e.map(0x0900_2101, 4);
            e.mem.set_u32(0x0900_2101, c.word(0));
            let (this, _, _) = transform_shape(e, child);
            vec![this, c.word(0) % 2]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_brackets_the_new_shape_with_the_clone_lock() {
        Diff::new(entry!(
            0x00cc_eda0,
            tf::bhk_convex_transform_shape_create_clone(Ptr, u32) -> Ptr
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_ea70, 0x00cc_e990])
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
            e.register(BASE_CONSTRUCT, nothing);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            counters(e);
            e.register(SLOT_C4, nothing);
            let this = object_with_slots(e, 0x100, &[(0xc4, SLOT_C4)]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_builds_an_aligned_identity_cinfo_once() {
        Diff::new(entry!(
            0x00cc_ee60,
            tf::bhk_convex_transform_shape_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_ea00])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x7f80_0001);
            e.map(DEFAULT_TRANSFORM, 0x40);
            e.register(SHAPE_COPY_CINFO, nothing);
            e.register(POOL_ALLOCATE, |e, a| answer(e.mem.alloc(a[1])));
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let havok = e.mem.alloc(0x80);
                let wrapper = e.mem.alloc(0x20);
                e.mem.set_u32(havok + 0x18, wrapper);
                e.mem.set_u32(this + 8, havok);
            }
            let created = e.mem.alloc(8);
            e.mem.set_u8(created, 9);
            vec![this, created]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_shape_and_takes_the_child_material() {
        Diff::new(entry!(
            0x00cc_ef50,
            tf::bhk_convex_transform_shape_init(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            let router = e.mem.alloc(0x40);
            let allocator = object_with_slots(e, 0x20, &[(4, 0x0900_0200)]);
            e.mem.set_u32(router + 0x10, allocator);
            route_memory(e, router);
            e.register(0x0900_0200, |e, a| answer(e.mem.alloc(a[1])));
            e.register(HK_TRANSFORM_CONSTRUCT, |_, a| answer(a[0]));
            e.register(REMOVE_REFERENCE, nothing);
            let child = e.mem.alloc(0x40);
            e.mem.set_u32(child + 0x10, 0x23);
            let (this, _, _) = transform_shape(e, child);
            let cinfo = e.mem.alloc(0x60);
            e.mem.set_u32(cinfo + 8, 0xc41d);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_lowers_the_count_and_destroys_the_child_at_zero() {
        Diff::new(entry!(0x00cc_f060, tf::fn_00ccf060(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
            .setup(|e, c| {
                let word = scope_word(e);
                e.mem.set_u32(word, 0x77);
                e.map(0x0900_2100, 4);
                e.mem.set_u32(0x0900_2100, c.word(0));
                e.register(INTERLOCKED_DECREMENT, |e, _| answer(e.mem.u32(0x0900_2100)));
                let child = object_with_slots(e, 0x40, &[(4, 0x0900_0180)]);
                e.register(0x0900_0180, nothing);
                let (this, _, _) = transform_shape(e, if c.word(1) == 0 { 0 } else { child });
                vec![this]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn link_references_or_releases_the_child_then_the_base_link() {
        Diff::new(entry!(
            0x00cc_f100,
            tf::bhk_convex_transform_shape_link(Ptr, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_f060])
        .inputs(&[Input::Of(&[0, 1, 0x100])])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.register(INTERLOCKED_INCREMENT, nothing);
            e.register(INTERLOCKED_DECREMENT, |_, _| answer(1));
            e.register(SHAPE_LINK, nothing);
            let child = object_with_slots(e, 0x40, &[(4, 0x0900_0180)]);
            e.register(0x0900_0180, nothing);
            let (this, _, _) = transform_shape(e, child);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn build_display_geometry_attaches_a_named_node_with_the_transform() {
        Diff::new(entry!(
            0x00cc_f150,
            tf::bhk_convex_transform_shape_build_display_geometry(Ptr, u32, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.map(DEFAULT_TRANSFORM, 0x40);
            e.mem.set_u32(DEFAULT_TRANSFORM, 0xbbbb);
            e.map(EMPTY_FIXED_STRING, 4);
            e.mem.set_u32(EMPTY_FIXED_STRING, 0x1234);
            e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
            e.register(NODE_CONSTRUCT, |_, a| answer(a[0]));
            e.register(FIXED_STRING_CREATE, |_, _| answer(0x4000));
            e.register(SET_NAME, nothing);
            e.register(INTERLOCKED_DECREMENT, nothing);
            e.register(MATRIX_TO_ROTATION, |e, a| {
                let first = e.mem.u32(a[1]);
                e.mem.set_u32(a[0], first);
                Ret::default()
            });
            e.register(COPY_POINT, |e, a| {
                for i in 0..3 {
                    e.mem.set_u32(a[0] + 4 * i, 0x200 + i);
                }
                Ret::default()
            });
            let parent = object_with_slots(e, 0x100, &[(0xdc, 0x0900_0190)]);
            e.register(0x0900_0190, nothing);
            let child = object_with_slots(e, 0x40, &[(0xd4, 0x0900_0191)]);
            e.register(0x0900_0191, nothing);
            let (this, _, _) = transform_shape(e, child);
            vec![this, parent, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_viewer_strings_adds_the_class_text_position_and_rotation() {
        Diff::new(entry!(
            0x00cc_f350,
            tf::bhk_convex_transform_shape_get_viewer_strings(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.map(CLASS_TEXT, 4);
            e.set_global(CLASS_TEXT, 0x1111u32);
            e.map(DEFAULT_TRANSFORM, 0x40);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.map(0x011b_15c0, 4);
            e.mem.set_f32(0x011b_15c0, 2.0);
            e.register(SPHERE_REP_STRINGS, nothing);
            e.register(VIEWER_STRING, |_, a| answer(a[0] + 1));
            e.register(VIEWER_STRING_FLOAT, |_, a| answer(a[1]));
            e.register(MATRIX_TO_ROTATION, nothing);
            e.register(COPY_POINT, nothing);
            e.register(POINT3_VIEWER_STRING, |_, a| answer(a[1]));
            e.register(MATRIX3_VIEWER_STRING, |_, a| answer(a[1]));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let child = object_with_slots(e, 0x40, &[(0x60, 0x0900_01a0)]);
            e.register(0x0900_01a0, nothing);
            let (this, _, _) = transform_shape(e, if c.word(0) == 0 { child } else { 0 });
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 2);
            e.mem.set_u16(list + 0xe, 1);
            vec![this, list]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00cc_e9e0,
            tf::bhk_convex_transform_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(COUNT_CONVEX_TRANSFORM, 4);
            e.set_global(COUNT_CONVEX_TRANSFORM, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(0)]
        })
        .run()
        .assert_same();
    }
}

mod convex_vertices_shape {
    use super::*;
    use engine_typed::havok::convex_vertices_shape as cv;

    const OPERATOR_NEW: u32 = 0x00aa_13e0;
    const POOL_ALLOCATE: u32 = 0x00aa_3e40;
    const POOL_RELEASE: u32 = 0x00aa_4060;
    const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
    const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
    const CLONE_LOCK: u32 = 0x00c8_76f0;
    const CLONE_UNLOCK: u32 = 0x00c8_7700;
    const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
    const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
    const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
    const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
    const SPHERE_REP_DESTRUCT: u32 = 0x00ca_0540;
    const SPHERE_REP_STRINGS: u32 = 0x00ca_05b0;
    const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
    const STREAM_LOAD_ARRAY: u32 = 0x00cf_0f40;
    const STREAM_SAVE_ARRAY: u32 = 0x00cf_0cf0;
    const HK_VERTICES_CONSTRUCT: u32 = 0x00d5_9bd0;
    const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;
    const GET_PLANE_EQUATIONS: u32 = 0x00d5_8d50;
    const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a5e0;
    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
    const VIEWER_STRING: u32 = 0x00a7_d330;
    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    const SIZED_DELETE: u32 = 0x00aa_1460;
    const COUNT_CONVEX_VERTICES: u32 = 0x0126_869c;
    const COUNT_CONVEX: u32 = 0x0126_8250;
    const CLASS_TEXT: u32 = 0x0126_86a0;
    const DEFAULT_RADIUS: u32 = 0x010c_72bc;
    const SLOT_B4: u32 = 0x0900_0100;
    const SLOT_A8: u32 = 0x0900_0101;
    const SLOT_C4: u32 = 0x0900_0102;
    const SLOT_8C: u32 = 0x0900_0103;
    const SLOT_BC: u32 = 0x0900_0104;
    const SLOT_DC: u32 = 0x0900_0105;
    const SLOT_2C: u32 = 0x0900_0106;
    const SLOT_30: u32 = 0x0900_0107;

    /// The memory router's allocator: slot 4 and `0xC` allocate (writing back what they
    /// granted), slot `0x10` records a free.
    fn install_allocator(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x40,
            &[(4, 0x0900_0200), (0xc, 0x0900_0202), (0x10, 0x0900_0201)],
        );
        e.register(0x0900_0200, |e, a| answer(e.mem.alloc(a[1])));
        e.register(0x0900_0202, |e, a| {
            let granted = e.mem.u32(a[1]) + 16;
            e.mem.set_u32(a[1], granted);
            answer(e.mem.alloc(granted))
        });
        e.register(0x0900_0201, nothing);
        let router = e.mem.alloc(0x40);
        e.mem.set_u32(router + 0x10, allocator);
        route_memory(e, router);
    }

    fn counters(e: &mut Engine) {
        for counter in [
            0x0126_80f8u32,
            0x0126_8274,
            0x0126_8250,
            COUNT_CONVEX_VERTICES,
        ] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }

    /// A vertices shape with the slots it uses; returns `(this, havok shape)`.
    fn vertices_shape(e: &mut Engine) -> (u32, u32) {
        let this = object_with_slots(
            e,
            0x100,
            &[
                (0xb4, SLOT_B4),
                (0xa8, SLOT_A8),
                (0xc4, SLOT_C4),
                (0x8c, SLOT_8C),
                (0xbc, SLOT_BC),
                (0xdc, SLOT_DC),
                (0x2c, SLOT_2C),
                (0x30, SLOT_30),
            ],
        );
        let havok = e.mem.alloc(0x100);
        let havok_vtable = e.mem.alloc(0x100);
        e.mem.set_u32(havok_vtable + 0x2c, SLOT_2C);
        e.mem.set_u32(havok_vtable + 0x30, SLOT_30);
        e.mem.set_u32(havok, havok_vtable);
        e.mem.set_u32(this + 8, havok);
        e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
        e.register(SLOT_A8, |_, _| answer(9));
        e.register(SLOT_C4, nothing);
        e.register(SLOT_8C, nothing);
        e.register(SLOT_BC, nothing);
        e.register(SLOT_DC, nothing);
        e.register(SLOT_2C, |_, _| answer(2));
        e.register(SLOT_30, |_e, a| answer(a[1]));
        (this, havok)
    }

    #[test]
    fn q_cinfo_size_is_0x20() {
        Diff::new(entry!(0x00cc_bb40, cv::fn_00ccbb40() -> u32))
            .hk()
            .run()
            .assert_same();
    }

    #[test]
    fn get_rtti_returns_the_constant() {
        Diff::new(entry!(
            0x00cc_dc30,
            cv::bhk_convex_vertices_shape_get_r_t_t_i() -> u32
        ))
        .hk()
        .run()
        .assert_same();
    }

    #[test]
    fn destructor_counts_down_and_destructs_the_convex_base() {
        Diff::new(entry!(
            0x00cc_dbc0,
            cv::bhk_convex_vertices_shape_destructor(Ptr)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            e.map(COUNT_CONVEX_VERTICES, 4);
            e.set_global(COUNT_CONVEX_VERTICES, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            vec![e.mem.alloc(0x20)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructor_counts_every_class_on_the_way_down() {
        Diff::new(entry!(0x00cc_dc40, cv::fn_00ccdc40(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                e.register(BASE_CONSTRUCT, nothing);
                counters(e);
                vec![e.mem.alloc(0x20)]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scale_multiplies_vertices_and_plane_offsets() {
        Diff::new(entry!(0x00cc_dc90, cv::fn_00ccdc90(Ptr, f32)))
            .hk()
            .inputs(&[Input::Of(&[0, 1]), Input::F32])
            .setup(|e, c| {
                let cinfo = e.mem.alloc(0x40);
                let vertices = e.mem.alloc(0x40);
                let planes = e.mem.alloc(0x40);
                let (vertex_count, plane_count) = if c.word(0) == 0 { (2, 2) } else { (0, 0) };
                e.mem.set_u32(cinfo + 8, vertices);
                e.mem.set_u32(cinfo + 0xc, vertex_count);
                e.mem.set_u32(cinfo + 0x14, planes);
                e.mem.set_u32(cinfo + 0x18, plane_count);
                for i in 0..8 {
                    e.mem.set_f32(vertices + 4 * i, 1.0 + i as f32);
                    e.mem.set_f32(planes + 4 * i, 0.5 + i as f32);
                }
                vec![cinfo, c.f32(1).to_bits()]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn allocate_and_construct_makes_a_0x14_byte_shape() {
        Diff::new(entry!(0x00cc_dd00, cv::fn_00ccdd00() -> Ptr))
            .hk()
            .translation_calls_plainly(&[0x00cc_dc40])
            .setup(|e, _| {
                e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
                e.register(BASE_CONSTRUCT, nothing);
                counters(e);
                vec![]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn copy_members_scales_unless_the_factor_is_exactly_one() {
        Diff::new(entry!(
            0x00cc_dd70,
            cv::bhk_convex_vertices_shape_copy_members(Ptr, u32, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_dc90])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(SHAPE_COPY_MEMBERS, nothing);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4)]);
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, cinfo);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            let vertices = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 8, vertices);
            e.mem.set_u32(cinfo + 0xc, 1);
            for i in 0..4 {
                e.mem.set_f32(vertices + 4 * i, 1.0 + i as f32);
            }
            let process = e.mem.alloc(0x40);
            match c.word(0) {
                0 => e.mem.set_f32(process + 0x10, 1.0),
                1 => e.mem.set_f32(process + 0x10, 2.0),
                2 => e.mem.set_u32(process + 0x10, 0x7f80_0001),
                // Both operands NaN: the destination's (the scale) comes out first.
                _ => {
                    e.mem.set_u32(process + 0x10, 0x7f80_0001);
                    e.mem.set_u32(vertices, 0x7f80_0002);
                }
            }
            vec![this, 0x9999u32, process]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn load_binary_sets_the_radius_and_loads_both_arrays() {
        Diff::new(entry!(
            0x00cc_dde0,
            cv::bhk_convex_vertices_shape_load_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(SHAPE_LOAD_BINARY, nothing);
            e.register(SWAP_HK_ARRAY, nothing);
            e.register(STREAM_LOAD_ARRAY, nothing);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x7f80_0001);
            let this = object_with_slots(e, 0x100, &[(0xb4, SLOT_B4), (0xa8, SLOT_A8)]);
            let block = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, block);
            e.register(SLOT_B4, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(SLOT_A8, |_, _| answer(9));
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e5, if c.word(0) == 0 { 1 } else { 0 });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_clone_brackets_the_new_shape_with_the_lock() {
        Diff::new(entry!(
            0x00cc_de60,
            cv::bhk_convex_vertices_shape_create_clone(Ptr, u32) -> Ptr
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_dd00, 0x00cc_dc40])
        .inputs(&[Input::Word])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.register(OPERATOR_NEW, |e, a| answer(e.mem.alloc(a[0])));
            e.register(BASE_CONSTRUCT, nothing);
            e.register(CLONE_LOCK, nothing);
            e.register(CLONE_UNLOCK, nothing);
            counters(e);
            e.register(SLOT_C4, nothing);
            let this = object_with_slots(e, 0x100, &[(0xc4, SLOT_C4)]);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn init_builds_the_havok_shape_and_hands_it_over() {
        Diff::new(entry!(
            0x00cc_df20,
            cv::bhk_convex_vertices_shape_init(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            install_allocator(e);
            e.register(HK_VERTICES_CONSTRUCT, |_, a| answer(a[0]));
            e.register(REMOVE_REFERENCE, nothing);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            let this = object_with_slots(e, 0x100, &[(0x8c, SLOT_8C), (0xbc, SLOT_BC)]);
            e.register(SLOT_8C, nothing);
            e.register(SLOT_BC, nothing);
            let cinfo = e.mem.alloc(0x40);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 8, block);
            e.mem.set_u32(cinfo + 0xc, 2);
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copy_cinfo_copies_the_original_vertices_and_planes() {
        Diff::new(entry!(
            0x00cc_e010,
            cv::bhk_convex_vertices_shape_copy_cinfo(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.register(SHAPE_COPY_CINFO, nothing);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            let this = e.mem.alloc(0x100);
            let havok = e.mem.alloc(0x80);
            e.mem.set_u32(this + 8, havok);
            e.register(GET_ORIGINAL_VERTICES, nothing);
            install_allocator(e);
            let planes = e.mem.alloc(0x40);
            let block = e.mem.alloc(0x40);
            e.mem.set_u32(planes, block);
            e.mem.set_u32(planes + 4, 2);
            e.map(0x0900_2100, 4);
            e.mem.set_u32(0x0900_2100, planes);
            e.register_double(GET_PLANE_EQUATIONS, |e, _| answer(e.mem.u32(0x0900_2100)));
            let cinfo = e.mem.alloc(0x50);
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 0x14, block);
            e.mem.set_u32(
                cinfo + 0x1c,
                match c.word(0) {
                    0 => 0x8000_0000,
                    1 => 0x0000_0001,
                    _ => 0x0000_0008,
                },
            );
            vec![this, cinfo]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_array_frees_only_owned_storage() {
        Diff::new(entry!(0x00cc_e0d0, cv::fn_00cce0d0(Ptr)))
            .hk()
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                install_allocator(e);
                let array = e.mem.alloc(0x20);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(array, block);
                e.mem.set_u32(array + 4, 3);
                e.mem
                    .set_u32(array + 8, if c.word(0) == 0 { 0x8000_0002 } else { 2 });
                vec![array]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn viewer_strings_add_the_class_text() {
        Diff::new(entry!(
            0x00cc_e110,
            cv::bhk_convex_vertices_shape_get_viewer_strings(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Word])
        .setup(|e, _| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.map(CLASS_TEXT, 4);
            e.set_global(CLASS_TEXT, 0x1111u32);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x3f80_0000);
            e.map(0x011b_15c0, 4);
            e.mem.set_f32(0x011b_15c0, 2.0);
            e.register(SPHERE_REP_STRINGS, nothing);
            e.register(VIEWER_STRING, |_, a| answer(a[0] + 1));
            e.register(VIEWER_STRING_FLOAT, |_, a| answer(a[1]));
            e.register(STRINGS_GROW, nothing);
            e.register(STRINGS_SET_AT, |e, a| {
                let text = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x100 + 4 * a[1], text);
                let count = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, count + 1);
                Ret::default()
            });
            let list = e.mem.alloc(0x200);
            e.mem.set_u16(list + 8, 1);
            e.mem.set_u16(list + 0xe, 2);
            vec![e.mem.alloc(0x100), list]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn create_cinfo_builds_a_fresh_cinfo_once() {
        Diff::new(entry!(
            0x00cc_e1c0,
            cv::bhk_convex_vertices_shape_create_cinfo(Ptr, Ptr) -> u32
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_e010])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            e.map(DEFAULT_RADIUS, 4);
            e.mem.set_u32(DEFAULT_RADIUS, 0x7f80_0001);
            e.register(POOL_ALLOCATE, |e, a| answer(e.mem.alloc(a[1])));
            e.register(SHAPE_COPY_CINFO, nothing);
            install_allocator(e);
            e.register(GET_ORIGINAL_VERTICES, nothing);
            let planes = e.mem.alloc(0x40);
            let plane_data = e.mem.alloc(0x40);
            e.mem.set_u32(planes, plane_data);
            e.mem.set_u32(planes + 4, 2);
            e.map(0x0900_2100, 4);
            e.mem.set_u32(0x0900_2100, planes);
            e.register_double(GET_PLANE_EQUATIONS, |e, _| answer(e.mem.u32(0x0900_2100)));
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let havok = e.mem.alloc(0x80);
                e.mem.set_u32(this + 8, havok);
            }
            vec![this, e.mem.alloc(8)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn release_both_arrays_of_a_cinfo() {
        Diff::new(entry!(0x00cc_e290, cv::fn_00cce290(Ptr)))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                install_allocator(e);
                let cinfo = e.mem.alloc(0x40);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(cinfo + 8, block);
                e.mem.set_u32(cinfo + 0xc, 2);
                e.mem.set_u32(cinfo + 0x10, 0x8000_0002);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(cinfo + 0x14, block);
                e.mem.set_u32(cinfo + 0x18, 2);
                e.mem.set_u32(cinfo + 0x1c, 2);
                vec![cinfo]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn save_binary_moves_the_arrays_out_and_back() {
        Diff::new(entry!(
            0x00cc_e340,
            cv::bhk_convex_vertices_shape_save_binary(Ptr, u32)
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            install_allocator(e);
            e.register(SWAP_HK_ARRAY, nothing);
            e.register(STREAM_SAVE_ARRAY, nothing);
            e.register(SHAPE_SAVE_BINARY, nothing);
            let this = object_with_slots(
                e,
                0x100,
                &[(0xb4, SLOT_B4), (0xa8, SLOT_A8), (0xa4, 0x0900_0108)],
            );
            e.register(SLOT_A8, |_, _| answer(9));
            let cinfo = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0xc, cinfo);
            let vertices = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 8, vertices);
            e.mem.set_u32(cinfo + 0xc, 2);
            e.mem.set_u32(cinfo + 0x10, 0x8000_0002);
            let planes = e.mem.alloc(0x20);
            e.mem.set_u32(cinfo + 0x14, planes);
            e.mem.set_u32(cinfo + 0x18, 2);
            e.mem.set_u32(cinfo + 0x1c, 2);
            e.register(SLOT_B4, |e, a| {
                e.mem
                    .set_u8(a[1], if e.mem.u32(0x0900_2102) == 0 { 0 } else { 1 });
                answer(e.mem.u32(a[0] + 0xc))
            });
            e.map(0x0900_2102, 4);
            e.mem.set_u32(0x0900_2102, c.word(0));
            e.register(0x0900_0108, nothing);
            let stream = e.mem.alloc(0x300);
            e.mem
                .set_u8(stream + 0x1e4, if c.word(0) == 0 { 1 } else { 0 });
            vec![this, stream]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn geometry_destructor_releases_both_arrays() {
        Diff::new(entry!(0x00cc_e530, cv::hk_geometry_destructor(Ptr)))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| {
                install_allocator(e);
                let geometry = e.mem.alloc(0x40);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(geometry, block);
                e.mem.set_u32(geometry + 4, 1);
                e.mem.set_u32(geometry + 8, 1);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(geometry + 0xc, block);
                e.mem.set_u32(geometry + 0x10, 1);
                e.mem.set_u32(geometry + 0x14, 0x8000_0001);
                vec![geometry]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn empty_geometry_initialiser_answers_its_geometry() {
        Diff::new(entry!(0x00cc_e5e0, cv::fn_00cce5e0(Ptr) -> Ptr))
            .hk()
            .inputs(&[Input::Word])
            .setup(|e, _| vec![e.mem.alloc(0x40)])
            .run()
            .assert_same();
    }

    #[test]
    fn build_display_geometry_makes_and_releases_a_geometry() {
        Diff::new(entry!(
            0x00cc_e600,
            cv::bhk_convex_vertices_shape_build_display_geometry(Ptr, u32, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_e5e0, 0x00cc_e530])
        .inputs(&[Input::Of(&[0]), Input::Word, Input::Word])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            install_allocator(e);
            e.register(CREATE_CONVEX_GEOMETRY, nothing);
            let (this, _) = vertices_shape(e);
            vec![this, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn kill_cinfo_releases_the_arrays_and_the_block() {
        Diff::new(entry!(
            0x00cc_e860,
            cv::bhk_convex_vertices_shape_kill_cinfo(Ptr, u32)
        ))
        .hk()
        .translation_calls_plainly(&[0x00cc_e290])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            let word = scope_word(e);
            e.mem.set_u32(word, 0x77);
            install_allocator(e);
            e.register(POOL_RELEASE, nothing);
            let this = e.mem.alloc(0x100);
            if c.word(0) != 0 {
                let cinfo = e.mem.alloc(0x40);
                e.mem.set_u32(this + 0xc, cinfo);
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(cinfo + 8, block);
                e.mem.set_u32(cinfo + 0xc, 1);
                e.mem
                    .set_u32(cinfo + 0x10, if c.word(1) == 0 { 0x8000_0001 } else { 1 });
                let block = e.mem.alloc(0x20);
                e.mem.set_u32(cinfo + 0x14, block);
                e.mem.set_u32(cinfo + 0x18, 1);
                e.mem.set_u32(cinfo + 0x1c, 1);
            }
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scalar_deleting_destructor_deletes_only_on_bit_0() {
        Diff::new(entry!(
            0x00cd_7f30,
            cv::bhk_convex_vertices_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ))
        .hk()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            e.map(COUNT_CONVEX_VERTICES, 4);
            e.set_global(COUNT_CONVEX_VERTICES, 9u32);
            e.map(COUNT_CONVEX, 4);
            e.set_global(COUNT_CONVEX, 4u32);
            e.register(SERIALIZABLE_KILL, nothing);
            e.register(SPHERE_REP_DESTRUCT, nothing);
            e.register(SIZED_DELETE, nothing);
            vec![e.mem.alloc(0x20), c.word(0)]
        })
        .run()
        .assert_same();
    }
}
