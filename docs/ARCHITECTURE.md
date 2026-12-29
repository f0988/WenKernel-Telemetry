# 架构说明

## 总体形态

当前采用**模块化单体（Modular Monolith）**，单进程提供 HTTP API；后续在不破坏模块边界的前提下演进。

## Workspace 结构

- `crates/telemetry-core`：共享类型（信封、系统/模块信息、响应/错误、校验）
- `crates/telemetry-config`：TOML 配置加载与校验
- `crates/telemetry-modules`：各遥测模块的独立负载 schema（严格类型）
- `crates/telemetry-storage`：PostgreSQL 连接、迁移、幂等写入与基础查询
- `crates/telemetry-api`：Axum 路由、OpenAPI、服务启动入口

目录说明：`migrations/` 存放数据库迁移；`deploy/` 存放部署示例；`schemas/` 存放 JSON Schema。

## 请求处理（当前）

1. Axum 接收 JSON 请求（`tower-http` 请求体大小限制）
2. 按路由反序列化为 `TelemetryEnvelope<T>`（模块负载 `deny_unknown_fields`）
3. 执行信封语义校验（`schema_version`、模块名匹配、关键字段非空）
4. 返回接收回执；若启用数据库则写入 PostgreSQL（`report_id` 唯一约束幂等）

## 扩展方向

- Redis 分布式限流/协调
- 更细粒度的统计与分析接口
- 更完整的运维与自动化发布流程


