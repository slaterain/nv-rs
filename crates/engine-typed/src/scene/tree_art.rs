//! `BSTreeModel::CreateArt`, which makes the node of a placed tree from the geometry and the shader
//! properties its model holds.

use super::tree_model::{self, assign, pointer, release_pointer, BSTreeModel};
use super::tree_node::{self, create, ATTACH_PROPERTY};
use super::trees::{self, SLOT_BILLBOARD_NODE, SLOT_BRANCH_LEVEL, SLOT_BRANCH_NODE};
use super::{helpers, properties, tree_collision, FAMILY};
use crate::{ai, animation, dispatch, game_update, setup};
use engine_core::ptr::{Field, Ptr};
use engine_core::x87::{
    x87_div, x87_load32, x87_m32, x87_mul, x87_mul_store32, x87_quiet_bits, x87_store32,
};
use engine_core::{args, typed_call, Engine};

/// `NiTriStrips` and `NiTriShape` from their data.
const TRI_STRIPS_CONSTRUCT: u32 = 0x00a7_1cc0;
const TRI_SHAPE_CONSTRUCT: u32 = 0x00a7_4480;
const GEOMETRY_SIZE: u32 = 0xc4;
/// `NiGeometry::GetModelData`, and what sets that data's `m_spAdditionalGeomData`.
const MODEL_DATA: u32 = 0x0054_95f0;
const SET_ADDITIONAL_DATA: u32 = 0x0053_9ef0;
/// `NiAlphaProperty::SetAlphaTesting`.
const SET_ALPHA_TESTING: u32 = 0x0043_93c0;
/// `BSShaderManager::GetShader` and `PrepareObject` (both `cdecl`), and the shaders of branches and
/// leaves.
const GET_SHADER: u32 = 0x00b5_5560;
const PREPARE_OBJECT: u32 = 0x00b5_7e30;
const SHADER_BRANCHES: u32 = 4;
const SHADER_LEAVES: u32 = 6;
/// `BSShaderProperty::FreeRenderPasses` and `BSShaderPPLightingProperty::LoadTextureSet`.
const FREE_RENDER_PASSES: u32 = 0x00ba_a000;
const LOAD_TEXTURE_SET: u32 = 0x00b6_6ad0;
/// `"STBranch"`.
const TEXT_BRANCH: u32 = 0x0106_6830;
/// The renderer (`cdecl`, no words).
const RENDERER: u32 = 0x0043_c4b0;
/// `NiAVObject::Update`.
const UPDATE: u32 = 0x00a5_9c90;
/// `bhkUtilFunctions::CreateTree` (`cdecl(height, radius)`).
const CREATE_TREE_BODY: u32 = 0x00c8_1380;

/// The heap context scope's value, and the source file and line it names.
const SCOPE_VALUE: u32 = 0x1e;
const SOURCE_FILE: u32 = 0x0106_67b8;
const SOURCE_LINE: u32 = 0x385;

/// The height above which a trunk collides.
const COLLIDING_HEIGHT: f64 = 64.0;

/// `BSTreeNode::AddBranchLevel`, `AddLeafLevel` and `SetBillboard`.
const SLOT_ADD_BRANCH_LEVEL: u32 = 0x11c;
const SLOT_ADD_LEAF_LEVEL: u32 = 0x120;
const SLOT_SET_BILLBOARD: u32 = 0x124;
/// A shader property's slot that packs a geometry's vertices into an `NiAdditionalGeometryData`.
const SLOT_PACK_GEOMETRY: u32 = 0xd4;
/// `NiRenderer::PrecacheGeometry`.
const SLOT_PRECACHE_GEOMETRY: u32 = 0xec;

// Typed from 00669fd0
/// `BSTreeModel::CreateArt` (`thiscall(this, scale)`, `RET 4`): a new `BSTreeNode`, null for a model
/// without a SpeedTree. The exe goes on with a null node when its allocation failed.
pub fn create_art(e: &mut Engine, this: Ptr<BSTreeModel>, scale: f32) -> Ptr {
    e.with_stack(8, |e, scope| {
        let body = scope.addr() + 4;
        typed_call!(
            FAMILY,
            0x0040_4eb0,
            helpers::scope_enter(e, scope, SCOPE_VALUE, 1, SOURCE_FILE, SOURCE_LINE)
        );
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(body), Ptr::NULL)
        );
        let node = if e.get(this, BSTreeModel::pSpeedTree).is_null() {
            0
        } else {
            let trunk = trunk_body(e, this, scale);
            assign(e, body, trunk);
            create_node(e, this, body, scale)
        };
        release_pointer(e, body);
        typed_call!(FAMILY, 0x0040_4ee0, helpers::scope_leave(e, scope));
        Ptr::new(node)
    })
}

/// The rigid body a tree of this scale collides with: the model's own at its own size, none for a low
/// trunk.
fn trunk_body(e: &mut Engine, this: Ptr<BSTreeModel>, scale: f32) -> u32 {
    let scale = scale.to_bits();
    let height = e.get(this, BSTreeModel::fTrunkHeight).to_bits();
    let collides = x87_load32(height) > COLLIDING_HEIGHT;
    if !collides {
        return 0;
    }
    if x87_load32(scale) == 1.0 {
        return typed_call!(FAMILY, 0x0066_a630, tree_model::rigid_body(e, this));
    }
    let width = e.get(this, BSTreeModel::fTrunkWidth).to_bits();
    let radius = x87_store32(x87_div(x87_mul(x87_load32(scale), x87_m32(width)), 2.0));
    let height = x87_mul_store32(scale, height);
    e.call(CREATE_TREE_BODY, &args![height, radius]).u32()
}

/// `body` is the address of the counted pointer to the trunk's body.
fn create_node(e: &mut Engine, this: Ptr<BSTreeModel>, body: u32, scale: f32) -> u32 {
    let node = create(e, tree_node::TREE_NODE_SIZE, |e, block| {
        let body = pointer(e, body);
        typed_call!(
            FAMILY,
            0x0066_b120,
            tree_node::construct(e, Ptr::new(block), this.addr(), body)
        )
        .addr()
    });
    if !e.get(this, BSTreeModel::pspBranchData).is_null()
        && !e
            .get(this, BSTreeModel::pspBranchShaderProperties)
            .is_null()
    {
        let levels = typed_call!(
            FAMILY,
            0x0066_9990,
            trees::model_branch_levels(e, this.cast())
        );
        add_branches(e, this, node, levels);
        if !typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, this)) {
            for level in 0..levels {
                prepare_branch(e, this, node, level);
            }
        }
    }
    if !e.get(this, BSTreeModel::pspLeafData).is_null()
        && !e.get(this, BSTreeModel::pspLeafShaderProperties).is_null()
    {
        add_leaves(e, this, node);
    }

    // The exe asks for the billboard's node and does not use it.
    e.vcall(node, SLOT_BILLBOARD_NODE, &args![]);
    let billboard = this.addr() + BSTreeModel::spBillboard.off;
    if pointer(e, billboard) != 0 {
        let billboard = pointer(e, billboard);
        e.vcall(node, SLOT_SET_BILLBOARD, &args![billboard]);
    }
    typed_call!(
        FAMILY,
        0x00a5_a040,
        properties::update_properties(e, Ptr::new(node))
    );
    e.with_stack(0xc, |e, data| {
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, data.addr(), 0.0, 0, 0)
        );
        e.call(UPDATE, &args![node, data]);
    });
    let tree = e.get(this, BSTreeModel::pSpeedTree);
    let scale = f32::from_bits(x87_quiet_bits(scale.to_bits()));
    typed_call!(
        FAMILY,
        0x0066_cb40,
        tree_collision::make_havok_leaves(e, Ptr::new(node), tree.cast(), scale)
    );
    node
}

/// What a level's pointer in one of the model's arrays holds.
fn level_object(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    array: Field<BSTreeModel, Ptr>,
    level: u16,
) -> u32 {
    let array = e.get(this, array).addr();
    pointer(e, array.wrapping_add(4 * u32::from(level)))
}

fn shader(e: &mut Engine, shader: u32) -> u32 {
    e.call(GET_SHADER, &args![shader]).u32()
}

fn set_shader(e: &mut Engine, geometry: u32, shader: u32) {
    typed_call!(
        setup::FAMILY,
        0x0087_4460,
        setup::pass::set_operations(e, Ptr::new(geometry), shader)
    );
}

/// A level's geometry from its data, through the class's constructor. The exe goes on with a null
/// geometry when its allocation failed.
fn create_geometry(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    data: Field<BSTreeModel, Ptr>,
    level: u16,
    construct: u32,
) -> u32 {
    create(e, GEOMETRY_SIZE, |e, block| {
        let data = level_object(e, this, data, level);
        e.call(construct, &args![block, data]).u32()
    })
}

/// Attaches the level's shader property to its geometry; false without one.
fn attach_shader_property(
    e: &mut Engine,
    this: Ptr<BSTreeModel>,
    properties: Field<BSTreeModel, Ptr>,
    level: u16,
    geometry: u32,
) -> bool {
    if level_object(e, this, properties, level) == 0 {
        return false;
    }
    let property = level_object(e, this, properties, level);
    e.call(FREE_RENDER_PASSES, &args![property]);
    let property = level_object(e, this, properties, level);
    e.call(ATTACH_PROPERTY, &args![geometry, property]);
    true
}

/// Gives the geometry the vertices its shader property packs for it.
fn pack_branch(e: &mut Engine, this: Ptr<BSTreeModel>, level: u16, geometry: u32) {
    let property = level_object(e, this, BSTreeModel::pspBranchShaderProperties, level);
    let packed = e
        .vcall(property, SLOT_PACK_GEOMETRY, &args![geometry])
        .u32();
    e.call(SET_ADDITIONAL_DATA, &args![geometry, packed]);
}

fn precache(e: &mut Engine, geometry: u32) {
    let renderer = e.call(RENDERER, &args![]).u32();
    e.vcall(
        renderer,
        SLOT_PRECACHE_GEOMETRY,
        &args![geometry, 0u32, 0u32, 0u32],
    );
}

fn add_branches(e: &mut Engine, this: Ptr<BSTreeModel>, node: u32, levels: u16) {
    let shader = shader(e, SHADER_BRANCHES);
    // The exe asks for the branches' node and does not use it.
    e.vcall(node, SLOT_BRANCH_NODE, &args![]);
    for level in 0..levels {
        if level_object(e, this, BSTreeModel::pspBranchData, level) == 0 {
            continue;
        }
        let data = BSTreeModel::pspBranchData;
        let geometry = create_geometry(e, this, data, level, TRI_STRIPS_CONSTRUCT);
        let alpha = typed_call!(FAMILY, 0x0066_98f0, tree_model::create_alpha_property(e));
        if !alpha.is_null() {
            e.call(SET_ALPHA_TESTING, &args![alpha, 0u32]);
            e.call(ATTACH_PROPERTY, &args![geometry, alpha]);
        }
        let properties = BSTreeModel::pspBranchShaderProperties;
        if attach_shader_property(e, this, properties, level, geometry) {
            let data = e.call(MODEL_DATA, &args![geometry]).ptr();
            let packed = typed_call!(
                dispatch::FAMILY,
                0x004a_8a90,
                dispatch::scene::next_controller(e, data)
            );
            if packed == 0 {
                pack_branch(e, this, level, geometry);
            }
        }
        if typed_call!(FAMILY, 0x0066_6f00, tree_model::is_instance(e, this)) {
            set_shader(e, geometry, shader);
        }
        e.vcall(
            node,
            SLOT_ADD_BRANCH_LEVEL,
            &args![u32::from(level), geometry],
        );
    }
}

/// Loads a base model's branch textures and hands the geometry to the renderer.
fn prepare_branch(e: &mut Engine, this: Ptr<BSTreeModel>, node: u32, level: u16) {
    let geometry = e
        .vcall(node, SLOT_BRANCH_LEVEL, &args![u32::from(level)])
        .u32();
    if geometry == 0 {
        return;
    }
    let textures = pointer(e, this.addr() + BSTreeModel::spBranchTextureSet.off);
    let property = level_object(e, this, BSTreeModel::pspBranchShaderProperties, level);
    e.call(LOAD_TEXTURE_SET, &args![property, TEXT_BRANCH, textures]);
    e.call(PREPARE_OBJECT, &args![geometry, 0u32, 0u32]);
    pack_branch(e, this, level, geometry);
    let data = e.call(MODEL_DATA, &args![geometry]).ptr();
    let buffers = typed_call!(ai::FAMILY, 0x005f_36f0, ai::movement::word_at_34(e, data));
    if buffers == 0 {
        precache(e, geometry);
    }
}

fn add_leaves(e: &mut Engine, this: Ptr<BSTreeModel>, node: u32) {
    let levels = typed_call!(
        FAMILY,
        0x0066_99d0,
        trees::model_leaf_levels(e, this.cast())
    );
    let shader = shader(e, SHADER_LEAVES);
    for level in 0..levels {
        if level_object(e, this, BSTreeModel::pspLeafData, level) == 0 {
            continue;
        }
        let data = BSTreeModel::pspLeafData;
        let geometry = create_geometry(e, this, data, level, TRI_SHAPE_CONSTRUCT);
        let alpha = typed_call!(FAMILY, 0x0066_98f0, tree_model::create_alpha_property(e));
        if !alpha.is_null() {
            e.call(ATTACH_PROPERTY, &args![geometry, alpha]);
        }
        let properties = BSTreeModel::pspLeafShaderProperties;
        attach_shader_property(e, this, properties, level, geometry);
        e.vcall(
            node,
            SLOT_ADD_LEAF_LEVEL,
            &args![u32::from(level), geometry],
        );
        set_shader(e, geometry, shader);
        precache(e, geometry);
    }
}
