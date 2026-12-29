use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{PayloadValidationError, ValidatePayload};

/// 硬件遥测负载（schema_version 1.0）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct HardwarePayload {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    #[serde(default)]
    pub pci_devices: Vec<PciDevice>,
    #[serde(default)]
    pub usb_devices: Vec<UsbDevice>,
    #[serde(default)]
    pub acpi: Option<AcpiInfo>,
    #[serde(default)]
    pub storage_controllers: Vec<StorageController>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CpuInfo {
    pub vendor: String,
    pub model: String,
    pub cores: u32,
    pub threads: u32,
    #[serde(default)]
    pub frequency_mhz: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MemoryInfo {
    pub total_bytes: u64,
    #[serde(default)]
    pub available_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PciDevice {
    pub vendor_id: String,
    pub device_id: String,
    #[serde(default)]
    pub class: Option<String>,
    #[serde(default)]
    pub driver: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UsbDevice {
    pub vendor_id: String,
    pub product_id: String,
    #[serde(default)]
    pub class: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct AcpiInfo {
    #[serde(default)]
    pub bios_vendor: Option<String>,
    #[serde(default)]
    pub bios_version: Option<String>,
    #[serde(default)]
    pub tables_present: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct StorageController {
    pub controller_type: String,
    #[serde(default)]
    pub vendor_id: Option<String>,
    #[serde(default)]
    pub device_id: Option<String>,
    #[serde(default)]
    pub driver: Option<String>,
}

impl ValidatePayload for HardwarePayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if self.cpu.vendor.trim().is_empty() {
            return Err(PayloadValidationError::Empty("cpu.vendor"));
        }
        if self.cpu.vendor.len() > 128 {
            return Err(PayloadValidationError::TooLong("cpu.vendor"));
        }
        if self.cpu.model.trim().is_empty() {
            return Err(PayloadValidationError::Empty("cpu.model"));
        }
        if self.cpu.model.len() > 256 {
            return Err(PayloadValidationError::TooLong("cpu.model"));
        }
        if self.cpu.cores == 0 {
            return Err(PayloadValidationError::Invalid("cpu.cores"));
        }
        if self.cpu.threads == 0 {
            return Err(PayloadValidationError::Invalid("cpu.threads"));
        }
        if self.pci_devices.len() > 1024 {
            return Err(PayloadValidationError::TooLong("pci_devices"));
        }
        if self.usb_devices.len() > 1024 {
            return Err(PayloadValidationError::TooLong("usb_devices"));
        }
        if self.storage_controllers.len() > 256 {
            return Err(PayloadValidationError::TooLong("storage_controllers"));
        }
        Ok(())
    }
}
