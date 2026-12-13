use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BOX_BASE: u32 = 0x010c_4990;
const BOX_W: u32 = 0x0101_1d78;
const MARGIN: u32 = 0x0101_41cc;
fn load(e: &Engine, at: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn report_winding_assert(e: &mut Engine, frame: u32, skip_key: u32, key: u32) {
    let stream = frame + 0x20;
    let buffer = frame + 0x2b0;
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(stream),
            buffer,
            0x200u32
        )
    );
    let s = typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(WINDING_TEXT_1)
        )
    )
    .addr();
    let s = typed_call!(
        FAMILY,
        0x00cc_02d0,
        crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov4(e, Ptr::new(s), skip_key)
    )
    .addr();
    let s = typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(s),
            Ptr::new(WINDING_TEXT_2)
        )
    )
    .addr();
    let s = typed_call!(
        FAMILY,
        0x00cc_02d0,
        crate::havok::streaming_ops::hkostream::hk_ostream_shl_ov4(e, Ptr::new(s), key)
    )
    .addr();
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(s),
            Ptr::new(WINDING_TEXT_3)
        )
    );
    let handler = e.mem.u32(ERROR_HANDLER);
    e.vcall(
        handler,
        0xc,
        &args![
            1u32,
            WINDING_ASSERT_ID,
            buffer,
            WINDING_ASSERT_FILE,
            WINDING_ASSERT_LINE
        ],
    );
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(stream)
        )
    );
}
fn store(e: &mut Engine, at: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            at.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *value,
        );
    }
}
const ERROR_HANDLER: u32 = 0x0126_8360;
type Lanes = [f32; 4];
const WINDING_ASSERT_FILE: u32 = 0x010d_7f50;
const WINDING_ASSERT_ID: u32 = 0xabba_751e;
const WINDING_ASSERT_LINE: u32 = 0x2c9;
const WINDING_TEXT_1: u32 = 0x010d_7fc8;
const WINDING_TEXT_2: u32 = 0x010d_8004;
const WINDING_TEXT_3: u32 = 0x010d_8014;
// Typed from 00dde4c0
pub fn check_winding(
    e: &mut Engine,
    object: Ptr,
    triangle: u32,
    skip_key: u32,
    index: i32,
    report_winding: u32,
    flags: Ptr,
) -> bool {
    // The exe's frame, addressed as the exe does from `ESP`: the vertex indices at `+0x18`,
    // the box at `+0x20`/`+0x30` (the text stream reuses `+0x20`), 16-byte vectors at
    // `+0x40`, the key array at `+0xa0` (its 128 inline entries at `+0xac`) and the shape
    // buffer / message buffer at `+0x2b0`.
    e.with_stack(0x4c0, |e, frame| {
        let f = frame.addr();
        let margin = crate::havok::quiet(e.global::<f32>(MARGIN));
        let base_low = e.global::<f32>(BOX_BASE);
        let w_bias = e.global::<f32>(BOX_W);
        let vertices = triangle.wrapping_add(0x20);
        let corner = ((index % 3) << 4) as u32;
        let vertex = load(e, vertices.wrapping_add(corner));
        let low = base_low - margin;
        store(
            e,
            f + 0x20,
            [
                vertex[0] + low,
                vertex[1] + low,
                vertex[2] + low,
                vertex[3] + w_bias,
            ],
        );
        store(
            e,
            f + 0x30,
            [
                vertex[0] + margin,
                vertex[1] + margin,
                vertex[2] + margin,
                vertex[3] + w_bias,
            ],
        );
        e.mem.set_u32(f + 0xa0, f + 0xac);
        e.mem.set_u32(f + 0xa4, 0);
        e.mem.set_u32(f + 0xa8, 0x8000_0080);
        e.vcall(object.addr(), 0x30, &args![f + 0x20, f + 0xa0]);
        let mut consistent = true;
        let mut position = e.mem.i32(f + 0xa4).wrapping_sub(1);
        while position >= 0 {
            let keys = e.mem.u32(f + 0xa0);
            let key = e
                .mem
                .u32(keys.wrapping_add((position as u32).wrapping_mul(4)));
            if key != skip_key {
                let container = e.vcall(object.addr(), 0x10, &args![]).u32();
                let shape = e.vcall(container, 0x14, &args![key, f + 0x2b0]).u32();
                if e.mem.u32(shape.wrapping_add(0xc)) == 3 {
                    let found = typed_call!(FAMILY,0x00dd_d6f0, crate::havok::group_ops::support_99_the_normal_of_a_triangle_has_unit_length::matching_corners_are_noted_and_new_ones_appended(e, vertices, shape.wrapping_add(0x20), index, f + 0x40, f + 0x18));
                    if found == 4 {
                        if report_winding != 0 {
                            let first = e.mem.i32(f + 0x18);
                            let second = e.mem.i32(f + 0x1c);
                            if first != second.wrapping_add(1) % 3 {
                                if consistent {
                                    report_winding_assert(e, f, skip_key, key);
                                }
                                consistent = false;
                            }
                        }
                        let value = typed_call!(FAMILY,0x00dd_dc40, crate::havok::vector_ops::support_99_the_angle_routine_gets_the_points_and_two_adjacent_float_slots::the_angle_routine_gets_the_points_and_two_adjacent_float_slots(e, f + 0x40));
                        let word = u32::from(e.mem.u16(flags.addr()));
                        let word = typed_call!(FAMILY,0x00dd_cdd0, crate::havok::scalar::set_packed_field(e, word, index as u32, value));let word=u16::from_le_bytes(word.to_le_bytes()[..2].try_into().unwrap());
                        e.mem.set_u16(flags.addr(), word);
                    }
                }
            }
            position = position.wrapping_sub(1);
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router.wrapping_add(0x10));
        let capacity = e.mem.u32(f + 0xa8);
        e.mem.set_u32(f + 0xa4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(f + 0xa0);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        !consistent
    })
}
