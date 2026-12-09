//! `BSDistantTreeShaderProperty`'s methods the linker placed in `run_00bb7210.cpp`: its RTTI
//! getter, `CreateClone`, the instance filler, the create function, the deleting destructor,
//! `GetRenderPasses` and `GetViewerStrings`.
//!
//! The class is 0x68 bytes on PC: the base `BSShaderProperty`'s fields at its own offsets, then
//! `uiInstanceCount` +0x60 and `pInstancesA` +0x64. An instance is 0x20 bytes (`InstanceData`:
//! position +0, `fScale` +0xc, `fzrot1` +0x10, `fzrot2` +0x14).
//!
//! Floats: the instance filler stores the exe's float copies (through the x87 stack) and the
//! `sin`/`cos` results the C runtime answers as doubles; `GetRenderPasses`' alpha product is one
//! x87 multiply over [`Real`]. Each rounds as the running thread's x87 does.

use crate::native::Real;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The RTTI record (`012007c8`) and the vtable (`010b9c40`).
const RTTI: u32 = 0x0120_07c8;
const VTABLE: u32 = 0x010b_9c40;
/// `BSShaderNoLightingProperty::ms_RTTI` (`011fa05c`), whose name the viewer strings add.
const NO_LIGHTING_RTTI: u32 = 0x011f_a05c;
/// The allocation (`00aa13e0`), the sized free (`00aa1460`), the memory manager (`011f6238`)
/// and its deallocation (`00aa4060`).
const ALLOCATE: u32 = 0x00aa_13e0;
const FREE_SIZED: u32 = 0x00aa_1460;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The class's constructor (`00bb7170`), the shader property's destructor body (`00baa0e0`) and
/// member copy (`00ba8b10`).
const CONSTRUCT: u32 = 0x00bb_7170;
const SHADER_PROPERTY_DESTROY: u32 = 0x00ba_a0e0;
const SHADER_PROPERTY_COPY_MEMBERS: u32 = 0x00ba_8b10;
/// The C runtime's cosine and sine (`00ec9f70`, `00eca0a0`).
const COSINE: u32 = 0x00ec_9f70;
const SINE: u32 = 0x00ec_a0a0;
/// `SetAlpha` (`00ba8ab0`), `CheckCreateRenderPassArray` (`00ba95e0`), the silhouette list's
/// make (`00ba9820`) and `RenderPassArray::Add` (`00ba9ee0`).
const SET_ALPHA: u32 = 0x00ba_8ab0;
const CHECK_CREATE_RENDER_PASS_ARRAY: u32 = 0x00ba_95e0;
const CHECK_CREATE_SILHOUETTE_PASSES: u32 = 0x00ba_9820;
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// `GetViewerStrings` (`00ba9890`), `NiGetViewerString` (`00a7d330`) and the string array's
/// grow (`0096ad30`) and set (`0096ae90`).
const GET_VIEWER_STRINGS: u32 = 0x00ba_9890;
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

/// `BSShaderProperty`'s fields this file reads: `fFadeAlpha` +0x2c, `iLastRenderPassState`
/// +0x38, `pRenderPassList` +0x3c, `pSilhouettePassList` +0x54.
const FADE_ALPHA: u32 = 0x2c;
const LAST_RENDER_PASS_STATE: u32 = 0x38;
const RENDER_PASS_LIST: u32 = 0x3c;
const SILHOUETTE_PASS_LIST: u32 = 0x54;
/// `pInstancesA` +0x64.
const INSTANCES: u32 = 0x64;

/// 0x68 bytes from `00aa13e0` constructed as the class, or null when the allocation gave none.
fn new_distant_tree(e: &mut Engine) -> u32 {
    let block = e.call(ALLOCATE, &args![0x68u32]).u32();
    if block == 0 {
        return 0;
    }
    e.call(CONSTRUCT, &args![block]).u32()
}

// Typed from 00bb7200
/// `GetRTTI` (vtable slot +8): the RTTI record `012007c8`.
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI
}

// Typed from 00bb7210
/// `CreateClone` (slot +0x48), one word (the cloning process): a new distant-tree property (null
/// when the allocation gave none) gets `BSShaderProperty`'s members. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let clone = new_distant_tree(e);
    e.call(SHADER_PROPERTY_COPY_MEMBERS, &args![this, clone, process]);
    clone
}

/// `FLD`/`FSTP` of a float: the exe's copy, which quiets a signalling NaN.
fn copy(bits: u32) -> u32 {
    engine_core::x87::x87_quiet_bits(bits)
}

// Typed from 00bb7290
/// Six words (an instance index, the position, an angle and a scale): fills instance `index` of
/// `pInstancesA` with the position, the scale (+0xc), and the angle's cosine (+0x10) and sine
/// (+0x14) from the C runtime, each stored as a float.
#[allow(clippy::too_many_arguments)]
pub fn fill_instance(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    x: f32,
    y: f32,
    z: f32,
    angle: f32,
    scale: f32,
) {
    let base = this.addr();
    let offset = index << 5;
    let put = |e: &mut Engine, field: u32, bits: u32| {
        let instances = e.mem.u32(base + INSTANCES);
        e.mem
            .set_u32(instances.wrapping_add(offset).wrapping_add(field), bits);
    };
    put(e, 0, copy(x.to_bits()));
    put(e, 4, copy(y.to_bits()));
    put(e, 8, copy(z.to_bits()));
    put(e, 0xc, copy(scale.to_bits()));
    let angle = engine_core::x87::x87_load32(angle.to_bits());
    let cosine = e.call(COSINE, &args![angle]).f64();
    put(e, 0x10, copy(crate::native::to_float(cosine).to_bits()));
    let sine = e.call(SINE, &args![angle]).f64();
    put(e, 0x14, copy(crate::native::to_float(sine).to_bits()));
}

// Typed from 00bb7300
/// The create function the stream's registration records: a new property, or null when the
/// allocation gave none.
pub fn create_object(e: &mut Engine) -> u32 {
    new_distant_tree(e)
}

// Typed from 00bb7370
/// The scalar deleting destructor (slot 0), one word (the flags): the vtable; `pInstancesA` given
/// back to the memory manager; the shader property's destructor body; with bit 0 of the flags the
/// 0x68 bytes freed. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let instances = e.mem.u32(base + INSTANCES);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, instances]);
    e.call(SHADER_PROPERTY_DESTROY, &args![base]);
    if flags & 1 != 0 {
        e.call(FREE_SIZED, &args![base, 0x68u32]);
    }
    this
}

fn alpha_body<R: Real>(e: &mut Engine, geometry: u32, fade: u32) -> u32 {
    let modifier = e.mem.u32(geometry.wrapping_add(0xa4));
    let alpha = if modifier != 0 {
        R::load(e.mem.u32(modifier + 0x3c)) * R::load(fade)
    } else {
        R::load(fade)
    };
    engine_core::x87::x87_quiet_bits(alpha.store())
}

// Typed from 00bb73f0
/// `GetRenderPasses` (slot +0xa0), six words: null for state 7. Unless the geometry is at -0x9c,
/// the alpha is set to `fFadeAlpha` times the geometry's +0xa4 object's float +0x3c (when there
/// is one). For state 0xf the silhouette list gets pass 0x237 when empty (its first pass's
/// byte +6 cleared) and is answered. Otherwise, when the key (`state << 8 | word`) differs from
/// the last state, the pass list is made, emptied and given pass 0x236 (its first pass's byte +6
/// set to 10), and the key kept; the pass list is answered.
#[allow(clippy::too_many_arguments)]
pub fn get_render_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    state_word: u32,
    _unused_2: u32,
    state: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let base = this.addr();
    let key = (state << 8) | state_word;
    if state == 7 {
        return 0;
    }
    if geometry.wrapping_add(0x9c) != 0 {
        let fade = e.mem.u32(base + FADE_ALPHA);
        let alpha = if crate::native::float_precision() {
            alpha_body::<f32>(e, geometry, fade)
        } else {
            alpha_body::<f64>(e, geometry, fade)
        };
        e.call(SET_ALPHA, &args![this, alpha]);
    }
    if state == 0xf {
        e.call(CHECK_CREATE_SILHOUETTE_PASSES, &args![this, 1u32]);
        let list = e.mem.u32(base + SILHOUETTE_PASS_LIST);
        if e.mem.u32(list.wrapping_add(0x10)) == 0 {
            e.call(
                RENDER_PASS_ARRAY_ADD,
                &args![list, geometry, 0x237u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
            );
            let list = e.mem.u32(base + SILHOUETTE_PASS_LIST);
            let first = e.mem.u32(e.mem.u32(list.wrapping_add(4)));
            e.mem.set_u8(first.wrapping_add(6), 0);
        }
        return e.mem.u32(base + SILHOUETTE_PASS_LIST);
    }
    if e.mem.u32(base + LAST_RENDER_PASS_STATE) != key {
        e.call(CHECK_CREATE_RENDER_PASS_ARRAY, &args![this, 1u32]);
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        e.mem.set_u32(list.wrapping_add(0x10), 0);
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        e.call(
            RENDER_PASS_ARRAY_ADD,
            &args![list, geometry, 0x236u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
        );
        let list = e.mem.u32(base + RENDER_PASS_LIST);
        let first = e.mem.u32(e.mem.u32(list.wrapping_add(4)));
        e.mem.set_u8(first.wrapping_add(6), 10);
        e.mem.set_u32(base + LAST_RENDER_PASS_STATE, key);
    }
    e.mem.u32(base + RENDER_PASS_LIST)
}

// Typed from 00bb74e0
/// `GetViewerStrings` (slot +0x60), one word (the string array): the base's strings run; then the
/// viewer string of the name at `BSShaderNoLightingProperty`'s RTTI is added at the array's end
/// (grown by `m_usGrowBy` first when full).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    e.call(GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(NO_LIGHTING_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![name]).u32();
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), text);
        if size >= capacity {
            let grow = u32::from(e.mem.u16(strings + 0xe));
            e.call(ARRAY_SET_SIZE, &args![strings, grow.wrapping_add(size)]);
        }
        e.call(ARRAY_SET_AT, &args![strings, size, element]);
    });
}
