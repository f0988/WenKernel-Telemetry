# WenKernel Telemetry

WenKernel Telemetry 是 JiYunTech 维护的开源遥测基础设施服务端，用于接收 WenKernel 及基于 WenKernel 的操作系统上报的可选遥测数据。

本仓库采用 **Apache License 2.0** 开源许可。官方公开服务与社区自托管服务使用同一套开源代码。

## 项目概览

- Rust workspace 模块化实现（`telemetry-core` / `telemetry-config` / `telemetry-modules` / `telemetry-storage` / `telemetry-api`）
- TOML 配置系统（含示例配置与校验）
- 基于 Axum 的 API 服务（支持 HTTP；配置 TLS 后可启用 HTTPS）
- 端点：`GET /v1/status`、`GET /v1/policy`（草案占位）、`GET /v1/openapi.json`
- 7 个遥测接收路由（严格信封校验 + 模块 payload 语义校验）：
  - `POST /v1/telemetry/hardware`
  - `POST /v1/telemetry/kernel`
  - `POST /v1/telemetry/performance`
  - `POST /v1/telemetry/filesystem`
  - `POST /v1/telemetry/network`
  - `POST /v1/telemetry/compatibility`
  - `POST /v1/telemetry/crash`
- PostgreSQL 存储（`database.enabled=true` 时启用），启动时自动执行迁移
- `report_id` 唯一约束 + `ON CONFLICT DO NOTHING` 幂等入库
- 内存自适应限流（按 IP，遥测写入接口；全局压力升高时自动收紧）
- 安全校验：请求体大小限制、严格 JSON（拒绝未知字段）、字段长度限制、参数化 SQL、错误信息脱敏
- 模块开关生效（`modules.*`）
- 公共统计接口（总览/内核版本/OS 版本/硬件兼容性聚合）
- Docker / Docker Compose / systemd 部署示例与自托管文档

## 快速开始（本地开发）

前置要求：

- Rust stable
- PostgreSQL（启用数据库持久化时）

运行：

```bash
cargo run -p telemetry-api
```

使用自定义配置：

```bash
cargo run -p telemetry-api -- ./config/telemetry.toml
```

导出 OpenAPI：

```bash
cargo run -p telemetry-api -- --dump-openapi > docs/openapi.json
```

## 文档

- `docs/ARCHITECTURE.md`：架构与模块边界
- `docs/API.md`：API 与信封说明
- `docs/CONFIGURATION.md`：配置项说明
- `docs/SCHEMAS.md`：Schema 版本与来源
- `docs/DEPLOYMENT.md`：部署与自托管指南
- `docs/THIRD_PARTY_LICENSES.md`：第三方依赖许可证清单
- `docs/openapi.json`：OpenAPI 3.1 导出
- `deploy/docker/`：Dockerfile 与 Compose 示例
- `deploy/systemd/telemetry-api.service`：systemd 单元示例

## 配置与安全

- 示例配置：`config/telemetry.example.toml`
- 不要将包含真实凭据的生产配置提交到仓库
- 不要提交私钥、证书、真实设备记录
- 开源代码不等同于用户已同意采集

## 许可证

Copyright 2026 JiYunTech.

本项目基于 Apache License 2.0 发布，详见 [LICENSE](./LICENSE) 与 [NOTICE](./NOTICE)。
