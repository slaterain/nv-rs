use engine_core::prelude::*;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}
fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const POINT_COPY: u32 = 0x0045_8620;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}
fn store_scaled_counters(e: &mut Engine, controller: u32, settings: u32) {
    let factor: f64 = e.global(0x0102_90b0);
    let first = e.mem.u32(settings + 0x38);
    let first = fistp_truncate_i64(factor * fild_unsigned(e, first));
    e.mem.set_u32(
        controller + 0x29c,
        u32::from_le_bytes(first.to_le_bytes()[..4].try_into().unwrap()),
    );
    let second = e.mem.u32(settings + 0x3c);
    let second = fistp_truncate_i64(factor * fild_unsigned(e, second));
    e.mem.set_u32(
        controller + 0x298,
        u32::from_le_bytes(second.to_le_bytes()[..4].try_into().unwrap()),
    );
}
fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let signed = value as i32;
    let mut result = f64::from(signed);
    if signed < 0 {
        result += f64::from(e.global::<f32>(0x0109_9378));
    }
    result
}
fn fistp_truncate_i64(value: f64) -> i64 {
    if value.is_nan() || value >= i64::MAX as f64 || value < i64::MIN as f64 {
        i64::MIN
    } else {
        engine_core::x87::fistp_chop64(value)
    }
}
fn copy_quiet(e: &mut Engine, from: u32, to: u32) {
    let bits = e.mem.u32(from);
    e.mem.set_u32(to, x87_quiet_bits(bits));
}
fn replace_reference(e: &mut Engine, this: u32, key: u32, value: u32) {
    e.mem.set_u32(this + 4, key);
    let old = e.mem.u32(this + 8);
    if old != value {
        if old != 0 {
            release_reference(e, old);
        }
        e.mem.set_u32(this + 8, value);
        if value != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![value + 4]);
        }
    }
    if value != 0 {
        release_reference(e, value);
    }
}
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
fn release_reference(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
// Typed from 00c74e70
pub fn hka_raycast_interface_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010c_4b60);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00c75580
pub fn the_enable_byte_sets_the_flag_and_resets_the_quaternions_when_clear(
    e: &mut Engine,
    this: Ptr,
    enable: u8,
) {
    let base = this.addr();
    let flag = if e.mem.u8(base + 0x43) == 0 {
        u8::from(e.mem.u8(base + 0xb1) != 0 && enable != 0)
    } else {
        e.mem.u8(base + 0xb3)
    };
    e.mem.set_u8(base + 0xb3, flag);
    if enable == 0 {
        let identity = load4(e, 0x010c_71b0);
        store4(e, base + 0x120, identity);
        store4(e, base + 0x170, load4(e, 0x010c_71b0));
        e.mem.set_u8(base + 0x180, 1);
        e.mem.set_u8(base + 0x130, 1);
    }
}

// Typed from 00c757b0
pub fn bhk_ragdoll_controller_get_eye_offset(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    const EYE_VECTOR: u32 = 0x00cd_a8e0;
    const BONE_RECORD: u32 = 0x00cd_a180;
    const TRANSFORM_VECTOR: u32 = 0x00c7_f7a0;
    let base = this.addr();
    if e.mem.u8(base + 0x190) == 0 {
        return false;
    }
    let owner = e.mem.u32(base + 0xf0);
    let source = e.call(EYE_VECTOR, &args![owner, 1u32]).u32();
    e.with_stack(0x10, |e, vector| {
        copy16(e, source, vector.addr());
        let index = i32::from(e.mem.i16(base + 0x144)) as u32;
        let skeleton = e.mem.u32(base + 0x88);
        let flags = e.mem.u32(skeleton + 0x1c);
        let bone = if e.mem.u8(flags.wrapping_add(index.wrapping_mul(4))) & 2 == 0 {
            let records = e.mem.u32(skeleton + 0x10);
            index.wrapping_mul(0x30).wrapping_add(records)
        } else {
            e.call(BONE_RECORD, &args![skeleton, index]).u32()
        };
        e.call(TRANSFORM_VECTOR, &args![vector, bone, vector]);
        e.call(TRANSFORM_VECTOR, &args![vector, base + 0x10, vector]);
        e.call(POINT_COPY, &args![out, vector]);
    });
    true
}

// Typed from 00c75910
pub fn scales_three_floats_and_the_two_counters(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let settings = e.mem.u32(owner + 0x18);
    if settings == 0 {
        return;
    }
    let target = e.mem.u32(e.mem.u32(base + 0x4c));
    for (to, from, factor) in [
        (0xc, 0x10, 0x0102_90d0),
        (0x10, 0xc, 0x0101_ffa0),
        (0x1c, 0x18, 0x0101_2060),
    ] {
        let scale: f64 = e.global(factor);
        let value = f64::from(e.mem.f32(settings + from));
        e.mem
            .set_f32(target + to, crate::native::to_float(value * scale));
    }
    store_scaled_counters(e, base, settings);
}

// Typed from 00c759f0
pub fn copies_the_floats_quietly_and_scales_the_counters(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let settings = e.mem.u32(owner + 0x18);
    if settings == 0 {
        return;
    }
    let target = e.mem.u32(e.mem.u32(base + 0x4c));
    copy_quiet(e, settings + 0x10, target + 0xc);
    copy_quiet(e, settings + 0xc, target + 0x10);
    copy_quiet(e, settings + 0x18, target + 0x1c);
    copy_quiet(e, settings + 4, base + 0x290);
    store_scaled_counters(e, base, settings);
}

// Typed from 00c75ad0
pub fn installs_the_settings_and_copies_twelve_floats(e: &mut Engine, this: Ptr, settings: Ptr) {
    let base = this.addr();
    let block = settings.addr();
    let owner = e.mem.u32(base + 0x2a4);
    e.mem.set_u32(owner + 0x18, block);
    e.mem.set_u8(base + 0x28c, 1);
    let first = e.mem.u8(block);
    e.mem.set_u8(base + 0x28d, first);
    let target = e.mem.u32(e.mem.u32(base + 0x4c));
    for (to, from) in [
        (0, 8),
        (4, 0x1c),
        (8, 0x14),
        (0xc, 0x10),
        (0x10, 0xc),
        (0x14, 0x30),
        (0x18, 0x34),
        (0x1c, 0x18),
        (0x20, 0x20),
        (0x24, 0x24),
        (0x28, 0x28),
        (0x2c, 0x2c),
    ] {
        copy_quiet(e, block + from, target + to);
    }
}

// Typed from 00c75c00
pub fn bhk_ragdoll_controller_reset_pose(
    e: &mut Engine,
    world: u32,
    array: u32,
    flag: u32,
    mode: u32,
) {
    let count = e.mem.u32(array + 8);
    for index in 0..count {
        let element = e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(0x38));
        let object = e.mem.u32(element);
        for word in 0..3 {
            let value = e.mem.u32(element + 0x28 + 4 * word);
            e.mem.set_u32(object + 0x58 + 4 * word, value);
        }
        for word in 0..9 {
            let value = e.mem.u32(element + 4 + 4 * word);
            e.mem.set_u32(object + 0x34 + 4 * word, value);
        }
    }
    e.with_stack(0x10, |e, record| {
        e.call(0x00a5_9c60, &args![world, record]);
    });
    if mode != 4 && mode != 0 {
        e.call(0x00c6_a350, &args![world, mode, 1u32, 0u32, 1u32]);
    }
    if flag & 0xff != 0 {
        e.call(0x00c8_0330, &args![flag, world]);
    }
}

// Typed from 00c75ce0
pub fn item_pointer_setter_without_a_change_only_drops_the_extra_reference(
    e: &mut Engine,
    _this: u32,
    item: Ptr,
    key: u32,
    value: u32,
) {
    replace_reference(e, item.addr(), key, value);
}

// Typed from 00c75f40
pub fn small_stdcall_helpers_store_and_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(
        MEMORY_ALLOCATE,
        &args![MEMORY_MANAGER, count.wrapping_mul(4)],
    )
    .u32()
}

// Typed from 00c78090
pub fn finds_a_record_with_an_enabled_bone(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let count = e.mem.i32(base + 0x230);
    let mut found = false;
    let mut index = 0i32;
    while index < count {
        if found {
            break;
        }
        let records = e.mem.u32(base + 0x22c);
        let block = e
            .mem
            .u32(records.wrapping_add((index as u32).wrapping_mul(0xd0)));
        let size = e.mem.u32(base + 0xa8);
        let bones = [0x18, 0x16, 0x14].map(|offset| {
            let slot = i32::from(e.mem.i16(block + offset)) as u32;
            if size > slot {
                let table = e.mem.u32(base + 0xa4);
                e.mem.u32(table.wrapping_add(slot.wrapping_mul(4)))
            } else {
                0
            }
        });
        found = bones
            .into_iter()
            .any(|bone| bone != 0 && (e.mem.u32(bone + 0x30) >> 1) & 1 == 0);
        index += 1;
    }
    found
}

// Typed from 00c79d60
pub fn sets_the_flag_bits_and_notifies_the_handler(e: &mut Engine, this: Ptr, a: u8, b: u8, c: u8) {
    let base = this.addr();
    let object = e.mem.u32(base + 0x84);
    for (slot, argument) in [(0, a), (4, b), (8, c)] {
        let entries = e.mem.u32(object + 0xa0);
        let entry = e.mem.u32(entries + slot);
        let flags = e.mem.u32(entry + 0x30);
        let flags = if argument == 0 { flags | 1 } else { flags & !1 };
        e.mem.set_u32(entry + 0x30, flags);
    }
    let owner = e.mem.u32(base + 0x58);
    let handler = e.vcall(owner, 0xc, &args![]).u32();
    if handler == 0 {
        return;
    }
    if a == 0 && b == 0 && c == 0 {
        let object = e.mem.u32(base + 0x84);
        e.vcall(handler, 0xe8, &args![object]);
    } else {
        let object = e.mem.u32(base + 0x84);
        if e.mem.u32(object + 0x18) == 0 {
            e.vcall(handler, 0xdc, &args![object, 1u32]);
        }
    }
}

// Typed from 00c7a5d0
pub fn bs_simple_array_bone_transf_allocate(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    e.call(
        MEMORY_ALLOCATE,
        &args![MEMORY_MANAGER, count.wrapping_mul(0x38)],
    )
    .u32()
}

// Typed from 00c7a790
pub fn grows_the_array_and_copies_every_field(e: &mut Engine, this: Ptr, source: Ptr) {
    const RESIZE: u32 = 0x005e_f6a0;
    let destination = this.addr();
    let from = source.addr();
    let array = destination + 0x40;
    let wanted = e.mem.u32(from + 0x48);
    if wanted == 0 {
        let data = e.mem.u32(array + 4);
        if data != 0 {
            e.vcall(array, 8, &args![data]);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 0xc, 0);
            e.mem.set_u32(array + 8, 0);
        }
    } else {
        let capacity = e.mem.u32(array + 0xc);
        if wanted > capacity {
            if capacity == 0 {
                let block = e.vcall(array, 4, &args![wanted]).u32();
                e.mem.set_u32(array + 4, block);
            } else {
                let used = e.mem.u32(array + 8);
                e.call(RESIZE, &args![array, wanted, used]);
            }
            e.mem.set_u32(array + 0xc, wanted);
            e.mem.set_u32(array + 8, wanted);
        } else if wanted >= e.mem.u32(array + 8) {
            e.mem.set_u32(array + 8, wanted);
        } else {
            e.mem.set_u32(array + 8, wanted);
            if wanted <= capacity >> 2 {
                e.call(RESIZE, &args![array, wanted, wanted]);
                e.mem.set_u32(array + 0xc, wanted);
            }
        }
    }
    let size = e.mem.u32(from + 0x48);
    for index in 0..size {
        let values = e.mem.u32(from + 0x44);
        let value = e.mem.u16(values.wrapping_add(index.wrapping_mul(2)));
        let target = e.mem.u32(destination + 0x44);
        e.mem
            .set_u16(target.wrapping_add(index.wrapping_mul(2)), value);
    }
    let byte = e.mem.u8(from);
    e.mem.set_u8(destination, byte);
    for offset in (4..=0x34).step_by(4) {
        copy_quiet(e, from + offset, destination + offset);
    }
    for offset in [0x38, 0x3c] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(destination + offset, word);
    }
}

// Typed from 00c7a8d0
pub fn bhk_ragdoll_controller_enable_ragdoll_anim(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + 0x41) == 0 {
        let object = e.mem.u32(base + 0x4c);
        if object != 0 {
            e.call(0x00cd_b3e0, &args![object]);
        }
    }
    let previous = e.mem.u8(base + 0x222);
    let enabled = e.mem.u8(base + 0x42);
    let now = u8::from(e.mem.u8(base + 0x220) != 0);
    e.mem.set_u8(base + 0x41, enabled);
    e.mem.set_u8(base + 0x43, 0);
    e.mem.set_u8(base + 0x222, now);
    if previous != 0 && now == 0 {
        e.mem.set_u8(base + 0x223, 1);
    }
    let flag = u8::from(e.mem.u8(base + 0x21d) != 0);
    e.mem.set_u8(base + 0x21e, flag);
    if e.mem.u8(base + 0x28e) != 0 || enabled == 0 {
        return;
    }
    let list = e.mem.u32(base + 0x48);
    let array = e.mem.u32(list + 0x14);
    let first = e.mem.u32(array);
    let holder = if first != 0 { e.mem.u32(first + 8) } else { 0 };
    let worlds = e.mem.u32(list + 8);
    let world = e.mem.u32(worlds);
    if world == 0 {
        return;
    }
    let world_object = e.mem.u32(world + 8);
    if world_object == 0 || holder == 0 {
        return;
    }
    let target = e.mem.u32(world_object + 0x350);
    let count = e.mem.i32(list + 0x18);
    for index in 0..count {
        let array = e.mem.u32(list + 0x14);
        let entry = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        if e.mem.u32(entry + 8) != 0 {
            e.call(0x00c6_8d50, &args![target, entry]);
        }
    }
}

// Typed from 00c7be90
pub fn allocates_twelve_bytes_and_clears_the_last_dword(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0xcu32])
        .u32();
    if block != 0 {
        e.mem.set_u32(block + 8, 0);
    }
    block
}

// Typed from 00c7beb0
pub fn releases_the_held_reference_and_deallocates_the_item(e: &mut Engine, _this: u32, item: u32) {
    let held = e.mem.u32(item + 8);
    if held != 0 {
        release_reference(e, held);
        e.mem.set_u32(item + 8, 0);
    }
    if item == 0 {
        return;
    }
    let held = e.mem.u32(item + 8);
    if held != 0 {
        release_reference(e, held);
    }
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, item]);
}
