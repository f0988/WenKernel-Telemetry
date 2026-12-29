use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    middleware,
    routing::{get, post},
};
use serde::Serialize;
use std::net::SocketAddr;
use std::sync::Arc;
use telemetry_config::AppConfig;
use telemetry_core::{
    ApiError, IngestAck, PolicyResponse, ServerMode, StatusResponse, TelemetryEnvelope,
};
use telemetry_modules::ValidatePayload;
use telemetry_modules::{
    MODULE_COMPATIBILITY, MODULE_CRASH, MODULE_FILESYSTEM, MODULE_HARDWARE, MODULE_KERNEL,
    MODULE_NETWORK, MODULE_PERFORMANCE, compatibility::CompatibilityPayload, crash::CrashPayload,
    filesystem::FilesystemPayload, hardware::HardwarePayload, kernel::KernelPayload,
    network::NetworkPayload, performance::PerformancePayload,
};
use telemetry_storage::{IngestOutcome, NewReport, Storage};
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::trace::TraceLayer;
use tracing::{error, info, warn};
use utoipa::OpenApi;

mod rate_limit;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub storage: Option<Storage>,
    pub rate_limiter: Arc<rate_limit::RateLimiter>,
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "WenKernel Telemetry API",
        version = "0.1.0",
        description = "WenKernel 遥测服务端 API（开源、自托管/官方同构部署）",
        license(name = "Apache-2.0")
    ),
    paths(get_status, get_policy, ingest_hardware, ingest_kernel, ingest_performance, ingest_filesystem, ingest_network, ingest_compatibility, ingest_crash, analytics_overview, analytics_kernels, analytics_os, analytics_hardware_compat),
    components(schemas(
        StatusResponse, ServerMode, PolicyResponse, ApiError, IngestAck,
        telemetry_storage::OverviewCounts, telemetry_storage::NameCount, telemetry_storage::HardwareCompatStat,
        telemetry_core::SystemInfo, telemetry_core::ModuleInfo,
        telemetry_core::TelemetryEnvelope<HardwarePayload>,
        telemetry_core::TelemetryEnvelope<KernelPayload>,
        telemetry_core::TelemetryEnvelope<PerformancePayload>,
        telemetry_core::TelemetryEnvelope<FilesystemPayload>,
        telemetry_core::TelemetryEnvelope<NetworkPayload>,
        telemetry_core::TelemetryEnvelope<CompatibilityPayload>,
        telemetry_core::TelemetryEnvelope<CrashPayload>,
        HardwarePayload, telemetry_modules::hardware::CpuInfo, telemetry_modules::hardware::MemoryInfo,
        telemetry_modules::hardware::PciDevice, telemetry_modules::hardware::UsbDevice,
        telemetry_modules::hardware::AcpiInfo, telemetry_modules::hardware::StorageController,
        KernelPayload, telemetry_modules::kernel::PanicEvent, telemetry_modules::kernel::OopsEvent,
        telemetry_modules::kernel::ExceptionEvent, telemetry_modules::kernel::KernelSubsystemStats,
        telemetry_modules::kernel::PmmStats, telemetry_modules::kernel::VmmStats,
        telemetry_modules::kernel::SchedulerStats, telemetry_modules::kernel::SyscallStats,
        telemetry_modules::kernel::ProcessStats,
        PerformancePayload, telemetry_modules::performance::MetricSummary,
        FilesystemPayload, telemetry_modules::filesystem::MountReport,
        NetworkPayload, telemetry_modules::network::NetworkInterfaceStats,
        CompatibilityPayload, telemetry_modules::compatibility::RateStat,
        CrashPayload
    )),
    tags(
        (name = "status", description = "服务状态与策略"),
        (name = "telemetry", description = "遥测上报接口"),
        (name = "analytics", description = "公共统计与分析接口")
    )
)]
pub struct ApiDoc;

pub fn build_router(state: AppState) -> Router {
    let max_body = state.config.limits.max_request_body_bytes;

    Router::new()
        .route("/v1/status", get(get_status))
        .route("/v1/policy", get(get_policy))
        .route("/v1/openapi.json", get(get_openapi))
        .route("/v1/telemetry/hardware", post(ingest_hardware))
        .route("/v1/telemetry/kernel", post(ingest_kernel))
        .route("/v1/telemetry/performance", post(ingest_performance))
        .route("/v1/telemetry/filesystem", post(ingest_filesystem))
        .route("/v1/telemetry/network", post(ingest_network))
        .route("/v1/telemetry/compatibility", post(ingest_compatibility))
        .route("/v1/telemetry/crash", post(ingest_crash))
        .route("/v1/analytics/overview", get(analytics_overview))
        .route("/v1/analytics/kernels", get(analytics_kernels))
        .route("/v1/analytics/os", get(analytics_os))
        .route(
            "/v1/analytics/hardware/compatibility",
            get(analytics_hardware_compat),
        )
        .layer(middleware::from_fn_with_state(
            state.clone(),
            rate_limit::rate_limit_middleware,
        ))
        .with_state(state)
        .layer(RequestBodyLimitLayer::new(max_body))
        .layer(TraceLayer::new_for_http())
}

#[utoipa::path(get, path = "/v1/status", tag = "status", responses((status = 200, description = "服务状态", body = StatusResponse)))]
async fn get_status(State(state): State<AppState>) -> Json<StatusResponse> {
    let mode = match state.config.metadata.deployment_mode.as_str() {
        "official_hosted" => ServerMode::OfficialHosted,
        _ => ServerMode::SelfHosted,
    };
    Json(StatusResponse {
        status: "ok".to_string(),
        service: state.config.metadata.service_name.clone(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        api_version: "v1".to_string(),
        mode,
    })
}

#[utoipa::path(get, path = "/v1/policy", tag = "status", responses((status = 200, description = "隐私策略（草案占位）", body = PolicyResponse)))]
async fn get_policy(State(state): State<AppState>) -> Json<PolicyResponse> {
    Json(PolicyResponse {
        policy_version: state.config.metadata.policy_version.clone(),
        service: state.config.metadata.service_name.clone(),
        summary: "本服务用于接收 WenKernel 及兼容系统的可选遥测数据。当前为策略草案占位，正式策略将按版本发布并说明数据类别、用途、上传与存储行为、保留期限、处理方式及官方/自托管差异。开源代码不等同于用户已同意采集。".to_string(),
    })
}

async fn get_openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

pub fn openapi_json_pretty() -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(&ApiDoc::openapi())
}

fn validate_envelope<T>(
    envelope: &TelemetryEnvelope<T>,
    expected_module: &str,
) -> Result<(), (StatusCode, Json<ApiError>)> {
    envelope.validate(expected_module).map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "invalid_envelope".to_string(),
                message: e.to_string(),
            }),
        )
    })
}

fn ensure_module_enabled(
    state: &AppState,
    module: &str,
) -> Result<(), (StatusCode, Json<ApiError>)> {
    let enabled = match module {
        MODULE_HARDWARE => state.config.modules.hardware,
        MODULE_KERNEL => state.config.modules.kernel,
        MODULE_PERFORMANCE => state.config.modules.performance,
        MODULE_FILESYSTEM => state.config.modules.filesystem,
        MODULE_NETWORK => state.config.modules.network,
        MODULE_COMPATIBILITY => state.config.modules.compatibility,
        MODULE_CRASH => state.config.modules.crash,
        _ => false,
    };
    if enabled {
        Ok(())
    } else {
        Err((
            StatusCode::FORBIDDEN,
            Json(ApiError {
                error: "module_disabled".to_string(),
                message: format!("模块 {} 未启用", module),
            }),
        ))
    }
}

async fn store_and_ack<T: Serialize + ValidatePayload>(
    state: &AppState,
    envelope: &TelemetryEnvelope<T>,
    expected_module: &str,
) -> Result<IngestAck, (StatusCode, Json<ApiError>)> {
    ensure_module_enabled(state, expected_module)?;
    validate_envelope(envelope, expected_module)?;
    envelope.data.validate_payload().map_err(|e| {
        (
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "invalid_payload".to_string(),
                message: e.to_string(),
            }),
        )
    })?;

    let Some(storage) = &state.storage else {
        return Ok(IngestAck {
            accepted: true,
            report_id: envelope.report_id,
            module: expected_module.to_string(),
            message: "已通过校验并接受（数据库未启用，未持久化）".to_string(),
        });
    };

    let payload = serde_json::to_value(&envelope.data).map_err(|e| {
        error!(error = %e, "序列化 payload 失败");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: "internal_error".to_string(),
                message: "无法处理上报数据".to_string(),
            }),
        )
    })?;

    let report = NewReport {
        report_id: envelope.report_id,
        device_id: envelope.device_id,
        boot_id: envelope.boot_id,
        schema_version: envelope.schema_version.clone(),
        event_timestamp: envelope.timestamp,
        kernel_version: envelope.system.kernel_version.clone(),
        os_version: envelope.system.os_version.clone(),
        arch: envelope.system.arch.clone(),
        module_name: envelope.module.name.clone(),
        module_version: envelope.module.version.clone(),
        payload,
    };

    match storage.ingest_report(&report).await {
        Ok(IngestOutcome::Inserted) => Ok(IngestAck {
            accepted: true,
            report_id: envelope.report_id,
            module: expected_module.to_string(),
            message: "已接收并持久化".to_string(),
        }),
        Ok(IngestOutcome::Duplicate) => Ok(IngestAck {
            accepted: true,
            report_id: envelope.report_id,
            module: expected_module.to_string(),
            message: "重复上报：report_id 已存在，已幂等忽略".to_string(),
        }),
        Err(e) => {
            error!(error = %e, report_id = %envelope.report_id, "写入数据库失败");
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError {
                    error: "storage_error".to_string(),
                    message: "服务暂时无法存储上报数据".to_string(),
                }),
            ))
        }
    }
}

#[utoipa::path(post, path = "/v1/telemetry/hardware", tag = "telemetry",
    request_body = TelemetryEnvelope<HardwarePayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_hardware(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<HardwarePayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(
        store_and_ack(&state, &payload, MODULE_HARDWARE).await?,
    ))
}

#[utoipa::path(post, path = "/v1/telemetry/kernel", tag = "telemetry",
    request_body = TelemetryEnvelope<KernelPayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_kernel(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<KernelPayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(store_and_ack(&state, &payload, MODULE_KERNEL).await?))
}

#[utoipa::path(post, path = "/v1/telemetry/performance", tag = "telemetry",
    request_body = TelemetryEnvelope<PerformancePayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_performance(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<PerformancePayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(
        store_and_ack(&state, &payload, MODULE_PERFORMANCE).await?,
    ))
}

#[utoipa::path(post, path = "/v1/telemetry/filesystem", tag = "telemetry",
    request_body = TelemetryEnvelope<FilesystemPayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_filesystem(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<FilesystemPayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(
        store_and_ack(&state, &payload, MODULE_FILESYSTEM).await?,
    ))
}

#[utoipa::path(post, path = "/v1/telemetry/network", tag = "telemetry",
    request_body = TelemetryEnvelope<NetworkPayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_network(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<NetworkPayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(store_and_ack(&state, &payload, MODULE_NETWORK).await?))
}

#[utoipa::path(post, path = "/v1/telemetry/compatibility", tag = "telemetry",
    request_body = TelemetryEnvelope<CompatibilityPayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_compatibility(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<CompatibilityPayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(
        store_and_ack(&state, &payload, MODULE_COMPATIBILITY).await?,
    ))
}

#[utoipa::path(post, path = "/v1/telemetry/crash", tag = "telemetry",
    request_body = TelemetryEnvelope<CrashPayload>,
    responses((status = 200, description = "已接受", body = IngestAck), (status = 400, description = "校验失败", body = ApiError)))]
async fn ingest_crash(
    State(state): State<AppState>,
    Json(payload): Json<TelemetryEnvelope<CrashPayload>>,
) -> Result<Json<IngestAck>, (StatusCode, Json<ApiError>)> {
    Ok(Json(store_and_ack(&state, &payload, MODULE_CRASH).await?))
}

fn require_storage(state: &AppState) -> Result<&Storage, (StatusCode, Json<ApiError>)> {
    state.storage.as_ref().ok_or_else(|| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(ApiError {
                error: "storage_disabled".to_string(),
                message: "数据库未启用，分析接口不可用".to_string(),
            }),
        )
    })
}

#[utoipa::path(get, path = "/v1/analytics/overview", tag = "analytics", responses((status = 200, description = "总览统计")))]
async fn analytics_overview(
    State(state): State<AppState>,
) -> Result<Json<telemetry_storage::OverviewCounts>, (StatusCode, Json<ApiError>)> {
    let storage = require_storage(&state)?;
    storage.overview_counts().await.map(Json).map_err(db_err)
}

#[utoipa::path(get, path = "/v1/analytics/kernels", tag = "analytics", responses((status = 200, description = "内核版本统计")))]
async fn analytics_kernels(
    State(state): State<AppState>,
) -> Result<Json<Vec<telemetry_storage::NameCount>>, (StatusCode, Json<ApiError>)> {
    let storage = require_storage(&state)?;
    storage
        .top_kernel_versions(20)
        .await
        .map(Json)
        .map_err(db_err)
}

#[utoipa::path(get, path = "/v1/analytics/os", tag = "analytics", responses((status = 200, description = "OS 版本统计")))]
async fn analytics_os(
    State(state): State<AppState>,
) -> Result<Json<Vec<telemetry_storage::NameCount>>, (StatusCode, Json<ApiError>)> {
    let storage = require_storage(&state)?;
    storage.top_os_versions(20).await.map(Json).map_err(db_err)
}

#[utoipa::path(get, path = "/v1/analytics/hardware/compatibility", tag = "analytics", responses((status = 200, description = "硬件兼容性统计")))]
async fn analytics_hardware_compat(
    State(state): State<AppState>,
) -> Result<Json<Vec<telemetry_storage::HardwareCompatStat>>, (StatusCode, Json<ApiError>)> {
    let storage = require_storage(&state)?;
    storage
        .hardware_compatibility(50)
        .await
        .map(Json)
        .map_err(db_err)
}

fn db_err(e: telemetry_storage::StorageError) -> (StatusCode, Json<ApiError>) {
    error!(error = %e, "分析查询失败");
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(ApiError {
            error: "storage_error".to_string(),
            message: "分析查询失败".to_string(),
        }),
    )
}

pub async fn serve(config: AppConfig) -> anyhow::Result<()> {
    let addr: SocketAddr = config.server.listen_addr.parse()?;

    let storage = if config.database.enabled {
        info!("数据库已启用，正在连接 PostgreSQL...");
        let storage = Storage::connect(&config.database).await?;
        storage.migrate("migrations").await?;
        info!("数据库迁移完成");
        Some(storage)
    } else {
        warn!("数据库未启用：上报将仅校验不持久化（仅适用于本地开发/联调）");
        None
    };

    let rate_limiter = Arc::new(rate_limit::RateLimiter::new(
        config.limits.rate_limit_per_minute,
        config.limits.adaptive_rate_limiting,
    ));

    let tls_enabled = config.tls.enabled;
    let tls_cert = config.tls.cert_path.clone();
    let tls_key = config.tls.key_path.clone();

    let state = AppState {
        config: Arc::new(config),
        storage,
        rate_limiter,
    };
    let app = build_router(state).into_make_service_with_connect_info::<SocketAddr>();

    if tls_enabled {
        let cert_path = tls_cert.ok_or_else(|| anyhow::anyhow!("TLS 已启用但缺少 cert_path"))?;
        let key_path = tls_key.ok_or_else(|| anyhow::anyhow!("TLS 已启用但缺少 key_path"))?;
        info!("WenKernel Telemetry 正在监听 https://{}", addr);
        let rustls_config =
            axum_server::tls_rustls::RustlsConfig::from_pem_file(cert_path, key_path).await?;
        let handle = axum_server::Handle::new();
        let shutdown_handle = handle.clone();
        tokio::spawn(async move {
            shutdown_signal().await;
            shutdown_handle.graceful_shutdown(Some(std::time::Duration::from_secs(10)));
        });
        axum_server::bind_rustls(addr, rustls_config)
            .handle(handle)
            .serve(app)
            .await?;
    } else {
        let listener = tokio::net::TcpListener::bind(addr).await?;
        info!("WenKernel Telemetry 正在监听 http://{}", addr);
        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;
    }
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("安装 Ctrl+C 处理器失败");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("安装 SIGTERM 处理器失败")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("收到关闭信号，开始优雅停机");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use http_body_util::BodyExt;
    use serde_json::json;
    use tower::ServiceExt;
    use uuid::Uuid;

    fn test_state() -> AppState {
        let config = AppConfig::default();
        AppState {
            rate_limiter: Arc::new(rate_limit::RateLimiter::new(
                config.limits.rate_limit_per_minute,
                config.limits.adaptive_rate_limiting,
            )),
            config: Arc::new(config),
            storage: None,
        }
    }

    fn base_envelope(module: &str, data: serde_json::Value) -> serde_json::Value {
        json!({
            "schema_version": "1.0",
            "report_id": Uuid::new_v4(),
            "device_id": Uuid::new_v4(),
            "boot_id": Uuid::new_v4(),
            "timestamp": "2026-12-29T00:00:00Z",
            "system": {
                "kernel_version": "6.8.0-wenkernel",
                "os_version": "WenOS 0.1.0",
                "arch": "x86_64"
            },
            "module": {
                "name": module,
                "version": "1.0.0"
            },
            "data": data
        })
    }

    #[tokio::test]
    async fn status_endpoint_returns_ok() {
        let app = build_router(test_state());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/status")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["status"], "ok");
        assert_eq!(json["api_version"], "v1");
    }

    #[tokio::test]
    async fn policy_endpoint_returns_draft() {
        let app = build_router(test_state());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/policy")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn openapi_endpoint_returns_json() {
        let app = build_router(test_state());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/openapi.json")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert!(json["paths"]["/v1/telemetry/hardware"].is_object());
    }

    #[tokio::test]
    async fn hardware_ingest_accepts_valid_payload() {
        let app = build_router(test_state());
        let payload = base_envelope(
            "hardware",
            json!({
                "cpu": {"vendor": "GenuineIntel", "model": "X", "cores": 8, "threads": 16},
                "memory": {"total_bytes": 16000000000u64},
                "pci_devices": [],
                "usb_devices": [],
                "storage_controllers": []
            }),
        );
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/hardware")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let body = resp.into_body().collect().await.unwrap().to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(json["accepted"], true);
        assert_eq!(json["module"], "hardware");
    }

    #[tokio::test]
    async fn hardware_ingest_rejects_module_mismatch() {
        let app = build_router(test_state());
        let payload = base_envelope(
            "kernel",
            json!({
                "cpu": {"vendor": "GenuineIntel", "model": "X", "cores": 8, "threads": 16},
                "memory": {"total_bytes": 16000000000u64},
                "pci_devices": [],
                "usb_devices": [],
                "storage_controllers": []
            }),
        );
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/hardware")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn crash_ingest_rejects_extra_fields() {
        let app = build_router(test_state());
        let payload = base_envelope(
            "crash",
            json!({"crash_type": "panic", "error_code": "E001", "extra": "not allowed"}),
        );
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/crash")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(
            resp.status() == StatusCode::UNPROCESSABLE_ENTITY
                || resp.status() == StatusCode::BAD_REQUEST
        );
    }

    #[tokio::test]
    async fn crash_ingest_accepts_minimal_payload() {
        let app = build_router(test_state());
        let payload = base_envelope(
            "crash",
            json!({"crash_type": "panic", "error_code": "E001"}),
        );
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/crash")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn rate_limit_blocks_excess_telemetry_requests() {
        let mut config = AppConfig::default();
        config.limits.rate_limit_per_minute = 2;
        config.limits.adaptive_rate_limiting = false;
        let state = AppState {
            rate_limiter: Arc::new(rate_limit::RateLimiter::new(2, false)),
            config: Arc::new(config),
            storage: None,
        };
        let app = build_router(state);

        for i in 0..3 {
            let payload = base_envelope(
                "crash",
                json!({"crash_type": "panic", "error_code": "E001"}),
            );
            let req = Request::builder()
                .method("POST")
                .uri("/v1/telemetry/crash")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                .unwrap();
            let resp = app.clone().oneshot(req).await.unwrap();
            if i < 2 {
                assert_eq!(resp.status(), StatusCode::OK, "第 {} 次请求应通过", i + 1);
            } else {
                assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
            }
        }
    }

    #[tokio::test]
    async fn disabled_module_is_rejected() {
        let mut config = AppConfig::default();
        config.modules.crash = false;
        let state = AppState {
            rate_limiter: Arc::new(rate_limit::RateLimiter::new(120, false)),
            config: Arc::new(config),
            storage: None,
        };
        let app = build_router(state);
        let payload = base_envelope(
            "crash",
            json!({"crash_type": "panic", "error_code": "E001"}),
        );
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/crash")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn invalid_payload_is_rejected() {
        let app = build_router(test_state());
        let payload = base_envelope("crash", json!({"crash_type": "", "error_code": "E001"}));
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/v1/telemetry/crash")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_vec(&payload).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn analytics_overview_requires_storage() {
        let app = build_router(test_state());
        let resp = app
            .oneshot(
                Request::builder()
                    .uri("/v1/analytics/overview")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    }
}
