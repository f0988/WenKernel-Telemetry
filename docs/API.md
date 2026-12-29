# API 文档（v1）

基础地址（官方默认）：`https://telemetry.wjm.nki.pw`

当前实现状态：API 已提供严格校验、可选 PostgreSQL 持久化、幂等入库、自适应限流与公共统计接口；当 `database.enabled=false` 时仅校验不持久化。

## 端点

| 方法 | 路径 | 说明 |
|---|---|---|
| GET | `/v1/status` | 服务状态 |
| GET | `/v1/policy` | 隐私策略（当前为草案占位） |
| GET | `/v1/openapi.json` | OpenAPI 3.1（代码生成） |
| POST | `/v1/telemetry/hardware` | 硬件遥测 |
| POST | `/v1/telemetry/kernel` | 内核遥测 |
| POST | `/v1/telemetry/performance` | 性能遥测 |
| POST | `/v1/telemetry/filesystem` | 文件系统遥测 |
| POST | `/v1/telemetry/network` | 网络遥测 |
| POST | `/v1/telemetry/compatibility` | 兼容性遥测 |
| POST | `/v1/telemetry/crash` | 崩溃遥测 |

## 通用信封

所有遥测上报必须包含：

- `schema_version`：当前支持 `"1.0"`
- `report_id`：UUID（单条上报唯一 ID）
- `device_id`：UUID（客户端匿名设备 ID）
- `boot_id`：UUID（本次启动唯一 ID）
- `timestamp`：UTC RFC3339 时间戳
- `system`：`kernel_version` / `os_version` / `arch`
- `module`：`name` / `version`（`name` 必须与路由匹配）
- `data`：模块专属负载（严格 schema，拒绝未知字段）

## 示例（crash）

```json
{
  "schema_version": "1.0",
  "report_id": "550e8400-e29b-41d4-a716-446655440000",
  "device_id": "11111111-1111-4111-8111-111111111111",
  "boot_id": "22222222-2222-4222-8222-222222222222",
  "timestamp": "2026-12-29T00:00:00Z",
  "system": {
    "kernel_version": "6.8.0-wenkernel",
    "os_version": "WenOS 0.1.0",
    "arch": "x86_64"
  },
  "module": {
    "name": "crash",
    "version": "1.0.0"
  },
  "data": {
    "crash_type": "panic",
    "error_code": "E_KMEM_OOM"
  }
}
```

## 幂等行为

- 同一 `report_id` 重复上报时，服务返回成功回执（`accepted=true`），并标记为重复忽略（数据库唯一约束 + `ON CONFLICT DO NOTHING`）。

## 错误行为

- `400 Bad Request`：信封语义校验失败（如 `schema_version` 不支持、模块名不匹配、关键字段为空）
- `422 Unprocessable Entity`：JSON 结构/类型错误或包含未知字段（由严格反序列化触发）
- `413 Payload Too Large`：超出请求体大小限制

## OpenAPI

- 运行时：`GET /v1/openapi.json`
- 静态导出：`docs/openapi.json`
- 导出命令：`cargo run -p telemetry-api -- --dump-openapi > docs/openapi.json`



