# Debata: one static binary with the web app embedded. Debates are kept as JSON files in /data.
FROM docker.io/oven/bun:1.4-alpine AS web
WORKDIR /web
COPY web/package.json web/bun.lock ./
RUN bun install --frozen-lockfile
COPY web/ .
RUN bun run build

FROM docker.io/library/rust:1-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src/server
COPY server/Cargo.toml server/Cargo.lock ./
COPY server/src/ src/
COPY --from=web /web/dist/ /src/web/dist/
RUN cargo build --release --locked

FROM scratch
COPY --from=build /src/server/target/release/debata /debata
ENV DEBATA_ADDR=0.0.0.0:8080 DEBATA_DATA=/data
VOLUME /data
USER 10001
EXPOSE 8080
CMD ["/debata"]
