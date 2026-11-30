# syntax=docker/dockerfile:1

# Keep in sync with tytus-ui/.nvmrc. CI checks this.
ARG NODE_VERSION=26.13.1

FROM node:${NODE_VERSION}-trixie-slim AS ui
WORKDIR /src/tytus-ui
COPY tytus-ui/package.json tytus-ui/pnpm-lock.yaml tytus-ui/pnpm-workspace.yaml ./
RUN npm install -g "$(node -p "require('./package.json').packageManager")" \
    && pnpm install --frozen-lockfile
COPY tytus-ui/ ./
RUN pnpm build

FROM rust:slim-trixie AS server
WORKDIR /src/tytus-server
COPY tytus-server/rust-toolchain.toml ./
RUN rustup toolchain install
COPY tytus-server/ ./
COPY tytus.example.toml /src/
COPY --from=ui /src/tytus-ui/dist /src/tytus-ui/dist
ARG VERSION
ARG GIT_COMMIT
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/tytus-server/target \
    cargo build --release --locked \
    && cp target/release/tytus-server /usr/local/bin/

FROM debian:trixie-slim
RUN useradd --system --uid 10001 --home-dir /data --create-home tytus
COPY --from=server /usr/local/bin/tytus-server /usr/local/bin/
USER tytus
WORKDIR /data
ENV TYTUS_CONFIG=/data/tytus.toml
VOLUME /data
EXPOSE 1923
ENTRYPOINT ["tytus-server"]
