use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALLOCATE: u32 = 0x00aa_13e0;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_OBJECT: u32 = 0x011f_6238;
const SIZED_FREE: u32 = 0x00aa_1460;
const STIFF_SPRING_DESTRUCT: u32 = 0x00cc_58c0;
const VTABLE_STIFF_SPRING_CINFO: u32 = 0x010c_5398;
const CAST: u32 = 0x0065_3290;
const TRACKER_QUERY: u32 = 0x00c4_3490;
const TYPE_ENTITY_HOLDER: u32 = 0x0126_81c0;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const QUIT_THREAD: u32 = 0x00cb_b990;
const THREAD_SECTION: u32 = 0x0126_7e48;
fn release_array(e: &mut Engine, me: u32) {
    let data = e.mem.u32(me + 4);
    e.mem.set_u32(me, VTABLE_ARRAY);
    if data != 0 {
        e.vcall(me, 8, &args![data]);
        e.mem.set_u32(me + 4, 0);
        e.mem.set_u32(me + 0xc, 0);
        e.mem.set_u32(me + 8, 0);
    }
}
const VTABLE_ARRAY: u32 = 0x010c_53b4;
const POOL_FREE: u32 = 0x00aa_4060;
const ATTACH_PROPERTY: u32 = 0x0043_9410;
const COLOUR_CALLBACK: u32 = 0x0126_7b64;
const COLOUR_HOOK: u32 = 0x00c8_4cd0;
const COLOUR_HOOK_FLAG: u32 = 0x0126_80fc;
const MATERIAL_CONSTRUCT: u32 = 0x00a7_5650;
const CAPSULE_CONSTRUCT: u32 = 0x0066_d6a0;
const HALF: u32 = 0x0126_7e44;
const RIGID_BODY_CINFO_CONSTRUCT: u32 = 0x00c8_f510;
const RIGID_BODY_CONSTRUCT: u32 = 0x0056_d380;
const TREE_DOUBLE: u32 = 0x0101_2070;
const TREE_FLOAT: u32 = 0x0101_8180;
// Typed from 00c7fa70
pub fn bhk_stiff_spring_constraint_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    e.call(STIFF_SPRING_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(SIZED_FREE, &args![this, 0x10u32]);
    }
    this.addr()
}

// Typed from 00c7fb20
pub fn cinfo_constructor_sets_the_fields(e: &mut Engine, this: Ptr) -> u32 {
    let me = this.addr();
    e.mem.set_u32(me + 4, 0);
    e.mem.set_u32(me + 8, 1);
    e.mem.set_u32(me + 0xc, 0);
    e.mem.set_u32(me + 0x10, 0);
    e.mem.set_u32(me, VTABLE_STIFF_SPRING_CINFO);
    me
}

// Typed from 00c7fc20
pub fn bs_simple_array_av_level_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(POOL_ALLOCATE, &args![POOL_OBJECT, count.wrapping_mul(8)])
        .u32()
}

// Typed from 00c80090
pub fn activity_follows_the_tracker_or_the_first_child(e: &mut Engine, object: Ptr) -> bool {
    let me = object.addr();
    let tracker = e.mem.u32(me + 0x1c);
    let mut found = 0;
    if tracker != 0 {
        found = e.vcall(tracker, 0x38, &args![]).u32();
    }
    if found == 0 {
        let record = e.call(TRACKER_QUERY, &args![me]).u32();
        if record == 0 || e.mem.u32(record + 0xc) & 2 == 0 {
            return false;
        }
        let first = if e.mem.u16(me + 0xa6) == 0 {
            0
        } else {
            e.mem.u32(e.mem.u32(me + 0xa0))
        };
        let inner = e.mem.u32(first + 0x1c);
        if inner == 0 {
            return false;
        }
        found = e.vcall(inner, 0x38, &args![]).u32();
        if found == 0 {
            return false;
        }
    }
    let cast_from = e.mem.u32(found + 0x10);
    if cast_from == 0 {
        return false;
    }
    let holder = e.call(CAST, &args![cast_from, TYPE_ENTITY_HOLDER]).u32();
    if holder == 0 {
        return false;
    }
    let body = e.mem.u32(holder + 8);
    if body == 0 {
        return false;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), me);
        let flag = typed_call!(
            FAMILY,
            0x00c9_bff0,
            crate::havok::sdk::hkpentity::hkp_entity_is_active(e, Ptr::new(body), out)
        )
        .addr();
        e.mem.u8(flag) != 0
    })
}

// Typed from 00c80240
pub fn do_thread_shutdown(e: &mut Engine, slot: Ptr) {
    let me = slot.addr();
    let router = e.mem.u32(me);
    if router == 0 {
        return;
    }
    e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![THREAD_SECTION]);
    let allocator = e.mem.u32(router + 0x10);
    let block = e.mem.u32(me + 4);
    e.vcall(allocator, 8, &args![block, 0x5000u32]);
    e.mem.set_u32(me + 4, 0);
    if e.call(IMPORT_GET_CURRENT_THREAD_ID, &args![]).u32() == e.mem.u32(me + 8) {
        e.call(QUIT_THREAD, &args![]);
    }
    let system = typed_call!(
        FAMILY,
        0x00cb_bfc0,
        crate::havok::sdk::hkmemorysystem::hk_memory_system_get_instance(e)
    );
    e.vcall(system, 0x10, &args![router, 1u32]);
    e.mem.set_u32(router + 4, 0);
    e.mem.set_u32(router, 0);
    e.mem.set_u32(router + 8, 0);
    e.mem.set_u32(me, 0);
    e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![THREAD_SECTION]);
}

// Typed from 00c80630
pub fn array_release_frees_the_data_and_clears_the_fields(e: &mut Engine, this: Ptr) {
    release_array(e, this.addr());
}

// Typed from 00c80660
pub fn bs_simple_array_av_level_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    release_array(e, this.addr());
    if flags & 1 != 0 {
        e.call(POOL_FREE, &args![POOL_OBJECT, this]);
    }
    this.addr()
}

// Typed from 00c811f0
pub fn bhk_util_functions_prepare_debug_geom(
    e: &mut Engine,
    geometry: u32,
    owner: u32,
    key: u32,
    colour: Ptr,
) {
    e.with_stack(0xc, |e, copy| {
        let source = colour.addr();
        for word in 0..3 {
            let value = e.mem.u32(source + word * 4);
            e.mem.set_u32(copy.addr() + word * 4, value);
        }
        if e.mem.u8(COLOUR_HOOK_FLAG) != 0 {
            e.call(COLOUR_HOOK, &args![key, copy]);
        }
        let block = e.call(ALLOCATE, &args![0x4cu32]).u32();
        let property = if block != 0 {
            e.call(MATERIAL_CONSTRUCT, &args![block]).u32()
        } else {
            0
        };
        for word in 0..3 {
            let value = e.mem.u32(copy.addr() + word * 4);
            e.mem.set_u32(property + 0x28 + word * 4, value);
        }
        let references = e.mem.u32(property + 0x44);
        e.mem.set_u32(property + 0x44, references.wrapping_add(1));
        e.call(ATTACH_PROPERTY, &args![geometry, property]);
        let callback = e.mem.u32(COLOUR_CALLBACK);
        if callback != 0 {
            e.call(callback, &args![geometry, copy]);
        }
        e.vcall(owner, 0xdc, &args![geometry, 1u32]);
    });
}

// Typed from 00c81380
pub fn bhk_util_functions_create_tree(e: &mut Engine, height: f32, radius: f32) -> u32 {
    let radius_value = x87_load32(radius.to_bits());
    let double_radius = rounded(radius_value + radius_value);
    let mut height_bits = height.to_bits();
    let height_value = x87_load32(height_bits);
    if !height_value.is_nan() && !double_radius.is_nan() && height_value <= double_radius {
        let constant = e.mem.f64(TREE_DOUBLE);
        height_bits = store_float(rounded(double_radius + constant));
    }
    let half = x87_load32(e.mem.u32(HALF));
    let cap_bits = store_float(rounded(half * radius_value));
    let difference = rounded(x87_load32(height_bits) - radius_value);
    let difference_bits = store_float(difference);
    let body_bits = store_float(rounded(half * x87_load32(difference_bits)));
    e.with_stack(0x150, |e, frame| {
        let q = frame.addr();
        e.mem.set_u32(q + 0x14, 0);
        e.mem.set_u32(q + 0x18, cap_bits);
        e.mem.set_u32(q + 0x24, 0);
        e.mem.set_u32(q + 0x28, 0);
        e.mem.set_u32(q + 0x2c, body_bits);
        e.mem.set_u32(q + 0x30, 0);
        e.mem.set_u32(q + 0x34, 0);
        e.mem.set_u32(q + 0x38, 0);
        e.mem.set_u32(q + 0x3c, x87_quiet_bits(cap_bits));
        e.mem.set_u32(q + 0x40, 0);
        let block = e.call(ALLOCATE, &args![0x14u32]).u32();
        let shape = if block != 0 {
            e.call(CAPSULE_CONSTRUCT, &args![block, q + 0x14]).u32()
        } else {
            0
        };
        if shape == 0 {
            return 0;
        }
        e.mem.set_u32(shape + 0x10, 9);
        let cinfo = q + 0x44;
        e.call(RIGID_BODY_CINFO_CONSTRUCT, &args![cinfo]);
        let havok = e.mem.u32(shape + 8);
        e.mem.set_u32(q + 0xf4, 0);
        let constant = x87_quiet_bits(e.mem.u32(TREE_FLOAT));
        e.mem.set_u32(q + 0x104, constant);
        e.mem.set_u32(cinfo, 0x0004_0009);
        e.mem.set_u32(cinfo + 0x20, 0x0004_0009);
        e.mem.set_u32(cinfo + 4, havok);
        e.mem.set_u32(cinfo + 0x24, havok);
        e.mem.set_u8(q + 0x118, 5);
        let block = e.call(ALLOCATE, &args![0x1cu32]).u32();
        let body = if block != 0 {
            e.call(RIGID_BODY_CONSTRUCT, &args![block, cinfo]).u32()
        } else {
            0
        };
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(cinfo + 0x14);
        e.mem.set_u32(cinfo + 0x10, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(cinfo + 0xc);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 3]);
        }
        body
    })
}

// Typed from 00cb9cb0
pub fn bs_simple_array_bone_transf_deallocate(e: &mut Engine, _this: Ptr, block: u32) {
    e.call(POOL_FREE, &args![POOL_OBJECT, block]);
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
