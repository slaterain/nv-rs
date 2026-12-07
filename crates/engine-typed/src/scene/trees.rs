//! The SpeedTree trees' part of the scene graph's update, which every loaded tree runs each frame
//! (44 trees a frame on the Goodsprings street, many more in a wooded exterior): `BSTreeNode`'s
//! update passes (`UpdateSelectedDownwardPass` `0066c070`, `UpdateDownwardPass` `0066bf80`), the
//! staggered timer of its falling leaves (`0066ca50`), the tree model's per-frame level of detail
//! (`BSTreeModel::Update` `00669a10`, with its branch and leaf level counts `00669990`, `006699d0`),
//! which shows each part of the tree with its alpha through the node's visibility setters
//! (`SetVisibilityForBranches`/`Leaves`/`Billboards` `0066bc40`, `0066bc90`, `0066bce0`,
//! `SetVisibilityOnBranch`/`Leaf`/`Billboard` `0066bd30`, `0066bdb0`, `0066be30`) and its part
//! getters (`GetBranchNode`/`LeafNode`/`BillboardNode` `0066b5c0`, `0066b5e0`, `0066b600`,
//! `GetBranchLevel`/`LeafLevel` `0066b7d0`, `0066b840`); the tree manager's switches the update
//! and the culling read (`0054ee20`, the trees setting `0051d740`, `BSTreeManager::GetSingleton`
//! `00664840`, `AreLeavesVisible` `005b9790`, the level forced to 1 `00669fb0`); and the object
//! flags the setters change (`SetAppCulled` `00450f90` over `NiAVObject`'s flag setter `0043b370`).
//!
//! The SpeedTree side is [`super::speedtree`]. A node's virtual slots are answered in place when
//! they hold `BSTreeNode`'s own bodies; any other goes through the vtable. `UpdateBSTreeNode` (slot
//! +0x144) is in [`super::tree_contacts`]. The leaf geometry (`00b0ad00`) uses a typed call into the
//! SpeedTree family. The leaf angle table (`00b08af0`) and the heap context
//! scope (`00404eb0`, `00404ee0`) use typed calls in the scene family.
//!
//! **Floats.** The timer is x87 arithmetic between stores, done through engine-core's x87 steps (each
//! rounded to the running control word's precision); the alphas are chopped from the record's floats
//! as the exe's `FISTP` under a truncating control word does; floats only moved through the x87 are
//! copied with a signalling NaN quieted.

// NaN-aware as the exe: a negated comparison takes its branch when the operands are unordered too.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::tree_node::BSTreeNode;
use super::FAMILY;
use super::{helpers, speedtree, tree_contacts};
use crate::culling::layout::{NiAVObject, NiNode};
use crate::{cell_refs, dispatch, slot_target};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    fistp_chop, x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, typed_call, Engine};

/// The members of `BSTreeNode` read here.
const NODE_MODEL: u32 = BSTreeNode::spTreeModel.off;
const NODE_BRANCH_LEVELS: u32 = BSTreeNode::pspBranchLevels.off;
const NODE_LEAF_LEVELS: u32 = BSTreeNode::pspLeafLevels.off;
const NODE_BILLBOARD: u32 = BSTreeNode::spBillboard.off;
const NODE_TIMER: u32 = BSTreeNode::fTimer.off;
/// `BSTreeModel`: its SpeedTree (+0xc) and leaf shader data (+0x20, a counted pointer).
const MODEL_TREE: u32 = 0xc;
const MODEL_LEAF_DATA: u32 = 0x20;
/// An object's flags (+0x30); `SetAppCulled`'s bit.
const OBJECT_FLAGS: u32 = 0x30;
const APP_CULLED: u32 = 1;
/// An alpha property's byte the visibility setters give the alpha to (`0094db80`: +0x1a).
const ALPHA_BYTE: u32 = 0x1a;

/// `BSTreeNode`'s virtual slots: the model (+0x100, `008d83e0`'s body), the part nodes (+0x104,
/// +0x108, +0x10c), the level nodes (+0x110, +0x114), the visibility setters (+0x128 to +0x13c),
/// `UpdateBSTreeNode` (+0x144).
const SLOT_MODEL: u32 = 0x100;
pub(super) const SLOT_BRANCH_NODE: u32 = 0x104;
pub(super) const SLOT_LEAF_NODE: u32 = 0x108;
pub(super) const SLOT_BILLBOARD_NODE: u32 = 0x10c;
pub(super) const SLOT_BRANCH_LEVEL: u32 = 0x110;
const SLOT_LEAF_LEVEL: u32 = 0x114;
const SLOT_BRANCHES: u32 = 0x128;
const SLOT_LEAVES: u32 = 0x12c;
const SLOT_BILLBOARDS: u32 = 0x130;
const SLOT_ON_BRANCH: u32 = 0x134;
const SLOT_ON_LEAF: u32 = 0x138;
const SLOT_ON_BILLBOARD: u32 = 0x13c;
const SLOT_UPDATE_TREE: u32 = 0x144;
/// The node's model as `008d83e0` answers it (the word at +0xe4; the engine map folds it with an AI
/// getter).
const MODEL_BODY: u32 = 0x008d_83e0;

/// The tree manager singleton (`011d5c48`), made by `00664870` (`cdecl`, one word: 0); its bytes:
/// trees on (+0x18), leaves visible (+0x19), the level of detail forced to 1 (+0x1b).
const TREE_MANAGER: u32 = 0x011d_5c48;
const MANAGER_CREATE: u32 = 0x0066_4870;
const MANAGER_TREES_ON: u32 = 0x18;
const MANAGER_LEAVES_VISIBLE: u32 = 0x19;
const MANAGER_LOD_FORCED: u32 = 0x1b;
/// The trees setting's value (`011d5ce8` +4: what `00408d60` answers for that setting).
const TREES_SETTING_VALUE: u32 = 0x011d_5cec;
/// The camera the update tests a tree's bound against (`00552380`: the word at `011d5c44`).
const UPDATE_CAMERA: u32 = 0x011d_5c44;
/// The falling leaves' timer settings: the interval (a float setting at `011d5e64`, its value at
/// +4 as `00403e20` answers it), the slot count (an integer setting at `011d5e44`, +4 as `0043d4d0`
/// answers it), and the byte counter (`011d5e3c`) that staggers the trees over the slots.
const TIMER_INTERVAL_VALUE: u32 = 0x011d_5e68;
const TIMER_SLOTS_VALUE: u32 = 0x011d_5e48;
const TIMER_COUNTER: u32 = 0x011d_5e3c;
/// The heap context scope the passes open (`00404eb0`: scope, 0x1e, 1, file, line; closed by
/// `00404ee0`, both [`helpers`]), the source file's name (`01066a30`) and the two passes' lines.
const SOURCE_FILE: u32 = 0x0106_6a30;
const LINE_DOWNWARD: u32 = 0x20d;
const LINE_SELECTED: u32 = 0x223;
/// The geometry record's bytes the update reads: the billboard shown (+0xf0) with its alpha (+0xfc),
/// the branch alpha (+0x38), the two leaf levels (shown +0x78 / +0xb4, alpha +0x7c / +0xb8, level
/// +0x80 / +0xbc).
const RECORD_BILLBOARD: u32 = 0xf0;
const RECORD_BILLBOARD_ALPHA: u32 = 0xfc;
const RECORD_BRANCH_ALPHA: u32 = 0x38;
const RECORD_LEAVES: [(u32, u32, u32); 2] = [(0x78, 0x7c, 0x80), (0xb4, 0xb8, 0xbc)];
/// The update's frame as the translation lays it out: the record (0x134 bytes) at +0, the position
/// at +0x134, the angle count at +0x140 (the exe's frame has the point 0xc and the count 0x10 below
/// the record; no callee reads past the record, and no Diff compares stack addresses).
const FRAME: u32 = 0x144;
const FRAME_POINT: u32 = 0x134;
const FRAME_ANGLE_COUNT: u32 = 0x140;
/// The alpha that hides a level.
const HIDDEN: u32 = 0xff;

// Typed from 0043b370
/// `NiAVObject`'s flag setter (`thiscall(this, set, mask)`, `RET 8`): the mask's bits set in the
/// flags (+0x30) when the byte is set, cleared when it is not.
pub fn set_flag(e: &mut Engine, this: Ptr, set: u8, mask: u32) {
    let at = this.addr().wrapping_add(OBJECT_FLAGS);
    let flags = e.mem.u32(at);
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & !mask
    };
    e.mem.set_u32(at, flags);
}

// Typed from 00450f90
/// `NiAVObject::SetAppCulled` (`thiscall(this, culled)`, `RET 4`): the flag setter with bit 0.
pub fn set_app_culled(e: &mut Engine, this: Ptr, culled: u8) {
    typed_call!(FAMILY, 0x0043_b370, set_flag(e, this, culled, APP_CULLED));
}

// Typed from 00664840
/// `BSTreeManager::GetSingleton` (`cdecl(create)`): the manager; made first (`00664870`) when there
/// is none and the byte says so.
pub fn tree_manager(e: &mut Engine, create: u8) -> Ptr {
    if e.mem.u32(TREE_MANAGER) == 0 && create != 0 {
        e.call(MANAGER_CREATE, &args![0u32]);
    }
    Ptr::new(e.mem.u32(TREE_MANAGER))
}

// Typed from 0051d740
/// The trees setting (no words): its byte.
pub fn trees_setting(e: &mut Engine) -> u8 {
    e.mem.u8(TREES_SETTING_VALUE)
}

/// One of the manager's switch bytes (the manager made when there is none).
fn manager_byte(e: &mut Engine, offset: u32) -> u8 {
    let manager = typed_call!(FAMILY, 0x0066_4840, tree_manager(e, 1));
    e.mem.u8(manager.addr().wrapping_add(offset))
}

// Typed from 0054ee20
/// Whether trees are drawn and updated (no words): the trees setting and the manager's byte +0x18
/// both set (1 or 0).
pub fn trees_on(e: &mut Engine) -> u8 {
    if typed_call!(FAMILY, 0x0051_d740, trees_setting(e)) == 0 {
        return 0;
    }
    u8::from(manager_byte(e, MANAGER_TREES_ON) != 0)
}

// Typed from 005b9790
/// `BSTreeManager::AreLeavesVisible` (no words): trees on and the manager's byte +0x19 set.
pub fn leaves_visible(e: &mut Engine) -> bool {
    if typed_call!(FAMILY, 0x0054_ee20, trees_on(e)) == 0 {
        return false;
    }
    manager_byte(e, MANAGER_LEAVES_VISIBLE) != 0
}

// Typed from 00669fb0
/// Whether every tree's level of detail is forced to 1 (no words): the manager's byte +0x1b as it is.
pub fn lod_forced(e: &mut Engine) -> u8 {
    manager_byte(e, MANAGER_LOD_FORCED)
}

// Typed from 00669990
/// `BSTreeModel::GetNumBranchLODLevels` (`thiscall(this)`): its SpeedTree's branch level count, 0
/// without one.
pub fn model_branch_levels(e: &mut Engine, this: Ptr) -> u16 {
    let tree = e.mem.u32(this.addr().wrapping_add(MODEL_TREE));
    if tree == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00b0_86f0,
        speedtree::branch_lod_levels(e, Ptr::new(tree))
    )
}

// Typed from 006699d0
/// The model's leaf level count (`thiscall(this)`): its SpeedTree's, 0 without one.
pub fn model_leaf_levels(e: &mut Engine, this: Ptr) -> u16 {
    let tree = e.mem.u32(this.addr().wrapping_add(MODEL_TREE));
    if tree == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00b0_8710,
        speedtree::leaf_lod_levels(e, Ptr::new(tree))
    )
}

/// What a counted pointer at `at` holds (`NiPointer`'s getter `00559450`, the leaf that models JIP
/// LN's null check there): called wherever the exe calls it.
fn pointer(e: &mut Engine, at: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at))
}

/// The child at `index` of a tree node's children (`NiNode::GetAt`, `0043b4a0`).
fn child(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, this.cast::<NiNode>(), index)
    )
    .addr()
}

// Typed from 0066b5c0
/// `BSTreeNode::GetBranchNode` (`thiscall(this)`): child 0.
pub fn branch_node(e: &mut Engine, this: Ptr) -> u32 {
    child(e, this, 0)
}

// Typed from 0066b5e0
/// `BSTreeNode::GetLeafNode` (`thiscall(this)`): child 1.
pub fn leaf_node(e: &mut Engine, this: Ptr) -> u32 {
    child(e, this, 1)
}

// Typed from 0066b600
/// `BSTreeNode::GetBillboardNode` (`thiscall(this)`): child 2.
pub fn billboard_node(e: &mut Engine, this: Ptr) -> u32 {
    child(e, this, 2)
}

/// `GetBranchLevel` / `GetLeafLevel`'s shared body: with a model and the level array (`array`), the
/// array's node at `level` when it is below the model's count (`levels`), else 0.
fn level_node(e: &mut Engine, this: Ptr, level: u16, array: u32, leaves: bool) -> u32 {
    let t = this.addr();
    if pointer(e, t.wrapping_add(NODE_MODEL)) == 0 || e.mem.u32(t.wrapping_add(array)) == 0 {
        return 0;
    }
    let model = Ptr::new(pointer(e, t.wrapping_add(NODE_MODEL)));
    let count = if leaves {
        typed_call!(FAMILY, 0x0066_99d0, model_leaf_levels(e, model))
    } else {
        typed_call!(FAMILY, 0x0066_9990, model_branch_levels(e, model))
    };
    if level >= count {
        return 0;
    }
    let base = e.mem.u32(t.wrapping_add(array));
    pointer(e, base.wrapping_add(4 * u32::from(level)))
}

// Typed from 0066b7d0
/// `BSTreeNode::GetBranchLevel` (`thiscall(this, level)`, `RET 4`): the branch level node.
pub fn branch_level(e: &mut Engine, this: Ptr, level: u16) -> u32 {
    level_node(e, this, level, NODE_BRANCH_LEVELS, false)
}

// Typed from 0066b840
/// `BSTreeNode::GetLeafLevel` (`thiscall(this, level)`, `RET 4`): the leaf level node.
pub fn leaf_level(e: &mut Engine, this: Ptr, level: u16) -> u32 {
    level_node(e, this, level, NODE_LEAF_LEVELS, true)
}

/// A part node by its slot (+0x104, +0x108, +0x10c): this module's getter when the slot holds it.
fn part_node(e: &mut Engine, this: u32, slot: u32) -> u32 {
    let node = Ptr::new(this);
    match slot_target(e, this, slot) {
        0x0066_b5c0 => typed_call!(FAMILY, 0x0066_b5c0, branch_node(e, node)),
        0x0066_b5e0 => typed_call!(FAMILY, 0x0066_b5e0, leaf_node(e, node)),
        0x0066_b600 => typed_call!(FAMILY, 0x0066_b600, billboard_node(e, node)),
        _ => e.vcall(this, slot, &args![]).u32(),
    }
}

/// A level node by its slot (+0x110, +0x114) with the level (zero-extended): this module's getter
/// when the slot holds it.
fn level_part(e: &mut Engine, this: u32, slot: u32, level: u16) -> u32 {
    let node = Ptr::new(this);
    match slot_target(e, this, slot) {
        0x0066_b7d0 => typed_call!(FAMILY, 0x0066_b7d0, branch_level(e, node, level)),
        0x0066_b840 => typed_call!(FAMILY, 0x0066_b840, leaf_level(e, node, level)),
        _ => e.vcall(this, slot, &args![u32::from(level)]).u32(),
    }
}

/// `SetAppCulled` on a part node.
fn cull(e: &mut Engine, node: u32, culled: u8) {
    typed_call!(
        FAMILY,
        0x0045_0f90,
        set_app_culled(e, Ptr::new(node), culled)
    );
}

/// `SetVisibilityFor*`'s shared body: the part node by `slot`; none answers false; else it is culled
/// when `visible` is 0, and true.
fn set_visibility_for(e: &mut Engine, this: Ptr, visible: u8, slot: u32) -> bool {
    let node = part_node(e, this.addr(), slot);
    if node == 0 {
        return false;
    }
    cull(e, node, u8::from(visible == 0));
    true
}

// Typed from 0066bc40
/// `BSTreeNode::SetVisibilityForBranches` (`thiscall(this, visible)`, `RET 4`).
pub fn set_visibility_for_branches(e: &mut Engine, this: Ptr, visible: u8) -> bool {
    set_visibility_for(e, this, visible, SLOT_BRANCH_NODE)
}

// Typed from 0066bc90
/// `BSTreeNode::SetVisibilityForLeaves` (`thiscall(this, visible)`, `RET 4`).
pub fn set_visibility_for_leaves(e: &mut Engine, this: Ptr, visible: u8) -> bool {
    set_visibility_for(e, this, visible, SLOT_LEAF_NODE)
}

// Typed from 0066bce0
/// `BSTreeNode::SetVisibilityForBillboards` (`thiscall(this, visible)`, `RET 4`).
pub fn set_visibility_for_billboards(e: &mut Engine, this: Ptr, visible: u8) -> bool {
    set_visibility_for(e, this, visible, SLOT_BILLBOARD_NODE)
}

/// The `SetVisibilityOn*` tail on a found node: 0xff culls it; any other value shows it and, when
/// it has an alpha property (`GetProperty(0)`), becomes the property's byte +0x1a (`0094db80`, done
/// here).
fn set_alpha(e: &mut Engine, node: u32, value: u8) {
    if u32::from(value) == HIDDEN {
        cull(e, node, 1);
        return;
    }
    cull(e, node, 0);
    give_alpha(e, node, value);
}

/// The alpha property's byte: the value, when the node has an alpha property (`GetProperty(0)`).
fn give_alpha(e: &mut Engine, node: u32, value: u8) {
    let property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, node, 0)
    );
    if property != 0 {
        e.mem.set_u8(property.wrapping_add(ALPHA_BYTE), value);
    }
}

// Typed from 0066bd30
/// `BSTreeNode::SetVisibilityOnBranch` (`thiscall(this, level, value)`, `RET 8`): the branch level
/// node (slot +0x110); none answers false; else the value goes to it ([`set_alpha`]), true.
pub fn set_visibility_on_branch(e: &mut Engine, this: Ptr, level: u16, value: u8) -> bool {
    let node = level_part(e, this.addr(), SLOT_BRANCH_LEVEL, level);
    if node == 0 {
        return false;
    }
    set_alpha(e, node, value);
    true
}

// Typed from 0066bdb0
/// `BSTreeNode::SetVisibilityOnLeaf` (`thiscall(this, level, value)`, `RET 8`): the leaf level node
/// (slot +0x114), as the branch one.
pub fn set_visibility_on_leaf(e: &mut Engine, this: Ptr, level: u16, value: u8) -> bool {
    let node = level_part(e, this.addr(), SLOT_LEAF_LEVEL, level);
    if node == 0 {
        return false;
    }
    set_alpha(e, node, value);
    true
}

// Typed from 0066be30
/// `BSTreeNode::SetVisibilityOnBillboard` (`thiscall(this, value)`, `RET 4`): the billboard (+0xf0);
/// none answers false; else the value goes to it ([`set_alpha`]), true.
pub fn set_visibility_on_billboard(e: &mut Engine, this: Ptr, value: u8) -> bool {
    // The exe asks the counted pointer again before each use.
    let at = this.addr().wrapping_add(NODE_BILLBOARD);
    if pointer(e, at) == 0 {
        return false;
    }
    if u32::from(value) == HIDDEN {
        let billboard = pointer(e, at);
        cull(e, billboard, 1);
        return true;
    }
    let billboard = pointer(e, at);
    cull(e, billboard, 0);
    let billboard = pointer(e, at);
    give_alpha(e, billboard, value);
    true
}

/// One of the node's visibility setters with a byte (+0x128, +0x12c, +0x130, +0x13c): this module's
/// when the slot holds it.
fn show(e: &mut Engine, node: u32, slot: u32, value: u32) {
    let this = Ptr::new(node);
    let byte = value.to_le_bytes()[0];
    match slot_target(e, node, slot) {
        0x0066_bc40 => {
            typed_call!(
                FAMILY,
                0x0066_bc40,
                set_visibility_for_branches(e, this, byte)
            );
        }
        0x0066_bc90 => {
            typed_call!(
                FAMILY,
                0x0066_bc90,
                set_visibility_for_leaves(e, this, byte)
            );
        }
        0x0066_bce0 => {
            typed_call!(
                FAMILY,
                0x0066_bce0,
                set_visibility_for_billboards(e, this, byte)
            );
        }
        0x0066_be30 => {
            typed_call!(
                FAMILY,
                0x0066_be30,
                set_visibility_on_billboard(e, this, byte)
            );
        }
        _ => {
            e.vcall(node, slot, &args![value]);
        }
    }
}

/// One of the node's level setters (+0x134, +0x138) with the level and the alpha: this module's when
/// the slot holds it.
fn show_level(e: &mut Engine, node: u32, slot: u32, level: u16, alpha: u32) {
    let this = Ptr::new(node);
    let byte = alpha.to_le_bytes()[0];
    match slot_target(e, node, slot) {
        0x0066_bd30 => {
            typed_call!(
                FAMILY,
                0x0066_bd30,
                set_visibility_on_branch(e, this, level, byte)
            );
        }
        0x0066_bdb0 => {
            typed_call!(
                FAMILY,
                0x0066_bdb0,
                set_visibility_on_leaf(e, this, level, byte)
            );
        }
        _ => {
            e.vcall(node, slot, &args![u32::from(level), alpha]);
        }
    }
}

/// A record's alpha (a float) as the exe pushes it: `FISTP` under a truncating control word, the low
/// byte zero-extended.
fn alpha(e: &Engine, at: u32) -> u32 {
    u32::from(fistp_chop(x87_load32(e.mem.u32(at))).to_le_bytes()[0])
}

/// The node's model (slot +0x100): `008d83e0` (the AI family's, the word at +0xe4) directly when the
/// slot holds it.
fn node_model(e: &mut Engine, node: u32) -> u32 {
    if slot_target(e, node, SLOT_MODEL) == MODEL_BODY {
        typed_call!(
            crate::ai::FAMILY,
            0x008d_83e0,
            crate::ai::actor_frame::run_once_package(e, Ptr::new(node))
        )
    } else {
        e.vcall(node, SLOT_MODEL, &args![]).u32()
    }
}

// Typed from 00669a10
/// `BSTreeModel::Update` (`thiscall(this, node)`, `RET 4`): for a node with a model, a model with a
/// SpeedTree, and trees on: the tree takes the node's world translation as its position; its level
/// of detail is set to 1 when the manager forces it, else computed and read back; the leaf geometry
/// for the level (`00b0ad00`) fills the record. The billboard is shown with its alpha when the
/// record has one. At a level of 0 or below the branches and leaves are hidden; otherwise the
/// discrete branch level is shown with the record's branch alpha and every other one hidden (0xff),
/// and, when leaves are visible, each leaf level that one of the record's two leaf entries names is
/// shown with that entry's alpha (the rest hidden) and the leaf shader data takes the tree's angle
/// table. The record lives in the exe's frame (constructed first, destroyed on every way out).
pub fn model_update(e: &mut Engine, this: Ptr, node: Ptr) {
    let (t, n) = (this.addr(), node.addr());
    e.with_stack(FRAME, |e, locals| {
        let record = locals.addr();
        let count_at = record.wrapping_add(FRAME_ANGLE_COUNT);
        typed_call!(
            FAMILY,
            0x00b0_29f0,
            speedtree::geometry_new(e, Ptr::new(record))
        );
        e.mem.set_u32(count_at, 0);
        let go = n != 0
            && node_model(e, n) != 0
            && e.mem.u32(t.wrapping_add(MODEL_TREE)) != 0
            && typed_call!(FAMILY, 0x0054_ee20, trees_on(e)) != 0;
        if go {
            update_parts(e, t, n, record, count_at);
        }
        typed_call!(
            FAMILY,
            0x00b0_2ac0,
            speedtree::geometry_drop(e, Ptr::new(record))
        );
    });
}

/// [`model_update`] past its checks, the record constructed.
fn update_parts(e: &mut Engine, t: u32, n: u32, record: u32, count_at: u32) {
    // `0045bb80`: the node's world translation (+0x8c), copied into the frame's point (+0x134, as the
    // translation lays the frame out), each float then passed through the x87 as the exe does.
    let translate = n.wrapping_add(0x8c);
    let point = record.wrapping_add(FRAME_POINT);
    let words = [0u32, 4, 8].map(|i| e.mem.u32(translate.wrapping_add(i)));
    for (i, word) in (0u32..).zip(words) {
        e.mem.set_u32(point.wrapping_add(4 * i), word);
    }
    let [x, y, z] = words.map(|w| f32::from_bits(x87_quiet_bits(w)));
    let tree = Ptr::new(e.mem.u32(t.wrapping_add(MODEL_TREE)));
    typed_call!(
        FAMILY,
        0x00b0_65e0,
        speedtree::set_position(e, tree, x, y, z)
    );
    let level = if typed_call!(FAMILY, 0x0066_9fb0, lod_forced(e)) != 0 {
        typed_call!(FAMILY, 0x00b0_8480, speedtree::set_lod_level(e, tree, 1.0));
        1.0f32.to_bits()
    } else {
        typed_call!(FAMILY, 0x00b0_8200, speedtree::compute_lod_level(e, tree));
        let lod = typed_call!(FAMILY, 0x00b0_8440, speedtree::get_lod_level(e, tree));
        x87_quiet_bits(lod.to_bits())
    };
    typed_call!(
        crate::speedtree::FAMILY,
        0x00b0_ad00,
        crate::speedtree::geometry::get_leaf_geometry_at_lod(
            e,
            tree.cast(),
            record,
            f32::from_bits(level)
        )
    );
    let mut shown = 0;
    if e.mem.u8(record.wrapping_add(RECORD_BILLBOARD)) != 0 {
        shown = 1;
        let alpha = alpha(e, record.wrapping_add(RECORD_BILLBOARD_ALPHA));
        show(e, n, SLOT_ON_BILLBOARD, alpha);
    }
    show(e, n, SLOT_BILLBOARDS, shown);
    // `FCOMP 0.0; TEST AH, 0x41; JP`: below or equal hides both; above or unordered goes on.
    if x87_load32(level) <= 0.0 {
        show(e, n, SLOT_BRANCHES, 0);
        show(e, n, SLOT_LEAVES, 0);
        return;
    }
    let model = Ptr::new(t);
    shown = 0;
    let count = typed_call!(FAMILY, 0x0066_9990, model_branch_levels(e, model)) as i16;
    if count > 0 {
        let current = typed_call!(FAMILY, 0x00b0_8440, speedtree::get_lod_level(e, tree));
        let current = f32::from_bits(x87_quiet_bits(current.to_bits()));
        let discrete = typed_call!(
            FAMILY,
            0x00b0_8530,
            speedtree::discrete_branch_lod_level(e, tree, current)
        ) as i16;
        for index in 0..count {
            let level = index as u16;
            if index == discrete {
                shown = 1;
                let alpha = alpha(e, record.wrapping_add(RECORD_BRANCH_ALPHA));
                show_level(e, n, SLOT_ON_BRANCH, level, alpha);
            } else {
                show_level(e, n, SLOT_ON_BRANCH, level, HIDDEN);
            }
        }
    }
    show(e, n, SLOT_BRANCHES, shown);
    if !typed_call!(FAMILY, 0x005b_9790, leaves_visible(e)) {
        show(e, n, SLOT_LEAVES, 0);
        return;
    }
    shown = 0;
    let count = typed_call!(FAMILY, 0x0066_99d0, model_leaf_levels(e, model)) as i16;
    if count > 0 {
        let [(first, _, _), (second, _, _)] = RECORD_LEAVES;
        if e.mem.u8(record.wrapping_add(first)) != 0 || e.mem.u8(record.wrapping_add(second)) != 0 {
            for index in 0..count {
                let level = index as u16;
                let entry = RECORD_LEAVES.into_iter().find(|&(on, _, at)| {
                    e.mem.u8(record.wrapping_add(on)) != 0
                        && e.mem.i32(record.wrapping_add(at)) == i32::from(index)
                });
                match entry {
                    Some((_, alpha_at, _)) => {
                        shown = 1;
                        let alpha = alpha(e, record.wrapping_add(alpha_at));
                        show_level(e, n, SLOT_ON_LEAF, level, alpha);
                    }
                    None => show_level(e, n, SLOT_ON_LEAF, level, HIDDEN),
                }
            }
        }
        let data = pointer(e, t.wrapping_add(MODEL_LEAF_DATA));
        if data != 0 {
            // `00b051e0` (the tree an instance was made from), asked twice by the exe: the word at
            // +0 of the instance data, null without instance data.
            let instance = e.mem.u32(tree.addr().wrapping_add(0x34));
            let parent = if instance != 0 {
                e.mem.u32(instance)
            } else {
                0
            };
            let source = if parent != 0 { parent } else { tree.addr() };
            let angles = typed_call!(
                FAMILY,
                0x00b0_8af0,
                speedtree::leaf_billboard_table(e, Ptr::new(source), Ptr::new(count_at))
            );
            let count = e.mem.u32(count_at);
            let data = pointer(e, t.wrapping_add(MODEL_LEAF_DATA));
            typed_call!(
                FAMILY,
                0x00bb_39e0,
                speedtree::set_leaf_angles(e, Ptr::new(data), angles, count)
            );
        }
    }
    show(e, n, SLOT_LEAVES, shown);
}

// Typed from 0066ca50
/// The falling leaves' timer (`thiscall(this, time)`, `RET 4`, `bool`): a zero time fires. An unset
/// timer (+0xf4 at 0) is set to `time + interval + interval / slots * counter`, the byte counter
/// stepping on modulo the slots (staggering the trees), and fires. A timer below the time moves to
/// `time + interval` and fires; otherwise nothing fires. The exe divides by the slot count with
/// `IDIV`: a zero count is its division fault (a panic here).
pub fn timer_fires(e: &mut Engine, this: Ptr, time: f32) -> bool {
    let now = x87_load32(time.to_bits());
    if now == 0.0 {
        return true;
    }
    let at = this.addr().wrapping_add(NODE_TIMER);
    let timer = x87_load32(e.mem.u32(at));
    if timer == 0.0 {
        let interval = x87_m32(e.mem.u32(TIMER_INTERVAL_VALUE));
        // `FSTP double`: the sum kept as a double (exact at either precision's result).
        let base = x87_add(now, interval);
        let slots = e.mem.i32(TIMER_SLOTS_VALUE);
        let share = x87_div(interval, f64::from(slots));
        let counter = e.mem.u8(TIMER_COUNTER);
        let value = x87_add(x87_mul(share, f64::from(counter)), base);
        e.mem.set_u32(at, x87_store32(value));
        let counter = counter.wrapping_add(1);
        e.mem.set_u8(TIMER_COUNTER, counter);
        let slots = e.mem.i32(TIMER_SLOTS_VALUE);
        let rest = i32::from(counter) % slots;
        e.mem.set_u8(TIMER_COUNTER, rest.to_le_bytes()[0]);
        return true;
    }
    // `FCOMPP` of the timer against the time, `TEST AH, 5; JP`: only below fires.
    if timer < now {
        let interval = x87_m32(e.mem.u32(TIMER_INTERVAL_VALUE));
        e.mem.set_u32(at, x87_store32(x87_add(now, interval)));
        return true;
    }
    false
}

/// `UpdateDownwardPass` / `UpdateSelectedDownwardPass`'s shared body: inside the profiling scope
/// (the pass's line), when trees are on and, for a positive time (the update data's first float),
/// the tree's bound is in the update camera's frustum (`004b5fc0`): the tree's update (slot +0x144
/// with the time) and then `NiNode`'s pass.
fn update_pass(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, flags: u32, selected: bool) {
    let t = this.addr();
    let line = if selected {
        LINE_SELECTED
    } else {
        LINE_DOWNWARD
    };
    e.with_stack(4, |e, scope| {
        let scope = scope.addr();
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            helpers::scope_enter(e, Ptr::new(scope), 0x1e, 1, SOURCE_FILE, line)
        );
        if typed_call!(FAMILY, 0x0054_ee20, trees_on(e)) != 0 {
            let time = e.mem.u32(data.addr());
            // `FCOMP 0.0; TEST AH, 0x41; JNZ`: only above zero asks the frustum.
            let run = !(x87_load32(time) > 0.0) || {
                let camera = Ptr::new(e.mem.u32(UPDATE_CAMERA));
                typed_call!(
                    dispatch::FAMILY,
                    0x004b_5fc0,
                    dispatch::scene::bound_in_frustum(e, this.cast::<NiAVObject>(), camera)
                )
            };
            if run {
                let time = x87_quiet_bits(time);
                if slot_target(e, t, SLOT_UPDATE_TREE) == 0x0066_c160 {
                    let time = f32::from_bits(time);
                    typed_call!(
                        FAMILY,
                        0x0066_c160,
                        tree_contacts::update(e, this.cast(), time)
                    );
                } else {
                    e.vcall(t, SLOT_UPDATE_TREE, &args![time]);
                }
                if selected {
                    typed_call!(
                        dispatch::FAMILY,
                        0x00a5_ded0,
                        dispatch::scene::update_selected_downward(e, this, data.addr(), flags)
                    );
                } else {
                    typed_call!(
                        dispatch::FAMILY,
                        0x00a5_dd70,
                        dispatch::scene::update_downward(e, this, data.addr(), flags)
                    );
                }
            }
        }
        typed_call!(
            FAMILY,
            0x0040_4ee0,
            helpers::scope_leave(e, Ptr::new(scope))
        );
    });
}

// Typed from 0066bf80
/// `BSTreeNode::UpdateDownwardPass` (`thiscall(this, data, flags)`, `RET 8`).
pub fn update_downward(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, flags: u32) {
    update_pass(e, this, data, flags, false);
}

// Typed from 0066c070
/// `BSTreeNode::UpdateSelectedDownwardPass` (`thiscall(this, data, flags)`, `RET 8`).
pub fn update_selected(e: &mut Engine, this: Ptr<NiNode>, data: Ptr, flags: u32) {
    update_pass(e, this, data, flags, true);
}

// Typed from 00666020
/// The destructor body of the tree manager's model map base (`NiTMapBase`, `thiscall`): its vtable
/// (`010664c4`), the map emptied (`00438af0`), the table at +8 freed (`00aa10f0`). The model-map
/// destructors (`00666008`, `0066627a`) call it.
pub fn model_map_base_drop(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0106_64c4);
    e.call(0x0043_8af0, &args![this]);
    let table = e.mem.u32(this.addr().wrapping_add(8));
    e.call(0x00aa_10f0, &args![table]);
}
