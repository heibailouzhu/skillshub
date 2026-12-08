# SkillShub 容器化部署

## 概览

本仓库使用根目录 `docker-compose.yml` 启动完整栈：

- `postgres`
- `redis`
- `backend`
- `frontend`

默认端口（宿主机可见的只有这两个）：

- 前端：`80`
- 后端：`8080`
- PostgreSQL 和 Redis 默认不对宿主机暴露，只在 compose 内部网络里互通；本地调试才临时加 `127.0.0.1:5432:5432` / `127.0.0.1:6379:6379` 的回环映射。

## 前置要求

- Docker 24+
- Docker Compose v2

## 启动步骤

```bash
git clone https://github.com/heibailouzhu/skillshub.git
cd skillshub
cp .env.example .env
# 把 .env 里的 POSTGRES_PASSWORD 和 JWT_SECRET 换成你自己的强随机值：
#   openssl rand -hex 32
docker compose up -d --build
```

注意：`POSTGRES_PASSWORD` 和 `JWT_SECRET` 没有默认值，`.env` 里缺了或空着，
compose 会直接拒绝启动；`JWT_SECRET` 少于 32 个字符或像占位符，后端启动时也会
拒绝。`.env` 已加入 `.gitignore`，不要提交。

上传的技能包存在 `skillshub_storage` 这个 named volume（挂到后端容器的
`/app/storage`），`docker compose down` 不会丢包；只有 `down -v` 会删卷。

首次启动后可检查：

```bash
docker compose ps
docker compose logs -f backend
docker compose logs -f frontend
```

## 访问入口

- 前端首页：`http://localhost`
- 后端健康检查：`http://localhost:8080/health`
- OpenAPI JSON：`http://localhost:8080/api/docs/openapi.json`

说明：

- `frontend` 容器暴露在 `80`
- `backend` 容器直接暴露在 `8080`
- 容器间连接使用 compose 内部网络

## 配置

`docker-compose.yml` 里没有写死的密码或密钥，全部来自项目根目录的 `.env`：

- PostgreSQL 用户：`skillshub`（固定）
- PostgreSQL 密码：`.env` 里的 `POSTGRES_PASSWORD`
- PostgreSQL 数据库：`skillshub`
- Redis 地址：`redis://redis:6379`（仅内部网络）
- Backend 数据库地址：`postgresql://skillshub:${POSTGRES_PASSWORD}@postgres:5432/skillshub`
- `JWT_SECRET`：`.env` 里提供，至少 32 个字符，不能是占位符

管理员账号不在 `.env` 模板里，首次启动前在 `docker-compose.yml` 的
`backend` → `environment` 里另加 `ADMIN_USERNAME` / `ADMIN_EMAIL` /
`ADMIN_PASSWORD`（至少 12 个字符）；三项缺任何一项都会跳过管理员初始化。

## 常用运维命令

启动：

```bash
docker compose up -d
```

重建：

```bash
docker compose up -d --build
```

停止：

```bash
docker compose down
```

删除数据卷：

```bash
docker compose down -v
```

查看日志：

```bash
docker compose logs -f
docker compose logs -f backend
docker compose logs -f frontend
docker compose logs -f postgres
docker compose logs -f redis
```

进入容器：

```bash
docker compose exec backend sh
docker compose exec postgres psql -U skillshub -d skillshub
docker compose exec redis redis-cli
```

## 健康检查

当前 compose 已为主要服务配置健康检查：

- `postgres`: `pg_isready`
- `redis`: `redis-cli ping`
- `backend`: `curl http://127.0.0.1:8080/health`
- `frontend`: `wget --spider http://localhost/`

如果 `frontend` 未正常启动，先看：

```bash
docker compose logs -f frontend
docker compose logs -f backend
```

如果 `backend` 未正常启动，重点检查：

- `DATABASE_URL`
- `REDIS_URL`
- `JWT_SECRET`
- 数据库连接状态

## 升级与回滚

拉取新代码后：

```bash
git pull
docker compose up -d --build
```

如果需要回滚到旧镜像或旧代码版本，先切回目标代码，再重新执行：

```bash
docker compose up -d --build
```

## 故障排查

### 前端能打开，API 不通

优先检查：

- `backend` 容器是否健康
- 浏览器请求是否打到 `http://localhost:8080`
- 前端环境变量是否错误覆盖了 `VITE_API_BASE_URL`

### Backend 启动失败

优先检查：

- `.env` 里 `POSTGRES_PASSWORD` / `JWT_SECRET` 是否填了（缺了 compose 直接拒绝启动）
- `JWT_SECRET` 是否至少 32 个字符、不是占位符（后端启动时会校验并拒绝）
- PostgreSQL 是否健康
- 数据库账号密码是否与 compose 一致
- `JWT_SECRET` 是否已设置

### CLI 连接本地部署实例

本地部署后可直接配置 CLI 指向当前服务：

```bash
cd your-project
skhub config
# 或
skhub config set-repo http://127.0.0.1:8080
```

简写命令同样可用：

```bash

```
