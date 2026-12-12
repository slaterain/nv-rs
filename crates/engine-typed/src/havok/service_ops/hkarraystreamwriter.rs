use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d46710
pub fn memory_track_stream_reader_read(e: &mut Engine, this: Ptr, dest: u32, size: i32) -> i32 {
    let r = this.addr();
    let answer = e.with_stack(4, |e, slot| {
        let result = e.vcall(r, 0xc, &args![slot]).u32();
        e.mem.u8(result)
    });
    if answer == 0 {
        return 0;
    }
    let track = e.mem.u32(r + 8);
    let position = e.mem.u32(r + 0xc);
    let end = e
        .mem
        .u32(track + 0xc)
        .wrapping_sub(1)
        .wrapping_mul(e.mem.u32(track))
        .wrapping_add(e.mem.u32(track + 4));
    let available = end.wrapping_sub(position) as i32;
    let count = if size < available { size } else { available };
    typed_call!(
        FAMILY,
        0x00d4_6660,
        crate::havok::dispatch_ops::hkarraystreamwriter::memory_track_read(
            e,
            Ptr::new(track),
            dest,
            count,
            position as i32
        )
    );
    e.mem.set_u32(r + 0xc, position.wrapping_add(size as u32));
    count
}

// Typed from 00d468a0
pub fn memory_track_stream_writer_write(e: &mut Engine, this: Ptr, source: u32, size: i32) -> i32 {
    let track = e.mem.u32(this.addr() + 8);
    typed_call!(
        FAMILY,
        0x00d4_67c0,
        crate::havok::dispatch_ops::hkarraystreamwriter::memory_track_write(
            e,
            Ptr::new(track),
            source,
            size
        )
    );
    size
}

// Typed from 00d46b20
pub fn memory_track_stream_writer_clear(e: &mut Engine, this: Ptr) {
    let track = e.mem.u32(this.addr() + 8);
    typed_call!(
        FAMILY,
        0x00d4_69e0,
        crate::havok::dispatch_ops::hkarraystreamwriter::memory_track_clear(e, Ptr::new(track))
    );
}
