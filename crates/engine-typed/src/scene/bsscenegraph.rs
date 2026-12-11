//! `BSMain/bsscenegraph.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSSceneGraph` is an `NiNode` (0xC0 bytes on PC) that owns a camera, a
//! culling process and a visible array. Its constructor builds the root
//! node, a camera node under it and (unless one is passed) a camera;
//! `SetCameraFOV` builds the camera's view frustum from a field of view, the
//! far distance and the viewport (or the renderer's target) proportions;
//! `SetViewDistanceBasedOnFrameRate` moves the far plane by the frame time
//! when the `bAutoViewDistance` setting is on.
//!
//! The settings the code reads are `Setting` objects whose value is the word
//! at +4 (their names are in the exe's static initializers, e.g.
//! `00fbbf80` for `fNearDistance:Display`). The code tests each setting's
//! address for null before reading it; the addresses are constants, so only
//! the non-null branch runs and the other one is left out.
//!
//! x87: values are computed in `f64` (the game's 53-bit precision) and
//! rounded to `f32` at each `float` store; every `FLD` of a `float` goes
//! through `x87_quiet`.
//!
//! Not translated: the C++ exception-unwinding frames (constructor,
//! destructor, `SetViewDistanceBasedOnFrameRate`) and the constructor's
//! stack cookie check; those functions carry the `Translation incomplete`
//! marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::types::NiAVObject;
crate::image! {pub struct NiCamera / NiCameraImage: 0x114 {
0 prefix:[u8;248], 0xf8 m_fMinNearPlaneDist:f32,0xfc m_fMaxFarNearRatio:f32,0x100 m_kPort_m_left:f32,0x104 m_kPort_m_right:f32,0x108 m_kPort_m_top:f32,0x10c m_kPort_m_bottom:f32,0x110 m_fLODAdjust:f32,
}}

/// Address of the `BSSceneGraph` vtable.
pub(crate) const BS_SCENE_GRAPH_VTABLE: u32 = 0x010c_2714;
/// Address of `BSSceneGraph`'s run-time type information.
pub(crate) const BS_SCENE_GRAPH_RTTI: u32 = 0x0120_3180;
/// Size of a `BSSceneGraph` on PC (the Xbox build is 0xF0).
pub(crate) const BS_SCENE_GRAPH_SIZE: u32 = 0xc0;

// Settings (the value word of each `Setting`).

/// `fNearDistance:Display` (`float`; setting at `01203144`).
const NEAR_DISTANCE: u32 = 0x0120_3148;
/// `fDefaultFOV:Display` (`float`; setting at `01203150`).
const DEFAULT_FOV: u32 = 0x0120_3154;

// Constants read from the exe.

// Other globals.

/// The memory manager instance (`this` of the allocator `00aa3e40`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// The handle the constructor compares a new name string with before
/// releasing it (read from memory as the code does).
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
/// `"%sRoot Node"`, `"%sRoot CameraNode"` and `"%sRoot Camera"`.
const ROOT_NODE_FORMAT: u32 = 0x010c_2700;
const ROOT_CAMERA_NODE_FORMAT: u32 = 0x010c_26ec;
const ROOT_CAMERA_FORMAT: u32 = 0x010c_26dc;

// Callees.
/// The allocator `00aa13e0` (cdecl, size).
const ALLOCATE: u32 = 0x00aa_13e0;
/// The sized free `00aa1460` (cdecl, block, size).
const FREE_SIZED: u32 = 0x00aa_1460;
/// The memory manager's allocation (`00aa3e40`, thiscall, size).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// The memory manager's free (`00aa4060`, thiscall, block).
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// `00aa10f0` (cdecl, one word): called with the visible array's first
/// word before the array is freed.
const VISIBLE_ARRAY_RELEASE: u32 = 0x00aa_10f0;
/// The `NiNode` constructor (`00a5ecb0`, thiscall, initial child count).
const NI_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
/// The `NiNode` destructor body (`00a5e930`, thiscall).
const NI_NODE_DESTRUCT: u32 = 0x00a5_e930;
/// `NiNode::AttachChild(this, child, firstAvailable)` (Xbox PDB).
const NI_NODE_ATTACH_CHILD: u32 = 0x00a5_ed10;
/// The `NiCamera` constructor (`00a712f0`, thiscall, no arguments).
const NI_CAMERA_CONSTRUCT: u32 = 0x00a7_12f0;

/// The `NiPointer` assignment (`0066b0d0`: `this` = the holder,
/// then the new pointer; returns the holder).
const NI_POINTER_ASSIGN: u32 = 0x0066_b0d0;
/// Copies the `NiFixedString` at the address passed into `this`'s name
/// (`00a5b950`).
const SET_NAME: u32 = 0x00a5_b950;
/// Makes an `NiFixedString` handle from a C string (`00a5b690`, cdecl).
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
/// Releases the `NiFixedString` handle at the address passed (`004381d0`,
/// cdecl).
const FIXED_STRING_RELEASE: u32 = 0x0043_81d0;
/// `sprintf_s`-style formatting (`00406d00`, cdecl: buffer, size, format,
/// arguments; it calls `_vsprintf_s`).
const FORMAT: u32 = 0x0040_6d00;
/// The 200-byte object's constructor (`004a0eb0`, thiscall, one word).
const CULLER_CONSTRUCT: u32 = 0x004a_0eb0;
/// `00546780` (thiscall, one byte argument) that the constructor ends
/// with.
const SCENE_GRAPH_FINISH: u32 = 0x0054_6780;

/// Imported `InterlockedDecrement`.
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

/// Vtable slots (byte offsets).
const SLOT_DELETE_THIS: u32 = 0x04;
/// The culling process's slot called with 1 by the destructor (its
/// deleting destructor in the Xbox PDB).
const SLOT_CULLER_DELETE: u32 = 0x40;

/// `NiAVObject::m_kLocal.m_Rotate` on PC (nine floats).
const LOCAL_ROTATE: u32 = 0x34;

crate::image! {
    /// `BSSceneGraph` (Xbox PDB), 0xC0 bytes on PC (members 0x24 lower than
    /// in the Xbox PDB).
    pub struct BSSceneGraph / BSSceneGraphImage: 0xc0 {
0x0 reserved_0: [u8; 172],
0xAC spCamera: Ptr = u32,
0xB0 pVisArray: Ptr = u32,
0xB4 pCuller: Ptr = u32,
0xB8 bMenuSceneGraph: bool,
0xb9 reserved_b9: [u8; 3],
0xBC fCurrentFOV: f32,
}
}

type Graph = Ptr<BSSceneGraph>;

/// A `float` from memory as `FLD` loads it.
fn load_float(e: &Engine, address: u32) -> f64 {
    x87_quiet(e.mem.f32(address)) as f64
}

/// Formats `"<prefix><suffix>"` into a 0x200-byte stack buffer and makes an
/// `NiFixedString` of it; returns the handle (the buffer is on the stack,
/// so the code's null-buffer branch never runs).
fn root_name(e: &mut Engine, format: u32, prefix: u32) -> u32 {
    e.with_stack(0x200, |e, buffer| {
        e.call(FORMAT, &args![buffer, 0x200u32, format, prefix]);
        e.call(FIXED_STRING_CREATE, &args![buffer]).u32()
    })
}

// Typed from 00c517b0
/// `BSSceneGraph::BSSceneGraph` (Xbox PDB): builds the `NiNode`, sets the
/// vtable, clears the camera pointer and the visible array, stores the menu
/// flag, makes the 200-byte culling process (`004a0eb0`; null if the
/// allocation failed) and names the node `"<name>Root Node"`. A new
/// `NiNode` named `"<name>Root CameraNode"` is attached as a child.
///
/// With `camera` set, it becomes the scene graph's camera. Otherwise a new
/// `NiCamera` (`00a712f0`) named `"<name>Root Camera"` does, with the
/// viewport (0, 1, 1, 0), the rotation rows (0, 0, 1), (1, 0, 0), (0, 1, 0),
/// a minimum near-plane distance of 1, the far-to-near ratio
/// `GetFarDistance() / fNearDistance` and the field of view `fDefaultFOV`
/// (`SetCameraFOV` forced). Then the camera is put under the first child
/// (`00c51f20`), `00546780` runs with 1 and flag 0x2000 is set.
// Translation incomplete: 00c517b0 - C++ exception unwinding frame and the stack cookie check (00ec408c) are not translated.
pub fn bs_scene_graph_bs_scene_graph(
    e: &mut Engine,
    this: Graph,
    name: u32,
    menu_scene_graph: bool,
    camera: Ptr,
) -> Graph {
    e.call(NI_NODE_CONSTRUCT, &args![this, 0u32]);
    e.mem.set_u32(this.addr(), BS_SCENE_GRAPH_VTABLE);
    // `NiPointer` initialised to null (its reference increment is skipped
    // since the pointer just stored is null).
    e.set(this, BSSceneGraph::spCamera, Ptr::NULL);
    e.set(this, BSSceneGraph::bMenuSceneGraph, menu_scene_graph);
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 200u32])
        .u32();
    let culler = if block == 0 {
        0
    } else {
        e.call(CULLER_CONSTRUCT, &args![block, 0u32]).u32()
    };
    e.set(this, BSSceneGraph::pCuller, Ptr::new(culler));
    e.set(this, BSSceneGraph::pVisArray, Ptr::NULL);

    // "<name>Root Node": the temporary handle is released inline unless it
    // is the value at `0109b220`.
    let handle = root_name(e, ROOT_NODE_FORMAT, name);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        e.call(SET_NAME, &args![this, slot]);
        let handle = e.mem.u32(slot.addr());
        if handle != e.mem.u32(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });

    // The camera node.
    let block = e.call(ALLOCATE, &args![0xacu32]).u32();
    let camera_node = if block == 0 {
        0
    } else {
        e.call(NI_NODE_CONSTRUCT, &args![block, 0u32]).u32()
    };
    let handle = root_name(e, ROOT_CAMERA_NODE_FORMAT, name);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        e.call(SET_NAME, &args![camera_node, slot]);
        e.call(FIXED_STRING_RELEASE, &args![slot]);
    });
    e.call(NI_NODE_ATTACH_CHILD, &args![this, camera_node, 1u32]);

    let holder = this.addr() + 0xac;
    if !camera.is_null() {
        e.call(NI_POINTER_ASSIGN, &args![holder, camera]);
    } else {
        let block = e.call(ALLOCATE, &args![0x114u32]).u32();
        let new_camera = if block == 0 {
            0
        } else {
            e.call(NI_CAMERA_CONSTRUCT, &args![block]).u32()
        };
        e.call(NI_POINTER_ASSIGN, &args![holder, new_camera]);
        let handle = root_name(e, ROOT_CAMERA_FORMAT, name);
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), handle);
            let camera = e.get(this, BSSceneGraph::spCamera);
            e.call(SET_NAME, &args![camera, slot]);
            e.call(FIXED_STRING_RELEASE, &args![slot]);
        });

        let camera = e.get(this, BSSceneGraph::spCamera).cast::<NiCamera>();
        e.set(camera, NiCamera::m_kPort_m_left, 0.0);
        e.set(camera, NiCamera::m_kPort_m_right, 1.0);
        e.set(camera, NiCamera::m_kPort_m_top, 1.0);
        e.set(camera, NiCamera::m_kPort_m_bottom, 0.0);
        let rotation: [f32; 9] = [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let camera = e.get(this, BSSceneGraph::spCamera);
        for (i, value) in rotation.iter().enumerate() {
            e.mem.set_f32(
                camera.addr() + LOCAL_ROTATE + 4 * u32::try_from(i).unwrap(),
                *value,
            );
        }
        let camera = e.get(this, BSSceneGraph::spCamera).cast::<NiCamera>();
        e.set(camera, NiCamera::m_fMinNearPlaneDist, 1.0);
        let near = load_float(e, NEAR_DISTANCE);
        let far = e.call(0x00c5_2450, &args![this]).f32();
        e.set(
            camera,
            NiCamera::m_fMaxFarNearRatio,
            crate::native::to_float(f64::from(far) / near),
        );
        let fov = x87_quiet(e.mem.f32(DEFAULT_FOV));
        e.call(0x00c5_2020, &args![this, fov, true, 0u32, false]);
    }

    e.call(0x00c5_1f20, &args![this]);
    e.call(SCENE_GRAPH_FINISH, &args![this, 1u32]);
    let flags_field = this.cast::<NiAVObject>();
    let flags = e.get(flags_field, NiAVObject::m_uFlags);
    e.set(flags_field, NiAVObject::m_uFlags, flags | 0x2000);
    this
}

// Typed from 00c51df0
/// The `BSSceneGraph` destructor body: restores the vtable, clears the
/// camera pointer (`NiPointer` assignment of null), deletes the culling
/// process (its slot 0x40 with 1), frees the visible array (`00aa10f0` on
/// its first word, then the memory manager's free), releases whatever the
/// camera pointer still holds and runs the `NiNode` destructor.
// Translation incomplete: 00c51df0 - C++ exception unwinding frame is not translated.
pub fn fn_00c51df0(e: &mut Engine, this: Graph) {
    e.mem.set_u32(this.addr(), BS_SCENE_GRAPH_VTABLE);
    let holder = this.addr() + 0xac;
    e.call(NI_POINTER_ASSIGN, &args![holder, 0u32]);
    let culler = e.get(this, BSSceneGraph::pCuller);
    if !culler.is_null() {
        e.vcall(culler.addr(), SLOT_CULLER_DELETE, &args![1u32]);
    }
    let visible = e.get(this, BSSceneGraph::pVisArray);
    if !visible.is_null() {
        let first = e.mem.u32(visible.addr());
        e.call(VISIBLE_ARRAY_RELEASE, &args![first]);
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, visible]);
    }
    let camera = e.mem.u32(holder);
    if camera != 0 && e.call(INTERLOCKED_DECREMENT, &args![camera + 4]).u32() == 0 {
        e.vcall(camera, SLOT_DELETE_THIS, &args![]);
    }
    e.call(NI_NODE_DESTRUCT, &args![this]);
}

// Typed from 00c52830
/// `BSSceneGraph::_scalar_deleting_destructor_` (Xbox PDB): runs the
/// destructor body and, when bit 0 of `flags` is set, frees the 0xC0 bytes.
/// Returns `this`.
pub fn bs_scene_graph_scalar_deleting_destructor(e: &mut Engine, this: Graph, flags: u32) -> Graph {
    typed_call!(FAMILY, 0x00c5_1df0, fn_00c51df0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_SIZED, &args![this, BS_SCENE_GRAPH_SIZE]);
    }
    this
}

// Typed from 00c52870
/// `BSSceneGraph::GetRTTI` (Xbox PDB): the address of the class's run-time
/// type information.
pub fn bs_scene_graph_get_rtti(_e: &mut Engine, _this: Graph) -> u32 {
    BS_SCENE_GRAPH_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_17b0,
            bs_scene_graph_bs_scene_graph(Ptr<BSSceneGraph>, u32, bool, Ptr) -> Ptr<BSSceneGraph>
        ),
        entry!(0x00c5_1df0, fn_00c51df0(Ptr<BSSceneGraph>)),
        entry!(
            0x00c5_2830,
            bs_scene_graph_scalar_deleting_destructor(Ptr<BSSceneGraph>, u32) -> Ptr<BSSceneGraph>
        ),
        entry!(
            0x00c5_2870,
            bs_scene_graph_get_rtti(Ptr<BSSceneGraph>) -> u32
        ),
    ]
}
