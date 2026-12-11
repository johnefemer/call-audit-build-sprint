FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p worker

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
RUN useradd --system --uid 10001 app
COPY --from=build /src/target/release/worker /usr/local/bin/worker
USER app
CMD ["worker"]
