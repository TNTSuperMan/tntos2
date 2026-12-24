use uefi::table::cfg::ConfigTableEntry;

pub fn get_rsdp() -> *const shared::Rsdp {
    uefi::system::with_config_table(|entries| {
        entries
            .iter()
            .find(|e| {
                e.guid == ConfigTableEntry::ACPI2_GUID || e.guid == ConfigTableEntry::ACPI_GUID
            })
            .expect("acpi not found")
            .address
    })
    .cast()
}
