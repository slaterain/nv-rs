use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
enum Flow {
    Continue,
    Finished,
}
struct One {
    s: u32,
    provider: u32,
    state: u32,

    dispatcher: u32,

    key: u32,
    rb: Rebuild,
}
struct Rebuild {
    track: u32,

    state: u32,

    collision_input_at: u32,
    sector: u32,
    write: u32,
    write_limit: u32,
    read: u32,
    read_limit: u32,
    previous: u32,
    out_index: u32,
    in_index: i32,
    used: u32,
    in_temp: bool,
    temp: u32,
    temp_limit: u32,
    count: u32,
}
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}
struct Many {
    s: u32,
    provider_b: u32,
    provider_a: u32,
    state: u32,

    dispatcher: u32,
    key0: u32,
    key1: u32,
    rb: Rebuild,
}
// Typed from 00da4aa0
pub fn hk_agent1n_machine_process(
    e: &mut Engine,
    track: Ptr,
    input: Ptr,
    provider: Ptr,
    keys: Ptr,
    state: Ptr,
) {
    let (track, input, provider, state) =
        (track.addr(), input.addr(), provider.addr(), state.addr());
    let mut keys = keys.addr();
    e.with_stack(0x1a10, |e, frame| {
        let s = frame.addr();
        let old_stream = e.mem.u32(state + 0x3080);
        e.mem.set_u32(s + 0x68, old_stream);
        let wants_stream =
            old_stream == 0 && (e.vcall(provider, 0x18, &args![]).u32()).to_le_bytes()[0] != 0;
        if wants_stream {
            e.mem.set_u32(s + 0xa08, s + 0xe10);
            e.mem.set_u32(s + 0xa0c, s + 0xa10);
            e.mem.set_u32(state + 0x3080, s + 0xa08);
        } else {
            e.mem.set_u32(state + 0x3080, 0);
        }
        let ctx = s + 0x70;
        copy_words(e, input, ctx, 32);
        let collision_input = e.mem.u32(ctx + 0xc);
        let dispatcher = e.mem.u32(collision_input);
        let second = e.mem.u32(input + 4);
        e.mem.set_u32(s + 0x50, second);
        let second_word = e.mem.u32(second + 8);
        e.mem.set_u32(s + 0x4c, second_word);
        e.mem.set_u32(ctx + 4, s + 0x44);
        let rb = Rebuild::start(e, track, ctx + 0xc, s + 0x100, state);
        e.mem.set_u32(s + 0x308, 0);
        e.mem.set_u32(s + 0x2a8, 0);
        e.mem.set_u8(s + 0x1a, 0);
        e.mem.set_u8(s + 0x19, 0);
        let mut run = One {
            s,
            provider,
            state,
            dispatcher,
            key: 0,
            rb,
        };
        loop {
            e.mem.set_u32(ctx + 4, s + 0x44);
            copy_words(e, input + 0x20, ctx + 0x20, 16);
            run.entry(e, input, &mut keys);
            if matches!(run.rb.end_entry(e), Flow::Finished) {
                break;
            }
        }
        copy_words(e, input + 0x20, ctx + 0x20, 16);
        let second = e.mem.u32(input + 4);
        e.mem.set_u32(ctx + 4, second);
        let stream = e.mem.u32(state + 0x3080);
        if stream != 0 && e.mem.u32(stream) > stream.wrapping_add(0x408) {
            typed_call!(
                FAMILY,
                0x00da_3930,
                crate::havok::agent_tracks_ops::hkpagent1nmachine::hk_agent1n_machine_weld(
                    e,
                    Ptr::new(ctx),
                    Ptr::new(provider),
                    Ptr::new(state)
                )
            );
        }
        let saved = e.mem.u32(s + 0x68);
        e.mem.set_u32(state + 0x3080, saved);
    });
}

// Typed from 00da5b80
pub fn hk_agent_nm_machine_process(
    e: &mut Engine,
    track: Ptr,
    input: Ptr,
    provider_b: Ptr,
    provider_a: Ptr,
    keys: Ptr,
    state: Ptr,
) {
    let (track, input, state) = (track.addr(), input.addr(), state.addr());
    let (provider_b, provider_a) = (provider_b.addr(), provider_a.addr());
    let mut keys = keys.addr();
    e.with_stack(0xf20, |e, frame| {
        let s = frame.addr();
        let ctx = s + 0x90;
        copy_words(e, input, ctx, 32);
        e.mem.set_u32(s + 0x20, 0xffff_ffff);
        e.mem.set_u32(s + 0x24, 0xffff_ffff);
        let collision_input = e.mem.u32(ctx + 0xc);
        let dispatcher = e.mem.u32(collision_input);
        let second = e.mem.u32(input + 4);
        e.mem.set_u32(s + 0x58, second);
        let word = e.mem.u32(second + 8);
        e.mem.set_u32(s + 0x54, word);
        e.mem.set_u32(ctx + 4, s + 0x4c);
        let first = e.mem.u32(input);
        e.mem.set_u32(s + 0x68, first);
        let word = e.mem.u32(first + 8);
        e.mem.set_u32(s + 0x64, word);
        e.mem.set_u32(ctx, s + 0x5c);
        let rb = Rebuild::start(e, track, ctx + 0xc, s + 0x1a0, 0);
        e.mem.set_u32(s + 0x368, 0);
        e.mem.set_u32(s + 0x308, 0);
        e.mem.set_u8(s + 0x2d, 0);
        e.mem.set_u8(s + 0x2f, 0);
        let mut run = Many {
            s,
            provider_b,
            provider_a,
            state,
            dispatcher,
            key0: 0,
            key1: 0,
            rb,
        };
        loop {
            e.mem.set_u32(ctx + 4, s + 0x4c);
            copy_words(e, input + 0x20, ctx + 0x20, 16);
            e.mem.set_u32(ctx, s + 0x5c);
            run.entry(e, input, &mut keys);
            if matches!(run.rb.end_entry(e), Flow::Finished) {
                break;
            }
        }
    });
}
fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn router_free(e: &mut Engine, block: u32, size: u32) {
    let allocator = router_allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}
fn take_sector(e: &mut Engine) -> u32 {
    let allocator = router_allocator(e);
    let block = e.vcall(allocator, 4, &args![SECTOR_SIZE]).u32();
    if block != 0 {
        e.mem.set_u32(block, 0);
    }
    block
}
fn copy_units(e: &mut Engine, from: u32, to: u32, units: i32) {
    let mut done = 0u32;
    let mut left = units;
    loop {
        for word in 0..4 {
            let value = e.mem.u32(from + 16 * done + 4 * word);
            e.mem.set_u32(to + 16 * done + 4 * word, value);
        }
        done += 1;
        left -= 1;
        if left <= 0 {
            break;
        }
    }
}
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const WARP_MISMATCH_TIME: u32 = 0x0101_2054;
const SECTOR_SIZE: u32 = 0x200;
const SIGN_MASK: u32 = 0x010c_4c00;
const HALF: u32 = 0x0101_1588;
const TENTH: u32 = 0x0101_ffa0;
pub(super) const MINIMUM_TIME_LABEL: u32 = 0x010c_c9d0;
pub(super) const SKIP_CREATE: u32 = 0x0126_9200;

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn store_flipped(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane) ^ e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn copy_float(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

impl Rebuild {
    /// The set-up: the first input sector is read, an output sector is taken (the collision
    /// input's cached sector when there is one).
    fn start(
        e: &mut Engine,
        track: u32,
        collision_input_at: u32,
        temp: u32,
        state: u32,
    ) -> Rebuild {
        let collision_input = e.mem.u32(collision_input_at);
        let first = e.mem.u32(e.mem.u32(track));
        let mut sector = e.mem.u32(collision_input + 0x64);
        if sector == 0 {
            sector = take_sector(e);
        }
        e.mem.set_u32(collision_input + 0x64, 0);
        let first_used = e.mem.u32(first);
        Rebuild {
            track,
            state,
            collision_input_at,
            sector,
            write: sector.wrapping_add(0x10),
            write_limit: sector.wrapping_add(0x200),
            read: first + 0x10,
            read_limit: first.wrapping_add(first_used).wrapping_add(0x10),
            previous: first,
            out_index: 0,
            in_index: 1,
            used: 0,
            in_temp: false,
            temp,
            temp_limit: temp + 0x80,
            count: 0,
        }
    }

    /// The pointer stream's records whose pointer at `+4` lies in `bytes` bytes at `temp` are
    /// moved to `dest` (both words).
    fn move_records(&self, e: &mut Engine, dest: u32, bytes: i32) {
        let stream = e.mem.u32(self.state + 0x3080);
        if stream == 0 {
            return;
        }
        let mut record = stream.wrapping_add(0x408);
        if record < e.mem.u32(stream) {
            loop {
                let delta = e.mem.u32(record + 4).wrapping_sub(self.temp) as i32;
                if delta >= 0 && delta < bytes {
                    e.mem.set_u32(record + 4, (delta as u32).wrapping_add(dest));
                    let word = e
                        .mem
                        .u32(record + 8)
                        .wrapping_add(dest.wrapping_sub(self.temp));
                    e.mem.set_u32(record + 8, word);
                }
                record += 0xc;
                if record >= e.mem.u32(stream) {
                    break;
                }
            }
        }
    }

    /// Appends the entries collected in the scratch area to the output sector (`bytes` of them).
    fn flush_to_sector(&mut self, e: &mut Engine, bytes: u32) {
        let dest = self.sector.wrapping_add(self.used).wrapping_add(0x10);
        copy_units(e, self.temp, dest, (bytes as i32) >> 4);
        self.used = self.used.wrapping_add(bytes);
        if self.state != 0 {
            self.move_records(e, dest, bytes as i32);
        }
    }

    /// The end of an entry's handling: moves on to the next input sector when this one is used
    /// up (finishing the track when there are none), and makes room in the output sector.
    fn end_entry(&mut self, e: &mut Engine) -> Flow {
        if self.read == self.read_limit {
            let collision_input = e.mem.u32(self.collision_input_at);
            if e.mem.u32(collision_input + 0x64) == 0 {
                e.mem.set_u32(collision_input + 0x64, self.previous);
            } else {
                router_free(e, self.previous, SECTOR_SIZE);
            }
            if self.in_index >= e.mem.i32(self.track + 4) {
                self.finish(e);
                return Flow::Finished;
            }
            let sector = e
                .mem
                .u32(e.mem.u32(self.track).wrapping_add(4 * self.in_index as u32));
            self.read = sector + 0x10;
            self.read_limit = sector.wrapping_add(e.mem.u32(sector)).wrapping_add(0x10);
            self.previous = sector;
            self.in_index += 1;
        }
        if self.write.wrapping_add(0x80) <= self.write_limit {
            return Flow::Continue;
        }
        if !self.in_temp {
            self.used = self.write.wrapping_sub(self.sector).wrapping_sub(0x10);
            self.in_temp = true;
            self.write = self.temp;
            self.write_limit = self.temp_limit;
            return Flow::Continue;
        }
        let bytes = self.write.wrapping_sub(self.temp);
        if (bytes as i32) <= 0x1f0 - self.used as i32 {
            self.flush_to_sector(e, bytes);
            if (self.used as i32) < 0x1f0 {
                self.write = self.temp;
                return Flow::Continue;
            }
            self.in_temp = false;
        }
        // The output sector is full: store it and start the next one.
        e.mem.set_u32(self.sector, self.used);
        if (self.out_index as i32) >= self.in_index {
            let allocator = router_allocator(e);
            let size = e.mem.u32(self.track + 4);
            let new_size = size.wrapping_add(1);
            let shift = size.wrapping_sub(self.in_index as u32);
            let capacity = e.mem.u32(self.track + 8) & 0x3fff_ffff;
            if (capacity as i32) < new_size as i32 {
                let mut wanted = capacity.wrapping_mul(2);
                if (new_size as i32) >= wanted as i32 {
                    wanted = new_size;
                }
                typed_call!(
                    FAMILY,
                    0x00c9_08c0,
                    crate::havok::world::reserve(
                        e,
                        Ptr::new(allocator),
                        Ptr::new(self.track),
                        wanted as i32,
                        4u32 as i32
                    )
                );
            }
            let source = e.mem.u32(self.track) + 4 * self.in_index as u32;
            typed_call!(
                FAMILY,
                0x00d2_cc70,
                crate::havok::link_ops::hkmemutil::hk_mem_util_mem_move(
                    e,
                    source + 4,
                    source,
                    shift * 4
                )
            );
            self.in_index += 1;
            e.mem.set_u32(self.track + 4, new_size);
        }
        let data = e.mem.u32(self.track);
        e.mem.set_u32(data + 4 * self.out_index, self.sector);
        self.out_index += 1;
        let collision_input = e.mem.u32(self.collision_input_at);
        let mut sector = e.mem.u32(collision_input + 0x64);
        if sector == 0 {
            sector = take_sector(e);
        }
        self.sector = sector;
        self.write = sector.wrapping_add(0x10);
        e.mem.set_u32(collision_input + 0x64, 0);
        self.write_limit = sector.wrapping_add(0x200);
        if self.in_temp {
            copy_units(e, self.temp, self.write, (bytes as i32) >> 4);
            if self.state != 0 {
                self.move_records(e, self.write, bytes as i32);
            }
            self.write = self.write.wrapping_add(bytes);
            self.in_temp = false;
        }
        Flow::Continue
    }

    /// The last output sector is stored in the track and the profiling record is written.
    fn finish(&mut self, e: &mut Engine) {
        let used = if self.in_temp {
            let bytes = self.write.wrapping_sub(self.temp);
            let dest = self.sector.wrapping_add(self.used).wrapping_add(0x10);
            copy_units(e, self.temp, dest, (bytes as i32) >> 4);
            if self.state != 0 {
                let stream = e.mem.u32(self.state + 0x3080);
                if stream != 0 {
                    let cursor = e.mem.u32(stream);
                    if cursor > stream.wrapping_add(0x408) {
                        let delta = e.mem.u32(cursor - 8).wrapping_sub(self.temp) as i32;
                        if delta >= 0 && delta < bytes as i32 {
                            e.mem.set_u32(cursor - 8, (delta as u32).wrapping_add(dest));
                            let word = e
                                .mem
                                .u32(cursor - 4)
                                .wrapping_add(dest.wrapping_sub(self.temp));
                            e.mem.set_u32(cursor - 4, word);
                        }
                    }
                }
            }
            self.used.wrapping_add(bytes)
        } else {
            self.write.wrapping_sub(self.sector).wrapping_sub(0x10)
        };
        e.mem.set_u32(self.sector, used);
        let size = self.out_index + 1;
        let allocator = router_allocator(e);
        let capacity = e.mem.u32(self.track + 8) & 0x3fff_ffff;
        if (capacity as i32) < size as i32 {
            let mut wanted = capacity.wrapping_mul(2);
            if (size as i32) >= wanted as i32 {
                wanted = size;
            }
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(self.track),
                    wanted as i32,
                    4u32 as i32
                )
            );
        }
        let data = e.mem.u32(self.track);
        e.mem.set_u32(self.track + 4, size);
        e.mem.set_u32(data + 4 * self.out_index, self.sector);
        let index: u32 = e.global(MONITOR_SLOT);
        let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
        let cursor = e.mem.u32(stream + 4);
        if cursor < e.mem.u32(stream + 0xc) {
            e.mem.set_u32(cursor, MINIMUM_TIME_LABEL);
            e.mem.set_f32(
                cursor + 4,
                crate::native::to_float(f64::from(self.count as i32)),
            );
            e.mem.set_u32(stream + 4, cursor + 8);
        }
    }
}

pub(super) fn swept_offset(e: &Engine, x: u32, y: u32, step: f32) -> Vec4 {
    let a = crate::native::to_float(f64::from(e.mem.f32(x + 0x5c)) * f64::from(step));
    let b = crate::native::to_float(f64::from(step) * f64::from(e.mem.f32(y + 0x5c)));
    let (x40, x50) = (load_vec(e, x + 0x40), load_vec(e, x + 0x50));
    let (y40, y50) = (load_vec(e, y + 0x40), load_vec(e, y + 0x50));
    let mut vector: Vec4 =
        std::array::from_fn(|lane| (x40[lane] - x50[lane]) * a + (y50[lane] - y40[lane]) * b);
    let term = |motion: u32, factor: f32| {
        let scaled = x87_mul(x87_m32(e.mem.u32(motion + 0x9c)), f64::from(factor));
        x87_mul(scaled, x87_m32(e.mem.u32(motion + 0xa0)))
    };
    vector[3] = f32::from_bits(x87_store32(x87_add(term(x, a), term(y, b))));
    vector
}

pub(super) fn entry_dot(e: &Engine, vec: u32, vector: u32) -> f32 {
    let a = load_vec(e, vec);
    let v = load_vec(e, vector);
    (a[2] * v[2] + v[3]) + (a[1] * v[1] + a[0] * v[0])
}

fn advance_records(e: &mut Engine, cursor: u32, state: u32) {
    let mut record = cursor;
    if record < e.mem.u32(state) {
        loop {
            let velocity = load_vec(e, record + 0x10);
            let position = load_vec(e, record);
            let weight = velocity[3];
            let moved: Vec4 = std::array::from_fn(|lane| weight * velocity[lane] + position[lane]);
            store_vec(e, record, moved);
            store_flipped(e, record + 0x10, record + 0x10);
            record += 0x30;
            if record >= e.mem.u32(state) {
                break;
            }
        }
    }
}

fn toggle_state(e: &mut Engine, state: u32, saved: u32) {
    if f32::from_bits(saved) == e.mem.f32(state + 0x3030) {
        return;
    }
    store_flipped(e, state + 0x3020, state + 0x3020);
    typed_call!(
        FAMILY,
        0x00d2_eb50,
        crate::havok::utility_ops::hkpbvtreestreamagent::flip_toi_words_turns_the_block_at_this(
            e,
            Ptr::new(state + 0x3040)
        )
    );
}

impl One {
    /// The context copy at `s + 0x70`.
    fn ctx(&self) -> u32 {
        self.s + 0x70
    }

    /// The body for the entry's key from the provider (slot `0x14`, into the buffer at
    /// `s + 0x540`), stored with the key in the record at `s + 0x44`.
    fn fetch_body(&mut self, e: &mut Engine) {
        let body = e
            .vcall(self.provider, 0x14, &args![self.key, self.s + 0x540])
            .u32();
        e.mem.set_u32(self.s + 0x44, body);
        e.mem.set_u32(self.s + 0x48, self.key);
    }

    /// Records where the agent function that returned `end` left off in the entry's size byte.
    fn set_size(&mut self, e: &mut Engine, entry: u32, end: u32) {
        self.rb.write = end;
        e.mem.set_u8(
            entry + 3,
            (end).to_le_bytes()[0].wrapping_sub((entry).to_le_bytes()[0]),
        );
    }

    /// Type 2: the agent function at `+0x16dc` is called with the context, the entry, its data
    /// (`+0x10`), 0 and the state.
    fn type2(&mut self, e: &mut Engine) {
        let entry = self.rb.write;
        self.fetch_body(e);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![self.ctx(), entry, entry + 0x10, 0u32, self.state],
            )
            .u32();
        self.set_size(e, entry, end);
    }

    /// Type 3: like type 2 with the mirrored context (at `s + 0x420`), after which the sweep
    /// records the function appended are advanced and the state's direction is mirrored when its
    /// float at `+0x3030` changed.
    fn type3(&mut self, e: &mut Engine) {
        let (s, entry, state) = (self.s, self.rb.write, self.state);
        e.mem.set_u32(s + 0x428, 0);
        typed_call!(
            FAMILY,
            0x00da_4920,
            crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                e,
                Ptr::<()>::new(s + 0x420),
                Ptr::<()>::new(self.ctx())
            )
        );
        self.fetch_body(e);
        copy_float(e, state + 0x3030, s + 0x1c);
        let cursor = e.mem.u32(state);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![s + 0x420, entry, entry + 0x10, 0u32, state],
            )
            .u32();
        self.set_size(e, entry, end);
        advance_records(e, cursor, state);
        let saved = e.mem.u32(s + 0x1c);
        toggle_state(e, state, saved);
    }

    /// The entry is complete: it is passed over when its byte `+2` is 0, otherwise the agent
    /// function at `+0x16b8` is called with the entry, its data (`+0x20`), `fourth` and the
    /// state's word `+4`.
    fn pass_entry(&mut self, e: &mut Engine, fourth: u32) {
        let entry = self.rb.write;
        if e.mem.u8(entry + 2) == 0 {
            self.rb.write = entry + u32::from(e.mem.u8(entry + 3));
            self.rb.count += 1;
        } else {
            let state_word = e.mem.u32(self.state + 4);
            let function = dispatcher_function(e, entry, self.dispatcher, 0x16b8);
            let end = e
                .call(function, &args![entry, entry + 0x20, fourth, state_word])
                .u32();
            self.rb.count += 1;
            self.set_size(e, entry, end);
        }
    }

    /// Type 4 (agent data at `+0x20`): the entry's time (float at `+0xc`) is compared with the
    /// collision input's times (floats at `+0x50` and `+0x54`) and the entry's vector (`+0x10`)
    /// is brought up to the later time.
    fn type4(&mut self, e: &mut Engine) {
        let (s, entry) = (self.s, self.rb.write);
        let ctx = self.ctx();
        let mut collision_input = e.mem.u32(ctx + 0xc);
        let time = e.mem.f32(entry + 0xc);
        let mut pending: Option<f32> = None;
        let mut update = false;
        if time == e.mem.f32(collision_input + 0x50) {
            update = true;
        } else if e.mem.f32(collision_input + 0x54) <= time {
            let step = crate::native::to_float(
                f64::from(time) - f64::from(e.mem.f32(collision_input + 0x54)),
            );
            let x = e.mem.u32(e.mem.u32(ctx) + 8);
            let y = e.mem.u32(e.mem.u32(ctx + 4) + 8);
            let vector = swept_offset(e, x, y, step);
            store_vec(e, s + 0xf0, vector);
            update = true;
        } else {
            let object = e.mem.u32(collision_input + 0x60);
            if e.mem.u32(object + 0x10) == 0 {
                copy_float(e, collision_input + 0x54, entry + 0xc);
                clear_vec(e, entry + 0x10);
                let scaled =
                    crate::native::to_float(f64::from(e.mem.f32(object + 0x18)) * e.mem.f64(TENTH));
                e.mem.set_f32(entry + 0x1c, scaled);
                pending = Some(scaled);
            } else {
                if e.mem.u8(s + 0x1a) == 0 {
                    let transformed = e.mem.u8(s + 0x18);
                    e.mem.set_u8(s + 0x1a, u8::from(transformed == 0));
                    typed_call!(FAMILY,0x00da_49b0, crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_init_input_at_time(e, Ptr::new(ctx), Ptr::<()>::new(s + 0x4a0), Ptr::<()>::new(s + 0x300)));
                }
                self.fetch_body(e);
                let record = e.mem.u32(ctx + 4);
                copy_words(e, record, s + 0x4b0, 2);
                let function = dispatcher_function(e, entry, self.dispatcher, 0x16d8);
                e.call(
                    function,
                    &args![s + 0x300, entry, entry + 0x20, entry + 0x10],
                );
                collision_input = e.mem.u32(ctx + 0xc);
                update = true;
            }
        }
        if update {
            copy_float(e, collision_input + 0x54, entry + 0xc);
            let dot = entry_dot(e, entry + 0x10, ctx + 0x70);
            let remaining = f32::from_bits(x87_store32(x87_sub(
                x87_m32(e.mem.u32(entry + 0x1c)),
                f64::from(dot),
            )));
            let collision_input = e.mem.u32(ctx + 0xc);
            if e.mem.f32(collision_input + 8) <= remaining {
                e.mem.set_f32(entry + 0x1c, remaining);
                // The contact manager word of the input (00da5670 `MOV ECX,[ESP+0x84]`).
                let fourth = e.mem.u32(ctx + 0x10);
                self.pass_entry(e, fourth);
                return;
            }
            pending = Some(remaining);
        }
        let Some(value) = pending else { return };
        e.mem.set_f32(s + 0xd0, value);
        self.fetch_body(e);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![ctx, entry, entry + 0x20, entry + 0x10, self.state],
            )
            .u32();
        self.set_size(e, entry, end);
    }

    /// Type 5 (agent data at `+0x20`): type 4 for the mirrored context (at `s + 0x180`), with the
    /// sweep records and the state's direction handled like type 3.
    fn type5(&mut self, e: &mut Engine) {
        let (s, entry, state) = (self.s, self.rb.write, self.state);
        let ctx = self.ctx();
        e.mem.set_u32(s + 0x188, 0);
        typed_call!(
            FAMILY,
            0x00da_4920,
            crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                e,
                Ptr::<()>::new(s + 0x180),
                Ptr::new(ctx)
            )
        );
        let time = e.mem.f32(entry + 0xc);
        let mut collision_input = e.mem.u32(s + 0x18c);
        let mut pending: Option<f32> = None;
        let mut update = false;
        if time == e.mem.f32(collision_input + 0x50) {
            update = true;
        } else {
            let object = e.mem.u32(collision_input + 0x60);
            if e.mem.u32(object + 0x10) != 0 {
                if e.mem.u8(s + 0x19) == 0 {
                    let transformed = e.mem.u8(s + 0x18);
                    e.mem.set_u8(s + 0x19, u8::from(transformed == 0));
                    typed_call!(FAMILY,0x00da_49b0, crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_init_input_at_time(e, Ptr::<()>::new(s + 0x180), Ptr::<()>::new(s + 0x200), Ptr::<()>::new(s + 0x2a0)));
                    let record = e.mem.u32(s + 0x184);
                    copy_words(e, record, s + 0x210, 2);
                }
                self.fetch_body(e);
                let record = e.mem.u32(ctx + 4);
                copy_words(e, record, s + 0x200, 2);
                let function = dispatcher_function(e, entry, self.dispatcher, 0x16d8);
                e.call(
                    function,
                    &args![s + 0x2a0, entry, entry + 0x20, entry + 0x10],
                );
                collision_input = e.mem.u32(s + 0x18c);
                update = true;
            } else {
                copy_float(e, collision_input + 0x54, entry + 0xc);
                clear_vec(e, entry + 0x10);
                let scaled =
                    crate::native::to_float(f64::from(e.mem.f32(object + 0x18)) * e.mem.f64(HALF));
                e.mem.set_f32(entry + 0x1c, scaled);
                pending = Some(scaled);
            }
        }
        if update {
            copy_float(e, collision_input + 0x54, entry + 0xc);
            let dot = entry_dot(e, entry + 0x10, s + 0x1f0);
            let remaining = f32::from_bits(x87_store32(x87_sub(
                x87_m32(e.mem.u32(entry + 0x1c)),
                f64::from(dot),
            )));
            let collision_input = e.mem.u32(s + 0x18c);
            if e.mem.f32(collision_input + 8) <= remaining {
                e.mem.set_f32(entry + 0x1c, remaining);
                let fourth = e.mem.u32(s + 0x190);
                self.pass_entry(e, fourth);
                return;
            }
            pending = Some(remaining);
        }
        let Some(value) = pending else { return };
        e.mem.set_f32(s + 0x1e0, value);
        self.fetch_body(e);
        copy_float(e, state + 0x3030, s + 0x10);
        let cursor = e.mem.u32(state);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![s + 0x180, entry, entry + 0x20, entry + 0x10, state],
            )
            .u32();
        self.set_size(e, entry, end);
        advance_records(e, cursor, state);
        let saved = e.mem.u32(s + 0x10);
        toggle_state(e, state, saved);
    }

    /// Type 6: the object at the entry's `+0x10` is asked (slot `0x18`) with the context's words
    /// `+0`, `+4` and `+0xc` and the state; the entry takes 0x20 bytes.
    fn type6(&mut self, e: &mut Engine) {
        let entry = self.rb.write;
        let ctx = self.ctx();
        self.fetch_body(e);
        let object = e.mem.u32(entry + 0x10);
        let (ctx0, ctx1, ctx3) = (e.mem.u32(ctx), e.mem.u32(ctx + 4), e.mem.u32(ctx + 0xc));
        e.vcall(object, 0x18, &args![ctx0, ctx1, ctx3, self.state]);
        self.rb.write = entry + 0x20;
    }

    /// Types 10 to 14: the transform shapes of the bodies are resolved (the record at `s + 0x44`
    /// is replaced by the result) and the relative transform is stored at `ctx + 0x20`.
    fn transformed(&mut self, e: &mut Engine) {
        let s = self.s;
        let ctx = self.ctx();
        self.fetch_body(e);
        e.mem.set_u8(s + 0x33, 0);
        let record = e.mem.u32(ctx + 4);
        let result = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x360),
                Ptr::new(s + 0x740),
                4u32,
                Ptr::new(s + 0x33)
            )
        )
        .addr();
        e.mem.set_u32(ctx + 4, result);
        let first = e.mem.u32(e.mem.u32(ctx) + 8);
        let second = e.mem.u32(result + 8);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(ctx + 0x20),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
    }

    /// Handles the entry at the write position by its type.
    fn dispatch(&mut self, e: &mut Engine) {
        let s = self.s;
        let mut kind = u32::from(e.mem.u8(self.rb.write));
        e.mem.set_u8(s + 0x18, 0);
        loop {
            if kind > 0xe {
                return;
            }
            match kind {
                0 | 1 => self.rb.write += 0x10,
                2 => self.type2(e),
                3 => self.type3(e),
                4 => self.type4(e),
                5 => self.type5(e),
                6 => self.type6(e),
                7..=9 => {}
                _ => {
                    self.transformed(e);
                    kind &= 0xf7;
                    e.mem.set_u8(s + 0x18, 1);
                    e.mem.set_u8(s + 0x19, 0);
                    e.mem.set_u8(s + 0x1a, 0);
                    continue;
                }
            }
            return;
        }
    }

    /// A new entry for the key (the keys list has a key the track has no entry for): the
    /// provider (slot 4 of the object at `[collision input + 0xc] + 0xc`) says whether one is
    /// wanted; it is created with the agent function at `+0x16b0` of the agent type picked from
    /// the dispatcher's table. Returns false when the entry is skipped.
    fn create(&mut self, e: &mut Engine, input: u32, keys: &mut u32) -> bool {
        let (s, entry) = (self.s, self.rb.write);
        let ctx = self.ctx();
        let collision_input = e.mem.u32(ctx + 0xc);
        let holder = e.mem.u32(collision_input + 0xc) + 0xc;
        let (input0, input1) = (e.mem.u32(input), e.mem.u32(input + 4));
        let wanted = e
            .vcall(
                holder,
                4,
                &args![
                    s + 0x67,
                    collision_input,
                    input0,
                    input1,
                    self.provider,
                    self.key
                ],
            )
            .u32();
        if e.mem.u8(wanted) == 0 {
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 4, 0xffff_ffff);
            e.mem.set_u32(entry + 8, self.key);
            e.mem.set_u8(entry + 3, 0x10);
            *keys += 4;
            return true;
        }
        if e.mem.u32(SKIP_CREATE) == 1 {
            *keys += 4;
            return false;
        }
        self.fetch_body(e);
        let ctx0 = e.mem.u32(ctx);
        let ctx0_shape = e.mem.u32(ctx0);
        e.mem.set_u8(s + 0x1b, 0);
        let record = e.mem.u32(ctx + 4);
        let result = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x360),
                Ptr::new(s + 0x740),
                4u32,
                Ptr::new(s + 0x1b)
            )
        )
        .addr();
        e.mem.set_u32(ctx + 4, result);
        let result_shape = e.mem.u32(result);
        let first = e.mem.u32(e.mem.u32(ctx) + 8);
        let second = e.mem.u32(result + 8);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(ctx + 0x20),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        e.mem.set_u32(entry + 4, 0xffff_ffff);
        e.mem.set_u32(entry + 8, self.key);
        let collision_input = e.mem.u32(ctx + 0xc);
        let index = (e.mem.u32(ctx0_shape + 0xc) << 5).wrapping_add(e.mem.u32(result_shape + 0xc));
        let table = if e.mem.u32(collision_input + 0x14) == 0 {
            0xeb0
        } else {
            0x12b0
        };
        let agent = e
            .mem
            .u8(self.dispatcher.wrapping_add(index).wrapping_add(table));
        e.mem.set_u8(entry + 1, agent);
        e.mem.set_u8(entry + 2, 0);
        e.mem.set_u32(s + 0x3a8, 0);
        let record = self.dispatcher.wrapping_add(u32::from(agent) * 0x50);
        let (mut agent_input, mut flipped) = (ctx, 0u8);
        if e.mem.u32(record + 0x16f0) == 2 {
            agent_input = s + 0x3a0;
            flipped = 1;
            typed_call!(
                FAMILY,
                0x00da_4920,
                crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                    e,
                    Ptr::<()>::new(s + 0x3a0),
                    Ptr::new(ctx)
                )
            );
        }
        let changed = e.mem.u8(s + 0x1b);
        let end = if e.mem.u32(record + 0x16d8) != 0 {
            copy_float(e, WARP_MISMATCH_TIME, entry + 0xc);
            e.mem.set_u8(entry, (flipped + 4) | changed);
            clear_vec(e, entry + 0x10);
            let function = e.mem.u32(record + 0x16b0);
            e.call(function, &args![agent_input, entry, entry + 0x20])
                .u32()
        } else {
            e.mem.set_u8(entry, (flipped + 2) | changed);
            let function = e.mem.u32(record + 0x16b0);
            e.call(function, &args![agent_input, entry, entry + 0x10])
                .u32()
        };
        e.mem.set_u8(
            entry + 3,
            (end).to_le_bytes()[0].wrapping_sub((entry).to_le_bytes()[0]),
        );
        *keys += 4;
        true
    }

    /// Reads the entry at the read position into the write position (the keys list tells which
    /// entry is wanted) and handles it.
    fn entry(&mut self, e: &mut Engine, input: u32, keys: &mut u32) {
        let ctx = self.ctx();
        let read = self.rb.read;
        let write = self.rb.write;
        if *keys == 0 {
            let size = u32::from(e.mem.u8(read + 3));
            copy_units(e, read, write, (size >> 4) as i32);
            self.key = e.mem.u32(read + 8);
            self.rb.read = read + size;
        } else {
            let wanted = e.mem.u32(*keys);
            self.key = wanted;
            let found = e.mem.u32(read + 8);
            if wanted == found {
                let size = u32::from(e.mem.u8(read + 3));
                copy_units(e, read, write, (size >> 4) as i32);
                self.rb.read = read + size;
                *keys += 4;
            } else if wanted > found {
                // An entry nobody asked for: destroyed.
                let data = if e.mem.u8(read) & 6 == 4 {
                    read + 0x20
                } else {
                    read + 0x10
                };
                self.rb.read = read + u32::from(e.mem.u8(read + 3));
                let state_word = e.mem.u32(self.state + 4);
                let function = dispatcher_function(e, read, self.dispatcher, 0x16b4);
                let fourth = e.mem.u32(ctx + 0x10);
                e.call(
                    function,
                    &args![read, data, fourth, state_word, self.dispatcher],
                );
                return;
            } else if !self.create(e, input, keys) {
                return;
            }
        }
        self.dispatch(e);
    }
}

fn clear_vec(e: &mut Engine, at: u32) {
    for word in 0..4 {
        e.mem.set_u32(at + 4 * word, 0);
    }
}
impl Many {
    /// The context copy at `s + 0x90`.
    fn ctx(&self) -> u32 {
        self.s + 0x90
    }

    /// Fetches the bodies for the entry's two keys when they differ from the cached ones
    /// (provider `a`'s buffer is at `s + 0x7a0`, provider `b`'s at `s + 0x5a0`).
    fn refresh(&mut self, e: &mut Engine) {
        let s = self.s;
        if e.mem.u32(s + 0x24) != self.key1 {
            e.mem.set_u32(s + 0x24, self.key1);
            let body = e
                .vcall(self.provider_a, 0x14, &args![self.key1, s + 0x7a0])
                .u32();
            e.mem.set_u32(s + 0x4c, body);
            e.mem.set_u32(s + 0x50, self.key1);
        }
        if e.mem.u32(s + 0x20) != self.key0 {
            e.mem.set_u32(s + 0x20, self.key0);
            let body = e
                .vcall(self.provider_b, 0x14, &args![self.key0, s + 0x5a0])
                .u32();
            e.mem.set_u32(s + 0x5c, body);
            e.mem.set_u32(s + 0x60, self.key0);
        }
    }

    /// Records where the agent function that returned `end` left off in the entry's size byte.
    fn set_size(&mut self, e: &mut Engine, entry: u32, end: u32) {
        self.rb.write = end;
        e.mem.set_u8(
            entry + 3,
            (end).to_le_bytes()[0].wrapping_sub((entry).to_le_bytes()[0]),
        );
    }

    /// Type 2: see [`One::type2`].
    fn type2(&mut self, e: &mut Engine) {
        let entry = self.rb.write;
        self.refresh(e);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![self.ctx(), entry, entry + 0x10, 0u32, self.state],
            )
            .u32();
        self.set_size(e, entry, end);
    }

    /// Type 3: see [`One::type3`] (the mirrored context is at `s + 0x4a0`).
    fn type3(&mut self, e: &mut Engine) {
        let (s, entry, state) = (self.s, self.rb.write, self.state);
        e.mem.set_u32(s + 0x4a8, 0);
        typed_call!(
            FAMILY,
            0x00da_4920,
            crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                e,
                Ptr::<()>::new(s + 0x4a0),
                Ptr::<()>::new(self.ctx())
            )
        );
        self.refresh(e);
        copy_float(e, state + 0x3030, s + 0x14);
        let cursor = e.mem.u32(state);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![s + 0x4a0, entry, entry + 0x10, 0u32, state],
            )
            .u32();
        self.set_size(e, entry, end);
        advance_records(e, cursor, state);
        let saved = e.mem.u32(s + 0x14);
        toggle_state(e, state, saved);
    }

    /// The entry is complete: see [`One::pass_entry`].
    fn pass_entry(&mut self, e: &mut Engine, fourth: u32) {
        let entry = self.rb.write;
        if e.mem.u8(entry + 2) == 0 {
            self.rb.write = entry + u32::from(e.mem.u8(entry + 3));
            self.rb.count += 1;
        } else {
            let state_word = e.mem.u32(self.state + 4);
            let function = dispatcher_function(e, entry, self.dispatcher, 0x16b8);
            let end = e
                .call(function, &args![entry, entry + 0x20, fourth, state_word])
                .u32();
            self.rb.count += 1;
            self.set_size(e, entry, end);
        }
    }

    /// Type 4: see [`One::type4`].
    fn type4(&mut self, e: &mut Engine) {
        let (s, entry) = (self.s, self.rb.write);
        let ctx = self.ctx();
        let mut collision_input = e.mem.u32(ctx + 0xc);
        let time = e.mem.f32(entry + 0xc);
        let mut pending: Option<f32> = None;
        let mut update = false;
        if time == e.mem.f32(collision_input + 0x50) {
            update = true;
        } else if e.mem.f32(collision_input + 0x54) <= time {
            let step = crate::native::to_float(
                f64::from(time) - f64::from(e.mem.f32(collision_input + 0x54)),
            );
            let x = e.mem.u32(e.mem.u32(ctx) + 8);
            let y = e.mem.u32(e.mem.u32(ctx + 4) + 8);
            let vector = swept_offset(e, x, y, step);
            store_vec(e, s + 0x110, vector);
            update = true;
        } else {
            let object = e.mem.u32(collision_input + 0x60);
            if e.mem.u32(object + 0x10) == 0 {
                copy_float(e, collision_input + 0x54, entry + 0xc);
                clear_vec(e, entry + 0x10);
                let scaled =
                    crate::native::to_float(f64::from(e.mem.f32(object + 0x18)) * e.mem.f64(TENTH));
                e.mem.set_f32(entry + 0x1c, scaled);
                pending = Some(scaled);
            } else {
                if e.mem.u8(s + 0x2d) == 0 {
                    let transformed = e.mem.u8(s + 0x2e);
                    e.mem.set_u8(s + 0x2d, u8::from(transformed == 0));
                    typed_call!(FAMILY,0x00da_49b0, crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_init_input_at_time(e, Ptr::new(ctx), Ptr::<()>::new(s + 0x3c0), Ptr::<()>::new(s + 0x360)));
                }
                self.refresh(e);
                let (first, second) = (e.mem.u32(ctx + 4), e.mem.u32(ctx));
                copy_words(e, first, s + 0x3d0, 2);
                copy_words(e, second, s + 0x3c0, 2);
                let function = dispatcher_function(e, entry, self.dispatcher, 0x16d8);
                e.call(
                    function,
                    &args![s + 0x360, entry, entry + 0x20, entry + 0x10],
                );
                collision_input = e.mem.u32(ctx + 0xc);
                update = true;
            }
        }
        if update {
            copy_float(e, collision_input + 0x54, entry + 0xc);
            let dot = entry_dot(e, entry + 0x10, s + 0x100);
            let remaining = f32::from_bits(x87_store32(x87_sub(
                x87_m32(e.mem.u32(entry + 0x1c)),
                f64::from(dot),
            )));
            let collision_input = e.mem.u32(ctx + 0xc);
            if e.mem.f32(collision_input + 8) <= remaining {
                e.mem.set_f32(entry + 0x1c, remaining);
                // The contact manager word of the input (00da5670 `MOV ECX,[ESP+0x84]`).
                let fourth = e.mem.u32(ctx + 0x10);
                self.pass_entry(e, fourth);
                return;
            }
            pending = Some(remaining);
        }
        let Some(value) = pending else { return };
        e.mem.set_f32(s + 0xf0, value);
        self.refresh(e);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![ctx, entry, entry + 0x20, entry + 0x10, self.state],
            )
            .u32();
        self.set_size(e, entry, end);
    }

    /// Type 5: see [`One::type5`] (the mirrored context is at `s + 0x120`).
    fn type5(&mut self, e: &mut Engine) {
        let (s, entry, state) = (self.s, self.rb.write, self.state);
        let ctx = self.ctx();
        e.mem.set_u32(s + 0x128, 0);
        typed_call!(
            FAMILY,
            0x00da_4920,
            crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                e,
                Ptr::<()>::new(s + 0x120),
                Ptr::new(ctx)
            )
        );
        let time = e.mem.f32(entry + 0xc);
        let mut collision_input = e.mem.u32(s + 0x12c);
        let mut pending: Option<f32> = None;
        let mut update = false;
        if time == e.mem.f32(collision_input + 0x50) {
            update = true;
        } else {
            let object = e.mem.u32(collision_input + 0x60);
            if e.mem.u32(object + 0x10) != 0 {
                if e.mem.u8(s + 0x2f) == 0 {
                    let transformed = e.mem.u8(s + 0x2e);
                    e.mem.set_u8(s + 0x2f, u8::from(transformed == 0));
                    typed_call!(FAMILY,0x00da_49b0, crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_init_input_at_time(e, Ptr::<()>::new(s + 0x120), Ptr::<()>::new(s + 0x220), Ptr::<()>::new(s + 0x300)));
                    let record = e.mem.u32(s + 0x124);
                    copy_words(e, record, s + 0x230, 2);
                }
                self.refresh(e);
                let (first, second) = (e.mem.u32(ctx + 4), e.mem.u32(ctx));
                copy_words(e, first, s + 0x220, 2);
                copy_words(e, second, s + 0x230, 2);
                let function = dispatcher_function(e, entry, self.dispatcher, 0x16d8);
                e.call(
                    function,
                    &args![s + 0x300, entry, entry + 0x20, entry + 0x10],
                );
                collision_input = e.mem.u32(s + 0x12c);
                update = true;
            } else {
                copy_float(e, collision_input + 0x54, entry + 0xc);
                clear_vec(e, entry + 0x10);
                let scaled =
                    crate::native::to_float(f64::from(e.mem.f32(object + 0x18)) * e.mem.f64(HALF));
                e.mem.set_f32(entry + 0x1c, scaled);
                pending = Some(scaled);
            }
        }
        if update {
            copy_float(e, collision_input + 0x54, entry + 0xc);
            let dot = entry_dot(e, entry + 0x10, s + 0x190);
            let remaining = f32::from_bits(x87_store32(x87_sub(
                x87_m32(e.mem.u32(entry + 0x1c)),
                f64::from(dot),
            )));
            let collision_input = e.mem.u32(s + 0x12c);
            if e.mem.f32(collision_input + 8) <= remaining {
                e.mem.set_f32(entry + 0x1c, remaining);
                let fourth = e.mem.u32(s + 0x130);
                self.pass_entry(e, fourth);
                return;
            }
            pending = Some(remaining);
        }
        let Some(value) = pending else { return };
        e.mem.set_f32(s + 0x180, value);
        self.refresh(e);
        copy_float(e, state + 0x3030, s + 0x18);
        let cursor = e.mem.u32(state);
        let function = dispatcher_function(e, entry, self.dispatcher, 0x16dc);
        let end = e
            .call(
                function,
                &args![s + 0x120, entry, entry + 0x20, entry + 0x10, state],
            )
            .u32();
        self.set_size(e, entry, end);
        advance_records(e, cursor, state);
        let saved = e.mem.u32(s + 0x18);
        toggle_state(e, state, saved);
    }

    /// Type 6: see [`One::type6`].
    fn type6(&mut self, e: &mut Engine) {
        let entry = self.rb.write;
        let ctx = self.ctx();
        self.refresh(e);
        let object = e.mem.u32(entry + 0x10);
        let (ctx0, ctx1, ctx3) = (e.mem.u32(ctx), e.mem.u32(ctx + 4), e.mem.u32(ctx + 0xc));
        e.vcall(object, 0x18, &args![ctx0, ctx1, ctx3, self.state]);
        self.rb.write = entry + 0x20;
    }

    /// Types 10 to 14: the transform shapes of both bodies are resolved (the records the
    /// context points at are replaced by the results) and the relative transform is stored at
    /// `ctx + 0x20`.
    fn transformed(&mut self, e: &mut Engine) {
        let s = self.s;
        let ctx = self.ctx();
        self.refresh(e);
        e.mem.set_u8(s + 0x37, 0);
        let record = e.mem.u32(ctx + 4);
        let result_a = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x460),
                Ptr::new(s + 0x9a0),
                4u32,
                Ptr::new(s + 0x37)
            )
        )
        .addr();
        e.mem.set_u32(ctx + 4, result_a);
        let record = e.mem.u32(ctx);
        let result_b = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x2c0),
                Ptr::new(s + 0xc60),
                4u32,
                Ptr::new(s + 0x37)
            )
        )
        .addr();
        e.mem.set_u32(ctx, result_b);
        let first = e.mem.u32(result_b + 8);
        let second = e.mem.u32(e.mem.u32(ctx + 4) + 8);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(ctx + 0x20),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
    }

    /// Handles the entry at the write position by its type.
    fn dispatch(&mut self, e: &mut Engine) {
        let s = self.s;
        let mut kind = u32::from(e.mem.u8(self.rb.write));
        e.mem.set_u8(s + 0x2e, 0);
        loop {
            if kind > 0xe {
                return;
            }
            match kind {
                0 | 1 => self.rb.write += 0x10,
                2 => self.type2(e),
                3 => self.type3(e),
                4 => self.type4(e),
                5 => self.type5(e),
                6 => self.type6(e),
                7..=9 => {}
                _ => {
                    self.transformed(e);
                    kind &= 0xf7;
                    e.mem.set_u8(s + 0x2e, 1);
                    e.mem.set_u8(s + 0x2f, 0);
                    e.mem.set_u8(s + 0x2d, 0);
                    continue;
                }
            }
            return;
        }
    }

    /// A new entry for the key pair: see [`One::create`] (slot 0 of the object is asked with
    /// both providers and both keys). Returns false when the entry is skipped.
    fn create(&mut self, e: &mut Engine, input: u32, keys: &mut u32) -> bool {
        let (s, entry) = (self.s, self.rb.write);
        let ctx = self.ctx();
        let collision_input = e.mem.u32(ctx + 0xc);
        let holder = e.mem.u32(collision_input + 0xc) + 0xc;
        let (input0, input1) = (e.mem.u32(input), e.mem.u32(input + 4));
        let wanted = e
            .vcall(
                holder,
                0,
                &args![
                    s + 0x8b,
                    collision_input,
                    input0,
                    input1,
                    self.provider_b,
                    self.provider_a,
                    self.key0,
                    self.key1
                ],
            )
            .u32();
        if e.mem.u8(wanted) == 0 {
            e.mem.set_u32(entry, 0);
            e.mem.set_u32(entry + 8, self.key1);
            e.mem.set_u32(entry + 4, self.key0);
            e.mem.set_u8(entry + 3, 0x10);
            *keys += 8;
            return true;
        }
        if e.mem.u32(SKIP_CREATE) == 1 {
            *keys += 8;
            return false;
        }
        self.refresh(e);
        e.mem.set_u8(s + 0x1f, 0);
        let record = e.mem.u32(ctx + 4);
        let result_a = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x460),
                Ptr::new(s + 0x9a0),
                4u32,
                Ptr::new(s + 0x1f)
            )
        )
        .addr();
        e.mem.set_u32(ctx + 4, result_a);
        let shape_a = e.mem.u32(result_a);
        let record = e.mem.u32(ctx);
        let result_b = typed_call!(
            FAMILY,
            0x00cf_e1d0,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_machine_process_transformed_shapes(
                e,
                Ptr::new(record),
                Ptr::new(s + 0x2c0),
                Ptr::new(s + 0xc60),
                4u32,
                Ptr::new(s + 0x1f)
            )
        )
        .addr();
        e.mem.set_u32(ctx, result_b);
        let shape_b = e.mem.u32(result_b);
        let first = e.mem.u32(result_b + 8);
        let second = e.mem.u32(e.mem.u32(ctx + 4) + 8);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(ctx + 0x20),
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        e.mem.set_u32(entry + 8, self.key1);
        e.mem.set_u32(entry + 4, self.key0);
        let collision_input = e.mem.u32(ctx + 0xc);
        let index = (e.mem.u32(shape_b + 0xc) << 5).wrapping_add(e.mem.u32(shape_a + 0xc));
        let table = if e.mem.u32(collision_input + 0x14) == 0 {
            0xeb0
        } else {
            0x12b0
        };
        let agent = e
            .mem
            .u8(self.dispatcher.wrapping_add(index).wrapping_add(table));
        e.mem.set_u8(entry + 1, agent);
        e.mem.set_u8(entry + 2, 0);
        e.mem.set_u32(s + 0x528, 0);
        let record = self.dispatcher.wrapping_add(u32::from(agent) * 0x50);
        let (mut agent_input, mut flipped) = (ctx, 0u8);
        if e.mem.u32(record + 0x16f0) == 2 {
            agent_input = s + 0x520;
            flipped = 1;
            typed_call!(
                FAMILY,
                0x00da_4920,
                crate::havok::dispatch_ops::hkpagent1nmachineprocess::hk_agent1n_machine_flip_input(
                    e,
                    Ptr::<()>::new(s + 0x520),
                    Ptr::new(ctx)
                )
            );
        }
        let changed = e.mem.u8(s + 0x1f);
        let end = if e.mem.u32(record + 0x16d8) != 0 {
            copy_float(e, WARP_MISMATCH_TIME, entry + 0xc);
            e.mem.set_u8(entry, (flipped + 4) | changed);
            clear_vec(e, entry + 0x10);
            let function = e.mem.u32(record + 0x16b0);
            e.call(function, &args![agent_input, entry, entry + 0x20])
                .u32()
        } else {
            e.mem.set_u8(entry, (flipped + 2) | changed);
            let function = e.mem.u32(record + 0x16b0);
            e.call(function, &args![agent_input, entry, entry + 0x10])
                .u32()
        };
        e.mem.set_u8(
            entry + 3,
            (end).to_le_bytes()[0].wrapping_sub((entry).to_le_bytes()[0]),
        );
        *keys += 8;
        true
    }

    /// Reads the entry at the read position into the write position (the keys list tells which
    /// entry is wanted) and handles it.
    fn entry(&mut self, e: &mut Engine, input: u32, keys: &mut u32) {
        let ctx = self.ctx();
        let read = self.rb.read;
        let write = self.rb.write;
        if *keys == 0 {
            let size = u32::from(e.mem.u8(read + 3));
            copy_units(e, read, write, (size >> 4) as i32);
            self.key0 = e.mem.u32(read + 4);
            self.key1 = e.mem.u32(read + 8);
            self.rb.read = read + size;
        } else {
            self.key0 = e.mem.u32(*keys);
            self.key1 = e.mem.u32(*keys + 4);
            let found0 = e.mem.u32(read + 4);
            let found1 = e.mem.u32(read + 8);
            if self.key1 == found1 && self.key0 == found0 {
                let size = u32::from(e.mem.u8(read + 3));
                copy_units(e, read, write, (size >> 4) as i32);
                self.rb.read = read + size;
                *keys += 8;
            } else if self.key1 > found1 || (self.key1 == found1 && self.key0 > found0) {
                // An entry nobody asked for: destroyed.
                let data = if e.mem.u8(read) & 6 == 4 {
                    read + 0x20
                } else {
                    read + 0x10
                };
                self.rb.read = read + u32::from(e.mem.u8(read + 3));
                let state_word = e.mem.u32(self.state + 4);
                let function = dispatcher_function(e, read, self.dispatcher, 0x16b4);
                let fourth = e.mem.u32(ctx + 0x10);
                e.call(
                    function,
                    &args![read, data, fourth, state_word, self.dispatcher],
                );
                return;
            } else if !self.create(e, input, keys) {
                return;
            }
        }
        self.dispatch(e);
    }
}
