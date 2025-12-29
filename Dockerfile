# --- Stage 1: Builder ---
# Use a Debian-based Rust image for building
FROM rust:1.92-slim-bullseye AS builder

# Install system dependencies required for minifb compilation and runtime on Linux
# libxkbcommon-dev is needed for keyboard input, libwayland for Wayland support.
RUN apt-get update && apt-get install -y \
    libxkbcommon-dev \
    libwayland-cursor0 \
    libwayland-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy your project files into the container
COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Build the application in release mode
RUN cargo build --release

# --- Stage 2: Runner ---
# Use a minimal runtime image
FROM debian:bullseye-slim

# Install the *runtime* system dependencies needed by minifb
RUN apt-get update && apt-get install -y \
    libxkbcommon0 \
    libwayland-cursor0 \
    libwayland-dev \
    && rm -rf /var/lib/apt/lists/*

# Copy the compiled binary from the builder stage
COPY --from=builder /app/target/release/your_app_name .

# Set the command to run your application when the container starts
CMD ["./your_app_name"]
