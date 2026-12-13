use super::layouts::HkpCollisionDispatcher;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const COLLISION_QUALITY_PAIRS: [(u32, u8); 81] = [
    (0, 0),
    (1, 0),
    (9, 3),
    (2, 1),
    (3, 2),
    (4, 4),
    (5, 5),
    (6, 4),
    (8, 6),
    (10, 0),
    (11, 0),
    (19, 3),
    (12, 1),
    (13, 1),
    (14, 3),
    (15, 3),
    (16, 3),
    (18, 3),
    (90, 3),
    (91, 3),
    (99, 3),
    (92, 1),
    (93, 1),
    (94, 3),
    (95, 3),
    (96, 3),
    (98, 3),
    (20, 1),
    (21, 1),
    (29, 1),
    (22, 1),
    (23, 1),
    (24, 1),
    (25, 1),
    (26, 3),
    (28, 1),
    (30, 2),
    (31, 1),
    (39, 1),
    (32, 1),
    (33, 1),
    (34, 1),
    (35, 1),
    (36, 3),
    (38, 1),
    (40, 4),
    (41, 3),
    (49, 3),
    (42, 1),
    (43, 1),
    (44, 1),
    (45, 3),
    (46, 3),
    (48, 3),
    (50, 5),
    (51, 3),
    (59, 3),
    (52, 1),
    (53, 1),
    (54, 3),
    (55, 3),
    (56, 3),
    (58, 3),
    (60, 4),
    (82, 1),
    (83, 1),
    (61, 3),
    (69, 3),
    (62, 3),
    (63, 3),
    (64, 3),
    (65, 3),
    (66, 3),
    (68, 3),
    (80, 6),
    (81, 3),
    (89, 3),
    (84, 3),
    (85, 3),
    (86, 3),
    (88, 3),
];
const COLLISION_QUALITY_TABLE: u32 = 0x1bb0;
const HALF_DOUBLE: u32 = 0x0101_1588;
const KEEP_CONTACT_FLOAT_A: u32 = 0x010c_c78c;
const KEEP_CONTACT_FLOAT_B: u32 = 0x010c_c788;
const LARGE_FLOAT: u32 = 0x0104_da48;
const MEMSET: u32 = 0x00ec_61c0;
const MINUS_HUGE_DOUBLE: u32 = 0x010c_c780;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_TWO_DOUBLE: u32 = 0x0106_d4c8;
fn copy_quality_info(e: &mut Engine, from: u32, to: u32) {
    for word in 0..QUALITY_INFO_SIZE / 4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}
fn fill_forced_time_of_impact_entry(e: &mut Engine, slot: u32, info: u32) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + 0x1c) as f64;
    let one = 1.0f64;
    let (minus_six_tenths, minus_forty_two, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_SIX_TENTHS_DOUBLE),
        e.global(MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_one): (f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem.set_f32(
        slot + 0x18,
        x87_quiet(e.global::<f32>(MINUS_TWO_FIFTHS_FLOAT)),
    );
    let g = crate::native::to_float(minus_six_tenths / (n - one));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem.set_f32(
        slot + 0x28,
        x87_quiet(e.global::<f32>(MINUS_ONE_FIFTH_FLOAT)),
    );
    let h = crate::native::to_float(minus_forty_two / (n - one));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_f32(
        slot + 0x30,
        crate::native::to_float(minus_three_tenths * h as f64),
    );
    let minus_g = crate::native::to_float(minus_one * g as f64);
    e.mem.set_f32(slot + 0x34, minus_g);
    e.mem
        .set_f32(slot + 0x20, crate::native::to_float(five / velocity));
    e.mem
        .set_f32(slot + 0x24, crate::native::to_float(thousandth / velocity));
    e.mem.set_f32(
        slot + 0x38,
        crate::native::to_float(minus_g as f64 / velocity),
    );
    let priority = e.mem.u16(info + 0x26);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
}
fn fill_time_of_impact_entry(
    e: &mut Engine,
    slot: u32,
    info: u32,
    float_at: u32,
    priority_at: u32,
    sets_flag_byte: bool,
) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + float_at) as f64;
    let one = 1.0f64;
    let (minus_half, minus_thirty_five, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_HALF_DOUBLE),
        e.global(MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_two, minus_one): (f64, f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_TWO_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem
        .set_f32(slot + 0x18, x87_quiet(e.global::<f32>(MINUS_HALF_FLOAT)));
    let g = crate::native::to_float(minus_half / (n - one));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem
        .set_f32(slot + 0x28, x87_quiet(e.global::<f32>(MINUS_QUARTER_FLOAT)));
    let h = crate::native::to_float(minus_thirty_five / (n - one));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_f32(
        slot + 0x30,
        crate::native::to_float(h as f64 * minus_three_tenths),
    );
    e.mem
        .set_f32(slot + 0x34, crate::native::to_float(g as f64 * minus_one));
    e.mem
        .set_f32(slot + 0x20, crate::native::to_float(five / velocity));
    e.mem
        .set_f32(slot + 0x24, crate::native::to_float(thousandth / velocity));
    e.mem.set_f32(
        slot + 0x38,
        crate::native::to_float((g as f64 * minus_two) / velocity),
    );
    let priority = e.mem.u16(info + priority_at);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
    if sets_flag_byte {
        e.mem.set_u8(slot + 0x14, 1);
    }
}
fn fill_time_of_impact_entry_third(e: &mut Engine, slot: u32, info: u32) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + 0x18) as f64;
    let one = 1.0f64;
    let (minus_half, minus_thirty_five, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_HALF_DOUBLE),
        e.global(MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_one): (f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem
        .set_f32(slot + 0x18, x87_quiet(e.global::<f32>(MINUS_HALF_FLOAT)));
    let g = crate::native::to_float(minus_half / (n - one));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem
        .set_f32(slot + 0x28, x87_quiet(e.global::<f32>(MINUS_QUARTER_FLOAT)));
    let h = crate::native::to_float(minus_thirty_five / (n - one));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_f32(
        slot + 0x30,
        crate::native::to_float(h as f64 * minus_three_tenths),
    );
    let minus_g = crate::native::to_float(g as f64 * minus_one);
    e.mem.set_f32(slot + 0x34, minus_g);
    e.mem
        .set_f32(slot + 0x20, crate::native::to_float(five / velocity));
    e.mem
        .set_f32(slot + 0x24, crate::native::to_float(thousandth / velocity));
    e.mem.set_f32(
        slot + 0x38,
        crate::native::to_float(minus_g as f64 / velocity),
    );
    let priority = e.mem.u16(info + 0x24);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
}
fn quality_slot(this: Ptr<HkpCollisionDispatcher>, index: u32) -> u32 {
    dispatcher_address(this, COLLISION_QUALITY_INFO + QUALITY_INFO_SIZE * index)
}
const COLLISION_QUALITY_INFO: u32 = 0x1c20;
const FIVE_DOUBLE: u32 = 0x0102_0998;
const FIVE_THOUSANDTHS_DOUBLE: u32 = 0x0102_3b88;
const MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE: u32 = 0x010c_c760;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const MINUS_HALF_FLOAT: u32 = 0x0102_295c;
const MINUS_ONE_FIFTH_FLOAT: u32 = 0x0104_f52c;
const MINUS_QUARTER_FLOAT: u32 = 0x0104_fd68;
const MINUS_SIX_TENTHS_DOUBLE: u32 = 0x010c_c768;
const MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE: u32 = 0x010c_c770;
const MINUS_THREE_TENTHS_DOUBLE: u32 = 0x010c_c778;
const MINUS_TWO_FIFTHS_FLOAT: u32 = 0x0104_fd30;
const QUALITY_INFO_SIZE: u32 = 0x40;
// Typed from 00cfb570
pub fn quality_info_with_continuous_detection(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    info: Ptr,
) {
    let i = info.addr();
    let input = |e: &Engine, offset: u32| e.mem.f32(i + offset);
    let min_delta_time = x87_quiet(input(e, 8));
    e.set(
        this,
        HkpCollisionDispatcher::m_expectedMinPsiDeltaTime,
        min_delta_time,
    );
    let max_linear_velocity = x87_quiet(input(e, 0xc));
    e.set(
        this,
        HkpCollisionDispatcher::m_expectedMaxLinearVelocity,
        max_linear_velocity,
    );

    let tolerance = x87_quiet(input(e, 4));
    let half: f64 = e.global(HALF_DOUBLE);
    // `((gravity * 0.5) * dt) * dt`, stored as a `float`.
    let fall = crate::native::to_float(
        ((input(e, 0) as f64 * half) * input(e, 8) as f64) * input(e, 8) as f64,
    );
    let first = quality_slot(this, 1);
    e.mem.set_u8(first + 0x3e, e.mem.u8(i + 0x2b));
    for offset in [0u32, 4, 0xc] {
        e.mem.set_f32(first + offset, tolerance);
    }
    if e.mem.u8(i + 0x29) != 0 {
        let minus_two: f64 = e.global(MINUS_TWO_DOUBLE);
        e.mem.set_f32(
            first + 0xc,
            crate::native::to_float(minus_two * fall as f64),
        );
    }
    e.mem.set_f32(first + 8, tolerance);
    if e.mem.u8(i + 0x2a) != 0 {
        let minus_one: f64 = e.global(MINUS_ONE_DOUBLE);
        e.mem
            .set_f32(first + 8, crate::native::to_float(minus_one * fall as f64));
    }
    let large = x87_quiet(e.global::<f32>(LARGE_FLOAT));
    e.mem.set_f32(first + 0x34, large);
    e.mem.set_u32(first + 0x10, 0);
    e.mem.set_u8(first + 0x14, 0);
    let priority = e.mem.u16(i + 0x20);
    e.mem.set_u16(first + 0x3c, priority);
    let floor = x87_quiet(e.global::<f32>(KEEP_CONTACT_FLOAT_A));
    e.mem.set_f32(first + 0x18, floor);
    e.mem.set_f32(first + 0x1c, floor);
    let ceiling = x87_quiet(e.global::<f32>(KEEP_CONTACT_FLOAT_B));
    e.mem.set_f32(first + 0x28, ceiling);
    e.mem.set_f32(first + 0x2c, ceiling);
    let huge: f64 = e.global(MINUS_HUGE_DOUBLE);
    e.mem
        .set_f32(first + 0x30, crate::native::to_float(huge.abs()));
    for offset in [0x20u32, 0x24, 0x38] {
        e.mem.set_f32(first + offset, 1.0);
    }

    for index in [7, 2, 3, 4, 5] {
        copy_quality_info(e, first, quality_slot(this, index));
    }
    let seventh = quality_slot(this, 7);
    for offset in [0xcu32, 4, 8] {
        e.mem.set_f32(seventh + offset, tolerance);
    }

    let wants_continuous = e.mem.u8(i + 0x28) != 0;
    if wants_continuous {
        fill_time_of_impact_entry(e, quality_slot(this, 2), i, 0x10, 0x22, true);
        fill_time_of_impact_entry(e, quality_slot(this, 3), i, 0x14, 0x22, false);
        fill_time_of_impact_entry_third(e, quality_slot(this, 4), i);
    }

    let fifth = quality_slot(this, 5);
    e.mem.set_f32(fifth, tolerance);
    if wants_continuous {
        fill_forced_time_of_impact_entry(e, fifth, i);
    }
    let sixth = quality_slot(this, 6);
    copy_quality_info(e, fifth, sixth);
    e.mem.set_f32(sixth + 0xc, tolerance);
    e.mem.set_f32(sixth + 8, tolerance);

    let table = dispatcher_address(this, COLLISION_QUALITY_TABLE);
    e.call(MEMSET, &args![table, 1u32, 100u32]);
    for (offset, quality) in COLLISION_QUALITY_PAIRS {
        e.mem.set_u8(table + offset, quality);
    }
}

// Typed from 00cfc550
pub fn hkp_collision_dispatcher_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    flags: u32,
) -> Ptr<HkpCollisionDispatcher> {
    typed_call!(FAMILY,0x00cf_c140, crate::havok::service_ops::hkpcollisiondispatcher::destructor_releases_factories_and_the_array(e, this.cast()));
    if flags & 1 != 0 {
        let size = e.get(this, HkpCollisionDispatcher::m_memSizeAndFlags) as u32;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
