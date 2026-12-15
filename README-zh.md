# SkillShub

[English](README.md) | 中文说明

> 一个适合本地化部署的 AI Skill Hub，支持通过 Web 界面和 `skhub` CLI 发布、浏览、评分、版本管理与安装技能。

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.94-orange.svg)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/react-19-61DAFB.svg)](https://react.dev/)
[![Node.js](https://img.shields.io/badge/node.js-22+-339933.svg)](https://nodejs.org/)

## 项目简介

SkillShub 是一个本地优先、自托管的技能平台，适合个人、团队和组织搭建自己的私有 AI skill registry。
当前仓库包含：

- Rust 后端 API，提供认证、技能管理、版本、评论、收藏、评分和 registry bundle 分发
- React 前端，用于浏览和管理技能
- Rust CLI，命令名为 `skhub`，可把技能安装到 Codex、Cursor、Claude Code 和 OpenClaw 项目中

## 当前状态

- 后端已实现，并带有自动化测试
- 前端已实现，并接入后端 API
- Rust CLI 已实现 `config`、`login`、`logout`、`whoami`、`package`、`publish`、`install`、`uninstall`、`list` 和 `search`
- 已提供完整 Docker Compose 部署方式

## 核心能力

- 技能发布与版本管理
- 技能浏览、搜索、评论、收藏、评分
- 通过 registry API 分发 canonical bundle
- 在当前项目中安装技能：
  `skhub install <slug> --codex|--cursor|--claude|--openclaw`
- 浏览和搜索已发布技能：
  `skhub list [--category <分类>] [--sort <排序字段>]`
  `skhub search <关键词>`
- 配置 registry 地址：
  `skhub config`
  `skhub config set-repo <url>`
  `skhub config show`

## 当前架构

运行时组件：

- `frontend`：React + Vite UI，容器内由 Nginx 提供服务
- `backend`：Rust + Axum API，提供 OpenAPI JSON
- `postgres`：主数据库
- `redis`：缓存
- `cli`：本地 `skhub` 命令，用于项目级技能安装

当前安装分发接口：

- `GET /api/registry/skills/:slug`
- `GET /api/registry/skills/:slug/versions/:version/bundle`

## 快速开始

五分钟走通全流程：启动服务、创建管理员、发布自带示例 skill、再把它装进一个临时项目。

### 环境要求

- Docker 24+
- Docker Compose v2
- Rust 1.94+ 和 Cargo（只在需要从源码编译 `skhub` CLI 时才要）

### 1. 克隆仓库

```bash
git clone https://github.com/heibailouzhu/skillshub.git
cd skillshub
```

### 2. 设置强 JWT 密钥和管理员账号

复制根目录的环境变量模板并填入真实值（`.env` 已进 git 忽略，千万别提交真实
密钥）。必填变量缺失或为空时 Compose 拒绝启动；`JWT_SECRET` 是占位值或短于
32 个字符时后端也会拒绝启动：

```bash
cp .env.example .env
openssl rand -hex 32   # JWT_SECRET——把输出粘贴进 .env
openssl rand -hex 16   # POSTGRES_PASSWORD——把输出粘贴进 .env
```

（`backend/.env.example` 只用于在 Docker 之外本地跑后端：
`cp backend/.env.example backend/.env`。）

再把三个管理员初始化变量加进 `docker-compose.yml` 的 `backend` →
`environment`——它们不在根目录 `.env` 模板里：

```yaml
environment:
  ADMIN_USERNAME: admin
  ADMIN_EMAIL: admin@example.com
  ADMIN_PASSWORD: <强密码，至少 12 个字符>
```

说明：

- 三个变量齐全时，后端首次启动会创建该管理员账号。
- 如果同名或同邮箱的用户已存在，后端会把该用户升级为 `is_admin = true`。
- `ADMIN_PASSWORD` 至少 12 个字符。
- 缺任何一个变量都会跳过管理员初始化。

### 3. 启动服务

```bash
docker compose up -d --build
```

启动后可访问：

- 前端：`http://localhost`
- 后端健康检查：`http://localhost:8080/health`
- OpenAPI JSON：`http://localhost:8080/api/docs/openapi.json`

### 4. 发布示例 skill

先编译一次 CLI：

```bash
cd cli
cargo build --release
```

把 CLI 指向本地后端（CLI 默认仓库地址就是 `http://127.0.0.1:8080`，和 Compose
的后端同一个端口，不用改），用刚初始化的管理员登录，再发布自带的示例。
标题和版本从 `examples/hello-skill/SKILL.md` 的 frontmatter 读取，不需要加
`--title`；发布后立即生效，可以直接安装：

```bash
./target/release/skhub login -u admin -p <你的 ADMIN_PASSWORD>
./target/release/skhub publish --from ../examples/hello-skill
```

也可以改在 `http://localhost` 的 Web 界面里发布同一个 skill。

### 5. 把它装进一个临时项目

```bash
mkdir -p /tmp/my-project && cd /tmp/my-project
/path/to/skillshub/cli/target/release/skhub install hello-skill --codex
```

这会把 skill 写到 `.codex/skills/hello-skill/`，并在 `.codex/AGENTS.md` 里加一段
受管引用块。把 `--codex` 换成 `--cursor`、`--claude` 或 `--openclaw` 即可装到
其他目标；完整命令见 [docs/CLI-RUST.md](docs/CLI-RUST.md)。

## 本地开发

后端、前端和 CLI 的本地开发流程见 [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)。

常用命令：

```bash
# backend
cd backend
cargo test

# frontend
cd frontend
npm install
npm run dev

# cli
cd cli
npm install
npm test
npm run build
```

## 文档

- [架构设计](docs/ARCHITECTURE.md)
- [容器化部署](docs/DEPLOYMENT.md)
- [开发与测试环境](docs/DEVELOPMENT.md)
- [贡献指南](CONTRIBUTING.md)

## 项目结构

```text
skillshub/
├── backend/            # Rust 后端 API 与迁移
├── frontend/           # React 前端
├── cli/                # skhub CLI
├── docs/               # 当前项目文档
├── docker-compose.yml  # 全栈部署入口
├── README.md
└── README-zh.md
```

## 许可证

本项目基于 [MIT License](LICENSE) 开源。
