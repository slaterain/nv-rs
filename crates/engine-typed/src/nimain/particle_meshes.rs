//! `NiParticleMeshes`: its thunks to the lines class, creation, clone, the downward update and
//! world data, selective update flags, properties, visibility, purge, viewer strings and RTTI.

use crate::nimain::particles;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiParticleMeshes::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLE_MESHES_RTTI: u32 = 0x011f_5f14;

layout! {
    /// `NiParticleMeshes` (Xbox PDB), 0xcc bytes: the fields this unit touches.
    pub struct NiParticleMeshes: 0xcc {
        /// The world rotation, translation and scale (nine floats, three, one).
        0x68 m_kWorldTransform: [u8; 0x30],
        /// The world scale's magnitude.
        0x98 m_fWorldScale: f32,
        /// The property state.
        0x9c m_spPropertyState: u32,
        /// The model data.
        0xb8 m_spModelData: u32,
        /// The time copied from the update data.
        0xc4 m_fTime: f32,
        /// The byte copied with it (1 in a created object).
        0xc8 m_ucUpdateFlag: u8,
    }
}

/// `NiLines::SaveBinary` (`00a9b1a0`), `NiLines::RegisterStreamables` (`00a9b190`),
/// `NiLines::LoadBinary` (`00a9b180`), `NiLines::LinkObject` (`00a74780`),
/// `NiLines::IsEqual` (`00a89770`) and `NiLines::CopyMembers` (`00a80400`): what the
/// meshes' own functions jump to.
const LINES_SAVE_BINARY: u32 = 0x00a9_b1a0;
const LINES_REGISTER_STREAMABLES: u32 = 0x00a9_b190;
const LINES_LOAD_BINARY: u32 = 0x00a9_b180;
const LINES_LINK_OBJECT: u32 = 0x00a7_4780;
const LINES_IS_EQUAL: u32 = 0x00a8_9770;
const LINES_COPY_MEMBERS: u32 = 0x00a8_0400;

/// `NiParticleMeshes`'s vtable (`010a0a6c`, RTTI `.?AVNiParticleMeshes@@`).
const NI_PARTICLE_MESHES_VTABLE: u32 = 0x010a_0a6c;
/// The Ni allocator `operator new` (`00aa13e0`, `cdecl`) and the sized delete (`00aa1460`).
const NI_NEW: u32 = 0x00aa_13e0;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// `00a9b120` (`thiscall`, no stack words): the constructor body the creation functions run.
const BASE_CONSTRUCT: u32 = 0x00a9_b120;
/// The model data's object at +0x70.
const MESH_DATA: u32 = 0x70;

/// Base functions (`thiscall`): `NiAVObject::UpdateDownwardPass` (`00a59f90`), `00a59fd0`
/// (the same unit), `NiAVObject::UpdateWorldData` (`00a68c60`), `NiAVObject::UpdateProperties`
/// (`00a5a040`), `00a29680`, `NiGeometry`'s destructor (`00a80580`),
/// `SetSelectiveUpdateFlags` (`00a808f0`), `UpdatePropertiesDownward` (`00a80820`) and
/// `PurgeRendererData` (`00a809b0`), `NiParticles::GetViewerStrings` (`00a9b2e0`), and the
/// model data's `00a98c90` (the meshes data unit, no stack words).
const AV_UPDATE_DOWNWARD_PASS: u32 = 0x00a5_9f90;
const AV_UPDATE_DOWNWARD_SELECTED: u32 = 0x00a5_9fd0;
const AV_UPDATE_WORLD_DATA: u32 = 0x00a6_8c60;
const AV_UPDATE_PROPERTIES: u32 = 0x00a5_a040;
const GEOMETRY_DATA_WARNING_PRINT: u32 = 0x00a2_9680;
const GEOMETRY_DESTRUCT: u32 = 0x00a8_0580;
const GEOMETRY_SET_SELECTIVE_UPDATE_FLAGS: u32 = 0x00a8_08f0;
const GEOMETRY_UPDATE_PROPERTIES_DOWNWARD: u32 = 0x00a8_0820;
const GEOMETRY_PURGE_RENDERER_DATA: u32 = 0x00a8_09b0;
const PARTICLE_MESHES_DATA_UPDATE: u32 = 0x00a9_8c90;
/// The slots of the object at model data +0x70 the meshes call: +0xa0 (selective update flags),
/// +0xa4 (world data), +0xb0 (properties downward), +0xd4 (on visible), +0xd8 (purge).
const SLOT_SELECTIVE_UPDATE_FLAGS: u32 = 0xa0;
const SLOT_UPDATE_WORLD_DATA: u32 = 0xa4;
const SLOT_UPDATE_PROPERTIES_DOWNWARD: u32 = 0xb0;
const SLOT_ON_VISIBLE: u32 = 0xd4;
const SLOT_PURGE_RENDERER_DATA: u32 = 0xd8;
/// The RTTI record whose class name the viewer strings add (`011f5f64`).
const VIEWER_NAME_RTTI: u32 = 0x011f_5f64;
/// `NiGetViewerString` (`00a7d330`), and the `NiTArray<char *>` resize (`0096ad30`) and
/// `SetAt` (`0096ae90`).
const VIEWER_STRING_NAME: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

/// The object the meshes forward to (model data +0xb8, then its +0x70).
fn mesh_data(e: &Engine, this: Ptr<NiParticleMeshes>) -> u32 {
    let model = e.mem.u32(this.addr() + 0xb8);
    e.mem.u32(model + MESH_DATA)
}

// Typed from 00a71d10
/// `NiParticleMeshes::SaveBinary` (Xbox PDB): a 5-byte jump to `00a9b1a0` (engine map:
/// `NiLines::SaveBinary`), passing on `this` and its one argument.
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticleMeshes>, stream: Ptr) {
    e.call(LINES_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00a74500
/// `NiParticleMeshes::RegisterStreamables` (Xbox PDB): a 5-byte jump to `00a9b190` (engine
/// map: `NiLines::RegisterStreamables`), passing on `this` and its one argument; returns the
/// target result.
pub fn register_streamables(e: &mut Engine, this: Ptr<NiParticleMeshes>, stream: Ptr) -> bool {
    e.call(LINES_REGISTER_STREAMABLES, &args![this, stream])
        .bool()
}

// Typed from 00a74510
/// `NiParticleMeshes::IsEqual` (Xbox PDB): a 5-byte jump to `00a89770` (engine map:
/// `NiLines::IsEqual`), passing on `this` and its one argument; returns the target result.
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticleMeshes>, other: Ptr) -> bool {
    e.call(LINES_IS_EQUAL, &args![this, other]).bool()
}

// Typed from 00a98e30
/// `NiParticleMeshes::UpdateDownwardPass` (Xbox PDB; the update data): the data's time
/// (through the x87 stack) and its byte +4 copied to +0xc4 and +0xc8, then a jump to
/// `NiAVObject::UpdateDownwardPass` with the same data. The jump passes on both stack
/// words (the callee's `RET 8`), the second as it came.
pub fn update_downward_pass(e: &mut Engine, this: Ptr<NiParticleMeshes>, data: Ptr, word: u32) {
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(data.addr()));
    e.mem.set_u32(this.addr() + 0xc4, time);
    let flag = e.mem.u8(data.addr() + 4);
    e.mem.set_u8(this.addr() + 0xc8, flag);
    e.call(AV_UPDATE_DOWNWARD_PASS, &args![this, data, word]);
}

// Typed from 00a98e50
/// Unnamed in the engine map (the meshes unit; the update data): the data's
/// time (through the x87 stack) copied to +0xc4, then a jump to `00a59fd0` with the same
/// data; the jump passes on both stack words (the callee's `RET 8`).
pub fn fn_00a98e50(e: &mut Engine, this: Ptr<NiParticleMeshes>, data: Ptr, word: u32) {
    let time = engine_core::x87::x87_quiet_bits(e.mem.u32(data.addr()));
    e.mem.set_u32(this.addr() + 0xc4, time);
    e.call(AV_UPDATE_DOWNWARD_SELECTED, &args![this, data, word]);
}

// Typed from 00a98e70
/// Unnamed in the engine map (a function Ghidra did not create; by its body the creation
/// function of `NiParticleMeshes`): allocates 0xcc bytes (`00aa13e0`) and, when that
/// succeeds, runs `00a9b120`, sets the vtable and the byte at +0xc8 to 1. Answers the
/// object, or null.
pub fn create(e: &mut Engine) -> Ptr<NiParticleMeshes> {
    let object = e.call(NI_NEW, &args![0xccu32]).u32();
    if object == 0 {
        return Ptr::NULL;
    }
    e.call(BASE_CONSTRUCT, &args![object]);
    e.mem.set_u32(object, NI_PARTICLE_MESHES_VTABLE);
    e.mem.set_u8(object + 0xc8, 1);
    Ptr::new(object)
}

// Typed from 00a98ed0
/// `NiParticleMeshes::_scalar_deleting_destructor_` (Xbox PDB): `NiGeometry`'s destructor
/// (`00a80580`), then the sized delete of 0xcc bytes when bit 0 of `flags` is set. Answers
/// `this`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiParticleMeshes>,
    flags: u32,
) -> Ptr<NiParticleMeshes> {
    e.call(GEOMETRY_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0xccu32]);
    }
    this
}

// Typed from 00a98f00
/// `NiParticleMeshes::CreateClone` (Xbox PDB): a new object as `00a98e70` makes it, then
/// `CopyMembers` (`00a9b140`) from `this` into it; when the allocation failed `CopyMembers`
/// still runs with a null clone. Answers the clone.
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiParticleMeshes>,
    cloning: Ptr,
) -> Ptr<NiParticleMeshes> {
    let clone = e.call(NI_NEW, &args![0xccu32]).u32();
    if clone != 0 {
        e.call(BASE_CONSTRUCT, &args![clone]);
        e.mem.set_u32(clone, NI_PARTICLE_MESHES_VTABLE);
        e.mem.set_u8(clone + 0xc8, 1);
    }
    typed_call!(
        super::FAMILY,
        0x00a9_b140,
        copy_members(e, this, Ptr::new(clone), cloning)
    );
    Ptr::new(clone)
}

// Typed from 00a98f60
/// `NiParticleMeshes::UpdateWorldData` (Xbox PDB; the update data):
/// `NiAVObject::UpdateWorldData`, the model data's `00a98c90`, then the world transform
/// copied into the local transform of the object at model data +0x70 (rotation to +0x34,
/// translation to +0x58, the scale's magnitude through a float to +0x64) and that object's
/// slot +0xa4 with (data, 0); when the model data's byte +0x74 is set,
/// `NiAVObject::UpdateProperties` and `00a29680` run and the byte is cleared.
pub fn update_world_data(e: &mut Engine, this: Ptr<NiParticleMeshes>, data: Ptr) {
    let meshes = this.addr();
    e.call(AV_UPDATE_WORLD_DATA, &args![this, data]);
    let model = e.mem.u32(meshes + 0xb8);
    let target = e.mem.u32(model + MESH_DATA);
    e.call(PARTICLE_MESHES_DATA_UPDATE, &args![model]);
    for word in 0..9 {
        let value = e.mem.u32(meshes + 0x68 + 4 * word);
        e.mem.set_u32(target + 0x34 + 4 * word, value);
    }
    for (from, to) in [(0x8cu32, 0x58u32), (0x90, 0x5c), (0x94, 0x60)] {
        let value = e.mem.u32(meshes + from);
        e.mem.set_u32(target + to, value);
    }
    let bits = e.mem.u32(meshes + 0x98);
    e.mem.set_u32(
        target + 0x64,
        engine_core::x87::x87_quiet_bits(bits) & 0x7fff_ffff,
    );
    e.vcall(target, SLOT_UPDATE_WORLD_DATA, &args![data, 0u32]);
    if e.mem.u8(model + 0x74) != 0 {
        e.call(AV_UPDATE_PROPERTIES, &args![this]);
        e.call(GEOMETRY_DATA_WARNING_PRINT, &args![this]);
        e.mem.set_u8(model + 0x74, 0);
    }
}

// Typed from 00a99000
/// `NiParticleMeshes::SetSelectiveUpdateFlags` (Xbox PDB; (selective update, a second word
/// it never reads, the rigid flag's address)): `NiGeometry::SetSelectiveUpdateFlags` and the
/// slot +0xa0 of the object at model data +0x70, both with (the first word, 1, the address);
/// then the flag byte is cleared and bit 4 of that object's flags (+0x30) too.
pub fn set_selective_update_flags(
    e: &mut Engine,
    this: Ptr<NiParticleMeshes>,
    selective: u32,
    _unused_2: u32,
    rigid: Ptr,
) {
    e.call(
        GEOMETRY_SET_SELECTIVE_UPDATE_FLAGS,
        &args![this, selective, 1u32, rigid],
    );
    let target = mesh_data(e, this);
    e.vcall(
        target,
        SLOT_SELECTIVE_UPDATE_FLAGS,
        &args![selective, 1u32, rigid],
    );
    e.mem.set_u8(rigid.addr(), 0);
    let flags = e.mem.u32(target + 0x30);
    e.mem.set_u32(target + 0x30, flags & 0xffff_ffef);
}

// Typed from 00a99040
/// `NiParticleMeshes::UpdatePropertiesDownward` (Xbox PDB; the parent's property state):
/// `NiGeometry::UpdatePropertiesDownward`, then slot +0xb0 of the object at model data
/// +0x70, with this object's property state (+0x9c).
pub fn update_properties_downward(e: &mut Engine, this: Ptr<NiParticleMeshes>, state: Ptr) {
    e.call(GEOMETRY_UPDATE_PROPERTIES_DOWNWARD, &args![this, state]);
    let target = mesh_data(e, this);
    e.vcall(
        target,
        SLOT_UPDATE_PROPERTIES_DOWNWARD,
        &args![this.addr() + 0x9c],
    );
}

// Typed from 00a99070
/// `NiParticleMeshes::OnVisible` (Xbox PDB; the culling process): a jump to the mesh
/// data's slot +0xd4 with the same argument.
pub fn on_visible(e: &mut Engine, this: Ptr<NiParticleMeshes>, culler: Ptr) {
    let target = mesh_data(e, this);
    e.vcall(target, SLOT_ON_VISIBLE, &args![culler]);
}

// Typed from 00a99090
/// `NiParticleMeshes::PurgeRendererData` (Xbox PDB; the renderer):
/// `NiGeometry::PurgeRendererData`, then, when there is a model data with an object at
/// +0x70, that object's slot +0xd8 with the renderer.
pub fn purge_renderer_data(e: &mut Engine, this: Ptr<NiParticleMeshes>, renderer: Ptr) {
    e.call(GEOMETRY_PURGE_RENDERER_DATA, &args![this, renderer]);
    let model = e.mem.u32(this.addr() + 0xb8);
    if model == 0 {
        return;
    }
    let target = e.mem.u32(model + MESH_DATA);
    if target != 0 {
        e.vcall(target, SLOT_PURGE_RENDERER_DATA, &args![renderer]);
    }
}

// Typed from 00a990c0
/// `NiParticleMeshes::GetViewerStrings` (Xbox PDB): after `NiParticles::GetViewerStrings`,
/// adds the class name of the RTTI record at `011f5f64` (grown first when full; `SetAt`
/// at the old size).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticleMeshes>, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a9_b2e0,
        particles::get_viewer_strings(e, this.cast(), strings)
    );
    let name = e.mem.u32(VIEWER_NAME_RTTI);
    let text = e.call(VIEWER_STRING_NAME, &args![name]).u32();
    let list = strings.addr();
    let index = u32::from(e.mem.u16(list + 0xa));
    if index >= u32::from(e.mem.u16(list + 8)) {
        let grow = u32::from(e.mem.u16(list + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![strings, grow + index]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![strings, index, slot]);
    });
}

// Typed from 00a98ec0
/// `NiParticleMeshes::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLE_MESHES_RTTI)
}

// Typed from 00a98ea0
/// `NiParticleMeshes::LoadBinary` (Xbox PDB): a 5-byte jump to `00a9b180` (engine map:
/// `NiLines::LoadBinary`), passing on `this` and its one argument.
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticleMeshes>, stream: Ptr) {
    e.call(LINES_LOAD_BINARY, &args![this, stream]);
}

// Typed from 00a98eb0
/// `NiParticleMeshes::LinkObject` (Xbox PDB): a 5-byte jump to `00a74780` (engine map:
/// `NiLines::LinkObject`), passing on `this` and its one argument.
pub fn link_object(e: &mut Engine, this: Ptr<NiParticleMeshes>, stream: Ptr) {
    e.call(LINES_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00a9b140
/// `NiParticleMeshes::CopyMembers` (Xbox PDB): a 5-byte jump to `00a80400` (engine map:
/// `NiLines::CopyMembers`), passing on `this` and its two arguments.
pub fn copy_members(e: &mut Engine, this: Ptr<NiParticleMeshes>, first: Ptr, second: Ptr) {
    e.call(LINES_COPY_MEMBERS, &args![this, first, second]);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a9_8e30,
            update_downward_pass(Ptr<NiParticleMeshes>, Ptr, u32)
        ),
        entry!(0x00a9_8e50, fn_00a98e50(Ptr<NiParticleMeshes>, Ptr, u32)),
        entry!(0x00a9_8e70, create() -> Ptr<NiParticleMeshes>),
        entry!(
            0x00a9_8ed0,
            scalar_deleting_destructor(Ptr<NiParticleMeshes>, u32) -> Ptr<NiParticleMeshes>
        ),
        entry!(
            0x00a9_8f00,
            create_clone(Ptr<NiParticleMeshes>, Ptr) -> Ptr<NiParticleMeshes>
        ),
        entry!(0x00a9_8f60, update_world_data(Ptr<NiParticleMeshes>, Ptr)),
        entry!(
            0x00a9_9000,
            set_selective_update_flags(Ptr<NiParticleMeshes>, u32, u32, Ptr)
        ),
        entry!(
            0x00a9_9040,
            update_properties_downward(Ptr<NiParticleMeshes>, Ptr)
        ),
        entry!(0x00a9_9070, on_visible(Ptr<NiParticleMeshes>, Ptr)),
        entry!(0x00a9_9090, purge_renderer_data(Ptr<NiParticleMeshes>, Ptr)),
        entry!(0x00a9_90c0, get_viewer_strings(Ptr<NiParticleMeshes>, Ptr)),
        entry!(0x00a9_8ec0, get_rtti() -> Ptr),
        entry!(0x00a7_1d10, save_binary(Ptr<NiParticleMeshes>, Ptr)),
        entry!(
            0x00a7_4500,
            register_streamables(Ptr<NiParticleMeshes>, Ptr) -> bool
        ),
        entry!(0x00a7_4510, is_equal(Ptr<NiParticleMeshes>, Ptr) -> bool),
        entry!(0x00a9_8ea0, load_binary(Ptr<NiParticleMeshes>, Ptr)),
        entry!(0x00a9_8eb0, link_object(Ptr<NiParticleMeshes>, Ptr)),
        entry!(0x00a9_b140, copy_members(Ptr<NiParticleMeshes>, Ptr, Ptr)),
    ]
}
