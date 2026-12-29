use crate::{PayloadValidationError, ValidatePayload};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkPayload {
    #[serde(default)]
    pub interfaces: Vec<NetworkInterfaceStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NetworkInterfaceStats {
    pub interface_name: String,
    #[serde(default)]
    pub connection_success_rate: Option<f64>,
    #[serde(default)]
    pub packet_loss_rate: Option<f64>,
    #[serde(default)]
    pub error_count: Option<u64>,
}

impl ValidatePayload for NetworkPayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if self.interfaces.len() > 256 {
            return Err(PayloadValidationError::TooLong("interfaces"));
        }
        for i in &self.interfaces {
            if i.interface_name.trim().is_empty() {
                return Err(PayloadValidationError::Empty("interface_name"));
            }
            if i.interface_name.len() > 64 {
                return Err(PayloadValidationError::TooLong("interface_name"));
            }
            for (name, v) in [
                ("connection_success_rate", i.connection_success_rate),
                ("packet_loss_rate", i.packet_loss_rate),
            ] {
                if let Some(v) = v {
                    if !v.is_finite() || !(0.0..=1.0).contains(&v) {
                        return Err(PayloadValidationError::Invalid(name));
                    }
                }
            }
        }
        Ok(())
    }
}
