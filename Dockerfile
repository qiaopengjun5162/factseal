# 鉴真·合规闸门 服务端（Rust）。rusqlite bundled -> 二进制内置 SQLite，运行期无需额外库。
FROM rust:1.100 AS build
WORKDIR /app
COPY . .
RUN cargo build --release --locked -p factseal-service

FROM debian:bookworm-slim
COPY --from=build /app/target/release/factseal-server /usr/local/bin/factseal-server
EXPOSE 8099
ENV FACTSEAL_ADDR=0.0.0.0:8099 \
    FACTSEAL_DB=/data/factseal.db
RUN mkdir -p /data
CMD ["factseal-server"]
