//! The manager's debug bounding boxes: `DrawObstacles` (`006c5460`), `CreateBoundingBox3DNode`
//! (`006c5840`), `AddBoundingBox3DNode` (`006c5b20`), the removal (`006c5c50`), and the task hand-over
//! to the tasklet group (`006c5ce0`).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Callees.
const NI_POINTER_INIT: u32 = 0x0063_3c90;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
const NI_POINTER_COPY: u32 = 0x0055_9a40;
const NI_POINTER_SET: u32 = 0x0066_b0d0;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const MAP_FIRST_ITEM: u32 = 0x004b_9ba0;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const ALPHA_PROPERTY_CONSTRUCT: u32 = 0x0043_91c0;
const ALPHA_PROPERTY_ENABLE: u32 = 0x0049_ed90;
const MATERIAL_PROPERTY_CONSTRUCT: u32 = 0x00a7_5650;
const MATERIAL_SET_COLOR: u32 = 0x004b_c450;
const MATERIAL_SET_ALPHA: u32 = 0x0068_c9f0;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const UPDATE_DATA_CONSTRUCT: u32 = 0x0043_d410;
const NODE_UPDATE: u32 = 0x00a5_9c60;
const NODE_REMOVE_PROPERTIES: u32 = 0x004d_ef90;
const MAKE_QUAD_BOX: u32 = 0x004b_2eb0;
const SHAPE_SET_CENTER: u32 = 0x0044_0460;
const SHAPE_SET_ORIENTATION: u32 = 0x0043_fa80;
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
const TASKLET_SET_DATA: u32 = 0x006e_cd40;
const TASKLET_CTOR: u32 = 0x006c_5e40;
const TASKLET_DTOR: u32 = 0x006c_5e70;
const TASKLET_GROUP_ADD: u32 = 0x006c_5ec0;
const ARRAY_ADD: u32 = 0x007c_b2e0;
const ARRAY_FIND: u32 = 0x0071_9b20;
const ARRAY_REMOVE: u32 = 0x006b_f8f0;
const TASK_COMPARATOR: u32 = 0x009a_3830;
const SPIN_LOCK_LOCK: u32 = 0x0040_fbf0;
const SPIN_LOCK_UNLOCK: u32 = 0x0040_fba0;
const SLEEP: u32 = 0x0040_fca0;

/// Data.
const TES_POINTER: u32 = 0x011d_ea10;
const DEBUG_BOX_ALPHA: u32 = 0x0101_622c;
const DEBUG_BOX_COLOR_ALPHA: u32 = 0x0101_6248;
const NODE_SIZE: u32 = 0xac;
const ALPHA_PROPERTY_SIZE: u32 = 0x1c;
const MATERIAL_PROPERTY_SIZE: u32 = 0x4c;
/// How many times `006c5ce0` offers a task to the group before it gives up.
const TASK_HAND_OVER_TRIES: u32 = 100;

/// The `NavMeshObstacleManager` field offsets.
const FORM_ID_MAP: u32 = 0x1c;
const PROCESSED_TASK_LOCK: u32 = 0x160;
const BACKGROUND_TASKS: u32 = 0x13c;
const TASKLET_GROUP: u32 = 0x128;
const B_DRAW_OBSTACLES: u32 = 0x198;
const SP_OBSTACLE_ROOT_NODE: u32 = 0x19c;

/// The `ReferenceObstacleArray` and `ObstacleData` field offsets.
const OBSTACLES: u32 = 0x0c;
const CENTER: u32 = 0x10;
const ORIENTATION: u32 = 0x1c;
const BOX_MIN: u32 = 0x40;
const BOX_MAX: u32 = 0x4c;
const SP_3D_NODE: u32 = 0x88;

/// The node's child attach and detach virtual slots.
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const NODE_DETACH_CHILD_SLOT: u32 = 0xe8;

/// `NiPointer::operator->`: the pointer held in the slot.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

fn pointer_init(e: &mut Engine, slot: u32, value: u32) {
    e.call(NI_POINTER_INIT, &args![slot, value]);
}

fn pointer_release(e: &mut Engine, slot: u32) {
    e.call(NI_POINTER_RELEASE, &args![slot]);
}

/// `NiPointer(const NiPointer &)` into a fresh slot.
fn pointer_copy(e: &mut Engine, slot: u32, source: u32) {
    e.call(NI_POINTER_COPY, &args![slot, source]);
}

/// `BSSimpleArray::GetSize`.
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `BSSimpleArray::operator[]`: the address of element `index`.
fn array_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    )
}

/// The `Obstacles` array of the `ReferenceObstacleArray` held by `slot`.
fn obstacles_of(e: &mut Engine, slot: u32) -> u32 {
    pointer_get(e, slot) + OBSTACLES
}

/// Number of obstacles in the `ReferenceObstacleArray` held by `slot`.
fn obstacle_count(e: &mut Engine, slot: u32) -> u32 {
    let obstacles = obstacles_of(e, slot);
    array_size(e, obstacles)
}

/// `data + offset` read as a `float` through the obstacle slot, the way the game re-reads
/// `NiPointer::operator->` for every component.
fn obstacle_float(e: &mut Engine, obstacle: u32, offset: u32) -> f32 {
    let data = pointer_get(e, obstacle);
    e.mem.f32(data + offset)
}

/// Attaches the child held at `child_slot` to the obstacle root node (virtual slot `0xdc` of the
/// node held in `spObstacleRootNode`, arguments the child and `1`).
fn attach_to_root(e: &mut Engine, this: Ptr, child_slot: u32) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let root = pointer_get(e, root_slot);
    let child = pointer_get(e, child_slot);
    e.vcall(root, NODE_ATTACH_CHILD_SLOT, &args![child, 1u32]);
}

/// Updates the obstacle root node: `NiAVObject::UpdateProperties` on it, then
/// `NiUpdateData(0.0, 0, 0)` (`0043d410`) and the node's update (`00a59c60`) with it.
fn update_root(e: &mut Engine, this: Ptr) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let root = pointer_get(e, root_slot);
    e.call(UPDATE_PROPERTIES, &args![root]);
    e.with_stack(0x10, |e, update_data| {
        let update_data = update_data.addr();
        e.call(
            UPDATE_DATA_CONSTRUCT,
            &args![update_data, 0.0f32, 0u32, 0u32],
        );
        let root = pointer_get(e, root_slot);
        e.call(NODE_UPDATE, &args![root, update_data]);
    });
}

// Typed from 006c5460
/// `NavMeshObstacleManager::DrawObstacles` (Xbox PDB): shows or hides the debug boxes of the
/// obstacles. With `draw` zero, the properties of the root node are removed (`004def90`) when
/// there is one and `bDrawObstacles` is cleared. Otherwise a missing root node is made (an `NiNode`
/// of `0xac` bytes, a `0x1c`-byte alpha property switched on and a `0x4c`-byte material property
/// with the colour `(1, 0, 1)` and alpha `0.25`, both attached to it, and the node attached under
/// the scene root, the `TES` object's `+0x0c`, with `NiUpdateData(0.0, 0, 0)` for its update); an
/// existing one only has its properties removed. A debug box (`CreateBoundingBox3DNode`) is then
/// made and attached for every obstacle of every `FormIDMap` entry, the root's properties are
/// updated, the root is updated and `bDrawObstacles` is set.
pub fn draw_obstacles(e: &mut Engine, this: Ptr, draw: u8) {
    let manager = this.addr();
    let root_slot = manager + SP_OBSTACLE_ROOT_NODE;
    if draw == 0 {
        let root = pointer_get(e, root_slot);
        if root != 0 {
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
        let first = e.call(MAP_FIRST_ITEM, &args![form_id_map]).u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            pointer_init(e, array, 0);
            typed_call!(
                FAMILY,
                0x0055_9120,
                super::obstacle_containers::reference_map_get_next(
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
                    create_bounding_box3d_node(e, this, obstacle, node)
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

/// The part of `DrawObstacles` that makes the obstacle root node: see [`draw_obstacles`].
fn make_obstacle_root(e: &mut Engine, this: Ptr) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NODE_SIZE)
    );
    let node = if memory != 0 {
        e.call(NODE_CONSTRUCT, &args![memory, 0u32]).u32()
    } else {
        0
    };
    e.call(NI_POINTER_SET, &args![root_slot, node]);
    e.with_stack(0x30, |e, frame| {
        let alpha_slot = frame.addr();
        let material_slot = frame.addr() + 4;
        let color = frame.addr() + 8;
        let update_data = frame.addr() + 0x18;
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, ALPHA_PROPERTY_SIZE)
        );
        let alpha = if memory != 0 {
            e.call(ALPHA_PROPERTY_CONSTRUCT, &args![memory]).u32()
        } else {
            0
        };
        pointer_init(e, alpha_slot, alpha);
        let alpha = pointer_get(e, alpha_slot);
        e.call(ALPHA_PROPERTY_ENABLE, &args![alpha, 1u32]);
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, MATERIAL_PROPERTY_SIZE)
        );
        let material = if memory != 0 {
            e.call(MATERIAL_PROPERTY_CONSTRUCT, &args![memory]).u32()
        } else {
            0
        };
        pointer_init(e, material_slot, material);
        let magenta = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, color, 1.0f32, 0.0f32, 1.0f32)
        );
        let material = pointer_get(e, material_slot);
        e.call(MATERIAL_SET_COLOR, &args![material, magenta]);
        let alpha_value = e.global::<f32>(DEBUG_BOX_ALPHA);
        let material = pointer_get(e, material_slot);
        e.call(MATERIAL_SET_ALPHA, &args![material, alpha_value]);
        let alpha = pointer_get(e, alpha_slot);
        let root = pointer_get(e, root_slot);
        e.call(ATTACH_PROPERTY, &args![root, alpha]);
        let material = pointer_get(e, material_slot);
        let root = pointer_get(e, root_slot);
        e.call(ATTACH_PROPERTY, &args![root, material]);
        let tes = e.global::<u32>(TES_POINTER);
        let scene_root = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tes));
        let root = pointer_get(e, root_slot);
        e.vcall(scene_root, NODE_ATTACH_CHILD_SLOT, &args![root, 1u32]);
        e.call(
            UPDATE_DATA_CONSTRUCT,
            &args![update_data, 0.0f32, 0u32, 0u32],
        );
        let tes = e.global::<u32>(TES_POINTER);
        let scene_root = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tes));
        e.call(NODE_UPDATE, &args![scene_root, update_data]);
        pointer_release(e, material_slot);
        pointer_release(e, alpha_slot);
    });
}

// Typed from 006c5840
/// `NavMeshObstacleManager::CreateBoundingBox3DNode` (Xbox PDB): makes the debug box of an
/// obstacle. `obstacle` is the address of its `NiPointer<ObstacleData>`, `node` the address of the
/// `NiPointer` that receives the shape. The eight corners of `BoxMin`..`BoxMax` and the colour
/// `(1, 0, 1, 0.5)` go to `MakeQuadBox`; the shape is placed at `Center` and `Orientation`
/// (`00440460`, `0043fa80`) and stored in the obstacle's `sp3DNode` and in `node`. (The
/// subtraction `BoxMax - BoxMin` the game makes first has no use.)
pub fn create_bounding_box3d_node(e: &mut Engine, _this: Ptr, obstacle: u32, node: u32) {
    e.with_stack(0x90, |e, frame| {
        let top = frame.addr() + 0x90;
        let at = |below: u32| top - below;
        let data = pointer_get(e, obstacle);
        let box_min_arg = data + BOX_MIN;
        let data = pointer_get(e, obstacle);
        let box_max = data + BOX_MAX;
        typed_call!(
            FAMILY,
            0x0043_9ef0,
            super::point::subtract(
                e,
                Ptr::new(box_max),
                Ptr::new(at(0x58)),
                Ptr::new(box_min_arg)
            )
        );
        let half = e.global::<f32>(DEBUG_BOX_COLOR_ALPHA);
        e.call(
            COLOR_CONSTRUCT,
            &args![at(0x40), 1.0f32, 0.0f32, 1.0f32, half],
        );
        // Each corner takes the x, y and z from the minimum (`0x40`, `0x44`, `0x48`) or the
        // maximum (`0x4c`, `0x50`, `0x54`); the game reads z, then y, then x. (point address, [x, y,
        // z] offsets in the game's order of arguments.)
        let corners: [(u32, [u32; 3]); 8] = [
            (0x24, [0x40, 0x44, 0x48]),
            (0x8c, [0x4c, 0x44, 0x48]),
            (0x70, [0x4c, 0x44, 0x54]),
            (0x18, [0x40, 0x44, 0x54]),
            (0x30, [0x40, 0x50, 0x48]),
            (0x4c, [0x4c, 0x50, 0x48]),
            (0x64, [0x4c, 0x50, 0x54]),
            (0x7c, [0x40, 0x50, 0x54]),
        ];
        for (point_addr, [x, y, z]) in corners {
            let z = obstacle_float(e, obstacle, z);
            let y = obstacle_float(e, obstacle, y);
            let x = obstacle_float(e, obstacle, x);
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(point_addr), x, y, z)
            );
        }
        let shape_slot = at(0x80);
        let shape = e
            .call(
                MAKE_QUAD_BOX,
                &args![
                    at(0x7c),
                    at(0x64),
                    at(0x70),
                    at(0x18),
                    at(0x30),
                    at(0x4c),
                    at(0x8c),
                    at(0x24),
                    at(0x40),
                    1u32
                ],
            )
            .u32();
        pointer_init(e, shape_slot, shape);
        let data = pointer_get(e, obstacle);
        let center = data + CENTER;
        let shape_object = pointer_get(e, shape_slot);
        e.call(SHAPE_SET_CENTER, &args![shape_object, center]);
        let data = pointer_get(e, obstacle);
        let orientation = data + ORIENTATION;
        let shape_object = pointer_get(e, shape_slot);
        e.call(SHAPE_SET_ORIENTATION, &args![shape_object, orientation]);
        let data = pointer_get(e, obstacle);
        e.call(NI_POINTER_ASSIGN, &args![data + SP_3D_NODE, shape_slot]);
        e.call(NI_POINTER_ASSIGN, &args![node, shape_slot]);
        pointer_release(e, shape_slot);
    });
}

// Typed from 006c5b20
/// `NavMeshObstacleManager::AddBoundingBox3DNode` (Xbox PDB): gives an obstacle a fresh debug box.
/// `obstacle` is the address of its `NiPointer<ObstacleData>`. An existing `sp3DNode` is first
/// detached from the root node (virtual slot `0xe8`); a new box is created
/// ([`create_bounding_box3d_node`]), attached to the root (slot `0xdc`) and the root's properties
/// and update are refreshed.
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
            create_bounding_box3d_node(e, this, obstacle, node)
        );
        attach_to_root(e, this, node);
        update_root(e, this);
        pointer_release(e, node);
    });
}

// Typed from 006c5c50
/// Removes the debug box of an obstacle. When the manager has a root node and the obstacle's
/// `sp3DNode` is set, the box is detached from the root (virtual slot `0xe8`) and `sp3DNode` is
/// cleared. `obstacle` is the address of the obstacle's `NiPointer<ObstacleData>`.
pub fn remove_bounding_box_node(e: &mut Engine, this: Ptr, obstacle: u32) {
    let root_slot = this.addr() + SP_OBSTACLE_ROOT_NODE;
    if pointer_get(e, root_slot) == 0 {
        return;
    }
    let data = pointer_get(e, obstacle);
    if pointer_get(e, data + SP_3D_NODE) == 0 {
        return;
    }
    let root = pointer_get(e, root_slot);
    let data = pointer_get(e, obstacle);
    let node = pointer_get(e, data + SP_3D_NODE);
    e.vcall(root, NODE_DETACH_CHILD_SLOT, &args![node]);
    let data = pointer_get(e, obstacle);
    e.call(NI_POINTER_SET, &args![data + SP_3D_NODE, 0u32]);
}

// Typed from 006c5ce0
/// Hands an `ObstacleTaskData` to the tasklet group: the task is added to `BackgroundTasks` under
/// `ProcessedTaskLock`, a `BSTasklet` holding it is offered to `ObstacleTaskletGroup` up to 100
/// times (a `Sleep(0)` between the tries) and, when the group never takes it, the task leaves
/// `BackgroundTasks` again. True when the group took it.
pub fn queue_task(e: &mut Engine, this: Ptr, task: u32) -> bool {
    let manager = this.addr();
    let lock = manager + PROCESSED_TASK_LOCK;
    let tasks = manager + BACKGROUND_TASKS;
    let group = manager + TASKLET_GROUP;
    // The 8-byte tasklet, then the stack word holding the task argument.
    e.with_stack(12, |e, frame| {
        let tasklet = frame.addr();
        let task_slot = tasklet + 8;
        e.mem.set_u32(task_slot, task);
        e.call(TASKLET_CTOR, &args![tasklet]);
        e.call(TASKLET_SET_DATA, &args![tasklet, task]);
        e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
        e.call(ARRAY_ADD, &args![tasks, task_slot]);
        e.call(SPIN_LOCK_UNLOCK, &args![lock]);
        let mut tries = 0;
        loop {
            if e.call(TASKLET_GROUP_ADD, &args![group, tasklet, 0u32])
                .bool()
            {
                e.call(TASKLET_DTOR, &args![tasklet]);
                return true;
            }
            tries += 1;
            if tries >= TASK_HAND_OVER_TRIES {
                e.call(SPIN_LOCK_LOCK, &args![lock, 0u32]);
                let index = e
                    .call(ARRAY_FIND, &args![tasks, task_slot, 0u32, TASK_COMPARATOR])
                    .i32();
                if index != -1 {
                    e.call(ARRAY_REMOVE, &args![tasks, index, 1u32]);
                }
                e.call(SPIN_LOCK_UNLOCK, &args![lock]);
                e.call(TASKLET_DTOR, &args![tasklet]);
                return false;
            }
            e.call(SLEEP, &args![0u32]);
        }
    })
}
