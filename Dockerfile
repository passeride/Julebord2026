FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml ./
COPY src src
COPY templates templates
COPY assets assets
RUN cargo build --release
FROM debian:bookworm-slim
RUN install -d -o 10001 -g 10001 /data
COPY --from=build /src/target/release/julebord /usr/local/bin/
USER 10001:10001
EXPOSE 8080
CMD ["julebord"]
