// This is some boilerplate that all Rust UEFI applications will need. no_main is needed because
// the UEFI application entry point is different from the standard Rust main function. no_std is
// needed to turn off the std library; the core and alloc crates can still be used.
#![no_main]
#![no_std]

// module is intended to be glob-imported, and exports a number of commonly-used macros, modules,
// and types.
//
// The log crate is a popular logging facade that allows libraries and applications to log messages
// without being tied to a specific logging implementation. Here, we use it to log messages to the
// UEFI console.
use log::{error, info};
use uefi::{boot::MemoryType, mem::memory_map::MemoryMap, prelude::*};

// TODO: Write some documentation about the panic handler, why it is needed, what it does, and why
// it needs to be defined when no_std is used. Also not that a handler in implemented as part of
// the uefi create if the panic_handler feature is enabled.
//
// use core::panic::PanicInfo;

// // https://doc.rust-lang.org/nomicon/panic-handler.html
// #[panic_handler]
// fn panic(_info: &PanicInfo) -> ! {
//     loop {}
// }

// The main function in a UEFI application takes no arguments and returns a Status, which is
// essentially a numeric error (or success) code defined by UEFI. The main function must be marked
// with the #[entry] macro.
#[entry]
fn main() -> Status {
    // In order to use any of the services (input, output, etc...), they need to be manually
    // initialized by the UEFI program.
    uefi::helpers::init().expect("Failed to initialize helpers");

    display_system_info();
    display_graphics_info();
    display_config_table();
    display_memory_info();

    // Pause for 10 seconds
    boot::stall(10_000_000);

    // Tell the UEFI firmware we exited without error
    Status::SUCCESS
}

fn display_system_info() {
    info!("=== System Information ===");

    // Basic system info
    let revision = system::uefi_revision();
    info!("UEFI revision: {}.{}", revision.major(), revision.minor());

    let image_handle = boot::image_handle();
    info!("Image handle: {:#018x}", image_handle.as_ptr() as usize);

    // Get firmware info
    let firmware_revision = system::firmware_revision();
    info!("Firmware revision: {}", firmware_revision);

    // Get firmware vendor using callback pattern
    system::with_config_table(|config_table| {
        config_table.iter().for_each(|table| {
            let guid = table.guid;
            info!("Config Table - GUID: {:?}", guid);
        });
    })
}

fn display_graphics_info() {
    info!("=== Graphics Information ===");
}

fn display_config_table() {
    info!("=== Configuration Table ===");

    system::with_config_table(|config_table| {
        info!("Configuration table entries: {}", config_table.len());

        for (i, entry) in config_table.iter().enumerate().take(10) {
            // Show first 10 entries
            info!(
                "  Entry {}: GUID: {:?}, Address: {:#018x}",
                i, entry.guid, entry.address as usize
            );

            // Check for known GUIDs
            match entry.guid {
                uefi::table::cfg::ACPI2_GUID => info!("    -> ACPI 2.0 Tables"),
                uefi::table::cfg::ACPI_GUID => info!("    -> ACPI 1.0 Tables"),
                uefi::table::cfg::SMBIOS_GUID => info!("    -> SMBIOS Tables"),
                uefi::table::cfg::SMBIOS3_GUID => info!("    -> SMBIOS 3.0 Tables"),
                _ => info!("    -> Unknown table type"),
            }
        }

        if config_table.len() > 10 {
            info!("... and {} more entries", config_table.len() - 10);
        }
    })
}

fn display_memory_info() {
    info!("=== Memory Information ===");

    match boot::memory_map(MemoryType::LOADER_DATA) {
        Ok(memory_map) => {
            let num_entries = memory_map.entries().count();
            info!("Memory map entries: {}", num_entries);

            // Display first few memory regions
            for (i, descriptor) in memory_map.entries().enumerate().take(5) {
                info!(
                    "Memory region {}: {:?} - Start: {:#018x}, Pages: {}",
                    i, descriptor.ty, descriptor.phys_start, descriptor.page_count
                );
            }

            if num_entries > 5 {
                info!("... and {} more entries", num_entries - 5);
            }
        }
        Err(e) => error!("Failed to get memory map: {:?}", e),
    }
}

fn _load_kernel() -> Result<u8, Status> {
    info!("=== Loading Kernel ===");

    // Get image handle to access the loaded image protocol
    let image_handle = boot::image_handle();

    // Open the loaded image protocol to get device handle
    let loaded_image =
        boot::open_protocol_exclusive::<uefi::proto::loaded_image::LoadedImage>(image_handle)
            .map_err(|e| {
                error!("Failed to open loaded image protocol: {:?}", e);
                Status::LOAD_ERROR
            })?;

    let _device_handle = loaded_image.device().ok_or_else(|| {
        error!("No device handle found");
        Status::LOAD_ERROR
    })?;

    Ok(0)
}
