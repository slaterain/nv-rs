//! Differential setups from the Havok unit tests, with the same mapped data and virtual slots.
use engine as _;

mod hkpsimpleconstraintcontactmgr {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::{contact_event_ops, HAVOK};
    use std::cell::RefCell;
    use std::rc::Rc;
    fn two_bodies(e: &mut Engine, count_a: u16, count_b: u16) -> (u32, u32) {
        let body_a = e.mem.alloc(0x400);
        let body_b = e.mem.alloc(0x400);
        e.mem.set_u16(body_a + 0x204, count_a);
        e.mem.set_u16(body_b + 0x204, count_b);
        (body_a, body_b)
    }
    const ALLOCATE_CONTACT_POINT: u32 = 0x00d9_2df0;
    const CI_SQRT: u32 = 0x00ec_6040;
    const ENTITY_MASS_00CAC860: u32 = 0x00ca_c860;
    const ENTITY_POINT_VELOCITY: u32 = 0x00ca_0c40;
    const FILL_CONTACT_POINT_ADDED_EVENT: u32 = 0x00cf_cba0;
    const FIRE_CONTACT_POINT_ADDED: u32 = 0x00d0_1850;
    const FIRE_CONTACT_POINT_ADDED_INTERNAL: u32 = 0x00d0_0110;
    const FLOAT_ZERO: u32 = 0x0101_1d78;
    const MINUS_ONE_FIFTH: u32 = 0x010c_c8d8;
    const ONE_OVER_128: u32 = 0x010c_c8d0;
    const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;
    const TINY: u32 = 0x0109_cc78;
    const UFLOAT8_ASSIGN: u32 = 0x00ca_9360;
    const MANAGER_SLOT_14: u32 = 0x0d00_0300;
    const MANAGER_VTABLE: u32 = 0x0d00_0200;
    const OWNER_SLOT_10: u32 = 0x0d00_0100;
    const OWNER_SLOT_14: u32 = 0x0d00_0120;
    const OWNER_SLOT_C: u32 = 0x0d00_0110;
    const OWNER_VTABLE: u32 = 0x0d00_0000;
    type Seen = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
    fn manager(e: &mut Engine, count: u16) -> Manager {
        let mgr = e.mem.alloc(0x100);
        let atom = e.mem.alloc(0x400);
        let (body_a, body_b) = (e.mem.alloc(0x300), e.mem.alloc(0x300));
        let owner = e.mem.alloc(0x40);
        e.mem.set_u32(owner, OWNER_VTABLE);
        e.mem.set_u32(mgr, MANAGER_VTABLE);
        e.mem.set_u32(mgr + 0xc, 0x7001);
        e.mem.set_u32(mgr + 0x58, body_a);
        e.mem.set_u32(mgr + 0x5c, body_b);
        e.mem.set_u32(mgr + 0x3c, atom);
        e.mem.set_u16(atom + 2, 0x200);
        e.mem.set_u16(atom + 4, count);
        e.mem.set_u16(atom + 6, 4);
        e.mem.set_u8(atom + 0xa, 0x10);
        e.mem.set_u16(atom + 0xc, 10);
        let table = e.mem.alloc(8);
        e.mem.write(table, &[0, 1, 2, 0xff, 0xff, 0xff, 0xff, 0xff]);
        e.mem.set_u32(mgr + 0x20, table);
        e.mem.set_u32(mgr + 0x24, 3);
        e.mem.set_u32(mgr + 0x28, 8);
        Manager {
            mgr,
            body_a,
            body_b,
            owner,
            first_node: 0,
        }
    }
    fn node(e: &mut Engine, id: u32, next: u32) -> u32 {
        let node = e.mem.alloc(0x400);
        e.mem.set_u32(node + 4, id);
        e.mem.set_u32(node + 0xc, next);
        e.mem.set_i8(node + 0x10, 0x20);
        node
    }
    fn record(e: &mut Engine, seen: &Seen, address: u32, answer: Ret) {
        let seen = Rc::clone(seen);
        e.register_double(address, move |_, a| {
            seen.borrow_mut().push((address, a.to_vec()));
            answer
        });
    }
    struct Manager {
        mgr: u32,
        body_a: u32,
        body_b: u32,
        owner: u32,

        first_node: u32,
    }
    const FIRE_CONTACT_POINT_REMOVED: u32 = 0x00d0_1900;
    const FIRE_CONTACT_POINT_REMOVED_INTERNAL: u32 = 0x00d0_01c0;
    const OPTIMIZE_CAPACITY: u32 = 0x00d9_2740;
    const FIRE_CONTACT_PROCESS: u32 = 0x00d0_19b0;
    const FIRE_CONTACT_PROCESS_INTERNAL: u32 = 0x00d0_0270;
    fn log_calls(e: &mut Engine, address: u32, log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            let mut entry = vec![address];
            entry.extend_from_slice(a);
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn log_event(e: &mut Engine, address: u32, offsets: &'static [u32], log: &EventLog) {
        let log = Rc::clone(log);
        e.register_double(address, move |e, a| {
            let mut entry = vec![address, a[0], a[1]];
            entry.extend(offsets.iter().map(|offset| e.mem.u32(a[1] + offset)));
            log.borrow_mut().push(entry);
            Ret::default()
        });
    }
    fn manager_with_atom(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x100);
        let ids = e.mem.alloc(0x20);
        e.mem.set_u8(ids + 5, 2);
        e.mem.set_u8(ids + 6, 0xff);
        let atom = e.mem.alloc(0x2100);
        e.mem.set_u16(atom + 6, 3);
        e.mem.set_u8(atom + 10, 0x10);
        e.mem.set_u32(this + 0x20, ids);
        e.mem.set_u32(this + 0x3c, atom);
        (this, atom)
    }
    fn new_log() -> EventLog {
        Rc::new(RefCell::new(Vec::new()))
    }
    type EventLog = Rc<RefCell<Vec<Vec<u32>>>>;
    #[test]
    fn hkp_simple_constraint_contact_mgr_confirm_toi() {
        Diff::new(entry!(0x00cf_ce30, contact_event_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_confirm_toi(Ptr, Ptr, f32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (body_a, body_b) = two_bodies(e, 0, 0);
                e.mem.set_u32(body_a + 8, 0x7200);
                let toi = e.mem.alloc(0x100);
                e.mem.set_u32(toi + 12, body_a);
                e.mem.set_u32(toi + 16, body_b);
                e.mem.set_u8(body_a + 0xe8, 1);
                e.mem.set_u8(body_b + 0xe8, 1);
                e.register_double(0x00d0_c480, |_, _| Ret::default());
                args![0x1234u32, toi, 0.5f32, 0x99u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_add_contact_point_impl() {
        Diff::new(entry!(0x00cf_cf80, contact_event_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_add_contact_point_impl(Ptr, u32, u32, Ptr, Ptr, u32, Ptr) -> u16))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let status = 0u32;
                let strength = 0u8;

                e.map(0x0102_e000, 0x1000);
                e.map(0x0109_c000, 0x1000);
                e.map(0x010c_c000, 0x1000);
                e.map(0x0101_1000, 0x1000);
                e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
                e.set_global(ONE_OVER_128, 0.0078125f64);
                e.set_global(MINUS_ONE_FIFTH, -0.2f64);
                e.set_global(TINY, 1e-10f64);
                e.set_global(FLOAT_ZERO, 0.0f32);
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                e.put_vtable(
                    OWNER_VTABLE,
                    &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
                );
                e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
                for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
                    record(e, &seen, address, Ret::default());
                }
                let mut m = manager(e, 1);
                m.first_node = node(e, 1, 0);
                m.body_a = m.first_node + 0x20;
                e.mem.set_u32(m.mgr + 0x58, m.body_a);
                let point = e.mem.alloc(0x20);
                let properties = e.mem.alloc(0x40);
                e.mem.set_u8(properties + 0xd, strength);
                e.register_double(ALLOCATE_CONTACT_POINT, move |e, a| {
                    e.mem.set_u32(a[2], point);
                    e.mem.set_u32(a[3], properties);
                    5u32.into_ret()
                });

                e.register_double(CI_SQRT, |_, a| Ret {
                    st0: f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32).sqrt(),
                    ..Ret::default()
                });
                record(e, &seen, UFLOAT8_ASSIGN, Ret::default());
                e.register_double(ENTITY_POINT_VELOCITY, |e, a| {
                    let value = if a[0] == e.mem.u32(a[1] + 0x100) {
                        3.0f32
                    } else {
                        1.0
                    };
                    e.mem.set_f32(a[2], value);
                    e.mem.set_f32(a[2] + 4, 0.0);
                    e.mem.set_f32(a[2] + 8, 0.0);
                    Ret::default()
                });
                record(
                    e,
                    &seen,
                    ENTITY_MASS_00CAC860,
                    Ret {
                        st0: 0.5,
                        ..Ret::default()
                    },
                );
                let fill_seen = Rc::clone(&seen);
                e.register_double(FILL_CONTACT_POINT_ADDED_EVENT, move |e, a| {
                    fill_seen
                        .borrow_mut()
                        .push((FILL_CONTACT_POINT_ADDED_EVENT, a.to_vec()));
                    e.mem.set_u32(a[0] + 0x20, status);
                    e.mem.set_u16(a[0] + 0x32, 0x77);
                    Ret::default()
                });
                for address in [FIRE_CONTACT_POINT_ADDED, FIRE_CONTACT_POINT_ADDED_INTERNAL] {
                    record(e, &seen, address, Ret::default());
                }

                e.mem.set_u32(m.body_a + 0x100, m.body_a);
                e.mem.set_u32(m.body_b + 0x100, 0);
                let contact = e.mem.alloc(0x200);

                e.mem.set_f32(contact + 0x10, 1.0);
                e.mem.set_f32(contact + 0x1c, 7.5);

                let info = e.mem.alloc(0x100);
                e.mem.set_u8(info + 0x6d, 1);
                let holder = e.mem.alloc(8);
                e.mem.set_u32(holder + 4, m.owner);
                e.mem.set_u16(m.mgr + 0x12, 0);

                e.mem.set_u32(contact + 0x100, m.body_a);

                args![m.mgr, m.first_node, 0x22u32, info, holder, 0x33u32, contact].to_vec()
            })
            .goes_by_address(&[0x00d9_2df0,0x00cf_d800,0x00ca_0c40,0x00cf_cba0,0x00d0_1850]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_remove_contact_point_impl() {
        Diff::new(entry!(0x00cf_d320, contact_event_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_remove_contact_point_impl(Ptr, u16, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0102_e000, 0x1000);
                e.map(0x0109_c000, 0x1000);
                e.map(0x010c_c000, 0x1000);
                e.map(0x0101_1000, 0x1000);
                e.set_global(ONE_TWENTY_EIGHT, 128.0f64);
                e.set_global(ONE_OVER_128, 0.0078125f64);
                e.set_global(MINUS_ONE_FIFTH, -0.2f64);
                e.set_global(TINY, 1e-10f64);
                e.set_global(FLOAT_ZERO, 0.0f32);
                let seen: Seen = Rc::new(RefCell::new(Vec::new()));
                e.put_vtable(
                    OWNER_VTABLE,
                    &[0, 0, 0, OWNER_SLOT_C, OWNER_SLOT_10, OWNER_SLOT_14],
                );
                e.put_vtable(MANAGER_VTABLE, &[0, 0, 0, 0, 0, MANAGER_SLOT_14]);
                for address in [OWNER_SLOT_10, OWNER_SLOT_C, OWNER_SLOT_14, MANAGER_SLOT_14] {
                    record(e, &seen, address, Ret::default());
                }
                let m = manager(e, 1);
                record(e, &seen, FIRE_CONTACT_POINT_REMOVED, Ret::default());
                record(
                    e,
                    &seen,
                    FIRE_CONTACT_POINT_REMOVED_INTERNAL,
                    Ret::default(),
                );
                e.register_double(OPTIMIZE_CAPACITY, |_, a| a[0].into_ret());

                e.mem.set_u16(m.body_b + 0x204, 1);
                let constraint = e.mem.alloc(0x40);
                e.mem.set_u32(m.mgr + 0x38, constraint);

                args![m.mgr, 0u32, m.owner].to_vec()
            })
            .goes_by_address(&[0x00d0_1900,0x00d0_01c0,0x00cf_d200]).run()
            .assert_same();
    }

    #[test]
    fn hkp_simple_constraint_contact_mgr_process_contact_impl() {
        Diff::new(entry!(0x00cf_d470, contact_event_ops::hkpsimpleconstraintcontactmgr::hkp_simple_constraint_contact_mgr_process_contact_impl(Ptr, Ptr, Ptr, u32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let (this, _atom) = manager_with_atom(e);
                e.mem.set_u32(this + 0xc, 0x7400);
                e.mem.set_u32(this + 0x38, 0x5150);
                let ids = e.mem.u32(this + 0x20);
                e.mem.set_u8(ids, 1);
                e.mem.set_u8(ids + 1, 0xff);

                let block_a = e.mem.alloc(0x400);
                let block_b = e.mem.alloc(0x400);
                let collidable_a = block_a + 0x40;
                let collidable_b = block_b + 0x100;
                e.mem.set_u8(collidable_a + 0x10, 0x20);
                e.mem.set_u8(collidable_b + 0x10, 0xe0);
                let body_a = collidable_a + 0x20;
                let body_b = collidable_b - 0x20;
                e.mem.set_u16(body_a + 0xaa, 7);
                e.mem.set_u16(body_b + 0xaa, 5);
                e.mem.set_u16(body_a + 0x204, 1);

                let result = e.mem.alloc(0x100);
                let object = e.mem.alloc(0x10);
                let mut slots = vec![0u32; 8];
                slots[5] = 0x0900_0014;
                e.put_vtable(0x0900_2000, &slots);
                e.mem.set_u32(object, 0x0900_2000);
                e.mem.set_u32(result + 4, object);
                e.mem.set_u32(result, result + 0x70);
                for lane in 0..8 {
                    e.mem.set_u32(result + 0x10 + 4 * lane, 0x100 + lane);
                    e.mem.set_u32(result + 0x40 + 4 * lane, 0x200 + lane);
                }
                e.mem.set_u32(result + 0x30, 0);
                e.mem.set_u32(result + 0x60, 1);
                let log = new_log();
                log_event(
                    e,
                    FIRE_CONTACT_PROCESS,
                    &[0, 4, 0xc, 0x10, 0x14, 0x410],
                    &log,
                );
                log_calls(e, FIRE_CONTACT_PROCESS_INTERNAL, &log);
                log_calls(e, 0x0900_0014, &log);

                args![this, collidable_a, collidable_b, 0u32, result].to_vec()
            })
            .goes_by_address(&[0x00d0_19b0,0x00d0_0270]).run()
            .assert_same();
    }

    #[test]
    fn hkp_dynamics_cp_id_mgr_get_all_used_ids() {
        Diff::new(entry!(0x00cf_d9f0, contact_event_ops::hkpsimpleconstraintcontactmgr::hkp_dynamics_cp_id_mgr_get_all_used_ids(Ptr, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let table = e.mem.alloc(4);
                e.mem.set_u32(table, 0x01ff_00ff);
                let this = e.mem.alloc(12);
                e.mem.set_u32(this, table);
                e.mem.set_u32(this + 4, 4);
                let data = e.mem.alloc(8);
                let out = e.mem.alloc(12);
                e.mem.set_u32(out, data);
                e.mem.set_u32(out + 8, 4);
                e.register_double(0x00c8_5750, |_, _| Ret {
                    eax: 0x1000,
                    ..Ret::default()
                });
                args![this, out].to_vec()
            })
            .goes_by_address(&[0x00c8_5750]).run()
            .assert_same();
    }
}
