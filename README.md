# SkillShub

English | [中文说明](README-zh.md)

> A self-hosted skill hub for publishing, browsing, rating, versioning, and installing AI skills through a web UI and the `skhub` CLI.

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.94-orange.svg)](https://www.rust-lang.org/)
[![React](https://img.shields.io/badge/react-19-61DAFB.svg)](https://react.dev/)
[![Node.js](https://img.shields.io/badge/node.js-22+-339933.svg)](https://nodejs.org/)

## Overview

SkillShub is a local-first, self-hosted platform for teams or individuals who want to run their own private AI skill registry.
It includes:

- a Rust backend API for auth, skills, versions, comments, favorites, ratings, and registry bundle delivery
- a React frontend for browsing and managing skills
- a Rust CLI published as `skhub` for packaging, publishing, and installing skills into Codex, Cursor, Claude Code, and OpenClaw workspaces

## Current Status

- Backend implemented and covered by automated tests
- Frontend implemented and wired to the backend API
- Rust CLI implemented with `config`, `login`, `logout`, `whoami`, `package`, `publish`, `install`, `uninstall`, `list`, and `search`
- Docker Compose deployment available for the full stack

## Core Capabilities

- Publish and manage skills with version history
- Browse, search, comment, favorite, and rate skills
- Download canonical skill bundles through registry APIs
- Package local skill folders into zip archives with:
  `skhub package <dir>`
- Publish packaged skill archives with:
  `skhub publish <zip> --title "My Skill"`
- Install skills into the current project with:
  `skhub install <slug> --codex|--cursor|--claude|--openclaw`
- Browse and search published skills with:
  `skhub list [--category <name>] [--sort <field>]`
  `skhub search <keyword>`
- Configure registry endpoints with:
  `skhub config set-repo <url>`
  `skhub config show`
- Manage login state with:
  `skhub login --username <name> --password <password>`
  `skhub whoami`
  `skhub logout`

## Architecture

Runtime components:

- `frontend`: React + Vite UI served by Nginx in Docker
- `backend`: Rust + Axum API with OpenAPI output
- `postgres`: primary data store
- `redis`: cache layer
- `cli`: Rust `skhub` command for packaging, publishing, and project-scoped installation

Registry installation endpoints:

- `POST /api/auth/login`
- `POST /api/skills/upload`
- `GET /api/registry/skills/:slug`
- `GET /api/registry/skills/:slug/versions/:version/bundle`
- `GET /api/skills/:id/archive`

## Quick Start

Five minutes, end to end: start the stack, create an admin, publish the
bundled example skill, and install it into a scratch project.

### Prerequisites

- Docker 24+
- Docker Compose v2
- Rust 1.94+ and Cargo, only if you want to build the `skhub` CLI from source

### 1. Clone the repo

```bash
git clone https://github.com/heibailouzhu/skillshub.git
cd skillshub
```

### 2. Set a strong JWT secret and an admin account

Copy the root env template and fill in real values (`.env` is git-ignored;
never commit real secrets). Compose refuses to start if a required variable
is missing or empty, and the backend additionally refuses to start with a
placeholder or shorter-than-32-characters `JWT_SECRET`:

```bash
cp .env.example .env
openssl rand -hex 32   # JWT_SECRET — paste the output into .env
openssl rand -hex 16   # POSTGRES_PASSWORD — paste the output into .env
```

(`backend/.env.example` is only for running the backend locally outside
Docker: `cp backend/.env.example backend/.env`.)

Then add the three admin bootstrap variables to `docker-compose.yml` under
`backend` → `environment` — they are not part of the root `.env` template:

```yaml
environment:
  ADMIN_USERNAME: admin
  ADMIN_EMAIL: admin@example.com
  ADMIN_PASSWORD: <a strong password, at least 12 characters>
```

Notes:

- The backend creates the admin user on first start if all three variables are set.
- If a user with the same username or email already exists, the backend upgrades that user to `is_admin = true`.
- `ADMIN_PASSWORD` must be at least 12 characters.
- If any of the three variables is missing, admin bootstrap is skipped.

### 3. Start the stack

```bash
docker compose up -d --build
```

Available endpoints after startup:

- Frontend: `http://localhost`
- Backend health check: `http://localhost:8080/health`
- OpenAPI JSON: `http://localhost:8080/api/docs/openapi.json`

### 4. Publish the example skill

Build the CLI once:

```bash
cd cli
cargo build --release
```

Point it at the local backend (the CLI default repository is
`http://127.0.0.1:8080`, the same port Compose runs the backend on), log in
as the admin you bootstrapped, and publish the bundled example. The title and
version are read from `examples/hello-skill/SKILL.md` frontmatter, so no
`--title` is needed, and the skill is published immediately, ready to install:

```bash
./target/release/skhub login -u admin -p <your ADMIN_PASSWORD>
./target/release/skhub publish --from ../examples/hello-skill
```

You can publish the same skill from the web UI at `http://localhost` instead.

### 5. Install it into a scratch project

```bash
mkdir -p /tmp/my-project && cd /tmp/my-project
/path/to/skillshub/cli/target/release/skhub install hello-skill --codex
```

This writes the skill to `.codex/skills/hello-skill/` and adds a managed
reference block to `.codex/AGENTS.md`. Swap `--codex` for `--cursor`,
`--claude`, or `--openclaw` for the other targets; see
[docs/CLI-RUST.md](docs/CLI-RUST.md) for the full command list.

## Local Development

For backend, frontend, and CLI development workflows, use [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) and [docs/CLI-RUST.md](docs/CLI-RUST.md).

Typical commands:

```bash
# backend
cd backend
cargo test

# frontend
cd frontend
npm install
npm run dev

# rust cli
cd cli
cargo check
cargo run -- --help
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Container Deployment](docs/DEPLOYMENT.md)
- [Development Guide](docs/DEVELOPMENT.md)
- [Rust CLI Guide](docs/CLI-RUST.md)
- [Contributing](CONTRIBUTING.md)

## Project Structure

```text
skillshub/
├── backend/            # Rust backend API and migrations
├── frontend/           # React frontend
├── cli/           # Rust skhub CLI
├── docs/               # current project documentation
├── docker-compose.yml  # full-stack local deployment
├── examples/           # example skills, e.g. examples/hello-skill
├── README.md
└── README-zh.md
```

## License

This project is licensed under the [MIT License](LICENSE).
