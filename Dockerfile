# Dockerfile for local testing (same architecture)

FROM rust:1.83-slim as builder

# Install build dependencies
RUN apt-get update && apt-get install -y \
    pkg-config \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /build

# Copy manifests and source
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build the application
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ffmpeg \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -m -u 1000 seccam

WORKDIR /app

# Copy binary from builder
COPY --from=builder /build/target/release/sec-cam /app/sec-cam
COPY config.example.json /app/config.example.json

# Create directories
RUN mkdir -p /app/logs /app/recordings && \
    chown -R seccam:seccam /app

USER seccam

ENTRYPOINT ["/app/sec-cam"]
CMD ["/app/config.json"]
