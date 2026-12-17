use crate::{
    asm::get_cr3,
    memory::{KERNEL_CS, KERNEL_SS},
    screen::{Color, SCREEN},
    task::context::{Context, restore_context, switch_context},
};
use core::fmt::Write;

mod context;

pub type TaskFn = extern "sysv64" fn(u64, u64) -> !;

static mut A_CTX: Context = unsafe { core::mem::zeroed() };
static mut B_CTX: Context = unsafe { core::mem::zeroed() };

extern "sysv64" fn task_a(task_id: u64, data: u64) -> ! {
    crate::println!("task_a #{task_id} data: {data}");
    let mut count = 0u64;
    loop {
        count += 1;
        SCREEN.draw_rect(600, 200, 100, 100, Color::WHITE);
        SCREEN
            .str_writer(600, 200, Color::BLACK)
            .write_fmt(format_args!("TaskA {count}"))
            .unwrap();
        for _ in 0..100000 {
            core::hint::spin_loop();
        }
        unsafe {
            switch_context(&raw const B_CTX, &raw mut A_CTX);
        }
    }
}

extern "sysv64" fn task_b(task_id: u64, data: u64) -> ! {
    crate::println!("task_b #{task_id} data: {data}");
    let mut count = 0u64;
    loop {
        count += 1;
        SCREEN.draw_rect(200, 600, 100, 100, Color::WHITE);
        SCREEN
            .str_writer(200, 600, Color::BLACK)
            .write_fmt(format_args!("TaskB {count}"))
            .unwrap();
        for _ in 0..100000 {
            core::hint::spin_loop();
        }
        unsafe {
            switch_context(&raw const A_CTX, &raw mut B_CTX);
        }
    }
}

fn make_ctx(f: TaskFn, arg1: u64, arg2: u64, rsp: *mut u8) -> Context {
    let mut ctx = Context {
        rip: f as *const () as u64,
        rdi: arg1,
        rsi: arg2,
        cr3: get_cr3(),
        rflags: 0x202,
        cs: KERNEL_CS as u64,
        ss: KERNEL_SS as u64,
        rsp: rsp.addr() as u64,
        ..Context::ZERO
    };
    ctx.fxsave_area[24] = 0x80;
    ctx.fxsave_area[25] = 0x1F;
    ctx
}

pub fn init_task() -> ! {
    let mut stack_a = alloc::vec![0u128; 128];
    let mut stack_b = alloc::vec![0u128; 128];
    let ctx_a = make_ctx(task_a, 0, 42, unsafe {
        stack_a
            .as_mut_ptr()
            .add(stack_a.len())
            .cast::<u8>()
            .byte_sub(8)
    });
    let ctx_b = make_ctx(task_b, 1, 42, unsafe {
        stack_b
            .as_mut_ptr()
            .add(stack_a.len())
            .cast::<u8>()
            .byte_sub(8)
    });
    unsafe {
        A_CTX = ctx_a;
        B_CTX = ctx_b;
    }
    unsafe {
        restore_context(&raw const A_CTX);
    }
}
