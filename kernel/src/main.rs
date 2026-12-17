#![no_main]
#![no_std]
#![feature(abi_x86_interrupt)]
#![feature(allocator_ext)]

extern crate alloc;

use crate::{
    pci::DEVICES,
    screen::{Color, SCREEN},
};

mod asm;
mod console;
mod interrupt;
mod memory;
mod panic;
mod pci;
mod screen;
mod task;
mod utils;
pub mod xhc;

// mainに直接置いてるとキモいので然るべきときが来たら別の場所に移動してください
#[repr(C, align(16))]
struct Stack([u8; 1048576]);
static mut KERNEL_STACK: Stack = Stack([0; 1048576]);

// assert entrypoint type
const _: shared::KernelEntryPoint = _start;

#[unsafe(no_mangle)]
extern "sysv64" fn _start(options: &shared::KernelEntrypointOptions) -> ! {
    let shared::KernelEntrypointOptions {
        frame_buffer,
        memory_map,
        image,
        table,
    } = options.clone();

    unsafe {
        screen::assume_init_screen(frame_buffer);
        uefi::boot::set_image_handle(image);
        uefi::table::set_system_table(table.as_ptr());
    }
    memory::uefi_mmap::init(memory_map);

    SCREEN.draw_rect(0, 0, SCREEN.width, SCREEN.height, Color::WHITE);

    let stack_pointer = (&raw const KERNEL_STACK).addr() + size_of::<Stack>();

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
    xhc::init();
    interrupt::init();

    let width = SCREEN.width;
    let height = SCREEN.height;

    println!("screen: {width}x{height} {:?}", SCREEN.pixel_format);

    for device in DEVICES.as_slice().iter() {
        println!("{device:?}");
    }

    task::init_task();
}
