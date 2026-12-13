use engine_core::prelude::*;
const ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
const NAME_SECTOR: u32 = 0x010d_3ffc;
const SECTOR_SIZE: u32 = 0x200;
fn add_contact_manager(e: &mut Engine, collector: u32, entry: u32) {
    let manager = e.mem.u32(entry + 8);
    e.vcall(collector, 0xc, &args![NAME_CONTACT_MGR, manager, 0u32]);
}
fn call_agent_function(e: &mut Engine, holder: u32, entry: u32, offset: u32, collector: u32) {
    let function = agent_function(e, holder, entry);
    if function != 0 {
        e.call(
            function,
            &args![entry, entry.wrapping_add(offset), holder, collector],
        );
    }
}
const NAME_CONTACT_MGR: u32 = 0x010d_3ff0;
fn agent_function(e: &Engine, dispatcher_holder: u32, entry: u32) -> u32 {
    let dispatcher = e.mem.u32(dispatcher_holder);
    let record = u32::from(e.mem.u8(entry + 1)).wrapping_mul(AGENT_STRIDE);
    e.mem.u32(
        dispatcher
            .wrapping_add(record)
            .wrapping_add(AGENT_FUNCTION_TABLE),
    )
}
const AGENT_FUNCTION_TABLE: u32 = 0x16cc;
const AGENT_STRIDE: u32 = 0x50;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const NAME_SECTOR_PTRS: u32 = 0x010c_e828;
const NAME_SECTORS: u32 = 0x010d_4004;
// Typed from 00d97130
pub fn hkp_agent_machine_util_calc_nn_statistics(
    e: &mut Engine,
    machine: u32,
    dispatcher_holder: u32,
    collector: u32,
) {
    let mut index = 0i32;
    if e.mem.i32(machine + 8) > 0 {
        loop {
            let sectors = e.mem.u32(machine + 4);
            let sector = e
                .mem
                .u32(sectors.wrapping_add((index as u32).wrapping_mul(4)));
            index += 1;
            let used = if index == e.mem.i32(machine + 8) {
                e.mem.u32(machine)
            } else {
                SECTOR_SIZE
            };
            e.call(
                ADD_NORMAL_CHUNK,
                &args![collector, NAME_SECTOR, sector, used, SECTOR_SIZE],
            );
            if index >= e.mem.i32(machine + 8) {
                break;
            }
        }
    }
    index = 0;
    if e.mem.i32(machine + 8) > 0 {
        loop {
            let sectors = e.mem.u32(machine + 4);
            let sector = e
                .mem
                .u32(sectors.wrapping_add((index as u32).wrapping_mul(4)));
            index += 1;
            let end = if index == e.mem.i32(machine + 8) {
                e.mem.u32(machine).wrapping_add(sector)
            } else {
                sector.wrapping_add(SECTOR_SIZE)
            };
            let mut entry = sector;
            while entry < end {
                let extra = match e.mem.u8(entry) {
                    2 | 6 | 10 | 14 => Some(0x20),
                    4 | 12 => Some(0x30),
                    _ => None,
                };
                if let Some(offset) = extra {
                    call_agent_function(e, dispatcher_holder, entry, offset, collector);
                    add_contact_manager(e, collector, entry);
                }
                entry = entry.wrapping_add(u32::from(e.mem.u8(entry + 3)));
            }
            if index >= e.mem.i32(machine + 8) {
                break;
            }
        }
    }
}

// Typed from 00d97250
pub fn hkp_agent_machine_util_calc_1n_statistics(
    e: &mut Engine,
    machine: u32,
    dispatcher_holder: u32,
    collector: u32,
) {
    let capacity_word = e.mem.u32(machine + 8);
    if (capacity_word as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(machine);
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(4);
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        let data = e.mem.u32(machine);
        let listed = e.mem.u32(machine + 4).wrapping_mul(4);
        e.vcall(
            collector,
            0x14,
            &args![3u32, NAME_SECTOR_PTRS, data, listed, allocated],
        );
    }
    let mut offset = 0u32;
    loop {
        let sectors = e.mem.u32(machine);
        let sector = e.mem.u32(sectors.wrapping_add(offset));
        let used = e.mem.u32(sector);
        let end = used.wrapping_add(sector).wrapping_add(0x10);
        let mut entry = sector + 0x10;
        e.call(
            ADD_NORMAL_CHUNK,
            &args![
                collector,
                NAME_SECTOR,
                sector,
                used.wrapping_add(0x10),
                SECTOR_SIZE
            ],
        );
        offset += 4;
        loop {
            match e.mem.u8(entry) {
                0 => {}
                1 => return,
                kind @ (2 | 3 | 4 | 5 | 6 | 10 | 11 | 12 | 13 | 14) => {
                    let extra = if matches!(kind, 4 | 5 | 12 | 13) {
                        0x20
                    } else {
                        0x10
                    };
                    call_agent_function(e, dispatcher_holder, entry, extra, collector);
                }
                kind => panic!(
                    "{entry:#010x}: entry type {kind} never advances, the exe loops forever (00d97250)"
                ),
            }
            entry = entry.wrapping_add(u32::from(e.mem.u8(entry + 3)));
            if entry >= end {
                break;
            }
        }
    }
}

// Typed from 00d97360
pub fn hkp_agent_machine_util_calc_nn_statistics_contact_mgrs_only(
    e: &mut Engine,
    machine: u32,
    collector: u32,
) {
    let capacity_word = e.mem.u32(machine + 0xc);
    if (capacity_word as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.mem.u32(machine + 4);
        let bytes = (capacity_word & 0x3fff_ffff).wrapping_mul(4);
        let allocated = e.call(GET_ALLOCATED_SIZE, &args![data, bytes]).u32();
        let data = e.mem.u32(machine + 4);
        let listed = e.mem.u32(machine + 8).wrapping_mul(4);
        e.vcall(
            collector,
            0x14,
            &args![3u32, NAME_SECTORS, data, listed, allocated],
        );
    }
    let mut index = 0i32;
    if e.mem.i32(machine + 8) > 0 {
        loop {
            let sectors = e.mem.u32(machine + 4);
            let sector = e
                .mem
                .u32(sectors.wrapping_add((index as u32).wrapping_mul(4)));
            index += 1;
            let end = if index == e.mem.i32(machine + 8) {
                e.mem.u32(machine).wrapping_add(sector)
            } else {
                sector.wrapping_add(SECTOR_SIZE)
            };
            let mut entry = sector;
            while entry < end {
                if matches!(e.mem.u8(entry), 2 | 4 | 6 | 10 | 12 | 14) {
                    add_contact_manager(e, collector, entry);
                }
                entry = entry.wrapping_add(u32::from(e.mem.u8(entry + 3)));
            }
            if index >= e.mem.i32(machine + 8) {
                break;
            }
        }
    }
}
