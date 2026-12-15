# Backend Dockerfile for SkillShub
# Builder toolchain matches the rustc that resolved Cargo.lock (1.100.1);
# sqlx 0.8 requires a recent compiler (sqlx 0.7 no longer builds on 1.100).
FROM rust:1.100.1-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /app

# Copy Cargo.toml and Cargo.lock first (for caching)
COPY Cargo.toml Cargo.lock ./

# Create a dummy src/main.rs to build dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy source code
COPY src ./src
COPY migrations ./migrations

# Build the application
RUN touch src/main.rs && \
    cargo build --release && \
    strip target/release/backend

# Runtime image
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN useradd -m -u 1000 appuser

# Set working directory
WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/backend /app/backend

# Copy migrations
COPY --from=builder /app/migrations /app/migrations

# Pre-create the skill package storage directory. The backend stores
# uploaded packages under the relative path "storage", which resolves to
# /app/storage (WORKDIR /app). docker-compose.yml mounts the named volume
# skillshub_storage here; Docker copies the image directory's ownership
# into a fresh volume, so the directory must already exist and belong to
# appuser, otherwise the non-root backend process cannot write to it.
RUN mkdir -p /app/storage

# Change ownership
RUN chown -R appuser:appuser /app

# Switch to non-root user
USER appuser

# Expose port
EXPOSE 8080

# Health check
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/health || exit 1

# Run the application
CMD ["/app/backend"]
