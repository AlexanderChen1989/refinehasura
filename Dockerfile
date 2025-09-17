# Use a multi-stage build to create a small, secure final image

# --- Stage 1: Builder ---
# Use the official Rust image as a build environment.
FROM rust:1.72-slim as builder

# Set up the working directory
WORKDIR /usr/src/app

# Install build dependencies (like OpenSSL for reqwest)
RUN apt-get update && apt-get install -y libssl-dev pkg-config && rm -rf /var/lib/apt/lists/*

# Copy the Cargo.toml and Cargo.lock files to cache dependencies
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build only the dependencies.
# This layer is cached and will only be rebuilt if dependencies change.
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy the actual source code
COPY src ./src

# Build the application for release
# This will use the cached dependencies from the previous step
RUN touch src/main.rs && cargo build --release

# --- Stage 2: Final Image ---
# Use a minimal, secure base image for the final container
FROM debian:12-slim

# Set up a non-root user for security
RUN groupadd --system app && useradd --system --gid app app
USER app

# Copy the compiled binary from the builder stage
COPY --from=builder /usr/src/app/target/release/rust-handler /usr/local/bin/

# Copy the configuration file
# The config can be mounted from a volume in production for flexibility
COPY config.yaml /config.yaml

# Expose the port the app runs on
EXPOSE 8080

# Set the entrypoint for the container
# It will look for the config file in the root directory
CMD ["/usr/local/bin/rust-handler"]
