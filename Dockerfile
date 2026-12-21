# JonasToolbox container image.
# Built by GitHub Actions (.github/workflows/build-image.yml); not needed for local development.

# ---- Build: server binary + WASM bundle + CSS (Debian 13: the arm64 wasm-bindgen that
# cargo-leptos downloads needs glibc >= 2.38) -------------------------------------------
FROM rust:1-trixie AS builder
RUN rustup target add wasm32-unknown-unknown \
 && curl -L --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
 && cargo binstall -y cargo-leptos
WORKDIR /app
COPY . .
RUN cargo leptos build --release

# ---- Runtime: small Debian 13 image (same glibc as the builder), non-root user -------
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --home /app jt \
 && mkdir -p /data /backups && chown jt:jt /data /backups
COPY --from=builder /app/target/release/jt-server /usr/local/bin/jt-server
COPY --from=builder /app/target/site /app/site
WORKDIR /app
ENV LEPTOS_OUTPUT_NAME=jonastoolbox \
    LEPTOS_SITE_ROOT=site \
    LEPTOS_SITE_PKG_DIR=pkg \
    LEPTOS_SITE_ADDR=0.0.0.0:3000 \
    LEPTOS_ENV=PROD \
    DATABASE_URL=sqlite:///data/jonastoolbox.sqlite
USER jt
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=3s --retries=3 CMD curl -fs http://127.0.0.1:3000/health || exit 1
CMD ["jt-server"]
