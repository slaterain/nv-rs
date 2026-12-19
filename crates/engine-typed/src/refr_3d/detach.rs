use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{
    base_form, extra_list, form_type, node_item, node_of, parent_cell, with_frame,
    GLOBAL_PORTAL_MARKER_BASE, GLOBAL_TES,
};

// Translated from 0056fcb0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Takes a reference out of everything that tracks its 3D, before the 3D is
/// dropped (`Set3D` with a null node calls it). Does nothing when the
/// reference has no node (virtual at `+0x1d0`).
// Typed from 0056fcb0
pub fn fn_0056fcb0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if node_of(e, me) == 0 {
        return;
    }
    let tes = e.global::<u32>(GLOBAL_TES);
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            e.call(0x0045_ce60, &args![tes]);
        }
    }
    e.call(0x0056_5670, &args![me]);
    e.call(0x0057_b520, &args![me, 0u32]);
    let extra = extra_list(e, me);
    let mut rooms = e.call(0x0042_0770, &args![extra]).u32();
    while rooms != 0 && node_item(e, rooms) != 0 {
        let other = node_item(e, rooms);
        if e.call(0x0056_99b0, &args![me]).u32() != 0
            && e.call(0x0056_99b0, &args![other]).u32() != 0
        {
            with_frame(e, |e, f| {
                let own_room = e.call(0x0056_99b0, &args![me]).u32();
                let data = e.call(0x0066_29f0, &args![own_room]).u32();
                e.call(0x0063_3c90, &args![f.at(-0x60), data]);
                let other_room = e.call(0x0056_99b0, &args![other]).u32();
                let list = e.call(0x0045_c650, &args![other_room]).u32();
                e.call(0x0057_c5d0, &args![list, f.at(-0x64), f.at(-0x60)]);
                e.call(0x0045_cec0, &args![f.at(-0x64)]);
                e.call(0x0045_cec0, &args![f.at(-0x60)]);
            });
        }
        rooms = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, rooms));
    }
    // the portal marker
    if base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        let _portal = e.call(0x0042_0dd0, &args![extra]).u32();
        if base_form(e, me) == e.global::<u32>(GLOBAL_PORTAL_MARKER_BASE) {
            for side in 0..2u32 {
                let extra = extra_list(e, me);
                let room = e.call(0x0042_0bc0, &args![extra, side]).u32();
                if room != 0 {
                    let room_extra = extra_list(e, room);
                    e.call(0x0042_0da0, &args![room_extra, me]);
                }
            }
        }
    }
    // a type 0x1e base object: the water lights
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x1e {
            let extra = extra_list(e, me);
            let mut lit = e.call(0x0041_f810, &args![extra]).u32();
            let stored = e.call(0x0057_25f0, &args![me]).u32();
            while lit != 0 && node_item(e, lit) != 0 {
                let item = node_item(e, lit);
                let item_extra = extra_list(e, item);
                e.call(0x0041_f840, &args![item_extra, me, 0u32]);
                if stored != 0
                    && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, stored)) != 0
                {
                    let object = node_item(e, lit);
                    let node = node_of(e, object);
                    if node != 0 && e.call(0x0070_ec90, &args![tes]).u32() != 0 {
                        let item = node_item(e, lit);
                        let manager = e.call(0x0070_ec90, &args![tes]).u32();
                        let water_node = e.call(0x004e_8030, &args![manager, item]).u32();
                        let scheduler = e.call(0x0040_30b0, &args![water_node]).u32();
                        if scheduler != 0
                            && typed_call!(
                                leaf::FAMILY,
                                0x008d_8520,
                                leaf::word_at_68(e, scheduler)
                            ) == 0xd
                        {
                            let property = e.call(0x00a5_9d30, &args![water_node, 3u32]).u32();
                            let value =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, stored));
                            with_frame(e, |e, f| {
                                e.mem.set_u32(f.at(-0x68), value);
                                e.call(0x0057_c730, &args![property + 0x128, f.at(-0x68)]);
                            });
                        }
                    }
                }
                lit = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, lit));
            }
        }
    }
    // a type 0xe base object in a cell
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0xe && parent_cell(e, me) != 0 {
            let cell = parent_cell(e, me);
            let world = e.call(0x0045_43c0, &args![cell]).u32();
            let listener = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, world));
            e.call(0x0061_f890, &args![listener, me, 1u32]);
        }
    }
    // TESObjectREFR::pParentCell (Xbox PDB) +0x40
    let cell = e.mem.u32(me + 0x40);
    if cell == 0 {
        return;
    }
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            let manager = e.call(0x0070_ec90, &args![tes]).u32();
            e.call(0x004e_52f0, &args![manager, me]);
        }
    }
    e.call(0x0054_5360, &args![cell, me]);
    let cell = e.mem.u32(me + 0x40);
    e.call(0x0054_54f0, &args![cell, me]);
    let cell = e.mem.u32(me + 0x40);
    let lighting = if cell != 0 && e.call(0x0045_43c0, &args![cell]).u32() != 0 {
        let world = e.call(0x0045_43c0, &args![cell]).u32();
        e.call(0x0059_bb30, &args![world]).u32()
    } else {
        0
    };
    if lighting != 0 {
        e.call(0x0063_1370, &args![lighting, me, 0u32, 1u32]);
    }
    if base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) == 0x23 {
            let cell = e.mem.u32(me + 0x40);
            e.call(0x0054_56e0, &args![cell, me]);
            e.call(0x0063_12d0, &args![lighting, me]);
        }
    }
    let cell = e.mem.u32(me + 0x40);
    let registry = e.call(0x009d_9f20, &args![cell]).u32();
    if registry == 0 || base_form(e, me) == 0 {
        return;
    }
    let base = base_form(e, me);
    if base == e.global::<u32>(super::GLOBAL_ROOM_MARKER_BASE) {
        let extra = extra_list(e, me);
        let room = e.call(0x0042_0ed0, &args![extra]).u32();
        if room != 0 {
            e.call(0x00c5_b060, &args![registry, room]);
        }
    } else if base_form(e, me) == e.global::<u32>(super::GLOBAL_MULTIBOUND_BASE) {
        let extra = extra_list(e, me);
        let multibound = e.call(0x0042_2120, &args![extra]).u32();
        if multibound != 0 {
            let extra = extra_list(e, me);
            let linked = e.call(0x0042_1e10, &args![extra]).u32();
            if linked != 0 {
                let extra = extra_list(e, me);
                let linked = e.call(0x0042_1e10, &args![extra]).u32();
                let linked_extra = extra_list(e, linked);
                let room = e.call(0x0042_0ed0, &args![linked_extra]).u32();
                if room != 0 {
                    e.call(0x00c3_9ad0, &args![room, multibound]);
                } else {
                    e.call(0x00c5_aec0, &args![registry, multibound]);
                }
            } else {
                e.call(0x00c5_aec0, &args![registry, multibound]);
            }
        }
    } else if base_form(e, me) == e.global::<u32>(super::GLOBAL_PORTAL_MARKER_BASE) {
        let extra = extra_list(e, me);
        let portal = e.call(0x0042_0dd0, &args![extra]).u32();
        if portal != 0 {
            for side in 0..2u32 {
                let extra = extra_list(e, me);
                let joined = e.call(0x0042_0410, &args![extra]).u32();
                let joined_item = if joined != 0 {
                    e.mem.u32(joined + 4 * side)
                } else {
                    0
                };
                if joined_item != 0 {
                    if e.call(0x0056_99b0, &args![joined_item]).u32() != 0 {
                        let item = e.mem.u32(joined + 4 * side);
                        let room = e.call(0x0056_99b0, &args![item]).u32();
                        let list = e.call(0x006a_b360, &args![room]).u32();
                        with_frame(e, |e, f| {
                            e.mem.set_u32(f.at(-0x54), portal);
                            e.call(0x0057_c730, &args![list, f.at(-0x54)]);
                        });
                        if side == 0 {
                            e.call(0x0097_07f0, &args![portal, 0u32]);
                        } else {
                            e.call(0x0042_0ba0, &args![portal, 0u32]);
                        }
                    }
                } else {
                    e.call(0x00c5_b190, &args![registry, portal]);
                }
            }
        }
    }
}
