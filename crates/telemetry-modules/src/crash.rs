use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{PayloadValidationError, ValidatePayload};

/// 崩溃遥测负载（schema_version 1.0）
/// 仅允许崩溃类型与错误码，不得包含额外诊断内容。
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CrashPayload {
    pub crash_type: String,
    pub error_code: String,
}

impl ValidatePayload for CrashPayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if self.crash_type.trim().is_empty() {
            return Err(PayloadValidationError::Empty("crash_type"));
        }
        if self.crash_type.len() > 64 {
            return Err(PayloadValidationError::TooLong("crash_type"));
        }
        if self.error_code.trim().is_empty() {
            return Err(PayloadValidationError::Empty("error_code"));
        }
        if self.error_code.len() > 64 {
            return Err(PayloadValidationError::TooLong("error_code"));
        }
        Ok(())
    }
}
