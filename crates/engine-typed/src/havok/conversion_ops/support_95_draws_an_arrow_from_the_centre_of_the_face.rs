use engine_core::prelude::*;
const ARROW_DIRECTIONS: u32 = 0x0126_7e30;
const HALF: u32 = 0x0101_6248;
fn load_lanes(e: &Engine, address: u32) -> Lanes {
    [
        e.mem.u32(address),
        e.mem.u32(address.wrapping_add(4)),
        e.mem.u32(address.wrapping_add(8)),
        e.mem.u32(address.wrapping_add(12)),
    ]
}
type Lanes = [u32; 4];
fn mulps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_mul(dest[lane], source[lane]))
}
fn sse_mul(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a * b)
}
fn sse_lane(dest: u32, source: u32, op: fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}
fn sse_add(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a + b)
}
fn store_lanes(e: &mut Engine, address: u32, lanes: Lanes) {
    for (index, lane) in lanes.into_iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")),
            lane,
        );
    }
}
fn subps(dest: Lanes, source: Lanes) -> Lanes {
    std::array::from_fn(|lane| sse_sub(dest[lane], source[lane]))
}
fn sse_sub(dest: u32, source: u32) -> u32 {
    sse_lane(dest, source, |a, b| a - b)
}
// Typed from 00d67a50
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn draws_an_arrow_from_the_centre_of_the_face(
    e: &mut Engine,
    target: Ptr,
    second: u32,
    entity: Ptr,
    face: i32,
    fifth: u32,
    sixth: u32,
    length: f32,
    both: u8,
) {
    e.with_stack(0x80, |e, frame| {
        // `a` stands for the aligned stack pointer of the exe's frame; its locals are the
        // ones at these offsets from it: the box (-0x20), the direction (-0x50), the second
        // point (-0x40), the first point (-0x30) and the scratch float (-0x54).
        let a = frame.addr().wrapping_add(0x60);
        let (boxed, direction, p1, p0, scratch) = (
            a.wrapping_sub(0x20),
            a.wrapping_sub(0x50),
            a.wrapping_sub(0x40),
            a.wrapping_sub(0x30),
            a.wrapping_sub(0x54),
        );
        let entity_at = entity.addr();
        let shape = e.mem.u32(entity_at.wrapping_add(0x10));
        e.vcall(
            shape,
            0x1c,
            &args![entity_at.wrapping_add(0xf0), 0u32, boxed],
        );
        let max = load_lanes(e, a.wrapping_sub(0x10));
        let min = load_lanes(e, boxed);
        let half = e.mem.u32(HALF);
        // face / 3 and face % 3 the way the exe does them (`IMUL` by 0x55555556).
        let product = i64::from(face) * 0x5555_5556;
        let high = (product >> 32) as i32;
        let quotient = high.wrapping_add(((high as u32) >> 31) as i32);
        let remainder = face.wrapping_sub(quotient.wrapping_mul(3));
        let doubled = rounded(f64::from(quotient) + f64::from(quotient));
        let lane = store_float(rounded(1.0 - doubled));
        let centre_sum: Lanes = std::array::from_fn(|i| sse_add(max[i], min[i]));
        let centre: Lanes = std::array::from_fn(|i| sse_mul(half, centre_sum[i]));
        let extents = subps(max, centre);
        let directions = load_lanes(e, ARROW_DIRECTIONS);
        store_lanes(e, direction, directions);
        e.mem.set_u32(
            direction.wrapping_add((remainder as u32).wrapping_mul(4)),
            lane,
        );
        let l = load_lanes(e, direction);
        let products = mulps(extents, l);
        let partial = sse_add(products[1], products[0]);
        let sum = sse_add(products[2], partial);
        e.mem.set_u32(scratch, sum);
        let distance = x87_quiet_bits(store_float(x87_load32(e.mem.u32(scratch)).abs()));
        let first: Lanes = std::array::from_fn(|i| sse_add(sse_mul(distance, l[i]), centre[i]));
        let second_point: Lanes =
            std::array::from_fn(|i| sse_add(sse_mul(length.to_bits(), l[i]), first[i]));
        store_lanes(e, p0, first);
        store_lanes(e, p1, second_point);
        e.vcall(
            target.addr(),
            0x30,
            &args![fifth, p1, sixth, entity_at.wrapping_add(0x10), second],
        );
        if both != 0 {
            e.vcall(
                target.addr(),
                0x24,
                &args![
                    p0,
                    entity_at.wrapping_add(0x140),
                    sixth,
                    entity_at.wrapping_add(0x10),
                    second
                ],
            );
        }
    });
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
