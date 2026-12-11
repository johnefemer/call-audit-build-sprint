FROM rust:1-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p api

FROM debian:bookworm-slim
RUN useradd --system --uid 10001 app
COPY --from=build /src/target/release/api /usr/local/bin/api
USER app
EXPOSE 8080
CMD ["api"]
