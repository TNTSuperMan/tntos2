use crate::utils::once::Once;
use core::ops::ControlFlow;

mod device;
pub mod msi;
mod scan;
pub use device::Device;

pub static DEVICES: Once<alloc::vec::Vec<Device>> = Once::new();
pub fn init() {
    let mut devices = alloc::vec![];
    let _ = scan::scan_all_bus::<!>(|device| {
        devices.push(device);
        ControlFlow::Continue(())
    });
    Once::init(&DEVICES, devices)
}
