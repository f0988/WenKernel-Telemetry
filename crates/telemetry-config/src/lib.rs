use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("读取配置文件失败: {path}: {source}")]
    Read {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("解析 TOML 配置失败: {path}: {source}")]
    Parse {
        path: String,
        #[source]
        source: toml::de::Error,
    },
    #[error("配置校验失败: {0}")]
    Validation(String),
}

/// 顶层配置
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub tls: TlsConfig,
    pub limits: LimitsConfig,
    pub retention: RetentionConfig,
    pub logging: LoggingConfig,
    pub modules: ModulesConfig,
    pub metadata: MetadataConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ServerConfig {
    /// 监听地址，例如 "0.0.0.0:8080"
    pub listen_addr: String,
    /// 对外公开的基础 URL（用于文档/策略展示）
    pub public_base_url: String,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_addr: "0.0.0.0:8080".to_string(),
            public_base_url: "https://telemetry.wjm.nki.pw".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DatabaseConfig {
    /// 是否启用数据库持久化。关闭时 API 仅做校验与接收回执。
    pub enabled: bool,
    /// PostgreSQL 连接串。生产环境必须通过配置文件或环境变量注入，不得硬编码。
    pub url: String,
    pub max_connections: u32,
    pub connect_timeout_seconds: u64,
}

impl Default for DatabaseConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            url: "postgres://telemetry:CHANGE_ME@127.0.0.1:5432/telemetry".to_string(),
            max_connections: 20,
            connect_timeout_seconds: 10,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RedisConfig {
    /// Redis 连接串，用于限流/缓存/协调。留空表示禁用 Redis 依赖功能。
    pub url: String,
    pub enabled: bool,
}

impl Default for RedisConfig {
    fn default() -> Self {
        Self {
            url: "redis://127.0.0.1:6379/0".to_string(),
            enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct TlsConfig {
    pub enabled: bool,
    pub cert_path: Option<PathBuf>,
    pub key_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LimitsConfig {
    /// 单个请求体最大字节数
    pub max_request_body_bytes: usize,
    /// 通用速率限制：每个 IP 每窗口允许的请求数
    pub rate_limit_per_minute: u32,
    /// 是否启用自适应限流
    pub adaptive_rate_limiting: bool,
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self {
            max_request_body_bytes: 256 * 1024, // 256 KiB
            rate_limit_per_minute: 120,
            adaptive_rate_limiting: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RetentionConfig {
    /// 原始遥测数据保留天数；0 表示不自动清理（不推荐用于生产）
    pub raw_telemetry_days: u32,
    /// 聚合统计保留天数
    pub aggregate_days: u32,
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            raw_telemetry_days: 90,
            aggregate_days: 365,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    /// `trace` | `debug` | `info` | `warn` | `error`
    pub level: String,
    /// 是否输出 JSON 格式日志
    pub json: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            json: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ModulesConfig {
    pub hardware: bool,
    pub kernel: bool,
    pub performance: bool,
    pub filesystem: bool,
    pub network: bool,
    pub compatibility: bool,
    pub crash: bool,
}

impl Default for ModulesConfig {
    fn default() -> Self {
        Self {
            hardware: true,
            kernel: true,
            performance: true,
            filesystem: true,
            network: true,
            compatibility: true,
            crash: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MetadataConfig {
    pub service_name: String,
    /// `official_hosted` | `self_hosted`
    pub deployment_mode: String,
    pub operator_name: String,
    pub contact_email: String,
    pub policy_version: String,
}

impl Default for MetadataConfig {
    fn default() -> Self {
        Self {
            service_name: "WenKernel Telemetry".to_string(),
            deployment_mode: "self_hosted".to_string(),
            operator_name: "JiYunTech".to_string(),
            contact_email: "admin@email.jiyuntech.dpdns.org".to_string(),
            policy_version: "v0.1-draft".to_string(),
        }
    }
}

impl AppConfig {
    /// 从 TOML 文件加载配置。
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path_ref = path.as_ref();
        let content = std::fs::read_to_string(path_ref).map_err(|source| ConfigError::Read {
            path: path_ref.display().to_string(),
            source,
        })?;
        let cfg: Self = toml::from_str(&content).map_err(|source| ConfigError::Parse {
            path: path_ref.display().to_string(),
            source,
        })?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// 校验关键配置项。
    pub fn validate(&self) -> Result<(), ConfigError> {
        self.server
            .listen_addr
            .parse::<SocketAddr>()
            .map_err(|e| ConfigError::Validation(format!("server.listen_addr 无效: {e}")))?;

        if self.limits.max_request_body_bytes == 0 {
            return Err(ConfigError::Validation(
                "limits.max_request_body_bytes 必须大于 0".to_string(),
            ));
        }
        if self.limits.max_request_body_bytes > 8 * 1024 * 1024 {
            return Err(ConfigError::Validation(
                "limits.max_request_body_bytes 不应超过 8 MiB（防止滥用）".to_string(),
            ));
        }

        if self.tls.enabled {
            match (&self.tls.cert_path, &self.tls.key_path) {
                (Some(_), Some(_)) => {}
                _ => {
                    return Err(ConfigError::Validation(
                        "启用 TLS 时必须同时配置 tls.cert_path 和 tls.key_path".to_string(),
                    ));
                }
            }
        }

        let mode = self.metadata.deployment_mode.as_str();
        if mode != "official_hosted" && mode != "self_hosted" {
            return Err(ConfigError::Validation(
                "metadata.deployment_mode 只能是 official_hosted 或 self_hosted".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_valid() {
        let cfg = AppConfig::default();
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn reject_invalid_listen_addr() {
        let mut cfg = AppConfig::default();
        cfg.server.listen_addr = "not-an-addr".to_string();
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn reject_tls_without_paths() {
        let mut cfg = AppConfig::default();
        cfg.tls.enabled = true;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn reject_invalid_mode() {
        let mut cfg = AppConfig::default();
        cfg.metadata.deployment_mode = "mystery".to_string();
        assert!(cfg.validate().is_err());
    }
}
