use crate::pci::Device;

#[derive(Clone, Default)]
pub struct MsiCapabilityHeader {
    pub cap_id: u8,
    pub next_ptr: u8,
    pub flags1: u8,
    pub flags2: u8,
}
impl MsiCapabilityHeader {
    fn from_u32(header_data: u32) -> MsiCapabilityHeader {
        let [cap_id, next_ptr, flags1, flags2] = header_data.to_le_bytes();
        MsiCapabilityHeader {
            cap_id,
            next_ptr,
            flags1,
            flags2,
        }
    }
    fn to_u32(&self) -> u32 {
        u32::from_le_bytes([self.cap_id, self.next_ptr, self.flags1, self.flags2])
    }
    pub fn multi_msg_capable(&self) -> u8 {
        (self.flags1 & 0b01110000) >> 4
    }
    pub fn addr_64_capable(&self) -> bool {
        (self.flags1 & 0b10000000) != 0
    }
    pub fn per_vector_mask_capable(&self) -> bool {
        (self.flags2 & 0b10000000) != 0
    }

    pub fn set_msi_enable(&mut self, enable: bool) {
        if enable {
            self.flags1 |= 0b00000001;
        } else {
            self.flags1 &= 0b11111110;
        }
    }
    pub fn set_multi_msg_enable(&mut self, enable: u8) {
        self.flags1 = (self.flags1 & !0b00001110) | ((enable & 0b111) << 1);
    }
}

#[derive(Clone, Default)]
pub struct MsiCapability {
    pub header: MsiCapabilityHeader,
    pub msg_addr: u32,
    pub msg_upper_addr: u32,
    pub msg_data: u32,
    pub mask_bits: u32,
    pub pending_bits: u32,
}
impl MsiCapability {
    pub fn read(device: &Device, cap_addr: u8) -> MsiCapability {
        let mut capability = MsiCapability {
            header: MsiCapabilityHeader::from_u32(device.read(cap_addr)),
            msg_addr: device.read(cap_addr + 4),
            ..Default::default()
        };
        let msg_data_addr = if capability.header.addr_64_capable() {
            capability.msg_upper_addr = device.read(cap_addr + 8);
            cap_addr + 12
        } else {
            cap_addr + 8
        };
        capability.msg_data = device.read(msg_data_addr);
        if capability.header.per_vector_mask_capable() {
            capability.mask_bits = device.read(msg_data_addr + 4);
            capability.pending_bits = device.read(msg_data_addr + 8);
        }
        capability
    }
    pub fn write(&self, device: &Device, cap_addr: u8) {
        device.write(cap_addr, self.header.to_u32());
        device.write(cap_addr + 4, self.msg_addr);

        let msg_data_addr = if self.header.addr_64_capable() {
            device.write(cap_addr + 8, self.msg_upper_addr);
            cap_addr + 12
        } else {
            cap_addr + 8
        };
        device.write(msg_data_addr, self.msg_data);

        if self.header.per_vector_mask_capable() {
            device.write(msg_data_addr + 4, self.mask_bits);
            device.write(msg_data_addr + 8, self.pending_bits);
        }
    }
}
