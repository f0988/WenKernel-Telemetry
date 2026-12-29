use crate::{PayloadValidationError, ValidatePayload};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PerformancePayload {
    #[serde(default)]
    pub scheduling_latency_ms: Option<MetricSummary>,
    #[serde(default)]
    pub syscall_duration_ms: Option<MetricSummary>,
    #[serde(default)]
    pub memory_usage_bytes: Option<MetricSummary>,
    #[serde(default)]
    pub sample_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MetricSummary {
    pub min: f64,
    pub max: f64,
    pub avg: f64,
    #[serde(default)]
    pub p95: Option<f64>,
}

fn check_metric(name: &'static str, m: &MetricSummary) -> Result<(), PayloadValidationError> {
    if !m.min.is_finite() || !m.max.is_finite() || !m.avg.is_finite() {
        return Err(PayloadValidationError::Invalid(name));
    }
    if m.min < 0.0 || m.max < m.min || m.avg < m.min || m.avg > m.max {
        return Err(PayloadValidationError::Invalid(name));
    }
    if let Some(p95) = m.p95 {
        if !p95.is_finite() || p95 < m.min || p95 > m.max {
            return Err(PayloadValidationError::Invalid(name));
        }
    }
    Ok(())
}

impl ValidatePayload for PerformancePayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError> {
        if let Some(m) = &self.scheduling_latency_ms {
            check_metric("scheduling_latency_ms", m)?;
        }
        if let Some(m) = &self.syscall_duration_ms {
            check_metric("syscall_duration_ms", m)?;
        }
        if let Some(m) = &self.memory_usage_bytes {
            check_metric("memory_usage_bytes", m)?;
        }
        Ok(())
    }
}
