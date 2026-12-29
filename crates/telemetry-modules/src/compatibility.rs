use crate::{PayloadValidationError, ValidatePayload};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CompatibilityPayload {
    #[serde(default)]
    pub elf_loads: Option<RateStat>,
    #[serde(default)]
    pub app_startups: Option<RateStat>,
    #[serde(default)]
    pub linux_abi: Option<RateStat>,
    #[serde(default)]
    pub native_abi: Option<RateStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct RateStat {
    pub total: u64,
    pub success: u64,
    pub failed: u64,
}

fn check_rate(name: &'static str, r: &RateStat) -> Result<(), PayloadValidationError> {
    if r.success + r.failed > r.total {
        return Err(PayloadValidationError::Invalid(name));
    }
    Ok(())
}

impl ValidatePayload for CompatibilityPayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if let Some(r) = &self.elf_loads {
            check_rate("elf_loads", r)?;
        }
        if let Some(r) = &self.app_startups {
            check_rate("app_startups", r)?;
        }
        if let Some(r) = &self.linux_abi {
            check_rate("linux_abi", r)?;
        }
        if let Some(r) = &self.native_abi {
            check_rate("native_abi", r)?;
        }
        Ok(())
    }
}
