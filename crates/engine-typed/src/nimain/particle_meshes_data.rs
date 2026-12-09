//! `NiParticleMeshesData`: binary load and save, the active vertex count, streamables, equality,
//! RTTI, the constructor and destructor body, particle removal, the mesh update, creation, link
//! and viewer strings.

use crate::native::float_precision;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiParticleMeshesData::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLE_MESHES_DATA_RTTI: u32 = 0x011f_5f0c;

layout! {
    /// `NiParticleMeshesData` (Xbox PDB), 0x78 bytes (the sized delete frees 0x78): its own
    /// fields at the PC offsets the code uses, and the inherited ones this unit reads.
    pub struct NiParticleMeshesData: 0x78 {
        /// `NiGeometryData::m_usVertices` (Xbox PDB), 16 bits.
        0x08 m_usVertices: u16,
        /// `NiGeometryData::m_pkVertex` (Xbox PDB).
        0x20 m_pkVertex: u32,
        /// `NiParticlesData::m_bIsOldRotatingParticlesObject` (Xbox PDB).
        0x40 m_bIsOldRotatingParticlesObject: u8,
        /// `NiParticlesData::m_pfRadii` (Xbox PDB).
        0x4c m_pfRadii: u32,
        /// `NiParticlesData::m_usActive` (Xbox PDB), 16 bits.
        0x50 m_usActive: u16,
        /// `NiParticlesData::m_pfSizes` (Xbox PDB).
        0x54 m_pfSizes: u32,
        /// `NiParticlesData::m_pkRotations` (Xbox PDB).
        0x58 m_pkRotations: u32,
        /// `m_spParticleMeshes` (Xbox PDB): the `NiNode` holding one mesh per particle.
        0x70 m_spParticleMeshes: u32,
        /// `m_bNeedsPropertyEffectUpdate` (Xbox PDB).
        0x74 m_bNeedsPropertyEffectUpdate: u8,
    }
}

/// `NiNode`'s children array (`m_kChildren` base, +0xa0) and the node's virtuals used here:
/// +0xec detaches the child at an index into a pointer out-parameter, +0xf0 detaches the child
/// at an index, +0xf8 sets the child at an index.
const NODE_CHILDREN: u32 = 0xa0;
const NODE_DETACH_CHILD_AT_OUT: u32 = 0xec;
const NODE_DETACH_CHILD_AT: u32 = 0xf0;
const NODE_SET_AT: u32 = 0xf8;
/// `NiParticleMeshesData`'s vtable (its RTTI names `NiParticleMeshesData`).
const NI_PARTICLE_MESHES_DATA_VTABLE: u32 = 0x010a_09bc;
/// `NiParticlesData::LoadBinary`, `SaveBinary`, `IsEqual`, `RemoveParticle` and
/// `GetViewerStrings` (Xbox PDB, `thiscall`, one stack word each), its constructor
/// (`00a963f0`) and destructor body (`00a96800`).
const PARTICLES_DATA_LOAD_BINARY: u32 = 0x00a9_6cf0;
const PARTICLES_DATA_SAVE_BINARY: u32 = 0x00a9_7290;
const PARTICLES_DATA_IS_EQUAL: u32 = 0x00a9_6a30;
const PARTICLES_DATA_REMOVE_PARTICLE: u32 = 0x00a9_64c0;
const PARTICLES_DATA_GET_VIEWER_STRINGS: u32 = 0x00a9_7420;
const PARTICLES_DATA_CONSTRUCTOR: u32 = 0x00a9_63f0;
const PARTICLES_DATA_DESTRUCTOR: u32 = 0x00a9_6800;
/// `NiLinesData::RegisterStreamables` and `NiLinesData::LinkObject` (Xbox PDB, `thiscall`,
/// the stream).
const LINES_DATA_REGISTER_STREAMABLES: u32 = 0x00a8_a9b0;
const LINES_DATA_LINK_OBJECT: u32 = 0x00a8_a9a0;
/// `00a645b0` (`thiscall` on the stream, no stack word): reads the next link id;
/// `NiStream::GetObjectFromLinkID` (Xbox PDB, `thiscall`, no stack word).
const READ_LINK_ID: u32 = 0x00a6_45b0;
const GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `00aa13e0` (`cdecl`, one word): allocates a block of that size.
const ALLOCATE: u32 = 0x00aa_13e0;
/// `00a5ecb0` (`thiscall`, one word; the node unit): the `NiNode` constructor with a
/// child count.
const NODE_CONSTRUCTOR: u32 = 0x00a5_ecb0;
/// `NiQuaternion::ToRotation` (engine map, `004f0180`; `thiscall` on the quaternion, the
/// matrix written).
const QUATERNION_TO_ROTATION: u32 = 0x004f_0180;
/// The import slots of `InterlockedIncrement` and `InterlockedDecrement`.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (Xbox PDB, `cdecl`, one word); the viewer-string array's set-size
/// (`0096ad30`) and set-at (`0096ae90`).
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

/// `value`'s low 16 bits, as the exe keeps an index.
fn low16(value: u32) -> u32 {
    value & 0xffff
}

/// Drops one reference of the counted object at `object` (`InterlockedDecrement` of its
/// count at +4; at zero its virtual +4).
fn release(e: &mut Engine, object: u32) {
    if object != 0 {
        let count = e
            .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32();
        if count == 0 {
            e.vcall(object, 4, &args![]);
        }
    }
}

/// The counted assignment of `object` to the pointer at `slot`: nothing when it is already
/// there; otherwise the old one released, `object` stored and counted.
fn assign(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    release(e, old);
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

// Typed from 00a98a10
/// `NiParticleMeshesData::LoadBinary` (Xbox PDB): `NiParticlesData::LoadBinary`, then the
/// mesh node's link id (`00a645b0`).
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    e.call(PARTICLES_DATA_LOAD_BINARY, &args![this, stream]);
    e.call(READ_LINK_ID, &args![stream]);
}

// Typed from 00a98a30
/// `NiParticleMeshesData::SetActiveVertexCount` (Xbox PDB): every mesh from `count` up to
/// the active count (+0x50) is detached from the mesh node (its virtual +0xf0 with the
/// 16-bit index; the node and the active count read again each time), then the active
/// count becomes `count`, at most the vertex count (+8).
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr<NiParticleMeshesData>, count: u16) {
    let base = this.addr();
    let mut index = count;
    if count < e.mem.u16(base + 0x50) {
        loop {
            let node = e.mem.u32(base + 0x70);
            e.vcall(node, NODE_DETACH_CHILD_AT, &args![u32::from(index)]);
            index = index.wrapping_add(1);
            if index >= e.mem.u16(base + 0x50) {
                break;
            }
        }
    }
    let vertices = e.mem.u16(base + 0x08);
    let active = if count > vertices { vertices } else { count };
    e.mem.set_u16(base + 0x50, active);
}

// Typed from 00a98a80
/// `NiParticleMeshesData::RegisterStreamables` (Xbox PDB): false when
/// `NiLinesData::RegisterStreamables` refuses; otherwise the mesh node registers itself
/// (virtual +0x54, no null check) and the answer is true.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) -> bool {
    if !e
        .call(LINES_DATA_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
    {
        return false;
    }
    let node = e.mem.u32(this.addr() + 0x70);
    e.vcall(node, 0x54, &args![stream]);
    true
}

// Typed from 00a98ab0
/// `NiParticleMeshesData::SaveBinary` (Xbox PDB): `NiParticlesData::SaveBinary`, then the
/// mesh node's link id (the stream's virtual +0x30).
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    e.call(PARTICLES_DATA_SAVE_BINARY, &args![this, stream]);
    let node = e.mem.u32(this.addr() + 0x70);
    e.vcall(stream.addr(), 0x30, &args![node]);
}

// Typed from 00a98ad0
/// `NiParticleMeshesData::IsEqual` (Xbox PDB): `NiParticlesData::IsEqual`, then the mesh
/// nodes' `IsEqual` (virtual +0x5c, no null check).
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticleMeshesData>, other: Ptr) -> bool {
    if !e.call(PARTICLES_DATA_IS_EQUAL, &args![this, other]).bool() {
        return false;
    }
    let node = e.mem.u32(this.addr() + 0x70);
    let other_node = e.mem.u32(other.addr() + 0x70);
    e.vcall(node, 0x5c, &args![other_node]).bool()
}

// Typed from 00a98b00
/// `NiParticleMeshesData::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLE_MESHES_DATA_RTTI)
}

// Typed from 00a98b10
/// Unnamed in the engine map (`thiscall`, no stack word): `NiParticleMeshesData`'s
/// constructor. `NiParticlesData`'s constructor (`00a963f0`), the vtable, a new mesh node
/// (0xac bytes from `00aa13e0`, `NiNode`'s constructor with 0 children; null when the
/// allocation fails) assigned as a counted pointer, `m_bNeedsPropertyEffectUpdate`
/// cleared. Answers `this`.
pub fn constructor(e: &mut Engine, this: Ptr<NiParticleMeshesData>) -> Ptr<NiParticleMeshesData> {
    let base = this.addr();
    e.call(PARTICLES_DATA_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(base, NI_PARTICLE_MESHES_DATA_VTABLE);
    e.mem.set_u32(base + 0x70, 0);
    let block = e.call(ALLOCATE, &args![0xacu32]).u32();
    let node = if block == 0 {
        0
    } else {
        e.call(NODE_CONSTRUCTOR, &args![block, 0u32]).u32()
    };
    assign(e, base + 0x70, node);
    e.mem.set_u8(base + 0x74, 0);
    this
}

// Typed from 00a98b90
/// Unnamed in the engine map (`thiscall`, no stack word): `NiParticleMeshesData`'s
/// destructor body. The vtable, the mesh node released and cleared, released again if
/// anything put one back (without clearing it, as the inlined `NiPointer` destructor does),
/// then `NiParticlesData`'s destructor body (`00a96800`, a `JMP`; its result is passed on).
pub fn destructor_body(e: &mut Engine, this: Ptr<NiParticleMeshesData>) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base, NI_PARTICLE_MESHES_DATA_VTABLE);
    let node = e.mem.u32(base + 0x70);
    if node != 0 {
        release(e, node);
        e.mem.set_u32(base + 0x70, 0);
    }
    let node = e.mem.u32(base + 0x70);
    release(e, node);
    e.call(PARTICLES_DATA_DESTRUCTOR, &args![this]).u32()
}

// Typed from 00a98bf0
/// `NiParticleMeshesData::RemoveParticle` (Xbox PDB): for the last active particle its
/// mesh is detached (the node's virtual +0xf0 with the last index); otherwise the last mesh
/// is detached into a pointer temporary (virtual +0xec, the last index and the temporary's
/// address; the exe keeps it in the argument's stack word), the mesh at `index` detached
/// (+0xf0), the last one set at `index` (+0xf8) and the temporary released. Then
/// `NiParticlesData::RemoveParticle` with the full `index` word.
pub fn remove_particle(e: &mut Engine, this: Ptr<NiParticleMeshesData>, index: u32) {
    let base = this.addr();
    let last = u32::from(e.mem.u16(base + 0x50).wrapping_sub(1));
    let node = e.mem.u32(base + 0x70);
    if low16(index) == last {
        e.vcall(node, NODE_DETACH_CHILD_AT, &args![last]);
        e.call(PARTICLES_DATA_REMOVE_PARTICLE, &args![this, index]);
        return;
    }
    e.with_stack(4, |e, temporary| {
        e.mem.set_u32(temporary.addr(), 0);
        e.vcall(node, NODE_DETACH_CHILD_AT_OUT, &args![last, temporary]);
        let node = e.mem.u32(base + 0x70);
        let short_index = low16(index);
        e.vcall(node, NODE_DETACH_CHILD_AT, &args![short_index]);
        let node = e.mem.u32(base + 0x70);
        let mesh = e.mem.u32(temporary.addr());
        e.vcall(node, NODE_SET_AT, &args![short_index, mesh]);
        let mesh = e.mem.u32(temporary.addr());
        release(e, mesh);
    });
    e.call(PARTICLES_DATA_REMOVE_PARTICLE, &args![this, index]);
}

// Typed from 00a98c90
/// Unnamed in the engine map (`thiscall`, no stack word): by its body the update of the
/// particle meshes from the data. For each active particle with a mesh (the node's
/// children array, +0xa0): the mesh's local translation (+0x58) becomes the particle's
/// vertex, its local rotation (+0x34) the particle's rotation when there are rotations
/// (`NiQuaternion::ToRotation`), and its local scale (+0x64) `|size * radius|` (each step
/// stored as a float).
pub fn meshes_update(e: &mut Engine, this: Ptr<NiParticleMeshesData>) {
    let base = this.addr();
    let mut i = 0u32;
    let mut vertex = 0u32;
    let mut rotation = 0u32;
    while i < u32::from(e.mem.u16(base + 0x50)) {
        let node = e.mem.u32(base + 0x70);
        let children = e.mem.u32(node.wrapping_add(NODE_CHILDREN));
        let mesh = e.mem.u32(children.wrapping_add(4 * i));
        if mesh != 0 {
            let vertices = e.mem.u32(base + 0x20).wrapping_add(vertex);
            for word in 0..3 {
                let value = e.mem.u32(vertices.wrapping_add(4 * word));
                e.mem.set_u32(mesh.wrapping_add(0x58 + 4 * word), value);
            }
            let rotations = e.mem.u32(base + 0x58);
            if rotations != 0 {
                e.call(
                    QUATERNION_TO_ROTATION,
                    &args![rotations.wrapping_add(rotation), mesh.wrapping_add(0x34)],
                );
            }
            let sizes = e.mem.u32(base + 0x54);
            let size = e.mem.u32(sizes.wrapping_add(4 * i));
            let radii = e.mem.u32(base + 0x4c);
            let radius = e.mem.u32(radii.wrapping_add(4 * i));
            e.mem
                .set_u32(mesh.wrapping_add(0x64), scale_of(size, radius));
        }
        rotation = rotation.wrapping_add(0x10);
        i += 1;
        vertex = vertex.wrapping_add(0xc);
    }
}

/// `|size * radius|`: the product as the x87 computes it at the running thread's precision
/// (24 bits on main, 53 on the others) and stores it as a float, then the float's magnitude
/// (`FABS`, a NaN quieted by the store).
fn scale_of(size: u32, radius: u32) -> u32 {
    let product = f64::from(f32::from_bits(size)) * f64::from(f32::from_bits(radius));
    let stored = if float_precision() {
        crate::native::to_float(crate::native::round_to_24_bits(product))
    } else {
        crate::native::to_float(product)
    };
    engine_core::x87::x87_quiet_bits(stored.to_bits()) & 0x7fff_ffff
}

// Typed from 00a98d30
/// Unnamed in the engine map (a function Ghidra did not create; the creation function the
/// stream registers for `NiParticleMeshesData`, `0109f0e0`): a new particle meshes data
/// (0x78 bytes from `00aa13e0`, [`constructor`]) with `m_bIsOldRotatingParticlesObject`
/// (+0x40) set. When the allocation fails the exe still writes that byte at address 0x40.
pub fn create(e: &mut Engine) -> Ptr<NiParticleMeshesData> {
    let block = e.call(ALLOCATE, &args![0x78u32]).u32();
    let object = if block == 0 {
        0
    } else {
        let constructed: Ptr<NiParticleMeshesData> =
            typed_call!(super::FAMILY, 0x00a9_8b10, constructor(e, Ptr::new(block)));
        constructed.addr()
    };
    e.mem.set_u8(object.wrapping_add(0x40), 1);
    Ptr::new(object)
}

// Typed from 00a98d60
/// `NiParticleMeshesData::LinkObject` (Xbox PDB): `NiLinesData::LinkObject`, then the mesh
/// node becomes the stream's object for the next link id (`GetObjectFromLinkID`), assigned
/// as a counted pointer.
pub fn link_object(e: &mut Engine, this: Ptr<NiParticleMeshesData>, stream: Ptr) {
    e.call(LINES_DATA_LINK_OBJECT, &args![this, stream]);
    let node = e.call(GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    assign(e, this.addr() + 0x70, node);
}

// Typed from 00a98dc0
/// `NiParticleMeshesData::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body
/// at `00a98b90`, then the sized delete (`00aa1460`, `(this, size)`) of 0x78 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiParticleMeshesData>,
    flags: u32,
) -> Ptr<NiParticleMeshesData> {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(super::FAMILY, 0x00a9_8b90, destructor_body(e, this));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x78u32]);
    }
    this
}

// Typed from 00a98de0
/// `NiParticleMeshesData::GetViewerStrings` (Xbox PDB): `NiParticlesData::GetViewerStrings`,
/// then appends `NiGetViewerString` of the class name (the first word of
/// `NiParticleMeshesData::ms_RTTI`, `011f5f0c`) to `strings`: when the count (+0xa) is not
/// below the capacity (+8) the array first grows by `m_usGrowBy` (+0xe, `0096ad30`), then
/// `0096ae90` stores the string held in the `strings` argument's stack word at the old
/// count.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticleMeshesData>, strings: Ptr) {
    e.call(PARTICLES_DATA_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(NI_PARTICLE_MESHES_DATA_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![class_name]).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        let count = u32::from(e.mem.u16(strings.addr() + 0xa));
        if count >= u32::from(e.mem.u16(strings.addr() + 8)) {
            let grow_by = u32::from(e.mem.u16(strings.addr() + 0xe));
            e.call(ARRAY_SET_SIZE, &args![strings, grow_by + count]);
        }
        e.call(ARRAY_SET_AT, &args![strings, count, slot]);
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_8a10, load_binary(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8a30,
            set_active_vertex_count(Ptr<NiParticleMeshesData>, u16)
        ),
        entry!(
            0x00a9_8a80,
            register_streamables(Ptr<NiParticleMeshesData>, Ptr) -> bool
        ),
        entry!(0x00a9_8ab0, save_binary(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8ad0,
            is_equal(Ptr<NiParticleMeshesData>, Ptr) -> bool
        ),
        entry!(0x00a9_8b00, get_rtti() -> Ptr),
        entry!(
            0x00a9_8b10,
            constructor(Ptr<NiParticleMeshesData>) -> Ptr<NiParticleMeshesData>
        ),
        entry!(
            0x00a9_8b90,
            destructor_body(Ptr<NiParticleMeshesData>) -> u32
        ),
        entry!(0x00a9_8bf0, remove_particle(Ptr<NiParticleMeshesData>, u32)),
        entry!(0x00a9_8c90, meshes_update(Ptr<NiParticleMeshesData>)),
        entry!(0x00a9_8d30, create() -> Ptr<NiParticleMeshesData>),
        entry!(0x00a9_8d60, link_object(Ptr<NiParticleMeshesData>, Ptr)),
        entry!(
            0x00a9_8dc0,
            scalar_deleting_destructor(Ptr<NiParticleMeshesData>, u32) -> Ptr<NiParticleMeshesData>
        ),
        entry!(
            0x00a9_8de0,
            get_viewer_strings(Ptr<NiParticleMeshesData>, Ptr)
        ),
    ]
}
