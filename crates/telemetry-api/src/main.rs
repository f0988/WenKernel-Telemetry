use telemetry_config::AppConfig;
use tracing_subscriber::EnvFilter;

fn init_tracing(config: &AppConfig) {
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(config.logging.level.clone()));

    let builder = tracing_subscriber::fmt().with_env_filter(env_filter);
    if config.logging.json {
        builder.json().init();
    } else {
        builder.init();
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 支持导出 OpenAPI（用于文档/CI）
    if std::env::args().any(|a| a == "--dump-openapi") {
        println!("{}", telemetry_api::openapi_json_pretty()?);
        return Ok(());
    }

    // 配置路径优先级：命令行第一个参数 > TELEMETRY_CONFIG 环境变量 > 内置默认值
    let config_path = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("TELEMETRY_CONFIG").ok());

    let config = match config_path {
        Some(path) => {
            eprintln!("正在加载配置文件: {}", path);
            AppConfig::load_from_file(&path)?
        }
        None => {
            eprintln!("未指定配置文件，使用内置默认配置（仅适用于本地开发）");
            let cfg = AppConfig::default();
            cfg.validate()?;
            cfg
        }
    };

    init_tracing(&config);
    telemetry_api::serve(config).await
}
