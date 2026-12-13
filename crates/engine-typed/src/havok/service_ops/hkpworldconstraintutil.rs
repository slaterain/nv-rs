use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ATOM_ADD_MODIFIER_DATA: u32 = 0x00d2_2090;
const FIRST_PLACED_TYPE: u16 = 0x1b;
const LAST_PLACED_TYPE: u16 = 0x1a;
const SIZE_TABLE: u32 = 0x010c_b7a8;
// Typed from 00d27960
pub fn hkp_world_constraint_util_add_modifier(
    e: &mut Engine,
    instance: Ptr,
    owner: Ptr,
    atom: Ptr,
) {
    let inst = instance.addr();
    let owner_addr = owner.addr();
    let new = atom.addr();
    e.vcall(owner_addr, 0x18, &args![]);
    let last = typed_call!(FAMILY,0x00d2_77f0, crate::havok::dispatch_ops::hkpworldconstraintutil::last_modifier_is_the_one_before_the_end_atom(e, instance));
    let record = e.mem.u32(inst + 0x30);
    let first = e.mem.u32(inst + 0x10);
    let before = if e.mem.u16(new) == LAST_PLACED_TYPE && last != 0 {
        Some(last)
    } else if first != 0 && e.mem.u16(first) == FIRST_PLACED_TYPE {
        Some(first)
    } else {
        None
    };
    if let Some(before) = before {
        let next = e.mem.u32(before + 0x14);
        e.mem.set_u32(new + 0x14, next);
        let size = e.mem.u16(before + 0x12);
        e.mem.set_u16(new + 0x12, size);
        e.mem.set_u32(before + 0x14, new);
        let own_size = e.mem.u16(new + 0x10);
        e.mem.set_u16(before + 0x12, own_size);
    } else {
        e.mem.set_u32(inst + 0x10, new);
        if record == 0 {
            let data = e.mem.u32(inst + 0xc);
            e.with_stack(0x18, |e, buffer| {
                e.vcall(data, 0x3c, &args![buffer]);
                let next = e.mem.u32(buffer.addr() + 0x10);
                let size = e.mem.u16(buffer.addr() + 0x14);
                e.mem.set_u32(new + 0x14, next);
                e.mem.set_u16(new + 0x12, size);
            });
            return;
        }
        let next = e.mem.u32(record + 0xc);
        e.mem.set_u32(new + 0x14, next);
        let size = e.mem.u16(record + 0x10);
        e.mem.set_u16(new + 0x12, size);
        e.mem.set_u32(record + 0xc, new);
        let own_size = e.mem.u16(new + 0x10);
        e.mem.set_u16(record + 0x10, own_size);
    }
    if record != 0 {
        e.with_stack(0x18, |e, info| {
            // The flag byte is a stack slot of its own in the exe.
            e.with_stack(4, |e, flag_slot| {
                let flag = flag_slot.addr();
                let answered = e
                    .call(ATOM_ADD_MODIFIER_DATA, &args![new, info, flag])
                    .u32();
                typed_call!(FAMILY,0x00cb_74d0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_constraint_owner_add_constraint_info(e, owner, instance, info));
                let body_b = e.mem.u32(inst + 0x18);
                let body_a = e.mem.u32(inst + 0x14);
                let bodies = e.mem.u8(body_b + 0xd2) | e.mem.u8(body_a + 0xd2);
                let combined = e.mem.u8(flag) & bodies;
                e.mem.set_u8(flag, combined);
                let amount = e.mem.u16(SIZE_TABLE + u32::from(combined & 7) * 2);
                let counter = e.mem.u32(owner_addr + 0xc);
                e.mem
                    .set_u32(owner_addr + 0xc, counter.wrapping_sub(u32::from(amount)));
                let own = e.mem.u32(inst + 0x30);
                let total = e.mem.u16(own + 0x14);
                e.mem.set_u16(own + 0x14, total.wrapping_sub(amount));
                let own = e.mem.u32(inst + 0x30);
                if own != 0 {
                    let bits = e.mem.u8(own + 0x12);
                    e.mem.set_u8(own + 0x12, bits | answered.to_le_bytes()[0]);
                }
            });
        });
    }
}
