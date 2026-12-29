# 贡献指南

感谢你对 WenKernel Telemetry 的关注。

## 基本原则

- 所有贡献默认以 Apache-2.0 许可提交。
- 不要提交生产凭据、私钥、真实设备记录或私有基础设施配置。
- 保持变更与现有代码结构、命名和风格一致。
- 不要在未验证的情况下声称测试通过。

## 开发流程

1. Fork 或创建分支。
2. 进行小而清晰的修改。
3. 运行必要检查：

```bash
cargo fmt --check
cargo check
cargo test
cargo clippy
```

4. 在提交说明中描述变更动机、影响范围与验证结果。

## 代码要求

- 使用 Rust stable。
- 避免不必要的 `unsafe`。
- 错误信息不得泄露敏感内部细节。
- 新增接口需同步更新文档与 schema（适用时）。
- 数据库变更需使用版本化迁移。

## 安全问题

请勿在公开 Issue 中披露未修复的安全漏洞。请参阅 [SECURITY.md](./SECURITY.md)。

