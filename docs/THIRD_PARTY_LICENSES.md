# 第三方依赖许可证说明

本项目许可证：Apache-2.0（见根目录 `LICENSE`）。

> 本文件为当前工作区依赖的人工整理清单（基于 `cargo metadata` 直接依赖与常见传递依赖观察）。在发布正式版本前，应通过自动化工具（如 `cargo deny` / `cargo about`）生成完整传递依赖清单并纳入 CI。

## 直接依赖（workspace）

| 依赖 | 用途 | 许可证（SPDX） |
|---|---|---|
| axum | HTTP API 框架 | MIT |
| tokio | 异步运行时 | MIT |
| serde / serde_json | 序列化/反序列化 | MIT OR Apache-2.0 |
| toml | 配置解析 | MIT OR Apache-2.0 |
| tracing / tracing-subscriber | 日志与追踪 | MIT |
| tower-http | HTTP 中间件（限流/trace） | MIT |
| utoipa | OpenAPI 生成 | MIT OR Apache-2.0 |
| uuid | UUID 类型 | Apache-2.0 OR MIT |
| time | 时间类型与 RFC3339 | MIT OR Apache-2.0 |
| thiserror | 错误派生 | MIT OR Apache-2.0 |
| anyhow | 应用级错误 | MIT OR Apache-2.0 |

## 开发/测试依赖

| 依赖 | 用途 | 许可证（SPDX） |
|---|---|---|
| tower | 测试 ServiceExt | MIT |
| http-body-util | 测试响应体读取 | MIT |

## 合规要求

- 在 CI 中生成完整传递依赖许可证报告。
- 对许可证不兼容或来源不明的依赖进行审查与替换。
- 发布制品时附带必要的许可证/NOTICE 信息。

