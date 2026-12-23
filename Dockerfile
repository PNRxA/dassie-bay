# syntax=docker/dockerfile:1
# The dedicated server. See docs/HOSTING.md.
FROM rust:1.97-alpine AS build
RUN apk add --no-cache musl-dev python3
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
# Compiled into the server.
COPY content content
COPY scripts/notices.py scripts/
COPY scripts/licences scripts/licences
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/usr/local/cargo/git --mount=type=cache,target=/src/target \
    CARGO_PROFILE_RELEASE_STRIP=symbols cargo build --locked --release -p dassie-server \
    && cp target/release/dassie-server /dassie-server \
    && python3 scripts/notices.py /THIRD_PARTY.txt dassie-server

FROM alpine:3.23
RUN adduser -D -H -u 10001 dassie && install -d -o dassie -g dassie /data
COPY --from=build /dassie-server /usr/local/bin/dassie-server
COPY --from=build /THIRD_PARTY.txt /usr/local/share/dassie-server/THIRD_PARTY.txt
USER dassie
WORKDIR /data
VOLUME /data
ENV DASSIE_DB=/data/dassie-bay.db DASSIE_PORT=7345
EXPOSE 7345
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s CMD nc -z 127.0.0.1 "$DASSIE_PORT"
ENTRYPOINT ["dassie-server"]
