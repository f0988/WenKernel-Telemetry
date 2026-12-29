# Schema 说明

## 版本策略

- 当前信封 `schema_version`：`"1.0"`
- 服务端对 `schema_version` 进行严格校验；不支持的版本返回 `400`。
- 模块负载使用强类型 + `deny_unknown_fields`，未知字段会被拒绝。

## 文件

- `schemas/v1-envelope.json`：通用信封
- `schemas/v1-hardware.json`
- `schemas/v1-kernel.json`
- `schemas/v1-performance.json`
- `schemas/v1-filesystem.json`
- `schemas/v1-network.json`
- `schemas/v1-compatibility.json`
- `schemas/v1-crash.json`

## 权威来源

- 运行时/机器可读：`GET /v1/openapi.json`（见 `docs/openapi.json`）
- Rust 类型定义：`crates/telemetry-core`、`crates/telemetry-modules`

当 JSON Schema 与 Rust/OpenAPI 出现不一致时，应以 Rust 类型与 OpenAPI 生成结果为准，并同步修正 JSON Schema（后续应增加自动一致性检查）。
