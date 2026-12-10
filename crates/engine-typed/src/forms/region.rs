use super::FAMILY;
use crate::{crt, draw_f};
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine, Ptr};

const SECOND_WORD: u32 = 4;
const POINT_VALUE: u32 = 8;
const SET_X: u32 = 0x0052_ce20;
const POINT_X: u32 = 0x006a_7f50;
const POINT_Y: u32 = 0x006b_9130;
const TOLERANCE: u32 = 0x0101_7d00;
const NEAR_EQUAL: u32 = 0x0040_eb10;
const OVERRIDE: u32 = 4;
const IGNORE: u32 = 5;
const PRIORITY: u32 = 6;
const DEFAULT_PRIORITY: u8 = 50;
const MAX_PRIORITY: u8 = 100;
const DATA_VTABLE: u32 = 0x0102_3ac4;
const GRASS_VTABLE: u32 = 0x0102_3b24;
const IMPOSTER_VTABLE: u32 = 0x0102_3bc8;
const WEATHER_VTABLE: u32 = 0x0102_3e18;
const MANAGER_VTABLE: u32 = 0x0102_3ce4;
const GRASS_LIST_VTABLE: u32 = 0x0102_4094;
const LAST_LOADED_REGION: u32 = 4;
const DATA_TYPE_SLOT: u32 = 0x10;
const ITEM_TEST_SLOT: u32 = 0x20;
const DATA_LIST: u32 = 8;
const LIST_HEAD: u32 = 4;
const OWNS_ITEMS: u32 = 0xc;
const LIST_VALUE: u32 = 0x10;
const GRASS_LIST_SIZE: u32 = 0x14;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const WEATHER_LIST_CONSTRUCT: u32 = 0x0058_22c0;
const SET_OVERRIDE: u32 = 0x004f_15a0;

// Typed from 004f1400
pub fn construct_data(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
    e.mem.set_u8(this.addr().wrapping_add(OVERRIDE), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(PRIORITY), DEFAULT_PRIORITY);
    e.mem.set_u8(this.addr().wrapping_add(IGNORE), 0);
    this
}

// Typed from 004f1460
pub fn copy_construct_data(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
    for offset in [OVERRIDE, PRIORITY, IGNORE] {
        let byte = e.mem.u8(source.addr().wrapping_add(offset));
        e.mem.set_u8(this.addr().wrapping_add(offset), byte);
    }
    this
}

// Typed from 004f14a0
pub fn destruct_data(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), DATA_VTABLE);
}

// Typed from 004f1430
pub fn delete_data(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x004f_14a0, destruct_data(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 004f15c0
pub fn set_priority(e: &mut Engine, this: Ptr, value: u8) -> bool {
    if value > MAX_PRIORITY {
        return false;
    }
    e.mem.set_u8(this.addr().wrapping_add(PRIORITY), value);
    true
}

// Typed from 004f1560
/// The header's +5 byte feeds the priority setter, as in the executable.
pub fn load_data(e: &mut Engine, this: Ptr, source: Ptr) -> bool {
    if source.is_null() {
        return false;
    }
    let over = e.mem.u8(source.addr().wrapping_add(OVERRIDE));
    e.call(SET_OVERRIDE, &args![this, u32::from(over)]);
    let priority = e.mem.u8(source.addr().wrapping_add(IGNORE));
    typed_call!(FAMILY, 0x004f_15c0, set_priority(e, this, priority));
    true
}

// Typed from 004f5db0
pub fn construct_grass_list(e: &mut Engine, this: Ptr, owns_items: u8) -> Ptr {
    e.call(LIST_CONSTRUCT, &args![this.addr().wrapping_add(LIST_HEAD)]);
    e.mem.set_u32(this.addr(), GRASS_LIST_VTABLE);
    e.mem
        .set_u8(this.addr().wrapping_add(OWNS_ITEMS), owns_items);
    e.mem.set_u32(this.addr().wrapping_add(LIST_VALUE), 0);
    this
}

// Typed from 004f15f0
pub fn construct_grass_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), GRASS_VTABLE);
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, GRASS_LIST_SIZE)
    );
    let block = block.addr();
    let list = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x004f_5db0,
            construct_grass_list(e, Ptr::new(block), 1)
        )
        .addr()
    };
    e.mem.set_u32(this.addr().wrapping_add(DATA_LIST), list);
    this
}

// Typed from 004f1ed0
pub fn construct_imposter_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), IMPOSTER_VTABLE);
    e.call(LIST_CONSTRUCT, &args![this.addr().wrapping_add(DATA_LIST)]);
    this
}

// Typed from 004f5040
pub fn construct_weather_data(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x004f_1400, construct_data(e, this));
    e.mem.set_u32(this.addr(), WEATHER_VTABLE);
    e.call(
        WEATHER_LIST_CONSTRUCT,
        &args![this.addr().wrapping_add(DATA_LIST)],
    );
    this
}

// Typed from 004f3660
pub fn construct_manager(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), MANAGER_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(LAST_LOADED_REGION), 0);
    this
}

// Typed from 004f3610
/// The executable rechecks the same node; the item may change during its virtual call.
pub fn test_node(e: &mut Engine, node: u32) -> bool {
    loop {
        if node == 0 {
            return true;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            return true;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        if !e.vcall(item, ITEM_TEST_SLOT, &args![]).bool() {
            return false;
        }
    }
}

fn data_of_type(e: &mut Engine, data: Ptr, kind: u32) -> u32 {
    if !data.is_null() && e.vcall(data.addr(), DATA_TYPE_SLOT, &args![]).u32() == kind {
        data.addr()
    } else {
        0
    }
}

// Typed from 004f38b0
pub fn as_objects(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 2)
}

// Typed from 004f38e0
pub fn as_weather(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 3)
}

// Typed from 004f3910
pub fn as_map(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 4)
}

// Typed from 004f3940
pub fn as_landscape(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 5)
}

// Typed from 004f3970
pub fn as_grass(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 6)
}

// Typed from 004f39a0
pub fn as_sound(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 7)
}

// Typed from 004f39d0
pub fn as_imposter(e: &mut Engine, _this: Ptr, data: Ptr) -> u32 {
    data_of_type(e, data, 8)
}

// Typed from 004f5d90
/// Shared setter for a region point's y and the weight form component's weight.
pub fn set_second_float(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(SECOND_WORD),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 004f6fc0
pub fn construct_point(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.call(SET_X, &args![this, 0u32]);
    typed_call!(FAMILY, 0x004f_5d90, set_second_float(e, this, 0.0));
    this
}

// Typed from 004f7000
pub fn copy_construct_point(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let x = e.mem.u32(source.addr());
    let y = e.mem.u32(source.addr().wrapping_add(SECOND_WORD));
    e.mem.set_u32(this.addr(), x);
    e.mem.set_u32(this.addr().wrapping_add(SECOND_WORD), y);
    this
}

// Typed from 004f7030
/// Unlike the raw copy constructor, this goes through the float setters.
pub fn construct_point_from_floats(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    let x = x87_quiet_bits(e.mem.u32(source.addr()));
    e.call(SET_X, &args![this, x]);
    let y = x87_quiet_bits(e.mem.u32(source.addr().wrapping_add(SECOND_WORD)));
    typed_call!(
        FAMILY,
        0x004f_5d90,
        set_second_float(e, this, f32::from_bits(y))
    );
    this
}

// Typed from 004f7070
pub fn construct_point_at(e: &mut Engine, this: Ptr, x: f32, y: f32) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, this));
    e.call(SET_X, &args![this, x87_quiet_bits(x.to_bits())]);
    let y = f32::from_bits(x87_quiet_bits(y.to_bits()));
    typed_call!(FAMILY, 0x004f_5d90, set_second_float(e, this, y));
    this
}

// Typed from 004f70b0
pub fn points_match(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    for getter in [POINT_X, POINT_Y] {
        let tolerance = x87_quiet_bits(e.global::<u32>(TOLERANCE));
        let theirs = x87_store32(e.call(getter, &args![other]).f64());
        let mine = x87_store32(e.call(getter, &args![this]).f64());
        if !e.call(NEAR_EQUAL, &args![mine, theirs, tolerance]).bool() {
            return false;
        }
    }
    true
}

// Typed from 004f7620
pub fn point_and_value_match(e: &mut Engine, this: Ptr, other: Ptr, value: f32) -> bool {
    if other.is_null() {
        return false;
    }
    let tolerance = x87_quiet_bits(e.global::<u32>(TOLERANCE));
    let own = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(POINT_VALUE)));
    let value = x87_quiet_bits(value.to_bits());
    e.call(NEAR_EQUAL, &args![value, own, tolerance]).bool()
        && typed_call!(FAMILY, 0x004f_70b0, points_match(e, other, this))
}
