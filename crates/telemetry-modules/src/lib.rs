pub mod compatibility;
pub mod crash;
pub mod filesystem;
pub mod hardware;
pub mod kernel;
pub mod network;
pub mod performance;

/// 模块名常量（与路由/信封一致）
pub const MODULE_HARDWARE: &str = "hardware";
pub const MODULE_KERNEL: &str = "kernel";
pub const MODULE_PERFORMANCE: &str = "performance";
pub const MODULE_FILESYSTEM: &str = "filesystem";
pub const MODULE_NETWORK: &str = "network";
pub const MODULE_COMPATIBILITY: &str = "compatibility";
pub const MODULE_CRASH: &str = "crash";

#[derive(Debug, thiserror::Error)]
pub enum PayloadValidationError {
    #[error("字段过长: {0}")]
    TooLong(&'static str),
    #[error("字段不能为空: {0}")]
    Empty(&'static str),
    #[error("字段值非法: {0}")]
    Invalid(&'static str),
}

pub trait ValidatePayload {
    fn validate_payload(&self) -> Result<(), PayloadValidationError>;
}
