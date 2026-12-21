# 🧊 CUBE: container | 📅 2026-12-21 | 🎯 multi-stage Rust relay image for Vercel Container Functions / any OCI host
# 🔲 FACES: input → source + Cargo.lock | output → distroless binary on $PORT | errors → build fails
# 🧬 KIND: Pump (deploy) | REPLACE: binary can be built with cargo-chef or plain cargo; runtime contract is $PORT
# 🧩 NEIGHBORS: radioflow-relay, Cargo.toml | ⚡ PATH: long-lived HTTP process, no timers
FROM lukemathwalker/cargo-chef:latest-rust-1 AS chef
WORKDIR /app

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS build
COPY --from=planner /app/recipe.json recipe.json
# Relay does not need the CDP feature (chromiumoxide); build lean binary only.
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
RUN cargo build --release --locked --bin radioflow-relay

FROM gcr.io/distroless/cc-debian12:nonroot
COPY --from=build /app/target/release/radioflow-relay /usr/local/bin/radioflow-relay
ENV PORT=80
EXPOSE 80
ENTRYPOINT ["/usr/local/bin/radioflow-relay"]
