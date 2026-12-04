# syntax=docker/dockerfile:1.29@sha256:572cebbc2b15e6f84c077742952674889cb63cd5e9b80abdffcbe587b6f19183
FROM rust:1.100.1-alpine3.21@sha256:ee8a7478373f5dd94e46fdea48778a0f01714a98c87103fe3906613aa39eca35 AS builder

ARG TARGETARCH
ARG CODEGAUGE_VERSION=unknown
ARG CODEGAUGE_REVISION=unknown

RUN apk add --no-cache musl-dev gcc
WORKDIR /workspace

COPY Cargo.toml Cargo.lock rust-toolchain.toml LICENSE README.md ./
COPY crates ./crates

RUN cargo build --release --locked --package codegauge-cli --bin codegauge \
    && test -x target/release/codegauge

FROM alpine:3.25@sha256:69447917796609cfd4bc55d0e4989e311549510ca3c5ee4eb768e25dce5f78bc

ARG CODEGAUGE_VERSION=unknown
ARG CODEGAUGE_REVISION=unknown

RUN apk add --no-cache tini \
    && addgroup -S codegauge \
    && adduser -S -G codegauge -h /nonexistent -s /sbin/nologin codegauge

COPY --from=builder /workspace/target/release/codegauge /usr/local/bin/codegauge

LABEL org.opencontainers.image.title="CodeGauge" \
      org.opencontainers.image.description="Deterministic JaCoCo evidence CLI" \
      org.opencontainers.image.source="https://github.com/yacosta738/codegauge" \
      org.opencontainers.image.version="$CODEGAUGE_VERSION" \
      org.opencontainers.image.revision="$CODEGAUGE_REVISION"

USER codegauge
ENTRYPOINT ["/sbin/tini", "--", "/usr/local/bin/codegauge"]
