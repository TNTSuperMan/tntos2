use super::Device;
use crate::pci::msi::capability::MsiCapability;

mod capability;

#[allow(unused)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TriggerMode {
    Edge,
    Level,
}
#[allow(unused)]
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DeliveryMode {
    Fixed = 0b000,
    LowestPriority = 0b001,
    Smi = 0b010,
    Nmi = 0b100,
    Init = 0b101,
    ExtInt = 0b111,
}

fn configure_msi_register(
    device: &Device,
    cap_addr: u8,
    msg_addr: u32,
    msg_data: u32,
    num_vector_exponent: u8,
) {
    let mut msi_cap = MsiCapability::read(device, cap_addr);
    let multi_msg_enable = if msi_cap.header.multi_msg_capable() <= num_vector_exponent {
        msi_cap.header.multi_msg_capable()
    } else {
        num_vector_exponent
    };
    msi_cap.header.set_multi_msg_enable(multi_msg_enable);
    msi_cap.header.set_msi_enable(true);
    msi_cap.msg_addr = msg_addr;
    msi_cap.msg_data = msg_data;
    msi_cap.write(device, cap_addr);
}

pub fn configure_msi(device: &Device, msg_addr: u32, msg_data: u32, num_vector_exponent: u8) {
    let mut cap_addr = device.read(0x34) as u8;
    let mut msi_cap_addr = 0;
    let mut msix_cap_addr = 0;
    while cap_addr != 0 {
        let [cap_id, next_ptr, ..] = device.read(cap_addr).to_le_bytes();
        match cap_id {
            0x05 => msi_cap_addr = cap_addr,
            0x11 => msix_cap_addr = cap_addr,
            _ => {}
        }
        cap_addr = next_ptr;
    }
    if msi_cap_addr != 0 {
        configure_msi_register(device, cap_addr, msg_addr, msg_data, num_vector_exponent);
    }
    if msix_cap_addr != 0 {
        unimplemented!()
    }
}

pub fn configure_msi_fixed_destination(
    device: &Device,
    apic_id: u8,
    trigger_mode: TriggerMode,
    delivery_mode: DeliveryMode,
    vector: u8,
    num_vector_exponent: u8,
) {
    let msg_addr = 0xfee00000 | ((apic_id as u32) << 12);
    let mut msg_data = u32::from_le_bytes([vector, delivery_mode as u8, 0, 0]);
    if trigger_mode == TriggerMode::Level {
        msg_data |= 0xc000;
    }
    configure_msi(device, msg_addr, msg_data, num_vector_exponent)
}
