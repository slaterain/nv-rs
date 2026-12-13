use super::layouts::{BhkRigidBody, BhkRigidBodyCinfo};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::BSSimpleList;
const CONSTRAINT_RTTI: u32 = 0x0126_818c;
const FIXED_CONSTRAINT_STRENGTH: u32 = 0x0101_7870;
const VSLOT_ADD: u32 = 0x9c;
const VSLOT_REMOVE: u32 = 0xa0;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, VSLOT_GET_RTTI, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}
const SCOPE_WORD: u32 = 0x2b4;
const VSLOT_GET_RTTI: u32 = 0x08;
// Typed from 00c8cce0
pub fn motion_type_test_accepts_one_to_three_and_six(e: &mut Engine, value: Ptr) -> bool {
    let motion = e.mem.i32(value.addr());
    motion > 0 && (motion < 4 || motion == 6)
}

// Typed from 00c8d4a0
pub fn bhk_rigid_body_cinfo_get_quality_type_string(
    e: &mut Engine,
    this: Ptr<BhkRigidBodyCinfo>,
) -> u32 {
    match e.get(this, BhkRigidBodyCinfo::m_qualityType) {
        -1 => 0x0104_8858,
        0 => 0x010c_6084,
        1 => 0x010c_6078,
        2 => 0x0102_9400,
        4 => 0x0109_25bc,
        5 => 0x010c_606c,
        6 => 0x010c_6064,
        7 => 0x010c_605c,
        _ => 0,
    }
}

// Typed from 00c8f080
pub fn bhk_rigid_body_fix(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    let (word, saved) = enter_scope(e);
    if (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 == 0 {
        let world = typed_call!(
            FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, this.cast())
        );
        let world_field = if world == 0 {
            0
        } else {
            e.mem.u32(world + 0x350)
        };
        if world_field != 0 {
            let mut node = this.at(BhkRigidBody::ActionConstraint);
            loop {
                let item = e.get(node, BSSimpleList::m_item);
                if item == 0 {
                    break;
                }
                let next = e.get(node, BSSimpleList::m_pkNext);
                if is_kind_of(e, item, CONSTRAINT_RTTI) {
                    let body = e.get(this, BhkRigidBody::phkObject);
                    let filter = if body.is_null() {
                        0
                    } else {
                        e.mem.u32(body.addr() + 0x2c)
                    };
                    let mut strength = 1.0f32.to_bits();
                    let layer = filter & 0x7f;
                    if layer == 8 || layer == 0x1d {
                        let group = (filter >> 8) & 0x1f;
                        if group == 0x11 || group.wrapping_sub(0x15) <= 1 {
                            strength = x87_quiet_bits(e.mem.u32(FIXED_CONSTRAINT_STRENGTH));
                        }
                    }
                    let fixed = typed_call!(FAMILY,0x00cc_81c0, crate::havok::object_ops::bhkfixedconstraint::bhk_fixed_constraint_fix_constraint(e, Ptr::new(item), f32::from_bits(strength)));
                    if fixed != 0 {
                        typed_call!(
                            FAMILY,
                            0x00c8_ef80,
                            crate::havok::dispatch_ops::bhkrigidbody::bhk_rigid_body_add_act_con(
                                e,
                                this.cast(),
                                fixed
                            )
                        );
                        e.vcall(item, VSLOT_REMOVE, &args![]);
                        e.vcall(fixed, VSLOT_ADD, &args![world_field]);
                    }
                }
                node = Ptr::new(next);
                if node.is_null() {
                    break;
                }
            }
            let flags = e.get(this, BhkRigidBody::iFlags);
            e.set(this, BhkRigidBody::iFlags, flags | 4);
        }
    }
    e.mem.set_u32(word, saved);
}
