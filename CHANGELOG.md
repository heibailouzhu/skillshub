# Changelog

All notable changes to this project will be documented in this file.
本项目的所有重要更改都将记录在此文件中。

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
本项目遵循 [语义化版本](https://semver.org/lang/zh-CN/)规范。

---

## [Unreleased]

### Added / 新增
- User authentication with JWT / 基于 JWT 的用户认证
- Skill CRUD operations / 技能增删改查操作
- Search and filtering / 搜索和过滤功能
- Comment system / 评论系统
- Favorite and rating features / 收藏和评分功能
- Version management for skills / 技能版本管理
- Responsive web UI / 响应式 Web 界面
- Skill ratings table (`skill_ratings`, migration `006_add_skill_ratings.sql`) with trigger-synced `rating_avg` / `rating_count` / 评分表 `skill_ratings`（migration `006_add_skill_ratings.sql`），触发器同步 `rating_avg` / `rating_count`
- Minimal example skill `examples/hello-skill` (`SKILL.md` + `_meta.json`), installable with `skhub install hello-skill --codex` / 最小示例 skill `examples/hello-skill`（`SKILL.md` + `_meta.json`），可用 `skhub install hello-skill --codex` 安装
- Rating NOT NULL constraint (`007_add_skill_ratings_not_null.sql`) / 评分 `rating` 列补 `NOT NULL`（migration `007`）
- `skhub list` and `skhub search <keyword>` commands for browsing published skills from the CLI / CLI 新增 `skhub list` 与 `skhub search <keyword>`，可在命令行浏览和搜索已发布技能
- Relevance-ranked search: listing search now matches the full-text `search_vector` (migration `002`) OR trigram-indexed substring match (new migration `008_search_trigram.sql`, `pg_trgm`), ranked by `ts_rank` + title similarity when no explicit sort is chosen; LIKE wildcards in the query are escaped / 搜索按相关性排序：列表搜索改为全文 `search_vector`（migration `002`）或三元组索引子串匹配（新增 migration `008_search_trigram.sql`，`pg_trgm`），未指定排序时按 `ts_rank` + 标题相似度排，查询里的 LIKE 通配符已转义

### Changed / 更改
- Initial release / 初始版本
- Skill archive storage is persisted in a named Docker volume, so uploads survive container recreation / 技能包存储改为命名卷持久化，容器重建后上传内容不丢失
- Default secrets tightened: the shipped `JWT_SECRET` placeholder must be replaced with a generated secret before first start / 默认密钥收紧：自带 `JWT_SECRET` 占位值须在首次启动前替换为生成的强密钥
- 5-minute quickstart in README.md / README-zh.md (strong secret generation, admin bootstrap, publish the example skill, install it into a scratch project) / README.md / README-zh.md 增加 5 分钟快速开始（生成强密钥、初始化管理员、发布示例 skill、装进临时项目）
- Fixed the Codex install path in docs/ARCHITECTURE.md (`.agents/skills/` → `.codex/skills/`) and the Claude Code path (`.skhub/claude/*` → `.claude/skills/`) to match `cli/src/install.rs` / 修正 docs/ARCHITECTURE.md 里的安装路径（Codex `.agents/skills/` → `.codex/skills/`，Claude Code `.skhub/claude/*` → `.claude/skills/`），与 `cli/src/install.rs` 一致
- CLI default repository is now `http://127.0.0.1:8080` (was `:3000`, where nothing listens), matching the backend's actual port; OpenAPI dev server URL and integration-test default updated the same way / CLI 默认仓库地址改为 `http://127.0.0.1:8080`（原来是 `:3000`，那个端口根本没服务），与后端实际端口一致；OpenAPI 开发地址与集成测试默认值同步改掉
- `docs/DEPLOYMENT.md` rewritten to match the new compose file: secrets are required via `.env`, Postgres/Redis are not exposed to the host, storage survives `docker compose down` / `docs/DEPLOYMENT.md` 按新 compose 重写：密钥必须经 `.env` 提供、Postgres/Redis 不对外暴露、存储卷在 `down` 后仍保留
- Fixed remaining doc drift: install targets in `docs/CLI-RUST.md`, CLI config locations in `docs/ARCHITECTURE.md`, and the CLI description in `README-zh.md` / 修正剩余文档漂移：`docs/CLI-RUST.md` 的安装目标、`docs/ARCHITECTURE.md` 的 CLI 配置位置、`README-zh.md` 里 CLI 的描述

### Fixed / 修复
- Restored CI (GitHub Actions) / 恢复 CI（GitHub Actions）
- Frontend tests now match the current UI: pages render inside `I18nProvider` + `ThemeProvider` + router (new `src/test-utils.tsx`), Badge/Button assertions updated to the CSS-variable / rounded-full styles, and page-test copy updated to the current Chinese strings / 前端测试按当前 UI 修好：页面在 `I18nProvider` + `ThemeProvider` + 路由内渲染（新增 `src/test-utils.tsx`），Badge/Button 断言改为 CSS 变量 / 圆角新样式，页面文案改为当前中文
- Upgraded `sqlx` 0.7 to 0.8: Rust 1.100 removed the never-type fallback, so `sqlx-postgres` 0.7.4 no longer compiles (15 × `E0277`, trait bound `!: Decode`); 0.8.6 builds and passes all backend tests under rustc 1.100.1 / `sqlx` 0.7 升 0.8：Rust 1.100 移除了 never-type 回退，`sqlx-postgres` 0.7.4 编不过（15 处 `E0277`）；0.8.6 在 rustc 1.100.1 下编译通过、后端测试全绿
- Integration rating tests sent `{"score": …}` while the handler expects `{"rating": …}`, and swallowed non-200 responses with `eprintln!`; both tests now send `rating`, fail hard on non-200, and assert the stats plus the trigger-synced `rating_avg` / `rating_count` on the skill detail / 集成评分测试发的字段是错的 `{"score": …}`（handler 要的是 `{"rating": …}`），且非 200 只打印不失败；现已改对字段、非 200 直接失败，并断言统计值与触发器同步后的详情聚合字段
- Docker build from a fresh clone: `frontend/.dockerignore` excluded `nginx.conf` and `backend/.dockerignore` excluded `Cargo.lock`, both of which the Dockerfiles `COPY`; `Cargo.lock` is now committed (backend + CLI) and the backend builder image is pinned to `rust:1.100.1-slim`, matching the toolchain that resolved the lockfile / 全新 clone 的 Docker 构建：`frontend/.dockerignore` 排除了 `nginx.conf`、`backend/.dockerignore` 排除了 `Cargo.lock`，而两个 Dockerfile 都要 `COPY` 它们；现已提交 `Cargo.lock`（后端 + CLI），后端构建镜像钉到 `rust:1.100.1-slim`，与生成 lockfile 的工具链一致
- `GET /api/skills/{id}/ratings/stats` panicked on every call: Postgres `AVG()` returns NUMERIC, which sqlx cannot decode into `f64` without the bigdecimal feature; the query now casts to `float8` / `GET /api/skills/{id}/ratings/stats` 一调就 panic：Postgres 的 `AVG()` 返回 NUMERIC，sqlx 无 bigdecimal 特性时解码不成 `f64`；查询已加 `float8` 转换
- `skhub publish --from <dir>` packaged a truncated copy of the archive into itself (the output zip is created inside the skill dir before the walk), so the published package contained a nested zip and `skhub install` then failed on the non-UTF-8 entry; packaging now excludes the output archive and publish removes the generated zip on success. The CLI also parsed the upload response as a flat skill object while the API returns the `{skill, …}` detail wrapper / `skhub publish --from <dir>` 会把归档自身的一个截断副本打进包里（输出 zip 在遍历前就建在技能目录内），发布出的包里套着一个 zip，`skhub install` 随即因非 UTF-8 条目失败；打包现已排除输出归档，publish 成功后也会删掉生成的 zip。CLI 之前还把上传响应按扁平技能对象解析，而接口返回的是 `{skill, …}` 详情包装

---

## [0.1.0] - 2026-03-09

### Added / 新增
- SkillShub platform initialization / SkillShub 平台初始化
- Backend API with Rust + Axum / 基于 Rust + Axum 的后端 API
- Frontend UI with React + Vite / 基于 React + Vite 的前端界面
- PostgreSQL database integration / PostgreSQL 数据库集成
- Docker deployment configuration / Docker 部署配置
- User registration and login / 用户注册和登录
- Skill upload and management / 技能上传和管理
- Search functionality / 搜索功能
- Comment system / 评论系统
- Favorite and rating system / 收藏和评分系统

### Tech Stack / 技术栈
- Backend: Rust 1.94, Axum 0.7, SQLx 0.7
- Frontend: React 18, Vite 5, Tailwind CSS
- Database: PostgreSQL 15
- Deployment: Docker, Docker Compose, Nginx

---

[Unreleased]: https://github.com/heibailouzhu/skillshub/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/heibailouzhu/skillshub/releases/tag/v0.1.0
