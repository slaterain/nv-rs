//! The `NavMeshObstacleManager`'s debug drawing: the root node of the obstacle boxes and its
//! properties (`006c5460`), and the box of one obstacle (`006c5840`, `006c5b20`). Floats are only
//! copied: the box corners from the obstacle's `BoxMin` and `BoxMax`, the colour and alpha
//! constants.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::obstacle_manager::{
    array_at, obstacle_count, obstacles_of, pointer_copy, pointer_get, pointer_init,
    pointer_release,
};
use super::{obstacle_containers, point, FAMILY};
use crate::{ai, animation, extra_data, game_update, scene};

/// Callees: `NiPointer`'s `operator=(T *)` (`0066b0d0`) and assignment from another `NiPointer`
/// (`006e5cc0`), the sized `operator new` (`00aa13e0`), the `NiNode` (`00a5ecb0`), alpha property
/// (`004391c0`) and material property (`00a75650`) constructors, the alpha property's switch
/// (`0049ed90`), the material's colour (`004bc450`) and alpha (`0068c9f0`),
/// `NiAVObject::AttachProperty` (`00439410`), the removal of a node's properties (`004def90`),
/// `NiAVObject::UpdateProperties` (`00a5a040`), `NiUpdateData(time, flag, flag)` (`0043d410`), the
/// node's update with it (`00a59c60`), the map's first item (`004b9ba0`), the colour constructor
/// (`00414430`), `MakeQuadBox` (`004b2eb0`, `cdecl`, ten arguments) and the placement of a shape
/// (`00440460(shape, &center)`, `0043fa80(shape, &orientation)`).
const OPERATOR_NEW_SIZED: u32 = 0x00aa_13e0;
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_PROPERTY_ENABLE: u32 = 0x0049_ed90;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MATERIAL_SET_COLOR: u32 = 0x004b_c450;
const MATERIAL_SET_ALPHA: u32 = 0x0068_c9f0;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const NODE_REMOVE_PROPERTIES: u32 = 0x004d_ef90;
const MAKE_QUAD_BOX: u32 = 0x004b_2eb0;
const SHAPE_SET_ORIENTATION: u32 = 0x0043_fa80;

/// The sizes `operator new` is asked for: the node, the alpha and the material property.
const NODE_SIZE: u32 = 0xac;
const ALPHA_PROPERTY_SIZE: u32 = 0x1c;
const MATERIAL_PROPERTY_SIZE: u32 = 0x4c;
/// The node's child attach (`thiscall(node, child, 1)`) and detach (`thiscall(node, child)`)
/// vtable slots.
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const NODE_DETACH_CHILD_SLOT: u32 = 0xe8;
/// The `TES` object's pointer and the exe's floats: the root material's alpha (`0.25`) and the
/// box colour's alpha (`0.5`).
const TES_POINTER: u32 = 0x011d_ea10;
const DEBUG_BOX_ALPHA: u32 = 0x0101_622c;
const DEBUG_BOX_COLOR_ALPHA: u32 = 0x0101_6248;

/// The `NavMeshObstacleManager` field offsets.
const FORM_ID_MAP: u32 = 0x1c;
const B_DRAW_OBSTACLES: u32 = 0x198;
const SP_OBSTACLE_ROOT_NODE: u32 = 0x19c;

/// The `ObstacleData` field offsets.
const CENTER: u32 = 0x10;
const ORIENTATION: u32 = 0x1c;
const BOX_MIN: u32 = 0x40;
const BOX_MAX: u32 = 0x4c;
const SP_3D_NODE: u32 = 0x88;

/// The eight corners of the box as `(local, [x, y, z])`: each local below the top of the
/// `0x90`-byte frame of [`create_bounding_box_node`] (the exe's `EBP` offsets) and each axis the
/// `ObstacleData` offset of its float, `BoxMin`'s (`0x40`, `0x44`, `0x48`) or `BoxMax`'s (`0x4c`,
/// `0x50`, `0x54`), in the exe's order of construction.
const CORNERS: [(u32, [u32; 3]); 8] = [
    (0x24, [0x40, 0x44, 0x48]),
    (0x8c, [0x4c, 0x44, 0x48]),
    (0x70, [0x4c, 0x44, 0x54]),
    (0x18, [0x40, 0x44, 0x54]),
    (0x30, [0x40, 0x50, 0x48]),
    (0x4c, [0x4c, 0x50, 0x48]),
    (0x64, [0x4c, 0x50, 0x54]),
    (0x7c, [0x40, 0x50, 0x54]),
];
/// The corners' locals in `MakeQuadBox`'s order of arguments.
const QUAD_BOX_CORNERS: [u32; 8] = [0x7c, 0x64, 0x70, 0x18, 0x30, 0x4c, 0x8c, 0x24];

/// Attaches the child held at `child_slot` to the obstacle root node (slot `0xdc`, with `1`): the
/// root is read first, as the exe does.
fn attach_to_root(e: &mut Engine, this: Ptr, child_slot: u32) {
    let root = pointer_get(e, this.addr() + SP_OBSTACLE_ROOT_NODE);
    let child = pointer_get(e, child_slot);
    e.vcall(root, NODE_ATTACH_CHILD_SLOT, &args![child, 1u32]);
}

/// `NiAVObject::UpdateProperties` on the obstacle root node, then an `NiUpdateData(0.0, 0, 0)`
/// (`0043d410`) in a `0x10`-byte local and the root's update with it (`00a59c60`), the root read
/// again for each call, as the exe does.
fn update_root(e: &mut Engine, this: Ptr) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let root = pointer_get(e, root_slot);
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(root))
    );
    e.with_stack(0x10, |e, update_data| {
        let _: u32 = typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, update_data.addr(), 0.0, 0, 0)
        );
        let root = pointer_get(e, root_slot);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(root), update_data.addr())
        );
    });
}

/// The scene root: the `NiNode` at `+0x0c` of the `TES` object.
fn scene_root(e: &mut Engine) -> u32 {
    let tes = e.mem.u32(TES_POINTER);
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tes))
}

/// `operator new(size)`, then `constructor` on the memory when there is some; null otherwise.
fn new_object(e: &mut Engine, size: u32, constructor: impl Fn(&mut Engine, u32) -> u32) -> u32 {
    let memory = e.call(OPERATOR_NEW_SIZED, &args![size]).u32();
    if memory != 0 {
        constructor(e, memory)
    } else {
        0
    }
}

/// The part of [`draw_obstacles`] that makes the obstacle root node: an `NiNode` held in
/// `spObstacleRootNode`, a switched-on alpha property and a material property of colour
/// `(1, 0, 1)` and alpha `0.25` attached to it, the node attached under the scene root and the
/// scene root updated.
fn make_obstacle_root(e: &mut Engine, this: Ptr) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let node = new_object(e, NODE_SIZE, |e, memory| {
        let node: Ptr = typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, Ptr::new(memory), 0)
        );
        node.addr()
    });
    let _: Ptr = typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(root_slot), Ptr::new(node))
    );
    e.with_stack(0x30, |e, frame| {
        let alpha_slot = frame.addr();
        let material_slot = frame.addr() + 4;
        let color = frame.addr() + 8;
        let update_data = frame.addr() + 0x18;
        let alpha = new_object(e, ALPHA_PROPERTY_SIZE, |e, memory| {
            e.call(ALPHA_PROPERTY_CONSTRUCT, &args![memory]).u32()
        });
        pointer_init(e, alpha_slot, alpha);
        let alpha = pointer_get(e, alpha_slot);
        e.call(ALPHA_PROPERTY_ENABLE, &args![alpha, 1u32]);
        let material = new_object(e, MATERIAL_PROPERTY_SIZE, |e, memory| {
            e.call(MATERIAL_PROPERTY_CONSTRUCT, &args![memory]).u32()
        });
        pointer_init(e, material_slot, material);
        let magenta = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, color, 1.0f32, 0.0f32, 1.0f32)
        );
        let material = pointer_get(e, material_slot);
        e.call(MATERIAL_SET_COLOR, &args![material, magenta]);
        let alpha_value = e.mem.u32(DEBUG_BOX_ALPHA);
        let material = pointer_get(e, material_slot);
        e.call(MATERIAL_SET_ALPHA, &args![material, alpha_value]);
        for property_slot in [alpha_slot, material_slot] {
            let property = pointer_get(e, property_slot);
            let root = pointer_get(e, root_slot);
            e.call(ATTACH_PROPERTY, &args![root, property]);
        }
        let scene = scene_root(e);
        let root = pointer_get(e, root_slot);
        e.vcall(scene, NODE_ATTACH_CHILD_SLOT, &args![root, 1u32]);
        let _: u32 = typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, update_data, 0.0, 0, 0)
        );
        let scene = scene_root(e);
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, Ptr::new(scene), update_data)
        );
        pointer_release(e, material_slot);
        pointer_release(e, alpha_slot);
    });
}

// Typed from 006c5460
/// `NavMeshObstacleManager::DrawObstacles` (Xbox PDB): shows or hides the obstacles' debug boxes.
/// With `draw` zero the root node's properties are removed (`004def90`) when there is a root, and
/// `bDrawObstacles` is cleared. Otherwise a missing root node is made ([`make_obstacle_root`]) and
/// an existing one has its properties removed; then every obstacle of every `FormIDMap` entry
/// (walked with [`obstacle_containers::map_get_next`]) gets a box ([`create_bounding_box_node`])
/// attached to the root, the root's properties and the root are updated, and `bDrawObstacles` is
/// set.
pub fn draw_obstacles(e: &mut Engine, this: Ptr, draw: u8) {
    let manager = this.addr();
    let root_slot = manager + SP_OBSTACLE_ROOT_NODE;
    if draw == 0 {
        if pointer_get(e, root_slot) != 0 {
            let root = pointer_get(e, root_slot);
            e.call(NODE_REMOVE_PROPERTIES, &args![root]);
        }
        e.mem.set_u8(manager + B_DRAW_OBSTACLES, 0);
        return;
    }
    if pointer_get(e, root_slot) == 0 {
        make_obstacle_root(e, this);
    } else {
        let root = pointer_get(e, root_slot);
        e.call(NODE_REMOVE_PROPERTIES, &args![root]);
    }
    let form_id_map = manager + FORM_ID_MAP;
    e.with_stack(0x20, |e, frame| {
        let position = frame.addr();
        let key = frame.addr() + 4;
        let array = frame.addr() + 8;
        let obstacle = frame.addr() + 12;
        let node = frame.addr() + 16;
        let first = typed_call!(
            scene::FAMILY,
            0x004b_9ba0,
            scene::maths::map_first(e, Ptr::new(form_id_map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            pointer_init(e, array, 0);
            typed_call!(
                FAMILY,
                0x0055_9120,
                obstacle_containers::map_get_next(
                    e,
                    Ptr::new(form_id_map),
                    Ptr::new(position),
                    Ptr::new(key),
                    Ptr::new(array)
                )
            );
            let mut index = 0;
            while index < obstacle_count(e, array) {
                let obstacles = obstacles_of(e, array);
                let element = array_at(e, obstacles, index);
                pointer_copy(e, obstacle, element);
                pointer_init(e, node, 0);
                typed_call!(
                    FAMILY,
                    0x006c_5840,
                    create_bounding_box_node(e, this, obstacle, node)
                );
                attach_to_root(e, this, node);
                pointer_release(e, node);
                pointer_release(e, obstacle);
                index += 1;
            }
            pointer_release(e, array);
        }
    });
    update_root(e, this);
    e.mem.set_u8(manager + B_DRAW_OBSTACLES, 1);
}

// Typed from 006c5840
/// `NavMeshObstacleManager::CreateBoundingBox3DNode` (Xbox PDB): makes an obstacle's debug box.
/// `obstacle` is the address of its `NiPointer<ObstacleData>` and `node` that of the `NiPointer`
/// that receives the shape. The game first takes `BoxMax - BoxMin` into a local it never reads
/// ([`point::subtract`]), builds the colour `(1, 0, 1, 0.5)` (`00414430`) and the eight corners of
/// `BoxMin`..`BoxMax` ([`CORNERS`]; each float read through the pointer again, z first), and hands
/// them to `MakeQuadBox`. The shape is placed at `Center` and `Orientation` and assigned to the
/// obstacle's `sp3DNode` and to `node`.
pub fn create_bounding_box_node(e: &mut Engine, _this: Ptr, obstacle: u32, node: u32) {
    e.with_stack(0x90, |e, frame| {
        let top = frame.addr() + 0x90;
        let at = |below: u32| top - below;
        let box_min = pointer_get(e, obstacle) + BOX_MIN;
        let box_max = pointer_get(e, obstacle) + BOX_MAX;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            point::subtract(e, Ptr::new(box_max), Ptr::new(at(0x58)), Ptr::new(box_min))
        );
        let half = e.mem.u32(DEBUG_BOX_COLOR_ALPHA);
        let _: u32 = typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, at(0x40), 1.0, 0.0, 1.0, f32::from_bits(half))
        );
        for (corner, [x, y, z]) in CORNERS {
            let [z, y, x] = [z, y, x].map(|offset| {
                let data = pointer_get(e, obstacle);
                e.mem.u32(data + offset)
            });
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(corner), x, y, z)
            );
        }
        let [a, b, c, d, f, g, h, i] = QUAD_BOX_CORNERS.map(at);
        let shape = e
            .call(
                MAKE_QUAD_BOX,
                &args![a, b, c, d, f, g, h, i, at(0x40), 1u32],
            )
            .u32();
        let shape_slot = at(0x80);
        pointer_init(e, shape_slot, shape);
        let center = pointer_get(e, obstacle) + CENTER;
        let shape = pointer_get(e, shape_slot);
        typed_call!(
            animation::FAMILY,
            0x0044_0460,
            animation::bone::set_translate(e, Ptr::new(shape), Ptr::new(center))
        );
        let orientation = pointer_get(e, obstacle) + ORIENTATION;
        let shape = pointer_get(e, shape_slot);
        e.call(SHAPE_SET_ORIENTATION, &args![shape, orientation]);
        let data = pointer_get(e, obstacle);
        let _: u32 = typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(e, Ptr::new(data + SP_3D_NODE), Ptr::new(shape_slot))
        );
        let _: u32 = typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(e, Ptr::new(node), Ptr::new(shape_slot))
        );
        pointer_release(e, shape_slot);
    });
}

// Typed from 006c5b20
/// `NavMeshObstacleManager::AddBoundingBox3DNode` (Xbox PDB): gives an obstacle a fresh debug box.
/// `obstacle` is the address of its `NiPointer<ObstacleData>`. An existing `sp3DNode` is first
/// detached from the root node (slot `0xe8`); a new box ([`create_bounding_box_node`]) is attached
/// to the root and the root's properties and the root are updated.
pub fn add_bounding_box_node(e: &mut Engine, this: Ptr, obstacle: u32) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let data = pointer_get(e, obstacle);
    if pointer_get(e, data + SP_3D_NODE) != 0 {
        let root = pointer_get(e, root_slot);
        let data = pointer_get(e, obstacle);
        let old = pointer_get(e, data + SP_3D_NODE);
        e.vcall(root, NODE_DETACH_CHILD_SLOT, &args![old]);
    }
    e.with_stack(4, |e, node| {
        let node = node.addr();
        pointer_init(e, node, 0);
        typed_call!(
            FAMILY,
            0x006c_5840,
            create_bounding_box_node(e, this, obstacle, node)
        );
        attach_to_root(e, this, node);
        update_root(e, this);
        pointer_release(e, node);
    });
}
