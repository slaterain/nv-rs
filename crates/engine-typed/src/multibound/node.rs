//! `BSMultiBoundNode`: the multibound base node's members (constructor, clone, streaming,
//! comparison, viewer strings, deleting destructor), its shape checks and the occluder test. The
//! node's own passes and world bound are in the scene and culling families; this module holds what
//! no other family does.
//!
//! **Floats.** The occluder test copies the camera point into a frustum-plane constructor and
//! stores only integers; the rest moves pointers and words. The family's row is `Threads::Both`.

use super::FAMILY;
use crate::crt;
use crate::scene;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BSMultiBoundNode`'s vtable.
const BS_MULTI_BOUND_NODE_VTABLE: u32 = 0x010c_1d14;
/// `BSMultiBoundNode`'s RTTI (`00c47650`, native in the scene family, answers it).
const BS_MULTI_BOUND_NODE_RTTI: u32 = 0x0120_2e74;
/// `BSNiNode`'s constructor, rebuild-from-source, destructor and copy members (native in the
/// scene family).
/// `NiPointer` assignment (`0066b0d0`, native in the scene family) and the imported
/// `InterlockedIncrement`/`InterlockedDecrement`.
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiNode::LoadBinary` (`00a5dd40`), `LinkObject` (`00a5e9d0`), `RegisterStreamables`
/// (`00a5e5b0`), `SaveBinary` (`00a5e880`), `IsEqual` (`00a5e600`) and `GetViewerStrings`
/// (`00a5ea70`).
const NI_NODE_LOAD_BINARY: u32 = 0x00a5_dd40;
const NI_NODE_LINK_OBJECT: u32 = 0x00a5_e9d0;
const NI_NODE_REGISTER_STREAMABLES: u32 = 0x00a5_e5b0;
const NI_NODE_SAVE_BINARY: u32 = 0x00a5_e880;
const NI_NODE_IS_EQUAL: u32 = 0x00a5_e600;
const NI_NODE_GET_VIEWER_STRINGS: u32 = 0x00a5_ea70;
/// `NiStream::GetObjectFromLinkID` (`00a63430`); the link-id read beside it (`00a645b0`) has no
/// name and is called by address.
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `NiGetViewerString` (`00a7d330`), its two-word overload (`00a7d5e0`) and the strings' add
/// (`0096a610`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_OV11: u32 = 0x00a7_d5e0;
const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;
/// The cull mode labels.
const CULL_MODE_LABEL: u32 = 0x010c_1e28;
const CULL_MODE_NORMAL: u32 = 0x0109_0d1c;
const CULL_MODE_ALLPASS: u32 = 0x010c_1e3c;
const CULL_MODE_ALLFAIL: u32 = 0x010c_1e34;
/// `NiFrustumPlanes`' constructor (`0045c620`) and `BSOcclusionPlane::GetFrustumPlanes`
/// (`00c33870`).
const FRUSTUM_PLANES_CONSTRUCT: u32 = 0x0045_c620;
const OCCLUSION_PLANE_GET_FRUSTUM_PLANES: u32 = 0x00c3_3870;
/// The frustum-planes local's size.
const FRUSTUM_PLANES_SIZE: u32 = 0x6c;
/// `BSMultiBoundNode` fields (PC offsets): `spMultiBound` +0xac, `CullingMode` +0xb0,
/// `NiAVObject::m_uFlags` +0x30 and `m_pkParent` +0x18.
const MULTI_BOUND: u32 = 0xac;
const CULLING_MODE: u32 = 0xb0;
const AV_OBJECT_FLAGS: u32 = 0x30;
const PARENT: u32 = 0x18;
/// The node's size.
const BS_MULTI_BOUND_NODE_SIZE: u32 = 0xb4;

/// Adds the string `text` to the viewer strings through a local word, as the exe does.
fn add_viewer_string(e: &mut Engine, strings: Ptr, text: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), text);
        e.call(VIEWER_STRINGS_ADD, &args![strings, local]);
    });
}

// Typed from 00c46970
/// `BSMultiBoundNode::BSMultiBoundNode`: the `BSNiNode` constructor, the vtable, the
/// `NiPointer` at +0xac made null and assigned null, and flag 0x800 of `m_uFlags` set. Answers
/// `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        scene::FAMILY,
        0x00c5_f570,
        scene::bsninode::construct(e, this.cast())
    );
    e.mem.set_u32(base, BS_MULTI_BOUND_NODE_VTABLE);
    let pointer = base.wrapping_add(MULTI_BOUND);
    e.mem.set_u32(pointer, 0);
    let held = e.mem.u32(pointer);
    if held != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
    }
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(pointer), Ptr::NULL)
    );
    let flags = e.mem.u32(base.wrapping_add(AV_OBJECT_FLAGS));
    e.mem
        .set_u32(base.wrapping_add(AV_OBJECT_FLAGS), flags | 0x800);
    this
}

// Typed from 00c46a40
/// A `BSMultiBoundNode` constructor with one word: the `BSNiNode` base `00c5f680(word, 1)`,
/// the vtable, and the `NiPointer` at +0xac made null and assigned null. Answers `this`.
pub fn construct_with_word(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        scene::FAMILY,
        0x00c5_f680,
        scene::bsninode::build_from_source(e, this.cast(), Ptr::new(word), true)
    );
    e.mem.set_u32(base, BS_MULTI_BOUND_NODE_VTABLE);
    let pointer = base.wrapping_add(MULTI_BOUND);
    e.mem.set_u32(pointer, 0);
    let held = e.mem.u32(pointer);
    if held != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
    }
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(pointer), Ptr::NULL)
    );
    this
}

// Typed from 00c46af0
/// The `BSMultiBoundNode` destructor body: the vtable, `spMultiBound` assigned null, the
/// member's release, then the `BSNiNode` destructor body.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, BS_MULTI_BOUND_NODE_VTABLE);
    let pointer = base.wrapping_add(MULTI_BOUND);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(pointer), Ptr::NULL)
    );
    let held = e.mem.u32(pointer);
    if held != 0
        && e.call(IMPORT_INTERLOCKED_DECREMENT, &args![held.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(held, 4, &[]);
    }
    typed_call!(
        scene::FAMILY,
        0x00c5_faa0,
        scene::bsninode::destruct(e, this.cast())
    );
}

// Typed from 00c46ba0
/// `BSMultiBoundNode::CreateClone`: allocates 0xb4 bytes and constructs the clone (null when
/// the allocation fails), then copies the members into it. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, BS_MULTI_BOUND_NODE_SIZE)
    );
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00c4_6970, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    typed_call!(FAMILY, 0x00c4_6c30, copy_members(e, this, clone, cloning));
    clone
}

// Typed from 00c46c30
/// `BSMultiBoundNode::CopyMembers`: the `BSNiNode` copy, the clone's `spMultiBound` set to what
/// this node's multi-bound's slot +0x48 makes with the cloning process, and `CullingMode`
/// copied.
pub fn copy_members(e: &mut Engine, this: Ptr, clone: Ptr, cloning: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00c5_fb60,
        scene::bsninode::copy_members(e, this.cast(), clone.cast(), cloning.addr())
    );
    let multi_bound = e.mem.u32(this.addr().wrapping_add(MULTI_BOUND));
    let copy = e.vcall(multi_bound, 0x48, &args![cloning]).u32();
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(
            e,
            Ptr::new(clone.addr().wrapping_add(MULTI_BOUND)),
            Ptr::new(copy)
        )
    );
    let mode = e.mem.u32(this.addr().wrapping_add(CULLING_MODE));
    e.mem.set_u32(clone.addr().wrapping_add(CULLING_MODE), mode);
}

// Typed from 00c46ca0
/// `BSMultiBoundNode::LoadBinary`: `NiNode::LoadBinary`, then the stream's link-id read.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_NODE_LOAD_BINARY, &args![this, stream]);
    e.call(0x00a6_45b0, &args![stream]);
}

// Typed from 00c46cd0
/// `BSMultiBoundNode::LinkObject`: `NiNode::LinkObject`, then the stream's next linked object
/// assigned to `spMultiBound`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_NODE_LINK_OBJECT, &args![this, stream]);
    let object = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(
            e,
            Ptr::new(this.addr().wrapping_add(MULTI_BOUND)),
            Ptr::new(object)
        )
    );
}

// Typed from 00c46d10
/// `BSMultiBoundNode::RegisterStreamables`: false when `NiNode::RegisterStreamables` answers
/// false; else the multi-bound's slot +0x54 with the stream, and true.
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !e
        .call(NI_NODE_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let multi_bound = e.mem.u32(this.addr().wrapping_add(MULTI_BOUND));
    e.vcall(multi_bound, 0x54, &args![stream]);
    true
}

// Typed from 00c46d60
/// `BSMultiBoundNode::SaveBinary`: `NiNode::SaveBinary`, then the stream's slot +0x30 with
/// `spMultiBound` (its link id).
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(NI_NODE_SAVE_BINARY, &args![this, stream]);
    let multi_bound = e.mem.u32(this.addr().wrapping_add(MULTI_BOUND));
    e.vcall(stream.addr(), 0x30, &args![multi_bound]);
}

// Typed from 00c46da0
/// `BSMultiBoundNode::IsEqual`: `NiNode::IsEqual` runs, but its answer is replaced: true
/// exactly when both nodes hold the same `spMultiBound`.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    e.call(NI_NODE_IS_EQUAL, &args![this, other]);
    e.mem.u32(this.addr().wrapping_add(MULTI_BOUND))
        == e.mem.u32(other.addr().wrapping_add(MULTI_BOUND))
}

// Typed from 00c46df0
/// The `BSMultiBoundNode` factory: 0xb4 bytes allocated, constructed; null when the
/// allocation fails.
pub fn create(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, BS_MULTI_BOUND_NODE_SIZE)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c4_6970, construct(e, Ptr::new(block)))
}

// Typed from 00c46e70
/// `BSMultiBoundNode::GetViewerStrings`: `NiNode::GetViewerStrings`, the class name, then
/// `"cull mode"` with its mode's name, each added; when the multi-bound has a shape, the
/// shape's slot +0x60 adds its own.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.call(NI_NODE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(BS_MULTI_BOUND_NODE_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    add_viewer_string(e, strings, text);
    let mode = if e.mem.u32(this.addr().wrapping_add(CULLING_MODE)) == 0 {
        CULL_MODE_NORMAL
    } else if e.mem.u32(this.addr().wrapping_add(CULLING_MODE)) == 1 {
        CULL_MODE_ALLPASS
    } else {
        CULL_MODE_ALLFAIL
    };
    let text = e
        .call(NI_GET_VIEWER_STRING_OV11, &args![CULL_MODE_LABEL, mode])
        .u32();
    add_viewer_string(e, strings, text);
    let multi_bound = e.mem.u32(this.addr().wrapping_add(MULTI_BOUND));
    if multi_bound != 0 && e.mem.u32(multi_bound.wrapping_add(0xc)) != 0 {
        let shape = e.mem.u32(
            e.mem
                .u32(this.addr().wrapping_add(MULTI_BOUND))
                .wrapping_add(0xc),
        );
        e.vcall(shape, 0x60, &args![strings]);
    }
}

/// Whether `object` is a `BSMultiBoundNode` exactly: its slot +8 answers the class RTTI.
fn is_multi_bound_node(e: &mut Engine, object: u32) -> bool {
    e.vcall(object, 8, &args![]).u32() == BS_MULTI_BOUND_NODE_RTTI
}

// Typed from 00c474a0
/// The nearest `BSMultiBoundNode` from `object` up through the parents, the object itself
/// first; each test is the object's `GetRTTI` (slot +8), and the one found is tested again.
/// Null when there is none.
pub fn nearest_multi_bound_node(e: &mut Engine, object: Ptr) -> Ptr {
    let mut at = object.addr();
    while at != 0 {
        if is_multi_bound_node(e, at) {
            break;
        }
        at = e.mem.u32(at.wrapping_add(PARENT));
    }
    if at != 0 && is_multi_bound_node(e, at) {
        Ptr::new(at)
    } else {
        Ptr::NULL
    }
}

// Typed from 00c47530
/// `BSMultiBoundNode::QPointWithin`: the multi-bound's slot +0x8c with the point; its whole
/// `EAX` is the answer.
pub fn q_point_within(e: &mut Engine, this: Ptr, point: Ptr) -> u32 {
    let multi_bound = e.mem.u32(this.addr().wrapping_add(MULTI_BOUND));
    e.vcall(multi_bound, 0x8c, &args![point]).u32()
}

// Typed from 00c47570
/// `BSMultiBoundNode::CheckBound`: the multi-bound's shape slot +0x98 with the word.
pub fn check_bound(e: &mut Engine, this: Ptr, bound: Ptr) -> u32 {
    let shape = e.mem.u32(
        e.mem
            .u32(this.addr().wrapping_add(MULTI_BOUND))
            .wrapping_add(0xc),
    );
    e.vcall(shape, 0x98, &args![bound]).u32()
}

// Typed from 00c475c0
/// `BSMultiBoundNode::CheckBound`, the other overload: the shape's slot +0x94.
pub fn check_bound_ov2(e: &mut Engine, this: Ptr, bound: Ptr) -> u32 {
    let shape = e.mem.u32(
        e.mem
            .u32(this.addr().wrapping_add(MULTI_BOUND))
            .wrapping_add(0xc),
    );
    e.vcall(shape, 0x94, &args![bound]).u32()
}

// Typed from 00c47610
/// `BSMultiBoundNode` scalar deleting destructor: the destructor body and, when bit 0 of
/// `flags` is set, the sized free of 0xb4 bytes. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c4_6af0, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0xb4)
        );
    }
    this
}

// Typed from 00c47150
/// `BSMultiBoundNode::VisibleAgainstActiveOccluders`: visible when the culler's mode is 3 or 1,
/// or without an occluder. Otherwise the occluder's frustum planes for the point go to the
/// multi-bound shape's slot +0xa0: when that answers true the shape's state becomes 2 and the
/// answer is false, else true.
#[allow(clippy::too_many_arguments)]
pub fn visible_against_active_occluders(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    culler: Ptr,
    occluder: Ptr,
) -> bool {
    let mode = e.mem.u32(culler.addr().wrapping_add(0x90));
    if mode == 3 || e.mem.u32(culler.addr().wrapping_add(0x90)) == 1 {
        return true;
    }
    if occluder.is_null() {
        return true;
    }
    e.with_stack(FRUSTUM_PLANES_SIZE, |e, planes| {
        e.call(FRUSTUM_PLANES_CONSTRUCT, &args![planes]);
        e.call(
            OCCLUSION_PLANE_GET_FRUSTUM_PLANES,
            &args![occluder, x, y, z, planes],
        );
        let shape = e.mem.u32(
            e.mem
                .u32(this.addr().wrapping_add(MULTI_BOUND))
                .wrapping_add(0xc),
        );
        if e.vcall(shape, 0xa0, &args![planes]).bool() {
            let shape = e.mem.u32(
                e.mem
                    .u32(this.addr().wrapping_add(MULTI_BOUND))
                    .wrapping_add(0xc),
            );
            e.mem.set_u32(shape.wrapping_add(8), 2);
            false
        } else {
            true
        }
    })
}
