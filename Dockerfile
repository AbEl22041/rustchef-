########## builder ##########
FROM rust:slim AS builder

WORKDIR /build
COPY . .
RUN cargo build --release

########## runtime ##########
FROM debian:bookworm-slim AS runtime

COPY --from=builder /build/target/release/rustchef /usr/local/bin/rustchef

ENTRYPOINT ["rustchef"]
