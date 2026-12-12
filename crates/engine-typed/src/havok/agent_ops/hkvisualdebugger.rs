use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NAME_SERVING: u32 = 0x010c_af40;
const OSTREAM_INT: u32 = 0x00cc_0280;
const SERVER_FACTORY: u32 = 0x011b_3df0;
const TEXT_SERVER_CREATED_PREFIX: u32 = 0x010c_aef8;
const TEXT_SERVER_CREATED_SUFFIX: u32 = 0x010c_af30;
const TEXT_SERVER_CREATE_FAILED: u32 = 0x010c_ae90;
const TEXT_SERVER_EXISTS: u32 = 0x010c_ae38;
const TIMER_SERVING: u32 = 0x1293_ade8;
fn report_message(e: &mut Engine, line: u32, build: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc + MESSAGE_SIZE, |e, stream| {
        let buffer = stream.addr() + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_1600,
            crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(
                e,
                stream,
                buffer,
                MESSAGE_SIZE
            )
        );
        build(e, stream.addr());
        let handler = error_handler(e);
        e.vcall(
            handler,
            0xc,
            &args![0u32, 0xffff_ffffu32, buffer, SOURCE_FILE, line],
        );
        typed_call!(
            FAMILY,
            0x00cc_00e0,
            crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(
                e,
                stream.cast()
            )
        );
    });
}
fn timer_begin(e: &mut Engine, id: u32, name: u32) {
    let handler = error_handler(e);
    e.vcall(handler, 0x1c, &args![id, name]);
}
fn timer_end(e: &mut Engine) {
    let handler = error_handler(e);
    e.vcall(handler, 0x20, &args![]);
}
fn write_text(e: &mut Engine, stream: u32, text: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00cc_01c0,
        crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(
            e,
            Ptr::new(stream),
            Ptr::new(text)
        )
    )
    .addr()
}
const MESSAGE_SIZE: u32 = 0x200;
const SOURCE_FILE: u32 = 0x010c_ae1c;
fn error_handler(e: &Engine) -> u32 {
    e.global(ERROR_HANDLER)
}
const ERROR_HANDLER: u32 = 0x0126_8360;
const DEFAULT_STEP: u32 = 0x0101_e57c;
const NAME_CLIENT_DIES: u32 = 0x010c_af8c;
const STEP_EPSILON: u32 = 0x0104_da4c;
const TEXT_CLIENT_DIED: u32 = 0x010c_af48;
const THOUSAND: u32 = 0x0101_7b70;
const TIMER_CLIENT_DIES: u32 = 0x76e3_a642;
fn get_u64(e: &Engine, address: u32) -> u64 {
    e.mem.u64(address)
}
fn set_u64(e: &mut Engine, address: u32, value: u64) {
    e.mem.set_u64(address, value);
}
fn tick_counter(e: &mut Engine) -> u64 {
    typed_call!(
        FAMILY,
        0x00d6_0570,
        crate::havok::sdk::hkstopwatch::hk_stopwatch_get_tick_counter(e)
    )
}
const NAME_SHUTTING_DOWN: u32 = 0x010c_afb8;
const TEXT_CLIENT_DELETED: u32 = 0x010c_afa8;
const TEXT_SERVER_DELETED: u32 = 0x010c_af98;
const TIMER_VISUAL_DEBUGGER: u32 = 0x1293_adef;
const TEXT_NEW_CLIENT: u32 = 0x010c_afd8;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const FRAME_TIMER_LABEL: u32 = 0x010c_b0f0;
const NAME_VISUAL_DEBUGGER: u32 = 0x010c_b0e0;
const PROCESS_NAMES: [u32; 3] = [0x010c_ae0c, 0x010c_41b0, 0x010c_b0a8];
const TEXT_INSTANCE_CREATED: u32 = 0x010c_b0b8;
const VISUAL_DEBUGGER_VTABLE: u32 = 0x010c_b100;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cd0d00
pub fn hk_visual_debugger_serve(e: &mut Engine, this: Ptr, port: u32) {
    timer_begin(e, TIMER_SERVING, NAME_SERVING);
    if e.mem.u32(this.addr() + 8) == 0 {
        let factory: u32 = e.global(SERVER_FACTORY);
        let server = e.call(factory, &args![]).u32();
        e.mem.set_u32(this.addr() + 8, server);
        if server == 0 {
            report_message(e, 0x6b, |e, stream| {
                write_text(e, stream, TEXT_SERVER_CREATE_FAILED);
            });
        } else {
            e.vcall(server, 0x20, &args![port]);
            report_message(e, 0x67, |e, stream| {
                let stream = write_text(e, stream, TEXT_SERVER_CREATED_PREFIX);
                let stream = e.call(OSTREAM_INT, &args![stream, port]).u32();
                write_text(e, stream, TEXT_SERVER_CREATED_SUFFIX);
            });
        }
    } else {
        report_message(e, 0x70, |e, stream| {
            write_text(e, stream, TEXT_SERVER_EXISTS);
        });
    }
    timer_end(e);
}

// Typed from 00cd0ec0
pub fn hk_visual_debugger_step(e: &mut Engine, this: Ptr, delta: f32) {
    let base = this.addr();
    let default_step: u32 = e.global(DEFAULT_STEP);
    let mut step_bits = store_float(x87_load32(default_step));
    if e.mem.u8(base + 0x5c) != 0 {
        let mut total = get_u64(e, base + 0x68);
        if e.mem.u8(base + 0x80) != 0 {
            let now = tick_counter(e);
            total = total.wrapping_add(now.wrapping_sub(get_u64(e, base + 0x60)));
        }
        let per_second = typed_call!(
            FAMILY,
            0x00d6_0580,
            crate::havok::dispatch_ops::hkstopwatch::hk_stopwatch_get_ticks_per_second(e)
        );
        let ratio = f64::from(typed_call!(
            FAMILY,
            0x00d6_0550,
            crate::havok::sdk::hkstopwatch::hk_stopwatch_divide64(e, total, per_second)
        ));
        let thousand: f64 = e.global(THOUSAND);
        e.mem.set_u8(base + 0x80, 0);
        step_bits = store_float(rounded(ratio * thousand));
        let now = tick_counter(e);
        let since_start = now.wrapping_sub(get_u64(e, base + 0x60));
        let first = get_u64(e, base + 0x68).wrapping_add(since_start);
        set_u64(e, base + 0x68, first);
        let since_second_start = now.wrapping_sub(get_u64(e, base + 0x70));
        let second = get_u64(e, base + 0x78).wrapping_add(since_second_start);
        set_u64(e, base + 0x78, second);
        let count = e.mem.u32(base + 0x84).wrapping_add(1);
        e.mem.set_u32(base + 0x84, count);
    }
    e.mem.set_u8(base + 0x5c, 1);
    let magnitude = store_float(x87_load32(delta.to_bits()).abs());
    let epsilon: u32 = e.global(STEP_EPSILON);
    if x87_load32(magnitude) > x87_load32(epsilon) {
        step_bits = store_float(x87_load32(delta.to_bits()));
    }
    e.vcall(base, 0x10, &args![]);
    let mut index = e.mem.i32(base + 0x14).wrapping_sub(1);
    while index >= 0 {
        let clients = e.mem.u32(base + 0x10);
        let entry = clients.wrapping_add((index as u32).wrapping_mul(8));
        let client = e.mem.u32(entry + 4);
        if e.vcall(client + 0xc, 0x10, &args![]).bool() {
            let client = e.mem.u32(entry + 4);
            let quiet = store_float(x87_load32(step_bits));
            e.vcall(client + 0xc, 0x18, &args![quiet]);
            typed_call!(
                FAMILY,
                0x00cd_0e00,
                crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_write_step(
                    e,
                    this,
                    index as u32,
                    f32::from_bits(step_bits)
                )
            );
        }
        let client = e.mem.u32(entry + 4);
        if !e.vcall(client + 0xc, 0x10, &args![]).bool() {
            timer_begin(e, TIMER_CLIENT_DIES, NAME_CLIENT_DIES);
            report_message(e, 0x120, |e, stream| {
                write_text(e, stream, TEXT_CLIENT_DIED);
            });
            timer_end(e);
            typed_call!(
                FAMILY,
                0x00cd_0e60,
                crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_delete_client(
                    e,
                    this,
                    index as u32
                )
            );
        }
        index = index.wrapping_sub(1);
    }
    if e.mem.u8(base + 0x5c) != 0 {
        for offset in [0x60u32, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c, 0x84] {
            e.mem.set_u32(base + offset, 0);
        }
        e.mem.set_u8(base + 0x80, 1);
        let now = tick_counter(e);
        set_u64(e, base + 0x60, now);
        set_u64(e, base + 0x70, now);
    }
}

// Typed from 00cd11a0
pub fn hk_visual_debugger_shutdown(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    timer_begin(e, TIMER_VISUAL_DEBUGGER, NAME_SHUTTING_DOWN);
    let mut index = e.mem.i32(base + 0x14).wrapping_sub(1);
    while index >= 0 {
        typed_call!(
            FAMILY,
            0x00cd_0e00,
            crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_write_step(
                e,
                this,
                index as u32,
                0.0f32
            )
        );
        typed_call!(
            FAMILY,
            0x00cd_0e60,
            crate::havok::dispatch_ops::hkvisualdebugger::hk_visual_debugger_delete_client(
                e,
                this,
                index as u32
            )
        );
        report_message(e, 0x51, |e, stream| {
            write_text(e, stream, TEXT_CLIENT_DELETED);
        });
        index = index.wrapping_sub(1);
    }
    let server = e.mem.u32(base + 8);
    if server != 0 {
        e.vcall(server, 0, &args![1u32]);
        e.mem.set_u32(base + 8, 0);
        report_message(e, 0x58, |e, stream| {
            write_text(e, stream, TEXT_SERVER_DELETED);
        });
    }
    timer_end(e);
}

// Typed from 00cd1520
pub fn hk_visual_debugger_poll_for_new_clients(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + 0xc) != 0 {
        return;
    }
    if e.mem.u8(base + 0x5c) != 0 && e.mem.u8(base + 0x80) != 0 {
        e.mem.set_u8(base + 0x80, 0);
        let now = tick_counter(e);
        let first = get_u64(e, base + 0x68).wrapping_add(now.wrapping_sub(get_u64(e, base + 0x60)));
        set_u64(e, base + 0x68, first);
        let second =
            get_u64(e, base + 0x78).wrapping_add(now.wrapping_sub(get_u64(e, base + 0x70)));
        set_u64(e, base + 0x78, second);
        let count = e.mem.u32(base + 0x84).wrapping_add(1);
        e.mem.set_u32(base + 0x84, count);
    }
    let server = e.mem.u32(base + 8);
    if server != 0 {
        let client = e.vcall(server, 0x28, &args![]).u32();
        if client != 0 {
            report_message(e, 0xe8, |e, stream| {
                write_text(e, stream, TEXT_NEW_CLIENT);
            });
            typed_call!(
                FAMILY,
                0x00cd_1440,
                crate::havok::service_ops::hkvisualdebugger::hk_visual_debugger_create_client(
                    e,
                    this,
                    client,
                    client + 8,
                    client + 0x14
                )
            );
        }
    }
    if e.mem.u8(base + 0x5c) != 0 {
        e.mem.set_u8(base + 0x80, 1);
        let now = tick_counter(e);
        set_u64(e, base + 0x60, now);
        set_u64(e, base + 0x70, now);
    }
}

// Typed from 00cd1780
pub fn hk_visual_debugger_hk_visual_debugger(
    e: &mut Engine,
    this: Ptr,
    processes: Ptr,
    reference: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VISUAL_DEBUGGER_VTABLE);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u8(base + 0xc, 0);
    e.mem.set_u16(base + 6, 1);
    for array in [0x10u32, 0x1c, 0x28, 0x34, 0x40] {
        e.mem.set_u32(base + array, 0);
        e.mem.set_u32(base + array + 4, 0);
        e.mem.set_u32(base + array + 8, 0x8000_0000);
    }
    e.mem.set_u32(base + 0x4c, reference);
    e.mem.set_u32(base + 0x50, 0);
    e.mem.set_u32(base + 0x54, 0);
    e.mem.set_u32(base + 0x58, 0x8000_0000);
    e.mem.set_u8(base + 0x5c, 0);
    e.mem.set_u32(base + 0x88, FRAME_TIMER_LABEL);
    for offset in [0x60u32, 0x64, 0x68, 0x6c, 0x70, 0x74, 0x78, 0x7c] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + 0x80, 0);
    e.mem.set_u32(base + 0x84, 0);
    let allocator = router_allocator(e);
    let capacity_word = e.mem.u32(base + 0x24);
    let source_size = e.mem.i32(processes.addr() + 4);
    if ((capacity_word & 0x3fff_ffff) as i32) < source_size {
        if capacity_word & 0x8000_0000 == 0 {
            let old = e.mem.u32(base + 0x1c);
            e.vcall(
                allocator,
                0x10,
                &args![old, (capacity_word & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        let mut bytes = (source_size as u32).wrapping_mul(4);
        let block = e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), bytes);
            let block = e.vcall(allocator, 0xc, &args![cell]).u32();
            bytes = e.mem.u32(cell.addr());
            block
        });
        e.mem.set_u32(base + 0x1c, block);
        e.mem.set_u32(base + 0x24, ((bytes as i32) / 4) as u32);
    }
    let count = e.mem.i32(processes.addr() + 4);
    let data = e.mem.u32(base + 0x1c);
    e.mem.set_u32(base + 0x20, count as u32);
    let source = e.mem.u32(processes.addr());
    let mut copied = 0i32;
    while copied < count {
        let word = e
            .mem
            .u32(source.wrapping_add((copied as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((copied as u32).wrapping_mul(4)), word);
        copied += 1;
    }
    let mut index = 0i32;
    while index < e.mem.i32(base + 0x20) {
        let process = e.mem.u32(
            e.mem
                .u32(base + 0x1c)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        e.vcall(process, 8, &args![this]);
        index += 1;
    }
    timer_begin(e, TIMER_VISUAL_DEBUGGER, NAME_VISUAL_DEBUGGER);
    report_message(e, 0x28, |e, stream| {
        write_text(e, stream, TEXT_INSTANCE_CREATED);
    });
    typed_call!(FAMILY,0x00d6_1420, crate::havok::scene_ops::hkprocessregisterutil::hk_process_register_util_register_all_common_processes(e));
    for name in PROCESS_NAMES {
        typed_call!(FAMILY,0x00cd_12e0, crate::havok::dispatch_ops::hkvisualdebugger::a_name_is_added_to_the_string_array_and_assigned(e, this, name));
    }
    let reference = e.mem.u32(base + 0x4c);
    if reference != 0 {
        e.call(ADD_REFERENCE, &args![reference]);
    }
    timer_end(e);
    this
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
