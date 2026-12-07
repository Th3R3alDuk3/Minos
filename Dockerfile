FROM rust:1.100-slim-trixie AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin minos && cp target/release/minos /minos

# glibc, CA certificates and a non-root user, nothing else.
FROM gcr.io/distroless/cc-debian13:nonroot
WORKDIR /app
COPY LICENSE ./
COPY config ./config
COPY --from=build /minos /usr/local/bin/minos
ENV MINOS_ADDRESS=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["minos"]
