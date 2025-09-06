# =============================
# Stage 1: Builder
# =============================
FROM rust:1.89 as builder

# Set working directory
WORKDIR /usr/src/app

# Copy Cargo manifest
COPY Cargo.toml Cargo.lock ./

# Copy source code
COPY src ./src

# Build the release binary for Linux
RUN cargo build --release

# =============================
# Stage 2: Runtime
# =============================
FROM debian:bullseye-slim

# Install required libraries
RUN apt-get update && \
    apt-get install -y libssl-dev ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Set working directory
WORKDIR /usr/src/app

# Copy the Linux-built binary from the builder stage
COPY --from=builder /usr/src/app/target/release/ecommerce .

# Ensure the binary is executable
RUN chmod +x ./ecommerce

# Expose the port your app listens on
EXPOSE 8080

# Run the binary
CMD ["./ecommerce"]
