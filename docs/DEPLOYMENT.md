# 部署与自托管指南

本服务可由 JiYunTech 官方运营，也可由社区/发行版独立自托管。两种模式使用同一开源代码。

## 1. 前置条件

- PostgreSQL（推荐启用持久化时必须）
- Redis（可选，当前版本未强制依赖）
- TLS 证书（生产环境必须启用 HTTPS；可由反向代理终止）

## 2. 配置

1. 复制示例配置：
   - `config/telemetry.example.toml`（通用）
   - `config/telemetry.docker.example.toml`（Docker Compose 示例）
2. 修改 `server.listen_addr` / `public_base_url`
3. 设置 `database.enabled=true` 和 `database.url`（不要提交真实凭据）
4. 按需设置 `tls.*`、`limits.*`、`retention.*`、`modules.*`
5. 生产配置与源码仓库分离

## 3. 本地/裸机运行

```bash
cargo build --release -p telemetry-api
./target/release/telemetry-api /etc/wen-telemetry/telemetry.toml
```

注意：启用数据库时请在包含 `migrations/` 的工作目录启动（或将 migrations 目录部署到工作目录）。

健康检查：

```bash
curl -fsS http://127.0.0.1:8080/v1/status
```

## 4. Docker Compose（自托管示例）

文件：`deploy/docker/docker-compose.yml`

```bash
docker compose -f deploy/docker/docker-compose.yml up --build
```

说明：
- 默认挂载 `config/telemetry.docker.example.toml` 为容器内配置
- 示例密码 `change_me` 仅用于本地演示，生产环境必须替换
- PostgreSQL 数据使用 named volume `pgdata`

## 5. systemd（裸机部署示例）

文件：`deploy/systemd/telemetry-api.service`

建议布局：
- 二进制：`/opt/wen-telemetry/telemetry-api`
- 配置：`/etc/wen-telemetry/telemetry.toml`
- 迁移目录：`/opt/wen-telemetry/migrations/`

安装示例：

```bash
sudo useradd --system --home /opt/wen-telemetry --shell /usr/sbin/nologin telemetry
sudo mkdir -p /opt/wen-telemetry /etc/wen-telemetry
sudo cp target/release/telemetry-api /opt/wen-telemetry/
sudo cp -r migrations /opt/wen-telemetry/
sudo cp config/telemetry.example.toml /etc/wen-telemetry/telemetry.toml
sudo cp deploy/systemd/telemetry-api.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now telemetry-api
```

## 6. TLS

- 生产环境必须使用 HTTPS
- 可选方式 A：反向代理（Nginx/Caddy）终止 TLS，后端监听本地 HTTP
- 可选方式 B：服务原生 TLS（`tls.enabled=true` + `cert_path`/`key_path`）

## 7. 迁移与升级

- 服务启动时自动执行 `migrations/` 中的 SQL 迁移
- 升级前备份数据库
- 数据库 schema 变更应使用新增迁移文件（版本化，不回写历史迁移）

## 8. 运维检查

- 健康检查：`GET /v1/status`
- OpenAPI：`GET /v1/openapi.json`
- 日志：`logging.level` / `logging.json`

## 9. 已知限制（当前版本）

- 限流为单机内存实现（Redis 分布式限流未接入）
- 统计接口无鉴权/分页/缓存（公开聚合场景）
- 未在本环境执行真实 PostgreSQL/TLS/Docker 端到端集成验证

