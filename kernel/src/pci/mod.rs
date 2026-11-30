mod device;
mod scan;

use core::ops::ControlFlow;

use crate::utils::{sync::Once, vecarr::VecArr};

pub use device::Device;
pub static DEVICES: Once<VecArr<Device, 32>> = Once::new();
pub fn init() {
    let devices = {
        let mut devices = VecArr::new(|_| Device::new(0, 0, 0));

        let _ = scan::scan_all_bus(|device| {
            if devices.push(device).is_err() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        devices
    };

    DEVICES
        .try_init(devices)
        .map_err(|_| ())
        .expect("pci devices already initialized")
}
