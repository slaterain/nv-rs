use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

use super::{
    base_form, copy_words, extra_list, form_type, get_3d, is_actor, model_loader, node_of,
    parent_cell, with_frame, CONVERT_ROTATION, CONVERT_VECTOR, GET_PRIMITIVE,
    GLOBAL_LOADING_OBJECT, GLOBAL_PLAYER, GLOBAL_TES, HAVOK_ALLOCATE, MATRIX_CONSTRUCTOR,
    NI_OPERATOR_DELETE, NI_OPERATOR_NEW, NODE_ADD_EXTRA_DATA, NODE_UPDATE, OBJECT_PROCESS_LISTS,
    QUATERNION_CONSTRUCTOR, UPDATE_DATA_CONSTRUCTOR,
};

// Translated from 0056ea40 (decompiled, FalloutNV.exe 1.4.0.525)
/// Constructor wrapper of a Havok glue object (the linker placed it here):
/// runs the base constructor `0056e8d0` on `this` and returns `this`.
// Typed from 0056ea40
pub fn fn_0056ea40(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0056_e8d0, &args![this]);
    this
}

// Translated from 0056ea60 (decompiled, FalloutNV.exe 1.4.0.525)
/// `bhkSphereShape::_scalar_deleting_destructor_` (Xbox PDB): runs
/// `~bhkSphereShape` (`00ca0660`) and, when bit 0 of `flags` is set, frees
/// the 0x14-byte object with `operator delete` (`00aa1460`). Returns `this`.
// Typed from 0056ea60
pub fn bhk_sphere_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x00ca_0660, &args![this]);
    if flags & 1 != 0 {
        e.call(NI_OPERATOR_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Translated from 0056ea90 (decompiled, FalloutNV.exe 1.4.0.525)
/// Destructor wrapper of a Havok glue object: runs `0056d730` on `this`.
// Typed from 0056ea90
pub fn fn_0056ea90(e: &mut Engine, this: Ptr) {
    e.call(0x0056_d730, &args![this]);
}

// Translated from 0056eab0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Builds the Havok collision of a reference from its primitive extra
/// (`ExtraPrimitive`): a box (primitive type 1; type 3 is a box whose second
/// half extent is replaced by the constant at `01013ea4`) or a sphere (type 2)
/// shape, a `bhkRigidBody` positioned on the reference node, a `BSXFlags`
/// extra on the node and the `bhkNiCollisionObject` that ties the body to
/// the node, then adds the body (virtual `+0x9c`) to the world of the parent
/// cell. Does nothing without a primitive or a world.
// Typed from 0056eab0
pub fn fn_0056eab0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let primitive = e.call(GET_PRIMITIVE, &args![extra]).u32();
    let cell = parent_cell(e, me);
    let world = if cell != 0 {
        let cell = parent_cell(e, me);
        e.call(0x0045_43c0, &args![cell]).u32()
    } else {
        0
    };
    if world == 0 || primitive == 0 {
        return;
    }
    with_frame(e, |e, f| {
        let mut shape = 0u32;
        // 0056ded0: constructor of the unused local at ebp-0x70
        e.call(0x0056_ded0, &args![f.at(-0x70)]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x80)));
        // 00567490(this, 1.0f) and node->00440490(1.0f)
        e.call(0x0056_7490, &args![me, 1.0f32]);
        let node = node_of(e, me);
        e.call(0x0044_0490, &args![node, 1.0f32]);
        e.call(
            UPDATE_DATA_CONSTRUCTOR,
            &args![f.at(-0x8c), 0.0f32, 0u32, 0u32],
        );
        let node = node_of(e, me);
        e.call(NODE_UPDATE, &args![node, f.at(-0x8c)]);
        e.call(MATRIX_CONSTRUCTOR, &args![f.at(-0xc0)]);
        let orientation =
            tes_object_refr_get_orientation(e, Ptr::new(me), Ptr::new(f.at(-0xe4))).addr();
        copy_words(e, f.at(-0xc0), orientation, 9);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        copy_words(e, f.at(-0x9c), position, 3);
        e.mem.set_f32(f.at(-0x90), 1.0);
        match typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, primitive)) {
            1 => {
                // ExtraPrimitive bounds (00413fc0 copies the three floats at +0x18)
                let half = e.call(0x0041_3fc0, &args![primitive, f.at(-0x10c)]).u32();
                e.call(CONVERT_VECTOR, &args![f.at(-0x80), half]);
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    e.call(0x0056_e610, &args![object, f.at(-0x80)]).u32()
                } else {
                    0
                };
            }
            2 => {
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    let half = e.call(0x0041_3fc0, &args![primitive, f.at(-0x128)]).u32();
                    let x = e.mem.f32(half);
                    // 004a3e90 scales a length into Havok units (cdecl, float in ST0)
                    let radius = e.call(0x004a_3e90, &args![x]).f32();
                    e.call(0x0056_e950, &args![object, radius, 0u32]).u32()
                } else {
                    0
                };
            }
            3 => {
                e.call(0x0041_3fc0, &args![primitive, f.at(-0xf4)]);
                let fourth: f32 = e.global(0x0101_3ea4);
                e.mem.set_f32(f.at(-0xf0), fourth);
                e.call(CONVERT_VECTOR, &args![f.at(-0x80), f.at(-0xf4)]);
                let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
                shape = if object != 0 {
                    e.call(0x0056_e610, &args![object, f.at(-0x80)]).u32()
                } else {
                    0
                };
            }
            _ => {}
        }
        // the bhkRigidBodyCinfo
        let cinfo = f.at(-0x210);
        e.call(0x00c8_f510, &args![cinfo]);
        fn_0056f110(e, Ptr::new(cinfo), shape);
        let extra = extra_list(e, me);
        let collision_data = e.call(0x0042_11a0, &args![extra]).u32();
        let layer = if collision_data != 0 {
            typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, collision_data)
            )
        } else {
            3
        };
        fn_0056f0f0(e, Ptr::new(cinfo), 0x3_0000 | layer);
        e.call(0x0056_d360, &args![cinfo, 5u32]);
        // BSXFlags extra on the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x10u32]).u32();
        let flags = if object != 0 {
            e.call(0x00c4_2f70, &args![object]).u32()
        } else {
            0
        };
        e.call(0x0051_9230, &args![flags, 2u32, 1u32]);
        let node = node_of(e, me);
        e.call(NODE_ADD_EXTRA_DATA, &args![node, flags]);
        // the body
        let object = e.call(NI_OPERATOR_NEW, &args![0x1cu32]).u32();
        let body = if object != 0 {
            e.call(0x0056_d380, &args![object, cinfo]).u32()
        } else {
            0
        };
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x250)));
        e.call(QUATERNION_CONSTRUCTOR, &args![f.at(-0x260)]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x270)));
        let node = node_of(e, me);
        e.call(0x0056_d230, &args![node, f.at(-0x270)]);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        e.call(CONVERT_VECTOR, &args![f.at(-0x250), position]);
        e.call(CONVERT_ROTATION, &args![f.at(-0x260), f.at(-0x270)]);
        e.vcall(body, 0xdc, &args![f.at(-0x250)]);
        e.vcall(body, 0xe0, &args![f.at(-0x260)]);
        let node = node_of(e, me);
        e.call(0x00c8_5c10, &args![body, node, 0u32]);
        e.vcall(body, 0x9c, &args![world]);
        // the collision object tying the body to the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
        let collision_object = if object != 0 {
            let node = node_of(e, me);
            e.call(0x0056_d580, &args![object, node]).u32()
        } else {
            0
        };
        e.call(0x00c6_b980, &args![collision_object, body]);
        e.call(0x0056_d730, &args![cinfo]);
    });
}

// Translated from 0056f0f0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Sets the collision filter info of a `bhkRigidBodyCinfo` (`this`): the
/// word at `+0` and its `hk` copy at `+0x20`.
// Typed from 0056f0f0
pub fn fn_0056f0f0(e: &mut Engine, this: Ptr, filter_info: u32) {
    e.mem.set_u32(this.addr(), filter_info);
    e.mem.set_u32(this.addr() + 0x20, filter_info);
}

// Translated from 0056f110 (decompiled, FalloutNV.exe 1.4.0.525)
/// Sets the shape of a `bhkRigidBodyCinfo` (`this`): the word at `+4`
/// gets what `004ae750` returns for `shape`, and the `hk` copy at `+0x24` the same.
// Typed from 0056f110
pub fn fn_0056f110(e: &mut Engine, this: Ptr, shape: u32) {
    let havok_shape = e.call(0x004a_e750, &args![shape]).u32();
    e.mem.set_u32(this.addr() + 4, havok_shape);
    let copy = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr() + 0x24, copy);
}

// Translated from 0056f140 (decompiled, FalloutNV.exe 1.4.0.525)
/// Builds the Havok collision of a reference whose primitive extra describes
/// a box and registers it (the bounding-volume variant of `0056eab0`).
// Typed from 0056f140
pub fn fn_0056f140(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let extra = extra_list(e, me);
    let primitive = e.call(GET_PRIMITIVE, &args![extra]).u32();
    let cell = parent_cell(e, me);
    let world = if cell != 0 {
        let cell = parent_cell(e, me);
        e.call(0x0045_43c0, &args![cell]).u32()
    } else {
        0
    };
    if world == 0 {
        return;
    }
    with_frame(e, |e, f| {
        e.call(0x0056_ded0, &args![f.at(-0x70)]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x80)));
        e.call(0x0056_7490, &args![me, 1.0f32]);
        let node = node_of(e, me);
        e.call(0x0044_0490, &args![node, 1.0f32]);
        e.call(
            UPDATE_DATA_CONSTRUCTOR,
            &args![f.at(-0x8c), 0.0f32, 0u32, 0u32],
        );
        let node = node_of(e, me);
        e.call(NODE_UPDATE, &args![node, f.at(-0x8c)]);
        e.call(MATRIX_CONSTRUCTOR, &args![f.at(-0xc0)]);
        let orientation =
            tes_object_refr_get_orientation(e, Ptr::new(me), Ptr::new(f.at(-0xe4))).addr();
        copy_words(e, f.at(-0xc0), orientation, 9);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        copy_words(e, f.at(-0x9c), position, 3);
        e.mem.set_f32(f.at(-0x90), 1.0);
        // the dead store of 0x15 at ebp-0xe8 is not kept
        let half = e.call(0x0041_3fc0, &args![primitive, f.at(-0xf4)]).u32();
        e.call(CONVERT_VECTOR, &args![f.at(-0x80), half]);
        // the box
        let object = e.call(HAVOK_ALLOCATE, &args![0x30u32]).u32();
        let box_shape = if object != 0 {
            let radius: f32 = e.global(0x011b_153c);
            e.call(0x00c9_ddb0, &args![object, f.at(-0x80), radius])
                .u32()
        } else {
            0
        };
        // its 0x10-byte companion
        let object = e.call(HAVOK_ALLOCATE, &args![0x10u32]).u32();
        let companion = if object != 0 {
            fn_0056f690(e, Ptr::new(object)).addr()
        } else {
            0
        };
        // the wrapping shape
        let object = e.call(HAVOK_ALLOCATE, &args![0x1cu32]).u32();
        let wrapped = if object != 0 {
            e.call(0x00c9_d990, &args![object, box_shape, companion])
                .u32()
        } else {
            0
        };
        let cinfo = f.at(-0x200);
        e.call(0x00c8_f510, &args![cinfo]);
        e.mem.set_u32(cinfo + 4, wrapped);
        e.call(0x0056_d360, &args![cinfo, 5u32]);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x210)));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, f.at(-0x220)));
        e.call(QUATERNION_CONSTRUCTOR, &args![f.at(-0x230)]);
        let node = node_of(e, me);
        e.call(0x0056_d230, &args![node, f.at(-0x220)]);
        let position = e.vcall(me, 0x1f4, &args![]).u32();
        e.call(CONVERT_VECTOR, &args![f.at(-0x210), position]);
        e.call(CONVERT_ROTATION, &args![f.at(-0x230), f.at(-0x220)]);
        e.call(0x0056_d300, &args![cinfo, f.at(-0x210)]);
        e.call(0x0056_d320, &args![cinfo, f.at(-0x230)]);
        // the collision filter info 0x50000 | 0x15
        e.mem.set_u32(cinfo, 0x5_0000 | 0x15);
        // the body
        let object = e.call(NI_OPERATOR_NEW, &args![0x1cu32]).u32();
        let body = if object != 0 {
            e.call(0x0056_d380, &args![object, cinfo]).u32()
        } else {
            0
        };
        // the collision object
        let object = e.call(NI_OPERATOR_NEW, &args![0x14u32]).u32();
        let collision_object = if object != 0 {
            let node = node_of(e, me);
            e.call(0x0056_d580, &args![object, node]).u32()
        } else {
            0
        };
        // BSXFlags on the node
        let object = e.call(NI_OPERATOR_NEW, &args![0x10u32]).u32();
        let flags = if object != 0 {
            e.call(0x00c4_2f70, &args![object]).u32()
        } else {
            0
        };
        e.call(0x0051_9230, &args![flags, 2u32, 1u32]);
        let node = node_of(e, me);
        e.call(NODE_ADD_EXTRA_DATA, &args![node, flags]);
        e.call(0x00c6_b980, &args![collision_object, body]);
        let node = node_of(e, me);
        e.call(0x00c8_5c10, &args![body, node, 0u32]);
        e.call(0x0056_d2c0, &args![world, body]);
        e.call(0x0056_d730, &args![cinfo]);
    });
}

// Translated from 0056f690 (decompiled, FalloutNV.exe 1.4.0.525)
/// Constructor of the 0x10-byte Havok companion object of `0056f140`: runs
/// the base constructor `0056d610` and sets its own vtable (`01030dc0`).
/// Returns `this`.
// Typed from 0056f690
pub fn fn_0056f690(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(0x0056_d610, &args![this]);
    e.mem.set_u32(this.addr(), 0x0103_0dc0);
    this
}

// Translated from 0056f6b0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Asks the base object of the reference, when it has one, its virtual at
/// `+0xa0` and returns the answer as a bool (false without a base object).
// Typed from 0056f6b0
pub fn fn_0056f6b0(e: &mut Engine, this: Ptr) -> bool {
    if base_form(e, this.addr()) == 0 {
        return false;
    }
    let base = base_form(e, this.addr());
    e.vcall(base, 0xa0, &args![]).bool()
}

// Translated from 0056f700 (decompiled, FalloutNV.exe 1.4.0.525)
/// Brings the 3D of a reference up to date after a load or enable.
// Typed from 0056f700
pub fn fn_0056f700(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut saving_other = false;
    if e.call(0x0044_4ed0, &args![me]).bool() && base_form(e, me) != 0 {
        let base = base_form(e, me);
        if form_type(e, base) != 0x1e {
            saving_other = true;
        }
    }
    let node = get_3d(e, me);
    if (node == 0 || e.call(0x0056_51e0, &args![me]).bool())
        && !e.call(0x0044_5750, &args![model_loader(e), me]).bool()
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, me))
        && !saving_other
    {
        if !typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, me)) {
            if is_actor(e, me) {
                let actor = me;
                if actor != 0 {
                    e.vcall(actor, 0x240, &args![]);
                    e.call(0x0096_f400, &args![OBJECT_PROCESS_LISTS, actor]);
                }
            }
            let cell = parent_cell(e, me);
            let tes = e.global::<u32>(GLOBAL_TES);
            let priority = e.call(0x0045_8be0, &args![tes, cell, 0u32]).u32();
            e.call(0x0044_4850, &args![model_loader(e), me, priority, 1u32]);
        } else {
            let loading = e.global::<u32>(GLOBAL_LOADING_OBJECT);
            if !e.call(0x0042_ce10, &args![loading]).bool() {
                let extra = extra_list(e, me);
                e.call(0x005a_c190, &args![me, extra]);
                let extra = extra_list(e, me);
                e.call(0x005a_c750, &args![me, extra, 0x1000u32]);
            }
        }
    }
    if get_3d(e, me) != 0 {
        // the NiUpdateData local at ebp-0x18 (time 0.0)
        e.with_stack(0xc, |e, point| {
            e.call(UPDATE_DATA_CONSTRUCTOR, &args![point, 0.0f32, 0u32, 0u32]);
            let node = get_3d(e, me);
            e.call(NODE_UPDATE, &args![node, point]);
            let actor = is_actor(e, me);
            if actor {
                e.call(0x008b_6ae0, &args![me]);
                let extra = extra_list(e, me);
                e.call(0x0042_2bc0, &args![extra, me]);
            }
            e.vcall(me, 0x1c4, &args![]);
            if actor {
                e.call(0x008a_1a70, &args![me]);
                e.call(0x008b_65f0, &args![me]);
            } else {
                let extra = extra_list(e, me);
                e.call(0x0042_2bc0, &args![extra, me]);
            }
        });
    } else {
        let extra = extra_list(e, me);
        if e.call(GET_PRIMITIVE, &args![extra]).u32() != 0 {
            e.vcall(me, 0x1c4, &args![]);
        }
    }
}

/// `TESObjectREFR::FindReferenceFor3D` (Xbox PDB), cdecl: the reference a
/// node (or one of its ancestors) belongs to.
pub fn tes_object_refr_find_reference_for_3d(e: &mut Engine, node: u32) -> u32 {
    let mut found = 0u32;
    let mut first_person_root = 0u32;
    let player = e.global::<u32>(GLOBAL_PLAYER);
    if player != 0 {
        first_person_root = e.call(0x0095_0bb0, &args![player, 1u32]).u32();
    }
    let mut current = node;
    while current != 0 {
        if current == first_person_root {
            return e.global::<u32>(GLOBAL_PLAYER);
        }
        let owner = e.vcall(current, 0x10, &args![]).u32();
        if owner != 0 {
            found = e.call(0x009a_d610, &args![owner]).u32();
            if found != 0 {
                if base_form(e, found) != 0 {
                    let base = base_form(e, found);
                    if form_type(e, base) == 0x29 {
                        let parent = e.call(super::NODE_PARENT, &args![current]).u32();
                        let deeper = e.call(0x0056_f930, &args![parent]).u32();
                        if deeper != 0 {
                            found = deeper;
                        }
                    }
                }
                return found;
            }
        }
        current = e.call(super::NODE_PARENT, &args![current]).u32();
    }
    found
}

// Translated from 0056fa00 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetOrientation` (Xbox PDB): writes the 3x3 rotation
/// matrix (nine floats) of the reference's angles to `out`.
// Typed from 0056fa00
pub fn tes_object_refr_get_orientation(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let me = this.addr();
    e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        // OBJ_REFR::Angle (Xbox PDB) +0x24 / +0x28 / +0x2c
        let angle_z = e.mem.f32(me + 0x2c);
        if is_actor(e, me) {
            e.call(
                super::MATRIX_FROM_EULER,
                &args![matrix, 0.0f32, 0.0f32, angle_z],
            );
        } else {
            let angle_x = e.mem.f32(me + 0x24);
            let angle_y = e.mem.f32(me + 0x28);
            e.call(
                super::MATRIX_FROM_EULER,
                &args![matrix, angle_x, angle_y, angle_z],
            );
        }
        copy_words(e, out.addr(), matrix.addr(), 9);
    });
    out
}

// Translated from 0056fa90 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::SetOrientation` (Xbox PDB): the rotation matrix, passed
/// by value (nine words), is converted back into the reference's three angles.
// Typed from 0056fa90
#[allow(clippy::too_many_arguments)]
pub fn tes_object_refr_set_orientation(
    e: &mut Engine,
    this: Ptr,
    m0: u32,
    m1: u32,
    m2: u32,
    m3: u32,
    m4: u32,
    m5: u32,
    m6: u32,
    m7: u32,
    m8: u32,
) {
    let me = this.addr();
    e.with_stack(0x24, |e, matrix| {
        for (i, word) in [m0, m1, m2, m3, m4, m5, m6, m7, m8].into_iter().enumerate() {
            #[allow(clippy::cast_possible_truncation)] // Index times 4 bytes, fits in u32.
            let offset = 4 * i as u32;
            e.mem.set_u32(matrix.addr() + offset, word);
        }
        e.call(
            super::MATRIX_TO_EULER,
            &args![matrix, me + 0x24, me + 0x28, me + 0x2c],
        );
    });
}

// Translated from 0056fac0 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::MultipleMatrixByRace` (Xbox PDB): copies the matrix to `out`.
// Typed from 0056fac0
pub fn tes_object_refr_multiple_matrix_by_race(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    matrix: Ptr,
) -> Ptr {
    // OBJ_REFR::pObjectReference (Xbox PDB) +0x20
    let base = e.mem.u32(this.addr() + 0x20);
    form_type(e, base);
    copy_words(e, out.addr(), matrix.addr(), 9);
    out
}

// Translated from 0056fb10 (decompiled, FalloutNV.exe 1.4.0.525)
/// Writes the minimum corner of the reference's 3D bound to `out`.
// Typed from 0056fb10
pub fn fn_0056fb10(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let node = get_3d(e, this.addr());
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea10,
        super::SCRATCH_BOUND_MIN,
    ))
}

// Translated from 0056fba0 (decompiled, FalloutNV.exe 1.4.0.525)
/// Writes the maximum corner of the reference's 3D bound to `out`.
// Typed from 0056fba0
pub fn fn_0056fba0(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let node = get_3d(e, this.addr());
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea50,
        super::SCRATCH_BOUND_MAX,
    ))
}

// Translated from 0056fc30 (decompiled, FalloutNV.exe 1.4.0.525)
/// `TESObjectREFR::GetBoundMax` (Xbox PDB), cdecl: the maximum corner of
/// the bound of `node` written to `out`.
// Typed from 0056fc30
pub fn tes_object_refr_get_bound_max(e: &mut Engine, out: Ptr, node: u32) -> Ptr {
    Ptr::new(super::bound_corner(
        e,
        out.addr(),
        node,
        0x0050_ea50,
        super::SCRATCH_BOUND_MAX,
    ))
}
