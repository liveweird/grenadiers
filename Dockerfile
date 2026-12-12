# Pin manifest indexes so supported platforms resolve to reviewed image contents.
FROM node:26.14.0-alpine@sha256:454d0b047f8c94058fee4e5c4c05c6ff84eb61989321c334cbb6f343f295a9eb AS web
WORKDIR /build/web
COPY web/package.json web/package-lock.json web/.npmrc ./
RUN npm ci
COPY web/ ./
COPY api/ /build/api/
COPY assets/art/arena-source.png assets/art/arena-source.json /build/assets/art/
RUN npm run build

FROM rust:1.100.1-bookworm@sha256:e8e9a26557403bec5a37ba8b0c3f57ec0992f984ade7dee820071ab418a86b85 AS server
ARG TARGETPLATFORM
WORKDIR /build
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY core/ core/
COPY server/ server/
COPY api/ api/
# Force workspace rebuilds even when source mtimes predate restored cache entries.
# Keep these roots aligned with the production Cargo targets.
RUN --mount=type=cache,id=grenadiers-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=grenadiers-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=grenadiers-cargo-target-${TARGETPLATFORM},target=/build/target,sharing=locked \
    touch core/src/lib.rs server/src/lib.rs server/src/main.rs \
    && cargo build --release --locked -p grenadiers-server \
    && cp target/release/grenadiers-server /build/grenadiers-server

FROM debian:bookworm-slim@sha256:7ff6ba31527b9e336162fa061746c366c4b2032f4d2cff2078bea43f78efe3f8 AS runtime
LABEL org.opencontainers.image.title="Grenadiers" \
      org.opencontainers.image.source="https://github.com/liveweird/grenadiers" \
      org.opencontainers.image.documentation="https://github.com/liveweird/grenadiers#readme"
RUN apt-get update && apt-get upgrade -y --no-install-recommends \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=server /build/grenadiers-server /app/grenadiers-server
COPY --from=web /build/web/dist /app/web/dist
ENV SERVER_ADDR=0.0.0.0:8085 WEB_DIST_DIR=/app/web/dist RUST_LOG=grenadiers_server=info,tower_http=info
USER 65532:65532
EXPOSE 8085
ENTRYPOINT ["/app/grenadiers-server"]
