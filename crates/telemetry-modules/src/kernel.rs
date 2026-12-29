use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::{PayloadValidationError, ValidatePayload};

/// 内核遥测负载（schema_version 1.0）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct KernelPayload {
    #[serde(default)]
    pub panics: Vec<PanicEvent>,
    #[serde(default)]
    pub oopses: Vec<OopsEvent>,
    #[serde(default)]
    pub exceptions: Vec<ExceptionEvent>,
    #[serde(default)]
    pub subsystems: Option<KernelSubsystemStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PanicEvent {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub subsystem: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct OopsEvent {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub subsystem: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ExceptionEvent {
    pub exception_type: String,
    pub code: String,
    #[serde(default)]
    pub address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct KernelSubsystemStats {
    #[serde(default)]
    pub pmm: Option<PmmStats>,
    #[serde(default)]
    pub vmm: Option<VmmStats>,
    #[serde(default)]
    pub scheduler: Option<SchedulerStats>,
    #[serde(default)]
    pub syscall: Option<SyscallStats>,
    #[serde(default)]
    pub process: Option<ProcessStats>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PmmStats {
    #[serde(default)]
    pub alloc_failures: Option<u64>,
    #[serde(default)]
    pub total_allocations: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct VmmStats {
    #[serde(default)]
    pub page_faults: Option<u64>,
    #[serde(default)]
    pub map_failures: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SchedulerStats {
    #[serde(default)]
    pub context_switches: Option<u64>,
    #[serde(default)]
    pub runnable_tasks_avg: Option<f64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SyscallStats {
    #[serde(default)]
    pub total_calls: Option<u64>,
    #[serde(default)]
    pub failed_calls: Option<u64>,
}
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ProcessStats {
    #[serde(default)]
    pub process_count: Option<u64>,
    #[serde(default)]
    pub thread_count: Option<u64>,
}

fn check_event(code: &str, message: &str) -> Result<(), PayloadValidationError> {
    if code.trim().is_empty() {
        return Err(PayloadValidationError::Empty("kernel.code"));
    }
    if code.len() > 64 {
        return Err(PayloadValidationError::TooLong("kernel.code"));
    }
    if message.trim().is_empty() {
        return Err(PayloadValidationError::Empty("kernel.message"));
    }
    if message.len() > 1024 {
        return Err(PayloadValidationError::TooLong("kernel.message"));
    }
    Ok(())
}

impl ValidatePayload for KernelPayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if self.panics.len() > 128 {
            return Err(PayloadValidationError::TooLong("panics"));
        }
        if self.oopses.len() > 128 {
            return Err(PayloadValidationError::TooLong("oopses"));
        }
        if self.exceptions.len() > 256 {
            return Err(PayloadValidationError::TooLong("exceptions"));
        }
        for e in &self.panics {
            check_event(&e.code, &e.message)?;
        }
        for e in &self.oopses {
            check_event(&e.code, &e.message)?;
        }
        for e in &self.exceptions {
            if e.exception_type.trim().is_empty() {
                return Err(PayloadValidationError::Empty("exception_type"));
            }
            if e.exception_type.len() > 64 {
                return Err(PayloadValidationError::TooLong("exception_type"));
            }
            if e.code.trim().is_empty() {
                return Err(PayloadValidationError::Empty("exception.code"));
            }
            if e.code.len() > 64 {
                return Err(PayloadValidationError::TooLong("exception.code"));
            }
        }
        Ok(())
    }
}
