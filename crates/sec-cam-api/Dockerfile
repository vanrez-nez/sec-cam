# Dockerfile for API service
# Build from workspace root context: docker build -f crates/sec-cam-api/Dockerfile .

FROM rust:1.85-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

# Copy workspace files
COPY Cargo.toml Cargo.lock ./
COPY crates/sec-cam-common ./crates/sec-cam-common
COPY crates/sec-cam-recorder ./crates/sec-cam-recorder
COPY crates/sec-cam-api ./crates/sec-cam-api

# Build the API application and indexer
WORKDIR /workspace/crates/sec-cam-api
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ffmpeg \
    ca-certificates \
    libssl3 \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 seccam

WORKDIR /app

# Copy binaries from builder
COPY --from=builder /workspace/target/release/sec-cam-api /app/sec-cam-api
COPY --from=builder /workspace/target/release/indexer /app/indexer
COPY crates/sec-cam-api/migrations ./migrations

# Create directories
RUN mkdir -p /app/data && \
    chown -R seccam:seccam /app

USER seccam

EXPOSE 8080

CMD ["/app/sec-cam-api"]
