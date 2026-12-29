use crate::{PayloadValidationError, ValidatePayload};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct FilesystemPayload {
    #[serde(default)]
    pub mounts: Vec<MountReport>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MountReport {
    pub fs_type: String,
    pub success: bool,
    #[serde(default)]
    pub failure_reason: Option<String>,
}

impl ValidatePayload for FilesystemPayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if self.mounts.len() > 256 {
            return Err(PayloadValidationError::TooLong("mounts"));
        }
        for m in &self.mounts {
            if m.fs_type.trim().is_empty() {
                return Err(PayloadValidationError::Empty("fs_type"));
            }
            if m.fs_type.len() > 64 {
                return Err(PayloadValidationError::TooLong("fs_type"));
            }
            if let Some(r) = &m.failure_reason {
                if r.len() > 256 {
                    return Err(PayloadValidationError::TooLong("failure_reason"));
                }
            }
        }
        Ok(())
    }
}
