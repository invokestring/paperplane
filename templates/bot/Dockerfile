FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock* ./
COPY src ./src
RUN cargo build --release && \
    install -m 0755 target/release/{{project-name}} /bot

FROM debian:bookworm-slim AS runtime
RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates && \
    rm -rf /var/lib/apt/lists/* && \
    useradd --system --no-create-home --uid 10001 bot
COPY --from=build /bot /usr/local/bin/bot
USER 10001
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/bot"]
