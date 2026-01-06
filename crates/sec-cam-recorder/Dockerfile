# Dockerfile for local testing (same architecture)
# Build from workspace root context: docker build -f crates/sec-cam-recorder/Dockerfile .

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

# Build the recorder application
WORKDIR /workspace/crates/sec-cam-recorder
RUN cargo build --release --bin sec-cam-recorder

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

# Copy binary from builder
COPY --from=builder /workspace/target/release/sec-cam-recorder /app/sec-cam-recorder
COPY config.example.json /app/config.example.json

# Create directories
RUN mkdir -p /app/logs /app/recordings && \
    chown -R seccam:seccam /app

USER seccam

ENTRYPOINT ["/app/sec-cam-recorder"]
CMD ["/app/config.json"]
