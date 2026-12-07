//! `BSTreeNode`, a placed tree in the scene graph: a fade node with a child for the branches, one for
//! the leaves and one for the billboard, and the geometry of each level of detail under them.
//!
//! The per-frame passes and the visibility of the parts are in [`super::trees`], what touches the
//! leaves in [`super::tree_contacts`].

use super::trees::{self, SLOT_BILLBOARD_NODE, SLOT_BRANCH_NODE, SLOT_LEAF_NODE};
use super::{children, node, tree_collision, tree_model, FAMILY};
use crate::culling::layout::{NiNode, NiNodeImage};
use crate::{ai_queries, animation, cell_refs, crt, image};
use engine_core::ptr::{Inline, Ptr};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};
use tree_model::{assign, pointer, release_pointer, BSTreeModel};

/// `BSFadeNode`'s constructor, destructor and `SetLODMultType`.
const FADE_NODE_CONSTRUCT: u32 = 0x00b4_e150;
const FADE_NODE_DESTRUCT: u32 = 0x00b4_e1e0;
const SET_LOD_MULTIPLIER_TYPE: u32 = 0x00b4_dec0;
/// `NiAVObject`'s selective update flag, its rotation from an angle and an axis, and its properties.
const SET_SELECTIVE_UPDATE: u32 = 0x0049_02f0;
const SET_ROTATION: u32 = 0x0064_04b0;
pub(super) const ATTACH_PROPERTY: u32 = 0x0043_9410;
const REMOVE_PROPERTY: u32 = 0x00a5_b230;
/// `NiBillboardNode`'s constructor and mode.
const BILLBOARD_NODE_CONSTRUCT: u32 = 0x0051_cf00;
const SET_BILLBOARD_MODE: u32 = 0x0051_d000;
const ADD_EXTRA_DATA: u32 = 0x00a5_bca0;
/// `bhkNiCollisionObject::SetWorldObject`.
pub(super) const SET_WORLD_OBJECT: u32 = 0x00c6_b980;
/// The Ni allocator (`cdecl(size)`) and its sized delete (`cdecl(block, size)`).
const NI_ALLOCATE: u32 = 0x00aa_13e0;
pub(super) const NI_DELETE: u32 = 0x00aa_1460;
/// The compiler's vector constructor iterator (`stdcall`), with `NiPointer`'s constructor and
/// destructor.
const CONSTRUCT_VECTOR: u32 = 0x00ec_782f;
const POINTER_CONSTRUCT: u32 = 0x0066_94e0;
const POINTER_DESTRUCT: u32 = 0x0045_cec0;
/// `BSStringT`'s constructor and destructor.
const STRING_CONSTRUCT: u32 = 0x0040_37b0;
const STRING_DESTRUCT: u32 = 0x0040_37d0;
/// `NiNode::GetViewerStrings`, `NiGetViewerString` (`cdecl`), the string list's append and the
/// bounded format (`cdecl(buffer, size, format, ..)`).
const NODE_VIEWER_STRINGS: u32 = 0x00a5_ea70;
const VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_ADD: u32 = 0x0096_a610;
const FORMAT: u32 = 0x0040_6d00;

const VTABLE: u32 = 0x0106_68e4;
const RTTI: u32 = 0x011d_5e70;
/// `-pi/2`, a float.
const MINUS_HALF_PI: u32 = 0x0101_6b78;
/// `"BSTreeNode"`, `"Type = Instance"`, `"Type = Base"`, `"Seed = %d"` and `"-No Model-"`.
const TEXT_CLASS: u32 = 0x0106_6f40;
const TEXT_INSTANCE: u32 = 0x0106_6f30;
const TEXT_BASE: u32 = 0x0106_6f24;
const TEXT_SEED: u32 = 0x0106_6f18;
const TEXT_NO_MODEL: u32 = 0x0106_6f0c;
const LINE_SIZE: u32 = 0x20;

/// `SetLODMultType`'s value for trees.
const LOD_MULTIPLIER_TREES: u32 = 6;
/// `NiBillboardNode::ROTATE_ABOUT_UP`.
const ROTATE_ABOUT_UP: u32 = 1;
/// The bytes of a tree node, of its parts, and of its collision object.
pub(super) const TREE_NODE_SIZE: u32 = 0xf8;
const NODE_SIZE: u32 = 0xac;
const BILLBOARD_NODE_SIZE: u32 = 0xb4;
const COLLISION_OBJECT_SIZE: u32 = 0x14;
/// `NiProperty`'s kind of a texturing property.
const PROPERTY_TEXTURING: u32 = 5;
/// `NiNode::AttachChild` and `NiNode::DetachChild`, and `NiCollisionObject::SetSceneNode`.
const SLOT_ATTACH_CHILD: u32 = 0xdc;
const SLOT_DETACH_CHILD: u32 = 0xe8;
const SLOT_SET_SCENE_NODE: u32 = 0x8c;
/// `BSTreeManager::spHavokFlags`.
const MANAGER_HAVOK_FLAGS: u32 = 0x10;

image! {
    /// `BSTreeNode` (Xbox PDB).
    pub struct BSTreeNode / TreeNodeImage: 0xf8 {
        0x00 base: Inline<NiNode> = NiNodeImage,
        /// The rest of `BSFadeNode`.
        0xac fade: [u32; 14],
        /// `NiPointer<BSTreeModel>`.
        0xe4 spTreeModel: Ptr = u32,
        /// Arrays of `NiPointer<NiGeometry>`, each with its count in the word before it.
        0xe8 pspBranchLevels: Ptr = u32,
        0xec pspLeafLevels: Ptr = u32,
        /// `NiPointer<NiTriShape>`.
        0xf0 spBillboard: Ptr = u32,
        /// When the bodies in the leaves are looked at next, as [`trees::timer_fires`] keeps it.
        0xf4 fTimer: f32 = f32,
    }
}

/// The address of the node's counted pointer to its model.
pub(super) fn model_pointer(this: Ptr<BSTreeNode>) -> u32 {
    this.addr() + BSTreeNode::spTreeModel.off
}

fn billboard_pointer(this: Ptr<BSTreeNode>) -> u32 {
    this.addr() + BSTreeNode::spBillboard.off
}

/// `new` of `size` bytes from the Ni allocator: what `construct` makes of the block, 0 without one.
pub(super) fn create(
    e: &mut Engine,
    size: u32,
    construct: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    match e.call(NI_ALLOCATE, &args![size]).u32() {
        0 => 0,
        block => construct(e, block),
    }
}

/// The parts of a tree that have levels of detail.
#[derive(Clone, Copy)]
enum Part {
    Branches,
    Leaves,
}

impl Part {
    /// The address of the node's array of this part's levels.
    fn levels(self, this: Ptr<BSTreeNode>) -> u32 {
        this.addr()
            + match self {
                Part::Branches => BSTreeNode::pspBranchLevels.off,
                Part::Leaves => BSTreeNode::pspLeafLevels.off,
            }
    }

    /// How many levels the node's model has.
    fn count(self, e: &mut Engine, this: Ptr<BSTreeNode>) -> u16 {
        let model = Ptr::new(pointer(e, model_pointer(this)));
        match self {
            Part::Branches => {
                typed_call!(FAMILY, 0x0066_9990, trees::model_branch_levels(e, model))
            }
            Part::Leaves => typed_call!(FAMILY, 0x0066_99d0, trees::model_leaf_levels(e, model)),
        }
    }

    /// The slot that answers the parent of this part's geometry.
    fn parent_slot(self) -> u32 {
        match self {
            Part::Branches => SLOT_BRANCH_NODE,
            Part::Leaves => SLOT_LEAF_NODE,
        }
    }
}

fn level_pointer(e: &Engine, levels: u32, level: u16) -> u32 {
    e.mem.u32(levels).wrapping_add(4 * u32::from(level))
}

// Typed from 0066b120
/// `BSTreeNode::BSTreeNode` (`thiscall(this, model, body)`, `RET 8`): without a `body` the tree
/// collides with the model's. The exe sets up the billboard node and the collision object even when
/// their allocation failed.
pub fn construct(e: &mut Engine, this: Ptr<BSTreeNode>, model: u32, body: u32) -> Ptr<BSTreeNode> {
    e.call(FADE_NODE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr(), VTABLE);
    for at in [model_pointer(this), billboard_pointer(this)] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(at), Ptr::NULL)
        );
    }
    e.call(SET_LOD_MULTIPLIER_TYPE, &args![this, LOD_MULTIPLIER_TREES]);
    assign(e, model_pointer(this), model);
    e.call(SET_SELECTIVE_UPDATE, &args![this, 1u32]);

    for index in 0..2 {
        let part = create(e, NODE_SIZE, |e, block| {
            typed_call!(FAMILY, 0x00a5_ecb0, node::node_new(e, Ptr::new(block), 0)).addr()
        });
        set_child(e, this, index, part);
    }
    let billboard = create(e, BILLBOARD_NODE_SIZE, |e, block| {
        e.call(BILLBOARD_NODE_CONSTRUCT, &args![block]).u32()
    });
    e.call(SET_BILLBOARD_MODE, &args![billboard, ROTATE_ABOUT_UP]);
    let angle = x87_quiet_bits(e.global::<u32>(MINUS_HALF_PI));
    e.call(
        SET_ROTATION,
        &args![billboard, angle, 1.0f32, 0.0f32, 0.0f32],
    );
    set_child(e, this, 2, billboard);

    for part in [Part::Branches, Part::Leaves] {
        create_levels(e, this, part);
    }
    assign(e, billboard_pointer(this), 0);
    let flags = typed_call!(FAMILY, 0x0066_b660, havok_flags(e));
    e.call(ADD_EXTRA_DATA, &args![this, flags]);

    if world_object(e, this, body) != 0 {
        let collision = create(e, COLLISION_OBJECT_SIZE, |e, block| {
            typed_call!(
                FAMILY,
                0x0066_b640,
                tree_collision::construct_collision_object(e, Ptr::new(block))
            )
            .addr()
        });
        let object = world_object(e, this, body);
        e.call(SET_WORLD_OBJECT, &args![collision, object]);
        e.vcall(collision, SLOT_SET_SCENE_NODE, &args![this]);
    }
    e.set(this, BSTreeNode::fTimer, 0.0);
    this
}

fn set_child(e: &mut Engine, this: Ptr<BSTreeNode>, index: u32, child: u32) {
    typed_call!(
        FAMILY,
        0x00a9_3ea0,
        children::set_at_dropping(e, this.cast(), index, child)
    );
}

/// `body`, or the model's when there is none.
fn world_object(e: &mut Engine, this: Ptr<BSTreeNode>, body: u32) -> u32 {
    if body != 0 {
        return body;
    }
    let model = Ptr::<BSTreeModel>::new(pointer(e, model_pointer(this)));
    typed_call!(FAMILY, 0x0066_a630, tree_model::rigid_body(e, model))
}

/// Gives the node its array of null pointers for a part's levels, or none when the model has no
/// levels.
fn create_levels(e: &mut Engine, this: Ptr<BSTreeNode>, part: Part) {
    let levels = part.levels(this);
    let count = part.count(e, this);
    if count == 0 {
        e.mem.set_u32(levels, 0);
        return;
    }
    let words = u32::from(count);
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 4 * words + 4)
    )
    .addr();
    let array = if block == 0 {
        0
    } else {
        e.mem.set_u32(block, words);
        let array = block.wrapping_add(4);
        e.call(
            CONSTRUCT_VECTOR,
            &args![array, 4u32, words, POINTER_CONSTRUCT, POINTER_DESTRUCT],
        );
        array
    };
    e.mem.set_u32(levels, array);
    for level in 0..count {
        let at = level_pointer(e, levels, level);
        assign(e, at, 0);
    }
}

// Typed from 0066b5b0
/// `BSTreeNode::GetRTTI` (`thiscall(this)`).
pub fn rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 0066b620
/// `BSTreeNode::GetBillboard` (`thiscall(this)`).
pub fn billboard(e: &mut Engine, this: Ptr<BSTreeNode>) -> u32 {
    pointer(e, billboard_pointer(this))
}

// Typed from 0066b660
/// The `BSXFlags` every tree node carries as extra data (`cdecl`, no words).
pub fn havok_flags(e: &mut Engine) -> u32 {
    let manager = typed_call!(FAMILY, 0x0066_4840, trees::tree_manager(e, 1));
    pointer(e, manager.addr().wrapping_add(MANAGER_HAVOK_FLAGS))
}

// Typed from 0066b680
/// `BSTreeNode`'s scalar deleting destructor (`thiscall(this, flags)`, `RET 4`).
pub fn delete(e: &mut Engine, this: Ptr<BSTreeNode>, flags: u32) -> Ptr<BSTreeNode> {
    typed_call!(FAMILY, 0x0066_b6c0, destruct(e, this));
    if flags & 1 != 0 {
        e.call(NI_DELETE, &args![this, TREE_NODE_SIZE]);
    }
    this
}

// Typed from 0066b6c0
/// `BSTreeNode::~BSTreeNode` (`thiscall(this)`).
pub fn destruct(e: &mut Engine, this: Ptr<BSTreeNode>) {
    e.mem.set_u32(this.addr(), VTABLE);
    for part in [Part::Branches, Part::Leaves] {
        let levels = part.levels(this);
        let array = e.mem.u32(levels);
        if array != 0 {
            typed_call!(
                FAMILY,
                0x0066_7120,
                tree_model::delete_pointer_array(e, Ptr::new(array), 3)
            );
            e.mem.set_u32(levels, 0);
        }
    }
    release_pointer(e, billboard_pointer(this));
    release_pointer(e, model_pointer(this));
    e.call(FADE_NODE_DESTRUCT, &args![this]);
}

/// Makes `geometry` a level of a part, in place of what was there.
fn add_level(e: &mut Engine, this: Ptr<BSTreeNode>, part: Part, level: u16, geometry: u32) -> bool {
    let levels = part.levels(this);
    if pointer(e, model_pointer(this)) == 0 || e.mem.u32(levels) == 0 || geometry == 0 {
        return false;
    }
    if level >= part.count(e, this) {
        return false;
    }
    let parent = e.vcall(this.addr(), part.parent_slot(), &args![]).u32();
    if parent == 0 {
        return false;
    }
    replace_child(e, parent, geometry, |e| level_pointer(e, levels, level));
    true
}

/// Puts `child` under `parent` and into a counted pointer, in place of the child it held. `at` gives
/// the pointer's address, which the exe works out again for each use.
fn replace_child(e: &mut Engine, parent: u32, child: u32, at: impl Fn(&Engine) -> u32) {
    let held = at(e);
    if pointer(e, held) != 0 {
        let held = at(e);
        let old = pointer(e, held);
        e.vcall(parent, SLOT_DETACH_CHILD, &args![old]);
    }
    e.vcall(parent, SLOT_ATTACH_CHILD, &args![child, 1u32]);
    let held = at(e);
    assign(e, held, child);
}

/// An unused `BSStringT` the exe makes and destroys around `body`.
fn with_string(e: &mut Engine, body: impl FnOnce(&mut Engine) -> bool) -> bool {
    e.with_stack(8, |e, string| {
        e.call(STRING_CONSTRUCT, &args![string]);
        let answer = body(e);
        e.call(STRING_DESTRUCT, &args![string]);
        answer
    })
}

// Typed from 0066b8b0
/// `BSTreeNode::AddBranchLevel` (`thiscall(this, level, geometry)`, `RET 8`): false when the model
/// has no such level.
pub fn add_branch_level(e: &mut Engine, this: Ptr<BSTreeNode>, level: u16, geometry: u32) -> bool {
    with_string(e, |e| add_level(e, this, Part::Branches, level, geometry))
}

// Typed from 0066ba30
/// `BSTreeNode::AddLeafLevel` (`thiscall(this, level, geometry)`, `RET 8`): false when the model has
/// no such level.
pub fn add_leaf_level(e: &mut Engine, this: Ptr<BSTreeNode>, level: u16, geometry: u32) -> bool {
    with_string(e, |e| add_level(e, this, Part::Leaves, level, geometry))
}

// Typed from 0066bbb0
/// `BSTreeNode::SetBillboard` (`thiscall(this, billboard)`, `RET 4`).
pub fn set_billboard(e: &mut Engine, this: Ptr<BSTreeNode>, billboard: u32) {
    if billboard == 0 {
        return;
    }
    let parent = e.vcall(this.addr(), SLOT_BILLBOARD_NODE, &args![]).u32();
    if parent != 0 {
        replace_child(e, parent, billboard, |_| billboard_pointer(this));
    }
}

// Typed from 0066bec0
/// `BSTreeNode::SetTexturePropOnBillboard` (`thiscall(this, property)`, `RET 4`): whether the
/// billboard's property changed.
pub fn set_billboard_property(e: &mut Engine, this: Ptr<BSTreeNode>, property: u32) -> bool {
    let held = billboard_pointer(this);
    if pointer(e, held) == 0 || property == 0 {
        return false;
    }
    let billboard = pointer(e, held);
    let current = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, billboard, PROPERTY_TEXTURING as i32)
    );
    if current != 0 {
        if current == property {
            return false;
        }
        let billboard = pointer(e, held);
        e.call(REMOVE_PROPERTY, &args![billboard, PROPERTY_TEXTURING]);
    }
    let billboard = pointer(e, held);
    e.call(ATTACH_PROPERTY, &args![billboard, property]);
    true
}

// Typed from 0066d880
/// `BSTreeNode::GetViewerStrings` (`thiscall(this, strings)`, `RET 4`): the lines a scene viewer
/// shows for the node, each a new block the list takes.
pub fn viewer_strings(e: &mut Engine, this: Ptr<BSTreeNode>, strings: u32) {
    e.call(NODE_VIEWER_STRINGS, &args![this, strings]);
    // The list takes a string by the address of a pointer to it.
    e.with_stack(8, |e, held| {
        let (class, line) = (held.addr() + 4, held.addr());
        let text = e.call(VIEWER_STRING, &args![TEXT_CLASS]).u32();
        e.mem.set_u32(class, text);
        e.call(STRINGS_ADD, &args![strings, class]);

        if pointer(e, model_pointer(this)) == 0 {
            add_line(e, strings, line, |_| (TEXT_NO_MODEL, None));
            return;
        }
        add_line(e, strings, line, |e| {
            let model = Ptr::<BSTreeModel>::new(pointer(e, model_pointer(this)));
            if typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, model)) {
                (TEXT_INSTANCE, None)
            } else {
                (TEXT_BASE, None)
            }
        });
        add_line(e, strings, line, |e| {
            let model = pointer(e, model_pointer(this));
            let seed = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, model)
            );
            (TEXT_SEED, Some(seed))
        });
    });
}

/// Adds a new line to the list: what `text` answers is its format and the word it shows.
fn add_line(
    e: &mut Engine,
    strings: u32,
    held: u32,
    text: impl FnOnce(&mut Engine) -> (u32, Option<u32>),
) {
    let line = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, LINE_SIZE)
    );
    e.mem.set_u32(held, line.addr());
    match text(e) {
        (format, None) => e.call(FORMAT, &args![line, LINE_SIZE, format]),
        (format, Some(word)) => e.call(FORMAT, &args![line, LINE_SIZE, format, word]),
    };
    e.call(STRINGS_ADD, &args![strings, held]);
}
