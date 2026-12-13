use super::layouts::HkpMoppRayBundleVirtualMachine;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
#[derive(Clone, Copy)]
struct Ctx {
    state: u32,
    chunk: u32,
}
const INIT_FLAG: u32 = 0x0126_9cbe;
struct Walk {
    s: u32,

    machine: u32,

    block: u32,
}
fn run(e: &mut Engine, w: &Walk, mut ctx: Ctx, mut pc: u32) {
    let s = w.s;
    e.mem.set_u32(s + 0x24, w.machine);
    loop {
        let edi = pc;
        let byte = |e: &Engine, n: u32| u32::from(e.mem.u8(edi.wrapping_add(n)));
        let (b0, b1, b2, b3) = (byte(e, 0), byte(e, 1), byte(e, 2), byte(e, 3));
        let b4 = byte(e, 4);
        e.mem.set_u32(s + 0x18, b2);
        let v30: Lanes = [
            int_float_bits(b0),
            int_float_bits(b1),
            int_float_bits(b2),
            int_float_bits(b3),
        ];
        st(e, s + 0x30, v30);
        e.mem.set_u32(s + 0x14, v30[3]);
        e.mem.set_u32(s + 0x20, 0x3e7);
        let word16 = (b1 << 8).wrapping_add(b2);
        let word24 = (word16 << 8).wrapping_add(b3);
        let word32 = (word24 << 8).wrapping_add(b4);
        let next: Option<u32> = match b0 {
            0 => None,
            1..=4 => {
                ctx.state = scale_command(e, w, ctx.state, b0, v30);
                Some(edi.wrapping_add(4))
            }
            5 => Some(edi.wrapping_add(b1).wrapping_add(2)),
            6 => Some(edi.wrapping_add(word16).wrapping_add(3)),
            7 => Some(edi.wrapping_add(word24).wrapping_add(4)),
            9 => {
                ctx.state = own_state(e, s, ctx.state);
                add_word(e, s + 0xa0, b1);
                Some(edi.wrapping_add(2))
            }
            10 => {
                ctx.state = own_state(e, s, ctx.state);
                add_word(e, s + 0xa0, word16);
                Some(edi.wrapping_add(3))
            }
            11 => {
                ctx.state = own_state(e, s, ctx.state);
                e.mem.set_u32(s + 0xa0, word32);
                Some(edi.wrapping_add(5))
            }
            12 => {
                ctx.chunk = word16;
                let info = e.mem.u32(w.machine + 0x10);
                let data = e.mem.u32(info + 0x20);
                Some((ctx.chunk << 9).wrapping_add(data))
            }
            13 => Some(edi.wrapping_add(5)),
            16..=18 => {
                let axis = b0 - 0x10;
                e.mem.set_u32(s + 0x20, axis);
                let x0 = ld(e, w.block + (axis << 4));
                let x1 = ld(e, w.block + ((axis + 3) << 4));
                cut_tail(e, w, ctx, edi, x0, x1, v30)
            }
            19..=28 => {
                let (planes, x0, x1) = diagonal_cut(e, w.block, b0, v30);
                cut_tail(e, w, ctx, edi, x0, x1, planes)
            }
            32..=34 => {
                let axis = b0 - 0x20;
                e.mem.set_u32(s + 0x20, axis);
                let x0 = ld(e, w.block + (axis << 4));
                let x1 = ld(e, w.block + ((axis + 3) << 4));
                let low = shufps(v30, 0x55);
                let high = addps(low, ld(e, ONES));
                let planes = [x0, x1, high, low];
                slab(e, w, ctx, edi.wrapping_add(3), planes, (0, b2))
            }
            35..=37 => {
                let axis = b0 - 0x23;
                e.mem.set_u32(s + 0x20, axis);
                let x1 = ld(e, w.block + ((axis + 3) << 4));
                let first = b4.wrapping_add(b3 << 8);
                let second = (byte(e, 5) << 8).wrapping_add(byte(e, 6));
                let x0 = ld(e, w.block + (axis << 4));
                let planes = [x0, x1, shufps(v30, 0x55), shufps(v30, 0xaa)];
                slab(e, w, ctx, edi.wrapping_add(7), planes, (first, second))
            }
            38..=40 => {
                let axis = b0 - 0x26;
                let lo = shufps(v30, 0x55);
                let hi = shufps(v30, 0xaa);
                double_cut(e, w, edi.wrapping_add(3), axis, lo, hi)
            }
            41..=43 => {
                let axis = b0 - 0x29;
                let (lo, hi) = wide_planes(e, w, ctx.state, edi, axis);
                double_cut(e, w, edi.wrapping_add(7), axis, lo, hi)
            }
            48..=79 => {
                terminal(e, w, ctx, b0 - 0x30);
                None
            }
            80 => {
                terminal(e, w, ctx, b1);
                None
            }
            81 => {
                terminal(e, w, ctx, word16);
                None
            }
            82 => {
                terminal(e, w, ctx, word24);
                None
            }
            83 => {
                terminal(e, w, ctx, word32);
                None
            }
            96..=107 => {
                let (value, length, base) = match b0 {
                    96..=99 => (b1, 2, 0xdc),
                    100..=103 => (word16, 3, 0xec),
                    _ => (word32, 5, 0xfc),
                };

                e.mem
                    .set_u32(s.wrapping_add(4 * b0).wrapping_sub(base), value);

                let kept = e.mem.u32(s + 0xa4);
                ctx.state = own_state(e, s, ctx.state);
                e.mem.set_u32(s + 0xa4, kept);
                Some(edi.wrapping_add(length))
            }
            _ => {
                bad_command(e, s);
                Some(edi)
            }
        };
        match next {
            Some(p) => pc = p,
            None => return,
        }
    }
}
type Lanes = [u32; 4];
const ONES: u32 = 0x010c_7170;
fn add_word(e: &mut Engine, address: u32, value: u32) {
    let sum = e.mem.u32(address).wrapping_add(value);
    e.mem.set_u32(address, sum);
}
fn addps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x + y)
}
fn bad_command(e: &mut Engine, s: u32) {
    typed_call!(
        FAMILY,
        0x00cb_1600,
        crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
            e,
            Ptr::new(s + 0xb4),
            s + 0x450,
            0x200u32
        )
    );
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(s + 0xb4),
            Ptr::new(BAD_COMMAND_TEXT)
        )
    );
    let reporter = e.mem.u32(ERROR_OBJECT);
    let asked = e
        .vcall(
            reporter,
            0xc,
            &args![
                3u32,
                BAD_COMMAND_ID,
                s + 0x450,
                SOURCE_FILE_TEXT,
                BAD_COMMAND_LINE
            ],
        )
        .eax;
    if asked != 0 {
        panic!("INT3 in queryRayOnTree: unknown MOPP command (00dd4580)");
    }
    typed_call!(
        FAMILY,
        0x00cc_00e0,
        crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
            e,
            Ptr::new(s + 0xb4)
        )
    );
}
fn cut_tail(
    e: &mut Engine,
    w: &Walk,
    ctx: Ctx,
    edi: u32,
    x0: Lanes,
    x1: Lanes,
    planes: Lanes,
) -> Option<u32> {
    let skip = u32::from(e.mem.u8(edi.wrapping_add(3)));
    let high = shufps(planes, 0x55);
    let low = shufps(planes, 0xaa);
    slab(
        e,
        w,
        ctx,
        edi.wrapping_add(4),
        [x0, x1, high, low],
        (0, skip),
    )
}
fn diagonal_cut(e: &mut Engine, b: u32, op: u32, v30: Lanes) -> (Lanes, Lanes, Lanes) {
    let c255 = splat(x87_quiet_bits(e.mem.u32(FLOAT_255)));
    let c510 = splat(x87_quiet_bits(e.mem.u32(FLOAT_510)));
    let zero = splat(0);
    let v: [Lanes; 6] = std::array::from_fn(|i| {
        ld(
            e,
            b + 0x10 * u32::try_from(i).expect("index fits in a game word"),
        )
    });
    let double = addps(v30, v30);
    let triple = addps(double, v30);
    match op {
        19 => (subps(double, zero), addps(v[2], v[1]), addps(v[5], v[4])),
        20 => (subps(double, c255), subps(v[1], v[2]), subps(v[4], v[5])),
        21 => (subps(double, zero), addps(v[2], v[0]), addps(v[5], v[3])),
        22 => (subps(double, c255), subps(v[0], v[2]), subps(v[3], v[5])),
        23 => (subps(double, zero), addps(v[1], v[0]), addps(v[4], v[3])),
        24 => (subps(double, c255), subps(v[0], v[1]), subps(v[3], v[4])),
        25 => (
            subps(triple, zero),
            addps(addps(v[1], v[0]), v[2]),
            addps(addps(v[4], v[3]), v[5]),
        ),
        26 => (
            subps(triple, c255),
            subps(addps(v[1], v[0]), v[2]),
            subps(addps(v[4], v[3]), v[5]),
        ),
        27 => (
            subps(triple, c255),
            addps(subps(v[0], v[1]), v[2]),
            addps(subps(v[3], v[4]), v[5]),
        ),
        _ => (
            subps(triple, c510),
            subps(subps(v[0], v[1]), v[2]),
            subps(subps(v[3], v[4]), v[5]),
        ),
    }
}
fn double_cut(
    e: &mut Engine,
    w: &Walk,
    pc: u32,
    axis: u32,
    low: Lanes,
    high: Lanes,
) -> Option<u32> {
    let (s, b) = (w.s, w.block);
    let all = ld(e, ALL_BITS);
    let from = ld(e, b + (axis << 4));
    let to = ld(e, b + ((axis + 3) << 4));
    let descending = cmpleps(to, from);
    st(e, s + 0xc0, descending);
    let ascending = cmpltps(from, to);
    let outside_a = orps(cmpltps(high, to), cmpltps(from, low));
    let outside_b = andps(orps(cmpltps(to, low), cmpltps(high, from)), ascending);
    let miss = orps(andnps(ascending, outside_a), outside_b);
    st(e, s + 0x40, low);
    let mask = andps(andnps(miss, all), ld(e, b + 0x60));
    st(e, s + 0x3c0, ascending);
    st(e, b + 0x60, mask);
    if movmskps(mask) == 0 {
        return None;
    }

    for k in 0..12 {
        let word = e.mem.u32(b + 4 * k);
        e.mem.set_u32(s + 0x300 + 4 * k, word);
        let word = e.mem.u32(b + 0x30 + 4 * k);
        e.mem.set_u32(s + 0x290 + 4 * k, word);
    }
    let zero = [0u32; 4];

    let to_rel = subps(to, high);
    st(e, s + 0x360, to_rel);
    let from_rel = subps(from, high);
    let crossing = cmpltps(mulps(to_rel, from_rel), zero);
    st(e, s + 0x3a0, from_rel);
    st(e, s + 0xd0, zero);
    typed_call!(FAMILY,0x00dd_2fd0, crate::havok::vector_ops::hkpmoppraybundlevirtualmachine::reciprocal_pair_gives_the_fractions(e, s + 0x360, s + 0x1f0, s + 0x3a0, s + 0x1d0));
    let result = ld(e, s + 0x1d0);
    let out = ld(e, s + 0x1f0);
    let from_mask = andps(crossing, ld(e, s + 0xc0));
    let to_mask = andps(crossing, ascending);
    clip_block(e, w, result, out, from_mask, to_mask);

    let low_now = ld(e, s + 0x40);
    let to_rel = subps(to, low_now);
    st(e, s + 0x380, to_rel);
    let from_rel = subps(from, low_now);
    st(e, s + 0x3d0, from_rel);
    let crossing = cmpltps(mulps(to_rel, from_rel), ld(e, s + 0xd0));
    typed_call!(FAMILY,0x00dd_2fd0, crate::havok::vector_ops::hkpmoppraybundlevirtualmachine::reciprocal_pair_gives_the_fractions(e, s + 0x380, s + 0x1b0, s + 0x3d0, s + 0x340));
    let result = ld(e, s + 0x340);
    let out = ld(e, s + 0x1b0);
    let from_mask = andps(crossing, ld(e, s + 0x3c0));
    let to_mask = andps(crossing, ld(e, s + 0xc0));
    clip_block(e, w, result, out, from_mask, to_mask);
    Some(pc)
}
fn int_float_bits(value: u32) -> u32 {
    (value as i32 as f32).to_bits()
}
fn ld(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .u32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn own_state(e: &mut Engine, s: u32, state: u32) -> u32 {
    let copy = s + 0x70;
    if state != copy {
        typed_call!(
            FAMILY,
            0x00dd_4a50,
            crate::havok::sdk::hkpmoppraybundlevirtualmachine::copies_of_the_state_and_the_block(
                e, copy, state
            )
        );
    }
    copy
}
fn scale_command(e: &mut Engine, w: &Walk, state: u32, op: u32, v30: Lanes) -> u32 {
    let (s, b) = (w.s, w.block);
    for (slot, constant) in [
        (0x220, FLOAT_2),
        (0x230, FLOAT_4),
        (0x240, FLOAT_8),
        (0x250, FLOAT_16),
    ] {
        let bits = x87_quiet_bits(e.mem.u32(constant));
        st(e, s + slot, splat(bits));
    }
    let zero = [e.mem.u32(ZERO_FLOAT), 0, 0, 0];
    let first = [v30[1], 0, 0, 0];
    let second = [v30[2], 0, 0, 0];
    let third = [v30[3], 0, 0, 0];
    let offsets = unpcklps(unpcklps(first, third), unpcklps(second, zero));
    let (ox, oy, oz) = (
        shufps(offsets, 0x00),
        shufps(offsets, 0x55),
        shufps(offsets, 0xaa),
    );
    let scale = ld(e, s + 0x210 + (op << 4));
    for (index, offset) in [(0u32, ox), (1, oy), (2, oz), (3, ox), (4, oy), (5, oz)] {
        let v = ld(e, b + 0x10 * index);
        st(e, b + 0x10 * index, mulps(scale, subps(v, offset)));
    }
    let moved = mulps(addps(ld(e, state), offsets), scale);
    st(e, s + 0x70, moved);
    let exponent = e.mem.u32(state + 0x10).wrapping_add(op);
    e.mem.set_u32(s + 0x80, exponent);
    let scaled = mulps(ld(e, state + 0x20), scale);
    st(e, s + 0x90, scaled);
    let word = e.mem.u32(state + 0x34);
    e.mem.set_u32(s + 0xa4, word);
    let word = e.mem.u32(state + 0x30);
    e.mem.set_u32(s + 0xa0, word);
    s + 0x70
}
fn shufps(v: Lanes, imm: u32) -> Lanes {
    std::array::from_fn(|i| v[((imm >> (2 * i)) & 3) as usize])
}
fn slab(
    e: &mut Engine,
    w: &Walk,
    ctx: Ctx,
    pc: u32,
    planes: [Lanes; 4],
    skips: (u32, u32),
) -> Option<u32> {
    let (s, b) = (w.s, w.block);
    let [x0, x1, high, low] = planes;
    let (first, second) = skips;
    e.mem.set_u32(s + 0x28, first);
    e.mem.set_u32(s + 0x18, second);
    st(e, s + 0x60, high);
    st(e, s + 0x40, low);
    let all = ld(e, ALL_BITS);
    let mask = ld(e, b + 0x60);
    let below = andps(andps(cmpltps(x1, low), cmpltps(x0, low)), mask);
    let inactive = andnps(mask, all);
    st(e, s + 0xd0, inactive);
    if movmskps(orps(inactive, below)) == 0xf {
        return Some(pc.wrapping_add(first));
    }
    let above = andps(andps(cmpltps(high, x1), cmpltps(high, x0)), mask);
    st(e, s + 0x2f0, below);
    st(e, s + 0x2d0, above);
    if movmskps(orps(inactive, above)) == 0xf {
        return Some(pc.wrapping_add(second));
    }

    let from = [ld(e, b), ld(e, b + 0x10), ld(e, b + 0x20)];
    let to = [ld(e, b + 0x30), ld(e, b + 0x40), ld(e, b + 0x50)];
    let start_low = subps(x0, low);
    let end_low = subps(x1, low);
    st(e, s + 0x390, start_low);
    st(e, s + 0x2c0, end_low);
    let start_high = subps(x0, high);
    let end_high = subps(x1, high);
    st(e, s + 0x280, andps(andnps(above, all), mask));
    st(e, s + 0x440, andps(andnps(below, all), mask));
    let zero = [0u32; 4];
    st(e, s + 0xd0, zero);
    let sign = ld(e, SIGN_BITS);

    let crosses_high = cmpltps(mulps(end_high, start_high), zero);
    let r = refined_reciprocal(subps(start_high, end_high));
    let w1 = xorps(mulps(r, end_high), sign);
    let w2 = mulps(r, start_high);
    let rises = cmpltps(start_high, end_high);
    let rising_cross = andps(rises, crosses_high);
    let falling_cross = andps(andnps(rises, all), crosses_high);
    for axis in 0..3 {
        let position = addps(mulps(from[axis], w1), mulps(to[axis], w2));
        let bundle = s + 0x220 + 0x10 * u32::try_from(axis).expect("index fits in a game word");
        st(e, bundle, select(falling_cross, position, from[axis]));
        st(e, bundle + 0x30, select(rising_cross, position, to[axis]));
    }
    st(e, s + 0x330, start_high);
    st(e, s + 0x370, start_high);
    st(e, s + 0x3b0, end_high);
    st(e, s + 0x350, end_high);

    let falls = cmpltps(end_high, start_high);
    let crosses_low = cmpltps(mulps(end_low, start_low), zero);
    let r2 = refined_reciprocal(subps(start_low, end_low));
    let u1 = xorps(mulps(r2, end_low), sign);
    let u2 = mulps(r2, start_low);
    let from_mask = andps(andnps(falls, all), crosses_low);
    let to_mask = andps(falls, crosses_low);
    for axis in 0..3 {
        let position = addps(mulps(from[axis], u1), mulps(to[axis], u2));
        let bundle = s + 0x3e0 + 0x10 * u32::try_from(axis).expect("index fits in a game word");
        st(e, bundle, select(from_mask, position, from[axis]));
        st(e, bundle + 0x30, select(to_mask, position, to[axis]));
    }
    let ascending = typed_call!(FAMILY,0x00dd_3120, crate::havok::query_ops::hkpmoppraybundlevirtualmachine::ascending_count_needs_half_of_the_active_rays(e, s + 0x370, b + 0x60, s + 0x350))
        ;
    let (bundle_one, bundle_two) = (s + 0x220, s + 0x3e0);
    let (head, head_skip, tail, tail_skip) = if ascending != 0 {
        (bundle_one, first, bundle_two, second)
    } else {
        (bundle_two, second, bundle_one, first)
    };
    e.mem.set_u32(s + 0x14, tail_skip);
    let this = w.machine;
    typed_call!(
        FAMILY,
        0x00dd_3210,
        crate::havok::bundle_walk_ops::hkpmoppraybundlevirtualmachine::query_ray_on_tree(
            e,
            Ptr::new(this),
            ctx.state,
            pc.wrapping_add(head_skip),
            head,
            ctx.chunk
        )
    );

    let hit = ld(e, this + 0xb0);
    let ones = ld(e, ONES);
    let remaining = subps(ones, hit);
    let info = e.mem.u32(this + 0x10);
    let origin = ld(e, info + 0x10);
    let offset = ld(e, ctx.state);
    let scale = ld(e, ctx.state + 0x20);
    let before_one = cmpltps(hit, ones);
    for axis in 0..3u32 {
        let lane = |v: Lanes| splat(v[axis as usize]);
        let start = ld(e, this + 0x70 + 0x10 * axis);
        let end = ld(e, this + 0x40 + 0x10 * axis);
        let blended = addps(mulps(start, remaining), mulps(end, hit));
        let moved = subps(
            mulps(subps(blended, lane(origin)), lane(scale)),
            lane(offset),
        );
        let slot = tail + 0x30 + 0x10 * axis;
        let old = ld(e, slot);
        st(e, slot, select(before_one, moved, old));
    }
    let axis = e.mem.u32(s + 0x20);
    if (axis as i32) < 3 {
        let ascending_high = cmpltps(ld(e, s + 0x330), ld(e, s + 0x3b0));
        let end_new = ld(e, tail + (axis.wrapping_add(3) << 4));
        let above_high = cmpltps(ld(e, s + 0x60), end_new);
        let below_low = andps(cmpltps(end_new, ld(e, s + 0x40)), ascending_high);
        let beyond = orps(andps(andnps(ascending_high, all), above_high), below_low);
        let not_above = andnps(ld(e, s + 0x2d0), all);
        let not_below = andnps(ld(e, s + 0x2f0), all);
        let drop = andps(andps(beyond, andps(not_above, not_below)), before_one);
        let old = ld(e, tail + 0x60);
        st(e, tail + 0x60, andps(andnps(drop, all), old));
    }
    if movmskps(ld(e, tail + 0x60)) == 0 {
        return None;
    }
    let next = pc.wrapping_add(tail_skip);
    typed_call!(
        FAMILY,
        0x00dd_4a90,
        crate::havok::state_ops::hkpmoppraybundlevirtualmachine::copies_of_the_state_and_the_block(
            e, b, tail
        )
    );
    Some(next)
}
fn st(e: &mut Engine, address: u32, v: Lanes) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
fn terminal(e: &mut Engine, w: &Walk, ctx: Ctx, value: u32) {
    let (s, b, this) = (w.s, w.block, w.machine);
    let chunk_bits = e.mem.u32(this + 0xd0) & (ctx.chunk << 8);
    let key = chunk_bits | e.mem.u32(ctx.state + 0x30).wrapping_add(value);
    let container = e.mem.u32(this + 0xcc);
    let shape = e.vcall(container, 0x14, &args![key, s + 0x450]).eax;
    let rays = e.mem.u32(this + 0x30);
    let filter = e.mem.u32(rays + 0x64);
    if filter != 0 {
        e.mem.set_u32(s + 0x2b0, 0);
        e.mem.set_u32(s + 0x2b4, 0);
        let word = e.mem.u32(rays + 0x60);
        e.mem.set_u32(s + 0x2b0, word);
        let verdict = e
            .vcall(
                filter,
                0,
                &args![s + 0x5f, s + 0x290, shape, container, key],
            )
            .eax;
        if e.mem.u8(verdict) == 0 {
            return;
        }
    }
    let out = e.mem.u32(this + 0xc0);
    for lane in 0..4 {
        add_word(e, out + 0x40 + 0x50 * lane, 1);
    }
    e.vcall(shape, 0x28, &args![s + 0xc0, rays, out, b + 0x60]);
    for lane in 0..4u32 {
        let out = e.mem.u32(this + 0xc0);
        let count = out + 0x50 * lane + 0x40;
        let decremented = e.mem.u32(count).wrapping_sub(1);
        e.mem.set_u32(count, decremented);
        let hit_bits = movmskps(ld(e, s + 0xc0));
        if e.mem.u32(RAY_LANE_MASKS + 4 * lane) & hit_bits != 0 {
            let fraction = e.mem.u32(out + 0x50 * lane + 0x10);
            e.mem
                .set_u32(this + 0xb0 + 4 * lane, x87_quiet_bits(fraction));
            let at = e.mem.u32(count);
            e.mem.set_u32(out + 0x50 * lane + 0x20 + 4 * at, key);
        }
    }
    let hits = orps(ld(e, s + 0xc0), ld(e, this + 0xa0));
    st(e, this + 0xa0, hits);
}
fn wide_planes(e: &mut Engine, w: &Walk, state: u32, edi: u32, axis: u32) -> (Lanes, Lanes) {
    let byte = |e: &Engine, n: u32| u32::from(e.mem.u8(edi.wrapping_add(n)));
    let low24 = (((byte(e, 1) << 8).wrapping_add(byte(e, 2))) << 8).wrapping_add(byte(e, 3));
    let high24 = (((byte(e, 4) << 8).wrapping_add(byte(e, 5))) << 8).wrapping_add(byte(e, 6));
    let inverse = ld(e, w.machine + 0x20);
    let scale = ld(e, state + 0x20);
    let low = mulps(mulps(splat(int_float_bits(low24)), inverse), scale);
    let high = mulps(mulps(splat(int_float_bits(high24)), inverse), scale);
    let offsets = ld(e, state);
    let offset = match axis {
        0 => shufps(offsets, 0x00),
        1 => shufps(offsets, 0x55),
        2 => shufps(offsets, 0xaa),
        3 => shufps(offsets, 0xff),
        _ => ld(e, w.s + 0x130),
    };
    st(e, w.s + 0x130, offset);
    (subps(low, offset), subps(high, offset))
}
const ALL_BITS: u32 = 0x010c_e1c0;
const BAD_COMMAND_ID: u32 = 0x1298_fedd;
const BAD_COMMAND_LINE: u32 = 0x346;
const BAD_COMMAND_TEXT: u32 = 0x010d_5100;
const ERROR_OBJECT: u32 = 0x0126_8360;
const FLOAT_16: u32 = 0x0101_e57c;
const FLOAT_2: u32 = 0x0101_62c0;
const FLOAT_255: u32 = 0x0102_3cd8;
const FLOAT_4: u32 = 0x0101_e570;
const FLOAT_510: u32 = 0x010d_7ba0;
const FLOAT_8: u32 = 0x0102_918c;
const RAY_LANE_MASKS: u32 = 0x010c_92e0;
const SIGN_BITS: u32 = 0x010c_44d0;
const SOURCE_FILE_TEXT: u32 = 0x010d_7b64;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn andnps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| !a[i] & b[i])
}
fn andps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] & b[i])
}
fn clip_block(
    e: &mut Engine,
    w: &Walk,
    result: Lanes,
    out: Lanes,
    from_mask: Lanes,
    to_mask: Lanes,
) {
    let (s, b) = (w.s, w.block);
    for axis in 0..3u32 {
        let copy_from = ld(e, s + 0x300 + 0x10 * axis);
        let copy_to = ld(e, s + 0x290 + 0x10 * axis);
        let position = addps(mulps(copy_to, result), mulps(copy_from, out));
        let old_from = ld(e, b + 0x10 * axis);
        st(e, b + 0x10 * axis, select(from_mask, position, old_from));
        let old_to = ld(e, b + 0x30 + 0x10 * axis);
        st(e, b + 0x30 + 0x10 * axis, select(to_mask, position, old_to));
    }
}
fn cmpleps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| {
        if f32::from_bits(a[i]) <= f32::from_bits(b[i]) {
            u32::MAX
        } else {
            0
        }
    })
}
fn cmpltps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| {
        if f32::from_bits(a[i]) < f32::from_bits(b[i]) {
            u32::MAX
        } else {
            0
        }
    })
}
fn lanewise(a: Lanes, b: Lanes, f: impl Fn(f32, f32) -> f32) -> Lanes {
    std::array::from_fn(|i| f(f32::from_bits(a[i]), f32::from_bits(b[i])).to_bits())
}
fn movmskps(v: Lanes) -> u32 {
    (0..4).fold(0, |mask, i| mask | ((v[i] >> 31) << i))
}
fn mulps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x * y)
}
fn orps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] | b[i])
}
fn refined_reciprocal(d: Lanes) -> Lanes {
    let r = rcpps(d);
    let correction = mulps(mulps(r, d), r);
    subps(addps(r, r), correction)
}
fn select(mask: Lanes, a: Lanes, b: Lanes) -> Lanes {
    orps(andps(a, mask), andnps(mask, b))
}
fn splat(word: u32) -> Lanes {
    [word; 4]
}
fn subps(a: Lanes, b: Lanes) -> Lanes {
    lanewise(a, b, |x, y| x - y)
}
fn unpcklps(a: Lanes, b: Lanes) -> Lanes {
    [a[0], b[0], a[1], b[1]]
}
fn xorps(a: Lanes, b: Lanes) -> Lanes {
    std::array::from_fn(|i| a[i] ^ b[i])
}
fn rcpps(v: Lanes) -> Lanes {
    std::array::from_fn(|i| rcp_estimate(f32::from_bits(v[i])).to_bits())
}
fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}
// Typed from 00dd3210
pub fn query_ray_on_tree(
    e: &mut Engine,
    this: Ptr<HkpMoppRayBundleVirtualMachine>,
    state: u32,
    code: u32,
    block: u32,
    chunk: u32,
) {
    if e.mem.u8(INIT_FLAG) == 0 {
        typed_call!(
            FAMILY,
            0x00df_22f0,
            crate::havok::dispatch_ops::hkpsolvercheck::hkp_process_flying_colors(
                e,
                Ptr::new(INIT_FLAG)
            )
        );
        if e.mem.u8(INIT_FLAG) == 0 {
            return;
        }
    }
    e.with_stack(0x700, |e, frame| {
        let walk = Walk {
            s: (frame.addr() + 0x40 + 15) & !15,
            machine: this.addr(),
            block,
        };
        run(e, &walk, Ctx { state, chunk }, code);
    });
}
