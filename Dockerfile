# syntax=docker/dockerfile:1.7

FROM rust:1-slim-bookworm AS builder

ENV CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse \
    CARGO_NET_RETRY=10 \
    CARGO_HTTP_MULTIPLEXING=false \
    CARGO_HTTP_TIMEOUT=120

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    python3 \
    python3-dev \
    binaryen \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    rustup target add wasm32-unknown-unknown \
    && for attempt in 1 2 3 4 5; do \
        cargo install dioxus-cli --version 0.7.4 --locked && break; \
        if [ "$attempt" = "5" ]; then exit 1; fi; \
        sleep "$((attempt * 5))"; \
    done

WORKDIR /app
COPY . .

ENV STRICT_FRONTEND_BUILD=1
RUN cargo build --release

FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y \
    python3 \
    python3-pip \
    libssl3 \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Install playwright and browser dependencies
RUN python3 -m pip install playwright --break-system-packages && \
    playwright install-deps chromium && \
    playwright install chromium

WORKDIR /app

COPY --from=builder /app/target/release/job-invite-tool /app/job-invite-tool
COPY --from=builder /app/frontend/dist /app/frontend/dist
COPY src/infrastructure/scripts/rust_jobs_parser.py /app/src/infrastructure/scripts/rust_jobs_parser.py
COPY known_companies.toml /app/known_companies.toml

ENV REDIS_URL=redis://redis:6379
ENV DATABASE_URL=postgresql://postgres:postgres@postgres:5432/job_invite_db
ENV RUST_LOG=info

EXPOSE 8080

CMD ["./job-invite-tool"]
