# 配置说明

配置格式：TOML。示例文件：`config/telemetry.example.toml`。

## 加载优先级

1. 命令行第一个参数（配置文件路径）
2. 环境变量 `TELEMETRY_CONFIG`
3. 内置默认值（仅适用于本地开发）

## 配置项

### `[server]`
- `listen_addr`：监听地址，默认 `0.0.0.0:8080`
- `public_base_url`：对外公开基础 URL

### `[database]`
- `enabled`：是否启用 PostgreSQL 持久化（默认 `false`；启用后启动时会连接数据库并执行迁移）
- `url`：PostgreSQL 连接串（**不要提交真实凭据**）
- `max_connections`：连接池大小
- `connect_timeout_seconds`：连接超时

### `[redis]`（可选）
- `enabled`：是否启用
- `url`：Redis 连接串

### `[tls]`
- `enabled`：是否启用 TLS
- `cert_path` / `key_path`：启用 TLS 时必须同时配置

### `[limits]`
- `max_request_body_bytes`：单请求体最大字节数（默认 256 KiB，最大 8 MiB）
- `rate_limit_per_minute`：每 IP 每分钟请求数（基础限额）
- `adaptive_rate_limiting`：是否启用自适应限流

### `[retention]`
- `raw_telemetry_days`：原始遥测保留天数
- `aggregate_days`：聚合统计保留天数

### `[logging]`
- `level`：`trace|debug|info|warn|error`
- `json`：是否输出 JSON 日志

### `[modules]`
- `hardware/kernel/performance/filesystem/network/compatibility/crash`：模块开关（控制对应模块是否接收）

### `[metadata]`
- `service_name`：服务名
- `deployment_mode`：`official_hosted` 或 `self_hosted`
- `operator_name` / `contact_email`：运营方信息
- `policy_version`：策略版本号

## 安全注意事项

- 生产配置与源码仓库分离。
- 不要提交真实凭据、私钥、证书。
- 示例配置中的占位值必须替换后再用于生产。


