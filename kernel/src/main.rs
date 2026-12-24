#![no_main]
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(allocator_ext)]

extern crate alloc;

use crate::{
    interrupt::event::Event,
    memory::Stack,
    message::{Message, pop_msg_with_wait},
    pci::DEVICES,
    timer::manager::{Timer, TimerManager},
};
use core::time::Duration;

mod acpi;
mod asm;
mod graphic;
mod interrupt;
mod memory;
mod message;
mod panic;
mod pci;
mod task;
mod timer;
mod utils;
pub mod xhc;

static mut KERNEL_STACK: Stack<1024> = Stack::UNINIT;

// assert entrypoint type
const _: shared::KernelEntryPoint = _start;

#[unsafe(no_mangle)]
extern "sysv64" fn _start(options: &shared::KernelEntrypointOptions) -> ! {
    let shared::KernelEntrypointOptions {
        frame_buffer,
        memory_map,
        image,
        table,
        rsdp,
    } = options.clone();

    unsafe {
        graphic::screen::init_screen(frame_buffer);
        uefi::boot::set_image_handle(image);
        uefi::table::set_system_table(table.as_ptr());
        acpi::init(rsdp);
    }
    memory::uefi_mmap::init(memory_map);

    let stack_pointer = Stack::top(&raw mut KERNEL_STACK);

    unsafe {
        core::arch::asm!(
            "mov rsp, {0}
            call main",
            in(reg) stack_pointer
        );
    }
    unreachable!()
}

#[unsafe(no_mangle)]
extern "sysv64" fn main() -> ! {
    memory::init();
    pci::init();
    interrupt::init();
    timer::init();
    xhc::init();

    println!(
        "timer: {}tick/s",
        timer::sync_tick_per_sec(Duration::from_millis(100))
    );

    let opts = &graphic::screen::OPTIONS;

    println!(
        "screen: {}x{} {:?}",
        opts.horizontal_resolution, opts.vertical_resolution, opts.pixel_format
    );

    for device in DEVICES.as_slice().iter() {
        println!("{device:?}");
    }

    let mut manager = TimerManager::new();
    manager.add(Timer::from_duration(Duration::from_secs(10), 0));
    manager.add(Timer::from_duration(Duration::from_secs(1), 0));
    manager.add(Timer::from_duration(Duration::from_secs(2), 0));

    loop {
        match pop_msg_with_wait() {
            Message::IrqEvent(ev) => match ev {
                Event::Xhci => {
                    xhc::poll_xhc();
                }
                Event::Timer => {
                    manager.handle_tick(|timer| {
                        println!("timeout {}", timer.data());
                    });
                }
            },
        }
    }
}
