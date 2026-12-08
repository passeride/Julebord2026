FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock* ./
# Compile dependencies in a layer keyed by the manifest and optional lockfile.
# Remove the placeholder binary and its fingerprints before copying the real app.
RUN mkdir -p src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release \
    && cargo clean --release --package julebord \
    && rm src/main.rs
COPY src src
COPY templates templates
COPY assets assets
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app
COPY data ./data
RUN install -d -o 10001 -g 10001 /data
COPY --from=build /src/target/release/julebord /usr/local/bin/
USER 10001:10001
EXPOSE 8080
CMD ["julebord"]
