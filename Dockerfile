# syntax=docker/dockerfile:1
FROM rust:1.88-alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin bimage-boarb \
    && cp target/release/bimage-boarb /bimage-boarb
RUN mkdir /data

FROM gcr.io/distroless/static-debian12:nonroot
COPY --from=build /bimage-boarb /bimage-boarb
COPY --from=build --chown=65532:65532 /data /data
ENV LISTEN_ADDR=0.0.0.0:3030 DB_NAME=/data/bimage.db
EXPOSE 3030
CMD ["/bimage-boarb"]
