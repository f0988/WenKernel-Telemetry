use serde::{Deserialize, Serialize};
use time::OffsetDateTime;
use utoipa::ToSchema;
use uuid::Uuid;

/// 服务状态响应（GET /v1/status）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StatusResponse {
    pub status: String,
    pub service: String,
    pub version: String,
    pub api_version: String,
    pub mode: ServerMode,
}

/// 服务运行模式
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ServerMode {
    /// JiYunTech 官方托管模式
    OfficialHosted,
    /// 社区自托管模式
    SelfHosted,
}

/// 隐私政策响应（GET /v1/policy）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PolicyResponse {
    pub policy_version: String,
    pub service: String,
    pub summary: String,
}

/// 通用遥测上报信封（所有模块共用）
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TelemetryEnvelope<T> {
    /// Schema 版本（当前支持 "1.0"）
    pub schema_version: String,
    /// 单条上报唯一 ID（用于幂等去重）
    pub report_id: Uuid,
    /// 客户端匿名设备 ID（UUID）
    pub device_id: Uuid,
    /// 本次启动唯一 ID（UUID）
    pub boot_id: Uuid,
    /// UTC 时间戳
    #[serde(with = "time::serde::rfc3339")]
    #[schema(value_type = String, format = DateTime, example = "2026-12-29T00:00:00Z")]
    pub timestamp: OffsetDateTime,
    /// 系统信息
    pub system: SystemInfo,
    /// 模块信息
    pub module: ModuleInfo,
    /// 模块专属负载
    pub data: T,
}

/// 系统信息
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SystemInfo {
    /// 内核版本（例如 "6.8.0-wenkernel"）
    pub kernel_version: String,
    /// 操作系统版本（例如 "WenOS 0.1.0"）
    pub os_version: String,
    /// 架构（例如 "x86_64", "aarch64"）
    pub arch: String,
}

/// 模块信息
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ModuleInfo {
    /// 模块名（必须与路由对应）
    pub name: String,
    /// 模块版本
    pub version: String,
}

/// 接收确认响应
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IngestAck {
    pub accepted: bool,
    pub report_id: Uuid,
    pub module: String,
    pub message: String,
}

/// API 错误响应
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiError {
    pub error: String,
    pub message: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("不支持的 schema_version: {0}")]
    UnsupportedSchemaVersion(String),
    #[error("模块名不匹配：期望 {expected}，实际 {actual}")]
    ModuleMismatch { expected: String, actual: String },
    #[error("字段不能为空: {0}")]
    EmptyField(&'static str),
    #[error("字段过长: {0}")]
    FieldTooLong(&'static str),
}

impl<T> TelemetryEnvelope<T> {
    /// 执行通用信封校验（严格、版本感知）。
    pub fn validate(&self, expected_module: &str) -> Result<(), ValidationError> {
        const MAX_VERSION_LEN: usize = 64;
        const MAX_MODULE_NAME_LEN: usize = 64;
        const MAX_KERNEL_VERSION_LEN: usize = 128;
        const MAX_OS_VERSION_LEN: usize = 128;
        const MAX_ARCH_LEN: usize = 32;

        if self.schema_version != "1.0" {
            return Err(ValidationError::UnsupportedSchemaVersion(
                self.schema_version.clone(),
            ));
        }
        if self.schema_version.len() > MAX_VERSION_LEN {
            return Err(ValidationError::FieldTooLong("schema_version"));
        }
        if self.module.name != expected_module {
            return Err(ValidationError::ModuleMismatch {
                expected: expected_module.to_string(),
                actual: self.module.name.clone(),
            });
        }
        if self.module.name.trim().is_empty() {
            return Err(ValidationError::EmptyField("module.name"));
        }
        if self.module.name.len() > MAX_MODULE_NAME_LEN {
            return Err(ValidationError::FieldTooLong("module.name"));
        }
        if self.module.version.trim().is_empty() {
            return Err(ValidationError::EmptyField("module.version"));
        }
        if self.module.version.len() > MAX_VERSION_LEN {
            return Err(ValidationError::FieldTooLong("module.version"));
        }
        if self.system.kernel_version.trim().is_empty() {
            return Err(ValidationError::EmptyField("system.kernel_version"));
        }
        if self.system.kernel_version.len() > MAX_KERNEL_VERSION_LEN {
            return Err(ValidationError::FieldTooLong("system.kernel_version"));
        }
        if self.system.os_version.trim().is_empty() {
            return Err(ValidationError::EmptyField("system.os_version"));
        }
        if self.system.os_version.len() > MAX_OS_VERSION_LEN {
            return Err(ValidationError::FieldTooLong("system.os_version"));
        }
        if self.system.arch.trim().is_empty() {
            return Err(ValidationError::EmptyField("system.arch"));
        }
        if self.system.arch.len() > MAX_ARCH_LEN {
            return Err(ValidationError::FieldTooLong("system.arch"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_envelope() -> TelemetryEnvelope<serde_json::Value> {
        TelemetryEnvelope {
            schema_version: "1.0".to_string(),
            report_id: Uuid::new_v4(),
            device_id: Uuid::new_v4(),
            boot_id: Uuid::new_v4(),
            timestamp: OffsetDateTime::now_utc(),
            system: SystemInfo {
                kernel_version: "6.8.0-wenkernel".to_string(),
                os_version: "WenOS 0.1.0".to_string(),
                arch: "x86_64".to_string(),
            },
            module: ModuleInfo {
                name: "hardware".to_string(),
                version: "1.0.0".to_string(),
            },
            data: json!({"cpu": "test"}),
        }
    }

    #[test]
    fn validate_accepts_valid_envelope() {
        let env = sample_envelope();
        assert!(env.validate("hardware").is_ok());
    }

    #[test]
    fn validate_rejects_wrong_schema_version() {
        let mut env = sample_envelope();
        env.schema_version = "2.0".to_string();
        assert!(matches!(
            env.validate("hardware"),
            Err(ValidationError::UnsupportedSchemaVersion(_))
        ));
    }

    #[test]
    fn validate_rejects_module_mismatch() {
        let env = sample_envelope();
        assert!(matches!(
            env.validate("kernel"),
            Err(ValidationError::ModuleMismatch { .. })
        ));
    }

    #[test]
    fn validate_rejects_empty_arch() {
        let mut env = sample_envelope();
        env.system.arch = "   ".to_string();
        assert!(matches!(
            env.validate("hardware"),
            Err(ValidationError::EmptyField("system.arch"))
        ));
    }

    #[test]
    fn validate_rejects_too_long_kernel_version() {
        let mut env = sample_envelope();
        env.system.kernel_version = "a".repeat(200);
        assert!(matches!(
            env.validate("hardware"),
            Err(ValidationError::FieldTooLong("system.kernel_version"))
        ));
    }
}
