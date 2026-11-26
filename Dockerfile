FROM node:22-bookworm-slim AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN --mount=type=cache,id=homeferry-npm,target=/root/.npm,sharing=locked \
    npm ci --no-audit --no-fund --prefer-offline
COPY web ./
RUN npm run build

FROM rust:1.99.1-bookworm AS build
WORKDIR /build
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY web/src/appliance-models.json ./web/src/appliance-models.json
COPY --from=web /web/dist ./web/dist
ARG HOMEFERRY_BUILD_VERSION
ARG TARGETARCH
# Rebuild the application on a layer miss while retaining compiled dependencies.
RUN --mount=type=cache,id=homeferry-cargo-registry,target=/usr/local/cargo/registry,sharing=locked \
    --mount=type=cache,id=homeferry-cargo-git,target=/usr/local/cargo/git,sharing=locked \
    --mount=type=cache,id=homeferry-cargo-release-${TARGETARCH},target=/build/target,sharing=locked \
    cargo clean --locked --release -p homeferry \
    && cargo build --locked --release \
    && install -D target/release/homeferry /out/homeferry

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && install -d -m 0700 -o 10001 -g 10001 /state
COPY --from=build /out/homeferry /usr/local/bin/homeferry
COPY LICENSE /usr/share/doc/homeferry/LICENSE
ENV HOMEFERRY_PORT=8080 HOMEFERRY_STATE_DIR=/state
USER 10001:10001
ENTRYPOINT ["/usr/local/bin/homeferry"]
HEALTHCHECK --interval=30s --timeout=4s --start-period=10s CMD \
    code=$(curl --noproxy '*' -sS --max-time 3 -o /dev/null -w '%{http_code}' "http://${HOMEFERRY_BIND_IP:-127.0.0.1}:${HOMEFERRY_PORT}/healthz") \
    && if [ -n "${HOMEFERRY_ADMIN_USER:-}" ]; then test "$code" = 401; else test "$code" = 200; fi
