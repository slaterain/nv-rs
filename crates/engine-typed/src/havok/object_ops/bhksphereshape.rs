use super::layouts::BhkSphereShape;
use super::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CONVEX_DESTRUCT: u32 = 0x00c9_fb00;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const SPHERE_SHAPE_COUNT: u32 = 0x0126_8280;
const SPHERE_SHAPE_VTABLE: u32 = 0x0103_0cdc;
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const SPHERE_SHAPE_CONSTRUCT: u32 = 0x0094_dbb0;
const CINFO_RADIUS: u32 = 4;
const PROCESS_SCALE: u32 = 0x10;
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
fn load_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
const VSLOT_COPY_MEMBERS: u32 = 0xc4;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

const SCOPE_WORD: u32 = 0x2b4;
const CONVEX_COPY_CINFO: u32 = 0x00c9_fb70;
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const HAVOK_SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const HAVOK_SPHERE_SIZE: u32 = 0x20;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VSLOT_POST_INIT: u32 = 0xbc;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
const CLASS_RTTI: u32 = 0x0126_8288;
const CONVEX_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
// Typed from 00ca0660
pub fn bhk_sphere_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SPHERE_SHAPE_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(SPHERE_SHAPE_COUNT);
    e.mem.set_u32(SPHERE_SHAPE_COUNT, count.wrapping_sub(1));
    e.call(CONVEX_DESTRUCT, &args![this]);
}

// Typed from 00ca06d0
pub fn constructs_the_shape_in_a_new_block(e: &mut Engine) -> Ptr {
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    Ptr::new(e.call(SPHERE_SHAPE_CONSTRUCT, &args![block]).u32())
}

// Typed from 00ca0740
pub fn bhk_sphere_shape_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    let cinfo = e.with_stack(4, |e, created| {
        e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![created])
            .u32()
    });
    let scale = load_quiet(e, process.addr() + PROCESS_SCALE);
    let radius = load_quiet(e, cinfo + CINFO_RADIUS);
    e.mem.set_f32(
        cinfo + CINFO_RADIUS,
        crate::native::to_float(f64::from(scale) * f64::from(radius)),
    );
    e.call(SHAPE_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00ca0780
pub fn bhk_sphere_shape_create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let scope = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    let mut clone = 0;
    if block != 0 {
        clone = e.call(SPHERE_SHAPE_CONSTRUCT, &args![block]).u32();
    }
    e.vcall(this.addr(), VSLOT_COPY_MEMBERS, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, scope);
    Ptr::new(clone)
}

// Typed from 00ca0840
pub fn bhk_sphere_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkSphereShape>,
    created: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let is_new = e.get(this, BhkSphereShape::pInfo).addr() == 0;
    e.mem.set_u8(created.addr(), u8::from(is_new));
    if is_new {
        let block = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 8u32]).u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            let radius = load_quiet(e, DEFAULT_RADIUS);
            e.mem.set_f32(block + CINFO_RADIUS, radius);
        }
        e.set(this, BhkSphereShape::pInfo, Ptr::new(block));
        if e.get(this, BhkSphereShape::phkObject).addr() != 0 {
            e.call(CONVEX_COPY_CINFO, &args![this, block]);
        }
    }
    let cinfo = e.get(this, BhkSphereShape::pInfo);
    leave_scope(e, scope);
    cinfo
}

// Typed from 00ca0900
pub fn bhk_sphere_shape_init(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    let scope = enter_scope(e);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![HAVOK_SPHERE_SIZE]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([
            HAVOK_SPHERE_SIZE.to_le_bytes()[0],
            HAVOK_SPHERE_SIZE.to_le_bytes()[1],
        ]),
    );
    let radius = x87_quiet_bits(e.mem.u32(cinfo.addr() + CINFO_RADIUS));
    let sphere = e.call(HAVOK_SPHERE_CONSTRUCT, &args![block, radius]).u32();
    e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![sphere]);
    e.call(REMOVE_REFERENCE, &args![sphere]);
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    leave_scope(e, scope);
}

// Typed from 00ca0ac0
pub fn bhk_sphere_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    e.call(CONVEX_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(CLASS_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    let array = strings.addr();
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
    leave_scope(e, scope);
}
