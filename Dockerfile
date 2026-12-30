FROM rust:1.88-alpine AS builder
RUN apk add --no-cache musl-dev
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY static ./static
RUN cargo build --release

FROM alpine:3.20
RUN apk add --no-cache ca-certificates smartmontools
COPY --from=builder /app/target/release/vigil /usr/local/bin/vigil
ENV PORT=8888
EXPOSE 8888
USER root
ENTRYPOINT ["vigil"]
