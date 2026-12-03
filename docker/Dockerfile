# MineDefender Phase 1 — one multi-stage build, seven runtime targets.
#
# Build context is the workspace root ($S); compose passes `dockerfile: docker/Dockerfile`.
# Targets (build increment 1): mailbox, layer1, localdefender, inference-sim.
# Targets (build increment 2, R116): portal (8000), payments-sim (8103), hosting (8104).
#   docker build -f docker/Dockerfile --target mailbox -t minedefender/md-mailbox:phase1 .
#
# Docker/compose stands in for the LXC host of C24 (assumption A-3). The `hosting` target
# drives the daemon through its unix socket with bollard (no docker CLI in the image); the
# customer containers it creates run the `localdefender` target's image
# (`minedefender/md-localdefender:phase1`, built and tagged by the compose service
# `localdefender-a`).

############################################################################
# builder: Rust toolchain, dependency-caching layer, then the real build
############################################################################
FROM rust:1-bookworm AS builder
WORKDIR /build

# System deps for rusqlite's bundled sqlite and any -sys crate.
RUN apt-get update \
 && apt-get install -y --no-install-recommends pkg-config \
 && rm -rf /var/lib/apt/lists/*

# --- dependency-caching layer -------------------------------------------
# Copy only the manifests, create stub sources, and build once so that the
# registry download and the compilation of every third-party crate land in
# a layer that survives source changes. Every workspace crate has
# `src/lib.rs`; the services also have `src/main.rs`; md-acceptance declares
# `tests/acceptance.rs` — the stubs cover all three shapes.
COPY Cargo.toml Cargo.lock ./
COPY crates/md-core/Cargo.toml           crates/md-core/
COPY crates/md-mailbox/Cargo.toml        crates/md-mailbox/
COPY crates/md-layer1/Cargo.toml         crates/md-layer1/
COPY crates/md-localdefender/Cargo.toml  crates/md-localdefender/
COPY crates/md-inference-sim/Cargo.toml  crates/md-inference-sim/
COPY crates/md-portal/Cargo.toml         crates/md-portal/
COPY crates/md-payments-sim/Cargo.toml   crates/md-payments-sim/
COPY crates/md-hosting/Cargo.toml        crates/md-hosting/
COPY crates/md-acceptance/Cargo.toml     crates/md-acceptance/
RUN set -eu; \
    for c in md-core md-mailbox md-layer1 md-localdefender md-inference-sim md-portal md-payments-sim md-hosting md-acceptance; do \
      mkdir -p crates/$c/src crates/$c/src/bin crates/$c/tests crates/$c/benches; \
      printf '// stub for the dependency cache layer\n' > crates/$c/src/lib.rs; \
      printf 'fn main() {}\n' > crates/$c/src/main.rs; \
      printf 'fn main() {}\n' > crates/$c/tests/acceptance.rs; \
    done; \
    cargo build --release --workspace --locked

# --- real build -----------------------------------------------------------
COPY crates ./crates
COPY contracts ./contracts
COPY features ./features
# Force cargo to rebuild every workspace crate from the real sources. The stub build
# above is newer than the copied files (COPY keeps the host mtimes), so cargo would
# otherwise treat the stub artifacts as fresh and link e.g. an empty md-core.
# Two layout-independent measures (the former `rm -rf target/release/.fingerprint/md-*`
# did not stop cargo reusing the stub md-core):
#   1. `cargo clean -p` drops the stub artifacts of each workspace crate;
#   2. `touch` makes every copied source newer than anything the stub build left behind.
RUN set -eu; \
    for c in md-core md-mailbox md-layer1 md-localdefender md-inference-sim md-portal md-payments-sim md-hosting md-acceptance; do \
      cargo clean --release --locked -p "$c"; \
    done; \
    find crates -type f -exec touch {} + \
 && cargo build --release --workspace --locked \
 && ls -l target/release/md-mailbox target/release/md-layer1 target/release/md-localdefender target/release/md-inference-sim \
          target/release/md-portal target/release/md-payments-sim target/release/md-hosting

############################################################################
# runtime-base: slim Debian, CA bundle, curl for healthchecks, non-root user
############################################################################
FROM debian:bookworm-slim AS runtime-base
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && groupadd --system --gid 10001 minedefender \
 && useradd  --system --uid 10001 --gid minedefender --home-dir /app --shell /usr/sbin/nologin minedefender \
 && mkdir -p /app /data \
 && chown -R minedefender:minedefender /app /data
WORKDIR /app
ENV MD_DATA_DIR=/data \
    RUST_LOG=info
VOLUME ["/data"]
USER minedefender:minedefender

############################################################################
# mailbox: I19 mailbox service (md-mailbox), port 8100
############################################################################
FROM runtime-base AS mailbox
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-mailbox /app/md-mailbox
ENV MD_BIND=0.0.0.0:8100
EXPOSE 8100
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8100/healthz || exit 1
ENTRYPOINT ["/app/md-mailbox"]

############################################################################
# layer1: I14 AMS + I15 consent projection + I10 anchor sink + I8 sink, port 8101
############################################################################
FROM runtime-base AS layer1
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-layer1 /app/md-layer1
ENV MD_BIND=0.0.0.0:8101 \
    MD_MAILBOX_URL=http://mailbox:8100 \
    MD_LAYER1_KEYS_PATH=/data/layer1_keys.json
EXPOSE 8101
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8101/healthz || exit 1
ENTRYPOINT ["/app/md-layer1"]

############################################################################
# localdefender: Tier 0 device software, proxy 3128 + management 8080
#
# Also the image of every customer container the hosting controller creates
# (`minedefender/md-localdefender:phase1`, R116): hosting passes MD_SETUP_CODE,
# MD_MGMT_TOKEN, MD_PROXY_AUTH (A-14) and the rest of the environment per customer.
############################################################################
FROM runtime-base AS localdefender
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-localdefender /app/md-localdefender
COPY --chown=minedefender:minedefender crates/md-localdefender/assets /app/assets
ENV MD_PROXY_BIND=0.0.0.0:3128 \
    MD_MGMT_BIND=0.0.0.0:8080 \
    MD_MAILBOX_URL=http://mailbox:8100 \
    MD_INFERENCE_URL=http://inference-sim:8102 \
    MD_EGRESS_DEFAULT=deny \
    MD_CATALOGUE_PATH=/app/assets/catalogue.json \
    MD_LESSONS_PATH=/app/assets/lessons.json \
    MD_LOCAL_ANCHOR_PATH=/data/local-anchors.jsonl
EXPOSE 3128 8080
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8080/healthz || exit 1
ENTRYPOINT ["/app/md-localdefender"]

############################################################################
# inference-sim: I4 canned OpenAI-compatible completions, port 8102
############################################################################
FROM runtime-base AS inference-sim
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-inference-sim /app/md-inference-sim
ENV MD_BIND=0.0.0.0:8102
EXPOSE 8102
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8102/healthz || exit 1
ENTRYPOINT ["/app/md-inference-sim"]

############################################################################
# portal: landing page, sign-up, payment, activation, customer UI (R116), port 8000
#
# Own database portal.db on /data (A-10). Secrets (MD_HOSTING_TOKEN,
# MD_PAYMENTS_API_KEY, MD_PAYMENTS_WEBHOOK_SECRET, MD_ADMIN_PASSWORD) and the
# sign-up mode (A-13: `invited` by default, Q117) come from the environment.
############################################################################
FROM runtime-base AS portal
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-portal /app/md-portal
ENV MD_BIND=0.0.0.0:8000 \
    MD_PUBLIC_URL=http://localhost:8000 \
    MD_HOSTING_URL=http://hosting:8104 \
    MD_PAYMENTS_URL=http://payments-sim:8103
EXPOSE 8000
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8000/healthz || exit 1
ENTRYPOINT ["/app/md-portal"]

############################################################################
# payments-sim: Stripe-Checkout-shaped payment SIMULATOR (A-11, R36), port 8103
#
# No money moves; in-memory sessions; signs the webhook to the portal with
# HMAC-SHA3-256 (MD_PAYMENTS_WEBHOOK_SECRET). Needs no /data.
############################################################################
FROM runtime-base AS payments-sim
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-payments-sim /app/md-payments-sim
ENV MD_BIND=0.0.0.0:8103 \
    MD_PUBLIC_URL=http://localhost:8103 \
    MD_PORTAL_WEBHOOK_URL=http://portal:8000/webhooks/payments
EXPOSE 8103
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8103/healthz || exit 1
ENTRYPOINT ["/app/md-payments-sim"]

############################################################################
# hosting: the hosting controller, one container per Tier 0 customer, port 8104
#
# Talks to the Docker daemon over the unix socket with bollard — no docker CLI
# is installed; compose mounts /var/run/docker.sock and runs this service as
# root because the socket is root:docker on the host. hosting.db on /data is the
# only account→container mapping (R24).
############################################################################
FROM runtime-base AS hosting
COPY --from=builder --chown=minedefender:minedefender /build/target/release/md-hosting /app/md-hosting
ENV MD_BIND=0.0.0.0:8104 \
    MD_MAILBOX_URL=http://mailbox:8100 \
    MD_INFERENCE_URL=http://inference-sim:8102 \
    MD_DOCKER_SOCKET=/var/run/docker.sock \
    MD_RUNTIME=docker \
    MD_LOCALDEFENDER_IMAGE=minedefender/md-localdefender:phase1 \
    MD_NETWORK=minedefender-phase1_default \
    MD_PUBLIC_HOST=localhost \
    MD_PROXY_PORT_RANGE=20000-20099
EXPOSE 8104
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8104/healthz || exit 1
ENTRYPOINT ["/app/md-hosting"]

############################################################################
# site: the per-customer private site (contracts/site/README.md), port 8090
#
# PocketBase (pinned, SHA-256 verified) + JavaScript hooks + htmx pages from
# backend/site. One container per customer, reached only through the hosting
# relay with X-MD-Site-Token; no published host port. The only state is the
# /pb_data volume (preferences and device names). Environment, supplied per
# customer by hosting: MD_BOX_URL, MD_MGMT_TOKEN, MD_SITE_TOKEN.
#
# Build:  docker build -f docker/Dockerfile --target site -t minedefender/md-site:phase1 .
# Pin:    PB_VERSION and the two checksums below must be changed together
#         (checksums from the release's checksums.txt); a mismatch fails the build.
############################################################################
FROM debian:bookworm-slim AS site
ARG PB_VERSION=0.40.6
ARG PB_SHA256_AMD64=0e1f609158ed945f809f8a02ae012aa0427129c66ebb63c1aee76f2c0309373f
ARG PB_SHA256_ARM64=d22c66ceb67ca92b7d767f36d826e848a276bcfa3c197ead20bf87c42208984f
ARG TARGETARCH
RUN set -eu; \
    apt-get update; \
    apt-get install -y --no-install-recommends ca-certificates curl unzip; \
    rm -rf /var/lib/apt/lists/*; \
    case "${TARGETARCH}" in \
      amd64) sha="${PB_SHA256_AMD64}" ;; \
      arm64) sha="${PB_SHA256_ARM64}" ;; \
      *) echo "site: unsupported TARGETARCH '${TARGETARCH}' (build with buildx/BuildKit for amd64 or arm64)" >&2; exit 1 ;; \
    esac; \
    curl -fsSL -o /tmp/pocketbase.zip "https://github.com/pocketbase/pocketbase/releases/download/v${PB_VERSION}/pocketbase_${PB_VERSION}_linux_${TARGETARCH}.zip"; \
    echo "${sha}  /tmp/pocketbase.zip" | sha256sum -c -; \
    unzip -j /tmp/pocketbase.zip pocketbase -d /usr/local/bin; \
    rm -f /tmp/pocketbase.zip; \
    chmod 0755 /usr/local/bin/pocketbase; \
    useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin pbsite; \
    mkdir -p /pb_data /app; \
    chown pbsite:pbsite /pb_data
COPY --chown=pbsite:pbsite backend/site/pb_hooks /app/pb_hooks
COPY --chown=pbsite:pbsite backend/site/pb_migrations /app/pb_migrations
COPY --chown=pbsite:pbsite backend/site/pb_public /app/pb_public
WORKDIR /app
USER pbsite
VOLUME /pb_data
EXPOSE 8090
HEALTHCHECK --interval=5s --timeout=3s --start-period=30s --retries=24 \
  CMD curl --noproxy "*" -fsS http://127.0.0.1:8090/api/health || exit 1
ENTRYPOINT ["/usr/local/bin/pocketbase", "serve", "--http=0.0.0.0:8090", "--dir=/pb_data", "--publicDir=/app/pb_public", "--hooksDir=/app/pb_hooks", "--migrationsDir=/app/pb_migrations", "--hooksWatch=false"]
